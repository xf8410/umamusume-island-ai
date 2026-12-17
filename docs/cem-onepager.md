# 无人岛 AI · ScorePolicy 权重 CEM 调参结论（一页版）

**一句话结论**：把 `ScorePolicy` 的 10 个估值常数参数化并用 CEM + GA 在固定种子上搜索后，终局均值稳定提升约 **+6.2%（score）** / **+2.7%（rollout）**；建设优先级也完成全排列扫描并更新默认，已在主仓落地。

## 做了什么

- 新增 `ScoreWeights`（10 个可调权重，默认值与原硬编码常数逐项一致），`ScorePolicy` 与 `RolloutPolicy` 支持自定义权重，CLI 提供 `--weights`。
- 新增 `island-tools cem` / `ga`：交叉熵与遗传算法黑箱调参（`pop=24, elite=6, iters=20`），目标为固定种子集上的平均终局分；训练集与验证集使用不同种子主键。
- 新增 `island-tools compare --a-weights/--b-weights`：任意两套权重的同种子 CRN 配对比较。

## 调参结果（默认编成，Release，5 核）

| 场景 | 默认权重 | 调参权重 | 提升 |
| :--- | ---: | ---: | ---: |
| score，seed 42 × 1000 局 | 44,328.4 | **47,859.9** | +3,531.5 |
| score，seed 777 × 2000 局 | 44,358.9 | **47,911.0** | +3,552.1 |
| score，seed 20260000 × 2000 局 | 43,981.9 | **46,600.8** | +2,618.9 ± 43.7 |
| rollout，seed 42 × 200 局 | 49,760.1 | **51,165.8** | +1,405.7 |
| rollout，seed 777 × 200 局 | 49,800.9 | **51,317.5** | +1,516.6 |

- 分位数（seed 777，score）：P50 43,852 → 46,661；P90 46,640 → 49,060；P95 47,565 → 49,766；P99 49,008 → 51,124。
- CEM 三轮（1000/1500/2000 局，种子 500000/900001/1300001）均收敛到 **~46.5k 平台**；GA 再找到 +75~92 分的点（4 个独立种子配对 z≈4）。
- 后续补上海之家 type104「友情设施数 → 全属性 25/65/70/75/80%」岛训加成，score 推荐升至 **47,801**、rollout 推荐升至 **52,318**；5 速度卡组因只有 1 个友情设施无法触发该加成。

## 权重选择

最终推荐 GA 权重（相对 CEM 的 W2 在 4 个独立种子上 +75~92 分，rollout 不劣）：

```
skill_pt_value=2.0946,bond_value=63.0502,failure_penalty=0.9282,devpt_value=1.3652,island_bond_value=78.8849,rest_vital_value=37.2587,rest_target_vital=70.4928,tucker_value=363.8655,optional_race_value=116.6130,island_bonus=-577.4033,ticket_waste_value=945.6226,threshold_ticket_value=12.6849,eval_cliff_value=2.4496,hint_level_value=126.5577,tucker_combo_value=14.9759
```

CEM 三组 W1/W2/W3 在 score 上差异 <0.1%（合并 7000 局配对 W3−W2=+13.8±16.0），rollout 上 W2 最稳；GA 在此基础上再进一步。调参方向：更重视羁绊与技能 Pt、失败率惩罚更高、休息目标线更高、塔克外出略增、可选赛略降。

## 是否可以接入主仓库

**已接入主仓。** 实验仓相对主仓只改了策略权重参数化、建设方案可配置、CLI 参数、CEM/GA/配对工具、硬守门与文档；默认权重行为不变，默认建设优先级更新为扫描后的更优序（+30 分量级）。推荐权重通过 `--weights` 或 `ScoreWeights::RECOMMENDED` 使用。

## 复现

```bash
cargo run --release --offline --bin island -- batch --policy score --games 1000 --seed 42 \
  --weights "skill_pt_value=2.0946,bond_value=63.0502,failure_penalty=0.9282,devpt_value=1.3652,island_bond_value=78.8849,rest_vital_value=37.2587,rest_target_vital=70.4928,tucker_value=363.8655,optional_race_value=116.6130,island_bonus=-577.4033,ticket_waste_value=945.6226,threshold_ticket_value=12.6849,eval_cliff_value=2.4496,hint_level_value=126.5577,tucker_combo_value=14.9759"

cargo run --release --offline --bin island-tools -- cem \
  --games 2000 --iters 20 --pop 24 --elite 6 --seed 1300001 --val-games 2000 --rollout-games 200
```

完整实验记录见 `docs/experiment-cem.md` 与 `docs/handwritten-iteration.md`。
