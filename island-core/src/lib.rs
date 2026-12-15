//! 无人岛剧本核心：机制数据表、局面状态机、决策接口与终局评分。
//!
//! 本 crate 是纯 `std` 实现，零外部依赖，所有机制以「数据表 + 纯函数」落地，
//! 供离线模拟与在线决策共用。数值口径以日服官方数据与实包核对为准，
//! 详见 `docs/mechanism.md`。

pub mod config;
pub mod data;
pub mod game;
pub mod rng;
pub mod search;
pub mod stats;
pub mod testing;
pub mod trace;
pub mod types;

/// 剧本总回合数（回合索引 `0..=77`）。
pub const TOTAL_TURNS: usize = 78;
/// 最后一个回合的索引。
pub const MAX_TURN: usize = TOTAL_TURNS - 1;
/// 常规养成期结束回合（第 72 回合，索引 71）。
pub const REGULAR_LAST_TURN: usize = 71;
/// 设施数量（速/耐/力/根/智 + 海之家）。
pub const NUM_FACILITIES: usize = 6;
/// 训练设施数量（不含海之家）。
pub const NUM_TRAIN_FACILITIES: usize = 5;
/// 建设计划期数。
pub const NUM_PLANS: usize = 5;
/// 编组支援卡张数。
pub const NUM_CARDS: usize = 6;
/// 剧本链接角色数量。
pub const NUM_LINKS: usize = 6;
/// 五维属性数量。
pub const NUM_STATS: usize = 5;

/// 核心错误类型。所有可能失败的路径以 `Result` 返回，禁止在非空代码里 `unwrap`/`panic`。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IslandError {
    /// 回合索引越界（大于 `MAX_TURN`）。
    TurnOutOfRange(usize),
    /// 给定回合不存在合法动作。
    NoLegalAction(usize),
    /// 岛训券不足。
    NoTicket,
    /// 设施等级越界（允许 `0..=5`）。
    InvalidFacilityLevel(u8),
    /// 建设计划条目数超过当期预算格数。
    PlanOverBudget {
        phase: usize,
        used: usize,
        budget: usize,
    },
    /// 海之家阈值解析失败。
    InvalidThreshold,
    /// 技能评分遇到未定义的适性值（合法范围 1..=8）。
    InvalidAptitude(u8),
    /// 配置的育成马 `card_id` 不在 CDN `card_data` 表中。
    InvalidTrainee(u32),
    /// 配置的支援卡 `card_id` 不在 CDN `support_card_data` 表中。
    InvalidSupportCard(u32),
    /// 数值溢出（配置或计算超出 `i32` 可表示范围）。
    Overflow,
}

impl core::fmt::Display for IslandError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::TurnOutOfRange(t) => write!(f, "回合 {t} 越界（上限 {MAX_TURN}）"),
            Self::NoLegalAction(t) => write!(f, "回合 {t} 无合法动作"),
            Self::NoTicket => write!(f, "岛训券不足"),
            Self::InvalidFacilityLevel(lv) => write!(f, "设施等级 {lv} 非法"),
            Self::PlanOverBudget {
                phase,
                used,
                budget,
            } => {
                write!(f, "第 {} 期计划超预算：{used}/{budget} 格", phase + 1)
            }
            Self::InvalidThreshold => write!(f, "阈值非法"),
            Self::InvalidAptitude(a) => write!(f, "适性值 {a} 非法（合法 1..=8）"),
            Self::InvalidTrainee(id) => write!(f, "育成马 ID {id} 不存在"),
            Self::InvalidSupportCard(id) => write!(f, "支援卡 ID {id} 不存在"),
            Self::Overflow => write!(f, "数值溢出"),
        }
    }
}

impl std::error::Error for IslandError {}

/// 本 crate 统一结果别名。
pub type IslandResult<T> = Result<T, IslandError>;
