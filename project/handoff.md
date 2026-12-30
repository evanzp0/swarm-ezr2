# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/cleaner（20261230 质量收敛第二轮 r2）**
> 路径：specifier → coder 四轮 → cleaner → architect → hardender 20261224..26-2 ✓ → hardender 20261227（中断保存）→ hardender 20261228 → hardender 20261228-2 ✓ → QA 20261228 ✓ → specifier 20261229 ✓ → coder 20261229 ✓ → specifier 20261229-2..4 ✓ → QA 20261229 ✓（收口轮）→ cleaner 20261230 ✓（质量收敛第一轮）→ **本轮 cleaner 20261230-r2 ✓（质量收敛第二轮：渲染簇全拆 + 引擎面部分拆分 + DRY 收口）**
> 会话：six-pack-cleaner-20261230-r2（上游交接 = cleaner 20261230 handoff 移交建议「残余渲染簇续拆」+ 操作者 chat 指令「执行 six-pack/cleaner、解决遗留问题」）
> 环境：仓库落位 /home/z/my-project/swarm-ezr2（GitHub HEAD 1ca8c3e「cleaner:update r1」，直接 clone 到落位路径自持）。本轮按 notes/environment.md 协议重建环境：TUNA rustup（dated dist 在架 7.3MB/s，当轮实测最快）+ 钉版 nightly-2026-12-20（rustc 1.103.0-nightly 1e69bab43 逐字锚定，rustfmt/clippy/llvm-tools 全在位）+ ~/.cargo/config.toml（rsproxy sparse + [build] rustflags 紧凑形 lld 桥 -Zunstable-options -Clinker-features=+lld）+ rust-lld 桥（~/.local/bin/ld.lld）+ .tools/pmd-bin-7.16.0 + cargo-mutants 27.1.0（~/.local/bin，cargo 子命令形态调用）。顺序前台执行、全程不并发不后台。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 + BT 引擎 + TUI + libtorrent crate 协议核心）。需求权威 = `mission.md` + `mission/phase-01..05.md`；ezr 不做旧版本兼容。
- ezr-demo：仓内演示原型（永久豁免六包各角色）。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| 历轮至 QA 20261229 | 规格三层 + 产品全量实现 + 修复族 + 测试 + 27 套件全量回归总账（P=325 F=0 S=5）+ CRAP/DRY 工具账 + spec 三层同步收口 | 已交付（归档沿袭） | 单测 1512 恒等；fmt/clippy 0/0 |
| cleaner 20261230（第一轮） | 行为保持重构 12 产品源文件：DRY 产品源克隆 5 组全灭 + CRAP comp>6 主体拆分 + 三工具复算正本 | 已交付（归档沿袭） | 全量 3287P/0F；CRAP ACTIONABLE 63→47、产品源克隆 5→0 |
| **cleaner 20261230-r2（本轮，质量收敛第二轮）** | **行为保持重构 14 个产品源文件**（+1836/−1354 行）：①渲染函数簇全拆（draw_task_dialog→3 helper、draw_header→2、draw_trackers→5+死分支/死别名清除、draw_conns→7+CellCtx、draw_footer→chips helper、draw_detail→10、draw_bt_dialog→6）；②零散项拆分（textfield field_window→3 helper、cmd_confirm 分流+cmd_complete_path→6+on_cmd_key 导航收口、dlg_confirm_modify_bt→6）；③引擎面拆分（worker request→classify_status/check_head_phase/range_verdict、flow fresh→4、writer step→3、tick bt-speed→3、ui/bt_dialog 公共行序列 bt_common_rows 收口）；④DRY 复算暴露拆分引入 2 组产品源纯克隆对（CellCtx 闭包组 + bt_common_rows）当轮回收为 0；⑤三工具复算正本 + notes 三文件增补 + 本 handoff 重写 | 已交付 | 全量测试 3287P/0F 零回归（单测 1512 恒等锚 + fixture 46 + mktorrent 6 + proxy 26 + g_main 2 + g_proxy 4 + g_live 1068 + libtorrent 623）；fmt/clippy 0/0；arch_check 全过；ACTIONABLE_COUNT 47→34、REG+comp≥7 口径 79→69；行覆盖 97.1% 恒等；产品源纯克隆对 0 |

