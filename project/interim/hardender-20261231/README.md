# hardender 20261231 正本（部分完成轮：变异账目与恢复配方）

> 角色：six-pack/hardender。授权范围（上游 handoff 待办2）：十三文件登记口径全量变异推进
> + worker.rs 幸存体触发裁决②。本沙箱 2 核 / 前台 570s 块窗 / 6h 沙箱窗，实测单点成本
> worker 面 ~85-110s（挂起主导）、planner 面 ~30s → 本轮完成 planner 全文件 + worker 部分，
> 余量按本配方续跑。

## 一、本轮变异账目（权威）

| 文件 | 总点数 | 已判 | caught | 等价 | timeout | unviable | 幸存 |
|---|---|---|---|---|---|---|---|
| src/engine/planner/mod.rs | 140 | **140（全判）** | 136 | 1（185:38） | 3 | 0 | **0** |
| src/engine/supervisor/download/worker.rs | 129 | 17 | 8 | 1（25:5） | 7 | 1 | **0** |
| 合计 | 269 | 157 | 144 | 2 | 10 | 1 | **0** |

- timeout = 场景日志带 "running for over 60 seconds" 真挂起签名（§87 口径），挂起=非存活闭账。
- worker 46:24 `<` unviable：`could not compile` 日志在案（logs/ 下 mo-hist 场景日志）。
- 等价两项书面论证见 `project/notes/mutation-equivalences.md`（planner 185:38 新登记、worker 25:5 现行语义重证明）。
- 宽面终审记录（窄面 missed 的归因）：planner 61:76 `>=` 宽面真幸存 → **已加加固测试杀灭**；
  worker 78:38 match guard 宽面 caught（窄面假 MISSED 销项）。

## 二、加固测试与工具面改动（产品源零改动）

- `tests/hardening/planner_hard.rs`：新增杀灭测试 `planner_resume_rejects_zero_width_saved_segment`
  （一测一靶：零宽段 `(end==start)` 必须 Err）+ 按 house 风格补 clippy 允许头（镜像 hardening_g_live.rs）。
- `Cargo.toml`：新增 `[[test]] planner_hard`（**关键**：`tests/hardening/*.rs` 全部 12 文件在当前树
  是无挂载孤儿——无 `[[test]]` 声明、无 `#[path]` 挂载点，cargo 不编译不运行；本轮为 planner_hard
  补了显式目标。其余 11 个 hardening 文件仍为孤儿，见遗留问题④）。
- 三态实证：pristine 43P/0F → 手工注入 61:76 突变体 FAILED（仅此一测红）→ 还原 43P/0F。
- 正式账本（双载体）：`--cargo-arg=--bin --cargo-arg=ezr --cargo-arg=--test --cargo-arg=planner_hard`
  + 滤选 `-- planner` → caught；杀手测试允许头改动后已重判一轮（caught 保持）。
- pristine 零改动证明：`diff -r src pristine/ezr-src` 与 `diff -r libtorrent/src pristine/lt-src` 均 0 差异
  （logs/pristine-diff.txt）。

## 三、恢复继续执行的配方（下一会话照此续跑）

1. 工具链重建按 `project/notes/environment.md`（钉版 nightly-2026-12-20 + lld 桥 + cargo-mutants 27.1.0
   预编译直链 + rsproxy sparse）；`ln -sfn <swarm-ezr2> /home/z/swarm-ezr2`。
2. 仓库落位后 `cd project/ezr`，共享变异 target 预热一次：
   `CARGO_TARGET_DIR=<abs>/.work/tmp/mutants-target cargo test --bin ezr --no-run`（约 2 分钟）。
3. 逐文件分块（j=1 前台顺序、`--iterate` 断点续跑、`--baseline skip --build-timeout 240 --timeout 90`
   （挂起主导文件可 120）、`--cargo-arg=--bin --cargo-arg=ezr` + 滤选面）：
   - **worker.rs 续跑**（剩余 112 点，清单 `ledger/remaining-worker.txt`）：`-f src/engine/supervisor/download/worker.rs
     -o .work/tmp/mo-worker -- worker`（窄面 22 测，重建 excluded 集合：`ledger/excluded-regex-worker.txt`
     以 `-E "$(cat ...)"` 排除已判 missed/timeout；caught 由 --iterate+同 -o 目录自动跳过）。
   - **其余登记文件**（未开工，`cargo mutants --list` 与 architect 20261230 正本 diff=0 为基线）：
     mouse 265 / textfield 257 / ui-bt_dialog 197 / download.rs 156 / dialogs 154 / tick 141 /
     dialog_keys 138 / writer 109 / cmd 104 / bt_dialog 域 magnet 47+tree 43+confirm 148 /
     popups 域 trackers_win 110+popups 58。快面优先（先 `cargo test --bin ezr <face>` 核命中数与裸耗时，
     内联面 0.3-5s 的文件吞吐 ~130-200 点/小时；worker 类异步挂起面 ~30 点/小时）。
4. 每块后收割（本目录 tools/harvest.py：合并 txt/快照 → judged.csv → excluded 集合 → remaining 对账；
   快照 mo-*-<标签> 到 .work/ledger-snapshots/）。
5. 窄面 missed 候选：宽面单点复判（`-F '<完整全名>' -o .work/tmp/mo-wide --iterate`，无滤选 = 全 1525 测，
   ~7 分钟/点；**-F 用完整全名，位点分组会连带兄弟位点**——本轮 planner 61:76 实证）。
6. 真幸存体处置：加固测试杀灭（tests/hardening/ 对应 *_hard.rs + 三态实证 + 双载体正式账本）
   或等价论证（mutation-hardening.md 高频模式库 + 失效条件登记 notes/mutation-equivalences.md）。
7. worker.rs 全量完成时：若仍有非等价幸存体 → 兑现 architect-review-20261230.md 裁决②
   RecvState 条件拆分方案（先补定向回归，两步各自全绿再拆分）；已判子集（17/129）零非等价幸存，
   条件未触发。

## 四、本轮会话工具与环境要点（复现细节）

- runner：`tools/run-chunk.sh <src文件> <outdir名> <滤选面> <日志名>`（timeout 570 包裹，570s 块窗）。
- 判定账本 txt 是单调用账本；跨块权威账 = judged-final.csv（本目录）+ 快照（会话级 .work/ledger-snapshots/，
  不进归档）。
- cargo-mutants 27.1.0 实测：exit 0 全灭 / 2 有幸存 / 3 有 timeout / 1 中断；`-C/--cargo-arg` 每次一个值
  （`--cargo-arg=--bin --cargo-arg=ezr` 两段写法）；`-o` 目录内再套 `mutants.out/`。
- 校准探针（worker 26:15）：`+→-` 挂起（timeout）、`+→*` caught（面 17P/5F）——runner 如实报杀后才放量。
