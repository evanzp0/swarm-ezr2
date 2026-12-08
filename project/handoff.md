# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/specifier（20261208 两轮改判落账轮）——已完成**
> 路径：specifier ✓ → coder ✓ → … → specifier（v1.70 UI 修订轮）✓ → coder（树进度列 bug 修复轮）✓ → coder（目录行选中集聚合轮）✓ → cleaner（基线复查轮）✓ → **specifier（本轮）** ✓
> 会话：six-pack-specifier-20261208-d109-rejudge-accounting（上游交接 = handoff.md 历史总账 + 操作者 chat 指令「执行 six-pack/specifier，解决遗留和待办问题；ezr 不需要兼容旧的版本；根据设计合理性自主决策，不应有待办和遗留」；任务定性 = handoff 移交口径「规格面 D109③⑤ 对齐 + ezr-demo 同构评估 + verify_v166 裁决」）
> 环境：**RUSTUP_TOOLCHAIN=nightly-2026-12-07**（1.102.0-nightly d25cb0721，与交接基线同 train 同 commit；rustup 经 rsproxy 镜像装 stable 1.100.1 后补装钉定 nightly，rust-toolchain.toml 未动）；bb v1.13.231（.tools/bin/bb + ~/.local/bin 符号链接桥接，APS 仓库 clone 于 .tools/Acceptance-Pipeline-Specification）；QA runner 依赖 pyte 0.8.2 / wcwidth 0.6.0 / libtorrent 2.1.3（pip 阿里源）在位；PMD/java 21 本轮未用（无 DRY 扫描需求，交接基线口径沿袭）；前台串行口径全程沿袭
> 本轮改动面：产品端 ezr **零改动**（产品实现 D109③⑤ 已先行同步且复验）；改动 = 规格三层落账 4 文件 + ezr-demo 同构 3 源文件 + demo docs 1 文件 + demo PTY 脚本 2 文件。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 + BT 引擎 + TUI）。需求权威 = `mission.md`（v1.71）+ `mission/phase-02.md`（v1.27）+ `mission/phase-01.md`（v1.59）+ `mission/phase-05.md`（v1.6）；**ezr 不做旧版本兼容（操作者钦定沿袭，本轮操作者指令重申）**。
- D109③⑤ 两轮改判（操作者 20261208 两条 bug 指令）本轮落账为权威口径：③树进度列文件行 = done piece ∩ 文件字节范围几何交集（Σ 选中文件交集 = 任务 downloaded，recompute_downloaded 同源）；⑤目录行 = 子树选中文件已下载合计 ÷ 子树选中文件 size 合计（未选剔出分子分母，qBt recalculateProgress 口径；分母 0 → 100.0% 空臂）。D109 其余条款（①添加框不渲染/②磁盘态/④未选恒 0/⑥列形态/⑦size 列显子树全部）与 D110 沿袭有效。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| （历轮至 cleaner 基线复查轮） | 规格三层 + 产品端实现 + 五轮 bug 修复 + 测试基建迁移 + 变异加固 + runner 交付 + ⑱⑨ 收口 + v1.70 UI 修订三层交付 + 树进度列真实 piece 分布轮 + 目录行选中集聚合轮 + 基线复查清理轮 | 已交付（历轮 handoff 归档） | 全量 2570P/0F + clippy 0 + QA-MB-14 P（cleaner 轮对账口径） |
| **specifier（本轮，20261208 两轮改判落账轮）** | 规格面落账 4 文件（features/08 v1.54 场景 14 判据修订 + qa/08 v1.54 QA-MB-14 用例表落行 + phase-02 v1.27 注记 + FR-02-03 v1.18 行内注记 + mission.md v1.71 注记）+ ezr-demo 同构 3 源文件（bt_progress_map 几何交集 / 目录行选中集聚合 + 空分母臂 / 按钮裁剪死分支删除）+ demo docs v1.71 修订段 + verify_v166 修复（块大小 D105 适配 + D1 恢复臂确定性重构）+ verify_v170 文案同步 | 已交付 | features/08 APS dry-check exit 0 + QA-MB-14 P（47.9s）+ 产品端 2570P/0F（零改动基线复现）+ demo 95P/0F + clippy 0 + fmt clean + PTY v166/v167/v168/v170 全过 |

