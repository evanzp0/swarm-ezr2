# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/hardender（20261212 遗留清理轮）——mouse 加固战役落地 + 软 Gherkin 四件套重建收口 + CRAP/DRY 恒等；mouse 尾域复验与 download.rs 判定受沙箱算力预算未闭合（CHAT 已详述）**
> 路径：specifier（20261210 遗留清理轮）✓ → coder ✓ → cleaner（20261211）✓ → architect（20261211）✓ → hardender（20261211 六文件消费面）✓ → **hardender（本轮，遗留清理）✓** → QA → Done
> 会话：hardender-20261212-遗留清理（上游交接 = handoff.md 历史总账；操作者 chat 指令：清理本角色可处理的遗留和待办，自主决策不应有待办遗留，不得不产生时 CHAT 详述，串行前台，ezr 不做旧版本兼容；完成后 bin/swarm complete 并交付产物）
> 环境：**RUSTUP_TOOLCHAIN=nightly-2026-12-07**（rustc 1.102.0-nightly d25cb0721，TUNA dist 钉版装机）；cargo-mutants 27.1.0 / cargo-llvm-cov 0.9.4 / cargo-nextest 0.9.152（rsproxy sparse 源码安装）；PMD 7.30.0（ghfast.top，`.tools/pmd-bin-7.30.0`，cpd 参数 `--dir`）；bb 1.13.231 + APS（ghfast.top clone + `project/qa/aps-mutator-equivalence-extension.patch` 已 apply，`.tools/Acceptance-Pipeline-Specification`）；rust-lld 桥接 `~/.local/bin/ld.lld` + `~/.cargo/config.toml` rustflags `linker-features=+lld`；cargo registry rsproxy sparse；RAG 索引 `.work/rag`（252 文件）。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 MDM 移植 + BT 引擎 + TUI）。需求权威 = `mission.md`（v1.73）+ `mission/phase-01.md` + `phase-02.md` + `phase-05.md`；**ezr 不做旧版本兼容（操作者钦定沿袭）**。
- 前轮链条：specifier → coder → cleaner → architect → hardender（20261209）→ QA 全绿 → 20261210-11 遗留清理轮（specifier/coder/cleaner/architect/hardender）五连。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| （历轮至 QA 终验） | 规格三层 + 产品端全量实现 + MDM 引擎移植 + 16 加固测试 | 已交付（历轮 handoff 归档） | QA 终验：bin 1527P/0F + g_live 1093P/0F + 22 套件全 P + swarm_e2e PASS |
| specifier～architect（20261210-11 清理轮） | D108/D114/D118 实现 + flow.rs 清理 + 属性测试 94 + 文档计数修正 | 已交付 | bin 1537P/0F + g_live 1101P/0F + CRAP 104 + CPD 261 + mutants 7142 |
| hardender（20261211 六文件消费面） | 23 条 *_hard 加固测试 + 四文件全判定 + mouse/download 部分判定 | 已交付 | bin 1560P/0F + g_live 1124P/0F + CRAP 103 + CPD 261 恒等 |
| **hardender（本轮，20261212 遗留清理）** | ①mouse_hard 38 测（对话框/主界面/三弹窗鼠标路由臂 App 级直驱）②BtTrackersH 双臂同向产品缺陷修复（1 行，scrollbar.rs）③4 个 mouse 幸存体收口（3 测杀 + 1 缺陷修复杀）④软 Gherkin 四件套重建 + 22 feature soft 全量收口⑤CRAP 103 恒等 + DRY 261 恒等⑥notes 三文件 + INDEX 沉淀 | 已交付 | bin **1598P/0F** + g_live **1162P/0F** + fixture 46P + g_main 2P + g_proxy 1P + clippy 0 + fmt 0 + arch 20 规则全绿 + 软 Gherkin **Total 1170 / Killed 1170 / Survived 0 / Errors 0 / Filtered 17** |

