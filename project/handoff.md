# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/specifier（20261220 spec 后补债收口三轮：唯一待办销案——授权模板对齐落地 + 过期内容清扫 + QA-PC-13 三方对账拨正；mission v1.81）**
> 路径：specifier（20261217 锁值同步）✓ → coder（20261218 crate 化轮）✓ → coder（20261218 余量移植轮）✓ → coder（20261219 轮二～轮十一）✓ → specifier（20261219/20 收口一轮）✓ → specifier（20261220 收口二轮）✓ → **specifier（本轮，20261220 收口三轮）**
> 会话：six-pack-specifier-20261220-closeout3（上游交接 = project/handoff.md 收口二轮产物 + 操作者 chat 指令「执行 six-pack/specifier 根据 ezr 的实现的代码，回补文档，并删除过期的内容，按合理性自行决策解决遗留问题」+「ezr 不需要兼容旧的版本」；Inversion 受限退化沿先例——操作者指令文本即阶段 1 答案，「按合理性自行决策解决遗留问题」= 唯一待办（授权模板 211/227 错位）的落地授权，行为面以实现代码与测试为锚）
> 环境：rustup stable 1.100.1 会话开工即在位 + nightly 1.103.0-nightly（1e69bab43 2026-12-19）经 rsproxy 前台补装（DIST_SERVER 裸根 + UPDATE_ROOT /rustup，逐个 -c）；clone/release 走 gh-proxy.com 镜像；bb v1.12.197 落 .tools/bin/bb + Acceptance-Pipeline-Specification clone（配方 notes/environment.md 沿袭，~1 分钟）；cargo 须 PATH 注入；**本轮跑产品构建与 runner**：template_ 族测试 + QA-CT 套件实跑（runner 前置 = ezr + ezr-fixture 双二进制 + pyte/wcwidth，见 notes/environment.md 本轮条目）；RAG 索引 .work/rag 284 文件/3022 分块（产出后增量刷新）。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 MDM 移植 + BT 引擎 + TUI）。需求权威 = `mission.md`（**v1.81**）+ `mission/phase-01.md`（v1.61，标题「(v1.1)」定稿标记形态沿袭）+ `phase-02.md`（v1.30）+ `phase-03.md`（v1.6）+ `phase-04.md`（v1.0 定稿 + 定案注记 + **本轮定案补记**）+ `phase-05.md`（v1.7）；ezr 不做旧版本兼容（操作者钦定沿袭）。
- ezr-demo：仓内 TUI 界面演示原型（镜像参照物）。本轮零改动。
- 前轮链条：specifier（20261217 锁值同步）✓ → coder（20261218 crate 化轮）✓ → coder（20261218 余量移植轮）✓ → coder（轮二～轮十一）✓ → specifier（20261219/20 收口一轮）✓ → specifier（20261220 收口二轮）✓ → **specifier（本轮：收口三轮）**。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| 历轮至 20261219 第十一轮 | phase-01/02/03/05 规格三层 + 产品端全量实现 + MDM 引擎 + 加固测试族 + libtorrent crate + BEP-52 全链 + v2-only 磁力 + mktorrent + hybrid + rendezvous + uTP 全链 + PEX 对齐 + socks5 UDP/hub 透传 + v6 双栈 + BEP-47 | 已交付（历轮 handoff 归档） | crate 342P + bin 1620P + 集成 2876P（轮十一基线，含 bin；live rasterbar 互操作 0.65s PASS） |
| specifier（收口一轮，20261219/20） | mission/phase-04.md v1.0 定稿建档 + mission.md v1.79 + phase-02 v1.29 + phase-03 v1.5 + features 八份修订 + qa 六份同步 + runner suite_config_template.py 解析锚 | 已交付 | APS parser/dry-check 8/8 exit 0；上上轮 handoff 为准 |
| specifier（收口二轮，20261220） | v2-only 磁力规格三层回补（features/17 v1.3 + qa/17 v1.3 + phase-03 v1.6 FR-03-01 v1.1）+ D127 行原位改判补登 + phase-02 v1.30（FR-02-41 v1.1 ⑥热加载分层）+ 遗留定案（phase-04 D151–D162/D163–D166 + v1.69 钦定文本 + D153 否决窗口关闭）+ qa/09:73 ttp] 真缺陷修复 + mission.md v1.80 | 已交付 | APS 8/8 + 修订读回探针 + 码点终审；上轮 handoff 为准 |
| **specifier（本轮，20261220 收口三轮）** | ①**授权模板对齐落地（唯一待办销案）**：产品 `AUTHORIZED_TEMPLATE`（config.rs）对齐 features/01-config-template v1.69 钦定文本——[bt] 表 listen_port 之后 seed_exit_rule 注释块之前插 super_seeding/anonymous_mode/upnp/natpmp 四键三行式块（16 行，值全 false）+ peer_connection_protocol 取值范围注释行改「tcp / utp / webrtc（大小写不敏感、去重，1–3 项）」+ config.rs 测试锚五件族（行数 211 → 227、取值范围计数 44 → 48、活跃行 44 → 48、键数组 41 → 45、template_v16 注释断言随 utp 口径更新 + template_defaults_match_contract 四键增补）；纯模板文本零行为面（解析面四键/utp 此前已接线，config.rs:546/561、728–731 锚）；沿授权越界轮先例透明登记（phase-04 定案补记 + qa/01 同步注 + mission v1.81），否决窗口开放（见待办与待批）；②**过期内容清扫**：features/01-download-engine 头段 AIR2 模型名退役口径现行化（phase-05 移植表述）；features/09-bt-engine 场景 14 bt_concurrency 缺省回退常量 20 → 64（六轮同步遗漏的行内句）；features/01-persistence-config 场景 12 默认值枚举现行化（并发默认 8 + 动态分段 min_split 默认 1 MiB，原「块大小 1 MB、并发默认 4」为退役口径）+ 场景 13 全量键数 37 → 45 键数链拨正（6+8+31；期号 03/v1.69 两轮增量补登）；qa/01-persistence-config QA-PC-13 行总账/分项/实写值三方对账拨正（41 → 45、分项 6+12+23 → 6+8+31——v1.63 口径脱节、「总账对≠分项对」失效模式再一例；min_split 判据 256 → 512 对账 runner 实写；行内 block_size_http 判据残留删除，退役键判据归 QA-PC-04 行集）；mission §3.1 AIR2 括注现行化；③mission.md v1.81（标题 + v1.81 注 + §3.1 修正）+ phase-04.md 定案补记 + qa/01 两份同步注 + notes 三文件（INDEX/testing/environment 本轮条目） | 已交付 | 见下验证证据 |

