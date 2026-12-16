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
    assert_eq!(r.final_score, 44_568);
    assert_eq!(r.raw_score, 42_604);
    assert_eq!(r.stats.values, [1579, 1501, 1618, 1356, 1300]);
    assert_eq!(r.stats.skill_pt, 5562);
    assert_eq!(
        (
            stats.actions,
            stats.trains,
            stats.island_trains,
            stats.camp_trains
        ),
        (78, 35, 11, 13)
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
    assert_eq!(r.final_score, 50_591);
    assert_eq!(r.raw_score, 48_089);
    assert_eq!(r.stats.values, [1802, 1417, 1716, 1344, 1300]);
    assert_eq!(r.stats.skill_pt, 5715);
    assert_eq!(
        (
            stats.actions,
            stats.trains,
            stats.island_trains,
            stats.camp_trains
        ),
        (78, 32, 12, 12)
    );
}
