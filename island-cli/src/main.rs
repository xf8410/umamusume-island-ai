//! `island` 命令行入口：跑局、批量统计、动作面板。

use island_ai::PolicyKind;
use island_core::config::IslandConfig;
use island_sim::{crn_seeds, run_game, run_game_with_trace, run_many};

fn main() {
    if let Err(e) = real_main() {
        eprintln!("错误: {e}");
        std::process::exit(1);
    }
}

fn real_main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(String::as_str).unwrap_or("run");
    let policy_name = args
        .iter()
        .position(|a| a == "--policy")
        .and_then(|i| args.get(i + 1))
        .map(String::as_str)
        .unwrap_or("greedy");
    let seed = args
        .iter()
        .position(|a| a == "--seed")
        .and_then(|i| args.get(i + 1))
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(20_260_000);
    let games = args
        .iter()
        .position(|a| a == "--games")
        .and_then(|i| args.get(i + 1))
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(1);
    let trace_file = args
        .iter()
        .position(|a| a == "--trace-file")
        .and_then(|i| args.get(i + 1))
        .map(String::as_str);

    let policy = PolicyKind::parse(policy_name)?;
    let cfg = IslandConfig {
        seed,
        ..Default::default()
    };

    match cmd {
        "run" => {
            let (result, stats) = run_game(cfg, policy.build())?;
            println!("=== 单局结果 ===");
            println!("策略: {} | 种子: {}", policy.name(), seed);
            println!("终局官方分: {}", result.final_score);
            println!(
                "原始分: {} | 结局: {} 大好评",
                result.raw_score,
                result.grades.iter().filter(|g| g.is_great()).count()
            );
            println!(
                "五维: 速{} 耐{} 力{} 根{} 智{} | 技能Pt {}",
                result.stats.values[0],
                result.stats.values[1],
                result.stats.values[2],
                result.stats.values[3],
                result.stats.values[4],
                result.stats.skill_pt
            );
            println!(
                "评价会: {}",
                result
                    .grades
                    .iter()
                    .map(|g| if g.is_great() { "大好评" } else { "好评" })
                    .collect::<Vec<_>>()
                    .join(" / ")
            );
            println!(
                "动作数: {} | 普通训练 {} | 岛训 {} | 合宿训练 {}",
                stats.actions, stats.trains, stats.island_trains, stats.camp_trains
            );
        }
        "batch" => {
            let seeds = crn_seeds(seed, games.max(1));
            let results = run_many(cfg, policy.build(), &seeds)?;
            let mut scores: Vec<i32> = results.iter().map(|r| r.final_score).collect();
            scores.sort_unstable();
            let n = scores.len();
            let pct = |p: usize| -> i32 { scores[p.min(n - 1)] };
            let sum: i64 = scores.iter().map(|&x| i64::from(x)).sum();
            println!("=== 批量统计（{} 局，策略 {}）===", n, policy.name());
            println!("均值: {:.1}", sum as f64 / n as f64);
            println!(
                "P50: {} | P90: {} | P95: {} | P99: {} | MIN: {} | MAX: {}",
                pct(n / 2),
                pct(n * 9 / 10),
                pct(n * 95 / 100),
                pct(n * 99 / 100),
                scores[0],
                scores[n - 1]
            );
        }
        "trace" => {
            let (result, _, trace) = run_game_with_trace(cfg, policy.build())?;
            eprintln!(
                "轨迹: {} 条决策，终局分 {}",
                trace.entries.len(),
                result.final_score
            );
            let jsonl = trace.to_jsonl();
            match trace_file {
                Some(path) => {
                    std::fs::write(path, &jsonl)?;
                    eprintln!("已写入 {path}");
                }
                None => print!("{jsonl}"),
            }
        }
        "--help" | "help" => {
            println!(
                "用法: island [run|batch|trace] [--policy random|greedy|refined|race] [--seed N] [--games N] [--trace-file PATH]"
            );
        }
        other => {
            return Err(format!("未知命令: {other}").into());
        }
    }
    Ok(())
}
