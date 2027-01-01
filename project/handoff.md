# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/hardender（20270101 轮：dialogs.rs 14 pending 全闭账 + dialog_keys/mod.rs 全判收官 + routing.rs 首扫 + 11 杀灭测试 + 2 等价论证）**
> 路径：specifier → coder 四轮 → cleaner → architect → hardender 20261224..26-2 ✓ → hardender 20261227（中断保存）→ hardender 20261228 → hardender 20261228-2 ✓ → QA 20261228 ✓ → specifier 20261229 ✓ → coder 20261229 ✓ → specifier 20261229-2..4 ✓ → QA 20261229 ✓（收口轮）→ cleaner 20261230 r1..r4 ✓ → architect 20261230 ✓ → specifier 20261230 ✓（遗留裁决轮）→ coder 20261230 ✓（缝合线执行轮）→ hardender 20261231（部分完成）→ hardender 20261231 续跑 ✓（worker 收官 + cmd 半程）→ hardender 20261231-r2 ✓（cmd 收官 + dialogs 首扫）→ **本轮 hardender 20270101 ✓（dialogs 14 pending 全闭账 + dialog_keys/mod.rs 138 全判收官零幸存 + dialog_keys/routing.rs 136 首扫余 27 pending + 11 杀灭测试 + 2 等价论证；余量移交，见二待办）**
> 会话：six-pack-hardender-20270101（上游交接 = 上一 handoff + 操作者 chat 指令「执行 six-pack/hardender…自行决策解决遗留问题；不要并发执行，不要后台执行；遗留问题写明责任角色；完成后 complete 并复制产物到 /home/z/my-project/download/；部分完成时中间文件入临时文件夹随产物打包、handoff 写明恢复方法」）
> 环境：本会话全新沙箱重建（notes/environment.md 全流程）：**TUNA dated dist 2026-12-20**（rsproxy 布局本轮漂移 404，TUNA 8.4MB/s 全场第一）+ 钉版 nightly-2026-12-20（rustc 1.103.0-nightly 1e69bab43，与基线逐字同 commit）+ ~/.cargo/config.toml 紧凑 rustflags + rust-lld 桥 + **cargo-mutants 27.1.0 走 `cargo install --locked`**（GitHub release 资产页/api.github.com 本轮 404/403 漂移，crates.io 索引通，1m31s 装毕）。bb/APS 未装（本轮零 .feature 改动）；PMD 未装（DRY 账沿袭 r2）。仓库落位 /home/z/my-project/swarm-ezr2 + 符号链接桥 /home/z/swarm-ezr2。执行形态：j=1 顺序前台 570s 块窗，共享 CARGO_TARGET_DIR=.work/tmp/mutants-target。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎（MDM 移植）+ BT 引擎（libtorrent crate 协议核心）+ TUI）。需求权威 = `mission.md` + `mission/phase-01..05.md`；ezr 不做旧版本兼容。
- ezr-demo：仓内演示原型（永久豁免六包各角色）。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| 历轮至 hardender 20261231-r2 | 规格三层 + 产品全量实现 + 修复族 + 测试 + 三层同步 + planner/worker/cmd 全判 + dialogs 首扫 + 10 加固目标挂载 + cmd_hard 24 测 | 已交付（归档沿袭） | 上游基线 1549P/0F（bin）、fmt/clippy 0/0、dialogs 余 14 pending |
| **hardender 20270101（本轮）** | ①**dialogs.rs 14 pending 全闭账**：12 点杀灭（新 `src/app/dialogs_hard.rs` 10 测，in-src 挂载 app/mod.rs +3 行）+ 2 点等价（46:23 parse 失败收敛、166:17 防御性门冗余，三面 MISSED 证据齐，见 notes/mutation-equivalences.md）；②**dialog_keys/mod.rs 138/138 全判收官**：137 caught + 1 unviable（25:5 Default 替换型），零非等价幸存，尾部 cfg(test) 追加 1 杀灭测（--list 零位移已证）闭 401:13/429:9/429:12 三点；③**dialog_keys/routing.rs 136/136 首扫收官**（登记滞后文件，r2 登记后新出现）：108 caught + 1 unviable + 31 MISSED → dialog 面升级 4 caught → 余 27 pending 待 app 面；④正本 `interim/hardender-20270101/`（README 账目+恢复配方 + ledger 3 件 + pending-rt.txt + tools 11 件 + logs 37 份）+ notes 两文件增补 | 本轮收口（变异推进部分完成） | 开工基线 **1549P/0F**（383.6s，与上游恒等）→ 收尾 **1560P/0F**（383.9s，+11 杀灭测试恒等增量）；属性独立命令 13P/0F；fmt --check 0；clippy --tests 0/0；pristine cmp：产品源逐字节零差异（差异仅 dialogs_hard.rs 新增 + app/mod.rs 挂载 3 行 + dialog_keys/mod.rs 尾部 +16 行，全部测试侧） |

