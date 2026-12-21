# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/architect（20261221 展示层协议库隔离与属性测试轮：四阶段评审违规清单全 ∅ + arch_check 规则 24 新增（ui 禁入 libtorrent，阳性对照实测）+ 规则 20 编号碰撞修正（→25）+ libtorrent 属性测试 5→12 条 + 既有属性域越界两型修复 + CRAP/变异点拆分边界裁决维持判例；产品行为零改动）**
> 路径：specifier（20261217 锁值同步）✓ → coder（20261218 crate 化轮）✓ → coder（20261218 余量移植轮）✓ → coder（20261219 轮二～轮十一）✓ → specifier（20261219/20 收口三轮）✓ → coder（20261220 遗留销项）✓ → architect（20261220 引擎下沉轮）✓ → QA（20261220 销项轮）✓ → specifier（20261220 遗留裁决轮）✓ → coder（20261220 销项轮）✓ → specifier（20261220 嵌套树改判轮）✓ → coder（20261220 全新环境基线轮）✓ → cleaner（20261220 清理轮）✓ → **architect（本轮，20261221 展示层协议库隔离与属性测试轮）**
> 会话：six-pack-architect-20261221-arch（上游交接 = cleaner 清理轮产物 + 操作者 chat 指令「执行 six-pack/architect 自行决策，不要留下遗留问题；ezr 不需要兼容旧的版本」）
> 环境：全新沙箱。rustup stable 1.100.1 + nightly 1.103.0-nightly 1e69bab43 2026-12-19（minimal+rustfmt+clippy，USTC dist 二进制直链前台装齐，与上轮同 commit 零漂移）；crates 源 rsproxy sparse 本轮全程可用（~/.cargo/config.toml replace-with 首配即用）；cargo 须 PATH 注入（~/.cargo/bin）；盘 9.9G 全程 CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 分相清理（build→三账→clean→clippy/fmt/arch）；本轮无 lld 桥接需求。度量四件（llvm-cov/mutants/PMD/bb+APS）未装机——architect 轮工具面收窄沿判例，下游加固/QA 实跑轮开工时按 coder 基线轮 handoff 记录重建。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 MDM 移植 + BT 引擎 + TUI + libtorrent crate 协议核心，引擎编排层已下沉 libtorrent）。需求权威 = `mission.md`（**v1.83**）+ `mission/phase-01.md`（v1.61）+ `phase-02.md`（v1.30）+ `phase-03.md`（v1.7）+ `phase-04.md`（v1.2）+ `phase-05.md`（v1.7）；ezr 不做旧版本兼容（操作者钦定沿袭）。
- ezr-demo：仓内 TUI 界面演示原型（镜像参照物，本轮零触碰，沿 20261109 豁免裁决）。
- 前轮链条：specifier → coder（crate 化/余量移植 轮二～轮十一）→ specifier（收口三轮）→ coder（遗留销项）→ architect（引擎下沉）→ QA（销项）→ specifier（遗留裁决轮）→ coder（销项轮）→ specifier（嵌套树改判轮）→ coder（全新环境基线轮）→ cleaner（清理轮）→ **architect（本轮：四阶段评审 + 展示层协议库隔离 + 属性测试补强，产品行为零改动）**。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| 历轮至 coder 基线轮 | phase-01/02/03/05 规格三层 + 产品端全量实现 + MDM 引擎 + libtorrent crate + 加固测试族 + 四项裁决收口 | 已交付（历轮 handoff 归档） | coder 基线轮：bin 1430P + crate 541P + 集成 2501P；clippy 0 警告 + fmt CLEAN |
| cleaner（20261220 清理轮） | CRAP 受限近似口径重建 + 20 测纯追加 + supervisor mock Range DRY 提取 + 变异点扫描 5949 登记 + notes 三文件 | 已交付（20261220 归档） | 三账 bin 1433P + crate 558P + 集成 2505P 全绿；clippy 0 + fmt CLEAN；行覆盖 ezr 96.0% / crate 89.7%；CRAP actionable 169（重推口径） |
| **architect（本轮，20261221）** | ①四阶段架构评审（UI/核心分离、依赖规则、信息隐藏、局部代码质量）违规清单全 ∅；②arch_check.sh 新增规则 24（ui 层禁入 libtorrent，阳性对照双向实测）+ 规则编号碰撞修正（原双 20 → 25）+ 头注/README 计数同步；③libtorrent 属性测试 5→12（+7：bencode 往返/holepunch 编解码/merkle 全片验证/mktorrent 对齐守恒/bucket_step 守恒/superseed 分配不变量/magnet 分类-预填互逆）；④既有属性域越界两型修复（SocketAddr scope_id 域收窄、prop_delete_deselected 重名路径唯一化——既有生成器潜伏缺陷本轮全量跑现形）；⑤CRAP 残余 169 条与变异点 >100 文件拆分边界裁决（维持判例不拆，登记于遗留受限项） | 已交付（本轮归档） | 三账全绿：bin **1433P/0F**（恒等）+ crate **565P/0F**（558+7，4 ignored）+ 集成 **2505P** exit 0（恒等）；clippy --all-targets **0 警告** + fmt --check CLEAN；arch_check **25 规则全过**；属性测试独立命令 12/12 绿 |

