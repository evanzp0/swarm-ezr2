# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/specifier（20261230 遗留裁决轮：缝合线分模块激活）**
> 路径：specifier → coder 四轮 → cleaner → architect → hardender 20261224..26-2 ✓ → hardender 20261227（中断保存）→ hardender 20261228 → hardender 20261228-2 ✓ → QA 20261228 ✓ → specifier 20261229 ✓ → coder 20261229 ✓ → specifier 20261229-2..4 ✓ → QA 20261229 ✓（收口轮）→ cleaner 20261230 ✓ → cleaner 20261230-r2 ✓ → cleaner 20261230-r3 ✓ → cleaner 20261230-r4 ✓（质量收敛第四轮）→ architect 20261230 ✓（三项裁决收口 + 属性测试补缺 13 条）→ **本轮 specifier 20261230 ✓（遗留裁决轮：缝合线分模块激活 + 遗留全量清点；零产品代码/零 .feature 改动）**
> 会话：six-pack-specifier-20261230（上游交接 = architect 20261230 handoff 移交建议「若新需求迭代 begin specifier」+ 操作者 chat 指令「执行 six-pack/specifier，遇到问题在合理和正确的前提下，自行决策，解决遗留问题。这些问题包括并不限于：bt_dialog/popups 缝合线分模块」——指令文本 + 自主决策授权即 Inversion 阶段 1 答案，阶段 2 未触发，无新 feature）
> 环境：仓库落位 /home/z/swarm-ezr2（GitHub HEAD d97d69e「architect:update r1」，直接 clone 自持；沙箱已回收、本轮重建落位）。本轮零产品代码、零 .feature 改动 → Rust 工具链 / bb / APS 均未装且无需求；下一 coder 轮开工前按 notes/environment.md 重建（TUNA rustup-init 直链 + rsproxy dated dist 2026-12-20 + 钉版 nightly-2026-12-20 + ~/.cargo/config.toml 紧凑形 rustflags + rust-lld 桥 + cargo-mutants）。顺序前台执行、全程不并发不后台。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎（MDM 移植）+ BT 引擎（libtorrent crate 协议核心）+ TUI）。需求权威 = `mission.md` + `mission/phase-01..05.md`；ezr 不做旧版本兼容。
- ezr-demo：仓内演示原型（永久豁免六包各角色）。
- 架构评审与裁决报告：`project/architect-review-20261230.md`（四阶段评审结论 + 三项裁决定案，其中裁决 ③ 缝合线方案经本轮操作者指令激活）。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| 历轮至 QA 20261229 | 规格三层 + 产品全量实现 + 修复族 + 测试 + 27 套件全量回归总账（P=325 F=0 S=5）+ CRAP/DRY 工具账 + spec 三层同步收口 | 已交付（归档沿袭） | 单测 1512 恒等；fmt/clippy 0/0 |
| cleaner 20261230（r1..r4） | 行为保持重构四轮：产品源克隆归零 + CRAP comp>6 主体拆分 + 渲染簇/引擎面拆分 + 测试函数 comp 10 条全灭 + BtFieldCtx 参数链回收 | 已交付（归档沿袭） | 全量 3287P/0F；ACTIONABLE_COUNT 63→2、REG 35→4、行覆盖 97.2%、产品源纯克隆对 0 |
| architect 20261230 | 三项裁决收口（request_end 销案 + worker receive 分发核登记不动 + 十三文件登记不拆/缝合线备案）+ MultiLineBuf 属性族 13 条 + 四阶段评审零违规 + interim 正本 | 已交付（零产品代码改动） | fmt/clippy 0/0；单测 1525P/0F；arch_check 26 规则全过；十三文件变异点复扫恒等 |
| **specifier 20261230（本轮，遗留裁决轮）** | ①**缝合线分模块激活**：操作者指令把 architect 裁决 ③ 的条件性备案转为**激活态**——下一 coder 轮开工首刀先按施工单机械分模块（施工单全文见第二节「待办与待批」1）；②**施工单落盘**：app/bt_dialog.rs 三缝与 ui/popups.rs trackers 独立的逐项清单 + 跨根可见性消费点普查 + 逐刀验证协议（均经现行树实地核验）；③**遗留全量清点**：handoff 遗留受限项/待办待批逐项核现行树，v1.88 登记 coder 项 merge_connected_source 已实现核证，余项确认登记口径无需动作；④本 handoff 重写 + notes/architecture.md 缝合线条目现行化 | 已交付 | **零产品代码/零 .feature 改动**（mission、features/、qa/、runners/、harness/ 全部零变化）；施工单经实地核验（结构清单/可见性消费点/测试分布与现行树逐项一致）；本轮无构建/测试/度量对象（APS 不适用） |

