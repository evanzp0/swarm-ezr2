# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/coder（20261223-4 经验库再精简轮：操作者 chat 指令——①经验库精简，单文件 ≤500 行，删除非必要描述；②「条目不能内嵌裁决史/括注」写入宪法（操作者明确指示的制度性修订））**
> 路径：specifier（20261221）✓ → coder（20261222 系列四轮）✓ → specifier（20261222-4）✓ → coder（20261223 门控）✓ → coder（20261223-2 精简）✓ → coder（20261223-3 BT 三项修复）✓ → **coder（本轮 20261223-4，操作者直启微会话）**
> 会话：six-pack-coder-20261223-4（上游交接 = 上轮 handoff + 操作者 chat 指令；本轮任务 = 经验库再精简 + 宪法修订——已收口）
> 环境：沿用上轮沙箱（rustup 钉版 nightly-2026-12-20 rsproxy + cargo rsproxy sparse + .tools/libtorrent v2.1.3 参考源码）；纯文档轮零构建零测试；顺序执行不并发

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 MDM 移植 + BT 引擎 + TUI + libtorrent crate 协议核心）。需求权威 = `mission.md`（v1.86）+ `mission/phase-01.md`（v1.62）+ `phase-02.md`（v1.30）+ `phase-03.md`（v1.9）+ `phase-04.md`（v1.2）+ `phase-05.md`（v1.7）；ezr 不做旧版本兼容（操作者钦定沿袭）。
- ezr-demo：仓内 TUI 界面演示原型（镜像参照物，永久豁免六包各角色，历轮零触碰沿袭）。
- 前轮链条：specifier（20261221）✓ → coder（20261222 系列四轮）✓ → specifier（20261222-4）✓ → coder（20261223 门控）✓ → coder（20261223-2 精简）✓ → coder（20261223-3 三项修复：①重启失联 fastresume 采信 ②反吸血限时封禁 `bt.leech_ban_minutes` ③启动禁同步 DNS）✓ → **coder（本轮）**。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| 历轮至 coder（20261223-3 三项修复） | 规格三层 + 产品全量实现 + libtorrent crate + 修复族（D173–D180）+ notes 精简态 | 已交付（上轮归档 swarm-20261223-183255） | crate 593P/0F + bin 1436P/0F + 集成 995/2/1 + fixture 46 + mkt 6 + proxy 24 + fmt/clippy/arch_check 全绿 |
| **coder（20261223-4 经验库再精简 + 宪法修订）** | ①CONSTITUTION.md 第三章条目写法增补「条目不得内嵌裁决史/括注」（操作者明确指示）；②notes/ 四文件按新规则全文重写（architecture 88.7KB→60KB、testing 82.1KB→65.7KB、environment 27.5KB→23.5KB、INDEX 2.2KB→2.0KB，总计 200.5KB→151.7KB）；③函数级引用锚修复 2 处（write_nodes_entry/read_node_endpoint、calculate_node_id）；④本 handoff | 已交付（本轮归档） | 行数四文件全部 ≤500（172/118/66/20）；55 锚跨文件全命中；RAG 索引刷新 271 文件/2999 分块 |

### 遗留受限项（当前有效）
- **已定案验收边界（非待办）**：①QA-PL-02-LOCALNET 本地网段臂 S；②QA-MG-07 demo 演示臂 S（demo 永久豁免）；③demo PTY verify 家族不修；④QA-AB-07 D53 退役留空位；⑤QA-AL-07 TEST-NET 沙箱无可达对端 S；⑥QA-HT-10 稀疏判据 S 兜底。
- **受限口径登记（当前有效）**：①choker 侧入站待决请求 reject 未实现；②per-request 超时 reaper 未建；③tracker announce 静态候选零拨号观察；④QA-DH-01 引导帧族措辞；⑤满载敏感点三处 / CRAP·CPD 口径漂移 / 架构裁决登记沿袭生效。
- **上轮声明项沿袭**：①WebRTC 臂无对端 IP 身份域不适用 IP 黑名单（非缺口）；②做种恢复与 recheck_all 路径 announce 仍串行于重验之后（做种态「校验中」诚实承载；如需做种态即时 announce 归 specifier 轮裁决）。
- **本轮丢失面声明**：删除的是裁决史/括注（轮次与日期、判例出处编号、操作者裁决引用、实录叙事、快照数字如旧轮测试计数公式）；全部可复用规则条目保留（条目数不变：architecture 48 / testing 47 / environment 31 量级逐条对应旧条目）；函数级引用锚（外部参考实现的函数名）按 testing.md「函数级引用纪律」保留并在误删后修复 2 处。
- 本轮无 blocked。

