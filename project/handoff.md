# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/hardender（20270101-4 轮：mouse.rs 全判收官 265/265 + bt_dialog 域三文件首扫收官 238/238 + ui/bt_dialog.rs 首扫部分推进 134/197）**
> 路径：specifier → coder 四轮 → cleaner → architect → hardender 20261224..26-2 ✓ → hardender 20261227（中断保存）→ hardender 20261228 → hardender 20261228-2 ✓ → QA 20261228 ✓ → specifier 20261229 ✓ → coder 20261229 ✓ → specifier 20261229-2..4 ✓ → QA 20261229 ✓（收口轮）→ cleaner 20261230 r1..r4 ✓ → architect 20261230 ✓ → specifier 20261230 ✓（遗留裁决轮）→ coder 20261230 ✓（缝合线执行轮）→ hardender 20261231（部分完成）→ hardender 20261231 续跑 ✓ → 20261231-r2 ✓ → hardender 20270101 ✓ → hardender 20270101-2 ✓ → hardender 20270101-3 ✓ → **本轮 hardender 20270101-4 ✓（mouse 97 续跑全判收官 + 5 pending meta 拖拽臂杀灭闭账 + bt_dialog 域 238 全判首扫 + ui/bt_dialog 134/197 部分推进移交，见二待办）**
> 会话：six-pack-hardender-20270101-4（上游交接 = 上一 handoff + 操作者 chat 指令「执行 six-pack/hardender…遇到问题在合理和正确的前提下自行决策解决遗留问题；不要并发执行不要后台执行；遗留问题写明责任角色；完成后 complete 并复制产物到 /home/z/my-project/download/ 发送下载；部分完成时中间文件入临时文件夹随产物打包、handoff 写明恢复方法」）
> 环境：全新沙箱重建（notes/environment.md 全流程）：**rsproxy dated dist 2026-12-20**（dated 清单 TOML 验证 + rustc 1.103.0-nightly 1e69bab43 与基线逐字同 commit）+ ~/.cargo/config.toml rsproxy sparse + 紧凑 rustflags（-Zunstable-options/-Clinker-features=+lld）+ rust-lld 桥 ~/.local/bin/ld.lld + **cargo-mutants 27.1.0**（cargo install --locked 1m30s）。bb/APS 未装（本轮零 .feature 改动）；PMD 未装（DRY 账沿袭，见受限项）。仓库落位 /home/z/my-project/swarm-ezr2 + 符号链接桥 /home/z/swarm-ezr2。执行形态：j=1 顺序前台 570s 块窗，共享 CARGO_TARGET_DIR=.work/tmp/mutants-target，账本三件套（harvest/fix-unviable/refresh-excl）每窗必跑。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎（MDM 移植）+ BT 引擎（libtorrent crate 协议核心）+ TUI）。需求权威 = `mission.md` + `mission/phase-01..05.md`；ezr 不做旧版本兼容。
- ezr-demo：仓内演示原型（永久豁免六包各角色）。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| 历轮至 hardender 20270101-3 | 规格三层 + 产品全量实现 + 修复族 + 测试 + 三层同步 + 十六文件全判/首扫账 | 已交付（归档沿袭） | 上游基线 1594P/0F（bin） |
| **hardender 20270101-4（本轮）** | ①**mouse.rs 全判收官**：265/265 = 263 caught + 2 unviable（编译失败型）+ 0 missed/timeout/等价——历轮 168 + 本轮 97 续跑（六窗）零幸存；**5 pending meta 拖拽臂（224:9/225:13/237:13/238:13/247:9）杀灭闭账**（mouse_hard.rs 新增 `meta_mouse_*` 4 测 + 三态实证 + `-F` 定向 5/5 caught exit 0）；②**bt_dialog 域三文件首扫收官 238/238**：confirm 148（122c+22m+1t+3u）+ magnet 47（23c+23m+1u）+ tree 43（36c+6m+1u）；③**ui/bt_dialog.rs 首扫 134/197**（79 caught + 38 missed + 17 unviable，63 未判移交）；④正本 `interim/hardender-20270101-4/`（README 账目+恢复配方、ledger 6 件、tools 7 件、logs 40 份）+ notes/testing.md 增补 5 条 | 本轮收口（变异推进部分完成——ui/bt_dialog 余 63 未判，download/tick 未开工） | 开工基线 **1594P/0F**（385.56s 上游恒等）→ 收尾 **1598P/0F**（387.15s，+4 杀灭测试恒等增量）；属性独立命令 13P/0F；fmt --check 0；clippy --tests 0/0；零改动证明：git diff 仅 mouse_hard.rs +58/-0（尾部测试区追加，产品区零差异）；--list 6465 恒等 |

