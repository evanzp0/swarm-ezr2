# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/coder（20261219 第六轮：uTP 深化对齐 RC_2_1（SACK 收发 + sliding_average RTT 平滑 RTO + MTU 探测棘轮 + 超时 cwnd 两分支）+ socks5 UDP ASSOCIATE 复用 + UDP tracker 域名代理解析（本地 DNS 泄漏销项）——crate 310P / mission v1.78 不变 / 规格三层不动（代码先行，spec 后补债沿袭登记））**
> 路径：specifier（20261217 锁值同步）✓ → coder（20261218 crate 化轮）✓ → coder（20261218 余量移植轮）✓ → coder（20261219 余量移植轮二）✓ → coder（20261219 余量移植轮三）✓ → coder（20261219 余量移植轮四）✓ → coder（20261219 余量移植轮五）✓ → **coder（本轮，20261219 余量移植轮六）**
> 会话：six-pack-coder-20261219-6（上游交接 = project/handoff.md 轮五产物 + 操作者 chat 指令「继续移植，代码先行，spec 后补，并解决遗留问题；授权移植 qBt v5.3.1 + libtorrent v2.1.x 用 Rust」；ezr 不需要兼容旧版本沿袭）
> 环境：nightly 1.103.0-nightly（rust-toolchain.toml 钉 channel=nightly 随日漂移，开工先复核 clippy 基线 0 警告 ✓ 本轮无漂移）；cargo 须 `$HOME/.cargo/bin` PATH 注入；全量测试 ≈218s（bin）+ ≈155s（g_live）+ ≈6s（crate）；测试输出一律重定向日志文件后读取；pip libtorrent 2.1.3.0 预装在位（live 互操作可用）；盘 2.9G 余（complete 自动清 target/）；参考源 .work/tmp/refs/lt（RC_2_1 utp_stream.cpp/hpp + utp_socket_manager.cpp + sliding_average.hpp + packet_buffer.hpp），complete 随 .work 清理不入档；核心锚点已沉淀 notes。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 MDM 移植 + BT 引擎 + TUI）。需求权威 = `mission.md`（v1.78）+ `mission/phase-01.md` + `phase-02.md`（v1.28）+ `phase-03.md`（v1.4）+ `phase-04.md`（v0.1 计划登记稿——轮五已落地其 BEP-29 条款，本轮深化）+ `phase-05.md`；ezr 不做旧版本兼容（操作者钦定沿袭）。
- ezr-demo：仓内 TUI 界面演示原型（镜像参照物）。本轮零改动。
- 前轮链条：specifier（20261217）✓ → coder（20261218 crate 化轮）✓ → coder（20261218 余量移植轮）✓ → coder（20261219 轮二：BEP-52 发起侧 + v2-only 磁力 + mktorrent）✓ → coder（20261219 轮三：hybrid 融合 + sidecar 落层 + rendezvous 发起侧）✓ → coder（20261219 轮四：rendezvous 引入者择优 + 中继三守卫）✓ → coder（20261219 轮五：uTP 全链 + PEX RC_2_1 对齐 + rasterbar 互操作销项）✓ → **coder（本轮：轮六）**。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| 历轮至 20261219 第五轮 | phase-01/02/05 规格三层 + 产品端全量实现 + MDM 引擎 + 加固测试族 + libtorrent crate（16→18 模块 295P）+ BEP-52 全链 + v2-only 磁力 + mktorrent v2/hybrid + hybrid 双 swarm 融合 + sidecar 落层/恢复 + rendezvous 全链 + uTP（BEP-29）全链 + PEX 发送侧 RC_2_1 对齐 + 真实 rasterbar v2-only 互操作 e2e | 已交付（历轮 handoff 归档） | 1608P（ezr）+ 295P（crate）+ 集成 2852P（轮五基线） |
| **coder（本轮，20261219 轮六）** | **①uTP 深化（RC_2_1 utp_stream 逐锚点对齐）**：SACK 收发（utp_sack=1 扩展、位图 ack_nr+2 起 LSB-first、span=(last−first)&0xFFFF、max_sack=eff_mtu−20−2、隐式丢失候选 peer_ack+1、dup_ack_limit=3 触发快重传 cap5+尾修剪+cut_cwnd 单次、选择性 ack 移出 outbuf 计 acked_bytes 喂 do_ledbat）+ sliding_average\<i32,16\> RTT 平滑（RTO=max(500, mean+2×avg_dev)+(1<<(n−1))×1000 退避 cap 60s、SYN 相 3000、n≥7 cap、任何有效包清零计数、dead=n>resends∨(n>0∧!confirmed)）+ MTU 探测棘轮（floor 548 棘轮上=已验证尺寸/ceiling 1472 丢探测收缩/mid=(floor+ceiling)/2=初值 1010、探测条件 (cwnd>>16)>floor×3、常规包=floor、probe ack→floor 棘轮、probe-only 超时→ceiling=mtu−1 且 ignore_loss 不计重传不切 cwnd、dup-ack 前驱快重传→ceiling 收缩；DF 位未置=rasterbar TORRENT_HAS_DONT_FRAGMENT 未定义同构，登记简化）+ 超时 cwnd 两分支（idle 方向 2/3 衰减/有在飞重置 1 MSS + slow_start，round-5 超时 50% 收缩退役）；**②hub 贯通**：decode_packet_full（SACK 扩展提取）→ on_packet_ext（decode_packet/on_packet 旧入口保留兼容）；**③socks5 UDP 面两销项**：ASSOCIATE 复用（trackpool announce 循环外提通道、生命周期=每 tracker URL 任务一个、Io 错误才重建/Tracker 超时保留——round-5「每轮新建连接粒度」销项）+ UDP tracker 域名经代理解析（UdpTarget{Ip,Domain} + ATYP=3 域名帧收发、announce_udp 按 Relay→Domain 透传（代理侧解析，本地 DNS 泄漏销项）/Direct→本地解析）+ UdpChannel::send_target/Socks5UdpRelay::send_target/frame_udp_datagram_target/parse_udp_datagram_target 全套 + fake socks5 域名解析（*.invalid→127.0.0.1 模拟代理侧解析器）与连接计数器；**④自引入缺陷一修复**：帧函数重写漏推 Ip 分支 2 字节端口（帧短 2B→回包偏移 txid 全错）——金样字节断言纪律沉淀 notes；**⑤遗留勘察**：BEP-9 元数据服务侧确认已存在（轮三已实现，本轮零改动） | 已交付 | 见下验证证据 |

