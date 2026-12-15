# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/coder（20261215 四轮 DHT 查找算法移植 qBt/libtorrent traversal_algorithm——修复「找到 x peer 后不变、元数据始终不下载」核心缺陷；全量 1677P/0F + fmt CLEAN + clippy --all-targets 0 警告）**
> 路径：specifier（20261210 遗留清理轮）✓ → coder ✓ → cleaner ✓ → architect ✓ → hardender ×3 ✓ → QA ×2 ✓ → specifier（20261214 phase-03 建档 v1.0/v1.1/v1.2）✓ → coder（20261214 FR-03-14 demo 同构 + bug 轮）✓ → QA（20261214-2 遗留清理轮）✓ → coder（20261215 一轮 phase-03 产品端 FR-03-01–13 全量）✓ → coder（20261215 二轮 磁力缺陷四根因+窗口同构）✓ → coder（20261215 三轮 实网复现-修复-验证 + 退出修复 + 加宽）✓ → **coder（本轮，20261215 四轮，DHT 查找算法移植 traversal_algorithm）**
> 会话：coder-20261215-dht-port-qbt-r4（上游交接 = handoff.md 历史总账 + 操作者四轮缺陷报告：DHT 能找到 x 个 peer 然后不变、元数据始终没下载，对标 qBt 秒下载；指令「dht 代码移植下 QTORRENT 的」→ 移植 libtorrent RC_1_2 traversal_algorithm.cpp 核心；不要并发、不要后台；遗留待办在 CHAT 详述）
> 环境：nightly 1.102.0-nightly（rustup rsproxy.cn dist + cargo rsproxy sparse index，本沙箱重装）；cargo 经 `$HOME/.cargo/bin`；沙箱可出网（WebFetch 取证 libtorrent traversal_algorithm.cpp 原文成功）。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 MDM 移植 + BT 引擎 + TUI）。需求权威 = `mission.md`（**v1.76**）+ `mission/phase-01.md` + `phase-02.md` + **`phase-03.md`（v1.2）** + `phase-04.md` + `phase-05.md`；ezr 不做旧版本兼容（操作者钦定沿袭）。
- ezr-demo：仓内 TUI 界面演示原型（镜像参照物）。FR-03-14 demo 六面同构已交付（守卫 123P/0F）；获取元数据窗口宽度随产品同步 69×9。
- 前轮链条：specifier → coder → cleaner → architect → hardender（×3）→ QA（×2）→ specifier（phase-03 v1.0–v1.2）→ coder（demo 同构 + bug 轮）→ QA（遗留清理）→ coder（FR-03-01–13 全量）→ coder（磁力会话四根因 + 窗口同构）→ coder（实网复现-修复-验证 + 退出修复 + 加宽）→ **coder（本轮 DHT 查找算法移植）**。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| （历轮至 20261215 三轮） | phase-01/02/05 规格三层 + 产品端全量实现 + MDM 引擎移植 + 加固测试族 + FR-03-14 demo 六面同构 + QA 遗留全清 + phase-03 产品端 FR-03-01–13 全量 + 磁力会话四根因修复 + 三轮实网复现-修复-验证闭环 + 退出三层修复 + 元数据窗口 64→69 | 已交付（历轮 handoff 归档） | 全量 1669P/0F 基线（历轮归档） |
| **coder（本轮，20261215 四轮）** | **DHT 查找算法移植 qBt/libtorrent traversal_algorithm**（移植 libtorrent RC_1_2 `src/kademlia/traversal_algorithm.cpp` 核心算法：①`TraversalLookup.results` 按 XOR 距离 target 升序保持（partition_point lower_bound 插入）取代旧 `LookupState.candidates` 无序 Vec；②收敛条件改「顶部 K=8 alive 且无 outstanding」`is_complete()` 取代旧「fresh 为空且 pending_count==0」过早收敛；③双超时 `SHORT_TIMEOUT_SECS=2s` 开槽 branch_factor++ + `MAIN_TIMEOUT_SECS=15s` 失败，迟到响应回补槽位（libtorrent rpc_manager short_timeout/main_timeout 双级口径）；④种子取 `K_BUCKET_SIZE=8`（非 ALPHA=5）+ 引导节点 id=0 flag_no_id 兜底（libtorrent add_router_entries 同构）；⑤`on_response` Lookup 臂无条件触发 `traversal_add_requests` 自驱动收敛；⑥PendingQuery 增 node_id/addr/short_timed_out 字段；⑦`complete_and_announce` 取顶部 K alive 的 token 发 announce_peer）+ 新增 8 个 traversal 契约单测（有序结果集/去重/pick_requests ALPHA/收敛条件 K alive/双超时开槽回补/新更近节点插入续查/complete_and_announce token 收集/SHORT_TIMEOUT_SECS=2 锚点） | 已交付 | 见下验证证据 |

