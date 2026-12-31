# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/hardender（20261231 续跑轮·worker.rs 全判收官 + cmd.rs 半程）**
> 路径：specifier → coder 四轮 → cleaner → architect → hardender 20261224..26-2 ✓ → hardender 20261227（中断保存）→ hardender 20261228 → hardender 20261228-2 ✓ → QA 20261228 ✓ → specifier 20261229 ✓ → coder 20261229 ✓ → specifier 20261229-2..4 ✓ → QA 20261229 ✓（收口轮）→ cleaner 20261230 r1..r4 ✓ → architect 20261230 ✓ → specifier 20261230 ✓（遗留裁决轮）→ coder 20261230 ✓（缝合线执行轮）→ hardender 20261231（部分完成：planner 全判 + worker 17/129）→ **本轮 hardender 20261231 续跑（worker.rs 129/129 全判收官零幸存 ✓ + 孤儿加固目标 10 文件挂载全绿 ✓ + cmd.rs 50/104 半程；余量移交，见二待办）**
> 会话：six-pack-hardender-20261231 续跑（上游交接 = 上一 handoff + 操作者 chat 指令「执行 six-pack/hardender…解决遗留问题；不要并发执行，不要后台执行；遗留问题写明责任角色；完成后 complete 并复制产物到 /home/z/my-project/download/」）
> 环境：仓库落位 `/home/z/swarm-ezr2`（符号链接桥 → 本会话克隆树）；工具链按 notes/environment.md 重建：rsproxy dated dist 2026-12-20 + 钉版 nightly-2026-12-20（rustc 1.103.0-nightly 1e69bab43，与 architect 轮基线同版 commit）+ ~/.cargo/config.toml 紧凑形 rustflags + rust-lld 桥 + cargo-mutants 27.1.0 预编译直链（GitHub 直连可用）；bb/APS 未装（本轮零 .feature 改动）。执行形态：j=1 顺序前台 570s 块窗（操作者钦定），共享 CARGO_TARGET_DIR=.work/tmp/mutants-target。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎（MDM 移植）+ BT 引擎（libtorrent crate 协议核心）+ TUI）。需求权威 = `mission.md`（v1.88）+ `mission/phase-01..05.md`；ezr 不做旧版本兼容。
- ezr-demo：仓内演示原型（永久豁免六包各角色）。
- 架构评审与裁决报告：`project/architect-review-20261230.md`（四阶段评审 + 三项裁决定案）。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| 历轮至 coder 20261230 | 规格三层 + 产品全量实现 + 修复族 + 测试 + 27 套件全量回归总账 + CRAP/DRY 工具账 + spec 三层同步 + 三项裁决收口 + MultiLineBuf 属性族 13 条 + 缝合线分模块 | 已交付（归档沿袭） | coder 20261230 基线：单测 1525P/0F、点数对账恒等、fmt/clippy 0/0、arch_check 26 全过、workspace 3300P/0F/4S |
| hardender 20261231（部分完成） | planner 全判 + worker 17/129 + planner_hard 挂载 + 账本正本 interim/ | 部分完成 | 1525P/0F 恒等、pristine 零改动 |
| **hardender 20261231 续跑（本轮）** | ①**worker.rs 全判收官 129/129（caught 87 + timeout 31 + unviable 10 + equivalence 1 = 零幸存）**，权威账本 `ledger/judged-worker-final.csv` 129 行；②**待办④收官**：10 个孤儿 hardening 文件补 `[[test]]` 目标声明 + 挂载修复（bt_vocab/checksum/config_fallback 补 model 挂载、engine_rate libtorrent 路径修正）+ house 风格 clippy 允许头，10 目标共 **568P/0F**；③**cmd.rs 半程 50/104**（caught 32 + 宽面真幸存 1 + pending 17）+ 账本/清单；④中面裁决阶梯落地（52 窄面假 missed 全部中面 caught 闭账）；⑤正本 `interim/hardender-20261231/`（README 恢复配方 + ledger 3 件 + tools 6 件 + logs 57 份）+ notes 两文件增补 | 本轮收口 | 开工基线 **1525P/0F（382.3s）** → 收尾 bin 复跑 **1525P/0F 恒等（382.9s）**；fmt --check 0；clippy --tests **0/0**；pristine 零改动证明 `diff -r` src 与 libtorrent/src 均 0 差异 |

### 遗留受限项（当前有效）
- **沿袭登记（环境边界类）**：main.rs/nat.rs/sentinel.rs/evt.rs/engine/mod.rs:528/tick.rs:33 低 cov 低 comp 项属「不适合测试环境的模块」边界形态，非回归。沙箱类 S 项（QA-PL-02-LOCALNET/QA-HT-10/QA-AB-07/QA-AL-07/QA-MG-07）沿袭。
- **REG(cov=1) 登记口径 4 条**（multiline.rs:22、dialog_keys:360、config.rs:730、app/mod.rs:639）——维持登记。
- **变异点 >100 十三文件登记不拆**（模块边界口径）——本轮仅变异推进，未拆分。
- **DRY 残余组 111**（无产品源纯克隆对）：登记口径，无需动作。
- **环境面**：bb/APS 未装（零 .feature 改动无需求）；QA 套件复跑需求出现时按 notes/environment.md 装机。
- **wk44 面序敏感**（本轮新增登记，见 notes/testing.md）：`wk44_request_unproven_copy_awaits_only_on_200` 3s 贴边断言在子集面/单跑红、全量语境绿（冷进程首请求慢路径，全量两次 1525P/0F 佐证非产品回归）——小面复跑遇此红按面序敏感归因，不当回归修。

