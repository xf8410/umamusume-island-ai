//! 终局评分（育成评价点）：五维属性分 + 已习得技能分。
//!
//! 口径来源（用户仓库 `UmaAiSharp/Scoring/ScoringAudit.cs` + `ScoringCandidates.cs`，
//! 2026-11-05 用 520 个去重实机 `trained_chara.rank_score` 观测逐例匹配）：
//! - 终局评价点 = `AttributeScore(五维) + SkillScore(skill_array)`；
//! - 五维属性分：`StatusToPoint`（0–1200 24 段千分率表、1201–2000 每 10 点一段、
//!   >2000 按 25 点二次递进），逐项按 `min(status, stat_limits)` 取值；
//! - 技能分：`SkillToPoint`（id 区间 / `skill_data.grade_value` × 脚质与距离适性最高倍率，
//!   四舍六入五成双）；固有技能与结局技能、购得技能都进入 `skill_array`。
//!
//! 购技口径（`matsuri-hint-pt-model/compare.cjs` 与 `README.md`）：
//! - 技能售价 = `floor(need_point × (100 - Hint 折扣) / 100)`，Hint 0–5 折扣
//!   0/10/20/30/35/40%；小切/切者（4%/10%）当前状态未追踪，按 0 处理；
//! - 可购列表 = 育成马 `available_skill_set` ∪ 已获得 Hint 的支援卡技能槽
//!   （外加结局全大好评 Hint `21036` 解锁的 `210361`，按 1 级 Hint 折扣）；
//! - 剩余技能 Pt 不计入终局评价点，因此按预算做 0/1 背包最大化「已购技能分之和」。
//!
//! `pt_score` / `total_pt` 字段保留 `umaai-matsuri` / `umaai-next` 的 PT 折算参考值
//! （`floor(剩余 skill_pt + 6.5 × Hint 总级) × 1.88`），仅作诊断，不计入 `total`。
use crate::data;
use crate::game::evaluation::all_great;
use crate::game::IslandGame;
use crate::types::{RunResult, Stats};
use crate::{IslandError, IslandResult};

/// 属性 0..=1200 区间每 50 点一段的千分率表（最后一段 51 点）。
/// 与 UmaAiSharp `ScoringCandidates.StatusToPoint` / UmamusumeResponseAnalyzer 同表。
const STATUS_RATES: [i64; 24] = [
    5, 8, 10, 13, 16, 18, 21, 24, 26, 28, 29, 30, 31, 33, 34, 35, 39, 41, 42, 43, 52, 55, 66, 68,
];

/// 1200 处累计的十分位分数（`38418 / 10 = 3841`）。
const STATUS_TENTHS_AT_1200: i64 = 38_418;
/// 2000 处的整数分（1200..=2000 段起点累计值）。
const STATUS_AT_2000: i64 = 14_280;

fn saturate_i32(value: i64) -> i32 {
    if value < 0 {
        0
    } else if value > i64::from(i32::MAX) {
        i32::MAX
    } else {
        value as i32
    }
}

/// `status_point` 在 0..=2000 的查表值（编译期生成，与逐段公式逐位一致）。
///
/// 五维评分与 `ScorePolicy::gain_value` 每回合会反复查表（每回合约 80 次），
/// 逐段循环会占去单局大量时间；查表后为 O(1)。
const STATUS_TABLE: [i32; 2001] = build_status_table();

const fn status_point_slow(status: i64) -> i32 {
    if status <= 1200 {
        let mut remaining = status + 1;
        let mut tenths = 0i64;
        let mut band = 0usize;
        while remaining > 0 {
            let capacity = if band == STATUS_RATES.len() - 1 {
                51
            } else {
                50
            };
            let count = if remaining < capacity {
                remaining
            } else {
                capacity
            };
            tenths += count * STATUS_RATES[band];
            remaining -= count;
            band += 1;
        }
        (tenths / 10) as i32
    } else if status <= 2000 {
        let mut remaining = status - 1200;
        let mut tenths = STATUS_TENTHS_AT_1200;
        let mut band = 0i64;
        while remaining > 0 {
            let capacity = match band {
                0 => 9,
                79 => 11,
                _ => 10,
            };
            let count = if remaining < capacity {
                remaining
            } else {
                capacity
            };
            tenths += count * ((7_910 + 131 * band) / 100);
            remaining -= count;
            band += 1;
        }
        (tenths / 10) as i32
    } else {
        let delta = status - 2000;
        let bands = delta / 25;
        let remainder = delta % 25;
        let extra = 183 * delta + 25 * bands * (bands - 1) / 2 + bands * remainder + 1;
        (STATUS_AT_2000 + extra / 10) as i32
    }
}

