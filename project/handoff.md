# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/hardender（20261221-2 遗留销项轮：软 Gherkin 验收变异执行层重建 + 27 feature 1426 格全量实跑收口——1409 全杀 + 17 过滤等价，非等价存活率 0；产品源码零改动；上轮唯一待办就此销案，本轮零新增待办）**
> 路径：specifier（20261217 锁值同步）✓ → coder（20261218 crate 化轮）✓ → coder（20261218 余量移植轮）✓ → coder（20261219 轮二～轮十一）✓ → specifier（20261219/20 收口三轮）✓ → coder（20261220 遗留销项）✓ → architect（20261220 引擎下沉轮）✓ → QA（20261220 销项轮）✓ → specifier（20261220 遗留裁决轮）✓ → coder（20261220 销项轮）✓ → specifier（20261220 嵌套树改判轮）✓ → coder（20261220 全新环境基线轮）✓ → cleaner（20261220 清理轮）✓ → architect（20261221 展示层协议库隔离轮）✓ → hardender（20261221 变异消费面加固轮）✓ → **hardender（本轮，20261221-2 遗留销项轮）**
> 会话：six-pack-hardender-20261221-2（上游交接 = hardender 20261221 轮产物 + 操作者 chat 指令「执行 six-pack/hardender 自行决策，把该由本角色处理的遗留问题都处理掉；如果不得不产生待办和遗留问题则在 CHAT 中详细描述」）
> 环境：全新沙箱。rustup 钉版 nightly-2026-12-20（rustc 1.103.0-nightly **1e69bab43 2026-12-19，与上轮基线同 commit 零漂移**；aliyun stable 最快但 dated 清单不在架，rsproxy/TUNA/USTC 三镜像 dated 清单同 commit，rsproxy 前台装齐；RUSTUP_TOOLCHAIN env 唯一钉定纪律沿袭，本轮第 4 例实证「cargo clean 也过工具链解析」）；crates 源 rsproxy sparse；度量四件全装机（cargo-mutants 27.1.0 gh-proxy 预编译实名无版本前缀 / cargo-llvm-cov 0.9.4 镜像预装精确匹配 / PMD 7.29.0 资产实名漂移 pmd-dist-7.29.0-bin.zip / bb 1.13.232 + APS accaa33 + mutator patch 干净 apply，bb test 11 测/51 断言 0F/0E）；9.9G 盘 overlay fs（删 lower 层不释放），三账/CRAP/soft 分相清理全程盘峰 96%。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 MDM 移植 + BT 引擎 + TUI + libtorrent crate 协议核心，引擎编排层已下沉 libtorrent）。需求权威 = `mission.md`（**v1.83**）+ `mission/phase-01.md`（v1.61）+ `phase-02.md`（v1.30）+ `phase-03.md`（v1.7）+ `phase-04.md`（v1.2）+ `phase-05.md`（v1.7）；ezr 不做旧版本兼容（操作者钦定沿袭）。
- ezr-demo：仓内 TUI 界面演示原型（镜像参照物，历轮零触碰，沿 20261109 豁免裁决）。
- 前轮链条：specifier → coder（crate 化/余量移植 轮二～轮十一）→ specifier（收口三轮）→ coder（遗留销项）→ architect（引擎下沉）→ QA（销项）→ specifier（遗留裁决轮）→ coder（销项轮）→ specifier（嵌套树改判轮）→ coder（全新环境基线轮）→ cleaner（清理轮）→ architect（展示层协议库隔离轮）→ hardender（变异消费面加固轮）→ **hardender（本轮：软 Gherkin 执行层重建与全量实跑）**。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| 历轮至 cleaner | phase-01/02/03/05 规格三层 + 产品端全量实现 + MDM 引擎 + libtorrent crate + 加固测试族 + 四项裁决收口 | 已交付（历轮 handoff 归档） | cleaner：三账 bin 1433P + crate 558P + 集成 2505P 全绿；CRAP actionable 169 / CPD 592 对 / 变异点 5949 点登记 |
| architect（20261221） | 四阶段评审违规清单全 ∅ + arch_check 规则 24/25 + libtorrent 属性测试 5→12 + 既有属性域修复两型 + CRAP/变异点拆分边界裁决维持判例 | 已交付（20261221 归档） | 三账 bin 1433P/0F + crate 565P/0F（4 ignored）+ 集成 2505P exit 0；clippy 0 + fmt CLEAN；arch_check 25 规则全过；属性 12/12 |
| hardender（20261221） | libtorrent 协议面五文件清单制差分变异 392 点全判定（351 杀 + 2 超时杀 + 30 unviable + 9 等价论证）；新建 `libtorrent/tests/hardening_protocol.rs` 18 测；产品源码零改动 | 已交付（20261221 归档） | 变异 392 = 351C + 2T + 30U + 9E → 非等价存活率 0；加固套件 18/18 绿；三账全绿恒等；clippy 0 + fmt CLEAN；arch_check 25 规则全过 |
| **hardender（本轮，20261221-2）** | ①软 Gherkin 验收变异执行层五文件重建（schema/runtime/generator/adapter/drive，.work/tmp/aps/ 会话级资产）+ 校准三探针全过；②**27 feature 1426 格全量实跑收口：1409 全杀 + 17 FilteredEquivalents，Survived=0/Errors=0/零复用/守恒式逐 feature 全过**；③equivalence-filter.json 17 条对现行 IR 全 current（0 stale）；④基线八项全绿恒等复验（见二·验证证据①）；⑤CRAP/DRY 复跑对账（182 / 468 组）；⑥产品源码零改动双证（git status 0 行 + pristine diff 0 行） | 已交付（本轮归档） | soft 账守恒 1426 = 1409 + 17；过滤分布 retry 6/slots 2/modify-task 4/ui-conns 3/named 1/cmd 1 与 filter 文件逐条对上；语言变异 392 点账维持（产品零改动无失效条件）；CRAP 182（crate 恒等/ezr +1 噪声带）；CPD 468 组精确恒等（ezr-only 131 亦恒等） |

