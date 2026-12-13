# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/QA（20261213 终验遗留清理轮）——全量独立复验 + 22 套件 e2e 电池收官 + QA-BE-23 套件竞态缺陷修复；本角色域遗留待办清零，six-pack 链走完（CHAT 已详述）**
> 路径：specifier（20261210 遗留清理轮）✓ → coder ✓ → cleaner（20261211）✓ → architect（20261211）✓ → hardender（20261211 六文件消费面）✓ → hardender（20261212 mouse 战役）✓ → hardender（20261212-2 收官）✓ → **QA（本轮，20261213 终验遗留清理）✓ → Done**
> 会话：QA-20261213-遗留清理（上游交接 = handoff.md 历史总账；操作者 chat 指令：清理本角色可处理的遗留待办、串行前台、自主决策不留待办遗留、完成后 bin/swarm complete 并交付产物）
> 环境：**RUSTUP_TOOLCHAIN=nightly-2026-12-07**（rustc 1.102.0-nightly d25cb0721，TUNA dist 钉版装机；脚本经官方 sh.rustup.rs、工具链走 TUNA）；PMD 7.30.0（ghfast.top，`.tools/pmd-bin-7.30.0`，cpd 参数 `--dir`）；cargo registry rsproxy sparse（仅 `[source]` 替换——nightly-2026-12-07 cargo 已移除 `registry.index` 配置）；rust-lld 桥接 `~/.local/bin/ld.lld` + `~/.cargo/config.toml` rustflags `linker-features=+lld`；Python QA 依赖 pyte/wcwidth/torf/bencodepy + libtorrent 2.1.3 wheel（aliyun）；stable 工具链已卸载（全链钉版 nightly）；QA 不跑变异，cargo-mutants/nextest 未装（非欠账）。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 MDM 移植 + BT 引擎 + TUI）。需求权威 = `mission.md`（v1.73）+ `mission/phase-01.md` + `phase-02.md` + `phase-05.md`；**ezr 不做旧版本兼容（操作者钦定沿袭）**。
- 前轮链条：specifier → coder → cleaner → architect → hardender（20261209）→ QA 全绿（20261210）→ 20261210-11 遗留清理轮（specifier/coder/cleaner/architect/hardender）五连 → hardender（20261211 六文件消费面）→ hardender（20261212 mouse 战役 + 软 Gherkin 收口）→ hardender（20261212-2 收官）→ QA（本轮终验）。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| （历轮至 20261212-2） | 规格三层 + 产品端全量实现 + MDM 引擎移植 + 加固测试族 + mouse/download 变异收官 | 已交付（历轮 handoff 归档） | bin 1619P + g_live 1183P + CRAP 103 + CPD 261 + 非等价存活率 0（历轮归档） |
| **QA（本轮，20261213 终验遗留清理）** | 全量独立复验（基线五面恒等）+ 22 套件 e2e 电池全量实跑收官 + **QA-BE-23 套件竞态缺陷修复** + 经验沉淀（notes 三文件）+ 软 Gherkin 沿袭裁决留痕 | 已交付 | bin 1619P + g_live 1183P + fixture 46/2/1 + CRAP 103 + CPD 261 + **e2e 286P/0F/10S（22 套件）** + BE-23 修复后 10/10 绿 |

### 遗留受限项（当前有效）
- **本角色域遗留待办清零**：handoff 上游登记各项逐条判定完毕——QA 可处理项（QA-BE-23 套件竞态）已修复并验证；其余为非 QA 域或操作者裁决项，维持登记，无新增本角色待办。
- **沿袭登记（非待办）**：ezr-proxy handle_socks5 写误臂 4 行（cov 地板 0.962）；demo 955 存活（原型夹具范围裁决，回补触发 = demo 契约升级为交付物）；QA-AB-07 磁力链（D53 phase-03 计划内缓办）；QA-BE 族 7 项 S（沿袭登记，本轮实跑确认 17P/0F/7S 与登记一致）。
- **flake 登记（协议在案，非回归）**：QA-01-01 偶发时序 flake（本轮电池复现 1 次，三连协议复绿 ×2，协议有效维持）；插桩负载 flake `resume_download_shows_active_blocks_and_four_states`（notes 20261211 登记，本轮 CRAP 插桩管线复现 1 次，单跑 + 全量复跑双证据恒绿，维持）；`mutation::mut_norange_first_range_200_answer_emits_toast_then_fallback_completes` 负载假红（hardender 域，本轮未跑变异，登记沿袭）。
- **越界观察维持登记（操作者裁决项）**：ezr-demo normalize_cookies 注释漂移（workspace 边界外，修订需操作者显式授权）。
- 本轮无 blocked 事项。

### 实现定义值登记（累计覆盖为最新全量）
- **D83–D119 沿袭全部有效**（退役态逐条见 phase-05 §11/phase-01 D 表原文）；QA 不改 mission、本轮无新增实现定义值。

## 二、当前产出情况

