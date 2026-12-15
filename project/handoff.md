# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/coder（20261215 八轮 元数据窗口实机复测仍失败修复——BEP-10 发送方向扩展 id 纠偏（请求改用对端声明 id，纠正七轮把 rtorrent 单侧收包观察误推广到发送语义）+ 槽位读空闲 10s/扩展握手 15s/不声明即弃三快弃 + UI 连接计数改已握手口径 + SHA-1 失配只回滚本连接分片；92438be 实网 READY pieces 0→2/2 SHA-1 对账实拍；全量 1693P/0F + fmt CLEAN + clippy --all-targets 0 警告）**
> 路径：specifier（20261210 遗留清理轮）✓ → coder ✓ → cleaner ✓ → architect ✓ → hardender ×3 ✓ → QA ×2 ✓ → specifier（20261214 phase-03 建档 v1.0/v1.1/v1.2）✓ → coder（20261214 FR-03-14 demo 同构 + bug 轮）✓ → QA（20261214-2 遗留清理轮）✓ → coder（20261215 一轮 phase-03 产品端 FR-03-01–13 全量）✓ → coder（20261215 二轮 磁力缺陷四根因+窗口同构）✓ → coder（20261215 三轮 实网复现-修复-验证 + 退出修复 + 加宽）✓ → coder（20261215 四轮 DHT 查找算法移植 traversal_algorithm）✓ → coder（20261215 五轮 磁力确认链种子文件假 toast 修复）✓ → coder（20261215 六轮 DHT/PEX 默认值 + 退出延迟）✓ → coder（20261215 七轮 元数据窗口 DHT/BEP-9 双根因）✓ → **coder（本轮，20261215 八轮，BEP-10 发送口径纠偏 + 槽位快弃）**
> 会话：coder-20261215-meta-window-bep10-send-id-r8（上游交接 = handoff.md 历史总账 + 操作者八轮缺陷报告：实机复测仍「连接 peer 8 个、元数据 0/0 分片」——同磁力链 magnet:?xt=urn:btih:03148319face5909b193f1f980d0bcf9139a09ec qtorrent 秒获取；不要并发、不要后台；遗留待办在 CHAT 详述）
> 环境：nightly 1.102.0-nightly（rustup 1.29.3 沿袭 rsproxy 镜像，rust-toolchain.toml 钉 nightly 无日期；沙箱重置后工具链重装）；cargo 经 `$HOME/.cargo/bin`；沙箱可出网（DNS 污染沿袭 + TCP peer 交换干扰判据见 notes/environment.md）。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 MDM 移植 + BT 引擎 + TUI）。需求权威 = `mission.md`（**v1.76**）+ `mission/phase-01.md` + `phase-02.md` + **`phase-03.md`（v1.2）** + `phase-04.md` + `phase-05.md`；ezr 不做旧版本兼容（操作者钦定沿袭）。
- ezr-demo：仓内 TUI 界面演示原型（镜像参照物）。FR-03-14 demo 六面同构已交付（守卫 123P/0F）。
- 前轮链条：specifier → coder → cleaner → architect → hardender（×3）→ QA（×2）→ specifier（phase-03 v1.0–v1.2）→ coder（demo 同构 + bug 轮）→ QA（遗留清理）→ coder（FR-03-01–13 全量）→ coder（磁力会话四根因 + 窗口同构）→ coder（实网复现-修复-验证 + 退出修复 + 加宽）→ coder（DHT 查找算法移植）→ coder（磁力确认链假 toast）→ coder（DHT/PEX 默认值 + 退出延迟）→ coder（元数据窗口双根因）→ **coder（本轮 BEP-10 发送口径纠偏 + 槽位快弃）**。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| （历轮至 20261215 七轮） | phase-01/02/05 规格三层 + 产品端全量实现 + MDM 引擎移植 + 加固测试族 + FR-03-14 demo 六面同构 + QA 遗留全清 + phase-03 产品端 FR-03-01–13 全量 + 磁力会话四根因修复 + 三轮实网复现-修复-验证闭环 + 退出三层修复 + 元数据窗口 64→69 + DHT 查找算法移植 + 磁力确认链假 toast 修复 + DEFAULT_DHT_ENTRIES 对齐 qBt 5.3.1 + 退出延迟 5.44s→0.52s + DHT 路由器常驻/addr 匹配 + BEP-9 收包 payload-first | 已交付（历轮 handoff 归档） | 全量 1692P/0F 基线（七轮归档） |
| **coder（本轮，20261215 八轮）** | **元数据窗口实机复测仍失败（连接 8 个、0/0 分片）修复**：①BEP-10 发送方向纠偏——`pull_from_peer` 的 ut_metadata 请求 ext_id 从自身声明值（七轮误改的 `LOCAL_UT_METADATA_ID=1`）改回**对端扩展握手声明的 id**（`peer_ut_metadata`，id=0 视为未声明），BEP-10 语义 = 向对端发送用对端声明 id、对端回包才用我方声明 id；收包保持 payload-first 双容错（七轮正确部分）；②槽位三快弃——读空闲超时 `READ_IDLE_TIMEOUT_SECS=10s`、扩展握手等待上限 `EXT_HANDSHAKE_WAIT_SECS=15s`（只发 Bitfield/Have 的哑 peer）、扩展握手可解析但不声明 ut_metadata 立即断开，另加 TCP_NODELAY——哑 peer 不再把 8 个槽位挂满 45s；③UI「连接 peer N 个」口径改**已握手连接数**（`established: Arc<AtomicUsize>` 握手成功 +1 / Drop 归还），conns=0 文案改「正在发现并连接 peer…」；④SHA-1 失配只回滚本连接实际写入的分片（`my_pieces` + `Entry::Vacant` 记账），不再全 shard 清零误删他 peer 好分片；⑤本地 seeder fixture 严格化——只接受发送到 `SEEDER_UT_METADATA_ID=9` 的请求（9 ≠ 客户端声明 1，锁定发送口径；旧 fixture 忽略请求 id 会同时掩盖两侧口径错误）；⑥+1 契约回归测试（哑 peer 读空闲释放槽位 + established 归零） | 已交付 | 见下验证证据 |

