# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/coder（20261215 九轮 无 tracker 磁力链 peer 获取量对照 qBt 差距修复——会话拨号并发 8→32 + 会话→引擎候选池显式交接（seed_peers 全链）+ PEX 发送 ext_id 两处纠偏（对端声明 id + 首条全量门控在声明之后）+ 移除 sample_infohashes 样本触发 get_peers 的 D125⑫ 违规块；92438be live 元数据会话 READY 167.3s→3.03s；全量 1701P/0F + fmt CLEAN + clippy --all-targets 0 警告）**
> 路径：specifier（20261210 遗留清理轮）✓ → coder ✓ → cleaner ✓ → architect ✓ → hardender ×3 ✓ → QA ×2 ✓ → specifier（20261214 phase-03 建档 v1.0/v1.1/v1.2）✓ → coder（20261214 FR-03-14 demo 同构 + bug 轮）✓ → QA（20261214-2 遗留清理轮）✓ → coder（20261215 一轮 phase-03 产品端 FR-03-01–13 全量）✓ → coder（20261215 二轮 磁力缺陷四根因+窗口同构）✓ → coder（20261215 三轮 实网复现-修复-验证 + 退出修复 + 加宽）✓ → coder（20261215 四轮 DHT 查找算法移植 traversal_algorithm）✓ → coder（20261215 五轮 磁力确认链种子文件假 toast 修复）✓ → coder（20261215 六轮 DHT/PEX 默认值 + 退出延迟）✓ → coder（20261215 七轮 元数据窗口 DHT/BEP-9 双根因）✓ → coder（20261215 八轮 BEP-10 发送口径纠偏 + 槽位快弃）✓ → **coder（本轮，20261215 九轮，DHT/PEX peer 获取差距对照修复）**
> 会话：coder-20261215-dht-pex-peer-gap-vs-qbittorrent-r9（上游交接 = handoff.md 历史总账 + 操作者九轮指令：相同磁力链且都没有使用 http tracker 时 qBittorrent 能获取到的 peers 远远多于 ezr——排查 DHT 与 PEX 原因并优化；不要并发、不要后台；ezr 不需要兼容旧的版本）
> 环境：nightly 1.102.0-nightly（rustup 1.29.3 经 rsproxy 镜像，rust-toolchain.toml 钉 nightly 无日期；沙箱重置后工具链重装）；cargo 经 `$HOME/.cargo/bin` + ld.lld 桥接 `~/.local/bin`；沙箱可出网（DNS 污染与 0314831 swarm TCP 干扰判据见 notes/environment.md）。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 MDM 移植 + BT 引擎 + TUI）。需求权威 = `mission.md`（**v1.76**）+ `mission/phase-01.md` + `phase-02.md` + **`phase-03.md`（v1.2）** + `phase-04.md` + `phase-05.md`；ezr 不做旧版本兼容（操作者钦定沿袭）。
- ezr-demo：仓内 TUI 界面演示原型（镜像参照物）。FR-03-14 demo 六面同构已交付（守卫 123P/0F），本轮零改动。
- 前轮链条：specifier → coder → cleaner → architect → hardender（×3）→ QA（×2）→ specifier（phase-03 v1.0–v1.2）→ coder（demo 同构 + bug 轮）→ QA（遗留清理）→ coder（FR-03-01–13 全量）→ coder（磁力会话四根因 + 窗口同构）→ coder（实网复现-修复-验证 + 退出修复 + 加宽）→ coder（DHT 查找算法移植）→ coder（磁力确认链假 toast）→ coder（DHT/PEX 默认值 + 退出延迟）→ coder（元数据窗口双根因）→ coder（BEP-10 发送口径纠偏 + 槽位快弃）→ **coder（本轮 DHT/PEX peer 获取差距对照修复）**。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| （历轮至 20261215 八轮） | phase-01/02/05 规格三层 + 产品端全量实现 + MDM 引擎移植 + 加固测试族 + FR-03-14 demo 六面同构 + QA 遗留全清 + phase-03 产品端 FR-03-01–13 全量 + 磁力会话四根因修复 + 三轮实网闭环 + 退出三层修复 + 元数据窗口 64→69 + DHT traversal 移植 + 磁力确认链假 toast 修复 + DEFAULT_DHT_ENTRIES 对齐 qBt 5.3.1 + 退出延迟 5.44s→0.52s + DHT 路由器常驻/addr 匹配 + BEP-9 收包 payload-first + BEP-10 发送 id 纠偏 + 槽位三快弃 + UI established 口径 + SHA-1 失配局部回滚 | 已交付（历轮 handoff 归档） | 全量 1693P/0F 基线（八轮归档） |
| **coder（本轮，20261215 九轮）** | **无 tracker 磁力链 peer 获取量对 qBt 差距修复**：①根因排查结论——DHT 发现侧非瓶颈（八轮修复后 90s 数千推送实证），瓶颈在拨号并发、阶段交接、PEX 发送三处；②`SESSION_CONCURRENCY` 8→32（元数据会话拨号并发，qBt 每任务 100 上限 + lt torrent_connect_boost=30 量级对照）；③会话→引擎候选交接全链——会话 core Arc 共享给 handle、`discovered()`（candidates ∪ in_flight）在 Ready 先取再 abort → `App.meta_seed_peers` → `MagnetDialogState.seed_peers` → `BtTaskData.seed_peers`（"ip:port" 串 ≤512、serde default 随注册表持久化）→ 任务获槽启动后 `Cmd::BtSeedPeers { id, peers }` → 引擎候选池播种（TRACKER 源占位标记）+ 立即补拨；④PEX 发送纠偏——增量与首条全量出站 ext_id 一律取对端声明 `st.ext_map["ut_pex"]`（原硬编码 2，对端声明≠2 时 ezr 的 PEX 被静默丢弃）；首条全量从「BT 握手完成即发」改门控「对端扩展握手声明 ut_pex 后」（per-conn `pex_hello_sent` 单次旗标，peerwire `MsgOutcome.ext_handshake` 传回引擎环）；IPv6 条目对称进 added6（原全挤 added）；⑤移除 `sample_infohashes` 样本触发 get_peers 的代码块（FR-03-06/D125⑫「样本不自动发起 get_peers」规格回归，样本响应 nodes 入表路径不变）；⑥+8 新测试（dials_due 两测/会话发现池 abort 存续/引擎 SeedPeers 拨号对照/app 层 BtSeedPeers 命令发送/PEX 首条全量声明后按对端 id=9/未声明者零 PEX/DHT 样本零 get_peers） | 已交付 | 见下验证证据 |

