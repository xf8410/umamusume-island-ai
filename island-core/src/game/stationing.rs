//! 岛训站位：由本回合普通训练面板映射 6 格站位（不重新抽卡）。
//!
//! 规则（对齐 UmaAiSharp `PioneerTurnRules.DrawIslandBoard` 与 `docs/mechanism.md` §4.2）：
//! - 已建成的屋外设施（Lv1+）照搬本回合普通面板对应槽的支援卡与 PJ 成员（不含理事长）。
//! - 海之家（已建成时）收拢「已到场但未落在屋外已建设施」的支援卡（友人卡优先，
//!   普通卡超出容量随机抽满）与剩余 PJ 成员，容量 5。
//! - 未建海之家时，落在未建设施或未落位的人员不参加本次岛训。
//! - 卡面词条按所在设施位的折算系数生效；得意设施且羁绊 ≥ 80 的普通卡触发友情闪彩。

use crate::data;
use crate::game::panel::TrainingPanel;
use crate::game::train::{island_train_gain_with_mods, IslandCardMods, IslandTrainContext};
use crate::rng::Rng;
use crate::types::{Facility, FacilityKind, Stats, SupportCard};
use crate::{IslandResult, NUM_FACILITIES};

/// 友情闪彩的羁绊门槛。
pub const FLASH_FRIENDSHIP: i32 = 80;
/// 海之家容量。
pub const HOUSE_CAPACITY: u8 = 5;
/// 不参加本次岛训的卡（未落位 / 未建设施且无海之家）。
pub const EXCLUDED: usize = 6;
/// 海之家超额普通卡抽取的独立随机流盐值。
pub const HOUSE_RNG_SALT: u64 = 0x484F_5553_4500_0000;

/// 单张卡参与岛训时的平值贡献（下标 0..4 五维，5=技能 Pt）。
///
/// 来源为支援卡模板的 type3..7 五维加成（羁绊≥80 时含固有 101 的额外段）与
/// type30 技能 Pt 加成；按 UmaAiSharp `TrainingNumericKernel.Island`，
/// 这些平值加成不受站位折算影响，直接加入岛训下层基础值。
fn card_contribution(card: &SupportCard) -> [i32; 6] {
    let t = data::card_template_for(card);
    let bond = card.friendship >= FLASH_FRIENDSHIP;
    let mut out = [0i32; 6];
    for (i, slot) in out.iter_mut().enumerate().take(5) {
        *slot = t.stat_bonus[i] + if bond { t.bond_stat_bonus[i] } else { 0 };
    }
    out[5] = t.skill_pt_bonus + if bond { t.bond_skill_pt_bonus } else { 0 };
    out
}

/// 岛训站位方案：卡 → 设施位下标（0..5；5=海之家，6=不参加）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StationingPlan {
    /// 每卡对应的设施位下标（与 cards 顺序一致）。
    pub assignment: [usize; 6],
    /// 折算后的卡属性贡献（下标 0..5）。
    pub card_bonus: [i32; 6],
    /// 岛训上下文（计数与闪彩标记）。
    pub ctx: IslandTrainContext,
}

/// 抽取海之家超额普通卡用的独立随机流（由种子 + 回合派生）。
pub fn house_rng(seed: u64, turn: usize) -> Rng {
    Rng::new(seed).derive(HOUSE_RNG_SALT ^ (turn as u64).wrapping_mul(0x9E37_79B9))
}

