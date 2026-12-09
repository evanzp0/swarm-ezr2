# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/specifier（20261209 Cookies 需求轮）——已完成**
> 路径：specifier ✓ → coder ✓ → … → specifier（v1.70 UI 修订轮）✓ → coder（树进度列 bug 修复轮）✓ → coder（目录行选中集聚合轮）✓ → cleaner（基线复查轮）✓ → specifier（两轮改判落账轮）✓ → architect（收敛裁决轮）✓ → **specifier（本轮）** ✓
> 会话：six-pack-specifier-20261209-cookies-multiline（上游交接 = handoff.md 历史总账 + 操作者 chat 指令「执行 six-pack/specifier, 增加需求：①添加和修改 http 下载任务窗口，增加一个 Cookies 的多行文本输入框，要有垂直滚动条，高度有三行。如果 Cookies 有值，则在下载的 http 请求的 header 中需要带上 Cookies；②根据上面的需求，修改下 ezr-demo」+「不要并发/后台执行」「根据设计合理性为原则，自主决策，不应有待办和遗留」）
> 任务定性 = 新增需求轮（FR-01-120）：HTTP 添加/修改对话框 Cookies 多行输入盒 + 请求头携带 + ezr-demo 同构（操作者显式指令，沿 v1.47–v1.70 demo 直改先例）
> 环境：**RUSTUP_TOOLCHAIN=nightly-2026-12-07**（1.102.0-nightly d25cb0721，与交接基线同 train 同 commit；rustup dist + cargo registry 全走 rsproxy——本沙箱实测 rustup-init 15.5MB/s 当期最快，工具链/桥接/镜像分工详见 notes/environment.md 20261209 条目）；bb 1.13.231 + APS（.tools/，mutator 等价扩展 patch 已 apply）；cargo-llvm-cov/cargo-mutants/PMD/java 本轮未用（specifier 无度量职责），coder/cleaner/architect 轮按 notes/environment.md 重建口径补装；前台串行口径全程沿袭
> 本轮改动面：mission 层（mission.md v1.72 + phase-01 v1.60/FR-01-120/D111–D117）+ 规格（01-add-task v1.52、03-modify-task v1.40、01-download-engine v1.66 各 +1~2 场景）+ QA 套件三份同步 + **ezr-demo 全量同构实现（源码 + docs + README + PTY/单测，见当前产出）**；产品端 ezr 零改动（实现归下一 coder 轮）

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 + BT 引擎 + TUI）。需求权威 = `mission.md`（v1.72）+ `mission/phase-01.md`（v1.60）+ `mission/phase-02.md`（v1.27）+ `mission/phase-05.md`（v1.6）；**ezr 不做旧版本兼容（操作者钦定沿袭，本轮操作者指令重申「不应有待办和遗留」）**。
- 本轮新增 FR-01-120（Cookies 多行输入盒 + 请求头携带）：mission 层落账 v1.72/v1.60 注记；D111–D117 七项微口径按「设计合理性自主决策」授权登记（否决窗口开放，均附判据与改动面）。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| （历轮至 architect 收敛裁决轮） | 规格三层 + 产品端实现 + 五轮 bug 修复 + 测试基建迁移 + 变异加固 + runner 交付 + ⑱⑨ 收口 + v1.70 UI 修订三层交付 + 两轮改判落账 + fixture 共享化 + CRAP/CPD 收敛 | 已交付（历轮 handoff 归档） | 全量 2591P/0F + clippy 0 + arch_check 20 规则全绿 + demo 95P（交接基线口径） |
| **specifier（本轮，20261209 Cookies 轮）** | mission 落账（v1.72/v1.60/FR-01-120/D111–D117）+ 规格 3 份修订（场景 22/23、11、17 新增 + 场景 01 尺寸注记）+ QA 套件 3 份同步（QA-01-22/23、QA-MT-11、QA-DE-17）+ **ezr-demo 同构实现**（model/dialog/dialogs/keys/scroll/mouse/ui 七文件 + scrollbar min_len 放行 + docs §6.1/§6.2 + README 变更记录 50 + verify_v172.py + ui_v172_tests 6 项）+ notes 沉淀 3 文件 | 已交付 | APS dry-check 三份 0 阻断（唯一 duplicate = 既有场景 05 有意重复臂，余为中文分词假阳性）；demo **101P/0F**（基线 95 + 6）+ clippy 0 + fmt clean；PTY verify_v172 **18 项全过**；回归 v170/v168/v167/v166 全过 |

