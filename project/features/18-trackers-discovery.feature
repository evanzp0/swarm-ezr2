# 场景清单（场景名 = feature 名称 + 稳定序号）：
#   18-trackers-discovery-01 sticky 三行形态（字面 / 置顶 / 灰显 / # 留空 / 分隔线纪律 / 参与滚动）
#   18-trackers-discovery-02 sticky 状态三态与消息（工作中 / 停用 config / 不适用 private + 消息 私有种子）
#   18-trackers-discovery-03 来源连接计数（各源 x1/y1 对账 / 多源各计 1 / 停用 = 0 / 与旗标列对账恒等）
#   18-trackers-discovery-04 ezr-demo 同构（demo 三行演示假数据 / 并发 panel 旗标演示 / 帮助 / docs）
# 期号 03（phase-03）。需求依据 project/mission/phase-03.md FR-03-12/13/14、D132/D133；
# 操作者 20261214 chat 指令①（tracker 窗口显示 DHT/PeX/LSD 获取相关内容，参考 qBt tracker panel）。
# qBt 源核证锚点：trackerlistmodel.cpp —— sticky 三行 `** [DHT] **` / `** [PeX] **` / `** [LSD] **`
# 恒置顶、灰显（ForegroundRole grey）、statusDHT/statusPeX/statusLSD 三态（Disabled /
# Disabled for this torrent / Working）、Seeds/Leeches 按连接 peer fromDHT()/fromPeX()/fromLSD()
# 计数（isConnecting 跳过、isSeed 分流）、Peers 列 N/A。
# ezr 同源映射：Peers 列 = 经该来源连接的 leecher 数（y1 族口径 D78/D80）、Seeds 列 = 经该来源
# 连接的种子数（x1 族口径）；private → 状态 `不适用` + 消息 `私有种子`；config 关 → `停用`。
# ezr-demo 同构（FR-03-14）：demo trackers 弹窗三行演示假数据 + 并发 panel X/H/L 演示旗标 +
# 帮助 + docs 设计规范同步；demo 豁免裁决（20261213）由操作者本轮显式指令对指定面解除。
# v1.11 修订注（spec 同步欠账收口轮 specifier 20261229，phase-03 v1.11/FR-03-13②；操作者裁决
#   「QA-DW-03-XH：参考 qtorrent 5.x 的源码的策略来设计」）：来源旗标与三行计数 = 连接来源集
#   **实时累加**口径（20261222-4 拨号定格口径退役）——qBt 5.3.1 源码核证：peerinfo.cpp
#   determineFlags() 对 H/X/L 逐位独立判定连写（fromDHT/fromPeX/fromLSD = m_nativeInfo.source
#   位测试）+ lt RC_2_0 peer_list.cpp L933/962/1089 候选条目 source 全生命周期持续累加 +
#   peer_connection.cpp get_peer_info() 取条目当前累加集（v1.9⑤「lt 连接期定格」为误锚更正）；
#   实现面印证 = ut_pex 接收侧对已连接 peer st.sources.merge(PEX)（libtorrent engine/mod.rs
#   L1494）。XH 连写经「eye peer 经 ut_pex 报告已连接的 DHT 来源 seed」确定性构造，
#   QA-DW-03-XH 待决收口。DHT/LSD 报文对已连接 peer 的连接来源并入 = coder 对齐小项（登记）。
Feature: 18-trackers-discovery trackers 窗口发现三行与旗标扩充

  期号 03。trackers 窗口列表头部恒显示 `** [DHT] ** / ** [PeX] ** / ** [LSD] **` 三行
  （状态三态 + 来源连接计数 + 消息），呈现 DHT/PeX/LSD 三个 peer 获取通道的实时状态
  与产出；并发 panel 旗标列扩充 X/H/L；ezr-demo 镜像同构。

  Background:
    Given ezr 以干净环境启动（独立 HOME）
    And 本地 BT fixture 就绪（tracker + seeder peer + .torrent，同 09-bt-engine-qa 四件套）
    And 本地 mini DHT fixture / ut_pex 对端 / LSD 多播组成员就绪（各自可喂来源候选）
    And 终端尺寸 120×44

  Scenario: 18-trackers-discovery-01 sticky 三行形态
    Given 选中 BT 任务（tracker 池 = <n> 条）按 t 打开 trackers 窗口
    Then 列表头部三行依次为 `** [DHT] **` / `** [PeX] **` / `** [LSD] **`（qBt 同源字面，顺序固定）
    And 三行灰显（DIM 色）、# 列留空、URL 列载三行字面、状态/Peers/Seeds/消息列按各自口径载值
    And 真实 tracker 行序号仍从 1 起计数（三行不占序号）
    And 三行之间不画分隔线；第三行与第一条真实 tracker 行之间画一条 ─ 分隔线（灰显组整体性，D132③）
    And 其余明细行分隔线纪律不变（相邻 tracker 行之间画线、首条 tracker 前不画、末条后不画）
    And 三行参与滚动显示行计数（随列表滚动移动，无钉住——qBt 列表模型同构）
    And 窗口其余形态不变（94×22、列结构、URL 44 列换行、滚动条、鼠标、关闭通道）

    Examples:
      | n |
      | 3 |

  Scenario: 18-trackers-discovery-02 sticky 状态三态与消息
    Given config [bt] 开关组合 <switches> 且任务元数据 <privacy>
    When 按 t 打开 trackers 窗口
    Then 三行状态列 = <status_expect>、消息列 = <msg_expect>、Peers/Seeds 列 = <count_expect>

    Examples:
      | switches                     | privacy    | status_expect                                   | msg_expect           | count_expect                  |
      | use_dht/pex/lsd 全 true      | private=0  | 三行全 `工作中`（GREEN）                         | 空                   | 实时计数（无连接 = 0）         |
      | use_dht=true 其余 false      | private=0  | [DHT] `工作中`；[PeX]/[LSD] `停用`（DIM2）        | 空                   | [DHT] 实时计数；停用两行 = 0   |
      | 三开关全 false               | private=0  | 三行全 `停用`（DIM2）                            | 空                   | 三行全 0                       |
      | 任意组合                     | private=1  | 三行全 `不适用`（DIM2）                          | 三行全 `私有种子`     | 三行全 0（私有豁免无来源连接） |
      | 任意组合（任务未运行）        | private=0  | 按 config 组合显示（进程级不随任务状态变化）      | 空                   | 0（无连接）                    |

  Scenario: 18-trackers-discovery-03 来源连接计数
    Given 任务运行中且活跃连接含来源组合 <sources>（fixture 可构造：tracker-only / DHT / PeX / LSD / 多源同侯）
    When 按 t 打开 trackers 窗口
    Then `** [DHT] **` 行 Peers/Seeds = 经 DHT 发现并连接的 leecher 数/种子数（y1/x1 族口径，isConnecting 跳过、isSeed 分流——qBt populate 计数逻辑同款）
    And `** [PeX] **` / `** [LSD] **` 行同构计数（各按来源集合）
    And 同一连接多来源命中时在所属来源行各计 1（连接来源集合；tracker-only 连接不计入三行）
    And 连接来源集合实时累加（v1.11 改判——qBt 5.x 同源口径，拨号定格口径退役）：连接建立后该 peer 被其他来源报告（如 ut_pex 报文对已连接的 DHT 来源 peer）→ 该连接来源集并入新来源，下一刷新帧旗标与三行计数同步反映（XH 连写 = 来源集含 PEX+DHT 双位）
    And 三行计数与并发 panel 旗标列（X/H/L 旗标计数）逐源对账恒等（FR-03-12⑤/D133）
    And 计数随连接实时刷新（连接建立/断开即变，无 — 占位——停用/无连接 = 0）

    Examples:
      | sources                       |
      | tracker-only ×1               |
      | DHT ×2（1 seed 1 leech）      |
      | PeX ×1 + DHT ×1 同 peer       |
      | LSD ×1                        |

  Scenario: 18-trackers-discovery-04 ezr-demo 同构
    Given ezr-demo 以演示环境启动
    When 打开 demo trackers 弹窗（T）
    Then demo 列表头部同构三行 `** [DHT] ** / ** [PeX] ** / ** [LSD] **`（灰显、# 留空、行间无分隔线、组末一条分隔线）
    And demo 三行演示假数据（全 `工作中` + Peers/Seeds 演示计数 4/12、2/8、1/3——结构真实口径 + 演示数值，FR-03-14①）
    And demo 并发 panel BT 行演示旗标含 X/H/L 连写形态（至少一条 `DH` 或 `XH` 多源样例，FR-03-14②）
    And demo 帮助【并发连接】组标志缩写 8 条目（含 X/H/L 三条）、【trackers 弹窗（T）】组含 sticky 三行说明条目（FR-03-14③）
    And 《ezr-demo UI界面及交互设计规范》同步更新（trackers 窗口章节 + 旗标章节 + 帮助行数，FR-03-14④）
    And demo 守卫单测同步（三行断言 + 旗标断言，FR-03-14⑤）
