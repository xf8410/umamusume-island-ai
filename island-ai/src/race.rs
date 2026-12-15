//! Phase 2：1-ply Race + CRN 配对 + D-ARC 风险裁决策略。
//!
//! 在 `Stage::Train` 的决策点上：
//! 1. 取合法动作，按贪心优先级截断出至多 `candidates` 个候选；
//! 2. 每个候选在**同一局面克隆**上按 `rollouts` 次完整 rollout（`rollout_after_action`），
//!    同槽位的不同候选共享同一 RNG 起点，构成 CRN 配对；同候选每次 rollout 为同一
//!    确定性纯函数（同局面 + 同种子），样本值相同，实现上只算一次并复制成 `rollouts` 个样本；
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
    let caps = game.stat_limits;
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

        // CRN 配对下同一候选的每次 rollout 状态/RNG 起点完全相同：
        // `rollout_after_action` 是 `(局面, 动作, 种子)` 的纯函数，重复 rollout
        // 产生同一终局分。先算一次候选终局分，再按 `rollouts` 复制成原样本向量，
        // 与逐次 rollout 的 `risk_objective` 输入逐位一致（对齐 matsuri「收口重复计算」）。
        let rollouts = self.config.rollouts.max(1);
        let eval_candidate = |cand: Action| -> IslandResult<f64> {
            let r = island_sim::rollout_after_action(game, cand, &GreedyPolicy)?;
            let score = f64::from(r.final_score);
            let scores = vec![score; rollouts];
            risk_objective(&scores, self.config.lambda, self.config.alpha)
        };

        // 候选按原顺序串行评估（单次 rollout 仅数十微秒，逐决策 spawn 线程的开销
        // 高于并行收益；批量跑局并行由 `island-sim::run_many` 在外层按种子分块）。
        let js: Vec<IslandResult<f64>> = cands.iter().copied().map(eval_candidate).collect();
        let mut best_action = cands[0];
        let mut best_j = f64::NEG_INFINITY;
        for (cand, j) in cands.iter().copied().zip(js) {
            let j = j?;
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
    use island_core::types::Stage;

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
    fn race_rollout_count_does_not_change_decision() {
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
        let one = RacePolicy {
            config: RaceConfig {
                rollouts: 1,
                candidates: 4,
                ..Default::default()
            },
        };
        let many = RacePolicy {
            config: RaceConfig {
                rollouts: 8,
                candidates: 4,
                ..Default::default()
            },
        };
        assert_eq!(one.decide(&g).unwrap(), many.decide(&g).unwrap());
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
        // 固定回合事件 / 普通故事 / 赛程粉丝 / Hint / 塔克重复事件接入后，
        // 单次 rollout 的终局分差很薄，不同种子下普通训练可能反超。此处固定
        // 一个岛训优势仍为正的种子，专测"券可用时岛训优先"的选择逻辑。
        let mut g = IslandGame::new(IslandConfig {
            seed: 0,
            ..Default::default()
        })
        .unwrap();
        g.turn = 24;
        // 测试必须落在真实的训练决策阶段，否则 rollout 会在同回合多执行一次动作。
        g.stage = Stage::Train;
        g.phase = island_core::game::phase_for_turn(24);
        g.tickets = 1;
        // 塔克首遇奖励（速/耐/力+5 等）是强力免费奖励，会让"先普通训练触发首遇"
        // 优于"先岛训"；此处标记已首遇，排除其干扰，专测"岛训收益高于单次普通训练"。
        g.tucker_met = true;
        let p = RacePolicy {
            config: RaceConfig {
                rollouts: 4,
                candidates: 4,
                ..Default::default()
            },
        };
        // 开局发展 Pt=0，岛训（发展 Pt 换设施）优于单次普通训练，搜索应选岛训。
        assert_eq!(p.decide(&g).unwrap(), Action::IslandTrain);
    }
}
