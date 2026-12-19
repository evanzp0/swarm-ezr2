# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/coder（20261219 轮十一：BEP-47 padding files 与扩展文件属性完整面移植 + uTP/hub 遗留自行裁决——crate 342P / mission v1.78 不变 / 规格三层不动（代码先行，spec 后补债沿袭登记））**
> 路径：specifier（20261217 锁值同步）✓ → coder（20261218 crate 化轮）✓ → coder（20261218 余量移植轮）✓ → coder（20261219 轮二～轮十）✓ → **coder（本轮，20261219 轮十一）**
> 会话：six-pack-coder-20261219-11（上游交接 = project/handoff.md 轮十产物 + 操作者 chat 指令「执行 six-pack/coder，授权直接移植 qtorrent v5.3.1 和 libtorrent v2.1.x 代码，用 rust 编写；把剩下的没移植的全部移植完，代码先行，spec 后补，并解决遗留问题（uTP 简化登记/hub 隧道偏差/padding 完整面三项自行决策）」；ezr 不需要兼容旧版本沿袭）
> 环境：nightly 1.103.0（rust-toolchain.toml 钉 channel=nightly，clippy 分块 0 警告基线复核）；rustup 经 rsproxy 前台装齐；pip libtorrent 2.1.3.0 + pyte 经 aliyun 重装于 /home/z/.venv（本轮 venv ML 包裁剪后 pyte 需补装）；测试输出一律重定向日志后读取；磁盘三次 100%（ENOSPC 414 假红）分层清理后完成全量；核心锚点已沉淀 notes。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 MDM 移植 + BT 引擎 + TUI）。需求权威 = `mission.md`（v1.78）+ `mission/phase-01.md` + `phase-02.md`（v1.28）+ `phase-03.md`（v1.4）+ `phase-04.md`（v0.1 计划登记稿——BEP-29 uTP 轮五至轮九落地、**BEP-47 本轮全链落地，phase-04 钦定计划全部销项**）+ `phase-05.md`；ezr 不做旧版本兼容（操作者钦定沿袭）。
- ezr-demo：仓内 TUI 界面演示原型（镜像参照物）。本轮零改动。
- 前轮链条：specifier（20261217）✓ → coder（20261218 crate 化轮）✓ → coder（20261218 余量移植轮）✓ → coder（20261219 轮二：BEP-52 发起侧 + v2-only 磁力 + mktorrent）✓ → coder（轮三：hybrid 融合 + sidecar 落层 + rendezvous 发起侧）✓ → coder（轮四：rendezvous 择优 + 中继守卫）✓ → coder（轮五：uTP 全链 + PEX RC_2_1 对齐 + rasterbar 互操作）✓ → coder（轮六：uTP SACK/RTT-RTO/MTU + socks5 UDP）✓ → coder（轮七：uTP 双基线/Nagle + keepalive）✓ → coder（轮八：UDP hub socks5 透传）✓ → coder（轮九：uTP hub v6 双栈 + DHT 出站 v6 + 申领序）✓ → coder（轮十：BT TCP 监听 v6 双栈）✓ → **coder（本轮：轮十一）**。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| 历轮至 20261219 第十轮 | phase-01/02/05 规格三层 + 产品端全量实现 + MDM 引擎 + 加固测试族 + libtorrent crate（20+ 模块）+ BEP-52 全链 + v2-only 磁力 + mktorrent v2/hybrid + hybrid 融合 + rendezvous 全链 + uTP（BEP-29）全链深化 + PEX 对齐 + socks5 UDP/hub 透传 + v6 双栈全链（TCP/uTP/DHT） | 已交付（历轮 handoff 归档） | 334P（crate）+ 1612P（bin）+ 集成 2860P（轮十基线，含 bin） |
| **coder（本轮，20261219 轮十一）** | **①BEP-47 读侧**：crate metainfo FileAttrs{pad,symlink,hidden,executable,readonly}（attr 字符串逐字符解析：v1 files 条目 + 单文件 info 级 + v2 file tree 叶；'r' 旗标解析保留零行为登记；未知字符忽略）+ symlink path 解析（相对种子根目标）+ TorrentFile/V2TreeFile 携 attrs/symlink_target（V2TreeFile 三元组→结构体，解构点 7 处迁移）+ **v2 pad 叶完全透明**（V2Verify 跳过且不推进 acc：不占 v2 地址空间/免 pieces root/不入校验器；hybrid 一致性两侧按 is_pad_file 过滤）+ TorrentMeta::verify_zero_piece（pad-only piece v1 全零哈希）+ TorrentFile::is_pad_file（attrs.p ∥ .pad/ 路径段超集）；**②传输/校验侧**：PieceMap pad 旗标（BtFile 零字段增量：new/new_v2 路径判定、for_meta 与 meta.files 同下标对齐 attrs）+ write_plan 跳 pad + covered = selected∥pad（v1 布局；v2 布局 pad 不贡献覆盖）+ selected_total 排除 pad + real_file_spans/pad_only_spans/is_pad_only/pad_only_pieces + claim_visit_begins 跳 pad-only 块（不申领不下载）+ assemble_piece 合成零块组装（on_block/sidecar 恢复同源；零块不进 partial 不落 sidecar）+ endgame_active 跳 pad-only 块 + upload_read_plan UploadSrc::File\|Zeros（pad 区间零段免读盘，Zeros 臂计入 filled）+ read_piece_from_disk 零初始化（pad 区以零参与校验天然成立）+ 引擎启动 pad_only_pieces ∩ verify_zero_piece 预填（失败不预填 → 永不完成 = BEP-47 不一致种子语义）；**③选择树**：添加/修改 BT 对话框 bt_build_tree 输入过滤 pad（树整行排除）+ files_in_metainfo_order pad 强制 selected=false + bt_prog_files 保全量（与引擎 bt_file_bytes 下标对齐）+ 任务总量 = 真实文件字节；**④建种侧**：MktInput.optimize_alignment（v1 对齐插入 .pad/<pad_len> + attr "p"，默认开 = qBt「优化对齐」锚；hybrid 恒插 = BEP-52 跨格式强制；v2 恒无；空文件前不插 pad = RC_2_1 fe.size>0 锚）+ ezr-mktorrent --no-optimize-alignment；**⑤遗留自行裁决登记**（见「遗留受限项」：uTP 简化定案 + hub 隧道实现定义定案） | 已交付 | 见下验证证据 |

