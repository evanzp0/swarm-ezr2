# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/cleaner（20261220 清理轮：CRAP 受限近似口径重建 + 20 测纯追加收敛 actionable 181→169 + supervisor mock Range 28 行×2 DRY 提取 + 变异点扫描 5949 登记 + 三账全绿 clippy 0/fmt CLEAN；产品行为零改动）**
> 路径：specifier（20261217 锁值同步）✓ → coder（20261218 crate 化轮）✓ → coder（20261218 余量移植轮）✓ → coder（20261219 轮二～轮十一）✓ → specifier（20261219/20 收口三轮）✓ → coder（20261220 遗留销项）✓ → architect（20261220 引擎下沉轮）✓ → QA（20261220 销项轮）✓ → specifier（20261220 遗留裁决轮）✓ → coder（20261220 销项轮）✓ → specifier（20261220 嵌套树改判轮）✓ → coder（20261220 全新环境基线轮）✓ → **cleaner（本轮，20261220 清理轮）**
> 会话：six-pack-cleaner-20261220-clean（上游交接 = coder 全新环境基线轮产物 + 操作者 chat 指令「执行 six-pack/cleaner 自行决策，不要留下遗留问题；ezr 不需要兼容旧的版本」）
> 环境：全新沙箱。rustup stable 1.100.1 + nightly 1.103.0-nightly 1e69bab43 2026-12-19（minimal+rustfmt+clippy+llvm-tools-preview，rsproxy dist 27MB/s 直链 rustup-init 前台装齐）；crates 源 rsproxy sparse 本轮全程可用（上轮 502 未复现，`~/.cargo/config.toml` source replace-with）；度量三件装齐——cargo-llvm-cov 0.9.4 + cargo-mutants 27.1.0（gh-proxy 预编译直链落 ~/.cargo/bin）+ PMD 7.29.0（gh-proxy 直链落 `.tools/pmd`，zip 完整性探针过）；cargo 须 PATH 注入（~/.cargo/bin）；盘 9.9G 全程 CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 + build→clean→coverage→clean→test 分相清理。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 MDM 移植 + BT 引擎 + TUI + libtorrent crate 协议核心）。需求权威 = `mission.md`（**v1.83**）+ `mission/phase-01.md`（v1.61）+ `phase-02.md`（v1.30）+ `phase-03.md`（v1.7）+ `phase-04.md`（**v1.2**）+ `phase-05.md`（v1.7）；ezr 不做旧版本兼容（操作者钦定沿袭）。
- ezr-demo：仓内 TUI 界面演示原型（镜像参照物，本轮零触碰，沿 20261109 豁免裁决）。
- 前轮链条：specifier → coder（crate 化/余量移植 轮二～轮十一）→ specifier（收口三轮）→ coder（遗留销项）→ architect（引擎下沉）→ QA（销项）→ specifier（遗留裁决轮）→ coder（销项轮）→ specifier（嵌套树改判轮）→ coder（全新环境基线轮）→ **cleaner（本轮：清理与度量收敛，产品行为零改动）**。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| 历轮至 coder 基线轮 | phase-01/02/03/05 规格三层 + 产品端全量实现 + MDM 引擎 + libtorrent crate + 加固测试族 + 四项裁决收口 | 已交付（历轮 handoff 归档） | coder 基线轮：bin 1430P + crate 541P + 集成 2501P；clippy 0 警告 + fmt CLEAN |
| **cleaner（本轮，20261220 清理轮）** | ①CRAP 受限近似口径重建登记（历史脚本失传重推）+ 补 20 测纯追加（crate 17 + ezr 3）；②supervisor mock Range 应答 28 行×2 提取 `mock_range_parts`（DRY，ezr CPD 132→130 对）；③变异点扫描 5949 点/101 文件登记（>100 文件沿 architect 判例维持 hardender 消费面）；④满载假 FAIL 第三实例（ezr-fixture stall_ms）入册；⑤notes 三文件经验沉淀 | 已交付（本轮归档） | 三账全绿：bin **1433P/0F**（+3）+ crate **558P/0F**（+17，4 ignored）+ 集成全量 **2505P** exit 0（2501+3 直计+1 include! 收编复制）；clippy --all-targets **0 警告** + fmt --check CLEAN；行覆盖 ezr 95.9→**96.0%** / crate 88.8→**89.7%**；CRAP actionable 本口径 181→**169** |

