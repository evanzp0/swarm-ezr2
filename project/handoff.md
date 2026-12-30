# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/cleaner（20261230 质量收敛轮）**
> 路径：specifier → coder 四轮 → cleaner → architect → hardender 20261224..26-2 ✓ → hardender 20261227（中断保存）→ hardender 20261228 → hardender 20261228-2 ✓ → QA 20261228 ✓ → specifier 20261229 ✓ → coder 20261229 ✓ → specifier 20261229-2..4 ✓ → QA 20261229 ✓（收口轮，27 套件 P=325 F=0 S=5）→ **本轮 cleaner 20261230 ✓（质量收敛：DRY 产品源克隆 5→0 + CRAP comp>6 主体拆分）**
> 会话：six-pack-cleaner-20261230-100456（上游交接 = QA 20261229 handoff 移交建议「质量收敛轮：DRY 产品源克隆 5 组 + CRAP comp>6 拆分为输入」+ 操作者 chat 指令）
> 环境：仓库落位 /home/z/my-project/swarm-ezr2（GitHub HEAD 77682d6，QA 轮产物已推 GitHub；本会话 clone 即落位路径——两路径同 inode 单物理树核实，无联动风险）。本轮按 notes/environment.md 协议重建环境：官方源 rustup（5 镜像实测当轮最快）+ 钉版 nightly-2026-12-20（rustc 1.103.0-nightly 1e69bab43，rustfmt/clippy/llvm-tools 全在位）+ ~/.cargo/config.toml rsproxy sparse + rust-lld 桥（~/.local/bin/ld.lld）+ .tools/pmd-bin-7.16.0 + cargo-mutants 27.1.0（~/.local/bin）。顺序前台执行、全程不并发不后台。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 + BT 引擎 + TUI + libtorrent crate 协议核心）。需求权威 = `mission.md` + `mission/phase-01..05.md`；ezr 不做旧版本兼容。
- ezr-demo：仓内演示原型（永久豁免六包各角色）。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| 历轮至 QA 20261229 | 规格三层 + 产品全量实现 + 修复族 + 测试 + 27 套件全量回归总账（P=325 F=0 S=5）+ CRAP/DRY 工具账 + spec 三层同步收口 | 已交付（归档沿袭） | 单测 1512 恒等；fmt/clippy 0/0；QA 账面为本轮前基线 |
| **cleaner 20261230（本轮，质量收敛）** | **行为保持重构 12 个产品源文件**（+1541/−1293 行）：DRY 产品源克隆 5 组全灭（mouse 拖拽/关闭共享原语 + 浮层路由表、dialog_task_idx/prefill_dialog 预填族、draw_button_row 统一）+ CRAP 高 comp 拆分（config try_from_toml comp=55→宏表驱动+8 helper、keys on_key comp=29→Overlay 优先级表+导航拆臂、ui draw comp=24→layer 表+4 helper、dialog_keys on_dialog_key comp=18→17 函数、mouse on_mouse_dialog comp=18→20 函数、cmd on_cmd_key comp=14、bt_dialog char 族 comp=14、multiline cursor_visual comp=7）+ CRAP/DRY/变异点三工具复算正本 + notes/testing.md 两条经验 + 本 handoff 重写 | 已交付 | 全量测试 3287P/0F 零回归（单测 1512 恒等锚）；fmt/clippy 0/0；arch_check 全过；CRAP ACTIONABLE 63→47、CRAP>6 函数 100→79、行覆盖 97.0%→97.1%；PMD 产品源克隆 5→0（测试面 112 恒等、总组 117→112 对账自洽） |

### 遗留受限项（当前有效）
- **沿袭登记（环境边界类，QA 轮口径延续）**：main.rs/nat.rs/sentinel.rs/evt.rs 低 cov 高 CRAP 项属「不适合测试环境的模块」边界形态（TTY/CLI/网络环境边界），非回归；沙箱类 S 项（QA-PL-02-LOCALNET/QA-HT-10/QA-AB-07/QA-AL-07/QA-MG-07）沿袭。
- **残余 CRAP 拆分面（本轮登记移交，非阻塞）**：ACTIONABLE 47 项分四类——①**引擎核簇**：worker.rs request_end（comp=95、452 行，全库最大）、supervisor/mod.rs 2248(17)/2764(18) 族、download.rs/flow.rs/writer.rs/tick.rs 族——行为保持拆分需专项轮（小步全绿纪律 + e2e 套件验证），本轮按 SKILL「小到足以本地验证」纪律不仓促硬拆；②**渲染函数簇**：ui/dialog.rs draw_task_dialog(21)、ui/header.rs draw_header(17)、popups.rs/tree.rs/conns.rs/detail.rs/footer.rs/scrollbar.rs/btn.rs 族——TestBackend 覆盖在位，可按本轮 mouse.rs 同法（共享原语+表驱动+拆臂）续拆；③**FN 合并伪象**：ui/multiline.rs:22(22)、dialog_keys add_dialog_enter 族(14) 为闭包与外层共享行区间的合并伪象，跨轮恒等非真实复杂度；④零散项：textfield.rs:225(15)、cmd.rs:139(11) 等。
- **变异点 >100 的 8 文件**（mouse 270/multiline 217/config 200/bt_dialog 196/ui-bt_dialog 160/dialogs 137/dialog_keys 135/keys 102）：千行级交互层文件，按 packs/_common/notes/rust.md「每文件变异点数与行数近似线性」既定口径登记（interim/cleaner-20261230/mutants-points.txt）——模块边界拆分依赖 architect 裁决、验证依赖 e2e 套件（cleaner 不运行 e2e），拆分收益在 hardender 兑现。
- **环境面**：bb/APS 未装（本轮零 .feature 改动无 APS 需求）；沙箱回收后按 notes/environment.md 重建（本轮已验证该协议可完整重建）。

