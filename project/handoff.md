# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/specifier（20261221 裁决收口轮：QA 终验轮三件待裁决项经 Inversion 选择题面板操作者钦定收口——①PC-15 规格随实现改判「重复条目拒绝启动」（D126/feature 场景 15/QA-PC-15 三层同步，产品零改动）②CW-07 钦定加宽帮助窗显示全文（规格面锁定终态判据，实现归下一 coder 轮）③无新 feature；dry-check 基线差分 delta=0 零新增）**
> 路径：specifier（20261217 锁值同步）✓ → coder（20261218 crate 化轮）✓ → coder（20261218 余量移植轮）✓ → coder（20261219 轮二～轮十一）✓ → specifier（20261219/20 收口三轮）✓ → coder（20261220 遗留销项）✓ → architect（20261220 引擎下沉轮）✓ → QA（20261220 销项轮）✓ → specifier（20261220 遗留裁决轮）✓ → coder（20261220 销项轮）✓ → specifier（20261220 嵌套树改判轮）✓ → coder（20261220 全新环境基线轮）✓ → cleaner（20261220 清理轮）✓ → architect（20261221 展示层协议库隔离轮）✓ → hardender（20261221 变异消费面加固轮）✓ → hardender（20261221-2 遗留销项轮）✓ → QA（20261221 终验轮）✓ → **specifier（本轮，20261221 裁决收口轮）**
> 会话：six-pack-specifier-20261221（上游交接 = QA 20261221 终验轮产物 + 操作者 chat 指令「执行 six-pack/specifier，遇到问题在合理和正确的前提下自行决策；不要并发执行，不要后台执行；遗留问题在 CHAT 中详细描述」+「ezr 不需要兼容旧的版本」（钦定沿袭再确认）；Inversion 面板三答案：①PC-15 规格随实现：拒绝启动 ②CW-07 加宽帮助窗显示全文 ③无新 feature）
> 环境：全新沙箱。仓库落位 **/home/z/swarm-ezr2**（历轮 stamps 约定路径；本沙箱 /home/z/my-project 与工作区同 rootfs——20261123 持久区迁移判据在本挂载形态下无差异，见 notes/environment）。rustup stable 1.100.1（TUNA dist 前台装；本轮规格面零 cargo 使用，产品钉版 nightly-2026-12-20 待 coder 轮开工时按 rust-toolchain.toml 自动拉起或显式安装）；crates rsproxy sparse（~/.cargo/config.toml）；bb v1.13.232 落 `.tools/babashka/bb` + APS 仓 `.tools/Acceptance-Pipeline-Specification`（gh-proxy 前缀装机，历轮口径；bb 调用前逐 shell PATH export）；度量件（llvm-cov/PMD/cargo-mutants）**未装机**——coder/QA 轮按 engineering.md「工具启动」条款重建。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 MDM 移植 + BT 引擎 + TUI + libtorrent crate 协议核心，引擎编排层已下沉 libtorrent）。需求权威 = `mission.md`（**v1.84**）+ `mission/phase-01.md`（v1.61）+ `phase-02.md`（v1.30）+ **`phase-03.md`（v1.8，本轮 D126 改判）** + `phase-04.md`（v1.2）+ `phase-05.md`（v1.7）；ezr 不做旧版本兼容（操作者钦定沿袭，本轮 chat 再确认）。
- ezr-demo：仓内 TUI 界面演示原型（镜像参照物，历轮零触碰，沿 20261109 豁免裁决；CW-07 加宽裁决仅产品面，demo 不同步）。
- 前轮链条：specifier → coder（crate 化/余量移植 轮二～轮十一）→ specifier（收口三轮）→ coder（遗留销项）→ architect（引擎下沉）→ QA（销项）→ specifier（遗留裁决轮）→ coder（销项轮）→ specifier（嵌套树改判轮）→ coder（全新环境基线轮）→ cleaner（清理轮）→ architect（展示层协议库隔离轮）→ hardender（变异消费面加固轮）→ hardender（软 Gherkin 执行层重建与全量实跑）→ QA（20261221 终验全量收口）→ **specifier（本轮：裁决收口）**。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| 历轮至 cleaner | phase-01/02/03/05 规格三层 + 产品端全量实现 + MDM 引擎 + libtorrent crate + 加固测试族 + 四项裁决收口 | 已交付（历轮 handoff 归档） | cleaner：三账 bin 1433P + crate 558P + 集成 2505P 全绿；CRAP actionable 169 / CPD 592 对 / 变异点 5949 点登记 |
| architect（20261221） | 四阶段评审违规清单全 ∅ + arch_check 规则 24/25 + libtorrent 属性测试 5→12 + 既有属性域修复两型 + CRAP/变异点拆分边界裁决维持判例 | 已交付（20261221 归档） | 三账 bin 1433P/0F + crate 565P/0F（4 ignored）+ 集成 2505P exit 0；clippy 0 + fmt CLEAN；arch_check 25 规则全过；属性 12/12 |
| hardender（20261221） | libtorrent 协议面五文件清单制差分变异 392 点全判定（351 杀 + 2 超时杀 + 30 unviable + 9 等价论证）；新建 `libtorrent/tests/hardening_protocol.rs` 18 测；产品源码零改动 | 已交付（20261221 归档） | 变异 392 = 351C + 2T + 30U + 9E → 非等价存活率 0；加固套件 18/18 绿；三账全绿恒等；clippy 0 + fmt CLEAN；arch_check 25 规则全过 |
| hardender（20261221-2） | 软 Gherkin 验收变异执行层五文件重建 + 27 feature 1426 格全量实跑（1409 全杀 + 17 过滤等价）+ equivalence-filter 17 条全 current + 基线八项全绿恒等复验 + CRAP/DRY 复跑对账 | 已交付（20261221-2 归档） | soft 账守恒 1426 = 1409 + 17；语言变异 392 点账维持；CRAP 182；CPD 468 组精确恒等 |
| QA（20261221 终验轮） | 基线八项全绿逐字恒等 + 23 runner 套件全量实跑 304P/0F/4S + QA-PC-15 可执行化销欠账 + cmd_window 三处期号同步 + fixture 侧假红加固三处 + 产品源码零改动 | 已交付（20261221 归档） | 基线八项：fmt/clippy/bin 1433P/crate 565P/集成 2505P/hardening 18P/arch_check 25 规则/属性 12/12；CRAP 181（crate 恒等）；CPD 468 组恒等 |
| **specifier（本轮，20261221 裁决收口轮）** | 三件待裁决项收口：①PC-15 规格面三层同步（phase-03 D126 尾句改判 + features/01-persistence-config 场景 15 And 行/Examples ③ 期望改判 + qa/01 QA-PC-15 行改判）+ runner docstring 同步（断言零改动）；②CW-07 加宽基线落规格（features/06-cmd-window 场景 07 新增全文可见判据行 + features/01-tui-display 场景 19 几何过渡注记 + qa/06 QA-CW-07 落录 + qa/01-tui-display QA-TD-19 落录）；③mission.md v1.84 + phase-03 v1.8 版本登记；④经验分流三条（engineering.md + aps.md + notes/environment.md） | 已交付（本轮归档待 complete） | APS parser 3/3 exit 0；dry-check 基线差分 delta=0（详见二·验证证据）；runner py_compile 过；编辑读回布尔探针 22 处核验；产品源码/ezr-demo 零改动 |

