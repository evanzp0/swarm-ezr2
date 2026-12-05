# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/architect（20261205 测试基建迁移施工轮）——已完成**
> 路径：specifier ✓ → coder ✓ → cleaner ✓ → architect ✓ → hardender ✓ → QA ✓ → coder（修改任务三 bug 修复轮）✓ → coder（BT 勾选分块视图修复轮）✓ → coder（HTTP 并发热调收敛轮）✓ → cleaner（chunk_done 收敛轮）✓ → architect（遗留清理轮）✓ → **architect（本轮，遗留③施工落地：测试基建迁移）** ✓
> 会话：six-pack-architect-20261205-102900（上游交接 = handoff.md 历史总账 + 操作者 chat 指令「执行 six-pack/architect，清理本角色遗留与代办；测试基建迁移施工轮，选代码架构最合理的方案」；**全程前台串行**，操作者指令：不并发、不后台、ezr 不做旧版本兼容）
> 环境：nightly 1.102.0-nightly（rust-toolchain.toml 钉定；stable+nightly 经 rsproxy 前台装齐，本轮 rsproxy dist 23MB/s 最快）+ rsproxy sparse registry；工具链 PATH 注入 `export PATH="$HOME/.cargo/bin:$PATH"`、构建统一 `CARGO_INCREMENTAL=0` + `CARGO_PROFILE_DEV_DEBUG=0` + `CARGO_PROFILE_TEST_DEBUG=0`；PMD 7.29.0 重装 `.tools/pmd-bin-7.29.0`（ghfast 直链截断经 curl -C - 续传补齐）
> 本轮产品面改动 = **零行为变化**（产品源代码逻辑零改动；main.rs +1 行 cfg(test) 声明、17 个产文件尾部新增 cfg(test) 测试模块、main.rs crate 根新增 tests.rs 测试树；全部为测试代码搬移与测试夹具单源化）
> 本轮任务 = 遗留③「测试基建迁移 + lib target」施工落地（上轮裁决建议方向 = 内联搬移，本轮以实测数据确认并执行；lib target 不立）

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器。需求权威 = `mission.md`（v1.68）+ `mission/phase-05.md`（v1.6）+ `mission/phase-01.md`；ezr 不做旧版本兼容沿袭（操作者重申）。
- 本轮任务（操作者指令）：执行 six-pack/architect 并清理本角色遗留与待办——遗留③测试基建迁移施工轮（方向自选最合理架构方案）。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| （历轮至 architect 遗留清理轮 20261205） | 规格三层 + 产品端实现 + 变异加固 + 终验对账 + 四轮 bug 修复 + 死状态清理 + b64 单源化 + ③④裁决 | 已交付 | bin 1240P/0F + 7 集成目标全绿 + clippy 0 + arch_check 20 规则（历轮 handoff 归档） |
| **architect 测试基建迁移施工轮（本轮，20261205）** | 内联搬移落地（196 fn 迁入 + 镜像/守卫退役 + 集成目标 13→3 + 测试夹具单源化）+ 四阶段复核 + 经验沉淀 | 已交付 | bin **1436P**/0F + g_live 1021P + g_main 2P + g_proxy 1P + proxy bin 15P + 属性独立命令 89P + clippy 0 + fmt 无 diff + arch_check 20 规则全过 + CPD 244（产品侧 214 = 基线恒等） |

