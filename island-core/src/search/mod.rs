//! 决策接口：Phase 0 提供随机/贪心 baseline，Phase 2+ 接入 Race/CRN/D-ARC。

use crate::game::action::legal_actions;
use crate::game::IslandGame;
use crate::types::Action;
use crate::IslandResult;

/// 决策器契约。后续 Race/D-ARC 搜索实现同一 trait。
///
/// 要求 `Sync`：批量跑局与 Race 候选评估可按线程并行且保持结果顺序不变。
pub trait DecisionPolicy: Sync {
    /// 给定局面，返回本回合动作。
    fn decide(&self, game: &IslandGame) -> IslandResult<Action>;
    /// 策略名。
    fn name(&self) -> &'static str;
    /// 对已选动作给出人类可读理由（用于复盘轨迹；默认实现给通用描述）。
    fn explain(&self, game: &IslandGame, action: Action) -> String {
        format!(
            "{}（回合{}·{:?}·体力{}·券{}）",
            action.label(),
            game.turn + 1,
            game.phase,
            game.vital,
            game.tickets
        )
    }
}

/// 随机 baseline：在合法动作中均匀随机选取。
pub struct RandomPolicy;

impl DecisionPolicy for RandomPolicy {
    fn decide(&self, game: &IslandGame) -> IslandResult<Action> {
        let acts = legal_actions(game)?;
        if acts.is_empty() {
            return Err(crate::IslandError::NoLegalAction(game.turn));
        }
        let mut rng = game.rng.derive(game.turn as u64 ^ 0xA5A5_A5A5);
        let idx = rng.below(acts.len() as u64) as usize;
        Ok(acts[idx])
    }

    fn name(&self) -> &'static str {
        "random"
    }
}

/// 终局分导向的贪心策略：按本回合面板估算每个动作的即时属性/技能点/
/// 发展 Pt 折算评分（扣失败期望），不依赖「最弱属性」排序。
///
/// 适用于任意编成与阶段：普通训练、岛训、合宿均使用真实发牌面板与
/// 卡面词条；塔克外出、可选赛与休息按收益近似估值。
pub struct ScorePolicy;

impl ScorePolicy {
    /// 一次属性/技能点增益折算为终局属性分 + PT 折算分的近似增量。
    fn gain_value(game: &IslandGame, gain: &crate::types::Stats) -> f64 {
        let mut value = 0.0f64;
        for i in 0..5 {
            let cap = game.stat_limits[i];
            let cur = game.stats.values[i].min(cap);
            let actual = crate::data::apply_stat_gain(cur, gain.values[i], cap);
            let before = crate::game::scoring::status_point(cur);
            let after = crate::game::scoring::status_point((cur + actual).min(cap));
            value += f64::from(after - before);
        }
        // 技能 Pt 的评分价值：未购技时 1.88/点，购技上限略高于 1.88，暂取 2.0。
        value + f64::from(gain.skill_pt) * 2.0
    }

    fn bond_bonus(game: &IslandGame, mask: u8) -> f64 {
        game.cards
            .iter()
            .enumerate()
            .filter(|(ci, c)| (mask >> ci) & 1 != 0 && c.friendship < 80)
            .count() as f64
            * 25.0
    }

    fn train_value(
        game: &IslandGame,
        stat: usize,
        panel: &crate::game::panel::TrainingPanel,
    ) -> IslandResult<f64> {
        let mask = panel.cards[stat];
        let level = game.train_levels[stat];
        let guests = panel.guest_count(stat);
        let mods = crate::game::train::card_training_mods_for_mask(&game.cards, stat, mask);
        let (gain, _) = crate::game::train::normal_train_gain_for_mask_with_mods(
            level,
            stat,
            game.buff.train_upper_bps,
            game.motivation,
            &game.trainee_growth,
            &mods,
            guests,
        )?;
        let k = crate::data::failure_rate_k(stat, level).unwrap_or(0);
        let pct =
            crate::data::failure_rate_percent_with_reductions(k, game.vital, mods.reductions());
        let p = f64::from(pct.clamp(0, 100)) / 100.0;
        let base = Self::gain_value(game, &gain);
        let pt = crate::data::devpt_training(
            mods.supporters + guests,
            game.buff.devpt_bps,
            mods.friendship_eligible,
        );
        Ok(base * (1.0 - 0.5 * p) + Self::bond_bonus(game, mask) * (1.0 - p) + f64::from(pt) * 0.4)
    }

    fn camp_value(
        game: &IslandGame,
        stat: usize,
        panel: &crate::game::panel::TrainingPanel,
    ) -> IslandResult<f64> {
        let kind = crate::types::FacilityKind::from_index(stat)?;
        let mask = panel.cards[stat];
        let guests = panel.guest_count(stat);
        let mods = crate::game::train::card_training_mods_for_mask(&game.cards, stat, mask);
        let (gain, _) = crate::game::camp::camp_train_gain_for_mask_with_mods(
            &game.facilities,
            kind,
            game.motivation,
            &game.trainee_growth,
            &mods,
            guests,
        )?;
        let k = crate::data::failure_rate_k(stat, 5).unwrap_or(0);
        let pct =
            crate::data::failure_rate_percent_with_reductions(k, game.vital, mods.reductions());
        let p = f64::from(pct.clamp(0, 100)) / 100.0;
        let base = Self::gain_value(game, &gain);
        let pt = crate::data::devpt_training(
            mods.supporters + guests,
            game.buff.devpt_bps,
            mods.friendship_eligible,
        );
        Ok(base * (1.0 - 0.5 * p) + Self::bond_bonus(game, mask) * (1.0 - p) + f64::from(pt) * 0.4)
    }

