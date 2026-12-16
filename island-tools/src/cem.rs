//! 黑箱策略调参：用交叉熵方法（CEM）优化 `ScoreWeights`。
//!
//! 目标函数：固定种子集上的平均终局评价点。策略评估完全确定性（同种子同权重
//! 结果逐位一致），因此种群内无需重复采样；训练集与验证集分离，避免只在调参
//! 种子上过拟合。

use island_ai::rollout::RolloutPolicy;
use island_core::config::IslandConfig;
use island_core::rng::Rng;
use island_core::search::{ScorePolicy, ScoreWeights};
use island_core::stats::{mean, paired_diff_stats, quantile};
use island_sim::{crn_seeds, run_many};
use std::time::Instant;

struct Dim {
    lo: f64,
    hi: f64,
    get: fn(&ScoreWeights) -> f64,
    set: fn(&mut ScoreWeights, f64),
}

const DIMS: [Dim; 10] = [
    Dim {
        lo: 1.0,
        hi: 4.0,
        get: |w| w.skill_pt_value,
        set: |w, v| w.skill_pt_value = v,
    },
    Dim {
        lo: 0.0,
        hi: 80.0,
        get: |w| w.bond_value,
        set: |w, v| w.bond_value = v,
    },
    Dim {
        lo: 0.0,
        hi: 1.2,
        get: |w| w.failure_penalty,
        set: |w, v| w.failure_penalty = v,
    },
    Dim {
        lo: 0.0,
        hi: 1.5,
        get: |w| w.devpt_value,
        set: |w, v| w.devpt_value = v,
    },
    Dim {
        lo: 0.0,
        hi: 80.0,
        get: |w| w.island_bond_value,
        set: |w, v| w.island_bond_value = v,
    },
    Dim {
        lo: 0.0,
        hi: 60.0,
        get: |w| w.rest_vital_value,
        set: |w, v| w.rest_vital_value = v,
    },
    Dim {
        lo: 20.0,
        hi: 90.0,
        get: |w| w.rest_target_vital,
        set: |w, v| w.rest_target_vital = v,
    },
    Dim {
        lo: 0.0,
        hi: 700.0,
        get: |w| w.tucker_value,
        set: |w, v| w.tucker_value = v,
    },
    Dim {
        lo: 0.0,
        hi: 500.0,
        get: |w| w.optional_race_value,
        set: |w, v| w.optional_race_value = v,
    },
    Dim {
        lo: -200.0,
        hi: 600.0,
        get: |w| w.island_bonus,
        set: |w, v| w.island_bonus = v,
    },
];

fn flag(args: &[String], name: &str) -> Option<String> {
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1))
        .cloned()
}

fn arg_usize(args: &[String], name: &str, default: usize) -> usize {
    flag(args, name)
        .and_then(|s| s.parse().ok())
        .unwrap_or(default)
}

fn arg_u64(args: &[String], name: &str, default: u64) -> u64 {
    flag(args, name)
        .and_then(|s| s.parse().ok())
        .unwrap_or(default)
}

fn weights_from_vec(v: &[f64]) -> ScoreWeights {
    let mut w = ScoreWeights::default();
    for (dim, &x) in DIMS.iter().zip(v.iter()) {
        (dim.set)(&mut w, x);
    }
    w
}

fn gaussian(rng: &mut Rng) -> f64 {
    let uniform = |r: &mut Rng| {
        let bits = r.next_u64() >> 11;
        (bits as f64 + 0.5) / (1u64 << 53) as f64
    };
    let u1 = uniform(rng);
    let u2 = uniform(rng);
    (-2.0 * u1.ln()).sqrt() * (std::f64::consts::TAU * u2).cos()
}

fn scores_of(results: &[island_core::types::RunResult]) -> Vec<f64> {
    results.iter().map(|r| f64::from(r.final_score)).collect()
}

fn eval_weights(
    cfg: IslandConfig,
    weights: ScoreWeights,
    seeds: &[u64],
) -> Result<Vec<f64>, Box<dyn std::error::Error>> {
    let policy = ScorePolicy::new(weights);
    Ok(scores_of(&run_many(cfg, &policy, seeds)?))
}

fn eval_rollout(
    cfg: IslandConfig,
    weights: ScoreWeights,
    seeds: &[u64],
) -> Result<Vec<f64>, Box<dyn std::error::Error>> {
    let policy = RolloutPolicy::with_weights(weights);
    Ok(scores_of(&run_many(cfg, &policy, seeds)?))
}

