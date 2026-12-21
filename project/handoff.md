# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/QA（20261221 终验轮：最终独立验证全量收口——基线八项恒等 + 23 runner 套件 304P/0F/4S 全量实跑 + QA-PC-15 可执行化销欠账 + CRAP/CPD 双锚恒等 + 产品源码零改动；六包流转路径 specifier → coder → cleaner → architect → hardender → QA 已走完，工作流完结）**
> 路径：specifier（20261217 锁值同步）✓ → coder（20261218 crate 化轮）✓ → coder（20261218 余量移植轮）✓ → coder（20261219 轮二～轮十一）✓ → specifier（20261219/20 收口三轮）✓ → coder（20261220 遗留销项）✓ → architect（20261220 引擎下沉轮）✓ → QA（20261220 销项轮）✓ → specifier（20261220 遗留裁决轮）✓ → coder（20261220 销项轮）✓ → specifier（20261220 嵌套树改判轮）✓ → coder（20261220 全新环境基线轮）✓ → cleaner（20261220 清理轮）✓ → architect（20261221 展示层协议库隔离轮）✓ → hardender（20261221 变异消费面加固轮）✓ → hardender（20261221-2 遗留销项轮）✓ → **QA（本轮，20261221 终验轮）**
> 会话：six-pack-QA-20261221（上游交接 = hardender 20261221-2 轮产物 + 操作者 chat 指令「执行 six-pack/QA 遇到问题在合理和正确的前提下自行决策；不要并发执行，不要后台执行；遗留问题在 CHAT 中详细描述」）
> 环境：全新沙箱。仓库落位 **/home/z/swarm-ezr2**（历轮 stamps 约定路径；默认 projects 深路径致 CW-05 toast 截断假红，迁移根治——见 notes/environment）。rustup 钉版 nightly-2026-12-20（rustc 1.103.0-nightly 1e69bab43 2026-12-19，与上轮基线同 commit 零漂移；rsproxy dist 直链二进制前台装，官方脚本 UPDATE_ROOT 404 沿袭再证；RUSTUP_TOOLCHAIN env 每调用显式钉定纪律沿袭）；crates rsproxy sparse；pip aliyun（pyte/wcwidth/bencodepy/libtorrent 2.1.3）；度量件 cargo-llvm-cov 0.9.4 + PMD 7.29.0 与上轮基线精确同版；9.9G overlay 盘贴边处置实录（ENOSPC 假 FAIL 判别 + 删双 target + --test-threads=8，见 notes/environment）。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 MDM 移植 + BT 引擎 + TUI + libtorrent crate 协议核心，引擎编排层已下沉 libtorrent）。需求权威 = `mission.md`（**v1.83**）+ `mission/phase-01.md`（v1.61）+ `phase-02.md`（v1.30）+ `phase-03.md`（v1.7）+ `phase-04.md`（v1.2）+ `phase-05.md`（v1.7）；ezr 不做旧版本兼容（操作者钦定沿袭）。
- ezr-demo：仓内 TUI 界面演示原型（镜像参照物，历轮零触碰，沿 20261109 豁免裁决）。
- 前轮链条：specifier → coder（crate 化/余量移植 轮二～轮十一）→ specifier（收口三轮）→ coder（遗留销项）→ architect（引擎下沉）→ QA（销项）→ specifier（遗留裁决轮）→ coder（销项轮）→ specifier（嵌套树改判轮）→ coder（全新环境基线轮）→ cleaner（清理轮）→ architect（展示层协议库隔离轮）→ hardender（变异消费面加固轮）→ hardender（软 Gherkin 执行层重建与全量实跑）→ **QA（本轮：终验全量收口）**。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| 历轮至 cleaner | phase-01/02/03/05 规格三层 + 产品端全量实现 + MDM 引擎 + libtorrent crate + 加固测试族 + 四项裁决收口 | 已交付（历轮 handoff 归档） | cleaner：三账 bin 1433P + crate 558P + 集成 2505P 全绿；CRAP actionable 169 / CPD 592 对 / 变异点 5949 点登记 |
| architect（20261221） | 四阶段评审违规清单全 ∅ + arch_check 规则 24/25 + libtorrent 属性测试 5→12 + 既有属性域修复两型 + CRAP/变异点拆分边界裁决维持判例 | 已交付（20261221 归档） | 三账 bin 1433P/0F + crate 565P/0F（4 ignored）+ 集成 2505P exit 0；clippy 0 + fmt CLEAN；arch_check 25 规则全过；属性 12/12 |
| hardender（20261221） | libtorrent 协议面五文件清单制差分变异 392 点全判定（351 杀 + 2 超时杀 + 30 unviable + 9 等价论证）；新建 `libtorrent/tests/hardening_protocol.rs` 18 测；产品源码零改动 | 已交付（20261221 归档） | 变异 392 = 351C + 2T + 30U + 9E → 非等价存活率 0；加固套件 18/18 绿；三账全绿恒等；clippy 0 + fmt CLEAN；arch_check 25 规则全过 |
| hardender（20261221-2） | ①软 Gherkin 验收变异执行层五文件重建 + 校准三探针全过；②27 feature 1426 格全量实跑收口（1409 全杀 + 17 过滤等价，非等价存活率 0）；③equivalence-filter 17 条全 current；④基线八项全绿恒等复验；⑤CRAP/DRY 复跑对账；⑥产品源码零改动双证 | 已交付（20261221-2 归档） | soft 账守恒 1426 = 1409 + 17；语言变异 392 点账维持；CRAP 182（crate 恒等/ezr +1 噪声带）；CPD 468 组精确恒等 |
| **QA（本轮，20261221 终验轮）** | ①最终独立验证：基线八项全绿逐字恒等 + **23 runner 套件全量实跑 304P/0F/4S**（4S 全为钦定/环境判据）+ CRAP/CPD 双锚恒等；②QA-PC-15 可执行化新建（期号 03 规程注记欠账销案）+ cmd_window runner 三处期号 03 规格同步 + QA 文档注记三处；③fixture 侧假红加固三处（TW-03/MB-03/BE-19）；④产品源码零改动（git status 8 文件全在 project/qa/） | 已交付（本轮归档） | 基线八项：fmt CLEAN/clippy 0/bin 1433P/crate 565P/集成 2505P/hardening 18P/arch_check 25 规则/属性 12/12；CRAP 181 = ezr 63 + crate 118（crate 恒等，ezr −1 噪声带）；CPD 468 组 + ezr-only 131 双锚恒等 |

