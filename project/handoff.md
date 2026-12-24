# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/cleaner（20261224 清理轮：源文件叙事注记清理 + 环境笔记纪律复核 + 全套验证基线复现）**
> 路径：specifier（20261221）✓ → coder（20261222 系列四轮）✓ → specifier（20261222-4）✓ → coder（20261223 门控）✓ → coder（20261223-2 精简）✓ → coder（20261223-3 BT 三项修复）✓ → coder（20261223-4 经验库精简 + 宪法修订）✓ → cleaner（20261223 清理轮）✓ → coder（20261224 bug 修复轮）✓ → specifier（20261224 锁值与遗留收口轮）✓ → specifier（20261224-2 裁决落实）✓ → coder（20261224-2 规格面顺手项消化轮）✓ → **cleaner（本轮 20261224 清理轮）**
> 会话：six-pack-cleaner-20261224（上游交接 = coder 20261224-2 轮 handoff + 操作者 chat 指令「执行 six-pack/cleaner，遇到问题在合理和正确的前提下自行决策，解决遗留问题，参考 libtorrent2.1.x 源码；精简环境笔记 ≤500 行、无裁决史/括注并把该条写进宪法」）
> 环境：新沙箱由操作者从 GitHub `evanzp0/swarm-ezr2` `git clone --depth 1` 原样重建（/home/z/my-project/swarm-ezr2）；rustup 1.29.4（官方源实测最快）+ stable 1.100.1 前台装入，项目钉 nightly-2026-12-20（rust-toolchain.toml，rustfmt/clippy/llvm-tools-preview）已装；度量工具本轮新装：cargo-llvm-cov 0.9.4、cargo-mutants 27.1.0（~/.cargo/bin）、PMD 7.30.0（.tools/，Java 21 直跑）；lld 桥接符号链接 + rsproxy sparse cargo 配置按 notes/environment.md 重建；顺序执行不并发、全程前台

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 MDM 移植 + BT 引擎 + TUI + libtorrent crate 协议核心）。需求权威 = `mission.md`（v1.87）+ `mission/phase-01.md`（v1.62）+ `phase-02.md`（v1.31）+ `phase-03.md`（v1.10）+ `phase-04.md`（v1.2）+ `phase-05.md`（v1.7）；ezr 不做旧版本兼容。
- ezr-demo：仓内 TUI 界面演示原型（镜像参照物，永久豁免六包各角色，历轮零触碰沿袭）。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| 历轮至 coder（20261224-2 规格面顺手项消化轮） | 规格三层 + 产品全量实现 + libtorrent crate + 修复族（D151–D183）+ 测试 + 批准注记落账（D181–D183 定案生效） | 已交付（归档沿袭） | 上轮口径：fmt 零差异 + clippy 0 + crate 597P/0F/4I + bins 1442P/0F + 集成 g_live 1001P/0F 全绿 |
| **cleaner（本轮 20261224 清理轮）** | ①qa/16 runner 历史注记裁决落地并扩展为源文件叙事注记全量清理：130 处/33 文件（runner docstring/注释的轮次名-日期-裁决引用-授权出处 + 产品 rs 注释叙事 + 4 处断言消息纯文案 + rust-toolchain.toml 注释），功能锚点（qa/xx 文档版本引用、QA-xx 用例号、FR-xx/Dxxx 登记值、lt 源码锚点、S 判据事实、钦定模板术语）全保留；②环境笔记纪律复核（notes 4 文件全部 ≤500 行、无内嵌裁决史/括注；environment.md GitHub 清单通道条目增补双向限流修订）；③全套验证基线复现与度量锚点刷新 | 已交付（本轮归档） | fmt 0 差异 + clippy 0 警告 + 全量 3137P/0F/4I（上游基线逐项复现）+ 覆盖 96.7% + CPD 107 组 + mutants 5980 点/恰 18 文件>100 与登记一致；py_compile 31 runner 文件全过 |

