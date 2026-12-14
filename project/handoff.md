# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/specifier（20261214 phase-03 裁决落实轮）——phase-03 v1.1 定稿（D123① 重设计 + D125 按 lt RC_1_2 源码核证 + D130④ 透明登记）+ 规格五修订两重写 + QA 五同步；规格就绪待批，产品端实现归下一 coder 轮**
> 路径：specifier（20261210 遗留清理轮）✓ → coder ✓ → cleaner ✓ → architect ✓ → hardender ×3 ✓ → QA ×2 ✓（20261213-2 六角色链收官）→ specifier（20261214 phase-03 建档定稿，v1.0）✓ → **specifier（本轮，20261214 二轮裁决落实，v1.1）→ 待操作者裁决续启 coder**
> 会话：specifier-20261214-phase03裁决落实（上游交接 = handoff.md 历史总账；操作者 chat 裁决原文：D121②（裸 40hex 补头后预填）使用当前设计 / D125 参考 qtorrent 源代码中的实现 / D130④（reject 未请求取宽容忽略）参考 qtorrent 源代码中的实现 / D131 使用当前设计 / D123① 重设计——命令窗口输入磁力链确认后关闭命令窗口弹出「获取元数据」窗口（可关闭，关闭后终止本次下载任务的创建），获取到元数据后弹出「添加 bt 下载任务窗口」（获取元数据没有创建下载任务，也不会有「下载中」状态），后面流程和界面同现有的 bt 下载，元数据窗口也要在 ezr-demo 中加一下）
> 环境：stable 1.100.1（rustup 1.29.3 TUNA 装机沿袭）；APS 工具链 .tools/Acceptance-Pipeline-Specification + bb v1.13.231（.tools/bb-bin）就位（调用约定：cd 工具仓库 + 绝对路径 + 输出写 .work/tmp）；RAG 索引 260 文件（本轮增量 12 变更）。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 MDM 移植 + BT 引擎 + TUI）。需求权威 = `mission.md`（**v1.75**）+ `mission/phase-01.md` + `phase-02.md` + **`phase-03.md`（v1.1 裁决落实定稿）** + `phase-05.md`；ezr 不做旧版本兼容（操作者钦定沿袭）。
- ezr-demo：仓内 TUI 界面演示原型（镜像参照物）。20261213 裁决「demo 永久豁免」由操作者 20261214 显式指令对指定面解除（trackers 窗口/并发 panel 旗标/帮助/docs/**获取元数据窗口**，FR-03-14④⑦），其余 demo 面豁免维持。
- 前轮链条：specifier → coder → cleaner → architect → hardender（20261209）→ QA 全绿（20261210）→ 20261210-11 遗留清理轮五连 → hardender（20261211 六文件消费面）→ hardender（20261212 mouse + 软 Gherkin 收口）→ hardender（20261212-2 收官）→ QA（20261213 终验遗留清理）→ QA（20261213-2 demo 清理裁决）→ 链收官 → specifier（20261214 phase-03 建档 v1.0）→ **specifier（本轮 v1.1 裁决落实）**。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| （历轮至 20261213-2） | phase-01/02/05 规格三层 + 产品端全量实现 + MDM 引擎移植 + 加固测试族 + demo 注释清零 | 已交付（历轮 handoff 归档） | bin 1619P + g_live 1183P + CRAP 103 + CPD 261 + e2e 286P/0F/10S + demo 107P/0F（历轮归档） |
| specifier（20261214 v1.0 建档） | phase-03 v1.0（FR-03-01–14 + D120–D133）+ mission.md v1.74 + features 五新建八修订 + qa 五新建七同步 + notes 实例二 | 已交付（上轮 handoff 归档 + tarball） | APS 13/13 退出码 0；qBt trackerlistmodel.cpp + BEP 原文核证 |
| **specifier（本轮，20261214 v1.1 裁决落实）** | **`mission/phase-03.md` v1.1**（v1.1 头注 + FR-03-01/02/03 重写 + FR-03-04②④⑤⑥⑦⑧/08②/14④ 修订 + 验收 1 重写 + D122/D123/D124/D125 重写 + D121⑥/D121②/D130④/D131 注记 + **D134 新增**）+ **mission.md v1.75**（标题版本 + v1.75 注记 + 分期索引 phase-03 行）+ **features/17-magnet-task 七场景重构**（01 分流臂 → 元数据窗口 / 02 获取元数据窗口 / 03 BT 对话框磁力确认 / 04 会话端到端 / 05 进度与无 peer 稳态 / 06 持久化与全交互做种联动 / 07 ezr-demo 演示臂新建）+ **features/06/07/14/16 修订**（06 修订注重写 + 描述元数据窗口去向 / 07 场景 07 重写为磁力确认对话框 + 头注 / 14 头注参数族 α=5 短超时 1s 主超时 15s bootstrap×1 + 场景 02 超时行 + 场景 03 α 行 / 16 头注 + 场景 04 reject 行注记）+ **qa 五同步**（17-magnet-task-qa 重写 QA-MG-01–07 / 14-dht-qa 头注 + QA-DH-02 超时判据 / 06-cmd-window-qa 头注 + QA-CW-02 注 / 07-add-bt-qa 复活注 + QA-AB-07 / 16-bep10-fast-qa 头注 + QA-EF-04⑤） | 已交付 | APS parser+dry 本轮触碰 5 份 **5/5 退出码 0**（findings = possible-synonym/near-duplicate/placeholder-variant 建议类，与既有语料同水平）；**lt RC_1_2 五文件源码核证**（锚点见 phase-03.md D125 依据列）；产品面 git 零改动 |

### 遗留受限项（当前有效）
- **沿袭登记（非待办、非本轮域）**：ezr-proxy handle_socks5 写误臂 4 行（cov 地板 0.962）；QA-BE 族 7 项 S（沿袭登记）；QA-01-01 偶发时序 flake（协议在案）；`resume_download_shows_active_blocks_and_four_states` 插桩负载 flake；`mutation::mut_norange_first_range_200_answer_emits_toast_then_fallback_completes` 负载假红（hardender 域沿袭）。
- **本轮新增登记（待批项，见下）**：①D125⑥ announce 周期 10 分钟——lt torrent.cpp DHT announce 周期源码级核证未完成（本轮 web 取证配额耗尽，torrent.cpp 全文超出抓取通道截断上限），维持既有口径（BEP 5 生态通行节拍）登记**可回退待补证**；②D130④ reject 未请求 = 忽略 + 警告——lt peer_connection.cpp 源码级核证同因未完成，宽容裁定维持登记**可回退待补证**（BEP 6 原文 SHOULD close 口径不变）；上述两项非歧义（行为口径已定且可验收），仅核证依据待补，coder 可按现行口径实现、下轮 specifier 可 web 补证后裁决翻转（规格注记级改动）。
- 本轮无 blocked 事项；两项待补证已在答复操作者 CHAT 中详细说明。

### 实现定义值登记（累计覆盖为最新全量）
- **D44–D119 沿袭全部有效**；**D120–D133 v1.0 登记**（本轮 D121②⑥/D122/D123/D124/D125/D130④/D131 修订或重写）；**D134 本轮新增**（磁力元数据窗口与确认链微口径：会话判重/模态/种子行只读/无超时/会话四源参与/就绪焦点流/toast 统一/64×9 几何）。全部见 phase-03.md v1.1 §3 全表。

## 二、当前产出情况

### 本会话产物清单
1. **mission/phase-03.md v1.1 裁决落实定稿**（本轮主体产物）：头注补 v1.1 裁决落实注记（四项裁决逐条落实 + 两项待补证透明登记）；FR-03-01 重写（magnet 臂/裸 40hex 臂去向 = 「获取元数据」窗口、判重扩会话域）；FR-03-02 重写为「磁力确认对话框（元数据就绪后）」（种子行只读/真实文件树/确认链照常/toast 统一 .torrent 口径/取消丢弃/手输磁力 toast 臂——原文件树占位/磁力豁免/btih 失败 toast 臂退役）；FR-03-03 重写为「磁力元数据获取会话与任务端到端」（会话非注册表任务/四源会话级/就绪转对话框焦点流/确认建任务即就绪态/无超时持续重试/会话终止面不持久化——原任务内元数据阶段全链退役）；FR-03-04 ②④⑤⑥⑦⑧ 按核证更新（bootstrap 仅启动一次/路由表维护 tick 5s + 自刷新 10 分钟/短超时 1s 主超时 15s 不重发/α=5/announce 10 分钟待补证/限频 5 pkt/s 封禁 300s + 出站 8 KB/s）；FR-03-08② 会话参与 LSD 宣告；FR-03-14④ 获取元数据窗口 demo 同构 + ⑦豁免解除面扩元数据窗口；验收期望 1 重写（新链路）。
2. **D 表 v1.1**：D122/D123/D124/D125 全量重写（确认对话框参数/元数据窗口显示与会话不建任务/持久化=会话不落盘+任务 .torrent 同构/DHT 引擎参数 lt RC_1_2 逐项核证含锚点）；D121②（补头预填面更新 + 二轮维持）⑥（会话域判重）、D130④（宽容维持 + 待补证）、D131（二轮维持）行内注记；**D134 新增**（磁力元数据窗口与确认链微口径八条）；§3 表头扩 D120–D134。
3. **mission.md v1.75**：标题版本号 + v1.75 裁决落实注记（裁决原文收录 + 落实要点 + 规格面清单）+ §6 分期索引 phase-03 行改 v1.1 主题行。
4. **features/17-magnet-task 七场景重构**：场景 01 分流臂（magnet/裸 40hex → 元数据窗口 + 会话判重）；场景 02 获取元数据窗口（64×9 模态/种子行只读 wrap/状态行/进度条/提示行/[ 取消 ]/三通道关闭终止/会话无痕/就绪焦点流）；场景 03 BT 对话框磁力确认（种子行只读/真实树全选/tr 预填/确认 toast .torrent 口径/仅添加无元数据臂/取消丢弃/判重）；场景 04 会话端到端（四源 + 会话连接不进 panel 计数/ut_metadata 分片/SHA-1/reject/坏 data）；场景 05 进度与无 peer 稳态（未发现 peer 持续重试中/无超时/关闭唯一退出）；场景 06 持久化与全交互做种联动（会话不持久化/任务恢复不重拉/注册表 magnet+btih+info b64/三态全交互/做种侧）；场景 07 ezr-demo 演示臂新建（FR-03-14④）；头注释块与 Feature 描述全量更新。
5. **features/06-cmd-window 修订注 + 描述**：磁力臂去向改元数据窗口（原「BT 对话框预填原文」形态退役注记）、判重会话域注记；场景 02/07/08 正文判据不变（帮助文案与错误臂口径未变）。
6. **features/07-add-bt 头注 + 场景 07 重写**：磁力确认对话框（元数据就绪后）——种子行只读/真实树/确认 toast 统一/取消臂/判重；场景清单行同步；Examples 保留双样例（含 tr= 编码形态）。
7. **features/14-dht 头注参数族 + 场景修订**：α=5/短超时 1s + 主超时 15s 不重发/bootstrap×1/限频与出站参数/token 轮换/自刷新 10 分钟注记（v1.1 退役口径声明）；场景 02 超时 Examples 行改判、场景 03 α 行改判。
8. **features/16-bep10-fast 头注 + 场景 04 行注记**：reject 未请求宽容裁定维持 + lt 补证 pending 登记。
9. **qa 五份同步**：17-magnet-task-qa 重写（QA-MG-01–07 新用例面 + 环境前置会话无痕/窗口显示面对账口径 + QA-AB-07 合并口径 QA-MG-02/03）；14-dht-qa（头注行为口径 v1.1 + QA-DH-02 超时判据单事务单帧）；06-cmd-window-qa（头注 v1.1 重定向注 + QA-CW-02 注）；07-add-bt-qa（复活注 v1.1 + QA-AB-07 行改 QA-MG-02/03 承接）；16-bep10-fast-qa（头注 + 行为口径 + QA-EF-04⑤ 注记）。
10. **未改动**：产品源码 project/ezr/**、ezr-demo/**、qa/runners/** 零改动（git 核证）；15-pex-lsd/18-trackers-discovery/01-config-template/01-persistence-config/09/04/01-tui-display/11 等其余规格零改动（磁力会话对其判据面无触碰——LSD 会话参与已由 FR-03-08② phase-03 层承载，15-pex-lsd.feature 场景正文无「元数据阶段」措辞）。

### 验证证据
| 验证项 | 结果 | 命令（cwd = swarm 根，可复现） |
|---|---|---|
| APS 解析 + dry 校验 | 本轮触碰 5 份 **5/5 退出码 0**（findings 全建议类：17=20/06=29/07=95/14=16/16=24，possible-synonym/near-duplicate/placeholder-variant 与既有语料同水平——07-add-bt 95 与上轮 38/71 同类） | `(cd .tools/Acceptance-Pipeline-Specification && PATH=$W/.tools/bb-bin:$PATH bb gherkin-parser $W/project/features/<f>.feature $W/.work/tmp/<f>.json && bb gherkin-ir-dry-checker $W/.work/tmp/<f>.json $W/.work/tmp/<f>-dry.json)` ×5 |
| lt 源码核证锚点 | RC_1_2 五文件 web 抓取取证：dht_settings.hpp（search_branching=5/max_fail_count=20/block_ratelimit=5/block_timeout=5*60/upload_rate_limit=8000/service_port=0/enforce_node_id=false/sample_infohashes_interval=21600）、rpc_manager.cpp（short_timeout=1/timeout=15/不重发/tick 调度）、traversal_algorithm.cpp（branch_factor=setting、短超时放开槽位）、node.cpp（bucket literal 8/自刷新 minutes(10)）、dht_tracker.cpp（tick seconds(5)/key_refresh minutes(5)/bootstrap start()×1） | raw.githubusercontent.com/arvidn/libtorrent/RC_1_2/... （锚点逐条登记 phase-03.md D125 依据列） |
| 工作区边界 | `git status --short` 修改/新增 = 30 文件（两轮 specifier 累计，本轮触碰 06/07/14/16/17 + qa 17/06/07/14/16 + mission.md + mission/phase-03.md + handoff）；**project/ezr、ezr-demo、qa/runners 零改动（rg 过滤 = 0 行）** | `git status --short` |
| RAG 索引 | 增量刷新 260 文件（12 变更 27 新分块） | `bin/rag/rag index project` |

### 对账口径
- **变更面**：本轮 = 规格/需求文档层 12 文件（phase-03.md、mission.md、features×5、qa×5、handoff）；产品面零字节改动（specifier 角色职责边界）。
- **帮助行数链**：82 → 86（v1.0 轮）本轮不变（元数据窗口不进帮助组——模态浮层族与错误窗口同待遇，D134 无帮助条款）；模板键数 41 不变；错误窗口 D56 消息臂四臂不变。
- **窗口几何族**：错误窗口 66×7 / 元数据窗口 **64×9**（本轮新增）/ 添加对话框 78×29——浮层族并列登记 D134⑧。
- **场景/用例数链**：17-magnet-task 6 场景 → **7**（07 demo 臂新建补齐 FR-03-14⑥ 上轮登记位）；QA-MG 6 用例 → **7**。
- **退役清单（v1.0 → v1.1，ezr 不做旧版本兼容零保留）**：文件树占位行 `（元数据待获取——确认后自动获取）`、「至少选一」磁力豁免、`✓ 任务已添加: <显示名>` toast、`⚠ 无效的磁力链` 对话框 toast 臂、仅添加「空格后开始元数据获取」臂、任务明细行 `元数据 k/n` 项、元数据「下载中」徽标复用、D124 dn 独立字段、D125 α=3/5s×2 重发/桶刷新 15 分钟/引导 60s 重试。

### 待办与待批（未决项）
- **phase-03 v1.1 规格整体就绪待批**（本角色法定闸门）：无异议即按现行口径交 coder 实现。可回退项提示（全部规格注记级）：①D125⑥ announce 10 分钟（lt torrent.cpp 核证待补——web 配额耗尽）；②D130④ reject 未请求宽容裁定（lt peer_connection.cpp 核证待补——同因）；③D125③ extended_routing_table 首桶扩容不采纳（内部容量策略裁定）；④D125⑪ 30s 重查轮/⑫BEP 51 采样 15 分钟（ezr 自定义项）；⑤D134 元数据窗口微口径八条（64×9 几何/模态/种子行只读/会话判重/无超时等——操作者可对任一条回退）。
- **产品端实现与 ezr-demo 同构落地归下一 coder 轮**（规格 v1.1 已齐备；coder 依 features/17 v1.1 七场景 + 06/07/14/16 修订面开工）；新 fixture（mini_dht_node/mini_pex_peer/mini_lsd_member/mini_ext_peer）实现归 QA 轮（行为规格登记于各 QA 套件环境前置；mini_dht_node 需含超时静默模式对账「单事务单帧」）。
- 无 blocked；上节两项待补证非实现阻塞（行为口径已定）。

### 移交建议
- 下一步运行 **six-pack/coder**（以本 handoff 为上游交接内容）：phase-03 全量实现——规格依据 = `mission/phase-03.md` v1.1 + features/17（七场景）+ 06/07/14/16 修订面 + 18-trackers-discovery/15-pex-lsd/01-config-template/01-persistence-config（v1.0 轮产出未变面）；建议实现顺序 = FR-03-01/02（命令窗口磁力臂 + 元数据窗口 UI 层）→ FR-03-09（BEP 10 框架）→ FR-03-03（元数据会话端到端）→ FR-03-04/05/06（DHT 族，D125 按 lt 参数）→ FR-03-07/08（PeX/LSD）→ FR-03-10（Fast）→ FR-03-11/12/13（config/窗口/旗标）→ FR-03-14（demo 同构含元数据窗口演示臂）；ezr 不做旧版本兼容。
- coder 完成后按链流转：cleaner → architect → hardender → QA（QA 需先实现四个新 fixture，行为规格在各 QA 套件环境前置；QA-MG-05 30s 重试轮与 QA-DH-02 单事务单帧需 fixture 计时对账能力）。
- 下轮 specifier（可选）：web 取证配额恢复后补证 D125⑥（lt torrent.cpp dht_announce 周期）与 D130④（lt peer_connection.cpp incoming_reject 行为），按核证结果维持或翻转（翻转成本 = 规格/feature/qa 注记级）。
- 环境重建口径沿 handoff 头部；APS 调用约定（cd 工具仓库 + 绝对路径 + 输出 .work/tmp）已验证。

By specifier.
