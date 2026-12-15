# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/coder（20261215 三轮 phase-03 磁力实网缺陷修复）——三根因实网复现-修复-实网验证闭环（元数据获取）+ 退出不回终端三层修复 + 元数据窗口加宽 5 字符；全量 1669P/0F + fmt CLEAN + clippy --all-targets 0 警告**
> 路径：specifier（20261210 遗留清理轮）✓ → coder ✓ → cleaner ✓ → architect ✓ → hardender ×3 ✓ → QA ×2 ✓（20261213-2 六包链收官）→ specifier（20261214 phase-03 建档 v1.0/v1.1/v1.2）✓ → coder（20261214 FR-03-14 demo 同构 + bug 轮）✓ → QA（20261214-2 遗留清理轮）✓ → coder（20261215 一轮 phase-03 产品端 FR-03-01–13 全量）✓ → coder（20261215 二轮 磁力缺陷四根因+窗口同构）✓ → **coder（本轮，20261215 三轮，实网复现-修复-验证 + 退出修复 + 加宽）**
> 会话：coder-20261215-phase03-magnet-fix-r3（上游交接 = handoff.md 历史总账 + 操作者三轮缺陷报告：①磁力 `92438BE30C6E30CA22084F8394852BCAAE05D2AE` 实网仍无动静（qBt 秒得）；②获取元数据窗口宽度 +5 字符；③q 退出后进程不返回终端。修复中；不要并发、不要后台；遗留待办在 CHAT 详述）
> 环境：nightly 1.102.0-nightly（rustup TUNA dist + rsproxy sparse，本沙箱重装）；cargo 经 `$HOME/.cargo/bin`；沙箱可出网且 UDP DHT 可达（dht.transmissionbt.com 双 A 记录可用，router.bittorrent.com/router.utorrent.com 首 A 记录不可达）——本轮 live 测试三件套在该沙箱实测通过。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 MDM 移植 + BT 引擎 + TUI）。需求权威 = `mission.md`（**v1.76**）+ `mission/phase-01.md` + `phase-02.md` + **`phase-03.md`（v1.2）** + `phase-04.md` + `phase-05.md`；ezr 不做旧版本兼容（操作者钦定沿袭）。
- ezr-demo：仓内 TUI 界面演示原型（镜像参照物）。FR-03-14 demo 六面同构已由 20261214 coder 轮交付（守卫 123P/0F）；获取元数据窗口为操作者解除豁免的同步面（本轮宽度随产品同步 64→69）。
- 前轮链条：specifier → coder → cleaner → architect → hardender（20261209）→ QA 全绿（20261210）→ 遗留清理轮五连 → hardender（20261211/12/12-2）→ QA（20261213 终验 + 20261213-2 demo 清理裁决）→ 链收官 → specifier（20261214 phase-03 v1.0–v1.2）→ coder（demo 同构 + bug 轮）→ QA（20261214-2 五项遗留全清）→ coder（20261215 一轮 FR-03-01–13 全量 1660P/0F）→ coder（20261215 二轮 磁力会话四根因 + 窗口 demo 同构 1665P/0F）。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| （历轮至 20261215 二轮） | phase-01/02/05 规格三层 + 产品端全量实现 + MDM 引擎移植 + 加固测试族 + FR-03-14 demo 六面同构 + QA 遗留全清 + phase-03 产品端 FR-03-01–13 全量 + 磁力会话四根因修复 + 元数据窗口 demo 同构 | 已交付（历轮 handoff 归档） | 全量 1665P/0F 基线（历轮归档） |
| **coder（本轮，20261215 三轮）** | **①磁力实网无动静·三根因复现-修复-实网验证闭环**（a. **KRPC pending 1s~15s 丢弃窗口**：retain 区间直删 → 迟到响应 on_response 早退整体丢弃 + timed_out 永不触发 + pending_count 只增不减 → lookup 永不收敛/重启 → DHT 停摆；修复 = retain 仅按 MAIN_TIMEOUT_SECS 清理 + send_query 返回 bool 且 drive_lookup 仅对实际发出的查询计数；实网复现：修复前 90s nodes 卡 10 零 peer 提示 → 修复后 79 节点、15773 查询/8663 响应、**646 万条 peer 提示**；b. **bencode 强制字典序**：Transmission 2.21 真机扩展握手 m 字典（ut_pex 先于 ut_metadata，hex 实证）被「字典键未按字典序」拒收 → 从不发 ut_metadata 请求 → peer 断线；修复 = 任意键序合法 + 同键后者覆盖（libtorrent bdecoder 口径）；c. **BEP9 等 metadata_size 不探 piece0**：真机扩展握手常无 metadata_size（诊断实拍 None）→ 永不发请求 → 槽位挂满 45s；修复 = ut_id 已知即探 Request(piece 0)、total_size 随首片 Data 帧回填（FR-03-03③ 规格口径）、Reject 快速换 peer；d. 伴随：bootstrap 改 find_node（ping 不回 nodes）+ 逐 A 记录尝试 + 连接超时与握手超时分离（CONNECT_TIMEOUT_SECS=5）。**实网端到端验证：真实磁力 → 真实 peer 元数据 READY（总长 21894B、5 文件、SHA-1 对账通过、48.8s，沙箱劣化网络）**）+ **②q 退出不回终端·三层修复**（a. 元数据窗口内 q/Q 被 on_meta_key 吞掉 → 现按 FR-03-03⑦「会话期间 Q 优雅退出」设 quit 旗标（Esc 仍关窗）；b. App::shutdown 先 close_magnet_meta（abort+unsubscribe）终止磁力会话——否则 session_loop 任务永久持 DhtHandle → DhtService 永不退 → spawn_blocking recv 桥卡死 → tokio Runtime drop 死锁；DHT/LSD 桥改 recv_timeout(200ms)+abort 旗标双路退出；c. main 用 rt.shutdown_timeout(5s) 兜底，任何残余阻塞 5s 后进程必退；PTY 实测四场景（无磁力 q / Esc+q / 窗口内 q / 窗口内 Ctrl+C）全部 ≤1s 干净退出）+ **③元数据窗口宽度 64→69**（操作者钦定 +5；产品 draw_magnet_meta META_W 与 ezr-demo src/ui/meta.rs META_W 同步，同构几何/按钮居中/进度条测试常量随动）+ 新增回归测试 4（dht 迟到响应必处理 / metasession 无 metadata_size 探针就绪 / keys 元数据窗口 q 退出 + Esc 关窗 / shutdown 终止活跃磁力会话）+ live 实网测试三件套（#[ignore]：dht peer 发现 / metasession 全链路 READY / peer 线路逐帧诊断） | 已交付 | 见下验证证据 |

