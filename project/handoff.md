# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/specifier（20261219/20 spec 后补债收口轮：根据 ezr 实现代码回补文档并删除过期内容——mission v1.79 / phase-04 v1.0 建档 / features+qa 八份修订 + runner 同步）**
> 路径：specifier（20261217 锁值同步）✓ → coder（20261218 crate 化轮）✓ → coder（20261218 余量移植轮）✓ → coder（20261219 轮二～轮十一）✓ → **specifier（本轮，20261219/20 spec 后补债收口）**
> 会话：six-pack-specifier-20261219-backfill（上游交接 = project/handoff.md 轮十一产物 + 操作者 chat 指令「执行 six-pack/specifier 根据 ezr 的实现的代码，回补文档，并删除过期的内容」「ezr 不需要兼容旧的版本」；Inversion 受限退化沿先例——操作者指令文本即阶段 1 答案，行为面以实现代码与测试为锚）
> 环境：github.com 直连不可达，clone/release 统一走 gh-proxy.com 镜像；APS 工具链本会话从零重建于 `.tools/`（bb v1.12.197 静态二进制 + Acceptance-Pipeline-Specification clone——安装位置与复刻配方见 notes/environment.md 本轮条目）；cargo 须 PATH 注入（project/ezr/scripts/env.sh，本轮未跑产品构建）；RAG 索引 .work/rag 健康并已随产出增量刷新。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 MDM 移植 + BT 引擎 + TUI）。需求权威 = `mission.md`（**v1.79**）+ `mission/phase-01.md`（v1.61）+ `phase-02.md`（**v1.29**）+ `phase-03.md`（**v1.5**）+ `phase-04.md`（**v1.0 定稿，本轮由 v0.1 计划登记稿建档**）+ `phase-05.md`（v1.7）；ezr 不做旧版本兼容（操作者钦定沿袭）。
- ezr-demo：仓内 TUI 界面演示原型（镜像参照物）。本轮零改动。
- 前轮链条：specifier（20261217 锁值同步）✓ → coder（20261218 crate 化轮）✓ → coder（20261218 余量移植轮）✓ → coder（轮二～轮十一：BEP-52/v2 磁力/mktorrent → hybrid 融合 → rendezvous → uTP 全链深化 → socks5 UDP/hub 透传 → v6 双栈 → BEP-47）✓ → **specifier（本轮：spec 后补债收口）**。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| 历轮至 20261219 第十一轮 | phase-01/02/03/05 规格三层 + 产品端全量实现 + MDM 引擎 + 加固测试族 + libtorrent crate + BEP-52 全链 + v2-only 磁力 + mktorrent + hybrid + rendezvous + uTP 全链 + PEX 对齐 + socks5 UDP/hub 透传 + v6 双栈 + BEP-47 | 已交付（历轮 handoff 归档） | crate 342P + bin 1620P + 集成 2876P（轮十一基线，含 bin；live rasterbar 互操作 0.65s PASS） |
| **specifier（本轮，20261219/20）** | **①mission/phase-04.md v0.1 → v1.0 定稿建档**（FR-04-01–10 + §3 D151–D162：uTP 协议核/SACK/RTT-RTO/MTU 棘轮/Nagle/keepalive/双基线 + socks5 UDP/hub 隧道三态/退避重连/first-wins + v6 双栈（UDP hub/DHT out_v6/BT TCP 监听）+ BEP-47 读侧/传输校验侧/树排除/建种对齐 + 申领序；**config 全局代理键裁决 = 不建模定案（D153）**）；②**mission.md v1.79**（大纲注记 + 分期索引 phase-04 行定稿）；③**phase-02 v1.29**（FR-02-34 v1.16 取值集 {tcp,utp,webrtc} 1–3 项 + **FR-02-41 新增**[bt] 四键 super_seeding/anonymous_mode/upnp/natpmp + FR-02-08 协议列三值注记）；④**phase-03 v1.5**（FR-03-07 v1.1 PEX 旗标 RC_2_1 对齐/转口资格/洪泛环/is_local/0x80 屏蔽 + FR-03-09 v1.1 m 字典 ut_holepunch + BEP 52 hash 消息族 48B + FR-03-05 v1.1 DHT 出站 gate 化）；⑤**features 八份**（04 v1.65 协议列三值；07 v1.56/08 v1.56 pad 树排除与真实字节；09 v1.66 场景 19/20 修订 + **场景 25/26/27/28 新增**；14 v1.1 场景 05 出站通道；15 v1.2 PEX 旗标新语义；16 v1.2 m 字典 + **场景 06 新增** hash 消息族；01-config-template v1.69 钦定文本 **227 行/45 键** 四键收录）；⑥**qa 六份**（04/07/08/09（QA-BE-25–28 新增）/14/15/16/01-config-template 同步）；⑦**runner suite_config_template.py 解析锚同步**（211→227、活跃 44→48、取值范围 44→48、键值 4 键增补） | 已交付 | 见下验证证据 |