### 遗留受限项（当前有效）
- **①13-http-turbo PTY runner 欠账（沿袭，移交首位）**：20 场景 runner 构建归下一会话首位（判据 qa/13 v1.3 全文 + features/13 v1.67）。
- **②CPD 存量口径更新（本轮重立）**：总数 244 = **产品侧 214（≤ 基线 215 恒等，其中 −1 为 allow 头 11 拷贝组退役）** + **测试 fixture 侧 30 组**（tests/ 5900 行迁入 src 扫描域后按域变更如实入账；构成与移交建议见「待办与待批」）。原②（215 组口径）作废。
- **③测试基建迁移**：**本轮销项**（施工完成，验证全绿；残留的深度 fixture 收敛移交项见下）。
- **④单流降级路径不感知代理热切（沿袭）**：不变，实际影响面 ≈ 0。
- **⑤QA-MT-03 的「暂停→恢复」绕过手法已过时（沿袭）**：套件判据仍有效，规程文字修订归 specifier 轮按需处理。
- **⑥handoff 总账自洽纪律（沿袭有效）**：后续会话 handoff 总账数字必须能从分项明细复算自洽。
- **⑦supervise comp=9 / worker 退场区 CRAP 9.01（沿袭）**：调度核心连贯单元、拆分引入 7 参链违反参数链纪律，cov=0.93（bin 套件口径）误差臂归集成套件；hardender 轮可按需复核。
- **⑧测试 fixture 克隆 30 组（本轮新增登记，非缺陷）**：全为 src/tests/ 内测试夹具形态相似（场景 stub 响应簇 13 组、eb↔app/engine/mod.rs Range-mock 家族 8 组、v115 内部 3 组、其余 6 组散布），产品代码克隆零新增。处置见「待办与待批」。

### 实现定义值登记（累计覆盖为最新全量）
- D95–D107 沿袭有效（操作者否决窗口开放）。**本轮无新增 D 值**：测试基建迁移属测试代码搬移 + 夹具单源化，无实现选型分叉、无行为语义变更。

## 二、当前产出情况

### 本会话产物清单（20261205 architect 测试基建迁移施工轮）
1. **方向裁决（三案实测对照，裁决书存档 .work/tmp/裁决.md，会话级）**：
   - 实测推翻「~8000 集成测试入 src」的巨面预估：13 集成目标自有测试仅 ~198 fn，套件报告计数（g_appcore 997/v115 1148 等）的其余部分全部是挂载收编的产品 cfg(test) 单测**重复执行**——12 份产品树重编译（~67.8k 行 ×12）+ ~6600 次重复执行是纯浪费。
   - **裁决 = 内联搬移**：bin 单测上下文可见性 ≥ 挂载上下文（pub(crate)「crate」= 测试 crate 是挂载深度可见性的真实机制；main.rs 模块声明与挂载同名同构）；lib target 否决（pub 扩面违规则 9/15）；维持 #[path] 否决（12 份重编 + 6600 次重复执行无收益）。
2. **内联搬移落地（净 diff −7204/+962 行）**：
   - **hardening 套件 49 fn 入产文件测试位**：planner_hard 9→engine/planner/tests.rs、namegen 10→model/namegen.rs、speed_window+evict 6→model/speed.rs、timefmt 6→model/timefmt.rs（新建测试模块）、config_fallback 4→model/config.rs、engine_rate 6→engine/throttle.rs+limiter.rs、checksum 2→model/checksum.rs、chunk_plan 3→model/chunk/plan.rs、bt_vocab 3→model/bt.rs+persist.rs（新建测试模块）。
   - **gen 镜像背门退役**：5 份剥头副本（chart/btn/detail/clipboard/update_conn_stats）+ 2 个守卫测试删除；6 个镜像上下文测试 1:1 迁入对应产文件 cfg(test) 模块（chart_columns_golden_vectors/draw_chart_isolated_goldens→ui/chart.rs、clip_right_edge→ui/btn.rs（新建测试模块）、osc52_b64→app/clipboard.rs、update_conn_stats_pure_targets→app/engine/mod.rs conn_stats_tests、hot_rect_boundary（含冻结 hot helper）→tests/ui_backfill.rs）。`tests/gen/` 目录消失。
   - **跨层套件 147 fn 入 src/tests/ 十模块**（路径机械改写 use X::→use crate::X::）：v115 27、g_appcore 30、g_engine 24、g_v147 15、mutation 13、ui_backfill 24、engine_backfill 2、g_slots 3、g_throttle_err 3、g_supervisor 1。
   - **活进程面单目标化**：g_appcore/g_engine 的 4 个 fixture 服务器测试（白盒 App + CARGO_BIN_EXE_ezr-fixture 不可内联）合并为 **tests/hardening_g_live.rs**（1 份产品树编译替代原 2 份）；g_main（真黑盒 CLI）原样保留；g_proxy 死挂载（#[path] mod sut 零引用）删除。
   - **集成目标 13 → 3**（g_live/g_main/g_proxy）；全量测试二进制 13+1 → 4+1。
