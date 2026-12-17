# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/coder（20261217 十三轮 磁力部分勾选下载初期进度 0%/已下载 0 B 修复——downloaded 口径升级 = done 片选中字节 ∪ 部分片已收块∩选中写计划（partial_selected_bytes + report_downloaded），BtProgress 两发射点 + BtStopped 同源换算；1730P/0F + fmt CLEAN + clippy 0 警告 + 实机 PTY A/B 对照双面锁定）**
> 路径：specifier（20261210 遗留清理轮）✓ → coder ✓ → cleaner ✓ → architect ✓ → hardender ×3 ✓ → QA ×2 ✓ → specifier（20261214 phase-03 建档）✓ → coder（20261214 demo 同构 + bug 轮）✓ → QA（20261214-2）✓ → coder（20261215 一轮 FR-03-01–13）✓ → coder（二轮 磁力四根因）✓ → coder（三轮 实网闭环 + 退出）✓ → coder（四轮 DHT traversal）✓ → coder（五轮 假 toast）✓ → coder（六轮 DHT/PEX 默认值 + 退出延迟）✓ → coder（七轮 元数据 DHT/BEP-9）✓ → coder（八轮 BEP-10 发送口径）✓ → coder（九轮 DHT/PEX peer 获取差距）✓ → coder（十轮 做种态重启十缺陷）✓ → coder（十一轮 做种重启跨界 piece + 进度长平台）✓ → coder（十二轮 做种校验窗页签归属 + 空格停止消失）✓ → **coder（本轮，20261217 十三轮）**
> 会话：six-pack-coder-20261217-13r（上游交接 = handoff.md 历史总账 + 操作者十三轮指令：磁力多文件任务只勾选一个文件下载，开始 1-2 分钟有下载数据有速度但进度百分比恒 0%、「任务详情」大小已下载字节恒 0 b；不要并发、不要后台；ezr 不需要兼容旧的版本）
> 环境：nightly（rust-toolchain.toml channel=nightly）经镜像装齐；cargo 经 `$HOME/.cargo/bin`（新 shell 先补 PATH 注入）；全量测试 `CARGO_INCREMENTAL=0 cargo test --bin ezr` 433s/轮；沙箱盘 9.9G；PTY 探针 pyte/torf 已装（pip 阿里云镜像）。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 MDM 移植 + BT 引擎 + TUI）。需求权威 = `mission.md`（v1.76）+ `mission/phase-01.md` + `phase-02.md` + `phase-03.md`（v1.2）+ `phase-04.md` + `phase-05.md`；ezr 不做旧版本兼容（操作者钦定沿袭）。
- ezr-demo：仓内 TUI 界面演示原型（镜像参照物）。本轮零改动。
- 前轮链条：specifier → coder → cleaner → architect → hardender（×3）→ QA（×2）→ specifier（phase-03）→ coder（demo 同构 + bug 轮）→ QA（遗留清理）→ coder（FR-03-01–13）→ coder（磁力四根因）→ coder（实网闭环 + 退出修复）→ coder（DHT traversal）→ coder（假 toast）→ coder（DHT/PEX 默认值 + 退出延迟）→ coder（元数据 DHT/BEP-9）→ coder（BEP-10 发送口径）→ coder（DHT/PEX peer 差距）→ coder（做种态重启十缺陷）→ coder（十一轮 双缺陷）→ coder（十二轮 双缺陷）→ **coder（本轮 十三轮 进度统计口径）**。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| （历轮至 20261217 十二轮） | phase-01/02/05 规格三层 + 产品端全量实现 + MDM 引擎移植 + 加固测试族 + FR-03 全量 + 磁力会话根因链 + DHT traversal/PEX/LSD + 做种态重启十缺陷 + trusted_done 跨界 piece 采信 + requests_per_piece 整片申领 + in_done_group 页签分组 | 已交付（历轮 handoff 归档） | 全量 1726P/0F 基线（十二轮归档） |
| **coder（本轮，20261217 十三轮）** | **磁力部分勾选进度统计口径修复**：`Evt::BtProgress`/`Evt::BtStopped` 的 downloaded 原本只累计「整片完成并过 SHA-1」的 done 片选中字节（recompute_downloaded），部分片已收块不计入——多文件磁力单选下载时首个 piece 完成前（2 MiB piece @64 KiB/s ≈ 32 s，实网 1-2 min）恒报 0 → 列表百分比 0.0% + 详情大小 0 B，而速度/并发面板走逐块线上口径照常显示。修复 = `pieceio::partial_selected_bytes`（部分片每块数据与该 piece 选中写计划逐文件段求交：段 [off,off+len) ∩ 块 [begin,begin+len) 钳片长，未选中文件段贡献恒 0）+ `report_downloaded(done_sum, pmap, partial)` 汇和；BtProgress 两发射点（事件臂 + 周期 tick 臂）与 report_stopped 全部换算。守恒不变量单测锁定：done+partial ≤ selected_total、全部字节到手 == selected_total。+4 新测试（pieceio 交集/片长钳制/守恒 3 件 + 引擎级 fake_seeder 单块挂起「整片完成前 downloaded>0 且 partial 非空」e2e 1 件） | 已交付 | 见下验证证据 |

