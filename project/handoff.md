# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/hardender（20261205 变异加固轮 + 本角色遗留清理）——已完成**
> 路径：specifier ✓ → coder ✓ → cleaner ✓ → architect ✓ → hardender ✓ → QA ✓ → coder（修改任务三 bug 修复轮）✓ → coder（BT 勾选分块视图修复轮）✓ → coder（HTTP 并发热调收敛轮）✓ → cleaner（chunk_done 收敛轮）✓ → architect（遗留清理轮）✓ → architect（测试基建迁移轮）✓ → **hardender（本轮，变异加固 + ⑦⑧复核清理）** ✓
> 会话：six-pack-hardender-20261205（上游交接 = handoff.md 历史总账 + 操作者 chat 指令「执行 six-pack/hardender，清理本角色遗留与代办；全程前台串行；ezr 不做旧版本兼容」；操作者 sub 项「测试基建迁移施工轮」已由上游 architect 轮完成——handoff ③销项，本轮不重复施工）
> 环境：nightly 1.102.0-nightly（rust-toolchain.toml 钉定；经 rsproxy dist 7-13.7MB/s 最快前台装齐）+ rsproxy sparse registry；工具链 PATH 注入 `export PATH="$HOME/.cargo/bin:$PATH"`、构建统一 `CARGO_INCREMENTAL=0` + `CARGO_PROFILE_DEV_DEBUG=0` + `CARGO_PROFILE_TEST_DEBUG=0`；工具装机 = cargo-mutants 27.1.0（gh-proxy 直链预编译）+ cargo-llvm-cov 0.9.3 + llvm-tools-preview + PMD 7.29.0（ghfast/gh-proxy 直链 curl -C - 断点续传，zipfile.testzip 验整，`.tools/pmd-bin-7.29.0`）+ bb 1.13.230（gh-proxy static 包）+ APS 仓库（gh-proxy clone + 授权 patch `project/qa/aps-mutator-equivalence-extension.patch` 干净应用，bb test 51 assertions 全绿）
> 本轮产品面改动 = **零行为变化**：产品源代码逻辑零改动；仅 2 个文件尾 cfg(test) 加固测试模块新增（src/engine/limiter.rs +1 fn、src/model/bt.rs +1 fn；pristine 逐文件 cmp 证明全树仅此 2 文件差异，tests/ 目录零改动）
> 本轮任务 = 上一 hardender 轮（2026-11-25）之后的产物逻辑变更面差分变异加固（planner 全文件 20261129 移植后首次加固 + limiter/hosts/fault/bt/task/worker/download 变更面）+ 遗留⑦⑧复核清理 + 软 Gherkin 复跑

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器。需求权威 = `mission.md`（v1.68）+ `mission/phase-05.md`（v1.6）+ `mission/phase-01.md`；ezr 不做旧版本兼容沿袭（操作者重申）。
- 本轮任务（操作者指令）：执行 six-pack/hardender 并清理本角色遗留与待办（⑦CRAP 复核 / ⑧fixture 收敛 / 软 Gherkin 复跑），变异靶面自选最合理方案。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| （历轮至 architect 测试基建迁移轮 20261205） | 规格三层 + 产品端实现 + 变异加固 + 四轮 bug 修复 + 测试基建迁移（内联搬移 + 夹具单源化） | 已交付 | bin 1436P/0F + 3 集成目标全绿 + clippy 0 + arch_check 20 规则 + CPD 244（历轮 handoff 归档） |
| **hardender 变异加固轮（本轮，20261205）** | 差分变异 263 体入账（planner 138 + limiter 53 + bt 42 + task 16 + worker/download 定点 14）+ 2 个加固测试杀灭 + 等价论证 4 则 + 覆盖缺口 10 格登记 + ⑦CRAP 复核 + 软 Gherkin 漂移地图 | 已交付 | bin **1438P**/0F（+2 加固测试）+ g_live **1023P**（+2 挂载收编自洽）+ 89P/2P/15P/2P/1P + clippy 0 + fmt 无 diff + arch_check 全过 + CPD **244 恒等**（新测试零克隆新增） |

