//! 无人岛赛程与粉丝数据表，由 Android `master.mdb` 预提取。
//!
//! - 可选赛：`single_mode_turn`(turn_set_id=11, race_entry_type=1, 第12–72回合)
//!   与 `single_mode_program` 按月份/前后半匹配；每月每档取第一着粉丝最多的代表赛。
//! - 目标赛：`single_mode_route_race` 代表路线 `race_set_id=1001` 的固定目标赛程。
//! - 粉丝：`single_mode_fan_count.order=1` 第一着粉丝数；名次按 UmaAiSharp
//!   捕获口径固定第一名（3677 次观测全胜），不另造名次概率。

/// 单场可选赛。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OptionalRace {
    /// `single_mode_program.id`。
    pub program_id: u32,
    /// 参赛所需粉丝数（`need_fan_count`）。
    pub required_fans: u32,
    /// 赛事等级（100=G1、200=G2、300=G3、400=OP）。
    pub grade: u16,
    /// 第一着粉丝数。
    pub first_place_fans: u32,
}

/// 固定目标赛。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TargetRace {
    /// 回合索引（0 基）。
    pub turn: u8,
    /// `single_mode_program.id`。
    pub program_id: u32,
    /// 参赛所需粉丝数。
    pub required_fans: u32,
    /// 赛事等级。
    pub grade: u16,
    /// 第一着粉丝数。
    pub first_place_fans: u32,
}

