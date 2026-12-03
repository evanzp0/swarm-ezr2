# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/hardender（20261203 变异加固轮）——已完成**
> 路径：specifier ✓ → coder ✓ → cleaner ✓ → architect ✓ → **hardender（本轮）** ✓ → QA
> 会话：six-pack-hardender-20261203（上游交接 = architect 架构收敛轮 handoff；**全程前台串行**，操作者指令：不并发、不后台）
> 环境（新沙箱全量重建）：rustup 阿里云直链装 stable 1.96.0 + TUNA 装 nightly 1.102.0（minimal+rustfmt+clippy+llvm-tools-preview，与上游交接环境对齐；阿里云 nightly 快照滞后缺稳定 API → E0658）+ lld 符号链接桥（~/.local/bin/ld.lld → rust-lld）+ ~/.cargo/config.toml（rsproxy sparse + fuse-ld=lld）+ cargo-mutants 27.1.0 / cargo-llvm-cov 0.9.2（ghfast.top 预编译直链 → ~/.cargo/bin）+ cargo-nextest 0.9.152 + PMD 7.29.0（.tools/pmd-bin-7.29.0，Java 21）+ Babashka 1.13.230（.tools/bb）+ APS 仓 .tools/Acceptance-Pipeline-Specification（HEAD accaa33 与等价过滤器 patch 基线 blob 一致，patch 已 apply）+ pyte 未装（未运行 QA runner）
> 受限项：①**软 Gherkin 变异的重执行层缺失（沿袭）**——IR 执行层（QA verdict 层）本沙箱不可用，漂移场景的 348 个突变体以占位 worker 如实报 infrastructure_error（详见当前节），重建归 QA 轮；②dns.rs:215:18 存活突变体**测试可见性受限**（模块私有 fn，集成测试不可达，非等价）——精确杀灭配方见遗留③；③**变异覆盖为清单制差分口径**：本轮 498 点（planner 129 + limiter/throttle/dns 151 + chunk/retry/speed/timefmt 213 + sizefmt 5），全仓 7033 点中其余区域（UI 层、bt 引擎、多 bin）未入本轮清单，沿袭历轮账目；④nightly 工具链漂移机械修正 3 处（见当前节）；⑤本轮 mission.md 零改动、qa/runners 零改动、ezr-demo 零改动（hardender 只读）

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器。需求权威 = `mission.md`（v1.68）+ `mission/phase-05.md`（v1.6）+ `mission/phase-01.md`；ezr 不做旧版本兼容沿袭。
- ezr-demo：仓库内独立子项目，v1.68 已在前轮交付，本轮零改动。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| （历轮至 architect 架构收敛轮 20261202） | 规格三层 + 产品端实现 + download.rs 分模块 + planner 属性测试 +3 | 已交付 | bin 1228P/0F + 13 集成全绿 + clippy 零警告 + CPD 214 组 + 变异点 7042（历轮 handoff 归档） |
| **hardender 变异加固轮（本轮，20261203）** | 变异加固 498 点（零非等价存活，除 1 项可见性受限）+ 加固测试 3 文件 18 测 + 软 Gherkin 差分复用账目 + CRAP/DRY 复测 + 基线恢复 | 已交付 | bin **1228P**/0F + **hardening 322P**（262→322）+ 其余 12 套件逐项精确 + clippy 0 + fmt 无 diff + CPD src 214 组精确 + arch_check 全过 + pristine cmp src 零改动 |

