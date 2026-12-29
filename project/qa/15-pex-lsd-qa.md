# QA 套件 · 15-pex-lsd PeX 与本地发现（期号 03，v1.0 新建 / v1.2 spec 后补债收口轮修订 / v1.3 遗留裁决轮定案注）
> **落地注（S 账长期项专项轮 20261222 二轮，six-pack/coder 操作者钦定执行）**：LSD 多播网络面臂升级 P——本沙箱多播实测可达（v1.3 永久 S 的环境前提变化：join+send 钉定同一具体接口即双向可达，默认路由/ANY 形态不可达；六形态探针见 scripts/multicast_probe.py）。产品 lsd.rs 按 lt RC_1_2 lsd.cpp 同源修正（D171）：LSD socket 绑 LSD_PORT 6771+SO_REUSEADDR（原绑 0 临时端口——真实网络收不到发往 6771 的 BT-SEARCH）+ 逐接口 join（if-addrs 枚举）+ 出站逐接口钉定（IP_MULTICAST_IF per send）+ 显式 loop(true) + TTL 32 + **pump 非阻塞**（原阻塞 recv 首轮即死锁服务线程——register 不消费/tick 重宣告永不运行，单测只直调 on_packet/tick 从未暴露）+ **自指过滤 D172**（BT-MSG 候选面：本机接口 IP ∧ announce_port——原无过滤，loop 回送确定化后会拨自己；置于 dedup 之前防自指应答占用 (ih,src) 键压制同机成员 60s）。PL-04 收账 P：BT-SEARCH 格式逐行/启动即宣告/BT-MSG 单播应答/候选入池建连旗标 L + [LSD] 行计数 1/同源 60s 去重 + 异源重新接纳/暂停停宣告 + 恢复重宣告（EZR_TIME_SCALE=15 加速 300s→20s）/private 零宣告；fixture mini_lsd_member 升级（SIOCGIFADDR 枚举逐接口 join、常驻 TX socket 临时端口发 BT-SEARCH——规避同机 6771 单播「最后绑定者得」歧义、BT-MSG 多播宣告、tx 读取线程）。PL-02 本地网段臂 S 沿袭（沙箱无非本地对端）。套件收账 5P/0F/1S。
> **落地注（runner 臂专项轮 20261222，six-pack/coder 操作者钦定执行）**：QA-PL-01–05 已落 runner 臂 （suite_pex_lsd.py + mini_pex_peer.py/mini_lsd_member.py，收账 P=5 F=0 S=2）。观察载体定案：PL-04 LSD 网络面臂 运行时多播探针不可达记 S（v1.3 永久验收边界沿袭复核：IP_MULTICAST_LOOP=1 发 239.192.152.143:6771，同机 JOIN 成员零收包）；PL-02 本地网段臂 S（沙箱对端全 127.0.0.1，无非本地对端构造承载）；ut_pex 逐字段对账以 mini_pex_peer 全记账承载（added/added.f/dropped/added6 逐条）。

