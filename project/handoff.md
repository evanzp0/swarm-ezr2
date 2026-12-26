# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/hardender（20261226-2 · 全序列执行完毕 · worker MISSED 44 点按覆盖缺口登记移交）**
> 路径：specifier（20261221）✓ → coder 四轮 ✓ → cleaner（20261223）✓ → coder/cleaner/architect（20261224）✓ → hardender 20261224/24-2/24-3 ✓ → hardender（20261225 待办②全收口+③部分）✓ → hardender（20261225-2 环境重建+bt_tree 61/116）✓ → hardender（20261226 上午：bt_tree 116/116 + 12 文件 4/12）✓ → **hardender（本轮 20261226-2：环境第 6 次重建 + 基线九项全绿 + 12 文件 12/12 全收口（8 文件放量 + cli/clipboard 复判归因 + 10 杀手测试）+ worker.rs 113/113 全判闭合（48 caught + 21 挂起检出 + 44 MISSED 登记移交）+ 软 Gherkin 五件套重建与 27 feature 全绿守恒 1409 + CRAP 锚 REG(cov=1)=38 恒等 + DRY 净增 0 + 全量九目标复跑全绿 + pristine cmp 零产品改动）**
> 会话：six-pack-hardender-20261226-2（上游交接 = hardender 20261226 handoff 恢复指南 + 操作者 chat 指令「执行 six-pack/hardender，自行决策解决遗留问题，参考 libtorrent2.1.x；不并发、不后台；遗留问题 CHAT 详述；完成后 complete 并复制产物到 download/」）
> 环境：新沙箱第 6 次原样重建。rustup 1.29.4 经 **rsproxy**（rustup-init 实测 7.5MB/s 全场最快，HTTP 200 直链 dist 路径）前台装入；钉版 **nightly-2026-12-20**（rustc 1.103.0-nightly **1e69bab43cb8** 逐字恒等）经 **TUNA dated 清单**核验装入（`dist/2026-12-20/channel-rust-nightly.toml` 200 + pkg.rust version/commit 核验后 `toolchain install --profile minimal -c rustfmt -c clippy -c llvm-tools-preview`）；default=钉版、stable 装后即卸；cargo config = **aliyun sparse** registry + 紧凑 rustflags `["-Zunstable-options","-Clinker-features=+lld"]` + git-fetch-with-cli；rust-lld 桥 `~/.local/bin/ld.lld`；llvm-profdata/llvm-cov 23.1.8 符号链接在位；符号链接 `/home/z/swarm-ezr2` 已建（软 Gherkin stamp feature_path 复用桥 + CRAP 物理路径构建）。工具：cargo-mutants **27.1.0** + cargo-llvm-cov **0.9.4**（GitHub expanded_assets 实名→直链）+ bb **1.13.232**（`.tools/bin/bb`）+ PMD **7.30.0**（zip testzip OK，java 21 预装）+ APS clone + **双 patch apply**（parser/dry-checker 探针过）+ venv QA 依赖补装（pyte/torf/bencodepy/libtorrent==2.1.3 wheel 经 aliyun pip）。顺序执行不并发、全程前台。

## ⚡ 恢复指南（下一 hardender 会话先读本节）

### 唯一遗留待办：worker.rs 44 点 MISSED 杀灭（覆盖缺口，非等价）

权威账本 = `project/interim/mutants/worker/final-verdicts.json`（113 点全判：48 caught / 21 timeout 挂起检出 / 44 missed）+ `judged-all.txt` + chunk 日志 45 份。44 点全部为**真覆盖缺口**（supervisor::tests 宽面 51 测试全跑通后仍存活），按语义分组杀灭配方如下（测试落点 = `src/engine/supervisor/mod.rs` 的 tests mod 尾部——harness（mock_server/spec_for/launch_spec/wait_download_done）在彼处；每点一测一靶，追加后 `cargo mutants -F '<点位正则>' -- supervisor::tests` 定向收编）：

