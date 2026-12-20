# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/specifier（20261220 遗留裁决轮：QA 销项轮移交四项登记项全部收口——判重可达性规格修订 + uTP ④⑤ 不立项定案 + mktorrent CLI 嵌套不扩展定案 + LSD 多播受限定案；mission v1.82，产品代码零改动）**
> 路径：specifier（20261217 锁值同步）✓ → coder（20261218 crate 化轮）✓ → coder（20261218 余量移植轮）✓ → coder（20261219 轮二～轮十一）✓ → specifier（20261219/20 收口三轮）✓ → coder（20261220 遗留销项轮）✓ → architect（20261220 引擎下沉轮）✓ → QA（20261220 销项轮）✓ → **specifier（本轮，20261220 遗留裁决轮）**
> 会话：six-pack-specifier-20261220-legacy-ruling（上游交接 = project/handoff.md QA 销项轮产物 + 操作者 chat 指令「执行 six-pack/specifier 自行决策，不要留下遗留问题」）
> 环境：沙箱全新环境（.tools/ 不随 clone 存活）——本轮重建：rustup 1.29.4 + stable 1.100.1（tuna 镜像，操作者指令 0）+ bb 1.13.232（gh-proxy.com 镜像，GitHub 直连超时）+ APS clone（同镜像）+ aps-mutator-equivalence-extension.patch apply + RAG 索引重建（285 文件/3116 分块）。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 MDM 移植 + BT 引擎 + TUI + libtorrent crate 协议核心）。需求权威 = `mission.md`（**v1.82**）+ `mission/phase-01.md`（v1.61）+ `phase-02.md`（v1.30）+ `phase-03.md`（v1.7）+ `phase-04.md`（v1.1）+ `phase-05.md`（v1.7）；ezr 不做旧版本兼容（操作者钦定沿袭）。
- ezr-demo：仓内 TUI 界面演示原型（镜像参照物，本轮零触碰，守卫单测交叉对账沿袭）。
- 前轮链条：specifier → coder（crate 化/余量移植 轮二～轮十一）→ specifier（收口三轮）→ coder（遗留销项）→ architect（引擎下沉）→ QA（销项）→ **specifier（本轮裁决轮）**。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| 历轮至 QA 销项轮 | phase-01/02/03/05 规格三层 + 产品端全量实现 + MDM 引擎 + libtorrent crate + 加固测试族 + bt/engine 五文件下沉 + BtEvt 事件桥 + qa/17 fixture 可执行化 + BEP-3 runner 全族同步 + 新判据接线 + APS/CRAP/DRY 终验 | 已交付（历轮 handoff 归档） | QA 销项轮基线：bin 1430P + crate 537P + 集成 2496P；runner 97 用例 96P/1S/0F；APS 27/27 exit 0；CRAP ACTIONABLE 62 / DRY 223 对 |
| **specifier（本轮，20261220 遗留裁决轮）** | 四项裁决收口（规格三层同步，产品代码零改动）：①**磁力判重会话域臂可达性定案**（phase-03 v1.7：FR-03-01⑤/D121⑥/D134① 修订——元数据窗口模态（D134② 钦定）使命令窗口入口不可达，会话域谓词（meta.rs `magnet_session_active`）保留为实现护栏、e2e 断言退役为模态阻断断言；features/17 v1.4 + qa/17 v1.4 + features/06 头注同步）；②**QA-BE-25 ④⑤ 定案永久 S**（qa/09 v1.67——Python uTP 客户端不立项：规格面完整 + Rust 侧 fake_utp_seeder/隧道三态单测背书 + 成本增量不成比例）；③**D167 新增**（phase-04 v1.1——ezr-mktorrent CLI rel = `file_name()` 裸文件名单层，嵌套树表达不入 CLI 面；features/09 v1.67 场景 27 同步）；④**LSD 多播 e2e 定案永久验收边界 S**（qa/15 v1.3——fixture 帧观测承载，规格协议面不动）；⑤mission.md v1.82 + notes 经验两则 | 已交付 | APS parser 3/3 + dry-checker 3/3 exit 0，HEAD 基线对照零回归（findings 30→25 / 29→29 / 136→136） |

### 遗留受限项（当前有效）
- **已定案验收边界（非待办）**：①QA-BE-25 ④⑤（入站 uTP claim / socks5 UDP 隧道三态 e2e）= 永久 S——Python uTP 客户端不立项（qa/09 v1.67 定案）；②LSD 多播 e2e 拨号臂 = 永久 S——沙箱多播 loopback 不可达（qa/15 v1.3 定案）；③QA-MG-07 demo 演示臂 S（demo 永久豁免沿袭 20261109）；④demo PTY verify 家族沿袭不修（20261110 裁决）。
- **工具链**：cargo 须 PATH 注入（~/.cargo/bin，rustup stable 1.100.1）；bb 在 `.tools/bb`、APS 仓在 `.tools/Acceptance-Pipeline-Specification`（mutator patch 已 apply；bb 任务须进 APS 仓库目录调用，路径先 REPO 固定再引用）；GitHub 直连超时时用 gh-proxy.com 前缀（release 下载与 clone 通吃，ghfast.top 本沙箱 DNS 不可达）；runner 前置 pyte/wcwidth/libtorrent/bencodepy（aliyun pip，本轮未用）。
- 本轮无 blocked、无待批项——QA 销项轮移交的四项登记项全部定案收口。

