# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/hardender（20261228 · wk44 31 点全收口 + 全量终验完成 · complete 待运行/已运行见下）**
> 路径：specifier → coder 四轮 → cleaner → architect → hardender 20261224..26-2 ✓ → hardender 20261227（中断保存）→ **hardender（本轮 20261228：wk44 31 点收敛零存活 + 九目标终验 3284P + mutants --list 5980 恒等 + CRAP/DRY 锚）**
> 会话：six-pack-hardender-20261228（上游交接 = 20261227 handoff 恢复指南 + 操作者指令「执行 six-pack/hardender，自行决策，参考 libtorrent2.1.x；不并发不后台；遗留 CHAT 详述；完成后 complete 并复制 download/」）
> 环境：第 8 次重建，与 20261226-2 环境段逐字一致（rustup 1.29.4 / nightly-2026-12-20 rustc 1.103.0-nightly **1e69bab43** / aliyun sparse + lld 桥 / cargo-mutants 27.1.0 + cargo-llvm-cov 0.9.4 + bb 1.13.232 + PMD 7.30.0 + APS 双探针 / venv libtorrent==2.1.3）。仓库落位 /home/z/my-project/swarm-ezr2（interim runner 脚本已适配此路径，无需 /home/z/swarm-ezr2 桥）。顺序执行不并发、全程前台。

## ⚡ 恢复指南（下一 hardender/QA 会话先读本节）

### wk44：已全收口（本轮完成，无遗留判定）

- **31 点终账** = 28 caught + 3 timeout（挂起检出，200s 窗 vs 套件裸 6.1s ≈33×，预授权口径）+ **0 missed + 0 存活**；权威账本 = `project/interim/wk44/wk44-final-31.txt`（逐点终态）+ `wk44-kill.txt`（正则清单）+ `wk44-eq.txt`（13 等价点，未变）。本轮会话逐批账 = `project/interim/wk44/logs/session-20261228-summary.txt`。
- **两个新 missed 的处置**（本轮发现→修测→重判 caught，配方沉淀 `project/notes/testing.md`「wk44 收口追加分录」）：
  1. `431:39 &&→||`：既有 paced 测试 81B 单批无后批（假杀灭面）→ 新增杀手测试 `wk44_receive_later_batches_never_report_working`（marker 通道双批 + cap=2→3 抬升断言）；
  2. `431:44 >→>=`：verify 零领取批（want==0）真实可达，等价论证被否决 → 新增杀手测试 `wk44_receive_zero_want_batches_never_report_working`（verify=64 + 60B 单 chunk）。
  两测入库 `download.rs` tests 模块尾部（wk44 面 28 全绿 6.1s）。

### 本轮已完成的终验（后续会话直接沿用，无需重跑除非产品码再变）

- 九目标终账 **3284P/0F** = lib libtorrent 602P/4I + hardening_protocol 18P + bin ezr **1512P**(1484+26+2) + ezr-fixture 46P + ezr-mktorrent 6P + ezr-proxy 26P + hardening_g_live **1068P**(1040+26+2) + hardening_g_main 2P + hardening_g_proxy 4P（日志 `.work/logs/final-*.log`，会话级；数字复算自洽 602+18+1512+46+6+26+1068+2+4=3284）。
- 属性 17P×3；fmt 0 差异；clippy 0 警告；arch_check 全过；`cargo mutants --list` **5980 逐行恒等**（`project/interim/wk44/logs/mutants-list-5980.log`）。
- CRAP 锚（bin 单目标直采，插桩二进制 1512P/440s）：**ACTIONABLE_COUNT=164**，逐函数尾部锚见 `project/interim/wk44/logs/crap-final.txt`（口径 = filter_lcov 段级过滤 + crap_calc comp²(1−cov)³+comp；与上轮差异按演进口径如实登记，未对上轮绝对值逐函数 diff——上轮 lcov 为会话级未持久，仅 ACTIONABLE_COUNT 与 top 函数形态可比）。
- DRY 锚（PMD CPD `--dir project/ezr/src --language rust --minimum-tokens 70`）：**2016 行克隆组明细**（`project/interim/wk44/logs/dry-post-2016.csv`，组数口径=csv 行数口径非「组数 109/475」口径——本轮未跑 stash 双扫，见遗留①）。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 + BT 引擎 + TUI + libtorrent crate 协议核心）。需求权威 = `mission.md` + `mission/phase-01..05.md`；ezr 不做旧版本兼容。
- ezr-demo：仓内演示原型（永久豁免六包各角色）。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| 历轮至 hardender（20261226-2） | 规格三层 + 产品全量实现 + 修复族 + 测试 + 12 文件 12/12 收口 + worker 113 点 + 软 Gherkin 1409 锚 | 已交付（归档沿袭） | 上轮口径 |
| hardender 20261227（中断保存） | 26 个 wk44 单元杀手测试入库 + 26/31 判定 + 13 等价登记 | 已交付（上轮 handoff） | 上轮口径 |
| **hardender（本轮 20261228）** | ①wk44 31 点全收口（28 caught + 3 timeout 挂起检出 + 0 存活，两个新 missed 各配杀手测试入库重判）；②九目标终验 3284P/0F + 属性 ×3 + fmt/clippy/arch 全绿；③mutants --list 5980 逐行恒等；④CRAP 锚 ACTIONABLE_COUNT=164 + DRY 锚明细 2016 行（口径见上）；⑤两处 nightly 新 lint 机械修正（manual_div_ceil/useless_vec，tests 区） | **主体交付**（遗留两项见下，非判定类） | 见恢复指南与本节验证证据 |

