# 手写逻辑迭代、GA 与硬守门（参考仓库调研与落地）

## 1. 参考仓库的做法

| 仓库 | 关键做法 | 对本仓的启示 |
| :--- | :--- | :--- |
| `umaai-project/umaai-matsuri` | `scripts/ga_trainer.py` 用 CMA-ES/GA 联合搜索 36 个训练员旋钮 + 选档；训练/复核/验收种子三段零重叠；晋级要求「复核分最高、对现值与起点 z>2.58、影子卡组同向」；`bench` 沉淀统计/性能/确定性门禁 | 调参必须用固定种子块 + 独立复核 + 配对显著性；不能只报训练集分数 |
| `xulai1001/umaai-rs` | 拉面杯手写策略按「旋钮组 → 同种子配对矩阵 → 独立卡组池验收 → 消融 → 默认 preset 冻结」迭代；`preset_matches_validated_round12_combo` 断言默认值逐位一致；`golden_baselines.md` 记录每次整局快照重抓原因；自选比赛硬守门（剩余回合不足强制比赛） | 手写逻辑与硬守门要分层：**规则硬门**（避免必然损失）+ **软打分**（估值倾向）+ **回归快照**（防漂移） |
| `hzyhhzy/UmaAi` / `EtherealAO/UmaAi` | 旧版模拟器与 NN/MCTS 研究；无无人岛剧本 | 只借鉴搜索/评估思想，不能直接移植机制 |

结论：本仓此前只有 fmt/clippy/test 与机制单测，**没有分数硬守门、没有配对晋级流程、没有默认权重冻结**。本轮补齐了这三项。

## 2. 本轮落地

- **建设方案可配置**：`IslandConfig.plan_priority` / `plan_route`，CLI `--priority` / `--route`。
- **建设方案全扫描**：720 种优先级排列 × 2 条路线（score + W2，200 局初筛）。
  旧默认 `[3,4,0,5,1,2]` 排名第 3/1440；新默认 `[4,3,0,5,1,2]`
  （根性 > 速度 > 耐力 > 海之家 > 智力 > 力量）在 seed 42/777/314159 上配对
  **+46.3 / +23.6 / +29.1**（z=4.82 / 2.38 / 2.92），熟练路线全面优于本能。
- **GA 调参**：`island-tools ga`（锦标赛 + 算术交叉 + 高斯变异 + 精英保留），
  训练 seed 1500001 × 2000 局，20 代 24 种群；相对 CEM 的 W2 在 4 个独立种子上
  score 配对 **+75.0 ~ +92.5（SE≈19.5，z≈4）**，rollout +17 ~ +137（区间含零，不劣）。
  已把 GA 权重固化为 `ScoreWeights::RECOMMENDED`。
- **海之家凹分口径**：默认最高 Lv2（不点 Lv3），相对 Lv3 在 seed 42 上 score +61.7、rollout +199.6；CLI `--sea-house-max` 可复核。
- **岛训 type104（关键机制补全）**：海之家按「友情设施数」给全属性岛训加成
  2/3/4/5/6 个 → 25/65/70/75/80%。此前代码只写了注释未实现；补上后 score 推荐
  46,734.1 → **47,801.1**（+1,067），rollout 推荐 50,391.3 → **52,317.9**（+1,927）。
  「塔克 + 五种属性各 1 张」可触发 5 个友情设施（+75%）；5 速度卡组只有 1 个友情设施，
  无法触发 type104，因此分数不变（45,130.7 / 46,105.4），这是凹分必须带不同属性卡的关键原因。
- **Race 中位数护栏 + 搜索 128**：默认 `rollouts=16 × candidates=8`；以纯均值首选为基准，
  对候选的 CRN 配对差分中位数损失超过 `0.15σ`（保底 150）时按 `μ=6` 软罚，避免高方差
  动作在均值/右尾上虚高。Race 100 局 seed 42 均值 49,802.3，单局约 0.3s。
- **卡组复核**：默认「塔克 + 五种属性各 1 张」（`30326/30300/30301/30325/30320/30257`）在当前模拟器中优于三套 5 速度卡组合（45,130.7 / 46,105.4 / 45,427.8，seed 42 × 1000）；但 5 速度组合依赖具体卡面、训练员成长与尚未补全的机制，实机凹分仍应优先按玩家配置验证。
- **硬守门**：`island-tools gate` + `bench/baselines.txt` + `island-ai/tests/golden.rs`；
  CI 增加 gate 步骤。详见 [golden_baselines.md](golden_baselines.md)。