### 遗留受限项（当前有效）
- **沿袭登记（环境边界类）**：main.rs/nat.rs/sentinel.rs/evt.rs/engine/mod.rs:528/tick.rs:33 低 cov 低 comp 项、沙箱类 S×5（QA-PL-02-LOCALNET/QA-HT-10/QA-AB-07/QA-AL-07/QA-MG-07）、REG(cov=1)×4、DRY 残余组 111（无产品源纯克隆对）、变异点 >100 十三文件登记不拆——均维持登记。
- **bb/APS 未装**（沿袭）：本轮零 .feature 改动，软 Gherkin 变异无对象。
- **wk44 面序敏感**（沿袭）：子集面复跑遇 `wk44_request_unproven_copy_awaits_only_on_200` 红按面序敏感归因，不当回归修。
- **CRAP/DRY 本轮未复跑**（时间预算边界，沿袭）：llvm-cov 插桩管线 + crap_calc.py + PMD CPD 均未装机；本轮产品源零改动（测试侧除外）→ 上轮 CRAP/DRY 账保持有效；见待办④⑤。
- **PMD CPD 7.14.0→7.16.0 口径**（沿袭 r4）：产品纯克隆对划界分账未做，见待办⑤。

### 实现定义值登记
- 三判据阈值维持 D67；leech_ban_minutes 默认 60；allowed fast k=10 沿袭。
- 本轮零新增实现定义值（产品源零改动）。

## 二、当前产出情况

### 本会话产物清单
- `project/ezr/src/app/dialogs_hard.rs`（新增，10 杀灭测试闭 dialogs.rs 12 点）+ `project/ezr/src/app/mod.rs`（+3 行挂载）。
- `project/ezr/src/app/dialog_keys/mod.rs`（尾部 cfg(test) 区追加 1 杀灭测试，闭 401:13/429:9/429:12；产品代码区零改动，--list 138 名单逐字节恒等）。
- `project/interim/hardender-20270101/`：README（账目总表 + 恢复配方第三节）、ledger/（judged-dialogs-upgrade.csv 52 行、judged-dk-final.csv 138 行、judged-rt-first.csv 136 行、pending-rt.txt 27 行）、tools/（run-chunk/medium-run/wide-run/harvest/refresh-excl/book-timeouts2 + 5 份 -F/-E 正则）、logs/（37 份：基线门禁 + 三文件全部分块窗日志）。
- `project/notes/testing.md`：「hardender 20270101 锚」节（cargo-mutants -E 分阶段语义、runner 形态差异、-F 元字符/尾随空格陷阱、field-deletion 账目纪律、dialog_keys 面画像、路由私有 fn 杀灭测试入口、rest 8 文件面画像、账目锚）。
- `project/notes/mutation-equivalences.md`：「dialogs.rs pending 14 点闭账轮」节（2 条等价论证含失效条件 + 杀灭测试面锚）+ INDEX 行更新。
- `project/handoff.md`：本文件。features/、qa/、mission/、产品源码（非测试区）零改动。

### 验证证据
| 验证项 | 结果 | 命令/依据 |
|---|---|---|
| 基线（开工前） | cargo test --bin ezr **1549P/0F**（383.6s，与上游恒等） | interim/logs/test-baseline.log |
| dialogs.rs 14 pending 闭账 | 12 caught（杀灭测试落地后窄面复判）+ 2 等价（三面 MISSED：窄面/dialog 面 r2 账 + app 面 chunk-dlg-app1..4） | ledger/judged-dialogs-upgrade.csv + logs/chunk-dlg-app*/kill* |
| dialog_keys/mod.rs 全判 | 138/138 = caught 137 + unviable 1，零幸存；--list 零位移 diff 恒等 | ledger/judged-dk-final.csv + logs/chunk-dk1..6/up1/up2/kill2/429 + list-dk-before.txt |
| routing.rs 首扫 | 136/136 = caught 108 + unviable 1 + 31 MISSED → dialog 面 +4 → **27 pending** | ledger/judged-rt-first.csv + pending-rt.txt + logs/chunk-rt1..6/up1/up2 |
| 收尾门 | fmt --check 0；clippy --tests 0/0；cargo test --bin ezr **1560P/0F**（383.9s）；属性独立命令 **13P/0F** | logs/fmt-final.log、clippy-final.log、test-final-bin.log、test-prop.log |
| 零改动证明 | pristine cmp：产品源逐字节零差异；差异仅 dialogs_hard.rs（新增）、app/mod.rs（+3 挂载）、dialog_keys/mod.rs（尾部测试 +16 行）——全部测试侧 | 对话内 diff 记录（pristine 备份 .work/tmp/pristine 属会话级） |

