# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/coder（20261219 轮九：uTP hub v6 双栈 + DHT 出站 v6 化 + 边界 piece 选中段优先申领——crate 331P / mission v1.78 不变 / 规格三层不动（代码先行，spec 后补债沿袭登记））**
> 路径：specifier（20261217 锁值同步）✓ → coder（20261218 crate 化轮）✓ → coder（20261218 余量移植轮）✓ → coder（20261219 轮二）✓ → coder（20261219 轮三）✓ → coder（20261219 轮四）✓ → coder（20261219 轮五）✓ → coder（20261219 轮六）✓ → coder（20261219 轮七）✓ → coder（20261219 轮八）✓ → **coder（本轮，20261219 余量移植轮九）**
> 会话：six-pack-coder-20261219-9（上游交接 = project/handoff.md 轮八产物 + 操作者 chat 指令「执行 six-pack/coder，授权直接移植 qBittorrent v5.3.1 和 libtorrent v2.1.x 代码用 rust 编写；继续移植，代码先行，spec 后补，并解决遗留问题」；ezr 不需要兼容旧版本沿袭）
> 环境：nightly 1.103.0（rust-toolchain.toml 钉 channel=nightly，开工复核 clippy 基线：workspace 缓存口径 0 警告、fresh `-p` 口径 16 项漂移已机械清零）；rustup 经 rsproxy 前台装齐（CARGO_HOME/RUSTUP_HOME 在 swarm 仓外项目 .toolchain/，PATH 注入脚本 scripts/env.sh）；全量测试 ≈217s（bin）+ ≈155s（集成）+ ≈6s（crate）；测试输出一律重定向日志后读取；参考源 .work/tmp/refs/lt/repo（RC_2_1 git clone 一次成功；udp_socket.cpp send 303-328/wrap 331-359 为本轮权威锚）；pip libtorrent 2.1.3.0 在位（/home/z/.venv 跨会话存活）；核心锚点已沉淀 notes。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 MDM 移植 + BT 引擎 + TUI）。需求权威 = `mission.md`（v1.78）+ `mission/phase-01.md` + `phase-02.md`（v1.28）+ `phase-03.md`（v1.4）+ `phase-04.md`（v0.1 计划登记稿——BEP-29/socks5 条款轮五至轮八落地、v6 面本轮代码先行）+ `phase-05.md`；ezr 不做旧版本兼容（操作者钦定沿袭）。
- ezr-demo：仓内 TUI 界面演示原型（镜像参照物）。本轮零改动。
- 前轮链条：specifier（20261217）✓ → coder（20261218 crate 化轮）✓ → coder（20261218 余量移植轮）✓ → coder（20261219 轮二：BEP-52 发起侧 + v2-only 磁力 + mktorrent）✓ → coder（20261219 轮三：hybrid 融合 + sidecar 落层 + rendezvous 发起侧）✓ → coder（20261219 轮四：rendezvous 引入者择优 + 中继三守卫）✓ → coder（20261219 轮五：uTP 全链 + PEX RC_2_1 对齐 + rasterbar 互操作销项）✓ → coder（20261219 轮六：uTP SACK/RTT-RTO/MTU 探测 + socks5 UDP 复用与域名代理）✓ → coder（20261219 轮七：uTP 双基线/Nagle + ASSOCIATE keepalive）✓ → coder（20261219 轮八：UDP hub socks5 透传）✓ → **coder（本轮：轮九）**。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| 历轮至 20261219 第八轮 | phase-01/02/05 规格三层 + 产品端全量实现 + MDM 引擎 + 加固测试族 + libtorrent crate（20+ 模块）+ BEP-52 全链 + v2-only 磁力 + mktorrent v2/hybrid + hybrid 双 swarm 融合 + sidecar 落层/恢复 + rendezvous 全链 + uTP（BEP-29）全链 + PEX 发送侧 RC_2_1 对齐 + uTP SACK/RTT-RTO/MTU 探测棘轮 + socks5 UDP ASSOCIATE 复用/域名代理/控制 keepalive + uTP 双基线（timestamp_history 20 桶/漂移补偿/3 样本环）+ Nagle 三锚点 + UDP hub socks5 透传（发送三段式/接收源过滤/未激活黑洞 + 退避重连 + DHT 出站 UdpOut 桥）+ 真实 rasterbar v2-only 互操作 e2e | 已交付（历轮 handoff 归档） | 1608P（bin）+ 325P（crate）+ 集成 2852P（轮八基线，含 bin） |
| **coder（本轮，20261219 轮九）** | **①UtpGate 双栈化（销「uTP hub 仅 v4」遗留）**：sock4/sock6 双 Option 字段 + sock_for 按目标族路由（直连臂）/按 relay 族路由（隧道 Active 帧——帧按 DST 族打包 ATYP 1/4、发往中继走 RELAY 族 socket，RC_2_1 wrap 语义）+ from_std 按本地地址族感知归位 + from_std_dual（v4 必选 + v6 Option）+ recv_loop_on 双族任务 + sock_for/local_addr_for + connect/accept 臂 local_addr_for；**②bind_udp_v6_only**（socket2 set_only_v6——v6 socket 与 v4 同端口共存、杜绝 v4-mapped 源零归一化成本）；**③DHT 出站 v6 化（修复死绑缺陷）**：DhtService.sock_v6: Option\<StdUdp\>→Option\<UdpOut\> 与 v4 同型，start_shared 增 out_v6 参数并**删除自绑 ("::",port)——该绑定与 gate v4 端口 Linux EADDRINUSE 冲突、实际恒 None（shared 模式 v6 出站静默全弃）**，产品把同一 gate relay 通道 clone 成 v4/v6 两份 UdpOut::Relay（gate 唯一决策点：直连族路由/隧道全量透传一致），standalone start 改 bind_udp_v6_only 修复；**④引擎接线**：bind_bt_udp 后 bind_udp_v6_only(actual_port) → UtpGate::from_std_dual（v6 绑定失败静默降级 v4-only，沿袭「IPv6 失败静默」口径）；**⑤边界 piece 选中段优先申领（销「未选中前缀调度」登记优化口）**：claim_visit_begins 按 write_plan(piece) 选中段重排块枚举序（选中段相交块先、未选段块后、段内升序稳定），request_blocks_of_piece 守卫语义逐块不变；**⑥nightly 1.103 lint 漂移 16 项机械修正**（fresh -p 口径全量：unused test imports/unused param/unneeded mut×3/dead cfg(test) fn start_with_proxy_delay 删除/RangeInclusive contains/repeat_n/pieces test fn 移入 mod tests/useless format!/needless borrow×2）+ fmt 全绿；**⑦测试 +7 唯一**（crate 325→331 +6：族路由 echo 源断言/无 v6 丢弃契约/[::1] hub connect-accept-双向传输 e2e/V6ONLY 同端口共存/DHT v6 经 relay 通道分派/v6 泵收→解码→应答全链；bin 1608→1609 +1：边界申领序，g_live #[path] 双挂载再计 1），既有测试零删除 | 已交付 | 见下验证证据 |

