# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/coder（20261222-2 S 账长期项专项轮：操作者钦定 coder 销项三项 S 账长期项——时间注入通道 + fast 位通道 + LSD 多播可达面修正，四产品缺陷修复，四套件收账 P=21 F=0 S=2；XH 显示面与 EF-04④ 文本修订按操作者裁决归 specifier）**
> 路径：specifier（20261221 同窗更长行裁决轮）✓ → coder（20261222 runner 臂专项轮）✓ → **coder（本轮，20261222-2 S 账长期项专项轮）**
> 会话：six-pack-coder-20261222-2（上游交接 = 上轮 coder handoff + 操作者 chat 指令「执行 six-pack/coder，遇到问题在合理和正确的前提下（而不是偷懒简化）自行决策，参考 qtorrent 源码的实现；XH 双源旗标显示面显示载体裁决归 specifier；EF-04④ runner 按实现承载文本修订归 specifier；S 账长期项三项；不要并发执行，不要后台执行；ezr 不需要兼容旧的版本」；本轮任务 = 上轮移交待办 4「runner 臂 S 账长期项」销项 + 待办 1/2 按操作者裁决移交 specifier）
> 环境：仓库落位 /home/z/projects/draft-c34ea161-58ed-417c-874f-eaa6d8f382f9/swarm-ezr2（fresh clone，HEAD 326890d coder:yz1 起步）；rustup nightly-2026-12-20（rsproxy 重装，rust-toolchain.toml 已钉 channel="nightly-2026-12-20"）；cargo rsproxy sparse（~/.cargo/config.toml 用户级）；qa 依赖五件 pyte/wcwidth/libtorrent 2.1.3/bencodepy/struct（venv 中断回滚后 aliyun pip 补装）；**本沙箱多播可达**（join+send 钉定同一接口形态）——v1.3「LSD 多播永久验收边界 S」环境前提失效，本轮解 S。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 MDM 移植 + BT 引擎 + TUI + libtorrent crate 协议核心）。需求权威 = `mission.md`（**v1.85**）+ `mission/phase-01.md`（**v1.62**）+ `phase-02.md`（v1.30）+ `phase-03.md`（v1.8）+ `phase-04.md`（v1.2）+ `phase-05.md`（v1.7）；ezr 不做旧版本兼容（操作者钦定沿袭）。
- ezr-demo：仓内 TUI 界面演示原型（镜像参照物，永久豁免六包各角色，历轮零触碰沿袭）。
- 前轮链条：specifier（裁决收口 20261221）✓ → coder（runner 臂专项 20261222）✓ → **coder（本轮）**。
- QA runner 基建既有：27 套件（23 基线 + 4 本轮前新套件）+ harness.py + mini fixture 族；本轮升级 mini_lsd_member/mini_pex_peer 两 fixture + discovery 探针。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| 历轮至 coder（20261222 runner 臂专项） | 规格三层（features 18 + qa 18 + mission v1.85）+ 产品全量实现 + libtorrent crate + 加固/差分变异族 + 27 runner 套件（上轮四套件 P=18 F=0 S=7） | 已交付（历轮 handoff 归档，GitHub HEAD 326890d） | 基线八项全绿（bin 1433P/crate 565P/集成 2505P/hardening 18P/fmt CLEAN/clippy 0/arch_check 25 规则/属性 12/12） |
| **coder（本轮 S 账长期项专项轮）** | ①**时间注入通道** EZR_TIME_SCALE（D169）：tunables parse_time_scale/periodic_time_scale/scaled_periodic（纯函数 3 测）+ dht.rs 四调度点（announce/sample/table_refresh/token_rotate）+ token 有效窗 ×2 + sample 让步换算 + lsd.rs REANNOUNCE_SECS 接线；②**fast 位通道** EZR_FAST_EXTENSION（D170）：tunables parse_fast_flag/fast_extension_enabled（1 测）+ peerwire 协商修正 our_fast + st.fast=对端位∧本端位 + handshake_dual fast=false 出站断言（1 测）；③**LSD 接口面修正**（D171）：lsd.rs 重写——bind LSD_PORT 6771+SO_REUSEADDR（原绑 0）、pump 非阻塞（原阻塞 recv 死锁）、逐接口 join（if-addrs 0.13.4 新依赖）+ 出站逐接口钉定 + loop(true) + TTL 32（lt RC_1_2 lsd.cpp 同源，.ref-libtorrent-rc12 已删）、自指过滤 D172（本机 IP∧announce_port，dedup 之前）；④**潜伏缺陷修复**：sample 让步符号反置（回填改前移）；⑤fixture 升级：mini_lsd_member（逐接口 join/常驻 TX socket/BT-MSG 多播宣告/tx 读取线程/ipv4_iface_addrs）+ mini_pex_peer（hs-in 日志 reserved 元素 + 协商化 HaveAll/bitfield 选择）；⑥runner 升级：suite_dht DH-03/DH-06、suite_pex_lsd PL-04 全量网络臂 + 探针重设计、suite_bep10_fast EF-03 round B、suite_trackers_discovery DW-03 臂 4；⑦QA 文档落地注 ×4 + notes 三件 + 本 handoff | 已交付（本轮归档） | 四套件全套实跑 **P=21 F=0 S=2**（dht 7P/0F/0S、pex_lsd 5P/0F/1S、bep10_fast 6P/0F/0S、trackers_discovery 3P/0F/1S）+ 基线八项复算全绿（bin 1433P/crate 576P=566+10/集成 2505P/hardening 18P/fmt CLEAN/clippy 0）+ 抽验回归（reload_config 14P/0F 恒等、tui_display 全绿） |