### 遗留受限项（当前有效）
- **已定案验收边界（非待办）**：①LSD 多播 e2e 拨号臂 = 永久 S（qa/15 v1.3）；②QA-MG-07 demo 演示臂 S（demo 永久豁免沿袭）；③demo PTY verify 家族沿袭不修（20261110 裁决）；④QA-AB-07 D53 退役留空位（规程钦定）；⑤QA-AL-07 封禁 IP TEST-NET 沙箱无可达对端 S（环境判据内嵌）；⑥QA-HT-10 稀疏判据 S 兜底（overlay fs 不物化稀疏，环境判据内嵌）。
- **满载敏感点三处（非缺陷，判别法归档 notes/testing.md）**：`reconfigure_task_limit_slows_within_burst_window`、`socks5_non_connect_command_replies_07`、`ezr-fixture stall_ms_delays_body_after_headers`。
- **CRAP/CPD 口径漂移登记（非缺陷，非待办）**：CRAP actionable 181（ezr 63 + crate 118，crate 侧精确恒等，ezr −1 属 FN 分段级测量噪声带）；CPD 合并扫描 468 组精确恒同（ezr-only 131 恒等）。下游对账命令见 QA 终验轮 handoff 二·验证证据③（口径不变）。
- **runner 臂覆盖缺口登记（沿袭，非本轮新增）**：qa/14-dht（7）/15-pex-lsd（5）/16-bep10-fast（6）/18-trackers-discovery（3）四文档 21 用例无独立 runner 臂；qa/01-throttle（TP-08/09/11/12）与 qa/08-modify-bt（MB-01/02/04-07/09/13）部分行同形态。是否立专项可执行化轮由操作者决定。
- **架构裁决登记（沿袭生效）**：CRAP 残余不拆 + 变异点 >100 文件 12 个维持不拆 + CPD 克隆消费面 + engine/mod.rs 协议枢纽维持——均沿 architect 20261110/20261124/20261221 判例。
- **工具链**：产品钉版 nightly-2026-12-20 本沙箱未装（本轮规格面零 cargo 使用）；bb/APS 已装机（见会话行环境）；度量件未装机，coder/QA 轮按 engineering.md「工具启动」重建。
- 本轮无 blocked。