### 遗留受限项（当前有效）
- **已定案验收边界（非待办）**：①LSD 多播 e2e 拨号臂 = 永久 S（qa/15 v1.3）；②QA-MG-07 demo 演示臂 S（demo 永久豁免沿袭）；③demo PTY verify 家族沿袭不修（20261110 裁决）；④QA-AB-07 D53 退役留空位（规程钦定）；⑤QA-AL-07 封禁 IP TEST-NET 沙箱无可达对端 S（环境判据内嵌）；⑥QA-HT-10 稀疏判据 S 兜底（overlay fs 不物化稀疏，环境判据内嵌）。
- **满载敏感点三处（非缺陷，判别法归档 notes/testing.md）**：`reconfigure_task_limit_slows_within_burst_window`、`socks5_non_connect_command_replies_07`、`ezr-fixture stall_ms_delays_body_after_headers`——本轮基线三账复跑零触发。
- **CRAP/CPD 口径漂移登记（非缺陷，非待办）**：CRAP actionable 本轮实测 **181**（ezr 63 + crate 118）vs 上轮 182：**crate 侧精确恒等**，ezr −1 与上轮 +1 同属 FN 分段级测量噪声带（notes:1885 判例同族，方向向下非恶化）；行覆盖合并 94.5% 恒等。CPD 合并扫描 = **468 组精确恒等**（ezr-only 131 亦恒等；crate/跨包分箱 326/11 vs 上轮 328/9 属分箱启发式差异，总数与 ezr-only 双锚恒等）。下游对账命令见二·验证证据③。
- **规格互斥两处（待操作者/specifier 裁决，见二·待批）**：①QA-PC-15 ③「重复 dht_entries 启动成功去重」与 FR-02-35 严格校验互斥；②PC-15 判据「mini_dht_node 收 1 帧 ping」与实现事实（bootstrap = find_node + tick 校验 ping）不符。
- **UI 基线观察项（待操作者裁决，见二·待批）**：帮助窗 70×24 基线单行裁剪（demo 同构），「输入内容」条目全文案屏幕只见头段——加宽/折行属基线偏离需操作者钦定。
- **runner 臂覆盖缺口登记（非本轮新增，历史形态）**：qa/14-dht（7）/15-pex-lsd（5）/16-bep10-fast（6）/18-trackers-discovery（3）四文档 21 用例无独立 runner 臂（载体 = 引擎级 Rust 测试 + 套件交叉用例 + 部分判据不可 UI 观察）；qa/01-throttle（TP-08/09/11/12）与 qa/08-modify-bt（MB-01/02/04-07/09/13）部分行同形态。是否立专项可执行化轮由操作者决定。
- **架构裁决登记（沿袭生效）**：CRAP 残余不拆（分发核心族/加固消费面/适配器外壳判例）+ 变异点 >100 文件 12 个维持不拆 + CPD 克隆消费面 + engine/mod.rs 协议枢纽维持——均沿 architect 20261110/20261124/20261221 判例。
- **工具链**：RUSTUP_TOOLCHAIN env 钉定（每调用显式 export）；crates 源 = rsproxy sparse；llvm-cov 九目标管线命令见 notes/testing.md 本轮条。
- 本轮无 blocked。

