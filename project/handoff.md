# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/coder（20261217 十四轮——磁力部分勾选下载重启进度清零修复轮：D145 trusted_done 下载态重启解除 seeding 门控 + q 退出链 BT 优雅暂停 PauseBt = 操作者钦定「磁力部分勾选与 .torrent 同下载策略」裁决落实；phase-03 v1.3 + mission v1.77 沿袭）**
> 路径：specifier（20261210 遗留清理轮）✓ → coder ✓ → cleaner ✓ → architect ✓ → hardender ×3 ✓ → QA ×2 ✓ → specifier（20261214 phase-03 建档）✓ → coder（20261214 demo 同构 + bug 轮）✓ → QA（20261214-2）✓ → coder（20261215 一轮 FR-03-01–13）✓ → coder（二轮 磁力四根因）✓ → coder（三轮 实网闭环 + 退出）✓ → coder（四轮 DHT traversal）✓ → coder（五轮 假 toast）✓ → coder（六轮 DHT/PEX 默认值 + 退出延迟）✓ → coder（七轮 元数据 DHT/BEP-9）✓ → coder（八轮 BEP-10 发送口径）✓ → coder（九轮 DHT/PEX peer 获取差距）✓ → coder（十轮 做种态重启十缺陷）✓ → coder（十一轮 做种重启跨界 piece + 进度长平台）✓ → coder（十二轮 做种校验窗页签归属 + 空格停止消失）✓ → coder（十三轮 磁力部分勾选进度口径）✓ → specifier（20261217 规格面同步）✓ → **coder（本轮，20261217 十四轮）**
> 会话：six-pack-coder-20261217-magnet-resume（上游交接 = handoff.md 历史总账 + 操作者十四轮指令：执行 six-pack/coder 修复磁力链多文件 BT 任务单勾选下载「q 退出重启进度清零」，与 .torrent 创建的 BT 任务同下载策略；ezr 不需要兼容旧的版本）
> 环境：nightly（rust-toolchain.toml）经 rsproxy 镜像装齐（rustup 1.29.3 / rustc 1.100.1 stable + 1.102.0-nightly 本轮重装验证）；cargo 经 `$HOME/.cargo/bin`（新 shell 先补 PATH 注入）；cargo registry rsproxy（`~/.cargo/config.toml` 本轮按交接记录重建）；全量测试 `CARGO_INCREMENTAL=0 cargo test --bin ezr` 本轮实测 ≈217s；沙箱盘 9.9G（本轮后余 6.4G）；PTY 探针 pyte/torf 沿袭。**本轮验证口径 = 全量 1733P/0F/3I（基线 1730P/0F + 本轮 3 新测试）+ fmt CLEAN + clippy --all-targets 0 警告。**

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 MDM 移植 + BT 引擎 + TUI）。需求权威 = `mission.md`（v1.77）+ `mission/phase-01.md` + `phase-02.md` + `phase-03.md`（v1.3）+ `phase-04.md` + `phase-05.md`；ezr 不做旧版本兼容（操作者钦定沿袭）。
- ezr-demo：仓内 TUI 界面演示原型（镜像参照物）。本轮零改动（demo 在 project/ 工作区之外；漂移登记待办见下）。
- 前轮链条：specifier → coder → cleaner → architect → hardender（×3）→ QA（×2）→ specifier（phase-03）→ coder（demo 同构 + bug 轮）→ QA（遗留清理）→ coder（FR-03-01–13）→ coder（磁力四根因）→ coder（实网闭环 + 退出修复）→ coder（DHT traversal）→ coder（假 toast）→ coder（DHT/PEX 默认值 + 退出延迟）→ coder（元数据 DHT/BEP-9）→ coder（BEP-10 发送口径）→ coder（DHT/PEX peer 差距）→ coder（做种态重启十缺陷）→ coder（十一轮 双缺陷）→ coder（十二轮 双缺陷）→ coder（十三轮 进度统计口径）→ specifier（规格面同步）→ **coder（本轮 重启进度清零修复）**。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| （历轮至 20261217 十三轮 + specifier 规格同步） | phase-01/02/05 规格三层 + 产品端全量实现 + MDM 引擎移植 + 加固测试族 + FR-03 全量 + 磁力会话根因链 + DHT traversal/PEX/LSD + 做种态重启十缺陷 + trusted_done 跨界 piece 采信（做种态） + requests_per_piece 整片申领 + in_done_group 页签分组 + partial_selected_bytes/report_downloaded 进度口径 + 规格锁值 D135–D147 入 phase-03 v1.3 | 已交付（历轮 handoff 归档） | 全量 1730P/0F 基线（十三轮） |
| **coder（本轮，20261217 十四轮）** | **磁力部分勾选下载重启进度清零双根因修复**：①`bt/engine/mod.rs` 启动预填环——跨界 piece（`selected_bytes_of_piece(p) != piece_len(p)`）的 trusted_done 采信解除 `spec.seeding` 门控：下载态重启（sidecar 快路径 + recheck 路径）与做种态同口径采信快照位图（qBt fastresume 同源），整块选中 piece 照常盘验（BugC 缺损检测保留）；十轮 D140 沿袭遗留「recheck 路径引入 trusted_done」裁决就此落实（无 sidecar 时 trusted_done = 注册表 bt_done_blocks 快照）；②`app/engine/mod.rs` `App::shutdown`——q 退出按协议分流：BT 任务发 `Cmd::PauseBt`（引擎 Pause 臂 `save_bt_sidecar_full` 收尾 + stopped announce），HTTP 照旧 `Cmd::Pause`（原实现 BT 收到 HTTP 通道 no-op 后走 Cancel 臂，Cancel 不落 sidecar_full，黄块与末秒 done 集每次退出都丢） | 已交付 | 见下验证证据 |