### 遗留受限项（当前有效）
- **spec 后补债（沿袭，归 Specifier 轮收口）**：phase-04 详述条款未建档；features/qa 未同步 uTP 全链 + PEX 旗标新语义（0x10-outgoing 退役/0x04-utp/0x80 屏蔽——qa/15 现行断言已过时）+ hash 消息 48B u32（qa/16 相关断言已过时）+ 协议列 uTP + PeerTransports utp 键模板裁量 + SACK/RTT-RTO/MTU 探测行为面 + UDP tracker 域名代理语义 + Nagle 扣留时序 + 双基线/漂移补偿行为面 + hub socks5 透传行为面（隧道激活/黑洞/源过滤三态）+ 退避重连时序 + 首任务代理 first-wins 语义 + **本轮新增面：hub v6 双栈行为面（族路由/V6ONLY 共存/v4-only 降级丢弃）+ DHT out_v6 出站语义 + 边界 piece 申领序行为面**——Specifier 轮统一收口。
- **hub 隧道实现定义偏差（沿袭登记，本轮不改）**：隧道代理取首个 BT 任务的 socks5 代理（进程级单例 first-wins，后续不同代理共享首隧道）；proxy_peer_connections/proxy_tracker_connections 两旋钮未建模（取 libtorrent 默认同真口径）；send_local_ep 未建模（恒 0.0.0.0:0）；BND 0.0.0.0 解析为代理 IP（轮六口径，严格优于 RC_2_1 本尊）；BND v6 接受（RC_2_1 不支持的超集）。
- **uTP 简化登记（沿袭，本轮销「hub 仅 v4」）**：DF 位未置（跨平台 dontfrag 不可移植——与 rasterbar TORRENT_HAS_DONT_FRAGMENT 未定义形态同构）；选择性 ack/timestamp 解码全支持；delay-base 校正进 RTO 按 RC_2_1 源码口径不建议（已按源码落地漂移补偿）；Nagle 无 set_nagle(false) 运行时开关（与 qBt/libtorrent 默认一致）。
- **新增边界（本轮如实登记）**：BT **TCP** 监听仍 0.0.0.0-only（本轮范围=uTP/UDP 传输面；入站 v6 TCP peer 需 bind_bt_listener 双栈扩展，未在本轮授权轴内，登记待裁决）。
- 沿袭未动：demo 镜像漂移两处（v1.77 登记）；QA fixture 可执行化（「先试 uTP 回退 TCP」「PEX 旗标新语义」「协议列 uTP」接线归 QA 轮）；LSD 多播端到端沙箱受限；PTY verify 家族沿袭失败（不修）；引擎编排层下沉 libtorrent（需先解耦 EngineShared/sidecar/testenv）；**4 config 键（bt.super_seeding/anonymous_mode/upnp/natpmp）本轮核实产品端已全接线（config.rs 解析 + engine/nat.rs + bt_dialog + 引擎），缺口仅在授权模板文档侧——归 Specifier 轮**。
- 工具链：cargo 须 PATH 注入（env.sh：CARGO_HOME/RUSTUP_HOME/RUSTUP_DIST_SERVER/RUSTUP_UPDATE_ROOT=rsproxy）；rustup 镜像已随 env.sh 落盘（scripts/，仓外项目目录）。
- **环境新纪律（本轮，详见 notes/environment.md 轮九）**：①cargo 缓存短路假绿——编辑后 0.12s Finished 无 Compiling 行 = 旧二进制（touch 强制重编）；②nightly lint 漂移 workspace 缓存口径可能掩盖、fresh `-p` 口径才全量（本轮 16 项机械清零）。
- **工具显示伪影纪律（沿袭）**：bash 通道回显吞 `[m` 形态序列——文件内容核对必须 Read/python 布尔断言。
- **rm -rf 纪律（沿袭）**：rm -rf 自己 cwd 会杀死后续命令 spawn（testing.md 条目）。
- **测试输出纪律（沿袭）**：cargo test 编译贴 600s 工具窗——一律 `> log` 落盘 + 轮询 tail，禁管道下游消费器；后台编译进程在本环境不存活，长编译前台分批跑 cargo 按 target/ 续接。
- 本轮无 blocked 事项。

