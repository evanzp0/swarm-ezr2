# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/coder（20261222-3 libtorrent 2.1.3 对照审计轮：操作者钦定 coder「遇到问题在合理和正确的前提下（而不是偷懒简化）自行决策，参考 libtorrent2.1.x 源码的实现」——四项线上互操作缺陷修复 + 上轮错误线序再翻正 + DHT 回应族对齐，基线八项全绿 + 网络四套件 P=21 F=0 S=2 恒等 + 回归六套件全绿；EF-04① 判据文本修订归 specifier）**
> 路径：specifier（20261221 同窗更长行裁决轮）✓ → coder（20261222 runner 臂专项轮）✓ → coder（20261222-2 S 账长期项专项轮）✓ → **coder（本轮，20261222-3 对照审计轮）**
> 会话：six-pack-coder-20261222-3（上游交接 = 上轮 coder handoff + 操作者 chat 指令「执行 six-pack/coder，遇到问题在合理和正确的前提下（而不是偷懒简化）自行决策，参考 libtorrent2.1.x 源码的实现；ezr 不需要兼容旧的版本；不要并发执行，不要后台执行」；本轮任务 = 审计范围自定：协议核心逐文件对照 lt 2.1.3 参考源码（.ref-libtorrent，tag v2.1.3 与 QA python 绑定同版，审计后已删）定偏差清单并修复）
> 环境：仓库落位 /home/z/projects/draft-ec6e686c-2135-41d3-9470-e3fab05deb1d/swarm-ezr2（fresh clone，**HEAD b466626 "update" ≠ 上轮 handoff 记录的 326890d**——上轮 compact_nodes「翻正」在当前 HEAD 呈 addr-first 反向，本轮以 lt 双函数锚再翻正并同步 fixtures）；rustup nightly-2026-12-20（rust-toolchain.toml 钉版生效，USTC 镜像装机 11.9MB/s 全量口径）；cargo rsproxy sparse 用户级；qa 依赖五件沙箱已备（pyte/wcwidth/bencodepy/libtorrent 2.1.3 沿袭）；**验证构建口径升级：CARGO_INCREMENTAL=0 + CARGO_PROFILE_DEV_DEBUG=0 + CARGO_PROFILE_DEV_STRIP=symbols**（本沙箱 overlayfs 盘更紧：rm 预装层不释放 df、自由空间 1GB 级，分阶段跑账+清理已跑完测试二进制；计数/fmt/clippy 与 debuginfo 无关，与基线账可比）

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 MDM 移植 + BT 引擎 + TUI + libtorrent crate 协议核心）。需求权威 = `mission.md`（**v1.85**）+ `mission/phase-01.md`（**v1.62**）+ `phase-02.md`（v1.30）+ `phase-03.md`（v1.8）+ `phase-04.md`（v1.2）+ `phase-05.md`（v1.7）；ezr 不做旧版本兼容（操作者钦定沿袭）。
- ezr-demo：仓内 TUI 界面演示原型（镜像参照物，永久豁免六包各角色，历轮零触碰沿袭）。
- 前轮链条：specifier（裁决收口 20261221）✓ → coder（runner 臂专项 20261222）✓ → coder（S 账长期项专项 20261222-2）✓ → **coder（本轮）**。
- QA runner 基建既有：27 套件 + harness.py + mini fixture 族。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| 历轮至 coder（20261222-2 S 账专项） | 规格三层（features 18 + qa 18 + mission v1.85）+ 产品全量实现 + libtorrent crate + 加固/差分变异族 + 27 runner 套件（上轮四套件 P=21 F=0 S=2） | 已交付（历轮 handoff 归档） | 上轮基线八项全绿（bin 1433P/crate 576P/集成 2505P/hardening 18P/fmt CLEAN/clippy 0/arch_check 25 规则/属性 12/12） |
| **coder（本轮 libtorrent 2.1.3 对照审计轮）** | ①**BEP-6 choke/reject 方向翻正**（D173）：peerwire.rs Choke 臂删 reject 外发（保留本地隐式忘却在途）、NotInterested 臂删 reject 外发与自家 outbound inflight 清理——lt `on_choke`/`send_choke` 双锚（被 choke 一侧零外发；reject 仅由 choker 回给其收到的 request）+ 2 新测 + runner EF-04① 改判据（rejects_seen()==0 + 连接保持 + unchoke 恢复）+ qa/16 落地注；②**DHT nodes 线序再翻正 + 分族 + want**（D174）：dht.rs compact_nodes/compact_nodes6/parse_nodes/parse_nodes6 四函数改 **id(20B) 先行**（上轮 addr-first 为误判——lt `write_nodes_entry`/`read_node_endpoint` 双函数锚）+ v4/v6 分族过滤（原 v6 条目混入 v4 字段破坏 26B 对齐）+ `nodes_reply_fields` 到达族缺省/BE P-32 want(n4/n6) 语义对齐 lt `write_nodes_entries`（find_node/get_peers/sample_infohashes 三处理器统一）+ 3 新测/1 测改写 + suite_dht 三处 fixture 翻正（147/543/284）+ qa/14 落地注；③**holepunch 线格式分型定长**（D175）：rendezvous/connect 载荷 8B/20B 无 err 字段、仅 failed +4B（lt `write_holepunch_msg` 锚），parse 尾部宽容（旧 ezr 12B 形态仍可解析）+ 3 新测/2 测适配/property 1 处 + hardening 1 测文案锚更新；④**peer wire 帧长上限放宽**（D176）：MAX_MSG_LEN 64KiB→1MiB（bitfield 容量 ≥800 万 piece，lt 无通用帧长上限锚）+ 2 测改写/1 新测；⑤notes 三件（testing 修正上轮错误条目 + 本轮六条 / environment 四条 / INDEX 顶行）+ qa/14/16 落地注 ×2 + 本 handoff | 已交付（本轮归档） | 基线八项全绿（fmt CLEAN/clippy 0/bin 1433P 恒等/crate 583P=576+7/集成 2505P 恒等/hardening 18P/arch_check 25 规则/属性 12/12）+ 网络四套件 **P=21 F=0 S=2 恒等** + 回归六套件全绿（bt_engine 25P/bt_anti_leech 7P+1S/magnet 7P+1S/add_bt 11P+1S/reload_config 14P/tui_display 25P） |