const fn build_status_table() -> [i32; 2001] {
    let mut table = [0i32; 2001];
    let mut v = 0usize;
    while v <= 2000 {
        table[v] = status_point_slow(v as i64);
        v += 1;
    }
    table
}

/// 单维属性 → 属性分（照 `ScoringCandidates.StatusToPoint`）。
pub fn status_point(value: i32) -> i32 {
    let status = value.max(0);
    if status <= 2000 {
        STATUS_TABLE[status as usize]
    } else {
        saturate_i32(status_point_slow(i64::from(status)) as i64)
    }
}

/// 五维属性分之和（逐项按 `STAT_CAPS` 截断后查表）。
pub fn attribute_score(stats: &Stats) -> i32 {
    attribute_score_with_limits(stats, &data::STAT_CAPS)
}

/// 五维属性分之和（逐项按 `limits` 截断后查表）。
pub fn attribute_score_with_limits(stats: &Stats, limits: &[i32; 5]) -> i32 {
    stats
        .values
        .iter()
        .enumerate()
        .map(|(i, &v)| status_point(v.min(limits[i])))
        .fold(0i32, i32::saturating_add)
}

/// PT 折算率（`umaai-matsuri/data/constants.json` 标定值 1.88；仅诊断参考）。
pub const PT_SCORE_RATE_PCT: i32 = 188;
/// Hint 等级每级折算 PT（`hint_pt_rate = 6.5`；仅诊断参考）。
pub const HINT_PT_RATE_TENTHS: i32 = 65;

/// 技能评分定义（CDN `skill_data` 的 `id` / `grade_value` / `tag_id`）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SkillScoreDefinition<'a> {
    /// `skill_data.id`。
    pub id: u32,
    /// `skill_data.grade_value`。
    pub grade: i32,
    /// `skill_data.tag_id` 中 101..=104 脚质、201..=204 距离标签。
    pub tags: &'a [u16],
}

/// 已习得技能（`skill_array` 条目）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OwnedSkill {
    /// `skill_data.id`。
    pub id: u32,
    /// 技能等级（1..）。
    pub level: i32,
}

fn aptitude_multiplier(aptitude: u8) -> IslandResult<(i64, i64)> {
    match aptitude {
        7 | 8 => Ok((11, 10)),
        5 | 6 => Ok((9, 10)),
        2..=4 => Ok((8, 10)),
        1 => Ok((7, 10)),
        other => Err(IslandError::InvalidAptitude(other)),
    }
}

/// 两个正整数分数按「四舍六入五成双」取整（C# `Math.Round(decimal, MidpointRounding.ToEven)`）。
fn round_half_even(numerator: i64, denominator: i64) -> i64 {
    let quotient = numerator / denominator;
    let remainder = numerator % denominator;
    let twice = remainder * 2;
    if twice > denominator || (twice == denominator && quotient % 2 != 0) {
        quotient + 1
    } else {
        quotient
    }
}

/// 单技能评分（照 `ScoringCandidates.SkillToPoint`）。
pub fn skill_point(
    definition: &SkillScoreDefinition<'_>,
    level: i32,
    style_aptitudes: [u8; 4],
    distance_aptitudes: [u8; 4],
) -> IslandResult<i32> {
    if level < 0 {
        return Err(IslandError::Overflow);
    }
    if definition.id > 1_000_000 && definition.id < 2_000_000 {
        return Ok(0);
    }
    if (100_000..200_000).contains(&definition.id) {
        return Ok(saturate_i32(170 * i64::from(level)));
    }
    if (10_000..100_000).contains(&definition.id) {
        return Ok(saturate_i32(120 * i64::from(level)));
    }
    let mut numerator = i64::from(definition.grade);
    let mut denominator = 1i64;
    let mut max_style: Option<u8> = None;
    for tag in definition.tags {
        if (101..=104).contains(tag) {
            let apt = style_aptitudes[usize::from(*tag - 101)];
            max_style = Some(max_style.map_or(apt, |m| m.max(apt)));
        }
    }
    if let Some(max) = max_style {
        let (num, den) = aptitude_multiplier(max)?;
        numerator *= num;
        denominator *= den;
    }
    let mut max_distance: Option<u8> = None;
    for tag in definition.tags {
        if (201..=204).contains(tag) {
            let apt = distance_aptitudes[usize::from(*tag - 201)];
            max_distance = Some(max_distance.map_or(apt, |m| m.max(apt)));
        }
    }
    if let Some(max) = max_distance {
        let (num, den) = aptitude_multiplier(max)?;
        numerator *= num;
        denominator *= den;
    }
    Ok(saturate_i32(round_half_even(numerator, denominator)))
}

