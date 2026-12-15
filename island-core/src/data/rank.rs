//! CDN `single_mode_rank`（298 档评价等级区间）与等级名映射。
//!
//! 数据由 Android CDN `master.mdb` 的 `single_mode_rank` 全量导出（id / min_value / max_value），
//! 等级名按 `text_data` cat=415 的 G..US 基准名 + 每阶 1..9（UG1..US9），更高阶按 UmaTools 核对表
//! 的 LG/LF/LE/LD/LC/LB/LA/LS 子阶规则生成；按分数落在哪个区间返回对应等级。

/// 一条评价等级区间。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RankRange {
    /// 区间下界（含）。
    pub min: i32,
    /// 区间上界（含）。
    pub max: i32,
    /// 等级名（如 `UG`、`US`、`US1`）。
    pub name: &'static str,
}

/// 评价等级区间表（按 `min` 升序，共 298 档）。
pub const RANK_RANGES: [RankRange; 298] = [
    RankRange {
        min: 0,
        max: 299,
        name: "G",
    },
    RankRange {
        min: 300,
        max: 599,
        name: "G+",
    },
    RankRange {
        min: 600,
        max: 899,
        name: "F",
    },
    RankRange {
        min: 900,
        max: 1299,
        name: "F+",
    },
    RankRange {
        min: 1300,
        max: 1799,
        name: "E",
    },
    RankRange {
        min: 1800,
        max: 2299,
        name: "E+",
    },
    RankRange {
        min: 2300,
        max: 2899,
        name: "D",
    },
    RankRange {
        min: 2900,
        max: 3499,
        name: "D+",
    },
    RankRange {
        min: 3500,
        max: 4899,
        name: "C",
    },
    RankRange {
        min: 4900,
        max: 6499,
        name: "C+",
    },
    RankRange {
        min: 6500,
        max: 8199,
        name: "B",
    },
    RankRange {
        min: 8200,
        max: 9999,
        name: "B+",
    },
    RankRange {
        min: 10000,
        max: 12099,
        name: "A",
    },
    RankRange {
        min: 12100,
        max: 14499,
        name: "A+",
    },
    RankRange {
        min: 14500,
        max: 15899,
        name: "S",
    },
    RankRange {
        min: 15900,
        max: 17499,
        name: "S+",
    },
    RankRange {
        min: 17500,
        max: 19199,
        name: "SS",
    },
    RankRange {
        min: 19200,
        max: 19599,
        name: "SS+",
    },
    RankRange {
        min: 19600,
        max: 19999,
        name: "UG",
    },
    RankRange {
        min: 20000,
        max: 20399,
        name: "UG1",
    },
    RankRange {
        min: 20400,
        max: 20799,
        name: "UG2",
    },
    RankRange {
        min: 20800,
        max: 21199,
        name: "UG3",
    },
    RankRange {
        min: 21200,
        max: 21599,
        name: "UG4",
    },
    RankRange {
        min: 21600,
        max: 22099,
        name: "UG5",
    },
    RankRange {
        min: 22100,
        max: 22499,
        name: "UG6",
    },
    RankRange {
        min: 22500,
        max: 22999,
        name: "UG7",
    },
    RankRange {
        min: 23000,
        max: 23399,
        name: "UG8",
    },
    RankRange {
        min: 23400,
        max: 23899,
        name: "UG9",
    },
    RankRange {
        min: 23900,
        max: 24299,
        name: "UF",
    },
    RankRange {
        min: 24300,
        max: 24799,
        name: "UF1",
    },
    RankRange {
        min: 24800,
        max: 25299,
        name: "UF2",
    },
    RankRange {
        min: 25300,
        max: 25799,
        name: "UF3",
    },
    RankRange {
        min: 25800,
        max: 26299,
        name: "UF4",
    },
    RankRange {
        min: 26300,
        max: 26799,
        name: "UF5",
    },
    RankRange {
        min: 26800,
        max: 27299,
        name: "UF6",
    },
    RankRange {
        min: 27300,
        max: 27799,
        name: "UF7",
    },
    RankRange {
        min: 27800,
        max: 28299,
        name: "UF8",
    },
    RankRange {
        min: 28300,
        max: 28799,
        name: "UF9",
    },
    RankRange {
        min: 28800,
        max: 29399,
        name: "UE",
    },
    RankRange {
        min: 29400,
        max: 29899,
        name: "UE1",
    },
    RankRange {
        min: 29900,
        max: 30399,
        name: "UE2",
    },
    RankRange {
        min: 30400,
        max: 30999,
        name: "UE3",
    },
    RankRange {
        min: 31000,
        max: 31499,
        name: "UE4",
    },
    RankRange {
        min: 31500,
        max: 32099,
        name: "UE5",
    },
    RankRange {
        min: 32100,
        max: 32699,
        name: "UE6",
    },
    RankRange {
        min: 32700,
        max: 33199,
        name: "UE7",
    },
    RankRange {
        min: 33200,
        max: 33799,
        name: "UE8",
    },
    RankRange {
        min: 33800,
        max: 34399,
        name: "UE9",
    },
    RankRange {
        min: 34400,
        max: 34999,
        name: "UD",
    },
    RankRange {
        min: 35000,
        max: 35599,
        name: "UD1",
    },
    RankRange {
        min: 35600,
        max: 36199,
        name: "UD2",
    },
    RankRange {
        min: 36200,
        max: 36799,
        name: "UD3",
    },
    RankRange {
        min: 36800,
        max: 37499,
        name: "UD4",
    },
    RankRange {
        min: 37500,
        max: 38099,
        name: "UD5",
    },
    RankRange {
        min: 38100,
        max: 38699,
        name: "UD6",
    },
    RankRange {
        min: 38700,
        max: 39399,
        name: "UD7",
    },
    RankRange {
        min: 39400,
        max: 39999,
        name: "UD8",
    },
    RankRange {
        min: 40000,
        max: 40699,
        name: "UD9",
    },
    RankRange {
        min: 40700,
        max: 41299,
        name: "UC",
    },
    RankRange {
        min: 41300,
        max: 41999,
        name: "UC1",
    },
    RankRange {
        min: 42000,
        max: 42699,
        name: "UC2",
    },
    RankRange {
        min: 42700,
        max: 43399,
        name: "UC3",
    },
    RankRange {
        min: 43400,
        max: 43999,
        name: "UC4",
    },
    RankRange {
        min: 44000,
        max: 44699,
        name: "UC5",
    },
    RankRange {
        min: 44700,
        max: 45399,
        name: "UC6",
    },
    RankRange {
        min: 45400,
        max: 46199,
        name: "UC7",
    },
    RankRange {
        min: 46200,
        max: 46899,
        name: "UC8",
    },
    RankRange {
        min: 46900,
        max: 47599,
        name: "UC9",
    },
    RankRange {
        min: 47600,
        max: 48299,
        name: "UB",
    },
    RankRange {
        min: 48300,
        max: 48999,
        name: "UB1",
    },
    RankRange {
        min: 49000,
        max: 49799,
        name: "UB2",
    },
    RankRange {
        min: 49800,
        max: 50499,
        name: "UB3",
    },
    RankRange {
        min: 50500,
        max: 51299,
        name: "UB4",
    },
    RankRange {
        min: 51300,
        max: 51999,
        name: "UB5",
    },
    RankRange {
        min: 52000,
        max: 52799,
        name: "UB6",
    },
    RankRange {
        min: 52800,
        max: 53599,
        name: "UB7",
    },
    RankRange {
        min: 53600,
        max: 54399,
        name: "UB8",
    },
    RankRange {
        min: 54400,
        max: 55199,
        name: "UB9",
    },
    RankRange {
        min: 55200,
        max: 55899,
        name: "UA",
    },
    RankRange {
        min: 55900,
        max: 56699,
        name: "UA1",
    },
    RankRange {
        min: 56700,
        max: 57499,
        name: "UA2",
    },
    RankRange {
        min: 57500,
        max: 58399,
        name: "UA3",
    },
    RankRange {
        min: 58400,
        max: 59199,
        name: "UA4",
    },
    RankRange {
        min: 59200,
        max: 59999,
        name: "UA5",
    },
    RankRange {
        min: 60000,
        max: 60799,
        name: "UA6",
    },
    RankRange {
        min: 60800,
        max: 61699,
        name: "UA7",
    },
    RankRange {
        min: 61700,
        max: 62499,
        name: "UA8",
    },
    RankRange {
        min: 62500,
        max: 63399,
        name: "UA9",
    },
    RankRange {
        min: 63400,
        max: 64199,
        name: "US",
    },
    RankRange {
        min: 64200,
        max: 65099,
        name: "US1",
    },
    RankRange {
        min: 65100,
        max: 66399,
        name: "US2",
    },
    RankRange {
        min: 66400,
        max: 67699,
        name: "US3",
    },
    RankRange {
        min: 67700,
        max: 68999,
        name: "US4",
    },
    RankRange {
        min: 69000,
        max: 70299,
        name: "US5",
    },
    RankRange {
        min: 70300,
        max: 71599,
        name: "US6",
    },
    RankRange {
        min: 71600,
        max: 72899,
        name: "US7",
    },
    RankRange {
        min: 72900,
        max: 74399,
        name: "US8",
    },
    RankRange {
        min: 74400,
        max: 75999,
        name: "US9",
    },
    RankRange {
        min: 76000,
        max: 76599,
        name: "LG",
    },
    RankRange {
        min: 76600,
        max: 77199,
        name: "LG1",
    },
    RankRange {
        min: 77200,
        max: 77799,
        name: "LG2",
    },
    RankRange {
        min: 77800,
        max: 78499,
        name: "LG3",
    },
    RankRange {
        min: 78500,
        max: 79099,
        name: "LG4",
    },
    RankRange {
        min: 79100,
        max: 79699,
        name: "LG5",
    },
    RankRange {
        min: 79700,
        max: 80399,
        name: "LG6",
    },
    RankRange {
        min: 80400,
        max: 80999,
        name: "LG7",
    },
    RankRange {
        min: 81000,
        max: 81699,
        name: "LG8",
    },
    RankRange {
        min: 81700,
        max: 82299,
        name: "LG9",
    },
    RankRange {
        min: 82300,
        max: 82999,
        name: "LG10",
    },
    RankRange {
        min: 83000,
        max: 83599,
        name: "LG11",
    },
    RankRange {
        min: 83600,
        max: 84299,
        name: "LG12",
    },
    RankRange {
        min: 84300,
        max: 84899,
        name: "LG13",
    },
    RankRange {
        min: 84900,
        max: 85599,
        name: "LG14",
    },
    RankRange {
        min: 85600,
        max: 86199,
        name: "LG15",
    },
    RankRange {
        min: 86200,
        max: 86699,
        name: "LG16",
    },
    RankRange {
        min: 86700,
        max: 87299,
        name: "LG17",
    },
    RankRange {
        min: 87300,
        max: 87899,
        name: "LG18",
    },
    RankRange {
        min: 87900,
        max: 88499,
        name: "LG19",
    },
    RankRange {
        min: 88500,
        max: 89099,
        name: "LG20",
    },
    RankRange {
        min: 89100,
        max: 89699,
        name: "LG21",
    },
    RankRange {
        min: 89700,
        max: 90299,
        name: "LG22",
    },
    RankRange {
        min: 90300,
        max: 90899,
        name: "LG23",
    },
    RankRange {
        min: 90900,
        max: 91399,
        name: "LG24",
    },
    RankRange {
        min: 91400,
        max: 91999,
        name: "LF",
    },
    RankRange {
        min: 92000,
        max: 92599,
        name: "LF1",
    },
    RankRange {
        min: 92600,
        max: 93199,
        name: "LF2",
    },
    RankRange {
        min: 93200,
        max: 93799,
        name: "LF3",
    },
    RankRange {
        min: 93800,
        max: 94399,
        name: "LF4",
    },
    RankRange {
        min: 94400,
        max: 94999,
        name: "LF5",
    },
    RankRange {
        min: 95000,
        max: 95599,
        name: "LF6",
    },
    RankRange {
        min: 95600,
        max: 96299,
        name: "LF7",
    },
    RankRange {
        min: 96300,
        max: 96899,
        name: "LF8",
    },
    RankRange {
        min: 96900,
        max: 97499,
        name: "LF9",
    },
    RankRange {
        min: 97500,
        max: 97999,
        name: "LF10",
    },
    RankRange {
        min: 98000,
        max: 98499,
        name: "LF11",
    },
    RankRange {
        min: 98500,
        max: 98999,
        name: "LF12",
    },
    RankRange {
        min: 99000,
        max: 99599,
        name: "LF13",
    },
    RankRange {
        min: 99600,
        max: 100099,
        name: "LF14",
    },
    RankRange {
        min: 100100,
        max: 100599,
        name: "LF15",
    },
    RankRange {
        min: 100600,
        max: 101099,
        name: "LF16",
    },
    RankRange {
        min: 101100,
        max: 101699,
        name: "LF17",
    },
    RankRange {
        min: 101700,
        max: 102199,
        name: "LF18",
    },
    RankRange {
        min: 102200,
        max: 102699,
        name: "LF19",
    },
    RankRange {
        min: 102700,
        max: 103199,
        name: "LF20",
    },
    RankRange {
        min: 103200,
        max: 103799,
        name: "LF21",
    },
    RankRange {
        min: 103800,
        max: 104299,
        name: "LF22",
    },
    RankRange {
        min: 104300,
        max: 104799,
        name: "LF23",
    },
    RankRange {
        min: 104800,
        max: 105399,
        name: "LF24",
    },
    RankRange {
        min: 105400,
        max: 105899,
        name: "LE",
    },
    RankRange {
        min: 105900,
        max: 106399,
        name: "LE1",
    },
    RankRange {
        min: 106400,
        max: 106899,
        name: "LE2",
    },
    RankRange {
        min: 106900,
        max: 107499,
        name: "LE3",
    },
    RankRange {
        min: 107500,
        max: 107999,
        name: "LE4",
    },
    RankRange {
        min: 108000,
        max: 108499,
        name: "LE5",
    },
    RankRange {
        min: 108500,
        max: 109099,
        name: "LE6",
    },
    RankRange {
        min: 109100,
        max: 109599,
        name: "LE7",
    },
    RankRange {
        min: 109600,
        max: 110099,
        name: "LE8",
    },
    RankRange {
        min: 110100,
        max: 110699,
        name: "LE9",
    },
    RankRange {
        min: 110700,
        max: 111199,
        name: "LE10",
    },
    RankRange {
        min: 111200,
        max: 111799,
        name: "LE11",
    },
    RankRange {
        min: 111800,
        max: 112299,
        name: "LE12",
    },
    RankRange {
        min: 112300,
        max: 112799,
        name: "LE13",
    },
    RankRange {
        min: 112800,
        max: 113399,
        name: "LE14",
    },
    RankRange {
        min: 113400,
        max: 113899,
        name: "LE15",
    },
    RankRange {
        min: 113900,
        max: 114399,
        name: "LE16",
    },
    RankRange {
        min: 114400,
        max: 114999,
        name: "LE17",
    },
    RankRange {
        min: 115000,
        max: 115499,
        name: "LE18",
    },
    RankRange {
        min: 115500,
        max: 116099,
        name: "LE19",
    },
    RankRange {
        min: 116100,
        max: 116599,
        name: "LE20",
    },
    RankRange {
        min: 116600,
        max: 117099,
        name: "LE21",
    },
    RankRange {
        min: 117100,
        max: 117699,
        name: "LE22",
    },
    RankRange {
        min: 117700,
        max: 118199,
        name: "LE23",
    },
    RankRange {
        min: 118200,
        max: 118799,
        name: "LE24",
    },
    RankRange {
        min: 118800,
        max: 119299,
        name: "LD",
    },
    RankRange {
        min: 119300,
        max: 119899,
        name: "LD1",
    },
    RankRange {
        min: 119900,
        max: 120399,
        name: "LD2",
    },
    RankRange {
        min: 120400,
        max: 120999,
        name: "LD3",
    },
    RankRange {
        min: 121000,
        max: 121499,
        name: "LD4",
    },
    RankRange {
        min: 121500,
        max: 121999,
        name: "LD5",
    },
    RankRange {
        min: 122000,
        max: 122599,
        name: "LD6",
    },
    RankRange {
        min: 122600,
        max: 123099,
        name: "LD7",
    },
    RankRange {
        min: 123100,
        max: 123699,
        name: "LD8",
    },
    RankRange {
        min: 123700,
        max: 124199,
        name: "LD9",
    },
    RankRange {
        min: 124200,
        max: 124799,
        name: "LD10",
    },
    RankRange {
        min: 124800,
        max: 125299,
        name: "LD11",
    },
    RankRange {
        min: 125300,
        max: 125899,
        name: "LD12",
    },
    RankRange {
        min: 125900,
        max: 126399,
        name: "LD13",
    },
    RankRange {
        min: 126400,
        max: 126999,
        name: "LD14",
    },
    RankRange {
        min: 127000,
        max: 127499,
        name: "LD15",
    },
    RankRange {
        min: 127500,
        max: 128099,
        name: "LD16",
    },
    RankRange {
        min: 128100,
        max: 128699,
        name: "LD17",
    },
    RankRange {
        min: 128700,
        max: 129199,
        name: "LD18",
    },
    RankRange {
        min: 129200,
        max: 129799,
        name: "LD19",
    },
    RankRange {
        min: 129800,
        max: 130299,
        name: "LD20",
    },
    RankRange {
        min: 130300,
        max: 130899,
        name: "LD21",
    },
    RankRange {
        min: 130900,
        max: 131399,
        name: "LD22",
    },
    RankRange {
        min: 131400,
        max: 131999,
        name: "LD23",
    },
    RankRange {
        min: 132000,
        max: 132499,
        name: "LD24",
    },
    RankRange {
        min: 132500,
        max: 133099,
        name: "LC",
    },
    RankRange {
        min: 133100,
        max: 133699,
        name: "LC1",
    },
    RankRange {
        min: 133700,
        max: 134199,
        name: "LC2",
    },
    RankRange {
        min: 134200,
        max: 134799,
        name: "LC3",
    },
    RankRange {
        min: 134800,
        max: 135299,
        name: "LC4",
    },
    RankRange {
        min: 135300,
        max: 135899,
        name: "LC5",
    },
    RankRange {
        min: 135900,
        max: 136499,
        name: "LC6",
    },
    RankRange {
        min: 136500,
        max: 136999,
        name: "LC7",
    },
    RankRange {
        min: 137000,
        max: 137599,
        name: "LC8",
    },
    RankRange {
        min: 137600,
        max: 138099,
        name: "LC9",
    },
    RankRange {
        min: 138100,
        max: 138699,
        name: "LC10",
    },
    RankRange {
        min: 138700,
        max: 139299,
        name: "LC11",
    },
    RankRange {
        min: 139300,
        max: 139799,
        name: "LC12",
    },
    RankRange {
        min: 139800,
        max: 140399,
        name: "LC13",
    },
    RankRange {
        min: 140400,
        max: 140999,
        name: "LC14",
    },
    RankRange {
        min: 141000,
        max: 141499,
        name: "LC15",
    },
    RankRange {
        min: 141500,
        max: 142099,
        name: "LC16",
    },
    RankRange {
        min: 142100,
        max: 142699,
        name: "LC17",
    },
    RankRange {
        min: 142700,
        max: 143199,
        name: "LC18",
    },
    RankRange {
        min: 143200,
        max: 143799,
        name: "LC19",
    },
    RankRange {
        min: 143800,
        max: 144399,
        name: "LC20",
    },
    RankRange {
        min: 144400,
        max: 144899,
        name: "LC21",
    },
    RankRange {
        min: 144900,
        max: 145499,
        name: "LC22",
    },
    RankRange {
        min: 145500,
        max: 146099,
        name: "LC23",
    },
    RankRange {
        min: 146100,
        max: 146599,
        name: "LC24",
    },
    RankRange {
        min: 146600,
        max: 147199,
        name: "LB",
    },
    RankRange {
        min: 147200,
        max: 147799,
        name: "LB1",
    },
    RankRange {
        min: 147800,
        max: 148399,
        name: "LB2",
    },
    RankRange {
        min: 148400,
        max: 148899,
        name: "LB3",
    },
    RankRange {
        min: 148900,
        max: 149499,
        name: "LB4",
    },
    RankRange {
        min: 149500,
        max: 150099,
        name: "LB5",
    },
    RankRange {
        min: 150100,
        max: 150699,
        name: "LB6",
    },
    RankRange {
        min: 150700,
        max: 151199,
        name: "LB7",
    },
    RankRange {
        min: 151200,
        max: 151799,
        name: "LB8",
    },
    RankRange {
        min: 151800,
        max: 152399,
        name: "LB9",
    },
    RankRange {
        min: 152400,
        max: 152999,
        name: "LB10",
    },
    RankRange {
        min: 153000,
        max: 153499,
        name: "LB11",
    },
    RankRange {
        min: 153500,
        max: 154099,
        name: "LB12",
    },
    RankRange {
        min: 154100,
        max: 154699,
        name: "LB13",
    },
    RankRange {
        min: 154700,
        max: 155299,
        name: "LB14",
    },
    RankRange {
        min: 155300,
        max: 155899,
        name: "LB15",
    },
    RankRange {
        min: 155900,
        max: 156399,
        name: "LB16",
    },
    RankRange {
        min: 156400,
        max: 156999,
        name: "LB17",
    },
    RankRange {
        min: 157000,
        max: 157599,
        name: "LB18",
    },
    RankRange {
        min: 157600,
        max: 158199,
        name: "LB19",
    },
    RankRange {
        min: 158200,
        max: 158799,
        name: "LB20",
    },
    RankRange {
        min: 158800,
        max: 159299,
        name: "LB21",
    },
    RankRange {
        min: 159300,
        max: 159899,
        name: "LB22",
    },
    RankRange {
        min: 159900,
        max: 160499,
        name: "LB23",
    },
    RankRange {
        min: 160500,
        max: 161099,
        name: "LB24",
    },
    RankRange {
        min: 161100,
        max: 161699,
        name: "LA",
    },
    RankRange {
        min: 161700,
        max: 162299,
        name: "LA1",
    },
    RankRange {
        min: 162300,
        max: 162899,
        name: "LA2",
    },
    RankRange {
        min: 162900,
        max: 163399,
        name: "LA3",
    },
    RankRange {
        min: 163400,
        max: 163999,
        name: "LA4",
    },
    RankRange {
        min: 164000,
        max: 164599,
        name: "LA5",
    },
    RankRange {
        min: 164600,
        max: 165199,
        name: "LA6",
    },
    RankRange {
        min: 165200,
        max: 165799,
        name: "LA7",
    },
    RankRange {
        min: 165800,
        max: 166399,
        name: "LA8",
    },
    RankRange {
        min: 166400,
        max: 166999,
        name: "LA9",
    },
    RankRange {
        min: 167000,
        max: 167599,
        name: "LA10",
    },
    RankRange {
        min: 167600,
        max: 168199,
        name: "LA11",
    },
    RankRange {
        min: 168200,
        max: 168699,
        name: "LA12",
    },
    RankRange {
        min: 168700,
        max: 169299,
        name: "LA13",
    },
    RankRange {
        min: 169300,
        max: 169899,
        name: "LA14",
    },
    RankRange {
        min: 169900,
        max: 170499,
        name: "LA15",
    },
    RankRange {
        min: 170500,
        max: 171099,
        name: "LA16",
    },
    RankRange {
        min: 171100,
        max: 171699,
        name: "LA17",
    },
    RankRange {
        min: 171700,
        max: 172299,
        name: "LA18",
    },
    RankRange {
        min: 172300,
        max: 172899,
        name: "LA19",
    },
    RankRange {
        min: 172900,
        max: 173499,
        name: "LA20",
    },
    RankRange {
        min: 173500,
        max: 174099,
        name: "LA21",
    },
    RankRange {
        min: 174100,
        max: 174699,
        name: "LA22",
    },
    RankRange {
        min: 174700,
        max: 175299,
        name: "LA23",
    },
    RankRange {
        min: 175300,
        max: 175899,
        name: "LA24",
    },
    RankRange {
        min: 175900,
        max: 176499,
        name: "LS",
    },
    RankRange {
        min: 176500,
        max: 177099,
        name: "LS1",
    },
    RankRange {
        min: 177100,
        max: 177699,
        name: "LS2",
    },
    RankRange {
        min: 177700,
        max: 178299,
        name: "LS3",
    },
    RankRange {
        min: 178300,
        max: 178899,
        name: "LS4",
    },
    RankRange {
        min: 178900,
        max: 179499,
        name: "LS5",
    },
    RankRange {
        min: 179500,
        max: 180099,
        name: "LS6",
    },
    RankRange {
        min: 180100,
        max: 180699,
        name: "LS7",
    },
    RankRange {
        min: 180700,
        max: 181299,
        name: "LS8",
    },
    RankRange {
        min: 181300,
        max: 181899,
        name: "LS9",
    },
    RankRange {
        min: 181900,
        max: 182499,
        name: "LS10",
    },
    RankRange {
        min: 182500,
        max: 183099,
        name: "LS11",
    },
    RankRange {
        min: 183100,
        max: 183699,
        name: "LS12",
    },
    RankRange {
        min: 183700,
        max: 184299,
        name: "LS13",
    },
    RankRange {
        min: 184300,
        max: 184899,
        name: "LS14",
    },
    RankRange {
        min: 184900,
        max: 185499,
        name: "LS15",
    },
    RankRange {
        min: 185500,
        max: 186199,
        name: "LS16",
    },
    RankRange {
        min: 186200,
        max: 186799,
        name: "LS17",
    },
    RankRange {
        min: 186800,
        max: 187399,
        name: "LS18",
    },
    RankRange {
        min: 187400,
        max: 187999,
        name: "LS19",
    },
    RankRange {
        min: 188000,
        max: 188599,
        name: "LS20",
    },
    RankRange {
        min: 188600,
        max: 189199,
        name: "LS21",
    },
    RankRange {
        min: 189200,
        max: 189799,
        name: "LS22",
    },
    RankRange {
        min: 189800,
        max: 190399,
        name: "LS23",
    },
    RankRange {
        min: 190400,
        max: 999999,
        name: "LS24",
    },
];

