# QA 套件 · 19-libtorrent-port BT 引擎移植基线（期号 port，v1.1 增补）

> 对应规格：`project/features/19-libtorrent-port.feature`（9 场景）。
> 需求依据：`project/mission/phase-port.md` FR-PORT-01…11（v1.1）。
> 行为口径：BT 引擎 = libtorrent v2.1.3 核心 Rust 重写（crates/libtorrent）+
> qBittorrent v5.3.1 应用层移植（src/bt/qbt，原独立 crate 已并入）；ezr 接缝层只做
> 事件契约适配，UI 零改动；ezr 不做旧版本兼容。
> 验证三层：协议/算法单测（crates/libtorrent + src/bt/qbt，每模块内嵌）、
> 进程内回环端到端（session.rs e2e）、ezr 应用面回归（src/tests 全量）。

## 环境前置

- cargo 双 crate（ezr + libtorrent path 依赖；qBt 门面在 src/bt/qbt）；rsproxy 镜像；nightly 工具链。
- 回环 e2e 无外部网络依赖（双会话 127.0.0.1 + 进程内 DHT 节点 + 元数据 fixture）。

## 用例表

| 用例 | 对应场景 | 操作 | 判据 | 结果 |
|---|---|---|---|---|
| QA-LP-01 引擎回环下载 | 19-libtorrent-port-01 | `libtorrent::session::tests::full_download_loopback_between_two_sessions` | 30s 内 state=Seeding；done_pieces=2；downloaded=总字节；落盘与种子逐字节一致；种子方 Seeding | PASS |
| QA-LP-02 磁力元数据获取 | 19-libtorrent-port-02 | `libtorrent::session::tests::magnet_metadata_via_in_process_dht` + `bt::metasession::tests::magnet_metadata_fetch_via_direct_peer` | 30s 内 MetadataReceived；infohash 校验通过；任务名/大小一致；ezr 接缝层 MetaEvent::Progress/Ready 契约成立 | PASS |
| QA-LP-03 元数据序字节布局 | 19-libtorrent-port-03 | `file_storage::tests::byte_layout_follows_metainfo_order_not_tree_order` + `torrent_info::tests::interleaved_multifile_layout_keeps_metainfo_order` + `storage::tests::write_read_and_piece_hash_round_trip` | 交错布局 file_at_offset 按 metainfo 序；跨文件写读往返一致；整片哈希校验通过 | PASS |
| QA-LP-04 校验后位图与采信 | 19-libtorrent-port-04（部分） | `piece_picker` 全族 + `torrent` actor 停发位图守卫（回环 e2e 内隐式） | checking 期不发位图；校验完成补发；trusted/recheck 两臂取数正确 | PASS |
| QA-LP-05 客户端识别与指纹 | 19-libtorrent-port-04 | `peer_id::tests`（peer_id_shape/session_stable/client_display_*） + `property_tests::prop_peer_id_shape_and_session_stability` | 指纹 -LT2130-；v 自报名优先；识别表映射；会话级稳定 | PASS |
| QA-LP-06 事件契约保持 | 19-libtorrent-port-05 | `src/bt/engine.rs` alert_to_evt 单测面 + ezr 全量回归（1446P） | BtProgress/BtConns/BtTrackers/BtVerified/BtDone/BtStopped/BtFailed 字段与语义保持；UI 测试全绿 | PASS |
| QA-LP-07 fastresume 持久化 | FR-PORT-07 | `resume_data::tests::round_trip_preserves_all_fields` + `resume_data_storage::tests`（fastresume_store_load_round_trip/torrent_sidecar_store_and_load） | qBt 键族往返恒等；BT_backup 落点与清单正确 | PASS |
| QA-LP-08 反吸血 ip_filter | 19-libtorrent-port-06 | `ip_filter::tests`（单 IP/CIDR/bulk_add/access 判定）+ `session::tests::ip_filter_blocks_seed_peer_from_connecting`（拨号拒连）+ `session::tests::bad_piece_gets_peer_banned_from_session`（坏片封禁链）+ `model::blacklist::tests` + `engine` 启动种子灌入 | 入站/拨号双臂拒连；坏片→断开+会话级封禁+PeerBanned（bad_piece）→blacklist.yaml 持久化；重启按名单拒连 | PASS |
| QA-LP-09 IPv6 紧凑面 | 19-libtorrent-port-07 | `tracker::tests`（compact_peers_ipv6/response_merges_peers6_into_peer_list 等）+ `dht::tests::values_decode_accepts_ipv6_entries` + `lsd::tests::multicast_endpoints_cover_v4_and_v6_anchors` | peers6 18 字节整条解析并入；半条丢弃；DHT values 双宽度；LSD v4/v6 双多播锚可解析（发送臂双投递） | PASS |
| QA-LP-10 super-seeding | 19-libtorrent-port-08 | `session::tests::super_seeding_seed_announces_per_have_and_guards_requests`（协议级：无位图/独占/再分配）+ `session::tests::full_download_loopback_super_seeding_variant`（回环 e2e）+ `app::tasks::seeding_stop_tests::s_key_*`（S 键全链） | 不广播位图逐 have；未分配片拒供给；Have 后再分配；回环全量下载完成；S 键热切+注册表持久化+非运行态仅落库 | PASS |
| QA-LP-11 DHT BEP-51 | 19-libtorrent-port-09 | `dht::tests::sample_infohashes_query_round_trip` + `sample_reply_encode_and_parse` + `pick_sample_keys_bounded_and_deterministic` + `sample_refresh_due_rule` + `in_process_node_serves_sample_infohashes` | target 必填/畸形拒；interval 截断 21600；num 全量；samples ≤20、同种子确定抽样；interval 窗口内缓存不重抽 | PASS |

## 通过准则

- crates/libtorrent 单测全绿；src/bt/qbt 单测全绿；ezr `cargo test --bin ezr` 全绿；
  辅助 bin（mktorrent/proxy/fixture）测试全绿；hardening 集成（g_main/g_proxy/g_live）全绿。
- 回环 e2e 与磁力 e2e 在本套件登记的可执行测试名上直接核销（非 PTY 脚本依赖）。

## 遗留登记（归后续轮次）

uTP、MSE/PE 加密、WebRTC 传输、DHT BEP-32 IPv6 节点表、磁盘 IO 池、share-mode、
HTTPS/i2p/socks tracker、v2 torrent、tracker/DHT/lsd IPv6 真实外场验证
（详见 phase-port.md §三）。
