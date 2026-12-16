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

## 3. 参数范围与最终权重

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

## 5. 复现

```bash
# score 调参复核
cargo run --release --offline --bin island -- batch --policy score --games 1000 --seed 42 \
  --weights "skill_pt_value=2.9087,bond_value=47.0340,failure_penalty=0.7695,devpt_value=0.3997,island_bond_value=22.0284,rest_vital_value=38.6223,rest_target_vital=63.0866,tucker_value=255.5432,optional_race_value=105.3301,island_bonus=81.1053"

# rollout 调参复核
cargo run --release --offline --bin island -- batch --policy rollout --games 500 --seed 42 \
  --weights "skill_pt_value=2.9087,bond_value=47.0340,failure_penalty=0.7695,devpt_value=0.3997,island_bond_value=22.0284,rest_vital_value=38.6223,rest_target_vital=63.0866,tucker_value=255.5432,optional_race_value=105.3301,island_bonus=81.1053"
```

## 6. 注意

- 权重是在默认编成（6 张支援卡）与默认配置下调出的；换卡组后需重新调参或先验证。
- CEM 只覆盖 `ScorePolicy` 的即时估值权重，不改变机制、动作空间与发牌逻辑。
- 下一步可尝试：把调参权重接入 `race` 的基策略与候选评估；对 `rollout` 的 2-ply/beam
  做搜索；以及继续补齐机制保真项。