### 实现定义值登记
- 三判据阈值维持 D67；leech_ban_minutes 默认 60；allowed fast k=10 沿袭。
- 本轮零新增实现定义值（纯行为保持重构：产品语义、配置口径、消息文案、几何断言零改动，全部改动为函数拆分与去重）。

## 二、当前产出情况

### 本会话产物清单
- `project/ezr/src/` 12 文件行为保持重构（见产物总账；git 跟踪面 M 12 文件，无新增/删除文件）。
- `project/interim/cleaner-20261230/`：`crap-report-bin.txt`（CRAP 复算正本，bin 单目标口径：行覆盖 97.1%、REG=32、ACTIONABLE=47）、`cpd-src-only.txt`（PMD 7.16.0 src-only 复算正本，112 组全测试面、产品源 0 组）、`mutants-points.txt`（cargo-mutants 27.1.0 scan 计数，12 改动文件 1643 点）。
- `project/notes/testing.md`：追加「cleaner 质量收敛轮锚」两条（CRAP 复算管线三坑、本轮度量基线）；INDEX 零变更（testing.md 已索引）。
- 本 handoff 重写。features/、qa/、mission/、runners/ 全部零改动。

### 验证证据
| 验证项 | 结果 | 命令（cwd=/home/z/my-project/swarm-ezr2） |
|---|---|---|
| rustfmt / clippy | 0 / 0 警告 | `cargo fmt --check` + `cargo clippy --all-targets`（nightly-2026-12-20 钉版 env） |
| 全量测试（零回归） | **3287P / 0F**：单测 1512（恒等 QA 锚）+ fixture 46 + mktorrent 6 + proxy 26 + g_main 2 + g_proxy 4 + g_live 1068 + libtorrent 623 | 分块前台：`cargo test --bin ezr`（382s）→ 逐 bin/逐 test 目标 → `cargo test -p libtorrent` |
| 架构边界 | 全部规则通过 | `bash project/ezr/scripts/arch_check.sh` |
| CRAP（受限近似口径，crap_calc.py bug27 既定口径） | 行覆盖 97.1%（41338/42581）；CRAP>6 = 79 函数（REG=32 + ACTIONABLE=47，锚轮 100/37/63）；高 comp 消除：55/29/24/19/18×3/17×2/16/15×2/14×4 全灭 | 插桩构建→直跑二进制（1512 全绿 433s）→ llvm-cov export lcov → filter → `crap_calc.py <lcov> <src_root>`；正本 = interim/cleaner-20261230/crap-report-bin.txt |
| DRY（PMD 7.16.0 CPD） | src-only 112 组 = 测试面 112 恒等 + **产品源 0（5→0 全灭）**；总组 117→112 对账自洽 | `.tools/pmd-bin-7.16.0/bin/pmd cpd --dir project/ezr/src --language rust --minimum-tokens 70`（exit 4 = 有克隆属正常） |
| 变异点扫描（scan/count，零变异运行） | 12 改动文件 1643 点（>100 文件 8 个按既定口径登记移交） | `cargo mutants --list --file <12 文件>`（cargo-mutants 27.1.0） |
| 工作区整洁 | git 跟踪面仅 M 12 源文件 + notes 追加；profraw 残留清零（收尾清单口径） | `git status --short` + `find project -name "*.profraw"` 零命中 |

### 对账口径
- DRY：QA 锚轮产品源 5 组（bt_dialog/dialogs 预填族、bt_dialog/cmd 预填族、mouse 拖拽×2、ui/bt_dialog/btn 按钮行）→ 本轮 0 组；测试面 112 恒等（测试代码零改动）；总组 117−5=112 自洽。
- CRAP：锚轮 63 ACTIONABLE → 47（−16）；CRAP>6 函数 100→79（−21）；行覆盖 97.0%→97.1%（口径一致 bin 单目标；DA 行数 42438→42581 为拆分新增函数 FN 记录的自然漂移）。REG 37→32 = 5 个原 cov=1 高 comp 函数拆至 comp≤6 后退出清单（config.rs:613 comp=55 锚灭失即其兑现证明）。
- 变异点：无锚轮对账（本轮为首轮 12 文件 scan 登记，登记值即基线）。
- 观察项（非缺陷）：插桩直跑时 2 个 profraw（主进程 + current_exe 子进程族）合并正常；project/ezr 泄漏 default_*.profraw 5 个按 notes 收尾清单清除。

### 待办与待批
- 本轮无新增待办与待批（上游移交的两项输入——DRY 产品源克隆 5 组、CRAP comp>6 拆分——前者全灭收口，后者主体收口，残余按类登记移交，无阻塞、无未决澄清）。
- 合并吸收决策项（供后续按需吸收，非阻塞）：残余 CRAP 引擎核簇（request_end comp=95 为首）的拆分方案裁决归 architect；渲染簇可续跑 cleaner 按同法拆分。

### 移交建议
- six-pack 主链已走完（QA 20261229 收口），本轮为质量收敛追加轮。若操作者继续质量收敛：`bin/swarm begin six-pack/cleaner`（残余渲染簇为输入，本轮 mouse.rs 手法可复用）或 `bin/swarm begin six-pack/architect`（引擎核簇拆分裁决 + 模块边界）；若新需求迭代：`bin/swarm begin six-pack/specifier`。是否续跑由操作者显式决定（宪法「不自动流转」）。
