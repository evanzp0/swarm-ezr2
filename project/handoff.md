# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/QA（20261203 终验轮）——已完成，工作流完结**
> 路径：specifier ✓ → coder ✓ → cleaner ✓ → architect ✓ → hardender ✓ → **QA（本轮）** ✓ → **Done**
> 会话：six-pack-qa-20261203（上游交接 = hardender 变异加固轮 handoff；**全程前台串行**，操作者指令：不并发、不后台）
> 环境（沿 hardender 轮同沙箱）：nightly 1.102.0（TUNA）+ stable 1.96.0（阿里云）+ lld 符号链接桥 + rsproxy sparse + cargo-mutants 27.1.0 / cargo-llvm-cov 0.9.2 / cargo-nextest 0.9.152 + PMD 7.29.0（.tools/pmd-bin-7.29.0）+ Babashka（.tools/bb）+ APS 仓（.tools/Acceptance-Pipeline-Specification，patch 已 apply）+ pyte（QA runner PTY 驱动）；磁盘峰值 82%（三阶段纪律内）
> 本轮产品面改动 = **测试面单文件增量**（src/engine/dns.rs cfg(test) 内新增 gap215 杀灭测试 1 测，产品行为零改动）；QA 面改动 = qa runner 1 文件修复（suite_modify_task.py MT-08 泵参数）+ qa/05 文档 ④ 臂注记修订 + ezr-demo verify_ezr.py S 段重建；mission.md / qa/runners 其余 / ezr-demo 产品源码零改动
> 受限项：①**13-http-turbo runner 可执行化欠账（沿袭，移交首位）**——规程 v1.3 重写（20261128）明文「运行器可执行化归 six-pack/QA 轮」，历轮 plan 未纳入，本会话沿既批 plan 14 项执行未新建；该套件 20 场景的 PTY runner 构建为移交后首位工作项（判据已权威：qa/13-http-turbo-qa.md v1.3 全文 + features/13-http-turbo v1.67）；②CPD 存量 214 组（architect 轮口径沿袭）；③测试基建迁移不迁移 + lib target 改造（architect 轮裁决沿袭，⑦待操作者裁决后单独立轮）；④engine↔bt 双向模块引用（architect 轮登记，不变）

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器。需求权威 = `mission.md`（v1.68）+ `mission/phase-05.md`（v1.6）+ `mission/phase-01.md`；ezr 不做旧版本兼容沿袭。
- ezr-demo：仓库内独立子项目，v1.68 已交付；本轮 verify_ezr.py S 段重建（脚本面，产品源码零改动）。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| （历轮至 hardender 变异加固轮 20261203） | 规格三层 + 产品端实现 + 变异加固 498 点 + 加固测试 3 文件 18 测 | 已交付 | bin 1228P/0F + hardening 322P/0F + 其余 12 套件逐项精确 + clippy 0 + CPD 214 组（历轮 handoff 归档） |
| **QA 终验轮（本轮，20261203）** | 终验全量对账（14 cargo 目标 + 21 UI 套件）+ dns.rs:215:18 存活体杀灭（遗留③销项）+ APS verdict 层重建与 348 漂移突变体重执行（受限①销项）+ verify_ezr.py S 段重建 v1.68 口径（遗留⑤销项）+ qa/05 ④ 臂注记修订（遗留④销项）+ MT-08 套件缺陷修复 + 经验沉淀 | 已交付 | bin **1229P**/0F（+1 杀灭测试精确）+ 21 UI 套件 **245P/0F/8S** 全绿 + CRAP/DRY 基线恒等 + 变异点 7033 恒等 + arch_check 18 规则全过 |

### 遗留受限项（当前有效）
- **①13-http-turbo PTY runner 欠账（移交首位）**：20 场景（探测即数据流/封闭区间分段/MDM 重试节奏/Limiter 热改/启动坡道/429 Retry-After/慢连接剔除/主机上限学习/网页拒收五族）runner 构建归下一会话首位；gaps = fixture 请求日志断言手法（suite_download_engine.py 同源）+ kill -9 驱动 + part 文件产物断言。
- **②CPD 存量 214 组**（architect 轮口径沿袭）：peerwire 29 组等登记项不变，本轮零增量。
- **③测试基建迁移不迁移 + lib target 改造**（architect 轮裁决沿袭）：维持现状，待操作者裁决后单独立轮。
- **④engine↔bt 双向模块引用**（architect 轮登记）：不变。

