//! 硬守门：固定种子的策略基线、确定性与 rollout 改进不变量。
//!
//! 参考 umaai-matsuri 的 bench gate / umaai-rs 的 golden baseline：分数门槛
//! 单独记录在 `bench/baselines.txt`，机制或策略改动导致低于下界即失败，
//! 必须显式重录基线并在 `docs/golden_baselines.md` 说明原因。

use island_ai::PolicyKind;
use island_core::config::IslandConfig;
use island_core::search::{DecisionPolicy, ScorePolicy, ScoreWeights};
use island_sim::{crn_seeds, run_many};

/// 一行基线：`标签 策略 权重档 种子 局数 下界均值`。
#[derive(Debug, Clone)]
struct Baseline {
    label: String,
    policy: PolicyKind,
    weights: Weights,
    seed: u64,
    games: usize,
    min_mean: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Weights {
    Default,
    Recommended,
}

fn parse(path: &str) -> Result<Vec<Baseline>, Box<dyn std::error::Error>> {
    let text = std::fs::read_to_string(path)?;
    let mut out = Vec::new();
    for (lineno, raw) in text.lines().enumerate() {
        let line = raw.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() != 6 {
            return Err(format!("{path}:{}: 需要 6 列，实际 {}", lineno + 1, parts.len()).into());
        }
        let label = parts[0].to_string();
        let policy = PolicyKind::parse(parts[1])?;
        let weights = match parts[2] {
            "default" => Weights::Default,
            "recommended" => Weights::Recommended,
            other => return Err(format!("{path}:{}: 未知权重档 {other}", lineno + 1).into()),
        };
        let seed: u64 = parts[3].parse()?;
        let games: usize = parts[4].parse()?;
        let min_mean: f64 = parts[5].parse()?;
        out.push(Baseline {
            label,
            policy,
            weights,
            seed,
            games,
            min_mean,
        });
    }
    if out.is_empty() {
        return Err(format!("{path}: 没有基线行").into());
    }
    Ok(out)
}

fn scores(
    cfg: IslandConfig,
    policy: &dyn DecisionPolicy,
    seeds: &[u64],
) -> Result<Vec<i32>, Box<dyn std::error::Error>> {
    Ok(run_many(cfg, policy, seeds)?
        .iter()
        .map(|r| r.final_score)
        .collect())
}

fn mean(v: &[i32]) -> f64 {
    v.iter().map(|&x| i64::from(x)).sum::<i64>() as f64 / v.len().max(1) as f64
}

/// 运行硬守门；任一项失败返回错误（非零退出码）。
pub fn run(args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let path = args
        .iter()
        .position(|a| a == "--baselines")
        .and_then(|i| args.get(i + 1))
        .cloned()
        .unwrap_or_else(|| "bench/baselines.txt".to_string());
    let tol: f64 = args
        .iter()
        .position(|a| a == "--tol")
        .and_then(|i| args.get(i + 1))
        .and_then(|s| s.parse().ok())
        .unwrap_or(0.005);
    let baselines = parse(&path)?;
    println!(
        "=== 硬守门（{} 条基线，容差 {:.2}%）===",
        baselines.len(),
        tol * 100.0
    );

    let mut failures = Vec::new();
    for b in &baselines {
        let seeds = crn_seeds(b.seed, b.games);
        let cfg = IslandConfig {
            seed: b.seed,
            ..Default::default()
        };
        let policy = b.policy.build();
        let owned: Option<Box<dyn DecisionPolicy>> = match (b.weights, b.policy) {
            (Weights::Recommended, PolicyKind::Score) => {
                Some(Box::new(ScorePolicy::new(ScoreWeights::RECOMMENDED)))
            }
            (Weights::Recommended, PolicyKind::Rollout) => Some(Box::new(
                island_ai::rollout::RolloutPolicy::with_weights(ScoreWeights::RECOMMENDED),
            )),
            (Weights::Default, _) => None,
            (Weights::Recommended, _) => {
                return Err(format!("{}: recommended 权重仅支持 score/rollout", b.label).into());
            }
        };
        let policy_ref: &dyn DecisionPolicy = owned.as_deref().unwrap_or(policy);
        let sc = scores(cfg, policy_ref, &seeds)?;
        let m = mean(&sc);
        let floor = b.min_mean * (1.0 - tol);
        let ok = m >= floor;
        println!(
            "{} {} | 均值 {:.1}（下界 {:.1}）| {}",
            if ok { "PASS" } else { "FAIL" },
            b.label,
            m,
            floor,
            if ok {
                ""
            } else {
                "低于基线，需重录并说明原因"
            }
        );
        if !ok {
            failures.push(b.label.clone());
        }
    }

    // 确定性：同种子同策略两次批量结果逐局一致。
    let seeds = crn_seeds(4242, 50);
    let cfg = IslandConfig {
        seed: 4242,
        ..Default::default()
    };
    let a = scores(cfg, &ScorePolicy::default(), &seeds)?;
    let b = scores(cfg, &ScorePolicy::default(), &seeds)?;
    if a != b {
        failures.push("determinism".to_string());
        println!("FAIL determinism | 同种子两次结果不一致");
    } else {
        println!("PASS determinism | 同种子两次 50 局逐局一致");
    }

    // rollout 改进不变量：同种子下 1-ply rollout 不劣于其基策略。
    let seeds = crn_seeds(777, 20);
    let cfg = IslandConfig {
        seed: 777,
        ..Default::default()
    };
    let base = scores(cfg, &ScorePolicy::default(), &seeds)?;
    let roll = scores(cfg, &island_ai::rollout::RolloutPolicy::default(), &seeds)?;
    let worse: Vec<usize> = base
        .iter()
        .zip(roll.iter())
        .enumerate()
        .filter(|(_, (x, y))| y < x)
        .map(|(i, _)| i)
        .collect();
    if worse.is_empty() {
        println!("PASS rollout-improvement | 20 局全部不劣于 score 基线");
    } else {
        failures.push("rollout-improvement".to_string());
        println!(
            "FAIL rollout-improvement | {} 局低于基线（首局索引 {}）",
            worse.len(),
            worse[0]
        );
    }

    // 推荐权重仍需对默认权重有正向提升（硬门，避免调参成果失效）。
    let seeds = crn_seeds(42, 500);
    let cfg = IslandConfig {
        seed: 42,
        ..Default::default()
    };
    let base = scores(cfg, &ScorePolicy::default(), &seeds)?;
    let rec = scores(cfg, &ScorePolicy::new(ScoreWeights::RECOMMENDED), &seeds)?;
    let diff = mean(&rec) - mean(&base);
    if diff > 0.0 {
        println!(
            "PASS recommended-positive | 推荐权重相对默认 {:+.1} 分",
            diff
        );
    } else {
        failures.push("recommended-positive".to_string());
        println!(
            "FAIL recommended-positive | 推荐权重相对默认 {:+.1} 分",
            diff
        );
    }

    if failures.is_empty() {
        println!("=== 硬守门全部通过 ===");
        Ok(())
    } else {
        Err(format!("硬守门失败：{}", failures.join(", ")).into())
    }
}
