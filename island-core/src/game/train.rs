//! 训练结算：普通训练、岛训练（SS）双层收益、友情闪彩与羁绊/发展 Pt 后置结算。

use crate::data::{self, BPS_ONE};
use crate::types::{CardKind, FacilityKind, Stats, TuckerAffinitySource};
use crate::{IslandError, IslandResult, NUM_CARDS, NUM_STATS};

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

/// 十进制有效数字截断（实包 D6：截断到 6 位有效数字）。
fn trunc_sig(x: f64, digits: i32) -> f64 {
    if x == 0.0 || !x.is_finite() {
        return x;
    }
    let e = x.abs().log10().floor() as i32;
    let scale = 10f64.powi(digits - 1 - e);
    (x * scale).trunc() / scale
}

/// 十进制有效数字四舍五入（实包 R5：半位向上保留 5 位有效数字）。
fn round_sig_half_up(x: f64, digits: i32) -> f64 {
    if x == 0.0 || !x.is_finite() {
        return x;
    }
    let e = x.abs().log10().floor() as i32;
    let scale = 10f64.powi(digits - 1 - e);
    (x * scale + 0.5).floor() / scale
}

/// 一次普通训练参与卡的汇总（简化站位假设：得意类型卡 + 塔克在场）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CardTrainingMods {
    /// 参与的支援卡数（不含 PJ 客人）。
    pub supporters: i32,
    /// 训练加成合计（type8，百分比）。
    pub training_bonus_pct: i32,
    /// 友情倍率分子（逐卡 `100+友情加成` 连乘）。
    pub friendship_num: i64,
    /// 友情倍率分母（逐卡 `100` 连乘）。
    pub friendship_den: i64,
    /// 是否有友情训练资格（得意类型位且羁绊≥80）。
    pub friendship_eligible: bool,
    /// 干劲效果合计（type2，百分比）。
    pub motivation_bonus_pct: i32,
    /// 五维基础加成合计（type3..7）。
    pub stat_bonus: [i32; 5],
    /// 技能 Pt 基础加成（type30）。
    pub skill_pt_bonus: i32,
    /// 各参与卡的失败率降低（type27）。
    pub failure_reductions: [i32; NUM_CARDS],
    /// `failure_reductions` 有效长度。
    pub failure_reduction_len: usize,
    /// 体力消耗降低合计（type28，百分比；代表卡组中仅塔克 20）。
    pub vital_reduction: i32,
    /// 智力回复（type31，仅友情训练生效）。
    pub wisdom_recovery: i32,
}

impl Default for CardTrainingMods {
    fn default() -> Self {
        Self {
            supporters: 0,
            training_bonus_pct: 0,
            friendship_num: 1,
            friendship_den: 1,
            friendship_eligible: false,
            motivation_bonus_pct: 0,
            stat_bonus: [0; 5],
            skill_pt_bonus: 0,
            failure_reductions: [0; NUM_CARDS],
            failure_reduction_len: 0,
            vital_reduction: 0,
            wisdom_recovery: 0,
        }
    }
}

impl CardTrainingMods {
    /// 有效失败率减免列表。
    pub fn reductions(&self) -> &[i32] {
        &self.failure_reductions[..self.failure_reduction_len]
    }
}

/// 汇总某训练项目的参与卡效果。
pub fn card_training_mods(
    cards: &[crate::types::SupportCard; NUM_CARDS],
    stat: usize,
) -> CardTrainingMods {
    let mut m = CardTrainingMods::default();
    for card in cards.iter() {
        let matches = data::card_stat_index(card.kind) == Some(stat);
        let is_tucker = card.is_tucker();
        if !(matches || is_tucker) {
            continue;
        }
        let t = data::card_template(card.kind);
        let bond_ok = card.friendship >= 80;
        m.supporters += 1;
        m.training_bonus_pct += t.training_bonus + if bond_ok { t.bond_training_bonus } else { 0 };
        m.motivation_bonus_pct += t.motivation_bonus;
        for i in 0..NUM_STATS {
            m.stat_bonus[i] += t.stat_bonus[i] + if bond_ok { t.bond_stat_bonus[i] } else { 0 };
        }
        m.skill_pt_bonus += t.skill_pt_bonus + if bond_ok { t.bond_skill_pt_bonus } else { 0 };
        m.vital_reduction += t.vital_reduction;
        let idx = m.failure_reduction_len.min(NUM_CARDS - 1);
        m.failure_reductions[idx] = t.failure_reduction;
        m.failure_reduction_len = (m.failure_reduction_len + 1).min(NUM_CARDS);
        if matches && bond_ok {
            let fb = t.friendship_bonus + t.bond_friendship_bonus;
            m.friendship_num *= 100 + i64::from(fb);
            m.friendship_den *= 100;
            m.friendship_eligible = true;
            m.wisdom_recovery += t.wisdom_recovery;
        }
    }
    m
}