/// 已习得技能总分。
pub fn skill_total(
    skills: &[OwnedSkill],
    definitions: &[SkillScoreDefinition<'_>],
    style_aptitudes: [u8; 4],
    distance_aptitudes: [u8; 4],
) -> IslandResult<i32> {
    let mut total = 0i32;
    for owned in skills {
        let definition = definitions
            .iter()
            .find(|d| d.id == owned.id)
            .ok_or(IslandError::Overflow)?;
        total = total.saturating_add(skill_point(
            definition,
            owned.level,
            style_aptitudes,
            distance_aptitudes,
        )?);
    }
    Ok(total)
}

/// 终局评分分量。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScoreParts {
    /// 五维属性分（`StatusToPoint` 求和，按上限截断）。
    pub attribute_score: i32,
    /// PT 折算参考分（`umaai-matsuri` 模拟器口径，不计入 `total`）。
    pub pt_score: i32,
    /// 已习得技能分（固有技能 + 结局授予/购买技能 + 用 skill_pt 购得技能）。
    pub skill_score: i32,
    /// 终局评价点：`attribute_score + skill_score`。
    pub total: i32,
    /// 参考总 PT：`floor(剩余 skill_pt + 6.5 × total_hints)`（仅诊断）。
    pub total_pt: i32,
    /// 购买技能后剩余的技能 Pt。
    pub remaining_skill_pt: i32,
    /// 购买技能消耗的技能 Pt（按 Hint 折扣后的实际花费）。
    pub spent_skill_pt: i32,
    /// Hint 总级数（`hint_levels` 之和）。
    pub total_hints: i32,
    /// 最终计入评分的技能列表（固有技能 + 结局技能 + 购买技能）。
    pub learned: Vec<OwnedSkill>,
}

fn skill_def_owned(def: &data::skill::SkillDef) -> SkillScoreDefinition<'static> {
    SkillScoreDefinition {
        id: def.id,
        grade: def.grade,
        tags: def.tags,
    }
}

fn skill_score_at(
    def: &data::skill::SkillDef,
    level: i32,
    style_aptitudes: [u8; 4],
    distance_aptitudes: [u8; 4],
) -> IslandResult<i32> {
    skill_point(
        &skill_def_owned(def),
        level,
        style_aptitudes,
        distance_aptitudes,
    )
}

/// 技能当前售价：`floor(need_point × (100 - 折扣) / 100)`。
fn discounted_cost(need_point: i32, discount_pct: i32) -> i32 {
    let pct = i64::from((100 - discount_pct).clamp(0, 100));
    let cost = i64::from(need_point) * pct / 100;
    (cost as i32).max(0)
}

