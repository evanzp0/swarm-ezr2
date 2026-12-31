# 架构经验

## 模块边界与依赖方向

- **libtorrent crate = BT 协议核心 + 引擎编排层，ezr 只留 UI/app/model 与 HTTP 引擎**：bencode/metainfo/magnet/metasession/tracker/dht/lsd/peer/pieces/webrtc/proxy/tunables/model/error/throttle/engine 全族在 libtorrent。BtShared = BT 资源面单源，进程级共享状态按「消费方集合」切分；两端共用的 throttle 桶持同一 Arc 热调直达。库只管内存态语义，落盘副作用以 BanSink 回调注入，不得反向依赖宿主持久化模块。
- **多参数重建入口收参数包而非零散传参**：跨事件循环分支重复的实参表（≥10 参 ×多处调用）收为生命周期参数包结构体（`TrackerPoolParams<'a>`）+ 单点构建函数；跨分支不变字段进参数包构造一次，可变派生值（proxy 派生的 client/socks5）以**值字段**随分支刷新——参数包存活跨分支时不得持引用型可变字段（spec 字段被 Reconfigure 重新赋值即 borrow 冲突，编译期暴露）。护栏 = arch_check 单点规则（新调用点复制调用表即红），扩字段而非另起调用表。
- **门面纪律**：`ezr/src/bt/mod.rs` 只做 pub use 再导出 + BtTaskCmd 命令契约，`crate::bt::tracker::…` 等路径全保持；机制下沉、策略留宿主，ClientPool 工厂注入，base builder 专属配置不随迁。
- **engine↔bt 双向类型引用是协调枢纽而非依赖环**：bt→engine 全为门面契约类型，engine→bt 仅 BtTaskCmd + run 入口 + TorrentMeta 字段类型；护栏 = arch_check bt/engine→app/ui 禁令。
- **BT 事件桥 = 低层自有事件枚举 + 高层单点适配缝**：BtEvt 在 libtorrent 定义，ezr 侧 bt_evt_relay 单消费中继保序 + map_bt_evt 单点映射回 Evt；跨 crate 事件面解耦收口一处映射，arch_check 锁死单源。
- **校验词表归属最内层**：config 语法校验需要的纯数据 + parse 词表（无 IO、无框架类型）归 model，bt 反向消费；正解是移动类型定义，不是复制语法（单源破坏）也不是让 model 依赖 bt（环保持）。
- **分层基线与组件放置**：main→app→engine→model，ui→app/model，app→bt 仅 TorrentMeta 纯解析消费；组件放置看消费者层归属，被策略层消费的组件不属展示层目录（scrollbar 被 app 与 ui 双消费，移入 ui 即制造反向导入）。
- **arch_check = 结构性边界的 grep 可表达面**：规格逐 When/Then 对账类规则不入（语义级 grep 表达不了、映射表随规格漂移、与 QA 职责重复）；规则演进全部配阳性对照（插探针红/移除复绿）。
- **规则白名单漂移 = 响亮失败设计**：新增回填字段未登记白名单即红；正解 = 核实消费点确证同类回填模式后显式扩白名单 + 登记判例 + 阳性对照，不重命名迁就检查器；白名单按精确赋值字面豁免（非字段整体豁免）。
- **ui 直引 engine 类型 = 纯数据视图下沉 model + 门面 re-export**，ui 改走 model；改规则豁免/白名单是放宽真规则（禁止）。环境直读类违规同理收口到 model 单点。
- **展示层协议库隔离**：ui 层零 libtorrent 引用；libtorrent 合法消费面 = engine/mod.rs 映射单点与 BtShared/BanSink 构造、bt 门面、nat 适配、supervisor 再导出、model 类型再导出、bt_dialog 纯数据构造、mktorrent bin。

## libtorrent 协议语义锚