### 实现定义值登记
- D151–D167 登记沿袭生效；本轮产品面零行为改动、无新增产品契约值。

## 二、当前产出情况

### 本会话产物清单
1. **全量实跑账**：23 runner 套件 304P / 0F / 4S（分账：config_template 5、add_task 24、slots_queue 15、resume_sidecar 15、retry_backoff 9、cmd_window 8、integrity_check 12、ui_pieces 7、persistence_config 15、named_proxy 18、throttle_proxy 10、download_engine 16、tui_display 25、ui_conns 18、http_turbo 22+1S、trackers_window 6、magnet_task 7+1S、reload_config 14、add_bt 11+1S、modify_task 10、bt_anti_leech 7+1S、modify_bt 5、bt_engine 25）。4S = AB-07 退役留空 / AL-07 TEST-NET 环境 / MG-07 demo 判例 / HT-10 稀疏兜底。
2. `project/qa/runners/suite_cmd_window.py`：三处期号 03 规格同步（BT 并发预填 64 · FR-02-25 v1.22；帮助磁力文案恢复锚渲染可见段 · FR-03-01⑦/D121；磁力臂退役改四类非法输入 × 五关闭通道）。
3. `project/qa/runners/suite_persistence_config.py`：**QA-PC-15 可执行化新建**（四组冒烟：默认 true 三行工作中 / 全 false 三行停用 / 重复条目拒绝启动 / 空数组仅监听零警告 + Ctrl+R 翻转双层观察 + 重启生效；MiniDhtNode 每轮独立实例）+ run() 注册扩至 15 用例。
4. `project/qa/runners/suite_trackers_window.py`：TW-03 下轮倒计时断言改有界重试（快照空帧假红加固）。
5. `project/qa/runners/suite_modify_bt.py`：MB-03 百分比锚改下界 ≥66.6（门控 partial-bytes 守恒口径，D150）+ 偏差注记。
6. `project/qa/runners/suite_bt_engine.py`：BE-19 混跑臂末段等待 300→420s（负载边界加固）。
7. `project/qa/runners/suite_magnet_task.py`：MiniDhtNode SO_REUSEADDR（复用端口防 Errno 98）。
8. `project/qa/01-persistence-config-qa.md`：PC-15 行判据注记（互斥条款 + 实现口径 + 欠账销案）；`project/qa/06-cmd-window-qa.md`：CW-02 并发 64 行拨正 + CW-07 渲染口径注记。
9. `project/notes/testing.md` / `environment.md` / `notes/INDEX.md`：本轮经验按归属分流追加（全量实跑形态、假红三型、PC-15 双层观察口径、帮助窗渲染判例、仓库路径约定、ENOSPC 判别、镜像复证、mv 跨设备陷阱）。
10. `project/handoff.md`：本文件。
- **产品行为零改动**：`git status --short` 全仓 8 文件全在 `project/qa/`（docs + runners），产品源码/规格 features/mission 零触碰；ezr-demo 零触碰。