/// 由本回合训练面板映射岛训站位（规则见模块文档）。
pub fn build_stationing_plan(
    cards: &[SupportCard; 6],
    facilities: &[Facility; NUM_FACILITIES],
    panel: &TrainingPanel,
    pj_members: usize,
    rng: &mut Rng,
) -> IslandResult<StationingPlan> {
    let mut assignment = [EXCLUDED; 6];
    let mut ctx = IslandTrainContext::default();
    let mut used_mask = 0u8;
    let mut built_pj_total = 0usize;
    let mut built_outdoor = 0u8;

    // 1) 已建屋外设施：照搬面板对应槽的支援卡与 PJ 成员。
    for (st, facility) in facilities.iter().take(5).enumerate() {
        if facility.level == 0 {
            continue;
        }
        built_outdoor |= 1u8 << st;
        let mask = panel.cards[st];
        ctx.outdoor_cards_per_station[st] = panel.card_count(st) as u8;
        ctx.outdoor_pj = ctx.outdoor_pj.saturating_add(panel.pj[st]);
        built_pj_total += usize::from(panel.pj[st]);
        for (ci, _) in cards.iter().enumerate() {
            if (mask >> ci) & 1 != 0 {
                assignment[ci] = st;
                used_mask |= 1u8 << ci;
            }
        }
    }

    // 2) 海之家：收拢已到场但未落在屋外已建设施的卡 + 剩余 PJ 成员。
    let house_built = facilities[FacilityKind::SeaHouse.index()].level != 0;
    if house_built {
        let appeared = panel.appeared;
        let rest = appeared & !used_mask;
        let friend_mask: u8 = cards
            .iter()
            .enumerate()
            .filter(|(_, c)| data::card_stat_index_for(c).is_none())
            .fold(0u8, |acc, (ci, _)| acc | (1u8 << ci));
        // 友人/团队卡优先，普通卡超额随机抽满。
        let mut house_mask = rest & friend_mask;
        let ordinary_rest = rest & !friend_mask;
        let capacity = usize::from(HOUSE_CAPACITY).saturating_sub(house_mask.count_ones() as usize);
        let ordinary_count = ordinary_rest.count_ones() as usize;
        if ordinary_count <= capacity {
            house_mask |= ordinary_rest;
        } else {
            // 容量不足时按与 `Vec::swap_remove` 相同的顺序随机抽取（栈数组，零分配）。
            let mut candidates = [0usize; 6];
            let mut len = 0usize;
            for ci in 0..cards.len() {
                if (ordinary_rest >> ci) & 1 != 0 {
                    candidates[len] = ci;
                    len += 1;
                }
            }
            for _ in 0..capacity {
                let pick = rng.below(len as u64) as usize;
                let chosen = candidates[pick];
                len -= 1;
                candidates[pick] = candidates[len];
                house_mask |= 1u8 << chosen;
            }
        }
        let house_cards_count = house_mask.count_ones() as u8;
        for (ci, _) in cards.iter().enumerate() {
            if (house_mask >> ci) & 1 != 0 {
                assignment[ci] = 5;
            }
        }
        // 剩余 PJ = 总 PJ - 已在屋外已建设施的 PJ，受海之家剩余容量限制。
        let remaining_pj = pj_members.saturating_sub(built_pj_total);
        let guest_capacity = usize::from(HOUSE_CAPACITY).saturating_sub(house_cards_count as usize);
        ctx.house_cards = house_cards_count;
        ctx.house_pj = remaining_pj.min(guest_capacity) as u8;
    }

    // 3) 屋外友情闪彩：对应得意设施且羁绊 ≥ 80。
    for ci in 0..cards.len() {
        let st = assignment[ci];
        if st >= 5 {
            continue;
        }
        if (built_outdoor >> st) & 1 == 0 {
            continue;
        }
        let kind = FacilityKind::from_index(st)?;
        if data::card_stat_index_for(&cards[ci]) == kind.stat_index()
            && cards[ci].friendship >= FLASH_FRIENDSHIP
        {
            ctx.outdoor_flash[st] = true;
            ctx.outdoor_friend_cards = ctx.outdoor_friend_cards.saturating_add(1);
        }
    }
    ctx.outdoor_friendship = ctx.outdoor_flash.iter().any(|&b| b);
    ctx.friend_facilities = ctx.outdoor_flash.iter().filter(|&&b| b).count() as u8;

    // 4) 参与卡的平值贡献合计。
    let mut card_bonus = [0i32; 6];
    for (ci, &st) in assignment.iter().enumerate() {
        if st == EXCLUDED {
            continue;
        }
        let contrib = card_contribution(&cards[ci]);
        for (i, v) in contrib.iter().enumerate() {
            card_bonus[i] += v;
        }
    }

    Ok(StationingPlan {
        assignment,
        card_bonus,
        ctx,
    })
}