- **BEP-52 merkle 零叶填充语义分两层，piece 层哈希按「槽位折叠」计算**：越界填充值是 32 字节全零值（ZERO_LEAF）不是零块的哈希，零叶直接参与折叠；piece 层哈希 = 覆盖叶槽位折叠补齐到 2 的幂。判据：先分清「填充值是零还是零的哈希」与「部分覆盖节点的槽位口径」，build→from_parts→verify 对称闭环测试钉死（build/verify 共享同一套 fold 原语）。
- **PieceMap 双布局**：v1 连续流（文件偏移累加）与 v2 间隙流（文件按 piece 对齐、间隙无哈希）；v2 的 covered 只含选中区间命中 piece（间隙 piece 永不请求/永不可验），piece_len 按 owning 文件取 min(P, f_end − p·P)；分派锚 PieceMap::for_meta。piece 寻址的布局/覆盖/片长是三个独立决策点，不能共用一套累加公式。
- **hybrid 双重校验 = 同一 piece buf 的两种提取**：v1 网格与 v2 网格字节流逐字节一致（pad 恰填满间隙），sha1 全长校验 + v2 merkle 按 overlap 子区间提取校验；解析期强制两侧非 pad 文件大小序列一致（不一致即拒绝）。提取函数按「全长流片还是文件自有片」参数化，不复制两套校验函数。
- **hybrid v1→v2 升级是重拨升级，不存在握手协商**：双 hash 注册同任务（入站任一 hash 归属）；出连 hash = has_v2 ∧ protocol_v2 → v2 截断 hash 否则 v1；以 v1 拨号置 reserved[7] |= 0x10 声明，对端连接层探测记 protocol_v2 下次重拨自动升 v2；PeerDial.v2 = 拨号 hash 本身决定 v2 归属，reserved 位不是唯一信号（v2-only 拨号不置位）。
- **hybrid 双 swarm 融合 = 四条出站点齐动**：tracker announce（每 URL 双 hash）、入站握手（alt hash 接受）、出站拨号（升级 + 声明位）、PEX 旗标（编解码双向）；单补一条只融合半个 swarm。
- **BEP-52 hash-request 分块在「index 为 length 倍数、length 幂 2∈[2,512]」约束空间内构造**：贪心 next_pow2(m−i).clamp(2,512)；响应允许短于请求，缺口重发整块（缺口起始非对齐，单独请求非法）；同块三发无响应换连接再试。
- **BEP-52 hash 消息线宽以真实对端为准**：request/hashes/reject 均为 root32+base+index+count+proof 定长头 48B，按文本 u8 实现会被真实客户端判 invalid_hash_request 断连（无限重拨循环）。BEP 文本 ≠ 生态实现时以参考实现为锚；fixture 自洽闭环测不出这类偏差，互操作必须有真实对端一轮。
- **piece layers 字典：只有 >piece 的文件有条目**：缺条目且 size≤piece_len 合成 layer=[root]（1-piece 层按根重建自校验），多 piece 缺条目拒绝。「缺失即错」字段先问协议基线允不允许缺失。
- **TorrentMeta.infohash 按 meta version 取值**：V2 = sha256(info) 截断 20B，V1/Hybrid = sha1；单一哈希家族假设在双版本协议里必漏一版（v2-only「下载停滞」的根因之一）。
- **重启 recheck 窗口类缺陷的修复方向 = 把验证材料持久化，不是放宽校验**：BtSidecar 增 piece_layers 落盘 + 启动重建 v2 校验器，根校验失败整体回退 hash fetch（fail-closed 不采纳伪造层）。
- **choke/reject 方向判例：Request 服务闸门 = 我方未 choke 它**（误用「对端 choke 本端」做判据 = 永不上传）；NotInterested 立即回收槽位。choker 每 rechoke 周期重算：interested peer 按对端下载速率降序取固定槽 + 乐观槽轮转，状态翻转才发 Unchoke/Choke，做种态全量 unchoke。选块 order_wanted = 部分到达优先（已到块数降序）→ 稀有度升序 → 同稀有度随机抖动；ENDGAME = 无块可发且管线未满时允许重复请求已认领块，任一块到达即对其他 conn 同块发 Cancel。
- **choker reject 义务面（BEP-6 MUST）在 spawn-and-forget 结构的落地面**：ezr 上传无入站待决队列——choke 转换时刻零 reject 面；义务面落在 choke/上传暂停态下的入站 request 终态回执：fast 对端一律回 RejectRequest（含我方未持有 piece 与非法长度——request 必应答），allowed fast piece 例外照常服务，非 fast 对端保持 choke 静默丢弃（向下兼容）。服务矩阵锚在 allowed（= !am_choking ∨ (fast ∧ declared_fast)）∧ have ∧ valid_len 三维，终 reject 臂对 fast 对端兜底（`else if st.fast`）。
- **BEP-6 allowed fast 义务在声明方（方向双锚，20261229-2 轮实证）**：Allowed Fast 的发送方计算集合并承诺「if you ask for this piece, I'll give it to you even if you're choked」（BEP-6 原文；声明即义务）——choked 态服务例外判据必须用**本端向该对端声明**的集合（mod.rs 连接建立声明发送处入账 `st.declared_fast`），不能用入站 `st.allowed_fast`（对端向本端的声明，仅作本端请求侧 fast_mask 用，pieceio.rs issue_requests）：两方向集合仅在对端 IP 与本端 IP 同值（loopback）时重合，单侧 fixture 不发声明即可暴露方向倒置。请求侧入站锚不变（peerwire.rs Have 臂与 issue_requests 的 fast_mask = allowed_fast ∩ has）。
- **DHT/LSD 报文来源并入已连接 peer 连接面**：DHT/LSD select 臂对命中已连接 peer（addr_sock 匹配）经 merge_connected_source 并入 st.sources，与 ut_pex 接收侧连接面并入同语义；候选面 merge 既有不变。已连接 peer 来源旗标实时累加（XH/XL 连写可出现）；tracker-only 入连无发现旗标口径不受影响（DHT/LSD 未报该 addr 即不并）。
- **ut_holepunch 定长二进制载荷 + 出站 id 取 st.ext_map**：msg_type/addr_type/addr/port/err_code 全大端，err_code 恒在场（非错误消息为 0），12/24 字节定长不是变长 bencode；中继向两端发 Connect 各取对端声明 id，未声明者静默不发；rendezvous 挂在既有失败/事件路径上，不另造定时器。
- **「同源引入者」= PEX 喂给我们的对端集合，不是连接建立史**：移植「择优」先读参考实现的谓词本体，凭名字猜语义会造出反向定义；中继臂双发 Connect + 三守卫 NotConnected/NoSupport/NoSelf 是参考实现语义，BEP 字面与实现不同时以实现为锚；is_local 口径按参考实现（v4 私有段全集 + 100.64/10；v6 loopback/fe80::/10/ULA fc00::/7，ULA 掩码是 16 位段）。
- **BEP-10 扩展消息 id：发送用对端声明 id，收包 payload-first 双容错**：请求 ext_id = 对端声明值（0=未声明），对端回给我们才用我方声明 id；单侧实网观察不得反推发送语义。收包：非 0 ext_id 先按可解析性分派再容错覆盖两种口径——单口径 id 硬过滤会丢真实 Data。
- **「发送方向用对端声明 id」类缺陷必须全量清剿**：出站扩展消息逐点对账，同族出站点仍硬编码 id 或在能力声明前发送 = 静默丢弃；PEX 门控到对端声明 ut_pex 之后（per-conn 单次旗标）。
- **BEP-10 测试帧三定律**：消息 id = 20（Extended）非 ext_id；帧长度 = 2 + 载荷；peer_id 恒 20 字节。手写帧先过字节清单再 frame-head 十六进制探针核对线上字节。
- **BEP-9 元数据拉取 probe 先行**：扩展握手常不带 metadata_size，要求齐备才发请求 = 永不请求；ut_id 已知即探 Request(piece 0)，total_size 随首片 Data 回填，对端声明时即播种 UI total；Reject 即换 peer。SHA-1 失配只回滚本连接交付的分片（回滚范围与写入范围一致），不做全局清零。
- **bencode 解码不强制字典序（宽容接收）**：键序任意合法、同键后者覆盖；规格严格性只用于生成侧（encode 恒有序）。
- **Kademlia 结果集按 XOR 距离有序维护**：pick_requests 从头部取「已知最近未查」；收敛条件 = 顶部 K 个 alive 且无 outstanding，不是「无新节点」；事务超时两级（short_timeout 开槽保留迟到响应按事务 id 处理、main_timeout 放弃失败）；种子规模 = K（收敛目标），ALPHA 只控制每轮并发；on_response 无条件触发 add_requests（响应到达=槽位释放）。
- **DHT 查找种子常驻路由器节点；异步应答按 addr 匹配并采纳自报 id**：bootstrap/find_node 结果缓存 router_addrs，start_lookup 恒带路由器种子；NO_ID 占位按 id 匹配应答永远 miss；bootstrap 用 find_node 且解析全部地址（ping 不含 nodes；to_socket_addrs 只取首 A 记录在 DNS 污染环境全军覆没）；表空即重引导 + 周期重试；bind 失败不得静默存活（v4 回退随机口 + 警告，v6 静默停用属常态）；订阅循环 None 分支不得 continue（其后重启链不可达）；周期刷新用随机 target（同 target 重复查询主流实现返回空 nodes）。
- **KRPC pending 超时窗口与响应处理同生命周期**：提前移除条目会让迟到响应早退、timed_out 分支走不到、查找永不收敛；send 失败不泄漏计数。
- **uTP 分层：纯协议核（无 I/O、时钟显式传参）+ tokio 适配**：编解码 + wrap 序号代数（seq_lt = (a−b)&0xFFFF > 0x7FFF）+ LEDBAT 定点（window_factor 封顶、慢启动、MSS 下限）+ 状态机核（SYN/STATE/FIN/RESET、dup-ack≥3 快重传、RTO、keepalive）。uTP/DHT 共享 UDP socket = hub 分流（谁 bind 是架构决策点——独占收包给可判别方）：hub 独占收包，非 uTP 数据报转发 DHT 通道；run_peer_loop 泛型化使 TCP/uTP 双用零侵入，出站先试 uTP 失败回退 TCP，入站 claim-once。
- **uTP 细节以参考实现头文件为权威**：SACK 位图从 ack_nr+2 起 LSB-first，隐式丢失候选 = peer_ack+1（位图之外的洞靠它，漏掉则洞永不重传）；MTU 探测棘轮 floor 语义是「已验证可过」而非「下限」；RTO = max(min_timeout, smrtt+2×avg_dev) + 指数退避 cap，有效包处理后 num_timeouts 清零；超时 cwnd 分 idle 衰减 2/3 与有在飞重置 1 MSS 两分支；timestamp_history 双基线步进≠基线推进（旧桶仍压住基线是最易算错点）；时钟漂移补偿两历史各自 adjust_base，base_change 必须 u32 wrapping_sub 后 as i32；Nagle 扣留 = 在飞>0 ∧ 欠尺寸 ∧ !force ∧ seq_lt(acked, nagle_seq)，pickup 实发后 seq_nr 必须递增；SYN-ACK 必须带非零 ts_diff（零回声使采样门控永假）；LEDBAT 采样三锚点 = sample≠0 ∧ acked>0 ∧ prev_bytes_in_flight>0，delay 取最近 3 样本 min 再钳 min_rtt。
- **PEX 发送侧 = 集合差分而非事件队列**：60s tick 计算 added = 现连合格集 − 旧集、dropped 反向（swap 语义），旗标构建时计算；pex_lt_v2 是内部旗标——发送不编码、接收强制屏蔽；转口资格：出连用已验证拨号口，入连必须已收扩展握手 p 声明的监听口；洪泛环（60s 窗内第 11 条断开）与超大连接断开；is_local 守卫。
- **socks5 握手后同一 TcpStream 即隧道**：CONNECT 消耗同一条流，完成后即隧道本体，peer loop 零签名改动（策略门 = ProxyKind）；UDP 走 RFC 1928 UDP ASSOCIATE（控制连接保活 + 中继帧 [RSV,FRAG,ATYP,ADDR,PORT]），BND.ADDR 0.0.0.0 以代理解析 IP 补全。
- **udp_socket 透传三张语义表**：发送按流量类别查表（无旗标落全量透传臂，与两布尔开关无关）、隧道未 active 丢包不回退直连；接收按源过滤（仅 BND 源解帧，非 BND 全弃；未 active 且「代理一切」全弃）。关联退避 = min(120, failures²/2)+5s——成功清零、关联失败 ++、hung_up 不 ++（++ 会让长活隧道断线退避一路涨到 125s）。共享 socket 单向所有权下的 DHT 出站桥 = UdpOut 枚举，桥接通道消费端挂在状态机本体上。
- **UDP/通道错误分层 = 通道健康信号**：IO 错误才丢弃通道（ASSOCIATE 控制连接疑似亡），超时/解析错保留（tracker 抖动不该拆隧道）；ASSOCIATE 每 tracker URL 一个通道复用，stopped 一次性任务单次新建。多分支帧构造改完先对同一 payload 做金样字节断言再上线。
- **UDP/TCP 双栈 = 双 socket（v4 + IPV6_V6ONLY v6）族路由**：bindv6only=0 下 [::]:p 与 0.0.0.0:p 重叠必 EADDRINUSE，V6ONLY 显式置位才能同端口共存且杜绝 v4-mapped 源；std 在 AF_INET6 socket 上 sendto sockaddr_in 会 EINVAL。TCP 监听同判据 + accept_either 双臂受理（accept 取消安全，select 每轮丢弃另一半合法）。
- **端口映射客户端是会话级任务，生命周期与 DHT/LSD 同级**：NAT-PMP = UDP 定长帧 + 250ms 指数退避；UPnP = SSDP M-SEARCH → 设备描述 XML → SOAP AddPortMapping（fault errorCode 透传）；映射成功一次 + lifetime/2 周期续约，结果经 toast 通报；默认关闭，匿名模式强制禁用；测试用可注入目标的 SSDP + 假 HTTP 路由器。
- **ws/webrtc 契约**：ws tracker 响应必须回带 action:'announce' 与 info_hash（官方客户端按 data.action 分派，缺省销毁全部 pending offers 与 socket）；offer/answer 是服务器主动顶层推送（独立 WS 消息），响应内捎带是 ezr 扩展契约官方不认——双投递幂等兼容两侧；id 线上形态 20 字符 latin-1 二进制串，双形态兼容。WebRTC DataChannel 适配器：读 = on_message 推队列 + waker，写 = 后台任务消化有界 mpsc（webrtc-rs send 是 async 不能在 poll_write 直调）；offer 角色按 peer_id 字节序确定分裂防 glare；webrtc-rs API 坑（send/close/local_description 均 async、on_data_channel 收到的 channel 已 open 不触发 on_open、on_open 是 FnOnce 只能捕获一次）；wss 自签走 builder().dangerous().with_custom_certificate_verifier。
- **BEP-47 pad 文件字节布局语义全部由 PieceMap 承载（BtFile 零字段增量）**：pad 判定单点 = is_pad_file()（attrs 'p' ∥ .pad/ 路径段）；v2 pad 叶完全透明（不占 v2 地址空间、不推进 acc、不要求 root——放错顺序使后续文件 start 全体错位）；write_plan 跳 pad、covered = selected ∪ pad、selected_total 排除 pad，下游统计全走 write_plan 自动不计。pad-only 块三挂点：claim 判全 pad 不申领、assemble 注入合成零块（不进 partial 不落 sidecar）、endgame 跳过（否则永假卡死收尾）。上传侧 Zeros 臂必须计入 filled（漏计 = 计划恒判 None）。pad-only piece 与 verify_zero_piece 交集直接入 done（预填失败不插 done → 永不完成）。mktorrent pad 插入锚定 canonicalize，前置于未对齐非空文件、命名 .pad/<len>、attr 'p'。
- **mktorrent 建种三口径**：v1 files path 不含 name 首段（path 相对 name）；树序即 bencode 字典序，v1 列表顺序与 file tree 遍历序一致；全零长流 v1 pieces 恒 1 条（sha1(空)）。
- **PieceMap 写盘计划的真不变量是全局守恒（Σ 计划字节 == selected_total）**：逐 piece 守恒与「未选文件零区间」都是假不变量——未选文件贡献网格但无计划条目、piece 与选中区边界相交时计划只含交集字节。
- **metainfo 序 = 字节布局锚，树序仅展示序**：树 DFS 重排会使 write_plan 偏移偏离真实布局——piece 哈希过验下不可见的静默损坏；落库前经 files_in_metainfo_order 按路径回映射勾选态。偏移类缺陷必须用交错布局夹具。
- **客户端识别两级源码链**：扩展握手 v 字符串覆盖 identify_client 结果、无 v 时解码 peer id——只抄 peer id 解码必然复现错版本。identify_client 匹配序 = generic_mappings（offset+前缀子串）→ 特判族 → Transmission legacy → Azureus（版本逐位 decode_digit：大写字母→10–35）→ Shadow → Mainline；lookup 未命中用码本体为名；判定「显示什么」要看全部写入路径。
- **qBt 显示口径**：相关度 = calcRelevance（（对端拥有 ∧ 本端缺失）÷ 本端缺失总数，无缺失恒 0）；健康度 = distributed_copies（每 piece 持有者计数最小值 + 种子数 + 超出部分比例）；分享率 = realRatio（下载量 <1% total_done 按其兜底、分母 0 且上传>0 显 ∞）；比率公式数值口径上移 model 单源，UI 与退出规则共用。bt_concurrency 默认对齐 qBt MaxConnectionsPerTorrent 量级。
- **请求铺开调度**：requests_per_piece 过小把管线摊到全部 wanted piece 均匀填充 → piece 只有整块到齐才过验 → 进度长平台后突跳；refill 整片优先申领（piece 逐个完成、尽早具备上传能力）；边界 piece 申领序改为选中段优先，只动枚举序不动守卫语义。
- **tracker URL 合法性三层分界（「入池」措辞必须指明层）**：config 来源 = 解析层逐条 fail-fast 拒绝启动；announce-list/手输来源 = 引擎建池 parse 静默丢弃；显示/持久化层 = 原始字符串照常入列。确认链逐行 scheme 白名单校验（首违即拒、整单不落库）；同源数据的两处消费点（弹窗与预填）必须同库。
- **tracker 池热更新 = AbortHandle 池重建 + 通道保活**：abort 旧池句柄 → parse+去重建池（初建与重建统一走 start_tracker_pool）→ 失败计数重置；tr_tx 初建后不能 drop（重建还要用）；纯 tracker 修改不重挂引擎，total/并发变化走新 spec 自带新池。每 tracker 独立 completed_sent 标志（共享 = 多 tracker 只有一个发 completed）；下载完成经 per-tracker Notify 立即唤醒 announce 循环；三终态都发 stopped 携带真实 uploaded/downloaded/left；live.uploaded 每秒 tick 回填（0 值 announce 属失真上报）。
- **BT 并发热调引擎内收口（全量重启退役）**：Reconfigure 臂序 = clamp → files 变化重建 pmap/order_cache/补开句柄、逐连接 cancel 非覆盖在飞（块退缺口池、partial 内存保留）→ recompute_downloaded（消 downloaded 超越新 total 漂移）→ seeding 反转臂 → shed 超额连接（先无在飞后最少累计）→ 补拨 → proxy 变化重建 tracker 池 → 立即刷新连接行。on_block 补守卫：非覆盖 piece 数据早退。下调保字节 = partial 按 piece 键存储不受连接拆除影响、已写字节保留、claimed 回归缺口池。
- **引擎退出连接滞留根因 = out_tx 原件留驻栈帧**：Connected 消息 move out_tx 使引擎侧 ConnStat.peer_out 成为唯一 sender，引擎退出即触发写循环 None→收口（一处改动根治 fd+task 泄漏与 FIN 不发）。graceful_close 原语统一收尾：显式 FIN → 排水窗（等 reader 自然退出）→ abort 读半部；自关刷新候选 last_try（复用 cooldown_ok，fails 不动）。peer_id 会话化（进程内全任务共用、跨重启不变）——对「换 ID 重置统计」吸血特征不触发。
- **磁力元数据会话**：槽位显式释放 + 每 peer 重试上限 + 单连接总期限；三层快弃（读空闲/扩展握手等待/不声明 ut_metadata 即断）防哑 peer 耗尽并发预算；「加并发」与「快释放」成对出现；两阶段发现资产显式交接（candidates ∪ in_flight 在 Ready 先取再 close，经 seed_peers 喂引擎候选池——PEX 类需连接前置的通道断层成本不对称）；会话拨号槽位与 UI 计数按已握手口径统计（拨号中 socket 混入会掩盖真故障）。

