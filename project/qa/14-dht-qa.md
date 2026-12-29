# QA 套件 · 14-dht DHT 网络发现（期号 03，v1.0 新建 / v1.1 裁决落实轮修订 / v1.2 引导查询措辞修订）

> **v1.2 修订（specifier 遗留收口轮 20261224，phase-03 v1.10）**：**QA-DH-01 引导帧族措辞对齐 runner 观察载体定案**（coder 20261224 轮 handoff 受限口径登记④销项）——判据与前置中「ping」措辞退役改「引导查询 find_node（y=q q=find_node a.target=本端 node id）」：实现 dht.rs bootstrap() = KrpcQuery::FindNode(self_id)、lt 2.1.3 node::bootstrap 同构（node.cpp L200 区）、BEP-5 合规，runner 观察载体 20261222 专项轮已按 find_node 帧族定案收账（runner 实跑 7P/0F/0S 承载即新措辞）；判据语义零变更（帧族计数口径不变）、产品零改动、runner 零改动。规格三层同步：phase-03 FR-03-04② + features/14 v1.3 场景 01。
> **落地注（libtorrent 2.1.3 对照审计轮 20261222-3，six-pack/coder 操作者钦定执行）**：**DHT nodes 线序再翻正**——BEP-5/32 compact node info 线序 = **id(20B) 先、addr 后**（lt 2.1.3 `write_nodes_entry`/`read_node_endpoint` 双函数锚；20261222-2 落地注「addr+port 先」为误判，该轮把产品与 fixtures 一并写反，本轮连带翻正 fixture 三处：suite_dht 147 引导响应注入 / 543 DH-06 采样响应注入 / 284 find_node 响应解析），产品 compact_nodes/compact_nodes6/parse_nodes/parse_nodes6 四函数同轮翻正 + 分族过滤（v4 键零 v6 条目）；**节点回应族对齐 lt write_nodes_entries**：缺省按查询到达族回单键、`want`（n4/n6）逐所请族回键（find_node/get_peers/sample_infohashes 三处理器统一）。DH-02/DH-06 判据行文本不变（「26B 紧凑条目含可达节点」语义在正确线序下同承载），套件收账 7P/0F/0S 恒等。
> **落地注（S 账长期项专项轮 20261222 二轮，six-pack/coder 操作者钦定执行）**：DH-03-ANNOUNCE-ROUND2 与 DH-06 双臂升级 P——产品新增时间注入通道 EZR_TIME_SCALE（D169：DHT/LSD 周期调度阈值按 1/scale 缩放，合法域 [1.0,86400] f64，默认 1.0 行为零变化；超时/重试/限速不缩放）+ **潜伏缺陷修复**：sample interval=1800 让步符号反置（原回填 last_sample=now-(iv-900) 臂下一轮立即到期——让步语义应前移 last_sample=now+scaled(iv-900)，≥900s 观测此前不可行故从未暴露）。DH-03 收账 EZR_TIME_SCALE=45：announce ≥3 轮（首轮 + 恢复即时轮 + 周期轮）、末两轮间隔 ≥18s 实测；DH-06 收账 EZR_TIME_SCALE=60：首轮采样 15s、interval=1800 让步重采样间隔 ≥29s 实测、采样响应 nodes 入路由表（第二节点被查询）、samples 零自动建任务；fixture 采样响应 nodes 注入按 BEP-5 wire 序（addr+port 先、node id 后——上轮 compact_nodes 翻正同源）。套件收账 7P/0F/0S。
> **落地注（runner 臂专项轮 20261222，six-pack/coder 操作者钦定执行）**：QA-DH-01–07 已落 runner 臂 （project/qa/runners/suite_dht.py + mini_dht_node.py 全量 fixture，收账 P=6 F=0 S=2）。观察载体定案：引导查询按 find_node 帧族计数（BEP-5 合规，bootstrap 实现 = KrpcQuery::FindNode）；DH-01③ 启动警告随产品修复落地（坏域名条目启动警告，libtorrent/src/dht.rs unresolvable_entry_warnings）；DH-03 首轮 announce_peer 与暂停停宣告 P 实测、DH-06 采样臂与 DH-03 重宣告二轮臂 S（沙箱前台 ≤600s 调用上限 + 进程组跨调用回收，ANNOUNCE/SAMPLE_INTERVAL_SECS=900 编译期常量无注入通道，判据内嵌）。