### 遗留受限项（当前有效）
- **已定案验收边界（非待办）**：①LSD 多播 e2e 拨号臂 = 永久 S——沙箱多播 loopback 不可达（qa/15 v1.3 定案）；②QA-MG-07 demo 演示臂 S（demo 永久豁免沿袭 20261109）；③demo PTY verify 家族沿袭不修（20261110 裁决）。
- **满载敏感点三处（非缺陷，判别法已归档 notes/testing.md）**：`reconfigure_task_limit_slows_within_burst_window`、`socks5_non_connect_command_replies_07`、`ezr-fixture stall_ms_delays_body_after_headers`——整账满载跑偶发，隔离复跑 + 整账复跑全绿即假 FAIL；本轮三账复跑零触发。
- **架构裁决登记（本轮 architect 裁定，非待办）**：①CRAP 残余 169 条维持不拆——115 条 comp≥7 = 分发核心族（keys/mouse/dialog_keys/cmd 路由、peerwire/peer/utp 协议分派、引擎 run 闭包：路由/守卫链=本质复杂度、协调枢纽拆分属不安全类，20261106/20261107 判例）+ hardender 加固消费面（config/planner/UI 原语：变异全判定存活率 0，拆分属消费面就绪形态）+ 适配器外壳（nat/upnp 守护循环、main/bin 入口：SKILL 明示排除测试工具）；54 条 comp≤6 = 异步引擎臂/网络栈路径 cov 缺口（webrtc DataChannel、metasession session_loop 错误臂、trackpool ws 族），补测性价比低，登记 hardender/QA 轮可选深化面。②变异点 >100 文件 12 个（mouse 236/textfield 226/scrollbar 223/multiline 215/bt_dialog 198+182/config 172/download 152/routing 148/planner 138/popups 127/tick 123）维持不拆（architect 20261110/20261124 判例，5949 点/101 文件）。③CPD 592 对（ezr 130 + crate 462）：crate 侧克隆集中于下沉引擎与协议编解码 wire 格式族，机械合并触及协议分支行为属不安全类，登记 hardender/cleaner 消费面。④9474 行 libtorrent/src/engine/mod.rs 协调枢纽本体维持（职责分片已在 peerwire/pieceio/trackpool/conn/shared 完成一层）。
- **度量口径登记（判例性，非缺陷）**：沿 cleaner 20261220 轮口径——CRAP 受限近似（actionable 169）、CPD = PMD 7.29 tokens 70（592 对）、变异点 = cargo-mutants --list（5949 点）；本轮产品面零改动，三度量账面不变。
- **工具链**：cargo 须 PATH 注入（~/.cargo/bin）；rust-toolchain.toml channel=nightly（当期 1.103.0-nightly 1e69bab43 2026-12-19，与上轮同 commit 无漂移）；crates 源 = rsproxy sparse（当期实测可用）；盘 9.9G 分相清理纪律见 notes/environment.md 本轮条。
- 本轮无 blocked、无待批、无待办。

