# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/cleaner（20261230 质量收敛第四轮 r4）✓**
> 路径：specifier → coder 四轮 → cleaner → architect → hardender 20261224..26-2 ✓ → hardender 20261227（中断保存）→ hardender 20261228 → hardender 20261228-2 ✓ → QA 20261228 ✓ → specifier 20261229 ✓ → coder 20261229 ✓ → specifier 20261229-2..4 ✓ → QA 20261229 ✓（收口轮）→ cleaner 20261230 ✓（第一轮）→ cleaner 20261230-r2 ✓（第二轮）→ cleaner 20261230-r3 ✓（第三轮）→ **本轮 cleaner 20261230-r4 ✓（质量收敛第四轮：测试函数 comp 点 10 条全灭 + 产品源纯克隆对 2 组 BtFieldCtx 回收）**
> 会话：six-pack-cleaner-20261230-r4（上游交接 = cleaner 20261230-r3 handoff 移交建议「克隆对 2 组回收 + 测试函数 comp 清理」+ 操作者 chat 指令「执行 six-pack/cleaner、解决遗留问题」）
> 环境：仓库落位 /home/z/swarm-ezr2（GitHub HEAD f957507「cleaner:update r3」，直接 clone 到落位路径自持；notes/environment.md 断言几何路径）。本轮按 notes/environment.md 协议重建环境：TUNA rustup-init 直链（1.29.4）+ rsproxy dated dist 2026-12-20（实测 2.4MB/s）+ 钉版 nightly-2026-12-20（rustc 1.103.0-nightly 1e69bab43 逐字锚定，rustfmt/clippy/llvm-tools 全在位）+ ~/.cargo/config.toml（rsproxy sparse + [build] rustflags 紧凑形 lld 桥 -Zunstable-options -Clinker-features=+lld）+ rust-lld 桥（~/.local/bin/ld.lld）+ .tools/pmd-bin-7.16.0（java21 直跑）+ cargo-mutants 27.1.0（~/.local/bin，cargo 子命令形态调用）。顺序前台执行、全程不并发不后台。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 + BT 引擎 + TUI + libtorrent crate 协议核心）。需求权威 = `mission.md` + `mission/phase-01..05.md`；ezr 不做旧版本兼容。
- ezr-demo：仓内演示原型（永久豁免六包各角色）。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| 历轮至 QA 20261229 | 规格三层 + 产品全量实现 + 修复族 + 测试 + 27 套件全量回归总账（P=325 F=0 S=5）+ CRAP/DRY 工具账 + spec 三层同步收口 | 已交付（归档沿袭） | 单测 1512 恒等；fmt/clippy 0/0 |
| cleaner 20261230（第一轮） | 行为保持重构 12 产品源文件：DRY 产品源克隆 5 组全灭 + CRAP comp>6 主体拆分 + 三工具复算正本 | 已交付（归档沿袭） | 全量 3287P/0F；ACTIONABLE 63→47、产品源克隆 5→0 |
| cleaner 20261230-r2（第二轮） | 行为保持重构 14 产品源文件（渲染簇全拆 + 引擎面部分拆分 + DRY 收口） | 已交付（归档沿袭） | 全量 3287P/0F；ACTIONABLE_COUNT 47→34、REG+comp≥7 79→69、行覆盖 97.1%、产品源克隆对登记口径 0（r3 对账更正为 2 组沿袭） |
| cleaner 20261230-r3（第三轮） | 行为保持重构 31 个产品源文件（+1617/−927）：REG(cov=1) 满 comp 项拆分 + 残余 ACTIONABLE 渲染/交互与引擎面收口 + 两波 helper 化 + 三工具复算正本 | 已交付（归档沿袭） | 全量 3287P/0F；ACTIONABLE_COUNT 34→11、REG 35→5、REG+comp≥7 口径 69→16；行覆盖 97.1%；四元组集合差 added=0/removed=0（对登记口径） |
| **cleaner 20261230-r4（本轮，质量收敛第四轮）** | **行为保持重构 4 个源文件**（src/ui/bt_dialog.rs、src/engine/supervisor/mod.rs、src/engine/supervisor/download.rs、src/app/dialog_keys/mod.rs，测试侧为主）：①**产品源纯克隆对 2 组回收**——ui/bt_dialog.rs 提取 BtFieldCtx 生命周期上下文结构体（inner 几何字段 + row_rect() 方法 + 共享参数尾/字段矩形与字段窗口切片收编），bt_add_fields/bt_common_rows/bt_modify_fields 参数链 17/15/16 参收敛为 6/5/5 参，`#[allow(too_many_arguments)]` 随之删除；②**测试函数 comp 点 10 条全灭**——supervisor/mod.rs 8 条（mock_range_parts→mock_range_span、pause_folds→pause_wait_until_paused/pause_wait_resume_done、half_probe_then_503→half_probe_serve_first、persistent_drop→escalate_wait_resume_done、socks5_handle_conn→greet/read_cred/auth_reply/target_host/read_target 五阶段化、reconfigure_dead_proxy→deadpx_observe_stall_window、gapk_refused_cap→gapk_wait_single_conn、gapk_worker_exit→GapkRecovProbe 结构体+check_recovered/check_err_recovery/maybe_downgrade/maybe_reup/on_progress）+ download.rs wk_seq_server→wk_seq_stream 体写 helper（half/paced/burstcrawl/default 四臂收编）+ dialog_keys:617→type_into_limit；拆 helper 不拆用例、单测 1512 恒等；③三工具复算正本 + notes/testing.md r4 锚六条 + 本 handoff 重写 | 已交付 | 全量测试 3287P/0F 零回归（单测 1512×2 恒等锚 381.39s/382.18s + fixture 46 + mktorrent 6 + proxy 26 + g_main 2 + g_proxy 4 + g_live 1068 + libtorrent 623）；fmt/clippy 0/0；arch_check 全过；ACTIONABLE_COUNT 11→2、REG 5→4、REG+comp≥7 口径 16→6；行覆盖 97.2%（42286/43520）；产品源纯克隆对 2→0 |