> 对应规格：`project/features/14-dht.feature`（7 场景）。
> 需求依据：`project/mission/phase-03.md` FR-03-04/05/06/11、D125/D126/D131（BEP 5/32/51 原文核证；
> v1.1 二轮裁决 D125 改按 qBt/libtorrent RC_1_2 源码核证——锚点见 phase-03.md D125 依据列）。
> 行为口径：进程级 DHT 模块——UDP 复用 listen_port（双栈）、dht_entries 引导（仅启动一次不周期重试，
> D125⑦）、KRPC 四查询、路由表（K=8 桶/维护 tick 5s + 表自刷新 10 分钟/good·bad 分类/max_fail_count=20 剔除）、
> get_peers 迭代查找（α=5）喂任务与元数据会话候选（来源 DHT）、
> announce_peer（token/implied_port）周期 15 分钟（v1.2 补证修订：lt RC_1_2 settings_pack.cpp SET(dht_announce_interval, 15 * 60) + libtorrent.org settings 参考 900s 默认——原「每 10 分钟」口径退役）；BEP 32 双栈对称（nodes6/values6）；
> BEP 51 全局采样 15 分钟（ezr 自定义——lt 客户端无周期采样；样本仅入节点表不自动建任务）；DHT UDP 流量不计任务/全局限速；
> use_dht=false 零 KRPC 流量；查询短超时 1s + 主超时 15s 不重发（lt rpc_manager 同构，D125④）；
> 限频 5 pkt/s 封禁 300s + 响应出站 8 KB/s（lt dht_settings 同源，D125⑨）；UDP 载荷 > 64 KiB 丢弃。
> 端到端 UI/网络层验证：按键注入 + 画面断言 + fixture DHT 节点 KRPC 日志对账（引导查询/
> 迭代查找/announce_peer/采样逐帧对账，状态列与窗口 [DHT] 行计数交叉核对）。
> **立项注（specifier 20261221 同窗更长行裁决轮，操作者 chat 选择题面板裁决「立项」；流程立项注，无判据改动不递增文档版本）**：本套件 QA-DH-01–07 七用例 runner 臂可执行化专项轮已立项——补独立 runner 臂（suite_dht.py 形态）与实跑验证归操作者届时显式启动的 QA/coder 专项轮；本表用例行（操作/通过判据）仍为规格权威，可执行化观察载体设计沿 QA-PC-15 先例（QA 终验轮 20261221）在专项轮内定案，验收 = runner 实跑全绿。——**立项已结案（specifier 20261229-4 同族四处回填轮）**：runner 臂已落地实跑绿（suite_dht.py，QA-DH-01–07 七用例 7P/0F/0S——coder 20261229-2 轮受影响套件实跑账），验收判据达成，本注转历史沿革。

## 环境前置

- 伪终端驱动：按键注入、画面捕获、toast/浮层断言；独立 HOME；终端 120×44。
- **新 fixture：mini_dht_node.py**（本套件登记，QA 轮实现）——本地 UDP KRPC 响应器（默认端口
  17907，夹具专用段沿 17901–17906 顺延）：可编程响应（ping/find_node/get_peers/announce_peer/
  sample_infohashes）、记录全部入站查询（t/y/q/a/r 逐帧）与出站响应、支持 values/nodes/nodes6/
  values6/token/samples 注入、支持静默模式（超时模拟）与超大载荷模式（65 KiB）。
- 状态对账口径：fixture KRPC 日志与 ezr DHT 端口出站帧逐帧对账（引导查询帧数 = 条目数——
  帧族 find_node（v1.2 措辞定案，target=本端 node id）、迭代查找轮帧、announce_peer token 字段非空）；
  倒计时/周期容差 ±2s 采样差属正常。

## 用例

