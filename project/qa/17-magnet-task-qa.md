# QA 套件 · 17-magnet-task 磁力元数据获取会话与任务端到端（期号 03，v1.0 新建 / v1.1 裁决落实轮修订 / v1.2 十三轮后规格面同步轮修订 / v1.3 spec 后补债收口二轮修订 / v1.4 磁力判重可达性裁决轮修订）

> 对应规格：`project/features/17-magnet-task.feature`（8 场景）+ `features/06-cmd-window.feature`
> 期号 03 修订（磁力分流）+ `features/07-add-bt.feature` 场景 07（磁力确认对话框层）。
> 需求依据：`project/mission/phase-03.md` FR-03-01/02/03/14、D121–D124/D134（D53 解封；FR-02-12/20
> 退役条款本期承接复活；QA-AB-07 判据由 QA-MG-02/03 承接）。
> **v1.2 同步注（specifier 20261217，phase-03 v1.3 联动）**：①元数据窗口 64×9 → **69×9**（操作者
> 20261215 钦定 +5，产品与 demo 同构，D123②/D134⑧）；②状态行 c = **已握手（established）连接数**
> （八轮口径，D123② 补定义）；③零连接态文案 = **`正在发现并连接 peer…`**（八轮 conns=0 文案改版，
> 产品守卫锁定；demo 镜像零连接文案与 docs 几何仍沿旧形态，同步归下一 coder 轮 FR-03-14⑤ demo
> 面——handoff 待办登记）。
> **v1.3 回补注（specifier spec 后补债收口二轮 20261220，phase-03 v1.6 联动）**：v2-only 磁力链
> （`magnet:?xt=urn:btmh:1220<64hex>`，coder 20261219 轮二落地）入套件——QA-MG-08 新增；
> 分流扩臂（btmh 臂/裸 64hex 落「暂不支持该类型的链接」臂/非法变体）记 QA-MG-01 扩面执行，
> 对账分派 sha256 双对账（sha256(info)==btv2 ∧ 截断==btih）、判重 btih = sha256 截断小写。
> **v1.1 二轮裁决重设计（操作者 20261214：D123①）**：命令窗口磁力确认 → 「获取元数据」窗口
>（可关闭，关闭后终止本次下载任务的创建）→ 元数据就绪 → 「添加任务：BT」窗口（后续流程和界面
> 同现有 bt 下载）——获取元数据没有创建下载任务、无「下载中」状态；元数据窗口同步进 ezr-demo。
> v1.0 的「任务明细行元数据 k/n」「文件树占位」「✓ 任务已添加: toast」「至少选一磁力豁免」
> 判据随重设计全部退役。
> 行为口径：命令窗口磁力一等公民（magnet 臂 → 元数据窗口 / 裸 40 位 infohash 补头预填 / 非法磁力
> 「错误」窗口第四臂 `无效的磁力链` / 磁力判重 btih 小写含会话域）；获取元数据窗口（模态 69×9（v1.2 同步）、
> 种子行只读、状态行/进度条、关闭终止、就绪转对话框）；BT 对话框磁力确认（种子行只读、真实文件树
> 默认全选、tr 预填、确认 toast .torrent 口径、取消丢弃、判重）；磁力任务端到端（四源候选 +
> BEP 9 拉取侧 16 KiB 分片组装 + SHA-1 对账 btih + 确认建任务即就绪态 + info.name 命名 +
> 注册表持久化 magnet/btih/info b64、会话不持久化）。
> 端到端验证：按键注入 + 画面断言 + fixture 对账（tracker announce / mini DHT values /
> ut_metadata 分片帧 / 产物字节 SHA-1）。

## 环境前置

- 伪终端驱动 + 独立 HOME + 终端 120×44；本地 BT fixture 四件套（HTTP/UDP tracker + seeder
  peer + /tmp/qatorrents）；**mini_dht_node.py**（同 14-dht-qa，get_peers values 注入 seeder）；
  seeder peer 支持 ut_metadata 响应（做种侧 FR-02-18 既有口径）+ 可编程 reject/坏 data 模式。
- 磁力样例：fixture seeder 种子 infohash = 08ada5a7a6183aae1e09d831df6748d566095a10（示例用，
  实际以 fixture 生成为准）；dn/tr 样例含 URL 编码形态（`tr=http%3A%2F%2F…`）。
