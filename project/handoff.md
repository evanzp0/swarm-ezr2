# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/coder（20261214-2 操作者 bug 轮）——元数据窗口进度条全宽 + 添加 BT 首行字段改名 url + 磁力预填口径固化（124P/0F + PTY 零新增）**
> 路径：specifier（20261210 遗留清理轮）✓ → coder ✓ → cleaner ✓ → architect ✓ → hardender ×3 ✓ → QA ×2 ✓（20261213-2 六角色链收官）→ specifier（20261214 phase-03 建档 v1.0）✓ → specifier（v1.1 裁决落实）✓ → coder（20261214 phase-03 demo 同构，FR-03-14）✓ → **coder（本轮，20261214-2 操作者 bug 轮）**
> 会话：coder-20261214-bug-round（上游交接 = handoff.md 历史总账 + 操作者 chat bug 指令三条：①获取元数据窗口进度条太短应与窗口长度相当并保留左右 padding；②添加 BT 任务窗口第一行字段 title「种子」→「url」；③magnet 添加的 BT 任务经元数据就绪转后首行值应保持 magnet 原文而非 .torrent 路径）
> 环境：stable 1.100.1（rustup 1.29.3，rsproxy.cn 镜像；cargo 经 $HOME/.cargo/bin）；pyte 0.8.2（PTY 脚本依赖）；产品端 project/ezr/** 两轮累计零改动。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 MDM 移植 + BT 引擎 + TUI）。需求权威 = `mission.md`（**v1.75**）+ `mission/phase-01.md` + `phase-02.md` + **`phase-03.md`（v1.1 裁决落实定稿）** + `phase-04.md` + `phase-05.md`；ezr 不做旧版本兼容（操作者钦定沿袭）。
- ezr-demo：仓内 TUI 界面演示原型（镜像参照物）。20261213「demo 永久豁免」裁决由操作者 20261214 显式指令对指定面解除（trackers 窗口/并发 panel 旗标/帮助/docs/获取元数据窗口，FR-03-14①–④⑦），其余 demo 面豁免维持。
- 前轮链条：specifier → coder → cleaner → architect → hardender（20261209）→ QA 全绿（20261210）→ 20261210-11 遗留清理轮五连 → hardender（20261211/12/12-2）→ QA（20261213 终验 + 20261213-2 demo 清理裁决）→ 链收官 → specifier（20261214 phase-03 建档 v1.0 + v1.1）→ coder（20261214 FR-03-14 demo 同构）。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| （历轮至 20261214） | phase-01/02/05 规格三层 + 产品端全量实现 + MDM 引擎移植 + 加固测试族 + FR-03-14 demo 六面同构 | 已交付（历轮 handoff 归档） | demo 123P/0F + clippy 0 + fmt 干净 + PTY 八脚本基线名单级零新增（历轮归档） |
| specifier（20261214 v1.0 + v1.1） | phase-03 v1.1（FR-03-01–14 + D120–D134）+ mission.md v1.75 + features 五新建八修订 | 已交付（历轮 handoff 归档） | APS 13/13 + 5/5 退出码 0 |
| coder（20261214） | FR-03-14 ezr-demo 六面同构（trackers sticky 三行/旗标池 18/帮助 87 行/元数据窗口 64×9 全链/docs §6.14/守卫 107→123P） | 已交付（历轮 handoff 归档） | 123P/0F；PTY 基线对照零新增 |
| **coder（本轮，20261214-2）** | **操作者 bug 轮三面修复**：①**元数据窗口进度条全宽**（`META_BAR_W=40` 定宽退役，bar_w = content_w = 内框 62 − 左右各 2 列 S2 padding = **58 列**，`█`/`░` 同宽贯通；操作者 bug 轮钦定「与窗口长度相当、保留左右 padding」）；②**添加 BT 首行字段 title「种子」→「url」**（dialogs.rs bt_text_row label；焦点 0/值预填/标签 pad 7 列 + `> ` 同构不变；空值 toast 口径不变；帮助窗「字段焦点循环」文案同步 url·目录·列表·并发·限速·代理·trackers·按钮）；③**磁力预填口径固化**（现状核查 = `open_add_bt_dialog_from_magnet` 已 `torrent: with_value(magnet)` + 只读锁，确认建任务任务 url = 磁力原文——现状已满足操作者要求，本轮以渲染级守卫测试固化并登记口径）；连带同步：旧断言消息「种子行」→「url 行/磁力行」按域改判（元数据窗口两行 wrap 行 = 磁力行、BT 对话框首行 = url 行）、docs 头部 v1.73 修订条目 + §6.9（磁力来源态①/打开预填/布局示例/焦点表/焦点循环/确认臂）+ §6.11 磁力臂与 .torrent 臂预填口径 + §6.14 进度条全宽登记 + §4.2.6 实例表 + §7.3 交互表 + verify_phase2_ui.py B-TP 断言改判（种子→url，切片 [2:6]→[2:5] 按显示宽重算，注明操作者 bug 轮依据） | 已交付 | cargo test **124P/0F**（123→+1 新增磁力就绪转渲染守卫 + 元数据窗口测试扩全宽断言）；cargo fmt --check 干净；cargo clippy --all-targets **0 警告**；PTY verify_phase2_ui 复跑失败名单与沿袭基线一致（仅 C1×2，零新增）且 B-TP url 断言 PASS；verify_trackers_popup 复跑仅沿袭 T0/T3（T1/T2 全绿零波及）；前台冒烟 9/9（见验证证据） |

### 遗留受限项（当前有效）
- **沿袭登记（非待办、非本轮域）**：ezr-proxy handle_socks5 写误臂 4 行（cov 地板 0.962）；QA-BE 族 7 项 S；QA-01-01 偶发时序 flake；`resume_download_shows_active_blocks_and_four_states` 插桩负载 flake；`mutation::mut_norange...` 负载假红；specifier 轮 D125⑥（announce 10 分钟）与 D130④（reject 宽容）两项 lt 源码级补证待 web 配额恢复（规格注记级，非实现阻塞）。
- **PTY verify 家族环境沿袭失败（基线名单级核对一致，历轮沿袭，按 20261110「不修」沿袭）**：verify_ezr 19 项（N/O/P 场景族：掩码 IP 列提取读到序号列、B 断开/递补时序——两次连跑名单逐项一致 = 确定性环境失败）、verify_trackers_popup T0（弹窗标题检测）+T3（修改对话框打开）、verify_phase2_ui C1×2（标题/几何）、verify_v172 A3/A4/B3（Cookies 盒行数与视口跟随）、verify_size_move 还原 A/B×3（页签计数时序）、check_popup_integrity 2 项（添加框/下拉边框穿透）、verify_scrollbar_universal 脚本 TypeError（None 坐标）。**本轮两脚本复跑（phase2_ui/trackers_popup）失败名单与该沿袭基线逐项一致，零新增**；收敛需操作者另开专项裁决（20261110 裁决域）。
- pyte 依赖脚本需 `pip install pyte`；本沙箱已装 0.8.2。cargo 不在默认 PATH，经 `$HOME/.cargo/bin/cargo` 调用（rustup 装于用户主目录）。
- 本轮无 blocked 事项。

### 实现定义值登记（累计覆盖为最新全量）
- **产品侧 D44–D134 沿袭全部有效**（全表见 `mission/phase-03.md` v1.1 §3）。
- **demo 侧实现定义值（演示口径，登记备 QA/下游对账）**：①sticky 三行演示计数 DHT 4/12、PeX 2/8、LSD 1/3（FR-03-14① 常量 `TRACKERS_STICKY_ROWS`）；②元数据演示时间轴 = 0–1.5s 无 peer 稳态 → peer 3 个 + 每 1.2s 收一片（1/4→4/4）→ 5.1s 就绪转（`META_PEER_AT/META_PIECE_EVERY/META_READY_AT`）；③磁力任务演示名池 5 条（`magnet_meta_name`，btih 确定性哈希取模）；④元数据窗口布局 = 内框 62×7：磁力行 2 行（y+1/2）+ 状态行（y+3）+ **进度条 = 内容行全宽 58 列（y+4；v1.73 操作者 bug 轮全宽改判，原 40 列定宽退役；filled = ⌊58×k/n⌋）** + 提示行（y+5）+ [ 取消 ] 行（y+6，内框末行）；⑤**添加 BT 首行字段 title = url（v1.73；焦点 0、标签 pad 7 列 + `> `，值 = 来源预填：.torrent 臂 = 输入路径、磁力臂 = magnet 原文只读锁；空值 toast `⚠ 请输入种子文件路径` 不变）**。

## 二、当前产出情况

### 本会话产物清单（git 增量变更面全部位于 ezr-demo/** 与 project/notes、handoff）
1. `ezr-demo/src/ui/meta.rs`：`META_BAR_W` 常量删除；`let bar_w = content_w;`（进度条 = 内容行全宽，58 列 @64×9 默认窗口）。
2. `ezr-demo/src/ui/dialogs.rs`：添加 BT 对话框首行 `bt_text_row` label `"种子"` → `"url"`（仅 is_add 分支；修改对话框无此字段）。
3. `ezr-demo/src/ui/popups.rs`：help_lines「字段焦点循环（种子·…）」→「（url·目录·列表·并发·限速·代理·trackers·按钮）」（行数不变，87 行口径维持）。
4. `ezr-demo/src/app/cmd.rs`：四条断言消息按新口径改判（磁力行预填/url 行只读锁/只读锁不改写 url 行/url 行预填输入路径）。
5. `ezr-demo/src/ui/mod.rs`：ui_phase3_tests 新增 `render_meta_only` 定向渲染助手 + `magnet_ready_transition_prefills_url_row_with_magnet` 守卫（就绪转后全屏渲染断言 `url    > magnet:?xt=urn:btih:…` 前缀）；`metadata_window_renders_product_shape_with_demo_values` 扩全宽断言（空轨 `░==58` + 2/4 态 `█==29 && █+░==58`）；两条消息改判（磁力行 = magnet 原文只读/磁力来源 url 行只读）。
6. `ezr-demo/scripts/verify_phase2_ui.py`：B-TP 断言改判（检查名与期望 `种子`→`url`、切片 `[inner_x+2:inner_x+6]`→`[inner_x+2:inner_x+5]`）+ 头注注明操作者 bug 轮 20261214 依据。
7. `ezr-demo/docs/ezr-demo UI界面及交互设计规范.md`：头部 **v1.73 修订条目**（三 bug 面全登记）+ §6.9 六处（磁力来源态① url 行预填口径/打开预填/布局示例 `url    >`/焦点表 `0 url`/焦点循环/确认臂 url 来源为空）+ §6.11 两处（.torrent 臂「预填 url 行 = 输入路径」/磁力臂「磁力行 = magnet 原文」×2）+ §6.14 两处（布局「磁力行」/状态行与进度「宽度 = 内容行全宽 58 列」）+ §4.2.6 实例表（url 行只读锁 + v1.73 改名注记）+ §7.3 交互表（磁力行只读）；全文「种子行」旧口径清零（rg 复核零命中）。
8. `project/notes/testing.md`：本轮四条经验沉淀（字段改名轮同步四面/磁力行与 url 行术语分域/冒烟轮询取样协议/定向渲染断言进度条几何）。
9. `project/handoff.md`：本文件（整理重写）。
10. **未改动**：`project/ezr/**`（产品端零字节改动）；`.work/tmp/smoke_bug_round.py` 为本轮冒烟脚本（会话级临时件，complete 清理）。

### 验证证据
| 验证项 | 结果 | 命令（cwd = swarm 根，可复现） |
|---|---|---|
| 单元测试 | **124P / 0F**（基线 123 → +1） | `(cd ezr-demo && ~/.cargo/bin/cargo test)` |
| clippy | --all-targets 0 警告 | `(cd ezr-demo && ~/.cargo/bin/cargo clippy --all-targets)` |
| rustfmt | --check 干净 | `(cd ezr-demo && ~/.cargo/bin/cargo fmt --check)` |
| PTY 改判面复跑 | verify_phase2_ui：B 段全过含 **B-TP url 断言 PASS**，失败仅沿袭 C1×2（名单与基线一致零新增）；verify_trackers_popup：T1/T2 全绿零波及，失败仅沿袭 T0/T3 | `(cd ezr-demo && cargo build --release && python3 scripts/verify_phase2_ui.py && python3 scripts/verify_trackers_popup.py)` |
| 前台冒烟（PTY 驱动，轮询锚定取样） | **9/9**：元数据窗口打开 → 无 peer 态进度条 `░=58`（全宽 0 填充）→ 轮询至 2/4 分片态 `█=29 ░=29`（全宽 29 填充）→ 就绪转「添加任务：BT」→ 首行 `url    > magnet:?xt=urn:btih:9f86…`（值 = magnet 原文）→ 旧「种子 >」标签零命中 → Esc 关闭终止不建任务 | `(cd ezr-demo && python3 ../.work/tmp/smoke_bug_round.py)` |
| 残留复核 | docs/src/scripts 旧口径「种子行/种子·/（种子/」rg 零命中 | `rg -n "种子行|种子·|（种子/" ezr-demo/docs ezr-demo/src ezr-demo/scripts` |
| 工作区边界 | git 变更全部位于 ezr-demo/**、project/notes/**、project/handoff.md；`project/ezr/**` 零改动 | `git status --short` |

### 对账口径
- **测试计数链**：demo 单测 123P（FR-03-14 轮基线）→ **124P**（+1：`magnet_ready_transition_prefills_url_row_with_magnet` 新增；`metadata_window_renders_product_shape_with_demo_values` 为断言扩入不增数）；无跳删。
- **帮助行数链**：87 行不变（「字段焦点循环」为行内文案改判不增行）。
- **进度条宽度链**：40 列定宽 → **58 列内容全宽**（内框 62 − 左右各 2 列 S2 padding；操作者 bug 轮钦定；`filled = ⌊58×k/n⌋`，2/4 → 29 已双向实证）。
- **PTY 失败账**：本轮新增 0；两复跑脚本失败名单与沿袭基线逐项一致。
- **退役清单（demo 面，ezr 不做旧版本兼容零保留）**：`META_BAR_W=40` 定宽口径、添加 BT 首行「种子」字段 title、帮助窗「字段焦点循环（种子·…）」文案、docs 旧「种子行」混合称谓（元数据窗口行统一「磁力行」、BT 对话框首行统一「url 行」）。

### 待办与待批（未决项）
- 无 blocked、无待批。三处 bug 面均按操作者指令落地；进度条全宽（58 列）与 url 字段名如操作者有异议可回退（均为单点常量/字符串级）。
- 提示（非本轮域）：phase-03 产品端实现（FR-03-01–13，project/ezr/**）与四个新 QA fixture 仍未开工——归后续 coder 轮全量实现；PTY verify 家族沿袭失败清单收敛仍属操作者裁决域（20261110「不修」沿袭，建议另开专项轮）。

### 移交建议
- 下一步建议按链运行 **six-pack/cleaner**（对 ezr-demo 本轮触碰面做 CRAP/DRY 审查；demo 955 豁免裁决照旧约束清理范围）→ architect → QA；或操作者直接指定后续轮次（如产品端 phase-03 实现，规格依据 = `mission/phase-03.md` v1.1 + features/17 七场景 + 06/07/14/16/18/15 修订面）。
- 若续跑产品端实现：建议顺序沿 specifier 轮移交建议（FR-03-01/02 → FR-03-09 → FR-03-03 → FR-03-04/05/06 → FR-03-07/08 → FR-03-10 → FR-03-11/12/13 → FR-03-14 已完成）。

By coder.