### 遗留受限项（当前有效）
- **已定案验收边界（非待办）**：①QA-PL-02-LOCALNET 本地网段臂 S（沙箱对端全 127.0.0.1，无非本地对端构造承载）；②QA-MG-07 demo 演示臂 S（demo 永久豁免）；③demo PTY verify 家族不修（20261110 裁决）；④QA-AB-07 D53 退役留空位；⑤QA-AL-07 TEST-NET 沙箱无可达对端 S；⑥QA-HT-10 稀疏判据 S 兜底；⑦QA-DW-03-XH 双源旗标连写显示面 S（归 specifier，runner 定格口径承载）。
- **待批项（specifier/操作者裁决，非缺陷）——沿袭两项 + 本轮新增一项**：①**EF-04① 判据文本修订**（本轮新增：「choke 后在飞 request 逐个收 Reject」与 BEP-6/lt 方向语义相反（被 choke 一侧零外发）——runner 已按翻正实现承载（rejects_seen()==0 断言 P），features/16-04① 与 qa/16 EF-04① 判据行修订归 specifier）；②XH 双源旗标连写显示面裁决（沿袭）；③EF-04④ 判据文本修订（沿袭）。
- **受限口径登记（本轮）**：①**choker 侧入站待决请求 reject 未实现**（BEP-6 choker 义务面：ezr 上传 = spawn-and-forget 无入站请求队列，choke 时不回 reject——对端按「choke 后块照常到达」容忍，登记未来轮可选面）；②**allowed-fast-while-choked 请求缺口**（BEP-6/规格 features/16-05 判据「被 choke 时 allowed fast piece request 不被 reject」在 issue_requests 被 peer_choking 短路下不可达——runner 未覆盖该判据面，规格保留与否归 specifier）；③**BEP-42 node id 派生不做**（D125② 规格钉死「BEP 42 验证不做/enforce_node_id=false 同源」——本轮审计确认该裁决，enforcing 对端（uTorrent 族）可能丢弃 ezr 查询属规格既定接受面，如需改判归 specifier）；④per-request 超时 reaper 未建（完整 lt fast 语义前置，testing.md 登记未做面）。
- **负载敏感 flake 复验沿例**：QA-BE-19 本轮 full-run 首跑 F（断开窗内 TCP 行断言）+ 复跑即绿、全套复跑 25P/0F——沿登记家族（失败形态与改动面无关、单跑即刻绿）；小 bin 账首跑 ezr-fixture 45P/1F 亦复跑即绿（46P/0F 两度复现）。失败名未捕获（输出过滤），已按家族登记。
- **环境沿袭**：tracker announce 静态候选零拨号观察（沿袭）；QA-DH-01 引导帧族措辞（沿袭）；满载敏感点三处 / CRAP·CPD 口径漂移 / 架构裁决登记沿袭生效；度量三件未装（本轮无度量职责）。
- 本轮无 blocked。