### 实现定义值登记
- D151–D167 登记沿袭生效；本轮产品面零行为改动、无新增产品契约值；libtorrent/proptest-regressions/property_tests.txt 为 proptest 持久化回归样例文件（测试基建，随本轮新增保留；修正后生成器下样例可复放通过）。

## 二、当前产出情况

### 本会话产物清单
1. `project/ezr/libtorrent/src/property_tests.rs`：**属性测试 5→12（纯追加 7 条 + 既有 2 条域修复）**——新增 prop_bencode_encode_decode_roundtrip（递归 BValue encode→decode_all 全结构往返）、prop_holepunch_codec_roundtrip（三消息族 encode→parse 往返 + v4 12B/v6 24B 定长）、prop_merkle_build_layer_verify_all_pieces（层长守恒 + 全片真验 + 单字节翻转假 + 根/层不一致拒绝）、prop_bucket_step_conservation_and_clamp（take+left 守恒 + 桶容量钳制 + wait 语义）、prop_superseed_distinct_assignment_and_release（不共片/不重宣布/release 清空/满耗尽）、prop_mktorrent_v1_alignment_and_conservation（.pad 对齐/piece 数守恒/关优化无 pad）、prop_magnet_classify_prefill_and_percent_identity（40hex/64hex 判定全域一致 + 预填-解析互逆 + 无 % 解码恒等）；域修复 = prop_holepunch 生成器去 scope_id（wire 格式无 scope 载荷）+ prop_delete_deselected 文件路径唯一化（metainfo 合法域镜像）。
2. `project/ezr/scripts/arch_check.sh`：新增规则 24【展示层协议库隔离】（ui 层禁入 libtorrent 导入与内联路径，跳过注释行；规则 23 映射单源的展示侧对偶）；规则编号碰撞修正（20261205「20 base64 单源」保留、20261220「20 bt 门面纯度」重编号 25）；头注/POSITIVE-CONTROL 尾注登记本轮实测；计数同步（二十五条）。
3. `project/ezr/README.md`：验证段 arch_check 规则计数同步（20→25，陈旧计数修正沿 architect 文档计数判例）。
4. `project/notes/testing.md`：追加 3 则（SocketAddr scope_id 属性域实例/生成器域越界偶发现形与合法域镜像纪律/TestCaseError::fail 须包 Err）。
5. `project/notes/architecture.md`：追加 2 则（libtorrent 合法消费面普查口径 + 规则 24 登记与编号账目修正）。
6. `project/notes/environment.md`：追加 1 则（本沙箱镜像实测与装机清单）。
7. `project/notes/INDEX.md`：头部补本轮一行（既有惯例格式）。
8. `project/ezr/libtorrent/proptest-regressions/property_tests.txt`：proptest 持久化回归样例（新增目录，随轮保留）。
9. `project/handoff.md`：本文件。
- 产品行为零改动：全部改动 = cfg(test) 属性测试 + grep 级检查脚本 + 文档计数；产品源（cfg(test) 之外）零改动；mission/features/qa 规格三层零改动；ezr-demo 零触碰。