### 实现定义值登记
- D151–D162 实现定义值与 D163–D166 常量登记沿袭生效（phase-04 §3）；**本轮新增 D167**（ezr-mktorrent CLI rel 推导定案，phase-04 v1.1）。
- phase-02 D44–D109、phase-03 D120–D150（**D134① v1.7 修订**——会话域谓词为实现护栏）、phase-05 D91–D100 不变；本轮产品面零改动、无新增产品契约值（D167 为 QA 工具面边界定义）。

## 二、当前产出情况

### 本会话产物清单
1. `project/mission/phase-03.md` v1.7：标题版本 + v1.7 修订注记 + FR-03-01⑤/D121⑥/D134① 会话域判重臂定案修订。
2. `project/features/17-magnet-task.feature` v1.4：头注 v1.4 裁决注 + 场景清单行 + 17-01/17-02/17-08 步骤修订（会话域判重 → 模态阻断 + 实现护栏注记；任务域判重不变）。
3. `project/qa/17-magnet-task-qa.md` v1.4：QA-MG-01（会话态臂移出、任务态判重保留）/ QA-MG-02（模态阻断臂）修订。
4. `project/features/06-cmd-window.feature`：头注磁力判重行同步（v1.7 口径）。
5. `project/qa/09-bt-engine-qa.md` v1.67：v1.67 定案注（QA-BE-25 ④⑤ 永久 S 三条依据）+ QA-BE-25 行注记。
6. `project/mission/phase-04.md` v1.1：v1.1 修订注记 + FR-04-09④ 注记 + D167 登记 + §3 头更新。
7. `project/features/09-bt-engine.feature` v1.67：场景 27 清单行 + v1.67 定案注 + rels 推导步骤。
8. `project/qa/15-pex-lsd-qa.md` v1.3：v1.3 定案注（LSD 多播 e2e 永久验收边界 + fixture 帧观测口径）。
9. `project/mission.md` v1.82：大纲注记 + 标题/分期索引版本行（phase-03 v1.7、phase-04 v1.1）。
10. `project/notes/testing.md` + `notes/INDEX.md`：两则经验（模态浮层优先消费链的规格臂可达性判定法 / 既有 feature 修订 dry-check HEAD 基线零回归对照）。
11. `project/handoff.md`：本文件。
- 产品代码 `project/ezr/` 与 ezr-demo **零改动**。

### 验证证据
| 验证项 | 结果 | 命令/方法 |
|---|---|---|
| APS gherkin-parser | 3/3 exit 0（修订过的 features/17、06、09） | `(cd .tools/Acceptance-Pipeline-Specification && <swarm>/.tools/bb gherkin-parser <abs feature> .work/tmp/<stem>.json)` |
| APS gherkin-ir-dry-checker | 3/3 exit 0；findings 逐条人工复核（中文分词假阳性保留；[22] 为 17-01/17-08 刻意同构判重对保留） | `同目录 ../bb gherkin-ir-dry-checker <ir> <out>` |
| dry-check 基线对照 | 零回归：30→25 / 29→29 / 136→136（`git show HEAD:` 原文基线，.work/tmp/*.base.dry.json 存证） | 同流水线对 HEAD 原文复跑 |
| RAG 索引 | 285 文件 / 3116 分块重建（含全部修订产物） | `bin/rag/rag index project --types md,feature,py,rs,json` |
| 产品测试面 | 零改动无重跑义务——上轮 QA 基线沿袭：bin 1430P + crate 537P + 集成 2496P / clippy 0 警告 / fmt clean | `cargo test --bin ezr` / `cargo test -p libtorrent` / `cargo test --tests`（cwd = project/ezr，CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0） |

### 对账口径
- 本轮为纯规格轮：产品代码零改动（ezr/ 无 diff）；规格修订均为注记级/步骤文本级，场景数不变（features/17 仍 8 场景、features/09 仍 28 场景、qa/17 仍 8 用例）。
- dry-check findings 对账以 git HEAD 原文为基线，数字可复算（17 号净减 5 = 旧矛盾步骤消除；06/09 号零变化）。
- mission 版本链：v1.81 → v1.82（本轮注记列于 v1.82，历史注记不改写）。

### 待办与待批（未决项）
- **无 blocked、无待批、无待办**——QA 销项轮移交四项全部定案收口（判重可达性 / uTP ④⑤ / mktorrent 嵌套 / LSD 多播）。
- 已定案验收边界沿袭（非未决）：QA-BE-25 ④⑤ S、LSD 多播臂 S、QA-MG-07 demo 臂 S。

### 移交建议
- six-pack 链已走完一整圈并完成裁决收口（QA Done + 本轮 specifier 定案）；规格三层与实现处于对齐状态，无未决分歧，工作流完结（specifier Done）。
- 产品侧后续如需新 feature 迭代：specifier 新需求轮（经操作者显式启动）。
- 存量优化面（CRAP ACTIONABLE 62 条 comp=7 形态族）归 cleaner/hardender 消费（沿上轮建议）。

By specifier.
