# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/cleaner（20261208 基线复查清理轮）——已完成**
> 路径：specifier ✓ → coder ✓ → … → specifier（v1.70 UI 修订轮）✓ → coder（v1.70 产品端实现轮）✓ → coder（树进度列 bug 修复轮）✓ → coder（目录行选中集聚合轮）✓ → **cleaner（本轮）** ✓
> 会话：six-pack-cleaner-20261208-baseline-recheck（上游交接 = handoff.md 历史总账 + 操作者 chat 指令「执行 six-pack/cleaner；ezr 不需要兼容旧的版本」；任务定性 = handoff 移交口径「CPD/CRAP 基线复查轮」）
> 环境：**RUSTUP_TOOLCHAIN=nightly-2026-12-07**（1.102.0-nightly d25cb0721，与交接基线 1.102.0 同 train；当日 nightly 清单已切 1.103.0 train，经环境变量钉定，rust-toolchain.toml 未动——环境注入方式同步 notes/environment.md）；度量三件套 cargo-llvm-cov 0.9.1 / cargo-mutants 27.1.0（~/.local/bin，cargo 子命令形态）+ PMD CPD 7.29.0（.tools/pmd-bin-7.29.0，java 21）；QA runner 依赖 pyte/wcwidth/libtorrent 2.1.3 在位；前台串行口径全程沿袭
> 本轮改动面：测试纯追加 +78 行（1 个空分母臂集成测试）+ 有证死分支删除 −3 行（产品行为保持）；其余为度量与复查。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 + BT 引擎 + TUI）。需求权威 = `mission.md`（v1.70）+ `mission/phase-05.md`（v1.6）+ `mission/phase-02.md`（v1.26）+ `mission/phase-01.md`（v1.59）；**ezr 不做旧版本兼容（操作者钦定沿袭，本轮操作者指令重申）**。
- 两轮改判累积（D109③⑤）：树进度列文件行 = done piece ∩ 文件字节范围几何交集（20261208 第一轮）；目录行 = 子树选中文件已下载合计 ÷ 子树选中文件 size 合计（未选文件剔出分子分母，分母 0 → 100% 空臂，qBittorrent recalculateProgress 口径，20261208 第二轮）。D109 其余条款（磁盘态/未选文件行恒 0/列形态/添加框无列）不变。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| （历轮至 coder 目录行选中集聚合轮） | 规格三层 + 产品端实现 + 五轮 bug 修复 + 测试基建迁移 + 变异加固 + runner 交付 + ⑱⑨ 收口 + v1.70 UI 修订三层交付 + 树进度列真实 piece 分布轮 + 目录行选中集聚合轮 | 已交付（历轮 handoff 归档） | 全量 2569P/0F（bin 1527 + 集成 1042）+ clippy 0 + QA-MB-14 P（47.8s）（上轮对账口径） |
| **cleaner（本轮，20261208 基线复查清理轮）** | 产品端 src/ui/bt_dialog.rs 死分支删除（全选/全不选按钮裁剪臂，−3 行，守卫算术证明不可达）+ 测试纯追加 modify_bt_dialog_dir_progress_empty_denominator_full（D109⑤ 空分母臂行为固化，+78 行）+ notes 2 文件追加/INDEX 头条同步 | 已交付 | 全量 **2570P/0F**（bin 1528 + 集成 1042）+ clippy 0 + fmt clean + release 零警告 + QA-MB-14 P（47.9s）+ 改动面 CRAP 全收敛 |

