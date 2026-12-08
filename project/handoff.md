# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/coder（20261208，产品端 v1.70 UI 修订实现轮——LT 零速 dash + 修改 BT 对话框下载进度列，产品 task_lines/dialog 树同构落地）——已完成**
> 路径：specifier ✓ → coder ✓ → cleaner ✓ → architect ✓ → hardender ✓ → QA ✓ → coder（修改任务三 bug 修复轮）✓ → coder（BT 勾选分块视图修复轮）✓ → coder（HTTP 并发热调收敛轮）✓ → cleaner（chunk_done 收敛轮）✓ → architect（遗留清理轮）✓ → architect（测试基建迁移轮）✓ → hardender（20261205 变异加固轮）✓ → hardender（20261206 遗留清理轮）✓ → hardender（20261207 补杀收敛轮）✓ → hardender（四件套执行层重建轮）✓ → specifier（遗留项收口轮）✓ → specifier（mission 修订注记结案轮）✓ → hardender（⑯ 销项轮）✓ → QA（runner 构建 + 终验轮）✓ → QA（⑱⑲ 裁决轮）✓ → specifier（v1.70 UI 修订轮）✓ → **coder（本轮，产品端实现轮）** ✓
> 会话：six-pack-coder-20261208-v170-product（上游交接 = handoff.md 历史总账 + 操作者指令「执行 six-pack/coder」；移交面 = specifier v1.70 轮移交建议：产品端 LT 零速 dash + 修改 BT 对话框下载进度列 + 相关产品单测与 QA runner 断言，按钮映射产品端无需改动）
> 环境：nightly 1.102.0（ezr rust-toolchain.toml 钉定全项目 cargo 命令；沙箱重建 rustup stable 1.100.1 + nightly minimal via rsproxy 镜像）；QA runner 依赖 pyte/wcwidth/libtorrent 已装（pypi.org）；ezr-demo 无 toolchain 钉定（本轮零改动，历轮 stable 1.100.1 口径沿袭）
> 本轮任务定性：specifier（v1.70 UI 修订轮）规格/QA/demo 三层交付后，本轮按移交建议完成**产品端 ezr 实现**（沿 v1.53+ 先例），规格/QA/mission 文档面零改动（其口径已由 specifier 轮定稿）。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 + BT 引擎 + TUI）。需求权威 = `mission.md`（**v1.70**）+ `mission/phase-05.md`（v1.6）+ `mission/phase-02.md`（**v1.26**）+ `mission/phase-01.md`（v1.59）；ezr 不做旧版本兼容（操作者钦定沿袭）。
- v1.70 三层归位：FR-02-38 v1.23（LT 零速 dash，D108）、FR-02-03 v1.17（修改 BT 对话框文件树「下载进度」列，D109）、D110（按钮命中映射 demo 漂移修复，规格语义零改动）。①② 产品端实现由本轮 coder 交付；③ demo 同构 + 规格/QA/mission 文档面已由 specifier 轮交付。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| （历轮至 QA ⑱⑲ 裁决轮） | 规格三层 + 产品端实现 + 四轮 bug 修复 + 测试基建迁移 + 变异加固（263 体差分）+ runner 交付 + ⑱⑲ 规格表述收口 | 已交付（历轮 handoff 归档） | bin 1445P/0F + clippy 0 + 软变异 352/352/0/0 + 13 套件 18P + 2S |
| specifier（20261208 v1.70 UI 修订轮） | mission.md v1.70 + phase-02 v1.26（FR-02-38 v1.23 / FR-02-03 v1.17 / D108–D110）；features/09 v1.56 + features/01 v1.53 + features/08 v1.53 + features/07 注记；qa/09 + qa/01 + qa/08 + qa/07 注记；ezr-demo 同构落地（6 文件 + ui_v170_tests 4 项）+ docs 设计规范 v1.70 + README 变更记录 49 + PTY verify_v170.py（30 项） | 已交付 | demo 单测 95P/0F + clippy 0 + fmt clean；PTY verify_v170 30/30 + 回归 v153/v167/v168 全过（v166 5F = 过期断言登记，基线确证非本轮引入） |
| **coder（本轮，20261208 产品端实现轮）** | 产品端 ezr：src/ui/task_lines.rs（LT 零速 dash，D108 显示层判据）+ src/ui/tree.rs（TreeRow.progress + draw_tree_panel「下载进度」列渲染）+ src/ui/bt_dialog.rs（树行消费列值 + Dialog::bt_progress_map 灌满分配）+ src/app/mod.rs（Dialog.bt_prog_files 打开时快照字段）+ src/app/bt_dialog.rs（open_modify_bt_dialog 快照接线）；单测 +10（task_lines 3 + app/bt_dialog 4 + ui/tree 2 + ui/bt_dialog 集成 1）；QA runner：suite_modify_bt.py _case_14 新增（QA-MB-14）+ suite_tui_display.py _case_02 扩展（D108 两臂）+ suite_bt_engine.py _case_21 扩展（BT 零速臂）；notes/testing.md 6 条经验 + INDEX.md 同步 | 已交付 | bin 1521P/0F + 集成 1037P/0F + clippy 0 + fmt clean + release 零警告；QA-MB-14 P / QA-TD-02 P / QA-BE-21 P（详验证证据表） |