/// 运行 CEM 并输出训练/验证对比。
pub fn run(args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let games = arg_usize(args, "--games", 1000).max(1);
    let iters = arg_usize(args, "--iters", 20).max(1);
    let pop = arg_usize(args, "--pop", 24).max(2);
    let elite = arg_usize(args, "--elite", 6).clamp(1, pop);
    let train_master = arg_u64(args, "--seed", 500_000);
    let val_seed = arg_u64(args, "--val-seed", 777);
    let val_seed2 = arg_u64(args, "--val-seed2", 20_260_000);
    let val_games = arg_usize(args, "--val-games", 2000).max(1);
    let rollout_games = arg_usize(args, "--rollout-games", 300);

    let cfg = IslandConfig::default();
    let train_seeds = crn_seeds(train_master, games);

    println!(
        "=== CEM 调参 ScoreWeights ===\n训练集: seed={} x {} 局 | pop={} elite={} iters={}",
        train_master, games, pop, elite, iters
    );
    let t0 = Instant::now();
    let default_w = ScoreWeights::default();
    let base_train = scores_of(&run_many(cfg, &ScorePolicy::new(default_w), &train_seeds)?);
    let base_fit = mean(&base_train);
    println!("默认权重训练集均值: {:.2}", base_fit);

    let mut rng = Rng::new(train_master ^ 0xC0FF_EE00_1234_5678);
    let d = DIMS.len();
    let mut mean_v: Vec<f64> = DIMS.iter().map(|x| (x.get)(&default_w)).collect();
    let mut std_v: Vec<f64> = DIMS.iter().map(|x| (x.hi - x.lo) / 4.0).collect();
    let mut best_w = default_w;
    let mut best_fit = base_fit;

    for iter in 1..=iters {
        let mut evaluated: Vec<(f64, Vec<f64>)> = Vec::with_capacity(pop);
        // 均值本身也作为候选，保证每轮最优点不劣于上一轮。
        let mean_w = weights_from_vec(&mean_v);
        let fit0 = mean(&eval_weights(cfg, mean_w, &train_seeds)?);
        evaluated.push((fit0, mean_v.clone()));
        for _ in 1..pop {
            let cand: Vec<f64> = (0..d)
                .map(|j| (mean_v[j] + std_v[j] * gaussian(&mut rng)).clamp(DIMS[j].lo, DIMS[j].hi))
                .collect();
            let fit = mean(&eval_weights(cfg, weights_from_vec(&cand), &train_seeds)?);
            evaluated.push((fit, cand));
        }
        evaluated.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(core::cmp::Ordering::Equal));
        let iter_best = evaluated[0].0;
        if iter_best > best_fit {
            best_fit = iter_best;
            best_w = weights_from_vec(&evaluated[0].1);
        }
        let elites = &evaluated[..elite];
        let elite_mean = elites.iter().map(|x| x.0).sum::<f64>() / elite as f64;
        for j in 0..d {
            let m = elites.iter().map(|x| x.1[j]).sum::<f64>() / elite as f64;
            let var = elites.iter().map(|x| (x.1[j] - m).powi(2)).sum::<f64>() / elite as f64;
            let range = DIMS[j].hi - DIMS[j].lo;
            mean_v[j] = m;
            std_v[j] = var.sqrt().max(range * 0.01);
        }
        println!(
            "[iter {:>2}] iter_best={:.1} elite_mean={:.1} global_best={:.1} (base={:.1}, gain={:+.1}) elapsed={:.1}s",
            iter,
            iter_best,
            elite_mean,
            best_fit,
            base_fit,
            best_fit - base_fit,
            t0.elapsed().as_secs_f64()
        );
    }

    println!("\n=== 最优权重 ===");
    println!(
        "训练集: {:.2} -> {:.2} ({:+.2})",
        base_fit,
        best_fit,
        best_fit - base_fit
    );
    println!("{}", best_w.to_kv());

    // 独立验证种子（与训练集不重叠）。
    let val_seeds = crn_seeds(val_seed, val_games);
    let base_val = eval_weights(cfg, default_w, &val_seeds)?;
    let tune_val = eval_weights(cfg, best_w, &val_seeds)?;
    let (diff_mean, diff_se) = paired_diff_stats(&tune_val, &base_val);
    let wins = tune_val
        .iter()
        .zip(base_val.iter())
        .filter(|(a, b)| a > b)
        .count();
    println!(
        "\n=== 验证（score，seed={} x {} 局）===",
        val_seed, val_games
    );
    print_stats("默认", &base_val);
    print_stats("调参", &tune_val);
    println!(
        "配对差（调参 − 默认）: 均值 {:+.2}，标准误 {:.2}；胜/负 {} / {}",
        diff_mean,
        diff_se,
        wins,
        tune_val
            .iter()
            .zip(base_val.iter())
            .filter(|(a, b)| a < b)
            .count()
    );

    let val_seeds2 = crn_seeds(val_seed2, val_games);
    let base_val2 = eval_weights(cfg, default_w, &val_seeds2)?;
    let tune_val2 = eval_weights(cfg, best_w, &val_seeds2)?;
    let (diff_mean2, diff_se2) = paired_diff_stats(&tune_val2, &base_val2);
    println!(
        "\n=== 验证（score，seed={} x {} 局）===",
        val_seed2, val_games
    );
    print_stats("默认", &base_val2);
    print_stats("调参", &tune_val2);
    println!(
        "配对差（调参 − 默认）: 均值 {:+.2}，标准误 {:.2}",
        diff_mean2, diff_se2
    );

    if rollout_games > 0 {
        let rollout_seeds = crn_seeds(val_seed, rollout_games);
        let base_roll = eval_rollout(cfg, default_w, &rollout_seeds)?;
        let tune_roll = eval_rollout(cfg, best_w, &rollout_seeds)?;
        let (diff_mean_r, diff_se_r) = paired_diff_stats(&tune_roll, &base_roll);
        println!(
            "\n=== 验证（rollout 基策略权重，seed={} x {} 局）===",
            val_seed, rollout_games
        );
        print_stats("默认", &base_roll);
        print_stats("调参", &tune_roll);
        println!(
            "配对差（调参 − 默认）: 均值 {:+.2}，标准误 {:.2}",
            diff_mean_r, diff_se_r
        );
    }
    Ok(())
}

fn print_stats(label: &str, scores: &[f64]) {
    println!(
        "{} 均值: {:.2} | P50 {:.0} | P90 {:.0} | P95 {:.0} | P99 {:.0}",
        label,
        mean(scores),
        quantile(scores, 0.50).unwrap_or(0.0),
        quantile(scores, 0.90).unwrap_or(0.0),
        quantile(scores, 0.95).unwrap_or(0.0),
        quantile(scores, 0.99).unwrap_or(0.0)
    );
}