### 遗留受限项（当前有效）
- **沿袭登记（环境边界类，QA 轮口径延续）**：main.rs/nat.rs/sentinel.rs/evt.rs/engine/mod.rs:528/tick.rs:33 低 cov 低 comp（comp≤6）项属「不适合测试环境的模块」边界形态，非回归。沙箱类 S 项（QA-PL-02-LOCALNET/QA-HT-10/QA-AB-07/QA-AL-07/QA-MG-07）沿袭。
- **worker receive 分发核 2 段（ACTIONABLE_COUNT 仅余项）**（worker.rs:590 comp14、510 comp13）：receive 的 select×2（gate/halt）+ 分块结果 match + 终态簿记的分支数本征；r3 已提取六 helper，残余为「分发核心 comp=分支数」类，登记口径而非硬凑。继续拆需 13 参数级 helper（clippy too_many_arguments + 取消/finish 语义风险），**裁决归 architect**（可与其 request_end comp=95 拆分方案一并评估模块边界方案）。
- **REG(cov=1) 登记口径 4 条**（multiline.rs:22 comp22、dialog_keys:360 comp14 为 FN 合并伪象跨轮恒等；model/config.rs:730 try_from_toml comp7 为 key! 宏表驱动、? 密度本征；app/mod.rs:639 overlay_open comp8 为七浮层 OR 链 comp=浮层计数）——均属「comp=分支数」本征形态，维持登记（dialog_keys:617 本轮已收口，REG 5→4）。
- **测试区残余 comp≤6 项**（登记口径，非 ACTIONABLE_COUNT）：supervisor/mod.rs:2317（socks5_read_cred comp5 cov0.5）、2742/2907（本轮新 helper 与既有测试 comp6）等——comp≤6 即达 SKILL 门槛，沿袭不动。
- **变异点 >100 的 13 文件**（mouse 265/textfield 257/app-bt_dialog 238/**ui-bt_dialog 197（本轮 224→197，BtFieldCtx 回收 −27）**/popups 168/download 156/dialogs 154/tick 141/planner 140/dialog_keys 138/worker 129/writer 109/cmd 104，本轮 4 改动文件 508 点，interim/cleaner-20261230-r4/mutants-points.txt）：千行级/多职责交互文件，按 packs/_common/notes/rust.md「每文件变异点数与行数近似线性」既定口径登记——模块边界拆分依赖 architect 裁决、验证依赖 e2e 套件，拆分收益在 hardender 兑现。
- **DRY 残余组 111**（无产品源纯克隆对）：测试区 mock-server spawn 闭包/range-parse 同源组沿袭 + 1 组 5L/77t 键级新增（supervisor/mod.rs 测试流式写循环与产品链式调用窗 token 密度同形惯用式，非语义克隆）——登记不硬凑。
- **环境面**：bb/APS 未装（本轮零 .feature 改动无 APS 需求）；沙箱回收后按 notes/environment.md 重建（本轮已完整重建验证：TUNA rustup-init + rsproxy dated dist 路线实测可用；rsproxy 本轮 rustup-init 404，TUNA 直链可用）。
- **request_end（comp=95）拆分方案裁决仍归 architect**（沿袭）。

