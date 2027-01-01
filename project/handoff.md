# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/hardender（20270101-2 轮：routing.rs 27 pending 全闭账收官 + textfield.rs 257/257 全判收官 + poputs/writer 四薄面首扫收口）**
> 路径：specifier → coder 四轮 → cleaner → architect → hardender 20261224..26-2 ✓ → hardender 20261227（中断保存）→ hardender 20261228 → hardender 20261228-2 ✓ → QA 20261228 ✓ → specifier 20261229 ✓ → coder 20261229 ✓ → specifier 20261229-2..4 ✓ → QA 20261229 ✓（收口轮）→ cleaner 20261230 r1..r4 ✓ → architect 20261230 ✓ → specifier 20261230 ✓（遗留裁决轮）→ coder 20261230 ✓（缝合线执行轮）→ hardender 20261231（部分完成）→ hardender 20261231 续跑 ✓ → 20261231-r2 ✓ → hardender 20270101 ✓（routing 27 pending 升面移交）→ **本轮 hardender 20270101-2 ✓（routing 22 杀灭 + 5 等价收官 + textfield 全判收官 + ui/popups 58 / app/popups 7 / writer 109 首扫收口，薄面 121 pending 移交杀灭测试轮；余量移交，见二待办）**
> 会话：six-pack-hardender-20270101-143835（上游交接 = 上一 handoff + 操作者 chat 指令「执行 six-pack/hardender…自行决策解决遗留问题；不要并发执行，不要后台执行；遗留问题写明责任角色；完成后 complete 并复制产物到 /home/z/my-project/download/ 发送下载；部分完成时中间文件入临时文件夹随产物打包、handoff 写明恢复方法」）
> 环境：全新沙箱重建（notes/environment.md 全流程）：**TUNA dated dist 2026-12-20**（dated 清单 TOML 验证 + rustc 1.103.0-nightly 1e69bab43 与基线逐字同 commit）+ ~/.cargo/config.toml rsproxy sparse + 紧凑 rustflags（-Zunstable-options/-Clinker-features=+lld）+ rust-lld 桥 ~/.local/bin/ld.lld + **cargo-mutants 27.1.0**（api.github.com 403 rate-limit → `cargo install --locked --version 27.1.0` 1m30s）。bb/APS 未装（本轮零 .feature 改动，软 Gherkin 变异无对象）；PMD 未装（DRY 账沿袭，见受限项）。仓库落位 /home/z/my-project/swarm-ezr2 + 符号链接桥 /home/z/swarm-ezr2。执行形态：j=1 顺序前台 570s 块窗，共享 CARGO_TARGET_DIR=.work/tmp/mutants-target。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎（MDM 移植）+ BT 引擎（libtorrent crate 协议核心）+ TUI）。需求权威 = `mission.md` + `mission/phase-01..05.md`；ezr 不做旧版本兼容。
- ezr-demo：仓内演示原型（永久豁免六包各角色）。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| 历轮至 hardender 20270101 | 规格三层 + 产品全量实现 + 修复族 + 测试 + 三层同步 + planner/worker/cmd/dialogs/dialog_keys 五文件全判 + routing 首扫 27 pending | 已交付（归档沿袭） | 上游基线 1549P/0F→1560P/0F（bin） |
| **hardender 20270101-2（本轮）** | ①**routing.rs 27 pending 全闭账收官**：22 点杀灭（新增 routing.rs 尾部 cfg(test) `routing_pending_hard` 9 测，--list 136 恒等零位移 + fmt 后 known-answer 复判 caught 保持）+ 5 点等价（app 面 571T 滤选全 MISSED 三面证据，论证入 notes/mutation-equivalences.md）；②**textfield.rs 257/257 全判收官**（caught 243 + timeout 5 真挂起 + unviable 2 Default 型 + 等价 7 = 历轮等价类行号迁移）；③**四薄面首扫收口**：ui/popups.rs 58/58（45 caught + 13 pending）、app/popups.rs 7/7（7 pending 零覆盖）、writer.rs 109/109（8 caught + 101 pending）；④正本 `interim/hardender-20270101-2/`（README 账目+恢复配方 + ledger 5 件 + pending 4 份 + tools 7 件 + logs 50 份）+ notes 三文件增补 | 本轮收口（变异推进部分完成——慢面 4 文件未开工，121 薄面 pending 移交） | 开工基线 **1560P/0F**（382.65s 与上游恒等）→ 收尾 **1569P/0F**（383.87s，+9 杀灭测试恒等增量）；属性独立命令 13P/0F；fmt --check 0；clippy --tests 0/0；pristine cmp：routing.rs 产品区 313 行逐字节零差异（改动全部为尾部 cfg(test) 追加）+ git status 源码区仅 routing.rs |

