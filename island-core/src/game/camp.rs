//! 岛合宿训练：三段时期的基础值切换、双层封顶、有效 Lv5、得意率/Hint 切合宿档。

use crate::data::{self, BPS_ONE};
use crate::types::{FacilityKind, Stats};
use crate::{IslandError, IslandResult, NUM_STATS};

/// 岛合宿训练结算。
///
/// - 基础值随设施是否建成切换（副属性自动补值，与等级无关）。
/// - 下层按普通训练规则 + 海之家「本槽闪彩人数×5%」，封顶 100。
/// - 上层为该设施的岛合宿训练效果% × 下层，封顶 100。
/// - 合宿期所有支援卡固有按训练 Lv5 生效（不改变普通训练等级）。
pub fn camp_train_gain(
    facilities: &[crate::types::Facility; 6],
    kind: FacilityKind,
) -> IslandResult<(Stats, i32)> {
    let empty_cards = [crate::types::SupportCard {
        kind: crate::types::CardKind::Speed,
        card_id: 0,
        friendship: 0,
        aikyo: false,
    }; crate::NUM_CARDS];
    camp_train_gain_with_cards(facilities, kind, 3, &[0; 5], &empty_cards, 0)
}

/// 岛合宿训练结算（含支援卡词条、育成马成长率、干劲与人数）。
///
/// 下层：基础值 + 已建设施静态加成 + 卡面五维/SP 加成，按
/// `basis × growth × friendship × training → ×heads → ×flash → ×motivation`
/// 量化（D6×3 + R5，对齐普通训练与 UmaAiSharp `TrainingNumericKernel`），封顶 100；
/// 上层为当前训练设施的岛合宿效果% × 下层（封顶 100），总收益 = 下层 + 上层。
#[allow(clippy::too_many_arguments)]
pub fn camp_train_gain_with_cards(
    facilities: &[crate::types::Facility; 6],
    kind: FacilityKind,
    motivation: i32,
    growth: &[i32; 5],
    cards: &[crate::types::SupportCard; crate::NUM_CARDS],
    guests: i32,
) -> IslandResult<(Stats, i32)> {
    let stat = kind.index();
    let mut mask = 0u8;
    for (ci, card) in cards.iter().enumerate() {
        if crate::data::card_stat_index_for(card) == Some(stat) || card.is_tucker() {
            mask |= 1u8 << ci;
        }
    }
    camp_train_gain_for_mask(facilities, kind, motivation, growth, cards, mask, guests)
}

/// 岛合宿训练结算（按本回合发牌面板本槽出现卡掩码 `card_mask` 与 PJ 数 `guests`）。
///
/// 下层：基础值 + 已建设施静态加成 + 本槽支援卡平值，按
/// `basis × growth × friendship × training → ×heads → ×flash → ×motivation`
/// 量化（D6×3 + R5，对齐普通训练与 UmaAiSharp `TrainingNumericKernel`），封顶 100；
/// 上层为当前训练设施的岛合宿效果% × 下层（封顶 100），总收益 = 下层 + 上层。
#[allow(clippy::too_many_arguments)]
pub fn camp_train_gain_for_mask(
    facilities: &[crate::types::Facility; 6],
    kind: FacilityKind,
    motivation: i32,
    growth: &[i32; 5],
    cards: &[crate::types::SupportCard; crate::NUM_CARDS],
    card_mask: u8,
    guests: i32,
) -> IslandResult<(Stats, i32)> {
    let stat = kind.index();
    let mods = crate::game::train::card_training_mods_for_mask(cards, stat, card_mask);
    camp_train_gain_for_mask_with_mods(facilities, kind, motivation, growth, &mods, guests)
}

