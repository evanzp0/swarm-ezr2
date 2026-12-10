# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/hardender（20261209 加固轮）——已完成**
> 路径：specifier ✓ → coder ✓ → … → coder（对话框滚动条状态机轮）✓ → cleaner ✓ → **hardender（本轮，操作者显式 begin 可选节点）** ✓
> 会话：six-pack-hardender-20261209-hardening（上游交接 = handoff.md 历史总账；操作者 chat 指令：执行 six-pack/hardender、ezr 不需兼容旧版本、串行前台、自主决策无遗留）
> 任务定性 = 变异加固轮：产品端批次（cleaner 轮触碰的 13 文件 1107 变异点）全量差分变异 + 存活体处置 + 软 Gherkin 变异 + CRAP/DRY 验证
> 环境：**RUSTUP_TOOLCHAIN=nightly-2026-12-07**（rustc 1.102.0-nightly d25cb0721，USTC 镜像装机，与上游交接精确对齐）；度量四件 = cargo-mutants 27.1.0 + cargo-llvm-cov 0.9.1（~/.local/bin）+ PMD CPD 7.29.0（.tools/pmd-bin-7.29.0，java 21）+ bb 1.13.230 + APS（.tools/，含 qa/aps-mutator-equivalence-extension.patch）；前台串行单 worker 口径沿袭

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 + BT 引擎 + TUI）。需求权威 = `mission.md`（v1.71）+ `mission/phase-01.md` + `mission/phase-02.md` + `mission/phase-05.md`；**ezr 不做旧版本兼容（操作者钦定沿袭）**。
- FR-01-120 对话框滚动条交互缺陷三轮已闭环（coder 轮交付）；cleaner 轮完成行为不变清理；本轮为 hardender 可选节点（操作者显式启用）。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| （历轮至 cleaner） | 规格三层 + 产品端实现 + 多轮 bug 修复 + Cookies 盒/引擎归一 + 对话框滚动条状态机 + demo 同构 + 行为不变清理 | 已交付（历轮 handoff 归档） | ezr 全量 1509P/0F + g_live 1075P/0F + clippy 0 + arch_check 全绿；demo 107P/0F；CRAP ACTIONABLE 103；CPD 克隆集与 HEAD 逐位恒等 |
| **hardender（本轮，20261209 加固轮）** | 产品端 13 文件 1107 变异点全量差分变异（单 worker、逐文件清单制）+ 16 个加固测试（一测一靶）+ 10 份书面等价论证 + 软 Gherkin 执行层四件套重建与全量 soft 变异 + CRAP/DRY 复验 | 已交付 | 变异账 1107 = 1068 杀 + 28 unviable + 1 超时杀 + 10 等价（非等价存活率 = 0）；bin **1525P/0F** + g_live **1091P/0F**（含 16 新测同源收编）+ 双端 clippy 0 + fmt clean + arch_check 绿；demo 107P/0F；软 Gherkin 1168 执行全杀 + 17 等价过滤 + 0 幸存 + 0 错误；CRAP ACTIONABLE **103**（=登记基线）；CPD 276 组与 HEAD 位置级恒等（零净新增）；产品源码零改动（pristine 逐文件 cmp，+281 行全在 cfg(test)） |

