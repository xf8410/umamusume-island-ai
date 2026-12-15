//! 事件层：固定回合事件 + 普通随机故事事件（剧本 11）。
//!
//! 数值来源：UmaAiSharp `PioneerScenario.FixedEvents.cs`（Pioneer 捕获研究）、
//! `PioneerScenario.Progression.cs::ApplyProgressionReward` 与
//! `DeclaredEventRewards` 语义。回合编号已换算为本仓 0 基索引
//! （`索引 = 1 基回合号 - 1`，与评价会 / 第 65 回合券事件同口径）。
//!
//! 事件奖励为固定基础值，按 `EventEffectScaling` 的 `percent = 0` 处理
//! （本仓当前不建模支援卡 type25/26 的事件回复/资源加成）。
//!
//! 边界：
//! - 第 51 / 72 / 55 回合（索引 50 / 71 / 54）按粉丝数与理事长羁绊分支；粉丝
//!   由比赛结算累计（`game::race`），理事长羁绊由评价会 / 目标赛 / 普通训练累计。
//! - 第 25 回合（索引 24）的塔克好友附加段依赖「已解锁友人」掩码；本仓塔克
//!   外出采用回合窗口模型，不重复结算该附加段。
//! - 第 25 回合起外出解锁事件（`DrawFriendUnlock`）属另一层随机解锁，未接入。

use crate::data;
use crate::game::IslandGame;
use crate::rng::Rng;
use crate::types::{Action, GUTS, POWER, SPEED, STAMINA, WISDOM};
use crate::IslandResult;

/// 事件随机流：由「主种子 + 回合」独立派生。
///
/// 同一回合内不同候选动作抽到相同事件结果，保持 1-ply CRN 配对不被事件随机性
/// 污染；同时不消耗 `game.rng` 主随机流，避免与训练失败 / 发牌等相互干扰。
fn event_rng(game: &IslandGame, salt: u64) -> Rng {
    Rng::new(game.config.seed).derive(salt)
}

/// 第 25 回合（索引 24）到达时：技能 Pt +20。
pub const TURN_SKILL_PT_INDEX: usize = 24;
/// 第 25 回合到达事件技能 Pt 加成。
pub const TURN_SKILL_PT_GAIN: i32 = 20;
/// 第 40 回合（索引 39，经典夏合宿最后一天）到达时：力量 +10。
pub const TURN_POWER_INDEX: usize = 39;
/// 经典 / 资深夏合宿最后一天：力量 +10。
pub const CAMP_LAST_POWER_GAIN: i32 = 10;
/// 夏合宿结束回合（索引）：经典 39、资深 63。
pub const CAMP_END_INDICES: [usize; 2] = [39, 63];
/// 夏合宿结束：随机 3 项属性各 +5（排除随机两项）。
pub const CAMP_END_STAT_GAIN: i32 = 5;
/// 第 49 回合（索引 48）到达时回体 30。
pub const TURN_RECOVER_INDEX: usize = 48;
/// 第 49 回合到达回体量。
pub const NEW_YEAR_RECOVER: i32 = 30;
/// 新年抽奖权重表样本总数（实包 148 个匹配窗口）。
pub const NEW_YEAR_LOTTERY_WEIGHT: u64 = 148;

/// 第 51 回合（索引 50）粉丝事件阈值。
pub const FANS_EVENT_1_INDEX: usize = 50;
/// 第 72 回合（索引 71）粉丝事件阈值。
pub const FANS_EVENT_2_INDEX: usize = 71;
/// 第 55 回合（索引 54）粉丝/理事长羁绊事件阈值。
pub const FANS_AND_DIRECTOR_INDEX: usize = 54;
/// 索引 50 粉丝阈值。
pub const FANS_EVENT_1_THRESHOLD: u32 = 60_000;
/// 索引 71 粉丝阈值。
pub const FANS_EVENT_2_THRESHOLD: u32 = 120_000;
/// 索引 54 粉丝阈值。
pub const FANS_AND_DIRECTOR_FANS: u32 = 70_000;
/// 索引 54 理事长羁绊阈值。
pub const FANS_AND_DIRECTOR_BOND: i32 = 60;
/// 低档安慰奖励（技能 Pt）。
pub const FANS_EVENT_LOW_SKILL_PT: i32 = 20;

