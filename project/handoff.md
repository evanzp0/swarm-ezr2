# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/cleaner（20261230 质量收敛第三轮 r3）✓**
> 路径：specifier → coder 四轮 → cleaner → architect → hardender 20261224..26-2 ✓ → hardender 20261227（中断保存）→ hardender 20261228 → hardender 20261228-2 ✓ → QA 20261228 ✓ → specifier 20261229 ✓ → coder 20261229 ✓ → specifier 20261229-2..4 ✓ → QA 20261229 ✓（收口轮）→ cleaner 20261230 ✓（质量收敛第一轮）→ cleaner 20261230-r2 ✓（第二轮）→ **本轮 cleaner 20261230-r3 ✓（质量收敛第三轮：REG 35 项拆分 + 残余 ACTIONABLE 渲染/交互与引擎面收口 + 两波 helper 化）**
> 会话：six-pack-cleaner-20261230-r3（上游交接 = cleaner 20261230-r2 handoff 移交建议「REG 35 项拆分 + 残余 ACTIONABLE 34 项渲染/交互面」+ 操作者 chat 指令「执行 six-pack/cleaner、解决遗留问题」）
> 环境：仓库落位 /home/z/my-project/swarm-ezr2（GitHub HEAD 52d54ab「cleaner:update r2」，直接 clone 到落位路径自持）。本轮按 notes/environment.md 协议重建环境：TUNA rustup（dated dist 2026-12-20 在架实测 2.5MB/s）+ 钉版 nightly-2026-12-20（rustc 1.103.0-nightly 1e69bab43 逐字锚定，rustfmt/clippy/llvm-tools 全在位）+ ~/.cargo/config.toml（rsproxy sparse + [build] rustflags 紧凑形 lld 桥 -Zunstable-options -Clinker-features=+lld）+ rust-lld 桥（~/.local/bin/ld.lld）+ .tools/pmd-bin-7.16.0（java21 直跑）+ cargo-mutants 27.1.0（~/.local/bin，cargo 子命令形态调用）。顺序前台执行、全程不并发不后台。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 + BT 引擎 + TUI + libtorrent crate 协议核心）。需求权威 = `mission.md` + `mission/phase-01..05.md`；ezr 不做旧版本兼容。
- ezr-demo：仓内演示原型（永久豁免六包各角色）。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| 历轮至 QA 20261229 | 规格三层 + 产品全量实现 + 修复族 + 测试 + 27 套件全量回归总账（P=325 F=0 S=5）+ CRAP/DRY 工具账 + spec 三层同步收口 | 已交付（归档沿袭） | 单测 1512 恒等；fmt/clippy 0/0 |
| cleaner 20261230（第一轮） | 行为保持重构 12 产品源文件：DRY 产品源克隆 5 组全灭 + CRAP comp>6 主体拆分 + 三工具复算正本 | 已交付（归档沿袭） | 全量 3287P/0F；ACTIONABLE 63→47、产品源克隆 5→0 |
| cleaner 20261230-r2（第二轮） | 行为保持重构 14 产品源文件（渲染簇全拆 + 引擎面部分拆分 + DRY 收口） | 已交付（归档沿袭） | 全量 3287P/0F；ACTIONABLE_COUNT 47→34、REG+comp≥7 79→69、行覆盖 97.1%、产品源纯克隆对 0（登记口径） |
| **cleaner 20261230-r3（本轮，质量收敛第三轮）** | **行为保持重构 31 个产品源文件**（+1617/−927 行）：①REG(cov=1) 满 comp 项拆分（wrap_segments/wrap_loop、fmt_block_size 表驱动化、http_chunk_state、task bt_pieces/mark_cells、tree 五 span helper、list empty/clamp、dialog task_row_spans/dropdown spans、scrollable_panel axis 族、popups meta 四 helper+sticky_peer_color、header tab_style/slot_span、bt_dialog frame/focus_counts/too_small/list_rows/clamp_bt_scroll/button_row/proxy_dropdown 八 helper、modify_dialog_char 按 focus 分派、tick fold_session/zero_idle/apply/clamp_list_selection、worker recv_gate/verify_chunk/pay_for_chunk/claim_span/room_full/refused_capped/retry_backoff/with_if_range/got_web_page/unproven_copy_needed、request range_reply_ok、classify_status copy_status_verdict、flow fresh_probe 并帧+emit_probed/probe_ranges/probe_advertised、download to_failure→http_failure/error_chain、first_try→retryable/retry_sleep、supervise spawn_up_to、writer cfg 双分支 helper×2、main parse_cli→cli_value_opt/opt_checksum + ezr_main→parse_cli_or_exit/help_version_exit/lock_or_exit/load_cli_config、validate etag_other_node、disk mount_entry/better_mount、reload reload_adjust_task/reload_task_reconfig、fault http_error_kind、engine/mod push_conn_window、dialogs parse_speed_num_token+parse_limit_field 复用、cmd torrent_path_like 经 cmd_token_path_like 消除、paste paste_to_cmd/paste_dialog_text、engine/bt apply_verified_seeding、conns conns_row_lines/speed_cell/bt_row_spans 降 comp）；②残余 ACTIONABLE 渲染/交互面收口（dlg_confirm_add_bt 八 helper、bt_modify_parse_limits→parse_limit_field、draw_conns、draw_magnet_meta、dropdown_item、dialog_keys:396 分派化、mouse rect_hit/conns_click_select/help/pieces/val down 臂、scrollbar sb_scroll_dialog/cmd_scroll_by、on_paste）；③三工具复算正本 + notes/testing.md 三文件增补 + 本 handoff 重写 | 已交付 | 全量测试 3287P/0F 零回归（单测 1512×4 恒等锚 + fixture 46 + mktorrent 6 + proxy 26 + g_main 2 + g_proxy 4 + g_live 1068×2 + libtorrent 623）；fmt/clippy 0/0；arch_check 全过；ACTIONABLE_COUNT 34→11、REG 35→5、REG+comp≥7 口径 69→16；行覆盖 97.1% 恒等；DRY 四元组集合差 added=0/removed=0 |

