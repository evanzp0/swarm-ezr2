# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/coder（20261219 第八轮：UDP hub socks5 透传（RC_2_1 udp_socket 同策略）——发送三段式/接收源过滤/未激活黑洞 + 关联退避与 hung_up 重连 + DHT 出站 UdpOut 桥 + uTP 拨号 socks5 门禁摘除——crate 325P / mission v1.78 不变 / 规格三层不动（代码先行，spec 后补债沿袭登记））**
> 路径：specifier（20261217 锁值同步）✓ → coder（20261218 crate 化轮）✓ → coder（20261218 余量移植轮）✓ → coder（20261219 轮二）✓ → coder（20261219 轮三）✓ → coder（20261219 轮四）✓ → coder（20261219 轮五）✓ → coder（20261219 轮六）✓ → coder（20261219 轮七）✓ → **coder（本轮，20261219 余量移植轮八）**
> 会话：six-pack-coder-20261219-8（上游交接 = project/handoff.md 轮七产物 + 操作者 chat 指令「继续移植，其中 UDP hub 仅直连形态（socks5 下 uTP/DHT 不走代理）——这个用 libtorrent 中相同策略」；ezr 不需要兼容旧版本沿袭）
> 环境：nightly（rust-toolchain.toml 钉 channel=nightly，开工先复核 clippy 基线 0 警告 ✓ 本轮无漂移）；cargo 须 `$HOME/.cargo/bin` PATH 注入；全量测试 ≈217s（bin）+ ≈155s（g_live）+ ≈6s（crate）；测试输出一律重定向日志文件后读取；参考源 .work/tmp/refs/lt/repo（RC_2_1 git clone 重取，github clone 可用而 raw curl ECONNRESET；udp_socket.cpp/hpp + utp_stream.cpp 为本轮权威锚），complete 随 .work 清理不入档；pip libtorrent 2.1.3.0 在位（live 互操作可用）；核心锚点已沉淀 notes。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 MDM 移植 + BT 引擎 + TUI）。需求权威 = `mission.md`（v1.78）+ `mission/phase-01.md` + `phase-02.md`（v1.28）+ `phase-03.md`（v1.4）+ `phase-04.md`（v0.1 计划登记稿——轮五至轮八持续落地其 BEP-29/socks5 条款）+ `phase-05.md`；ezr 不做旧版本兼容（操作者钦定沿袭）。
- ezr-demo：仓内 TUI 界面演示原型（镜像参照物）。本轮零改动。
- 前轮链条：specifier（20261217）✓ → coder（20261218 crate 化轮）✓ → coder（20261218 余量移植轮）✓ → coder（20261219 轮二：BEP-52 发起侧 + v2-only 磁力 + mktorrent）✓ → coder（20261219 轮三：hybrid 融合 + sidecar 落层 + rendezvous 发起侧）✓ → coder（20261219 轮四：rendezvous 引入者择优 + 中继三守卫）✓ → coder（20261219 轮五：uTP 全链 + PEX RC_2_1 对齐 + rasterbar 互操作销项）✓ → coder（20261219 轮六：uTP SACK/RTT-RTO/MTU 探测 + socks5 UDP 复用与域名代理）✓ → coder（20261219 轮七：uTP 双基线/Nagle + ASSOCIATE keepalive）✓ → **coder（本轮：轮八）**。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| 历轮至 20261219 第七轮 | phase-01/02/05 规格三层 + 产品端全量实现 + MDM 引擎 + 加固测试族 + libtorrent crate（20 模块）+ BEP-52 全链 + v2-only 磁力 + mktorrent v2/hybrid + hybrid 双 swarm 融合 + sidecar 落层/恢复 + rendezvous 全链 + uTP（BEP-29）全链 + PEX 发送侧 RC_2_1 对齐 + uTP SACK/RTT-RTO/MTU 探测棘轮 + socks5 UDP ASSOCIATE 复用/域名代理/控制 keepalive + uTP 双基线（timestamp_history 20 桶/漂移补偿/3 样本环）+ Nagle 三锚点 + 真实 rasterbar v2-only 互操作 e2e | 已交付（历轮 handoff 归档） | 1608P（ezr）+ 320P（crate）+ 集成 2852P（轮七基线） |
| **coder（本轮，20261219 轮八）** | **①UDP hub socks5 透传（销「UDP hub 仅直连」遗留）**：RC_2_1 udp_socket.cpp 策略直译——发送 use_proxy 三段式（peer∧peer_connections ∨ tracker∧tracker_connections ∨ **无旗标**；uTP/DHT 恒落第三臂 = socks5 配置即全量透传）+ 隧道 active wrap 发 BND 中继、未 active permission_denied 丢包不回退直连 + 接收 active 仅 BND 源解帧（frag≠0 弃）、未 active∧代理一切（两布尔默认同真）全弃；**②UtpGate 单点分派**（TunnelState None/Pending/Active；send_to/try_send_to 三态 + recv_loop 三态过滤）+ UtpHub gate 化（start 语义不变/start_with_proxy 新增）+ **隧道任务**（udp_associate 抽出复用 + retry_delay_secs=min(120,f²/2)+5 封顶 200 + 成功清零/关联失败 ++/hung_up 不 ++ 重连 + 控制流常驻 read 挂断检测）；**③DHT 出站桥** = UdpOut（Direct(StdUdp)\|Relay(unbounded tx, local)）——DHT std 线程经通道桥入 gate 同一决策点，DhtHandle::start_shared 参数化（pump_sockets as_direct 守卫、send_packet/local_port 分派）；**④产品接线**：EngineShared udp_gate/bt_hub 字段（初始化期 from_std gate 化，DHT 出站走 relay_channel）、utp_hub(proxy) 首任务 socks5 代理触发 enable_tunnel（first-wins）、trackpool uTP 拨号 `socks5.is_none()` 门禁摘除（uTP 经隧道 → 失败仍回退 TCP connect_tunnel）、bt accept 订阅臂同步传代理；**⑤顺带清理**：proxy.rs client_handshake 残留调试 eprintln 移除；⑥测试 +5（退避调度表 / relay 往返+控制连接复用+非 relay 源丢弃 / Pending 双向丢弃 / 挂断重连 / DHT Relay 桥），既有测试零删除 | 已交付 | 见下验证证据 |

