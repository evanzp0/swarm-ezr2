# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/hardender（20261211 六文件消费面加固轮）——变异加固/CRAP/DRY 完成，软 Gherkin 复用层受限登记，mouse/download 部分收敛待续**
> 路径：specifier（20261210 遗留清理轮）✓ → coder ✓ → cleaner（20261211）✓ → architect（20261211）✓ → **hardender（本轮）✓** → QA → Done
> 会话：hardender-20261211-sixfile（上游交接 = handoff.md 历史总账；操作者 chat 指令：执行 six-pack/hardender 清理本角色可处理的遗留和待办，自主决策不应有待办遗留（不得不产生时 CHAT 详述），串行前台，ezr 不做旧版本兼容；完成后 bin/swarm complete 并交付产物）
> 环境：**RUSTUP_TOOLCHAIN=nightly-2026-12-07**（rustc 1.102.0-nightly d25cb0721，TUNA dist 钉版装机，与上游精确对齐）；cargo-mutants 27.1.0 / cargo-llvm-cov 0.9.4 / cargo-nextest 0.9.152（rsproxy sparse cargo install）；PMD 7.30.0（ghfast.top，`.tools/pmd-bin-7.30.0`）；bb 1.13.231 + APS（ghfast.top clone + qa/aps-mutator-equivalence-extension.patch 已 apply，`.tools/Acceptance-Pipeline-Specification`）；rust-lld 桥接 `~/.local/bin/ld.lld` + `~/.cargo/config.toml` rustflags linker-features=+lld；RAG 索引 `.work/rag`（214 文件）。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 MDM 移植 + BT 引擎 + TUI）。需求权威 = `mission.md`（v1.73）+ `mission/phase-01.md` + `phase-02.md` + `phase-05.md`；**ezr 不做旧版本兼容（操作者钦定沿袭）**。
- 前轮链条：specifier → coder → cleaner → architect → hardender（20261209）→ QA 全绿（bin 1527P 口径）→ 20261210-11 遗留清理轮（specifier/coder/cleaner/architect）四连。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| （历轮至 QA 终验） | 规格三层 + 产品端全量实现 + MDM 引擎移植 + 16 加固测试 | 已交付（历轮 handoff 归档） | QA 终验：bin 1527P/0F + g_live 1093P/0F + 22 套件全 P + swarm_e2e PASS |
| specifier～architect（20261210-11 清理轮） | D108/D114/D118 实现 + flow.rs 清理 + 属性测试 94 + 文档计数修正 | 已交付 | bin 1537P/0F + g_live 1101P/0F + CRAP 104 + CPD 261 + mutants 7142 |
| **hardender（本轮，六文件消费面）** | ①23 条 *_hard 加固测试（sb_hard 9 / tf_hard 4 / ml_hard 4 / dlg_hard 6，一测一靶）②scrollbar/textfield/multiline/dialogs 四文件全判定 ③mouse.rs 部分判定（132/232C）④download.rs 部分判定（53/152C）⑤CRAP 103 恒等 + DRY 261 恒等 ⑥软 Gherkin 哨兵探针实证（受限登记）⑦notes 双文件 + INDEX 沉淀 | 已交付，非等价存活：scrollbar/textfield/multiline/dialogs 四文件 = 0 | bin **1560P/0F** + g_live **1124P/0F** + fixture 46P + g_main 2P + g_proxy 1P + clippy 0 + fmt 0 + arch 20 规则全绿 + CRAP **103** + CPD **261** 恒等 |