### 遗留受限项（当前有效）
- **② CPD 存量口径（沿袭）**：rust 252 组（download.rs↔flow.rs 1 组 MDM 期存量）+ python 68 组与基线一致；本轮产品树新增代码量小（696 行 diff 含测试/runner/notes），未复查 CPD——归下一 cleaner 轮按既有基线口径复查。
- **④ 单流降级路径不感知代理热切（沿袭登记）**：不变，实际影响面 ≈ 0。
- **⑦ supervise comp=9 / worker 退场区 CRAP（沿袭登记）**：本轮改动面不触及，证据沿袭。
- **⑰ HT-10 稀疏 S（沿袭登记）**：口径不变（沙箱 fs 规格内回退链）。
- **verify_v166.py 断言过期（沿袭登记）**：5 项失败 = v1.67 轮 min_split 默认改判后脚本仍断言旧形态；后续轮回归载体 = v167/v168/v170 + verify_ezr；是否重写 v166 归操作者裁量（S 级，不阻塞）。
- 已销项归档：历轮各项（见归档包 handoff）；本轮无新增 blocked 事项。

### 实现定义值登记（累计覆盖为最新全量）
- **D108（v1.70 specifier 轮立，本轮产品端落地，可回退）**：LT 零速 dash 显示口径 = 按**显示层**判定（`fmt_speed` 显示为 "0 B/s" 即 dash，覆盖速度恰 0 与微小速度取整为 0 两形态；不按原始 f64 比较——0.4 B/s 与 0.0 同臂）。产品端实现于 `remaining_tail`（BT/HTTP 两臂共用单点）。
- **D109（v1.70 specifier 轮立，本轮产品端落地，可回退）**：①添加对话框不渲染进度列（progress = None 不占宽度，名称预算相应多还 8 列）；②列值 = 磁盘态（打开时 downloaded 分配，对话框内勾选编辑不影响，确认后才按新勾选集落盘）；③分配基准 = downloaded 按**打开时**选中文件序依次灌满（每文件灌满其 size 再灌下一文件）；④未选文件恒 0、灌满选中文件后不溢出未选文件；⑤目录行 = 子树文件已下载合计 ÷ 子树大小合计；⑥progress 列宽 6（"100.0%"）、与尺寸列 2 列间隔、样式随尺寸列 DIM 族；任一行携带进度即整列渲染。产品端：快照 `Dialog.bt_prog_files`（open_modify_bt_dialog 接线）+ `Dialog::bt_progress_map` 灌满分配 + `TreeRow.progress` 渲染。
- **D110（v1.70 specifier 轮立，沿袭）**：按钮命中映射以渲染 idx 为准（添加 9/10/11、修改 7/8）；产品端映射已是现行焦点表（20261204 轮已修），本轮零改动（单测回归全绿确证）。
- D95–D107 沿袭有效（操作者否决窗口开放）。

