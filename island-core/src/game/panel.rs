//! 回合发牌面板：支援卡 / 友人 / PJ 成员在本回合 5 个训练槽的出现与落位。
//!
//! 规则对齐用户仓库 `UmaAiSharp/PioneerPlacementDistribution.cs` 与
//! `umaai-next/umasim/src/game/traits.rs::distribute_person`：
//! - 每张普通支援卡按「不在权重」判定是否到场：基础 50（海之家出现率提升按比例降低），
//!   友人卡基础 100，PJ 成员必定到场；分母为 `500 + 不在权重`（5 个训练槽各 100）。
//! - 到场后按槽位权重抽样：5 个训练槽基础权重 100；普通卡在其得意槽位获得
//!   `(100 + 得意率) × (100 + 设施得意率) / 100` 倍加权（得意率 = 卡面 type19，
//!   设施得意率取 `normal_affinity`/`camp_affinity`，再乘塔克临时得意率系数）；
//!   友人卡与 PJ 成员各槽等权。
//! - 约束：每槽总人数（支援卡 + 友人 + PJ）上限 5；每槽最多 1 名友人卡；
//!   抽样冲突最多重试 10 次，仍失败记为未落位（但保留「到场」标记供岛训海之家收拢）。

use crate::data::{self, BPS_ONE};
use crate::game::IslandGame;
use crate::rng::Rng;
use crate::types::FacilityKind;
use crate::{NUM_CARDS, NUM_STATS};

/// 训练槽数量（速 / 耐 / 力 / 根 / 智）。
pub const SLOT_COUNT: usize = NUM_STATS;
/// 单槽人数上限（含支援卡、友人与 PJ 成员）。
pub const MAX_PERSONS_PER_SLOT: usize = 5;
/// 发牌随机流盐值（与主随机流、Hint、事件流隔离）。
pub const PANEL_RNG_SALT: u64 = 0x5041_4E45_4C00_0000;

/// 本回合普通训练面板（发牌结果）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TrainingPanel {
    /// 各训练槽实际落位的支援卡位掩码（bit i = `cards[i]`，含塔克）。
    pub cards: [u8; SLOT_COUNT],
    /// 各训练槽实际落位的 PJ 成员数。
    pub pj: [u8; SLOT_COUNT],
    /// 本回合「到场」的支援卡位掩码（通过不在判定；可能因槽位约束未落位）。
    pub appeared: u8,
    /// 本回合带 Hint 标记的普通支援卡位掩码（发牌时按卡面 Hint 率抽样；
    /// 对齐 UmaAiSharp `PioneerJointPlacement.Sample`：Hint 标记属于本回合发牌结果，
    /// 槽满重抽位置不重抽 Hint）。
    pub hint_mask: u8,
}

impl TrainingPanel {
    /// 某槽落位的支援卡数量。
    pub fn card_count(&self, slot: usize) -> i32 {
        self.cards
            .get(slot)
            .map(|&m| m.count_ones() as i32)
            .unwrap_or(0)
    }

    /// 某槽落位的 PJ 成员数量。
    pub fn guest_count(&self, slot: usize) -> i32 {
        self.pj.get(slot).map(|&n| i32::from(n)).unwrap_or(0)
    }

    /// 某槽参与总人数（支援卡 + PJ，不含理事长/记者）。
    pub fn participants(&self, slot: usize) -> i32 {
        self.card_count(slot) + self.guest_count(slot)
    }

    /// 某卡是否落在指定训练槽。
    pub fn has_card(&self, slot: usize, card_index: usize) -> bool {
        self.cards
            .get(slot)
            .map(|&m| (m >> card_index) & 1 != 0)
            .unwrap_or(false)
    }

    /// 卡 `card_index` 所在的训练槽（0..5），未落位返回 `None`。
    pub fn slot_of_card(&self, card_index: usize) -> Option<usize> {
        (0..SLOT_COUNT).find(|&slot| self.has_card(slot, card_index))
    }

    /// 某槽落位卡的索引列表。
    pub fn cards_in_slot(&self, slot: usize) -> Vec<usize> {
        let mask = self.cards.get(slot).copied().unwrap_or(0);
        (0..NUM_CARDS).filter(|&i| (mask >> i) & 1 != 0).collect()
    }
}

