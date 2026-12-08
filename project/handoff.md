# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/coder（20261208 第二轮，目录行进度选中集聚合 bug 修复轮——D109⑤ 改判：目录行分母剔出未选文件，qBittorrent recalculateProgress 口径）——已完成**
> 路径：specifier ✓ → coder ✓ → … → specifier（v1.70 UI 修订轮）✓ → coder（v1.70 产品端实现轮）✓ → coder（树进度列 bug 修复轮）✓ → **coder（本轮，目录行选中集聚合轮）** ✓
> 会话：six-pack-coder-20261208-dirsel-fix（上游交接 = handoff.md 历史总账 + 操作者 chat 指令「目录层级汇总把不勾选文件也算进进度，参考 qBittorrent content panel 目录 progress 算法修改」；任务定性 = 操作者指令即修订裁决，沿 v1.45–v1.70 先例）
> 环境：nightly 1.102.0（ezr rust-toolchain.toml 钉定全项目 cargo 命令）；QA runner 依赖 pyte/wcwidth 在位、libtorrent 2.1.3；前台串行口径全程沿袭
> 本轮任务定性：操作者第二条 bug 指令的产品端修复轮——目录行聚合算法缺陷；产品源码 + 产品单测 + ui 集成测试三层同步落地，可执行 QA runner 断言面在新口径下复验通过（结构不变式零改动）。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 + BT 引擎 + TUI）。需求权威 = `mission.md`（v1.70）+ `mission/phase-05.md`（v1.6）+ `mission/phase-02.md`（v1.26）+ `mission/phase-01.md`（v1.59）；ezr 不做旧版本兼容（操作者钦定沿袭）。
- 两轮改判累积：D109③（树进度列文件行 = done piece ∩ 文件字节范围几何交集，20261208 第一轮）；**D109⑤ 本轮改判：目录行 = 子树选中文件已下载合计 ÷ 子树选中文件 size 合计**（旧口径 ÷ 子树全部 size 把未选文件计入分母，选中全满目录仍被稀释、永远到不了 100%——操作者 20261208 第二条 bug 指令）；权威算法 = qBittorrent content panel `TorrentContentModelFolder::recalculateProgress()`（Ignored 子项 continue 剔除、tSize==0 → progress 1.0）。D109 其余条款（磁盘态/未选文件行恒 0/列形态/添加框无列）不变。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| （历轮至 coder 树进度列 bug 修复轮） | 规格三层 + 产品端实现 + 五轮 bug 修复 + 测试基建迁移 + 变异加固 + runner 交付 + ⑱⑨ 收口 + v1.70 UI 修订三层交付 + 树进度列真实 piece 分布轮 | 已交付（历轮 handoff 归档） | bin 1523P/0F + 集成 1039P/0F + clippy 0 + 13 套件 18P + 2S（上轮对账口径） |
| **coder（本轮，20261208 目录行选中集聚合轮）** | 产品端 ezr：src/app/bt_dialog.rs（新增 `Dialog::bt_dir_selected_size` = bt_prog_files 快照选中文件前缀 size 和 + doc 改判）+ src/ui/bt_dialog.rs（目录行分母接线 = bt_dir_selected_size、空分母臂 100%、注释改判）+ app/mod.rs（bt_prog_files 字段注释补选中集分母口径）；单测 3 新增（选中集剔除/快照免疫/全未选零分母）+ ui 集成测试 1 新增（100.0% vs 旧 41.7% 退役判别式 + 磁盘态免疫）；notes 3 文件追加/改判 | 已交付 | bin 1461P/0F + 集成 1042P/0F + clippy 0 + fmt clean + release 零警告 + QA-MB-14 P（47.8s） |

