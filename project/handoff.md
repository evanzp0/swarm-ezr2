# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/coder（20261218 第二轮：libtorrent v2.1.x 余量移植轮——BEP-52 v2/hybrid 全链 + ut_holepunch + super-seeding + NAT-PMP/UPnP 端口映射 + 匿名模式，libtorrent crate v0.1.0（0.1→234P）/ mission v1.78 不变 / 规格三层不动）**
> 路径：specifier（20261217 锁值同步）✓ → coder（20261218 crate 化轮）✓ → **coder（本轮，20261218 余量移植轮）**
> 会话：six-pack-coder-20261218-2（上游交接 = handoff.md 20261218 crate 化轮移交建议「libtorrent v2.1.x 余量移植」+ 操作者 chat 指令「继续移植」；ezr 不需要兼容旧版本沿袭）
> 环境：nightly 1.102.0-nightly（rust-toolchain.toml 钉）；cargo 须 `$HOME/.cargo/bin` PATH 注入（新 shell 先 export）；全量测试 `CARGO_INCREMENTAL=0 cargo test --bin ezr` ≈215s + `cargo test -p libtorrent --lib` ≈6.3s；沙箱盘 9.9G 余 5.7G（bin/swarm complete 自动清 target/）。PTY 探针 pyte/torf 沿袭。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 MDM 移植 + BT 引擎 + TUI）。需求权威 = `mission.md`（v1.78）+ `mission/phase-01.md` + `phase-02.md`（v1.28）+ `phase-03.md`（v1.4）+ `phase-04.md` + `phase-05.md`；ezr 不做旧版本兼容（操作者钦定沿袭）。
- ezr-demo：仓内 TUI 界面演示原型（镜像参照物）。本轮零改动。
- 前轮链条：specifier（20261217）✓ → coder（20261218 crate 化轮：libtorrent crate v0.1.0 新建 + 代理策略四级 + PieceMap 布局错位修复）✓ → **coder（本轮：余量移植轮）**。更早历史链见历轮归档。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| 历轮至 20261218 第一轮 | phase-01/02/05 规格三层 + 产品端全量实现 + MDM 引擎 + 加固测试族 + FR-03 全量 + 磁力/DHT/PEX/LSD/BEP-10 十四轮修复 + 锁值 D135–D150 + libtorrent crate v0.1.0（16 模块）+ 代理策略四级落地 + PieceMap 布局错位修复 | 已交付（历轮 handoff 归档） | 全量 1584P（ezr）+ 171P（libtorrent）（上轮基线） |
| **coder（本轮，20261218 余量移植轮）** | **①BEP-52 v2/hybrid 全链**：merkle.rs（SHA-256 叶/fold/zero_subtree/MerkleFile 校验/build_layer，11 测试）+ metainfo v2 解析（meta version/file tree/pieces root/piece layers/infohash v2/路径口径/双格式一致性校验/piece length 2 的幂校验/新版本拒绝）+ V2Verify（流片/自有片双形态校验）+ PieceMap::new_v2 间隙布局 + pieceio verify 分派（V1 sha1/V2 merkle/Hybrid 双验）+ hash request/hashes/hash reject 编解码（42B 定长头）+ reserved v2 位（r[7] 0x08）+ PieceMap::for_meta 接线；**②ut_holepunch（BEP-55）**：holepunch.rs 定长二进制编解码（8 测试）+ 引擎 holepunch_relay（rendezvous 中继/connect 拨号臂）+ m 字典广播（LOCAL_UT_HOLEPUNCH_ID=4）；**③super-seeding**：superseed.rs 纯算法（7 测试）+ 引擎 announce 臂（HaveAll 抑制换 Have(分配片)）+ request 闸门臂（非分配片=证据换片+reject+不上传）+ conn 关闭释放 + 2 引擎测试；**④NAT-PMP（RFC 6886）**：natpmp.rs（编解码/重试窗/gateway 探测，8 测试）+ 引擎 nat::spawn 会话级映射（lifetime/2 续约）；**⑤UPnP**：upnp.rs（SSDP M-SEARCH 可注入目标/设备 XML 服务扫描命名空间容忍/controlURL 解析/SOAP Add+DeletePortMapping/fault 透传，13 测试含假路由器端到端）；**⑥匿名模式**：tun.anonymous 强制点（DHT/PEX/LSD/UPnP/NAT-PMP 全禁 + ext 握手 v 字段抑制，引擎/metasession 双侧）+ 4 新 config 键（bt.super_seeding/anonymous_mode/upnp/natpmp 默认全 false）+ nat::spawn 会话任务（Toast 通报） | 已交付 | 见下验证证据 |