### 遗留受限项（当前有效）
- **spec 后补债（沿袭，归 Specifier 轮收口）**：phase-04 详述条款未建档；features/qa 未同步 uTP 全链 + PEX 旗标新语义（0x10-outgoing 退役/0x04-utp/0x80 屏蔽——qa/15 现行断言已过时）+ hash 消息 48B u32（qa/16 相关断言已过时）+ 协议列 uTP + PeerTransports utp 键模板裁量 + **本轮新增面：SACK/RTT-RTO/MTU 探测行为面（qa 无覆盖，纯 crate 测试锚）+ UDP tracker 域名代理语义**——Specifier 轮统一收口。
- **uTP 简化登记（沿袭+本轮更新）**：~~MTU 固定 1010（无探测）~~ → 本轮销项（探测棘轮落地）；DF 位未置（跨平台 dontfrag 不可移植——与 rasterbar TORRENT_HAS_DONT_FRAGMENT 未定义形态同构，探测收敛靠超时/dup-ack 路径）；选择性 ack/timestamp **解码**全支持、timestamp 头字段发送轮五已对齐；RTO 无 delay-base 校正项（delay_hist 基线仍用于 LEDBAT，不进 RTO）；uTP hub 仅 v4。
- 沿袭未动：socks5 UDP ASSOCIATE **控制 TCP 连接**无 keepalive 心跳（relay 失活靠 Io 错误重建兜底）；UDP hub 仅直连形态（socks5 下 uTP/DHT 不经代理——既有口径）；demo 镜像漂移两处（v1.77 登记）；边界 piece 未选中前缀调度语义（优化口）；QA fixture 可执行化（「先试 uTP 回退 TCP」「PEX 旗标新语义」「协议列 uTP」接线归 QA 轮）；LSD 多播端到端沙箱受限；PTY verify 家族沿袭失败（不修）；4 config 键未收录授权模板（bt.super_seeding/anonymous_mode/upnp/natpmp）；引擎编排层下沉 libtorrent（需先解耦 EngineShared/sidecar/testenv）。
- pyte/torf 依赖脚本需 pip install；cargo 经 `$HOME/.cargo/bin`；盘 2.9G 余（complete 清 target）。
- **工具显示伪影纪律（沿袭）**：bash 通道回显吞 `[m` 形态序列——文件内容核对必须 Read/python 布尔断言。
- **rm -rf 纪律（沿袭）**：rm -rf 自己 cwd 会杀死后续命令 spawn（testing.md 条目）。
- **测试输出纪律（沿袭+本轮强化）**：cargo test 编译贴 600s 工具窗（本轮两次超时转后台/被回收实录）——一律 `> log` 落盘 + 轮询 tail，禁管道下游消费器。
- 本轮无 blocked 事项。