### 遗留受限项（当前有效）
- **沿袭登记（环境边界类）**：main.rs/nat.rs/sentinel.rs/evt.rs/engine/mod.rs:528/tick.rs:33 低 cov 低 comp 项、沙箱类 S×5（QA-PL-02-LOCALNET/QA-HT-10/QA-AB-07/QA-AL-07/QA-MG-07）、REG(cov=1)×4、DRY 残余组 111（无产品源纯克隆对）、变异点 >100 登记文件不拆——均维持登记。
- **bb/APS 未装**（沿袭）：本轮零 .feature 改动，软 Gherkin 变异无对象。
- **wk44 面序敏感**（沿袭）：子集面复跑遇 `wk44_request_unproven_copy_awaits_only_on_200` 红按面序敏感归因，不当回归修。
- **CRAP/DRY 本轮未复跑**（沿袭，时间预算边界）：llvm-cov 插桩管线 + crap_calc.py + PMD CPD 均未装机；本轮产品源零改动（测试侧除外）→ 上轮 CRAP/DRY 账保持有效；见待办④⑤。
- **PMD CPD 7.14.0→7.16.0 口径**（沿袭 r4）：产品纯克隆对划界分账未做，见待办⑤。
- **popups 域登记口径差**（本轮新登记）：handoff 登记「popups 域 168」与实测分文件 65（ui/popups 58 + app/popups 7）不符——登记为 cleaner r2 域聚合口径，实测分文件记账为准。

### 实现定义值登记
- 三判据阈值维持 D67；leech_ban_minutes 默认 60；allowed fast k=10 沿袭。
- 本轮零新增实现定义值（产品源零改动）。

## 二、当前产出情况

### 本会话产物清单
- `project/ezr/src/app/dialog_keys/routing.rs`（尾部 cfg(test) 区追加 `routing_pending_hard` 9 杀灭测试，闭 routing.rs 22 pending 点；产品代码区零改动，--list 136 名单逐字节恒等）。
- `project/interim/hardender-20270101-2/`：README（账目总表 + 恢复配方第三节）、ledger/（judged-rt-p2.csv 22 行、judged-tf1/pu1/pa1/wr1.csv、rt-eq-candidates.txt、pending-{tf1,pu1,pa1,wr1}.txt）、tools/（run-chunk/medium-run/wide-run/harvest/refresh-excl/book-timeouts2 + fix-unviable.py 新增）、logs/（50 份）。
- `project/notes/testing.md`：「hardender 20270101-2 锚」节（等价臂与通配同构闭账路径、插入器内部钳制门冗余判据、薄覆盖面首扫账目预期、unviable 吞并修复脚本化、popups 域登记口径差）。
- `project/notes/mutation-equivalences.md`：「dialog_keys/routing.rs 27 pending 闭账轮」节（3 条等价类新增：冗余显式臂与通配同构×4、防御性上限门冗余×1，各附失效条件 + 三面证据）+「textfield.rs 全判收口轮」节（7 等价行号迁移映射 + timeout/unviable 账目）。
- `project/handoff.md`：本文件。features/、qa/、mission/、产品源码（非测试区）零改动。

### 验证证据
| 验证项 | 结果 | 命令/依据 |
|---|---|---|
| 基线（开工前） | cargo test --bin ezr **1560P/0F**（382.65s，与上游恒等） | interim/logs/test-baseline.log |
| routing.rs 22 pending 杀灭 | 9 测三态实证（pristine 9P → 手工注入 305:41 FAIL → 恢复 9P）+ 工具账 rt-p2 两窗全 caught | logs/rt-{probe1,restore,p2-w1,p2-w2}.log |
| routing.rs 5 等价 | app 面（`-- app` 滤选）5/5 MISSED（窄面/dialog 面 r1 + app 面本轮三面证据） | logs/rt-eq-w1/w2.log + notes/mutation-equivalences.md |
| textfield.rs 全判 | 257/257 = caught 243 + timeout 5 + unviable 2 + equivalence 7，零非等价幸存 | ledger/judged-tf1.csv + logs/tf-c1..c10 |
| 四薄面首扫 | ui/popups 58（45c+13p）/ app/popups 7（7p）/ writer 109（8c+101p） | ledger/judged-{pu1,pa1,wr1}.csv |
| 收尾门 | fmt --check 0（fmt 修正后复跑）；clippy --tests 0/0；cargo test --bin ezr **1569P/0F**（383.87s）；属性独立命令 **13P/0F** | logs/{fmt-final2,clippy-final,test-final-bin,test-prop}.log |
| 零改动证明 | pristine cmp：routing.rs 产品区 313 行逐字节零差异（追加仅尾部测试区）；git status 源码区仅 routing.rs | 对话内 diff 记录（pristine 备份 .work/tmp/routing-pristine.rs 属会话级） |
| fmt 后账目保持 | 9 测复跑 9P + known-answer 单点（305:41）复判 caught 28s | logs/rt-fmt-probe.log |

