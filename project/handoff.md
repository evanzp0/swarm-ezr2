# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/hardender（20261227 · 中断保存 · worker 44 点收口进行至 26/31 判定 + 13 点等价登记）**
> 路径：specifier → coder 四轮 → cleaner → architect → hardender 20261224..26-2 ✓ → **hardender（本轮 20261227：环境第 7 次重建 + 九目标基线全绿 3228P + 26 个 wk44 单元杀手测试入库 pristine 全绿 + 31 点定向收集 26/31 全判 = 24 caught + 1 timeout 挂起检出 + 2 missed 测试修复配方移交 + 13 点等价登记）**
> 会话：six-pack-hardender-20261227（上游交接 = 20261226-2 handoff + 操作者指令「执行 six-pack/hardender，自行决策，参考 libtorrent2.1.x；不并发不后台；遗留 CHAT 详述；完成后 complete 并复制 download/」）
> 环境：新沙箱第 7 次重建，全部组件与 20261226-2 环境段逐字一致（rustup 1.29.4 rsproxy / nightly-2026-12-20 rustc 1.103.0-nightly **1e69bab43** TUNA dated / aliyun sparse + lld 桥 / cargo-mutants 27.1.0 + cargo-llvm-cov 0.9.4 + bb 1.13.232 + PMD 7.30.0 + APS 双探针 / venv libtorrent==2.1.3）。顺序执行不并发、全程前台。

## ⚡ 恢复指南（下一 hardender 会话先读本节，权威细则 = project/interim/wk44/RESUME.md）

### 唯一遗留待办：worker.rs 31 点收尾（26/31 已判）

- **权威账本**：`project/interim/wk44/ledger/mutants.out/`（单点判定即时落盘）+ `project/interim/wk44/wk44-summary.txt`（26 行逐点结论）+ `wk44-kill.txt`（31 点正则清单）+ `wk44-eq.txt`（13 等价点清单）。
- **已判 26 = 24 caught + 1 timeout（409:52 挂起检出，非存活）+ 2 missed（165:75、257:24——测试修复配方已定，见下）**。
- **未判 5 点** = wk44-kill.txt 第 27..31 行（431:44 三变体、437:31、439:38）。
- **13 点等价登记**已写入 `project/notes/mutation-equivalences.md`（穷举路径收敛证明 + 失效条件），无需测试。

### 两测修复配方（改 download.rs tests 后重判）

1. **165:75**：`wk44_worker_retire_reports_ok_when_others_active` 被 refused-cap 提前 Ok 绕过（worker 1 持段 + 两次 429 学习 cap=1 → iter2 起 working(1)≥cap(1) 早退）。修法：launch 前预置 `hub.host_limits.refused("127.0.0.1", 2)` ×2，使 cap=2 恒大于 working(1)，cap 路不早退，f 走到 6 → real Ok / mutant Err。
2. **257:24**：`wk44_request_unproven_copy_awaits_only_on_200` 的 canned 206 缺 digest 头 → digests_of 空 → unproven_copy=false → mutant 伪装通过。修法：canned 头加 `x-oss-hash-crc64ecma: 999`（validators.digests 空 → same_digest=None → copy_by_digest 仍 false；unproven_copy 四条件齐 → mutant await 10s → 既有 3s 超时断言杀灭）。

### 续作步骤（按序）

1. 环境探针/重建：照 `notes/environment.md`（本轮配方已实测验证，版本逐字同前轮）。
2. 基线复核：bin ezr 起点 = 1484P + 26 = **1510P**、g_live 1040P（+2 测修复入库后再按当轮实测对账）。
3. 修两测 → `cargo test --bin ezr wk44_` pristine 全绿 → 重判点 6/8（runner = `project/interim/wk44/wk44_collect.sh`，滤选 `-- "supervisor::download::tests"`）。
4. `WK44_START=26` 续跑剩余 5 点 → 收敛判据：31 点全 caught（timeout=挂起检出可留）。
5. 全量九目标复跑（总账按当轮实测）+ 属性 ×3 + fmt/clippy/arch_check + `mutants --list` 5980 恒等 + CRAP/DRY 锚（测试入库后 CRAP/ACTIONABLE 按演进口径如实登记）。
6. handoff 重写 + complete。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 + BT 引擎 + TUI + libtorrent crate 协议核心）。需求权威 = `mission.md` + `mission/phase-01..05.md`；ezr 不做旧版本兼容。
- ezr-demo：仓内演示原型（永久豁免六包各角色）。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| 历轮至 hardender（20261226-2） | 规格三层 + 产品全量实现 + 修复族 + 测试 + 12 文件 12/12 收口 + worker 113 点全判（44 MISSED 移交）+ 软 Gherkin 1409 锚 + CRAP/DRY 锚 | 已交付（归档沿袭） | 上轮口径 |
| **hardender（本轮 20261227）** | ①环境第 7 次重建全留证（版本逐字同前轮）；②九目标基线全绿 3228P（bin ezr 1484P、g_live 1040P 逐字一致）+ fmt 0 差异 + clippy 0 警告 + arch_check 26 全过 + 属性 17P；③worker.rs 44 点按单元级直驱方案重设计：31 点 26 个 wk44 杀手测试入库（download.rs tests，pristine 26 全绿 5.85s，源文件零注释）；④定向收集 26/31 判定 = 24 caught + 1 timeout（409:52 挂起检出）+ 2 missed（修复配方移交）；⑤44 点中 13 点穷举路径分析证明等价并登记（mutation-equivalences.md，各附失效条件） | **主体交付**（31 点收尾 + 全量复跑移交，见恢复指南） | 见「验证证据」表 |