### 遗留受限项（当前有效）
- **BEP-52 余量（登记，授权移植按「其他继续移植」推进的未完成面）**：hash request/hashes 消息已具备编解码与 HashRequest→HashReject 回应（诚实声明不服务），但**尚未实现发起侧 hash-request 流程**（v2 endgame 从 peer 拉取未持有 piece 的哈希证明）与基于 hash request 的元数据缺失恢复；v2-only **磁力**（urn:btmh）解析未接（magnet.rs 仍仅 btih；v2-only .torrent 文件全支持）；mktorrent 未产出 v2/hybrid 种子（建种工具面）。
- **v2-only 磁力任务验证受限（本轮登记）**：metasession 元数据到达仅有 info dict（piece layers 在根字典随 metadata 之外），from_info_bytes 宽松模式（无 layers → v2_verify=None）下 v2-only 任务无可验哈希 → 下载会停滞；hybrid 磁力任务沿 v1 网格正常。v2-only 磁力下载需 hash-request 流程补齐，归后续轮。
- **BEP-52 升级连接（reserved 0x08 位）已支持声明与探测（with_v2_support/supports_v2），握手 infohash 升级协商（连接发起后对端回 v2 infohash 重连）未接线**（登记优化口）。
- **ut_holepunch Connect 以 TCP 直连发起（BEP-55 原文为 uTP）**——本实现无 uTP（未在授权移植清单），偏差登记； rendezvous 发起侧（主动挑选 relay 发起 rendezvous 的编排策略）未接线，本轮实现 relay/connect 接收面。
- **匿名模式口径（本轮登记）**：tracker HTTP announce 本就不发 key/ipv4/ipv6 参数与 User-Agent（reqwest 默认无 UA）——libtorrent「匿名模式省略 UA/key/ipv」在本实现为结构性满足；私有 torrent 例外（保留 UA）在本实现无 UA 可保留，行为一致。UDP tracker announce 无可抑制身份字段。
- **4 新 config 键未收录授权模板**（bt.super_seeding/bt.anonymous_mode/bt.upnp/bt.natpmp 默认 false，config 文件手工可配、非法值拒绝启动）；模板行数契约 211 行未动——模板修订归 specifier 轮。
- 上轮遗留沿袭：BT 引擎编排层仍在 ezr（下沉需先解耦 sidecar/testenv）；socks5 UDP ASSOCIATE 每轮新建连接粒度；UDP tracker 经 socks5 域名本地解析；demo 镜像漂移两处；边界 piece 未选中前缀调度语义；QA fixture 可执行化（本轮新判据「v2 hybrid 双验」「super-seed 闸门」「holepunch 中继」「匿名 v 抑制」的端到端 QA 接线归 QA 轮）；LSD 多播端到端沙箱受限；PTY verify 家族沿袭失败（不修）；live 三件套 #[ignore]。
- pyte/torf 依赖脚本需 pip install；cargo 经 `$HOME/.cargo/bin`；磁盘 9.9G。
- **工具显示伪影纪律（沿袭）**：bash 通道回显吞 `[m` 形态序列——文件内容核对必须 Read/python 布尔断言。
- 本轮无 blocked 事项。

### 实现定义值登记
- 本轮无新 D 值（规格三层未动）；行为面以代码与测试为锚：
  - BEP-52 锚点：`libtorrent/src/merkle.rs`（V2_BLOCK_LEN=16KiB、ZERO_LEAF、MerkleFile::from_parts 根重建校验）+ `libtorrent/src/metainfo.rs`（MetaVersion、V2Verify、单文件 v2 path=name / 多文件 name+树径口径、hybrid 大小序列校验）+ `libtorrent/src/pieces.rs`（PieceMap::new_v2 对齐累加、covered 排除间隙、piece_len owning 文件口径）+ `libtorrent/src/peer.rs`（hash 消息 42B 头字段序 root/base/index/length/proof、id 21/22/23）。
  - holepunch 锚点：`libtorrent/src/holepunch.rs`（LOCAL_UT_HOLEPUNCH_ID=4、错误码 1–4）+ `ezr/src/bt/engine/mod.rs holepunch_relay`（NotConnected 回退、Connect→candidates 注入）。
  - super-seed 锚点：`libtorrent/src/superseed.rs`（轮转游标选片）+ `ezr/src/bt/engine/mod.rs` announce 臂 + `ezr/src/bt/engine/peerwire.rs` request 闸门臂。
  - 端口映射锚点：`libtorrent/src/natpmp.rs`（NATPMP_PORT=53571、请求 10B/响应 16B、重试 250ms×5）+ `libtorrent/src/upnp.rs`（SSDP_ADDR 239.255.255.250:1900、UPNP_LEASE/NATPMP_LIFETIME=7200s）+ `ezr/src/engine/nat.rs`（会话级任务、Toast 通报）。
  - 匿名/配置锚点：`libtorrent/src/tunables.rs`（super_seeding/anonymous/use_upnp/use_natpmp 默认 false）+ `ezr/src/model/config.rs`（bt.super_seeding 等四键，bool_val 拒绝启动口径）+ `ezr/src/engine/mod.rs`（BtTunables 构建处匿名同与门 + EngineHandle::start DHT/LSD/nat 门）。
  - 测试锚点：crate merkle 11 + metainfo v2 10 + pieces v2 6 + peer hash/anonymous 4 + holepunch 8 + superseed 7 + natpmp 8 + upnp 13（含 SSDP 假设备/SOAP 假路由器端到端）+ metasession Ready Box 化既有 171 随迁；ezr superseed 2 + config 键 1。

