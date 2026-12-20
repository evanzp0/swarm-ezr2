# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/specifier（20261220 嵌套树改判轮：coder 销项轮移交的唯一义务项销案——phase-04 v1.2 D167 行同步改判（CLI 嵌套树表达），mission v1.83，产品代码零改动；工作区自归档恢复至 coder 销项轮基线）**
> 路径：specifier（20261217 锁值同步）✓ → coder（20261218 crate 化轮）✓ → coder（20261218 余量移植轮）✓ → coder（20261219 轮二～轮十一）✓ → specifier（20261219/20 收口三轮）✓ → coder（20261220 遗留销项）✓ → architect（20261220 引擎下沉轮）✓ → QA（20261220 销项轮）✓ → specifier（20261220 遗留裁决轮）✓ → coder（20261220 销项轮，操作者显式立轮）✓ → **specifier（本轮，20261220 嵌套树改判轮）**
> 会话：six-pack-specifier-20261220-nested-tree-revise（上游交接 = coder 销项轮归档产物恢复入工作区 + 操作者 chat 指令「执行 six-pack/specifier 自行决策，不要留下遗留问题，要解决包括但不限于：phase-04 的 D167 行同步修订归 specifier 轮」）
> 环境：沙箱全新环境（.tools/ 不随 clone 存活）——本轮重建：rustup 1.29.4 + stable 1.100.1（TUNA 双层路径直链 rustup-init 二进制，镜像测速 TUNA 4.17MB/s 最快）+ bb 1.13.232（gh-proxy.com）+ APS clone（同镜像；mutator patch 未 apply——本轮不跑变异）+ RAG 索引重建（285 文件/3133 分块）。cargo 须 PATH 注入（~/.cargo/bin）。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 MDM 移植 + BT 引擎 + TUI + libtorrent crate 协议核心）。需求权威 = `mission.md`（**v1.83**）+ `mission/phase-01.md`（v1.61）+ `phase-02.md`（v1.30）+ `phase-03.md`（v1.7）+ `phase-04.md`（**v1.2**）+ `phase-05.md`（v1.7）；ezr 不做旧版本兼容（操作者钦定沿袭）。
- ezr-demo：仓内 TUI 界面演示原型（镜像参照物，本轮零触碰）。
- 前轮链条：specifier → coder（crate 化/余量移植 轮二～轮十一）→ specifier（收口三轮）→ coder（遗留销项）→ architect（引擎下沉）→ QA（销项）→ specifier（遗留裁决轮）→ coder（销项轮，操作者显式立轮：QA-BE-25 ④⑤ e2e 落地改判 P + ezr-mktorrent CLI 嵌套树）→ **specifier（本轮：D167 行同步改判销案）**。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| 历轮至 specifier 裁决轮 | phase-01/02/03/05 规格三层 + 产品端全量实现 + MDM 引擎 + libtorrent crate + 加固测试族 + 四项裁决收口 | 已交付（历轮 handoff 归档） | specifier 裁决轮基线：bin 1430P + crate 537P + 集成 2496P；APS 27/27 exit 0 |
| **coder 销项轮（20261220，操作者显式立轮）** | ①QA-BE-25 ④⑤ 引擎级 e2e（engine_utp_inbound_claim_download_e2e + engine_socks5_udp_tunnel_download_e2e + claim_is_once_per_inbound_stream + utp_hub_tunnel_first_wins_pins_first_proxy + FakeSocks5Relay 夹具）；②ezr-mktorrent CLI 嵌套树表达（derive_inputs/expand_dir/common_ancestor/relative_components + bin 契约测试族 6 测）；③features/09 v1.68 + qa/09 v1.68 + runner _case_25 docstring；④notes 经验 10 条 | 已交付（归档 swarm-20261220-211417，本轮恢复入工作区） | bin 1430P/0F 恒等 + crate 541P（+4）+ 集成 2501P（+5）；clippy 0 警告 + fmt CLEAN；APS 136 findings 零回归；CLI 实机探针 |
| **specifier（本轮，20261220 嵌套树改判轮）** | coder 轮移交唯一义务项销案（规格三层同步收尾，产品代码零改动）：①**mission/phase-04.md v1.2**——D167 行改判（rels = 相对公共父目录嵌套树路径：单目录递归整树 name=目录名/同目录平铺裸文件名不变/多输入相对公共父目录/无公共父目录 exit 2；v1.1「裸文件名单层、嵌套不入 CLI 面」退役）+ FR-04-09④ 行内同步 + §1 总览行同步（+ CLI 嵌套树建种）+ v1.2 修订注记 + §3 头更新；②**mission.md v1.83**——v1.83 大纲注记（coder 轮两项销项裁决记录 + phase-04 v1.2 销项）+ 标题版本行 + 分期索引 phase-04 行（v1.1→v1.2；主题行 D 范围陈旧值 D151–D162 现行化为 D151–D167）；③notes 经验两则（工作区版本差恢复纪律 / TUNA rustup 双层路径补正）+ INDEX | 已交付 | APS parser exit 0 + dry-checker exit 0 + findings 136 与 coder 轮基线恒等（恢复态完整性旁证）；mission 侧修订均为注记/条款行级，无 Gherkin 变更 |

