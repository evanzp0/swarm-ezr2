# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/QA（20261220 销项轮：qa/17 fixture 可执行化 + BEP-3 语义漂移 runner 全族同步 + 新判据接线 + 引擎下沉后 e2e 核验 + APS/CRAP/DRY 终验；mission v1.81 只读）**
> 路径：specifier（20261217 锁值同步）✓ → coder（20261218 crate 化轮）✓ → coder（20261218 余量移植轮）✓ → coder（20261219 轮二～轮十一）✓ → specifier（20261219/20 收口三轮）✓ → coder（20261220 遗留销项轮）✓ → architect（20261220 引擎下沉轮）✓ → **QA（本轮，20261220 销项轮）**
> 会话：six-pack-qa-20261220-qa-closeout（上游交接 = project/handoff.md 引擎下沉轮产物 + 操作者 chat 指令「执行 six-pack/QA 自行决策，不要留下遗留问题」）
> 环境：沙箱整机回收一次（工具链全清、工作区/target/.tools 存活）——恢复顺序 = begin 重建 + rustup 重装 + rsproxy sparse + 增量构建秒级 + pip 重装；nightly 1.103.0-nightly（1e69bab43 2026-12-19）与上轮基线同 commit；llvm-tools-preview 经「rsproxy 直链 + 本地 dist 服务」装机（2026-12-20 artifact 各镜像未同步）；bb 1.13.232 + APS 仓 .tools/ 存活；cargo-llvm-cov 0.9.4 + PMD 7.30.0（java 21 预装）本轮新装。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 MDM 移植 + BT 引擎 + TUI + libtorrent crate 协议核心）。需求权威 = `mission.md`（**v1.81**）+ `mission/phase-01.md`（v1.61）+ `phase-02.md`（v1.30）+ `phase-03.md`（v1.6）+ `phase-04.md`（v1.0）+ `phase-05.md`（v1.7）；ezr 不做旧版本兼容（操作者钦定沿袭）。
- ezr-demo：仓内 TUI 界面演示原型（镜像参照物，本轮零触碰，守卫单测交叉对账）。
- 前轮链条：specifier → coder（crate 化/余量移植 轮二～轮十一）→ specifier（收口三轮）→ coder（遗留销项）→ architect（引擎下沉）→ **QA（本轮）**。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| 历轮至 architect 引擎下沉轮 | phase-01/02/03/05 规格三层 + 产品端全量实现 + MDM 引擎 + libtorrent crate + 加固测试族 + 前置解耦四轴 + bt/engine 五文件下沉 + BtEvt 事件桥 | 已交付（历轮 handoff 归档） | 引擎下沉轮基线：bin 1430P + crate 537P + 集成 2496P |
| **QA（本轮，20261220 销项轮）** | ①**qa/17 magnet runner 套件新建** `suite_magnet_task.py`（UtmPeer/MiniDhtNode/LSD announce/LeechPull 四夹具 + MG-01~08 执行）→ 7P/1S；②**BEP-3 建种语义漂移 runner 全族同步**（v2 建种轮「path 不含 name 段」修正后 root/root 双层夹具 8 套件过期——lay 单层化 + src 对账 lambda + 跨行残段清剿）；③**产品缺陷最小修复**：metasession eh metadata_size 播种 shard.total（spec 17-05 权威，「已连接未收片 0/0」形态退役，assemble/digest 零改动）；④**新判据接线**：QA-BE-25 三臂（PEX 0x04 旗标→出站先试 uTP+协议列 uTP / 4s 回退 TCP / 非旗标直连 TCP）+ QA-MG-08 v2 磁力全链 ✓；⑤**runner 存量损伤修复**：BE-17 length_ok 死代码（HEAD 即破损）、AB-01 并发锚 20→64、AB-02 宽种子嵌套树 QA 夹具手工构种、MB-10 补下窗 uploaded 冻结断言退役（语义归做种暂停流）、MB-14 v1.55 部分片双臂判据、RC-09 EZR_HOME 短路径 toast 预算；⑥**runner 实跑 8 套件 97 用例零 F**；⑦APS 27/27 exit 0 + CRAP/DRY 终验 | 已交付 | 见下验证证据 |

