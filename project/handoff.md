# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/architect（20261208 收敛裁决轮）——已完成**
> 路径：specifier ✓ → coder ✓ → … → specifier（v1.70 UI 修订轮）✓ → coder（树进度列 bug 修复轮）✓ → coder（目录行选中集聚合轮）✓ → cleaner（基线复查轮）✓ → specifier（两轮改判落账轮）✓ → **architect（本轮）** ✓
> 会话：six-pack-architect-20261208-crap-cpd-convergence（上游交接 = handoff.md 历史总账 + 操作者 chat 指令「执行 six-pack/architect；ezr 不需要兼容旧的版本；根据设计合理性自主决策，不应有待办和遗留」；任务定性 = handoff 移交口径「⑦ CRAP 收敛优先级裁决 + bt_dialog 变异点模块边界评估 + fixture 共享化专项 + CPD 存量处置」四项沿袭登记销项）
> 环境：**RUSTUP_TOOLCHAIN=nightly-2026-12-07**（1.102.0-nightly d25cb0721，与交接基线同 train 同 commit；rustup 经 USTC rust-static 镜像重装——本沙箱实测 11MB/s 为最快，ld.lld 符号链接桥接 ~/.local/bin 重建）；cargo-llvm-cov 0.9.4 / cargo-mutants 27.1.0（rsproxy 源码安装）、PMD 7.29.0（.tools/pmd-bin-7.29.0，本轮 GitHub 直连 1.25MB/s 当期最快）+ java 21 在位；bb/APS 与 QA runner 依赖本轮未用（architect 无 APS/QA 职责）；cargo registry = rsproxy sparse；前台串行口径全程沿袭
> 本轮改动面：**产品端 ezr 零产品行为改动**（全部改动位于 `#[cfg(test)]` 测试区、`src/tests/` 与 `src/property_tests.rs`——测试基建 + 新增测试）；改动 = 共享夹具基建 1 文件 + 测试区夹具改造 5 文件 + 新增测试 3 文件；ezr-demo 零改动。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 + BT 引擎 + TUI）。需求权威 = `mission.md`（v1.71）+ `mission/phase-02.md`（v1.27）+ `mission/phase-01.md`（v1.59）+ `mission/phase-05.md`（v1.6）；**ezr 不做旧版本兼容（操作者钦定沿袭，本轮操作者指令重申）**。
- D109③⑤ 两轮改判（操作者 20261208 两条 bug 指令）已落账为权威口径（specifier 轮）：③树进度列文件行 = done piece ∩ 文件字节范围几何交集；⑤目录行 = 子树选中文件 size 合计（分母 0 → 100% 空臂，qBt recalculateProgress 口径）。D109 其余条款与 D110 沿袭有效。
- 本轮四项沿袭登记（specifier 轮移交）全部裁决落账销项：⑦ CRAP 收敛、bt_dialog 变异点模块边界、fixture 共享化专项、CPD 存量——均见下方裁决记录，无未决流转。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| （历轮至 specifier 两轮改判落账轮） | 规格三层 + 产品端实现 + 五轮 bug 修复 + 测试基建迁移 + 变异加固 + runner 交付 + ⑱⑨ 收口 + v1.70 UI 修订三层交付 + 树进度列真实 piece 分布轮 + 目录行选中集聚合轮 + 基线复查清理轮 + 两轮改判落账轮 | 已交付（历轮 handoff 归档） | 全量 2570P/0F + clippy 0 + demo 95P + PTY v166/v167/v168/v170 全过（交接基线口径） |
| **architect（本轮，20261208 收敛裁决轮）** | 四阶段架构评审（UI/核心分离、依赖方向、信息隐藏、局部代码质量——20 条 arch_check 规则全绿，零违规）+ fixture 共享化专项落地（5 族克隆消除）+ bt_dialog 模块边界裁决（维持不拆）+ CPD 处置落账（rust 244→239 / python 63 恒等）+ CRAP 收敛（mouse.rs:178 全收敛 REG；ezr-proxy:271 收敛至写误臂地板；trackpool/engine 臂维持登记）+ 属性测试 3 新增（D109③⑤ 几何守恒/乱序不变/前缀分母）+ 新增收敛测试 12（trackers_mouse 6 + socks5 6） | 已交付 | bins 1543P/0F + 集成 1048P/0F + clippy 0 + fmt clean + arch_check 20 规则全过 + 属性 92P/0F + demo 95P/0F + CPD/CRAP/变异点三度量复扫对账恒等 |

