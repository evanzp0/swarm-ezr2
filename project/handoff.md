# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/cleaner（20261202 CPD/CRAP 重测账 + DRY 收敛 + 死代码清理轮）——已完成**
> 路径：specifier（pieces 显示轮 / min_split 1024 轮 / pieces 在传窗口 bug 修复轮）✓ → coder（pieces 在传窗口产品端实现轮）✓ → **cleaner（本轮）** ✓ → architect → QA
> 会话：six-pack-cleaner-cpd-crap-convergence（上游交接 = pieces 在传窗口产品端实现轮 handoff；串行前台）
> 环境：rustup rsproxy 直链 rustup-init 二进制装齐（stable 1.100.1 + nightly 1.102.0 minimal+rustfmt+clippy+llvm-tools-preview，DIST_SERVER=https://rsproxy.cn 17MB/s）+ rsproxy sparse（~/.cargo/config.toml）+ 度量三件套：cargo llvm-cov 0.9.2 / cargo-mutants 27.1.0（ghfast.top 预编译直链 → ~/.cargo/bin）+ PMD 7.29.0（zip → .tools/pmd-bin-7.29.0，系统 Java 21）+ pyte 0.8.2 未装（本轮未运行 QA runner）
> 受限项：①QA runner APS verdict 层未重建沿袭（9 套件为产品面 runner/PTY 端到端，qa/05 runner 已按 v1.68 判据同步）——verdict 层重建归 QA 轮；②qa/05 文档 ④ 臂注记探测形态漂移沿袭——修订归 specifier/QA 轮复核（非阻塞）；③MDM 参考仓 `.tools/misterdownloadmanager` 本沙箱缺失——微口径裁决以 phase-05 条款与 D 登记为权威源；④verify_ezr.py S 段漂移沿袭（verify_v166/v167/v168 三脚本为现行 pieces 验证链，S 段重建归 QA 轮）；⑤本轮 qa/runners/ 零改动、ezr-demo 零改动（demo 侧 v1.68 已在前轮交付）

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器。需求权威 = `mission.md`（v1.68）+ `mission/phase-05.md`（v1.6：FR-05-01~14 + D95–D107，MDM 移植 + pieces 分块显示 + min_split 1024 + 在传窗口/x-y 同源）+ `mission/phase-01.md`；ezr 不做旧版本兼容沿袭。
- ezr-demo：仓库内独立子项目，pieces 在传窗口修正（v1.68）已在前轮交付，本轮零改动。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| （历轮 + MDM 移植批次 1~5 + 遗留销项轮 + 速度优化轮 + pieces 显示轮 + min_split 1024 轮 + pieces 在传窗口 bug 修复轮 + pieces 在传窗口产品端实现轮） | 规格三层（phase-05 v1.6 + mission v1.68 + features/05 v1.68 + qa/05 v1.68）+ 产品端实现 + QA runner 同步 | 已交付 | 上轮口径：bin 1216P/0F + 13 集成 9291P/0F + clippy 零警告 + fmt 无 diff + QA runner 05 套件 7P/0F/0S（历轮 handoff 归档） |
| **cleaner 重测账轮（本轮，20261202）** | DRY 收敛（CPD −8 组）+ 死代码删除（不可达 BT 块 + 死枚举变体 + 12 处陈旧 suppressor）+ CRAP 收敛（+9 测）+ notes/INDEX 同步 | 已交付 | bin 1225P/0F + 13 集成全绿（分项见当前节验证证据）+ clippy 零警告 + fmt 无 diff + CPD 220 组 + 行覆盖 94.8% |

### 遗留受限项（当前有效）
- **①全仓 >100 变异点存量（归 architect 轮模块边界裁决）**：cargo mutants --list 全仓 7042 点，>100 文件 18 个（最大 engine/supervisor/download.rs 552）；本轮 cleaner 改动面中超 100：app/bt_dialog.rs 145、app/dialogs.rs 121、model/config.rs 170、ui/bt_dialog.rs 179（model/task.rs 100 恰线）。rust.md §7 判据：拆分依赖 architect 模块边界裁决，不强行拆。
- **②CPD/CRAP 存量主体（归 architect 轮）**：CPD 220 组中 bt/engine/mod.rs 内部 148 组、engine/supervisor/mod.rs 22 组、src/bin/ezr-proxy.rs 5 组为存量主体（模块边界/文件级归 architect）；CRAP bin 口径 ACTIONABLE=104 的重灾区（bt/engine/trackpool.rs、app/mouse.rs、bt/engine/mod.rs、main.rs、engine/fault.rs 等分发核心/守卫链）为本质复杂度登记，不硬凑。
- **③QA runner APS verdict 层未重建**（沿袭）：verdict 层重建归 QA 轮。
- **④qa/05 文档 ④ 臂注记漂移**（沿袭）：修订归 specifier/QA 轮复核（非阻塞）。
- **⑤verify_ezr.py S 段漂移**（沿袭）：重建归 QA 轮。
- **⑥测试基建在产品位的迁移裁决（本轮登记，归 architect）**：model/checksum.rs digest_bytes 家族（digest_bytes/hex/adler32_slice，allow(dead_code) 维持）与 app/stats.rs active_conn_count 仅测试引用（bin 单测 + integration 套件 + property_tests）；迁移涉及 tests/ 的 #[path] 挂载编译模型，随 architect 轮裁决。