### 遗留受限项（当前有效）
- **② CPD 存量口径（沿袭）**：rust 252 组 + python 68 组基线；本轮 diff 小（产品 2 文件小改 + 测试新增），未复查 CPD——归下一 cleaner 轮按既有基线口径复查。
- **④ 单流降级路径不感知代理热切（沿袭登记）**：不变，实际影响面 ≈ 0。
- **⑦ supervise comp=9 / worker 退场区 CRAP（沿袭登记）**：本轮改动面不触及，证据沿袭。
- **⑰ HT-10 稀疏 S（沿袭登记）**：口径不变。
- **verify_v166.py 断言过期（沿袭登记）**：5 项失败 = v1.67 轮后脚本仍断言旧形态；回归载体 = v167/v168/v170 + verify_ezr；重写与否归操作者裁量（S 级，不阻塞）。
- **规格面口径漂移（两轮累积登记，见待办）**：features/08-modify-bt.feature 场景 14 与 qa/08-modify-bt-qa.md QA-MB-14 条目仍持旧口径——既含 D109③ 灌满旧口径（上轮登记），**又含 D109⑤「目录行 = 子树文件已下载合计 ÷ 子树大小合计（未选文件按 0）」旧口径（本轮新增）**；ezr-demo 镜像同源灌满实现同样未含两轮改判——均待 specifier 轮按操作者两轮 bug 指令对齐（可执行 runner 已先行同步且复验通过）。
- 已销项归档：历轮各项（见归档包 handoff）；本轮无 blocked 事项。

### 实现定义值登记（累计覆盖为最新全量）
- **D109（v1.70 specifier 轮立；③ 上轮按操作者 bug 指令改判、⑤ 本轮按操作者第二条 bug 指令改判，均可回退）**：①添加对话框不渲染进度列（progress = None 不占宽度，名称预算多还 8 列）；②列值 = 磁盘态（打开时 done piece 集/文件快照，对话框内勾选编辑不影响，确认后才按新勾选集落盘）；③文件行列值 = done_blocks 各 piece 与该文件全局字节范围的几何交集字节和（与分块窗口 🟩 分布、引擎 recompute_downloaded 同源；Σ 选中文件值 = 任务 downloaded 恒等）；④未选文件行恒 0（FR-02-19 未选不落盘）、不溢出；⑤~~目录行 = 子树文件已下载合计 ÷ 子树大小合计~~ → **改判（20261208 操作者第二条 bug 指令）：目录行 = 子树选中文件已下载合计 ÷ 子树选中文件 size 合计（未选文件剔出分子分母；分母 0 → 100% 空臂；qBittorrent recalculateProgress 口径）**；⑥progress 列宽 6（"100.0%"）、与尺寸列 2 列间隔、样式随尺寸列 DIM 族；任一行携带进度即整列渲染；⑦size 列仍显子树全部文件合计（BtNode.size 不动；qBt Size 列同口径：Size 反映目录内容、Progress 反映要下部分进度）。产品端：`Dialog::bt_progress_map`（app/bt_dialog.rs）+ `Dialog::bt_dir_selected_size`（本轮新增，app 层快照函数）+ 快照 `Dialog.bt_prog_files`（app/mod.rs）+ `TreeRow.progress` 渲染（ui/tree.rs，零改动）。
- **D108（沿袭）**：LT 零速 dash 显示口径 = 显示层判定（fmt_speed == "0 B/s" 即 dash）。
- **D110（沿袭）**：按钮命中映射以渲染 idx 为准；产品端映射现行焦点表，本轮零改动。
- D95–D107 沿袭有效（操作者否决窗口开放）。

## 二、当前产出情况

