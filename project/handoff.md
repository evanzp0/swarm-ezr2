# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/coder（20261209 对话框滚动条状态机轮）——已完成**
> 路径：specifier ✓ → coder ✓ → … → coder（视口回拽修复轮）✓ → **coder（本轮）** ✓
> 会话：six-pack-coder-20261209-dialog-sb-state-machine（上游交接 = handoff.md 历史总账 + 操作者 chat 指令「cookies 输入框和 BT trackers 输入框滚动条以及上下箭头交互都是错误的，只有命令窗口的滚动条和上下箭头的交互是正确的」）
> 任务定性 = FR-01-120 交互缺陷第三轮：对话框滚动条鼠标状态机缺臂——`on_mouse_dialog` 无 `Up→sb_release`（连发永不释放 → 每 tick 自动步进到钳制边界，用户滚轮下滚被持续拽回）与无 `Drag→sb_drag_move/sb_arrow_follow`（滑块拖拽无响应、按压高亮卡死）；产品端 ezr 与 ezr-demo 双侧收口
> 环境：**RUSTUP_TOOLCHAIN=nightly-2026-12-07**（rsproxy registry；前台串行口径沿袭）；PTY 取证脚本 `.work/tmp/repro_dialog_scroll.py`（cookies 盒 16 断言）与 `.work/tmp/repro_trackers_scroll.py`（trackers 盒 11 断言，mktorrent 造种走 BT 对话框），会话级临时件不入档
> 本轮改动面：ezr 1 文件（mouse.rs Drag/Up 两臂 + 7 新测）+ ezr-demo 2 文件（mouse.rs Drag 臂补 sb_arrow_follow + ui/mod.rs 3 新测）；多行缓冲/跟随语义/焦点落点零改动（前两轮语义修复保留有效），cookies 原文落库语义不变

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 + BT 引擎 + TUI）。需求权威 = `mission.md`（v1.72）+ `mission/phase-01.md`（v1.60）+ `mission/phase-02.md`（v1.27）+ `mission/phase-05.md`（v1.6）；**ezr 不做旧版本兼容（操作者钦定沿袭）**。
- FR-01-120（Cookies 多行输入盒）产品面 + 交互面前两轮已闭环；本轮为第三处交互缺陷修复：对话框滚动条鼠标状态机三臂补齐（press/release/drag 成套）。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| （历轮至 coder 视口回拽修复轮） | 规格三层 + 产品端实现 + 多轮 bug 修复 + Cookies 盒 6 行/原文落库/引擎归一 + follow 语义修复 + demo 同构 | 已交付（历轮 handoff 归档） | ezr 2631P/0F + clippy 0 + arch_check 全绿；demo 104P/0F |
| **coder（本轮，20261209 对话框滚动条状态机轮）** | `on_mouse_dialog` Drag 臂补 `sb_arrow_follow`+`sb_drag_move`（sb_drag 优先消费）、Up 臂两分支补 `sb_release()`、✗ 闭锁拖出解除镜像命令窗口；ezr-demo Drag 臂补 `sb_arrow_follow`（demo release/drag 路由原本齐全）；产品 7 新测 + demo 3 新测（TDD 先红后绿）；PTY 实机回归双盒双端全过 | 已交付 | ezr 全量 **1502P/0F**（基线 1495 + 7）+ g_live **1068P/0F** + 其余套件全 0F + clippy 0 + fmt clean + arch_check 通过；demo **107P/0F**（基线 104 + 3）+ clippy 0 + fmt clean；PTY：cookies 盒产品 16/16、demo 16/16，trackers 盒产品 11/11、demo 11/11 |

### 遗留受限项（当前有效）
- **本轮无新增遗留**。沿袭登记（非待办）：ezr-proxy handle_socks5 写误臂 4 行（cov 地板 0.962）；④ 单流降级路径不感知代理热切、⑰ HT-10 稀疏 S 口径不变。
- 6 行 Cookies 盒垂直滚动条 track_len=2、travel=1（滑块 2 档）为小盒固有量化，非缺陷（沿袭登记）。
- 产品 BT 对话框代理下拉 Tab 锚点（AddBt→7、ModifyBt→5）保持既有值不动（demo 为 8/6，既有差异，范围外）。
- 本轮无 blocked 事项。

