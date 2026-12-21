# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/coder（20261221 CW-07 加宽实现轮：帮助窗唯一待实现项落地——HELP_W 70→86 容纳「输入内容」条目值全文案 64 显示列单行完整可见（D168），TDD 红绿全链；两处 runner 判据随轮切换全文/新宽度锚；help.rs 过期措辞机械对齐；基线八项 + 双 runner 实跑全绿恒等）**
> 路径：specifier（20261217 锁值同步）✓ → coder（20261218 crate 化轮）✓ → coder（20261218 余量移植轮）✓ → coder（20261219 轮二～轮十一）✓ → specifier（20261219/20 收口三轮）✓ → coder（20261220 遗留销项）✓ → architect（20261220 引擎下沉轮）✓ → QA（20261220 销项轮）✓ → specifier（20261220 遗留裁决轮）✓ → coder（20261220 销项轮）✓ → specifier（20261220 嵌套树改判轮）✓ → coder（20261220 全新环境基线轮）✓ → cleaner（20261220 清理轮）✓ → architect（20261221 展示层协议库隔离轮）✓ → hardender（20261221 变异消费面加固轮）✓ → hardender（20261221-2 遗留销项轮）✓ → QA（20261221 终验轮）✓ → specifier（20261221 裁决收口轮）✓ → **coder（本轮，20261221 CW-07 加宽实现轮）**
> 会话：six-pack-coder-20261221（上游交接 = specifier 20261221 裁决收口轮产物 + 操作者 chat 指令「执行 six-pack/coder，遇到问题在合理和正确的前提下自行决策；不要并发执行，不要后台执行；遗留问题在 CHAT 中详细描述」+「ezr 不需要兼容旧的版本」（钦定沿袭再确认）；本轮唯一任务 = handoff 移交建议的 CW-07 加宽实现轮）
> 环境：仓库落位 **/home/z/swarm-ezr2**（历轮 stamps 约定路径；本沙箱 /home/z 下留有 specifier 裁决收口轮同日工作区（HEAD 0d39036 + 13 文件 staged-M = 该轮产物未提交态，GitHub HEAD 19da524 与之内容 diff 全量恒等），本轮验证恒等后沿用该树并删除嵌套误克隆——git status 非干净为前轮产物态非污染，见 notes/environment 本轮条目）。rustup stable 1.100.1 前台装（USTC 9.0MB/s 当期最快）后钉版 **nightly-2026-12-20**（rustc 1.103.0-nightly 1e69bab43 2026-12-19 与基线 commit 逐字一致，USTC dated 清单在架）补装、stable 卸载腾盘、default 指钉版；cargo rsproxy sparse（~/.cargo/config.toml 两节式，无 [registry] 节）；bb v1.13.232 落 `.tools/babashka/bb` + APS 仓 accaa33 落 `.tools/Acceptance-Pipeline-Specification`（mutator patch 干净 apply，bb 任务仓目录内调用沿袭）；pip 五件（pyte/wcwidth/torf/libtorrent 2.1.3.0/bencodepy）aliyun 装齐；度量件（llvm-cov/PMD/cargo-mutants）未装机——coder 轮无度量职责（SKILL 不负责内容），QA/cleaner/architect 轮按 engineering.md「工具启动」条款重建。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 MDM 移植 + BT 引擎 + TUI + libtorrent crate 协议核心，引擎编排层已下沉 libtorrent）。需求权威 = `mission.md`（**v1.84**）+ `mission/phase-01.md`（v1.61）+ `phase-02.md`（v1.30）+ `phase-03.md`（v1.8）+ `phase-04.md`（v1.2）+ `phase-05.md`（v1.7）；ezr 不做旧版本兼容（操作者钦定沿袭）。
- ezr-demo：仓内 TUI 界面演示原型（镜像参照物，历轮零触碰，沿 20261109 豁免裁决；CW-07 加宽仅产品面，demo 不同步）。
- 前轮链条：specifier → coder（crate 化/余量移植 轮二～轮十一）→ specifier（收口三轮）→ coder（遗留销项）→ architect（引擎下沉）→ QA（销项）→ specifier（遗留裁决轮）→ coder（销项轮）→ specifier（嵌套树改判轮）→ coder（全新环境基线轮）→ cleaner（清理轮）→ architect（展示层协议库隔离轮）→ hardender（变异消费面加固轮）→ hardender（软 Gherkin 执行层重建与全量实跑）→ QA（20261221 终验全量收口）→ specifier（20261221 裁决收口）→ **coder（本轮：CW-07 加宽实现）**。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| 历轮至 hardender | phase-01/02/03/05 规格三层 + 产品端全量实现 + MDM 引擎 + libtorrent crate + 加固测试族 + 协议面差分变异 + 软 Gherkin 执行层 | 已交付（历轮 handoff 归档） | 变异 392 点非等价存活率 0；soft 账守恒 1426 = 1409 + 17；三账全绿 |
| QA（20261221 终验轮） | 基线八项全绿逐字恒等 + 23 runner 套件全量实跑 304P/0F/4S + QA-PC-15 可执行化销欠账 + cmd_window 三处期号同步 + fixture 侧假红加固三处 + 产品源码零改动 | 已交付（20261221 归档） | 基线八项：fmt/clippy/bin 1433P/crate 565P/集成 2505P/hardening 18P/arch_check 25 规则/属性 12/12 |
| specifier（20261221 裁决收口轮） | 三件待裁决项收口：①PC-15 规格面三层同步 + runner docstring 同步（断言零改动）；②CW-07 加宽基线落规格（features/06 场景 07 全文可见判据行 + features/01 场景 19 几何过渡注记 + qa/06 + qa/01 落录）；③mission.md v1.84 + phase-03 v1.8 版本登记；④经验分流三条 | 已交付（20261221 归档） | APS parser 3/3 exit 0；dry-check 基线差分 delta=0；产品源码/ezr-demo 零改动 |
| **coder（本轮，20261221 CW-07 加宽实现轮）** | ①`src/ui/help.rs` HELP_W 70→**86**（D168）+ 测试几何三处随动 + 过期措辞「D59 无磁力链」机械对齐 + 过期截断注释更新；②`suite_tui_display.py` _case_19 宽度断言 69→85 + CW-07/D168 全文锚新增 + docstring 同步；③`suite_cmd_window.py` _case_7 过渡态可见段双锚退役 → 全文锚；④D168 登记；⑤经验两条入 notes/environment.md + INDEX 一行 | 已交付（本轮归档待 complete） | TDD 红（help.rs:234 全文断言截断失败）→ 绿（help_ 10 测全过）；基线八项全绿恒等（bin 1433P/crate 565P/集成 2505P/hardening 18P/属性 12/12/arch_check 全过/fmt CLEAN/clippy 0）；双 runner 实跑绿（cmd_window 8P/0F + tui_display 25P/0F） |

