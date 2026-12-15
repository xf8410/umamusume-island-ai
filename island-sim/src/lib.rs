//! 离线模拟器：驱动 `IslandGame` 走完 78 回合，应用动作结算并汇总终局结果。

use island_core::config::IslandConfig;
use island_core::data::{self, BPS_ONE};
use island_core::game::action::legal_actions;
use island_core::game::camp;
use island_core::game::evaluation;
use island_core::game::plan;
use island_core::game::scoring;
use island_core::game::{evaluation_turn, IslandGame};
use island_core::rng::seed_at;
use island_core::search::DecisionPolicy;
use island_core::types::{Action, FacilityKind, GamePhase, RunResult, Stage, TuckerAffinitySource};
use island_core::{IslandError, IslandResult, MAX_TURN};

/// 跑一局的统计。
#[derive(Clone, Debug, Default)]
pub struct SimStats {
    /// 执行的动作数。
    pub actions: u32,
    /// 普通训练次数。
    pub trains: u32,
    /// 岛训次数。
    pub island_trains: u32,
    /// 合宿训练次数。
    pub camp_trains: u32,
}

fn add_devpt(game: &mut IslandGame, pt: i32) {
    let phase = game.current_plan.min(4);
    if let Some(v) = game.dev_pt.get_mut(phase) {
        *v = v.saturating_add(pt);
    }
}

/// 普通训练失败率（万分比）：master 系数 + `jp-failure-preview-v2` + 参与卡失败率降低。
fn training_fail_bps(game: &IslandGame, stat: usize, level: u8) -> u32 {
    let mods = island_core::game::train::card_training_mods(&game.cards, stat);
    let k = data::failure_rate_k(stat, level).unwrap_or(0);
    let pct = data::failure_rate_percent_with_reductions(k, game.vital, mods.reductions());
    (pct.max(0) as u32) * 100
}

/// 把一次原始属性增益按 1200 分段换算 + 属性上限截断后写入局面。
fn apply_gain(game: &mut IslandGame, gain: &island_core::types::Stats) {
    for (i, &raw) in gain.values.iter().enumerate() {
        let cap = data::STAT_CAPS[i];
        let cur = game.stats.values[i];
        game.stats.values[i] = cur + data::apply_stat_gain(cur, raw, cap);
    }
    game.stats.skill_pt = game.stats.skill_pt.saturating_add(gain.skill_pt);
}

