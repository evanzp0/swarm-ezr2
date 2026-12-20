# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/specifier（20261220 spec 后补债收口二轮：根据 ezr 实现代码审计补欠——v2 磁力三层回补 + D127 改判补登 + 遗留定案关闭 + qa/09 真缺陷修复；mission v1.80）**
> 路径：specifier（20261217 锁值同步）✓ → coder（20261218 crate 化轮）✓ → coder（20261218 余量移植轮）✓ → coder（20261219 轮二～轮十一）✓ → specifier（20261219/20 收口一轮）✓ → **specifier（本轮，20261220 收口二轮）**
> 会话：six-pack-specifier-20261220-closeout（上游交接 = project/handoff.md 收口一轮产物 + 操作者 chat 指令「执行 six-pack/specifier 根据 ezr 的实现的代码，自行决策，回补文档，并删除过期的内容，解决遗留问题」；Inversion 受限退化沿先例——操作者指令文本即阶段 1 答案，「自行决策」= 上轮两项待批的授权裁决，行为面以实现代码与测试为锚）
> 环境：rustup 经 rsproxy 前台装齐（stable 1.100.1；DIST_SERVER 裸根 + UPDATE_ROOT /rustup 组合）；clone/release 走 gh-proxy.com 镜像；APS 工具链 .tools/ 重建（bb v1.12.197 落 .tools/bin/bb + Acceptance-Pipeline-Specification clone，配方 notes/environment.md 本轮条目）；cargo 须 PATH 注入（project/ezr/scripts/env.sh，本轮未跑产品构建）；RAG 索引 .work/rag 健康（286 文件/3031 分块，产出后增量刷新）。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 MDM 移植 + BT 引擎 + TUI）。需求权威 = `mission.md`（**v1.80**）+ `mission/phase-01.md`（v1.61，标题仍为「(v1.1)」定稿标记形态——长期形态沿袭未动）+ `phase-02.md`（**v1.30**）+ `phase-03.md`（**v1.6**，标题本轮由 v1.4 补齐）+ `phase-04.md`（v1.0 定稿 + 定案注记）+ `phase-05.md`（v1.7）；ezr 不做旧版本兼容（操作者钦定沿袭）。
- ezr-demo：仓内 TUI 界面演示原型（镜像参照物）。本轮零改动。
- 前轮链条：specifier（20261217 锁值同步）✓ → coder（20261218 crate 化轮）✓ → coder（20261218 余量移植轮）✓ → coder（轮二～轮十一：BEP-52/v2 磁力/mktorrent → hybrid 融合 → rendezvous → uTP 全链深化 → socks5 UDP/hub 透传 → v6 双栈 → BEP-47）✓ → specifier（20261219/20 收口一轮）✓ → **specifier（本轮：收口二轮审计补欠）**。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| 历轮至 20261219 第十一轮 | phase-01/02/03/05 规格三层 + 产品端全量实现 + MDM 引擎 + 加固测试族 + libtorrent crate + BEP-52 全链 + v2-only 磁力 + mktorrent + hybrid + rendezvous + uTP 全链 + PEX 对齐 + socks5 UDP/hub 透传 + v6 双栈 + BEP-47 | 已交付（历轮 handoff 归档） | crate 342P + bin 1620P + 集成 2876P（轮十一基线，含 bin；live rasterbar 互操作 0.65s PASS） |
| specifier（收口一轮，20261219/20） | mission/phase-04.md v1.0 定稿建档（FR-04-01–10 + D151–D162 + D163–D166 常量）+ mission.md v1.79 + phase-02 v1.29（FR-02-34 v1.16/FR-02-41 新增）+ phase-03 v1.5（FR-03-05/07/09 v1.1）+ features 八份修订（04/07/08/09/14/15/16/01-config-template）+ qa 六份同步 + runner suite_config_template.py 解析锚 | 已交付 | APS parser/dry-check 8/8 exit 0；上一轮 handoff 为准 |
| **specifier（本轮，20261220）** | ①**v2-only 磁力规格三层回补**（coder 轮二 20261219 落地面零记录欠账）：features/17 v1.3（17-01 分流表 +4 臂：btmh 臂/裸 64hex 落「暂不支持该类型的链接」臂/不足 64hex/前缀非 1220 + 场景 08 新增，7→8 场景）、qa/17 v1.3（QA-MG-08 新增）、phase-03 v1.6 FR-03-01 v1.1（btv2 解析/btih = sha256 截断/sha256 双对账 digest_matches 分派——magnet.rs/metasession.rs/cmd.rs 锚）；②**phase-03 v1.6**：D127 行原位改判补登（对齐 FR-03-07 v1.1——上轮注记引用「D127 v1.1」而 D 表行漏改，旧 0x10 outgoing/增量 ≤50 口径退役）+ §5 边界注记更新（phase-04 v1.0 口径；0x04/0x08 接收解析已入 FR-03-07 v1.1，不解析面收窄为 0x01 encryption 与 0x10/0x80）+ 标题 v1.4→v1.6 补齐；③**phase-02 v1.30**：FR-02-41 v1.1 补⑥热加载生效分层（任务级 = B 类快照键随任务创建烘焙；DHT/LSD 启动门与 UPnP/NAT-PMP 会话编排 = C 类重启生效——bt_dialog.rs BtSpec 快照/engine::start 锚）；④**遗留定案**（操作者「自行决策」授权）：phase-04 定案注记落盘——D151–D162 实现定义值 + D163–D166 常量 + features/01-config-template v1.69 钦定文本否决窗口全部关闭定案生效；**D153「config 全局代理键不建模」定案**；⑤**qa/09:73 ttp] 真缺陷修复**（上轮登记归 QA 轮的遗留，码点核证 [http] 完整落盘）；⑥**mission.md v1.80**（标题 v1.78→v1.80 补齐 + v1.80 注记 + 分期索引 phase-03 行更新）+ qa/17 标题（8 场景）同步 | 已交付 | 见下验证证据 |