### 验证证据
| 验证项 | 结果 | 命令/方法 |
|---|---|---|
| ①基线最终验证序列八项 | 八项全绿逐字恒等 | 1. `cargo fmt --check`（CLEAN）；2. `cargo clippy --all-targets`（0 警告）；3. `cargo test --bin ezr`（1433P/0F）；4. `cargo test -p libtorrent --lib`（565P/0F/4ign）；5. `cargo test --tests`（2505P exit 0，构成 1433+46+6+24+993+2+1）；6. `cargo test -p libtorrent --test hardening_protocol`（18P/0F）；7. `bash scripts/arch_check.sh`（25 规则 exit 0）；8. `cargo test -p libtorrent property_tests::`（12/12）。env：`RUSTUP_TOOLCHAIN=nightly-2026-12-20 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0` |
| ②23 套件实跑 | 304P/0F/4S | `python3 project/qa/runners/suite_<name>.py`（逐套tee 落盘 `.work/tmp/qa-logs/`；长套件 QA_ONLY 分批：bt_engine 三批、throttle_proxy 两批、bt_anti_leech 两批）；S 四项内嵌判据见一·遗留受限项 |
| ③CRAP/CPD 复跑 | CRAP 181；CPD 468 组 | CRAP：`CARGO_TARGET_DIR=.work/tmp/cov-target CARGO_PROFILE_{DEV,TEST}_DEBUG=line-tables-only INC=0 cargo llvm-cov --no-report --package ezr --package libtorrent --bins --lib --test hardening_g_live --test hardening_g_main --test hardening_g_proxy --test hardening_protocol` → `cargo llvm-cov report --lcov`（stdout 双份：默认 + `-p libtorrent`）→ `python3 project/qa/runners/crap_calc.py <lcov-ezr> <lcov-crate> project/ezr`（官方计数 = 第二节 comp≥7 ∧ cov<1.0 清单，尾部 ACTIONABLE_COUNT）。DRY：`.tools/pmd-bin-7.29.0/bin/pmd cpd --dir project/ezr --language rust --minimum-tokens 70`（EXIT=4 正常）→ `grep -c "^Found a"` = 468 |
| ④产品零改动 | git 8 文件全在 qa/ | `git status --short`（无 product/features/mission 面）；suite 修复全为 runner/文档面 |

### 对账口径
- 本轮为终验轮：产品源码零改动，三账基线恒等（bin 1433/集成 2505 与 hardender 基线逐字恒等），runner 全量实跑零 F。
- CRAP ±1（ezr 63 vs 64）与 CPD 分箱差（326/11 vs 328/9）均为登记在案的测量噪声带；总数/ezr-only/crate 三锚中 crate 与 ezr-only 精确恒等。
- 套件账目对 qa/*.md 行数：部分文档行由其他套件/单测/引擎级测试承载（跨引用如 TP-12↔MB-08、PC-13 判据键集已由 QA 销项轮补齐 45 键），PC-15 为唯一承诺「归下一 QA 轮」的欠账，本轮销案；其余覆盖缺口以登记代扩展（见遗留受限项）。

### 待办与待批（未决项）
- **无 blocked、无产品缺陷待修**。待操作者/specifier 裁决三件：
  1. **QA-PC-15 ③ 规格互斥**：feature 场景 15 And 行与 qa/15 行原文「dht_entries 重复条目启动成功、字符串精确去重」vs FR-02-35 严格校验实现（config.rs dht_entries_val/单测/模板注释/QA-PC-04 行集四方一致「重复项拒绝启动」；其引用「与 tracker 池同构」亦为拒绝语义）。runner 已按实现口径断言并注记；若裁「去重」需 specifier 修订 FR-02-35 口径 + 产品 config.rs 改判（现行为拒绝）。
  2. **PC-15 判据措辞**：「mini_dht_node 收 1 帧 ping」与实现不符——bootstrap = find_node（重复条目未去重会发 2 帧 find_node），入表后 5s tick 对 oldest_unqueried 补 1 帧 ping。runner 按 find_node 断言；措辞修订归 specifier。
  3. **帮助窗裁剪形态（CW-07）**：70×24 基线单行裁剪下「输入内容」条目全文案屏幕只见头段（数据层完整，demo 同构）。加宽/折行属 UI 基线偏离需操作者钦定；不裁块则现状即终态（runner 已按可见段锚定）。
- **登记项（非待批）**：runner 臂覆盖缺口四文档 21 用例 + MB/TP 部分行（见遗留受限项）——是否立专项可执行化轮由操作者决定；`src/ui/help.rs` 测试断言消息含过期措辞「D59 无磁力链」（行为断言已现行，仅消息文案漂移，归下一 coder 轮机械对齐）。

### 移交建议
- **six-pack 流转路径 specifier → coder → cleaner → architect → hardender → QA 已走完，工作流完结**（QA 为最后角色；验证通过、三账恒等、runner 全绿、度量双锚恒等）。
- 可选后续（独立轮次，操作者显式启动）：
  1. 操作者对上节三件待批裁决后，specifier 一轮收口（规格措辞/互斥条款修订，产品面或需 config.rs 配套改判）。
  2. runner 臂覆盖缺口专项轮（DH/PL/EF/DW 21 用例可执行化，成本较高：DHT/PeX/LSD/BEP10 fixture 族大部分已在 suite_magnet_task/套件内先行存在）。
  3. 产品侧新 feature 迭代：specifier 新需求轮。

By QA.
