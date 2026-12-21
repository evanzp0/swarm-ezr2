
# 架构经验

## libtorrent v2.1.x 余量移植轮（20261218 第二轮，six-pack/coder）追加

- **BEP-52 merkle 校验的零叶填充语义分两层，piece 层哈希按「槽位折叠」口径计算**：块叶超出文件 EOF 的填充值是「32 字节全零值」（ZERO_LEAF），不是「零块的哈希」——规范原文 "remaining leaf hashes beyond the end of file required to construct upper layers of the merkle tree are set to zero" 指叶哈希值置零，建树时零叶直接参与折叠（fold(ZERO, ZERO) ≠ hash(0u8×16K)）。piece 层哈希 = 对该 piece 覆盖的 B_pow 个叶槽位折叠（真实块叶 + 越界 ZERO_LEAF 补齐到 2 的幂）；树高 ≤ piece 粒度时（小文件单 piece 文件）槽位数取 2^h，哈希即根。piece layers 数组的 m = ceil(file_len/piece_len) 条目与概念层 2^(h-g) 条目差集 = 纯零子树（确定性 zero_subtree(k)），重建根校验在 MerkleFile::from_parts 完成。**判据：实现 merkle 类协议先分清「填充值是零还是零的哈希」与「部分覆盖节点的槽位口径」，用 build→from_parts→逐 piece verify 的对称闭环测试钉死（build 侧与 verify 侧共享同一套 fold 原语防口径漂移）**。
- **PieceMap 双布局：v1 连续流（文件偏移累加）与 v2 间隙流（文件按 piece 对齐、间隙无哈希）**：BEP-52 要求非空文件对齐 piece 边界（间隙字节不属于任何文件、无哈希可验），PieceMap::new_v2 的 file_offsets = 对齐累加（acc = align_up(acc+size)），covered 集合只含选中文件区间命中的 piece（间隙 piece 永不请求/永不可验），piece_len(p) 按「 owning 文件」取 min(P, f_end − p·P)（间隙/越界 = 0，引擎请求块数随之为 0）。v1 侧累加口径零改动；分派锚 = PieceMap::for_meta（V2 → new_v2，V1/Hybrid → new）。**判据：piece 寻址语义随 metainfo 版本变化时，布局（偏移/覆盖/片长）是三个独立决策点，不能共用一套累加公式**。
- **hybrid 种子的双重校验 = 同一 piece buf 的两种提取**：v1 网格（含 pad 文件）与 v2 网格（无 pad、对齐）字节流逐字节一致（pad 恰填满间隙），同一 piece 数据 sha1 全长校验 + v2 merkle 按「文件在 piece 内的 overlap 子区间」提取校验（buf_off = max(f.start − p·P, 0)）；V2Verify::verify_piece 以 stream_piece 布尔区分两种 buf 形态。hybrid 解析期强制 v1 非 pad 文件大小序列 == v2 文件大小序列（不一致即拒绝——BEP-52 升级路径要求内容同一性校验）。**判据：双格式兼容校验不是「二选一通过」，而是同一字节流的两种承诺各自兑现；提取函数要按「buf 是全长流片还是文件自有片」参数化，不复制两套校验函数**。
- **ut_holepunch 中继的发送端 id 是「对端声明 id」的又一出站点**：BEP-55 二进制载荷（msg_type/addr_type/addr/port/err_code 全大端，err_code 恒在场、非错误消息为 0——12/24 字节定长，不是变长 bencode dict）；中继（收到 Rendezvous 的一端）向两端发 Connect 时，各自取其 ext_map 声明的 ut_holepunch id，未声明者静默不发（宪法口径：忽略）。Connect 到达后经 candidates 注入 + fill_peer_slots 走既有拨号路径（TCP 直连——本实现无 uTP，BEP-55 原文为 uTP 发起，偏差登记）。**判据：新增扩展消息时沿用「出站 id 一律取 st.ext_map」纪律；BEP-55 载荷是定长二进制而非 bencode，解析校验严格等长**。
- **端口映射客户端（NAT-PMP/UPnP）按会话级任务编排，生命周期与 DHT/LSD 同级**：NAT-PMP（RFC 6886）= UDP 53571 定长帧（map 请求 10 字节！version+opcode+端口×2+lifetime），重试窗 250ms 指数退避 ×5；UPnP = SSDP M-SEARCH（单播目标可注入便于测试）→ 设备描述 XML 服务扫描（WANIPConnection/WANPPPConnection 过滤）→ SOAP AddPortMapping（SOAPACTION 头 + fault errorCode 透传）。ezr 侧 nat::spawn 会话级任务：映射成功一次 + lifetime/2 周期续约，结果经 Evt::Toast 通报（成功不带 ⚠、失败带）；配置键默认 false（沙箱/测试环境不外呼），匿名模式强制禁用。**判据：端口映射是「会话资源」不是「任务资源」，放 EngineHandle::start 与 DHT/LSD 同层；测试用可注入目标地址的 SSDP + 假 HTTP 路由器端到端，不依赖真实网关**。

## libtorrent crate 边界：协议核心 + 引擎编排层全量下沉、门面再导出保路径（20261220 architect 收口）
- **现状（销 20261106 登记「引擎编排层下沉」待办）**：`project/ezr/libtorrent/`（cargo
  workspace 成员）承载 BT 协议核心 = bencode/metainfo/magnet/metasession/tracker(http·udp·
  ws)/dht/lsd/peer/peer_id/pieces/webrtc/proxy/tunables/model/error/**throttle**/
  **engine/{mod,conn,peerwire,pieceio,trackpool,shared}**——引擎编排层（原 ezr bt/engine
  五文件 16.7k 行）已整体下沉；ezr 保留 UI/app/model 与 HTTP 引擎（EngineHandle/
  EngineShared/supervisor）。前置解耦四轴：①EngineShared→BtShared（BT 资源面单源，见下节）；
  ②sidecar（BtSidecar/BtPartialPiece/BtPartialBlock + save_json_atomic/remove_missing_ok
  + sidecar_path_of 移 libtorrent::model，crate::model:: 路径经 bt.rs 再导出保持）；
  ③testenv（uniq_tmp_dir + sidecar_path_of → libtorrent testutil/model，引擎测试随迁）；
  ④throttle（libtorrent::throttle，HTTP/BT 共享同一 Arc<Throttle> 实例，HTTP 热调经
  EngineShared.bt.dl_throttle().set_rate 直达同一桶）。
- **门面纪律**：`ezr/src/bt/mod.rs` 只做 `pub use libtorrent::…` 再导出 + BtTaskCmd
  （app↔engine 命令契约），ezr 侧 `crate::bt::tracker::…` 等路径全部保持；BT 域类型
  （TrackerUrl/PeerTransport/BtFile/covered_pieces_of/BtTunables/DEFAULT_*）以
  `pub use` 从 model/bt.rs、model/config.rs、supervisor/mod.rs 回流，调用点零改动。
  迁移后全量基线 = 1740 → ezr 1584P + libtorrent 171P（167 测试随模块迁出）。

## socks5 隧道免包装：握手后同一 TcpStream 即隧道 + UdpChannel 单路径
- peer TCP 连接走 socks5 不需要新连接类型：CONNECT 握手消耗同一条 TcpStream 的读写，
  握手完成后该流即隧道本体，`run_peer_loop`（吃裸 TcpStream）零签名改动；策略门 =
  `engine::bt_socks5_endpoint`（ProxyKind 非 Socks5 → None → 直连）。
- UDP 走 RFC 1928 UDP ASSOCIATE（控制连接保活 + 中继帧 [RSV,FRAG,ATYP,ADDR,PORT]），
  `UdpChannel::{Direct,Relay}` 枚举单路径贯穿 announce_udp/udp_roundtrip，Direct 臂
  send_to/recv_from、Relay 臂加帧去帧；BND.ADDR 为 0.0.0.0 时以代理服务器解析 IP 补全
  （curl 同口径）。中继帧头最小 10 字节（v4），recv 缓冲按 buf.len()+10+268 预留。

## metainfo 序 = 字节布局锚，树序仅展示序（交错目录布局缺陷链）
- **缺陷**：对话框树（bt_build_tree/bt_tree_files DFS）会把 metainfo 交错目录
  （`[a/x, b/y, a/z]` → 树序 `[a/x, a/z, b/y]`）重排，PieceMap::new 以落库 files 为
  字节布局基准时 write_plan 偏移偏离真实全局布局——piece 哈希过验后数据写错文件偏移
  （静默损坏）；全部历史夹具均为树序==metainfo 序故未显形。
- **处置**：任务创建/修改确认落库前经 `files_in_metainfo_order(meta.files, 树flatten)`
  按 path 回映射勾选态（libtorrent/src/pieces.rs 交错 fixture 两件 +
  bt_dialog 纯函数映射 + e2e 交错夹具各一件）；引擎 bt_file_bytes/bt_prog_files 与
  spec.files 同为 metainfo 序，索引对齐语义反获增强。旧档不迁移（操作者钦定不做旧版
  兼容）。判别要点：PieceMap 偏移类缺陷在"哈希过验"下不可见，必须用交错布局夹具。

## DHT 收敛后重查找死亡：on_tick 订阅循环 None 分支 continue 跳过重启链
- **现象**：live 实测 90s 内路由表恒为 4、q_out 仅每 5s +1（仅 ping），首轮 lookup 收敛并 announce 后 DHT 完全静默，peer 发现量停滞（trackers 窗口 DHT/PeX 行个位数的直接根因）。
- **根因**：`on_tick` 订阅循环里 `let Some(lu) = sub.lookup.as_mut() else { continue; }`——首轮 lookup 收敛后 `sub.lookup = None`，此后每个 tick 都在 None 分支 `continue`，位于其后的 `last_lookup >= RETRY_QUERY_SECS → start_lookup` 重启链永不可达。
- **处置**：announce 块改 `match sub.lookup.as_mut() { Some(lu) => {...}, None => Vec::new() }`（不 continue），`last_announce/lookup` 重置加 `if sub.lookup.is_some()` 守卫，重启链对 None 状态可达；契约单测 `converged_lookup_restarts_after_retry_window`（超窗必重启）与 `converged_lookup_holds_until_retry_window_elapses`（未到期不重启）双臂锁定。修复后 live 90s：路由表 4→42、q_out 28→139（每 30s 一轮新 lookup）、peer 推送 ×26。

## 发现中继 spawn_blocking 无界 recv + 订阅 sender 常驻 → 进程退出等满 shutdown_timeout 5s
- **现象**：BT 任务运行中按 q 退出 UI 后约 5.4s 才返回终端提示符（无任务仅 0.44s）；`rt.shutdown_timeout(5s)` 等满全程。
- **根因**：`bt/engine/mod.rs` 的 `subscribe_discovery_dht/subscribe_discovery_lsd` 中继用 `spawn_blocking` 跑 `raw.recv()`（无超时阻塞）：会话 rx 关闭后只有"再来一条消息才能触发 blocking_send 失败"这一条退出路径，而任务结束时 DHT/LSD 已停投递；且 LSD 的 `LsdCmd::Unregister` 只清 `owned` 不清 `subscribers`，订阅 sender 永久常驻使 `raw` 永不 Disconnected——中继卡死，spawn_blocking 未完成，shutdown_timeout 等满 5s。
- **处置**：抽 `spawn_hint_relay`（`recv_timeout(200ms)` + 超时分支查 `tx.is_closed()`，镜像 `bt/metasession.rs` 既有 abort+timeout 惯例），两处中继改调用；LSD `Unregister` 同时 `subscribers.retain` 移除该 infohash 订阅。单测三臂：无消息 rx 关闭 ≤1s 退出（旧实现必卡死）、转发后 blocking_send 失败退出、unregister 清订阅。实测退出 5.44s→0.52s。

## DHT 节点对同 target 重复查询返回空 nodes：路由表增长依赖 target 多样性
- **现象**：live 取证：transmissionbt 首轮 find_node 回 8 节点，后续同 target（self_id）查询与 ping 回 nodes=0；表在 9 节点冻结。
- **根因**：主流实现（libtorrent 系）对同一 client 的重复查询去重，不重复下发同一节点集；固定 `self_id` 作 refresh target 使每次刷新拿到已入表的重复列表。
- **处置**：表刷新（TABLE_REFRESH_SECS 周期）改随机 target（`random_node_id()`），使每轮刷新引入新节点集；lookup 修复后每 30s 以 infohash 为 target 亦天然多样化。实测路由表 90s 内 4→42。`table_refresh_uses_random_target_not_self_id` 单测以本地探针 socket 锁定 target 非法性。

## bt_concurrency 默认与计数天花板：DHT/PeX 行计数 = 按来源旗标统计的已连接 peer
- **现象**：qBt 同磁力 DHT 行十几、PeX 行二十几，ezr 个位数——除 DHT 发现量外，`discovery_counts` 只统计**当前已连接** peer 的来源旗标，天花板 = bt_concurrency（默认 20）。
- **处置**：默认 20→64（ezr 校验范围上限；qBt MaxConnectionsPerTorrent 默认 100，sessionimpl.cpp:546 锚点），使来源计数上限对齐 qBt 量级。模板与预填断言同步，规格面（01-config-template.feature 键值行、mission D 值）登记待 specifier 同步。

# 架构经验

## 对话框滚动条状态机三件成套：Down→sb_press 必须paired Up→sb_release、Drag→sb_drag_move
- **现象**：HTTP 添加/修改 cookies 盒与 BT trackers 盒「滚动条 + 上下箭头交互全错、命令
  窗口正确」——对话框内点一次滚动条箭头后连发永不停止（`sb_hold` 每 120ms 步进到钳制
  边界，用户随后滚轮下滚被持续拽回，即「向下滚动自动向上回滚」）；滑块拖拽无响应；
  按压高亮卡死。多轮修 `MultiLineBuf` 跟随语义/set_text 落点都不见效，因为真凶不在
  多行缓冲层。
- **处置**：`on_mouse_dialog`（src/app/mouse.rs）Drag 臂补 `sb_arrow_follow` +
  `sb_drag_move`（`sb_drag` 活跃时优先消费再落窗体拖拽），Up 臂两分支（x_press 与普通）
  补 `sb_release()`，并镜像命令窗口的 ✗ 闭锁拖出解除（Drag 内 `x_press =
  pointer_in(popup_close_rect)`）；ezr-demo 同款 Drag 臂补 `sb_arrow_follow`（demo 的
  release/拖拽路由原本就齐，产品侧反而缺失）。
- **根因**：命令窗口与其余面板（help/pieces/trackers 弹窗/主面板）鼠标处理器都有
  「Up→sb_release、Drag→sb_drag_move/sb_arrow_follow」臂，唯独对话框处理器只在 Down 里
  `sb_press` 而无释放与拖拽臂——`sb_hold/sb_drag` 挂在 App 上与面板无关，
  `tick.sb_hold_tick` 对所有模式生效，不释放就连发到死。**新面板接入滚动条时
  press/release/drag 三臂必须成套搬运**；排查滚动交互问题先比对各 `on_mouse_*` 处理器
  的臂完整性，再怀疑滚动原语与跟随语义。

## 任务启动必须经槽位单点路径，协议分流集中在 tick 层
- **现象**：BT 任务获槽后被发 HTTP `Cmd::Start`（url=本地 .torrent 路径），HTTP 引擎报
  「builder error: relative URL without a base」并被归类为「网络错误」；确认添加 BT 还有
  一条绕过槽位的立即 `StartBt`，与槽位路径构成双重启动。
- **处置**：启动收口到 `tick_grant_and_start`/`send_retry_start` 两处，按协议分流——
  BT 走 `start_bt_from_slot`（读种子 + 解析 + `make_bt_spec` + `Cmd::StartBt` +
  Queued→Downloading；读取/解析失败 → Fatal「无法读取种子文件」并释放槽位），HTTP 保持
  原路径；`dlg_confirm_add_bt` 移除立即 `StartBt`，非暂停添加一律入队等槽。
- **根因**：槽位路径是 BT/HTTP 统一的单点启动入口，任何绕过它直接给引擎发启动命令的
  路径（对话框确认、未来的右键菜单等）都会与槽位路径双重启动，且槽位路径不知道该任务
  的真实协议就会误用 HTTP 管道。新增任务入口时只创建 Queued 任务，启动一律等槽。

## 速度统计的喂窗义务在协议事件路径，采样点只读不喂
- **现象**：BT 任务下载进度正常推进（任务行已下载字节在涨）但速度恒显示 0；HTTP 任务
  同版代码速度正常。
- **处置**：协议进度事件处理器必须喂 `self.windows` SpeedWindow（镜像 `Evt::Progress`
  的口径：push (now, 累计字节数)，缺窗则建）；`on_bt_progress` 补喂窗且仅下载态喂
  （做种态不重建窗——on_bt_done 已清窗，滑窗生命周期只属下载态）。
- **根因**：速度采样单点在 `tick_speed_and_session`，只从 `self.windows` 读速率
  （get_mut miss 即采样 0.0）；喂窗点却分散在各协议事件路径——HTTP 在 `Evt::Progress`
  喂窗，BT 的 `Evt::BtProgress` 只更新任务字段不喂窗。不变式自查口径：**「进度字段
  更新 ≠ 速度统计生效」**，新协议/新事件路径的两条义务（更新任务字段、喂速度滑窗）
  必须成对出现；终态路径（done/stopped/failed/pause/delete）成对清窗。

## TUI 退出路径：输入排空窗必须保持 raw/ECHO-off 到 termios 恢复前最后一刻
- **现象**：按 q 退出后终端出现 `35;62;12M` 乱码（SGR 鼠标移动事件；`ESC[<` 被终端
  模拟器当未识别 CSI 吞掉，余下部分直接上屏）。
- **处置**：`restore_into` 固定顺序＝关鼠标捕获 → settle(50ms) → 排空循环 → 恢复
  termios → 关 paste/离备屏；排空循环用「截止时间 + 静默判定」双条件
  （RESIDUAL_MIN_SPAN 80ms / QUIET 40ms / CAP 250ms），不得用「首个 5ms 静默即
  break」。项目 `unsafe_code = deny`，字节级 ioctl 排空不可用，用 crossterm 公开
  poll/read 即可（排空循环对「锁被占用时 poll 假阴性」免疫：循环重试而非 break）。
- **根因**：web 终端经中继有在途延迟，`?1006l` 写出后仍有鼠标字节晚到；termios 恢复
  （ECHO on）后到达的字节被 tty 行规程**立即回显上屏**（这才是乱码的直接机制，
  比残留队列被 shell 读到更早发生）；旧排空在首个静默间隙就退出，在途字节必然漏。
  另外 crossterm `EventStream` 后台线程以无超时 `poll_internal(None)` 长期持有全局
  reader 锁，`crossterm::event::poll(timeout)` 拿不到锁时直接返回 `Ok(false)`
  （假装无事件）——任何依赖 poll 做排空的逻辑都不能把单个 false 当「队列已空」。

## BT peer 池（候选 × 退避重试 × 断开即补位）替代一次性 tried 集合
- **现象**：tracker 一次返回的 peer 全部进 `tried` 集合且永不清除——连接失败/断开的
  peer 不再重试，tracker 再返回同批 peer 也无动作；swarm 内其他 peer 上线后 ezr 永远
  不连它。叠加监听只绑 127.0.0.1，局域网 peer 连不进来，表现为「只连一个可达 peer、
  断开后不重连、不上传」。
- **处置**：①监听 `0.0.0.0:0`（announce 端口 = 真实监听端口，LAN 可入连）；②tracker
  响应只喂**候选池** `HashMap<(ip,port), PeerCandidate{fails,last_try}>`，2s sweep 按
  「未连过/未拉黑/冷却到期」补满到 concurrency（冷却 = 5s×2^fails 封顶 120s，连接成功
  清零 fails）；③PeerIn::Closed 立即触发补位扫描（断开即重连，不等 sweep）；④握手响应
  peer_id 与本机相同 → 判定连到自身，关连接并把该候选移出池。
- **根因**：「tracker 一次响应 = 一次拨号机会」的模型下，任何瞬时失败都被放大成永久
  失败；正确模型是候选池常驻、连接机会周期性再生成（libtorrent policy 的 connect
  candidates 等价物）。

## libtorrent 策略移植三件套：选块 / ENDGAME / 固定槽 choker
- **选块**（piece_picker）：`order_wanted` = 部分到达的 piece 优先（已到块数降序）→
  稀有度升序（可用副本数）→ 同稀有度随机抖动（xorshift jitter，per-call 变化）。全局
  认领集（claimed = 各 conn inflight ∪ partial 已到块）防重复下载。
- **ENDGAME**：正常轮（跳过被认领块）无块可发且管线未满时进入：允许重复请求他人已认领
  的块；任一块到达即对其他 conn 的同块在飞请求发 Cancel（`on_block` 入口统一处理，非
  endgame 时天然无重复、无副作用）。判定 `endgame_active` = 所有未完成 piece 的所有块
  都被认领。
- **反吸血 choker**（fixed slots choker）：每 10s（unchoke_interval）重算——仅
  interested peer 参与，按「对端给我们的下载速率」降序取 4 个固定槽（tit-for-tat），
  外加 1 个乐观槽每 30s 在剩余池轮转；状态翻转才发 Unchoke/Choke。做种态全量 unchoke
  （D58 口径不变）。`Request` 服务闸门 = 我方未 choke 它（旧实现误用对端 choke 本端的
  状态做判据，等于永远不上传）。NotInterested 立即回收槽位。
- **tracker 交互**：每 tracker 独立 completed_sent 标志（修复共享标志导致多 tracker 只
  有一个发 completed）；下载完成经 per-tracker `Notify` 立即唤醒 announce 循环发
  completed（不等 interval）；Pause/StopSeed/Cancel 三终态都发 stopped 且携带真实
  uploaded/downloaded/left（旧实现 stopped 全 0 且 Cancel 不发）；live.uploaded 每秒
  tick 回填（uploaded=0 的 announce 属失真上报）。

## 抄写 ezr-demo 组件时键路由层是交互契约的另一半，必须成对接入
- **现象**：BT 对话框 trackers 多行面板能输入/换行但 Backspace/Delete 全部失效（不能
  删除字符串）；BT 对话框种子行/并发/保存到退格无效；粘贴进 BT 对话框被整体丢弃。
- **处置**：组件层（`ui/multiline.rs::draw_multi_line_input`、`ui/tree.rs::
  draw_tree_panel`、`multiline.rs::MultiLineBuf`）本就是 ezr-demo 1:1 抄写版且已被命令
  窗与 BT 对话框共用，无需重抄；缺的是应用层路由——`dialog_keys/routing.rs::
  text_backspace` 补 (AddBt,0)/(AddBt,1)/(AddBt,3|ModifyBt,1)/(AddBt,5|ModifyBt,3) 四臂
  （trackers 臂转 `MultiLineBuf::backspace` 行首合并）；`on_dialog_key` 补
  Delete/Home/End 臂（trackers 焦点门控，抄 demo keys.rs）；`app/paste.rs` 的
  paste_accepts 放行 AddBt/ModifyBt、trackers 焦点直通 `insert_str`（保换行分段）、
  dlg_apply_paste 补 BT 单行字段臂。
- **根因**：ezr-demo 的交互契约 = 渲染组件 + 键路由两层；抄写移植时只对齐了组件层，
  路由层（`text_backspace` 的 (kind, focus) 分发表、`on_dialog_key` 的 KeyCode 臂、
  `on_paste` 的门禁与分流）没有同步。新增对话框/字段时这三处分发表是唯一登记点，
  「渲染出来但按了没反应」先查路由表漏臂，不要先怀疑组件。

## BT 全局黑名单必须挂在跨任务的 EngineShared 上
- **现象**：并发明细按 b 断开 peer 后，同轮内 tracker 不会再连它（`tried` 集合挡同
  (ip,port)），但暂停任务再继续（引擎 run() 整个重启）peer 又被连上。
- **处置**：黑名单放 `EngineShared`（`Mutex<HashSet<IpAddr>>`，内存态、不持久化、进程
  存活期有效）：`BtTaskCmd::Disconnect` 处理时从 `conn.addr` 解析 IP（`addr_ip`，兼容
  v6 方括号）写入；出站门禁在 tracker Peers 循环（`is_blacklisted(p.ip)` 跳过）、入站
  门禁在 `listener.accept()`（黑名单 IP 直接 drop 流）。按 IP 而非 ip:port 记忆——对端
  换端口仍拒绝，与「屏蔽这个 peer」的操作者意图一致。
- **根因**：BT 引擎每次暂停/继续/修改重建都是全新 `run()`（新 conns/新 tried），任何
  per-run 状态都活不过暂停；进程级记忆必须放在跨任务共享的 `Arc<EngineShared>`。

## BT 下载速度优化五件套（LAN 900KB/s 量级对齐 transmission）
- **现象**：局域网实测 ezr ~900KB/s，同 swarm transmission ~2MB/s。
- **处置**（按收益排序）：①peer socket 全部 `set_nodelay(true)`——请求路径全是 17B
  小报文，Nagle 只放行一个未 ACK 小段，后续 pipeline 请求被压到对端 delayed-ACK
  （~40ms）之后，形成整批停顿；②`PEER_PIPELINE` 5→32（FR-02-17 的「单 peer 在飞
  5 块」经操作者指令放宽，登记为规格偏离）；③请求调度加**全局认领集**（claimed =
  全部 conn 的 inflight ∪ partial 已到块），同块不再被多 peer 重复请求，covered_pieces
  出自 BTreeSet 天然有序（旧实现每块到达后全量 sort 是白费），每 piece 每轮至多 4 块
  平铺推进；④在飞块 20s 超时重发（inflight 值带 Instant，1s tick 清扫后重填）——
  peer 吞请求不应答不再把块永久卡死；⑤做种上传按 request 区间**定向读盘**
  （`read_piece_range` 只读与 [begin,begin+len) 相交的文件段）——旧实现每个 16KB
  request 读整个 256KB piece，16 倍读放大。
- **根因**：吞吐 = 在飞字节/RTT，五处分别对应「报文被 Nagle 压住」「在飞窗口太小」
  「带宽被重复请求浪费」「坏 peer 卡死调度」「做种侧磁盘放大」；单改任何一处都不够，
  组合后才对齐主流客户端量级。loopback e2e 感知不到 ①③（delayed-ACK 不触发），性能
  类修复要在真实网络（或至少真实 NIC）上复核。

## 任务档案与断点分离：registry.json 存任务定义，.ezr 只存 piece 进度
- **动机**：BT 任务注册表快照（BtTaskData）与 .ezr sidecar 双写 source/trackers/piece_
  length/files/done_pieces 全集——任务定义（不改）与下载进度（秒级增长）耦合存放，.ezr
  每秒重写全量任务 JSON，重启还原又依赖两处并集。
- **口径**：**registry.json = 任务档案**（任务是什么、从哪下、怎么下：source/trackers/
  piece_length/files + UI 态，不含任何进度字段）；**.ezr = 数据断点**（version + done_
  pieces，进度唯一归属，与数据文件同生命周期：删除含文件即删、保留文件即留、重加同种子
  自动接续）。恢复 = .ezr 逐 piece SHA-1 磁盘校验（校验即身份验证，无需 infohash 字段）；
  引擎保存用 `load_done`（bug6 轮定案：内部开发阶段**无兼容性需求**——版本恒为 1，
  v1 全量档兼容读取代码已删除，`load_done` 只认 `{version:1, done_pieces}` 结构体形态，
  形状/版本不符一律 None；操作者明示「有 version 1 的代码直接删除，不需要保留」）。
- **不变式**：任务定义字段进 `BtTaskData` 的前提是「重加同种子重建任务所需」；进度数据
  进 sidecar 的前提是「仅服务于断点续传」。UI 还原（重启后 pieces 窗口）由 app restore
  读 .ezr 填 done_blocks/chunk_done/downloaded（`selected_bytes_of_pieces` 与引擎
  PieceMap.write_plan 同一套覆盖计算），引擎启动校验后以 BtProgress 自愈收敛。

## BT 并发 panel 速度三段管线：与 HTTP 完全同构（消抖动的正解在消费侧）
- **根因**：引擎 `conn_views` 在每条 peer 消息后都调用并重置窗口——「区间瞬时速率 =
  本区间字节/区间时长」，块到达呈突发，逐秒跳变且与任务速度（app 侧 1s 滑窗）口径
  不同，单连接时两处数值明显不匹配。
- **管线**（与 HTTP conn_windows/conn_speed 同构）：①`Evt::BtConns` 处理器把每连接
  累计值喂 `BtConnSpeedStat.down_win/up_win`（1s SpeedWindow，陈窗重置，离开连接
  retain 回收）；②`sample_bt_conn_speed_display` 每 SPEED_TICK 把滑窗 rate 灌入
  down_ema/up_ema（SmoothedSpeed α=1/5）；③UI 只读 EMA 值（`bt_conn_speeds_of`）。
- **任务速度同源化（bug9 定案）**：BT 任务 `t.speed`/`t.upload_speed` = `Σ
  per-conn EMA`（`sample_bt_conn_speed_display` 采样时顺带汇总写任务字段）——单连接
  时任务速度与该行速度构造上相等，多连接等于各行之和。引擎侧上传速度三处旧口径
  全废：逐块 BtProgress 硬编码 upload_speed=0、tick 用 conn_views 碎片窗口求和、
  任务下载速度走 verified-piece 粒度进度窗（低速时锯齿与行速度对不上）——
  `Evt::BtProgress` 已删 upload_speed 字段，BT 任务不再喂进度窗（windows 只属 HTTP）。
- **不变式**：喂窗义务在事件路径、采样点只读不喂、清理口径四点对齐
  （on_bt_done/on_bt_stopped/remove_task/clear_completed 均调 clear_bt_conn_stats）。

## 逐块 O(P) 热路径是大种子速度塌缩的根因：增量 availability + 缓存选片序 + 事件节流三件套
- **现象**：loopback 基准（256KiB piece、千级 pieces）ezr≈libtorrent，但真实局域网
  大种子（数万 pieces）速度塌到 100KB/s 以下且多 peer 时更糟；引擎单任务 CPU 被打满。
- **根因**：引擎对**每条 peer 消息**（尤其每个 Block）做 O(P)~O(P log P) 全量重算——
  `availability_map` 遍历全部连接的 has 集合重建 O(Σ|has|)、`issue_requests` 重建
  wanted_all + 全排序 O(P log P)、逐块 `conn_views`（seeder 检查 O(P)/conn）、逐块
  BtProgress/BtConns 事件携带 done/partial/active 全集克隆 O(P)×3 并由 app 全量替换。
  成本 = 块率 × P，块率高（16KiB 块）+ P 大（真实种子）时引擎任务饿死 socket 读取，
  TCP 窗口塌缩 → 速度崩。loopback 基准小 payload（千级 pieces）测不出——**速度回归
  必须用小 piece 压测**（harness `--piece-kib 16` → 16k pieces）。
- **处置三件套**：①`PieceOrderCache` 增量维护「多少 peer 报有」（Bitfield/Have
  peer_gained、Closed/Disconnect peer_lost，只计 covers 的 piece），按（稀有度,
  jitter-seed-per-rebuild）缓存排序，dirty 失效；②逐块 refill 只走
  `refill_visit_order`（partial 按已收块数降序前置 + 缓存序，O(已收块数+跳过数)），
  done/无报有靠 walk 跳过不触发重建；③BtProgress/BtConns 逐块事件 250ms 节流
  （`PROGRESS_EMIT_MIN_INTERVAL`，tick 1s 强制发），进度/速度显示粒度足够
  （qBittorrent 同为秒级刷新）。配套 `PEER_PIPELINE` 32→64（对齐 libtorrent
  request_queue_time=3s 动态深窗精神，吸收校验/落盘的 refill 尖峰）、tracker
  numwant 50→200（libtorrent num_want 默认）。16k pieces 压测对照：旧 162.3s vs
  新 129.8s（256MB loopback，新代码贴 seeder 上限）。

## 排序键必须轮内恒定：有状态 jitter 触发 sort 的 total order panic（引擎花屏退出根因）
- **现象**：BT 下载任务启动后片刻报「引擎内部错误: user-provided comparison function does
  not correctly implement a total order」，随后 TUI 花屏、看似退出。
- **根因**：`order_wanted` 的 sort_by_key 键里含 `jitter(piece)`，而 jitter 内部用全局
  自增 AtomicU64 计数器做随机源——**每次取键值都不同**。Rust 新排序实现（driftsort/
  ipnsort）会在排序过程中多次取键并主动校验比较器一致性，键漂移 → 比较器不满足全序
  （传递性/一致性被破坏）→ panic。小输入可能侥幸不触发（比较次数少），「停一会」才炸
  是典型的输入规模相关 panic。
- **修复口径**：随机化必须**在单次排序内恒定**——种子在 `order_wanted` 入口取一次
  （AtomicU64 fetch_add，每轮选片一次），`jitter(piece, seed)` 纯函数化（同
  (piece,seed) 恒定、异种子异值）；轮间换种保留「同优先级 piece 次序多样化」的
  libtorrent 随机选片意图。同族隐患：浮点排序一律 `f64::total_cmp`（而非
  `partial_cmp().unwrap_or(Equal)`——NaN 时 Equal 自反性成立但等价不传递，同样不是全序）。
- **回归测试**：8192 piece 大输入 `order_wanted` 无 panic 且结果为排列（不丢不重）+
  jitter 同种子恒定断言；验证方法：临时回退旧 jitter 跑回归测试，必须精确复现原 panic
  消息（smallsort.rs total order panic），证明测试真的罩得住。
- **花屏放大器（panic 钩子与被捕获恐慌的相互作用）**：`start_bt_task` 包装层把引擎任务
  panic 捕获转 `Evt::BtFailed(Fatal)`（app 不退出），但 panic 钩子在**恐慌发起时**（还
  未被捕获前）就执行 `restore_terminal()` 并让默认钩子打印 panic 报文——终端已退出
  raw/alt screen，而 TUI 循环还在向已还原的终端 draw → 花屏。修复：钩子还原时置
  `TUI_RESTORED_BY_PANIC` 原子标记；TUI 循环每轮先 swap 检查，命中则重进
  enable_raw_mode + alt screen 并 `terminal.clear()`（重置 ratatui 双缓冲，下一帧全量
  重绘），Fatal 原因正常以任务错误行展示。教训：**只要存在「panic 会被捕获并继续运行」
  的路径，钩子的终端还原就必须配套循环内自愈**，否则钩子反而成为花屏源头。

## pieces 窗口数据流：BT 用引擎真实三集合，HTTP 用 lease；fabricated lease 让在途分块连成一片
- **现象**：BT 下载中 pieces 窗口「正在下载」分块从前沿连成一片（而非 libtorrent 随机选块
  的离散分布）；已收块未验完的 piece 与已验完 piece 一度显示成未下载。
- **根因**：`on_bt_progress` 对 BT 任务也调 `apply_chunk_snapshot`——它按 HTTP 语义用
  （downloaded, total）算**连续 lease** 塞进 `t.connections`，`pieces()` 再把 lease 覆盖
  成 Active/Empty → 蓝块必然连片且与引擎真实在途集合无关；引擎侧 `partial_pieces` 只报
  在途请求的 piece，已收块未验完的 piece（引擎 partial 内存表）从未上报 → 黄色缺失。
- **口径**：BT 分块三集合全部由引擎上报——`done_blocks`（验完落盘）/ `partial_blocks`
  （partial 表有块未验完，黄）/ `active_blocks`（有在途请求，蓝，仅下载态上色）；BT 任务
  `connections` 恒空，`pieces()` 对 `bt.is_some()` 走 active 集合分支、绝不再走 lease 覆盖；
  HTTP 维持 lease 口径不变。`conns_display_total` 对 BT 数 `bt_conns` 行数（真实 peer 数）。
- **重启还原**：HTTP sidecar `blocks`（逐块字节进度）映射满块→Done、零头→Partial（旧实现
  只回读 downloaded，分块全白）；BT sidecar 版本恒 1，但 bug6 前遗留的同形 v2 文件放行
  （形状相同仅版本号不同），旧全量档嵌套形状仍拒绝。

## 同 peer_id / 同 IP 只连一条：入连+出连双通道是同 IP 两行与速度分裂的根因
- **根因**：0.0.0.0 监听后，同一 LAN peer 既被我们出连（tracker 给 ip:listen）又会拨入
  （ip:ephemeral）——入连 addr 端口不同，按 ip:port 去重挡不住；两条连接并存导致并发
  panel 同 IP 两行、choker/速度统计分裂。
- **口径**（对齐 libtorrent）：①`fill_peer_slots` 按 **IP** 去重（同 IP 不再拨第二条）；
  ②握手完成以 **peer_id** 去重（同一客户端实例只留一条，后到者发 Drop 关闭并回退候选，
  不计失败不惩罚）；连接建立即记 `peer_id` 到 ConnStat。测试用 fake tracker 解析 announce
  包内 engine 监听端口（BEP 15 第 96..98 字节）让 fake peer 拨入复现双通道。

## BT peer 速度列 '-' 一跳一跳：EMA 被窗口超时整体重置
- **根因**：BtConns 处理器里「上次进样 >1s 就整体 default() 重置速度统计」——引擎 1s tick
  与 WINDOW=1s 贴边，事件送达抖动即触发偶发重置 → EMA 清零 → 显示 '-' → 下一事件重建
  → 反复横跳。
- **口径**：处理器绝不重置 EMA；`SpeedWindow::push` 在上次进样超窗后仅清滑窗重新起算
  （rate 不跨停顿期摊分母）。EMA 只随任务失活 zero()，传输停止后平滑衰减到 0 B/s，
  状态切换单调无闪烁；'-' 语义 = 从未传过数据（EMA 恒 0）。

## 并发 panel 同 IP 两行（复发）：握手未完成的连接也渲染成行
- **现象**：bug7 修了 peer_id 双通道去重后，用户仍报「下载一段时间后同一 peer IP 两行」。
- **根因**：去重发生在握手完成（Connected）时，但交叉拨入的入连从 **accept 起**就以
  同 IP 挂在 conns 表里（peer_id=None），`conn_views` 照渲染——每次对方重拨都出现
  几秒的同 IP 第二行，反复出现看起来就是没修。
- **口径**：并发 panel 只展示**已建立**（握手完成、peer_id 已知）的连接；`conn_views`
  跳过 `peer_id.is_none()`。引擎去重语义不变（IP 出连去重 + peer_id 握手去重）。
  同 IP 不同 peer_id（NAT 后多实例）视为不同 peer，保留两行是 libtorrent
  `allow_multiple_connections_per_ip=false` 之外的合法可见情形。

## 分块窗口「并发」语义：显示实际连接数，不是任务设置
- **口径**：`conns_display_total` 抽出单任务版 `conns_actual_of`（BT=bt_conns 行数即已
  建立 peer 数、HTTP=活跃 lease 数、非下载态恒 0），pieces 弹窗元信息行与并发面板徽标
  同口径；任务设置的最高并发只在编辑对话框里体现。

## 暂停→继续进度清零：乐观暂停 + try_send 与旧引擎滞后退出的竞态
- **现象**：BT 暂停后继续，偶尔进度清零重新下载。
- **根因**：暂停是乐观置 Paused（引擎 select 循环异步消费 Pause），恢复若早于旧引擎
  真正退出（重校验大种子可达数十秒），会拉起**第二个引擎**：双引擎同写文件与 sidecar、
  互相覆盖进度集合、`t.downloaded` 被旧引擎终态回写——表现为进度回退/清零重下。
- **口径**：①app 层 `bt_stopping` 登记（暂停三分支写入；BtStopped/BtFailed/BtDone 清除；
  槽位调度见登记在册的 BT 任务先归还槽位不启动；180s 兜底强制放行防引擎挂死卡死任务）；
  ②引擎重校验循环内 `select!` 竞争 cmd——Pause/StopSeed 立即保存退出，**保存集 =
  已校验 ∪ 未校验预填余量**（只存已校验子集会让 sidecar 回退、余量被重下；余量下次
  载入本就重校验，零进度损失），Cancel 立即退出不保存（主循环同语义）；③`on_bt_stopped`
  分态处理：Paused=正常暂停流落地终态集合；Completed=停止做种流仅清显示；
  Queued/Downloading/Seeding=旧引擎滞后回报，整体忽略（状态不得回落、集合不得覆盖）。
- **配套**：出连 TCP 拨号超时 10s→3s（死 peer 不应占槽 10 秒，公网 swarm 死 peer 占比
  高会成片拖垮连接建立）；`handle_peer_msg` 的 claimed/availability 从「每条消息全量
  重算」改为按需计算（只有 Have/Unchoke/Block 补请求路径才构建）；Bitfield/Have 的
  `covered_pieces().contains` 线性扫描改 `PieceMap::covers` 二分（O(pieces²)→O(log n)）。
  harness 256MB 基准：ezr 2.02MB/s ≈ libtorrent leecher 2.0MB/s（同 swarm 同 seeder）。

## 上传服务必须在引擎循环外：inline 读盘+发送是「加 peer 反而降速」的自饿根因
- **现象**：1 seeder（限速 2.5MB/s）+ 1 并行 leecher 场景，ezr 下载均速 0.77MB/s
  （公平份额 1.25MB/s）；leecher 停止索要后立即恢复满速。单 seeder/多 seeder 场景
  全部正常，故循环内 refill/claimed/热路径均非根因。
- **根因**：`PeerMsg::Request` 的服务路径（`read_piece_range` 读盘 + `send` 16KiB
  Block）内联在引擎任务里。libtorrent leecher 管线可达 500 个在飞请求，每个请求的
  读盘 await 把整个引擎（全部连接的消息处理、refill、tick）串行阻塞，自身下载被
  Request 洪流饿死。libtorrent/qBittorrent 的对应解法是 aio 线程池。
- **处置**：Request 分支改为「预计算读盘计划（upload_read_plan）+ tokio::spawn 任务
  （read_upload_blocks + 发送）」。三个配套纪律：①上传读必须**独立 open**
  （`tokio::fs::File::open(path)`），`try_clone` 是 dup——共享 open file description
  （偏移），与引擎写句柄并发 seek 会互踩（回归测试：serve 前后引擎句柄
  `stream_position` 不得变化）；②进程级 `Semaphore(128)` 限并发读盘防 fd 洪泛；③
  发送阶段不持读盘资源，慢对端由 out 通道（cap 64）背压天然限流。cum_up 改为
  serve 决策时计入（读盘失败才可能多计，量级可忽略）。

## 同 IP 候选去重有两个盲区：入连不查同 IP、无用连接永不重估
- **现象**：三方同机（seeder/leecher/ezr 全在 127.0.0.1）时 ezr 首连随机落在空
  leecher，`fill_peer_slots` 的同 IP 去重把 seeder 候选**永久**挡住（0 字节永远等
  不到），直到 leecher 自己从 seeder 下完转做种才解锁。且入连 accept 无同 IP 检查，
  一条入连就能占住该 IP 的出连名额。
- **根因**：同 IP 只连一条本身是 libtorrent `allow_multiple_connections_per_ip=false`
  的正确口径，但 libtorrent 有配套的 peer 置换机制（inactivity_timeout 等），ezr
  只有去重没有置换——去重从「防重复」变成「一选定终身」。
- **处置**：①tick 内空闲置换：`!seeding` 且连接 cum_down 60s（`IDLE_EVICTION_SECS`，
  对齐 libtorrent inactivity_timeout=60）无新增字节 → 断开（conns.remove 先行，
  Closed 路径即不计 fails、不触发退避）→ fill_peer_slots 重拨同 IP 下一个候选；
  ②入连 accept 走 `inbound_admitted`（同 IP 已有连接即拒绝 + 容量上限），入连不再
  能占住同 IP 出连名额。地址不可解析的既有连接不参与同 IP 判定（容忍手测假地址）。

## config 三大标准表键位总账：[common] 公共 / [http] HTTP 引擎 / [bt] BT 引擎，旧格式不兼容
- bug11 定案（操作者钦定）：配置键按「<表>.<键名>」归属——`[common]` = download_dir /
  download_slots / max_speed + `[[common.proxy]]`（proxies 改名迁入，字段不变）；`[http]` =
  block_size_http / http_concurrency / max_retries / auto_retry / backoff_initial / backoff_cap +
  调优键 progress_tick_ms(100) / sidecar_flush_secs(2) / throttle_burst_secs(0.5) /
  throttle_sleep_ms(20) / dns_race_grace_ms(1000)；`[bt]` = http_trackers / udp_trackers +
  调优键 20 个（bt_concurrency(64，六轮修订——规格面 v1.22/v1.68 同步轮 20261217 落规格) / peer_pipeline(64) / upload_slots(4) /
  upload_read_concurrency(128) / idle_eviction_secs(60) / connect_timeout_secs(3) /
  handshake_timeout_secs(10) / request_timeout_secs(20) / requests_per_piece(64) /
  rechoke_interval_secs(10) / optimistic_interval_secs(30) / progress_emit_min_interval_ms(250) /
  tracker_numwant(200) / peer_retry_base_secs(5) / peer_retry_cap_secs(120) /
  tracker_backoff_start_secs(8) / tracker_backoff_cap_secs(60) / udp_base_timeout_secs(15) /
  udp_retries(3) / seed_duration_secs(1800)），全部平铺表内不设子表。调优键 = 代码常量外置
  （缺省取常量；常量表见 FR-02-25），统一回退口径 0/负/非法 → 代码常量默认，
  bt_concurrency/http_concurrency 越界钳制 1–64。**旧顶层平铺键与 [[proxies]] 按未知键静默
  忽略（零警告零迁移，内部开发无兼容需求——与 sidecar v2 同一口径家族）**；写 QA/测试配置
  时必须带表头，否则键被忽略、用例假绿或假红。

## 并发 panel 列宽按极值样例 +1：地址 18 = ffff:*:ffff/65535，客户端 34 = Propagate Data Client/35.35.35.35
- 列宽演进三笔账：地址 11→15（bug10，`255.*.255:65535` 恰满）→ **18**（bug11，格式改
  `ip缩写/port` 斜杠分隔，IPv6 极值 `ffff:*:ffff/65535` = 17 列 + 1 空白）；客户端 6→26
  （bug11，值改 `<全名>/<版本号>`，旧 62 项表极值 25 列 + 1 空白）→ **34**（bug12，
  映射表换 102 项全量后极值重推：全名最长 Propagate Data Client 21 列 + 版本极值
  35.35.35.35 11 列 = 33 列 + 1 空白；旧极值样例 ArcticTorrent/100.100.100 基于 62 项旧表，
  换表必须重推极值——漏推即极值溢出列宽破坏对齐）；内容宽 BT_COLW 求和 + 列数 − 1 =
  94（content_w_matches_colw 断言守护）。对齐口径：**表头（列头）BT/HTTP 全部左对齐**
  （pad_right），明细行**数据右对齐、地址列与客户端列数据左对齐**（bug12：客户端值视作
  字符串）——表头跟随数据对齐是旧实现的顺手写法，不是规格。客户端全名/版本解析 =
  qBittorrent 源码口径两级（见下条）。

## 客户端识别 qBittorrent 口径的两级源码链：扩展握手 v 优先，peer id 解码 = lt identify_client 全量移植
- **源码链核证**（qBt f6cf56c + lt 1.1/1.2/2.0/master 四分支比对）：qBittorrent 的
  `PeerInfo::client()` 直接返回 `lt::peer_info::client`，而 lt 侧 `m_client_version` 有两条
  写入路径——①peer 发 BEP 10 扩展握手时 `v` 字符串**覆盖** identify_client 结果
  （bt_peer_connection.cpp）；②无 `v` 时握手后 `identify_client(pid)` 解码。**没有任何
  libtorrent 分支对 BitComet 做版本特判**——qBt 显示 BitComet 1.64 全靠 BitComet 自报
  `v`="BitComet 1.64"；只抄 peer id 解码路径必然复现 0.1.6.4（旧 62 项子集表的缺陷）。
- **移植要点**：identify_client 匹配序 = generic_mappings 37 项（offset+前缀子串、仅名无
  版本，先于一切 style）→ -BOW/eXeem/Experimental 特判 → Transmission legacy（-TRxYYR-，
  YY=两位 minor 合一数字）→ Azureus（首 -、码后首字符可打印、第 3–7 字符 ≥'0'、尾 -；
  版本逐位 decode_digit = 数字原值/大写字母→10–35，**不看小写字母**——小写经 c-'A'+10
  得 ≥42 的大数是 lt 原语义，照抄）→ Shadow（`--` 结尾臂逐位 decode / 否则原始字节臂且
  第 9 字节须 0）→ Mainline（sscanf %1c%3d-%3d-%3d--）；lookup = name_map 102 项按码
  字典序查找、未命中用码本体为名、版本 `M.m.r`（tag=0 省略第 4 段——qB2500 → 2.5.0 不是
  2.5.0.0）；全零 → Unknown；全不匹配 → Unknown（ezr 不采用 lt 的 `Unknown [原始串]`
  展示形态——列宽约束，v1.35 既有口径）。**别再把「映射表外码」判 Unknown**——lt 显示
  码本体 + 版本。
- 判定「qBt 到底怎么显示」要看 lt 的 `m_client_version` 全部写入路径，不能只看
  identify_client.cpp；扩展握手解析在本项目属 BEP 9 框架既有路径（parse_ext_handshake
  同一 dict），读 `v` 字段不越 phase-03「完整 BEP 10」边界。

## tracker 修改不生效的根因：确认路径只改模型，引擎 tracker 池无热更新命令
- `dlg_confirm_modify_bt` 确认后仅 `Cmd::Reconfigure`（并发/代理）+ 文件/并发变化才
  CancelBt+StartBt 重挂；只改 trackers 时 `changed == false` → 引擎沿用启动时 spawn 的
  tracker announce 循环（`spec.trackers` 解析后逐个 spawn_tracker，任务级 Vec 固定），
  模型里改的 `b.trackers` 引擎永远看不到。修复口径（FR-02-24）：确认后向引擎发 tracker 池
  热更新命令——新增 tracker 立即 announce、移除的不再轮询、连接/进度不动、下载中与做种中
  同口径；判断依据是 fixture tracker 日志（announce 到达与停止），不是界面状态。

## 引擎调优常量外置的注入模式：spec 携带 BtTunables / EngineShared 承载进程级量

- 模式：per-task 调优键（BT 17 键）经 `BtTunables`（supervisor::BtTunables，Default =
  config::DEFAULT_*）随 `BtSpec` 进引擎，引擎内 `let tun = spec.tunables.clone()` 后
  各 helper 以参数下传（自由函数不读全局常量）；进程级量（DNS grace / 上传读盘信号量 /
  限速 burst+sleep）挂 `EngineShared`（start(cfg) 时构造）。模块级常量全部退役到
  `config::DEFAULT_*` 单点，模板示例值与代码默认共用一源。
- 陷阱：①测试 BtSpec 字面量 29 处需补 `tunables: Default::default()`；②自由函数
  （cooldown_ok/idle_evict_due/progress_emit_due/apply_choker/udp_roundtrip/handshake）
  全部要加参数，漏一处即 E0425；③EngineShared 测试构造点（shared_for_tests/supervisor
  tests）要补 grace + upload_read_permits 两字段。

## tracker 池热更新：AbortHandle 池重建 + tr_tx 保活 + 失败计数重置

- 08-modify-bt-06 口径：M 改 trackers 确认后立即生效、任务不中断。实现 = `BtTaskCmd::
  UpdateTrackers(Vec<String>)` → 引擎 abort 旧池句柄（spawn_tracker 返回
  JoinHandle::abort_handle，池句柄随 trackers/completed_notifies 平行维护）→ 重新
  parse+去重建池（`start_tracker_pool` 统一初建与重建两路）→ tracker_fail_count=0、
  got_peers 保真。`tr_tx` 初建后**不能 drop**（重建还要用它），stopped announce 用当下
  池快照，行为自然正确。
- app 侧接线：`dlg_confirm_modify_bt` 记 old/new trackers，`trackers_changed &&
  !pool_updated && state∈{Downloading,Seeding}` 才发 Cmd::BtUpdateTrackers（纯 tracker
  修改不重挂引擎；total/并发变化走既有重建路径，新 spec 自带新池，双发会重复 announce）。
- spy 测试注意：确认路径先发既有 `Cmd::Reconfigure`（并发/代理热调），断言要跳过它再
  找 BtUpdateTrackers，且断言无 CancelBt/StartBt（不重挂）。
- 并发 panel 选择钳制必须与明细行数同源：`tick_clamp_selection` 的 `conns_sel` 钳制此前误用
  HTTP 连接快照长度（`t.connections.len()`），而 BT 任务 connections 恒空（peer 行在
  `bt_conns` map）——每次 tick（约 100ms）把 `conns_sel >= 1` 强制复位为 0，表象即「BT 明细
  永远只能选中第一个 peer，↑↓ 与鼠标看似无效」。根因模式：同一索引被两处数据源引用（渲染
  行集 vs 钳制基线）时，钳制基线必须与渲染行集同一来源（BT = bt_conns.len、HTTP = 活跃连接
  行数），与 `conn_count()`/`conns_actual_of` 同源；修复落在 tick 钳制一处，渲染/键位/鼠标
  均不动。同类隐患：任何「选择索引 + 周期钳制」结构都要求钳制计数与面板实际行数同源。
- 保存目录归一层位 = 任务创建确认时，不在配置解析层：`download_dir`（config）与对话框/CLI
  输入统一在任务创建确认时做 `~` 展开 + 相对→绝对（按创建时进程 cwd）+ 末尾 `/` 去除；配置
  解析层保留原文（同一 config 在不同 cwd 启动语义一致，归一后果随创建时上下文）。既有
  `expand_tilde`（种子路径/cmd 窗口已在用）直接复用，缺的只是四条创建路径各自调用——修此类
  bug 先找「既有的归一函数 + 未接线的路径」，不要新造归一实现。
- supervisor block_worker 的「无法写入目标文件」fatal（`OpenOptions::write(true).open` 失败）
  与重试路径存在理论竞态：resume 作废重建目标文件与 worker（重）开文件交错时 ENOENT →
  任务 Fatal。QA-PC-06 全量套件语境下低频复现（隔离 11 连跑零复现；慢速逐键清场把任务添加
  窗口拉长 ~0.5s 后暴露率上升，清场提速后 3 连跑稳定）。已销项（coder 竞态销项轮）：打开
  失败改有界重试窗——open_target_file 仅对 NotFound（ENOENT）在 1s 窗内 25ms 轮询重开，
  窗内覆盖重建/重试交错的文件短暂缺位（含 fill_workers 运行中 re-spawn 臂）；非 NotFound
  （权限等永久错误）立即原样致命不吃重试延迟；窗耗尽保持原 fatal 语义与文案「无法写入
  目标文件」（有界不吞永久错）。supervisor 先建文件再派 worker 本就是既有事实（download.rs
  create+set_len 先于 spawn，登记时「先 touch 再派 worker 根治」已成立），worker 级重试窗
  补的是文件短暂缺位窗的残余时序。行为锁定双测：worker_open_retry_recovers_from_
  interleaved_rebuild（派生后 100ms 才出现的目标文件 → 窗内恢复并完成下载）+
  worker_open_permanent_absence_still_fatal_after_window（恒缺位 → 窗耗尽仍 fatal）。
## bug14 轮（specifier）
- 「协议」表头只显示「协」的根因：视口右缘恰好落在末列宽字（议）的中缝，ratatui 渲染层对跨界宽字整字丢弃（不渲染半个字），视觉上=表头被截断；v1.34 的「+1 放宽」只保证滚到最右完整，不保证默认视图/中间偏移。探针实证矩阵（TestBackend buffer 直读）：面板宽 98（视口 92）默认视图、面板宽 50 + hscroll 48/49 均复现「协」；hscroll≥50 或视口≥94 完整。修法=客户端列自适应收缩（内容>视口时客户端 34→max(12, 视口宽−60)，整表无滚动可见）+ 末列完整可见吸附（右缘 ∈ (内容宽−4, 内容宽) 时偏移吸附到最大）。ezr-demo 同构同现（同列宽同 head_cell），属设计基线级现象非 ezr 实现独有。
- 并发速度合计不一致的协议差异：BT 任务速度=Σ per-conn EMA（bug12 已同源）；HTTP 任务速度走独立任务级窗口 EMA 链（tick_speed_and_session 的 speed_display），与并发行 SmoothedSpeed 结构性不同源。v1.39 统一为两协议 Σ per-conn EMA；源不变式严格成立、显示层各自 fmt 的亚 0.1 KB/s 舍入差登记为实现定义值。
- config 解析失败静默回退是「改配置不生效」的根因载体：from_toml 用 toml::from_str(text).unwrap_or_default()，非法 TOML → 空 ConfigRaw → 全默认 + 零警告，用户无任何感知。v1.39 翻转为启动即报错非零退出（仅「解析失败」层致命；逐键非法值回退与未知键静默忽略口径不变——三层语义要分清）。
- 模板「示例行活跃」改版（v1.13）的连带语义：首启 config.toml 直接可改值（消除「只改键值不动 # 表头导致键落根表被未知键忽略」的坑）；proxy 双示例块必须保持注释（激活=注入两个占位死代理），36 键白名单取消注释要精确到键名（proxy 块的 name=/type= 行同形态但不得动）。

## bug14 轮（coder 实现）
- 解析失败分层的最终口径（D63① 落地版）：toml 反序列化层错误（语法错 + 键类型不匹配）= try_from_toml Err = 启动致命；反序列化成功后的语义非法值（0/负/越界/非法字符串值）= 逐键回退默认。规格 v1.39 措辞已同步此分层（原「类型错逐键回退」表述与 serde 类型化结构体不可实现，正确口径 = 结构层致命、语义层回退）。
- 浮点键整数写法容忍（num_f64）：backoff_initial/backoff_cap/throttle_burst_secs/seed_duration_secs 的 ConfigRaw 字段改 Option<toml::Value>，Integer/Float 通吃、其余回退——否则用户写 `throttle_burst_secs = 1`（整数）会整体解析失败误伤致命；模板 v1.13 的 seed_duration_secs = 1800（整数）也依赖它。
- HTTP 任务速度 Σ 接线：sample_conn_speed_display 聚合 per-conn EMA 值写 t.speed（totals map 两段式避开借用）；speed_display EMA 链整链退役（字段/zero/entry/evt 清理）；任务级 windows 滑窗保留（evt/bt 仍喂、生命周期测试锁定——仅失去 rate() 读者，cleaner 轮可退役登记）。
- conns 自适应收缩/吸附实现：client_w = 视口<94 时 max(12, vw−60)（BT_CLIENT_SHRINK_BASE=60 = 除客户端外六列宽+分隔）；内容宽动态 = 94−34+client_w；吸附条件 edge+4>content_w && edge<content_w（edge=hs+vw，落入 (c−4,c) 即吸到 max），渲染与滚动条位置同用吸附后偏移。
- BT 种子路径归一接线点 = dlg_confirm_add_bt 确认链（normalize_save_dir 复用，~ 展开+相对转 cwd 绝对），fs::read 直读归一后路径（expand_tilde 冗余化），判重与 Task.url 同用归一值；预填层不改写。20261215 磁力轮修订：normalize 仅作用于文件路径形态——magnet:? 链接语义原样保留（不做 cwd join），磁力任务以窗口内存元数据为准（见「磁力确认链」轮条目）。

- D64 收缩下限：client_w 下限 12→26 = 极值样例 ArcticTorrent/100.100.100（25 列+1 空白）所需列宽，BT_CLIENT_MIN 单常量点（ui/conns.rs）；视口 <86 后内容宽 86 > 视口走既有水平滚动条（吸附臂 edge+4>c && edge<c 不变、hmax=内容宽−视口+1 不变），≥94 维持 34 列钦定形态；列位置在客户端列之前者不随 client_w 移动（窄视口 N5 类断言的可见性只取决于列起点不取决于 client_w）。
- ezr-demo 同构同步点 = ui/conns.rs 收缩式 max(12→26)（demo 无 BT_CLIENT_MIN 常量，colw[5] 内联）+ README 变更记录 + 设计规范「本轮需求修订」块；demo 无引擎故 ezr 独有文案（黑名单 toast/校验 computed=expected/重试计数）不属同步面；chips `A 命令` 两端实现一致（规格/QA 文档写 `A 添加` 为 phase-02 命令窗口改版时的文档滞后，非两端漂移）。

## bug16 轮（specifier）：BT 引擎无并发热调命令——改并发的现行实现是全量重启（bug16 根因事实）
- `BtTaskCmd` 全集 = Pause/StopSeed/Cancel/Disconnect/UpdateTrackers，**无并发/Reconfigure
  命令**；`Cmd::Reconfigure` 只查 HTTP 任务表（`reconfigure_task(tasks, …)`），对 BT 任务是
  no-op（BT 引擎句柄在独立的 bt_tasks 表）。
- 修改任务：BT 确认链（`app/bt_dialog.rs::dlg_confirm_modify_bt`）：模型更新 + 发
  Reconfigure（BT 侧无效）+ 若 total/并发变化且状态 ∈ {Downloading, Seeding} → **CancelBt +
  StartBt 全量重启**（新 spec 带新并发）。探针实证（spy 引擎命令序列）：只改并发 →
  Reconfigure + CancelBt + StartBt 三连。
- 全量重启的可感知代价 = 连接整体拆除 + 启动重校验（bt/engine.rs 启动注释：大种子逐块
  SHA-1 可达数十秒）→ 用户感知「改并发未生效、需暂停重启才生效」。app 侧旧引擎滞后退出
  的 BtStopped 回报在 Downloading/Seeding 态被忽略（on_bt_stopped `_` 臂），状态机无回落。
- FR-02-24 的 tracker 池热更新先例 = 引擎内 AbortHandle 池重建 + 不重挂引擎；并发热调
  同理应在 BtTaskCmd 新增命令 + 引擎内重排连接（上调补建、下调即时收缩），杜绝 CancelBt+StartBt。

## bug16 轮（coder）：BT 并发热调落地版实现图谱（D65① 落地）
- 命令面：`BtTaskCmd::Reconfigure { concurrency, files, proxy_endpoint }`（bt/mod.rs，BtFile 需 use crate::model）+ `Cmd::ReconfigureBt` 转发（engine/mod.rs bt_send）；app 确认链（dlg_confirm_modify_bt）running 态（Downloading|Seeding）发 ReconfigureBt，trackers_changed 另发 BtUpdateTrackers，**CancelBt+StartBt 路径整体退役**（torrent 重读/重解析不再需要，toast 恒成功）。
- 引擎 cmd 臂顺序：目标并发 clamp(1,64) → files_changed 则重建 pmap+order_cache、补开新选文件句柄（open_selected_file_handle 复用启动路径，Result 化）、逐连接 cancel_inflight_not_covered（try_send Cancel，非覆盖 piece 块退还缺口池、partial 内存保留）、recompute_downloaded（= Σ done × selected_bytes，消除 downloaded 超越新 total 的漂移）、seeding 反转臂（改选使 all_selected_done 不成立时回 downloading）→ shed_excess_conns（先无在飞后最少累计，Drop）→ 补建 fill_peer_slots（上调立即，非 seeding 才拨）→ proxy_changed 重建 tracker 池（同 UpdateTrackers 路径）→ BtConns 立即刷新（连接行一帧内消失）。
- on_block 新守卫：非覆盖 piece 数据早退（不写盘不计字节不发 Have，退 conn 并续 issue_requests）——撤销在飞后对端仍会发数据的兜底；run() 的 spec/pmap 改 mut（spec.files/concurrency/proxy_endpoint 热可变）。
- 下调保字节语义 = D30 同构：超额连接的在飞请求随连接拆除立即中断，`partial` 按 piece 键存储不受连接拆除影响，块内已写字节保留、claimed_blocks 自动回归缺口池。

## bug17 轮（specifier）：BT 连接生命周期反吸血触发面与 qBt 对等口径
- 反吸血触发面三处（代码实证）：①peer_id 每引擎随机（bt/engine.rs run() 调 peer_id.rs make_peer_id）——暂停/重启后同 IP 换 peer_id 立即重连，正对 BitComet「换 ID 重置统计」吸血特征，qBt/libtorrent 每 session 一枚全 torrent 共用故不触发；②引擎 Pause/StopSeed/Cancel 臂直接 return，连接随 HashMap 丢弃（读半部滞留 + 强制收口存在 RST 面），qBt 为有序 FIN 关闭；③自关后候选 last_try 不刷新（shed/evict 臂先 conns.remove 再发 Drop，候选保留旧 last_try）——回补调度对刚关候选零冷却，「断开即刻重拨」。
- 修法口径（FR-02-27/D66）：peer_id 会话化（引擎侧 OnceLock，进程内全任务共用、跨重启不变——对 21 处测试 spec 构造点零扰动，夹具固定 -QX 前缀与自连守卫互不干扰）；自关一律「先关写 FIN → 排水窗口 → 超时强收」；自关刷新候选 last_try（复用既有 cooldown_ok，fails 不动）；失败退避与同 peer/同 IP 单连接、tracker started/stopped/completed 事件不变。
- 判据全部 fixture 侧可观察：握手 peer_id 全等、seeder 读到 EOF 非 ConnectionReset、同候选两次入连间隔 ≥ 冷却、tracker 事件序列一致。

## bug17 轮（coder）：引擎退出连接滞留根因（out_tx 残留）与生命周期落地版图谱
- **引擎退出连接滞留根因（本 round 最重要发现）**：run_peer_loop 把 `out: out_tx.clone()` 交给引擎、**原件留驻自己栈帧**直到函数返回——而 peer_pump 正是该函数的 await 体，永不返回。引擎 run() 返回丢弃 conns 后，写循环 `recv()` 永不 None（sender 计数仍 ≥1）→ **暂停后连接整体滞留（fd+task 永久泄漏、FIN 永不发出）**；对端视角 = 旧连接挂着 + 同 IP 新连接（换 peer_id）并行 = 反吸血双杀。修法 = Connected 消息改为 **move out_tx**（引擎侧 ConnStat.peer_out 成为唯一 sender），引擎退出即触发写循环 None→收口，一处改动根治全部返回路径。
- graceful_close 原语（peer_pump 收尾统一）：`wr.shutdown()`（显式 FIN）→ 排水窗口（GRACE_CLOSE_SECS=5，timeout 等 reader 自然退出：有消息即转发失败自灭，静默则等超时）→ `reader.abort()` 强收读半部。替代旧「drop(wr) + 5s detach」——旧路径 reader 永久 detach 持 fd。
- 自关冷却落地：shed/evict 臂在 conns.remove 后**刷新候选 last_try**（回补/置换调度复用既有 cooldown_ok，fails 不动）——原缺陷 = 自关不刷新 last_try，回补调度对刚关候选零冷却（TDD 红证：回补仅 528µs）。首轮规格「Closed 处理器误记 fails += 1」经实证更正：各自关臂先 remove 再发 Drop，处理器 `conns.remove` 返回 None 整段跳过，fails 从未被污染——**缺陷在调度侧不在记账侧**。
- TDD 夹具增补：probing_seeder（记录对端握手 peer_ids + 终态读错误串，serve_seeder_stream 抽取复用并 Result 化）——peer_id 会话稳定性（两轮 run 全等）、暂停收口 EOF 判据、自关冷却三测试共用。
- 陷阱登记：tokio read_exact EOF 文案是 **"early eof"**（非 std 的 "failed to fill whole buffer"）；OwnedWriteHalf 无 Clone（两阶段写测试用 oneshot 门闸单任务内完成）；TCP 半关闭后对端**第一次**写仍成功（RST 由第二次写触发）——强制收口断言必须写两次。

## bug18 轮（specifier，五项功能规格轮）

- 限速现状证据链：全局限速 = EngineShared.throttle 单点（engine/mod.rs start() 构造，仅 HTTP 管道接入）；BtSpec.max_speed 字段带 `#[allow(dead_code)]`（BT 引擎从未消费）——「BT 下载限速未接」遗留项的机制落点；cfg.max_speed 同时被 bt_dialog 预填进 BtSpec.max_speed（形同任务级预填但全链路无效）。限速全域化落点 = 协议无关层共享配额（EngineShared 单点扩上传方向）+ BtSpec 任务级两字段 + Reconfigure 载体扩展（bug16 热调命令面已有）。
- 反吸血设计口径（D67）：qBittorrent/libtorrent 无贡献比率自动封禁（仅协议违规断开+手动 ban）→ 主参考 BitComet PSR；三判据 leech（up≥1MiB 且 down<64KiB 且存活≥120s，仅下载侧任务，做种豁免——做种无私上传合法，纯 leecher 拉做种不罚）/ bad_piece（3 次）/ protocol（破坏性消息首封、非法区间 request 3 次）；黑名单 = EngineShared 既有名单（is_blacklisted 三过滤面：拨出候选/入连 accept/tracker peers 吸纳）+ blacklist.yaml 持久化层（损坏=空名单+警告非致命——与 config 致命口径分界）。
- trackers 窗口数据源 = 引擎 tracker 池真实状态（interval 倒计时/失败退避/未运行三态）；t 键退役 = keys.rs cycle_filter 的 t/T 臂删除，页签循环仅 ]/[ 承担（帮助【页签】组条目替换不改总行数）。
- listen_port：现状每任务 `bind("0.0.0.0:0")` 随机 + `unwrap_or(6881)` 展示兜底；目标 = 进程级共享单端口（qBt 会话口径；每任务独立 listener 的分散形态退役）。

## bug19 追轮（specifier，操作者三条 UI 反馈修复 + trackers 弹窗改版轮）

- 「面板有值、弹窗空」缺陷的机制模式：演示预填数据只进对话框缓冲、不进任务档案（demo_bt_trackers 仅修改面板空任务时预填、确认链不落库）——同源数据的两处消费点（T 弹窗读 t.trackers / 面板预填读 t.trackers）必须同库；演示口径的预填必须走创建链入库。修法 = 新增 BT 任务 trackers 留空确认时按「种子元数据自带」口径预置默认 trackers 入库。
- wss 泄漏双源修法：源 1 = 演示预填数据本身含 wss（改 4 条 http/https/udp）；源 2 = 用户输入不经校验直落任务档案——确认链逐行 scheme 白名单校验（http/https/udp，大小写不敏感，首违即拒），toast + 焦点回 trackers + 整单不落库（qBt 确认语义），与引擎侧拒入池构成双过滤面。
- trackers 弹窗改版落点：qBt 列口径 = #/URL/状态/Peers/Seeds/消息（类型并入状态，状态三态不变）；URL 换行 = wrap_by_width 按显示宽贪心折行 + 续行仅回填 URL 列（首行携带全部数据列）；折行后显示行为滚动单位（flat 行集，滚动条 max = 总显示行 − 可视行）；列排版 push_col 按绝对列偏移铺 span（cur 游标推进，CJK 宽度走 w()）；SbKey::Trackers 五件套（enum/bar/max/scroll/set）与 pieces 完全同构。

## bug20 追轮（specifier，操作者六条 UI 反馈：细线分隔/续行同色/反终端自动链接/对称 padding/删底部提示）

- 渲染层反终端自动链接注入纪律：VS15（U+FE0E，零宽、GCB=Extend 不独立成格）+ 相邻 span ±1 微差色（fg_shadow RGB±1）双保险打断终端 URL 模式识别；注入点必须在 disp_window（水平视口切窗）/折行分段**之后**——直接改缓冲会污染数据源并使光标/点击映射失准，注入在切窗前则视口边缘切片可能漏 scheme；共享组件经 `no_link` 参数收口（命令窗口 false、BT trackers 面板 true），udp 行不注入（终端不识别非 http 形态，无需注入）。
- 浮层删底部提示行的两处联动：可视行公式随动（vis = 内框高 − 3）；滚动条 total 口径把分隔细线计入 flat 行集。删显示类 UI 反馈必须同步翻转验证脚本断言方向（原「有提示」断言改「无提示」），否则旧断言假绿掩盖新口径。
- 表格右 padding 对称推导：左 padding 2 + 末列文案宽恰好用满 content_w ⇒ 右视觉 padding = 左 padding。本轮 URL 列 36→44 承接增量、状态/Peers/Seeds/消息 右移（49/62/69/76），消息列预算 = content_w − 76 = 8（最长文案「重试 29s」= 8 列）恰好齐平——改列宽的核平公式：最长列文案宽 = content_w − 列偏移。
- 折行同色的实现口径：续行与首行同一 Style（FG）即可，颜色一致性由 span 构造点保证；验证脚本对纯色差断言无 PTY 手段（文本捕获不带样式），以「续行无 # 前缀回填 URL 列」结构断言 + 代码构造点评审双保险登记。

## bug18-coder 轮（2026-11-02，五项功能实现落地图谱）

- 全局/任务级限速的 min 合成实现口径 = 每 chunk 对全局桶与任务桶**各 acquire 一次**（两桶串联取币，紧桶自然成为瓶颈）——不能预合成 min 值建单桶：全局桶是跨任务共享配额，任务桶归任务私有，合成语义必须在消费点保持两桶独立。EngineShared 拆 throttle_dl/throttle_ul 双桶（dl = HTTP+BT 下载共享，ul = BT 上传），Throttle 新增 set_rate 支持运行时热调（rate=0 = INFINITY 不限）。
- BT 下载限速挂点 = peer_pump 读循环（read_msg 后、转发 PeerIn::Msg 前，仅 Block 消息 acquire）：per-conn 并行取币不阻塞引擎主循环——若挂 on_block（主循环）会让 accept/tick/cmd 全部被限速等待拖住。上传挂点 = Request 臂 spawn 任务内、send(Block) 前（ul 全局桶 + 任务桶），不阻塞 select 主循环。DlFlow{global,task} 经 spawn_outgoing/incoming_peer → run_peer_loop → peer_pump 透传。
- 进程级共享监听端口的落地形态 = std::net::TcpListener 同步 bind（EngineHandle::start，占用回退随机 + 启动警告收集后 toast）+ EngineShared 持 std listener 与 `OnceLock<Arc<tokio TcpListener>>`：tokio from_std 只能注册一次，首个 BT 任务在 run() 内 get_or_init 转换，后续任务 clone Arc；announce port = listener.local_addr().port() 全任务同值。bind_bt_listener 必须在 cfg 解析后、main_loop spawn 前执行。
- 反吸血三判据落点：leech 判据在 1s tick 臂遍历（!seeding && cum_up≥1MiB && cum_down<64KiB && connected_at.elapsed≥120s，做种豁免 = seeding 布尔）；bad_piece 在 on_block 校验失败分支计 st.bad_pieces（≥3 封禁，归属交付完成块的 peer——piece 可能多 peer 拼块，归属近似为完成者，D67 允许实现定义）；protocol 三源 = Unknown 消息 id 首封 + pump 读循环 BtError::Peer(_) 帧错（区别于 BtError::Io 的网络错，不改协议枚举加 PeerIn::ProtocolViolation 变体分类）+ 非法区间 request 计 st.invalid_requests（≥3 封；choking 期间的 request 不计数——合法行为）。统一 ban_and_drop：黑名单落 EngineShared + blacklist.yaml record + ⛔ toast + PeerOut::Drop（graceful_close 自动满足 FR-02-27②）+ 候选池摘除。
- blacklist.yaml 持久化的测试隔离门 = EngineShared.blacklist_file: Option<PathBuf>（生产 Some(ezr_dir/blacklist.yaml)，shared_for_tests 恒 None）——封禁副作用挂 record 调用点，测试零磁盘副作用；同 IP 重复封禁不重复记条目；损坏=空名单+警告文本返回（load 返回 (entries, Option<warn>)，警告并入口径沿 cfg.warnings 的 ⚠ toast 通道）。
- trackers 弹窗真实数据源 = TrackerReport 增加 url + interval/retry_secs（失败分支先算退避后 send），引擎 tr_rx 臂转 Evt::BtTrackers{id,url,working,peers,seeds,next_in_secs}；app 侧 TrackerRow{url,working,peers,seeds,next_at} 存 HashMap<task_id, Vec>，渲染按 t.bt.trackers 权威序 + url 查状态；任务未运行（state.shows_conns() false）或无引擎回报 = 待 announce；倒计时存 Instant 在 draw 期换算剩余秒（不存秒数避免静止倒计时）。

## bug23 轮：限速单位口径三层归一与 BT 暂停→恢复的重复下载特征（反吸血修复）
- 限速单位三层口径（bug23 定案）：config 文件键解析 = **二进制 KiB/MiB/GiB（1024^n）
  为新规范 + 旧写法 KB/MB/GB 仍按十进制兼容**（parse_speed 的 SPEED_UNITS 表按后缀
  最长优先排列：gib/mib/kib 先于 gb/mb/kb 先于 b——旧表只有 mb/kb/b，「512 MiB/s」
  会被 b 后缀截成「512mi」解析为 0 = 静默不限速，这是旧口径真缺陷）；对话框限速
  字段 = 二进制（speed_unit_mult，bug21 既有）；**裸数字恒为 B/s**（parse_speed 与
  parse_speed_limit 均然，测试钉死）。
- 限速预填显示规范 = fmt_speed_limit（GiB→MiB→KiB→B 整除链，非整倍数显裸 B/s，
  0 显「0」）：5 处预填点全接（Add/Modify HTTP、AddBt/ModifyBt、cmd open_add_dialog_with），
  fmt→parse 恒等（round-trip 测试钉死）——「修改窗口显示裸整数 51200」类困惑的
  根治 = 显示层永远带明确单位，而不是改解析。
- 修改窗口限速**清空确认 = 回填 config.toml 任务级默认**（task_max_download_speed/
  task_max_upload_speed，HTTP 无上传字段），不再保留旧值；添加窗口空输入本就回退
  down_prefill（=config 默认）无需改——「空输入」语义两窗口统一为「跟随配置默认」。
- **BT 暂停→恢复触发 BitComet 反吸血的机制链**：Pause 直接终结引擎任务（连接随
  引擎退出），partial（已收块、未验完 piece 的内存缓冲）全丢；Resume 拉起新引擎
  重新向同一 peer 请求**完全相同的 (index, begin, length) 区间**——对端可观测的
  「同区间重复下载」正是反吸血规则的触发特征（下载量涨、上传恒 0、进度零增益）。
- 修复三件：①BtSidecar 增可选 partial_pieces（serde default + skip_serializing_if
  → **版本号不 bump**：旧构建 serde 忽略未知字段照常读 done，新构建读旧文件得空
  partial——字段级前后向兼容比版本 bump 平滑）；块数据 b64 存 String（字段级
  decode 失败只丢块不拖垮整档，done 进度免受池鱼）。②restore_sidecar_partial 启动
  恢复：验证链 = 覆盖内 ∧ 非 done ∧ begin 对齐 REQUEST_BLOCK_LEN ∧ 单调不重叠
  （next_begin 游标）∧ 界内 → 进 partial；**完整恢复的 piece 直接组装校验落盘转
  done**（留全 claimed 的未验 piece 会掉进 endgame 陷阱）；校验失败/写盘失败整块
  丢弃走重下（自愈）。③endgame 必须跳过 partial 已收块——endgame 语义是「找回
  丢失的请求」，已收块不是丢失；不加此跳过，恢复后的 endgame 窗口照样重发恢复块
  （实测复现后才定位到：claimed 检查只挡非 endgame 臂）。
- 启动序列次序陷阱：先 load_full 恢复、再 save_bt_sidecar_full 回写——反过来
  （先 done-only 保存再加载）会把文件里的 partial 抹掉；启动回写同时完成归一化
  （滤掉恢复中验证失败/写失败的残条）。
- 中断点语义边界：启动重校验窗口内的 Pause 仍存「已校验∪未校验余量 + 空 partial」
  （partial 此刻必空），**恢复后又在重校验窗内再暂停**会丢上一轮 partial——极边缘
  （重校验窗内连按两次暂停），登记为可接受边界。
- 弹窗末列宽度口径（bug24）：**末列预算 = content_w − 末列起点偏移**，不是独立
  常量——放宽窗口只涨 content_w，末列起点（TRACKERS_COL_MSG=76 等）不动即自动
  变宽；反向陷阱：右移列起点（如 bug20 把消息列推到 76）会**吃掉**末列预算。
  trackers 弹窗 94×22 下 content_w = 88、末列预算 12（容「下轮 NNNNNNs」6 位秒数）。
  定宽 CJK 列布局改动时先算一遍「文案宽 ≤ 末列预算」再收工（下轮 5 列 + 秒数 N 列
  + s 1 列）。

标志列轮（v1.41/D69）：qBt「Flags 列」取证锚点 = 官方 FAQ（Trackers 面板无 Flags 列、
  Peers（用户）面板 Flags 中文列名「标志」——操作者口中的「trackers panel Flags」按 Peers 面板判定，
  先取证再落地防臆造列）；qBt 全集 15 旗标裁剪法 = 只收引擎已具备状态源对应的旗标（P/S/X/H/E/e/L
  无状态源不收，防死旗标列）；判定表直接映射 ConnStat 既有 peer_choking/am_choking/peer_interested
  三字段 + choker 乐观槽 + 入连方向，am_interested 不必新增跟踪（Bitfield/Have want 判定同口径复算）；
  标志极值列宽推演 = 组合互斥分析（D/d 互斥 K 于我方 interest、U/u 互斥 ? 于对方 interest∧choke 配对、
  O 互斥 u 于乐观必 unchoke ⇒ 极值 DUOI 4 枚 + 1 空白 = 列宽 5）；列插入位置 = 地址后第二列
  （状态列首屏可见性优先于 qBt GUI 的列尾位置——TUI 视口窄横向滚动常态化， bury 在 91 列外的状态列不可用；
  附带收益 = 末列「协议」吸附语义零改动）；**收缩基线随列插入平移纪律 = client_w = max(下限, vw_pre − 基线)，
  基线 = 内容宽 − 客户端列宽，插列后基线 + 列宽（60→65）、整表完整可见视口下限同步平移（86→91）——
  改 BT 列集必须同步重推收缩基线与视口下限两数，漏推 = 收缩臂失效假完整**；帮助窗口缩写图例 = 每条 kd 描述
  ≤ 内框余宽 46 显示列（70 宽 − 4 缩进 − 16 键名列 − 4 余量），超宽被 Paragraph 无 wrap 截尾，
  一行放不下拆多条目（8 缩写 → 5 条目）。

- **BT 下载排队时间动态管线（libtorrent update_desired_queue_size 移植）**：现象：固定 64 深
  请求管线在带 RTT/抖动的真实链路上给 seeder 的排队缓冲只有 ~400ms（64×16KiB），线级实测
  qBt 内核 libtorrent 维持 330–460 在飞请求（≈3s 数据量），延迟尖峰期间 ezr 队列先耗尽、
  seeder 断粮、管道空转；处置：`issue_requests` 目标深度 = `clamp(3s × per-conn 速率EMA ÷ 16KiB,
  64, [bt] peer_pipeline)`，速率源 = `ConnStat::speed(&down_window, cum_down)`（conn_views
  周期性翻转窗口），默认上限 64→512（3s×2.5MiB/s=480 与 libtorrent 实测吻合；<
  libtorrent `max_allowed_in_request_queue` 2000 丢弃线，安全）；根因：libtorrent 的
  `request_queue_time=3s` 语义——在飞请求数应正比于下载速率而非固定值，起步阶段速率 0
  自然回落到下限形成事实上的 slow-start。
- **BT 零连接紧急重拨**：现象：握手挂起（双向互拨碰撞/丢包/半开）时 ezr 要吃满
  handshake_timeout 10s + `peer_retry_base << fails` 退避（5s×2^n）才重试，单候选场景一次
  碰撞 = 白等 20s+（基准里首 piece 前 14s）；处置：`fill_peer_slots` 在 `conns.is_empty()`
  时退避基数与上限都降 1s（有连接时维持原节奏防拨号风暴，失败连接本身还有
  connect_timeout 3s 兜底节流）；根因：BT swarm 里双方同时互拨是常态，libtorrent 靠
  并行拨多候选 + 快速重复试掩盖单点挂起，ezr 单候选时没有并行兜底，只能靠快重拨。
- **用户态延迟代理 + BT 帧感知观测法**：现象：沙箱无 netem 权限（`tc qdisc` RTNETLINK
  EPERM），局域网 RTT/抖动场景无法直接复现，限速 seeder 下 ezr 线速已达 cap，瓶颈
  （队列深度、启动死时）在传统速度曲线上不可见；处置：asyncio TCP 代理（监听
  127.0.0.1:17905 → 转发 127.0.0.2:17903，双向 read→sleep→write 注入延迟）+ 帧级 tap
  （68B 握手偏移 + 4B 长度前缀流式解析，按消息 id 统计 request(6)/block(7)/cancel(8)，
  每秒采样 outstanding = req − block − cancel 落 JSONL）+ mini_http_tracker 加
  `--static-peer/--only-static-peers` 把代理地址注入 announce 应答；根因：wire 级帧统计
  能无侵入量化「seeder 侧请求在飞深度」这个速度问题的直接因变量，配合速度曲线把
  差距拆成「稳态 vs 启动」两个可分别归因的成分。

## 速度追查第二轮（2026-11-06，连接去重端点化 + 管线速率源引擎级 EMA）
- **per-IP 连接去重是 libtorrent 语义的误移植（本轮最重要发现）**：现象：bench s1l1
  （1 seeder + 1 并行 lt leecher，同 127.0.0.1）ezr 前 60s 只连到 leecher（标志 K 互瞪），
  seeder 候选被既有连接按裸 IP 挡死，60s 空闲置换才解套，均速 1.16MB/s；处置：候选拨出
  与入连接受都改端点级（ip:port）判定，同一客户端实例的出连+入连双通道交握手后 peer_id
  重复裁决收口；根因：libtorrent `peer_list` 的 allow_multiple_connections_per_ip=false
  真实语义 = peer 表按地址单条目 + add_peer 同地址只更新端口 + new_connection 仅在
  同地址且有活连接时按方向（双向出/双向入拒新、一出一入按端口比较裁决）处置，连接一死
  条目即刻可复用——从不因「同 IP 已有连接」拒绝不同端口的 peer；ezr 的 per-IP 规则把
  「防双连」错做成了「防同 IP 一切连接」，且以 60s 空闲置换为唯一逃生口。
- **管线速率源曾被 UI 快照窗口污染**：现象：动态管线目标（3s×速率）在真实突发-间隙
  流量下于 64↔512 间振荡，低目标期间 `issue_requests` 直接拒绝补管线（inflight ≥ target
  即 return），seeder 断粮空转——夹具回环/代理基准因流量平滑测不出；处置：速率源改
  ConnStat 独立字段（pipe_ema/pipe_sample），仅引擎 1s tick 更新，UI 的 conn_views 继续
  翻转 down_window 但不再影响管线；根因：`conn_views`（250ms 进度节流 + 1s tick + 事件
  路径多处调用）每调用即重置 down_window，issue_requests 逐块读取的「速率」实为距上次
  UI 快照的瞬时值，突发后第一个块把速率估成 ~0，目标塌向下限并拒绝补管线，形成
  「浅管线→间隙→更低估计」的自锁；libtorrent 对照 = stat_channel 整数 EMA
  （avg×4/5 + sample/5，每秒一次）喂 update_desired_queue_size，与 UI 完全解耦。
- **libtorrent 请求队列全参数口径（移植对齐基准）**：desired_queue_size 成员初始化 4；
  slow-start 期间每收一块 +1 且 EMA 不覆盖，退出口径 = 未被 choke ∧ 上一秒有进账 ∧
  上一秒+5KiB ≥ 本秒进账（速率平台）；非 slow-start 每秒重算 3s×EMA÷block，钳
  [min_request_queue=2, max_out_request_queue=500]；snub（块超时）把 desired 压 1；
  发请求守卫 = download_queue ≥ desired 即停（低目标同样阻断补管线，故速率源质量是
  生死线）；seeder 侧 max_allowed_in_request_queue=2000 之外，在飞请求超
  max_out_request_queue(500) 会被对端丢弃——ezr peer_pipeline=512 略高于 500，注意。
- **seeder 端 choker 不构成 ezr 劣势（反吸血疑云排除）**：choker.cpp 三算法
  （round_robin/fastest_upload/anti_leech，qBt 默认 round_robin）首键都是
  downloaded_in_last_round（纯 seeder 恒 0）、次键 upload 优先级；round_robin 配额
  = piece_length×seeding_piece_quota(20) 且 unchoke ≥1 分钟才轮替，多 leecher 公平
  分摊——差距只能来自连接生命周期与请求管线，不在 choke 策略。
- **第三方同 IP 纠缠不可修只可绕**：lt leecher 在 ezr 拨入时按端口比较裁决误杀自己的
  seeder 连接（libtorrent 自身在多客户端同 IP 拓扑下的已知纠缠），修复后 ezr 的残余
  14s 启动段 = seeder 对第二个同 IP 入连的 duplicate_peer_id 拒绝 + 一次 5s<<1 退避，
  属第三方行为；真实局域网（各机独立 IP）无此段。

## bug25 轮：面板速度单位二进制化 + 并发列宽改版联动 + hscroll 宽字边界 artifact
- **现象/处置**：①面板层活速显示（头部全局/峰值、任务行 ↓/↑、并发速度列）三面板同源
  `ui/text.rs::fmt_speed` 单点十进制（KB 1000/MB 1e6），与对话框层 fmt_speed_limit
  （KiB/MiB/GiB 二进制）及 config 键新写法口径割裂——单点改判四档 1024 进位即三面板
  全量生效，显示精度阶梯沿用尺寸类 fmt_size 惯例（KB {:.0}/MB {:.1}/GB {:.2} →
  KiB {:.0}/MiB {:.1}/GiB {:.2}），属性测试后缀封闭域同轮翻转；尺寸类 fmt_size/
  fmt_size_pair 与限速输入层 kb/mb 二进制速记不在速度显示范围、不触碰。
  ②并发面板列宽改版（速度 8→12/累计 8→10，内容宽 99→111、HTTP 22→28）必须四点联动：
  列宽表、内容宽常量、客户端收缩基线（65→77，= 内容宽 − 客户端列 34）、整表可见视口
  阈值（≥91→≥103、≥99→≥111）——沿标志列轮「基线随列插入平移」纪律第二次实证，漏推
  即收缩臂失效；速度/累计四列表头右对齐 = head_cell_r（pad_left）仅四处调用点，
  数据单元格对齐零改动。
  ③ratatui `Paragraph::scroll((0, hscroll))` 左边界宽字截断 artifact：右端吸附带外
  （edge == content_w，如 hs=59/内容宽 103）仍可现末列半字（左切断宽字被丢弃整体
  左移一位）——吸附测试取值必须 0..=max 探针实测校准，不能纯公式推演；带内
  （右缘 ∈ (内容宽−4, 内容宽)）吸附语义不受影响。
- **根因**：显示单位口径分层（面板活速 vs 对话框输入 vs config 键）历史割裂；列宽
  派生量（内容宽/收缩基线/视口阈值）是列宽表的隐式函数；ratatui 逐 cell 跳过在宽字
  中缝的可见窗收缩一格。

## cleaner 轮（2026-11-05）：App.windows 死状态裁决与判重口径单点化
- **只写不读字段的识别与手术**：`App.windows: HashMap<u32, SpeedWindow>` 全部引用 =
  insert/get_mut+push/remove/contains_key（测试），零 get/iter/values 消费者——数据
  只进不出。语义换代注释即废弃信号（"BT 任务速度不走进度窗口：任务速度与并发 panel
  行同源"，BT 分支已排除喂窗；HTTP 的 t.speed 亦另源）。手术 = 删字段+init+5 文件
  喂窗/清窗点（bt.rs on_progress 整块、evt.rs Progress/PausedDone/Failed/DownloadDone/
  Invalidated/ghost 臂、tasks.rs 4 处、dialogs.rs remove_task）+ SpeedWindow/WINDOW
  import 按残余使用保留（conn_windows 活跃）。识别判据：rg 全引用按读写分类，写面
  覆盖读面缺失即死状态；"失去读者"类 cleaner 候选先查 UI 消费链再裁决。
- **判重口径与目录口径耦合单点化**：HTTP/BT 两条添加确认链的"空输入回退默认目录 +
  normalize"重复（2 处 9 行）且判重比较（t.save_dir == dir）直接消费该解析结果——
  提取 `App::resolve_confirm_dir` 单点化，防判重口径与目录口径漂移。jscpd min-tokens
  40 扫 7 变更面文件 68 clones（10.48%），bug25 区间相关 19 个：生产代码 2 处收敛、
  既有测试 fixture 群（追加纪律不动）、新增测试小段预置保持可读性，逐个裁决登记。

architect 轮（2026-11-06）：arch_check.sh 规则 14 白名单漂移是「响亮失败」设计而非误报——后续轮新增面板（命令窗 cmd_sb/cmd_cursor_screen、trackers 弹窗 trackers_scroll/trackers_sb、BT 对话框 dlg_bt_sb/dlg_trackers_sb/dlg_trackers_h_sb）的渲染回填字段未登记白名单即红；修复路径 = 逐一核实消费点确证同类回填模式（SbKey 映射/鼠标命中测试/ui::draw 光标绘制消费/键盘写+渲染钳制双写）后**显式扩白名单 + 注释登记判例**，不做字段重命名迁就检查器；白名单扩展必须配阳性对照（注入 app.selected 写 → 红还原 → 绿）。engine↔bt 模块级双向类型引用（bt/engine.rs use crate::engine + engine/mod.rs use crate::bt）= 既定协调枢纽模式而非依赖环：EngineShared/BtTaskCmd/Evt/BtTunables/BtConnView/TorrentMeta 是契约类型，Rust 可见性已强制窄接口（bt 只能见 engine 的 pub 门面，impl 子模块 pub(super) 对 crate 树外不可见）——拆分属「依赖共享可变状态的长分派拆分」不安全类，登记移交 hardender 变异暴露后针对性拆。PieceMap 写盘计划的真不变量是**全局守恒**（Σ 覆盖 piece 的计划字节 == selected_total）：逐 piece 守恒与「未选文件零区间」都是假不变量——未选文件贡献 piece 网格（num_pieces 按 total_all 含未选算）但无计划条目、piece 与选中区边界相交时计划只含交集字节、pieces_of_file 按 size>0 返回 span 与 selected 无关（selected=false size>0 返回真实区间，仅 size==0 返回 (0,0)）。

## v1.45+v1.46 路径基孤儿接续：resume_orphan 标记生命周期与双臂分叉落点
- **实现口径**：FR-01-26 接续判定的占用守卫（v1.45）= 任务列表内任何未完成任务（state != Completed）同保存目录同目标名即占用，先于 sidecar 匹配评估（`resumed = !occupied && sidecar 存在`）；对话框与 CLI 添加同口径。同 URL+同目录添加仍由重复判定错误窗口（01-add-task-16）先行拦截，不经接续臂。
- **判别载体落点**：Task 新增 `resume_orphan` 标记——添加时路径基匹配成功即置位（=孤儿候选、未探测确认）；**探测相符（Evt::Probed）即清位收编**（此后一致性失效按自有臂 07 原地作废）；**探测不符（Flow::OrphanRedirect）即消费改道**。标记随注册表 serde(default) 持久化——探测前崩溃重启后仍按孤儿臂裁决，孤儿数据不丢。
- **改道点 = 获槽 + 探测完成时**：supervisor 一致性不符按 `spec.resume_orphan` 分流 `Flow::OrphanRedirect`（不删 sidecar）vs `Flow::Invalidated`（删 sidecar，自有臂 07 口径不变）；App 收 `Evt::OrphanRedirect` 后改名重排：**去重谓词含自身**（改道语义=无条件让出当前名，链起 `<名>.1`）+ exists_on_disk（后缀碰撞不覆盖既有文件），download.rs 单流台账/文件不符点同分流保孤儿零动作。
- **根因**：孤儿 sidecar（原任务已删）与自有 sidecar（暂停/失败/重启续传）在磁盘路径形态完全一致（`{dir}/{name}.ezr`），且 alloc_task_id 随机分配可能撞上孤儿 sidecar 内嵌的旧 task.id——唯一可靠判别 = 添加时点的语义标记而非运行时探测；arm 选择必须在 supervisor 内完成（它掌握 sidecar 文件删除权），App 只负责改名重排与静默。
- **bug26 轮**：任务创建默认值的接线不变式——「config 键 = 新建任务默认值」类需求必须覆盖**全部**任务创建路径（HTTP 添加对话框 / BT 添加对话框 / CLI add_cli_task / 命令窗口分流），任一路径漏接 = 该入口下功能整体失效且对话框路径测试全绿掩盖（本轮 CLI 路径漏接任务级限速默认，致 CLI 添加的 HTTP 任务恒不限速）。限速生效链复查基线：引擎双桶（全局+任务）串联取币、Reconfigure 热调、注册表往返四条链路均有测试锚点后，新入口只需验证「值落位」。

**bug27 轮（2026-11-07，coder）**：任务唯一性判重谓词单点语义——「同 URL 即任务身份」（操作者钦定），与保存目录解耦；旧口径「URL+保存目录」源自 bug13 轮归一判重的措辞惯性，属口径漂移而非实现缺陷（三入口 HTTP 对话框/BT 对话框/CLI 的判重状态：前两者谓词多了一个 save_dir 条件、CLI 根本无判重）。修复不变式：判重谓词改动必须 rg 全部任务创建入口（dlg_finish_add / dlg_confirm_add_bt / add_cli_task）同步落地，CLI 入口无对话框载体、提示走 toast（⚠ 前缀）——载体差异不构成豁免判重的理由。判重与 FR-01-26 接续守卫是两层独立拦截（判重按 URL 先行、守卫按目标路径后置）：同 URL 异目录在判重层即被拒，不会流到接续链；异 URL 同名才进守卫/序号臂——两层谓词不同维度，合并不得混淆。残留影响面核查：判重收紧只减不加（更多输入被拒），-name dedupe（异 URL 同推导名 .1 递增）与断点接续（注册表无同 URL 时 sidecar 路径基匹配）链路不受影响，restore/孤儿接续场景实测全绿。

## bug27 清理轮：添加确认链三单点化（判重谓词 / 任务名推导 / 任务注册尾部）
- cleaner 轮把 bug27 引入的三入口判重谓词复制（HTTP/BT/CLI 各一份 `tasks.iter().any(t.url == url)`）
  收敛为 `App::url_task_exists`（dialogs.rs，与 resolve_confirm_dir 同族同位）；dialogs/cli 的
  occupied→sidecar→dedupe 15 行名推导双胞胎收敛为 `App::derive_add_task_name(&url, &dir) -> (String, bool)`；
  HTTP 注册尾部（push+关窗+filter 归零+选中末行）提取 `App::register_new_task` 后 BT 入口第三处
  手写尾部一并复用。延续 resolve_confirm_dir 的「口径单点化」先例：唯一性判重的语义演进点
  （bug27 同 URL 即身份）从此只有一处实现面。
- **BT 入口内联序号循环不并入 namegen::dedupe**（裁决保留）：内联 while 无 dedupe 的 >10_000
  时间戳回退臂，病态边界行为严格不同——保持行为纪律下不并网；如未来统一需先改 dedupe 回退
  语义或内联臂补回退（属行为变更，移交裁决）。
- 对话框入口链现状：validate_add_url（空/协议守卫）→ resolve_confirm_dir（目录口径）→
  url_task_exists（唯一性）→ derive_add_task_name（占用/接续/去重）→ conns_from_input（并发钳制，
  HTTP 拒绝式与 BT 钳制式语义不同各自保留）→ Task 构造 → register_new_task（注册尾部）→
  announce_*（载体分众 toast/错误窗口留在入口）。

## architect 轮（2026-11-07）：交互层分派复杂度定性、bt 层护栏收口与神结构拆分裁决
- 四阶段评审零违规：分层基线实测合规（main→app→engine→model；ui→app/model；app→bt 仅
  TorrentMeta 纯解析消费；engine↔bt 协调枢纽沿 2026-11-06 裁决）；app 层 ratatui 触面仅
  `layout::Rect` 几何类型（ui 回填既定架构，规则 14 白名单守写侧）；核心无 UI/IO 可测性有
  appcore 747 / engine 743 双套件实证。
- **高 comp 函数定性法：先辨「本质路由复杂度」再决定拆不拆**。焦点路由分派
  （add_bt_dialog_char 13 臂 / modify_bt_dialog_char 10）与多臂守卫链（parse_speed_limit 9、
  overlay_open 8 臂 || 链）的 comp 来自路由决策本身，各臂已委托单一职责助手
  （insert_conns_digit/insert_limit/bt_list_char/dlg_activate_*）——再拆即「长分派拆分
  （参数列表膨胀、状态跨模块漂移）」的不安全类；共享 &mut App 的工作树 + hardender 关闭期
  裁决**不拆**，移交登记。判据：把函数改成 match 后臂数不变 ≈ 本质复杂度；臂体超过一屏
  或混杂无关行为才属可拆。
- **App 神结构（~140 字段）拆分裁决：不拆**。>100 变异点三文件（app/mod 142 / dialogs 101 /
  bt_dialog 100）点数与行数 ≈0.06–0.08 点/行属交互层常态；拆分收益（hardender `--file`
  分块跑变异）无消费方；字段聚类（几何回填/滚动/弹窗开关/连接统计/引擎通道）清晰且模块
  边界由规则 12/13/14 守护——拆子结构触及全模块签名，风险高于收益。
- arch_check.sh 16→17 规则：规则 16（机制层禁渲染框架）扫描域扩至 src/bt（原扫描域漏盖
  bt 层——评审实测 bt 零渲染导入但无规则固化）；新增规则 17（bt 层禁 app/ui use）——
  bt 分层箭头白名单 = bt→model/engine、app→bt 纯解析、engine↔bt 枢纽。两条阳性对照实测
  变红后移除复绿（尾注登记）。
- Dialog 测试字面量克隆家族（179/165/142tok ×8 处）收编 `testutil::dialog` 工厂（测试基建
  微调，零行为变更）；判重错误窗口测试对提取 `dup_hit_app` 共享 setup（差分点=对话框目录
  参数化，两测断言意图文案保留）。PMD CPD 全仓 200→181。;

ws/webrtc 轮（2026-11-09）：TrackerUrl 三族分型（Ws 变体与 Http/Udp 同级、parse 白名单五族大小写不敏感、udp 仍走 host:port 校验）+ announce_ws JSON 文本帧契约（info_hash/peer_id 小写 hex——原始 20 字节非 UTF8 不可直入 JSON；response peers 带 peer_id 供信令定向）+ WebRTC DataChannel 流适配器（RTCDataChannel→AsyncRead/AsyncWrite：读=on_message 推 VecDeque<(chunk,offset)>+reader waker，写=后台发送任务消化有界 mpsc（webrtc-rs send 是 async 不能在 poll_write 直调）+try_reserve 满时 overflow waker 由发送任务逐帧唤醒）+ 信令设计三决策（①offer 角色按 peer_id 字节序确定分裂防 glare——只对「大于自身」的 swarm peer 发 offer；②offer 定向 to_peer_id 由 tracker 中继到该 peer 下次 announce 响应，offer_id 去重；③AnnounceCtx 携 signals Arc<SignalState> 任务级共享跨 tracker 去重 busy）+ webrtc-rs 0.14 API 五坑（send/close/local_description 均 async；on_data_channel 收到的 channel 已 open 不触发 on_open——发起侧 on_open/应答侧直接用；on_open 是 FnOnce 只能捕获 stream 一次；RTCPeerConnection 在 peer_connection 模块根、RTCIceGatheringState 在 ice_transport::ice_gathering_state；ClientConfig 加危险验证器必须 builder().dangerous().with_custom_certificate_verifier 链而非 with_dangerous_verifier）+ wss 自签信任口径（QA-BE-20 明示 harness 自签——accept-any ServerCertVerifier 四方法全 assertion+provider supported_verify_schemes）+ std MutexGuard 过 await 的 Send 假阳性规避（if/else 内 drop(guard) 后 await 仍报 held——锁临界区整体收进 { } 块让 guard 在 await 前作用域结束，布尔结果外提）+ WS announce 无代理面登记（spec 各按自身协议，ws 臂 proxy 未接 reqwest 等价物=遗留受限；操作者 20261109 裁决不补齐，边界关闭）

- **真实 WebTorrent ws tracker 契约三则（20261109 与 webtorrent-cli 6.0.1 实测定案）**：①**响应必须回带 `action:'announce'` 与 `info_hash`**——官方 bittorrent-tracker 客户端 `_onSocketData` 按 `data.action` 分派，缺省判 `invalid action` 走 `_onSocketError` 销毁全部 pending offers 与 socket；补 action 后 `_onAnnounceResponse` 对 `data.info_hash` 做 `bin2hex`，undefined 直接 TypeError 进程崩溃。ezr 自身解析按 interval/顶层 offer/answer 宽容分派故未暴露。②**offer/answer 中继是服务器主动顶层推送**（独立 WS 消息 `{action:'announce', info_hash, peer_id:<from>, offer|answer:{type,sdp}, offer_id}`），响应内捎带数组（offers_to_answer/answers）是 ezr/harness 扩展契约官方客户端不认——mini_ws_tracker 双投递（推送+捎带）幂等兼容两侧。③**id 编码线上形态是 20 字符 latin-1 二进制串**（JSON 序列化时控制字符转义、≥0x80 走 UTF-8 多字节），40 hex 为 harness 旧契约——`bin_string`/`id20` 双形态兼容（tracker.rs）。定位方法论：TCP 记录代理抓双向帧 + Node ESM 依赖打桩须直接 patch node_modules 文件（`--require` preload 对 ESM 不生效），streamx `updateNonPrimary→_destroy` 栈即销毁源；`code=1005`（无 close frame FIN）不等于网络异常，应用层 destroy 亦可呈现。沙箱 NAT 对称型（srflx 端口≠rport）下与公网浏览器 peer 的 ICE 打不通属环境限制，同机受控实验即可证数据面（dc-open→rtc-ready→bt-hs-ok→分片）。

## 文件勾选修订轮（2026-11-09，coder，FR-02-03/19 v1.16 + D73 落地）

- **Reconfigure 文件面四件套联动**（本轮四缺口收敛后的机制图谱）：①删除单一实现路径 = `model::bt::delete_deselected_files`（App 非运行态确认与引擎 Reconfigure 共用一函数——文件粒度 remove_file + 祖先链自底向上 remove_dir 非空即停 + NotFound/IO 失败双静默，D73④⑤⑦ 一处收口；路径基 = metainfo 解析层已含 name 首段，join save_dir 即 v1.42 布局）；②句柄先关后删（files_handles 按索引 remove——不关句柄则 Linux unlink 后陈旧句柄写孤儿 inode，勾回重下文件永不落盘，句柄关闭的「资源泄漏」表象下藏着数据正确性炸弹）；③**done 集合跨 Reconfigure 持久**：落盘删除后必须对「selected 且磁盘文件缺失」文件覆盖的 piece 做 done/partial 失效（按文件字节区间→piece 区间推导；跨界 piece 整块重下与「整 piece 下载」既有语义同构）——否则引擎视已完成、勾回补下永不发生（本轮集成测试 20s 超时的真根因，失效后 downloaded 即刻回落是 App/引擎两侧对账的关键信号）；④PieceOrderCache.avail 是 Bitfield/Have 事件流的累计值，重建 pmap 时**不得** `PieceOrderCache::new()`（avail 清空后无事件源、rebuild 出空 order → 泵空转），必须从既有连接 `st.has` ∩ 新 pmap 覆盖集全量重建 avail + `dirty=true`——新覆盖 piece 的 availability 只存在于连接握手期的 bitfield 里，事件流不会重放。
- **请求泵是反应式的**：issue_requests 仅由 Have/Unchoke/Block/在飞超时清扫驱动，无周期调度器；Reconfigure 后既有连接 inflight 为空且 seeder 不再发事件 → 泵永不自启（老语义无「勾回补下」缺口故从未暴露）。files_changed 分支末尾对全部连接主动各泵一次（`if !seeding` 门——做种态无缺口无需泵）。
- **上传暂停（D73②）单点闸门** = `handle_peer_msg` Request 臂 `allowed = !am_choking && !upload_paused`（闸门静默忽略 request：cum_up 不增长 → 并发行速度/uploaded/tracker announce uploaded 三观察面全零，无需动 choker）；语义生命周期 = BtSpec 启动注入（跨暂停/恢复/**应用重启**，载体 `BtTaskData.upload_paused` serde default 随注册表持久化，字段级兼容旧档）+ Reconfigure 回退臂置位（seeding && 重算有缺口）+ 双完成臂（block 校验路径 + tick 路径各一处）清除。正常下载互惠上传（D58）与做种态上传零影响。
- **App 层做种回退（D73①）判据与载体**：确认时 `selected_bytes_of_pieces(done_blocks) < new_total`（piece 记账重算，与引擎 recompute_downloaded 同源同值——跨界 piece 的已收字节计入）→ 状态即时翻「下载中」不等进度帧 + downloaded=recalc + 置 upload_paused；纯删减重算仍 100% → 保持「做种中」（场景 11 与回退臂互斥的判据分界）。`on_bt_done` 无条件重置 seed_left（D73③ 原剩余值作废；原 `if <= 0` 条件让做种期旧剩余值穿越重完成存活）+ 清 upload_paused + toast 照常。

## 做种倒计时补缺口轮（2026-11-10，coder）追加

- **「赋值≠倒计时」缺口模式**：seed_duration_secs（配置总时长）与 seed_left（任务剩余量）的衔接原只有完成时一次性赋值与 UI 显示两环——规格「自 <seed_secs> 起**倒计时**」的后半句（递减与归零）全仓无实现，字段是死数。配置键已实现极易造成「功能已存在」误判：缺口审计须按规格逐 When/Then 对账，按键名 grep 只能证明赋值点存在。
- **递减载体归 App tick 层**：seed_left 是 App 模型显示/持久化字段，`tick_seed_countdown(dt)` 与 tick_retry_countdown 同款口径（逐帧 dt 累计、仅 Seeding 态、归零清底后转臂）。不进 BT 引擎：引擎只认 Cmd::StopSeed，归零的 tracker stopped / 上传连接清空 / 引擎退出全复用既有停止臂，App 侧零新增引擎协议面。
- **归零臂与空格停止臂共用 finish_seeding 单点**（tasks.rs 提取，pub(super)）：转「已完成」+ upload_speed 归零 + 释放槽位 + seed_left 清底 + spawn 发 StopSeed + 即时 save_registry；入口差异仅 toast 文案（`✓ 做种结束: <name>` vs `⏸ 已停止做种（进入已完成）: <name>`）。空格臂原内联实现随即退役——双臂单点 = 行为漂移免疫。

## cleaner 收敛轮（2026-11-10）追加

- **CRAP 收敛的两类拆分落点**（comp=语法决策点+1、cov=1 时 CRAP=comp，门槛 ≤6）：①纯函数提纯——delete_deselected_files 提 `push_ancestor_dirs`（祖先目录收集）、BtTaskData::selected_bytes_of_pieces 提 `span_sum_over_selected_files`（单 piece×选中文件交叠求和），主函数保留数据编排、子函数单一职责，comp 8→6 与 8→4/5；②拆不动的登记而非硬凑——on_bt_done（事件臂守卫链 comp=7）、handle_peer_msg/Reconfigure 臂（分发核心）、dlg_confirm_modify_bt（对话框路由）按 architect 定性法（路由/守卫链=本质复杂度）登记口径。
- **三处 DRY 单点化**：①测试基建收编规范位——tick.rs 两个兄弟测试模块的 recv_cmd/assert_no_cmd 重复对收编 `crate::app::testutil`（pub(crate)，cfg(test) 门控，与 make_app_in 工厂同位）；②NotFound 容忍删除单点化——BtSidecar::remove 与 BT 侧 sidecar::remove 同体实现收编 `model::remove_missing_ok`；③引擎取消命令块单点化——暂停/失败两臂的 bt_stopping 登记 + spawn CancelBt/Cancel 分派收编 `App::request_engine_cancel`（is_bt 布尔参，入口差异留在调用侧）。

## 架构评审轮（2026-11-10，architect）追加

- **8477 行单文件目录化拆分的「私有子模块 + glob 收编」模式**：bt/engine.rs → bt/engine/{mod 6260/pieceio 754/trackpool 738/peerwire 468/conn 358}。保行为的关键 = 子模块私有声明（`mod conn;` 无 pub）+ `use conn::*;` 收编 mod.rs 作用域——engine 内既有项的路径与可见性（pub(super)/pub(crate)）零改动，下游 use 面（crate::bt::engine::X）与 12 个集成测试目标零触碰。职责分片法：mod=编排核心与共享类型（6260 行大头是 cfg(test) 测试主体）、conn=连接状态与生命周期、peerwire=wire 协议编解码、pieceio=piece 读写与校验、trackpool=tracker 池。拆分完整性的机械验证 = `cargo mutants --list` 点数对账：engine.rs 465 → 五文件 20/106/78/209/52 总和精确 465、全仓 5994 不变（搬运不增减）；mod.rs 仅 20 点因变异扫描跳过 cfg(test) 测试主体。
- **对账类规则不入 arch_check 的裁决判据（第 18 条=否）**：coder 轮提请「规格逐 When/Then 全量对账固化为 arch_check 第 18 条」裁决否——When/Then ↔ 规则映射是语义级对应（grep 表达不了「该 Then 被此断言覆盖」），硬编码映射表维护面无界（规格每轮修订即漂移），且与 QA 套件的场景问责职责重复；arch_check 定位 = 结构性边界（依赖方向/可见性/禁入）的 grep 可表达面，arch_check.sh 保持 17 规则零改动。
- bt_dialog.rs（119 变异点）不强拆维持登记：可见性耦合 + 阈值边缘，拆分触及全模块签名（rust.md 口径）；engine 拆分后 hardender `--file` 分块消费面就绪（五文件 20–209 点/文件，全部 <250）。

## v1.47 显示指标轮（2026-11-10，specifier）追加
- qBt 三口径源码锚点（新增）：相关度 = qBt PeerInfo::calcRelevance（peerinfo.cpp）——（对端拥有 ∧ 本端缺失 piece）÷ 本端缺失 piece 总数、本端无缺失恒 0（不是「÷ 对端拥有数」）；显示 ×100 一位小数 + %（peerlistwidget.cpp `fromDouble(relevance*100, 1) + '%'`）；种子健康度 = qBt General「Availability」= libtorrent `torrent_status.distributed_copies`（piece_picker.cpp distributed_copies：每 piece 持有者计数【非种子 peer 持有记 1 + 本端已有记 1】取最小值 + 连接种子数 m_seeds + 超出最小值的 piece 数 ÷ 总 piece 数；qBt 显示 fromDouble(...,3) 三位小数、且 finished torrent 隐藏该行——ezr 因 <s>/<p> 项两态共用选择做种中照常显示，D74⑥ 登记可回退）；分享率 = qBt realRatio（torrentimpl.cpp）——uploaded/downloaded、下载量 < 1% total_done 按 total_done 兜底（防 seeder 丢统计）、分母 0 且上传 >0 显示 ∞（MAX_RATIO → C_INFINITY）、两位小数（propertieswidget.cpp fromDouble(ratio,2)）。
- ezr-demo 同构实现点（新增）：并发 panel 九列 = colw [18,4,12,12,10,10,34,7,8]、客户端收缩基线 81→89（base 123 − 客户端 34）、相关度单元格 pad_left 右对齐 + `{:.1}%`；列表行健康度三段 `{}/{}/{:.3}`（dash 臂 `-/-/-`）与分享项 `share_spans`（标签「 分享」DIM + 数字 MAGENTA、单空格衔接尺寸项=操作者钦定示例字面口径）；数据面 `Connection.relevance`（pseudo_relevance 确定性哈希 0..1、done≥total 臂恒 0）与 `Task.availability`（demo 钦定值 2.418/1.675 + 对话框建单伪随机 0.350–2.749）——单构造点（make_chunk_conns_lease/mk）注入即全路径覆盖，是 demo 数据面加字段的最小改动位。

## ratatui Paragraph 水平滚动遇 CJK 表头跨列截断会整行错位，宽字表格水平窗口必须自行切片（v1.48 轮）
- **现象**：并发 panel「协议」列数据值在特定滚动偏移下越过表头左边界 1 列（操作者屏面实证；
  PTY 复现条件 = 终端宽度使 hmax = 内容宽 − 视口宽 + 1 恰落在表头 CJK 字符跨列位 p+1，
  如 150 列终端 hmax=59 切入「累计下载」末字「载」右半格、160 列同型）。
- **处置**：不再用 `Paragraph::new(lines).scroll((0, hscroll))` 的逐行独立截断，改为按显示
  宽度自行切片渲染水平窗口（`ui::slice_spans` + `slice_by_width`）：按单元格累计显示宽走查，
  完全在窗口左侧的单元格丢弃、跨界单元格按显示宽精确切片（跨界 CJK 以可见余量**前导空格**
  占位、不渲染半字）、其余原样保留，行渲染不再带 scroll 偏移。
- **根因**：ratatui 0.29 `LineTruncator` 对 horizontal_offset 逐 grapheme 消耗显示宽，遇
  `w > offset` 的宽字调 `trim_offset`——宽字不可切分只能整字返回，该行其余内容整体右移
  1 列；数据行纯 ASCII 不触发该臂、不位移，于是表头（含 CJK）与数据在特定偏移下错位。
  陷阱细节：切片时跨界宽字的可见余量必须占位在**原字符位置**（前导空格），若放行尾补齐
  （drop 后 pad-after），同 span 内跨界字后有后继字符时后继内容仍 +1 错位——仅在「跨界字
  恰为 span 末字」时两种写法等价，单点验证会漏。
- **自查口径**：含 CJK 表头的可水平滚动表格，「表头/数据任意偏移同列」必须作为不变式
  守卫（对每个 cut 断言两行单元格起点恒等），且跨界位覆盖须含「跨界字非 span 末字」的样本。

## v1.49 全类型扩面轮（2026-11-11，specifier）
- **作用面扩判的代码落点形态**：任务行标题尺寸项从「协议×状态白名单」（上一轮
  `bt_title_size_visible`：BT 且状态 ∈ 下载中/校验中/后期处理/已暂停）收为单点
  `title_size_txt(t)`（`size_known()` 门控 + 前导空格承载间隔）——作用面扩判时优先
  收单点谓词而非扩散 if 分支，协议/状态枚举再增员也不需要回改；尺寸未知（不可续传
  HTTP 且未入后期）返回空串即「不伪造 0 B」。
- **明细行瘦身成对删除纪律**：删除尾缀数据项必须连同其前置分隔符（`" · "` /
  `"  "`）同删，遗留孤立分隔符会让明细行以悬挂 ` · ` 开头（等待中队列位 0 且无槽位
  提示时 l3 只有分隔符）；四个臂（Failed/Queued/Completed/HTTP fallback）各删一处，
  做种中「已上传 up/total」对不在迁移范围（操作者口径：迁移对象 = 已下载/总字节对）。
- **切页签残留 selection 越界 + scroll 搁浅根因**：`cycle_filter` 只切 filter 不夹紧
  `selected`（另一页签长度不同），`scroll_to_selection` 用旧 selected 把 scroll 推到
  `selected+1-vis`；切到短页签后 `max_items = min(rows, flen - scroll)` 只渲染尾部
  残行（PTY 实测：11 项选中尾项切 4 项页签仅剩 1 行）。修法两层：`cycle_filter`
  夹紧 selected 到新页签范围（光标与动作面立即正确）+ `draw_list` 按视口容量自愈
  夹紧 scroll = len−rows、selected 越界夹紧——自愈点放 draw 层可覆盖模拟状态迁移/
  清理任务等一切集合收缩源，不限于切页签；`scroll_to_selection` 需 `pub(crate)`
  才能从 ui 层调用（可见性是接线第一坑）。
- **窄面板贴合预防**：名称预算公式多预留 1 列（`pct_w + 2`），否则预算恰好的长名行
  `pad = 0`、尺寸与百分比贴合（`96.4 MB100.0%`）；该形态此前就存在于徽标贴合
  百分比，尺寸项加入后视觉恶化显著，属「预留量随行内新增元素同步」纪律。

## v1.50 做种已上传对退役轮（2026-11-11，specifier）
- **删除类修订的「保留判据」翻转链**：历史上明文登记「保留/不在迁移范围」的显示项被后续
  指令退役时，三层判据须同步翻转——守卫测试（断言极性反转 + 测试名 keeps→drops，否则旧守卫
  反向拦截正确实现）、PTY 脚本（该项自「保留项完好」清单移入缺席判据）、规格/QA 做种臂
  （形态串重写 + 历史注记保留退役痕）；本轮 v1.49 的「做种已上传对保留」口径即被 v1.50
  指令退役，v1.49 节该句为历史记录不再回改。
- **动态值缺席判据的形态选择**：fmt_size_pair 产物为无空格 `x/y 单位` 形（`1.71/4.32 GB`），
  与详情面板带空格 `x / y` 形天然可区分；做种上传量随模拟每帧增长（全字面断言必漏），
  缺席判据用「标签缺席（已上传）+ 形态正则 `\d+\.\d+/\d+\.\d+ (GB|MB)`」双判据任意帧稳定命中。
- **孤儿辅助函数随唯一调用点退役**：fmt_size_pair 唯一非测试调用点删除后立即移入 tests 模块
  （pub(crate) fn 留在主代码 cargo build 即报 dead_code 警告，破坏零警告验收线）；
  产品端 ezr task_lines.rs 同名函数归下一 coder 轮同处置。
- **衔接对象改接的同构校验**：分享率项改接健康度项后做种臂与 BT 下载臂 span 序列完全同构
  （share_spans 首跨度自带单空格「 分享」），衔接格式零新增逻辑——改接类修订优先复用既有
  臂的 span 构造顺序而非新写衔接串。

## v1.51 页签状态快照还原轮（2026-11-11，specifier）
- **共享 selected/scroll 是页签状态漂移根因**：两页签共用一对 selected/scroll，切走再切回
  即漂移；修法 = 每页签独立 TabListState 快照（selected_task id + selected + scroll），
  切走时存、切回时还原——快照存「任务身份」而非仅索引：页签内集合位移/收缩（任务完成
  移页签、新增插队）时按 id 重新定位选回原任务，纯索引还原会选中错位邻居（操作者报告
  的缺陷形态正是索引漂移）。
- **还原后必须抑制 tick 视口跟随**：set_filter 还原 (selected, scroll) 后须同步
  `last_selected = selected`——sim tick 守卫「last_selected ≠ selected → scroll_to_selection」
  会把还原的 scroll 吸附回选中窗口，滚轮「只移视口不动选中」留下的选中离屏态被破坏
  （这是「滚动条不在原先位置」的第二根因，不抑制则快照还原只对选中可见项成立）。
- **三条 filter 变更路径收口单入口**：键盘 ]/[（cycle_filter）、鼠标点击页签（原直改
  self.filter + scroll_to_selection）、添加任务跳回（原直改 filter=0）三处同走 set_filter——
  漏一路则该路径行为分叉（如鼠标切页签不还原）；cycle_filter 退化为 set_filter(next)。
- **还原语义与自愈夹紧的分层**：还原 = 忠实恢复快照（含选中离屏态）；夹紧 = 越界兜底
  （selected ≥ len 夹紧 + scroll 越界夹紧，tick 守卫与 draw_list 双层保留）——「尽可能还原」
  的落点是快照优先、夹紧只兜集合收缩/视口变化，不把夹紧当切换语义本体。

## v1.52 页签快照还原产品实现轮（2026-11-11，coder）
- **同构移植的守卫几何不可照抄参考实现**：demo 渲染守卫 110×34 在 demo ITEM_HEIGHT=2 下
  rows=16 ≥ flen'=9 成立，直搬产品（ITEM_HEIGHT=4 → rows=8 < flen'=9）会令「全列表渲染」
  断言在正确实现下也红（行 0 恒滚出视口）——守卫断言依赖视口容量时，容量必须从**被测端**
  常量重推（产品 110×48 → inner 46/4=11 ≥ flen'），不从参考端复制面积。
- **三路径收口的完成判据 = 写点普查归零**：rg `\.filter = ` 全 src，生产代码直写 filter
  必须归零（唯一写点 set_filter），测试直设 filter 属合法非产品路径（bt_dialog/tasks 等
  测试夹具不受限）——「主要路径已接」不算收口，残留直写点即行为分叉源。
- **draw_list 自愈与 tick_clamp_selection 双层兜底不可互替**：tick 层用 visible_rows
  （上一帧视口，App::new 默认 6），draw 层用当帧 rows（真容量）——终端改尺寸/首帧前的
  快照还原只有 draw 层能按真容量兜住；draw 层自愈落位在 empty 早退之后、max_items 计算
  之前（先行夹紧保 qpos/渲染循环下标合法），顺序错置 = 越界下标 panic。

## cleaner 收敛轮（2026-11-12）追加
- conn_flags 表驱动化先例（互斥标志对收 comp）：if 链 8 臂（D/d、U/u、O、I、K、? 互斥对 + 单条件旗）→ (bool,bool)→Option<char> match ×4 + then_some ×2 + 数组 into_iter().flatten().collect()——输出字符序不变（D/d,U/u,O,I,K,?）、comp 17→6、CRAP 17→≤6（cov=1.0 下 CRAP=comp）；判据：多臂互斥布尔对映射到固定字符序列，表驱动不损可读性。
- link_break_spans 双胞胎克隆裁决（CPD min200 唯一批内产品家族）：popups.rs/text.rs 两份完全同体 34 行，但各自捕获**语义分歧的本地 fg_shadow**（popups=saturating_sub(1) 防下溢，text.rs=裸 b-1，b=0 角落 debug panic/release 回绕）——「同体克隆」要读齐其传递闭包捕获链再判可否合并，机械单点化=改变另一侧 b=0 角落行为（违反不引入新行为）；已登记 handoff 移交 fg_shadow 语义统一裁决。（→ architect 收敛轮修正：首臂已捕获 b==0，两版全输入恒等，已零行为差单源化，见下轮追加。）
- spawn+watch 函数纯函数提准先例：start_bt_task 的 panic 消息提取链（downcast &str→String→回退）抽 join_panic_reason 纯函数（Box<dyn Any + Send> 三载荷直测），本体 comp 降、CRAP 达标；提取前后行为逐字等价（format! 参数化仅形态变化）。
- 变异点扫描本轮口径：cargo mutants --list 按文件计数（--file 多值一次扫全批），批次 10 文件 777 点、>100 文件 4 个（app/mod.rs 149/conn.rs 125/text.rs 122/task.rs 101，密度 0.14-0.30/行）——沿 rust.md §7 登记 hardender --file 分块消费，模块边界裁决权在 architect（conn.rs 本身即上一轮 8477 行拆分的产物，变异点 465 精确再分布的延续账）。

## architect 收敛轮（2026-11-12）追加
- fg_shadow「语义分歧」误判修正与 CPD 克隆裁决判据升级（修正 cleaner 收敛轮同日条目）：判「捕获语义分歧」先核对 match 首臂的字面捕获——fg_shadow 两版首臂 `Rgb(r,g,0) → Rgb(r,g+1,1)` 已捕获 b==0，第二臂只收 b≥1，`b-1` 不可能下溢，两版对**全部输入**行为恒等（非仅可达路径恒等）；「同体克隆语义分歧」判读必须穷举输入域证恒等/分歧，不能只看算子形态（saturating vs 裸减）。修正后单点化零行为差，原「机械合并改角落行为」结论作废。
- 反链接 VS15 工具族单源化落位：break_links/fg_shadow/link_break_spans 收编 ui/text.rs（共享文本工具既有归属，detail/val_popup 本就指向 text），popups.rs 退役为纯弹窗面板渲染、multiline.rs:110 改指 super::text::*；link_break_spans 保持 pub(crate)——门面 re-export 要求项自身可见性 ≥ re-export 口径，pub(super) 项 + pub(crate) use 即 E0364（rust.md 门面条款的反向实录）；arch_check 新规则 18 单源守卫（扫描域 = fn 定义行，break_links_deep 逐字符深变体不同算法不在域）。
- arch_check 规则 14 白名单扩展判例（响亮失败机制首次实战）：v1.49/v1.52 视口容量自愈写（draw_list 当帧 rows 夹紧 `app.selected = idxs.len() - 1;` / `app.scroll = max_scroll;`）属「渲染派生钳制回填」同类——当帧 rows 自愈与 tick 层夹紧不可互替（tick 只有上一帧 visible_rows），移出渲染路径即行为等价改写不成立；按精确赋值字面豁免（非字段整体豁免，政策写 `app.scroll = 3;` 探针仍红）；v1.49/v1.52 两轮漏登记由本轮评审抓出，「新增面板渲染钳制写入会响亮失败需显式扩白名单」的设计预期兑现。
- 变异点 >100 四文件不拆维持（app/mod.rs 149/conn.rs 125/text.rs 122/model task.rs 101，密度 0.10-0.30/行带内、无接口收窄收益、拆分属不安全类）——与前两轮 architect 判例一致，hardender --file 分块消费面就绪。

## BT 顺序下载/做种退出规则/显示缩写轮（2026-11-13，specifier）追加
- 显示退役/改判同构三件：①折叠新形态与既有形态并存判据——fold_name_dots（三点 ASCII）只替换任务行 1 调用点，既有 truncate（单字符 …）保留给详情/对话框等面（双形态并存是有意设计、不是漏改）；②seeders/peers 括号段 = Option 字段 + None 省略臂（qBt total==-1 同款），fixture 连接值/tracker 值分离构造；③做种臂与下载臂同构改签（SR）+ 做种独有项退役（剩余做种）——同构字段改签随字段走、独有项退役单臂处理，混做即把 SR 误用到 HTTP 行。
- demo fixture 调整登记：v[2].seed_left 0→1800.0（做种演示稳定态，见 testing 条目）；verify_v153.py 为本轮新增 PTY 脚本（A 折叠/B 下载臂/C 做种臂/D 复选项/E 帮助五段 29 项）。
## v1.53/v1.54 产品实现轮（2026-11-13，coder）追加
- PieceOrderCache 顺序臂落点 = 缓存内 `sequential` 标志（rebuild 分支：索引升序 vs rarest+jitter），切换 = 标志翻转 + `dirty = true`（avail 为事件流累计不得清空重建）；partial-first 与 refill 的 st_has 过滤不动（在飞机制不变），领用顺序语义只由 rebuild 承载。
- tracker 报告值与连接值分离：x2/y2 走 `BtPeers`（`Option<usize>` 承载「tracker 未知」态）、x1/y1 走 `BtConns` 连接快照计数（seeder 标志过滤 + 总数），渲染层括号段按 Option 逐侧省略——两数据源两个事件通道，混用会把「本轮未应答」渲染成「0(0)」。
- [bt.seed_exit_rule] 生效臂的「倒计时失效」用 `seed_left = f64::INFINITY` 承载（INFINITY − dt 恒 ∞，既有 tick 递减路径零分支复用），退出判定独立分臂且共用 finish_seeding 收尾单点；seed_elapsed 仅 Seeding 态累加 + 注册表 serde default 续走，on_bt_done 里按「rule 含 seed_duration_m」清零（D79⑦）。
- `share_ratio_value` 数值口径上移 model::Task（qBt realRatio 1% 兜底/∞/0.00 单源），UI 格式化与退出规则判定共用——两处各写一份比率公式是 DRY 反例。
- 结构体扩展全仓同步面：BtTaskData/BtSpec/BtTaskCmd/Cmd::ReconfigureBt/Dialog 五链加字段，字面量散布 src/tests/gen（剥头副本）三处——批量括号匹配补丁会误伤 `impl T {`/`-> T {`/`..Default::default()`（base struct 后不得补逗号），收尾必 cargo fmt + cargo check 全目标对账；gen/ 剥头副本按 test 的剥头规则重新生成而非手补。
- ezr-demo `field_rects[trackers_focus] = trackers_rect` 覆盖复选行 rect 是潜伏 bug（trackers 焦点与复选焦点同值），产品端照抄即复刻；焦点环扩展的 mapping 要按新表重推（产品复选 7/5、trackers 8/6、按钮 9-11/7-8），不抄 demo 局部变量名。
- help 内容行数锚点 = 80→82（SR/LT 两 entries），End 钳制断言与中间帧滚动锚随行数联动——加帮助条目要同步 grep help.rs 内所有行数硬断言。

## FR-02-37 v1.3 产品实现轮（2026-11-14，coder）追加
- BtConns 事件臂 = x1/y1/availability 三连接值唯一注入点：FR-02-37 v1.3 入口减裁决落此（y1 = seeder==false 计数直存，与 demo Task.peers 字段语义对齐），显示层 sp_txt 直读零改动；显示减备选（观测等价）退役。字段语义变更先普查消费面再动手：t.peers 无其他计算消费、产品 Trackers 弹窗无连接值 fallback、tick.rs 退出规则仅夹具用值——入口减零波及即证。

## FR-02-37 v1.3 收敛轮（2026-11-14，cleaner）追加
- scrollbar hit/render 保持行为拆分先例：轴投影（along_vertical/along_horizontal）+ 边判定（edge_hit）+ 轨判定（track_hit）三辅助各 comp≤5，hit 主函数 comp 17→6；render 的逐格判定抽 edge_glyph/track_glyph（track_glyph 返回空格而非 None，主循环 edge.or_else(track) 免分支链）+ min_span_ok/glyph_set/paint 单点化，comp 23→6——「垂直/水平双形态」类渲染函数的拆分模板 = 先抽轴选择器再抽格判定，行为由既有 TestBackend 断言 + 新增 pressed 样式/oob 静默用例双重锁定。
- field_window 死臂证明模板：L175 `budget.max(1)` 钳制 + 未聚焦 anchor=len 不变式 ⇒ window_for hi≡len（right_cut 恒假）且 lo=0 ⟺ total≤b≤budget<total 矛盾（left_cut 恒真）——未聚焦 pre/post 两个 else-if 中间臂可证死码删除；「钳制在入口」是死臂证明的关键前提，跳过入口钳制单看分支会得出「budget=0 可达」的假阳性结论（本轮实测先错后证）。
- wrap_segments i==start 臂触发构造：断点路径（brk push + 空格跳过）退出时 i=j=start 且 acc=0，下一字符 cwid>width 才落单字 push——`wrap_segments("a  中", 2)` 一个用例同时覆盖断点 push/空格跳过/单字 push 三臂；「中文中」连排超宽实际走 fallthrough push 链（i 恒 = start+1），不触发 i==start，凭直觉拼用例必落空。
- 测夹具单点化两例：supervisor throttle_free/throttle_global_dl 双构造体 → test_shared_with_dl_rate(rate) 参数化单点（差异面=dl 速率一参）；fake_udp_tracker 与 report_engine_port 变体 → fake_udp_tracker_serve(sock, seeder_port, Option<tx>) 公共 serve 循环，变体差异=回报通道 Option 注入——「同族夹具变体」的 DRY 手法 = 把差异面收敛为一个参数/Option，两个包装函数退化为三行委托。

## FR-02-37 v1.3 架构评审轮（2026-11-14，architect）追加
- 根级交互原语的放置裁决：scrollbar/multiline/textfield 位于 crate 根（非 ui/）是正确的架构位置——scrollbar::Bar 被 app（hit 命中测试/拖拽策略）与 ui（render 渲染）双消费，移入 ui/ 即制造 app→ui 导入（规则 13 反向违规）；multiline（MultiLineBuf）/textfield（TextInput）零 IO 纯状态机、被 app 层字段直接持有，根级 = 「app/ui 之间的共享交互原语层」。判别法：看消费者的层归属而非组件的"看起来像 UI"——被策略层消费的组件不属展示层目录。
- mktorrent bencode 跨 bin 重复维持登记的取证法：src/bt/bencode.rs 首行 `use super::BtError`（依赖 bt/mod.rs 门面类型）⇒ 非自包含，`#[path]` 硬包含进 ezr-mktorrent crate 编译必失败；bin-only 结构下消除重复只有 lib 化一途（构建图级变更，全部产物搬 lib + bin 变薄壳）。裁决赛：构建工具 bin（非变异热点、hardender 未登记负担）的 232-token 克隆对收益不抵风险，维持登记移交 hardender 按需裁决——裁决前先读被克隆源的首行 use，判断「硬包含」是否存在，别凭"共享即可"直觉开工。

## ezr-demo trackers 焦点模型 char/key 路由错位（2026-11-16，coder demo 专项轮）追加
- **现象**：ezr-demo 修改 BT 对话框中，点击 trackers 多行输入框后键入字符能进入 trackers 缓冲，但 End/Home/Enter（裸）/Alt+Enter 换行均不触发 trackers 专属键处理（to_last/to_first/newline/确认），Enter 反而切「按顺序下载」勾选或无反应。
- **处置**：verify 脚本不经「追加 wss 新行」而是「清空 + 单行 wss + Tab×2 至确定 + Enter」触发拒绝（见 testing.md 同轮条目）。
- **根因**：`modify_bt_dialog_char`（src/app/dialogs.rs）在 `focus == 5` 路由 trackers 字符（`bt_trackers_char`），但 `Dialog::trackers_focus()` 返回 `Some(6)`（src/app/dialog.rs）——`trackers_focused` 键层判定（`trackers_focus() == Some(d.focus)`）与 char 层路由用不同 focus 编号。点击 trackers（field_rects[6] = trackers rect）设 focus=6 → `trackers_focused` 为真但 char 不入 trackers（focus 6 在 modify_bt_dialog_char 无 trackers 分支）；反之 Tab 落 focus=5 时 char 入 trackers 但键层 `trackers_focused` 为假。两条路径永不同时为真——「键路由层与 char 路由层 focus 编号错位」是同名分发表双消费的隐蔽死锁，抄写/重构对话框焦点表时 char 表与 key 表必须同源同编号，配静态契约单测锁死（engineering.md「同名规则路由表与守卫臂必须同步」通则的用例内实例）。

## ezr-demo trackers 焦点模型错位修复（2026-11-16e，coder 续轮）追加
- **补记（已修）**：上一轮登记的 char/key 路由 focus 编号错位本轮已修——`add_bt_dialog_char` trackers 路由 `focus==7`→`focus==8`、`modify_bt_dialog_char` `focus==5`→`focus==6`（src/app/dialogs.rs）；`text_backspace` trackers 分支 `(AddBt,7)|(ModifyBt,5)`→`(AddBt,8)|(ModifyBt,6)`（src/app/dialog.rs）。至此 char/backspace/key(方向键/Enter/换行/Home/End/Delete)/paste(on_paste) 四张分发表全部统一用 `trackers_focus()` 返回值（AddBt=8/ModifyBt=6），与 ezr 产品正本口径一致。verify T3 测法随之从「鼠标点击坐标 + Tab×2」（依赖 sequential 区与 trackers 区的命中重叠、脆弱）改为「Tab×6 键盘导航至 trackers + End+退格清空 + Tab×1 至确定」（不依赖鼠标坐标、焦点修复后 End/Home/退格/char 全部正确响应 trackers）。
- **修复取证要点**：错位面排查必须四表全核（char / backspace / paste / key），不能只改 char 表漏 backspace 表——`text_backspace` 也硬编码了 trackers 编号（与 char 表同源错位），paste 表走 `on_paste` 单独路径已用 `trackers_focus()` 判定（无需改）。ezr 产品的 `modify_bt_dialog_char`（focus==6）/`add_bt_dialog_char`（focus==8）/`text_backspace`（(ModifyBt,6)/(AddBt,8)）是四表对齐的正面先例，demo 抄 MultiLineBuf 组件时只抄了组件没对齐三张分发表的编号——「组件抄写」与「分发表接线」是两个独立动作，后者必须逐表核对焦点编号。

## ezr-demo trackers 焦点模型错位根因更正（2026-11-16f，coder 三轮）追加
- **根因更正**：上轮登记「char/backspace 两表编号错位」只对了一半——真正的根因是 **UI 渲染层 L623 局部变量 `trackers_focus` 与 `Dialog::trackers_focus()` 函数返回值不一致**：`let trackers_focus = if is_add { 7usize } else { 5usize };`（src/ui/dialogs.rs L623）vs `Dialog::trackers_focus()` 返回 `if AddBt {8} else {6}`（src/app/dialog.rs L114）。UI 变量用 7/5，Dialog 函数用 8/6。`field_rects[trackers_focus]`（L958）用 UI 变量 5（ModifyBt）= trackers rect 覆盖了 sequential rect（field_rects[5] 先被 L920 赋 sequential，再被 L958 覆盖成 trackers），field_rects[6] 恒 None。→ `dlg_field_rects` 里 trackers rect 带 idx=5 → 鼠标点击 trackers 落 focus=5 → 但 Dialog 函数返回 6 → key 路由 `trackers_focus()==Some(focus)` 判 focus=6 才 trackers_focused → focus=5 时 key 事件不响应 trackers。
- **完整修复面（四点对齐）**：① L623 UI 变量 `7/5`→`8/6`（对齐 Dialog 函数，让 field_rects[8/6]=trackers rect、field_rects[7/5]=sequential 不被覆盖）② `add_bt_dialog_char` `focus==7`→`8`（上轮已改）③ `modify_bt_dialog_char` `focus==5`→`6`（上轮已改）④ `text_backspace` `(AddBt,7)|(ModifyBt,5)`→`(8)|(6)`（上轮已改）。key/paste 两表本就用 Dialog 函数判定（无需改）。修后鼠标点击 trackers → 落 focus=8/6 → char/backspace/key/paste 四表全命中 → 输入/退格/End/Home/换行全响应。
- **排查教训**：上轮只核了 char/backspace/key/paste 四张分发表，漏了 UI 渲染层 field_rects 赋值用的局部变量 `trackers_focus`（第五处错位点）。「焦点编号错位」类 bug 排查必须覆盖**所有用到该编号的点**——分发表（char/backspace/key/paste）+ UI 渲染层（field_rects 索引 + trackers_focused 判定）+ 数据层（Dialog 函数）。用调试输出 dump `dlg_field_rects` 的实际 (Rect, idx) 配对是定位「rect 带错 idx」的直接手段（本轮实测发现 trackers rect 带 idx=5 而非 6，才锁定 L623 变量错位）。verify T3 测法从「鼠标点击坐标」改为「Tab×6 键盘导航」绕开了这个布局 bug（Tab 不经 field_rects hit，直接 focus_field(6)），但鼠标点击路径的 bug 必须修 L623 才能真正解决。
- **verify T3 测法保留 Tab 键盘导航**：即使 L623 修后鼠标点击能正确落 trackers，T3 仍用 Tab×6 键盘导航（不依赖鼠标坐标、不受布局漂移影响、更健壮）；PTY 下 Alt+Enter 换行键不可达问题仍在（crossterm escape 解析时序），故 T3 仍用「清空+单行 wss」绕开换行。
- tracker URL 合法性三层分界（规格表述「入池」必须指明层）：config 来源 = config 解析层逐条 fail-fast（trackers_val，非法/重复项拒绝启动）；announce-list/手输来源 = 引擎建池 filter_map(TrackerUrl::parse) 静默丢弃（不 announce、不参与 peers 获取）；显示/持久化层 = 任务 tracker 列表原始字符串照常入列（T 弹窗显示、修改面板预填、随任务持久化），引擎无回报的行状态 = 待 announce——udp 无端口即此类（scheme 白名单放行、config 拒启、引擎弃、显示行在）。规格/QA 写 tracker 行为时按此三层归属措辞，避免把「T 弹窗显示行」误判为「引擎可 announce」。

## mktorrent bencode 合规修订轮（2026-11-18，hardender，操作者授权越界）追加
- **mktorrent bencode 跨 bin 重复的合规解（方案 A，结清 2026-11-14 登记）**：bencode.rs 自包含化（decode 族返回模块局部 `BencodeError`，消息串逐条保留；移除 `use super::BtError`）→ 工具 bin `#[path = "../bt/bencode.rs"]` 硬包含，内嵌 47 行克隆退役——232-token CPD 克隆按构造消失（`pub enum BValue`/`fn encode_into` 唯一定义点 rg 实证），构建图零变更（不 lib 化，三 bin 形态不变）。
- **「自包含」判据实操化**：看文件的 `use` 是否触达模块树外类型（`super::` 门面、`crate::` 其他模块）——首行 `use super::BtError` 是当年硬包含失败的唯一根因，encode 半区本来就只用 std。门面错误类型的解耦正解 = **模块局部错误类型 + From 升格**（消息串保留 = Display 字节级不变），不是把门面类型下放进共享文件。
- **`#[path]` 共享的三个同步义务**：①测试局部门面桩（`tests/hardening/bt.rs`）与产品门面同步 From 映射——桩是产品门面的镜像，产品加 From 桩不加则内联 tracker 的 `?` 编译失败（本轮实测 E0277 于 hardening_g_slots 目标）；②包含点姿态对齐：被含文件按 ezr crate 姿态（pedantic/nursery 允许）编写，窄姿态 crate 包含须模块作用域 `#[allow(clippy::pedantic, clippy::nursery)]` 对齐（12 条警告全部收敛于包含视角，豁免不外溢）；③行号登记类账目（trackpool.rs:644 等）不受影响的前提 = 改动文件与登记文件不同源。

## 架构评审轮（2026-11-22，architect）追加
- **model↔bt 模块环销项与「校验词表归属 model」判据**：model/config.rs 曾反向 `crate::bt::tracker::TrackerUrl::parse` / `crate::bt::webrtc::PeerTransport::parse` 做 config 键校验，而 bt/mod.rs、bt/pieces.rs、bt/peer.rs 正向依赖 model——产品级模块环（Rust 编译器不报，只靠评审发现）。判据：config 语法校验（FR-02-21/34）需要的类型是**纯数据 + parse 的语法词表**（无 IO、无框架类型）时，词表归属最内层 model（model/bt.rs），bt 反向消费——依赖箭头只允许 bt→model 单向。正解是**移动类型定义**（签名/可见性不变、字节级搬家），不是在 config 里复制语法（单源破坏）也不是让 model 依赖 bt（环保持）。迁移后 arch_check 规则 1 扫描域扩至 `crate::bt`（原判例 app/ui/engine 未含 bt，属规则域滞后于分层现状——扩域阳性对照实测插探针红/移除绿）。
- **`pub(crate)` 模型根辅助函数被 `#[path]` 手搭树引用的解法 = 提取 persist.rs + 根模块 re-export**：bt.rs/registry.rs/sidecar.rs 以 `super::save_json_atomic` / `super::remove_missing_ok` 引用模型根函数，硬搭树（tests/hardening/model/mod.rs）包含 bt.rs 后 `super::` 解析到树根而缺函数（E0425）。正解：两函数原样提取 `src/model/persist.rs`（pub(crate) 保持），model 根 `mod persist;` + `pub(crate) use persist::{…};`——re-export 在根命名空间重建同名，`super::` 调用点零改动；手搭树 `#[path] pub mod persist;` + `pub(crate) use` 同形补齐。
- **双载体计数传导的第二形态「文件自带测试模块随包含进树」**：src/model/bt.rs 自带 12 个测试（BtTaskData 持久化族），被 tests/hardening 树包含后 hardening 目标 247→259（+12），g_* 目标（全树包含、早已计这 12 个）逐个恒等——对账公式：差值 = 新被包含文件的自带测试数，不是回归。#[path] 树新增包含文件前先查其 `#[cfg(test)] mod tests` 计数。
- **迁入定义必须放在既有 `#[cfg(test)] mod tests` 之前（clippy items_after_test_module）**：文件尾追加定义会落在文件中部 tests 模块之后，clippy --all-targets 按 13 个编译视角各报一条（bin test + 每 #path 树）。条目顺序是结构约束不是风格偏好——迁移类改动收尾必跑 clippy 全目标而非仅 build。
- **命名代理引用消失（删除/改名）的规格三层约束（20261124 bug 修复轮）**：①引用失效的修复锚 = 引用落库转直连（Task.proxy 改写 Direct + 注册表持久化），仅运行期 missing 兜底（悬挂引用）会被两个既有形态击穿——修改对话框打开时 open_modify 把不在池中的任务代理重新注入下拉选项（dialogs.rs 注入臂）呈现旧名，且重加同名代理会让悬挂引用静默复挂——「自动变成直连」必须落库才完整（重启不复活旧名）；②规格必须显式双对话框覆盖（添加 + 修改）的下拉选项重建与预填回退：只写添加对话框时修改对话框的重建/回退会漏实现（本轮操作者 bug 即此缺口）；③改名 = 旧名消失 + 新名入池两个独立事件：任务引用按名字标识不自动迁移到新名（操作者钦定转直连），新名按普通条目入池无专属 toast。
- **合成确认闸门 B 答复（含 D 值改判）的落实 = 六层同版本号同步修订面（20261124 闸门落实轮）**：操作者闸门答复（A/B/C + 具体改判条目）不是只改 D 表一行——被改判口径在规格树内有六个消费点，漏任何一层即规格-规格/QA 自相矛盾：①mission 头注版本行（新版本号 + 改判总述）；②phase 头注新修订注记（退役声明以新注记承载，历史注记原文不改写——先例：v1.54「沿用 missing 语义」在 v1.55 注记退役后原文保留、v1.55 ④ M 段在 v1.56 注记退役后原文保留）；③FR 条款行内句替换（退役口径处写「vN 退役 + 依据」行内注记）；④D 表行原位改判（行首状态声明更新「已改判结案/追认保持」、依据列补操作者答复轮次；不删行不换行号）；⑤feature 场景断言与场景名（场景名含被退役语义字样时随改判改名——如 12-reload-config-06 去「汇总提示」；序号恒不重排）；⑥QA 判据 + 通过准则（toast 文案逐字清单与可选段触发条件两处同步）。同轮验证：APS parser/dry-checker 复跑 + rg 残留核验（被退役文案字样仅允许存于历史注记原文与退役声明两形态）。
- **统一口径改判的第七同步面 = 仓内演示实现镜像引用面（20261124 reload-toast-unify 轮）**：six-pack 六层同步修订面（见闸门落实轮条目）之外，凡钦定文案/交互口径改判还须扫 ezr-demo 的四处镜像形态——①源码演示键（keys.rs set_toast 字面量）②守卫测试断言（ui/mod.rs assert_eq 消息与期望值）③docs 设计规范现行行为表（§4.2.4/§6.6/§7 三表，历史补记块原文保留、新增同步补记块声明）④README 变更记录（条目升号新增、旧条目历史原文保留）；bin/ 预编译二进制不属 git 树无需重建，验证走 cargo test 全套（61P/0F）；操作者指令「未涉 demo」≠ demo 免同步——指令改判 D81② 主干文案时 demo 镜像文案随之失效，specifier 会话按显式指令直接落地沿 v1.47–v1.56 九轮先例。

## Ctrl+R 配置热加载实现轮（2026-11-24，coder）追加
- **运行端点不变式免新增状态**：交接建议的 Task.running_proxy 端点记录被裁掉——运行中任务的端点恒等于 `cfg.resolve_proxy(task.proxy)`，因为 start（tick_grant_and_start / send_retry_start / start_bt_from_slot）、修改确认（dlg_confirm_modify / BT 同构）、reload 重配全部走「当时 cfg + 当时 task.proxy」解析，每次 reload 后逐运行任务 re-resolve 并把有变化者重配，不变式自恢复。判定「运行端点」不需要任何记录状态，reload 比较臂直接 old_cfg.resolve(old_choice) vs new_cfg.resolve(new_choice)。加记录字段反而引入第三处必须同步的真相源（不变形即漂移）。
- **ApplyGlobals 单命令原子下发**：全局限速（set_rate × 2）与 C 类桶参数（set_throttle_params）合一个 Cmd——避免两命令间隙内 Start 读到新 rate 旧 burst 的半新半旧窗；burst 是 f64，AtomicU64 存 `to_bits()`/`from_bits()`，运行中任务的桶实例（with_params 烘焙）不被触及，新启动任务经 shared getter 读原子——C 类「新任务生效运行中不动」无需 RwLock。
- **下拉重建的捕获-重建-重映射三步序**：浮层打开时热加载重建 proxy_options/proxy_labels，正确序 = ①先从旧 options 按 dialog.proxy_sel 取出 ProxyChoice ②重建 options ③按 choice 在新池重找下标、缺失回退 0（直连）。直接保留旧下标会在池长度变化时错位指向别的条目。
- **CLI --max-speed 覆盖的单一权威登记点**：main.rs 从「App::new 前改 cfg」迁到「App::new 后 set_cli_max_speed_override(ms)」（登记 + 立即应用一体）——热加载重应用只读 App.cli_max_speed_override 一个来源；留在 cfg 预改形态会让热加载无法区分「文件值」与「CLI 覆盖值」。
- **Ctrl+R 全局可达的实现锚 = CONTROL 分支位置**：on_key 顶部 CONTROL 分支先于全部浮层模态分派（与 Ctrl+C 同级），浮层零感知 = 「浮层不因热加载关闭」语义免费获得；帮助/错误/值弹窗/关于/命令窗口等模态无需各自接入。
- **reload 臂序**：config_path() None → toast「无配置文件」；try_load Err → toast `⚠ 配置热加载失败：<明细>`（\n→；单行化）且 cfg 原样（原子性来自 try_load 全有或全无）；Ok（含文件缺失臂 = default 整体热加载，不重生成模板）→ apply_reloaded：CLI 覆盖重应用 → max_slots 同步 → 引用消失 diff（旧池有新池无）落库转直连 + save_registry → 运行任务（Downloading|Seeding）端点比较发 Reconfigure/ReconfigureBt（files/限速/sequential 原值仅换端点）→ ApplyGlobals → 固定文案 toast（v1.57 无任何可选段，成功反馈单点常量）。

## 进度条行尾恒空 bug 修复轮（2026-11-24，coder）追加
- **行尾追加文本与行宽预算不符 = 定宽溢出残字缺陷（20261124 bug 轮）**：进度条行预算 = 2 前导 + bar(width−4)，校验中/后期处理中在其后再追加「  <提示文字>」使行总宽 = width−2+提示宽——渲染层裁切恰好露出提示前 2 列（SHA-512 → `SH`、MD5 → `MD`、后期处理中 → `后期`），形成「进度条末尾出现残字」的观测缺陷。凡「行尾追加提示」类设计必须先核算行宽预算：预算未给提示留位时追加即溢出，溢出量 = 提示宽 − 剩余列数，恰好露 2 列的形态极易被误判为「渲染错位」而非预算错误。
- **「进度条行尾恒空」改判的连带退役面**：操作者钦定行尾无内容后，提示臂退役的连带面必须全链清干净——①progress_row spinner 参数与尾臂 match；②task_lines spinner 参数（上游 render_task/draw_list 调用点同步）；③App::spinner() + SPINNER 常量（唯一消费点消失后 dead_code 必炸 clippy）；④变异测试（hardening_g_appcore spinner_cycles_braille_table）随代码退役——变异测试守卫的是已删除实现，保留即编译失败；⑤demo docs 设计规范既有行为描述行（§4.4 动画条目、§5.2 行 2）同步改判而非删除（退役声明在位，历史可溯）。anim/frame 参数保留（走马灯仍消费），只裁 spinner 面。
- **状态可观测性不依赖行尾提示**：校验中/后期处理中状态的可观测性由行 1 `[状态]` 徽标承载（state_color 同源），行尾提示本就冗余——退役零信息损失；活动动画仅保留下载中走马灯（进度不可知态的传输中语义）。

## architect 边界收口轮（2026-11-24）追加
- **#[path] 挂载套件对模块目录化天然免疫，但 pub(super) 可见性语义随文件位置改变**：keys.rs 目录化为 keys/{mod,overlays,conns} 后 13 个 #[path] 套件零副本同步（mod 声明按挂载文件的真实目录解析子模块）；但 clear_conn_stats/clear_bt_conn_stats 随统计段迁入 src/app/stats.rs 后，pub(super) 语义从「app/mod.rs 内 = crate 根可见」收窄为「stats.rs 内 = app 模块内可见」，tests/hardening_engine_backfill.rs 直呼即 E0624。迁移判据：移动 pub(super) 项前先 grep tests/ 直呼点；存在跨根消费时改 pub(crate)——bin 内 app 恰居 crate 根，pub(super) ≡ pub(crate)，套件内 pub(crate) 恢复原可见面（1019P 复绿实证）。同类陷阱面：所有自 app/mod.rs 迁出的 pub(super) 项（restore.rs 的 restore 同款已升 pub(super)→留在 app 子树内则无需再宽）。
- **app 层交互胶水的职责分片实测口径（keys/mod 双 >100 变异点收口）**：以 mutants --list 按行号区间分桶取逐段精确点数再设计切面，拆分对账 = 各新文件点数之和 ≈ 原文件点数（keys 155 → 87+46+27；mod 147 → 68+59+20；全仓 6301→6306 的 +5 来自守卫链委托化的形态变化）；on_key 浮层 match 体委托为 on_*_key 子分派器与既有 on_cmd/on_err/on_dialog 家族对齐，守卫链保持字面在位（分发顺序单点可见，不做 handled-flag 改形）。

**phase-05 规格轮（2026-11-25，specifier）**：引擎默认切换轮的规格 **mode-aware 钉定模式**——
①旧行为断言不删不改语义，Given 显式钉定回退开关（config scheduler = "blocks"）保稳定序号与
既有变异清单/runner 行集锚；②新行为独立新 feature 承载（13-http-turbo，15+2 场景）；
③AC-1 类「默认配置端到端」用例必须跟随默认改判——默认值变更的必然连带面全链同步（默认并发
4→8：add-task 对话框回退断言/CLI 边界 65→129/PC-03 默认口径；块模型默认：download-engine
分块行断言钉 blocks；模板键 40→42；退避触发面：retry-backoff-02 fixture 口径）；④调度模式
B 类快照（任务启动烘焙、sidecar 格式即引擎 D89）使 mode 断言可跨热加载稳定。

## 动态分段调度器（2026-11-25，coder phase-05）追加
- planner 不变量三件套的测试化口径：段区间互不重叠 + cursor≤reserved≤end + pre_committed+retired+Σ段长=文件大小（resume 场景的已提交字节必须计入 pre_committed，否则覆盖不变量误报）；proptest 用公平轮转仿真（assign→claim→commit→absorb/release）验证收敛到文件大小，仿真用 MIN_PREEMPT 冻结时钟——preempt_after=ZERO 会让仿真退化成抢段乒乓（真实时钟下首字节延迟>抢占窗才触发，仿真无时钟推进）。
- 动态引擎的 primed 对齐守卫不可省略：worker #1 的首个 assign 与其他 worker 的切分竞争，可能偷到切分段（from≠primed_start），此时必须弃用裸 GET primed 响应改走自己的开区间请求——否则响应体（从 0 起）按段起点（≠0）写入即成 128 KiB 错位内容（实证：diffs=131072 first=131072，got=[0,1,2…] want=[50,51,…]）。
- 完成判定的落盘口径必须区分三种场景：新任务=writer.global_flushed_prefix()≥total；续传=sidecar 基线(downloaded)+本轮 total_flushed==total（writer 前缀只追踪本运行句柄的写入，续传的头部区间不在其中）；降级救援=重下覆盖后前缀再次覆盖全文件——并集守卫 flushed_complete = prefix≥total ‖ base+flushed==total，两种口径各自在可达场景下可靠。
- 抢占活锁的根因与修法：preempt_after 用 HEAD 延迟测量（微秒级→20ms 地板）而 worker 首字节延迟更高时，四 worker 互相偷段永不收工（claim LOST→re-steal 循环）——TTFB 按定义测到首字节：supervisor 预读 probe 首个 chunk 计入 TTFB 并随 primed 传给 worker #1，preempt_after=2×首字节延迟后窗口自洽。
- 共享重试计数按块不按 worker：块经 requeue 被不同 worker 接力续传时，per-worker 计数各自从零起算，几何减半的半截传输永不触发升级上限——用 Arc<Mutex<HashMap<块号,次数>>> 计数、块完成时清除。
- 测试 mock 的并发语义是动态引擎测试的前置：串行 accept 的 mock（读请求+慢速流式全在 accept 线程）会把开区间请求的整个尾部流完才 accept 下一个连接，表象是「请求头 250ms 才到」诱发抢占活锁假象——每连接一线程后 e2e 恢复真实时序；noclen 语义应同时抑制 Content-Length 与 Content-Range（206 带 Content-Range 时总长可推导，缺 CL 判据不再成立）。

## pieces 窗口投影口径（2026-11-26，coder 追加轮）追加
- 事件层数据源缺失型 bug 的定位法：渲染与消费端全绿（pieces.rs/draw 逻辑、evt.rs Progress 落地、Blocks done_indices 均未改动）时，优先核对**新路径是否还在发旧占位数据**——动态调度器 Progress 恒发 chunk_done:0/done_blocks:[]/partial_blocks:[]，而 UI 的 pieces() 采取 done_blocks 非空即忽略 chunk_done 前缀的权威口径，两相叠加 = 已下载块永不点亮（只剩 🟦 在途与 ⬜ 未下载）。教训：新增引擎路径接 UI 事件时，事件载荷的每个字段都要有真实数据源，占位空集合等于关闭该 UI 功能。
- 字节区间→块网格投影口径（model::chunk::project_ranges）：动态模式无逐块台账（planner 只存字节段），UI 分块窗口的 Done/Partial 由「已落盘区间 ∪ 续传区间」投影得出——整块覆盖→Done、部分覆盖→Partial、零覆盖不入集合（Empty）；区间先 merge_byte_ranges 求并（重叠区间按和计会虚增覆盖，1/2+1/2 误判整块），块边界覆盖用 block_range 尾块吸收口径。投影 piece 必须取 spec.block_size（= Task.block_size = UI chunk_total 同源），双口径分叉会把 Done 块投到错误索引或整体滤空（idx ≥ y 全被 filter 掉时恰好呈现「只有蓝和白」的本轮 bug 形态）。
- 绿色 = 已提交（committed ∪ flushed），不再取纯落盘（2026-11-26 黄块轮修订，旧口径「绿=flushed、滞后 ≤256 KiB 可接受」作废）：投影数据源 = resume_ranges ∪ writer.flushed_ranges() ∪ planner.committed_ranges()（各段 [start, cursor)，与列表 downloaded 聚合游标同源）——worker 移出块瞬间 cursor 已越过块界，纯 flushed 投影会把已收满的块误判部分覆盖（🟨）；received-but-uncommitted 的在途内存（claim 后 commit 前，≤一个 chunk）仍由连接行 🟦 表达。刷盘滞后非小量：absorb 只在 step/finish 回收（chunk 步进驱动），停包期间滞留队列与在途作业不回收，滞后可达 HOLD_MAX/n_workers。
- 续传场景的投影基数：download_dynamic 循环前捕获 resume_ranges = sidecar.resume_segments()（已收区间），与 writer.flushed_ranges()（仅本会话落盘）并集后投影——writer 前缀账只追踪本运行句柄，漏掉 resume 基数会让续传任务的已收块在首轮 tick 全部回白。
- 对称面：restore.rs 的动态 sidecar 还原同样走 project_ranges（sidecar 只有字节段无逐块台账），暂停/重启后的分块窗口显示才不回白；恢复口径 chunk_done = 投影 Done 数（max 合并，防回退）。
- sidecar 快照与投影必须同源（20261126 蓝块轮根因）：dynamic_sidecar_snapshot 曾从 planner.sidecar_segments() 取活跃段再截 flushed extent——gc 会把完全落盘段退役（retired 只进 completed_bytes，不留在 segs），快照随之丢失退役区间 → 暂停 sidecar 缺已下载字节区间 → 续传时 gaps_of 把这些区间重开为缺口（worker 重下，lease 画蓝"正在下载"）且 Progress 投影缺这些块（绿→白/蓝），即「暂停→继续后已下载块变蓝」的用户可见形态。修复口径：快照 = merge_byte_ranges(resume_ranges ∪ writer.flushed_ranges())，与 pieces 投影共用同一区间源（writer.rs flushed_ranges 注释声明的"投影与快照共用"口径），planner 不再参与快照。判定线索：暂停瞬间 downloaded 正确（writer 真值）而续传后 downloaded 回退/done 块回退 = 快照源与投影源分叉；pause 路径 writer.finish() 后 flushed = pushed 全量真值，故快照与 PausedDone.downloaded 恒等可直接作 e2e 断言。

## 下载中投影必须覆盖已提交区间：蓝块移走瞬间原块即 🟩（2026-11-26，coder 黄块轮）
- **现象**：HTTP 下载中 pieces 窗口，蓝色“正在下载”块移入下一块后，原蓝块显示 🟨
  （部分下载）而非 🟩（已下载）；列表百分比与网格绿块数不同步。
- **处置**：Progress tick 投影由「resume ∪ flushed」扩为「resume ∪ flushed ∪
  planner.committed_ranges()」（动态.rs 单点）；已完成判定、暂停/失败终态投影
  （sidecar 权威）不变。
- **根因**：绿块投影只用落盘区间，而落盘回收由 chunk 步进驱动——absorb 只在
  step（每 chunk）与 finish 执行，服务器停发期间滞留队列与在途写作业不回收；
  停包窗口（如真实网络的突发-间隙形态）内 flushed 滞后 committed 可达
  HOLD_MAX/n_workers（远超旧口径设想的 256 KiB batch）。worker 的段耗尽→absorb
  下一段在同一同步段完成，连接行 🟦 即刻前移，而 committed 已覆盖原段全部字节，
  flushed 未及——投影判部分覆盖即用户所见 🟨。判定线索：列表 downloaded（聚合
  游标）已满块而网格黄/白 = 提交与刷盘两口径分叉，显示层必须跟提交口径对齐。
- **测试技法**：结构化复现刷盘滞后用 burst 服务器（快发 N 字节→停顿 pause_ms）：
  停包期客户端无 chunk 步进、无 absorb，tick 必然采到滞后帧——匀速限速服务器
  （absorb 跟得上）反而不易复现。不变式口径（conc=1 时 downloaded=已提交前缀）：
  downloaded 覆盖的整块必须当场 ∈ done_blocks 且 ∉ partial_blocks。

## HTTP 动态长租约的蓝块口径：🟦 画在当前写入位置，不是租约起点
- **现象**：HTTP 任务暂停→继续后 pieces 窗口全程无 🟦（在传块显示 🟨），下载中（首段）
  却正常；app 层四态 e2e 全绿而真实 TUI 复现——纯单元/e2e 层不一定能暴露 TUI 投影缺陷。
- **处置**：`piece_states` 的 Active 臂用当前写入位置 `(start+done)/block_size` 定位块；
  Done 臂（租约完成）与非下载态（暂停合成前沿连接）仍用租约起点 `start/block_size`。
- **根因**：dynamic 引擎 `ConnView.start` = 租约起点（单租约跨多 MB、租约内不前进、续传时
  从 gap 非块对齐边界起算），`done` = 租约内累计字节。按起点定块 = 把 🟦 画在「很久以前」
  的块上：首段起点块恰是当前块（短暂正确），起点块落满即被绿压制（🟩 优先守卫）；
  续传起点 = 缺口边界（部分已下载或早已落盘）→ 蓝从头到尾不出现。blocks 引擎租约 =
  单块，两种口径同值，故 blocks 时代从未暴露——**引擎 ConnView 语义（租约起点）与
  UI 语义（当前在传块）天然错位，长租约协议必须显式换算当前写入位置**。

## 终态事件必须落地 sidecar 权威投影，不得沿用最后一次 Progress 的陈旧集合（2026-11-26，coder 续传残留轮）
- **现象**：暂停→续传到 100% 后 pieces 窗口残留 🟨；暂停期间部分块显示成 ⬜（实为部分
  下载）；完成/暂停/失败三终态的块集合各自来源不一（陈旧 Progress、假 Blocks、sidecar）。
- **处置**：三终态统一由 `supervisor::projection_of(sidecar, spec.block_size)` 派生
  （动态 sidecar 走 project_ranges 字节区间投影，blocks sidecar 走逐块权重）——
  PausedDone/Failed 事件新增 done_blocks 字段、DownloadDone 在 app 层收口为全绿
  （chunk_done=总块数、done_blocks=全块、partial 清空；引擎发 Done 前已验
  flushed_complete，全绿即真值）。PausedState.blocks 字段（dynamic 曾传
  Blocks::new(0,1) 假账）已删除，PausedDone 不再读它。
- **根因**：最后一帧 Progress 的投影取自 flushed 区间，而 writer 批量落盘（256 KiB
  batch 合并 ≤4 MB 写作业）使 flushed 滞后 committed 最多数 MB——100% 瞬间
  downloaded=committed=total 但投影仍有未落盘尾块 → Done 后残留 🟨/⬜。终态的字节
  真值只有 sidecar（finish 后 flushed 全量），**终态集合必须从终态权威源重建，任何
  「沿用最后一帧」的捷径都是把瞬态渲染层延迟固化成持久错误**。

## 列表百分比未收满一律地板到 0.1%（2026-11-26，coder 续传残留轮）
- **现象**：HTTP 下载列表显示 100.0% 后仍在继续下载一会才完成。
- **处置**：`task_lines::display_percent`——downloaded < total 时
  `(progress*1000).floor()/10`，收满才显示精确 100.0%。
- **根因**：`{:.1}` 四舍五入使 99.96% 显示为 100.0%（大文件尾差可达 MB 级），显示层
  把「接近完成」伪装成「已完成」；对递进量做百分比渲染时**向上取整即谎报完成**。

## 停止 worker 用 abort 不用 await（2026-11-26，coder 续传残留轮）
- **处置**：`stop_dyn_workers` 改为 `h.abort()`（同步函数）；暂停/完成路径随后
  `writer.finish()` 兜底刷盘。
- **根因**：worker 的 `throttle.acquire().await` 位于 select 臂体内，臂体一旦被选中
  就运行到底，watch 通道的 stop 信号无法打断它——await join handle 会被卡在限速
  acquire 上拖慢暂停/收尾；abort 在 await 点即时取消，且 claim/commit/push 全是同步
  段不会被撕裂，已 push 数据由 finish() 全量落盘，无丢失。

## 切分点必须块对齐：后继租约块中起步会让原块在前沿移过后定格 🟨（2026-11-26，coder 块对齐轮）
- **现象**：HTTP 下载中 pieces 窗口，蓝色"正在下载"块移入下一个"未下载"块后，原块显示
  🟨（部分下载）而非 🟩；并发 ≥2 时必现且可持续数秒。**与黄块轮（投影源三源并集）不同
  根因**：黄块轮修的是刷盘滞后，本轮修的是切分机制本身。
- **处置**：`Planner::cut_point` 三级——①min_split 余量内的可行块边界取距理想切点最近者；
  ②段内有块边界但余量不满足时仍取最近块边界；③段内无块边界且文件为单块
  （chunk_total(total, cut_align) ≤ 1）时保留旧 4096 相对回退。多块文件段内无边界 →
  拒绝切分（尾段单 worker 收尾）。`Planner::new/from_gaps` 新增 cut_align 参数 =
  spec.block_size（= UI 网格同源）；`try_split` 不再有 4096 绝对对齐语义。
- **根因**：旧切分 = claim_end + align_down(spare/2, 4096)，切点几乎必然落在块中间——
  后继租约起点块的头字节 [block_start, cut) 属于前任租约的未完成区域，前任游标未越过
  切点前该块永远部分覆盖；后继蓝块移过该块 → 投影判 🟨 → 用户所见"移走后变黄"。
  切点块对齐后，后继租约的每一块都由其自身完整提交，移过即绿。单块文件保留回退的
  原因：UI 网格仅一格、无块间转换，块中切分无显示危害，但 worker 2 的 Range 探测请求
  （发现服务器忽略 Range → 降级救援 + toast）依赖切分发生——回退移除会让
  `dynamic_range_ignored_rescues_to_single_stream` 假红（实测踩中）。

## 跨段 chunk 必须进 carry 缓冲：absorb 续流 + 丢字节 = 数据错位（2026-11-26，coder 块对齐轮）
- **现象**：潜在缺陷（用户要求排查 block 分割与下载逻辑潜在 bug 时发现）——chunk 跨越
  段边界时 claim 只授予到段尾（n < bytes.len()），剩余字节被静默丢弃；若此刻
  absorb_next 成功（同一条 HTTP 流继续），下一 chunk 会写到错误偏移：丢 L 字节 →
  文件尾部缺失、内容整体错位（quiet corruption，校验和任务必然失败）。
- **处置**：dynamic_worker 每次分配持 `carry: Vec<u8>`；Granted 臂 push 前 n 字节后把
  `data[n..]` 追加进 carry；下次 chunk 先拼接 carry 再 claim。所有放弃流的路径
  （Lost/rotation/Ok(None)/Err/abort）随外层循环重新声明而丢弃 carry——丢弃的字节由
  新 Range 请求从 cursor 重下，永不腐蚀。throttle 只对新鲜字节 acquire（carry 不重复计费）。
- **根因**：claim 的授予上限（seg.end - pos）与 reqwest chunk 的任意边界天然独立；
  "剩余字节会被重下"的假设只在放弃流（重新发请求）时成立，absorb 续流路径打破它。
  复现法：block_size 取 16 KiB 非对齐值（250 KiB）+ 服务器分步发送，切分点必被某
  chunk 跨越；断言最终文件字节全等。

## absorb 不得重置部分提交段：cursor==start 才可吸收（2026-11-26，coder 块对齐轮）
- **处置**：`absorb_next` 增加 `s.cursor == s.start` 守卫；部分提交段（release/抢占退款后
  cursor > start）改走 assign 路径从已提交游标续传（Assignment.from = seg.cursor，自动
  发 `bytes={cursor}-` 请求）。
- **根因**：旧 absorb 无条件 `seg.cursor = seg.start`——吸收部分提交段会重下已提交字节
  （违背"优先续传部分下载"口径）且 committed_ranges 丢失该区间造成投影短暂 🟨/⬜。
  吸收的意义是免重发请求延续整文件流，仅对 cursor==start（真·未动过的段）成立。

## 速度回退修复轮（20261126）追加
- 块对齐切分（bug9 修复）把 HTTP 动态并行度封顶在 UI 网格块数上（cut_align = spec.block_size）：
  块数 < 并发的文件（如 2 MiB / 1 MiB 网格 / 并发 8）最多 2 连接 ≈ 800 KiB/s，回退前 4096 对齐
  切分可达 8 连接 ≈ 3 MiB/s——「租约起点块对齐」与「并行度」在块数不足时物理互斥，唯一同时
  满足两者的解 = 收细网格使块数 ≥ 并发（refine_http_grid：块数已足原样返回；不足收细到
  ≤ total/并发 的最大 256 KiB 倍数，下限 MIN_HTTP_BLOCK_SIZE；幂等，回粗不发生）。
- refine_http_grid 四处同源接线缺一即显示/投影错位：引擎 cut_align、引擎 Progress 投影、
  supervisor projection_of（Paused/Failed 事件）、app Evt::Probed(dynamic) 回写 t.block_size
  （chunk_info/pieces 弹窗/DownloadDone 全链同源）。sidecar 动态格式存字节区间（block_size=0），
  网格细化不影响断点数据；blocks 模式块模型不变（FR-05-03 语义边界）。
- worker 提交次序不变式：planner.commit 必须先于 ConnView.done 更新——进度 tick 先读 planner
  后读 conns，反序会在两读窗口产生「pos 已过块尾但 committed 未跟上」假警报帧（vacated 绿块
  不变式 e2e 在高并发测试负载下暴露）。修正后 committed ≥ conns 对任意交错成立，同时消除
  UI 潜在黄块闪烁。

## v1.64 轮追加：并发「信息」列语义源核证路径
- 参考实现 = MDM（misterdownloadmanager，克隆缓存 `.tools/misterdownloadmanager`）；「信息」列
  定位法：`i18n/en.tsv` 注释行 `#. column title: what the connection is doing`（词条 Info）→
  `crates/app/src/progress.rs connections()`（列序 N. · Downloaded · Info；Info 文案 = ConnStatus
  匹配）→ `crates/engine/src/download.rs ConnStatus` 六态（Connecting/Receiving/Retrying/
  Finished/Failed/Retired）+ `i18n/zh-hans.tsv` 文案族（正在连接.../正在接收数据.../正在重试：
  {error}/空/错误：{error}/{host} 允许 {n} 个连接）。ezr 映射三态与另三态无对应臂的理由、
  列宽极值算法（信息 18 = 「正在接收数据...」17 显示列 + 1 空白，沿标志 5/相关度 7 口径）
  见 phase-05 v1.2/D94 与 features/04-ui-conns v1.64；实现入口 = 引擎 per-conn 状态快照
  （MDM ConnView {id, downloaded, status} 同构形态）。

## D94 实现轮追加：ConnActivity 三态快照流动链（实现侧）
- 标记点位：worker 每次租约落位重推 ConnView = Connecting；响应开启（req Ok 与 primed
  分支在 `let mut at = a.from` 前汇合）= Receiving；三处原地重试退避路径 = Retrying——
  req Err Transient / chunk Err Transient 用 `f.reason.clone()`（EngineFailure.reason 即
  既有失败分类文案族，信息列零转换直接拼「正在重试：」前缀，与任务级失败 reason 同源）、
  Ok(None) 固定「服务器提前结束响应」（与达上限失败文案同源）。
- 流动机制：worker 用 `conns.lock().await.iter_mut().find(|c| c.id == wid)` 自更新自身
  条目（不新增事件），supervisor progress_tick 周期整表快照随 Evt::Progress 下发；
  App 侧 update_conn_stats 同步写入 conn_activity 表（与 conn_prev 同点插入）、
  clear_conn_stats 五表连带清理；单流降级臂快照仅在收流后发射 → 恒 Receiving；
  blocks 引擎（workers.rs，生产不可达）构造点占位 Connecting 仅保编译。
- 回退重连语义：退避 sleep 结束 continue 后重走 assign → 重推 Connecting——重试显示
  自然回到「正在连接...」，无需显式复位。

## MDM 对齐的 HTTP dynamic 引擎热路径与启动时序（20261127 启动延迟与峰值优化轮）
- **背景**：操作者报告 EZR 输入 URL 确认后要等好几秒才下载、HTTP 峰值低于 MDM（`.tools/misterdownloadmanager`）。逐项对照 MDM `crates/engine` 源码定位两族差距。
- **启动延迟三源与修法**：①DNS 竞速首腿 Ok 非空仍空等 1s 宽限窗（`race_with_grace`）——MDM 的对应物是 TCP 连接竞速（竞速产出已建立连接），EZR 宽限是纯空等，每个新主机 +1s；修法 = 首腿可用即返回，宽限只保留给「首腿空集」场景（另一族答案由 hickory 缓存服务后续连接）。②probe 预读首 body chunk 才 spawn 其余 worker——把 N-1 条连接的建连串行化到 TTFB+首块之后；修法 = 响应头到达即建 planner/writer 并 spawn 全部 worker，probe 响应体整体交给 worker #1（`PrimedResponse` 首块恒 None，rescue 路径同步）。
- **②暴露的规格缺口（D93）**：动态 worker 块请求面 4xx 从未实现原地重试映射——旧代码靠 probe 预读把「body EOF」挡在探测阶段（瞬败 Transient）才碰巧通过 `worker_block_403` 类用例；预读取消后 EOF 错位到 worker 阶段 + Range 重试撞 403 → 立即 Fatal。修法 = `EngineFailure::into_block_retry`（reason 以 "HTTP " 开头的 Fatal → `传输中断（HTTP xxx…）` Transient），仅接在 dynamic worker 的 `req_checked` Err 臂；probe 用 `req_with_identity` 不受影响（探测面 4xx→Fatal 停等口径不变，QA v1.63）。退避梯子 0/1/2/4/8s、耗尽后任务级失败 kind=Transient。
- **峰值热路径锁成本账（每 chunk）**：改前 = planner tokio Mutex×2（claim/commit 分离）+ conns tokio Mutex×1 + 共享 Writer std Mutex×2~3（含 `pending()` O(queue) 求和）+ 双 throttle 各 3 把 std Mutex（不限速也全走）+ carry 字节重复限速；改后 = planner std Mutex×2 且 commit+absorb_next 合并单锁 + Writer std Mutex×1（push；step 仅在「push 封包 ∨ pending≥hold_cap」时执行）+ throttle `unlimited: AtomicBool` 快路径（不限速即返）+ 限速只按新到字节支付（carry 不再重付）。MDM 对应结构：planner std Mutex×1、claim 按 chunk/commit 按刷盘完成、每 worker 独享 Writer、limiter 有 refund。
- **Writer 配套**：`pending` 增量字段（push += / absorb -=，去 O(queue) 求和）；`push` 返回封包 bool；监控 tick 的 flush_deadline 分支加 `writer.step(u64::MAX)`（只回收+派发不等待）保 sidecar 前沿新鲜——worker 停滞时已落盘进度不丢。
- **ConnView 节流红线**：`ConnView.done` 是 app 侧 per-conn 速度 EMA 的唯一字节来源（喂窗义务在事件路径不变式的 HTTP 引擎实现面）——按字节步长（256KiB）节流会让慢速流（滴流 ≈2KB/s）速度恒 0（v115 speed_window 假失败根因）；正确节流 = 时间门控 `CONN_VIEW_PERIOD=100ms` 与 Progress/采样节拍对齐，段轮转/重试等事件驱动更新保留即时。
- **MDM 未移植项登记**：TCP 多地址竞速+赢家 300s 缓存（reqwest 侧无 connect 钩子，hyper 顺序尝试）、每 worker 独享 Writer（共享 Writer 语义与 pieces 投影/sidecar/断点口径耦合，动面大归后续裁决）、BDP/RCVBUF 与慢连接剔除（P3 沿规格排除）。

## MDM 完全移植轮（20261128，specifier 规格轮）
- **移植总纲与代码面映射**：EZR HTTP 下载 = MDM crates/engine 整体移植（D95）。文件级对照：planner.rs→engine 分段调度（全算法：assign 三步①未分配段②重指派抢占（紧随段、未接收、等待 ≥ preempt_after=2×TTFB 下限 20ms）③最大剩余段对半切（ALIGN 4096、切点按 reserved））+ INITIAL_PIECE 64KiB 启动坡道（初始并发 = min(max, ⌈size/64KiB⌉)，小文件不开满并发防切碎/重复取数）；download.rs run_fresh/run_resume/segmented/supervise/worker/request/receive→下载流程与 worker 循环；Writer→写流水线（BATCH 256KiB 定容 batch 从回收池取、≤4MiB 合并定位写、HOLD_MAX 256MiB 全局跑道按连接数均摊、FLUSH_EVERY 1s）；Pace/shed/link meter→慢连接剔除（2s 宽限/4× 比率/2s 剩余、net_speed 扣除等盘时间、限速开启短路禁用、DISK_HELD 50ms 后 2s 盘不背锅）；limiter.rs→Limiter（burst 常量 1.0s、earned-mark 热改生效于在途等待、refund、tokens 可负）；dns.rs→竞速（STAGGER 250ms/RACE_BUDGET 3s/REMEMBER 赢家缓存 300s/reachable_first TCP 竞速）；hosts.rs→主机连接上限学习（NEEDED=2/DECAY 10min/working 上浮）；state.rs+planner.resume→恢复（SavedSegment (start,cursor,end) 平铺 tiling 校验、validators ETag/LM/摘要族）；sparse.rs→稀疏（MIN_SIZE 5MiB）；disk.rs→预检与错误分类（NoSpace/DiskFull/DriveGone/DestinationUnavailable）。
- **ezr→MDM 语义改判五处（规格随 phase-05 v1.3）**：①请求形态开区间→**封闭区间** bytes=from-(to-1)（to=段尾=from+room；MDM 无开区间；探测=裸 GET 即数据流不在此列）；②重试节奏→max_retries=5、首次立即、retry_delay 1s 指数翻倍封顶 30s、Throttled 用 Retry-After 封顶 5min、有进展（at_last_failure）重置、**link_dead（401/403/404/410/416/GotWebPage）不重试**（others-working 时连接退场不失败）；③完成判定=planner 全段 cursor==end；④一致性→请求期 If-Range+64B 覆叠校验（verify_overlap=64，IDM resume overlap check）取代开工三要素预检（per-node ETag：同长同 LM 异 ETag→丢 ETag 按日期继续不失效）；⑤限速计费点=收包侧（socket 读节流让 TCP 反压服务器）。
- **孤儿键退役=拒绝启动、替换键退役=静默废弃的判别准则（D97①）**：无替代键（block_size_http/throttle_burst_secs/throttle_sleep_ms/dns_race_grace_ms/scheduler）→ 含键拒绝启动（D91 口径，用户必须清 config 否则行为与所写配置静默不符）；有替代键（seed_duration_secs→default_seed_duration_m、max_speed→global_max_download_speed、http_trackers/udp_trackers→trackers）→ 静默废弃（不报错）。判别问句：静默忽略后行为是否与配置书写者意图产生不可见偏差且无键可改——是则拒绝，否则忽略。
- **D98 sidecar 平铺段与 URL 字段**：MDM ResumeState 的 final_url/refresh_final_url 等价面由 ezr FR-01-14「原始 URL 唯一权威、各连接独立跟跳转」承载——sidecar 不入库 URL 字段（沿 v1.28/FR-01-20），续传请求从原始 URL 重新跟跳转；validators（ETag/LM/摘要族 digests_of：x-oss-hash-crc64ecma/x-cos-hash-crc64ecma/x-linked-etag/x-goog-hash/Repr-Digest，Content-MD5/Digest 是分片摘要不入）入库。
- **D96 不移植面的判定法**：MDM 机制是否移植 = 「是否有 ezr 来源」——request_cap（无站点检测源）、browserlike/UA 回落（无浏览器上下文）、unlock/debrid（无服务账号）、FTP/POST（协议面外）、naming/destination/replace/server_time（ezr 应用层自有）、PAC/Route（无网卡 UI）→ 不移植；纯策略/算法（planner/limiter/dns 竞速/host limits/shed/sync 门控/overlap）→ 全移植。

## MDM planner 移植落位（20261129 完全移植批次 1/5，coder 实现轮）
- **模块落位**：新 planner = `src/engine/planner/`（mod.rs + tests.rs，MDM 布局同构），与旧 `supervisor/planner.rs` 暂并存——批次 2 引擎网络面接管 supervisor 后删旧 planner 与 `#[allow(dead_code)]` 模块盖（现盖在 engine/mod.rs 的 mod planner 声明上，勿在新会话误判为死代码豁免终态）。
- **语法适配三点**：①MDM let-chains（edition 2024）→ ezr edition 2021 下嵌套 if-let（assign 步骤②形态），语义逐字节等价；②WorkerId = u32（MDM 原版）与旧 planner usize 并存不混用，批次 2 supervisor 切换时以 u32 为准；③SavedSegment 已带 Serialize/Deserialize derive（批次 3 sidecar 平铺格式直接消费），SavedSegment 字段 start/cursor/end 与 MDM 原版一致。
- **坡道辅助函数落 planner 模块**（MDM 中在 download.rs）：`initial_connections(size, max)`（INITIAL_PIECE=64KiB，⌈size/64KiB⌉ 封顶 max 下限 1）与 `ramp_preempt_after(ttfb)`（2×TTFB 下限 20ms）——批次 2 引擎编排直接调用，不重复实现。

## MDM 移植批次 2（20261129，coder）：策略模块面落位与耦合面核实
- **策略模块三件落位**：`src/engine/limiter.rs`（MDM Limiter 全算法：tokens 可负/burst 1.0s 常量/earned-mark 热改/refund/快路径，MDM 7 用例全量对齐）+ `src/engine/hosts.rs`（HostLimits：NEEDED=2/DECAY 10min/working 上浮）+ `src/engine/fault.rs`（Error 族分类语义：link_dead/is_fatal/transient/refused/wants_new_address + retry_wait 节奏 + io 分类 + MAX_REDIRECTS=20/RANGES 三态常量）。三者均挂 `#[allow(dead_code)]` 模块盖（批次 3 编排接线后同 planner 盖一并移除）。
- **BT 耦合面核实（关键边界）**：engine/throttle.rs（Throttle）被 BT 引擎复用（EngineShared.throttle_dl/ul + bt/engine 三文件）——BT 零接触红线下 throttle.rs **留守不删**；HTTP 路径批次 3 切新 Limiter（EngineShared 增 HTTP 全局桶），throttle_burst_secs/throttle_sleep_ms 两字段与 config 键退役后仅剩 BT 消费面批次 3-4 一并收口。
- **D96 剔除面落 fault.rs 实录**：FTP 全族（FtpReply）、sites Refusal、NotTheFile（浏览器上下文依赖）、Certificate/NoCertificates（ezr TLS 失败=D100 Fatal 走 NetKind::Tls）、PathTooLong（Windows 专属）、InUse/Adapter（ezr 无对应机制）不移植；Adapter 形态由 ezr 既有 DNS/代理错误面承载。
- **重试节奏数值对账**：retry_wait(1)=None 立即、(2)=1s、(3)=2s、(4)=4s、(5)=8s、(6)=16s、(≥7)=30s 封顶——MDM 公式 1s×2^(failures-2) 与 ezr 旧 D86「≤5 次窗内数值形态一致」仅在 (6)=16s 处分叉（旧口径 5 次耗尽），衔接面批次 3 接线时以 fault::MAX_RETRIES=5 为准（第 5 次失败即耗尽，16s 档实际不可达，行为面等价）。

## MDM 完全移植批次 3 轮（20261129，coder）追加：编排切换的三处语义锚点
- **commit-after-write 内生快照纪律**：MDM Writer::wait 在 spawn_blocking 写盘返回后才 `planner.commit(pos)`——planner cursor 恒 ≤ 已落盘字节，`snapshot→flush→write` 的台账纪律由提交时序内生保证，无需显式 flush 门控（FR-05-09 的 Synced/fits 归批次 4 叠加）。暂停/失败/收尾的 PausedState.downloaded = planner.downloaded() 即台账口径；Progress.downloaded = planner.downloaded() + held（claimed 未写字节计入活读数，MDM snapshot 口径）——**两条口径必须分开**，测试以 `sc.downloaded == Failed.downloaded` 对账。
- **坡道与动态补位的互斥**：supervise 初始爆发 = `initial_connections(size, min(配额, 学习上限))`（INITIAL_PIECE 坡道）；动态补位**仅在用户上调配额（quota > start_quota）时突破坡道**，否则 join 循环每次迭代按配额补满会直接绕过坡道（128KiB 文件配额 8 → 8 连接，坡道测试翻车根因）。且 join_next 必须与 `quota_rx.changed()` select，否则上调命令被 join_next 阻塞到首个 worker 退出（热调测试峰值=1 根因）。
- **watch::Receiver::borrow_and_update 是 &mut self**：跨 await 持 `&Launch` 的 async fn（probe_once 的 attempt 闭包）必须先 `clone()` receiver 再在本地 mut 上 borrow；`&self` 方法内同理（Hub::quota_now/client 先 clone rx）。tokio::select! 的前置守卫语法是**逗号**分隔（`pat = fut, if cond => arm`），不是 `if` 直接接在表达式后。
- **配额中止 ≠ 取消**：receive 的配额退出必须 `out.finish()`（提交已认领字节）后返回 `Received::Lost`（worker 顶部干净退场），不能 `Err(Cancelled)`——后者被 supervise 的 is_fatal 全停连接，缩容变成任务失败。select 臂内区分：Gate 枚举（Chunk/Quota/Stop）三分支。
- **StopTok 双 token 面**：task_stop（Pause/Cancel）与 net_stop（完成/致命/NoRanges 重启时停连接）分离——NoRanges 降级单流重启时 net_stop 已取消但 task_stop 未动，single_stream 只看 task_stop；run_single 的 cmd 循环记录 stop_cancel 区分 Paused/Cancelled（probe_with_cmds 阶段任意 cmd = Cancelled，沿旧契约）。
- **If-Range/validators 的最小面**：Validators{etag, etag_host, last_modified, digests, by_digest}；if_range = 强 etag（同主机）否则 last_modified；per_node_etag 命中即丢 etag 改日期校验；copy_by_digest 命中置 by_digest 丢 etag+lm；digest_agrees 从 validated 206 学习摘要族；digests_of = x-oss/cos-hash-crc64ecma（纯数字）+ x-linked-etag（64 hex 小写）+ x-goog-hash/repr-digest（algo=value），Content-MD5/Digest 分片摘要不入库。other_server_copy 臂（需 sites::same_party）与 request_cap 臂不移植（D96）。
- **重试语义面**：worker 对一切非致命错误走 fault::retry_wait 阶梯（首次立即/1s·2^(n-2) 封顶 30s/Retry-After 5min 封顶），`conn_bytes > at_last_failure` 即有进展重置（反复断连不失败，D86 退役）；link_dead 不重试；refused+others 满学习上限 → Retired 干净退场。**探测面（first_try）仅 transient() 错误重试**——连接拒绝类探测失败现在耗 ~15s 阶梯才升级任务级（旧行为秒败），所有 bogus-url 类测试 deadline 已同步放宽。

## 批次 4（MDM 移植状态与配置面）语义锚点（coder 20261130）
- **sidecar v2 平铺格式（D98）**：segments=(start,cursor,end) 恰好平铺 [0,size)、validators
  {etag,etag_host,last_modified,digests,by_digest} + content_type + downloaded + expected + task
  入库；无 URL/scheduler/blocks 字段。SIDECAR_VERSION=2 门 = 全部旧格式（blocks/v1.62 动态）
  load→None＝无台账；平铺校验（Planner::resume）失败 → InvalidState → 静默 fresh。**台账不占名**：
  exists_on_disk 去掉 sidecar 子句——旧台账同名任务按无台账处理时保持原名从头下载、首次 flush
  同路径覆写（D98「原名静默、不特判不清理」），否则 dedupe 改道违宪。
- **Synced 保存（FR-05-09）**：save tick = sidecar_flush_secs（键保留、默认 2s）到点按
  `Synced::due(bytes,size,room)`（new ≥ clamp(size/16,1MiB,64MiB) 或 ≥30s）**且 fits**（预计
  flush 时长 ≤ 内存跑道可持续时间的 3/4；预计按上次实测 took×new/covered，无实测按
  FIRST_SYNC_RATE=150MiB/s + took）判定；flush = spawn_blocking{file.sync_data() 后写台账}
  （snapshot→flush→write 纪律）；连接启动时强制首存（不 flush，claimed-nothing）；元数据变化
  （validators）间隙独立落盘；停路径（pause/fail）flush+save、finalize sync_all 后 save。
- **单流暂停无台账（B4-①）**：未知大小/norange 单流 Stopped → PausedState.sidecar=None →
  supervisor::run 移除 sc 文件 + PausedDone 空 segments——单流本无续传面（FR-05-12 无台账
  不续传），旧 blocks 形态 non_resumable 台账随之退役；恢复按全新下载（注册表 downloaded
  保留展示）。
- **磁盘预检（FR-05-11）**：fresh() 在 create_dir_all（失败=DestinationUnavailable）后、
  建文件前 preflight——spawn_blocking fs2 free_space + /proc/mounts 最长前缀匹配 fs 名、
  5s 超时跳过（MDM probe 语义）；FAT32 且 size>4GiB-1 → TooBigForDrive；needed=size+128MiB
  > free → NoSpace（free 报真实剩余）；resume 路径不预检（MDM 同）。
- **UI 动态段网格（D99⑤）**：Evt::Progress/PausedDone/Failed 携 segments=(start,cursor,
  reserved) 全平铺视图；Task.segments 为 HTTP 段视图（恢复时 sidecar 平铺 (s,c,c) 直入）；
  pieces() HTTP = 每段一格：cursor≥段尾🟩 / reserved>cursor（下载中）🟦 认领即算 / cursor>
  start🟨 / 余⬜；弹窗元信息行 HTTP=`{bytes} · 动态分段 · x/y 段 · 并发 c`、BT=`块大小 P ·
  x/y 块`（unit 按协议分流）；前沿定位=首个非🟩段索引。块语义全面退役：Task.block_size/
  chunk_total/block_range/project_ranges/refine_http_grid/lease_snapshot/apply_chunk_snapshot
  全删除（chunk 模块只余 fmt_block_size 供 BT 弹窗）。
- **config 键面（D97①）**：退役键拒绝启动走 HttpRaw::check_retired（RETIRED_HTTP_KEYS 表 +
  scheduler 专项）——错误文案「键 http.X（键已退役，未知键拒绝启动）」；HttpScheduler 枚举/
  DEFAULT_BLOCK_SIZE_HTTP/THROTTLE_*/DNS_RACE_* 常量退役；min_split_kib 默认 12；模板 37 键
  195 行。throttle.rs 常量化 BURST_SECS=1.0/SLEEP_MS=20（BT 行为零变化），EngineShared
  throttle 参数原子面与 ApplyGlobals 字段同死。
- **失败分类接线收口**：fault.rs 枚举级 #[allow(dead_code)] 摘除——NoSpace/TooBigForDrive
  （disk::check）、DestinationUnavailable（create_dir_all 失败）、DriveGone（From<io::Error>
  批次 3 已接）转为生产构造面；BotCheck/LinkExpired/BadState/ChecksumMismatch 等 MDM Error
  族完整移植但 ezr 无触发源（D96 不移植面），保留变体级 allow 附依据留 hardender/architect。

## 遗留销项轮（20261201，coder）追加：直连热切与恢复学习态两处结构裁决
- **引用消失直连热切 = 应用级「优雅暂停收尾即自动重排」而非引擎内端点热切**：MDM 引擎长连接（探测即数据流 + 段收尾续领）无块界重拨点，端点内热切（tuners.apply 只影响新拨号）对健康连接不可观察；引擎级「红拨」（net_stop cancel → 全员退场 → reset 重派）在 16KB/多 worker/ep watch 三重竞速下脆弱（本轮实录：net_stop 复位竞速 + task_stop 被应用 shutdown 携带 + respaw n id 超 quota 空转三坑）——应用级 pause（优雅落盘）+ redial_resume 登记 + PausedDone 即重排 = 全走已验证路径，直连请求亚秒级在案。**「状态切换类需求优先找已验证路径组合，慎造引擎内新令牌语义」**。
- **恢复路径 Range 证据 = 逐响应重学习（MDM 对齐）**：resume Hub 初始 ranges=YES/advertised=true 是采集时点假设——norange 服务器上恢复段 200 分类被 per_node 的 advertised 捷径抢先（同 ETag 也命中）→ RangesUnavailable 梯耗尽 → 应用级重试循环。MDM 原语义（#136）：无通告服务器的 200 = 立即 NoRanges（fatal）而非一轮重试——恢复 Hub 初始 false/UNKNOWN + 分类 fallthrough learn NO → NoRanges → NoRanges 收口臂（allow_fallback 对恢复路径同 true）单流完成。**「台账证明采集时点，当前服务器状态必须重学习」**。
- **暂停落台账语义三件套定稿**：暂停无条件落台账（批次 5 语义）+ NoRanges 回退臂清分段期种子台账 + 单流收口 finalize 删台账——norange 可续性裁决统一收敛到恢复探测，不在暂停侧做证据门控（单连接场景无证明机会，门控误伤实录：403 恢复测试实际 Completed）。

## 速度优化轮（20261201，coder）：外网死寂缺陷 + http1_only 显式对齐

- **操作者实测 4.5MiB/s vs MDM 7MiB/s 的本地复现与根因链**：沙箱外网（USTC rust-dist 85MB）复现 ezr 均速 3.3-4.1MB/s（UI 峰值 3.8MiB/s = 用户口径同量级），curl 8 并发同 URL 13.7MB/s。诊断链三层：①**连接单调流失**（/proc/net/tcp 观测 established 8→5→4→3→0，closed 累积而 opened 停止）→②**死寂 58s**（全部 worker 退出后 opened_cum 完全停止，无任何新建连接）→③取证代理抓到 USTC 对并发连接回 **429 Too Many Requests** + 单连接 ~10.6MB/31-35s 强制断开。死寂机制 = worker 全部 Ok 退出（refused capped 链）→ set 空 → supervisor 兜底 spawn 自增 id（9,10,…）→ **worker 的 `id > quota_now()` 自检立即自毁** → 无限 spawn-exit 空转，永不建连。该缺陷在 loopback fixture 上不可见（无断连风暴），QA 全绿假阴性——**「兜底重连的身份必须 ≤ 并发配额」是真网络存活的关键不变式**。
- **修复（supervise 身份回收复用）**：JoinSet 返回值携带 WorkerId（`spawn_worker` 包装），退出身份入 `free` 集；兜底/cap 扩容 spawn 经 `take_id(free, next_id, quota)`——优先复用 ≤ 配额的已退出身份、其次新额度、都不可得返回 None；None 臂等 quota 热调或任务停止（空转 spawn 只会自毁）。MDM 对应面无此坑（MDM worker 无 id>配额自检，其热调特性是 ezr 自有面）——**「ezr 自有特性与移植语义组合出新缺陷」**的典型现场。修复后外网观测：opened_cum 持续增长（死寂解除），tuna 无限速基线下 85MB 2.21-3.01s（28-38MB/s）vs MDM headless 同 URL 2.11-2.27s（37-40MB/s）= 同带（R1 达 96%，PTY 观察开销内）。
- **take_id 纯函数三臂语义**（单测锁定）：free 中首个 ≤ 配额的复用 → next_id 新额度（≤ 配额时）→ None。**回收身份优先于新额度**（id 单调增的额度池永不回卷）。
- **集成测试形态教训**：本地无法可靠构造「worker 全员 Ok 退出」（最后退出者与其他人的时序互斥——429 capped 窗口要求 working ≥ cap，而最后退出者的 429 时 working=0）——mock 429seq 走到的是 MDM 对齐的「last connection exhausted its retries」Failed 语义（15s 终结）；**死锁验证以 take_id 纯函数单测 + 外网基准复测双轨承担**；集成面保留「间歇 429 任务必须终结不挂死」弱断言（exhausted_workers_terminate_without_hang）。
- **取证工程口径**：`/proc/net/tcp` × `/proc/<pid>/fd` inode 关联做连接级观测（established/syn_sent/opened_cum/closed_cum 时间轴，无需 root）；python 取证代理（明文 http + ezr 命名代理）抓请求头/Range 形态/响应码/断开时机——**代理自身放大连接频率**（429 是代理 churn 触发的概率高于直连），**代理轮证据只作形态参考不作定量判据**；外网基准的 getsize/st_blocks 采样双失效（sparse 预分配 + fallocate 一次性占满块）——**UI 台账（详情「大小」行）是唯一可信进度源**。USTC 对连续压测 IP 有 abuse 限速（curl 单连接 8.6→2.0MB/s 劣化实录）——**外网对表前必须 curl 对照复测环境基线**，基线漂移会误判产品回归；tuna 镜像无限速（单连接 10.9MB/s/8 并发 46MB/s）为干净基线。
- **http1_only 显式对齐（MDM download.rs）**：base_client_builder 加 `.http1_only()`——当前 reqwest（default-features=false，无 http2 feature）ALPN 本就只提案 http/1.1（行为等价变更），显式化锁定语义：将来 feature 变更不会静默退化到 HTTP/2 多路复用（全部并发 Range 压进单条 TCP 连接）。**行为级 ALPN 测试**：内嵌自签 DER 证书（src/engine/certs/，ezr-proxy-certs 先例同构）+ tokio-rustls 双形态服务器（h2-only 必拒/h1-only 必成 + 请求行必须是 HTTP/1.1）——reqwest ClientBuilder 无 getter，行为测试是唯一锁定面；测试侧追加 `danger_accept_invalid_certs(true)` 只豁免证书链（SkipServerVerification 连 hostname 一起豁免），与 ALPN 断言正交。；20261202 pieces 分块显示轮 = 显示/调度双平面解耦定型（pieces 网格 = 段快照字节覆盖纯派生（D102），调度切分仅受对齐规则约束（D101）——显示面改动永不触发连接；固定分块四态映射用「整块完成数 = Σ floor((cursor-start)/块)」O(段数) 计数与前沿分段游走 O(段数)，可视窗口逐帧派生避免 50 万块级全量物化；对齐规则三级候选（向下/向上/拒绝）保「任意可达状态段 start ∈ 倍数」不变量可 proptest 钉死；demo 同构要点 = 段表三元素语义（start,cursor,end）与产品（start,cursor,reserved）不同源，demo 在传窗必须取自活跃连接租用区间而非段表 reserved（demo 的 reserved 恒为段尾）+ 恢复态合成前缀段 (0,done,done) 承载已提交区间 + prefill 计数必须剔除前缀段（否则下载量双计）+ 认领索引前缀偏移；PTY 验证选中锚定用光标行标记而非屏幕包含（列表可见 ≠ 选中）+ 槽位满载时恢复臂必须先删下载中任务腾槽（失败重试任务占位使恢复排队饿死）；20261202 min_split_kib 默认值改判轮（specifier，D105） = 单一常量默认值在「切分下限 + 显示分块」双职责下的三层镜像链（产品 config 默认（coder 轮落）→ planner min_split → demo HTTP_CHUNK_SIZE/label 镜像 + PTY 判据数字）——默认值改判 = 改一处常量、同步三层，漏任何一层即规格/实现/验证漂移；min_split 放大到 1 MiB 的规格矩阵效应：fixture 小文件在「切分回升」断言下不可达，规格示例必须按 ⌊size/min_split⌉ 重新核算可达段数（one-m 0.95 MiB → 0 段可切、five-m 4.77 MiB → 最多 4 段、twelve-m 11.4 MiB → 8 段达标），且「坡道受限 regime（size < 并发×64 KiB）」与「切分 regime（size ≥ 2×min_split）」在 min_split ≥ 512 KiB 时互斥——场景 16 以 regime 列双臂（不可切分/切分回升）承载，勿再假设单行同时验证两 regime；改默认值时逐测试核对 cb 隐含假设的最小适配法（leases_partition total 10→16 MB 保「段数 = 1 前缀段 + 2×并发」前提 remain ≥ 2n×min_split，其余符号化测试零改）；demo 块大小标签沿静态字面量惯例（"1.00 MiB"，MiB 段两位小数对齐 fmt_size GB 段精度），产品 fmt 函数化选型归 coder（D105②）

## pieces 在传窗口 bug 修复轮（20261202，specifier，D106/D107）

- **🟦 块数失控根因与在传窗口模型（D106）**：操作者报告「正在下载的 block 和并发数不符」根因 = demo 把「在传」实现为**整段预占**——`make_http_leases` 全部段建 (s, s, 段尾)（未领段同形态，无 worker 亦整段在传）且 tick 不逐帧推进 cursor（仅收口时快照）→ 下载中全网格 🟦 ≫ 并发数。修正模型：段快照 = (start, cursor, reserved)，reserved = **认领在写窗口**（claim 写前认领语义，§2 段模型），demo 钉「前沿所在显示块内」（reserved = min(段尾, 前沿块尾(cursor))）+ cursor 逐帧 = start + conn.done（`Task::sync_http_segments`，tick 每帧收尾调用）→ **不变量「🟦 块数 = 持有在传认领的活动连接数（≤ 并发）」**：每连接至多点亮其写前沿所在 1 块、认领段块区间互斥（对齐规则）故新鲜任务严格相等；未领段 (s,s,s)、已收口段 (cursor=段尾)、Connecting 连接（认领未发生）均无在传不亮 🟦。产品端 reserved 由 planner 真值承载——本模型即显示面对段快照的消费契约，coder 轮实现面同构。
- **x/y 同源计数（D107）**：`Σ⌊(cursor−start)/cb⌋` 逐段下取整两类漏计——①末块零头收口（完成态 x = y−1 与全 🟩 网格矛盾）；②续传跨段零头（prefix 段与领用段各贡献非整块、合计满块不计）。判定法：**x 必须与网格 🟩 计数同源**（同一覆盖判定底座）——实现 = 已提交区间并集（sort + 相邻合并）逐块覆盖判定 O(段数+块数)；前沿定位同判据（首个非 Done 块）。通用教训：**计数函数与渲染函数分开写必然漂移，「与网格同源」条款的落实 = 共享同一判定函数，不 = 两份等价实现**。
- **段快照三元组语义收敛**：demo 元组第二/三域从「.2 兼作段尾与 reserved」收敛为 reserved（段尾 = 下一段 start 或 total 派生，平铺衔接不变量承接）；收口/领用两处按派生段尾改写；sidecar 持久化 (start,cursor,end) 口径不变（reserved 是运行态非持久态，claim 停机释放）。

## pieces 在传窗口产品端实现轮（20261202 coder）追加
- **产品端在传检测 = 写前沿块锚定（D106 产品面实现定义值，可回退）**：规格「每活动连接至多点亮其写前沿所在显示块」是无条件条款（features/05 v1.68 场景 03），而 planner 真值 reserved 的在飞批窗 = writer batch（256 KiB 量级）**可跨显示块边界**——若按「块内含在传字节即算」（demo http_chunk_state 的 any-overlap 字面口径），跨块尾认领会给单连接点亮 2 块 → 🟦 块数可超并发（E2E 断言必 flake，P(跨块) ≈ 批窗/块 ≈ 25%）。实现选型：Active 判定 = ∃段 reserved > cursor ∧ cursor 所在块 == k（前沿块锚定）；该口径在 demo 数据（窗口=前沿块内）上与 any-overlap **数学等价**（demo reserved ≤ 前沿块尾），仅在产品真值下分叉——单测两口径同数据全绿，产品真值下仅锚定口径满足「🟦 = 持有在传认领的段数 ≤ 并发」字节精确。教训：**demo 同构 ≠ 口径逐字照抄，以规格无条件条款为字节权威**。
- **块大小 B 类快照烘焙点三处收口**：`Task.block_size`（0 = 未烘焙 → 网格空）烘焙 = 槽位启动（tick_grant_and_start）+ 重试补发（send_retry_start）两路径 make_spec 前 + App::new 恢复面（HTTP 任务 block_size==0 → cfg 烘焙）；registry 不持久化（恢复面烘焙值 = 下次引擎启动将用的 cfg 值，语义内聚）；B 类快照语义（任务启动烘焙、热加载只影响新任务）由「每次启动重烘焙」自然承载。烘焙点必须覆盖**全部** HTTP 启动路径（漏一处 = 该路径任务网格恒空，且被对话框/主路径绿测掩盖）。
- **PieceState 迁居 chunk::plan（挂载自足纪律实例）**：hardening 套件以 `#[path]` 挂载 plan.rs（tests/hardening/config_fallback.rs 与 tests/hardening/model/chunk/mod.rs 两处挂载，挂载树无 task 模块）——`use super::super::task::PieceState` 在挂载上下文 E0432。判据：**被 #[path] 挂载的源文件必须依赖自足**（只引用挂载树内存在的模块），跨模块类型随源文件迁居 + 原位 `pub use` re-export 保全部旧路径（crate::model::task::PieceState 经 task 再导出、crate::model::PieceState 经 mod.rs 不变）。改动挂载源文件前先 rg tests/ 的挂载点。


## cleaner 重测账轮（2026-12-02）追加

- architecture.md — ui 弹窗脚手架单点化 popup_frame（overlay_rect 定位+pos 回填+Clear/clip/block/close-btn 五步一体、PopupSlot 分派 dlg/err 槽位，四位收编；about/help 拖拽定位=overlay_rect+is_none 回填两行式非独立 helper）+ Dialog::blank() 零参基座与 `..` struct update 字段差异表（15 差异位；open_modify_dialog 漏 kind 缺陷由 dialog_keys 路由测试捕获——基座工厂收编时 kind 差异位必须逐一核对）+ restore.rs 双 BT 块死代码形态（前块 continue 收尾后同迭代第二 is_bt 块不可达：lcov 0 命中+控制流双证据，MDM 移植合并残留）+ sample_task 委托 new_queued+created 覆写（fixture 与构造器单点化的字段等价核对法）+ 陈旧 suppressor 审计判据（rg 全引用面读写分类+删除后 clippy 复核：ScrollbarMode::None/Horizontal 借 allow 删除显形为真死变体）

## architect 轮（20261202）：download.rs 机械分模块 + bt/engine 测试巨石按域迁移 + ConnActivity 下沉
- **拆分带可见性标定的机械分模块配方**：子文件头部放「修正为 crate:: 绝对路径的原 use 块 + `use super::*;`」，顶层条目统一加 `pub(super)`（模块内等价可见性，不扩外部 API），struct 字段与 impl 方法也要 pub(super) 化（父模块定义的 struct 私有字段对子模块可见，但兄弟模块不可见；impl 方法私有同理）；unused import 用 `cargo fix --allow-dirty --all-targets` 修剪后必须全目标重编兜底（见 rust.md cargo fix 条款）。共享常量留 mod.rs，子模块经 `use super::*` glob 取用。
- **同 crate 测试迁移的可见性陷阱**：兄弟文件测试模块经 `use super::super::tests::*` glob 只能取到 tests 内 `pub(crate)` 项——私有 helper 对兄弟子树不可见（可见性=定义模块+子孙）。共享测试夹具要么留在 tests 并 pub(crate)（make_meta 先例 + 门面 re-export），要么随测试走。cfg(test) 门必须与 mod 行紧邻：在「#[cfg(test)] + mod X {」之间插入行会把门劫持给插入物、X 裸奔进产品编译。
- **嵌套 mod 判定先看缩进**：`mod tests` 内嵌套 mod 是缩进形态；`mod gap112_backfill_tests {`/`mod seeding_tests {` 顶格写在 tests 块外，是兄弟块——按嵌套假设做行级搬运会把代码插错作用域（本轮实测踩中并修复）。
- **纯数据视图枚举的下沉修复法**：arch_check 规则命中 ui 直引 engine 类型时，正解是把纯数据枚举下沉 model + engine 门面 re-export（既有 `engine::X` 路径全部保持），ui 改走 model——依赖方向真修复；改规则豁免/白名单是放宽真规则（engineering.md「误报压力」条款禁止）。
- **多 bin 自包含设计是 b64 双份的根因**：无 lib target，各 bin 是独立 crate（`crate::` 不跨 bin），ezr-proxy 内嵌 b64、clipboard 内嵌 b64_encode 各自自洽；收敛须先立 lib target，而 lib 化会把 `#[cfg(test)] mod property_tests` 从 bin 挪到 lib、重排 1225 bin 测试对账口径——登记为独立架构裁决项，不与清理轮混做。

## 修改任务三 bug 修复轮（20261204，coder）：Reconfigure 全链路热调语义收口

- **并发上调失效根因 = spawned_upto 高水位残留**：supervise 的补 spawn 判据 `cap > spawned_upto && quota > start_quota` 把 spawned_upto 当「已 spawn 过的最高并发」用——升 8→降 2（worker 3..8 自毁退出、id 入 free）→再升回 8 时 `cap(8) > spawned_upto(8)` 为假，free 里的 id 永不复用（respawn 只挂在 set.is_empty() 兜底，存量 worker 存活期间永不触发）→ 连接数钉死在降级值。修法 = spawned_upto 改「当前配额镜像」：循环顶无条件 `spawned_upto = cap`（跟随配额下降），升回时必然重触发补 spawn；`quota > start_quota` 守卫退役（跟随下降后它只会误伤「升回恰好等于初始配额」）。take_id 的 `id ≤ cap` 约束天然防超额，无需额外钳制。通用判据：**「高水位」变量一旦参与「是否补足」决策，必须声明它跟什么走——跟配额走（可重触发）还是跟历史峰值走（只增不减），混用即卡死**。
- **TaskCmd::Reconfigure 字段被 `..` 吞掉 = 静默失效**：HTTP 侧三处处理（probe_with_cmds/segmented/run_single）的 match 都写 `Reconfigure { concurrency, endpoint, .. }`——max_download_speed 被静默忽略，任务级限速修改永不生效（BT 侧 BtTaskCmd::Reconfigure 有完整处理可对照）。修法 = Tuners.apply 增参下发 `task_dl.set(rate)`（Limiter::set 对同值 no-op、对在途等待经 changed 立即生效）。判据：**命令枚举新增字段时 grep 全部 match 点逐一核对是否还有 `..`；双侧引擎（HTTP/BT）字段表必须成对对齐**。
- **代理热替换（存量连接不断开重连）设计**：worker 在 `request()` 内取 `body_ep = hub.ep_snapshot()` 并随响应体传入 `receive()`；receive 的 select 增加 `ep_reroute(&hub.ep, &body_ep)` 门——当前端点值 ≠ 请求端点值 → 弃旧响应体 → writer finish 提交游标 → 返回 Lost → worker 原地（同 id、连接行不消失）重新 assign 并经新端点重请求。效果：连接数守恒、字节单调、任务不暂停；死代理下全部连接在重试态原地重试（验收判据「连接数没变但都连不上」），切回正确端点即恢复。**范围边界**：单流降级路径（run_single/single_stream，无 Range 服务器）不感知端点变更——在传响应体不可重拨，热切仅对该路径的新请求生效（登记遗留）。
- **reroute 后的 refused 学习抑制（REROUTE_GUARD 15s）**：连接被拒会触发 host_limits 学习（两次观测即定 cap → 后续连接超 cap 的 worker 自毁退出 + cap 写入 10 分钟衰减表）。死代理场景下该机制把连接数在 2 次失败内缩编到 0-1，且把「代理端口拒绝」误学成「目标主机容量」污染后续任务。修法 = worker 错误路径 refused 分支加 `!hub.reroute_guard_hot()`（mark_reroute 在 Gate::Ep 处盖时间戳）——reroute 后 15s 窗内跳过学习与 capped 退出，让重试梯（~15s）自然耗尽后按既有语义失败。判据：**「计数收缩」类自学习机制必须能区分「远端真实容量信号」与「本端刚换通道的噪声」**。
- **退避睡眠要能被热调唤醒**：重试退避 `sleep(delay)` 若只可被 task_stop 打断，代理改对的恢复延迟 = 剩余退避（最长 8s）。修法 = 睡眠 select 增加 `ep_wake.changed()` 臂（专用接收者，创建时 borrow_and_update 同步代数）。**
- **tokio watch 接收者代数滞后坑（跨项目规则，见 packs/_common/notes/rust.md §6）**：hub.ep 自身的 version 永不更新（全部 borrow_and_update 都在克隆上），`hub.ep.clone()` 继承滞后 version → `changed()` 永远瞬回。本轮实测两种事故：退避全跳过（梯子 15s 塌缩成 0.15s）+ ep_reroute 值相等分支忙旋转。凡「宿主持 receiver、克隆去读」的形态，等待用接收者必须创建时同步代数。
- **测试基建**：socks5 桩（RFC 1928/1929 最小实现：greeting→userpass→CONNECT→copy_bidirectional 转发 + targets 日志）约 80 行即可在引擎单测内承载「存量连接经代理重拨」断言；`TcpListener::from_std` 前必须 `set_nonblocking(true)`，否则桩任务在 tokio spawn 内 panic 被吞（JoinHandle 未 await），表现为「桩永远收不到连接」而非报错。产品级 PTY 验证脚本复用 harness（start_proxy scheme=socks5 + proxy_reqs 日志断言 + conns_badge 连接数守恒 + task_pct 停滞/恢复判据）。

## BT 勾选分块视图修复轮（20261204，coder）：分块计数按选中覆盖集读侧派生

- **BT 分块显示三面（detail 分块行 / pieces 窗口元信息 {x}/{y} / pieces 网格）必须按「选中文件覆盖 piece 集」派生，全片 piece 数只属种子元信息**：`Task::chunk_info`/`Task::pieces` 的 BT 分支曾用 `Σ files.size / piece_length`（全片口径）建网格与计数——修改任务勾选/取消勾选文件后 total/大小/toast 均随选中集合重算（confirm 链正确），唯独分块三面纹丝不动（操作者 bug 报告「要下载字节没变、pieces 窗口分块数量也没变」的后半即此；前半经 PTY 探针核证为同源观感——分块计数不随勾选收缩）。修法 = model/bt.rs 新增 `covered_pieces_of(files, piece_length)`（选中文件覆盖 piece 升序集，跨界 piece 因选中侧字节计入）+ `BtTaskData::covered_pieces()`，chunk_info/pieces 改按覆盖集派生：y = covered.len()、x = |done_blocks ∩ covered|、网格按 covered 二分映射建格（未选中文件独占 piece 不占格）。bt/pieces.rs `PieceMap::new` 的内联 covered 构建改调同一助手（消重）。
- **显示计数从权威集合读侧派生，优于让每个事件写者各自维护过滤口径**：引擎 `Evt::BtProgress.chunk_done = done.len()` 是原始计数（done 集跨 Reconfigure 持久、含已取消文件的 piece——「选中且磁盘缺失才失效」的既有语义），restore/confirm/stopped 各写者口径不一。修法选型：BT 的 x 一律在 `chunk_info` 读侧从 `done_blocks ∩ covered` 派生（单点、全写者自动正确），不改引擎事件面。副作用登记：`Task.chunk_done` 字段自此零读者（BT 走读侧派生、HTTP 本就从 segments 派生）但仍被引擎事件/restore/confirm 写入——写-only 死状态，删除归 cleaner 轮（涉及 Task 结构 + registry 映射 + 多处测试断言，非本行为切片范围）。
- **规格对账口径**：features/08 场景 03/10/11/12 的「total/完成度按选中集合重算」在 confirm 链本已闭环（QA-MB-03/11/12 绿）；features/05 的「{x}/{y} 与网格同源」条款是本修复的规格锚——同源 = 同一覆盖判定底座（covered 集），不是两份等价实现（D107 教训在 BT 面的复用）。
；20261205 HTTP 并发热调收敛轮：补 spawn 必须电平式收敛不得边沿触发高水位（spawned_upto 把「配额曾在场」误当「worker 在场」→ 三类赤字永搁浅：收缩退场 worker 晚回池时上调节只 spawn next_id 余量、host 上限学习后 spawned_upto==quota 使 10min 衰减也永不回补、cap 回落再回升同理；正解 = 每轮按 set.len()<cap && planner.can_grow() 补足，连接数恒收敛 min(cap, planner 容量)，竞态/上限/衰减全部自愈）；Planner::can_grow 镜像 assign 的 after=None 胃口（开放段 || 最大段可切分）作补 spawn 前置闸防空转，与 assign 共用 split_point 单点防两臂漂移；尺寸坡道在无热调时是全程上限（hot 标志=首次 quota changed 置位，置位前补 spawn 上限=min(cap, ceil(size/64KiB))，热调后让位 quota 沿袭 hot-raise 绕坡道旧语义）；worker 梯耗尽/link_dead 退场必须 drop_conn（原漏双臂遗留 Retrying 幽灵行→活跃连接数虚高，连接行生命周期与 worker 生命周期必须同步终结）；watch 通道 quota 快速连发（4→2→8 单循环内）会合并中间值，worker 永不见 2，收缩自愈属良性但推演配额迁移必须按「观察到的最新值」而非「发过的序列」
；cleaner 轮（20261205 chunk_done 收敛轮）：镜像语义由约定升级为结构——can_grow 镜像 assign 的开放段谓词与最大段选择器提取为 open_seg/pick_fattest 模块单点，两臂共用后谓词漂移在编译期即不可能；worker 退场双臂（link_dead/梯耗尽）同构段提取 retire 单点（Retrying 标记→drop_conn→有同伴静默退场否则上抛的三步序），refused-cap 臂不动（无 Retrying 标记属刻意差异）；Task.chunk_done 写-only 死状态裁决删除（产品零读点、TaskSnapshot 持久化不含、UI 走派生函数与三集合视图，判据沿 App.windows 先例）；登记项 supervise comp=9（调度核心连贯单元，拆分引入 7 参链违反参数链纪律）

## architect 遗留清理与枢纽常态化轮（20261205）追加

- **跨 bin 单源不需要 lib target**：base64 crate 是同包全部 bin 共用的 [dependencies]——clipboard osc52 载荷与 ezr-proxy Basic 认证的手写 RFC4648 双胞胎直接单源到 `general_purpose::STANDARD` 引擎（行为锁定 = 两侧既有 RFC4648 向量单测逐字节断言不变）。「多 bin 自包含→收敛须先立 lib target」的前提被推翻：跨 bin 代码共享零构建图变更；lib target 的唯一残余理由是测试基建迁移（见下条）。对账 CPD 216→215（退役对即 b64 双胞胎）。
- **engine↔bt 枢纽常态化登记（遗留④销项）**：形态实测与 2026-11-06 裁决完全一致——bt→engine 六处 use 全为门面契约类型（BtTunables/EngineShared/BtConnView/Evt/Throttle）；engine→bt 全内联路径（crate::bt::BtTaskCmd 命令枚举 ~15 点 + bt::engine::run spawn 入口 + TorrentMeta 字段类型）。转「既定协调枢纽模式」，护栏 = arch_check 规则 2/17（bt/engine→app/ui 禁令）；枢纽内部形态无需新规则，拆分仍属「依赖共享可变状态的长分派拆分」不安全类留给 hardender。
- **测试基建三难结构（遗留③裁决，独立施工轮执行）**：集成目标经 `#[path = "../src/..."] mod`（主导）+ include!（仅 5 处）在测试 crate 内重编译产品树——这是「窄接口纪律（规则 9/15 禁 pub）× 深度测试可见性」同时成立的唯一零代价机制。迁 lib target 三难：pub 扩面（违规则 15 精神）／内联搬移（~8000 集成测试入 src，diff 巨面）／维持 #[path]（每目标全量重编 ~4min）。裁决：维持独立施工轮；lib target 不单独落地（b64 单源化后单独落地无净收益），与测试基建迁移绑定作为施工轮第一步。
- **gen/*_stripped.rs 剥离副本的同步守卫**：副本 = 源文件去 `//!` 头的逐行镜像，`gen_fixtures_match_product_sources` 守卫（hardening_ui_backfill）强制逐行一致——改源后必须同步重生成副本（`cp src/app/clipboard.rs tests/gen/clipboard_stripped.rs` 形态）；副本由守卫锁死不是独立第二实现（与 VS15 双胞胎的本质区别），CPD 扫描域 src/ 不含 tests/ 不受其影响。

## 测试基建迁移施工轮（20261205，architect）：内联搬移落地

- **测试内联搬移的可见性判据（三案裁决）**：bin 单测上下文的可见性 ≥ 挂载集成上下文——挂载 `#[path]` 时 pub(crate) 的「crate」= 测试 crate（这正是深度可见性的真实机制），而 bin 上下文 pub(crate) = 整个 bin crate，且 main.rs 的模块声明与挂载同名同位（crate::app 路径完全同构）；模块私有项在挂载上下文本来就不可及（私有测试靠 gen 镜像背门）。因此「白盒集成测试内联到 src/」零可见性损失。lib target 方案否决：integration 经 lib 访问需 pub 扩面违规则 9/15；维持 #[path] 方案否决：每轮 12 份产品树重编 + ~6600 次收编单测重复执行。
- **不可内联的残留面 = CARGO_BIN_EXE 上下文**：`env!("CARGO_BIN_EXE_*")` 只在集成测试编译时注入——使用 fixture 服务器进程/外部二进制的测试必须留在 tests/（单元测试拿不到该 env，硬编码 target 路径破坏构建契约）。本轮把 g_appcore/g_engine 的 4 个活进程测试合并为单一 hardening_g_live 目标（1 份产品树编译 + 1 次收编重跑，替代原 2 份）。
- **gen 剥头镜像的本质 = 私有 fn 测试背门**：`include!("gen/x_stripped.rs")` 把产品文件内容拼进测试自有模块，私有 fn 经 wrapper（cols/draw_iso/clip_right/hot）暴露给套件；守卫测试逐行锁同步。镜像退役的正确姿势 = 把镜像上下文的测试 1:1 迁入对应产文件的 cfg(test) 模块（原生私有可见，桩环境/App stub 全部不再需要），守卫随之退役。剥头副本≠第二实现（守卫锁死）但它是私有可见性的拐弯杖——产文件内联后即冗余。
- **CPD 扫描域纪律（域变更对账法）**：tests/ 迁入 src/ 即进入 `pmd cpd --dir src` 扫描域——既有 tests/ 内的 fixture 相似块会「新增」成组。对账口径必须分侧：产品代码克隆组（本轮 214 ≤ 基线 215 恒等）与测试 fixture 克隆组（本轮 30 组）分开报告；跨套件 verbatim helper（stub_trickle/500/pump、mkapp、retry/json 夹具）单源化到 src/tests/support.rs 与套件本地 helper 是本轮消项手段；场景 stub 的响应形态簇（trickle/burst/cut 变体）与 eb↔mod.rs Range-mock 家族属深参数化改造，登记移交（见 handoff）。
- **共享测试支撑层的形态分类**：顺序 accept（Connection: close，stub_serve + read_request_head）与每连接线程（try_clone 读写分离，stub_per_conn + drain_request_head）是两种不可混用的骨架；stub_serve 的 handler 收 `&mut TcpStream + &str head`，连接生命周期 = 迭代末尾 drop（与显式 drop(c) 等时）；per-conn 线程形态的 after 回调须 Clone + 循环内 clone（move 进多个内层线程）。

## 树进度列真实 piece 分布修复轮（20261208，coder）：文件字节态读侧几何派生

- **BT 修改对话框文件树「下载进度」列 = done piece ∩ 文件字节范围的几何交集（读侧派生），不得用 downloaded 顺序灌满**：顺序灌满（每文件灌满 size 再灌下一文件）与 BT 乱序并行下载事实不符（操作者 bug：分块窗口可见多文件同时推进、树列却自上而下依次 100%）。正解 = UI 层用 Task 已有的 `done_blocks`（done piece 集，与分块窗口 🟩 同源）+ `bt.piece_length/files` 几何布局，逐文件求交集字节和——零引擎新事件、零协议改动。判据：**「每实体分解量」的显示分摊必须复用产生总量同一权威集合（done piece）下钻，另造分配模型（顺序/比例）必然与真实分布漂移**（同族判据：D107 x/y 与网格同源、20261204 分块计数按覆盖集派生）。
- **Σ 文件值 == 任务 downloaded 恒等（对账口径单点）**：引擎 `downloaded = recompute_downloaded = Σ done piece 的 selected_bytes_of_piece`（= piece ∩ 选中文件），树列逐文件 = 同一 write_plan 几何按文件下钻 → 逐帧 Σ 恒等 downloaded，无需对账修正逻辑；未选文件恒 0 由「未选不落盘」（write_plan 只写选中文件）自然保证，显示层再显式短路（未选 → 0）。目录行 = 子树文件合计（渲染层路径前缀聚合不变）。
- **实现要点**：`done_blocks` 是 HashSet 迭代产出（无序），分摊前 clone+sort+dedup 后用 `partition_point` 取每文件 piece 区间 [p0, p1] 的连续段（O(D log D + Σ文件跨度)，禁 done 集线性扫描——pieces.rs 二分护栏同源）；piece ∩ 文件贡献 = `min(p_end, f_end).saturating_sub(max(p_start, f_start))`，p1 由 `(end-1)/pl` 收口（size>0 守卫）。

## 目录行进度选中集聚合轮（20261208 第二轮，coder）：未选文件剔出目录聚合分子分母

- **BT 树目录行进度 = Σ 选中文件已下载 ÷ Σ 选中文件 size（未选完全剔除），不是 ÷ 子树全部 size**：渲染层目录行旧分母用 BtNode.size（bt_sync_dir_states 子树全部合计，含未选）——未选文件贡献 0 到分子但贡献 size 到分母，选中文件全满目录仍被稀释（fixture tor = 5/12 = 41.7%，永远到不了 100%；操作者 20261208 第二条 bug 指令）。权威算法 = qBittorrent content panel `TorrentContentModelFolder::recalculateProgress()`：Ignored 优先级子项 `continue` 剔除（不进分子也不进分母）、目录 progress = Σ(子项 progress × 子项 size) ÷ Σ 子项 size、tSize==0 → progress 1.0（无可下载内容的目录 = 完整）。ezr 等价实现：分子 dir_dl（prog_map 前缀和，未选恒 0 天然只含选中字节）、分母新增 app 层 `Dialog::bt_dir_selected_size(path)`（bt_prog_files 快照 selected 前缀和），渲染层空分母臂 → 1.0（与既有 n.size==0 臂合流）。
- **目录行分母与任务行 downloaded% 分母同源（选中集）**：BT 任务 size 落盘 = `files.filter(selected).map(size).sum()`（dlg_confirm_add_bt）——修后根目录行（子树覆盖全部文件时）恒等任务行百分数，QA-MB-14「根目录行 == 任务行百分数」不变式在新口径下保持。size 列仍显子树全部合计（BtNode.size 不动；qBt Size 列同口径：Size 反映目录内容、Progress 反映要下部分的进度）。
- **目录聚合分母放 app 层而非渲染层闭包**：纯快照函数（bt_prog_files 前缀和）可 bin 单测直测（3 测：选中集剔除/快照免疫/全未选零分母），渲染层仅消费——沿「确定性判别下沉产品单测」纪律；分母基准 = 打开时快照勾选态，与文件行 D109②「勾选编辑不影响列值」同源（对话框内取消勾选不改快照 → 目录分母冻结）。

## ezr-demo 树进度列两轮改判同构轮（20261208 第三轮，specifier）：模拟器约束下的同构口径

- **demo 的 BT done piece 是前缀连续（chunk_done 计数 + 网格 take(x) 填充），无 per-piece 乱序集合**——树进度列「几何交集」在 demo 的同构落点 = 算法形态同构（从 chunk_done 派生前缀 done 集、逐文件 done piece 覆盖 ∩ 文件字节范围，交集算术与产品 bt_progress_map 逐字对应），模拟约束下结果与旧灌满形态一致属演示数据性质而非语义偏差；Σ 文件值 = chunk_done × piece（不含 inflight partial，与产品 recompute_downloaded 同构口径），demo 任务行 downloaded = chunk_done×piece + inflight（sim.rs 既有行为，在传瞬间树列 Σ ≤ 任务行百分数的微小差是 demo 与产品 downloaded 语义的既有差异，树列只锚 done piece 不随其漂移）。
- **demo 同构改动面 = 数据函数 + 渲染聚合 + 守卫测试三层**：bt_progress_map 重写（交集算术）、渲染层 dir_sel_size 选中集分母 + 分母 0 → 1.0 空分母臂、ui 测试从 downloaded 驱动改 chunk_done 驱动（bt_progress_map_follows_done_piece_distribution：chunk_done=1 断言交集 + chunk_done=0/downloaded=任意 断言磁盘态免疫）+ 渲染测试 chunk_done 钳制总块数全满确定化（演示任务分布随机，any(100.0%) 断言在全满注入下才确定性成立）。
- **demo 按钮裁剪臂死分支与产品同构同形态**：[全选]/[全不选] x 坐标裁剪分支在 demo ui/dialogs.rs 存在与 ezr 已删分支同款形态，同一守卫算术（inner.width < 30 早退下 all_x ≥ inner.x + 12 > box_x + 1）证明不可达，同构删除——镜像死分支复核判据 = 同守卫 + 同布局算术（demo 与 ezr 布局参数一致时可直接引用产品轮证明）。

## architect 收敛裁决轮（20261208，six-pack/architect）追加
- **测试夹具跨层单源化三步法（torrent 夹具判例，CPD rust 244→239 净减 5 族零新增）**：①字节级单源落 `tests/support`（`write_announce_list_torrent(dir, name, Option<&[(&str,u64)]>)` 双形态参数覆盖单文件/多文件两个字节族，文件清单规格同步单源 `TORRENT_FILES`）；②高频调用点保留本地薄委托（bt_dialog 44 调用点零扰动，CPD 克隆族随函数体单源化即刻消除——委托体 1 行不再与任何副本成对）；③同 idiom 低阈值孪生（parse_at 4 行级）一并收编，不因低于 min-tokens 而留尾巴。
- **bt_dialog 两文件变异点 >100 裁决维持不拆（175/182，沿前三轮判例）**：密度带内（0.18–0.23/行产品区）、无接口收窄收益、拆分触及全模块签名与 pub(super) 链（`impl Dialog/App` 多块 + 长分派键路由属 SKILL 不安全类）；收益仅兑现在 hardender `--file` 分块（可选节点默认链不含，操作者 20261109 裁决）——登记更新为「hardender 消费面就绪」口径：单文件点数 <250 一次 `--list --file` 可扫，拆分收益评估归 hardender 开工时。
- **CRAP 收敛裁决四分法（TOP4 热点全部落账，ACTIONABLE 107→105）**：①交互层弹窗路由（mouse.rs:178 on_mouse_trackers）rust.md TestBackend+on_mouse 判例单测可开 → 6+1 真实事件路径测试收敛至 REG(cov=1)（77.09→12.00）；②线协议状态机（ezr-proxy.rs:271 handle_socks5）环回桩客户端分段截断收敛至写误臂地板（74.35→26.04，cov 0.962）；③webrtc 信令 IO 编排（trackpool.rs:413 ws_prepare_offers）决策核心已单源 plan_offer_targets、残余 comp 全是 IO 错误臂 → 维持登记（集成覆盖 g_live ws 场景）；④引擎事件臂（bt/engine/mod.rs:281）→ 维持登记（supervise 0.8316 同判例：覆盖主体在集成目标）。
- **Dialog 测试构造单点化**：测试区 Dialog 24 字段字面量统一改 `Dialog::blank()` 基 + 字段覆盖（blank 是产品构造器，与手写字面量逐字段恒等——ck_type/ck_sel 的 CK_NONE=0 与测试期望同值），混合克隆组（g_appcore↔ui/mod.rs tok90）即刻消除；bt_dialog 新测试前置序落 5 件成组夹具（modify_selected / modify_selected_with_progress / seeded_modify_selected / open_add_dialog_only_b_selected / dialog_edit_toggle_sub_a），立夹具判据 = 消费点 ≥2，单消费点的个性化前置序留在测试体内。

## 通用滚动条垂直最低高度与「小盒 + 滚动条」需求（20261209 Cookies 轮）
- 现象：Cookies 盒外框 5 行（边框标题 2 + 可视内容 3）内，内容超 3 行时垂直滚动条
  静默不渲染——`scrollbar::render` 的 `min_len`（垂直 6 行）判 `span_ok` 失败直接跳过，
  非组件损坏。
- 处置：垂直 `min_len` 6 → 5 放行一处。5 行几何自洽：head ↑ = 首内容行、track 1 行
  居中（track_len = h − 4）、tail ↓ = 末内容行；≥6 行视图与水平条渲染不变（h=6 时
  track_len 2 与原值一致，仅 h=5 从「无」变「有」——放行只影响此前渲染空白的形态）。
- 根因/纪律：`min_len` 是「head + 2 轨道 + tail」的保守下限，任何「小盒 + 滚动条」
  需求先核对组件 `min_len` 与目标盒高——盒高 < min_len 时滚动条静默消失，表象是
  「需求没实现」，实为布局常量门槛。

## HTTP 对话框加字段的九处顺延锚点清单（20261209 Cookies 轮实例）
- 加一个字段（如 Cookies）不止改 struct：①nfocus（键层焦点环长度）；②enter 路由
  按钮臂序号；③char 路由字段臂；④text_backspace 臂；⑤dlg_activate 按钮映射；
  ⑥下拉 Tab/BackTab 跳转目标序号；⑦渲染层按钮 vec idx；⑧field_rects/热区推送；
  ⑨键层多行输入 focused 分支（direction/Home/End/Delete/Enter-ALT/paste）。
  漏改任何一处即按钮映射漂移（v1.70 D110 同病根因族）；锚点清单按此核对一遍为
  加字段轮的固定收口动作。

## 请求级任务上下文头的单点装配模式（20261209 coder Cookies 轮）
- 需求「任务级 Cookie 头随全部 HTTP 请求携带」的装配面收口为单点：TaskSpec 加
  `cookies` 字段 → build_hub 透传 Hub.cookies → `identity_get` 三参化（空串 =
  不加头）。探测（probe_once 三处调用点）与分段数据（worker request()）两类
  请求面共用 identity_get；FR-05-04 原地重试与端点改道后的重请求走同一
  request()，天然覆盖，无需逐路径加头。
- 收口纪律：后续再加「请求级任务上下文头」（如 Referer、Range 策略外的自定义
  头）沿同一模式——spec 字段 + Hub 透传 + identity_get 单点，禁止在调用点各自
  拼 builder（漏改一处即该请求面裸奔）。

## 5 行滚动条 =「展示 + 滚轮」面，hit() 门槛不动（20261209 coder Cookies 轮）
- min_span_ok 垂直 6→5 放行后，`hit()` 的 `track_len() < 2 → None` 门槛保持
  不变：h=5 时 track_len=1、travel=0 → 箭头/轨道/滑块拖拽命中静默无响应，可用
  面 = 渲染展示 + 滚轮滚动（滚轮走 dlg_cookies_area 命中不经 hit()）。
- 这是 demo 镜像同款语义（D112「min_len 一处放行」口径，PTY 18 项验证过）；
  若未来要求 5 行盒可拖拽，需另案动 hit()/track 几何（改动面 = scrollbar 核心，
  波及全部 ≥6 行视图回归），不属加字段轮。

## 滚动条可交互门槛 = 盒高 ≥ 6（20261209 滚动条交互修复轮，取代「5 行 = 展示 + 滚轮」口径）
- 现象：Cookies 盒外框 5 行时滚动条箭头点击无响应、滑块视觉冻结——h=5 → track_len=1
  < 2 → `hit()` 设计性静默，且 travel=0 → thumb_pos 恒 0，滚轮滚动后滑块也不动，
  「展示 + 滚轮」面在用户视角等同「滚动条坏了」。
- 处置：盒高 5 → 6（操作者授权 +1 行，可视 3 → 4 行），track_len=1 → 2：hit() 恢复
  （Head/Tail/Track/Thumb 全命中）、travel ≥ 1 滑块可动，对话框 74×18/74×16 →
  74×19/74×17、min_h 16/14 → 17/15 同步。「5 行 = 展示 + 滚轮」条目就此销案。
- 根因/纪律：「需要可交互的滚动条」与「盒高」是硬联动——hit 门槛 track_len ≥ 2
  加上两行箭头 ⇒ 外框至少 6 行；需求方提出「滚动条可点」时先核对盒高，盒高不足
  时加 1 行是唯一不触碰 scrollbar 核心的解（动 hit()/track 几何会波及全部 ≥6 行
  视图回归，禁止为单盒特判）。
- 值语义分层判例（同轮）：输入框原文保留（MultiLineBuf::text() = set_text 的逆，
  \n 连接逐字往返，不去行、不加分号）与线上合法头归一（引擎 identity_get 装配点
  按 \n 分行、行 trim、去空行、"; " 连接，空串/非法 HeaderValue 不发头）必须分层
  ——变换塞进输入框会改写用户原文（回显即穿帮），塞进每个请求调用点会裸奔；
  装配点归一兼修 HeaderValue 非法值 panic 风险（from_str().ok() 兜底）。

## 视口跟随只在真实光标移动时武装（20261209 视口回拽修复轮）
- 现象：cookies 盒手动滚离光标后，按一下已在边缘的方向键（或无物可删的退格/删除、
  已在框首尾的 Home/End），视口被瞬间拽回光标处——用户视角即「向下滚动被自动回滚」。
- 根因：`MultiLineBuf` 的 `up/down/left/right/backspace/delete/to_first/to_last`
  在操作前无条件 `follow = true`，边缘空操作（光标没动）也重新武装跟随；下一帧渲染
  消费 follow 时 `scroll_follow` 把视口拉回光标。另一处：`set_text`（对话框预填）
  留「光标在缓冲末 + 视口在首行」的不一致态，光标不可见，正是「光标在最后一行而
  滚动条停留第一行」的观感来源。
- 处置（ezr 与 ezr-demo 同构）：①光标类操作只在真实改变光标/缓冲时武装跟随——
  up/down/to_first/to_last 先做边缘判定再置 follow，backspace/delete/left/right
  用前后状态对比（row、lines.len()、cursor、len_chars）判定；②`set_text` 光标落
  缓冲首 (0,0)、视口留首行——打开即「光标可见 + 视口一致」（命令窗打开态同构）；
  ③`focus_field` 落点 = `to_last()`（缓冲末，保追加/尾部退格约定）+ 显式
  `follow = true`（显式聚焦即露出光标）——预填后 tab 进入仍到缓冲末，追加语义不变。
- 纪律：follow 的语义 = 「光标动了，视口去看它」，不是「发生了输入事件」；滚动类
  操作解除跟随、空操作不武装跟随，两者合起来视口才不被程序拽动。点击定位
  （click_at）与粘贴（insert_str）总是真实改变光标/内容，保持无条件武装。

## 产品写测试读字段/方法的三态处置与镜像保真清理（cleaner 20261209 轮）
- **三态处置**（dead_code allow 取证后的终态分流）：①全仓零引用 → 删除；
  ②仅 cfg(test) 引用（加固杀伤断言的观察面）→ `#[cfg(test)]` 转换——非测试构建
  整体剥离，生产二进制零负担而测试可见性不变，是 allow(dead_code) 的结构化替代；
  ③产品写/测试读的字段（BtSpec.source：make_bt_spec 注入 t.url、engine 测试断言
  「BT 启动必须携带种子来源」）→ allow 承重保留，字段即测试契约面。
- **镜像保真清理**：ezr-demo 与产品 ezr 的同构面清理前先对照产品——
  demo 的 Protocol::Ftp/ScrollbarMode::Horizontal 在产品枚举中无对照且永不构造
  （连 match 臂都是不可达形态），删除变体即恢复镜像一致；反向（产品有而 demo 无）
  不在本轮范围。supports_pieces 的 `!matches!(Ftp) && resumable` 恒等 resumable、
  has_horizontal 的 Horizontal 臂恒空——不可达形态清理与产品逐字对齐。

## 变异加固轮（20261209，six-pack/hardender）追加
- **绝对窗回拨杀常量突变**：既有 decay 测试用 `l.at -= DECAY` 相对回拨，对 DECAY 常量值不敏感（`*`→`+`/`/` 突变恒等存活）——杀灭用例必须**绝对窗回拨**（`at -= Duration::from_secs(100)`，落在突变窗 70s 与原窗 600s 之间的判别带）+ 断言仍存活；相对回拨的既有测试是常量钉扎盲区的高发形态。
- **等价论证新增三类（附失效条件）**：①等值赋值恒等（`>`→`>=`：working==cap 时赋值写入同值，状态恒等；失效条件 = cap 赋值获得可观察副作用）；②位域不相交恒等（hex20 `|`↔`^`：hi<<4 占 bits4-7 与 lo 占 bits0-3 恒不相交；rand_u32 `^`↔`|`：nanos<2^30 与 n<<32≥2^32 恒不相交——数学恒等，失效条件 = 位域布局改变）；③PRNG 混入无观察面（rand_u32 的 `>>`/`^=` 混入改形：消费方（txid/conn_id）仅经 tracker 回显镜像比对，输出值域与逐调用变异性质不变；失效条件 = 统计性质断言或 txid 唯一性契约进入规格）。
- **UDP 长度守卫的 panic-差分杀灭法**：`len < N` 守卫的 `==`/`<=` 突变以 panic 差异观察——`==` 突变放走 len<N-1 载荷致后续切片越界 panic、`<=` 突变误杀 len==N 合法载荷；一测双断言（合法 N 字节 → Ok + len<N 载荷 → Err 非 panic）双杀。
- **真实时钟退避表测试**：tokio 假时钟（start_paused）下重试梯不可观察——退避倍增 schedule 用真实时钟 + 静默对端 + 时窗断言（base=2s retries=1 → 原始 6s，窗 [5,7]s：`==` 突变 8s/`<` 4s/`>=` 12s 全窗外出局）；窗宽以 ±1s 余量钉住。
- **加固测试 helper 单源化**：ws 本地夹具脚手架（bind→accept→accept_async）在既有 round-trip 测试与新 close-frame 测试间构成 8 行/81 token 克隆——提取 `ws_setup()`（返回 url + 升级流 JoinHandle，accept 独立任务内完成）后克隆归零，CPD 277→276 回登记基线；既有测试零触碰。

## 空闲驱逐与 leech 封禁窗的判据冲突（QA 终验轮 20261210 产品修复）
- **现象**：D67 leech 自动封禁（up≥1MiB 且 down<64KiB 且存活≥120s）在下载态不可达——
  纯吸血 peer 的 `cum_down` 恒零，旧空闲判定只看 cum_down → 60s 闲置驱逐必然先于
  120s 封禁窗；做种态又被规格豁免（做种无私上传合法）→ 判据为死代码，FR-02-30
  头牌行为在真实集成下从未发生（单测隔离通过、集成不可达）。
- **处置**：空闲判定改**双向流量冻结**（`refresh_idle`/`idle_evict_due` 同时看
  cum_down 与 cum_up——正在被我方服务的连接不判空闲），`idle_eviction_secs=60` 与
  D67 三参均不动；契约单测 `upload_served_peer_not_idle_evicted` 锁定（持续拉取不置换 +
  双向冻结 60s 才置换），原「零进账 60s 置换」测试语义保持。
- **修复方向裁决**：规格（Gherkin 场景 01）明言封禁应发生，产品改判据定义向规格对齐
  而非改规格——闲置驱逐的意图（替换不供数据的死连接）在双向口径下反而更精确。
- **连带效应**：修复后 60s 驱逐不再吃掉「被服务中的吸血 peer」——leech 存活至 120s
  命中封禁（toast + 名单 + 断连），反吸血从「静默驱逐」升级为「可观察问责」。

## 遗留清理轮（20261210，specifier）追加：单流热切跳过前缀语义与规格文档同步纪律
- **单流降级端点热切 = 弃旧换新 + 跳过已落盘前缀（D108）的设计依据**：分段路径端点改道（ep_reroute）能保进度是因为 Range 可从 cursor 续传；单流降级（无长度/NoRanges 收口）没有 Range 面，重请求只能是完整 GET——保进度换端点的唯一形态 = 新响应体自字节 0 起「读而不写」跳过已落盘前缀再续写。**跳过字节必须不付限速、不计速度**（限速仅按新落盘字节计费）：否则限速开启时跳过 pos 字节要按 pos/limit 卡秒级到分钟级，热切反而变成停顿。跳过量以「当时已落盘字节数」为准，跳过/收流期再次热切以最新端点重发——不引入引擎内重试梯（单流连接数恒 1，无 others-working 分支，重发失败走任务级失败 + auto_retry 应用层接管）。
- **规格文档「头部注记已同步」≠「正文行已改」——同步修订必须逐行 rg 旧口径词**：v1.52/v1.40 两轮 Cookies 同步只改了新增行（QA-01-22/QA-MT-11），QA-01-01/18/QA-MT-01 的正文几何行停在 74×13/74×11 两代以前；v1.65/D97① 退役键同步只改了 runner 与 feature，qa/12 QA-RC-07/08 正文行仍写 block_size_http/throttle_burst_secs、qa/01-persistence QA-PC-05 正文行仍写「退役，不执行」（runner v1.66 已恢复实跑）。收口动作：每轮同步修订后对旧口径词做全文 rg（旧几何值如 74×13、退役键名、旧 toast 文案），命中正文行即同步——头部注记只是声明，正文行才是下游读到的口径。
- **退役留空场景的恢复选内容判别法（D109）**：恢复 ≠ 复活旧内容——slot 新内容取「现行规格有行为、QA 零覆盖」的缺口面（qa/13 无长度臂、恢复遇 norange 不可保臂），且与原 slot 主题同族（HT-12 原引擎形态面 → 单流形态面；HT-13b 原调度模式面 → 恢复路径键语义已由 QA-RC-07 承载故不重复承载）；已由其他用例承载的语义（B 类快照）不得在新 slot 重复——恢复是覆盖缺口收口，不是用例数填充。runner 侧先行恢复而 feature/qa 文档行滞后的（PC-05），追认同步也属本判别法的适用面。

## D108 单流降级端点热切实现要点（20261210 coder 遗留清理轮）
- **端点值比较门**：run_single 的 Reconfigure 臂在 tuners.apply 前后各取 ep 快照比较，值不变不重发（同 QA-MT-03 语义；watch::send 不去重，值比较门必须自建）。换装 = `Pin::set(single_stream(&hub, resp, stop, skip))`，skip = hub.single_pos（单流已落盘字节数）。
- **回退臂分频器**：seg_to_flow 的 NoRanges 回退以 `hub.reroute_guard_hot()` 分频——热（端点热切级联，Gate::Ep 已 mark_reroute）= 以 planner.downloaded() 为 skip 续写（进度保留，QA-HT-21 单调不减判据）；冷（resume 入口回退，HT-13b）= skip=0 从头下载（既有 v1.66 语义不变）。热回退的校验面：probe 应答过 single_reissue_changed（ETag/LM/长度不符 → FileChanged，跳过前缀前必须验身份）。
- **跳过段实现形态**：single_stream 单读循环内以 to_skip 计数吸收（chunk 跨越 skip 边界的尾段切片续写），跳过字节不付限速、不写盘、不动 conn done 与 hub.received——单流速度=conn done 增量派生，故「不计速度」由不触碰计数面自然成立。
- **回退/重建连接行必须带几何**：应用侧 conn_phase 由 cap(end−start) 与 cum 派生（cap=0∧done=0 → Closed → 并发面板隐藏该行）——回退臂重置连接行必须写 start=0/end=hub.size/done=已落盘字节数，零几何 Connecting 行 UI 不可见（QA-HT-21「连接行 1 保持」判据的隐形坑：引擎事件序列正确而面板恒空）。
- **重发请求面**：single_reissue = identity_get + hub.client()（ep watch 最新端点）+ cancellable，无 Range 头；应答分类同 §3（web page / 429|503 Throttled / Status / 校验器或长度不符 FileChanged）；重发失败且任务未停 = SingleEnd::Failed（auto_retry 应用层接管），停止中 = Stopped（暂停臂语义保持）。

## fixture 注入层三源归一与 closed 事件独立文件（20261210 coder 轮）
- **FileMode 三源**：no_length = streamy 前缀 ∪ chunked- 前缀；ignore_range = ?norange 参数 ∪ norange- 文件名前缀 ∪ `<root>/<name>.norange` marker（每请求 stat）——同 URL 运行期模式切换零服务端状态，QA-HT-13b 的模式切换由套件写/删 marker 驱动。
- **closed 事件独立文件**：emit 返回 EmitEnd（PeerClosed = 对客户端写失败，含断传 shutdown 正常完成不计）→ handle 落 `<log>.closed.jsonl`（method=CLOSE + event=closed）——在传体弃置的可观察证据链：ezr 弃 body → reqwest FIN → ezr-proxy copy_bidirectional 退出 → fixture 写失败落行。**绝不可混入主请求日志**：既有套件以 range=None 行计数作判据（QA-HT-15 probes==2 族），CLOSE 行的 range=null/status=0 会污染全部行计数断言——「请求形态日志唯一事实来源」契约靠分文件保持字节不变。

## D108 单流热切清理（20261211 cleaner 轮）
- **死参数删除**：`run_single` 的 `_total: Option<u64>` 全仓零读取（下划线命名即未用证据），三调用点同步移除；行为零变化由 bin 1535P/0F + g_live 1101P/0F 背书。
- **run_single 收口拆分**：尾部 `match end` 抽 `single_flow(&Hub, SingleEnd, Option<bool>) -> Flow`（Done/Stopped/Cancelled/Paused/Failed 四臂）；重发 Err 的 stopped/failed 判定抽 `reissue_end`——`break if` 内联形态改为函数返回，comp 8→5。
- **重发应答分类抽 `reissue_rejection` + `status_fault`**：`reissue_rejection` 保网页/状态/文件变更三检查（comp 6），`status_fault` 保 429|503 Throttled 与其余 Status 两臂（comp 3）；`single_reissue` 主体只剩发请求与分类转译（comp 4）。新代码全部 CRAP ≤6（status_fault/reissue_rejection/reissue_end/single_flow 均 cov=1 → REG）。
- **进度事件单源**：`single_progress_evt(hub)` 供 seg_to_flow 热回退与 single_reissue 共用（原两处手写 Evt::Progress，conns 锁 + single_pos 读重复）；两处均先 store single_pos 再 emit，语义等价。

## architect 遗留清理轮（20261211，six-pack/architect）追加
- **cleaner 交接三建议面裁决**：①flow.rs 边界复核通过——single_flow/reissue_end/reissue_rejection/status_fault 四个小函数全部留在 download 子树内（私有/pub(super)，arch_check 规则 9/15 全绿）；single_progress_evt 与分段 progress_evt 是两种语义（single_pos+空段 vs planner+held+段表）非克隆，不合流。②download.rs 152 / dialogs.rs 111 变异点 >100 维持不拆（沿 20261208 收敛裁决轮判例：密度 0.17/0.09 点/行产品区带内、拆分触及共享可变状态长分派属 SKILL 不安全类），登记更新为「hardender --file 消费面就绪」。③run_single 契约复核干净——`_total` 删除后签名 (launch, hub, body)，skip 语义单源 hub.single_pos（入口 skip0 与热切重发 skip 同源），bin/g_live 全绿背书。
- **测试专用门面 re-export 三级链**：engine 私有嵌套子树内的纯函数（headers.rs 的 cookie_header_value/parse_content_range）对 crate 根属性测试模块的可达性 = 三级 cfg(test) re-export（定义处升 pub(crate)（私有模块内不外泄，rust.md 门面 re-export 条款）→ download.rs → supervisor/mod.rs → engine/mod.rs 逐级 `#[cfg(test)] pub(crate) use` → property_tests.rs 引用 `crate::engine::{..}`）；每级 cfg(test) 门控，产品构建零 API 增量。跨"私有 mod 嵌套"场景时按层级逐级转发，单级 re-export 会因可见性不足以越权（E0364）。
- **属性测试 94=92+2**：cookie 装配归一幂等（join("\n") → cookie_header_value → 再归一恒等 + 分段全非空——装配点单源契约的属性化）+ Content-Range 往返（bytes a-b/total 与 * 形态 parse 回三元组恒等——分段恢复探测的解析契约；域限 2^40 且 saturating_add 防溢出）。
- **文档计数陈旧修正（产物卫生）**：README 的绝对计数（1305 测/10 规则/9 套）随轮次漂移必陈旧——文档写构成不写瞬时计数（「20 规则」「22 套」为结构面；测试计数退役为"见 handoff"）；arch_check.sh 头注「十四条」→「二十条」与规则数对齐。
- **度量恒等账**：CRAP ACTIONABLE 104=104（行覆盖 47410/49513=95.8%，vs 基线 47411 差 -1 行属测量熵 ±1）；CPD 261=261（PMD 7.30.0 A/B：worktree vs HEAD）；变异点 7142=7142（flow.rs 82 / download.rs 152 / dialogs.rs 111 恒等——可见性变更与 cfg(test) re-export 不产生变异点，property_tests.rs 不入扫描域）。

## demo 范围与注释清零裁决（20261213-2，操作者钦定，six-pack/QA 执行）
- **demo 永久豁免 six-pack 各角色处理（操作者 20261213 裁决，含 hardender）**：变异存活（demo 955）按原型夹具范围维持，20261209 轮登记的「回补触发 = demo 契约升级为交付物」条款**废止**——demo 不因任何后续契约状态变化进入 six-pack 处理链。demo 的守卫测试（cargo test 族）照常可跑（107P/0F），豁免的是加固/评审等角色加工，不是可运行性。
- **demo 注释清零（操作者授权轮，宪法「源文件零注释」延伸到 ezr-demo）**：剥离范围 = src/**/*.rs + scripts/*.py（Cargo.lock 头注属工具自管理 stamp 豁免、Cargo.toml 本无注释、docs/README 是文档非注释不入范围）；剥离量 1000 全行 + 135 行内截（40 文件）。normalize_cookies 的文档注释漂移（描述旧「原文保留」行为、代码已归一）即当年登记的越界观察本体，随清零关闭。
- **demo 与产品的同构面纪律不受清零影响**：抄写 ezr-demo 组件时键路由层成对接入、D 系钦定值 demo 镜像同步等既有条款照旧——demo 仍是产品 UI 的镜像参照，只是不再作为加固对象。

## phase-03 磁力元数据实网缺陷轮（20261215，six-pack/coder）追加
- **tokio::select! 分支内禁用 std 阻塞 recv**：现象——磁力元数据会话窗口「无动静」（无 Progress、不拨号）；根因——session_loop 在 select! 分支里用 `tokio::task::block_in_place(|| std_recv.recv())`，poll 到该分支即阻塞 worker 线程直到 DHT/LSD 通道来消息，tick/tracker/hint 各分支全部饿死，节拍（400ms 进度、100ms tick）冻结；处置——std 通道经 `tokio::task::spawn_blocking` 桥接为 tokio channel（沿 engine `subscribe_discovery_dht` 既有口径），主循环改 100ms tick 驱动 + `try_recv` 排水（DhtHandle/LsdHandle 的 subscribe 同步改 sink 直传，删除 reply 回执阻塞 ≤2s 的形态）。**判据：async 上下文里的 std::sync::mpsc recv 一律桥接或 try_recv，不得进入 select! 分支**。
- **会话拨号槽位必须显式释放 + 每 peer 重试上限 + 单连接总期限**：现象——DHT 找到候选、拨满 8 个后窗口永久停摆；根因——`conns_active` 只在 spawn 时 `+=1`，pull 任务完成结果被 `let _ = ok` 丢弃，计数永不回收（`saturating_sub(0)` 空转），free=0 后再无拨号，且 pull_from_peer 的 read_msg 无期限（僵死 peer 永占槽）；处置——SessionCore{candidates, in_flight, attempts} 共享锁态，dial 时登记 in_flight+attempts，任务完成回调释放 in_flight 并按 attempts<3 回灌候选，pull 包 `tokio::time::timeout(PULL_DEADLINE_SECS=45)`；回归测试 = 8 个拒绝端口 + 1 个活 seeder，断言 Ready 必达（旧实现必超时）。
- **DhtHandle UDP bind 失败不得静默存活**：现象——配置固定 listen_port 被占（如与 qBt 同机）时 DHT 全哑但 handle 照常返回；根因——`StdUdp::bind(..).ok()` 吞错后 sock=None 照发任务；处置——v4 bind 失败回退随机口并产出警告串（DhtHandle::start 返回 (Option, Vec<String>)，engine 汇入 startup_warnings → toast），v4/v6 双失败返回 None + 「DHT 已停用」；**IPv6 绑定失败属常态（无 v6 主机/沙箱），静默停用不告警**——否则启动 toast 打乱既有事件序断言（g_throttle_err 实证）。
- **DHT bootstrap 一次性不自愈**：现象——启动时引导失败（DNS 抖动/离线）后路由表永久空、订阅查找零候选；处置——start_lookup 时表空即重引导（subscribe 即时触发）+ on_tick 表空且距上次引导 ≥15s（BOOTSTRAP_RETRY_SECS）周期重试；引导成功（表非空）后周期臂自然停。
- **磁力元数据窗口状态行分片口径与 demo 对齐**：demo 显示「元数据 k/n 分片」n=分片数；产品旧态显示 pieces/total（total=metadata_size 字节数）——量纲错配。显示层换算 n_pieces = total.div_ceil(METADATA_PIECE_LEN)，进度条 filled = bar_w × pieces / n_pieces（整数除法，n=0 → 0），存储层 meta_total 保持字节语义不变。

## phase-03 磁力实网缺陷三轮（20261215 三轮，six-pack/coder）追加
- **KRPC pending 超时窗口必须与响应处理同生命周期**：现象——实网磁力「一点动静也没有」（nodes 卡 1→10 后 q_out 每 5s 只剩 tick ping，get_peers 递归死掉）；根因——`pending.retain` 在 1s（SHORT_TIMEOUT）到 15s（MAIN_TIMEOUT）区间直接移除条目，迟到响应在 `on_response` 因 `pending.remove(&tid)` 返回 None 而整体早退（nodes/values 全丢），且 `timed_out` 分支永远走不到（条目 1s 已被清）→ `pending_count` 只增不减 → lookup 永不收敛、永不重启、不再发查询；实网复现测试：修复前 nodes=10 卡死 90s，修复后 79 节点、15773 查询/8663 响应、646 万条 peer 提示。处置——retain 只按 MAIN_TIMEOUT_SECS(15s) 清理；`send_query` 返回 bool，`drive_lookup` 仅对实际发出的查询 `pending_count += 1`（send 失败不泄漏计数）。**判据：任何响应簿记的丢弃窗口不得短于协议应答的实际延迟分布；迟到响应按事务 id 正常处理**。
- **bencode 解码不得强制字典序（实网互操作）**：现象——握手成功但扩展握手解析失败（诊断捕获 `d1:md6:ut_pexi1e11:ut_metadatai2ee1:pi31884ee`，err=字典键未按字典序），从不发 ut_metadata 请求，peer 断线；根因——`decode_inner_at` 字典分支要求键严格递增，而 Transmission 2.21 真机扩展握手 m 字典按插入序（ut_pex 先于 ut_metadata，非字节序）；处置——键序任意合法、同键后者覆盖（libtorrent bdecoder 口径），单测锁定任意序/同键覆盖两形态。**判据：线路协议解码器按「宽容接收」实现，规格严格性只用于生成侧（encode 恒有序）**。
- **BEP9 拉取不得等待 metadata_size**：现象——扩展握手解析修复后仍 180s 零分片（conns=8、pieces=0）；根因——真实 peer（同为磁力客户端）扩展握手常不带 metadata_size（诊断实拍 metadata_size=None），旧实现要求 `(metadata_size, ut_id)` 齐备才发请求 → 永不请求 → 槽位挂满 45s 总期限；处置——ut_id 已知即探 `Request(piece 0)`，total_size 随首片 Data 帧回填（FR-03-03③「total_size 随首片校验」的规格口径），Reject → 立刻换 peer；本地 seeder 无 metadata_size 形态回归测试锁定。**判据：peer 能力探针（probe）先行，能力参数可从响应侧学得**。
- **DHT bootstrap 用 find_node 且解析全部地址**：ping 响应不含 nodes（引导表只能等 get_peers 慢速生长）；libtorrent 引导 = find_node(自身 node id) 直接回填表；`to_socket_addrs` 只取第一个 A 记录在 DNS 污染/死 IP 环境全军覆没（沙箱实测 router.bittorrent.com/utorrent.com 首地址不可达），逐地址尝试提高引导成功率。
- **磁力会话桥接与进程退出三层修复**：①元数据窗口内 q/Q 被吞（on_meta_key 只认 Esc）——用户按 q 无反应即「进程不回终端」的体感；FR-03-03⑦/17-feature-05 本就要求「会话期间 Q 优雅退出」，q/Q 现设 quit 旗标（Esc 仍关窗）。②退出链死锁：App::shutdown 不终止磁力会话 → session_loop 任务永久持 DhtHandle → DhtService 永不退 → spawn_blocking 的 `raw.recv()` 桥永不结束 → tokio Runtime drop 等阻塞任务死锁；处置——App::shutdown 先 `close_magnet_meta`（abort+unsubscribe），DHT/LSD 桥改 `recv_timeout(200ms)` + abort 旗标轮询（断开/中止两路都能退出）。③兜底——main 用 `rt.shutdown_timeout(5s)` 替代裸 drop，任何残余阻塞线程 5s 后进程必退；PTY 实测四场景（无磁力 q / Esc+q / 窗口内 q / 窗口内 Ctrl+C）全部 ≤1s 退出。**判据：tokio Runtime drop 会等待全部 spawn_blocking 任务，凡是「std 通道 recv 桥」必须有断开与中止两条退出路径，且进程级用 shutdown_timeout 兜底**。
- **实网 live 测试三件套（#[ignore]，可出网沙箱可跑）**：`bt::dht::tests::live_real_network_dht_peer_discovery`（DHT 引导/查找/peer 提示打印）、`bt::metasession::tests::live_real_network_magnet_metadata_session`（真实磁力全链路到 READY + sha1 对账）、`live_peer_wire_diagnostic`（逐 peer connect/握手/扩展握手/分片请求全程打印，含已知可达 seedbox 直连项）；`cargo test --bin ezr <名> -- --ignored --nocapture` 运行。实网复现判据链：pending 修复前 90s 零 peer 提示、修复后 5s 内首批 peers；全链路 48.8s READY（沙箱大量 peer 不可达的劣化环境）。

## phase-03 DHT 查找算法移植 qBt/libtorrent traversal_algorithm（20261215 四轮，six-pack/coder）追加
- **Kademlia 迭代查找必须维护按 XOR 距离有序的结果集**：现象——DHT 找到 x 个 peer 后不变、元数据始终不下载，对标 qBt 秒下载；根因——旧 LookupState.candidates 是 Vec 无序容器，drive_lookup 按 insertion 序消费，新发现的更近节点追加到尾部，查找器永远不会优先查询更近的节点，导致收敛到「首批 ALPHA 个」即停（Kademlia 论文核心要求「始终查询已知最近 α 个」被违反）；处置——移植 libtorrent RC_1_2 `traversal_algorithm.cpp` 的 m_results 设计：TraversalLookup.results 按 XOR 距离 target 升序保持，add_entry 用 partition_point 做 lower_bound 插入，pick_requests 从头部迭代始终取最近未查节点。**判据：迭代查找器的候选集必须有序，每轮查询取「已知最近未查」节点，不能按发现序消费**。
- **查找收敛条件 = 顶部 K 个 alive 且无 outstanding，不是「无新节点」**：现象——旧收敛条件 `fresh.is_empty() && pending_count==0` 在首批 ALPHA 响应无新节点时即触发 done，查找过早收敛、peer 数停在个位；根因——「无新节点」≠「Kademlia 收敛」：libtorrent 收敛 = `results_target==0 && outstanding==0`（顶部 K=8 个节点全部 alive 且无在途查询），旧实现把「本轮响应无新节点」误当收敛信号；处置——TraversalLookup.is_complete 检查：invoke_count==0（无在途）且从 results 头部迭代 K 个位置内无未查节点（全 alive 或 failed）；failed 节点让位后下一 alive 补位仍判完成。**判据：收敛判据基于「最近 K 个节点的查询状态」而非「是否有新节点涌入」，前者是 Kademlia 算法终止条件、后者是网络拓扑观察**。
- **双超时机制：short_timeout(2s) 开槽 + main_timeout(15s) 失败**：现象——单超时(15s)期间并发槽位被慢节点占满，ALPHA=5 个查询全卡在慢响应上时整轮查找停滞 15s；根因——libtorrent rpc_manager 有 short_timeout(~2s) 与主超时(15s)两级：short_timeout 不丢弃事务、只临时增加 branch_factor 开一个并发槽让查找继续，迟到响应仍按事务 id 处理；旧实现只有单超时，慢节点独占槽位直到 15s 才释放；处置——on_tick pending.retain 双期限：≥SHORT_TIMEOUT_SECS(2s) 且未 short_timed_out → 标记 short_timed_out + branch_factor++（开槽）+ traversal_add_requests 继续；≥MAIN_TIMEOUT_SECS(15s) → 移除 + mark_failed(main) + invoke_count--；on_response 收到 short_timed_out 节点的迟到响应时 branch_factor-- 回补（槽位关闭）。**判据：网络查找的事务超时必须有「开槽保留」与「放弃失败」两级，单级超时在真实延迟分布下会饿死并发**。
- **候选种子取 K 个（非 ALPHA）+ 引导节点兜底**：现象——start_lookup 旧 seed=table.closest(target, ALPHA=5)，路由表小时仅 5 个起点，首轮查询后若无新节点即收敛；根因——libtorrent traversal_algorithm.start 用 m_node.m_table.bucket_size()=K=8 作为 results_target（收敛目标也是种子规模），ALPHA 只是并发度不是种子数；处置——start_lookup seed=table.closest(target, K_BUCKET_SIZE=8)，且 results.len()<ALPHA 时把 dht_entries 引导节点（id=0、flag_no_id）追加兜底（libtorrent add_router_entries 同构：表浅时用路由器节点启动遍历）。**判据：迭代查找的种子规模 = K（桶大小/收敛目标），ALPHA（并发度）只控制每轮发出的查询数，两者不可混淆**。
- **on_response 必须无条件触发 add_requests（不能只在有新节点时）**：现象——旧 on_response 仅 fresh_nodes 非空时调 drive_lookup，响应到了但无新节点时不续查，下一批最近未查节点永远不被发出；根因——即使无新节点，响应到达也意味着一个并发槽位释放（invoke_count--），应立即补发下一个最近未查节点；处置——on_response Lookup 臂无条件调 traversal_add_requests（内部 pick_requests 自然在无未查节点时返回空）。**判据：每次响应到达都触发一次 add_requests，让查找器自驱动到收敛，不要用「有无新节点」做续查门控**。

## phase-03 磁力确认链种子文件假 toast 轮（20261215 五轮，six-pack/coder）追加
- **多形态输入（链接/路径）的确认链按形态分流语义**：现象——磁力链获取元数据后打开添加 BT 任务窗口，「立即下载/仅添加」点击 toast「⚠ 无法读取种子文件」（操作者报告「没找到种子文件」）；根因——dlg_confirm_add_bt 对种子字段值无条件 normalize_save_dir，magnet:? 链不以 / 开头，被 normalize_save_dir_with 的 cwd.join 分支当相对路径拼接成 `<工作目录>/magnet:?…` → bt_magnet 的 link.raw == source 全等匹配失败、source.starts_with("magnet:?") 也失真（前缀已是 cwd 路径）→ 落入 fs::read 分支读文件失败 → 假 toast；处置——磁力判定前移到 normalize 之前：bt_magnet 命中（raw 全等捷径 + btih 等价匹配）则 source = 输入原样，仅文件路径形态走 normalize_save_dir；磁力形态但窗口无元数据保持拦截（toast「请输入种子文件路径」——引擎磁力任务启动须携带 info_bytes_b64，缺元数据必 Fatal）。**判据：接受多形态输入的确认链必须按形态分流——链接语义原样保留，只有路径语义走 normalize；含 join/特殊字符的 URI 经任何路径处理函数改写都会失真**。
- **窗口内存元数据是磁力任务创建的锚点（qBt 对齐）**：qBt AddNewTorrentDialog 在 m_torrentInfo（已获取元数据）存在时直接由内存 TorrentInfo 构造任务、不碰任何文件路径；ezr 对齐 = 磁力确认链复用 MagnetDialogState.info_bytes（TorrentMeta::from_info_bytes 窗口内重建），任务落库走既有 bt.magnet/btih_hex/info_bytes_b64 字段，引擎 start_bt_from_slot 已支持 info_bytes_b64 解码（引擎侧零改动）；匹配口径从「字符串全等」升为「btih 等价」（magnet_same_target：raw 全等捷径，否则 parse 输入比对 btih_hex）——输入框 dn/tr 被编辑不破坏元数据复用，与 btih_task_exists 判重口径一致。**判据：窗口已获取的资源（元数据）经内存句柄交给确认链，输入值只作 btih 级参考锚点，不对特定字符串形态做全等依赖**。

## phase-03 元数据窗口 DHT/BE P-9 双根因轮（20261215 七轮，six-pack/coder）追加
- **DHT 查找种子必须常驻路由器节点（libtorrent 同构）且占位 id 不可作匹配键**：现象——污染网络下元数据窗口永远 0 候选 peer（conns=0 pieces=0），而独立 Python DHT 探针 27s 找到 70 peers；根因三层——①`start_lookup` 只从路由表取种子（`table.closest(infohash, 8)`），表被假响应节点占满后查找在垃圾区域「正常收敛」，真实路由器永不参与；libtorrent 每次查找都携带 router 节点。②NO_ID 占位种子（bootstrap 兜底 id=[0;20]）按 id 匹配应答（`mark_alive(&sender_id)`）永远 miss——应答者自报真实 id 与占位 id 不等 → 节点成僵尸（QUERIED !ALIVE !FAILED），pending 已被 remove 不会再超时释放，僵尸把 `pick_requests` 的 outstanding 永久占满（≥branch_factor）→ 行走死锁且 is_complete 把僵尸当已满足（fresh 未查节点在前又使其不收敛）→ 永不重启永不查。实测日志：pq_node=[00..] sender=[79,62..] match=false、alive=0、pick n=0 恒定。③`start_lookup` 兜底路径内联 `to_socket_addrs` 阻塞 DNS（污染网络 5-10s）冻结整个 DHT 服务线程（stats 停更）。处置——`bootstrap` 解析结果缓存 `router_addrs`、`start_lookup` 恒带路由器种子（按 addr 与表种子去重、不做 DNS）；`TraversalLookup` 应答/超时一律按 **addr** 匹配（`mark_alive_by_addr` 同时采纳应答者自报 id 自愈占位、`mark_failed_by_addr` 精确标失败——多占位共享 [0;20] 时按 id 打标全落到首条目）；`pick_requests` 对未查询 NO_ID 节点免疫 K-alive 窗口（预算内恒可拣）。**判据：查找种子的可达权威源（路由器）与表内节点必须并存；异步应答的匹配键必须在发送侧就稳定（占位 id 不是），地址才是线路上的事实身份**。
- **BEP-10 扩展消息 ID 存在双口径现实，收包按负载解析路由**：BEP-10 原文（"The extension message IDs are the IDs used to send the extension messages to the peer sending this handshake"）与主流实现互为镜像、无法单口径通吃——实网实测：rtorrent（libTorrent 0.13.8，声明 ut_metadata=2）接受我方声明 id（1）的请求且回包 Data 帧也落在我方声明 id（`ext msg id=1 len=16429`，16384+45=piece0 帧铁证）；BitComet 1.46（声明 ut_metadata=1）两侧重合；Transmission 2.21 两种口径均秒断（古董客户端不可作判据）；webtorrent/bittorrent-protocol 出站用自身映射、入站按对端映射。任何单口径 id 过滤都会丢真实 Data（旧实现按对端 id 过滤读取，rtorrent 的 Data 帧实际到达却被丢弃 → pieces 恒 0）。处置——发送用自身声明 id（`LOCAL_UT_METADATA_ID=1`，与引擎对外声明的 m 字典一致）；收包 payload-first 路由：非 0 ext_id 先 `parse_ut_metadata`（msg_type/结构校验天然守门）再 `parse_ut_pex`，双容错覆盖两种口径；回包 id 用对端声明的 id（`ext_map`，观察到的实网行为），无声明回退 1。本地 fixture 同步严格化（按客户端声明 id 收请求、按观察行为回包），旧 fixture 双向硬编码同 id 会把两侧口径错误同时掩盖。**判据：多实现互操作面上，收包以「能解析」为准不做 id 猜测硬路由；本地 fixture 必须按协议独立实现收发口径，不得镜像被测实现的写法**。

## phase-03 元数据窗口 BEP-10 发送口径轮（20261215 八轮，six-pack/coder）追加
- **BEP-10 扩展消息 id 双向语义不可混用：发送用对端声明 id，收包才做 payload-first 双容错**：现象——上一轮把元数据请求发送 id 从对端声明值改成自身声明值（LOCAL_UT_METADATA_ID=1）后，实机复测元数据窗口仍「连接 peer 8 个、元数据 0/0 分片」（同磁力链 qtorrent 秒获取）；根因——BEP-10 原文「The extension message IDs are the IDs used to send the extension messages to the peer sending this handshake」明确：**向某对端发送扩展消息时用的是「该对端在其扩展握手中声明的 id」**，对端回给我们时才用「我方声明的 id」。上一轮把 rtorrent 收包落在 id=1 的单侧观察误推广到发送方向，把 `pull_from_peer` 的请求 ext_id 改成了自身声明值；libtorrent/qBittorrent 系客户端严格按声明 id 分发消息，请求落在未声明 id 上被静默丢弃 → 对端永远不回 Data，槽位挂满 45s。诊断脚本（live_peer_wire_diagnostic）发送用对端声明 id、生产函数却用自身 id，两侧口径分裂也是危险信号。处置——请求 ext_id = `peer_ut_metadata`（对端声明，id=0 视为未声明）；收包保持 payload-first 双容错（上一轮正确部分）；本地 fixture 同步严格化为「只接受发送到 SEEDER_UT_METADATA_ID=9 的请求」，9 ≠ 客户端声明 1，镜像实现的 fixture 会同时掩盖两侧错误。**判据：请求 id 必须等于对端声明的 id；任何「实网某端接受另一种口径」的单侧观察都不得反推为发送语义**。
- **元数据会话槽位必须有读空闲超时与「不支持即弃」快路径，哑 peer 会耗尽并发预算**：现象——槽位长期恒满（旧 UI 把拨号中 socket 也计入「连接 8 个」，掩盖了「实际 0 条已握手」）；根因——`read_msg` 无超时，对端完成 BT 握手后不发扩展握手、或不回元数据请求、或不支持 ut_metadata 时，连接要挂到 45s 总期限才释放，8 个槽位被哑 peer 轮流占满，好 peer 反而排不上队。处置——三层快放弃：①读空闲超时 READ_IDLE_TIMEOUT_SECS=10s（两次读之间静默即断）；②扩展握手等待上限 EXT_HANDSHAKE_WAIT_SECS=15s（只发 Bitfield/Have 不发扩展握手的对端）；③扩展握手可解析但不声明 ut_metadata（或声明 id=0）立即断开；另加 TCP_NODELAY。**判据：任何「每连接 N 槽位」的并发模型，读路径必须有空闲超时，且「能力不匹配」的连接要在能力探测完成后第一时间释放**。
- **UI「连接 N 个」必须计已握手连接而非拨号中 socket（观测口径错位会掩盖真故障）**：现象——操作者看到「连接 peer 8 个」以为 8 条已建立连接在工作，实际 in_flight 里混着正在拨号/握手的 socket，真实已握手数可能为 0；0/0 分片 + 恒定 8 会把「拨号全挂」误读成「连上了但 peer 不给数据」。处置——`established: Arc<AtomicUsize>` 在 BT 握手成功后 +1、连接退出 Drop 归还，UI 状态行 conns 口径改为已握手数；conns=0 时文案改「正在发现并连接 peer…」（不再宣称「未发现 peer」，因为此时候选可能在拨号）。**判据：面向操作者的计数器必须按「该词的自然含义」统计（连接=已握手），不确立口径就先改文案**。
- **元数据 SHA-1 失配只回滚本连接交付的分片，不做全 shard 清零**：现象——旧实现任一 peer 组装后哈希失配就把 `failed_peer=true` 全局清空 `got/total`，坏 peer 一片脏数据会把其他 peer 已交付的好分片一起抹掉；处置——`my_pieces` 只记录本连接**实际首次写入**的 piece（`Entry::Vacant` 才记），失配时仅移除这批；坏 peer 因 !ok 走 attempts≤3 自然淘汰。**判据：共享缓存被「本连接」污染时，回滚范围必须与写入范围一致**。

## phase-03 DHT/PEX peer 获取差距对照轮（20261215 九轮，six-pack/coder）追加
- **BEP-10 发送 id 缺陷家族必须全量清剿（出站扩展消息逐点对账，不止修报错的那处）**：现象——八轮把 ut_metadata 发送 id 纠偏为对端声明值后，引擎 ut_pex 两处出站（首条全量 + 60s 增量）仍硬编码 ext_id=2，且首条全量在 BT 握手完成即发（此时对端扩展握手尚未到达、ut_pex 能力未声明）；对端声明 ut_pex≠2 时 ezr 的 PEX 帧落在未声明 id 上被静默丢弃，ezr 对 PEX mesh 零贡献（对端学不到 ezr 已知的 peer）。根因——协议语义修复只修了触发缺陷报告的消息族，未按「同一语义约束」横向清点全部出站点；BEP-10 原文与 libtorrent.org/extension_protocol 均明确「ids are local to this particular peer / must be stored for every peer」。处置——出站 id 一律取 `st.ext_map`（对端声明值）；首条全量 PEX 门控到「对端扩展握手声明 ut_pex」之后（per-conn `pex_hello_sent` 单次旗标，`MsgOutcome.ext_handshake` 从 peerwire 传回引擎环），IPv6 条目对称进 added6；未声明者不发。**判据：修复「发送方向用对端声明 id」类缺陷时，枚举全部扩展消息出站点逐一核对（metadata/pex/未来 holepunch…），不得只改缺陷报告点**。
- **磁力链两阶段的候选池必须显式交接（阶段边界不得默认丢弃发现资产）**：现象——元数据会话经 DHT/PEX 攒下数百候选，确认建任务时会话 abort 把候选池整体丢弃，引擎任务从零冷启动（DHT 重走需秒级、PEX 须先有连接才流动），与 qBt 单会话连续（元数据与数据同池、peers 列表无断层）形成获取量差距。根因——会话（SessionCore）与引擎（candidates）是两个不互通的结构，abort 即失忆。处置——会话 core 以 Arc 共享进 handle、`discovered()`（candidates ∪ in_flight）在 Ready 事件先取再 close；链路 = App.meta_seed_peers → MagnetDialogState.seed_peers → BtTaskData.seed_peers（"ip:port" 串 ≤512，serde default 随注册表持久化）→ 任务获槽启动后 `Cmd::BtSeedPeers` 喂引擎候选池（TRACKER 源标记占位，引擎自身 DHT/PEX 命中后合并真实来源）。**判据：多阶段发现/连接流水线里，上游阶段的发现资产要显式交接给下游；「重新发现很快」不构成丢弃的理由——PEX 类需要连接前置的通道断层成本不对称**。
- **元数据会话并发预算按参考客户端同场景量级设定（8→32），并靠快弃超时防哑 peer 反噬**：现象——无 tracker 磁力链元数据窗口可连接 peer 数被 SESSION_CONCURRENCY=8 结构性钳制，操作者对照 qBt「能获取到的 peers 远远多于 ezr」；根因——qBt/libtorrent 磁力阶段按常规任务广连接（qBt 默认每任务连接上限 100、lt `torrent_connect_boost`=30 收到首批 peer 即刻突发连接 30），8 槽只够温吞轮转，且 DHT 发现侧（八轮后 90s 数千推送）根本不是瓶颈——瓶颈全在「拨号并发 × 交接断层」。处置——SESSION_CONCURRENCY=32（对齐 connect_boost 量级），配合既有读空闲 10s/扩展握手 15s/不声明即弃三快弃，哑 peer 最多占槽 10s；live 对照 92438be 元数据会话收敛 167.3s → 3.03s。**判据：并发预算对照参考客户端同场景量级设定；「加并发」与「快释放」必须成对出现，只加并发会让哑 peer 占位问题按比例放大**。

## 做种态重启十缺陷修复轮（20261216 十轮，six-pack/coder）追加
- **UI 任务状态 ≠ 引擎生命周期，「做种中」必须有显式重启管道**：现象——做种中任务按 q 退出再启动，UI 显示做种中却永不连 DHT/tracker/peer。根因——`slots::allocate` 只向 Queued 授槽，恢复出的 Seeding 态 `has_slot=false` 且无人把引擎拉起来（UI 状态是持久化的，引擎不是）。处置——恢复路径显式建档：restore 后 Seeding→Verifying + `pending_seed_resume`，`tick_seed_resume` 串行直启 `spec.seeding=true` 引擎，校验完成 `Evt::BtVerified` 翻转回做种/下载。**判据：任何「重启后自动继续」的语义，都要逐状态枚举「谁负责把引擎重新拉起来」——UI 状态机与引擎生命周期是两张图，重叠区必须有显式桥**。
- **BT 任务元数据必须创建时自足落库（qBt BT_backup 同源策略）**：现象——.torrent 任务做种重启依赖原种子文件路径可读，文件被删即无法恢复；磁力任务却有 info_bytes_b64 自足（不对称）。处置——任务创建时统一落库 `info_bytes_b64`（.torrent = info 区精确切片，magnet = 会话所得，同字段同语义）；启动解析落库优先、原文件回退。qBt 锚点 = BT_backup/<infohash>.torrent 添加时即固化副本，fastresume 引用之；ezr 等价物 = info_bytes（pieces/name/piece length/files 全在其中）+ BtTaskData.trackers/files。`TorrentMeta::from_info_bytes` 与 `parse` 在单文件/多文件/infohash 三面对齐（announce 缺省无碍——tracker 池走 BtTaskData.trackers）。**判据：持久化任务引用外部路径的字段，创建时就要固化自足替代品；「原路径可读」不是持久化语义的一部分**。
- **引擎降级判定后「声明形态」失真，行为门控一律看有效形态**：现象——做种重启校验不全时引擎降级为下载补差，但 `spec.seeding` 仍为 true。处置——引擎启动预填校验后先算 `seeding = spec.seeding && all_selected_done`（有效形态），此后 Pause 收尾的 sidecar 保存、补拨门控、choker、live.completed 全部看有效形态值；声明形态只决定预填集合与降级方向。**判据：引入「降级/回退」语义时，立即把门控变量从「请求的形态」切换为「生效的形态」，否则每个旧门控都是一处潜伏 bug**。
- **qBt 外拨对齐：做种态候选到达即补拨，防吸自动化保留下载态专属**：seeding 态原仅 2s sweep 兜底拨号（DHT/LSD/PEX/SeedPeers 四处到达分支全被 `!seeding` 门控），与 qBt `torrent_connect_boost`（首批 peer 即刻突发连接）差距明显。处置——五处门控解除（候选到达立即 `fill_peer_slots` + 1s tick 每秒补口）；空闲驱逐与 leech 封禁保留 `!seeding` 门控——做种态人人都在「白拿」（本端只出不进），leech 判据（上传≥1MB 下载<64KB）会误伤全部做种对象，语义不成立。**判据：移植参考客户端行为时区分「连接获取类」（无状态可对称）与「反吸血类」（依赖交换方向，做种态必须反转或停用）**。
- **大种子校验期串行（qBt recheck 同源）防下载槽位长时间被占**：逐块 SHA-1 校验持 Verifying 态 → 槽位不变量（Verifying 恒持槽）意味着 N 个做种重启并发校验 = N 个槽被占满、下载全饿。处置——`pending_seed_resume` 串行闸（一次一个，BtVerified/BtFailed/BtStopped 放行），启动失败路径显式放行防死锁。**判据：占用共享预算（槽位）的批量恢复操作，恢复闸要显式覆盖「成功、失败、被删」三种出口**。

- **BT 进度长平台（0% 很久→突跳大段）的根因是请求铺开调度，进度口径（已验字节）本身没错**：现象——部分勾选磁力任务下载数分钟进度 0%/已下载 0 字节，并发面板却见块在流动，随后突跳 30%+。根因——`requests_per_piece(4)` 把每次 refill 对单 piece 的申领钳在 4 块，管线深度 64 强制铺开 16 片；claimed 集合去重让全部 wanted piece 以相同速率均匀填充，而 piece 只有整块到齐才 SHA-1 通过计数——首片验证被推迟到「整波同时填满」的时刻，UI（已验字节/选中合计）随之长平台后突跳一整波。e2e 实证：50ms/块 fixture 下旧调度 40s 零 piece 完成；新调度 2.4s 首片、8.5s 全程。处置——`DEFAULT_REQUESTS_PER_PIECE 4→64`（与 peer_pipeline 同值）：refill 按选片序整片优先申领（队首片填满才轮到下一片），piece 逐个完成、进度平滑、尽早具备上传能力（qBt/libtorrent「prefer whole pieces」同源）。**判据：BT 的「进度不动但流量在跑」先查请求调度把管线摊多开，再查计数口径；piece 完成速率 = 管线集中度 × 到块速率，铺开度 = ceil(管线深度 ÷ requests_per_piece)**。
- **做种重启的盘上校验存在不可验子集：跨界 piece 只能采信快照位图（qBt fastresume 同源）**：现象——部分勾选任务做种中重启后变「下载中 64%」且有下载速度。根因——下载期 piece 校验在内存整块进行（含未选区字节），落盘只写选中段（write_plan）；重启做种预填 = covered 全集逐块盘验时，跨界 piece 的未选区字节在盘上是稀疏零，SHA-1 必败 → `all_selected_done=false` → 降级下载补差 + 引擎重新拉取跨界片（含未选段流量）→ downloaded 回落为可验子集占比（恰似勾选比例）。处置——`BtSpec.trusted_done`（app 传任务 done_blocks 快照 = 十轮 bt_done_blocks 持久化），预填循环对 `selected_bytes_of_piece(p) != piece_len(p)` 的 piece 跳过盘验、在 trusted_done 中则直接入 done；整块选中的 piece 照常盘验（缺损仍降级，BugC 语义保留）。门控初版锚定 `spec.seeding`，十四轮解除（下载态重启同口径，见「磁力部分勾选下载重启进度清零修复轮」）。**判据：凡是「落盘内容 ⊂ 校验所需输入」的选择性下载，重启校验必须区分「盘上可验子集」与「只能靠内存校验史背书的子集」，后者信任锚 = 持久化的 piece 位图**。

## 做种校验窗页签归属与空格停止消失双缺陷修复轮（20261217 十二轮，six-pack/coder）追加
- **页签分组谓词与状态枚举解耦：同一 TaskState 在不同业务路径下可属不同 UI 世界**：现象——做种任务重启后先落「正在下载」页签、校验完成才移「已完成」（操作者报缺陷1）；已完成 BT 任务空格重启做种流程（十轮 BugH）的校验窗同样使任务从「已完成」列表消失再重现，且按键重复（长按/双击空格）会把「停止做种」的第二次按压送进 BugH 臂，形成「按一下停止→任务消失→回做种中」的复合体感（操作者报缺陷2，实机 PTY 双击空格复现 seq 终态回做种中）。根因——页签分组纯看 `TaskState::is_done()`（Verifying 恒归下载世界），而做种绑定校验窗（restore Seeding→Verifying + BugH 空格→Verifying）语义上属于「已完成世界」的过渡态；十轮把校验窗留在下载世界是当时「校验期显示校验中」的副作用，未对齐页签归属。处置——`in_done_group`（is_done ∪ 校验中且在 `seed_verify_done_group` 登记集）统一承载 `filtered()`/`tab_counts()` 两个消费点（is_done 仅此两处生产消费，两页签不重不漏不变量保持）；标记只在做种绑定校验入口登记（App::new restore 做种恢复臂 + toggle_pause BugH 臂），tick 每帧 `prune_done_group_seed_verify`（任务离开 Verifying 即清除，自愈防跨臂泄漏）；recheck_all/完整性检查臂无标记不归（下载世界校验窗语义保留，QA-BE-17 口径不变）。实机 e2e（128MiB 磁力任务）：重启首帧起 tab 恒「已完成 (1)」、`正在下载 (1)` 零样本；双击空格 150 样本零消失（校验中在已完成列表内可见）；单次空格终态「已完成」零消失。**判据：状态机标签（Verifying）与 UI 世界归属（页签）是两个维度——分组谓词必须由「进入该状态的入口」共同决定，不能只看枚举值；同一枚举的多入口语义分歧是潜伏 UI 缺陷高发位**。
- **校验窗分组标记的清理点选「随态自愈」而非「事件点显式清」**：标记清除若挂在 BtVerified/BtFailed/BtStopped 各事件臂，新增终态路径（删除、启动失败转 Failed、未来新事件）都要记得补清，漏一处即标记泄漏（任务重回校验态被误归已完成世界）。处置——tick 周期 retain（`state==Verifying` 且任务存在），任何状态翻转路径下一帧自动失效，无需逐事件布防；代价仅每帧一次 O(n) 扫描（n=任务数）。**判据：瞬态标记的失效条件是「状态不再成立」时，用周期性按态校验代替在全部状态出口逐一显式清理**。

## 磁力部分勾选进度 0%/已下载 0 B 修复轮（20261217 十三轮，six-pack/coder）追加
- **「进度显示」的口径 = 用户选中数据的到手字节（已验 ∪ 已收未验），不是线上字节也不是纯已验字节**：现象——磁力多文件任务只勾选一个文件下载，开始 1-2 分钟（缩放探针 64 KiB/s × 2 MiB piece = 31 s）速度/并发面板见块流动，但列表百分比恒 0.0%、任务详情「大小」已下载恒 0 B。根因——`BtProgress/BtStopped.downloaded` 只累计整片完成并过 SHA-1 的 done 片选中字节（recompute_downloaded），部分片已收块不计入；piece 完成前 downloaded 恒 0（首轮每 piece 2 MiB @64 KiB/s = 32 s/片，恰在「有速度无进度」窗口内）。处置——`report_downloaded(done_sum, pmap, partial) = done_sum + partial_selected_bytes`：部分片每块数据与该 piece 选中写计划求交（逐文件段 [off,off+len) ∩ 块区间 [begin, begin+len) 钳片长），未选中文件字节恒不计；BtProgress 两发射点（事件臂 + 周期 tick 臂）与 report_stopped 同源换算。守恒不变量单测锁定：done+partial ≤ selected_total、全部字节到手时 == selected_total。速度/并发面板保留逐块线上口径不动——「流量看见」与「数据到手」是两个语义，显示层各取所需。**判据：进度类显示字段直接对齐用户心智（选中文件到手多少），引擎内部计数（线上/已验）不直接出口给进度条；两口径并存时在事件源一次换算，不让 UI 层拼算**。
- **边界 piece 未选中前缀的调度语义（登记非缺陷，留调度优化口）**：piece 内块申领自 begin=0 线性铺开（requests_per_piece=64 整片优先申领，十一轮口径），首个边界 piece 的未选中前缀先占管线——64 KiB/s × 1 MiB 前缀 ≈ 14-16 s 内速度 > 0 而选中进度仍 0%（实机探针未对齐几何实测 14.15 s）。该窗口是「调度先下什么」的语义（前缀字节不计选中合计，统计口径没错），非统计缺陷；若要进一步压缩，可让 refill 对边界 piece 选中段优先申领（块序重排，piece 总时长不变、选中字节提前到手）——本轮不动调度，登记留待后续轮裁决。

## 磁力部分勾选下载重启进度清零修复轮（20261217 十四轮，six-pack/coder）追加
- **跨界 piece 的 trusted_done 采信必须覆盖全部重启路径（下载态重启与做种态同口径）**：现象——磁力多文件任务只勾选一个文件下载中，q 退出重启后进度直接清零、从头重下（全选任务与全部 piece 落在选中文件内部的布局无跨界片，不受影响——.torrent 对照组「能保留进度」正是这一差异的表象）。根因——十轮 D145 的 trusted_done 采信被 `spec.seeding` 门控，下载态重启（sidecar 快路径与 recheck 路径）仍对预填集逐块盘验：跨界 piece 未选区字节从未落盘（read_piece_from_disk 只读选中段、余下零填充），SHA-1 必败 → done 清空 → 含未选段整片重下；选中文件跨 piece 边界时 covered 全集皆跨界片 → downloaded 归零，且预填后的 `save_bt_sidecar_full` 把空集回写 sidecar，进度损失固化。处置——预填环解除 `spec.seeding` 门控（跨界 piece 一律按 trusted_done 采信，qBt fastresume 同源）。安全性论证：修改任务勾选走 ReconfigureBt 热调不重挂引擎（预填环只在选区稳定的重启路径运行）；重启路径 trusted_done 恒与当前选区同源（sidecar done ∪ 注册表 bt_done_blocks 快照）；扩选后新选区无盘上数据的 piece 非边界即盘验失败重下（正确），原跨界片选中段下载期已内存过验；整块选中 piece 照常盘验（BugC 缺损检测保留）。同时落实十轮 D140 沿袭遗留「recheck 路径引入 trusted_done」的裁决（无 sidecar 时 trusted_done = 注册表快照，凭它免重下）。**判据：同一个「不可验子集采信」机制投产时按触发路径逐面核对门控，不能只覆盖发现缺陷的路径；「做种态能、下载态不能」的对称缺口就是下一个用户报告**。
- **q 退出必须给 BT 引擎发优雅暂停（Cmd::PauseBt），Cancel 臂不落 sidecar_full**：现象——q 退出时 BT 下载任务只收到 Cmd::Pause（HTTP 通道按 id 查表，BT 任务不在表内 = no-op），随后 Cmd::Shutdown → BtTaskCmd::Cancel：Cancel 臂不做 sidecar 收尾保存，部分片（黄块）与最后 ≤1s 的 done 集每次退出都丢。根因——App::shutdown 的暂停循环按 id 群发 Cmd::Pause 未按协议分流；tasks.rs toggle_pause 早已分流 PauseBt/Pause，退出链漏接同款。处置——shutdown 按 `t.protocol.is_bt()` 分流：BT 发 Cmd::PauseBt（引擎 Pause 臂 `save_bt_sidecar_full` 收尾 + stopped announce），HTTP 照旧 Cmd::Pause。**判据：同一命令面（暂停/取消）在 app 层每出现一个新发射点，协议分流必须同款复制；引擎的 Cancel 与 Pause 收尾语义不等价时，退出链不得降级到 Cancel**。

## 修改任务窗口文件进度部分片清零修复轮（20261217 十五轮，six-pack/coder）追加
- **「逐文件到手字节」必须在事件源一次分摊，UI 层只做对齐取用**：现象——磁力多文件任务单勾选一个文件下载，列表百分比/详情已下载已按十三轮口径正常增长，但修改任务窗口 tree panel 文件进度恒 0（直到首个整片过验才跳变）。根因——`bt_progress_map` 列值 = done piece ∩ 文件字节范围几何交集（只计整片完成）；十三轮把部分片字节计入任务 downloaded 后，`Σ(done 几何交集) < downloaded` 的缺口在有速度无整片的窗口内恰好 = 全部进度，tree panel 就显示 0——列表与对话框两个显示面对同一任务给出不同口径。处置——引擎 pieceio 新增 `per_file_selected_bytes(pmap, done, partial)`：done 片按 `write_plan` 逐文件段拆分、partial 片逐块与选中写计划求交（钳片长、未选中文件恒 0），产出 spec.files 序向量且 **Σ ≡ report_downloaded 守恒**（单测锁定）；`Evt::BtProgress` 两发射点与 `report_stopped` 携带 `file_bytes`，`Task.bt_file_bytes` 落库、`TaskSnapshot.bt_file_bytes` 持久化（serde default，重启后 paused 态列值有底数）；`bt_progress_map` 在快照长度对齐时优先精确向量、未对齐/旧档回退 done 几何交集（既有行为面零扰动）。.torrent 与磁力同构同修——引擎与显示层均无 magnet 分支，缺陷在 app 层分摊而非协议层，单勾选 .torrent 任务同病同愈。**判据：同一「到手字节」口径出现在多个显示面（列表/详情/对话框树）时，逐文件分摊只能在事件源算一次，UI 层按快照对齐取用；`Σ 文件值 = 任务 downloaded` 是跨显示面守恒式，必须测试锁定——守恒式一破，两个面板必然各说各话**。

## libtorrent v2.1.x 余量移植轮二：BEP-52 发起侧 hash-request + v2 磁力 + mktorrent（20261219，six-pack/coder）追加
- **BEP-52 hash request 的分块规划必须在「index 为 length 倍数、length 幂 2∈[2,512]」的约束空间内构造**：整层拉取的 chunk 用贪心 `next_pow2(m-i).clamp(2,512)`——除首块外 i 恒为 512 的倍数，而任何 ≤512 的 2 的幂都整除 512，倍数约束天然成立；响应允许短于请求（对端只回层内存在的哈希），按 `index×32` 偏移拼接，块内缺口重发**整块**（缺口起始位非对齐，单独请求非法）；同块三发无响应判停滞 → sink 重置 + 换连接再试。判据：协议字段自带对齐约束（倍数/幂/上限）时，请求规划器要在约束可满足空间里直接构造，事后修补会产生非法请求被真实对端静默丢弃。
- **piece layers 字典互操作口径：只有 >piece 的文件有条目，≤1 piece 文件的层就是根本身**：BEP-52 原文「For each file in the file tree that is larger than the piece size it contains one string value」——上轮 V2Verify::new 对所有带根文件强制要求条目，自产夹具全部带条目所以全绿，但对 qBt/rasterbar 产物（单 piece 文件不写条目）会误判「piece layers 缺文件根对应条目」。处置——缺条目且 size≤piece_len 时合成 `layer=[root]`（MerkleFile::from_parts 对 1-piece 层按根重建自校验），多 piece 缺条目仍拒绝。mktorrent 同口径（仅 >piece 文件写条目）。**判据：解析器的「缺失即错」字段要先问协议基线允不允许缺失——自产夹具与真实客户端产物逐字段对齐验证，缺什么字段就造「无该字段」的夹具**。
- **TorrentMeta.infohash 按 meta version 取值：V2 = sha256(info) 截断 20B，V1/Hybrid = sha1**：v2-only 没有 v1 信息源，peer-wire 握手、tracker announce、DHT get_peers 的 20 字节标识就是截断 sha256（BEP-52：truncated to 20 bytes for torrent identifier）；此前 infohash 恒 sha1(info_bytes)，v2-only .torrent 任务一进握手就带错标识，swarm 永远为空（此前 v2-only「下载停滞」登记项的另一半根因）。**判据：「标识符」字段的取值来源跟协议版本走，单一哈希家族假设在双版本协议里必漏一版**。
- **v2-only 任务在哈希层就绪前的下载门控挂在 PieceOrderCache.suspended 单布尔上**：请求调度全部收敛于 issue_requests 单点，布尔门控一处覆盖全部触发路径（1s tick、on_block 续链、Connected 首批）；V2Verify 重建成功才解除（hash_fetch=None + suspended=false + Toast）；hybrid 不门控（v1 网格 sha1 先行下载，层就绪后 verify 升级为双验）。判据：行为门控要找「全部触发路径的必经单点」落子，散布在触发点的门控新增一条路径就漏一处。
- **mktorrent 建种三口径**：v1 files 列表 path **不含 name 首段**（BEP-3：path 相对 name，解析层自行前置——含 name 会产出 root/root/f）；树序即 bencode 字典序，v1 列表顺序必须与 file tree 遍历序一致（hybrid 校验 v1 非 pad 尺寸序列 == v2 树序尺寸序列）；pad 文件（`.pad/<len>`，仅 v1 列表、不入 v2 树）在 hybrid 下对每个非对齐起点补齐（零长文件同样前补，下一文件起点即对齐）。piece layers 仅 >piece 文件写条目；全零长流 v1 pieces 恒 1 条（sha1(空)）。

## libtorrent v2.1.x 余量移植轮三：hybrid 双 swarm 融合 + sidecar 层恢复 + v2 e2e + rendezvous 发起侧（20261219，six-pack/coder）追加
- **hybrid 的 v1→v2「升级」在 libtorrent 里是重拨升级，不存在握手协商**：RC_2_1 核证（bt_peer_connection.cpp/peer_connection.cpp/session_impl.cpp 锚点）——同一混合任务以 v1、v2 双 hash 注册进 torrent map（find_torrent for_each 双查，入站任一 hash 归属同任务）；出连 hash = associated_info_hash()（has_v2 && peer.protocol_v2 → v2 截断 hash，否则 v1）；「升级声明」= 以 v1 hash 拨号时置 reserved[7] |= 0x10（注释原文 "this is a v1 peer in a hybrid torrent: indicate that we support upgrading to v2"），对端连接层探测（reserved 位 / 握手 hash 命中 v2 / PEX pex_lt_v2=bit7 0x80）记 protocol_v2，下次重拨自动升 v2；v1-only 任务收到声明 v2 的入站 → disconnect invalid_info_hash。**判据：移植「升级」机制先核对参考实现有没有——凭记忆造「握手内协商」会造出不存在的协议面；协议位的值（0x10 非 0x08）以源码为锚。**
- **挂起解除是新的调度触发事件，必须补发请求**：v2-only 下载门控挂在 PieceOrderCache.suspended，而 Unchoke/Bitfield 到达时 issue_requests 已被门挡下且 inflight 恒空——tick 只对「inflight 超时 stale」触发 issue，空 inflight 永不 stale，哈希层就绪解除挂起后无人发数据请求，任务停滞在「层就绪、零下载」。处置 = 层就绪/中止两臂解除挂起后对全部未 choke 连接补发 issue_requests。**判据：门控解除时刻本身就是事件，新增门控要盘点「解除后谁再触发调度」——只等周期 tick 的调度器，触发面必须覆盖「解除」。**
- **重启 recheck 窗口的修复方向 = 把验证材料持久化（fastresume 同源），不是放宽校验**：v2-only 做种重启 recheck 需要 piece 层，层缺失盘验必败 → sidecar 清零重下。libtorrent resume data 保存 merkle 树；对齐移植 = BtSidecar 增 piece_layers（root hex → 层 base64）+ save_bt_sidecar_full 落层 + 启动 restore_piece_layers 重建 v2_verify（根集合校验 + 根重建校验失败整体回退 hash fetch 路径，不采纳伪造层）。**判据：重启窗口类缺陷先问「这次会话缺什么材料导致决策退化」，把材料写进持久层比放宽决策更安全；恢复函数失败必须回落到原获取路径（fail-closed）。**
- **hybrid 双 swarm 融合 = 四条出站点齐动**：tracker announce（supports_protocol={has_v1,has_v2} → 每 URL 双环双 hash）、入站握手（alt hash 接受）、出站拨号（protocol_v2 驱动 hash 升级 + 0x10 声明位）、PEX 旗标（pex_lt_v2 编解码双向）。单补一条只融合半个 swarm（上轮只补了握手探测位，双 hash announce 与重拨升级缺位即登记「升级连接未接线」）。**判据：同一协议语义出现在多个出站点时，按「announce/accept/dial/gossip」四面逐点核对，少一面就是「部分融合」遗留。**
- **BEP-55 rendezvous 发起侧 = 出连失败事件 × 已连接中继选择**：libtorrent 在连接失败时找 find_introducer（同源引入者）发 Rendezvous；ezr 简化为「出连 Closed('连接失败') → 任一已连接且 m 字典声明 ut_holepunch 的连接发 Rendezvous(target)」，中继臂（既有）完成两侧 Connect 双发 + Connect 到达候选注入拨号，链路闭合。**判据：协议里「发起侧」通常挂在既有失败/事件路径上，新增发起逻辑找参考实现的触发点（on_connect_failed）而非另造定时器。**

## libtorrent v2.1.x 余量移植轮四：rendezvous 引入者择优（20261219，six-pack/coder）追加
- **libtorrent 的「同源引入者」= PEX 喂给我们的对端集合，不是连接建立史**：find_introducer → ut_pex_peer_store::was_introduced_by(ep) = 失败目标 ∈ 该连接的 PEX 接收集合（per-connection m_peers，lower_bound 查找）——「谁把 B 的地址通过 PEX 告诉了我们，谁就是可达 B 的中继候选」。触发链（on_connect_failed）：失败对端 supports_holepunch（PEX bit3 0x08，gossip-only，误标仅损失一条 rendezvous）+ find_introducer 命中 → 经引入者连接发 Rendezvous；**无引入者不回退**（libtorrent 无 fallback）。判据：移植「择优」先读参考实现的谓词本体（was_introduced_by 在 ut_pex_peer_store 上而非 connection 上）——凭名字猜「introduced by = 连接由 ep 引入」会造出反向语义。
- **中继臂双发 Connect 是 libtorrent 本尊语义**：bt_peer_connection rendezvous handler = find_peer(ep) 找目标连接 + 三守卫（未连接 → failed NotConnected；目标未声明 ut_holepunch → failed NoSupport；self → failed NoSelf）+ 本地/非本地桥接静默 break（无回执）→ 双发 Connect（originator 收 Connect(target)，目标连接收 Connect(originator 观测地址)）——ezr 既有「双发」并非对 BEP-55 字面的偏离，而是对 libtorrent 的忠实移植；is_local 口径 = ip_helpers.cpp（v4: 10/8·172.16/12·192.168/16·169.254/16·127/8·100.64/10；v6: loopback·fe80::/10·fec0::/10·ff02::/16·ff05::/16·ULA fc00::/7，注意 ULA 掩码是 16 位段 & 0xfe00 == 0xfc00）。判据：登记「偏离 BEP-55 原文」的简化先对照参考实现再定案——BEP 字面（转发 RENDEZVOUS 给目标）与 libtorrent 实现（直接双发 Connect）不同，移植以实现为锚。
- **BEP-10 测试帧构造三定律**（e2e fixture 三次踩坑汇聚）：①消息 id = **20**（BEP-10 Extended），不是 ext_id（0=握手是子消息号；id 0 是 Choke，「id 0 不应携带载荷」错误即此混淆）；②帧长度 = **2 + 载荷**（id 字节 + ext_id 字节 + payload），漏 ext_id 字节或少算 1 字节都让对端流错位；③peer_id 字面量恒 20 字节（19/21 都把后续帧吃掉一字节）。三案表象各异（消息超长/读取超时/id 0 不应携带载荷/ext_id=100 即 'd'），根因同为 fixture 字节级构造错误。判据：手写 BT 帧 fixture 先过「1+19+8+20+20 握手 + [len][20][ext_id][payload]」字节清单，用 frame-head 十六进制探针核对线上字节再查协议。
- **挂起的 e2e 先查「引擎任务是否永不退出」**：引擎 run() 的重拨循环（emergency cooldown 1s）让 `engine_handle.await` 永不返回——测试收尾必须 abort 而非 join；先查引擎退出语义再查协议。判据：对「永不退出」的任务，测试侧 join 恒挂；abort + 事件通道排空是标准收尾。

## libtorrent v2.1.x 余量移植轮五：uTP（BEP-29）全链 + PEX RC_2_1 对齐 + 真实 rasterbar 互操作销项（20261219，six-pack/coder）追加
- **uTP 移植分层：纯协议核（无 I/O）+ tokio 适配，逐层可测**：`utp.rs` = 编解码（BEP-29 头 20B type<<4|ver、扩展链跳读——ext 链从偏移 20 起 TLV [next,len,data]，解码容错截断链）+ wrap 序号代数（seq_lt = (a−b)&0xFFFF > 0x7FFF，lt compare_less_wrap 同式）+ LEDBAT（16.16 定点：linear_gain = window_factor×delay_factor×gain 3000，window_factor 封顶 1<<16——SYN ack 单包 acked/in_flight 会爆窗；慢启动指数增益、RFC6817 MSS 下限、超时 loss 收缩 50%）+ 状态机核（SYN/STATE/FIN/RESET、dup-ack≥3 快重传、RTO 500ms 翻倍、20s keepalive/60s idle 关闭、FIN ack 后仍收数、fin_acked∧delivered_eof 才 Closed）。`utp_hub.rs` = 进程级 UdpSocket 收包分路（(addr,conn_id) 会话表）+ per-session pump（select 收包/tick/cmd）+ UtpStream（AsyncRead/AsyncWrite；读侧 pending 缓冲，写侧 soft_bytes 软背压 + try_send Full 挂 waker）。判据：uTP 是「自驱动定时器」协议，纯核接受注入时钟（now_ms 全显式传参）才可用 tokio time::pause/确定性单测覆盖重传路径。
- **uTP/DHT 共享 UDP socket = hub 分流（lt 单口多路复用口径）**：DHT 与 uTP 同抢 listen_port UDP——各自 bind 必有一个失败（UDP 无 SO_REUSEPORT 复用语义下的可用分法）。落法 = EngineShared 持 std UdpSocket，uTP hub 独占收包，非 uTP 形态数据报（首字节形态判别：低半字节==1∧高半字节≤4 且 len≥20）转发 `dht_fwd_tx` 通道，`DhtHandle::start_shared` 收发分离（hub 收、try_clone 只发）；DHT 自绑路径（`start`）保留供测试与降级。判据：两个子系统争同一 UDP 口时，「谁 bind」是架构决策点——让验证者（协议形态可判别的）独占收包，另一方降级为发+通道收。
- **run_peer_loop 的 S 泛型化早已就位，uTP 接入零侵入**：`S: AsyncRead+AsyncWrite+Unpin+Send` 使 TcpStream/UtpStream 双用；`PeerIn::Connected.utp` 旗标驱动 ConnStat.protocol（协议列 uTP 形态，D51 承接销项）。出站「先试 uTP 失败回退 TCP」（操作者钦定 phase-04 口径）落在 spawn_outgoing_peer：PEX 0x04 旗标 ∧ transports.allows(Utp) ∧ 无 socks5 → hub.connect 4s 超时 → 失败原 TCP 分支。入站 = hub broadcast `Claimable(Arc<Mutex<Option<UtpStream>>>)` 引擎 claim-once（take 竞争收口——多引擎共享端口时与 TCP 内核 accept 负载均衡同语义）。BEP-55 holepunch Connect 直连偏差随之销项（Connect 触发的拨号经同一 spawn 路径，uTP 旗标对端直连 uTP）。
- **PeerDial.v2 = libtorrent protocol_v2 同源——v2 归属看拨号 hash，不看 reserved 位**：live rasterbar 2.1.3 实证：v2-only 拨号对端的握手 reserved[7] **不置 0x10**（lt 只对「hybrid 中 v1 对端」置位作升级声明，bt_peer_connection.cpp `!protocol_v2 && has_v2()` 才 |= 0x10）；v2-only 连接的 v2 性由「拨号 hash 本身是 v2 截断 hash」构造性成立。判据：把 reserved 位当 v2 唯一信号会让 v2-only 对真实对端的 hash fetch 永不触发（conn.v2=false → hash_drive 空转）——协议归属要区分「线上声明位」与「连接构造属性」两类来源。
- **BEP-52 hash 消息线宽以真实对端为准：base/proof 均 u32（定长头 48B），非 BEP-52 文本的 u8**：live 实测 rasterbar 2.1.3 —— request/hashes/reject 三消息线上均为 root32+base u32+index u32+count u32+proof u32（on_hash_request 断言 packet_size == 1+32+16）；ezr 轮三按 BEP-52 文本 u8 实现（42B）被 rasterbar 按 invalid_hash_request 直接 disconnect（无限重拨循环）。修正后全链打通（hash fetch → 层就绪 → 下载 → merkle 校验 → 逐字节一致）。判据：**BEP 文本 ≠ 生态实现时，移植以参考实现为锚**（qBt 引擎本体即权威）；fixture 自洽闭环（fake seeder 用同一套编解码）测不出这类偏差——互操作必须有真实对端一轮。
- **PEX 发送侧对齐 RC_2_1 ut_pex.cpp：diff 式增量而非队列**：60s tick 计算 added = 现连合格集 − m_old_peers（cap 100）、dropped = m_old_peers − 现连（swap 语义），旗标**构建时**计算（0x02 seed | 0x04 utp | 0x08 holepunch）；`pex_lt_v2(0x80)` 是内部旗标——发送不编码、接收强制屏蔽（「disregard it from the internet」，ut_pex.cpp:321/374），v2 归属改由握手链承载（出连升级链已有）。转口资格：出连用已验证拨号口，入连必须已收扩展握手 p 声明的监听口（received_listen_port 同源）；洪泛环（最近 10 条，60s 窗内第 11 条断开 too_frequent_pex）、>500KB 断开、max_pex_peers 收口、is_local 守卫（对端非本地则忽略其 PEX 里的本地网段条目）。判据：「增量 PEX」的正确形态是集合差分不是事件队列——队列版（pex_pending_add 永不积队的历史缺陷）天然漏发。
- **真实对端互操作销项的基础设施**：pip `libtorrent`（rasterbar python 绑定，阿里云镜像）= qBt 引擎本体级对端；harness `rasterbar_seeder.py`（set_piece_hashes 必调、seed_mode 免校验、固定口）+ 引擎侧 `#[ignore]` live e2e（CARGO_MANIFEST_DIR 定位脚本、SeedPeers 直喂候选闭环、ready.json 交接 info_bytes/hash）。裸 socket 探针（python 手工握手/发帧抓回包）是把「对端不回话」拆解成「格式拒收 vs 逻辑拒收」的定性工具。判据：live 测试的断言面写端到端产物（文件逐字节一致 + 协议列形态），中间协议面用探针临时取证后即拆。

## libtorrent v2.1.x 余量移植轮六：uTP 深化（SACK/RTT-RTO/MTU 探测）+ socks5 UDP 复用与域名代理（20261219，six-pack/coder）追加
- **uTP 扩展 id 以 RC_2_1 头文件为权威：utp_sack=1、utp_close_reason=3（utp_stream.hpp:118）**——BEP-29 文本记忆里的 id 与生态实现有出入时沿轮五先例以实现为锚；SACK 位图语义 = 从 ack_nr+2 起 LSB-first 每字节 8 包、字节覆盖 span=(last−first)&0xFFFF、上限 max_sack=eff_mtu−20−2（rasterbar write_sack/发送侧 cap 同式）；接收位图置位=选择性 ack（移出 outbuf、计 acked_bytes 喂同一 do_ledbat、rtt 采样），未置位且 ≥ fast_resend_seq 的入快重传候选（cap 5），**隐式丢失候选 = peer_ack+1**（parse_sack 首行，位图之外的洞靠它）——漏掉它则「seq3 丢、4..8 都到」的洞永不重传。
- **MTU 探测棘轮（RC_2_1 update_mtu_limits/mtu_for_dest 口径）**：floor=548（576−IP−UDP，棘轮上=已验证可过尺寸）、ceiling=1472（1500−IP−UDP，丢探测收缩）、mid=(floor+ceiling)/2=初值 1010；探测条件 = mtu_seq==0 ∧ seq_nr≠0 ∧ (cwnd>>16)>floor×3，探测包用 mid、常规包用 floor（「largest known to work」）——**floor 语义是「已验证」而非「下限」**，round-5 的 MTU 常量 1010 恰是初值中点故轮五口径与此自洽。收敛三路径：探测被 ack → floor=max(floor,探测尺寸)；探测前驱被快重传（dup-ack 路径 resend 命中探测）→ ceiling=尺寸−1；仅探测在飞时超时 → ceiling=mtu−1 且 **ignore_loss**（不计 num_timeouts、不切 cwnd，rasterbar tick 同式）。DF 位未置（tokio UdpSocket 无跨平台 dontfrag；内核分片使过探测静默通过）= rasterbar TORRENT_HAS_DONT_FRAGMENT 未定义同构，已登记简化。
- **RTO = max(min_timeout 500, smrtt+2×avg_dev) + (1<<(n−1))×1000 退避、cap 60s、SYN 相恒 3000、n≥7 直接 60000**（packet_timeout 直译）；sliding_average<i32,16> 移植（fixed_point 64、deviation EMA 滞后 1 样本）；rtt 样本按 acked 包逐个采（cumulative 与 SACK 同路）；**num_timeouts 在任何有效包处理后清零**（rasterbar handle_packet 尾部「valid incoming packet」口径——dup-ack 洪泛也续命，接 60s idle-close 兜底）；dead = n>resends ∨ (n>0 ∧ !confirmed)。超时 cwnd 语义改判：idle 方向（in_flight==0）衰减 2/3、有在飞则重置 1 MSS + slow_start=true（round-5 的超时 50% 收缩退役——rasterbar tick 两分支直译）。
- **socks5 UDP 帧函数重写必须逐分支核对字节序列**：本轮把 frame_udp_datagram 泛化为 UdpTarget（Ip/Domain）时，Domain 分支自含端口、Ip 分支端口推漏——**v4/v6 帧短 2 字节，对端回包帧内 payload 前移、txid 校验全错**（表现：announce「transaction_id 不匹配」假错+重发风暴）。判据：多分支帧构造函数改完先对「同一 payload 的 v4 帧==旧实现字节」做金样断言再上线（domain 帧格式 = ATYP3+len1+host+port2）。
- **UdpTarget 分派 + 错误分层 = 通道健康信号**：announce_udp 按 chan 类型分派——Relay→Domain(host,port) 透传（**代理解析**，socks5 UDP 帧 ATYP=3 原生支持域名；本地 DNS 泄漏销项）、Direct→本地解析为 Ip。udp_roundtrip 发送/接收 IO 错误 → BtError::Io、超时/解析 → Tracker：trackpool 据此分层——**Io 才丢弃通道（ASSOCIATE 控制连接疑似亡），Tracker 超时保留通道**（tracker 抖动不该拆隧道）。ASSOCIATE 生命周期 = 每 tracker URL 任务一个通道、announce 循环外提复用（round-5 的每轮新建销项），stopped-announce 一次性任务保持单次新建（语义即单发）。

## libtorrent v2.1.x 余量移植轮七：uTP timestamp_history 双基线 + Nagle + socks5 ASSOCIATE keepalive（20261219，six-pack/coder）追加
- **RC_2_1 timestamp_history（timestamp_history.hpp/.cpp）≠ 时间滑窗基线**：20 桶 × 1 分钟步进（history_size=20、step 每分钟一次且**仅当该分钟样本数 >120**——首样本计 1，故需其后 119 个样本才满足 num>120）、初始化 fill 整数组 = 首样本（旧桶压住基线直到 20 分钟滚出）、add_sample 立即压低 base 但步进只写新桶 + 全桶取 min、adjust_base 把低于新 base 的历史槽钳到 base。旧 DelayWindow（120s 时间滑窗重算 min）语义换成 RC_2_1 桶式后，**「步进写新桶但旧桶仍压住基线」是测试最容易算错的点**（步进≠基线推进）。
- **时钟漂移补偿（utp_stream.cpp on_packet 2569-2578）**：their_delay_hist（我方时钟 − 对方时间戳回显 = reply_micro）与其 delay_hist（对方时钟 − 我方时间戳 = ts_diff）各自维护基线；**对方基线下移 = 对方时钟前漂 → 我方 delay_hist.adjust_base(+|Δ|)**，闸门 = prev_base≠0 ∧ Δ∈(−10000,0) ∧ delay_hist.initialized()——大跳变（>10ms）视为异常不补偿；base_change 必须 u32 wrapping_sub 后 as i32（回绕域作差），直接 i64 相减在时间戳回绕时符号必错。
- **Nagle 三字段语义（RC_2_1 send_pkt m_nagle/m_nagle_packet/m_nagle_seq_nr）**：欠尺寸包**首个直接上线**（nagle_seq_nr 初值 0 与 acked_seq_nr 相等/更低时 compare_less_wrap=false → 不扣留），发送时登记 nagle_seq_nr=seq；**扣留条件 = 在飞>0 ∧ 欠尺寸 ∧ !force ∧ nagle ∧ seq_lt(acked_seq_nr, nagle_seq_nr)**——即「已有一个在飞欠尺寸包」才扣下一个（永不多于一个欠尺寸在飞）；pickup 路径续写 cap = min(allocated−size, write, eff_mtu−size)，续写满 allocated 即发（不再欠尺寸自然解锁）；out_eof（finish）force 冲刷扣留包后才发 FIN（FIN 门加 nagle_packet.is_none()）。**pickup 实发后 seq_nr 必须递增**（C++ insert_packet 后 m_seq_nr++ 与 fresh/held 无关）——held 期间不递增（包未入 outbuf），否则序号重复发出、对端按重复丢弃。
- **LEDBAT 采样三锚点对齐（RC_2_1 2679-2690 + 2965-2975）**：①样本门控 = sample≠0（ts_diff==INT_MAX 视为 0）∧ acked_bytes>0 ∧ prev_bytes_in_flight>0（ack 处理前在飞，非处理后）；②delay = 最近 3 样本环取 min（m_delay_sample_hist[3] 初值 u32::MAX）再钳 min_rtt（本轮 ack 批次最小 RTT，µs 域 = ms×1000）；③in_flight 用 prev。m_recv_delay = min(their_delay, min_rtt)、m_send_delay = 钳后 delay，成为连接健康可观测锚（send_delay()/recv_delay() 访问器）。
- **SYN-ACK 必须携带非零 ts_diff（reply_micro）**：accept() 构造 SYN-ACK 时 ts_diff 曾硬编码 0——C++ 的 SYN-ACK 经 send_pkt 写入 m_reply_micro（= accept 时戳 − SYN 时戳）恒非零；零回声使**发起方 ledbat sample 门控在握手后永假、cwnd 恒 1 MSS**（表现：一切多包 flush 只发首包，全部既有包数断言崩）。修法 = accept() 计算 reply = now_micros − syn.ts_micros 并同时种子 their_delay_hist + 写入 ack 头。判据：「flush 只出 1 包、cwnd 不长」先查握手包时间戳回声链。
- **socks5 UDP ASSOCIATE 控制连接 keepalive（udp_socket.cpp 586-624 逐选项移植）**：开壳即 set_option(keep_alive(true)) + TCP_KEEPIDLE 30s + TCP_KEEPINTVL 1s（Windows 走 SIO_KEEPALIVE_VALS 30/30，socket2 with_interval 平台门控 cfg 分流）；失败非致命（C++ socks5_alert + ec.clear() 后继续握手）。Rust 侧 socket2::SockRef::from(&TcpStream) 直接可用；OS 级断言用 tcp_keepalive_time()/tcp_keepalive_interval()（需 socket2 features=["all"]）。控制连接持有语义不变（relay 结构存 TcpStream 保活）。

## libtorrent v2.1.x 余量移植轮八：UDP hub socks5 透传（RC_2_1 udp_socket 同策略）（20261219，six-pack/coder）追加
- **RC_2_1 udp_socket 透传策略 = 发送三段式 + 接收源过滤 + 未激活黑洞（send/send_hostname + read 直译）**：①发送 use_proxy = (peer_connection∧proxy_peer_connections) ∨ (tracker_connection∧proxy_tracker_connections) ∨ **无旗标**——uTP（flags=dont_fragment|{}）与 DHT（flags={}）永落第三臂，即 **socks5 配置即全量透传**，与两个布尔开关无关；②use_proxy ∧ 隧道 active → wrap（RSV/FRAG/ATYP/ADDR/PORT 头）发往 BND 中继口；隧道未 active → ec=permission_denied **丢包不回退直连**；③接收 active → 仅收 BND 源包并 socks5_unwrap（frag≠0 即弃、ATYP 3 域名解不出地址记 hostname），非 BND 源全弃；未 active ∧ 「代理一切」（两布尔同真，qBt 默认）→ 全弃。落法 = UtpGate 单点分派（TunnelState None/Pending/Active）：send_to/try_send_to 三态（None 直发、Active 帧化发 relay、Pending 丢弃），recv_loop 同三态（None 直通 dispatch、Pending 弃、Active 仅 relay 源解帧后 dispatch）。判据：移植代理策略先列「发送按流量类别查表、接收按源过滤、未激活丢不回退」三张语义表，逐条对参考源行号后再动手——凭「代理=换目标地址」直觉实现会漏掉源过滤与黑洞两半。
- **关联退避公式与 hung_up 计数语义（socks5::retry_connection 直译）**：delay = min(120, failures²/2)+5 秒、failures 封顶 200（封顶只影响延迟输入，300→200→125s）；**成功清零（read_bindaddr m_failures=0）、关联失败 ++、hung_up（控制连接 EOF/错误）不 ++**——长活隧道断线后 5 秒即重连（0²/2+5），连败则指数退避至 125s。控制连接「挂断检测」= 关联完成后对控制流常驻 read（代理在应答 ASSOCIATE 后不再发数据，任何 EOF/字节/错误都判挂断）。判据：重连语义类移植把「计数在哪一步清零/自增」当作一等语义——把 hung_up 也 ++ 会让长活隧道断线退避一路涨到 125s，行为面悄变。
- **共享 socket 单向所有权下的 DHT 出站桥 = UdpOut 枚举（Direct|Relay）**：hub 化后 listen_port UDP 只有一个 tokio socket（UtpGate 持有），DHT（std 线程）不能再 try_clone 直发（隧道帧化必须过 gate）。落法 = `UdpOut::{Direct(StdUdp), Relay(UnboundedSender, local_addr)}`：Relay 臂 `tx.send`（unbounded 非阻塞，std 线程安全）→ gate 的 tokio pump 任务消费后走同一 send_to 三态分派——**DHT 出站与 uTP 出站共享同一隧道决策点**，None 直发/Pending 丢弃/Active 帧化全部一致。判据：两个运行时（std 线程 + tokio）共享一条有状态发送路径时，桥接通道的消费端必须挂在「状态机本体」上而不是复制一份策略。
- **实现定义偏差登记（沿 wheel 六/七登记惯例）**：①隧道代理取**首个 BT 任务**的 socks5 代理（进程级单例 first-wins；libtorrent 是 session 级全局代理，ezr 代理为任务级命名代理，无全局键——后续任务不同代理共享首隧道）；②proxy_peer_connections/proxy_tracker_connections 两旋钮未建模，取 libtorrent 默认同真口径（接收未激活期全弃）；③send_local_ep（ASSOCIATE 携带本地监听端点选项）未建模，恒 0.0.0.0:0（与轮六 via_socks5 一致）；④BND.ADDR 0.0.0.0 以代理服务器解析 IP 补全（轮六口径沿袭，严格优于 RC_2_1 本尊——其 BND 0.0.0.0 时源过滤永不命中）；⑤BND ATYP=4（IPv6）接受（RC_2_1 TORRENT_ASSERT_FAIL 不支持，Rust 帧层原生 v6=超集）；⑥隧道重试延时测试可注入（enable_tunnel_with，产品走 libtorrent 公式）。

## libtorrent v2.1.x 余量移植轮九：uTP hub v6 双栈 + DHT 出站 v6 化 + 边界 piece 选中段优先申领（20261219，six-pack/coder）追加
- **UDP 双栈 = 双 socket（v4 + IPV6_V6ONLY v6）族路由，不用单双栈 socket**：UtpGate 改 sock4/sock6 双 Option 字段 + sock_for(dst) 按目标族选 socket——隧道 Active 期「帧按 DST 族打包（ATYP 1/4）、按 RELAY 族选 socket 发送」（RC_2_1 wrap 语义：帧头 ATYP 只看目标 ep，帧的去向 socket 只看 relay 地址族）；v6 socket 必须 V6ONLY 绑定，与 v4 同端口共存且**杜绝 v4-mapped 源**（recv 侧零归一化成本）；v4-only 降级形态（from_std 按本地地址族感知归位）v6 目标恒丢弃=能力降级静默。判据：std 在 AF_INET6 socket 上 sendto sockaddr_in 会 EINVAL——「单 socket 通吃两族」在 Rust std 侧不成立，boost asio 的同形态不能直接平移。
- **DHT 出站 UdpOut 化统一 v4/v6（sock_v6: Option<UdpOut>）**：start_shared(entries, _port, pkt_rx, out_v4, out_v6) 双参数——产品把同一条 gate relay 通道 clone 成两个 UdpOut::Relay（v4/v6 各持一份），gate 成为唯一决策点（直连族路由 / 隧道全量透传一致）；**修复轮五以来 start_shared 自绑 ("::", v4_port) 与 gate v4 绑定 EADDRINUSE 冲突 → sock_v6 恒 None 的死绑缺陷**（shared 模式 v6 出站此前静默全弃）；standalone start 改 bind_udp_v6_only（socket2 set_only_v6）修复同族冲突。判据：Linux 默认 bindv6only=0 下，[::]:p 与 0.0.0.0:p 重叠——「先绑 0.0.0.0 再绑 :: 必 EADDRINUSE」，任何「v6 自绑兜底」写法都要先核这条。
- **边界 piece 申领序 = claim_visit_begins 选中段优先（轮十三登记优化口销项）**：request_blocks_of_piece 的块枚举从线性铺开改为 write_plan(piece) 派生的申领序（选中段相交块先、未选段块后，各段内升序稳定）——未选中前缀不再先占管线，选中字节提前到手（64KiB/s×1MiB 前缀 ≈14-16s 的 0% 窗压缩），piece 总时长与字节守恒不变。判据：「调度先下什么」类优化只动枚举序不动守卫语义（inflight/claimed/endgame 判定逐块不变），测试锚 = peer_out 真通道排空收集 Request.begin 序。
- **tokio try_send_to 依赖 socket 已注册（readiness 门）**：从未被 poll 过的 socket 走 try 臂恒 WouldBlock（tokio try_io 语义）——产品所有 try 调用点都在 recv 循环常驻（注册后）或 async send_to（首包注册）之后；connect() 的本地地址取 local_addr_for(dst)（族匹配 socket），v4-only gate 对 v6 目标 connect 返回 io error。判据：新增「双 socket 字段」时，凡 try_* 臂的可用性以「该 socket 是否有常驻 recv 任务」为前提建模。

## coder 轮十（20261219）追加
- **BT TCP 监听双栈化（销轮九「0.0.0.0-only」登记边界，与轮九 UDP 口径同构）**：bind_bt_listener 改三元组（v4 必选 + v6 Option + warnings），v6 臂 = crate listen::bind_tcp_v6_only（socket2 IPV6+STREAM set_only_v6(true) 绑 [::]:同端口）——TCP 与 UDP 同一判据：Linux bindv6only=0 下 [::]:p 与 0.0.0.0:p 重叠，必须 V6ONLY 显式置位才能同端口共存；单双栈 socket 形态沿轮九裁决不采纳。v6 绑定失败静默 None（沿袭「IPv6 失败静默」口径），v4 回退随机端口后 v6 跟随实际端口。
- **accept_either 双臂受理**：run 循环 TCP 臂从 listener.accept() 换 accept_either(&v4, v6.as_deref())（Some 时 tokio::select! 双 accept、None 直连 v4）——TcpListener::accept 取消安全，select 每轮丢弃另一半合法；入站 v6 peer 全链零改动受益：spawn_incoming_peer/同 IP 去重/黑名单/ConnStat 全按 SocketAddr/IpAddr 天然族无关（v6 地址显示 [::1]:p 直达 UI）。
- **EngineShared 双监听字段模式**：bt_listener6_std: Option<std TcpListener> + bt_listener6: OnceLock<Option<Arc<tokio TcpListener>>>（Option 包在 OnceLock 内层——None 是合法终态非未初始化，get_or_init 只跑一次）；构造点同步面 5 处（start/for_test/shared_for_tests/shared_free/supervisor test_shared），漏一处即编译错（结构体字面量穷举）——全量字段结构体的字段增补以编译错为完整性闸门，无需 grep 兜底。
- **测试构造的 v6 挂载选择**：shared_for_tests 挂真实 v6 同端口监听（v4 test_listener 端口 → bind_tcp_v6_only 同端口，e2e 可拨 [::1]）；for_test/shared_free/supervisor 等纯单测构造点恒 None（不付 fd 成本、不缩测试隔离）。

## coder 轮十一（20261219）追加
- **BEP-47 读侧单点 = TorrentFile.is_pad_file()（attrs.p ∥ .pad/ 路径段超集）**：FileAttrs{pad,symlink,hidden,executable,readonly} 从 attr 字符串逐字符解析（'r' = 轮十登记口径保留旗标零行为，libtorrent RC_2_1 读侧仅 p/h/x/l——torrent_info.cpp L339-349 锚点；未知字符忽略 BEP-47 明文）；symlink path 键解析为相对种子根目录目标串。V2TreeFile 由三元组改结构体（path/length/root/attrs/symlink_target）——解构点 7 处机械迁移。
- **v2 pad 叶完全透明**：V2Verify::new 对 pad 叶跳过且不推进 acc（不占 v2 地址空间、不要求 pieces root、不入校验器）——放错顺序会把 pad 计入 v2 偏移使后续文件 start 全体错位（实测红过）；hybrid 一致性比对两侧都按 is_pad_file 过滤（第三方种子把 pad 叶放 v2 树也能解析）。
- **pad 字节布局语义全部由 PieceMap 承载（BtFile 零字段增量）**：pad[i] = is_pad_path(path)（new/new_v2）∥ meta.files[i].is_pad_file()（for_meta 同下标对齐，files.len() 不匹配回退路径判定）；write_plan 跳 pad 文件；covered = selected ∥ pad（v1 布局；v2 布局 pad 不贡献覆盖——v2 层 pad 不可校验）；selected_total 排除 pad。下游统计（selected_bytes_of_piece/per_file_selected_bytes/partial_selected_bytes）全走 write_plan → pad 字节自动不计入 downloaded 与任务总量。
- **pad-only 块三挂点**（pad < piece_len ⇒ pad-only piece 恒不存在于合规种子，pad_only_pieces()/verify_zero_piece 为畸形种子防御态；但 pad-only 16KiB 块在 piece_len > 块长时普遍存在——pad 直接续接真实数据尾，块全落 pad 需 pad 跨过整块边界）：①claim_visit_begins 用 real_file_spans 判定，全 pad 块不申领；②assemble_piece 对 pad-only 块注入合成零块再 assemble_contiguous（on_block 与 sidecar 恢复两臂同源；零块不进 partial 不落 sidecar）；③endgame_active 跳过 pad-only 块（否则 endgame 永假卡死收尾）。上传侧 upload_read_plan 产出 UploadSrc::File|Zeros（pad 区间零段免读盘、read_upload_blocks 的 Zeros 臂必须计入 filled——漏计 = 计划恒判 None，本轮实测红点）；read_piece_from_disk 零初始化 + 仅读选中段天然满足「pad 区以零参与校验」。
- **pad-only piece 预填**：引擎启动 pad_only_pieces() ∩ verify_zero_piece（v1 层全零 SHA-1）→ done；预填循环 is_pad_only(p) 短路（免盘验免 trusted_done 门）；预填失败不插 done → 永不完成（BEP-47「内部不一致种子无法完成下载」同构）。
- **mktorrent 对齐插入锚定 libtorrent RC_2_1 canonicalize**：pad 前置于未对齐非空文件（add_pad_file `fe.size > 0` 锚——空文件前不插 pad，本轮实测修正旧断言）、pad 命名 .pad/<pad_len>（BEP-47 推荐 [".pad","N"] + create_torrent.cpp snprintf 锚）、pad 条目写 attr "p"；v1 由 MktInput.optimize_alignment 门控（默认 true，qBt「优化对齐」勾选锚——qBt 恒传 optimize_alignment 旗标；CLI --no-optimize-alignment 关闭）；hybrid 恒对齐（BEP-52 跨格式字节等同强制，flag 不作用）；v2-only 恒无 pad（对齐间隙隐式）。
- **UI 树排除 pad 的对账前提**：树与进度按路径匹配（file_dl find by path / dir_dl 前缀和），故 bt_prog_files 保留全量文件表（与引擎 bt_file_bytes 向量下标对齐——exact 快路径依赖 len 相等）、只过滤 bt_build_tree 输入；files_in_metainfo_order 对 pad 强制 selected=false（不在树中 sel 表无键，默认 true 臂会误放行）。删除语义天然安全：pad 恒未选 → delete_deselected_files 的 was-selected 门永不触发。

## 引擎编排层下沉 libtorrent 的四项边界决策（20261220 architect 轮追加）
- **EngineShared 瘦身 = BT 资源面单源 BtShared（libtorrent::engine::shared.rs）**：引擎消费的全部 EngineShared 方法（is_blacklisted/blacklist_add_with/note_peer_v2/peer_supports_v2/bt_tracker_client/dl·ul_throttle/utp_hub/bt_listener(6)/upload_read_permits/bt_udp_port）经 grep 实测**外部零调用方**后整体迁入 BtShared；EngineShared 保留纯 HTTP 面（pool/http_dl/host_limits/client_for）+ `bt: Arc<BtShared>` + dht/lsd 访问器。**判据：进程级共享状态类型按「消费方集合」切分——某字段簇只有引擎消费就随引擎走；两端共用（throttle 桶）持同一 Arc 实例，热调语义不变**。
- **黑名单持久化倒置为 BanSink 注入**：原 EngineShared.blacklist_add_with 直写 crate::model::blacklist::record（ezr 路径）；下沉后 BtShared 持内存态黑名单 + `ban_sink: Option<BanSink>`（Arc<dyn Fn(IpAddr,&str)+Send+Sync>），ezr start() 用 blacklist.yaml 路径构造闭包注入。**判据：协议库只管内存态语义，落盘副作用以回调注入；库不得反向依赖宿主的持久化模块**。
- **BT 事件桥：BtEvt（libtorrent::engine::BtEvt）+ ezr 单点映射**：引擎不再感知应用事件枚举——9 个 BT 变体（BtPeers/BtConns/BtProgress/BtDone/BtTrackers/BtStopped/BtFailed/BtVerified/Toast）在 libtorrent 定义 BtEvt（payload 全为协议侧类型）；ezr engine/mod.rs `bt_evt_relay`（mpsc 中继任务）+ `map_bt_evt`（单点逐变体映射）桥回 Evt，保序零丢失；app/UI/Evt 零改动。**判据：跨 crate 的事件面以「低层自有事件枚举 + 高层单点适配缝」解耦，映射收口一处（arch_check 规则 23 锁死）；relay 的单消费者转发保序，64 缓冲为背压窗**。
- **测试计数随迁移重排，且消除了历史双份计数**：引擎族 190 测试此前在 `cargo test --bin`（1620 基线内）与 `tests/hardening_g_live.rs`（#[path] 直接含 src/bt/mod.rs → 编译进其测试树）**双份重复运行**；下沉后归位 `cargo test -p libtorrent` 单份（342→532 精确 +190）。对账公式：bin 1620+crate 342+集成 2876 = 4838（含 190×2 双计）→ 新 bin 1430+crate 532+集成 2496 = 4458（单计）；差 380 = 双计消除，**零失败零回归**。**判据：#[path] 手搭测试树会把被含文件的 cfg(test) 测试一并编译——引擎搬家时新基线对账必须按「测试归属」而非「总数守恒」复算，双计消除是重构收益不是回归**。
- **跨 crate 测试辅助的可见性陷阱**：libtorrent 内 cfg(test) 项（BtShared::for_test/shared_for_tests）对 ezr 的测试构建不可见（cfg(test) 随编译单元激活）——ezr 侧测试构造 BtShared 一律走 pub 的 `BtShared::new`（单构造函数，测试与生产同形）；libtorrent 自身测试用 crate 内 cfg(test) 助手。**判据：跨 crate 复用的测试构造器不能做成 cfg(test)——公开一个全参构造函数让宿主侧测试填测试值**。
- **flags_case/make_meta 升 pub 的判据**：ezr 属性测试（property_tests.rs）引用 crate::bt::engine::flags_case，原经 cfg(test) 再导出跨 crate 后失效——纯函数（无 IO 无测试依赖）升为 libtorrent::engine 正式 pub API；有测试依赖的助手（make_meta_files）留在 tests 模块。**判据：跨 crate 测试引用的项按依赖纯度分流——纯函数上提为正式 API，带测试依赖的随测试树走**。
- **ClientPool 工厂注入保住 dns/redirect 收口**：reqwest 客户端池（client_for/指纹缓存/build_endpoint_client）下沉 libtorrent::proxy，但 base builder 的 ezr 专属配置（BuiltinResolver DNS、redirect 上限）不随迁——ClientPool::new(impl Fn()->reqwest::ClientBuilder) 工厂注入，ezr start() 传 base_client_builder。**判据：下沉「客户端池」这类机制时，策略（builder 配置）与机制（池化/指纹）分离——机制下沉，策略留宿主以闭包/工厂注入**。
- **arch_check.sh 新增规则 20–23（阳性对照四则实测）**：20 bt 门面纯再导出（禁 fn 定义）；21 BT 契约类型（BtShared/BtEvt/BtConnView/BtTaskCmd/BtSpec）只在 libtorrent 定义（pattern 须含 `{;:` 覆盖 unit-struct）；22 libtorrent 零 ezr 专属路径（pattern 须 `submodule::` 全匹配防 sidecar_path_of 误报——词表边界陷阱）；23 BtEvt 解包单源 engine/mod.rs。另把预存违规 EVR_QAPROBE 环境直读（app/engine/evt.rs）按规则 8 收口到 model/config.rs qa_probe_path()（行为等价：同刻读 env，QA 探针契约不变）。

## QA 销项轮（20261220）追加
- **metasession eh metadata_size 进 UI total（QA 套件发现的产品缺陷，最小修复）**：对端扩展握手声明的 metadata_size 先前只入会话局部变量，shard.total 仍随首帧 data 才落——UI 元数据窗口在「已连接未收片」阶段显示 0/0（n 未知），违背 spec 17-05「total=65536 → 状态行 0/4」权威口径。修复 = eh 分支学到 metadata_size 时播种 shard.total（is_none 守卫，data 帧语义不变）——周期 Progress 携真实 total，n=⌈total/16KiB⌉ 提前可见；assemble/digest 路径零改动。
- **ezr-mktorrent CLI 树嵌套能力缺口（登记观察）**：多文件 rels = 裸文件名（BEP-3 修正后 CLI 不表达子目录层级，输入路径中段目录被丢弃）——核心 build 侧树序/嵌套支持在（engine 解析嵌套 path 正常），CLI 层无法建嵌套种子；需嵌套 fixture 的测试用例由 QA 侧手工构 info 字典承载（suite_add_bt._mk_wide_nested 先例：落盘 root/sub/fXX.bin + info.files path=[sub,fXX.bin] + pieces 按文件序拼接 SHA-1）。
- **CRAP/DRY 当期面（QA 轮度量）**：CRAP 受限近似（bin+crate 双 lcov 合并）ACTIONABLE 62、最高 7.6（comp=7 高覆盖形态族，历史基线 103/27+ 显著收敛）；PMD cpd（ezr src+libtorrent src 双目录、min-tokens 70）223 对 2962 行（基线 261 对为单目录口径，扩面反降）。

## coder 销项轮（20261220）追加

- **ezr-mktorrent rels 推导口径（v1.68，覆 D167 v1.67 定案——操作者裁决）**：单文件 = name/rel 均取 file_name（不变）；单目录 = 递归整树（read_dir 按 file_name 排序、空目录跳过、零长文件保留、symlink 跳过），name 默认目录名；多输入 = 各输入 canonicalize 后取 Normal 分量最长公共前缀为公共父目录，rel = 相对公共父目录完整树径（目录输入先拼自身相对段再递归）；公共父目录不存在（无共享 Normal 分量）→ exit 2。同目录平铺输入在公共父目录 = 该目录时 rels 退化为裸文件名——与 v1.67 前行为一致，QA runner 建种入口零破坏。锚点：ezr-mktorrent.rs derive_inputs/expand_dir/common_ancestor/relative_components。
- **QA-BE-25 ④⑤ 验收载体升级为引擎级 e2e（v1.68，覆 qa/09 v1.67 定案——操作者裁决）**：④ engine_utp_inbound_claim_download_e2e + utp_hub claim_is_once_per_inbound_stream；⑤ engine_socks5_udp_tunnel_download_e2e + utp_hub_tunnel_first_wins_pins_first_proxy + spawn_fake_socks5_udp_relay（全双工分帧 relay，hangup 仅首连）；fake_utp_seeder 改循环受理（重拨场景复用同一 fixture）。既有 gate 层三态单测族不变。
；architect 展示层协议库隔离轮（20261221）：①引擎下沉后的 libtorrent 合法消费面普查口径（grep 'libtorrent::' 全 src）：engine/mod.rs（BtEvt 映射单点 + BtShared/BanSink 构造）/bt 门面/engine/nat.rs（upnp 适配）/supervisor（BtSpec·BtTunables 再导出 + ClientPool 工厂）/model（类型再导出）/app/bt_dialog（metainfo·mktorrent 纯数据构造——建种预览合法消费）/bin/ezr-mktorrent；ui 层零命中即规则化 arch_check 规则 24（ui 禁入 libtorrent 导入与内联路径，跳过注释行；阳性对照双向实测）——规则 23 映射单源的展示侧对偶；②arch_check 编号账目修正：20261205「规则 20 base64 单源」与 20261220「规则 20 bt 门面纯度」编号碰撞，后者重编号 25（[FAIL]/[OK] 消息文本无编号、零行为面），头注与 README 计数同步 25。
；hardender 变异消费面加固轮（20261221）：superseed 引擎契约登记——`SuperSeedState::assign` 在引擎侧唯一调用点（engine/mod.rs:1034）恒传 `prev=None`，`prev=Some(_)` 与 `release_piece` 的释放-重选路径属测试域防御性设计；变异加固下该面呈等价（remove 与 insert-overwrite 终态同 map），失效条件 = 引擎改传 Some(prev) 或复用旧分配做跳片（届时 release_piece 守卫语义即承重，须补 prev≠stored 的行为锁定测试）。锚点：libtorrent/src/superseed.rs assign/release_piece、libtorrent/tests/hardening_protocol.rs（本轮 18 测独立加固套件，产品源文件零编辑）。