### 实现定义值登记（累计覆盖为最新全量）
- D95–D107 沿袭有效（操作者否决窗口开放）；历轮登记沿袭有效。**本轮无新增 D 值**（全为保持行为清理，无实现选型变更）。

## 二、当前产出情况

### 本会话产物清单（20261202 cleaner 重测账轮）
1. **DRY 收敛（PMD CPD 228 → 220 组，克隆 token 22697 → 21905）**（ezr src/）：
   - `ui/mod.rs`：新增 `popup_frame` + `PopupSlot`（弹窗脚手架单点：overlay_rect 定位 + pos 回填 + Clear/clip/block/close-btn；Dialog/Error 双槽位）；`ui/delete.rs`、`ui/err.rs`、`ui/dialog.rs`、`ui/bt_dialog.rs` 四调用位收编（各 −17~−19 行）；`ui/about.rs`、`ui/help.rs` 拖拽定位改 overlay_rect 复用（各 −13 行）。
   - `app/mod.rs`：新增 `Dialog::blank()` 零参基座；`app/dialogs.rs`（open_add/open_modify/open_delete）、`app/cmd.rs`（open_add_dialog_with）、`app/bt_dialog.rs`（open_add_bt/open_modify_bt）六产品位改 `..Dialog::blank()` struct update（字段差异表见 notes/architecture.md）；`app/testutil.rs` 的 dialog 工厂同步收编。
   - `app/bt_dialog.rs`：提取 `trackers_buf` 辅助（两位 MultiLineBuf 构造收编）。
   - `app/testutil.rs`：新增 `uniq_home_dir`（home 下唯一临时目录样板单点），bt_dialog 3 位 + cmd 1 位测试样板收编。
   - `model/mod.rs`：`sample_task` 改委托 `Task::new_queued` + created 覆写（fixture 与构造器单点化）。
2. **死代码收敛（证据驱动）**（ezr src/）：
   - `app/restore.rs`：删除不可达第二 BT 块（17 行；前一 BT 分支以 continue 收尾，同迭代内 protocol 不变——lcov 0 命中 + 控制流双证据；历轮合并残留，即 CPD restore.rs 组实体）。
   - `ui/scrollable_panel.rs`：删除 `ScrollbarMode::None/Horizontal` 死变体（变体级 allow 删除后 clippy 显形 "never constructed"；has_horizontal 收敛为 Both 判定）。
   - 12 处陈旧 `#[allow(dead_code)]` 移除（ui/err.rs、ui/cmd.rs、ui/bt_dialog.rs 的 draw 函数——均在 ui/mod.rs 派发中被调用；model/mod.rs 的 Protocol::Bt、TaskState::PostProcessing/Seeding；model/task.rs 的 upload_speed/uploaded/seeders/peers/tracker_seeds/tracker_peers 六字段——均有 UI 读者）。
3. **CRAP 收敛（bin 口径，+9 测）**（ezr src/）：
   - `bt/metainfo.rs`：+2 测（parse 错误臂九臂可达 + announce-list 任意形态；错误臂闭包 10 行 0 命中 → 全覆盖）。
   - `model/config.rs`：+6 测（speed/bool/str-list 错误臂、代理 name/port 警告臂、expand_tilde 无 ~ 与无 home 臂、ensure_default_config 建目录+幂等、parse_speed_strict 整数直取/空数/非有限三臂、seed_exit_rule 空表 any_configured 假臂）。
   - `model/chunk/plan.rs`：+1 测（fmt_block_size 泛 MB 臂 + http_chunk_state k 越界 Empty 守卫）。