### 遗留受限项（当前有效）
- **沿袭登记（环境边界类，QA 轮口径延续）**：main.rs/nat.rs/sentinel.rs/evt.rs/engine/mod.rs:528/tick.rs:33 低 cov 低 comp（comp≤6）项属「不适合测试环境的模块」边界形态，非回归。沙箱类 S 项（QA-PL-02-LOCALNET/QA-HT-10/QA-AB-07/QA-AL-07/QA-MG-07）沿袭。
- **worker receive 分发核 2 段（裁决定案：登记不动）**（worker.rs:590 comp14、510 comp13）：receive 的 select×2 + 分块结果 match + 终态簿记的 comp=分支数本征；**条件拆分方案备案**（RecvState 捆扎 + Control 枚举出口，仅当 hardender 全量变异在 worker.rs 出现幸存体时兑现，见 architect-review-20261230.md 裁决 ②）。
- **REG(cov=1) 登记口径 4 条**（multiline.rs:22 comp22、dialog_keys:360 comp14 为 FN 合并伪象跨轮恒等；config.rs:730 try_from_toml comp7 key! 宏表驱动本征；app/mod.rs:639 overlay_open comp8 七浮层 OR 链本征）——维持登记。
- **变异点 >100 十三文件（裁决定案：登记不拆；其中两文件缝合线本轮激活，见待办 1）**：其余十一文件（mouse 265/textfield 257/ui-bt_dialog 197/download 156/dialogs 154/tick 141/planner 140/dialog_keys 138/worker 129/writer 109/cmd 104）维持登记不拆。
- **DRY 残余组 111**（无产品源纯克隆对）：登记口径，无需动作。
- **环境面**：Rust 工具链/bb/APS 未装（本轮零代码零 .feature 无需求）；下一 coder 轮按 notes/environment.md 重建。

### 实现定义值登记
- 三判据阈值维持 D67；leech_ban_minutes 默认 60；allowed fast k=10 沿袭。
- 本轮零新增实现定义值（零产品代码改动）。

## 二、当前产出情况

### 本会话产物清单
- `project/handoff.md`：本轮唯一交接产物，整理重写（缝合线激活裁决 + 施工单入第二节；历史总账并入第一节）。
- `project/notes/architecture.md`：缝合线条目现行化（执行触发 = 操作者激活态、coder 轮首刀；替换「仅在功能面触及/分块需要时执行」旧口径）。
- 产品源码（src/）、features/、qa/、mission/、runners/、harness/、interim/ 全部零改动。

### 验证证据
| 验证项 | 结果 | 命令/依据 |
|---|---|---|
| 工作区基线 | git 树干净 @ d97d69e，与上游基线唯一 diff = 本轮 handoff + notes 一条 | `git -C /home/z/swarm-ezr2 status --short`（开工时为空） |
| 施工单结构核验 | app/bt_dialog.rs = 3 个 impl App 块（L100/L266/L409）+ impl Dialog（L25）+ 7 个自由函数（L9/15/1003/1018/1040 + trackers_buf）逐项清点一致；ui/popups.rs = trackers 域 10 项 + meta 域 6 项清点一致 | `grep -n "^impl \|^fn \|^pub\|^const" src/app/bt_dialog.rs src/ui/popups.rs`（施工单清单来源） |
| 可见性消费点普查 | 迁出须升 pub(crate) 的 7 项全部定位到精确消费行；外部路径消费仅 ui/mod.rs:188 一处；app::bt_dialog 无外部路径消费者（方法调用经 impl 解析） | `grep -rn "dlg_activate_\|add_bt_dialog_enter\|modify_bt_dialog_enter\|add_bt_dialog_char\|modify_bt_dialog_char\|parse_limit_field" src/` |
| 测试分布核验 | app/bt_dialog.rs 61 测试（测试区 L1049–3295）；ui/popups.rs 6 测试（trackers 侧 4 + meta 侧 2，3 fixture） | `grep -c "tokio::test\|#\[test\]"` |
| 遗留清点核证 | v1.88 登记 coder 项 merge_connected_source 已实现（libtorrent/src/engine/mod.rs:2133 + 单测） | `grep -rn "merge_connected_source" src/` |