/// 普通故事事件跳过回合（0 基索引）：1 基 {1,3,25,31,37..=40,49,51,55,61..=64,>=72}。
fn ordinary_story_skipped(turn: usize) -> bool {
    matches!(turn, 0 | 2 | 24 | 30 | 36..=39 | 48 | 50 | 54 | 60..=63) || turn >= 71
}

fn add_stat(game: &mut IslandGame, stat: usize, raw: i32) {
    let current = game.stats.values[stat];
    let gained = data::apply_stat_gain(current, raw, game.stat_limits[stat]);
    game.stats.values[stat] = current + gained;
}

fn add_all_stats(game: &mut IslandGame, each: i32, skill_pt: i32) {
    if each != 0 {
        for stat in [SPEED, STAMINA, POWER, GUTS, WISDOM] {
            add_stat(game, stat, each);
        }
    }
    if skill_pt != 0 {
        game.stats.skill_pt = game.stats.skill_pt.saturating_add(skill_pt);
    }
}

fn recover_vital(game: &mut IslandGame, gain: i32) {
    game.vital = (game.vital + gain).clamp(0, game.max_vital);
}

fn add_motivation(game: &mut IslandGame, gain: i32) {
    game.motivation = (game.motivation + gain).clamp(1, 5);
}

/// 固定回合事件：进入回合（到达）时触发。
///
/// 对应 UmaAiSharp `ApplyFixedTurnEvents(state, turn, arriving: true)`。
pub fn apply_arrival_events(game: &mut IslandGame) -> IslandResult<()> {
    match game.turn {
        // 第 25 回合：技能 Pt +20（观察到的固定选项收益）。
        TURN_SKILL_PT_INDEX => {
            add_all_stats(game, 0, TURN_SKILL_PT_GAIN);
        }
        // 第 40 回合（经典夏合宿最后一天）：力量 +10。
        TURN_POWER_INDEX => {
            add_stat(game, POWER, CAMP_LAST_POWER_GAIN);
        }
        // 第 49 回合：回体 +30。
        TURN_RECOVER_INDEX => {
            recover_vital(game, NEW_YEAR_RECOVER);
        }
        // 第 51 回合：粉丝不足 60,000 给技能 Pt +20，否则获得正面思考（effect 25）。
        FANS_EVENT_1_INDEX => {
            if game.fans < FANS_EVENT_1_THRESHOLD {
                add_all_stats(game, 0, FANS_EVENT_LOW_SKILL_PT);
            } else {
                game.add_character_effect(25);
            }
        }
        // 第 72 回合：粉丝不足 120,000 给技能 Pt +20，否则获得 effect 10。
        FANS_EVENT_2_INDEX => {
            if game.fans < FANS_EVENT_2_THRESHOLD {
                add_all_stats(game, 0, FANS_EVENT_LOW_SKILL_PT);
            } else {
                game.add_character_effect(10);
            }
        }
        // 第 55 回合：粉丝 < 70,000 或理事长羁绊 < 60 → 技能 Pt +25、体力 -5；否则干劲 +1。
        FANS_AND_DIRECTOR_INDEX => {
            if game.fans < FANS_AND_DIRECTOR_FANS || game.chairman_bond < FANS_AND_DIRECTOR_BOND {
                add_all_stats(game, 0, FANS_EVENT_LOW_SKILL_PT + 5);
                game.vital = (game.vital - 5).max(0);
            } else {
                add_motivation(game, 1);
            }
        }
        _ => {}
    }
    Ok(())
}

/// 固定回合事件：回合末触发。
///
/// 对应 UmaAiSharp `ApplyFixedTurnEvents(state, turn, arriving: false)`。
pub fn apply_end_of_turn_events(game: &mut IslandGame) -> IslandResult<()> {
    let mut rng = event_rng(game, game.turn as u64 * 2 + 1);
    // 夏合宿结束：随机三项属性各 +5（两项被排除）。
    if CAMP_END_INDICES.contains(&game.turn) {
        let excluded = rng.below(5) as usize;
        let mut other = rng.below(4) as usize;
        if other >= excluded {
            other += 1;
        }
        for stat in 0..5 {
            if stat != excluded && stat != other {
                add_stat(game, stat, CAMP_END_STAT_GAIN);
            }
        }
    }
    // 第 49 回合末：新年抽奖（148 样本权重）。
    if game.turn == TURN_RECOVER_INDEX {
        let draw = rng.below(NEW_YEAR_LOTTERY_WEIGHT);
        if draw < 27 {
            add_stat(game, SPEED, 10);
            recover_vital(game, 30);
            add_motivation(game, 2);
        } else if draw < 72 {
            add_stat(game, SPEED, 5);
            recover_vital(game, 20);
            add_motivation(game, 1);
        } else if draw < 132 {
            recover_vital(game, 20);
        } else if game.has_character_effect(25) {
            // 正面思考（effect 25）抵销一次干劲下降并消耗。
            game.remove_character_effect(25);
        } else {
            add_motivation(game, -1);
        }
    }
    Ok(())
}

