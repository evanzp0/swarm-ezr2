# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/coder（20261224 bug 修复轮：操作者 chat 指令——执行 six-pack/coder；遇问题在合理和正确的前提下自行决策、解决遗留问题，参考 libtorrent2.1.x 源码实现；修复 bug：做种中 BT 任务补选文件确认后仍做种中 + 已下载文件进度归零）**
> 路径：specifier（20261221）✓ → coder（20261222 系列四轮）✓ → specifier（20261222-4）✓ → coder（20261223 门控）✓ → coder（20261223-2 精简）✓ → coder（20261223-3 BT 三项修复）✓ → coder（20261223-4 经验库精简 + 宪法修订）✓ → cleaner（20261223 清理轮）✓ → **coder（本轮 20261224）**
> 会话：six-pack-coder-20261224（上游交接 = cleaner 轮 handoff + 操作者 chat 指令；本轮任务 = 做种中 BT 任务补选文件缺陷修复——已收口）
> 环境：全新沙箱重建（8G 内存/2 核；rustup nightly-2026-12-20 rsproxy 前台装 + cargo rsproxy sparse + lld 桥接 ~/.local/bin/ld.lld + .tools/libtorrent-ref v2.1.3 参考源码）；顺序执行不并发、全程前台（g_live 前台单调用 240s 完成）

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 MDM 移植 + BT 引擎 + TUI + libtorrent crate 协议核心）。需求权威 = `mission.md`（v1.86）+ `mission/phase-01.md`（v1.62）+ `phase-02.md`（v1.30）+ `phase-03.md`（v1.9）+ `phase-04.md`（v1.2）+ `phase-05.md`（v1.7）；ezr 不做旧版本兼容（操作者钦定沿袭）。
- ezr-demo：仓内 TUI 界面演示原型（镜像参照物，永久豁免六包各角色，历轮零触碰沿袭）。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| 历轮至 cleaner（20261223） | 规格三层 + 产品全量实现 + libtorrent crate + 修复族（D151–D180）+ 保持行为 DRY 收敛 25 处 | 已交付（归档沿袭） | 上轮口径：crate 593P/0F + bins 1436P/0F + 集成 2/1/999 全 P + fmt/clippy/覆盖率 94.8% 全绿 |
| **coder（20261224 bug 修复轮）** | ①应用层做种确认磁盘感知重算；②引擎层缺口补下五件套（stale-done 降级盘上预填、覆盖感知请求资格、收块合并、Interested 重发、Reconfigure 即时进度发射）；③测试 +6（应用 2 + crate 4）；④宪法修订（操作者指令：notes 单文件 ≤500 行 + 条目不内嵌裁决史/括注） | 已交付（本轮归档） | fmt 零差异 + clippy 0 警告 + crate 597P/0F/4I + bins 1442P/0F + fixture 46P + mkt 6P + proxy 24P + g_main 2P + g_proxy 1P + g_live 1001P/0F |

### 遗留受限项（当前有效）
- **已定案验收边界（非待办）**：①QA-PL-02-LOCALNET 本地网段臂 S；②QA-MG-07 demo 演示臂 S（demo 永久豁免）；③demo PTY verify 家族不修；④QA-AB-07 D53 退役留空位；⑤QA-AL-07 TEST-NET 沙箱无可达对端 S；⑥QA-HT-10 稀疏判据 S 兜底。
- **受限口径登记（当前有效）**：①choker 侧入站待决请求 reject 未实现；②per-request 超时 reaper 未建；③tracker announce 静态候选零拨号观察；④QA-DH-01 引导帧族措辞。
- **沿袭登记**：①18 个文件变异点 >100（模块边界归 architect）；②CRAP comp>6 残余高 comp 点位为异步编排核心（归 architect）；③tracker-pool 15 参调用表重复（结构体化归 architect）；④做种恢复与 recheck_all 路径 announce 串行沿袭；⑤QA-EF-05 判据列「runner 未覆盖面」立项注回填归 specifier 轮。
- 本轮无 blocked。QA python 套件（suite_*.py）未跑——coder 职责边界外（QA 轮执行），本轮验证口径沿 coder 轮惯例 = fmt/clippy/crate/bins/集成 hardening 三件。

### 实现定义值登记
- D151–D180 登记沿袭生效；本轮新增三项（建议 specifier 轮锁值入规格）：
  - **D181（补选缺口补下的盘上预填口径）**：stale-done 片（done 但覆盖新选文件范围）降级 = 移出 done + 旧选中文件段自盘读入 partial（子块条目合法）；预填只采信**本次勾选变更前已选中**文件段——新选文件从未经 write_plan 落盘，句柄 set_len 预分配零区不是数据；请求资格覆盖感知（部分覆盖块重取整块、全覆盖块跳过）；收块先移除重叠条目再插入。效果 = 已落盘数据不重下（块级）、downloaded/逐文件字节全程单调不跳 0（FR-02-03 v1.16「已落盘数据不重下」的块级实现口径）。
  - **D182（Reconfigure 臂即时进度发射）**：勾选变更处理完即发一帧 BtProgress/BtConns（不等 250ms 节流窗）——确认后任务列表立即反映 total/完成度重算（与规格「状态列即时翻转」同族的进度即时性）。
  - **D183（勾选变更后 Interested 重发）**：对 has 含缺口 piece 的既有连接重发 Interested 再泵请求（libtorrent send_interested 同源）——Have/Unchoke 事件驱动的 interest 评估不感知选集变化，缺此臂补下静默卡死（对端 choke 状态无关，unchoke 对端同样需要）。

