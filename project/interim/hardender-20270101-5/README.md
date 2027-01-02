# hardender 20270101-5 正本（账目与恢复配方）

> 角色：six-pack/hardender。本轮成果：**ui/bt_dialog.rs 全判收官（197/197）** + **bt_dialog 域三文件 51 missed 处置收官（confirm/magnet/tree 全部零非等价幸存）** + 慢面 download.rs 首扫起步（26/156）。

## 一、变异账目（权威）

| 文件 | 总点数 | caught | timeout | unviable | equivalence | missed(pending) | 状态 |
|---|---|---|---|---|---|---|---|
| src/ui/bt_dialog.rs | 197 | **179** | 0 | 18 | 0 | **0** | **全判收官 ✓ 零幸存** |
| src/app/bt_dialog/confirm.rs | 148 | **143** | 2（280:53 `&&→||`、282:17 `+=→*=` 死循环真挂起） | 3 | 0 | **0** | **全判收官 ✓ 零幸存** |
| src/app/bt_dialog/magnet.rs | 47 | **45** | 0 | 1 | 1（87:13 focus 字段删除，见 notes/mutation-equivalences.md「结构体更新语法的死差异」） | **0** | **全判收官 ✓ 零非等价幸存** |
| src/app/bt_dialog/tree.rs | 43 | **42** | 0 | 1 | 0 | **0** | **全判收官 ✓ 零幸存** |
| src/engine/supervisor/download.rs | 156 | 9 | 3 | 6 | 0 | 8 | **首扫起步 26/156，130 未判移交** |
| src/app/engine/tick.rs | 141 | — | — | — | — | — | **未开工** |

- 账本文件（ledger/）：`judged-ub1-final.csv`（197 行）、`judged-cf1-final.csv`（148）、`judged-mg1-final.csv`（47，含 equivalence 行）、`judged-tr1-final.csv`（43）、`judged-dl1-partial.csv`（26）+ `remaining-dl1.txt`（130 未判全名）+ `remaining-tick-total.txt`（tick 141）。
- 六包全量推进态：**全判收官 24 文件**（历轮 20 + 本轮 ui/bt_dialog + confirm + magnet + tree）；download.rs 26/156 部分推进（9c+3t+8m+6u，130 未判）；tick.rs 未开工。
- 杀灭测试载体（本轮 +27 测，git diff 纯追加 778 行/0 删除，产品代码区零改动）：ui/bt_dialog.rs 测试 mod 追加 6 测（几何/热区/焦点样式/滚动钳制/小尺寸边界）+ confirm.rs/magnet.rs/tree.rs 尾部 cfg(test) mods（12/4/5 测）。
- 等价登记：magnet.rs 87:13 → notes/mutation-equivalences.md「bt_dialog 域闭账轮」节（双面 MISSED + 值级证明 + 失效条件）。

## 二、本轮工具面要点（产品源改动仅测试侧）

- 工具链重建按 notes/environment.md（rsproxy dated 2026-12-20 清单验证 + rustc 1.103.0-nightly 1e69bab43 与基线逐字同 commit + cargo-mutants 27.1.0 cargo install 1m33s + rsproxy sparse + 紧凑 rustflags + rust-lld 桥）；仓库落位 /home/z/my-project/swarm-ezr2 + 符号链接桥 /home/z/swarm-ezr2。
- 执行形态：j=1 顺序前台 570s 块窗，共享 `CARGO_TARGET_DIR=.work/tmp/mutants-target`；账本三件套（harvest.py + fix-unviable.py + refresh-excl.py）每窗必跑。
- **seed 快照构造必须 `split('|', 1)`**（本轮实证：突变名含 `||` 被 `awk -F'|'` 切碎 → seed 失真 → Found 虚高 4、4 点整窗重跑）。
- 中面复判：FACEARGS 形态 = `supervisor -- --skip wk44`（前导 `--` 被 cargo-mutants 吞掉会制造全窗假 caught）；field-deletion 族无视 -F/-E，单点取证预置 previously_caught.txt 走 --iterate 跳过。

## 三、恢复继续执行的配方（下一会话照此续跑）

1. 工具链重建按 `project/notes/environment.md`；仓库落位 /home/z/my-project/swarm-ezr2 + `ln -sfn` 符号链接桥；`cd project/ezr` 预热共享变异 target：`CARGO_TARGET_DIR=<abs>/.work/tmp/mutants-target cargo test --bin ezr --no-run`。
2. **download.rs 续跑（130 未判 + 8 missed pending）**：建 seed 快照 `.work/ledger-snapshots/dl1-seed/`（caught/missed/timeout/unviable 四件 = `ledger/judged-dl1-partial.csv` 按 `split('|',1)` 拆分）→ `cp ledger/judged-dl1-partial.csv .work/tmp/dl1/judged.csv` → `refresh-excl.py dl1` 写 -E=全部已判 26 名 → `tools/run-chunk.sh src/engine/supervisor/download.rs dl1 download <日志名>` → 每窗 harvest 三件套（fix-unviable 必跑），至 remaining=0；8 missed 走杀灭测试或升中面（中面阶梯见 notes/testing.md「滤选面·账本恢复」节）。
3. **tick.rs 首扫（141 点未开工）**：fresh outdir tk1（无 seed 无 -E），`run-chunk.sh src/app/engine/tick.rs tk1 tick <日志>`；面探针先直跑（tick 面 44 测/66.9s 口径沿袭——开工前先实测复核，注意 tick 域测试数可能因本轮无关）。慢面单窗 4-8 点，排程置后。
4. **ui/bt_dialog + bt_dialog 域已收官无需回补**；唯一登记等价 = magnet.rs 87:13（见第一节），失效条件触发前不需回补。
5. 27.1.0 语义沿袭：--iterate 只跳 caught/unviable、missed/timeout 每窗全量重跑 → -E 排除集止损（refresh-excl 写全部已判）；共享 target 指纹污染防御 = run-chunk.sh 内置 touch + 修产品码后先 touch 再全量回归。
6. harvest 在零 missed/timeout 窗会写空 excluded-regex.txt，run-chunk.sh 的 REG-GUARD 中止属正常路径——`rm` 该文件再续跑（无排除语义）。

## 四、本轮日志索引（logs/，39 份）

- 门禁：test-baseline.log（**1598P/0F** 385.86s 上游恒等）、test-final-bin.log（**1625P/0F** 388.70s = +27 杀灭测试恒等增量）、test-prop.log/test-prop-final.log（13P/0F）、clippy-baseline/clippy-final.log（0/0）、fmt 全程 0。
- ui/bt_dialog 续跑：log-ub1-s1..s4（63 未判四窗收官）+ log-ub1k-1..4（53 missed 杀灭复判，exit 0 全灭）。
- bt_dialog 域：log-tr1k-1/log-tr1k-2/log-tr1k2-1（tree 6 missed）+ log-cf1k-1..2 + log-cf1k2-2..4（confirm 22 missed）+ log-mg1k-1..3 + log-mg1k2-1..3（magnet 23 missed）+ log-mg1k3-2..8（87:13 中面取证，含 FACEARGS 陷阱假账轮）。
- 慢面起步：log-dl1-1..3（download.rs 26/156）。