### 遗留受限项（当前有效）
- **产品端授权模板错位已销案**（上轮唯一待办，本轮闭环；见产物总账①）。沿袭未动：demo 镜像漂移两处（v1.77 登记，归 coder 轮 FR-03-14⑤ demo 面）；QA fixture 可执行化（「先试 uTP 回退 TCP」「PEX 旗标新语义」「协议列 uTP」「QA-MG-08 v2 磁力链路」等新判据接线归 QA 轮——qa/17 现无 runner 套件沿袭）；**qa/01-persistence runner _case_13 键集补齐（+8 键：发现四键 + 回补四键，含 upnp/natpmp 真值臂 toast 干扰面评估）归下一 QA 轮（本轮新登记，沿期号 03「runner 同步归下一 coder/QA 轮」先例）**；LSD 多播端到端沙箱受限；PTY verify 家族沿袭失败（不修）；引擎编排层下沉 libtorrent（需先解耦 EngineShared/sidecar/testenv）；**产品 `cargo build --bin ezr` 1 warning（nightly 1.103.0-nightly dead-code lint 漂移：pieceio.rs Zeros.dst 字段仅 derive(Debug) 展开使用——非本轮引入，本轮实锤于当期工具链；归下一 coder 轮机械对齐，沿轮九先例）**。
- 工具链：cargo 须 PATH 注入（project/ezr/scripts/env.sh 或 export PATH=$HOME/.cargo/bin:$PATH）；APS 工具链 `.tools/bin/bb` + `.tools/Acceptance-Pipeline-Specification`（本轮复刻）；runner 前置双二进制 + pyte/wcwidth（aliyun pip）。
- 环境纪律沿袭（详见 notes/environment.md）：被杀任务段产物视为零、前台 ≤595s 分块；磁盘 9.9G 盘余量敏感（本轮余 4.9G 起步，构建+runner 后未触清理线）；测试输出重定向日志后读取；bash 回显吞 `[m`/`[h` 序列——文件核对用 Read/布尔断言/码点序列，**验证探针本身也须负向前瞻口径**（本轮实测探针自踩子串陷阱一次）；rm -rf 纪律。
- 本轮无 blocked 事项。