### 验证证据
| 验证项 | 结果 | 命令/方法 |
|---|---|---|
| 测试三账 | 主 bin **1433P/0F**（186.20s）+ crate **565P/0F**（4 ignored，42.13s）+ 集成全量 `cargo test --tests` exit 0 合计 **2505P**——bin/集成与 cleaner 基线恒等，crate 558+7 新属性自洽 | CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0，改动后终跑 |
| 属性测试独立账 | `cargo test -p libtorrent property_tests::` **12/12 绿**（5 旧 + 7 新），独立模块独立命令独立计数（与单测基线对账隔离，SKILL 口径） | 独立过滤跑 + 全量账复核 |
| 新属性有效性 | 途中 2 红均为测试域错非产品缺陷（SocketAddr scope_id 往返越界——shrink 最小输入直指 [::ffff:0.0.0.0%1]；prop_delete_deselected 重名路径——既有生成器域越界首现），按「属性红≠产品回归」判例读实现核契约后修正域，产品零改动 | proptest shrink 最小输入 + 实现源码核对 |
| lint | `cargo clippy --all-targets` **0 警告**；`cargo fmt --check` CLEAN | 改动后复跑 |
| 自动化架构检查 | `bash scripts/arch_check.sh` **25 规则全过** exit 0；规则 24 阳性对照双向实测（src/ui/popups.rs 注入真实 use 语句 → FAIL 命中 file:line 非零退出；移除后复绿） | 改动后复跑 + POSITIVE-CONTROL 记录 |
| 消费面普查 | ezr 侧 `libtorrent::` 引用面 grep 清点：engine/mod.rs（映射单点）/bt 门面/nat/supervisor/model 再导出/app bt_dialog 纯数据构造/bin mktorrent；ui 层零命中（规则化固化） | grep -rn 'libtorrent::' src/ |

### 对账口径
- 本轮为评审/裁决/测试基建轮：产品行为零改动，三账增量全部来自属性测试纯追加（crate +7）与既有属性域修复（账面计数不变），bin/集成恒等基线，账目自洽可复算。
- 属性测试独立口径：12 条不计入单测对账公式（SKILL「对账隔离」）；对账只计单测基线 1433/558/2505。
- arch_check 规则计数 25 = 规则 1–19 + 规则 20（base64 单源）+ 规则 21–24 + 规则 25（bt 门面纯度，原编号碰撞重编）；[OK] 行数 25 与规则数一一对应。
- CRAP/CPD/变异点三度量本轮零改动沿袭 cleaner 登记；后续轮以 169 条/592 对/5949 点为对比基线。
- cleaner 未运行 APS/QA e2e 套件（SKILL 边界）沿历轮判例，本轮同边界未运行；度量四件未装机沿 architect 轮工具面收窄判例。
- Inversion 受限退化沿先例：操作者授权「自行决策」即阶段 1 答案（本轮无规格歧义，未触发阶段 2）。

### 待办与待批（未决项）
- **无 blocked、无待批、无待办**——CRAP/CPD/变异点残余均为本轮裁决登记的判例面/可选深化面，非义务项。
- 环境沿袭登记（非义务）：crates 源现为 rsproxy sparse（~/.cargo/config.toml）；stable 1.100.1 + nightly 1.103.0 已在 ~/.rustup；度量四件未装机（本轮未用），加固/QA 实跑轮按 coder 基线轮 handoff 记录重建。

### 移交建议
- 规格三层与实现对齐、三账全绿、lint 零警告、自动化架构检查 25 规则全过、属性测试 12/12（architect Done）。
- 可选下一步（均为独立轮次，操作者显式启动）：
  1. `six-pack/hardender`：存量变异消费面（5949 点）与 CRAP 残余的可选深化；`.tools` 未含 bb/APS/mutator patch，须先按 coder 基线轮记录重建。
  2. `six-pack/QA`：按 qa/09 v1.68 口径实跑 runner（前置 pyte/wcwidth/libtorrent/bencodepy aliyun pip）。
  3. `bin/swarm complete` 归档收官（本轮产物已自足）。
- 产品侧后续如需新 feature 迭代：specifier 新需求轮（经操作者显式启动）。

By architect.
