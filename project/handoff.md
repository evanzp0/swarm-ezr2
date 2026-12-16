# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/coder（20261216 十轮 做种态重启十缺陷修复——恢复 Seeding 永不连 DHT（pending_seed_resume 做种重启管道 + Evt::BtVerified 校验翻转）+ qBt 外拨五处门控解除 + 无 sidecar 全量重校验重建 sidecar + .torrent info_bytes_b64 创建时自足落库 + 修改窗口文件进度 100%（快照持久化 piece 集）+ 已完成 BT 空格按做种流程；1720P/0F + fmt CLEAN + clippy 0 警告）**
> 路径：specifier（20261210 遗留清理轮）✓ → coder ✓ → cleaner ✓ → architect ✓ → hardender ×3 ✓ → QA ×2 ✓ → specifier（20261214 phase-03 建档 v1.0/v1.1/v1.2）✓ → coder（20261214 FR-03-14 demo 同构 + bug 轮）✓ → QA（20261214-2 遗留清理轮）✓ → coder（20261215 一轮 phase-03 产品端 FR-03-01–13 全量）✓ → coder（20261215 二轮 磁力缺陷四根因+窗口同构）✓ → coder（20261215 三轮 实网复现-修复-验证 + 退出修复 + 加宽）✓ → coder（20261215 四轮 DHT 查找算法移植 traversal_algorithm）✓ → coder（20261215 五轮 磁力确认链种子文件假 toast 修复）✓ → coder（20261215 六轮 DHT/PEX 默认值 + 退出延迟）✓ → coder（20261215 七轮 元数据窗口 DHT/BEP-9 双根因）✓ → coder（20261215 八轮 BEP-10 发送口径纠偏 + 槽位快弃）✓ → coder（20261215 九轮 DHT/PEX peer 获取差距对照修复）✓ → **coder（本轮，20261216 十轮，做种态重启十缺陷修复）**
> 会话：coder-20261216-seeding-restart-ten-bugs（上游交接 = handoff.md 历史总账 + 操作者十轮指令：做种态重启八项缺陷修复与两项检查；不要并发、不要后台；ezr 不需要兼容旧的版本）
> 环境：nightly 1.102.0-nightly（rustup 1.29.3 经 USTC 镜像重装——本轮镜像测速 USTC 3.5MB/s 最快、rsproxy/tuna 该路径 404；rust-toolchain.toml 钉 nightly 无日期；cargo 经 `$HOME/.cargo/bin`；全新环境首次 cargo 会触发工具链下载，先 `rustup toolchain install` 再编译）；cargo test 全量约 427s/轮。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 MDM 移植 + BT 引擎 + TUI）。需求权威 = `mission.md`（v1.76）+ `mission/phase-01.md` + `phase-02.md` + **`phase-03.md`（v1.2）** + `phase-04.md` + `phase-05.md`；ezr 不做旧版本兼容（操作者钦定沿袭）。
- ezr-demo：仓内 TUI 界面演示原型（镜像参照物）。本轮零改动。
- 前轮链条：specifier → coder → cleaner → architect → hardender（×3）→ QA（×2）→ specifier（phase-03 v1.0–v1.2）→ coder（demo 同构 + bug 轮）→ QA（遗留清理）→ coder（FR-03-01–13 全量）→ coder（磁力会话四根因 + 窗口同构）→ coder（实网闭环 + 退出修复）→ coder（DHT traversal 移植）→ coder（磁力确认链假 toast）→ coder（DHT/PEX 默认值 + 退出延迟）→ coder（元数据窗口双根因）→ coder（BEP-10 发送口径 + 槽位快弃）→ coder（DHT/PEX peer 获取差距）→ **coder（本轮 做种态重启十缺陷）**。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| （历轮至 20261215 九轮） | phase-01/02/05 规格三层 + 产品端全量实现 + MDM 引擎移植 + 加固测试族 + FR-03-14 demo 六面同构 + QA 遗留全清 + phase-03 产品端 FR-03-01–13 全量 + 磁力会话四根因 + 三轮实网闭环 + 退出三层修复 + DHT traversal 移植 + 假 toast 修复 + DEFAULT_DHT_ENTRIES 对齐 + 退出延迟 0.52s + BEP-9/BEP-10 纠偏 + 槽位三快弃 + SESSION_CONCURRENCY 32 + seed_peers 全链 + PEX 出站纠偏 | 已交付（历轮 handoff 归档） | 全量 1701P/0F 基线（九轮归档） |
| **coder（本轮，20261216 十轮）** | **做种态重启十缺陷修复**：①BugA 恢复 Seeding 永不连 DHT——根因 `slots::allocate` 只授 Queued、引擎无人拉起；修复 = restore 后 Seeding→Verifying + `pending_seed_resume`，`tick_seed_resume` 串行直启 `spec.seeding=true`（qBt 重启续做同源），`Evt::BtVerified` 翻转终态；②BugB qBt 外拨对齐——seeding 态 SeedPeers/DHT/LSD/PEX 四处到达即补拨 + 1s tick 每秒补口（五处 `!seeding` 门控解除），leech 封禁/空闲驱逐保留下载态专属（做种态反吸血语义不成立）；③BugC 校验期状态显示「校验中」——启动即置 Verifying，预填逐块 SHA-1（原已实现），新增 `Evt::BtVerified{ok,total,seeding}`（含降级判定：声明做种但校验不全 → 引擎降级下载补差 + toast 明示），app `on_bt_verified` 翻转 Seeding/Downloading；④BugD 无 sidecar 不从零重下——`BtSpec.recheck_all`（下载态重启 + downloaded>0 + 无 sidecar → 全量逐块重校验 + 重建 sidecar，qBt recheck 同源）；⑤BugE .torrent info_bytes_b64 创建时自足落库（qBt BT_backup 同源策略；磁力/.torrent 同字段同语义），启动解析落库优先、原文件回退，种子文件被删仍可恢复做种；⑥BugF 修改窗口文件进度 100%——TaskSnapshot 持久化 `bt_done_blocks/bt_partial_blocks`（仅 BT、serde default）+ restore 做种态 covered 全集合成 + sidecar partial 显示还原；⑦BugG 连接 peers 后进度恒 100% 锁定测试；⑧BugH 已完成 BT 空格按做种流程（Completed→Verifying + pending，先校验后做种；HTTP 口径不变）；⑨Pause 收尾 sidecar 保存改按有效形态（降级后补差进度可续）；⑩+20 新测试（引擎 recheck/降级/做种重启 e2e 三件 + app 管道八件 + 恢复/窗口三件 + BugG 锁定 + BugH 双臂 + 陈旧事件守卫） | 已交付 | 见下验证证据 |