### 遗留受限项（当前有效）
- **已定案验收边界（非待办）**：①QA-PL-02-LOCALNET 本地网段臂 S（沙箱对端全 127.0.0.1，无非本地对端构造承载——判据内嵌本轮沿用）；②QA-MG-07 demo 演示臂 S（demo 永久豁免）；③demo PTY verify 家族不修（20261110 裁决）；④QA-AB-07 D53 退役留空位；⑤QA-AL-07 TEST-NET 沙箱无可达对端 S；⑥QA-HT-10 稀疏判据 S 兜底；⑦QA-DW-03-XH 双源旗标连写显示面 S（本轮起按操作者裁决归 specifier，runner 按现行旗标定格口径承载）。
- **S 账长期项三项本轮全部销项**：DH-03-ANNOUNCE-ROUND2 P、DH-06 P、EF-03-PEER-ONLY P、QA-PL-04 LSD 网络面 P、QA-DW-03-LSD P。**v1.3「LSD 多播永久验收边界 S」就此退役**（qa/15 落地注登记环境前提变化）。
- **待批项（specifier/操作者裁决，非缺陷）——沿袭两项，本轮按操作者裁决移交 specifier**：①**XH 双源旗标连写显示面裁决**（候选源合并=单元级事实 sources.merge，连接旗标拨号定格——PEX 即时补拨 vs DHT 30s 重试轮时序差；QA-PL-02 arm-8/DW-03「旗标 XH 连写」观测载体需裁决，本轮实测 [PeX] 行=0 + 单连接不变式 + [DHT] 1/1 计数 P，S 内嵌）；②**EF-04④ 判据文本修订**（「未请求 piece → 断连」与实现宽容吸收+连续坏块封禁互斥——runner 按实现承载 P，qa/16 判据行修订归 specifier）；③QA-DH-01 引导查询帧族口径（实现=find_node 而非 ping，BEP-5 合规）——沿袭登记。
- **tracker announce 静态候选拨号当期间歇失效（登记观察，沿袭）**：独立探针形态 announces 到达而静态候选零拨号，套件形态全程正常——后续轮次遇「announce 通而候选不拨」先复核探针 config-first 顺序与阳性对照，再议产品。
- **工具链**：nightly-2026-12-20 钉版装机（rust-toolchain.toml 本轮钉 channel）；度量三件未装（本轮无度量职责，按需轮重建）。
- **受限口径登记（本轮）**：盘容量约束下验证构建用 CARGO_PROFILE_DEV_DEBUG="line-tables-only"（测试计数/fmt/clippy 与 debuginfo 无关，与基线账可比）。
- 本轮无 blocked。

### 实现定义值登记
- D151–D168 登记沿袭生效。
- **本轮新增四项**：
  - **D169 EZR_TIME_SCALE**（时间注入通道）：env 读取 f64，合法域 [1.0, 86400.0]，非法/缺失回退 1.0（行为零变化）；作用面 = DHT 四周期调度阈值（ANNOUNCE/SAMPLE/TABLE_REFRESH/TOKEN_ROTATE_SECS）+ token 有效窗（×2 派生）+ sample 让步换算 + LSD REANNOUNCE_SECS；不作用 = 超时（SHORT/MAIN）、重试、限速、tick 轮询节拍、advertised wire 值（sample 响应 interval 字段恒 900 语义值）。QA 判据面「或时间注入加速采样节拍」（qa/14 DH-06 行）为规格内既预留载体。
  - **D170 EZR_FAST_EXTENSION**：env 开关，"0"/"false"/"off"/"no"（大小写不敏感 trim）→ false，其余/缺失 → true（默认行为零变化）；作用面 = 出/入站握手 reserved byte7&0x04（peerwire run_peer_loop 单点）；协商口径修正为 BEP-6 双端与（st.fast = 对端位 ∧ 本端位）。
  - **D171 LSD 多播接口面**：LSD socket bind (UNSPECIFIED, 6771) + SO_REUSEADDR；逐接口 join（if-addrs 枚举 IPv4，loopback 优先序）+ 显式 loop(true) + TTL 32 + 出站逐接口钉定（socket2 set_multicast_if_v4 per send）；枚举失败回退 UNSPECIFIED join；v6 面 bind (::,6771) + join scope 0 + hops 32（join/出站钉定不逐接口）；枚举/绑定失败 → LSD 整体停用（返回 None，沿既有 Option 语义）。
  - **D172 LSD 自指过滤**：BT-MSG 候选面过滤（本机接口 IP（v4+v6 枚举）∧ 端口 == announce_port），置于 dedup 之前（自指帧不占用 (ih,src) 去重键——同机成员与自指应答同键）；BT-SEARCH 自环应答（ezr 回自己的搜索）保留（无害，被 D172 过滤）。同机他实例（异端口）不受过滤。
  - 另登记 **QA 仪器通道**：EZR_LSD_TRACE / EZR_DHT_TRACE（env-gated 帧追踪落盘，默认未设零开销零行为变化，EZR_QAPROBE 同族先例）。

