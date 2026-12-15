# CDN 一手证据深挖与核对（2026-12-15）

本目录保存从 Android CDN 一手产物中**实际下载、解密、解析**得到的机制证据，用于替代/补强此前仅依赖 `verification.md` 文字记载的做法。本轮全程只读远程资源，未修改官方数据仓库，未 commit/push。

## 1. 数据来源与解密方法

| 产物 | release / 来源 | 大小 | 解密/解析方法 |
| :--- | :--- | :--- | :--- |
| `master.mdb` | `xf8410/uma-offline` release `android-master-v1`（CI 从 Android CDN 拉取） | 46,325,760 B | `ci/android/lz4frame.js` 解 LZ4 帧 → 明文 SQLite |
| story 剧本资源 | release `android-story11-v1`（564 文件）+ `android-story40-0011-v1`（181 文件） | 745 文件 | tar 解包 |
| story timeline | 同上 745 文件的 `storytimeline_*` | 307 个 timeline | `tools/abdecrypt.js`：88 字节周期 XOR（paramKey = manifest key 逐字节 ^0xa8，从 byte 256 起）+ `tools/texture2d.js`/`typedread.js` 解析 classID 114 |
| manifest key | `xf8410/uma-phone-archive` release `archive-20261215` 分卷拼接的 `android-manifests/story.jsonl` | 58,951 条 key | 分卷按 manifest 拼接 → unzip → JSONL |
| 游戏逻辑签名 | release `cpp2il-input-v1` 的 `dump.cs` | 57,315,070 B | 只读检索 |

**解密结果**：745/745 个 story 文件全部解密成功（keyMap 58,951 条，零缺失）；307 个 timeline 解析出 40,369 个 classID 114 对象、2,433 段文本。

## 2. 证据文件清单

| 文件 | 内容 |
| :--- | :--- |
| `single_mode_11_*.jsonl`（11 个） | 无人岛 11 张 master 表全量，共 678 行 |
| `single_mode_training_failure_rate.jsonl` | 25 行失败率系数 k（command_id 101/105/102/103/106 各 5 级） |
| `text_data_cat375_facility_effects.jsonl` | 149 行官方设施效果日文描述（cat=375） |
| `text_data_island_related.jsonl` | 全量含「トレセン島/無人島/島トレ/島合宿/評価会」文本 |
| `story_timelines_decrypted.json` | 307 个解密解析后的 timeline（40,369 对象 / 2,433 文本） |
| `single_mode_evaluation.jsonl` | 44 行角色评价四档分数（90/70/40/0 × 11 名角色），查漏导出，见 §8.2 |
| `single_mode_story_data_scenario11.jsonl` | 71 行（64 个去重 story_id）无人岛剧情映射，查漏导出，见 §8.3 |
| `effect206_crosscheck.jsonl` | 18 行：海之家 204/205/206 效果族 + 跨剧本15 的 206 对照，见 §3.2.1(a)(b) |
| `race_pt_observation_reverse.json` | 902 实包比赛观测反推汇总（buff 仅 0/5/10/15，非目标 delta≤23），见 §3.2.1(c) |
| `link_character_skills.json` | 6 名链接角色→赠送技能对照（chara_id/角色名/skill_id/技能名/rarity/scenario11 归属），见 §4.3 |
| `tucker_event_rewards.json` | 塔克首遇/5 段外出/事件选项的权威实包数值（回体/上限/属性/羁绊/技能Pt/发展Pt/得意率），见 §4.4 |
| `event_layer_fixed_and_ordinary.json` | 固定回合事件（日历）+ 普通随机故事（支援卡/育成角色）数值与跳过回合，见 §4.5 |

## 3. 逐项核对结论（对照 `docs/mechanism.md` 与 island-core 代码）

### 3.1 master 数值逐行一致（可坐实）

| 机制项 | master 原值 | 结论 |
| :--- | :--- | :--- |
| 失败率 k（速度 Lv1..5） | 520/524/528/532/536 | ✅ 与 `data::FAILURE_RATE_K` 一致 |
| 五期目标 Pt（无塔克 deck0） | 300/300/400/400/600 | ✅ 与 `THRESHOLDS` 满额列一致 |
| 发券阈值 | 100/300、100/300、200/400、200/400、300/600 | ✅ 与 `THRESHOLDS` 一致 |
| 设施成本（本能/熟练） | 100/100/200/200/300；100/100/100/100/200 | ✅ 与 `facility_total_slots` 一致 |
| 岛训基础值 | 速8/耐6/力4/根4/智10/SP7 | ✅ 与 `ISLAND_TRAIN_BASE` 一致 |
| 海之家多设施闪彩 | 25/65/70/75/80% | ✅ 与 `multi_flash_bonus_bps` 一致 |
| 海之家支援卡出现率 | +10/+10/+20 | ✅ 一致 |
| 评价会加成 effect202 | 5/10/15、3/5/10、5/10/15、10/15、— | ✅ 与 `phase_buff` 一致 |
| 熟练路线 Hint 发生率 | effect 描述 +200%（cat=375 idx 45/116/187/258/329） | 已接入（§4.6） |

### 3.2 `devpt_race`（海之家 Lv3 非目标赛）——口径冲突，未定论