### 遗留受限项（当前有效）
- **已定案验收边界（非待办）**：①QA-PL-02-LOCALNET 本地网段臂 S；②QA-MG-07 demo 演示臂 S（demo 永久豁免）；③demo PTY verify 家族不修；④QA-AB-07 D53 退役留空位；⑤QA-AL-07 TEST-NET 沙箱无可达对端 S；⑥QA-HT-10 稀疏判据 S 兜底；⑦QA-DH-06 采样臂与 DH-03 重宣告二轮臂 S（EZR_TIME_SCALE 注入通道在位）。
- **受限口径登记（当前有效）**：①choker 侧入站待决请求 reject 未实现（spawn-and-forget 结构缺席，登记未来可选面）；②per-request 超时 reaper 未建；③tracker announce 静态候选零拨号观察；④BEP-42 派生侧偏差登记既定接受面。
- **沿袭登记（当前有效，本轮复核数字）**：①18 个文件变异点 >100（本轮 `cargo mutants --list` 全量 5980 点、>100 文件恰 18 个，与登记一致；模块边界归 architect）；②CRAP 残余（本轮口径：行覆盖 96.7%，CRAP>6 共 101 逻辑函数 = REG(cov=1) 38（高 comp 异步编排核心，归 architect）+ ACTIONABLE 63（comp 7–17，多为 1–2 行未覆盖防御/错误臂；ACTIONABLE_COUNT=64 沿 notes/testing.md「CRAP 回归判定锚」口径登记）；③tracker-pool 15 参调用表重复（结构体化归 architect；本轮 CPD 107 组，supervisor/mod.rs 内部 18 组与登记同形）；④做种恢复与 recheck_all 路径 announce 串行沿袭；⑤runner 臂覆盖缺口专项（qa/14/15/16/18 立项注）归操作者届时显式启动的 QA/coder 专项轮。
- **新增登记（本轮发现，归 specifier 同步轮）——产品模板键集漂移**：config.rs `AUTHORIZED_TEMPLATE` 新增 `leech_ban_minutes`（反吸血封禁时长键，46 键 + [bt.seed_exit_rule] 注释块三键、取值范围注释 49 处，config.rs 侧测试锚已同步），规格侧三锚未随：`features/01-config-template.feature` 注释块仍 v1.69（227 行/45 键/48 注释）、`qa/01-config-template-qa.md` 现行注止于收口三轮同步（产品对齐 v1.69 227 行）、runner `suite_config_template.py` 断言仍 227/48/45——QA-CT-01 cmp 臂当前实跑预期红。产品 + notes/architecture.md 为多数一致侧（键集/默认值/引擎消费/变异单测全链在位），规格面随实现修订归 specifier 轮（testing.md「钦定模板文本改版三处同步」条款）。

### 实现定义值登记
- D151–D183 登记沿袭生效；D181–D183 定案生效（否决窗口关闭，不可回退），全量登记以 phase-02/03/04/05 各 §3/注记为准：
  - **D181（补选缺口补下的盘上预填口径）**、**D182（Reconfigure 臂即时进度发射）**、**D183（勾选变更后 Interested 重发）**——内容与效果同上轮登记原文，以 phase 各 §3/注记为权威载体。

## 二、当前产出情况