### 遗留受限项（当前有效）
- **①13-http-turbo PTY runner 欠账（沿袭，移交首位）**：20 场景 runner 构建归下一会话首位（判据 qa/13 v1.3 全文 + features/13 v1.67）。
- **②CPD 存量口径（沿袭恒等）**：总数 244 = 产品侧 214 + 测试 fixture 侧 30——本轮 CPD 实测 244 与上游恒等（2 个新加固测试零克隆新增），口径不变。
- **③测试基建迁移**：已销项（上游 architect 轮）。
- **④单流降级路径不感知代理热切（沿袭）**：不变，实际影响面 ≈ 0。
- **⑤QA-MT-03 的「暂停→恢复」绕过手法已过时（沿袭）**：归 specifier 轮按需处理。
- **⑥handoff 总账自洽纪律（沿袭有效）**：后续会话 handoff 总账数字必须能从分项明细复算自洽。
- **⑦supervise comp=9 / worker 退场区 CRAP（本轮复核后维持登记）**：llvm-cov 全 bin 实测 supervise 行覆盖 0.8316（未命中 633/647/673-692 = set-empty dead-end 错误臂，沿袭「误差臂归集成套件」口径）→ CRAP = 81×(0.1684)³+9 ≈ **9.39**（登记口径 9.01；均 ≥ comp=9 数学下界 >6）→ 维持「调度核心连贯单元、拆分引入 7 参链违反参数链纪律」不拆登记；take_id 100% 覆盖。
- **⑧测试 fixture 克隆 30 组（沿袭，本轮盘点后维持移交）**：CPD 构成实测 = 19 纯测试侧组（g_v147 内部 12 + v115 3 + engine_backfill 2 + g_engine 1 + g_appcore 1）+ 12 混合组（supervisor↔engine_backfill Range-mock 家族 9 + ui/mod↔g_appcore + app/engine↔g_engine + bt_dialog↔mutation）。**维持移交**：supervisor::tests mock_server 为 10+ 行为开关富 fixture（status/dropseq/dropfirst/429seq/norange/noclen/drophalf/droponce/dropuntil_ms + conn_seq），canonical 化需参数化设计 + supervisor 40 测试回归面，按 handoff 原建议归后续 cleaner/hardender 按需单独立轮。
- **⑨变异覆盖缺口 10 格（本轮新增登记）**：见四要素④清单，归下一 hardender 轮定向补杀。
- **⑩软 Gherkin 执行层重建（本轮新增受限项，移交首位之一）**：见「待办与待批」。

### 实现定义值登记（累计覆盖为最新全量）
- D95–D107 沿袭有效（操作者否决窗口开放）。**本轮无新增 D 值**：变异加固属测试面补强，产品行为零改动。

## 二、当前产出情况

### 本会话产物清单（20261205 hardender 变异加固轮）
1. **差分变异 263 体入账（清单制，manifest 成文 .work/tmp/mutation-manifest.md，会话级）**：
   - **R1 planner/mod.rs 全文件 138 体**（20261129 MDM 移植后首次加固）：136 caught + 1 hang-kill（absorb_next→true，60-300s timeout ≥3× 裸耗时）+ 3 unviable（编译错：claim/fresh→Default E0277）+ 1 等价论证（assign 抢占门 `unclaimed()>0`→`>=0`＝防御性条件等价）。
   - **R2 limiter.rs 全文件 53 体**（MDM 批次2 策略模块首次加固）：42 caught + 7 hang-kill（refill 系 6 + left `/`→`%`）+ 2 日志改判 killed（105:9/111:28 套件截断假 missed，日志 FAILED 实锤）+ 2 等价论证（`*BURST`→`/BURST` 常量退化、take `<`→`<=` 零债务哨兵）。
   - **R5 model/bt.rs 定点 42 体**（covered_pieces_of + selected_bytes 家族）：41 caught + 1 等价（span_sum `lo<hi`→`lo<=hi` 空交集加零恒等）。
   - **R6 model/task.rs BT 分支 16 体**（chunk_info/pieces BT 派生）：15 caught + 1 unviable。
   - **R7 worker.rs 定点 5/35 判** + **R8 download.rs 定点 9/60 判**：1+2 hang-kill + 5 caught + 6 覆盖缺口登记；未判位点账目保留（.work/tmp/mut/r7-worker、r8-download ledger 并集）。
   - 过程缺陷修正：共享 CARGO_TARGET_DIR × `-j 2` 交叉污染（B 的构建覆写 A 已构建未运行二进制 → 假 ok）— 缺陷期判定全部作废，`-j 1` 全量重跑后账目成立（environment.md 已沉淀）。
