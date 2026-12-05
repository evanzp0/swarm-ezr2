# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/coder（20261205 HTTP 并发热调偶发失效 bug 修复轮）——已完成**
> 路径：specifier ✓ → coder ✓ → cleaner ✓ → architect ✓ → hardender ✓ → QA ✓ → coder（修改任务三 bug 修复轮）✓ → coder（BT 勾选分块视图修复轮）✓ → **coder（本轮，操作者直启 bug 修复）** ✓
> 会话：six-pack-coder-20261205（上游交接 = handoff.md 历史总账 + 操作者 chat 指令；**全程前台串行**，操作者指令：不并发、不后台、不兼容旧版本）
> 环境：nightly 1.102.0（rust-toolchain.toml 钉定，本轮 rustup 经 rsproxy 镜像装机）+ rsproxy sparse registry + pyte + wcwidth + libtorrent 2.1.3（aliyun pypi，本轮重装）；工具链 PATH 注入 `export PATH="$HOME/.cargo/bin:$PATH"`、构建统一 `CARGO_INCREMENTAL=0`
> 本轮产品面改动 = **src/engine/supervisor/download.rs（supervise）+ src/engine/supervisor/download/worker.rs（退场双臂）+ src/engine/planner/mod.rs（can_grow/split_point）+ 新增测试×2**（补 spawn 电平式收敛 + 梯耗尽退场清行）；mission.md / features / qa 规程零改动（bug 属实现层缺陷：features/03 场景 02 的「上调：活跃连接数在下一调度周期升至 ≤ after」既有条款未被热调路径在扰动下稳定达成）
> 交接四要素①命令清单全部复跑通过；⑥21 套 UI 套件本轮全量实跑全绿（明细见验证证据）

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器。需求权威 = `mission.md`（v1.68）+ `mission/phase-05.md`（v1.6）+ `mission/phase-01.md`；ezr 不做旧版本兼容沿袭（操作者本轮重申）。
- 本轮 bug（操作者直启）：HTTP 任务热调并发「从小改大」偶发不生效——如 100 MiB 文件进度 ≤1% 时 4→2→8，结果可能停在 4 并发；偶发非必现，要求检查代码算法逻辑。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| （历轮至 BT 勾选分块视图修复轮 20261204b） | 规格三层 + 产品端实现 + 变异加固 + 终验全量对账 + 修改任务三修复 + 分块视图修复 | 已交付 | bin 1236P/0F + 21 UI 套件全绿 + clippy 0 + arch_check 全过（历轮 handoff 归档） |
| **coder HTTP 并发热调收敛轮（本轮，20261205）** | supervise 补 spawn 电平式收敛（废除 spawned_upto 高水位）+ Planner::can_grow/split_point + worker 梯耗尽/link_dead 退场 drop_conn 双臂 + 测试×2 + 经验沉淀 | 已交付 | bin **1238P**/0F（+2 新增）+ hardening 324P / g_engine 993P / g_supervisor 967P / g_throttle_err 606P / g_proxy 16P 全 0F + clippy 0 + fmt 无 diff + arch_check 全过 + **21 套 UI 套件全量 257P/0F/15S** + 红测实锤（修前 90s 超时 → 修后 17s 绿） |

### 遗留受限项（当前有效）
- **①13-http-turbo PTY runner 欠账（沿袭，移交首位）**：20 场景 runner 构建归下一会话首位（判据 qa/13 v1.3 全文 + features/13 v1.67）。
- **②CPD 存量 214 组**（architect 轮口径沿袭）：本轮零增量。
- **③测试基建迁移不迁移 + lib target 改造**（architect 轮裁决沿袭）：待操作者裁决后单独立轮。
- **④engine↔bt 双向模块引用**（architect 轮登记）：不变。
- **⑤单流降级路径不感知代理热切**（修改任务三 bug 修复轮登记）：不变，实际影响面 ≈ 0。
- **⑥QA-MT-03 的「暂停→恢复」绕过手法已过时**（上上轮登记）：套件判据仍有效，规程文字修订归 specifier 轮按需处理。
- **⑦Task.chunk_done 写-only 死状态（沿袭，移交 cleaner）**：不变。
- **⑧上轮 handoff 总账 218P 与分项和 257P 不符（本轮发现，登记）**：20261204b handoff 的「21 套件 218P/0F/15S」与其分项明细加和（257）不一致，违反「总账数字必须能从分项明细复算自洽」纪律；本轮实测分项和 = 257，总账按 257 记录（实测为准）。

### 实现定义值登记（累计覆盖为最新全量）
- D95–D107 沿袭有效（操作者否决窗口开放）。**本轮无新增 D 值**：修复收口 features/03-02「上调：活跃连接数在下一调度周期升至 ≤ after（D19/D30 既有立即生效口径）」+ features/13-11 坡道既有条款（INITIAL_PIECE 尺寸上限在无热调时全程有效、热调后让位 quota），无实现选型分叉。

## 二、当前产出情况

