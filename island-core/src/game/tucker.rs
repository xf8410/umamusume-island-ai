//! 塔克重复事件「本能的トレーニング」（故事 809049032）。
//!
//! 结构来源：UmaAiSharp `PioneerScenario.HomeActions.cs::ApplyTuckerRepeat`
//! （成功训练且塔克参与、非首遇时抽取；耐力奖励 + 全卡组 5 张普通卡 +20 得意率）。
//! 事件效果来源：bilibili 无人岛 WIKI「本能的トレーニング」——
//! 成功：耐力 +5~6、编成支援卡得意率 +20、塔克羁绊 +5；
//! 大成功追加干劲 +1。
//! 触发概率与「大成功」概率在公开素材中不可得，走 `IslandConfig` 可配置参数。

use crate::data;
use crate::game::train::combine_tucker_affinity;
use crate::game::IslandGame;
use crate::rng::Rng;
use crate::types::{TuckerAffinitySource, STAMINA};

/// 重复事件故事编号。
pub const TUCKER_REPEAT_STORY_ID: u32 = 809049032;
/// 耐力奖励下限（WIKI：5~6）。
pub const TUCKER_REPEAT_STAMINA_MIN: i32 = 5;
/// 耐力奖励区间宽度（5..=6）。
pub const TUCKER_REPEAT_STAMINA_SPAN: u64 = 2;
/// 全普通支援卡临时得意率增益（+20）。
pub const TUCKER_REPEAT_AFFINITY: i32 = 20;

/// 独立派生流，避免污染训练失败与主随机流。
fn repeat_rng(game: &IslandGame) -> Rng {
    Rng::new(game.config.seed).derive(0x5455_434B_5245_5045 ^ ((game.turn as u64) << 8))
}

/// 结算一次塔克重复事件；触发并结算返回 `true`。
pub fn apply_tucker_repeat(game: &mut IslandGame) -> bool {
    if !game.config.has_tucker() || !game.tucker_met {
        return false;
    }
    let mut rng = repeat_rng(game);
    if !rng.chance_bps(game.config.tucker_repeat_rate_bps) {
        return false;
    }
    let stamina = TUCKER_REPEAT_STAMINA_MIN + rng.below(TUCKER_REPEAT_STAMINA_SPAN) as i32;
    let cur = game.stats.values[STAMINA];
    let gained = data::apply_stat_gain(cur, stamina, game.stat_limits[STAMINA]);
    game.stats.values[STAMINA] = cur + gained;
    if rng.chance_bps(game.config.tucker_repeat_great_rate_bps) {
        game.motivation = (game.motivation + 1).min(5);
    }
    if let Some(card) = game.cards.get_mut(5) {
        card.friendship = (card.friendship + 5).min(100);
    }
    game.tucker_affinity_bps =
        combine_tucker_affinity(game.tucker_affinity_bps, TuckerAffinitySource::RepeatEvent);
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::IslandConfig;

    fn game_with(rate: u32, great: u32) -> IslandGame {
        IslandGame::new(IslandConfig {
            tucker_repeat_rate_bps: rate,
            tucker_repeat_great_rate_bps: great,
            ..Default::default()
        })
        .unwrap()
    }

    #[test]
    fn tucker_repeat_applies_wiki_rewards() {
        let mut g = game_with(10_000, 10_000);
        g.tucker_met = true;
        let bond = g.cards[5].friendship;
        let mot = g.motivation;
        let before = g.stats.values[STAMINA];
        assert!(apply_tucker_repeat(&mut g));
        let gained = g.stats.values[STAMINA] - before;
        assert!((5..=6).contains(&gained));
        assert_eq!(g.cards[5].friendship, (bond + 5).min(100));
        assert_eq!(g.motivation, (mot + 1).min(5));
        assert_eq!(g.tucker_affinity_bps, 12_000); // +20%
    }

    #[test]
    fn tucker_repeat_requires_met_and_tucker() {
        let mut g = game_with(10_000, 10_000);
        g.tucker_met = false;
        assert!(!apply_tucker_repeat(&mut g));
        let mut none = IslandGame::new(IslandConfig {
            tucker_level: 0,
            tucker_repeat_rate_bps: 10_000,
            ..Default::default()
        })
        .unwrap();
        none.tucker_met = true;
        assert!(!apply_tucker_repeat(&mut none));
    }

    #[test]
    fn tucker_repeat_respects_zero_rate() {
        let mut g = game_with(0, 10_000);
        g.tucker_met = true;
        assert!(!apply_tucker_repeat(&mut g));
    }
}
