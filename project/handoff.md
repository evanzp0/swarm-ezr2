# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/coder（20261215 五轮 磁力确认链种子文件假 toast 修复——修复「磁力链获取元数据后添加 BT 任务窗口，'立即下载'/'仅添加'点击 toast 没找到种子文件」缺陷，对齐 qBittorrent AddNewTorrentDialog 内存元数据口径；全量 1681P/0F + fmt CLEAN + clippy --all-targets 0 警告）**
> 路径：specifier（20261210 遗留清理轮）✓ → coder ✓ → cleaner ✓ → architect ✓ → hardender ×3 ✓ → QA ×2 ✓ → specifier（20261214 phase-03 建档 v1.0/v1.1/v1.2）✓ → coder（20261214 FR-03-14 demo 同构 + bug 轮）✓ → QA（20261214-2 遗留清理轮）✓ → coder（20261215 一轮 phase-03 产品端 FR-03-01–13 全量）✓ → coder（20261215 二轮 磁力缺陷四根因+窗口同构）✓ → coder（20261215 三轮 实网复现-修复-验证 + 退出修复 + 加宽）✓ → coder（20261215 四轮 DHT 查找算法移植 traversal_algorithm）✓ → **coder（本轮，20261215 五轮，磁力确认链假 toast 修复）**
> 会话：coder-20261215-magnet-confirm-toast-r5（上游交接 = handoff.md 历史总账 + 操作者五轮缺陷报告：添加窗口输入磁力链获取元数据后打开添加 BT 任务窗口，「立即下载/仅添加」点击 toast 提示没找到种子文件，参考 qBt 解决策略；不要并发、不要后台；遗留待办在 CHAT 详述）
> 环境：nightly 1.102.0-nightly（rustup rsproxy.cn dist + cargo rsproxy sparse index，本沙箱本轮前台重装 rustup 1.29.3 + stable 1.100.1，项目经 rust-toolchain.toml 钉 nightly）；cargo 经 `$HOME/.cargo/bin`；沙箱可出网。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 MDM 移植 + BT 引擎 + TUI）。需求权威 = `mission.md`（**v1.76**）+ `mission/phase-01.md` + `phase-02.md` + **`phase-03.md`（v1.2）** + `phase-04.md` + `phase-05.md`；ezr 不做旧版本兼容（操作者钦定沿袭）。
- ezr-demo：仓内 TUI 界面演示原型（镜像参照物）。FR-03-14 demo 六面同构已交付（守卫 123P/0F）；获取元数据窗口宽度随产品同步 69×9。
- 前轮链条：specifier → coder → cleaner → architect → hardender（×3）→ QA（×2）→ specifier（phase-03 v1.0–v1.2）→ coder（demo 同构 + bug 轮）→ QA（遗留清理）→ coder（FR-03-01–13 全量）→ coder（磁力会话四根因 + 窗口同构）→ coder（实网复现-修复-验证 + 退出修复 + 加宽）→ coder（DHT 查找算法移植）→ **coder（本轮磁力确认链假 toast 修复）**。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| （历轮至 20261215 四轮） | phase-01/02/05 规格三层 + 产品端全量实现 + MDM 引擎移植 + 加固测试族 + FR-03-14 demo 六面同构 + QA 遗留全清 + phase-03 产品端 FR-03-01–13 全量 + 磁力会话四根因修复 + 三轮实网复现-修复-验证闭环 + 退出三层修复 + 元数据窗口 64→69 + DHT 查找算法移植 qBt/libtorrent traversal_algorithm（TraversalLookup 有序结果集/双超时/收敛 K alive/8 契约单测） | 已交付（历轮 handoff 归档） | 全量 1677P/0F 基线（历轮归档） |
| **coder（本轮，20261215 五轮）** | **磁力确认链假 toast 修复（qBt 口径）**：`dlg_confirm_add_bt` 确认链重排——磁力判定前移到路径 normalize 之前（磁力链不再被 `normalize_save_dir` 的 cwd.join 分支改写成 `<cwd>/magnet:?…`）；新增 `magnet_same_target` 匹配（raw 全等捷径 + btih 等价匹配），bt_magnet 命中即复用窗口内存元数据（`TorrentMeta::from_info_bytes`）直建任务，任务落库 `bt.magnet/btih_hex/info_bytes_b64`（引擎 `start_bt_from_slot` 既有 info_bytes_b64 通道承接，引擎侧零改动）；磁力形态但窗口无元数据保持拦截（toast「请输入种子文件路径」对齐窗口入口语义）；+4 新契约单测（磁力直接建任务不碰文件路径/仅添加暂停态/btih 等价输入复用元数据/无元数据磁力拦截文案） | 已交付 | 见下验证证据 |