### 遗留受限项（当前有效）
- **本轮无新增遗留**。沿袭登记（非待办）：ezr-proxy handle_socks5 写误臂 4 行（cov 地板 0.962）；④ 单流降级路径不感知代理热切、⑰ HT-10 稀疏 S 口径不变；6 行 Cookies 盒垂直滚动条 track_len=2 为小盒固有量化非缺陷；产品 BT 对话框代理下拉 Tab 锚点（AddBt→7、ModifyBt→5）与 demo（8/6）既有差异，范围外。
- **CRAP 登记口径沿袭**：bin ezr 单目标口径 comp≥7 且 cov<1 的可修点 103 项（= 历史登记基线 103 精确一致）——构成 = 进程边界（main.rs ezr_main/run_tui、sentinel.rs 自 exec 子进程）、外部协议构造面（bt/webrtc.rs 285 行未覆盖、trackpool ws_prepare_offers、tracker ws_connect 需真实 PeerConnection/ws/TLS、reqwest::Error 无公开构造器）、分发/交互核心 cov=1 comp 驱动（REG 类）——均为既定登记类非欠账。
- **demo 侧范围裁决（操作者 visibility 项，非缺陷）**：ezr-tui-demo 5 文件 1438 变异点本轮完成全判定（467 杀/unviable + 16 超时杀 + **955 存活**）。demo 为伪造数据界面原型（mission 定位），其 107 测回归套件本非杀手套件（杀手力 ~32%）；955 存活 = 伪数据管线镜像族（alloc_task_id/make_chunk_conns/bt_tree_* 等值域自洽）+ 渲染/交互覆盖深度缺口类（draw_*/mouse 路由/dialog confirm 卫语），登记为类级覆盖缺口、不冒充等价；未按零存活口径逐个杀灭的理由 = 原型夹具逐个建设 ~955 测试与风险面不成比例，且 demo 质量契约由 107 回归测试 + PTY QA harness + 镜像保真纪律承载（历轮 hardender 批次均未含 demo）。回补触发 = demo 契约升级为交付物或 QA 几何套件扩面（届时按 `--file` 分块逐文件销项）。
- **软 Gherkin 复用口径**：本轮 .work/tmp 全新 → 22 feature 全变异体真实执行（无 manifest 复用），稳态漂移格随分 deterministic 重执行全杀；features/ 已 git checkout 恢复字节原样（stamp/manifest 回写沿袭）。
- 本轮无 blocked 事项。

### 实现定义值登记（累计覆盖为最新全量）
- **D111–D120 沿袭全部有效，本轮零新增零修订**（加固轮不涉产品契约值；产品源码零改动）。

## 二、当前产出情况

### 本会话产物清单（20261209 加固轮）
1. **加固测试 16 个（一测一靶，产品树新增仅此）**：
   - `src/bt/metainfo.rs`：`hardening_zero_length_single_file_accepted`（单文件 length=0 边界契约，杀 `len < 0`→`<=`）。
   - `src/engine/hosts.rs`：`hardening_decay_window_spans_at_least_two_minutes`（绝对窗回拨 100s，杀 DECAY `*`→`+`/`/`）。
   - `src/bt/tracker.rs`（13 测 + ws_setup 夹具 helper）：id20 字符值域边界（杀 `>`→`==`/`>=`）、hex20 高半字节、TLS verifier 通告方案集（杀 vec![]）、rand_u32 逐调用互异（杀 →0/→1/`^`→`&`）、ws interval=0 缺省回退（杀 `>`→`>=`）、顶层单 offer 中继（杀 `||`→`&&`）、classify 单字段announce 响应（杀双 `||`→`&&`）、ws close 帧发送（杀 close→()）、failure reason 即时拒绝（杀 Failure 臂删除）、http interval=0 回退（杀双 `>`→`>=`）、UDP 头长度守卫（杀 `<`→`==`/`<=`）、connect/announce 响应长度窗（杀 `<`→`>`/`==`/`<=`）、UDP 退避倍增表真实时钟窗断言（杀 `>`→`==`/`<`/`>=`）。