### 本会话产物清单（20261208 目录行选中集聚合轮）
1. **产品端 ezr 源码（2 文件改 + 1 文件注释）**：
   - `src/app/bt_dialog.rs`——新增 `Dialog::bt_dir_selected_size(path)`：bt_prog_files 打开时快照中 `selected && path.starts_with("path/")` 的 size 前缀和（目录行分母单点；文件路径前缀不匹配 → 0）；tests 模块 3 新增单测：`bt_dir_selected_size_excludes_unselected_files`（取消勾选 b.bin → tor/sub 分母 = 5 而非 12 的回归判别式 + 文件路径前缀 0 臂）/ `bt_dir_selected_size_uses_open_time_snapshot`（编辑态取消勾选 a.txt → 分母 12 冻结不变）/ `bt_dir_selected_size_all_unselected_zero_denominator`（全未选快照 → 分母 0，渲染层 100% 臂前置）；bt_progress_map doc 注释补目录行选中集口径；
   - `src/ui/bt_dialog.rs`——目录行分母接线：`(dir_dl(&n.path), d.bt_dir_selected_size(&n.path))` 替代旧 `(dir_dl, n.size)`；分母 0 → 1.0 空臂（qBt tSize==0 → progress 1.0）；消费点注释改判（选中集聚合 + 空分母臂 + size 列口径）；新增集成测试 `modify_bt_dialog_dir_progress_excludes_unselected`（key 序列 Tab×2 入树 → 取消勾选 b.bin → confirm → done={0,1} → tor 行 = 100.0%（选中集 5/5）+ 旧口径 41.7%（5/12）不出现 + 编辑态取消 a.txt 后读数不变）；
   - `src/app/mod.rs`——`Dialog.bt_prog_files` 字段注释补目录行分母基准口径。
   渲染层 `src/ui/tree.rs` 零改动（progress 数据驱动）。
2. **经验沉淀**：`notes/architecture.md` 新节「目录行进度选中集聚合轮」（qBt recalculateProgress 口径三则：未选剔出分子分母/任务行分母同源恒等/分母放 app 层可单测）；`notes/testing.md` 追加 add 对话框键序陷阱条目（初始焦点 0 = 种子框、Tab×2 入树、space 落 tor 目录臂全树取消 → confirm 拒建任务 → tasks[0] 越界的两步外症状）；`notes/INDEX.md` 两行同步。
3. **QA runner 零改动**：suite_modify_bt.py _case_14 的三个结构不变式（piece 步进守恒/根目录行==任务行百分数/磁盘态免疫）在新口径下数学成立（fixture 全选 → 选中集 = 全集；任务 size 落盘本就 = 选中集合计）——复验 P（47.8s）。
4. **规格/QA 文档面与 ezr-demo 零改动**（coder 职责边界外，见待办与移交建议）。

### 验证证据（交接四要素①：本地验证命令清单，按序，cwd = swarm 根，前台串行）
| 序 | 验证项 | 结果 | 命令 |
|---|---|---|---|
| 1 | TDD 红→绿 | 占位旧口径实现红 2 项（12 ≠ 5/0）→ 新实现 3/3 绿 | `(cd project/ezr && cargo test --bins bt_dir_selected_size)` |
| 2 | 产品 bin 单测 | 1461P/0F（主 bin 1461 = 1457 + 3 app 单测 + 1 ui 集成收编） | `(cd project/ezr && cargo test --quiet --bins)` |
| 3 | 集成 g_live | 1039P/0F（含新集成测试 + 上轮挂载 bt_dialog 9 测） | `(cd project/ezr && cargo test --quiet --test hardening_g_live)` |
| 4 | 集成 g_main / g_proxy | 2P/0F、1P/0F | `(cd project/ezr && cargo test --quiet --test hardening_g_main)` / `…_g_proxy` |
| 5 | clippy | 0 警告 | `(cd project/ezr && cargo clippy --quiet --all-targets)` |
| 6 | fmt | clean | `(cd project/ezr && cargo fmt && cargo fmt --check)` |
| 7 | release 构建 | 零警告 | `(cd project/ezr && CARGO_INCREMENTAL=0 cargo build --release --quiet)` |
| 8 | QA runner QA-MB-14 | P（47.8s） | `(cd project/qa/runners && QA_ONLY="QA-MB-14" python3 suite_modify_bt.py)` |