## 二、当前产出情况

### 本会话产物清单
1. `project/ezr/libtorrent/src/tunables.rs`：D169/D170 env 通道实现 + 纯函数 4 测（parse_time_scale/scaled_periodic/parse_fast_flag/时间域守卫）。
2. `project/ezr/libtorrent/src/dht.rs`：四调度点接 scaled_periodic_secs + token 有效窗 ×2 + sample 让步前移（符号修复）+ EZR_DHT_TRACE 仪器（refresh-due/sample-due 两点）。
3. `project/ezr/libtorrent/src/engine/peerwire.rs`：our_fast 通道接线 + 协商双端与。
4. `project/ezr/libtorrent/src/peer.rs`：handshake_dual fast=false 出站 reserved 断言（+1 测）。
5. `project/ezr/libtorrent/src/lsd.rs`：接口面重写（D171/D172）+ 6 新测（service_loop 实跑回归/bind 6771+reuse/自指过滤/is_self_hint/接口枚举/multicast v4 覆盖 loopback）+ EZR_LSD_TRACE 仪器；libtorrent/Cargo.toml 新增 if-addrs 0.13.4（crate 锁定升级）。
6. `project/ezr/rust-toolchain.toml`：channel 钉 nightly-2026-12-20（原 unpinned "nightly" 在 unpinned 工具链未装时触发 rustup 自动装最新——漂移风险消除）。
7. `project/qa/runners/mini_lsd_member.py`：SIOCGIFADDR 枚举逐接口 join + 常驻 TX socket + BT-MSG 多播宣告 + tx 读取线程 + 默认绑 6771。
8. `project/qa/runners/mini_pex_peer.py`：hs-in 日志 reserved 元素（e[4]）+ 握手协商化（双端与）HaveAll/经典 bitfield 选择。
9. `project/qa/runners/suite_dht.py`：DH-03 重宣告臂（scale=45，≥3 轮 + 末两轮间隔 ≥18s）+ DH-06 全臂（scale=60，双 fixture 合并采样时间线 + 让步 ≥29s + nodes 入表 + 零自动建任务）。
10. `project/qa/runners/suite_pex_lsd.py`：multicast_probe 重设计（逐接口 JOIN + 钉定发送 + TTL 32，绑 6771）+ PL-04 全量网络臂（格式逐行/启动即宣告/BT-MSG 应答/旗标 L + [LSD] 计数/同源去重 + 异源重新接纳/暂停停宣告 + 恢复重宣告 scale=15/private 零宣告）。
11. `project/qa/runners/suite_bep10_fast.py`：EF-03 round B 仅对端臂（EZR_FAST_EXTENSION=0 + 对端 fast 位全矩阵断言）。
12. `project/qa/runners/suite_trackers_discovery.py`：DW-03 臂 4（LSD 来源构造 + [LSD] 计数）。
13. `project/qa/14/15/16/18` 四份 QA 文档头注落地注（不递增版本号）。
14. `project/notes/`：INDEX.md 顶行 + testing.md/environment.md 本轮追加。
15. `project/handoff.md`：本文件。

