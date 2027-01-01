# hardender 20270101 正本（账目与恢复配方）

> 角色：six-pack/hardender。本轮成果：**待办② dialogs.rs 14 pending 全部闭账（12 caught + 2 等价）**
> + **dialog_keys/mod.rs 138/138 全判收官零非等价幸存（137 caught + 1 unviable）**
> + **dialog_keys/routing.rs 136/136 首扫收官（108 caught + 1 unviable + 27 pending 升面）**
> + 11 条杀灭测试落地（dialogs_hard.rs 10 + dialog_keys/mod.rs 追加 1）+ 2 条等价论证。

## 一、变异账目（权威）

| 文件 | 总点数 | caught | unviable | equivalence | pending | 状态 |
|---|---|---|---|---|---|---|
| src/app/dialogs.rs（本轮只动 14 pending） | 154 | 140（历轮 128 + 本轮 12） | 2 | 3（历轮 cmd 不计；dialogs 本轮 +2：46:23、166:17） | 0 | **14 pending 全闭账 ✓** |
| src/app/dialog_keys/mod.rs | 138 | 137 | 1（25:5 Default 替换型） | 0 | 0 | **全判收官 ✓ 零非等价幸存** |
| src/app/dialog_keys/routing.rs（登记滞后文件，本轮新增扫判） | 136 | 108 | 1（w1 快照） | 0 | **27**（窄面+dialog 面后仍 MISSED，待 app 面/宽面/杀灭或等价） | **首扫收官，27 点升面移交** |

- dialogs.rs 权威账 = r2 正本 `interim/hardender-20261231-r2/ledger/judged-dialogs-final.csv`（历轮 140 行）+ 本轮 `ledger/judged-dialogs-upgrade.csv`（52 行，覆盖 14 pending 的本轮判定 + unwanted 复判）；两点等价论证见 `project/notes/mutation-equivalences.md`「20270101 轮」节。
- dialog_keys/mod.rs 权威账 = `ledger/judged-dk-final.csv`（138 行）。
- routing.rs 权威账 = `ledger/judged-rt-first.csv`（136 行）+ `ledger/pending-rt.txt`（27 行待升面清单）。
- routing.rs 的 27 pending 中 3 点已在 dialog 面复判仍 MISSED（130:19 `<`→`>`、137:43 `&&`→`||` 同在 speed_display_absorbs、167:9 Enter|Esc 臂删除），下一升面 = app 面。

## 二、本轮工具面改动（产品源改动仅测试侧）

- **新增** `project/ezr/src/app/dialogs_hard.rs`（10 杀灭测试，闭 dialogs.rs 12 点）+ `app/mod.rs` 3 行挂载。
- **追加** `project/ezr/src/app/dialog_keys/mod.rs` 文件尾 cfg(test) 区 1 杀灭测试（闭 401:13 + 429:9/12 三点，--list 138 逐字节恒等零位移已验证）。
- 产品源（含 dialogs.rs 函数体）逐字节零改动：pristine cmp 差异仅上述两文件 + dialogs_hard.rs，全在 cfg(test) 区/新测试文件。
- 等价论证 2 条（dialogs 46:23 parse 失败收敛、166:17 防御性门冗余）见 notes/mutation-equivalences.md。

## 三、恢复继续执行的配方（下一会话照此续跑）

1. 工具链重建按 `project/notes/environment.md`（TUNA dated dist 2026-12-20 钉版 nightly-2026-12-20 + lld 桥 + cargo-mutants 27.1.0——GitHub release 资产页漂移时走 `cargo install --locked --version 27.1.0`，rsproxy sparse 必配）；`ln -sfn <swarm-ezr2> /home/z/swarm-ezr2`。
2. `cd project/ezr`，共享变异 target 预热：`CARGO_TARGET_DIR=<abs>/.work/tmp/mutants-target cargo test --bin ezr --no-run`（冷重建 ~90s）。
3. **routing.rs 27 点升面**（清单 `ledger/pending-rt.txt`）：
   `FACEARGS="-- app" bash <正本>/tools/medium-run.sh src/app/dialog_keys/routing.rs rt-r3 '<-F 圈定>' '' <日志>`——-F 按 pending-rt.txt 全名 python re.escape 交替式（** beware：手打正则必须转义 `()` 等元字符；名字含尾随空格（如 `replace && with `、`delete match arm "g" `）时 `$` 锚要贴空格或改前缀锚**）；--timeout 150；caught 即闭账，MISSED → 宽面（wide-run.sh --timeout 480，单点/窗）或杀灭测试/等价论证（routing.rs 无自有测试，杀手在同面 dialog_keys 34 测与 app 面；杀灭测试追加到 dialog_keys/mod.rs 尾部 cfg(test) 区保零位移）。
4. **其余 7 登记文件未开工**（mouse 265 / textfield 257 / ui-bt_dialog 197 / download 156 / tick 141 / writer 109 / bt_dialog 域 238 / popups 域 168）：本轮面画像实测——textfield 31 测/0.00s、popups 2 测/0.34s、writer 1 测/0.09s、dialog_keys 34 测/4.7s、bt_dialog 74 测/12.4s、mouse 99 测/16.6s、tick 44 测/66.9s、download 100 测/46.9s；按快面优先排程，每文件先校准裸耗时再 run-chunk.sh 分块。
5. 收割纪律：每窗后 `harvest.py <outdir> <src相对路径> <标签>` → `refresh-excl.py <outdir>` → **unviable 优先级修复**（previously_caught 吞并 unviable 陷阱每窗复发：以 `ledger-snapshots/<outdir>-w1/unviable.txt` 为准把被吞行改回 unviable——本轮三处快照 dk-r3-w1/rt-r3-w1 各 1 行）。
6. cargo-mutants 27.1.0 两条实测语义（影响分窗策略）：
   - `-E` 对 **StructFieldDeletion 型无效**（绕过 -F/-E 恒入扫描；run 阶段对普通突变体生效、--list 阶段完全不显示排除效果）；--iterate 只跳 caught/unviable，**missed 每窗重跑**（field-deletion MISSED 点无法用 -E 排除 → 吞吐塌方；对策：MISSED 落定后即转杀灭测试路径，勿在窄面反复重判）。
   - 中面升级用 medium-run.sh（`FACEARGS` 传滤选串）时 -E 参数传空串即可，勿复用 run-chunk.sh 的 excluded-regex.txt 文件机制（medium/wide runner 不读该文件）。

## 四、本轮日志索引（logs/，37 份）

- 基线与门禁：test-baseline.log（**1549P/0F 开工，与上游恒等**）、test-final-bin.log（**1560P/0F 收尾** = +10 dialogs_hard +1 dk 杀灭测试）、test-prop.log（属性独立命令 13P/0F）、fmt-check*/fmt-final.log（0）、clippy-tests*/clippy-final.log（0/0）。
- dialogs.rs：chunk-dlg-app1..4（app 面升级 7 判）、chunk-dlg-kill1/kill2（杀灭测试落地后窄面复判）、chunk-dlg-fd-up（512/526 dialog 面 3 caught）。
- dialog_keys/mod.rs：chunk-dk1..6（窄面首扫 138 判）、chunk-dk-up1（dialog 面 3 caught）、chunk-dk-up2（app 面 2 MISSED）、chunk-dk-kill2/429（杀灭测试复判 2 caught）。
- dialog_keys/routing.rs：chunk-rt1..6（窄面首扫 136 判）、chunk-rt-up1/up2（dialog 面 4 caught + 3 复判 MISSED）。