### 遗留受限项（当前有效）
- **ezr-proxy handle_socks5 写误臂 4 行（受限口径，非待办）**：cov 地板 0.962（CRAP 26.04）——loopback 无法确定性强制 write_all 失败（std `set_linger` 属 unstable `tcp_linger`）；全读臂 + 全决策臂已覆盖，剩余为纯防御臂，影响面 = CRAP 表保持 ACTIONABLE 标记（comp≥7 且 cov<1），无行为风险。
- **④ 单流降级路径不感知代理热切（沿袭登记）**：不变，实际影响面 ≈ 0。
- **⑰ HT-10 稀疏 S（沿袭登记）**：口径不变。
- 已销项归档：⑦ CRAP 存量（本轮 TOP4 全部裁决落账，ACTIONABLE 107→105）、bt_dialog 变异点 >100（本轮裁决维持不拆，hardender 消费面就绪口径）、fixture 共享化专项（本轮 5 族消除）、② CPD 存量（本轮 244→239 + python 63 恒等，裁决落账）、规格面口径漂移（specifier 轮销项）、ezr-demo 镜像同构（specifier 轮销项）、verify_v166 断言过期（specifier 轮销项）；历轮各项见归档包 handoff。本轮无 blocked 事项。

### 实现定义值登记（累计覆盖为最新全量）
- **D109（沿袭， specifier 轮落账）**：①添加对话框不渲染进度列；②列值 = 磁盘态（打开时快照）；③文件行 = 几何交集字节和（Σ = downloaded 同源对账）；④未选文件行恒 0；⑤目录行 = 选中集聚合（分母 0 → 100% 空臂，qBt 口径）；⑥progress 列宽 6 样式随尺寸列 DIM 族；⑦size 列仍显子树全部文件合计。产品端 `Dialog::bt_progress_map` + `Dialog::bt_dir_selected_size` + 快照 `Dialog.bt_prog_files` + `TreeRow.progress` 渲染；demo 端同构（specifier 轮）。**本轮属性测试新增三项不变量锁定：piece 交集几何守恒（Σ 文件行 = Σ piece 与选中并集交集）+ done 乱序/重复不变 + 目录前缀分母过滤与子树单调**。
- **D108（沿袭）**：LT 零速 dash 显示口径 = 显示层判定。
- **D110（沿袭）**：按钮命中映射以渲染 idx 为准。
- D95–D107 沿袭有效（操作者否决窗口开放）。

## 二、当前产出情况

### 本会话产物清单（20261208 收敛裁决轮）
1. **fixture 共享化专项（销项，5 族克隆消除）**：`src/tests/support.rs` 新增 torrent 夹具单源（`write_announce_list_torrent(dir, name, Option<&[(&str,u64)]>)` 双形态参数：None=单文件族 / Some=多文件族 + `TORRENT_FILES` 文件清单规格单源 + `parse_torrent_at`）；`src/app/bt_dialog.rs` 本地 `write_multi_torrent/parse_at` 改薄委托（44 调用点零扰动）+ 测试前置序落 5 件成组夹具（modify_selected / modify_selected_with_progress / seeded_modify_selected / open_add_dialog_only_b_selected / dialog_edit_toggle_sub_a）改写 8 个 D109 新测试；`src/app/engine/tick.rs`、`src/tests/mutation.rs`、`src/ui/bt_dialog.rs` 同族委托收编；`src/ui/mod.rs` Dialog 24 字段内联字面量改 `Dialog::blank()` 基 + 字段覆盖。
2. **CRAP 收敛测试（12 新增）**：`src/app/mouse.rs` 新增 `trackers_mouse_tests` mod（6 测试：滚轮步进饱和/X 闭锁拖拽/弹窗拖拽平移/滑块拖拽反解互逆/轨道整页翻页与头箭头步进/区外 no-op 与右键通配臂）；`src/bin/ezr-proxy.rs` 新增 socks5 收敛测试（6 测试：参数化全序截断臂/问候与子协商版本错静默断开/方法拒绝 0xFF/非 CONNECT 0x07/atyp 域名建隧 + IPv6 拒连 + 非法 atyp 0x08/认证后分段截断臂）。
3. **属性测试（3 新增）**：`src/property_tests.rs` 追加 D109③⑤ 三属性——`prop_bt_progress_map_piece_overlap_conservation`（Σ 文件行 = Σ piece 与选中并集交集 + 上界 + 未选恒 0）、`prop_bt_progress_map_done_order_and_dup_invariant`（乱序/重复 done 恒等）、`prop_bt_dir_selected_size_prefix_filter_and_monotone`（前缀过滤对账 + 子树单调 + 空子树 0 + 文件路径 0）。
4. **架构裁决落账（handoff + notes）**：bt_dialog 两文件变异点 >100 维持不拆（175/182，判据与 hardender 消费面口径）；CRAP TOP4 四分法裁决；CPD 存量处置落账；经验沉淀 `notes/testing.md`（+5 条）+ `notes/architecture.md`（+4 条）+ `notes/environment.md`（+2 条）+ `notes/INDEX.md` 三处同步。
5. **产品端 ezr：零产品行为改动**（2591P/0F 全量复现）；ezr-demo 零改动（95P 恒等）。

