# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/architect（20261224 架构评审与改进轮）**
> 路径：specifier（20261221）✓ → coder（20261222 系列四轮）✓ → specifier（20261222-4）✓ → coder（20261223 门控）✓ → coder（20261223-2 精简）✓ → coder（20261223-3 BT 三项修复）✓ → coder（20261223-4 经验库精简）✓ → cleaner（20261223 清理轮）✓ → coder（20261224 bug 修复轮）✓ → specifier（20261224 锁值与遗留收口轮）✓ → specifier（20261224-2 裁决落实）✓ → coder（20261224-2 规格面顺手项消化轮）✓ → cleaner（20261224 清理轮）✓ → **architect（本轮 20261224）**
> 会话：six-pack-architect-20261224（上游交接 = cleaner 20261224 轮 handoff + 操作者 chat 指令「执行 six-pack/architect，遇到问题在合理和正确的前提下自行决策，解决遗留问题，参考 libtorrent2.1.x 源码」）
> 环境：新沙箱由操作者从 GitHub `evanzp0/swarm-ezr2` `git clone --depth 1` 原样重建（/home/z/my-project/swarm-ezr2）；rustup 1.29.4 官方源装入 + stable 1.100.1，钉版 nightly-2026-12-20（rustfmt/clippy/llvm-tools-preview）前台装入；rsproxy sparse cargo 配置 + rust-lld 桥接符号链接（~/.local/bin/ld.lld）按 notes/environment.md 重建；度量工具本轮新装：cargo-mutants 27.1.0、cargo-llvm-cov 0.9.4（crates.io 编译装；0.9.4 旗标语义漂移见受限项）、PMD 7.30.0（GitHub release 直连下载落 .tools/，java 21 直跑）；顺序执行不并发、全程前台

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 MDM 移植 + BT 引擎 + TUI + libtorrent crate 协议核心）。需求权威 = `mission.md`（v1.87）+ `mission/phase-01.md`（v1.62）+ `phase-02.md`（v1.31）+ `phase-03.md`（v1.10）+ `phase-04.md`（v1.2）+ `phase-05.md`（v1.7）；ezr 不做旧版本兼容。
- ezr-demo：仓内 TUI 界面演示原型（镜像参照物，永久豁免六包各角色，历轮零触碰沿袭）。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| 历轮至 cleaner（20261224 清理轮） | 规格三层 + 产品全量实现 + libtorrent crate + 修复族（D151–D183）+ 测试 + 源文件叙事注记全量清理（130 处/33 文件） | 已交付（归档沿袭） | 上轮口径：fmt 0 + clippy 0 + 全量 3137P/0F/4I + 覆盖 96.7%（全量口径）+ CPD 107 组 + mutants 5980 点/18 文件 |
| **architect（本轮 20261224）** | ①四阶段架构评审（UI/核心分离、依赖规则、信息隐藏、局部代码质量；结论+违规清单+改进动作）；②架构改进：tracker 池调用表结构体化（`TrackerPoolParams<'a>` 参数包 + start_tracker_pool/make_announce_ctx 签名收窄，engine/mod.rs 三处 13 参调用表收为参数包单点，行为不变）；③arch_check 规则 26（tracker 池构建单点护栏）+ 阳性对照；④属性测试 libtorrent 侧 +5（17 个，3 连绿）；⑤遗留项处置：15 参调用表销案、18 文件变异点登记裁决、CRAP REG 38 定性、supervisor CPD 划界澄清 | 已交付（本轮归档） | fmt 0 + clippy 0 + 全量 3142P/0F/4I（+5 属性自洽）+ mutants 5980 点/18 文件恒等 + CPD 107 组恒等 + CRAP REG 锚 38 恒等 + arch_check 26 条全过 |