### 遗留受限项（当前有效）
- **已定案验收边界（非待办）**：①LSD 多播 e2e 拨号臂 = 永久 S（qa/15 v1.3）；②QA-MG-07 demo 演示臂 S（demo 永久豁免沿袭）；③demo PTY verify 家族沿袭不修（20261110 裁决）；④QA-AB-07 D53 退役留空位（规程钦定）；⑤QA-AL-07 封禁 IP TEST-NET 沙箱无可达对端 S（环境判据内嵌）；⑥QA-HT-10 稀疏判据 S 兜底（overlay fs 不物化稀疏，环境判据内嵌）。
- **满载敏感点三处（非缺陷，判别法归档 notes/testing.md）**：`reconfigure_task_limit_slows_within_burst_window`、`socks5_non_connect_command_replies_07`、`ezr-fixture stall_ms_delays_body_after_headers`。
- **CRAP/CPD 口径漂移登记（非缺陷，非待办）**：CRAP actionable 181（ezr 63 + crate 118）；CPD 合并扫描 468 组精确恒同（ezr-only 131）。下游对账命令见 QA 终验轮 handoff 二·验证证据③（口径不变；本轮产品面仅常量与测试断言改动，度量账预期不敏感）。
- **runner 臂覆盖缺口登记（沿袭，非本轮新增）**：qa/14-dht（7）/15-pex-lsd（5）/16-bep10-fast（6）/18-trackers-discovery（3）四文档 21 用例无独立 runner 臂；qa/01-throttle（TP-08/09/11/12）与 qa/08-modify-bt（MB-01/02/04-07/09/13）部分行同形态。是否立专项可执行化轮由操作者决定。
- **架构裁决登记（沿袭生效）**：CRAP 残余不拆 + 变异点 >100 文件 12 个维持不拆 + CPD 克隆消费面 + engine/mod.rs 协议枢纽维持——均沿 architect 20261110/20261124/20261221 判例。
- **同窗更长行观察项（待操作者裁决，沿袭）**：帮助窗 BT 组「鼠标滚轮」条目值 110 显示列（键+值 118 列）在 86 列窗口下仍将截断——「全条目单行全文可见」是否立为新基线由操作者裁决（裁「是」则窗宽 ≥ ~122 列、80 列终端下不可用；裁「否」则现状即终态）。
- **工具链**：钉版 nightly-2026-12-20 + rustfmt/clippy 已装机；llvm-tools-preview 未装（本轮无覆盖率/变异/CRAP 职责）；度量三件未装机（同上，按需轮重建）；bb/APS 已装机（见会话行环境）。
- 本轮无 blocked。

