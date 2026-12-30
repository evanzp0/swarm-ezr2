# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/QA（20261229 全量回归与全局总账复算收口轮）**
> 路径：specifier → coder 四轮 → cleaner → architect → hardender 20261224..26-2 ✓ → hardender 20261227（中断保存）→ hardender 20261228 → hardender 20261228-2 ✓ → QA 20261228 ✓ → specifier 20261229 ✓ → coder 20261229 ✓（D173 实现）→ specifier 20261229-2 ✓（spec 三层同步收口）→ coder 20261229-2 ✓（QA-EF-04⑥ 观察臂实装 + declared_fast 方向翻正）→ specifier 20261229-3 ✓（EF-05 立项注回填结案）→ specifier 20261229-4 ✓（同族立项注四处结案）→ **本轮 QA 20261229 ✓（收口轮：six-pack 流转路径走完，工作流完结）**
> 会话：six-pack-qa-20261229（上游交接 = specifier 20261229-4 handoff 开放项「27 套件全局总账复算（QA 轮）」+ 操作者 chat 指令「执行 six-pack/QA，合理正确前提下自行决策解决遗留问题」）
> 环境：仓库落位 /home/z/my-project/swarm-ezr2（GitHub HEAD 627a6f5 与最近归档逐文件 diff 清零一致，工作区以归档口径恢复沿用）；符号链接桥 /home/z/swarm-ezr2 在位（勿删）。本轮按 notes/environment.md 协议重建环境：钉版 nightly-2026-12-20（rustc 1.103.0-nightly 1e69bab43，rustfmt/clippy/llvm-tools 全在位）+ ~/.cargo/config.toml rsproxy sparse + 紧凑 rustflags lld 桥（rust-lld → ~/.local/bin）+ venv QA 依赖补装（pyte/wcwidth/torf、libtorrent==2.1.3 wheel、bencodepy）+ .tools/PMD 7.16.0。bb/APS 仓未装（本轮零 .feature 改动无 APS 探针需求；下游涉及时按 notes/environment.md 补装）。顺序前台执行、全程不并发不后台。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 + BT 引擎 + TUI + libtorrent crate 协议核心）。需求权威 = `mission.md` + `mission/phase-01..05.md`；ezr 不做旧版本兼容。
- ezr-demo：仓内演示原型（永久豁免六包各角色）。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| 历轮至 specifier 20261229-4 | 规格三层 + 产品全量实现 + 修复族 + 测试 + 套件实跑账 + spec 三层同步收口 + QA-EF-04⑥ 观察臂实装 + declared_fast 方向翻正 + EF-05 与同族 20261221 立项注回填结案（qa/14/15/16/18 四处） | 已交付（归档沿袭） | workspace 3287P/0F；fmt/clippy 0/0；受影响七套件 71P/0F/2S；四套件实跑账 dht 7P/pex_lsd 5P/1S/trackers_discovery 3P/bep10_fast 6P 全绿 |
| **QA 20261229（本轮，收口轮）** | 27 套件全量回归 + 全局总账复算（**P=325 F=0 S=5**，S 全部沿袭登记项零新增）+ CRAP/DRY 工具账（CRAP：行覆盖 97.0%、REG(cov=1)=37、ACTIONABLE=63，bin 单目标口径；DRY：PMD 7.16.0 src-only 117 组 = 测试面 112 + 产品源 5）+ notes/testing.md 三条经验 + 本 handoff 重写 | 已交付 | 27/27 套件零 F、零回归（与沿袭分项账逐套件对账一致）；插桩单测 1512 绿（437s）；产品代码/features/qa 规程零改动（git 跟踪面 pristine） |

### 遗留受限项（当前有效）
- **沿袭登记（本轮复核，全部按登记口径复现为 S/豁免，零新增）**：QA-PL-02-LOCALNET（沙箱对端全 127.0.0.1）、QA-HT-10 稀疏兜底（文件系统不支持稀疏）、QA-AB-07 规程钦定退役、QA-MG-07 demo 豁免、QA-AL-07 TEST-NET 192.0.2.x 沙箱不可达；QA-HT-09 类沙箱 4G/2 核约束（本轮沙箱实测 8G/2 核，约束口径沿登记）；QA-BE-19 观察窗竞速三证法口径（本轮实测 P，无需处置）。
- **工具面**：CRAP actionable 63 项为沿袭账户（低 cov 项集中于 main/nat/sentinel/mouse-UI 环境边界，属「不适合测试环境的模块」边界形态，非本轮新增回归）；产品源克隆 5 组移交 cleaner/architect 参考（见移交建议）。
- **环境面**：bb/APS 未装（无需求，下游按需补装）；沙箱回收后按 notes/environment.md 重建（本轮已验证该协议可完整重建）。

### 实现定义值登记
- 三判据阈值维持 D67 实现定义值；leech_ban_minutes 默认 60；allowed fast k=10（BEP 6 算法仅 IPv4）沿袭。
- 本轮无新增实现定义值（纯回归验证，产品代码零改动）。

## 二、当前产出情况

