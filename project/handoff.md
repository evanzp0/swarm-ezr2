# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/hardender（20270101-3 轮：薄面 121 pending 全闭账收官 + mouse.rs 慢面首扫 168/265 部分推进）**
> 路径：specifier → coder 四轮 → cleaner → architect → hardender 20261224..26-2 ✓ → hardender 20261227（中断保存）→ hardender 20261228 → hardender 20261228-2 ✓ → QA 20261228 ✓ → specifier 20261229 ✓ → coder 20261229 ✓ → specifier 20261229-2..4 ✓ → QA 20261229 ✓（收口轮）→ cleaner 20261230 r1..r4 ✓ → architect 20261230 ✓ → specifier 20261230 ✓（遗留裁决轮）→ coder 20261230 ✓（缝合线执行轮）→ hardender 20261231（部分完成）→ hardender 20261231 续跑 ✓ → 20261231-r2 ✓ → hardender 20270101 ✓ → hardender 20270101-2 ✓ → **本轮 hardender 20270101-3 ✓（薄面三文件全判收官：ui/popups 58/58、app/popups 7/7、writer 109/109 零非等价幸存；mouse.rs 首扫 168/265 部分推进移交，见二待办）**
> 会话：six-pack-hardender-20270101-184929（上游交接 = 上一 handoff + 操作者 chat 指令「执行 six-pack/hardender…自行决策解决遗留问题；不要并发执行，不要后台执行；遗留问题写明责任角色；完成后 complete 并复制产物到 /home/z/my-project/download/ 发送下载；部分完成时中间文件入临时文件夹随产物打包、handoff 写明恢复方法」）
> 环境：全新沙箱重建（notes/environment.md 全流程）：**TUNA dated dist 2026-12-20**（dated 清单 TOML 验证 + rustc 1.103.0-nightly 1e69bab43 与基线逐字同 commit）+ ~/.cargo/config.toml rsproxy sparse + 紧凑 rustflags（-Zunstable-options/-Clinker-features=+lld）+ rust-lld 桥 ~/.local/bin/ld.lld + **cargo-mutants 27.1.0**（`cargo install --locked --version 27.1.0` 1m30s）。bb/APS 未装（本轮零 .feature 改动，软 Gherkin 变异无对象）；PMD 未装（DRY 账沿袭，见受限项）。仓库落位 /home/z/my-project/swarm-ezr2 + 符号链接桥 /home/z/swarm-ezr2。执行形态：j=1 顺序前台 580s 块窗，共享 CARGO_TARGET_DIR=.work/tmp/mutants-target。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎（MDM 移植）+ BT 引擎（libtorrent crate 协议核心）+ TUI）。需求权威 = `mission.md` + `mission/phase-01..05.md`；ezr 不做旧版本兼容。
- ezr-demo：仓内演示原型（永久豁免六包各角色）。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| 历轮至 hardender 20270101-2 | 规格三层 + 产品全量实现 + 修复族 + 测试 + 三层同步 + 十文件全判/首扫账 | 已交付（归档沿袭） | 上游基线 1569P/0F（bin） |
| **hardender 20270101-3（本轮）** | ①**薄面 121 pending 全闭账**：ui/popups.rs 58/58（+10 杀灭）+ app/popups.rs 7/7（+6 杀灭）+ writer.rs 109/109（87 caught + 5 timeout + 17 等价）——三文件真全判收官、零非等价幸存、零 pending；②**mouse.rs 慢面首扫 168/265**（163 caught + 5 pending meta 拖拽臂 + 97 未判，10 窗）；③杀灭测试 25 条落位（ui/popups.rs `popups_pending_hard` 5 + app/popups.rs `popups_hard` 4 + download.rs tests `wr_` 16）；④等价论证 21 点新增入 notes/mutation-equivalences.md；⑤正本 `interim/hardender-20270101-3/`（README 账目+恢复配方、ledger 5 件、tools 9 件、logs 25 份）+ notes 两文件增补 | 本轮收口（变异推进部分完成——慢面 4 文件未开工，mouse 余 97 未判） | 开工基线 **1569P/0F**（382.57s 上游恒等）→ 收尾 **1594P/0F**（385.73s，+25 杀灭测试恒等增量）；属性独立命令 13P/0F；fmt --check 0；clippy --tests 0/0；零改动证明：git diff 3 个源文件 521 insertions / 0 deletions（全部为尾部 cfg(test) 测试区追加，产品区零差异） |

