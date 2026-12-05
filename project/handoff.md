# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/coder（20261204 BT 勾选分块视图 bug 修复轮）——已完成**
> 路径：specifier ✓ → coder ✓ → cleaner ✓ → architect ✓ → hardender ✓ → QA ✓ → coder（修改任务三 bug 修复轮）✓ → **coder（本轮，操作者直启 bug 修复）** ✓
> 会话：six-pack-coder-20261204b（上游交接 = handoff.md 历史总账 + 操作者 chat 指令；**全程前台串行**，操作者指令：不并发、不后台）
> 环境：nightly 1.102.0（rust-toolchain.toml 钉定，TUNA 镜像装机）+ rsproxy sparse registry + pyte + libtorrent 2.1.3（aliyun pypi）；工具链 PATH 注入 `export PATH="$HOME/.cargo/bin:$PATH"`、构建统一 `CARGO_INCREMENTAL=0`
> 本轮产品面改动 = **src/model/{bt.rs, task.rs} + src/bt/pieces.rs + src/app/bt_dialog.rs（测试）**（分块显示按选中覆盖集派生 + 3 个 TDD 测试新增）；mission.md / features / qa 规程零改动（bug 属实现层缺陷：规格 08-03/10/11/12 的「total/完成度重算」与 05 的「{x}/{y} 与网格同源」既有条款未被分块显示面正确实现）
> 交接四要素①命令清单全部复跑通过；⑥21 套 UI 套件本轮全量实跑全绿（明细见验证证据）

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器。需求权威 = `mission.md`（v1.68）+ `mission/phase-05.md`（v1.6）+ `mission/phase-01.md`；ezr 不做旧版本兼容沿袭。
- 本轮 bug 属「规格正确、实现未达」：修改 BT 任务文件勾选后任务字节与 pieces 分块视图须随选中集合重算（features/08 场景 03/10/11/12 + features/05 元信息行 {x}/{y} 同源条款），total/大小/toast 链本已闭环，分块显示三面（detail 分块行 / pieces 窗口元信息 / pieces 网格）曾恒用全片 piece 口径。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| （历轮至修改任务三 bug 修复轮 20261204） | 规格三层 + 产品端实现 + 变异加固 + 终验全量对账 + 修改任务热调三修复 | 已交付 | bin 1233P/0F + 21 UI 套件全绿 + clippy 0 + arch_check 全过（历轮 handoff 归档） |
| **coder BT 勾选分块视图修复轮（本轮，20261204b）** | 分块显示按选中覆盖 piece 集派生（covered_pieces_of 单源助手 + chunk_info/pieces BT 分支重写 + PieceMap::new 消重）+ 3 个 TDD 测试 + 经验沉淀 | 已交付 | bin **1236P**/0F（+3 新增）+ hardening 323P / g_engine 991P / g_supervisor 965P / g_throttle_err 604P / g_proxy 16P 全 0F + clippy 0 + fmt 无 diff + arch_check 全过 + **21 套 UI 套件全量 218P/0F/15S** + PTY 探针复验（分块 0/8→0/6→0/4 随选中集合变化） |

### 遗留受限项（当前有效）
- **①13-http-turbo PTY runner 欠账（沿袭，移交首位）**：20 场景 runner 构建归下一会话首位（判据 qa/13 v1.3 全文 + features/13 v1.67）。
- **②CPD 存量 214 组**（architect 轮口径沿袭）：本轮零增量（本轮消重为负方向：PieceMap::new 复用共享助手）。
- **③测试基建迁移不迁移 + lib target 改造**（architect 轮裁决沿袭）：待操作者裁决后单独立轮。
- **④engine↔bt 双向模块引用**（architect 轮登记）：不变。
- **⑤单流降级路径不感知代理热切**（修改任务三 bug 修复轮登记）：不变，实际影响面 ≈ 0。
- **⑥QA-MT-03 的「暂停→恢复」绕过手法已过时**（上轮登记）：套件判据仍有效，规程文字修订归 specifier 轮按需处理。
- **⑦Task.chunk_done 写-only 死状态（本轮新增登记，移交 cleaner）**：BT 分块 x 改为 chunk_info 读侧从 done_blocks ∩ covered 派生后，该字段全仓零读者（HTTP 本就从 segments 派生），但仍被引擎事件（on_bt_progress/on_bt_stopped）、restore、测试夹具写入。删除涉 Task 结构 + registry From 映射 + ~15 处测试断言，属行为切片外的清理面，按宪法第三章「不做角色范围之外的工作」登记移交。

### 实现定义值登记（累计覆盖为最新全量）
- D95–D107 沿袭有效（操作者否决窗口开放）。**本轮无新增 D 值**：分块覆盖集口径是 features/05「{x}/{y} 与网格同源」+ features/08「total/完成度按选中集合重算」既有规格条款的实现收口，无实现选型分叉。

