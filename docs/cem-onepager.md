# 无人岛 AI · ScorePolicy 权重 CEM 调参结论（一页版）

**一句话结论**：把 `ScorePolicy` 的 10 个估值常数参数化并用 CEM 在固定种子上搜索后，终局均值稳定提升约 **+6%（score）** / **+2.6%（rollout）**，在 7 个未参与调参的种子上全部复现，可以接入主仓库。

## 做了什么

- 新增 `ScoreWeights`（10 个可调权重，默认值与原硬编码常数逐项一致），`ScorePolicy` 与 `RolloutPolicy` 支持自定义权重，CLI 提供 `--weights`。
- 新增 `island-tools cem`：交叉熵黑箱调参（`pop=24, elite=6, iters=20`），目标为固定种子集上的平均终局分；训练集与验证集使用不同种子主键。
- 新增 `island-tools compare --a-weights/--b-weights`：任意两套权重的同种子 CRN 配对比较。

## 调参结果（默认编成，Release，5 核）

| 场景 | 默认权重 | 调参权重 | 提升 |
| :--- | ---: | ---: | ---: |
| score，seed 777 × 2000 局 | 43,920.1 | **46,586.8** | +2,666.7 ± 43.9 |
| score，seed 20260000 × 2000 局 | 43,918.1 | **46,519.1** | +2,601.0 ± 42.8 |
| score，7 个独立种子 × 1000 局（合并） | 43,943.7 | **46,577.0** | 全部种子 +2.58k ~ +2.67k |
| rollout，seed 777 × 200 局 | 48,878.5 | **50,136.4** | +1,257.8 ± 92.6 |
| rollout，seed 42 × 500 局 | 48,729.5 | **50,056.0** | +1,326.5 ± 62.3 |

- 分位数（seed 777，score）：P50 43,876 → 46,586；P90 46,637 → 48,978；P95 47,500 → 49,773；P99 48,776 → 50,880。
- 三轮 CEM 换用不同训练集与种子（1000/1500/2000 局，种子 500000/900001/1300001）均收敛到 **~46.5k 同一平台**，第三轮训练/验证仅差 11.5 分，无过拟合。

## 权重选择

推荐第二组（W2），score 与 W3 等价、rollout 上更稳：

```
skill_pt_value=2.9087,bond_value=47.0340,failure_penalty=0.7695,devpt_value=0.3997,island_bond_value=22.0284,rest_vital_value=38.6223,rest_target_vital=63.0866,tucker_value=255.5432,optional_race_value=105.3301,island_bonus=81.1053
```

三组对比（score，7 种子合并 7000 局配对）：W3 − W2 = +13.8 ± 16.0，W3 − W1 = +47.0 ± 16.3，均在 ±0.1% 内；rollout 上 W3 比 W2 低 128~160（三个种子一致）。调参方向：更重视羁绊与技能 Pt、失败率惩罚更高、休息目标线更高、塔克外出略增、可选赛略降。

## 是否可以接入主仓库

**可以，低风险。** 实验仓相对主仓只改了策略权重参数化、CLI 参数、CEM/配对工具与文档，没有改模拟器、机制或默认行为（默认权重下结果逐位不变，不劣于主仓基线）。接入后可用 `--weights` 复现 W2 收益；若需要让默认 `score`/`rollout` 直接吃满收益，可再把 W2 设为默认权重（单独提交验证）。

## 复现

```bash
cargo run --release --offline --bin island -- batch --policy score --games 1000 --seed 42 \
  --weights "skill_pt_value=2.9087,bond_value=47.0340,failure_penalty=0.7695,devpt_value=0.3997,island_bond_value=22.0284,rest_vital_value=38.6223,rest_target_vital=63.0866,tucker_value=255.5432,optional_race_value=105.3301,island_bonus=81.1053"

cargo run --release --offline --bin island-tools -- cem \
  --games 2000 --iters 20 --pop 24 --elite 6 --seed 1300001 --val-games 2000 --rollout-games 200
```

完整实验记录见 `docs/experiment-cem.md`。