### 遗留受限项（当前有效）
- **规格面同步待 specifier 轮**：D123②/FR-03-14④ 仍载「模态 64×9」，操作者 20261215 指令宽度 +5 → 现行实现 69×9（产品+demo 同步）。操作者指令优先；`mission/phase-03.md` 与 `features/17-magnet-task.feature` 的 64×9 文案需下轮 specifier 同步（coder 不得改 mission 面，特此登记）。
- **LSD 多播端到端沙箱受限**（沿袭）：多播组回环无路由，纯函数级覆盖；多播端到端验收归 QA harness（15-pex-lsd-qa 场景 04）。
- **磁力会话 tracker 通道暂未接代理**（沿袭）：MetaSessionSpec 无 proxy_endpoint，tracker 直连；QA fixture 走本地 tracker 不受影响。
- **沿袭登记（非本轮域）**：PTY verify 家族环境沿袭失败（verify_ezr 19 项/trackers T0+T3/phase2_ui C1×2/v172 A3/A4/B3/size_move A/B×3/check_popup 2 项/scrollbar TypeError——20261110「不修」沿袭）。
- pyte/bencodepy/libtorrent/websockets 依赖脚本需 pip install；cargo 不在默认 PATH，经 `$HOME/.cargo/bin` 调用；`project/ezr/rust-toolchain.toml` channel=nightly 无日期。
- **QA 四新 fixture 仍未开工**（suite_dht/suite_pex_lsd/suite_bep10_fast/suite_magnet_task 对应 14/15/16/17-qa.md）——归 QA 轮可执行化。
- 本轮无 blocked 事项。

