# coder 20261230 正本——缝合线分模块点数对账与验证证据

> 执行件：specifier 20261230 施工单（handoff 第二节待办 1）。零行为变化（纯机械分模块）。
> 环境：钉版 nightly-2026-12-20（rustc 1.103.0-nightly 1e69bab43 2026-12-19，与 architect 轮基线同版）+ cargo-mutants 27.1.0。

## 一、产物布局（分模块结果）

| 原文件 | 现布局 | 行数 |
|---|---|---|
| src/app/bt_dialog.rs（3295 行） | src/app/bt_dialog/mod.rs（纯声明：mod magnet/tree/confirm + #[cfg(test)] mod tests） | 6 |
| | src/app/bt_dialog/magnet.rs（trackers_buf + magnet_same_target + impl App 块一） | 187 |
| | src/app/bt_dialog/tree.rs（impl Dialog 全块 + 树核算三自由函数） | 128 |
| | src/app/bt_dialog/confirm.rs（impl App 块二 + 块三） | 744 |
| | src/app/bt_dialog/tests.rs（61 测试 + 3 fixture） | 2243 |
| src/ui/popups.rs（1135 行） | src/ui/trackers_win.rs（TRACKERS_* 8 常量 + push_col/push_col_spans + trackers 域 10 项 + trackers 侧 4 测试 2 fixture） | 835 |
| | src/ui/popups.rs（余量：meta 域全域 + meta 侧 2 测试 1 fixture） | 320 |

## 二、点数对账（cargo mutants --list，正本 mutants-post-split-all.txt）

| 域 | 基线（architect 20261230 正本） | 本轮分项 | Σ | 判定 |
|---|---|---|---|---|
| app/bt_dialog 域 | src/app/bt_dialog.rs = 238 | mod.rs 0 + magnet.rs 47 + tree.rs 43 + confirm.rs 148 | **238** | 恒等 ✓ |
| ui/popups 域 | src/ui/popups.rs = 168 | trackers_win.rs 110 + popups.rs 余量 58 | **168** | 恒等 ✓ |

描述多重集逐条比对（去掉 file:line:col 前缀后排序全等）：bt_dialog 域 238↔238 全等、popups 域 168↔168 全等——搬运不增减且无语义漂移。

## 三、施工单勘误（执行中发现，按编译事实裁决）

- **wrap_by_width 双侧消费**：施工单记「仅 meta 侧消费 L98」有误——trackers 侧 push_tracker_rows（原 L674）以 `wrap_by_width(tr, TRACKERS_URL_WRAP)` 消费。处置：留 popups.rs、升 pub(super)，trackers_win.rs 头部 `use super::popups::wrap_by_width;`。
- 其余 7 项 pub(crate) 升级、4 项 pub(super) 升级与施工单普查完全一致（首轮 build 零额外可见性错误）。
- 内联 `super::` 引用：函数体内的 `super::bt_tree::` / `super::dialogs::` / `super::dialog_keys::` 引用随迁出文件全部转绝对路径（4+3+3 处），施工单「零路径改动」仅指 app 外部消费点（该口径成立：外部消费均为方法调用，ui/mod.rs:188 一行改道即完成）。

## 四、验证证据（逐刀协议 + 收尾门）

| 验证项 | 结果 | 依据（日志入本目录） |
|---|---|---|
| 基线（开工前） | cargo build 92s 全绿 + cargo test --bin ezr 1525P/0F | baseline-test-1525P.log |
| 刀 1a-①（文件→目录原子转换 + 7 项 pub(crate)） | build 5s 0 告警 + test 1525P/0F | .work/log-knife-1a-1-test.txt（会话级） |
| 刀 1a-②（magnet.rs 迁出） | build 0 告警 + test 1525P/0F | log-knife-1a-2-test.txt |
| 刀 1a-③（tree.rs 迁出） | build 0 告警 + test 1525P/0F | log-knife-1a-3-test.txt |
| 刀 1a-④（confirm.rs 迁出） | build 0 告警 + test 1525P/0F | log-knife-1a-4-test.txt |
| 刀 1a-⑤（tests.rs 迁出，mod.rs 纯声明） | build 0 告警 + test 1525P/0F | log-knife-1a-5-test.txt |
| 刀 1b-①（trackers_win.rs 拆出 + ui/mod.rs 改道） | build 0 告警 + test 1525P/0F（cargo fix --all-targets 修剪 7 项后复跑） | log-knife-1b-test.txt / log-knife-1b-test2.txt |
| cargo fmt --check | 0 违规 | 收尾执行（fmt 先写模式归一） |
| cargo clippy --all-targets | 0 error 0 warning | clippy-all-targets.log |
| arch_check 全规则 | 26 规则全过（exit 0） | arch_check.log |
| 全量回归 cargo test --workspace | **3300P / 0F / 4S**（= cleaner-r4 正本 3287P + architect 轮新增属性测试 13 条；4S 为 libtorrent live #[ignore] 实网探针，设计内） | workspace-final-3300P.log |

## 五、可见性升级清单（全部按施工单口径，编译驱动核验）

- pub(super)→pub(crate) 7 项：dlg_activate_add_bt / dlg_activate_modify_bt / add_bt_dialog_enter / modify_bt_dialog_enter / add_bt_dialog_char / modify_bt_dialog_char / parse_limit_field。
- pub(crate) 维持 9 项：open_add_bt_dialog_with / open_modify_bt_dialog / modify_dialog_entry / make_bt_spec / bt_progress_map / bt_dir_selected_size / merge_trackers / dlg_confirm_add_bt / bt_trackers_newline。
- 私有→pub(super) 4 项：magnet_same_target / bt_disk_selected_bytes / files_in_metainfo_order / new_total_of。
- 维持私有：trackers_buf（magnet.rs 自足）、trackers_win/popups 各自私有 helper。
- draw_trackers / draw_magnet_meta 维持 pub(super)（ui 层语义不变）。