### 对账口径
- bin 全量 1527P = 主 bin 1461P（上轮 1457P + 本轮 +4：app 层 3 单测 + ui 层 1 集成测试经 cfg(test) 收编）+ ezr-fixture 42P + ezr-mktorrent 9P + ezr-proxy 15P；无跳过。
- 集成 1042P = g_live 1039P + g_main 2P + g_proxy 1P。
- 全量 2569P/0F = bin 1527P + 集成 1042P。
- runner 受影响用例 0（结构不变式零改动），复验 QA-MB-14 P（47.8s）；全量 13 套件回归沿袭 20261207 QA 终验轮口径（18P + 2S）。
- 产品树改动面 = 2 源文件 + 1 注释文件 + runner 0 用例 + notes 3 文件；ezr-demo/规格/mission/QA 文档面零改动。

### 交接四要素②③④（沿袭口径重申）
- ② 会话运行时产物：`.work/` 下 plan.md 与本轮临时文件（complete 随会话清除）；复现命令见验证证据表。
- ③ QA runner 前台串行口径：套件间无并发、单套件内用例串行；本轮按点名单用例复跑。
- ④ 等价突变体清单沿袭不变（FILTERED 17 = equivalence-filter.json 单源承载；本轮改动为目录聚合分母单点替换 + 测试新增，无新 Gherkin Examples，APS 不适用本轮；语言变异归 hardender 轮）。

### 待办与待批（未决项）
- **规格面口径对齐（移交 specifier 轮，操作者两轮 bug chat 指令即裁决依据）**：两轮改判（D109③ 文件行几何交集 + D109⑤ 目录行选中集聚合）落账——features/08-modify-bt.feature 场景 14（行内灌满条款 + 「目录行 = 子树文件已下载合计 ÷ 子树大小合计（未选文件按 0）」行 + 头部 v1.53 注记）与 qa/08-modify-bt-qa.md QA-MB-14 条目（首文件灌满/次文件部分灌门控描述 + 目录行子树合计判据）仍持旧口径；按宪法角色边界 coder 不修改 specifier 产物。建议 specifier 轮同轮登记 phase-02 v1.27 注记与 D109③⑤ 改判落账（mission 修订需操作者显式授权，两轮 bug 指令即裁决沿 v1.45–v1.70 先例）。
- **ezr-demo 镜像同构（移交 specifier/demo 轮）**：仓根 ezr-demo/ 的同源树进度列（src/app/dialog.rs、src/ui/dialogs.rs、src/ui/mod.rs 等灌满实现 + 目录行聚合）与产品同源缺陷（含本轮目录分母口径），需按两轮改判同构修改 + PTY 验证（沿 v1.47+ 「demo 同构由 specifier 会话按操作者显式指令直接落地」分工先例；demo 在 swarm 工作区之外，coder 不越界）。
- 沿袭登记项（非本轮新增）：verify_v166 过期断言重写与否归操作者裁量（S 级，不阻塞）；D109③⑤ 改判与沿袭 D 值否决窗口开放。
- 操作者指令「遗留与待办在 CHAT 详述」的答复：本轮 CHAT 答复已详列上述两项移交（含文件级清单与依据）；产品端/单测/集成测试/可执行 runner 复验四层已闭环，无技术性遗留、无阻塞。

### 移交建议
- **下一步运行 `six-pack/specifier`**（规格面对齐轮）：按操作者两轮 bug 指令与本轮行为落账——features/08 场景 14 改判（文件行 D109③ + 目录行 D109⑤ 双口径）、qa/08 QA-MB-14 条目改判、phase-02 v1.27 注记 + D109③⑤ 改判登记，并按显式指令落地 ezr-demo 同构（或另开 demo 专项指令轮）。
- 如续跑纯产品轮：`six-pack/cleaner`（CPD/CRAP 基线复查，本轮 diff 小预期零消项）或直接承接新需求（上游交接 = 本 handoff）。