### 实现定义值登记
- D151–D167 登记沿袭生效。
- **D168（本轮新增）= 帮助窗宽度 HELP_W 86**：终态判据 = 容纳【命令窗口（A）】组「输入内容」条目值全文案（64 显示列）单行完整可见不截断（features/06 场景 07 加宽基线 + qa/06 QA-CW-07 + qa/01 QA-TD-19 终态）；推导 = 边框 2 + kd 行前缀 4 + 键列 pad_right 16 + 值文案 64 显示列（east_asian_width 计量）= 86；HELP_H 24 不变；落地前 70×24 过渡态退役。

## 二、当前产出情况

### 本会话产物清单
1. `project/ezr/src/ui/help.rs`：HELP_W 70→86（D168）；测试 `help_window_geometry_and_sections` 全文断言新增（64 显示列全文案单行完整可见）+ 几何三处随动（area (17,8,86,24)、滚动条列 17+86−1、位置记忆 (3,5,86,24)）+ 断言消息过期措辞「D59 无磁力链」→「CW-07 加宽基线」机械对齐（QA 终验轮登记沿袭销案）+ 「拖拽滑块」条目截断注记更新（加宽后值全文可见）；`help_scroll_clamps_to_last_page_and_scrollbar` 滚动条列随动。
2. `project/qa/runners/suite_tui_display.py`：_case_19 宽度断言 `r−l == 69` → `r−l == 85`（86 列）+ 注释/docstring 同步 + 滚动收集全文中新增 CW-07/D168 全文锚断言。
3. `project/qa/runners/suite_cmd_window.py`：_case_7 过渡态「可见段双锚」（`http(s) URL / 本地 .torrent 路径` + `磁力链接`）退役 → 全文锚（全文案 64 显示列单行完整可见，CW-07/D168）。
4. `project/notes/environment.md`：本轮条目五则（镜像复测/嵌套 mv 陷阱判别/前会话树 git 形态/磁盘账/width 计量口径）。
5. `project/notes/INDEX.md`：本轮索引行。
6. `project/handoff.md`：本文件。
- **产品行为变更面 = 帮助窗宽度一维**：`git status` 变更 = 上轮 specifier 裁决收口轮 13 文件 staged-M（沿袭未提交态）+ 本轮上述 6 文件；ezr-demo 零触碰（豁免沿袭）。