### 遗留受限项（当前有效）
- **沿袭登记（环境边界类，QA 轮口径延续）**：main.rs/nat.rs/sentinel.rs/evt.rs 低 cov 高 CRAP 项属「不适合测试环境的模块」边界形态（TTY/CLI/网络环境边界），非回归；其中 comp≤6 的低 cov 项（main.rs 258/376/336/307/363/246、nat.rs 102/45/28/66、sentinel.rs 51 等）在报告 [ACTIONABLE] 标签内但 comp≥7 口径不计入。沙箱类 S 项（QA-PL-02-LOCALNET/QA-HT-10/QA-AB-07/QA-AL-07/QA-MG-07）沿袭。
- **残余 CRAP 拆分面（本轮登记移交，非阻塞；四类口径沿用上一轮）**：ACTIONABLE_COUNT=34 分四类——①**引擎核簇**：supervisor/mod.rs 2248/2764（经核实为 #[cfg(test)] 测试函数而非产品码，上一轮误归引擎核簇——本轮不改测试函数体，登记更正）、download.rs 1387（同为测试 fixture）、download.rs 633/669/254/329、mod.rs 1438/2675/2362/1812/209/1849、worker.rs 457(receive comp=14)/283/430、flow.rs 274(10)、writer.rs 215/260、engine/mod.rs 528、tick.rs 33；②**渲染与交互残余**：ui/header.rs:105 draw_header_tabs(10)、ui/bt_dialog.rs:76 bt_dialog_tree(10 REG)/:20(8)/:289(7)、ui/conns.rs:114 draw_conns(8 REG)/:353(7)、ui/popups.rs:74 draw_magnet_meta(8)、app/bt_dialog.rs:503 dlg_confirm_add_bt(11)/:792(8)、app/dialog_keys/mod.rs:396(13)、app/mouse.rs 219/152/119/251、app/dialogs.rs:255(7)、app/scrollbar.rs 98/141、app/paste.rs:9(8)、app/cmd.rs:24 torrent_path_like(6, cov 0.43)、textfield.rs:293 fit_window(7)、app/engine/bt.rs:140/85、app/engine/evt.rs:289；③**FN 合并伪象**：ui/multiline.rs:22(22 REG)、app/dialog_keys/mod.rs:360(14 REG) 为闭包与外层共享行区间的合并伪象，跨轮恒等非真实复杂度；④**REG(cov=1) 满覆盖高 comp 项**（comp 7-14，CRAP=comp）：textfield.rs:349 wrap_segments(11)、model/chunk/plan.rs:82(11)、model/task.rs:294(10)、ui/tree.rs:119(9)、ui/list.rs:36(9)、ui/dialog.rs:226(9)/:58(8)、app/engine/tick.rs:363(9)/:329(8)/:469(7)、worker.rs:343/144/237/300(9/9/7/7)、ui/scrollable_panel.rs:109(9)、main.rs:165(9)、validate.rs:80(8)、disk.rs:62(8)、app/mod.rs:639(8)、mouse.rs:794(9)/:817(7)、model/config.rs:730(7)、ui/popups.rs:435(7)、app/dialog_keys/mod.rs:599(7)、app/engine/mod.rs:29(7)、app/reload.rs:56(7)、engine/planner/mod.rs:79(7)、engine/fault.rs:151(7)、app/cmd.rs:7(7)、app/dialogs.rs:53(7)、model/chunk/plan.rs:12(7)——REG 项补覆盖无效（cov 已满），全部经行为保持拆分降 comp 收口，属下一轮 cleaner 的直接输入。
- **变异点 >100 的 8 文件**（textfield 242/app-bt_dialog 217/ui-bt_dialog 189/popups 161/tick 135/worker 115/cmd 109/writer 101，本轮 14 文件 1696 点，interim/cleaner-20261230-r2/mutants-points.txt）：千行级/多职责交互文件，按 packs/_common/notes/rust.md「每文件变异点数与行数近似线性」既定口径登记——模块边界拆分依赖 architect 裁决、验证依赖 e2e 套件，拆分收益在 hardender 兑现。
- **环境面**：bb/APS 未装（本轮零 .feature 改动无 APS 需求）；沙箱回收后按 notes/environment.md 重建（本轮已再次验证该协议可完整重建，TUNA 镜像路线实测可用）。
- **上级账目口径更正（本轮发现并登记）**：上一轮 handoff「CRAP>6 = 79 函数（REG=32 + ACTIONABLE=47）」中的 79 = REG(32) + comp≥7 且 cov<1(47)，并非报告第一节全部条目数（114，含 35 条 comp≤6 低 cov 环境边界项）——本轮起以「REG + comp≥7」口径跨轮直比（本轮 79→69）。

