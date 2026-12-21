# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/specifier（20261221 同窗更长行裁决轮：操作者 chat 选择题面板三题裁决收口——①同窗更长行裁「否」，帮助窗宽度 CW-07/D168 终态定案（86×24），spec 三层终态同步 + phase-01 v1.62（D168 登记 + 标题版本补齐）+ mission v1.85；②runner 臂覆盖缺口专项轮立项（qa/14/15/16/18 四文档头注立项注，21 用例）；③无新 feature；产品代码零改动，APS 双版本对账 findings 恒等）**
> 路径：specifier（20261217 锁值同步）✓ → coder（20261218 crate 化轮）✓ → coder（20261218 余量移植轮）✓ → coder（20261219 轮二～轮十一）✓ → specifier（20261219/20 收口三轮）✓ → coder（20261220 遗留销项）✓ → architect（20261220 引擎下沉轮）✓ → QA（20261220 销项轮）✓ → specifier（20261220 遗留裁决轮）✓ → coder（20261220 销项轮）✓ → specifier（20261220 嵌套树改判轮）✓ → coder（20261220 全新环境基线轮）✓ → cleaner（20261220 清理轮）✓ → architect（20261221 展示层协议库隔离轮）✓ → hardender（20261221 变异消费面加固轮）✓ → hardender（20261221-2 遗留销项轮）✓ → QA（20261221 终验轮）✓ → specifier（20261221 裁决收口轮）✓ → coder（20261221 CW-07 加宽实现轮）✓ → **specifier（本轮，20261221 同窗更长行裁决轮）**
> 会话：six-pack-specifier-20261221（上游交接 = coder CW-07 加宽实现轮 handoff + 操作者 chat 指令「执行 six-pack/specifier，遇到问题在合理和正确的前提下（而不是偷懒简化），自行决策；不要并发执行，不要后台执行」+「ezr 不需要兼容旧的版本」（钦定沿袭再确认）；本轮任务 = 上轮移交的同窗更长行待批项裁决收口 + runner 臂立项决策 + 下一 feature 询问，Inversion 阶段 1 经 **chat 选择题面板三题一次收齐**（面板通道本轮可用，历轮受限退化口径更新，见 notes/environment 本轮条目））
> 环境：仓库落位 **/home/z/projects/draft-0377a9cd-d519-499a-b07c-cc00f29ebc16/swarm-ezr2**（本沙箱 fresh clone，GitHub HEAD 1a8ea25 coder:yz1 = coder CW-07 轮产物已提交推全，git 树干净；历轮 /home/z/swarm-ezr2 路径为本沙箱无涉）。rustup stable 1.100.1 前台装（TUNA 双探针当期最快 61MB/s，--profile minimal；本轮规格纯文本轮无 cargo 职责，nightly-2026-12-20 钉版与度量三件未装——按需轮按 engineering.md「工具启动」条款重建）；bb v1.13.232 static 落 `.tools/babashka/bb`（api.github.com 直连查清单确认资产名 babashka-1.13.232-linux-amd64-static.tar.gz + gh-proxy 前缀下载）+ APS 仓 accaa33 落 `.tools/Acceptance-Pipeline-Specification`（gh-proxy clone，与历轮基线同版保 findings 口径可比；bb 调用前 export PATH 指向 .tools/babashka）；pip/pyte 等 runner 依赖未装（本轮无 runner 实跑职责）。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 MDM 移植 + BT 引擎 + TUI + libtorrent crate 协议核心，引擎编排层已下沉 libtorrent）。需求权威 = `mission.md`（**v1.85**）+ `mission/phase-01.md`（**v1.62**）+ `phase-02.md`（v1.30）+ `phase-03.md`（v1.8）+ `phase-04.md`（v1.2）+ `phase-05.md`（v1.7）；ezr 不做旧版本兼容（操作者钦定沿袭再确认）。
- ezr-demo：仓内 TUI 界面演示原型（镜像参照物，历轮零触碰，沿 20261109 豁免裁决；本轮 CW-07 终态收口仅产品面与规格文档，demo 不同步、零触碰）。
- 前轮链条：specifier → coder（crate 化/余量移植 轮二～轮十一）→ specifier（收口三轮）→ coder（遗留销项）→ architect（引擎下沉）→ QA（销项）→ specifier（遗留裁决轮）→ coder（销项轮）→ specifier（嵌套树改判轮）→ coder（全新环境基线轮）→ cleaner（清理轮）→ architect（展示层协议库隔离轮）→ hardender（变异消费面加固轮）→ hardender（软 Gherkin 执行层重建与全量实跑）→ QA（20261221 终验全量收口）→ specifier（20261221 裁决收口）→ coder（20261221 CW-07 加宽实现）→ **specifier（本轮：同窗更长行裁决收口）**。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| 历轮至 hardender | phase-01/02/03/05 规格三层 + 产品端全量实现 + MDM 引擎 + libtorrent crate + 加固测试族 + 协议面差分变异 + 软 Gherkin 执行层 | 已交付（历轮 handoff 归档） | 变异 392 点非等价存活率 0；soft 账守恒 1426 = 1409 + 17；三账全绿 |
| QA（20261221 终验轮） | 基线八项全绿逐字恒等 + 23 runner 套件全量实跑 304P/0F/4S + QA-PC-15 可执行化销欠账 + cmd_window 三处期号同步 + fixture 侧假红加固三处 + 产品源码零改动 | 已交付（20261221 归档） | 基线八项：fmt/clippy/bin 1433P/crate 565P/集成 2505P/hardening 18P/arch_check 25 规则/属性 12/12 |
| specifier（20261221 裁决收口轮） | dht_entries 重复条目互斥裁决落录（phase-03 v1.8）+ CW-07 加宽基线落规格三层 + mission v1.84 | 已交付（20261221 归档） | APS parser 3/3 exit 0；dry-check 基线差分 delta=0 |
| coder（20261221 CW-07 加宽实现轮） | help.rs HELP_W 70→86（D168）+ 测试几何随动 + 双 runner 判据切换全文/86 列锚 + TDD 红绿全链 + 经验两条 | 已交付（20261221 归档，GitHub HEAD 1a8ea25 含全部产物） | TDD 红→绿（help_ 10 测全过）；基线八项全绿恒等；双 runner 实跑绿（cmd_window 8P + tui_display 25P） |
| **specifier（本轮，20261221 同窗更长行裁决轮）** | ①同窗更长行裁决结案（裁「否」）：features/06 场景 07 判据行与头注终态化 + qa/06 QA-CW-07 + qa/01 QA-TD-19 终态化；②phase-01 v1.62（D168 行登记 + FR-01-107 行内注记 + 标题版本补齐 v1.1→v1.62）+ mission.md v1.85（注记 + 分期索引 phase-01 v1.35→v1.62 补齐）；③runner 臂可执行化专项轮立项：qa/14/15/16/18 四文档头注立项注（21 用例范围清单）；④经验一条入 notes/environment.md + INDEX 一行；⑤handoff 本文件 | 已交付（本轮归档待 complete） | APS parser 8 场景 exit 0 + dry-checker findings 29=29 与 HEAD 集合级恒等（delta=0）；产品代码零改动 |