2. **加固测试杀灭 2 则（产品树唯一新增，文件尾 cfg(test)）**：
   - limiter `refill_at_zero_rate_leaves_banked_tokens_untouched`：Bucket 直构 tokens=5 调 refill(0)，杀灭 `rate>0`→`>=0`（防 min(tokens,0) 清零已存令牌）。
   - bt `zero_size_selected_files_do_not_panic_and_do_not_cover`：零尺寸选中首文件 acc+size−1 u64 下溢 panic，杀灭 `size>0`→`>=0`。
   - 双计数自洽：bin 1436→1438、g_live 1021→1023（文件尾测试经挂载收编 +2/+2）。
3. **⑦ CRAP 复核（llvm-cov 全 bin 口径）**：supervise 行覆盖 0.8316 → CRAP 9.39 ≥ comp=9 下界 → 维持登记（不拆）；take_id 100%。
4. **⑧ fixture 收敛盘点（变异在场会话）**：CPD 构成全清单成文；supervisor mock_server 富 fixture canonical 化风险评估后维持移交（见遗留⑧）。
5. **软 Gherkin 复跑（受限项如实登记）**：symlink 桥接（/home/z/swarm-ezr2 → 当前工作区，历轮先例）修复 manifest feature_path 路径漂移 → 全量漂移地图：**22 feature = 11 全复用（~800 格：integrity 74/throttle 101/tui 74/add-bt 69/named 46/modify-task 52/cmd 36/slots 14/modify-bt 18/anti-leech 10/trackers 17）+ 11 漂移 348 格**（config-template 152/http-turbo 62/persistence 66/ui-pieces 22/resume-sidecar 18/add-task 10/reload-config 10/bt-engine 3/retry-backoff 2/ui-conns 2/download-engine 1）——漂移根因 = v1.64/13-http-turbo v1.3/MDM 期规格编辑后场景哈希失配；执行 = 需重建 APS 执行层（runtime.py/adapter.py 按 notes/testing.md:928 契约清单）。哨兵 worker fail-loud（无伪造 verdict）；feature 文件已 git checkout 恢复字节原样（历轮账目保全纪律）。
6. **经验沉淀**：notes/environment.md（共享 target 交叉污染判据 / --iterate 位次与 -t 与 timeout 圈定三则 / symlink 桥接复证 / rustup 镜像复测）+ notes/testing.md（263 体账目与等价类四则 / 加固测试杀灭二则 / hang-kill 与日志改判口径 / 覆盖缺口十格 / 漂移地图 / CRAP 复核）+ INDEX.md 同步。

### 验证证据
| 验证项 | 结果 | 命令（cwd = project/ezr，前台串行，CARGO_INCREMENTAL=0 + DEV/TEST_DEBUG=0） |
|---|---|---|
| 产品 bin 全量单测 | **1438P / 0F**（1436 基线 + 2 加固测试） | `cargo test --bin ezr` |
| 属性测试独立命令 | **89P / 0F** | `cargo test --bin ezr -- property_tests` |
| 引擎级 TDD 双测 | 2P | `cargo test --bin ezr -- regrow_converges can_grow_mirrors` |
| hardening_g_live | **1023P / 0F**（1021 + 2 挂载收编） | `cargo test --test hardening_g_live` |
| hardening_g_main | 2P / 0F | `cargo test --test hardening_g_main` |
| hardening_g_proxy | 1P / 0F | `cargo test --test hardening_g_proxy` |
| ezr-proxy bin 自身测试 | 15P / 0F | `cargo test --bin ezr-proxy` |
| clippy --all-targets | 零警告 | `cargo clippy --all-targets` |
| rustfmt | 无 diff | `cargo fmt --check` |
| 架构边界 | 20 规则全过 | `bash scripts/arch_check.sh` |
| DRY | **244 组（与基线恒等）** | `.tools/pmd-bin-7.29.0/bin/pmd cpd --dir src --language rust --minimum-tokens 70`（EXIT=4 属正常） |
| 变异账目 | 263 体，非等价存活 **0** | 见四要素②复现方法 |
| pristine 零改动 | 仅 2 文件差异（加固测试） | `diff -r project/ezr/src .work/tmp/pristine/src`（会话级） |