/// 同 [`camp_train_gain_for_mask`]，但复用调用方已汇总的参与卡词条。
#[allow(clippy::too_many_arguments)]
pub fn camp_train_gain_for_mask_with_mods(
    facilities: &[crate::types::Facility; 6],
    kind: FacilityKind,
    motivation: i32,
    growth: &[i32; 5],
    mods: &crate::game::train::CardTrainingMods,
    guests: i32,
) -> IslandResult<(Stats, i32)> {
    let (base_unbuilt, base_built, vital_base) = data::camp_base(kind)?;
    let built = facilities[kind.index()].level >= 1;
    let base = if built { base_built } else { base_unbuilt };

    // 下层基础值：基础表 + 全部已建设施静态加成（仅叠加到基础值 > 0 的项）。
    let mut bases = [0i32; 6];
    for (i, &v) in base.iter().enumerate() {
        if v <= 0 {
            continue;
        }
        let mut amount = v;
        for (idx, f) in facilities.iter().enumerate() {
            if f.level == 0 {
                continue;
            }
            let fk = FacilityKind::from_index(idx)?;
            if fk == FacilityKind::SeaHouse {
                if i == 5 {
                    amount += data::sea_house_effect(f.level)?.sp;
                }
                continue;
            }
            let eff = data::facility_effect(f.level, f.route)?;
            if i == 5 {
                amount += eff.sp;
            } else if fk.stat_index() == Some(i) {
                amount += eff.main_attr;
            } else if data::sub_stat_index(fk) == Some(i) {
                amount += eff.sub_attr;
            }
        }
        if i < 5 {
            amount += mods.stat_bonus[i];
        } else {
            amount += mods.skill_pt_bonus;
        }
        bases[i] = amount;
    }

    let training_pct = mods.training_bonus_pct
        + if mods.friendship_eligible {
            mods.friendship_training_training_pct
        } else {
            0
        };
    let motivation_pct = mods.motivation_bonus_pct
        + if mods.friendship_eligible {
            mods.friendship_training_motivation_pct
        } else {
            0
        };
    let friendship = mods.friendship_num as f64 / mods.friendship_den as f64;
    let training = f64::from(100 + training_pct) / 100.0;
    let heads = f64::from(100 + 5 * (guests + mods.supporters)) / 100.0;
    // 海之家 type103：合宿时每名友情资格卡 +5%，仅海之家已建成时生效。
    let sea_house_built = facilities[FacilityKind::SeaHouse.index()].level != 0;
    let house_bps = if sea_house_built {
        BPS_ONE + 500 * mods.friendship_eligible_count.max(0) as u32
    } else {
        BPS_ONE
    };
    let flash_factor = f64::from(house_bps) / f64::from(BPS_ONE);

    let mut lower = [0i32; 6];
    for i in 0..6 {
        if bases[i] <= 0 {
            continue;
        }
        let growth_factor = if i < 5 {
            f64::from(100 + growth[i].max(0)) / 100.0
        } else {
            1.0
        };
        let mot_factor = f64::from(1000 + (motivation - 3) * (100 + motivation_pct)) / 1000.0;
        let mut v = crate::game::train::trunc_sig(
            f64::from(bases[i]) * growth_factor * friendship * training,
            6,
        );
        v = crate::game::train::trunc_sig(v * heads, 6);
        v = crate::game::train::trunc_sig(v * flash_factor, 6);
        let integer = crate::game::train::round_sig_half_up(v * mot_factor, 5).floor() as i64;
        lower[i] = integer.clamp(0, 100) as i32;
    }

    // 上层：该设施岛合宿训练效果 × 下层，封顶 100。
    let eff = data::facility_effect(
        facilities[kind.index()].level,
        facilities[kind.index()].route,
    )?;
    let effect_bps = if kind == FacilityKind::Speed {
        eff.camp_speed_bps
    } else {
        eff.camp_other_bps
    };
    let mut values = [0i32; 5];
    for i in 0..NUM_STATS {
        let up = i64::from(lower[i]) * i64::from(effect_bps) / i64::from(BPS_ONE);
        values[i] = lower[i] + up.min(100) as i32;
    }
    let sp_up = i64::from(lower[5]) * i64::from(effect_bps) / i64::from(BPS_ONE);
    let skill_pt = lower[5] + sp_up.min(100) as i32;

    let vital_delta = if vital_base > 0 {
        vital_base
            + if mods.friendship_eligible {
                mods.wisdom_recovery
            } else {
                0
            }
    } else {
        let mut num = 100i64;
        let mut den = 100i64;
        if mods.vital_reduction > 0 {
            num *= i64::from(100 - mods.vital_reduction.clamp(0, 100));
            den *= 100;
        }
        if mods.friendship_eligible && mods.friendship_training_vital_reduction > 0 {
            num *= i64::from(100 - mods.friendship_training_vital_reduction.clamp(0, 100));
            den *= 100;
        }
        (i64::from(vital_base) * num / den) as i32
    };

    Ok((Stats { values, skill_pt }, vital_delta))
}

/// 有效训练 Lv（合宿期恒为 5）。
pub const EFFECTIVE_TRAIN_LEVEL: u8 = 5;

/// 合宿休息：固定回体 +40、干劲 +1。
pub const CAMP_REST_VITAL: i32 = 40;
pub const CAMP_REST_MOTIVATION: i32 = 1;

/// 校验合宿训练目标合法（海之家不可作为训练目标返回错误）。
pub fn validate_camp_target(kind: FacilityKind) -> IslandResult<()> {
    if !kind.is_training() {
        return Err(IslandError::Overflow);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::Facility;

    #[test]
    fn camp_speed_adds_lower_and_upper_layers() {
        let mut facilities = [Facility::new(); 6];
        facilities[FacilityKind::Speed.index()] = Facility {
            level: 5,
            route: Some(crate::types::Route::Instinct),
        };
        let (gain, vital) = camp_train_gain(&facilities, FacilityKind::Speed).unwrap();
        assert_eq!(vital, -15);
        // 审计 S1：修复前只返回上层（≈0），修复后 = 下层(14+7) + 上层(21×50%≈10) ≈ 31。
        assert!(
            gain.values[0] >= 21,
            "下层必须被加回，实际 {}",
            gain.values[0]
        );
    }

    #[test]
    fn camp_applies_all_facilities_bonuses() {
        // 审计 S4：速度训练的耐力位应获得已建耐力设施的主属性加成。
        let mut facilities = [Facility::new(); 6];
        facilities[FacilityKind::Speed.index()] = Facility {
            level: 1,
            route: None,
        };
        facilities[FacilityKind::Stamina.index()] = Facility {
            level: 5,
            route: Some(crate::types::Route::Instinct),
        };
        let (gain, _) = camp_train_gain(&facilities, FacilityKind::Speed).unwrap();
        // 耐力位基础 1 + 耐力设施主属性 7 = 8，上层再叠加。
        assert!(
            gain.values[1] > 1,
            "其余设施的加成必须计入，实际 {}",
            gain.values[1]
        );
    }

    #[test]
    fn camp_wisdom_recovers_vital() {
        let facilities = [Facility::new(); 6];
        let (_, vital) = camp_train_gain(&facilities, FacilityKind::Wisdom).unwrap();
        assert_eq!(vital, 5);
    }

    #[test]
    fn camp_target_validation() {
        assert!(validate_camp_target(FacilityKind::Speed).is_ok());
        assert!(validate_camp_target(FacilityKind::SeaHouse).is_err());
    }
}