### 遗留受限项（当前有效）
- **spec 后补债（沿袭，归 Specifier 轮收口）**：phase-04 详述条款未建档（BEP-29 轮五至轮九 + **BEP-47 本轮行为面**——attrs 解析/pad 透明/树排除/不申领不落盘/优化对齐语义）；features/qa 未同步 uTP 全链 + PEX 旗标新语义（qa/15 过时）+ hash 消息 48B（qa/16 相关断言过时）+ 协议列 uTP + PeerTransports utp 键模板裁量 + SACK/RTT-RTO/MTU 探测 + UDP tracker 域名代理 + Nagle 扣留时序 + 双基线/漂移 + hub 透传三态 + 退避重连 + first-wins + hub v6 双栈 + DHT out_v6 + 申领序 + BT TCP 双栈 + **本轮新增面：BEP-47 行为面（attr 五旗标/pad 零校验/树排除/优化对齐）**——Specifier 轮统一收口。
- **BEP-47 实现定义值登记（本轮新 D 值，代码与测试为锚）**：①pad 判定 = attrs.p ∥ `.pad/` 路径段（超集：路径形态 pad 恒零参与，第三方无 attr 旧种子兼容）；②v2 pad 叶不占 v2 地址空间（BEP-52 canonical 树无 pad 叶，第三方 pad 叶透明容忍）；③' r' readonly 与 symlink/hidden/executable 解析暴露但落盘语义未建模（libtorrent 完成时 chmod/建符号链接行为未移植——登记为非建模边界，无对应 config/UI 面）；④pad-only piece 恒不存在于合规种子（pad < piece_len 不变式），pad_only_pieces/verify_zero_piece 为畸形种子防御态；⑤hybrid 恒对齐（optimize_alignment 不作用）、v2 恒无 pad、v1 默认 optimize_alignment=true（CLI --no-optimize-alignment 关闭）。
- **uTP 简化登记（本轮操作者授权自行裁决：定案维持）**：DF 位未置（跨平台 dontfrag 不可移植——与 rasterbar TORRENT_HAS_DONT_FRAGMENT 未定义形态同构）；Nagle 无 set_nagle(false) 运行时开关（与 qBt/libtorrent 默认一致）；uTP 简化登记其余项（选择性 ack/timestamp 全解码、delay-base 校正不进 RTO 按源码口径）沿袭。此三项由「沿袭登记」转为**定案**（操作者 20261219 chat「自行决策即可」授权），后续轮不再回滚。
- **hub 隧道实现定义偏差（本轮操作者授权自行裁决：定案维持，随 config 全局代理键 Specifier 轮复核）**：socks5 隧道代理进程级 first-wins（首个 BT 任务的代理建立单例隧道，后续不同代理共享首隧道）；proxy_peer_connections/proxy_tracker_connections 两旋钮未建模（= libtorrent 默认同真口径：隧道建立即全量代理 peer 与 tracker UDP）；send_local_ep 未建模（恒 0.0.0.0:0）；BND 0.0.0.0 解析为代理 IP（轮六口径，严格优于 RC_2_1 本尊）；BND v6 接受（超集）。裁决理由：两旋钮在 libtorrent 默认即全开，ezr 现行为与默认同真一致；改建模需新增 config 全局代理键面（归 Specifier 轮与模板修订一并裁决）。
- 沿袭未动：demo 镜像漂移两处（v1.77 登记）；QA fixture 可执行化（「先试 uTP 回退 TCP」「PEX 旗标新语义」「协议列 uTP」接线归 QA 轮）；LSD 多播端到端沙箱受限；PTY verify 家族沿袭失败（不修）；引擎编排层下沉 libtorrent（需先解耦 EngineShared/sidecar/testenv）；4 config 键（bt.super_seeding/anonymous_mode/upnp/natpmp）产品端已全接线、缺口仅在授权模板文档侧——归 Specifier 轮。
- 工具链：cargo 须 PATH 注入（project/ezr/scripts/env.sh：PATH + RUSTUP_DIST_SERVER/RUSTUP_UPDATE_ROOT=rsproxy）。
- **环境纪律（沿袭 + 本轮新增，详见 notes/environment.md 轮十一）**：①被杀任务/执行器重启的段产物视为零、前台 ≤595s 分块跑；②nightly 1.103 target 新布局（产物在 build/<hash>/out/）；③磁盘 9.9G 盘 100% 三连——ENOSPC 使 bin 全量 414 假红，分层清理（target/build+deps 全删 1.9G、my-project 备份副本 target/ 535M、venv 无关 ML 包 ~2.5G）后余量 ≥1.8G 才稳跑；④venv 裁剪后 pyte/wcwidth 需 aliyun pip 补装（libtorrent 2.1.3.0 存活）。
- **工具显示伪影纪律（沿袭）**：bash 通道回显吞 `[m` 形态序列——文件内容核对必须 Read/python 布尔断言。
- **rm -rf 纪律（沿袭）**：rm -rf 自己 cwd 会杀死后续命令 spawn（testing.md 条目）。
- **测试输出纪律（沿袭）**：cargo test 编译贴 600s 工具窗——一律 `> log` 落盘 + 轮询 tail，禁管道下游消费器；长编译前台分块跑。
- 本轮无 blocked 事项。

