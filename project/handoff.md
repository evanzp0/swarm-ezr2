# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/cleaner（20261223 清理轮：操作者 chat 指令——执行 six-pack/cleaner；遇问题在合理正确前提下自行决策、解决遗留问题；参考 libtorrent 2.1.x 源码实现）**
> 路径：specifier（20261221）✓ → coder（20261222 系列四轮）✓ → specifier（20261222-4）✓ → coder（20261223 门控）✓ → coder（20261223-2 精简）✓ → coder（20261223-3 BT 三项修复）✓ → coder（20261223-4 经验库精简 + 宪法修订）✓ → **cleaner（本轮 20261223）**
> 会话：six-pack-cleaner-20261223（上游交接 = 上轮 handoff + 操作者 chat 指令；本轮任务 = 保持行为不变的清理 + 覆盖率 + CRAP/DRY + 变异点扫描——已收口）
> 环境：全新沙箱重建（rustup 钉版 nightly-2026-12-20 rsproxy + cargo rsproxy sparse + .tools/ 四件套：cargo-mutants 27.1.0、cargo-llvm-cov 0.9.4、PMD 7.30.0（java 21）、libtorrent v2.1.3 参考源码）；顺序执行不并发、全程前台分块

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 MDM 移植 + BT 引擎 + TUI + libtorrent crate 协议核心）。需求权威 = `mission.md`（v1.86）+ `mission/phase-01.md`（v1.62）+ `phase-02.md`（v1.30）+ `phase-03.md`（v1.9）+ `phase-04.md`（v1.2）+ `phase-05.md`（v1.7）；ezr 不做旧版本兼容（操作者钦定沿袭）。
- ezr-demo：仓内 TUI 界面演示原型（镜像参照物，永久豁免六包各角色，历轮零触碰沿袭）。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| 历轮至 coder（20261223-4） | 规格三层 + 产品全量实现 + libtorrent crate + 修复族（D173–D180）+ notes 精简态 | 已交付（归档 swarm-20261223-183255 沿袭） | 上轮口径：crate 593P/0F + bin 1436P/0F + 集成 995/2/1 + fmt/clippy/arch_check 全绿 |
| **cleaner（20261223 清理轮）** | ①保持行为 DRY 收敛 17 处（libtorrent 9 处 + ezr 8 处，见当前节清单）；②CRAP 头部点位拆分与补测（stage_offer 提取、on_cmd_key/paste 补 4 测试）；③覆盖率/CRAP/DRY/变异点四度量全量实测与对账；④notes 四条经验合并；⑤本 handoff | 已交付（本轮归档） | fmt 零差异 + clippy 0 警告 + crate 593P/0F/4I + bins 1436/46/6/24 全 P/0F + 集成 2/1/999 全 P/0F + 覆盖率 94.8% |

### 遗留受限项（当前有效）
- **已定案验收边界（非待办）**：①QA-PL-02-LOCALNET 本地网段臂 S；②QA-MG-07 demo 演示臂 S（demo 永久豁免）；③demo PTY verify 家族不修；④QA-AB-07 D53 退役留空位；⑤QA-AL-07 TEST-NET 沙箱无可达对端 S；⑥QA-HT-10 稀疏判据 S 兜底。
- **受限口径登记（当前有效）**：①choker 侧入站待决请求 reject 未实现；②per-request 超时 reaper 未建；③tracker announce 静态候选零拨号观察；④QA-DH-01 引导帧族措辞。
- **cleaner 轮新增登记（见当前节对账）**：①18 个文件变异点 >100（模块边界归 architect，rust.md 口径不强行拆）；②CRAP comp>6 残余点位为异步编排核心/分发核心（tick 臂、run() 主循环、dht.rs:1291、peerwire.rs:503 族）；③engine/mod.rs tick 臂 CRAP 144→177（提取移走已覆盖行致 cov 分母口径漂移，属度量口径恶化非行为恶化）；④tracker-pool 15 参调用表重复（结构体化归 architect）。
- **上轮声明项沿袭**：①WebRTC 臂无对端 IP 身份域不适用 IP 黑名单（非缺口）；②做种恢复与 recheck_all 路径 announce 串行沿袭；③QA-EF-05 判据列「runner 未覆盖面」立项注回填归 specifier 轮。
- 本轮无 blocked。

### 实现定义值登记
- D151–D180 登记沿袭生效；本轮**零产品行为改动、零新增 D 值**（全部改动为保持行为的提取/委托/测试追加，测试数 +4：paste 3 + cmd 1）。

## 二、当前产出情况

### 本会话产物清单（全部保持行为不变）
1. **libtorrent DRY 收敛（9 处）**：magnet.rs `hex_fixed<const N>` 泛型化（hex20/hex32 委托）；metasession.rs `spawn_sub_relay<T>` 统一 DHT/LSD 订阅中继泵；trackpool.rs `make_announce_ctx`（v1/v2 ctx 构造合并）+ `stage_offer`（ws_prepare_offers 定向/盲发同构臂合并）；pieceio.rs `for_each_partial_overlap`（partial_selected_bytes/per_file_selected_bytes 交叠累加共享）；engine/mod.rs `qa_probe_write`+`qa_probe_conns`（QAPROBE 探针块）、`flip_to_seeding`（转做种完成块 ×2）、`emit_progress_and_conns`（进度+连接发射块 ×2）、`merge_tracker_candidates`（候选合并块 ×2）。
2. **ezr DRY 收敛（8 处）**：engine/mod.rs `bt_shared_for_tests`→`engine_bt_shared_with_dl_rate(0)` 委托、`shared_free`→`EngineShared::for_test()` 委托；mouse.rs `area_drag_origin`（7 处拖拽注册同构）；app/engine/bt.rs `task_name_and_mut`+`seed_reset_values`（on_bt_done/on_bt_verified 共享）；model/config.rs `dedup_map_entries`（dht_entries_val/peer_connection_protocol_val 骨架共享）；app/dialogs.rs+bt_dialog.rs `proxy_selection_for`；dialogs.rs `parse_speed_raw`（parse_speed_limit/canonical_speed_form 前奏共享）；ui `panel_block`（7 处 Block 链共享；tree.rs 因 render_block 生命周期保持内联）；tick.rs `launch_http_slot`（HTTP 启动块 ×2）。
3. **CRAP 补测（纯追加 4 测试）**：paste.rs dlg_apply_paste UpLimit/CkValue/AddBt 臂 ×3；cmd.rs on_cmd_key 键分发臂 ×1。
4. **notes 四条经验合并**（testing.md llvm-cov 陷阱续 + 负载敏感家族补 stall_ms；environment.md rustup default 卸载序 + llvm-cov 内层布局）。
5. `project/handoff.md`：本文件。

