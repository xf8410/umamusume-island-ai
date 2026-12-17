# 实验：ScorePolicy 权重 CEM 调参

## 1. 目的

`ScorePolicy` 原先有多处写死的估值常数（技能 Pt 2.0、羁绊 25.0、休息体力 15.0、
塔克 220.0 等）。本实验把这些常数抽成 `ScoreWeights`（默认值逐项复现原行为），
再用无梯度的交叉熵方法（CEM）在固定种子集上直接搜索均值终局分最优的权重组合，
并检查它在未参与调参的种子上是否泛化、在 `rollout` 基策略上是否同样有效。

## 2. 实现

- 核心：`island-core::search::ScoreWeights`（10 个可调参数），`ScorePolicy` 持有权重。
  `ScoreWeights::parse("k=v,...")` 支持 CLI 复现；默认值与调参前完全一致。
- 策略：`RolloutPolicy::with_weights` 与 CLI `--policy score|rollout --weights "..."`
  可对调参后的权重做配对验证。
- 工具：`island-tools cem` 实现 CEM：
  - 种群 `pop=24`、精英 `elite=6`、迭代 `iters=20`；
  - 每轮把当前均值也加入候选，保证全局最优不退化；
  - 标准差下限为搜索区间的 1%，避免过早塌缩；
  - 目标函数为固定种子集上的均值终局分；策略评估是确定性的，因此无需重复采样；
  - 训练集与验证集使用不同种子主键。
- 对比：`island-tools compare` 新增 `--a-weights` / `--b-weights`，可对任意两套
  `ScoreWeights`（score / rollout 策略）做同种子 CRN 配对差与标准误。

## 3. 参数范围与 CEM 权重（W2）

> 本节保留 CEM 第二轮的 W2 作为历史基线；最终推荐权重已更新为 GA 的 W4，见 §5.3。

| 参数 | 默认 | 搜索范围 | 调参后（W2） |
| :--- | ---: | ---: | ---: |
| `skill_pt_value` | 2.0 | 1.0 – 4.0 | 2.9087 |
| `bond_value` | 25.0 | 0.0 – 80.0 | 47.0340 |
| `failure_penalty` | 0.5 | 0.0 – 1.2 | 0.7695 |
| `devpt_value` | 0.4 | 0.0 – 1.5 | 0.3997 |
| `island_bond_value` | 15.0 | 0.0 – 80.0 | 22.0284 |
| `rest_vital_value` | 15.0 | 0.0 – 60.0 | 38.6223 |
| `rest_target_vital` | 50.0 | 20.0 – 90.0 | 63.0866 |
| `tucker_value` | 220.0 | 0.0 – 700.0 | 255.5432 |
| `optional_race_value` | 140.0 | 0.0 – 500.0 | 105.3301 |
| `island_bonus` | 0.0 | -200.0 – 600.0 | 81.1053 |

最终权重字符串：

```
skill_pt_value=2.9087,bond_value=47.0340,failure_penalty=0.7695,devpt_value=0.3997,island_bond_value=22.0284,rest_vital_value=38.6223,rest_target_vital=63.0866,tucker_value=255.5432,optional_race_value=105.3301,island_bonus=81.1053
```

方向性解读：更重视羁绊与技能 Pt，失败率惩罚更高、休息阈值更高（更积极保体力），
塔克外出略增，可选赛略降，岛训附加正估值。第二轮 CEM（不同种子、1500 局训练集）
得到与第一轮不同的参数点，但验证均值几乎相同（46,551 vs 46,587），说明处于同一
较宽的近优平台，而非对训练种子的过拟合。

## 4. 结果（Release，5 核）

训练命令（第二轮）：

```bash
cargo run --release --offline --bin island-tools -- cem \
  --games 1500 --iters 20 --pop 24 --elite 6 --seed 900001 \
  --val-games 2000 --rollout-games 200
```

### 4.1 验证集（2000 局）

| 种子 | 策略 | 默认均值 | 调参均值 | 配对差 | 胜 / 负 |
| :--- | :--- | ---: | ---: | ---: | ---: |
| 777 | score | 43,920.1 | **46,586.8** | +2,666.7 ± 43.9 | 1829 / 171 |
| 20260000 | score | 43,918.1 | **46,519.1** | +2,601.0 ± 42.8 | — |

分位数（seed=777，score）：P50 43,876 → 46,586；P90 46,637 → 48,978；
P95 47,500 → 49,773；P99 48,776 → 50,880。

### 4.2 额外未参与调参/验证的种子（1000 局）

| 种子 | 默认均值 | 调参均值 | 增量 |
| :--- | ---: | ---: | ---: |
| 42 | 43,983.3 | 46,572.8 | +2,589.5 |
| 12345 | 44,046.1 | 46,644.6 | +2,598.5 |
| 999999 | 43,908.5 | 46,544.5 | +2,636.0 |

### 4.3 迁移到 rollout 基策略

`RolloutPolicy` 以 `ScorePolicy` 为基策略，调参权重直接作用于其 rollout 估值。

