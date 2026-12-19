# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/coder（20261219 轮十：BT TCP 监听 v6 双栈 + 入站 v6 peer 全链——crate 334P / mission v1.78 不变 / 规格三层不动（代码先行，spec 后补债沿袭登记））**
> 路径：specifier（20261217 锁值同步）✓ → coder（20261218 crate 化轮）✓ → coder（20261218 余量移植轮）✓ → coder（20261219 轮二）✓ → coder（20261219 轮三）✓ → coder（20261219 轮四）✓ → coder（20261219 轮五）✓ → coder（20261219 轮六）✓ → coder（20261219 轮七）✓ → coder（20261219 轮八）✓ → coder（20261219 轮九）✓ → **coder（本轮，20261219 余量移植轮十）**
> 会话：six-pack-coder-20261219-10（上游交接 = project/handoff.md 轮九产物 + 操作者 chat 指令「执行 six-pack/coder，授权直接移植 qBittorrent v5.3.1 和 libtorrent v2.1.x 代码，用 rust 编写；如果还没移植完，则继续移植，代码先行，spec 后补，并解决遗留问题」；ezr 不需要兼容旧版本沿袭）
> 环境：nightly 1.103.0（rust-toolchain.toml 钉 channel=nightly，开工复核 clippy 全目标分块 0 警告基线）；rustup 经 rsproxy 前台装齐（本轮 TUNA rustup-init 连续 404 后回退，rsproxy 直链 + 双变量一次装齐；CARGO_HOME/RUSTUP_HOME 默认 ~/.cargo、~/.rustup，PATH/镜像注入脚本 project/ezr/scripts/env.sh）；测试输出一律重定向日志后读取；pip libtorrent 2.1.3.0 经 aliyun 镜像重装于 /home/z/.venv（live 测试 PATH 前置 venv bin）；核心锚点已沉淀 notes。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 MDM 移植 + BT 引擎 + TUI）。需求权威 = `mission.md`（v1.78）+ `mission/phase-01.md` + `phase-02.md`（v1.28）+ `phase-03.md`（v1.4）+ `phase-04.md`（v0.1 计划登记稿——BEP-29/socks5 条款轮五至轮九落地、BEP-47 为下一个余量移植面）+ `phase-05.md`；ezr 不做旧版本兼容（操作者钦定沿袭）。
- ezr-demo：仓内 TUI 界面演示原型（镜像参照物）。本轮零改动。
- 前轮链条：specifier（20261217）✓ → coder（20261218 crate 化轮）✓ → coder（20261218 余量移植轮）✓ → coder（20261219 轮二：BEP-52 发起侧 + v2-only 磁力 + mktorrent）✓ → coder（20261219 轮三：hybrid 融合 + sidecar 落层 + rendezvous 发起侧）✓ → coder（20261219 轮四：rendezvous 引入者择优 + 中继三守卫）✓ → coder（20261219 轮五：uTP 全链 + PEX RC_2_1 对齐 + rasterbar 互操作销项）✓ → coder（20261219 轮六：uTP SACK/RTT-RTO/MTU 探测 + socks5 UDP 复用与域名代理）✓ → coder（20261219 轮七：uTP 双基线/Nagle + ASSOCIATE keepalive）✓ → coder（20261219 轮八：UDP hub socks5 透传）✓ → coder（20261219 轮九：uTP hub v6 双栈 + DHT 出站 v6 化 + 边界 piece 申领序）✓ → **coder（本轮：轮十）**。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| 历轮至 20261219 第九轮 | phase-01/02/05 规格三层 + 产品端全量实现 + MDM 引擎 + 加固测试族 + libtorrent crate（20+ 模块）+ BEP-52 全链 + v2-only 磁力 + mktorrent v2/hybrid + hybrid 双 swarm 融合 + sidecar 落层/恢复 + rendezvous 全链 + uTP（BEP-29）全链 + PEX 发送侧 RC_2_1 对齐 + uTP SACK/RTT-RTO/MTU 探测棘轮 + socks5 UDP ASSOCIATE 复用/域名代理/控制 keepalive + uTP 双基线（timestamp_history 20 桶/漂移补偿/3 样本环）+ Nagle 三锚点 + UDP hub socks5 透传 + 真实 rasterbar v2-only 互操作 e2e + UtpGate 双栈化（v4/v6 族路由/V6ONLY 共存）+ DHT 出站 v6 化 + 边界 piece 选中段优先申领 | 已交付（历轮 handoff 归档） | 331P（crate）+ 1609P（bin）+ 集成 2854P（轮九基线，含 bin） |
| **coder（本轮，20261219 轮十）** | **①BT TCP 监听 v6 双栈化（销轮九「BT TCP 监听 0.0.0.0-only」登记边界）**：bind_bt_listener 三元组化（v4 必选 + v6 Option + warnings）+ crate 新增 listen.rs `bind_tcp_v6_only`（socket2 IPV6+STREAM set_only_v6(true) 绑 [::]:同端口，与轮九 bind_udp_v6_only 同构；v6 失败静默 None 沿「IPv6 失败静默」口径，v4 回退随机端口后 v6 跟随实际端口）+ EngineShared bt_listener6_std/bt_listener6 双字段 + bt_listener6() 访问器（构造点 5 处同步：start/for_test/shared_for_tests/shared_free/supervisor test_shared）；**②accept_either 双臂受理**：run 循环 TCP 臂改 accept_either(&v4, v6.as_deref())（Some 时 tokio::select! 双 accept、None 直连 v4；TcpListener::accept 取消安全），入站 v6 peer 全链零改动受益（spawn_incoming_peer/同 IP 去重/黑名单/ConnStat 按 SocketAddr/IpAddr 天然族无关，v6 地址显示 [::1]:p 直达并发面板）；**③shared_for_tests 挂 v6 同端口监听**（v4 测试端口 → bind_tcp_v6_only 同端口，e2e 可拨 [::1]，旧测试零改动全绿）；**④测试 +6 唯一**（crate 331→334：bind_tcp_v6_only 同端口共存/V6ONLY 拒 v4 connect_timeout 确定性 RST/端口占用 None；bin 1609→1612：bind_bt_listener_dual_stack_same_port + accept_either_serves_v4_and_v6_same_port + engine_tcp_inbound_v6_handshake_e2e——g_live #[path] 双挂载再计 3），既有测试零删除 | 已交付 | 见下验证证据 |

