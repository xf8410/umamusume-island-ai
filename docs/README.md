# 文档索引

本仓文档导航。规则以 `docs/mechanism.md` 为准，算法演进以 `docs/roadmap.md` 为准。

## 仓库根文档

| 文件 | 内容 |
| :--- | :--- |
| [HANDOFF.md](../HANDOFF.md) | 交接文档：当前状态、凹分配置、分数、待办与复现命令 | 余额/会话中断时优先阅读 |
| [README.md](../README.md) | 项目定位、背景动机、与 umaai-matsuri 及历史仓库关系、目录结构、快速开始、验收命令、许可证 |
| [AGENTS.md](../AGENTS.md) | 协作规则（编码前必读）：中文简洁 / 子代理 / 选型交由用户 / 做减法 / 编码前确认 / 引擎边界 / Result 优先禁 unwrap + rustdoc / deslop 测试 / Cargo 纪律 / Git 禁主动 commit-push / Agent skills |
| [ARCHITECTURE.md](../ARCHITECTURE.md) | 六 crate 拓扑依赖图、离线 / 在线数据流、各 crate 模块落点、架构硬约束 |
| [LICENSE](../LICENSE) | CC BY-NC-SA 4.0 |

## docs/ 目录

| 文件 | 内容 | 定位 |
| :--- | :--- | :--- |
| [mechanism.md](mechanism.md) | 无人岛机制建模：剧本总览 / 建设计划与设施 / 发展 Pt 与发券 / 岛训练 SS / 岛合宿 / 半年评价会 / PJ 与链接角色 / 塔克 / 固定事件与结局 | `island-core` 纯函数与数据表的建模依据；含关键数值表与「→ 建模映射」 |
| [roadmap.md](roadmap.md) | 算法演进路线图：Phase 0–3 目标 / Gate / 算法 / 学术依据；含「骏大祭 vs 无人岛」剧本差异警示 | 算法借鉴与迁移的路线图；Stop/Go 门禁 |
| [verification.md](verification.md) | 机制核对报告（机制说明 / UmaAiSharp 实包证据 / master.mdb，含 CI Android master 与 dump.cs 补核）：一致性矩阵、已修正偏差、未建模项 | 数值口径的参考依据（非独立三重验证） |
| [handwritten-iteration.md](handwritten-iteration.md) | 手写逻辑迭代、GA 调参、参考仓库做法与分数上限分析 | 策略迭代与硬守门 |
| [golden_baselines.md](golden_baselines.md) | 黄金整局快照、批量分数基线与 `island-tools gate` 硬守门 | CI/回归守门 |
| [cem-onepager.md](cem-onepager.md) | ScorePolicy 权重 CEM 调参一页结论：结果、推荐权重、接入建议 | 团队同步/评审 |
| [experiment-cem.md](experiment-cem.md) | ScorePolicy 权重 CEM 调参实验：可调参数、搜索范围、两轮结果、泛化验证与 rollout 迁移 | 实验记录与复现命令（实验仓 `umamusume-island-ai-exp`） |
| [performance.md](performance.md) | 单局耗时与批量吞吐优化记录：基线热点、已落地优化、配对测量与逐位一致验收 | 性能改造与复现命令（沿用 umaai-matsuri 优化方法） |
| [evidence-cdn-20261215/README.md](evidence-cdn-20261215/README.md) | CDN 一手证据深挖：Android master 11 表 + 失败率表、cat=375 官方文本、745 个 story 全量解密与 307 timeline 解析、逐项核对结论、`devpt_race` 口径冲突、代码侧待修偏差与证据链缺口 | 全量机制一手证据与核对报告（含原始 jsonl，可复现） |

## 阅读顺序建议

1. **新人入门**：README → AGENTS → ARCHITECTURE。
2. **写机制代码**：先读 mechanism.md 对应小节末尾的「→ 建模映射」，再动手。
3. **做算法 / 搜索**：先读 roadmap.md 第 0 节「剧本差异」，再读目标 Phase。
4. **核对数值 / 追一手证据**：先读 evidence-cdn-20261215/README.md 的结论表，按需下钻同目录 jsonl；口径歧义看 §3.2，未修偏差看 §4。

## 数值口径声明

`docs/mechanism.md` 的数值为建模基准，**以日服官方数据与实包核对结果为准**。一手核对证据见 `docs/evidence-cdn-20261215/`（CDN 原始产物解密解析）。发现偏差时先更新文档，再改代码；口径存在歧义时交用户裁定，不擅自改动。