### 实现定义值登记
- **D151–D162 实现定义值与 D163–D166 常量登记定案生效**（phase-04 §3，收口二轮定案）+ **本轮定案补记**：features/01-config-template v1.69 钦定文本（227 行/45 键/48 取值范围注释）自此为**产品端实况**（AUTHORIZED_TEMPLATE 逐字节一致）；D153「config 全局代理键不建模」定案沿袭（如需全局代理键由操作者另开需求轮，届时 D154/D155 一并复核）。
- phase-02 既有 D44–D109、phase-03 既有 D120–D150 与 phase-05 既有 D91–D100 不变（本轮零改动；features/09-bt-engine 场景 14 行内句「缺省回退代码常量 20」为六轮同步遗漏的正文行脱节，随本轮拨正为 64，非新登记）。

## 二、当前产出情况

### 本会话产物清单
1. `project/ezr/src/model/config.rs`：AUTHORIZED_TEMPLATE 四键块 + pcp 注释 utp + 测试锚五件族（template_line_count_is_212 / template_v13_active_structure / template_37_keys_three_line_form / template_defaults_match_contract / template_example_values_match_code_defaults / template_v16_range_comments_flipped_and_tracker_rows 六函数同步）——本轮唯一产品代码触点（模板字符串 + 测试断言，零行为）。
2. `project/features/01-download-engine.feature`：头段 AIR2 现行化（3 行改写；场景面零改动）。
3. `project/features/09-bt-engine.feature`：场景 14 行内常量句 20 → 64（1 行）。
4. `project/features/01-persistence-config.feature`：场景 12 默认值枚举现行化 + 场景 13 键数链拨正（2 行）。
5. `project/qa/01-persistence-config-qa.md`：收口三轮同步注 + QA-PC-13 行整行重写（总账/分项/判据值/退役键残留四项拨正）。
6. `project/qa/01-config-template-qa.md`：收口三轮同步注（产品对齐落地 + cmp 销案声明）。
7. `project/mission.md`：v1.80 → **v1.81**（标题 + v1.81 注 + §3.1 AIR2 括注现行化）。
8. `project/mission/phase-04.md`：定案补记（上轮定案注记语义零变更不重写，补记承接）。
9. `project/notes/testing.md` +3 条、`notes/environment.md` +3 条、`notes/INDEX.md` 轮条目。
10. `project/handoff.md`：本文件。
11. `.tools/`：bb v1.12.197 + Acceptance-Pipeline-Specification（工具缓存，不进归档包）。
12. 既有测试零删除；产品行为零改动（模板文本 = default_template() 输出面）。

### 验证证据
| 验证项 | 结果 | 命令/方法（cwd = swarm-ezr2，可复现） |
|---|---|---|
| 模板逐字节一致 | **PASS**（227 行逐行一致；EOF 单换行；负向前瞻 ttp] 真值 0） | python difflib 提取 feature 内嵌注释块（`  # EZR Downloader 配置模板` 起，`# seed_duration_m = 60` 止）vs config.rs raw string |
| 产品定向测试 | **PASS**（template_ 族 11 测全绿，1610 filtered） | `(cd project/ezr && PATH=$HOME/.cargo/bin:$PATH CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 cargo test --bin ezr template_)` |
| QA-CT 套件实跑 | **PASS 5P/0F**（QA-CT-01 cmp 臂恢复绿：真实二进制启动生成 config.toml 与钦定原文逐字节 cmp；4.0/9.6/1.2/1.2/1.2s） | 前置 `cargo build --bin ezr --bin ezr-fixture`（同 env）+ `pip3 install -i https://mirrors.aliyun.com/pypi/simple/ pyte wcwidth`；`(cd project/qa/runners && timeout 240 python3 suite_config_template.py)` |
| APS 双检 | **PASS**（三修订 feature parser/dry-check 6/6 exit 0；场景数守恒 17/28/15） | `(cd .tools/Acceptance-Pipeline-Specification && PATH=<swarm>/.tools/bin:$PATH bb gherkin-parser <abs>.feature <abs>.json && bb gherkin-ir-dry-checker <ir>.json <out>.dry.json)` |
| dry-check findings 对账 | **零回归**（72/136/146 vs HEAD 基线 72/136/147；-1 为删除文本消除一条 near-duplicate 建议，零新增） | `git show HEAD:…feature` 同法跑基线对比 |
| 旧锚残留清点 | **PASS**（`rg 211` 于 project/ezr src+tests、features、qa、mission、handoff 全零——余量全为历史注记刻意引述：qa/01 v1.68 注、features/01-config-template v1.68 注、runner/QA doc 版本链注等，按「历史不改写」纪律保留） | `grep -rn "211" project/…` 逐文件归类复核 |
| mission/notes 完整性 | **PASS**（v1.81 标题 + 收尾行在位；ttp] 负向前瞻 3 处全为 v1.63/v1.64 历史注记刻意引述） | python 布尔探针 + finditer 上下文复核 |
| RAG 索引 | 健康（284 文件/3022 分块，产出后增量刷新） | `bin/rag/rag status` |
| 产品全量测试 | 本轮未跑全量（改动面 = 模板字符串 + config 测试锚；template_ 族定向全绿 + runner 实跑覆盖生成路径；全量基线 = 轮十一 crate 342P + bin 1620P + 集成 2876P 沿袭） | —— |