### 对账口径
- bin 单测：开工 1560P/0F → 收尾 1569P/0F（差 = 本轮 9 条杀灭测试恒等增量：routing_pending_hard 9）。
- 变异口径：bin 单元面（--bin ezr）为被测命令；中面阶梯口径沿袭（任何比窄面宽的面上的 caught/timeout 即终局杀灭证据，只有 MISSED 才升面）；routing 27 pending 经杀灭测试路径闭账（r2 先例：先代码分析证等价性/可杀灭性再写测试，写完窄面复判即可闭账，不需逐点升面烧窗）。
- 变异总账（六包全量推进态）：**13 文件全判收官**（planner 140/worker 129/cmd 104/dialogs 154/dialog_keys mod 138/routing 136/textfield 257/ui-popups 58/app-popups 7/writer 109 + 历轮 bt 引擎域三文件 339 账）；**薄面 pending 121 点**（pu1 13 + pa1 7 + wr1 101）；**慢面 4 文件未开工**（mouse 265/bt_dialog 域 238/ui-bt_dialog 197/download 156/tick 141 ≈ 999 点）。

### 待办与待批（遗留问题清单——全部列明责任角色）
1. **薄面 121 点 pending 杀灭测试轮**（清单 `interim/hardender-20270101-2/ledger/pending-{pu1,pa1,wr1}.txt`；pu1 13/app-popups 7（2 测面，app-popups 零覆盖）/writer 101（1 测面，`step_backpressure` 等体替换族先按高频模式库归类等价候选））：先代码分析证可杀灭性 →「一测一靶」杀灭测试 → 窄面复判收 caught；等价候选走论证——**six-pack/hardender**（恢复配方 = interim/hardender-20270101-2/README 第三节）。
2. **慢面 4 登记文件变异推进未开工**（mouse 265（99 测/16.6s）/ bt_dialog 域 238（74 测/12.4s）/ ui-bt_dialog 197 / download 156（100 测/46.9s）/ tick 141（44 测/66.9s）≈�999 点）——**six-pack/hardender**。
3. **产品几何缺陷：MultiLineBuf up() 视觉行驻留（沿袭 r2 待办①，未动）**：零宽字符恰落 wrap 边界时 up() 不进；最小复现与修复方向见 notes/testing.md「产品几何缺陷登记锚」——**six-pack/coder**（geometry 行为修复），修复后 **six-pack/QA** 复归。
4. **CRAP 复跑 + 本轮新增强化测试自身 CRAP/DRY 未评估**（沿袭 + 本轮新增：cmd_hard 24 测 + dialogs_hard 10 测 + dialog_keys 1 测 + routing_pending_hard 9 测同病未评估；llvm-cov 插桩管线 + crap_calc.py + PMD 需按 notes/testing.md「工具口径」节重建，均属会话级未随 interim 流转）——**six-pack/QA**（下一轮顺带）或 **six-pack/hardender** 续跑轮。
5. **DRY 产品纯克隆对划界分账**（沿袭 r2：原始 485 组含产品↔测试镜像对，与登记基线 111 组对账需同口径分账，CSV 已存 interim/hardender-20261231-r2/logs/pmd-cpd.csv；本轮测试侧新增 9 测会引入测试面克隆增量，划界时一并计）——**six-pack/QA**（下一轮顺带）。
6. **workspace 全量回归复跑**（预期 3372P + 本轮 9 = 3381P/0F/4S 拨正总账；bin 1569P/0F 本轮已实跑）——**six-pack/QA**（下一轮顺带）。
7. **arch_check 例行确认**：本轮产品源零改动（pristine cmp 在案），26 规则面不受影响——**six-pack/QA**（下一轮顺带复跑作例行确认）。
8. **QA 文档 prose 漂移（沿袭）**：qa/01-persistence-config-qa.md QA-PC-15 行记「popups.rs 读 app.cfg」，读取点已迁 trackers_win.rs——**six-pack/QA 或 specifier**。
9. **popups 域登记口径差**（本轮新登记）：登记 168 vs 实测 65，登记口径为 cleaner r2 域聚合——后续登记数字以分文件实测为准，无需动作（仅登记）。
10. 无阻塞、无未决澄清、无待批项。

