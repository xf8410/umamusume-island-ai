//! 无人岛剧本的纯值类型：属性、设施、计划、动作、阶段与局面状态。
//!
//! 所有类型固定结构、栈上分配，不依赖堆（对齐「零堆分配」的性能红线）。

use crate::{IslandError, IslandResult, NUM_PLANS};

// ---- 属性索引 ----

/// 速度属性索引。
pub const SPEED: usize = 0;
/// 耐力属性索引。
pub const STAMINA: usize = 1;
/// 力量属性索引。
pub const POWER: usize = 2;
/// 根性属性索引。
pub const GUTS: usize = 3;
/// 智力属性索引。
pub const WISDOM: usize = 4;

/// 五维属性 + 技能点。数组下标用 `SPEED`/`STAMINA`/... 常量。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stats {
    /// 五维基础属性。
    pub values: [i32; 5],
    /// 技能点（PT）。
    pub skill_pt: i32,
}

impl Stats {
    /// 取某维属性。
    pub fn get(&self, idx: usize) -> IslandResult<i32> {
        self.values.get(idx).copied().ok_or(IslandError::Overflow)
    }

    /// 五维属性之和（不含技能点）。
    pub fn sum(&self) -> i32 {
        self.values.iter().copied().sum()
    }

    /// 对指定维加值（饱和加法，防溢出）。
    pub fn add(&mut self, idx: usize, delta: i32) -> IslandResult<()> {
        let v = self.values.get_mut(idx).ok_or(IslandError::Overflow)?;
        *v = v.saturating_add(delta);
        Ok(())
    }
}

impl core::ops::AddAssign<&Stats> for Stats {
    fn add_assign(&mut self, rhs: &Stats) {
        for (i, v) in rhs.values.iter().enumerate() {
            if let Some(s) = self.values.get_mut(i) {
                *s = s.saturating_add(*v);
            }
        }
        self.skill_pt = self.skill_pt.saturating_add(rhs.skill_pt);
    }
}

// ---- 设施与路线 ----

/// 设施种类：`0..=4` 为五项训练设施，`5` 为海之家。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FacilityKind {
    /// 速度训练设施。
    Speed,
    /// 耐力训练设施。
    Stamina,
    /// 力量训练设施。
    Power,
    /// 根性训练设施。
    Guts,
    /// 智力训练设施。
    Wisdom,
    /// 海之家。
    SeaHouse,
}

impl FacilityKind {
    /// 转为 `0..=5` 下标。
    pub fn index(self) -> usize {
        match self {
            Self::Speed => 0,
            Self::Stamina => 1,
            Self::Power => 2,
            Self::Guts => 3,
            Self::Wisdom => 4,
            Self::SeaHouse => 5,
        }
    }

    /// 由 `0..=5` 下标构造。
    pub fn from_index(idx: usize) -> IslandResult<Self> {
        match idx {
            0 => Ok(Self::Speed),
            1 => Ok(Self::Stamina),
            2 => Ok(Self::Power),
            3 => Ok(Self::Guts),
            4 => Ok(Self::Wisdom),
            5 => Ok(Self::SeaHouse),
            _ => Err(IslandError::Overflow),
        }
    }

    /// 是否为五项训练设施之一。
    pub fn is_training(self) -> bool {
        !matches!(self, Self::SeaHouse)
    }

    /// 对应的属性下标（海之家返回 `None`）。
    pub fn stat_index(self) -> Option<usize> {
        match self {
            Self::Speed => Some(SPEED),
            Self::Stamina => Some(STAMINA),
            Self::Power => Some(POWER),
            Self::Guts => Some(GUTS),
            Self::Wisdom => Some(WISDOM),
            Self::SeaHouse => None,
        }
    }

    /// 显示名。
    pub fn name(self) -> &'static str {
        match self {
            Self::Speed => "速度",
            Self::Stamina => "耐力",
            Self::Power => "力量",
            Self::Guts => "根性",
            Self::Wisdom => "智力",
            Self::SeaHouse => "海之家",
        }
    }
}

/// 训练设施 Lv3 起二选一的路线（选定后本局不可更改）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Route {
    /// 本能路线：偏属性与得意率，升级格数多。
    Instinct,
    /// 熟练路线：低成本、偏岛合宿 Hint。
    Proficiency,
}

/// 单个设施的运行期状态。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Facility {
    /// 当前等级 `0..=5`。
    pub level: u8,
    /// Lv3 选定路线（未达 Lv3 或海之家为 `None`）。
    pub route: Option<Route>,
}

impl Facility {
    /// 新建 Lv0 设施。
    pub fn new() -> Self {
        Self {
            level: 0,
            route: None,
        }
    }

