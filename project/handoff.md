# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/architect（20261202 架构收敛轮：模块边界裁决 + CPD 收敛裁决 + 属性测试补强）——已完成**
> 路径：specifier（pieces 显示轮 / min_split 1024 轮 / pieces 在传窗口 bug 修复轮）✓ → coder（pieces 在传窗口产品端实现轮）✓ → cleaner（CPD/CRAP 重测账 + DRY 收敛 + 死代码清理轮）✓ → **architect（本轮）** ✓ → QA
> 会话：six-pack-architect-module-boundary（上游交接 = cleaner 重测账轮 handoff；串行前台）
> 环境：rustup rsproxy 直链 rustup-init 二进制装齐（stable 1.100.1 + nightly 1.102.0 minimal+rustfmt+clippy+llvm-tools-preview，DIST_SERVER=https://rsproxy.cn，nightly 经 rust-toolchain.toml 项目钉）+ rsproxy sparse（~/.cargo/config.toml）+ 度量三件套：cargo llvm-cov 0.9.2（ghfast.top 预编译直链 → ~/.cargo/bin）/ cargo-mutants 27.1.0（同渠道）+ PMD 7.29.0（zip → .tools/pmd-bin-7.29.0，系统 Java 21）+ pyte 0.8.2 未装（本轮未运行 QA runner）
> 受限项：①QA runner APS verdict 层未重建沿袭（9 套件为产品面 runner/PTY 端到端，qa/05 runner 已按 v1.68 判据同步）——verdict 层重建归 QA 轮；②qa/05 文档 ④ 臂注记探测形态漂移沿袭——修订归 specifier/QA 轮复核（非阻塞）；③MDM 参考仓 `.tools/misterdownloadmanager` 本沙箱缺失——微口径裁决以 phase-05 条款与 D 登记为权威源；④verify_ezr.py S 段漂移沿袭（verify_v166/v167/v168 三脚本为现行 pieces 验证链，S 段重建归 QA 轮）；⑤本轮 qa/runners/ 零改动、ezr-demo 零改动、mission.md 零改动（architect 只读）

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器。需求权威 = `mission.md`（v1.68）+ `mission/phase-05.md`（v1.6：FR-05-01~14 + D95–D107，MDM 移植 + pieces 分块显示 + min_split 1024 + 在传窗口/x-y 同源）+ `mission/phase-01.md`；ezr 不做旧版本兼容沿袭。
- ezr-demo：仓库内独立子项目，pieces 在传窗口修正（v1.68）已在前轮交付，本轮零改动。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| （历轮 + MDM 移植批次 1~5 + 遗留销项轮 + 速度优化轮 + pieces 显示轮 + min_split 1024 轮 + pieces 在传窗口 bug 修复轮 + pieces 在传窗口产品端实现轮） | 规格三层（phase-05 v1.6 + mission v1.68 + features/05 v1.68 + qa/05 v1.68）+ 产品端实现 + QA runner 同步 | 已交付 | 上轮口径：bin 1216P/0F + 13 集成全绿 + clippy 零警告 + fmt 无 diff + QA runner 05 套件 7P/0F/0S（历轮 handoff 归档） |
| cleaner 重测账轮（20261202） | DRY 收敛（CPD 228→220 组）+ 死代码删除 + CRAP 收敛（+9 测）+ notes/INDEX 同步 | 已交付 | bin 1225P/0F + 13 集成全绿 + clippy 零警告 + CPD 220 组 + 行覆盖 94.8%（历轮 handoff 口径沿袭） |
| **architect 架构收敛轮（本轮，20261202）** | download.rs 机械分模块（1→7 子文件）+ bt/engine 测试巨石按域迁移（mod.rs 8083→4868 行）+ ConnActivity 下沉 model + planner 属性测试 +3 + proxy/supervisor 夹具收敛 + arch_check 规则 3 违规销除 | 已交付 | bin **1228P**/0F + 13 集成全绿（分项见当前节）+ clippy 全目标零警告 + fmt 无 diff + CPD 214 组 + 变异点 7042 + arch_check 18 规则全绿 |