| 分组 | 点位 | 杀灭场景配方 |
|---|---|---|
| worker 主循环停止判定 | 41:32 `||→&&` | 仅 `net_stop.cancel()` 单臂取消（现有测试全走 task_stop 双臂同停），断言 worker 返回 Cancelled 且 conn 释放 |
| quota 边界 | 46:24 `>→==`、`>→>=` | quota_now 缩容至 ==id 与 <id 两态分别驱动空闲 worker 退出（`reconfigure_scale_down` 族可扩） |
| probe 段 BadRange | 62:65 `==→!=`、78:38/45 guard | 构造 planner 把 (Response, ep) first 分配到 from≠0 段 → 断言 Fault::BadRange("probe segment no longer starts at 0") |
| refused 上限分流 | 124:65 `||→&&` | refused 错误 + others>0 + reroute_guard 未热 + host cap 命中 → 断言 drop_conn 后 Ok(()) |
| retire 触发 | 134 link_dead 臂 | link_dead 错误注入（现有 speed_evict 类 fixture 可扩） |
| 重试计数族 | 145:38 `>→>=`、159:29 `>→<`、163:26 `+=→*=/-=`、164:29 `>→==/>→>=`、165:75 `>→==/>→>=` | MAX_RETRIES 边界（failures 恰等/越界两态）+ received 进度重置（两次失败间 conn_bytes 增量断言）；slow_first_fail_server 可复用 |
| ep_reroute | 214:5 fn→()、218:20 `!=→==` | ep watch 通道变更后 receive 走 Gate::Ep → Lost（`reconfigure_socks5_proxy_reroutes_existing_connections` 可扩） |
| request 分流守卫族 | 254:31 delete!、257:24 `==→!=`、270:16/273:16/276:16/283:16 guard→false、295:30 `||→&&` | mock server 构造四形态响应头：per_node_etag（200+etag 无 RANGES）、copy_by_digest（digest 头齐备）、RANGES_YES+same_file、other_version——断言 RangesUnavailable/FileChanged 分类（§110 协议锚） |
| receive 门族 | 404:42 `&&→||`、404:79 `!=→==`、409:40-52 族、411:52、416:39-73 族 | quota shrink 命中 Halt::Quota（acquire 挂起态缩容）；keep_reading = whole ∧ ranges≠YES 两态；claim 矩形（Granted(n<want) 退款断言） |
| receive 计账族 | 428:22 ×3、429:33 ×2、431:34-44 ×4、437:31、439:38 | pace.received 累计与 500ms 检查窗边界（note_best/should_shed 触发）；out.next() 与 claim(at+n) 对位 |
| receive 收尾族 | 466:34/45/51/54、471:21 true | ended/complete 双态：complete 时 `body.chunk()` 补读臂（ended=false 且 out.pos≥to）；ended=true 错误路径 ShortBody |

处置纪律：先按配方写测试（双向断言，§127），再 `-F` 定向收编；**禁止**把 MISSED 登记为等价（本轮已实证「伪等价推翻」教训，见 notes/testing.md 20261226-2 节）；收敛后全量九目标复跑按本文件「对账口径」新数字对账（杀手测试入 mod.rs 会再增 bin ezr 与 g_live 计数）。

### 已保存的中间产物（宪法第三章条款：随 complete 打包进归档）
- `project/interim/mutants/worker/final-verdicts.json`：**worker.rs 113 点权威判定并集**（48/21/44）+ judged-all.txt + sweep-known.json。
- `project/interim/mutants/{stop,stop-wide,stop-kill,persist,persist-kill,popups,popups2,consistency,help,help-kill,about,about-kill,sidecar,sidecar-kill,pieces}/`：12 文件各段账本（judged-all/caught/missed）。
- `project/interim/mutants/{cli-r2,clipboard-r2,bt-tree,bt-tree-kill,cli,clipboard,sizefmt,error}/`：历史账本沿袭。
- `project/interim/aps-soft/`：软 Gherkin 五件套（schema/runtime/generator/adapter/drive.py）+ 27 feature IR 与 report 快照（复现：`python3 drive.py /home/z/swarm-ezr2/project/features/<stem>.feature .work/tmp/aps-soft-work/<stem>`，bb 与 APS 仓须先按环境段重建）。
- `project/interim/{mut_chunk.sh,worker_one.sh}`：分块 runner + 单点判定 runner（worker_one.sh 每点独立调用即时抄录，SIGTERM 零丢失）。
- `project/interim/logs/`：基线九项 + 12 文件 + worker 45 份 chunk 日志 + final 复跑日志。