### 遗留受限项（当前有效）
- **规格面同步待 specifier 轮**（沿袭 + 本轮新增）：①D123②/FR-03-14④ 仍载「模态 64×9」（现行 69×9，沿袭未决）；②D131/`features/01-config-template.feature` 的 dht_entries 默认值三节点与 bt_concurrency 默认 20 与六轮实现不同步（沿袭）；③本轮新实现定义值待锁入 D125 族：SESSION_CONCURRENCY=32、seed_peers 交接链（≤512 持久化 + TRACKER 源占位）、PEX 出站 id=对端声明 + 首条全量声明后门控。
- **LSD 多播端到端沙箱受限**（沿袭）：多播组回环无路由，纯函数级覆盖；多播端到端验收归 QA harness（15-pex-lsd-qa 场景 04）。
- **磁力会话 tracker 通道暂未接代理**（沿袭）：MetaSessionSpec 无 proxy_endpoint，tracker 直连；QA fixture 走本地 tracker 不受影响。
- **沿袭登记（非本轮域）**：PTY verify 家族环境沿袭失败（verify_ezr 19 项/trackers T0+T3/phase2_ui C1×2/v172 A3/A4/B3/size_move A/B×3/check_popup 2 项/scrollbar TypeError——20261110「不修」沿袭）；**九轮注**：`/home/z/my-project/scripts/pty_magnet_probe.py` 等历史轮沙箱脚本随沙箱重置丢失，本轮未重建（元数据窗口回归由全量单测族覆盖）。
- pyte/bencodepy/libtorrent/websockets 依赖脚本需 pip install（沿袭；cargo 经 `$HOME/.cargo/bin`）。
- **QA 四新 fixture 仍未开工**（沿袭）：suite_dht/suite_pex_lsd/suite_bep10_fast/suite_magnet_task 对应 14/15/16/17-qa.md——归 QA 轮可执行化；本轮 PEX 声明后门控与 id 语义建议纳入 15/16-qa 回归。
- **沙箱对 0314831 磁力链的实网会话未收敛**（沿袭，非代码缺陷）：该磁力链可达 peer 群在本沙箱对 ut_metadata 交换存在 RST/垃圾帧注入（独立 Python 探针同命运，判据见 notes/environment.md）；DHT 发现与 92438be 生产会话环均已实网实证；操作者实机复测为准。
- **磁盘空间**：沙箱盘 9.9G，`project/ezr/target` 构建缓存会随全量测试增长——full test 前 `CARGO_INCREMENTAL=0` 沿袭。
- 本轮无 blocked 事项。