### 实现定义值登记（累计覆盖为最新全量）
- D95–D107 沿袭有效（操作者否决窗口开放）；历轮登记沿袭有效。**本轮无新增 D 值**（QA 面改动不含实现选型；dns.rs 杀灭测试为测试面增量）。

## 二、当前产出情况

### 本会话产物清单（20261203 QA 终验轮）
1. **dns.rs:215:18 存活体杀灭（遗留③销项，唯一产品树增量）**：`src/engine/dns.rs` cfg(test) 新增 `gap215_reachable_first_reranks_three_candidates_race_winner`（3 候选 = TEST-NET-1 不可达×2 + 127.0.0.1 listener，唯一 host 名防 winners 缓存串扰，断言胜者重排至首位 + 候选数不变）。杀灭实证链 = 人工三态（pristine PASS → sed 注入 `>` 突变 FAIL → 恢复 PASS）+ 定向 cargo-mutants（`-f src/engine/dns.rs -F 'dns\.rs:215' --iterate`）：215 行 5 突变体 = **4 caught**（`>` 由 gap215 杀灭；`==`/`<=` 经全 dns::tests 滤选续跑 caught——窄滤选假 MISSED 封账）+ **1 unviable**（vec![Default::default()] E0277 终态）。
2. **MT-08 套件缺陷修复（QA 面唯一 runner 改动）**：`suite_modify_task.py` QA-MT-08 `wait_file_size` 补 `app=app` 泵参数（沿袭阻塞式轮询缺陷 + v1.62 代理续传时序移位咬合：PTY 缓冲塞满 → 被测应用停摆 → 终名文件 90s 恒 None 两连 F；快照「校验通过」toast 为 snapshot 泵帧追赶态）。修复后单测 22.3s 到位、全套 10P/0F。
3. **APS verdict 层重建 + 348 漂移突变体重执行（受限①销项）**：.work/tmp/aps/ 四件套（runtime/generator/adapter/drive，契约 = notes/testing.md）+ 占位 worker 重执行 12 feature 漂移场景（逐 feature 跑后 git checkout 恢复 feature 文件防 manifest 降级，--equivalence-filter 必传）——**806 复用 + 348 重执行 = 1154 killed / 0 survived / 0 errors，175 场景账守恒，17 过滤格全中**。
4. **verify_ezr.py S 段重建（遗留⑤销项）**：scenario_s 整体重写 v1.68 口径（28 断言：D105② 块大小 fmt(min_split) 标签 / D106 在传窗口 🟦≤并发 / D107 x=🟩 同源三判据全落；feed-pack-24m 24 块全可见金标准承载强断言；sintel 导航键序随列表增项重验 down×9）；头部分块口径段与场景 S 文档同步。实跑 **28P/0F**（首跑全绿）。
5. **qa/05 ④ 臂注记修订（遗留④销项）**：QA-UP-06 ④ 0 字节臂改判现行口径（MDM 裸 GET 200 CL:0 + Accept-Ranges → Probed{total=0,resumable=true} → 立即已完成 → 门槛第 4 臂端到端可达、套件实测非 S 登记），v148 Range 416 形态退役留痕；源码链路核证（flow.rs fresh() 探测 range=None + advertised 判定）+ 套件实测（UP-06 7P/0F）双依据。
6. **终验全量对账**：14 cargo 目标 + 21 UI 套件 + clippy/fmt + CRAP/DRY + 变异点扫描 + arch_check（明细见下表）。
7. **经验沉淀**：notes/testing.md（cfg(test) 杀灭闭环、定向 -F 实证与窄滤选假 MISSED 封账、PTY 探针先探后写法、wait_file_size 停摆陷阱、qa 注记改判双依据法）+ notes/environment.md（工具输出吞显第 3 形态 od -c 权威、成本实测）+ packs/_common/notes/mutation-hardening.md §9（跨项目：单突变体定向实证与滤选封账）+ INDEX 同步。