### 实现定义值登记
- 三判据阈值维持 D67；leech_ban_minutes 默认 60；allowed fast k=10 沿袭。
- 本轮零新增实现定义值（纯行为保持重构：产品语义、配置口径、消息文案、几何断言零改动，全部改动为函数拆分、参数链收敛与谓词提取；ui/list.rs 白名单字面保持逐字不变，arch_check 规则 14 全过）。

## 二、当前产出情况

### 本会话产物清单
- `project/ezr/src/` 4 文件行为保持重构（src/ui/bt_dialog.rs +78/−184、src/engine/supervisor/mod.rs +287/−189、src/engine/supervisor/download.rs +27/−50、src/app/dialog_keys/mod.rs +12/−19；git 跟踪面 M 5 文件含 scripts/filter_lcov.py +2/−0 前缀增补，无新增/删除源文件）。
- `project/ezr/scripts/filter_lcov.py`：keep_prefixes 增补 `/home/z/swarm-ezr2/...` 双前缀（仓库落位自适应；`/home/z/my-project/...` 旧前缀保留，跨落位可用）。
- `project/interim/cleaner-20261230-r4/`：`crap-report-bin.txt`（CRAP 复算正本，bin 单目标口径：行覆盖 97.2% = 42286/43520、REG=4、ACTIONABLE_COUNT=2）、`cpd-src-only.txt`（PMD 7.16.0 src-only 复算正本，111 组）、`mutants-points.txt`（cargo-mutants 27.1.0 scan，4 改动文件 508 点）。
- `project/notes/testing.md`：r4 锚六条（crap_calc argv 契约、llvm-cov 23 format 旗标、bin 单目标 SF 面 = ezr/src 唯一、测试函数 comp 拆分三型、BtFieldCtx 型参数链回收、CPD 键级位移对）；INDEX.md 零变更（testing.md 已索引）。
- 本 handoff 重写。features/、qa/、mission/、runners/、harness/ 全部零改动。

### 验证证据
| 验证项 | 结果 | 命令（cwd=/home/z/swarm-ezr2/project/ezr） |
|---|---|---|
| rustfmt / clippy | 0 / 0 警告 | `cargo fmt --check` + `cargo clippy --all-targets`（nightly-2026-12-20 钉版 env） |
| 全量测试（零回归） | **3287P / 0F**：单测 1512（恒等 QA 锚 381.39s，终树复跑；--bins 内复跑 1512 恒等）+ fixture 46 + mktorrent 6 + proxy 26 + g_main 2 + g_proxy 4 + g_live 1068（249.11s）+ libtorrent 623（605+18） | 分块前台：`cargo test --bin ezr`（381.39s）→ `cargo test --bins` → `cargo test --test hardening_g_main --test hardening_g_proxy` → `cargo test --test hardening_g_live` → `cargo test -p libtorrent` |
| 定向回归（重构面） | bt_dialog 74 + supervisor/dialog_keys 23 + wk 28 全绿 | `cargo test --bin ezr -- bt_dialog` / `-- pause_folds persistent_drop gapk reconfigure insert_limit_canonicalizes socks5` / `-- wk` |
| 架构边界 | 全部规则通过（含规则 14 渲染回填白名单逐字字面） | `bash project/ezr/scripts/arch_check.sh` |
| CRAP（受限近似口径，crap_calc.py bug27 既定口径） | 行覆盖 97.2%（42286/43520）；CRAP>6 = 57 条（REG=4 + [ACTIONABLE]=53，其中 comp≥7 且 cov<1 仅 2）；ACTIONABLE_COUNT（comp≥7 且 cov<1）**11→2**（−9：10 条测试函数全灭，余 worker receive 分发核 2 段）；REG+comp≥7 跨轮口径 **16→6**（−10）；REG **5→4**（dialog_keys:617 收口）；r3 高 comp 锚全灭：socks5_handle_conn 17、gapk_worker_exit 18、pause_folds 9、persistent_drop 7、reconfigure_dead_proxy 7、gapk_refused_cap 8、mock_range_parts 7、half_probe_then_503 7、wk_seq fixture 12、insert_limit_canonicalizes 7；新 helper 全部 comp≤6 | 插桩构建（RUSTFLAGS=-Cinstrument-coverage + line-tables-only，CARGO_TARGET_DIR=.work/cov-target 隔离）→ 直跑二进制（1512 全绿 447.47s）→ llvm-profdata merge → llvm-cov export --format=lcov → filter_lcov.py → 二次剥离 libtorrent/src 记录（bin 单目标口径 = ezr/src 唯一，r3 正本同）→ `crap_calc.py <lcov> <src_root>`；正本 = interim/cleaner-20261230-r4/crap-report-bin.txt |
| DRY（PMD 7.16.0 CPD） | 总组 114→111；**产品源纯克隆对 2→0**（目标 2 组 14L/74t 与 13L/72t 消失）；四元组 (行数,tokens,文件集) 集合差 added=4/removed=7——其中 3 对为同源键级位移对（14L/114t↔12L/106t、14L/111t↔9L/82t、9L/83t↔10L/84t，重构重排所致不计净增）；真消失 4 组（目标 2 组 + download.rs half/paced 流臂 12L/102t wk_seq_stream 收编 + 5L/78t 位移后低于阈值）；真新增 1 组 5L/77t（测试流式写循环与产品链式调用窗同形惯用式，登记） | `.tools/pmd-bin-7.16.0/bin/pmd cpd --dir project/ezr/src --language rust --minimum-tokens 70`（exit 4 = 有克隆属正常）；正本 = interim/cleaner-20261230-r4/cpd-src-only.txt |
| 变异点扫描（scan/count，零变异运行） | 4 改动文件 508 点：ui/bt_dialog.rs **197（r3 224→197）**、download.rs 156（=r3）、dialog_keys/mod.rs 138（=r3）、supervisor/mod.rs 17（产品区，非 >100 名单）；>100 十三文件按既定口径登记移交 | `cargo mutants --list --file <4 文件旗标>`（cargo-mutants 27.1.0） |
| 工作区整洁 | git 跟踪面仅 M 5 文件（4 源 + filter_lcov.py）+ interim 增改；profraw 残留清零、cov-target 已删 | `git status --short` + `find project -name "*.profraw"` 零命中 |

