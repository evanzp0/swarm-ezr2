# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/specifier（20261229-4 同族 20261221 立项注回填结案轮）**
> 路径：specifier → coder 四轮 → cleaner → architect → hardender 20261224..26-2 ✓ → hardender 20261227（中断保存）→ hardender 20261228 → hardender 20261228-2 ✓ → QA 20261228 ✓ → specifier 20261229 ✓ → coder 20261229 ✓（D173 实现）→ specifier 20261229-2 ✓（spec 三层同步收口）→ coder 20261229-2 ✓（QA-EF-04⑥ 观察臂实装 + declared_fast 方向翻正）→ specifier 20261229-3 ✓（EF-05 立项注回填结案）→ **本轮 specifier 20261229-4 ✓**
> 会话：six-pack-specifier-20261229-4（上游交接 = specifier 20261229-3 handoff 观察登记项「同族 20261221 立项注四处 qa/14/15/16/18」+ 操作者 chat 指令「把同族 20261221 立项注四处解决下」）
> 环境：沿用 specifier 20261229-3 轮沙箱状态。仓库落位 /home/z/my-project/swarm-ezr2（HEAD ad758dc coder:r2 起算的本轮工作树改动 = 本轮四处 qa 注记 + 上一轮 spec 三层注记）；符号链接桥 /home/z/swarm-ezr2 在位（勿删）。rustup stable 1.101.0 在位；钉版 nightly-2026-12-20 未装（本轮零 cargo 调用；下轮涉及构建先按 notes/environment.md 协议在项目目录外补装再进项目）。bb 1.13.233 落 .tools/bin/bb + APS 仓落 .tools/Acceptance-Pipeline-Specification（patch 已 apply，探针可用）。RAG 索引健康（300 文件/3211 分块）。venv QA 依赖未补装（本轮无 QA 实跑）。顺序执行不并发、全程前台。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 + BT 引擎 + TUI + libtorrent crate 协议核心）。需求权威 = `mission.md` + `mission/phase-01..05.md`；ezr 不做旧版本兼容。
- ezr-demo：仓内演示原型（永久豁免六包各角色）。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| 历轮至 coder 20261229-2 | 规格三层 + 产品全量实现 + 修复族 + 测试 + 套件实跑账 + spec 三层同步收口（phase-03 v1.12 + features/16 v1.4 + qa/16 v1.3）+ QA-EF-04⑥ 观察臂实装 + 产品 declared_fast 方向翻正（BEP-6 声明方义务锚）+ 工具侧 rust.md 条目 | 已交付（归档沿袭） | workspace 3287P/0F；fmt/clippy 0/0；受影响七套件 71P/0F/2S；bep10 6P/0F/0S（EF-05 140.7s 含阶段四全链臂） |
| specifier 20261229-3 | qa/16 QA-EF-05 行失效立项注（20261222-4 立项）按「登记闭环」回填结案：spec 三层五处置换（qa/16×2 + features/16×2 + phase-03×1）+ qa/16 落地注 20261229-3 + 两注记增补块 + notes 经验两条 | 已交付（归档沿袭） | APS parser/dry-checker exit 0；dry JSON 与改前逐字节一致（findings 13 = 基线）；判据语义零变更，三版本维持不递增 |
| **specifier 20261229-4（本轮）** | 同族「20261221 可执行化专项轮立项注」四处回填结案：qa/14（QA-DH-01–07）/ qa/15（QA-PL-01–05）/ qa/16（QA-EF-01–06）/ qa/18（QA-DW-01–03）立项注各追加「立项已结案」句（runner 臂落地 + 实跑账 + 验收达成，注转历史沿革）；判据语义零变更，四文件版本维持不递增 | 已交付 | 复扫「专项轮已立项」未结案残留 = 0（全项目 grep）；四套件 runner 在位，实跑账 interim 日志核验：dht 7P/0F/0S / pex_lsd 5P/0F/1S（S = PL-02-LOCALNET 环境受限沿袭）/ trackers_discovery 3P/0F/0S / bep10_fast 6P/0F/0S；RAG 刷新健康 |