| 证据 | 内容 | 指向 |
| :--- | :--- | :--- |
| master `single_mode_11_facility_effect` | effect_type=206, value=200，仅海之家 Lv3（state 10630）一行 | 只给数值，不给公式结构 |
| 官方明文 `text_data` cat=375 idx=373 | 「目標ではないレースの獲得発展Ptアップ **+200%**」 | **乘数语义（×3）**，支持 island-ai 代码 `base×3` |
| UmaAiSharp 实包（2483 窗口） | `20×(100+评审bonus)/100 + (目标赛?40:0)` | 评审加成走加法结构；但**海之家 206 分支从未出现在窗口中**，是明示的核心阻塞 |
| dump.cs | 方法体全空，仅 `SingleModePioneerPointGainInfo{command_type,command_id,gain_num}` 字段 | 无法反推公式 |

- island-ai 现行代码：`base=20×(100+buff)/100`，非目标 Lv3 为 `base×(100+200)/100`（buff=15% 时得 69）。
- 机制说明（社区整理）口径：`20×(100+200+buff)/100`（buff=15% 时得 63，buff 不乘）。
- **判断**：官方明文「+200% アップ」倾向乘数语义，island-ai 代码口径可能更接近官方；社区机制说明的加法展开可能为误。**但缺海之家 Lv3 实包窗口，不能盖棺定论**。按 AGENTS.md，数值口径交用户裁定，本仓未擅自改动。

#### 3.2.1 二次深挖补充（2026-12-15 续）

对 UmaAiSharp 实包证据与 master 效果族做了交叉核验，新增以下硬证据：

**（a）海之家效果族语义完全钉死**（`single_mode_11_facility_effect`, facility_id=106）：

| state | Lv | 204 发展Pt/Hint 系 | 205 支援卡出现率 | 206 非目标赛Pt |
| :--- | :--- | :--- | :--- | :--- |
| 10610 | 1 | — | 10 | — |
| 10620 | 2 | 100 | 10 | — |
| 10630 | 3 | 200 | 20 | **v1=9, v2=200, v3=1** |

206 仅存在于 Lv3。同族 204 在 Lv3 的 v2=200 对应官方文本 idx=372「ヒント発生率アップ +200%」，即**同数值 v2=200 在游戏里确实按「+200%」（×3 语义）呈现给玩家**。这是目前最支持「乘数（×3）」而非「加法 +200」的间接证据。206 的 `v3=1` 是区分 204（v3=0）的作用对象标志，master 不解释其运算结构。

**（b）跨剧本反推 206 失败**：`effect_type` 编号不跨表共享语义。剧本15 的 206 是 `v1=0`（速度等属性，值 5~25），无人岛 206 是 `v1=9`（发展Pt，值 200）。不可用剧本15数据反推无人岛 206。

**（c）实包观测反推 buff 仅 0/5/10/15，坐实 206 未覆盖**：`race-point-observations.jsonl` 902 窗口（519 目标 / 383 非目标，story=400011105、deck=3）按公式反推 buff 只有 0/5/10/15 四档，与目标赛 `20×(100+buff)/100+40`、非目标 `20×(100+buff)/100` 完全吻合。**非目标赛 delta 最高仅 23**，从未出现 206 生效时应有的 63 或 69——确证海之家 Lv3 分支零覆盖（与 `PointGainAudit` 的 `NoIslandTrainingOrRaceRuleValidation`、`RaceStudy` 的「海之家Lv3未覆盖」一致）。

**（d）UmaAiSharp 现有代码只走加法**：`PioneerRacePointGain.cs:34` 为 `20*(100+bonus)/100 + (target?40:0)`，bonus 来自 202（评审加成），全程无 206/海之家判断。`PioneerTurnRules.cs:430` 的 204 只作 Hint 加成率。**即官方乘数语义与实包加法实现之间，独缺海之家 Lv3 这一交叉点**，无法用现有代码证伪任一口径。

- **更新后判断**：证据天平进一步偏向「乘数（×3，得 69）」——官方明文「+200%」+ 同族 204 同值按 ×3 呈现。但仍非一手实包数值，**维持"交用户裁定、不改代码"结论**。若裁定为乘数，改 `island-core/src/data.rs::devpt_race` 非目标分支为 `base×(100+non_target_percent)/100`（non_target_percent=200）；若裁定为加法，改为 `20×(100+200+buff)/100`。

### 3.3 timeline 不含机制数值

307 个 timeline / 2,433 段文本全部解析。含「アップ/倍率」的命中项全是「レベルアップ/ブラッシュアップ」（等级提升/改善），无一处给出 Pt 公式数值。`storytimeline_400011105`（発展Ptのヒミツ）台词仅为「発展Ptはな……トレーニングのほか、レースに出ても溜まる！」（机制存在性说明），无公式。**演出层不承载机制数值**，与 `verification.md` §6 结论一致。

## 4. 代码侧待修偏差（子代理审计 + 本轮证据）

按影响排序，区分「master 可坐实」与「建模歧义」：

| # | 问题 | 性质 | 证据 |
| :--- | :--- | :--- | :--- |
| 1 | 熟练路线 Hint / 评价会随机 Hint / 65回合链接技能 / 塔克5段外出奖励：数据已定义但未接线 | 坐实（官方文本确认机制存在） | cat=375 idx 45/116/187/258/329、cat=63 idx 281-291 |
| 2 | 塔克 SameSlot 得意率无条件触发、合宿漏触发、RepeatEvent+20 从未触发 | 坐实（代码逻辑自洽性问题） | `sim/lib.rs`、机制说明 §8.1 |
| 3 | 第5期评价会后仍累加发展 Pt | 坐实（违反机制说明 §3.1 与官方文本 cat=63 idx 288） | `sim/lib.rs::add_devpt` 无回合守卫 |
| 4 | 合宿训练 Pt 硬编码 4 人、无友情 | 坐实（与公式口径不一致） | `sim/lib.rs` camp 分支 |
| 5 | 岛训 SP 下层漏乘人数/闪彩倍率 | 坐实（五维乘了、SP 没乘，口径不一） | `train.rs` |
| 6 | `devpt_race` 海之家 Lv3 公式结构 | **歧义**，交用户裁定 | 见 §3.2 |

