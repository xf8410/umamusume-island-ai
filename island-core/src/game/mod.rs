//! 局面状态机：78 回合推进、阶段流转、动作合法性与结算装配。

pub mod action;
pub mod camp;
pub mod evaluation;
pub mod event;
pub mod hint;
pub mod panel;
pub mod plan;
pub mod race;
pub mod scoring;
pub mod stationing;
pub mod ticket;
pub mod train;
pub mod tucker;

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
    /// 五维属性上限（剧本基值 + 开局继承蓝因子上限突破）。
    pub stat_limits: [i32; 5],
    /// 编成支援卡。
    pub cards: [SupportCard; NUM_CARDS],
    /// PJ 成员数（含 NPC）。
    pub pj_members: usize,
    /// 塔克临时得意率增益来源（次一回合生效，按万分比系数连乘）。
    pub tucker_affinity_bps: u32,
    /// 已完成的塔克外出段数 `0..=5`。
    pub tucker_outings: u8,
    /// 塔克是否已首次同训（首次触发体力上限+4 / 羁绊+10 / 速耐力+5 / 干劲+1）。
    pub tucker_met: bool,
    /// 理事长羁绊。
    pub chairman_bond: i32,
    /// 粉丝数（比赛获胜累计，固定事件阈值用）。
    pub fans: u32,
    /// 角色效果位掩码（`1 << effect_id`，如 25=正面思考、10=事件效果）。
    pub character_effects: u32,
    /// 各技能组 Hint 等级 `0..=5`（下标同 `data::hint::HINT_SKILL_IDS` 槽位）。
    pub hint_levels: [u8; crate::data::hint::HINT_SKILL_COUNT],
    /// 每张支援卡累计获得的 Hint 等级（单卡上限 60，`max_hint_per_card`）。
    pub card_hint_totals: [u8; NUM_CARDS],
    /// 训练等级（5 项，普通训练成功 4 次升 1 级）。
    pub train_levels: [u8; 5],
    /// 各训练成功次数（用于升级）。
    pub train_successes: [u8; 5],
    /// 第 65 回合资深 9 月固定事件已获链接角色技能 Hint（下标同 `LinkCharacter`）。
    ///
    /// 机制 §7.2：按编入或育成的链接角色赠送对应技能 Hint。当前模型仅能确定
    /// 塔克（由 `config.has_tucker()` 编入）；其余 5 名 PJ 链接角色身份未被追踪，
    /// 故不在模拟里凭空假设，只保留记录位供显式输入时写入。
    pub link_skill_hints: [bool; 6],
    /// 普通故事：支援卡三线进度（First / Second / Third，各上限 5）。
    pub ordinary_support: [u8; 3],
    /// 普通故事：育成角色故事已触发掩码（7 位）。
    pub trainee_story_mask: u8,
    /// 普通故事：育成角色故事已触发数（上限 7）。
    pub trainee_story_count: u8,

    // ---- 运行期 ----
    /// 随机源。
    pub rng: Rng,
    /// 配置快照。
    pub config: IslandConfig,
    /// 累计岛训次数。
    pub island_train_count: u32,
    /// 育成马（驾驶员）五维成长率 `[速,耐,力,根,智]`（百分比）。
    pub trainee_growth: [i32; 5],
    /// 育成马脚质适性 `[逃,先,差,追]`（1..=8）。
    pub trainee_style_aptitudes: [u8; 4],
    /// 育成马距离适性 `[短,英里,中,长]`（1..=8）。
    pub trainee_distance_aptitudes: [u8; 4],
    /// 本回合普通训练面板（发牌结果）。
    pub panel: panel::TrainingPanel,
    /// 面板所属回合（`usize::MAX` 表示尚未发放）。
    pub panel_turn: usize,
}

