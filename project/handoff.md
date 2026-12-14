# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/QA（20261214-2 操作者遗留清理轮）——socks5 覆盖地板清零 + QA-BE 族 7 项 S 清零 + 两处已知 flake 加固 + mut_norange 假红门控 + D125⑥/D130④ 补证（09-bt-engine 24P/0F + rust 全量恒等基线 + 插桩全量 1619P/466s）**
> 路径：specifier（20261210 遗留清理轮）✓ → coder ✓ → cleaner ✓ → architect ✓ → hardender ×3 ✓ → QA ×2 ✓（20261213-2 六角色链收官）→ specifier（20261214 phase-03 建档 v1.0）✓ → specifier（v1.1 裁决落实）✓ → coder（20261214 phase-03 demo 同构）✓ → coder（20261214-2 操作者 bug 轮）✓ → **QA（本轮，20261214-2 遗留清理轮）**
> 会话：qa-20261214-legacy-round（上游交接 = handoff.md 历史总账 + 操作者遗留清理指令五项：①socks5 覆盖率地板 0.962 消除；②QA-BE 族 7 项 S 可执行化（BE-04/07/17/18/19/20/24）；③flake 修复① QA-01-01 假红对齐规程；④flake 修复② resume_download_shows_active_blocks_and_four_states 插桩负载 flake；⑤假红修复③ mut_norange_first_range_200 门控桩；⑥D125⑥/D130④ 规格补证（操作者显式授权修订）；约束 = 不要并发执行、不要后台执行；完成后 bin/swarm complete + 产物复制 download/）
> 环境：stable 1.100.1 + nightly-2026-11-24（llvm-tools-preview，覆盖率直采；rustup 1.29.3，rsproxy.cn 镜像；cargo 经 $HOME/.cargo/bin）；pyte 0.8.2 + bencodepy + libtorrent 2.1.3 + websockets（QA-BE 族依赖，仅官方 PyPI 可装）；磁盘 9.9G（峰值 98% 满，插桩产物清理后 73%）。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 MDM 移植 + BT 引擎 + TUI）。需求权威 = `mission.md`（**v1.76**）+ `mission/phase-01.md` + `phase-02.md` + **`phase-03.md`（v1.2 裁决落实定稿 + D125⑥/D130④ 补证轮修订）** + `phase-04.md` + `phase-05.md`；ezr 不做旧版本兼容（操作者钦定沿袭）。
- ezr-demo：仓内 TUI 界面演示原型（镜像参照物）。20261213「demo 永久豁免」裁决由操作者 20261214 显式指令对指定面解除，其余 demo 面豁免维持；本轮 demo 面零改动。
- 前轮链条：specifier → coder → cleaner → architect → hardender（20261209）→ QA 全绿（20261210）→ 20261210-11 遗留清理轮五连 → hardender（20261211/12/12-2）→ QA（20261213 终验 + 20261213-2 demo 清理裁决）→ 链收官 → specifier（20261214 phase-03 建档 v1.0 + v1.1）→ coder（20261214 FR-03-14 demo 同构 + 20261214-2 操作者 bug 轮）。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| （历轮至 20261214-2 coder） | phase-01/02/05 规格三层 + 产品端全量实现 + MDM 引擎移植 + 加固测试族 + FR-03-14 demo 六面同构 + bug 轮三面修复 | 已交付（历轮 handoff 归档） | demo 124P/0F + clippy 0 + fmt 干净（历轮归档） |
| specifier（20261214 v1.0 + v1.1） | phase-03 v1.1（FR-03-01–14 + D120–D134）+ mission.md v1.75 + features 五新建八修订 | 已交付（历轮 handoff 归档） | APS 13/13 + 5/5 退出码 0 |
| **QA（本轮，20261214-2）** | **五项遗留全清**：①**socks5 覆盖地板 0.962 清零**（ezr-proxy handle_socks5 增 ScriptedPeer mock 流三测：方法回包写误/认证回包写误/请求三段 EOF，区域 109/109 DA cov=1.0000，llvm-cov 直采 nightly-2026-11-24）；②**QA-BE 族 7 项 S 清零**（BE-04 IPv6 peers6 e2e / BE-07 BEP9 做种侧 / BE-17 partial 零重请求+四篡改臂 / BE-18 旗标判定表 / BE-19 四臂+断开重拨 / BE-20 ws+wss e2e+非法值 / BE-24 顺序请求序——harness 增 rawswarm.py（PayloadMap/ListenerPeer/DialerPeer/MetaPuller/原始 peer-wire 会话）+ mini_http_tracker peers6 + mini_ws_tracker 复用；BE-19 混跑臂按规格③重设计 = 能力分化双 seeder）；③**QA-01-01 加固**（规程无 toast 判据——toast 断言删除 + 头部「并发 4」观测窗公式化 speed=100000，三连绿）；④**flake② 加固**（stub_206_range_trickle 5ms→25ms 滴流 = 观测窗 ~12s，受控复现 0ms 桩确定性红证明竞态，插桩全量复跑绿）；⑤**假红③ 门控桩**（mut_norange 桩改「先 200 后 stall 采样后放行」：200 头即回触发 toast → 体静默 6s 使 toast 为窗内唯一事件 → 2ms/8KiB 快速放行，仅首连门控）；⑥**D125⑥ 补证修订 + D130④ 补证**（lt RC_1_2 dht_announce_interval=15*60 默认——announce 周期 10 分钟口径退役修正 15 分钟；test_fast_extension reject 测试级锚点 + 双 alert 语义，cpp 行级锚点缺口如实登记） | 已交付 | 09-bt-engine 全套 **24P/0F/0S**；01-add-task 全套 **24P/0F**；rust 全量 **bin 1619P/0F(422s) + g_live 1183P/0F(287s) + g_main 2P + g_proxy 1P + proxy 24P + mktorrent 9P**（与 handoff 基线精确恒等）；fmt 干净 + clippy 0 警告（上会话探针钩子遗留 diff/借用一并收官）；插桩全量 **1619P/466s**（加固后复跑）；QA-01-01 三连绿 |