### 实现定义值登记（累计覆盖为最新全量）
- **产品侧 D44–D134 沿袭全部有效**（全表见 `mission/phase-03.md` v1.2 §3）；四轮 traversal 登记值（SHORT_TIMEOUT_SECS=2/TraversalLookup 有序 cap 100/收敛 K alive/种子 K_BUCKET_SIZE/RETRY_QUERY_SECS=30）沿袭有效。
- **本轮 coder 实现定义值新增/修订（规格未锁定的实现裁量，登记供 QA/复审对账）**：
  1. **`SESSION_CONCURRENCY = 32`**（九轮修订，原 8）：元数据会话拨号并发；量级依据 = qBt 默认每任务连接上限 100 + libtorrent `torrent_connect_boost`=30（收到首批候选即刻突发连接）；与读空闲 10s/扩展握手等待 15s/不声明即弃三快弃（八轮）成对生效；
  2. **会话→引擎候选交接链**（九轮新增）：`MetaSessionHandle::discovered()` = candidates ∪ in_flight（会话 Abort 后仍可读）；App 侧 `meta_seed_peers` 在 Ready 事件先取再 close；`BtTaskData.seed_peers` = "ip:port" 串 ≤512（serde default 持久化，非法条目任务启动时过滤）；任务获槽 `StartBt` 后随发 `Cmd::BtSeedPeers`；引擎侧 `BtTaskCmd::SeedPeers` 播种候选池（源标记 = TRACKER 占位，引擎 DHT/PEX 命中后 merge 真实来源）+ `fill_peer_slots` 立即补拨；
  3. **PEX 出站 id 语义**（九轮修订）：发送（首条全量 + 增量）ext_id = 对端扩展握手声明的 `ut_pex` id（`st.ext_map`），不再硬编码 2（BEP-10「ids are local to this particular peer」；FR-03-09② per-peer 映射）；首条全量门控在对端声明 ut_pex 之后（`pex_hello_sent` 单次旗标），未声明者不发；IPv6 条目对称 added6/added6.f；收方向 payload-first 双容错（七/八轮口径）不变；
  4. **样本零 get_peers**（九轮回归规格）：`sample_infohashes` 响应仅 nodes 入表 + interval 让步，samples 不触发任何 get_peers（FR-03-06/D125⑫）。
- 八轮登记项 4'/7/8/9（发送 id=对端声明/槽位三快弃/established 口径/局部回滚）沿袭有效。

## 二、当前产出情况

### 本会话产物清单（git 变更面 = project/ezr 产品+测试面 19 文件、notes 3 文件，+722/−86 行）
1. `project/ezr/src/bt/metasession.rs`：SESSION_CONCURRENCY 8→32；拨号选择提取纯函数 `dials_due`；会话 core Arc 共享 handle + `discovered()`；+3 单测（dials_due 上限/槽位回填/耗尽跳过 + abort 存续）。
2. `project/ezr/src/bt/mod.rs` + `project/ezr/src/engine/mod.rs`：`BtTaskCmd::SeedPeers` / `Cmd::BtSeedPeers` 命令面 + supervisor 路由。
3. `project/ezr/src/bt/engine/mod.rs`：SeedPeers 分支（候选播种 + 黑名单过滤 + 立即补拨）；首条全量 PEX 从 Connected 分支迁移至「对端扩展握手声明后」（快照含 IPv6 分流 added6）；增量 PEX 出站 id 取 ext_map 对端声明；Connected 分支新增 EZR_QAPROBE 探针行；+3 e2e 测试（SeedPeers 拨号对照/PEX 声明 id=9/未声明零 PEX）+ 测试辅助（参数化握手 peer_id/帧读取）。
4. `project/ezr/src/bt/engine/peerwire.rs`：`PeerMsgOutcome.ext_handshake` 旗标。
5. `project/ezr/src/bt/engine/conn.rs`：`ConnStat.pex_hello_sent`。
6. `project/ezr/src/bt/dht.rs`：移除样本触发 get_peers 块 + Sample 分支样本计数读取；+1 单测（样本零 get_peers/零 pending 残留）。
7. `project/ezr/src/app/`（meta.rs/tick.rs/bt_dialog.rs/mod.rs/restore.rs/testutil.rs）：meta_seed_peers 字段与 Ready 捕获、MagnetDialogState.seed_peers、BtTaskData.seed_peers 填充（≤512）与启动发送（非法条目过滤）；+1 app 层测试（StartBt 后随发 BtSeedPeers、端点解析对照）。
8. `project/ezr/src/model/`（bt.rs/task.rs/registry.rs）+ `src/ui/`（popups.rs/pieces.rs/detail.rs）：BtTaskData.seed_peers 字段（serde default）及构造点同步。
9. `project/notes/architecture.md`（3 条新经验）+ `project/notes/testing.md`（3 条）+ `project/notes/INDEX.md`（九轮摘要行登记）。
10. `project/handoff.md`：本文件。