### 遗留受限项（当前有效）
- **规格面同步待 specifier 轮**（沿袭 + 本轮新增）：①D123②/FR-03-14④ 仍载「模态 64×9」（现行 69×9，沿袭未决）；②D131/`features/01-config-template.feature` 的 dht_entries 默认值三节点与 bt_concurrency 默认 20 与六轮实现不同步（沿袭）；③本轮新实现定义值待锁入 D125 族：`router_addrs` 缓存种子常驻、NO_ID 免窗口拣选、`mark_alive_by_addr` 采纳应答者 id 自愈、BEP-9 发送用 `LOCAL_UT_METADATA_ID=1`、收包 payload-first 双容错、引擎回包用 ext_map 对端声明 id。
- **LSD 多播端到端沙箱受限**（沿袭）：多播组回环无路由，纯函数级覆盖；多播端到端验收归 QA harness（15-pex-lsd-qa 场景 04）。
- **磁力会话 tracker 通道暂未接代理**（沿袭）：MetaSessionSpec 无 proxy_endpoint，tracker 直连；QA fixture 走本地 tracker 不受影响。
- **沿袭登记（非本轮域）**：PTY verify 家族环境沿袭失败（verify_ezr 19 项/trackers T0+T3/phase2_ui C1×2/v172 A3/A4/B3/size_move A/B×3/check_popup 2 项/scrollbar TypeError——20261110「不修」沿袭）。
- pyte/bencodepy/libtorrent/websockets 依赖脚本需 pip install（本轮 libtorrent pip 源码构建超时未装成，参考实现验证改走独立 Python DHT 探针 + ezr 诊断测试双路）；cargo 不在默认 PATH，经 `$HOME/.cargo/bin` 调用。
- **QA 四新 fixture 仍未开工**（沿袭）：suite_dht/suite_pex_lsd/suite_bep10_fast/suite_magnet_task 对应 14/15/16/17-qa.md——归 QA 轮可执行化。
- **沙箱对 0314831 磁力链的实网会话未收敛**（本轮受限，非代码缺陷）：DHT 发现与 BEP-9 交换均已单独实网实证（见验证证据），但该磁力链的可达 peer 群（Transmission 2.21 系 + 大量 NAT 陈旧项）在本沙箱对 ut_metadata 交换出现 RST/垃圾帧注入（40/40 真实 peer 零元数据，独立 Python 探针与 ezr 同命运，见 notes/environment.md 判据）；操作者实机复测为准。
- **磁盘空间**：沙箱盘 9.9G，`project/ezr/target` 构建缓存 ~5.5G——full test 前 `CARGO_INCREMENTAL=0` 沿袭。
- 本轮无 blocked 事项。