2. **等价论证 10 份（非等价存活率 = 0）**：hosts `working` `>`→`>=`（等值赋值恒等）；tracker hex20 `|`→`^` 与 rand_u32 `^`→`|`（位域不相交恒等）；rand_u32 `<<`→`>>`、`^=`→`|=`/`&=`、`>>`→`<<`（PRNG 混入无观察面）×7。全部失效条件与回补触发见 `project/notes/architecture.md` 本轮条目。
3. **经验沉淀**：`notes/testing.md`（软 Gherkin 四件套重建实录 + APS_FEATURE_PATH 注入机制 + cargo-mutants 吞吐三杠杆 + 滚动 -E 行级陷阱 + demo 账目口径 + unviable 家族扩充）、`notes/architecture.md`（三类等价论证 + 绝对窗回拨/panic-差分/真实时钟退避杀灭写法 + helper 单源化）、`notes/environment.md`（本轮沙箱重建清单 + 镜像选型）、`notes/INDEX.md` 补轮次行。
4. **基线恢复（非行为改动）**：`src/engine/fault.rs` 删除 cleaner 轮新增测试残留死导入 2 行（unused imports，构建警告归零）。
5. **会话运行时资产（不进归档）**：APS 执行层四件套 + 探针族（`.work/tmp/aps/`：runtime.py/generator.py/adapter.py/drive.py/aps_probes.py，12/12 探针全绿）；变异账目快照（`.work/tmp/mutants_accounting/`）。

### 交接四要素
1. **本地验证命令清单（按序，cwd = project/ezr，demo 为 ezr-demo/；前台串行；env = RUSTUP_TOOLCHAIN=nightly-2026-12-07 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0，PATH 含 ~/.cargo/bin 与 ~/.local/bin）**：
   | 序 | 验证项 | 结果 | 命令 |
   |---|---|---|---|
   | 1 | 产品端全量单测（bin） | **1525P/0F**（基线 1509 + 新增 16） | `cargo test --bin ezr` |
   | 2 | 集成 hardening_g_live | **1091P/0F**（基线 1075 + include 同源 16 计入） | `cargo test --test hardening_g_live` |
   | 3 | g_main / g_proxy | 2P/0F、1P/0F | `cargo test --test hardening_g_main`、`--test hardening_g_proxy` |
   | 4 | 工具 bin（fixture/proxy/mktorrent） | 42P、9P、21P 全 0F | `cargo test --bin ezr-fixture --bin ezr-proxy --bin ezr-mktorrent` |
   | 5 | 双端 clippy 全目标 | 0 警告 ×2 | `cargo clippy --all-targets`（demo 同） |
   | 6 | 双端 fmt | clean ×2 | `cargo fmt --check` |
   | 7 | 架构边界 | 全部通过 | `bash scripts/arch_check.sh` |
   | 8 | ezr-demo 全量 | **107P/0F** | `cargo test`（cwd = ezr-demo） |
   | 9 | 变异账（工具口径） | 1107 = 1068 杀 + 28 unviable + 1 超时杀 + 10 等价 | `cargo mutants -f <文件> -o <dir> -j 1 --baseline skip --no-shuffle --build-timeout 420 --timeout 150 --minimum-test-timeout 60 --iterate -C=--bin -C=ezr -- <面滤选>`（逐文件，滤选面见 notes/testing.md 本轮条目；等价 10 份清单 = 上述 ④） |
   | 10 | 软 Gherkin 变异 | 1168 执行全杀 + 17 等价过滤 + 0 幸存 + 0 错误；守恒 1185 = 1168+17 | `python3 .work/tmp/aps/drive.py`（四件套 + 12 探针先行的重建法见 notes/testing.md 本轮条目） |
   | 11 | CRAP（bin ezr 单目标登记口径） | 行覆盖 46554/49045；CRAP ACTIONABLE **103**（= 基线） | `cargo llvm-cov --bin ezr --lcov --output-path <lcov>`（隔离 CARGO_TARGET_DIR、line-tables-only）+ `python3 qa/runners/crap_calc.py <lcov> <src>` |
   | 12 | DRY（PMD CPD `-d src,tests --language rust --minimum-tokens 70`） | 工作区 276 组 = HEAD 276 组，位置级 diff 全为行号平移对（metainfo +16 行插入平移），零净新增 | `pmd cpd` 双扫描（工作区 + `git archive HEAD`） |