3. **测试夹具单源化（CPD 对账驱动）**：
   - 新建 **src/tests/support.rs** 共享原语：read_request_head/drain_request_head（请求头读取两形态）、stub_trickle/stub_always_500（stub_per_conn 单点）、stub_serve（顺序 accept 骨架）、pump、add_task_and_wait。
   - g_v147 全部 12 个场景 stub 改写为 stub_serve 闭包形态；v115 新增 add_cli/add_and_wait 双 helper（10 站收敛）；appcore retry_verify_fixture（2 站）；g_engine legacy_sidecar_v1（2 站）；mutation uniq_dir→testenv::uniq_tmp_dir；pump 三拷贝→support 单源。
   - allow 头 11 拷贝组退役（crate 级姿态单源 main.rs 沿袭；新 src/tests 树依赖 crate 级 allow + 死代码/未用导入逐个实体清理）。
4. **四阶段架构复核（三段式，全绿）**：UI/核心分离（迁移后 ui 零 IO 导入、机制层零渲染导入不变）、依赖规则（分层箭头不变、新 src/tests/ 不在规则扫描域、入产文件测试位导入面逐条核对规则 12/16 扫描域）、信息隐藏（pub 面零扩张——迁移全程未新增任何 pub 项、规则 9/15 不动）、局部代码质量（单源规则 4/6/10/18/19/20 全绿；CPD 产品侧 214 = 基线恒等）。
5. **镜像损坏假象证伪（过程事件，非产物）**：GitHub 仓库 `#[must_use]` 疑似 211 处损坏经证伪——IM 输出管道吞 `[m`/`[h` 字面序列的显示假象（printf 对照实测）；git 零改动 + cargo 全绿 + od 字节复核三重证据。教训入 notes/environment.md。
6. **经验沉淀**：notes/architecture.md（内联搬移可见性判据/CARGO_BIN_EXE 残留面/gen 镜像背门本质/CPD 域变更对账/支撑层两形态）+ notes/testing.md（参数语义守恒 file_len≠downloaded/顶层项切分坑族/写路径纪律/等待循环语义保真）+ notes/environment.md（输出管道吞序列判别法/镜像漂移复测/ghfast 续传/PMD csv 列结构）+ INDEX.md 同步。

### 验证证据
| 验证项 | 结果 | 命令（cwd = project/ezr，前台串行，CARGO_INCREMENTAL=0 + DEV/TEST_DEBUG=0） |
|---|---|---|
| 产品 bin 全量单测 | **1436P / 0F**（1240 基线 + 196 迁入） | `cargo test --bin ezr` |
| 属性测试独立命令 | **89P / 0F**（独立计数不对账） | `cargo test --bin ezr -- property_tests` |
| hardening_g_live（活进程 4 fn + 收编） | **1021P / 0F** | `cargo test --test hardening_g_live` |
| hardening_g_main（真黑盒） | **2P / 0F** | `cargo test --test hardening_g_main` |
| hardening_g_proxy（黑盒，死挂载退役） | **1P / 0F**（原 16 = 1 自有 + 15 收编重复执行，后者退役） | `cargo test --test hardening_g_proxy` |
| ezr-proxy bin 自身测试 | 15P / 0F | `cargo test --bin ezr-proxy` |
| clippy --all-targets | 零警告 | `cargo clippy --all-targets` |
| rustfmt | 无 diff | `cargo fmt --check` |
| 架构边界 | 20 规则全过 | `bash scripts/arch_check.sh` |
| DRY | **244 组 = 产品侧 214（基线恒等）+ 测试侧 30（域变更入账）** | `.tools/pmd-bin-7.29.0/bin/pmd cpd --dir src --language rust --minimum-tokens 70` |
| 引擎级 TDD 双测 | 2P | `cargo test --bin ezr -- regrow_converges can_grow_mirrors` |