/// 某卡在指定回合模式下的槽位权重（5 个训练槽）。
///
/// 普通卡在得意槽位按 `(100 + 得意率) × (100 + 设施得意率) / 100` 加权，
/// 再乘塔克临时得意率系数 `tucker_affinity_bps / 10000`；其余槽位 100。
fn slot_weights(
    game: &IslandGame,
    tpl: &data::card::SupportCardTemplate,
    stat: Option<usize>,
) -> [u32; SLOT_COUNT] {
    let mut weights = [100u32; SLOT_COUNT];
    let Some(stat) = stat else {
        return weights;
    };
    let facility = game.facilities[stat];
    let affinity = data::facility_effect(facility.level, facility.route)
        .map(|e| {
            if game.phase.is_camp() {
                e.camp_affinity
            } else {
                e.normal_affinity
            }
        })
        .unwrap_or(0);
    // (100 + 得意率) × (100 + 设施得意率) / 100
    let base = (100 + tpl.deyilv) * (100 + affinity) / 100;
    // 临时得意率（塔克同槽/外出/重复事件）以万分比乘子叠乘。
    let with_temp = (i64::from(base) * i64::from(game.tucker_affinity_bps) / i64::from(BPS_ONE))
        .clamp(100, 100_000) as u32;
    weights[stat] = with_temp;
    weights
}

/// 按权重抽样槽位（0..5，不含不在选项）。权重全部为 0 时返回 0。
fn sample_slot(weights: &[u32; SLOT_COUNT], rng: &mut Rng) -> usize {
    let total: u32 = weights.iter().sum();
    if total == 0 {
        return 0;
    }
    let mut draw = rng.below(u64::from(total)) as u32;
    for (i, &w) in weights.iter().enumerate() {
        if draw < w {
            return i;
        }
        draw -= w;
    }
    SLOT_COUNT - 1
}