### 实现定义值登记（累计覆盖为最新全量）
- **产品侧 D44–D134 沿袭全部有效**（全表见 `mission/phase-03.md` v1.2 §3）；20261215 一/二轮 coder 实现定义值沿袭有效（进度 400ms/tracker 30s/握手超时复用/DHT 静默跳过/空闲自适应/LSD 端口语义/PeX TCP 口径/判重三级/来源位值/契约承重 #[allow(dead_code)] 9 处；单 pull 45s/每 peer 重试 3/DHT 表空再引导 15s/进度条整除/种子行截断）。
- **本轮 coder 实现定义值新增/修订（规格未锁定的实现裁量，登记供 QA/复审对账）**：
  1. **SHORT_TIMEOUT_MS 常量退役**（1s 短超时丢弃窗口随本轮根因修复删除；pending 唯一期限 = MAIN_TIMEOUT_SECS=15s，D125 五文件锚点中「短超时 1s 不重发」口径随之失效——实网停摆实证优先于旧核证锚点）；
  2. **bootstrap 事务 = find_node(self_id) 而非 ping**（ping 响应无 nodes，引导表无法即时回填；libtorrent bootstrap 口径）+ 每条目解析全部 A 记录；
  3. **CONNECT_TIMEOUT_SECS = 5**（磁力会话拨号连接段独立 5s 期限，握手段仍 tun.handshake_timeout_secs=10）；
  4. **BEP9 探针**：peer m 声明 ut_metadata 即发 Request(piece 0)，metadata_size 缺省时从首片 Data.total_size 学得；
  5. **bencode 解码宽容序**：任意键序 + 同键后者覆盖（libtorrent bdecoder 口径；encode 侧仍恒有序）；
  6. **退出兜底 rt.shutdown_timeout(5s)**（main）；磁力会话桥 recv_timeout(200ms)+abort 旗标；
  7. **元数据窗口 69×9**（操作者钦定 +5；见遗留受限项第一节的规格同步登记）。

## 二、当前产出情况

### 本会话产物清单（git 变更面 = project/ezr 产品+测试面、ezr-demo/src/ui/meta.rs、notes、handoff）
1. `project/ezr/src/bt/dht.rs`：pending.retain 单期限化（删 SHORT_TIMEOUT_MS）+ send_query→bool + drive_lookup 发送成功才计数 + bootstrap find_node/全 A 记录 + 新测试 late_response_within_main_timeout_is_processed + live_real_network_dht_peer_discovery（#[ignore]）。
2. `project/ezr/src/bt/bencode.rs`：字典解码宽容键序/同键覆盖 + decode_dict_sorted_keys 改写为 decode_dict_arbitrary_key_order_accepted（含 Transmission 真机形态样例）。
3. `project/ezr/src/bt/metasession.rs`：BEP9 piece0 探针（无 metadata_size 先请求、Data 回填 total_size）+ CONNECT_TIMEOUT_SECS=5 + 新测试 metadata_pull_probes_piece0_when_peer_omits_metadata_size + run_local_seeder_mode(advertise_meta_size) + live_real_network_magnet_metadata_session / live_peer_wire_diagnostic（#[ignore]）。
4. `project/ezr/src/app/keys/mod.rs`：on_meta_key q/Q = quit（Esc 关窗不变）+ 测试 meta_window_q_quits_app_and_esc_closes_window、shutdown_aborts_active_magnet_meta_session。
5. `project/ezr/src/app/engine/mod.rs`：App::shutdown 先 close_magnet_meta。
6. `project/ezr/src/main.rs`：rt.shutdown_timeout(5s) 兜底。
7. `project/ezr/src/ui/popups.rs`：META_W 64→69 + 同构几何/进度条测试常量随动（69×9、inner 67、内容 63）。
8. `ezr-demo/src/ui/meta.rs`：META_W 64→69（demo 同构同步，FR-03-14 解除豁免面）。
9. `project/notes/architecture.md`（本轮 6 条）+ `project/notes/INDEX.md`（本轮登记）。
10. `project/handoff.md`：本文件。