## 二、当前产出情况

### 本会话产物清单
1. `project/ezr/libtorrent/src/merkle.rs`（新增）：BEP-52 merkle 原语 + MerkleFile（from_parts 根重建校验/verify_piece/piece_node_hash）+ build_layer，11 测试。
2. `project/ezr/libtorrent/src/metainfo.rs`（重写扩展）：MetaVersion/V2Verify/V2TreeFile/walk_file_tree/parse_piece_layers + TorrentMeta v2 字段（meta_version/infohash_v2/v2_files/piece_layers/v2_verify）+ verify_piece 三态分派 + hybrid 一致性校验，v2 测试 10 件。
3. `project/ezr/libtorrent/src/pieces.rs`：new_v2（对齐累加）/for_meta/is_v2/piece_len v2 分派 + covered_pieces_of_v2（model.rs）+ v2 测试 6 件。
4. `project/ezr/libtorrent/src/peer.rs`：PeerMsg::HashRequest/Hashes/HashReject（id 21/22/23）+ 编解码 + with_v2_support/supports_v2 + ext_handshake_payload anonymous 参数（v 字段抑制）+ 测试 4 件。
5. `project/ezr/libtorrent/src/holepunch.rs`（新增）：BEP-55 编解码 + HolepunchError 四错误码，8 测试。
6. `project/ezr/libtorrent/src/superseed.rs`（新增）：SuperSeedState（assign/assigned_of/release/allowed），7 测试。
7. `project/ezr/libtorrent/src/natpmp.rs`（新增）：RFC 6886 编解码/重试窗/detect_gateway，8 测试。
8. `project/ezr/libtorrent/src/upnp.rs`（新增）：SSDP/设备 XML/SOAP/fault/resolve_control_url/local_ip_for/discover_wan_services，13 测试（含假 SSDP 设备与假路由器 SOAP 端到端）。
9. `project/ezr/libtorrent/src/tunables.rs`：BtTunables 新增 super_seeding/anonymous/use_upnp/use_natpmp + DEFAULT_UPNP_LEASE_SECS/DEFAULT_NATPMP_LIFETIME_SECS（7200s）。
10. `project/ezr/libtorrent/src/metasession.rs`：MetaEvent::Ready(Box<TorrentMeta>)（体积差 lint）+ ext 握手 anonymous 传递（pull_from_peer 增参）。
11. `project/ezr/src/bt/engine/pieceio.rs`：verify_piece 改 meta.verify_piece 分派（v1/v2/hybrid）。
12. `project/ezr/src/bt/engine/mod.rs`：PieceMap::for_meta 两处 + superseed 状态（announce 臂/Closed 释放/handle_peer_msg 增参）+ holepunch_relay（rendezvous 中继/connect 拨号）+ ext 握手 ut_holepunch 广播 + anonymous 参数。
13. `project/ezr/src/bt/engine/peerwire.rs`：handle_peer_msg 增 superseed 参数 + request 闸门臂 + Extended 臂 holepunch 解析 + HashRequest→HashReject/Hashes·HashReject 忽略臂 + PeerMsgOutcome.holepunch + 测试 2 件。
14. `project/ezr/src/engine/nat.rs`（新增）：会话级端口映射任务（UPnP 发现→映射→一次成功即止 + NAT-PMP lifetime/2 续约，Toast 通报）。
15. `project/ezr/src/engine/mod.rs`：BtTunables 构建处匿名同与门（use_dht/use_pex/use_lsd/use_upnp/use_natpmp）+ EngineHandle::start DHT/LSD 匿名门 + nat::spawn 接线。
16. `project/ezr/src/engine/supervisor/mod.rs` + `src/app/bt_dialog.rs`：BtTunables 初始化器补四字段（bt_dialog 经 cfg 读键）。
17. `project/ezr/src/model/config.rs`：四新键（struct/Raw/parse/Default）+ 测试 1 件（默认值/解析/非法拒绝）；AUTHORIZED_TEMPLATE 未动（211 行契约保持）。
18. `project/ezr/src/bt/mod.rs`：门面再导出 holepunch/natpmp/superseed（merkle/upnp 经 libtorrent:: 直用）。
19. `project/notes/architecture.md` +5 条、`project/notes/testing.md` +4 条、`project/notes/INDEX.md` 本轮条目。
20. `project/handoff.md`：本文件。