### 遗留受限项（当前有效）
- **spec 后补债（沿袭，归 Specifier 轮收口）**：phase-04 详述条款未建档；features/qa 未同步 uTP 全链 + PEX 旗标新语义（0x10-outgoing 退役/0x04-utp/0x80 屏蔽——qa/15 现行断言已过时）+ hash 消息 48B u32（qa/16 相关断言已过时）+ 协议列 uTP + PeerTransports utp 键模板裁量 + SACK/RTT-RTO/MTU 探测行为面 + UDP tracker 域名代理语义 + Nagle 扣留时序 + 双基线/漂移补偿行为面 + hub socks5 透传行为面（隧道激活/黑洞/源过滤三态）+ 退避重连时序 + 首任务代理 first-wins 语义 + hub v6 双栈行为面（族路由/V6ONLY 共存/v4-only 降级丢弃）+ DHT out_v6 出站语义 + 边界 piece 申领序行为面 + **本轮新增面：BT TCP 监听双栈行为面（V6ONLY 同端口共存/双臂受理/入站 v6 全链/[::1] 地址显示）**——Specifier 轮统一收口。
- **BEP-47 未移植（phase-04 钦定计划在案，本轮核实为下一个余量移植面）**：padding files 与扩展文件属性完整面未落地——现状仅 `is_pad_path`（metainfo.rs:151）识别 `.pad/` 路径段用于 hybrid v1/v2 大小序列一致性与 mktorrent 测试；缺读侧（v1 files / v2 file tree 的 attr 'p'/'l'/'h'/'x'/'r' 解析、padding 区不落盘只以零参与 v1 校验、v2 padding 叶 pieces root 空语义、选择树排除 padding）与建种侧（mktorrent 对齐插入 .pad，qBt 5.3.1「优化对齐」默认语义锚）。
- **hub 隧道实现定义偏差（沿袭登记）**：隧道代理取首个 BT 任务的 socks5 代理（进程级单例 first-wins，后续不同代理共享首隧道）；proxy_peer_connections/proxy_tracker_connections 两旋钮未建模（取 libtorrent 默认同真口径）；send_local_ep 未建模（恒 0.0.0.0:0）；BND 0.0.0.0 解析为代理 IP（轮六口径，严格优于 RC_2_1 本尊）；BND v6 接受（RC_2_1 不支持的超集）。
- **uTP 简化登记（沿袭）**：DF 位未置（跨平台 dontfrag 不可移植——与 rasterbar TORRENT_HAS_DONT_FRAGMENT 未定义形态同构）；选择性 ack/timestamp 解码全支持；delay-base 校正进 RTO 按 RC_2_1 源码口径不建议（已按源码落地漂移补偿）；Nagle 无 set_nagle(false) 运行时开关（与 qBt/libtorrent 默认一致）。
- 沿袭未动：demo 镜像漂移两处（v1.77 登记）；QA fixture 可执行化（「先试 uTP 回退 TCP」「PEX 旗标新语义」「协议列 uTP」接线归 QA 轮）；LSD 多播端到端沙箱受限；PTY verify 家族沿袭失败（不修）；引擎编排层下沉 libtorrent（需先解耦 EngineShared/sidecar/testenv）；**4 config 键（bt.super_seeding/anonymous_mode/upnp/natpmp）产品端已全接线、缺口仅在授权模板文档侧——归 Specifier 轮**。
- 工具链：cargo 须 PATH 注入（project/ezr/scripts/env.sh：PATH + RUSTUP_DIST_SERVER/RUSTUP_UPDATE_ROOT=rsproxy）。
- **环境新纪律（本轮，详见 notes/environment.md 轮十）**：①被杀后台任务的文件写入不可信——长编译一律前台 ≤595s 分块逐目标跑，被杀段产物视为零、续跑前复核新鲜度；②nightly 1.103 target 新布局（无 deps/、无 .fingerprint，产物在 build/<hash>/out/）；③pip libtorrent 包未随 venv 存活需重装（aliyun 镜像，live 测试 PATH 前置 venv bin）；④磁盘峰值 92%（root fs 9.9G），控峰 = CARGO_PROFILE_TEST_DEBUG=0 + 逐目标跑完即删测试二进制。
- **工具显示伪影纪律（沿袭）**：bash 通道回显吞 `[m` 形态序列——文件内容核对必须 Read/python 布尔断言。
- **rm -rf 纪律（沿袭）**：rm -rf 自己 cwd 会杀死后续命令 spawn（testing.md 条目）。
- **测试输出纪律（沿袭）**：cargo test 编译贴 600s 工具窗——一律 `> log` 落盘 + 轮询 tail，禁管道下游消费器；长编译前台分块跑 cargo 按 target/ 续接（本轮细化：被杀段产物不可信）。
- 本轮无 blocked 事项。

