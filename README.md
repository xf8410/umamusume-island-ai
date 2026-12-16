# umamusume-island-ai

> 赛马娘「无人岛剧本」（**無人島へようこそ -DESIGN YOUR ISLAND-**）的可运行 AI 模拟器 + 研究仓。
> 从零起步，纯 Rust std、零外部依赖，保证 `cargo test --offline` 可复现。

---

## 1. 项目定位

本仓试图回答一个具体问题：**在无人岛剧本里，如何用一个可审计、可复现、纯 Rust 的模拟器，把决策做到接近人类顶分玩家的水平？**

围绕这个问题，本仓同时承担两种角色：

- **工程角色**：一个能离线跑完整 78 回合、输出终局评分的确定性模拟器（baseline），以及一个在线决策器（AI）。所有规则以纯函数 + 数据表实现，可被单测、可被复盘。
- **研究角色**：一个验证「风险偏好搜索 / 分位数价值估计」等前沿算法能否迁移到无人岛剧本的实验场。算法借鉴自骏大祭剧本的成熟研究，但**机制按无人岛重建**。

一句话定位：**先做机制完整、能跑完一局的基线，再在其上叠加搜索与风险裁决算法。**

## 2. 背景与动机

- 无人岛剧本与骏大祭**同为 78 回合**，但核心循环完全不同：无人岛是「建设计划 → 发展 Pt → 建设施 / 发券 → 岛训 / 岛合宿 → 半年评价会」，骏大祭是「演目 / 教诲 / 稽古 / 合宿 / 発表会」。回合数相同不代表机制相同——这正是最容易踩的混淆点。
- 历史上没有任何开源仓库实现过无人岛：`hzyhhzy/UmaAi`（UAF 剧本）、`EtherealAO/UmaAi`（女神杯）、`xulai1001/umaai-rs`（拉面 / 温泉）均不含无人岛机制。
- 因此本仓不能「移植一个现成 AI」，必须**先重建机制，再谈决策**。

**核心判断**：两份算法研究文档（`docs/roadmap.md` 中引用的 Race+D-ARC 报告与 QVN 重构方案）的底层剧本都是**骏大祭**（演目 / 教诲机制，同为 78 回合）。算法思想（CRN 配对、D-ARC 风险裁决、分位数叶估、DistTree）可以借鉴，但**作用于无人岛的状态空间与动作空间必须重新建模**。混淆两者是本仓要极力避免的陷阱。

## 3. 与 umaai-matsuri 及历史仓库的关系

| 项目 | 剧本 | 与本仓关系 |
| :--- | :--- | :--- |
| `umaai-project/umaai-matsuri` | 骏大祭（演目 / 教诲） | **哲学导师**：沿用「纯栈、零重依赖、CRN + D-ARC」路线；算法借鉴，机制不共用。 |
| `hzyhhzy/UmaAi` (UAF) | UAF | 历史参考，无无人岛实现。 |
| `EtherealAO/UmaAi` | 女神杯 | 历史参考，无无人岛实现。 |
| `xulai1001/umaai-rs` | 拉面 / 温泉 | 历史参考，无无人岛实现。 |
| **本仓** | 无人岛 | 唯一以无人岛为目标的从零实现。 |

本仓遵循 `umaai-matsuri` 的工程哲学：**纯 Rust std、零外部依赖、Result 优先禁 unwrap、提案先做减法、编码前确认方案**，但**不复用其任何剧本机制代码**（本仓没有引擎子模块）。

## 4. 目录结构

```
umamusume-island-ai/
├── Cargo.toml                 # 六 crate workspace，零外部依赖
├── README.md                  # 本文件：项目总览
├── AGENTS.md                  # 协作规则（编码前必读）
├── ARCHITECTURE.md            # 架构：crate 拓扑 / 数据流 / 硬约束
├── LICENSE                    # CC BY-NC-SA 4.0
├── docs/
│   ├── README.md              # 文档索引
│   ├── mechanism.md           # 无人岛机制建模（纯函数 / 数据表映射）
│   └── roadmap.md             # 算法演进路线图（Phase 0-3 + Gate）
├── island-core/               # 机制 / 数据 / 决策核心（无外部依赖）
├── island-sim/                # 离线模拟基线（跑完整 78 回合）
├── island-ai/                 # 在线 / 基线决策
├── island-cli/                # 命令行入口（bin = island）
├── island-tools/              # 测卡 / 复盘等外围工具
└── island-launcher/           # 发布启动器
```

六个 crate 的职责与依赖见 [ARCHITECTURE.md](ARCHITECTURE.md)。

## 5. 快速开始

> 前置：Rust 稳定版工具链（`rustup` 安装的 stable），无需联网。

