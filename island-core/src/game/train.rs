//! 训练结算：普通训练、岛训练（SS）双层收益、友情闪彩与羁绊/发展 Pt 后置结算。

use crate::data::{self, BPS_ONE};
use crate::types::{CardKind, FacilityKind, Stats, TuckerAffinitySource};
use crate::{IslandError, IslandResult, NUM_STATS};

/// 双倍封顶：单层最多 100（单项单次最高 +200）。
pub const LAYER_CAP: i32 = 100;

/// 岛训练的结算输入（站位信息由普通面板映射而来）。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct IslandTrainContext {
    /// 每个设施位上的支援卡索引（屋外 5 位 + 海之家 1 位）。
    /// 每格最多若干人，这里以「是否有人站该位」的简化计数表示。
    pub outdoor_cards_per_station: [u8; 5],
    /// 海之家内的支援卡数。
    pub house_cards: u8,
    /// 每个屋外设施位的闪彩标记（羁绊≥80 且站得意位）。
    pub outdoor_flash: [bool; 5],
    /// 屋外 PJ 成员数。
    pub outdoor_pj: u8,
    /// 是否存在屋外友情（发展 Pt +20 的条件）。
    pub outdoor_friendship: bool,
}

/// 计算岛训练（SS）的五维 + 技能 Pt 收益。
///
/// 分下层（基础计算）与上层（剧本加成），两层各自封顶 100，单项最高 +200。
pub fn island_train_gain(
    facilities: &[crate::types::Facility; 6],
    house_level: u8,
    house_effect_bps: u32,
    ctx: &IslandTrainContext,
) -> IslandResult<Stats> {
    island_train_gain_with_bonus(facilities, house_level, house_effect_bps, ctx, &[0; 6])
}

/// 带卡词条折算的岛训练收益计算。
///
/// `card_bonus` 为各站位上支援卡词条按 `station_coeff` 折算后的属性/SP 贡献
/// （下标 0..4 为五维，5 为技能 Pt），由 `stationing` 模块计算。
pub fn island_train_gain_with_bonus(
    facilities: &[crate::types::Facility; 6],
    house_level: u8,
    house_effect_bps: u32,
    ctx: &IslandTrainContext,
    card_bonus: &[i32; 6],
) -> IslandResult<Stats> {
    // ---- 下层 ----
    let mut lower = [0i32; 6];
    let total_people = ctx
        .outdoor_cards_per_station
        .iter()
        .map(|&n| i32::from(n))
        .sum::<i32>()
        + i32::from(ctx.house_cards);
    let head_bps = data::headcount_multiplier_bps(
        ctx.outdoor_cards_per_station
            .iter()
            .map(|&n| i32::from(n))
            .sum(),
        i32::from(ctx.house_cards),
        i32::from(ctx.outdoor_pj),
    );
    let flash_count = ctx.outdoor_flash.iter().filter(|&&b| b).count();
    // 审计 S3：机制 §4.3「按本回合闪彩总人数×5%在下层额外乘算」。
    // 修复前该系数错置于上层；现合并进下层的乘算链。
    let house_flash_bps = data::BPS_ONE + 500 * flash_count as u32;
    let lower_factor = head_bps as i64 * i64::from(house_flash_bps) / i64::from(BPS_ONE);

    for (stat, slot) in lower.iter_mut().enumerate().take(NUM_STATS) {
        let mut base = data::island_train_base(stat)?;
        // 静态设施加成：五项训练设施的主属性/副属性加成。
        for (idx, f) in facilities.iter().enumerate().take(5) {
            if f.level == 0 {
                continue;
            }
            let kind = FacilityKind::from_index(idx)?;
            let eff = data::facility_effect(f.level, f.route)?;
            if kind.stat_index() == Some(stat) {
                base += eff.main_attr;
            }
            if data::sub_stat_index(kind) == Some(stat) {
                base += eff.sub_attr;
            }
        }
        // 卡词条按站位折算后的贡献（站位越匹配，折算越高）。
        base += card_bonus[stat];
        // 下层：基础 ×（人数倍率 × 闪彩人数5%）复合系数。
        let scaled = base as i64 * lower_factor / i64::from(BPS_ONE);
        *slot = (scaled as i32).min(LAYER_CAP);
    }
    let sp_base =
        data::island_train_base(5)? + data::sea_house_effect(house_level)?.sp + card_bonus[5];
    lower[5] = sp_base.min(LAYER_CAP);

    // ---- 上层：各设施岛训效果 + 海之家 + 多设施闪彩（闪彩×5%已移回下层）----
    let mut upper_factor = house_effect_bps;
    for f in facilities.iter().take(5) {
        if f.level == 0 {
            continue;
        }
        upper_factor += data::facility_effect(f.level, f.route)?.island_train_bps;
    }
    upper_factor += data::multi_flash_bonus_bps(flash_count);

    let mut values = [0i32; 5];
    for stat in 0..NUM_STATS {
        let up = lower[stat] as i64 * i64::from(upper_factor) / i64::from(BPS_ONE);
        values[stat] = (i64::from(lower[stat]) + up.min(i64::from(LAYER_CAP)))
            .min(i64::from(LAYER_CAP * 2)) as i32;
    }
    let sp_up = i64::from(lower[5]) * i64::from(upper_factor) / i64::from(BPS_ONE);
    let sp = (i64::from(lower[5]) + sp_up.min(i64::from(LAYER_CAP))).min(i64::from(LAYER_CAP * 2))
        as i32;
    let _ = total_people;

    Ok(Stats {
        values,
        skill_pt: sp,
    })
}