### 对账口径
- bin 单测：开工 1549P/0F → 收尾 1560P/0F（差 = 本轮 11 条杀灭测试，恒等增量：dialogs_hard 10 + dialog_keys 1）。
- 变异口径：bin 单元面（--bin ezr）为被测命令；中面阶梯口径沿袭（任何比窄面宽的面上的 caught/timeout 即终局杀灭证据，只有 MISSED 才升面）；routing.rs 27 pending 已完成窄面 + dialog 面双 MISSED，下一升面 = app 面。
- dialogs.rs 总账 = r2 正本 154 行（140 caught + 2 unviable + 2 等价）+ 本轮 upgrade 账覆盖 14 pending 判定更新，闭账态 = **caught 140 + unviable 2 + equivalence 2 = 154，零非等价幸存**。
- unwanted 复判说明：dialogs 254/503..515/526/527 与 dk/rt 的 field-deletion 在本轮窗内被复判（-E 对 StructFieldDeletion 无效），判定与历轮一致（512/526 窄面 MISSED 复现为 r2 窄面同形态，dialog 面 3 caught 闭账）。

### 待办与待批（遗留问题清单——全部列明责任角色）
1. **dialog_keys/routing.rs 27 点 pending-adjudication 升面裁决**（清单 `interim/hardender-20270101/ledger/pending-rt.txt`；其中 130:19 `<`→`>`、137:43 `&&`→`||`（同在 speed_display_absorbs）、167:9 Enter|Esc 臂删除三点已 dialog 面双 MISSED，优先级最高）→ app 面（`FACEARGS="-- app" medium-run.sh`，约 3 点/窗）或宽面；MISSED 落定后杀灭测试（追加 dialog_keys/mod.rs 尾部 cfg(test) 区、经 on_dialog_key 全链驱动保零位移）或等价论证——**six-pack/hardender**（恢复配方 = interim/hardender-20270101/README 第三节）。
2. **其余 7 登记文件变异推进未开工**（mouse 265 / textfield 257 / ui-bt_dialog 197 / download 156 / tick 141 / writer 109 / bt_dialog 域 238 / popups 域 168，约 1697 点；面画像实测见 notes/testing.md「hardender 20270101 锚」rest 文件条——textfield/popups/writer 覆盖极薄，首扫前先备杀灭测试预算；tick/download 面慢排程置后）——**six-pack/hardender**。
3. **产品几何缺陷：MultiLineBuf up() 视觉行驻留（沿袭 r2 待办①，未动）**：零宽字符恰落 wrap 边界时 up() 不进；最小复现与修复方向见 r2 handoff 待办①与 notes/testing.md「产品几何缺陷登记锚」——**six-pack/coder**（geometry 行为修复），修复后 **six-pack/QA** 复归。
4. **CRAP 复跑 + 本轮新增强化测试自身 CRAP/DRY 未评估**（沿袭 + 本轮新增：cmd_hard 24 测沿袭未评估，本轮新增 dialogs_hard 10 测 + dialog_keys 1 测同病；llvm-cov 插桩管线 + crap_calc.py + PMD 需按 notes/testing.md「工具口径」节重建，均属会话级未随 interim 流转）——**six-pack/QA**（下一轮顺带）或 **six-pack/hardender** 续跑轮。
5. **DRY 产品纯克隆对划界分账**（沿袭 r2：原始 485 组含产品↔测试镜像对，与登记基线 111 组对账需同口径分账，CSV 已存 interim/hardender-20261231-r2/logs/pmd-cpd.csv；本轮测试侧新增 11 测会引入测试面克隆增量，划界时一并计）——**six-pack/QA**（下一轮顺带）。
6. **workspace 全量回归复跑**（预期 3372P + 本轮 11 = 3383P/0F/4S 拨正总账；bin 1560P/0F 本轮已两次实跑）——**six-pack/QA**（下一轮顺带）。
7. **arch_check 例行确认**：本轮产品源零改动（pristine cmp 在案），26 规则面不受影响——**six-pack/QA**（下一轮顺带复跑作例行确认）。
8. **QA 文档 prose 漂移（沿袭）**：qa/01-persistence-config-qa.md QA-PC-15 行记「popups.rs 读 app.cfg」，读取点已迁 trackers_win.rs——**six-pack/QA 或 specifier**。
9. **沿袭登记项**（低 cov 环境边界模块、沙箱 S×5、REG(cov=1)×4、DRY 111 组、wk44 面序敏感）：已裁决定案，无需动作。
10. 无阻塞、无未决澄清、无待批项。

