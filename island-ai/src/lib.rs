//! 在线/基线决策装配层。Phase 0 提供策略工厂；Phase 2+ 在此接入 Race/CRN/D-ARC。

use island_core::search::{DecisionPolicy, GreedyPolicy, RandomPolicy};
use island_core::IslandResult;

/// 策略选择。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PolicyKind {
    /// 随机。
    Random,
    /// 贪心。
    Greedy,
}

impl PolicyKind {
    /// 由字符串解析策略名。
    pub fn parse(s: &str) -> IslandResult<Self> {
        match s {
            "random" => Ok(Self::Random),
            "greedy" | "" => Ok(Self::Greedy),
            _ => Err(island_core::IslandError::NoLegalAction(0)),
        }
    }

    /// 构造策略实例（通过 trait object 返回）。
    pub fn build(self) -> &'static dyn DecisionPolicy {
        match self {
            Self::Random => &RandomPolicy,
            Self::Greedy => &GreedyPolicy,
        }
    }

    /// 策略名。
    pub fn name(self) -> &'static str {
        match self {
            Self::Random => "random",
            Self::Greedy => "greedy",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_and_build() {
        assert_eq!(PolicyKind::parse("random").unwrap(), PolicyKind::Random);
        assert_eq!(PolicyKind::parse("greedy").unwrap(), PolicyKind::Greedy);
        assert_eq!(
            PolicyKind::parse("greedy").unwrap().build().name(),
            "greedy"
        );
    }
}