/// 应用一个动作到局面（含物理结算）。
pub fn apply_action(game: &mut IslandGame, action: Action) -> IslandResult<()> {
    let legal = legal_actions(game)?;
    if !legal.contains(&action) {
        return Err(IslandError::NoLegalAction(game.turn));
    }
    let buff_bps = game.buff.devpt_bps;
    match action {
        Action::Train(stat) => {
            let level = game.train_levels[stat];
            let mods = island_core::game::train::card_training_mods(&game.cards, stat);
            // 单个训练槽总人数上限 5：参与支援卡优先，其余由 PJ 成员补足。
            let guests = (5 - mods.supporters)
                .max(0)
                .min(game.pj_members.min(i32::MAX as usize) as i32);
            let (mut gain, vital_delta) = island_core::game::train::normal_train_gain(
                level,
                stat,
                game.buff.train_upper_bps,
                game.motivation,
                &game.cards,
                guests,
            )?;
            let failed = game.rng.chance_bps(training_fail_bps(game, stat, level));
            if failed {
                // 失败：属性收益减半、不计升级次数与羁绊。
                for v in gain.values.iter_mut() {
                    *v /= 2;
                }
                gain.skill_pt /= 2;
            } else {
                game.train_successes[stat] += 1;
                if game.train_successes[stat] >= 4 {
                    game.train_successes[stat] = 0;
                    game.train_levels[stat] = (game.train_levels[stat] + 1).min(5);
                }
                island_core::game::train::normal_train_bond_gain(&mut game.cards, stat);
            }
            apply_gain(game, &gain);
            game.vital = (game.vital + vital_delta).clamp(0, game.max_vital);
            let people = mods.supporters + guests;
            let pt = data::devpt_training(people, buff_bps, mods.friendship_eligible);
            add_devpt(game, pt);
            if game.config.has_tucker() {
                game.tucker_affinity_bps = island_core::game::train::combine_tucker_affinity(
                    game.tucker_affinity_bps,
                    TuckerAffinitySource::SameSlot,
                );
            }
        }
        Action::IslandTrain => {
            if game.tickets == 0 {
                return Err(IslandError::NoTicket);
            }
            game.tickets -= 1;
            let house_level = game.facilities[FacilityKind::SeaHouse.index()].level;
            let house_bps = data::sea_house_effect(house_level)?.island_all_bps;
            // Phase 1 C：按卡面折算系数求最优站位，再算岛训收益。
            let (gain, plan) = island_core::game::stationing::island_train_gain_optimized(
                &game.cards,
                &game.facilities,
                house_bps,
            )?;
            apply_gain(game, &gain);
            island_core::game::train::island_train_bond_gain(&mut game.cards);
            // 审计 M7：发展 Pt 用实际参与人数与屋外友情，而非硬编码 6/false。
            let people = i32::from(
                plan.ctx
                    .outdoor_cards_per_station
                    .iter()
                    .copied()
                    .sum::<u8>(),
            ) + i32::from(plan.ctx.house_cards)
                + i32::from(plan.ctx.outdoor_pj);
            let pt = data::devpt_island_train(people, buff_bps, plan.ctx.outdoor_friendship);
            add_devpt(game, pt);
            game.island_train_count += 1;
            if game.config.has_tucker() {
                game.tucker_affinity_bps = island_core::game::train::combine_tucker_affinity(
                    game.tucker_affinity_bps,
                    TuckerAffinitySource::IslandTrainPresent,
                );
            }
        }
        Action::CampTrain(stat) => {
            let kind = FacilityKind::from_index(stat)?;
            camp::validate_camp_target(kind)?;
            let (mut gain, vital_delta) =
                camp::camp_train_gain(&game.facilities, kind, 0, BPS_ONE)?;
            // 合宿失败率使用对应训练 Lv5 的 master 系数（3601..3605 与 Lv5 相同）。
            let failed = game.rng.chance_bps(training_fail_bps(game, stat, 5));
            if failed {
                for v in gain.values.iter_mut() {
                    *v /= 2;
                }
                gain.skill_pt /= 2;
            }
            apply_gain(game, &gain);
            game.vital = (game.vital + vital_delta).clamp(0, game.max_vital);
            let pt = data::devpt_training(4, buff_bps, false);
            add_devpt(game, pt);
        }
        Action::Rest => {
            let (vital, mot) = if game.phase.is_camp() {
                (camp::CAMP_REST_VITAL, camp::CAMP_REST_MOTIVATION)
            } else {
                (20, 1)
            };
            game.vital = (game.vital + vital).min(game.max_vital);
            game.motivation = (game.motivation + mot).min(5);
        }
        Action::TargetRace | Action::OptionalRace => {
            let target = matches!(action, Action::TargetRace);
            let house =
                data::sea_house_effect(game.facilities[FacilityKind::SeaHouse.index()].level)?;
            let pt = data::devpt_race(target, house.non_target_race_percent, buff_bps);
            add_devpt(game, pt);
            game.vital = (game.vital - 15).max(0);
        }
        Action::TuckerOuting(n) => {
            game.tucker_outings = n.max(game.tucker_outings);
            if (8..=60).contains(&game.turn) {
                add_devpt(game, data::TUCKER_OUTING_DEVPT);
            }
            game.vital = (game.vital + 30).min(game.max_vital);
            game.tucker_affinity_bps = island_core::game::train::combine_tucker_affinity(
                game.tucker_affinity_bps,
                TuckerAffinitySource::Outing(n),
            );
        }
        Action::EventUp | Action::EventDown => {
            let delta = if matches!(action, Action::EventUp) {
                5
            } else {
                3
            };
            game.stats.add(0, delta)?;
        }
    }
    Ok(())
}