### 对账口径
- 与上游基线（architect 20261230）增量 = 本 handoff 重写 + notes/architecture.md 一条现行化；其余零 diff。
- 本轮零代码零 .feature → 不引入新计数；基线沿袭 architect 轮口径（单测 1525P/0F、十三文件变异点恒等、CRAP/DRY/行覆盖沿 cleaner-r4 正本）。缝合线分模块执行后的新基线由 coder 轮按施工单验证协议产出（含点数对账 238/168）。

### 待办与待批

**1. 缝合线分模块（激活态——归下一 coder 轮，开工首刀必做；本轮唯一移交执行项）**

> 依据：操作者 20261230 chat 指令点名「bt_dialog/popups 缝合线分模块」为待解决遗留项——architect 裁决 ③ 的条件性备案（architect-review-20261230.md「缝合线方案」）经此指令**激活为必做**。执行纪律 = notes/rust.md「拆大文件」+ notes/architecture.md「大文件机械分模块配方」：纯移动零行为变化；**每刀 `cargo build` + `cargo test --bin ezr` 两步各自全绿再进下一刀**；切分对 doc 注释/属性边界的 off-by-one 高发——每刀后先 cargo build 再继续，孤儿 doc 与双重 impl 头都是必踩点；unused import 用 cargo fix 修剪后全目标重编兜底；收尾 `cargo fmt --check` + `cargo clippy --all-targets` 0/0 + `cargo mutants --list` 点数对账（搬运不增减）。开工前环境按 notes/environment.md 重建。施工单为自足执行件（逐项清单均经实地核验），无需重新分析。

**1a. app/bt_dialog.rs（3295 行）→ `src/app/bt_dialog/` 目录（三缝：magnet.rs / tree.rs / confirm.rs）**

| 目标文件 | 迁入项（按现行树逐项清点，"现 L"= bt_dialog.rs 行号锚） |
|---|---|
| `magnet.rs` | impl App 块一（现 L100–265：open_add_bt_dialog_with / open_modify_bt_dialog / modify_dialog_entry / make_bt_spec——添加对话框开启为磁力元数据就绪承接面）+ 自由函数 magnet_same_target（现 L15）+ trackers_buf（现 L9，仅块一两处消费 L131/L175） |
| `tree.rs` | impl Dialog 全块（现 L25–98：bt_progress_map / bt_dir_selected_size——文件树进度映射与目录尺寸）+ 树核算自由函数三件（现 L1003–1048：bt_disk_selected_bytes / files_in_metainfo_order / new_total_of） |
| `confirm.rs` | impl App 块二（现 L266–408：add/modify 对话框 enter/char 输入路由 + bt_trackers_char/bt_torrent_char/bt_limit_char/bt_list_char 四域字段处理）+ impl App 块三（现 L409–1002：merge_trackers 校验族 + 确认链 bt_add_*/dlg_confirm_add_bt + 修改族 dlg_confirm_modify_bt/bt_modify_*/parse_limit_field）——输入路由与确认/修改应用同属确认交互域 |
| `mod.rs` | 模块声明（mod magnet; mod tree; mod confirm; #[cfg(test)] mod tests;）+ `use` 收口（子文件头部放绝对路径 use 块 + `use super::*;`） |

文件名为 architect 裁决钦定三缝名；内容归属以 impl 块为刀整体搬迁（机械分模块不在块内再拆），对应关系见上表。