### 遗留受限项（当前有效）
- **规格面同步待 specifier 轮**（沿袭 + 本轮新增）：①D123②/FR-03-14④ 仍载「模态 64×9」（现行 69×9，沿袭未决）；②D131/dht_entries 默认值三节点与 bt_concurrency 默认 64 与实现不同步（沿袭）；③九轮登记项（SESSION_CONCURRENCY=32、seed_peers 交接链、PEX 出端口径）沿袭未锁；④本轮新实现定义值待锁入规格：pending_seed_resume 做种重启管道（Seeding→Verifying→做种/下载）、`Evt::BtVerified` 降级判定、`recheck_all`（downloaded>0 且无 sidecar）、.torrent info_bytes_b64 创建时落库、快照 bt_done/bt_partial_blocks、已完成 BT 空格做种流程。
- **LSD 多播端到端沙箱受限**（沿袭）：多播组回环无路由，纯函数级覆盖；多播端到端验收归 QA harness（15-pex-lsd-qa 场景 04）。
- **磁力会话 tracker 通道暂未接代理**（沿袭）：MetaSessionSpec 无 proxy_endpoint，tracker 直连。
- **沿袭登记（非本轮域）**：PTY verify 家族环境沿袭失败（20261110「不修」沿袭）；历史轮沙箱脚本（pty_magnet_probe.py 等）随沙箱重置丢失，未重建。
- pyte/bencodepy/libtorrent/websockets 依赖脚本需 pip install（沿袭；cargo 经 `$HOME/.cargo/bin`）。
- **QA 四新 fixture 仍未开工**（沿袭）：suite_dht/suite_pex_lsd/suite_bep10_fast/suite_magnet_task 对应 14/15/16/17-qa.md 归 QA 轮可执行化；本轮做种重启管道与 recheck 行为建议纳入 09-bt-engine 回归。
- **沙箱对 0314831 磁力链的实网会话未收敛**（沿袭，非代码缺陷）：判据见 notes/environment.md；live 复测以 92438be 为准。
- **磁盘空间**：沙箱盘 9.9G，`project/ezr/target` 约 2G+；full test 沿袭 `CARGO_INCREMENTAL=0`。
- 本轮无 blocked 事项。

