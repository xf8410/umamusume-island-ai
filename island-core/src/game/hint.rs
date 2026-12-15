//! 支援卡 Hint：发生率、熟练路线全员 Hint、池抽取与属性奖励结算。
//!
//! 口径来源：
//! - `single_mode_hint_gain` / `support_card_effect_table`（见 `data::hint`）；
//! - UmaAiSharp `PioneerPlacementDistribution` 发生率公式、
//!   `PioneerHintRules.Draw` 池抽取、`PioneerScenario.Island.SettleTrainingHint`；
//! - 海之家 `effect_type=204, condition=9` 与评价会 `single_mode_11_check_point_eff`
//!   的 `effect_type=204, effect_value_1=9` 进入 `game.buff.hint_rate_bps`。

use crate::data::{self, hint::HINT_SKILL_COUNT, BPS_ONE};
use crate::game::stationing::{StationingPlan, EXCLUDED};
use crate::game::IslandGame;
use crate::rng::Rng;
use crate::types::{FacilityKind, Route};
use crate::IslandResult;

/// 单次 Hint 结算的建议派生流盐值。
const HINT_RNG_SALT: u64 = 0x4849_4E54_0000_0000;

/// 按「种子 + 回合 + 槽位」派生独立 Hint 随机流，避免污染主 RNG 与事件流。
fn hint_rng(game: &IslandGame, slot: u64) -> Rng {
    Rng::new(game.config.seed).derive(HINT_RNG_SALT ^ ((game.turn as u64) << 8) ^ slot)
}

/// 单张普通卡本次 Hint 发生率（万分比，`0..=10000`）。
///
/// `extra_facility_pct` 为熟练路线 Lv3 的 +200 百分点；`guaranteed` 为 Lv4/5 必出。
/// 公式：`(5000 + (100+H)(100+U)) × (100+评价会+海之家+额外) / 20_000_000`。
pub fn hint_rate_bps(
    card_id: u32,
    checkpoint_pct: i32,
    sea_house_pct: i32,
    extra_facility_pct: i32,
    guaranteed: bool,
) -> u32 {
    if guaranteed {
        return BPS_ONE;
    }
    let Some(card) = data::hint::hint_card_for(card_id) else {
        return 0;
    };
    let base = 5_000_i64
        + i64::from(100 + card.hint_rate_pct) * i64::from(100 + card.unique_hint_rate_pct);
    let factor = i64::from(100 + checkpoint_pct + sea_house_pct + extra_facility_pct);
    let numerator = (base.max(0) as u128) * (factor.max(0) as u128);
    let denominator = 20_000_000_u128;
    let capped = numerator.min(denominator);
    (capped * u128::from(BPS_ONE) / denominator) as u32
}

/// 熟练路线设施提供的 Hint 修正：`(必出, 全部领取, 额外发生率百分点)`。
///
/// master `single_mode_11_facility_effect`：
/// - Lv3 `204/200`（条件 2 合宿、3 岛训）→ 该槽发生率 +200；
/// - Lv4 `101`（条件 2/3）→ 该槽全员必出（仍随机领 1）；
/// - Lv5 `101 + 102`（条件 2/3）→ 必出且全部领取。
pub fn proficiency_hint_mod(
    kind: FacilityKind,
    route: Option<Route>,
    level: u8,
) -> (bool, bool, i32) {
    if kind == FacilityKind::SeaHouse || route != Some(Route::Proficiency) {
        return (false, false, 0);
    }
    match level {
        0..=2 => (false, false, 0),
        3 => (false, false, 200),
        4 => (true, false, 0),
        _ => (true, true, 0),
    }
}

pub(crate) fn current_checkpoint_pct(game: &IslandGame) -> i32 {
    (game.buff.hint_rate_bps / 100) as i32
}

pub(crate) fn sea_house_pct(game: &IslandGame) -> i32 {
    let level = game.facilities[FacilityKind::SeaHouse.index()].level;
    data::sea_house_effect(level)
        .map(|e| (e.hint_bps / 100) as i32)
        .unwrap_or(0)
}