### 验证证据
| 验证项 | 结果 | 命令（可复现） |
|---|---|---|
| cargo fmt | CLEAN | `cargo fmt --check`（project/ezr） |
| clippy | 0 警告 | `cargo clippy --all-targets`（RUSTUP_TOOLCHAIN=nightly-2026-12-20） |
| bin 单测 | **1433P / 0F**（与基线恒等） | `cargo test --bin ezr`（187s） |
| crate 测试 | **565P / 0F（4 ignored）**（恒等） | `cargo test -p libtorrent`（lib unittests） |
| 集成全量 | **2505P / 0F exit 0**（恒等；分项复算：main 1433 + fixture 46 + mktorrent 6 + proxy 24 + g_live 993 + g_main 2 + g_proxy 1） | `cargo test --test hardening_g_live` 等 3 目标 + `cargo test --bin ezr-fixture/ezr-mktorrent/ezr-proxy`（--tests 口径 = 全部 test result 行求和） |
| hardening_protocol | **18P / 0F**（恒等） | `cargo test -p libtorrent --test hardening_protocol` |
| 属性测试 | **12/12**（恒等） | `cargo test -p libtorrent property_tests::` |
| arch_check | 全部边界规则通过（25 规则） | `bash scripts/arch_check.sh`（project/ezr） |
| suite_cmd_window | **8P / 0F / 0S**（QA-CW-07 全文判据实跑过） | `python3 project/qa/runners/suite_cmd_window.py` |
| suite_tui_display | **25P / 0F / 0S**（QA-TD-19 86 列 + 全文锚实跑过） | `python3 project/qa/runners/suite_tui_display.py` |
| 编辑读回探针 | py_compile 2 runner 过 + 布尔探针 9 项全过（全文锚在位/旧锚退役/HELP_W 86/几何随动/过期措辞退役） | python3 布尔断言逐项 |
| TDD 红绿链 | 红实录：改测试后 `cargo test --bin ezr help_window` FAILED（help.rs:234 全文断言截断）→ HELP_W 86 后同过滤 10 测全过 | 见 .work/tmp/tdd-red.log / tdd-green.log（会话级） |

### 对账口径
- 基线八项（QA 终验轮）逐字恒等：bin 1433P / crate 565P（4 ignored）/ 集成 2505P / hardening 18P / 属性 12/12 / fmt CLEAN / clippy 0 / arch_check 全过。**集成账分项勘误补记**：历轮笔记「mkt 1P」过期——mktorrent 实为 **6P**（nested_tree_cli_contract 等销项轮 +5 随树入账），2505 = 1433 + 46 + 6 + 24 + 993 + 2 + 1 分项复算自洽。
- 行为变更面仅帮助窗宽度：help.rs 自身测试 + 双 runner 实跑即覆盖变更面；其余测试零改动全绿恒等 = 无波及证据。
- 同窗更长行（BT 组「鼠标滚轮」110 显示列）仍截断 = 登记观察项（待操作者裁决），非缺陷。

### 待办与待批（未决项）
- **无 blocked、无产品缺陷待修、无本角色新增待办**。沿袭待办（均不阻塞下游）：
  1. **同窗更长行观察项（待操作者裁决）**：帮助窗 BT 组「鼠标滚轮」条目值 110 显示列在 86 列窗仍截断——「全条目单行全文可见」是否立为新基线由操作者裁决（裁「是」需先经 specifier 微轮修订判据行再交 coder 落地；裁「否」现状即终态）。
  2. **runner 臂覆盖缺口专项轮（沿袭登记，由操作者决定是否立项）**：四文档 21 用例 + MB/TP 部分行。
- 满载敏感点 / CRAP 噪声带 / 验收边界等沿袭登记见一·遗留受限项（均为非待办状态账）。

### 移交建议
- 下一角色 **six-pack/cleaner**（沿 coder SKILL 移交建议）：CW-07 加宽已落地、基线八项恒等全绿，cleaner 可做保持行为清理与度量收敛（度量三件按「工具启动」条款重建）；若操作者选择直接续跑 QA/其他角色，基线账与本轮 runner 实跑证据可直接复用。
- 产品侧新 feature 迭代：specifier 新需求轮（操作者显式启动）。

By coder.