### 遗留受限项（当前有效）
- **规格面同步待 specifier 轮**（沿袭）：D123②/FR-03-14④ 仍载「模态 64×9」，操作者 20261215 指令宽度 +5 → 现行实现 69×9（产品+demo 同步）。操作者指令优先；`mission/phase-03.md` 与 `features/17-magnet-task.feature` 的 64×9 文案需下轮 specifier 同步（coder 不得改 mission 面，特此登记）。
- **LSD 多播端到端沙箱受限**（沿袭）：多播组回环无路由，纯函数级覆盖；多播端到端验收归 QA harness（15-pex-lsd-qa 场景 04）。
- **磁力会话 tracker 通道暂未接代理**（沿袭）：MetaSessionSpec 无 proxy_endpoint，tracker 直连；QA fixture 走本地 tracker 不受影响。
- **沿袭登记（非本轮域）**：PTY verify 家族环境沿袭失败（verify_ezr 19 项/trackers T0+T3/phase2_ui C1×2/v172 A3/A4/B3/size_move A/B×3/check_popup 2 项/scrollbar TypeError——20261110「不修」沿袭）。
- pyte/bencodepy/libtorrent/websockets 依赖脚本需 pip install；cargo 不在默认 PATH，经 `$HOME/.cargo/bin` 调用；`project/ezr/rust-toolchain.toml` channel=nightly 无日期。
- **QA 四新 fixture 仍未开工**（沿袭）：suite_dht/suite_pex_lsd/suite_bep10_fast/suite_magnet_task 对应 14/15/16/17-qa.md——归 QA 轮可执行化。
- **历轮 live 实网复测仍待操作者环境执行**（沿袭，非阻塞）：live 三件套（#[ignore]）在沙箱已验证；建议操作者在自己网络环境复跑同一磁力 `92438BE30C6E30CA22084F8394852BCAAE05D2AE` 确认秒级元数据获取（`cargo test --bin ezr live_real_network_dht_peer_discovery -- --ignored --nocapture` 与 `cargo test --bin ezr live_real_network_magnet_metadata_session -- --ignored --nocapture`）。
- **本轮实网端到端未验证**（新登记，非阻塞）：本轮为 UI 确认链修复，4 个契约单测已锁定磁力确认行为（建任务/元数据落库/拦截文案）；磁力「元数据窗口 → 添加 BT 任务 → 引擎启动下载」的端到端路径与四轮前实网验证无差异（引擎启动面零改动），建议操作者实机按原路径复测磁力添加全流程。
- 本轮无 blocked 事项。

### 实现定义值登记（累计覆盖为最新全量）
- **产品侧 D44–D134 沿袭全部有效**（全表见 `mission/phase-03.md` v1.2 §3）；历轮实现定义值沿袭有效；四轮 traversal 登记值（SHORT_TIMEOUT_SECS=2/TraversalLookup 有序 cap 100/收敛 K alive/种子 K_BUCKET_SIZE/RETRY_QUERY_SECS=30）沿袭有效。
- **本轮 coder 实现定义值新增/修订（规格未锁定的实现裁量，登记供 QA/复审对账）**：
  1. **磁力确认链匹配口径 = btih 等价**（`magnet_same_target`：raw 全等捷径优先，否则对输入 parse 后比对 `btih_hex`；窗口字段磁力态禁止键入编辑，btih 等价匹配为粘贴/未来放开编辑的防御口径，与 `btih_task_exists` 判重一致）；
  2. **磁力任务 source/url 落库 = 输入框当前磁力链原样**（trim 后不做任何路径改写；`bt.magnet` 落库 = 窗口打开时的链，两者在 btih 等价输入编辑形态下允许字面不同）；
  3. **磁力形态无窗口元数据的拦截 toast = 「⚠ 请输入种子文件路径」**（保持原设计拦截文案；语义为「元数据窗口获取后再建任务」，非文件路径提示）；
  4. **磁力拦截分支同时聚焦种子字段（focus_field(0)）**（与空输入分支同构，旧实现不聚焦）。

## 二、当前产出情况

