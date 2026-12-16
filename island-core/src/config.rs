//! 剧本配置：塔克等级、初始资源、搜索预算等可调参数。

use crate::data::{card, TuckerTier};
use crate::types::Route;
use crate::IslandResult;

/// 开局继承的蓝因子（一个谱系来源一项；`stars = 0` 表示未编入）。
///
/// 来源：master `succession_initial_factor`（factor_type=1）：
/// 1★ 初始五维 +5 / 上限 +4，2★ +12 / +9，3★ +21 / +16。
/// 6 个来源 = 父1/父2 及各自两个祖辈（UmaAiSharp `InitialInheritanceRules`）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BlueFactor {
    /// 属性下标（0 速 / 1 耐 / 2 力 / 3 根 / 4 智）。
    pub stat: u8,
    /// 星级（0..=3；0 视为空位）。
    pub stars: u8,
}

/// 默认满破蓝因子谱系：3★ × 6，集中投入速度/耐力/力量（各 2 项）。
pub const DEFAULT_BLUE_FACTORS: [BlueFactor; 6] = [
    BlueFactor { stat: 0, stars: 3 },
    BlueFactor { stat: 0, stars: 3 },
    BlueFactor { stat: 1, stars: 3 },
    BlueFactor { stat: 1, stars: 3 },
    BlueFactor { stat: 2, stars: 3 },
    BlueFactor { stat: 2, stars: 3 },
];

/// 演算配置。所有字段为值类型，`Default` 给出满破塔克的标准档。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IslandConfig {
    /// 塔克支援卡等级（0 表示未编入；否则 `1..=50`）。
    pub tucker_level: u8,
    /// 初始体力。
    pub initial_vital: i32,
    /// 体力上限。
    pub max_vital: i32,
    /// 初始干劲 `1..=5`。
    pub initial_motivation: i32,
    /// 初始技能 Pt。
    pub initial_skill_pt: i32,
    /// 主随机种子。
    pub seed: u64,
    /// 每回合搜索预算（Phase 2 起生效，Phase 0 忽略）。
    pub search_n: u32,
    /// 塔克重复事件触发概率（万分比）。
    ///
    /// 实包校准频数未随公开仓库发布；默认值 2000（20%）为待校准占位，
    /// 事件效果取 bilibili 无人岛 WIKI「本能的トレーニング」。
    pub tucker_repeat_rate_bps: u32,
    /// 塔克重复事件「大成功」概率（万分比，占位默认 2500）。
    pub tucker_repeat_great_rate_bps: u32,
    /// 育成马（驾驶员）`card_data.id`；默认 100101 特别周。
    pub trainee_card_id: u32,
    /// 育成马稀有度 `3..=5`（决定初始五维档位）。
    pub trainee_rarity: u8,
    /// 编成 6 张支援卡编号（CDN `support_card_data.id`），顺序即卡位 0..5。
    ///
    /// 默认 `[30326, 30300, 30301, 30325, 30320, 30257]`（速/耐/力/根/智 + 塔克）。
    /// 当 `tucker_level == 0` 时，编成中的塔克卡（30257）会被替换为智力卡 30320。
    pub deck_ids: [u32; crate::NUM_CARDS],
    /// 开局继承蓝因子（6 个谱系来源）。默认满破 3★ 谱系。
    pub blue_factors: [BlueFactor; 6],
    /// 建设计划设施优先级（数值越大越优先；下标为设施索引）。
    ///
    /// 默认 `[4, 3, 0, 5, 1, 2]`（根性 > 速度 > 耐力 > 海之家 > 智力 > 力量），
    /// 可由策略/参数搜索覆盖以评估建设路线与排序收益。
    pub plan_priority: [u8; crate::NUM_FACILITIES],
    /// 训练设施 Lv3 锁定的建设路线（默认熟练路线）。
    pub plan_route: Route,
    /// 海之家最高建设等级（默认 2；凹分不点 Lv3，避免占用训练设施预算）。
    pub sea_house_max_level: u8,
}

impl Default for IslandConfig {
    fn default() -> Self {
        Self {
            tucker_level: 50,
            initial_vital: 100,
            max_vital: 100,
            initial_motivation: 4,
            initial_skill_pt: 0,
            seed: 20_260_000,
            search_n: 512,
            tucker_repeat_rate_bps: 2_000,
            tucker_repeat_great_rate_bps: 2_500,
            trainee_card_id: 100_101,
            trainee_rarity: 5,
            deck_ids: card::DEFAULT_DECK_IDS,
            blue_factors: DEFAULT_BLUE_FACTORS,
            plan_priority: crate::game::plan::DEFAULT_PLAN_PRIORITY,
            plan_route: crate::game::plan::DEFAULT_PLAN_ROUTE,
            sea_house_max_level: 2,
        }
    }
}

impl IslandConfig {
    /// 由塔克等级推导档位（`0`→无，≤40→档1，≥41→档2）。
    pub fn tucker_tier(&self) -> TuckerTier {
        match self.tucker_level {
            0 => 0,
            1..=40 => 1,
            _ => 2,
        }
    }

    /// 是否编入塔克。
    pub fn has_tucker(&self) -> bool {
        self.tucker_level > 0
    }

    /// 校验配置合法性。
    pub fn validate(&self) -> IslandResult<()> {
        // 当前字段均在合法域内；保留入口便于后续扩展校验。
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tucker_tiers() {
        assert_eq!(
            IslandConfig {
                tucker_level: 0,
                ..Default::default()
            }
            .tucker_tier(),
            0
        );
        assert_eq!(
            IslandConfig {
                tucker_level: 40,
                ..Default::default()
            }
            .tucker_tier(),
            1
        );
        assert_eq!(
            IslandConfig {
                tucker_level: 41,
                ..Default::default()
            }
            .tucker_tier(),
            2
        );
        assert_eq!(
            IslandConfig {
                tucker_level: 50,
                ..Default::default()
            }
            .tucker_tier(),
            2
        );
    }

    #[test]
    fn has_tucker_flag() {
        assert!(!IslandConfig {
            tucker_level: 0,
            ..Default::default()
        }
        .has_tucker());
        assert!(IslandConfig::default().has_tucker());
    }
}