### 实现定义值登记
- 本轮无新 D 值（规格三层未动——代码先行授权）；行为面以代码与测试为锚：
  - uTP 锚点：`libtorrent/src/utp.rs`（EXT_SACK=1/MTU_FLOOR_INIT=548/MTU_CEILING_INIT=1472、SlidingAverage、build_sack_bits/process_sack/ack_one/resend_pkt/update_mtu_limits/current_timeout_ms、flush 探测决策）+ `utp_hub.rs`（decode_packet_full→on_packet_ext）。
  - socks5 锚点：`libtorrent/src/proxy.rs`（UdpTarget/frame_udp_datagram_target/parse_udp_datagram_target/send_target）+ `libtorrent/src/tracker.rs`（announce_udp Relay→Domain 分派、udp_roundtrip 目标化、Io/Tracker 错误分层）+ `src/bt/engine/trackpool.rs`（udp_chan 循环外提 + Io 重建）。
  - 测试锚点：crate utp::tests 14 新增（sliding_average/codec/收发 SACK/隐式丢失快重传/dup 不足不重传/探测棘轮/探测超时 ceiling/前驱 dup-ack 收缩/RTO 形状/RTT 平滑）+ proxy 2 新增（domain 帧金样/ASSOCIATE 复用 conns_seen==1）+ tracker 1 新增（unresolvable.invalid 域名经代理解析 announce 全链）。

## 二、当前产出情况

### 本会话产物清单
1. `project/ezr/libtorrent/src/utp.rs`：SACK 收发 + SlidingAverage RTT 平滑 RTO + MTU 探测棘轮 + 超时 cwnd 两分支（12 新测试，2 旧测试适配新超时/cwnd 语义）。
2. `project/ezr/libtorrent/src/utp_hub.rs`：decode_packet_full 贯通（on_packet_ext 接线）。
3. `project/ezr/libtorrent/src/proxy.rs`：UdpTarget/帧函数 target 化（修 Ip 分支端口缺陷）/send_target/fake socks5 域名解析 + conns_seen（2 新测试）。
4. `project/ezr/libtorrent/src/tracker.rs`：announce_udp &chan + UdpTarget 分派 + udp_roundtrip 目标化 + Io/Tracker 错误分层（1 新测试 + 3 调用点同步）。
5. `project/ezr/src/bt/engine/trackpool.rs`：udp_chan 循环外提 ASSOCIATE 复用 + Io 错误重建 + stopped-announce &chan 同步。
6. `project/ezr/libtorrent/src/metasession.rs`：announce_udp &chan 调用点同步。
7. `project/notes/architecture.md` +5 条、`testing.md` +5 条、`environment.md` +1 节、`INDEX.md` 轮六条目。
8. `project/handoff.md`：本文件。
9. 调试探针（PROBE-fake/CLIENT-UDP/FAKE-UDP eprintln）已全部移除净库（grep 复验仅存既有 CLIENT 探针）。

### 验证证据
| 验证项 | 结果 | 命令/方法（cwd = swarm-ezr2/project/ezr，可复现） |
|---|---|---|
| cargo fmt | **PASS CLEAN** | `cargo fmt --all -- --check` |
| clippy --all-targets（workspace） | **PASS 0 警告 0 错误**（自引入 derivable_impls/manual_div_ceil 2 条已修） | `cargo clippy --all-targets` |
| libtorrent 全量测试 | **PASS 310P/0F/3I（6.3s；3I=live 网络三件套沿袭 #[ignore]）**（295→310 = utp +12、proxy +2、tracker +1） | `CARGO_INCREMENTAL=0 cargo test -p libtorrent --lib > log 2>&1` |
| ezr 全量测试 | **PASS 1608P/0F/1I（218s；1I=live 互操作沿袭 #[ignore]）**——与轮五基线精确一致，两 uTP e2e 绿 | `CARGO_INCREMENTAL=0 cargo test --bin ezr > log 2>&1; tail log` |
| 集成测试目标 | **PASS 合计 2852P/0F/1I**（bin 1608 + fixture 46 + mktorrent 1 + proxy 24 + hardening_g_live 1170 + main 2 + proxy-bin 1） | `CARGO_INCREMENTAL=0 cargo test --tests` |
| live rasterbar 互操作回归 | **PASS（0.65s）**——uTP/SACK/MTU 深化后 v2-only 全链（hash fetch→层就绪→下载→merkle→逐字节一致）不回归 | `cargo test --bin ezr engine_rasterbar_live -- --ignored --nocapture`（需 pip libtorrent） |
| SACK 行为面单测 | **PASS**：乱序接收→ST_STATE 携位图；按序无 SACK；选择性 ack 移出/计字节/进 ledbat；隐式丢失 + dup>3 → 快重传洞包 + cut_cwnd 单次 + fast_resend_seq 推进；dup≤3 不重传；位图 cap 与 close_reason/未知扩展跳读 | `cargo test -p libtorrent --lib utp::tests::sack` / `selective_ack` |
| MTU 探测面单测 | **PASS**：探测 ack→floor 棘轮 548→1010、mid→1241；probe-only 超时→ceiling=mtu−1、不计重传、不切 cwnd、仍重发；前驱 dup-ack 快重传→ceiling 收缩；小包（<floor）不置探测旗标 | `cargo test -p libtorrent --lib utp::tests::mtu` / `probe` |
| RTO 形状单测 | **PASS**：SYN 相 3000 恒定；base max(500, mean+2×dev)；退避 +1s/+2s/+4s；n≥7 与高 base 均封顶 60000；RTT 样本进滑动平均 | `cargo test -p libtorrent --lib utp::tests::rto` / `sliding_average` / `rtt_samples` |
| socks5 域名帧金样 | **PASS**：ATYP=3 + len + host + port 字节级断言 + parse 往返 + 空 host 拒绝 | `cargo test -p libtorrent --lib frame_udp_datagram_domain` |
| ASSOCIATE 复用 | **PASS**：同一通道两轮数据报全程仅 1 条 TCP 控制连接（fake conns_seen==1） | `cargo test -p libtorrent --lib udp_associate_channel_reused` |
| UDP tracker 域名代理解析 | **PASS**：`unresolvable.invalid`（本地必解析失败）经 Relay 通道 announce 全链抵达 mock tracker 并拿到 interval——证明域名在代理侧解析、本地 DNS 泄漏销项 | `cargo test -p libtorrent --lib announce_udp_via_socks5_resolves_domain` |