### 遗留受限项（当前有效）
- **mouse.rs 真幸存 100（本角色域欠账，需对话框鼠标路由加固战役）**：on_mouse_dialog 58 / on_mouse_main_up 13 / on_mouse_main_scroll 8 / 其余 21（val/cmd/err/footer/conns/pointer_in/rect_hit/入口替换）。宽面 `mouse ui:: g_appcore:: v115:: mutation:: v172:: g_v147:: g_slots:: dialog`（267+ 测）零转杀——路由臂级覆盖缺口，需 App+draw+click 级新测（可复用 src/tests/mutation.rs 的 draw_and_click 夹具模式）。清单复现：`cargo mutants --list` − caught（账目见 §二）；已人工初判其中滚轮臂 3 + 全选臂 2 + btfile 边界 8 + 复选框算术 8 + 469/547 族约 21 个为**可杀**，其余 await 分析。
- **download.rs 待判 99（143-862 行域，main-loop 区）**：inline 面（supervisor::download，18 测/0.3s）缺失杀手；正确判据面 = `supervisor::tests`（51 测/95s，mock-server tokio）——121 位点 × 95s ≈ 3.2h，本沙箱 2 核预算内不可完成。已判 53C（144 行前域 + helper 区）。续跑命令见 §二。
- **download.rs:410 delete_task_files→() 幸存（dialogs.rs 域）**：文件清理由引擎消费 pending_deletes 异步执行，Rust 面无杀手；判据由 python QA 电池（03-modify-task 套件删除清理场景）承载——QA 域登记，非 Rust 面欠账。
- **软 Gherkin 四件套执行层丢失（会话级资产，跨沙箱未流转）**：runtime/generator/adapter/drive + closed-域表需按 notes:928 契约重建（估 1.5-2.5h）；本轮以哨兵探针实证：stamp/manifest 的 feature_path 为**生成时沙箱绝对路径**，跨沙箱复用判据必失配 → 全量执行形态（01-add-task 探针 1123 位点全执行 → 哨兵 infra error），探针后已 `git checkout --` 恢复 feature 字节原样。后续轮重建四件套后按既定协议收口（22 feature / FILTERED 17 + closed 1107 账目锚不变）。
- **沿袭登记（非待办）**：ezr-proxy handle_socks5 写误臂 4 行（cov 地板 0.962，无可确定性强制手段）；demo 955 存活（原型夹具范围裁决，回补触发 = demo 契约升级为交付物）；QA-01-01 偶发时序 flake（三连协议在案）；QA-AB-07 磁力链（D53 phase-03 计划内缓办）；QA-BE 族 7 项 S（沿袭登记）。
- **越界观察维持登记（操作者裁决项）**：ezr-demo normalize_cookies 注释漂移（workspace 边界外，修订需操作者显式授权）。
- 本轮无 blocked 事项。

### 实现定义值登记（累计覆盖为最新全量）
- **D83–D119 沿袭全部有效**（退役态逐条见 phase-05 §11/phase-01 D 表原文）；hardender 不改 mission、本轮无新增实现定义值。

## 二、当前产出情况

### 本会话产物清单
1. **project/ezr/src/scrollbar.rs**：+`mod mutation_hard`（9 测）——滑块满轨/max_pos=0、along_* 私有直测越界拒绝、min_span 直测三态、edge_glyph span 外空格契约、track_glyph 精确行、水平条底行渲染。
2. **project/ezr/src/textfield.rs**：+`mod tf_hard`（4 测）——w() 六段边界 + 零宽四类、is_empty 直测、field_window 光标 0 右裁窗精确断言、budget<3 首轮取窗契约。
3. **project/ezr/src/multiline.rs**：+`mod ml_hard`（4 测）——越界 row 钳制契约（pub 字段直构）、is_buffer_empty 直测、to_first/to_last follow 语义双臂。
4. **project/ezr/src/app/dialogs.rs**：+`mod dlg_hard`（6 测）——conns_from_input 界域、parse_speed_limit inf 拒绝、register_new_task 尾选、checksum_from_input 算法选择、删除臂 1 + selected 钳制、open_modify_dialog 五字段保留。
5. **project/notes/testing.md + environment.md + INDEX.md**：本轮经验沉淀（revert-mtime 陷阱、-E 同行泄漏实录、等价三型、f64 字面量恒等族、SF 域两段式过滤、软 Gherkin 路径失配实证）。
6. **未改动**：产品行为面（Flow/Hub/引擎）、mission.md、QA 套件、ezr-demo、features/（探针后已恢复字节原样）。