### 遗留受限项（当前有效）
- **沿袭登记（环境边界类）**：main.rs/nat.rs/sentinel.rs/evt.rs/engine/mod.rs:528/tick.rs:33 低 cov 低 comp 项、沙箱类 S×5（QA-PL-02-LOCALNET/QA-HT-10/QA-AB-07/QA-AL-07/QA-MG-07）、REG(cov=1)×4、DRY 残余组 111（无产品源纯克隆对）、变异点 >100 登记文件不拆——均维持登记。
- **bb/APS 未装**（沿袭）：本轮零 .feature 改动，软 Gherkin 变异无对象。
- **wk44 面序敏感**（沿袭）：子集面复跑遇 `wk44_request_unproven_copy_awaits_only_on_200` 红按面序敏感归因，不当回归修。
- **CRAP/DRY 本轮未复跑**（沿袭，时间预算边界）：llvm-cov 插桩管线 + crap_calc.py + PMD CPD 均未装机；本轮产品源零改动（测试侧除外）→ 上轮 CRAP/DRY 账保持有效；见待办④⑤。
- **popups 域登记口径差**（沿袭）：登记「popups 域 168」为 cleaner r2 域聚合口径，实测分文件 65（58+7）为准；本轮后两文件全判收官，口径差仅登记。
- **RAG 索引未持久**：.work/rag 属会话级运行态，本轮未建（检索以直读为主）；下一会话按宪法第一章重建。

### 实现定义值登记
- 三判据阈值维持 D67；leech_ban_minutes 默认 60；allowed fast k=10 沿袭。
- 本轮零新增实现定义值（产品源零改动）。

## 二、当前产出情况

### 本会话产物清单
- `project/ezr/src/ui/popups.rs`（尾部 `mod popups_pending_hard` 5 杀灭测试）、`project/ezr/src/app/popups.rs`（尾部 `mod popups_hard` 4 测）、`project/ezr/src/engine/supervisor/download.rs`（tests mod 尾部 `wr_` 前缀 16 测）——产品代码区零改动（git diff 0 deletions 在案）。
- `project/interim/hardender-20270101-3/`：README（账目总表 + 恢复配方第三节）、ledger/（judged-pu2/pa2/wr2.csv + judged-mo1-partial.csv + remaining-mo1.txt）、tools/（run-chunk/medium-run/wide-run + harvest/refresh-excl/fix-unviable，ROOT 已指向本树）、logs/（25 份）。
- `project/notes/testing.md`：「hardender 薄面闭账与慢面首扫锚（20270101-3）」5 条（共享 target 指纹污染假红、Hub 测试 tokio 纪律、守卫夹具自耗尽陷阱、REG-GUARD 空排除中止、窄面前缀纪律）。
- `project/notes/mutation-equivalences.md`：「薄面三文件闭账轮」6 条等价类（ui/popups 3 点、app/popups 1 点、writer 17 点，各附失效条件）。
- `project/handoff.md`：本文件。features/、qa/、mission/、产品源码（非测试区）零改动。

