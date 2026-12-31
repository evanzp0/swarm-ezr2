# hardender 20261231 正本（续跑轮账目与恢复配方）

> 角色：six-pack/hardender。授权范围（上游 handoff 待办①②③④）：worker.rs 余量全判 +
> 登记文件推进 + 孤儿测试目标补全 + 裁决②终审。本沙箱 2 核 / 前台 570s 块窗，j=1 顺序前台
> （操作者钦定不并发不后台），共享 CARGO_TARGET_DIR=.work/tmp/mutants-target。
> 续跑轮成果：**worker.rs 全判收官（129/129 零幸存）+ 10 个孤儿加固目标挂载全绿 + cmd.rs 半程（50/104）**。

## 一、变异账目（权威）

| 文件 | 总点数 | 已判 | caught | 等价 | timeout | unviable | 幸存 | 状态 |
|---|---|---|---|---|---|---|---|---|
| src/engine/planner/mod.rs | 140 | 140 | 136 | 1（185:38） | 3 | 0 | **0** | 全判 ✓（上轮） |
| src/engine/supervisor/download/worker.rs | 129 | **129** | **87** | 1（25:5） | **31** | **10** | **0** | **全判 ✓（本轮收官）** |
| src/app/cmd.rs | 104 | **50** | **32** | 0 | 0 | 0 | 1（12:5 false 宽面真幸存，待处置） | 半程（余 54 点） |
| 其余 9 登记文件（mouse 265 / textfield 257 / ui-bt_dialog 197 / download 156 / dialogs 154 / tick 141 / dialog_keys 138 / writer 109 / bt_dialog 域 238 / popups 域 168） | ~1835 | 0 | — | — | — | — | — | 未开工 |

- worker.rs 129 点账本 = `ledger/judged-worker-final.csv`（129 行权威账：caught 87 + timeout 31 +
  unviable 10（Default 替换型 E0277）+ equivalence 1）——**unviable 优先级规则**：unviable.txt 行
  优先于 previously_caught.txt（工具把 unviable 当 caught 记账，合并时颠倒会误标）。
- cmd.rs 50 点账本 = `ledger/judged-cmd-final.csv`（caught 32 + **survivor-pending 1**（12:5 false，
  宽面真幸存）+ **pending-adjudication 17**（窄面 missed 未升面裁决））+ `ledger/remaining-cmd.txt`（54 未判）。
- timeout 全部为窄面 90s 真挂起签名（receive 分发核区挂起主导 ~106s/点）。
- 等价两项书面论证见 `project/notes/mutation-equivalences.md`（planner 185:38、worker 25:5，失效条件在案）。
- **裁决②终审**：worker.rs 全量判毕零非等价幸存 → RecvState 条件拆分触发条件未成立，维持登记。

## 二、加固测试与工具面改动（产品源零改动）

- **待办④收官**：10 个孤儿 hardening 文件补 `[[test]]` 声明（Cargo.toml）+ 逐文件 0F 验证：
  bt_vocab 110P / checksum 109P / config_fallback 193P / chunk_plan 12P / engine_rate 26P /
  namegen 29P / speed_evict 15P / speed_window 19P / timefmt 12P（+ planner_hard 43P 沿袭）
  = **10 目标共 568P**。挂载修复：bt_vocab/checksum/config_fallback 补 `#[path = "model/mod.rs"] mod model;`
  （共享挂载点 tests/hardening/model/mod.rs 已含全部所需模块）；engine_rate 的 libtorrent 挂载路径
  深一层修正（`../../libtorrent/src/throttle.rs`）。
- **bt.rs 刻意不挂载**：43 行零测试脚手架（无 #[test]），其 libtorrent 时代挂载路径已过期，
  复活需挂全 libtorrent 依赖闭包（bencode/error/model/proxy/tracker/webrtc + metainfo→merkle
  → crate 根 BtError 与 bt.rs 自有 BtError 冲突）——零测试收益，留待有真实测试需求时再挂。
- **clippy 允许头**：9 个新挂载目标补 house 风格 allow 头（镜像 planner_hard），clippy --tests 0/0。
- **workspace 新基线预估**：3300（上游）+ 43（planner_hard）+ 525（本轮 9 目标新增）= 3348P/0F/4S
  ——全量 workspace 复跑未执行（2 核预算不足），移交 QA 轮实跑拨正。