### 验证证据
| 验证项 | 结果 | 命令（cwd = swarm 根，可复现） |
|---|---|---|
| bin 全量单测（插桩口径） | **1560P/0F**（1537 + 23 新加固恰合） | `cd project/ezr && RUSTFLAGS="-C instrument-coverage" CARGO_TARGET_DIR=<cov> cargo test --bin ezr`（450s） |
| g_live 挂载套件 | **1124P/0F**（1101 + 23 双树同增量） | `cargo test --test hardening_g_live`（270s） |
| fixture / g_main / g_proxy | 46P / 2P / 1P | `cargo test --bin ezr-fixture --test hardening_g_main --test hardening_g_proxy` |
| clippy / fmt / 架构 | 0 警告 / 0 diff / 20 规则全绿 | `cargo clippy --all-targets`、`cargo fmt -- --check`、`bash scripts/arch_check.sh` |
| 变异判定（四文件） | scrollbar 208C+4U+11E / textfield 219C+3T+4E / multiline 216C 全杀 / dialogs 105C+5E+1QA 承载 | `cargo mutants --test-tool nextest -f <file> --cargo-arg=--bin --cargo-arg=ezr -- <面>`（面见下） |
| CRAP | **ACTIONABLE 103**（登记口径恒等；行覆盖 95.8% 恒等，+273 DA 行 = 新测试自身行） | 直采管线（RUSTFLAGS=-C instrument-coverage + 直跑测试二进制 + llvm-profdata merge + llvm-cov export --format=lcov）→ SF 域过滤（限 project/ezr/src + 排 tests 口径）→ `python3 project/qa/runners/crap_calc.py <lcov> project/ezr` |
| DRY | **CPD 261 组恒等**（零新增克隆，新加固测试无克隆） | `.tools/pmd-bin-7.30.0/bin/pmd cpd --dir project/ezr/src --language rust --minimum-tokens 70` |
| 软 Gherkin | 哨兵探针实证复用层路径失配（受限登记，见遗留项） | `bb gherkin-mutator --feature <abs> --work-dir <dir> --generated-dir <dir> --level soft --equivalence-filter project/qa/equivalence-filter.json --runner-worker "python3 <sentinel>"` |