### 本会话产物清单（20261205 coder HTTP 并发热调收敛轮）
1. **bug（HTTP 热调并发从小改大偶发不生效）**：根因 = `supervise` 补 spawn 采用「`cap > spawned_upto`」边沿触发高水位——把「配额曾到达」误当「worker 确实在场」，三类赤字一旦出现永搁浅：①收缩（4→2）退场 worker 异步回池 `free`，若上调（2→8）先于回池到达，burst 只 spawn `next_id` 余量且 `spawned_upto=quota`，晚回池身份再无 spawn 触发（活跃数停在 6/7）；②HostLimits 学习（FR-05-07）把 cap 压低后 `spawned_upto==quota`，**10 分钟衰减后 cap 恢复也永不回补**——服务器瞬时 429/拒连学得 cap≈4 时，热调 8 恒停 4，整个下载期不自愈（操作者实测「结果只有 4」的主形态）；③cap 回落再回升同理。伴随缺陷：worker 梯耗尽/link_dead 退场不 `drop_conn`，遗留 Retrying 幽灵行使活跃连接数虚高、并发面板失真。修复 = **supervise 每轮按 `set.len() < cap && planner.can_grow()` 电平式补足 spawn**（连接数恒收敛 min(cap, planner 容量)，竞态/上限/衰减全部自愈）+ **`hot` 标志**（首次 quota changed 置位；置位前补 spawn 上限 = min(cap, ceil(size/64KiB)) 保住尺寸坡道全程语义，热调后让位 quota 沿袭 hot-raise 绕坡道旧语义）+ **Planner::can_grow**（镜像 assign 的 after=None 胃口：开放段 || 最大段可切分，与 assign 共用 `split_point` 单点）作补 spawn 前置闸防空转 + **worker 梯耗尽/link_dead 退场 `drop_conn` 双臂**（连接行生命周期与 worker 生命周期同步终结）。
2. **TDD 双测**：`regrow_converges_after_late_worker_exits`（集成：quota 2→8 + dropuntil_ms=16500 时间窗构造确定性梯耗尽，三段式断言「到位→跨窗→稳态收敛 8」；修前实锤红 90s 超时、修后 17s 绿）+ `can_grow_mirrors_assign_appetite`（planner 单测：无主段可领/满持不可切=不可增员/make_single 禁增员/resume 开放段可领/与 assign 同步收口）+ mock_server 新增 `dropuntil_ms` 模式（窗内 Range 请求无响应关闭，构造重试梯）。
3. **经验沉淀**：notes/architecture.md（电平式收敛 vs 边沿触发高水位 / can_grow 前置闸 / hot 标志坡道语义 / 退场清行 / watch 快速连发合并中间值）+ notes/testing.md（稳态断言优于瞬时 dip / dropuntil_ms 时间窗构造）+ INDEX.md 同步。

### 验证证据
| 验证项 | 结果 | 命令（cwd = project/ezr，前台串行，CARGO_INCREMENTAL=0） |
|---|---|---|
| clippy --all-targets | 零警告 | `cargo clippy --all-targets` |
| rustfmt | 无 diff | `cargo fmt --check` |
| 产品 bin 全量单测 | **1238P / 0F**（基线 1236 + 本轮 2 新增） | `cargo test --bin ezr` |
| 集成目标全量（涉及面） | **全绿 0F**：hardening 324 / g_engine 993 / g_supervisor 967 / g_throttle_err 606 / g_proxy 16 | `cargo test --test <目标>` 逐目标 |
| 架构边界 | 全部规则通过 | `bash scripts/arch_check.sh` |
| UI 套件全量（21 套件本轮全实跑） | **257P / 0F / 15S**：modify-bt 4 / ui-pieces 7 / add-bt 11+1S / bt-engine 17+7S / tui-display 25 / trackers-window 6 / download-engine 16 / bt-anti-leech 1+7S / integrity-check 12 / slots-queue 15 / resume-sidecar 15 / modify-task 10 / add-task 22 / ui-conns 18 / cmd-window 8 / reload-config 14 / named-proxy 18 / persistence-config 14 / retry-backoff 9 / config-template 5 / throttle-proxy 10（QA_TP_ONLY 四批：1 / 2,3,4 / 5,6,7 / 8,9,10） | `python3 project/qa/runners/suite_<name>.py` 逐套件（cwd = 仓库根；跑前 `cargo build` 四二进制 + aliyun pypi 装 pyte/wcwidth/libtorrent） |
| 引擎级 TDD 双测 | 红（修前 90s 超时实锤）→ 绿（17s） | `cargo test --bin ezr -- regrow_converges can_grow_mirrors` |

### 对账口径
- bin：1236 → **1238**（+2 = regrow_converges_after_late_worker_exits / can_grow_mirrors_assign_appetite）。
- hardening：323 → 324（+1）、g_engine：991 → 993（+2）、g_supervisor：965 → 967（+2）、g_throttle_err：604 → 606（+2）、g_proxy：16 → 16（±0）——差值 = 各套件挂载树对两处新增测试的收录面差异（挂载自动收编对账口径沿袭，纯增量无丢失信号）。
- UI 套件：21 套件 **257P/0F/15S**（S 集沿袭既有限 skip 项，add-bt 1S / bt-engine 7S / bt-anti-leech 7S）。**上轮总账 218P 与其分项和 257 不符，本轮总账按分项和自洽记录（见遗留⑧）**。
- 产品行为面：HTTP 任务热调并发后，活跃连接数在下一调度周期收敛至 min(配额, 学习上限, planner 容量)——上调必达、下调即时收缩、退场连接行即时消失、服务器瞬时拒连学得的上限在衰减后自动重探恢复。