impl IslandGame {
    /// 由配置构造一局新游戏（尚未制定第 1 期计划）。
    pub fn new(config: IslandConfig) -> IslandResult<Self> {
        config.validate()?;
        let tier = config.tucker_tier();
        let mut cards = [SupportCard {
            kind: CardKind::Speed,
            card_id: 0,
            friendship: 0,
            aikyo: false,
        }; NUM_CARDS];
        // 编成按 `config.deck_ids`（CDN 572 张全量表）；未编入塔克时塔克卡位
        // 回退为默认智力卡（30320），与旧行为一致。
        let fallback_wisdom = crate::data::card::default_card(CardKind::Wisdom).card_id;
        for (slot, card) in cards.iter_mut().enumerate() {
            let mut card_id = config.deck_ids[slot];
            let tpl = crate::data::card_template_by_id(card_id)
                .ok_or(crate::IslandError::InvalidSupportCard(card_id))?;
            if card_id == TUCKER_CARD_ID && !config.has_tucker() {
                card_id = fallback_wisdom;
            }
            let tpl = if card_id == config.deck_ids[slot] {
                tpl
            } else {
                crate::data::card_template_by_id(card_id)
                    .ok_or(crate::IslandError::InvalidSupportCard(card_id))?
            };
            card.card_id = card_id;
            card.kind = crate::data::card_kind_for_template(tpl);
            // 初始羁绊取卡模板的 type14（master Lv50 值）。
            card.friendship = tpl.initial_bond;
        }
        let trainee = crate::data::uma::trainee(config.trainee_card_id)
            .ok_or(crate::IslandError::InvalidTrainee(config.trainee_card_id))?;
        let initial_raw = crate::data::uma::trainee_initial(trainee, config.trainee_rarity);
        let mut initial = [0i32; 5];
        let mut initial_support_pt = 0i32;
        for (i, v) in initial_raw.iter().enumerate() {
            initial[i] = *v;
        }
        // 开局继承：五维上限 = 剧本基值上限 + 蓝因子上限突破；初始五维 += 蓝因子属性点。
        let mut stat_limits = crate::data::STAT_CAPS;
        for factor in config.blue_factors.iter() {
            let stat = usize::from(factor.stat);
            if stat >= 5 || factor.stars == 0 {
                continue;
            }
            let points = crate::data::blue_factor_attribute_points(factor.stars);
            let limit = crate::data::blue_factor_limit_points(factor.stars);
            initial[stat] += points;
            stat_limits[stat] += limit;
        }
        // 支援卡初始五维与初始 PT（type9..13/32）在开局写入。
        for card in cards.iter() {
            let tpl = crate::data::card_template_for(card);
            for (i, slot) in initial.iter_mut().enumerate() {
                *slot += tpl.initial_bonus[i];
            }
            initial_support_pt += tpl.initial_bonus[5];
        }
        for (i, slot) in initial.iter_mut().enumerate() {
            *slot = (*slot).min(stat_limits[i]);
        }
        let mut game = Self {
            turn: 0,
            stage: Stage::Begin,
            phase: GamePhase::Regular,
            stats: Stats {
                values: initial,
                skill_pt: config.initial_skill_pt.saturating_add(initial_support_pt),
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
            stat_limits,
            cards,
            pj_members: 6,
            tucker_affinity_bps: BPS_ONE,
            tucker_outings: 0,
            tucker_met: false,
            chairman_bond: 0,
            fans: 0,
            character_effects: 0,
            hint_levels: [0; crate::data::hint::HINT_SKILL_COUNT],
            card_hint_totals: [0; NUM_CARDS],
            train_levels: [1; 5],
            train_successes: [0; 5],
            link_skill_hints: [false; 6],
            ordinary_support: [0; 3],
            trainee_story_mask: 0,
            trainee_story_count: 0,
            rng: Rng::new(config.seed),
            config,
            island_train_count: 0,
            trainee_growth: trainee.growth,
            trainee_style_aptitudes: trainee.style_aptitudes,
            trainee_distance_aptitudes: trainee.distance_aptitudes,
            panel: panel::TrainingPanel::default(),
            panel_turn: usize::MAX,
        };
        game.phase = game.phase_for_current_turn();
        let _ = tier; // tier 在计划制定时使用
        Ok(game)
    }

    /// 是否持有指定编号的角色效果。
    pub fn has_character_effect(&self, id: u32) -> bool {
        id < 32 && (self.character_effects & (1_u32 << id)) != 0
    }

    /// 写入一个角色效果位。
    pub fn add_character_effect(&mut self, id: u32) {
        if id < 32 {
            self.character_effects |= 1_u32 << id;
        }
    }

    /// 消耗一个角色效果位。
    pub fn remove_character_effect(&mut self, id: u32) {
        if id < 32 {
            self.character_effects &= !(1_u32 << id);
        }
    }

    /// 累加当前期发展 Pt（第 5 期评价会后不再获得）。
    pub fn add_dev_pt(&mut self, pt: i32) {
        if self.turn > 59 {
            return;
        }
        let phase = self.current_plan.min(NUM_PLANS - 1);
        if let Some(v) = self.dev_pt.get_mut(phase) {
            *v = v.saturating_add(pt);
        }
    }

    /// 第 65 回合资深 9 月固定事件：按已编入链接角色写入技能 Hint 位。
    ///
    /// 当前仅塔克（友人卡）由配置确定可授予；返回本次是否写入了任一 Hint。
    pub fn grant_turn65_link_skill_hint(&mut self) -> bool {
        if self.turn != crate::data::LINK_SKILL_GRANT_TURN {
            return false;
        }
        let mut granted = false;
        if self.config.has_tucker() {
            if let Some(skill) = crate::data::link_character_skill_by_chara(9049) {
                if !self.link_skill_hints[skill.link_index] {
                    self.link_skill_hints[skill.link_index] = true;
                    granted = true;
                }
            }
        }
        granted
    }

    /// 塔克首次同训奖励（幂等）：体力上限 +4、羁绊 +10、速/耐/力各 +5、干劲 +1。
    ///
    /// 权威来源：UmaAiSharp `ApplyFirstFriendTraining`（实包核验）。
    /// 返回是否本次实际触发（已首遇则为 false）。
    pub fn apply_tucker_first_meet(&mut self) -> bool {
        if self.tucker_met || !self.config.has_tucker() {
            return false;
        }
        self.tucker_met = true;
        self.max_vital += crate::data::TUCKER_FIRST_MEET_MAX_VITAL;
        // 羁绊 +10（塔克卡位 5）。
        if let Some(card) = self.cards.get_mut(5) {
            card.friendship = (card.friendship + crate::data::TUCKER_FIRST_MEET_BOND).min(100);
        }
        // 速/耐/力各 +5（受属性上限约束）。
        for stat in [
            crate::types::SPEED,
            crate::types::STAMINA,
            crate::types::POWER,
        ] {
            let cur = self.stats.values[stat];
            self.stats.values[stat] = cur
                + crate::data::apply_stat_gain(
                    cur,
                    crate::data::TUCKER_FIRST_MEET_STAT,
                    self.stat_limits[stat],
                );
        }
        self.motivation = (self.motivation + 1).min(5);
        true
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

    /// 确保本回合发牌面板已生成（幂等，由 `seed + turn` 派生独立随机流）。
    pub fn ensure_panel(&mut self) {
        if self.panel_turn != self.turn {
            self.panel = panel::draw_panel(self);
            self.panel_turn = self.turn;
        }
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
        // 回合末固定事件（夏合宿结束属性 / 新年抽奖）先于回合同步结算。
        event::apply_end_of_turn_events(self)?;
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
        // 新回合面板在下次行动前重抽。
        self.panel_turn = usize::MAX;
        // 新回合到达事件：固定回合事件 + 普通随机故事事件。
        event::apply_arrival_events(self)?;
        event::apply_ordinary_story(self)?;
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
        assert_eq!(g.link_skill_hints, [false; 6]);
    }

    #[test]
    fn tucker_first_meet_is_idempotent_and_matches_package() {
        let mut g = IslandGame::new(IslandConfig::default()).unwrap();
        let vital0 = g.max_vital;
        let bond0 = g.cards[5].friendship;
        let mot0 = g.motivation;
        let speed0 = g.stats.values[crate::types::SPEED];
        let stamina0 = g.stats.values[crate::types::STAMINA];
        let power0 = g.stats.values[crate::types::POWER];
        assert!(g.apply_tucker_first_meet());
        assert_eq!(g.max_vital, vital0 + 4);
        assert_eq!(g.cards[5].friendship, bond0 + 10);
        assert_eq!(g.motivation, (mot0 + 1).min(5));
        assert_eq!(g.stats.values[crate::types::SPEED], speed0 + 5);
        assert_eq!(g.stats.values[crate::types::STAMINA], stamina0 + 5);
        assert_eq!(g.stats.values[crate::types::POWER], power0 + 5);
        // 幂等：再次调用不重复授予。
        assert!(!g.apply_tucker_first_meet());
        assert_eq!(g.max_vital, vital0 + 4);
    }

    #[test]
    fn tucker_first_meet_skipped_without_tucker() {
        let cfg = IslandConfig {
            tucker_level: 0,
            ..Default::default()
        };
        let mut g = IslandGame::new(cfg).unwrap();
        let vital0 = g.max_vital;
        assert!(!g.apply_tucker_first_meet());
        assert_eq!(g.max_vital, vital0);
    }

    #[test]
    fn turn65_grants_tucker_link_skill_hint() {
        // 机制 §7.2：第 65 回合（索引 64）按编入链接角色赠送技能 Hint；
        // 当前仅塔克由 config 确定，对应 LINK_CHARACTER_SKILLS[5]。
        let mut g = IslandGame::new(IslandConfig::default()).unwrap(); // 默认编入塔克
        g.turn = 63;
        assert!(!g.grant_turn65_link_skill_hint()); // 非触发回合一事不做
        g.turn = 64;
        assert!(g.grant_turn65_link_skill_hint());
        assert!(g.link_skill_hints[5]); // 塔克 アガッてきた！
                                        // 幂等：再次调用不重复授予。
        assert!(!g.grant_turn65_link_skill_hint());
    }

    #[test]
    fn turn65_no_tucker_no_link_hint() {
        let cfg = IslandConfig {
            tucker_level: 0,
            ..Default::default()
        };
        let mut g = IslandGame::new(cfg).unwrap();
        g.turn = 64;
        assert!(!g.grant_turn65_link_skill_hint());
        assert_eq!(g.link_skill_hints, [false; 6]);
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
