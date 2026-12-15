//! Phase 2：1-ply Race + CRN 配对 + D-ARC 风险裁决策略。
//!
//! 在 `Stage::Train` 的决策点上：
//! 1. 取合法动作，按贪心优先级截断出至多 `candidates` 个候选；
//! 2. 每个候选在**同一局面克隆**上做 `rollouts` 次完整 rollout（`rollout_after_action`），
//!    同槽位的不同候选共享同一 RNG 起点，构成 CRN 配对；
//! 3. 每候选回传终局分样本，按 D-ARC 复合目标 `J_λ = (1−λ)·mean + λ·UCVaR_α` 裁决，
//!    取 J 最大者。

use island_core::game::action::legal_actions;
use island_core::game::IslandGame;
use island_core::search::{DecisionPolicy, GreedyPolicy};
use island_core::stats::risk_objective;
use island_core::types::Action;
use island_core::{IslandError, IslandResult};

/// Race 搜索参数。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RaceConfig {
    /// 每个候选动作的 rollout 次数。
    pub rollouts: usize,
    /// 最多评估的候选动作数（按贪心优先级截断）。
    pub candidates: usize,
    /// 上侧 CVaR 的尾比例 `α`。
    pub alpha: f64,
    /// 均值 / UCVaR 的混合权重 `λ`：`J = (1−λ)·mean + λ·UCVaR_α`。
    pub lambda: f64,
}

impl Default for RaceConfig {
    fn default() -> Self {
        Self {
            rollouts: 8,
            candidates: 5,
            alpha: 0.25,
            lambda: 0.3,
        }
    }
}

/// 1-ply Race + CRN + D-ARC 策略。
#[derive(Default)]
pub struct RacePolicy {
    /// 搜索参数。
    pub config: RaceConfig,
}

/// 与 `GreedyPolicy` 同序的候选优先级（数值越小越优先）。
fn greedy_priority(game: &IslandGame, action: Action) -> (u8, usize) {
    let caps = island_core::data::STAT_CAPS;
    let mut weakest_first: Vec<usize> = (0..5).collect();
    weakest_first.sort_by(|&a, &b| {
        let ra = game.stats.values[a] as f64 / caps[a] as f64;
        let rb = game.stats.values[b] as f64 / caps[b] as f64;
        ra.partial_cmp(&rb).unwrap_or(core::cmp::Ordering::Equal)
    });
    let rank = |stat: usize| weakest_first.iter().position(|&s| s == stat).unwrap_or(5);
    match action {
        Action::IslandTrain => (0, 0),
        Action::Train(stat) | Action::CampTrain(stat) => (1, rank(stat)),
        Action::TargetRace => (2, 0),
        Action::Rest => (3, 0),
        Action::OptionalRace => (4, 0),
        Action::TuckerOuting(_) => (5, 0),
        Action::EventUp | Action::EventDown => (6, 0),
    }
}

impl DecisionPolicy for RacePolicy {
    fn decide(&self, game: &IslandGame) -> IslandResult<Action> {
        let acts = legal_actions(game)?;
        if acts.is_empty() {
            return Err(IslandError::NoLegalAction(game.turn));
        }
        // 单一动作或关闭搜索：直接返回（不做任何 rollout）。
        if acts.len() == 1 || self.config.rollouts == 0 {
            return Ok(acts[0]);
        }

        let mut cands = acts;
        cands.sort_by_key(|&a| greedy_priority(game, a));
        cands.truncate(self.config.candidates.max(1));

        let mut best_action = cands[0];
        let mut best_j = f64::NEG_INFINITY;
        for cand in cands {
            let mut scores = Vec::with_capacity(self.config.rollouts);
            for _ in 0..self.config.rollouts {
                let r = island_sim::rollout_after_action(game, cand, &GreedyPolicy)?;
                scores.push(f64::from(r.final_score));
            }
            let j = risk_objective(&scores, self.config.lambda, self.config.alpha)?;
            if j > best_j {
                best_j = j;
                best_action = cand;
            }
        }
        Ok(best_action)
    }

    fn name(&self) -> &'static str {
        "race"
    }

    fn explain(&self, game: &IslandGame, action: Action) -> String {
        format!(
            "race 1-ply(rollouts={}, k={}, λ={}, α={}) 选 {}（回合{}·体力{}·券{}）",
            self.config.rollouts,
            self.config.candidates,
            self.config.lambda,
            self.config.alpha,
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

    #[test]
    fn race_returns_legal_and_is_deterministic() {
        let mut g = IslandGame::new(IslandConfig::default()).unwrap();
        g.turn = 10;
        g.tickets = 1;
        let p = RacePolicy {
            config: RaceConfig {
                rollouts: 2,
                candidates: 3,
                ..Default::default()
            },
        };
        let a = p.decide(&g).unwrap();
        let b = p.decide(&g).unwrap();
        assert_eq!(a, b);
        assert!(legal_actions(&g).unwrap().contains(&a));
    }

    #[test]
    fn race_zero_rollouts_falls_back_to_greedy_order() {
        let mut g = IslandGame::new(IslandConfig::default()).unwrap();
        g.turn = 10;
        g.tickets = 1;
        let p = RacePolicy {
            config: RaceConfig {
                rollouts: 0,
                ..Default::default()
            },
        };
        // 关闭搜索时按合法动作顺序返回首个（与 rollout 无关，仍须合法）。
        assert!(legal_actions(&g).unwrap().contains(&p.decide(&g).unwrap()));
    }

    #[test]
    fn race_picks_island_train_when_ticket_available() {
        let mut g = IslandGame::new(IslandConfig::default()).unwrap();
        g.turn = 10;
        g.tickets = 1;
        let p = RacePolicy {
            config: RaceConfig {
                rollouts: 4,
                candidates: 4,
                ..Default::default()
            },
        };
        // 开局发展 Pt=0，岛训收益远高于单次普通训练，搜索应选岛训。
        assert_eq!(p.decide(&g).unwrap(), Action::IslandTrain);
    }
}