### 遗留受限项（当前有效）
- **①QA runner APS verdict 层未重建（沿袭）**：本轮以 APS 差分复用机制合法沿用 175 个未漂移场景的 806 个 killed 账目（soft 级，manifest 校验通过），漂移场景重执行因无 IR 执行层受阻。重建归 QA 轮。
- **②CPD 存量 214 组**（architect 轮口径沿袭）：peerwire 29 组等登记项不变，本轮零增量。
- **③dns.rs:215:18 `ips.len() < 2` → `>` 存活突变体（可见性受限，非等价）**：reachable_first 为模块私有 fn，`#[path]` 挂载的集成测试不可达。行为差异 = len≥3 时竞速重排/胜者记忆被短路。杀灭配方：在 src/engine/dns.rs 的 cfg(test) 模块内补 3 候选地址（2 个不可达 + 1 个 listener）断言胜者重排至首位，或经 architect 裁决暴露测试缝——**归后续架构/QA 轮裁决，本轮不放宽产品可见性**。
- **④qa/05 文档 ④ 臂注记漂移**（沿袭）：修订归 specifier/QA 轮复核（非阻塞）。
- **⑤verify_ezr.py S 段漂移**（沿袭）：重建归 QA 轮。
- **⑥测试基建迁移不迁移 + ⑦lib target 改造**（architect 轮裁决沿袭）：维持现状，⑦待操作者裁决后单独立轮。
- **⑧engine↔bt 双向模块引用**（architect 轮登记）：不变。

### 实现定义值登记（累计覆盖为最新全量）
- D95–D107 沿袭有效（操作者否决窗口开放）；历轮登记沿袭有效。**本轮无新增 D 值**（加固测试为测试面增量，无实现选型变更）。

## 二、当前产出情况

### 本会话产物清单（20261203 hardender 变异加固轮）
1. **加固测试三文件（product 树仅允许的增量，均在 tests/hardening/）**：
   - `tests/hardening/planner_hard.rs`（9 测）：worker 计数精确序、after 匹配优先、完成段拒绝分配、half==min_split 分裂、零长 claim 不置 receiving、claim 位置守卫、absorb_next 假态、ramp/initial_connections 锚点——杀灭 planner 轮 10 个存活突变体。
   - `tests/hardening/engine_rate_hard.rs`（6 测）：throttle burst 级 acquire 完成性（timeout 包装杀 while 条件/减法方向突变体）、limiter 桶上限 rate×BURST（paused-time advance 越界 + Pending 探针）、refund 三个语义面（unlimited 时代不透支、era 重置后退款回桶、unlimited 时跳过）——杀灭 R3 轮 10 个存活突变体。
   - `tests/hardening/chunk_plan_hard.rs`（3 测）：fmt_block_size 零值/边界形态（杀 const 算术与 `&&→||` 突变体）、http_chunk_done 空隙不合拢、http_chunk_state 全领段不置在传——杀灭 R4 轮 6 个存活突变体。
   - `tests/hardening.rs` 挂载三行（硬编码路径沿既有模式）。
2. **基线恢复（nightly 工具链漂移）**：`src/app/dialogs.rs` fmt_speed_limit 三处 `v % N == 0` → `v.is_multiple_of(N)`（nightly 1.102.0 新 lint manual_is_multiple_of 机械修正，属基线恢复不计行为改动面）。
3. **软 Gherkin 变异差分复用账目**：APS mutator --level soft + 等价过滤器（qa/equivalence-filter.json）+ 占位 worker（零执行预期）跑 22 feature——**175 场景复用通过（806 突变体 killed 账目合法沿用历轮 manifest）**、漂移场景 348 突变体报 error（受限项①）、survived 0；feature 文件经 git 恢复保持 20261125 manifest 原状（未降级）。
4. **经验沉淀**：notes/environment.md（镜像分层选型定版、lld 桥硬前提、磁盘三阶段不相容、cargo-mutants missed 空转与账目并集口径、nextest 多滤选桥接、PMD 文本格式、llvm-cov CRAP 归属模板）+ notes/testing.md（planner/chunk 语义快照、paused-time 确定性断言模板、timeout 杀灭模板、可见性受限存活体处置边界）+ INDEX 同步；跨项目条目并入 packs/_common/notes/mutation-hardening.md §8。