### 对账口径
- **测试账目迁移**：上轮基线 ezr 1608P + crate 295P + 集成 2852P；本轮 crate 310P（+15 = utp::tests 12 新增 + proxy::tests 2 新增 + tracker::tests 1 新增）+ ezr 1608P（零变化）+ 集成 2852P（零变化）——**净增 15 件全部在 libtorrent crate，产品端引擎行为面不变**（hub 参数贯通为内部接口）；轮五既有测试仅 2 处适配（syn/repeated 超时测试改 current_timeout_ms 节奏 + repeated 断言按 rasterbar 两分支重置语义改判）+ 4 处包尺寸几何适配，零删除。
- **行为面 = 操作者 chat 授权轴**：「继续移植，代码先行，spec 后补，并解决遗留问题」→ uTP 深化（轮五简化登记 MTU 项销项）+ 遗留两项销项（ASSOCIATE 复用、UDP tracker 域名本地解析）；BEP-9 服务侧勘察确认已存在不缺；规格三层（mission/phase/features/qa 文档）本轮零改动，APS dry-check 无义务——spec 后补债在遗留受限项逐项登记。
- **版本链**：libtorrent v0.1.0 不变（crate 版本号未 bump，功能增量以测试锚为准）；ezr v0.1.0 不变；文档版本链本轮不动。
- **协议权威**：uTP 深化面以 RC_2_1 utp_stream.cpp/hpp + utp_socket_manager.cpp + sliding_average.hpp + packet_buffer.hpp 逐文件核证（span()、dup_ack_limit=3、utp_sack=1、RTO 公式、update_mtu_limits、mtu_for_dest、probe 条件与 ignore_loss 全部源码级锚点）；socks5 域名帧以 RFC 1928 ATYP=3 与生态实现为锚。

### 待办与待批（未决项）
- 无 blocked。移交建议如下，另「遗留受限项」各条为已登记非阻塞项（CHAT 已同步详述）。

### 移交建议
- **six-pack/specifier（优先建议）**：spec 后补债收口——phase-04 建档（uTP 全链 + 本轮深化面落格：SACK/RTO/MTU 探测行为面、UDP tracker 域名代理语义）+ features/qa 修订面（PEX 旗标新语义翻转 qa/15、hash 消息 48B 翻转 qa/16 相关断言、PeerTransports utp 键与授权模板裁量——默认值是否加 utp 由操作者裁决）。
- 其后可选 **six-pack/coder（可续）**：uTP 再深化（delay-base 校正进 RTO、Nagle、延迟代理实测窗口调优）；socks5 UDP ASSOCIATE keepalive；引擎编排层下沉 libtorrent；边界 piece 未选中前缀调度语义。
- 或 **six-pack/QA**（新判据接线：先试 uTP 回退 TCP、PEX 新旗标、协议列 uTP、SACK/MTU 行为面端到端）；或 cleaner/architect/hardender 常规加固链。

By coder.
