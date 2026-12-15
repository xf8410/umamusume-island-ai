//! 决策轨迹复盘：逐回合记录动作、理由与关键状态快照，零依赖手写 JSON 导出。
//!
//! 用于 Phase 1 Gate「决策路径可复盘」与 Phase 2 D-ARC 的 `DarcTrace` 对接。

use crate::game::IslandGame;
use crate::types::{Action, EvaluationGrade};
use crate::NUM_PLANS;

/// 单回合决策记录。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceEntry {
    /// 回合索引（0..=77）。
    pub turn: usize,
    /// 动作标签。
    pub action: String,
    /// 决策理由。
    pub reason: String,
    /// 五维快照。
    pub stats: [i32; 5],
    /// 技能 Pt 快照。
    pub skill_pt: i32,
    /// 体力。
    pub vital: i32,
    /// 持券数。
    pub tickets: u32,
    /// 当前期累计发展 Pt。
    pub dev_pt: i32,
    /// 设施等级快照（6 个）。
    pub facility_levels: [u8; 6],
}

impl TraceEntry {
    /// 由局面与决策结果构造一条记录。
    pub fn from_game(game: &IslandGame, action: Action, reason: String) -> Self {
        let levels = core::array::from_fn(|i| game.facilities[i].level);
        Self {
            turn: game.turn,
            action: action.label(),
            reason,
            stats: game.stats.values,
            skill_pt: game.stats.skill_pt,
            vital: game.vital,
            tickets: game.tickets,
            dev_pt: game.dev_pt[game.current_plan.min(NUM_PLANS - 1)],
            facility_levels: levels,
        }
    }
}

/// 一整局的决策轨迹。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DecisionTrace {
    /// 主种子。
    pub seed: u64,
    /// 策略名。
    pub policy: String,
    /// 终局分。
    pub final_score: i32,
    /// 5 次评价会档位。
    pub grades: [EvaluationGrade; NUM_PLANS],
    /// 逐回合记录。
    pub entries: Vec<TraceEntry>,
}

impl DecisionTrace {
    /// 新建空轨迹。
    pub fn new(seed: u64, policy: impl Into<String>) -> Self {
        Self {
            seed,
            policy: policy.into(),
            final_score: 0,
            grades: [EvaluationGrade::Good; NUM_PLANS],
            entries: Vec::new(),
        }
    }

    /// 追加一条记录。
    pub fn push(&mut self, entry: TraceEntry) {
        self.entries.push(entry);
    }

    /// 手写 JSON 转义（不依赖 serde）。
    fn json_escape(s: &str) -> String {
        let mut out = String::with_capacity(s.len() + 2);
        for ch in s.chars() {
            match ch {
                '"' => out.push_str("\\\""),
                '\\' => out.push_str("\\\\"),
                '\n' => out.push_str("\\n"),
                '\r' => out.push_str("\\r"),
                '\t' => out.push_str("\\t"),
                c if c < ' ' => out.push_str(&format!("\\u{:04x}", c as u32)),
                c => out.push(c),
            }
        }
        out
    }

    /// 导出为 JSONL（每行一个 JSON 对象），便于逐行复盘与 diff。
    pub fn to_jsonl(&self) -> String {
        let mut out = String::new();
        for e in &self.entries {
            let stats = e
                .stats
                .iter()
                .map(|v| v.to_string())
                .collect::<Vec<_>>()
                .join(",");
            let levels = e
                .facility_levels
                .iter()
                .map(|v| v.to_string())
                .collect::<Vec<_>>()
                .join(",");
            out.push_str(&format!(
                "{{\"turn\":{},\"action\":\"{}\",\"reason\":\"{}\",\"stats\":[{}],\"skill_pt\":{},\"vital\":{},\"tickets\":{},\"dev_pt\":{},\"facility_levels\":[{}]}}\n",
                e.turn,
                Self::json_escape(&e.action),
                Self::json_escape(&e.reason),
                stats,
                e.skill_pt,
                e.vital,
                e.tickets,
                e.dev_pt,
                levels,
            ));
        }
        out
    }

    /// 导出为单个 JSON 对象（含全局信息）。
    pub fn to_json(&self) -> String {
        let grades = self
            .grades
            .iter()
            .map(|g| {
                if g.is_great() {
                    "\"大好评\""
                } else {
                    "\"好评\""
                }
            })
            .collect::<Vec<_>>()
            .join(",");
        let entries = self
            .entries
            .iter()
            .map(|e| {
                let stats = e.stats.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(",");
                let levels = e
                    .facility_levels
                    .iter()
                    .map(|v| v.to_string())
                    .collect::<Vec<_>>()
                    .join(",");
                format!(
                    "{{\"turn\":{},\"action\":\"{}\",\"reason\":\"{}\",\"stats\":[{}],\"skill_pt\":{},\"vital\":{},\"tickets\":{},\"dev_pt\":{},\"facility_levels\":[{}]}}",
                    e.turn,
                    Self::json_escape(&e.action),
                    Self::json_escape(&e.reason),
                    stats,
                    e.skill_pt,
                    e.vital,
                    e.tickets,
                    e.dev_pt,
                    levels,
                )
            })
            .collect::<Vec<_>>()
            .join(",");
        format!(
            "{{\"seed\":{},\"policy\":\"{}\",\"final_score\":{},\"grades\":[{}],\"entries\":[{}]}}",
            self.seed,
            Self::json_escape(&self.policy),
            self.final_score,
            grades,
            entries,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::IslandConfig;
    use crate::game::IslandGame;

    #[test]
    fn trace_entry_snapshots_state() {
        let mut g = IslandGame::new(IslandConfig::default()).unwrap();
        g.turn = 10;
        g.vital = 55;
        g.tickets = 2;
        let e = TraceEntry::from_game(&g, Action::IslandTrain, "测试理由".to_string());
        assert_eq!(e.turn, 10);
        assert_eq!(e.vital, 55);
        assert_eq!(e.tickets, 2);
        assert_eq!(e.action, "岛训练(SS)");
    }

    #[test]
    fn jsonl_has_one_line_per_entry() {
        let mut t = DecisionTrace::new(7, "greedy");
        let g = IslandGame::new(IslandConfig::default()).unwrap();
        t.push(TraceEntry::from_game(&g, Action::Rest, "r1".to_string()));
        t.push(TraceEntry::from_game(&g, Action::Rest, "r2".to_string()));
        let jsonl = t.to_jsonl();
        assert_eq!(jsonl.lines().count(), 2);
        assert!(jsonl.contains("\"turn\":0"));
        assert!(jsonl.contains("\"reason\":\"r1\""));
    }

    #[test]
    fn json_escapes_quotes() {
        let escaped = DecisionTrace::json_escape("a\"b\\c");
        assert_eq!(escaped, "a\\\"b\\\\c");
    }

    #[test]
    fn json_includes_metadata() {
        let t = DecisionTrace::new(42, "refined");
        let json = t.to_json();
        assert!(json.contains("\"seed\":42"));
        assert!(json.contains("\"policy\":\"refined\""));
    }
}
