# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/hardender（20270101-5 轮：ui/bt_dialog 63 未判续跑收官 197/197 + 53 missed 杀灭全灭 + bt_dialog 域 51 missed 处置收官（confirm 148/magnet 47/tree 43 全部零非等价幸存）+ 慢面 download.rs 首扫起步 26/156）**
> 路径：specifier → coder 四轮 → cleaner → architect → hardender 20261224..26-2 ✓ → hardender 20261227（中断保存）→ hardender 20261228 → hardender 20261228-2 ✓ → QA 20261228 ✓ → specifier 20261229 ✓ → coder 20261229 ✓ → specifier 20261229-2..4 ✓ → QA 20261229 ✓（收口轮）→ cleaner 20261230 r1..r4 ✓ → architect 20261230 ✓ → specifier 20261230 ✓ → coder 20261230 ✓ → hardender 20261231（部分完成）→ 20261231 续跑 ✓ → 20261231-r2 ✓ → hardender 20270101 ✓ → -2 ✓ → -3 ✓ → **本轮 hardender 20270101-5 ✓（ui/bt_dialog 全判收官 + bt_dialog 域三文件收官 + download.rs 首扫起步移交，见二待办）**
> 会话：six-pack-hardender-20270101-5（上游交接 = 上一 handoff + 操作者 chat 指令「执行 six-pack/hardender…遇到问题在合理和正确的前提下自行决策解决遗留问题；不要并发执行不要后台执行；遗留问题写明责任角色；完成后 complete 并复制产物到 /home/z/my-project/download/；部分完成时中间文件入临时文件夹随产物打包、handoff 写明恢复方法」）
> 环境：全新沙箱重建（notes/environment.md 全流程）：**rsproxy dated dist 2026-12-20**（清单 TOML 验证 + rustc 1.103.0-nightly 1e69bab43 与基线逐字同 commit）+ ~/.cargo/config.toml rsproxy sparse + 紧凑 rustflags（-Zunstable-options/-Clinker-features=+lld）+ rust-lld 桥 ~/.local/bin/ld.lld + **cargo-mutants 27.1.0**（cargo install --locked 1m33s）。bb/APS 未装（本轮零 .feature 改动）；PMD 未装（DRY 账沿袭，见受限项）。仓库落位 /home/z/my-project/swarm-ezr2 + 符号链接桥 /home/z/swarm-ezr2。执行形态：j=1 顺序前台 570s 块窗（全程无并发无后台），共享 CARGO_TARGET_DIR=.work/tmp/mutants-target，账本三件套（harvest/fix-unviable/refresh-excl）每窗必跑。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎（MDM 移植）+ BT 引擎（libtorrent crate 协议核心）+ TUI）。需求权威 = `mission.md` + `mission/phase-01..05.md`；ezr 不做旧版本兼容。
- ezr-demo：仓内演示原型（永久豁免六包各角色）。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| 历轮至 hardender 20270101-4 | 规格三层 + 产品全量实现 + 修复族 + 测试 + 三层同步 + 二十文件全判/首扫账（mouse/bt_dialog 域三文件/ui·bt_dialog 134/197） | 已交付（归档沿袭） | 上游基线 1598P/0F（bin） |
| **hardender 20270101-5（本轮）** | ①**ui/bt_dialog.rs 全判收官**：63 未判四窗扫完（47c+15m+1u）→ 53 missed 杀灭复判全灭（ub1k exit 0）→ **197/197 = 179c + 18u + 0 missed**；②**bt_dialog 域 51 missed 处置收官**：confirm 22 → 21 杀灭 + 1 timeout 检出、magnet 23 → 22 杀灭 + 1 等价（87:13）、tree 6 → 6 杀灭 → 域三文件全部零非等价幸存；③**慢面 download.rs 首扫起步 26/156**（9c+3t+8m+6u，130 未判移交）；④正本 `interim/hardender-20270101-5/`（README 账目+恢复配方、ledger 5 份+remaining 2 份、tools、logs 39 份）+ notes/testing.md 增补 4 条 + notes/mutation-equivalences.md 增补「bt_dialog 域闭账轮」节 | 本轮收口（变异推进部分完成——download.rs 130 未判 + tick.rs 未开工移交） | 开工基线 **1598P/0F**（385.86s 上游恒等）→ 收尾 **1625P/0F**（388.70s，+27 杀灭测试恒等增量）；属性独立命令 13P/0F；fmt --check 0；clippy --tests 0/0；git diff 纯追加 778 行/0 删除（产品代码区零改动）；--list 6465 恒等 |

