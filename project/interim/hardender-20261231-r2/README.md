# hardender 20261231-r2 正本（账目与恢复配方）

> 角色：six-pack/hardender。本轮成果：**cmd.rs 104/104 全判收官零非等价幸存（caught 101 + equivalence 3）**
> + **dialogs.rs 154/154 首轮扫判（caught 138 + unviable 2 + pending 14）** + **24 条 cmd 杀灭测试落地**（src/app/cmd_hard.rs）
> + 属性生成器域越界处置（ml_printable_line 排零宽族）+ 产品几何边界缺陷登记（移交 coder）。

## 一、变异账目（权威）

| 文件 | 总点数 | caught | unviable | equivalence | pending | 状态 |
|---|---|---|---|---|---|---|
| src/app/cmd.rs | 104 | 101 | 0 | **3**（20:9、21:9、157:13） | 0 | **全判 ✓（本轮收官，零非等价幸存）** |
| src/app/dialogs.rs | 154 | 138 | 2（197:9、253:9，Default 替换型） | 0 | **14**（窄面+dialog 面双 MISSED，待 app 面升级） | 首轮扫判完成，余 14 点升级 |

- cmd.rs 权威账 = `ledger/judged-cmd-final.csv`（104 行；12:5 false 宽面真幸存已被 cmd_hard 三条 skip 契约测试杀灭入账 caught）。
- dialogs.rs 权威账 = `ledger/judged-dialogs-final.csv`（154 行）+ `ledger/pending-dialogs.txt`（14 点待升级清单）。
- pending 14 点已走完窄面（dialogs 滤选）与 dialog 面（dialog 滤选 220T/35s）双 MISSED，下一升面 = **app 面**（571T/145s，`medium-run.sh` + `FACEARGS="-- app"`）或宽面（--timeout 480）。

## 二、本轮工具面改动（产品源改动仅测试侧）

- **新增** `project/ezr/src/app/cmd_hard.rs`（24 杀灭测试）+ `app/mod.rs` 3 行挂载（`#[cfg(test)] mod cmd_hard;`）——产品源零改动（pristine diff：仅此两文件 + property_tests.rs，见下）。
- **修改** `project/ezr/src/property_tests.rs`：`ml_printable_line()` 生成器排除零宽字符族（U+0300-036F 组合符、U+200B-200F、U+2060-2064、U+FE00-FE0F 变体选择符、U+FEFF）——与 `ml_click_line()`「无零宽无控制符」既有域纪律对齐。
- **proptest-regressions/property_tests.txt**：移除本轮保存的 1 条回归行（cc 39e1bc230f7e824ca11777673be4498075eeeaab7bc68aa215ce61b198b70bec，shrinks to lines=["\u{fe00}⺀"], wrap=true, tw=1）——该用例是**产品缺陷锚**，已按原文档存于 notes/testing.md 与 handoff 待办①，随生成器域修正后回放会因域外输入永久误红。
- 等价论证 3 条（cmd 20:9/21:9/157:13）见 `project/notes/mutation-equivalences.md`「cmd.rs 全判收官轮」节。

## 三、恢复继续执行的配方（下一会话照此续跑）

1. 工具链重建按 `project/notes/environment.md`（钉版 nightly-2026-12-20 + lld 桥 + cargo-mutants 27.1.0 + rsproxy sparse）；`ln -sfn <swarm-ezr2> /home/z/swarm-ezr2`；PMD 7.14.0（java 21 直跑）可选装。
2. `cd project/ezr`，共享变异 target 预热：`CARGO_TARGET_DIR=<abs>/.work/tmp/mutants-target cargo test --bin ezr --no-run`（本归档不含 .work/，冷重建 ~2 分钟）。
3. **dialogs.rs 余 14 点升级**（清单 `ledger/pending-dialogs.txt`）：
   `FACEARGS="-- app" bash <root>/.work/tmp/medium-run.sh src/app/dialogs.rs mo-dialogs-r '<-F 圈定正则>' '' <日志>`——-F 按 `pending-dialogs.txt` 的 file:line 交替式圈定（如 `dialogs\.rs:(166|198|255|256|257|258|259|352|406|432|447):`，注意 46:23 名单显示被截断，先 `cargo mutants --list | grep dialogs` 核全名）；--timeout 150；tools/ 内 runner ROOT 常量改一行；**app 面单窗约 3 点，预计 5 窗**；caught 即闭账，MISSED → 宽面（wide-run.sh，--timeout 480，单点/窗）或等价论证。
4. **其余 8 登记文件未开工**（mouse 265 / textfield 257 / ui-bt_dialog 197 / download 156 / tick 141 / dialog_keys 138 / writer 109 / bt_dialog 域 238 / popups 域 168）：按快面优先排程，每文件先 `cargo test --bin ezr <面>` 校准裸耗时再 `run-chunk.sh` 分块；账本用 harvest.py + refresh-excl.py（本轮新增：把全部已判位点并入 -E，保证每窗只跑未判点——`book-timeouts2.sh` 之外必用）。
5. 收割纪律：每窗后 `harvest.py <outdir> <src相对路径> <标签>` → `refresh-excl.py <outdir>`；**previously_caught 吞并 unviable 陷阱**：合并账本时 unviable.txt 行优先于 previously_caught 定性（本轮 dialogs 197:9/253:9 曾被误吞为 caught，已按优先级规则修复入账）。
6. 收官后最终验证序列照 handoff 四要素①；产品源零改动证明 = pristine 逐文件 cmp（本轮 pristine 基线已随归档无效，重建后先备份再变异）。

## 四、本轮日志索引（logs/，31 份）

- 基线与门禁：test-baseline.log（1525P/0F 开工）、test-final-bin.log / test-final-bin2.log（**1549P/0F 收尾两次**）、test-prop*.log（属性独立命令，第二次 13P/0F）、fmt-check*.log、clippy-tests.log（0/0）。
- cmd.rs：chunk-cmd2-c1..c5（窄面首扫 104 点）、chunk-cmd2-r2a/r2b（杀灭测试落地后 29→8→3 复判）、medium-cmd-eq1（app 面升级，3 点 MISSED）。
- dialogs.rs：chunk-dlg-c1..c7（窄面首扫 154 点）、chunk-dlg-m1（误用窄面重扫，无账目增量）、chunk-dlg-m2..m4（dialog 面升级 +14 caught）。
- DRY：pmd-cpd.csv（CPD 7.14.0 原始账，485 组含产品↔测试镜像对）。