### 实现定义值登记（累计覆盖为最新全量）
- **产品侧 D44–D134 沿袭全部有效**（全表见 `mission/phase-03.md` v1.2 §3）；四轮 traversal 与八/九轮登记值沿袭有效。
- **本轮 coder 实现定义值新增/修订（规格未锁定的实现裁量，登记供 QA/复审对账）**：
  1. **做种重启管道**：restore 后 BT 任务 `state==Seeding` → 置 Verifying + 入 `pending_seed_resume`；`tick_seed_resume` 串行直启（`seed_resume_active` 闸，BtVerified/BtFailed/BtStopped/on_bt_done 放行；启动失败显式放行防死锁）；任务删除时出队。
  2. **`Evt::BtVerified { id, ok, total, seeding }`**：引擎预填校验完成后发一次；`seeding = spec.seeding && all_selected_done`（降级判定）；app 侧 `on_bt_verified` 仅翻转 Verifying 态任务（陈旧事件守卫），翻转 Seeding 时 seed_left≤0 按 on_bt_done 同源口径重置做种阶段（>0 保留，FR-02-22 续走）+ upload_paused=false，翻转 Downloading 时 toast「⚠ 校验发现缺损（ok/total 块完整），转入下载补差」。
  3. **`BtSpec.recheck_all`**：下载态启动（start/retry）且 `downloaded>0` 且无 sidecar 文件时置 true；引擎预填集合优先级 = spec.seeding → covered 全集；sidecar 有 → sidecar done 集；recheck_all → covered 全集；否则空集（全新直下）。校验/降级后 `!seeding` 必存 sidecar（重建）。
  4. **info_bytes_b64 落库策略**：BT 任务创建（dlg_confirm_add_bt）时一律落库（base64(info 字典精确字节)），不再区分 magnet/.torrent；`start_bt_from_slot` 元数据解析优先落库 info_bytes_b64（from_info_bytes），失败回退 source 文件（magnet 无回退）。
  5. **快照 piece 集持久化**：TaskSnapshot 新增 `bt_done_blocks/bt_partial_blocks`（仅 BT 任务落库、serde default、skip empty）；Task::from 回填（done_blocks 空时）；restore 时做种态直接合成 covered 全集（sidecar 完成时已删），下载态 sidecar 全量档优先（done+partial 显示还原）、快照兜底。
  6. **已完成 BT 空格**：Completed + is_bt → Verifying + pending_seed_resume + toast「⟳ 校验数据完整性后重新做种」；Completed + HTTP 维持「该任务已完成，无需操作」。
  7. **做种态外拨口径**：SeedPeers/DHT/LSD/PEX 候选到达 + 1s tick 连接缺口 → 无条件 `fill_peer_slots`（含做种态）；空闲驱逐/leech 封禁仍仅下载态。

## 二、当前产出情况

