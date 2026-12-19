# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/coder（20261219 第五轮：uTP（BEP-29）全链移植（phase-04 钦定口径「先试 uTP 失败回退 TCP」）+ PEX 发送侧 RC_2_1 对齐 + 真实 rasterbar v2-only 互操作销项——live 实测揭穿并修复两真实缺陷（v2 归属语义 / BEP-52 hash 消息线宽）+ libtorrent crate 295P / mission v1.78 不变 / 规格三层不动（代码先行，spec 后补债登记））**
> 路径：specifier（20261217 锁值同步）✓ → coder（20261218 crate 化轮）✓ → coder（20261218 余量移植轮）✓ → coder（20261219 余量移植轮二）✓ → coder（20261219 余量移植轮三）✓ → coder（20261219 余量移植轮四）✓ → **coder（本轮，20261219 余量移植轮五）**
> 会话：six-pack-coder-20261219-5（上游交接 = 操作者 chat 指令「继续移植，代码先行，spec 后补，并解决遗留问题；授权移植 qBt v5.3.1 + libtorrent v2.1.x 用 Rust」；ezr 不需要兼容旧版本沿袭）
> 环境：nightly 1.103.0-nightly（rust-toolchain.toml 钉 channel=nightly 随日漂移，开工先复核 clippy 基线）；cargo 须 `$HOME/.cargo/bin` PATH 注入；全量测试 ≈218s（bin）+ ≈155s（g_live）+ ≈6s（crate）；bash 管道 tail 输出偶发丢行——测试输出重定向日志文件后读取；盘 9.9G 用 89%（bin/swarm complete 自动清 target/）；**pip libtorrent 2.1.3 已装**（阿里云镜像，rasterbar 引擎本体级对端可用）。参考源 .work/tmp/refs/lt（RC_2_1）+ .work/tmp/refs/ANCHORS-utp-pex.md（常量锚点清单），complete 随 .work 清理不入档；核心锚点已沉淀 notes。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 MDM 移植 + BT 引擎 + TUI）。需求权威 = `mission.md`（v1.78）+ `mission/phase-01.md` + `phase-02.md`（v1.28）+ `phase-03.md`（v1.4）+ `phase-04.md`（v0.1 计划登记稿——本轮实现其 BEP-29 条款）+ `phase-05.md`；ezr 不做旧版本兼容（操作者钦定沿袭）。
- ezr-demo：仓内 TUI 界面演示原型（镜像参照物）。本轮零改动。
- 前轮链条：specifier（20261217）✓ → coder（20261218 crate 化轮）✓ → coder（20261218 余量移植轮）✓ → coder（20261219 轮二：BEP-52 发起侧 + v2-only 磁力 + mktorrent）✓ → coder（20261219 轮三：hybrid 融合 + sidecar 落层 + rendezvous 发起侧）✓ → coder（20261219 轮四：rendezvous 引入者择优 + 中继三守卫）✓ → **coder（本轮：轮五）**。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| 历轮至 20261219 第四轮 | phase-01/02/05 规格三层 + 产品端全量实现 + MDM 引擎 + 加固测试族 + libtorrent crate（16 模块 269P）+ BEP-52 全链 + v2-only 磁力 + mktorrent v2/hybrid + hybrid 双 swarm 融合 + sidecar 落层/恢复 + rendezvous 引入者择优/中继三守卫 + 引入者 e2e | 已交付（历轮 handoff 归档） | 1606P（ezr）+ 269P（crate）+ 集成 2848P（上轮基线） |
| **coder（本轮，20261219 轮五）** | **①uTP（BEP-29）全链移植**：crate `utp.rs` 纯协议核（头/扩展链跳读、wrap 序号代数、LEDBAT 16.16 定点 + window_factor 封顶 + RFC6817 MSS 下限 + 慢启动、状态机 SYN/STATE/FIN/RESET、dup-ack≥3 快重传、RTO 500ms 翻倍、20s keepalive/60s idle 关闭，24 测）+ `utp_hub.rs` tokio 适配（进程级 UdpSocket 收包分路 (addr,conn_id) 会话表、per-session pump、UtpStream AsyncRead/AsyncWrite 软背压，2 测）；**②引擎接入**：run_peer_loop 泛型 S 双用（TCP/uTP 零侵入）、PeerIn::Connected.utp 旗标、出站「先试 uTP 4s 失败回退 TCP」（PEX 0x04 旗标 ∧ transports.allow(Utp) ∧ 无 socks5）、入站 hub broadcast claim-once、协议列 uTP 形态（D51 承接销项）；**③uTP/DHT 共享 UDP socket**：hub 单收多路复用（首字节形态判别分流）+ 非uTP形态转发 `dht_fwd_tx` + `DhtHandle::start_shared` 收发分离（自绑路径保留）；**④PEX 发送侧 RC_2_1 对齐**：diff 式增量（pex_old_peers 集合差 cap100，退役永不积队的 pex_pending_add/drop 队列）+ 旗标构建时算（0x02/0x04/0x08，退役 0x10-outgoing）+ **0x80 收发双屏蔽**（lt 内部旗标「disregard from the internet」）+ 入连 listen_port 资格闸（扩展握手 p 字段，received_listen_port 同源）+ 洪泛环 10 条/60s（too_frequent_pex）+ >500KB 断开 + is_local 守卫；**⑤live 销项两真实缺陷**：PeerDial.v2 = protocol_v2 同源（v2-only 拨号对端不置 reserved 0x10——lt 仅 hybrid 升级置位；v2 归属看拨号 hash）+ **BEP-52 hash 消息线宽 base/proof u32、定长头 48B**（qBt 引擎实现 ≠ BEP-52 文本 u8；42B 被 rasterbar invalid_hash_request 断连，裸探针逐字节实证）；**⑥真实 rasterbar v2-only 互操作销项**：harness `rasterbar_seeder.py`（pip libtorrent 2.1.3）+ `#[ignore]` live e2e 全链通过（v2 截断 hash 拨号 → BEP-52 hash fetch → 层就绪 → 下载 → merkle 校验 → 产物逐字节一致，0.65s）；**⑦遗留销项**：ut_holepunch Connect 直连偏差销项（Connect 拨号走同一 uTP 路径）+ 遗留「pex_pending_add 不积队」「v2 旗标随 hello 快照」双销项（④覆盖） | 已交付 | 见下验证证据 |