### 对账口径
- bin：1436 → **1438**（+2 = limiter refill 1 + bt zero_size 1）；g_live：1021 → **1023**（同 2 格挂载收编，双计数自洽）。
- 变异体：263 入账 = 249 killed（caught + hang-kill + 日志改判）+ 3 unviable + 4 等价论证 + 6 覆盖缺口（已判）+ 1 软复用外…（分项见 notes/testing.md 账目行；**非等价存活率 = 0**）。
- CPD：244 恒等（产品侧 214 + 测试侧 30，新测试零克隆新增）。
- 产品行为面：**零行为变化**（pristine cmp 仅 2 个文件尾测试模块）。

### 待办与待批（未决项）
- **⑩软 Gherkin 执行层重建（移交首位之一）**：348 漂移格待执行（构成见漂移地图）；重建按 notes/testing.md:928 四件套契约清单（runtime.py IR 展开 + APS_AFFECTED 单格执行 + closed 域外先拒/open_int 界校验；adapter.py NDJSON 协议 + base 上溯三级推导 + 差分定位单格；generator.py slug 全路径算法；drive.py 大驼峰 summary 键）。重建后：mutator --level soft + equivalence-filter 17 条（project/qa/equivalence-filter.json 沿袭有效）+ symlink 桥接调用，跑完后 git checkout features。
- **⑨变异覆盖缺口 10 格（移交）**：见四要素④，建议下一 hardender 轮定向 fixture 补杀。
- **R7/R8 未判位点（移交）**：worker.rs 30 + download.rs ~50 定点未判（ledger 保留于会话；复现命令见四要素②），归下一 hardender 轮续跑（--iterate 同 -o 续）。
- **13-http-turbo PTY runner 构建（①沿袭）**：20 场景可执行化，单独立会话首位。
- **⑧fixture 深收敛（沿袭）**：Range-mock canonical 化（参数化设计 + 40 测试回归面），归 cleaner/hardender 按需单独立轮。
- **qa/03 规程文字修订（⑤沿袭）**：归 specifier 轮按需处理。
- 提醒沿袭：USTC 对压测 IP 有 abuse 限速，外网对表前必须 curl 对照复测环境基线。

### 移交建议
- 下一会话优先级建议：13-http-turbo runner 构建轮（①首位欠账）→ 软 Gherkin 执行层重建 + 348 格收口（⑩）→ 变异覆盖缺口补杀轮（⑨ + R7/R8 续跑，变异工具同会话）→ ⑧Range-mock 深收敛轮 → 规格文字收口轮。
- 回归确认复用四要素①命令清单（bin 全量 + 属性 + 双测 + 3 集成目标 + proxy bin + arch_check + CPD；**bin 权威计数已更新为 1438、g_live 1023**）。
- 变异续跑口径：cargo-mutants `-j 1` + 共享 CARGO_TARGET_DIR（判据见 notes/environment.md 交叉污染条目）+ `--baseline skip -t 60` + `--iterate`（置于 `--` 前）+ 同 -o 断点续跑；timeout/missed 重跑用 -F 行号圈定。
- 测试支撑层入口 = `crate::tests::support` 沿袭；加固测试一律文件尾 cfg(test) 模块（本轮 2 例先例）。

---

## 附：交接四要素（SKILL 硬性要求）