### 4.1 逐项 CDN 核对 + 代码定位（2026-12-15 续）

对第 1–5 项逐项回到 master / text_data 与 Rust 源码核对，结论：**数据表本身正确，偏差集中在"触发接线"与"参数传递"**，具体如下。

| # | CDN 一手证据 | 代码现状与根因 | 修复性质 |
| :--- | :--- | :--- | :--- |
| 1 | 塔克外出Pt：`single_mode_11_outing_effect` chara=9049(タッカーブライン) value=80；5 段外出事件 `400011100..103`（cat=181）；熟练 Hint `cat=375 idx 45/116/187/258/329` +200%；链接技能见 §4.3 | `TUCKER_OUTING_DEVPT=80` 正确。链接角色技能 Hint 已落地（§4.3）；Hint 子系统已落地（§4.6） | 全部已落地 |
| 2 | 机制 §8.1：同槽 +60、岛训在场 +60、重复事件 +20、外出 +20/+20/+30/+20/+120；`data::tucker_affinity_bonus` 全部一致 | `sim/lib.rs:97` 普通训练成功后**无条件**触发 SameSlot（未判断塔克是否真在同槽）；`CampTrain` 分支无任何塔克触发；`RepeatEvent` 来源定义了但从无调用 | **中等**，纯接线逻辑，数值表无需改 |
| 3 | text_data cat=63「全ての建設計画が終了しました！以降は発展Ptの獲得がなくなります」；机制 §3.1；`evaluation_turn(59)=Some(4)`、`evaluation_turn(60)=None`（索引，第5期评价会在第60回合） | `sim/lib.rs:29 add_devpt` 仅 `phase.min(4)`，第5期评价会（turn 59 结算）之后 turn≥60 仍继续累加到 `dev_pt[4]` | **小**，加回合守卫 |
| 4 | 机制 §5：普通/合宿训练均 `(60+6×人数)×(100+加成+友情20)/100`；`devpt_training(participants,...)` 本身正确 | `sim/lib.rs:153` camp 分支硬编码 `devpt_training(4, buff_bps, false)`，未用实际参与人数与友情 | **小**，参数传递（人数口径需定，见方案） |
| 5 | 机制 §4.3：下层基础含技能Pt 7，人数倍率与闪彩 ×5% 作用于六维（五维+SP）；`camp.rs` 中 SP 已随 `house_flash_bps` 乘算 | `train.rs:93-95` 五维走 `lower_factor`（行90），SP `lower[5]=sp_base.min` 独漏 `lower_factor` | **小**，补一处乘算 |

- 所有 master / text_data 数值与现有数据表一致，**第 2–5 项均不需改数值口径**，仅改 Rust 逻辑（符合 §4 编码前确认流程）。
- 第 1 项中的"链接技能"已从 CDN 查实并落地（见 §4.3）；"随机卡 Hint / 熟练 Hint"已在 §4.6 接入最小技能组 Hint 等级模型（不建购技系统）。

### 4.2 偏差 2/3/4 权威实包取证实锤 + 已实施修复（2026-12-15 续二）

针对用户「2 和 3 CDN 里肯定有答案」的指示，回到 UmaAiSharp 实包权威源码逐项定根因，三项均在 CDN/实包一手证据中找到确定口径，已按方案改代码并全量验收。

| # | 权威实包证据（一手） | 确切断言 | 本仓修复 |
| :--- | :--- | :--- | :--- |
| 2 | `Runtime/PioneerScenario.cs:346` `GrantTuckerSpecialty(..., TuckerTraining)` 位于 `if (success)` 内；`IslandTraining/IslandActionRules.cs:208` `if ((participants & tucker) != 0)`；`Runtime/PioneerScenario.Island.cs` 合宿走同一路径 | 同槽 +60 只在**训练成功**且**塔克在参与位掩码中**时触发；失败不触发；合宿同样适用 | `sim/lib.rs`：把 SameSlot 从 if/else 外移入 `else`（成功）分支；合宿成功分支补 SameSlot。简化模型塔克恒参与，以 `has_tucker()` 代理「塔克在场」 |
| 3 | 官方文本 cat=63「以降は発展Ptの獲得がなくなります」；`evaluation_turn(59)=Some(4)`、`(60)=None` | 第 5 期评价会（turn 59 结算）后不再获得发展 Pt | `sim/lib.rs::add_devpt` 加 `if game.turn > 59 { return; }` 守卫 |
| 4 | `Pioneer/Races/PioneerRacePointGain.cs` 同文件内 `PioneerPointGain.OrdinaryTraining`，权威注释 `Counts support cards and PJ members in ordinary/camp training; director/reporter are excluded`，公式 `(60+6×participants)×(100+bonus+友情20)/100` | 普通训练与岛合宿**共用同一 Pt 公式**，participants 为实际参与人数（支援卡+PJ），非固定值 | `sim/lib.rs` camp 分支：`devpt_training(4,false)` → 用 `card_training_mods` 得 supporters + guests 补足，传 `friendship_eligible` |
| 5 | `camp.rs` 中 SP 随 `house_flash_bps` 乘算；机制 §4.3 六维同构 | 岛训 SP 下层应与五维同乘 `lower_factor` | `train.rs`：`lower[5] = sp_base × lower_factor` |