## 二、当前产出情况

### 本会话产物清单（20261208 产品端实现轮）
1. **产品端 ezr 源码（5 文件 + 2 处字面量补字段）**：
   - `src/ui/task_lines.rs`——`remaining_tail` 加 D108 显示层判据（下载中且 `fmt_speed(t.speed) == "0 B/s"` → ` LT -`，原 `--:--`/巨大时长形态退役；BT/HTTP 两臂共用单点，正常速度 eta 不变、dash 臂不粘滞）；
   - `src/ui/tree.rs`——`TreeRow.progress: Option<f64>` 字段 + `draw_tree_panel` 列渲染（任一行携带进度即整列渲染、列宽 6 右对齐行尾、与尺寸列 2 列间隔、DIM 族/光标行白色、名称预算让位）；
   - `src/app/mod.rs`——`Dialog.bt_prog_files` 快照字段（blank 恒空 = AddBt 无进度语义）；
   - `src/app/bt_dialog.rs`——`open_modify_bt_dialog` 快照接线（打开时任务文件定格）+ `impl Dialog::bt_progress_map`（downloaded 按打开时选中序灌满，未选恒 0 不溢出）；
   - `src/ui/bt_dialog.rs`——树行消费列值（文件行 = 路径取数 ÷ size、目录行 = 路径前缀子树合计 ÷ 子树 size、添加框 progress = None）；
   - `src/tests/g_appcore.rs`、`src/ui/mod.rs`——既有 Dialog 字面量补 `bt_prog_files: Vec::new()`（结构字段增量适配，非行为改动）。
2. **单测 +10（主 bin 1445→1455）**：task_lines 3（零速两臂 dash / 微小速度取整同臂 / 正常速度不粘滞）、app/bt_dialog 4（打开时选中序灌满 / 未选恒零不溢出 / 对话框内勾选编辑不影响快照 / 无快照与无 task_id 空表）、ui/tree 2（列渲染右对齐 + 2 列间隔 / 无进度语义不占宽）、ui/bt_dialog 集成 1（修改框 50.0%/100.0%/14.3% 列值 + 取消勾选磁盘态不变 + 添加框无列；树导航走 on_key 用户可达路径）。
3. **QA runner（3 套件）**：`suite_modify_bt.py` 新增 `_case_14`（QA-MB-14 可执行化：seeder 限上传 24KB/s 门控带 37.5% 开修改框 → 树行进度列 100.0%/50.0%/0.0%/目录行子树合计 → 取消勾选 b.bin 编辑态判别式（c/d 恒 0.0% = 磁盘态口径）→ Esc 无落库 → 添加框无列）；`suite_tui_display.py` `_case_02` 扩展（D108 两臂：正常速度 `LT <eta>` 有界探测 + 停滞臂 `http_concurrency=1` + `?stall_until=1` 钉探测连接 → `↓ 0 B/s  LT -` 且无 `--:--`）；`suite_bt_engine.py` `_case_21` 扩展（零速 BT 臂：死端口 tracker + 独立 home 实例 → `[BT] [下载中]` 明细行 ` LT -` 且无 `--:--`）。
4. **经验沉淀（notes/testing.md 6 条 + INDEX.md 索引同步）**：任务行断言 `││` 左段切分与行内右对齐百分比取数、HTTP 零速观察窗构造（含 stall_from=2 被探测连接整流绕过的反例）、BT 零速任务构造（独立 home 防 UDS 单例锁）、BT 列表行百分比 piece 粒度步进门控带设计、ui 集成测试树导航 on_key 用户路径、g_live `#[path]` 挂载导致 src 内 cfg(test) 测试双目标计入的对账口径。

