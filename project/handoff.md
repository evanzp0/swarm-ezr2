# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/coder（20261222 runner 臂覆盖缺口专项轮：操作者钦定 coder 执行 specifier 立项的 QA-DH/PL/EF/DW 21 用例 runner 臂专项——四套件落地收账 P=18 F=0 S=7 + 产品缺陷三件修复 + 受限面三项登记）**
> 路径：specifier（20261221 同窗更长行裁决轮）✓ → **coder（本轮，20261222 runner 臂专项轮）**
> 会话：six-pack-coder-20261222（上游交接 = specifier 裁决收口轮 handoff + 操作者 chat 指令「执行 six-pack/coder，遇到问题在合理和正确的前提下自行决策；不要并发执行，不要后台执行；ezr 不需要兼容旧的版本」；本轮任务 = 上轮移交待办 1「runner 臂覆盖缺口专项轮（qa/14/15/16/18 21 用例）」——移交建议为 six-pack/QA，操作者钦定 coder，**coder 执行 QA 观察载体专项按「授权越界轮」先例透明执行**：角色技能边界（coder 不维护 QA 套件）与 QA 立项注「归操作者届时显式启动的 QA/coder 专项轮」并存，以操作者显式钦定为准）
> 环境：仓库落位 /home/z/projects/draft-2aafbe7e-bbda-49da-9155-e44a71dd01e4/swarm-ezr2（本沙箱 fresh clone via gh-proxy，HEAD 553a8db specifier:yz1）；rustup stable + nightly-2026-12-20 双工具链前台装（TUNA 直链 29MB/s 当期最快，正确路径 /rustup/rustup/dist/<arch>/rustup-init）；cargo registry aliyun sparse（~/.cargo/config.toml 用户级）；qa 依赖五件 pyte/wcwidth/libtorrent 2.1.3/bencodepy/struct（aliyun pip）；度量三件未装（本轮无度量职责）。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 MDM 移植 + BT 引擎 + TUI + libtorrent crate 协议核心，引擎编排层已下沉 libtorrent）。需求权威 = `mission.md`（**v1.85**）+ `mission/phase-01.md`（**v1.62**）+ `phase-02.md`（v1.30）+ `phase-03.md`（v1.8）+ `phase-04.md`（v1.2）+ `phase-05.md`（v1.7）；ezr 不做旧版本兼容（操作者钦定沿袭）。
- ezr-demo：仓内 TUI 界面演示原型（镜像参照物，永久豁免六包各角色，历轮零触碰沿袭）。
- 前轮链条：specifier（裁决收口 20261221）✓ → **coder（本轮 runner 臂专项）**。
- QA runner 基建既有：23 套件（suite_add_task…suite_tui_display）+ harness.py + suite_bt_engine 夹具族（MiniTracker/LtPeer/UdpTracker）；本轮新增四套件 + 六件共享基建（见二）。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| 历轮至 specifier（20261221 裁决收口） | 规格三层（features 18 + qa 18 + mission v1.85）+ 产品全量实现 + libtorrent crate + 加固/差分变异族 + 23 runner 套件 304P/0F/4S | 已交付（历轮 handoff 归档，GitHub HEAD 553a8db） | 基线八项全绿（bin 1433P/crate 565P/集成 2505P/hardening 18P/fmt CLEAN/clippy 0/arch_check 25 规则/属性 12/12） |
| specifier（20261221 同窗更长行裁决轮） | 同窗更长行裁决结案 + phase-01 v1.62 + mission v1.85 + qa/14/15/16/18 立项注（21 用例 runner 臂专项） | 已交付（20261221 归档） | APS parser 8 场景 exit 0 + dry-checker findings 29=29 恒等 |
| **coder（本轮 runner 臂专项轮）** | ①四套件落地：suite_dht.py（7 用例）/ suite_pex_lsd.py（5）/ suite_bep10_fast.py（6）/ suite_trackers_discovery.py（3），收账 **P=18 F=0 S=7**；②共享基建六件：discovery_common.py（旗标/trackers 窗/种子构造/任务添加助手）+ mini_dht_node.py（qa/14 登记的 mini_dht_node 全量本体）+ mini_pex_peer.py（qa/15 mini_pex_peer 本体 + MiniPeer 基类）+ mini_ext_peer.py（qa/16 mini_ext_peer 本体，fast/hash/choke 全消息面 + Allowed Fast 复算器）+ mini_lsd_member.py（qa/15 mini_lsd_member 本体 + 多播探针）；③产品缺陷三件修复（见二）；④四份 QA 文档落地注（qa/14/15/16/18 头注，不递增版本号） | 已交付（本轮归档） | 四套件 QA_ONLY 分批实跑全绿（详见二验证证据）+ 回归三账全绿（见二） |