## HTTP 引擎（MDM）移植要点

- **移植总纲 = MDM 整体移植，文件级对照**：planner→分段调度（assign 三步：未分配段/重指派抢占/最大剩余段对半切）；download→run_fresh/run_resume/worker/request/receive 流程；Writer→写流水线（BATCH 定容 batch 回收池、合并定位写、HOLD_MAX 全局跑道按连接数均摊、周期 flush）；limiter→令牌桶（tokens 可负/burst 常量/热改生效于在途等待/refund/不限速快路径）；dns→竞速（STAGGER/RACE_BUDGET/赢家缓存/reachable_first）；hosts→主机连接上限学习（NEEDED/DECAY/working 上浮）；fault→错误族分类与 retry_wait 节奏；state+planner.resume→恢复（SavedSegment 平铺 tiling 校验、validators 族）；sparse/disk→预检与错误分类。
- **ezr→MDM 语义改判五处**：①封闭区间 bytes=from-(to-1)；②重试节奏 = max_retries=5、首次立即、retry_delay 指数翻倍封顶 30s、Throttled 用 Retry-After 封顶 5min、有进展重置、link_dead 族不重试（others-working 时连接退场不失败）；③完成判定 = planner 全段 cursor==end；④一致性 = 请求期 If-Range + 64B 覆叠校验取代开工三要素预检（per-node ETag：同长同 LM 异 ETag→丢 ETag 按日期继续）；⑤限速计费点 = 收包侧（socket 读节流让 TCP 反压服务器）。探测面仅 transient() 错误重试。
- **不移植面判定 = 机制是否有 ezr 来源**：无对应源或协议面外不移植；纯策略/算法全移植；剔除面在 fault.rs 保留变体级 allow 附依据。
- **commit-after-write 内生快照纪律**：写盘返回后才 planner.commit——cursor 恒 ≤ 已落盘字节，`snapshot→flush→write` 台账纪律由提交时序内生保证，无需显式 flush 门控。downloaded 两口径分开：PausedState.downloaded = 台账；Progress.downloaded = 台账 + held（claimed 未写字节计入活读数）。
- **坡道与动态补位互斥**：初始爆发按 INITIAL_PIECE 坡道（小文件不开满并发防切碎/重复取数）；动态补位仅在用户上调配额时突破坡道——join 循环按配额补满会绕过坡道；join_next 必须与 quota_rx.changed() select。
- **配额中止 ≠ 取消**：配额退出必须 finish()（提交已认领字节）后返回 Lost，不能 Err(Cancelled)（会被 is_fatal 全停连接）。StopTok 双 token：task_stop（Pause/Cancel）与 net_stop（完成/致命/NoRanges 重启停连接）分离。
- **If-Range/validators 最小面**：if_range = 强 etag（同主机）否则 last_modified；per_node_etag 命中即丢 etag 改日期校验；digest 族从 validated 206 学习；digests_of = x-oss/cos-hash-crc64ecma + x-linked-etag + x-goog-hash/repr-digest（Content-MD5/Digest 是分片摘要不入库）；sidecar 不入库 URL 字段（原始 URL 唯一权威，续传重新跟跳转）。
- **切分点必须块对齐（cut_align = block_size 同源）**：三级切点——余量内取最近块边界/段内有边界但余量不足仍取最近边界/单块文件保留旧相对回退（移除会让 rescue 测试假红）。根因：切点落块中间时后继租约起点块头字节属前任未完成区域 → 前沿移过后定格黄块。
- **跨段 chunk 必须进 carry 缓冲**：claim 上限与 reqwest chunk 边界天然独立，absorb 续流路径丢弃剩余字节会静默错位（文件尾部缺失、校验必失败）；Granted 臂 push 前 n 字节、余量进 carry，下次 chunk 先拼 carry 再 claim；throttle 只对新鲜字节计费。absorb 不得重置部分提交段：cursor==start 才可吸收，部分提交段走 assign 从已提交游标续传。
- **pieces 投影数据源 = resume_ranges ∪ flushed_ranges ∪ committed_ranges 三源并集**：绿 = 已提交（committed ∪ flushed），不取纯落盘（absorb 只在 step/finish 回收，停包窗口 flushed 滞后 committed 可达跑道上限）；received-but-uncommitted 由连接行蓝块表达。蓝块画在当前写入位置，不是租约起点（引擎 ConnView 与 UI 语义天然错位，必须显式换算）。终态必须从 sidecar 权威源重建投影（沿用最后一帧 Progress 是把瞬态渲染延迟固化成持久错误）；sidecar 快照与投影必须同源（planner 不参与快照——gc 退役完全落盘段会丢区间）。判定线索：暂停瞬间 downloaded 正确而续传后回退 = 快照源与投影源分叉。
- **refine_http_grid 四处同源接线缺一即错位**：引擎 cut_align、引擎 Progress 投影、supervisor projection_of、app 回写 block_size——「租约起点块对齐」与「并行度」在块数不足时物理互斥，收细网格使块数 ≥ 并发（细到 ≤ total/并发 的最大 256KiB 倍数，幂等，回粗不发生）。worker 提交次序不变式：planner.commit 必须先于 ConnView.done 更新（反序产生假警报帧）。
- **在传窗口模型：🟦 块数 = 持有在传认领的活动连接数（≤ 并发）**：reserved = 认领在写窗口，cursor 逐帧推进；未领段/已收口段/Connecting 均不亮。x/y 计数与网格 🟩 计数同源：计数函数与渲染函数分开写必然漂移——共享同一覆盖判定函数（已提交区间并集 sort+相邻合并逐块判定）。
- **启动延迟两源**：DNS 竞速首腿 Ok 非空仍空等宽限窗（宽限只保留给「首腿空集」场景）；probe 预读首 body chunk 才 spawn 其余 worker（把 N−1 条建连串行化）——响应头到达即建 planner/writer 并 spawn 全部 worker，probe 响应体整体交给 worker #1。预读取消暴露规格缺口：worker 块请求面 4xx 原地重试映射（Fatal → Transient 退避梯），探测面 4xx→Fatal 停等口径不变。
- **ConnView 节流红线**：ConnView.done 是 app 侧 per-conn 速度 EMA 的唯一字节来源——按字节步长节流会让滴流速度恒 0；正确节流 = 时间门控（与 Progress/采样节拍对齐），段轮转/重试等事件驱动更新保留即时。信息列三态快照流动链：worker 租约落位重推 Connecting、响应开启 = Receiving、重试退避 = Retrying，supervisor 周期整表快照随 Progress 下发。
- **热路径锁成本账（每 chunk）**：planner 读写锁合并（commit+absorb 单锁）、Writer 单锁 + pending 增量字段 + push 返回封包 bool、limiter 不限速快路径、监控 tick 保 sidecar 前沿新鲜（worker 停滞时已落盘进度不丢）。
- **兜底重连身份必须 ≤ 并发配额（真网络存活关键不变式）**：worker 全部退出后兜底 spawn 自增 id 会被 `id > quota_now()` 自检自毁 → 无限 spawn-exit 空转、永不建连（loopback fixture 不可见）。修法 = JoinSet 返回值携带 WorkerId、退出身份入 free 集，spawn 经 take_id 复用 ≤ 配额的已退出身份（回收优先于新额度，id 单调增额度池永不回卷）。http1_only 显式锁定 ALPN 语义，行为级测试是唯一锁定面（reqwest 无 getter）。
- **请求级任务上下文头单点装配**：spec 字段 + Hub 透传 + identity_get 三参化（空串 = 不加头），探测与分段数据两类请求面共用——禁止调用点各自拼 builder（漏改一处即该请求面裸奔）；输入框原文保留与线上合法头归一分层（装配点归一兼修 HeaderValue 非法值 panic）。
- **存量连接代理热替换（ep_reroute）**：worker 取端点快照随响应体传入 receive，select 增加 reroute 门——端点变化 → 弃旧响应体 → finish 提交游标 → 返回 Lost → 原地（同 id、连接行不消失）经新端点重新 assign；连接数守恒、字节单调、任务不暂停。配套：reroute 后 15s 窗内跳过 host_limits 学习与 capped 退出（自学习机制必须区分「远端真实容量信号」与「本端刚换通道的噪声」）；退避睡眠 select 增加唤醒臂（重试梯可被热调唤醒）。
- **直连热切（引用消失）= 应用级「优雅暂停收尾即自动重排」而非引擎内端点热切**：引擎长连接无块界重拨点，引擎级热切在多重竞速下脆弱——应用级 pause（优雅落盘）+ 重排登记 + PausedDone 即重排全走已验证路径。状态切换类需求优先找已验证路径组合，慎造引擎内新令牌语义。
- **恢复路径 Range 证据 = 逐响应重学习**：resume 初始 ranges 是采集时点快照——norange 服务器上恢复段 200 分类被捷径抢先 → 梯耗尽循环；无通告服务器的 200 = 立即 NoRanges → 收口臂单流完成。台账证明采集时点，当前服务器状态必须重学习。暂停落台账三件套：暂停无条件落台账 + 回退臂清分段期种子台账 + 单流收口 finalize 删台账（可续性裁决统一收敛到恢复探测，不在暂停侧做证据门控）。
- **sidecar v2 平铺格式**：segments=(start,cursor,end) 恰好平铺 [0,size)、validators + content_type + downloaded + expected + task 入库，无 URL/scheduler/blocks；版本门 = 全部旧格式 load→None；平铺校验失败静默 fresh。台账不占名：exists_on_disk 去掉 sidecar 子句（旧台账同名任务按无台账处理保持原名从头下载，否则 dedupe 改道违宪）。Synced 保存 = due 且 fits 才 flush；连接启动强制首存；元数据变化独立落盘；停路径 flush+save；单流暂停无台账；磁盘预检在 create_dir_all 后建文件前（fs2 free_space + 文件系统名，FAT32 >4GiB 拒绝，resume 不预检）。
- **块对齐切分与并发的规格矩阵效应**：min_split 放大后「坡道受限 regime」与「切分 regime」互斥——规格示例按 ⌊size/min_split⌉ 重新核算可达段数，场景以 regime 列双臂承载；默认值改判 = 三层镜像链（产品 config 默认 → planner → demo 镜像与 PTY 判据数字），漏任何一层即规格/实现/验证漂移。