### 遗留受限项（当前有效）
- **沿袭登记（环境边界类）**：main.rs/nat.rs/sentinel.rs/evt.rs/engine/mod.rs:528/tick.rs:33 低 cov 低 comp 项、沙箱类 S×5（QA-PL-02-LOCALNET/QA-HT-10/QA-AB-07/QA-AL-07/QA-MG-07）、REG(cov=1)×4、DRY 残余组 111（无产品源纯克隆对）、变异点 >100 登记文件不拆——均维持登记。
- **bb/APS 未装**（沿袭）：本轮零 .feature 改动，软 Gherkin 变异无对象。
- **wk44 面序敏感**（沿袭）：子集面复跑遇 `wk44_request_unproven_copy_awaits_only_on_200` 红按面序敏感归因，不当回归修。
- **CRAP/DRY 本轮未复跑**（沿袭，时间预算边界）：llvm-cov 插桩管线 + crap_calc.py + PMD CPD 均未装机；本轮产品源零改动（测试侧除外）→ 上轮 CRAP/DRY 账保持有效；本轮测试侧 +778 行的克隆增量与 27 条新测自身 CRAP/DRY 待 QA 轮评估，见待办⑤⑥。
- **popups 域登记口径差**（沿袭）：登记「popups 域 168」为 cleaner r2 域聚合口径，实测分文件 65 为准；两文件已全判收官，口径差仅登记。
- **RAG 索引未持久**：.work/rag 属会话级运行态，本轮已建（269 文件/2720 分块）并随 complete 清除；下一会话按宪法第一章重建。

### 实现定义值登记
- 三判据阈值维持 D67；leech_ban_minutes 默认 60；allowed fast k=10 沿袭。
- 本轮零新增实现定义值（产品源零改动）。

## 二、当前产出情况

### 本会话产物清单
- `project/ezr/src/ui/bt_dialog.rs`（测试 mod 追加 6 测：几何/热区/焦点样式/滚动钳制/小尺寸边界）
- `project/ezr/src/app/bt_dialog/confirm.rs`（尾部 cfg(test) mod 12 测）/ `magnet.rs`（4 测）/ `tree.rs`（5 测）——四文件 git diff 纯追加 778 行/0 删除，产品代码区零改动（--list 6465 恒等佐证测试区追加零位移）。
- `project/interim/hardender-20270101-5/`：README（账目总表 + 恢复配方第三节）、ledger/（judged-ub1-final/cf1-final/mg1-final/tr1-final + judged-dl1-partial + remaining-dl1.txt + remaining-tick-total.txt）、tools/（run-chunk/harvest/fix-unviable/refresh-excl/medium-run/wide-run/book-timeouts2，ROOT 已指向本树）、logs/（39 份）。
- `project/notes/testing.md`：「hardender 20270101-5 锚」4 条（`||` 名单拆列陷阱、重复绘制掩蔽面、as u32 截断等价分析、域收官账本归并纪律）。
- `project/notes/mutation-equivalences.md`：「bt_dialog 域闭账轮」节（magnet 87:13 等价登记 + 单配置杀灭配方 + 中面运行时陷阱）。
- `project/handoff.md`：本文件。features/、qa/、mission/、产品源码（非测试区）零改动。