### 遗留受限项（当前有效）
- **spec 后补债（沿袭，归 Specifier 轮收口）**：phase-04 详述条款未建档；features/qa 未同步 uTP 全链 + PEX 旗标新语义（0x10-outgoing 退役/0x04-utp/0x80 屏蔽——qa/15 现行断言已过时）+ hash 消息 48B u32（qa/16 相关断言已过时）+ 协议列 uTP + PeerTransports utp 键模板裁量 + SACK/RTT-RTO/MTU 探测行为面（qa 无覆盖，纯 crate 测试锚）+ UDP tracker 域名代理语义 + Nagle 扣留时序 + 双基线/漂移补偿行为面 + **本轮新增面：hub socks5 透传行为面（隧道激活/黑洞/源过滤三态）+ 退避重连时序 + 首任务代理 first-wins 语义**——Specifier 轮统一收口。
- **hub 隧道实现定义偏差（本轮登记，详见 notes/architecture.md 轮八）**：隧道代理取首个 BT 任务的 socks5 代理（进程级单例 first-wins，后续不同代理共享首隧道）；proxy_peer_connections/proxy_tracker_connections 两旋钮未建模（取 libtorrent 默认同真口径）；send_local_ep 未建模（恒 0.0.0.0:0）；BND 0.0.0.0 解析为代理 IP（轮六口径，严格优于 RC_2_1 本尊）；BND v6 接受（RC_2_1 不支持的超集）。
- **uTP 简化登记（沿袭）**：DF 位未置（跨平台 dontfrag 不可移植——与 rasterbar TORRENT_HAS_DONT_FRAGMENT 未定义形态同构）；选择性 ack/timestamp 解码全支持；delay-base 校正进 RTO 按 RC_2_1 源码口径不建议（已按源码落地漂移补偿）；uTP hub 仅 v4；Nagle 无 set_nagle(false) 运行时开关（与 qBt/libtorrent 默认一致）。
- 沿袭未动：demo 镜像漂移两处（v1.77 登记）；边界 piece 未选中前缀调度语义（优化口）；QA fixture 可执行化（「先试 uTP 回退 TCP」「PEX 旗标新语义」「协议列 uTP」接线归 QA 轮）；LSD 多播端到端沙箱受限；PTY verify 家族沿袭失败（不修）；4 config 键未收录授权模板（bt.super_seeding/anonymous_mode/upnp/natpmp）；引擎编排层下沉 libtorrent（需先解耦 EngineShared/sidecar/testenv）。
- 工具链依赖脚本需 pip install（libtorrent 2.1.3.0 在位）；cargo 经 `$HOME/.cargo/bin`；rustup 镜像已写入 ~/.bashrc（RUSTUP_DIST_SERVER/RUSTUP_UPDATE_ROOT = TUNA）。
- **工具显示伪影纪律（沿袭）**：bash 通道回显吞 `[m` 形态序列——文件内容核对必须 Read/python 布尔断言。
- **rm -rf 纪律（沿袭）**：rm -rf 自己 cwd 会杀死后续命令 spawn（testing.md 条目）。
- **测试输出纪律（沿袭）**：cargo test 编译贴 600s 工具窗——一律 `> log` 落盘 + 轮询 tail，禁管道下游消费器；后台编译进程在本环境不存活，长编译前台分批跑 cargo 按 target/ 续接。
- 本轮无 blocked 事项。

