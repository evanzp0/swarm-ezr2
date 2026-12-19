# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/coder（20261219 第四轮：libtorrent v2.1.x 余量移植轮四——rendezvous 引入者择优（find_introducer 同源引入者 + PEX 引入集合 + supports_holepunch 旗标 + 无引入者不回退）+ 中继臂三守卫补全（NoSupport/NoSelf/本地-非本地禁桥）+ 引入者择优引擎级 e2e / libtorrent crate 269P / mission v1.78 不变 / 规格三层不动）**
> 路径：specifier（20261217 锁值同步）✓ → coder（20261218 crate 化轮）✓ → coder（20261218 余量移植轮）✓ → coder（20261219 余量移植轮二）✓ → coder（20261219 余量移植轮三）✓ → **coder（本轮，20261219 余量移植轮四）**
> 会话：six-pack-coder-20261219-4（上游交接 = 操作者 chat 指令「继续移植——rendezvous 择优简化：采用 libtorrent 按『同源引入者』择优」；ezr 不需要兼容旧版本沿袭）
> 环境：nightly 1.102.0-nightly（rust-toolchain.toml 钉）；cargo 须 `$HOME/.cargo/bin` PATH 注入；全量测试 `CARGO_INCREMENTAL=0 cargo test --tests` ≈380s + `cargo test -p libtorrent --lib` ≈6.3s；bash 管道 tail 输出偶发丢行（本轮实测）——测试输出重定向日志文件后读取；沙箱盘根分区 9.9G（bin/swarm complete 自动清 target/）。引入者/中继语义经 libtorrent RC_2_1 源码逐文件核证（bt_peer_connection.cpp rendezvous handler + write_holepunch_msg、peer_connection.cpp on_connect_failed、torrent.cpp find_introducer、bt_peer_connection.cpp ut_pex_peer_store::was_introduced_by、peer_list.cpp pex_holepunch 旗标、ip_helpers.cpp is_local）——参考源 .work/tmp/refs（lt RC_2_1），complete 随 .work 清理不入档。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 MDM 移植 + BT 引擎 + TUI）。需求权威 = `mission.md`（v1.78）+ `mission/phase-01.md` + `phase-02.md`（v1.28）+ `phase-03.md`（v1.4）+ `phase-04.md` + `phase-05.md`；ezr 不做旧版本兼容（操作者钦定沿袭）。
- ezr-demo：仓内 TUI 界面演示原型（镜像参照物）。本轮零改动。
- 前轮链条：specifier（20261217）✓ → coder（20261218 crate 化轮）✓ → coder（20261218 余量移植轮：BEP-52 v2/hybrid 全链 + ut_holepunch + super-seeding + NAT-PMP/UPnP + 匿名模式）✓ → coder（20261219 余量移植轮二：BEP-52 发起侧 hash-request 全链 + v2-only 磁力 + mktorrent v2/hybrid）✓ → coder（20261219 余量移植轮三：BEP-52 hybrid 双 swarm 融合 + sidecar 落层/恢复 + v2 e2e + rendezvous 发起侧初版）✓ → **coder（本轮：余量移植轮四）**。更早历史链见历轮归档。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| 历轮至 20261219 第三轮 | phase-01/02/05 规格三层 + 产品端全量实现 + MDM 引擎 + 加固测试族 + FR-03 全量 + 锁值 D135–D150 + libtorrent crate v0.1.0（16 模块）+ BEP-52 发起侧 hash-request + v2-only 磁力 + mktorrent v2/hybrid + hybrid 双 swarm 融合全链（reserved 0x10 对齐/双 hash announce/PEX lt_v2/出连升级）+ sidecar piece_layers 落层/恢复 + v2-only hash fetch e2e + rendezvous 发起侧初版 | 已交付（历轮 handoff 归档） | 1603P（ezr）+ 268P（libtorrent）+ 集成合计 2842P（上轮基线） |
| **coder（本轮，20261219 余量移植轮四）** | **①引入者择优（操作者钦定核心）**（RC_2_1 同源核证：find_introducer → ut_pex_peer_store::was_introduced_by = 失败目标 ∈ 该连接 PEX 接收集合）：`ConnStat.pex_introduced`（每连接 PEX 引入集合，接收臂逐端点入集合）+ `PeerCandidate.supports_holepunch`（PEX added.f bit3 0x08 接收置位，peer_list.cpp 同源）+ `holepunch_initiate` 双闸门改造（闸门① 失败候选 supports_holepunch；闸门② find_introducer = 已连接 + m 字典声明 ut_holepunch + pex_introduced 含目标）→ 经引入者连接发 Rendezvous(target)；**无引入者不回退**（libtorrent 无 fallback，上轮「任一能力连接」回退撤除）；**②中继臂三守卫补全**（bt_peer_connection.cpp rendezvous handler 同源）：目标连接未声明 ut_holepunch → `Error(NoSupport)` 回发起者（send_holepunch_error 辅助）、no_self 显式守卫、本地/非本地桥接静默禁桥（crate `holepunch::is_local`，ip_helpers.cpp 口径：v4 六段 + v6 loopback/fe80::/10/fec0::/10/ff02::/16/ff05::/16/ULA fc00::/7）；并核证 ezr 中继「双发 Connect」即 libtorrent 本尊语义（BEP-55 字面为转发 RENDEZVOUS，实现为直接双发 Connect——既有实现无需改动）；**③引入者择优引擎级 e2e**：engine_pex_introduction_rendezvous_e2e（真实引擎 run()：peer A 经 BEP-10 扩展握手声明 ut_pex/ut_holepunch → PEX 引入 B（0x08 旗标）→ 候选 B 拨号失败 → 双闸门全过 → A（引入者）收 Rendezvous(B)，2.04s 全链） | 已交付 | 见下验证证据 |