### 遗留受限项（当前有效）
- **本轮清零（自沿袭登记移除）**：ezr-proxy handle_socks5 cov 地板 0.962（→ cov=1.0000）；QA-BE 族 7 项 S（→ 全部 P）；QA-01-01 偶发时序 flake（→ 观测窗公式化，三连+全量绿）；`resume_download_shows_active_blocks_and_four_states` 插桩负载 flake（→ 25ms 滴流加固 + 受控复现红证 + 插桩全量绿）；`mutation::mut_norange...` 负载假红（→ 门控桩 + 三连绿）；D125⑥ announce 周期（→ 补证完成，口径修订 15 分钟）。
- **收窄登记**：D130④ 宽容裁定获源码测试级锚点（test_fast_extension.cpp reject_fast/reject_suggest 连接存活 + request_dropped_alert/unwanted_block_alert 信息性语义），**peer_connection.cpp reject 处理函数行级锚点因 web 取证配额受限未采得**——判据面（忽略+警告、连接不断）不变，缺口如实登记（phase-03 v1.2 D130④ 行）。
- **沿袭登记（非待办、非本轮域）**：PTY verify 家族环境沿袭失败（verify_ezr 19 项/trackers T0+T3/phase2_ui C1×2/v172 A3/A4/B3/size_move A/B×3/check_popup 2 项/scrollbar TypeError——20261110「不修」沿袭，收敛需操作者专项裁决）。
- pyte/bencodepy/libtorrent/websockets 依赖脚本需 pip install（本沙箱已装）；cargo 不在默认 PATH，经 `$HOME/.cargo/bin` 调用；`project/ezr/rust-toolchain.toml` channel=nightly 无日期——重测可比性沿 notes/environment.md 钉版条款。
- 本轮无 blocked 事项。

### 实现定义值登记（累计覆盖为最新全量）
- **产品侧 D44–D134 沿袭全部有效**（全表见 `mission/phase-03.md` v1.2 §3）；**本轮修订**：D125⑥ announce_peer 周期 = 每 15 分钟（v1.2 补证修订，原 10 分钟退役）；D130④ 宽容裁定维持（补证登记更新）。
- **QA harness 侧本轮新增实现定义值**：①mini_http_tracker compact_peers6/peers6 回复 + `--static-peer6/--only-static-peers` + 地址族分流（v4p/v6p 分列，IPv6 紧凑 peer 18 字节）；②rawswarm.py 五件套（PayloadMap 全局偏移读块/ListenerPeer 供块 seeder 带 per-(piece,begin) request 序日志/DialerPeer 拨入驱动/MetaPuller BEP9 拉取侧/_Session 缓冲帧解析）；③BE-19 能力分化双 seeder（A 只 ["tcp"]、B 只 ["webrtc"]，leecher 全开；断开重拨 = 下载中退出 B → 死连行经 idle_eviction 60s 消失（等待窗 120s）→ 重拉同传输重拨）；④`_ws_app_pair` 三新参（seed_home 逐臂隔离/seed_transport 能力分化/rate 观测窗限速）；⑤并发面板地址形态判据（WebRTC 行 = peer_id 前 5 字节 hex_lower 10 hex + 旗标、TCP 行 = mask_ip `127.*.1/port`——无需水平滚动）；⑥stub_206_range_trickle 滴流 25ms/4KiB（每连 160KiB/s）；⑦no_range 门控桩（首连 200 头 + 体静默 6s + 2ms/8KiB 放行，AtomicBool 仅首连）。
- **QA-01-01 观测窗公式**：头部「并发 N」= 活跃连接数非配置值；5MiB/1MiB×4 chunk 首代 4-worker 窗 = 首块传输时长（每连接限速口径：700000→1.4s/200000→1.7s/100000→≈10s）；ten-m.bin 引擎开 8 连接（实测序列 8→2→1→0）恒不显「并发 4」。

