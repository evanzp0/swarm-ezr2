# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/coder（20261219 第三轮：libtorrent v2.1.x 余量移植轮二——BEP-52 发起侧 hash-request 全链 + v2-only 磁力（urn:btmh）+ mktorrent v2/hybrid 建种，libtorrent crate v0.1.0（0.1→262P）/ mission v1.78 不变 / 规格三层不动）**
> 路径：specifier（20261217 锁值同步）✓ → coder（20261218 crate 化轮）✓ → coder（20261218 余量移植轮）✓ → **coder（本轮，20261219 余量移植轮二）**
> 会话：six-pack-coder-20261219（上游交接 = handoff.md 20261218 余量移植轮移交建议「BEP-52 发起侧 hash-request 流程 + v2-only 磁力（urn:btmh）解析 + mktorrent v2/hybrid 建种」+ 操作者 chat 指令「继续移植」；ezr 不需要兼容旧版本沿袭）
> 环境：nightly 1.102.0-nightly（rust-toolchain.toml 钉）；cargo 须 `$HOME/.cargo/bin` PATH 注入；全量测试 `CARGO_INCREMENTAL=0 cargo test --bin ezr` ≈215s + `cargo test -p libtorrent --lib` ≈6.3s + 集成目标 ≈155s；沙箱盘 9.9G 余 2.6G（bin/swarm complete 自动清 target/）。BEP-52/53 语义经 bittorrent.org 原文核对（piece layers 互操作口径 / hash request 对齐约束 / 截断 sha256 标识 / btmh multihash 前缀 1220）。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 MDM 移植 + BT 引擎 + TUI）。需求权威 = `mission.md`（v1.78）+ `mission/phase-01.md` + `phase-02.md`（v1.28）+ `phase-03.md`（v1.4）+ `phase-04.md` + `phase-05.md`；ezr 不做旧版本兼容（操作者钦定沿袭）。
- ezr-demo：仓内 TUI 界面演示原型（镜像参照物）。本轮零改动。
- 前轮链条：specifier（20261217）✓ → coder（20261218 crate 化轮）✓ → coder（20261218 余量移植轮：BEP-52 v2/hybrid 全链 + ut_holepunch + super-seeding + NAT-PMP/UPnP + 匿名模式）✓ → **coder（本轮：余量移植轮二）**。更早历史链见历轮归档。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| 历轮至 20261218 第二轮 | phase-01/02/05 规格三层 + 产品端全量实现 + MDM 引擎 + 加固测试族 + FR-03 全量 + 磁力/DHT/PEX/LSD/BEP-10 十四轮修复 + 锁值 D135–D150 + libtorrent crate v0.1.0（16 模块）+ 代理策略四级 + BEP-52 v2/hybrid 全链 + ut_holepunch + super-seeding + NAT-PMP/UPnP + 匿名模式 | 已交付（历轮 handoff 归档） | 1587P（ezr）+ 234P（libtorrent）+ 集成 1231P（上轮基线） |
| **coder（本轮，20261219 余量移植轮二）** | **①BEP-52 发起侧 hash-request 全链**：hashfetch.rs（对齐 chunk 规划：index 多重 length、length 幂 2∈[2,512]、LayerSink 分块收填/整层 MerkleFile 根重建校验/停滞重置，8 测试）+ 引擎 HashFetch 状态机（1-piece 根本地合成、多 piece 根经 v2 连接发起、HashReject 换连接、10s 超时重发、三发停滞 sink 重置、整层校验回填 piece_layers → V2Verify 重建 → Toast 通报）+ PieceOrderCache.suspended 单点门控（v2-only 哈希就绪前零请求；hybrid 不门控沿 v1 网格）+ peerwire 应答臂升级（piece_layers 在场按 base==granule/proof==0/index 界内切片回 Hashes；缺席/bad base/带 proof 回 HashReject 沿袭）+ ConnStat/PeerIn::Connected v2 位（握手 reserved 0x08 探测）；**②v2-only 磁力（urn:btmh:1220）**：magnet.rs btv2 字段（64hex 解析/大小写归一/非法臂/多 xt 首个胜出 D121③ 沿袭/bare 64hex 预填，5 测试）+ MetaSessionSpec.btv2 + digest_matches 版本分派（sha256 全量+截断双对账，会话主环与 pull_from_peer 双侧）+ **infohash 按版本取值修正（V2 = sha256 截断 20B；此前恒 sha1 = v2-only 握手/announce/DHT 标识即错，swarm 恒空的另一半根因）** + V2Verify 缺条目合成（≤1 piece 文件 layer=[root]，BEP-52 互操作口径——qBt/rasterbar 产物单 piece 文件不写条目）+ TorrentMeta.v2_tree_files 树根保留（hash fetch 发起依据）；**③mktorrent v2/hybrid 建种**：mktorrent.rs（树序 = bencode 字典序、v1 files path 不含 name 首段 BEP-3 修正、hybrid pad 对齐含零长文件前补、piece layers 仅 >piece 文件、private/announce-list、parse 回读校验，10 测试）+ ezr-mktorrent bin `--version v1\|v2\|hybrid`（默认 v1 行为不变） | 已交付 | 见下验证证据 |

