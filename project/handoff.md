# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/hardender（20261228-2 收口轮 · 遗留①②③全部销项 + 最终验证序列全绿）**
> 路径：specifier → coder 四轮 → cleaner → architect → hardender 20261224..26-2 ✓ → hardender 20261227（中断保存）→ hardender 20261228（wk44 31 点收敛零存活 + 九目标终验）→ **hardender 本轮 20261228-2（环境第 9 次重建 + 基线复验 + 软 Gherkin 复跑 1409 锚 + CRAP 复采 164 锚 + DRY 双扫归零 + 收口收尾）**
> 会话：six-pack-hardender-20261228-2（上游交接 = 20261228 handoff 恢复指南 + 操作者指令「执行 six-pack/hardender，自行决策，解决遗留问题，参考 libtorrent2.1.x；不并发不后台；遗留 CHAT 详述；完成后 complete 并复制 download/」）
> 环境：第 9 次重建（全新沙箱），版本与 20261226-2/20261228 环境段逐字一致：rustup 1.29.4 / nightly-2026-12-20 rustc 1.103.0-nightly **1e69bab43**（TUNA dated 清单核验后装） / cargo config aliyun sparse + git-fetch-with-cli + rustflags 紧凑形 + ld.lld/llvm-profdata/llvm-cov 符号链接（~/.local/bin） / cargo-mutants 27.1.0 + cargo-llvm-cov 0.9.4（GitHub expanded_assets 实名直链） / bb 1.13.232（.tools/bin） / PMD 7.30.0（java 21 直跑） / APS accaa33 + aps-mutator-equivalence-extension.patch 应用（clone 后 apply 成功） / venv /home/z/.venv 补装 pyte+wcwidth+torf+libtorrent==2.1.3.0+bencodepy（aliyun pip）。仓库落位 /home/z/my-project/swarm-ezr2；**符号链接桥 /home/z/swarm-ezr2 → /home/z/my-project/swarm-ezr2**（软 Gherkin stamp feature_path 复用面依赖，勿删）。顺序执行不并发、全程前台。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 + BT 引擎 + TUI + libtorrent crate 协议核心）。需求权威 = `mission.md` + `mission/phase-01..05.md`；ezr 不做旧版本兼容。
- ezr-demo：仓内演示原型（永久豁免六包各角色）。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| 历轮至 hardender（20261226-2） | 规格三层 + 产品全量实现 + 修复族 + 测试 + 12 文件 12/12 收口 + worker 113 点 + 软 Gherkin 1409 锚 | 已交付（归档沿袭） | 上轮口径 |
| hardender 20261227（中断保存） | 26 个 wk44 单元杀手测试入库 + 26/31 判定 + 13 等价登记 | 已交付（上轮 handoff） | 上轮口径 |
| hardender 20261228 | wk44 31 点全收口（28 caught + 3 timeout 挂起检出 + 0 存活）+ 九目标终验 3284P/0F + mutants --list 5980 恒等 + CRAP/DRY 锚 + 2 杀手测试入库 + 2 处 nightly lint 机械修正 | 已交付（上轮 handoff；遗留①②③登记） | 上轮口径 |
| **hardender 本轮 20261228-2** | ①第 9 次环境重建（版本逐字一致）+ 基线复验九目标 3284P/0F + fmt/clippy/arch/属性×3/--list 5980 恒等；②遗留③销项：软 Gherkin 复跑 exec 525 + reuse 884 = 1409 锚、Survived=0/Errors=0；③遗留②销项：CRAP 复采 ACTIONABLE_COUNT=164 恒等 + lcov/逐函数报告持久化（下轮起可逐函数对账）；④遗留①销项：DRY 双扫归因（净增 1 组=两杀手测试脚手架克隆）→ wk_206_server helper 提取归零（净增量 0）→ 重构后全套复验绿；⑤校准探针两轮 caught | **主体交付（无新增遗留）** | 见二节验证证据 |