/// 用 `skill_pt` 预算求解 0/1 背包：候选 = 育成马可用技能 ∪ 已 Hint 技能 ∪ 额外解锁技能。
///
/// 价格为 Hint 折扣后的实际花费；剩余技能 Pt 不计分，故对每个预算位取「技能分之和」最大。
///
/// 性能说明（对齐 `umaai-matsuri` 性能优化历史：先剖析再单点改造、保持行为一致）：
/// - 候选集只有数十个、预算上千，直接做 `n × budget` 的 0/1 背包是终局评分头号热点；
/// - 预算 `B` 超过总价 `T` 时直接全买；
/// - 预算接近总价时改做「补集背包」：在丢弃集合上最小化丢弃技能分，
///   状态维度是缺口 `D = T − B`，通常远小于 `B`（`O(n·min(B, D))`）；
/// - 同一技能分下按「花费最少」裁决（与原实现取最小 `best_b` 一致）。
#[allow(clippy::too_many_arguments)]
fn plan_skills(
    skill_pt: i32,
    card_id: u32,
    hint_levels: &[u8; data::hint::HINT_SKILL_COUNT],
    style_aptitudes: [u8; 4],
    distance_aptitudes: [u8; 4],
    granted: &[OwnedSkill],
    bonus_candidates: &[(u32, i32)],
) -> IslandResult<(Vec<OwnedSkill>, i32, i32)> {
    // 技能 ID → 折扣百分点（同技能多来源取最大折扣）。
    // 用短数组 + 排序去重替代 BTreeMap，避免逐调用堆节点分配。
    let mut discounts: Vec<(u32, i32)> = Vec::with_capacity(
        data::skill::trainee_skills(card_id).len() + bonus_candidates.len() + 16,
    );
    for &id in data::skill::trainee_skills(card_id) {
        discounts.push((id, 0));
    }
    for (slot, &level) in hint_levels.iter().enumerate() {
        if level > 0 && slot < data::hint::HINT_SKILL_COUNT {
            let id = data::hint::HINT_SKILL_IDS[slot];
            discounts.push((id, data::hint::hint_discount_pct(level)));
        }
    }
    for &(id, pct) in bonus_candidates {
        discounts.push((id, pct));
    }
    discounts.sort_unstable_by_key(|&(id, _)| id);
    // 同 ID 合并取最大折扣；已授予技能从候选移除。
    let mut merged: Vec<(u32, i32)> = Vec::with_capacity(discounts.len());
    for (id, pct) in discounts {
        if let Some(last) = merged.last_mut() {
            if last.0 == id {
                last.1 = last.1.max(pct);
                continue;
            }
        }
        if granted.iter().any(|owned| owned.id == id) {
            continue;
        }
        merged.push((id, pct));
    }

    let mut candidates: Vec<(u32, i32, i32)> = Vec::with_capacity(merged.len());
    for (id, pct) in merged {
        let Some(def) = data::skill::skill(id) else {
            continue;
        };
        if def.need_point <= 0 {
            continue;
        }
        let cost = discounted_cost(def.need_point, pct);
        if cost <= 0 {
            continue;
        }
        let score = skill_score_at(def, 1, style_aptitudes, distance_aptitudes)?;
        if score <= 0 {
            continue;
        }
        candidates.push((id, cost, score));
    }
    let n = candidates.len();
    let total_cost: i32 = candidates.iter().map(|c| c.1).sum();
    let skill_pt = skill_pt.max(0);
    let budget = skill_pt.min(total_cost);
    if budget <= 0 || n == 0 {
        return Ok((Vec::new(), skill_pt, 0));
    }
    // 预算够买下全部候选：全部选入（所有候选分值均 > 0）。
    if budget == total_cost {
        let chosen: Vec<OwnedSkill> = candidates
            .iter()
            .map(|&(id, _, _)| OwnedSkill { id, level: 1 })
            .collect();
        return Ok((chosen, skill_pt - total_cost, total_cost));
    }

    let deficit = total_cost - budget;
    let (kept_score, kept_cost, chosen) = if deficit < budget && n <= 128 {
        // 补集背包：最少丢弃技能分，使丢弃花费 ≥ deficit；同分优先丢得更贵（保留花费最少）。
        let d = deficit as usize;
        let mut drop_score = vec![i32::MAX; d + 1];
        let mut drop_cost = vec![0i32; d + 1];
        let mut drop_mask = vec![0u128; d + 1];
        drop_score[0] = 0;
        for (i, &(_id, cost, score)) in candidates.iter().enumerate() {
            let cost = cost as usize;
            let bit = 1u128 << i;
            for c in (0..d).rev() {
                let base = drop_score[c];
                if base == i32::MAX {
                    continue;
                }
                let nc = (c + cost).min(d);
                let nscore = base + score;
                let ncost = drop_cost[c] + cost as i32;
                if nscore < drop_score[nc] || (nscore == drop_score[nc] && ncost > drop_cost[nc]) {
                    drop_score[nc] = nscore;
                    drop_cost[nc] = ncost;
                    drop_mask[nc] = drop_mask[c] | bit;
                }
            }
        }
        let dropped = drop_mask[d];
        let mut chosen = Vec::new();
        let mut spent = 0i32;
        for (i, &(id, cost, _)) in candidates.iter().enumerate() {
            if (dropped >> i) & 1 == 0 {
                chosen.push(OwnedSkill { id, level: 1 });
                spent += cost;
            }
        }
        let total_score: i32 = candidates.iter().map(|c| c.2).sum();
        (total_score - drop_score[d], spent, chosen)
    } else {
        // 正向背包：按预算维做 0/1 背包，平铺 `take` 避免 n 次小分配。
        let budget_usize = budget as usize;
        let width = budget_usize + 1;
        let mut dp = vec![0i32; width];
        let mut take = vec![0u8; n * width];
        for (i, &(_id, cost, score)) in candidates.iter().enumerate() {
            let cost = cost as usize;
            if cost > budget_usize {
                continue;
            }
            let row = &mut take[i * width..(i + 1) * width];
            for b in (cost..=budget_usize).rev() {
                let cand = dp[b - cost] + score;
                if cand > dp[b] {
                    dp[b] = cand;
                    row[b] = 1;
                }
            }
        }
        let mut best_b = 0usize;
        for b in 1..=budget_usize {
            if dp[b] > dp[best_b] {
                best_b = b;
            }
        }
        let mut chosen = Vec::new();
        let mut b = best_b;
        let mut spent = 0i32;
        for i in (0..n).rev() {
            if take[i * width + b] != 0 {
                let (id, cost, _) = candidates[i];
                chosen.push(OwnedSkill { id, level: 1 });
                b = b.saturating_sub(cost as usize);
                spent += cost;
            }
        }
        chosen.sort_unstable_by_key(|s| s.id);
        (dp[best_b], spent, chosen)
    };
    debug_assert!(kept_cost <= budget);
    let _ = kept_score;
    Ok((chosen, (skill_pt - kept_cost).max(0), kept_cost))
}