### 验证证据
| 验证项 | 结果 | 命令（cwd = project/ezr，可复现） |
|---|---|---|
| 全量单测 | **1701P / 0F**（基线 1693P（八轮）+8：dials_due×2/discovered 存续/引擎 SeedPeers/app BtSeedPeers/PEX 声明 id/PEX 未声明零发/DHT 样本零查；3 ignored = live 三件套不计入） | `CARGO_INCREMENTAL=0 cargo test --bin ezr`（423.7s） |
| fmt / clippy | --check CLEAN；--all-targets 0 警告 | `cargo fmt --check`；`cargo clippy --all-targets` |
| **live 生产会话环实网（92438be6…，九轮复跑）** | **READY 3.03s**（5 files，pieces 0→2/2，total=21894，SHA-1 对账；八轮同链 167.3s——32 并发拨号命中元数据 peer 显著加速） | `EZR_DHT_IH=92438be30c6e30ca22084f8394852bcaae05d2ae cargo test --bin ezr live_real_network_magnet_metadata_session -- --ignored --nocapture` |
| **live DHT 发现对照（0314831，90s 窗口）** | t=90s nodes=36 / q_out=136 / peer 推送累计 5166（300s 截停时 16218）——发现侧量级健康，非本轮瓶颈 | `EZR_DHT_IH=03148319face5909b193f1f980d0bcf9139a09ec cargo test --bin ezr live_real_network_dht_peer_discovery -- --ignored --nocapture`（观测窗后 join 挂起为既定形态，外层 timeout 截停取窗口统计） |
| 对照锚点核证 | qBt 默认每任务连接上限 100；libtorrent `torrent_connect_boost`=30（settings_pack 默认，首批 peer 即刻突发连接）；BEP-10/libtorrent.org extension_protocol：「ids are local to this particular peer / must be stored for every peer」 | web 检索锚点（本轮 chat 记录） |

### 对账口径
- **测试计数链**：基线 1693P（八轮 handoff）→ 本轮 1701P（+8：metasession 3 + 引擎 3 + dht 1 + app 1；live 三件套 #[ignore] 不计入 passed）。
- **根因闭环（peers 远少于 qBt）**：①拨号并发钳制——元数据窗口「连接 peer N 个」上限 8 → 32（qBt 同场景广连接对照）；②阶段断层——确认建任务时候选池整体丢弃 → seed_peers 全链交接（引擎冷启动归零）；③PEX 出站缺陷——硬编码 id 2 + 未声明即发 → 对端声明 id + 声明后门控（ezr 此前对 PEX mesh 零贡献）；DHT 发现侧八轮已修（90s 数千推送），本轮实证非瓶颈。
- **qBt 对齐点**：SESSION_CONCURRENCY 32 ↔ torrent_connect_boost 30 量级；PEX 出站 id ↔ BEP-10 per-peer 映射（lt 同构）；候选交接 ↔ qBt 单会话连续性；样本零 get_peers ↔ FR-03-06/D125⑫ 规格回归（lt 样本仅节点发现）。

### 待办与待批（未决项）
- 无 blocked。操作者指令（peer 获取差距排查与优化）已完成：三根因修复 + 92438be live 3.03s READY 实证。
- 提示（非本轮域）：①**操作者实机复测**：同磁力链无 http tracker 场景对照 qBt——元数据窗口「连接 peer N 个」现在可达 32（快弃轮转）、确认建任务后引擎以会话发现池热启动（无冷启动断层）、PEX 出站可被对端正确接收（声明≠2 的客户端不再静默丢弃）；②规格面同步归 specifier 轮（沿袭三件 + 九轮 SESSION_CONCURRENCY=32/seed_peers 链/PEX 出端口径登记）；③QA 四新 fixture（14/15/16/17）可执行化归 QA 轮，PEX 声明后门控与 id 语义、seed_peers 交接建议纳入回归；④0314831 沙箱 TCP 干扰沿袭（判据 notes/environment.md），live 复测以 92438be 为准。

### 移交建议
- 本轮改动集中在 `bt/metasession.rs`（并发 32/discovered 交接/dials_due）、`bt/engine/mod.rs`（SeedPeers/PEX 出站两处）、app 层交接管道（meta/tick/bt_dialog/model）与 `bt/dht.rs`（样本块移除）。操作者确认后可选择：**six-pack/QA**（14/15/16/17 fixture 可执行化 + 本轮 PEX/seed_peers 行为纳入回归）、specifier（规格面同步：D125 族锁值）或 cleaner/architect/hardender 常规加固链。

By coder.