### 验证证据
| 验证项 | 结果 | 命令（cwd = project/ezr，前台串行，DEBUG=0） |
|---|---|---|
| clippy --all-targets | 零警告 | `cargo clippy --all-targets` |
| rustfmt | 无 diff | `cargo fmt --check` |
| 产品 bin 全量单测 | **1228P / 0F** | `cargo test --bin ezr` |
| **hardening（含新增加固测试）** | **322P / 0F**（262 + 新增 18 + 挂载收编 cfg(test) 42） | `cargo test --test hardening` |
| 其余 12 集成/hardening 目标 | **全绿 0F，计数与基线逐项精确一致**：g_appcore 987 / g_slots 250 / g_throttle_err 597 / g_proxy 16 / g_main 2 / v115 1138 / g_v147 971 / g_engine 983 / g_supervisor 957 / engine_backfill 1115 / ui_backfill 1146 / mutation 1124 | `cargo test --test <目标>` 逐目标 |
| 语言变异（清单制差分，nextest 滤选口径） | **498 点 = 456 caught + 26 事后杀灭 + 12 等价 + 3 unviable（E0277 活体实证）+ 1 可见性受限**；非等价存活率 = 0（除可见性受限①项如实登记） | 见「交接四要素①」命令清单 |
| 软 Gherkin 变异（--level soft） | 22 feature：175 场景复用（806 killed 沿用）/ 348 error（受限①）/ survived 0 | 见「交接四要素①」 |
| CRAP（受限近似口径） | **CRAP>30 热点 0**；行覆盖 94.0%（bin 口径） | `cargo llvm-cov --lcov --bin ezr --output-path <lcov>` + comp²(1−cov)³+comp |
| DRY（PMD CPD） | src **214 组 / 21382 token**（与基线精确一致）；tests/hardening 0 克隆 | `.tools/pmd-bin-7.29.0/bin/pmd cpd -d src --language rust --minimum-tokens 70` |
| 变异点扫描 | 全仓 **7033 点**（与基线一致；handoff 上游记 7042 为旧 nightly 计数） | `cargo mutants --list` |
| 自动化架构检查 | **18 规则全通过** | `bash scripts/arch_check.sh` |
| pristine 零改动证明 | src/ 逐文件 diff **零差异**；tests/ 仅新增 3 加固文件 + hardening.rs 挂载行；Cargo.toml 零改动 | `diff -r .work/tmp/pristine/src project/ezr/src` 等（pristine 会话临时件，复现法见四要素②） |

### 对账口径
- bin：1228 → **1228**（+18 加固测试全部落 hardening 套件，bin 零增量；dialogs.rs 机械修正无计数影响）。
- hardening：262 → **322**（+60 = 新增 18 + 挂载收编 42：planner cfg(test) 23 + limiter 7 + throttle 6 + chunk 6，挂载自动收编沿既有对账口径）。
- 变异点 7033 vs 上游 7042：nightly 1.102.0（上游口径）实测 7033，−9 点为工具计数口径漂移（0.13%），以实测为准。
- CPD：214 → 214（加固测试不在 src 扫描域；tests/hardening 独立扫描 0 克隆）。
- 软 Gherkin：复用守恒 = 806 killed（manifest 逐场景 Survived=0/Errors=0 校验通过方才复用，工具语义）；error 348 = 漂移场景重执行受阻，非产品回归信号。

### 待办与待批（未决项）
- **dns.rs:215 可见性受限存活体处置**（遗留③）：cfg(test) 补测 vs 暴露测试缝，需架构轮裁决。
- **软 Gherkin 重执行债**（受限①）：348 突变体分布 = 01-config-template 152 / 13-http-turbo 62 / 01-persistence-config 66 / 05-ui-pieces 22 / 01-resume-sidecar 18 / 01-add-task 10 / 12-reload-config 10 / 09-bt-engine 3 / 01-retry-backoff 2 / 04-ui-conns 2 / 01-download-engine 1 / 01-persistence-config 其余归并见报告；重建 IR 执行层归 QA 轮。
- **变异覆盖扩面**：全仓 7033 点已覆盖 498（清单制），UI 层/bt 引擎/多 bin 区域待后续 hardender 轮按需扩清单。
- 提醒沿袭：USTC 对压测 IP 有 abuse 限速，外网对表前必须 curl 对照复测环境基线（本轮未做外网压测）。

### 移交建议
- 按链顺：`six-pack/QA`（终验：9 套件全量 + APS verdict 层重建 + qa/05 文档 ④ 注记修订复核 + verify_ezr.py S 段重建）。hardender 轮改动 = 加固测试 + 3 处机械 lint 修正，QA 可直接按既有 runner 验收；回归确认复用上表 14 套件命令。
- 可选支线：变异扩面轮（UI 层/bt 引擎清单）→ 或 QA 重建 IR 执行层后补跑 348 漂移突变体重执行。