/// 计算一组属性/技能点/已授予技能下的评分分量。
#[allow(clippy::too_many_arguments)]
fn evaluate_parts(
    stats: &Stats,
    limits: &[i32; 5],
    skill_pt: i32,
    hint_levels: &[u8; data::hint::HINT_SKILL_COUNT],
    card_id: u32,
    style_aptitudes: [u8; 4],
    distance_aptitudes: [u8; 4],
    granted: &[OwnedSkill],
    bonus_candidates: &[(u32, i32)],
) -> IslandResult<ScoreParts> {
    let attribute_score = attribute_score_with_limits(stats, limits);
    let total_hints: i32 = hint_levels.iter().map(|&v| i32::from(v)).sum();
    let mut skill_score = 0i32;
    for owned in granted {
        let def = data::skill::skill(owned.id).ok_or(IslandError::Overflow)?;
        skill_score = skill_score.saturating_add(skill_score_at(
            def,
            owned.level,
            style_aptitudes,
            distance_aptitudes,
        )?);
    }
    let (bought, remaining, spent) = plan_skills(
        skill_pt,
        card_id,
        hint_levels,
        style_aptitudes,
        distance_aptitudes,
        granted,
        bonus_candidates,
    )?;
    for owned in &bought {
        let def = data::skill::skill(owned.id).ok_or(IslandError::Overflow)?;
        skill_score = skill_score.saturating_add(skill_score_at(
            def,
            owned.level,
            style_aptitudes,
            distance_aptitudes,
        )?);
    }
    let raw_total_pt = remaining as f32 + total_hints as f32 * (HINT_PT_RATE_TENTHS as f32 / 10.0);
    let total_pt = raw_total_pt.floor() as i32;
    let pt_score = (total_pt as f32 * (PT_SCORE_RATE_PCT as f32 / 100.0)) as i32;
    let mut learned = granted.to_vec();
    learned.extend_from_slice(&bought);
    learned.sort_unstable_by_key(|s| s.id);
    Ok(ScoreParts {
        attribute_score,
        pt_score,
        skill_score,
        total: attribute_score.saturating_add(skill_score),
        total_pt,
        remaining_skill_pt: remaining,
        spent_skill_pt: spent,
        total_hints,
        learned,
    })
}