### 遗留受限项（当前有效）
- **demo 镜像漂移两处（沿袭，归后续 coder 轮 FR-03-14⑤ demo 同构面，本轮未触碰）**：①demo 元数据窗口零连接文案仍为 `未发现 peer，持续重试中…`（产品八轮已改 `正在发现并连接 peer…`，demo src/ui/meta.rs:75 + 守卫 ui/mod.rs:2574/2584 同旧形态）；②demo docs《ezr-demo UI界面及交互设计规范》元数据窗口几何仍载 64×9 两处（910/2030 行）+ 零连接文案引用一处（2042 行）。ezr-demo/ 在 project/ 工作区之外，操作者指令即可销项。本轮修复属引擎/退出链内部语义，demo sim 无此面，无需同构。
- **边界 piece 未选中前缀调度语义（十三轮登记沿袭，非缺陷）**：piece 内块申领自 begin=0 线性铺开，首个边界 piece 的未选中前缀先占管线——64 KiB/s × 1 MiB 前缀 ≈ 14-16 s 内速度 > 0 而选中进度仍 0%。属调度语义非统计缺陷；优化口（refill 对边界 piece 选中段优先申领）归后续轮裁决。
- **跨界 piece 采信的信任锚边界（本轮登记，与 D145 同源）**：下载态/做种态重启对跨界 piece 均按快照位图采信免盘验——该信任锚 = 下载期内存整块 SHA-1 过验史；跨重启的盘上损坏若恰好只落在跨界 piece 选中段，盘验无法发现（未选区字节不在盘上，整块 SHA-1 无从计算）。整块选中 piece 照常盘验（缺损仍降级）。qBt fastresume 同源口径，操作者如要求更强校验可指令后续轮（代价 = 恢复无法免重下）。
- **q 退出链的卡点残留（本轮登记，低影响）**：①退出中校验（Verifying）任务仍走 Cancel 收尾（无 sidecar_full 保存）——restore 将 Verifying→Queued，重启后走 recheck/快照口径，选中段盘上数据完备的 piece 可免重下，跨界片按注册表快照采信，实际进度损失面 ≈0，暂不动；②`App::shutdown` 300ms 等待窗内引擎 BtStopped 事件不回填注册表（save_registry 先于事件消费）——注册表 downloaded ≤1s 陈旧，重启以 sidecar/快照为权威口径，无用户可见影响。
- **QA fixture 仍未开工**（沿袭）：suite_dht/suite_pex_lsd/suite_bep10_fast/suite_magnet_task 对应 14/15/16/17-qa.md 归 QA 轮可执行化；十三轮建议把「部分勾选下载初期进度/大小非零」纳入 09-bt-engine / 01-tui-display 回归（判据 = `engine_progress_reports_partial_bytes_before_first_piece_done` + repro13.py A/B 对照法）；本轮补「q 重启进度保留」回归判据 = 本轮两引擎测试（`bt_download_restart_trusts_boundary_pieces_from_sidecar` / `bt_download_recheck_trusts_boundary_pieces_from_snapshot`）。
- **LSD 多播端到端沙箱受限**（沿袭）：多播组回环无路由，纯函数级覆盖；多播端到端验收归 QA harness（15-pex-lsd-qa 场景 04）。
- **磁力会话 tracker 通道暂未接代理**（沿袭）：MetaSessionSpec 无 proxy_endpoint，tracker 直连。
- **沿袭登记（非本轮域）**：PTY verify 家族环境沿袭失败（20261110「不修」沿袭）；live 三件套 #[ignore] 沿袭，实网复测以操作者实机为准；沙箱对 0314831 磁力链的实网会话未收敛（非代码缺陷，live 复测以 92438be 为准）；历史轮沙箱探针脚本会话级不归档。
- pyte/torf 依赖脚本需 pip install；cargo 经 `$HOME/.cargo/bin`；磁盘空间沙箱盘 9.9G（bin/swarm complete 会自动清理 target/ 等构建缓存）。
- **工具显示伪影纪律（沿袭，environment.md 已沉淀）**：bash 通道回显把 `[h` 序列吞掉（`[http]` 显示为 `ttp]`）——文件内容核对必须 Read 工具/python 布尔断言，看到 `ttp]` 先怀疑显示伪影再定案。
- 本轮无 blocked 事项。