### 实现定义值登记
- 三判据阈值维持 D67；leech_ban_minutes 默认 60；allowed fast k=10 沿袭。
- 本轮零新增实现定义值（零产品改动；加固测试挂载与工具面改动不属实现定义值）。

## 二、当前产出情况

### 本会话产物清单
- `project/ezr/Cargo.toml`：新增 10 个 `[[test]]` 目标声明（加固套件入口）。
- `project/ezr/tests/hardening/`：bt_vocab_hard/checksum_hard/config_fallback 补 model 挂载行；engine_rate_hard 修 libtorrent 挂载路径；9 文件补 house 风格 clippy 允许头（产品源零改动）。
- `project/interim/hardender-20261231/`：README（账目总表 + 恢复配方）、ledger/（judged-worker-final.csv 129 行、judged-cmd-final.csv 50 行、remaining-cmd.txt 54 行、judged-planner-final.csv 沿袭）、tools/（run-chunk/medium-run/wide-run/harvest/book-timeouts×2，ROOT 常量为上会话路径复用时改一行）、logs/（57 份：chunk-w4..w17、chunk-c1..c2、medium-m1..m8/cm1..cm2、wide、面校准、基线、fmt/clippy、pristine-diff-r2）。
- `project/notes/testing.md`：「hardender 20261231 续跑轮锚」节（宽面 timeout 下限 480、中面裁决阶梯、wk44 面序敏感、StructFieldDeletion 恒入扫描、previously_caught 吞并 unviable、worker/cmd 账目口径）。
- `project/notes/mutation-equivalences.md`：「worker.rs 全判收官轮」节（零新增等价 + 账目锚 + 裁决②终审 + cmd 12:5 待处置登记）。
- `project/handoff.md`：本文件。
- features/、qa/、mission/、runners/、harness/、产品源码零改动（pristine diff=0 证明）。

### 验证证据
| 验证项 | 结果 | 命令/依据 |
|---|---|---|
| 基线（开工前） | cargo test --bin ezr **1525P/0F**（382.3s） | logs/test-baseline.log |
| worker.rs 全判 | 129/129：caught 87 + timeout 31（真挂起签名）+ unviable 10（Default 替换型 E0277）+ equivalence 1，**零幸存** | ledger/judged-worker-final.csv + logs/chunk-w4..w17 |
| 中面裁决阶梯 | 窄面 missed 候选 52 点全部中面 caught（supervisor --skip wk44 面 84T/99s）+ dialog 面 caught 1（cmd 158:13）+ 宽面 caught 1（cmd 12:5 true） | logs/medium-m1..m8, cm1..cm2, wide-cmd-12b/c |
| 孤儿目标挂载 | 10 目标逐文件 `cargo test --test <名>` 全绿 0F（共 568P） | logs/face-*.log 前的逐目标运行记录（对话内） |
| 收尾门 | fmt --check 0 违规；clippy --tests **0 警告 0 错误**（9 目标补允许头后）；arch_check 未跑（零产品源改动，26 规则面不受影响） | logs/fmt-check.log、clippy-tests2.log |
| 零改动证明 | `diff -r src pristine/ezr-src` 与 `diff -r libtorrent/src pristine/lt-src` 均 0 差异 | logs/pristine-diff-r2.txt |
| bin 复跑（收尾） | cargo test --bin ezr **1525P/0F**（382.9s，与基线恒等） | logs/test-final-bin.log |

### 对账口径
- bin 单测：开工前 1525P/0F → 收尾复跑 1525P/0F **恒等**（零产品改动，pristine diff 佐证）。
- workspace 总账：上游基线 3300P/0F/4S；本轮挂载 9 新目标（525 测）+ planner_hard（43 测，上轮）→ **预期新基线 3348P/0F/4S**；全量 workspace 复跑未在本轮执行（2 核预算不足），登记移交 QA 轮实跑拨正（见待办 5）。
- 变异口径：bin 单元面（--bin ezr）为被测命令；**中面阶梯口径（本轮新增）**：任何比窄面宽的面上的 caught/timeout 即终局杀灭证据，只有 MISSED 才升面；宽面（全 1525 测）单点 --timeout ≥480。libtorrent crate 点位不在十三文件口径。