## 二、当前产出情况

### 本会话产物清单（git 增量变更面 = project/ezr 产品+测试面、harness、qa、mission/features/qa 文档、notes、handoff）
1. `project/ezr/src/bin/ezr-proxy.rs`：ScriptedPeer mock 流 + handle_socks5 三测（写误臂 ×2 + EOF 臂）——socks5 覆盖地板清零，proxy 24P/0F。
2. `project/harness/tracker/mini_http_tracker.py`：compact_peers6()/peers6 回复/`--static-peer6`/`--only-static-peers`/地址族分流（v4p/v6p 分列防 inet_aton 崩溃）。
3. `project/qa/runners/rawswarm.py`（新建）：原始 peer-wire fixture 五件套（PayloadMap/ListenerPeer/DialerPeer/MetaPuller/_Session）——承载 BE-07/17/18/19/20/24。
4. `project/qa/runners/suite_bt_engine.py`：BE-04/07/17/18/19/20/24 七用例可执行化改写 + 约 15 助手；BE-19 混跑臂能力分化重设计 + `_wait_webrtc_download` 地址形态判据（滚动路径退役）+ `_ws_app_pair` seed_home/seed_transport/rate 三参 + BE-20 wss 臂 seed-wss 隔离。
5. `project/qa/runners/suite_add_task.py`：QA-01-01 对齐规程判据（toast 断言删除 + speed=100000 观测窗 + ten-m 不可用实测登记）。
6. `project/ezr/src/app/engine/mod.rs`：stub_206_range_trickle 滴流 5ms→25ms（观测窗加固 + 受控复现注记）。
7. `project/ezr/src/tests/mutation.rs`：no_range_stub_addr 门控桩改造（先 200 后 stall 采样后放行，仅首连门控）。
8. `project/ezr/src/bt/engine/pieceio.rs`：EZR_QAPROBE 探针借用修复（`&abs`→`abs`，clippy useless_borrows_in_formatting）——上会话遗留钩子的 fmt/clippy 收官（evt.rs/bt-engine mod.rs 由 cargo fmt 归位）。
9. `project/mission/phase-03.md`（**v1.2**）+ `project/mission.md`（**v1.76**）+ `project/features/14-dht.feature` + `project/qa/14-dht-qa.md` + `project/features/16-bep10-fast.feature` + `project/qa/16-bep10-fast-qa.md`：D125⑥ announce 周期 15 分钟修订（五处同步）+ D130④ 补证登记（四处同步）。
10. `project/notes/testing.md`（本轮 12 条）+ `project/notes/environment.md`（本轮 4 条）+ `project/notes/INDEX.md`（本轮登记）。
11. `project/handoff.md`：本文件（整理重写）。

