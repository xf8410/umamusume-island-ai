//! 局面状态机：78 回合推进、阶段流转、动作合法性与结算装配。

pub mod action;
pub mod camp;
pub mod evaluation;
pub mod plan;
pub mod scoring;
pub mod stationing;
pub mod ticket;
pub mod train;

use crate::config::IslandConfig;
use crate::data::{TuckerTier, BPS_ONE};
use crate::rng::Rng;
use crate::types::*;
use crate::{IslandResult, NUM_CARDS, NUM_FACILITIES, NUM_PLANS, REGULAR_LAST_TURN};

/// 一局无人岛养成局面。
#[derive(Clone, Debug)]
pub struct IslandGame {
    // ---- 时间轴 ----
    /// 当前回合索引 `0..=77`。
    pub turn: usize,
    /// 当前阶段。
    pub stage: Stage,
    /// 当前大阶段。
    pub phase: GamePhase,

    // ---- 物理状态 ----
    /// 五维属性与技能 Pt。
    pub stats: Stats,
    /// 当前体力。
    pub vital: i32,
    /// 体力上限（塔克外出可提升）。
    pub max_vital: i32,
    /// 干劲 `1..=5`。
    pub motivation: i32,

    // ---- 设施与计划 ----
    /// 6 个设施运行期状态。
    pub facilities: [Facility; NUM_FACILITIES],
    /// 5 期建设计划。
    pub plans: [Plan; NUM_PLANS],
    /// 当前所处规划期 `0..4`（超过第 4 期后保持 4）。
    pub current_plan: usize,
    /// 各期已建成（生效）的计划条目数，防止跨阈值重复建设。
    pub plan_progress: [usize; NUM_PLANS],
    /// 各期已累计发展 Pt（评价会后清零）。
    pub dev_pt: [i32; NUM_PLANS],
    /// 当前期已跨越的阈值档位（0=未跨, 1=前半, 2=满额）。
    pub threshold_crossed: u8,

    // ---- 券与角色 ----
    /// 持有的岛训券（常规上限 1，资深后半起 3）。
    pub tickets: u32,
    /// 5 次评价会档位。
    pub grades: [EvaluationGrade; NUM_PLANS],
    /// 当前持续增益。
    pub buff: PhaseBuff,
    /// 编成支援卡。
    pub cards: [SupportCard; NUM_CARDS],
    /// PJ 成员数（含 NPC）。
    pub pj_members: usize,
    /// 塔克临时得意率增益来源（次一回合生效，按万分比系数连乘）。
    pub tucker_affinity_bps: u32,
    /// 已完成的塔克外出段数 `0..=5`。
    pub tucker_outings: u8,
    /// 理事长羁绊。
    pub chairman_bond: i32,
    /// 训练等级（5 项，普通训练成功 4 次升 1 级）。
    pub train_levels: [u8; 5],
    /// 各训练成功次数（用于升级）。
    pub train_successes: [u8; 5],

    // ---- 运行期 ----
    /// 随机源。
    pub rng: Rng,
    /// 配置快照。
    pub config: IslandConfig,
    /// 累计岛训次数。
    pub island_train_count: u32,
}

impl IslandGame {
    /// 由配置构造一局新游戏（尚未制定第 1 期计划）。
    pub fn new(config: IslandConfig) -> IslandResult<Self> {
        config.validate()?;
        let tier = config.tucker_tier();
        let mut cards = [SupportCard {
            kind: CardKind::Speed,
            friendship: 0,
            aikyo: false,
        }; NUM_CARDS];
        // 默认卡组：速/耐/力/根/智 各一张 + 塔克（若编入）。
        let kinds = [
            CardKind::Speed,
            CardKind::Stamina,
            CardKind::Power,
            CardKind::Guts,
            CardKind::Wisdom,
        ];
        for (slot, card) in cards.iter_mut().enumerate() {
            if slot < 5 {
                card.kind = kinds[slot];
            } else if config.has_tucker() {
                card.kind = CardKind::Tucker;
            } else {
                card.kind = CardKind::Wisdom;
            }
            // 初始羁绊取卡模板的 type14（master Lv50 值）。
            card.friendship = crate::data::card_template(card.kind).initial_bond;
        }
        let mut game = Self {
            turn: 0,
            stage: Stage::Begin,
            phase: GamePhase::Regular,
            stats: Stats {
                values: [0; 5],
                skill_pt: config.initial_skill_pt,
            },
            vital: config.initial_vital,
            max_vital: config.max_vital,
            motivation: config.initial_motivation,
            facilities: [Facility::new(); NUM_FACILITIES],
            plans: core::array::from_fn(|_| Plan::new()),
            current_plan: 0,
            plan_progress: [0; NUM_PLANS],
            dev_pt: [0; NUM_PLANS],
            threshold_crossed: 0,
            tickets: 0,
            grades: [EvaluationGrade::Good; NUM_PLANS],
            buff: PhaseBuff::default(),
            cards,
            pj_members: 6,
            tucker_affinity_bps: BPS_ONE,
            tucker_outings: 0,
            chairman_bond: 0,
            train_levels: [1; 5],
            train_successes: [0; 5],
            rng: Rng::new(config.seed),
            config,
            island_train_count: 0,
        };
        game.phase = game.phase_for_current_turn();
        let _ = tier; // tier 在计划制定时使用
        Ok(game)
    }

    /// 由当前回合推导大阶段。
    pub fn phase_for_current_turn(&self) -> GamePhase {
        phase_for_turn(self.turn)
    }