### 实现定义值登记
- 本轮无新 D 值（规格三层未动——代码先行授权）；行为面以代码与测试为锚：
  - 双栈锚点：`libtorrent/src/utp_hub.rs`（UtpGate sock4/sock6 双 Option/sock_for/from_std 族感知/from_std_dual/bind_udp_v6_only/local_addr_for/recv_loop_on 双族任务、send_raw/try_send_raw 族路由）+ `libtorrent/src/dht.rs`（sock_v6: Option\<UdpOut\>/start_shared(entries,_port,pkt_rx,out_v4,out_v6)/standalone bind_udp_v6_only）+ `src/engine/mod.rs`（bind_udp_v6_only(actual_port)→from_std_dual、DHT out_v6=Relay(dht_out.clone(),dht_local) 同通道）。
  - 调度锚点：`src/bt/engine/pieceio.rs`（claim_visit_begins/block_touches_selected/request_blocks_of_piece 枚举序改造——write_plan(piece) 派生、守卫语义逐块不变）。
  - 测试锚点：crate +6（gate_v6_target_routes_to_v6_socket / v6_target_without_v6_socket_drops / hub_v6_loopback_connect_accept_transfer / bind_udp_v6_only_coexists_with_v4_same_port / send_packet_v6_dispatches_to_out_v6_relay / pump_sockets_v6_direct_receives_and_answers_krpc）+ bin +1（boundary_piece_claims_selected_segment_first——n=1 申领序断言，g_live 双挂载再计 1）。