/// 按回合索引分组的可选赛表（`OPTIONAL_RACE_OFFSETS[t]..OPTIONAL_RACE_OFFSETS[t+1]`）。
#[rustfmt::skip]
pub const OPTIONAL_RACES: [OptionalRace; 210] = [
    OptionalRace { program_id: 74, required_fans: 20000, grade: 100, first_place_fans: 15000 },
    OptionalRace { program_id: 96, required_fans: 1250, grade: 300, first_place_fans: 3900 },
    OptionalRace { program_id: 123, required_fans: 350, grade: 400, first_place_fans: 2500 },
    OptionalRace { program_id: 1023, required_fans: 4000, grade: 100, first_place_fans: 4500 },
    OptionalRace { program_id: 99, required_fans: 1500, grade: 300, first_place_fans: 4100 },
    OptionalRace { program_id: 126, required_fans: 350, grade: 400, first_place_fans: 2400 },
    OptionalRace { program_id: 101, required_fans: 1250, grade: 300, first_place_fans: 3900 },
    OptionalRace { program_id: 129, required_fans: 350, grade: 400, first_place_fans: 2300 },
    OptionalRace { program_id: 104, required_fans: 1500, grade: 300, first_place_fans: 4100 },
    OptionalRace { program_id: 130, required_fans: 350, grade: 400, first_place_fans: 2600 },
    OptionalRace { program_id: 82, required_fans: 2000, grade: 200, first_place_fans: 7000 },
    OptionalRace { program_id: 108, required_fans: 1500, grade: 300, first_place_fans: 4100 },
    OptionalRace { program_id: 136, required_fans: 350, grade: 400, first_place_fans: 2500 },
    OptionalRace { program_id: 83, required_fans: 1900, grade: 200, first_place_fans: 5900 },
    OptionalRace { program_id: 109, required_fans: 1500, grade: 300, first_place_fans: 4100 },
    OptionalRace { program_id: 137, required_fans: 350, grade: 400, first_place_fans: 2400 },
    OptionalRace { program_id: 75, required_fans: 15000, grade: 100, first_place_fans: 13000 },
    OptionalRace { program_id: 85, required_fans: 2000, grade: 200, first_place_fans: 6700 },
    OptionalRace { program_id: 111, required_fans: 1000, grade: 300, first_place_fans: 3600 },
    OptionalRace { program_id: 140, required_fans: 350, grade: 400, first_place_fans: 2500 },
    OptionalRace { program_id: 2906, required_fans: 5000, grade: 100, first_place_fans: 44000 },
    OptionalRace { program_id: 86, required_fans: 2000, grade: 200, first_place_fans: 6700 },
    OptionalRace { program_id: 632, required_fans: 350, grade: 300, first_place_fans: 3300 },
    OptionalRace { program_id: 143, required_fans: 350, grade: 400, first_place_fans: 2600 },
    OptionalRace { program_id: 76, required_fans: 20000, grade: 100, first_place_fans: 15000 },
    OptionalRace { program_id: 89, required_fans: 1900, grade: 200, first_place_fans: 5900 },
    OptionalRace { program_id: 633, required_fans: 350, grade: 300, first_place_fans: 2900 },
    OptionalRace { program_id: 147, required_fans: 350, grade: 400, first_place_fans: 2600 },
    OptionalRace { program_id: 3109, required_fans: 0, grade: 100, first_place_fans: 57200 },
    OptionalRace { program_id: 90, required_fans: 1900, grade: 200, first_place_fans: 5700 },
    OptionalRace { program_id: 115, required_fans: 1500, grade: 300, first_place_fans: 4100 },
    OptionalRace { program_id: 149, required_fans: 350, grade: 400, first_place_fans: 2500 },
    OptionalRace { program_id: 79, required_fans: 25000, grade: 100, first_place_fans: 30000 },
    OptionalRace { program_id: 116, required_fans: 1250, grade: 300, first_place_fans: 3900 },
    OptionalRace { program_id: 150, required_fans: 350, grade: 400, first_place_fans: 2600 },
    OptionalRace { program_id: 80, required_fans: 12000, grade: 100, first_place_fans: 10000 },
    OptionalRace { program_id: 91, required_fans: 2000, grade: 200, first_place_fans: 6200 },
    OptionalRace { program_id: 117, required_fans: 1500, grade: 300, first_place_fans: 4100 },
    OptionalRace { program_id: 159, required_fans: 350, grade: 400, first_place_fans: 2600 },
    OptionalRace { program_id: 81, required_fans: 25000, grade: 100, first_place_fans: 30000 },
    OptionalRace { program_id: 92, required_fans: 2000, grade: 200, first_place_fans: 6700 },
    OptionalRace { program_id: 160, required_fans: 350, grade: 400, first_place_fans: 2200 },
    OptionalRace { program_id: 6, required_fans: 1800, grade: 200, first_place_fans: 5700 },
    OptionalRace { program_id: 18, required_fans: 1500, grade: 300, first_place_fans: 4100 },
    OptionalRace { program_id: 37, required_fans: 350, grade: 400, first_place_fans: 2500 },
    OptionalRace { program_id: 2201, required_fans: 0, grade: 100, first_place_fans: 30000 },
    OptionalRace { program_id: 8, required_fans: 1900, grade: 200, first_place_fans: 6200 },
    OptionalRace { program_id: 21, required_fans: 1250, grade: 300, first_place_fans: 3900 },
    OptionalRace { program_id: 43, required_fans: 350, grade: 400, first_place_fans: 2600 },
    OptionalRace { program_id: 1106, required_fans: 12000, grade: 100, first_place_fans: 6000 },
    OptionalRace { program_id: 9, required_fans: 1900, grade: 200, first_place_fans: 6200 },
    OptionalRace { program_id: 23, required_fans: 1250, grade: 300, first_place_fans: 3900 },
    OptionalRace { program_id: 45, required_fans: 350, grade: 400, first_place_fans: 2500 },
    OptionalRace { program_id: 1, required_fans: 12000, grade: 100, first_place_fans: 10000 },
    OptionalRace { program_id: 10, required_fans: 1900, grade: 200, first_place_fans: 6700 },
    OptionalRace { program_id: 25, required_fans: 1500, grade: 300, first_place_fans: 4100 },
    OptionalRace { program_id: 1057, required_fans: 350, grade: 400, first_place_fans: 2300 },
    OptionalRace { program_id: 11, required_fans: 2000, grade: 200, first_place_fans: 6700 },
    OptionalRace { program_id: 28, required_fans: 1500, grade: 300, first_place_fans: 4100 },
    OptionalRace { program_id: 49, required_fans: 350, grade: 400, first_place_fans: 2600 },
    OptionalRace { program_id: 3, required_fans: 20000, grade: 100, first_place_fans: 13500 },
    OptionalRace { program_id: 12, required_fans: 2000, grade: 200, first_place_fans: 6700 },
    OptionalRace { program_id: 186, required_fans: 1250, grade: 300, first_place_fans: 3800 },
    OptionalRace { program_id: 55, required_fans: 350, grade: 400, first_place_fans: 2500 },
    OptionalRace { program_id: 163, required_fans: 4500, grade: 100, first_place_fans: 11000 },
    OptionalRace { program_id: 14, required_fans: 1800, grade: 200, first_place_fans: 5500 },
    OptionalRace { program_id: 31, required_fans: 1250, grade: 300, first_place_fans: 3900 },
    OptionalRace { program_id: 60, required_fans: 350, grade: 400, first_place_fans: 2600 },
    OptionalRace { program_id: 4, required_fans: 20000, grade: 100, first_place_fans: 15000 },
    OptionalRace { program_id: 15, required_fans: 1900, grade: 200, first_place_fans: 5900 },
    OptionalRace { program_id: 33, required_fans: 1250, grade: 300, first_place_fans: 3800 },
    OptionalRace { program_id: 61, required_fans: 350, grade: 400, first_place_fans: 2300 },
    OptionalRace { program_id: 5, required_fans: 10000, grade: 100, first_place_fans: 10500 },
    OptionalRace { program_id: 16, required_fans: 1900, grade: 200, first_place_fans: 5900 },
    OptionalRace { program_id: 34, required_fans: 1500, grade: 300, first_place_fans: 4100 },
    OptionalRace { program_id: 64, required_fans: 350, grade: 400, first_place_fans: 2600 },
    OptionalRace { program_id: 166, required_fans: 6000, grade: 100, first_place_fans: 20000 },
    OptionalRace { program_id: 17, required_fans: 1800, grade: 200, first_place_fans: 5700 },
    OptionalRace { program_id: 210, required_fans: 1250, grade: 300, first_place_fans: 3800 },
    OptionalRace { program_id: 72, required_fans: 350, grade: 400, first_place_fans: 2500 },
    OptionalRace { program_id: 73, required_fans: 15000, grade: 100, first_place_fans: 13000 },
    OptionalRace { program_id: 1122, required_fans: 1800, grade: 200, first_place_fans: 3500 },
    OptionalRace { program_id: 93, required_fans: 1500, grade: 300, first_place_fans: 4100 },
    OptionalRace { program_id: 122, required_fans: 350, grade: 400, first_place_fans: 2200 },
    OptionalRace { program_id: 74, required_fans: 20000, grade: 100, first_place_fans: 15000 },
    OptionalRace { program_id: 96, required_fans: 1250, grade: 300, first_place_fans: 3900 },
    OptionalRace { program_id: 123, required_fans: 350, grade: 400, first_place_fans: 2500 },
    OptionalRace { program_id: 1023, required_fans: 4000, grade: 100, first_place_fans: 4500 },
    OptionalRace { program_id: 99, required_fans: 1500, grade: 300, first_place_fans: 4100 },
    OptionalRace { program_id: 126, required_fans: 350, grade: 400, first_place_fans: 2400 },
    OptionalRace { program_id: 101, required_fans: 1250, grade: 300, first_place_fans: 3900 },
    OptionalRace { program_id: 129, required_fans: 350, grade: 400, first_place_fans: 2300 },
    OptionalRace { program_id: 104, required_fans: 1500, grade: 300, first_place_fans: 4100 },
    OptionalRace { program_id: 130, required_fans: 350, grade: 400, first_place_fans: 2600 },
    OptionalRace { program_id: 82, required_fans: 2000, grade: 200, first_place_fans: 7000 },
    OptionalRace { program_id: 108, required_fans: 1500, grade: 300, first_place_fans: 4100 },
    OptionalRace { program_id: 136, required_fans: 350, grade: 400, first_place_fans: 2500 },
    OptionalRace { program_id: 83, required_fans: 1900, grade: 200, first_place_fans: 5900 },
    OptionalRace { program_id: 109, required_fans: 1500, grade: 300, first_place_fans: 4100 },
    OptionalRace { program_id: 137, required_fans: 350, grade: 400, first_place_fans: 2400 },
    OptionalRace { program_id: 75, required_fans: 15000, grade: 100, first_place_fans: 13000 },
    OptionalRace { program_id: 85, required_fans: 2000, grade: 200, first_place_fans: 6700 },
    OptionalRace { program_id: 111, required_fans: 1000, grade: 300, first_place_fans: 3600 },
    OptionalRace { program_id: 140, required_fans: 350, grade: 400, first_place_fans: 2500 },
    OptionalRace { program_id: 2906, required_fans: 5000, grade: 100, first_place_fans: 44000 },
    OptionalRace { program_id: 86, required_fans: 2000, grade: 200, first_place_fans: 6700 },
    OptionalRace { program_id: 632, required_fans: 350, grade: 300, first_place_fans: 3300 },
    OptionalRace { program_id: 143, required_fans: 350, grade: 400, first_place_fans: 2600 },
    OptionalRace { program_id: 76, required_fans: 20000, grade: 100, first_place_fans: 15000 },
    OptionalRace { program_id: 89, required_fans: 1900, grade: 200, first_place_fans: 5900 },
    OptionalRace { program_id: 633, required_fans: 350, grade: 300, first_place_fans: 2900 },
    OptionalRace { program_id: 147, required_fans: 350, grade: 400, first_place_fans: 2600 },
    OptionalRace { program_id: 3109, required_fans: 0, grade: 100, first_place_fans: 57200 },
    OptionalRace { program_id: 90, required_fans: 1900, grade: 200, first_place_fans: 5700 },
    OptionalRace { program_id: 115, required_fans: 1500, grade: 300, first_place_fans: 4100 },
    OptionalRace { program_id: 149, required_fans: 350, grade: 400, first_place_fans: 2500 },
    OptionalRace { program_id: 79, required_fans: 25000, grade: 100, first_place_fans: 30000 },
    OptionalRace { program_id: 116, required_fans: 1250, grade: 300, first_place_fans: 3900 },
    OptionalRace { program_id: 150, required_fans: 350, grade: 400, first_place_fans: 2600 },
    OptionalRace { program_id: 80, required_fans: 12000, grade: 100, first_place_fans: 10000 },
    OptionalRace { program_id: 91, required_fans: 2000, grade: 200, first_place_fans: 6200 },
    OptionalRace { program_id: 117, required_fans: 1500, grade: 300, first_place_fans: 4100 },
    OptionalRace { program_id: 159, required_fans: 350, grade: 400, first_place_fans: 2600 },
    OptionalRace { program_id: 81, required_fans: 25000, grade: 100, first_place_fans: 30000 },
    OptionalRace { program_id: 92, required_fans: 2000, grade: 200, first_place_fans: 6700 },
    OptionalRace { program_id: 160, required_fans: 350, grade: 400, first_place_fans: 2200 },
    OptionalRace { program_id: 6, required_fans: 1800, grade: 200, first_place_fans: 5700 },
    OptionalRace { program_id: 18, required_fans: 1500, grade: 300, first_place_fans: 4100 },
    OptionalRace { program_id: 37, required_fans: 350, grade: 400, first_place_fans: 2500 },
    OptionalRace { program_id: 2201, required_fans: 0, grade: 100, first_place_fans: 30000 },
    OptionalRace { program_id: 8, required_fans: 1900, grade: 200, first_place_fans: 6200 },
    OptionalRace { program_id: 21, required_fans: 1250, grade: 300, first_place_fans: 3900 },
    OptionalRace { program_id: 43, required_fans: 350, grade: 400, first_place_fans: 2600 },
    OptionalRace { program_id: 1106, required_fans: 12000, grade: 100, first_place_fans: 6000 },
    OptionalRace { program_id: 9, required_fans: 1900, grade: 200, first_place_fans: 6200 },
    OptionalRace { program_id: 23, required_fans: 1250, grade: 300, first_place_fans: 3900 },
    OptionalRace { program_id: 45, required_fans: 350, grade: 400, first_place_fans: 2500 },
    OptionalRace { program_id: 1, required_fans: 12000, grade: 100, first_place_fans: 10000 },
    OptionalRace { program_id: 10, required_fans: 1900, grade: 200, first_place_fans: 6700 },
    OptionalRace { program_id: 25, required_fans: 1500, grade: 300, first_place_fans: 4100 },
    OptionalRace { program_id: 1057, required_fans: 350, grade: 400, first_place_fans: 2300 },
    OptionalRace { program_id: 11, required_fans: 2000, grade: 200, first_place_fans: 6700 },
    OptionalRace { program_id: 28, required_fans: 1500, grade: 300, first_place_fans: 4100 },
    OptionalRace { program_id: 49, required_fans: 350, grade: 400, first_place_fans: 2600 },
    OptionalRace { program_id: 3, required_fans: 20000, grade: 100, first_place_fans: 13500 },
    OptionalRace { program_id: 12, required_fans: 2000, grade: 200, first_place_fans: 6700 },
    OptionalRace { program_id: 186, required_fans: 1250, grade: 300, first_place_fans: 3800 },
    OptionalRace { program_id: 55, required_fans: 350, grade: 400, first_place_fans: 2500 },
    OptionalRace { program_id: 163, required_fans: 4500, grade: 100, first_place_fans: 11000 },
    OptionalRace { program_id: 14, required_fans: 1800, grade: 200, first_place_fans: 5500 },
    OptionalRace { program_id: 31, required_fans: 1250, grade: 300, first_place_fans: 3900 },
    OptionalRace { program_id: 60, required_fans: 350, grade: 400, first_place_fans: 2600 },
    OptionalRace { program_id: 4, required_fans: 20000, grade: 100, first_place_fans: 15000 },
    OptionalRace { program_id: 15, required_fans: 1900, grade: 200, first_place_fans: 5900 },
    OptionalRace { program_id: 33, required_fans: 1250, grade: 300, first_place_fans: 3800 },
    OptionalRace { program_id: 61, required_fans: 350, grade: 400, first_place_fans: 2300 },
    OptionalRace { program_id: 5, required_fans: 10000, grade: 100, first_place_fans: 10500 },
    OptionalRace { program_id: 16, required_fans: 1900, grade: 200, first_place_fans: 5900 },
    OptionalRace { program_id: 34, required_fans: 1500, grade: 300, first_place_fans: 4100 },
    OptionalRace { program_id: 64, required_fans: 350, grade: 400, first_place_fans: 2600 },
    OptionalRace { program_id: 166, required_fans: 6000, grade: 100, first_place_fans: 20000 },
    OptionalRace { program_id: 17, required_fans: 1800, grade: 200, first_place_fans: 5700 },
    OptionalRace { program_id: 210, required_fans: 1250, grade: 300, first_place_fans: 3800 },
    OptionalRace { program_id: 72, required_fans: 350, grade: 400, first_place_fans: 2500 },
    OptionalRace { program_id: 73, required_fans: 15000, grade: 100, first_place_fans: 13000 },
    OptionalRace { program_id: 1122, required_fans: 1800, grade: 200, first_place_fans: 3500 },
    OptionalRace { program_id: 93, required_fans: 1500, grade: 300, first_place_fans: 4100 },
    OptionalRace { program_id: 122, required_fans: 350, grade: 400, first_place_fans: 2200 },
    OptionalRace { program_id: 74, required_fans: 20000, grade: 100, first_place_fans: 15000 },
    OptionalRace { program_id: 96, required_fans: 1250, grade: 300, first_place_fans: 3900 },
    OptionalRace { program_id: 123, required_fans: 350, grade: 400, first_place_fans: 2500 },
    OptionalRace { program_id: 1023, required_fans: 4000, grade: 100, first_place_fans: 4500 },
    OptionalRace { program_id: 99, required_fans: 1500, grade: 300, first_place_fans: 4100 },
    OptionalRace { program_id: 126, required_fans: 350, grade: 400, first_place_fans: 2400 },
    OptionalRace { program_id: 101, required_fans: 1250, grade: 300, first_place_fans: 3900 },
    OptionalRace { program_id: 129, required_fans: 350, grade: 400, first_place_fans: 2300 },
    OptionalRace { program_id: 104, required_fans: 1500, grade: 300, first_place_fans: 4100 },
    OptionalRace { program_id: 130, required_fans: 350, grade: 400, first_place_fans: 2600 },
    OptionalRace { program_id: 82, required_fans: 2000, grade: 200, first_place_fans: 7000 },
    OptionalRace { program_id: 108, required_fans: 1500, grade: 300, first_place_fans: 4100 },
    OptionalRace { program_id: 136, required_fans: 350, grade: 400, first_place_fans: 2500 },
    OptionalRace { program_id: 83, required_fans: 1900, grade: 200, first_place_fans: 5900 },
    OptionalRace { program_id: 109, required_fans: 1500, grade: 300, first_place_fans: 4100 },
    OptionalRace { program_id: 137, required_fans: 350, grade: 400, first_place_fans: 2400 },
    OptionalRace { program_id: 75, required_fans: 15000, grade: 100, first_place_fans: 13000 },
    OptionalRace { program_id: 85, required_fans: 2000, grade: 200, first_place_fans: 6700 },
    OptionalRace { program_id: 111, required_fans: 1000, grade: 300, first_place_fans: 3600 },
    OptionalRace { program_id: 140, required_fans: 350, grade: 400, first_place_fans: 2500 },
    OptionalRace { program_id: 2906, required_fans: 5000, grade: 100, first_place_fans: 44000 },
    OptionalRace { program_id: 86, required_fans: 2000, grade: 200, first_place_fans: 6700 },
    OptionalRace { program_id: 632, required_fans: 350, grade: 300, first_place_fans: 3300 },
    OptionalRace { program_id: 143, required_fans: 350, grade: 400, first_place_fans: 2600 },
    OptionalRace { program_id: 76, required_fans: 20000, grade: 100, first_place_fans: 15000 },
    OptionalRace { program_id: 89, required_fans: 1900, grade: 200, first_place_fans: 5900 },
    OptionalRace { program_id: 633, required_fans: 350, grade: 300, first_place_fans: 2900 },
    OptionalRace { program_id: 147, required_fans: 350, grade: 400, first_place_fans: 2600 },
    OptionalRace { program_id: 3109, required_fans: 0, grade: 100, first_place_fans: 57200 },
    OptionalRace { program_id: 90, required_fans: 1900, grade: 200, first_place_fans: 5700 },
    OptionalRace { program_id: 115, required_fans: 1500, grade: 300, first_place_fans: 4100 },
    OptionalRace { program_id: 149, required_fans: 350, grade: 400, first_place_fans: 2500 },
    OptionalRace { program_id: 79, required_fans: 25000, grade: 100, first_place_fans: 30000 },
    OptionalRace { program_id: 116, required_fans: 1250, grade: 300, first_place_fans: 3900 },
    OptionalRace { program_id: 150, required_fans: 350, grade: 400, first_place_fans: 2600 },
    OptionalRace { program_id: 80, required_fans: 12000, grade: 100, first_place_fans: 10000 },
    OptionalRace { program_id: 91, required_fans: 2000, grade: 200, first_place_fans: 6200 },
    OptionalRace { program_id: 117, required_fans: 1500, grade: 300, first_place_fans: 4100 },
    OptionalRace { program_id: 159, required_fans: 350, grade: 400, first_place_fans: 2600 },
    OptionalRace { program_id: 81, required_fans: 25000, grade: 100, first_place_fans: 30000 },
    OptionalRace { program_id: 92, required_fans: 2000, grade: 200, first_place_fans: 6700 },
    OptionalRace { program_id: 160, required_fans: 350, grade: 400, first_place_fans: 2200 },
];