## 二、当前产出情况

### 本会话产物清单
1. **应用层（ezr/src/app/bt_dialog.rs）**：dlg_confirm_modify_bt 完成度重算改磁盘感知——bt_file_bytes 对齐（len == files.len()）时按逐文件到手字节求和 + 磁盘缺失文件计 0；未对齐回落既有几何交集口径。修缺陷①：做种中补选文件确认后状态即时翻「下载中」+ 置 upload_paused + downloaded 保持盘上真值（50/90 形态）。
2. **引擎层（libtorrent/src/engine/mod.rs）**：Reconfigure files_changed 臂——①stale-done 片降级预填（old_selected 门控，prefill_done_from_disk 新函数）；②live stats downloaded/left 改 report_downloaded 口径（done+partial 单源守恒）；③完成后即时发射一帧进度；④有缺口的既有连接重发 Interested。修缺陷②根因链：整片失效 → downloaded 跳 0 → 进度事件清零 bt_file_bytes。
3. **引擎层（libtorrent/src/engine/pieceio.rs）**：block_covered_len/merge_block_entry 新函数；request_blocks_of_piece 请求资格改覆盖感知（inflight_claims 与在途认领分离，fully_have 泛化 already_have）；on_block 收块走合并插入；prefill_done_from_disk（旧选中段盘读）。
4. **测试 +6**：应用 2（confirm_modify_restored_seeding_shared_piece_flips_to_downloading 红转绿、confirm_modify_seeding_with_all_files_on_disk_stays_seeding 防误翻转守卫）+ crate 4（prefill 单测含预分配陷阱臂、block_covered_len、merge_block_entry、reconfigure_shared_piece_gap_fill_keeps_progress_monotonic 引擎级 e2e）。
5. **宪法修订（操作者明确指令）**：CONSTITUTION.md 第三章「项目经验库」新增第 5 条——notes/ 任一文件 ≤500 行 + 条目不内嵌裁决史/括注。
6. **notes 沉淀**：architecture.md 两处（做种态补选缺口补下五判据新增 + 上传暂停闸门条目回退判据同步修订）；环境笔记核检通过（66 行、零裁决史标记）。
7. `project/handoff.md`：本文件。

### 验证证据
| 验证项 | 结果 | 命令（可复现） |
|---|---|---|
| fmt | 零差异 | `cargo fmt --all -- --check` |
| clippy | 0 警告（--all-targets） | `cargo clippy --all-targets` |
| libtorrent crate | 597P/0F/4I（593 基线 + 4 新增） | `cargo test -p libtorrent --lib` |
| ezr bins | 1442P/0F + fixture 46P + mkt 6P + proxy 24P | `cargo test --bins` |
| 集成 | g_main 2P + g_proxy 1P + g_live 1001P/0F（240s） | `cargo test --test hardening_g_<main/proxy/live>` |
| 缺陷复现测试 | 应用层 flip 测试修复前红（Seeding≠Downloading）→ 修复后绿；引擎 e2e 修复前 stall/dip 红 → 修复后绿 | 见产物 4 |

### 对账口径
- 全部测试 env = CARGO_INCREMENTAL=0 + CARGO_PROFILE_DEV_DEBUG=0 + CARGO_PROFILE_TEST_DEBUG=0（盘 9.9G 满压口径）。
- **测试基线漂移登记**：上轮记录 bins=1436、g_live=999；本轮实测 bins=1442、g_live=1001。自洽链 = 属性计数 HEAD 1499 → worktree 1501（+2 本轮）；g_live 1001 = 995 + cleaner 追加 4 + 本轮 2（app 模块挂载传导）精确吻合；bins 1442 = 1432 + 4 + 2（即上轮记录的 1436 比 cleaner 轮实测少 4，属记录基线陈旧漂移）——以实测为准，本轮起 bins/g_live 基线 = 1442/1001。
- 引擎 e2e 修复前红 = 两形态：①BtDone 30s 不至（子块预填条目被 claimed_blocks 键级判重挡死请求）；②downloaded 跳 0（整片失效）。修复后 = downloaded 单调 50→90 + b.bin 落盘字节正确 + a.bin 字节不变。

### 待办与待批（未决项）
- 无 blocked、无待批。
- 下游裁决项：①D181–D183 锁值入规格（specifier 轮）；②QA-BE 家族对「做种中补选共享片文件」场景的 QA 判据核对（QA 轮，spec 面判据 08-modify-bt-10 已承载，无需改规格）。

### 移交建议
- 本轮为 bug 修复轮（产品行为修复 + 测试 +6，规格零改动），按 SKILL 移交建议：**下一步运行 `six-pack/cleaner`**（覆盖率/CRAP/DRY 度量轮，消化本轮新增代码面），或由操作者显式启动 `six-pack/specifier` 锁值 D181–D183。

By coder.