### 实现定义值登记
- 三判据阈值维持 D67；leech_ban_minutes 默认 60；allowed fast k=10 沿袭。
- 本轮零新增实现定义值（纯行为保持重构：产品语义、配置口径、消息文案、几何断言零改动，全部改动为函数拆分与去重）。

## 二、当前产出情况

### 本会话产物清单
- `project/ezr/src/` 14 文件行为保持重构（见产物总账；git 跟踪面 M 14 文件 + notes 三文件增补，无新增/删除源文件）。
- `project/interim/cleaner-20261230-r2/`：`crap-report-bin.txt`（CRAP 复算正本，bin 单目标口径：行覆盖 97.1% = 41834/43070、REG=35、ACTIONABLE_COUNT=34）、`cpd-src-only.txt`（PMD 7.16.0 src-only 复算正本，114 组、产品源纯克隆对 0）、`mutants-points.txt`（cargo-mutants 27.1.0 scan，14 改动文件 1696 点）。
- `project/notes/testing.md`：crap_calc comp 口径条目按脚本权威实现更正（原条目「match 臂/&&/||/? 不计」与脚本实测不符）+ 本轮锚五条；`project/notes/environment.md`：交互通道 120s 转托管判别条目；`packs/_common/notes/rust.md`：result_large_err 新 helper 条目。INDEX.md 零变更（三个文件均已索引）。
- 本 handoff 重写。features/、qa/、mission/、runners/、harness/ 全部零改动。

### 验证证据
| 验证项 | 结果 | 命令（cwd=/home/z/my-project/swarm-ezr2/project/ezr） |
|---|---|---|
| rustfmt / clippy | 0 / 0 警告 | `cargo fmt --check` + `cargo clippy --all-targets`（nightly-2026-12-20 钉版 env） |
| 全量测试（零回归） | **3287P / 0F**：单测 1512（恒等 QA 锚，DRY 收口后复跑两次均 1512P）+ fixture 46 + mktorrent 6 + proxy 26 + g_main 2 + g_proxy 4 + g_live 1068 + libtorrent 623 | 分块前台：`cargo test --bin ezr`（381-385s）→ 逐 bin/逐 test 目标 → `cargo test -p libtorrent` |
| 架构边界 | 全部规则通过（DRY 收口后复跑） | `bash project/ezr/scripts/arch_check.sh` |
| CRAP（受限近似口径，crap_calc.py bug27 既定口径） | 行覆盖 97.1%（41834/43070）；CRAP>6 = 111 条（REG=35 + [ACTIONABLE]=76）；ACTIONABLE_COUNT（comp≥7 且 cov<1）34（锚轮 47，−13）；REG+comp≥7 跨轮口径 69（锚轮 79，−10）；高 comp 消除：15/19/13+11/12/14/11/12/9 等全灭或降级 | 插桩构建→直跑二进制（1512 全绿 427-440s）→ llvm-profdata merge → llvm-cov export lcov → filter_lcov.py → SF 二裁 ezr/src → `crap_calc.py <lcov> <src_root>`；正本 = interim/cleaner-20261230-r2/crap-report-bin.txt |
| DRY（PMD 7.16.0 CPD） | 114 组 = 测试面 112 + 跨界 fixture 镜像组（download.rs 测试区 ↔ flow.rs build_hub，沿袭基线）+ **产品源纯克隆对 0**（拆分引入的 2 组当轮 CellCtx/bt_common_rows 回收）；总组 112→114 对账自洽（+2 = 本轮新测试面平移组） | `.tools/pmd-bin-7.16.0/bin/pmd cpd --dir project/ezr/src --language rust --minimum-tokens 70`（exit 4 = 有克隆属正常） |
| 变异点扫描（scan/count，零变异运行） | 14 改动文件 1696 点（>100 文件 8 个按既定口径登记移交） | `cargo mutants --list --file <14 文件逐个旗标>`（cargo-mutants 27.1.0） |
| 工作区整洁 | git 跟踪面仅 M 14 源文件 + notes/handoff 增改；profraw 残留清零（收尾清单口径） | `git status --short` + `find project -name "*.profraw"` 零命中 |