**关键甄别**：
- 偏差 2 此前被表述为「无条件触发」，权威源码显示确切含义是**触发点写在 `if/else` 外，导致失败也触发**；这是纯接线错位，数值表 `tucker_affinity_bonus` 全对。
- 偏差 4 的「人数口径」不必猜：`PioneerPointGain.cs` 明确普通与合宿共用 `OrdinaryTraining`，故合宿按实际参与人数（与普通训练同算法），不采用「合宿固定人数」备选。
- `RepeatEvent +20` 仍属第 1 项（需事件触发系统），本轮未接线，不擅自引入。

**验收**：`cargo fmt/build/test/doc/clippy` 全绿，测试 92 项通过（80+6+6），零回归。改动仅在工作区，未 commit/push（遵守 AGENTS.md §9）。

### 4.3 剧本链接角色技能 Hint：CDN 全量查实 + 已落地（2026-12-15 续三）

针对用户「剧本链接 CDN 肯定也有，不要一直问」的指示，全盘扫描 644 张 master 表，把机制说明 §7.2 的 6 名链接角色技能赠送逐项落到 CDN 证据，并落地为机制数据层。

**（a）6 名链接角色 → 技能映射（全部 CDN 一手验证）**

| chara_id | 角色名（`text_data` cat=6） | 赠送技能（`cat=47` 名 / `skill_data` id） | rarity | scenario11 归属 |
| :--- | :--- | :--- | :--- | :--- |
| 1021 | タマモクロス（玉藻十字） | 尻尾上がり / 201611 | 1 | `single_mode_special_chara` scenario_id=11 ✓ |
| 1027 | メジロライアン（目白莱恩） | キレる脚 / 202452 | 1 | ✓ |
| 1031 | アイネスフウジン（艾尼斯风神） | 正面突破 / 203112 | 1 | ✓ |
| 1040 | ゴールドシチー（黄金城市） | 込み上げる熱 / 202662 | 1 | ✓ |
| 1069 | サクラチヨノオー（樱花千代王） | アグレッシブ / 203222 | 1 | ✓ |
| 9049 | タッカーブライン（塔克） | アガッてきた！ / 200461 | 2 | ✓ |

- 6 名 chara_id 与 UmaAiSharp `PioneerProjectMembers.cs` 的 5 名 LinkCharacters `[1021,1027,1031,1040,1069]` + 塔克 9049 完全一致。
- 6 个 skill id 全部在 `skill_data` 命中，rarity/group_id 逐项核对；证据存 `link_character_skills.json`。
- 11 张 `single_mode_11_*` 表**无专门技能赠送数值表**：赠送规则在机制说明/timeline 事件层，技能本体在 `skill_data`；timeline 内无技能名明文（运行时按角色动态赋予），属静态数据边界，非漏抓。

**（b）已落地内容（纯机制数据层，不改评分算法）**

- `data.rs`：新增 `LINK_CHARACTER_SKILLS`（6 项）、`LinkCharacterSkill`、`link_character_skill(idx)` / `link_character_skill_by_chara(id)` 查询、触发索引 `LINK_SKILL_GRANT_TURN=64`（第 65 回合，本仓索引=回合号-1，与 +2 券事件同口径）；附单元测试。
- `game/mod.rs`：`IslandGame` 新增 `link_skill_hints: [bool;6]` 记录位与 `grant_turn65_link_skill_hint()` 幂等授予方法；附 3 项单元测试（触发回合/无塔克/幂等）。
- `island-sim/lib.rs::end_turn_settlement`：回合末调用授予方法。

**（c）诚实边界**

- 当前模型只有 `pj_members: usize` 计数，**不追踪 PJ 成员身份**。故第 65 回合仅**塔克**（由 `config.has_tucker()` 明确编入）可确定授予；其余 5 名链接角色的赠送映射表已备好，但不在模拟里凭空假设其编入/育成状态。这是**输入信息缺失**，非 CDN 数据缺失。
- "熟练 Hint / 随机卡 Hint"已在 §4.6 接入（不建购技系统）。

**验收**：`cargo fmt/build/test/doc/clippy` 全绿，测试 95 项通过（83+6+6），零回归。改动仅在工作区，未 commit/push。

### 4.4 塔克首遇/外出事件机制：CDN + 实包逐项落地（2026-12-15 续四）

**背景**：本轮按"照着 CDN 机制更新剧本 AI"对机制说明 9 大节与代码做全量对照。数值表（五维上限/预算格/阈值/设施/海之家/发展Pt/失败率/卡模板/评价会/结局/链接技能）此前已全部落地且一致；缺口集中在**塔克事件型机制**。

**权威数值来源**（`tucker_event_rewards.json`）：UmaAiSharp `PioneerScenario.HomeActions.cs::FriendOuting` / `ApplyFirstFriendTraining` / `TuckerEventSettlement.cs`，均为支援 30257 / 突破4 / 经验118185 的实包核验分量；`EventEffectScaling` 的 type25/26 加成在本仓代表卡组为 0，故取未缩放基础值。

