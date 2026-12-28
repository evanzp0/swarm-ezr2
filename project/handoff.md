# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/QA（20261228 终验轮 · 27 套件全量实跑 325P/0F + CRAP/DRY 双锚恒等 + 终验序列全绿 → six-pack 工作流完结）**
> 路径：specifier → coder 四轮 → cleaner → architect → hardender 20261224..26-2 ✓ → hardender 20261227（中断保存）→ hardender 20261228 → hardender 20261228-2 ✓ → **QA 本轮 20261228（第 10 次环境重建 + 九目标复验 + 27 套件全量实跑 + CRAP 164 锚 + DRY 117 锚）→ Done**
> 会话：six-pack-QA-20261228（上游交接 = 20261228-2 handoff + 操作者指令「执行 six-pack/QA，遇到问题在合理和正确的前提下自行决策，解决遗留问题，参考 libtorrent2.1.x；不并发不后台；遗留 CHAT 详述；完成后 complete 并复制 download/」）
> 环境：第 10 次重建（全新沙箱），与 20261228-2 环境段逐字一致：rustup 1.29.4 / nightly-2026-12-20 rustc 1.103.0-nightly **1e69bab43**（TUNA dated 清单核验后装，rust-toolchain.toml 已钉 dated 无浮动风险） / cargo config aliyun sparse + git-fetch-with-cli + rustflags 紧凑形 + ld.lld/llvm-profdata/llvm-cov 符号链接（~/.local/bin） / PMD 7.30.0（java 21 预装直跑，gh-proxy 下载 33MB/s） / venv /home/z/.venv 补装 pyte+wcwidth+torf+libtorrent==2.1.3.0+bencodepy（aliyun pip）。QA 轮无需 cargo-mutants/cargo-llvm-cov/bb/APS（变异与软 Gherkin 非 QA 职责面）。仓库落位 /home/z/my-project/swarm-ezr2；**符号链接桥 /home/z/swarm-ezr2 → /home/z/my-project/swarm-ezr2**（套件断言短路径几何依赖，勿删）。顺序执行不并发、全程前台。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 + BT 引擎 + TUI + libtorrent crate 协议核心）。需求权威 = `mission.md` + `mission/phase-01..05.md`；ezr 不做旧版本兼容。
- ezr-demo：仓内演示原型（永久豁免六包各角色）。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| 历轮至 hardender（20261228-2） | 规格三层 + 产品全量实现 + 修复族 + 测试 + wk44 31 点零非等价存活 + 软 Gherkin 1409 锚 + CRAP/DRY 锚 + 九目标 3284P/0F | 已交付（归档沿袭） | 上轮口径 |
| **QA 本轮 20261228** | ①环境第 10 次重建 + 九目标独立复验 3284P/0F 恒等 + 属性 17P×3 + fmt/clippy/arch 全绿；②**27 套件全量实跑 325P/0F/5S**（S 全部规程钦定或沿袭登记）；③CRAP ACTIONABLE_COUNT=164 恒等 + DRY 117 组恒等（产品零改动）；④runner 锚修复 3 处（CT-01/05 模板 cmp 锚改实现口径、EF-02 完成终态锚）+ PC-13 键集补齐；⑤fastresume 采信臂 runner 覆盖评估（上游移交项，结论见二节） | **主体交付（无新增遗留缺陷）** | 见二节验证证据 |

### 遗留受限项（当前有效）
- 沿袭历轮全部受限登记（QA-PL-02-LOCALNET、QA-HT-10 稀疏兜底、QA-AB-07/QA-MG-07 规程钦定 S、QA-DW-03-XH 显示载体待决、choker reject 未实现、沙箱 4G×2 核前台窗口等）——本轮实跑 5 个 S 全部为上述既登记项，无新增。
- **待操作者追认（spec 同步欠账，非缺陷）**：coder 20261223-3 轮按操作者指令落地「反吸血限时封禁 `bt.leech_ban_minutes`」（默认 60，到期自动解封），实现模板 46 键（232 行）；feature v1.69 钦定文本（227 行/45 键）与 mission FR-02-30「无自动过期（手工删除条目并重启 = 解封）」未随之同步。QA 按「实现/单测三方一致者优先」以实现口径断言（QA-CT 全绿、QA-PC-13 键集含 leech_ban_minutes=90 全绿）；**钦定文本回补 + FR-02-30 语义对齐（限时封禁/自动解封）归下一 specifier 轮**（QA 不得改 mission 与钦定文本，欠账如实移交）。

### 实现定义值登记
- 产品源码逻辑零触碰（`git diff` 本轮仅 QA runner 2 件 + QA 规程文档 2 件 + notes 1 件，无 src/ 下任何文件）。

## 二、当前产出情况

### 本会话产物清单
- `project/qa/runners/suite_config_template.py`：模板 cmp 字节锚从 feature v1.69 钦定文本改取 `src/model/config.rs` AUTHORIZED_TEMPLATE 字面量（偏差披露入 docstring；结构锚 232 行/49 活跃/49 取值范围 + leech_ban_minutes=60 + 退役键负断言保留）。
- `project/qa/runners/suite_bep10_fast.py`：QA-EF-02「下载推进不受影响」观察载体由中途 request 增量窗改完成终态锚（`bt_done` 字节级；2 MiB 回环在注入睡眠窗内即完成，中途窗确定性空转——非 flake，单跑复现两次同败后改锚）。
- `project/qa/runners/suite_persistence_config.py`：QA-PC-13 键集 45 → 46 键（补 `leech_ban_minutes = 90` 非默认写值臂，生效臂沿单测承载口径）。
- `project/qa/01-config-template-qa.md`、`project/qa/01-persistence-config-qa.md`：头部 20261228-QA 轮同步注（偏差披露 + 锚变更 + 待批指向）。
- `project/notes/testing.md`：+「QA 套件实跑锚（20261228-QA 追加）」3 条（cmp 锚改源码字面量法、注入窗小 payload 终态锚法、QA_ONLY 分批防空跑法）。
- `project/interim/qa-20261228/logs/`（新增 47 件）：27 套件实跑日志 + 九目标/属性日志 + crap-final-20261228-qa.txt + dry-final-20261228-qa.txt（验证证据持久化）。
- `project/handoff.md`：本文件（重写）。