### 遗留受限项（当前有效）
- **② CPD 存量（沿袭，本轮零产品源码改动口径不变）**：rust **244 组** + python **63 组**（登记基线 252/68 为更早轮口径）；产品克隆零新增、python 零新增。
- **⑦ CRAP 存量（沿袭，口径不变）**：CRAP>6 全表 **313** = ACTIONABLE（cov<1）159 + REG(cov=1) 47；comp≥7 且 cov<1 的 107 点为测试不可收敛集；存量热点 TOP：trackpool.rs:413（CRAP=187）、mouse.rs:178（77.09）、ezr-proxy.rs:271（74.35）、bt/engine/mod.rs:281（70.07）——归 architect/hardender 轮收敛。
- **变异点登记（沿袭，口径不变）**：scan 计数 app/bt_dialog.rs=175、ui/bt_dialog.rs=182、app/mod.rs=69；>100 两文件的模块边界裁决与拆分收益归 architect（rust.md §7）。
- **fixture 共享化专项（沿袭）**：3 组测试 idiom 克隆消除归专项统一裁决（architect 轮）。
- **④ 单流降级路径不感知代理热切（沿袭登记）**：不变，实际影响面 ≈ 0。
- **⑰ HT-10 稀疏 S（沿袭登记）**：口径不变。
- **规格面口径漂移：已销项（本轮）**——features/08 场景 14 与 qa/08 QA-MB-14 已按 D109③⑤ 落账（可执行 runner 先行同步口径与文档面现已一致）。
- **ezr-demo 镜像同构：已销项（本轮）**——两轮改判 + 死分支删除同构落地（demo 模拟器约束见 notes/architecture.md 20261208 第三轮）。
- **verify_v166.py 断言过期：已销项（本轮，操作者授权自主决策 = 修复保留）**——块大小断言适配 D105（12 KiB → 1.00 MiB）+ D1 恢复臂确定性重构（槽位竞争者清除）；四态网格 PTY 载体回归价值保留，30 项全过。
- 已销项归档：历轮各项（见归档包 handoff）；本轮无 blocked 事项。

### 实现定义值登记（累计覆盖为最新全量）
- **D109（沿袭，③⑤ 两轮改判本轮落账）**：①添加对话框不渲染进度列；②列值 = 磁盘态（打开时快照）；③文件行 = 几何交集字节和（Σ = downloaded 同源对账）；④未选文件行恒 0；⑤目录行 = 选中集聚合（分母 0 → 100% 空臂，qBt 口径）；⑥progress 列宽 6 样式随尺寸列 DIM 族；⑦size 列仍显子树全部文件合计。产品端：`Dialog::bt_progress_map` + `Dialog::bt_dir_selected_size` + 快照 `Dialog.bt_prog_files` + `TreeRow.progress` 渲染；demo 端本轮同构（前缀 done piece 交集 + 选中集聚合 + 空分母臂）。
- **D108（沿袭）**：LT 零速 dash 显示口径 = 显示层判定。
- **D110（沿袭）**：按钮命中映射以渲染 idx 为准。
- D95–D107 沿袭有效（操作者否决窗口开放）。

## 二、当前产出情况

### 本会话产物清单（20261208 两轮改判落账轮）
1. **规格面（2 文件）**：`project/features/08-modify-bt.feature` v1.54——场景 14 判据面修订（场景名与稳定序号不变，v1.52 先例）：文件行 = done piece ∩ 文件字节范围几何交集（顺序灌满退役 D109③）、目录行 = 选中集聚合 + 分母 0 → 100.0% 空臂（稀释分母退役 D109⑤）、列形态/磁盘态/添加框不渲染不变；`project/qa/08-modify-bt-qa.md` v1.54——v1.54 同步注记 + **QA-MB-14 用例表落行**（历史注记仅头部描述无表行，本轮补齐）。
2. **mission 面（2 文件）**：`project/mission/phase-02.md` v1.27 修订注记 + FR-02-03 v1.18 行内退役注记（历史条款句保留原文、退役以注记承载）；`project/mission.md` v1.71 大纲注记（标题版本号同步）。
3. **ezr-demo 同构（3 源文件 + 1 docs）**：`src/app/dialog.rs` bt_progress_map 重写（前缀 done piece ∩ 文件范围几何交集，与产品算术同构）；`src/ui/dialogs.rs` 目录行选中集聚合（dir_sel_size 选中集分母 + 分母 0 → 1.0 空分母臂）+ [全选]/[全不选] 按钮裁剪死分支删除（守卫算术复核与产品同构同形态）；`src/ui/mod.rs` 测试同步（bt_progress_map_follows_done_piece_distribution 交集判别 + 磁盘态免疫判别 + 渲染测试 chunk_done 全满确定化）；`docs/ezr-demo UI界面及交互设计规范.md` v1.71 修订段 + 两处正文口径同步。
4. **PTY 脚本（2 文件）**：`scripts/verify_v166.py`——块大小断言 12 KiB → 1.00 MiB（D105/D104 v1.5 适配）+ 删除确认序列 d→Enter（现行键位）+ D1 恢复臂确定性重构（清除槽位竞争者至占用 1/5，根因 = 等待队列瓜分 + Failed 自动重试回流 + Verifying 完成回流占满 5/5）+ scroll_both 双向扫描（删除序列后光标落已删项原位，单向扫描永不收敛）；`scripts/verify_v170.py`——B 组注释性名称同步新口径（断言行为不变）。
5. **经验沉淀**：`notes/testing.md` +2 条（恢复臂槽位竞争者三类回流与删除优于暂停 / 双向扫描与过时脚本处置）+ 既有槽位腾挪条目扩充；`notes/architecture.md` +1 节（demo 前缀连续约束下的算法形态同构、三层改动面、镜像死分支同守卫复核）；`notes/INDEX.md` 三处同步。
6. **产品端 ezr：零改动**（2570P/0F 交接基线复现）。