    /// 是否处于常规养成期。
    pub fn is_regular(&self) -> bool {
        self.turn <= REGULAR_LAST_TURN
    }

    /// 是否已经历全部 5 次评价会。
    pub fn evaluations_done(&self) -> bool {
        self.turn > 60
    }

    /// 当前塔克档位。
    pub fn tucker_tier(&self) -> TuckerTier {
        self.config.tucker_tier()
    }

    /// 推进到下一阶段，回合末自动推进回合。返回是否发生了回合跨越。
    pub fn advance_stage(&mut self) -> IslandResult<bool> {
        let next = match self.stage {
            Stage::Begin => Stage::Distribute,
            Stage::Distribute => Stage::Train,
            Stage::Train => Stage::AfterTrain,
            Stage::AfterTrain => Stage::End,
            Stage::End => {
                // 回合末结算后推进回合。
                self.end_turn()?;
                self.stage = Stage::Begin;
                return Ok(true);
            }
        };
        self.stage = next;
        Ok(false)
    }

    /// 回合推进：更新阶段、清除过期临时增益、刷新 phase。
    fn end_turn(&mut self) -> IslandResult<()> {
        if self.turn >= crate::MAX_TURN {
            return Ok(());
        }
        self.turn += 1;
        self.phase = self.phase_for_current_turn();
        // 塔克临时得意率仅次一回合生效，回合推进后清除。
        self.tucker_affinity_bps = BPS_ONE;
        // 机制 §3.2：第 65 回合开始时固定赠送 2 张岛训券，上限提升为 3。
        // 这是独立于阈值发券的固定事件（审计 S2：原实现依赖 turn<=59 守卫内的分支，不可达）。
        if self.turn == 64 {
            self.tickets = self.tickets.saturating_add(2).min(3);
        }
        // 进入 URA（第 73 回合 / 索引 72）时岛训券清零。
        if self.turn == 72 {
            self.tickets = 0;
        }
        Ok(())
    }

    /// 是否已到达终局（第 78 回合索引 77 结算完成）。
    pub fn is_finished(&self) -> bool {
        self.turn >= crate::MAX_TURN
    }
}

/// 由回合索引推导大阶段（纯函数）。
pub fn phase_for_turn(turn: usize) -> GamePhase {
    match turn {
        36..=39 => GamePhase::ClassicCamp,
        60..=63 => GamePhase::SeniorCamp,
        72..=77 => GamePhase::Ura,
        _ => GamePhase::Regular,
    }
}

/// 判断回合是否需要制定/结算建设计划。
/// 返回 `Some(phase_index)` 表示在该回合末进行评价会与规划切换。
pub fn evaluation_turn(turn: usize) -> Option<usize> {
    match turn {
        11 => Some(0),
        23 => Some(1),
        35 => Some(2),
        47 => Some(3),
        59 => Some(4),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phase_mapping() {
        assert_eq!(phase_for_turn(0), GamePhase::Regular);
        assert_eq!(phase_for_turn(36), GamePhase::ClassicCamp);
        assert_eq!(phase_for_turn(39), GamePhase::ClassicCamp);
        assert_eq!(phase_for_turn(40), GamePhase::Regular);
        assert_eq!(phase_for_turn(61), GamePhase::SeniorCamp);
        assert_eq!(phase_for_turn(72), GamePhase::Ura);
    }

    #[test]
    fn evaluation_turns() {
        assert_eq!(evaluation_turn(11), Some(0));
        assert_eq!(evaluation_turn(23), Some(1));
        assert_eq!(evaluation_turn(35), Some(2));
        assert_eq!(evaluation_turn(47), Some(3));
        assert_eq!(evaluation_turn(59), Some(4));
        assert_eq!(evaluation_turn(60), None);
    }

    #[test]
    fn new_game_defaults() {
        let g = IslandGame::new(IslandConfig::default()).unwrap();
        assert_eq!(g.turn, 0);
        assert_eq!(g.facilities.len(), NUM_FACILITIES);
        assert!(g.cards[5].is_tucker());
        assert_eq!(g.pj_members, 6);
    }

    #[test]
    fn full_turn_cycle() {
        let mut g = IslandGame::new(IslandConfig::default()).unwrap();
        let mut crossings = 0;
        // Begin→Distribute→Train→AfterTrain→End（4 次）→ 第 5 次跨回合。
        for _ in 0..5 {
            if g.advance_stage().unwrap() {
                crossings += 1;
            }
        }
        assert_eq!(crossings, 1);
        assert_eq!(g.turn, 1);
        assert_eq!(g.stage, Stage::Begin);
    }

    #[test]
    fn tucker_affinity_expires() {
        let mut g = IslandGame::new(IslandConfig::default()).unwrap();
        g.tucker_affinity_bps = 16_000;
        for _ in 0..5 {
            g.advance_stage().unwrap();
        }
        assert_eq!(g.tucker_affinity_bps, BPS_ONE);
    }

    #[test]
    fn turn_65_grants_two_tickets_capped_at_three() {
        // 审计 S2：第 65 回合（索引 64）开始固定 +2 券，上限 3。
        let mut g = IslandGame::new(IslandConfig::default()).unwrap();
        g.turn = 63;
        g.tickets = 1; // 合宿前留 1 张 → 攒满 3 张。
        g.stage = Stage::Begin;
        for _ in 0..5 {
            g.advance_stage().unwrap();
        }
        assert_eq!(g.turn, 64);
        assert_eq!(g.tickets, 3);
    }

    #[test]
    fn total_turns_is_78() {
        assert_eq!(crate::TOTAL_TURNS, 78);
    }
}