### 遗留受限项（当前有效）
- **② CPD 存量口径（本轮更新）**：rust **244 组**（stash 双扫归因：前轮树 241 + 本轮 +3 新测试 idiom 克隆）+ python **63 组**；交接登记基线「252/68」为更早轮口径（差值属历轮代码演化，非丢失）。产品克隆零新增；python 零新增。
- **⑦ CRAP 存量（本轮更新口径）**：CRAP>6 全表 **313** = ACTIONABLE（cov<1）159 + REG(cov=1) 47；其中 comp≥7 且 cov<1 的 107 点为测试不可收敛集。改动面已全收敛（bt_dir_selected_size ≤6、目录行接线函数组 comp=5/cov=1.0/CRAP=5）。存量热点 TOP：trackpool.rs:413（CRAP=187，cov=0.086）、mouse.rs:178（77.09，工具锚恒等）、ezr-proxy.rs:271（74.35）、bt/engine/mod.rs:281（70.07）——归 hardender/architect 轮收敛，本轮不触及（改动面外不顺手扩轮）。
- **变异点登记（本轮更新）**：scan 模式计数 app/bt_dialog.rs=**175**、ui/bt_dialog.rs=**182**（死分支删除 −3）、app/mod.rs=69；>100 的两文件为千行交互层存量（本轮产品改动仅 −3 行），模块边界裁决与拆分收益归 **architect**（rust.md §7：hardender 全量变异前先收模块边界）。
- **新增 3 组测试 idiom 克隆（本轮新增登记）**：新测试沿用既有集成测试 idiom（fixture 接线/断言形态）产生 3 组测试克隆；消除需改既有测试体，违反本轮「纯追加」纪律——归 fixture 共享化专项统一裁决。
- **④ 单流降级路径不感知代理热切（沿袭登记）**：不变，实际影响面 ≈ 0。
- **⑰ HT-10 稀疏 S（沿袭登记）**：口径不变。
- **verify_v166.py 断言过期（沿袭登记）**：5 项失败 = v1.67 轮后脚本仍断言旧形态；回归载体 = v167/v168/v170 + verify_ezr；重写与否归操作者裁量（S 级，不阻塞）。
- **规格面口径漂移（沿袭登记，两轮累积）**：features/08-modify-bt.feature 场景 14 与 qa/08-modify-bt-qa.md QA-MB-14 条目仍持 D109③⑤ 旧口径；ezr-demo 镜像同源灌满实现同样未含两轮改判——均待 specifier 轮按操作者两轮 bug 指令对齐（可执行 runner 已先行同步且复验通过）。
- 已销项归档：历轮各项（见归档包 handoff）；本轮无 blocked 事项。

### 实现定义值登记（累计覆盖为最新全量）
- **D109（沿袭，③⑤ 改判）**：①添加对话框不渲染进度列；②列值 = 磁盘态（打开时快照）；③文件行 = 几何交集字节和；④未选文件行恒 0；⑤目录行 = 选中集聚合（分母 0 → 100% 空臂，qBt 口径）；⑥progress 列宽 6 样式随尺寸列 DIM 族；⑦size 列仍显子树全部文件合计。产品端：`Dialog::bt_progress_map` + `Dialog::bt_dir_selected_size` + 快照 `Dialog.bt_prog_files` + `TreeRow.progress` 渲染。**本轮空分母臂（⑤「分母 0 → 100%」渲染层分支）已由新集成测试固化。**
- **D108（沿袭）**：LT 零速 dash 显示口径 = 显示层判定。
- **D110（沿袭）**：按钮命中映射以渲染 idx 为准。
- D95–D107 沿袭有效（操作者否决窗口开放）。

## 二、当前产出情况

### 本会话产物清单（20261208 基线复查清理轮）
1. **产品端（1 文件，−3 行）**：`src/ui/bt_dialog.rs` 删除全选/全不选按钮裁剪死分支 `if bx <= box_rect.x + 1 { continue; }`——不可达证明：`inner.width < 30` 早退守卫下 all_x = inner.x + inner.width − 18，裁剪条件要求 inner.width ≤ 21，矛盾（两按钮同证）；行为保持由全量回归背书。
2. **测试纯追加（1 文件，+78 行）**：`src/ui/bt_dialog.rs` tests 模块末尾新增 `modify_bt_dialog_dir_progress_empty_denominator_full`——D109⑤ 空分母臂（qBt tSize==0 → progress 1.0）行为固化：sub 目录仅含未选 b.bin → 目录行 100.0%（token 精确判别）、其唯一子文件 a.txt 行恒 0.0%、根 tor 行 = 选中集 4/7 = 57.1%；复用既有 write_multi_torrent fixture（零新 fixture 克隆）。
3. **经验沉淀**：`notes/testing.md` +5 条（TestBackend 百分比 token 精确判别、树序 dirs-first 判别法与 modify 框折叠重置、守卫合同死分支证明法、crap_calc 锚恒等与 ACTIONABLE 时序账、CPD stash 双扫归因）；`notes/environment.md` +3 条（nightly 浮动钉当日切 train 的环境钉定法、度量三件套重建时序、llvm-cov 0.9.1 插桩分段实测）；`notes/INDEX.md` 头条同步。
4. **QA runner / 规格面 / ezr-demo / mission：零改动**（coder 职责边界与沿袭移交项不变）。