### 实现定义值登记
- D151–D167 登记沿袭生效；本轮零新增产品契约值。CW-07 加宽后帮助窗宽度取值由实现按容纳「输入内容」全文案选定，落值后如构成产品契约值由 coder 轮登记补账。

## 二、当前产出情况

### 本会话产物清单
1. `project/mission/phase-03.md` **v1.8**：D126 尾句原位改判（「条目去重按字符串精确去重（与 tracker 池同构）」退役 → 「重复条目 → 启动失败并报错（FR-02-35/FR-03-11⑤）」）+ 头部 v1.8 修订注记 + 标题版本行。
2. `project/mission.md` **v1.84**：分期索引 phase-03 版本行同步 + v1.84 注记（本轮全貌）。
3. `project/features/01-persistence-config.feature`：场景 15 And 行改判（重复项拒绝启动并报错）+ Examples ③ 期望改判（启动失败，报错含重复项说明）+ 头部「期号 03 互斥裁决落注」。
4. `project/qa/01-persistence-config-qa.md`：QA-PC-15 行 ③ 期望改判（启动失败 + 配置字节不变）+ 「收 1 帧 ping」判词退役（find_node 断言归 ② 重启臂）+ 头部 v1.29 落录。
5. `project/qa/runners/suite_persistence_config.py`：docstring ③ 描述与裁决落定同步——**断言代码零改动**（runner 本按拒绝语义断言），py_compile 过。
6. `project/features/01-tui-display.feature`：场景 19 Then 行几何钉面改「24 行 + 宽度按加宽基线」过渡注记（70 列旧基线维持至 coder 落地）。
7. `project/qa/01-tui-display-qa.md`：QA-TD-19 期望列加宽裁决落录 + 过渡口径（runner _case_19 70 列断言维持至落地后同步）。
8. `project/features/06-cmd-window.feature`：场景 07 新增「帮助窗口加宽基线」判据行（「输入内容」条目值全文案 64 显示列单行完整可见）+ 头部「期号 03 加宽裁决落注」。
9. `project/qa/06-cmd-window-qa.md`：QA-CW-07 渲染口径注记改判落录（终态判据 + 过渡锚 + 同窗更长行观察登记）。
10. `packs/_common/engineering.md`（+1：同构引用核实纪律）、`packs/_common/notes/aps.md`（+1：dry-check 基线差分核对法）、`project/notes/environment.md`（追加本轮条目：bb/APS 装机、挂载形态实测、镜像复测）。
11. `project/handoff.md`：本文件。
- **产品行为零改动**：`git status` 变更全在 mission/features/qa/notes/packs 经验与规格面；ezr/src、libtorrent、ezr-demo 零触碰。