### 遗留受限项（当前有效）
- **LSD 多播端到端沙箱受限**（沿袭）：lsd_announce（BEP-14 BT-SEARCH 组播 239.192.152.143:6771 loopback 发送）实测不可达（20s 无拨号）——QA-MG-04 LSD 源臂与 15-pex-lsd LSD e2e 判据受此限制；MG-04 其余 tracker/DHT/PeX 三源 fixture 侧可观测全 P。
- **QA-BE-25 ④⑤ S**：入站 uTP claim（需 Python 侧 uTP 客户端实现）与 socks5 UDP 隧道三态超出本轮 fixture 能力边界——①②③已 P，④⑤待 uTP 客户端 fixture 立项。
- **QA-MG-07 S（demo 演示臂）**：demo 元数据窗口结构由 demo 守卫单测承载（交叉对账）+ demo 永久豁免 six-pack 角色裁决（20261109）沿袭，产品侧同构结构已由 QA-MG-02 全形态断言承载。
- **会话域判重臂 UI 不可达（规格可达性分歧，登记待批）**：spec 17-01/D134①「同 btih 会话进行中重复输入 → 错误窗口」——元数据窗口模态阻断命令窗口输入（'a' 无响应实测），meta.rs 会话判重分支不经用户入口可达；任务域判重已实跑 P。处置归操作者/specifier 裁决（规格修订或产品入口扩展）。
- **ezr-mktorrent CLI 树嵌套能力缺口（观察项）**：多文件 rels = 裸文件名，CLI 无法表达子目录层级（核心 build/解析侧嵌套支持正常）；嵌套种子 fixture 由 QA 侧手工构 info 字典承载（_mk_wide_nested 先例）。如需 CLI 层嵌套表达归 coder 轮裁决。
- **工具链**：cargo 须 PATH 注入；bb/APS 在 .tools/（bb 任务须进 APS 仓库目录调用，仓库路径先 REPO 固定再引用——$PWD 在 cd 后漂移）；runner 前置 pyte/wcwidth/libtorrent/bencodepy（aliyun pip）。
- 本轮无 blocked。

### 实现定义值登记
- **D151–D162 实现定义值与 D163–D166 常量登记定案沿袭生效**（phase-04 §3）；features/01-config-template v1.69 钦定文本（227 行/45 键/48 取值范围注释）为产品端实况——本轮 QA-PC-13 45 键全量实跑背书。
- phase-02 D44–D109、phase-03 D120–D150、phase-05 D91–D100 不变；**本轮产品面仅一处行为修复（metasession total 播种），无新增产品契约值**。

## 二、当前产出情况

### 本会话产物清单
1. `project/qa/runners/suite_magnet_task.py`：**新建**（qa/17 可执行套件，8 用例；UtmPeer 元数据 seeder + MiniDhtNode 本地 KRPC 节点 + lsd_announce + _LeechPull 做种侧拉取 + BEP-10/9 帧编解码）。
2. `project/ezr/libtorrent/src/metasession.rs`：**产品修复**（eh 分支 metadata_size → shard.total 播种，is_none 守卫；其余零改动）。
3. `project/qa/runners/suite_persistence_config.py`：_case_13 +8 键（use_dht/use_pex/use_lsd/dht_entries + super_seeding/anonymous_mode/upnp/natpmp，docstring v1.29 注记）+ _case_14 bt_concurrency 活跃行正则锚。
4. `project/qa/runners/suite_bt_engine.py`：QA-BE-25 新增（三臂 + LtPeer extra_settings 注入）+ BE-17 死代码清除 + run 注册。
5. `project/qa/runners/{suite_modify_bt,suite_reload_config,suite_add_bt,suite_persistence_config}.py` + 共享夹具：BEP-3 布局同步（root/root → root 单层，src lambda 全族）；MB-14 双臂判据、MB-10 断言退役、AB-01/02 同步、RC-09 短路径。
6. `project/qa/runners/suite_bt_anti_leech.py`：BEP-3 布局同步（借 bt_engine 修复承载）。
7. `project/notes/{testing,environment,architecture,INDEX}.md`：本轮经验沉淀（BEP-10 帧三段式 / mini DHT 20 字节 id / 旗标路径观察窗三件套 / 沙箱恢复实录 / llvm-tools 装机配方等）。
8. `project/handoff.md`：本文件。