| 用例 | 场景 | 操作 | 通过判据 |
|---|---|---|---|
| QA-DH-01 | 14-dht-01 | 四组配置矩阵各启停一轮：①默认 use_dht=true + 单条目 127.0.0.1:<dht_port>；②dht_entries=[]；③坏域名+可达条目双条目；④use_dht=false；另重启进程验证 node id 变化 | ①UDP listen_port 监听 + fixture 收到 1 帧引导查询 find_node（y=q q=find_node a.target=本端 node id，v1.2 措辞定案）+ 节点入路由表；②零出站查询；③可达条目引导查询 find_node、坏域名零帧且启动警告含坏域名；④DHT 不启动零 KRPC；重启后出站帧 id 字段更换、同进程内稳定 |
| QA-DH-02 | 14-dht-02 | fixture 按 8 臂脚本与 ezr DHT 端口交互（ping/find_node/get_peers 有·无 peer/announce_peer 合法·token 非法/未知查询/超时/超大载荷/非 bencode） | 逐臂对账：响应 y=r 含本端 id（20B）；find_node 回 nodes（26B 紧凑）；get_peers 回 values（6B 列表）+token 或 nodes+token；token 非法 → 错误 [203]；未知查询 → [204, "Method Unknown"]；1s 短超时放开槽位续等、15s 无响应计一次失败且不重发（fixture 观测单事务单帧，v1.1 D125④）；65 KiB 与非 bencode 静默丢弃无崩溃 |
| QA-DH-03 | 14-dht-03 | fixture DHT 注入 1 个持有 infohash 的 seeder（values 可达）→ 添加 .torrent 任务（infohash 对应 fixture seeder 种子）→ 观察下载全链路 + tracker 窗口/并发 panel | 迭代查询命中 values → 候选入池 → 连接建立（并发 panel 旗标含 H）→ announce_peer（token 合法、port=listen_port）被 fixture 观测 → 下载完成产物字节一致；任务存活期每 15 分钟重宣告（D125⑥ v1.2 补证修订，fixture 观测 ≥2 轮）；暂停任务后不再宣告 |
| QA-DH-04 | 14-dht-04 | 全局限速 64 KiB/s + 任务级限速生效（速率贴住设定值）期间保持 DHT 活跃（引导/查找/宣告并发） | 任务 TCP 数据面速率贴住 64 KiB/s 设定值、DHT UDP 抖动不钳制任务速率；DHT 帧流量与任务限速配额独立（fixture 日志帧数不随限速下降） |
| QA-DH-05 | 14-dht-05 | 双栈环境（IPv6 loopback 可用）启 ezr + fixture IPv6 DHT 节点（nodes6/values6 注入）；单栈环境（禁 IPv6）复跑 | 双栈：IPv4/IPv6 两个 UDP socket 绑定同端口号、nodes6/values6 解析入表/候选（IPv6 peer 连接沿既有 IPv6 连接口径）、IPv6 节点查询走 IPv6 socket；单栈：IPv6 臂静默省略无警告、IPv4 面不受影响 ；v6 出站经共享 UDP gate 族路由（V6ONLY 同端口共存）与隧道三态一致（v1.1：FR-03-05 v1.1/phase-04 FR-04-04/05） |
| QA-DH-06 | 14-dht-06 | 运行 ≥16 分钟（或时间注入加速采样节拍）观察 sample_infohashes；fixture 响应含 nodes/samples/interval=1800 | fixture 收到采样查询（{id, target}）；响应 nodes 入路由表、samples 记录但**零自动建任务**（任务列表无新任务）；interval=1800 > 全局节拍时对该节点按 1800s 让步（fixture 观测重采样间隔） |
| QA-DH-07 | 14-dht-07 | use_dht=false 添加 .torrent 与磁力任务各一（PeX/LSD fixture 在位）→ 全程抓包/日志；Ctrl+R 翻转 use_dht | 零 KRPC 出站帧、零 announce_peer；任务 peers 仅 tracker/PeX/LSD 通道；trackers 窗口 [DHT] 行 = 停用；Ctrl+R 后运行中进程不热启 DHT（C 类需重启语义，新进程生效） |

## 通过准则

- 全部用例结果记 P（通过）/ F（失败）/ S（受限跳过）；S 必须内嵌环境判据文案（如单栈环境无
  IPv6 时 QA-DH-05 单栈臂记 S 并附探测证据）。
- fixture 对账三口径：KRPC 帧字段级（t/y/q/a/r 逐帧）+ 周期节拍（±2s 容差）+ 路由表/候选池
  行为面（入表/入池/连接）。
- 联合回归：QA-DH-07 与 QA-PL-05（PeX/LSD 关闭面）、QA-MG-03（磁力元数据获取链路）联合——
  DHT 关闭不影响其余通道独立可用。
- mini_dht_node.py 行为规格以本套件环境前置为准；fixture 端口 17907 与既有夹具段不冲突。