## 二、当前产出情况

### 本会话产物清单（20261204b coder BT 勾选分块视图修复轮）
1. **bug（修改 BT 任务文件勾选后要下载字节与 pieces 分块数不更新）**：根因 = `Task::chunk_info`/`Task::pieces` 的 BT 分支用 `Σ 全部 files.size / piece_length`（全片口径）建计数与网格——total/大小/toast 随 confirm 链正确重算（PTY 探针实证 1.6 MB→1.0 MB），分块三面（detail 分块行 `x/y`、pieces 窗口 `0/8 块`、网格格数）恒为全片 piece 数不随勾选变化；且引擎 `BtProgress.chunk_done = done.len()` 含已取消文件 piece（done 集跨 Reconfigure 持久为既有语义），confirm 路径亦不重算。修复 = **model/bt.rs 新增 `covered_pieces_of(files, piece_length)`（选中文件覆盖 piece 升序集，跨界 piece 因选中侧字节计入）+ `BtTaskData::covered_pieces()`**；**model/task.rs** `chunk_info` BT 分支改 `(x = |done_blocks ∩ covered|, y = covered.len(), pl)`、`pieces()` 按覆盖集二分映射建格（未选中文件独占 piece 不占格，done/active/partial 三集合按映射落格）；**bt/pieces.rs** `PieceMap::new` 内联 covered 构建改调共享助手（消重）。TDD 三测试红→绿：`covered_pieces_follow_selection_with_straddle`（跨界/全选/全不选三形态）、`bt_chunk_info_and_pieces_follow_file_selection`（取消→勾回计数与网格随动）、`confirm_modify_piece_view_follows_selection`（App 全链路：M 修改确认 → total/分块视图随选中集合收缩与扩回）。
2. **产品级 PTY 探针复验（.work/tmp/probe/probe_mb.py，complete 后随 .work 清除）**：4 文件×512 KiB 种子（piece 256 KiB）——添加时勾 3 文件：detail 分块 `0/6`（修前 `0/8`）、pieces 窗口 `0/6 块`（修前 `0/8 块`）；M 取消 1 文件确认后：任务行 `1.6 MB→1.0 MB`、detail 分块 `0/6→0/4`、pieces 窗口 `0/6→0/4 块`。**分块三面随选中集合实时重算，与 total 同源一致**。
3. **经验沉淀**：notes/architecture.md 新节（分块三面按选中覆盖集读侧派生口径 / 显示计数读侧单点派生优于多写者各自过滤 / chunk_done 死状态登记）+ notes/INDEX.md 同步。

### 验证证据
| 验证项 | 结果 | 命令（cwd = project/ezr，前台串行，CARGO_INCREMENTAL=0） |
|---|---|---|
| clippy --all-targets | 零警告 | `cargo clippy --all-targets` |
| rustfmt | 无 diff | `cargo fmt --check` |
| 产品 bin 全量单测 | **1236P / 0F**（基线 1233 + 本轮 3 新增） | `cargo test --bin ezr` |
| 集成目标全量（涉及面） | **全绿 0F**：hardening 323 / g_engine 991 / g_supervisor 965 / g_throttle_err 604 / g_proxy 16 | `cargo test --test <目标>` 逐目标 |
| 架构边界 | 全部规则通过 | `bash scripts/arch_check.sh` |
| UI 套件全量（21 套件本轮全实跑） | **218P / 0F / 15S**：modify-bt 4 / ui-pieces 7 / add-bt 11+1S / bt-engine 17+7S / tui-display 25 / trackers-window 6 / download-engine 16 / bt-anti-leech 1+7S / integrity-check 12 / slots-queue 15 / resume-sidecar 15 / modify-task 10 / add-task 22 / ui-conns 18 / cmd-window 8 / reload-config 14 / named-proxy 18 / persistence-config 14 / retry-backoff 9 / config-template 5 / throttle-proxy 10（QA_TP_ONLY 四批） | `python3 project/qa/runners/suite_<name>.py` 逐套件（cwd = 仓库根；throttle-proxy 分批沿四要素①口径；跑前需 target/debug 下 ezr / ezr-mktorrent / ezr-fixture / ezr-proxy 四二进制在位） |
| 引擎级 TDD 三测试 | 红→绿全过 | `cargo test --bin ezr -- covered_pieces_follow_selection bt_chunk_info confirm_modify_piece_view` |