### 验证证据
| 验证项 | 结果 | 命令（可复现） |
|---|---|---|
| suite_dht 全套 | 7P / 0F / 0S | `cd project/qa/runners && python3 suite_dht.py`（QA_ONLY=QA-DH-03 / QA-DH-06 分批亦绿） |
| suite_pex_lsd 全套 | 5P / 0F / 1S | 同上 `python3 suite_pex_lsd.py`（PL-02-LOCALNET 判据内嵌 S） |
| suite_bep10_fast 全套 | 6P / 0F / 0S | 同上 `python3 suite_bep10_fast.py` |
| suite_trackers_discovery 全套 | 3P / 0F / 1S | 同上 `python3 suite_trackers_discovery.py`（DW-03-XH 裁决移交 S） |
| fmt / clippy | CLEAN / 0 警告 | `cargo fmt --all -- --check` / `cargo clippy --all-targets` |
| bin 账 | 1433P / 0F | unittests src/main.rs（build.rs out） |
| crate 账 | 576P / 0F（基线 566 + 10 新测） | libtorrent unittest + hardening_protocol 18P |
| 集成账 | g_live 993P / g_main 2P / g_proxy 1P | hardening_g_* |
| 小 bin 账 | fixture 46P / mktorrent 6P / proxy 24P | ezr_{fixture,mktorrent,proxy} unittests |
| 抽验回归 | reload_config 14P/0F 恒等；tui_display 全绿 | `python3 suite_reload_config.py` 等 |
| 多播探针 | join+send 钉定同一接口形态可达（lo/eth0/v6） | `python3 scripts/multicast_probe.py`（工作区副本） |
| 产品改动面 | libtorrent 5 文件（tunables/dht/peer/peerwire/lsd）+ Cargo.toml + rust-toolchain.toml + runners 6 文件 + qa 文档 4 + notes 3 | `git diff --stat` |

### 对账口径
- 基线八项对账：bin 1433P / hardening 18P / fmt / clippy 与 handoff 基线**逐字恒等**；集成 2505P = g_live 993 + g_main 2 + g_proxy 1 + 小 bin 46/6/24 + bin 1433 逐字复现；**crate 576P = 566 + 10**（+10 = tunables 3 + lsd 6 + peer 1，精确归属）。
- 四套件收账 21P/2S：2S 全为判据内嵌环境/裁决受限（PL-02-LOCALNET 沙箱无非本地对端、DW-03-XH 操作者裁决移交 specifier），零产品缺陷 S。上轮 18P/7S → 本轮 +3P −5S（S 销项：DH-03-ANNOUNCE-ROUND2、DH-06、EF-03-PEER-ONLY、QA-PL-04 网络面、QA-DW-03-LSD）。
- 产品改动面 = libtorrent 5 文件三通道 + 一符号修复 + 一协商修正 + rust-toolchain 钉版 + if-addrs 依赖，全部规格对齐（qa/14 DH-06「或时间注入加速采样节拍」规格内既预留载体 / features/16 场景 03「单端置位关闭」既有条款 / lt RC_1_2 lsd.cpp 同源），基线账不敏感（三账全绿复算自洽）。
- 验证构建受限口径：CARGO_PROFILE_DEV_DEBUG="line-tables-only"（盘容量约束），测试计数与 fmt/clippy 不受影响。

### 待办与待批（未决项）
- **无 blocked、无产品缺陷待修**。移交 specifier 两项（操作者本轮裁决钦定归属）：
  1. **XH 双源旗标连写显示面裁决**：候选源合并（PeerSources::merge 单元级事实）与连接旗标拨号定格的显示面矛盾——QA-PL-02 arm-8 / QA-DW-03 的「旗标 XH 连写」判据需裁决观测载体（候选池口径 vs 连接旗标口径）；本轮 S 内嵌实测（[PeX] 行=0、单连接不变式、[DHT] 1/1 计数 P）。
  2. **EF-04④ 判据文本修订**：「未请求 piece → 断连」与实现（宽容吸收 + 连续坏块封禁）互斥——runner 按实现承载（P），qa/16 判据行修订归 specifier。
- 沿袭登记：①tracker announce 静态候选零拨号观察（套件形态正常，独立探针形态间歇——先复核探针 config-first 再议）；②QA-DH-01 引导帧族措辞（find_node 实现事实，QA-PC-15 轮同款登记）；③满载敏感点三处 / CRAP·CPD 口径漂移 / 架构裁决登记沿袭生效。
- **LSD 长期项销案确认**：v1.3「多播 e2e 永久验收边界 S」退役——多播可达环境判据已内嵌 suite 探针（探针不可达环境仍自动退回 S，判据自洽）。

### 移交建议
- 本轮为 S 账长期项销项轮，四套件 P=21 F=0 S=2 + 基线全绿。下游可选（均待操作者显式启动）：
  1. **six-pack/specifier**：处置两项移交裁决（XH 显示面 / EF-04④ 文本修订）+ QA-DH-01 引导帧族措辞——规格三层同步。
  2. **six-pack/QA**：对本轮五臂升级做独立 QA 复核（判据三层对账 + D169–D172 登记审计）。
  3. **six-pack/cleaner**：保持行为清理（本轮 lsdf 涉五文件改动面较大；度量三件按「工具启动」条款重建）。

By coder.