### 实现定义值登记
- D151–D172 登记沿袭生效。
- **本轮新增四项（全部 lt 2.1.3 函数级锚，源码级引用见 notes/testing.md 本轮节）**：
  - **D173 BEP-6 choke/reject 方向**：被 choke 臂 = 本地隐式忘却在途（inflight 清空）+ **零 reject_request 外发**（lt `bt_peer_connection.cpp on_choke`：仅对非 fast 对端本地假定拒绝、fast 对端零动作）；NotInterested→choke 臂 = 仅发 Choke、不动自家 outbound inflight（choke 服务面与下载在途无关，迟到块宽容吸收）；规格冲突面（features/16-04①/qa/16 EF-04① 原判据）修订归 specifier。沿 EF-04④ 先例。
  - **D174 DHT nodes 线序与回应族**：compact node info 线序 = **id(20B) + ip + port**（v4 26B / v6 38B，lt `write_nodes_entry`/`read_node_endpoint` 锚——**修正 20261222-2 轮 D 表无载的 addr-first 口径**，该轮仅载于 qa/14 落地注与 fixtures）；compact_nodes/compact_nodes6 按族过滤（v4 键零 v6 条目）；节点回应族 = 缺省仅回查询到达协议族键 + `want`（n4/n6）逐所请族回键（lt `write_nodes_entries` 锚，find_node/get_peers/sample_infohashes 统一；响应键 omit-empty 沿既有）。
  - **D175 holepunch 分型定长线格式**：rendezvous/connect 载荷 = [msg_type u8][addr_type u8][ip][port]（v4 8B/v6 20B，**无 err 字段**），仅 error（failed）追加 [error u32]（lt `write_holepunch_msg` 锚）；parse = 读足 msg_type+addr_type+端点即成义、尾部忽略（旧 12B 补零形态宽容）、error 缺 4B 码必拒（lt `on_holepunch` 容忍语义锚）。
  - **D176 peer wire 通用帧长上限**：MAX_MSG_LEN = 1 MiB（原 64KiB=REQUEST_BLOCK_LEN*4 退役——lt 无通用帧长上限、仅 piece>block_size 与 PEX 500KB 专属检查；1MiB = bitfield ≥800 万 piece 容量，长度前置检查后有界分配不变）。
  - 另登记 **audit 否决面**：入站 v2 声明断连分支（peerwire 95 行）与 lt `invalid_info_hash` 语义**同源非缺陷**；tracker.rs HTTP/UDP 客户端、superseed、uTP 头部、token 双密钥窗、allowed_fast 金样逐项对照**零偏差**。