### 遗留受限项（当前有效）
- **沿袭登记（环境边界类，QA 轮口径延续）**：main.rs/nat.rs/sentinel.rs/evt.rs/engine/mod.rs:528/tick.rs:33 低 cov 低 comp（comp≤6）项属「不适合测试环境的模块」边界形态，非回归；本轮后 main.rs 全部 comp≤6（ezr_main/parse_cli/run_tui 已 helper 化）。沙箱类 S 项（QA-PL-02-LOCALNET/QA-HT-10/QA-AB-07/QA-AL-07/QA-MG-07）沿袭。
- **残余 comp≥7 收口面（本轮登记移交，非阻塞；分三类）**：
  - ①**测试函数 10 条**（supervisor/mod.rs 2248 comp17、2764 comp18、1438 comp9、2675 comp8、2362/1812/209/1849 comp7×4 + download.rs:1421 comp12（fixture）+ dialog_keys:617 comp7）：全部位于 `#[cfg(test)]` 区，测试体内 comp 拆分属测试可读性清理，可并入下一轮 cleaner/coder（拆 helper 不拆用例，保持 1512 计数恒等）。**本轮核实更正：上轮 handoff 将 mod.rs 1438/1812/1849/2362/2675/209 归「引擎核簇」，实测均为测试侧。**
  - ②**worker receive 分发核 2 段**（worker.rs:590 comp14、510 comp13）：receive 的 select×2（gate/halt）+ 分块结果 match + 终态簿记的分支数本征；已提取 recv_gate/verify_chunk/pay_for_chunk/claim_span/room_full/refused_capped/retry_backoff 六 helper，残余为分发核心 comp=分支数类，按 SKILL「拆不动的残余高 comp 点登记口径而非硬凑」登记。继续拆需 13 参数级 helper（clippy too_many_arguments + 取消/finish 语义风险），裁决归 architect（可与其 request_end comp=95 拆分方案一并评估模块边界方案）。
  - ③**REG(cov=1) 登记口径 3 条**（multiline.rs:22 comp22、dialog_keys:360 comp14 为 FN 合并伪象跨轮恒等；model/config.rs:730 try_from_toml comp7 为 key! 宏表驱动、? 密度本征；app/mod.rs:639 overlay_open comp8 为七浮层 OR 链 comp=浮层计数）——均属「comp=分支数」本征形态，维持登记。