### 遗留受限项（当前有效）
- **①>100 变异点文件（architect 裁决完毕，19 文件登记）**：全仓 7042 点不变（纯移动）。已拆：engine/supervisor/download.rs 552 点 → download/{mod,stop,headers,validate,worker,writer,pace,flow}.rs（机械分模块、git diff 非移动行=0；hardender 可按子文件 `--file` 分块兑现拆分收益）。其余 18 文件逐个登记不拆：textfield 226/scrollbar 223/mouse 223/pieceio 209/multiline 204/peer_id 181/ui bt_dialog 179/config 170/tracker 159/routing 145/app bt_dialog 145/planner 129/ezr-proxy 127/conn 125/ui text 122/dialogs 121/bencode 118/bt_tree 111——分发核心（mouse/routing/trackpool）、独立输入控件（textfield/multiline/scrollbar 单一职责）、编解码表（bencode/peer_id）、域内对话框（*bt_dialog/dialogs）拆分收益低于风险，model/task.rs 100 恰线不入。
- **②CPD 存量（220→214 组 / 22697→21382 token）**：bt/engine/mod.rs 148→113 组（测试巨石按域迁移后余量为引擎级场景测试固有夹具）；peerwire.rs 29 组 = handle_peer_msg 17 参调用点样板（**参数列表膨胀长分派，SKILL 判不安全，归 hardender 在变异暴露后针对性拆**）；supervisor/mod.rs 22 组 = mock server accept 循环/事件泵 match 臂各异（**场景化 e2e 本质复杂度，登记不硬凑**）；trackpool 8 / app bt_dialog 8 / ui bt_dialog 6 等小存量同理登记。
- **③QA runner APS verdict 层未重建**（沿袭）：verdict 层重建归 QA 轮。
- **④qa/05 文档 ④ 臂注记漂移**（沿袭）：修订归 specifier/QA 轮复核（非阻塞）。
- **⑤verify_ezr.py S 段漂移**（沿袭）：重建归 QA 轮。
- **⑥测试基建迁移（遗留⑥裁决完毕：不迁移）**：model/checksum.rs digest_bytes 家族与 app/stats.rs active_conn_count 仅测试引用，但集成套件经 #[path] 挂载消费其为 fixture API（g_engine/g_throttle_err 调 model::checksum::digest_bytes、engine_backfill 调 a.active_conn_count）——迁移必破坏挂载编译模型，allow(dead_code) 为挂载模型的已知代价；正解与⑦绑定。
- **⑦lib target 改造（本轮新增登记，归操作者裁决）**：多 bin 自包含设计（无 lib，crate:: 不跨 bin）是 ezr-proxy/clipboard b64 双份的根因；lib 化可共享 util、并以常规链接替代 tests/ #[path] 挂载模型（连带销⑥），但会把 property_tests 从 bin 挪到 lib、重排 bin 测试对账口径（1228 需拆 bin/lib 双口径）——需操作者裁决后单独立轮。
- **⑧engine↔bt 双向模块引用（本轮登记，不改）**：engine/mod.rs 调 bt::BtTaskCmd（命令上行）+ bt 用 engine::BtSpec/Throttle（规格与基础设施下行）；BtSpec 定义在 supervisor 属放置问题，移动牵动 15+ 引用点，收益低于风险，登记。

### 实现定义值登记（累计覆盖为最新全量）
- D95–D107 沿袭有效（操作者否决窗口开放）；历轮登记沿袭有效。**本轮无新增 D 值**（全为保持行为的结构改造与测试补强，无实现选型变更）。

## 二、当前产出情况

### 本会话产物清单（20261202 architect 架构收敛轮）
1. **download.rs 机械分模块（552 变异点文件）**（ezr src/engine/supervisor/）：
   - `download/mod.rs`（编排核：Hub/consts/download 入口/supervise/segmented/single_stream/tests）+ `download/{stop,headers,validate,worker,writer,pace,flow}.rs` 六域子文件（纯移动，`git diff` 非移动行=0；子文件顶层条目与字段/方法 pub(super) 标定，模块内等价可见性，外部 API 面零增量）。
2. **bt/engine 测试巨石按域迁移**（ezr src/bt/engine/）：
   - mod.rs 8083→4868 行：85 测试 fn 中 81 个按域迁入 conn（+710 行）/peerwire（+1363 行）/pieceio（+652 行）/trackpool（+501 行）各自 `#[cfg(test)] mod tests`；共享夹具（make_meta/fake_*_seeder/gap_* 系列）留 mod tests 并 pub(crate) + 门面 re-export（既有 `pub(crate) use tests::{flags_case, make_meta}` 模式扩展）。
3. **ConnActivity 下沉（arch_check 规则 3 违规销除）**：
   - 新 `src/model/conns.rs`（纯数据视图枚举）；engine/mod.rs 定义位改 `pub use crate::model::conns::ConnActivity`（engine::ConnActivity 既有路径全保持，app/supervisor 零改动）；ui/conns.rs 导入改走 model——ui 层 engine 直引清零，规则 3 全绿（真修复非豁免）。