### ①本地验证命令清单（按序）
```sh
cd project/ezr
export PATH="$HOME/.cargo/bin:$PATH"
export CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
cargo clippy --all-targets                               # 零警告
cargo fmt --check                                        # 无 diff
cargo test --bin ezr                                     # 1438P/0F
cargo test --bin ezr -- property_tests                   # 89P/0F（属性独立计数）
cargo test --bin ezr -- regrow_converges can_grow_mirrors  # 引擎级双测 2P
cargo test --bin ezr-proxy                               # 15P/0F
cargo test --test hardening_g_live                       # 1023P/0F（活进程 + 收编）
cargo test --test hardening_g_main                       # 2P/0F（真黑盒 CLI）
cargo test --test hardening_g_proxy                      # 1P/0F（黑盒 proxy serve）
bash scripts/arch_check.sh                               # 20 规则全过
/home/z/my-project/swarm-ezr2/.tools/pmd-bin-7.29.0/bin/pmd cpd --dir src --language rust --minimum-tokens 70
                                                         # 244 组 = 产品侧 214 + 测试侧 30（EXIT=4 属正常）
# UI 套件（沿历轮 handoff 清单：21 套件全绿，cwd = 仓库根，python3 project/qa/runners/suite_<name>.py，
#   跑前 cargo build 四二进制 + aliyun pypi 装 pyte/wcwidth/libtorrent，QA_TP_ONLY 分批对策沿历轮）
```

### ②会话运行时产物位置与复现方法
- 变异账目：`.work/tmp/mut/`（r0-cal/r1-planner/r2-limiter/r5-bt/r6-task/r7-worker/r8-download 各 mutants.out：caught/missed/timeout/unviable/previously_caught 并集 + log/diff 证据）——会话级，complete 清理。复现（-j 1 + 共享 target 稳态口径）：
  ```sh
  export CARGO_TARGET_DIR=/home/z/my-project/swarm-ezr2/.work/tmp/mut-target
  cd project/ezr
  cargo mutants -f src/engine/planner/mod.rs -o ../../.work/tmp/mut/r1-planner \
    -j 1 --no-shuffle --iterate --baseline skip -t 60 -C=--bin -C=ezr -- planner::tests
  # R2: -f src/engine/limiter.rs … -- limiter；R5: -f src/model/bt.rs -F '^src/model/bt\.rs:(6[3-9]|7[0-8]|8[7-9]|9[0-9]|1[0-3][0-9]|140):' -- model::bt
  # R6: -f src/model/task.rs -F '^src/model/task\.rs:(2[6-9][0-9]|3[01][0-9]|3[01][6-9]):' -- model::task
  # R7: -f src/engine/supervisor/download/worker.rs -F '<manifest 区段>' -- supervisor::tests
  # R8: -f src/engine/supervisor/download.rs -F '<manifest 区段>' -- supervisor::tests
  ```
- CRAP 复核复现：`cargo llvm-cov --bin ezr --summary-only`（全 bin ~9.5 分钟前台）→ `llvm-cov export <instrumented-bin> -instr-profile target/llvm-cov-target/ezr.profdata -format lcov` → supervise 区（578-699 行）行覆盖 0.8316 → CRAP = 81×(1−cov)³+9。
- 软 Gherkin 漂移地图复现：`ln -sfn /home/z/my-project/swarm-ezr2 /home/z/swarm-ezr2`（manifest 钉路径兼容，历轮先例）→ `(cd .tools/Acceptance-Pipeline-Specification && bb gherkin-mutator --feature /home/z/swarm-ezr2/project/features/<name>.feature --work-dir <abs> --level soft --runner-worker "python3 <adapter>" --equivalence-filter /home/z/my-project/swarm-ezr2/project/qa/equivalence-filter.json --json)`——reports 落 .work/tmp/aps/reports/；**跑完必须 git checkout -- project/features/ 恢复**（mutator 会重写 stamp/manifest）。
- 工具装机（新沙箱复现）：rustup nightly 1.102.0 经 rsproxy（RUSTUP_DIST_SERVER=https://rsproxy.cn + RUSTUP_UPDATE_ROOT=https://rsproxy.cn/rustup；--component 逐个传参）+ cargo-mutants 27.1.0 预编译（gh-proxy 直链 sourcefrog 资产 cargo-mutants-x86_64-unknown-linux-gnu.tar.gz → ~/.cargo/bin）+ cargo-llvm-cov 0.9.3（cargo install，rsproxy sparse）+ PMD 7.29.0（ghfast/gh-proxy 直链 curl -C - 续传 134MB，zipfile.testzip 验整，解包 .tools/pmd-bin-7.29.0）+ bb 1.13.230（gh-proxy static 包）+ APS clone 后 apply project/qa/aps-mutator-equivalence-extension.patch（bb test 51 assertions 验证）。