/// 回合末结算：阈值发券 + 评价会 + 制定下一期计划。
fn end_turn_settlement(game: &mut IslandGame) -> IslandResult<()> {
    if game.phase == GamePhase::Regular && game.turn <= 59 {
        plan::settle_thresholds(game)?;
    }
    if let Some(phase) = evaluation_turn(game.turn) {
        evaluation::settle_evaluation(game, phase)?;
        // 第 2–5 期计划紧接评价会后制定，不占行动回合。
        if phase + 1 < island_core::NUM_PLANS {
            plan::set_plan(game, phase + 1)?;
        }
    }
    Ok(())
}

/// 跑完一局。`policy` 决定每回合动作。
pub fn run_game(
    config: IslandConfig,
    policy: &dyn DecisionPolicy,
) -> IslandResult<(RunResult, SimStats)> {
    run_game_impl(config, policy, None)
}

/// 从 `game` 的当前局面继续模拟到终局（1-ply 搜索的 rollout 原语）。
///
/// 假定传入的是已被克隆的中间局面（含当前阶段、RNG 状态、已制定的计划）：
/// 只负责推进 `stage`、在 `Stage::Train` 用 `policy` 决策，并在回合末结算。
/// 不再触发开局/续期的建设计划制定（这些已由主循环完成）。
pub fn rollout_from_state(
    mut game: IslandGame,
    policy: &dyn DecisionPolicy,
) -> IslandResult<RunResult> {
    loop {
        while game.stage != Stage::End {
            if game.stage == Stage::Train {
                let action = policy.decide(&game)?;
                apply_action(&mut game, action)?;
            }
            game.advance_stage()?;
        }
        end_turn_settlement(&mut game)?;
        if game.turn >= MAX_TURN {
            break;
        }
        game.advance_stage()?;
    }
    scoring::summarize(&game)
}

/// 在 `game` 上应用 `action` 后 rollout 到终局，返回终局结果（1-ply 搜索原语）。
///
/// 调用方保证 `action` 在当前局面合法。若当前处于 `Stage::Train`，应用动作后
/// 立即推进到下一阶段，再从该状态继续跑完剩余回合；因此同一局面的不同候选
/// 动作共享完全相同的 RNG 起点，天然构成 CRN 配对。
pub fn rollout_after_action(
    game: &IslandGame,
    action: Action,
    policy: &dyn DecisionPolicy,
) -> IslandResult<RunResult> {
    let mut g = game.clone();
    apply_action(&mut g, action)?;
    if g.stage == Stage::Train {
        g.advance_stage()?;
    }
    rollout_from_state(g, policy)
}

/// 跑一局并同时记录决策轨迹（供复盘）。
pub fn run_game_with_trace(
    config: IslandConfig,
    policy: &dyn DecisionPolicy,
) -> IslandResult<(RunResult, SimStats, island_core::trace::DecisionTrace)> {
    let mut trace = island_core::trace::DecisionTrace::new(config.seed, policy.name());
    let (result, stats) = run_game_impl(config, policy, Some(&mut trace))?;
    trace.final_score = result.final_score;
    trace.grades = result.grades;
    Ok((result, stats, trace))
}