### 验证证据（交接四要素①：本地验证命令清单，按序，cwd = swarm 根或 crate 根，前台串行）
| 序 | 验证项 | 结果 | 命令 |
|---|---|---|---|
| 1 | 产品 bin 全量单测 | **1543P/0F** | `(cd project/ezr && RUSTUP_TOOLCHAIN=nightly-2026-12-07 cargo test --quiet --bins)` |
| 2 | 集成 g_live / g_main / g_proxy | 1045P / 2P / 1P（合计 **1048P/0F**） | `(cd project/ezr && cargo test --quiet --test hardening_g_live --test hardening_g_main --test hardening_g_proxy)` |
| 3 | 属性测试 | **92P/0F**（89 基线 + 3 新增） | `(cd project/ezr && cargo test --quiet --bins property_tests::)` |
| 4 | clippy 全目标 | 0 警告 | `(cd project/ezr && cargo clippy --quiet --all-targets)` |
| 5 | fmt | clean | `(cd project/ezr && cargo fmt --check)` |
| 6 | 自动化架构检查 | **20 条规则全过** | `(cd project/ezr && bash scripts/arch_check.sh)` |
| 7 | 变异点计数（裁决输入） | app/bt_dialog.rs=175、ui/bt_dialog.rs=182、app/mod.rs=69（与登记逐位恒等） | `(cd project/ezr && cargo mutants --list --file <三文件>)` |
| 8 | CPD rust | **239 组**（基线 244，净减 5 族、零新增） | `.tools/pmd-bin-7.29.0/bin/pmd cpd --dir src --language rust --minimum-tokens 70 --format csv` |
| 9 | CPD python | **63 组**（qa-runners 口径与登记恒等；harness vendored 4+1 不属产品面） | `pmd cpd --dir project --language python --minimum-tokens 70 --format csv` |
| 10 | CRAP 度量 | **ACTIONABLE 107→105**；mouse.rs:178 = 12.00 **REG(cov=1)**；ezr-proxy:271 = 26.04（cov 0.962） | `cargo llvm-cov --lcov --bins --quiet > <lcov>` + `python3 qa/runners/crap_calc.py <lcov> project/ezr` |
| 11 | ezr-demo | **95P/0F** + clippy 0 + fmt clean（零改动恒等） | `(cd ezr-demo && cargo test --quiet && cargo clippy --quiet --all-targets && cargo fmt --check)` |

### 对账口径
- **bins 1543 = 交接基线 1528 + 15 新增**（trackers_mouse 6 + socks5 6 + property 3）；**集成 1048 = 基线 1042 + 6**（trackers_mouse 6 同时计入 g_live 全树——testing.md 已知双计数联动口径）；总账 **2591 = 2570 + 21**，分项复算自洽；无跳过、无失败。
- **CRAP 全表 313→314**：+1 = 新增测试函数（comp≥7 全覆盖）进 REG 表；**ACTIONABLE 107→105** = −2 真实收敛（mouse.rs:178 转 REG、ezr-proxy:271 连同 main.rs:256 联动位次重排后净 −2），TOP4 其余两点维持登记（集成覆盖类）。
- **CPD rust 244→239**：净减 5 族 = torrent 夹具族 ×2（bt_dialog↔mutation tok70、bt_dialog↔ui/bt_dialog tok104）+ Dialog 字面量族（g_appcore↔ui/mod.rs tok90）+ bt_dialog 测试前置序族 ×2（tok132/tok118）；零新增（无行号归一化键逐一核对）。CPD python 63 恒等。
- 本轮改动面 = 测试基建/测试文件 9 个（support/bt_dialog/tick/mutation/ui-mod/ui-bt_dialog/mouse/ezr-proxy/property_tests）+ notes 3 + INDEX 1；产品行为面 0、demo 0。
- 磁盘处置：度量轮后 target（产品 4.7G + demo 956M）已 `cargo clean`（工程纪律，产物不含构建缓存）。

### 待办与待批（未决项）
- 无。移交 architect 轮的四项沿袭登记已全部裁决落账销项；两项受限口径（socks5 写误臂 cov 地板、trackpool/engine 臂集成覆盖类维持登记）为登记态而非待办，均附判据与影响面。

### 移交建议
- **完整链下一节点 = `six-pack/QA`**（specifier→coder→cleaner→architect→QA 默认链）；QA 以本 handoff 为上游交接做最终独立验证与完成通知。
- 若操作者需要变异加固（本轮已就绪 hardender 消费面：app/bt_dialog.rs=175、ui/bt_dialog.rs=182 单文件点数 <250，`cargo mutants --file` 可分块消费）→ 可选节点 `six-pack/hardender` 显式 begin（操作者 20261109 裁决：默认链不含）。
- 如续跑需求轮：`six-pack/specifier`（上游交接 = 本 handoff）。