### 遗留受限项（当前有效）
- **~~真实 v2 swarm（qBt/rasterbar 对端）互操作仍未实测~~ → 本轮销项**：引擎级全链（rasterbar 2.1.3 = qBt 引擎本体）已实证；qBt 进程级 UI fixture 非必需（引擎即 qBT 引擎）——如需 UI 级验收归 QA 轮裁量。
- **~~ut_holepunch Connect TCP 直连偏差（BEP-55 原文 uTP）~~ → 本轮销项**（uTP 全链落地，Connect 拨号对 uTP 旗标对端直连 uTP）。
- **spec 后补债（操作者授权「代码先行 spec 后补」，本轮新增）**：phase-04 详述条款（FR-04-xx/D 值/验收口径）未建档；features/qa 未同步本轮行为面——uTP 全链（BEP-29）、PEX 旗标语义变更（0x10-outgoing 退役/0x04-utp 新增/0x80 屏蔽——**qa/15 现行断言 0x10 outgoing 已过时**）、hash 消息 48B u32（**qa/16 与 features 相关断言按 BEP-52 文本 42B 已过时**）、协议列 uTP、PeerTransports utp 键（值域 tcp/utp/webrtc 1–3 项，默认值未含 utp——授权模板未动）、PeerDial.v2 归属语义——**Specifier 轮统一收口（phase-04 建档 + features/qa 修订 + 模板裁量一并）**。
- uTP 实现简化登记（lt 对应面为后续可选深化，非缺陷）：MTU 固定 1010（无探测）、选择性 ack/timestamp 扩展解码跳过但不发送、RTO 无 RTT 平滑（MIN_RTO 基线 + 翻倍）、uTP hub 仅 v4。
- 沿袭未动：socks5 UDP ASSOCIATE 每轮新建连接粒度（UDP hub 已承载 uTP/DHT 分流，ASSOCIATE 复用仍遗留）；UDP tracker 经 socks5 域名本地解析；demo 镜像漂移两处；边界 piece 未选中前缀调度语义；QA fixture 可执行化（本轮新判据「先试 uTP 回退 TCP」「PEX 旗标新语义」「协议列 uTP」端到端 QA 接线归 QA 轮）；LSD 多播端到端沙箱受限；PTY verify 家族沿袭失败（不修）；4 config 键未收录授权模板（bt.super_seeding/anonymous_mode/upnp/natpmp）；引擎编排层下沉 libtorrent（需先解耦 EngineShared/sidecar/testenv）。
- pyte/torf 依赖脚本需 pip install；cargo 经 `$HOME/.cargo/bin`；盘 89%（complete 清 target）。
- **工具显示伪影纪律（沿袭）**：bash 通道回显吞 `[m` 形态序列——文件内容核对必须 Read/python 布尔断言。
- **rm -rf 纪律（沿袭）**：rm -rf 自己 cwd 会杀死后续命令 spawn（testing.md 条目）。
- **bash 管道输出丢行（沿袭）**：测试输出重定向日志文件后读取。
- 本轮无 blocked 事项。