## 二、当前产出情况

### 本会话产物清单
1. `project/ezr/libtorrent/src/utp_hub.rs`：UtpGate 双栈化全量（sock4/sock6/sock_for/from_std 族感知/from_std_dual/from_tokio_dual/send_raw/try_send_raw/local_addr_for/recv_loop_on 双族 spawn/bind_udp_v6_only）+ 测试 +4 + dead helper start_with_proxy_delay 删除（lint 判死）。
2. `project/ezr/libtorrent/src/dht.rs`：sock_v6 Option\<UdpOut\> 化 + local_port/send_packet/pump_sockets 适配 + start_shared 双参数去死绑 + standalone V6ONLY 绑定 + 测试 +2 + port→_port。
3. `project/ezr/src/engine/mod.rs`：bind_udp_v6_only + from_std_dual + DHT out_v6 同 relay 通道接线。
4. `project/ezr/src/bt/engine/pieceio.rs`：claim_visit_begins/block_touches_selected + 申领环重写 + 测试 +1。
5. lint 漂移机械修正 7 文件：metasession.rs/upnp.rs（import+useless format!）/utp.rs（mut×2+borrow×2）/hashfetch.rs/metainfo.rs/pieces.rs（test fn 归位）/dht.rs（port）。
6. `project/notes/architecture.md` +4 条、`testing.md` +4 条、`environment.md` +4 条、`INDEX.md` 轮九条目。
7. `project/handoff.md`：本文件。
8. 调试探针零残留（rg 复验——pieceio EZR_QAPROBE 为既有 QA 基建非残留）；既有测试零删除。

### 验证证据
| 验证项 | 结果 | 命令/方法（cwd = swarm-ezr2/project/ezr，可复现） |
|---|---|---|
| cargo fmt | **PASS CLEAN** | `cargo fmt --all -- --check` |
| clippy --all-targets（workspace） | **PASS 0 警告 0 错误** | `cargo clippy --all-targets` |
| libtorrent 全量测试 | **PASS 331P/0F/3I（6.3s；3I=live 网络三件套沿袭 #[ignore]）**（325→331 = +6 全在 crate，零删除） | `CARGO_INCREMENTAL=0 cargo test -p libtorrent --lib > log 2>&1` |
| ezr 全量测试 | **PASS 1609P/0F/1I（217.6s；1I=live 互操作沿袭 #[ignore]）**——基线 1608 +1 边界申领序，其余零变化 | `CARGO_INCREMENTAL=0 cargo test --bin ezr > log 2>&1; tail log` |
| 集成测试目标 | **PASS 合计 2854P/0F（bin 1609 + fixture 46 + mktorrent 1 + proxy 24 + hardening_g_live 1171 + main 2 + proxy-bin 1）**——g_live 1170→1171 = 新测试 #[path] 双挂载计入 | `CARGO_INCREMENTAL=0 cargo test --tests` |
| live rasterbar 互操作回归 | **PASS（0.65s）**——双栈化后 v2-only 全链（hash fetch→层就绪→下载→merkle→逐字节一致）不回归 | `cargo test --bin ezr engine_rasterbar_live -- --ignored --nocapture`（需 pip libtorrent 2.1.3.0） |
| v6 全链单测 | **PASS 六件**：[::1] hub e2e connect/accept/双向传输；族路由 echo 源=s6 断言 + local_addr_for；无 v6 socket 时 v6 目标丢弃契约；V6ONLY 与 v4 同端口共存；DHT v6 出站经 relay 通道→gate→sock6 往返；v6 泵收 ping→解码→v6 socket 应答全链 | `cargo test -p libtorrent --lib utp_hub::tests::gate_v6` 等 6 名 |
| 边界申领序单测 | **PASS**：n=1 时首申领 begin=16384（选中段 [16384,32768)）而非未选中前缀 [0,16384)——red 阶段 left [0] vs right [16384] 精确复现注册缺陷 | `cargo test --bin ezr boundary_piece_claims_selected_segment_first` |