| 种子 / 局数 | 默认均值 | 调参均值 | 增量 |
| :--- | ---: | ---: | ---: |
| 777 / 200 | 48,878.5 | **50,136.4** | +1,257.8 ± 92.6 |
| 42 / 500 | 48,729.5 | **50,056.0** | +1,326.5 |

## 5. 第三轮 CEM（新训练集与种子）

### 5.1 训练设置与收敛

为确认前两轮的近优平台不是训练集偶然，第三轮同时更换训练种子与训练集规模：
`--games 2000 --seed 1300001`（前两轮分别为 1000/1500 局、种子 500000/900001），
`--iters 20 --pop 24 --elite 6 --val-games 2000 --rollout-games 200`。

训练集均值 43,862.8 → 46,566.3（+2,703.5），第 9 轮已到 46,553，之后 11 轮仅在
+13 分内波动，说明搜索已收敛到平台区；验证集（seed=777，2000 局）为 46,554.8，
与训练集相差仅 11.5 分，基本没有过拟合。

第三轮权重（W3）：

```
skill_pt_value=2.2625,bond_value=26.8537,failure_penalty=0.7275,devpt_value=0.1772,island_bond_value=23.2949,rest_vital_value=31.3842,rest_target_vital=70.2495,tucker_value=199.6112,optional_race_value=35.9006,island_bonus=-74.4069
```

### 5.2 三组权重的交叉对比

用 `island-tools compare --a score --b score --a-weights ... --b-weights ...`
做同种子 CRN 配对（每组 1000 局），`a − b` 均值 ± 标准误：

| 种子 | W3 − W2 | W3 − W1 | W2 − W1 |
| :--- | ---: | ---: | ---: |
| 777 | +12.4 ± 42.1 | +38.6 ± 43.9 | +26.3 ± 41.3 |
| 20260000 | +22.8 ± 42.1 | +44.1 ± 42.8 | +21.4 ± 37.2 |
| 42 | +33.6 ± 41.5 | +63.3 ± 43.2 | +29.7 ± 39.4 |
| 12345 | −24.4 ± 40.9 | +42.4 ± 41.5 | +66.9 ± 39.2 |
| 999999 | +40.7 ± 43.4 | +35.4 ± 44.9 | −5.3 ± 38.4 |
| 314159 | −8.4 ± 42.3 | +80.6 ± 44.5 | +89.0 ± 40.1 |
| 8675309 | +20.7 ± 42.5 | +24.8 ± 45.4 | +4.1 ± 39.1 |
| 合并 7000 局 | +13.8 ± 16.0 | +47.0 ± 16.3 | +33.2 ± 15.3 |

（合并标准误 = 单种子标准误 / √7。）

三组权重在 score 上差异极小：均值分别为默认 43,943.7、W1 46,543.9、
W2 46,577.0、W3 46,590.9（7 种子 × 1000 局）。W3 相对 W1 的 +47 约 3σ，但幅度
只有 0.1%；W3 相对 W2 的 +13.8 不足 1σ。说明 CEM 找到的是一整片宽平台，具体
参数点并不敏感。

再把三组权重作为 `rollout` 基策略复核（`--a rollout --b rollout`）：

| 种子 / 局数 | W3 均值 | W2 均值 | W3 − W2 |
| :--- | ---: | ---: | ---: |
| 42 / 500 | 49,928.1 | **50,056.0** | −127.9 ± 47.1 |
| 777 / 200 | 49,976.5 | **50,136.4** | −159.9 ± 67.2 |
| 314159 / 200 | 49,804.2 | **49,943.8** | −139.7 ± 74.9 |

W3 在 rollout 上一致低于 W2（三个种子均为负，约 2σ），且对默认基线的提升也略小
（seed 42：W3 +1,198.6 ± 61.0，W2 +1,326.5 ± 62.3）。原因是 rollout 会反复调用
基策略估值，`devpt_value`、`island_bonus`、`optional_race_value` 等参数的微小差异
会被长程展开放大；W3 把 `devpt_value` 压到 0.18、`island_bonus` 调成负值，削弱了
基策略对发展 Pt 和岛训的偏好。

CEM 阶段结论：
- **score 场景**：W2 与 W3 等价（差异不显著），任选其一都可；
- **rollout 场景**：W2 更稳；
- CEM 三轮复现（不同训练集/种子）都落在约 46.5k 的同一平台，确认调参收益
  +2.6k 是真实且可泛化的，但平台内选点需用 rollout 下游指标裁决。

### 5.3 GA 调参与推荐权重更新

为验证 CEM 的平台是否受算法限制，新增 `island-tools ga`（锦标赛选择 + 算术交叉 +
高斯变异 + 精英保留），使用与 CEM 相同的搜索空间与独立验证种子块。

训练：`--games 2000 --seed 1500001 --iters 20 --pop 24 --elite 6`，
训练集 44,024.1 → 46,737.5（+2,713.4）。GA 权重（W4）：