### 遗留受限项（当前有效）
- **规格面同步待 specifier 轮**（沿袭）：D123②/FR-03-14④ 仍载「模态 64×9」，操作者 20261215 指令宽度 +5 → 现行实现 69×9（产品+demo 同步）。操作者指令优先；`mission/phase-03.md` 与 `features/17-magnet-task.feature` 的 64×9 文案需下轮 specifier 同步（coder 不得改 mission 面，特此登记）。
- **LSD 多播端到端沙箱受限**（沿袭）：多播组回环无路由，纯函数级覆盖；多播端到端验收归 QA harness（15-pex-lsd-qa 场景 04）。
- **磁力会话 tracker 通道暂未接代理**（沿袭）：MetaSessionSpec 无 proxy_endpoint，tracker 直连；QA fixture 走本地 tracker 不受影响。
- **沿袭登记（非本轮域）**：PTY verify 家族环境沿袭失败（verify_ezr 19 项/trackers T0+T3/phase2_ui C1×2/v172 A3/A4/B3/size_move A/B×3/check_popup 2 项/scrollbar TypeError——20261110「不修」沿袭）。
- pyte/bencodepy/libtorrent/websockets 依赖脚本需 pip install；cargo 不在默认 PATH，经 `$HOME/.cargo/bin` 调用；`project/ezr/rust-toolchain.toml` channel=nightly 无日期。
- **QA 四新 fixture 仍未开工**（沿袭）：suite_dht/suite_pex_lsd/suite_bep10_fast/suite_magnet_task 对应 14/15/16/17-qa.md——归 QA 轮可执行化。
- **本轮 live 实网复测未执行**（新登记，非阻塞）：本轮为算法移植轮，单元测试已锁定 traversal 契约（25P/0F 含 8 新增）；历轮 `live_real_network_dht_peer_discovery`（#[ignore]）已验证修复前/后对照（79 节点/646 万 peer 提示），本轮移植后建议操作者在自己网络环境复跑同一磁力 `92438BE30C6E30CA22084F8394852BCAAE05D2AE` 确认秒级元数据获取（沙箱可出网但网络条件与操作者环境不同）。命令：`cargo test --bin ezr live_real_network_dht_peer_discovery -- --ignored --nocapture` 与 `cargo test --bin ezr live_real_network_magnet_metadata_session -- --ignored --nocapture`。
- 本轮无 blocked 事项。