### 对账口径
- **规格三层账目迁移**：mission v1.80 → v1.81；phase-04 定案补记（版本号不递增）；qa/01-config-template-qa 与 qa/01-persistence-config-qa 各 +1 同步注（版本号不递增，沿收口二轮定案注记先例）；features 三份为行内句/头段修订（场景面零变化，版本号不递增——修订注以行内新口径 + mission v1.81 注承载）。
- **跨角色透明登记（供否决）**：授权模板对齐由 specifier 会话落地（原归 coder 轮）——授权依据 = 操作者本轮「按合理性自行决策解决遗留问题」chat 指令（与收口二轮「遗留定案」同源授权轴）；先例 = engineering.md「授权越界轮的例外条款」+ v1.47/v1.53 等 specifier 直接落地代码面轮；登记面 = phase-04 定案补记 + qa/01 收口三轮同步注 + mission v1.81 注 + 本 handoff。**操作者否决时可整体回退**（git 可逆；回退面 = config.rs 模板块与测试锚五件族同步回 211 口径，qa/01 同步注声明作废）。
- **行为面 = 实现代码为锚**：本轮产品改动仅模板字符串（default_template() 输出面）——四键解析（config.rs:304–307/728–731）与 peer_connection_protocol 三值校验（:546/561）为轮四/收口一轮已实现事实，模板补录使其文档面与解析面对齐；QA-CT-01 cmp 臂由预期红转实测绿。
- **过期内容判定口径**：现行态描述（非历史注记）与实现脱节才清扫——01-download-engine:26（AIR2 现行态句）、09-bt-engine:323（常量 20 现行态句）、01-persistence-config:256/264（默认值枚举与键数现行态句）、QA-PC-13 行（判据现行态）、mission §3.1（范围现行态）；历史注记（v1.63/v1.68/v1.69 等版本链注）一律不改写。
- **版本链**：libtorrent v0.1.0 / ezr v0.1.0 不变；nightly 工具链当期 = 1.103.0-nightly（1e69bab43 2026-12-19，rust-toolchain.toml 浮钉自动就位）。
- **协议权威**：沿收口二轮口径不变（BEP 11 原文 + RC_2_1 + 本仓实现锚）。

### 待办与待批（未决项）
- 无 blocked。**待批：本轮跨角色落地（specifier 改产品模板文本 + 测试锚）为透明登记供否决**——操作者如不认可「由 specifier 落地模板对齐」，可指示回退（回退面见对账口径第二节），回退后该待办恢复「归下一 coder 轮」原状；认可则销案生效（与收口二轮「遗留定案」同款否决窗口机制）。
- **待办（归下一 QA 轮）**：qa/01-persistence runner `_case_13` 键集补齐（+8 键 = 发现四键 use_dht/use_pex/use_lsd/dht_entries + 回补四键 super_seeding/anonymous_mode/upnp/natpmp，合法非默认值选型需评估 upnp/natpmp 真值臂的 Toast 通报对「启动零警告」断言的干扰面）；沿袭清单（qa/17 runner 套件新建、新判据接线、demo 镜像漂移归 coder FR-03-14⑤）见遗留受限项。
- **待办（归下一 coder 轮）**：产品 `cargo build --bin ezr` 当期 nightly 1.103 dead-code lint 漂移 1 warning（pieceio.rs Zeros.dst）机械对齐（沿轮九先例，非行为面）。

### 移交建议
- **six-pack/QA（优先建议）**：销 QA 轮待办（runner _case_13 键集补齐 + qa/17 runner 套件新建 + 新判据接线），顺带核对新模板四键在 fixture 侧的可见性臂（QA-BE-28④ 模板核对臂现已有 227 行实况支撑）。
- 或 **six-pack/coder**：销 nightly lint 漂移机械对齐 + demo 镜像漂移两处（FR-03-14⑤ demo 面）。
- 其后 cleaner/architect/hardender 常规加固链。

By specifier.