4. **planner 属性测试 +3（bin 口径 1225→1228，属性测试独立对账）**（src/property_tests.rs `mod planner_props`）：
   - `prop_planner_ops_conserve_partition`（op 序列折叠：分区不变式逐 op 断言 + save→resume 往返守恒）；`prop_planner_resume_then_complete`（切一刀存档→resume→持续认领/提交必收尾）；`prop_initial_connections_bounded_and_monotone`（连接数界与单调）。engine/mod.rs 增 `#[cfg(test)] pub(crate) use planner::{...}` 门面。
5. **测试夹具收敛（CPD 220→214）**：
   - ezr-proxy.rs：提取 `http_client_with_dispatch` 夹具（4 调用位收编，−8 行/位）；supervisor/mod.rs：提取 `assert_file_filled`（4 调用位收编）。余量登记见遗留②。
6. **arch_check.sh 注记**：规则 3 节追加本轮销除断代记（修复方式、复跑全绿）。
7. **经验沉淀**：notes/architecture.md（分模块配方/迁移可见性陷阱/下沉修复法/b64 双份根因）、notes/testing.md（Planner 属性形态/挂载计数不变性/私有方法字段级断言）、notes/environment.md（终验磁盘预算 ~6G）+ INDEX 同步；跨项目条目并入 packs/_common/notes/rust.md（cargo fix --all-targets 仍删 cfg(test) 专用导入，实测复现并扩写既有条款）。

### 验证证据
| 验证项 | 结果 | 命令（cwd = project/ezr，前台串行，DEBUG=0） |
|---|---|---|
| clippy --all-targets | 零警告（clean 后全量复跑） | `cargo clippy --all-targets` |
| rustfmt | 无 diff | `cargo fmt --check` |
| 产品 bin 全量单测 | **1228P / 0F**（1225 + 属性 3） | `cargo test --bin ezr` |
| 13 集成/hardening 目标 | **全绿 0F，计数与基线逐项一致**：hardening 262 / g_appcore 987 / g_slots 250 / g_throttle_err 597 / g_proxy 16 / g_main 2 / v115 1138 / g_v147 971 / g_engine 983 / g_supervisor 957 / engine_backfill 1115 / ui_backfill 1146 / mutation 1124 | `cargo test --test <目标>` 逐目标 |
| 属性测试（独立命令独立报告） | planner_props 3P/0F（全量 property_tests 90P） | `cargo test property_tests::planner_props` |
| DRY（PMD CPD） | **214 组 / 21382 token**（220→214，minimum-tokens 70 口径不变） | `.tools/pmd-bin-7.29.0/bin/pmd cpd -d src --language rust --minimum-tokens 70` |
| 变异点扫描（scan/count） | 全仓 **7042 点**（与基线一致，纯移动不加不减） | `cargo mutants --list` |
| 自动化架构检查 | **18 规则全绿**（规则 3 违规销除后复跑） | `bash scripts/arch_check.sh` |

### 对账口径
- bin 测试：1225 → **1228**（+3 = planner 属性测试，**属性测试独立对账不计入基线对账公式**——SKILL「属性测试与常规单测对账隔离」条款；如需并入总账口径须操作者裁决）。
- 集成对账：13 套件计数与基线逐项一致、零漂移——挂载套件编译 bt/mod.rs 全树，同子树测试迁移只改模块路径不改计数（notes/testing.md 本轮条目）。
- CPD：220 → 214（−6 组构成：supervisor assert_file_filled 收编 ≈4 组 + proxy 夹具收编 ≈4 组 − bt/engine 迁移重组净增 ≈2 组 [mod.rs −135 / peerwire +29 / trackpool +8 的域内重组]）；token 21905 → 21382（−523）。
- 变异点 7042 不变：download.rs 拆分与测试迁移均为纯移动（函数集合不变）。

### 待办与待批（未决项）
- **lib target 改造裁决（遗留⑦）**：需操作者裁决是否立轮实施（收益：util 共享销 b64 双份 + 以链接替代挂载模型销⑥；代价：测试对账口径重排）。裁决前⑥维持现状。
- **engine↔bt BtSpec 放置（遗留⑧）**：登记待后续架构轮评估，非阻塞。
- 提醒沿袭：USTC 对压测 IP 有 abuse 限速，外网对表前必须 curl 对照复测环境基线（本轮未做外网压测）。

### 移交建议
- 按链顺：`six-pack/QA`（终验：9 套件全量 + APS verdict 层重建 + qa/05 文档 ④ 注记修订复核 + verify_ezr.py S 段重建）。architect 轮改动全为保持行为的结构与测试补强，QA 可直接按既有 runner 验收；对 download/ 子模块与 bt/engine 测试迁移的回归确认可复用上表 13 套件命令。
- 可选支线（操作者裁决⑦后）：lib target 改造专轮 → 随后 hardender（--file 按子文件分块变异，download/ 拆分收益在该轮兑现）。