### 续作步骤（按序）
1. 环境探针：`export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH" RUSTUP_TOOLCHAIN=nightly-2026-12-20 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0`；缺啥按本文件环境段重建（.tools/ 不随归档流转）。
2. 基线复核：bin ezr **1484P**、g_live **1040P**（+44 点杀手测试入库后数字再变，按当轮实测对账）。
3. 按 worker 44 点配方表写杀手测试 → 定向收编 → 收敛判据 = final-verdicts.json 中 missed 清零（timeout=挂起检出保留）。
4. 收敛后 `bin/swarm complete` 移交 six-pack/QA。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 + BT 引擎 + TUI + libtorrent crate 协议核心）。需求权威 = `mission.md` + `mission/phase-01..05.md`；ezr 不做旧版本兼容。
- ezr-demo：仓内演示原型（永久豁免六包各角色）。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| 历轮至 hardender（20261226） | 规格三层 + 产品全量实现 + libtorrent crate + 修复族 + 测试 + arch_check 26 + 属性 17 + dk5/ezr-proxy/textfield/tfk3 变异收口 + bt_tree 116/116 + 宪法增补条款 | 已交付（归档沿袭） | 上轮口径 |
| **hardender（本轮 20261226-2）** | ①环境第 6 次重建全留证；②基线九项全绿（bin ezr 1474P 起点）；③pristine 180 文件备份；④12 文件 12/12 全收口（cli 2/2 面伪信号归因、clipboard 4/4 +3 杀手、stop 6/6 +1 杀手+1 unviable、persist 6/6 +2 杀手、popups 7=6+1 等价、consistency 7=6+1 unviable、help 7/7 +1 杀手、about 8/8 +2 杀手、sidecar 9=3+4 unviable+2 杀手、pieces 11=10+1 等价）；⑤worker.rs 113/113 全判（48 caught + 21 挂起检出 + 44 MISSED 配方表移交）；⑥软 Gherkin 五件套重建 + 27 feature 全绿守恒 1409；⑦CRAP 锚 REG(cov=1)=38 恒等 + DRY 双扫 110→110 净增 0；⑧10 个杀手测试入库（clipboard 3/stop 1/persist 1/help 1/about 2/sidecar 2，共 +35 行，零产品逻辑改动）；⑨等价落账 2 条（popups/pieces `<→<=` 边界空转） | **主体交付**（worker 44 点杀手测试移交，见恢复指南） | 见「验证证据」表 |

### 遗留受限项（当前有效）
- 沿袭上轮全部受限登记（QA-PL-02 等七项验收边界、choker reject 未实现、沙箱 4G×2 核前台窗口、.work/ 逐会话重建）。
- **本轮新增**：worker.rs 44 点 MISSED 为真覆盖缺口（非等价），杀手测试需 supervisor::tests harness 级场景工程（约 11 组配方，见恢复指南表）——本轮会话预算优先保障 SKILL 最终验证序列全序执行，44 点按宪法「部分完成时的中间产物保存」条款登记移交；timeout 21 点 = 挂起检出（200-300s 窗口 vs 套件裸 97s，≥2× 套件时长，§85 timeout≠survivor），无需处置。
- CRAP ACTIONABLE=417（comp>6 补覆盖数学不可达族 + 真实可修族并存，锚口径 REG(cov=1)=38 恒等；ACTIONABLE 绝对数随代码演进而非回归信号，回归判定锚 = REG(cov=1) 恒等 + 逐函数 CRAP 锚）。

### 实现定义值登记
- 沿袭 architect 轮登记；本轮产品逻辑零改动，仅 6 文件文件尾追加测试（pristine cmp 证明，见验证证据）。

## 二、当前产出情况