4. **登记（不硬凑，口径见遗留受限项①②⑥）**：BtTunables↔Config 字段映射孪生（supervisor↔config 17L/79t 组）、normalize_tracker_for_dedup None 臂（唯一调用面 trackers_val 先经 TrackerUrl::parse 校验必含 scheme）、config.rs:584 comp=46 分发核心 REG(cov=1)、CRAP 重灾区分发核心（trackpool 186.96/mouse 77.09/bt engine 70.07 等本质复杂度）。
5. **notes/**：architecture / testing / environment 本轮节 + INDEX 同步（弹窗脚手架单点化与 Dialog::blank 差异表 / 双 BT 块死代码形态 / suppressor 审计判据 / 挂载对账口径与 ledger 沿袭数复核 / from_toml 错误臂测试口径 / 网关长调用取消恢复）。

### 验证证据
| 验证项 | 结果 | 命令（cwd = project/ezr，前台串行） |
|---|---|---|
| clippy --all-targets | 零警告 | `cargo clippy --all-targets` |
| rustfmt | 无 diff | `cargo fmt --check` |
| 产品 bin 全量单测 | **1225P / 0F**（1216 + 本轮 9） | `cargo test --bin ezr` |
| 13 集成/hardening 目标 | **全绿 0F**：hardening 262 / g_appcore 987 / g_slots 250 / g_throttle_err 597 / g_proxy 16 / g_main 2 / v115 1138 / g_v147 971 / g_engine 983 / g_supervisor 957 / engine_backfill 1115 / ui_backfill 1146 / mutation 1124 | `cargo test --test <目标>` 逐目标 |
| 覆盖率（llvm-cov bin 口径） | 行覆盖 **94.8%**（43357/45715）；CRAP>6 共 202（ACTIONABLE 104 / REG(cov=1) 44） | `cargo llvm-cov --bin ezr --lcov --no-clean --output-path <lcov>` + `python3 qa/runners/crap_calc.py <lcov> <src_root>` |
| DRY（PMD CPD） | **220 组 / 21905 token**（minimum-tokens 70，阳性对照 EXIT=4 复核） | `.tools/pmd-bin-7.29.0/bin/pmd cpd -d src --language rust --minimum-tokens 70` |
| 变异点扫描（scan/count 模式） | 全仓 **7042 点**（未运行变异测试） | `cargo mutants --list` |

### 对账口径
- bin 测试：1216 → **1225**（+9 = metainfo 2 + config 6 + plan 1，全为本轮新增，纯追加）。
- 集成对账：各套件 Δ 与挂载面精确自洽——g_appcore/g_throttle_err/v147/g_engine/g_supervisor/engine_backfill/ui_backfill/mutation 各 **+9**（config 6 + plan 1 + metainfo 2）；g_slots **+7**（无 metainfo 挂载）；hardening **+14**（config 6 与 plan 1 在 model:: 直挂与 config_fallback 包装双挂载计双份）；g_proxy/g_main **±0**（无 model/bt 挂载）。
- **v115 实测 1138 vs ledger 沿袭 974（Δ+164）**：ledger 数字为多轮沿袭旧值（notes 中 974 自 bug27 轮起反复出现），本轮共享模块分布与 g_v147 逐模块一致（bt.engine 111 / app.engine 99 / model.config 65 全同），本轮新增面 +9 与其他套件一致——差值为 v115 专属挂载面的长期套件增长，非本轮引入（engineering.md「实测为准并记录偏差」条款登记）。
- CRAP/DRY 工具口径与历轮一致可比（llvm-cov bin 套件口径 + crap_calc.py 受限近似；PMD 7.29.0 `-l rust --minimum-tokens 70`）；历轮 ACTIONABLE 122 → 上轮沿袭 108 → 本轮 104。
- CPD −8 组构成：跨文件家族（bt_dialog↔cmd、delete/err/dialog、ui bt_dialog↔dialog、bt_dialog↔dialogs、model/mod↔task、about↔help）+ restore.rs 死块组 + Dialog 字面量家族/testutil 样板组全部收编；存量主体（bt/engine/mod.rs 148 组等）未动。

### 待办与待批（未决项）
- **无未决阻塞项。** 本轮全为保持行为清理，无实现定义值变更、无 QA runner/规格改动。
- 提醒沿袭：USTC 对压测 IP 有 abuse 限速，外网对表前必须 curl 对照复测环境基线（本轮未做外网压测）。

### 移交建议
- 按链顺：`six-pack/architect`（>100 变异点 18 文件模块边界裁决 + CPD 存量主体 bt/engine/mod.rs 148 组与 supervisor/mod.rs 22 组裁决 + 测试基建迁移裁决〈遗留受限项⑥〉+ CRAP 高 comp 分发核心裁决）→ `six-pack/QA`（终验：9 套件全量 + verdict 层重建 + qa/05 文档 ④ 注记修订复核）。
- cleaner 收敛已闭环：lint 零警告基线守住、死代码清零、DRY 跨文件家族收编、CRAP 可测臂补齐，architect 轮可直接按登记清单做模块边界裁决。
