# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/cleaner（20261209 清理轮）——已完成**
> 路径：specifier ✓ → coder ✓ → … → coder（对话框滚动条状态机轮）✓ → **cleaner（本轮）** ✓
> 会话：six-pack-cleaner-20261209-cleanup（上游交接 = handoff.md 历史总账；操作者 chat 指令：执行 six-pack/cleaner、ezr 不需兼容旧版本、串行前台、自主决策无遗留）
> 任务定性 = 清理轮：对 coder 全部产出做行为不变清理 + 覆盖率提升 + CRAP/DRY 审查 + 变异点扫描；产品端 ezr 与 ezr-demo 双侧收口
> 环境：**RUSTUP_TOOLCHAIN=nightly-2026-12-07**（rustc 1.102.0-nightly d25cb0721，rsproxy 装机，与上游交接精确对齐）；度量三件套 = cargo-llvm-cov 0.9.1 + cargo-mutants 27.1.0（~/.local/bin）+ PMD CPD 7.29.0（.tools/，java 21）；前台串行口径沿袭

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 + BT 引擎 + TUI）。需求权威 = `mission.md`（v1.71）+ `mission/phase-01.md` + `mission/phase-02.md` + `mission/phase-05.md`；**ezr 不做旧版本兼容（操作者钦定沿袭）**。
- FR-01-120 对话框滚动条交互缺陷三轮已闭环（上游 coder 轮交付）；本轮为标准清理节点（six-pack 链 coder → **cleaner** → architect）。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| （历轮至 coder 对话框滚动条状态机轮） | 规格三层 + 产品端实现 + 多轮 bug 修复 + Cookies 盒 6 行/原文落库/引擎归一 + follow 语义修复 + 对话框滚动条鼠标状态机三臂补齐 + demo 同构 | 已交付（历轮 handoff 归档） | ezr 全量 1502P/0F + g_live 1068P/0F + clippy 0 + arch_check 全绿；demo 107P/0F |
| **cleaner（本轮，20261209 清理轮）** | 行为不变清理（allow 三态处置 43 处取证：真死代码删 1、cfg(test) 转换 14、失效 allow 删 16、承重保留 12；demo 残影变体 Ftp/Horizontal 删除）+ 覆盖率补测 7（fault.rs describe_http/describe_net 环回四场景、validate.rs same_file、multiline.rs click 双函数）+ CRAP 收敛（ACTIONABLE 105→103 回登记基线）+ DRY A/B 恒等（克隆集 277=277 逐位）+ 变异点扫描登记 | 已交付 | ezr 全量 **1509P/0F**（1502+7 复算自洽）+ g_live **1075P/0F**（1068+7 include 同源）+ 其余套件全 0F + 双端 clippy 0 + fmt clean + arch_check 通过；demo **107P/0F**；llvm-cov 行覆盖 95.7%；CPD 产品克隆 43=43 零新增 |

### 遗留受限项（当前有效）
- **本轮无新增遗留**。沿袭登记（非待办）：ezr-proxy handle_socks5 写误臂 4 行（cov 地板 0.962）；④ 单流降级路径不感知代理热切、⑰ HT-10 稀疏 S 口径不变；6 行 Cookies 盒垂直滚动条 track_len=2 为小盒固有量化非缺陷；产品 BT 对话框代理下拉 Tab 锚点（AddBt→7、ModifyBt→5）与 demo（8/6）既有差异，范围外。
- **CRAP 登记口径沿袭**：bin ezr 单目标口径 comp≥7 且 cov<1 的可修点 103 项（与历史登记基线 103 精确一致）——构成 = 进程边界（main.rs ezr_main/run_tui、sentinel.rs 自 exec 子进程）、外部协议构造面（bt/webrtc.rs、trackpool ws_prepare_offers、tracker ws_connect 需真实 PeerConnection/ws/TLS，reqwest::Error 无公开构造器）、分发/交互核心 cov=1 comp 驱动（REG(cov=1) 48 项：model/config.rs:584 comp46、fault.rs describe_http comp7 等）——均为既定登记类非欠账，hardender 全量变异前由 architect 收模块边界。
- **变异点扫描登记（rust.md §7 口径，>100 文件不硬拆移交）**：产品端 mouse 232/tracker 158/multiline 216/dialogs 108（千行级交互层）；demo 端 model 636/dialogs 312/mouse 240/ui-mod 234。其余触碰文件 ≤100：fault 57、task 78、stats 59、pieces 50、limiter 51、checksum 46、hosts 22、metainfo 13、supervisor 17。
- 本轮无 blocked 事项。

