# QA 套件 · 18-trackers-discovery trackers 窗口发现三行与旗标扩充（期号 03，v1.0 新建）
> **落地注（XH 显示面改判收口轮 specifier 20261229——上游 = 20261228-QA 终验轮 handoff 遗留受限项「QA-DW-03-XH 显示载体待决」+ 操作者 chat 裁决「参考 qtorrent 5.x 的源码的策略来设计」）**：XH 双源旗标显示面裁决改判 = **来源集实时累加**（20261222-4 拨号定格口径退役，FR-03-13② v1.11 改判）——qBt 5.3.1 源码核证：peerinfo.cpp determineFlags() 对 H/X/L 逐位独立判定连写（fromDHT/fromPeX/fromLSD = m_nativeInfo.source 位测试）+ lt RC_2_0 peer_list.cpp L933/962/1089 候选条目 source 全生命周期持续累加 + peer_connection.cpp get_peer_info() `p.source = pi->source` 取条目当前累加集（v1.9⑤「lt 连接期定格」为误锚，就此更正）；实现面印证 = ut_pex 接收侧对已连接 peer `st.sources.merge(PEX)`（libtorrent engine/mod.rs L1494）。连接后新并入来源（ut_pex 报文对已连接 peer）下一刷新帧回写旗标与三行计数；XH 连写经「eye peer 经 ut_pex 报告已连接的 DHT 来源 seed」**确定性构造**——QA-DW-03-XH S（载体时序不可确定性构造）就此收口转 P，runner 臂同步改断言（套件收账 3P/0F/0S——runner 注册 DW-01/02/03 三用例，DW-04 demo 臂沿豁免；实跑 20261229 P=3 F=0 S=0 日志 interim/specifier-20261229/logs/）。实现欠账登记（非本套件判据面）：DHT/LSD 报文对已连接 peer 的连接来源并入未实现（仅候选面并入），qBt 语义下应同 PEX 路径并入——对齐归下一 coder 轮。

> **落地注（specifier 判据修订与受限口径裁决轮 20261222-4，six-pack/specifier 操作者钦定「自行决策」）**：XH 双源旗标连写显示面裁决落定 = **拨号定格**——连接旗标 = 拨号时候选来源集快照，连接后新并入候选的来源仅计入候选来源集与 trackers 来源行计数、不改写已定格旗标（XH 连写仅在拨号时候选已合并多源时出现；lt peer_info from_dht/from_pex/from_lsd 连接期定格同源锚）；QA-DW-03 判据行对账口径同步（三行计数按候选来源集、旗标列按拨号定格来源集）。DW-03 XH 臂 S 性质由「显示载体裁决待批」收窄为「载体时序不可确定性构造」（PEX 即时补拨 vs DHT 30s 重试轮），判据口径已定格，S 沿登记。
> **落地注（S 账长期项专项轮 20261222 二轮，six-pack/coder 操作者钦定执行）**：DW-03-LSD 臂升级 P（多播可达 + 产品 lsd.rs 接口面修正承载——BT-MSG 多播宣告 → 候选入池旗标 L + [LSD] 行计数 ≥1 实测）；XH 双源旗标连写显示面 S 沿袭（操作者裁决归 specifier，runner 按现行旗标定格口径承载）。套件收账 3P/0F/1S。
> **落地注（runner 臂专项轮 20261222，six-pack/coder 操作者钦定执行）**：QA-DW-01–03 已落 runner 臂 （suite_trackers_discovery.py + discovery_common.py 共享助手，收账 P=1 F=0 S=2）。观察载体定案：DW-03-LSD 臂 S （多播探针不可达沿袭）；DW-03 XH 双源旗标连写显示面 S（候选源合并为单元级事实 sources.merge，连接旗标在拨号时定格——PEX 即时补拨 vs DHT 30s 重试轮时序差，显示载体裁决登记 handoff 待批）；DW-03 臂 2 载体 = 双 MiniPeer（seed=HaveAll、leech=HaveNone+HAVE(0) 部分位图，isSeed=st.has⊇covered 确定性落地）；DW-03 臂 1 载体 = 对端入连（tracker announce 静态候选拨号当期间歇失效的登记见 handoff 受限项）。

