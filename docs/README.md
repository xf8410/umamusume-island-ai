# 文档索引

本仓文档导航。规则以 `docs/mechanism.md` 为准，算法演进以 `docs/roadmap.md` 为准。

## 仓库根文档

| 文件 | 内容 |
| :--- | :--- |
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

## 阅读顺序建议

1. **新人入门**：README → AGENTS → ARCHITECTURE。
2. **写机制代码**：先读 mechanism.md 对应小节末尾的「→ 建模映射」，再动手。
3. **做算法 / 搜索**：先读 roadmap.md 第 0 节「剧本差异」，再读目标 Phase。

## 数值口径声明

`docs/mechanism.md` 的数值为建模基准，**以日服官方数据与实包核对结果为准**。发现偏差时先更新文档，再改代码。