- 对账口径：ut_metadata 帧（msg_type/piece/total_size）逐帧 + 分片 SHA-1 + 元数据窗口显示面
  （状态行 c/k/n、进度条）+ 任务名/文件列表显示面 + 注册表条目（magnet 原文/btih/info b64）落盘核对
  + 会话无痕核对（关闭/退出后注册表零条目）。

## 用例

| 用例 | 场景 | 操作 | 通过判据 |
|---|---|---|---|
| QA-MG-01 | 17-magnet-task-01 | 命令窗口输入 6 臂样例（magnet 完整 / 裸 40 位大写 hex / 无 xt / xt 非 btih / infohash 非 40 hex / ftp://）各一轮；多行首行磁力；磁力确认后任务已建态重复输入同 btih 不同 dn（v1.4：会话进行中态按模态设计 UI 不可达，移出本用例——模态阻断臂归 QA-MG-02） | magnet → 「获取元数据」窗口种子行显示原文；裸 40hex → 种子行显示补头后完整 magnet；三非法磁力 → 「错误」窗口 `无效的磁力链`（不开元数据窗口）；ftp → `暂不支持该类型的链接`；多行 toast 仅处理首行且磁力臂生效；同 btih 重复（任务态）→ `该链接的任务已存在`（btih 小写判重，任务域可观测——D121⑥/D134①；会话域谓词为实现护栏 UI 不可达，D134① v1.7） |
| QA-MG-02 | 17-magnet-task-02 | 元数据窗口全形态：几何/标题/种子行 wrap 只读/状态行/进度条/提示行/[ 取消 ]/[✗]；会话期任务列表与槽位观察；模态阻断臂（v1.4：元数据窗口期按 A/H 等主界面键无响应、命令窗口不可打开——浮层独占消费按键，D134②；原「同 btih 二次输入判重」臂退役为实现护栏不可达臂）；Esc/[✗]/[ 取消 ] 三通道关闭；就绪焦点流（窗口关闭 + BT 对话框打开） | 69×9 模态居中（v1.2 同步）、标题 ` 获取元数据 ` + [✗]；种子行 word wrap 2 可视行只读（磁力原文/补头后 magnet）；状态行 `连接 peer <c> 个 · 元数据 <k>/<n> 分片`（c = 已握手连接数、k 随 data 帧增长，v1.2 口径）；进度条 = 分片完成度；提示行 DIM `关闭窗口将终止本次任务创建`；任务列表无新任务、槽位不变（D123①）；模态阻断：窗口期主界面按键无响应（D134②——会话域判重谓词 = meta.rs magnet_session_active 实现护栏，D134① v1.7 UI 不可达）；三通道关闭均终止会话（连接断开、无注册表痕迹）；就绪 → 窗口关 + BT 对话框开（D134⑥） |
| QA-MG-03 | 17-magnet-task-03 | 就绪对话框确认层：种子行只读断言 / 真实树默认全选 / tr 预填 / 立即下载确认（toast 与任务态）/ 仅添加 / 取消臂 / 判重臂 | 种子行只读（键入不改变内容）= 本轮磁力（裸 40hex 臂 = 补头后 magnet，D121② 贯穿）；文件树 = 元数据真实树（目录收拢 ▸、默认全选 D49）；trackers 预填 = tr 逐行；确认 → toast `✓ 已添加任务 #<id>: <name>（BT，已选 <k>/<n> 文件）`（name = info.name，重名 .1 递增）、任务 [下载中] 全选下载（无元数据阶段）；仅添加 → `⏸ 已添加任务 #<id>: <name>（BT，<k>/<n> 文件，已暂停，按空格开始）`（空格直接下载）；取消 → 无任务无注册表条目；判重 → 错误窗口 `该链接的任务已存在` |
| QA-MG-04 | 17-magnet-task-04 | 元数据会话运行（DHT values 含 seeder + tracker 可达）：观察四源候选、ut_metadata 帧、组装校验、就绪转对话框、确认后下载完成全链路；reject 臂；坏 data（SHA-1 不匹配）臂 | 四源并行喂候选（tracker/DHT values/PeX/LSD 各 ≥1 候选 fixture 侧可观测；会话连接不进并发 panel 与 trackers 窗口计数——D134⑤）；ut_metadata request 分片帧（msg_type=0、piece 0 起、16 KiB）；data 组装 → SHA-1(info)==btih → 窗口关 + 对话框开；确认后正常下载至完成（产物字节与元数据一致）转做种；reject → 本轮结束下轮重试不断连；坏 data → 丢弃重拉窗口保持 |
| QA-MG-05 | 17-magnet-task-05 | 元数据 total_size=65536（n=4）窗口状态行/进度条观察；全源无 peers 稳态（tracker 停服 + DHT 空表 + 无连接）观察 ≥2 分钟 + 30s 重试帧对账；稳态中关闭窗口 | 状态行 `连接 peer <c> 个 · 元数据 <k>/<n> 分片`、进度条随 k 推进；无 peers → `正在发现并连接 peer…` + 空进度条（v1.2 同步——八轮 conns=0 文案 established 口径，D123③；无超时不失败，D134④）；fixture 观测 30s 周期 DHT 查询轮 + tracker 周期照常；关闭窗口 = 唯一退出通道（关闭后无会话残留） |
| QA-MG-06 | 17-magnet-task-06 | 会话中 Q 退出 / kill -9 重启（无痕核对）；任务确认创建后 Q 退出重启（恢复不重拉 + 注册表核对）；任务三态全交互（下载中：M/T/B/P/空格/Ctrl+R；做种中：SR/LT/exit rule/D 删除含文件删除臂）；T 窗口 tr 来源行；做种侧 fixture leecher 磁力拉取元数据 | 会话退出无注册表痕迹（重启后需重新添加，D124①）；任务恢复不重拉（info b64 重建、直接下载续传、无 ut_metadata request 帧发出）；注册表含 magnet 原文 + btih + info b64 字节级核对（无 dn 独立字段，D124②）；全交互与 .torrent 任务同构（各臂既有判据复用：QA-MB/QA-TW/QA-BE 对应用例判据）；T 窗口含 tr= 参数行（四来源合并去重）；做种侧：fixture leecher 磁力连接 → 本端握手上报 ut_metadata + metadata_size → request 回 data（分片对账） |
| QA-MG-07 | 17-magnet-task-07 | ezr-demo 演示臂：demo 命令窗口输入演示磁力 → 观察「获取元数据」演示窗口（结构/假数据）→ 假进度就绪转演示 BT 对话框；关闭演示窗口臂 | demo 演示窗口结构与产品同构（标题/种子行/状态行 `连接 peer 3 个 · 元数据 2/4 分片` 演示假数据/进度条/提示行/[ 取消 ]，FR-03-14④）；假进度就绪 → 演示对话框打开（演示树）；关闭演示窗口 = 终止演示流程不建演示任务（与产品语义同构）；demo 守卫单测含元数据窗口断言 |
| QA-MG-08 | 17-magnet-task-08 | v2-only 磁力（v1.3 新增，fixture = v2-only 种子 seeder + ut_metadata 响应）：btmh 链经命令窗口 → 元数据窗口（种子行 btmh 原文）→ sha256 双对账就绪 → BT 对话框（种子行 btmh 原文只读、v2 真实树全选）→ 确认下载完成转做种 → 同链判重；非法 btmh 变体臂（不足 64 hex / multihash 前缀非 1220）与裸 64hex 臂（`暂不支持该类型的链接`）随 QA-MG-01 扩面执行 | btmh 臂全程同 v1 磁力形态（窗口/对话框/任务创建即就绪态 D123①）；对账 = sha256(info 字节)==btv2 ∧ sha256 截断 20 字节==btih（digest_matches 分派锚，SHA-1 对账臂不适用）；判重 btih = sha256 截断小写（任务域 + 会话域）；注册表持久化 magnet 原文/btih/info b64（D124②）；产物逐字节一致；非法变体 → `无效的磁力链`、裸 64hex → `暂不支持该类型的链接`（不进磁力臂） |

## 通过准则

- 全部用例结果记 P/F/S；S 内嵌环境判据。
- QA-AB-07（qa/07-add-bt-qa.md）复活口径：其磁力确认层判据由 QA-MG-02/03 承接执行（同一场景
  07-add-bt-07），QA-AB-07 行记 P 并注记「期号 03 v1.1，判据 = QA-MG-02/03」——两套件对同一
  场景的执行合并记一次，不重复执行。
- 联合回归：QA-MG-01 与 QA-CW-08（错误窗口四臂文案）、QA-MG-04 与 QA-DH-03/QA-PL-02
  （候选来源链路）、QA-MG-06 与 QA-BE-07（做种侧 ut_metadata）、QA-MG-07 与 demo 守卫单测交叉对账。
- 显示容差：元数据窗口状态行 k/n 与 fixture data 帧计数同帧口径；就绪焦点转移（窗口关 + 对话框开）
  容差 ±1 tick；30s 重试轮 fixture 帧计数容差 ±2s 采样差。