### 遗留受限项（当前有效）
- **产品端授权模板未对齐（本轮 spec 先行产生，唯一新增待办）**：features/01-config-template v1.69 钦定文本（227 行/45 键/48 取值范围注释）已收录四键 + peer_connection_protocol 取值范围修订；产品 `AUTHORIZED_TEMPLATE`（config.rs）仍为 211 行旧文本、`template_line_count_is_212` 测试锚 211——对齐归下一 coder 轮；对齐前 QA-CT-01 cmp 臂预期红（runner 已先行按 227 锚同步，spec 先行驱动器）。
- 沿袭未动：demo 镜像漂移两处（v1.77 登记，归 coder 轮 FR-03-14⑤ demo 面）；QA fixture 可执行化（「先试 uTP 回退 TCP」「PEX 旗标新语义」「协议列 uTP」等新判据接线归 QA 轮）；LSD 多播端到端沙箱受限；PTY verify 家族沿袭失败（不修）；引擎编排层下沉 libtorrent（需先解耦 EngineShared/sidecar/testenv）。
- 工具链：cargo 须 PATH 注入（project/ezr/scripts/env.sh：PATH + RUSTUP_DIST_SERVER/RUSTUP_UPDATE_ROOT=rsproxy）；APS 工具链 `.tools/` 本会话重建（bb + APS 仓库，复刻配方 notes/environment.md）。
- 环境纪律沿袭（详见 notes/environment.md）：被杀任务段产物视为零、前台 ≤595s 分块；nightly target 新布局；磁盘 9.9G 盘余量敏感（本轮结束余量 ~1.6G）；venv pyte 需 aliyun pip 补装；测试输出一律重定向日志后读取；bash 回显吞 `[m` 序列——文件核对用 Read/布尔断言；rm -rf 纪律。
- 本轮无 blocked 事项。

### 实现定义值登记
- **phase-04 v1.0 §3 新增 D151–D162**（累计登记，行为面以代码与测试为锚）：D151 uTP 出站旗标门控（supports_utp ∧ 允许集，试探窗 4s = D166）/D152 uTP 简化定案（DF 未置/Nagle 无运行时开关/选择性 ack 全解码——操作者 20261219 授权定案）/D153 hub 隧道 first-wins 定案 + **config 全局代理键不建模（specifier 裁决，操作者可否决）**/D154 两旋钮不建模（= libtorrent 默认同真）/D155 send_local_ep 恒 0.0.0.0:0/D156 BND 补全与 ATYP=4 超集/D157 v6 绑定失败静默/D158 'r' readonly 零行为/D159 pad 判定超集/D160 v2 pad 叶透明/D161 pad-only 防御态/D162 optimize_alignment 分派；另 D163–D166 常量登记（hub 架构/MTU 548·1472·1010/RTO·keepalive/试探窗 4s）。
- phase-03 既有 D120–D150 与 phase-02 既有 D44–D109 不变（本轮零改动）。

## 二、当前产出情况

### 本会话产物清单
1. `project/mission/phase-04.md`：v0.1 计划登记稿 → **v1.0 定稿**（§1 总览 + §2 FR-04-01–10 + §3 D151–D162 + §4 验收口径；uTP 全链/socks5 UDP/hub 隧道/v6 双栈/BEP-47 全行为面/申领序）。
2. `project/mission.md`：v1.78 → **v1.79**（收口轮注记 + 分期索引 phase-04 行定稿）。
3. `project/mission/phase-02.md`：v1.28 → **v1.29**（FR-02-34 v1.16 + FR-02-41 新增 + FR-02-08 协议列注记）。
4. `project/mission/phase-03.md`：v1.4 → **v1.5**（FR-03-05/07/09 v1.1 回写）。
5. `project/features/`：04-ui-conns（协议列三值）、07-add-bt/08-modify-bt（pad 树排除 + 真实字节）、09-bt-engine（场景 19/20 修订 + 25–28 新增 + 清单注记）、14-dht（场景 05 出站通道）、15-pex-lsd（旗标新语义 + 接收守卫 7 臂）、16-bep10-fast（m 字典 ut_holepunch + 场景 06 hash 消息族）、01-config-template（钦定文本 v1.69 227 行 + 取值范围表 4 行 + 注记）——**过期内容删除**：0x10 outgoing 旗标、增量 cap 50、m 字典漏 ut_holepunch、协议列两值、peer_connection_protocol 两值集、PEX「0x01/0x04/0x08 不置」口径全部退役。
6. `project/qa/`：04/07/08/09（QA-BE-25–28 新增 + QA-BE-19/20 判据同步）/14/15/16/01-config-template（v1.69 注记）同步。
7. `project/qa/runners/suite_config_template.py`：解析锚/键集断言同步（227/48/48 + 4 键值行 + docstring 版本链）。
8. `project/notes/environment.md` +3 条、`notes/INDEX.md` 轮条目（gh-proxy 镜像/APS 安装配方/dry-checker 基线口径）。
9. `project/handoff.md`：本文件。
10. `.tools/`：bb v1.12.197 + Acceptance-Pipeline-Specification（工具缓存，不进归档包；复刻配方在 notes）。
11. 产品代码零改动（本轮纯规格轮）；既有测试零删除。