### 交接四要素（hardender SKILL）
1. **本地验证命令清单**（按序）：`cargo fmt --check` → `cargo clippy --tests`（本轮改动面 = dialogs_hard/mod.rs 挂载/dialog_keys mod.rs 尾部；全量 --all-targets 沿 coder 20261230 账 0/0）→ `cargo test --bin ezr`（**1560P/0F**）→ 加固套件逐目标：`cargo test --test <名>`（planner_hard/bt_vocab_hard/checksum_hard/chunk_plan_hard/config_fallback_hard/engine_rate_hard/namegen_hard/speed_evict_hard/speed_window_hard/timefmt_hard，568P/0F 沿袭本轮零改动）→ `cargo test --bin ezr property_tests::prop_ml`（属性独立命令，**13P/0F**）→ `bash scripts/arch_check.sh`（26 规则，本轮零产品改动未跑、QA 轮例行确认）→ CRAP/DRY 口径见待办④⑤。
2. **会话运行时产物位置与复现**：共享变异 target `.work/tmp/mutants-target/`（会话级不进归档，重建 = 预热一次 `cargo test --bin ezr --no-run`，冷重建 ~90s）；账本快照 `.work/ledger-snapshots/`（会话级，**unviable 行以快照为准**——previously_caught 吞并陷阱每窗复发）；权威账本与复现工具已复制进 `project/interim/hardender-20270101/`（随归档流转，runner ROOT 常量已指向本树无需改）；pristine 备份 `.work/tmp/pristine/`（会话级）。
3. **feature 注释块与差分复用**：本轮零 .feature 改动，无 stamp/manifest 面（APS 未装）。
4. **等价突变体清单及失效条件**：`project/notes/mutation-equivalences.md`——本轮新增 dialogs.rs 2 条（46:23 parse 失败收敛：失效 = 下游 parse 移除/换解析或新增绕过守卫的调用方；166:17 防御性门冗余：失效 = register_new_task 新调用方推 done 组任务或 filtered 分组/set_filter 早退语义变更）；历轮 planner 185:38、worker 25:5、cmd 20:9/21:9/157:13、textfield 7 + bt_tree 2 + popups/pieces 2 + worker 13 条沿袭有效。

### 移交建议
- 操作者显式决定下一步（宪法「不自动流转」）。变异加固余量尚大（routing 27 pending + 7 登记文件 ≈ 1724 点），**建议续跑 `bin/swarm begin six-pack/hardender`**（以上游交接 = 本文件 + interim/hardender-20270101/README 第三节配方推进待办 1/2）；**待办③（产品几何缺陷，沿袭）宜先 `bin/swarm begin six-pack/coder`** 修复后再续加固；若需行为面总账拨正可先 `bin/swarm begin six-pack/QA`（复跑 workspace + 27 套件 + CRAP/DRY 分账，先按 notes/environment.md 装机 bb/APS，顺带销待办 4/5/6/7）。
- 全新沙箱恢复路径：本归档 tarball 解包（注意 packaging.md「覆盖解压过期文件」先对清单）落位 `/home/z/swarm-ezr2`（notes/environment.md「仓库落位路径」纪律，符号链接桥方案有效）→ 按其环境节重建工具链（TUNA dated dist 2026-12-20 钉版 nightly-2026-12-20 + cargo-mutants 27.1.0，GitHub 资产通道漂移时走 `cargo install --locked`）→ 以本 handoff 为上游交接内容 begin 下一角色。