### 遗留受限项（当前有效）
- **已定案验收边界（非待办）**：①LSD 多播 e2e 拨号臂 = 永久 S——沙箱多播 loopback 不可达（qa/15 v1.3 定案）；②QA-MG-07 demo 演示臂 S（demo 永久豁免沿袭 20261109）；③demo PTY verify 家族沿袭不修（20261110 裁决）。
- **QA-BE-25 ④⑤ 已改判 P**（coder 销项轮，验收载体 = libtorrent 引擎级 e2e；Python uTP 客户端不立项维持——QA 轮实跑记 P 需 Rust e2e 证据对账）。
- **工具链**：cargo 须 PATH 注入（~/.cargo/bin，rustup stable 1.100.1；rust-toolchain.toml 钉 nightly 1.103.0，本轮未装未跑 cargo——产品代码零改动无重跑义务）；bb 在 `.tools/bin/bb`、APS 仓在 `.tools/Acceptance-Pipeline-Specification`（**mutator patch 未 apply——本轮未用 mutator，hardender 轮重建时须补**沿袭登记）；GitHub 直连超时时 gh-proxy.com 前缀（clone 与 release 通吃）；TUNA rustup 直链 rustup-init 在 `/rustup/rustup/dist/<arch>/rustup-init` 双层路径（notes/environment.md 本轮补正）。
- 本轮无 blocked、无待批项——coder 销项轮移交的唯一义务项已销案。

### 实现定义值登记
- D151–D167 登记沿袭生效；**D167 v1.2 改判**（ezr-mktorrent CLI rels = 相对公共父目录嵌套树路径，操作者 20261220 显式立轮裁决覆盖 v1.1 单层定案，phase-04 v1.2）。
- phase-02 D44–D109、phase-03 D120–D150、phase-05 D91–D100 不变；本轮产品面零改动、无新增产品契约值（D167 改判为 QA 工具面 CLI 行为边界，产品实现已由 coder 销项轮落地）。

## 二、当前产出情况

### 本会话产物清单
1. `project/mission/phase-04.md` v1.2：标题版本 + v1.2 修订注记 + D167 行改判 + FR-04-09④ 行内同步 + §1 总览行同步 + §3 头更新。
2. `project/mission.md` v1.83：标题版本 + v1.83 大纲注记 + 分期索引 phase-04 行（v1.2 + D151–D167 现行化）。
3. `project/notes/environment.md` + `notes/INDEX.md`：两则经验（工作区版本差恢复纪律 / TUNA rustup 双层路径补正）。
4. `project/handoff.md`：本文件。
5. 工作区恢复（非产物）：coder 销项轮 12 文件自归档 swarm-20261220-211417 恢复入 project/（4 产品源文件 + features/09 v1.68 + qa/09 v1.68 + suite_bt_engine.py + notes ×4 + 交接）——fresh clone 的 GitHub HEAD（bb79f81）落后于最新完成轮，恢复后 diff -rq 清零。
- 产品代码 `project/ezr/` 本轮**零新增改动**（恢复内容为 coder 销项轮已验证产物，字节恒等）；ezr-demo 零触碰。