### 遗留受限项（当前有效）
- **规格面同步待 specifier 轮**（沿袭 + 本轮新增）：①D123②/FR-03-14④ 仍载「模态 64×9」（现行 69×9，沿袭未决）；②D131/dht_entries 默认值三节点与 bt_concurrency 默认 64 与实现不同步（沿袭）；③九/十/十一/十二轮登记项（SESSION_CONCURRENCY=32、seed_peers 交接链、PEX 出端口径、pending_seed_resume 管道、Evt::BtVerified、recheck_all、info_bytes_b64、快照 bt_done/bt_partial_blocks、已完成 BT 空格做种流程、DEFAULT_REQUESTS_PER_PIECE=64、BtSpec.trusted_done、seed_verify_done_group/in_done_group 分组谓词）沿袭未锁；④本轮新实现定义值待锁：`partial_selected_bytes`/`report_downloaded` 进度口径（见下登记）。
- **边界 piece 未选中前缀调度语义（本轮登记，非缺陷）**：piece 内块申领自 begin=0 线性铺开（十一轮 requests_per_piece=64 整片优先口径），首个边界 piece 的未选中前缀先占管线——64 KiB/s × 1 MiB 前缀 ≈ 14-16 s 内速度 > 0 而选中进度仍 0%（实机未对齐几何实测 14.15 s）。该窗口 = 「调度先下什么」（前缀字节不计选中合计，统计口径没错）；若需进一步压缩可让 refill 对边界 piece 选中段优先申领（块序重排，piece 总时长不变、选中字节提前到手）——本轮不动调度，归后续轮裁决。
- **recheck_all 路径跨界片仍盘验失败重下**（沿袭，有意保留）：下载态重启无 sidecar 时 covered 全集盘验，跨界片失败 → 重下（含未选段）。与 qBt force-recheck 语义同源；如需免重下须给 recheck 路径引入 trusted_done，归后续轮裁决。本轮未触碰该口径。
- **旧归档无 bt_done_blocks 快照时**：serde default 空集 → 跨界片不采信 → 降级重下（ezr 不做旧版本兼容，沿袭口径可接受）。
- **LSD 多播端到端沙箱受限**（沿袭）：多播组回环无路由，纯函数级覆盖；多播端到端验收归 QA harness（15-pex-lsd-qa 场景 04）。
- **磁力会话 tracker 通道暂未接代理**（沿袭）：MetaSessionSpec 无 proxy_endpoint，tracker 直连。
- **沿袭登记（非本轮域）**：PTY verify 家族环境沿袭失败（20261110「不修」沿袭）；历史轮沙箱探针脚本会话级不归档（本轮 repro13.py 落 `.work/tmp/`，判据与复现法已沉淀 testing.md 十三轮条目）。
- pyte/torf 依赖脚本需 pip install（本轮探针已装；libtorrent pip 安装超时未用，探针走 ezr↔ezr 做种链避开）；cargo 经 `$HOME/.cargo/bin`。
- **QA fixture 仍未开工**（沿袭）：suite_dht/suite_pex_lsd/suite_bep10_fast/suite_magnet_task 对应 14/15/16/17-qa.md 归 QA 轮可执行化；本轮建议把「部分勾选下载初期进度/大小非零」纳入 09-bt-engine / 01-tui-display 回归（判据 = 引擎级单测 `engine_progress_reports_partial_bytes_before_first_piece_done` + 探针 repro13.py A/B 对照法，QA 侧按需引用场景）。
- **沙箱对 0314831 磁力链的实网会话未收敛**（沿袭，非代码缺陷）：判据见 notes/environment.md；live 复测以 92438be 为准。
- **磁盘空间**：沙箱盘 9.9G，`project/ezr/target` 约 2G+；全量测试沿袭 `CARGO_INCREMENTAL=0`；bin/swarm complete 会自动清理 target/ 等构建缓存。
- 本轮无 blocked 事项。

