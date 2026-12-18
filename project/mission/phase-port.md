# port · BT 引擎移植基线：libtorrent v2.1.3 + qBittorrent v5.3.1（第 port 期详细需求）(v1.1)

> 期号：**port**（分期模式；需求大纲见 `../mission.md` v2.0）。
> 本文档是 port 期的唯一需求详述依据：port 期的 feature 与 QA 文档依本文生成。
> 授权来源：操作者 20261218 chat 指令——「执行 six-pack/coder，授权直接移植 qtorrent v5.3.1
> 和 libtorrent v2.1.x 代码，用 rust 编写；全面移除已有的 ezr 的 bt 下载代码，只保留 ui 界面
> 和交互，完全移植 qtorrent v5.3.1；libtorrent v2.1.x 也用 rust 重写；原来的 spec、代码、
> 辅助代码、测试、qa、经验文档等相关文档一起精简清理」；ezr 不需要兼容旧的版本。
>
> **v1.1 结构注记**（第二轮移植轮次落盘）：
> ① crates/qbittorrent 独立 crate 退役，整体并入 `src/bt/qbt/`（五文件：mod/
> download_priority/info_hash（含 PeerInfo）/resume_data_storage/session），Cargo 仅保留
> libtorrent 一个 path 依赖；旧接缝面 BtError/REQUEST_BLOCK_LEN 随精简移除，
> BtTaskCmd 新增 SetSuperSeeding(bool)。
> ② 反吸血（FR-PORT-08）、tracker/DHT/lsd IPv6 紧凑面（FR-PORT-09）、super-seeding
> （FR-PORT-10）、DHT BEP-51（FR-PORT-11）四项从遗留清单转入本期实现。

## 一、移植对象与产物结构

- **crates/libtorrent（v2.1.3）**：libtorrent 2.1.3 核心子系统的 Rust 重写
  （参照 tag `v2.1.3`，沙箱 `.tools/libtorrent-2.1.3/`）：
  - 基础层：bencode（含 info-span 精确字节切片）、bitfield、info_hash（SHA-1 + hex/base32）、
    peer_id（指纹 `-LT2130-` + 客户端识别表）、magnet_uri（xt hex/base32、dn、tr）。
  - 元数据层：file_storage（**字节布局基准 = metainfo 原序**——树序 flatten 仅作展示，
    交错目录布局守恒，根治旧引擎 PieceMap 错位缺陷）、torrent_info（pieces 数目与文件总量
    自洽校验；多文件路径含种子根名前缀，与旧 ezr 落盘布局一致）、resume_data
    （libtorrent resume file v1 格式 + qBt-* 键族）。
  - 算法层：piece_picker（稀有度优先、块位图、end-game 重复申领、abort 重申领、优先级过滤）。
  - 线协议层：peerwire（BEP-3 消息族、BEP-10 扩展握手、BEP-9 ut_metadata、BEP-11 ut_pex）、
    peer（带来源标识事件帧、入站握手零次重复消费）。
  - 发现层：tracker（HTTP announce 参数序与 lt `http_tracker_connection.cpp` 同源、
    紧凑/字典双解析、BEP-15 UDP tracker、chunked HTTP）、dht（BEP-5 KRPC 四查询、
    token 5 分钟旋转窗、节点表、get_peers/announce_peer）、lsd（BEP-14 多播文法）。
  - 会话层：torrent actor（checking/fetching-metadata/downloading/seeding/paused/stopped
    状态机、choke/upload_slots、做种上传、逐文件到手字节、tracker 生命周期与退避）、
    session（TCP 监听与入站握手路由、DHT/服务编排）、alert（typed alerts）、
    storage（tokio 随机读写、整片回读 SHA-1 校验、recheck_all、逐文件到手字节分摊）。
- **src/bt/qbt/（v5.3.1，qBittorrent 应用层移植，参照 tag `release-5.3.1`；原独立 crate
  于第二轮轮次并入）**：download_priority（qBt 源值序）、info_hash（InfoHash + PeerInfo）、
  LoadTorrentParams、Session/SessionSettings（应用层会话门面，内部委托 lt session）、
  TorrentHandle、BencodeResumeDataStorage（`BT_backup/<infohash>.fastresume` + `.torrent`
  三件套，qBt `bencoderesumedatastorage.cpp` 同源键族）。
- **src/bt/（ezr 接缝层）**：旧自研引擎 16 文件全删，替换为 5 文件接缝——
  `mod.rs`（BtTaskCmd/SeedPeers/SetSuperSeeding 面保持）、`dht.rs`（DhtHandle 门面 +
  主机名路由语义）、`lsd.rs`（LsdHandle 门面）、`metasession.rs`（磁力元数据会话：
  DHT + tracker + BEP-9，MetaEvent/Progress/Ready 契约保持）、`engine.rs`
  （BtSpec→qbt Session 适配、Alert→Evt 翻译、BtProgress/BtConns/BtTrackers/
  BtVerified/BtDone/BtStopped/BtFailed 事件契约保持、PeerBanned→blacklist 持久化）；
  另含 `qbt/`（qBittorrent 应用层五文件，原独立 crate 并入）。