### 本会话产物清单（git 变更面 = project/ezr 产品+测试面、notes、handoff）
1. `project/ezr/src/app/bt_dialog.rs`：
   - `dlg_confirm_add_bt` 确认链重排：空输入检查 → `magnet_state` 判定（`magnet_same_target`）→ 磁力形态无元数据拦截（含 focus_field(0)）→ 仅文件路径走 `normalize_save_dir` → 既有 sel_cnt/判重/元数据解析/建任务链不变；
   - 新增顶层私有函数 `magnet_same_target(ms, raw) -> bool`（raw 全等捷径 + `crate::bt::magnet::parse` btih 等价比对）；
   - 新增 4 个契约单测：`magnet_confirm_creates_task_directly_without_torrent_file`（立即下载：任务创建、url=磁力链原样、bt.magnet/btih_hex/info_bytes_b64 落库对账、零路径类 toast）、`magnet_confirm_add_only_keeps_paused`（仅添加 = Paused）、`magnet_confirm_matches_by_btih_when_field_differs`（btih 等价输入复用内存元数据）、`magnet_input_without_dialog_metadata_still_rejected`（无元数据磁力拦截 + 文案锁定）。
2. `project/notes/architecture.md`（本轮 2 条新经验 + 「BT 种子路径归一接线点」条目修订）+ `project/notes/INDEX.md`（本轮摘要行登记）。
3. `project/handoff.md`：本文件。

### 验证证据
| 验证项 | 结果 | 命令（cwd = project/ezr，可复现） |
|---|---|---|
| 全量单测 | **1681P / 0F**（基线 1677P 精确 +4：bt_dialog 磁力确认 4 新测试；3 ignored = live 三件套不计入） | `cargo test --bin ezr`（421s，日志 `.work/tmp/full-test-r5.log`） |
| 磁力相关单测 | **12P / 0F**（bt_dialog 4 新 + cmd/magnet/metasession/keys 既有 8） | `cargo test --bin ezr magnet` |
| TDD 红复现 | 修复前 3 新测试失败，toast 精确 = `Some("⚠ 无法读取种子文件")`（与操作者报告现象一致） | （红阶段输出已留档 handoff 叙述，复现可 revert 后跑 `cargo test --bin ezr magnet_confirm`） |
| fmt / clippy | --check CLEAN；--all-targets 0 警告（基线 0 恒等） | `cargo fmt --check`；`cargo clippy --all-targets` |
| 工作区边界 | 本轮改动全部位于 project/** | `git status --short` |

### 对账口径
- **测试计数链**：基线 1677P（20261215 四轮 handoff）→ 本轮 1681P（+4：bt_dialog 磁力确认契约单测 4 项；零删除零跳过；live 三件套 #[ignore] 不计入 passed）。
- **qBt 对齐点（AddNewTorrentDialog::accept 口径）**：①元数据在内存（m_torrentInfo）时直接由内存构造任务、不检查任何文件路径 → ezr `magnet_state` 命中走 `TorrentMeta::from_info_bytes(&ms.info_bytes)`，`fs::read` 分支不再可达；②磁力输入按链接语义传递 → ezr 磁力情形 source 不经 `normalize_save_dir`；③无元数据的磁力由引擎后续获取元数据（qBt）在 ezr 的对应面 = 引擎必须携带元数据启动（`start_bt_from_slot` 磁力臂依赖 info_bytes_b64），故 UI 层保持「无元数据磁力拦截、引导走元数据窗口」（D123① 元数据阶段不建任务的既有裁决口径），非缺陷。
- **缺陷根因闭环**：`normalize_save_dir` 的 cwd.join 分支把 `magnet:?xt=…` 拼成 `<cwd>/magnet:?xt=…` → `m.link.raw == source` 全等匹配失败 + `source.starts_with("magnet:?")` 失真（前缀已是 cwd 路径）→ 落入 `fs::read` 分支读不存在的「路径」→ toast「⚠ 无法读取种子文件」（操作者报告的「没找到种子文件」）。修复后磁力判定前移 + 磁力输入原样保留，根因路径整体消除。

### 待办与待批（未决项）
- 无 blocked。操作者指令「参考 qtorrent 解决策略修复磁力添加 toast 缺陷」已完成——修复 + 4 契约单测锁定，全量 1681P/0F。
- 提示（非本轮域）：①规格面 64×9 → 69×9 文案同步归 specifier 轮（见遗留受限项第一节）；②建议操作者实机复测磁力添加全流程（元数据窗口 → 立即下载/仅添加 → 任务列表/启动下载）；③QA 四新 fixture（14/15/16/17）可执行化归 QA 轮；④历轮 live 三件套实网复测建议仍有效（见遗留受限项）。

### 移交建议
- 本轮改动集中在 `app/bt_dialog.rs::dlg_confirm_add_bt` 确认链（+1 私有函数 + 4 单测），FR-03 行为契约不变（缺陷修正），KRPC/traversal/metasession/引擎面零改动。操作者确认修复后可选择：**six-pack/QA**（17-magnet-task QA 可执行化 + 磁力端到端 fixture 参考 bt::metasession 本地 seeder 模式）、specifier（69×9 规格面同步）或 cleaner/architect/hardender 常规加固链。

By coder.