/// 对指定卡执行一次 Hint 结算：羁绊 +5（封顶 100），再按池抽取技能或属性奖励。
///
/// 对齐 UmaAiSharp `PioneerHintRules.Draw`：
/// - 等级 = `1 + Σtype17(base) + Σunique101(type17, bond≥阈值)`；
/// - 数量 = `1 + Σtype33(base) + Σunique101(type33, bond≥阈值)`；
/// - 池排除已满级技能槽，`NextInt(eligible + 1)` 抽中末尾走属性奖励；
/// - 额外数量对技能分支抽不同技能，每槽等级封顶 5。
pub fn settle_card_hint(game: &mut IslandGame, card_index: usize, rng: &mut Rng) {
    let Some(card) = game.cards.get(card_index) else {
        return;
    };
    let card_id = card.card_id;
    let friendship = card.friendship;
    let Some(hint_card) = data::hint::hint_card_for(card_id) else {
        return;
    };
    game.cards[card_index].friendship = (friendship + 5).min(100);

    let mut available = [0usize; 32];
    let mut eligible = 0usize;
    for &slot in hint_card.skill_slots {
        let slot = usize::from(slot);
        if slot < HINT_SKILL_COUNT && game.hint_levels[slot] < 5 && eligible < available.len() {
            available[eligible] = slot;
            eligible += 1;
        }
    }

    // `Draw: NextInt(eligible + 1)`，抽中末尾走属性奖励。
    let mut draw = rng.below((eligible + 1) as u64) as usize;
    if draw == eligible {
        apply_attribute_reward(game, hint_card.attr_reward);
        return;
    }

    let (level_gain, count) = hint_draw_bonuses(game, card_index);
    let level_gain = level_gain.clamp(1, 5);
    let count = count.max(1) as usize;
    let mut applied = 0i32;
    for i in 0..count {
        let need = (level_gain - applied).min(5 - i32::from(game.hint_levels[available[draw]]));
        if need > 0 {
            let slot = available[draw];
            let next = i32::from(game.hint_levels[slot]) + need;
            game.hint_levels[slot] = next.clamp(0, 5) as u8;
            applied += need;
        }
        eligible = eligible.saturating_sub(1);
        available[draw] = available[eligible];
        if applied >= level_gain || eligible == 0 || i + 1 == count {
            break;
        }
        draw = rng.below(eligible as u64) as usize;
    }
    game.card_hint_totals[card_index] =
        game.card_hint_totals[card_index].saturating_add(applied.clamp(0, 255) as u8);
}

/// 当前卡的 Hint 等级增量与抽取数量（含羁绊触发的固有 101 type17/33）。
fn hint_draw_bonuses(game: &IslandGame, card_index: usize) -> (i32, i32) {
    let card = &game.cards[card_index];
    let tpl = data::card_template_for(card);
    let mut level = 1 + i32::from(tpl.hint_level_bonus);
    let mut count = 1 + i32::from(tpl.hint_count_bonus);
    if tpl.unique_type == 101 {
        let p = tpl.unique_params;
        if card.friendship >= p[1] {
            for (kind, value) in [(p[2], p[3]), (p[4], p[5])] {
                if kind == 17 {
                    level += value;
                } else if kind == 33 {
                    count += value;
                }
            }
        }
    }
    (level, count)
}

fn apply_attribute_reward(game: &mut IslandGame, reward: [i32; 6]) {
    for (stat, &raw) in reward.iter().take(5).enumerate() {
        if raw <= 0 {
            continue;
        }
        let cur = game.stats.values[stat];
        let gained = data::apply_stat_gain(cur, raw, game.stat_limits[stat]);
        game.stats.values[stat] = cur + gained;
    }
    if reward[5] > 0 {
        game.stats.skill_pt = game.stats.skill_pt.saturating_add(reward[5]);
    }
}

/// 普通支援卡掩码（排除友人/团队卡位；对齐 `ordinarySupportMask`）。
fn ordinary_mask(game: &IslandGame) -> u8 {
    game.cards
        .iter()
        .enumerate()
        .filter(|(_, c)| !c.is_tucker())
        .fold(0u8, |acc, (ci, _)| acc | (1u8 << ci))
}

/// 熟练路线 Lv3 的额外 Hint 条件概率（对齐 `SampleExtraHint`）：
/// 在未命中的前提下按 `base × extra / ((1-base) × (100+评价会+海之家))` 补抽。
fn sample_extra_hint(game: &IslandGame, card_id: u32, extra_pct: i32, rng: &mut Rng) -> bool {
    let cp = current_checkpoint_pct(game);
    let sea = sea_house_pct(game);
    let base = u64::from(hint_rate_bps(card_id, cp, sea, 0, false));
    if base == 0 || extra_pct <= 0 {
        return false;
    }
    let denom = (10_000 - base).saturating_mul((100 + cp + sea).max(1) as u64);
    if denom == 0 {
        return false;
    }
    let prob = (base * extra_pct as u64 * 10_000 / denom).min(10_000) as u32;
    rng.chance_bps(prob)
}

