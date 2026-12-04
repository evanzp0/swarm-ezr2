# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/coder（20261204 修改任务三 bug 修复轮）——已完成**
> 路径：specifier ✓ → coder ✓ → cleaner ✓ → architect ✓ → hardender ✓ → QA ✓ → **coder（本轮，操作者直启 bug 修复）** ✓
> 会话：six-pack-coder-20261204（上游交接 = handoff.md 历史总账 + 操作者 chat 指令；**全程前台串行**，操作者指令：不并发、不后台）
> 环境：nightly（rust-toolchain.toml 钉定）+ rsproxy sparse + pyte + libtorrent 2.1.3（aliyun pypi，RC-08/PC-13 依赖）
> 本轮产品面改动 = **src/engine/supervisor/{download.rs, download/flow.rs, download/worker.rs} 三文件 + supervisor/mod.rs 测试**（三 bug 修复 + 4 引擎测试新增）；mission.md / features / qa 规程零改动（bug 均为实现层缺陷，规格既有条款已被正确实现）
> 交接四要素①命令清单全部复跑通过；⑥对面 21 套件本轮抽测 11 套件全绿（明细见验证证据）

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器。需求权威 = `mission.md`（v1.68）+ `mission/phase-05.md`（v1.6）+ `mission/phase-01.md`；ezr 不做旧版本兼容沿袭。
- 本轮三 bug 均属「规格正确、实现未达」：并发/限速/代理修改立即生效的规格条款（features/03-modify-task-02/03/10）在 MDM 移植后的引擎实现层断裂。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| （历轮至 QA 终验轮 20261203） | 规格三层 + 产品端实现 + 变异加固 + 终验全量对账 | 已交付 | bin 1229P/0F + 21 UI 套件 245P/0F/8S + clippy 0 + CPD 214 组（历轮 handoff 归档） |
| **coder bug 修复轮（本轮，20261204）** | bug1 并发升→降→升回卡死修复 + bug2 任务级限速热改修复 + bug3 代理热替换（存量连接零打断重拨）修复 + 4 个引擎 TDD 测试 + 经验沉淀 | 已交付 | bin **1233P**/0F（+4 新增）+ g_engine 988P / g_supervisor 962P / g_throttle_err 602P / g_proxy 16P / hardening 322P 全 0F + clippy 0 + fmt 0 + PTY 抽测 11 套件 **151P/0F** |

### 遗留受限项（当前有效）
- **①13-http-turbo PTY runner 欠账（沿袭，移交首位）**：20 场景 runner 构建归下一会话首位（判据 qa/13 v1.3 全文 + features/13 v1.67）。
- **②CPD 存量 214 组**（architect 轮口径沿袭）：本轮零增量。
- **③测试基建迁移不迁移 + lib target 改造**（architect 轮裁决沿袭）：待操作者裁决后单独立轮。
- **④engine↔bt 双向模块引用**（architect 轮登记）：不变。
- **⑤单流降级路径不感知代理热切（本轮新增登记）**：无 Range 服务器降级为单流下载（run_single/single_stream）时，在传响应体不可重拨——代理热切仅对该路径的后续新请求生效（该路径无重请求场景，实际影响面 ≈ 0）；多连接动态分段路径（标准 HTTP 下载）已完整热替换。
- **⑥QA-MT-03 的「暂停→恢复」绕过手法已过时（本轮修复后可退役）**：qa/03 规程行 03 与 suite_modify_task.py QA-MT-03 内的 v1.62 偏差登记注释描述的「热切代理需暂停恢复才重拨」已不再成立（存量连接原地经新代理重拨）——套件本身仍含绕过步骤且实测通过（不影响判据有效性），规程文字修订归 specifier 轮按需处理。

### 实现定义值登记（累计覆盖为最新全量）
- D95–D107 沿袭有效（操作者否决窗口开放）。**本轮无新增 D 值**：三修复均为「实现达规格」缺陷修复，无实现选型分叉；REROUTE_GUARD=15s、reroute 经 Lost 复用既有调度路径等为工程常量/结构选型，不可观察面不登记。

## 二、当前产出情况