### 交接四要素（hardender SKILL）
1. **本地验证命令清单**（按序）：`cargo fmt --check` → `cargo clippy --tests --bin ezr`（全量 --all-targets 沿 coder 20261230 账 0/0）→ `cargo test --bin ezr`（**1569P/0F**）→ 加固套件逐目标：`cargo test --test <名>`（planner_hard/bt_vocab_hard/checksum_hard/chunk_plan_hard/config_fallback_hard/engine_rate_hard/namegen_hard/speed_evict_hard/speed_window_hard/timefmt_hard，568P/0F 沿袭本轮零改动）→ `cargo test --bin ezr property_tests::prop_ml`（属性独立命令，**13P/0F**）→ `bash scripts/arch_check.sh`（26 规则，本轮零产品改动未跑、QA 轮例行确认）→ CRAP/DRY 口径见待办④⑤。
2. **会话运行时产物位置与复现**：共享变异 target `.work/tmp/mutants-target/`（会话级不进归档，重建 = 预热一次 `cargo test --bin ezr --no-run`，冷重建 ~2min）；账本快照 `.work/ledger-snapshots/`（会话级，**unviable 行以快照为准**——previously_caught 吞并陷阱每窗复发，fix-unviable.py 每窗 harvest 后必跑）；pristine 备份 `.work/tmp/routing-pristine.rs`（会话级）；权威账本与复现工具已复制进 `project/interim/hardender-20270101-2/`（随归档流转，runner ROOT 常量已指向本树无需改）。
3. **feature 注释块与差分复用**：本轮零 .feature 改动，无 stamp/manifest 面（APS 未装）。
4. **等价突变体清单及失效条件**：`project/notes/mutation-equivalences.md`——本轮新增 routing.rs 5 条（167:9/191:9 Enter|Esc 臂删 ≡ 通配臂同构：失效 = 通配臂体变更或臂获独有副作用；197:17/207:17 ModifyBt 焦点值 ≡ 内层通配同值：失效 = 通配焦点值变更或焦点表重排；72:56 上限守卫 `<=` ≡ 插入器内部钳制：失效 = TextInput::insert 移除内部 cap 或返回值被消费）+ textfield.rs 7 条行号迁移（历轮等价类 B/D/A/C，失效条件沿历轮登记）；历轮 planner/worker/cmd/textfield/bt_tree/popups/pieces/dialogs 全部沿袭有效。

### 移交建议
- 操作者显式决定下一步（宪法「不自动流转」）。变异加固余量：薄面 121 pending + 慢面 4 文件 ≈ 999 点 ≈ 1120 点，**建议续跑 `bin/swarm begin six-pack/hardender`**（以上游交接 = 本文件 + interim/hardender-20270101-2/README 第三节配方推进待办 1/2）；**待办③（产品几何缺陷，沿袭）宜先 `bin/swarm begin six-pack/coder`** 修复后再续加固；若需行为面总账拨正可先 `bin/swarm begin six-pack/QA`（复跑 workspace + 27 套件 + CRAP/DRY 分账，先按 notes/environment.md 装机 bb/APS，顺带销待办 4/5/6/7）。
- 全新沙箱恢复路径：本归档 tarball 解包（注意 packaging.md「覆盖解压过期文件」先对清单）落位 `/home/z/my-project/swarm-ezr2`（notes/environment.md「仓库落位路径」纪律，符号链接桥 /home/z/swarm-ezr2 方案有效）→ 按其环境节重建工具链（TUNA dated dist 2026-12-20 钉版 nightly-2026-12-20 + cargo-mutants 27.1.0，api.github.com 403 时走 `cargo install --locked`）→ 以本 handoff 为上游交接内容 begin 下一角色。