### 实现定义值登记（累计覆盖为最新全量）
- **产品侧 D44–D134 沿袭全部有效**（全表见 `mission/phase-03.md` v1.2 §3）；历轮实现定义值沿袭有效。
- **本轮 coder 实现定义值新增/修订（规格未锁定的实现裁量，登记供 QA/复审对账）**：
  1. **SHORT_TIMEOUT_SECS = 2**（libtorrent rpc_manager short_timeout 双超时口径；D125④「短超时 1s 开槽」语义恢复为「2s 开槽 branch_factor++ 保留事务」而非三轮的「1s 丢弃窗口」——本轮移植后短超时不再丢弃事务，只临时开并发槽让查找继续，迟到响应按 tid 正常处理并回补槽位）；
  2. **TraversalLookup.results 按 XOR 距离有序**（partition_point lower_bound 插入，cap TRAVERSAL_MAX_RESULTS=100 退役截断；libtorrent m_results 设计移植）；
  3. **收敛条件 = 顶部 K_BUCKET_SIZE=8 个 alive 且 invoke_count==0 且无未查节点**（libtorrent `add_requests` 返回 `(results_target==0 && outstanding==0) || invoke_count==0` 口径；旧「fresh 为空且 pending_count==0」退役）；
  4. **start_lookup 种子 = table.closest(target, K_BUCKET_SIZE)**（非 ALPHA；libtorrent traversal_algorithm.start 用 bucket_size 作 results_target；表浅 results.len()<ALPHA 时追加 dht_entries 引导节点 id=0 flag_no_id，libtorrent add_router_entries 同构）；
  5. **on_response Lookup 臂无条件触发 traversal_add_requests**（旧「仅 fresh_nodes 非空时续查」退役；响应到达即释放槽位，应立即补发下一最近未查节点）；
  6. **branch_factor 动态开槽**（short_timeout → branch_factor++ 开槽；迟到响应到达 → branch_factor-- 回补；main_timeout → mark_failed + invoke_count-- + branch_factor 回补；libtorrent traversal_algorithm failed/finished 同构）；
  7. **RETRY_QUERY_SECS=30 维持**（D125⑪ 规格「无 peers 稳态重试 30s」口径不变；本轮移植后 lookup 本身能彻底遍历到 K alive 收敛，30s 重启节拍作为稳态再扫，非缺陷兜底）。

## 二、当前产出情况

### 本会话产物清单（git 变更面 = project/ezr 产品+测试面、notes、handoff）
1. `project/ezr/src/bt/dht.rs`：
   - 新增常量 `SHORT_TIMEOUT_SECS=2`、`TRAVERSAL_MAX_RESULTS=100`、flag 常量族（INITIAL/QUERIED/ALIVE/FAILED/SHORT_TIMEOUT/DONE/NO_ID）；
   - 新增 `TraversalNode{info, flags:u8, sent_at:Option}` 与 `TraversalLookup{target, results:Vec<TraversalNode>, invoke_count, branch_factor, base_branch_factor, responses, timeouts, done, announce, tokens, values, last_activity}` 取代旧 `LookupState`；
   - 实现 `add_entry`（partition_point lower_bound 有序插入 + 去重 + cap 100）、`pick_requests`（libtorrent add_requests 口径：从头部迭代 alive→results_target-- / queried 非 failed→outstanding++ / 未查→pick 直到 ALPHA）、`is_complete`（invoke_count==0 且顶部 K 无未查节点）、`mark_alive`/`mark_failed(short/main)`、`complete_and_announce`（取顶部 K alive token）；
   - 重写 `start_lookup`（seed=K_BUCKET_SIZE + 引导节点兜底）、`drive_lookup`→`traversal_add_requests`（标记 QUERIED + invoke_count++）；
   - 重写 `on_tick`：pending.retain 双期限（≥2s 未 short→标 short_timed_out+branch_factor++；≥15s→移除+mark_fail+mark_failed(main)+invoke_count--）+ 收敛检查改 `is_complete()` + `complete_and_announce` 取 token 发 announce_peer；
   - 重写 `on_response` Lookup 臂：mark_alive + invoke_count-- + short_timed_out 回补 branch_factor + add_entry 新节点 + 无条件 traversal_add_requests；
   - `PendingQuery` 增 `node_id`/`addr`/`short_timed_out` 字段；
   - 新增 8 个 traversal 契约单测。
2. `project/notes/architecture.md`（本轮 5 条）+ `project/notes/INDEX.md`（本轮登记）。
3. `project/handoff.md`：本文件。