/// 每个回合索引对应的可选赛起止偏移（长度 79）。
#[rustfmt::skip]
pub const OPTIONAL_RACE_OFFSETS: [u16; 79] = [
    0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 3, 6, 8, 10,
    13, 16, 20, 24, 28, 32, 35, 39,
    42, 45, 49, 53, 57, 60, 64, 68,
    72, 76, 80, 84, 87, 90, 92, 94,
    97, 100, 104, 108, 112, 116, 119, 123,
    126, 129, 133, 137, 141, 144, 148, 152,
    156, 160, 164, 168, 171, 174, 176, 178,
    181, 184, 188, 192, 196, 200, 203, 207,
    210, 210, 210, 210, 210, 210, 210,
];

/// 代表路线的固定目标赛（按回合升序）。
#[rustfmt::skip]
pub const TARGET_RACES: [TargetRace; 7] = [
    TargetRace { turn: 11, program_id: 1069, required_fans: 0, grade: 900, first_place_fans: 700 },
    TargetRace { turn: 26, program_id: 181, required_fans: 1000, grade: 300, first_place_fans: 3800 },
    TargetRace { turn: 33, program_id: 166, required_fans: 6000, grade: 100, first_place_fans: 20000 },
    TargetRace { turn: 43, program_id: 168, required_fans: 7500, grade: 100, first_place_fans: 12000 },
    TargetRace { turn: 55, program_id: 4, required_fans: 20000, grade: 100, first_place_fans: 15000 },
    TargetRace { turn: 69, program_id: 79, required_fans: 25000, grade: 100, first_place_fans: 30000 },
    TargetRace { turn: 71, program_id: 81, required_fans: 25000, grade: 100, first_place_fans: 30000 },
];

/// 取某回合索引的可选赛切片。
pub fn optional_races(turn: usize) -> &'static [OptionalRace] {
    let Some(&start) = OPTIONAL_RACE_OFFSETS.get(turn) else {
        return &[];
    };
    let Some(&end) = OPTIONAL_RACE_OFFSETS.get(turn + 1) else {
        return &[];
    };
    let (start, end) = (usize::from(start), usize::from(end));
    OPTIONAL_RACES.get(start..end).unwrap_or(&[])
}

/// 取某回合索引的固定目标赛。
pub fn target_race(turn: usize) -> Option<TargetRace> {
    TARGET_RACES
        .iter()
        .copied()
        .find(|race| usize::from(race.turn) == turn)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn race_tables_well_formed() {
        assert_eq!(OPTIONAL_RACE_OFFSETS[78] as usize, OPTIONAL_RACES.len());
        assert!(optional_races(0).is_empty());
        assert!(!optional_races(12).is_empty());
        assert_eq!(TARGET_RACES.len(), 7);
        assert!(target_race(11).is_some()); // 第 12 回合新马战
    }
}
