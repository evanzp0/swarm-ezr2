# mutation-stamp: sha256=0164b71c7db101f939a15a1eed1674b49ed836b203601c51997195c8c7d1d164
# acceptance-mutation-manifest-begin
# {"version":1,"tested_at":"2026-11-25T03:26:03.146976396Z","feature_name":"10-bt-anti-leech BT 自动反吸血与黑名单","feature_path":"/home/z/swarm-ezr2/project/features/10-bt-anti-leech.feature","background_hash":"5a06ace3b30e860f5db44c115acfa56c499b0b83c2378d0bae5af516636ab9ca","implementation_hash":"unknown","scenarios":[{"index":0,"name":"10-bt-anti-leech-01 吸血判定——只下载不上传（leech）自动封禁","scenario_hash":"a0be51c9ac7a20080fd94a9afd3ec70006e405b095b1f58b9f142c59bc272d80","mutation_count":3,"result":{"Total":3,"Killed":3,"Survived":0,"Errors":0},"tested_at":"2026-11-21T14:16:04.494097593Z"},{"index":2,"name":"10-bt-anti-leech-03 连续坏块（bad_piece）自动封禁","scenario_hash":"560700cd27d4f0c143f1dc3851ded19bc5fbfb9577feb7cd0a7052a80708615b","mutation_count":1,"result":{"Total":1,"Killed":1,"Survived":0,"Errors":0},"tested_at":"2026-11-21T14:16:04.494097593Z"},{"index":3,"name":"10-bt-anti-leech-04 协议违规（protocol）自动封禁","scenario_hash":"8b950a6c209018ad760fc14bfc10422a229cdc5d0bdb4104cfe617141a2ae7c5","mutation_count":4,"result":{"Total":4,"Killed":4,"Survived":0,"Errors":0},"tested_at":"2026-11-21T14:16:04.494097593Z"},{"index":5,"name":"10-bt-anti-leech-06 blacklist.yaml 启动加载与跨重启生效（含手工编辑解封）","scenario_hash":"2891909be6019afe3b2cb64b9714b5f432a7c188643452f7b09a4db6f2ba142f","mutation_count":1,"result":{"Total":1,"Killed":1,"Survived":0,"Errors":0},"tested_at":"2026-11-21T14:16:04.494097593Z"},{"index":6,"name":"10-bt-anti-leech-07 黑名单全面生效：拨出候选 / 入连 accept / tracker peers 吸纳三面过滤","scenario_hash":"fb922503d79e7d51fa78ecc20f39210a5d51f646aee3f2af2b46ab87f1c14fde","mutation_count":1,"result":{"Total":1,"Killed":1,"Survived":0,"Errors":0},"tested_at":"2026-11-21T14:16:04.494097593Z"}]}
# acceptance-mutation-manifest-end