### 本会话产物清单
- `project/ezr/src/app/clipboard.rs`：+3 杀手测试（last_copied 正例 / OSC52 stdout 子进程探针 / child helper）。
- `project/ezr/src/engine/supervisor/download/stop.rs`：+1 杀手测试（stop_tok_tests mod，cancel→stopped 轮询可见性双向断言）。
- `project/ezr/src/model/persist.rs`：+1 杀手测试（save_json_atomic 首写落盘 + 内容变更重写双向断言）。
- `project/ezr/src/ui/help.rs`：+1 行位杀手测试（标题→首内容行间距=2，`+→*`/`+→-` 双杀）。
- `project/ezr/src/ui/about.rs`：+2 杀手测试（版本行距标题 3 行 / 零高守卫 24×2 极小端）。
- `project/ezr/src/model/sidecar.rs`：+2 杀手测试（stamp 域 reflect / remove 落盘删除）。
- `project/notes/mutation-equivalences.md`：+1 节 2 条等价论证（popups/pieces `<→<=` 边界空转，各附失效条件）。
- `project/notes/testing.md`：+1 节 8 条经验（滤选面核命中数 / stdout 子进程探针 / SIGTERM 账本恢复 / 共享 target 陈旧二进制 / row_strings 空格续位 / 零面积守卫伪等价推翻 / PMD 文本形态计数 / 软 Gherkin 五件套实测）。
- `project/interim/`：worker 113 点终账 + 12 文件全账本 + aps-soft 五件套 + 45 份日志 + 双 runner。
- 提交：`6f94c32`（工作区零未提交残留）。

### 验证证据（本轮）
| 验证项 | 结果 | 命令（project/ezr 下；env 见环境段） |
|---|---|---|
| fmt / clippy / arch_check | 0 差异 / 0 警告（--all-targets）/ 26 条全过 | cargo fmt --all -- --check；cargo clippy --all-targets；bash scripts/arch_check.sh |
| 全量九目标 | **3228P/0F**：libtorrent lib 602P/4I + hardening_protocol 18P + bin ezr **1484P**（374.43s；=1474+10 杀手）+ ezr-fixture 46P + ezr-mktorrent 6P + ezr-proxy 26P + hardening_g_live **1040P**（242.58s；=1022+11+7 挂载双计）+ hardening_g_main 2P + hardening_g_proxy 4P | 逐目标 cargo test（日志 interim/logs/final-*.log 与 run-*.log） |
| 属性测试 | 17P/0F ×3 连绿 | cargo test -p libtorrent --lib property_tests |
| mutants --list | **5980 恒等**（10 杀手测试入库后复验） | cargo mutants --list |
| 变异·12 文件 | **12/12 全收口**：sizefmt 5/5、error 6/6、cli 2/2（面伪信号归因）、clipboard 4/4、stop 6/6（5+1 杀手+1 unviable）、persist 6/6（4+2 杀手）、popups 7=6+1 等价、consistency 7=6+1 unviable、help 7/7（6+1 杀手）、about 8/8（6+2 杀手）、sidecar 9=3+4 unviable+2 杀手、pieces 11=10+1 等价 | runner 分块（interim/logs/） |
| 变异·worker.rs 宽面 | **113/113 全判对账零缺口**：48 caught + 21 timeout 挂起检出 + 44 MISSED 登记移交（final-verdicts.json）；SIGTERM 散佚 25 点经 worker-rj 预置 -E 账本 + 单点 -F 一次一判确定性恢复 | mut_chunk.sh 分块 + worker_one.sh |
| 软 Gherkin | 五件套重建；哨兵探针 SkippedScen=8/SkippedMut=32 复用生效；27 feature 全绿：**exec 724 + reuse 685 = 1409 锚恒等**，Survived=0/Errors=0；双格差分探针 rc=2、基线零差分 rc=0；跑完 `git checkout -- project/features/` 字节原样 | python3 drive.py <feature> <work>（§91 契约，复现见 interim/aps-soft） |
| CRAP 直采 | 插桩管线（cov-target + LLVM_PROFILE_FILE + profdata merge + lcov + filter_lcov.py + crap_calc.py）；行覆盖 81.3%（44126/54260）；**REG(cov=1)=38 锚恒等**；ACTIONABLE 417 | .work/tmp/crap/ 流水（复现命令见下） |
| DRY | PMD cpd -l rust --minimum-tokens 70，src-only 双扫（git archive HEAD 前置态 vs 工作树）**110→110 净增 0 组**（形状四元组集合差 0；上轮登记 109 系 HEAD 演进漂移，§93 先实测勿硬凑） | interim/logs/…（dry-pre/post.csv 在 .work/tmp） |
| pristine cmp | `diff -rq pristine/src src` **应且仅应 6 文件 diff**（clipboard/stop/persist/sidecar/about/help——全部为文件尾追加杀手测试） | diff -rq（本轮实测输出见会话留证） |
| 镜像三轴 | rsproxy rustup-init 7.5MB/s 全场最快（HTTP 200）；TUNA dated 清单 200 + commit 1e69bab43cb8 逐字恒等 | curl 实测（环境段） |