### 实现定义值登记（累计覆盖为最新全量）
- **产品侧 D44–D134 沿袭全部有效**（全表见 `mission/phase-03.md` v1.2 §3）；四轮 traversal 与八/九/十/十一/十二轮登记值沿袭有效。
- **本轮 coder 实现定义值新增/修订（规格未锁定的实现裁量，登记供 QA/复审对账）**：
  1. **`pieceio::partial_selected_bytes(pmap, &PartialPieces) -> u64`**：部分片已收块与选中写计划的几何交集和。逐块 [begin, begin+data.len()) 钳到片长，与 write_plan 各文件段 [off_in_piece, off_in_piece+seg_len) 求交累加；未选中文件段（write_plan 为空）贡献恒 0；跨界 piece 只计选中侧。
  2. **`pieceio::report_downloaded(done_sum, pmap, partial) -> u64 = done_sum + partial_selected_bytes(...)`**：进度显示唯一口径。消费点 = Evt::BtProgress 两发射点（bt/engine/mod.rs 事件臂 ~L1037 与周期 tick 臂 ~L1217）+ report_stopped（→ Evt::BtStopped）。不变量：0 ≤ report ≤ selected_total；全字节到手 == selected_total（单测 `done_plus_partial_reaches_selected_total_when_all_bytes_received` 锁定）。
  3. **口径边界**：速度（t.speed）、并发面板累计下载（cum_down）保持逐块线上字节口径不变——「流量看见」与「选中数据到手」两语义并存；UI display_percent/详情大小行直读 t.downloaded 零改动（口径换算在引擎事件源一次完成）。

## 二、当前产出情况

### 本会话产物清单（git 变更面 = project/ezr 产品+测试面 2 文件纯新增 +297 行 + notes 3 文件 +12 行 + handoff 本文件改写；探针脚本 repro13.py 落 .work/tmp/ 会话级不归档）
1. `project/ezr/src/bt/engine/pieceio.rs`：`partial_selected_bytes` + `report_downloaded` 实现 + 3 新单测（选中段交集含跨文件边界 piece / 块越尾片钳制 / done+partial 守恒收敛 selected_total）。
2. `project/ezr/src/bt/engine/mod.rs`：BtProgress 两发射点 + report_stopped 换 report_downloaded；测试区新增 `fake_seeder_one_block`（握手+bitfield+unchoke 后只应答 1 块即挂起的 seeder fixture）+ 引擎级红转绿测试 `engine_progress_reports_partial_bytes_before_first_piece_done`。
3. `project/notes/architecture.md`（2 条）+ `testing.md`（5 条）+ `INDEX.md`（十三轮摘要行）。
4. `project/handoff.md`：本文件。