### 验证证据
| 验证项 | 结果 | 命令/方法（cwd = swarm-ezr2，可复现） |
|---|---|---|
| APS parser | **PASS 8/8**（04/07/08/09/14/15/16/01-config-template 全部 exit 0） | `(cd .tools/Acceptance-Pipeline-Specification && PATH=$PWD/../:$PATH bb gherkin-parser <feature> .work/tmp/<stem>.json)` |
| APS dry-check | **PASS 8/8 exit 0**（findings = near-duplicate 建议存量口径，与未编辑基线同级：01-add-task 241/13-http-turbo 59） | `bb gherkin-ir-dry-checker <ir> <out>`（输出 .work/tmp/） |
| runner 钦定文本解析 | **PASS**（227 行/48 活跃行/48 取值范围注释断言全过） | `python3 -c "import suite_config_template as m; t=m.operator_template_text()"`（qa/runners） |
| 场景稳定序号 | **PASS**：既有场景 01–24 编号零重排（07-05/08-02 为行内增判据）；新增 = 09-25/26/27/28、16-06 尾部追加 | 逐文件 diff 核对 |
| RAG 索引 | **健康**（284 文件/3019 分块，产出后增量刷新 23 变更） | `bin/rag/rag status` |
| 产品测试 | 本轮未跑（纯规格轮零代码改动；产品基线 = 轮十一 crate 342P + bin 1620P + 集成 2876P，见上总账） | —— |

### 对账口径
- **规格三层账目迁移**：mission 大纲 v1.78 → v1.79；phase-04 由登记稿转定稿（FR 0 → 10 条、D 0 → 16 条含 D163–D166 常量）；phase-02 新增 FR-02-41、修订 FR-02-34/08；phase-03 修订 FR-03-05/07/09；features 8 份修订 + 新场景 5 个（09-25/26/27/28、16-06）；qa 8 份同步 + 新用例 4 个（QA-BE-25–28）+ QA-EF-06；runner 解析锚随钦定文本同步（211→227/44→48/键值 +4）。
- **行为面 = 实现代码为锚**：本轮全部条款为 coder 轮五～轮十一已实现行为的规格化回写（操作者「代码先行，spec 后补」授权轴收口），产品端无行为变化、无测试增删——规格与实现唯一已知错位 = 授权模板 211 vs 227 行（待办见上）。
- **版本链**：libtorrent v0.1.0 / ezr v0.1.0 不变；features/qa 头注版本随文件修订推进。
- **协议权威**：BEP 29 原文 + RC_2_1 utp_stream.hpp/udp_socket.cpp（扩展 id/透传策略/退避公式）+ BEP 47 原文 + RC_2_1 torrent_info.cpp L339-349/create_torrent.cpp canonicalize + BEP 52 线宽以 rasterbar 2.1.3 真实对端核证（48B 头）+ qBt torrentcreator.cpp（optimize_alignment 锚）。

### 待办与待批（未决项）
- 无 blocked。**待办（归下一 coder 轮，唯一）**：产品端 `AUTHORIZED_TEMPLATE`（config.rs）对齐 features/01-config-template v1.69 钦定文本——[bt] 表 listen_port 之后 seed_exit_rule 注释块之前插入 super_seeding/anonymous_mode/upnp/natpmp 四键三行式块（各键：用途注释/取值范围注释/值行，值全 false）+ peer_connection_protocol 取值范围注释行改「tcp / utp / webrtc（大小写不敏感、去重，1–3 项）」+ `template_line_count_is_212` 测试锚 211 → 227（2235/2241 行邻近断言同步复核）；对齐后 QA-CT-01 逐字节 cmp 恢复绿。
- **待批（两项，CHAT 已详述）**：①**D153 config 全局代理键不建模定案**——hub socks5 隧道维持「进程级单例 first-wins（首个带 socks5 代理的 BT 出站建隧道，后续任务共享）」，不新增 config 全局代理键（libtorrent 为 session 级全局代理而 ezr 为任务级命名代理，改建模需新键面 + 模板修订，超出本轮「回补文档」授权；如需全局代理键请操作者另开需求轮，届时 hub 两旋钮/send_local_ep 一并复核）；②**phase-04 §3 D151–D162 实现定义值与 v1.69 模板钦定文本否决窗口**——本轮均为回补建档，操作者合成确认后定案生效（沿 v1.68 先例）。

### 移交建议
- **six-pack/coder（优先建议）**：销上述唯一待办（产品模板对齐 + 测试锚 211→227；增量极小，纯模板文本 + 一个常量断言）。
- 其后 **six-pack/QA**（新判据接线：uTP 链路/PEX 旗标新语义/协议列三值/BEP-47 行为面/四键行为——QA-BE-25–28、QA-EF-06 与 fixture 接线；沿袭「QA fixture 可执行化」清单一并处理）；或 cleaner/architect/hardender 常规加固链。

By specifier.