    /// 设置等级并校验范围。
    pub fn set_level(&mut self, level: u8) -> IslandResult<()> {
        if level > 5 {
            return Err(IslandError::InvalidFacilityLevel(level));
        }
        self.level = level;
        Ok(())
    }
}

impl Default for Facility {
    fn default() -> Self {
        Self::new()
    }
}

// ---- 建设计划 ----

/// 单条计划条目：将某设施升 1 级。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlanEntry {
    /// 目标设施。
    pub kind: FacilityKind,
    /// 目标等级（当期 +1）。
    pub target_level: u8,
    /// 升到 Lv3 时选定的路线（选定后本局不可改；非 Lv3 条目为 `None`）。
    pub route: Option<Route>,
}

impl PlanEntry {
    /// 构造一个不指定路线的升级条目。
    pub fn new(kind: FacilityKind, target_level: u8) -> Self {
        Self {
            kind,
            target_level,
            route: None,
        }
    }
}

/// 单期计划的最大条目数（第 5 期最高 8 格，留余量）。
pub const MAX_PLAN_ENTRIES: usize = 12;

/// 一个规划期的建设清单（有序、带先后顺序）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    /// 条目数组。
    pub entries: [Option<PlanEntry>; MAX_PLAN_ENTRIES],
    /// 已排入条目数。
    pub used: usize,
}

impl Plan {
    /// 新建空计划。
    pub fn new() -> Self {
        Self {
            entries: [None; MAX_PLAN_ENTRIES],
            used: 0,
        }
    }

    /// 追加一条升级条目。超容量返回错误。
    pub fn push(&mut self, entry: PlanEntry) -> IslandResult<()> {
        let slot = self
            .entries
            .get_mut(self.used)
            .ok_or(IslandError::Overflow)?;
        *slot = Some(entry);
        self.used += 1;
        Ok(())
    }

    /// 迭代已排入条目。
    pub fn iter(&self) -> impl Iterator<Item = PlanEntry> + '_ {
        self.entries[..self.used].iter().filter_map(|entry| *entry)
    }
}

impl Default for Plan {
    fn default() -> Self {
        Self::new()
    }
}

// ---- 阶段机 ----

/// 每回合五阶段状态机（与骏大祭同构，便于AI侧统一）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// 回合开始：结算持续状态、判定强制事件。
    Begin,
    /// 人头分配：普通训练面板落位。
    Distribute,
    /// 决策与训练执行。
    Train,
    /// 训练后：追加稽古、Hint、事件。
    AfterTrain,
    /// 回合末：发展 Pt 结算、阈值发券、评价会、回合推进。
    End,
}

/// 剧本大阶段（决定训练形态）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GamePhase {
    /// 常规养成期。
    Regular,
    /// 经典年夏合宿（第 37–40 回合）。
    ClassicCamp,
    /// 资深年夏合宿（第 61–64 回合）。
    SeniorCamp,
    /// URA 决赛期（第 73–78 回合）。
    Ura,
}

impl GamePhase {
    /// 是否为岛合宿期间（训练全替换为岛合宿训练、岛训关闭）。
    pub fn is_camp(self) -> bool {
        matches!(self, Self::ClassicCamp | Self::SeniorCamp | Self::Ura)
    }

    /// 显示名。
    pub fn name(self) -> &'static str {
        match self {
            Self::Regular => "常规",
            Self::ClassicCamp => "经典年夏合宿",
            Self::SeniorCamp => "资深年夏合宿",
            Self::Ura => "URA决赛期",
        }
    }
}

// ---- 评价会 ----

/// 评价会档位。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EvaluationGrade {
    /// 大好评（达本期预算目标）。
    Great,
    /// 好评（未达目标）。
    #[default]
    Good,
}

impl EvaluationGrade {
    /// 是否为大好评。
    pub fn is_great(self) -> bool {
        matches!(self, Self::Great)
    }
}

/// 评价会后的持续增益（刷新至下次评价会）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PhaseBuff {
    /// 普通训练上层加成（万分比，如 1000 = +10%）。
    pub train_upper_bps: u32,
    /// Hint 发生率加成（万分比）。
    pub hint_rate_bps: u32,
    /// 下期发展 Pt 加成（万分比）。
    pub devpt_bps: u32,
}

// ---- 支援卡与角色 ----

/// 支援卡种类。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardKind {
    /// 速度卡。
    Speed,
    /// 耐力卡。
    Stamina,
    /// 力量卡。
    Power,
    /// 根性卡。
    Guts,
    /// 智力卡。
    Wisdom,
    /// 友人卡「塔克·布莱恩」。
    Tucker,
}