### 验证证据
| 验证项 | 结果 | 命令（cwd = project/ezr，可复现） |
|---|---|---|
| 全量单测 | **1669P / 0F**（基线 1665P 精确 +4：dht +1、metasession +1、app/keys +2；bencode 测试替换计数守恒；live 三件套 #[ignore] 不计入） | `cargo test --bin ezr`（424s） |
| 实网 DHT 复现对照 | 修复前：nodes=10 卡死、90s 零 peer 提示、q_out 每 5s 仅 +1（tick ping）；修复后：79 节点、q_out=15773、r_in=8663、646 万 peer 提示 | `cargo test --bin ezr live_real_network_dht_peer_discovery -- --ignored --nocapture` |
| 实网元数据端到端 | 真实磁力（92438BE3…）→ DHT → 真实 peer → ut_metadata 全分片 → SHA-1==btih → **READY（21894B、5 文件、48.8s）** | `cargo test --bin ezr live_real_network_magnet_metadata_session -- --ignored --nocapture` |
| 真机扩展握手解析 | Transmission 2.21 报文 `d1:md6:ut_pexi1e11:ut_metadatai2ee1:pi31884ee` 解析成功（m={ut_metadata:2,ut_pex:1}） | `cargo test --bin ezr live_peer_wire_diagnostic -- --ignored --nocapture` |
| DHT 迟到响应回归 | 1.2s 延迟应答（旧 1s 窗口必丢）被处理、表增长 | `cargo test --bin ezr bt::dht` |
| 无 metadata_size 探针回归 | seeder 不宣告 metadata_size → 探 piece0 → READY | `cargo test --bin ezr bt::metasession` |
| 退出四场景 PTY 实测 | 无磁力 q 0.44s / Esc+q / 窗口内 q / 窗口内 Ctrl+C 全部 ≤1s 干净退出并还原终端 | `.work/tmp/pty_quit_probe.py`、`pty_magnet_quit_dump.py`（python3 pty 驱动） |
| fmt / clippy | --check 干净；--all-targets 0 警告（基线 0 恒等） | `cargo fmt --check`；`cargo clippy --all-targets` |
| 工作区边界 | 本轮改动全部位于 project/** 与 ezr-demo/src/ui/meta.rs | `git status --short` |

### 对账口径
- **测试计数链**：基线 1665P（20261215 二轮 handoff）→ 本轮 1669P（+4：dht 16→17、metasession 5→6、app/keys +2）——零删除零跳过（bencode sorted→arbitrary 为改写非删除；live 三件套 #[ignore] 不计入 passed）。
- **磁力无动静根因闭环（对照 qBt/libtorrent 行为）**：三根因均先实网复现取证（live 测试 + 逐帧诊断 + 真机报文 hex）再修复，与 qBt「秒得」行为对齐点 = ①迟到响应正常处理（libtorrent 事务超时 15s 级）②解码宽容（libtorrent bdecoder 不校验序）③探针先行、能力参数从响应学得（libtorrent set_metadata_size 随 data 帧）。
- **退出根因闭环**：q 吞键（直接体感）+ Runtime drop 死锁（Ctrl+C 场景潜伏）双机制分别修复，PTY 四场景实测背书。
- **UI 差异闭环**：宽度操作者钦定 +5，产品/demo 同步，几何测试常量随动。

### 待办与待批（未决项）
- 无 blocked。操作者三项指令均已完成并验证。
- 提示（非本轮域）：①规格面 64×9 → 69×9 文案同步归 specifier 轮（见遗留受限项第一节）；②实网真机复测建议操作者在自己网络环境跑同一磁力（沙箱已验证但网络条件不同）；③QA 四新 fixture（14/15/16/17）可执行化归 QA 轮；④实网 live 三件套为 #[ignore]，QA/操作者复测时用 `-- --ignored --nocapture` 运行（可出网环境才有效）。

### 移交建议
- 缺陷修复轮建议操作者：实网复测磁力（同一 92438BE3… 链接）与 q 退出后确认修复，确认后可选择 **six-pack/QA**（phase-03 全量验收：磁力端到端 fixture 参考 bt::metasession 本地 seeder 模式 + 09-bt-engine-qa 四件套口径）或 specifier（69×9 规格面同步）或 cleaner/architect/hardender 常规加固链。
- 本轮改动集中在 bt::{dht,bencode,metasession} + app 退出链 + ui/popups + ezr-demo meta 窗口宽，FR-03 行为契约不变（均为缺陷修正/操作者钦定形态/规格既定口径的落地）。

By coder.
