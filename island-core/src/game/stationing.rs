//! 岛训站位贪心：按卡面词条折算系数把支援卡分配到最优设施位，最大化岛训收益。
//!
//! 规则（见 `docs/mechanism.md` §4.2/4.3）：
//! - 6 格站位 = 5 屋外训练设施 + 1 海之家，由本回合普通面板映射。
//! - 卡面词条按所在设施位的折算系数分别生效（先乘系数向下取整再合并）。
//! - 站在得意设施且羁绊 ≥ 80 的普通卡触发友情闪彩。
//! - 海之家收纳未建屋外设施格 / 面板缺席的人（本模型简化为容量分配）。

use crate::data::{self, BPS_ONE};
use crate::game::train::{island_train_gain_with_bonus, IslandTrainContext};
use crate::types::{CardKind, Facility, FacilityKind, Stats, SupportCard};
use crate::{IslandResult, NUM_FACILITIES};

/// 每张普通支援卡的「基础词条强度」（示意值：可理解为该卡训练效果带来的属性量级）。
pub const CARD_BASE_CONTRIBUTION: i32 = 12;
/// 友情闪彩的羁绊门槛。
pub const FLASH_FRIENDSHIP: i32 = 80;
/// 海之家容量。
pub const HOUSE_CAPACITY: u8 = 5;

/// 单张卡在指定站位的折算贡献（下标 0..4 五维，5=技能Pt）。
///
/// 卡的基础贡献只作用于其得意属性与技能 Pt，按站位折算系数折算、向下取整。
fn card_contribution(card: &SupportCard, station: FacilityKind) -> [i32; 6] {
    let mut out = [0i32; 6];
    let stat = match data::card_stat_index(card.kind) {
        Some(s) => s,
        None => return out, // 塔克/友人无直接属性词条（其价值在得意率）。
    };
    let coeff = data::station_coeff_bps(station, stat).unwrap_or(0);
    // 得意属性按站位系数折算。
    out[stat] = (i64::from(CARD_BASE_CONTRIBUTION) * i64::from(coeff) / i64::from(BPS_ONE)) as i32;
    // 技能 Pt：海之家/训练设施各有折算系数，取该站位的 SP 系数。
    let sp_coeff = data::station_coeff_bps(station, 5).unwrap_or(0);
    out[5] =
        (i64::from(CARD_BASE_CONTRIBUTION) / 2 * i64::from(sp_coeff) / i64::from(BPS_ONE)) as i32;
    out
}

/// 单张卡在某站位的标量评分（用于贪心排序）：折算贡献总和 + 闪彩加成。
fn placement_score(card: &SupportCard, station: FacilityKind) -> i32 {
    let contrib = card_contribution(card, station);
    let sum: i32 = contrib.iter().sum();
    let flash = if station.is_training()
        && station.stat_index() == data::card_stat_index(card.kind)
        && card.friendship >= FLASH_FRIENDSHIP
    {
        8 // 闪彩的额外价值（启发式）
    } else {
        0
    };
    sum + flash
}

/// 最优站位方案：卡 → 设施位下标（0..5；5=海之家）。塔克等友人卡尽量放海之家。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StationingPlan {
    /// 每卡对应的设施位下标（与 cards 顺序一致）。
    pub assignment: Vec<usize>,
    /// 折算后的卡属性贡献（下标 0..5）。
    pub card_bonus: [i32; 6],
    /// 岛训上下文（计数与闪彩标记）。
    pub ctx: IslandTrainContext,
}