### 本会话产物清单（20261204 coder bug 修复轮）
1. **bug1（M 窗口增加并发不生效）**：根因 = supervise 补 spawn 判据 `cap > spawned_upto && quota > start_quota` 的高水位残留（升→降→升回同额度永不重触发，free 身份不复用）。修复 = spawned_upto 改配额镜像（循环顶无条件跟随）+ start_quota 守卫退役（download.rs）。TDD：`reconfigure_reincrease_after_downgrade_spawns_again`（红→绿）+ 产品级 PTY 复现脚本双相位验证（4→8→2→8 直达 8）。
2. **bug2（M 窗口修改限速不生效）**：根因 = TaskCmd::Reconfigure 的 max_download_speed 在 HTTP 侧三处 match 被 `..` 忽略（BT 侧有完整处理可对照）。修复 = Tuners.apply 增参下发 `task_dl.set`（三调用点全改，download.rs/flow.rs）。config 热加载限速链路（ApplyGlobals → dl/ul_throttle.set_rate + http_dl.set）核证无 bug。TDD：`reconfigure_task_limit_slows_within_burst_window`（红→绿）+ PTY 实测（限速后 6s 增量 0.6% ≈ 100KiB/s 贴住设定值）。
3. **bug3（M 窗口指定 socks5 代理，存量连接不走代理）**：根因 = receive() 不感知端点变更（在传响应体持旧 socket 持续走旧通道，仅新请求经新端点）——QA-MT-03 的 v1.62 偏差登记即此缺陷。修复 = request() 捕获 body_ep 快照随体传入 + receive() 增 ep_reroute 门（值比较）→ 弃旧体重请求经新代理（worker 身份/连接行保持，不关任务不重连）+ refused 学习 REROUTE_GUARD 15s 抑制（死代理下连接数守恒）+ 重试退避可被端点变更唤醒（恢复即时）。TDD：`reconfigure_dead_proxy_stalls_in_place_without_churn`（死 socks5：连接数恒 4、字节停滞、切回直连恢复完成）+ `reconfigure_socks5_proxy_reroutes_existing_connections`（内嵌 RFC 1928/1929 socks5 桩：4 条存量连接全部经桩重拨、内容守恒完成）。
4. **产品级 PTY 三相位实测（repro3.py，.work/tmp/repro/）**：直连 4 并发 → M 切 socks5（ezr-proxy 桩）→ 连接数恒 4 + 4 条隧道即现 + 进度继续（**零暂停恢复**）→ M 切死 socks5（127.0.0.1:9）→ 连接数恒 4 + 进度 0.0%（全部连不上）→ M 切回直连 → 立即恢复（6s +4.5%）。**ALL PASS**。
5. **经验沉淀**：notes/architecture.md 新节（spawned_upto 高水位判据 / `..` 吞 Reconfigure 字段判据 / 代理热替换设计 / refused 学习抑制 / watch 代数滞后坑 / socks5 桩 + from_std nonblocking 坑）+ notes/INDEX.md 同步；跨项目规则入 packs/_common/notes/rust.md §6（tokio watch Receiver::clone 继承原接收者 version 的滞后坑——退避塌缩与忙旋转两种事故形态与正解）。

### 验证证据
| 验证项 | 结果 | 命令（cwd = project/ezr，前台串行，DEBUG=0） |
|---|---|---|
| clippy --all-targets | 零警告 | `cargo clippy --all-targets` |
| rustfmt | 无 diff | `cargo fmt --check` |
| 产品 bin 全量单测 | **1233P / 0F**（基线 1229 + 本轮 4 新增） | `cargo test --bin ezr` |
| 集成目标抽测（涉及面） | **全绿 0F**：hardening 322 / g_engine 988 / g_supervisor 962 / g_throttle_err 602 / g_proxy 16 | `cargo test --test <目标>` 逐目标 |
| PTY 套件抽测（11 套件） | **151P / 0F**：modify-task 10 / reload-config 14 / throttle-proxy 10 / ui-conns 18 / download-engine 16 / resume-sidecar 15 / named-proxy 18 / slots-queue 15 / persistence-config 14 / retry-backoff 9 / integrity-check 12 | `python3 project/qa/runners/suite_<name>.py` 逐套件（cwd = 仓库根；throttle-proxy 分批 QA_TP_ONLY 沿四要素①） |
| 引擎级 TDD 四测试 | 红→绿全过（reconfigure_ 过滤 15P = 4 新增 + 11 存量） | `cargo test --bin ezr reconfigure_` |

### 对账口径
- bin：1229 → **1233**（+4 = 本轮三 bug 的引擎级 TDD 测试：reincrease / task_limit / dead_proxy / socks5_reroutes）。
- g_engine：983 → 988、g_supervisor：957 → 962、g_throttle_err：597 → 602（各 +5 = 同一 supervisor/mod.rs 测试模块被三套件挂载，含本轮 4 新增与上轮 ±1 计数差）。
- 产品行为面：修改任务（并发/限速/代理）三项「立即生效」规格条款在动态分段引擎上全部闭环；QA-MT-03 绕过手法失效（历史偏差销项）。