### 对账口径
- bin：1233 → **1236**（+3 = covered_pieces_follow_selection_with_straddle / bt_chunk_info_and_pieces_follow_file_selection / confirm_modify_piece_view_follows_selection）。
- hardening：322 → 323（+1）、g_engine：988 → 991（+3）、g_supervisor：962 → 965（+3）、g_throttle_err：602 → 604（+2）、g_proxy：16 → 16（±0）——差值 = 各套件挂载树对三处新增测试模块的收录面差异（挂载自动收编对账口径沿袭，纯增量无丢失信号）。
- UI 套件：21 套件 218P/0F/15S（上轮抽测 11 套件 151P；本轮全量实跑，S 集沿袭既有限 skip 项）。
- 产品行为面：修改 BT 任务文件勾选后，任务字节（total/大小/toast）与分块视图（detail 分块行 / pieces 窗口计数与网格）全部随选中集合重算且互相一致；取消勾选文件独占的 piece 退出计数与网格，勾回复位（已完成 piece 记账保留）。

### 待办与待批（未决项）
- **Task.chunk_done 死状态清理（移交⑦，建议 cleaner 轮）**：全仓零读者、多处写者，删除面 = Task 结构字段 + registry From 映射 + 引擎事件消费侧赋值 + ~15 处测试断言；不删则后续读者易误以为它驱动 BT 分块显示（实际已改读侧派生）。
- **13-http-turbo PTY runner 构建（移交①沿袭）**：20 场景可执行化，建议单独立会话首位执行。
- **qa/03 规程文字修订（移交⑥沿袭）**：QA-MT-03 绕过描述退役归 specifier 轮按需处理。
- 提醒沿袭：USTC 对压测 IP 有 abuse 限速，外网对表前必须 curl 对照复测环境基线。

### 移交建议
- 本轮为操作者直启 bug 修复轮（工作流主线已完结）。后续按需单独立轮：cleaner 轮（chunk_done 死状态清理 + 常规收敛）→ 13-http-turbo runner 构建轮（首位欠账）→ 规格文字收口轮。
- 回归确认复用四要素①命令清单（5 cargo 目标 + 21 套件逐项）。

---

## 附：交接四要素（SKILL 硬性要求）

### ①本地验证命令清单（按序）
```sh
cd project/ezr
export PATH="$HOME/.cargo/bin:$PATH"
export CARGO_INCREMENTAL=0
cargo clippy --all-targets                               # 零警告
cargo fmt --check                                        # 无 diff
cargo test --bin ezr                                     # 1236P/0F
cargo test --test hardening                              # 323P/0F
cargo test --test hardening_g_engine                     # 991P/0F
cargo test --test hardening_g_supervisor                 # 965P/0F
cargo test --test hardening_g_throttle_err               # 604P/0F
cargo test --test hardening_g_proxy                      # 16P/0F
bash scripts/arch_check.sh                               # 全部规则通过
# UI 套件（cwd = 仓库根，逐个前台；跑前确认 target/debug 下
# ezr / ezr-mktorrent / ezr-fixture / ezr-proxy 四二进制已构建）：
#   python3 project/qa/runners/suite_<name>.py            # 21 套件全绿
#   分批对策：QA_TP_ONLY（throttle-proxy：1 → 2,3,4 → 5,6,7 → 8,9,10）
# 产品级复验（cwd = 仓库根）：
#   python3 .work/tmp/probe/probe_mb.py                   # 分块 0/8→0/6→0/4 随勾选变化（.work/tmp 会话级，complete 后清除）
```

### ②会话运行时产物位置与复现方法
- PTY 探针脚本（.work/tmp/probe/probe_mb.py）：complete 后随 .work 清除；复现 = 四要素①尾段命令重跑，或按 notes/architecture.md 20261204b 节的判据重建（4 文件×512 KiB 种子、添加时勾 3、M 取消 1，断言 detail 分块行与 pieces 窗口计数）。
- pristine 基线：本轮产品树增量 = src/model/bt.rs + src/model/task.rs + src/bt/pieces.rs + src/app/bt_dialog.rs（测试）+ project/notes/{architecture.md, INDEX.md}（git diff 可见）。
- QA 依赖装机：pyte/wcwidth/libtorrent 2.1.3 经 aliyun pypi 镜像（`pip3 install -i https://mirrors.aliyun.com/pypi/simple/ pyte wcwidth libtorrent`）。

### ③feature 注释块与差分复用注意事项
- 本轮零 feature/QA 文档改动：21 个 feature 自带 acceptance-mutation-manifest 全部沿袭有效。
- mutator 每次运行会把新 manifest 写回 feature 文件——任何会话复跑后必须 `git checkout -- project/features/<name>.feature` 恢复（历轮账目保全纪律沿袭）。

### ④等价突变体清单及失效条件
- 历轮 13 项等价突变体清单沿袭有效（本轮产品面改动未触及该清单任何点位）。
- 本轮新增代码的变异面（covered_pieces_of 的 selected/size 门与跨界 last 计算、chunk_info 的 done∩covered 过滤、pieces 的二分映射与三集合落格优先级）归后续 hardender 轮按需扩清单；三处 TDD 测试即杀灭底座（跨界 piece 计入 / 未选中独占 piece 排除 / 勾回扩回三形态各有断言）。