### 实现定义值登记（累计覆盖为最新全量）
- **产品侧 D44–D147 全部有效**：D44–D59 见 phase-02 §3、D60–D119 见 phase-02 各行、D120–D147 见 phase-03 v1.3 §3（十三轮后 specifier 同步轮全部锁值入规格）。
- **本轮行为面变化（待 specifier 下轮锁值入规格，登记值如下）**：
  - **D148（建议编号）BT 下载态重启跨界 piece 采信**：启动预填环对 `selected_bytes_of_piece(p) != piece_len(p)` 的 covered piece 跳过盘验，在 `spec.trusted_done` 中则直接入 done（downloaded += 选中字节）；不在则跳过等待重下。trusted_done 来源 = sidecar done 集（快路径）/注册表 bt_done_blocks 快照（recheck 路径）/任务内存 done_blocks（同会话暂停续跑）。整块选中 piece 照常逐块盘验，缺损仍降级（BugC/D140 语义保留）。
  - **D149（建议编号）q 退出 BT 优雅暂停**：`App::shutdown` 对 Downloading 态 BT 任务发 `Cmd::PauseBt`（引擎 Pause 臂落 `save_bt_sidecar_full` = done ∪ partial + stopped announce），HTTP 任务照旧 `Cmd::Pause`；Cancel 臂不再出现在正常退出链。

## 二、当前产出情况

### 本会话产物清单（git 变更面 = 产品代码 2 文件 + notes 3 文件 + 工具侧经验 1 文件 + handoff 本文件改写）
0. `packs/_common/engineering.md`：「长验证输出只纯落盘重定向」条款扩面追加改状态控制脚本同禁句（bin/swarm begin 被 `| head` SIGPIPE 截断 → session 标记未落盘、status 显示无会话的实录与判据；跨项目通用经验按宪法第三章分流条款 + handoff-rule §5 写入工具侧，非制度修订——如操作者裁定不宜入 engineering.md 可指令回退，单条可撤）。
1. `project/ezr/src/bt/engine/mod.rs`：预填环 trusted_done 采信解除 `spec.seeding` 门控（`if spec.seeding && …` → `if …`，1 行）+ 新增引擎测试三件套基建与两测试：`make_multi_file_meta`（BValue 手拼多文件 metainfo）、`boundary_resume_fixture`（3 文件 48/40/48 KiB @32 KiB piece，选中文件跨 p1/p2 全跨界，盘上只写选中段）、`boundary_resume_spec`、`expect_boundary_resume_done` + 测试 `bt_download_restart_trusts_boundary_pieces_from_sidecar`（sidecar 快路径）与 `bt_download_recheck_trusts_boundary_pieces_from_snapshot`（recheck 路径，零 peer tracker 负路径钉死）。
2. `project/ezr/src/app/engine/mod.rs`：`App::shutdown` 协议分流 `Cmd::PauseBt`/`Cmd::Pause`（+6 行）+ 新测试 `shutdown_sends_pausebt_to_bt_downloading_tasks`（spy 引擎通道，BT=7 发 PauseBt、HTTP=8 发 Pause、BT 不得收 Pause 三断言）。
3. `project/notes/architecture.md`：十轮 trusted_done 条目门控句按 DRY 更新（「门控锚定 spec.seeding」→「初版锚定，十四轮解除」）+ 新增十四轮两条件（对称缺口逐路径核对判据 / 命令面协议分流复制判据）。
4. `project/notes/testing.md`：新增十四轮两条件（无 seeder 负路径钉死防假绿 / 多文件夹具 BtFile.path 含 name 首段）。
5. `project/notes/INDEX.md`：十四轮摘要行置顶。
6. `project/handoff.md`：本文件。