# 场景清单（场景名 = feature 名称 + 稳定序号）：
#   10-bt-anti-leech-01 吸血判定——只下载不上传（leech）自动封禁（下载中任务）
#   10-bt-anti-leech-02 做种任务豁免互惠判定（做种中不按比率封禁）
#   10-bt-anti-leech-03 连续坏块（bad_piece）自动封禁
#   10-bt-anti-leech-04 协议违规（protocol）自动封禁
#   10-bt-anti-leech-05 自动封禁可观察：断开 + toast + blacklist.yaml 即时落盘
#   10-bt-anti-leech-06 blacklist.yaml 启动加载与跨重启生效（含手工编辑解封）
#   10-bt-anti-leech-07 黑名单全面生效：拨出候选 / 入连 accept / tracker peers 吸纳三面过滤
#   10-bt-anti-leech-08 手动 B 键封禁与自动封禁共存且同文件持久化
# 期号 02（phase-02，操作者 bug18 轮指令五项功能之三「真正的自动反吸血」）。
# 需求依据 project/mission/phase-02.md FR-02-30 与 phase-02 D67。
# 策略参考：qBittorrent/libtorrent 无基于贡献比率的自动封禁（仅协议违规断开 + 手动 ban）
# → 主参考 BitComet 反吸血（PSR 互惠惩罚思路）并按 ezr 现状设计三判据（D67）：
#   A leech（只拿不给，下载中任务豁免做种）/ B bad_piece（连续坏块）/ C protocol（协议违规）。
# 黑名单持久化 = ~/.ezr/blacklist.yaml（EZR_HOME 可重定位，与 config 同目录；不放 config）。
# v1.32 修订注（spec 同步欠账收口轮 specifier 20261229，FR-02-30 v1.32；操作者裁决「根据代码
#   实现来修改 spec」+「黑名单策略应该是两层」；coder 20261223-3 轮实现先行，本注销案欠账）：
#   封禁两层语义落规格——层一 = 运行时限时封禁：leech 判据命中按 [bt] leech_ban_minutes
#   （默认 60 分钟；正整数 ≥1，0/负/非整数拒绝启动）限时封禁，条目含 expires_at，到期自动
#   解封（is_blacklisted 自 purge）、重启按剩余时长续封；层二 = 永久黑名单：bad_piece /
#   protocol / B 键 manual / 操作者手工写入 ip4/ip6 条目（expires_at 缺省）= 永久 block，
#   重启续封无自动过期。blacklist.yaml 条目 = ip/reason/banned_at/expires_at（可选）四字段；
#   非法 IP 条目不进名单、过期限时条目载入即剔除；手工编辑删除条目并重启 = 解封（两层同此）。
#   旧「无自动过期」口径退役（与限时封禁矛盾）。产品代码零改动（实现即权威口径）。
Feature: 10-bt-anti-leech BT 自动反吸血与黑名单

  期号 02。引擎自动识别吸血 peer 并断开 + 封禁 IP，封禁写入独立 blacklist.yaml
  持久化；黑名单跨重启生效，拒绝一切入连/拨出/候选吸纳；B 键手动封禁共用同一名单。

  Background:
    Given ezr 以干净环境启动（独立 HOME，无历史注册表与配置文件）
    And 本地 BT fixture 已就绪（HTTP/UDP tracker + seeder/leecher peer 可编程控制，握手与消息日志可观察）
    And 终端尺寸 120×44

  Scenario: 10-bt-anti-leech-01 吸血判定——只下载不上传（leech）自动封禁
    Given BT 任务 T 下载中（非做种）且 config [bt] leech_ban_minutes = <ban_minutes>（v1.32：反吸血限时封禁时长，FR-02-30）
    And leecher fixture L 挂入 tracker（L 连接本端后只发 request 接收数据，从不回传任何 piece，连接存活 <window> 秒以上）
    When 本端对 L 累计上传达到 <up_thresh>（L 对本端累计下载 <down_thresh> 以内）
    Then 本端断开 L 连接且 L 的 IP 进入黑名单（toast "⛔ 已封禁吸血对端 <ip>（只下载不上传）"）
    And blacklist.yaml 出现该条目（reason = leech；限时条目含 expires_at = 封禁时刻 + <ban_minutes> 分钟——层一运行时限时封禁，FR-02-30 v1.32）
    And 后续调度不再拨出 L（候选过滤）；L 重连（入连）被拒绝
    And 到期自动解封：<ban_minutes> 分钟后该 IP 可正常连接（is_blacklisted 自 purge——候选拨出/入连/tracker 吸纳恢复，v1.32）
    And 重启续封：封禁未到期时 ezr 重启，该 IP 在剩余时长内仍被拒绝（expires_at 剩余时长续封，v1.32）

    Examples:
      | up_thresh   | down_thresh | window | ban_minutes |
      | 1 MiB       | 64 KiB      | 120    | 60          |

  Scenario: 10-bt-anti-leech-02 做种任务豁免互惠判定
    Given BT 任务 T 下载完成转做种中
    And leecher fixture L 只从本端拉取数据且从不回传（纯 leecher 合法形态）
    When 上传持续超过 leech 判定阈值（up ≥ 1 MiB 且存活 ≥ 120s）
    Then 不触发 leech 封禁（连接保持，上传继续；做种无私上传合法——BitComet 口径）
    And 黑名单不出现 L 条目、blacklist.yaml 不变

  Scenario: 10-bt-anti-leech-03 连续坏块（bad_piece）自动封禁
    Given BT 任务 T 下载中，seeder fixture S 对 request 返回与元数据 pieces 校验不符的 piece 数据
    When 同一连接 S 累计导致 <bad_count> 次 piece 校验失败（均归属 S 提供的数据）
    Then 本端断开 S 且封禁其 IP（toast "⛔ 已封禁对端 <ip>（连续提供坏块）"）
    And blacklist.yaml 出现该条目（reason = bad_piece，永久条目无 expires_at——层二永久黑名单，FR-02-30 v1.32）；坏块 piece 照常重新调度下载（既有重下口径不变）

    Examples:
      | bad_count |
      | 3         |

  Scenario: 10-bt-anti-leech-04 协议违规（protocol）自动封禁
    Given BT 任务 T 运行中，恶意 fixture M 与本端握手成功
    When M 发送 "<violation>"（<count> 形态）
    Then 本端断开 M 且封禁其 IP（toast "⛔ 已封禁对端 <ip>（协议违规）"）
    And blacklist.yaml 出现该条目（reason = protocol，永久条目无 expires_at——层二永久黑名单，FR-02-30 v1.32）

    Examples:
      | violation                                          | count      |
      | 未知消息 id 或帧长度与载荷不符的破坏性消息          | 首次即封   |
      | 非法区间 request（不存在的 piece/越界区间）          | 重复 3 次  |

  Scenario: 10-bt-anti-leech-05 自动封禁可观察：断开 + toast + blacklist.yaml 即时落盘
    Given 任一自动封禁判定命中（leech/bad_piece/protocol 之一）
    When 判定触发
    Then 对应连接有序关闭（沿 FR-02-27② 优雅关闭口径）且 toast 在本端可见（前缀 ⛔，3 秒自动消失）
    And blacklist.yaml 在封禁后即时可读出该条目（ip（ip4/ip6）/reason/banned_at + 限时条目含 expires_at、永久条目无——四字段口径，FR-02-30 v1.32）
    And 并发面板该连接行约一进度帧内消失（B 键同款观察面）

  Scenario: 10-bt-anti-leech-06 blacklist.yaml 启动加载与跨重启生效（含手工编辑解封；v1.32 两层语义）
    Given blacklist.yaml 预置条目（ip = <ip>，reason = <reason>，<expiry>）
    When ezr 启动（或退出重启）
    Then <ip> 在黑名单内：候选拨出/入连 accept 均被拒绝且无相关连接（<expiry> 为未到期限时条目时按剩余时长续封）
    And 手工从 blacklist.yaml 删除该条目并重启 ezr 后解封（该 IP 可正常连接）
    And 手工写入条目（ip4 或 ip6，expires_at 缺省）= 层二永久封禁：重启续封、无自动过期（FR-02-30 v1.32）
    And 限时条目 expires_at 已到期 → 启动载入即剔除（该 IP 可正常连接——自动解封的持久化面，v1.32）
    And 非法 IP 条目不进名单（不算文件损坏）；文件缺失/损坏（非法 YAML）时按空名单启动 + 启动警告（黑名单非致命，D67）

    Examples:
      | ip        | reason | expiry                |
      | 192.0.2.7 | leech  | expires_at 未到期     |
      | 192.0.2.8 | manual | 无 expires_at（永久） |

  Scenario: 10-bt-anti-leech-07 黑名单全面生效：拨出候选 / 入连 accept / tracker peers 吸纳三面过滤
    Given 黑名单含 <ip>
    When tracker 响应 peers 列表中包含 <ip> 且 <ip> 同时尝试入连
    Then 三面均拒绝：announce peers 吸纳候选时过滤、调度拨出时过滤、入连 accept 后立即拒绝（沿既有 is_blacklisted 口径 + 持久化名单）

    Examples:
      | ip          |
      | 192.0.2.7   |

  Scenario: 10-bt-anti-leech-08 手动 B 键封禁与自动封禁共存且同文件持久化
    Given BT 任务并发面板选中一连接
    When 按 B 断开（既有手动封禁）随后某 peer 触发自动封禁
    Then 两条目共存于 blacklist.yaml（reason 分别为 manual 与自动原因）且重启后均生效
    And B 键 toast 沿既有 "✂ 已断开 <ip> 并加入黑名单（剩余 <n> 条）" 口径（计数含自动条目）