/// 对掩码中的卡执行 Hint 结算：`all=false` 时随机领 1 张，否则全部领取。
fn settle_hint_mask(game: &mut IslandGame, mut mask: u8, all: bool, rng: &mut Rng) {
    mask &= ordinary_mask(game);
    if mask == 0 {
        return;
    }
    let mut cards = [0usize; 6];
    let mut len = 0usize;
    for ci in 0..game.cards.len().min(6) {
        if (mask >> ci) & 1 != 0 {
            cards[len] = ci;
            len += 1;
        }
    }
    if len == 0 {
        return;
    }
    if !all && len > 1 {
        let pick = rng.below(len as u64) as usize;
        cards[0] = cards[pick];
        len = 1;
    }
    for &ci in cards.iter().take(len) {
        settle_card_hint(game, ci, rng);
    }
}

/// 普通训练成功后的 Hint 结算：本槽所有带 Hint 标记的普通卡中随机领 1 张。
pub fn settle_normal_training_hint(game: &mut IslandGame, stat: usize) -> IslandResult<()> {
    let Some(slot_mask) = game.panel.cards.get(stat).copied() else {
        return Ok(());
    };
    let mask = game.panel.hint_mask & slot_mask;
    let mut rng = hint_rng(game, stat as u64);
    settle_hint_mask(game, mask, false, &mut rng);
    Ok(())
}

/// 合宿训练成功后的 Hint 结算：本槽带 Hint 标记的普通卡随机领 1 张；
/// 熟练路线 Lv3 补额外概率，Lv4/5 本槽全员必出，Lv5 全部领取。
pub fn settle_camp_training_hint(game: &mut IslandGame, stat: usize) -> IslandResult<()> {
    let Some(slot_mask) = game.panel.cards.get(stat).copied() else {
        return Ok(());
    };
    let kind = FacilityKind::from_index(stat)?;
    let facility = game.facilities[kind.index()];
    let (guaranteed, all, extra) = proficiency_hint_mod(kind, facility.route, facility.level);
    let ordinary = ordinary_mask(game);
    let slot_ordinary = slot_mask & ordinary;
    let mut mask = game.panel.hint_mask & slot_ordinary;
    if guaranteed {
        mask |= slot_ordinary;
    } else if extra > 0 {
        for ci in 0..game.cards.len().min(6) {
            let bit = 1u8 << ci;
            if slot_ordinary & bit != 0 && mask & bit == 0 {
                let card_id = game.cards[ci].card_id;
                let mut extra_rng = rng_for(game, (16 + stat as u64) ^ ((ci as u64) << 12));
                if sample_extra_hint(game, card_id, extra, &mut extra_rng) {
                    mask |= bit;
                }
            }
        }
    }
    let mut rng = hint_rng(game, 16 + stat as u64);
    settle_hint_mask(game, mask, all, &mut rng);
    Ok(())
}

fn rng_for(game: &IslandGame, slot: u64) -> Rng {
    hint_rng(game, slot)
}

/// 岛训后的 Hint 结算：全站位带 Hint 标记的普通卡参与；
/// 熟练路线 Lv3 补额外概率、Lv4/5 该设施全员必出；Lv5 该设施先全领，其余随机领 1 张。
pub fn settle_island_training_hint(
    game: &mut IslandGame,
    plan: &StationingPlan,
) -> IslandResult<()> {
    let mut rng = hint_rng(game, 32);
    let ordinary = ordinary_mask(game);
    let mut mask = 0u8;
    for ci in 0..game.cards.len().min(6) {
        let bit = 1u8 << ci;
        let station = plan.assignment.get(ci).copied().unwrap_or(EXCLUDED);
        if ordinary & bit != 0 && station != EXCLUDED && game.panel.hint_mask & bit != 0 {
            mask |= bit;
        }
    }

    let mut all_mask = 0u8;
    for ci in 0..game.cards.len().min(6) {
        let bit = 1u8 << ci;
        let station = plan.assignment.get(ci).copied().unwrap_or(EXCLUDED);
        if ordinary & bit == 0 || station >= 5 {
            continue;
        }
        let kind = FacilityKind::from_index(station)?;
        let facility = game.facilities[kind.index()];
        let (guaranteed, all, extra) = proficiency_hint_mod(kind, facility.route, facility.level);
        if guaranteed {
            mask |= bit;
        } else if extra > 0 && mask & bit == 0 {
            let card_id = game.cards[ci].card_id;
            let mut extra_rng = rng_for(game, 32 + ci as u64);
            if sample_extra_hint(game, card_id, extra, &mut extra_rng) {
                mask |= bit;
            }
        }
        if all {
            all_mask |= bit;
        }
    }

    settle_hint_mask(game, all_mask, true, &mut rng);
    settle_hint_mask(game, mask & !all_mask, false, &mut rng);
    Ok(())
}