### 实现定义值登记
- 本轮新 D 值见「遗留受限项」BEP-47 实现定义值登记五条（规格三层未动——代码先行授权）；行为面以代码与测试为锚：
  - 读侧锚点：`libtorrent/src/metainfo.rs`（FileAttrs::parse/encode、parse_attr_of/parse_symlink_target、V2Verify::new 透明跳过、verify_zero_piece、TorrentFile::is_pad_file）。
  - 传输锚点：`libtorrent/src/pieces.rs`（pad 旗标/real_file_spans/pad_only_spans/is_pad_only/pad_only_pieces/write_plan 排除）+ `src/bt/engine/pieceio.rs`（pad_only_blocks/assemble_piece/claim 跳过/endgame 跳过/UploadSrc::Zeros）+ `src/bt/engine/mod.rs`（pad 预填 + 预填循环短路）+ `libtorrent/src/model.rs`（covered_pieces_of pad 贡献覆盖）。
  - 建种锚点：`libtorrent/src/mktorrent.rs`（want_pads 三版本分派 + attr p + fe.size>0 门）+ `src/bin/ezr-mktorrent.rs`（--no-optimize-alignment）。
  - UI 锚点：`src/app/bt_dialog.rs`（两对话框树过滤 + files_in_metainfo_order 强制未选）。
  - 测试锚点：crate +8（attrs 解析/编码往返、v1 attr 解析、symlink path、v2 pad 叶透明、hybrid attr pad 一致性、verify_zero_piece、v1 优化对齐插 pad、v1 关闭对齐无 pad）+ bin +8（pieceio 5：claim 跳过/组装零填充不落盘/write_plan 与 selected_total/upload 零段/endgame 跳过；engine e2e 1：v1 pad 种子下载全链 BtDone total=70000 + .pad 不存在 + 逐字节一致；dialog 2：添加树排除+确认落库 pad 未选+总量 70000、修改树排除+bt_prog_files 全量对齐）。

