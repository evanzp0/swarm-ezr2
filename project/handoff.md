# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/hardender（20261231 十三文件变异推进轮·部分完成）**
> 路径：specifier → coder 四轮 → cleaner → architect → hardender 20261224..26-2 ✓ → hardender 20261227（中断保存）→ hardender 20261228 → hardender 20261228-2 ✓ → QA 20261228 ✓ → specifier 20261229 ✓ → coder 20261229 ✓ → specifier 20261229-2..4 ✓ → QA 20261229 ✓（收口轮）→ cleaner 20261230 r1..r4 ✓ → architect 20261230 ✓ → specifier 20261230 ✓（遗留裁决轮）→ coder 20261230 ✓（缝合线执行轮）→ **本轮 hardender 20261231（部分完成：planner 全文件收官零幸存 + worker 17/129 已判零幸存；余量移交续跑，见二待办）**
> 会话：six-pack-hardender-20261231（上游交接 = specifier 20261230 handoff 施工单执行后的 coder 20261230 handoff + 操作者 chat 指令「执行 six-pack/hardender…解决遗留问题；不要并发执行，不要后台执行」）
> 环境：仓库落位 `/home/z/swarm-ezr2`（符号链接桥 → 本会话克隆树，下游 feature_path 断言几何保持）；工具链按 notes/environment.md 重建：TUNA rustup-init 直链 + rsproxy dated dist 2026-12-20 + 钉版 nightly-2026-12-20（rustc 1.103.0-nightly 1e69bab43，与 architect 轮基线同版 commit）+ ~/.cargo/config.toml 紧凑形 rustflags + rust-lld 桥 + cargo-mutants 27.1.0 预编译直链；bb/APS 未装（本轮零 .feature 改动）。执行形态：**j=1 顺序前台 570s 块窗**（操作者「不并发不后台」钦定 + 沙箱 2 核/9.9G 盘约束），共享 CARGO_TARGET_DIR=.work/tmp/mutants-target。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎（MDM 移植）+ BT 引擎（libtorrent crate 协议核心）+ TUI）。需求权威 = `mission.md`（v1.88）+ `mission/phase-01..05.md`；ezr 不做旧版本兼容。
- ezr-demo：仓内演示原型（永久豁免六包各角色）。
- 架构评审与裁决报告：`project/architect-review-20261230.md`（四阶段评审 + 三项裁决定案）。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| 历轮至 coder 20261230 | 规格三层 + 产品全量实现 + 修复族 + 测试 + 27 套件全量回归总账 + CRAP/DRY 工具账 + spec 三层同步 + 三项裁决收口 + MultiLineBuf 属性族 13 条 + 缝合线分模块（bt_dialog 五文件 + trackers_win） | 已交付（归档沿袭） | coder 20261230 基线：单测 1525P/0F、点数对账恒等、fmt/clippy 0/0、arch_check 26 全过、workspace 3300P/0F/4S |
| **hardender 20261231（本轮，部分完成）** | ①变异账目：`cargo mutants --list` 与 architect 20261230 正本**逐行 diff=0** 对账后，**planner/mod.rs 140/140 全判（136 caught + 1 等价 + 3 timeout，零幸存）**、**worker.rs 17/129 已判（8 caught + 1 等价 + 7 timeout + 1 unviable，零幸存）**；②真幸存体杀灭：planner 61:76 `saved_segment_ok` 边界（零宽段放行）——新增加固测试 `planner_resume_rejects_zero_width_saved_segment`（tests/hardening/planner_hard.rs，一测一靶）+ **Cargo.toml `[[test]] planner_hard` 目标声明**（tests/hardening/*.rs 系无挂载孤儿，见遗留④）+ 三态实证 + 双载体正式账本 caught；③等价论证二件登记 notes/mutation-equivalences.md（planner 185:38 防御性条件类 + worker 25:5 现行语义重证明）；④宽面终审：窄面 missed 候选归因（worker 78:38 假 MISSED → 宽面 caught；planner 61:76 真幸存 → 杀灭）；⑤正本 `project/interim/hardender-20261231/`（judged-final.csv + remaining 清单 + 复现工具 run-chunk.sh/harvest.py + 全部日志） | 部分完成（余量移交续跑） | 基线 1525P/0F（开工前实测 381s）→ 本轮收尾 bin 复跑 **1525P/0F 恒等**；fmt --check 0 违规；clippy 新增面（--test planner_hard）0 警告；arch_check 26 规则全过；**pristine 零改动证明：src 与 libtorrent/src 逐字节 diff=0**（产品源零改动达标线） |

### 遗留受限项（当前有效）
- **沿袭登记（环境边界类）**：main.rs/nat.rs/sentinel.rs/evt.rs/engine/mod.rs:528/tick.rs:33 低 cov 低 comp（comp≤6）项属「不适合测试环境的模块」边界形态，非回归。沙箱类 S 项（QA-PL-02-LOCALNET/QA-HT-10/QA-AB-07/QA-AL-07/QA-MG-07）沿袭。
- **worker receive 分发核 2 段（裁决②）**：已判子集（17/129）零非等价幸存 → **触发条件未成立，维持登记不动**；全量 129 点判毕后若出现幸存体再兑现 RecvState 条件拆分方案（architect-review-20261230.md 裁决②）。
- **REG(cov=1) 登记口径 4 条**（multiline.rs:22、dialog_keys:360、config.rs:730、app/mod.rs:639）——维持登记。
- **变异点 >100 十三文件登记不拆**（模块边界口径）——本轮不涉拆分，仅变异推进。
- **DRY 残余组 111**（无产品源纯克隆对）：登记口径，无需动作。
- **环境面**：bb/APS 未装（零 .feature 改动无需求）；QA 套件复跑需求出现时按 notes/environment.md 装机。

### 实现定义值登记
- 三判据阈值维持 D67；leech_ban_minutes 默认 60；allowed fast k=10 沿袭。
- 本轮零新增实现定义值（零产品改动，加固测试与工具面目标声明不属实现定义值）。

## 二、当前产出情况

### 本会话产物清单
- `project/ezr/tests/hardening/planner_hard.rs`：新增杀灭测试 1 条 + house 风格 clippy 允许头（镜像 hardening_g_live.rs）。
- `project/ezr/Cargo.toml`：新增 `[[test]] planner_hard`（加固套件入口目标声明，**其余 11 个 hardening 文件仍为孤儿**）。
- `project/interim/hardender-20261231/`：README（账目总表 + 恢复配方 + 工具形态实录）、ledger/（judged-planner-final.csv 140 行、judged-worker-final.csv 17 行、remaining-worker.txt 112 点、remaining-planner.txt 0）、tools/（run-chunk.sh、harvest.py）、logs/（chunk/wide/kill/校准/基线/arch/pristine-diff 22 份）。
- `project/notes/mutation-equivalences.md`：planner/worker 推进轮登记（等价 2 件 + 杀灭 1 件 + 账目锚）。
- `project/notes/testing.md`：分块变异轮锚 5 条（孤儿挂载、吞吐画像、-F 全名、27.1.0 旗标形态、杀手测试改动重判）。
- `project/handoff.md`：本文件。
- features/、qa/、mission/、runners/、harness/、产品源码零改动（pristine diff=0 证明）。

### 验证证据
| 验证项 | 结果 | 命令/依据 |
|---|---|---|
| 基线（开工前） | cargo build 全绿 + cargo test --bin ezr **1525P/0F**（381s） | interim/logs/{build-baseline,test-baseline}.log |
| 清单对账 | `cargo mutants --list` vs interim/coder-20261230/mutants-post-split-all.txt **逐行 diff=0** | interim/logs/ |
| known-answer 校准 | worker 26:15 双变体（+→- timeout / +→* caught，面 17P/5F）——runner 如实报杀后放量 | interim/logs/calib.log |
| planner 全判 | 140/140：136 caught + 1 等价 + 3 timeout（真挂起签名核验），**零幸存** | interim/ledger/judged-final.csv |
| 真幸存体杀灭闭环 | planner 61:76：宽面 missed → 三态实证（43P→FAILED→43P）→ 双载体正式账本 caught → 允许头改动后重判 caught | interim/logs/{wide-p61b,kill-61,kill-61-rejudge}.log |
| 等价论证 | planner 185:38（不变式使门冗余）+ worker 25:5（现行语义重证明，历轮失效条件未触发） | notes/mutation-equivalences.md |
| worker 部分判 | 17/129 已判零幸存；4 个含糊历史点全部复判闭账（timeout×4 + unviable×1） | interim/ledger/{judged-final.csv,remaining-worker.txt} |
| 收尾门 | fmt --check 0 违规；clippy --test planner_hard 0 警告；arch_check 26 全过 | interim/logs/ |
| 零改动证明 | `diff -r src pristine/ezr-src` 与 `diff -r libtorrent/src pristine/lt-src` 均 0 差异 | interim/logs/pristine-diff.txt |
| bin 复跑（收尾） | cargo test --bin ezr **1525P/0F**（385.9s，与基线恒等） | interim/logs/test-final-bin.log |

### 对账口径
- bin 单测：开工前 1525P/0F → 收尾复跑 1525P/0F **恒等**（本轮零产品改动、零 bin 测试改动）。
- workspace 总账：上游基线 3300P/0F/4S；本轮新增 planner_hard 目标（43 测 = 既有 42 + 新增 1）→ **预期新基线 3343P/0F/4S**；全量 workspace 复跑未在本轮执行（2 核预算不足，单目标实测 + bin 恒等 + 构建全绿为证据），登记移交下一 QA/coder 轮实跑拨正（见遗留⑥）。
- 变异口径：bin 单元面（--bin ezr）+ 杀灭面双载体（--test planner_hard）；libtorrent crate 点位不在本轮十三文件口径；窄面 missed 必须宽面（全 1525 测）复判后才可入账。

### 待办与待批（遗留问题清单——全部列明责任角色）
1. **worker.rs 剩余 112 点变异判**（清单 `interim/hardender-20261231/ledger/remaining-worker.txt`，含 receive 分发核高频挂起面；恢复配方 = interim/README 第三节）——**six-pack/hardender**（续跑轮）。
2. **其余 11 登记文件未开工**（mouse 265 / textfield 257 / ui-bt_dialog 197 / download.rs 156 / dialogs 154 / tick 141 / dialog_keys 138 / writer 109 / cmd 104 / bt_dialog 域 magnet+tree+confirm 238 / popups 域 trackers_win+popups 168，约 1939 点；快面文件吞吐 ~130-200 点/小时，挂起面 ~30 点/小时，排程先快面）——**six-pack/hardender**。
3. **裁决②触发面定论**：worker.rs 全量判毕后若出现非等价幸存体 → 兑现 RecvState 条件拆分（先补定向回归再拆分，两步各自全绿）；已判子集零幸存、条件未触发——**six-pack/hardender**（待办 1 完成后）。
4. **tests/hardening/ 其余 11 文件孤儿目标**（bt/checksum/chunk_plan/config_fallback/engine_rate/namegen/speed_evict/speed_window/timefmt/bt_vocab_hard/model 均无 [[test]] 声明不可运行）——**six-pack/hardender**（加固轮顺手补声明，逐文件 `cargo test --test <名>` 验证）或 coder 轮工具面。
5. **QA 文档 prose 漂移（沿袭，coder 20261230 登记）**：qa/01-persistence-config-qa.md QA-PC-15 行记「popups.rs 读 app.cfg」，读取点已迁 trackers_win.rs（L298-312）——**six-pack/QA 或 specifier**。
6. **workspace 全量回归复跑**（预期 3343P/0F/4S 拨正总账；planner_hard 目标已单跑 43P/0F、bin 1525 恒等，全量实跑预算超本轮窗口）——**six-pack/QA**（下一 QA 轮顺带）或操作者实机。
7. **沿袭登记项**（低 cov 环境边界模块、沙箱 S×5、REG(cov=1)×4、DRY 111 组）——已裁决定案，无需动作。
8. 无阻塞、无未决澄清、无待批项。

### 交接四要素（hardender SKILL）
1. **本地验证命令清单**（按序）：`cargo fmt --check` → `cargo clippy --test planner_hard`（新增面；全量 --all-targets 沿 coder 20261230 账 0/0，本轮改动面仅此目标）→ `bash scripts/arch_check.sh`（26 规则）→ `cargo test --bin ezr`（1525P/0F）→ `cargo test --test planner_hard`（43P/0F，加固套件入口）→ `cargo test --bin ezr property_tests::prop_ml`（属性独立命令，13 条）→ 变异推进（配方见 interim/README）。
2. **会话运行时产物位置与复现**：共享变异 target `.work/tmp/mutants-target/`（会话级不进归档，重建 = 预热一次 `cargo test --bin ezr --no-run`）；账本快照 `.work/ledger-snapshots/`（会话级）；权威账本与复现工具已复制进 `project/interim/hardender-20261231/`（随归档流转）；pristine 备份 `.work/tmp/pristine/`（会话级）。
3. **feature 注释块与差分复用**：本轮零 .feature 改动，无 stamp/manifest 面（APS 未装）。
4. **等价突变体清单及失效条件**：`project/notes/mutation-equivalences.md`「planner.rs 与 worker.rs 变异推进轮（hardender 20261231）」节——planner 185:38（失效条件：重指派已领完未提交段类新路径 / claim receiving 置位语义变更 / give 新入口）、worker 25:5（失效条件：assign 与调用点间插入 planner 变更 / 第三调用点 / room 预留量语义）；历轮 textfield 7 + bt_tree 2 + popups/pieces 2 + worker 13 条沿袭有效。

### 移交建议
- 操作者显式决定下一步（宪法「不自动流转」）。本轮部分完成，**建议续跑 `bin/swarm begin six-pack/hardender`**（以上游交接 = 本文件 + interim/README 第三节配方推进待办 1/2/3/4）；如需行为面总账拨正可先 `bin/swarm begin six-pack/QA`（复跑 workspace + 27 套件，先按 notes/environment.md 装机 bb/APS，顺带销待办 5/6）。
- 全新沙箱恢复路径：GitHub HEAD（或本归档 tarball 解包，注意 packaging.md「覆盖解压过期文件」先对清单）落位 `/home/z/swarm-ezr2`（notes/environment.md「仓库落位路径」纪律，本沙箱实测符号链接桥方案有效）→ 按其环境节重建工具链（钉版 nightly-2026-12-20）→ 以本 handoff 为上游交接内容 begin 下一角色。
