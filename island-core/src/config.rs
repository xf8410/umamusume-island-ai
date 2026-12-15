//! 剧本配置：塔克等级、初始资源、搜索预算等可调参数。

use crate::data::TuckerTier;
use crate::IslandResult;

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