### 遗留受限项（当前有效）
- **沿袭登记（环境边界类）**：main.rs/nat.rs/sentinel.rs/evt.rs/engine/mod.rs:528/tick.rs:33 低 cov 低 comp 项、沙箱类 S×5（QA-PL-02-LOCALNET/QA-HT-10/QA-AB-07/QA-AL-07/QA-MG-07）、REG(cov=1)×4、DRY 残余组 111（无产品源纯克隆对）、变异点 >100 登记文件不拆——均维持登记。
- **bb/APS 未装**（沿袭）：本轮零 .feature 改动，软 Gherkin 变异无对象。
- **wk44 面序敏感**（沿袭）：子集面复跑遇 `wk44_request_unproven_copy_awaits_only_on_200` 红按面序敏感归因，不当回归修。
- **CRAP/DRY 本轮未复跑**（沿袭，时间预算边界）：llvm-cov 插桩管线 + crap_calc.py + PMD CPD 均未装机；本轮产品源零改动（测试侧除外）→ 上轮 CRAP/DRY 账保持有效；见待办⑤⑥。
- **popups 域登记口径差**（沿袭）：登记「popups 域 168」为 cleaner r2 域聚合口径，实测分文件 65 为准；两文件已全判收官，口径差仅登记。
- **RAG 索引未持久**：.work/rag 属会话级运行态，本轮未建（检索以直读为主）；下一会话按宪法第一章重建。

### 实现定义值登记
- 三判据阈值维持 D67；leech_ban_minutes 默认 60；allowed fast k=10 沿袭。
- 本轮零新增实现定义值（产品源零改动）。

## 二、当前产出情况

### 本会话产物清单
- `project/ezr/src/app/mouse_hard.rs`（尾部 `meta_mouse_*` 4 杀灭测试；mouse 面 99 → 103 测，bin 全套 1594 → 1598）——产品代码区零改动（git diff +58/-0 在案）。
- `project/interim/hardender-20270101-4/`：README（账目总表 + 恢复配方第三节）、ledger/（judged-mo2-final/cf1-final/mg1-final/tr1-final + judged-ub1-partial + remaining-ub1）、tools/（run-chunk/harvest/fix-unviable/refresh-excl/medium-run/wide-run/book-timeouts2，ROOT 已指向本树）、logs/（40 份）。
- `project/notes/testing.md`：「hardender 20270101-4 锚」5 条（跨会话账本连续性 seed 配方、unviable 编译失败性质核验法、meta 拖拽臂杀灭测试配方、mouse/bt_dialog 域账目锚）。
- `project/handoff.md`：本文件。features/、qa/、mission/、产品源码（非测试区）零改动。