## 引擎不变式与单点化

- **速度统计喂窗义务在协议事件路径，采样点只读不喂**：协议进度事件处理器必须喂 SpeedWindow（push (now, 累计字节)，缺窗则建），仅下载态喂；终态路径（done/stopped/failed/pause/delete）成对清窗。「进度字段更新 ≠ 速度统计生效」——两条义务必须成对出现。
- **两协议速度显示三段管线（消抖动正解在消费侧）**：①事件处理器把每连接累计值喂 per-conn 滑窗（陈窗重置、离开连接回收）；②采样点把滑窗 rate 灌入 EMA；③UI 只读 EMA。任务速度 = Σ per-conn EMA（单连接时任务速度与该行速度构造上相等）。处理器绝不整体重置 EMA（引擎 tick 与窗口贴边，事件抖动即偶发重置）；EMA 只随任务失活 zero()。逐块 O(P) 热路径是大种子速度塌缩根因：增量 availability（只计 covers 的 piece、dirty 失效）+ 缓存选片序 + 逐块事件节流三件套；速度回归必须用小 piece 压测。
- **管线速率源必须引擎级独立 EMA、与 UI 快照窗口解耦**：conn_views 每调用重置窗口，逐块读取的「速率」实为瞬时值——突发后第一个块估成 ~0 → 浅管线自锁。请求队列：desired 初始 4、slow-start 每收一块 +1 且 EMA 不覆盖、退出 = 未被 choke ∧ 速率平台、非 slow-start 每秒重算 3s×EMA÷block 钳 [2,500]、snub 压 1、发请求守卫 = ≥desired 即停。
- **进度口径 = 用户选中数据的到手字节（已验 ∪ 已收未验），在事件源一次换算**：未选文件字节恒不计；per_file 分摊在事件源算一次且 Σ ≡ downloaded 守恒（测试锁定——守恒一破列表/详情/树必然各说各话）；BT 树进度列 = done piece ∩ 文件字节范围读侧派生（不得用 downloaded 顺序灌满）；目录行分母 = Σ 选中文件 size（与任务行 downloaded% 同源）。
- **BT 分块三面（detail 分块行/元信息 {x}/{y}/网格）按「选中文件覆盖 piece 集」读侧派生**：y = covered.len()、x = |done ∩ covered|；三集合（done/partial/active）全部由引擎上报，BT 任务 connections 恒空、绝不走 HTTP lease 覆盖（fabricated lease 与引擎真实在途集合无关）。
- **任务启动必须经槽位单点路径，协议分流集中在 tick 层**：BT 走 start_bt_from_slot（读种子+解析+make_spec+StartBt，失败 Fatal 并释放槽位），HTTP 保持原路径；新增任务入口只创建 Queued——绕过槽位的路径会双重启动，且槽位路径不知道真实协议就会误用 HTTP 管道。
- **判重谓词单点：「同 URL 即任务身份」（与保存目录解耦）**：判重谓词改动必须 rg 全部任务创建入口同步落地，CLI 无对话框载体提示走 toast——载体差异不构成豁免；判重与接续守卫是两层独立拦截（判重按 URL 先行、守卫按目标路径后置）。
- **收敛式补 spawn 电平式收敛，不得边沿触发高水位**：spawned_upto 把「配额曾在场」误当「worker 在场」→ 收缩后上调、上限衰减、cap 回落三类赤字永搁浅；正解 = 每轮按 set.len()<cap && planner.can_grow() 补足，连接数恒收敛 min(cap, planner 容量)。can_grow 必须镜像 assign 的胃口作前置闸防空转，与 assign 共用 split_point 单点（漂移在编译期即不可能）。通用判据：「高水位」变量参与补足决策时必须声明跟配额走（可重触发）还是跟历史峰值走（只增不减）。
- **worker 退场与连接行生命周期同步终结**：梯耗尽/link_dead 退场 drop_conn（漏双臂遗留 Retrying 幽灵行 → 活跃连接数虚高）；refused-cap 臂不 drop 属刻意差异。命令枚举新增字段时 grep 全部 match 点核对 `..`（字段被 `..` 吞掉 = 静默失效）。
- **任务创建默认值接线不变式：「config 键 = 新建任务默认值」必须覆盖全部任务创建路径**（HTTP 对话框/BT 对话框/CLI/命令窗口），任一路径漏接 = 该入口功能整体失效且对话框路径测试全绿掩盖。保存目录归一层位 = 任务创建确认时，配置解析层保留原文；多形态输入按形态分流——链接语义原样保留，只有路径语义走 normalize。
- **暂停→继续竞态（乐观暂停 + 引擎滞后退出）**：app 层 stopping 登记（三分支写入、终态清除、见登记在册的 BT 任务先归还槽位不启动、兜底时限强制放行）；引擎重校验循环内 select 竞争 cmd——保存集 = 已校验 ∪ 未校验预填余量（只存已校验子集会让 sidecar 回退、余量被重下）；on_stopped 分态处理：正常流落地终态集合，滞后回报整体忽略（状态不得回落、集合不得覆盖）。
- **resume_orphan 判别 = 添加时点的语义标记而非运行时探测**：孤儿 sidecar 与自有 sidecar 磁盘形态完全一致且 id 可能撞——标记添加时置位、探测相符清位收编、不符消费改道，随注册表持久化；arm 选择必须在掌握 sidecar 删除权的层完成，App 只负责改名重排（去重谓词含自身——改道语义 = 无条件让出当前名）。
- **引擎调优常量外置**：per-task 键经 BtTunables（Default = config::DEFAULT_*）随 BtSpec 进引擎，helper 以参数下传；进程级量挂 EngineShared。模块级常量全部退役到 config::DEFAULT_* 单点，模板示例值与代码默认共用一源；结构体全量字段增补以编译错为完整性闸门。
- **「赋值≠倒计时」缺口模式**：配置键已实现极易误判「功能已存在」——缺口审计按规格逐 When/Then 对账，按键名 grep 只能证明赋值点存在。做种倒计时递减归 App tick 层（逐帧 dt 累计、仅 Seeding 态），引擎只认 StopSeed；归零臂与空格停止臂共用 finish_seeding 单点；退出规则失效用 INFINITY 承载（∞ − dt 恒 ∞）。
- **文件勾选删除四件套**：①删除单一实现路径（确认与引擎热调共用）；②句柄先关后删（不关句柄则 Linux unlink 后陈旧句柄写孤儿 inode）；③done 集合跨热调持久：落盘删除后对「selected 且磁盘缺失」文件覆盖的 piece 做 done/partial 失效（否则引擎视已完成、勾回补下永不发生）；④PieceOrderCache.avail 是事件流累计值，重建 pmap 时从既有连接 has ∩ 新覆盖集全量重建 + dirty（不得清空重建）。请求泵是反应式的：热调后既有连接 inflight 为空且无事件 → 泵永不自启，须对全部连接主动各泵一次（非做种态门）。
- **做种态补选的缺口补下五判据**：①done 片覆盖新选文件范围 ≠ 数据在盘——未选段从未落盘，句柄 set_len 预分配零区不是数据；盘上真值只采信「本次变更前已选中」文件的已写段（old_selected 门控预填），预分配文件长度等于 size 也不得采信；②stale-done 片降级 = 移出 done + 旧选中段读入 partial（子块条目合法），整片失效会把 downloaded 打穿到 0 并经进度事件把逐文件字节清零；③请求资格必须覆盖感知（部分覆盖块重取整块、全覆盖块跳过），键存在 ≠ 块在手——claimed/already_have 键级判重遇子块预填即永久 stall（BtDone 永不到）；④收块合并先移除重叠条目再插入（BTreeMap 纯追加留重叠残条，assemble_contiguous 永不满足）；⑤勾选变更后对有缺口的既有连接重发 Interested（Have/Unchoke 事件驱动的 interest 评估不感知选集变化，补下静默卡死），并在 Reconfigure 臂即时发射一帧进度（确认后列表立即反映重算完成度，不等节流窗）。
- **上传暂停单点闸门 = Request 臂 allowed = !am_choking && !paused**：闸门静默忽略三观察面全零，无需动 choker；语义生命周期 = 启动注入（跨暂停/恢复/应用重启，随注册表持久化）+ 回退臂置位 + 双完成臂清除。App 层回退判据 = 磁盘感知重算 < new_total（bt_file_bytes 对齐时按逐文件到手字节求和 + 磁盘缺失文件计 0；未对齐回落 selected_bytes_of_pieces(done)）→ 状态即翻下载中；纯删减或全部选中文件已在盘 → 保持做种中。做种重启恢复合成 covered 全集（显示底数）后，selected_bytes_of_pieces(done) 恒等于 new_total，作决策判据恒真——决策必须换磁盘感知源，合成集只供显示。on_bt_done 无条件重置 seed_left 与清 upload_paused。
- **做种态重启族（UI 状态 ≠ 引擎生命周期）**：「重启后自动继续」逐状态枚举谁负责把引擎拉起来——重叠区必须有显式桥（恢复路径 Seeding→Verifying + 队列串行直启，恢复闸覆盖成功/失败/被删三出口）。BT 元数据创建时自足落库 info_bytes_b64（「原路径可读」不是持久化语义）。引擎降级判定后门控一律看有效形态（seeding = 声明 ∧ all_selected_done）；做种态候选到达即补拨；反吸血判据保留非做种门控（依赖交换方向）。
- **跨界 piece 的 trusted_done 采信必须覆盖全部重启路径**：重启校验区分「盘上可验子集」（照常盘验，缺损仍降级）与「只能靠校验史背书的子集」（信任锚 = 持久化 piece 位图）——同一机制投产时按触发路径逐面核对门控，对称缺口就是下一个用户报告。q 退出必须给 BT 引擎发优雅暂停而非 Cancel（Cancel 臂不落 sidecar_full，部分片与最后 ≤1s 的 done 每次退出都丢）；同一命令面每出现新发射点，协议分流必须同款复制。
- **进程级黑名单挂跨任务共享态，限时封禁 = 值语义携带过期**：引擎每次暂停/继续/修改重建都是全新 run()，per-run 状态活不过暂停；按 IP 而非 ip:port 记忆，出站/入站/tracker/DHT/PEX/LSD 六过滤面统一；WebRTC 臂无对端 IP 身份域（RtcReady 只带流 + peer_id），IP 黑名单不适用（非缺口，勿硬加）。三判据：leech（up≥1MiB 且 down<64KiB 且存活≥120s，仅下载侧、做种豁免）/ bad_piece（3 次）/ protocol（3 次——choking 期间 request 合法不计数）；leech = 限时（config `bt.leech_ban_minutes` 默认 60，BtShared 值语义 Option<Instant>：None 永久 / Some 到期自purge），protocol/bad_piece/manual = 永久；blacklist.yaml 条目带 expires_at（unix 秒），载入即过滤已过期；损坏 = 空名单 + 警告非致命（与 config 致命口径分界）。空闲驱逐必须双向流量冻结（同时看 cum_down 与 cum_up——正在被我方服务的连接不判空闲；只看下行会让纯吸血 peer 在 60s 驱逐窗内先于 120s 封禁窗，判据死代码）。
- **连接去重端点化（per-IP 是参考实现语义的误移植判例）**：真实语义 = peer 表按地址单条目 + 同地址只更新端口 + 按方向处置，连接一死条目即刻可复用——从不因「同 IP 已有连接」拒绝不同端口 peer。落法：候选拨出与入连接受都按端点级判定（同端点已有连接即拒绝 + 容量上限），双通道交握手后 peer_id 重复裁决收口（后到者关闭并回退候选，不计失败）；并发面板只展示已建立连接。「每实体分解量」显示分摊必须复用产生总量同一权威集合下钻。
- **任务档案与断点分离**：registry.json = 任务档案（任务定义 + UI 态，不含进度字段）；.ezr = 数据断点（进度唯一归属，与数据文件同生命周期）。恢复校验分路径：下载态带 sidecar = fastresume 采信已验集（sidecar 条目本是下载期逐块验证通过后落盘的）；recheck_all（无 sidecar 但声称有进度）与做种恢复 = 逐 piece 磁盘校验；load_done 只认现行结构体形态，形状/版本不符一律 None。
- **引擎启动串行面决定「恢复后多久进入对端获取」**：tracker pool/DHT·LSD 订阅/候选拨号位于 run() 的 prefill 之后——重活（逐块重验）放进串行段即长时间「下载中零 peers」；修复锚 = 采信 sidecar 已验集使 prefill 瞬时完成；未来不可跳过的启动重活必须把发现层提前到重活之前。