/// 结局授予的技能：非全大好评 → `あるがままに` Lv3（210362）。
/// 全大好评结局改为 Hint `21036`（rarity 2）Lv1 解锁 `本能の懸け橋`（210361），
/// 在购技背包中按 10% Hint 折扣作为候选处理。
pub const ENDING_SKILL_ALL_GREAT: OwnedSkill = OwnedSkill {
    id: 210_361,
    level: 1,
};
/// 非全大好评结局技能。
pub const ENDING_SKILL_NORMAL: OwnedSkill = OwnedSkill {
    id: 210_362,
    level: 3,
};
/// 全大好评结局 Hint `21036` rarity 2 Lv1 解锁的技能与折扣。
const ENDING_HINT_CANDIDATE: (u32, i32) = (210_361, 10);

/// 第 4 期评价会专属技能奖励（大好评 `全身全霊` 200511 Lv1 / 否则 `末脚` 200512 Lv2）。
fn evaluation_owned(game: &IslandGame) -> Option<OwnedSkill> {
    if game.grades[3].is_great() {
        Some(OwnedSkill {
            id: 200_511,
            level: 1,
        })
    } else {
        Some(OwnedSkill {
            id: 200_512,
            level: 2,
        })
    }
}

/// 育成马固有技能（`card_rarity_data.skill_set`，开局即计入 `skill_array`）。
fn inherent_owned(game: &IslandGame) -> Vec<OwnedSkill> {
    data::inherent::inherent_skill(game.config.trainee_card_id, game.config.trainee_rarity)
        .map(|(id, level)| {
            vec![OwnedSkill {
                id,
                level: level.max(1),
            }]
        })
        .unwrap_or_default()
}

/// 计算终局评分分量（含结局加成与结局 Hint/技能）。
pub fn score_parts(game: &IslandGame) -> IslandResult<ScoreParts> {
    let great = all_great(&game.grades);
    let (all_stat, ending_skill_pt, _) = data::ending_bonus(great);
    let mut boosted = game.stats;
    for (i, v) in boosted.values.iter_mut().enumerate() {
        let cur = *v;
        *v = cur + data::apply_stat_gain(cur, all_stat, game.stat_limits[i]);
    }
    let skill_pt = game.stats.skill_pt.saturating_add(ending_skill_pt);
    let mut granted = inherent_owned(game);
    if let Some(skill) = evaluation_owned(game) {
        if !granted.iter().any(|s| s.id == skill.id) {
            granted.push(skill);
        }
    }
    let bonus: &[(u32, i32)] = if great {
        &[ENDING_HINT_CANDIDATE]
    } else {
        granted.push(ENDING_SKILL_NORMAL);
        &[]
    };
    evaluate_parts(
        &boosted,
        &game.stat_limits,
        skill_pt,
        &game.hint_levels,
        game.config.trainee_card_id,
        game.trainee_style_aptitudes,
        game.trainee_distance_aptitudes,
        &granted,
        bonus,
    )
}

/// 计算终局评价点，返回 `(未含结局加成, 含结局加成)`。
pub fn final_score(game: &IslandGame) -> IslandResult<(i32, i32)> {
    let mut granted = inherent_owned(game);
    if let Some(skill) = evaluation_owned(game) {
        granted.push(skill);
    }
    let raw = evaluate_parts(
        &game.stats,
        &game.stat_limits,
        game.stats.skill_pt,
        &game.hint_levels,
        game.config.trainee_card_id,
        game.trainee_style_aptitudes,
        game.trainee_distance_aptitudes,
        &granted,
        &[],
    )?;
    let final_parts = score_parts(game)?;
    Ok((raw.total, final_parts.total))
}