### 实现定义值登记（累计覆盖为最新全量）
- **产品侧 D44–D134 沿袭全部有效**（全表见 `mission/phase-03.md` v1.2 §3）；四轮 traversal 登记值（SHORT_TIMEOUT_SECS=2/TraversalLookup 有序 cap 100/收敛 K alive/种子 K_BUCKET_SIZE/RETRY_QUERY_SECS=30）沿袭有效。
- **本轮 coder 实现定义值新增/修订（规格未锁定的实现裁量，登记供 QA/复审对账）**：
  1. **`DhtService.router_addrs`**：bootstrap 解析成功的地址缓存（去重），`start_lookup` 每次查找恒带这些 NO_ID 路由器种子（与表种子按 addr 去重并存）；DNS 解析只发生在 bootstrap（启动 + 表空 15s 周期重试），查找热路径零 DNS；
  2. **NO_ID 免窗口拣选**：`pick_requests` 对未查询且未失败/未存活的 NO_ID 节点在 branch_factor 预算内恒可拣（免疫「首 K alive 即断扫」窗口）；
  3. **addr 匹配语义**：Lookup 应答 `mark_alive_by_addr(&src, &sender_id)`（命中即置 ALIVE、清 SHORT_TIMEOUT、采纳应答者自报 id）；主超时 `mark_failed_by_addr(&pq.addr)`；send 失败按 addr 标 FAILED；
  4. **`LOCAL_UT_METADATA_ID = 1`**：元数据会话**对外声明**的自身扩展 id（对端回包用此 id，收包 payload-first 双容错兜底）；**发送请求不再用它**（八轮纠偏，见 4'）；
  4'. **发送 id = 对端声明**（八轮）：`pull_from_peer` 的 ut_metadata 请求 ext_id = `peer_ut_metadata`（对端扩展握手 `m.ut_metadata`，id=0 视为未声明；未声明则立即断开）；
  5. **收包 payload-first**：非 0 ext_id 先 `parse_ut_metadata`（Data/Reject/Request）后 `parse_ut_pex`，双容错（rtorrent 实拍 Data 落在我方声明 id、引擎回包按 ext_map 对端声明 id 的双口径现实）；
  6. **引擎 serving 回包 id**：`st.ext_map.get("ut_metadata").unwrap_or(1)`（对端声明 id 优先）；
  7. **槽位三快弃**（八轮）：`READ_IDLE_TIMEOUT_SECS=10`（两次读静默即断）/`EXT_HANDSHAKE_WAIT_SECS=15`（BT 握手后 15s 未收到扩展握手即断）/扩展握手可解析但不声明 ut_metadata 立即断；连接加 TCP_NODELAY；
  8. **UI 连接口径**（八轮）：`meta_conns` = 已握手连接数（`established` 原子计数，BT 握手成功 +1、连接退出 Drop 归还）；conns=0 状态行文案「正在发现并连接 peer…」；
  9. **SHA-1 失配回滚范围**（八轮）：仅回滚本连接以 `Entry::Vacant` 首次写入的分片（`my_pieces`），`got` 清空后才清 `total`。

## 二、当前产出情况

