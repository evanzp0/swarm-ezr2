# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/coder（20261209 Cookies 产品面轮）——已完成**
> 路径：specifier ✓ → coder ✓ → … → specifier（v1.70 UI 修订轮）✓ → coder（树进度列 bug 修复轮）✓ → coder（目录行选中集聚合轮）✓ → cleaner（基线复查轮）✓ → specifier（两轮改判落账轮）✓ → architect（收敛裁决轮）✓ → specifier（Cookies 需求轮）✓ → **coder（本轮）** ✓
> 会话：six-pack-coder-20261209-cookies-product（上游交接 = handoff.md 历史总账 + 操作者 chat 指令「执行 six-pack/coder, ui 和交互参考 ezr-demo」「不要并发/后台执行」「根据设计合理性为原则，自主决策，不应有待办和遗留」）
> 任务定性 = FR-01-120 产品面实现轮：HTTP 添加/修改对话框 Cookies 多行输入盒 + 请求头携带 + 注册表持久化（规格与 demo 镜像已就绪，本轮实现产品端 ezr；UI/交互逐点镜像 ezr-demo 同构实现，操作者显式指令）
> 环境：**RUSTUP_TOOLCHAIN=nightly-2026-12-07**（1.102.0-nightly d25cb0721，与交接基线同 train 同 commit；rustup dist + cargo registry 全走 rsproxy）；**rustc 1.102 已移除 `-C fuse-ld`**，lld 桥接替代 = `rustflags = ["-Z","unstable-options","-C","linker-features=+lld"]`（详见 notes/environment.md 20261209 条目）；bb 1.13.231 + APS（.tools/，mutator patch 已 apply）本轮未用（coder 无 Gherkin 变异职责）；前台串行口径全程沿袭
> 本轮改动面：产品端 ezr（模型/对话框/键路由/鼠标/渲染/滚动条/引擎/持久化 25 文件）+ 测试新增 18 项与既有测试面同步；ezr-demo 零改动（镜像已在 specifier 轮交付）

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 + BT 引擎 + TUI）。需求权威 = `mission.md`（v1.72）+ `mission/phase-01.md`（v1.60）+ `mission/phase-02.md`（v1.27）+ `mission/phase-05.md`（v1.6）；**ezr 不做旧版本兼容（操作者钦定沿袭）**。
- FR-01-120（Cookies 多行输入盒 + 请求头携带）三层已闭环：mission 落账（specifier 轮）→ 规格 features/01-add-task v1.52（场景 22/23）、03-modify-task v1.40（场景 11）、01-download-engine v1.66（场景 17）→ **产品端实现（本轮）**，QA 套件 QA-01-22/23、QA-MT-11、QA-DE-17 供 QA 轮执行。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| （历轮至 specifier Cookies 轮） | 规格三层 + 产品端实现 + 五轮 bug 修复 + 测试基建迁移 + 变异加固 + runner 交付 + ⑱⑨ 收口 + v1.70 UI 修订三层交付 + 两轮改判落账 + fixture 共享化 + CRAP/CPD 收敛 + mission/规格/QA/ezr-demo Cookies 轮交付 | 已交付（历轮 handoff 归档） | 全量 2591P/0F + clippy 0 + arch_check 20 规则全绿 + demo 101P/0F + PTY verify_v172 18 项全过（交接基线口径） |
| **coder（本轮，20261209 Cookies 产品面轮）** | 产品端 FR-01-120 全量：Task.cookies/注册表持久化 + Dialog.cookies/编辑模型/九处锚点顺延 + 键路由（ALT+ENTER/Enter/方向/Home-End/退格/删除/粘贴）+ 鼠标（滚轮/滚动条/点击定位）+ 渲染（74×18/74×16 + Cookies 盒 + 按钮 8/9/10、6/7）+ 滚动条 min_len 5 放行 + 引擎 Cookie 头（TaskSpec→Hub→identity_get 单点，探测+分段+重试/改道重请求全覆盖）+ 单测 18 项新增 + 既有测试面同步 | 已交付 | 全量 **2621P/0F** + clippy --all-targets 0 警告 + fmt clean + arch_check 全部通过（回填白名单扩 dlg_cookies_sb） |

