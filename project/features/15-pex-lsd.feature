# 场景清单（场景名 = feature 名称 + 稳定序号）：
#   15-pex-lsd-01 ut_pex 发送面（握手 m 注册 / 首条全量 ≤50 / 增量每分钟 1 条 / added.f 旗标 / dropped / added6 对称）
#   15-pex-lsd-02 ut_pex 接收面（added 解析入候选 source=PeX / added.f seed 预标 / dropped 移除 / 不含来源 peer / 宽容解析）
#   15-pex-lsd-03 PeX 旗标与私有豁免（连接标志列 X / private 任务 m 不上报 ut_pex 收发关）
#   15-pex-lsd-04 LSD 宣告与应答（BT-SEARCH 格式·节拍 / 单包 ≤5 infohash / BT-MSG 应答 / 候选 source=LSD / 60s 去重）
#   15-pex-lsd-05 use_pex/use_lsd 关闭面（握手不上报 / 零 ut_pex 流量 / 零多播流量 / sticky 行 停用）
# 期号 03（phase-03）。需求依据 project/mission/phase-03.md FR-03-07/08/11、D127/D128/D131。
# v1.2（spec 后补债收口轮 20261219，phase-03 v1.5/FR-03-07 v1.1）：ut_pex 旗标与节流口径按
# RC_2_1 ut_pex.cpp 对齐回写——added.f 改构建时计算 0x02 seed | 0x04 uTP | 0x08 holepunch
# （0x10 outgoing/0x01 encryption 不置位、0x80 = lt 内部旗标发送不编码接收强制屏蔽——原
# 「0x02/0x10 两旗标、0x01/0x04/0x08 不置」口径退役）；增量 added cap 50 → 100；转口资格/
# 洪泛环 10 条 60s/>500KB 断连/is_local 守卫/旗标联动（supports_utp → uTP 拨号、
# supports_holepunch → rendezvous）/做种态候选立即补拨。
# BEP 11 ut_pex：m.ut_pex 注册（use_pex=true）、首条全量 added ≤50（转口资格过滤）+ added.f
# 构建时旗标、增量合并每分钟至多 1 条（added cap 100）、无变化不发、dropped 对称（仅移除
# 仍未连接者）、added6/added6.f/dropped6 IPv6 对称、收方向宽容解析、不含来源 peer。
# BEP 14 LSD：多播组 239.192.152.143:6771（IPv4）+ [ff15::efc0:988f]:6771（IPv6 可用时）；
# BT-SEARCH * HTTP/1.1 宣告（Port + Infohash 40 位大写 hex，单包 ≤5 行）；任务启动即宣告
# + 每 5 分钟重宣告；BT-MSG 单播应答；同（源, infohash）60s 去重。
# private 种子（info 字典 private=1）：PeX/LSD 全豁免（不宣告不应答不收发）。
# fixture：本地 ut_pex 对端（扩展握手 + ut_pex 消息）与 LSD 多播组成员（行为规格见
# qa/15-pex-lsd-qa.md 环境前置）。
Feature: 15-pex-lsd PeX 与本地发现（BEP 11/14）

  期号 03。peer 交换（ut_pex 经 BEP 10 扩展消息）与本地服务发现（UDP 多播）：
  双向 added/dropped 交换喂候选（来源 PeX）、多播宣告与应答喂候选（来源 LSD）；
  config [bt] use_pex/use_lsd 全局开关；private 任务豁免。
  v1.2：PEX 旗标/节流/接收守卫按 RC_2_1 对齐回写（phase-03 v1.5/FR-03-07 v1.1，
  spec 后补债收口轮 20261219）。

  Background:
    Given ezr 以干净环境启动（独立 HOME）
    And 本地 BT fixture 就绪（tracker + seeder peer + .torrent，同 09-bt-engine-qa 四件套）
    And 本地 ut_pex fixture 对端与 LSD 多播组成员就绪
    And 终端尺寸 120×44

  Scenario: 15-pex-lsd-01 ut_pex 发送面
    Given config [bt] use_pex = true
    And BT 任务运行中（下载中或做种中）且活跃连接含 <conn_state>
    When fixture 对端与本端完成双向扩展握手
    Then 握手 m 字典含 ut_pex（本地 ext id，FR-03-09 注册面）
    And 双向握手完成后本端发送首条全量 ut_pex：added = 当前任务其他活跃连接紧凑列表（≤50，超出丢弃；**转口资格过滤**——出连取已验证拨号口、入连取扩展握手 p 声明的监听口，未声明者不转发）、added.f 逐 peer **构建时计算（0x02 seed | 0x04 uTP | 0x08 holepunch，v1.2）**、不含 fixture 对端自身
    And 此后连接集变化合并为增量：每分钟至多 1 条（BEP 11 批处理节拍）、added cap ≤100（v1.2）、dropped = 旧集差分、无变化不发
    And 对端断开（B 断开/淘汰/对端下线）进入下一条增量消息的 dropped（6B 紧凑）
    And IPv6 连接条目进 added6/added6.f/dropped6（对称字段，仅有 IPv6 条目时携带）
    And uTP 连接的 added.f 字节含 0x04、对端 m 声明 ut_holepunch 的连接含 0x08（旗标联动，phase-04 FR-04-01 前置）

    Examples:
      | conn_state                        |
      | 2 个其他活跃连接（1 seed 1 leech） |
      | 无其他活跃连接（首条 added 空串）  |

  Scenario: 15-pex-lsd-02 ut_pex 接收面
    Given config [bt] use_pex = true 且 BT 任务运行中
    When fixture 对端发送 ut_pex <case>
    Then 本端行为 = <expect>
    And PEX 新候选入池后立即补拨（做种态同口径，十轮 BugB qBt 外拨对齐）

    Examples:
      | case                                                                                     | expect                                                                     |
      | added = 2 个可达紧凑 peer（6B）                                                          | 2 条候选入池（来源 = PeX）、建立连接并参与下载；并发 panel 旗标含 X |
      | added.f 对应字节 0x02                                                                    | 候选预标 seed（连接后计入 x1 口径）                                         |
      | dropped = 已断开候选紧凑串                                                               | 该候选从候选池移除（不重复拨号）                                            |
      | added6 = IPv6 紧凑 peer（18B）                                                           | IPv6 候选入池（地址族 IPv6）                                               |
      | added 含本端自身地址                                                                     | 不拨号自连（候选去重）                                                      |
      | added 混入 1 条结构非法条目（长度非 6/18 倍数）                                          | 非法段忽略（宽容解析 D127④）、合法段照常入池、连接不断                      |
      | 同一 peer 既经 tracker 又经 ut_pex 报告                                                  | 单一候选（去重），连接来源集合 = {tracker, PeX}（旗标 X 与计数两行同计）     |
      | added.f 对应字节 0x04（uTP）                                                             | 候选记录 supports_utp——出站对该候选先试 uTP（phase-04 FR-04-01/D151）      |
      | added.f 对应字节 0x08（holepunch）                                                       | 候选记录 supports_holepunch——出站失败可触发 rendezvous 引入者择优           |
      | added 条目落在本地网段且对端地址非本地（is_local 守卫）                                   | 本地网段条目忽略（不拨号），非本地条目照常入池、连接不断（v1.2）            |
      | dropped 指向当前仍连接中的 peer                                                          | 候选不移除（仅移除仍未连接者，v1.2）                                        |
      | 60s 内向本端发送第 10 条 ut_pex（洪泛环）                                                 | 连接断开（too_frequent_pex 同源，v1.2）                                     |
      | 单条 ut_pex 载荷 >500KB                                                                  | 连接断开（v1.2）                                                            |

  Scenario: 15-pex-lsd-03 PeX 旗标与私有豁免
    Given 任务元数据 <privacy>
    When 任务运行并建立 PeX 来源连接
    Then 并发 panel 该连接旗标列 <flags>（qBt 图例序连写，见 09-bt-engine-18）
    And private=1 任务：扩展握手 m 字典不含 ut_pex、本端零 ut_pex 发送、对端 ut_pex 消息忽略、ut_pex 候选不入池（D127⑥）

    Examples:
      | privacy   | flags |
      | private=0 | X     |
      | private=1 | 无 X  |

  Scenario: 15-pex-lsd-04 LSD 宣告与应答
    Given config [bt] use_lsd = true 且任务状态 <state>（infohash = <infohash>）
    Then 本端向多播组 239.192.152.143:6771 发送 `BT-SEARCH * HTTP/1.1`（Host 行 + Port 行 + Infohash: <40 位大写 hex> + 空行收尾）
    And 节拍 = 任务启动立即一轮 + 每 5 分钟重宣告；任务暂停/删除后停止宣告
    And 任务数 > 5 时单包 Infohash 行 ≤5 分包轮发（D128②）
    When 多播组内 fixture 成员发送 BT-SEARCH（Infohash = <infohash>）
    Then 本端立即单播回 `BT-MSG * HTTP/1.1`（Port + Infohash）且该（源 ip:port, infohash）入任务候选池（来源 = LSD）
    And 60s 内同一来源同一 infohash 重复宣告不重复入候选（去重窗口）
    And fixture 成员回 BT-MSG 时本端解析 Port/Infohash 入候选池并建连（旗标含 L）
    When 任务元数据 private=1
    Then 不宣告、不应答、LSD 候选不入池（私有豁免）

    Examples:
      | state     | infohash                                 |
      | 下载中    | 08ada5a7a6183aae1e09d831df6748d566095a10 |
      | 做种中    | 08ada5a7a6183aae1e09d831df6748d566095a10 |

  Scenario: 15-pex-lsd-05 use_pex/use_lsd 关闭面
    Given config [bt] <key> = false（其余开关独立）
    When ezr 启动并运行 BT 任务（含磁力任务）
    Then <closed_expect>
    And trackers 窗口对应 sticky 行状态 = `停用`（见 18-trackers-discovery-02）
    And 重载 config 翻转该键 = C 类需重启语义（新进程生效，运行中不热切换，D81③）

    Examples:
      | key      | closed_expect                                                  |
      | use_pex  | 扩展握手 m 不含 ut_pex、零 ut_pex 收发、PeX 候选不入池           |
      | use_lsd  | 不加入多播组、零 BT-SEARCH/BT-MSG 流量、LSD 候选不入池           |
