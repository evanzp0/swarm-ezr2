# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/architect（20261220 引擎下沉轮：销「引擎编排层下沉 libtorrent」大重构遗留——前置解耦四轴 + bt/engine 五文件整体下沉 + BtEvt 事件桥；mission v1.81 只读）**
> 路径：specifier（20261217 锁值同步）✓ → coder（20261218 crate 化轮）✓ → coder（20261218 余量移植轮）✓ → coder（20261219 轮二～轮十一）✓ → specifier（20261219/20 收口一轮）✓ → specifier（20261220 收口二轮）✓ → specifier（20261220 收口三轮）✓ → coder（20261220 遗留销项轮）✓ → **architect（本轮，20261220 引擎下沉轮）**
> 会话：six-pack-architect-20261220-engine-sink（上游交接 = project/handoff.md 遗留销项轮产物 + 操作者 chat 指令「执行 six-pack/architect，自行决策解决遗留问题——解决 引擎编排层下沉 libtorrent，前置解耦 EngineShared/sidecar/testenv」；遗留销案清单中的「引擎编排层下沉（大重构，需操作者另开需求轮）」由本轮操作者指令显式立项授权）
> 环境：fresh git clone（gh-proxy 前缀）起点——stable 1.100.1 + nightly **1.103.0-nightly (1e69bab43 2026-12-19)** 经 rustup 前台就位（与收口三轮基线同 commit）；~/.cargo/config.toml rsproxy sparse 预置零失败；cargo 须 PATH 注入；RAG 索引 260 文件/2890 分块（产出后增量刷新）；bb/APS 未装（受限项见下）。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 MDM 移植 + BT 引擎 + TUI）。需求权威 = `mission.md`（**v1.81**）+ `mission/phase-01.md`（v1.61）+ `phase-02.md`（v1.30）+ `phase-03.md`（v1.6）+ `phase-04.md`（v1.0 定稿 + 定案注记 + 定案补记）+ `phase-05.md`（v1.7）；ezr 不做旧版本兼容（操作者钦定沿袭）。
- ezr-demo：仓内 TUI 界面演示原型（镜像参照物，本轮零触碰）。
- 前轮链条：specifier（20261217 锁值同步）✓ → coder（20261218 crate 化轮）✓ → coder（20261218 余量移植轮）✓ → coder（轮二～轮十一）✓ → specifier（收口一轮～三轮）✓ → coder（20261220 遗留销项轮）✓ → **architect（本轮：引擎下沉轮）**。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| 历轮至 20261220 遗留销项轮 | phase-01/02/03/05 规格三层 + 产品端全量实现 + MDM 引擎 + 加固测试族 + libtorrent crate 协议核心 + BEP-52 全链 + v2-only 磁力 + mktorrent + hybrid + rendezvous + uTP 全链 + PEX 对齐 + socks5 UDP/hub 透传 + v6 双栈 + BEP-47 + lint 漂移双销 + demo 镜像销案 | 已交付（历轮 handoff 归档） | 销项轮基线：bin 1620P + crate 342P + 集成 2876P |
| **architect（本轮，20261220 引擎下沉轮）** | ①**前置解耦四轴**：throttle → `libtorrent::throttle`（HTTP/BT 共享同一 Arc<Throttle>，热调经 `shared.bt.dl_throttle().set_rate` 直达同桶）；BtSidecar/BtPartialPiece/BtPartialBlock + save_json_atomic/remove_missing_ok + sidecar_path_of/SIDECAR_EXT → `libtorrent::model`（crate::model:: 路径经 bt.rs/namegen.rs 再导出保持）；ProxyEndpoint/ProxyKind/ClientPool（工厂注入 builder）→ `libtorrent::proxy`；FailKind → `libtorrent::error`；②**引擎整体下沉**：bt/engine/{mod,conn,peerwire,pieceio,trackpool} 五文件 16.7k 行（含全部测试）移入 `libtorrent::engine`，新增 shared.rs（BtShared/BtEvt/BtSpec/BtTaskCmd/BtConnView/BanSink 单源定义）；③**BtEvt 事件桥**：引擎不再感知应用 Evt——9 个 BT 事件变体定义于 libtorrent::engine::BtEvt，ezr engine/mod.rs `bt_evt_relay` + `map_bt_evt` 单点映射回 Evt（保序）；④EngineShared 瘦身为纯 HTTP 面（pool/http_dl/host_limits/client_for）+ `bt: Arc<BtShared>` + dht/lsd 访问器；start() 同点构造 BtShared（黑名单 seed + ban_sink 闭包注入 blacklist.yaml 落盘，行为不变）；⑤**门面再导出保路径**：crate::bt::engine::{run,make_meta,flags_case,BtConnView}、crate::bt::BtTaskCmd、crate::engine::{BtConnView,BtSpec,FailKind,ProxyEndpoint} 全部原路径可用；⑥**arch_check.sh 规则 20–23**（bt 门面纯再导出/BT 契约类型 libtorrent 单源/libtorrent 零 ezr 专属路径/BtEvt 映射单源）+ 预存 EVR_QAPROBE env 直读违规按规则 8 收口 `model::config::qa_probe_path()`（行为等价）；⑦**属性测试 +5**（libtorrent property_tests：BtSidecar 归一守恒/piece_layers 往返/socks5 准入策略/指纹⟺四元组全等/delete_deselected 只删取消选中） | 已交付 | 见下验证证据 |