### 遗留受限项（当前有效）
- **产品端 ezr Cookies 实现未开始（本轮范围外，移交 coder）**：FR-01-120 全部产品面（Task.cookies/Dialog.cookies/键路由/渲染/引擎 Cookie 头/注册表持久化/单测）待 coder 轮实现，规格与 demo 镜像已就绪。
- ezr-proxy handle_socks5 写误臂 4 行（沿袭登记，非待办）：cov 地板 0.962，无行为风险。
- ④ 单流降级路径不感知代理热切、⑰ HT-10 稀疏 S（沿袭登记）：口径不变。
- 已销项归档：⑦ CRAP 存量、bt_dialog 变异点裁决、fixture 共享化、② CPD 存量等（见归档包历轮 handoff）。本轮无 blocked 事项。

### 实现定义值登记（累计覆盖为最新全量）
- **D111–D117（本轮新增，FR-01-120 微口径，否决窗口开放）**：D111 字段末位与几何（添加 74×13→74×18 焦点 7 按钮 8/9/10、修改 74×11→74×16 焦点 5 按钮 6/7）；D112 盒形态（圆角边框 + 标题 ` Cookies ` + 可视 3 行 + wrap + 仅垂直滚动条按需出现；**滚动条 5 行箭头紧凑形态——通用滚动条垂直 min_len 6→5 一处放行**）；D113 键位（ALT+ENTER 换行/Enter 确认/↑↓←→ 跨行/Home-End/粘贴分行/行上限 64 toast `⚠ Cookies 最多 64 行`/单行 300）；D114 值语义（各行 trim 去空行 "; " 连接单串；非空 → 全部 HTTP 请求携带 `Cookie: <值>`；空 → 不发头；清空确认 = 清除）；D115 持久化（注册表键 `cookies`，serde default 空串）；D116 CLI 不加参数；D117 demo 镜像面（请求头携带不做演示镜像，产品端由 QA fixture 断言）。
- D109（沿袭）：①添加对话框不渲染进度列；②列值 = 磁盘态；③⑤两轮改判几何交集/选中集聚合口径。D108（LT 零速 dash）、D110（按钮命中映射以渲染 idx 为准）沿袭；D95–D107 沿袭有效（操作者否决窗口开放）。

## 二、当前产出情况

### 本会话产物清单（20261209 Cookies 轮）
1. **mission 落账**：`project/mission.md` v1.72 注记；`project/mission/phase-01.md` v1.60 注记 + FR-01-120 行 + D111–D117 七行。
2. **规格三层**：`features/01-add-task.feature` v1.52（场景清单 2 行 + v1.52 注 + 场景 01 尺寸注 + 场景 22「Cookies 多行输入盒形态与编辑」/23「Cookies 有值落库与留空臂」）；`features/03-modify-task.feature` v1.40（v1.40 注 + 场景 11「Cookies 预填、修改立即生效与清空清除」）；`features/01-download-engine.feature` v1.66（v1.66 注 + 场景 17「请求携带任务级 Cookie 头」——探测 + 分段 + 重试/改道重请求全请求面 + 留空臂）。
3. **QA 套件**：`qa/01-add-task-qa.md`（QA-01-22/23）、`qa/03-modify-task-qa.md`（QA-MT-11）、`qa/01-download-engine-qa.md`（QA-DE-17，v1.68）。
4. **ezr-demo 同构实现（操作者显式指令）**：`src/app/model.rs`（Task.cookies）+ `src/app/dialog.rs`（Dialog.cookies + cookies_focus + focus_field/退格路由）+ `src/app/dialogs.rs`（cookies_joined/cookies_buf、open_add/modify 预填、confirm 落库、九处焦点锚点顺延）+ `src/app/keys.rs`（nfocus 11/8、cookies_focused 分支、ALT+ENTER、paste 分行）+ `src/app/scroll.rs`（SbKey::DlgCookies）+ `src/app/mouse.rs`（滚轮/滚动条/点击定位）+ `src/app/mod.rs`（dlg_cookies_sb/area）+ `src/ui/dialogs.rs`（74×18/74×16 + Cookies 盒渲染 + 按钮 8/9/10、6/7）+ `src/scrollbar.rs`（垂直 min_len 6→5 放行）+ `src/ui/mod.rs`（几何断言更新 + ui_v172_tests 6 项）。
5. **demo 文档与验证**：docs 设计规范头部 v1.72 注 + §6.1/§6.2 重写；README 变更记录 50；`scripts/verify_v172.py`（18 项：A 几何 7 + B 编辑 5 + C 值语义 6）。