### 验证证据
| 验证项 | 结果 | 命令（可复现） |
|---|---|---|
| APS parser（3 个修订 feature） | 3/3 exit 0 | `(cd .tools/Acceptance-Pipeline-Specification && PATH=.tools/babashka:$PATH bb gherkin-parser <feature绝对路径> .work/tmp/<stem>.ir.json)` |
| dry-check 基线差分（零新增） | delta=0 ×3 | 基线 = `git show HEAD:project/features/<f>.feature` 同管线复跑；findings 数与类型分布逐字恒等：01-persistence-config 146/146（85 near-duplicate + 61 possible-synonym）、01-tui-display 215/215（80+135）、06-cmd-window 29/29（7+21+1 placeholder-variant）——全为 notes/aps.md 登记 advisory FP 本底，修订零新增 |
| runner 语法 | py_compile 过 | `python3 -m py_compile project/qa/runners/suite_persistence_config.py` |
| 编辑读回探针 | 22 处布尔探针核验（退役语料 3 处应为 gone——2 处为修订注记引述合法保留） | python 布尔探针逐文件逐锚点 |
| 产品零改动 | git 变更全在规格/qa/notes/packs 面 | `git status --short` |

### 对账口径
- 本轮为规格收口轮：产品面零改动，QA 终验轮基线（bin 1433P / crate 565P / 集成 2505P / 23 套件 304P/0F/4S / CRAP 181 / CPD 468）不因本轮失效——规格改判与产品实现、runner 断言三方本就一致（互斥仅在规格文档层），无行为面变更、无重跑需求。
- PC-15 裁决后规格 ↔ 实现 ↔ runner 三方对齐归零；CW-07 加宽实现落地（coder 轮）前，runner _case_19（70 列）与 CW-07 可见段锚按过渡口径维持现状有效。

### 待办与待批（未决项）
- **无 blocked、无产品缺陷待修**。沿袭与新增待办：
  1. **CW-07 加宽实现轮（归下一 coder 轮，规格已锁定）**：`src/ui/help.rs` HELP_W 70 → 按容纳「输入内容」条目值全文案（64 显示列 + 键列 + 分隔）加宽，宽度取值由实现选定；落地后同步两处 runner 判据切换（suite_tui_display _case_19 的 70 列断言 → 新宽度/全文可见；suite_cmd_window CW-07 可见段锚 → 全文锚）；help.rs 既有测试断言消息过期措辞「D59 无磁力链」机械对齐同轮搭载（QA 终验轮登记沿袭）。
  2. **同窗更长行观察项（待操作者裁决，不阻塞 coder 轮）**：帮助窗 BT 组「鼠标滚轮」条目值 110 显示列（键+值 118 列）在加宽后仍将截断——「全条目单行全文可见」是否立为新基线由操作者裁决（裁「是」则窗宽 ≥ ~122 列、80 列终端下不可用，需权衡取舍；裁「否」则现状即终态）。
  3. **runner 臂覆盖缺口专项轮（沿袭登记，由操作者决定是否立项）**：四文档 21 用例 + MB/TP 部分行（见一·遗留受限项）。
- 满载敏感点 / CRAP 噪声带 / 验收边界等沿袭登记见一·遗留受限项（均为非待办状态账）。

### 移交建议
- 下一角色 **six-pack/coder**：唯一待实现项 = CW-07 帮助窗加宽（规格终态判据与过渡口径本轮已锁定，实现后两处 runner 判据切换随轮同步）。
- 若操作者对「同窗更长行」裁「全条目全文可见」，先经 specifier 微轮修订判据行（判据变更属规格面）再交 coder 落地。
- 产品侧新 feature 迭代：specifier 新需求轮（操作者显式启动）。

By specifier.