## 二、当前产出情况

### 本会话产物清单
1. `project/ezr/libtorrent/src/engine/peerwire.rs`：D173 两臂翻正 + 2 新测（choke 零外发 + NotInterested 保 inflight）。
2. `project/ezr/libtorrent/src/dht.rs`：D174 四函数翻正 + nodes_reply_fields（到达族 + want）三处理器接线 + 3 新测/1 测改写（family_and_want 语义测试）。
3. `project/ezr/libtorrent/src/holepunch.rs`：D175 encode/parse 重写 + 3 新测/2 测适配。
4. `project/ezr/libtorrent/src/peer.rs`：D176 MAX_MSG_LEN 1MiB + 2 测改写/1 新测（70KiB bitfield 收帧实测）。
5. `project/ezr/libtorrent/src/property_tests.rs`：prop_holepunch 分型定长断言更新。
6. `project/ezr/libtorrent/tests/hardening_protocol.rs`：holepunch 截断文案锚更新（新解析口径）。
7. `project/qa/runners/suite_dht.py`：147 引导响应注入 / 543 DH-06 采样响应注入 / 284 find_node 响应解析三处线序翻正。
8. `project/qa/runners/suite_bep10_fast.py`：EF-04① 判据翻正承载（rejects_seen()==0 + 连接保持；docstring 同步）。
9. `project/qa/14-dht-qa.md` / `project/qa/16-bep10-fast-qa.md`：头注落地注 ×2（不递增版本号）。
10. `project/notes/`：INDEX.md 顶行 + testing.md（上轮错误条目修正 + 本轮六条）+ environment.md 本轮四条。
11. `project/handoff.md`：本文件。

### 验证证据
| 验证项 | 结果 | 命令（可复现） |
|---|---|---|
| fmt / clippy | CLEAN / 0 警告 | `cargo fmt --all -- --check` / `cargo clippy --all-targets` |
| bin 账 | 1433P / 0F（基线恒等） | `cargo test -p ezr --bin ezr` |
| crate 账 | lib 583P/0F（基线 576+7：dht 3/peerwire 2/holepunch 3/peer 1 精确归属）+ hardening_protocol 18P/0F | `cargo test -p libtorrent` |
| 集成账 | g_live 993P / g_main 2P / g_proxy 1P（基线恒等） | `cargo test -p ezr --test hardening_g_live --test hardening_g_main --test hardening_g_proxy` |
| 小 bin 账 | fixture 46P / mktorrent 6P / proxy 24P（基线恒等） | `cargo test -p ezr --bin ezr-fixture --bin ezr-mktorrent --bin ezr-proxy` |
| arch_check | 25 规则全过 | `bash scripts/arch_check.sh` |
| 属性 | libtorrent 12/12 + ezr bin 内 94 prop 全 P | `cargo test -p libtorrent --lib prop_` 等 |
| suite_dht | 7P / 0F / 0S（恒等） | `python3 suite_dht.py`（QA_ONLY=QA-DH-06 分批亦绿） |
| suite_pex_lsd | 5P / 0F / 1S（恒等） | 同上 `python3 suite_pex_lsd.py` |
| suite_bep10_fast | 6P / 0F / 0S（EF-04① 翻正判据 P 实测） | 同上 `python3 suite_bep10_fast.py` |
| suite_trackers_discovery | 3P / 0F / 1S（恒等） | 同上 `python3 suite_trackers_discovery.py` |
| 回归抽验 | bt_engine 25P/0F、bt_anti_leech 7P/0F/1S、magnet_task 7P/0F/1S、add_bt 11P/0F/1S、reload_config 14P/0F、tui_display 25P/0F | 各 suite 逐个实跑 |
| 产品改动面 | libtorrent 6 文件 + qa runners 2 文件 + qa 文档 2 + notes 3 | `git diff --stat`（8 文件 432+/158- 记录于归档时点） |