### 验证证据
| 验证项 | 结果 | 命令（cwd = project/ezr，前台串行，DEBUG=0） |
|---|---|---|
| clippy --all-targets（含新增测试） | 零警告 | `cargo clippy --all-targets` |
| rustfmt | 无 diff | `cargo fmt --check` |
| 产品 bin 全量单测 | **1229P / 0F**（基线 1228 + gap215 精确 +1） | `cargo test --bin ezr` |
| hardening 及其余 13 cargo 目标 | **全绿 0F，计数与基线逐项精确一致**：hardening 322 / g_appcore 987 / g_slots 250 / g_throttle_err 597 / g_proxy 16 / g_main 2 / v115 1138 / g_v147 971 / g_engine 983 / g_supervisor 957 / engine_backfill 1115 / ui_backfill 1146 / mutation 1124（dns.rs 未挂载集成套件，计数零影响） | `cargo test --test <目标>` 逐目标（基线命令沿 handender handoff 四要素①） |
| **21 UI 套件（PTY 串行）** | **245P / 0F / 8S 全绿**：add-task 22 / config-template 5 / download-engine 16 / integrity 12 / persistence 14 / resume 15 / retry 9 / slots 15 / named-proxy 18 / tui 25 / ui-conns 18 / ui-pieces 7 / cmd 8 / trackers 6 / add-bt 11+1S / modify-bt 4 / anti-leech 1+7S（套件登记 fixture 受限）/ reload 14 / modify-task 10（MT-08 修复后）/ bt-engine 17+7S（首跑 BE-01 tracker EXC 环境竞态，清残留进程复跑全绿）/ throttle-proxy 10（分批；TP-06 v1.62 漂移修补后 P） | `python3 project/qa/runners/suite_<name>.py` 逐套件（QA_ONLY/QA_TP_ONLY 分批对策沿用） |
| dns.rs 定向变异实证 | 5 突变体 = 4 caught + 1 unviable（E0277）；账目 .work/tmp/mut-gap215/mutants.out/caught.txt | `cargo mutants -f src/engine/dns.rs -F 'dns\.rs:215' -o /home/z/swarm-ezr2/.work/tmp/mut-gap215 -j 1 --no-shuffle --iterate --test-tool nextest --cargo-arg=--bin --cargo-arg=ezr --minimum-test-timeout 60 -- dns::tests::gap215`（续跑段 `-- dns::tests`） |
| APS verdict（soft 级重执行） | 22 feature：175 场景复用（806 killed 沿用）+ 348 重执行 killed = **1154 killed / 0S / 0E** | .work/tmp/aps/ 四件套（complete 后清除，复现法见四要素②） |
| verify_ezr.py 场景 S | **28P / 0F** | `cd ezr-demo && cargo build --release && python3 scripts/verify_ezr.py s` |
| CRAP（受限近似口径） | **CRAP>30 热点 0**；行覆盖 94.0%（与基线精确一致） | `cargo llvm-cov --lcov --bin ezr --output-path <lcov>` + qa/runners/crap_calc.py |
| DRY（PMD CPD） | src **214 组 / 21382 token**（与基线精确一致）；tests/hardening 0 克隆 | `/home/z/swarm-ezr2/.tools/pmd-bin-7.29.0/bin/pmd cpd -d src --language rust --minimum-tokens 70` |
| 变异点扫描 | 全仓 **7033 点**（与基线一致） | `cargo mutants --list` |
| 自动化架构检查 | **18 规则全通过** | `bash scripts/arch_check.sh` |

### 对账口径
- bin：1228 → **1229**（+1 = gap215 杀灭测试，cfg(test) 内，产品代码零改动）。
- hardening：322 → **322**（dns.rs 未挂载，零影响）。
- 变异账目：hardender 轮「非等价真存活 1 项（dns.rs:215:18）」→ **0 项**（杀灭入账）；等价清单 13 项沿袭有效（dns.rs 222:40 / 263:23 / 263:28 三项等价体维持，见四要素④）。
- UI 套件账：21 存量 runner 全绿 245P/8S；S 计 8 项全部为套件内登记的环境判据/fixture 受限项（anti-leech 7 + add-bt 1），非本轮新增。
- 13-http-turbo：无 runner（沿袭欠账，移交①）；其语义面已由 cargo 测试（g_engine/g_supervisor/download-engine 套件）与 APS soft 级（62 漂移突变体本轮重执行 killed）双重覆盖。

### 待办与待批（未决项）
- **13-http-turbo PTY runner 构建**（移交①）：20 场景可执行化，判据权威 qa/13 v1.3 全文；建议单独立会话首位执行。
- **软 Gherkin hard 级复用面**：本轮 soft 级 1154 killed 守恒；hard 级（implementation_hash 校验）归后续轮按需。
- **变异覆盖扩面**：全仓 7033 点已覆盖 498（清单制），UI 层/bt 引擎/多 bin 区域待后续 hardender 轮按需扩清单。
- **lib target 改造**（沿袭③）：待操作者裁决后单独立轮。
- 提醒沿袭：USTC 对压测 IP 有 abuse 限速，外网对表前必须 curl 对照复测环境基线。