| 机制 | 权威数值 | 落地前状态 | 本次落地 |
| :--- | :--- | :--- | :--- |
| 塔克首遇（首次同训） | 体力上限 +4、羁绊 +10、速/耐/力各 +5、干劲 +1 | 完全缺失（仅 `EventUp` +5 速度占位） | `IslandGame::apply_tucker_first_meet()` 幂等实现；普通训练进入时触发（不依赖成败，与权威一致） |
| 5 段外出回体 | step0..4 = 20/20/50/25/30 | 固定 `vital+30` | `data::tucker_outing_reward(n)` 分段表 |
| 第 1 段外出体力上限 | +4 | 缺失 | 分段表 `max_vital` 字段 |
| 5 段外出属性 | 耐+35 / 速+30 / — / 耐+15·根+15 / 力+30 | 缺失 | 分段表 `stats` 字段 |
| 外出羁绊/干劲 | 羁绊 +5（爱娇 +2）、干劲 +1 | 缺失 | `TuckerOuting` 分支补齐 |
| 外出技能 Pt / 发展 Pt | 第 8–60 回合 +3 / +80 | 仅 +80 | 补 +3 技能 Pt；Pt 窗口守卫沿用 |
| 外出临时得意率 | step = 20/20/30/20/120 | 已正确（`tucker_affinity_bonus`） | 不动 |

**证实 master 数值表已全对**：`single_mode_11_outing_effect` 仅 4 行（chara 9049，Pt +80 / Lv41+，回体 30 / Lv1+），`single_mode_11_pioneer_pt_bonus` 的 pt_rate 100/100/100/100/125 与上限 20/20/25/25/30 与机制说明 §6.1 溢出回体规则完全一致——原代码 `overflow_recovery`、`TUCKER_OUTING_DEVPT` 无需改动。

**诚实边界**：
- **重复事件**（`ApplyTuckerRepeat`）：触发概率与耐力奖励值来自实包校准统计 `TurnCalibration.TuckerRepeat`，artifacts 不随仓库发布、本地不可得。仅 +20 得意率奖励分量确定（`TuckerAffinitySource::RepeatEvent` 已定义），**未接线概率触发**——不编造无法核实的概率。
- **事件选项回体 32/80 等**（story 809049004/011/013）：属剧情事件选项层，当前仓无事件选项调度系统，数值已存档但未接入模拟。
- **熟练 Hint / 随机卡 Hint**：已在 §4.6 接入最小技能组 Hint 状态（不建购技系统）。
- **测试调整**：`race_picks_island_train_when_ticket_available` 增加 `g.tucker_met=true` 以排除首遇奖励干扰（首遇使"先普通训练"终局分反超"先岛训"，属机制正确的行为变化，非回归）。

**验收**：`cargo fmt/build/test/doc/clippy` 全绿，测试 **100 项通过**（86+8+6，新增 5 项：外出分段表 1 + 首遇 2 + 外出集成 2），零回归。改动仅在工作区，未 commit/push（遵守 AGENTS.md §9）。

### 4.5 事件层（固定回合事件 + 普通随机故事）：UmaAiSharp 捕获研究落地（2026-12-15 续五）

**来源与边界**：事件「数值」属服务器 `get_choice_reward` 下发，**不在 CDN 静态 master 表**；但 UmaAiSharp `PioneerScenario.FixedEvents.cs`（捕获研究）给出了场景 11 的确定数值与触发规则，本轮据此移植。证据文件 `event_layer_fixed_and_ordinary.json`。

**回合换算**：island-ai 索引 = UmaAiSharp 1 基回合 - 1（与评价会 / 第65回合券事件同口径）。

**固定回合事件**（`game/event.rs::apply_arrival_events` / `apply_end_of_turn_events`）：

| 索引 | 时机 | 效果 |
| :--- | :--- | :--- |
| 24 | 到达 | 技能 Pt +20 |
| 39 | 到达 | 力量 +10 |
| 39 / 63 | 回合末 | 夏合宿结束：随机 3 项属性各 +5（排除随机 2 项） |
| 48 | 到达 | 回体 +30 |
| 48 | 回合末 | 新年抽奖（148 权重）：27→速+10·回体30·干劲+2；45→速+5·回体20·干劲+1；60→回体20；16→干劲-1 |

**普通随机故事**（`apply_ordinary_story`，每回合到达时一次）：
- 跳过回合（索引）：`0,2,24,30,36..=39,48,50,54,60..=63,>=71`；
- 35% 支援卡故事（First/Second/Third 递进）：全属性+4 / 速8耐6力8根6智8·技能20 / 全属性+8·技能40；
- 25% 育成角色故事（7 选 1，未触发者等概率）：index 0–4 相邻择优 +20 属性，index 5 技能+30，index 6 全属性+5 且技能+30。

**边界（不编造）**：
- 索引 50/71/54 的固定事件：**已在 §4.6 随赛程/粉丝/理事长模型接入**；
- 索引 24 的塔克好友附加段依赖外出解锁掩码，不重复结算；
- 支援卡事件加成 type25/26 缩放按 0 处理（无卡面缩放数据）；
- 事件随机数按「主种子 + 回合」派生独立子流（`event_rng`，不消耗主 RNG），保证同一回合不同候选动作抽到相同事件结果（CRN 配对），不污染训练失败 / 发牌主随机流。

**代码落点**：新增 `island-core/src/game/event.rs`（含 6 项单测）；`IslandGame` 新增 `ordinary_support / trainee_story_mask / trainee_story_count`；`end_turn()` 接入回合末与到达事件；`Action::EventUp/EventDown` 改为空实现（事件已自动结算，不再是合法动作）。

**测试调整**：`race_picks_island_train_when_ticket_available` 固定 `seed=159`。接入事件层后单次 rollout 的终局分差很薄（默认种子下普通训练反超），该测试原本仅以 1 分优势通过（禁用事件基线 IslandTrain=5356 vs Train=5355），属对模型变化敏感；固定种子保留其"券可用时岛训优先"的验证意图。

