# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/hardender（20261221 变异消费面加固轮：libtorrent 协议面五文件清单制差分变异 392 点全判定——351 杀 + 2 超时杀 + 30 unviable + 9 等价论证，非等价存活率 0；新建 tests/hardening_protocol.rs 18 测；产品源码零改动（git status 唯一变化 = 新增测试文件）；软 Gherkin 变异受限项登记）**
> 路径：specifier（20261217 锁值同步）✓ → coder（20261218 crate 化轮）✓ → coder（20261218 余量移植轮）✓ → coder（20261219 轮二～轮十一）✓ → specifier（20261219/20 收口三轮）✓ → coder（20261220 遗留销项）✓ → architect（20261220 引擎下沉轮）✓ → QA（20261220 销项轮）✓ → specifier（20261220 遗留裁决轮）✓ → coder（20261220 销项轮）✓ → specifier（20261220 嵌套树改判轮）✓ → coder（20261220 全新环境基线轮）✓ → cleaner（20261220 清理轮）✓ → architect（20261221 展示层协议库隔离轮）✓ → **hardender（本轮，20261221 变异消费面加固轮）**
> 会话：six-pack-hardender-20261221-hard（上游交接 = architect 20261221 轮产物 + 操作者 chat 指令「执行 six-pack/hardender 自行决策，不要留下遗留问题；ezr 不需要兼容旧的版本」）
> 环境：全新沙箱。rustup nightly-2026-12-20（rustc 1.103.0-nightly **1e69bab43 2026-12-19，与上轮基线同 commit 零漂移**，rsproxy dist dated manifest 前台装齐；**RUSTUP_TOOLCHAIN env 是唯一可靠钉定**——rustup override 树内失效，三次 auto-install 事故实录入 notes）；crates 源 rsproxy sparse；度量四件全装机（cargo-mutants 27.1.0 / cargo-llvm-cov 0.9.4 gh-proxy 预编译 + PMD 7.29.0（java 21）+ bb 1.13.230 / APS accaa33 后代 + mutator patch 干净 apply，APS bb test 11 测/51 断言 0F/0E 与基线一致）；盘 9.9G 全程 DEBUG=0 INC=0 分相清理（llvm-cov --no-report 逐目标 + 块间删二进制 + report 末段合并）。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 MDM 移植 + BT 引擎 + TUI + libtorrent crate 协议核心，引擎编排层已下沉 libtorrent）。需求权威 = `mission.md`（**v1.83**）+ `mission/phase-01.md`（v1.61）+ `phase-02.md`（v1.30）+ `phase-03.md`（v1.7）+ `phase-04.md`（v1.2）+ `phase-05.md`（v1.7）；ezr 不做旧版本兼容（操作者钦定沿袭）。
- ezr-demo：仓内 TUI 界面演示原型（镜像参照物，本轮零触碰，沿 20261109 豁免裁决）。
- 前轮链条：specifier → coder（crate 化/余量移植 轮二～轮十一）→ specifier（收口三轮）→ coder（遗留销项）→ architect（引擎下沉）→ QA（销项）→ specifier（遗留裁决轮）→ coder（销项轮）→ specifier（嵌套树改判轮）→ coder（全新环境基线轮）→ cleaner（清理轮）→ architect（展示层协议库隔离轮）→ **hardender（本轮：变异消费面加固轮）**。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| 历轮至 cleaner | phase-01/02/03/05 规格三层 + 产品端全量实现 + MDM 引擎 + libtorrent crate + 加固测试族 + 四项裁决收口 | 已交付（历轮 handoff 归档） | cleaner：三账 bin 1433P + crate 558P + 集成 2505P 全绿；CRAP actionable 169 / CPD 592 对 / 变异点 5949 点登记 |
| architect（20261221） | 四阶段评审违规清单全 ∅ + arch_check 规则 24/25 + libtorrent 属性测试 5→12 + 既有属性域修复两型 + CRAP/变异点拆分边界裁决维持判例 | 已交付（20261221 归档） | 三账 bin 1433P/0F + crate 565P/0F（4 ignored）+ 集成 2505P exit 0；clippy 0 + fmt CLEAN；arch_check 25 规则全过；属性 12/12 |
| **hardender（本轮，20261221）** | ①libtorrent 协议面五文件（superseed/holepunch/merkle/magnet/bencode，历轮未判定面）清单制差分变异 392 点全判定；②`libtorrent/tests/hardening_protocol.rs` 新建加固套件 18 测（一测一靶、精确断言；产品源文件零编辑）；③9 枚等价突变体书面论证（位域不相交恒等 ×3 / 短路卫语句 / 游标取模溢出 / 防御性条件 ×2 / 死守卫 / 空层死分支）；④CRAP/DRY/soft-Gherkin 度量复跑与口径漂移登记；⑤基线全绿恒等复验（bin 1433P + crate 565P + 集成 2505P + clippy 0 + fmt CLEAN + arch_check 25 规则 + 属性 12/12） | 已交付（本轮归档） | 变异 392 = **351 caught + 2 timeout-kill（120s 挂起证据）+ 30 unviable（E0277 活体实证）+ 9 equivalent-missed → 非等价存活率 0**；加固套件 18/18 绿；三账全绿恒等；clippy --all-targets 0 警告 + fmt --check CLEAN；arch_check 25 规则全过 |

