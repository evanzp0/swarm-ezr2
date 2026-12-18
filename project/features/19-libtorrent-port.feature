# 场景清单（场景名 = feature 名称 + 稳定序号）：
#   19-libtorrent-port-01 引擎回环下载（双会话种子/下载方、SeedPeers 注入、逐片校验、落盘一致、完成转做种）
#   19-libtorrent-port-02 磁力元数据获取（DHT get_peers 发现 → BEP-9 分片拉取 → infohash 校验建任务）
#   19-libtorrent-port-03 元数据序字节布局（交错目录 metainfo 原序字节布局、树序仅展示）
#   19-libtorrent-port-04 客户端识别与指纹（-LT2130- 指纹、v 自报名优先、识别表映射）
#   19-libtorrent-port-05 事件契约保持（BtProgress/BtConns/BtVerified/BtDone 契约面，UI 零改动）
#   19-libtorrent-port-06 反吸血 ip_filter（入站/拨号双层拒连、坏片封禁持久化、重启按名单拒连）
#   19-libtorrent-port-07 IPv6 紧凑面（tracker peers6/DHT values 双宽度/LSD v6 锚）
#   19-libtorrent-port-08 super-seeding（不广播位图、逐片独占、完成再分配、S 键全链开关）
#   19-libtorrent-port-09 DHT BEP-51 sample_infohashes（查询/响应/samples 解析）
# 期号 port（phase-port v1.1）。需求依据 project/mission/phase-port.md FR-PORT-01…11。
Feature: 19-libtorrent-port BT 引擎移植基线（libtorrent v2.1.3 + qBittorrent v5.3.1）

  期号 port。BT 引擎以忠实移植上游为准：libtorrent 2.1.3 核心子系统 Rust 重写
  （crates/libtorrent）+ qBittorrent 5.3.1 应用层移植（src/bt/qbt，原独立 crate
  已并入）；ezr 只保留 UI 界面与交互（src/bt 接缝层适配，事件契约保持）。
  ezr 不做旧版本兼容（操作者钦定）。

  Background:
    Given ezr 以干净环境启动（独立 HOME，无历史注册表与配置文件）
    And 终端尺寸 120×44

  Scenario: 19-libtorrent-port-01 引擎回环下载
    When 种子方会话持有完整内容（recheck 后全片校验通过）
    And 下载方会话以同种子启动且 SeedPeers 注入种子方地址
    Then 下载方在时限内完成 <expected_pieces> 片下载
    And 落盘文件内容与种子内容逐字节一致
    And 下载方完成后自动进入做种态
    And 种子方状态为做种中且对端可见

    Examples:
      | expected_pieces |
      | 2               |

  Scenario: 19-libtorrent-port-02 磁力元数据获取
    When 仅给定磁力 infohash（无 .torrent 文件）与一个持有元数据的 peer
    And 本地 DHT 节点对该 infohash 返回该 peer
    Then 元数据会话经 DHT 发现 peer 并以 BEP-9 分片拉取 info dict
    And 重组元数据 infohash 校验通过后建立任务
    And 任务名与总大小与种子元数据一致

  Scenario: 19-libtorrent-port-03 元数据序字节布局
    Given 一个目录交错排列的多文件种子（metainfo 文件表顺序与树序 flatten 不同）
    When 下载完成全部 piece
    Then 每个文件的落盘字节与其在 metainfo 文件表中的字节区间一致
    And 树控件展示顺序不影响落盘内容

  Scenario: 19-libtorrent-port-04 客户端识别与指纹
    When 本端会话生成 peer_id
    Then 指纹前缀为 -LT2130-（libtorrent 2.1.3 移植标识）
    And 对端自报名 v 字段优先于 peer_id 识别
    And 无自报名时按识别表映射出客户端名

  Scenario: 19-libtorrent-port-05 事件契约保持
    When BT 任务启动、下载、完成、暂停
    Then ezr 应用层收到的事件族与旧契约字段一致
    And 添加/修改对话框、trackers/conns/pieces 窗口、任务列表交互零改动

  Scenario: 19-libtorrent-port-06 反吸血 ip_filter
    Given 会话级 ip_filter 携带封禁规则（单 IP 与 CIDR）
    Then 封禁网段内的种子地址被拒于入站握手与拨号两臂
    And 对端交付 SHA-1 校验失败的坏片后即时断开并进会话级封禁
    And 坏片封禁经 PeerBanned 告警持久化到 blacklist.yaml（bad_piece）
    And 重启后按名单拒绝历史封禁地址

  Scenario: 19-libtorrent-port-07 IPv6 紧凑面
    When tracker/DHT 响应携带 v6 紧凑条目（peers6 18 字节 / values 18 字节宽度）
    Then v6 peer 并入发现列表且解析不出半条目
    And LSD 多播锚对 v6 目标可达

  Scenario: 19-libtorrent-port-08 super-seeding
    Given 种子端开启 super_seeding
    Then 种子端不向对端广播位图，仅逐 have 声明已分配片
    And 每对端同时仅持有单一独占片，未分配片的块请求被拒
    And 对端完成分配片后种子端再分配下一片直至下载完成
    And S 键开关经 BtTaskCmd::SetSuperSeeding 热切换并随注册表持久化

  Scenario: 19-libtorrent-port-09 DHT BEP-51 sample_infohashes
    When 客户端向支持 BEP-51 的节点发送 sample_infohashes 查询
    Then 响应携带 interval（≤21600）/num（全量）/samples（≤20 条 20 字节串接）
    And interval 窗口内重复查询命中缓存样本不重抽
    And 缺 target 的查询按畸形处理
