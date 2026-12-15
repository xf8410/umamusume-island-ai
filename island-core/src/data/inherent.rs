//! 育成卡初始固有技能（`card_rarity_data.skill_set` → `skill_set.skill_id1/skill_level1`）。
//!
//! 由 Android CDN `master.mdb` 全量导出（2026-12-15）：276 张 3★–5★ 育成卡，每张 1 个固有技能；
//! 3★/4★/5★ 等级固定为 1/2/3（与 master 859 行逐行一致）。
//!
//! 固有技能在开局即计入已习得技能（`skill_array`），其评分按 `SkillToPoint`（6 位 ID
//! `100000..200000` → `170 × 等级`，100101 5★ 即 510 分）。

/// 单张育成卡的固有技能。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InherentSkill {
    /// 育成卡 `card_data.id`。
    pub card_id: u32,
    /// 固有技能 `skill_data.id`。
    pub skill_id: u32,
    /// 5★ 时技能等级（3★ = 1、4★ = 2、5★ = 3）。
    pub level_5: u8,
}

#[allow(clippy::large_const_arrays)]
pub const INHERENT_SKILLS: [InherentSkill; 276] = [
    InherentSkill {
        card_id: 100101,
        skill_id: 100011,
        level_5: 3,
    },
    InherentSkill {
        card_id: 100102,
        skill_id: 110011,
        level_5: 3,
    },
    InherentSkill {
        card_id: 100103,
        skill_id: 120011,
        level_5: 3,
    },
    InherentSkill {
        card_id: 100201,
        skill_id: 100021,
        level_5: 3,
    },
    InherentSkill {
        card_id: 100202,
        skill_id: 110021,
        level_5: 3,
    },
    InherentSkill {
        card_id: 100301,
        skill_id: 100031,
        level_5: 3,
    },
    InherentSkill {
        card_id: 100302,
        skill_id: 110031,
        level_5: 3,
    },
    InherentSkill {
        card_id: 100303,
        skill_id: 120031,
        level_5: 3,
    },
    InherentSkill {
        card_id: 100401,
        skill_id: 100041,
        level_5: 3,
    },
    InherentSkill {
        card_id: 100402,
        skill_id: 110041,
        level_5: 3,
    },
    InherentSkill {
        card_id: 100403,
        skill_id: 120041,
        level_5: 3,
    },
    InherentSkill {
        card_id: 100501,
        skill_id: 100051,
        level_5: 3,
    },
    InherentSkill {
        card_id: 100502,
        skill_id: 110051,
        level_5: 3,
    },
    InherentSkill {
        card_id: 100503,
        skill_id: 120051,
        level_5: 3,
    },
    InherentSkill {
        card_id: 100601,
        skill_id: 100061,
        level_5: 3,
    },
    InherentSkill {
        card_id: 100602,
        skill_id: 110061,
        level_5: 3,
    },
    InherentSkill {
        card_id: 100603,
        skill_id: 120061,
        level_5: 3,
    },
    InherentSkill {
        card_id: 100701,
        skill_id: 100071,
        level_5: 3,
    },
    InherentSkill {
        card_id: 100702,
        skill_id: 110071,
        level_5: 3,
    },
    InherentSkill {
        card_id: 100703,
        skill_id: 120071,
        level_5: 3,
    },
    InherentSkill {
        card_id: 100801,
        skill_id: 100081,
        level_5: 3,
    },
    InherentSkill {
        card_id: 100802,
        skill_id: 110081,
        level_5: 3,
    },
    InherentSkill {
        card_id: 100901,
        skill_id: 100091,
        level_5: 3,
    },
    InherentSkill {
        card_id: 100902,
        skill_id: 110091,
        level_5: 3,
    },
    InherentSkill {
        card_id: 100903,
        skill_id: 120091,
        level_5: 3,
    },
    InherentSkill {
        card_id: 101001,
        skill_id: 100101,
        level_5: 3,
    },
    InherentSkill {
        card_id: 101002,
        skill_id: 110101,
        level_5: 3,
    },
    InherentSkill {
        card_id: 101003,
        skill_id: 120101,
        level_5: 3,
    },
    InherentSkill {
        card_id: 101101,
        skill_id: 100111,
        level_5: 3,
    },
    InherentSkill {
        card_id: 101102,
        skill_id: 110111,
        level_5: 3,
    },
    InherentSkill {
        card_id: 101103,
        skill_id: 120111,
        level_5: 3,
    },
    InherentSkill {
        card_id: 101201,
        skill_id: 100121,
        level_5: 3,
    },
    InherentSkill {
        card_id: 101202,
        skill_id: 110121,
        level_5: 3,
    },
    InherentSkill {
        card_id: 101301,
        skill_id: 100131,
        level_5: 3,
    },
    InherentSkill {
        card_id: 101302,
        skill_id: 110131,
        level_5: 3,
    },
    InherentSkill {
        card_id: 101303,
        skill_id: 120131,
        level_5: 3,
    },
    InherentSkill {
        card_id: 101401,
        skill_id: 100141,
        level_5: 3,
    },
    InherentSkill {
        card_id: 101402,
        skill_id: 110141,
        level_5: 3,
    },
    InherentSkill {
        card_id: 101501,
        skill_id: 100151,
        level_5: 3,
    },
    InherentSkill {
        card_id: 101502,
        skill_id: 110151,
        level_5: 3,
    },
    InherentSkill {
        card_id: 101601,
        skill_id: 100161,
        level_5: 3,
    },
    InherentSkill {
        card_id: 101602,
        skill_id: 110161,
        level_5: 3,
    },
    InherentSkill {
        card_id: 101701,
        skill_id: 100171,
        level_5: 3,
    },
    InherentSkill {
        card_id: 101702,
        skill_id: 110171,
        level_5: 3,
    },
    InherentSkill {
        card_id: 101703,
        skill_id: 120171,
        level_5: 3,
    },
    InherentSkill {
        card_id: 101801,
        skill_id: 100181,
        level_5: 3,
    },
    InherentSkill {
        card_id: 101802,
        skill_id: 110181,
        level_5: 3,
    },
    InherentSkill {
        card_id: 101803,
        skill_id: 120181,
        level_5: 3,
    },
    InherentSkill {
        card_id: 101901,
        skill_id: 100191,
        level_5: 3,
    },
    InherentSkill {
        card_id: 101902,
        skill_id: 110191,
        level_5: 3,
    },
    InherentSkill {
        card_id: 102001,
        skill_id: 100201,
        level_5: 3,
    },
    InherentSkill {
        card_id: 102002,
        skill_id: 110201,
        level_5: 3,
    },
    InherentSkill {
        card_id: 102003,
        skill_id: 120201,
        level_5: 3,
    },
    InherentSkill {
        card_id: 102101,
        skill_id: 100211,
        level_5: 3,
    },
    InherentSkill {
        card_id: 102102,
        skill_id: 110211,
        level_5: 3,
    },
    InherentSkill {
        card_id: 102201,
        skill_id: 100221,
        level_5: 3,
    },
    InherentSkill {
        card_id: 102202,
        skill_id: 110221,
        level_5: 3,
    },
    InherentSkill {
        card_id: 102203,
        skill_id: 120221,
        level_5: 3,
    },
    InherentSkill {
        card_id: 102301,
        skill_id: 100231,
        level_5: 3,
    },
    InherentSkill {
        card_id: 102302,
        skill_id: 110231,
        level_5: 3,
    },
    InherentSkill {
        card_id: 102303,
        skill_id: 120231,
        level_5: 3,
    },
    InherentSkill {
        card_id: 102401,
        skill_id: 100241,
        level_5: 3,
    },
    InherentSkill {
        card_id: 102402,
        skill_id: 110241,
        level_5: 3,
    },
    InherentSkill {
        card_id: 102403,
        skill_id: 120241,
        level_5: 3,
    },
    InherentSkill {
        card_id: 102501,
        skill_id: 100251,
        level_5: 3,
    },
    InherentSkill {
        card_id: 102502,
        skill_id: 110251,
        level_5: 3,
    },
    InherentSkill {
        card_id: 102503,
        skill_id: 120251,
        level_5: 3,
    },
    InherentSkill {
        card_id: 102601,
        skill_id: 100261,
        level_5: 3,
    },
    InherentSkill {
        card_id: 102602,
        skill_id: 110261,
        level_5: 3,
    },
    InherentSkill {
        card_id: 102701,
        skill_id: 100271,
        level_5: 3,
    },
    InherentSkill {
        card_id: 102702,
        skill_id: 110271,
        level_5: 3,
    },
    InherentSkill {
        card_id: 102801,
        skill_id: 100281,
        level_5: 3,
    },
    InherentSkill {
        card_id: 102802,
        skill_id: 110281,
        level_5: 3,
    },
    InherentSkill {
        card_id: 102901,
        skill_id: 100291,
        level_5: 3,
    },
    InherentSkill {
        card_id: 102902,
        skill_id: 110291,
        level_5: 3,
    },
    InherentSkill {
        card_id: 102903,
        skill_id: 120291,
        level_5: 3,
    },
    InherentSkill {
        card_id: 103001,
        skill_id: 100301,
        level_5: 3,
    },
    InherentSkill {
        card_id: 103002,
        skill_id: 110301,
        level_5: 3,
    },
    InherentSkill {
        card_id: 103003,
        skill_id: 120301,
        level_5: 3,
    },
    InherentSkill {
        card_id: 103101,
        skill_id: 100311,
        level_5: 3,
    },
    InherentSkill {
        card_id: 103102,
        skill_id: 110311,
        level_5: 3,
    },
    InherentSkill {
        card_id: 103103,
        skill_id: 120311,
        level_5: 3,
    },
    InherentSkill {
        card_id: 103201,
        skill_id: 100321,
        level_5: 3,
    },
    InherentSkill {
        card_id: 103202,
        skill_id: 110321,
        level_5: 3,
    },
    InherentSkill {
        card_id: 103203,
        skill_id: 120321,
        level_5: 3,
    },
    InherentSkill {
        card_id: 103301,
        skill_id: 100331,
        level_5: 3,
    },
    InherentSkill {
        card_id: 103302,
        skill_id: 110331,
        level_5: 3,
    },
    InherentSkill {
        card_id: 103401,
        skill_id: 100341,
        level_5: 3,
    },
    InherentSkill {
        card_id: 103402,
        skill_id: 110341,
        level_5: 3,
    },
    InherentSkill {
        card_id: 103501,
        skill_id: 100351,
        level_5: 3,
    },
    InherentSkill {
        card_id: 103502,
        skill_id: 110351,
        level_5: 3,
    },
    InherentSkill {
        card_id: 103503,
        skill_id: 120351,
        level_5: 3,
    },
    InherentSkill {
        card_id: 103601,
        skill_id: 100361,
        level_5: 3,
    },
    InherentSkill {
        card_id: 103602,
        skill_id: 110361,
        level_5: 3,
    },
    InherentSkill {
        card_id: 103701,
        skill_id: 100371,
        level_5: 3,
    },
    InherentSkill {
        card_id: 103702,
        skill_id: 110371,
        level_5: 3,
    },
    InherentSkill {
        card_id: 103703,
        skill_id: 120371,
        level_5: 3,
    },
    InherentSkill {
        card_id: 103801,
        skill_id: 100381,
        level_5: 3,
    },
    InherentSkill {
        card_id: 103802,
        skill_id: 110381,
        level_5: 3,
    },
    InherentSkill {
        card_id: 103901,
        skill_id: 100391,
        level_5: 3,
    },
    InherentSkill {
        card_id: 103902,
        skill_id: 110391,
        level_5: 3,
    },
    InherentSkill {
        card_id: 104001,
        skill_id: 100401,
        level_5: 3,
    },
    InherentSkill {
        card_id: 104002,
        skill_id: 110401,
        level_5: 3,
    },
    InherentSkill {
        card_id: 104003,
        skill_id: 120401,
        level_5: 3,
    },
    InherentSkill {
        card_id: 104101,
        skill_id: 100411,
        level_5: 3,
    },
    InherentSkill {
        card_id: 104102,
        skill_id: 110411,
        level_5: 3,
    },
    InherentSkill {
        card_id: 104103,
        skill_id: 120411,
        level_5: 3,
    },
    InherentSkill {
        card_id: 104201,
        skill_id: 100421,
        level_5: 3,
    },
    InherentSkill {
        card_id: 104202,
        skill_id: 110421,
        level_5: 3,
    },
    InherentSkill {
        card_id: 104301,
        skill_id: 100431,
        level_5: 3,
    },
    InherentSkill {
        card_id: 104302,
        skill_id: 110431,
        level_5: 3,
    },
    InherentSkill {
        card_id: 104401,
        skill_id: 100441,
        level_5: 3,
    },
    InherentSkill {
        card_id: 104402,
        skill_id: 110441,
        level_5: 3,
    },
    InherentSkill {
        card_id: 104501,
        skill_id: 100451,
        level_5: 3,
    },
    InherentSkill {
        card_id: 104502,
        skill_id: 110451,
        level_5: 3,
    },
    InherentSkill {
        card_id: 104503,
        skill_id: 120451,
        level_5: 3,
    },
    InherentSkill {
        card_id: 104601,
        skill_id: 100461,
        level_5: 3,
    },
    InherentSkill {
        card_id: 104602,
        skill_id: 110461,
        level_5: 3,
    },
    InherentSkill {
        card_id: 104603,
        skill_id: 120461,
        level_5: 3,
    },
    InherentSkill {
        card_id: 104701,
        skill_id: 100471,
        level_5: 3,
    },
    InherentSkill {
        card_id: 104702,
        skill_id: 110471,
        level_5: 3,
    },
    InherentSkill {
        card_id: 104801,
        skill_id: 100481,
        level_5: 3,
    },
    InherentSkill {
        card_id: 104802,
        skill_id: 110481,
        level_5: 3,
    },
    InherentSkill {
        card_id: 104803,
        skill_id: 120481,
        level_5: 3,
    },
    InherentSkill {
        card_id: 104901,
        skill_id: 100491,
        level_5: 3,
    },
    InherentSkill {
        card_id: 104902,
        skill_id: 110491,
        level_5: 3,
    },
    InherentSkill {
        card_id: 105001,
        skill_id: 100501,
        level_5: 3,
    },
    InherentSkill {
        card_id: 105002,
        skill_id: 110501,
        level_5: 3,
    },
    InherentSkill {
        card_id: 105003,
        skill_id: 120501,
        level_5: 3,
    },
    InherentSkill {
        card_id: 105101,
        skill_id: 100511,
        level_5: 3,
    },
    InherentSkill {
        card_id: 105102,
        skill_id: 110511,
        level_5: 3,
    },
    InherentSkill {
        card_id: 105201,
        skill_id: 100521,
        level_5: 3,
    },
    InherentSkill {
        card_id: 105202,
        skill_id: 110521,
        level_5: 3,
    },
    InherentSkill {
        card_id: 105301,
        skill_id: 100531,
        level_5: 3,
    },
    InherentSkill {
        card_id: 105302,
        skill_id: 110531,
        level_5: 3,
    },
    InherentSkill {
        card_id: 105401,
        skill_id: 100541,
        level_5: 3,
    },
    InherentSkill {
        card_id: 105501,
        skill_id: 100551,
        level_5: 3,
    },
    InherentSkill {
        card_id: 105502,
        skill_id: 110551,
        level_5: 3,
    },
    InherentSkill {
        card_id: 105601,
        skill_id: 100561,
        level_5: 3,
    },
    InherentSkill {
        card_id: 105602,
        skill_id: 110561,
        level_5: 3,
    },
    InherentSkill {
        card_id: 105701,
        skill_id: 100571,
        level_5: 3,
    },
    InherentSkill {
        card_id: 105702,
        skill_id: 110571,
        level_5: 3,
    },
    InherentSkill {
        card_id: 105801,
        skill_id: 100581,
        level_5: 3,
    },
    InherentSkill {
        card_id: 105802,
        skill_id: 110581,
        level_5: 3,
    },
    InherentSkill {
        card_id: 105901,
        skill_id: 100591,
        level_5: 3,
    },
    InherentSkill {
        card_id: 105902,
        skill_id: 110591,
        level_5: 3,
    },
    InherentSkill {
        card_id: 106001,
        skill_id: 100601,
        level_5: 3,
    },
    InherentSkill {
        card_id: 106002,
        skill_id: 110601,
        level_5: 3,
    },
    InherentSkill {
        card_id: 106003,
        skill_id: 120601,
        level_5: 3,
    },
    InherentSkill {
        card_id: 106101,
        skill_id: 100611,
        level_5: 3,
    },
    InherentSkill {
        card_id: 106102,
        skill_id: 110611,
        level_5: 3,
    },
    InherentSkill {
        card_id: 106103,
        skill_id: 120611,
        level_5: 3,
    },
    InherentSkill {
        card_id: 106201,
        skill_id: 100621,
        level_5: 3,
    },
    InherentSkill {
        card_id: 106202,
        skill_id: 110621,
        level_5: 3,
    },
    InherentSkill {
        card_id: 106301,
        skill_id: 100631,
        level_5: 3,
    },
    InherentSkill {
        card_id: 106302,
        skill_id: 110631,
        level_5: 3,
    },
    InherentSkill {
        card_id: 106401,
        skill_id: 100641,
        level_5: 3,
    },
    InherentSkill {
        card_id: 106402,
        skill_id: 110641,
        level_5: 3,
    },
    InherentSkill {
        card_id: 106501,
        skill_id: 100651,
        level_5: 3,
    },
    InherentSkill {
        card_id: 106502,
        skill_id: 110651,
        level_5: 3,
    },
    InherentSkill {
        card_id: 106601,
        skill_id: 100661,
        level_5: 3,
    },
    InherentSkill {
        card_id: 106701,
        skill_id: 100671,
        level_5: 3,
    },
    InherentSkill {
        card_id: 106702,
        skill_id: 110671,
        level_5: 3,
    },
    InherentSkill {
        card_id: 106703,
        skill_id: 120671,
        level_5: 3,
    },
    InherentSkill {
        card_id: 106801,
        skill_id: 100681,
        level_5: 3,
    },
    InherentSkill {
        card_id: 106802,
        skill_id: 110681,
        level_5: 3,
    },
    InherentSkill {
        card_id: 106803,
        skill_id: 120681,
        level_5: 3,
    },
    InherentSkill {
        card_id: 106901,
        skill_id: 100691,
        level_5: 3,
    },
    InherentSkill {
        card_id: 106902,
        skill_id: 110691,
        level_5: 3,
    },
    InherentSkill {
        card_id: 107001,
        skill_id: 100701,
        level_5: 3,
    },
    InherentSkill {
        card_id: 107002,
        skill_id: 110701,
        level_5: 3,
    },
    InherentSkill {
        card_id: 107101,
        skill_id: 100711,
        level_5: 3,
    },
    InherentSkill {
        card_id: 107102,
        skill_id: 110711,
        level_5: 3,
    },
    InherentSkill {
        card_id: 107201,
        skill_id: 100721,
        level_5: 3,
    },
    InherentSkill {
        card_id: 107202,
        skill_id: 110721,
        level_5: 3,
    },
    InherentSkill {
        card_id: 107301,
        skill_id: 100731,
        level_5: 3,
    },
    InherentSkill {
        card_id: 107401,
        skill_id: 100741,
        level_5: 3,
    },
    InherentSkill {
        card_id: 107402,
        skill_id: 110741,
        level_5: 3,
    },
    InherentSkill {
        card_id: 107403,
        skill_id: 120741,
        level_5: 3,
    },
    InherentSkill {
        card_id: 107501,
        skill_id: 100751,
        level_5: 3,
    },
    InherentSkill {
        card_id: 107601,
        skill_id: 100761,
        level_5: 3,
    },
    InherentSkill {
        card_id: 107602,
        skill_id: 110761,
        level_5: 3,
    },
    InherentSkill {
        card_id: 107701,
        skill_id: 100771,
        level_5: 3,
    },
    InherentSkill {
        card_id: 107702,
        skill_id: 110771,
        level_5: 3,
    },
    InherentSkill {
        card_id: 107703,
        skill_id: 120771,
        level_5: 3,
    },
    InherentSkill {
        card_id: 107801,
        skill_id: 100781,
        level_5: 3,
    },
    InherentSkill {
        card_id: 107802,
        skill_id: 110781,
        level_5: 3,
    },
    InherentSkill {
        card_id: 107901,
        skill_id: 100791,
        level_5: 3,
    },
    InherentSkill {
        card_id: 108001,
        skill_id: 100801,
        level_5: 3,
    },
    InherentSkill {
        card_id: 108002,
        skill_id: 110801,
        level_5: 3,
    },
    InherentSkill {
        card_id: 108101,
        skill_id: 100811,
        level_5: 3,
    },
    InherentSkill {
        card_id: 108201,
        skill_id: 100821,
        level_5: 3,
    },
    InherentSkill {
        card_id: 108202,
        skill_id: 110821,
        level_5: 3,
    },
    InherentSkill {
        card_id: 108301,
        skill_id: 100831,
        level_5: 3,
    },
    InherentSkill {
        card_id: 108302,
        skill_id: 110831,
        level_5: 3,
    },
    InherentSkill {
        card_id: 108401,
        skill_id: 100841,
        level_5: 3,
    },
    InherentSkill {
        card_id: 108402,
        skill_id: 110841,
        level_5: 3,
    },
    InherentSkill {
        card_id: 108501,
        skill_id: 100851,
        level_5: 3,
    },
    InherentSkill {
        card_id: 108502,
        skill_id: 110851,
        level_5: 3,
    },
    InherentSkill {
        card_id: 108601,
        skill_id: 100861,
        level_5: 3,
    },
    InherentSkill {
        card_id: 108602,
        skill_id: 110861,
        level_5: 3,
    },
    InherentSkill {
        card_id: 108701,
        skill_id: 100871,
        level_5: 3,
    },
    InherentSkill {
        card_id: 108702,
        skill_id: 110871,
        level_5: 3,
    },
    InherentSkill {
        card_id: 108801,
        skill_id: 100881,
        level_5: 3,
    },
    InherentSkill {
        card_id: 108802,
        skill_id: 110881,
        level_5: 3,
    },
    InherentSkill {
        card_id: 108901,
        skill_id: 100891,
        level_5: 3,
    },
    InherentSkill {
        card_id: 108902,
        skill_id: 110891,
        level_5: 3,
    },
    InherentSkill {
        card_id: 109001,
        skill_id: 100901,
        level_5: 3,
    },
    InherentSkill {
        card_id: 109101,
        skill_id: 100911,
        level_5: 3,
    },
    InherentSkill {
        card_id: 109102,
        skill_id: 110911,
        level_5: 3,
    },
    InherentSkill {
        card_id: 109201,
        skill_id: 100921,
        level_5: 3,
    },
    InherentSkill {
        card_id: 109301,
        skill_id: 100931,
        level_5: 3,
    },
    InherentSkill {
        card_id: 109302,
        skill_id: 110931,
        level_5: 3,
    },
    InherentSkill {
        card_id: 109401,
        skill_id: 100941,
        level_5: 3,
    },
    InherentSkill {
        card_id: 109402,
        skill_id: 110941,
        level_5: 3,
    },
    InherentSkill {
        card_id: 109501,
        skill_id: 100951,
        level_5: 3,
    },
    InherentSkill {
        card_id: 109601,
        skill_id: 100961,
        level_5: 3,
    },
    InherentSkill {
        card_id: 109701,
        skill_id: 100971,
        level_5: 3,
    },
    InherentSkill {
        card_id: 109801,
        skill_id: 100981,
        level_5: 3,
    },
    InherentSkill {
        card_id: 109802,
        skill_id: 110981,
        level_5: 3,
    },
    InherentSkill {
        card_id: 109901,
        skill_id: 100991,
        level_5: 3,
    },
    InherentSkill {
        card_id: 109902,
        skill_id: 110991,
        level_5: 3,
    },
    InherentSkill {
        card_id: 110001,
        skill_id: 101001,
        level_5: 3,
    },
    InherentSkill {
        card_id: 110002,
        skill_id: 111001,
        level_5: 3,
    },
    InherentSkill {
        card_id: 110201,
        skill_id: 101021,
        level_5: 3,
    },
    InherentSkill {
        card_id: 110202,
        skill_id: 111021,
        level_5: 3,
    },
    InherentSkill {
        card_id: 110301,
        skill_id: 101031,
        level_5: 3,
    },
    InherentSkill {
        card_id: 110401,
        skill_id: 101041,
        level_5: 3,
    },
    InherentSkill {
        card_id: 110402,
        skill_id: 111041,
        level_5: 3,
    },
    InherentSkill {
        card_id: 110501,
        skill_id: 101051,
        level_5: 3,
    },
    InherentSkill {
        card_id: 110502,
        skill_id: 111051,
        level_5: 3,
    },
    InherentSkill {
        card_id: 110601,
        skill_id: 101061,
        level_5: 3,
    },
    InherentSkill {
        card_id: 110602,
        skill_id: 111061,
        level_5: 3,
    },
    InherentSkill {
        card_id: 110701,
        skill_id: 101071,
        level_5: 3,
    },
    InherentSkill {
        card_id: 110702,
        skill_id: 111071,
        level_5: 3,
    },
    InherentSkill {
        card_id: 110801,
        skill_id: 101081,
        level_5: 3,
    },
    InherentSkill {
        card_id: 110802,
        skill_id: 111081,
        level_5: 3,
    },
    InherentSkill {
        card_id: 110901,
        skill_id: 101091,
        level_5: 3,
    },
    InherentSkill {
        card_id: 110902,
        skill_id: 111091,
        level_5: 3,
    },
    InherentSkill {
        card_id: 111001,
        skill_id: 101101,
        level_5: 3,
    },
    InherentSkill {
        card_id: 111002,
        skill_id: 111101,
        level_5: 3,
    },
    InherentSkill {
        card_id: 111101,
        skill_id: 101111,
        level_5: 3,
    },
    InherentSkill {
        card_id: 111102,
        skill_id: 111111,
        level_5: 3,
    },
    InherentSkill {
        card_id: 111201,
        skill_id: 101121,
        level_5: 3,
    },
    InherentSkill {
        card_id: 111301,
        skill_id: 101131,
        level_5: 3,
    },
    InherentSkill {
        card_id: 111302,
        skill_id: 111131,
        level_5: 3,
    },
    InherentSkill {
        card_id: 111401,
        skill_id: 101141,
        level_5: 3,
    },
    InherentSkill {
        card_id: 111501,
        skill_id: 101151,
        level_5: 3,
    },
    InherentSkill {
        card_id: 111601,
        skill_id: 101161,
        level_5: 3,
    },
    InherentSkill {
        card_id: 111602,
        skill_id: 111161,
        level_5: 3,
    },
    InherentSkill {
        card_id: 111701,
        skill_id: 101171,
        level_5: 3,
    },
    InherentSkill {
        card_id: 111801,
        skill_id: 101181,
        level_5: 3,
    },
    InherentSkill {
        card_id: 111901,
        skill_id: 101191,
        level_5: 3,
    },
    InherentSkill {
        card_id: 111902,
        skill_id: 111191,
        level_5: 3,
    },
    InherentSkill {
        card_id: 112001,
        skill_id: 101201,
        level_5: 3,
    },
    InherentSkill {
        card_id: 112101,
        skill_id: 101211,
        level_5: 3,
    },
    InherentSkill {
        card_id: 112102,
        skill_id: 111211,
        level_5: 3,
    },
    InherentSkill {
        card_id: 112401,
        skill_id: 101241,
        level_5: 3,
    },
    InherentSkill {
        card_id: 112402,
        skill_id: 111241,
        level_5: 3,
    },
    InherentSkill {
        card_id: 112701,
        skill_id: 101271,
        level_5: 3,
    },
    InherentSkill {
        card_id: 112702,
        skill_id: 111271,
        level_5: 3,
    },
    InherentSkill {
        card_id: 112901,
        skill_id: 101291,
        level_5: 3,
    },
    InherentSkill {
        card_id: 113001,
        skill_id: 101301,
        level_5: 3,
    },
    InherentSkill {
        card_id: 113101,
        skill_id: 101311,
        level_5: 3,
    },
    InherentSkill {
        card_id: 113201,
        skill_id: 101321,
        level_5: 3,
    },
    InherentSkill {
        card_id: 113202,
        skill_id: 111321,
        level_5: 3,
    },
    InherentSkill {
        card_id: 113301,
        skill_id: 101331,
        level_5: 3,
    },
    InherentSkill {
        card_id: 113401,
        skill_id: 101341,
        level_5: 3,
    },
    InherentSkill {
        card_id: 113501,
        skill_id: 101351,
        level_5: 3,
    },
    InherentSkill {
        card_id: 113601,
        skill_id: 101361,
        level_5: 3,
    },
    InherentSkill {
        card_id: 113701,
        skill_id: 101371,
        level_5: 3,
    },
    InherentSkill {
        card_id: 114101,
        skill_id: 101411,
        level_5: 3,
    },
    InherentSkill {
        card_id: 114301,
        skill_id: 101431,
        level_5: 3,
    },
    InherentSkill {
        card_id: 114401,
        skill_id: 101441,
        level_5: 3,
    },
    InherentSkill {
        card_id: 114501,
        skill_id: 101451,
        level_5: 3,
    },
    InherentSkill {
        card_id: 114901,
        skill_id: 101491,
        level_5: 3,
    },
];

/// 查询育成卡固有技能（`rarity` 为 3..=5）。
pub fn inherent_skill(card_id: u32, rarity: u8) -> Option<(u32, i32)> {
    let idx = INHERENT_SKILLS
        .binary_search_by_key(&card_id, |s| s.card_id)
        .ok()?;
    let item = &INHERENT_SKILLS[idx];
    let level = (i32::from(item.level_5) - (5 - i32::from(rarity.clamp(3, 5)))).max(1);
    Some((item.skill_id, level))
}