### 遗留受限项（当前有效）
- **已定案验收边界（非待办）**：①LSD 多播 e2e 拨号臂 = 永久 S（qa/15 v1.3）；②QA-MG-07 demo 演示臂 S（demo 永久豁免沿袭）；③demo PTY verify 家族沿袭不修（20261110 裁决）。
- **满载敏感点三处（非缺陷，判别法归档 notes/testing.md）**：`reconfigure_task_limit_slows_within_burst_window`、`socks5_non_connect_command_replies_07`、`ezr-fixture stall_ms_delays_body_after_headers`——本轮三账复跑零触发。
- **软 Gherkin 验收变异 = 本轮受限项（工具在位、执行层不在位，详见二·待办与待批）**：bb/APS/mutator patch 健康且探针绿；`gherkin-mutator --level soft` 需要项目特定运行器适配器（per-job 隔离 + 值注入执行层，协议 = 行式 JSON 长驻 worker），历轮实现为会话级机器未入工作区；本项目 QA 套件为手写场景实现、运行时不消费 feature 的 example 值（01-config-template 唯一例外是注释块钦定文本契约，而该 feature 无 Examples 表 → soft 级 0 变异）——重建适配器属独立轮工作量（20261209 轮「四件套重建」同量级）。影响面：本轮未重执行 soft Gherkin 变异；历轮账目（20261209 轮守恒 1185=1168+17 全杀）即为当前有效口径——本轮 feature 文件与产品源均零改动，该账目无失效条件。
- **CRAP/CPD 口径漂移登记（非缺陷，非待办）**：①CRAP actionable 本轮实测 **181**（ezr 63 + crate 118 可加拆分）vs 基线 169：两侧行覆盖均**升**（ezr 96.0→96.7%、crate 89.7→91.5%），漂移归因 FN 分段级测量口径（debuginfo 构建形态），非代码劣化；CRAP 残余维持 architect 判例裁决（不拆）。②CPD 基线 592 对不可逐字节复现：全产品合并扫描（--dir project/ezr）= **468 组（ezr-only 131 ≈ 基线 130 ✓ + crate 337 + 跨包 11）**，crate 侧 -125 归因历轮扫描范围/旗标不可恢复（「扩面反降」先例同族）；产品零改动下无新增克隆，新加固测试文件自身 0 克隆。下游对账命令与口径见二·验证证据①④。
- **架构裁决登记（沿袭生效）**：CRAP 残余不拆（分发核心族/加固消费面/适配器外壳判例）+ 变异点 >100 文件 12 个维持不拆 + CPD 克隆消费面 + engine/mod.rs 协调枢纽维持——均沿 architect 20261110/20261124/20261221 判例。
- **工具链**：RUSTUP_TOOLCHAIN env 钉定（每调用显式 export）；crates 源 = rsproxy sparse；llvm-cov 分块口径见 notes/environment.md 本轮条。
- 本轮无 blocked、无待批；待办仅下节 soft-Gherkin 一项。