### 遗留受限项（当前有效）
- **真实 v2 swarm（qBt/rasterbar 对端）互操作仍未实测（沿袭）**：fixture 级闭环（v2 e2e + 引入者 e2e）已销，真实对端互操作需实网或 qBt 进程级 fixture——沙箱无 qBt 运行环境。
- **ut_holepunch Connect TCP 直连偏差（沿袭，BEP-55 原文 uTP）**：uTP 属 phase-04 未开工面。
- **rendezvous 引入者的 PEX 集合为「 gossip 声明」信任级别（libtorrent 同口径）**：对端误标 0x08 仅损失一条 rendezvous 消息，无安全面；未再做存活校验（libtorrent 同）。
- **中继臂的本地/非本地判定按观测地址**：NAT 后观测地址可能与对端自认地址不同族（libtorrent 同口径，is_local(remote()) 观测值）。
- 上轮遗留沿袭：socks5 UDP ASSOCIATE 每轮新建连接粒度；UDP tracker 经 socks5 域名本地解析；demo 镜像漂移两处；边界 piece 未选中前缀调度语义；QA fixture 可执行化（本轮新判据「引入者择优」「中继三守卫」「引入者 e2e」端到端 QA 接线归 QA 轮）；LSD 多播端到端沙箱受限；PTY verify 家族沿袭失败（不修）；live 三件套 #[ignore]；4 config 键未收录授权模板（bt.super_seeding/anonymous_mode/upnp/natpmp，模板修订归 specifier 轮）；引擎编排层下沉 libtorrent（需先解耦 EngineShared/sidecar/testenv）。
- pyte/torf 依赖脚本需 pip install（本轮未用 PTY 探针）；cargo 经 `$HOME/.cargo/bin`；根分区 9.9G。
- **工具显示伪影纪律（沿袭）**：bash 通道回显吞 `[m` 形态序列——文件内容核对必须 Read/python 布尔断言。
- **rm -rf 纪律（沿袭）**：rm -rf 自己 cwd 会杀死后续命令 spawn（testing.md 条目）。
- **bash 管道输出丢行（本轮实测新增）**：`cmd 2>&1 | tail -N` 偶发空输出——测试输出重定向日志文件后读取（testing.md 已记）。
- 本轮无 blocked 事项。

