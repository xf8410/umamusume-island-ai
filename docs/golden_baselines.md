# 黄金基线与硬守门

本仓的「硬守门」由两层组成：固定种子的**整局黄金快照**（精确到分）与批量**分数基线**（均值下界）。
机制、评分或策略改动导致位移时，必须重录并在本文记录原因；CI 会自动执行第二层。

## 1. 黄金整局快照（`island-ai/tests/golden.rs`）

| 测试 | 策略 / 权重 | seed | 终局分 | 五维 | 技能 Pt | 动作（训练/岛训/合宿） |
| :--- | :--- | ---: | ---: | --- | ---: | --- |
| `golden_score_default_seed42` | score / 默认 | 42 | **45,077** | `[1606, 1519, 1650, 1334, 1300]` | 5,726 | 34 / 11 / 13 |
| `golden_rollout_recommended_seed42` | rollout / 推荐（GA） | 42 | **48,923** | `[1722, 1488, 1732, 1299, 1300]` | 5,819 | 30 / 12 / 12 |

快照用于发现「机制公式改动」「评分口径改动」「策略行为漂移」。若改动是有意的，
更新测试中的数值并在下方「重抓历史」写一行原因与幅度；不得为了让测试通过而回退正确机制。

## 2. 批量分数基线（`bench/baselines.txt` + `island-tools gate`）

| 标签 | 策略 | 权重 | seed × 局数 | 当前均值 | 下界 |
| :--- | :--- | :--- | ---: | ---: | ---: |
| `score_default` | score | 默认 | 42 × 1000 | 44,014.9 | 43,850 |
| `score_recommended` | score | 推荐（GA） | 42 × 1000 | 46,734.1 | 46,550 |
| `rollout_default` | rollout | 默认 | 42 × 200 | 48,994.8 | 48,800 |
| `rollout_recommended` | rollout | 推荐（GA） | 42 × 200 | 50,391.3 | 50,200 |

`gate` 另外检查三项不变量：

1. **确定性**：同种子同策略连续两次 50 局逐局一致；
2. **rollout 改进**：1-ply rollout 在 20 局上不劣于其 `score` 基策略；
3. **推荐权重正向**：推荐权重相对默认权重均值必须为正（当前 +2,780.1）。

运行：

```bash
cargo build --release --offline
cargo run --release --offline -p island-tools --bin island-tools -- gate
# 可选：自定义基线路径与容差
cargo run --release --offline -p island-tools --bin island-tools -- gate \
  --baselines bench/baselines.txt --tol 0.005
```

CI 的 `ci.yml` 在 release 测试后自动执行 `gate`，失败即红。

## 3. 重抓历史

- 2026-12-16：首次建立黄金快照与 `gate`。建设优先级由旧序
  `[3,4,0,5,1,2]` 改为 `[4,3,0,5,1,2]`（根性 > 速度 > 耐力 > 海之家 > 智力 > 力量）；
  海之家按凹分口径默认最高 Lv2（`--sea-house-max 2`），相对 Lv3 在 seed 42 上
  score +61.7、rollout +199.6；推荐权重由 CEM 的 W2 换为 GA 的 W4。
  当前基线：score 默认 44,014.9 / 推荐 46,734.1；rollout 默认 48,994.8 / 推荐 50,391.3。
