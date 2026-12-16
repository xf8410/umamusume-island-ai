//! 黄金基线：固定种子的整局快照。机制/策略变化导致位移时，必须显式更新并在
//! `docs/golden_baselines.md` 记录原因（参考 umaai-rs 的 golden_baselines.md）。

use island_ai::rollout::RolloutPolicy;
use island_core::config::IslandConfig;
use island_core::search::{ScorePolicy, ScoreWeights};
use island_sim::run_game;

#[test]
fn golden_score_default_seed42() {
    let cfg = IslandConfig {
        seed: 42,
        ..Default::default()
    };
    let (r, stats) = run_game(cfg, &ScorePolicy::default()).unwrap();
    assert_eq!(r.final_score, 49_489);
    assert_eq!(r.raw_score, 47_405);
    assert_eq!(r.stats.values, [1772, 1574, 1685, 1368, 1300]);
    assert_eq!(r.stats.skill_pt, 5817);
    assert_eq!(
        (
            stats.actions,
            stats.trains,
            stats.island_trains,
            stats.camp_trains
        ),
        (78, 33, 11, 14)
    );
}

#[test]
fn golden_rollout_recommended_seed42() {
    let cfg = IslandConfig {
        seed: 42,
        ..Default::default()
    };
    let (r, stats) =
        run_game(cfg, &RolloutPolicy::with_weights(ScoreWeights::RECOMMENDED)).unwrap();
    assert_eq!(r.final_score, 50_666);
    assert_eq!(r.raw_score, 48_574);
    assert_eq!(r.stats.values, [1800, 1538, 1724, 1355, 1300]);
    assert_eq!(r.stats.skill_pt, 5972);
    assert_eq!(
        (
            stats.actions,
            stats.trains,
            stats.island_trains,
            stats.camp_trains
        ),
        (78, 29, 12, 13)
    );
}
