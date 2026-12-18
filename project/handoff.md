# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/coder（20261218 移植专项第二轮 qbt-merge-and-port-2：qBt 门面并入 + 反吸血/IPv6/super-seeding/BEP-51 补全）**
> 路径：specifier（锁值同步轮归档）✓ → coder 专项轮一（BT 引擎整体移植 + 文档精简）✓ → **coder 专项轮二（本轮）**
> 会话：six-pack-coder-qbt-merge-and-port-2（上游交接 = handoff.md 历史总账 + 操作者 chat 指令「代理仍旧使用原来的任务级代理」延续原授权：移植 qBittorrent v5.3.1 + libtorrent v2.1.x，全面移除旧 BT 代码只留 UI，旧 spec/代码/测试/qa/经验文档一并精简；ezr 不做旧版本兼容）
> 环境：rustup 经 rsproxy（stable 1.100.1 + nightly + rustfmt/clippy）；参照物 qbittorrent release-5.3.1 与 libtorrent v2.1.3 在 .tools/；APS bb v1.13.232（parser/dry-checker 可用）；RAG 索引已刷新（20261218 10:11，270 文件/2403 分块）。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP/HTTPS 内核 + BT 引擎 + TUI）。**需求权威 = mission.md v2.0（移植基线）+ mission/phase-01.md（HTTP 沿袭有效）+ mission/phase-port.md v1.1（BT 移植期需求，含第二轮增补 FR-PORT-08…11）**；旧 v1.78 大纲、phase-02…05、features 07–10/14–18、对应 qa 套件与 5 个 bt runner 已随旧自研引擎退役删除。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| 历轮（至 specifier 锁值轮） | HTTP 内核 phase-01 全量 + 旧自研 BT 引擎 + MDM | BT 面随移植替换；HTTP 面保留 | HTTP/UI 面本轮全量复验绿 |
| coder 专项轮一 | crates/libtorrent v2.1.3 Rust 重写（19 模块→轮二 20 模块）+ crates/qbittorrent + src/bt 接缝重写 + 文档精简（mission v2.0/phase-port/features·qa 19/notes 重写） | 已交付；qbittorrent 独立 crate 于轮二并入 src/bt/qbt | 轮一：lt 93P/qbt 8P/ezr bin 1446P |
| **coder 专项轮二（本轮）** | **src/bt/qbt/ 门面并入**（mod/download_priority/info_hash（含 PeerInfo）/resume_data_storage/session 五文件；Cargo 仅剩 libtorrent path 依赖；tempfile 移 dev-deps；旧接缝死面 BtError/REQUEST_BLOCK_LEN 移除） | 已交付 | 编译零错零 fmt 差异；ezr bin 1456P/0F |
| 同上 | **FR-PORT-08 反吸血**：ip_filter 模块 + session 入站拒连 + actor 拨号拒连 + blacklist 启动灌入 + **坏片封禁链**（recheck 失败→断开+会话级封禁+PeerBanned 告警→blacklist.yaml 持久化） | 已交付 | ip_filter 单测 + 拨号拒连 e2e + 坏片封禁 e2e + blacklist 单测全绿 |
| 同上 | **FR-PORT-09 IPv6 紧凑面**：tracker peers6 18 字节 + DHT values 6/18 双宽度 + LSD v4/v6 双多播锚（发送臂双投递） | 已交付 | tracker/dht/lsd 单测全绿 |
| 同上 | **FR-PORT-10 super-seeding**：不广播位图逐 have/独占分配/完成再分配/请求拒绝/关断补齐 + TorrentParams/TorrentCmd/LoadTorrentParams/BtTaskCmd::SetSuperSeeding/Cmd::BtSetSuperSeeding/S 键全链开关 + BtTaskData 注册表持久化 | 已交付 | 协议级直连测试 + 回环 e2e 变体 + S 键双测试全绿 |
| 同上 | **FR-PORT-11 DHT BEP-51**：sample_infohashes 客户端查询/节点响应分支/≤20 抽样/interval 21600 缓存窗 | 已交付 | dht 5 项新单测全绿 |
| 同上 | **入站路径缺陷修复**：PeerEvent::Bitfield 后未刷新兴趣（真实世界种子连入下载方永远收不到请求） | 已修复 | 坏片 e2e 依赖此路径，全绿 |
| 同上 | **死件清理**：tests/hardening/{bt,bt_vocab_hard}.rs（旧引擎自包含桩，零引用且指向已删模块）、Writing 块态、dht/lsd/metasession 测试外死面、10+ 未用导入 | 已交付 | clippy 警告 43→27（余项均为测试覆盖 API 面） |
| 同上 | **文档同步**：phase-port.md v1.1（结构注记 + FR-PORT-08…11 + 遗留瘦身）、features/qa 19 扩至 9 场景/11 用例、notes 三文件增补 + INDEX | 已交付 | APS parser+dry-check 跑通，findings 4 条均为中文分词假阳性（人工复核不改文本，aps.md 既定口径） |