/// 由局面汇总跑局结果。
pub fn summarize(game: &IslandGame) -> IslandResult<RunResult> {
    if !game.is_finished() {
        return Err(IslandError::Overflow);
    }
    let mut granted = inherent_owned(game);
    if let Some(skill) = evaluation_owned(game) {
        granted.push(skill);
    }
    let raw = evaluate_parts(
        &game.stats,
        &game.stat_limits,
        game.stats.skill_pt,
        &game.hint_levels,
        game.config.trainee_card_id,
        game.trainee_style_aptitudes,
        game.trainee_distance_aptitudes,
        &granted,
        &[],
    )?;
    let final_parts = score_parts(game)?;
    let (all_stat, _, _) = data::ending_bonus(all_great(&game.grades));
    let mut final_stats = game.stats;
    for (i, v) in final_stats.values.iter_mut().enumerate() {
        let cur = *v;
        *v = cur + data::apply_stat_gain(cur, all_stat, game.stat_limits[i]);
    }
    final_stats.skill_pt = game
        .stats
        .skill_pt
        .saturating_add(data::ending_bonus(all_great(&game.grades)).1);
    Ok(RunResult {
        seed: game.config.seed,
        raw_score: raw.total,
        final_score: final_parts.total,
        attribute_score: final_parts.attribute_score,
        skill_score: final_parts.skill_score,
        pt_score: final_parts.pt_score,
        total_pt: final_parts.total_pt,
        stats: final_stats,
        grades: game.grades,
        island_trains: game.island_train_count,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::hint::HINT_SKILL_COUNT;

    #[test]
    fn status_point_matches_reference_anchors() {
        let anchors = [
            (0, 0),
            (100, 66),
            (500, 847),
            (1000, 2635),
            (1200, 3841),
            (1201, 3849),
            (1500, 6773),
            (2000, 14280),
            (2100, 16125),
            (3000, 34530),
        ];
        for (value, expected) in anchors {
            assert_eq!(status_point(value), expected, "status_point({value})");
        }
        assert_eq!(status_point(-5), 0);
    }

    #[test]
    fn status_point_marginals_increase() {
        let m_low = status_point(100) - status_point(50);
        let m_mid = status_point(1300) - status_point(1250);
        let m_high = status_point(2100) - status_point(2050);
        assert!(m_low > 0 && m_mid > m_low && m_high > m_mid);
    }

    #[test]
    fn skill_point_follows_uma_ai_sharp_reference() {
        let aptitudes = [5u8, 7, 1, 1];
        let skill = SkillScoreDefinition {
            id: 200_001,
            grade: 125,
            tags: &[101],
        };
        assert_eq!(skill_point(&skill, 1, aptitudes, aptitudes).unwrap(), 112);
        let both = SkillScoreDefinition {
            id: 200_001,
            grade: 125,
            tags: &[101, 102],
        };
        assert_eq!(skill_point(&both, 1, aptitudes, aptitudes).unwrap(), 138);
        let mixed = SkillScoreDefinition {
            id: 200_001,
            grade: 125,
            tags: &[101, 201],
        };
        assert_eq!(skill_point(&mixed, 1, aptitudes, aptitudes).unwrap(), 101);
        let gold = SkillScoreDefinition {
            id: 100_001,
            grade: 125,
            tags: &[101],
        };
        assert_eq!(skill_point(&gold, 6, aptitudes, aptitudes).unwrap(), 1020);
        let low = SkillScoreDefinition {
            id: 10_001,
            grade: 125,
            tags: &[101],
        };
        assert_eq!(skill_point(&low, 5, aptitudes, aptitudes).unwrap(), 600);
        let zero = SkillScoreDefinition {
            id: 1_000_001,
            grade: 125,
            tags: &[101],
        };
        assert_eq!(skill_point(&zero, 1, aptitudes, aptitudes).unwrap(), 0);
        assert!(matches!(
            skill_point(
                &SkillScoreDefinition {
                    id: 200_001,
                    grade: 125,
                    tags: &[101],
                },
                1,
                [0, 7, 1, 1],
                aptitudes
            ),
            Err(IslandError::InvalidAptitude(0))
        ));
    }

    #[test]
    fn hint_discount_cost_follows_reference() {
        assert_eq!(discounted_cost(180, 0), 180);
        assert_eq!(discounted_cost(180, 10), 162);
        assert_eq!(discounted_cost(180, 20), 144);
        assert_eq!(discounted_cost(180, 30), 126);
        assert_eq!(discounted_cost(180, 35), 117);
        assert_eq!(discounted_cost(180, 40), 108);
        assert_eq!(discounted_cost(113, 40), 67);
    }

    #[test]
    fn pt_reference_matches_engine_formula() {
        let stats = Stats {
            values: [0; 5],
            skill_pt: 1000,
        };
        let levels = [0u8; HINT_SKILL_COUNT];
        let parts = evaluate_parts(
            &stats,
            &crate::data::STAT_CAPS,
            1000,
            &levels,
            100_101,
            [1, 7, 7, 5],
            [2, 5, 7, 7],
            &[],
            &[],
        )
        .unwrap();
        // 剩余技能 Pt 不计入终局评价点；PT 折算仅作参考。
        assert_eq!(parts.total, parts.attribute_score + parts.skill_score);
        assert_eq!(parts.total_pt, parts.remaining_skill_pt);
        assert!(parts.pt_score >= 0);
        // 育成马可用技能会按背包买入，剩余 + 花费 = 初始预算。
        assert_eq!(parts.remaining_skill_pt + parts.spent_skill_pt, 1000);
        assert!(parts.spent_skill_pt > 0);
    }

    #[test]
    fn purchase_uses_backpack_and_counts_inherent_and_ending() {
        let game = IslandGame::new(crate::config::IslandConfig::default()).unwrap();
        let parts = score_parts(&game).unwrap();
        // 100101 5★ 固有技能 100011 Lv3 → 170×3=510 分。
        assert!(parts.learned.contains(&OwnedSkill {
            id: 100_011,
            level: 3
        }));
        // 非全大好评 → 结局技能「あるがままに」Lv3（210362）。
        assert!(parts.learned.contains(&OwnedSkill {
            id: 210_362,
            level: 3
        }));
        assert!(parts.skill_score >= 510);
        assert_eq!(parts.total, parts.attribute_score + parts.skill_score);
        assert_eq!(
            parts.remaining_skill_pt + parts.spent_skill_pt,
            420 + game.stats.skill_pt
        );
    }

    #[test]
    fn final_score_with_ending() {
        let mut g = IslandGame::new(crate::config::IslandConfig::default()).unwrap();
        g.stats = Stats {
            values: [1200; 5],
            skill_pt: 200,
        };
        g.grades = [crate::types::EvaluationGrade::Great; crate::NUM_PLANS];
        let (raw, final_s) = final_score(&g).unwrap();
        assert!(raw > 5 * 3841);
        assert!(final_s > raw);
    }

    #[test]
    fn caps_and_max_skill_pt_can_reach_us_tier() {
        // 五维触顶（默认蓝因子 [1882,1732,1732,1600,1300] 属性分 44612）
        // + 全量 Hint 槽位满级（393×5，折扣 40%）+ 技能 Pt 9999，
        // 按真实评价点公式（属性分 + 技能分）应跨过 US 阈值 63400。
        let mut g = IslandGame::new(crate::config::IslandConfig::default()).unwrap();
        g.stats = Stats {
            values: crate::data::STAT_CAPS,
            skill_pt: 9_999,
        };
        g.hint_levels = [5; HINT_SKILL_COUNT];
        g.grades = [crate::types::EvaluationGrade::Great; crate::NUM_PLANS];
        let (_, final_s) = final_score(&g).unwrap();
        assert!(final_s >= 63_400, "终局分 {final_s} 应达到 US");
        let rank = crate::data::rank::rank_for_score(final_s);
        assert!(
            rank.starts_with("US") || rank.starts_with('L'),
            "终局分 {final_s} 等级 {rank} 应不低于 US"
        );
    }

    #[test]
    fn summarize_requires_finished() {
        let g = IslandGame::new(crate::config::IslandConfig::default()).unwrap();
        assert!(summarize(&g).is_err());
    }

    #[test]
    fn plan_skills_budget_paths_keep_invariants() {
        // 默认育成马 9 个可用技能；分别在零预算、部分预算（正向/补集路径）与超大预算下检查不变量。
        let mut levels = [0u8; HINT_SKILL_COUNT];
        for (i, lv) in levels.iter_mut().enumerate().step_by(7) {
            *lv = ((i / 7) % 6) as u8;
        }
        for skill_pt in [0, 1, 200, 600, 1500, 9_999] {
            let parts = evaluate_parts(
                &Stats {
                    values: [0; 5],
                    skill_pt,
                },
                &crate::data::STAT_CAPS,
                skill_pt,
                &levels,
                100_101,
                [1, 7, 7, 5],
                [2, 5, 7, 7],
                &[],
                &[],
            )
            .unwrap();
            assert_eq!(parts.total, parts.attribute_score + parts.skill_score);
            assert!(parts.spent_skill_pt <= skill_pt);
            assert_eq!(parts.remaining_skill_pt + parts.spent_skill_pt, skill_pt);
            if skill_pt == 0 {
                assert_eq!(parts.spent_skill_pt, 0);
                assert!(parts.learned.is_empty() || parts.skill_score == 0);
            }
        }
    }
}