### 验证证据
| 验证项 | 结果 | 命令/依据 |
|---|---|---|
| 基线（开工前） | cargo test --bin ezr **1569P/0F**（382.57s，与上游恒等） | interim/logs/test-baseline.log |
| known-answer 校准 | 手工注入 14:12 `==→!=` → 1 测 FAIL → 恢复 PASS 三态实证 | 对话内探针记录（.work/，pristine cmp 恢复在案） |
| ui/popups.rs 复判 | 13 pending = 10 caught + 3 等价（58:24×2、76:17） | logs/log-pu2-w1 + ledger/judged-pu2.csv |
| app/popups.rs 复判 | 7 pending = 6 caught + 1 等价（5:18 `<=`） | logs/log-pa2-w1 + ledger/judged-pa2.csv |
| writer.rs 复判 | 109 全判 = 87 caught + 5 timeout + 17 等价（5 窗 + 定向补判 2 caught 并账） | logs/log-wr2-w1..w5 + log-wr3-w1 + ledger/judged-wr2.csv |
| mouse.rs 首扫 | 168/265 = 163 caught + 5 pending（10 窗） | logs/log-mo1-w1..w10 + ledger/judged-mo1-partial.csv + remaining-mo1.txt |
| 收尾门 | fmt --check 0；clippy --tests --bin ezr 0/0；cargo test --bin ezr **1594P/0F**（385.73s）；属性独立命令 **13P/0F** | logs/{fmt-final,clippy-final,test-final-bin,test-prop}.log |
| 零改动证明 | git diff：3 源文件 521 insertions / 0 deletions（纯测试区追加）；--list 6465 恒等（测试代码不进变异清单） | git status/diff 在案 + logs/mutants-list.txt |
| 指纹污染拨正 | 全量首跑曾出陈旧二进制假红（180:33 突变行为 spare=17）；touch 后复跑 1594P/0F | 对话记录 + notes/testing.md 锚 |