### 遗留受限项（当前有效）
- **mouse.rs 复验尾域未闭合（本角色域欠账）**：232 突变体中本轮实测判定 69（65 由分块宽面累计 + 4 定向实证收口）；58 个位于 about/help/pieces/trackers 域（上游宽面账 0 幸存，本轮沿账未重验）；其余 **105 个 keep 域突变体未复验**（上游宽面账＝已杀，复验命令见四要素①）。本轮已判域非等价存活率 = 0。
- **download.rs 99 待判（143-862 行域，main-loop 区，沿袭）**：正确判据面 = `supervisor::tests`（51 测/95s/突变体，mock-server tokio）——121 位点 × 95s ≈ 3.2h，超出本轮沙箱算力预算；本轮未推进，续跑命令见四要素①。
- **download.rs:410 delete_task_files→() 幸存（沿袭）**：文件清理由引擎消费 pending_deletes 异步执行，Rust 面无杀手；判据由 python QA 电池（03-modify-task 套件删除清理场景）承载——QA 域登记，非 Rust 面欠账。
- **沙箱算力边界（本轮实测登记）**：cargo-mutants 每调用在 /tmp 新路径建树 → ezr 全量重编 ~146s/调用 + 突变体 ~30-55s/个；10 分钟工具调用上限 + 中断指纹污染（共享 target）使全量复验不可单会话收敛——续跑按四要素①命令分多次会话推进。
- **沿袭登记（非待办）**：ezr-proxy handle_socks5 写误臂 4 行（cov 地板 0.962）；demo 955 存活（原型夹具范围裁决，回补触发 = demo 契约升级为交付物）；QA-01-01 偶发时序 flake（三连协议在案）；QA-AB-07 磁力链（D53 phase-03 计划内缓办）；QA-BE 族 7 项 S（沿袭登记）。
- **越界观察维持登记（操作者裁决项）**：ezr-demo normalize_cookies 注释漂移（workspace 边界外，修订需操作者显式授权）。
- 本轮无 blocked 事项。

### 实现定义值登记（累计覆盖为最新全量）
- **D83–D119 沿袭全部有效**（退役态逐条见 phase-05 §11/phase-01 D 表原文）；hardender 不改 mission、本轮无新增实现定义值。

## 二、当前产出情况

### 本会话产物清单
1. **project/ezr/src/app/mouse_hard.rs（新增，38 测）**：对话框鼠标路由加固战役——btbtn 全选/全不选与焦点、btfile 目录展开/复选框算术/文件行翻转、ck 下拉（含 CK_NONE 清值/点外收起/关闭钮只收下拉）、proxy 下拉三态、seq 翻转、对话框 Cookies/BT/Trackers 四向滚轮、对话框滚动条按压、拖拽/关闭 latch、cookies/trackers 字段行光标、footer press-release 命令臂与移出失效臂、页签点击、conns/list 滚轮分流与钳制、sb_release、val 窗 scroll/x-latch/drag、cmd 窗 drag-moved 标记/文本行光标/x-drag、err 窗确认钮/x-latch-up/drag、入口分派（pointer 登记 + 各弹窗态路由）、scrollbar head/tail/轨道外。挂载 = app/mod.rs `#[cfg(test)] mod mouse_hard;`（仅测试基建行）。
2. **project/ezr/src/app/scrollbar.rs（产品缺陷修复，1 行）**：`SbKey::BtTrackersH` 的 ScrollLeft/ScrollRight 两臂原都调 `scroll_x_by(+n)`（横向左滚方向反转，用户可观察错误行为；同时是 433:56 `delete -` 突变体在缺陷代码下 ±1 同效等价幸存的根因）——修复为单臂 `d.trackers.scroll_by_x(delta)`（带 0..max 钳制）。加固测试先行红（ScrollLeft 回退断言）、修复后绿。
3. **软 Gherkin 四件套重建（.work/tmp/aps/，会话级资产）**：schema.py（closed-singleton 域表机械物化）+ runtime.py（域外先拒，exit 0/1/2）+ generator.py（entry.py + metadata/slug）+ adapter.py（NDJSON worker 差分定位）+ drive.py（parser→schema→generator→基线→mutator soft 全链）；22 feature 全量收口：**Total 1170 / Killed 1170 / Survived 0 / Errors 0 / FilteredEquivalents 17**（逐 feature 账见 notes testing.md 20261212 节）；跑后 features/ 已 git 恢复字节原样。
4. **变异收口（mouse.rs）**：分块宽面累计判定 65 + 定向实证 4（340:44 `replace - with +`、340:44 `replace - with /`、381:13 delete err Up 臂、433:56 delete-）全部 caught——3 个由新加固测试杀灭、1 个随缺陷修复杀灭；已判域非等价存活率 0。
5. **度量**：CRAP 直采管线全链复现（SF 域三段过滤：`/ezr/src/` − `/src/tests/` − `property_tests.rs`）→ **ACTIONABLE_COUNT 103 与登记口径精确恒等**；PMD CPD `--minimum-tokens 70` → **261 组恒等**（零新增克隆）。
6. **project/notes/（environment.md + testing.md + INDEX.md）**：本轮经验沉淀（rustup 路径差、共享 target 指纹混淆、磁盘水位、mouse_hard 测试形态、BtTrackersH 缺陷、-F/--re 同旗标、--baseline skip 超时陷阱、分块账目口径、CRAP 七步管线、软 Gherkin 五文件契约与收口账）。
7. **未改动**：Flow/Hub/引擎行为面、mission.md、QA 套件、ezr-demo、features/（Gherkin 跑后已恢复）。