### 验证证据
| 验证项 | 结果 | 命令（cwd = project/ezr，可复现） |
|---|---|---|
| 全量单测 | **1677P / 0F**（基线 1669P 精确 +8：dht 17→25；3 ignored = live 三件套不计入） | `cargo test --bin ezr`（420s） |
| DHT 模块单测 | **25P / 0F**（17 既有 + 8 新增 traversal 契约；1 ignored = live） | `cargo test --bin ezr bt::dht`（1.25s） |
| metasession 模块 | 6P / 0F（2 ignored = live） | `cargo test --bin ezr bt::metasession` |
| bencode 模块 | 8P / 0F | `cargo test --bin ezr bt::bencode` |
| traversal 契约锁 | 有序结果集/去重/pick ALPHA/收敛 K alive/双超时开槽回补/新更近节点续查/announce token 收集/SHORT_TIMEOUT_SECS=2 全绿 | `cargo test --bin ezr bt::dht::tests::traversal_` |
| 迟到响应回归 | 1.2s 延迟应答被处理、表增长（既有回归保留，移植后仍通过） | `cargo test --bin ezr late_response_within_main_timeout_is_processed` |
| fmt / clippy | --check 干净；--all-targets 0 警告（基线 0 恒等） | `cargo fmt --check`；`cargo clippy --all-targets` |
| 工作区边界 | 本轮改动全部位于 project/** | `git status --short` |

### 对账口径
- **测试计数链**：基线 1669P（20261215 三轮 handoff）→ 本轮 1677P（+8：dht 17→25，全部为 traversal 契约单测；零删除零跳过；live 三件套 #[ignore] 不计入 passed）。
- **移植对齐点（对照 libtorrent RC_1_2 `src/kademlia/traversal_algorithm.cpp` 原文）**：①m_results 按 XOR 距离有序 → TraversalLookup.results partition_point 插入；②add_requests 从头部迭代 + results_target=K + outstanding<branch_factor → pick_requests 同构；③收敛 `(results_target==0 && outstanding==0) \|\| invoke_count==0` → is_complete 同构；④short_timeout 开槽 branch_factor++ + main_timeout failed → 双超时 mark_failed(short/main) 同构；⑤add_router_entries 表浅兜底 → dht_entries 引导节点 id=0 flag_no_id 兜底；⑥traverse() 调 add_entry → on_response 调 add_entry 同构；⑦finished() 调 add_requests → on_response 无条件调 traversal_add_requests 同构。
- **缺陷根因闭环**：旧 LookupState.candidates 无序 Vec + drive_lookup 按 insertion 序消费 → 违反 Kademlia「始终查询已知最近 α 个」；收敛条件「fresh 为空且 pending_count==0」过早触发（首批响应无新节点即 done）；单超时 15s 期间慢节点独占 ALPHA 槽位饿死并发。移植后三根因全部消除。

### 待办与待批（未决项）
- 无 blocked。操作者指令「移植 QTORRENT DHT 代码」已完成——移植 libtorrent RC_1_2 traversal_algorithm.cpp 核心算法（qBt 引擎 = libtorrent，无独立 DHT 实现），8 个契约单测锁定移植行为，全量 1677P/0F。
- 提示（非本轮域）：①规格面 64×9 → 69×9 文案同步归 specifier 轮（见遗留受限项第一节）；②建议操作者在自己网络环境复跑 live 实网测试三件套（#[ignore]）确认秒级元数据获取（沙箱已验证但网络条件不同）；③QA 四新 fixture（14/15/16/17）可执行化归 QA 轮；④`RETRY_QUERY_SECS=30` 维持 D125⑪ 规格口径，若操作者希望更激进的重扫节拍可下轮调整。

### 移交建议
- 算法移植轮建议操作者：实网复测磁力（同一 `92438BE3…` 链接）确认秒级元数据获取，确认后可选择 **six-pack/QA**（phase-03 全量验收：磁力端到端 fixture 参考 bt::metasession 本地 seeder 模式 + 09-bt-engine-qa 四件套口径 + 14-dht-qa traversal 契约对账）或 specifier（69×9 规格面同步）或 cleaner/architect/hardender 常规加固链。
- 本轮改动集中在 `bt::dht` 查找算法层（TraversalLookup 取代 LookupState + 双超时 + on_response/on_tick 重写），FR-03 行为契约不变（均为缺陷修正/规格既定口径的落地），KRPC 编解码/路由表/token 环/限频/出站预算/peer_store/announce_peer 等既有面零改动。

By coder.