### 实现定义值登记
- 本轮无新 D 值（规格三层未动——代码先行授权）；行为面以代码与测试为锚：
  - 透传锚点：`libtorrent/src/utp_hub.rs`（UtpGate/TunnelState{None,Pending,Active}/relay_channel/enable_tunnel_with/attach_hub/start_with_proxy、recv_loop 源过滤解帧）+ `libtorrent/src/proxy.rs`（udp_associate/UdpAssociation、retry_delay_secs）+ `libtorrent/src/dht.rs`（UdpOut::Direct|Relay）。
  - 产品锚点：`src/engine/mod.rs`（udp_gate/bt_hub 字段、utp_hub(proxy)）、`src/bt/engine/mod.rs`（accept 臂传代理）、`src/bt/engine/trackpool.rs`（uTP 拨号门禁摘除 + 传代理）。
  - 测试锚点：crate +5（retry_delay_schedule_matches_libtorrent_backoff / dht_datagram_round_trips_through_socks5_relay_with_reused_control / tunnel_pending_drops_outbound_and_direct_inbound / tunnel_reestablishes_after_control_hangup / udp_out_relay_forwards_through_gate_channel）+ proxy.rs FakeMode 参数化假服务端；3 个产品测试翻 #[tokio::test]（夹具 gate 化持有 tokio socket 所致，计数不变）。

## 二、当前产出情况

### 本会话产物清单
1. `project/ezr/libtorrent/src/proxy.rs`：udp_associate/UdpAssociation 抽出（via_socks5 复用）+ retry_delay_secs + 调试 eprintln 清除 + 假服务端 FakeMode（HangupAfterFirstAssociate）参数化。
2. `project/ezr/libtorrent/src/utp_hub.rs`：UtpGate/TunnelState 全量新增 + hub 收发三态分派 + start_with_proxy + attach_hub + 测试 +4。
3. `project/ezr/libtorrent/src/dht.rs`：UdpOut 出站抽象 + start_shared 参数化 + send_packet/local_port/pump_sockets 适配 + 测试 +1。
4. `project/ezr/src/engine/mod.rs`：EngineShared udp_gate/bt_hub 字段 gate 化 + 初始化期 gate 建立与 DHT Relay 出站接线 + utp_hub(proxy)。
5. `project/ezr/src/engine/supervisor/mod.rs` + `download.rs`：夹具 gate 化 + 3 测试翻 #[tokio::test]。
6. `project/ezr/src/bt/engine/mod.rs` + `trackpool.rs`：uTP accept/dial 臂传代理 + socks5.is_none() 门禁摘除。
7. `project/notes/architecture.md` +4 条、`testing.md` +5 条、`environment.md` +1 节、`INDEX.md` 轮八条目。
8. `project/handoff.md`：本文件。
9. 调试探针零残留（rg 复验）；既有测试零删除。

### 验证证据
| 验证项 | 结果 | 命令/方法（cwd = swarm-ezr2/project/ezr，可复现） |
|---|---|---|
| cargo fmt | **PASS CLEAN** | `cargo fmt --all -- --check` |
| clippy --all-targets（workspace） | **PASS 0 警告 0 错误** | `cargo clippy --all-targets` |
| libtorrent 全量测试 | **PASS 325P/0F/3I（6.3s；3I=live 网络三件套沿袭 #[ignore]）**（320→325 = +5 全在 crate，零删除） | `CARGO_INCREMENTAL=0 cargo test -p libtorrent --lib > log 2>&1` |
| ezr 全量测试 | **PASS 1608P/0F/1I（217s；1I=live 互操作沿袭 #[ignore]）**——与轮七基线精确一致，两 uTP e2e 绿 | `CARGO_INCREMENTAL=0 cargo test --bin ezr > log 2>&1; tail log` |
| 集成测试目标 | **PASS 合计 2852P/0F/2I**（bin 1608 + fixture 46 + mktorrent 1 + proxy 24 + hardening_g_live 1170 + main 2 + proxy-bin 1） | `CARGO_INCREMENTAL=0 cargo test --tests` |
| live rasterbar 互操作回归 | **PASS（0.65s）**——hub gate 化/拨号门禁摘除后 v2-only 全链（hash fetch→层就绪→下载→merkle→逐字节一致）不回归 | `cargo test --bin ezr engine_rasterbar_live -- --ignored --nocapture`（需 pip libtorrent 2.1.3.0） |
| 透传全链单测 | **PASS**：DHT 形态报文经 fake socks5 中继往返（wrap→中继解帧转发→echo 应答→帧化回程→hub 解帧→dht_fwd 转投，src 还原 echo 地址）；控制连接 conns_seen==1（ASSOCIATE 单连复用）；Active 期非 relay 源直连入包被丢弃 | `cargo test -p libtorrent --lib utp_hub::tests::dht_datagram_round_trips` |
| 未激活黑洞单测 | **PASS**：代理指向死端口 → Pending 期出包丢弃（try_send_to=false）+ 直连入包不转投（对齐 RC_2_1 read() 代理一切分支） | `cargo test -p libtorrent --lib tunnel_pending_drops` |
| 挂断重连单测 | **PASS**：首连 ASSOCIATE 后挂断 → 恰好重连一次（conns_seen==2，注入 1s 退避）→ 重连后隧道再 Active → 经第二中继完整往返 | `cargo test -p libtorrent --lib tunnel_reestablishes_after_control_hangup` |
| 退避调度表单测 | **PASS**：retry_delay_secs(0/1)=5、(2)=7、(3)=9、(4)=13、(15)=117、(16)=125、(200)=125、(300)=125（min(120,f²/2)+5、failures 封顶 200，C++ 直译含整除语义） | `cargo test -p libtorrent --lib proxy::tests::retry_delay_schedule` |
| DHT 出站桥单测 | **PASS**：UdpOut::Relay 经 gate 通道 → 直通形态裸转发（None 态），local_addr 与 gate 一致；入队即成功语义锚定 | `cargo test -p libtorrent --lib dht::tests::udp_out_relay` |