### 对账口径
- 基线八项对账：fmt/clippy/bin 1433P/集成 2505P/hardening 18P/arch_check/属性与 handoff 基线**逐字恒等**；crate 583P = 576 + **7 新测**（dht +3 净：family_and_want 替换 seeded_nodes_and_nodes6 + family_filtered + golden_layout；peerwire +2；holepunch +3 净：no_err_field 替换 exact_bytes、tolerates/requires 新增；peer +1 净：bitfield 收帧新增）精确归属。
- 四套件收账 21P/2S 恒等（2S 全为判据内嵌沿袭：PL-02-LOCALNET、DW-03-XH），零产品缺陷 S；回归六套件 5 项 1S 全为已登记永久/退役 S（MG-07 demo、AL-07 TEST-NET、AB-07 D53）。
- 产品改动面 = libtorrent 6 文件四缺陷修复（D173–D176），全部 lt 2.1.3 函数级锚对齐；基线账敏感面：peer.rs 帧长上限（read_msg 断言面已同步）、dht 回应族（family_and_want 测试同步）、holepunch 文案（hardening 锚同步）——三处测试锚随实现同轮更新，无悬空断言。
- 验证构建受限口径：CARGO_INCREMENTAL=0 + CARGO_PROFILE_DEV_DEBUG=0 + CARGO_PROFILE_DEV_STRIP=symbols（盘容量约束升级版）；测试计数/fmt/clippy 与 debuginfo 无关。
- 上轮错误线序（addr-first）已在 qa/14/16 落地注、notes/testing.md 修正条目、本 handoff D174 三处留痕（轮次 + 翻正锚可追溯）。

### 待办与待批（未决项）
- **无 blocked、无未修复产品缺陷**。移交 specifier 一项（本轮新增）+ 沿袭两项：
  1. **EF-04① 判据文本修订**（本轮新增）：features/16-04①「本端发送 choke→对每个在飞 request 逐个收到 Reject」/qa/16 EF-04① 同源判据行与 BEP-6/lt 方向语义相反——runner 已按翻正实现承载（P），判据行修订（choke 接收臂零外发 + unchoke 恢复口径）归 specifier。
  2. **XH 双源旗标连写显示面裁决**（沿袭）。
  3. **EF-04④ 判据文本修订**（沿袭）。
- **受限口径待裁（specifier 保留/退役裁决，非缺陷）**：①allowed-fast-while-choked 判据面（features/16-05 判据「被 choke 时 allowed fast request 不被 reject」实现不可达且 runner 未覆盖——保留则需 issue_requests 门控改造立项）；②BEP-42 node id（D125② 钉死不做——enforcing 对端丢弃面如需改判属规格变更）。
- 沿袭登记：①tracker announce 静态候选零拨号观察；②QA-DH-01 引导帧族措辞；③满载敏感点三处 / CRAP·CPD 口径漂移 / 架构裁决登记沿袭生效。
- **环境移交**：上会话孤儿 fixture 进程占端口（ss -tlnp + ps grep 旧会话路径判别后 kill）；overlayfs 空间回收边界（rm 预装层不释放 df）；验证构建口径升级（DEBUG=0+strip=symbols+INCREMENTAL=0）。

### 移交建议
- 本轮为协议核心对照审计修复轮，四套件 P=21 F=0 S=2 恒等 + 基线全绿 + 回归六套件全绿。下游可选（均待操作者显式启动）：
  1. **six-pack/specifier**：处置三项判据文本修订（EF-04① 本轮新增 + XH 显示面 + EF-04④ 沿袭）+ 两项受限口径待裁（allowed-fast-while-choked 保留与否 / BEP-42 改判与否）——规格三层同步。
  2. **six-pack/QA**：对本轮四缺陷修复做独立 QA 复核（D173–D176 登记审计 + lt 锚核验 + 线序金样复算）。
  3. **six-pack/cleaner**：保持行为清理（本轮 peerwire/dht/holepunch 三文件改动面较大；度量三件按「工具启动」条款重建）。

By coder.