> 对应规格：`project/features/15-pex-lsd.feature`（5 场景）。
> 需求依据：`project/mission/phase-03.md` FR-03-07/08/11、D127/D128/D131（BEP 11/14 原文核证）。
> **v1.3 定案注（specifier 遗留裁决轮 20261220——操作者指令「自行决策，不要留下遗留问题」；QA 销项轮登记的「LSD 多播端到端沙箱受限（沿袭）」落定）**：**LSD 多播 e2e 拨号臂定案为永久验收边界 S**——沙箱多播 loopback（BEP-14 BT-SEARCH 组播 239.192.152.143:6771 发送）实测不可达（20s 无拨号，销项轮探测证据），QA-PL-04 LSD 臂与 15-pex-lsd-03/04 的多播拨号 e2e 记 S 不追产品根因；LSD 行为面验收以 **fixture 侧帧观测**承载（mini_lsd_member 收发 BT-SEARCH/BT-MSG 逐帧对账 + 候选入池/旗标 L/60s 去重判据，QA-PL-04 判据列已内嵌），与多播能力解耦。规格（features/15 场景 03/04 协议行为面）不动——协议语义正确，受限的只是 e2e 自动化的环境承载。多播能力可用的环境（后续会话/新沙箱）复跑 LSD 臂时按本档既有判据全量执行。
> **v1.2 修订（spec 后补债收口轮 20261219，phase-03 v1.5/FR-03-07 v1.1；实现事实为锚）**：
> added.f 旗标改构建时计算 **0x02 seed | 0x04 uTP | 0x08 holepunch**（0x10 outgoing/0x01
> encryption 不置位——原「0x02/0x10」口径退役；0x80 = lt 内部旗标发送不编码、接收强制屏蔽）；
> 首条全量 cap 50（转口资格过滤）+ 周期增量 added cap **100**；接收守卫四件 = 洪泛环（60s 窗
> 第 10 条断连）/载荷 >500KB 断连/is_local 守卫/dropped 仅移除仍未连接者；候选记录
> supports_utp/supports_holepunch（uTP 拨号与 rendezvous 前置）；PEX 新候选做种态立即补拨。
> 行为口径：ut_pex 经 BEP 10 扩展消息双向交换（m.ut_pex 注册、首条全量 ≤50 + added.f 构建时
> 旗标、增量合并每分钟至多 1 条、dropped 对称（仅仍未连接者）、added6 族 IPv6 对称、
> 收方向宽容解析、不含来源 peer）；LSD 多播 239.192.152.143:6771 + [ff15::efc0:988f]:6771
> （BT-SEARCH 宣告 Port+Infohash ≤5 行/包、启动即宣告 + 每 5 分钟、BT-MSG 单播应答、
> 同源同 infohash 60s 去重）；private 任务 PeX/LSD 全豁免；use_pex/use_lsd 全局开关。
> 端到端验证：按键注入 + 画面断言 + fixture 对端消息日志对账（ut_pex added/dropped 逐条、
> BT-SEARCH/BT-MSG 逐帧）+ 并发 panel 旗标 X/L 与 trackers 窗口 [PeX]/[LSD] 行计数交叉核对。
> **立项注（specifier 20261221 同窗更长行裁决轮，操作者 chat 选择题面板裁决「立项」；流程立项注，无判据改动不递增文档版本）**：本套件 QA-PL-01–05 五用例 runner 臂可执行化专项轮已立项——补独立 runner 臂（suite_pex_lsd.py 形态）与实跑验证归操作者届时显式启动的 QA/coder 专项轮；LSD 多播 e2e 拨号臂沿 v1.3 定案永久 S 不在可执行化范围（QA-PL-04 多播臂按 fixture 侧帧观测承载设计，判据已内嵌）；本表用例行仍为规格权威，可执行化观察载体设计沿 QA-PC-15 先例在专项轮内定案，验收 = runner 实跑全绿。——**立项已结案（specifier 20261229-4 同族四处回填轮）**：runner 臂已落地实跑（suite_pex_lsd.py，QA-PL-01–05 五用例 5P/0F/1S——S = QA-PL-02-LOCALNET 沙箱无非本地对端环境受限沿袭登记，非执行缺口；LSD 多播臂永久 S 按注内定案在范围外），验收达成（P/F 账全绿口径），本注转历史沿革。

## 环境前置

- 伪终端驱动 + 独立 HOME + 终端 120×44；本地 BT fixture 四件套（同 09-bt-engine-qa）。
- **新 fixture ①：mini_pex_peer.py**（端口 17908）——可编程 BT peer：扩展握手（reserved[5]&0x10
  置位、m 字典可配 ut_metadata/ut_pex id）、可发送/解析 ut_pex 消息（added/added.f/dropped/
  added6 族注入）、记录全部收发扩展消息逐帧。
- **新 fixture ②：mini_lsd_member.py**（多播组 239.192.152.143:6771 成员，端口 6771）——加入
  多播组收 BT-SEARCH、可编程回 BT-MSG（Infohash/Port 注入）、记录全部多播/单播帧；沙箱需
  支持多播 loopback（IP_MULTICAST_LOOP 开启；不支持时 LSD 用例记 S 并附探测证据）。
- 状态对账口径：ut_pex 每分钟节拍 ±5s 容差；LSD 5 分钟节拍 ±5s 容差；60s 去重窗口 ±2s。

## 用例