### 实现定义值登记（累计覆盖为最新全量）
- **D111–D120 沿袭全部有效，本轮零新增零修订**（对话框滚动条状态机属既有 sb_press/sb_release/sb_hold_tick 机制的臂补齐，不涉产品契约值）。

## 二、当前产出情况

### 本会话产物清单（20261209 对话框滚动条状态机轮）
1. **ezr/product**：
   - `src/app/mouse.rs`：`on_mouse_dialog` Drag 臂重写（x_press 拖出解除 → `sb_arrow_follow` → `sb_drag_move` 优先消费 → 窗体拖拽）、Up 臂两分支补 `sb_release()`（x_press 分支先释放再裁决关闭）；新增 `dialog_sb_mouse_tests` 7 测（箭头松开连发停止/滚轮不被拽回/尾箭头松开停止/滑块拖拽随动/拖离箭头解除高亮/trackers 盒同款 2 测/✗ 闭锁拖出）。
2. **ezr-demo**：
   - `src/app/mouse.rs`：对话框 Drag 臂补 `sb_arrow_follow`（与产品/help/pieces 对齐）。
   - `src/ui/mod.rs`：新增 `dialog_sb_mouse_tests` 3 测（连发松开即停+滚轮不被拽回/滑块拖拽随动/拖离箭头解除高亮）。
3. **经验沉淀**：`notes/architecture.md`（对话框滚动条状态机三件成套纪律：press/release/drag 必须paired，根因三段式）、`notes/testing.md`（PTY 实测滚动交互三坑：pyte 宽字空胞精确比较、连发不确定步数先锚定再单步、demo 模拟噪声盒区域裁剪签名）、`notes/INDEX.md` 补本轮索引行。

### 验证证据（交接四要素①：本地验证命令清单，按序，cwd = project/ezr（demo 为 ezr-demo/），前台串行）
| 序 | 验证项 | 结果 | 命令 |
|---|---|---|---|
| 1 | 产品端全量单测（bin） | **1502P/0F**（基线 1495 + 新增 7） | `RUSTUP_TOOLCHAIN=nightly-2026-12-07 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 cargo test --bin ezr` |
| 2 | 集成 hardening_g_live | **1068P/0F**（沿袭基线 + include 同源 7 测计入） | `cargo test --test hardening_g_live`（环境变量同上） |
| 3 | 集成 hardening_g_main / g_proxy | 2P/0F、1P/0F | `cargo test --test hardening_g_main`、`--test hardening_g_proxy` |
| 4 | 其余 bin（fixture/proxy/mktorrent） | 42P、9P、21P 全 0F | `cargo test --bin ezr-fixture --bin ezr-proxy --bin ezr-mktorrent` |
| 5 | clippy 全目标 | 0 警告 | `cargo clippy --all-targets` |
| 6 | fmt | clean | `cargo fmt --check` |
| 7 | 架构边界 | 全部通过 | `bash scripts/arch_check.sh` |
| 8 | ezr-demo 全量 | **107P/0F**（基线 104 + 新增 3） | `cargo test`（cwd = ezr-demo，环境变量同上） |
| 9 | ezr-demo clippy / fmt | 0 警告 / clean | `cargo clippy --all-targets`、`cargo fmt --check` |
| 10 | PTY 实机回归（产品 + demo 二进制） | cookies 盒 16/16 × 2 端、trackers 盒 11/11 × 2 端 | `python3 .work/tmp/repro_dialog_scroll.py <bin>`、`python3 .work/tmp/repro_trackers_scroll.py <bin> <mktorrent>`：箭头按压响应、松开连发停止（自动回滚根除）、滚轮下滚不被拽回、滑块拖拽随动、键盘 ↑/↓ 视口跟随光标（与命令窗口同款状态机实证） |

### 对账口径
- 产品 bin 1495 → 1502（+7 = dialog_sb_mouse_tests 7）；g_live 1061 → 1068（+7 = 同一测试模块经 include! 同源计入）；demo 104 → 107（+3）。三处差值均可由新增测试模块复算自洽。

### 待办与待批（未决项）
- 无。

### 移交建议
- 本轮为交互缺陷定点修复，直接交操作者验收（实测重点：添加/修改 http 对话框 cookies 盒与 BT 对话框 trackers 盒的滚动条拖拽、上下箭头按压-松开、滚轮滚动，行为应与命令窗口一致）。如操作者认可，无需续跑其他角色；如有新缺陷，按需 `bin/swarm begin six-pack/coder`。