### 验证证据
| 验证项 | 结果 | 命令/依据 |
|---|---|---|
| 基线（开工前） | cargo test --bin ezr **1594P/0F**（385.56s，与上游恒等） | interim/logs/test-baseline.log |
| 5 pending 杀灭闭账 | mouse_hard 4 测全过；三态实证（4P→注入同效突变 3P/1F→还原 4P）；`cargo mutants -F` 定向 **5/5 caught**（3m，exit 0） | logs/meta-killtests.log + log-mo2-pending.log |
| mouse.rs 续跑 97 | 六窗全判收官（w1..w6 +16/+16/+16/+15/+16/+18，w6 exit=0，remaining=0），零新增 missed | logs/log-mo2-w1..w6 + ledger/judged-mo2-final.csv |
| bt_dialog 域首扫 | confirm 148/148（八窗）+ magnet 47/47（四窗）+ tree 43/43（三窗，均 exit=0） | logs/log-cf1/mg1/tr1-* + ledger 三 CSV |
| ui/bt_dialog 首扫 | 134/197（七窗：18/18/18/17/29/17/17，全 caught 84 + missed 32 + unviable 17 净账） | logs/log-ub1-w1..w7 + ledger/judged-ub1-partial.csv |
| unviable 集群核验 | ui/bt_dialog 221:5 ×16 变体（`TreeRow` 无 Default 实现 E0277）+ mouse 896:5（泛型 T:Copy 无 Default）/739:57（Instant*Duration 无 Mul）——编译失败确定性终态，盘满误报排除（df 50%） | 快照 unviable.txt + notes/testing.md 核验法条 |
| 收尾门 | fmt --check 0（1 处新测格式偏差经 cargo fmt 归零后复跑全绿）；clippy --tests --bin ezr 0/0（fmt 改动后复跑）；cargo test --bin ezr **1598P/0F**（387.15s）；属性独立命令 **13P/0F** | logs/{fmt-final,clippy-final,test-final-bin,test-prop}.log |
| 零改动证明 | git diff：仅 mouse_hard.rs +58/-0（纯测试区追加）；--list 6465 恒等（测试代码不进变异清单） | git status/diff 在案 + logs/mutants-list.txt |

### 对账口径
- bin 单测：开工 1594P/0F → 收尾 1598P/0F（差 = 本轮 4 条杀灭测试恒等增量）。
- 变异口径：bin 单元面（--bin ezr）为被测命令；中面阶梯口径沿袭（任何比窄面宽的面上的 caught/timeout 即终局杀灭证据，只有 MISSED 才升面）；杀灭测试先于升面（一测一靶，窄面复判收 caught）；等价候选走三面证据 + 书面论证；首扫 missed 全部 pending 待处置（未做等价裁定，不冒充收口）。
- 变异总账（六包全量推进态）：**全判收官 20 文件**（历轮 16 + 本轮 mouse 265 + bt_dialog 域三文件 238）；**ui/bt_dialog 134/197 部分推进**（79c+38m+17u + 63 未判）；**慢面 2 文件未开工**（download 156 / tick 141 ≈ 297 点）；bt_dialog 域 + ui 首扫 missed 合计 **89 pending** 待处置。

### 待办与待批（遗留问题清单——全部列明责任角色）
1. **ui/bt_dialog.rs 续跑 63 未判 + 38 missed pending**：恢复配方 = `interim/hardender-20270101-4/README` 第三节第 2/4 条（seed 快照 + `-E` 全判排除续跑至 remaining=0；missed 走杀灭测试或升中面）——**six-pack/hardender**。
2. **慢面 2 文件首扫未开工**（download.rs 156（100 测/46.9s）/ tick.rs 141（44 测/66.9s）≈ 297 点）——**six-pack/hardender**（run-chunk.sh 分块 + 三件套，慢面单窗 4-6 点，README 第三节第 3 条）。
3. **bt_dialog 域 51 missed pending 处置**（confirm 22 + magnet 23 + tree 6）——**six-pack/hardender**（README 第三节第 4 条：杀灭测试轮或升中面复判）。
4. **产品几何缺陷：MultiLineBuf up() 视觉行驻留（沿袭，未动）**：零宽字符恰落 wrap 边界时 up() 不进；最小复现与修复方向见 notes/testing.md「产品几何缺陷登记锚」——**six-pack/coder**（geometry 行为修复），修复后 **six-pack/QA** 复归。
5. **CRAP 复跑 + 本轮新增强化测试自身 CRAP/DRY 未评估**（沿袭 + 本轮新增 4 测同病未评估；llvm-cov 插桩管线 + crap_calc.py + PMD 需按 notes/testing.md「工具口径」节重建，均属会话级未随 interim 流转）——**six-pack/QA**（下一轮顺带）或 **six-pack/hardender** 续跑轮。
6. **DRY 产品纯克隆对划界分账**（沿袭 r2：原始 485 组含产品↔测试镜像对，与登记基线 111 组对账需同口径分账，CSV 已存 interim/hardender-20261231-r2/logs/pmd-cpd.csv；本轮测试侧新增 4 测会引入测试面克隆增量，划界时一并计）——**six-pack/QA**（下一轮顺带）。
7. **workspace 全量回归复跑**（预期 3397P + 本轮 4 = **3401P/0F** 拨正总账；bin 1598P/0F 本轮已实跑）——**six-pack/QA**（下一轮顺带）。
8. **arch_check 例行确认**：本轮产品源零改动（git diff +58/-0 在案），26 规则面不受影响——**six-pack/QA**（下一轮顺带复跑作例行确认）。
9. **QA 文档 prose 漂移（沿袭）**：qa/01-persistence-config-qa.md QA-PC-15 行记「popups.rs 读 app.cfg」，读取点已迁 trackers_win.rs——**six-pack/QA 或 specifier**。
10. 无阻塞、无未决澄清、无待批项。

