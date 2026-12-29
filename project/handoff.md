# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/coder（20261229 遗留欠账收口轮：DHT/LSD 来源并入已连接 peer 连接面 + choker reject（D173）实现）**
> 路径：specifier → coder 四轮 → cleaner → architect → hardender 20261224..26-2 ✓ → hardender 20261227（中断保存）→ hardender 20261228 → hardender 20261228-2 ✓ → QA 20261228 ✓ → specifier 20261229 ✓（spec 同步欠账收口）→ **本轮 coder 20261229**
> 会话：six-pack-coder-20261229（上游交接 = specifier 20261229 handoff 实现欠账登记 + 操作者 chat 指令：「执行 six-pack/coder……解决遗留问题，包括 DHT/LSD 来源并入连接、choker reject 未实现（D173）；ezr 不需要兼容旧版本；遗留问题在 CHAT 详细描述」）
> 环境：全新沙箱重建。rustup 1.29.4 + 钉版 nightly-2026-12-20（rustc 1.103.0-nightly **1e69bab43**，hash 与钉版逐字一致；rsproxy dated dist）；cargo config rsproxy sparse + git-fetch-with-cli + lld 桥（~/.local/bin/ld.lld → rust-lld）；bb 1.13.233 落 .tools/bin/、APS 仓落 .tools/（含 mutator 等价扩展 patch apply）；venv /home/z/.venv 补装 pyte/wcwidth/torf/libtorrent==2.1.3/bencodepy（aliyun pip）；仓库落位 /home/z/my-project/swarm-ezr2；**符号链接桥 /home/z/swarm-ezr2 → /home/z/my-project/swarm-ezr2 已重建**（套件断言短路径几何依赖，勿删）。顺序执行不并发、全程前台。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 + BT 引擎 + TUI + libtorrent crate 协议核心）。需求权威 = `mission.md` + `mission/phase-01..05.md`；ezr 不做旧版本兼容。
- ezr-demo：仓内演示原型（永久豁免六包各角色）。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| 历轮至 QA 20261228 | 规格三层 + 产品全量实现 + 修复族 + 测试 + 27 套件全量实跑 + CRAP/DRY 双锚 | 已交付（归档沿袭） | 上轮口径 |
| specifier 20261229 | spec 三层同步（leech_ban_minutes v1.70、两层封禁语义 FR-02-30 v1.32、DW-03-XH 实时累加改判三层同步、runner XH 臂 skip→断言） | 已交付 | 上轮口径（APS 0/0、trackers_discovery 3P/0F/0S） |
| **coder 20261229（本轮）** | ①**DHT/LSD 来源并入已连接 peer 连接面**：`libtorrent/src/engine/mod.rs` DHT/LSD select 臂 + `merge_connected_source` 辅助（addr_sock 匹配 → st.sources.merge，与 ut_pex 接收侧连接面并入同语义；候选面 merge 既有不变）——FR-03-13「来源集实时累加」实现收口；②**choker reject（D173）**：`peerwire.rs` Request 终 reject 臂 `else if st.fast`——被 choke/上传暂停 + fast 对端 + 我方未持有 piece 或非法长度 → RejectRequest（既有 have+valid 臂保留；非 fast choke 静默丢弃口径不变；allowed fast 除外照常服务） | 已交付（产品改动仅上述两文件） | 两新单测先红后绿；workspace 3286P/0F；fmt/clippy 0/0；受影响七套件实跑绿（见二节） |

### 遗留受限项（当前有效）
- **沿袭登记（非本轮新增）**：QA-PL-02-LOCALNET、QA-HT-10 稀疏兜底、QA-AB-07 规程钦定退役、QA-MG-07 demo 豁免、QA-HT-09 类沙箱 4G/2 核约束（当期沙箱 8G/2 核，构建与实跑无碍）。
- **QA-AL-07（黑名单三面过滤）runner 现行为 S**：本轮实跑复核证实（skip 臂，TEST-NET 192.0.2.x 沙箱不可达）——20261229 账目差异就此拨正，S 总账构成含 AL-07。
- **spec 三层同步欠账（本轮新增，specifier 面）**：D173 实现已落地，`mission/phase-03.md` FR-03-10④「choker 侧入站待决 reject 义务面……结构缺席登记未来可选（D173 受限口径①）」口径过时；`features/16-bep10-fast.feature` 场景 04「本端发送 choke」臂注记与 `qa/16-bep10-fast-qa.md` 立项注同——需 specifier 轮按实现收口改写（实现面 = choke/暂停态下入站 request 必回执：fast 对端 reject（未持有/非法长度亦然）、allowed fast 例外、非 fast 静默）。
- QA runner 可选新增臂：suite_bep10_fast.py 无 choker reject 观察臂（fixture 不向 ezr 发 request，本轮不涉红）；新增与否归 QA/specifier 面。

