//! 1-ply 确定性 Rollout 策略：以 `ScorePolicy` 为基策略。
//!
//! 在每个 `Stage::Train` 决策点，对全部合法动作逐个执行一次
//! `rollout_after_action`（应用动作后由 `ScorePolicy` 走完剩余回合），
//! 取终局分最高者。由于基策略本身是可行策略之一，该 1-ply 改进在相同种子下
//! 至少不劣于基策略，并在长程取舍（设施/羁绊/体力）上优于纯即时贪心。

use island_core::game::action::legal_actions;
use island_core::game::IslandGame;
use island_core::search::{DecisionPolicy, ScorePolicy, ScoreWeights};
use island_core::types::Action;
use island_core::{IslandError, IslandResult};

/// 以 `ScorePolicy` 为基策略的 1-ply 确定性 Rollout 策略。
#[derive(Default)]
pub struct RolloutPolicy {
    /// rollout 使用的基策略（可带自定义权重）。
    pub base: ScorePolicy,
}

impl RolloutPolicy {
    /// 以给定权重构造 Rollout 基策略。
    pub fn with_weights(weights: ScoreWeights) -> Self {
        Self {
            base: ScorePolicy::new(weights),
        }
    }
}

impl DecisionPolicy for RolloutPolicy {
    fn decide(&self, game: &IslandGame) -> IslandResult<Action> {
        let acts = legal_actions(game)?;
        if acts.is_empty() {
            return Err(IslandError::NoLegalAction(game.turn));
        }
        let mut best_action = acts[0];
        let mut best_score = i64::MIN;
        for action in acts {
            let r = island_sim::rollout_after_action(game, action, &self.base)?;
            let score = i64::from(r.final_score);
            if score > best_score {
                best_score = score;
                best_action = action;
            }
        }
        Ok(best_action)
    }

    fn name(&self) -> &'static str {
        "rollout"
    }

    fn explain(&self, game: &IslandGame, action: Action) -> String {
        format!(
            "rollout 1-ply(base=score) 选 {}（回合{}·体力{}·券{}）",
            action.label(),
            game.turn + 1,
            game.vital,
            game.tickets
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use island_core::config::IslandConfig;
    use island_core::types::Stage;

    #[test]
    fn rollout_returns_legal_and_is_deterministic() {
        let mut g = IslandGame::new(IslandConfig {
            seed: 0,
            ..Default::default()
        })
        .unwrap();
        g.turn = 24;
        g.stage = Stage::Train;
        g.phase = island_core::game::phase_for_turn(24);
        g.tickets = 1;
        g.tucker_met = true;
        let policy = RolloutPolicy::default();
        let a = policy.decide(&g).unwrap();
        let b = policy.decide(&g).unwrap();
        assert_eq!(a, b);
        assert!(legal_actions(&g).unwrap().contains(&a));
    }
}
