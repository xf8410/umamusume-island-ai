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

/// 设施优先级权重（越大越优先）：根性 > 速度 > 耐力 > 海之家 > 智力 > 力量。
///
/// 由 720 种优先级排列 × 2 条路线在 W2 权重下同种子配对扫描定稿：
/// 相对旧序 `[3, 4, 0, 5, 1, 2]`（根性优先）在 42 / 777 / 314159 三个种子上
/// 分别 +46.3 / +23.6 / +29.1 分（均同向），其余排列与路线无更优解。
/// 熟练路线全面优于本能路线。
pub const DEFAULT_PLAN_PRIORITY: [u8; NUM_FACILITIES] = [4, 3, 0, 5, 1, 2];

/// 默认路线偏好：熟练路线（Lv3 起生效）。
pub const DEFAULT_PLAN_ROUTE: Route = Route::Proficiency;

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

/// 单条计划项对应的 master 累计成本增量（单位：格 = 100 Pt）。
///
/// 与 `single_mode_11_facility_lv_up` 的 cost/100 完全一致：
/// 本能 Lv1..5 = 1/1/2/2/3，熟练 Lv1..5 = 1/1/1/1/2，海之家 = 2/3/3。
pub fn entry_cost(entry: &PlanEntry) -> usize {
    let kind = entry.kind;
    let target = entry.target_level;
    let route = entry.route;
    let total_to = data::facility_total_slots(kind, target, route);
    let total_prev = data::facility_total_slots(kind, target.saturating_sub(1), route);
    total_to.saturating_sub(total_prev)
}

/// 目标驱动的建设计划启发式（按 master 成本约束预算）。
///
/// 输入当前设施状态与路线偏好，为第 `phase` 期生成一份有序升级清单：
/// 1. 每设施最多升 1 级（`target_level = 当前等级 + 1`，且 ≤5）。
/// 2. 按 `priority`（默认 [`DEFAULT_PLAN_PRIORITY`]）降序排列，优先升级权重高且等级低的设施。
/// 3. 累计成本不得超过本期预算（`planning_cost`）；剩余预算可继续排入更便宜的升级。
/// 4. Lv3 升级时按 `route_pref` 选定路线（本能 / 熟练），本局不可改。
pub fn build_plan(
    phase: usize,
    tier: TuckerTier,
    facilities: &[Facility; NUM_FACILITIES],
    route_pref: Route,
) -> IslandResult<Plan> {
    build_plan_with_priority(
        phase,
        tier,
        facilities,
        route_pref,
        DEFAULT_PLAN_PRIORITY,
        3,
    )
}

/// 与 [`build_plan`] 相同，但使用给定的设施优先级（数值越大越优先）。
pub fn build_plan_with_priority(
    phase: usize,
    tier: TuckerTier,
    facilities: &[Facility; NUM_FACILITIES],
    route_pref: Route,
    priority: [u8; NUM_FACILITIES],
    sea_house_max: u8,
) -> IslandResult<Plan> {
    let budget = data::budget_slots(phase, tier)?;
    let mut plan = Plan::new();
    let mut spent = 0usize;

    // 候选设施按「优先级高、当前等级低」排序。
    let mut order: [usize; NUM_FACILITIES] = core::array::from_fn(|i| i);
    order.sort_by(|&a, &b| {
        // 主排序：优先级权重降序；次排序：当前等级升序。
        priority[a]
            .cmp(&priority[b])
            .reverse()
            .then_with(|| facilities[a].level.cmp(&facilities[b].level))
    });

    for &idx in order.iter() {
        let f = &facilities[idx];
        let level = f.level;
        if level >= 5 {
            continue;
        }
        let kind = FacilityKind::from_index(idx)?;
        let target = level + 1;
        // 海之家受配置上限约束（默认 2；凹分不点 Lv3）。
        if kind == FacilityKind::SeaHouse && target > sea_house_max.min(3) {
            continue;
        }
        let chosen_route = route_pref;
        let route = if target == 3 && kind.is_training() {
            Some(chosen_route)
        } else {
            None
        };
        // 成本按实际路线计算：Lv3 起路线生效（Lv>3 沿用已锁定路线）。
        let eff_route = if target >= 3 {
            if target == 3 {
                Some(chosen_route)
            } else {
                f.route
            }
        } else {
            None
        };
        let total_to = data::facility_total_slots(kind, target, eff_route);
        let total_prev = data::facility_total_slots(kind, target - 1, eff_route);
        let cost = total_to.saturating_sub(total_prev);
        if spent + cost > budget {
            // 当前设施放不下：跳过，继续尝试更便宜的设施以尽量用尽预算。
            continue;
        }
        plan.push(PlanEntry {
            kind,
            target_level: target,
            route,
        })?;
        spent += cost;
    }

    validate_plan(spent, budget)?;
    Ok(plan)
}

