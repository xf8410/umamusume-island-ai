# 无人岛 AI 交接（2026-12-16）

## 当前状态

- 仓库：`xf8410/umamusume-island-ai`（实验仓 `umamusume-island-ai-exp` 同步）
- 最近提交：`e46d703 feat: 建设方案可配置 + GA 调参 + 分数硬守门` 之后的海之家/卡组修正见最新提交
- CI：fmt / clippy / doc / release test / `island-tools gate` 全绿
- 当前最好稳定成绩（seed 42，默认配置）：score 推荐 **47,801.1**（1000 局）；
  rollout 推荐 **52,317.9**（200 局）；rollout 单局黄金快照 50,666
- 已补上海之家 type104 岛训加成：友情设施数 2/3/4/5/6 → 全属性 25/65/70/75/80%；
  这是本轮最大增幅（score +1,067、rollout +1,927）。
- Race 已启用中位数护栏（相对纯均值首选的配对差分中位数软罚，μ=6，δ=0.15σ/150），
  默认搜索从 64 提升到 128（16 rollout × 8 候选）。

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
- 10 个即时估值权重（CEM 三轮 + GA）已收敛到约 46.7k；建设优先级在海之家 Lv2 下
  重新扫描 1440 种组合，当前默认排名 7，候选相对默认仅 +9~50 且多数不显著。
- 下一步提升主要来自：机制补全（岛训 headcount/type104、合宿细节、支援固有 104/111、
  初始 Hint、技能升级/进化）、手写长期逻辑（Hint 期望、训练等级升级、券浪费、羁绊临界）、
  2-ply/beam/MCTS。

## 复现命令

```bash
cargo build --release --offline
# 推荐权重（GA）
W="skill_pt_value=2.2662,bond_value=62.6677,failure_penalty=1.0108,devpt_value=0.9822,island_bond_value=61.9420,rest_vital_value=31.2692,rest_target_vital=62.1075,tucker_value=305.8348,optional_race_value=74.1536,island_bonus=-166.1870"
cargo run --release --offline --bin island -- batch --policy score --games 1000 --seed 42 --weights "$W"
cargo run --release --offline --bin island -- batch --policy rollout --games 200 --seed 42 --weights "$W"
# 5 速度卡组复核
cargo run --release --offline --bin island -- batch --policy score --games 1000 --seed 42 --weights "$W" \
  --deck "30311,30282,30286,30298,30317,30257" --sea-house-max 2
# 硬守门
cargo run --release --offline -p island-tools --bin island-tools -- gate
```

## 待办（按优先级）

1. 补岛训 `headcount_multiplier_bps` 与 `type104 friendFacilities`，再补支援固有 104/111、技能升级。
2. 扩手写旋钮：`hint_value`、`level_up_value`、`ticket_waste_value`、`bond_proximity`，用 GA/CEM 搜。
3. 2-ply/beam/MCTS 与多卡组/继承配置验证。
4. 若实机确认 5 速度卡组更强，按具体卡面/训练员重测并更新默认编成。
