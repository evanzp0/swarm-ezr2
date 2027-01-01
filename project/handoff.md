# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/hardender（20261231-r2 轮：cmd.rs 全判收官 + dialogs.rs 首扫 + 属性域越界处置）**
> 路径：specifier → coder 四轮 → cleaner → architect → hardender 20261224..26-2 ✓ → hardender 20261227（中断保存）→ hardender 20261228 → hardender 20261228-2 ✓ → QA 20261228 ✓ → specifier 20261229 ✓ → coder 20261229 ✓ → specifier 20261229-2..4 ✓ → QA 20261229 ✓（收口轮）→ cleaner 20261230 r1..r4 ✓ → architect 20261230 ✓ → specifier 20261230 ✓（遗留裁决轮）→ coder 20261230 ✓（缝合线执行轮）→ hardender 20261231（部分完成）→ hardender 20261231 续跑 ✓（worker 收官 + cmd 半程）→ **本轮 hardender 20261231-r2 ✓（cmd.rs 104/104 全判收官零非等价幸存 + dialogs.rs 154/154 首扫余 14 pending + 24 条杀灭测试 + 属性域越界处置；余量移交，见二待办）**
> 会话：six-pack-hardender-20261231-r2（上游交接 = 上一 handoff + 操作者 chat 指令「执行 six-pack/hardender…解决遗留问题；不要并发执行，不要后台执行；遗留问题写明责任角色；完成后 complete 并复制产物到 /home/z/my-project/download/；部分完成时中间文件入临时文件夹随产物打包、handoff 写明恢复方法」）
> 环境：本会话全新沙箱重建（notes/environment.md 全流程）：rsproxy dated dist 2026-12-20 + 钉版 nightly-2026-12-20（rustc 1.103.0-nightly 1e69bab43，与基线逐字同 commit）+ ~/.cargo/config.toml 紧凑 rustflags + rust-lld 桥 + cargo-mutants 27.1.0 预编译直链 + PMD CPD 7.14.0（java 21 现成）。bb/APS 未装（本轮零 .feature 改动）。仓库落位 /home/z/my-project/swarm-ezr2 + 符号链接桥 /home/z/swarm-ezr2。执行形态：j=1 顺序前台 570s 块窗，共享 CARGO_TARGET_DIR=.work/tmp/mutants-target。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎（MDM 移植）+ BT 引擎（libtorrent crate 协议核心）+ TUI）。需求权威 = `mission.md` + `mission/phase-01..05.md`；ezr 不做旧版本兼容。
- ezr-demo：仓内演示原型（永久豁免六包各角色）。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| 历轮至 hardender 20261231 续跑 | 规格三层 + 产品全量实现 + 修复族 + 测试 + 三层同步 + planner/worker 全判 + 10 加固目标挂载（568P）+ cmd.rs 半程（50/104） | 已交付（归档沿袭） | 上游基线 1525P/0F（bin）、fmt/clippy 0/0、workspace 3300P/0F/4S |
| **hardender 20261231-r2（本轮）** | ①**cmd.rs 104/104 全判收官**：caught 101 + equivalence 3（20:9/21:9/157:13），**零非等价幸存**；宽面真幸存 12:5 false 被新杀灭测试闭账；上轮 18 pending 全闭账（15 杀灭 + 3 等价）；②**dialogs.rs 154/154 首轮扫判**：caught 138 + unviable 2（Default 替换型）+ pending 14（窄面+dialog 面双 MISSED 待 app 面升级）；③**src/app/cmd_hard.rs 24 条杀灭测试**（in-src 挂载，app 公共面口径）+ app/mod.rs 挂载 3 行；④**属性生成器域修正**（ml_printable_line 排零宽族）+ **产品几何缺陷登记**（移交 coder，见待办①）；⑤正本 `interim/hardender-20261231-r2/`（README 账目+恢复配方 + ledger 4 件 + tools 6 件 + logs 31 份）+ notes 三文件增补 + PMD CPD 7.14.0 原始账 | 本轮收口（变异推进部分完成） | 开工基线 **1525P/0F**（383.5s，与上游恒等）→ 收尾 **1549P/0F**（384.2s，+24 新杀灭测试）；属性独立命令 **13P/0F**；fmt --check 0；clippy --tests **0/0**；pristine cmp：产品源零改动（差异仅 cmd_hard.rs 新增 + mod.rs 挂载行 + property_tests.rs 生成器域 + regressions 1 行移除，全部测试侧） |