### 遗留受限项（当前有效）
- **已定案验收边界（非待办）**：①LSD 多播 e2e 拨号臂 = 永久 S（qa/15 v1.3）；②QA-MG-07 demo 演示臂 S（demo 永久豁免沿袭）；③demo PTY verify 家族沿袭不修（20261110 裁决）。
- **满载敏感点三处（非缺陷，判别法归档 notes/testing.md）**：`reconfigure_task_limit_slows_within_burst_window`、`socks5_non_connect_command_replies_07`、`ezr-fixture stall_ms_delays_body_after_headers`——本轮基线三账复跑零触发。
- **CRAP/CPD 口径漂移登记（非缺陷，非待办）**：①CRAP actionable 本轮实测 **182**（ezr 64 + crate 118）vs 上轮 181：**crate 侧精确恒等**，ezr +1 与行覆盖微移（ezr 96.7→96.0%、crate 91.5→90.2%，合并 94.5%）同归 FN 分段级测量口径（debuginfo 构建形态 + llvm-cov report 合并口径），非代码劣化；notes:1885 判例（+12 不立案）同族沿袭，双指标并读。②CPD 合并扫描（--dir project/ezr）= **468 组精确恒等**（ezr-only 131 亦恒等；crate/跨包分箱 328/9 vs 登记 337/11 属分箱启发式差异，总数与 ezr-only 双锚恒等）。下游对账命令与口径见二·验证证据①④。
- **架构裁决登记（沿袭生效）**：CRAP 残余不拆（分发核心族/加固消费面/适配器外壳判例）+ 变异点 >100 文件 12 个维持不拆 + CPD 克隆消费面 + engine/mod.rs 协议枢纽维持——均沿 architect 20261110/20261124/20261221 判例。
- **工具链**：RUSTUP_TOOLCHAIN env 钉定（每调用显式 export，cargo clean 类零副作用命令同样过解析）；crates 源 = rsproxy sparse；llvm-cov 分块口径见 notes/environment.md 本轮条（含 report 合并语义实录）。
- 本轮无 blocked、无待办、无待批。