### 验证证据（本轮终账）
| 验证项 | 结果 | 命令（project/ezr 下；env = notes/environment.md 三件套 + PATH 补 ~/.cargo/bin ~/.local/bin） |
|---|---|---|
| 九目标 | **3284P/0F**（分项 602+18+1512+46+6+26+1068+2+4，与上轮账恒等） | 逐目标 cargo test（lib 602 / hardening_protocol 18 / bin ezr 1512 / g_live 1068 / g_main 2 / g_proxy 4 / fixture 46 / proxy 26 / mktorrent 6） |
| 属性 | 17P×3 | cargo test -p libtorrent --lib property_tests |
| fmt/clippy/arch | 0 差异 / 0 警告(--all-targets) / 全过 | cargo fmt --all -- --check；cargo clippy --all-targets；bash scripts/arch_check.sh |
| QA 套件 | **27 套件全量：P=325 / F=0 / S=5** | cd /home/z/swarm-ezr2/project/qa/runners && python3 suite_<feature>.py（长套件 QA_ONLY=用例号分批；逐套件日志 = interim/qa-20261228/logs/） |
| S 明细 | add_bt 1（QA-AB-07 D53 钦定退役）/ http_turbo 1（QA-HT-10 稀疏兜底）/ pex_lsd 1（QA-PL-02-LOCALNET）/ magnet 1（QA-MG-07 demo 豁免）/ trackers_discovery 1（QA-DW-03-XH 待决） | 均内嵌环境判据文案，全部既登记项 |
| CRAP | **ACTIONABLE_COUNT=164**（与上轮锚恒等）；逐函数 diff 仅 2 函数覆盖漂移（routing.rs:110 cov .929↔1.0 边缘 6.01、libtorrent engine/mod.rs:894 cov .083→.146 同函数漂移族），总数不变 | 直采管线（插桩 cov-target → LLVM_PROFILE_FILE 直跑 1512P/434s → merge → export → scripts/filter_lcov.py → qa/runners/crap_calc.py <lcov> <src_root>）；报告 = interim/qa-20261228/logs/crap-final-20261228-qa.txt |
| DRY | **117 组**（与上轮锚恒等，净克隆增量 0） | .tools/pmd-bin-7.30.0/bin/pmd cpd --dir src -l rust --minimum-tokens 70（EXIT=4 正常）；明细 = interim/qa-20261228/logs/dry-final-20261228-qa.txt |
| 产品面 | 零触碰 | git status：仅 qa/runners 2 + qa doc 2 + notes 1 修改，src/ 无变化 |

### fastresume 采信臂 runner 覆盖评估（上游 20261223 handoff 移交项，本轮结案）
- e2e 面：BT 重启/sidecar 恢复链路由 suite_bt_engine（重启恢复做种臂 BE-17/18、partial 自愈四臂）、suite_persistence_config（PC-13 BT 全流程）、suite_resume_sidecar（BT 臂 15P）承载，全绿。
- trusted_done 跨界 piece 采信微观分支（D148）由单元测试 + wk44 杀手测试承载（mut_m023 族、wk44 账本 44 点零非等价存活）。
- 结论：runner 面覆盖充分，不新建套件（QA 修复最小限度）。

### 交接四要素
1. **本地验证命令清单（按序）**：①逐目标 cargo test 九目标（命令与分项见验证证据表）②cargo fmt --all -- --check && cargo clippy --all-targets && bash scripts/arch_check.sh ③cargo test -p libtorrent --lib property_tests ④27 套件逐跑（cd /home/z/swarm-ezr2/project/qa/runners && python3 suite_*.py；QA_ONLY 分批口径见 notes/testing.md §QA 实跑锚节）⑤CRAP/DRY（复现 = 直采管线 + PMD cpd，命令见验证证据表）。
2. **会话运行时产物位置**：QA 证据（套件日志/CRAP/DRY 报告）已持久化 `project/interim/qa-20261228/logs/`；RAG 索引 .work/rag 已建（278 文件，会话级不进归档，下游按需重建）。
3. **feature 注释块**：本轮未触碰 project/features/（无 stamp 回写面）。
4. **待操作者裁决项**：见「遗留受限项」节 leech_ban_minutes spec 同步欠账（建议下一 specifier 轮：features/01-config-template v1.70 钦定文本回补 5 行块 + mission FR-02-30 限时封禁语义对齐 + qa/10-bt-anti-leech 如涉及随同步）。

### 待办与待批
- **待批**：leech_ban_minutes 规格三层同步（上文）——QA 轮已按实现口径自洽，不阻塞流程收口。
- 无新增待办；历轮受限登记沿袭。

### 移交建议
- **QA 为 six-pack 最后一名角色，本轮验证全部通过：specifier → coder → cleaner → architect → hardender → QA 流转路径已走完，six-pack 工作流完结（Done）。**
- 遗留的唯一 spec 同步欠账（leech_ban_minutes）如需收口，操作者显式启动 `bin/swarm begin six-pack/specifier` 处理；不启动亦不影响已交付状态（产品/QA 全绿自洽）。