**可见性规则（cargo build 可见性错误驱动逐项校正，零行为语义）**：
- 现为 pub(super)（app 层可见）且被 app 兄弟模块消费的 **7 项迁出后升 pub(crate）**（pub(super) 语义随文件位置从「app 层」收窄为「bt_dialog 子树」，不改则兄弟模块编译断）：dlg_activate_add_bt / dlg_activate_modify_bt（app/mouse.rs:673-674）、add_bt_dialog_enter / modify_bt_dialog_enter / add_bt_dialog_char / modify_bt_dialog_char（app/dialog_keys/mod.rs:284-285,317-318）、parse_limit_field（app/dialogs.rs:289）。
- 现为 pub(crate) 的项（open_add_bt_dialog_with / open_modify_bt_dialog / modify_dialog_entry / make_bt_spec / bt_progress_map / bt_dir_selected_size / merge_trackers / dlg_confirm_add_bt / bt_trackers_newline）迁出后**维持 pub(crate)**。
- 现私有且迁出后跨子文件或 tests.rs 消费的项**升 pub(super)**（bt_dialog 子树内可见、不外溢），已定位 4 项：magnet_same_target / files_in_metainfo_order / new_total_of / bt_disk_selected_bytes（confirm.rs 与 tests 消费，消费点 L511/L641/L747/L780/L913/L1500）；其余以编译错误逐项校正。
- 方法调用经 impl 解析不随文件位置变化：app 外部对 app::bt_dialog 项**零路径改动**（已核验无外部路径消费者）。

**1b. ui/popups.rs（1135 行）→ 拆出 `src/ui/trackers_win.rs`（trackers 窗口全域独立）**

| 目标文件 | 迁入项 |
|---|---|
| `trackers_win.rs`（新建） | TRACKERS_* 常量 8 项（现 L17–25）+ discovery_counts（L226）+ draw_trackers（L243，维持 pub(super)）+ trackers_header_spans（L370）+ sticky_row_fields（L413）+ sticky_peer_color（L449）+ push_sticky_rows（L457）+ tracker_status_view（L536）+ tracker_line_spans（L596）+ push_tracker_rows（L663）+ 仅 trackers 侧消费的列渲染 helper push_col（L47）/ push_col_spans（L58）+ trackers 侧测试与 fixture（bt_task_with_trackers / conn_row 两 fixture + trackers_popup_geometry_columns_and_wrapping / trackers_popup_real_status_and_thin_lines / trackers_popup_countdown_fits_multi_digit_seconds / discovery_counts_splits_leech_seed_by_flag 四测） |
| `popups.rs`（余量） | 元数据窗口全域：wrap_by_width（L27，仅 meta 侧消费 L98）/ meta_rect / magnet_seed_rows / meta_status_line / meta_progress_filled + draw_magnet_meta（L127，维持 pub(super)）+ meta 侧测试（make_meta_app fixture + meta_window_demo_parity_layout / meta_window_progress_bar_colors_and_piece_ratio 两测） |

**消费点**：ui/mod.rs:188 `popups::draw_trackers` 改 `trackers_win::draw_trackers`（一行）+ 新增 `mod trackers_win;` 声明；ui/mod.rs:189 draw_magnet_meta 不变（外部路径消费者已核验仅此一处）。

**点数对账（cargo mutants --list，收尾必做，正本入 `project/interim/coder-<日期>/`）**：
- app/bt_dialog 域：Σ(mod.rs 余量 + magnet.rs + tree.rs + confirm.rs 产品区点数) = **238**（architect 20261230 正本逐文件恒等基线）；
- ui/popups 域：trackers_win.rs + popups.rs 余量 = **168**（同上基线）。

**2. hardender（沿袭移交，非本轮新增）**：全量变异按十三文件登记口径推进（缝合线两文件分模块后可用 `--file` 按新文件更细分块）；worker.rs 幸存体触发裁决 ② RecvState 条件拆分方案（architect-review-20261230.md 裁决 ②）。
**3. cleaner（沿袭）**：无第五轮动作需求（余量全为登记口径项）。
**4. 无待批项**：本轮无阻塞、无未决澄清、无需要操作者批准的裁决（激活依据 = 操作者指令原文）。

### 移交建议
- 操作者显式决定下一步（宪法「不自动流转」）：**`bin/swarm begin six-pack/coder`**——开工首刀执行第二节待办 1 施工单（缝合线分模块，逐刀两步全绿 + 点数对账），随后按常规 coder 流程；或 `bin/swarm complete` 直接归档（本轮为纯裁决轮、零代码面，归档即合理终点）。
- 全新沙箱恢复路径：GitHub HEAD（或本归档 tarball 解包，注意 packaging.md「覆盖解压过期文件」先对清单）落位 `/home/z/swarm-ezr2`（notes/environment.md「仓库落位路径」纪律）→ 按其环境节重建工具链 → `bin/swarm begin six-pack/coder`（以本 handoff 为上游交接内容）。