/// 普通训练收益（实包口径的基础值表 + 评价会训练加成百分比）。
///
/// 返回（五维与技能 Pt 增益、体力变化）。不包含设施主属性加成
/// （实包 22 万条预览核验显示：普通训练预览不受设施 type1 效果影响，仅合宿/岛训享受）。
pub fn normal_train_gain(
    train_level: u8,
    stat: usize,
    upper_bps: u32,
) -> IslandResult<(Stats, i32)> {
    if stat >= NUM_STATS {
        return Err(IslandError::Overflow);
    }
    let (base, vital_delta, sp_base) = data::ordinary_train_base(stat, train_level)?;
    let mut values = [0i32; 5];
    for (i, slot) in values.iter_mut().enumerate() {
        let b = base[i];
        if b > 0 {
            let up = b as i64 * i64::from(upper_bps) / i64::from(BPS_ONE);
            *slot = b + up as i32;
        }
    }
    let sp_up = i64::from(sp_base) * i64::from(upper_bps) / i64::from(BPS_ONE);
    let skill_pt = sp_base + sp_up as i32;
    Ok((Stats { values, skill_pt }, vital_delta))
}

/// 岛训后置：全队羁绊（普通卡 +10、塔克 +7，爱娇 +2），封顶 100。
pub fn island_train_bond_gain(cards: &mut [crate::types::SupportCard; 6]) {
    for card in cards.iter_mut() {
        let base = if card.is_tucker() { 7 } else { 10 };
        let bonus = if card.aikyo { 2 } else { 0 };
        card.friendship = (card.friendship + base + bonus).min(100);
    }
}

/// 塔克多条临时得意率逐项连乘（不先相加）：返回合并后的万分比系数。
pub fn combine_tucker_affinity(bps: u32, source: TuckerAffinitySource) -> u32 {
    let bonus = data::tucker_affinity_bonus(source);
    let factor = BPS_ONE + bonus as u32 * 100; // +60 → 1.6 → 16000
    (bps as u64 * factor as u64 / BPS_ONE as u64) as u32
}

/// 检查卡是否为塔克（供外部判定同槽增益）。
pub fn is_tucker(kind: CardKind) -> bool {
    matches!(kind, CardKind::Tucker)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::Facility;

    #[test]
    fn island_train_caps_at_200() {
        let facilities = [Facility {
            level: 5,
            route: Some(crate::types::Route::Instinct),
        }; 6];
        let ctx = IslandTrainContext {
            outdoor_cards_per_station: [2; 5],
            outdoor_flash: [true; 5],
            ..Default::default()
        };
        let gain = island_train_gain(&facilities, 3, 1500, &ctx).unwrap();
        for v in gain.values {
            assert!(v <= 200, "单层封顶 100，双层不应超 200，实际 {v}");
        }
        assert!(gain.skill_pt <= 200);
    }

    #[test]
    fn normal_train_uses_verified_base_table() {
        let (gain, vital) = normal_train_gain(1, 0, 0).unwrap();
        // 速度 Lv1：速 12 / 力 1 / 技能Pt 6 / 体力 -20。
        assert_eq!(gain.values, [12, 0, 1, 0, 0]);
        assert_eq!(gain.skill_pt, 6);
        assert_eq!(vital, -20);
    }

    #[test]
    fn tucker_affinity_multiplies() {
        // 1.6 × 1.2 = 1.92 → 19200
        let bps = combine_tucker_affinity(BPS_ONE, TuckerAffinitySource::SameSlot);
        let bps = combine_tucker_affinity(bps, TuckerAffinitySource::RepeatEvent);
        assert_eq!(bps, 19_200);
    }

    #[test]
    fn bond_gain_for_all_cards() {
        let mut cards = [crate::types::SupportCard {
            kind: CardKind::Speed,
            friendship: 0,
            aikyo: false,
        }; 6];
        cards[5].kind = CardKind::Tucker;
        island_train_bond_gain(&mut cards);
        assert_eq!(cards[0].friendship, 10);
        assert_eq!(cards[5].friendship, 7);
    }
}