> 对应规格：`project/features/18-trackers-discovery.feature`（4 场景）+ `features/11-trackers-window.feature`
> 期号 03 注记 + `features/09-bt-engine.feature` 场景 18 期号 03 修订（旗标 X/H/L）。
> 需求依据：`project/mission/phase-03.md` FR-03-12/13/14、D132/D133（操作者 20261214 chat
> 指令①③；qBt trackerlistmodel.cpp tracker panel 源核证）。
> 行为口径：trackers 窗口列表头部 sticky 三行 `** [DHT] ** / ** [PeX] ** / ** [LSD] **`（qBt
> 同源字面：灰显 DIM、# 留空、行间无分隔线、组末一条分隔线、参与滚动显示行计数）；状态三态
> （工作中 GREEN / 停用 DIM2 / 不适用 DIM2+消息 `私有种子`）；Peers/Seeds = 经该来源发现并
> 成功连接的 leecher 数/种子数（y1/x1 族口径；多源各计 1；停用/无连接 = 0 非 —）；与并发 panel
> 旗标 X/H/L 计数逐源对账恒等；并发 panel 旗标集扩 {D,d,U,u,O,I,K,?,X,H,L}（qBt 图例序连写）；
> ezr-demo 同构（三行演示假数据 4/12、2/8、1/3 + 旗标演示 + 帮助 + docs + 守卫测试）。
> 端到端验证：按键注入 + 画面断言（sticky 行字面/颜色/列位逐格）+ fixture 来源构造
> （tracker-only/DHT/PeX/LSD/多源）+ 计数对账。
> **立项注（specifier 20261221 同窗更长行裁决轮，操作者 chat 选择题面板裁决「立项」；流程立项注，无判据改动不递增文档版本）**：本套件 QA-DW-01–03 三用例 runner 臂可执行化专项轮已立项——补独立 runner 臂（suite_trackers_discovery.py 形态）与实跑验证归操作者届时显式启动的 QA/coder 专项轮；QA-DW-04 ezr-demo 演示臂沿 20261109 demo 永久豁免裁决不在立项范围；本表用例行（操作/通过判据）仍为规格权威，可执行化观察载体设计沿 QA-PC-15 先例在专项轮内定案，验收 = runner 实跑全绿。——**立项已结案（specifier 20261229-4 同族四处回填轮）**：runner 臂已落地实跑绿（suite_trackers_discovery.py，QA-DW-01–03 三用例 3P/0F/0S——DW-04 ezr-demo 演示臂按注内定案在范围外豁免），验收判据达成，本注转历史沿革。

## 环境前置

- 伪终端驱动 + 独立 HOME + 终端 120×44；本地 BT fixture 四件套 + mini_dht_node.py（DHT 来源）
  + mini_pex_peer.py（PeX 来源）+ mini_lsd_member.py（LSD 来源，同 15-pex-lsd-qa 登记）。
- 来源构造矩阵：tracker-only 连接（纯 tracker announce 候选）/ DHT 连接（values 注入）/
  PeX 连接（added 注入）/ LSD 连接（BT-MSG 注入）/ 多源同侯 peer（同一 peer 经多通道报告）。
- 对账口径：sticky 行字面/列位逐格比对（URL 列 = `** [DHT] **` 等、状态列/Peers/Seeds/消息列
  值与颜色 DIM/GREEN/DIM2）；计数 = 并发 panel 旗标逐源计数（同一采样帧）。

## 用例