### 遗留受限项（当前有效）
- 沿袭历轮全部受限登记（QA-PL-02 等七项、choker reject 未实现、沙箱 4G×2 核前台窗口、.work/ 逐会话重建）。
- 上轮遗留①②③本轮全部销项（处置与证据见二节），**无新增遗留**。
- timeout 判定三点（worker.rs 409:52、437:31、439:38）= 挂起检出，无需处置（§85 timeout≠survivor）。

### 实现定义值登记
- 产品源码逻辑零触碰；产品树本轮唯一改动 = `download.rs` tests 区 helper 提取（+40/-36，3 hunk 全在 `mod tests`，`git diff` hunk 头可证；产品函数行号零位移 = mutants --list 逐字节恒等机械证明）。

## 二、当前产出情况

### 本会话产物清单
- `project/ezr/src/engine/supervisor/download.rs`：tests 区 wk_206_server helper 提取（10L/129tok 克隆组归零）+ 两杀手测试改用 helper（字节等价重构：write! 无参格式串 ≡ write_all(header.as_bytes())）。
- `project/interim/wk44/logs/`（新增 7 件）：session-20261228-2-summary.txt（会话总账）、crap-final-20261228-2.txt（post-refactor CRAP 逐函数报告）、crap-filtered-20261228-2.lcov（段级过滤 lcov，~1.6M）、dry-pre-7f98555.txt（pre 态扫描）、dry-post-final-20261228-2.txt（终态扫描）、dry-shape-diff-20261228-2.txt（形状差归因）、mutants-list-5980-postrefactor.log（重构后 --list 恒等证据）。
- `project/interim/aps-soft/logs/session-20261228-2-summaries.txt`（新增）：软 Gherkin 27 feature 逐 feature summary 账。
- `project/notes/testing.md`：+「收口轮归因与归零链」4 条（shallow clone pre 态提取法、测试区重构零波及机械证明、lcov 持久化对应交付树、软 Gherkin 双跑记账法）。
- `project/handoff.md`：本文件（重写）。

### 验证证据（本轮终账）
| 验证项 | 结果 | 命令（project/ezr 下；env = notes/environment.md 三件套 + PATH 补 ~/.cargo/bin ~/.local/bin） |
|---|---|---|
| 九目标 | **3284P/0F**（分项：602+18+1512+46+6+26+1068+2+4） | 逐目标 cargo test（bin ezr 381.4s / g_live 248.5s；重构后 bin ezr 1512P/380.8s、g_live 1068P/248.3s 复跑恒等） |
| wk44 面 | 28P/0F/6.1s | cargo test --bin ezr wk44_ |
| fmt/clippy/arch | 0 差异 / 0 警告(--all-targets) / 全过 | cargo fmt --all -- --check；cargo clippy --all-targets；bash scripts/arch_check.sh |
| 属性 | 17P×3 | cargo test -p libtorrent --lib property_tests |
| mutants --list | 5980 逐字节恒等（重构前后两采均与上轮账本一致） | cargo mutants --list（diff 上轮账本空） |
| wk44 账本 | 28 caught + 3 timeout + 13 等价 = 44 点，非等价存活 0 | 账本 project/interim/wk44/wk44-final-31.txt + wk44-eq.txt；校准探针 worker.rs:124:65 单点 -F 重判 caught（重构前后各一轮） |
| 软 Gherkin | **exec 525 + reuse 884 = 1409 锚；Survived=0/Errors=0** | 五件套 harness（interim/aps-soft/ 四文件）+ drive.py 逐 feature；账 = interim/aps-soft/logs/session-20261228-2-summaries.txt |
| CRAP | **ACTIONABLE_COUNT=164**（两采恒等）；行覆盖 44951/55066=81.6%；逐函数 diff vs 上轮仅 3 行 | 直采管线（notes/testing.md §81）；报告 = wk44/logs/crap-final-20261228-2.txt |
| DRY | pre 117 → post(上轮树) 118（净增 +1 已归因）→ **终态 117 = 净克隆增量 0** | pmd cpd --dir src -l rust --minimum-tokens 70（EXIT=4 正常）；明细 = wk44/logs/dry-pre-7f98555.txt + dry-post-final-20261228-2.txt + dry-shape-diff-20261228-2.txt |