- **产品源纯克隆对 2 组（本轮对账更正，沿袭非新增）**：ui/bt_dialog.rs bt_add_fields/bt_common_rows/bt_modify_fields 三函数签名参数表（14 行/74 token 与 13 行/72 token 两组）。四元组集合差证明 r2 正本同形状组（(320,390)/(320,464)，本轮 +37 行位移）沿袭——上轮 handoff「产品源纯克隆对 0」与其正本文件不符，本轮以四元组实测为准。回收手法建议 = 提取 BtFieldCtx 上下文结构体收敛三函数参数链（归下一轮 cleaner，或 coder 吸收）。
- **变异点 >100 的 13 文件**（mouse 265/textfield 257/app-bt_dialog 238/ui-bt_dialog 224/popups 168/download 156/dialogs 154/tick 141/planner 140/dialog_keys 138/worker 129/writer 109/cmd 104，本轮 31 改动文件 3307 点，interim/cleaner-20261230-r3/mutants-points.txt）：千行级/多职责交互文件，按 packs/_common/notes/rust.md「每文件变异点数与行数近似线性」既定口径登记——模块边界拆分依赖 architect 裁决、验证依赖 e2e 套件，拆分收益在 hardender 兑现。
- **环境面**：bb/APS 未装（本轮零 .feature 改动无 APS 需求）；沙箱回收后按 notes/environment.md 重建（本轮已再次完整重建验证，TUNA dated dist 路线实测可用）。
- **request_end（comp=95）拆分方案裁决仍归 architect**（沿袭）。

### 实现定义值登记
- 三判据阈值维持 D67；leech_ban_minutes 默认 60；allowed fast k=10 沿袭。
- 本轮零新增实现定义值（纯行为保持重构：产品语义、配置口径、消息文案、几何断言零改动，全部改动为函数拆分、谓词提取与去重；ui/list.rs 白名单字面形态保持逐字不变）。

## 二、当前产出情况

### 本会话产物清单
- `project/ezr/src/` 31 文件行为保持重构（+1617/−927；见产物总账；git 跟踪面 M 31 文件 + notes/handoff 增改，无新增/删除源文件）。
- `project/interim/cleaner-20261230-r3/`：`crap-report-bin.txt`（CRAP 复算正本，bin 单目标口径：行覆盖 97.1% = 42353/43601、REG=5、ACTIONABLE_COUNT=11）、`cpd-src-only.txt`（PMD 7.16.0 src-only 复算正本，114 组）、`mutants-points.txt`（cargo-mutants 27.1.0 scan，31 改动文件 3307 点）。
- `project/notes/testing.md`：本轮锚六条（白名单字面、插桩新鲜度三件套、报告文本计数口径、产品/测试归属实测、DRY 四元组零漂移、UI 拆分守卫面）；INDEX.md 零变更（testing.md 已索引）。
- 本 handoff 重写。features/、qa/、mission/、runners/、harness/ 全部零改动。