### 实现定义值登记
- D151–D167 登记沿袭生效；本轮产品面零行为改动、无新增产品契约值；libtorrent/proptest-regressions/property_tests.txt 为 proptest 持久化回归样例文件（测试基建，随轮保留）。

## 二、当前产出情况

### 本会话产物清单
1. `.work/tmp/aps/` 五文件执行层（**会话级资产，随 complete 清除**，复现方法见验证证据②）：`schema.py`（base IR → closed-singleton 域表，键 `<stem>|<sidx>|<rowidx>|<col>`）、`runtime.py`（逐格查域 + 双向结构守卫，exit 0/1/2 = survived/killed/infra，全异常 fail-loud 归 infra）、`generator.py`（metadata/<slug>.json，slug 与 mutator feature-metadata-slug 逐字对齐）、`adapter.py`（NDJSON 持久 worker：job{id,feature_json,generated_dir,work_dir} → resp{id,outcome,output,error,duration}；base = feature_json 上溯三级；差分定位单格，多格 = infrastructure_error）、`drive.py`（逐 feature 编排 + strip-stamps 模式 + 守恒自校 + verdict-summary.json）；`sentinel_success.py`/`probe_multicell.py` 校准探针。
2. `project/features/*.feature`：**字节零改动**（mutator stamp/manifest 回写经 `git checkout --` 恢复，git status 0 行证明）。
3. `project/handoff.md`：本文件。
4. `project/notes/testing.md` / `environment.md` / `notes/INDEX.md`：本轮经验按归属分流追加（执行层五文件契约与三探针、mutator stdout/选项形态、llvm-cov report 合并语义、CRAP 口径第二节判读、aliyun dated 不在架第 4 证、资产实名 404「Not 」体分流、auto-install 第 4 例、overlay 腾盘判例）。
- 产品行为零改动：`git status --short` 0 行（全仓 HEAD 恒等）；pristine（`.work/tmp/pristine/`，剔 target 精简态）逐文件 diff 0 行；mission/features/qa 规格三层零改动；ezr-demo 零触碰。

### 验证证据（hardender 交接四要素）
| 验证项 | 结果 | 命令/方法 |
|---|---|---|
| ①本地验证命令清单（按序） | 八项全绿恒等 | 1. `cargo fmt --check`（CLEAN）；2. `cargo clippy --all-targets`（0 警告）；3. `cargo test --bin ezr`（1433P/0F）；4. `cargo test -p libtorrent --lib`（565P/0F/4ign）；5. `cargo test --tests`（2505P exit 0，构成 = 1433+46+6+24+993+2+1）；6. `cargo test -p libtorrent --test hardening_protocol`（18P/0F）；7. `bash scripts/arch_check.sh`（25 规则全过 exit 0）；8. `cargo test -p libtorrent property_tests::`（12/12）。env：`RUSTUP_TOOLCHAIN=nightly-2026-12-20 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0` 每调用显式带 |
| ②软 Gherkin 全量实跑与复现 | 27 feature / 1426 格 = 1409 杀 + 17 过滤；Survived=0/Errors=0/零复用 | 运行时产物 `.work/tmp/aps/`（ir/ schema/ reports/ logs/ mut/ + verdict-summary.json，随 complete 清除）。复现：①`bb gherkin-parser <feature> <ir>`（APS 目录内，bb = .tools/bin/bb）②`python3 schema.py <ir> <schema>`（env APS_FEATURE_PATH）③`python3 generator.py <ir> <generated>` ④`python3 runtime.py <ir>`（env APS_SCHEMA+APS_FEATURE_PATH，基线自检 exit 0）⑤`bb gherkin-mutator --feature <abs> --work-dir <mut>/<stem> --generated-dir <generated> --level soft --equivalence-filter project/qa/equivalence-filter.json --runner-worker "python3 .work/tmp/aps/adapter.py" --workers 4 --status-interval 30s --json`（env APS_FEATURE_PATH + APS_SCHEMA 同 feature 注入，报告走 stdout）。校准三探针：真实 adapter 单 feature（14 杀+2 过滤）/ 双格差异（infra）/ 哨兵必答成功（survived=14 + mutator exit 1） |
| ③feature 注释块与差分复用注意事项 | 全量重跑纪律 | 旧 stamp/manifest（2026-11/12 历轮）的 feature_path 与本工作区逐字同值（/home/z/swarm-ezr2 跨沙箱不变）→ 未变场景会真实复用旧账；**强制全量重跑 = 先删注释块**（本轮 `drive.py --strip-stamps`：剥离算法对齐 mutator strip-mutation-metadata，剥离后 parser IR 逐字节恒等自证）；跑完 `git checkout -- project/features/` 恢复字节原样。工作区现态 = HEAD 原样（历轮 stamp 在位），下一次 soft 运行按需 strip |
| ④语言变异账目维持 + CRAP/DRY 对账 | 392 点账无失效条件；CRAP 182；CPD 468 | 语言变异：上轮 libtorrent 协议面五文件 392 点全判定（非等价存活 0），本轮产品源与测试零改动（git/pristine 双证）→ 账目无失效条件维持。CRAP：`cargo llvm-cov --no-report` 九目标（bins 4 + g 三套件 + crate lib + hardening_protocol，cov-target 隔离 + line-tables-only）→ `cargo llvm-cov report --lcov`（stdout）双份 → `python3 project/qa/runners/crap_calc.py <lcov-ezr> <lcov-crate> project/ezr`（官方计数 = 第二节 comp≥7 ∧ cov<1.0 清单）→ **182**（ezr 64 + crate 118；crate 恒等，ezr +1 噪声带）。DRY：`.tools/pmd-bin-7.29.0/bin/pmd cpd --dir project/ezr --language rust --minimum-tokens 70`（EXIT=4=有克隆属正常）→ **468 组精确恒等**（ezr-only 131 亦恒等） |