### 实现定义值登记
- 本轮无新 D 值（规格三层未动——代码先行授权）；行为面以代码与测试为锚：
  - 双栈锚点：`libtorrent/src/listen.rs`（bind_tcp_v6_only：socket2 set_only_v6 + listen(128)）+ `src/engine/mod.rs`（bind_bt_listener 三元组/bt_listener6 访问器/EngineShared 双字段/构造点 5 处）+ `src/bt/engine/mod.rs`（accept_either 双臂受理/run TCP 臂）。
  - 测试锚点：crate +3（bind_tcp_v6_only_coexists_with_v4_same_port / bind_tcp_v6_only_rejects_v4_clients / bind_tcp_v6_only_returns_none_when_port_taken）+ bin +3（bind_bt_listener_dual_stack_same_port / accept_either_serves_v4_and_v6_same_port / engine_tcp_inbound_v6_handshake_e2e——g_live #[path] 双挂载再计 3）。

## 二、当前产出情况

### 本会话产物清单
1. `project/ezr/libtorrent/src/listen.rs`（新）：bind_tcp_v6_only + 测试 3 件。
2. `project/ezr/libtorrent/src/lib.rs`：pub mod listen 注册。
3. `project/ezr/src/engine/mod.rs`：EngineShared 双字段 + bt_listener6() 访问器 + start 接线 + bind_bt_listener 三元组化 + for_test/shared_for_tests（挂 v6）/shared_free 构造点 + listener_tests 新增 1 件、既有 3 件三元组适配。
4. `project/ezr/src/engine/supervisor/mod.rs`：test_shared_with_dl_rate 构造点同步。
5. `project/ezr/src/bt/engine/mod.rs`：accept_either 助手 + run 循环 TCP 臂改造 + 测试 2 件（双族受理单测 + TCP 入站 v6 e2e）。
6. `project/ezr/scripts/env.sh`（新）：PATH/镜像注入脚本（环境重建）。
7. `project/notes/architecture.md` +4 条、`testing.md` +3 条、`environment.md` +4 条、`INDEX.md` 轮十条目。
8. `project/handoff.md`：本文件。
9. 调试探针零残留；既有测试零删除。