### 验证证据
| 验证项 | 结果 | 命令/依据 |
|---|---|---|
| 基线（开工前） | cargo test --bin ezr **1598P/0F**（385.86s，与上游恒等） | interim/logs/test-baseline.log |
| ui/bt_dialog 续跑 63 | 四窗全判（s1..s4：+17/+18/+18/+10，remaining 63→0） | logs/log-ub1-s1..s4 + ledger/judged-ub1-final.csv |
| ui/bt_dialog 53 missed 杀灭 | -E 全判排除复判四窗 **exit 0 全灭**（179c 终账） | logs/log-ub1k-1..4 + ledger/judged-ub1-final.csv |
| bt_dialog 域 51 missed 处置 | confirm 22→21c+1t（cf1k2 exit 0）；magnet 23→22c+1 等价；tree 6→6c（tr1k2 exit 0） | logs/log-cf1k*、log-mg1k*、log-tr1k* + ledger 三 CSV |
| magnet 87:13 中面取证 | 窄面 MISSED + app 面（supervisor --skip wk44 596T）MISSED + 值级证明 → 等价登记 | logs/log-mg1k3-8 + notes/mutation-equivalences.md |
| 收尾门 | fmt --check 0；clippy --tests --bin ezr 0/0；cargo test --bin ezr **1625P/0F**（388.70s）；属性独立命令 **13P/0F** | logs/{clippy-final,test-final-bin,test-prop-final}.log |
| 零改动证明 | git diff：4 文件 +778/-0（纯 cfg(test) 测试区追加）；--list 6465 恒等（测试代码不进变异清单） | git status/diff 在案 |

### 对账口径
- bin 单测：开工 1598P/0F → 收尾 1625P/0F（差 = 本轮 27 条杀灭测试恒等增量）。
- 变异口径：bin 单元面（--bin ezr）为被测命令；中面阶梯口径沿袭（任何比窄面宽的面上的 caught/timeout 即终局杀灭证据，只有 MISSED 才升面）；杀灭测试先于升面（一测一靶，窄面复判收 caught）；等价候选走多面证据 + 书面论证（本轮 1 项：magnet 87:13）。
- 变异总账（六包全量推进态）：**全判收官 24 文件**（历轮 20 + 本轮 ui/bt_dialog 197/197 + confirm 148/148 + magnet 47/47 + tree 43/43）；**download.rs 26/156 部分推进**（9c+3t+8m+6u，130 未判，8 missed pending）；**tick.rs 未开工**（141 点）；bt_dialog 域 + ui 首扫 missed 全部处置归零，**全项目非等价幸存 pending 仅剩 dl1 的 8**。

### 待办与待批（遗留问题清单——全部列明责任角色）
1. **download.rs 续跑 130 未判 + 8 missed pending**：恢复配方 = `interim/hardender-20270101-5/README` 第三节第 2 条（seed 快照 split('|',1) 构造 + -E 全判排除续跑至 remaining=0；8 missed 走杀灭测试或升中面）——**six-pack/hardender**。
2. **tick.rs 首扫未开工**（141 点，面 44 测/66.9s 慢面）——**six-pack/hardender**（README 第三节第 3 条，fresh outdir tk1，排程置后）。
3. **产品几何缺陷：MultiLineBuf up() 视觉行驻留（沿袭，未动）**：零宽字符恰落 wrap 边界时 up() 不进；最小复现与修复方向见 notes/testing.md「产品几何缺陷登记锚」——**six-pack/coder**（geometry 行为修复），修复后 **six-pack/QA** 复归。
4. **CRAP 复跑 + 本轮新增 27 测自身 CRAP/DRY 未评估**（沿袭 + 本轮扩面；llvm-cov 插桩管线 + crap_calc.py + PMD 需按 notes/testing.md「工具口径」节重建，均属会话级未随 interim 流转）——**six-pack/QA**（下一轮顺带）。
5. **DRY 产品/测试克隆分账**（沿袭 r2 口径；本轮测试侧 +778 行克隆增量待计，CSV 基线在 interim/hardender-20261231-r2/logs/pmd-cpd.csv）——**six-pack/QA**（下一轮顺带）。
6. **workspace 全量回归复跑**（预期 3397 + 27 = **3424P/0F** 拨正总账；bin 1625P/0F 本轮已实跑）——**six-pack/QA**（下一轮顺带）。
7. **arch_check 例行确认**：本轮产品源零改动（git diff +778/-0 测试区在案），26 规则面不受影响——**six-pack/QA**（下一轮顺带复跑作例行确认）。
8. **QA 文档 prose 漂移（沿袭）**：qa/01-persistence-config-qa.md QA-PC-15 行记「popups.rs 读 app.cfg」，读取点已迁 trackers_win.rs——**six-pack/QA 或 specifier**。
9. 无阻塞、无未决澄清、无待批项。