- **GA 权重**（推荐）：
```
skill_pt_value=2.0946,bond_value=63.0502,failure_penalty=0.9282,devpt_value=1.3652,island_bond_value=78.8849,rest_vital_value=37.2587,rest_target_vital=70.4928,tucker_value=363.8655,optional_race_value=116.6130,island_bonus=-577.4033,ticket_waste_value=945.6226,threshold_ticket_value=12.6849,eval_cliff_value=2.4496,hint_level_value=126.5577,tucker_combo_value=14.9759
```

## 3. 分数是否封顶

**没有封顶，但「10 个即时估值权重 + 建设优先级」这两条已经接近各自上限。**

| 口径 | 数值 | 说明 |
| :--- | ---: | --- |
| score 默认（seed 42 × 1000） | 44,328.4 | 默认权重 |
| score 推荐（15 维 CEM，同批） | **47,859.9** | 新增 5 项机制特征权重已调参 |
| rollout 默认（seed 42 × 200） | 49,760.1 | 1-ply 确定性 Rollout |
| rollout 推荐（15 维 CEM，同批） | **51,165.8** | 当前主仓最好稳定成绩 |
| 满五维属性分（上限 1850/1700/1700/1600/1300） | **43,151** | 当前单局属性分约 37.7k，仍有约 5.4k 差距 |
| US 评价等级下界 | **63,400** | 实机顶分段位 |

- CEM 三轮（不同训练集/种子）与 GA 都收敛到约 **46.5–46.7k**，说明 10 维即时估值参数已饱和；
- 建设优先级全排列扫描后，新默认只再 +30 分左右，建设路线也接近最优；
- 1-ply rollout 把 score 再抬约 +3.5k，说明**基策略的长期估值**仍有价值，但 1-ply 本身受
  「后续全由固定策略执行」限制；
- 距离 US 63,400 仍有约 13k，主要缺口不是调参，而是：
  1. **机制保真**：岛训 `headcount_multiplier_bps` / `type104 friendFacilities`、合宿
     `GenerateCamp` 细节、支援固有 104/111、初始 Hint 21、技能升级/进化、继承与卡组差异；
  2. **手写长期逻辑**：Hint 期望、训练等级升级、券覆盖浪费、羁绊临界、塔克外出段配额；
  3. **搜索深度**：2-ply / beam / MCTS / 值函数叶估。

## 4. 下一步（按收益/成本排序）

1. **补机制**（最高优先）：先补岛训人数倍率与 `type104`，再补支援固有 104/111 与技能升级；
   每补一项都跑 `gate` + 配对比较，确认分数位移方向。
2. **扩手写旋钮**：在 `ScoreWeights` 增加 `hint_value`、`level_up_value`、`ticket_waste_value`、
   `bond_proximity` 等，复用 `island-tools ga/cem` 搜索；每个新旋钮必须做单变量消融。
3. **硬门 + 软打分**：参考拉面杯，把「临近截止必须做」的动作做成规则硬门，其余交给估值。
4. **2-ply / beam**：只在关键决策点（持券、合宿前、评价会前）展开两层，控制耗时。
5. **多卡组/继承配置**：当前调参基于默认编成；换卡组需重验或按构成分档（参考 matsuri 选档）。

## 5. 复现

```bash
# 建设优先级扫描（临时 example 已清理，可用 CLI 单点复核）
cargo run --release --offline --bin island -- batch --policy score --games 5000 --seed 42 \
  --weights "skill_pt_value=2.9087,bond_value=47.0340,failure_penalty=0.7695,devpt_value=0.3997,island_bond_value=22.0284,rest_vital_value=38.6223,rest_target_vital=63.0866,tucker_value=255.5432,optional_race_value=105.3301,island_bonus=81.1053" \
  --priority "4,3,0,5,1,2" --route proficiency

# GA 调参
cargo run --release --offline --bin island-tools -- ga \
  --games 2000 --iters 20 --pop 24 --elite 6 --seed 1500001 \
  --val-games 2000 --rollout-games 200

# 硬守门
cargo run --release --offline -p island-tools --bin island-tools -- gate
```
