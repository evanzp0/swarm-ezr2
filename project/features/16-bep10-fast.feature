# 场景清单（场景名 = feature 名称 + 稳定序号）：
#   16-bep10-fast-01 扩展握手完整框架（m={ut_metadata,ut_pex}/p/v/reqq/metadata_size / 对端 m 逐项登记 / 未知扩展名忽略 / 重复握手增量 / id 置 0 停用）
#   16-bep10-fast-02 未知扩展消息忽略（未注册 ext id / m 未声明消息 → 忽略不断连）
#   16-bep10-fast-03 Fast 协商与消息编解码（reserved[7]&0x04 双端协商 / 五消息编解码 / 单端置位关闭 / 非 fast 向下兼容）
#   16-bep10-fast-04 choke/reject 与 request 必应答（被 choke 臂零 reject 外发+本地忘却 / unchoke 恢复 request / 本端发送 choke 仅外发 Choke+停发态入站 request 必回执 v1.4 / cancel 竞态容忍 / 未请求 piece 宽容吸收 / reject 未请求忽略+警告）
#   16-bep10-fast-05 allowed fast 与 HAVE_ALL/HAVE_NONE（k=10 算法 / 主动发送 / 被 choke 可请求 allowed fast / 恰全有 Have All / 恰全无 Have None / IPv6 不发送）
#   16-bep10-fast-06 BEP 52 hash 消息族（v1.2 新增，FR-03-09 v1.1：hash request/hashes/hash reject 三消息编解码 / 48B 定长头 / reject 臂 / 层哈希喂 merkle 校验链）
# 期号 03（phase-03）。需求依据 project/mission/phase-03.md FR-03-09/10、D129/D130。
# BEP 10 完整框架（FR-02-18 最小子集升级）：extended handshake（ext id 0）补全 m/p/v/reqq/
# metadata_size；v = `ezr 2.0`（与 peer_id -EZ2000- 同源）、reqq = 5、yourip/e 不上报（裁剪）；
# per-peer m 映射；重复握手增量更新（additive、id 置 0 = 停用）；未注册/未声明 ext 消息忽略。
# BEP 6 Fast Extension：reserved[7] & 0x04 双端协商；五消息 Suggest Piece(0x0D)/Have All(0x0E)/
# Have None(0x0F)/Reject Request(0x10)/Allowed Fast(0x11)；choke 不隐式拒绝——被 choke 臂零
# reject 外发 + 在飞本地忘却 + unchoke 恢复 request（v1.3 方向锚修订 D173，原「逐 reject 在飞」
# 口径退役）；本端发送 choke 仅外发 Choke（不动本端下载在途；转换时刻零 reject 面——不补发既有
# 在飞；choke/上传暂停态下入站 request 必回执 = fast 对端一律回 RejectRequest（未持有/非法长度
# 亦然）、allowed fast 例外照常服务、非 fast 静默——v1.4 D173 收口）；request 必应答（piece 或
# reject，服务侧）；未请求 piece 宽容吸收（v1.3 修订——原「断连（BEP 6 强制）」退役，lt
# unwanted_block_alert 信息性同源）；reject 未请求
# 忽略+警告（宽容裁定 D130④ 维持——v1.2 补证（源码测试级）：lt RC_1_2 test_fast_extension.cpp reject_fast/reject_suggest REJECT 交换后连接存活 + request_dropped_alert 信息性语义；cpp 行级锚点配额受限未采得，宽容裁定（忽略 + 警告）维持，判据面不变）；allowed fast k=10（BEP 6 算法，仅 IPv4）；
# HAVE_ALL/HAVE_NONE 替代 bitfield 仅恰全有/恰全无两态；非 fast 对端全关闭。
# v1.2（spec 后补债收口轮 20261219，phase-03 v1.5/FR-03-09 v1.1；实现事实为锚）：本端 m 字典
# 实际注册 = {ut_metadata:1, ut_pex:2（use_pex ∧ 非 private）, ut_holepunch:4}（ut_holepunch =
# BEP 55 隧道引入，20261218 第二轮落地——原「{ut_metadata:1, ut_pex:2}」口径过时）；
# BEP 52 hash 消息族 = hash request(0x15)/hashes(0x16)/hash reject(0x17)，定长头 48B =
# root(32B)+base u32+index u32+length u32+proof u32（hashes = 48B 头 + 32B×n 层哈希）——
# 轮五真实 rasterbar 2.1.3 对端核证，BEP 52 文本 u8/42B 旧口径退役（以生态实现为锚）；
# 固定消息 id 直派不经 m 字典注册。
# v1.3（specifier 判据修订与受限口径裁决轮 20261222-4，操作者钦定「自行决策、解决遗留问题、
# 参考 libtorrent 2.1.x 源码」；上游 = 20261222-3 coder 对照审计轮 D173–D176 移交）：①场景 04
# ①② 臂按 BEP-6/lt 方向锚修订（被 choke 臂零 reject 外发 + 在飞本地忘却——lt bt_peer_connection.cpp
# on_choke fast 对端零动作锚；本端发送 choke 仅外发 Choke、不动下载在途——D173 NotInterested→choke
# 臂同源；原「本端发送 choke→在飞逐个收 Reject」「对端 choke 后本端随即 request→piece 或 reject」
# 两臂口径退役）；②场景 04 ④ 臂「未请求 piece 断连（BEP 6 强制）」→ 宽容吸收（BEP-6 原文
# MUST close 不采纳——lt unwanted_block_alert 信息性 + 冗余字节计数同源锚 peer_connection.cpp
# L2915 区，与 D130④ 同型宽容裁定，D130⑤ v1.9 修订）；③场景 05 被 choke allowed fast request
# 判据保留（lt 被 choke 时仅从 allowed fast 集拣选——request_blocks.cpp fast_mask，choked∧集非空
# 仍 request——torrent.cpp L5298）+ issue_requests 门控改造立项注（runner 未覆盖面沿 qa/16 立项注
# 口径）——立项注已结案（20261229-3：门控已落地 FR-03-10⑤ v1.9 + runner EF-05 阶段四全链臂
# 实装实跑绿，见 qa/16 落地注 20261229-3）。
# v1.4（spec 三层同步欠账收口轮 20261229，phase-03 v1.12；D173 实现落地为锚——coder 20261229
# peerwire.rs Request 终 reject 臂改 else if st.fast + 新单测 choked_fast_peer_requests_get_reject_
# not_silence 四臂矩阵先红后绿）：场景 04「本端发送 choke」臂注记按实现收口——choker 侧入站待决
# reject 义务面（BEP-6 MUST）已落地：choke/上传暂停态下入站 request 必回执（fast 对端一律回
# RejectRequest，未持有/非法长度亦然；allowed fast 例外照常服务——上传暂停时例外面一并收口为
# reject；非 fast 静默丢弃向下兼容不变；reject 面零上传计账零违规计数）；转换时刻零 reject 面
# （不补发既有在飞）不变；原「choker 侧入站待决 reject 义务面……结构缺席登记未来可选（D173
# 受限口径①）」口径退役。
# v1.4 注记增补（specifier 20261229-3 EF-05 立项注回填结案轮；判据语义零变更，版本维持 v1.4
# 不递增）：场景 05 步骤「v1.3 立项注」与头部 v1.3 注③「issue_requests 门控改造立项注」失效
# 结案——issue_requests 门控已落地（FR-03-10⑤ v1.9：被 choke 时以 allowed fast 集为拣选掩码仍发
# request，peerwire.rs Have 臂门控）+ runner EF-05 阶段四「choke 期 allowed fast 全链」臂实装实跑
# 绿（见 qa/16 落地注 20261229-3）。
# fixture：本地扩展握手对端（可编程 reserved 位与消息序列，行为规格见 qa/16-bep10-fast-qa.md）。
Feature: 16-bep10-fast BEP 10 完整扩展框架与 Fast Extension

  期号 03。peer 间扩展协议完整框架（扩展握手补全 + 扩展消息注册与分发）与
  Fast Extension（fast 五消息 + choke/reject 语义 + allowed fast + HAVE_ALL/HAVE_NONE）；
  非 fast 对端向下兼容（既有 peer wire 语义不变）。

  Background:
    Given ezr 以干净环境启动（独立 HOME）
    And 本地 BT fixture 就绪（tracker + seeder peer + .torrent，同 09-bt-engine-qa 四件套）
    And 本地可编程扩展对端 fixture 就绪（reserved 位/消息序列可控）
    And 终端尺寸 120×44

  Scenario: 16-bep10-fast-01 扩展握手完整框架
    When fixture 对端与本端建立 BT 连接（reserved byte5 & 0x10 双方置位）
    Then 本端 extended handshake（ext id 0）载荷 = m（{ut_metadata:1, ut_pex:2, ut_holepunch:4}，use_pex 裁剪 ut_pex 项，v1.2）+ p（listen_port 实际值）+ v = `ezr 2.0` + reqq = 5 + metadata_size（有元数据时）（D129）
    And yourip 与 e 字段不出现在本端握手（裁剪，D129）
    And 本端按对端握手 m 字典逐项登记 per-peer 映射（对端 ut_metadata/ut_pex id 与本端无关）
    And 对端握手 m 含未知扩展名（如 ut_foo）→ 忽略该名（连接与既有映射不受影响）
    When 对端重发 extended handshake（m 增加新扩展 / ut_pex id 置 0）
    Then 映射增量更新（新 id 覆盖旧 id；id 置 0 = 该扩展停用，此后不再向对端发该消息）

    Examples:
      | infohash                                   |
      | 08ada5a7a6183aae1e09d831df6748d566095a10   |

  Scenario: 16-bep10-fast-02 未知扩展消息忽略
    Given fixture 对端与本端连接（扩展握手已完成）
    When 对端发送 EXTENDED 消息 <case>
    Then 本端 <expect>

    Examples:
      | case                                       | expect                        |
      | ext id = 99（本端 m 未声明）                | 忽略消息、连接保持、无回包     |
      | ext id = 对端 m 中的 ut_foo 自报名          | 忽略消息、连接保持             |
      | ext id = 0 的二次握手含未知字段             | 未知字段忽略、已知字段照常更新 |

  Scenario: 16-bep10-fast-03 Fast 协商与消息编解码
    When 本端与对端握手 reserved <local_bit><remote_bit>
    Then fast 扩展 <fast_state>
    And fast 启用时五消息编解码对账：<codec_expect>

    Examples:
      | local_bit | remote_bit | fast_state            | codec_expect                                                        |
      | 置位      | 置位       | 启用（双方协商成立）   | Suggest Piece(0x0D)/Have All(0x0E)/Have None(0x0F)/Reject Request(0x10)/Allowed Fast(0x11) 收发编解码 round-trip 正确、载荷字段逐字节对账 |
      | 置位      | 不置位     | 关闭（仅本端支持）     | 本端零 fast 五消息发送；bitfield/request/piece 既有语义不变           |
      | 不置位    | 置位       | 关闭（仅对端支持）     | 对端 fast 消息按未知消息忽略（既有口径）、本端按普通 peer wire 交互    |

  Scenario: 16-bep10-fast-04 choke/reject 与 request 必应答
    Given fixture 对端与本端连接（fast 双端启用）、任务下载中（本端对对端发过 request <inflight> 个）
    When 对端发送 choke（本端被 choke）
    Then 本端不外发任何 Reject Request（被 choke 一侧零 reject 外发——BEP-6/lt on_choke 方向锚 D173；v1.3 修订：原「对每个在飞 request 逐个收到 Reject Request」口径退役）
    And 本端在飞 request 本地忘却（不再悬挂等待；迟到到达的块宽容吸收），连接保持
    When 对端发送 unchoke
    Then 本端立即恢复 request（调度恢复、piece 数据恢复到达；v1.3 修订：原「对端发送 choke 且本端随即对同一 piece 再次 request→piece 或 reject 其一」臂退役——被 choke 期间本端不外发新 request）
    When 本端发送 choke
    Then 本端外发 Choke 且不对对端在飞 request 外发 Reject（本端下载在途不受影响，迟到块宽容吸收——choke 服务面与下载在途无关 D173；转换时刻零 reject 面、不补发既有在飞；choker 侧入站待决 reject 义务面为 BEP-6 MUST 且已落地（v1.4——D173 收口 coder 20261229）：choke/上传暂停态下入站 request 必回执，fast 对端一律回 RejectRequest（未持有/非法长度亦然，零计账零违规）、allowed fast 例外照常服务、非 fast 静默丢弃）
    When 本端 cancel 一个在飞 request 后对端仍回 piece
    Then piece 数据照常入账或丢弃（cancel 竞态容忍，不判违规不断连）
    When 对端发送本端从未 request 的 piece（fast 对端间）
    Then 宽容吸收：覆盖在飞组装的 piece 入组装组、非覆盖块忽略（冗余面），连接保持；持续坏块走连续坏块封禁通道（不因单帧未请求 piece 断连——BEP-6 原文 MUST close 不采纳，lt unwanted_block_alert 信息性同源，D130⑤ v1.9 修订；v1.3 修订：原「连接断开（BEP 6 强制；并发 panel 连接移除、候选按退避重拨口径）」退役）
    When 对端 reject 一个本端从未发出的 request
    Then 忽略 + 警告（宽容裁定 D130④ 维持——v1.2 补证（源码测试级）：lt RC_1_2 test_fast_extension.cpp reject_fast/reject_suggest REJECT 交换后连接存活 + request_dropped_alert 信息性语义；cpp 行级锚点配额受限未采得，宽容裁定（忽略 + 警告）维持，判据面不变；连接不断）

    Examples:
      | inflight |
      | 3        |

  Scenario: 16-bep10-fast-05 allowed fast 与 HAVE_ALL/HAVE_NONE
    Given fixture 对端为 IPv4 且 fast 双端启用（任务 piece 数 = <sz>）
    Then 本端按 BEP 6 算法计算对端 allowed fast 集（k=10：x = 0xFFFFFF00 & ip 拼接 infohash SHA-1 迭代、每轮 5 个 4 字节取模 sz 去重）并主动发送 Allowed Fast（≤10 条、去重）
    And fixture 对端被本端 choke 时仍可对本端 allowed fast piece 发 request 且获得 piece（不被 reject）
    And 本端被对端 choke 时对对端宣告的 allowed fast piece 发 request 不被 reject（BEP-6 原文「even if you're choked」语义 + lt 锚：被 choke 时仅从 allowed fast 集拣选——request_blocks.cpp fast_mask，choked∧集非空仍 request——torrent.cpp L5298；v1.3 立项注已结案（specifier 20261229-3）：issue_requests 门控已落地——被 choke 时以 allowed fast 集为拣选掩码仍发 request（FR-03-10⑤ v1.9 + peerwire.rs Have 臂门控），runner EF-05 阶段四全链臂实装实跑绿（见 qa/16 落地注 20261229-3），判据保留不变）
    When 对端 IPv6 地址（算法未定义 IPv6）
    Then 本端不为该对端发送 allowed fast（其余 fast 消息不受影响）
    When 对端恰全有（seeder）握手后首态消息
    Then 本端收到 Have All（替代 bitfield）且等同全量 bitfield 语义（调度可立即请求）
    When 对端恰全无（新任务零进度）握手后首态消息
    Then 本端收到 Have None 且等同空 bitfield 语义（不调度请求）
    And 非恰全有/恰全无对端首态消息仍为 bitfield（Have All/None 仅两极形态，D130⑦）

    Examples:
      | sz |
      | 40 |

  # v1.2 新增（spec 后补债收口轮 20261219，phase-03 v1.5/FR-03-09 v1.1；BEP 52 hash 消息族，
  # 线宽以真实对端 rasterbar 2.1.3 核证 = 48B 定长头）。
  Scenario: 16-bep10-fast-06 BEP 52 hash 消息族
    Given fixture 对端与本端连接（扩展握手已完成）且任务为 v2 或 hybrid（piece layers 可用）
    When 本端对缺失层发起 hash request（root = <root>、base = <base>、index、length、proof）
    Then 消息 id = 0x15 且载荷头 48 字节（root 32B + base/index/length/proof 各 u32，大端）
    And fixture 对端回 hashes（id = 0x16）：48B 头 + 32B×n 层哈希 → 本端解析并喂 merkle 校验链（层就绪后对应 piece 可校验可下载）
    When fixture 对端回 hash reject（id = 0x17，同 48B 头——层缺/坏 base）
    Then 本端记录该 (root, 连接) refused（note_refused）并转其他候选重拨（连接不断、不崩溃）
    And 非 v2/hybrid 任务（纯 v1）零 hash 消息收发

    Examples:
      | root                                                             | base |
      | 525f4a8dccaf8da4b3b4e2b6f5f5c3a1b2e3f4a5b6c7d8e9f0a1b2c3d4e5f607 | 0    |