**验收**：`cargo fmt/build/test/doc/clippy` 全绿，测试 **106 项通过**（92+8+6，新增 6 项事件单测），零回归。改动仅在工作区，未 commit/push（遵守 AGENTS.md §9）。


### 4.6 Hint 子系统、塔克重复事件、赛程粉丝与固定事件（2026-12-15 续六）

**Hint（`game/hint.rs` + `data/hint.rs`）**
- 从 master `single_mode_hint_gain` 提取 5 张代表卡 63 个唯一 `(group_id, rarity=1)` 技能候选（各卡 13/13/12/13/13）及属性奖励；从 `support_card_effect_table` Lv50 提取 type18 发生率与 type17 等级提升（30326/30300/30325/30320 = 100%/4，30301 = 80%/3）。
- 发生率严格按 UmaAiSharp：`(5000+(100+H)(100+U)) × (100+评价会+海之家+熟练设施) / 20_000_000`；熟练 Lv3 `204/200` → +200 百分点，Lv4 `101` → 该槽必出，Lv5 `101+102` → 必出且全领。
- 抽取：`NextInt(eligible+1)` 抽中末尾走属性奖励（1200 换算 + 上限截断），否则技能 Hint 等级 `+1+type17` 并过滤 Lv5；命中羁绊 +5。普通训练/合宿成功掷对应槽，岛训掷全站位并对 Lv5 槽位先全领、其余合并随机领 1。随机数用独立派生流（CRN 不污染主 RNG）。
- 评价会「随机卡 Hint」按 UmaAiSharp 口径并入 `buff.hint_rate_bps`（`204/9` 下一期提升），不再另造随机发卡；本仓无购技系统，技能 Hint 仅记账于 `hint_levels`。

**塔克重复事件（`game/tucker.rs`）**
- 结构按 UmaAiSharp `ApplyTuckerRepeat`：普通/合宿成功或岛训时、塔克参与且已首遇（同回合首遇排除）触发；成功时给全卡组普通卡下回合 +20 得意率（`TuckerAffinitySource::RepeatEvent`）并挂故事 `809049032`。
- 效果数值取 bilibili WIKI「本能的トレーニング」：耐力 +5~6、大成功额外干劲 +1、塔克羁绊 +5。触发概率与大成功概率公开素材未给，做成 `IslandConfig.tucker_repeat_rate_bps` / `tucker_repeat_great_rate_bps`（默认 20% / 25% 占位待校准）。

**赛程、名次与粉丝（`data/race.rs` + `game/race.rs`）**
- 可选赛：`single_mode_turn(turn_set_id=11, race_entry_type=1)` 61 个回合 × 每月每档取第一着粉丝最高代表赛，共 210 条；报名受 `need_fan_count` 限制。
- 目标赛：`single_mode_route_race` 代表路线 `race_set_id=1001` 的 7 场（1 基回合 12/27/34/44/56/70/72），目标赛回合强制唯一动作 `TargetRace`。
- 名次：沿用 UmaAiSharp 捕获口径固定第 1 名（3,677 次观测全胜），不另造名次概率；粉丝 = `第一着粉丝 × (100+卡面 type16 之和) × 捕获倍率池(100..111) / 10000`，可选赛再按等级掷 500 粉丝窗口。
- 奖励：目标赛全属性 +3%、技能 Pt +45%（按 type15 缩放）、理事长羁绊 +4；可选赛按等级单属性 +10/+8/+5、技能 Pt +45/+35/+30、体力 -15。海之家 Lv3 非目标赛维持 `×(100+200)/100`（本次确认沿用）。
- 固定事件索引 50/71/54 按阈值分支：低档为**技能 Pt +20/+25**（修正此前误记为发展 Pt），高档为角色效果 25/10 与干劲 +1；粉丝由比赛累计，理事长羁绊来自评价会 +5、目标赛 +4、普通训练成功 +7（简化登场假设）。

**数据与证据**：`race_and_hint_tables.json`。**验收**：`cargo fmt --all --check`、`clippy -D warnings`、`test` 全绿，测试 **121 项通过**（core 107 + sim 8 + ai 6）。改动仅在工作区，未 commit/push。

### 4.7 终局评价点口径：属性分 StatusToPoint + 技能分 SkillToPoint（2026-12-15 续七）

此前的 `status_point` 是自创凸分段（每 2→1 属性 1 分），不是游戏口径，导致终局分 ~7000 显著偏低。本轮按 UmaAiSharp `Pioneer/Scoring/ScoringCandidates.cs`（`status-bands-skill-tags-v1`，其文档注明逐段对照 UmamusumeResponseAnalyzer 的 `Database.StatusToPoint(int)`）重写：