### 本地验证命令清单（最终序列，按序）
1. 语言变异：12 文件已收口；worker.rs 44 点按恢复指南配方表续作（`mkdir -p .work/tmp/mutants/<名>/mutants.out && bash .work/tmp/mut_chunk.sh <名> <src路径> ezr <面> <块>` 或单点 `worker_one.sh`）。
2. 软 Gherkin 变异：五件套在 `project/interim/aps-soft/`（复制回 `.work/tmp/aps-soft/`），`python3 drive.py /home/z/swarm-ezr2/project/features/<stem>.feature <work>`；跑完 `git checkout -- project/features/`。
3. CRAP：`RUSTFLAGS="-C instrument-coverage" cargo test --bin ezr --no-run --target-dir <独立目录>` → `LLVM_PROFILE_FILE=<dir>/%p-%m.profraw` 直跑测试二进制 → `llvm-profdata merge -sparse` → `llvm-cov export --format=lcov` → `scripts/filter_lcov.py` → `crap_calc.py <lcov> <src_root>`（**必须经物理路径 /home/z/my-project/swarm-ezr2 构建**，filter keep_prefixes 是断言几何）。
4. DRY：`pmd cpd --dir project/ezr/src --language rust --minimum-tokens 70`（组计数 = `grep -c '^Found a'`，文本形态非 CSV）；对账用 git archive HEAD 前置态双扫。
5. 全量九目标（bin ezr **1484P**、g_live **1040P**，44 点杀手入库后按当轮实测对账）+ 属性 ×3 + fmt/clippy/arch_check + pristine cmp（仅杀手测试文件允许 diff）。

### 对账口径
- 基线九项与 handoff 20261226 数字逐字恒等（bin ezr 起点 1474P、g_live 起点 1033P[1022+11 挂载]）；本轮收口后 bin ezr 1484P（+10 杀手）、g_live 1040P（+7 挂载，help/about 不在 g_live 挂载面）；3228P = 602+18+1484+46+6+26+1040+2+4 复算自洽。
- 12 文件账：17 点（上轮）+ 61 点（本轮 8 文件）+ 6 点（cli/clipboard 复判）= 84 点全判；caught 76 + unviable 6 + 等价 2 = 84；非等价存活 0。
- worker 账：113 = 48 caught + 21 timeout（挂起检出）+ 44 MISSED（登记移交，配方表 11 组）；非等价存活**暂不为 0**——44 点为诚实覆盖缺口，不冒充等价。
- 软 Gherkin：1409 = exec 724 + reuse 685（锚 1409 逐字恒等；27 manifest mutation_count 总和 1409 复算自洽）。
- CRAP/DRY：REG(cov=1)=38 锚恒等；DRY 前置态 110 = 后置态 110 净增 0。

### 待办与待批
- 唯一遗留：worker.rs 44 点 MISSED 杀灭（配方表见恢复指南；无待批事项——按 §90 覆盖缺口登记是既定纪律，无需操作者裁决）。
- 无其他待办。QA 套件（six-pack/QA）尚未运行——移交建议见下。

### 移交建议
- 续跑 `bin/swarm begin six-pack/hardender`（上游交接 = 本文件），按恢复指南 1→4 完成 44 点收口后再 complete；或经操作者裁决直接 `bin/swarm begin six-pack/QA`（44 点缺口已如实登记，QA 可并行知悉）。