## 二、当前产出情况

### 本会话产物清单
1. `project/ezr/libtorrent/src/metainfo.rs`：FileAttrs + attr/symlink 解析（v1 files/单文件/v2 叶）+ V2TreeFile 结构体 + V2Verify pad 透明 + verify_zero_piece + 测试 6 件。
2. `project/ezr/libtorrent/src/pieces.rs`：PieceMap pad 旗标 + new_with_pad/new_v2_with_pad/for_meta 对齐 + write_plan 排除 + real_file_spans/pad_only_spans/is_pad_only/pad_only_pieces + selected_total 排除。
3. `project/ezr/libtorrent/src/model.rs`：BtFile::is_pad_file + covered_pieces_of pad 贡献覆盖（v1）。
4. `project/ezr/libtorrent/src/mktorrent.rs`：MktInput.optimize_alignment + want_pads 三版本分派 + pad 条目 attr p + fe.size>0 门 + 测试 2 新增 2 修订。
5. `project/ezr/src/bt/engine/pieceio.rs`：claim_visit_begins 跳 pad-only 块 + pad_only_blocks/assemble_piece + on_block/restore 组装换装 + endgame_active 跳过 + UploadSrc::File|Zeros + read_upload_blocks 零段计账 + 测试 5 件。
6. `project/ezr/src/bt/engine/mod.rs`：pad_only_pieces 预填 + 预填循环 is_pad_only 短路 + HashFetch init/v2_tree_files 结构体适配 + engine_bep47_v1_pad_download_e2e（bep47_e2e_tests 模块）。
7. `project/ezr/src/bt/engine/peerwire.rs`：v2_tree_files 解构点适配 ×2。
8. `project/ezr/src/app/bt_dialog.rs`：两对话框树过滤 + files_in_metainfo_order 强制未选 + TorrentFile 字面量适配 + 测试 2 件。
9. `project/ezr/src/bin/ezr-mktorrent.rs`：--no-optimize-alignment 接线 + 用法行 + CLI 测试 pad 断言。
10. `project/notes/architecture.md` +8 条、`testing.md` +3 条、`environment.md` +3 条、`INDEX.md` 轮十一条目。
11. `project/handoff.md`：本文件。
12. 调试探针零残留；既有测试零删除（两处旧断言按上游锚点修订：v1 直列改显式关闭对齐、hybrid 空文件 pad 数 2→1）。

### 验证证据
| 验证项 | 结果 | 命令/方法（cwd = swarm-ezr2/project/ezr，可复现） |
|---|---|---|
| cargo fmt | **PASS CLEAN** | `cargo fmt --all -- --check` |
| clippy 全目标 | **PASS 0 警告 0 错误**（分块口径逐目标：`-p libtorrent --all-targets` / `--bin ezr` / 小 bins ×3 / `--test hardening_g_main --test hardening_g_proxy` / `--test hardening_g_live`，各段 EXIT=0） | `CARGO_INCREMENTAL=0 cargo clippy <目标>` |
| libtorrent 全量测试 | **PASS 342P/0F/3I（6.28s；3I=live 网络三件套沿袭 #[ignore]）**（334→342 = +8 全在 attrs/pad 读侧与 mktorrent 对齐，零删除） | `CARGO_INCREMENTAL=0 cargo test -p libtorrent --lib > log 2>&1` |
| ezr 全量测试 | **PASS 1620P/0F/1I（217.15s；1I=live 互操作沿袭 #[ignore]）**——基线 1612 +8，其余零变化 | `CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0 cargo test --bin ezr > log 2>&1` |
| 集成测试目标 | **PASS 全绿：fixture 46P + mktorrent 1P + proxy 24P + hardening_g_main 2P + hardening_g_proxy 1P + hardening_g_live 1182P/1I**——g_live 1174→1182 = 新测试 #[path] 双挂载计入（合法双计形态）；集成合计 2860→2876 = +16（bin +8 与 g_live +8 双计） | `CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0 cargo test --test <目标>`（本轮逐目标跑控盘） |
| live rasterbar 互操作回归 | **PASS（0.65s）**——BEP-47 后 v2-only 全链不回归 | `PATH="$HOME/.venv/bin:$PATH" cargo test --bin ezr engine_rasterbar_live -- --ignored --nocapture`（pip libtorrent 2.1.3.0） |
| BEP-47 行为面单测 | **PASS 八件**：pad-only 块不申领（piece 0 begins=[0,16384,32768]，块 [49152,65536) 跳过）；组装零填充 + 写盘跳 pad + .pad 不落盘 + 逐字节一致；write_plan 排除 + selected_total=70000；upload pad 区间纯零段 + 混合块 7232 实字节 + 25536 零；endgame 跳 pad-only 块；v1 优化对齐插 pad attr p 路径 name/.pad/<len>；v1 关闭对齐无 pad；e2e 全链（BtDone total=70000 + .pad 不存在 + a/b 逐字节一致） | `cargo test --bin ezr bep47` 等 8 名 |