### 遗留受限项（当前有效）
- **hash fetch 无实网端到端验证（本轮登记）**：发起/应答/校验闭环由 crate 单测（LayerSink 全形态）+ 引擎状态机测试（init/feed/拒绝/停滞）+ 应答臂测试覆盖；真实 v2 swarm（qBt/rasterbar 对端）的整层拉取未实测——沙箱无 v2 seeder fixture。协议语义经 BEP-52 原文核对。
- **stalled/伪造层不拉黑（本轮口径）**：三发无响应或层校验失败仅断开连接 + sink 重置换连接，不计入 blacklist（对端可能只是不支持 hash request）；重复恶意对端靠握手/请求层既有封禁路径。
- **v2-only 任务重启 recheck_all 窗口（本轮登记）**：v2-only 重启且声明有进度时，recheck 路径在哈希层就绪前盘验必败 → sidecar 重建为空（重下；哈希就绪后恢复采信）。hybrid 重启不受影响（sha1 盘验先行）。下载态重启走 sidecar 快路径无此窗口。
- **BEP-52 升级连接（握手 infohash 升级协商）仍未接线**（沿袭登记）：reserved 0x08 本轮已声明探测（ConnStat.v2），回应臂/对端回 v2 infohash 升级重连未做——hybrid 双 swarm 完整融合归后续轮。
- 上轮遗留沿袭：ut_holepunch Connect TCP 直连偏差（BEP-55 原文 uTP）；rendezvous 发起侧未接线；BT 引擎编排层在 ezr（下沉需先解耦 sidecar/testenv）；socks5 UDP ASSOCIATE 每轮新建连接粒度；UDP tracker 经 socks5 域名本地解析；demo 镜像漂移两处；边界 piece 未选中前缀调度语义；QA fixture 可执行化（本轮新判据「hash fetch 闭环」「btmh 磁力建任务」「mktorrent 建种」端到端 QA 接线归 QA 轮）；LSD 多播端到端沙箱受限；PTY verify 家族沿袭失败（不修）；live 三件套 #[ignore]；4 config 键未收录授权模板（bt.super_seeding/anonymous_mode/upnp/natpmp，模板修订归 specifier 轮）。
- pyte/torf 依赖脚本需 pip install（本轮未用 PTY 探针）；cargo 经 `$HOME/.cargo/bin`；磁盘 9.9G。
- **工具显示伪影纪律（沿袭）**：bash 通道回显吞 `[m` 形态序列——文件内容核对必须 Read/python 布尔断言。
- **shell 工具新增纪律**：rm -rf 自己的 cwd 会杀死后续命令 spawn（本轮实测，恢复手段与判据入 testing.md）。
- 本轮无 blocked 事项。