/// 塔克·布莱恩支援卡编号（CDN `support_card_data.id`）。
pub const TUCKER_CARD_ID: u32 = 30257;

/// 支援卡运行期状态。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SupportCard {
    /// 种类（当 `card_id == 0` 时作为默认代表卡的兼容标识）。
    pub kind: CardKind,
    /// CDN 支援卡编号；`0` 表示回退到 `kind` 对应的默认代表卡（测试兼容）。
    pub card_id: u32,
    /// 羁绊 `0..=100` 以上。
    pub friendship: i32,
    /// 是否拥有「爱娇○」（羁绊获取 +2）。
    pub aikyo: bool,
}

impl SupportCard {
    /// 是否为塔克。
    ///
    /// 指定了 `card_id` 时按卡编号判定（仅 `30257` 为塔克），否则按
    /// `kind == CardKind::Tucker` 的旧口径判定。
    pub fn is_tucker(&self) -> bool {
        if self.card_id != 0 {
            self.card_id == TUCKER_CARD_ID
        } else {
            matches!(self.kind, CardKind::Tucker)
        }
    }
}

/// 剧本链接角色（6 名）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkCharacter {
    /// 玉藻十字。
    TamamoCross,
    /// 目白莱恩。
    MejiroRyan,
    /// 艾尼斯风神。
    AgnesTachyon,
    /// 黄金城市。
    GoldCity,
    /// 樱花千代王。
    SakuraChiyonoO,
    /// 塔克·布莱恩（同时是友人卡）。
    Tucker,
}

// ---- 塔克临时得意率 ----

/// 塔克临时得意率增益的来源（多条逐项连乘，仅次一回合生效）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TuckerAffinitySource {
    /// 普通训练/岛合宿同槽（+60）。
    SameSlot,
    /// 岛训练在场（+60）。
    IslandTrainPresent,
    /// 训练后重复事件（+20）。
    RepeatEvent,
    /// 第 N 段外出（+20/+20/+30/+20/+120）。
    Outing(u8),
}

// ---- 动作 ----

/// 玩家可执行的动作。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// 普通训练（五选一），参数为属性下标。
    Train(usize),
    /// 岛训练（SS，消耗 1 张券）。
    IslandTrain,
    /// 岛合宿训练（合宿期五选一），参数为属性下标。
    CampTrain(usize),
    /// 休息（常规期回体 +?；合宿期固定 +40、干劲 +1）。
    Rest,
    /// 目标赛。
    TargetRace,
    /// 非目标赛。
    OptionalRace,
    /// 塔克第 N 段外出（1..=5）。
    TuckerOuting(u8),
    /// 事件二选一（取上项）。
    EventUp,
    /// 事件二选一（取下项）。
    EventDown,
}

impl Action {
    /// 显示标签。
    pub fn label(self) -> String {
        match self {
            Self::Train(i) => format!("普通训练·{}", ["速", "耐", "力", "根", "智"][i]),
            Self::IslandTrain => "岛训练(SS)".to_string(),
            Self::CampTrain(i) => format!("岛合宿训练·{}", ["速", "耐", "力", "根", "智"][i]),
            Self::Rest => "休息".to_string(),
            Self::TargetRace => "目标赛".to_string(),
            Self::OptionalRace => "非目标赛".to_string(),
            Self::TuckerOuting(n) => format!("塔克外出·第{n}段"),
            Self::EventUp => "事件·上项".to_string(),
            Self::EventDown => "事件·下项".to_string(),
        }
    }
}

// ---- 搜索摘要 ----

/// 一次跑局的终局结果。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RunResult {
    /// 使用的主种子。
    pub seed: u64,
    /// 终局评价点（未含结局加成）。
    pub raw_score: i32,
    /// 终局评价点（含结局加成；属性分 + PT 折算分 + 技能分）。
    pub final_score: i32,
    /// 终局属性分（含结局加成，来自 `StatusToPoint` 对五维求和）。
    pub attribute_score: i32,
    /// 终局技能分（结局技能 + 用 skill_pt 习得的技能）。
    pub skill_score: i32,
    /// PT 折算分：`floor(skill_pt + 6.5 × total_hints) × 1.88`（截断）。
    pub pt_score: i32,
    /// 折算用总 PT（剩余技能点 + Hint 等级 × 6.5，向下取整）。
    pub total_pt: i32,
    /// 五维终值。
    pub stats: Stats,
    /// 5 次评价会档位。
    pub grades: [EvaluationGrade; NUM_PLANS],
    /// 累计执行岛训次数。
    pub island_trains: u32,
}