### 验证证据
| 验证项 | 结果 | 命令/方法（cwd = swarm-ezr2/project/ezr，可复现） |
|---|---|---|
| ezr 全量测试 | **PASS 1587P/0F（214.6s）** | `cd project/ezr && CARGO_INCREMENTAL=0 cargo test --bin ezr` |
| 集成测试目标 | **PASS 46+9+24+1149+2+1 = 1231P/0F** | `CARGO_INCREMENTAL=0 cargo test --tests` |
| libtorrent 全量测试 | **PASS 234P/0F/3I（6.3s；3I=live 网络三件套沿袭 #[ignore]）** | `cd project/ezr && CARGO_INCREMENTAL=0 cargo test -p libtorrent --lib` |
| clippy --all-targets（workspace） | **PASS 0 警告 0 错误** | `cd project/ezr && cargo clippy --all-targets` |
| cargo fmt | **PASS CLEAN** | `cd project/ezr && cargo fmt --all` |
| 全部 bin 编译 | **PASS** | `cd project/ezr && cargo check --bins` |
| v2 校验闭环锚 | build→from_parts→逐 piece verify + 篡改拒绝 + 小文件/零叶填充/64K-128K piece 层各形态全绿 | `cargo test -p libtorrent --lib merkle` + `cargo test -p libtorrent --lib metainfo` |
| hybrid 双验锚 | 同一 buf sha1 全长 + v2 overlap 提取双绿 | `cargo test -p libtorrent --lib hybrid` |
| super-seed 行为锚 | 未分配片 reject+Have(next)+cum_up 0；分配片正常服务；无状态正常服务 | `cargo test --bin ezr superseed` |
| holepunch/匿名锚 | BEP-55 定长编解码 round-trip + ext 握手匿名 v 抑制 | `cargo test -p libtorrent --lib holepunch` + `cargo test -p libtorrent --lib ext_handshake_omits` |
| 端口映射锚 | NAT-PMP 逐字节 + 假 SSDP 设备发现 + 假路由器 SOAP add/delete + fault 718 透传 | `cargo test -p libtorrent --lib natpmp` + `cargo test -p libtorrent --lib upnp` |
| RAG 索引 | 产出写入后增量刷新（251 文件/2675 分块） | `bin/rag/rag index project --types md,rs,py,toml,yaml` |

### 对账口径
- **测试账目迁移**：上轮基线 1584P（ezr）+ 171P（libtorrent）= 1755；本轮 1587P（ezr，+3 = superseed 2 + config 1）+ 234P（libtorrent，+63 = merkle 11 + metainfo v2 10 + pieces v2 6 + peer 4 + holepunch 8 + superseed 7 + natpmp 8 + upnp 13 − 既有重分类 4）= 2821；集成目标 1231P（46+9+24+1149+2+1，本轮零改动随迁全绿）。净增 67 件，全部与上表锚点对应。
- **行为面 = 操作者 chat 授权轴**：「继续移植」→ handoff 20261218 第一轮移交建议之 libtorrent v2.1.x 余量清单五项（BEP-52 v2 hybrid / super-seeding / ut_holepunch / NAT-PMP·UPnP / 匿名模式）。规格三层（mission/phase/features/qa 文档）本轮零改动，APS dry-check 无义务。
- **版本链**：libtorrent v0.1.0 不变（crate 版本号未 bump，功能增量以测试锚为准）；ezr v0.1.0 不变；文档版本链本轮不动。

### 待办与待批（未决项）
- 无 blocked。移交建议如下，另「遗留受限项」各条为已登记非阻塞项（CHAT 已同步详述）。

### 移交建议
- **six-pack/coder（可续）**：BEP-52 发起侧 hash-request 流程 + v2-only 磁力（urn:btmh）解析 + mktorrent v2/hybrid 建种；或引擎编排层下沉 libtorrent（先解耦 sidecar/testenv）；或握手 infohash 升级协商接线。
- 其后可选：**six-pack/specifier**（模板修订轮：4 新 config 键收录授权模板 + v2 行为面 FR/D 值固化），或 **six-pack/QA**（本轮新判据端到端接线），或 cleaner/architect/hardender 常规加固链。

By coder.