### 交接四要素
1. **本地验证命令清单（按序）**：①逐目标 cargo test 九目标（分项命令见验证证据表）②cargo fmt --all -- --check && cargo clippy --all-targets && bash scripts/arch_check.sh ③cargo test -p libtorrent --lib property_tests（独立显式命令）④cargo mutants --list（5980 恒等对账）⑤加固套件入口 = cargo test --bin ezr wk44_（单元面秒级）+ tests/hardening_protocol（-p libtorrent）+ hardening_g_live/g_main/g_proxy ⑥软 Gherkin（见②复现）⑦CRAP/DRY（见②复现）。
2. **会话运行时产物位置与复现**：软 Gherkin 五件套 harness 会话级位于 .work/tmp/aps-soft/（schema/generator/adapter/drive 四文件，runtime 内嵌自包含 entry.py），复现 = 从 `project/interim/aps-soft/` 复制四文件 → 建 /home/z/swarm-ezr2 符号链接桥 → `python3 drive.py /home/z/swarm-ezr2/project/features/<f>.feature <work-dir>` 逐 feature 跑（契约与守恒记账法见 notes/testing.md §91/§134 与「收口轮归因与归零链」节）；CRAP 复现 = 直采管线（插桩 cov-target → LLVM_PROFILE_FILE 直跑 → merge → export → scripts/filter_lcov.py → qa/runners/crap_calc.py <lcov> src_root）；DRY 复现 = .tools/pmd-bin-7.30.0/bin/pmd cpd --dir src -l rust --minimum-tokens 70；校准探针复现 = wk44_collect.sh 单点 -F 形态（CARGO_TARGET_DIR=.work/tmp/mutants-target 隔离）。
3. **feature 注释块与差分复用**：stamp/manifest 注释块由 mutator 自管理；本轮跑毕已 `git checkout -- project/features/` 恢复字节原样（工作区 stamp 保持上轮口径）；差分复用判据 = feature_path 逐字（依赖 /home/z/swarm-ezr2 符号链接桥）+ scenario_hash + filter hash；soft 级不校验 implementation_hash（工具设计语义）；强制全量重跑需删 stamp 注释块。
4. **等价突变体清单及失效条件**：`project/notes/mutation-equivalences.md`（worker.rs 13 点 + textfield 7 点 + bt_tree 2 点 + popups/pieces 2 点，逐条附失效条件与回补触发）；wk44-eq.txt 13 点正则清单；失效条件触发（need 域扩展/退出条件增删/分支体副作用化/消费方身份敏感化等）即回补测试。

### 对账口径
- 基线→终账：download.rs tests 区重构不改变任何目标计数（bin ezr 1512P 恒等、g_live 1068P 恒等、其余七目标零接触），3284 分项复算自洽；mutants --list 重构前后两采均与上轮账本逐字节一致 = 产品行零位移机械证明。
- 软 Gherkin：exec 525 + reuse 884 = 1409（历轮锚恒等；记账取每 feature 最新一轮，探针轮已执行部分在全量轮转为 reuse，不双计）。
- CRAP：ACTIONABLE_COUNT=164 两采恒等；逐函数终态 diff 仅 3 行（行覆盖头 44951/55066 + routing.rs:110 cov .929→1.0 退出 >6 清单），其余 415 行逐字节恒等。
- DRY：pre 7f98555 = 117 组 → 上轮树 118 组（净增 +1 组已归因）→ helper 归零后 117 组（净增量 0，残差仅行位移 2 组）。

### 待办与待批（无待批）
- 无新增遗留；历轮受限登记沿袭（不影响下游开工）。
- QA 套件（six-pack/QA）尚未运行。

### 移交建议
- 收口已完成（wk44 44 点零非等价存活 + 软 Gherkin 1409 锚 + CRAP 164 锚 + DRY 净增 0 + 九目标 3284P），移交 `six-pack/QA`（`bin/swarm begin six-pack/QA`，上游交接 = 本文件）。QA 完成后流程收口。