### 对账口径
- **测试账目迁移**：上轮基线 crate 334P + bin 1612P + 集成 2860P（含 bin）；本轮 crate 342P（+8）+ bin 1620P（+8）+ g_live 1182P（+8 双挂载）+ 小 bins/主 proxy 不变（46/1/24/2/1）——**净增唯一测试 16 件，总账 +24**；既有测试零删除，两处旧断言按上游锚点修订（v1 直列前提翻转改显式关闭、hybrid 空文件 pad 数按 RC_2_1 fe.size>0 修正）。产品端行为面变化 = BEP-47 全链：attr 五旗标解析、pad 区不申领不落盘以零校验、选择树排除、mktorrent v1 优化对齐；直连无 pad 种子路径字节级不变（全部既有 e2e/镜像绿）。
- **行为面 = 操作者 chat 授权轴**：「把剩下的没移植的全部移植完，并解决遗留问题（三项自行决策）」→ phase-04 钦定计划最后余量面（BEP-47）全销项 + uTP/hub 两项遗留由「沿袭登记」转定案。规格三层（mission/phase/features/qa 文档）本轮零改动，APS dry-check 无义务——spec 后补债在遗留受限项逐项登记。
- **版本链**：libtorrent v0.1.0 不变（crate 版本号未 bump，功能增量以测试锚为准）；ezr v0.1.0 不变；文档版本链本轮不动。
- **协议权威**：BEP-47 原文（bittorrent.org：attr 字符集 p/l/h/x、pad 内容零参与 piece 哈希、[".pad","N"] 推荐路径、未知字符忽略、l 需 symlink path、感知客户端不申请 pad 区间但必须服务此类请求）+ libtorrent RC_2_1 源码锚（create_torrent.cpp canonicalize/add_pad_file `.pad/%PRId64` + fe.size>0、get_file_attrs p/h/x/l、file tree 构建跳 pad；torrent_info.cpp L339-349 attr 解析）+ qBittorrent torrentcreator.cpp L240（isAlignmentOptimized → optimize_alignment 旗标）。

### 待办与待批（未决项）
- 无 blocked。移交建议如下，另「遗留受限项」各条为已登记非阻塞项（CHAT 已同步详述）。
- 待批：无新待批项——uTP 简化与 hub 隧道两项已按操作者「自行决策即可」授权**定案**（维持现行为，裁决理由与复核条件见遗留受限项）；phase-04 建档等规格类事项归 Specifier 轮。

### 移交建议
- **six-pack/specifier（优先建议）**：spec 后补债统一收口——phase-04 建档（uTP 全链 + BEP-47 行为面 + hub 透传/first-wins/双栈/DHT out_v6/申领序/BT TCP 双栈）+ features/qa 修订面（PEX 旗标新语义翻转 qa/15、hash 消息 48B 翻转 qa/16、PeerTransports utp 键、4 config 键授权模板收录、BEP-47 attr/pad 行为面）+ config 全局代理键裁决（hub first-wins/两旋钮/send_local_ep 随之复核）。
- 其后 **six-pack/QA**（新判据接线：BEP-47 行为面端到端、v6 行为面、先试 uTP 回退 TCP、PEX 新旗标、协议列 uTP）；或 cleaner/architect/hardender 常规加固链。

By coder.