fn run_game_impl(
    config: IslandConfig,
    policy: &dyn DecisionPolicy,
    mut trace: Option<&mut island_core::trace::DecisionTrace>,
) -> IslandResult<(RunResult, SimStats)> {
    let mut game = IslandGame::new(config)?;
    let mut stats = SimStats::default();

    loop {
        // 第 3 回合（索引 2）行动前制定第 1 期建设计划。
        if let Some(phase) = plan::planning_turn(game.turn) {
            plan::set_plan(&mut game, phase)?;
        }
        // 走完当前回合的五个阶段；Train 阶段执行决策。
        while game.stage != Stage::End {
            if game.stage == Stage::Train {
                let action = policy.decide(&game)?;
                // 决策时快照状态并生成理由（在动作应用之前）。
                if let Some(t) = trace.as_mut() {
                    let reason = policy.explain(&game, action);
                    t.push(island_core::trace::TraceEntry::from_game(
                        &game, action, reason,
                    ));
                }
                apply_action(&mut game, action)?;
                stats.actions += 1;
                match action {
                    Action::IslandTrain => stats.island_trains += 1,
                    Action::CampTrain(_) => stats.camp_trains += 1,
                    Action::Train(_) => stats.trains += 1,
                    _ => {}
                }
            }
            game.advance_stage()?;
        }
        // End 阶段：结算。
        end_turn_settlement(&mut game)?;
        // 末回合直接结束，避免再推进回合陷入死循环。
        if game.turn >= MAX_TURN {
            break;
        }
        // End -> 下一回合 Begin。
        game.advance_stage()?;
    }

    let result = scoring::summarize(&game)?;
    Ok((result, stats))
}

/// 用不同种子跑多局，返回终局分列表（用于分布统计）。
pub fn run_many(
    base: IslandConfig,
    policy: &dyn DecisionPolicy,
    seeds: &[u64],
) -> IslandResult<Vec<RunResult>> {
    let mut out = Vec::with_capacity(seeds.len());
    for &seed in seeds {
        let mut cfg = base;
        cfg.seed = seed;
        let (r, _) = run_game(cfg, policy)?;
        out.push(r);
    }
    Ok(out)
}

/// 派生一组 CRN 配对种子（所有动作共享同一主种子派生的槽位）。
pub fn crn_seeds(master: u64, count: usize) -> Vec<u64> {
    (0..count).map(|i| seed_at(master, i as u64)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_one_game_completes() {
        let cfg = IslandConfig {
            seed: 1,
            search_n: 0,
            ..Default::default()
        };
        let (result, stats) = run_game(cfg, &island_core::search::GreedyPolicy).unwrap();
        assert!(result.final_score > 0);
        assert!(stats.actions > 0);
        assert_eq!(result.grades.len(), 5);
    }

    #[test]
    fn run_is_deterministic() {
        let cfg = IslandConfig {
            seed: 42,
            ..Default::default()
        };
        let (a, _) = run_game(cfg, &island_core::search::GreedyPolicy).unwrap();
        let (b, _) = run_game(cfg, &island_core::search::GreedyPolicy).unwrap();
        assert_eq!(a.final_score, b.final_score);
    }

    #[test]
    fn crn_seeds_deterministic() {
        assert_eq!(crn_seeds(7, 5), crn_seeds(7, 5));
        assert_ne!(crn_seeds(7, 5), crn_seeds(8, 5));
    }

    #[test]
    fn random_policy_also_completes() {
        let cfg = IslandConfig {
            seed: 3,
            ..Default::default()
        };
        let (r, _) = run_game(cfg, &island_core::search::RandomPolicy).unwrap();
        assert!(r.final_score > 0);
    }

    #[test]
    fn rollout_after_action_is_deterministic() {
        let cfg = IslandConfig {
            seed: 5,
            ..Default::default()
        };
        let mut g = IslandGame::new(cfg).unwrap();
        g.turn = 10;
        g.stage = Stage::Train;
        g.tickets = 1;
        plan::set_plan(&mut g, 0).unwrap();
        let a = rollout_after_action(&g, Action::IslandTrain, &island_core::search::GreedyPolicy)
            .unwrap();
        let b = rollout_after_action(&g, Action::IslandTrain, &island_core::search::GreedyPolicy)
            .unwrap();
        assert_eq!(a.final_score, b.final_score);
        assert!(a.final_score > 0);
    }

    #[test]
    fn greedy_completes_one_game() {
        let cfg = IslandConfig {
            seed: 1,
            search_n: 0,
            ..Default::default()
        };
        let (r, _) = run_game(cfg, &island_core::search::GreedyPolicy).unwrap();
        assert!(r.final_score > 0);
    }
}