### 实现定义值登记（累计覆盖为最新全量）
- **D111–D120 沿袭全部有效，本轮零新增零修订**（清理轮不涉产品契约值；cfg(test) 转换与 allow 处置均为结构面非行为面）。

## 二、当前产出情况

### 本会话产物清单（20261209 清理轮）
1. **ezr/product 清理**（行为不变，全量测试与上游基线逐项一致）：
   - `src/bt/pieces.rs`：`recompute_covered` 死方法删除（全仓零引用）+ `total_all`/`pieces_of_file` 转 `#[cfg(test)]`（仅测试使用）。
   - `src/engine/fault.rs`：`describe_http`/`describe_net` 覆盖率补测（环回四场景：connect/redirect/timeout/decode + else 臂，reqwest 0.12 错误分类实测口径锚定）；过期文档行修正（DestinationUnavailable 实为零 ezr 触发源）。
   - `src/engine/supervisor/mod.rs`：失效 `type_complexity` allow ×2 删除（探针实证不触发）；`BtSpec.source` 承重 allow 保留（产品写/测试读契约面）。
   - `src/model/task.rs`：`thread_count` 转 cfg(test)；失效 allow ×3 删除（seed_left/seed_elapsed/new_queued）。
   - `src/app/stats.rs`：`active_conn_count` 转 cfg(test)。
   - `src/bt/metainfo.rs`：`total_len`/`num_pieces` 转 cfg(test)。`src/bt/tracker.rs`：`parse_ws_announce_response` 转 cfg(test)（文档自述测试/调试入口）。`src/engine/hosts.rs`/`src/engine/limiter.rs`：`learned`/`taken` 转 cfg(test)。`src/model/checksum.rs`：`digest_bytes`/`hex`/`adler32_slice` 转 cfg(test)。
   - `src/app/dialogs.rs`：`open_add_dialog` 转 cfg(test)（~30 处测试调用点全保活）。
   - `src/bin/ezr-fixture/gate.rs`：`Gate::all` 转 cfg(test)；`respond.rs`/`evt.rs`/`pieceio.rs`/`peerwire.rs`/`flow.rs`/`scrollbar.rs`/`ui/multiline.rs`/`tests/g_appcore.rs`：失效 allow 删除（探针实证）。
   - `src/engine/supervisor/download.rs`：`same_file` 补测（test_hub fixture + 三类校验器门）。`src/multiline.rs`：click_at_nowrap/click_at 补测 4（ASCII 中点/宽字半宽/view_x 基准/换行段落点 + 视区外 noop）。
2. **ezr-demo 同构清理**：`src/app/model.rs` Protocol::Ftp 变体及不可达 match 臂/守卫删除（产品 Protocol={Http,Https,Bt} 无 Ftp 对照，`supports_pieces` 恢复与产品逐字一致）+ ADD_POOL 转 cfg(test)；`src/scrollable_panel.rs` ScrollbarMode::Horizontal 变体删除（产品无对照，`has_horizontal` 恢复 `matches!(Both)`）；`src/app/dialogs.rs` open_add_dialog 转 cfg(test)；失效 allow ×2 删除。
3. **经验沉淀**：`notes/testing.md`（allow 全量取证三态处置工作流 + 跨编译单元 dead_code 假阳性 + reqwest 0.12 错误分类环回实测口径 + bind-first fixture 纪律 + fmt 重排锚点坑 + CPD A/B 行号平移噪声四元组配对归因）、`notes/architecture.md`（产品写测试读三态处置 + 镜像保真清理）、`notes/environment.md`（本轮镜像复测与装机口径）、`notes/INDEX.md` 补轮次行。