- **ezr 应用层**：engine/supervisor 的 BtSpec（新增 super_seeding 字段）、model/bt 的
  BtFile/BtSidecar/BtTaskData（新增 super_seeding 持久化字段）、app 层对话框/窗口全部
  保持；UI 界面与交互零改动（仅新增 S 键超级做种开关与任务级 toast）。

## 二、FR-PORT 需求条目

- **FR-PORT-01 引擎回环下载**：两个 ezr 进程（或进程内两个 session）分别做种子与
  下载方，下载方经 SeedPeers 注入种子地址后完成全部 piece 下载、逐片 SHA-1 校验通过、
  落盘内容与种子内容逐字节一致、完成后自动转做种态（libtorrent 主线语义）。
- **FR-PORT-02 磁力元数据获取**：无 .torrent 文件时经 DHT get_peers 发现 peer，
  BEP-9 ut_metadata 分片拉取 info dict，重组后 infohash 校验通过才建任务
  （qBt magnet 语义）。
- **FR-PORT-03 元数据序字节布局**：多文件种子的字节布局与写盘映射以 metainfo
  文件表原序为基准（目录交错排列不改字节序）；树控件 flatten 仅作展示层。
- **FR-PORT-04 校验后位图**：checking 完成前不向对端发送 have 位图（lt 语义），
  校验完成后向已连接对端补发；trusted piece 快照采信与全量 recheck 两臂保持。
- **FR-PORT-05 客户端识别与指纹**：本端 peer_id 指纹 `-LT2130-`（libtorrent 2.1.3
  移植标识）；对端客户端名识别沿用 102 项映射表 + BEP-10 v 自报名优先。
- **FR-PORT-06 事件契约保持**：ezr 应用层消费的 BT 事件族
  （BtProgress/BtConns/BtTrackers/BtPeers/BtVerified/BtDone/BtStopped/BtFailed）
  字段与语义保持——UI 面零改动（只保留 ui 界面和交互）。
- **FR-PORT-07 fastresume 持久化**：qBt 同构 `BT_backup/<infohash>.fastresume`
  bencode 键族（file-format/file-version/qBt-*），做种/暂停态可落盘重建。
- **FR-PORT-08 反吸血 ip_filter**（qBt 5.3.1 IPFilter/FR-02-30 语义恢复）：
  libtorrent ip_filter（单 IP v4/v6 + CIDR 规则表、access 判定、批量灌入）接入三层——
  session 入站握手路由拒绝、torrent actor 拨号 offer_peer 拒绝、EngineShared
  blacklist.yaml 启动种子灌入；运行期封禁三臂——手工/自动 add 同步 filter，
  **坏片对端（SHA-1 校验失败）即时断开 + 会话级封禁 + PeerBanned 告警→
  blacklist_add_with 持久化 blacklist.yaml**；重启后按名单拒连。
- **FR-PORT-09 IPv6 紧凑面**：HTTP tracker `peers6` 18 字节紧凑解析并入 peer 列表
  （BEP-15 响应同构）、DHT get_peers values 6/18 双宽度解析、LSD v6 多播锚。
- **FR-PORT-10 super-seeding**（lt `super_seeding` 同源）：种子端不广播位图、逐片
  独占分配（每 peer 一次一片）、peer 完成 piece 后再分配下一片、未分配片的块请求
  拒绝、关断后逐 have 补齐；全链开关 TorrentParams/Cmd::SetSuperSeeding/
  BtTaskCmd::SetSuperSeeding/Cmd::BtSetSuperSeeding/S 键 + BtTaskData 持久化。
- **FR-PORT-11 DHT BEP-51 sample_infohashes**：客户端查询构造/解析（target 必填、
  interval/num/samples/nodes）、节点响应分支（interval 默认 21600 秒截断上限 21600、
  num 汇报全量、samples ≤ 20 条 20 字节串接、reservoir 同源抽样、interval 窗口内缓存
  不重抽）。

## 三、遗留与未移植面（登记，非本期范围）

uTP（BEP-29）、MSE/PE 加密（BEP-10 保留位加密协商）、WebRTC 数据通道传输
（旧引擎 webrtc 面随移植退役）、i2p/socks tracker 通道、HTTPS tracker、
DHT BEP-32 IPv6 节点表、LSD v6 组播接收（双锚发送臂已落、入组收包未接）、
share-mode、磁盘 IO 线程池与预读、
BEP-40 可变的 infohash（v2）、piece picker 的 file-priority 高精度边界调度、
tracker/DHT/lsd IPv6 真实外场验证（本地回环已验，真实 v6 swarm 未验）。
以上面以 libtorrent/qBittorrent 后续版本移植轮次续接。