### 验证证据
| 验证项 | 结果 | 命令（cwd = project/ezr，可复现） |
|---|---|---|
| 全量单测 | **1730P / 0F**（基线 1726P（十二轮）+4 新增 = 1730 对账自洽；3 ignored = live 三件套不计入；433.41s；日志 `.work/tmp/full-test-r13.log`） | `CARGO_INCREMENTAL=0 cargo test --bin ezr` |
| fmt / clippy | --check CLEAN；--all-targets 0 警告 | `cargo fmt --check`；`cargo clippy --all-targets` |
| TDD 红→绿（单元） | 旧代码无 `partial_selected_bytes`/`report_downloaded`（编译错红）→ 实现后 pieceio 3 件（`partial_selected_bytes_counts_selected_overlap_only`/`partial_selected_bytes_clamps_block_to_piece_len`/`done_plus_partial_reaches_selected_total_when_all_bytes_received`）+ 引擎件（`engine_progress_reports_partial_bytes_before_first_piece_done`：fake_seeder 只应答 1 块挂起，断言窗口内 BtProgress downloaded>0 且 partial 非空、任务不完成）全绿 | `cargo test --bin ezr partial_selected_bytes`；`cargo test --bin ezr engine_progress_reports_partial_bytes` |
| 实机 PTY A/B 对照 | 探针 `.work/tmp/repro13.py`（前台一次性，seeder ezr + leecher ezr + mini_http_tracker；同 infohash 5cabd34e…、同几何 4×4 MiB / piece 2 MiB / f1 piece 对齐单选 / leecher 全局限速 64 KiB/s）：**旧二进制（HEAD 对照 ezr-head13，git stash 舞步制备）** t_speed0=3.03s 而 t_pct0=34.11s，0%/0 B 平台期 **123 样本/30.83s**（复现操作者报告）；**修复二进制（ezr-fix13）** t_speed0=t_pct0=3.04s **同帧出进度、零平台期**；双臂终态做种中（toast ✓ + 已完成页签终验 ✓）+ f1 sha256 与源一致 + 未选文件 f0 不落盘 | `python3 .work/tmp/repro13.py --ezr-bin <bin> --mode bug\|fix`（日志 `.work/tmp/repro13-{bug,fix}.log`，产物 `.work/tmp/repro13-{bug,fix}/result.json`） |
| 回归锚点 | 十/十一/十二轮既有测试零改写零删除：seed_resume 四件、restore_seeding 四件、tab_counts/in_done_group 口径件、进度长平台整片申领件全绿；QA-BE-17 recheck 口径与 QA-PC 重启还原口径未触碰 | `cargo test --bin ezr seed_resume`；`cargo test --bin ezr done_tab` |

### 对账口径
- **测试计数链**：基线 1726P（十二轮 handoff）→ 本轮 1730P（+4 新增，零改写零删除），实测 1730 自洽。
- **根因闭环**：操作者报告的「有速度有数据但 0%/0 B」= 进度口径缺陷（done 片才计数）∩ 十一轮已修的调度铺开（requests_per_piece=64 后首片完成时间 = 单片时长）；本轮统一以「选中数据到手字节」口径闭环——部分片已收块即时计入，0% 平台期从「首片完成时长」坍缩到「首块到达延迟」（实机 30.83s → 0 样本）。
- **行为语义边界**：进度/大小语义 = 用户选中文件的到手字节（已验 ∪ 已收未验），未选中文件字节恒不计（守恒不变量锁定）；速度/并发面板线上口径不变；BtStopped（暂停/停止做种/取消收尾）与 BtProgress 同源换算，暂停续传侧面板/恢复链路零改动。

### 待办与待批（未决项）
- 无 blocked。操作者缺陷指令落地并以 TDD 红转绿 + 实机 A/B 对照双面锁定。
- **操作者实机复测建议**：磁力多文件任务勾选单个文件下载 → 开头几十秒内（视网速/片大小）进度百分比与详情「大小」已下载字节应随速度同步增长（不再等首片完成才跳变）；进度终值收敛 100%、勾选外文件不产生落盘文件。
- **边界 piece 未选中前缀**（本轮登记）：若勾选文件起始于某 piece 中部，该 piece 未选中前缀先占管线（实机 64 KiB/s × 1 MiB ≈ 14s 内有速度无进度）——属调度语义非统计缺陷；优化口（选中段优先申领）归后续轮裁决，操作者如遇此残留窗口可指令下一轮处理。
- 提示（非本轮域）：①规格面同步归 specifier 轮（沿袭项 + 本轮 `partial_selected_bytes`/`report_downloaded` 口径锁值）；②QA fixture 可执行化归 QA 轮；③live 三件套 #[ignore] 沿袭，实网复测以操作者实机为准。

### 移交建议
- 本轮改动集中 `bt/engine/pieceio.rs`（口径实现 + 3 单测）与 `bt/engine/mod.rs`（4 发射点接线 + fixture + 1 e2e）。操作者确认后可选择：**six-pack/QA**（把本轮场景纳入 09-bt-engine/01-tui-display 回归 + fixture 可执行化）、specifier（规格面同步：历轮登记项 + 本轮口径锁值）、或 cleaner/architect/hardender 常规加固链。

By coder.