### 对账口径
- CRAP：跨轮可比口径「REG + comp≥7」16→6（REG 5→4：multiline:22/dialog_keys:360 FN 伪象恒等 + config.rs:730/app/mod.rs:639 本征形态；ACTIONABLE 11→2：10 条测试函数本轮全灭 + worker receive 分发核 2 段登记）。comp≤6 低 cov 项（环境边界 + 测试区残余）沿袭不动（标签 [ACTIONABLE] 但不在 ACTIONABLE_COUNT 口径内）。
- 行覆盖：97.1%→97.2%（本轮；DA 行数 43601→43520，测试区 helper 化净收行 + bt_dialog 参数链收敛的行位移）。
- DRY：总组 114→111、产品源纯克隆对对账收口为 0（r2「0」→r3「2 组沿袭」→r4 实拆归零，口径闭环）；added=4/removed=7 中 3 对键级位移对不计净增（判别法 = 键差配对回看块内容，notes/testing.md r4 锚）。
- 变异点：本轮 4 文件 scan（r3 为 31 文件 3307 点，文件集不同不可直比；同文件可直比面：download 156/138 恒等、ui-bt_dialog 224→197）。
- 测试计数恒等：1512 单测锚恒等（独立跑 381.39s + --bins 复跑 382.18s 双证）；全量分项和 = 3287 自洽（1512+46+6+26+2+4+1068+623）。
- 落位与脚本口径：本轮仓库落位 /home/z/swarm-ezr2（notes/environment.md 断言几何路径），filter_lcov.py 增补当期前缀属度量口径适配（正本报告内文件路径为 src/ 相对形态，crap_calc rel 替换与当期落位对齐）。

### 待办与待批
- 本轮无新增待办与待批（上游移交输入——测试函数 comp 10 条 + 产品源纯克隆对 2 组——已全量处置收口，无阻塞、无未决澄清）。
- 合并吸收决策项（供后续按需吸收，非阻塞）：①worker receive 分发核 2 段 + request_end comp=95 拆分方案 + 变异点 >100 十三文件模块边界，裁决归 architect；②DRY 残余 111 组（测试区同源组 + 1 组 5L/77t 惯用式）为登记口径，无需动作。

### 移交建议
- six-pack 主链已走完（QA 20261229 收口），本轮为质量收敛第四轮追加轮。若操作者继续：`bin/swarm begin six-pack/architect`（request_end comp=95 + receive 分发核 2 段 + 十三文件模块边界三项裁决一次收口，产出合并建议供 cleaner/hardender 兑现）；或 `bin/swarm begin six-pack/cleaner`（第五轮收敛：余量仅登记口径项，建议先空转核对再决定）；若新需求迭代：`bin/swarm begin six-pack/specifier`。是否续跑由操作者显式决定（宪法「不自动流转」）。