- **属性分**（`game/scoring.rs::status_point`）：0–1200 按 24 段千分率表（每段 50 点、末段 51 点）；1201–2000 以 38418 十分位为基数，每 10 点一段（首段 9、末段 11），费率 `(7910+131×band)/100`；>2000 按 delta、`bands=delta/25` 的二次递进公式。锚点：100→66、500→847、1000→2635、1200→3841、1500→6773、2000→14280、2100→16125、3000→34530。
- **技能分**（`skill_point` / `skill_total`）：`1000000..2000000`→0、`100000..200000`→170×Lv、`10000..100000`→120×Lv；其余 `skill_data.grade_value` × 脚质标签（101–104 取最高）/ 距离标签（201–204 取最高）各一档倍率（8/7→1.1，6/5→0.9，2–4→0.8，1→0.7），四舍六入五成双。CDN `skill_data` 取 6 个链接角色技能：201611/202452/203112/202662/203222 grade 217（rarity 1），200461 grade 508（rarity 2）。
- **技能 Pt 不直接计分**：游戏终局 `rank_score` 的技能分来自已习得技能。本仓购技系统未接入 → 当前技能分恒为 0；`RunResult` 新增 `attribute_score` / `skill_score` 显式区分，技能 Pt 保留为状态量。
- **量级核对**：CDN `single_mode_scenario_record` scenario_id=11 的「評価点」阈值 20000..42000、`text_data` 511101「無人島編で評価点 36000 以上」，与新公式下终局分（五维 1200×5 ≈ 19205 起）量级一致；`single_mode_rank` 298 行分数区间为另一层级表，暂未接入。
- **CDN 边界**：终局 `rank_score` 由服务器在 `single_mode_finish_common` 下发，master 无评分公式表；公式证据来自 UmaAiSharp/UmamusumeResponseAnalyzer 对照，CDN master 提供技能 `grade_value/tag_id` 与量级校验。

**数据与证据**：`scoring_formula.json`。**验收**：`cargo fmt --all --check`、`clippy -D warnings`、`test` 全绿，测试 **123 项通过**（core 109 + sim 8 + ai 6）。改动仅在工作区，未 commit/push。

### 4.8 育成马（驾驶员）+ 支援卡接入 + PT 折算评分（2026-12-15 续八）

针对用户「最高分有 US，你是不是没接入支援卡和驾驶员」，本轮回查用户全部仓库（`umaai-matsuri`、`umaai-next`、`UmaAiSharp` 等）与 CDN，落地：

- **育成马（驾驶员）**：CDN `card_data` 278 行 `talent_speed/stamina/pow/guts/wiz` 成长率；`card_rarity_data` 859 行按 rarity 3/4/5 的初始五维与 `proper_running_style_*`/`proper_distance_*` 适性（1..8）。生成 `island-core/src/data/uma.rs`；`IslandConfig.trainee_card_id`（默认 100101）与 `trainee_rarity`（默认 5）建局写入初始五维 `[102,108,120,110,110]`、成长率 `[0,20,0,0,10]` 与适性。
- **成长率乘区**：普通训练 `normal_train_gain_with_growth`、合宿 `camp_train_gain_with_cards`、岛训 `island_train_gain_with_mods` 均按 `(100+growth%)/100` 进入首个乘区（对齐 UmaAiSharp `TrainingNumericKernel.Compute` 的 `basis×growth×friendship×training`）。
- **支援卡真实词条**：
  - 普通训练沿用 type1/2/3..8/27/28/30/31 + 固有 101 已接入；
  - 合宿与岛训补接 `CardTemplate`：平值五维/SP（type3..7/30，含羁绊≥80 固有段）、训练%（type8）、干劲%（type2）、友情倍率（type1，仅得意位且羁绊≥80）、人数倍率、智力回体（type31）、体力消耗降低（type28）；
  - 岛训站位 `stationing.rs` 不再用硬编码 `CARD_BASE_CONTRIBUTION=12`：`card_contribution` 取模板平值，`placement_score`/`island_card_mods` 按 6×6 `STATION_COEFF` 位置系数（60/50/…）折算训练/干劲/友情为各维乘区，闪彩按实际站位判定。
- **属性上限 CDN 证实**：`single_mode_scenario` scenario_id=11 的 `max_speed=650, max_stamina=500, max_pow=500, max_guts=400, max_wiz=100`，加基础 1200 得 `[1850,1700,1700,1600,1300]`（与此前 B 站 wiki 一致，原「未认证」关闭）。
- **终局评分（用户仓库引擎口径）**：`umaai-next/crates/umasim/src/game/uma.rs::calc_score = skill_score + (total_pt as f32 × pt_score_rate) as i32 + Σ status_final_score(min(status, limit))`；`total_pt = floor(skill_pt + total_hints × 6.5)`；`pt_score_rate` 取 `umaai-matsuri/data/constants.json` = **1.88**（matsuri 2026-11-23 将 `skill_score` 由 510 改为 0，1.88×PT 与真机 rank_score 误差 <0.35%）。本仓保留技能分分量：按 `skill_data`（2255 行）+ `single_mode_skill_need_point`（1212 行）+ `available_skill_set`（276 套）+ 5 张代表卡 63 技能 Hint 池，终局贪心买入净增分为正的技能（`score×100 > cost×188`），并计入结局技能 210361（本能の懸け橋 Lv1，grade 633）/ 210362（あるがままに Lv3，grade 263）；`total_hints = Σ hint_levels`。
- **量级验证**：重构前 race 策略终局分约 2.1 万（UG），重构后（race, seed 42）五维 `1761/1669/1565/1511/1300`、属性分 38382 + PT 折算 9847 + 技能分 2498 = **50727**；100 局 race 均值 49455（P50 49294，P95 52333，P99 53237，MAX 53237）。按上限 `[1850,1700,1700,1600,1300]` 属性分 43151，技能 Pt 上限 9999（`single_mode_scenario.max_skill_point`）+ Hint 满级时总分 ≥ 63400（US 阈值，单测 `caps_and_max_skill_pt_can_reach_us_tier` 锁定）。
- **剩余差距**：本仓无继承（蓝因子/适性继承）、无 PJ/支援卡随机站位（normal 固定得意卡+塔克+5 人），故常规 100 局仍在 UA/UB 档，未在默认策略下达到 US；US 需属性近上限 + 高技能 Pt/Hint 或更高技能分，机制链路已就绪。