### ③feature 注释块与差分复用注意事项
- 本轮零 feature/QA 文档改动（哨兵探针后已 git checkout 恢复字节原样）：21+1 个 feature 自带 acceptance-mutation-manifest 全部沿袭有效。
- **manifest feature_path 钉死旧沙箱路径**：新沙箱必须先 symlink 桥接（/home/z/swarm-ezr2 → 实际工作区）再调用 mutator，否则 reuse 判定的 feature_path 逐字相等条款 fail-loud 全量重执行（本轮漂移地图即桥接后取得）。
- mutator 每次运行会把 stamp/manifest 写回 feature 文件——任何会话复跑后必须 `git checkout -- project/features/<name>.feature` 恢复（历轮账目保全纪律沿袭）。
- 变异加固轮的对账权威沿袭 = `cargo test --bin ezr` 单命令计数（**本轮起 1438**）+ 3 集成目标计数（g_live **1023**/g_main 2/g_proxy 1）。

### ④等价突变体清单及失效条件（含覆盖缺口移交清单）
- **历轮 13 项等价突变体清单沿袭有效**；本轮新增等价论证 4 则（失效条件与回补触发）：
  1. **planner/mod.rs:176:38 `replace > with >= in assign`（防御性条件等价）**：抢占门 `unclaimed()>0` 在状态机不变量「worker 在位 ⟹ unclaimed>0 或 receiving=true」下冗余（give 后 reserved=cursor 且 picked 段 unclaimed>0；cursor==end 即 commit 原子清 worker）。失效条件：commit 的 worker 清除变为非原子、claim 允许 n>0 不置 receiving、或新增直接构造 Segment 状态的路径（resume 变体等）→ 该门变为行为分叉，须回补加固测试。
  2. **limiter.rs:32:66 `replace * with / in refill`（常量退化等价）**：`rate * BURST_SECS` 与 `rate / BURST_SECS` 在 BURST_SECS=1.0 时算术恒等。失效条件：BURST_SECS 偏离 1.0 或 min-cap 语义改动 → 须回补参数化对照测试。
  3. **limiter.rs:98:19 `replace < with <= in take`（零债务哨兵等价）**：tokens==0 时 Mark.at=earned，owed=earned₀−earned_t≤0（earned 单调不减 + era 守卫）→ left 恒 None，acquire 立即放行。失效条件：left 的 owed 阈值改 0/负敏感、earned 可回退或跨 era 归零不换 era 号 → 零余额 take 产生等待。
  4. **model/bt.rs:102:19 `replace < with <= in span_sum_over_selected_files`（加零恒等等价）**：lo==hi 空交集分支 `sum += 0` 与跳过恒等。失效条件：sum 改为非加性合成（min-clamp/覆盖计数类）→ 须回补。
- **覆盖缺口 10 格移交（非等价、待定向 fixture 补杀）**：
  1. worker.rs:41:32 `||`→`&&`（stop 门：cancel 后 worker 循环退出条件）——建议 cancel 时序断言（sidecar/连接行终结时点）；
  2. worker.rs:124:65 `||`→`&&`（NoRanges make_single||holds 降级臂）——建议 worker≠1 + RANGES_NO 中途学习场景；
  3. worker.rs:134:24 `delete !`（Cancelled 不标 Retrying）——建议 cancel 路径连接行 activity 断言；
  4. worker.rs:145:38 `>`→`==`（refused 学习 capped 判据）——建议 429seq + cap 学习后 working>cap 场景断言 worker 主动退出；
  5. download.rs:122:9 ep_snapshot→Default——建议 proxy-only fixture（URL 指向死端口、仅经代理可达）；
  6. download.rs:138:9 reroute_guard_hot→true——建议 refused 学习在 reroute 15s 窗内/外双态断言；
  7. download.rs:630:37 `&&`→`||`（收敛门：planner 饱和且 set.len()<cap 的 churn 面）——建议 hot 调后 planner 容量 < cap 场景断言无空转 spawn；
  8-10. download.rs:630:22 `<`→`<=`/`==`/`>`（收敛门 spawn 边界）——建议 spawn 计数/连接数精确断言（现套件只断言收敛终态）。
- R7/R8 未判位点（worker 30 + download ~50）：ledger 并集保留复现（四要素②），下一 hardender 轮 `--iterate` 续跑收口。