---

## 附：交接四要素（SKILL 硬性要求）

### ①本地验证命令清单（按序）
```sh
cd project/ezr
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH"   # lld 桥 + cargo 工具
export CARGO_PROFILE_DEV_DEBUG=0
cargo clippy --all-targets                               # 零警告
cargo fmt --check                                        # 无 diff
cargo test --bin ezr                                     # 1228P/0F
cargo test --test hardening                              # 322P/0F（含加固套件入口）
cargo test --test hardening_g_appcore                    # 987P（余 11 套件同名逐项）
bash scripts/arch_check.sh                               # 18 规则
cargo mutants --list | wc -l                             # 7033
cargo llvm-cov --lcov --bin ezr --output-path /tmp/lcov.info   # CRAP 输入
.tools 外部路径: /home/z/swarm-ezr2/.tools/pmd-bin-7.29.0/bin/pmd cpd -d src --language rust --minimum-tokens 70   # 214 组
# 变异复跑（例：planner 清单，nextest 多滤选）：
#   cargo mutants -f src/engine/planner/mod.rs -o <work> -j 1 --no-shuffle --iterate \
#     --test-tool nextest --cargo-arg=--bin --cargo-arg=ezr --cargo-arg=--test --cargo-arg=hardening \
#     --minimum-test-timeout 60 -- planner::tests planner_hard
```