### 对账口径
- **测试账目迁移**：上轮基线 ezr 1608P + crate 320P + 集成 2852P；本轮 crate 325P（+5 = 退避表 1 + 透传往返 1 + Pending 黑洞 1 + 挂断重连 1 + DHT 桥 1）+ ezr 1608P（零变化；3 处 #[test]→#[tokio::test] 属性翻转，计数不变）+ 集成 2852P（零变化）——**净增 5 件全部在 libtorrent crate**；产品端行为面变化 = socks5 任务下 uTP/DHT 从「直连/绕行」改为「隧道透传（未激活黑洞）」，直连任务（无代理）路径字节级不变（全部既有 e2e/镜像绿）。
- **行为面 = 操作者 chat 授权轴**：「UDP hub 仅直连形态（socks5 下 uTP/DHT 不走代理）→ 用 libtorrent 中相同策略」→ RC_2_1 udp_socket.cpp send/send_hostname/read/socks5::start 五函数逐行核证后直译（口径见 notes/architecture.md 轮八首条）；规格三层（mission/phase/features/qa 文档）本轮零改动，APS dry-check 无义务——spec 后补债在遗留受限项逐项登记。
- **版本链**：libtorrent v0.1.0 不变（crate 版本号未 bump，功能增量以测试锚为准）；ezr v0.1.0 不变；文档版本链本轮不动。
- **协议权威**：透传/退避/源过滤以 RC_2_1 udp_socket.cpp（send 265-328、read 175-246、socks5::start/retry_connection 527-1041）+ utp_stream.cpp 1790（uTP 无 peer/tracker 旗标）逐行核证；「socks5 下 uTP/DHT 不走代理」的旧口径在 libtorrent 中并不存在——参考实现即 socks5 配置即全量透传，本轮以实现为锚（与轮五 reserved 0x10/48B hash 头同判据）。

### 待办与待批（未决项）
- 无 blocked。移交建议如下，另「遗留受限项」各条为已登记非阻塞项（CHAT 已同步详述）。
- 待批（非阻塞，供操作者裁决）：hub 隧道代理 first-wins（首个 BT 任务的 socks5 代理定隧道）与 ezr 任务级命名代理模型存在张力——如需「每任务独立 UDP 隧道」须重构 hub 为多 gate（建议随 config 全局代理键一并归 specifier 轮裁决）。

### 移交建议
- **six-pack/specifier（优先建议）**：spec 后补债收口——phase-04 建档（uTP 全链 + SACK/RTO/MTU/Nagle/双基线 + 本轮 hub 透传三态/退避时序/first-wins）+ features/qa 修订面（PEX 旗标新语义翻转 qa/15、hash 消息 48B 翻转 qa/16 相关断言、PeerTransports utp 键与授权模板裁量、全局代理键与 hub 隧道代理模型）。
- 其后可选 **six-pack/coder（可续）**：uTP hub v6 支持（销「hub 仅 v4」）；引擎编排层下沉 libtorrent；边界 piece 未选中前缀调度语义。
- 或 **six-pack/QA**（新判据接线：先试 uTP 回退 TCP、PEX 新旗标、协议列 uTP、SACK/MTU/Nagle/透传行为面端到端）；或 cleaner/architect/hardender 常规加固链。

By coder.