### 实现定义值登记
- D151–D167 登记沿袭生效；本轮产品面零行为改动、无新增产品契约值；libtorrent/proptest-regressions/property_tests.txt 为 proptest 持久化回归样例文件（测试基建，随轮保留）。

## 二、当前产出情况

### 本会话产物清单
1. `project/ezr/libtorrent/tests/hardening_protocol.rs`：**新建加固套件（18 测全绿）**——superseed 游标旋转语义 2 测（扫描起点=游标、步进越过已释放片）、holepunch 3 测（label 五变体精确串、2 字节载荷精确错误文案、err_code 高位字节往返 0x0001_0002）、merkle 5 测（fold_root pow2 补齐守恒、blocks_per_piece/layer 补零子树、尾部分片 verify+file_piece_len 精确值、split_layer 非 32 倍数拒绝、空层精确错误）、bencode 3 测（嵌套 list 消费长度、前导零双规则含 Display 断言、非法起始字节精确文案）、magnet 5 测（hex 半字节重叠精确 btih/btv2、percent_decode 六样精确、短前缀无 panic、41/39 字符错长度拒绝、tr 解码）。**产品树唯一新增文件（git status 唯一变化）；既有产品源文件零编辑。**
2. `project/handoff.md`：本文件。
3. `project/notes/testing.md` / `environment.md` / `architecture.md` / `notes/INDEX.md`：本轮经验按归属分流追加（cargo-mutants 树副本五条实录、等价类四则、CRAP/CPD 口径漂移、RUSTUP_TOOLCHAIN 钉定判例、llvm-cov 分块口径、superseed 引擎契约登记）。
- 产品行为零改动：git `git status --short` = 仅 `?? project/ezr/libtorrent/tests/`；pristine 逐文件 diff（libtorrent-src / ezr-src / ezr-tests / 双 Cargo.toml）全零差；mission/features/qa 规格三层零改动；ezr-demo 零触碰。

### 验证证据
| 验证项 | 结果 | 命令/方法 |
|---|---|---|
| ①本地验证命令清单（hardender 交接四要素之一，按序） | 全绿 | 1. `cargo fmt --check`（CLEAN）；2. `cargo clippy --all-targets`（0 警告）；3. `cargo test --bin ezr`（1433P/0F）；4. `cargo test -p libtorrent --lib`（565P/0F/4ign）；5. `cargo test --tests`（2505P exit 0，构成 = 1433+46+6+24+993+2+1）；6. `cargo test -p libtorrent --test hardening_protocol`（**18P/0F，本轮新增**）；7. `bash scripts/arch_check.sh`（25 规则全过 exit 0）；8. `cargo test -p libtorrent property_tests::`（12/12）；9. 变异工具（见②）；10. CRAP/DRY（见④） |
| ②变异判定（四要素之二：会话运行时产物位置与复现方法） | 392 点全判定，非等价存活率 0 | 运行时产物 `.work/tmp/mutants/<file>/mutants.out/`（caught/missed/unviable/timeout 账目 + log）与 `.work/tmp/mutation-accounts/<file>.txt` 汇总，随 complete 清除——复现：worker 副本（`cp -a project/ezr → .work/tmp/wtree`）内 `cargo mutants -p libtorrent -f libtorrent/src/<file>.rs -o <out> -j 2 -t 120 --no-shuffle --iterate -C --lib --cargo-test-arg=--test --cargo-test-arg=hardening_protocol -- <模块名>`（env：RUSTUP_TOOLCHAIN + INC=1 + DEBUG=0）；单突变体定向实证 `-F '<file>:<line>'` |
| 变异分账 | superseed 26 = 23C+3E；holepunch 76 = 73C+3U；merkle 99 = 93C+2T+2U+2E；magnet 74 = 69C+1U+4E；bencode 117 = 93C+24U | 各文件分轮 stdout + `.work/tmp/mutation-accounts/`（C=caught，T=timeout-kill，U=unviable，E=等价 missed） |
| ③软 Gherkin（受限项） | 未重执行（见遗留受限项） | 工具探针绿：APS 目录内 `bb gherkin-mutator`（usage 守卫）+ `bb test` 11/51/0F/0E |
| ④CRAP 受限近似 | actionable **181**（ezr 63 + crate 118）；行覆盖 ezr 96.7% / crate 91.5%（均 ≥ 基线） | llvm-cov --no-report 逐目标（bins + g 套件 + crate lib + hardening_protocol）→ `cargo llvm-cov report --lcov`（主包）+ `-p libtorrent` 定向重出 → `python3 project/qa/runners/crap_calc.py <lcov-ezr> <lcov-crate> project/ezr` |
| ⑤DRY（PMD CPD） | 合并口径 **468 组** = ezr-only 131（≈基线 130）+ crate 337 + 跨包 11；新测试文件 0 克隆 | `.tools/pmd-bin-7.29.0/bin/pmd cpd --dir project/ezr --language rust --minimum-tokens 70`（EXIT=4=有克隆属正常） |
| ⑥产品源零改动证明 | 双证通过 | `git status --short` 仅 `?? project/ezr/libtorrent/tests/`；pristine（`.work/tmp/pristine/`，181 文件）逐目录 `diff -rq` 全零差 |