2. **会话运行时产物位置与复现方法（不进工作区产物）**：APS 四件套与探针 = `.work/tmp/aps/*.py`（跨会话丢失后按 notes/testing.md「四件套重建的接口契约清单」+ ⑯ 最小重建口径重建，探针族为采信前置）；变异会话 = `.work/tmp/mut/{prod,demo,metainfo}`（cargo-mutants -o 会话，--iterate 断点续跑）+ 共享 `CARGO_TARGET_DIR=.work/tmp/mut/shared_target*`；账目快照 = `.work/tmp/mutants_accounting/*.txt`；lcov = `.work/tmp/ezr.lcov`。复现 = 交接①命令表 + notes/testing.md 本轮条目的分片参数。
3. **feature 注释块与差分复用注意事项**：mutator 的 stamp/manifest 回写已在跑完 `git checkout -- project/features/` 恢复字节原样——下游首次 soft 跑将全变异体真实执行（无复用），此为诚实口径；`--equivalence-filter` 消费 `qa/equivalence-filter.json`（17 格 FILTERED，sha256 随文件字节恒等）；22 feature 的稳态漂移格每轮 soft 跑确定性重执行并全杀。
4. **等价突变体清单及失效条件（回补触发）**：
   | 位点 | 突变 | 等价类 | 失效条件（回补触发） |
   |---|---|---|---|
   | hosts.rs:57:24 working | `>`→`>=` | 等值赋值恒等 | cap 赋值获得可观察副作用（事件/日志/时间戳） |
   | tracker.rs:220:28 hex20 | `|`→`^` | 位域不相交恒等（hi<<4 占 bits4-7、lo 占 bits0-3） | nibble 位域布局改变 |
   | tracker.rs:870:39 rand_u32 | `^`→`|` | 位域不相交恒等（nanos<2^30、n<<32≥2^32） | 混入位域布局改变 |
   | tracker.rs:870:55/871:20/873:20 rand_u32 | `<<`→`>>`/`>>`→`<<` | PRNG 混入无观察面 | 统计性质断言（分布/自相关/同纳秒互异）或 txid 唯一性契约入规格 |
   | tracker.rs:871:11/873:11 rand_u32 | `^=`→`|=`/`&=` | PRNG 混入无观察面 | 同上 |

### 对账口径
- bin 1509 → 1525（+16 = 新增加固测试 16 个）；g_live 1075 → 1091（+16 = 同一测试模块经 include! 同源计入）；demo 107 不变。三处差值均可由新增测试模块复算自洽。
- 变异账 1107 = 1068 + 28 + 1 + 10（分文件：metainfo 13=12+1u；hosts 22=21+1e；stats 59；fault 57=56+1u；limiter 51=50+1u；checksum 46=42+4u；pieces 50；supervisor 17；task 78；tracker 158=128+20u+1t+9e；multiline 216；mouse 232=231+1u；dialogs 108=107+1u——u=unviable/t=timeout/e=等价）。
- CRAP ACTIONABLE 103 → 103（精确恒等）；CPD 276 组（HEAD 276 组，工作区 = HEAD 位置级平移恒等；本轮峰值 277 的 +1 测试克隆经 ws_setup helper 提取归零）；llvm-cov 行覆盖 49045 行（+193 = 新增测试行）。
- 软 Gherkin：Σmuts 1185 = 1168 执行 + 17 FILTERED；与 20261206 登记 Σmuts 1171 的 +14 = cookies/滚动条轮规格格数增量。

### 待办与待批（未决项）
- 无。demo 侧 955 存活的处置为范围裁决（见遗留受限项），回补触发条件已登记，不构成待办。

### 移交建议
- 本轮为加固节点（可选链收口），直接交操作者验收（实测重点：变异零非等价存活、软 Gherkin 全杀、CRAP/DRY 恒等、全量回归绿）。如操作者认可，按 six-pack 链建议下一节点 `bin/swarm begin six-pack/QA`（最终独立验证 + QA 规程可执行化 + UI 层端到端验证）。