### 移交建议
- **工作流已完结**（specifier → coder → cleaner → architect → hardender → QA → Done）。后续会话按需单独立轮：
  1. **13-http-turbo runner 构建轮**（首位）：qa/13 规程 20 场景 PTY 可执行化 + 套件全绿；
  2. 变异扩面轮（UI 层/bt 引擎清单）；
  3. lib target 改造轮（待操作者裁决）。
- 回归确认复用四要素①命令清单（14 cargo 目标 + 21 套件逐项）。

---

## 附：交接四要素（SKILL 硬性要求）

### ①本地验证命令清单（按序）
```sh
cd project/ezr
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH"   # lld 桥 + cargo 工具
export CARGO_PROFILE_DEV_DEBUG=0
cargo clippy --all-targets                               # 零警告
cargo fmt --check                                        # 无 diff
cargo test --bin ezr                                     # 1229P/0F
cargo test --test hardening                              # 322P/0F
cargo test --test hardening_g_appcore                    # 987P（余 12 套件同名逐项）
bash scripts/arch_check.sh                               # 18 规则
cargo mutants --list | wc -l                             # 7033
cargo llvm-cov --lcov --bin ezr --output-path /tmp/lcov.info   # CRAP 输入
/home/z/swarm-ezr2/.tools/pmd-bin-7.29.0/bin/pmd cpd -d src --language rust --minimum-tokens 70   # 214 组
# UI 套件（cwd = 仓库根，逐个前台）：
#   python3 project/qa/runners/suite_<name>.py            # 21 套件逐项
#   分批对策：QA_ONLY=QA-MT-08（Suite 基类）/ QA_TP_ONLY=1,3（throttle-proxy）
# 变异复跑（例：dns 定向实证）：
#   cargo mutants -f src/engine/dns.rs -F 'dns\.rs:215' -o /home/z/swarm-ezr2/.work/tmp/mut-gap215 \
#     -j 1 --no-shuffle --iterate --test-tool nextest --cargo-arg=--bin --cargo-arg=ezr \
#     --minimum-test-timeout 60 -- dns::tests
```

### ②会话运行时产物位置与复现方法
- dns.rs 杀灭账目（.work/tmp/mut-gap215/mutants.out/）：complete 后随 .work 清除；复现 = 四要素① mutants 命令重跑（--iterate 断点续跑）。
- APS 会话临时件（.work/tmp/aps/ 四件套 + 报告 + 占位 worker + metadata）：complete 后清除；复现 = 按 hardender handoff 四要素②口径重建（clone/apply APS → 占位 worker → metadata 重生成 → 逐 feature mutator → 跑后 git checkout 恢复 feature）。
- UI 套件日志（.work/tmp/qa-*.log）与失败快照（qa-run/*.screen.txt）：会话临时件，复现 = 逐套件命令重跑。
- pristine 基线：本轮产品树仅 dns.rs 一文件增量（git diff 可见）；其余全树与 HEAD 一致。
- 工具缓存（.tools/：PMD、bb、APS 仓）：跨会话复用不进归档；新沙箱按 notes/environment.md 20261203 节重建。

### ③feature 注释块与差分复用注意事项
- 21 个 feature 自带 acceptance-mutation-manifest（20261125 tested_at）+ mutation-stamp；**soft 级复用校验 = version/feature_name/feature_path(逐字)/background_hash/scenario_hash/mutation_count/equivalence_filter_hash(nil 或同值) 全通过且 Survived=0/Errors=0**；implementation_hash 仅 hard 级校验。
- mutator 每次运行（含 error 结局）都会把新 manifest + stamp 写回 feature 文件——**任何会话用占位 worker 复跑后必须 `git checkout -- project/features/<name>.feature` 恢复**，否则历轮 killed 账目丢失（本轮 12 feature 逐个恢复已执行）。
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

**非等价真存活 = 0 项**（hardender 轮唯一存活体 dns.rs:215:18 `ips.len() < 2` → `>` 已于本轮杀灭：cfg(test) gap215 测试 + 定向 cargo-mutants caught 账目；同点位 `==`/`<=` 由全 dns::tests 杀灭，215:5 函数体突变 caught、vec![Default] E0277 unviable 终态）。