### 遗留受限项（当前有效）
- 沿袭上轮全部受限登记（QA-PL-02 等七项、choker reject 未实现、沙箱 4G×2 核前台窗口、.work/ 逐会话重建）。
- **本轮新增**：31 点收集余 5 点未判 + 2 点待修复重判；全量九目标复跑、mutants --list 恒等、CRAP/DRY 锚核验未执行（时间窗截断，非技术阻塞）。
- timeout 判定点 409:52 = 挂起检出（200s 窗 vs 套件裸 6s，≥30×，§85 timeout≠survivor），无需处置。

### 实现定义值登记
- 产品源码零改动（pristine 基准 = git HEAD 6f94c32；本会话唯一产品树改动 = download.rs 测试追加 + 本 handoff/notes/interim，`git status` 可证）。

## 二、当前产出情况

### 本会话产物清单
- `project/ezr/src/engine/supervisor/download.rs`：tests 模块尾部 +26 个 wk44 单元杀手测试与 wk_hub/wk_seq_server/wk_body/wk_assign/wk_receive/wk_save/wk_quota/wk_ep/wk_request_canned 助手（+844 行，零注释）。
- `project/notes/mutation-equivalences.md`：+1 节 13 条等价登记（附失效条件）。
- `project/interim/wk44/`：RESUME.md（恢复指南细则）+ 31 点正则清单 + 13 等价清单 + 收集 runner 脚本 + 判定账本 ledger/ + pristine 日志。
- 提交：见 git log（本会话收尾提交）。

### 验证证据（本轮）
| 验证项 | 结果 | 命令（project/ezr 下；env 见 notes/environment.md） |
|---|---|---|
| 环境探针 | rustc 1.103.0-nightly (1e69bab43 2026-12-19) 逐字恒等；mutants 27.1.0 / llvm-cov 0.9.4 / bb 1.13.232 / PMD 7.30.0 / APS 双探针 / venv libtorrent 2.1.3 | cargo mutants --version 等 |
| 基线九目标 | **3228P/0F 逐字一致**：libtorrent lib 602P/4I + hardening_protocol 18P + bin ezr **1484P** + ezr-fixture 46P + ezr-mktorrent 6P + ezr-proxy 26P + hardening_g_live **1040P** + hardening_g_main 2P + hardening_g_proxy 4P；属性 17P | 逐目标 cargo test（日志 .work/logs/baseline-*.log，会话级） |
| fmt/clippy/arch | 0 差异 / 0 警告(--all-targets) / 26 全过（基线口径；wk44 入库后 fmt 已重新通过） | cargo fmt --all -- --check 等 |
| wk44 pristine | **26 passed / 0 failed / 5.85s** | cargo test --bin ezr wk44_ |
| 定向收集 26/31 | **24 caught + 1 timeout（409:52 挂起检出）+ 2 missed（165:75/257:24 修复配方移交）**；单点命令 `cargo mutants -F <全名锚定正则> --cargo-arg=--bin --cargo-arg=ezr --build-timeout 150 --timeout 200 --baseline skip -- "supervisor::download::tests"`，共享 CARGO_TARGET_DIR=.work/tmp/mutants-target | project/interim/wk44/wk44_collect.sh + ledger/ |
| 等价分析 | 44 点中 13 点穷举路径收敛证明（finish/commit/Granted(0)/循环重读机制），登记 + 失效条件 | notes/mutation-equivalences.md |

### 对账口径
- 基线九目标与 handoff 20261226-2 数字逐字恒等（3228P = 602+18+1484+46+6+26+1040+2+4 复算自洽）。
- worker 44 点账（进行中）：31 killable（26 已判 24 caught+1 timeout+2 修复中）+ 13 等价登记 = 44；非等价存活临时口径 = 2（修复配方已定，未重判）。

### 待办与待批
- 遗留（无待批，均既定纪律内）：①两测修复 + 重判 165:75/257:24；②剩余 5 点收集；③全量九目标复跑 + mutants --list 恒等 + CRAP/DRY 锚；④handoff 重写。
- QA 套件（six-pack/QA）尚未运行。

### 移交建议
- 续跑 `bin/swarm begin six-pack/hardender`（上游交接 = 本文件），按恢复指南 1→6 完成收口后再 complete；收口后建议移交 `six-pack/QA`。
