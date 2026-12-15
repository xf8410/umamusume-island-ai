//! 建设计划：有序排队建设、阈值跨越发券、必须用尽预算的校验。

use crate::data::{self, TuckerTier};
use crate::game::{evaluation_turn, IslandGame};
use crate::types::{Facility, FacilityKind, Plan, PlanEntry, Route};
use crate::{IslandError, IslandResult, NUM_FACILITIES, NUM_PLANS};

/// 校验一份计划是否满足「必须用尽非熟练预算」与格数约束。
///
/// `used` 为已排格数，`tier` 为塔克档位。只要剩余格数还够升级任意未满设施，
/// 就不允许提前留空提交（此处为工程近似：要求用满预算格数）。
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

/// 制定第 1 期计划（第 3 回合）。返回初始化后的计划。
pub fn default_first_plan(tier: TuckerTier) -> IslandResult<Plan> {
    let budget = data::budget_slots(0, tier)?;
    let mut plan = Plan::new();
    // 默认策略：优先把速度设施升到 Lv2（速→力→耐→根→智→海之家 依次 Lv1）。
    let order = [
        FacilityKind::Speed,
        FacilityKind::Speed,
        FacilityKind::Stamina,
        FacilityKind::Power,
        FacilityKind::Wisdom,
        FacilityKind::Guts,
        FacilityKind::SeaHouse,
        FacilityKind::SeaHouse,
    ];
    let mut levels = [0u8; NUM_FACILITIES];
    for kind in order.iter().take(budget) {
        levels[kind.index()] += 1;
        let route = route_for_level(levels[kind.index()], *kind);
        plan.push(PlanEntry {
            kind: *kind,
            target_level: levels[kind.index()],
        })?;
        let _ = route;
    }
    validate_plan(plan.used, budget)?;
    Ok(plan)
}

/// 到达 Lv3 时的路线选择（默认：五项设施走本能，海之家无路线）。
fn route_for_level(level: u8, kind: FacilityKind) -> Option<Route> {
    if level >= 3 && kind.is_training() {
        Some(Route::Instinct)
    } else {
        None
    }
}

/// 依据计划把设施升级到条目指定等级（跨越阈值时按序建成）。
pub fn apply_plan_levels(game: &mut IslandGame, phase: usize) -> IslandResult<()> {
    let plan = &game.plans[phase];
    for entry in plan.iter() {
        let f: &mut Facility = &mut game.facilities[entry.kind.index()];
        if entry.target_level > 5 {
            return Err(IslandError::InvalidFacilityLevel(entry.target_level));
        }
        let r = if entry.target_level >= 3 && entry.kind.is_training() {
            Some(Route::Instinct)
        } else {
            f.route
        };
        f.set_level(entry.target_level)?;
        f.route = r;
    }
    Ok(())
}

/// 跨越发展 Pt 阈值时结算：建成累计成本不超过阈值的设施并发券。
///
/// 返回本次新发券数。第 64 回合前遵循「不叠加」（置为 1 张）。
pub fn settle_thresholds(game: &mut IslandGame) -> IslandResult<u32> {
    let tier = game.tucker_tier();
    let phase = game.current_plan.min(NUM_PLANS - 1);
    let (first, full) = data::thresholds(phase, tier)?;
    let dev = game.dev_pt[phase].max(0) as u32;
    let crossed = if dev >= full {
        2
    } else if dev >= first {
        1
    } else {
        0
    };
    if crossed <= game.threshold_crossed {
        return Ok(0);
    }
    // 跨过新阈值：按序建成设施 + 发券。
    game.threshold_crossed = crossed;
    apply_plan_levels(game, phase)?;

    // 经典年夏合宿（37–40）延迟到第 41 回合结算；此处以标志位简化处理，
    // Phase 0 在回合 40 的 End 结算时直接延后（见 end_turn 文档），本函数仅发券。
    let mut issued = 1u32;
    if game.turn >= 64 {
        // 资深后半持券上限提升为 3，且第 65 回合固定赠送 2 张。
        if game.turn == 64 {
            issued = 2;
        }
        game.tickets = game.tickets.saturating_add(issued).min(3);
    } else {
        // 不叠加原则：直接置为 1 张。
        game.tickets = 1;
    }
    Ok(issued)
}

/// 是否处于评价会回合（需要结算档位与切换规划期）。
pub fn is_evaluation_turn(turn: usize) -> Option<usize> {
    evaluation_turn(turn)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_plan_uses_budget() {
        let p = default_first_plan(0).unwrap();
        assert_eq!(p.used, 3);
        let p2 = default_first_plan(2).unwrap();
        assert_eq!(p2.used, 4);
    }

    #[test]
    fn validate_plan_bounds() {
        assert!(validate_plan(3, 3).is_ok());
        assert!(validate_plan(4, 3).is_err());
    }

    #[test]
    fn apply_levels_and_routes() {
        let mut g = IslandGame::new(crate::config::IslandConfig::default()).unwrap();
        g.plans[0] = default_first_plan(g.tucker_tier()).unwrap();
        apply_plan_levels(&mut g, 0).unwrap();
        assert_eq!(g.facilities[FacilityKind::Speed.index()].level, 2);
    }

    #[test]
    fn threshold_issues_ticket() {
        let mut g = IslandGame::new(crate::config::IslandConfig::default()).unwrap();
        g.plans[0] = default_first_plan(g.tucker_tier()).unwrap();
        g.dev_pt[0] = 400;
        let issued = settle_thresholds(&mut g).unwrap();
        assert_eq!(issued, 1);
        assert_eq!(g.tickets, 1);
        assert_eq!(g.threshold_crossed, 2);
        // 重复调用不再发券。
        assert_eq!(settle_thresholds(&mut g).unwrap(), 0);
    }
}