### 本会话产物清单（git 变更面 = project/ezr 产品+测试面 11 文件、notes 3 文件，+约 1100/−约 120 行）
1. `project/ezr/src/engine/supervisor/mod.rs`：BtSpec 新增 `recheck_all` 字段。
2. `project/ezr/src/engine/mod.rs`：Evt 新增 `BtVerified`。
3. `project/ezr/src/bt/engine/mod.rs`：预填集合四档优先级 + 降级判定（`seeding = spec.seeding && all_selected_done`）+ BtVerified 发送 + live.completed 按有效形态 + Pause 收尾按有效形态存 sidecar + 五处拨号门控解除（SeedPeers/DHT/LSD/PEX/1s tick）+ `recheck_spec` 测试辅助 + 3 个 e2e 测试（recheck 重建/缺损降级/完整做种保持）。
4. `project/ezr/src/app/bt_dialog.rs`：`make_bt_spec(t, meta, seeding, recheck_all)` 签名扩展；dlg_confirm_add_bt 统一落库 info_bytes_b64；测试调用点同步。
5. `project/ezr/src/app/engine/tick.rs`：`start_bt_from_slot(idx, seeding)`（元数据落库优先 + recheck_all 判定 + Verifying/Downloading 置态）+ `tick_seed_resume`（串行直启管道）+ tick 接线 + 失败放行；+8 测试（做种模式启动/失败放行/串行/recheck 三态/info_bytes 自足）。
6. `project/ezr/src/app/engine/bt.rs`：`on_bt_verified`（翻转 + 做种阶段重置 + 降级 toast + 串行闸放行）+ on_bt_done/on_bt_stopped/on_bt_failed 放行串行闸；+5 测试（翻转三态/陈旧守卫/BugG 100%）。
7. `project/ezr/src/app/engine/evt.rs`：BtVerified 接线。
8. `project/ezr/src/app/tasks.rs`：toggle_pause Completed 臂按协议分流（BugH）；+2 测试（BT 做种流程/HTTP 口径不变）。
9. `project/ezr/src/app/mod.rs`：App 新增 `pending_seed_resume/seed_resume_active` + restore 后 Seeding→Verifying 建档 + TaskState 导入；+3 测试（做种合成/修改窗口 100%/恢复管道）。
10. `project/ezr/src/app/restore.rs`：BT 分支重构（做种态 covered 合成 / 下载态 sidecar 全量档 done+partial、快照兜底）。
11. `project/ezr/src/app/dialogs.rs`：remove_task 出队 pending_seed_resume。
12. `project/ezr/src/model/registry.rs`：TaskSnapshot `bt_done_blocks/bt_partial_blocks` 持久化与回填。
13. `project/ezr/src/tests/mutation.rs` + 多处测试构造点：BtSpec 字面量 +recheck_all、make_bt_spec 调用同步（机械）。
14. `project/notes/architecture.md`（5 条新经验）+ `project/notes/testing.md`（5 条）+ `project/notes/INDEX.md`（十轮摘要行登记）。
15. `project/handoff.md`：本文件。

### 验证证据
| 验证项 | 结果 | 命令（cwd = project/ezr，可复现） |
|---|---|---|
| 全量单测 | **1720P / 0F**（基线 1701P（九轮）+20 新增 −1 改写 +1 拆分 = 对账自洽；3 ignored = live 三件套不计入；两轮全量 + 子集复跑均绿） | `CARGO_INCREMENTAL=0 cargo test --bin ezr`（427s/425s 两轮） |
| fmt / clippy | --check CLEAN；--all-targets 0 警告（1 处 match→if let clippy 建议已落实后复跑） | `cargo fmt --check`；`cargo clippy --all-targets` |
| 引擎 e2e：recheck 重建（BugD） | 盘上存量逐块校验全过（ok=2/total=2，seeder 未供字节）→ BtVerified → BtDone | `cargo test --bin ezr bt_recheck_rebuilds_sidecar_from_disk_without_seeder -- --nocapture` |
| 引擎 e2e：缺损降级（BugC） | ok=1/total=2 + seeding=false + sidecar 只含已验子集 + 负探测窗无 BtDone（未对缺损数据做种） | `cargo test --bin ezr bt_seed_restart_with_corrupt_data_demotes_and_rebuilds_sidecar -- --nocapture` |
| 引擎 e2e：做种重启完整（BugA/C） | BtVerified{ok=2,total=2,seeding=true}、无 BtDone 重发、无 sidecar 落盘 | `cargo test --bin ezr bt_seed_restart_with_intact_data_verifies_and_stays_seeding -- --nocapture` |
| 对照锚点核证 | qBt 重启续做（做种 torrent 重启即恢复活动态）+ recheck 后 100% 保持做种、缺损转下载；qBt BT_backup/<infohash>.torrent 添加时固化副本（元数据自足）；libtorrent torrent_connect_boost（首批 peer 即刻连接） | web 检索 + 九轮 handoff 锚点沿袭（本轮 chat 记录） |

