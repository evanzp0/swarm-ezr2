# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/cleaner（20261205 chunk_done 死状态清理与常规收敛轮）——已完成**
> 路径：specifier ✓ → coder ✓ → cleaner ✓ → architect ✓ → hardender ✓ → QA ✓ → coder（修改任务三 bug 修复轮）✓ → coder（BT 勾选分块视图修复轮）✓ → coder（HTTP 并发热调收敛轮）✓ → **cleaner（本轮，遗留⑦销项 + 批次收敛）** ✓
> 会话：six-pack-cleaner-20261205（上游交接 = handoff.md 历史总账 + 操作者 chat 指令；**全程前台串行**，操作者指令：不并发、不后台、不兼容旧版本）
> 环境：nightly 1.102.0（rust-toolchain.toml 钉定；本轮 rustup + llvm-tools-preview 经 TUNA 镜像装机）+ rsproxy sparse registry；工具链 PATH 注入 `export PATH="$HOME/.cargo/bin:$PATH"`、构建统一 `CARGO_INCREMENTAL=0`；度量四件本轮重建：cargo-llvm-cov 0.9.3（cargo install）+ cargo-mutants 27.1.0（预编译直链）+ PMD 7.29.0（`.tools/pmd-bin-7.29.0`）+ `project/qa/runners/crap_calc.py`（在位）
> 本轮产品面改动 = **Task.chunk_done 写-only 死状态删除**（字段 + 构造 + Evt::BtProgress 载体链 + 全部写入/断言点，17 文件）+ **两处保持行为单点化**（planner open_seg/pick_fattest、worker retire）；mission.md / features / qa 规程零改动
> 交接四要素①命令清单全部复跑通过；本轮验证矩阵 = clippy 0 + fmt 无 diff + bin 1238P/0F + 7 集成目标全绿 + arch_check 全过（明细见验证证据）

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器。需求权威 = `mission.md`（v1.68）+ `mission/phase-05.md`（v1.6）+ `mission/phase-01.md`；ezr 不做旧版本兼容沿袭（操作者重申）。
- 本轮任务（操作者指令）：执行 six-pack/cleaner，清理属于本角色的遗留与待办（= 遗留⑦ Task.chunk_done 死状态，历轮显式移交 cleaner）+ 常规收敛。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| （历轮至 HTTP 并发热调收敛轮 20261205） | 规格三层 + 产品端实现 + 变异加固 + 终验全量对账 + 三轮 bug 修复 | 已交付 | bin 1238P/0F + 21 UI 套件全绿 + clippy 0 + arch_check 全过（历轮 handoff 归档） |
| **cleaner chunk_done 收敛轮（本轮，20261205）** | 遗留⑦销项（chunk_done 死状态删除）+ 批次两处单点化（open_seg/pick_fattest/retire）+ 度量四账（覆盖率/CRAP/CPD/变异点）+ 经验沉淀 | 已交付 | bin **1238P**/0F + hardening 324 / g_appcore 997 / v115 1148 / g_engine 993 / g_supervisor 967 / g_throttle_err 606 / g_proxy 16 全 0F + clippy 0 + fmt 无 diff + arch_check 全过 + 焦点双测 17s 绿 |

### 遗留受限项（当前有效）
- **①13-http-turbo PTY runner 欠账（沿袭，移交首位）**：20 场景 runner 构建归下一会话首位（判据 qa/13 v1.3 全文 + features/13 v1.67）。
- **②CPD 存量 216 组（口径修正）**：交接沿袭「214 组（architect 轮口径）」与 A/B 双扫实测不符——本轮工作区与 git archive HEAD 双扫恒等 216 组（32 文件集恒等，唯一形状差 = BtProgress 双发送块克隆因死行删除同步缩小，属改进）；按实测 216 修正沿袭口径（移交⑧总账自洽纪律的 DRY 维度实例）。
- **③测试基建迁移不迁移 + lib target 改造**（architect 轮裁决沿袭）：待操作者裁决后单独立轮。
- **④engine↔bt 双向模块引用**（architect 轮登记）：不变。
- **⑤单流降级路径不感知代理热切**（修改任务三 bug 修复轮登记）：不变，实际影响面 ≈ 0。
- **⑥QA-MT-03 的「暂停→恢复」绕过手法已过时**（上上轮登记）：套件判据仍有效，规程文字修订归 specifier 轮按需处理。
- **⑦Task.chunk_done 写-only 死状态：已销项（本轮删除）**。
- **⑧上上轮 handoff 总账 218P 与分项和不符（沿袭登记）**：纪律沿袭有效——后续会话 handoff 总账数字必须能从分项明细复算自洽（20261204b 轮已按实测 257 修正）。
- **⑨supervise comp=9 / worker 退场区 CRAP 9.01（本轮登记）**：调度核心连贯单元、拆分引入 7 参链违反参数链纪律，cov=0.93（bin 套件口径）误差臂归集成套件；按「拆不动登记口径而非硬凑」条款登记，hardender 轮可按需复核。