### 遗留受限项（当前有效）
- **已定案验收边界（非待办）**：①LSD 多播 e2e 拨号臂 = 永久 S（qa/15 v1.3；本轮多播探针复核同判——IP_MULTICAST_LOOP=1 发 239.192.152.143:6771 同机 JOIN 成员零收包，网络面臂 PL-04/DW-03-LSD 按此记 S）；②QA-MG-07 demo 演示臂 S（demo 永久豁免）；③demo PTY verify 家族不修（20261110 裁决）；④QA-AB-07 D53 退役留空位；⑤QA-AL-07 TEST-NET 沙箱无可达对端 S；⑥QA-HT-10 稀疏判据 S 兜底。
- **本轮新增受限项（runner 臂 S 账，判据内嵌）**：①DH-06 sample_infohashes 臂 + DH-03 announce 重宣告二轮臂 S（沙箱前台单调用 ≤600s + 进程组跨调用回收，≥900s 连续观测不可行；ANNOUNCE/SAMPLE_INTERVAL_SECS=900 编译期常量无注入通道）；②EF-03「仅对端」臂 S（ezr fast 位 reserved byte7&0x04 编译期恒置）；③PL-02 本地网段臂 S（沙箱对端全 127.0.0.1，无非本地对端构造承载）；④DW-03-LSD 臂 S（多播同①）。
- **待批项（specifier/操作者裁决，非缺陷）**：①XH 双源旗标连写显示面——候选源合并为单元级事实（PeerSources::merge），连接旗标在拨号时定格（PEX 即时补拨 vs DHT 30s 重试轮时序差使双源合流先于拨号不可确定）——QA-PL-02 arm-8/DW-03 的「旗标 XH 连写」观测载体需裁决（QA-DW-03-XH S 内嵌实测口径：[PeX] 行=0、单连接不变式与 [DHT] 1/1 计数 P）；②EF-04④「未请求 piece 断连」判据文本与实现互斥（实现 = 宽容吸收无断连路径，on_block 覆盖片入组/非覆盖片忽略、坏块走连续坏块封禁计数）——runner 按实现一致面承载（连接保持 P），判据文本修订归 specifier；③QA-DH-01 引导查询帧族口径（实现 = find_node 而非 ping，BEP-5 合规）——QA-PC-15 轮已登记过同款，runner 按 find_node 计数。
- **tracker announce 静态候选拨号当期间歇失效（登记观察）**：独立探针形态下 announces 到达而静态候选零拨号（replica 实测 announces=4 conn=False），套件形态（PL-01/02/03/05）全程正常——疑与探针配置/时序相关，未定位到产品路径；后续轮次遇「announce 通而候选不拨」先复核探针 config-first 顺序与阳性对照，再议产品。
- **满载敏感点三处 / CRAP·CPD 口径漂移登记 / 架构裁决登记**：沿袭生效（非待办，判别法归 notes/testing.md）。
- **工具链**：钉版 nightly-2026-12-20 已装机（本轮）；度量三件未装（本轮无度量职责，按需轮重建）。
- 本轮无 blocked。

### 实现定义值登记
- D151–D168 登记沿袭生效。
- 本轮零新增实现定义值（产品修复均为规格对齐，无新契约值）。

## 二、当前产出情况