### 待办与待批（未决项）
- **13-http-turbo PTY runner 构建**（移交①沿袭）：20 场景可执行化，建议单独立会话首位执行。
- **qa/03 规程文字修订（移交⑥）**：QA-MT-03 的暂停→恢复绕过步骤与 v1.62 偏差注释已过时，规程/套件文字修订归 specifier 轮按需处理（套件判据本身仍有效）。
- 软 Gherkin hard 级复用面、变异扩面、lib target 改造（沿袭）。
- 提醒沿袭：USTC 对压测 IP 有 abuse 限速，外网对表前必须 curl 对照复测环境基线。

### 移交建议
- 本轮为操作者直启 bug 修复轮（工作流主线已完结）。后续按需单独立轮：13-http-turbo runner 构建轮（首位）→ 规格文字收口轮（QA-MT-03 绕过描述退役）→ 变异扩面轮。
- 回归确认复用四要素①命令清单（14 cargo 目标 + 21 套件逐项）；本轮抽测的 11 套件 + 5 cargo 目标可作为该清单的涉及面子集。

---

## 附：交接四要素（SKILL 硬性要求）

### ①本地验证命令清单（按序）
```sh
cd project/ezr
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH"
export CARGO_PROFILE_DEV_DEBUG=0
cargo clippy --all-targets                               # 零警告
cargo fmt --check                                        # 无 diff
cargo test --bin ezr                                     # 1233P/0F
cargo test --bin ezr reconfigure_                        # 15P（含本轮 4 新增）
cargo test --test hardening                              # 322P/0F
cargo test --test hardening_g_engine                     # 988P/0F
cargo test --test hardening_g_supervisor                 # 962P/0F
cargo test --test hardening_g_throttle_err               # 602P/0F
cargo test --test hardening_g_proxy                      # 16P/0F
bash scripts/arch_check.sh                               # 18 规则
# UI 套件（cwd = 仓库根，逐个前台）：
#   python3 project/qa/runners/suite_<name>.py            # 本轮抽测 11 套件全绿
#   分批对策：QA_TP_ONLY（throttle-proxy）沿四要素①既有口径
# 产品级三 bug 复验（cwd = 仓库根）：
#   python3 .work/tmp/repro/repro1c.py                    # 并发 4→8→2→8（注意：.work/tmp 会话级，complete 后清除）
#   python3 .work/tmp/repro/repro2.py                     # M 窗口限速贴住 100KiB/s
#   python3 .work/tmp/repro/repro3.py                     # socks5 热替换三相位
```

### ②会话运行时产物位置与复现方法
- 三 bug 复现/复验脚本（.work/tmp/repro/repro1.py、repro1b.py、repro1c.py、repro2.py、repro3.py）：complete 后随 .work 清除；复现 = 四要素① 尾段命令重跑，或按 notes/architecture.md 20261204 节的判据重建。
- socks5 桩内嵌于 supervisor/mod.rs 测试（socks5_stub/socks5_handle_conn），无需外部进程。
- pristine 基线：本轮产品树增量 = src/engine/supervisor/{download.rs, download/flow.rs, download/worker.rs} + src/engine/supervisor/mod.rs（测试）+ packs/_common/notes/rust.md + project/notes/{architecture.md, INDEX.md}（git diff 可见）。

### ③feature 注释块与差分复用注意事项
- 本轮零 feature/QA 文档改动：21 个 feature 自带 acceptance-mutation-manifest 全部沿袭有效（soft 级复用校验 = version/feature_name/feature_path/background_hash/scenario_hash/mutation_count/equivalence_filter_hash 全通过且 Survived=0/Errors=0）。
- mutator 每次运行会把新 manifest 写回 feature 文件——任何会话复跑后必须 `git checkout -- project/features/<name>.feature` 恢复（历轮账目保全纪律沿袭）。

### ④等价突变体清单及失效条件
- 历轮 13 项等价突变体清单沿袭有效（见 QA 终验轮 handoff 归档；本轮产品面改动未触及该清单任何点位）。
- 本轮新增代码的变异面（supervise spawned_upto 跟随逻辑 / Tuners.apply 三参 / ep_reroute 门 / reroute_guard）归后续 hardender 轮按需扩清单；其中 `spawned_upto = cap` 的无条件跟随与 `ep_reroute` 的值比较门已有行为级测试钉死（reincrease / dead_proxy / socks5_reroutes 三测试即为杀灭底座）。