### 实现定义值登记
- 本轮无新 D 值（规格三层未动）；行为面以代码与测试为锚：
  - 引入者锚点：`ezr/src/bt/engine/conn.rs`（ConnStat.pex_introduced、PeerCandidate.supports_holepunch）+ `ezr/src/bt/engine/mod.rs`（PEX 接收臂 hp_flagged 0x08 集合 + pex_introduced 逐端点入集合 + PeerCandidate 构造带旗标；holepunch_initiate 双闸门 + find_introducer 择优 + Closed 臂传 candidates）。
  - 中继守卫锚点：`ezr/src/bt/engine/mod.rs`（holepunch_relay Rendezvous 臂：relay_id 无能力过滤 find + NoSelf/NoSupport/禁桥三守卫 + send_holepunch_error）+ `libtorrent/src/holepunch.rs`（is_local，ip_helpers.cpp 口径）。
  - e2e 锚点：`ezr/src/bt/engine/mod.rs`（engine_pex_introduction_rendezvous_e2e：BEP-10 帧构造 [len=2+payload][20][ext_id][payload]、peer_id 恒 20B、reserved[5]=0x10）。
  - 测试锚点：crate is_local 1（=269）；ezr holepunch_initiate_sends_rendezvous_via_introducer（择优证明：能力同但未引入者零消息）+ holepunch_initiate_gates_and_no_fallback（无旗标/无引入者/候选缺席三拒）+ holepunch_relay_guards_no_support_and_local_bridge + holepunch_relay_double_send_connect_on_capable_target + engine_pex_introduction_rendezvous_e2e（=1606，live 镜像 1168）。

## 二、当前产出情况

### 本会话产物清单
1. `project/ezr/src/bt/engine/conn.rs`：ConnStat.pex_introduced + PeerCandidate.supports_holepunch（构造点 7 处同步）。
2. `project/ezr/src/bt/engine/mod.rs`：PEX 接收臂引入集合/旗标记录 + holepunch_initiate 双闸门改造 + Closed 臂接线 + holepunch_relay 三守卫 + send_holepunch_error + 引入者 e2e + 4 holepunch 测试重写/新增。
3. `project/ezr/src/bt/engine/trackpool.rs`：PeerCandidate 构造点同步（4 处）。
4. `project/ezr/libtorrent/src/holepunch.rs`：is_local（ip_helpers.cpp 口径）+ 1 测试。
5. `project/notes/architecture.md` +4 条、`project/notes/testing.md` +3 条、`project/notes/INDEX.md` 本轮条目。
6. `project/handoff.md`：本文件。
7. 调试插桩（frame-prefix/frame-head/msg-recv/read-err/pex-in/hp-initiate/DROP 标签）已全部移除净库（fmt clean 复验）。