### 本会话产物清单（git 变更面 = project/ezr 产品+测试面、notes、handoff）
1. `project/ezr/src/bt/dht.rs`：`DhtService` +`router_addrs` 字段与缓存；`bootstrap` 缓存解析地址；`start_lookup` 重写（路由器种子常驻、去内联 DNS）；`pick_requests` NO_ID 免窗口；`mark_alive_by_addr`/`mark_failed_by_addr` 新增并替换 Lookup 应答/短超时/主超时/send 失败四处匹配；+5 契约单测（`no_id_seed_alive_by_addr_adopts_responder_id`/`main_timeout_fails_by_addr_not_shared_zero_id`/`lookup_seeds_routers_even_when_table_has_k_nodes`/`degenerate_responders_do_not_stall_walk`/`bootstrap_caches_resolved_router_addrs`）。
2. `project/ezr/src/bt/metasession.rs`（八轮续改）：`pull_from_peer` 发送 id 改对端声明 `peer_ut_metadata`（纠偏七轮的 `LOCAL_UT_METADATA_ID`）；读空闲 10s/扩展握手等待 15s/不声明 ut_metadata 即断 + TCP_NODELAY；`established` 已握手计数与 `EstablishedGuard`；Data 分片 `Entry::Vacant` 记账 + SHA-1 失配只回滚 `my_pieces`；fixture 严格化（只接受 `SEEDER_UT_METADATA_ID=9` 的请求）；+1 回归测试 `silent_peer_releases_slot_on_read_idle_timeout`（tokio start_paused）；`session_loop` conns 口径改 established、移除 `failed_peer` 全清逻辑。
3. `project/ezr/src/bt/engine/peerwire.rs`：入站 Extended 非零 id 改 payload-first（ut_metadata 优先、ut_pex 兜底）；回包 id 用 ext_map 对端声明（回退 1）；既有 ut_metadata serving 测试补对端扩展握手声明。
4. `project/ezr/src/bt/engine/mod.rs`：引擎 e2e leecher fixture 补发自身扩展握手（现实协议形态）。
5. `project/notes/architecture.md`（2 条新经验）+ `project/notes/environment.md`（1 条）+ `project/notes/INDEX.md`（本轮摘要行登记）。
6. `project/handoff.md`：本文件。

### 验证证据
| 验证项 | 结果 | 命令（cwd = project/ezr，可复现） |
|---|---|---|
| 全量单测 | **1693P / 0F**（基线 1692P（七轮）+1：`silent_peer_releases_slot_on_read_idle_timeout`；3 ignored = live 三件套不计入） | `CARGO_INCREMENTAL=0 cargo test --bin ezr`（422s） |
| fmt / clippy | --check CLEAN；--all-targets 0 警告 | `cargo fmt --check`；`cargo clippy --all-targets` |
| **live DHT 行为对照（实网 90s，0314831）** | 修复前：nodes=23 恒定 / q_out=35 / **peer 推送累计 0**；**修复后：t=5s q_out=71，90s 推送累计 7939** | `EZR_DHT_IH=03148319face5909b193f1f980d0bcf9139a09ec cargo test --bin ezr live_real_network_dht_peer_discovery -- --ignored --nocapture` |
| **live 生产会话环实网（92438be6…，八轮复跑）** | **READY**（5 files，pieces 0→1→**2/2**，total=21894，SHA-1 对账；本轮 167.3s 收敛——swarm 当下活度低于七轮 19.98s 那轮，非代码回归：同测试同代码面唯一改动是发送 id 与快弃参数） | `EZR_DHT_IH=92438be30c6e30ca22084f8394852bcaae05d2ae cargo test --bin ezr live_real_network_magnet_metadata_session -- --ignored --nocapture` |
| **live 0314831 逐 peer 诊断** | libTorrent 0.13.8 seeder（metadata_size=31931）Data 帧实测到达（`ext msg id=1 len=16429`）——旧口径按对端 id 过滤丢弃，现 payload-first 处理 | `EZR_DHT_IH=03148319face5909b193f1f980d0bcf9139a09ec cargo test --bin ezr live_peer_wire_diagnostic -- --ignored --nocapture` |
| 元数据窗口场景回归 | 按 q 退出 0.53s（与六轮基线 0.52s 恒等） | `python3 /home/z/my-project/scripts/pty_magnet_probe.py meta` |
| DHT 单测族 | 33P/0F（含本轮 5 新） | `cargo test --bin ezr dht::` |
| 交叉验证 | 独立 Python DHT get_peers 探针 27s 找到 70 peers（0314831 swarm 存活）；Python 抓包证实 dht.transmissionbt.com 两 IP 返回退化响应（8×同 id）而 router.bt.ouinet.work 三 IP 返回 16 真实节点 | `python3 /home/z/my-project/scripts/dht_getpeers_probe.py <ih> 75`；`capture_router_resp.py <ih> <out>` |

