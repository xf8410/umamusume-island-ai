//! 动作合法性：按阶段、持券、合宿期与目标赛义务生成合法动作集。

use crate::game::{phase_for_turn, race, IslandGame};
use crate::types::{Action, GamePhase};
use crate::IslandResult;

/// 生成当前回合的合法动作列表。
pub fn legal_actions(game: &IslandGame) -> IslandResult<Vec<Action>> {
    let phase = phase_for_turn(game.turn);
    // 固定目标赛回合为强制比赛回合：只允许目标赛。
    if race::has_target_race(game.turn) {
        return Ok(vec![Action::TargetRace]);
    }
    let mut out = Vec::with_capacity(16);

    match phase {
        GamePhase::ClassicCamp | GamePhase::SeniorCamp | GamePhase::Ura => {
            // 合宿期：5 项岛合宿训练 + 合宿休息 + 比赛。
            for stat in 0..5 {
                out.push(Action::CampTrain(stat));
            }
            out.push(Action::Rest);
        }
        GamePhase::Regular => {
            // 常规期：5 项普通训练。
            for stat in 0..5 {
                out.push(Action::Train(stat));
            }
            // 岛训（持券、非强制比赛回合）。
            if game.tickets > 0 && game.turn >= 5 {
                out.push(Action::IslandTrain);
            }
            out.push(Action::Rest);
            if race::has_optional_race(game) {
                out.push(Action::OptionalRace);
            }
            // 塔克外出（编入且未完成 5 段）。
            if game.config.has_tucker() && game.tucker_outings < 5 && (8..=60).contains(&game.turn)
            {
                out.push(Action::TuckerOuting(game.tucker_outings + 1));
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::IslandConfig;

    #[test]
    fn regular_actions_include_island_train_when_ticket() {
        let mut g = IslandGame::new(IslandConfig::default()).unwrap();
        g.turn = 10;
        g.tickets = 1;
        let acts = legal_actions(&g).unwrap();
        assert!(acts.contains(&Action::IslandTrain));
        assert!(acts.contains(&Action::Train(0)));
        assert!(acts.iter().any(|a| matches!(a, Action::TuckerOuting(1))));
    }

    #[test]
    fn camp_actions_replace_training() {
        let mut g = IslandGame::new(IslandConfig::default()).unwrap();
        g.turn = 38; // 经典年夏合宿
        let acts = legal_actions(&g).unwrap();
        assert!(acts.contains(&Action::CampTrain(0)));
        assert!(!acts.iter().any(|a| matches!(a, Action::Train(_))));
        assert!(!acts.contains(&Action::IslandTrain));
    }

    #[test]
    fn no_ticket_no_island_train() {
        let mut g = IslandGame::new(IslandConfig::default()).unwrap();
        g.turn = 10;
        g.tickets = 0;
        let acts = legal_actions(&g).unwrap();
        assert!(!acts.contains(&Action::IslandTrain));
    }
}