### 验证证据
| 验证项 | 结果 | 命令（可复现） |
|---|---|---|
| fmt | 零差异 | `cargo fmt --all -- --check` |
| clippy | 0 警告（--all-targets；日志仅 rsproxy 504 网络噪音） | `cargo clippy --all-targets` |
| libtorrent crate | 593P/0F/4I（含 12 property 过滤态 581+12） | `cargo test -p libtorrent --lib` |
| ezr bins | 1436P/0F + fixture 46P + mkt 6P + proxy 24P | `cargo test --bins` |
| 集成 | g_main 2P + g_proxy 1P + g_live 999P/0F（999 = 995 + 追加 4 经挂载收编传导） | `cargo test --test hardening_g_<main/proxy/live>` |
| 覆盖率 | 行覆盖 94.8%（94.7%→94.8%） | 直采管线见 notes/testing.md「llvm-cov 直采管线」 |
| 变异点扫描 | ezr 5972 点（5958→+14 测试追加）、libtorrent 3944 点（3950→−6 DRY） | `cargo mutants --list [-p libtorrent]` |
| PMD CPD | ezr 106 组（117→−11）、libtorrent 339 组（347→−8） | `pmd cpd --dir <src> --language rust --minimum-tokens 70 --format csv`（阳性对照先行验证生效） |

### CRAP 对账（crap_calc.py 同口径同工具；产品面 = cfg(test) mod span 外 + 非 tests/ 载体）
- 产品侧 CRAP>6：273 → **270**。头部点位变化：
  - trackpool.rs ws_prepare_offers：186.96 → **108.47**（stage_offer 提取，comp 15→12；残余为定向/盲发循环编排）；
  - cmd.rs on_cmd_key：40.54 → **22.50**（补测 cov 0.486→0.649；comp=14 属键分发核心，登记口径）；
  - paste.rs dlg_apply_paste CkValue 臂：21.19 → **出榜**（补测后 cov→1 段）；
  - mouse.rs 拖拽注册：49.75 → **42.08**（area_drag_origin 提取 comp 10→9）；
  - engine/mod.rs tick 臂：144.35 → 177.25（提取移走已覆盖行致 cov 分母口径漂移，**登记为度量口径恶化**，非行为面；comp=20 异步编排核心归 architect）。
- 未动点位沿袭：metasession.rs:1222/1286（测试侧）、main.rs:258（进程适配壳不可单测）、sentinel.rs:51/nat.rs:102（环境边界模块）、dht.rs:1291（comp=33）、engine/mod.rs:240（comp=37 run() 分发核心）——按 SKILL「拆不动的残余高 comp 点登记口径而非硬凑」。
- 变异点 >100 文件 18 个（全部 src/ 交互层 + libtorrent 协议大件 utp.rs 608/dht.rs 417/pieceio.rs 297）：模块边界拆分归 architect + hardender（packs/_common/notes/rust.md 口径），计数清单见 `.work/mutants_after.log`/`mutants_lt_after.log`。

### 对账口径
- 覆盖率采集 = 直采管线（cargo-llvm-cov 仅建档跑构建；计数采集一律直跑 9 个测试二进制 + 显式 LLVM_PROFILE_FILE + llvm-profdata merge + llvm-cov export per-binary；cargo-llvm-cov 自带报告管线会丢 `-p <member>` profraw，见 notes）。
- CRAP = qa/runners/crap_calc.py 原脚本原口径（决策点集 if/while/for/match/loop + &&/||/?；闭包并入外层取极值；幻影行判据不变）；产品面过滤 = cfg(test) mod span（列 0 闭括号启发式）。
- CPD 对比同旗标同范围（--minimum-tokens 70；阳性对照 136 token/2 处生效后采信）。
- 本轮两起假 FAIL：ezr-fixture stall_ms_delays_body_after_headers ×2（重负载时序；三证法：单跑绿 + 全套复跑绿 + 该 bin 零改动 → 环境性假 FAIL，修正结果）；资源性 ENOSPC 一次（清盘后原样重跑全绿）。

### 待办与待批（未决项）
- 无 blocked、无待批。沿袭与新增登记见「遗留受限项」。
- 下游裁决项：①>100 变异点文件的模块边界拆分（architect→hardender 兑现）；②CRAP comp>6 异步编排核心的架构级收口（architect）；③tracker-pool 参数表结构体化（architect）。

### 移交建议
- 本轮为保持行为清理轮（产品行为零改动，测试 +4），按 SKILL 移交建议：**下一步运行 `six-pack/architect`**（收口模块边界与 CRAP 残余高 comp 点位），或由操作者显式启动 six-pack/hardender 做全量变异验证。

By cleaner.