- pristine 零改动证明：`diff -r src pristine/ezr-src`、`diff -r libtorrent/src pristine/lt-src` 均 0 差异
  （logs/pristine-diff-r2.txt）；bin 收尾复跑 1525P/0F（logs/test-final-bin.log）与基线恒等；
  fmt --check 0 违规；clippy --tests 0/0。

## 三、恢复继续执行的配方（下一会话照此续跑）

1. 工具链重建按 `project/notes/environment.md`（钉版 nightly-2026-12-20 + lld 桥 + cargo-mutants 27.1.0
   预编译直链 + rsproxy sparse）；`ln -sfn <swarm-ezr2> /home/z/swarm-ezr2`。
2. 仓库落位后 `cd project/ezr`，共享变异 target 预热一次：
   `CARGO_TARGET_DIR=<abs>/.work/tmp/mutants-target cargo test --bin ezr --no-run`（约 2 分钟）。
3. **cmd.rs 续跑**（余 54 点，清单 `ledger/remaining-cmd.txt`）：
   `bash <root>/.work/tmp/run-chunk.sh src/app/cmd.rs mo-cmd cmd <日志>`（工具已随本目录 tools/ 流转，
   ROOT 常量需改成本会话树路径）；excluded 集合从 judged-cmd-final.csv 重建（caught 由 --iterate 跳过，
   timeout/unviable/equivalence/pending 皆入 -E；本目录 ledger 无 cmd excluded 文件时按 CSV 重建）。
4. **cmd.rs 17 点 pending-adjudication 处置**（中面阶梯，工具 medium-run.sh）：谓词族
   （13/14/15:9、20/21/22:9）+ toast 算术（95:32×2、96:30×3，complete 面已 MISSED）+ 52:16 +
   on_err_key（141:9、142:13，dialog 面已 MISSED）+ 157:13/159:13（dialog 面已 MISSED）+
   165:9/165:12（dialog 面已 MISSED）→ 依中面阶梯升面（app 面 571T/140s 或宽面 --timeout 480）；
   **12:5 false 宽面真幸存** → 杀灭测试（cmd.rs 依赖 super::App 不可单元挂载——经 app 公共面断言
   补全跳过行为，或解耦谓词后单元挂载）或等价论证。
5. **其余 9 登记文件**按快面优先（实测吞吐：cmd 类快面 ~25 点/570s 窗 ≈ 160 点/小时；
   worker 类挂起面 ~30 点/小时）；每文件先 `cargo test --bin ezr <面>` 校准面大小与裸耗时。
6. 每块后收割（tools/harvest.py：合并 txt/快照 → judged.csv → excluded 集合 → remaining 对账；
   快照 mo-*-<标签> 到 .work/ledger-snapshots/）+ tools/book-timeouts2.sh 登记 timeout。
7. 窄面 missed 候选：中面阶梯（见 4）——**任何比窄面宽的面上的 caught/timeout 即终局证据**，
   只有 MISSED 才升面；宽面单点 --timeout 必须 ≥480（1525 测裸耗时 382s，90s 帽=全废）。
8. StructFieldDeletion 突变体（delete field X from struct Y）无视 -F 恒入扫描（27.1.0 实测）——
   定向跑先 --list 核 Found 构成，unwanted 点 -E 按全名排除。

## 四、本轮会话工具与环境要点（复现细节）

- runner（本目录 tools/，ROOT 常量为上会话路径，复用时改一行）：
  run-chunk.sh（窄面分块）/ medium-run.sh（中面，FACEARGS env 换面，默认 supervisor --skip wk44）/
  wide-run.sh（宽面 --timeout 480）/ harvest.py / book-timeouts2.sh。
- 判定账本：跨块权威账 = judged-*-final.csv（本目录）+ 快照（会话级 .work/ledger-snapshots/，不进归档）。
- cargo-mutants 27.1.0 实测补充：exit 0 全灭 / 2 有幸存 / 3 有 timeout / 1 中断；
  中面阶梯与 StructFieldDeletion 恒入扫描见 notes/testing.md「hardender 20261231 续跑轮锚」节。
- 校准面（本轮实测）：cmd 33T/5.2s、supervisor 112T/109s、supervisor --skip wk44 84T/99s、
  complete ~6T、dialog 220T/35s、err 41T/17s、app 571T/140s、全 bin 1525T/382s。