### 交接四要素（hardender SKILL）
1. **本地验证命令清单**（按序）：`cargo fmt --check` → `cargo clippy --tests --bin ezr`（0/0）→ `cargo test --bin ezr`（**1598P/0F**）→ 加固套件逐目标：`cargo test --test <名>`（planner_hard/bt_vocab_hard/checksum_hard/chunk_plan_hard/config_fallback_hard/engine_rate_hard/namegen_hard/speed_evict_hard/speed_window_hard/timefmt_hard，568P/0F 沿袭本轮零改动）→ `cargo test --bin ezr property_tests::prop_ml`（属性独立命令，**13P/0F**）→ 本轮新增杀灭测试随 bin 套件内跑（`cargo test --bin ezr meta_mouse` 单验 4P）→ `bash scripts/arch_check.sh`（26 规则，本轮零产品改动未跑、QA 轮例行确认）→ CRAP/DRY 口径见待办⑤⑥。
2. **会话运行时产物位置与复现**：共享变异 target `.work/tmp/mutants-target/`（会话级不进归档，重建 = 预热一次 `cargo test --bin ezr --no-run`，冷重建 ~2min）；账本快照 `.work/ledger-snapshots/`（会话级，**unviable 行以快照为准**——previously_caught 吞并陷阱每窗复发，fix-unviable.py 每窗 harvest 后必跑）；权威账本与复现工具已复制进 `project/interim/hardender-20270101-4/`（随归档流转，runner ROOT 常量已指向本树无需改）；**共享 target 指纹污染防御**：修产品码后先 touch 再全量回归（历轮实证在案）。
3. **feature 注释块与差分复用**：本轮零 .feature 改动，无 stamp/manifest 面（APS 未装）。
4. **等价突变体清单及失效条件**：本轮**零新增等价登记**（mouse.rs 全判零幸存；bt_dialog 域/ui 首扫 missed 全部 pending 待处置，未做等价裁定）；历轮 planner/worker/cmd/textfield/bt_tree/popups/ui-popups/app-popups/writer 等价登记全部沿袭有效（`project/notes/mutation-equivalences.md`）。

### 移交建议
- 操作者显式决定下一步（宪法「不自动流转」）。变异加固余量：ui/bt_dialog 63 未判 + missed pending 89 + 慢面 2 文件 297 ≈ 449 点，**建议续跑 `bin/swarm begin six-pack/hardender`**（以上游交接 = 本文件 + interim/hardender-20270101-4/README 第三节配方推进待办 1/2/3）；**待办④（产品几何缺陷，沿袭）宜先 `bin/swarm begin six-pack/coder`** 修复后再续加固；若需行为面总账拨正可先 `bin/swarm begin six-pack/QA`（复跑 workspace + 27 套件 + CRAP/DRY 分账，先按 notes/environment.md 装机 bb/APS，顺带销待办 5/6/7/8/9）。
- 全新沙箱恢复路径：本归档 tarball 解包（注意 packaging.md「覆盖解压过期文件」先对清单）落位 `/home/z/my-project/swarm-ezr2`（notes/environment.md「仓库落位路径」纪律，符号链接桥 /home/z/swarm-ezr2 方案有效）→ 按其环境节重建工具链（rsproxy dated 2026-12-20 钉版 nightly-2026-12-20 + cargo-mutants 27.1.0）→ 以本 handoff 为上游交接内容 begin 下一角色。