/// 由本回合训练面板计算岛训收益（含真实卡面词条、成长率与干劲）。
#[allow(clippy::too_many_arguments)]
pub fn island_train_gain_from_panel(
    cards: &[SupportCard; 6],
    facilities: &[Facility; NUM_FACILITIES],
    panel: &TrainingPanel,
    house_effect_bps: u32,
    growth: &[i32; 5],
    motivation: i32,
    pj_members: usize,
    rng: &mut Rng,
) -> IslandResult<(Stats, StationingPlan)> {
    let plan = build_stationing_plan(cards, facilities, panel, pj_members, rng)?;
    let house_level = facilities[FacilityKind::SeaHouse.index()].level;
    let mods = island_card_mods(cards, &plan)?;
    let gain = island_train_gain_with_mods(
        facilities,
        house_level,
        house_effect_bps,
        &plan.ctx,
        &mods,
        growth,
        motivation,
    )?;
    Ok((gain, plan))
}

/// 按站位把支援卡的训练/干劲/友情加成按设施折算系数聚合（系数 `bps/10000`，
/// 对齐 UmaAiSharp `EffectPercents` 与 `TrainingFacilityRules.EffectPercent`）。
pub fn island_card_mods(
    cards: &[SupportCard; 6],
    plan: &StationingPlan,
) -> IslandResult<IslandCardMods> {
    let mut mods = IslandCardMods {
        stat_bonus: plan.card_bonus,
        ..Default::default()
    };
    for (ci, card) in cards.iter().enumerate() {
        let st = plan.assignment.get(ci).copied().unwrap_or(EXCLUDED);
        if st == EXCLUDED {
            continue;
        }
        let kind = FacilityKind::from_index(st)?;
        let t = data::card_template_for(card);
        let bond = card.friendship >= FLASH_FRIENDSHIP;
        let matching =
            kind.is_training() && kind.stat_index() == data::card_stat_index_for(card) && bond;
        let base_train = i64::from(t.training_bonus);
        let bond_train = if bond {
            i64::from(t.bond_training_bonus)
        } else {
            0
        };
        let any_friend = plan.ctx.outdoor_friend_cards > 0;
        let friendship_113_train = if any_friend && t.unique_type == 113 && t.unique_params[1] == 8
        {
            i64::from(t.unique_params[2])
        } else {
            0
        };
        let friendship_113_mot = if any_friend && t.unique_type == 113 && t.unique_params[1] == 2 {
            i64::from(t.unique_params[2])
        } else {
            0
        };
        for i in 0..6 {
            let coeff = i64::from(data::station_coeff_bps(kind, i)?);
            // UmaAiSharp 对每个 TrainingEffectPart 分别乘站位系数并截断。
            mods.training_pct[i] += ((base_train * coeff / 10_000)
                + (bond_train * coeff / 10_000)
                + (friendship_113_train * coeff / 10_000))
                as i32;
            mods.motivation_pct[i] += ((i64::from(t.motivation_bonus) * coeff / 10_000)
                + (friendship_113_mot * coeff / 10_000))
                as i32;
            if matching {
                let base_scaled = i64::from(t.friendship_bonus) * coeff / 10_000;
                if base_scaled != 0 {
                    mods.friendship_num[i] =
                        mods.friendship_num[i].saturating_mul(100 + base_scaled);
                    mods.friendship_den[i] = mods.friendship_den[i].saturating_mul(100);
                }
                let bond_scaled = i64::from(t.bond_friendship_bonus) * coeff / 10_000;
                if bond_scaled != 0 {
                    mods.friendship_num[i] =
                        mods.friendship_num[i].saturating_mul(100 + bond_scaled);
                    mods.friendship_den[i] = mods.friendship_den[i].saturating_mul(100);
                }
            }
        }
    }
    Ok(mods)
}