### 对账口径
- 本轮为加固轮：产品源码零改动，三账基线恒等（bin 1433/集成 2505 与 architect 基线逐字恒等）；账面增量唯一来源 = 新加固套件 18 测（crate 侧集成新目标 hardening_protocol，独立命令独立计数；`cargo test --tests` 为根包口径不含它）。
- 变异 392 点对账：3900 点为 libtorrent crate 全量（`cargo mutants -p libtorrent --list`），本轮清单 = 五文件 392（superseed 26 + holepunch 76 + merkle 99 + magnet 74 + bencode 117）；ezr 包 5949 点（`cargo mutants --list` 与基线 5949 精确一致）历轮已判面维持。
- CRAP/CPD 数字必须连同口径注记一起比对（见遗留受限项），总数不可与基线直接作相等断言。
- 满载敏感点三处本轮零触发；度量四件本轮全装机实跑。

### 待办与待批（未决项）
- **待办一项：软 Gherkin 验收变异执行层重建**（非本轮义务、不阻塞归档）——`gherkin-mutator --level soft` 的项目运行器适配器（行式 JSON 长驻 worker 协议：请求 `{id, feature_json, generated_dir, work_dir}` → 应答 `{id, outcome, output, error, duration}`；值注入执行层需把变异 IR 重建为 feature 文件并驱动产品验收执行）。建议载体：独立轮（specifier 定执行词汇面 → coder/QA 建适配器），或操作者裁定「历轮账目 + 双轴零改动 = 账目持续有效」直接维持现状。已尝试路径：bb/APS/patch 探针全绿；`suite_config_template.py` 为唯一运行时读 feature 的套件（但其 feature 无 Examples 表）；QA 套件不消费 example 值的结论经 grep 核证。
- 无 blocked、无待批。

### 移交建议
- 变异消费面五文件 Done（零非等价存活）、三账全绿、lint 零警告、arch_check 25 规则全过（hardender Done）。
- 可选下一步（独立轮次，操作者显式启动）：
  1. `six-pack/QA`：按 qa/09 v1.68 口径实跑 runner（前置 pyte/wcwidth/libtorrent/bencodepy aliyun pip）。
  2. `six-pack/cleaner` 或 `architect`：消费本轮 CRAP 复测账（181 构成 vs 169 判例面）与 CPD 合并口径，复核残余裁决面是否需要增补登记。
  3. 软 Gherkin 执行层重建专项轮（见待办）。
- 产品侧如需新 feature 迭代：specifier 新需求轮。

By hardender.