/// 计算给定卡组与设施状态下的最优岛训站位。
///
/// 采用贪心：按「最大站位评分差」降序处理卡（差 = 首选站位分 − 次选站位分，
/// 差大者优先锁定），每卡选当前剩余容量下评分最高的已建设施位（海之家始终可用）。
pub fn optimize_stationing(
    cards: &[SupportCard; 6],
    facilities: &[Facility; NUM_FACILITIES],
) -> IslandResult<StationingPlan> {
    // 可用屋外设施位（已建成 Lv≥1）。
    let available: Vec<usize> = (0..5).filter(|&i| facilities[i].level >= 1).collect();

    // 为每张卡计算各站位评分与首选/次选差。
    let mut order: Vec<usize> = (0..cards.len()).collect();
    let mut best_station: Vec<usize> = vec![5; cards.len()]; // 默认海之家。
    let mut urgency: Vec<i32> = vec![0; cards.len()];
    for (ci, card) in cards.iter().enumerate() {
        let mut best = (i32::MIN, 5usize);
        let mut scores = Vec::new();
        for &idx in available.iter() {
            let kind = FacilityKind::from_index(idx)?;
            let s = placement_score(card, kind);
            scores.push(s);
            if s > best.0 {
                best = (s, idx);
            }
        }
        let house_score = placement_score(card, FacilityKind::SeaHouse);
        scores.push(house_score);
        if house_score > best.0 {
            best = (house_score, 5);
        }
        best_station[ci] = best.1;
        // 差 = 最高分 − 次高分。
        scores.sort_unstable_by(|a, b| b.cmp(a));
        urgency[ci] = scores[0] - *scores.get(1).unwrap_or(&0);
    }

    // 差大者优先锁定站位。
    order.sort_by(|&a, &b| urgency[b].cmp(&urgency[a]));

    let mut station_cards = [0u8; 6]; // 每站位的卡数（5=海之家）。
    let mut assignment = vec![5usize; cards.len()];
    for ci in order {
        let card = &cards[ci];
        // 在首选站位与海之家之间选容量允许且评分更高者。
        let pref = best_station[ci];
        let choices = if pref == 5 {
            vec![5usize]
        } else {
            vec![pref, 5]
        };
        let mut chosen = 5usize;
        let mut chosen_score = i32::MIN;
        for &st in choices.iter() {
            let cap = if st == 5 {
                HOUSE_CAPACITY
            } else {
                5 // 每屋外设施格最多 5 人（机制：单槽上限 5）。
            };
            if station_cards[st] >= cap {
                continue;
            }
            let kind = FacilityKind::from_index(st)?;
            let score = placement_score(card, kind);
            if score > chosen_score {
                chosen_score = score;
                chosen = st;
            }
        }
        assignment[ci] = chosen;
        station_cards[chosen] += 1;
    }

    // 汇总卡折算贡献。
    let mut card_bonus = [0i32; 6];
    for (ci, &st) in assignment.iter().enumerate() {
        let contrib = card_contribution(&cards[ci], FacilityKind::from_index(st)?);
        for (i, v) in contrib.iter().enumerate() {
            card_bonus[i] += v;
        }
    }

    // 构造岛训上下文：屋外计数、海之家人数、闪彩标记。
    let mut ctx = IslandTrainContext::default();
    for &st in assignment.iter() {
        if st == 5 {
            ctx.house_cards += 1;
        } else {
            ctx.outdoor_cards_per_station[st] += 1;
        }
    }
    for (st, &cnt) in ctx.outdoor_cards_per_station.iter().enumerate() {
        if cnt == 0 {
            continue;
        }
        let kind = FacilityKind::from_index(st)?;
        // 只要有卡站该位且其中包含得意卡（简化：以卡组是否存在对应属性卡判定）。
        let has_flash = cards.iter().any(|c| {
            data::card_stat_index(c.kind) == kind.stat_index() && c.friendship >= FLASH_FRIENDSHIP
        });
        ctx.outdoor_flash[st] = has_flash;
    }
    ctx.outdoor_friendship = ctx.outdoor_flash.iter().any(|&b| b);

    Ok(StationingPlan {
        assignment,
        card_bonus,
        ctx,
    })
}

/// 由站位方案计算岛训收益（调用带卡折算的收益函数）。
pub fn island_train_gain_optimized(
    cards: &[SupportCard; 6],
    facilities: &[Facility; NUM_FACILITIES],
    house_effect_bps: u32,
) -> IslandResult<(Stats, StationingPlan)> {
    let plan = optimize_stationing(cards, facilities)?;
    let house_level = facilities[FacilityKind::SeaHouse.index()].level;
    let gain = island_train_gain_with_bonus(
        facilities,
        house_level,
        house_effect_bps,
        &plan.ctx,
        &plan.card_bonus,
    )?;
    Ok((gain, plan))
}

/// 站位是否触发塔克在场增益（编成中有塔克且被分配了站位即算在场）。
pub fn tucker_present_in_stationing(cards: &[SupportCard; 6]) -> bool {
    cards.iter().any(|c| matches!(c.kind, CardKind::Tucker))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::Route;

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
            friendship: 90,
            aikyo: false,
        })
    }

    #[test]
    fn speed_card_prefers_speed_station() {
        let mut facilities = [Facility::new(); 6];
        facilities[FacilityKind::Speed.index()] = Facility {
            level: 3,
            route: Some(Route::Instinct),
        };
        let plan = optimize_stationing(&cards(), &facilities).unwrap();
        // 速度卡（index 0）应被分配到速度设施位（index 0）。
        assert_eq!(plan.assignment[0], FacilityKind::Speed.index());
    }

    #[test]
    fn card_bonus_reflects_station_coeff() {
        // 智力卡在智力设施（系数 1.00）贡献 > 在速度设施（系数 0）。
        let in_wisdom = card_contribution(
            &SupportCard {
                kind: CardKind::Wisdom,
                friendship: 90,
                aikyo: false,
            },
            FacilityKind::Wisdom,
        );
        let in_speed = card_contribution(
            &SupportCard {
                kind: CardKind::Wisdom,
                friendship: 90,
                aikyo: false,
            },
            FacilityKind::Speed,
        );
        assert!(in_wisdom[4] > in_speed[4]);
    }

    #[test]
    fn optimized_gain_beats_zero_card_bonus() {
        let mut facilities = [Facility::new(); 6];
        facilities[FacilityKind::Speed.index()] = Facility {
            level: 3,
            route: Some(Route::Instinct),
        };
        facilities[FacilityKind::Wisdom.index()] = Facility {
            level: 3,
            route: Some(Route::Instinct),
        };
        let (optimized, _) = island_train_gain_optimized(&cards(), &facilities, 1500).unwrap();
        let ctx = IslandTrainContext::default();
        let plain = island_train_gain_with_bonus(&facilities, 0, 1500, &ctx, &[0; 6]).unwrap();
        assert!(optimized.sum() >= plain.sum());
    }

    #[test]
    fn tucker_presence_detected() {
        assert!(tucker_present_in_stationing(&cards()));
    }
}