## 异步与 tokio 结构陷阱

- **tokio watch 接收者代数滞后**：borrow_and_update 是 &mut self——跨 await 持 &mut 的 async fn 必须先 clone 再本地 borrow；「宿主持 receiver、克隆去读」宿主 version 永不更新，克隆继承滞后 version → changed() 永远瞬回（退避全跳过 + 忙旋转）。watch 快速连发合并中间值——按「观察到的最新值」推演；watch::send 不去重，值比较门自建。
- **select 臂体运行到底：停止 worker 用 abort 不用 await**——await join 卡在 acquire 拖慢收尾；abort 在 await 点即时取消，同步段不撕裂，已 push 数据由 finish() 全量落盘。TcpListener::accept 取消安全。
- **async 上下文禁用 std 阻塞 recv**：std 通道 spawn_blocking 桥接为 tokio channel 或 try_recv 排水；「std 通道 recv 桥」必须有断开与中止两条退出路径 + 进程级 shutdown_timeout 兜底（Runtime drop 会等全部 spawn_blocking 任务，订阅 sender 常驻 + 无超时阻塞 recv = 退出等满超时窗，订阅清理必须 retain 移除）。
- **并发写文件独立 open+seek**：try_clone 是 dup（共享偏移），与写句柄并发 seek 互踩；上传读独立 File::open（回归断言：serve 前后写句柄 stream_position 不变）。
- **std MutexGuard 过 await 的 Send 假阳性**：锁临界区整体收进 { } 块让 guard 在 await 前作用域结束，布尔结果外提。
- **tokio try_send_to 依赖 socket 已注册**：从未被 poll 过的 socket 走 try 臂恒 WouldBlock——try 调用点必须在常驻 recv 循环或 async send 之后；TcpListener::from_std 前必须 set_nonblocking(true)，否则桩任务 panic 被吞，表象「永远收不到连接」。
- **节流桶：全局桶与任务桶各 acquire 一次串联取币**，不能预合成 min 建单桶（全局桶跨任务共享、任务桶私有）；限速挂点选读/收侧 spawn 路径（挂主循环会把 accept/tick/cmd 全部拖住）。
- **语法陷阱集**：tokio::select! 前置守卫逗号分隔；运行端点判定不需要记录状态——解析函数每次按「当时 cfg + 当时选择」重算即自恢复，加记录字段引入第三处必须同步的真相源；原子下发避免半新半旧窗，f64 经 to_bits/from_bits 过原子。
- **应用启动路径禁同步网络/DNS**：getaddrinfo 是隐形挂起点（慢/污染 DNS 下每条 5-20s，启动卡数十秒）；纯告警面的解析一律移后台线程异步化（evt_tx.blocking_send，std 线程合法）；凡「启动时对远端名做一次解析」的代码先问结果喂给谁。