### 验证证据
| 验证项 | 结果 | 命令（cwd=/home/z/my-project/swarm-ezr2/project/ezr） |
|---|---|---|
| rustfmt / clippy | 0 / 0 警告 | `cargo fmt --check` + `cargo clippy --all-targets`（nightly-2026-12-20 钉版 env） |
| 全量测试（零回归） | **3287P / 0F**：单测 1512（恒等 QA 锚，终树复跑）+ fixture 46 + mktorrent 6 + proxy 26 + g_main 2 + g_proxy 4 + g_live 1068（终树复跑）+ libtorrent 623 | 分块前台：`cargo test --bin ezr`（381-384s）→ `cargo test --bins` → 逐 test 目标 → `cargo test -p libtorrent` |
| 架构边界 | 全部规则通过（含规则 14 渲染回填白名单逐字字面） | `bash project/ezr/scripts/arch_check.sh` |
| CRAP（受限近似口径，crap_calc.py bug27 既定口径） | 行覆盖 97.1%（42353/43601）；CRAP>6 = 63 条（REG=5 + [ACTIONABLE]=58，其中 comp≥7 且 cov<1 仅 11）；ACTIONABLE_COUNT（comp≥7 且 cov<1）**34→11**（−23）；REG+comp≥7 跨轮口径 **69→16**（−53）；REG **35→5**；高 comp 锚消除：wrap_segments 11、http_chunk_state 11、pieces 10、draw_tree_panel 13、draw_list 9、render_task_dialog_rows 9、draw_axis 9、draw_magnet_meta 8、push_sticky_rows 7、draw_header_tabs 10、draw_bt_dialog 面段 8/10、bt_dialog_tree 面段 10、draw_conns 8、bt_row_spans 7、dlg_confirm_add_bt 11、bt_modify_parse_limits 8、modify_dialog_char 13、worker receive/request/classify 各段、fresh 10、to_failure 8、first_try 8→6、supervise 段 9、read_at/write_all_at 7×2、parse_cli 9、ezr_main 9、per_node_etag 8、file_system_of 8、apply_reloaded 7、resume 7、describe_http 7、update_conn_stats 7、parse_speed_raw 7、dropdown_item 8、fit_window 7 等全灭或降级 | 插桩构建→直跑二进制（1512 全绿 430-459s）→ llvm-profdata merge → llvm-cov export lcov → filter_lcov.py → SF 二裁 ezr/src → `crap_calc.py <lcov> <src_root>`；正本 = interim/cleaner-20261230-r3/crap-report-bin.txt |
| DRY（PMD 7.16.0 CPD） | 114 组 = 114 组（四元组 (行数,tokens,文件集) 集合差 **added=0 / removed=0**，组行号整体位移不计净增）；产品源纯克隆对 2 组沿袭自 r2 正本同形状（本轮零新增） | `.tools/pmd-bin-7.16.0/bin/pmd cpd --dir project/ezr/src --language rust --minimum-tokens 70`（exit 4 = 有克隆属正常） |
| 变异点扫描（scan/count，零变异运行） | 31 改动文件 3307 点（>100 文件 13 个按既定口径登记移交） | `cargo mutants --list --file <31 文件逐个旗标>`（cargo-mutants 27.1.0） |
| 工作区整洁 | git 跟踪面仅 M 31 源文件 + notes/handoff/interim 增改；profraw 残留清零、cov-target 已删（收尾清单口径） | `git status --short` + `find project -name "*.profraw"` 零命中 |

### 对账口径
- CRAP：跨轮可比口径「REG + comp≥7」69→16（REG 35→5：multiline:22/dialog_keys:360 FN 伪象恒等 + 新登记 3 条本征形态；ACTIONABLE 34→11：9 条测试函数 + worker receive 分发核 2 段）。comp≤6 低 cov 环境边界项沿袭不动（标签 [ACTIONABLE] 但不在 ACTIONABLE_COUNT 口径内）。
- 行覆盖：97.1%→97.2%→97.1%（终轮；DA 行数 43070→43601 为拆分新增函数 FN 记录的自然漂移）。
- DRY：总组 114→114、四元组集合差零漂移；产品源纯克隆对对账更正为 2 组沿袭（r2 handoff 口径 0 与其正本文件不符，本轮以四元组实测为准，见遗留受限项）。
- 变异点：本轮 31 文件 scan（r2 为 14 文件 1696 点，文件集不同不可直比），登记值即基线。
- 测试计数恒等：1512 单测锚恒等（终树复跑 384.18s）；全量分项和 = 3287 自洽。

### 待办与待批
- 本轮无新增待办与待批（上游移交输入——REG 35 项 + 残余 ACTIONABLE 34 项——已全量处置：拆分收口或分类登记，无阻塞、无未决澄清）。
- 合并吸收决策项（供后续按需吸收，非阻塞）：①产品源纯克隆对 2 组（BtFieldCtx 上下文结构体回收）归下一轮 cleaner；②测试函数 comp 清理 10 条归下一轮 cleaner/coder；③worker receive 分发核 2 段 + request_end comp=95 拆分方案 + 变异点 >100 十三文件模块边界，裁决归 architect。

### 移交建议
- six-pack 主链已走完（QA 20261229 收口），本轮为质量收敛第三轮追加轮。若操作者继续：`bin/swarm begin six-pack/architect`（request_end comp=95 + receive 分发核 2 段 + 十三文件模块边界三项裁决一次收口，产出合并建议供 cleaner/hardender 兑现）；或 `bin/swarm begin six-pack/cleaner`（克隆对 2 组回收 + 测试函数 comp 清理 + architect 裁决落地）；若新需求迭代：`bin/swarm begin six-pack/specifier`。是否续跑由操作者显式决定（宪法「不自动流转」）。
