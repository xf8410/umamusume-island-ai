# 无人岛 AI 交接（2026-12-16）

## 当前状态

- 仓库：`xf8410/umamusume-island-ai`（实验仓 `umamusume-island-ai-exp` 同步）
- 最近提交：`e46d703 feat: 建设方案可配置 + GA 调参 + 分数硬守门` 之后的海之家/卡组修正见最新提交
- CI：fmt / clippy / doc / release test / `island-tools gate` 全绿
- 当前稳定成绩（seed 42，默认配置）：score 默认 **44,328.4** / 推荐 **47,859.9**（1000 局）；
  rollout 默认 **49,760.1** / 推荐 **51,165.8**（200 局）；黄金快照 score 42,747 / rollout 50,174
- 15 维 CEM 四轮 warm-start 已定稿：推荐权重新增 5 项机制特征权重全部参与调参，
  相对上一版推荐权重 score **+889.2**（seed 42 × 1000）、rollout **+612.3**（seed 42 × 200）；
  4 组独立种子配对复核每轮提升均显著（V4 相对 V3 score +99~113，rollout +37~90）。
- 修复海之家加成双算：删除与 type104 数值表完全相同的旧 `multi_flash_bonus_bps`，
  仅保留受海之家等级门控的 `sea_house_type104_bps`（2/3/4/5/6 → 25/65/70/75/80% 只计一次）。
- 修复策略「偷看答案」：`ScorePolicy::island_value` 不再读取 `config.seed` 预知海之家
  超额抽卡结果，改为穷举等概率子集求公开信息期望。
- 修复 UCVaR 时间一致性：CRN 场景槽种子与回合解耦，模拟内随机流全部按
  `(seed, turn, salt)` 无状态派生；UCVaR 改用带边界线性加权的忠实估计。
- Race 改为无人岛适配 RACE+D-ARC：候选全集（不再截断 TuckerOuting）、首轮 64 逐轮
  配对 z 检验淘汰（可 `--race-max` 调到 8192）、零漂移 LuckTracker + 安全门控 +
  动态 λ(z_luck)、移除中位数护栏；基策略 ScorePolicy 增加券时机/阈值悬崖/Hint/塔克连携特征。

## 用户指定的凹分口径（已按此修正默认）

1. **海之家不点 Lv3**：`IslandConfig.sea_house_max_level` 默认 `2`，CLI `--sea-house-max 2`。
   相对 Lv3：score +61.7、rollout +199.6（seed 42）。
2. **必须带塔克友人卡**：默认编成包含 `30257`（塔克）。
3. **卡组**：当前默认「塔克 + 五种属性各 1 张」
   `30326,30300,30301,30325,30320,30257`。
   另测三套「塔克 + 5 速度卡」（`--deck` 可复现）：
   `30311,30282,30286,30298,30317,30257` → 45,130.7；
   `30326,30311,30282,30298,30317,30257` → 46,105.4；
   `30311,30282,30286,30298,30326,30257` → 45,427.8（均 seed 42 × 1000）。
   原因已定位：海之家 type104 按「友情设施数」加成，5 速度卡组只有速度 1 个友情设施，
   无法触发 +25~80% 全属性岛训加成；「塔克 + 五种属性各 1 张」可触发 5 个友情设施（+75%），
   因此显著更高。若实机凹分使用特定 5 速度卡/训练员，请以实机为准。

## 已落地

- 建设优先级/路线可配置：`--priority` / `--route`；默认 `[4,3,0,5,1,2]` + 熟练路线。
- GA 调参：`island-tools ga`；推荐权重 `ScoreWeights::RECOMMENDED`
  （score 相对默认 +2,719.2，rollout +1,396.5，seed 42）。
- 硬守门：`island-tools gate` + `bench/baselines.txt` + `island-ai/tests/golden.rs`；
  CI 自动执行。
- 文档：`docs/handwritten-iteration.md`、`docs/golden_baselines.md`、`docs/experiment-cem.md`、`docs/cem-onepager.md`。

## 分数判断

- **没有封顶**：满五维属性分上限 43,151，当前单局约 35.5k，仍有约 7.5k 属性差距；
  US 下界 63,400，当前 rollout 均值约 50.4k。
- 15 个即时估值权重（10 个旧权重 + 券时机/阈值悬崖/Hint/塔克连携 5 个机制特征，CEM 已扩到 15 维）；
  建设优先级在海之家 Lv2 下
  重新扫描 1440 种组合，当前默认排名 7，候选相对默认仅 +9~50 且多数不显著。
- 下一步提升主要来自：机制补全（岛训 headcount/type104、合宿细节、支援固有 104/111、
  初始 Hint、技能升级/进化）、手写长期逻辑（Hint 期望、训练等级升级、券浪费、羁绊临界）、
  2-ply/beam/MCTS。

## 复现命令

```bash
cargo build --release --offline
# 推荐权重（15 维 CEM V4）
W="skill_pt_value=2.0946,bond_value=63.0502,failure_penalty=0.9282,devpt_value=1.3652,island_bond_value=78.8849,rest_vital_value=37.2587,rest_target_vital=70.4928,tucker_value=363.8655,optional_race_value=116.6130,island_bonus=-577.4033,ticket_waste_value=945.6226,threshold_ticket_value=12.6849,eval_cliff_value=2.4496,hint_level_value=126.5577,tucker_combo_value=14.9759"
cargo run --release --offline --bin island -- batch --policy score --games 1000 --seed 42 --weights "$W"
cargo run --release --offline --bin island -- batch --policy rollout --games 200 --seed 42 --weights "$W"
# 5 速度卡组复核
cargo run --release --offline --bin island -- batch --policy score --games 1000 --seed 42 --weights "$W" \
  --deck "30311,30282,30286,30298,30317,30257" --sea-house-max 2
# 硬守门
cargo run --release --offline -p island-tools --bin island-tools -- gate
```

## 推荐权重（15 维 CEM V4）

```
skill_pt_value=2.0946,bond_value=63.0502,failure_penalty=0.9282,devpt_value=1.3652,island_bond_value=78.8849,rest_vital_value=37.2587,rest_target_vital=70.4928,tucker_value=363.8655,optional_race_value=116.6130,island_bonus=-577.4033,ticket_waste_value=945.6226,threshold_ticket_value=12.6849,eval_cliff_value=2.4496,hint_level_value=126.5577,tucker_combo_value=14.9759
```

调参：`island-tools cem --games 2000 --iters 20 --pop 24 --elite 6 --seed <2000001/2100001/2200001/2300001> --start recommended --val-games 2000 --rollout-games 200`
（四轮 warm-start，边界逐步放宽 `island_bonus -1200..600`、`ticket_waste 0..1200`、`hint_level 0..160`）。

## 待办（按优先级）

1. Race rollout 吞吐优化（当前默认 init=64、max=256 约 0.3s/局，128 搜索前旧值约 0.1s/局）。
2. 2-ply/beam/MCTS 与多卡组/继承配置验证。
3. 继续机制补全：合宿细节、支援固有 104/111、技能升级/进化、初始 Hint。
4. 若实机确认 5 速度卡组更强，按具体卡面/训练员重测并更新默认编成。