/// 站位是否触发塔克在场增益（有塔克且本次被分配到任一站位）。
pub fn tucker_present_in_stationing(cards: &[SupportCard; 6], plan: &StationingPlan) -> bool {
    cards.iter().enumerate().any(|(ci, c)| {
        c.is_tucker() && plan.assignment.get(ci).copied().unwrap_or(EXCLUDED) != EXCLUDED
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{CardKind, Route};

    fn cards() -> [SupportCard; 6] {
        let kinds = [
            CardKind::Speed,
            CardKind::Stamina,
            CardKind::Power,
            CardKind::Guts,
            CardKind::Wisdom,
            CardKind::Tucker,
        ];
        core::array::from_fn(|i| SupportCard {
            kind: kinds[i],
            card_id: 0,
            friendship: 90,
            aikyo: false,
        })
    }

    fn built(stat: usize) -> [Facility; 6] {
        let mut facilities = [Facility::new(); 6];
        facilities[stat] = Facility {
            level: 3,
            route: Some(Route::Instinct),
        };
        facilities
    }

    #[test]
    fn outdoor_copies_panel_slot_and_unbuilt_goes_excluded_without_house() {
        let facilities = built(FacilityKind::Speed.index());
        let panel = TrainingPanel {
            cards: [0b0000_0001, 0b0000_0010, 0, 0, 0],
            pj: [2, 1, 0, 0, 0],
            appeared: 0b0000_0011,
            hint_mask: 0,
        };
        let mut rng = house_rng(42, 10);
        let plan = build_stationing_plan(&cards(), &facilities, &panel, 6, &mut rng).unwrap();
        assert_eq!(plan.assignment[0], FacilityKind::Speed.index());
        // 耐力卡落在未建槽位且无海之家 → 不参加。
        assert_eq!(plan.assignment[1], EXCLUDED);
        assert_eq!(plan.ctx.outdoor_cards_per_station[0], 1);
        assert_eq!(plan.ctx.outdoor_pj, 2);
        assert_eq!(plan.ctx.house_cards, 0);
        assert!(plan.ctx.outdoor_flash[0]);
        assert!(!tucker_present_in_stationing(&cards(), &plan));
    }

    #[test]
    fn sea_house_gathers_appeared_unused_cards_and_remaining_pj() {
        let mut facilities = built(FacilityKind::Speed.index());
        facilities[FacilityKind::SeaHouse.index()] = Facility {
            level: 1,
            route: None,
        };
        let panel = TrainingPanel {
            cards: [0b0000_0001, 0b0000_0010, 0b0010_0100, 0, 0],
            pj: [2, 1, 0, 0, 0],
            // 速度、耐力、力量卡到场，其中力量卡落未建槽；塔克到场但未落位。
            appeared: 0b0010_0111,
            hint_mask: 0,
        };
        let mut rng = house_rng(42, 10);
        let plan = build_stationing_plan(&cards(), &facilities, &panel, 6, &mut rng).unwrap();
        assert_eq!(plan.assignment[0], 0);
        assert_eq!(plan.assignment[1], 5); // 耐力卡收拢进海之家
        assert_eq!(plan.assignment[2], 5); // 力量卡收拢进海之家
        assert_eq!(plan.assignment[5], 5); // 塔克收拢进海之家
        assert_eq!(plan.ctx.house_cards, 3);
        // 总 PJ 6 - 屋外已建槽 2 = 4 剩余 PJ；海之家余 2 席。
        assert_eq!(plan.ctx.house_pj, 2);
    }

    #[test]
    fn card_bonus_uses_template_stat_bonuses() {
        let wisdom = SupportCard {
            kind: CardKind::Wisdom,
            card_id: 0,
            friendship: 90,
            aikyo: false,
        };
        let contrib = card_contribution(&wisdom);
        // 智力 SSR 30320 五维 type7=2，羁绊≥80 时固有 +1，SP +1。
        assert_eq!(contrib[4], 3);
        assert_eq!(contrib[5], 1);
    }

    #[test]
    fn panel_gain_exceeds_zero_bonus() {
        let mut facilities = built(FacilityKind::Speed.index());
        facilities[FacilityKind::Wisdom.index()] = Facility {
            level: 3,
            route: Some(Route::Instinct),
        };
        let panel = TrainingPanel {
            cards: [0b0000_0001, 0, 0, 0, 0b0100_0000],
            pj: [2, 0, 0, 0, 2],
            appeared: 0b0100_0001,
            hint_mask: 0,
        };
        let mut rng = house_rng(42, 10);
        let (gain, _) = island_train_gain_from_panel(
            &cards(),
            &facilities,
            &panel,
            1500,
            &[0; 5],
            4,
            6,
            &mut rng,
        )
        .unwrap();
        let plain = island_train_gain_with_mods(
            &facilities,
            0,
            1500,
            &IslandTrainContext::default(),
            &IslandCardMods::default(),
            &[0; 5],
            3,
        )
        .unwrap();
        assert!(gain.sum() > plain.sum());
    }
}