### 遗留受限项（当前有效）
- 沿袭历轮全部受限登记（QA-PL-02 等七项、choker reject 未实现、沙箱 4G×2 核前台窗口、.work/ 逐会话重建）。
- **本轮遗留**：①DRY stash 双扫未跑（净克隆增量未归因——本轮 +150 行测试入库后仅 post 态单扫，pre 态=git HEAD 7f98555 可复扫对账）；②CRAP 与上轮绝对值逐函数 diff 未做（上轮 lcov 未持久，仅 ACTIONABLE_COUNT 与尾部形态可比）；③软 Gherkin 变异本轮未复跑（feature 面未变、soft 复用不校验 implementation_hash，历轮 1409 锚维持有效）。
- timeout 判定三点（409:52、437:31、439:38）= 挂起检出，无需处置（§85 timeout≠survivor）。

### 实现定义值登记
- 产品源码零改动（pristine 基准 = git HEAD 7f98555；本轮产品树改动 = download.rs tests 模块 +2 杀手测试 +2 测试修复 +2 机械 lint 修正，净 +150/-3 行，`git diff` 可证；产品逻辑零触碰）。

## 二、当前产出情况

### 本会话产物清单
- `project/ezr/src/engine/supervisor/download.rs`：tests 尾部 +2 杀手测试（`wk44_receive_later_batches_never_report_working`、`wk44_receive_zero_want_batches_never_report_working`，零注释）+ retire/unproven_copy 两测按配方修复 + 2 行 nightly lint 机械修正。
- `project/interim/wk44/wk44-final-31.txt`：31 点逐点终态账本（新增）。
- `project/interim/wk44/logs/`：session-20261228-summary.txt（逐批判定）、crap-final.txt（CRAP 锚）、dry-post-2016.csv（DRY 明细）、mutants-list-5980.log（恒等证据）。
- `project/notes/testing.md`：+「wk44 收口追加分录」4 条（中途 claim 数批纪律、双批杀灭模板、verify 零领取批、resume 起点）。
- `project/handoff.md`：本文件（重写）。

### 验证证据（本轮终账）
| 验证项 | 结果 | 命令（project/ezr 下；env = notes/environment.md 三件套 + RUSTUP_TOOLCHAIN=nightly-2026-12-20） |
|---|---|---|
| 九目标 | **3284P/0F**（分项见恢复指南） | 逐目标 cargo test（bin ezr 382s / g_live 249s） |
| wk44 面 | 28P/0F/6.1s | cargo test --bin ezr wk44_ |
| fmt/clippy/arch | 0 差异 / 0 警告(--all-targets) / 全过 | cargo fmt --all -- --check；cargo clippy --all-targets；bash scripts/arch_check.sh |
| 属性 | 17P×3 | cargo test -p libtorrent --lib property_tests |
| mutants --list | 5980 逐行恒等 | cargo mutants --list（diff baseline 空） |
| CRAP | ACTIONABLE_COUNT=164 | 插桩管线（notes/testing.md §81 直采配方；cov-target 用后可删） |
| DRY | 2016 行明细 | pmd cpd --dir src -l rust --minimum-tokens 70（EXIT=4 正常） |
| 31 点判定 | 28 caught + 3 timeout | project/interim/wk44/wk44_collect.sh（单点 -F 形态）+ wk44-final-31.txt |

### 对账口径
- 基线→终账：+2P/bin ezr、+2P/g_live（两个新杀手测试同编入两面）；其余七目标逐字恒等。3284 = 分项复算自洽。
- wk44 44 点账（终态）：31 killable（28 caught + 3 timeout 挂起检出）+ 13 等价登记 = 44；**非等价存活 = 0**。

### 待办与待批（无待批）
- 遗留①②③见「遗留受限项」；均不影响 wk44 收口结论与下游 QA 开工。
- QA 套件（six-pack/QA）尚未运行。

### 移交建议
- 收口已完成，移交 `six-pack/QA`（`bin/swarm begin six-pack/QA`，上游交接 = 本文件）。QA 完成后流程收口。