### 遗留受限项（当前有效）
- **已定案验收边界（非待办）**：①QA-PL-02-LOCALNET 本地网段臂 S；②QA-MG-07 demo 演示臂 S（demo 永久豁免）；③demo PTY verify 家族不修；④QA-AB-07 D53 退役留空位；⑤QA-AL-07 TEST-NET 沙箱无可达对端 S；⑥QA-HT-10 稀疏判据 S 兜底；⑦QA-DH-06 采样臂与 DH-03 重宣告二轮臂 S（EZR_TIME_SCALE 注入通道在位）。
- **受限口径登记（当前有效）**：①choker 侧入站待决请求 reject 未实现（spawn-and-forget 结构缺席，登记未来可选面）；②per-request 超时 reaper 未建；③tracker announce 静态候选零拨号观察；④BEP-42 派生侧偏差登记既定接受面。
- **沿袭登记（当前有效，本轮复核数字）**：①18 个文件变异点 >100（本轮复核 5980 点、>100 文件恰 18 个与登记一致；模块边界裁决见本轮「改进动作」——不拆，逐文件计数与条款依据登记移交 hardender）；②CRAP 残余 REG(cov=1) 38 函数（本轮 CRAP 锚恒等复核，定性登记见下；ACTIONABLE 面口径差异见对账）；③tracker-pool 多参调用表重复——**本轮已结构体化销案**；④做种恢复与 recheck_all 路径 announce 串行沿袭；⑤runner 臂覆盖缺口专项（qa/14/15/16/18 立项注）归操作者届时显式启动的 QA/coder 专项轮。
- **沿袭登记（归 specifier 同步轮）——产品模板键集漂移**：config.rs `AUTHORIZED_TEMPLATE` 新增 `leech_ban_minutes`（46 键 + [bt.seed_exit_rule] 注释块三键、取值范围注释 49 处），规格侧三锚未随：`features/01-config-template.feature` 注释块仍 v1.69（227 行/45 键/48 注释）、`qa/01-config-template-qa.md` 现行注止于收口三轮同步、runner `suite_config_template.py` 断言仍 227/48/45——QA-CT-01 cmp 臂同步前预期红。产品 + notes/architecture.md 为多数一致侧（键集/默认值/引擎消费/变异单测全链在位），归 specifier 轮（testing.md「钦定模板文本改版三处同步」条款）。
- **本轮受限口径（环境）**：cargo-llvm-cov 0.9.4 旗标语义漂移——`--no-run` 已变报告模式（与 `--no-report` 互斥报错），cleaner 轮「--no-report + 双 --no-run --lcov」分段配方在该版失效；本轮改走手工直采管线（RUSTFLAGS instrument-coverage + 直跑二进制 + llvm-profdata/llvm-cov export，notes/testing.md 已沉淀），度量结论不受影响。

### 实现定义值登记
- D151–D183 登记沿袭生效；D181–D183 定案生效（否决窗口关闭，不可回退），全量登记以 phase-02/03/04/05 各 §3/注记为准。

## 二、当前产出情况