/// 普通训练收益（实包口径：基础表 + 卡效果 + 人数/干劲倍率 + D6/R5 量化 + 评价会加成）。
///
/// 返回（五维与技能 Pt 增益、体力变化）。`guests` 为参与训练的 PJ 成员数（总人数上限 5）。
/// 不包含设施主属性加成（实包 22 万条预览核验显示普通训练不受设施 type1 影响）。
pub fn normal_train_gain(
    train_level: u8,
    stat: usize,
    upper_bps: u32,
    motivation: i32,
    cards: &[crate::types::SupportCard; NUM_CARDS],
    guests: i32,
) -> IslandResult<(Stats, i32)> {
    if stat >= NUM_STATS {
        return Err(IslandError::Overflow);
    }
    let (base, vital_base, sp_base) = data::ordinary_train_base(stat, train_level)?;
    let mods = card_training_mods(cards, stat);

    let mut bases = [0.0f64; 6];
    for (i, b) in base.iter().enumerate() {
        bases[i] = if *b > 0 {
            f64::from(b + mods.stat_bonus[i])
        } else {
            0.0
        };
    }
    bases[5] = f64::from(sp_base + mods.skill_pt_bonus);

    let training = f64::from(100 + mods.training_bonus_pct) / 100.0;
    let friendship = mods.friendship_num as f64 / mods.friendship_den as f64;
    let heads = f64::from(100 + 5 * (guests + mods.supporters)) / 100.0;
    let motivation_factor =
        f64::from(1000 + (motivation - 3) * (100 + mods.motivation_bonus_pct)) / 1000.0;
    let percent = i64::from(upper_bps / 100);

    let mut values = [0i32; 5];
    let mut skill_pt = 0i32;
    for i in 0..6 {
        // 实包量化顺序：B×G×F×T → D6；×人数 → D6；×海之家(无) → D6；×干劲 → R5 后截断。
        let mut v = trunc_sig(bases[i] * friendship * training, 6);
        v = trunc_sig(v * heads, 6);
        let integer = round_sig_half_up(v * motivation_factor, 5).floor() as i64;
        let lower = integer.clamp(0, 100);
        // 追加层 = floor(L × 评价会训练% / 100)，普通训练追加层不再封 100。
        let extra = lower * percent / 100;
        let total = (lower + extra) as i32;
        if i < 5 {
            values[i] = total;
        } else {
            skill_pt = total;
        }
    }

    let vital_delta = if vital_base > 0 {
        vital_base
            + if mods.friendship_eligible {
                mods.wisdom_recovery
            } else {
                0
            }
    } else if mods.vital_reduction > 0 {
        let v = i64::from(vital_base) * i64::from(100 - mods.vital_reduction.clamp(0, 100)) / 100;
        v as i32
    } else {
        vital_base
    };

    Ok((Stats { values, skill_pt }, vital_delta))
}

/// 普通训练成功后的羁绊结算：参与卡普通 +7、友人 +4、爱娇 +2，封顶 100。
pub fn normal_train_bond_gain(cards: &mut [crate::types::SupportCard; NUM_CARDS], stat: usize) {
    for card in cards.iter_mut() {
        let matches = data::card_stat_index(card.kind) == Some(stat);
        if !(matches || card.is_tucker()) {
            continue;
        }
        let base = if card.is_tucker() { 4 } else { 7 };
        let bonus = if card.aikyo { 2 } else { 0 };
        card.friendship = (card.friendship + base + bonus).min(100);
    }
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

    fn default_deck() -> [crate::types::SupportCard; NUM_CARDS] {
        let kinds = [
            CardKind::Speed,
            CardKind::Stamina,
            CardKind::Power,
            CardKind::Guts,
            CardKind::Wisdom,
            CardKind::Tucker,
        ];
        core::array::from_fn(|i| crate::types::SupportCard {
            kind: kinds[i],
            friendship: 0,
            aikyo: false,
        })
    }

    #[test]
    fn normal_train_uses_verified_base_table() {
        let cards = default_deck();
        let (gain, vital) = normal_train_gain(1, 0, 0, 4, &cards, 0).unwrap();
        // 速度 Lv1 + 速卡/塔克(羁绊<80) + 干劲4：验证主属性与副属性均来自基础表。
        assert_eq!(gain.values[0], 20);
        assert_eq!(gain.skill_pt, 13);
        assert_eq!(vital, -16); // 塔克 type28 体力 -20%
    }

    #[test]
    fn normal_train_bond_gain_only_participants() {
        let mut cards = default_deck();
        normal_train_bond_gain(&mut cards, 0);
        assert_eq!(cards[0].friendship, 7); // 速度卡参加
        assert_eq!(cards[1].friendship, 0); // 耐力卡不参加
        assert_eq!(cards[5].friendship, 4); // 塔克参加（友人 +4）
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