## UI 渲染与交互几何

- **列宽按极值样例 +1 推演；换表/改版必须重推极值**；内容宽 = 列宽求和 + 列数 − 1。列宽派生量是列宽表的隐式函数，改列集必须四点联动：列宽表、内容宽常量、客户端收缩基线、整表可见视口阈值。对齐口径：表头全部左对齐（pad_right），明细数据右对齐、地址/客户端列数据左对齐。
- **CJK 表头跨列截断：宽字表格水平窗口自行切片，不用 Paragraph::scroll**（ratatui 对不可切分宽字整字返回，该行其余内容整体位移——表头含 CJK 与数据在特定偏移错位）；跨界 CJK 以可见余量占位在原字符位置（行尾补齐在「跨界字后有后继字符」时仍错位）；守卫 = 每个 cut 断言表头/数据单元格起点恒等，样本须含「跨界字非 span 末字」；吸附测试取值 0..=max 探针实测校准。
- **客户端列自适应收缩 + 末列吸附**：内容 > 视口时客户端收缩 max(下限, 视口 − 基线)；吸附条件 edge ∈ (内容宽−4, 内容宽) 吸到 max，渲染与滚动条位置同用吸附后偏移；列位置在客户端列之前的列不随 client_w 移动。视口右缘落末列 CJK 中缝 = ratatui 整字丢弃现象（默认视图也复现）——自适应收缩 + 吸附双修。
- **滚动条状态机三件成套：press 必配 release 与 drag 臂**（sb_hold/sb_drag 挂共享状态对全部模式生效，缺释放臂连发到死）；排查滚动交互先比对各 on_mouse 臂完整性。SbKey 五件套（enum/bar/max/scroll/set）新弹窗与既有弹窗完全同构。滚动条几何门槛是组件常量：min_len 是保守下限，盒高 < min_len 静默不渲染（表象「需求没实现」实为布局常量门槛）；可交互门槛 = 盒高至少 6——需求「可点」先核盒高，加 1 行是唯一不触碰 scrollbar 核心的解（动 hit/track 几何波及全部视图）。
- **视口跟随只在真实光标移动时武装**：光标类操作先边缘判定/前后状态对比再置 follow（边缘空操作重新武装 = 滚动被拽回）；滚动类操作解除跟随；set_text 预填落一致态；显式聚焦落缓冲末 + follow=true。点击定位与粘贴总是真实改变内容，保持无条件武装。
- **对话框焦点环扩展同步面：同名规则路由表必须同源同编号**：char/backspace/key/paste 四张分发表 + 渲染层 field_rects 索引与 focused 判定 + 数据层函数——「焦点编号错位」排查必须覆盖所有用到该编号的点（漏一处即两条路径永不同时为真的隐蔽死锁）。加一个字段 = 九处顺延锚点：nfocus、enter 按钮臂序、char 臂、backspace 臂、activate 映射、下拉跳转序号、渲染按钮 idx、field_rects 热区、键层多行 focused 分支。
- **页签状态快照还原**：每页签独立快照存「任务身份」而非索引（集合位移/收缩按 id 重定位）；还原后抑制 tick 视口跟随（同步 last_selected，否则 scroll_to_selection 把还原的 scroll 吸附回选中窗口）；三条 filter 变更路径收口单入口 set_filter（完成判据 = rg 写点普查归零）。还原 = 忠实恢复快照（含选中离屏态），夹紧 = 越界兜底——tick 层用上一帧 visible_rows、draw 层用当帧真容量，双层兜底不可互替（draw 层自愈落位在 empty 早退之后、max_items 之前，顺序错置 = 越界 panic）。
- **「选择索引 + 周期钳制」要求钳制计数与面板实际行数同源**（渲染行集 vs 钳制基线两处数据源引用同一索引），钳制基线错源 = 每 tick 复位选中、键鼠看似无效。
- **弹窗末列预算 = content_w − 末列起点偏移**（不是独立常量）：放宽窗口只涨 content_w 时末列自动变宽，右移列起点会吃掉末列预算。窄面板名称预算多预留 1 列；明细行瘦身必须连同前置分隔符成对删除（遗留孤立分隔符 = 行首悬挂）。
- **渲染层反终端自动链接注入**：VS15（零宽 Extend）+ 相邻 span 微差色双保险；注入点必须在显示切窗/折行分段之后（直接改缓冲污染数据源并使光标/点击映射失准）；共享组件经 no_link 参数收口。
- **递进量百分比渲染一律地板**：downloaded < total 时 floor 到 0.1%，收满才显精确 100.0%（向上取整使「接近完成」伪装成「已完成」）。
- **行尾追加文本必须先核行宽预算**：预算未给提示留位时追加即溢出，溢出形态极易误判为「渲染错位」而非预算错误；状态可观测性由 [状态] 徽标承载时行尾提示退役须全链清干净（参数/match 臂/常量/守卫随代码退役）。
- **作用面扩判优先收单点谓词而非扩散 if 分支**：协议/状态枚举再增员不需回改；尺寸未知返回空串即「不伪造 0 B」；Option 字段 + None 省略臂；tracker 报告值与连接值分离（两数据源两事件通道，混用把「本轮未应答」渲染成 0(0)）。
- **显示单位口径分层**：面板活速单点 fmt_speed（1024 进位四档，改判一处三面板生效）、输入层 fmt_speed_limit（KiB/MiB/GiB 整除链、非整倍数显裸 B/s、fmt→parse round-trip 锁定）、尺寸类 fmt_size 惯例不触碰——「显示层永远带明确单位」。
- **终端恢复排空窗保持 raw/ECHO-off 到 termios 恢复前最后一刻**：固定顺序 = 关鼠标捕获 → settle → 排空 → 恢复 termios → 关 paste/离备屏；排空用「截止时间 + 静默判定」双条件，不得首个静默即 break（termios 恢复后到达的字节被行规程立即回显上屏）；crossterm EventStream 后台线程持全局 reader 锁，poll 拿不到锁返回 Ok(false)——依赖 poll 的排空逻辑不能把单个 false 当「队列已空」，循环重试。
- **panic 钩子与被捕获恐慌**：存在「panic 被捕获并继续运行」路径时，钩子的终端还原必须配套循环内自愈（钩子还原置原子标记，TUI 循环每轮 swap 检查命中则重进 raw + alt screen 并 clear 重置双缓冲）——否则钩子反而成为花屏源头。
- **排序键必须轮内恒定**：sort 键含随机源且每次取键不同 → 比较器一致性 panic（浮点排序 partial_cmp+Equal 同样不是全序，一律 total_cmp）；随机化在排序入口取一次种子、jitter 纯函数化（同 (piece,seed) 恒定）。回归验证法：临时回退旧实现必须精确复现原 panic 消息。
- **帮助/锚点类硬断言随内容行数联动**：加帮助条目同步 grep 行数硬断言；列宽/内容宽常量改动同步 demo 镜像三处同步点，demo 独有面（无引擎故 toast/校验文案）不属同步面。
- **宽字表格与 demo 镜像**：demo 段表三元组语义与产品不同源（demo 在传窗取自活跃连接租用区间；恢复态合成前缀段，prefill 计数剔除前缀段防双计）；PTY 验证选中锚定用光标行标记而非屏幕包含（列表可见 ≠ 选中）。

