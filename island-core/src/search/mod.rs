//! 决策接口：Phase 0 提供随机/贪心 baseline，Phase 2+ 接入 Race/CRN/D-ARC。

use crate::game::action::legal_actions;
use crate::game::IslandGame;
use crate::types::Action;
use crate::IslandResult;

/// 决策器契约。后续 Race/D-ARC 搜索实现同一 trait。
pub trait DecisionPolicy {
    /// 给定局面，返回本回合动作。
    fn decide(&self, game: &IslandGame) -> IslandResult<Action>;
    /// 策略名。
    fn name(&self) -> &'static str;
    /// 对已选动作给出人类可读理由（用于复盘轨迹；默认实现给通用描述）。
    fn explain(&self, game: &IslandGame, action: Action) -> String {
        format!(
            "{}（回合{}·{:?}·体力{}·券{}）",
            action.label(),
            game.turn + 1,
            game.phase,
            game.vital,
            game.tickets
        )
    }
}

/// 随机 baseline：在合法动作中均匀随机选取。
pub struct RandomPolicy;

impl DecisionPolicy for RandomPolicy {
    fn decide(&self, game: &IslandGame) -> IslandResult<Action> {
        let acts = legal_actions(game)?;
        if acts.is_empty() {
            return Err(crate::IslandError::NoLegalAction(game.turn));
        }
        let mut rng = game.rng.derive(game.turn as u64 ^ 0xA5A5_A5A5);
        let idx = rng.below(acts.len() as u64) as usize;
        Ok(acts[idx])
    }

    fn name(&self) -> &'static str {
        "random"
    }
}

/// 贪心 baseline：优先岛训 > 训练相对最弱属性 > 目标赛 > 休息 > 其它。
pub struct GreedyPolicy;

impl DecisionPolicy for GreedyPolicy {
    fn decide(&self, game: &IslandGame) -> IslandResult<Action> {
        let acts = legal_actions(game)?;
        if acts.is_empty() {
            return Err(crate::IslandError::NoLegalAction(game.turn));
        }
        // 训练属性按「当前值 / 上限」归一化的升序排名（越靠前越弱，越优先练）。
        let caps = crate::data::STAT_CAPS;
        let mut weakest_first: Vec<usize> = (0..5).collect();
        weakest_first.sort_by(|&a, &b| {
            let ra = game.stats.values[a] as f64 / caps[a] as f64;
            let rb = game.stats.values[b] as f64 / caps[b] as f64;
            ra.partial_cmp(&rb).unwrap_or(core::cmp::Ordering::Equal)
        });
        let rank =
            |stat: usize| -> usize { weakest_first.iter().position(|&s| s == stat).unwrap_or(5) };
        let priority = |a: Action| -> (u8, usize) {
            match a {
                Action::IslandTrain => (0, 0),
                Action::Train(stat) => (1, rank(stat)),
                Action::CampTrain(stat) => (1, rank(stat)),
                Action::TargetRace => (2, 0),
                Action::Rest => (3, 0),
                Action::OptionalRace => (4, 0),
                Action::TuckerOuting(_) => (5, 0),
                Action::EventUp | Action::EventDown => (6, 0),
            }
        };
        let best = acts
            .iter()
            .copied()
            .min_by_key(|&a| priority(a))
            .ok_or(crate::IslandError::NoLegalAction(game.turn))?;
        Ok(best)
    }

    fn name(&self) -> &'static str {
        "greedy"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::IslandConfig;

    #[test]
    fn random_policy_returns_legal() {
        let mut g = IslandGame::new(IslandConfig::default()).unwrap();
        g.turn = 10;
        g.tickets = 1;
        let a = RandomPolicy.decide(&g).unwrap();
        assert!(legal_actions(&g).unwrap().contains(&a));
    }

    #[test]
    fn greedy_prefers_island_train() {
        let mut g = IslandGame::new(IslandConfig::default()).unwrap();
        g.turn = 10;
        g.tickets = 1;
        assert_eq!(GreedyPolicy.decide(&g).unwrap(), Action::IslandTrain);
    }
}