### 对账口径
- bin：1240 → **1436**（+196 = hardening 49 + 镜像位 5 + 跨层 142；逐模块可由 `cargo test --bin ezr -- --list` 按前缀复核：tests:: 十模块 142 + 产文件测试位 54）。
- 集成目标：13 → **3**（g_live 1021 = 4 自有 + 1017 收编；g_main 2；g_proxy 1）。原 12 挂载套件的收编重复执行（~6600 次/轮）全部退役——**全量测试执行次数 ~8060 → ~1565**。
- 属性独立命令 89P 不变（对账隔离纪律沿袭）；proxy bin 15P 不变。
- CPD：215 → **244**（产品侧 214 = 基线 215 − allow 头组，**产品代码克隆零新增**；测试侧 30 = 域变更如实入账，构成见待办⑧）。
- 产品行为面：**零行为变化**——产品源代码逻辑零改动（git diff 产品区仅 cfg(test) 测试模块新增），四要素①全矩阵恒等通过。

### 待办与待批（未决项）
- **⑧测试 fixture 克隆 30 组（非缺陷，深收敛移交）**：构成 = g_v147 场景 stub 响应形态簇 13 组（trickle/burst/cut 变体，13 行级骨架相似）+ eb↔app/engine/mod.rs Range-mock 家族 8 组（两套件各自实现 Range 感知 mock）+ v115 内部 3 组 + 其余 6 组散布（mutation↔bt_dialog torrent 夹具、support↔v115 ghost、appcore↔mod.rs dialog 夹具等）。**移交建议**：归后续 cleaner/hardender 轮按需单独立轮——canonical Range-mock 合并与 stub 响应参数化应在变异测试工具在场的会话中做（夹具收敛须复核突变体杀伤面不缩水）；本轮已消 39 组（289→245 过程值，含 allow 头组与跨套件 verbatim helper 全部单源化）。
- **13-http-turbo PTY runner 构建（①沿袭）**：20 场景可执行化，建议单独立会话首位执行。
- **qa/03 规程文字修订（⑤沿袭）**：归 specifier 轮按需处理。
- **⑦CRAP 登记项**：supervise/worker 退场区 comp=9 双点，hardender 轮按需复核。
- 提醒沿袭：USTC 对压测 IP 有 abuse 限速，外网对表前必须 curl 对照复测环境基线。

### 移交建议
- 本轮为 architect 施工轮（③销项 + ⑧登记）。后续按需单独立轮：13-http-turbo runner 构建轮（①首位欠账）→ 测试 fixture 深收敛轮（⑧，建议与变异复核同会话）→ 规格文字收口轮。
- 回归确认复用四要素①命令清单（bin 全量 + 属性独立命令 + 3 集成目标 + proxy bin + arch_check + CPD；**原 7 标准集成目标 + ui_backfill 命令面退役**；UI 套件 21 件沿历轮清单不变——它们跑构建产物，与测试基建无关）。
- 测试支撑层入口 = `crate::tests::support`（stub 原语/pump/add_task_and_wait）；新增跨套件测试 helper 一律入 support.rs，勿在套件模块内再造（CPD 护栏会响亮失败）。
- gen 剥头副本纪律废止：改产文件后不再需要同步 tests/gen/ 副本（目录已退役）；产文件测试直接写在文件尾部 cfg(test) 模块。