### 遗留受限项（当前有效）
- **交接遗留清单余量（均沿袭未动）**：QA fixture 可执行化（qa/17 runner 套件新建 + 「先试 uTP 回退 TCP」「PEX 旗标新语义」「协议列 uTP」「QA-MG-08 v2 磁力链路」等新判据接线 + qa/01-persistence runner `_case_13` 键集补齐（+8 键）——全部归 QA 轮）；demo PTY verify 家族沿袭失败（20261110 裁决不修）；LSD 多播端到端沙箱受限。「引擎编排层下沉」遗留本轮销案。
- 工具链：cargo 须 PATH 注入（`export PATH=$HOME/.cargo/bin:$PATH`）；**bb/APS 未装**（本轮 architect 验证面 = cargo test/clippy/fmt + proptest，不含 APS 验收——下游 specifier/QA 轮按 notes/environment.md 配方补装 bb + APS clone）；runner 前置 pyte/wcwidth 本沙箱未装（QA 轮开工 aliyun pip 补装）。
- 环境纪律沿袭（详见 notes/environment.md）：被杀任务段产物视为零、前台 ≤595s 分块；执行器重启孤儿化进程后先 pgrep 探活、进程存活则轮询读日志（本轮 bin 全量经此协议无损回收）；bash 回显吞 `[m`/`[h` 序列；rm -rf 纪律。
- 本轮无 blocked 事项。

### 实现定义值登记
- **D151–D162 实现定义值与 D163–D166 常量登记定案沿袭生效**（phase-04 §3）；features/01-config-template v1.69 钦定文本（227 行/45 键/48 取值范围注释）为产品端实况——本轮全量测试零行为面改动背书。
- phase-02 D44–D109、phase-03 D120–D150、phase-05 D91–D100 不变；**本轮零新增产品契约值**（全部改动为行为不变的架构内部机制——BtEvt relay 缓冲 64、BanSink 注入形态、ClientPool 工厂注入、BtShared::new 全参构造、testutil 副本等登记于 notes/architecture.md，非用户可观察契约）。

## 二、当前产出情况

### 本会话产物清单
1. `libtorrent/src/engine/{mod,conn,peerwire,pieceio,trackpool}.rs`：自 ezr bt/engine 整体迁入（内部路径改写 crate:: 化；run/make_meta/flags_case 升 pub；测试随迁）。
2. `libtorrent/src/engine/shared.rs`：BtShared（BT 资源面单源 + BanSink 注入 + pub::new 全参构造）/BtEvt/BtSpec/BtTaskCmd/BtConnView 单源定义 + cfg(test) shared_for_tests。
3. `libtorrent/src/throttle.rs`：自 ezr src/engine/throttle.rs 迁入（含 8 测试）。
4. `libtorrent/src/proxy.rs`：+ProxyKind/ProxyEndpoint/ClientPool/proxy_fingerprint/socks5_auth_url/bt_socks5_endpoint（builder 工厂注入）+ 12 测试。
5. `libtorrent/src/error.rs`：+FailKind（ezr model 再导出保路径）。
6. `libtorrent/src/model.rs`：+BtSidecar/BtPartialPiece/BtPartialBlock/BT_SIDECAR_VERSION/persist 两助手/sidecar_path_of/SIDECAR_EXT/delete_deselected_files(+push_ancestor_dirs) + 6 侧车测试 + 2 删除测试。
7. `libtorrent/src/testutil.rs`：cfg(test) uniq_tmp_dir（引擎/模型测试共用）。
8. `libtorrent/src/property_tests.rs`：新增 5 属性（proptest dev-dep 进 Cargo.toml，独立口径 `cargo test -p libtorrent property_tests`）。
9. `ezr/src/bt/mod.rs`：门面纯再导出（engine + BtTaskCmd + 协议模块；BtTaskCmd 本体删除）。
10. `ezr/src/engine/mod.rs`：EngineShared 瘦身（BT 字段/方法退役）+ start() BtShared 构造 + bt_evt_relay/map_bt_evt 事件桥 + BtConnView 再导出 + bt_shared_for_tests/engine_bt_shared_with_dl_rate 测试构造。
11. `ezr/src/engine/supervisor/mod.rs`：BtSpec 再导出（本体移 libtorrent）+ tunables 默认对齐测试收编。
12. `ezr/src/model/{bt.rs,mod.rs,config.rs,namegen.rs}`：BtSidecar 族/ProxyEndpoint/FailKind/sidecar_path_of 改再导出保路径；config.rs +qa_probe_path() 收口。
13. `ezr/src/app/engine/evt.rs`：EZR_QAPROBE env 直读改经 qa_probe_path()（行为等价）。
14. `tests/hardening/engine_rate_hard.rs`：throttle #[path] 指向 libtorrent 新址。
15. `scripts/arch_check.sh`：+规则 20–23（四则阳性对照实测）；规则 21 pattern 覆盖 unit-struct 形态。
16. `project/notes/{architecture,environment,testing,INDEX}.md`：本轮经验沉淀（边界决策/环境事实/测试口径）。
17. `project/handoff.md`：本文件。
18. 既有产品行为零改动（全量测试零失败 + 集成套件逐位守恒）；既有测试零删除（随迁移重排）。