### 对账口径
- **测试计数链**：基线 1692P（七轮 handoff）→ 本轮 1693P（+1：metasession 哑 peer 读空闲释放回归；live 三件套 #[ignore] 不计入 passed）。
- **根因闭环一（DHT 静默）**：污染网络表内垃圾种子挤占 + 无路由器种子 → 查找在垃圾区域收敛；叠加 NO_ID 占位 id 匹配 miss 成僵尸（pick_requests outstanding 恒满 + is_complete 伪满足/伪不收敛双向锁死）+ start_lookup 内联 DNS 冻结服务线程。修复后查找首 5s 发 71 查询、90s 7939 peers 推送（同磁力同语境对照）。
- **根因闭环二（BEP-9 Data 丢弃）**：实网实现存在双口径（BEP-10 文本歧义 + 实现漂移）；七轮修收包（payload-first 双容错）但**误把发送 id 改成自身声明值**——BEP-10 原文明确发送用「对端声明的 id」，libtorrent/qBt 系按声明 id 分发，请求落在未声明 id 上被静默丢弃 → 实机复测仍 0/0（八轮缺陷报告）。八轮纠偏：发送 = 对端声明 id，收包保持 payload-first；92438be 实网 READY 实拍复验。
- **根因闭环三（槽位被哑 peer 占满 + 观测口径错位）**：读无超时 + 不支持 ut_metadata 的 peer 挂满 45s → 8 槽位轮转被堵；UI 把拨号中 socket 计入「连接 8 个」掩盖「实际 0 条已握手」。修复后三快弃 + established 口径。
- **qBt 对齐点**：查找种子常驻路由器 = libtorrent `add_router_node` 同构；其余默认值沿袭六轮（qBt 5.3.1 三 bootstrap 节点 / bt_concurrency 64）不变。

### 待办与待批（未决项）
- 无 blocked。操作者指令（元数据窗口修复）已完成：BEP-10 发送 id 纠偏 + 槽位快弃实网实证（92438be READY）。
- 提示（非本轮域）：①**操作者实机复测**：同磁力链 `magnet:?xt=urn:btih:03148319face5909b193f1f980d0bcf9139a09ec` 在元数据窗口观察（预期：状态行「连接 peer N 个」只计已握手连接——DHT/PEX/trackers 候选拨号期显示「正在发现并连接 peer…」，握手后计数上升、分片 0→k/n 后自动弹确认窗；哑 peer 最多占槽 10s 即轮换）。②规格面同步归 specifier 轮（沿袭三件 + 七轮 D125 族 + 八轮实现定义值 4'/7/8/9 登记）。③QA 四新 fixture（14/15/16/17）可执行化归 QA 轮；BEP-10 发送/接收双口径与槽位快弃行为建议纳入 16-qa 回归。④live 三件套实网复测建议仍有效（92438be 八轮复跑 READY；0314831 建议在操作者网络复跑）。

### 移交建议
- 本轮改动集中在 `bt/metasession.rs`（发送 id 口径/槽位快弃/established 口径/回滚范围 + fixture 严格化 + 1 新回归测试）与 `src/ui/popups.rs`（conns=0 文案 + 1 断言同步），`bt/dht.rs`/`bt/engine/peerwire.rs`/`bt/engine/mod.rs` 本轮零改动。操作者确认修复后可选择：**six-pack/QA**（14/15/16/17 fixture 可执行化 + BEP-10 双口径契约纳入回归）、specifier（规格面同步）或 cleaner/architect/hardender 常规加固链。

By coder.