### 本会话产物清单
1. **四阶段架构评审**（结论 + 违规清单 + 改进动作，全程以 25 条 arch_check 规则与 RAG 检索为证据）：
   - **UI/核心分离**：现行 25 条规则（model 最内层、engine 禁 app/ui、ui 零 engine/libtorrent 直引、app 零 ui 依赖、BtEvt 映射单源）全绿；核心行为（engine/planner/config/checksum）可脱离 UI/IO 测试（TestBackend + 单测内嵌产品树基建在位）。无新增违规。
   - **依赖规则**：model→∅、engine→model/bt、ui→app/model、app→engine 单向全绿；libtorrent 内部 engine 编排层禁回流 ezr（规则 22）全绿。无新增违规。
   - **信息隐藏**：违规一处——tracker 池构建入口 13 参 ×3 处调用（engine/mod.rs 初建/UpdateTrackers/Reconfigure proxy_changed 臂）+ make_announce_ctx 11 参 ×2 处，跨调用实参表完全重复 = 信息未封装（文件:行号：libtorrent/src/engine/mod.rs:493/612/821 原行号，libtorrent/src/engine/trackpool.rs:198/252 原行号）；修复 = 改进动作②。CPD supervisor/mod.rs 20 组克隆经 `#[cfg(test)]` 起始行划界核实全部位于测试区（L179 起），产品区克隆 0 组——cleaner 轮「supervisor/mod.rs 内部 18 组」登记口径由全量含测试区澄清为产品区 0，非缺陷。
   - **局部代码质量**：CRAP REG(cov=1) 38 函数逐类定性 = 本质路由复杂度（事件臂守卫链/分发核心/对话框路由/表驱动互斥映射——改成 match 后臂数不变，按 notes/testing.md「拆不动的登记而非硬凑」条款登记，不硬凑）；18 文件 >100 变异点按「密度 0.06–0.30 点/行属交互/引擎层常态、无接口收窄收益、触及全模块签名与 pub(super) 链 = 不安全类不拆」条款全部裁决不拆（逐文件计数：mouse.rs 241、textfield.rs 226、scrollbar.rs 223、multiline.rs 215、app/bt_dialog.rs 203、ui/bt_dialog.rs 182、model/config.rs 174、supervisor/download.rs 152、planner/mod.rs 138、routing.rs 136、popups.rs 127、dialogs.rs 127、tick.rs 124、ui/text.rs 122、bt_tree.rs 116、worker.rs 113、ezr-proxy.rs 104、dialog_keys/mod.rs 104；拆分收益由 hardender 变异测试兑现，`--file` 可分块）。
2. **架构改进（保持行为不变）**：`libtorrent/src/engine/trackpool.rs` 新增 `TrackerPoolParams<'a>` 生命周期参数包（infohash/alt_infohash/peer_id/port/client/udp_socks5 值字段 + tun/live/tr_tx/signals/rtc_tx/reannounce_notify 引用字段）；`start_tracker_pool(trackers, &pool)` 与 `make_announce_ctx(&p, notify, infohash)` 签名收窄；engine/mod.rs 三处调用点收为参数包单点（初建构造一次，两重建臂仅刷新 client/udp_socks5 值字段——client/socks5 每池派生一次的时序与原实现逐点对齐，行为不变）；crate 全量 597P/4I 复测绿后属性增量 602P。
3. **arch_check 规则 26**：tracker 池构建单点（libtorrent/src 全域扫描，start_tracker_pool 只允许 trackpool.rs 定义 + engine/mod.rs 调用；新调用点复制调用表即红）；阳性对照实测（注入引用命中非零退出 / 移除复绿 26 条 OK；探针注入曾误创建不存在文件——`>>` 对不存在路径静默创建，处置与纪律已沉淀 notes/environment.md，误建文件已删除，git 状态核实干净）。
4. **属性测试 libtorrent 侧 +5**（独立模块 src/property_tests.rs，独立命令 `cargo test -p libtorrent --lib property_tests`，不与基线单测对账）：compact peers v4/v6 帧解析逐位对应 + 余字节丢弃语义（2 条）、bencode 解码宽容接收（乱序键合法 + 同键后者覆盖）、uTP seq_lt wrap 距离语义（前方 1..=0x7FFF 判真/0x8000 歧义界按实现口径判真/后方带判假/链式步进）、TrackerUrl::parse 五 scheme 分类 + 原文透传 + udp 端口/白名单/空 authority 拒绝。256 cases × 3 连绿。
5. `project/handoff.md`：本文件。