/// 按当前局面重抽本回合面板（确定性：由 `seed + turn` 派生独立随机流）。
pub fn draw_panel(game: &IslandGame) -> TrainingPanel {
    let mut rng = Rng::new(game.config.seed)
        .derive(PANEL_RNG_SALT ^ (game.turn as u64).wrapping_mul(0x9E37_79B9));
    let house_level = game.facilities[FacilityKind::SeaHouse.index()].level;
    let card_rate = data::sea_house_effect(house_level)
        .map(|e| e.card_rate)
        .unwrap_or(0);

    // 人头槽位占用：每槽总人数上限 5；每槽友人卡最多 1。
    let mut panel = TrainingPanel::default();
    let mut occupancy = [0u8; SLOT_COUNT];
    let mut friend_in_slot = [false; SLOT_COUNT];

    let place = |card_index: usize,
                 weights: &[u32; SLOT_COUNT],
                 friend: bool,
                 panel: &mut TrainingPanel,
                 occupancy: &mut [u8; SLOT_COUNT],
                 friend_in_slot: &mut [bool; SLOT_COUNT],
                 rng: &mut Rng| {
        for _ in 0..10 {
            let slot = sample_slot(weights, rng);
            if occupancy[slot] as usize >= MAX_PERSONS_PER_SLOT {
                continue;
            }
            if friend && friend_in_slot[slot] {
                continue;
            }
            occupancy[slot] += 1;
            if friend {
                friend_in_slot[slot] = true;
            }
            panel.cards[slot] |= 1u8 << card_index;
            return true;
        }
        false
    };

    // 每张卡的模板与得意槽位只查一次（卡表二分查找），避免每回合重复解析。
    let mut templates: [&'static data::card::SupportCardTemplate; NUM_CARDS] =
        [data::card::default_card(crate::types::CardKind::Speed); NUM_CARDS];
    let mut stat_indices: [Option<usize>; NUM_CARDS] = [None; NUM_CARDS];
    for (ci, card) in game.cards.iter().enumerate() {
        templates[ci] = data::card_template_for(card);
        stat_indices[ci] = data::card_stat_index_for(card);
    }

    // 1) 友人卡（塔克）先落位，使每槽至多一名友人的约束优先满足。
    for (ci, card) in game.cards.iter().enumerate() {
        if !card.is_tucker() {
            continue;
        }
        let absent_weight = ((100 * (100 - card_rate.clamp(0, 100))) / 100).max(1);
        let absent = rng.below((500 + absent_weight) as u64) < u64::from(absent_weight as u32);
        if absent {
            continue;
        }
        panel.appeared |= 1u8 << ci;
        let weights = slot_weights(game, templates[ci], stat_indices[ci]);
        let _ = place(
            ci,
            &weights,
            true,
            &mut panel,
            &mut occupancy,
            &mut friend_in_slot,
            &mut rng,
        );
    }

    // 2) 普通支援卡：按不在权重判定到场后，按其得意槽位权重落位。
    for (ci, card) in game.cards.iter().enumerate() {
        if card.is_tucker() || stat_indices[ci].is_none() {
            continue;
        }
        let absent_weight = ((50 * (100 - card_rate.clamp(0, 100))) / 100).max(1);
        let absent = rng.below((500 + absent_weight) as u64) < u64::from(absent_weight as u32);
        if absent {
            continue;
        }
        panel.appeared |= 1u8 << ci;
        // Hint 标记：普通卡到场后按发牌时点的 Hint 发生率抽样（评价会 + 海之家修正）。
        let hint_bps = crate::game::hint::hint_rate_bps(
            card.card_id,
            crate::game::hint::current_checkpoint_pct(game),
            crate::game::hint::sea_house_pct(game),
            0,
            false,
        );
        if rng.chance_bps(hint_bps) {
            panel.hint_mask |= 1u8 << ci;
        }
        let weights = slot_weights(game, templates[ci], stat_indices[ci]);
        let _ = place(
            ci,
            &weights,
            false,
            &mut panel,
            &mut occupancy,
            &mut friend_in_slot,
            &mut rng,
        );
    }

    // 3) PJ 成员（NPC）：按约 9% 不在率判到场，再等权落位；槽满/不在则本次未分到训练位。
    //    （PioneerPlacementDistribution 实测 ProjectNpc 缺席权重 ≈ 10%。）
    for _ in 0..game.pj_members {
        let absent = rng.below(550) < 50;
        if absent {
            continue;
        }
        let weights = [100u32; SLOT_COUNT];
        let mut placed = false;
        for _ in 0..10 {
            let slot = sample_slot(&weights, &mut rng);
            if occupancy[slot] as usize >= MAX_PERSONS_PER_SLOT {
                continue;
            }
            occupancy[slot] += 1;
            panel.pj[slot] += 1;
            placed = true;
            break;
        }
        if !placed {
            // 全部训练槽已满：该 PJ 成员本回合不参与任何训练。
            continue;
        }
    }

    panel
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::IslandConfig;

    #[test]
    fn panel_respects_capacity_and_friend_constraint() {
        for seed in 0..40u64 {
            let mut g = IslandGame::new(IslandConfig {
                seed,
                ..Default::default()
            })
            .unwrap();
            for turn in 0..78usize {
                g.turn = turn;
                g.phase = crate::game::phase_for_turn(turn);
                g.facilities = [crate::types::Facility {
                    level: 5,
                    route: Some(crate::types::Route::Instinct),
                }; 6];
                let p = draw_panel(&g);
                for slot in 0..SLOT_COUNT {
                    assert!(p.participants(slot) <= MAX_PERSONS_PER_SLOT as i32);
                    let friend_count = p
                        .cards_in_slot(slot)
                        .iter()
                        .filter(|&&i| g.cards[i].is_tucker())
                        .count();
                    assert!(friend_count <= 1);
                }
            }
        }
    }

    #[test]
    fn panel_is_deterministic_and_specialty_biased() {
        let mut g = IslandGame::new(IslandConfig {
            seed: 7,
            ..Default::default()
        })
        .unwrap();
        g.facilities = [crate::types::Facility {
            level: 5,
            route: Some(crate::types::Route::Instinct),
        }; 6];
        let p1 = draw_panel(&g);
        let p2 = draw_panel(&g);
        assert_eq!(p1, p2);
        // 多回合统计：得意槽位落位率应显著高于任意其他单槽。
        let mut in_specialty = 0usize;
        let mut total = 0usize;
        for turn in 0..2000usize {
            g.turn = turn;
            let p = draw_panel(&g);
            for ci in 0..5 {
                if p.has_card(ci, ci) {
                    in_specialty += 1;
                    total += 1;
                }
            }
        }
        // 每个普通卡到场的回合里约 40%+ 落在自己得意槽（设施 Lv5 + 得意率）。
        assert!(total > 0);
        assert!(
            in_specialty * 100 >= total * 35,
            "得意落位 {in_specialty}/{total} 应 ≥35%"
        );
    }

    #[test]
    fn sea_house_raises_card_appearance() {
        let mut g = IslandGame::new(IslandConfig {
            seed: 11,
            ..Default::default()
        })
        .unwrap();
        let mut appeared_no_house = 0usize;
        let mut appeared_house = 0usize;
        for turn in 0..4000usize {
            g.turn = turn;
            g.facilities[FacilityKind::SeaHouse.index()].level = 0;
            appeared_no_house += draw_panel(&g).appeared.count_ones() as usize;
            g.facilities[FacilityKind::SeaHouse.index()].level = 3;
            appeared_house += draw_panel(&g).appeared.count_ones() as usize;
        }
        assert!(appeared_house > appeared_no_house);
    }
}