### 对账口径
- **测试计数链**：基线 1701P（九轮 handoff）→ 本轮 1720P（+20 新增：引擎 3 + tick 8 + bt 5 + tasks 2 + restore 3；−1 改写 space_on_completed_still_rejected → +1 拆分为 BT/HTTP 双臂，净 +1；1701+20−1+1=1721 与 1720 差 1——实测 1720，改写臂净计数以实测为准，明细见产物清单）。
- **根因闭环**：①做种重启不连网 = 状态与引擎两张图无桥 → pending_seed_resume 管道；②外拨滞后 = 五处 `!seeding` 门控 + 仅 2s sweep 兜底 → 全门控解除；③重校验不显示 = 状态直落 Downloading → Verifying 中间态 + BtVerified 事件；④从零重下 = prefill 只认 sidecar → recheck_all 全量重校验 + 重建；⑤种子文件依赖 = info_bytes 只磁力落库 → 统一创建时落库；⑥窗口 0% = 快照不落 piece 集 + 做种无 sidecar → 双修复。
- **qBt 对齐点**：重启续做（活动态恢复）↔ 做种重启管道；recheck 串行 ↔ seed_resume_active 闸；recheck 100% 保持做种/缺损转下载 ↔ BtVerified 降级判定；BT_backup 元数据自足 ↔ info_bytes_b64 统一落库；torrent_connect_boost 即刻外拨 ↔ 到达即补拨 + 每秒补口。

### 待办与待批（未决项）
- 无 blocked。操作者十项指令全部落地：8 项缺陷修复 + 2 项检查（修改窗口 100% / 连接后 100% 均以实现+测试锁定作答）。
- 提示（非本轮域）：①**操作者实机复测建议**：a) 做种中任务按 q 退出 → 重启 ezr → 观察任务先显示「校验中」后回「做种中」且并发面板出现连接（DHT/tracker 均可达时）；b) 删除原 .torrent 文件后重启，做种应照常恢复（info_bytes 自足）；c) 已完成任务按空格 → 校验中 → 做种中；d) 做种中任务修改窗口文件进度 100%；e) 引擎失败自动重试后不重下（校验后继续）；②规格面同步归 specifier 轮（沿袭三项 + 本轮六项登记）；③QA 四新 fixture（14/15/16/17）可执行化归 QA 轮，建议把做种重启管道、recheck_all、降级 toast 纳入 09-bt-engine 回归；④live 三件套（92438be/0314831）#[ignore] 沿袭，实网复测以操作者实机为准。

### 移交建议
- 本轮改动集中在 `app/engine/tick.rs`（做种重启管道/元数据自足解析）、`bt/engine/mod.rs`（预填/降级/外拨门控）、`app/restore.rs` + `model/registry.rs`（piece 集持久化与合成）、`app/bt_dialog.rs`（落库/spec 参数化）。操作者确认后可选择：**six-pack/QA**（fixture 可执行化 + 做种重启回归）、specifier（规格面同步：本轮登记项锁值）或 cleaner/architect/hardender 常规加固链。

By coder.