### 实现定义值登记
- 本轮无新 D 值（规格三层未动）；行为面以代码与测试为锚：
  - hash fetch 锚点：`libtorrent/src/hashfetch.rs`（MAX_HASHES_PER_REQUEST=512、STALL_TRIES=3、piece_granule=log2(piece_len/16KiB)、plan 贪心 next_pow2(m−i).clamp(2,512)、LayerSink feed 按 index×32 偏移拼接/into_layer 根重建校验）+ `ezr/src/bt/engine/mod.rs`（HashFetch 状态机、HASH_REQ_TIMEOUT_SECS=10、FeedOutcome 四臂 Layer/Continue/BadPeer/UnknownRoot、hash_drive 连接选择/超时重发、就绪/失败 Toast）。
  - 应答/门控锚点：`ezr/src/bt/engine/peerwire.rs`（HashRequest 臂 base==granule && proof==0 && index 界内切片，否则 HashReject；PeerMsgOutcome.hashes/hash_reject）+ `ezr/src/bt/engine/conn.rs`（ConnStat.v2、PieceOrderCache.suspended）+ `ezr/src/bt/engine/pieceio.rs`（issue_requests 首行 suspended 早退）。
  - v2 磁力锚点：`libtorrent/src/magnet.rs`（MagnetLink.btv2、BTV2_HEX_LEN=64、btih=v2 截断、bare_infohash_prefill 64hex）+ `libtorrent/src/metasession.rs`（MetaSessionSpec.btv2、digest_matches、pull_from_peer 增参）+ `libtorrent/src/metainfo.rs`（V2Verify::new 缺条目合成口径、TorrentMeta.v2_tree_files、infohash 版本分派）。
  - mktorrent 锚点：`libtorrent/src/mktorrent.rs`（MktInput/MktOutput/build：树序、pad 对齐、BEP-3 path、piece layers 仅 >piece）+ `ezr/src/bin/ezr-mktorrent.rs`（--version v1|v2|hybrid，默认 v1）。
  - 测试锚点：crate hashfetch 8 + metainfo 4 + magnet 5 + metasession 1 + mktorrent 10（=28）；ezr peerwire 应答 2 + HashFetch 状态机 4 + pieceio suspended 1（=7，随模块包含在 hardening_g_live 镜像 +7）。

## 二、当前产出情况

### 本会话产物清单
1. `project/ezr/libtorrent/src/hashfetch.rs`（新增）：BEP-52 piece 层请求规划 + LayerSink 分块收填/整层校验 + piece_granule，8 测试。
2. `project/ezr/libtorrent/src/metainfo.rs`：V2Verify::new 缺条目合成 + TorrentMeta/MetaCore.v2_tree_files + infohash 版本分派（parse/from_info_bytes 双侧）+ 宽松模式可合成口径，4 新测试。
3. `project/ezr/libtorrent/src/magnet.rs`：btv2 字段 + urn:btmh:1220 解析 + bare 64hex 预填，5 新测试。
4. `project/ezr/libtorrent/src/metasession.rs`：MetaSessionSpec.btv2 + digest_matches 分派（主环/pull_from_peer 双侧）+ 增参接线，1 新测试。
5. `project/ezr/libtorrent/src/mktorrent.rs`（新增）：v1/v2/hybrid 建种核心，10 测试。
6. `project/ezr/libtorrent/src/lib.rs`：hashfetch/mktorrent 模块注册。
7. `project/ezr/src/bt/engine/mod.rs`：HashFetch 状态机 + hash_drive + Connected/Closed/Msg/tick 四臂接线 + suspended 初始化 + FeedOutcome，4 新测试。
8. `project/ezr/src/bt/engine/peerwire.rs`：HashRequest 应答臂升级 + Hashes/HashReject outcome + 握手 v2 位，2 新测试。
9. `project/ezr/src/bt/engine/conn.rs`：PeerIn::Connected.v2 + ConnStat.v2 + PieceOrderCache.suspended。
10. `project/ezr/src/bt/engine/pieceio.rs`：issue_requests suspended 门 + 1 新测试。
11. `project/ezr/src/bin/ezr-mktorrent.rs`：--version v1|v2|hybrid 接 crate 核心（默认 v1 语义保持，announce-list 全量口径保持）。
12. `project/ezr/src/app/meta.rs`：MetaSessionSpec 构造带 btv2；`src/app/keys/mod.rs`：MagnetLink 字面量补 btv2: None。
13. `project/notes/architecture.md` +5 条、`project/notes/testing.md` +3 条、`project/notes/INDEX.md` 本轮条目。
14. `project/handoff.md`：本文件。