### 实现定义值登记
- 本轮无新 D 值（规格三层未动——代码先行授权）；行为面以代码与测试为锚：
  - uTP 锚点：`libtorrent/src/utp.rs`（UtpCore/ledbat_adjust/DelayWindow/encode_packet/decode_packet/seq_lt）+ `libtorrent/src/utp_hub.rs`（UtpHub::start/connect/dispatch/UtpStream）。
  - 引擎锚点：`src/bt/engine/trackpool.rs`（spawn_outgoing_peer uTP-first 分支、spawn_incoming_peer 泛型化）+ `src/bt/engine/mod.rs`（accepted 入站臂、PeerDial.v2、pex_eligible_port/pex_flags_of、pex_old_peers diff 臂、ConnStat.pex_recv_hist/listen_port）+ `src/engine/mod.rs`（bind_bt_udp/utp_hub/dht_fwd_tx）+ `libtorrent/src/dht.rs`（start_shared/pkt_rx）。
  - 线格式锚点：`libtorrent/src/peer.rs`（hash_req_payload/parse_hash_req 48B u32）+ `libtorrent/src/hashfetch.rs`（piece_granule u32）。
  - 测试锚点：crate `utp::tests`（24：codec/代数/ledbat/delay 窗/握手/传输/重传/乱序/FIN/RST/超时/keepalive/窗口/随机丢失全双工）+ `utp_hub::tests`（2：双 hub 环回双向/1MiB 流）；bin `engine_utp_pex_dial_download_e2e`/`engine_utp_inbound_handshake_e2e`（=1608，live 镜像 1170）；`engine_rasterbar_live_v2only_interop`（#[ignore]，live 互操作）。

## 二、当前产出情况

### 本会话产物清单
1. `project/ezr/libtorrent/src/utp.rs`：BEP-29 协议核（新文件，24 测）。
2. `project/ezr/libtorrent/src/utp_hub.rs`：tokio hub/流适配（新文件，2 测）。
3. `project/ezr/libtorrent/src/{peer.rs,hashfetch.rs,model.rs,dht.rs,webrtc.rs}`：hash 消息 48B u32 编解码、piece_granule u32、PeerTransport::Utp/PeerTransports.utp、DhtService start_shared、测试同步。
4. `project/ezr/src/engine/{mod.rs,supervisor/mod.rs}`：EngineShared bt_udp_std/utp_hub()/dht_fwd_tx、bind_bt_udp、构造点 5 处同步。
5. `project/ezr/src/bt/engine/{mod.rs,conn.rs,trackpool.rs,peerwire.rs,pieceio.rs}`：uTP 出入站接线、PeerDial.v2、PEX 发送侧 diff 重写/接收臂重写、listen_port/pex_recv_hist、协议列 uTP、hash 消息臂同步。
6. `project/ezr/src/{model/config.rs,app/bt_dialog.rs,property_tests.rs}`：PeerTransports utp 键三处同步。
7. `project/harness/rasterbar_seeder.py`：rasterbar live 建种脚本（新）。
8. `project/notes/architecture.md` +6 条、`project/notes/testing.md` +6 条、`project/notes/INDEX.md` 轮五条目。
9. `project/handoff.md`：本文件。
10. 调试探针（live-*/read-err/hashdrive/conn-connected/dial/engine-pex-in/utp-dispatch/utp-accept）已全部移除净库（fmt/clippy 复验）。