### ②会话运行时产物位置与复现方法
- 变异会话账目（.work/tmp/mut-r*/）：已按轮次清理，仅 mut-r2（planner）保留完整账目文件；复现 = 按四要素①的 mutants 命令重跑（--iterate 断点续跑；账目读 caught/missed/timeout/unviable/previously_caught 文件并集）。
- 软 Gherkin 报告（.work/tmp/aps-soft/*.report.txt）与占位 worker（aps-placeholder-worker.py）、metadata（aps-gen/metadata/）：本会话临时件，`bin/swarm complete` 后随 .work 清除；复现 = 先 clone/apply APS（.tools/Acceptance-Pipeline-Specification，patch 已在位）→ 占位 worker 脚本重写（3 行协议）→ metadata 按 acceptance-generator.md slug 规则重生成 → 逐 feature 跑 mutator（feature 跑后 git checkout 恢复防 manifest 降级）。
- pristine 备份（.work/tmp/pristine/）：complete 时随 .work 清除；复现 = `cp -a project/ezr/{src,tests,Cargo.toml,Cargo.lock} <备份目录>` 后逐文件 diff。
- 工具缓存（.tools/：PMD、bb、APS 仓）：跨会话复用不进归档；新沙箱按 notes/environment.md 20261203 节重建。

### ③feature 注释块与差分复用注意事项
- 21 个 feature 自带 acceptance-mutation-manifest（20261125 tested_at）+ mutation-stamp；**soft 级复用校验 = version/feature_name/feature_path(逐字)/background_hash/scenario_hash/mutation_count/equivalence_filter_hash(nil 或同值) 全通过且 Survived=0/Errors=0**；implementation_hash 仅 hard 级校验。
- 本轮未通过复用的场景 = 内容在 v1.53–v1.68 修订轮漂移（如 01-config-template 模板键值 164→152 计数漂移），属工具正确的「漂移回退执行」行为，**不是** manifest 损坏。
- mutator 每次运行（含 error 结局）都会把新 manifest + stamp **写回 feature 文件**——error 结局的写回会把 manifest 降级（scenarios 清空），本轮逐 feature 跑后立即 `git checkout -- project/features/<name>.feature` 恢复；**未来会话若用占位 worker 复跑，必须同样跑后恢复**，否则历轮 killed 账目丢失。
- 等价过滤器 qa/equivalence-filter.json（17 格值等价类，覆盖 6 feature）必须以 `--equivalence-filter` 传入：mutation_count 对账以滤后可执行数为准。

### ④等价突变体清单及失效条件
| # | 突变体 | 模式 | 等价论证（摘要） | 失效条件（回补触发） |
|---|---|---|---|---|
| 1 | planner/mod.rs:170:38 preempt 过滤器 `unclaimed() > 0` → `>= 0` | 不可达状态 | 过滤前提 worker.is_some && !receiving；give 三调用点产出 held 段恒 reserved=cursor<end（unclaimed>0）；reserved==end 仅 claim 满额可达且 claim 置 receiving=true，receiving 复位三路径（commit 完成/release/give）均同时清除 worker 或恢复 unclaimed>0 | 新增「持有非 receiving 且全领」状态产生路径（claim 语义改造/新 assign 快径/sidecar 恢复带 worker） |
| 2 | limiter.rs:30:17 refill 门 `rate > 0` → `>= 0` | 不变式守卫 | rate==0 ⟹ tokens==0（set(None) 显式清零 + era++），mutant 分支 earned+=0 与 min(tokens+0, 0×1.0)=0 均无状态变化 | tokens 允许跨 rate=0 era 存留（移除显式清零） |
| 3 | limiter.rs:32:66 `* BURST_SECS` → `/ BURST_SECS` | const-fold | BURST_SECS 常量 = 1.0，x×1.0 ≡ x/1.0（f64 精确） | BURST_SECS ≠ 1.0 |
| 4 | limiter.rs:98:19 `tokens < 0` → `<=` | 下游门拦截 | tokens==0 边界：mark.at = earned，left() owed=0 被 `(owed >= 1.0)` 门拦截返回 None ≡ 无 mark 直返 | left() 的 owed 门槛改为 > 0.0 类 |
| 5 | throttle.rs:33:25 `proportional < 1.0` → `<=` | 时序边界 | proportional==1.0 恰等点：sleep_ms(20) vs 1ms，纯等待时长差、无状态分叉，bucket_step 私有不可断言 | bucket_step 暴露为可测（或 wait_ms 精确断言测试出现） |
| 6 | throttle.rs:67:36 set_rate `* burst_secs` → `/ burst_secs` | const-fold | burst_secs 恒 BURST_SECS=1.0（构造器钉定） | burst_secs 可配置化 |
| 7 | throttle.rs:72:19 早退守卫 `n==0 \|\| unlimited` → `&&` | 冗余守卫 | n==0 → while 不进入；unlimited ⟺ rate==0 → 循环内 rate<=0.0 分支返回；两臂终态相同 | unlimited 与 rate 解耦，或 acquire 增加循环前置副作用 |
| 8 | throttle.rs:99:21 `wait > 0` → `>=` | 死差异 | wait==0 ⟺ left<=0 ⟺ remaining 已耗尽，循环即将退出；sleep(0) 仅多一次 yield，无可观察状态差 | 循环退出条件改变（如改为 wait>=0 续跑） |
| 9 | chunk/plan.rs:58:21 union `cursor > start` → `>=` | 零宽不可观察 | 零宽段 (start,start) 仅使 merged 多零宽区间；唯一消费点 http_block_covered 的 `hi >= b`（b>a 恒真）不可能被零宽区间满足 | 新消费方依赖 union 区间个数/索引 |
| 10 | chunk/plan.rs:100:16 `dhi > dlo` → `>=` | 零贡献差异 | 等号情形 done += 0，累加无副作用 | 累加表达式获得副作用或改为有符号累加 |
| 11 | dns.rs:222:40 `elapsed < REMEMBER` → `<=` | 精确等点不可构造 | elapsed == REMEMBER 恰等点需实钟 300s 精确命中，std::time::Instant 不可注入 | 时钟可注入（测试缝）出现 |
| 12 | dns.rs:263:23 race 超时臂 guard `next < len` → true | 多一轮不可观察 | 全 spawn 后超时多 poll 一次 join_next 即被循环底部 deadline 检查收敛返回 None；差异仅在 deadline 恰等点可观察 | deadline 控制可注入（确定性构造晚成连接） |
| 13 | dns.rs:263:28 wait 选择 `next < len` → `<=` | 时长窗口差 | 全 spawn 后每轮 wait=STAGGER vs deadline 余量——超时提前放弃，返回值同为 None，纯时长差 | race 时长断言类测试出现 |

非等价真存活 1 项（不在上表）：dns.rs:215:18 `ips.len() < 2` → `>`（可见性受限，处置见遗留③）。