### 遗留受限项（当前有效）
- **已定案验收边界（非待办）**：①LSD 多播 e2e 拨号臂 = 永久 S（qa/15 v1.3）；②QA-MG-07 demo 演示臂 S（demo 永久豁免沿袭）；③demo PTY verify 家族沿袭不修（20261110 裁决）；④QA-AB-07 D53 退役留空位（规程钦定）；⑤QA-AL-07 封禁 IP TEST-NET 沙箱无可达对端 S（环境判据内嵌）；⑥QA-HT-10 稀疏判据 S 兜底（overlay fs 不物化稀疏，环境判据内嵌）。
- **满载敏感点三处（非缺陷，判别法归档 notes/testing.md）**：`reconfigure_task_limit_slows_within_burst_window`、`socks5_non_connect_command_replies_07`、`ezr-fixture stall_ms_delays_body_after_headers`。
- **CRAP/CPD 口径漂移登记（非缺陷，非待办）**：CRAP actionable 181（ezr 63 + crate 118）；CPD 合并扫描 468 组精确恒同（ezr-only 131）。下游对账命令见 QA 终验轮 handoff 二·验证证据③（口径不变；本轮纯文档改动，度量账预期不敏感）。
- **架构裁决登记（沿袭生效）**：CRAP 残余不拆 + 变异点 >100 文件 12 个维持不拆 + CPD 克隆消费面 + engine/mod.rs 协议枢纽维持——均沿 architect 20261110/20261124/20261221 判例。
- **同窗更长行观察项已结案（本轮裁「否」，移出遗留清单）**：帮助窗 86×24 终态，BT 组「鼠标滚轮」（键+值 118 显示列）截断维持终态，「全条目单行全文可见」不立新基线（全文可见需窗宽 ≥132 列，超终端建议 120 列、80 列终端不可用）；定案登记 phase-01 D168 + FR-01-107 行内注记。
- **工具链**：钉版 nightly-2026-12-20 未装（本轮无 cargo 职责）；度量三件未装机（同上，按需轮重建）；bb/APS 已装机（见会话行环境）。
- 本轮无 blocked。