### 验证证据（交接四要素①：本地验证命令清单，按序，cwd = swarm 根或 ezr-demo，前台串行）
| 序 | 验证项 | 结果 | 命令 |
|---|---|---|---|
| 1 | APS 解析 + dry-check（三份修订 feature） | 0 阻断（findings 全假阳性人工复核） | `(cd .tools/Acceptance-Pipeline-Specification && bb gherkin-parser <abs feature> .work/tmp/<f>.json && bb gherkin-ir-dry-checker …)` |
| 2 | demo 全套单测 | **101P/0F**（基线 95 + 6 新增） | `(cd ezr-demo && RUSTUP_TOOLCHAIN=nightly-2026-12-07 cargo test)` |
| 3 | demo clippy 全目标 | 0 警告 | `(cd ezr-demo && cargo clippy --all-targets)` |
| 4 | demo fmt | clean | `(cd ezr-demo && cargo fmt --check)` |
| 5 | PTY verify_v172（Cookies 专项） | **18 项全过** | `python3 scripts/verify_v172.py` |
| 6 | PTY 回归 v170/v168/v167/v166 | 全部通过 | `python3 scripts/verify_v170.py` 等 4 份 |

### 对账口径
- demo 单测 **101 = 95 基线 + 6 新增**（ui_v172_tests：74×18/盒 3 行/空无滚动条、溢出滚动条出现、焦点 7 + ALT+ENTER 换行 + Enter 确认 + Tab 顺延、修改框预填/回写/清空、joined 语义与 buf 往返、添加确认落库）；PTY 18 = A 7 + B 5 + C 6，分项复算自洽。
- 规格 23 场景（01-add-task 21→23）、11 场景（03-modify-task 10→11）、17 场景（01-download-engine 16→17）；QA 套件行数同源（QA-01-23、QA-MT-11、QA-DE-17）。
- 磁盘处置：本轮 target（demo release+debug ~1.4G）保留供 QA 轮复用；产品端 target 未生成（ezr 零改动）。complete 自动清理口径照常。

### 待办与待批（未决项）
- 无阻塞待办。D111–D117 七项为「自主决策授权」下的可回退登记（操作者否决窗口开放，非待批闸门——沿 D74/D75 先例）；产品端 Cookies 实现 = coder 轮任务（移交建议，非待办）。

### 移交建议
- **下一节点 = `six-pack/coder`**（默认链 specifier→coder→cleaner→architect→QA）：实现 FR-01-120 产品面，入口建议 = 先读 handoff 历史总账 D111–D117 与 phase-01 v1.60 注记，再按「九处顺延锚点清单」（notes/architecture.md 20261209 条目）逐处接线；引擎 Cookie 头 = TaskSpec.cookies + Hub + identity_get 两调用点（探测 flow.rs + worker Range）；QA fixture 断言 = qa/01-download-engine QA-DE-17。
- coder 轮注意：产品 ui/dialog.rs 与 demo ui/dialogs.rs 同构（尺寸/盒渲染/按钮 idx）；产品 scrollbar.rs 需同款 min_len 放行（否则 5 行盒滚动条静默不渲染，notes/architecture.md 有根因）。
- 如操作者对 D111–D117 任一项有异议：直接 begin `six-pack/specifier` 按裁决改判。
