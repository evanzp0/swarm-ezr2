# wk44 收口恢复指南（20261227 hardender 会话中断保存）

## 当前进度（权威）
- 收集账本 = `project/interim/wk44/ledger/mutants.out/`（单点判定即时落盘）+ `wk44-summary.txt`（逐点结论）。
- 已判 26/31：**24 caught + 1 timeout(409:52 挂起检出) + 2 missed(165:75, 257:24——测试需修，见下)**。
- 未判 5 点 = wk44-kill.txt 第 27..31 行（431:44 三变体、437:31、439:38——按序号核对 `sed -n '27,31p' wk44-kill.txt`）。
- 13 点等价登记已写入 `project/notes/mutation-equivalences.md`（附失效条件），不需测试。

## 测试现状
- 26 个 wk44 单元测试已入库 `download.rs` tests 模块尾部（pristine 全绿 5.85s，fmt/clippy 待下会话复验）。
- 测试过滤器 = `-- "supervisor::download::tests"`（单元面秒级）。

## 两个 missed 的修复配方（已定位根因，按下改 download.rs 后重判）
1. **165:75（retire others）**：`wk44_worker_retire_reports_ok_when_others_active` 被 refused-cap 提前 Ok 绕过——worker 1 持段 + 两次 429 学习后 cap=1，iter2 起 `working(1)>=cap(1)` 早退 Ok，永不达 f>5。
   修法：测试在 launch 前预置上限 2：`hub.host_limits.refused("127.0.0.1", 2); hub.host_limits.refused("127.0.0.1", 2);`（cap=2 恒 > working(1)，cap 路不早退，f 走到 6 → real Ok / mutant Err）。
2. **257:24（unproven_copy await 仅限 200）**：`wk44_request_unproven_copy_awaits_only_on_200` 的 canned 206 缺 digest 头 → `digests_of` 空 → `unproven_copy=false` → mutant 不 await → 伪装通过。
   修法：canned 头加 `x-oss-hash-crc64ecma: 999\r\n`（validators.digests 为空 → same_digest=None → copy_by_digest 仍 false；unproven_copy 四条件齐 → mutant await 10s → 3s 超时断言杀灭）。

## 续作步骤（按序）
1. 环境重建：照 handoff 环境段（本会话已验证配方，见 notes/environment.md；工具版本逐字同前轮）。
2. 基线复核：bin ezr 起点 = 1484P + 26 = **1510P**（26 个 wk44 已入库）；g_live 1040P。
3. 按上文修两测 → `cargo test --bin ezr wk44_` pristine 全绿 → 重判点 6/8：
   `bash project/interim/wk44/wk44_collect.sh`（WK44_START 按断点；或另建只含这两行正则的 regfile 重跑）。
4. 跑剩余 5 点（WK44_START=26 续跑）。
5. 收敛判据：31 点全 caught（timeout=挂起检出可留），13 点等价登记维持。
6. 全量九目标复跑（bin ezr 1510P 起步、g_live 1040P，总账按当轮实测）+ fmt/clippy/arch_check + mutants --list 5980 恒等 + 属性 ×3。
7. handoff 重写 + complete。

## 环境重建实测记录（本轮已验证，直接照抄）
- rustup 1.29.4：rsproxy 直链 rustup-init（rsproxy.cn/rustup/dist/x86_64-unknown-linux-gnu/rustup-init，21MB 5.5MB/s）`-y --default-toolchain none`。
- 钉版 nightly-2026-12-20（rustc 1.103.0-nightly 1e69bab43）：TUNA dated 清单 200 + commit 核验后 `toolchain install --profile minimal -c rustfmt -c clippy -c llvm-tools-preview`，装完 default 即钉版。
- cargo config：aliyun sparse + git-fetch-with-cli + rustflags `["-Zunstable-options","-Clinker-features=+lld"]`；ld.lld/llvm-profdata/llvm-cov 符号链接 + `/home/z/swarm-ezr2` 桥。
- cargo-mutants 27.1.0 + cargo-llvm-cov 0.9.4（GitHub expanded_assets 实名直链）+ bb 1.13.232（.tools/bin）+ PMD 7.30.0（zip testzip OK）+ APS clone（parser/dry-checker 双探针过）+ venv QA 依赖（pyte/wcwidth/torf/libtorrent==2.1.3/bencodepy，aliyun pip）。
- 全部版本与 handoff 20261226-2 环境段逐字一致。