### 验证证据（交接四要素①：本地验证命令清单，按序，cwd = project/ezr（demo 为 ezr-demo/），前台串行，RUSTUP_TOOLCHAIN=nightly-2026-12-07 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0）
| 序 | 验证项 | 结果 | 命令 |
|---|---|---|---|
| 1 | 产品端全量单测（bin） | **1509P/0F**（基线 1502 + 新增 7） | `cargo test --bin ezr` |
| 2 | 集成 hardening_g_live | **1075P/0F**（基线 1068 + include 同源 7 计入） | `cargo test --test hardening_g_live` |
| 3 | 集成 g_main / g_proxy | 2P/0F、1P/0F | `cargo test --test hardening_g_main`、`--test hardening_g_proxy` |
| 4 | 其余 bin（fixture/proxy/mktorrent） | 42P、21P、9P 全 0F | `cargo test --bin ezr-fixture --bin ezr-proxy --bin ezr-mktorrent` |
| 5 | 双端 clippy 全目标 | 0 警告 ×2 | `cargo clippy --all-targets`（demo 同） |
| 6 | 双端 fmt | clean ×2 | `cargo fmt --check` |
| 7 | 架构边界 | 全部通过 | `bash scripts/arch_check.sh` |
| 8 | ezr-demo 全量 | **107P/0F** | `cargo test`（cwd = ezr-demo） |
| 9 | 覆盖率（bin ezr 单目标登记口径） | 行覆盖 46728/48852 = **95.7%**；CRAP ACTIONABLE **103**（=历史登记基线） | `cargo llvm-cov --bin ezr --lcov` + `python3 qa/runners/crap_calc.py <lcov> <src>`（隔离 CARGO_TARGET_DIR、line-tables-only） |
| 10 | DRY（PMD CPD `-d src --language rust --minimum-tokens 70`） | 工作区 vs HEAD 克隆集**逐位恒等**（277 组：product 43=43、test 234=234，四元组配对后 new=0） | `pmd cpd` 双扫描（工作区 + git archive HEAD）+ `cpd_classify.py` 归因 |
| 11 | 变异点扫描（cargo mutants --list，scan/count 模式） | 产品端 13 文件全数登记（>100 四件：mouse 232/tracker 158/multiline 216/dialogs 108）；demo 端五文件（>100 四件：model 636/dialogs 312/mouse 240/ui-mod 234） | `cargo mutants --list --file <f>`（隔离 CARGO_TARGET_DIR，用后即删） |

### 对账口径
- 产品 bin 1502 → 1509（+7 = 新增测试 7：fault describe_net 1 + describe_http 1 + download same_file 1 + multiline click 4）；g_live 1068 → 1075（+7 = 同一测试模块经 include! 同源计入）；demo 107 不变（demo 侧零新增测试）。三处差值均可由新增测试模块复算自洽。
- CRAP ACTIONABLE 105 → 103（−2 = fault.rs:152 describe_http 与 textfield.rs:330 收敛离场，cov=1 升 REG 类）；与历史登记基线 103 精确一致。
- CPD 281 → 277 组（工作区 = HEAD 逐位恒等；期间峰值 281 的 +4 测试克隆经 serve_loopback fixture 提取收敛）。
- llvm-cov 行覆盖 46444/48640 → 46728/48852（+284 covered 行）。

### 待办与待批（未决项）
- 无。

### 移交建议
- 本轮为清理节点，直接交操作者验收（实测重点：全量测试全绿、双端 clippy/fmt 干净、CRAP/DRY/变异登记口径如上）。如操作者认可，按 six-pack 链建议下一节点 `bin/swarm begin six-pack/architect`（模块边界/依赖方向评审 + 属性测试覆盖；hardender 变异加固前须先过 architect 收口 >100 变异点文件的模块边界）。