### 实现定义值登记（累计覆盖为最新全量）
- D95–D107 沿袭有效（操作者否决窗口开放）。**本轮无新增 D 值**：chunk_done 死状态删除属行为不变清理（产品零读点），无实现选型分叉。

## 二、当前产出情况

### 本会话产物清单（20261205 cleaner chunk_done 收敛轮）
1. **遗留⑦销项（Task.chunk_done 写-only 死状态删除）**：裁决证据 = `rg` 全引用读写分类——产品代码零读点（全部读点为测试断言）、TaskSnapshot（serde 持久化）不含该字段（registry.json 零影响）、UI 分块显示走派生函数（http_chunk_state/http_chunk_done）与 BT 三集合视图（done_blocks/partial_blocks/active_blocks）；判据沿 App.windows 先例（notes/architecture.md）。删除面 = Task 字段 + Task::new_queued/TaskSnapshot 构造 + Evt::BtProgress 变体字段与发送端构造（bt/engine ×2）+ on_bt_progress 参数 + 全部写入点（tasks/restore/bt_dialog/engine/evt 等）+ 测试断言同步（17 文件，净 -70/+32 行）。
2. **清理批次两处保持行为单点化**：① planner `open_seg`/`pick_fattest` 模块单点——can_grow 与 assign 的开放段谓词（`worker.is_none() && unclaimed() > 0`）与最大段选择器由「镜像靠约定」升级为「镜像靠结构」，谓词漂移在编译期不可能；② worker `retire` 单点——link_dead 与梯耗尽两条退场臂的同构三步序（Retrying 标记 → drop_conn → 有同伴静默退场否则上抛）收敛为一个函数，refused-cap 臂不动（无 Retrying 标记属刻意差异）。
3. **度量四账（新沙箱度量四件重建后产出）**：
   - 覆盖率/CRAP（bin 套件口径，llvm-cov 分段管线）：行覆盖 43931/46323 = 94.8%，ACTIONABLE_COUNT=108（mouse.rs:178=77.09 锚恒等）；本批无新增 cov=0 纯函数，can_grow/retire/open_seg/pick_fattest 全部 ≤6；supervise 9.03/worker 退场区 9.01 登记为⑨。
   - DRY（PMD 7.29.0 cpd min-tokens 70）：216 组，与 HEAD 双扫恒等（遗留②口径修正）。
   - 变异点（cargo-mutants 27.1.0 --list 纯源解析）：本轮改动 15 文件 964 点；>100 四文件（download.rs 147 / bt_dialog.rs 145 / planner/mod.rs 138 / worker.rs 113）沿历轮判例登记移交 hardender `--file` 分块消费，cleaner 不强拆。
4. **经验沉淀**：notes/testing.md（CRAP ≥ comp 数学下界 / DRY 形状多重集判据 / 死状态按事件载体链一次清 / llvm-cov 分段管线）+ notes/architecture.md（镜像谓词结构化 / retire 单点化 / chunk_done 裁决）+ notes/environment.md（llvm-tools 须显式 --toolchain nightly / 本轮镜像实测 / 磁盘账）+ INDEX.md 同步。

### 验证证据
| 验证项 | 结果 | 命令（cwd = project/ezr，前台串行，CARGO_INCREMENTAL=0） |
|---|---|---|
| clippy --all-targets | 零警告 | `cargo clippy --all-targets` |
| rustfmt | 无 diff | `cargo fmt --check` |
| 产品 bin 全量单测 | **1238P / 0F**（测试数与上轮恒等：断言删除不产生测试增减） | `cargo test --bin ezr` |
| 集成目标全量（涉及面 7 目标） | **全绿 0F**：hardening 324 / g_appcore 997 / v115 1148 / g_engine 993 / g_supervisor 967 / g_throttle_err 606 / g_proxy 16 | `cargo test --test <目标>` 逐目标 |
| 架构边界 | 全部规则通过 | `bash scripts/arch_check.sh` |
| 引擎级 TDD 双测 | 2P（17s） | `cargo test --bin ezr -- regrow_converges can_grow_mirrors` |
| 覆盖率（bin 套件口径） | 94.8%（43931/46323） | `cargo llvm-cov --bin ezr` 分段管线 + `crap_calc.py` |
| DRY | 216 组 = HEAD 恒等 | `pmd cpd --dir src --language rust --minimum-tokens 70` |
| 变异点扫描 | 15 文件 964 点（>100 ×4 登记） | `cargo mutants --list --file <15 文件>` |