### 遗留受限项（当前有效）
- **产品端授权模板未对齐（唯一待办，归下一 coder 轮）**：features/01-config-template v1.69 钦定文本 = 227 行/45 键/48 取值范围注释（本轮 python 解析复测核验）；产品 `AUTHORIZED_TEMPLATE`（config.rs）实测 = 211 行/44 活跃行、四键未收录、peer_connection_protocol 取值范围注释无 utp、`template_line_count_is_212` 测试锚 211。对齐动作沿用收口一轮 handoff 细则（listen_port 之后 seed_exit_rule 注释块之前插四键三行式块 + pcp 取值范围注释行改「tcp / utp / webrtc（大小写不敏感、去重，1–3 项）」+ 测试锚 211 → 227（2235/2241 行邻近断言同步复核））；对齐前 QA-CT-01 cmp 臂预期红（runner 已按 227 锚先行同步，spec 先行驱动器）。
- 沿袭未动：demo 镜像漂移两处（v1.77 登记，归 coder 轮 FR-03-14⑤ demo 面）；QA fixture 可执行化（「先试 uTP 回退 TCP」「PEX 旗标新语义」「协议列 uTP」「QA-MG-08 v2 磁力链路」等新判据接线归 QA 轮——qa/17 现无 runner 套件沿袭）；LSD 多播端到端沙箱受限；PTY verify 家族沿袭失败（不修）；引擎编排层下沉 libtorrent（需先解耦 EngineShared/sidecar/testenv）。
- 工具链：cargo 须 PATH 注入（project/ezr/scripts/env.sh）；APS 工具链 `.tools/bin/bb` + `.tools/Acceptance-Pipeline-Specification`（本轮重建，复刻配方 notes/environment.md）。
- 环境纪律沿袭（详见 notes/environment.md）：被杀任务段产物视为零、前台 ≤595s 分块；磁盘 9.9G 盘余量敏感；测试输出重定向日志后读取；bash 回显吞 `[m` 序列——文件核对用 Read/布尔断言/码点序列；rm -rf 纪律。
- 本轮无 blocked 事项。

