# 架构经验（移植期）

- **crate 分层契约**：libtorrent（协议/算法核心，无产品依赖）→ qbittorrent（应用层门面：
  LoadTorrentParams/Session/TorrentHandle + BT_backup 持久化）→ ezr src/bt（接缝层：
  BtTaskCmd/BtSpec→qbt 翻译 + Alert→Evt 翻译）。下层不得 import 上层；ezr 只与 qbittorrent
  门面 + 少量 libtorrent 纯函数（bencode/peer_id/info_hash）对话。
- **字节布局基准 = metainfo 文件表原序**（FR-PORT-03）：多文件种子 info.files 的顺序就是
  全局字节序；树控件 flatten 顺序仅作展示。本轮在 file_storage/torrent_info 层用交错
  目录 fixture 锁定（`[a/x, b/y, a/z]` 布局 file_at_offset 按 metainfo 序命中）——
  旧引擎「树序 flatten 当字节基准」的错位缺陷（十五轮登记）在移植层根治。
- **多文件路径含种子根名前缀**：TorrentMeta::parse 对 files 逐条 join `name/segments`，
  与 ezr 既有落盘布局（save_dir/<name>/…）和 UI 树根层收拢口径一致；改动会同时炸开
  「添加对话框根层仅根目录」「修改窗口进度表路径」「树根层数」三类测试——动此处必跑全量。
- **校验完成前不发 have 位图**（lt 语义）：对端在 checking 期只应收到 ext-handshake；
  位图由 `send_bitfields_after_check` 在 TorrentChecked 后补发。种子方早发空位图会让
  下载方误判「无可下载块」而永久空转——回环 e2e 曾抓到此缺陷。
- **peer 事件帧带来源标识**（PeerFrame{addr, evt}）：多连接下事件无来源会错记到任意
  peer；以 SocketAddr 为 peers 表键 + 帧携带来源，是 torrent actor 正确路由的前提。
- **入站握手在 accept 层解析后随流移交**（(TcpStream, addr, Handshake) 三元组下传），
  PeerTask 不重复读握手；否则入站连接在等一个已被消费的握手而挂死——单线程 current_thread
  测试里表现为 30s 超时假死。
- **事件契约是接缝层的全部职责**：ezr 应用层消费的 BtProgress/BtConns/BtTrackers/
  BtVerified/BtDone/BtStopped/BtFailed 字段语义不变，UI 零改动即可全量测试保持。
  改引擎内部行为时先在 alert_to_evt/run_inner 翻译层核对契约，再动 lt 内部。
- **DHT 路由条目是「主机名:端口」不是 SocketAddr**：dht.libtorrent.org 等引导项需要
  运行期解析；DhtClient::lookup_peers 在查询时经 tokio::net::lookup_host 解析，
  启动层只做形状校验（host 域字符集），不做 DNS——否则单测环境必产「解析失败」告警噪音。
- **同步构造器走 std socket + from_std**：tokio::task::block_in_place 在 current_thread
  运行时上 panic（"can call blocking only when running on the multi-threaded runtime"）；
  引擎同步入口（EngineHandle::start）需要 DHT 句柄时用 `start_sync()`（std::net 绑定 +
  set_nonblocking + tokio::net::from_std），异步入口仍可用 async start。
- **手写 Default 不可被 derive 顶掉**：SessionConfig 曾在加 listener 字段时把手写
  Default impl 误替换成 builder 方法 + derive(Default)，listen_addr 变空串——bind("")
  报 "invalid socket address"，e2e 全挂在起点。结构体带非平凡默认值时避免 derive(Default)。
- **SessionConfig::listener 用 Arc<std::net::TcpListener>** 携带外部监听 socket：
  同一 socket 在 ezr（EngineShared 持有）与 lt session（accept 循环）间共享，
  from_std 前 try_clone，避免部分移动。

By coder, 20261218 移植轮。
- **入站位图事件后必须刷新兴趣**：PeerEvent::Bitfield 更新 refcount 后要立即
  `refresh_interest()`——真实世界种子主动连入下载方（入站臂）时，位图在握手后
  以独立事件到达，下载方靠这次刷新才会发 Interested/请求。回环 e2e 两端都是
  出站拨号、位图随握手帧一次捕获，测不出该缺陷；必须用 PeerTask 直连夹具
  （假种子拨入真下载方）才能照出。
- **坏片封禁链三段式**（FR-PORT-08）：lt torrent actor 在 recheck_piece 失败臂
  检测 → services.ip_filter.add_rule（会话级、跨种子生效）+ 移除槽位断开 +
  PeerBanned{addr, reason:"bad_piece"} 告警；ezr ensure_global 全局分发器把
  alert.banned_peer() 灌 EngineShared.blacklist_add_with → blacklist.yaml 持久化。
  banned_peer 解析要兼容 v6 `[::1]:port` 括号形态（strip_prefix('[') 臂）。
- **lt 告警是 per-torrent 通道，session 通道是摆设**：start_session 对传入的
  alert_tx 仅 `let _ =`（不汇聚）；每个 add_torrent 自带告警通道。测试要收某
  torrent 的告警必须自持该通道的接收端——把接收器给 start_session 会永远收不到。
- **super-seeding 运行期开关要留 full_bitfield_sent 守卫**：开启前已收到完整
  位图的对端不适用独占约束（它已知道你有全部片）；位图广播路径置位、逐 have
  路径不置位，on_request 以 owner_ok || full_known 放行；关断时对从未见过整
  位图的对端逐 have 补齐（协议上 bitfield 只允许紧跟握手，事后补位图违规）。
- **BEP-51 参数照抄 lt dht_storage.cpp**：interval 默认 21600 且 clamp [0,21600]、
  samples 上限 20（infohashes_sample_count_max）、抽样 = reservoir（每键以
  剩余待取/剩余候选概率入选，roll >= to_pick 跳过）、缓存新鲜判定
  `interval>0 && created+interval>now && count>=max`（缺一即重抽）。
- **LSD 双多播锚**：BEP-14 v4 239.192.152.143 + v6 ff15::efc0:988f，报文文本
  Host 恒 v4 形态（lt broadcast_socket 同源）；v6 发送臂必须独立 [::]:0 socket
  ——v4 socket 不能发 v6 目标，双投递要按端点族各自绑定。

By coder, 20261218 移植轮二（qbt 合并 + 反吸血 + super-seeding + BEP-51）。