### 验证证据（交接四要素①：本地验证命令清单，按序，cwd = swarm 根，前台串行）
| 序 | 验证项 | 结果 | 命令 |
|---|---|---|---|
| 1 | 产品 bin 单测 | 1521P/0F（主 bin 1455P = 1445+10） | `(cd project/ezr && cargo test --quiet --bins)` |
| 2 | 集成 g_live | 1034P/0F（含 #[path] 挂载新增 4 测试） | `(cd project/ezr && cargo test --quiet --test hardening_g_live)` |
| 3 | 集成 g_main / g_proxy | 2P/0F、1P/0F | `(cd project/ezr && cargo test --quiet --test hardening_g_main)` / `…_g_proxy` |
| 4 | clippy | 0 警告 | `(cd project/ezr && cargo clippy --quiet --all-targets)` |
| 5 | fmt | clean | `(cd project/ezr && cargo fmt --check)` |
| 6 | release 构建 | 零警告 | `(cd project/ezr && CARGO_INCREMENTAL=0 cargo build --release --quiet)` |
| 7 | QA runner QA-MB-14 | P（46.9s） | `(cd project/qa/runners && QA_ONLY="QA-MB-14" python3 suite_modify_bt.py)` |
| 8 | QA runner QA-TD-02 | P（38.1s） | `(cd project/qa/runners && QA_TD_ONLY=2 python3 suite_tui_display.py)` |
| 9 | QA runner QA-BE-21 | P（12.9s） | `(cd project/qa/runners && QA_ONLY="QA-BE-21" python3 suite_bt_engine.py)` |

### 对账口径
- bin 全量 1521P = 主 bin 1455P（历轮 1445P + 本轮 10P：task_lines 3 + app/bt_dialog 4 + ui/tree 2 + ui/bt_dialog 集成 1）+ ezr-fixture 42P + ezr-mktorrent 9P + ezr-proxy 15P；无跳过。
- 集成 1037P = g_live 1034P（历轮 1030P + 本轮 app/bt_dialog.rs 4 测试经 `#[path]` 挂载计入）+ g_main 2P + g_proxy 1P。
- 全量 2558P/0F = bin 1521P + 集成 1037P。
- runner 受影响用例 3/3 P（QA-MB-14 新增、QA-TD-02/QA-BE-21 扩展）；本轮仅单跑受影响用例（QA_ONLY/QA_TD_ONLY 点名口径），全量 13 套件回归沿袭 20261207 QA 终验轮口径（18P + 2S）。
- 产品树改动面 = 7 源文件（含 2 处字面量补字段）+ 10 新测试，规格/QA 文档面零改动；ezr-demo 零改动（specifier 轮已交付）。

### 交接四要素②③④（沿袭口径重申）
- ② 会话运行时产物：`.work/tmp/qa-run/*.screen.txt` 失败现场快照与 `.work/tmp/probe_*.py` 探针脚本（complete 随会话清除）；复现命令见验证证据表。
- ③ QA runner 前台串行口径：套件间无并发、单套件内用例串行；本轮按点名单用例复跑。
- ④ 等价突变体清单沿袭不变（FILTERED 17 = equivalence-filter.json 单源承载；本轮产品树新增 = D108 显示层判据 + D109 列渲染判据面——无新 Gherkin Examples，APS 不适用本轮；语言变异归 hardender 轮）。

### 待办与待批（未决项）
- **无新增待办**。v1.70 三项需求的产品端实现全部闭环（产品源码/单测/runner 断言三层账目齐平）。
- 沿袭登记项（非本轮新增）：verify_v166 过期断言重写与否归操作者裁量（S 级，不阻塞）；D108–D110 操作者否决窗口开放（沿袭口径）。
- 操作者指令「遗留与待办在 CHAT 详述」的答复：本轮 CHAT 答复已列沿袭登记项与对账口径，无阻塞、无缺失输入。

### 移交建议
- **下一步运行 `six-pack/cleaner`**（沿角色链 coder → cleaner）：本轮产品树新增 ~250 行（含测试），cleaner 按既有基线口径做 CRAP/DRY 复查、行为保持清理与覆盖率核查；CPD 存量口径复查也在 cleaner 轮兑现。
- 如续跑新需求：按宪法「不自动流转」，由操作者显式 `bin/swarm begin <工作流>/<角色>` 开新会话（上游交接 = 本 handoff）。