### 实现定义值登记
- **D151–D162 实现定义值与 D163–D166 常量登记定案生效**（phase-04 §3；操作者 20261220 chat「自行决策」授权关闭否决窗口——沿 v1.68/v1.69 先例）；D153「config 全局代理键不建模」定案（如需全局代理键由操作者另开需求轮，届时 D154/D155 一并复核）。
- phase-02 既有 D44–D109、phase-03 既有 D120–D150 与 phase-05 既有 D91–D100 不变（本轮零改动；D127 行改判属注记引用与 D 表行脱节的口径补齐，非新登记）。

## 二、当前产出情况

### 本会话产物清单
1. `project/mission/phase-03.md`：v1.4 → **v1.6**（v1.6 修订注 + FR-03-01 v1.1 btmh + D127 原位改判 + §5 边界更新 + 标题补齐）。
2. `project/mission/phase-02.md`：v1.29 → **v1.30**（v1.30 注记 + FR-02-41 ⑥热加载生效分层）。
3. `project/mission/phase-04.md`：v1.0 + 定案注记（语义零变更不递增版本号）。
4. `project/features/17-magnet-task.feature`：v1.2 → **v1.3**（17-01 Examples +4 btmh 臂 + 场景 17-08 新增 + 场景清单行 + v1.3 回补注；7→8 场景稳定序号尾部追加）。
5. `project/qa/17-magnet-task-qa.md`：v1.2 → **v1.3**（QA-MG-08 新增 + v1.3 注记 + 标题 8 场景同步）。
6. `project/qa/09-bt-engine-qa.md`：QA-BE-14 行 ttp] → [http] 真缺陷修复（上轮登记遗留）。
7. `project/mission.md`：v1.78 → **v1.80**（标题补齐 + v1.80 注记 + 分期索引 phase-03 行）。
8. `project/notes/environment.md` +3 条、`notes/INDEX.md` 轮条目（rsproxy 当期复测 / ttp] 子串假阳性陷阱 / .tools 路径）。
9. `project/handoff.md`：本文件。
10. `.tools/`：bb v1.12.197 + Acceptance-Pipeline-Specification（工具缓存，不进归档包）。
11. 产品代码零改动（纯规格轮）；既有测试零删除。

### 验证证据
| 验证项 | 结果 | 命令/方法（cwd = swarm-ezr2，可复现） |
|---|---|---|
| APS parser | **PASS**（features/17：8 场景、17-08 在 IR、exit 0） | `(cd .tools/Acceptance-Pipeline-Specification && PATH=$PWD/../bin:$PATH bb gherkin-parser <abs>/project/features/17-magnet-task.feature <abs>/.work/tmp/17-magnet-task.json)` |
| APS dry-check | **PASS exit 0**（30 findings = advisory 存量口径：near-duplicate 9 + possible-synonym 21；HEAD 基线 19 对账——+11 全为 17-08 与既有场景刻意复用同语义步骤的交叉建议、HEAD 独有 0，零回归信号） | `bb gherkin-ir-dry-checker .work/tmp/17-magnet-task.json .work/tmp/17-magnet-task.dry.json`（基线 = `git show HEAD:…17…` 同法 19 条） |
| 钦定文本锚复核 | **PASS**（feature 内嵌 227 行/48 活跃行/四键在位——python 行索引解析复测；产品端 211 行/44 活跃行/四键缺 = 待办现状实测） | python3 解析 `project/features/01-config-template.feature` 注释块 + `AUTHORIZED_TEMPLATE` raw string 行数 |
| 修订读回探针 | **PASS**（六文件关键新串布尔探针全过；ttp] 真值负向前瞻复扫：features/qa/mission 仅余 5 处刻意引述，qa/09 修复后 = 0） | python3 re `(?<!\[h)ttp\]` 全库扫描 + 逐文件 `in` 探针 |
| qa/09 修复终审 | **PASS**（L73 码点 = …；[http] 调优键，91,104,116,116,112,93 完整） | python3 `print([ord(c) for c in line])` 码点序列 |
| RAG 索引 | **健康**（286 文件/3031 分块，产出后增量刷新 7 变更） | `bin/rag/rag status` |
| 产品测试 | 本轮未跑（纯规格轮零代码改动；产品基线 = 轮十一 crate 342P + bin 1620P + 集成 2876P，见上总账） | —— |

