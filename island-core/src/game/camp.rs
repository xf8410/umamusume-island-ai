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
    flash_count: u8,
    house_flash_bps: u32,
) -> IslandResult<(Stats, i32)> {
    let (base_unbuilt, base_built, vital_delta) = data::camp_base(kind)?;
    let built = facilities[kind.index()].level >= 1;
    let base = if built { base_built } else { base_unbuilt };

    // 下层：基础值 + 静态设施加成（叠加到基础值 > 0 的属性/SP）。
    let mut lower = [0i32; 6];
    for (stat, &v) in base.iter().enumerate() {
        if v <= 0 {
            continue;
        }
        let mut amount = v;
        if built {
            let eff = data::facility_effect(
                facilities[kind.index()].level,
                facilities[kind.index()].route,
            )?;
            match stat {
                5 => amount += eff.sp,
                s => {
                    if FacilityKind::Speed.stat_index() == Some(s) && kind == FacilityKind::Speed {
                        amount += eff.main_attr;
                    }
                }
            }
        }
        let scaled = amount as i64 * i64::from(house_flash_bps) / i64::from(BPS_ONE);
        lower[stat] = (scaled as i32).min(100);
    }

    // 上层：该设施岛合宿训练效果（速与其他四项分别取档）。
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
    for stat in 0..NUM_STATS {
        let up = i64::from(lower[stat]) * i64::from(effect_bps) / i64::from(BPS_ONE);
        values[stat] = up.min(100) as i32;
    }
    let sp_up = i64::from(lower[5]) * i64::from(effect_bps) / i64::from(BPS_ONE);
    let skill_pt = sp_up.min(100) as i32;
    let _ = flash_count;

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
    fn camp_speed_with_built_facility() {
        let mut facilities = [Facility::new(); 6];
        // Lv1 岛合宿速度效果 +5%，作用于基础 14 向下取整为 0；用 Lv5(+50%) 验证正值。
        facilities[FacilityKind::Speed.index()] = Facility {
            level: 5,
            route: Some(crate::types::Route::Instinct),
        };
        let (gain, vital) = camp_train_gain(&facilities, FacilityKind::Speed, 0, BPS_ONE).unwrap();
        assert_eq!(vital, -15);
        assert!(gain.values[0] > 0);
        assert!(gain.values[0] <= 100);
        assert!(gain.values.iter().all(|&v| v <= 100));
    }

    #[test]
    fn camp_wisdom_recovers_vital() {
        let facilities = [Facility::new(); 6];
        let (_, vital) = camp_train_gain(&facilities, FacilityKind::Wisdom, 0, BPS_ONE).unwrap();
        assert_eq!(vital, 5);
    }

    #[test]
    fn camp_target_validation() {
        assert!(validate_camp_target(FacilityKind::Speed).is_ok());
        assert!(validate_camp_target(FacilityKind::SeaHouse).is_err());
    }
}