/// 按评价点查等级；低于 0 视为 G，超出末档按末档（999999）处理。
pub fn rank_for_score(score: i32) -> &'static str {
    let score = score.max(0);
    let idx = RANK_RANGES
        .partition_point(|range| range.max < score)
        .min(RANK_RANGES.len() - 1);
    RANK_RANGES.get(idx).map_or("G", |range| range.name)
}

/// 取某等级的下界；不存在返回 `None`。
pub fn rank_threshold(name: &str) -> Option<i32> {
    RANK_RANGES
        .iter()
        .find(|range| range.name == name)
        .map(|range| range.min)
}

/// 校验：区间连续、首档 0 起、US=63400、末档上界 999999。
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rank_table_is_continuous_and_matches_cdn_anchors() {
        assert_eq!(RANK_RANGES[0].min, 0);
        assert_eq!(RANK_RANGES[RANK_RANGES.len() - 1].max, 999_999);
        for pair in RANK_RANGES.windows(2) {
            assert_eq!(pair[0].max + 1, pair[1].min);
        }
        assert_eq!(rank_for_score(0), "G");
        assert_eq!(rank_for_score(19_870), "UG");
        assert_eq!(rank_for_score(63_400), "US");
        assert_eq!(rank_for_score(74_400), "US9");
        assert_eq!(rank_for_score(999_999), "LS24");
        assert_eq!(rank_threshold("US"), Some(63_400));
    }
}