/// 卡面 Hint 概率与抽取单元测试。
#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::IslandConfig;

    fn new_game(seed: u64) -> IslandGame {
        IslandGame::new(IslandConfig {
            seed,
            search_n: 0,
            ..Default::default()
        })
        .unwrap()
    }

    #[test]
    fn hint_rate_matches_uma_formula() {
        // 30326: H=100,U=0；无评价会/海之家/设施修正 → (5000+200*100)*100/20M = 12.5%。
        assert_eq!(hint_rate_bps(30326, 0, 0, 0, false), 1_250);
        // 评价会 +20、海之家 Lv2 +100 → factor=220 → 27.5%。
        assert_eq!(hint_rate_bps(30326, 20, 100, 0, false), 2_750);
        // Lv3 熟练 +200 → factor=300 → 37.5%。
        assert_eq!(hint_rate_bps(30326, 0, 0, 200, false), 3_750);
        assert_eq!(hint_rate_bps(30326, 0, 0, 0, true), BPS_ONE);
    }

    #[test]
    fn proficiency_hint_modes_follow_master() {
        assert_eq!(
            proficiency_hint_mod(FacilityKind::Speed, Some(Route::Proficiency), 2),
            (false, false, 0)
        );
        assert_eq!(
            proficiency_hint_mod(FacilityKind::Speed, Some(Route::Proficiency), 3),
            (false, false, 200)
        );
        assert_eq!(
            proficiency_hint_mod(FacilityKind::Speed, Some(Route::Proficiency), 4),
            (true, false, 0)
        );
        assert_eq!(
            proficiency_hint_mod(FacilityKind::Speed, Some(Route::Proficiency), 5),
            (true, true, 0)
        );
        assert_eq!(
            proficiency_hint_mod(FacilityKind::Speed, Some(Route::Instinct), 5),
            (false, false, 0)
        );
    }

    #[test]
    fn settle_card_hint_adds_bond_and_can_hit_attribute_branch() {
        // 找一局让属性分支（抽中 eligible）命中的种子。
        let mut hit_attr = false;
        for seed in 0..400u64 {
            let mut g = new_game(seed);
            g.stats.values = [0; 5];
            let bond0 = g.cards[0].friendship;
            let mut rng = hint_rng(&g, 0);
            settle_card_hint(&mut g, 0, &mut rng);
            assert_eq!(g.cards[0].friendship, (bond0 + 5).min(100));
            if g.stats.values[0] == 6 && g.stats.values[2] == 2 {
                hit_attr = true;
                break;
            }
        }
        assert!(hit_attr, "样本内应出现属性奖励分支");
    }

    #[test]
    fn skill_hint_levels_cap_at_five() {
        let mut g = new_game(1);
        for _ in 0..20 {
            let mut rng = hint_rng(&g, 0);
            settle_card_hint(&mut g, 0, &mut rng);
        }
        assert!(g.hint_levels.iter().all(|&lv| lv <= 5));
    }

    #[test]
    fn island_hint_settlement_only_touches_ordinary_cards() {
        let mut g = new_game(5);
        let facilities = [crate::types::Facility {
            level: 5,
            route: Some(Route::Proficiency),
        }; 6];
        let panel = crate::game::panel::TrainingPanel {
            cards: [0b0001_1111, 0, 0, 0, 0],
            pj: [0; 5],
            appeared: 0b0001_1111,
            hint_mask: 0b0001_1111,
        };
        let mut rng = crate::game::stationing::house_rng(g.config.seed, g.turn);
        let plan = crate::game::stationing::build_stationing_plan(
            &g.cards,
            &facilities,
            &panel,
            g.pj_members,
            &mut rng,
        )
        .unwrap();
        let tucker_bond = g.cards[5].friendship;
        settle_island_training_hint(&mut g, &plan).unwrap();
        assert_eq!(g.cards[5].friendship, tucker_bond);
    }
}
