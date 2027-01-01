# hardender 20270101-2 正本（账目与恢复配方）

> 角色：six-pack/hardender。本轮成果：**待办① dialog_keys/routing.rs 27 pending 全部闭账（22 caught + 5 等价）→ routing.rs 136/136 全判收官零非等价幸存**
> + **待办② 四文件首扫收口：textfield.rs 257/257 全判收官（零非等价幸存）+ ui/popups.rs 58/58 + app/popups.rs 7/7 + writer.rs 109/109（薄覆盖面 missed 移交杀灭测试轮）**。

## 一、变异账目（权威）

| 文件 | 总点数 | caught | timeout | unviable | equivalence | pending | 状态 |
|---|---|---|---|---|---|---|---|
| src/app/dialog_keys/routing.rs | 136 | 130（r1 108 + dialog 面 4 + 本轮 22） | 0 | 1（w1 沿袭） | **5（本轮：167:9/191:9/197:17/207:17/72:56）** | 0 | **全判收官 ✓ 零非等价幸存** |
| src/textfield.rs | 257 | 243 | 5（246:15/373:5×2/374:11/389:42 `-` 真挂起） | 2（175:9/386:5 Default 型） | **7（历轮等价行号迁移：155:14/310:12/310:29/321:15/329:18×2/389:42 `*`）** | 0 | **全判收官 ✓ 零非等价幸存** |
| src/ui/popups.rs | 58 | 45 | 0 | 0 | 0 | **13** | 首扫收口，pending-tf→pu 清单 |
| src/app/popups.rs | 7 | 0 | 0 | 0 | 0 | **7** | 首扫收口（2 测面零覆盖） |
| src/engine/supervisor/download/writer.rs | 109 | 8 | 0 | 0 | 0 | **101** | 首扫收口（1 测面极薄） |

- routing.rs 本轮闭账构成：`ledger/judged-rt-p2.csv`（22 点全 caught，杀灭测试 9 条落 src/app/dialog_keys/routing.rs 尾部 cfg(test) `routing_pending_hard`，--list 136 恒等零位移 + fmt 后 known-answer 复判 caught 保持）+ `ledger/rt-eq-candidates.txt`（5 等价 app 面 571T 滤选全 MISSED 三面证据；论证见 notes/mutation-equivalences.md「routing.rs 27 pending 闭账轮」节）。
- textfield.rs 全判 = `ledger/judged-tf1.csv`（tf1 十窗合并，unviable 双行快照修复）；7 missed = 历轮等价类 B/D/A/C 的行号迁移形态（cleaner 20261230 拆 helper 位移），论证结构不变，见 notes/mutation-equivalences.md「textfield.rs 全判收口轮」节。
- 薄面三文件 missed 清单：`ledger/pending-pu1.txt`（13）/`pending-pa1.txt`（7）/`pending-wr1.txt`（101）——待杀灭测试轮（一测一靶先于升面）。

## 二、本轮工具面改动（产品源改动仅测试侧）

- **追加** `project/ezr/src/app/dialog_keys/routing.rs` 尾部 `#[cfg(test)] mod routing_pending_hard`（9 杀灭测试闭 22 点；产品区 313 行逐字节零改动 pristine cmp 在案，--list 136 恒等）。
- 其余全部为纯扫描判定（popups/writer/textfield 零源码改动）。

## 三、恢复继续执行的配方（下一会话照此续跑）

1. 工具链重建按 `project/notes/environment.md`（TUNA dated dist 2026-12-20 钉版 nightly-2026-12-20 + lld 桥 + cargo-mutants 27.1.0——api.github.com 403 时 `cargo install --locked --version 27.1.0` 1m30s；rsproxy sparse 必配）；`ln -sfn <swarm-ezr2> /home/z/swarm-ezr2`；仓库落位 /home/z/my-project/swarm-ezr2。
2. `cd project/ezr`，共享变异 target 预热：`CARGO_TARGET_DIR=<abs>/.work/tmp/mutants-target cargo test --bin ezr --no-run`（冷重建 ~2min）。
3. **薄面 pending 杀灭测试轮**（121 点：pu1 13 + pa1 7 + wr1 101）：先代码分析证可杀灭性 → 「一测一靶」杀灭测试（popups 域文件挂 tests/hardening/ 或 in-src cfg(test)；writer 经 supervisor 域测试面）→ 窄面复判收 caught；等价候选走论证（writer 101 点中体替换/守卫类按高频模式库先归类）。
4. **其余 4 慢面登记文件首扫未开工**（bt_dialog 域 238（74 测/12.4s）/ mouse 265（99 测/16.6s）/ download 156（100 测/46.9s）/ tick 141（44 测/66.9s）/ ui-bt_dialog 197）：run-chunk.sh 分块 + harvest/refresh-excl/fix-unviable 收割三件套（fix-unviable.py 每窗必跑）。
5. 27.1.0 语义沿袭：--iterate 只跳 caught/unviable、missed 每窗全量重跑 → refresh-excl 的 -E 全名排除集止损；StructFieldDeletion 绕过 -F/-E；-F 正则必须 re.escape、尾随空格名 `$` 锚失效。
6. popups 域登记 168 与实测 65 的口径差已登记（登记为 cleaner r2 域聚合口径，实测分文件记账为准）。

## 四、本轮日志索引（logs/，50 份）

- 基线与门禁：test-baseline.log（**1560P/0F** 382.65s 与上游恒等）、test-final-bin.log（**1569P/0F** 383.87s = +9 杀灭测试恒等增量）、test-prop.log（13P/0F）、fmt-final2.log（0）、clippy-final.log（0/0）、list-rt-after.txt（--list 6465 全量、routing 136 恒等）。
- routing.rs：rt-killtests.log（9 测首跑 P）、rt-probe1.log（手工注入 305:41 → FAIL 三态校准）、rt-restore.log（恢复 P）、rt-p2-w1/w2.log（22 caught 两窗）、rt-eq-w1/w2.log（5 等价 app 面 MISSED）、rt-fmt-probe.log（fmt 后 known-answer 复判 caught）。
- textfield.rs：tf-c1..c10.log（十窗窄面全判）。
- popups/writer：pu-c1/c2.log、pa-c1.log、wr-c1..c4.log。