### 实现定义值登记
- 三判据阈值维持 D67 实现定义值；leech_ban_minutes 默认 60（config.rs DEFAULT_LEECH_BAN_MINUTES），校验 = min1_val fail-fast。
- 本轮无新增实现定义值：choker reject 为规格钦定义务面实现（BEP-6 MUST 映射），无自由裁量契约值；来源并入为既有 PeerSources 位面合并（TRACKER/DHT/PEX/LSD 四位，conn.rs）。

## 二、当前产出情况

### 本会话产物清单
- `project/ezr/libtorrent/src/engine/mod.rs`：新增 `merge_connected_source` 辅助 + DHT 臂 / LSD 臂接线（已连接 peer 来源并入连接面）；新增单测 `merge_connected_source_merges_only_matching_conn`。
- `project/ezr/libtorrent/src/engine/peerwire.rs`：Request 处理终 reject 臂改 `else if st.fast`（fast 对端全覆盖必回执）；新增单测 `choked_fast_peer_requests_get_reject_not_silence`（四臂矩阵：allowed fast 非法长度 reject / choked 持有 reject / choked 未持有 reject / choked 非法长度 reject + 零计账零违规）。
- `project/notes/architecture.md`：+2 条（choker reject 义务面落地面矩阵、DHT/LSD 连接面并入语义）。
- `project/notes/testing.md`：+2 条（上传面 TDD piece 维度正交、macro_rules! 表驱动跑表）。
- `project/interim/coder-20261229/logs/`：本轮 7 套件实跑日志 11 份（证据目录；全部任务已完成，非恢复性中间产物）。
- `project/handoff.md`：本文件（重写）。

### 验证证据
| 验证项 | 结果 | 命令（cwd = /home/z/my-project/swarm-ezr2/project/ezr，env = RUSTUP_TOOLCHAIN=nightly-2026-12-20 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0） |
|---|---|---|
| rustfmt | 0 diff | `cargo fmt --all -- --check` |
| clippy | 0 警告 | `cargo clippy --all-targets` |
| 全量单测 | **3286P / 0F**（libtorrent lib 1512 + ezr 1068 + 其余目标；含两新单测） | `cargo test --workspace` |
| 三 bin 构建 | EXIT=0（25.7s） | `cargo build --bin ezr --bin ezr-fixture --bin ezr-mktorrent` |
| suite_bep10_fast | **6P / 0F / 0S** | cd ../qa/runners && PATH=/home/z/.venv/bin:$PATH python3 suite_bep10_fast.py |
| suite_trackers_discovery | **3P / 0F / 0S**（含 tracker-only 负断言 + XH 臂） | 同上（suite_trackers_discovery.py） |
| suite_pex_lsd | **5P / 0F / 1S**（S = QA-PL-02-LOCALNET 沿袭） | 同上（suite_pex_lsd.py） |
| suite_dht | **7P / 0F / 0S** | 同上（suite_dht.py） |
| suite_bt_engine | **25P / 0F / 0S**（BE-05 整跑单点「端口 5s 未就绪」环境性假红，QA_ONLY=QA-BE-05 复跑 P） | 同上（suite_bt_engine.py；长套件分块：QA_ONLY 逗号点名） |
| suite_bt_anti_leech | **7P / 0F / 1S**（S = QA-AL-07 沿袭登记） | 同上（suite_bt_anti_leech.py；AL-01..03/04..05/06..08 分块） |
| suite_ui_conns | **18P / 0F / 0S** | 同上（suite_ui_conns.py） |
| 对账口径 | 本轮 7 套件实跑合计 **71P / 0F / 2S**（S = PL-02-LOCALNET / AL-07，均沿袭登记）；其余 20 套件未复跑（产品改动面仅 libtorrent engine 两处，受影响面已全绿）——27 套件全局总账复算归 QA 轮 | 分项见上表，可复算自洽 |

### 待办与待批
- **待批**：无（两件实现均按上游欠账登记与操作者指令收口，无自由裁量分叉）。
- 开放项：①spec 三层同步欠账（specifier 轮，见遗留受限项——FR-03-10④/features/16 场景 04 注记/qa-16 立项注按实现收口）；②QA runner choker reject 臂新增与否（QA/specifier 面）；③27 套件全局总账复算（QA 轮）；④跨项目通用经验沉淀建议（操作者批准后由工具侧维护）：`packs/_common/notes/rust.md` 增「async 闭包捕获 &mut 跨 await = 生命周期逃逸编译错，表驱动测试用本地 macro_rules! 跑表」条目（本轮实测，通用 Rust 纪律）。
- 无其他新增待办；历轮受限登记沿袭。

### 移交建议
- 本轮为产品实现收口轮：建议下一轮 `six-pack/specifier` 收 spec 三层同步欠账（FR-03-10④ D173 口径改写 + features/16 + qa/16），或按需 `six-pack/cleaner`（本轮新增代码已保持行为切片最小面，无已知 DRY 债）；全量 27 套件回归与变异面归 hardender/QA 轮。
- 是否续跑由操作者显式决定（宪法「不自动流转」）。