### 遗留受限项（当前有效）
- **沿袭登记（环境边界类）**：main.rs/nat.rs/sentinel.rs/evt.rs/engine/mod.rs:528/tick.rs:33 低 cov 低 comp 项、沙箱类 S×5（QA-PL-02-LOCALNET/QA-HT-10/QA-AB-07/QA-AL-07/QA-MG-07）、REG(cov=1)×4、DRY 残余组 111（无产品源纯克隆对）、变异点 >100 十三文件登记不拆——均维持登记。
- **bb/APS 未装**（沿袭）：本轮零 .feature 改动，软 Gherkin 变异无对象；QA 套件复跑需求出现时按 notes/environment.md 装机。
- **wk44 面序敏感**（沿袭）：子集面复跑遇 `wk44_request_unproven_copy_awaits_only_on_200` 红按面序敏感归因，不当回归修。
- **CRAP 未在本轮复跑**（时间预算边界）：llvm-cov 插桩管线 + crap_calc.py 未随 interim 流转，本轮产品源零改动（测试侧除外）→ CRAP 面不受本轮影响，上轮 CRAP 账保持有效；见待办④。
- **DRY 本轮口径为原始账**：PMD CPD 7.14.0 直扫 `project/ezr`（--minimum-tokens 70）得 485 组（含产品↔测试镜像对，原始 CSV 已存 interim/logs/pmd-cpd.csv）；**产品纯克隆对的划界分账未做**（上轮划界脚本属会话级未流转），与登记基线 111 组不可直接对比——见待办⑤。

### 实现定义值登记
- 三判据阈值维持 D67；leech_ban_minutes 默认 60；allowed fast k=10 沿袭。
- 本轮零新增实现定义值（产品源零改动）。

## 二、当前产出情况