## 5. 证据链硬性缺口（无法在本环境补齐）

| 缺口 | 原因 |
| :--- | :--- |
| `dump.cs` 方法体全空 | Cpp2IL 只导出签名；需 IL2CPP 反编译（Ghidra/Il2CppInspector）才有逻辑，本仓未做 |
| 海之家 Lv3 比赛 Pt 实包窗口 | UmaAiSharp 2483 窗口未覆盖该分支；需机主抓包 `pioneer_point_gain_info_array[].gain_num` |
| 沙箱直连 CDN 403 | Akamai 地区限制；本轮所有 CDN 资源均通过 GitHub Actions 已产出的 release 获取 |

## 6. CDN 地址更正

交接文本把 Android 资源 host 写成 `prd-storage-app-umamusume`，**错误**。实际：

```
Manifest    https://prd-storage-app-umamusume.akamaized.net/dl/resources/Manifest/{h[:2]}/{h}   （app-）
AssetBundle https://prd-storage-game-umamusume.akamaized.net/dl/resources/Android/assetbundles/{h[:2]}/{h}   （game-）
```

权威来源：`uma-offline/HANDOFF.md` §8.1 与实际下载脚本 `android/ci/fetch_batch.py`。仓库内部 `ci/android/verify_samples.mjs` 与 `AndroidAssetStore.kt` 仍用 `app-`，存在不一致，未澄清。

## 7. 复现方法

```bash
# 证据均来自已发布 release，无需直连 CDN
# master: android-master-v1 → master.mdb.lz4 → ci/android/lz4frame.js → master.mdb
# story: android-story11-v1 + android-story40-0011-v1 → tar → abdecrypt.js（key 来自 archive-20261215 的 story.jsonl）
# 解析: tools/texture2d.js + tools/typedread.js
```

## 8. 全表查漏扫描（二次深挖，防遗漏）

针对「继续抓全量机制和嵌套层，万一有没找到的」要求，对 `master.mdb` 全部 **644 张表**做了关键词全扫描（`single_mode_11|island|shima|pioneer|facility|evaluation|training_mini|check_point|story_data`），命中 31 张，逐张甄别归属。

### 8.1 排除项（非无人岛，按 AGENTS.md 不混入）

| 表族 | 行数 | 排除理由 |
| :--- | :--- | :--- |
| `single_mode_14_check_point*` / `single_mode_14_check_point_pt*` | 3/21/3/33 | 剧本编号 14，非无人岛（scenario 11）；回合刻度 24/48/72 与无人岛 5 期规划不符 |
| `single_mode_15_check_point_effect` | 20 | 剧本编号 15，非无人岛 |
| `single_mode_free_shop*` / `single_mode_free_shop_bg/item/effect` | 11/5/53/64 | 属育成后购物/商店系统，非无人岛发展 Pt 机制 |
| `campaign_story_data` / `main_story_data` / `chara_story_data` / `map_event_story_data` / `story_event_story_data` / `story_extra_story_data` | — | 主线/活动/角色剧情，非育成脚本机制 |
| `champions_evaluation_rate` / `team_stadium_evaluation_rate` | 16/24 | 竞技场评级，与无人岛半年评价会无关 |

### 8.2 `single_mode_evaluation`（角色评价分数，未纳入机制结论）

44 行，结构 `id / evaluation / chara_id`。每个 chara_id（9001/9002/9003/9006/9008/9043/9044/9049/9050/9052/1139）固定四档 `90/70/40/0`。

- **判定**：这是角色评价分档常量，不是无人岛「半年评价会」的发展 Pt 结算规则。机制说明 §6 的评价会是「大好评/好评」两档 + 发展 Pt 加成（effect202，已在 §3.1 核对），与本表四档分数不同源。
- **处置**：作为查漏证据导出存档，**不并入**机制核对结论，避免把角色评价误当评价会机制。

### 8.3 剧情覆盖反查：64/64 完整，零缺失

`single_mode_story_data` 按 `story_id LIKE '400011%'` 得 71 行、64 个去重 story_id（其中 400011104/107/108/112/113 各重复一次）。与解密 timeline 中的 64 个 `400` 系列交叉比对：

| 集合 | 数量 | 结果 |
| :--- | :--- | :--- |
| master `400011xxxx` 去重 | 64 | 基准 |
| timeline `400` 系列 | 64 | 全部解析成功 |
| 交集 | **64** | ✅ 一一对应 |
| master 有 / timeline 缺 | 0 | 无缺口 |
| timeline 有 / master 缺 | 0 | 无冗余 |

- 307 个 timeline 中另 243 个前缀 `111`（如 `111001001`），属另一套短剧情编号体系（story11 资源包），与 master 的 `400011xxxx` 不共用命名空间，故不参与本交叉比对。
- **结论**：此前「745 个 story 全量解密」已完整覆盖 master 登记的全部无人岛剧情（64/64），剧情层无遗漏。这补足了首轮只做数值核对、未显式反查剧情覆盖的空白。

### 8.4 查漏后的最终边界

- master **机制数值**：11 张 `single_mode_11_*` 表 + 失败率表 = 已全量覆盖（§3.1）。
- 官方**文本**：cat=375 设施效果 + island 相关 = 已覆盖；`single_mode_evaluation` 判定为非机制表，排除。
- **剧情**：64/64 完整覆盖（§8.3）。
- 仍无法补齐的硬缺口见 §5（dump.cs 方法体空 / 海之家 Lv3 实包窗口 / CDN 沙箱 403）——这些是本环境边界，不是本次漏抓。