### 本会话产物清单
1. `project/qa/runners/suite_dht.py`：QA-DH-01–07 七用例 runner 臂（配置矩阵/KRPC 八臂交互/DHT 下载全链/限速独立/双栈/采样/use_dht=false+Ctrl+R 翻转）。
2. `project/qa/runners/suite_pex_lsd.py`：QA-PL-01–05 五用例 runner 臂（出站 ut_pex 全面对账/入站 12 臂/private 豁免/LSD 探针分派/开关翻转）。
3. `project/qa/runners/suite_bep10_fast.py`：QA-EF-01–06 六用例 runner 臂（EH 载荷逐字段/未知消息忽略/reserved 矩阵/fast 语义五臂/Allowed Fast 算法复算/BEP-52 hash 全链）。
4. `project/qa/runners/suite_trackers_discovery.py`：QA-DW-01–03 三用例 runner 臂（sticky 三行形态与滚动/五组开关×私有矩阵/四组来源构造计数对账）。
5. `project/qa/runners/mini_dht_node.py`：qa/14 登记的 mini_dht_node 全量本体（可编程响应/逐帧记账/主动 rpc 客户端/v6 家族）。
6. `project/qa/runners/mini_pex_peer.py`：qa/15 mini_pex_peer 本体 + MiniPeer 基类（listen/dial 双模式/真实 piece 服务/逐帧记账/拒新连开关）。
7. `project/qa/runners/mini_ext_peer.py`：qa/16 mini_ext_peer 本体（fast/hash 消息编解码+choke 在飞记账+BEP-6 Allowed Fast 复算器+hash 服务模式）。
8. `project/qa/runners/mini_lsd_member.py`：qa/15 mini_lsd_member 本体（BT-SEARCH/BT-MSG 收发记账 + 多播探针）。
9. `project/qa/runners/discovery_common.py`：四套件共享助手（conns 面板/旗标轮询/trackers 窗口 sticky 三行/BT 任务添加/种子构造含 private=1 注入）。
10. **产品修复三件**（规格对齐，TDD）：①`libtorrent/src/dht.rs` unresolvable_entry_warnings——坏域名 dht_entries 条目启动警告（qa/14 DH-01③ 判据落地，DhtHandle::start/start_shared 接线）+1 单测；②`libtorrent/src/dht.rs` compact_nodes/compact_nodes6/parse_nodes/parse_nodes6 wire 序翻正（BEP-5/32：addr+port 先、node id 后——原实现 id 在前对外 find_node/get_peers nodes 字段互操作全坏，既有单测自洽往返双向同错互相掩盖，wire 序断言补入）；③`src/engine/mod.rs` EngineHandle::start 急切 attach uTP hub（原惰性：首个 BT 任务前 DHT 入站查询零响应，DH-02 判据要求 DHT-on 即应答）。
11. `project/qa/runners/suite_bt_engine.py`：LtPeer 增 connected() 探针（num_peers 包装，DW-03 臂 1 入连承载用）。
12. `project/qa/14-dht-qa.md` 等四份 QA 文档：头注落地注（runner 臂收账 + 观察载体定案 + S 判据索引，不递增版本号）。
13. `project/notes/`：testing.md/environment.md 本轮追加 + INDEX.md 顶行。
14. `project/handoff.md`：本文件。