### 验证证据
| 验证项 | 结果 | 命令/方法（cwd = project/ezr，可复现） |
|---|---|---|
| TDD 红相（修复前） | 3 新测试全 FAIL：引擎两测「下载态重启必须采信 trusted_done 跨界片并立即完成（不得等待重下）」10s 超时红 + shutdown 测「BT 任务不得走 HTTP 通道 Cmd::Pause」panic 红 | `CARGO_INCREMENTAL=0 cargo test --bin ezr boundary`（修复前实跑留档） |
| 聚焦绿相 | `bt_download_restart_trusts_boundary_pieces_from_sidecar` / `bt_download_recheck_trusts_boundary_pieces_from_snapshot` / `shutdown_sends_pausebt_to_bt_downloading_tasks` 3/3 PASS | `cargo test --bin ezr trusts_boundary` + `cargo test --bin ezr shutdown_sends_pausebt` |
| 全量测试 | **1733P / 0F / 3I**（基线 1730P/0F + 3 新测试，计数自洽；217s） | `CARGO_INCREMENTAL=0 cargo test --bin ezr` |
| fmt 基线 | CLEAN（改动已收敛进 fmt） | `cargo fmt --all && git diff --stat`（仅 2 产品文件 + 预期面） |
| clippy 基线 | --all-targets **0 警告**（含 nightly 新 lint redundant_guards 修正后） | `CARGO_INCREMENTAL=0 cargo clippy --all-targets` |
| RAG 索引 | 产出写入后增量刷新 | `bin/rag/rag index project --types md,rs,py,toml,yaml` |

### 对账口径
- **测试计数链**：1730（十三轮基线）+ 3（本轮新测试：引擎 ×2 + app shutdown ×1）= 1733P/0F/3I，全量实跑复算自洽；既有测试零改动、零删除。
- **产品代码改动面**：`bt/engine/mod.rs` 1 行门控解除（预填环）+ `app/engine/mod.rs` shutdown 分流 6 行；测试与基建均为追加，无既有行为测试翻转——本轮修复对既有绿测试零扰动（全量 0F 佐证）。
- **行为语义边界**：①采信语义与十轮 D145 做种态完全同构（同一信任锚、同一跳过谓词），仅解除触发路径限制；②q 退出链从「Cancel（不落盘）」变为「Pause（落 sidecar_full）」，与手动空格暂停同一条收尾路径；③磁力任务与 .torrent 任务在引擎层本就同构（引擎无 magnet 分支），本轮修复后两者重启口径一致——操作者「相同下载策略」目标达成。
- **实机复测建议（可选）**：操作者实机对同一磁力链（多文件、单勾选）走「下载中 q 退出 → 重启 ezr」，预期任务列表进度从快照恢复（非 0%）、pieces 窗绿块保留；对照 .torrent 任务行为一致。

### 待办与待批（未决项）
- 无 blocked。**待操作者批准（否决窗口）**：①本轮 D148/D149 行为面（登记值见「实现定义值登记」，均为已验收实现事实的登记，如对信任锚边界或退出链收尾有异议可指令回退——单点改动，`bt/engine/mod.rs` 预填环 1 行 / `app/engine/mod.rs` 分流 6 行）；②D148/D149 编号与入规格归属归下一 specifier 轮裁决。
- **demo 镜像同步**（归后续 coder 轮，FR-03-14⑤ 面，沿袭）：零连接文案 + docs 几何，与本轮改动面无关。
- **边界 piece 未选中前缀调度优化口**（十三轮登记沿袭）：归后续轮裁决。
- **QA fixture 可执行化**（归 QA 轮）：suite_dht/suite_pex_lsd/suite_bep10_fast/suite_magnet_task 四套件 + 「q 重启进度保留」（本轮判据 = 两引擎测试）与「部分勾选初期进度非零」（十三轮判据）纳入 09/01 回归。

### 移交建议
- 操作者确认本轮锁值后可选择：**six-pack/specifier**（把 D148/D149 落入 phase-03 v1.3 规格面与 features/09/17 对应断言，沿十三轮后同步轮先例）、**six-pack/QA**（fixture 可执行化 + 本轮判据覆盖面核对）、或 cleaner/architect/hardender 常规加固链。
- 若实机复测发现残留场景（如跨重启盘上损坏误采信边界片），直接指令下一轮：recheck 路径可引入「mtime/size 指纹比对」类 qBt fastresume 完整性门（规格注记级改动）。

By coder.