### 验证证据
| 验证项 | 结果 | 命令/方法（cwd = swarm-ezr2/project/ezr，可复现） |
|---|---|---|
| ezr 全量测试 | **PASS 1594P/0F（214.6s）** | `cd project/ezr && CARGO_INCREMENTAL=0 cargo test --bin ezr` |
| 集成测试目标 | **PASS 46+1+24+1156+2+1 = 1230P/0F**（fixture/mktorrent/proxy/hardening_g_live/hardening_g_main/hardening_g_proxy；hardening_g_live 1149→1156 = 本轮 7 件随模块包含镜像） | `CARGO_INCREMENTAL=0 cargo test --tests` |
| libtorrent 全量测试 | **PASS 262P/0F/3I（6.26s；3I=live 网络三件套沿袭 #[ignore]）** | `cd project/ezr && CARGO_INCREMENTAL=0 cargo test -p libtorrent --lib` |
| clippy --all-targets（workspace） | **PASS 0 警告 0 错误** | `cd project/ezr && cargo clippy --all-targets` |
| cargo fmt | **PASS CLEAN** | `cd project/ezr && cargo fmt --all` |
| mktorrent bin 实跑 | **PASS**：v2（file tree+meta version+piece layers、无 v1 pieces）/hybrid（.pad+双哈希面）/v1 三形态落盘 | `target/debug/ezr-mktorrent --out x.torrent --version v2\|hybrid big.bin tiny.bin` + python 字节断言 |
| hash fetch 闭环锚 | chunk 规划对齐断言（plan(5)=[(0,8)]、plan(1025) 三块、index%length==0 全量）+ 分块收填/缺口重发/整层根重建拒绝伪造 + 引擎 init 合成 1-piece/网络取多 piece/拒绝换连接/停滞重置 | `cargo test -p libtorrent --lib hashfetch` + `cargo test --bin ezr hash` |
| 互操作锚 | 单 piece 文件无层条目 parse/from_info_bytes 双绿（BEP-52 口径）；多 piece 缺条目仍拒绝 | `cargo test -p libtorrent --lib v2_single_piece` |
| v2 磁力锚 | btmh 1220 解析/截断 btih/大小写/非法臂/多 xt 首个胜出 + digest_matches 双对账 | `cargo test -p libtorrent --lib btmh` + `--lib digest_matches` |
| 调度门锚 | suspended 零发送 ↔ 解除后 Request 恢复 | `cargo test --bin ezr suspended_order` |
| RAG 索引 | 产出写入后增量刷新（253 文件/2713 分块） | `bin/rag/rag index project --types md,rs,py,toml` |

### 对账口径
- **测试账目迁移**：上轮基线 ezr 1587P + libtorrent 234P + 集成 1231P；本轮 ezr 1594P（+7 = peerwire 应答 2 + HashFetch 4 + pieceio 1）+ libtorrent 262P（+28 = hashfetch 8 + metainfo 4 + magnet 5 + metasession 1 + mktorrent 10）+ 集成 1230P（hardening_g_live +7 随模块包含镜像；上轮 handoff 记 1231 的「9」目标按本轮实测目标名重列，差 1 为上轮口径与本轮目标拆分的记账差异，非回归——全部 0F）。净增 35 件（crate 28 + bin 7），全部与上表锚点对应。
- **行为面 = 操作者 chat 授权轴**：「继续移植」→ handoff 20261218 移交建议首选链三项（BEP-52 发起侧 hash-request + v2-only 磁力 + mktorrent v2/hybrid）；规格三层（mission/phase/features/qa 文档）本轮零改动，APS dry-check 无义务。
- **版本链**：libtorrent v0.1.0 不变（crate 版本号未 bump，功能增量以测试锚为准）；ezr v0.1.0 不变；文档版本链本轮不动。
- **协议权威**：BEP-52（hash request 字段约束/piece layers 互操作/截断 sha256）、BEP-53（btmh multihash 1220）经 bittorrent.org 原文核对，非记忆口径。

### 待办与待批（未决项）
- 无 blocked。移交建议如下，另「遗留受限项」各条为已登记非阻塞项（CHAT 已同步详述）。

### 移交建议
- **six-pack/QA**：本轮新判据端到端接线——hash fetch 闭环（假 seeder 供层 → v2-only 任务下载落盘）、btmh 磁力建任务全链（open_magnet_meta → metasession btv2 对账 → 引擎）、mktorrent 建种（bin 三形态产物可被 ezr 任务加载下载）。
- 其后可选 **six-pack/coder（可续）**：握手 infohash 升级协商接线（reserved 0x08 回应臂/升级重连，hybrid 双 swarm 融合）；v2-only 实网（qBt 对端）hash fetch 实测；holepunch rendezvous 发起侧；引擎编排层下沉 libtorrent（先解耦 sidecar/testenv）。
- 或 **six-pack/specifier**（模板修订轮：沿袭 4 config 键收录授权模板）；或 cleaner/architect/hardender 常规加固链。

By coder.