### 实现定义值登记
- D151–D167 登记沿袭生效。
- **D168 = 帮助窗宽度 HELP_W 86（本轮终态定案并入 mission/phase-01.md D 表）**：终态判据 = 容纳【命令窗口（A）】组「输入内容」条目值全文案（64 显示列）单行完整可见不截断；推导 = 边框 2 + kd 行前缀 4 + 键列 pad_right 16 + 值文案 64 显示列（east_asian_width 计量）= 86；HELP_H 24 不变；**同窗更长行裁决（操作者裁「否」）**：更长条目（BT 组「鼠标滚轮」值 110 显示列）截断维持终态，全文可见需 ≥132 列不立基线；原 70×24 过渡态退役。

## 二、当前产出情况

### 本会话产物清单
1. `project/features/06-cmd-window.feature`：场景 07 加宽基线判据行终态化（86×24 终态 + 更长条目截断维持终态·裁「否」）+ 头注加宽裁决落注同步（coder 轮已落地 + 同窗更长行结案）。
2. `project/qa/06-cmd-window-qa.md`：QA-CW-07 渲染口径注记终态化（全文判据生效、过渡态双锚退役、同窗更长行结案登记）。
3. `project/qa/01-tui-display-qa.md`：QA-TD-19 宽度落录终态化（86×24 终态 + runner 86 列/全文锚生效 + 同窗更长行结案登记）。
4. `project/mission/phase-01.md`（v1.61 → **v1.62**）：标题版本号补齐（历史注记实至 v1.61 而标题停 v1.1）+ v1.62 修订注记 + FR-01-107 行内注记（70×24 退役 → 86×24）+ D 表新增 **D168 行**（终态定案 + 推导 + 裁决依据）。
5. `project/mission.md`（v1.84 → **v1.85**）：v1.85 修订注记（裁决收口全貌）+ 分期索引 phase-01 版本行补齐（v1.35 → v1.62）。
6. `project/qa/14-dht-qa.md` / `qa/15-pex-lsd-qa.md` / `qa/16-bep10-fast-qa.md` / `qa/18-trackers-discovery-qa.md`：四文档头注**立项注**（runner 臂可执行化专项轮已立项，范围 = QA-DH-01–07 / QA-PL-01–05 / QA-EF-01–06 / QA-DW-01–03 共 21 用例；QA-DW-04 demo 臂沿 20261109 豁免不在范围；流程立项注无判据改动不递增文档版本）。
7. `project/notes/environment.md`：本轮条目两则（chat 选择题面板通道可用实录/通道能力漂移口径 + APS 工具链重建实录）；`notes/INDEX.md` 索引行。
8. `project/handoff.md`：本文件。
- **产品行为变更面 = 零（纯裁决收口文档轮）**：`git status` 变更 = 上述 10 文件 + handoff.md；产品源码（ezr/、ezr-demo/）零触碰。