### 验证证据
| 验证项 | 结果 | 命令/方法（cwd = project/ezr，可复现） |
|---|---|---|
| libtorrent crate 全量 | **PASS 537P/0F/4ig** | `cargo test -p libtorrent`（CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0） |
| ezr bin 全量 | **PASS 1430P/0F**（186s） | `cargo test --bin ezr`（同 env） |
| 产品集成套件 | **PASS 2496P/0F**（7 目标；ezr-proxy 单元 24P 首轮 ConnectionReset 单跑 3/3 绿判瞬态） | `cargo test --tests`（同 env） |
| clippy 双 crate | **PASS 0 警告** | `cargo clippy --all-targets` |
| fmt | **PASS** | `cargo fmt --check` |
| QA runner 全套 | **97 用例 96P/1S/0F**：persistence 14P + bt_engine 26P + add_bt 12P + modify_bt 5P + anti_leech 8P + reload_config 14P + resume_sidecar 15P + magnet 7P/1S | `python3 project/qa/runners/suite_*.py`（QA_ONLY 分块） |
| APS 校验 | **27/27 parser + dry-checker exit 0**（findings 抽验 72/136/146 基线恒等） | `(cd .tools/Acceptance-Pipeline-Specification && bb gherkin-parser/gherkin-ir-dry-checker …)` |
| CRAP（受限近似） | **ACTIONABLE 62 / 最高 7.6**（基线 103/27+ 收敛；bin+crate 双 lcov 合并口径） | `cargo llvm-cov --bin ezr/-p libtorrent --lcov` + `crap_calc.py cov-bin.lcov cov-crate.lcov` |
| DRY（PMD cpd） | **223 对 / 2962 行**（ezr+libtorrent 双目录 min-tokens 70；基线 261 对单目录口径，扩面反降） | `.tools/pmd/pmd-bin-7.30.0/bin/pmd cpd --dir project/ezr/src --dir project/ezr/libtorrent/src --language rust --minimum-tokens 70 --format csv` |

### 对账口径
- **全量测试计数与引擎下沉轮基线精确一致**（bin 1430 + crate 537 + 集成 2496），产品面改动仅 metasession.rs 一处行为修复（其单测族随 crate 537P 背书）；规格三层（mission v1.81 / phase-04 定案 / features+qa 文档）零改动（QA 只读纪律，runner 断言修订均在 qa/runners 执行层）。
- **runner 存量漂移清点**：BEP-3 布局（8 套件）、bt_concurrency 64（AB/PC 两处）、length_ok 死代码（HEAD 即破损）、MB-10/14 判据口径（v1.55/补下窗语义）——均为历轮「runner 同步归下一 coder/QA 轮」的积欠，本轮全部清偿。
- **度量口径**：CRAP 沿用 crap_calc.py 受限近似（comp=语法决策点+1、DA 行覆盖、闭包取极值）；CPD 沿用 PMD 7.x -l rust --minimum-tokens 70；本轮口径扩面（+libtorrent src）已在对比注记标明。

### 待办与待批（未决项）
- **无 blocked、无新增待批项。**登记观察/裁决项（沿袭+本轮）：①会话域判重臂 UI 可达性（规格分歧，归 specifier/操作者裁决）；②QA-BE-25 ④⑤ uTP 客户端 fixture 立项；③ezr-mktorrent CLI 树嵌套表达（归 coder 轮裁决）；④LSD 多播 e2e 依赖沙箱组播能力（环境受限沿袭）。
- demo PTY verify 家族沿袭不修（20261110 裁决）；demo 豁免沿袭（20261109）。

### 移交建议
- **six-pack 流转路径 specifier → coder → cleaner → architect → QA（hardender 可选节点未启用）已走完**：本轮 QA 为 six-pack 链最后一名角色，验证通过、工作流完结（QA Done）。
- 产品侧后续如需迭代：specifier 新需求轮（经操作者显式启动）；存量优化面（CRAP ACTIONABLE 62 条 comp=7 形态族）归 cleaner/hardender 消费。
- libtorrent crate 余量移植如有下一批次：入口建议沿 coder 轮先例（代码先行 + spec 后补收口）。

By QA.