```
skill_pt_value=2.2662,bond_value=62.6677,failure_penalty=1.0108,devpt_value=0.9822,island_bond_value=61.9420,rest_vital_value=31.2692,rest_target_vital=62.1075,tucker_value=305.8348,optional_race_value=74.1536,island_bonus=-166.1870
```

GA（W4）相对 CEM 的 W2，在 4 个独立种子上同种子配对（各 5000 局）：

| 种子 | W4 − W2 |
| :--- | ---: |
| 42 | +82.7 ± 19.4 |
| 777 | +92.5 ± 19.8 |
| 314159 | +82.7 ± 19.6 |
| 12345 | +75.0 ± 19.5 |

四个种子方向一致、z≈4；rollout 上 W4 − W2 = +17.2 ± 46.6（seed 42，500 局）与
+136.9 ± 75.7（seed 777，200 局），不劣且略升。因此把 `ScoreWeights::RECOMMENDED`
更新为 GA 权重。相对默认权重：score +2,720.9（seed 42 × 1000）、rollout +1,297.6
（seed 42 × 200）。

### 5.4 15 维机制特征 CEM 四轮 warm-start（2026-12-17）

用户修复机制后，`ScoreWeights` 扩展为 15 维（新增 `ticket_waste_value` /
`threshold_ticket_value` / `eval_cliff_value` / `hint_level_value` / `tucker_combo_value`）。
以旧推荐权重为起点、四轮 warm-start（`--start recommended`，训练 seed
2000001/2100001/2200001/2300001，各 2000 局，20 代 24 种群），逐步放宽边界
（island_bonus -1200..600、ticket_waste 0..1200、hint_level 0..160）：

| 轮次 | 相对上一轮 score（4 种子配对均值） | rollout（seed 42/777） |
| :--- | ---: | ---: |
| V1 vs 旧推荐 | +208 | — |
| V2 vs V1 | +269 | — |
| V3 vs V2 | +340 | +306 ~ +324 |
| V4 vs V3 | +104 | +37 ~ +90 |

最终 V4（`ScoreWeights::RECOMMENDED`）：score 默认 44,328.4 → **47,859.9**（seed 42 × 1000），
rollout 默认 49,760.1 → **51,165.8**（seed 42 × 200）；验证 seed 777 2000 局
47,911.0、seed 20260000 2000 局 47,896.7。权重字符串见 HANDOFF.md 或 `ScoreWeights::RECOMMENDED`。

## 6. 复现

```bash
# 第三轮 CEM（结果可逐位复现）
cargo run --release --offline --bin island-tools -- cem \
  --games 2000 --iters 20 --pop 24 --elite 6 --seed 1300001 \
  --val-games 2000 --rollout-games 200

# 权重配对对比（任意两套权重）
cargo run --release --offline --bin island-tools -- compare \
  --a rollout --b rollout --games 500 --seed 42 \
  --a-weights "skill_pt_value=2.2625,bond_value=26.8537,failure_penalty=0.7275,devpt_value=0.1772,island_bond_value=23.2949,rest_vital_value=31.3842,rest_target_vital=70.2495,tucker_value=199.6112,optional_race_value=35.9006,island_bonus=-74.4069" \
  --b-weights "skill_pt_value=2.9087,bond_value=47.0340,failure_penalty=0.7695,devpt_value=0.3997,island_bond_value=22.0284,rest_vital_value=38.6223,rest_target_vital=63.0866,tucker_value=255.5432,optional_race_value=105.3301,island_bonus=81.1053"

# GA 调参
cargo run --release --offline --bin island-tools -- ga \
  --games 2000 --iters 20 --pop 24 --elite 6 --seed 1500001 \
  --val-games 2000 --rollout-games 200

# 推荐权重（GA）score / rollout 复核
cargo run --release --offline --bin island -- batch --policy score --games 1000 --seed 42 \
  --weights "skill_pt_value=2.2662,bond_value=62.6677,failure_penalty=1.0108,devpt_value=0.9822,island_bond_value=61.9420,rest_vital_value=31.2692,rest_target_vital=62.1075,tucker_value=305.8348,optional_race_value=74.1536,island_bonus=-166.1870"
cargo run --release --offline --bin island -- batch --policy rollout --games 200 --seed 42 \
  --weights "skill_pt_value=2.2662,bond_value=62.6677,failure_penalty=1.0108,devpt_value=0.9822,island_bond_value=61.9420,rest_vital_value=31.2692,rest_target_vital=62.1075,tucker_value=305.8348,optional_race_value=74.1536,island_bonus=-166.1870"
```

## 7. 注意

- 权重是在默认编成（6 张支援卡）与默认配置下调出的；换卡组后需重新调参或先验证。
- CEM 只覆盖 `ScorePolicy` 的即时估值权重，不改变机制、动作空间与发牌逻辑。
- 下一步可尝试：把调参权重接入 `race` 的基策略与候选评估；对 `rollout` 的 2-ply/beam
  做搜索；以及继续补齐机制保真项。