    fn island_value(
        game: &IslandGame,
        panel: &crate::game::panel::TrainingPanel,
    ) -> IslandResult<f64> {
        let house_level = game.facilities[crate::types::FacilityKind::SeaHouse.index()].level;
        let house_bps = crate::data::sea_house_effect(house_level)
            .map(|e| e.island_all_bps)
            .unwrap_or(0);
        let mut rng = crate::game::stationing::house_rng(game.config.seed, game.turn);
        let (gain, plan) = crate::game::stationing::island_train_gain_from_panel(
            &game.cards,
            &game.facilities,
            panel,
            house_bps,
            &game.trainee_growth,
            game.motivation,
            game.pj_members,
            &mut rng,
        )?;
        let people = plan
            .ctx
            .outdoor_cards_per_station
            .iter()
            .copied()
            .sum::<u8>() as i32
            + i32::from(plan.ctx.house_cards)
            + i32::from(plan.ctx.outdoor_pj)
            + i32::from(plan.ctx.house_pj);
        let pt = crate::data::devpt_island_train(
            people,
            game.buff.devpt_bps,
            plan.ctx.outdoor_friendship,
        );
        let bond: f64 = game.cards.iter().filter(|c| c.friendship < 80).count() as f64 * 15.0;
        Ok(Self::gain_value(game, &gain) + bond + f64::from(pt) * 0.4)
    }

    fn rest_value(game: &IslandGame) -> f64 {
        let recovery = if game.phase.is_camp() { 40 } else { 20 };
        // 体力接近 50（Lv5 训练系数 k/10）后失败率才显著下降；只对补到 50 的缺口计价。
        let deficit = (50 - game.vital).clamp(0, game.max_vital - game.vital);
        f64::from(deficit.min(recovery)) * 15.0
    }
}

impl DecisionPolicy for ScorePolicy {
    fn decide(&self, game: &IslandGame) -> IslandResult<Action> {
        let acts = legal_actions(game)?;
        if acts.is_empty() {
            return Err(crate::IslandError::NoLegalAction(game.turn));
        }
        if acts.len() == 1 {
            return Ok(acts[0]);
        }
        // 主循环/rollout 已在决策前 `ensure_panel`；直接命中缓存面板，避免重复发牌。
        let panel = if game.panel_turn == game.turn {
            game.panel
        } else {
            crate::game::panel::draw_panel(game)
        };
        let mut best = acts[0];
        let mut best_v = f64::NEG_INFINITY;
        for a in acts {
            let v = match a {
                Action::Train(stat) => Self::train_value(game, stat, &panel)?,
                Action::CampTrain(stat) => Self::camp_value(game, stat, &panel)?,
                Action::IslandTrain => Self::island_value(game, &panel)?,
                Action::Rest => Self::rest_value(game),
                Action::TuckerOuting(_) => 220.0,
                Action::OptionalRace => 140.0,
                Action::TargetRace => 0.0,
                Action::EventUp | Action::EventDown => 0.0,
            };
            if v > best_v {
                best_v = v;
                best = a;
            }
        }
        Ok(best)
    }

    fn name(&self) -> &'static str {
        "score"
    }
}

/// 贪心 baseline：优先岛训 > 训练相对最弱属性 > 目标赛 > 休息 > 其它。
pub struct GreedyPolicy;

impl DecisionPolicy for GreedyPolicy {
    fn decide(&self, game: &IslandGame) -> IslandResult<Action> {
        let acts = legal_actions(game)?;
        if acts.is_empty() {
            return Err(crate::IslandError::NoLegalAction(game.turn));
        }
        // 训练属性按「当前值 / 上限」归一化的升序排名（越靠前越弱，越优先练）。
        // 5 元素稳定插入排序（栈数组，零分配）；与 `sort_by` 的稳定顺序一致。
        let caps = game.stat_limits;
        let ratio = |stat: usize| game.stats.values[stat] as f64 / caps[stat] as f64;
        let mut weakest_first = [0usize, 1, 2, 3, 4];
        for i in 1..5 {
            let key = weakest_first[i];
            let key_ratio = ratio(key);
            let mut j = i;
            while j > 0 && key_ratio < ratio(weakest_first[j - 1]) {
                weakest_first[j] = weakest_first[j - 1];
                j -= 1;
            }
            weakest_first[j] = key;
        }
        let rank =
            |stat: usize| -> usize { weakest_first.iter().position(|&s| s == stat).unwrap_or(5) };
        let priority = |a: Action| -> (u8, usize) {
            match a {
                Action::IslandTrain => (0, 0),
                Action::Train(stat) => (1, rank(stat)),
                Action::CampTrain(stat) => (1, rank(stat)),
                Action::TargetRace => (2, 0),
                Action::Rest => (3, 0),
                Action::OptionalRace => (4, 0),
                Action::TuckerOuting(_) => (5, 0),
                Action::EventUp | Action::EventDown => (6, 0),
            }
        };
        let best = acts
            .iter()
            .copied()
            .min_by_key(|&a| priority(a))
            .ok_or(crate::IslandError::NoLegalAction(game.turn))?;
        Ok(best)
    }

    fn name(&self) -> &'static str {
        "greedy"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::IslandConfig;

    #[test]
    fn random_policy_returns_legal() {
        let mut g = IslandGame::new(IslandConfig::default()).unwrap();
        g.turn = 10;
        g.tickets = 1;
        let a = RandomPolicy.decide(&g).unwrap();
        assert!(legal_actions(&g).unwrap().contains(&a));
    }

    #[test]
    fn greedy_prefers_island_train() {
        let mut g = IslandGame::new(IslandConfig::default()).unwrap();
        g.turn = 10;
        g.tickets = 1;
        assert_eq!(GreedyPolicy.decide(&g).unwrap(), Action::IslandTrain);
    }
}