### 遗留受限项（当前有效）
- **已定案验收边界（非待办）**：①LSD 多播 e2e 拨号臂 = 永久 S——沙箱多播 loopback 不可达（qa/15 v1.3 定案）；②QA-MG-07 demo 演示臂 S（demo 永久豁免沿袭 20261109）；③demo PTY verify 家族沿袭不修（20261110 裁决）。
- **满载敏感点三处（非缺陷，判别法已归档 notes/testing.md）**：`reconfigure_task_limit_slows_within_burst_window`、`socks5_non_connect_command_replies_07`、`ezr-fixture stall_ms_delays_body_after_headers`——整账满载跑偶发，隔离复跑 + 整账复跑全绿即假 FAIL；本轮 coverage 阶段 socks5_07 与整账阶段 stall_ms 各触发一次，均按判据判别归档。
- **度量口径登记（判例性，非缺陷）**：①CRAP 无标准 Rust 工具，沿用受限近似（lcov 行覆盖 + 语法决策点 comp 代公式），重推口径与登记基线 62 不可直比（历史 crap_calc.py 随沙箱失传、决策点计数集不同），本轮起以重推口径为准（actionable 起点 181、终态 169），口径全文登记 notes/testing.md；②CPD = PMD 7.29 cpd tokens 70、域 = 双包 src 全树、对数 = 每块文件对计（本轮 592 对：ezr 130 + crate 462），与历史 223 对口径不同不可直比；③变异点扫描 = cargo-mutants 27.1.0 `--list`（5949 点/101 文件），>100 点文件（mouse 236/textfield 226/scrollbar 223/multiline 215/bt_dialog 198+182/config 172/download 152/routing 148/planner 138/popups 127/tick 123 等）沿 architect 20261110/20261124 判例**维持不拆**（均已 hardender 全判定加固、存活率 0，拆分属变异加固消费面就绪形态）。
- **CRAP 残余登记（169 条，非待办）**：comp≥7 的 115 条 = 分发核心族（keys/mouse/dialog_keys/cmd 路由、peerwire/peer/utp 协议分派、engine run 闭包——architect「路由/守卫链=本质复杂度不拆、engine 协调枢纽拆分属不安全类」判例）+ 加固消费面（config/planner/UI 原语——hardender 全判定）+ 适配器外壳（nat/upnp 守护循环、main/bin 入口——SKILL 明示排除在测试工具之外）；comp≤6 的 54 条 = cov 缺口在异步引擎臂/网络栈路径（webrtc DataChannel、metasession session_loop 错误臂、trackpool ws 族），补测性价比低，登记为 hardender/QA 轮可选深化面。
- **工具链**：cargo 须 PATH 注入（~/.cargo/bin）；nightly 无日期钉版（rust-toolchain.toml channel=nightly，当期 1.103.0-nightly 1e69bab43 2026-12-19，较上轮 +1 日 clippy 无漂移）；crates 源 = rsproxy sparse（当期实测可用）；GitHub 直连超时时 gh-proxy.com 前缀；度量三件安装位置见环境行；盘 9.9G 分相清理纪律见 notes/environment.md 本轮条。
- 本轮无 blocked、无待批、无待办。

### 实现定义值登记
- D151–D167 登记沿袭生效；本轮产品面零行为改动、无新增产品契约值；`mock_range_parts` 为测试夹具内部提取（cfg(test) 域，非产品契约）。

## 二、当前产出情况

### 本会话产物清单
1. `project/ezr/libtorrent/src/dht.rs`：**纯追加 10 测**（tests 模块末尾）——on_query 全臂（ping/find_node 含 nodes6/get_peers 含 token+values+values6+订阅自宣告臂/缺与碎 info_hash 203/announce 合法令牌入库含 implied_port=1/坏令牌与缺 port 203/sample_infohashes/未知方法 204）+ on_datagram 错误账（203 计 mark_fail/204 跳过）+ `parse_compact_peers6`/`compact_peers6_bytes` 往返与残块拒绝。
2. `project/ezr/libtorrent/src/lsd.rs`：**纯追加 6 测**——`msg_admit_ref` 三臂直测、on_packet 解析失败静默、BT-SEARCH 应答实收、BT-MSG 提示投递 + 去重窗内拒绝 + 异源重接纳、未订阅不投递、tick 到期重宣告 + 未拥有条目不刷新。
3. `project/ezr/libtorrent/src/proxy.rs`：**纯追加 1 测**——Socks5Error Display 四变体文案锁定。
4. `project/ezr/src/model/sizefmt.rs`：**纯追加 1 测**——fmt_size_pair MB/KB 档。
5. `project/ezr/src/ui/text.rs`：**纯追加 1 测**——slice_spans 零宽段（VS15）跳过。
6. `project/ezr/src/ui/popups.rs`：**纯追加 1 测**——discovery_counts 按 flag 分流 leech/seed 与零对臂。
7. `project/ezr/src/engine/supervisor/mod.rs`：mock_server 与 logging_mock_server 的 Range 应答计算 28 行×2 提取 `mock_range_parts`（cfg(test) 域，行为等价）。
8. `project/notes/testing.md`：本轮追加 3 则（CRAP 口径重建登记/满载假 FAIL 第三实例/度量脚本管道杀死残旧账）。
9. `project/notes/environment.md`：本轮追加 3 则（镜像当期实测/9.9G 盘 coverage 贴边处置/cover 阶段顺序提示）。
10. `project/notes/INDEX.md`：头部补本轮一行（既有惯例格式）。
11. `project/handoff.md`：本文件。
- 产品行为零改动：全部改动 = 测试纯追加 + cfg(test) 夹具提取；产品源（cfg(test) 之外）零改动；mission/features/qa 规格三层零改动；ezr-demo 零触碰。

