# hardender 20270101-4 正本（账目与恢复配方）

> 角色：six-pack/hardender。本轮成果：**mouse.rs 全判收官（265/265 含 5 pending 杀灭闭账）** + **bt_dialog 域三文件首扫收官（238/238）** + **ui/bt_dialog.rs 首扫部分推进（134/197）**。

## 一、变异账目（权威）

| 文件 | 总点数 | caught | timeout | unviable | missed(pending) | 状态 |
|---|---|---|---|---|---|---|
| src/app/mouse.rs | 265 | **263（历轮 168 含 5 pending 本轮转 caught + 本轮 95）** | 0 | 2（896:5 泛型 Default、739:57 Instant*Duration） | **0** | **全判收官 ✓ 零幸存零 pending** |
| src/app/bt_dialog/confirm.rs | 148 | 122 | 1 | 3 | 22 | 首扫收官 ✓（missed 移交处置） |
| src/app/bt_dialog/magnet.rs | 47 | 23 | 0 | 1 | 23 | 首扫收官 ✓（missed 移交处置） |
| src/app/bt_dialog/tree.rs | 43 | 36 | 0 | 1 | 6 | 首扫收官 ✓（missed 移交处置） |
| src/ui/bt_dialog.rs | 197 | 79 | 0 | 17（221:5 `TreeRow` 无 Default ×16 变体集群 + 1） | 38 | **部分推进 134/197，63 未判移交** |

- 账本文件（ledger/）：`judged-mo2-final.csv`（265 行）、`judged-cf1-final.csv`（148）、`judged-mg1-final.csv`（47）、`judged-tr1-final.csv`（43）、`judged-ub1-partial.csv`（134）+ `remaining-ub1.txt`（63 未判全名）。
- mouse.rs 5 pending（meta 拖拽臂 224:9/225:13/237:13/238:13/247:9）闭账载体 = `src/app/mouse_hard.rs` 尾部 `meta_mouse_*` 4 测（三态实证：4P → 注入同效突变 3P/1F → 还原 4P；`cargo mutants -F` 定向 5/5 caught，exit 0）。mouse 面 99 → 103 测，bin 全套 1594 → 1598。
- unviable 全部经编译失败性质核验（Default 替换型看返回类型有无 `Default` 实现；算子替换型看操作数 trait，如 `Instant * Duration` 无 `Mul`）。

## 二、本轮工具面改动（产品源改动仅测试侧）

- 追加 `src/app/mouse_hard.rs` 尾部 4 条杀灭测试（git diff：仅此 1 文件 +58/-0，产品代码区零改动）。
- 工具链重建按 notes/environment.md（rsproxy dated 2026-12-20 清单验证 + rustc 1.103.0-nightly 1e69bab43 与基线逐字同 commit + cargo-mutants 27.1.0 cargo install 1m30s + rsproxy sparse + 紧凑 rustflags + rust-lld 桥）；仓库落位 /home/z/my-project/swarm-ezr2 + 符号链接桥 /home/z/swarm-ezr2。
- 执行形态：j=1 顺序前台 570s 块窗，共享 `CARGO_TARGET_DIR=.work/tmp/mutants-target`；账本三件套（harvest.py + fix-unviable.py + refresh-excl.py）每窗必跑。

## 三、恢复继续执行的配方（下一会话照此续跑）

1. 工具链重建按 `project/notes/environment.md`；仓库落位 /home/z/my-project/swarm-ezr2 + `ln -sfn` 符号链接桥；`cd project/ezr` 预热共享变异 target：`CARGO_TARGET_DIR=<abs>/.work/tmp/mutants-target cargo test --bin ezr --no-run`。
2. **ui/bt_dialog.rs 续跑（63 未判）**：建 seed 快照 `.work/ledger-snapshots/ub1-seed/`（caught.txt/missed.txt/unviable.txt 三件 = `ledger/judged-ub1-partial.csv` 按首列键拆分）→ 首窗 harvest 后 `refresh-excl.py ub1` 写 `-E`=全部已判 134 名 → `tools/run-chunk.sh src/ui/bt_dialog.rs ub1 bt_dialog <日志名>` → 每窗 harvest 三件套（fix-unviable 必跑：unviable 行以快照为准防 previously_caught 吞并），至 remaining=0。
3. **download.rs 156 / tick.rs 141 首扫（未开工）**：fresh outdir（无 seed 无 -E），`run-chunk.sh src/engine/supervisor/download.rs dl1 download <日志>` / `run-chunk.sh src/app/engine/tick.rs tk1 tick <日志>`；面探针先直跑（download 100 测/46.9s、tick 44 测/66.9s，慢面单窗 4-6 点）。
4. **missed 处置（bt_dialog 域 51 + ui/bt_dialog 38 = 89 pending）**：优先杀灭测试轮（同模块 cfg(test) 尾部追加、一测一靶、先三态实证再 `cargo mutants -F` 定向收编），窄面杀手缺席的点升中面复判（`medium-run.sh`，app 面 596T/145s）；等价候选走三面证据 + 书面论证（高频模式见 notes/mutation-equivalences.md）。
5. 27.1.0 语义沿袭：--iterate 只跳 caught/unviable、missed/timeout 每窗全量重跑 → -E 排除集止损（refresh-excl 写全部已判）；共享 target 指纹污染防御 = run-chunk.sh 内置 touch + 修产品码后先 touch 再全量回归。
6. harvest 在零 missed/timeout 窗会写空 excluded-regex.txt，run-chunk.sh 的 REG-GUARD 中止属正常路径——`rm` 该文件再续跑（无排除语义）。

## 四、本轮日志索引（logs/，40 份）

- 门禁：test-baseline.log（**1594P/0F** 385.56s 上游恒等）、test-final-bin.log（**1598P/0F** 387.15s = +4 杀灭测试恒等增量）、test-prop.log（13P/0F）、fmt-baseline/fmt-final.log（0）、clippy-baseline/clippy-final.log（0/0）、mutants-list.txt（--list 6465 全量恒等）、meta-killtests.log（4 测三态实证）。
- mouse 全判：log-mo2-pending.log（5/5 caught）+ log-mo2-w1..w6（97 未判六窗收官）。
- bt_dialog 域：log-cf1-w1..w8（confirm 148 八窗）、log-mg1-w1..w4（magnet 47 四窗）、log-tr1-w1..w3（tree 43 三窗）。
- ui/bt_dialog 部分：log-ub1-w1..w7（134/197 七窗）。