| 用例 | 场景 | 操作 | 通过判据 |
|---|---|---|---|
| QA-DW-01 | 18-trackers-discovery-01 | 3 条 tracker 任务按 t 开窗；↑↓ 滚动视口观察三行移动；12 条 tracker 任务开窗观察滚动条计数 | 三行字面/顺序固定（DHT→PeX→LSD）、灰显 DIM、# 留空、真实 tracker 序号仍 1 起；三行间无分隔线、组末与首条 tracker 行之间一条 ─；三行随列表滚动（滚动单位含三行与组末分隔线）；窗口其余形态（94×22/列结构/URL 44 列换行/滚动条/鼠标/关闭通道）与既有判据一致 |
| QA-DW-02 | 18-trackers-discovery-02 | 五组开关×私有矩阵各开窗读三行状态/消息/计数：①三开全 true private=0；②仅 use_dht=true；③全 false；④任意组合 private=1；⑤三开全 false 任务未运行 | ①三行全 `工作中`（GREEN）+ 消息空 + 实时计数；②[DHT] 工作中、[PeX]/[LSD] `停用`（DIM2）计数 0；③三行全停用计数 0；④三行全 `不适用`（DIM2）+ 消息 `私有种子` + 计数 0；⑤状态随 config（进程级）不变、计数 0 |
| QA-DW-03 | 18-trackers-discovery-03 | 四组来源构造各开窗：tracker-only ×1 / DHT ×2（1 seed 1 leech）/ PeX ×1 + DHT ×1 同 peer（ut_pex 报告已连接 seed 臂）/ LSD ×1；每臂同帧读三行计数与并发 panel 旗标 | [DHT] 行 Peers/Seeds = DHT 来源 leecher/种子连接数（isConnecting 跳过、isSeed 分流）；[PeX]/[LSD] 同构；多源同侯 peer 在所属来源行各计 1（tracker-only 不计入三行）；三行计数与旗标列同源对账恒等（连接来源集实时累加——qBt 5.x 同源口径，specifier 20261229 改判，20261222-4 拨号定格口径退役）：连接后新并入来源（ut_pex 报文对已连接 peer）下一刷新帧回写旗标与三行计数，XH 连写 = 来源集含 PEX+DHT 双位（经 ut_pex 报告已连接 DHT 来源 seed 确定性构造）；连接建立/断开计数实时刷新（无 — 占位） |
| QA-DW-04 | 18-trackers-discovery-04 | ezr-demo：打开 trackers 弹窗读三行/假数据/分隔线；并发 panel 读演示旗标；帮助读两组条目；docs 与守卫测试核对 | demo 三行同构（灰显/# 留空/行间无分隔线/组末一条分隔线）+ 假数据全 `工作中` + 计数 4/12、2/8、1/3；demo 并发 panel 演示旗标含 X/H/L 连写形态（≥1 条 `DH` 或 `XH`）；帮助【并发连接】8 条目 + 【trackers 弹窗（T）】含 sticky 条目；《设计规范》三章节同步；demo 守卫单测（三行断言 + 旗标断言）全绿 |

## 通过准则

- 全部用例结果记 P/F/S；S 内嵌环境判据（沙箱多播不可用时 LSD 来源构造臂记 S 附探测证据）。
- 对账口径：sticky 行为显示面逐格断言（字面/颜色/列位/分隔线）；计数对账取同一采样帧
  （trackers 窗口与并发 panel 同 tick 快照）；±1 tick 刷新差属正常。
- 联合回归：QA-DW-02/03 与 QA-DH-01/07（[DHT] 行状态联动）、QA-PL-04/05（[LSD]/[PeX] 行）、
  QA-BE-18（旗标判定表 X/H/L 行）、QA-TW-02/03（窗口形态既有判据含 sticky 行后整体回归）。
- ezr-demo 回归基线：demo 守卫 cargo test 全绿 + verify_trackers_popup.py 既有判据不回归
  （sticky 行为新增断言随 QA 轮补入）。
