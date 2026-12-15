//! 半年评价会：大好评/好评判定、即时奖励、溢出回体、持续增益刷新与结局加成。

use crate::data::{self, EvaluationReward};
use crate::game::IslandGame;
use crate::types::{EvaluationGrade, PhaseBuff};
use crate::{IslandResult, NUM_PLANS};

/// 依据本期累计发展 Pt 判定评价会档位。
pub fn judge_grade(dev_pt: i32, great_target: u32) -> EvaluationGrade {
    if dev_pt >= i64::from(great_target) as i32 {
        EvaluationGrade::Great
    } else {
        EvaluationGrade::Good
    }
}

/// 执行第 `phase` 次评价会结算（会修改局面）。
///
/// 步骤：判定档位 → 发放即时奖励（全属性/技能Pt/羁绊/训练等级/PJ）→ 溢出回体
/// → 刷新持续增益 → 清零本期发展 Pt → 记录档位。
pub fn settle_evaluation(game: &mut IslandGame, phase: usize) -> IslandResult<EvaluationGrade> {
    if phase >= NUM_PLANS {
        return Err(crate::IslandError::Overflow);
    }
    let tier = game.tucker_tier();
    let great_target = data::great_threshold(phase, tier)?;
    let dev = game.dev_pt[phase];
    let grade = judge_grade(dev, great_target);
    let reward: EvaluationReward = data::evaluation_reward(phase, grade)?;

    // 即时奖励：全属性 + 技能 Pt（属性奖励同样走 1200 分段换算与上限截断）。
    for (i, v) in game.stats.values.iter_mut().enumerate() {
        let cur = *v;
        *v = cur + data::apply_stat_gain(cur, reward.all_stats, game.stat_limits[i]);
    }
    game.stats.skill_pt = game.stats.skill_pt.saturating_add(reward.skill_pt);
    game.chairman_bond += reward.chairman_bond;
    game.pj_members += reward.pj_add as usize;

    // 全普通训练等级 +1（第 2/4 期大好评）。
    if reward.train_level_up > 0 {
        for lv in game.train_levels.iter_mut() {
            *lv = (*lv + reward.train_level_up as u8).min(5);
        }
    }

    // 溢出回体（仅大好评）。
    if grade.is_great() {
        let excess = dev.saturating_sub(i64::from(great_target) as i32);
        let (_, _, regain) = data::overflow_recovery(phase, excess);
        game.vital = (game.vital + regain).min(game.max_vital);
    }

    // 刷新持续增益。
    let buff: PhaseBuff = data::phase_buff(phase, grade)?;
    game.buff = buff;

    // 清零本期发展 Pt 与阈值状态，切换到下一期。
    game.dev_pt[phase] = 0;
    game.threshold_crossed = 0;
    game.grades[phase] = grade;
    if phase + 1 < NUM_PLANS {
        game.current_plan = phase + 1;
    }

    Ok(grade)
}

/// 5 次评价会是否全部大好评。
pub fn all_great(grades: &[EvaluationGrade; NUM_PLANS]) -> bool {
    grades.iter().all(|g| g.is_great())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn judge_grade_boundary() {
        assert_eq!(judge_grade(300, 300), EvaluationGrade::Great);
        assert_eq!(judge_grade(299, 300), EvaluationGrade::Good);
    }

    #[test]
    fn settle_first_evaluation_great() {
        // 默认塔克 Lv50 → 档位 2 → 第 1 期大好评目标 400。
        let mut g = IslandGame::new(crate::config::IslandConfig::default()).unwrap();
        g.dev_pt[0] = 500; // 超过 400，溢出 100 → 第 1 期每 10Pt 回 1（上限 20）→ +10
        g.vital = 50;
        let speed_before = g.stats.values[0];
        let sp_before = g.stats.skill_pt;
        let grade = settle_evaluation(&mut g, 0).unwrap();
        assert_eq!(grade, EvaluationGrade::Great);
        assert_eq!(g.stats.values[0], speed_before + 10);
        assert_eq!(g.stats.skill_pt, sp_before + 60);
        assert_eq!(g.vital, 60);
        assert_eq!(g.current_plan, 1);
        assert_eq!(g.buff.train_upper_bps, 1000);
        assert_eq!(g.dev_pt[0], 0);
    }

    #[test]
    fn all_great_detection() {
        let grades = [EvaluationGrade::Great; NUM_PLANS];
        assert!(all_great(&grades));
        let mut grades2 = grades;
        grades2[2] = EvaluationGrade::Good;
        assert!(!all_great(&grades2));
    }
}