/// 普通随机故事事件：进入新回合时按概率抽取一次。
///
/// 对应 UmaAiSharp `ApplyOrdinaryStory`：
/// - 35%：支援卡随机故事（First/Second/Third 递进，奖励固定）；
/// - 25%（35..60）：育成角色故事 7 选 1（未触发过者等概率），
///   前 5 个按「+20 属性（自动二选一择优）」，索引 5 给技能 Pt +30，
///   索引 6 给全属性 +5 且技能 Pt +30；
/// - 其余不触发。
///
/// 支援卡分支以「卡组存在支援卡」为恒真前提（本仓卡组固定 5 张普通卡 + 塔克）。
pub fn apply_ordinary_story(game: &mut IslandGame) -> IslandResult<()> {
    if ordinary_story_skipped(game.turn) {
        return Ok(());
    }
    let mut rng = event_rng(game, game.turn as u64 * 2);
    let draw = rng.below(100) as u32;
    if draw < 35 {
        // 支援卡随机故事：First / Second / Third 三条进度线。
        let progress = game.ordinary_support;
        let mut eligible = [0u8; 3];
        let mut count = 0usize;
        if progress[0] < 5 {
            eligible[count] = 1;
            count += 1;
        }
        if progress[1] < progress[0] {
            eligible[count] = 2;
            count += 1;
        }
        if progress[2] < progress[1] {
            eligible[count] = 3;
            count += 1;
        }
        if count == 0 {
            return Ok(());
        }
        let pick = eligible[rng.below(count as u64) as usize];
        match pick {
            1 => {
                game.ordinary_support[0] += 1;
                add_all_stats(game, 4, 0);
            }
            2 => {
                game.ordinary_support[1] += 1;
                // (速8, 耐6, 力8, 根6, 智8, 技能20)
                add_stat(game, SPEED, 8);
                add_stat(game, STAMINA, 6);
                add_stat(game, POWER, 8);
                add_stat(game, GUTS, 6);
                add_stat(game, WISDOM, 8);
                add_all_stats(game, 0, 20);
            }
            3 => {
                game.ordinary_support[2] += 1;
                add_all_stats(game, 8, 40);
            }
            _ => {}
        }
        return Ok(());
    }
    if draw < 60 && game.trainee_story_count < 7 {
        let mut eligible = [0u8; 7];
        let mut count = 0usize;
        for index in 0..7 {
            if (game.trainee_story_mask & (1 << index)) == 0 {
                eligible[count] = index as u8;
                count += 1;
            }
        }
        let index = eligible[rng.below(count as u64) as usize] as usize;
        game.trainee_story_count += 1;
        game.trainee_story_mask |= 1 << index;
        if index >= 5 {
            // 索引 5：仅技能 Pt +30；索引 6：全属性 +5 且技能 Pt +30。
            if index == 6 {
                add_all_stats(game, 5, 0);
            }
            add_all_stats(game, 0, 30);
            return Ok(());
        }
        // 索引 0..4：在 index 与 index+1 之间选实际收益更大的一项（各 +20）。
        let left_gain =
            data::apply_stat_gain(game.stats.values[index], 20, game.stat_limits[index]);
        let right_gain: f64 = if index == 4 {
            // UmaAiSharp SkillValue(20) = 0.025 * 20 = 0.5。
            0.5
        } else {
            data::apply_stat_gain(
                game.stats.values[index + 1],
                20,
                game.stat_limits[index + 1],
            ) as f64
        };
        let choice = if (left_gain as f64) >= right_gain {
            index
        } else {
            index + 1
        };
        if choice == 5 {
            add_all_stats(game, 0, 20);
        } else {
            add_stat(game, choice, 20);
        }
    }
    Ok(())
}