### 验证证据
| 验证项 | 结果 | 命令/方法（cwd = swarm-ezr2/project/ezr，可复现） |
|---|---|---|
| ezr 全量测试 | **PASS 1608P/0F/1I（218s；1I=live 互操作沿袭 #[ignore]）** | `cd project/ezr && CARGO_INCREMENTAL=0 cargo test --bin ezr > log 2>&1; tail log` |
| 集成测试目标 | **PASS 合计 2852P/0F/1I**（bin 1608 + fixture 46 + mktorrent 1 + proxy 24 + hardening_g_live 1170 + main 2 + proxy-bin 1；live 1168→1170 = 本轮 2 件随模块包含镜像） | `CARGO_INCREMENTAL=0 cargo test --tests` |
| libtorrent 全量测试 | **PASS 295P/0F/3I（6.3s；3I=live 网络三件套沿袭 #[ignore]）** | `cd project/ezr && CARGO_INCREMENTAL=0 cargo test -p libtorrent --lib` |
| clippy --all-targets（workspace） | **PASS 0 警告 0 错误** | `cd project/ezr && cargo clippy --all-targets` |
| cargo fmt | **PASS CLEAN** | `cd project/ezr && cargo fmt --all -- --check` |
| uTP 出站全链 e2e | **PASS**：peer A 经 BEP-10 PEX 引入 uTP seeder（added.f 0x04）→ 候选 supports_utp → **先试 uTP** → BT 握手 → 全量下载 → BtDone → 产物逐字节一致 → 协议列「uTP」 | `cargo test --bin ezr engine_utp_pex_dial -- --nocapture` |
| uTP 入站 e2e | **PASS**：外部 uTP 拨入引擎共享 UDP 口 → 引擎认领 → BT 握手双向完成 → 协议列 uTP 入站行 | `cargo test --bin ezr engine_utp_inbound -- --nocapture` |
| crate uTP 单测 | **PASS 26P**：codec/扩展链/序号代数/LEDBAT 4 态/delay 基线窗/握手/重复 SYN/有序传输/重传恢复/乱序重排/FIN 双向/RESET/SYN 超时/数据超时收缩/idle/keepalive/窗口/随机丢失 20% 全双工 96KiB 逐字节一致 + hub 环回双向/1MiB 流 | `cargo test -p libtorrent --lib utp` |
| **真实 rasterbar 互操作（live）** | **PASS（0.65s）**：python rasterbar 2.1.3 建种 v2-only → SeedPeers 直喂 → v2 截断 hash 拨号握手 → BEP-52 hash fetch（48B 请求 → 128B×4 层回包）→ 层就绪 → 下载 → merkle 校验 → **产物逐字节一致** | `cargo test --bin ezr engine_rasterbar_live -- --ignored --nocapture`（需 pip libtorrent） |
| 裸 socket 探针（调试期取证，已拆） | hash request 42B → 对端断连（格式拒收）；48B → id=22 回 177B（root/base/index/count/proof 逐字节核对） | 过程实录见 notes/testing.md 轮五 |

### 对账口径
- **测试账目迁移**：上轮基线 ezr 1606P + crate 269P + 集成 2848P；本轮 ezr 1608P（+2 = uTP 出站 e2e + 入站 e2e）+ crate 295P（+26 = utp.rs 24 + utp_hub.rs 2）+ 集成合计 2852P（bin/live 镜像 +4）——净增 30 件全部与锚点对应；轮四既有测试除两处改写（pex_first_full 加 p 声明臂、hash_request_codec 金样 42→48）外零改动、零删除。
- **行为面 = 操作者 chat 授权轴**：「继续移植，代码先行，spec 后补，并解决遗留问题」→ phase-04 BEP-29 条款落地 + PEX/hash 线格式 RC_2_1 对齐 + 遗留四项销项（互操作未实测、holepunch uTP 偏差、pex_pending_add 不积队、v2 旗标随 hello 快照）；规格三层（mission/phase/features/qa 文档）本轮零改动，APS dry-check 无义务——**spec 后补债已在遗留受限项逐项登记**。
- **版本链**：libtorrent v0.1.0 不变（crate 版本号未 bump，功能增量以测试锚为准）；ezr v0.1.0 不变；文档版本链本轮不动。
- **协议权威**：uTP 常量/语义以 RC_2_1 utp_stream.cpp + settings_pack.cpp 逐文件核证（ANCHORS-utp-pex.md 清单）；hash 消息线宽与 v2 归属以 **live rasterbar 2.1.3 实测 + 裸探针字节级取证**为锚（BEP-52 文本与生态实现冲突时以实现为准，已登记 spec 债）。

### 待办与待批（未决项）
- 无 blocked。移交建议如下，另「遗留受限项」各条为已登记非阻塞项（CHAT 已同步详述）。

### 移交建议
- **six-pack/specifier（优先建议）**：spec 后补债收口——phase-04 建档（FR-04/D 值，本轮 uTP 全链 + 协议列 uTP 落格）+ features/qa 修订面（PEX 旗标新语义翻转 qa/15、hash 消息 48B 翻转 qa/16 相关断言、PeerTransports utp 键与授权模板裁量——默认值是否加 utp 由操作者裁决）。
- 其后可选 **six-pack/coder（可续）**：uTP 深化（MTU 探测、selack/timestamp 扩展发送、RTT 平滑 RTO）；socks5 UDP ASSOCIATE 复用 + UDP tracker 域名代理解析（沿袭）；引擎编排层下沉 libtorrent；真实 qBt 进程级 UI fixture（QA 裁量）。
- 或 **six-pack/QA**（本轮新判据接线：先试 uTP 回退 TCP、PEX 新旗标、协议列 uTP、hash 消息线宽）；或 cleaner/architect/hardender 常规加固链。

By coder.