```bash
# 离线构建整个 workspace（零外部依赖，不需要网络）
cargo build --release --offline

# 跑一局离线模拟（CLI 二进制名为 island）
cargo run --release --offline --bin island -- run --policy greedy --seed 12345

# 批量跑 100 局并输出分位数分布（P50/P90/P95/P99）
cargo run --release --offline --bin island -- batch --policy greedy --games 100 --seed 777

# 用 Phase 1 细化策略（用券时机感知）跑局
cargo run --release --offline --bin island -- run --policy refined --seed 777

# 导出一局决策轨迹（78 行 JSONL：动作 + 理由 + 状态快照）
cargo run --release --offline --bin island -- trace --policy refined --seed 42
cargo run --release --offline --bin island -- trace --policy refined --seed 42 --trace-file trace.jsonl

# CRN 配对比较两种策略（--a / --b 可指定任意策略）
cargo run --release --offline --bin island-tools -- compare --a race --b greedy --games 100 --seed 777

# Phase 2：1-ply Race + CRN + D-ARC 搜索策略
cargo run --release --offline --bin island -- batch --policy race --games 100 --seed 777

# 使用 CEM/GA 调参权重（推荐：GA）
cargo run --release --offline --bin island -- batch --policy score --games 1000 --seed 42 \
  --weights "skill_pt_value=2.2662,bond_value=62.6677,failure_penalty=1.0108,devpt_value=0.9822,island_bond_value=61.9420,rest_vital_value=31.2692,rest_target_vital=62.1075,tucker_value=305.8348,optional_race_value=74.1536,island_bonus=-166.1870"

# 建设优先级 / 路线（默认 根性>速度>耐力>海之家>智力>力量，熟练路线）
cargo run --release --offline --bin island -- batch --policy score --games 1000 --seed 42 \
  --priority "4,3,0,5,1,2" --route proficiency

# 硬守门：分数基线 + 确定性 + rollout 改进不变量
cargo run --release --offline -p island-tools --bin island-tools -- gate

# 查看 CLI 帮助
cargo run --release --offline --bin island -- --help
```

CLI 能跑完整 78 回合并输出终局评分、五维、5 次评价会档位与分位数分布。
`--policy` 支持 `greedy`（训练相对最弱属性）、`refined`（Phase 1 用券时机感知）、`score`（终局分即时贪心）、`rollout`（以 score 为基策略的 1-ply 确定性 Rollout）、`race`（Phase 2：1-ply Race + CRN + D-ARC）与 `random`；
`--seed` 控制确定性 RNG（同种子可复现）。`--weights` 可覆盖 `ScorePolicy` 的 10 个估值权重，`--priority` / `--route` 可覆盖建设优先级与路线。`island-core::stats` 提供 `ucvar_alpha` 等风险统计供 Phase 2 复用。

## 6. 开发验收命令

任何改动提交前，至少跑通以下命令（详见 `AGENTS.md` 的「Cargo 纪律」）：

```bash
# 1. 离线编译（不得引入外部依赖）
cargo build --offline

# 2. 全量单测
cargo test --offline --workspace

# 3. rustdoc：禁止 broken intra-doc link
RUSTDOCFLAGS="-D rustdoc::broken_intra_doc_links" cargo doc --offline --workspace --no-deps

# 4. 格式与静态检查
cargo fmt --all -- --check
cargo clippy --offline --workspace --all-targets -- -D warnings

# 5. 硬守门（分数基线/确定性/rollout 改进；CI 自动执行）
cargo run --release --offline -p island-tools --bin island-tools -- gate
```

**Phase 0 验收标准**：`island-sim` 能在纯函数规则下跑完整 78 回合状态机，输出一局终局评分；规则表与机制文档一致。

## 7. 开发阶段（Roadmap 摘要）

| 阶段 | 目标 |
| :--- | :--- |
| Phase 0 | 机制完整优先：78 回合状态机 + 全部无人岛机制纯函数 / 数据表 + baseline 跑完一局输出终局评分。 |
| Phase 1 | 补全决策细化（岛训 / 建设 / 券管理的启发式与搜索细化）。 |
| Phase 2 | 移植 Race + CRN + D-ARC 搜索（风险偏好裁决）。 |
| Phase 3 | QVN 分位数叶估 / DistTree / 冲顶算法研究。 |

每阶段的 Gate 门槛、对应算法与学术依据见 [docs/roadmap.md](docs/roadmap.md)。

## 8. 许可证

[CC BY-NC-SA 4.0](LICENSE)（署名 - 非商业性使用 - 相同方式共享 4.0 国际）。

- 允许：在非商业前提下复制、修改、再发布，需署名并以相同许可共享。
- 禁止：任何商业性使用。

---

*本仓从零起步。规则以日服官方数据与实包核对结果为准；`docs/mechanism.md` 中的数值表是建模依据，遇到官方更新以官方为准。*