### 对账口径
- 本轮为执行层重建 + 复跑轮：产品源码零改动，三账基线恒等（bin 1433/集成 2505 与 architect 基线逐字恒等）。
- soft 账对账：Σcells 1426（预核 = 27 feature Examples 格数机械计数）= ΣTotal 1409 + ΣFiltered 17 + ΣSkippedMuts 0，逐 feature 守恒自校全过（drive.py conservation_ok）；17 = filter 文件条目数，分布逐条对上。
- 变异面漂移修正：上轮 handoff「01-config-template 无 Examples 表 → soft 级 0 变异」过期——现行 46 行 Examples（v1.69 钦定文本锚）184 格已入本轮账；soft 未跑的轮次里规格面在变，过期结论只能靠重跑刷新（经验入 notes/testing.md）。
- CRAP/CPD 数字必须连同口径注记一起比对（见遗留受限项），总数不可与基线直接作相等断言；CRAP 官方计数 = crap_calc 输出第二节（第一节 CRAP>6 清单含 REG(cov=1) 面，271 行 ≠ 官方 182）。

### 待办与待批（未决项）
- **无待办、无 blocked、无待批**——上轮 handoff 唯一待办（软 Gherkin 验收变异执行层重建）本轮销案；执行层为会话级资产（SKILL 既定口径：放 .work/tmp/ 不入产品树），重建契约在 notes/testing.md + notes:1671 完整在档，后续轮按契约重建（本轮实测一次走通）。

### 移交建议
- 软 Gherkin 消费面全量判定 Done（零非等价存活）、三账全绿、lint 零警告、arch_check 25 规则全过（hardender Done）。
- 可选下一步（独立轮次，操作者显式启动）：
  1. `six-pack/QA`：按 qa/09 v1.68 口径实跑 runner（前置 pyte/wcwidth/libtorrent/bencodepy aliyun pip）。
  2. `six-pack/cleaner` 或 `architect`：消费本轮 CRAP 复测账（182 构成 vs 181 判例面）与 CPD 合并口径分箱差异（328/9 vs 337/11），复核残余裁决面是否需要增补登记。
  3. 产品侧如需新 feature 迭代：specifier 新需求轮。

By hardender.
