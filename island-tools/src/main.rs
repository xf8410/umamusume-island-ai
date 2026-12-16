//! `island-tools` 外围工具入口：配对比较与 ScoreWeights 的 CEM 调参。

mod cem;
mod gate;

use island_ai::PolicyKind;
use island_core::config::IslandConfig;
use island_core::search::{DecisionPolicy, ScorePolicy, ScoreWeights};
use island_core::stats::{mean, paired_diff_stats, quantile};
use island_sim::{crn_seeds, run_many};

fn main() {
    if let Err(e) = real_main() {
        eprintln!("错误: {e}");
        std::process::exit(1);
    }
}

fn real_main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(String::as_str).unwrap_or("compare");
    let games = args
        .iter()
        .position(|a| a == "--games")
        .and_then(|i| args.get(i + 1))
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(100);
    let seed = args
        .iter()
        .position(|a| a == "--seed")
        .and_then(|i| args.get(i + 1))
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(20_260_000);
    let flag = |name: &str| -> Option<String> {
        args.iter()
            .position(|a| a == name)
            .and_then(|i| args.get(i + 1))
            .cloned()
    };

    match cmd {
        "cem" => cem::run(&args)?,
        "ga" => cem::run_ga(&args)?,
        "gate" => gate::run(&args)?,
        "compare" => {
            // 同种子 CRN 配对比较：默认 greedy vs random，可用 --a/--b 指定。
            let a_kind = PolicyKind::parse(flag("--a").as_deref().unwrap_or("greedy"))?;
            let b_kind = PolicyKind::parse(flag("--b").as_deref().unwrap_or("random"))?;
            let a_weights = flag("--a-weights")
                .map(|s| ScoreWeights::parse(&s))
                .transpose()?;
            let b_weights = flag("--b-weights")
                .map(|s| ScoreWeights::parse(&s))
                .transpose()?;
            let seeds = crn_seeds(seed, games);
            let cfg = IslandConfig::default();
            let a_tuned = build_tuned(a_kind, a_weights)?;
            let b_tuned = build_tuned(b_kind, b_weights)?;
            let a_policy: &dyn DecisionPolicy = a_tuned.as_deref().unwrap_or(a_kind.build());
            let b_policy: &dyn DecisionPolicy = b_tuned.as_deref().unwrap_or(b_kind.build());
            let a = run_many(cfg, a_policy, &seeds)?;
            let b = run_many(cfg, b_policy, &seeds)?;
            let sa: Vec<f64> = a.iter().map(|r| f64::from(r.final_score)).collect();
            let sb: Vec<f64> = b.iter().map(|r| f64::from(r.final_score)).collect();
            let (diff_mean, diff_se) = paired_diff_stats(&sa, &sb);
            let wins = sa.iter().zip(sb.iter()).filter(|(x, y)| x > y).count();
            println!("=== CRN 配对比较（{} 局）===", games);
            println!(
                "{} 均值: {:.1} | P50 {:.0} | P95 {:.0} | P99 {:.0}",
                a_kind.name(),
                mean(&sa),
                quantile(&sa, 0.50)?,
                quantile(&sa, 0.95)?,
                quantile(&sa, 0.99)?
            );
            println!(
                "{} 均值: {:.1} | P50 {:.0} | P95 {:.0} | P99 {:.0}",
                b_kind.name(),
                mean(&sb),
                quantile(&sb, 0.50)?,
                quantile(&sb, 0.95)?,
                quantile(&sb, 0.99)?
            );
            println!(
                "{} 胜局: {}/{} ({:.1}%)",
                a_kind.name(),
                wins,
                games,
                100.0 * wins as f64 / games as f64
            );
            println!(
                "配对差（{} − {}）: 均值 {:+.1}，标准误 {:.2}",
                if a_weights.is_some() {
                    "a-tuned"
                } else {
                    a_kind.name()
                },
                if b_weights.is_some() {
                    "b-tuned"
                } else {
                    b_kind.name()
                },
                diff_mean,
                diff_se
            );
        }
        "--help" | "help" => {
            println!(
                "用法: island-tools [compare|cem|ga|gate] [--a 策略] [--b 策略] [--a-weights K=V,...] [--b-weights K=V,...] [--games N] [--seed N]"
            );
            println!("gate 参数: --baselines PATH --tol 容差(默认0.005)");
            println!("cem/ga 参数: --games N --iters N --pop N --elite N --seed N --val-seed N --val-games N --rollout-games N");
            println!("策略: random | greedy | refined | race | score | rollout");
        }
        other => return Err(format!("未知命令: {other}").into()),
    }
    Ok(())
}

/// 若给出 `ScoreWeights` 且策略为 score/rollout，则构造带权重的策略。
fn build_tuned(
    kind: PolicyKind,
    weights: Option<ScoreWeights>,
) -> Result<Option<Box<dyn DecisionPolicy>>, Box<dyn std::error::Error>> {
    match (weights, kind) {
        (Some(w), PolicyKind::Score) => Ok(Some(Box::new(ScorePolicy::new(w)))),
        (Some(w), PolicyKind::Rollout) => Ok(Some(Box::new(
            island_ai::rollout::RolloutPolicy::with_weights(w),
        ))),
        (Some(_), _) => Err("--a-weights/--b-weights 仅支持 score / rollout".into()),
        (None, _) => Ok(None),
    }
}