### 本会话产物清单
- `project/ezr/src/app/cmd_hard.rs`（新增，24 杀灭测试）+ `project/ezr/src/app/mod.rs`（+3 行挂载）。
- `project/ezr/src/property_tests.rs`（ml_printable_line 生成器域修正，排零宽族）。
- `project/ezr/proptest-regressions/property_tests.txt`（移除 1 条回归行，用例已归档至 notes/testing.md 与待办①）。
- `project/interim/hardender-20261231-r2/`：README（账目总表 + 恢复配方）、ledger/（judged-cmd-final.csv 104 行、judged-dialogs-final.csv 154 行、pending-dialogs.txt 14 行）、tools/（run-chunk/medium-run/wide-run/harvest/book-timeouts2/**refresh-excl**，ROOT 已指向本树）、logs/（31 份）。
- `project/notes/testing.md`：「hardender 20261231-r2 锚」节（批量杀灭转换、refresh-excl 纪律、unviable 吞并修复、proptest 域越界判别、几何缺陷登记锚、dialogs 面画像、滤选面命名陷阱）。
- `project/notes/mutation-equivalences.md`：「cmd.rs 全判收官轮」节（3 条等价论证含失效条件）+ INDEX 行更新。
- `project/notes/INDEX.md`：mutation-equivalences 行更新。
- `project/handoff.md`：本文件。features/、qa/、mission/、产品源码零改动。

### 验证证据
| 验证项 | 结果 | 命令/依据 |
|---|---|---|
| 基线（开工前） | cargo test --bin ezr **1525P/0F**（383.5s，与上游恒等） | interim/logs/test-baseline.log |
| cmd.rs 全判 | 104/104：caught 101 + equivalence 3，零非等价幸存；12:5 false 手工注入三态实证（24P→3F→24P）+ 工具账 caught | ledger/judged-cmd-final.csv + logs/chunk-cmd2-c1..c5/r2a/r2b/medium-cmd-eq1 |
| dialogs.rs 首扫 | 154/154：caught 138 + unviable 2 + pending 14 | ledger/judged-dialogs-final.csv + logs/chunk-dlg-c1..c7/m2..m4 |
| 属性独立命令 | **13P/0F**（域修正后） | logs/test-prop2.log |
| 收尾门 | fmt --check 0；clippy --tests 0 警告 0 错误；cargo test --bin ezr **1549P/0F**（384.2s） | logs/fmt-check2.log、clippy-tests.log、test-final-bin2.log |
| 零改动证明 | pristine cmp：差异仅 cmd_hard.rs（新增）、mod.rs（+3 挂载行）、property_tests.rs（生成器域）、regressions（-1 行）——全部测试侧，产品源（含 libtorrent）逐字节零差异 | 对话内 diff 记录（pristine 备份属会话级） |
| DRY | PMD CPD 7.14.0 exit 4（有克隆属正常），原始账 485 组存档 | interim/logs/pmd-cpd.csv |

### 对账口径
- bin 单测：开工 1525P/0F → 收尾 1549P/0F（差 = 本轮 24 条新杀灭测试，恒等增量）。
- 变异口径：bin 单元面（--bin ezr）为被测命令；中面阶梯口径沿袭（任何比窄面宽的面上的 caught/timeout 即终局杀灭证据，只有 MISSED 才升面）；本轮 dialogs pending 14 点已完成窄面+dialog 面双 MISSED，下一升面 = app 面。
- cmd.rs 上轮 prose「caught 32 + pending 17」与账本（31+18）的计数笔误以本轮账本为准（18 pending 已全部闭账）。

### 待办与待批（遗留问题清单——全部列明责任角色）
1. **产品几何缺陷：MultiLineBuf up() 视觉行驻留**：零宽字符恰落 wrap 边界时 up() 不进（行尾/次行首共享 char offset 的边界归属歧义）。最小复现 = `MultiLineBuf lines=["\u{fe00}⺀"], wrap=true, tw=1`，to_last 后 up() 不降低视觉行（原始 proptest 回归锚 cc 39e1bc230f7e824ca11777673be4498075eeeaab7bc68aa215ce61b198b70bec 已存 notes/testing.md）。真实 UI 可达（零宽字符被 wrap 排到行尾预算边界）。修复方向 = move_to_visual_row 落点同视觉行时再回退一格，或 cursor_visual 边界归属改行首侧；修复后以该复现做杀灭回归——**six-pack/coder**（geometry 行为修复），修复后 **six-pack/QA** 复归。
2. **dialogs.rs 14 点 pending-adjudication 升面裁决**（清单 `interim/hardender-20261231-r2/ledger/pending-dialogs.txt`：register_new_task 166:17、checksum_from_input 198:62×2、prefill_dialog delete-field 255..259 五点、dlg_finish_add 352:81×2、dlg_activate_delete 406:13、remove_task 432:48、delete_task_files 447:9、parse_speed_num_token 46:23）→ app 面（`FACEARGS="-- app" medium-run.sh`，约 5 窗）或宽面（--timeout 480）；MISSED 落定后杀灭测试或等价论证——**six-pack/hardender**（恢复配方 = interim/README 第三节）。
3. **其余 8 登记文件变异推进未开工**（mouse 265 / textfield 257 / ui-bt_dialog 197 / download 156 / tick 141 / dialog_keys 138 / writer 109 / bt_dialog 域 238 / popups 域 168，约 1835 点）——**six-pack/hardender**（快面优先排程；本轮快面实测：cmd 类 ~25 点/570s 窗，dialogs 类 ~25 点/窗首扫 + dialog 面升级 ~8 点/窗）。
4. **CRAP 复跑**（上轮账保持有效，本轮产品源零改动；llvm-cov 插桩管线 + crap_calc.py 需按 notes/testing.md「工具口径」节重建，crap_calc.py 属会话级未随 interim 流转）——**six-pack/QA**（下一轮顺带）或 **six-pack/hardender** 续跑轮；另：新增 cmd_hard.rs 24 测自身的 CRAP/DRY 未评估（engineering.md「新增强化测试自身也要过 DRY/CRAP」）——同责。
5. **DRY 产品纯克隆对划界分账**（原始 485 组含产品↔测试镜像对；上轮划界脚本未流转；与登记基线 111 组对账需同口径分账）——**six-pack/QA**（下一轮顺带，CSV 已存 interim/logs/pmd-cpd.csv）。
6. **workspace 全量回归复跑**（预期 3348P + 本轮 24 = 3372P/0F/4S 拨正总账；bin 1549P/0F 本轮已两次实跑）——**six-pack/QA**（下一轮顺带）。
7. **arch_check 例行确认**：本轮产品源零改动（pristine cmp 在案），26 规则面不受影响——**six-pack/QA**（下一轮顺带复跑作例行确认）。
8. **QA 文档 prose 漂移（沿袭）**：qa/01-persistence-config-qa.md QA-PC-15 行记「popups.rs 读 app.cfg」，读取点已迁 trackers_win.rs——**six-pack/QA 或 specifier**。
9. **沿袭登记项**（低 cov 环境边界模块、沙箱 S×5、REG(cov=1)×4、DRY 111 组、wk44 面序敏感）：已裁决定案，无需动作。
10. 无阻塞、无未决澄清、无待批项。

### 交接四要素（hardender SKILL）
1. **本地验证命令清单**（按序）：`cargo fmt --check` → `cargo clippy --tests`（本轮改动面 = cmd_hard/mod.rs/property_tests.rs；全量 --all-targets 沿 coder 20261230 账 0/0）→ `cargo test --bin ezr`（**1549P/0F**）→ 加固套件逐目标：`cargo test --test <名>`（planner_hard/bt_vocab_hard/checksum_hard/chunk_plan_hard/config_fallback_hard/engine_rate_hard/namegen_hard/speed_evict_hard/speed_window_hard/timefmt_hard，568P/0F 沿袭本轮零改动）→ `cargo test --bin ezr property_tests::prop_ml`（属性独立命令，**13P/0F**）→ `bash scripts/arch_check.sh`（26 规则，本轮零产品改动未跑、QA 轮例行确认）→ CRAP/DRY 口径见待办④⑤。
2. **会话运行时产物位置与复现**：共享变异 target `.work/tmp/mutants-target/`（会话级不进归档，重建 = 预热一次 `cargo test --bin ezr --no-run`）；账本快照 `.work/ledger-snapshots/`（会话级）；权威账本与复现工具已复制进 `project/interim/hardender-20261231-r2/`（随归档流转，runner ROOT 常量改一行）；pristine 备份 `.work/tmp/pristine/`（会话级）。
3. **feature 注释块与差分复用**：本轮零 .feature 改动，无 stamp/manifest 面（APS 未装）。
4. **等价突变体清单及失效条件**：`project/notes/mutation-equivalences.md`——本轮新增 cmd.rs 3 条（20:9/21:9 首字符蕴含同簇析取项：失效 = 析取链增删换序或消费方改非归一化判断；157:13 冗余显式初始化同基座默认：失效 = Dialog::blank() kind 变更或 prefill_dialog 改基座）；历轮 planner 185:38、worker 25:5、textfield 7 + bt_tree 2 + popups/pieces 2 + worker 13 条沿袭有效。

### 移交建议
- 操作者显式决定下一步（宪法「不自动流转」）。变异加固余量尚大（dialogs 14 pending + 8 文件 ≈ 1849 点），**建议续跑 `bin/swarm begin six-pack/hardender`**（以上游交接 = 本文件 + interim/README 第三节配方推进待办 2/3）；**待办①（产品几何缺陷）宜先 `bin/swarm begin six-pack/coder`** 修复后再续加固；若需行为面总账拨正可先 `bin/swarm begin six-pack/QA`（复跑 workspace + 27 套件 + CRAP/DRY 分账，先按 notes/environment.md 装机 bb/APS，顺带销待办 4/5/6/7）。
- 全新沙箱恢复路径：本归档 tarball 解包（注意 packaging.md「覆盖解压过期文件」先对清单）落位 `/home/z/swarm-ezr2`（notes/environment.md「仓库落位路径」纪律，符号链接桥方案有效）→ 按其环境节重建工具链（钉版 nightly-2026-12-20 + cargo-mutants 27.1.0）→ 以本 handoff 为上游交接内容 begin 下一角色。