### 验证证据
| 验证项 | 结果 | 命令/方法 |
|---|---|---|
| 恢复完整性 | 12 文件恢复后 `diff -rq <归档>/project project` 清零 | 归档解包至 .work/tmp/arch 逐文件 cp + diff 校验 |
| APS gherkin-parser | features/09（恢复态 v1.68）exit 0 | `(cd .tools/Acceptance-Pipeline-Specification && <swarm>/.tools/bin/bb gherkin-parser <abs feature> .work/tmp/f09.restored.json)` |
| APS gherkin-ir-dry-checker | exit 0；findings 136 = coder 销项轮基线恒等（零回归旁证） | `同目录 bb gherkin-ir-dry-checker <ir> <out>`（.work/tmp/f09.restored.dry.json） |
| RAG 索引 | 285 文件/3133 分块重建 + 写入后增量刷新（变更 4 文件） | `bin/rag/rag index project --types md,feature,py,rs,json` |
| 产品测试面 | 零改动无重跑义务——coder 销项轮基线沿袭：bin 1430P + crate 541P + 集成 2501P / clippy 0 警告 / fmt CLEAN（恢复内容与该轮验证态字节恒等） | 沿 coder 销项轮 handoff 验证证据（cargo test 三账 / clippy --all-targets / fmt --check） |

### 对账口径
- 本轮为纯 mission/ 修订轮：Gherkin 与 QA 文档零改动（features/09 v1.68、qa/09 v1.68 由 coder 销项轮完成，本轮仅恢复）；场景数/用例数不变（features/09 仍 28 场景）。
- 规格三层对账：phase-04 v1.2（D167 改判）↔ features/09 v1.68 场景 27（嵌套树步骤）↔ qa/09 v1.68 QA-BE-27 ⑤（嵌套树臂）——三层口径一致，coder 轮移交义务闭环。
- mission 版本链：v1.82 → v1.83（本轮注记列于 v1.83，历史注记不改写）；phase-04 v1.1 → v1.2（v1.1 注记保留不改写，改判以 v1.2 注记承载）。
- Inversion 受限退化沿先例：操作者授权「自行决策」即阶段 1 答案（本轮无新增歧义，未触发阶段 2；唯一裁决面 D167 已由操作者 20261220 显式立轮裁决，specifier 只做 mission 侧落账）。

### 待办与待批（未决项）
- **无 blocked、无待批、无待办**——coder 销项轮移交的「phase-04 D167 行同步修订」已销案，规格三层处于对齐状态。
- 环境沿袭登记（非本轮义务）：hardender 轮重建 .tools 时须补 APS mutator patch apply（本轮未用 mutator）。

### 移交建议
- 规格三层与实现处于对齐状态，无未决分歧（specifier Done）。
- 可选下一步（沿 coder 销项轮移交建议，均为独立轮次，操作者显式启动）：
  1. `six-pack/QA`：按 qa/09 v1.68 口径实跑 runner（④⑤ 记 P 需 Rust e2e 证据对账；前置 pyte/wcwidth/libtorrent/bencodepy aliyun pip）；
  2. `six-pack/cleaner`/`hardender`：coder 销项轮新增测试的 CRAP/变异消费面（crate +4 测、bin +6 测）+ 存量 CRAP ACTIONABLE 62 条 comp=7 形态族。
- 产品侧后续如需新 feature 迭代：specifier 新需求轮（经操作者显式启动）。

By specifier.