### 待办与待批（遗留问题清单——全部列明责任角色）
1. **cmd.rs 12:5 `cmd_completion_skip → false` 宽面真幸存处置**：全 bin 1525 测语境存活（mo-wide-cmd 账）；处置 = 杀灭测试（cmd.rs 依赖 super::App 不可单元挂载——经 app 公共面断言「URL/空 token 跳过补全」行为，或先解耦谓词再单元挂载）或书面等价论证（先核实 skip=false 时 URL/空 token 补全路径可观察性）——**six-pack/hardender**（续跑轮首项）。
2. **cmd.rs 17 点 pending-adjudication 升面裁决**（13/14/15:9、20/21/22:9 谓词族 + 95:32×2/96:30×3 toast 算术（complete 面已 MISSED）+ 52:16 + 141:9/142:13 + 157:13/159:13 + 165:9/165:12，dialog/complete 面已试 MISSED）→ app 面（571T/140s）或宽面（--timeout 480）——**six-pack/hardender**。
3. **cmd.rs 余 54 点未判**（清单 `ledger/remaining-cmd.txt`）+ **其余 9 登记文件未开工**（mouse 265 / textfield 257 / ui-bt_dialog 197 / download 156 / dialogs 154 / tick 141 / dialog_keys 138 / writer 109 / bt_dialog 域 238 / popups 域 168，约 1835 点；快面 ~160 点/小时，挂起面 ~30 点/小时，排程先快面）——**six-pack/hardender**（恢复配方 = interim/README 第三节）。
4. **tests/hardening/bt.rs 零测试脚手架**：43 行无 #[test]，libtorrent 时代挂载路径过期，复活需挂全 libtorrent 闭包且与自有 BtError 冲突——**six-pack/coder**（有真实 bt 加固需求时重构挂载）或继续豁免登记（hardender 裁量：零测试收益暂不挂）。
5. **workspace 全量回归复跑**（预期 3348P/0F/4S 拨正总账；10 加固目标本轮已逐目标单跑 568P/0F、bin 1525 恒等）——**six-pack/QA**（下一 QA 轮顺带）或操作者实机。
6. **QA 文档 prose 漂移（沿袭）**：qa/01-persistence-config-qa.md QA-PC-15 行记「popups.rs 读 app.cfg」，读取点已迁 trackers_win.rs（L298-312）——**six-pack/QA 或 specifier**。
7. **arch_check 本轮未跑**：零产品源改动（pristine diff=0），26 规则面不受影响——**six-pack/QA**（下一轮顺带复跑作例行确认）。
8. **沿袭登记项**（低 cov 环境边界模块、沙箱 S×5、REG(cov=1)×4、DRY 111 组）：已裁决定案，无需动作。
9. 无阻塞、无未决澄清、无待批项。

### 交接四要素（hardender SKILL）
1. **本地验证命令清单**（按序）：`cargo fmt --check` → `cargo clippy --tests`（本轮改动面 = 10 加固目标；全量 --all-targets 沿 coder 20261230 账 0/0）→ `bash scripts/arch_check.sh`（26 规则）→ `cargo test --bin ezr`（1525P/0F）→ 加固套件逐目标：`cargo test --test <名>`（planner_hard/bt_vocab_hard/checksum_hard/chunk_plan_hard/config_fallback_hard/engine_rate_hard/namegen_hard/speed_evict_hard/speed_window_hard/timefmt_hard，568P/0F）→ `cargo test --bin ezr property_tests::prop_ml`（属性独立命令，13 条）→ 变异推进（配方 = interim/README 第三节）。
2. **会话运行时产物位置与复现**：共享变异 target `.work/tmp/mutants-target/`（会话级不进归档，重建 = 预热一次 `cargo test --bin ezr --no-run`）；账本快照 `.work/ledger-snapshots/`（会话级）；权威账本与复现工具已复制进 `project/interim/hardender-20261231/`（随归档流转，ROOT 常量改一行）；pristine 备份 `.work/tmp/pristine/`（会话级）。
3. **feature 注释块与差分复用**：本轮零 .feature 改动，无 stamp/manifest 面（APS 未装）。
4. **等价突变体清单及失效条件**：`project/notes/mutation-equivalences.md`——planner 185:38（失效条件：重指派已领完未提交段类新路径 / claim receiving 置位语义变更 / give 新入口）、worker 25:5（失效条件：assign 与调用点间插入 planner 变更 / 第三调用点 / room 预留量语义）；历轮 textfield 7 + bt_tree 2 + popups/pieces 2 + worker 13 条沿袭有效；本轮零新增等价。

### 移交建议
- 操作者显式决定下一步（宪法「不自动流转」）。变异加固余量尚大（cmd 半程 + 9 文件未开工 ≈ 1889 点），**建议续跑 `bin/swarm begin six-pack/hardender`**（以上游交接 = 本文件 + interim/README 第三节配方推进待办 1/2/3）；若需行为面总账拨正可先 `bin/swarm begin six-pack/QA`（复跑 workspace + 27 套件，先按 notes/environment.md 装机 bb/APS，顺带销待办 5/6/7）。
- 全新沙箱恢复路径：本归档 tarball 解包（注意 packaging.md「覆盖解压过期文件」先对清单）落位 `/home/z/swarm-ezr2`（notes/environment.md「仓库落位路径」纪律，符号链接桥方案有效）→ 按其环境节重建工具链（钉版 nightly-2026-12-20 + cargo-mutants 27.1.0）→ 以本 handoff 为上游交接内容 begin 下一角色。
