# hardender 20270101-3 正本（账目与恢复配方）

> 角色：six-pack/hardender。本轮成果：**待办① 薄面 121 pending 杀灭测试轮全部闭账**（ui/popups.rs 58/58、app/popups.rs 7/7、writer.rs 109/109 全判收官，非等价幸存 0）+ **待办② 部分开工：mouse.rs 首扫 168/265**（余量移交）。

## 一、变异账目（权威）

| 文件 | 总点数 | caught | timeout | equivalence | pending | 状态 |
|---|---|---|---|---|---|---|
| src/ui/popups.rs | 58 | 55（历轮 45 + 本轮 10） | 0 | **3（本轮：58:24 ==、58:24 >=、76:17 >=）** | 0 | **全判收官 ✓ 零非等价幸存** |
| src/app/popups.rs | 7 | 6 | 0 | **1（本轮：5:18 <=）** | 0 | **全判收官 ✓ 零非等价幸存** |
| src/engine/supervisor/download/writer.rs | 109 | 87 | 5（70:31、134:12 等 push/close 提前 close 死循环真挂起） | **17（16 cfg(windows) 环境等价 + 292:12 *= 单发写 at 推进死更新）** | 0 | **全判收官 ✓ 零非等价幸存** |
| src/app/mouse.rs | 265 | 163 | 0 | 0（首扫未做等价论证） | **5（meta 拖拽臂）+ 97 未判** | 首扫进行中，移交续跑 |

- 本轮闭账构成：`ledger/judged-pu2.csv`（13 行 = 10 caught + 3 等价）、`judged-pa2.csv`（7 行 = 6 + 1）、`judged-wr2.csv`（109 行 = 87 caught + 5 timeout + 17 等价，含 wr3 定向补判 2 caught 并账）。
- 薄面杀灭测试落位：ui/popups.rs 尾部 `mod popups_pending_hard`（5 测）；app/popups.rs 尾部 `mod popups_hard`（4 测）；download.rs tests mod 尾部 `wr_` 前缀 17 测。--list 6465 全量恒等（测试代码不进变异清单）。
- mouse.rs 首扫账：`ledger/judged-mo1-partial.csv`（168 行）+ `ledger/remaining-mo1.txt`（97 未判全名清单）。5 个 missed 均为 meta 弹窗拖拽/点击臂（224:9、225:13、237:13、238:13、247:9）——`mouse` 面 99 测未覆盖，待升面（ui 面）或杀灭测试轮。

## 二、本轮工具面改动（产品源改动仅测试侧）

- 追加 3 处 in-src `#[cfg(test)]` 测试区（ui/popups.rs、app/popups.rs、download.rs tests mod 尾部），产品代码区零改动（git status 源码区仅这 3 个文件的测试区追加）。
- 工具链重建按 notes/environment.md（TUNA dated 2026-12-20、rustc 1e69bab43 与基线逐字同 commit、cargo-mutants 27.1.0、rsproxy sparse、紧凑 rustflags + rust-lld 桥）；仓库落位 /home/z/my-project/swarm-ezr2 + 符号链接桥 /home/z/swarm-ezr2。

## 三、恢复继续执行的配方（下一会话照此续跑）

1. 工具链重建按 `project/notes/environment.md`；仓库落位 /home/z/my-project/swarm-ezr2 + `ln -sfn` 符号链接桥；`cd project/ezr` 预热共享变异 target：`CARGO_TARGET_DIR=<abs>/.work/tmp/mutants-target cargo test --bin ezr --no-run`。
2. **mouse.rs 首扫续跑（97 未判）**：`project/interim/hardender-20270101-3/tools/` 下三件套（run-chunk.sh / harvest.py / fix-unviable.py，ROOT 常量已指向本树）。把 `ledger/remaining-mo1.txt` 的 97 全名转 -E 排除集（取补集：排除已判 168 行，从 judged-mo1-partial.csv 生成）……注意语义反转：本轮续跑口径是「只跑 remaining」——用 -F 逐名圈定不可行（97 名正则过长），改为**继续 --iterate 全文件跑 + -E 排除已判**：排除集 = judged-mo1-partial.csv 全部 168 行的 `^name$` 正则（not 仅 missed/timeout），写入 `.work/tmp/<新outdir>/excluded-regex.txt` 后 `run-chunk.sh src/app/mouse.rs <outdir> mouse <日志名>`，每窗后 harvest 三件套，直到 remaining=0。
3. mouse.rs 5 个 pending（meta 拖拽臂）：升 ui 面复判（`-- ui` 或 meta 弹窗专属滤选）或写杀灭测试（一测一靶，meta 拖拽/点击路径）。
4. 其余慢面未开工：bt_dialog 域 238（74 测/12.4s）/ ui-bt_dialog 197 / download.rs 156（100 测/46.9s）/ tick.rs 141（44 测/66.9s）——run-chunk.sh 分块 + 三件套，口径同上。
5. 27.1.0 语义沿袭：--iterate 只跳 caught/unviable、missed/timeout 每窗全量重跑 → harvest.py 的 -E 排除集止损；共享 target 指纹污染防御 = run-chunk.sh 内置 touch + 判定矛盾时 -F 单点干净探针仲裁；**修产品码后先 touch 再全量回归**（本轮实证：陈旧二进制曾让全量套件带出 180:33 突变行为假红）。
6. harvest.py 在零 missed/timeout 时会写空 excluded-regex.txt，run-chunk.sh 的 REG-GUARD 会中止——此时 `rm` 该文件再续跑（无排除语义）。

## 四、本轮日志索引（logs/，25 份）

- 门禁：test-baseline.log（**1569P/0F** 382.57s 上游恒等）、test-final-bin.log（**1594P/0F** 385.73s = +25 测恒等增量）、test-prop.log（13P/0F）、fmt-check/fmt-final.log（0）、clippy-final.log（0/0）、mutants-list.txt（--list 6465 全量）。
- 薄面复判：log-pu2-w1（10c+3m）、log-pa2-w1（6c+1m）、log-wr2-w1..w5（87c+5t+17m 五窗）、log-wr3-w1（定向补判 2 caught）。
- 慢面首扫：log-mo1-w1..w10（168/265 十窗）。