### 对账口径
- bin 单测：开工 1569P/0F → 收尾 1594P/0F（差 = 本轮 25 条杀灭测试恒等增量：popups_pending_hard 5 + popups_hard 4 + wr_ 16）。
- 变异口径：bin 单元面（--bin ezr）为被测命令；中面阶梯口径沿袭（任何比窄面宽的面上的 caught/timeout 即终局杀灭证据，只有 MISSED 才升面）；杀灭测试先于升面（一测一靶，窄面复判收 caught）；等价候选走三面证据 + 书面论证。
- 变异总账（六包全量推进态）：**全判收官 16 文件**（planner 140/worker 129/cmd 104/dialogs 154/dialog_keys mod 138/routing 136/textfield 257/**ui-popups 58**/**app-popups 7**/**writer 109** 本轮升全判 + 历轮 bt 引擎域三文件 339 账 + dialog 域零头）；**慢面 mouse.rs 首扫 168/265**（163c + 5 pending + 97 未判）；**慢面 4 文件未开工**（bt_dialog 域 238 / ui-bt_dialog 197 / download 156 / tick 141 ≈ 732 点）。

### 待办与待批（遗留问题清单——全部列明责任角色）
1. **mouse.rs 首扫续跑 97 未判 + 5 pending（meta 拖拽臂 224:9/225:13/237:13/238:13/247:9）**：恢复配方 = `interim/hardender-20270101-3/README` 第三节第 2/3 条（-E 排除已判 168 行 + --iterate 续跑至 remaining=0；5 pending 升 ui 面复判或一测一靶杀灭）——**six-pack/hardender**。
2. **慢面 4 登记文件变异推进未开工**（bt_dialog 域 238（74 测/12.4s）/ ui-bt_dialog 197 / download.rs 156（100 测/46.9s）/ tick.rs 141（44 测/66.9s）≈ 732 点）——**six-pack/hardender**（run-chunk.sh 分块 + 三件套，口径同 mouse.rs）。
3. **产品几何缺陷：MultiLineBuf up() 视觉行驻留（沿袭 r2 待办①，未动）**：零宽字符恰落 wrap 边界时 up() 不进；最小复现与修复方向见 notes/testing.md「产品几何缺陷登记锚」——**six-pack/coder**（geometry 行为修复），修复后 **six-pack/QA** 复归。
4. **CRAP 复跑 + 本轮新增强化测试自身 CRAP/DRY 未评估**（沿袭 + 本轮新增 25 测同病未评估；llvm-cov 插桩管线 + crap_calc.py + PMD 需按 notes/testing.md「工具口径」节重建，均属会话级未随 interim 流转）——**six-pack/QA**（下一轮顺带）或 **six-pack/hardender** 续跑轮。
5. **DRY 产品纯克隆对划界分账**（沿袭 r2：原始 485 组含产品↔测试镜像对，与登记基线 111 组对账需同口径分账，CSV 已存 interim/hardender-20261231-r2/logs/pmd-cpd.csv；本轮测试侧新增 25 测会引入测试面克隆增量，划界时一并计）——**six-pack/QA**（下一轮顺带）。
6. **workspace 全量回归复跑**（预期 3372P + 本轮 25 = 3397P/0F 拨正总账；bin 1594P/0F 本轮已实跑）——**six-pack/QA**（下一轮顺带）。
7. **arch_check 例行确认**：本轮产品源零改动（git diff 0 deletions 在案），26 规则面不受影响——**six-pack/QA**（下一轮顺带复跑作例行确认）。
8. **QA 文档 prose 漂移（沿袭）**：qa/01-persistence-config-qa.md QA-PC-15 行记「popups.rs 读 app.cfg」，读取点已迁 trackers_win.rs——**six-pack/QA 或 specifier**。
9. 无阻塞、无未决澄清、无待批项。

### 交接四要素（hardender SKILL）
1. **本地验证命令清单**（按序）：`cargo fmt --check` → `cargo clippy --tests --bin ezr`（0/0）→ `cargo test --bin ezr`（**1594P/0F**）→ 加固套件逐目标：`cargo test --test <名>`（planner_hard/bt_vocab_hard/checksum_hard/chunk_plan_hard/config_fallback_hard/engine_rate_hard/namegen_hard/speed_evict_hard/speed_window_hard/timefmt_hard，568P/0F 沿袭本轮零改动）→ `cargo test --bin ezr property_tests::prop_ml`（属性独立命令，**13P/0F**）→ 本轮新增杀灭测试随 bin 套件内跑（`cargo test --bin ezr popups_pending_hard popups_hard wr_` 三滤选可单验）→ `bash scripts/arch_check.sh`（26 规则，本轮零产品改动未跑、QA 轮例行确认）→ CRAP/DRY 口径见待办④⑤。
2. **会话运行时产物位置与复现**：共享变异 target `.work/tmp/mutants-target/`（会话级不进归档，重建 = 预热一次 `cargo test --bin ezr --no-run`，冷重建 ~2min）；账本快照 `.work/ledger-snapshots/`（会话级，**unviable 行以快照为准**——previously_caught 吞并陷阱每窗复发，fix-unviable.py 每窗 harvest 后必跑）；权威账本与复现工具已复制进 `project/interim/hardender-20270101-3/`（随归档流转，runner ROOT 常量已指向本树无需改）；**共享 target 指纹污染防御**：修产品码后先 touch 再全量回归（本轮实证在案）。
3. **feature 注释块与差分复用**：本轮零 .feature 改动，无 stamp/manifest 面（APS 未装）。
4. **等价突变体清单及失效条件**：`project/notes/mutation-equivalences.md`——本轮新增 21 点六条：ui/popups.rs 58:24 `==`/`>=`（冗余截断门）与 76:17 `>=`（卫语句边界同值）+ app/popups.rs 5:18 `<=`（分派边界双支路同值）+ writer.rs 16 个 cfg(windows) 位点（环境条件分支）与 292:12 `*=`（单发写死更新），各附失效条件；历轮 planner/worker/cmd/textfield/bt_tree/popups/pieces/dialogs/routing 全部沿袭有效。

### 移交建议
- 操作者显式决定下一步（宪法「不自动流转」）。变异加固余量：mouse.rs 97 未判 + 5 pending + 慢面 4 文件 ≈ 732 点 ≈ 834 点，**建议续跑 `bin/swarm begin six-pack/hardender`**（以上游交接 = 本文件 + interim/hardender-20270101-3/README 第三节配方推进待办 1/2）；**待办③（产品几何缺陷，沿袭）宜先 `bin/swarm begin six-pack/coder`** 修复后再续加固；若需行为面总账拨正可先 `bin/swarm begin six-pack/QA`（复跑 workspace + 27 套件 + CRAP/DRY 分账，先按 notes/environment.md 装机 bb/APS，顺带销待办 4/5/6/7/8）。
- 全新沙箱恢复路径：本归档 tarball 解包（注意 packaging.md「覆盖解压过期文件」先对清单）落位 `/home/z/my-project/swarm-ezr2`（notes/environment.md「仓库落位路径」纪律，符号链接桥 /home/z/swarm-ezr2 方案有效）→ 按其环境节重建工具链（TUNA dated dist 2026-12-20 钉版 nightly-2026-12-20 + cargo-mutants 27.1.0）→ 以本 handoff 为上游交接内容 begin 下一角色。