### 验证证据
| 验证项 | 结果 | 命令（cwd = swarm 根，可复现） |
|---|---|---|
| bin 全量单测 | **1598P/0F**（1560 + 38 mouse_hard 恰合） | `cd project/ezr && cargo test --bin ezr`（410s） |
| g_live 挂载套件 | **1162P/0F**（1124 + 38 双树同增量） | `cargo test --test hardening_g_live`（277s） |
| fixture / g_main / g_proxy | 46P / 2P / 1P | `cargo test --bin ezr-fixture --test hardening_g_main --test hardening_g_proxy` |
| clippy / fmt / 架构 | 0 警告 / 0 diff / 20 规则全绿 | `cargo clippy --all-targets`、`cargo fmt -- --check`、`bash scripts/arch_check.sh` |
| mouse 变异（本轮已判域） | 65 分块判定 caught + 4 定向 caught，0 幸存 | `cargo mutants -f src/app/mouse.rs -F '<keep 正则>' -E 'mouse\.rs:(340:44\|381:13\|433:56):' -t 130 --cargo-arg=--bin --cargo-arg=ezr --test-tool nextest --iterate -o .work/tmp/mut-mouse2 -- mouse mouse_hard ui:: mutation:: dialog`；定向：`-F 'mouse\.rs:(340:44\|381:13\|433:56):' … -o .work/tmp/mut-mouse-fix` |
| 软 Gherkin | **22 feature：1170 全杀 + 17 等价过滤 + 0 幸存 0 错误** | `python3 .work/tmp/aps/drive.py`（bb/APS 目录内调用；四件套见 notes testing.md 契约） |
| CRAP | **ACTIONABLE_COUNT 103 恒等** | 七步直采管线见 notes testing.md 20261212 节（SF 域三段过滤后 `crap_calc.py <lcov> project/ezr`） |
| DRY | **CPD 261 组恒等** | `.tools/pmd-bin-7.30.0/bin/pmd cpd --dir project/ezr/src --language rust --minimum-tokens 70 --format text` |