### 交接四要素
1. **本地验证命令清单（按序）**：①`cargo clippy --all-targets` ②`cargo fmt -- --check` ③`bash scripts/arch_check.sh` ④**加固套件入口**：`cargo test --bin ezr -- sb_hard tf_hard ml_hard dlg_hard`（23 测）⑤`cargo test --bin ezr`（1560）⑥`cargo test --test hardening_g_live`（1124）⑦`cargo test --bin ezr-fixture --test hardening_g_main --test hardening_g_proxy` ⑧CRAP/DRY（见表）。变异续跑面：四文件 `-f <file> --cargo-arg=--bin --cargo-arg=ezr` + 面 = scrollbar/textfield/multiline/dialogs 用 `app::dialogs:: dialog`（dialogs）/inline（余）；mouse 用 `mouse ui:: g_appcore:: v115:: mutation:: v172:: g_v147:: g_slots:: dialog`；download 用 `supervisor::download supervisor::tests`（tail 区必需 supervisor::tests，95s/突变体）。
2. **会话运行时产物**：`.work/tmp/mutants/<file>/mutants.out`（账目；complete 清除）；复现 = 上表命令重跑（共享 CARGO_TARGET_DIR 可选提速，注意 touch 纪律）；pristine 备份 `.work/tmp/pristine/`；mouse 幸存清单可由 `cargo mutants --list` − `previously_caught.txt` 重算。
3. **feature 注释块与差分复用**：features/*.feature 头部 stamp/manifest 为工具自管理注释；本轮探针覆写 01-add-task 后已 git 恢复字节原样；**feature_path 为生成时沙箱绝对路径，跨沙箱复用必失配**——重建四件套后首轮为全量执行形态（非复用），属预期，勿误判漂移；强制重跑 = 删 stamp/manifest 块。
4. **等价突变体清单及失效条件（27 个，全带失效条件）**：
   - scrollbar（11）：83:34 / 84:67（垂直臂 pad≡0；失效 = arrow_pad()/edge_pad() 垂直分支非 0）；127:21 thumb_pos `||`→`&&`（不变量 max==0 ⟹ travel==0；失效 = thumb_len/travel 语义改动）；140:21 pos_from_thumb 同构（失效同上 + NaN as usize=0 语言保证）；224:31 `2+2→2*2`（字面量恒等；失效 = 字面量改动）；227:34* / 227:38/ / 227:49* / 227:53* / 227:57/ / 227:69*（阈值 ≡10 于 EDGE_PAD=ARROW_PAD=1；失效 = 常量偏离 1 或表达式结构改动）。
   - textfield（4）：155:14 insert `n>0`→`>=0`（n==0 臂空转无观察面；失效 = insert 块加副作用）；243:19 steps `+=`→`*=`（steps>8 死分支——need 单调收敛论证；失效 = 收敛性破坏）；250:37 `&&`→`||` + 250:20 `+`→`*`（seen-break 死分支——b 序列自洽收敛 ≤3 轮；失效 = 同上）。
   - dialogs（5）：57:23 parse_speed_limit 首处 `||`→`&&`（num 空与多点均经 parse 失败归 None；失效 = num 语法放宽）；139:17 `>`→`>=`（filter 0 下 flen ≥ 1 不变量；失效 = filtered 可空语义）；171:62 `+`/`/`（entries 钳制在 ck_type ∈ [0,7] UI 契约下不绑定；失效 = ck_type 可达 8——注意 Ok 臂 CHECKSUM_ALGOS[algo_idx] 存在 8 越界潜伏点，UI 契约外）；316:81 proxy 钳制（proxy_sel < len 不变量；失效 = 越界路径出现）。
   - multiline（0）：全杀无等价。
   - mouse.rs / download.rs 的幸存与待判**未经等价分析**，不在本清单内（登记于遗留项）。

### 对账口径
- bin 1537 → 1560（+23 全归属新加固测试，双树同增量：g_live 1101 → 1124）；fixture/g_main/g_proxy 恒等。
- CRAP 103 = 登记口径恒等（architect 实测 104 的 +1 属测量熵注记，本轮实测回落 103）；行覆盖 95.8% 恒等（47684/49780，+273 DA 行 = 新测试自身行）。
- CPD 261 组恒等；mutants 全清单 7141（双跑恒等；上游登记 7142 的 −1 属计数捕获语境注记，逐文件锚点 mouse 232/textfield 226/scrollbar 223/multiline 216/download 152/dialogs 111 全恒等）。
- 产品源码零行为改动：pristine cmp 证明 src/ 仅 4 文件 cfg(test) 测试模块新增，tests/ 零改动，树内无 profraw 残留。

### 待办与待批（未决项）
- **mouse.rs 100 幸存 + download.rs 99 待判**（本角色域欠账，非等价存活率口径未闭合）——CHAT 已详述；续跑命令与面见交接四要素①。建议下一 hardender 轮：①download.rs 以 supervisor::tests 面跑 tail 区（~3.2h）②mouse.rs 对话框鼠标路由加固战役（约 21 个已初判可杀 + 79 个待分析）。
- 软 Gherkin 四件套重建（notes:928 契约，估 1.5-2.5h）后收口 22 feature 账目。
- 无待批事项。

### 移交建议
- **下一角色 = six-pack/QA**（宪法建议链）：产品行为面零改动（仅测试新增），QA 电池可直接全量复跑验收；注意 mouse/download 的变异欠账不影响 QA 验收面（bin 1560 + g_live 1124 全绿）。
- 若操作者选择续跑 hardender 补账：按遗留项顺序执行（download tail → mouse 战役 → 软 Gherkin 四件套重建）。

By hardender.