### 本会话产物清单
1. **project/qa/runners/suite_bt_engine.py（+9/−4，本会话唯一代码改动）**：QA-BE-23 套件夹具竞态缺陷修复——LtPeer 增 `extra_settings` 可选参数（不传时行为不变，其余套件零影响）；BE-23 两个 LT 种子会话传 `close_redundant_connections=False`（libtorrent 默认关闭 seed↔seed 冗余连接，做种完成后 x1 跌破阈值，退出规则按操作者钦定 x1 语义不触发 → 无限做种 → 断言超窗）；断言消息同步修正为 x1 实际连接种子数口径。根因判定依据 = Gherkin 规格（09-bt-engine-23「按 x1 实际连接种子数计算，操作者钦定」）+ 单测（seed_exit_rule_and_combination_and_x1_semantics）+ 实现（tick.rs）三方一致，缺陷归属套件夹具非产品回归；产品行为面零改动。
2. **project/notes/testing.md / environment.md / INDEX.md（经验沉淀）**：QA-BE-23 症状-归因-修复全链与 e2e 间歇失败诊断三件套（现场保留 / announce 录像累积口径陷阱 / 存活录像）；nightly-2026-12-07 cargo 移除 `registry.index` 配置陷阱；rustup 脚本 404 ≠ 镜像不可用（官方脚本 + TUNA dist 钉版路径）；PMD 资产清单正确仓路径（pmd/pmd）。
3. **22 套件 e2e 电池全量实跑收官**：throttle-proxy 套件按 QA_TP_ONLY 分批补齐（TP-01..07/10/13/14 全 P）、http_turbo HT-21 定向补跑、bt_anti_leech 逐例补跑（AL-03..06/08）——三套件此前受单命令 10 分钟前台窗限制未在全量账中同轮收官，本轮补齐。
4. **未改动**：project/ezr/ 产品源码零改动（插桩临时代码已全部还原，`git diff` 仅 suite_bt_engine.py 一个文件）、features/ 零触碰、mission.md 只读、软 Gherkin 未重跑（零改动轮沿袭，20261212 收口账 Total 1170 / Killed 1170 / Survived 0 / Errors 0 / Filtered 17 有效）。

### 验证证据
| 验证项 | 结果 | 命令（cwd = swarm 根，可复现） |
|---|---|---|
| clippy / fmt / 架构 | 0 警告 / 0 diff / 全绿 | `cd project/ezr && cargo clippy --all-targets`、`cargo fmt -- --check`、`bash scripts/arch_check.sh` |
| bin 全量单测 | **1619P/0F**（410s，基线恒等） | `cd project/ezr && cargo test --bin ezr` |
| g_live 挂载套件 | **1183P/0F**（281s，基线恒等） | `cargo test --test hardening_g_live` |
| fixture / g_main / g_proxy | 46P / 2P / 1P（恒等） | `cargo test --bin ezr-fixture --test hardening_g_main --test hardening_g_proxy` |
| CRAP | **ACTIONABLE_COUNT=103 恒等**（行覆盖口径与登记一致） | 七步直采管线见 notes testing.md 20261212 节；计算 `python3 project/qa/runners/crap_calc.py <lcov> project/ezr` |
| DRY（CPD） | **261 组恒等** | `.tools/pmd-bin-7.30.0/bin/pmd cpd --dir project/ezr/src --language rust --minimum-tokens 70 --format text` |
| **e2e 电池（22 套件）** | **286P / 0F / 10S** | `cd project/qa/runners && python3 suite_<topic>.py`（逐套件；throttle-proxy 分批见 QA_TP_ONLY 契约） |
| BE-23 修复验证 | 单例 **10/10 绿** + bt_engine 全套 **17P/0F/7S** | `python3 project/qa/runners/suite_bt_engine.py` |

### 对账口径
- 产品五面与上游基线精确恒等：bin 1619=1619、g_live 1183=1183、fixture 46/g_main 2/g_proxy 1、CRAP 103=103、CPD 261=261（插桩 flake 复现 1 次按登记协议复跑全绿，不影响账目）。
- e2e 电池 286P/0F/10S：S 十项全部为登记内豁免——HT-10 稀疏判据按规程记 S 兜底、AB-07 磁力链（D53 phase-03 计划内缓办）、AL-07 TEST-NET 不可达（失效条件在案）、BE 族 7 项 S（沿袭登记）；F 零。
- 套件修复影响面：`git diff --stat` = suite_bt_engine.py +9/−4 仅此一文件；CPD 扫描域为 ezr/src（qa/runners 不入扫描）→ 261 口径不变；CRAP 扫描域 ezr/src → 103 口径不变；其余 21 套件文件零改动。
- 软 Gherkin 22 feature 收口账 1170+17/0/0 沿袭（产品行为面与 feature 双零改动，复现口径见 notes testing.md 20261212 节四件套契约）。

### 待办与待批（未决项）
- 无本角色待办，无 blocked。待批项沿袭：ezr-demo normalize_cookies 注释漂移（操作者裁决项）。
- QA-01-01 时序 flake 维持三连协议登记（复现即单跑复绿判假红，不追产品根因）。

### 移交建议
- **six-pack 流转路径（specifier → coder → cleaner → architect → hardender → QA → Done）已走完，工作流完结**：QA 终验全绿（基线五面恒等 + e2e 电池 286P/0F/10S），产品行为面零改动，遗留待办清零。
- 若操作者续启新工作：phase-03 磁力链（D53 缓办项解封）以 `mission/phase-03.md` 为详述开工；ezr-demo 契约升级为交付物时先裁 demo 955 存活与 normalize_cookies 注释漂移两项待批；新轮沙箱重建按 notes/environment.md 尾部口径（钉版工具链 ~15 分钟）后先跑基线对账。

By QA.