### 交接四要素（hardender SKILL）
1. **本地验证命令清单**（按序）：`cargo fmt --check` → `cargo clippy --tests --bin ezr`（0/0）→ `cargo test --bin ezr`（**1625P/0F**）→ 加固套件逐目标：`cargo test --test <名>`（planner_hard/bt_vocab_hard/checksum_hard/chunk_plan_hard/config_fallback_hard/engine_rate_hard/namegen_hard/speed_evict_hard/speed_window_hard/timefmt_hard，568P/0F 沿袭本轮零改动）→ `cargo test --bin ezr property_tests::prop_ml`（属性独立命令，**13P/0F**）→ 本轮新增杀灭测试随 bin 套件内跑（`cargo test --bin ezr bt_dialog` 单验 101P）→ `bash scripts/arch_check.sh`（26 规则，本轮零产品改动未跑、QA 轮例行确认）→ CRAP/DRY 口径见待办④⑤。
2. **会话运行时产物位置与复现**：共享变异 target `.work/tmp/mutants-target/`（会话级不进归档，重建 = 预热一次 `cargo test --bin ezr --no-run`，冷重建 ~2min）；账本快照 `.work/ledger-snapshots/`（会话级，**unviable 行以快照为准**——previously_caught 吞并陷阱每窗复发，fix-unviable.py 每窗 harvest 后必跑）；权威账本与复现工具已复制进 `project/interim/hardender-20270101-5/`（随归档流转，runner ROOT 常量已指向本树无需改）；**共享 target 指纹污染防御**：修产品码后先 touch 再全量回归（历轮实证在案）；**中面取证配方**：FACEARGS=`supervisor -- --skip wk44`（前导 `--` 被工具吞掉 = 全窗假 caught，本轮 20 点假账已作废重取）+ field-deletion 单点取证预置 previously_caught.txt 走 --iterate。
3. **feature 注释块与差分复用**：本轮零 .feature 改动，无 stamp/manifest 面（APS 未装）。
4. **等价突变体清单及失效条件**：本轮**新增 1 项登记**（magnet.rs 87:13「结构体更新语法的死差异」，双面 MISSED + 值级证明，失效条件见 notes/mutation-equivalences.md「bt_dialog 域闭账轮」节）；历轮 textfield/dialog_keys/routing/popups/writer 等价登记全部沿袭有效（`project/notes/mutation-equivalences.md`）。

### 移交建议
- 操作者显式决定下一步（宪法「不自动流转」）。变异加固余量：download.rs 130 未判 + 8 missed + tick.rs 141 ≈ 279 点，**建议续跑 `bin/swarm begin six-pack/hardender`**（以上游交接 = 本文件 + interim/hardender-20270101-5/README 第三节配方推进待办 1/2）；**待办③（产品几何缺陷，沿袭）宜先 `bin/swarm begin six-pack/coder`** 修复后再续加固；若需行为面总账拨正可先 `bin/swarm begin six-pack/QA`（复跑 workspace + 27 套件 + CRAP/DRY 分账，先按 notes/environment.md 装机 bb/APS，顺带销待办 4/5/6/7/8）。
- 全新沙箱恢复路径：本归档 tarball 解包（注意 packaging.md「覆盖解压过期文件」先对清单）落位 `/home/z/my-project/swarm-ezr2`（notes/environment.md「仓库落位路径」纪律，符号链接桥 /home/z/swarm-ezr2 方案有效）→ 按其环境节重建工具链（rsproxy dated 2026-12-20 钉版 nightly-2026-12-20 + cargo-mutants 27.1.0）→ 以本 handoff 为上游交接内容 begin 下一角色。