### 交接四要素
1. **本地验证命令清单（按序）**：①`cargo clippy --all-targets` ②`cargo fmt -- --check` ③`bash scripts/arch_check.sh` ④**加固套件入口**：`cargo test --bin ezr -- mouse_hard`（38 测）⑤`cargo test --bin ezr`（1598）⑥`cargo test --test hardening_g_live`（1162）⑦`cargo test --bin ezr-fixture --test hardening_g_main --test hardening_g_proxy` ⑧CRAP/DRY（见表）。**变异续跑面**（mouse 尾域 105 + download 99）：mouse keep 正则 = `cat .work/tmp/mouse-keep.re`（174 位点，`-F "$(cat .work/tmp/mouse-keep.re)"`），面 = `mouse mouse_hard ui:: mutation:: dialog` + `-t 130 --baseline skip --iterate`（分多次调用推进，--iterate 累积 previously_caught）；download 尾域 = `-f src/engine/supervisor/download.rs -F '<143-862 行位点>'` + 面 `supervisor::tests`（95s/突变体）。
2. **会话运行时产物**：`.work/tmp/mut-mouse2/mutants.out`（mouse 分块账目；previously_caught 65 = 权威 caught）、`.work/tmp/mut-mouse-fix/mutants.out`（4 收口实证）、`.work/tmp/aps/`（四件套 + reports/verdict-summary.json）、`.work/tmp/mouse-keep.re`（keep 正则）、`.work/tmp/pristine/`（pristine 备份）、`.work/tmp/ezr-crap-f2.lcov`（CRAP 输入）；complete 后随会话清除，复现 = 上表命令重跑（变异续跑按四要素①）。
3. **feature 注释块与差分复用**：features/*.feature 头部 stamp/manifest 为工具自管理注释；本轮四件套全量跑后已 `git checkout --` 恢复字节原样；**feature_path 为生成时沙箱绝对路径，跨沙箱复用判据必失配**——下轮重建四件套后首轮为全量执行形态（非复用），属预期勿误判漂移；强制重跑 = 删 stamp/manifest 块。
4. **等价突变体清单及失效条件（27 个，沿袭有效）**：scrollbar（11）/textfield（4）/dialogs（5）/multiline（0）逐条失效条件见上一轮 handoff 归档与 notes：1276 等价四则。**本轮变化**：mouse 433:56（BtTrackersH delete-）的等价性已随产品缺陷修复消灭（修复后 ±1 可观察分离，实测 caught）；mouse 340:44 ×2 与 381:13 非等价（加固测试杀灭）；mouse 尾域 105 与 download 99 未经本轮等价分析，不在清单内（登记于遗留项）。

### 对账口径
- bin 1560 → 1598（+38 = mouse_hard 全量，双树同增量：g_live 1124 → 1162）；fixture/g_main/g_proxy 恒等。
- 产品行为面改动 = scrollbar.rs BtTrackersH 1 行缺陷修复（ScrollLeft 方向反转，规格面属「滚轮方向语义」的固有语义，无 mission 条款变化；QA 电池 04-ui-conns/01-add-bt 等套件如覆盖横向滚轮左滚场景，QA 轮复跑即回归）。
- mutants 全清单：mouse.rs 232 恒等（产品行未移位）；app/scrollbar.rs 因修复 −4 位点（全树清单 7141 → 7137，属缺陷修复的结构性减点，非计数漂移）。
- CRAP 103 = 登记口径恒等（本轮口径：instrumented bin 套件 + `--skip property_tests` + SF 域三段过滤，与上游 20261211 口径数字恒等）；CPD 261 组恒等。
- 软 Gherkin 22 feature 收口账 1170+17/0/0（上游 20261212 前账 1107+17 与 1185=1168+17 为历轮规格版本口径，本轮为 v1.73 现行规格实测全量账）。

### 待办与待批（未决项）
- **mouse.rs 尾域 105 个 keep 突变体未复验 + download.rs 99 待判**（本角色域欠账，沙箱算力预算未闭合）——CHAT 已详述；续跑命令与面见交接四要素①。建议下一 hardender 轮按「分多次会话、每会话 ~8-10 个突变体」推进，或操作者提供更长时窗一次性收口。
- 软 Gherkin 四件套为会话级资产（本轮已重建并全量收口）——下轮如需复用，按 notes testing.md 契约重建（估 30-40 分钟，closed 域表机械物化口径已坍缩）。
- 无待批事项。

### 移交建议
- **下一角色 = six-pack/QA**（宪法建议链）：本轮产品行为面改动仅 scrollbar.rs 1 行缺陷修复（+38 测试基建），QA 电池需全量复跑验收（横向滚轮左滚场景如被覆盖，属缺陷修复的方向性修正）；mouse/download 的变异欠账不影响 QA 验收面（bin 1598 + g_live 1162 全绿）。
- 若操作者选择续跑 hardender 补账：按遗留项顺序执行（mouse 尾域 105 → download tail 99），续跑命令见四要素①。

By hardender.