### 验证证据
| 验证项 | 结果 | 命令/方法（cwd = project/ezr，可复现） |
|---|---|---|
| libtorrent crate 全量 | **PASS 537P/0F/4ig**（342 基线 + 引擎族随迁 190 + 新属性 5，分项可复算） | `cargo test -p libtorrent`（nightly 1.103.0-nightly 1e69bab43） |
| 属性测试独立口径 | **PASS 5P/0F**（256/64 cases，独立模块独立命令，不对账单测基线） | `cargo test -p libtorrent property_tests` |
| ezr bin 全量 | **PASS 1430P/0F/0ig**（186s） | `CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0 cargo test --bin ezr` |
| 产品集成套件 | **PASS 2496P/0F/0ig**（7 目标；hardening_g_live 992P 见对账口径） | `cargo test --tests`（同 env） |
| clippy 双 crate | **PASS 0 警告** | `cargo clippy --all-targets` |
| fmt | **PASS**（exit 0） | `cargo fmt --check`（rust-toolchain.toml nightly 全局） |
| build 零警告 | **PASS** | `cargo check -p ezr -p libtorrent --all-targets` 0 error/0 warning |
| 自动化架构检查 | **PASS 23 规则全过**（新增 20–23 阳性对照四则实测：违规注入→红→还原） | `bash scripts/arch_check.sh` |
| RAG 索引 | 健康（260 文件/2890 分块，产出后增量刷新） | `bin/rag/rag status` |

### 对账口径
- **行为面守恒**：全量测试零失败、零删除；集成 hardening_g_proxy/g_main/fixture/mktorrent 逐位守恒（46/1/24/1/2P 不变）。
- **测试计数迁移对账（按测试归属复算）**：引擎族 190 测试（bt/engine 测试 164 + throttle 8 + 代理 13 + 侧车/删除 6 − 交叉归并）此前在 bin 基线（1620 内）与 hardening_g_live（#[path] 含 src/bt/mod.rs 编译进其树，1182 内）**双份重复运行**；下沉后归位 crate 单份（342→536）。总账：旧 bin 1620+crate 342+集成 2876 = 4838（含 190×2 双计）→ 新 bin 1430+crate 537+集成 2496 = 4463；差 375 = 双计消除 380 − 新增属性 5，**分项可复算自洽（crate +195 = 随迁 190 + 新属性 5；bin −190；g_live −190）**。
- **规格三层账目**：mission v1.81 / phase-04 定案 / qa/ 全域零改动（architect 只读纪律）；demo 零触碰。
- **版本链**：libtorrent v0.1.0 / ezr v0.1.0 不变；nightly 工具链当期 = 1.103.0-nightly（1e69bab43 2026-12-19）。
- **收口机制沿袭**：交接遗留销案清单中「引擎编排层下沉（需操作者另开需求轮）」由操作者本轮 chat 指令显式立项授权销案，其余遗留沿袭未动。

### 待办与待批（未决项）
- 无 blocked、无新增待批。**待办（归下一 QA 轮，沿袭）**：qa/01-persistence runner `_case_13` 键集补齐（+8 键）+ qa/17 runner 套件新建 + 新判据接线（「先试 uTP 回退 TCP」「PEX 旗标新语义」「协议列 uTP」「QA-MG-08 v2 磁力链路」）；runner 前置 pyte/wcwidth QA 轮开工 aliyun pip 补装。
- **沿袭不修**：demo PTY verify 家族（20261110 裁决）；LSD 多播端到端沙箱受限。
- **工具受限（如实登记）**：bb/APS 本轮未装（architect 验证面不含 APS；下游按 notes/environment.md 配方补装即可，非阻塞）。

### 移交建议
- **six-pack/QA（优先建议）**：销 QA 轮待办（runner 键集补齐 + qa/17 套件新建 + 新判据接线）；顺带核对本轮下沉后 e2e 面（引擎事件经 BtEvt 桥后 QA 探针 EZR_QAPROBE 行为等价——qa/runners 相关 suite 实跑一轮为证）。
- 其后 hardender（变异加固常规链，重点可扫 libtorrent::engine 新增 shared.rs/事件桥）；arch_check.sh 规则 20–23 已把新边界护栏化，下游重构轮可直接复用。

By architect.
