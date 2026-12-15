//! 建设计划：目标驱动的有序排队建设、必须用尽预算、按阈值逐步发券。
//!
//! 规划规则（见 `docs/mechanism.md` §2）：
//! - 有序排队：前面的设施优先建成。
//! - 每期每设施限升 1 级（同一设施升到 Lv5 需在 5 期连续排入）。
//! - 必须用尽非熟练预算：只要还能升级任意未满设施，就不允许提前提交。
//! - 路线分叉：训练设施升到 Lv3 选本能 / 熟练，选定本局不可改。

use crate::data::{self, TuckerTier};
use crate::game::{evaluation_turn, IslandGame};
use crate::types::{Facility, FacilityKind, Plan, PlanEntry, Route};
use crate::{IslandError, IslandResult, NUM_FACILITIES, NUM_PLANS};

/// 设施优先级权重（越大越优先）：速度 > 耐力 > 力量 > 智力 > 根性 > 海之家。
/// 这是凹分场景下的确定性启发式：五维中速度权重最高（评分边际高），
/// 海之家放在最后（其价值在多设施闪彩，需其它设施先建成才能放大）。
const FACILITY_PRIORITY: [u8; NUM_FACILITIES] = [5, 4, 3, 2, 1, 0];

/// 校验一份计划格数不超预算。
pub fn validate_plan(used: usize, budget: usize) -> IslandResult<()> {
    if used > budget {
        return Err(IslandError::PlanOverBudget {
            phase: 0,
            used,
            budget,
        });
    }
    Ok(())
}

/// 目标驱动的建设计划启发式。
///
/// 输入当前设施等级与路线偏好，为第 `phase` 期生成一份有序升级清单：
/// 1. 每设施最多升 1 级（`target_level = 当前等级 + 1`，且 ≤5）。
/// 2. 按 `FACILITY_PRIORITY` 降序排列，优先升级权重高且等级低的设施。
/// 3. 用尽预算：只要预算还有剩余且存在未满级设施，就继续排入。
/// 4. Lv3 升级时按 `route_pref` 选定路线（本能 / 熟练），本局不可改。
pub fn build_plan(
    phase: usize,
    tier: TuckerTier,
    current_levels: &[u8; NUM_FACILITIES],
    route_pref: Route,
) -> IslandResult<Plan> {
    let budget = data::budget_slots(phase, tier)?;
    let mut plan = Plan::new();

    // 候选设施按「优先级高、当前等级低」排序。
    let mut order: [usize; NUM_FACILITIES] = core::array::from_fn(|i| i);
    order.sort_by(|&a, &b| {
        // 主排序：优先级权重降序；次排序：当前等级升序。
        FACILITY_PRIORITY[a]
            .cmp(&FACILITY_PRIORITY[b])
            .reverse()
            .then_with(|| current_levels[a].cmp(&current_levels[b]))
    });

    for &idx in order.iter() {
        if plan.used >= budget {
            break;
        }
        let level = current_levels[idx];
        if level >= 5 {
            continue;
        }
        let kind = FacilityKind::from_index(idx)?;
        let target = level + 1;
        // 海之家最多 Lv3。
        if kind == FacilityKind::SeaHouse && target > 3 {
            continue;
        }
        let route = if target == 3 && kind.is_training() {
            Some(route_pref)
        } else {
            None
        };
        plan.push(PlanEntry {
            kind,
            target_level: target,
            route,
        })?;
    }

    validate_plan(plan.used, budget)?;
    Ok(plan)
}

/// 默认第 1 期计划（全 Lv0 起步，本能路线）。保留为 `build_plan` 的便捷封装。
pub fn default_first_plan(tier: TuckerTier) -> IslandResult<Plan> {
    build_plan(0, tier, &[0; NUM_FACILITIES], Route::Instinct)
}

/// 为第 `phase` 期制定计划并写入局面（在规划回合调用）。
pub fn set_plan(game: &mut IslandGame, phase: usize) -> IslandResult<()> {
    let route = Route::Instinct; // Phase 1：统一本能路线（属性导向）；Phase 2 可搜索路线。
    let levels = core::array::from_fn(|i| game.facilities[i].level);
    game.plans[phase] = build_plan(phase, game.tucker_tier(), &levels, route)?;
    Ok(())
}

/// 从 `plan_progress[phase]` 起建成至第 `up_to` 条（含），更新已生效条目数。
fn apply_plan_up_to(game: &mut IslandGame, phase: usize, up_to: usize) -> IslandResult<()> {
    let plan = &game.plans[phase];
    let up_to = up_to.min(plan.used);
    while game.plan_progress[phase] < up_to {
        let entry = plan
            .entries
            .get(game.plan_progress[phase])
            .copied()
            .flatten()
            .ok_or(IslandError::Overflow)?;
        let f: &mut Facility = &mut game.facilities[entry.kind.index()];
        if entry.target_level > 5 {
            return Err(IslandError::InvalidFacilityLevel(entry.target_level));
        }
        f.set_level(entry.target_level)?;
        // 路线在计划中锁定（Lv3 条目），选定后本局不可改。
        if entry.route.is_some() {
            f.route = entry.route;
        }
        game.plan_progress[phase] += 1;
    }
    Ok(())
}

/// 依据当前累计发展 Pt 与两级阈值，计算本期应建成到第几条计划。
///
/// 阈值与「格数」一一对应：每格 100 Pt，跨越第 k 道线即建成累计成本 ≤ 该线 Pt 的设施。
/// 由于本启发式每条目 = 1 级 = 1 格（本能 Lv3/4/5 为 2/2/3 格），这里用累计格数近似：
/// 前半线建成约一半预算条目，满额线建成全部条目。
fn entries_for_dev(dev: i32, tier: TuckerTier, phase: usize, total: usize) -> IslandResult<usize> {
    let (first, full) = data::thresholds(phase, tier)?;
    let d = dev.max(0) as u32;
    let built = if d >= full {
        total
    } else if d >= first {
        // 前半线：建成约半数（向上取整），至少 1 条。
        total.div_ceil(2).max(1).min(total)
    } else {
        0
    };
    Ok(built)
}

