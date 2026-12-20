# 场景清单（场景名 = feature 名称 + 稳定序号）：
#   17-magnet-task-01 命令窗口磁力分流（magnet 臂 → 元数据窗口 / 裸 40hex 补头臂 / 非法磁力错误第四臂 / 多行首行 / 磁力判重 btih 任务域——会话域谓词为实现护栏，v1.4）
#   17-magnet-task-02 获取元数据窗口（模态 69×9（v1.2 同步，D123②/D134⑧）/ 种子行只读 wrap / 状态行与进度条 / 关闭终止不建任务 / 就绪转 BT 对话框焦点流）
#   17-magnet-task-03 BT 对话框磁力确认（元数据就绪后：种子行只读磁力原文 / 真实文件树默认全选 / tr 预填 / 确认 toast .torrent 口径 / 仅添加 / 取消丢弃 / 判重）
#   17-magnet-task-04 元数据获取端到端（会话级四源候选 / ut_metadata request 分片 → data 组装 → SHA-1==btih / reject 臂 / 校验失败重拉）
#   17-magnet-task-05 元数据进度与无 peer 稳态（窗口状态行 连接 peer c 个 · 元数据 k/n 分片 / 无超时持续重试 / 关闭窗口唯一退出）
#   17-magnet-task-06 磁力任务持久化与全交互做种联动（会话不持久化 / 任务 .torrent 同构持久化恢复 / M/T/B/D 全交互 / tr 四来源池 / 做种侧 ut_metadata 响应）
#   17-magnet-task-07 ezr-demo 磁力演示臂（demo 命令窗口磁力 → 元数据窗口演示形态假进度 → 就绪转演示 BT 对话框 / 关闭终止同构）
#   17-magnet-task-08 v2-only 磁力 urn:btmh（btmh 臂与非法变体 / sha256 双对账分派 / BT 对话框与持久化同构 / 裸 64hex 不进磁力臂）
# 期号 03（phase-03，v1.2 十三轮后规格面同步轮修订）。需求依据 project/mission/phase-03.md FR-03-01/02/03/14、
# D121–D124/D134（操作者 20261214 二轮裁决：D123① 重设计——元数据阶段不建任务、无「下载中」状态）；
# **v1.2 同步注（specifier 20261217，phase-03 v1.3 联动）**：①元数据窗口 64×9 → **69×9**（操作者
# 20261215 钦定 +5，产品与 demo 同构，D123②/D134⑧）；②状态行 c = **已握手（established）连接数**
# （八轮口径，D123② 补定义）；③零连接态文案 = **`正在发现并连接 peer…`**（八轮 conns=0 文案改版，
# 产品守卫锁定；demo 镜像零连接文案与 docs 几何仍沿旧形态，同步归下一 coder 轮 FR-03-14⑤ demo 面——
# handoff 待办登记）。
# **v1.3 回补注（specifier spec 后补债收口二轮 20261220，phase-03 v1.6 联动）**：v2-only 磁力链
# （magnet:?xt=urn:btmh:1220<64hex>，coder 20261219 轮二落地）入规格：btv2 = 32 字节 hash、
# btih = sha256 截断 20 字节；多 xt 两族各自首个胜出（D121③ 沿袭）、大写 hex 归一小写；裸 64hex
# 不进磁力臂（命令窗口路由判据 is_bare_40hex → 裸 64hex 落「暂不支持该类型的链接」臂，cmd.rs 锚；
# magnet.rs bare_infohash_prefill 的 64hex 分支 UI 层不可达，产品侧如需裸 64hex 支持归 coder 轮裁决）；
# 非法 btmh 变体（63/65 hex、multihash 前缀非 1220）→ 「错误」窗口 `无效的磁力链`；元数据对账按
# btv2 分派 sha256 双对账（sha256(info 字节)==btv2 ∧ 截断 20 字节==btih，metasession.rs
# digest_matches 锚），SHA-1 v1 对账臂仅 v1 磁力适用；任务/持久化/全交互与 v1 磁力同构
# （info b64、判重 btih = sha256 截断小写）。规格场景 08 新增 + 17-01 分流表扩臂。
# **v1.4 裁决注（specifier 遗留裁决轮 20261220，phase-03 v1.7 联动；操作者授权「自行决策，不留遗留」）**：
# 磁力判重会话域臂按模态设计定案（QA 销项轮登记的规格可达性分歧收口）：元数据窗口模态（D134② 钦定）
# 使命令窗口入口不可达（keys/mod.rs 浮层优先按键消费 + QA 实测按 A 无响应），「会话进行中重复输入 →
# 错误窗口」臂 UI 层不可达属模态设计必然推论而非缺陷——会话域判重谓词（meta.rs magnet_session_active）
# 保留为实现护栏（防未来入口扩展双保险），e2e UI 断言退役为模态阻断断言（17-01/17-02 步骤修订）；
# 任务域判重（btih 命中注册表任务 / 来源 URL 相同）不变（QA-MG-01/03 实跑 P）。产品入口不扩展、
# 产品代码零改动。
# D53 解封（phase-02 FR-02-12/20 退役条款由本期承接复活；07-add-bt-07/QA-AB-07 复活）。
# 命令窗口磁力一等公民：magnet:?xt=urn:btih:<40hex>[&dn=&tr=…] → 「获取元数据」窗口（种子行 = magnet 原文）；
# 裸 40 位 infohash（整行恰 40 hex）→ 补头 magnet:?xt=urn:btih: 预填元数据窗口（D121② 维持）；
# 非法磁力 → 错误窗口第四臂 `无效的磁力链`；磁力判重 = btih 小写命中任务（任务域可观测），
# 会话域谓词为实现护栏（模态下 UI 不可达——D134① v1.7）。
# 元数据获取会话（非注册表任务）：四源候选（tracker/DHT/PeX/LSD）+ BEP 10 握手 + BEP 9 拉取侧
# （16 KiB 分片组装 + SHA-1 对账 btih）→ 就绪关窗弹「添加任务：BT」（真实文件树默认全选）→
# 确认建任务即就绪态（无元数据阶段）；任务名 = info.name；任务持久化 = .torrent 同构（info b64 必有）；
# 会话不持久化（退出即弃）。v1.0 的「任务明细行元数据 k/n」「文件树占位」「✓ 任务已添加: toast」
# 「至少选一磁力豁免」形态随二轮裁决全部退役（ezr 不做旧版本兼容）。
# fixture：本地 HTTP tracker + seeder peer（同 09-bt-engine-qa 四件套）+ mini DHT 节点；
# seeder 支持 ut_metadata 响应（做种侧 FR-02-18 既有口径）+ 可编程 reject/坏 data 模式。
Feature: 17-magnet-task 磁力元数据获取会话与任务端到端（命令窗口一等公民）

  期号 03（v1.1）。磁力链与裸 40 位 infohash 经命令窗口进入「获取元数据」窗口（可关闭，
  关闭 = 终止本次下载任务的创建，不建任务）；会话经四来源候选建立连接、BEP 9 拉取元数据
  （SHA-1 对账）；就绪后弹出「添加任务：BT」对话框（后续流程和界面同现有 bt 下载），确认后
  任务创建即就绪态（元数据阶段不存在于任务生命周期）；命名/持久化/全交互与 .torrent 任务同构。

  Background:
    Given ezr 以干净环境启动（独立 HOME，无历史注册表与配置文件）
    And 本地 BT fixture 就绪（HTTP/UDP tracker + seeder peer + 预置 .torrent 目录 /tmp/qatorrents）
    And 本地 mini DHT fixture 节点就绪（get_peers values 含 seeder）
    And 终端尺寸 120×44（命令窗口 78×16、元数据窗口 69×9 完整居中显示）

  Scenario: 17-magnet-task-01 命令窗口磁力分流
    When 按 A 打开命令窗口并输入 <input> 后按 Enter
    Then 命令窗口关闭且 <outcome>
    And 磁力臂打开「获取元数据」窗口时种子行显示 <prefill>（所见即所输；裸 40hex 臂 = 补头后完整 magnet，D121②）
    And 磁力臂命中重复任务时打开「错误」窗口消息 `该链接的任务已存在`（btih 小写判重，任务域可观测——D121⑥/D134①；会话域谓词为实现护栏，模态下 UI 不可达，v1.4/D134① v1.7）

    Examples:
      | input                                                                                              | outcome                                | prefill                                                                                              |
      | magnet:?xt=urn:btih:08ada5a7a6183aae1e09d831df6748d566095a10&dn=ubuntu-24.04.2-desktop-amd64.iso   | 打开「获取元数据」（磁力臂）             | magnet:?xt=urn:btih:08ada5a7a6183aae1e09d831df6748d566095a10&dn=ubuntu-24.04.2-desktop-amd64.iso      |
      | 08ADA5A7A6183AAE1E09D831DF6748D566095A10                                                           | 打开「获取元数据」（补头臂）             | magnet:?xt=urn:btih:08ADA5A7A6183AAE1E09D831DF6748D566095A10                                          |
      | magnet:?xt=urn:btmh:12200e8f3b8ba7a26a2ed3b0e0e8e0e5e8e0a1b2c3d4e5f60718293a4b5c6d7e8f90&dn=v2.iso  | 打开「获取元数据」（btmh 磁力臂，v1.3）  | magnet:?xt=urn:btmh:12200e8f3b8ba7a26a2ed3b0e0e8e0e5e8e0a1b2c3d4e5f60718293a4b5c6d7e8f90&dn=v2.iso    |
      | 0E8F3B8BA7A26A2ED3B0E0E8E0E5E8E0A1B2C3D4E5F60718293A4B5C6D7E8F90                                    | 「错误」窗口 消息 `暂不支持该类型的链接` | （无——裸 64hex 不进磁力臂，v1.3）                                                                     |
      | magnet:?xt=urn:btmh:12200e8f（btmh 不足 64 hex）                                                    | 「错误」窗口 消息 `无效的磁力链`        | （无——错误臂不开元数据窗口）                                                                          |
      | magnet:?xt=urn:btmh:22000e8f3b8ba7a26a2ed3b0e0e8e0e5e8e0a1b2c3d4e5f60718293a4b5c6d7e8f90            | 「错误」窗口 消息 `无效的磁力链`        | （无——multihash 前缀非 1220）                                                                         |
      | magnet:?dn=ubuntu.iso（无 xt）                                                                      | 「错误」窗口 消息 `无效的磁力链`        | （无——错误臂不开元数据窗口）                                                                          |
      | magnet:?xt=urn:sha1:0123456789012345678901234567890123456789                                       | 「错误」窗口 消息 `无效的磁力链`        | （无——xt 非 urn:btih）                                                                                |
      | magnet:?xt=urn:btih:zzzz（infohash 非 40 hex）                                                      | 「错误」窗口 消息 `无效的磁力链`        | （无——错误臂不开元数据窗口）                                                                          |
      | ftp://fixture.local/a.bin                                                                           | 「错误」窗口 消息 `暂不支持该类型的链接` | （无——既有臂不变）                                                                                    |

  Scenario: 17-magnet-task-02 获取元数据窗口
    Given 磁力臂已触发元数据会话（btih = fixture seeder 种子 infohash）
    Then 出现 69×9 圆角模态浮层居中显示、标题 " 获取元数据 "、顶边框行右端 [✗]（D123②/D134⑧）
    And 种子行显示磁力原文（word wrap 2 可视行只读，裸 40hex 臂 = 补头后完整 magnet；不提供编辑）
    And 状态行显示 `连接 peer <c> 个 · 元数据 <k>/<n> 分片`（c = 已握手 established 连接数、k = 已收分片、n = ⌈total ÷ 16 KiB⌉，D123②）
    And 进度条 = 元数据分片完成度、提示行 DIM 显示 `关闭窗口将终止本次任务创建`、底部 "[ 取消 ]" 按钮
    And 元数据窗口期间任务列表无新任务、下载槽位不变（会话非注册表任务，D123①/D134⑤）
    And 元数据窗口模态期间主界面按键不响应（按 A 命令窗口不可打开——浮层优先独占消费按键，D134②；会话域判重谓词为实现护栏 meta.rs magnet_session_active，UI 不可达，D134① v1.4 修订）
    When 按 Esc（或点 [✗] / 点 [ 取消 ]）
    Then 元数据窗口关闭、无任务创建、任务列表与注册表无痕迹（会话连接断开、DHT/tracker/PeX/LSD 会话活动停止）
    And 再按 H 帮助 / A 命令窗口等主界面操作恢复可用（模态链释放）
    When 元数据就绪（SHA-1 对账 btih 通过）
    Then 元数据窗口自动关闭且「添加任务：BT」对话框打开（模态链连续焦点转移，D134⑥；详 17-magnet-task-03）

    Examples:
      | infohash                                   |
      | 08ada5a7a6183aae1e09d831df6748d566095a10   |

  Scenario: 17-magnet-task-03 BT 对话框磁力确认（元数据就绪后）
    Given 「添加任务：BT」对话框已由元数据就绪打开（种子行 = <magnet>，元数据 SHA-1 对账已通过）
    Then 种子行预填 <magnet> 且只读（编辑锁——文件树/校验态绑定该 btih，D122①/D134③）
    And 文件树按元数据 info 字典生成真实树（目录收拢 ▸、默认全选 D49，与 .torrent 来源全同构）
    And trackers 输入框预填 = 磁力 tr 参数逐行（URL 解码，可编辑）
    And .torrent 路径臂手改种子行为磁力形态不可达（种子行只读；.torrent 来源对话框手输磁力 → toast `⚠ 请输入种子文件路径`，D134③）
    When 按 Enter 确认（立即下载）
    Then 「至少选一」校验照常（元数据真实树，磁力豁免退役）、对话框关闭
    And toast `✓ 已添加任务 #<id>: <name>（BT，已选 <k>/<n> 文件）`（name = 元数据 info.name，重名 .1 递增，D50 同源）
    And 任务列表出现 BT 任务（徽标 [下载中]）且文件全选下载推进（任务创建即元数据就绪态，无元数据阶段，D123①）
    When 仅按 [ 仅添加 ] 确认
    Then 任务创建为 ⏸ 已暂停（空格直接进入下载——无元数据获取臂，D122③）
    When 点 [ 取消 ]（或 [✗] / Esc）
    Then 元数据丢弃、无任务创建、返回主界面（D122④）
    And 磁力判重：btih（小写）命中注册表任一既有任务（BT/磁力）→ 「错误」窗口 `该链接的任务已存在`（D121⑥）

    Examples:
      | magnet                                                                                             |
      | magnet:?xt=urn:btih:08ada5a7a6183aae1e09d831df6748d566095a10&dn=ubuntu-24.04.2-desktop-amd64.iso   |
      | magnet:?xt=urn:btih:08ada5a7a6183aae1e09d831df6748d566095a10&tr=http%3A%2F%2Ftracker.example%2Fann |

  Scenario: 17-magnet-task-04 元数据获取端到端（会话级）
    Given 元数据会话运行中（btih = fixture seeder 种子 infohash）且 use_dht=true（DHT values 含 seeder）
    Then 候选来源四通道并行：tracker announce（tr= 与 config trackers）/ DHT get_peers values / PeX / LSD（会话 btih 视为本端活跃兴趣，D134⑤）
    And 会话连接不进并发 panel 与 trackers 窗口计数（任务未创建；可观测面 = 元数据窗口 `连接 peer <c> 个`，D134⑤）
    And 对建立连接且握手声明 ut_metadata 的 peer 发送 ut_metadata request（msg_type=0，piece 0 起，每片 16 KiB）
    And 收 data（msg_type=1）按分片组装 info 字典字节（total_size 随首片校验）
    And 组装完成 SHA-1(info 字节) == btih → 元数据就绪：元数据窗口关闭 + BT 对话框打开（FR-03-03④）
    And 确认后下载推进至完成（产物字节与元数据一致）并转做种（FR-02-23 既有口径）
    When fixture peer 对 metadata piece 回 reject（msg_type=2）
    Then 该 peer 本轮拉取结束、下一轮重试（不失败不断连）
    When fixture peer 回 data 但 SHA-1(info) != btih
    Then 组装结果丢弃重新拉取（防恶意元数据，FR-03-03④；窗口保持）

    Examples:
      | infohash                                   |
      | 08ada5a7a6183aae1e09d831df6748d566095a10   |

  Scenario: 17-magnet-task-05 元数据进度与无 peer 稳态
    Given 元数据会话运行中且元数据 total_size = <total>（n = ⌈total ÷ 16 KiB⌉）
    Then 元数据窗口状态行显示 `连接 peer <c> 个 · 元数据 <k>/<n> 分片`（k 随 data 帧增长）、进度条 = 分片完成度（D123②）
    When 全部来源无 peers（tracker 不可达 + DHT 无 values + 无连接）
    Then 状态行显示 `正在发现并连接 peer…` + 空进度条（v1.2 同步——八轮 conns=0 文案 established 口径，D123③；每 30s 重新 DHT 查询轮 + tracker 周期照常）
    And 无超时不失败（持续重试直到用户关闭——qBt stalled 无超时同构，D134④）
    And 关闭窗口 = 唯一退出通道（关闭后终止本次下载任务的创建，操作者钦定）

    Examples:
      | total  | n |
      | 65536  | 4 |

  Scenario: 17-magnet-task-06 磁力任务持久化与全交互做种联动
    Given 磁力 <stage>（任务态 = 对话框确认后创建）
    When 会话期间退出 ezr（Q 优雅退出 / kill -9）
    Then 会话不持久化（无注册表痕迹、重启后需重新添加磁力链，D124①）
    When 任务已创建后退出 ezr（Q 优雅退出）并重新启动
    Then 磁力任务恢复且不重新拉取（info b64 随注册表持久化，按 .torrent 任务同链路重建 piece 映射——任务建时元数据已就绪，D124②）
    And 已暂停磁力任务恢复后保持 ⏸ 已暂停（空格直接进入下载）
    Then 全交互可用（与 .torrent 任务同构）：<interactions>
    And T trackers 窗口显示 tr= 参数行（来源 = 磁力 tr=，与 config trackers/announce-list/手输合并去重——FR-02-16 三来源扩四来源）
    And 做种侧：其他客户端（fixture leecher）以磁力方式连接本端做种任务 → 本端 extended handshake 上报 ut_metadata + metadata_size → 对 ut_metadata request 回 data（FR-02-18 既有口径，磁力任务与 .torrent 任务同构）

    Examples:
      | stage  | interactions                                                              |
      | 下载中 | M 修改（文件树已就绪）/ T trackers / B 断开 / P pieces（真实四态）/ 空格暂停恢复 / Ctrl+R 热加载共存 |
      | 做种中 | 做种统计行/SR/LT 既有形态 / seed_exit_rule 适用 / D 删除含文件删除臂        |

  Scenario: 17-magnet-task-07 ezr-demo 磁力演示臂（期号 03 v1.1，FR-03-14④）
    Given ezr-demo 运行（演示模式假数据驱动）
    When demo 命令窗口输入演示磁力 <demo_magnet> 后确认
    Then demo 命令窗口关闭且出现同构「获取元数据」演示窗口（标题/种子行/状态行/进度条/提示行/[ 取消 ] 结构同产品，演示假数据如 `连接 peer 3 个 · 元数据 2/4 分片`）
    And 演示假进度推进至就绪 → 演示窗口关闭且演示「添加任务：BT」对话框打开（真实口径结构 + 演示数值，文件树演示树）
    When 关闭演示元数据窗口（[ 取消 ] / [✗]）
    Then 演示流程终止、不建演示任务（与产品关闭终止语义同构，FR-03-14④）

    Examples:
      | demo_magnet                                                                                       |
      | magnet:?xt=urn:btih:08ada5a7a6183aae1e09d831df6748d566095a10&dn=ubuntu-24.04.2-desktop-amd64.iso  |

  Scenario: 17-magnet-task-08 v2-only 磁力 urn:btmh（期号 03 v1.3，coder 20261219 轮二行为面回补）
    Given ezr 以干净环境启动（独立 HOME）且本地 BT fixture 含 v2-only 种子 seeder（info dict 含 file tree 与 piece layers，v2-only 无 v1 字段；seeder 支持 ut_metadata 响应同 17-magnet-task-04）
    When 命令窗口输入 <btmh_input> 后按 Enter
    Then <btmh_outcome>（分流臂语义同 17-magnet-task-01，btmh 行判据见其 Examples v1.3 行）
    And 磁力臂打开「获取元数据」窗口且种子行显示 btmh 磁力原文（所见即所输，v1 同构）
    And 元数据窗口期间任务列表无新任务、下载槽位不变（会话非注册表任务，D123①）
    When 元数据就绪（对账分派：btv2 在场 → sha256(info 字节) == btv2 且 sha256 截断 20 字节 == btih，digest_matches 双对账；SHA-1 对账臂仅 v1 磁力适用）
    Then 元数据窗口关闭且「添加任务：BT」对话框打开（种子行 = btmh 原文只读、文件树 = v2 真实树默认全选 D49）
    When 按 Enter 确认
    Then 任务创建即就绪态（name = info.name；判重 btih = sha256 截断小写；注册表持久化 magnet 原文/btih/info b64——与 v1 磁力同构，D124②）
    And 下载推进至完成（产物逐字节一致）并转做种（FR-02-23 既有口径）
    And 同 btmh 链再次经命令窗口输入 → 「错误」窗口 `该链接的任务已存在`（btih 小写判重，任务域可观测；会话域谓词为实现护栏——D134① v1.4）

    Examples:
      | btmh_input                                                                                            | btmh_outcome                           |
      | magnet:?xt=urn:btmh:12200e8f3b8ba7a26a2ed3b0e0e8e0e5e8e0a1b2c3d4e5f60718293a4b5c6d7e8f90&dn=v2.iso     | 打开「获取元数据」（btmh 磁力臂）         |
      | magnet:?xt=urn:btmh:12200e8f（不足 64 hex）                                                            | 「错误」窗口 消息 `无效的磁力链`         |
