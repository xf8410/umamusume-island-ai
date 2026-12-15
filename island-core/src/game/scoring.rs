//! 终局评分：官方分映射 + 剧本结局加成 + 跑局结果汇总。
//!
//! 参考 umaai-matsuri 的 `status_point` 凸评分思想：五维按分段递增斜率映射，
//! 高属性区间边际评分更高（冲顶研究关注右尾）。数值为研究占位口径，可配置替换。

use crate::data;
use crate::game::evaluation::all_great;
use crate::game::IslandGame;
use crate::types::{RunResult, Stats};
use crate::{IslandError, IslandResult};

/// 单维属性 → 评分。采用分段递增斜率（凸）：
/// - `0..=1200`：每 2 属性 1 分；
/// - `1201..=2000`：每 1.5 属性 1 分；
/// - `2001..=2800`：每 1 属性 1 分；
/// - `>2800`：每 0.8 属性 1 分。
pub fn status_point(value: i32) -> i32 {
    let v = value.max(0);
    let mut pt = 0i32;
    let mut cur = 0i32;
    let segments: [(i32, i32, i32); 4] =
        [(1200, 2, 1), (2000, 3, 2), (2800, 1, 1), (i32::MAX, 4, 5)];
    for (upper, num, den) in segments {
        if cur >= v {
            break;
        }
        let end = upper.min(v);
        let span = end - cur;
        pt += span * den / num;
        cur = end;
    }
    pt
}

/// 五维 + 技能点 → 官方原始分。
pub fn raw_score(stats: &Stats) -> i32 {
    let stat_sum: i32 = stats.values.iter().copied().map(status_point).sum();
    stat_sum + stats.skill_pt
}

/// 计算含剧本结局加成的最终分。
pub fn final_score(game: &IslandGame) -> IslandResult<(i32, i32)> {
    let raw = raw_score(&game.stats);
    let (all_stat, skill_pt, _) = data::ending_bonus(all_great(&game.grades));
    let mut boosted = game.stats;
    for (i, v) in boosted.values.iter_mut().enumerate() {
        let cur = *v;
        *v = cur + data::apply_stat_gain(cur, all_stat, data::STAT_CAPS[i]);
    }
    boosted.skill_pt = boosted.skill_pt.saturating_add(skill_pt);
    let final_s = raw_score(&boosted);
    Ok((raw, final_s))
}

/// 由局面汇总跑局结果。
pub fn summarize(game: &IslandGame) -> IslandResult<RunResult> {
    if !game.is_finished() {
        return Err(IslandError::Overflow);
    }
    let (raw, final_s) = final_score(game)?;
    Ok(RunResult {
        seed: game.config.seed,
        raw_score: raw,
        final_score: final_s,
        stats: game.stats,
        grades: game.grades,
        island_trains: game.island_train_count,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_point_is_convex() {
        // 1200 以下：每 2 属性 1 分。
        assert_eq!(status_point(1200), 600);
        // 边际：1200→1300 得 66，1300→1400 得 66（3/2），比前段 50 高。
        let m1 = status_point(1300) - status_point(1200);
        let m0 = status_point(1100) - status_point(1000);
        assert!(m1 > m0, "凸评分：高段边际应更高");
    }

    #[test]
    fn raw_score_includes_skill_pt() {
        let s = Stats {
            values: [1000, 1000, 1000, 1000, 1000],
            skill_pt: 100,
        };
        assert_eq!(raw_score(&s), 5 * 500 + 100);
    }

    #[test]
    fn final_score_with_ending() {
        let mut g = IslandGame::new(crate::config::IslandConfig::default()).unwrap();
        g.stats = Stats {
            values: [1200; 5],
            skill_pt: 200,
        };
        g.grades = [crate::types::EvaluationGrade::Great; crate::NUM_PLANS];
        let (raw, final_s) = final_score(&g).unwrap();
        assert_eq!(raw, 5 * 600 + 200);
        assert!(final_s > raw);
    }

    #[test]
    fn summarize_requires_finished() {
        let g = IslandGame::new(crate::config::IslandConfig::default()).unwrap();
        assert!(summarize(&g).is_err());
    }
}
