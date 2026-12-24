# 场景清单（场景名 = feature 名称 + 稳定序号）：
#   14-dht-01 DHT 启动与引导（use_dht 默认 true / dht_entries 引导查询 find_node / 路由表建立 / 域名解析失败跳过警告 / 空数组仅监听）
# v1.3 修订（specifier 遗留收口轮 20261224，phase-03 v1.10）：场景 01 引导查询措辞修订——
# 「引导 ping」退役改「引导查询 find_node（y=q q=find_node a.target=本端 node id）」：
# 实现 dht.rs bootstrap() = KrpcQuery::FindNode(self_id)、lt 2.1.3 node::bootstrap 同构
# （target = m_id，node.cpp L200 区）、BEP-5 合规（bootstrap = find_node；ping 仅响应保活面）、
# runner 观察载体 20261222 专项轮已按 find_node 帧族定案收账——规格面措辞随实现修订，
# 判据语义零变更（帧族计数口径不变），产品代码零改动。
#   14-dht-02 KRPC 协议面（四查询字段 / 响应 nodes·token·values / 未知查询 204 / 超时重发 5s×2 / 载荷上限 64 KiB）
#   14-dht-03 get_peers 迭代查找与任务 peers 获取（values 紧凑解析入候选 source=DHT / announce_peer token·implied_port / 周期 re-announce / 任务停止停宣告）
#   14-dht-04 DHT 流量与任务限速分离（DHT UDP 不计任务级/全局限速）
#   14-dht-05 BEP 32 IPv6 DHT（双栈绑定 / nodes6·values6 解析 / 单栈静默省略）
#   14-dht-06 BEP 51 sample_infohashes（全局采样 15 分钟 / 样本仅入节点表不自动建任务 / interval 让步）
#   14-dht-07 use_dht=false 关闭面（零 KRPC 流量 / trackers 窗口 [DHT] 行 停用）
# 期号 03（phase-03，v1.10；本文件 v1.3 引导查询措辞修订）。需求依据 project/mission/phase-03.md FR-03-04/05/06/11、D125/D126/D131。
# BEP 5 DHT 协议（UDP 同端口监听 listen_port、KRPC bencode、路由表 K=8 桶（维护 tick 5s + 表自刷新 10 分钟）、
# 迭代查找 α=5、查询短超时 1s + 主超时 15s 不重发、announce_peer 周期 15 分钟（v1.2 补证修订：lt RC_1_2 settings_pack.cpp SET(dht_announce_interval, 15 * 60) + libtorrent.org settings 参考 900s 默认——原「每 10 分钟」口径退役）、
# 引导仅启动一次不周期重试、max_fail_count=20 剔除、限频 5 pkt/s 封禁 300s、响应出站 8 KB/s、
# token 密钥 5 分钟轮换、UDP 载荷上限 64 KiB、DHT 流量不计限速、node id 会话级稳定）
# —— v1.1 按 qBt/libtorrent RC_1_2 源码核证（锚点见 phase-03.md D125 依据列；原 α=3/5s×2 重发/
# 桶刷新 15 分钟/引导 60s 重试口径随操作者二轮裁决退役）。
# BEP 32：IPv4+IPv6 双栈 UDP，nodes6/values6 对称解析，单栈环境静默省略。
# v1.1（spec 后补债收口轮 20261219，phase-03 v1.5/FR-03-05 v1.1；实现事实为锚）：DHT 出站
# 统一经共享 UDP gate（UtpGate/UdpOut Direct|Relay）——v6 socket IPV6_V6ONLY 显式置位与
# v4 同端口共存；出站与 uTP 共享同一隧道决策点（None 直发/Pending 丢弃/Active socks5 帧化，
# phase-04 FR-04-04/05）；shared 模式 v6 自绑死绑缺陷修复（v6 出站此前静默全弃）。
# BEP 51：sample_infohashes 全局采样每 15 分钟，样本仅并入节点表（不自动建任务），interval 让步。
# fixture：本地 mini DHT 节点（UDP KRPC 响应器，行为规格见 qa/14-dht-qa.md 环境前置）。
Feature: 14-dht DHT 网络发现（BEP 5/32/51）

  期号 03。ezr 进程级 DHT 模块：UDP 复用 listen_port 监听、按 [bt] dht_entries 引导、
  路由表维护、任务级 get_peers 迭代查找喂候选（来源 DHT）与 announce_peer 宣告；
  IPv6 对称（BEP 32）；sample_infohashes 采样（BEP 51）；use_dht=false 全停。

  Background:
    Given ezr 以干净环境启动（独立 HOME，无历史注册表与配置文件）
    And 本地 mini DHT fixture 节点已就绪（UDP KRPC 响应器，记录全部入站查询）
    And 终端尺寸 120×44

  Scenario: 14-dht-01 DHT 启动与引导
    When ezr 启动（config [bt] use_dht=<enabled>、dht_entries=<entries>）
    Then DHT 模块 <boot_state>
    And fixture 收到引导查询 <probe_expect>
    And 路由表在引导响应后 <table_state>
    And 域名解析失败的条目跳过并出现启动警告 <resolve_fail_expect>
    And 重启进程后 node id 更换、同一进程内稳定（会话级随机，D125②）

    Examples:
      | enabled | entries                                                    | boot_state                          | probe_expect                       | table_state            | resolve_fail_expect        |
      | true    | ["127.0.0.1:<dht_port>"]                                   | UDP 监听 listen_port 就绪           | 每条目一帧引导查询 find_node（y=q q=find_node a.target=本端 node id） | fixture 节点入表        | （无——条目可达）           |
      | true    | []                                                         | UDP 监听就绪且无主动引导            | 零出站查询                          | 空（仅被动接入）        | （无——无条目）             |
      | true    | ["dead.invalid.host:6881", "127.0.0.1:<dht_port>"]         | UDP 监听就绪                        | 可达条目引导查询 find_node；坏域名条目零帧 | 仅可达节点入表          | 启动警告含坏域名           |
      | false   | ["127.0.0.1:<dht_port>"]                                   | DHT 模块不启动、零 KRPC 流量        | 零出站查询                          | 空                      | （无——不解析不探测）       |

  Scenario: 14-dht-02 KRPC 协议面
    When fixture 以合法 KRPC 与 ezr DHT 端口交互 <rpc_case>
    Then ezr 的协议行为为 <expect>

    Examples:
      | rpc_case                                                                 | expect                                                          |
      | 收到 ping 查询（y=q q=ping a.id=20B）                                    | 回 y=r 含本端 id（20B），fixture 入路由表                        |
      | 收到 find_node 查询                                                      | 回 y=r 含 id 与 nodes（26B 紧凑节点串接；空表 nodes 空）         |
      | 收到 get_peers 查询（info_hash=任务 btih）                               | 有 peer 时回 values（6B 紧凑 peer 列表）+ token；无 peer 回 nodes + token |
      | 收到 announce_peer（合法 token，port/implied_port=1）                    | 回 y=r；token 校验失败回错误 [203, …]（Protocol Error 计失败）    |
      | 收到未知查询（q="bogus_method"）                                         | 回错误 [204, "Method Unknown"]，连接不清表（D125⑧）              |
      | 发送 ping 后 1s 无响应                                                   | 短超时一次：放开并发槽位续等迟到响应（事务保留）；15s 无响应该节点计一次失败、不重发（D125④，lt rpc_manager 同构） |
      | 入站 UDP 载荷 65 KiB（超上限）                                           | 整包丢弃（> 64 KiB 防放大，D125⑨），无响应无崩溃                 |
      | 入站载荷非 bencode                                                       | 静默丢弃，无响应无崩溃                                           |

  Scenario: 14-dht-03 get_peers 迭代查找与任务 peers 获取
    Given fixture DHT 网络含 <peers_in_dht> 个持有 <infohash> 的 peer（values 可达）
    And 一个本地 BT 任务（.torrent 来源，infohash = <infohash>）处于下载中
    When 任务启动（DHT get_peers 迭代查找：并发 α=5、无新节点收敛）
    Then 迭代查询命中 fixture values → 紧凑 peer 解析入任务候选池（来源 = DHT）
    And 候选 peer 建立连接并参与下载（并发 panel 可见；旗标列含 H，见 09-bt-engine-18）
    And 查找期间对响应节点回执 token 缓存，收敛后向可达最近节点 announce_peer（port = listen_port，implied_port=0）
    And fixture 收到本端 announce_peer 且 token 合法
    And 任务存活期间每 15 分钟重宣告一轮（D125⑥ v1.2 补证修订：lt dht_announce_interval 900s 默认）；任务暂停/完成/删除后不再宣告
    And 下载完成（fixture seeder 数据全部到位）产物字节与元数据一致

    Examples:
      | peers_in_dht | infohash                                   |
      | 1            | 08ada5a7a6183aae1e09d831df6748d566095a10   |

  Scenario: 14-dht-04 DHT 流量与任务限速分离
    Given 全局限速 global_max_download_speed = <global_limit> 且任务级限速生效（速率贴住设定值）
    When DHT 模块同时进行引导/查找/宣告（UDP KRPC 流量活跃）
    Then DHT 的 UDP 流量不计入任务级/全局限速配额（任务下载速率不受 DHT 抖动钳制）
    And 任务数据面（TCP peer 连接）速率仍贴住设定值（限速口径 FR-02-28/29 不变）

    Examples:
      | global_limit |
      | 64 KiB/s     |

  Scenario: 14-dht-05 BEP 32 IPv6 DHT
    When ezr 启动（双栈环境：IPv4 + IPv6 均可用）
    Then DHT IPv4 与 IPv6 两个 UDP socket 分别绑定 listen_port（双栈复用端口号；v6 socket IPV6_V6ONLY 显式置位，v1.1）
    And fixture IPv6 DHT 节点响应 get_peers 携带 nodes6（20+18B 紧凑）与 values6（18B）时均被解析
    And values6 的 IPv6 peer 入任务候选池（来源 = DHT，地址族 IPv6；连接面沿既有 IPv6 连接口径）
    And 对 IPv6 节点的 find_node/get_peers/announce_peer 经 IPv6 socket 发送（字段对称；出站经共享 UDP gate 的 v6 relay 通道，族路由 v1.1）
    And 出站与 uTP 共享同一隧道决策点：无 socks5 代理直发（None）、关联进行中丢弃（Pending）、隧道活跃经 socks5 UDP 帧化透传（Active，phase-04 FR-04-04/05）
    When ezr 启动（单栈环境：无 IPv6 路由）
    Then IPv6 臂静默省略（能力探测失败即不启用，无启动警告、IPv4 面不受影响）

    Examples:
      | infohash                                   |
      | 08ada5a7a6183aae1e09d831df6748d566095a10   |

  Scenario: 14-dht-06 BEP 51 sample_infohashes
    When ezr 运行（DHT 启用、路由表非空）
    Then 全局每 15 分钟对路由表最近节点发起 sample_infohashes 查询（{id, target}）
    And fixture 响应 {id, nodes, interval, num, samples} 被解析：nodes 并入路由表、samples 记录
    And 样本 infohash 不自动创建任务、不自动发起 get_peers（仅节点发现扩展，D125⑫）
    And fixture 响应 interval > 全局节拍时对该节点按 interval 让步（更长间隔重采样）
    And 停止面：use_dht=false 或进程退出即停采样

    Examples:
      | infohash                                   |
      | 08ada5a7a6183aae1e09d831df6748d566095a10   |

  Scenario: 14-dht-07 use_dht=false 关闭面
    Given config [bt] use_dht = false（use_pex/use_lsd 各自独立）
    When ezr 启动并添加 BT 任务（含磁力任务）
    Then 零 KRPC 流量（fixture 全程零入站查询）、零 announce_peer
    And 任务 peers 获取仅 tracker/PeX/LSD 通道（各随其开关）
    And trackers 窗口 `** [DHT] **` 行状态 = `停用`（见 18-trackers-discovery-02）
    And 重载 config（Ctrl+R）use_dht 翻转 <reload_effect>

    Examples:
      | reload_effect                                                             |
      | C 类需重启语义：false→true 后新进程生效；运行中进程不热启 DHT（D81③ C 类口径） |