| 用例 | 场景 | 操作 | 通过判据 |
|---|---|---|---|
| QA-PL-01 | 15-pex-lsd-01 | 任务运行 + fixture 对端双向握手（两组：含 2 个其他连接 / 无其他连接）；观察首条与增量 ut_pex；B 断开一连接观察 dropped；含 IPv6 连接用例观察 added6 族；uTP 连接与声明 ut_holepunch 对端的 added.f 字节核对 | 握手 m 含 ut_pex；首条全量 added = 其他活跃连接紧凑列表（≤50、转口资格过滤）+ added.f 构建时旗标（seed=0x02、uTP=0x04、holepunch=0x08；无 0x10/0x01）+ 不含对端自身；增量每分钟 ≤1 条、added cap ≤100、无变化不发；断开进 dropped；IPv6 条目进 added6/dropped6 |
| QA-PL-02 | 15-pex-lsd-02 | fixture 发送 12 臂 ut_pex：added 2 个可达 peer / added.f=0x02 / added.f=0x04（uTP）/ added.f=0x08（holepunch）/ dropped 已断开候选 / dropped 仍连接中候选 / added6 IPv6 / added 含本端地址 / 混入非法长度条目 / 同 peer 双源报告 / 本地网段条目（对端非本地）/ 60s 第 10 条洪泛与 >500KB 载荷（独立连接各一） | 逐臂对账：候选入池（来源 PeX）并建连（旗标含 X）且立即补拨（做种态同口径）；0x02 预标 seed；0x04 记录 supports_utp（出站先试 uTP）；0x08 记录 supports_holepunch（rendezvous 前置）；dropped 仅移除仍未连接者；IPv6 候选入池；自连地址不拨号；非法段忽略合法段照常不断连；双源单候选（旗标 X 与 tracker 来源并存）；本地网段条目忽略连接不断；洪泛第 10 条断连；>500KB 断连 |
| QA-PL-03 | 15-pex-lsd-03 | private=0 与 private=1 两个种子任务分别运行 + fixture 发送 ut_pex；观察握手 m、收发与旗标 | private=0：连接旗标 X、正常收发；private=1：握手 m 不含 ut_pex、零发送、对端消息忽略、候选不入池 |
| QA-PL-04 | 15-pex-lsd-04 | 任务启动/运行/暂停/恢复观察 BT-SEARCH 节拍与格式；fixture 发 BT-SEARCH（匹配 infohash）观察 BT-MSG 应答与候选；60s 内重复宣告；任务数 >5 分包；private 任务臂 | BT-SEARCH 格式逐行对账（Host/Port/Infohash 40 位大写 hex/空行收尾）；启动即宣告 + 5 分钟节拍；暂停停止宣告；BT-MSG 单播应答且候选入池（来源 LSD、旗标含 L）；60s 去重；>5 任务分包轮发；private 零宣告零应答零候选 |
| QA-PL-05 | 15-pex-lsd-05 | use_pex=false 与 use_lsd=false 各启一轮（对端活跃）；观察握手/流量/sticky 行；Ctrl+R 翻转 | use_pex=false：m 无 ut_pex、零收发、PeX 候选不入池、[PeX] 行停用；use_lsd=false：不加入多播组、零 BT-SEARCH/BT-MSG、[LSD] 行停用；翻转 = C 类需重启语义（运行中不热切换） |

## 通过准则

- 全部用例结果记 P/F/S；S 内嵌环境判据（沙箱多播不可用时 QA-PL-04 LSD 臂记 S 附探测证据，
  PeX 臂不受影响照常执行）。
- fixture 对账口径：ut_pex 消息字段级（added/added.f/dropped/added6 逐条解析对账）+ 节拍
  （±5s 容差）+ 行为面（入池/建连/移除/旗标）；LSD 帧格式逐行对账。
- 联合回归：QA-PL-02 候选与 QA-DH-03（DHT 候选）、QA-MG-03（四源并行）交叉——同一 peer
  双源报告时单一候选双旗标；trackers 窗口 [PeX]/[LSD] 行计数与并发 panel 旗标计数逐源恒等
  （18-trackers-discovery-03 判据）。
- mini_pex_peer.py / mini_lsd_member.py 行为规格以本套件环境前置为准；端口 17908 与既有
  夹具段不冲突；LSD 端口 6771 为协议钦定值（BEP 14）。