### 验证证据（交接四要素①：本地验证命令清单，按序，cwd = swarm 根，前台串行）
| 序 | 验证项 | 结果 | 命令 |
|---|---|---|---|
| 1 | 产品 bin 单测 | 1462+42+9+15 = **1528P/0F** | `(cd project/ezr && cargo test --quiet --bins)` |
| 2 | 集成 g_live / g_main / g_proxy | 1039P / 2P / 1P（合计 1042P/0F） | `(cd project/ezr && cargo test --quiet --test hardening_g_live …_g_main …_g_proxy)` |
| 3 | clippy | 0 警告 | `(cd project/ezr && cargo clippy --quiet --all-targets)` |
| 4 | fmt | clean | `(cd project/ezr && cargo fmt && cargo fmt --check)` |
| 5 | release 构建 | 零警告 | `(cd project/ezr && CARGO_INCREMENTAL=0 cargo build --release --quiet)` |
| 6 | QA runner QA-MB-14 | P（47.9s） | `(cd project/qa/runners && QA_ONLY="QA-MB-14" python3 suite_modify_bt.py)` |
| 7 | 覆盖率（bins+3 集成插桩合并） | 行覆盖 95.2%（47766/50151） | `cargo llvm-cov --no-report --bins/--test …` + `--no-run --lcov` + `crap_calc.py <lcov> project/ezr` |
| 8 | CRAP（受限近似口径） | CRAP>6 全表 313；改动面全 ≤6 | 同上（crap_calc.py） |
| 9 | DRY（PMD CPD，-t 70） | rust 244 组 / python 63 组 | `.tools/pmd-bin-7.29.0/bin/pmd cpd --dir project/ezr/src --language rust --minimum-tokens 70 --format text`（python 同构 --language python --dir project/qa） |
| 10 | 变异点扫描（scan/count，不跑变异） | 175 / 182 / 69 | `(cd project/ezr && cargo mutants --list --file src/app/bt_dialog.rs --file src/ui/bt_dialog.rs --file src/app/mod.rs)` |

### 对账口径
- 全量 **2570P = bin 1528P**（上轮 1527P + 本轮 +1：空分母臂集成测试经 cfg(test) 收编主 bin）**+ 集成 1042P**（零改动沿袭）；无跳过。
- CRAP>6 全表 **313 = 上轮口径 314 − 1**（死分支删除使接线函数组 comp 6→5、cov→1.0、CRAP=5 收敛出表；其余存量不动）。
- 变异点 ui/bt_dialog.rs **182 = 上轮 185 − 3**（删除 if 比较的 replace == with != 等变异点）；app/bt_dialog.rs 175、app/mod.rs 69 沿袭。
- CPD rust **244 = 前轮树 241（git stash 前置态实测）+ 3（新测试 idiom 克隆）**；python 63（< 登记基线 68，零新增）；登记基线 252/68 为更早轮口径，差值属历轮演化。
- 工具口径锚恒等：crap_calc mouse.rs:178 = 77.09 与 QA 终验轮逐位一致；PMD CPD -t 70 口径与 rust.md 条款一致。
- 本轮改动面 = 1 源文件 −3 行 + 1 测试文件 +78 行 + notes 3 文件；runner 0 用例改动。

### 交接四要素②③④（沿袭口径重申）
- ② 会话运行时产物：`.work/` 下 plan.md 与本轮临时文件（complete 随会话清除）；复现命令见验证证据表。
- ③ QA runner 前台串行口径：套件间无并发、单套件内用例串行；本轮按点名单用例复跑。
- ④ 等价突变体清单沿袭不变（FILTERED 17 = equivalence-filter.json 单源承载；本轮改动为死分支删除 + 测试追加，无新 Gherkin Examples，APS 不适用本轮；语言变异归 hardender 轮）。

### 待办与待批（未决项）
- **规格面口径对齐（沿袭移交 specifier 轮，本轮零新增）**：features/08 场景 14 + qa/08 QA-MB-14 条目按操作者两轮 bug 指令改判落账（D109③⑤）+ phase-02 v1.27 注记登记。
- **ezr-demo 镜像同构（沿袭移交 specifier/demo 轮）**：含两轮改判 + 本轮死分支删除的同构评估（demo 同源按钮裁剪臂如存在同形态，一并按守卫算术复核）。
- **CRAP/CPD 存量收敛与模块边界（移交 architect/hardender 轮）**：⑦ 存量热点 TOP4、bt_dialog 两文件变异点 >100 的拆分收益评估、fixture 共享化专项（含本轮 3 组 idiom 克隆）。
- 沿袭登记项（非本轮新增）：verify_v166 过期断言重写与否归操作者裁量（S 级，不阻塞）；D 值否决窗口开放。

### 移交建议
- **下一步运行 `six-pack/architect`**（six-pack 角色链 cleaner 后即 architect）：模块边界裁决（bt_dialog 两文件变异点 >100 拆分评估）+ ⑦ 存量 CRAP 收敛优先级 + CPD 存量裁决；规格面/EZRDemo 对齐沿袭移交 specifier 轮。
- 如续跑需求轮：`six-pack/specifier`（上游交接 = 本 handoff）。