### 验证证据
| 验证项 | 结果 | 命令/方法（cwd = swarm-ezr2/project/ezr，可复现） |
|---|---|---|
| cargo fmt | **PASS CLEAN** | `cargo fmt --all -- --check` |
| clippy 全目标 | **PASS 0 警告 0 错误**（分块口径逐目标：`-p libtorrent --all-targets` / `--bin ezr` / 小 bins ×3 / `--test hardening_g_main --test hardening_g_proxy` / `--test hardening_g_live`，各段 EXIT=0） | `CARGO_INCREMENTAL=0 cargo clippy <目标>` |
| libtorrent 全量测试 | **PASS 334P/0F/3I（6.27s；3I=live 网络三件套沿袭 #[ignore]）**（331→334 = +3 全在 crate listen.rs，零删除） | `CARGO_INCREMENTAL=0 cargo test -p libtorrent --lib > log 2>&1` |
| ezr 全量测试 | **PASS 1612P/0F/1I（217.81s；1I=live 互操作沿袭 #[ignore]）**——基线 1609 +3，其余零变化 | `CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0 cargo test --bin ezr > log 2>&1` |
| 集成测试目标 | **PASS 合计 2860P/0F（bin 1612 + fixture 46 + mktorrent 1 + proxy 24 + hardening_g_live 1174 + main 2 + proxy-bin 1）**——g_live 1171→1174 = 新测试 #[path] 双挂载计入（合法双计形态） | `CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0 cargo test --tests`（本轮逐目标跑 + 逐目标删二进制控盘） |
| live rasterbar 互操作回归 | **PASS（0.65s）**——双栈化后 v2-only 全链（hash fetch→层就绪→下载→merkle→逐字节一致）不回归 | `PATH="$HOME/.venv/bin:$PATH" cargo test --bin ezr engine_rasterbar_live -- --ignored --nocapture`（pip libtorrent 2.1.3.0） |
| v6 全链单测 | **PASS 六件**：bind_tcp_v6_only 与 v4 同端口共存；V6ONLY 拒 v4 客户端（connect_timeout 确定性 RST）；端口被占返回 None；bind_bt_listener 双栈同端口；accept_either v4+v6 同端口双族受理；TCP 入站 v6 e2e（[::1] 拨入→握手 echo→BtConns 行 I 旗标/TCP/[::1]） | `cargo test -p libtorrent --lib listen::` 等 6 名 |

### 对账口径
- **测试账目迁移**：上轮基线 crate 331P + bin 1609P + 集成 2854P（含 bin）；本轮 crate 334P（+3）+ bin 1612P（+3）+ 集成 2860P（+6 = 3 件 src 测试在 bin 与 g_live #[path] 双挂载各计，合法双计形态）——**净增唯一测试 6 件，总账 +9**；产品端行为面变化 = BT TCP 监听从「v4-only」改「双栈（v6 可用）」+ 入站 v6 peer 全链可达；直连 v4 路径字节级不变（全部既有 e2e/镜像绿）。
- **行为面 = 操作者 chat 授权轴**：「继续移植，并解决遗留问题」→ 轮九移交建议 coder 可续项第一项（BT TCP 监听 v6 双栈 + 入站 v6 peer 全链）全销项；TCP 与 UDP 双栈语义同构（V6ONLY 双 socket 同端口，单双栈 socket 形态沿轮九裁决不采纳）；规格三层（mission/phase/features/qa 文档）本轮零改动，APS dry-check 无义务——spec 后补债在遗留受限项逐项登记。
- **版本链**：libtorrent v0.1.0 不变（crate 版本号未 bump，功能增量以测试锚为准）；ezr v0.1.0 不变；文档版本链本轮不动。
- **协议权威**：TCP 监听双栈与 libtorrent listen_interfaces 双 socket（0.0.0.0:port,[::]:port）口径同构（RC_2_1 listen_socket_manager 双族 socket 形态）；V6ONLY 置位为同端口共存前提（Linux bindv6only=0 默认下 [::]:p 与 0.0.0.0:p 重叠），与轮九 UDP 权威锚（udp_socket.cpp 族路由）同一判据家族；v6 绑定失败静默降级 v4-only 沿「IPv6 失败静默」既定口径。

### 待办与待批（未决项）
- 无 blocked。移交建议如下，另「遗留受限项」各条为已登记非阻塞项（CHAT 已同步详述）。
- 待批（非阻塞，供操作者裁决）：hub 隧道代理 first-wins 与 ezr 任务级命名代理模型张力沿袭待批（建议随 config 全局代理键一并裁决）——轮九待批项①（BT TCP 监听双栈）已随本轮销项。

### 移交建议
- **six-pack/coder（可续，优先建议）**：BEP-47 余量移植（phase-04 钦定计划在案）——读侧（metainfo attr 'p'/'l'/'h'/'x'/'r' 解析 v1 files + v2 file tree、padding 区零参与校验不落盘、选择树排除 padding）+ 建种侧（mktorrent 对齐插入 .pad，qBt「优化对齐」语义锚）。
- 其后 **six-pack/specifier**：spec 后补债收口——phase-04 建档（uTP 全链 + SACK/RTO/MTU/Nagle/双基线 + hub 透传三态/退避时序/first-wins + 轮九 v6 双栈/DHT out_v6/申领序 + **本轮 BT TCP 双栈行为面**）+ features/qa 修订面（PEX 旗标新语义翻转 qa/15、hash 消息 48B 翻转 qa/16 相关断言、PeerTransports utp 键、4 config 键授权模板收录）。
- 或 **six-pack/QA**（新判据接线：v6 行为面端到端、先试 uTP 回退 TCP、PEX 新旗标、协议列 uTP）；或 cleaner/architect/hardender 常规加固链。

By coder.