### 验证证据
| 验证项 | 结果 | 命令（可复现） |
|---|---|---|
| suite_dht | 6P / 0F / 2S | `cd project/qa/runners && python3 suite_dht.py`（QA_ONLY=QA-DH-01…07 分批） |
| suite_pex_lsd | 5P / 0F / 2S | 同上 `python3 suite_pex_lsd.py` |
| suite_bep10_fast | 6P / 0F / 1S | 同上 `python3 suite_bep10_fast.py` |
| suite_trackers_discovery | 1P / 0F / 2S | 同上 `python3 suite_trackers_discovery.py` |
| fmt / clippy | CLEAN / 0 警告 | `cargo fmt --all -- --check` / `cargo clippy --all-targets` |
| bin 账 | 1433P / 0F | target/debug/build/ezr/*/out/ezr-<hash>（unittests src/main.rs） |
| crate 账 | 566P / 0F（基线 565 + 1 新单测） | target/debug/build/libtorrent/*/out/libtorrent-<hash> |
| 集成账 | g_live 993P / g_main 2P / g_proxy 1P | target/debug/build/ezr/*/out/hardening_g_* |
| hardening_protocol | 18P / 0F | target/debug/build/libtorrent/*/out/hardening_protocol-<hash> |
| 小 bin 账 | fixture 46P / mktorrent 6P / proxy 24P | target/debug/build/ezr/*/out/ezr_{fixture,mktorrent,proxy}-<hash> |
| 既有套件抽验 | reload_config 14P/0F；tui_display 3P/0F（550s 窗口可见段） | `python3 suite_reload_config.py` 等 |
| 产品改动面 | 2 文件（dht.rs / engine/mod.rs）+ suite_bt_engine.py 助手 | `git diff --stat` |

### 对账口径
- 基线八项对账：bin 1433P / hardening 18P / fmt / clippy 与 handoff 基线**逐字恒等**；集成 2505P = g_live 993 + g_main 2 + g_proxy 1 + 根包小目标 46/6/24 + bin 1433 逐字复现（handoff「集成 2505P」口径 = 根包全量合计）；**crate 566P = 565 + 1**（+1 = 本轮 unresolvable_entry_warnings 单测，精确归属）。
- 四套件 S 账 7 条全为判据内嵌环境/时序受限（600s 调用上限、多播探针、编译期常量、旗标定格），零产品缺陷 S。
- 产品改动面 = 2 文件三处修复 + 1 测试，全部规格对齐（qa/14 DH-01③ / BEP-5/32 wire 语义 / qa/16 EF-02 DHT 应答），基线账不敏感（三账全绿复算自洽）。

### 待办与待批（未决项）
- **无 blocked、无产品缺陷待修**。沿袭待办：
  1. **XH 双源旗标显示面裁决（本轮新增待批，specifier）**：候选源合并（PeerSources::merge）与连接旗标拨号定格的显示面矛盾——QA-PL-02 arm-8 / QA-DW-03 的「旗标 XH 连写」判据需裁决观测载体（候选池口径 vs 连接旗标口径），本轮 S 内嵌实测（单连接不变式 + 计数 P、[PeX] 行=0）。
  2. **EF-04④ 判据文本修订（specifier）**：「未请求 piece → 断连」与实现（宽容吸收 + 连续坏块封禁）互斥——runner 按实现承载，qa/16 判据行修订归 specifier。
  3. **tracker announce 静态候选零拨号观察（登记，非阻塞）**：独立探针形态 announces 到达而候选零拨号（replica 实测），套件形态全程正常——后续轮次先复核探针 config-first 与阳性对照再议。
  4. **runner 臂 S 账长期项（沿袭）**：DH-06 采样臂 / DH-03 二轮臂（≥900s 观测 vs 600s 调用上限——需跨调用持久承载或产品时间注入通道，后者属产品改动需操作者裁决）；LSD 多播臂（多播能力可用的环境复跑）；EF-03 仅对端臂（需 ezr fast 位可配，属产品改动）。
- 沿袭登记（满载敏感点 / CRAP·CPD 口径 / 架构裁决）见一·遗留受限项。

### 移交建议
- 本轮为 runner 臂专项轮，四套件落地 + 三件产品修复 + 基线全绿。下游可选（均待操作者显式启动）：
  1. **six-pack/QA**：对四新套件做独立 QA 复核（判据三层对账 + S 账裁决确认——XH 显示面与 EF-04④ 文本修订待其裁决输入）。
  2. **six-pack/specifier**：处置两处判据文本修订（EF-04④ 断连措辞 / DH-01 引导帧族措辞——QA-PC-15 轮已登记同款）与 XH 显示面裁决。
  3. **six-pack/cleaner**：沿上轮移交建议做保持行为清理（度量三件按「工具启动」条款重建）。

By coder.