### 本会话产物清单
1. **源文件叙事注记清理（130 处/33 文件，零行为）**：qa/runners/*.py 31 文件（模块 docstring 轮次落款、立项注/专项轮/销项轮/终验轮/修复轮/收编轮等轮次名与日期、操作者/specifier 裁决引用、「handoff 待批」类程序性指针——其中经核验仍真实的偏差事实保留描述并改「待决/移交待决」口径，已陈旧账改写现行口径）；ezr/src 10 个 rs 文件注释叙事（fault.rs、ui/bt_dialog.rs、ui/popups.rs、model/config.rs、app/bt_dialog.rs、app/mod.rs、app/cmd.rs、engine/supervisor/mod.rs、supervisor/download/flow.rs、ui/task_lines.rs）。
2. **断言/S 理由消息文本 4 处纯文案**（断言逻辑零改动）：ui/popups.rs 69×9 消息、model/config.rs 取值范围计数消息 ×2、ui/task_lines.rs MAGENTA 消息、suite_integrity_check IC-06 MD5 消息（去陈旧「矛盾待裁决」）、suite_add_bt 留空 trackers 消息（去陈旧「已登记 handoff 待批」）、suite_magnet_task S 理由（去裁决引用）。
3. **rust-toolchain.toml**：注释内轮次叙事清理（决策口径引用 packs/_common/notes/rust.md 保留）。
4. **notes/environment.md**：GitHub 清单通道条目增补「直连 rate-limit 时反向经 gh-proxy 取清单可行，两向都可能限流、当期探针为准」。
5. `project/handoff.md`：本文件。

### 验证证据
| 验证项 | 结果 | 命令（可复现） |
|---|---|---|
| fmt | 0 差异（清理后 2 处 assert 单行化归一） | `cargo fmt --all -- --check` |
| clippy | 0 警告 | `cargo clippy --all-targets` |
| 全量测试 | 3137P/0F/4I（crate 597P/4I + bins 1442P/46P/6P/24P + g_live 1001P + g_main 2P + g_proxy 1P + protocol 18P） | `cargo test --workspace` |
| 覆盖率 | 行覆盖 96.7%（41946/43370，插桩全量 3137P/0F） | `cargo llvm-cov --no-report --workspace --no-fail-fast` + 双 `--no-run --lcov` |
| CRAP（受限近似） | CRAP>6 共 101 函数（REG(cov=1) 38 / ACTIONABLE 63），ACTIONABLE_COUNT=64 | `qa/runners/crap_calc.py <ezr.lcov> <lt.lcov>` |
| DRY | CPD 107 组（--minimum-tokens 70，-l rust；top：supervisor/mod.rs 20、ezr-proxy 14、ui/bt_dialog 13） | `.tools/pmd-bin-7.30.0/bin/pmd cpd` |
| 变异点扫描 | 全量 5980 点；>100 文件恰 18 个（与沿袭登记一致，未新增） | `cargo mutants --list` |
| 语法完整性 | 31 个 runner py 文件全过 | `python3 -m py_compile` |
| 叙事残留终扫 | 轮次名/日期/裁决引用 token 于 py+rs 零残留（功能性「钦定文本/钦定模板」术语与 fixture 数据日期除外） | grep token 终扫 |
| 环境笔记纪律 | notes 4 文件 ≤500 行（最大 architecture.md 173）；无内嵌裁决史/括注 | `wc -l project/notes/*.md` |

### 对账口径
- 本轮为纯文案清理轮：可执行代码零改动（rs 改动仅注释与断言消息文本；py 改动仅 docstring/注释与消息文本）。fmt/clippy/全量测试全套重跑，上游基线逐项复现（crate 597P/4I、bins 1442P、g_live 1001P）；覆盖 96.7%、CRAP 101（REG38/ACTIONABLE63）、CPD 107 组、mutants 5980 点/18 文件为本轮新度量锚点（后续轮按 notes/testing.md「CRAP 回归判定锚 = ACTIONABLE_COUNT 与具体函数 CRAP 锚恒等」对账）。
- QA python 套件未实跑：cleaner 不运行 QA 套件（SKILL 职责边界），以 py_compile + 断言逻辑零改动 + 消息文本核对收口。
- ezr-fixture `stall_ms_delays_body_after_headers` 在插桩减速下 1 次假红：单跑绿（0.80s）+ 插桩全量复跑绿（3137P）——notes/testing.md 负载敏感家族既判形态，非回归、未修。
- features/08 mutation-stamp manifest 待下一次 Gherkin 变异轮自刷新（本轮零 feature 改动，护栏不手工编辑）。

### 待办与待批（未决项）
- **本轮销案**：上轮待办③「qa/16 runner docstring 历史注记清理归 cleaner 裁决」——裁决=清理（依据：宪法经验条目无裁决史/括注纪律、cleaner「过期注释」职责、同形全查纪律），全形态同查扩展为源文件叙事注记全量清理，销案。
- **新增待办（本轮发现，归 specifier 轮）**：模板键集漂移同步（见遗留受限项末条）——features/01 注释块 227→229 行、qa/01 v1.70 同步注、runner 断言 227/48/45→229/49/46 + 键行抽验清单；同步前 QA-CT-01 cmp 臂预期红。
- **下游待办（沿袭，均非本轮范围）**：①QA-BE 家族「做种中补选共享片文件」判据核对 + QA-MB-10 runner 断言同步（QA 轮）；②runner 臂覆盖缺口专项（qa/14/15/18 立项注）归操作者显式启动的专项轮；③XH 观测载体待决（qa/15 QA-PL-02 arm-8 / qa/18 DW-03，归 specifier）；④add_task/throttle 规程行 06 措辞随现行斜坡语义同步（runner 偏差口径描述在案，归 specifier/QA 轮）；⑤magnet meta.rs 会话判重规格可达性分歧待决（归 specifier）。
- 无 blocked、无待批。

### 移交建议
- 按 SKILL 移交建议：下一步运行 `six-pack/architect`（CRAP REG 高 comp 点、CPD supervisor 克隆、18 文件 >100 变异点的模块边界归属其职责域）；模板键集漂移同步为 specifier 面修订，建议操作者优先显式启动 `six-pack/specifier`（QA-CT-01 cmp 臂同步前预期红），或并入下一 specifier 会话顺手项。

By cleaner.