### 验证证据（交接四要素①：本地验证命令清单，按序，cwd = swarm 根，前台串行）
| 序 | 验证项 | 结果 | 命令 |
|---|---|---|---|
| 1 | features/08 APS dry-check | exit 0（103 near-duplicate 为历史常态提示） | `(cd .tools/Acceptance-Pipeline-Specification && bb gherkin-parser ../../project/features/08-modify-bt.feature /tmp/08.json && bb gherkin-ir-dry-checker /tmp/08.json /tmp/08.dry.json)`（输出落 .work/tmp/） |
| 2 | QA runner QA-MB-14 | P（47.9s） | `(cd project/qa/runners && QA_ONLY="QA-MB-14" python3 suite_modify_bt.py)` |
| 3 | 产品 bin 单测 | 1462+42+9+15 = **1528P/0F** | `(cd project/ezr && RUSTUP_TOOLCHAIN=nightly-2026-12-07 cargo test --quiet --bins)` |
| 4 | 集成 g_live / g_main / g_proxy | 1039P / 2P / 1P（合计 1042P/0F） | `(cd project/ezr && cargo test --quiet --test hardening_g_live …_g_main …_g_proxy)` |
| 5 | demo 单测 | **95P/0F**（基线恒等） | `(cd ezr-demo && cargo test --quiet)` |
| 6 | demo clippy / fmt | 0 警告 / clean | `(cd ezr-demo && cargo clippy --quiet --all-targets && cargo fmt --check)` |
| 7 | demo release 构建 + PTY | v166 30 项全过 / v170 全过 / v167 全过 / v168 全过 | `(cd ezr-demo && cargo build --release && python3 scripts/verify_v166.py …v170/v167/v168)` |

### 对账口径
- 产品端零改动：全量 **2570P = bin 1528P + 集成 1042P**，与交接基线恒等；无跳过。
- demo 95P 恒等（2 测试改写 + 1 断言更新，计数不变）；PTY v166 由交接口径 5F → 0F（4 项断言过期 + D1 恢复臂），v167/v168/v170 沿袭全过。
- 规格面：features/08 场景数 14 不变（场景 14 判据修订）；qa/08 用例数 13 → 14（QA-MB-14 落行）；mission/phase 注记为增量修订，无条款删除。
- 本轮改动面 = 规格/QA/mission 4 文件 + demo 3 源文件 + docs 1 文件 + PTY 脚本 2 文件 + notes 3 文件；产品端 0 文件。

### 待办与待批（未决项）
- 无。移交 specifier 轮的遗留与待办已全部销项（规格面落账 / ezr-demo 同构 / verify_v166 裁决）；操作者授权范围内自主决策三项（verify_v166 修复保留、demo 同构直接落地、删除确认序列适配现行键位）已在产物清单与本答复中说明。

### 移交建议
- **下一步运行 `six-pack/architect`**：⑦ 存量 CRAP 收敛优先级裁决（TOP4 热点）、bt_dialog 两文件变异点 >100 的模块边界拆分评估、fixture 共享化专项、CPD 存量（244/63）处置——四项沿袭登记均归 architect 职责（宪法第三章不越权）；本轮规格面与产品实现/demo 已全口径同步，无新实现切片。
- 如续跑需求轮：`six-pack/specifier`（上游交接 = 本 handoff）。