### 验证证据
| 验证项 | 结果 | 命令（可复现） |
|---|---|---|
| APS gherkin-parser（features/06 本轮版） | 8 场景，exit 0 | `export PATH=$PWD/.tools/babashka:$PATH && (cd .tools/Acceptance-Pipeline-Specification && bb gherkin-parser <repo绝对路径>/project/features/06-cmd-window.feature <repo>/.work/tmp/06-new.json)` |
| APS dry-checker 基线对账 | findings 29 = 29，集合级恒等（new-only 0 / head-only 0） | 同上双版本：HEAD 基线经 `git show HEAD:project/features/06-cmd-window.feature > .work/tmp/06-head.feature` 后同法跑 parser + `bb gherkin-ir-dry-checker`，diff 两组 findings JSON |
| 规格三层一致性 | features/06 场景 07、qa/06 QA-CW-07、qa/01 QA-TD-19、phase-01 FR-01-107/D168 四处终态口径一致（86×24 / 118 列 / 132 列推导同源） | python east_asian_width 实测复算（值 64 显示列 / 「鼠标滚轮」值 110 列、键+值 118 列 / 全文可见需 132 列） |
| 产品代码 | 零改动 | `git status --short`（变更仅文档 11 文件）+ `git diff --stat` 复核 |

### 对账口径
- 干预面纯文档：11 文件（features/06 + qa/06 + qa/01 + phase-01 + mission.md + qa/14 + qa/15 + qa/16 + qa/18 + notes/environment.md + notes/INDEX.md）+ handoff.md；无产品源码、无 runner（suite_*.py）、无 feature 断言语义改动——APS findings 恒等即零语义漂移证据。
- **前账勘误核证（「handoff 数字以实测为准」条款）**：①上轮 handoff 记「qa/18-trackers-discovery（3）用例无独立 runner 臂」——实测 qa/18 共 4 行 QA-DW-01–04，其中 QA-DW-04 = ezr-demo 演示臂（沿 20261109 demo 永久豁免裁决），产品侧缺口确为 3，立项范围 21 用例（7+5+6+3）准确；②phase-01 标题版本号 v1.1 为历史遗漏（注记区实际已至 v1.61），本轮随 v1.62 一并补齐，mission 分期索引 phase-01 行（v1.35）同步补齐。
- 帮助窗基线账沿袭恒等：本轮未改任何产品/测试/runner，基线八项（bin 1433P / crate 565P / 集成 2505P / hardening 18P / 属性 12/12 / fmt CLEAN / clippy 0 / arch_check 全过）与双 runner 实跑账（cmd_window 8P + tui_display 25P）全部沿 coder 轮归档口径继续有效。

### 待办与待批（未决项）
- **无 blocked、无产品缺陷待修、无本轮新增待批项**。沿袭待办（不阻塞下游）：
  1. **runner 臂覆盖缺口专项轮（本轮已立项，待操作者显式启动执行轮）**：qa/14 QA-DH-01–07、qa/15 QA-PL-01–05、qa/16 QA-EF-01–06、qa/18 QA-DW-01–03 共 21 用例补独立 runner 臂（suite_dht.py / suite_pex_lsd.py / suite_bep10_fast.py / suite_trackers_discovery.py 形态）与实跑验证；可执行化观察载体设计沿 QA-PC-15 先例在专项轮内定案（验收 = runner 实跑全绿）；执行角色建议 six-pack/QA（fixture 建设量大时可协同 coder）；立项注已落四文档头注。
  2. 满载敏感点 / CRAP 噪声带 / 验收边界等沿袭登记见一·遗留受限项（均为非待办状态账）。
- 同窗更长行观察项已结案（本轮裁「否」终态），不再是待办。

### 移交建议
- 本轮为裁决收口轮，产品零改动、基线账全部沿袭恒等。下游可选（均待操作者显式启动）：
  1. **six-pack/QA（本轮已立项的专项轮）**：runner 臂 21 用例可执行化——本轮立项注即任务依据，handoff 待办 1 为范围清单。
  2. **six-pack/cleaner**：沿上轮移交建议做保持行为清理与度量收敛（度量三件按「工具启动」条款重建）。
  3. 产品侧新 feature 迭代：操作者已确认本轮无新 feature，需求轮待后续显式指令（specifier 新需求轮）。

By specifier.