### 实现定义值登记
- D151–D180 登记沿袭生效；本轮零产品代码改动，零新增 D 值。宪法修订 = 操作者明确指示的制度性修订（修订内容：条目写法增补「条目不得内嵌裁决史/括注——轮次与日期、判例出处、操作者裁决引用等叙事性内容一律不入条目正文，条目只保留结论、纪律与可执行判据」）。

## 二、当前产出情况

### 本会话产物清单
1. `CONSTITUTION.md`：第三章「踩坑与经验沉淀」条目写法增补裁决史/括注禁令（操作者明确指示，唯一制度性改动）。
2. `project/notes/architecture.md`：全文按新规则重写——删除轮次/日期/D 值/裁决引用/实录叙事/深路径出处，保留全部规则与可执行判据（含函数级引用）；172 行 / 59.9KB。
3. `project/notes/testing.md`：同口径重写；118 行 / 65.7KB。
4. `project/notes/environment.md`：同口径重写；66 行 / 23.5KB。
5. `project/notes/INDEX.md`：历史注记清除、条目写法对齐宪法新规则、维护规则补「单文件 ≤500 行」上限。
6. `project/handoff.md`：本文件。
- **精简总量：notes/ 四文件 200,545B → 151,745B（字节 −24%），行数 376 行（每文件远低于 500 行上限）**。精简方式 = 三文件全文通读后逐条重写：规则与可执行判据全保留、裁决史/括注零保留；上游交接/规格/产品代码零触碰（git diff = CONSTITUTION + notes 四文件 + handoff）。

### 验证证据
| 验证项 | 结果 | 命令（可复现） |
|---|---|---|
| 行数上限 | 四文件 172/118/66/20 行，全部 ≤500 | `wc -l project/notes/*.md` |
| 字节量 | 200,545B → 151,745B（−24%） | `wc -c project/notes/*.md` |
| 锚点存活 | 55 锚跨文件 grep 全命中（fast_mask/allowed_fast/peer_is_interesting/send_choke/write_nodes_entry/read_node_endpoint/calculate_node_id/decode_packet_full/leech_ban_minutes/fastresume 采信/start_paused/scope_id/crap_calc/mutation_count/feature_path/ttp]/goproxy/manylinux 等；3 条初报缺失经核为探针映射笔误非内容丢失） | python3 逐锚 `in open(f).read()` 布尔探针 |
| 函数级引用纪律 | 外部参考实现函数名锚保留（误删 2 处本轮修复） | `grep -c "write_nodes_entry\|calculate_node_id" project/notes/testing.md` |
| 裁决史/括注清除 | 抽查全部条目无轮次/日期/D 值/裁决引用残留 | 逐节人工复核 + `grep -c "D1[0-9][0-9]\|操作者.*裁决\|实录" project/notes/*.md` |
| RAG 索引 | 271 文件 / 2999 分块（5 变更文件重索引） | `python3 bin/rag/rag index project --types rs,md,toml,py` |
| 产品零改动 | git diff 仅 CONSTITUTION.md + notes 四文件 + 本 handoff | `git status --short` |

### 对账口径
- 字节量以 `wc -c` 实测为准；规则保全口径 = 条目一一对应（每条旧条目在新文件中有对应条目，正文去叙事留规则），以锚点探针 55/55 命中为机械证据。
- 快照数字（旧轮测试计数公式、历史测速数字）按新规则属裁决史删除——对账方法本身保留在条目中，数字由各轮实测重建。
- 归档 = `bin/swarm complete` 全新归档（工作区含上轮三项修复 + 本轮精简与宪法修订整体打包）。

### 待办与待批（未决项）
- **无 blocked、无待批**。沿袭登记见「遗留受限项」。
- qa/16 QA-EF-05 判据列「runner 未覆盖面」立项注回填仍归 specifier 轮（沿袭）。

### 移交建议
- 本轮为纯文档精简 + 宪法修订轮（产品/规格/runner 零改动），无强制续跑节点：
  1. 若操作者认可，径行 `bin/swarm complete` 归档即终点（本轮已执行归档）。
  2. 下游可选：**six-pack/QA**（上轮三项修复的 runner 面覆盖评估——leech_ban_minutes 生效臂与 fastresume 采信臂目前仅有单测承载）或 **six-pack/specifier**（做种态即时 announce 语义裁决），均待操作者显式启动。

By coder.