### 验证证据
| 验证项 | 结果 | 命令（可复现） |
|---|---|---|
| fmt | 0 差异 | `cargo fmt --all -- --check` |
| clippy | 0 警告 | `cargo clippy --all-targets` |
| 全量测试 | 3142P/0F/4I（crate 602P/4I + protocol 18P + bins 1442P/46P/6P/24P + g_live 1001P + g_main 2P + g_proxy 1P） | `cargo test --workspace` |
| 属性测试（独立命令） | 17P/0F × 3 连绿 | `cargo test -p libtorrent --lib property_tests` |
| 架构检查 | 26 条全过（+规则 26 及阳性对照） | `bash scripts/arch_check.sh` |
| 变异点扫描 | 5980 点；>100 文件恰 18 个（与登记恒等，参数化零增减） | `cargo mutants --list` |
| DRY | CPD 107 组（--minimum-tokens 70，-l rust，改动前后恒等） | `.tools/pmd-bin-7.30.0/bin/pmd cpd` |
| CRAP（受限近似） | REG(cov=1) 38 恒等（锚复现）；CRAP>6 共 164 / ACTIONABLE 164（口径差异见对账） | `crap_calc.py <ezr.lcov> <lt.lcov>`（段级过滤后） |

### 对账口径
- 全量测试 +5P = 本轮 libtorrent 属性测试新增（597→602，账目自洽）；其余逐目标与上游基线恒等（1442/1001/46/6/24/2/1/18P）。
- CRAP 与行覆盖为**双目标插桩口径**（bin 单测 + libtorrent crate 单测；g_live 等六目标覆盖未插桩采集——cargo-llvm-cov 0.9.4 旗标漂移后手工直采管线的分块成本取舍）：行覆盖 81.1%（43491/53639）为本轮口径数字，**不可与上游 96.7%（全量口径）直接对比**；REG(cov=1) 38 与上游恒等（CRAP 回归判定锚 = notes/testing.md「REG 锚 + 具体函数 CRAP 锚恒等」），ACTIONABLE 164 vs 上游 63 的虚增归因 = 双目标口径下 g_live 等目标覆盖的 e2e 臂显 cov=0，非回归（REG 锚恒等 + 全量测试全绿佐证）。下游做 CRAP 对账时按全量插桩口径重采或沿用 REG 锚法。
- lcov 段级过滤为本轮新增脚本 `project/ezr/scripts/filter_lcov.py`（保留项目 src 域 + 排除 tests/与 property_tests；crap_calc.py 自身零路径过滤，不过滤则 registry 依赖虚高——notes/testing.md 已沉淀）。
- mutants --list 与 CPD 改动前后恒等（5980 点/18 文件、107 组）——参数包结构体化属签名收窄，未增减变异点、未新增/消除 CPD 组（原重复调用表不在 70-token 阈值域内，其消除收益在可读性与单点护栏）。
- ezr-fixture `stall_ms_delays_body_after_headers` 负载敏感家族既判形态沿袭（本轮未复现假红）；QA python 套件未实跑（architect 不运行 QA 套件，SKILL 职责边界）。

### 待办与待批（未决项）
- **本轮销案**：cleaner 轮移交建议中的「tracker-pool 15 参调用表结构体化归 architect」——已落地销案（产物②+规则 26）。
- **沿袭待办（均非本轮范围）**：①模板键集漂移同步（归 specifier 轮，QA-CT-01 cmp 臂同步前预期红）；②QA-BE 家族「做种中补选共享片文件」判据核对 + QA-MB-10 runner 断言同步（QA 轮）；③runner 臂覆盖缺口专项（qa/14/15/18 立项注）归操作者显式启动的专项轮；④XH 观测载体待决（qa/15 QA-PL-02 arm-8 / qa/18 DW-03，归 specifier）；⑤add_task/throttle 规程行 06 措辞随现行斜坡语义同步（归 specifier/QA 轮）；⑥magnet meta.rs 会话判重规格可达性分歧待决（归 specifier）。
- 无 blocked、无待批。

### 移交建议
- 按 SKILL 移交建议：下一步运行 `six-pack/hardender`（18 文件 >100 变异点逐文件计数与「不拆/由 hardender 兑现拆分收益」裁决已登记；REG 38 函数清单经 crap_calc 输出可复现；`cargo mutants --file` 可按文件分块跑变异）。
- 模板键集漂移同步为 specifier 面修订（QA-CT-01 cmp 臂同步前预期红），建议操作者优先显式启动 `six-pack/specifier`，或并入下一 specifier 会话顺手项。

By architect.