### 遗留受限项（当前有效）
- **本轮无新增遗留**。沿袭登记（非待办）：ezr-proxy handle_socks5 写误臂 4 行（cov 地板 0.962，无行为风险）；④ 单流降级路径不感知代理热切、⑰ HT-10 稀疏 S 口径不变。
- 5 行 Cookies 盒滚动条为「展示 + 滚轮」面（箭头/轨道/拖拽命中在 track_len<2 时静默）——demo 镜像同款语义（D112「一处放行」口径），非损坏；详见 notes/architecture.md 20261209 条目。
- 产品 BT 对话框代理下拉 Tab 锚点（AddBt→7、ModifyBt→5）保持产品既有值不动（demo 为 8/6，属 demo/产品既有差异，本轮范围外未触碰）。
- 已销项归档见历轮 handoff。本轮无 blocked 事项。

### 实现定义值登记（累计覆盖为最新全量）
- **D111–D117（specifier Cookies 轮登记，否决窗口开放）**：D111 字段末位与几何（添加 74×18 焦点 7 按钮 8/9/10、修改 74×16 焦点 5 按钮 6/7）；D112 盒形态（圆角边框 + 标题 ` Cookies ` + 可视 3 行 + wrap + 仅垂直滚动条按需出现，滚动条 5 行箭头紧凑形态）；D113 键位（ALT+ENTER 换行/Enter 确认/↑↓←→ 跨行/Home-End/粘贴分行/行上限 64 toast/单行 300）；D114 值语义（trim 去空行 "; " 连接单串；非空 → 全部 HTTP 请求携带 `Cookie: <值>`；空 → 不发头；清空确认 = 清除）；D115 持久化（注册表键 `cookies`，serde default 空串）；D116 CLI 不加参数；D117 demo 镜像面。
- 本轮按「设计合理性自主决策」授权落地的两个微口径（均镜像 demo 已验证语义，可回退）：①代理下拉 Tab 跳转目标 = Cookies（添加 7/修改 5，值沿用原锚点号、语义随字段位顺延——demo 同款）；②引擎请求面 cookie 头装配单点 identity_get（空串不加头，探测/分段/重试/改道重请求全覆盖）。如操作者对任一项有异议：begin `six-pack/specifier` 改判。
- D109/D108/D110/D95–D107 沿袭有效。

## 二、当前产出情况

### 本会话产物清单（20261209 Cookies 产品面轮，均在 project/ezr/）
1. **模型层**：`src/model/task.rs`（Task.cookies 字段 + new_queued 空串初始化）；`src/model/registry.rs`（TaskSnapshot.cookies 键 `cookies` + serde default + 双向 From + 往返单测）。
2. **对话框层**：`src/app/mod.rs`（Dialog.cookies + App.dlg_cookies_sb/dlg_cookies_area 回填字段）；`src/app/bt_tree.rs`（Dialog::cookies_focus：添加 7/修改 5）；`src/app/dialogs.rs`（cookies_joined/cookies_buf + 激活按钮 8/9/10、6/7 + 确认落库/清除 + 修改框预填）。
3. **键路由**：`src/app/dialog_keys/mod.rs`（nfocus 11/8 + 方向键/Home/End/Delete cookies 分支 + ALT+ENTER 换行 + 行满 64 toast + 字符路由 focus 7/5）；`src/app/dialog_keys/routing.rs`（focus_field cookies 光标锚定 + text_backspace cookies 臂）；`src/app/paste.rs`（Cookies 盒粘贴多行分行直通）。
4. **鼠标**：`src/app/mouse.rs`（Cookies 盒滚轮滚动 + 滚动条按压入列 + 点击定位 click_at）；`src/app/scrollbar.rs`（SbKey::DlgCookies 全套 bar/max/scroll/set）。
5. **渲染层**：`src/ui/dialog.rs`（74×18/74×16 + Cookies 盒 draw_multi_line_input 装配 + 按钮 8/9/10、6/7 + 热区/光标/滚动条几何回填 + min_h 16/14）；`src/scrollbar.rs`（垂直 min_len 6→5 一处放行）。
6. **引擎层**：`src/engine/supervisor/mod.rs`（TaskSpec.cookies）；`src/app/engine/mod.rs`（make_spec 透传）；`src/engine/supervisor/download.rs`（Hub.cookies）；`download/headers.rs`（identity_get 三参化，空串不加 Cookie 头）；`download/flow.rs`（probe_once 三调用点透传）；`download/worker.rs`（分段请求带 Cookie）。
7. **测试**：新增 18 项（registry 往返 1 + 对话框流/键位/行限/导航/下拉 Tab 8 + 粘贴 1 + 几何渲染 3 + 滚动条 min_len 2 + 引擎 e2e 3，含记录式 stub 服务器全请求 Cookie 头断言与空值不发头臂）；既有测试同步（v115 几何基线平移、按钮索引夹具、proptest 消费矩阵、下拉导航断言）。
8. **架构检查**：`scripts/arch_check.sh` 规则 14 回填白名单扩 dlg_cookies_sb（注释即裁决记录，扩列前 FAIL 即阳性对照）。
9. **经验沉淀**：`notes/architecture.md`（请求级任务头单点装配模式 + 5 行滚动条语义）、`notes/testing.md`（加字段轮测试面五处同步清单 + headless 几何发布）、`notes/environment.md`（rustc 1.102 移除 fuse-ld 的替代桥接）+ INDEX.md 同步。