### 验证证据
| 验证项 | 结果 | 命令/方法（cwd = swarm-ezr2/project/ezr，可复现） |
|---|---|---|
| ezr 全量测试 | **PASS 1606P/0F（216.9s）** | `cd project/ezr && CARGO_INCREMENTAL=0 cargo test --bin ezr > log 2>&1; tail log` |
| 集成测试目标 | **PASS 合计 2848P/0F**（bin 1606 + fixture 46 + mktorrent 1 + proxy 24 + hardening_g_live 1168 + main 2 + proxy 1；live 1165→1168 = 本轮 3 件随模块包含镜像） | `CARGO_INCREMENTAL=0 cargo test --tests` |
| libtorrent 全量测试 | **PASS 269P/0F/3I（6.26s；3I=live 网络三件套沿袭 #[ignore]）** | `cd project/ezr && CARGO_INCREMENTAL=0 cargo test -p libtorrent --lib` |
| clippy --all-targets（workspace） | **PASS 0 警告 0 错误** | `cd project/ezr && cargo clippy --all-targets` |
| cargo fmt | **PASS CLEAN**（调试插桩移除后复验） | `cd project/ezr && cargo fmt --all -- --check` |
| 引入者择优锚 | 双闸门全过 → 引入者收 Rendezvous(target)，且能力同但未引入目标的连接零消息；无旗标/引入集合清空/候选缺席三臂均不发（无 fallback） | `cargo test --bin ezr holepunch` |
| 中继守卫锚 | 目标连接存在但未声明 ut_holepunch → Error(NoSupport) 回发起者且目标零消息；本地发起者 × 非本地目标 → 静默（双方零消息）；能力目标 → 双发 Connect（发起者收 Connect(target)、目标收 Connect(发起者观测地址)） | `cargo test --bin ezr holepunch` |
| 引入者择优全链 e2e | **PASS**：真实引擎 run() 下 peer A（BEP-10 声明 ut_pex/ut_holepunch）PEX 引入 B（0x08）→ B 拨号失败 → find_introducer 命中 A → A 收 Rendezvous(B)（2.04s） | `cargo test --bin ezr pex_introduction` |
| is_local 锚 | v4 六段 + 边界（172.32/100.128/192.169 非本地）+ v6 loopback/fe80::/10/fec0::/10/ff02/ff05/ULA fc00::/7 本地、2001:db8::/fe00:: 非本地 | `cargo test -p libtorrent --lib is_local` |
| RAG 索引 | 产出写入后增量刷新（253 文件/2751 分块） | `bin/rag/rag index project --types md,rs,py,toml` |

### 对账口径
- **测试账目迁移**：上轮基线 ezr 1603P + libtorrent 268P + 集成 2842P；本轮 ezr 1606P（+3 = 中继守卫 1 + 中继双发 1 + 引入者 e2e 1；发起侧两测试为语义改写重命名不增数）+ libtorrent 269P（+1 = is_local）+ 集成合计 2848P（hardening_g_live +3 随模块包含镜像）——净增 4 件全部与上表锚点对应。
- **行为面 = 操作者 chat 授权轴**：「继续移植——rendezvous 择优简化：采用 libtorrent 按『同源引入者』择优」→ find_introducer 语义落地 + 触发双闸门 + 无回退 + 中继守卫补全（同语义面一并移植）；规格三层（mission/phase/features/qa 文档）本轮零改动，APS dry-check 无义务。
- **版本链**：libtorrent v0.1.0 不变（crate 版本号未 bump，功能增量以测试锚为准）；ezr v0.1.0 不变；文档版本链本轮不动。
- **协议权威**：引入者/中继/is_local 本轮以 libtorrent RC_2_1 源码逐文件核证（ut_pex_peer_store::was_introduced_by / on_connect_failed / rendezvous handler / ip_helpers.cpp），非记忆口径。

### 待办与待批（未决项）
- 无 blocked。移交建议如下，另「遗留受限项」各条为已登记非阻塞项（CHAT 已同步详述）。

### 移交建议
- **six-pack/QA**：本轮新判据端到端接线——引入者择优三态（旗标/引入集合/无回退）、中继三守卫（NoSupport/NoSelf/禁桥）、引入者 e2e 全链。
- 其后可选 **six-pack/coder（可续）**：真实 qBt 对端互操作 fixture（进程级 qBt/ltdat 容器或本机编译 rasterbar sample）；PEX 增量 add 队列补全（既有遗留：pex_pending_add 不积队，v2 旗标随 hello 快照）；引擎编排层下沉 libtorrent（先解耦 EngineShared/sidecar/testenv）；uTP（BEP-29，phase-04 未开工面，Connect uTP 偏差销项前置）。
- 或 **six-pack/specifier**（模板修订轮：沿袭 4 config 键收录授权模板）；或 cleaner/architect/hardender 常规加固链。

By coder.