### 遗留受限项（当前有效）
- **沿袭登记（非本轮新增）**：QA-PL-02-LOCALNET（复登记 S）、QA-HT-10 稀疏兜底、QA-AB-07 规程钦定退役、QA-MG-07 demo 豁免、QA-HT-09 类沙箱 4G/2 核约束、QA-AL-07 runner 现行为 S（TEST-NET 192.0.2.x 沙箱不可达）；QA-BE-19 观察窗竞速三证法口径（testing.md 条目，再现按口径处置、连续复跑仍红再议观察窗加固）。
- **环境面（本沙箱）**：钉版 nightly-2026-12-20 工具链与 venv QA 依赖未装——本轮零构建零 QA 实跑故未补；下轮涉及 cargo 或 runner 实跑时按 notes/environment.md 协议补装。

### 实现定义值登记
- 三判据阈值维持 D67 实现定义值；leech_ban_minutes 默认 60；allowed fast k=10（BEP 6 算法仅 IPv4）沿袭。
- 本轮无新增实现定义值（纯规格注记结案，产品代码零改动）。

## 二、当前产出情况

### 本会话产物清单
- `project/qa/14-dht-qa.md`：立项注追加结案句（suite_dht.py 7P/0F/0S，验收达成，注转历史沿革）；版本维持。
- `project/qa/15-pex-lsd-qa.md`：立项注追加结案句（suite_pex_lsd.py 5P/0F/1S——S 为 QA-PL-02-LOCALNET 环境受限沿袭非执行缺口，LSD 多播臂永久 S 按注内定案在范围外；P/F 账全绿口径验收达成）；版本维持。
- `project/qa/16-bep10-fast-qa.md`：立项注追加结案句（suite_bep10_fast.py 6P/0F/0S，含 EF-04⑥ 20261229-2 实装后全绿）；版本维持 v1.3。
- `project/qa/18-trackers-discovery-qa.md`：立项注追加结案句（suite_trackers_discovery.py 3P/0F/0S，DW-04 demo 豁免在范围外）；版本维持。
- RAG 索引增量刷新（300 文件/3211 分块）。`.work/plan.md` 勾选账目；本文件重写。features/、mission/、产品代码、runner 全部零改动。

### 验证证据
| 验证项 | 结果 | 命令（cwd=/home/z/my-project/swarm-ezr2） |
|---|---|---|
| 结案完备性复扫 | 「专项轮已立项」全项目 grep：四文件全部携带「立项已结案（specifier 20261229-4）」标记，未结案残留 = 0 | `grep -rn "专项轮已立项" project/ --include="*.md"`（交叉过滤「立项已结案」） |
| fulfillment 事实核验 | 四套件 runner 在位 + 实跑账（interim 日志）：dht 7P/0F/0S、pex_lsd 5P/0F/1S、trackers_discovery 3P/0F/0S、bep10_fast 6P/0F/0S | `ls project/qa/runners/suite_{dht,pex_lsd,bep10_fast,trackers_discovery}.py`；`tail project/interim/coder-20261229/logs/suite_*.log` |
| 同轮裁决引用面排查 | qa/06 QA-CW-07 / qa/01 QA-TD-19 命中为「同轮裁决已收口」行级历史记录（CW-07/D168 已由 coder 20261221 实现轮落地），非立项注，无需处置 | `grep -rn "20261221 同窗更长行裁决轮" project/` |
| RAG 索引 | 300 文件 / 3211 分块，status 健康（exit 0） | `bin/rag/rag index project --types py,md,rs,feature,toml && bin/rag/rag status` |

### 对账口径
- 判据语义零变更：四文件版本维持不递增（流程立项注自述「无判据改动不递增文档版本」+ testing.md 注记级口径；本轮为注记回填非判据修订，无需 APS 探针——零 .feature 改动）。
- 上游观察登记项（specifier 20261229-3 所留）→ 本轮四处全部结案收口，同族立项注全项目清零。

### 待办与待批
- 本轮无新增待办与待批（操作者钦定项全部收口；无阻塞、无未决澄清）。
- 开放项沿袭：**27 套件全局总账复算（QA 轮）**——唯一剩余大项；沿袭受限项复登记随 QA 轮例行。
- 环境面（下轮开工项）：涉及 cargo 的角色先补装钉版 nightly-2026-12-20；涉及 runner 实跑的角色先补装 venv QA 依赖（pyte/torf/libtorrent==2.1.3 --only-binary 分条 + bencodepy 分条，aliyun pip）。

### 移交建议
- 建议下一轮 `six-pack/QA`：27 套件全量回归与全局总账复算（spec 注记面已全清，QA 轮开工即纯回归面）；或按需先 `six-pack/cleaner`（无已知 DRY 债，可跳过）。是否续跑由操作者显式决定（宪法「不自动流转」）。