### 本会话产物清单
- `project/interim/QA-20261229/ledger.md`：全局总账复算正本——27 套件分项明细表（每套件 P/F/S + S 归因 + 执行形态）与 Σ 复算账（P=325 F=0 S=5）。
- `project/interim/QA-20261229/logs/`：33 个套件日志（含 QA_ONLY 分块日志），每套件 summary 行可复算。
- `project/interim/QA-20261229/crap-report-bin.txt`：CRAP 完整报告（bin 单目标直采、段级过滤 lcov 口径）。
- `project/interim/QA-20261229/cpd-src-only.txt`：PMD CPD src-only 完整报告（--language rust --minimum-tokens 70）。
- `project/notes/testing.md`：追加「QA 全量回归轮锚（20261229-QA 追加）」三条（分块画像与常驻 skip 记账法、CRAP/DRY 账户轮登记纪律、插桩子进程 profraw 泄漏面）；INDEX 零变更（testing.md 已索引）。
- 本 handoff 重写。产品源码、features/、qa/ 规程、runners/ 全部零改动。

### 验证证据
| 验证项 | 结果 | 命令（cwd=/home/z/my-project/swarm-ezr2） |
|---|---|---|
| 27 套件全量回归 | **325P / 0F / 5S**（S = AB-07/AL-07/HT-10/PL-02-LOCALNET/MG-07 沿袭登记项） | 逐套件 `timeout 570 /home/z/.venv/bin/python project/qa/runners/suite_*.py`（超窗三套按 QA_ONLY 完整用例号分块）；明细 = interim/QA-20261229/ledger.md |
| 插桩单元测试（CRAP 管线伴随） | 1512 passed / 0 failed（437s） | `RUSTFLAGS="-C instrument-coverage" cargo test --bin ezr --no-run --target-dir .work/tmp/cov-target` + 显式 LLVM_PROFILE_FILE 直跑测试二进制 |
| CRAP（受限近似口径，crap_calc.py bug27 既定口径） | 行覆盖 97.0%（41166/42438）；REG(cov=1)=37（锚 38 漂移 −1：锚轮后产品/测试变更 + FN 分段漂移，规范集核心锚完整）；ACTIONABLE_COUNT=63（沿袭账户形态） | 管线与报告 = interim/QA-20261229/crap-report-bin.txt（口径注记在内） |
| DRY（PMD 7.16.0 CPD） | src-only 117 组（锚 110 +7：区域划分 = 测试面 112 + 产品源 5——bt_dialog/dialogs、mouse×2、bt_dialog/cmd、ui/bt_dialog/btn 克隆族；产品源克隆面稳定个位数） | `.tools/pmd-bin-7.16.0/bin/pmd cpd --dir project/ezr/src --language rust --minimum-tokens 70`（exit 4 = 有克隆属正常） |
| 工作区 pristine | git 跟踪面零改动；profraw 残留清零 | `git status --short`（仅 ?? interim/QA-20261229/）+ `find project -name "*.profraw"` 零命中 |

### 对账口径
- 总账自洽：Σ 分项 P = 325、S 记录 5 条逐条可溯（ledger.md 分项表），复算判据达成。
- 与沿袭分项账对账：dht 7P/0F/0S、pex_lsd 5P/0F/1S、trackers_discovery 3P/0F/0S、bep10_fast 6P/0F/0S、ui_conns 18P/0F/0S、bt_anti_leech 7 例+AL-07 S、http_turbo 22P/1S（HT-10）——全部一致，零回归零新增 F。
- CRAP/DRY 锚漂移处置：两工具均登记本轮实测为新基线（含工具版本号与口径注记），漂移归因如实登记（notes/testing.md「QA 全量回归轮锚」），不把本轮口径数字冒充基线口径。
- 观察项（非缺陷）：bep10_fast/magnet_task fixture 线程 ConnectionResetError（元数据交换期产品侧拆连）、download_engine https 桩 BrokenPipeError——对应用例全 P，沙箱噪声类沿 notes 口径不追。

### 待办与待批
- 本轮无新增待办与待批（上游唯一开放项「27 套件全局总账复算」就此结案；无阻塞、无未决澄清）。
- 合并吸收决策项（供后续按需吸收，非阻塞）：① 产品源克隆 5 组位置清单见 cpd-src-only.txt + notes/testing.md（cleaner/architect 参考面）；② CRAP actionable 63 为沿袭账户，comp>6 项的降 comp 属行为保持拆分（architect/cleaner 范畴），QA 不越权改动。

### 移交建议
- **six-pack 流转路径已走完（specifier → coder → cleaner → architect → hardender → QA → Done），工作流完结**。验证全绿、总账复算收口、无阻塞项。
- 若操作者继续迭代 ezr：新需求/修订沿 `bin/swarm begin six-pack/specifier` 重新开工（以本 handoff 为上游交接，spec 注记面全清、QA 账面为本轮基线）；若仅做质量收敛：`bin/swarm begin six-pack/cleaner`（DRY 产品源克隆 5 组 + CRAP comp>6 拆分为输入）。是否续跑由操作者显式决定（宪法「不自动流转」）。