### 对账口径
- **规格三层账目迁移**：mission v1.78 → v1.80（上轮 v1.79 注记遗漏标题升版，本轮一并补齐）；phase-03 v1.4 → v1.6（同因标题补齐）；phase-02 v1.29 → v1.30；features/17 v1.2 → v1.3（场景 7→8）；qa/17 v1.2 → v1.3（QA-MG 7→8）；qa/09 行内真缺陷修复（版本号不递增——单字符级修复，QA-BE 行集与判据面零变化）。
- **行为面 = 实现代码为锚**：本轮全部条款为 coder 轮二/轮五已实现行为的规格化回写（btmh：magnet.rs parse/bare_infohash_prefill、metasession.rs digest_matches、meta.rs:69、cmd.rs 路由；四键热加载：bt_dialog.rs:253–259 BtSpec 快照、engine/mod.rs:483–489/566/587 启动门；PEX：engine/mod.rs pex_flags_of/take(50)/take(100)/hp_flagged/utp_flagged），产品端无行为变化、无测试增删——规格与实现唯一已知错位 = 授权模板 211 vs 227 行（待办见上）。
- **裸 64hex 裁决登记**：magnet.rs bare_infohash_prefill 的 64hex 分支在 UI 层不可达（cmd.rs 分流判据 is_bare_40hex 先行拦截）——规格按可观测行为锚定（裸 64hex → 暂不支持该类型的链接）；产品侧如需裸 64hex 支持归 coder 轮裁决（phase-03 v1.6 注记登记）。
- **版本链**：libtorrent v0.1.0 / ezr v0.1.0 不变；features/qa 头注版本随文件修订推进；phase-01 标题「(v1.1)」与 phase-02 标题「(v1.1，定稿)」为长期「定稿版本标记」形态沿袭未动（修订版本以注记与 mission 分期索引为准，本轮不改写历史标记）。
- **协议权威**：BEP 11 原文 + RC_2_1 ut_pex.cpp（D127 改判）+ magnet.rs/metasession.rs 本仓实现锚（btmh 解析与 digest 分派）+ BEP 10 握手构造复证（`e` 字段不上报维持）。

### 待办与待批（未决项）
- 无 blocked。**待批：无**——上轮两项待批（D153、D151–D162/v1.69 否决窗口）已随操作者本轮 chat「自行决策」授权全部定案关闭（phase-04 定案注记 + mission v1.80 注记）。
- **待办（归下一 coder 轮，唯一）**：产品端 `AUTHORIZED_TEMPLATE`（config.rs）对齐 features/01-config-template v1.69 钦定文本——[bt] 表 listen_port 之后 seed_exit_rule 注释块之前插入 super_seeding/anonymous_mode/upnp/natpmp 四键三行式块（各键：用途注释/取值范围注释/值行，值全 false）+ peer_connection_protocol 取值范围注释行改「tcp / utp / webrtc（大小写不敏感、去重，1–3 项）」+ `template_line_count_is_212` 测试锚 211 → 227（2235/2241 行邻近断言同步复核）；对齐后 QA-CT-01 逐字节 cmp 恢复绿。
- **可选建议（非待办）**：裸 64hex 命令窗口支持与否——magnet.rs helper 已具备、cmd.rs 分流判据未放行；如操作者需要「裸 64hex → 补头 btmh 预填」请随 coder 轮一并指示（当前规格按实现锚定为「暂不支持该类型的链接」臂）。

### 移交建议
- **six-pack/coder（优先建议）**：销上述唯一待办（产品模板对齐 + 测试锚 211→227；增量极小，纯模板文本 + 一个常量断言）。
- 其后 **six-pack/QA**（新判据接线：QA-MG-08 v2 磁力链路 + v2-only fixture + uTP 链路/PEX 旗标新语义/协议列三值/BEP-47 行为面/四键行为——QA-BE-25–28、QA-EF-06 与 fixture 接线；沿袭「QA fixture 可执行化」清单一并处理，qa/17 需新建 runner 套件）；或 cleaner/architect/hardender 常规加固链。

By specifier.