### 验证证据（交接四要素①：本地验证命令清单，按序，cwd = project/ezr，前台串行）
| 序 | 验证项 | 结果 | 命令 |
|---|---|---|---|
| 1 | 产品端全量单测（bin） | **1489P/0F**（基线 1471 + 新增 18） | `RUSTUP_TOOLCHAIN=nightly-2026-12-07 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 cargo test --bin ezr` |
| 2 | 集成 hardening_g_live | **1057P/0F**（基线 1045 + 同源新增 12：dialogs 8 + paste 1 + registry 1 + scrollbar 2） | `cargo test --test hardening_g_live`（环境变量同上） |
| 3 | 集成 hardening_g_main / g_proxy | 2P/0F、1P/0F | `cargo test --test hardening_g_main`、`--test hardening_g_proxy` |
| 4 | 其余 bin（fixture/proxy/mktorrent） | 42P、21P、9P 全 0F | `cargo test --bin ezr-fixture` 等 |
| 5 | clippy 全目标 | 0 警告 | `cargo clippy --all-targets` |
| 6 | fmt | clean | `cargo fmt --check` |
| 7 | 架构边界 | 全部通过 | `bash scripts/arch_check.sh` |

### 对账口径
- 全量 **2621P/0F = 1489 + 1057 + 2 + 1 + 42 + 21 + 9**，与交接基线 2591P 相比 **+30**（bin +18 = 本轮新增 18 项；g_live +12 = 同源测试模块经 include 复跑，逐项复算自洽）。
- 基线复算（开工前实测）：bin 1471 + live 1045 + main 2 + proxy 1 + fixture 42 + proxy-bin 21 + mktorrent 9 = 2591P/0F，与 specifier 轮交接口径一致。
- 磁盘处置：产品端 target（dev 口径）保留在 project/ezr/target 供 QA 轮复用；complete 自动清理口径照常（target/ 在自动清理清单）。

### 待办与待批（未决项）
- 无阻塞待办。本轮两个微口径（代理下拉 Tab 跳 Cookies、引擎头装配单点）为「自主决策授权」下镜像 demo 的可回退登记（否决窗口开放，沿 D111–D117 先例）；产品端 Cookies 全量已落地，无未开始面。

### 移交建议
- **下一节点 = `six-pack/cleaner`**（默认链 specifier→coder→cleaner→architect→QA）：行为保持清理、覆盖率/CRAP/DRY 度量与变异点扫描。入口建议 = 先读 notes/testing.md「加字段轮测试面五处同步清单」与 notes/environment.md 20261209 条目（fuse-ld 替代桥接 + 分块跑测试口径），再复核本轮 25 文件改动面。
- QA 轮执行 QA-01-22/23、QA-MT-11、QA-DE-17：QA-DE-17 请求面断言由 qa/01-download-engine QA-DE-17 fixture 承担（coder 单测以记录式 stub 覆盖「全请求携带 + 空值不发头」，多连接分段面留给 QA 门控 fixture）。
- 如操作者对 D111–D117 或本轮两个微口径任一项有异议：直接 begin `six-pack/specifier` 按裁决改判。