## 配置与模板体系

- **config 三大标准表**：[common] 公共（download_dir/download_slots/max_speed + [[common.proxy]]）；[http] 引擎键 + 调优键；[bt] 引擎键 + 调优键，全部平铺表内不设子表。调优键 = 代码常量外置（缺省取 DEFAULT_* 常量），统一回退口径 0/负/非法 → 代码默认，并发类越界钳制 1–64。
- **退役键判别：无替代键 → 拒绝启动；有替代键 → 静默废弃**（判据 = 静默忽略后行为是否与配置书写者意图产生不可见偏差且无键可改）。退役键拒绝启动走显式检查表 + 专项错误文案。
- **config 解析失败三层语义**：反序列化层错误（语法错 + 键类型不匹配）= 启动致命（unwrap_or_default 是「改配置不生效」的根因载体）；语义非法值（0/负/越界/非法字符串）= 逐键回退默认；未知键 = 静默忽略（退役键除外）。浮点键整数写法容忍：Option<toml::Value> 通吃 Integer/Float。
- **限速单位三层口径**：config 解析 = 二进制 KiB/MiB/GiB 新规范 + 旧写法 KB/MB/GB 十进制兼容（单位表按后缀最长优先排列——旧表只有 mb/kb/b 时「512 MiB/s」被 b 后缀截断解析为 0 = 静默不限速）；对话框输入层二进制；裸数字恒为 B/s（解析与限速两函数同口径）。
- **限速预填显示规范**：GiB→MiB→KiB→B 整除链（非整倍数显裸 B/s），全部预填点接入，fmt→parse round-trip 锁定；修改窗口限速清空确认 = 回填任务级默认，添加窗口空输入本就回退默认——「空输入」语义两窗口统一为「跟随配置默认」。
- **模板钦定文本五件套**：①示例行活跃——首启 config.toml 直接可改值（消除键落根表被未知键忽略的坑）；②proxy 双示例块保持注释（激活 = 注入占位死代理）；③白名单取消注释精确到键名；④写配置/用例必须带表头（否则键落根表——用例假绿或假红）；⑤模板示例值与代码默认共用一源。
- **blacklist.yaml 损坏 = 空名单 + 警告非致命**（load 返回 entries + Option<warn>，警告并入 toast 通道）——与 config 致命口径分界；测试隔离门 = 持久化路径 Option<PathBuf>（生产 Some、测试 None）。
- **配置热加载（Ctrl+R）**：全局可达锚 = CONTROL 分支先于全部浮层模态分派；reload 臂序 = 无配置文件提示 → try_load Err 提示且 cfg 原样（全有或全无）→ Ok 走 apply：CLI 覆盖重应用（CLI --max-speed 单一权威登记点）→ max_slots 同步 → 引用消失 diff 落库转直连 → 运行任务端点比较发 Reconfigure → ApplyGlobals 单命令原子下发（全局限速与桶参数合一，burst f64 经 to_bits 过原子；运行中任务桶实例不被触及）→ 固定文案 toast。浮层打开时下拉重建三步序 = 从旧 options 取出 Choice → 重建 → 按 Choice 重找下标、缺失回退 0（直接保留旧下标在池长度变化时错位）。
- **代理引用消失三层约束**：修复锚 = 引用落库转直连 + 持久化（仅运行期兜底会被修改对话框重新注入旧名）；规格显式双对话框覆盖（添加 + 修改）的下拉重建与预填回退；改名 = 旧名消失 + 新名入池两个独立事件，按名字标识的引用不自动迁移。