### 遗留与未移植面（当前有效，待后续轮次裁决）
- **协议扩展未移植**：uTP（BEP-29）、MSE/PE 加密、HTTPS/i2p/socks tracker 通道、DHT BEP-32 IPv6 节点表、LSD v6 组播接收（双锚发送臂已落、入组收包未接）、share-mode、磁盘 IO 线程池与预读、BEP-40/v2 torrent、piece picker 文件级优先级边界精调、tracker/DHT/lsd IPv6 真实外场验证（本地回环已验）。
- **传输面收敛**：WebRTC DataChannel 与 ws(s) tracker ws 通道随 lt 2.1.3 参照面退役（TCP/HTTP/UDP only）。
- **代理面**：磁力会话 MetaSessionSpec 无代理通道；BtTaskCmd::Reconfigure 携带 proxy_endpoint 但接缝层未下传（lt 参照为 session 级 proxy）。
- **clippy 余项**：27 条均为测试覆盖 API 面的 dead_code（qbt 门面 from_lt/DownloadPriority 等——测试内消费、bin 构建不可见），非缺陷。
- **PTY verify 家族**：harness PTY 脚本未随移植重跑（UI 零改动 + ui:: 单测全绿）；端到端 PTY 复验归 QA 轮。
- **ezr-demo 镜像**：仓外演示件零改动，两处旧文案漂移沿袭待操作者裁决。
- **种子健康度 x2/y2 括号段**：tracker 无 complete 字段时的省略口径未单测锁定（QA-LP-06 泛面覆盖）。

### 实现定义值登记
- 移植期无 D 值链；FR-PORT-01…11 语义即基线（phase-port.md §二）。
- 关键移植口径：peer_id 指纹 `-LT2130-`；字节布局基准 = metainfo 原序；多文件路径含种子根名前缀；checking 完成前不发位图；DHT 引导 = 主机名:端口；fastresume = qBt BT_backup 键族；BEP-51 interval=21600/samples≤20/reservoir 抽样（lt dht_storage.cpp 同源）；super-seeding 独占按 assign_map + full_bitfield_sent 守卫；LSD 双多播锚 Host 恒 v4 形态。

## 二、当前产出情况

### 本会话产物清单
1. `project/ezr/src/bt/qbt/`：qBittorrent 门面并入（五文件；原 crates/qbittorrent 退役删除），Cargo.toml 仅剩 libtorrent path 依赖。
2. `project/ezr/crates/libtorrent/src/`：ip_filter.rs（轮一末已建）+ dht.rs BEP-51（sample_infohashes 全面）+ lsd.rs v6 双锚 + torrent.rs super-seeding 语义块/坏片封禁臂/入站位图兴趣刷新 + alert.rs PeerBanned/banned_peer + session.rs 过滤器接线 + 坏片/超种 e2e 测试两件。
3. `project/ezr/src/`：BtSpec/BtTaskData super_seeding 字段、BtTaskCmd::SetSuperSeeding、Cmd::BtSetSuperSeeding、engine 分发器 PeerBanned→blacklist 持久化、tasks.rs toggle_super_seeding + S 键路由、S 键/黑名单封禁测试。
4. 清理：tests/hardening/{bt,bt_vocab_hard}.rs 删除；BtError/REQUEST_BLOCK_LEN/unreachable_alert_sink/BlockState::Writing/dht·lsd·metasession 死面移除；未用导入与 mut 修正。
5. 文档：phase-port.md v1.1、features/19（+4 场景）、qa/19（QA-LP-08…11 四行）、notes/{architecture,testing,environment}.md 增补 13 条 + INDEX 行更新；RAG 索引刷新。

### 验证证据
| 验证项 | 结果 | 命令（cwd 标注） |
|---|---|---|
| libtorrent crate | **112P/0F**（含回环/磁力/超种/坏片封禁 e2e 四件） | `cargo test --lib`（cwd = crates/libtorrent） |
| ezr 主 bin（单测+属性） | **1456P/0F** | `cargo test --bin ezr`（cwd = project/ezr） |
| hardening 集成 | **g_live 1026P + g_main 2P + g_proxy 1P / 0F** | `cargo test --test hardening_g_live` 等 |
| 辅助 bins | **71P/0F**（mktorrent 1 + proxy 24 + fixture 46） | `cargo test --bin ezr-mktorrent --bin ezr-proxy --bin ezr-fixture` |
| 格式化 | `cargo fmt --all --check` 零差异 | — |
| clippy | bin 构建 0 错误；警告 27（全为测试覆盖 API 面 dead_code，见遗留） | `cargo clippy --bin ezr` |
| APS | parser rc=0（41 步骤全解析）+ dry-check 4 findings 人工复核 = 中文分词假阳性 | `(cd .tools/… && bb gherkin-parser … && bb gherkin-ir-dry-checker …)` |
| RAG | 增量索引 270 文件/2403 分块，status OK | `bin/rag/rag index project --types '*'` |

### 对账口径
- **总测试面 ≈ 2668P/0F**（112 + 1456 + 1026 + 3 + 71）；较轮一 +30（lt 18：BEP-5×5 + super-seeding×2 + 坏片×1 + lsd×1 + 轮一轮际 dht/tracker 增量；ezr 8：S 键×2 + qbt 门面随迁 8−2 + live 10；净额以测试名对账）。
- UI 承诺保持：除新增 S 键（任务级开关 + toast）外零改动；ui:: 全族测试绿；features/11-trackers-window 沿袭。
- 文档对账：phase-port v1.0→v1.1；feature 19 由 5→9 场景；qa 19 由 7→11 用例；notes +13 条；无文档删除。

### 待办与待批
- 无 blocked。归 cleaner：clippy 27 条测试覆盖 API 面的 dead_code 处置（cfg 门控或保留裁决）+ 移植面 CRAP/DRY；归 architect：src/bt/qbt 并入后的模块边界与 lt 内部 API 可见性审查；归 QA：PTY 端到端复验 + features/19 九场景判据执行化 + tracker v6 外场；归操作者：ezr-demo 文案漂移销项裁决。

### 移交建议
- **six-pack/cleaner**（首选）：dead_code 处置 + 移植面一致性审查；后续 **architect** 审 crate 边界；**QA** 轮跑 PTY 面与 19 判据。
- 续跑移植深度（uTP/MSE/v2 等）需操作者显式授权开新轮。