/// 跨越发展 Pt 阈值时结算：按序建成设施并发券。
///
/// 返回本次新发券数（恒为 1，遵循「不叠加」置券）。
/// 第 65 回合固定赠送 2 张、持券上限 3 属独立事件，见 `IslandGame::end_turn`。
pub fn settle_thresholds(game: &mut IslandGame) -> IslandResult<u32> {
    let tier = game.tucker_tier();
    let phase = game.current_plan.min(NUM_PLANS - 1);
    let dev = game.dev_pt[phase];
    let total = game.plans[phase].used;
    let built = entries_for_dev(dev, tier, phase, total)?;

    // 审计 M8：同步推进 threshold_crossed，供 ticket.rs 的临近阈值判据使用。
    let (first, full) = data::thresholds(phase, tier)?;
    let d = dev.max(0);
    game.threshold_crossed = if d >= full as i32 {
        2
    } else if d >= first as i32 {
        1
    } else {
        0
    };

    if built <= game.plan_progress[phase] {
        return Ok(0);
    }
    apply_plan_up_to(game, phase, built)?;

    // 阈值发券遵循「不叠加」：置为 1 张（旧券被覆盖浪费）。
    // 第 65 回合固定 +2 券是独立事件，已移至 IslandGame::end_turn（审计 S2）。
    game.tickets = 1;
    Ok(1)
}

/// 是否处于评价会回合。
pub fn is_evaluation_turn(turn: usize) -> Option<usize> {
    evaluation_turn(turn)
}

/// 规划回合：第 3 回合制定第 1 期；其余期在评价会后紧接制定（不占行动回合）。
/// 返回该回合应制定的期号。
pub fn planning_turn(turn: usize) -> Option<usize> {
    match turn {
        2 => Some(0), // 第 3 回合（索引 2）行动前制定第 1 期
        _ => None,    // 第 2–5 期在评价会结算后立即制定，见 sim
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_plan_uses_budget_and_limits_one_per_facility() {
        let p = build_plan(0, 0, &[0; NUM_FACILITIES], Route::Instinct).unwrap();
        assert_eq!(p.used, 3);
        // 每设施最多 1 条：无重复设施。
        let kinds: Vec<_> = p.iter().map(|e| e.kind.index()).collect();
        let mut uniq = kinds.clone();
        uniq.sort_unstable();
        uniq.dedup();
        assert_eq!(kinds.len(), uniq.len());
        let p2 = build_plan(0, 2, &[0; NUM_FACILITIES], Route::Instinct).unwrap();
        assert_eq!(p2.used, 4);
    }

    #[test]
    fn build_plan_priority_order() {
        // 全 Lv0：优先级 速度 > 耐力 > 力量，故前三条依次。
        let p = build_plan(0, 0, &[0; NUM_FACILITIES], Route::Instinct).unwrap();
        let kinds: Vec<_> = p.iter().map(|e| e.kind).collect();
        assert_eq!(kinds[0], FacilityKind::Speed);
        assert_eq!(kinds[1], FacilityKind::Stamina);
        assert_eq!(kinds[2], FacilityKind::Power);
    }

    #[test]
    fn build_plan_skips_maxed_facilities() {
        // 速度已满级：不应再排入速度。
        let levels = [5, 0, 0, 0, 0, 0];
        let p = build_plan(0, 0, &levels, Route::Instinct).unwrap();
        assert!(p.iter().all(|e| e.kind != FacilityKind::Speed));
    }

    #[test]
    fn validate_plan_bounds() {
        assert!(validate_plan(3, 3).is_ok());
        assert!(validate_plan(4, 3).is_err());
    }

    #[test]
    fn threshold_builds_progressively() {
        let mut g = IslandGame::new(crate::config::IslandConfig::default()).unwrap();
        g.plans[0] = default_first_plan(g.tucker_tier()).unwrap();
        // 前半线（档2: 200）：建成约半数。
        g.dev_pt[0] = 200;
        assert_eq!(settle_thresholds(&mut g).unwrap(), 1);
        let half = g.plan_progress[0];
        assert!(half >= 1 && half < g.plans[0].used);
        // 满额线（档2: 400）：建成全部，但不再重复发券（不叠加）。
        g.dev_pt[0] = 400;
        settle_thresholds(&mut g).unwrap();
        assert_eq!(g.plan_progress[0], g.plans[0].used);
    }

    #[test]
    fn set_plan_respects_max_level() {
        let mut g = IslandGame::new(crate::config::IslandConfig::default()).unwrap();
        // 速度已满级：不应再排入。
        g.facilities[FacilityKind::Speed.index()]
            .set_level(5)
            .unwrap();
        set_plan(&mut g, 0).unwrap();
        assert!(g.plans[0].iter().all(|e| e.kind != FacilityKind::Speed));
    }

    #[test]
    fn lv3_entry_locks_route() {
        // 第 2 期把速度从 Lv2 升到 Lv3，条目应锁定本能路线。
        let p = build_plan(1, 0, &[2, 0, 0, 0, 0, 0], Route::Proficiency).unwrap();
        let speed = p.iter().find(|e| e.kind == FacilityKind::Speed).unwrap();
        assert_eq!(speed.target_level, 3);
        assert_eq!(speed.route, Some(Route::Proficiency));
    }
}