### 对账口径
- CRAP：以「REG + comp≥7」为跨轮可比口径 79→69（REG 32→35：本轮拆分产生的满覆盖 comp=7-10 helper 计入 REG，属拆分中间态，其进一步拆分收益在下一轮兑现；ACTIONABLE 47→34）。comp≤6 低 cov 环境边界项 35 条沿袭不动（标签 [ACTIONABLE] 但不在 ACTIONABLE_COUNT 口径内）。
- DRY：产品源纯克隆对（product↔product）基线 0 → 本轮拆分中间态一度 2 → CellCtx/bt_common_rows 回收后 0；跨界组（测试 fixture 镜像 build_hub 字段表）沿袭基线不动；测试面总组 112→114（+2 为测试区平移产生的新窗，测试面增量按既定条款归测试面）。
- 行覆盖：97.0%→97.1%（第一轮）→ 97.1%（本轮恒等；DA 行数 42581→43070 为拆分新增函数 FN 记录的自然漂移）。
- 变异点：本轮为首轮 14 文件 scan 登记（第一轮为 12 文件 1643 点，文件集不同不可直比），登记值即基线。
- 测试计数恒等：1512 单测锚恒等（本轮一次守卫回归事故——draw_header_tabs 拆分丢失 height≥3 守卫——由 mut_about 测试捕获，修复后全量复跑两轮绿；一次测试模块截断事故——detail 拆分误删 bt_detail_tests 两用例——由 --list 计数对账捕获并原样恢复，两事故均已收口）。

### 待办与待批
- 本轮无新增待办与待批（上游移交输入——渲染簇续拆——已全量收口；引擎面按「小到足以本地验证」纪律完成 request/flow/writer/tick 四文件主体，其余按类登记移交，无阻塞、无未决澄清）。
- 合并吸收决策项（供后续按需吸收，非阻塞）：REG 35 项的进一步拆分为下一轮 cleaner 直接输入；supervisor 测试函数（2248/2764）与 download.rs 测试 fixture（1387）的测试体内 comp 拆分属测试可读性清理，可并入下一轮；request_end（comp=95）拆分方案裁决仍归 architect。

### 移交建议
- six-pack 主链已走完（QA 20261229 收口），本轮为质量收敛第二轮追加轮。若操作者继续质量收敛：`bin/swarm begin six-pack/cleaner`（输入 = REG 35 项拆分 + 残余 ACTIONABLE 34 项渲染/交互面，本轮 CellCtx/bt_common_rows 共享原语手法可复用）；或 `bin/swarm begin six-pack/architect`（request_end comp=95 拆分裁决 + 变异点>100 八文件模块边界）；若新需求迭代：`bin/swarm begin six-pack/specifier`。是否续跑由操作者显式决定（宪法「不自动流转」）。