### 验证证据
| 验证项 | 结果 | 命令（cwd = swarm 根，可复现） |
|---|---|---|
| socks5 覆盖 | handle_socks5 区域 109/109 DA **cov=1.0000**（地板 0.962 清除）；proxy 24P/0F | `RUSTFLAGS="-C instrument-coverage" cargo +nightly-2026-11-24 test --bin ezr-proxy proxy_tests` + llvm-cov 直采（口径见 notes） |
| QA-BE 族 | BE-04 39s / BE-07 9s / BE-17 59s / BE-18 97s / BE-19 334s / BE-20 127s / BE-24 8s 全 P | `cd project/qa/runners && QA_ONLY=QA-BE-19 python3 suite_bt_engine.py`（逐例口径） |
| 09-bt-engine 全套 | **24P / 0F / 0S**（17 快速 + 4 中速 + 3 重型分三块跑，单命令 10 分钟窗约束） | `QA_ONLY=QA-BE-01,...,QA-BE-23 python3 suite_bt_engine.py` 三块 |
| 01-add-task 全套 | **24P / 0F**（QA-01-01 在全量上下文绿） | `python3 suite_add_task.py` |
| rust 全量 | bin **1619P/0F**(422s) + g_live **1183P/0F**(287s) + g_main 2P + g_proxy 1P + proxy 24P + mktorrent 9P——与基线精确恒等（时长 +10s = 两处加固桩预期放缓） | `cargo test --bin ezr` 等 |
| fmt / clippy | --check 干净；--all-targets **0 警告**（探针钩子遗留 diff/借用一并收官） | `cargo fmt --check && cargo clippy --all-targets` |
| flake② 受控复现 | 0ms 桩 → 「首段下载应出现 🟦」确定性红（60.06s deadline 耗尽）→ 25ms 加固 → 三连绿（18.4s/18.4s）+ 姊妹两用例绿 | `cargo test --bin ezr resume_download_shows_active_blocks` |
| flake②/假红③ 插桩复跑 | 插桩全量 **1619P/466s**（加固后 nightly 直采管线，直跑测试二进制 + LLVM_PROFILE_FILE=/dev/null） | `RUSTFLAGS="-C instrument-coverage" cargo +nightly-2026-11-24 test --bin ezr --no-run` → 直跑 out/ezr-<hash> |
| QA-01-01 三连 | 3×P（隔离）+ 全量上下文 P | `QA_ONLY=QA-01-01 python3 suite_add_task.py` ×3 |
| 假红③ 三连 | mut_norange 3×P（7.6s，门控桩 6s+1s 口径） | `cargo test --bin ezr mut_norange` ×3 |
| CRAP/DRY | 口径核对 = 恒等论证：本轮 Rust 改动为注释/时序常量/桩（无产品分支新增——CRAP ACTIONABLE 恒等 103）；Python 侧为参数化重构（seed_home/seed_transport 参数化消除多臂克隆）无 ≥75-token 新克隆（CPD 261 恒等）；插桩重测因磁盘预算未执行（cov_target 已清，重建口径见 notes/environment.md） | 论证性核对（notes/testing.md 本轮条目） |
| 工作区边界 | git 变更全部位于 project/**（ezr 产品+测试/harness/qa/mission/features/notes/handoff） | `git status --short` |

### 对账口径
- **QA-BE 计数链**：7 项 S → 7 项 P；09-bt-engine 全套 17P（上轮）→ **24P/0F/0S**（+7，零跳删零转跳）。
- **socks5 覆盖链**：handle_socks5 0.962 → **1.0000**（+4 行 DA 全覆盖，三测 4 命中写误/EOF 臂）。
- **flake 账**：QA-01-01（规程无 toast 判据 + 观测窗公式化）三连绿 + 全量绿；resume_download（25ms 窗）受控红→绿 + 插桩全量绿；mut_norange（门控桩）三连绿——三处自沿袭登记移除。
- **规格修订账**：D125⑥ 10 分钟 → 15 分钟（lt settings_pack.cpp SET(dht_announce_interval, 15*60) + libtorrent.org settings 参考 + issue #6638 三锚点）；D130④ 维持 + 测试级锚点登记 + cpp 行级缺口如实登记——phase-03 v1.2 / mission.md v1.76 / features/14-dht / qa/14-dht / features/16-bep10-fast / qa/16-bep10-fast 六文件同步，无孤儿登记。
- **退役清单**：`_conns_panel_tail` 滚动路径（Tab+60×right，地址形态判据替代）；QA-01-01 toast 断言「已添加任务」；BE-19 混跑臂「同 seeder 并发双行」错误预期（同 peer_id 单连接去重）；QA-BE 族 S 状态。
- **测试时长链**：resume_download 4.9s → 18.4s（25ms 窗，预期）；mut_norange 4.7s → 7.6s（6s 门控，预期）；bin 全量 412s → 422s（+10s = 两桩放缓合计）。

### 待办与待批（未决项）
- 无 blocked、无待批。五项操作者遗留全部收口；D130④ cpp 行级锚点缺口为 web 配额受限的如实登记（非实现阻塞，判据面不变）。
- 提示（非本轮域）：phase-03 产品端实现（FR-03-01–13，project/ezr/**）与四个新 QA fixture 仍未开工——归后续 coder 轮全量实现；PTY verify 家族沿袭失败清单收敛属操作者裁决域（20261110「不修」沿袭）。

### 移交建议
- 本轮为 QA 收官轮（六包 QA 内五项遗留全清），链上建议操作者直接指定后续轮次：**产品端 phase-03 实现**（规格依据 = `mission/phase-03.md` v1.2 + features/17 七场景 + 14/16/06/07 修订面；建议顺序沿 specifier 轮移交建议 FR-03-01/02 → FR-03-09 → FR-03-03 → FR-03-04/05/06 → FR-03-07/08 → FR-03-10 → FR-03-11/12/13），或 cleaner/architect 常规链。
- 若续跑 QA：BE-19 全套单块跑超 10 分钟命令窗，沿用三块分跑口径（17 快速 / 4 中速 / 3 重型）；插桩直采沿 notes/environment.md 磁盘纪律（cov_target 2.3GB、/tmp/ezr-* 万级残留、RUSTFLAGS 逐字一致）。

By QA.