### 验证证据
| 验证项 | 结果 | 命令/方法 |
|---|---|---|
| 测试三账 | 主 bin **1433P/0F**（187.24s）+ crate **558P/0F**（4 ignored，40.95s）+ 集成全量 `cargo test --tests` exit 0 合计 **2505P/0F**——基线 1430/541/2501 + 20 新测自洽（集成 2505 = 2501 + 3 直计 + 1 include! 收编复制） | CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0，改动后终跑 |
| 新测有效性 | 20 新测全绿（中间态曾 1 失败 = 我方断言对 slice_by_width 语义假设错误，核对实现后撤错测留对测；1 失败 = 错误报文无应答形态误用 roundtrip，改直发+pump 后绿） | 逐模块 cargo test 过滤跑 + 全量终跑 |
| lint | `cargo clippy --all-targets` **0 警告**（nightly 1.103.0-nightly 1e69bab43，上轮 +1 日无漂移）；`cargo fmt --check` CLEAN | 改动后复跑 |
| 覆盖率 | 行覆盖 ezr **96.0%**（43677/45508，前值 95.9%）+ crate **89.7%**（28064/31300，前值 88.8%） | cargo-llvm-cov 0.9.4 三段 --no-report 累积 + report 分包 lcov（ezr2/libtorrent2），属性测试 --skip |
| CRAP | actionable **181→169**（ezr 83→81 / crate 98→88）；20 新测收敛 12 条（dht on_query 族/lsd 族/proxy Display/紧凑端点等），重复 FN 实例化记录按起始行并域 | 重推口径 crap_calc（notes/testing.md 登记），lcov 终值复算 |
| DRY | ezr CPD **132→130 对**（supervisor Range 块提取 −2）、块 117→116；crate 326 块/462 对恒等（本轮未触） | PMD 7.29 cpd -d src --language rust --minimum-tokens 70，前后同域同参 |
| 变异点扫描 | **5949 点 / 101 文件**，与上轮基线恒等（改动均为 cfg(test) 域，产品变异面零变化）；>100 文件清单见遗留登记 | cargo-mutants 27.1.0 --list（未跑变异测试，沿 SKILL 边界） |
| 满载假 FAIL 判别 | coverage 阶段 socks5_07 FAIL → 隔离 24P 绿；终验整账首跑 ezr-fixture stall_ms FAIL → 隔离 1P 绿 + 整账复跑全绿——两例均按 notes/testing.md 判据归档 | 隔离复跑 + 整账复跑 |

### 对账口径
- 本轮为清理/度量轮：产品行为零改动，三账增量全部来自纯追加测试（bin +3、crate +17、集成 +3 直计 +1 include! 复制），账目自洽可复算。
- CRAP/CPD 与历史登记数字不可直比（口径差异已在遗留项登记）；后续轮以本轮重推口径与 592 对/169 条为对比基线。
- 镜像速度随时间漂移（既有纪律）：本轮 rsproxy dist+sparse 双通道当期最快可用；后续会话开工按当期实测重选。
- cleaner 未运行 APS/QA e2e 套件（SKILL 边界：忽略 specifier 端到端 QA 套件，沿历轮 cleaner 判例）；APS 域 .tools（bb/APS 仓/mutator patch）未重建，mutation/验收实跑轮开工时按 coder 基线轮 handoff 记录重建。
- Inversion 受限退化沿先例：操作者授权「自行决策」即阶段 1 答案（本轮无规格歧义，未触发阶段 2）。

### 待办与待批（未决项）
- **无 blocked、无待批、无待办**——度量残余（CRAP 169 条、CPD 592 对、变异点 >100 文件）均为登记判例/可选深化面，非义务项。
- 环境沿袭登记（非义务）：crates 源现为 rsproxy sparse（~/.cargo/config.toml）；stable 1.100.1 + nightly 1.103.0 已在 ~/.rustup；度量三件在 ~/.cargo/bin 与 .tools/pmd。

### 移交建议
- 规格三层与实现对齐、三账全绿、lint 零警告、度量收敛并登记（cleaner Done）。
- 可选下一步（均为独立轮次，操作者显式启动）：
  1. `six-pack/architect`：cleaner 交接的自然下游（SKILL 移交建议）——对本轮登记的分发核心族/引擎 run 闭包做架构面裁决，并对 CRAP 残余 54 条 comp≤6 异步臂与 115 条 comp≥7 族的拆分边界做裁定；
  2. `six-pack/hardender`：`.tools` 未含 mutator patch 需先按 coder 基线轮记录重建 bb/APS（本轮未重建）；存量变异消费面（5949 点）与 CRAP 残余的加固深化；
  3. `six-pack/QA`：按 qa/09 v1.68 口径实跑 runner（前置 pyte/wcwidth/libtorrent/bencodepy aliyun pip）。
- 产品侧后续如需新 feature 迭代：specifier 新需求轮（经操作者显式启动）。

By cleaner.