## 重构与可见性手法

- **大文件机械分模块配方**：子文件头部放「绝对路径 use 块（原 `super::` 前缀一并转 `crate::app::` 等绝对路径——内联在函数体里的 `super::` 引用同样要转，只转头部 use 块必炸）」；顶层条目按消费面升级可见性（跨根消费 pub(crate)、子树内消费 pub(super)、单文件自足保持私有）；unused import 用 cargo fix 修剪后全目标重编兜底；共享常量留 mod.rs 经 glob 取用；职责分片按域。逐刀协议下跨刀过渡态：mod.rs 以私有 `use 子模块::项;` 桥接未迁出的消费块，消费块迁走后桥接随之退役（cargo fix 清）。拆分完整性机械验证 = cargo mutants --list 点数对账（原文件点数 = 各子文件之和精确相等，搬运不增减；描述多重集逐条比对可查语义漂移）；施工单逐项清单与编译错误冲突时以编译为准并勘误登记（实例：wrap_by_width 实为 popups/trackers 双侧消费，施工单「仅 meta 侧」有误——留 popups.rs 升 pub(super)，trackers_win 经 `super::popups::` 引用）。
- **>100 变异点文件拆分边界**：密度 0.06–0.30 点/行属交互/引擎层常态、无接口收窄收益、触及全模块签名与 pub(super) 链 = 不安全类不拆；App 神结构同理不拆（字段聚类清晰且模块边界由规则守护）。高 comp 函数定性法：先辨「本质路由复杂度」——改成 match 后臂数不变 ≈ 本质复杂度，臂体超过一屏或混杂无关行为才属可拆。 20261230 裁决实测：变异点 >100 十三文件（mouse 265/textfield 257/app-bt_dialog 238/ui-bt_dialog 197/popups 168/download 156/dialogs 154/tick 141/planner 140/dialog_keys 138/worker 129/writer 109/cmd 104）`cargo mutants --list` 复扫逐文件恒等，产品/测试区划界后无一混杂无关行为——全部登记不拆；缝合线两文件已于 coder 20261230 轮完成分模块：app/bt_dialog.rs 目录化五文件（mod.rs 纯声明 0 点 + magnet.rs 47 + tree.rs 43 + confirm.rs 148，Σ=238 与原文件恒等、描述多重集逐条恒等）+ ui/popups.rs 拆出 ui/trackers_win.rs（trackers 110 + popups 余量 58 = 168 恒等、多重集恒等）；其余十一文件维持登记不拆。
- **陈旧沿袭账目的销案核查法**：handoff 沿袭的「待裁决」项先核现行树载体——函数现存形态（行数/comp）+ 各轮 CRAP 正本复扫（载体行不存在即账目所指已在历轮拆分中消化）；销案写明证据链，不保留无载体引用（实例：request_end comp=95 账目，现行树 comp=1/4 行、正本无该行，销案）。
- **门面 re-export 可见性**：re-export 要求项自身可见性 ≥ 口径（pub(super) 项 + pub(crate) use = E0364）；纯数据类型下沉 model 时原位 pub use 保全部旧路径。pub(super) 语义随文件位置改变：迁出到子目录文件后从「crate 根可见」收窄为「子树内可见」——移动前先 grep 跨根消费点改 pub(crate)。crate 内跨私有 mod 嵌套的测试可达性用逐级 #[cfg(test)] pub(crate) use 链转发。
- **bin→lib lint 姿态搬运**：被含文件宽姿态时，窄姿态 crate 须模块作用域 allow 对齐（豁免收敛于包含视角，不外溢）；迁移类改动收尾必跑 clippy 全目标而非仅 build；迁入定义必须放在既有 #[cfg(test)] mod tests 之前。
- **CPD/克隆裁决**：「同体克隆语义分歧」判读必须穷举输入域证恒等/分歧，不能只看算子形态；跨 bin 自包含克隆的消除 = 被含文件自包含化（判据 = use 是否触达模块树外类型）；CPD 扫描域：tests/ 迁入 src/ 即进入扫描域，对账口径分侧报告；高频调用点保留本地薄委托（委托体 1 行不再与任何副本成对）。
- **CRAP 收敛两类拆分落点**：①纯函数提纯——主函数保留数据编排、子函数单一职责；②拆不动的登记而非硬凑（事件臂守卫链/分发核心/对话框路由）。表驱动化：多臂互斥布尔对映射到固定字符序列，输出字符序不变。死臂证明模板：「钳制在入口」是死臂证明的关键前提，跳过入口钳制单看分支 = 假阳性。
- **测试基建三难结构**：集成目标 #[path]/include! 重编译产品树 = 窄接口纪律 × 深度测试可见性同时成立的零代价机制；白盒集成测试内联到 src/ 零可见性损失（bin 单测上下文可见性 ≥ 挂载集成上下文）；不可内联残留面 = CARGO_BIN_EXE 上下文（留 tests/，多个可合并为单一 live 目标）。gen 剥头镜像退役 = 上下文测试 1:1 迁入产文件 cfg(test) 模块，守卫随之退役；保留镜像时改源必须同步重生成副本。
- **死代码三态处置**：①全仓零引用 → 删除；②仅 cfg(test) 引用 → #[cfg(test)] 转换（生产零负担而测试可见性不变）；③产品写/测试读 → allow 承重保留（字段即测试契约面）。孤儿辅助函数随唯一调用点退役。写-only 死状态判据 = rg 全引用按读写分类，写面覆盖读面缺失即死状态。
- **同构移植纪律**：抄写 demo 组件时键路由层是交互契约的另一半，必须成对接入（「渲染出来但按了没反应」先查路由表漏臂）；守卫几何依赖视口容量时容量必须从被测端常量重推；demo 同构 ≠ 口径逐字照抄，以规格无条件条款为字节权威；镜像死分支复核 = 同守卫 + 同布局算术；demo 永久豁免角色加工（守卫测试照常可跑）。
- **修 bug 先找「既有归一函数 + 未接线的路径」**：归一层位 = 语义归属处（目录归一在任务创建确认时、配置解析层保留原文）；共享重试计数按块不按 worker（接力续传时 per-worker 计数各自归零永不触发上限——Arc<HashMap<块号,次数>> 完成时清除）。
- **多源探测/代理证据观察纪律**：请求日志唯一事实来源契约靠分文件保持（旁路事件绝不混入主请求日志——行计数断言被污染）；代理轮证据只作形态参考不作定量判据（代理自身放大连接频率）；外网对表前必须对照复测环境基线。
- **「事件层数据源缺失型 bug」定位法**：渲染与消费端全绿时优先核对新路径是否还在发旧占位数据——事件载荷每字段都要有真实数据源，占位空集合等于关闭该 UI 功能；B 类快照（任务启动烘焙）烘焙点必须覆盖全部启动路径（漏一处 = 该路径网格恒空且被主路径绿测掩盖）。
- **UI 事件的权威单点**：并发速度/进度类显示字段变更先普查消费面再动手（入口唯一注入点 = 事件臂，显示层直读零改动即证零波及）；过滤/页签类状态迁移以「随态自愈」清理瞬态标记（周期性按态校验代替在全部状态出口逐一显式清理）。
- **页签分组谓词与状态枚举解耦**：同一 TaskState 在不同业务路径下可属不同 UI 世界——分组谓词由「进入该状态的入口」共同决定（is_done ∪ 入口登记集），不能只看枚举值；两页签不重不漏不变量保持。

## rustls 0.23 无验证客户端 builder 链（20261224-3）

- **危险 verifier 的正确链路**：`ClientConfig::builder_with_provider(ring::default_provider().into()).with_protocol_versions(&[&version::TLS13]).unwrap().dangerous().with_custom_certificate_verifier(Arc::new(NoVerify)).with_no_client_auth()`——`with_protocol_versions` 只在 WantsVersions 状态（builder_with_provider/builder_with_protocol_versions 之后）存在，`builder()` 直链没有；`dangerous()` 在 WantsVerifier 状态；verifier 后必须 `with_no_client_auth()` 收尾。自签证书服务端 TLS 握手探针（ServerCertVerifier 五方法全 assertion）按此写。ThreadId 无 Display 只有 Debug（format `{:?}`）。