### 对账口径
- **测试账目迁移**：上轮基线 crate 325P + bin 1608P + 集成 2852P（含 bin）；本轮 crate 331P（+6）+ bin 1609P（+1）+ 集成 2854P（+2 = 新 bin 测试在 hardening_g_live #[path] 双挂载再计 1，合法双计形态）——**净增唯一测试 7 件，总账 +8**；产品端行为面变化 = uTP/DHT UDP 面从「v4-only」改「双栈（v6 可用）」+ DHT shared 模式 v6 出站从「恒死弃」改「经 gate 族路由可用」+ 边界 piece 申领序重排；直连 v4 路径字节级不变（全部既有 e2e/镜像绿）。
- **行为面 = 操作者 chat 授权轴**：「继续移植，代码先行，spec 后补，并解决遗留问题」→ ①RC_2_1 udp_socket 双栈语义（send 族路由 + wrap ATYP 按 ep 族 + 帧发 relay target）以实现为锚落地为双 socket（**单双栈 socket 形态不采纳**：std 在 AF_INET6 socket 上 sendto sockaddr_in 会 EINVAL——notes/architecture.md 轮九首条）；②pieceio 申领序 = architecture.md:1488 注册优化口原文销项（轮十三登记沿袭）；规格三层（mission/phase/features/qa 文档）本轮零改动，APS dry-check 无义务——spec 后补债在遗留受限项逐项登记。
- **版本链**：libtorrent v0.1.0 不变（crate 版本号未 bump，功能增量以测试锚为准）；ezr v0.1.0 不变；文档版本链本轮不动。
- **协议权威**：v6 族路由/隧道帧族分离以 RC_2_1 udp_socket.cpp（send 303-328、wrap 331-359、socks5_unwrap 372+）逐行核证；「socks5 下全量透传」沿袭轮八口径不变。
- **lint 漂移口径**：nightly 1.103 下 fresh `clippy -p libtorrent --all-targets` 16 项全部机械修正（unused test imports×3/unused param/unneeded mut×3/dead cfg(test) fn/RangeInclusive contains/repeat_n/items after test module/useless format!/needless borrow×2），workspace 缓存口径曾掩盖至 1 项——以 fresh 口径 0 警告为准。

### 待办与待批（未决项）
- 无 blocked。移交建议如下，另「遗留受限项」各条为已登记非阻塞项（CHAT 已同步详述）。
- 待批（非阻塞，供操作者裁决）：①BT TCP 监听 0.0.0.0-only（本轮范围=uTP/UDP 面）——如需入站 v6 TCP peer，bind_bt_listener 双栈扩展建议随 v6 行为面归 specifier 轮一并裁决；②hub 隧道代理 first-wins 与 ezr 任务级命名代理模型张力沿袭待批（建议随 config 全局代理键一并裁决）。

### 移交建议
- **six-pack/specifier（优先建议）**：spec 后补债收口——phase-04 建档（uTP 全链 + SACK/RTO/MTU/Nagle/双基线 + hub 透传三态/退避时序/first-wins + **本轮 v6 双栈/DHT out_v6/申领序**）+ features/qa 修订面（PEX 旗标新语义翻转 qa/15、hash 消息 48B 翻转 qa/16 相关断言、PeerTransports utp 键、**4 config 键授权模板收录**）。
- 其后可选 **six-pack/coder（可续）**：BT TCP 监听 v6 双栈（bind_bt_listener 扩展 + 入站 v6 peer 全链）；引擎编排层下沉 libtorrent（需先解耦 EngineShared/sidecar/testenv）。
- 或 **six-pack/QA**（新判据接线：v6 行为面端到端、先试 uTP 回退 TCP、PEX 新旗标、协议列 uTP）；或 cleaner/architect/hardender 常规加固链。

By coder.