---

## 附：交接四要素（SKILL 硬性要求）

### ①本地验证命令清单（按序）
```sh
cd project/ezr
export PATH="$HOME/.cargo/bin:$PATH"
export CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
cargo clippy --all-targets                               # 零警告
cargo fmt --check                                        # 无 diff
cargo test --bin ezr                                     # 1436P/0F
cargo test --bin ezr -- property_tests                   # 89P/0F（属性独立计数）
cargo test --bin ezr -- regrow_converges can_grow_mirrors  # 引擎级双测 2P
cargo test --bin ezr-proxy                               # 15P/0F
cargo test --test hardening_g_live                       # 1021P/0F（活进程 4 fn + 收编）
cargo test --test hardening_g_main                       # 2P/0F（真黑盒 CLI）
cargo test --test hardening_g_proxy                      # 1P/0F（黑盒 proxy serve）
bash scripts/arch_check.sh                               # 20 规则全过
/home/z/swarm-ezr2/.tools/pmd-bin-7.29.0/bin/pmd cpd --dir src --language rust --minimum-tokens 70
                                                         # 244 组 = 产品侧 214 + 测试侧 30（EXIT=4 属正常）
# UI 套件（architect 角色不跑；沿历轮 handoff 清单：21 套件全绿，
#   cwd = 仓库根，python3 project/qa/runners/suite_<name>.py，
#   跑前 cargo build 四二进制 + aliyun pypi 装 pyte/wcwidth/libtorrent，
#   QA_TP_ONLY 分批对策沿历轮）
```

### ②会话运行时产物位置与复现方法
- 度量产物：`.work/tmp/`（裁决.md、cpd-after/cpd-r2/cpd-r3/cpd-final/final2.csv、hot_block.txt）——会话级，complete 清理；复现按四要素①与验证证据表命令。
- pristine 基线：本轮增量 = git diff 可见（33 文件，net −7204/+962 行）：产品区改动 = src/main.rs（+cfg(test) mod tests 声明）+ 17 个产文件尾部 cfg(test) 测试模块 + src/tests.rs/src/tests/（新测试树 11 文件）+ tests/hardening_g_live.rs（新）；删除 = tests/ 9 套件文件 + tests/gen/ 5 副本 + tests/common/fixture.rs 保留（g_live 用）。
- 工具装机（新沙箱复现）：rustup stable+nightly 1.102.0 经 rsproxy（RUSTUP_DIST_SERVER=https://rsproxy.cn + RUSTUP_UPDATE_ROOT=https://rsproxy.cn/rustup，本轮 dist 23MB/s 最快）+ rsproxy sparse registry（~/.cargo/config.toml）+ PMD 7.29.0 ghfast.top 直链 curl -C - 续传（134MB，zipfile.testzip 验整）解包 `.tools/pmd-bin-7.29.0`。

### ③feature 注释块与差分复用注意事项
- 本轮零 feature/QA 文档改动：21 个 feature 自带 acceptance-mutation-manifest 全部沿袭有效。
- mutator 每次运行会把新 manifest 写回 feature 文件——任何会话复跑后必须 `git checkout -- project/features/<name>.feature` 恢复（历轮账目保全纪律沿袭）。
- 变异测试注意：bin 计数 1436 后，历轮以套件计数为参照的变异对账口径（如「六套件各 ±N」）整体退役——**变异加固轮的对账权威 = `cargo test --bin ezr` 单命令计数 + 3 集成目标计数**。

### ④等价突变体清单及失效条件
- 历轮 13 项等价突变体清单沿袭有效（本轮产品面零逻辑改动，未触及任何点位语义）。
- 迁移使原 tests/ 挂载面的变异暴露面统一到 bin 套件——原先依赖「套件重跑」的观察口径不再需要；hardender 轮复核等价突变体时直接以 bin 套件为准。
