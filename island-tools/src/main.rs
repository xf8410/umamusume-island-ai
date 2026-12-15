//! `island-tools` 外围工具入口。Phase 0 提供配对比较；Phase 3 接入 cardtest/sweep/review。

use island_ai::PolicyKind;
use island_core::config::IslandConfig;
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

    match cmd {
        "compare" => {
            // 同种子 CRN 配对比较 greedy vs random。
            let seeds = crn_seeds(seed, games);
            let cfg = IslandConfig::default();
            let a = run_many(cfg, PolicyKind::Greedy.build(), &seeds)?;
            let b = run_many(cfg, PolicyKind::Random.build(), &seeds)?;
            let mean = |v: &[island_core::types::RunResult]| -> f64 {
                v.iter().map(|r| i64::from(r.final_score)).sum::<i64>() as f64 / v.len() as f64
            };
            let wins = seeds
                .iter()
                .enumerate()
                .filter(|(i, _)| a[*i].final_score > b[*i].final_score)
                .count();
            println!("=== CRN 配对比较（{} 局）===", games);
            println!("greedy 均值: {:.1}", mean(&a));
            println!("random 均值: {:.1}", mean(&b));
            println!(
                "greedy 胜局: {}/{} ({:.1}%)",
                wins,
                games,
                100.0 * wins as f64 / games as f64
            );
        }
        "--help" | "help" => {
            println!("用法: island-tools [compare] [--games N] [--seed N]");
        }
        other => return Err(format!("未知命令: {other}").into()),
    }
    Ok(())
}