### 待办与待批（未决项）
- **Task.chunk_done 死状态清理（移交⑦沿袭，建议 cleaner 轮）**：不变。
- **13-http-turbo PTY runner 构建（移交①沿袭）**：20 场景可执行化，建议单独立会话首位执行。
- **qa/03 规程文字修订（移交⑥沿袭）**：归 specifier 轮按需处理。
- **⑧总账自洽纪律（本轮登记）**：后续会话 handoff 总账数字必须能从分项明细复算自洽（本轮已按 257 修正）。
- 提醒沿袭：USTC 对压测 IP 有 abuse 限速，外网对表前必须 curl 对照复测环境基线。

### 移交建议
- 本轮为操作者直启 bug 修复轮（工作流主线已完结）。后续按需单独立轮：13-http-turbo runner 构建轮（首位欠账）→ cleaner 轮（chunk_done 死状态清理 + 常规收敛）→ 规格文字收口轮。
- 回归确认复用四要素①命令清单（5 cargo 目标 + 21 套件逐项）。
- 若操作者复测外网热调仍遇「并发不足」，先区分三类形态：服务器持续拒连（学习上限生效，10 分钟衰减后自愈——features/13-11 既有行为）→ 上限衰减后仍不足（新回归，报障）→ 服务器正常（本轮已修，上调必达）。

---

## 附：交接四要素（SKILL 硬性要求）

### ①本地验证命令清单（按序）
```sh
cd project/ezr
export PATH="$HOME/.cargo/bin:$PATH"
export CARGO_INCREMENTAL=0
cargo clippy --all-targets                               # 零警告
cargo fmt --check                                        # 无 diff
cargo test --bin ezr                                     # 1238P/0F
cargo test --test hardening                              # 324P/0F
cargo test --test hardening_g_engine                     # 993P/0F
cargo test --test hardening_g_supervisor                 # 967P/0F
cargo test --test hardening_g_throttle_err               # 606P/0F
cargo test --test hardening_g_proxy                      # 16P/0F
bash scripts/arch_check.sh                               # 全部规则通过
# UI 套件（cwd = 仓库根，逐个前台；跑前确认 target/debug 下
# ezr / ezr-mktorrent / ezr-fixture / ezr-proxy 四二进制已构建
# 且 pip3 装 pyte wcwidth libtorrent——本轮经 aliyun pypi 重装）：
#   python3 project/qa/runners/suite_<name>.py            # 21 套件全绿
#   分批对策：QA_TP_ONLY（throttle-proxy：1 → 2,3,4 → 5,6,7 → 8,9,10）
# 引擎级双测：
#   cargo test --bin ezr -- regrow_converges can_grow_mirrors   # 全过
```

### ②会话运行时产物位置与复现方法
- 本轮无 .work/tmp 临时产物（复现探针即四要素①尾段双测；`regrow_converges_after_late_worker_exits` 集成测内含 mock_server `dropuntil_ms=16500` 时间窗 + 300 MiB 稀疏文件 fixture，单测自足）。
- pristine 基线：本轮产品树增量 = src/engine/supervisor/download.rs + src/engine/supervisor/download/worker.rs + src/engine/planner/{mod.rs,tests.rs} + src/engine/supervisor/mod.rs（fixture 模式与集成测）+ project/notes/{architecture.md,testing.md,INDEX.md}（git diff 可见）。
- QA 依赖装机：pyte/wcwidth/libtorrent 2.1.3 经 aliyun pypi 镜像（`pip3 install -i https://mirrors.aliyun.com/pypi/simple/ pyte wcwidth libtorrent`）；工具链经 rsproxy 镜像（`RUSTUP_DIST_SERVER=https://rsproxy.cn RUSTUP_UPDATE_ROOT=https://rsproxy.cn/rustup`）。

### ③feature 注释块与差分复用注意事项
- 本轮零 feature/QA 文档改动：21 个 feature 自带 acceptance-mutation-manifest 全部沿袭有效。
- mutator 每次运行会把新 manifest 写回 feature 文件——任何会话复跑后必须 `git checkout -- project/features/<name>.feature` 恢复（历轮账目保全纪律沿袭）。

### ④等价突变体清单及失效条件
- 历轮 13 项等价突变体清单沿袭有效（本轮产品面改动未触及该清单任何点位）。
- 本轮新增代码的变异面（supervise 的 hot 标志翻转点 / cap 电平计算 / can_grow 开放段与切分闸 / worker 双臂 drop_conn 位置）归后续 hardender 轮按需扩清单；两处 TDD 测试即杀灭底座（regrow 集成测钉「晚退场身份必须回补」，can_grow 单测钉「与 assign 胃口同步」——删除 hot 门、删除 can_grow 闸、回退边沿触发高水位三者均使既有测试变红或行为回归）。