/// 默认第 1 期计划（全 Lv0 起步，熟练路线）。保留为 `build_plan` 的便捷封装。
pub fn default_first_plan(tier: TuckerTier) -> IslandResult<Plan> {
    build_plan(
        0,
        tier,
        &[Facility::new(); NUM_FACILITIES],
        DEFAULT_PLAN_ROUTE,
    )
}

/// 为第 `phase` 期制定计划并写入局面（在规划回合调用）。
pub fn set_plan(game: &mut IslandGame, phase: usize) -> IslandResult<()> {
    let facilities = game.facilities;
    game.plans[phase] = build_plan_with_priority(
        phase,
        game.tucker_tier(),
        &facilities,
        game.config.plan_route,
        game.config.plan_priority,
        game.config.sea_house_max_level,
    )?;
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

/// 依据当前发展 Pt 与两级阈值（master `single_mode_11_gain_training_pt`）计算应建成前缀。
///
/// 实包口径（UmaAiSharp construction-06，710/710 匹配）：里程碑 = 已达到的最高阈值，
/// 按计划顺序累加 master 成本（1 格 = 100 Pt），累计成本 ≤ 里程碑的条目建成。
fn built_entries_for_dev(
    dev: i32,
    tier: TuckerTier,
    phase: usize,
    plan: &Plan,
) -> IslandResult<usize> {
    let (first, full) = data::thresholds(phase, tier)?;
    let d = dev.max(0) as u32;
    let milestone = if d >= full {
        full
    } else if d >= first {
        first
    } else {
        return Ok(0);
    };
    let mut cumulative = 0usize;
    let mut built = 0usize;
    for entry in plan.iter() {
        cumulative += entry_cost(&entry);
        if cumulative * 100 <= milestone as usize {
            built += 1;
        } else {
            break;
        }
    }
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
    let built = built_entries_for_dev(dev, tier, phase, &game.plans[phase])?;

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
        let p = build_plan(0, 0, &[Facility::new(); NUM_FACILITIES], Route::Instinct).unwrap();
        assert_eq!(p.used, 3);
        // 每设施最多 1 条：无重复设施。
        let kinds: Vec<_> = p.iter().map(|e| e.kind.index()).collect();
        let mut uniq = kinds.clone();
        uniq.sort_unstable();
        uniq.dedup();
        assert_eq!(kinds.len(), uniq.len());
        let p2 = build_plan(0, 2, &[Facility::new(); NUM_FACILITIES], Route::Instinct).unwrap();
        assert_eq!(p2.used, 4);
    }

    #[test]
    fn build_plan_priority_order() {
        // 全 Lv0：优先级 根性 > 速度 > 耐力，故前三条依次。
        let p = build_plan(0, 0, &[Facility::new(); NUM_FACILITIES], Route::Instinct).unwrap();
        let kinds: Vec<_> = p.iter().map(|e| e.kind).collect();
        assert_eq!(kinds[0], FacilityKind::Guts);
        assert_eq!(kinds[1], FacilityKind::Speed);
        assert_eq!(kinds[2], FacilityKind::Stamina);
    }

    #[test]
    fn build_plan_skips_maxed_facilities() {
        // 速度已满级：不应再排入速度。
        let mut facs = [Facility::new(); NUM_FACILITIES];
        facs[FacilityKind::Speed.index()].level = 5;
        let p = build_plan(0, 0, &facs, Route::Instinct).unwrap();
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
        let mut facs = [Facility::new(); NUM_FACILITIES];
        facs[FacilityKind::Speed.index()].level = 2;
        let p = build_plan(1, 0, &facs, Route::Proficiency).unwrap();
        let speed = p.iter().find(|e| e.kind == FacilityKind::Speed).unwrap();
        assert_eq!(speed.target_level, 3);
        assert_eq!(speed.route, Some(Route::Proficiency));
    }
}