/// 事件动作（`EventUp` / `EventDown`）结算：兼容旧接口的空实现。
///
/// 事件层改为在回合开始 / 结束时按确定规则自动结算，事件动作不再是合法动作。
pub fn resolve_event_action(_game: &mut IslandGame, _action: Action) -> IslandResult<()> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::IslandConfig;

    fn new_game(seed: u64) -> IslandGame {
        let mut game = IslandGame::new(IslandConfig {
            seed,
            search_n: 0,
            ..Default::default()
        })
        .unwrap();
        // 事件数值测试以零属性/零技能 Pt 为基线（初始属性与支援卡初始 PT 另由 game::tests 覆盖）。
        game.stats.values = [0; 5];
        game.stats.skill_pt = 0;
        game
    }

    #[test]
    fn fan_and_director_fixed_events_branch() {
        // 索引 50：粉丝 < 60,000 → 技能 Pt +20；否则获得 effect 25。
        let mut low = new_game(1);
        low.turn = FANS_EVENT_1_INDEX;
        low.fans = 59_999;
        apply_arrival_events(&mut low).unwrap();
        assert_eq!(low.stats.skill_pt, 20);
        assert!(!low.has_character_effect(25));

        let mut high = new_game(1);
        high.turn = FANS_EVENT_1_INDEX;
        high.fans = 60_000;
        apply_arrival_events(&mut high).unwrap();
        assert_eq!(high.stats.skill_pt, 0);
        assert!(high.has_character_effect(25));

        // 索引 71：粉丝 < 120,000 → 技能 Pt +20；否则获得 effect 10。
        let mut low2 = new_game(1);
        low2.turn = FANS_EVENT_2_INDEX;
        low2.fans = 119_999;
        apply_arrival_events(&mut low2).unwrap();
        assert_eq!(low2.stats.skill_pt, 20);
        let mut high2 = new_game(1);
        high2.turn = FANS_EVENT_2_INDEX;
        high2.fans = 120_000;
        apply_arrival_events(&mut high2).unwrap();
        assert!(high2.has_character_effect(10));

        // 索引 54：粉丝 < 70,000 或理事长羁绊 < 60 → 技能 Pt +25、体力 -5；否则干劲 +1。
        let mut low3 = new_game(1);
        low3.turn = FANS_AND_DIRECTOR_INDEX;
        low3.fans = 100_000;
        low3.chairman_bond = 59;
        low3.vital = 50;
        apply_arrival_events(&mut low3).unwrap();
        assert_eq!(low3.stats.skill_pt, 25);
        assert_eq!(low3.vital, 45);

        let mut high3 = new_game(1);
        high3.turn = FANS_AND_DIRECTOR_INDEX;
        high3.fans = 70_000;
        high3.chairman_bond = 60;
        high3.motivation = 3;
        apply_arrival_events(&mut high3).unwrap();
        assert_eq!(high3.stats.skill_pt, 0);
        assert_eq!(high3.motivation, 4);
    }

    #[test]
    fn positive_thinking_consumes_on_new_year_penalty() {
        let mut found = false;
        for seed in 0..2000u64 {
            let mut g = new_game(seed);
            g.turn = TURN_RECOVER_INDEX;
            g.vital = 50;
            g.motivation = 3;
            g.add_character_effect(25);
            apply_end_of_turn_events(&mut g).unwrap();
            // 只在原本落入干劲 -1 分支时验证：被 effect 25 抵销且消耗。
            if g.stats.values[SPEED] == 0 && g.vital == 50 {
                assert_eq!(g.motivation, 3);
                assert!(!g.has_character_effect(25));
                found = true;
                break;
            }
        }
        assert!(found, "样本内应出现新年抽奖降干劲分支");
    }

    #[test]
    fn ordinary_story_skip_windows_match_uma() {
        // 1 基 {1,3,25,31,37..=40,49,51,55,61..=64,>=72} → 0 基。
        for turn in [
            0usize, 2, 24, 30, 36, 37, 38, 39, 48, 50, 54, 60, 61, 62, 63, 71, 72, 77,
        ] {
            assert!(ordinary_story_skipped(turn), "turn {turn} 应跳过");
        }
        for turn in [1usize, 4, 10, 25, 31, 47, 55, 65, 70] {
            assert!(!ordinary_story_skipped(turn), "turn {turn} 应可触发");
        }
    }

    #[test]
    fn arrival_events_apply_exact_rewards() {
        // 第 25 回合（索引 24）：技能 Pt +20。
        let mut g = new_game(1);
        g.turn = TURN_SKILL_PT_INDEX;
        let before = g.stats.skill_pt;
        apply_arrival_events(&mut g).unwrap();
        assert_eq!(g.stats.skill_pt, before + 20);

        // 第 40 回合（索引 39）：力量 +10。
        let mut g = new_game(1);
        g.turn = TURN_POWER_INDEX;
        apply_arrival_events(&mut g).unwrap();
        assert_eq!(g.stats.values[POWER], 10);

        // 第 49 回合（索引 48）：回体 +30（截断至上限）。
        let mut g = new_game(1);
        g.turn = TURN_RECOVER_INDEX;
        g.vital = 50;
        apply_arrival_events(&mut g).unwrap();
        assert_eq!(g.vital, 80);
    }

    #[test]
    fn camp_end_event_gives_three_stats_plus_five() {
        let mut g = new_game(7);
        g.turn = 39;
        apply_end_of_turn_events(&mut g).unwrap();
        let raised: Vec<usize> = (0..5).filter(|&i| g.stats.values[i] == 5).collect();
        assert_eq!(raised.len(), 3);
        assert_eq!(g.stats.sum(), 15);
    }

    #[test]
    fn new_year_lottery_weight_branches() {
        // 遍历多种子，确认抽奖只落在四种结果之一且数值合法。
        let mut outcomes = [0usize; 4];
        for seed in 0..600u64 {
            let mut g = new_game(seed);
            g.turn = TURN_RECOVER_INDEX;
            g.vital = 0;
            g.motivation = 3;
            apply_end_of_turn_events(&mut g).unwrap();
            // 分支判定按速度值与兴奋度区分。
            let speed = g.stats.values[SPEED];
            if speed == 10 && g.motivation == 5 {
                outcomes[0] += 1;
            } else if speed == 5 && g.motivation == 4 {
                outcomes[1] += 1;
            } else if speed == 0 && g.motivation == 3 && g.vital == 20 {
                outcomes[2] += 1;
            } else if speed == 0 && g.motivation == 2 {
                outcomes[3] += 1;
            } else {
                panic!(
                    "未预期的新年抽奖结果: speed={} motivation={} vital={}",
                    speed, g.motivation, g.vital
                );
            }
        }
        // 148 权重下 600 次采样应覆盖全部四档。
        assert!(outcomes.iter().all(|&c| c > 0), "outcomes={outcomes:?}");
    }

    #[test]
    fn ordinary_story_support_first_reward_all_plus_four() {
        // 找到让 draw<35 的种子，验证支援卡首线奖励为全属性 +4（total 20）。
        let mut found = false;
        for seed in 0..200u64 {
            let mut g = new_game(seed);
            g.turn = 1; // 可触发回合
            if event_rng(&g, g.turn as u64 * 2).below(100) >= 35 {
                continue;
            }
            apply_ordinary_story(&mut g).unwrap();
            assert_eq!(g.ordinary_support[0], 1);
            assert_eq!(g.stats.sum(), 20);
            found = true;
            break;
        }
        assert!(found, "未找到 draw<35 的种子");
    }

    #[test]
    fn ordinary_story_trainee_skill_only_branch() {
        // 置位除 index 5 外的全部位 → 唯一可选 index 5 → 仅技能 Pt +30。
        let mut found = false;
        for seed in 0..400u64 {
            let mut g = new_game(seed);
            g.turn = 1;
            g.trainee_story_mask = 0b101_1111; // bits 0-4,6 已触发，仅剩 index 5
            let draw = event_rng(&g, g.turn as u64 * 2).below(100);
            if !(35..60).contains(&draw) {
                continue;
            }
            apply_ordinary_story(&mut g).unwrap();
            assert_eq!(g.trainee_story_count, 1);
            assert_eq!(g.stats.skill_pt, 30);
            assert_eq!(g.stats.sum(), 0);
            found = true;
            break;
        }
        assert!(found, "未找到 draw in 35..60 的种子");
    }
}