### 对账口径
- bin：1238 → **1238**（±0，删除断言不增减测试数）；hardening 324→324、g_engine 993→993、g_supervisor 967→967、g_throttle_err 606→606、g_proxy 16→16（±0 恒等）；g_appcore 997 / v115 1148 为本轮新增对账面（本轮改动触及两套件内容，历轮 handoff 未列）。
- 产品行为面：零行为变化——chunk_done 产品零读点、单点化为纯结构重构，全部验证矩阵恒等通过对账。

### 待办与待批（未决项）
- **13-http-turbo PTY runner 构建（移交①沿袭）**：20 场景可执行化，建议单独立会话首位执行。
- **qa/03 规程文字修订（移交⑥沿袭）**：归 specifier 轮按需处理。
- **变异点 >100 四文件（本轮登记移交）**：hardender 轮按 `--file` 分块消费（沿历轮判例，cleaner 不强拆）。
- **⑨CRAP 登记项**：supervise/worker 退场区 comp=9 双点，hardender 轮按需复核。
- 提醒沿袭：USTC 对压测 IP 有 abuse 限速，外网对表前必须 curl 对照复测环境基线。

### 移交建议
- 本轮为 cleaner 收敛轮（遗留⑦已销项）。后续按需单独立轮：13-http-turbo runner 构建轮（首位欠账）→ 规格文字收口轮。
- 回归确认复用四要素①命令清单（cargo 8 目标 + arch_check；UI 套件 21 件沿历轮清单）。
- chunk_done 删除后如下游角色再遇「分块计数」相关语义，权威入口 = `Task::chunk_info()`（派生函数）与 BT 三集合视图，不再存在原始计数字段。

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
cargo test --test hardening_g_appcore                    # 997P/0F
cargo test --test hardening_v115                         # 1148P/0F
cargo test --test hardening_g_engine                     # 993P/0F
cargo test --test hardening_g_supervisor                 # 967P/0F
cargo test --test hardening_g_throttle_err               # 606P/0F
cargo test --test hardening_g_proxy                      # 16P/0F
bash scripts/arch_check.sh                               # 全部规则通过
# 引擎级双测：
#   cargo test --bin ezr -- regrow_converges can_grow_mirrors   # 2P 全过
# UI 套件（cleaner 角色不跑；沿历轮 handoff 清单：21 套件全绿，
#   cwd = 仓库根，python3 project/qa/runners/suite_<name>.py，
#   跑前 cargo build 四二进制 + aliyun pypi 装 pyte/wcwidth/libtorrent，
#   QA_TP_ONLY 分批对策沿历轮）
```

### ②会话运行时产物位置与复现方法
- 度量产物：`.work/tmp/`（lcov-bin.info / crap-bin.txt / cpd-src.txt / cpd-base.txt / mutants-list.txt / 各验证日志）——会话级，complete 清理；复现按四要素①与上表命令。
- pristine 基线：本轮产品树增量 = 17 文件（git diff 可见）：src/model/{task.rs,mod.rs,registry.rs} + src/app/{tasks.rs,restore.rs,bt_dialog.rs,mod.rs} + src/app/engine/{bt.rs,evt.rs,mod.rs} + src/engine/mod.rs + src/bt/engine/mod.rs + src/engine/supervisor/download/worker.rs + src/engine/planner/mod.rs + src/property_tests.rs + tests/{hardening_v115.rs,hardening_g_appcore.rs} + project/notes/*。
- 工具装机（新沙箱复现）：nightly 1.102.0 经 TUNA（`RUSTUP_DIST_SERVER=https://mirrors.tuna.tsinghua.edu.cn/rustup` + `RUSTUP_UPDATE_ROOT=…/rustup`；llvm-tools-preview 须 `--toolchain nightly` 显式指定）+ rsproxy sparse registry + `cargo install cargo-llvm-cov --locked`（1m15s）+ cargo-mutants 27.1.0 预编译直链（GitHub 直连本轮 1.3MB/s 可用，~/.local/bin，cargo 子命令形态调用）+ PMD 7.29.0 zip 直链（1.94MB/s）解包 `.tools/pmd-bin-7.29.0`。

### ③feature 注释块与差分复用注意事项
- 本轮零 feature/QA 文档改动：21 个 feature 自带 acceptance-mutation-manifest 全部沿袭有效。
- mutator 每次运行会把新 manifest 写回 feature 文件——任何会话复跑后必须 `git checkout -- project/features/<name>.feature` 恢复（历轮账目保全纪律沿袭）。

### ④等价突变体清单及失效条件
- 历轮 13 项等价突变体清单沿袭有效（本轮产品面改动未触及任何点位语义；retire/open_seg/pick_fattest 提取与 chunk_done 删除使行号漂移，复活体排查以 `cargo mutants --list` 复扫对账为准）。
- 本轮删除代码的变异面收窄：chunk_done 全部写入点与 Evt 载体字段退出被测面，历轮若涉 chunk_done 相关突变位点随字段一并失效（--list 复扫为权威）。
