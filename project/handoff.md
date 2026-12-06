# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/hardender（20261206 变异加固 + 角色遗留清理轮）——已完成**
> 路径：specifier ✓ → coder ✓ → cleaner ✓ → architect ✓ → hardender ✓ → QA ✓ → coder（修改任务三 bug 修复轮）✓ → coder（BT 勾选分块视图修复轮）✓ → coder（HTTP 并发热调收敛轮）✓ → cleaner（chunk_done 收敛轮）✓ → architect（遗留清理轮）✓ → architect（测试基建迁移轮）✓ → hardender（20261205 变异加固轮）✓ → **hardender（本轮，⑨⑩遗留清理 + R7/R8 收口）** ✓
> 会话：six-pack-hardender-20261206（上游交接 = handoff.md 历史总账 + 操作者 chat 指令「执行 six-pack/hardender，清理所有属于本角色的遗留和待办；全程前台串行，不并发不后台；ezr 不做旧版本兼容；如有不得不产生的待办与遗留须在 CHAT 详述」）
> 环境：nightly 1.102.0-nightly（61893d563；rust-toolchain.toml 钉定；rustup dist = TUNA 前台装齐，rsproxy dist 清单第 5 次 NoSuchKey）+ rsproxy sparse registry；工具链 PATH 注入 `export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH"`、构建统一 `CARGO_INCREMENTAL=0` + `CARGO_PROFILE_DEV_DEBUG=0` + `CARGO_PROFILE_TEST_DEBUG=0`、lld 桥 `~/.local/bin/ld.lld` + config rustflags fuse-ld=lld；工具装机 = cargo-mutants 27.1.0（gh-proxy 预编译直链）+ cargo-llvm-cov 0.9.3（gh-proxy 预编译直链）+ PMD 7.29.0（gh-proxy 直链实名 `pmd-dist-7.29.0-bin.zip`，testzip 验整，`.tools/pmd-bin-7.29.0`）+ bb 1.13.230（gh-proxy static，`.tools/bin/bb`）+ APS 仓库（gh-proxy clone + 授权 patch 干净应用，bb test 51 assertions 全绿）
> 本轮产品面改动 = **纯测试面**：唯一差异 `src/engine/supervisor/mod.rs`（+392/−12：4 个 gapk 加固测试 + gapk helpers + read_range_header 共享提取——mock_server 机械等价重构，bin 1442/g_live 1027 全量复跑证零回归）；pristine 逐文件 cmp 其余全树字节恒等；产品行为零变化

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器。需求权威 = `mission.md`（v1.68）+ `mission/phase-05.md`（v1.6）+ `mission/phase-01.md`；ezr 不做旧版本兼容沿袭（操作者重申）。
- 本轮任务（操作者指令）：执行 six-pack/hardender 并清理所有属于本角色的遗留和待办（⑨覆盖缺口 10 格 / R7/R8 未判位点 / ⑩软 Gherkin 执行层重建 + 348 漂移格）。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| （历轮至 hardender 变异加固轮 20261205） | 规格三层 + 产品端实现 + 变异加固 + 四轮 bug 修复 + 测试基建迁移 + 20261205 差分变异 263 体 | 已交付 | bin 1438P/0F + 3 集成目标全绿 + clippy 0 + arch_check 20 规则 + CPD 244（历轮 handoff 归档） |
| **hardender 遗留清理轮（本轮，20261206）** | ⑨十格收口（6 杀 + 4 等价）+ R7/R8 94 位点全判（manifest 精确重构）+ 宽面确认（42 假幸存捕获）+ ⑩执行层重建与 348 漂移格收口 + 4 个 gapk 加固测试 + DRY 归零 | 已交付 | bin **1442P**/0F（+4 gapk）+ g_live **1027P**（+4 收编）+ 89P/2P/15P/2P/1P + clippy 0 + fmt 无 diff + arch_check 全过 + CPD **244 恒等**（一个克隆族缩小为净改进）+ CRAP 复核 0.8333/9.38 ≈ 登记 0.8316/9.39（missed 行集恒等）+ 软 Gherkin 348 全杀/0 幸存/17 过滤精确 |

### 遗留受限项（当前有效）
- **①13-http-turbo PTY runner 欠账（沿袭，移交首位）**：20 场景 runner 构建归下一会话首位（判据 qa/13 v1.3 全文 + features/13 v1.67）。
- **②CPD 存量口径（沿袭恒等）**：总数 244 = 产品侧 + 测试 fixture 侧——本轮 CPD 实测 244 恒等（gapk +4 克隆经 helper 提取归零，(20,161)→(12,93) 克隆族缩小为净改进），口径不变。
- **③测试基建迁移**：已销项（上游 architect 轮）。
- **④单流降级路径不感知代理热切（沿袭）**：不变，实际影响面 ≈ 0。
- **⑤QA-MT-03 的「暂停→恢复」绕过手法已过时（沿袭）**：归 specifier 轮按需处理。
- **⑥handoff 总账自洽纪律（沿袭有效）**：后续会话 handoff 总账数字必须能从分项明细复算自洽。
- **⑦supervise comp=9 / worker 退场区 CRAP（本轮复核后维持登记）**：llvm-cov 全 bin 实测 supervise 行覆盖 0.8333（仅 DA 行口径；未命中 633/647/673-692 = set-empty dead-end 错误臂，与登记行集恒等）→ CRAP = 81×(1−cov)³+9 ≈ **9.38**（登记口径 9.39/9.01；均 ≥ comp=9 数学下界 >6）→ 维持「调度核心连贯单元、拆分引入 7 参链违反参数链纪律」不拆登记；take_id 720-729 DA 行 100% 覆盖。
- **⑧测试 fixture 克隆深收敛（沿袭，维持移交）**：supervisor::tests mock_server 富 fixture canonical 化需参数化设计 + 全量回归面，按 handoff 原建议归后续 cleaner/hardender 按需单独立轮（本轮仅完成 read_range_header 机械共享提取，未动参数化面）。
- **⑪变异真幸存 6 体（本轮新增登记，移交）**：见四要素④清单与「待办与待批」——全部位于 R8 上游 manifest 之外的 bonus 区（download.rs 190/312/336），manifest（94 位点）内零非等价存活。

### 实现定义值登记（累计覆盖为最新全量）
- D95–D107 沿袭有效（操作者否决窗口开放）。**本轮无新增 D 值**：变异加固属测试面补强，产品行为零改动。

## 二、当前产出情况

### 本会话产物清单（20261206 hardender 遗留清理轮）
1. **⑨覆盖缺口十格收口**：4 个 gapk 加固测试落 `src/engine/supervisor/mod.rs` 的 supervisor::tests（gapk_ 前缀，一测一靶）：
   - `gapk_refused_cap_exit_shrinks_conns_while_others_work`（杀 worker.rs:145:38 `>`→`==`/`<` + download.rs:138:9 guard→true）；
   - `gapk_fatal_fault_marks_conn_retrying_with_reason`（杀 worker.rs:134:24 delete !——FileChanged 经 x-oss-hash 失配触发，断言致命错误非取消必须标 Retrying(原因)）；
   - `gapk_worker_exit_mid_download_recovers_to_cap`（杀 download.rs:630:22 `<`→`==`/`>`——配额舞步 2→1→2 断言收敛门回补）；
   - `gapk_proxy_configured_workers_use_ep_snapshot`（杀 download.rs:122:9 ep_snapshot→Default——首字节延迟 200ms 服务模式使 Ep-gate 突变体确定性停摆）。
   - 等价论证 4 则（失效条件见四要素④）：worker.rs:41:32（门=快路径死差异）、worker.rs:124:65（分歧不可达：seg[1..] 进度 ⟹ RANGES_YES ⟹ 200 走 RangesUnavailable 非 NoRanges）、download.rs:630:37（ghost spawn 不可见）、download.rs:630:22 `<=`（内层 while 重新守卫=死差异）。
2. **R7/R8 manifest 重构与全判**：上游 manifest 为会话级丢失——按位点数精确重构（worker.rs 13-182 = 35 位点对齐「R7 5/35 判」；download.rs 105-260 + 578-730 = 59 位点对齐「R8 9/60 判」）。94 位点全判：caught 37 + timeout（hang-kill）11 + 快面 MISSED 52 → 宽面（全 supervisor::tests）确认捕获 42 假幸存 → manifest 内**零非等价存活**。快面 = supervisor::tests --skip 慢测 17 项（face 87s→31s），分块前台 tee 落盘（每块 ≤570s，-F 未判定行号圈定防重跑空转）。
3. **⑩软 Gherkin 执行层重建与收口**：四件套落 `.work/tmp/aps/`（generator.py 嵌 IR entry + metadata/slug、adapter.py NDJSON 差分定位单格、drive.py parse→generate→baseline→mutator --level soft --equivalence-filter --json），closed-先拒定案语义（20261121 二分定案）；symlink 桥接 /home/z/swarm-ezr2。22 feature 收口账：**漂移 348 格全杀**（config-template 152 / http-turbo 62 / persistence 66 / ui-pieces 22 / resume-sidecar 18 / add-task 10 / reload-config 10 / bt-engine 3 / retry-backoff 2 / ui-conns 2 / download-engine 1）+ 11 feature 全复用守恒（executed=0）+ **FilteredEquivalents 17 精确消耗**（retry 6 / modify-task 4 / ui-conns 3 / slots 2 / named 1 / cmd 1）+ Survived=0 / Errors=0；跑完 `git checkout -- project/features/` 恢复字节原样（git status 干净）。
4. **DRY 归零**：gapk 引入的 +4 克隆（done-pump 循环同形 / 206+流式体双份 / Range 头解析第三份拷贝）经 `gapk_serve_range` + `gapk_wait_done` 本地 helper 与 `read_range_header` 共享提取（mock_server 机械等价重构）归零；CPD 244 恒等，(20,161)→(12,93) 克隆族缩小为净改进。
5. **CRAP 复核（⑦）**：instrument-coverage 手工管线（插桩构建 → 全 bin 1442 测试 → merge/export lcov → crap_calc）；supervise 区行覆盖 0.8333（仅 DA 行口径——含注释行的行号分母会误判 0.6504）、missed 行集 {633,647,673-692} 与登记恒等、take_id 720-729 DA 行 100% → 维持登记。
6. **经验沉淀**：notes/testing.md（⑨收口实录 + fixture 三坑 + 快面/宽面并集判据 + 软 Gherkin 重建实录含 rows 列名陷阱与退役空场景 + CRAP DA-行口径 + DRY 归零路径）+ notes/environment.md（镜像复测 + 资产名漂移 + 分块变异台账协议 + 磁盘预算）+ INDEX.md 同步。

### 验证证据
| 验证项 | 结果 | 命令（cwd = project/ezr，前台串行，CARGO_INCREMENTAL=0 + DEV/TEST_DEBUG=0） |
|---|---|---|
| clippy --all-targets | 零警告 | `cargo clippy --all-targets` |
| rustfmt | 无 diff | `cargo fmt --check` |
| 产品 bin 全量单测 | **1442P / 0F**（1438 基线 + 4 gapk） | `cargo test --bin ezr` |
| 属性测试独立命令 | **89P / 0F** | `cargo test --bin ezr -- property_tests` |
| 引擎级 TDD 双测 | 2P | `cargo test --bin ezr -- regrow_converges can_grow_mirrors` |
| ezr-proxy bin 自身测试 | 15P / 0F | `cargo test --bin ezr-proxy` |
| hardening_g_live | **1027P / 0F**（1023 + 4 收编自洽） | `cargo test --test hardening_g_live` |
| hardening_g_main | 2P / 0F | `cargo test --test hardening_g_main` |
| hardening_g_proxy | 1P / 0F | `cargo test --test hardening_g_proxy` |
| 架构边界 | 20 规则全过 | `bash scripts/arch_check.sh` |
| DRY | **244 组（与基线恒等）** | `.tools/pmd-bin-7.29.0/bin/pmd cpd --dir src --language rust --minimum-tokens 70`（EXIT=4 属正常） |
| CRAP | supervise 0.8333/9.38 ≈ 登记 0.8316/9.39，missed 行集恒等；take_id 100% | 见四要素② |
| 变异账目 | manifest 94 位点全判，manifest 内非等价存活 0 | 见四要素②复现方法 |
| 软 Gherkin | 漂移 348 全杀 / 复用守恒 / 过滤 17 精确 | 见四要素②复现方法 |
| pristine 零改动 | 仅 mod.rs 测试面差异（+392/−12） | `diff -rq project/ezr .work/tmp/pristine-ezr`（会话级） |
| feature 字节原样 | git status project/features/ 干净 | mutator 回写后 `git checkout --` 恢复 |

### 对账口径
- bin：1438 → **1442**（+4 = gapk 四测试）；g_live：1023 → **1027**（同 4 格收编，双计数自洽）。
- 软 Gherkin：漂移 348 格 = 11 feature 分项和（152+62+66+22+18+10+10+3+2+2+1）✓ 复算自洽；FilteredEquivalents 17 = 6+4+3+2+1+1 ✓。
- CPD：244 恒等（gapk +4 经 helper 提取归零；形状新增 0、(20,161)→(12,93) 缩小）。
- 变异：manifest 94 = 35 + 59 ✓；宽面确认后 manifest 内非等价存活 0。
- 产品行为面：**零行为变化**（pristine cmp 仅 mod.rs 测试面）。

### 待办与待批（未决项）
- **⑪变异真幸存 6 体（移交，全部在 R8 上游 manifest 之外的 bonus 区 download.rs 190/312/336）**：
  1. 190:9 `learn_ranges→false/true` ×2 —— **判定：等价（死返回值）**：双调用点（worker.rs 266/284）均忽略返回值、副作用（compare_exchange + toast）完整保留——严格属等价论证，非存活缺口；
  2. 312:5 `direct_client→None/Some(Default)` ×2 —— 真幸存（弱观察面）：direct_client 与 fallback（shared.client）在 IP-literal 测试语料下行为恒同，分歧仅在 hostname+自定义 DNS 路径——杀灭配方 = 带 hostname 的 DNS 解析 fixture（BuiltinResolver 域），成本高、影响面小（池化参数差异）；
  3. 336:23 `first_try 重试守卫→false` + 336:49 `<`→`==`/`>`/`<=` ×3 —— 真幸存（弱观察面）：探针重试梯计数边界，行为差异 = 重试次数 ±1 与梯时长——杀灭配方 = 计数型探测 fixture（可数 transient 响应服务器统计请求次数断言梯长度）。
  4. **待批**：上述 2/3 两组（5 体）是否立项补杀（建议：随下一 hardender 轮顺带，或登记为「弱观察面真实存活」长期项——不影响 manifest 口径与产品行为）。
- **R7/R8 之外的沿袭待办**：①13-http-turbo PTY runner 构建（移交首位）；⑧Range-mock 深收敛；⑤qa/03 规程文字修订（归 specifier）。
- 提醒沿袭：USTC 对压测 IP 有 abuse 限速，外网对表前必须 curl 对照复测环境基线。

### 移交建议
- 下一会话优先级建议：13-http-turbo runner 构建轮（①首位欠账）→ ⑪真幸存 5 体补杀决策（操作者）→ ⑧Range-mock 深收敛轮 → 规格文字收口轮。
- 回归确认复用四要素①命令清单（bin 全量 + 属性 + 双测 + 3 集成目标 + proxy bin + arch_check + CPD；**bin 权威计数已更新为 1442、g_live 1027**）。
- 变异续跑口径：cargo-mutants `-j 1` + 共享 CARGO_TARGET_DIR + `--baseline skip -t 60` + `--iterate`（置于 `--` 前）+ 分块前台 tee 落盘 + ledger 并集 -F 圈定；快面幸存体必须宽面确认后才可入账。
- 测试支撑层入口 = `crate::tests::support` 沿袭；加固测试落 supervisor::tests（本轮 4 例先例，供 fixture 复用）。

---

## 附：交接四要素（SKILL 硬性要求）

### ①本地验证命令清单（按序）
```sh
cd project/ezr
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH"
export CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
cargo clippy --all-targets                               # 零警告
cargo fmt --check                                        # 无 diff
cargo test --bin ezr                                     # 1442P/0F
cargo test --bin ezr -- property_tests                   # 89P/0F（属性独立计数）
cargo test --bin ezr -- regrow_converges can_grow_mirrors  # 引擎级双测 2P
cargo test --bin ezr-proxy                               # 15P/0F
cargo test --test hardening_g_live                       # 1027P/0F
cargo test --test hardening_g_main                       # 2P/0F（真黑盒 CLI）
cargo test --test hardening_g_proxy                      # 1P/0F（黑盒 proxy serve）
cargo test --bin ezr -- gapk_                            # 4P/0F（⑨加固测试专项入口）
bash scripts/arch_check.sh                               # 20 规则全过
/home/z/my-project/swarm-ezr2/.tools/pmd-bin-7.29.0/bin/pmd cpd --dir src --language rust --minimum-tokens 70
                                                         # 244 组（EXIT=4 属正常）
```

### ②会话运行时产物位置与复现方法
- 变异账目：`.work/tmp/mut/`（r7-worker / r8-download / surv-confirm 各 mutants.out + 分块日志 `.work/tmp/logs/mut-*.log`）——会话级，complete 清理。复现（-j 1 + 共享 target 稳态口径 + ledger 分块）：
  ```sh
  export CARGO_TARGET_DIR=/home/z/my-project/swarm-ezr2/.work/tmp/mut-target
  cd project/ezr
  cargo mutants -f src/engine/supervisor/download/worker.rs -F 'src/engine/supervisor/download/worker.rs:(?:1[3-9]|[2-9][0-9]|1[0-7][0-9]|18[0-2]):' \
    -o ../../.work/tmp/mut/r7-worker -j 1 --no-shuffle --iterate --baseline skip -t 60 -C=--bin -C=ezr -- -- supervisor::tests
  # R8: -f src/engine/supervisor/download.rs -F '<105-260 区段>' -F '<578-730 区段>' -- supervisor::tests
  # 快面幸存体确认（宽面）：同 -o 换 face -- supervisor::tests（无 skip）+ -t 270
  ```
- gapk 定向杀灭复现（-t 60 窄面）：`cargo mutants -f <file> -F '^<file>:<行号区段>:' -o <out> -j 1 --no-shuffle --iterate --baseline skip -t 60 -C=--bin -C=ezr -- gapk_`。
- CRAP 复现：`RUSTFLAGS="-C instrument-coverage" cargo test --bin ezr --no-run --target-dir <cov>` → `LLVM_PROFILE_FILE=<cov>/prof/%p-%m.profraw <测试二进制>` → `llvm-profdata merge -sparse <prof> -o ezr.profdata`（llvm-profdata 在 nightly rustlib bin 目录，不在 ~/.cargo/bin）→ `llvm-cov export <bin> -instr-profile ezr.profdata -format lcov | awk '/^SF:/{keep=index($0,"/project/ezr/src/")>0} keep'` → `crap_calc.py <lcov> <src_root>`；supervise 区覆盖率按 DA 行口径取 578-699。
- 软 Gherkin 复现：`ln -sfn /home/z/my-project/swarm-ezr2 /home/z/swarm-ezr2`（manifest 钉路径兼容）→ 四件套 `.work/tmp/aps/`（generator.py/adapter.py/drive.py，契约见 notes/testing.md 20261206 条目）→ `python3 drive.py /home/z/swarm-ezr2/project/features/<name>.feature …` → reports 落 `.work/tmp/aps/reports/`；**跑完必须 git checkout -- project/features/ 恢复**（mutator 重写 stamp/manifest）。
- 工具装机（新沙箱复现）：rustup dist=TUNA（rsproxy dist 清单 NoSuchKey 沿袭；RUSTUP_DIST_SERVER=https://mirrors.tuna.tsinghua.edu.cn/rustup）+ cargo-mutants 27.1.0 / cargo-llvm-cov 0.9.3 gh-proxy 预编译直链落 ~/.cargo/bin（直调需子命令形态）+ PMD 7.29.0 gh-proxy 直链实名 `pmd-dist-7.29.0-bin.zip`（testzip 验整，.tools/pmd-bin-7.29.0）+ bb 1.13.230（gh-proxy static，.tools/bin/bb）+ APS clone（gh-proxy）后 apply project/qa/aps-mutator-equivalence-extension.patch（bb test 51 assertions 验证）+ lld 桥（rust-lld → ~/.local/bin/ld.lld + config rustflags fuse-ld=lld）。

### ③feature 注释块与差分复用注意事项
- 本轮零 feature/QA 文档改动（软跑后已 git checkout 恢复字节原样）：22 个 feature 自带 acceptance-mutation-manifest 全部沿袭有效，且**本轮全量软跑复现了复用守恒**（11 feature 全复用 + 11 漂移如实重执行）。
- **manifest feature_path 钉死旧沙箱路径**：新沙箱必须先 symlink 桥接（/home/z/swarm-ezr2 → 实际工作区）再调用 mutator；本轮 22 feature 在桥接下复用/重执行判据全部正常工作。
- mutator 每次运行把 stamp/manifest 写回 feature 文件——任何会话复跑后必须 `git checkout -- project/features/<name>.feature` 恢复（历轮账目保全纪律沿袭）。
- 变异加固轮的对账权威沿袭 = `cargo test --bin ezr` 单命令计数（**本轮起 1442**）+ 3 集成目标计数（g_live **1027** / g_main 2 / g_proxy 1）。

### ④等价突变体清单及失效条件（含移交清单）
- **历轮 17 项等价突变体清单沿袭有效**（20261205 四则 + 20261122 前 13 则）；本轮新增/改判 8 则（失效条件与回补触发）：
  1. **worker.rs:41:32 `||`→`&&`（stop 门=快路径死差异）**：worker 停止时的退出由 receive/retry-sleep 的 cancellable 内停观测与 arm-131 fatal 路径承载；循环顶重入窗口微秒级、release/claim 状态不入 sidecar（几何量 only）、conns 行由 stop_connections 清空。失效条件：receive_all/sleep 不再观测 stop、sidecar 开始持久化 worker-claim 状态、或 supervise 不再把 Cancelled 当 fatal-stopper → 须回补 cancel 时序断言。
  2. **worker.rs:124:65 `||`→`&&`（分歧不可达）**：divergence 前提 = seg[1..] 有进度 + w1 持有 + 故障 worker NoRanges；而 seg[1..] 字节只能来自 206（⟹ RANGES_YES）→ 后续 200 走 per_node/RangesUnavailable（重试梯）而非 NoRanges。失效条件：协议允许 worker 在不翻转 ranges 的 200 下收流、或探针体可喂非首段 → 须回补非首 worker NoRanges 场景。
  3. **download.rs:630:37 `&&`→`||`（ghost spawn 不可见）**：divergence = set.len()<cap 且 can_grow=false → assign 必 None → ghost 无 conn 行无字节无 I/O。失效条件：assign 在 can_grow=false 时仍可经 preempt-after 给段、或 spawn/exit 事件被观测 → 须回补 spawn 计数断言。
  4. **download.rs:630:22 `<`→`<=`（内层 while 重新守卫）**：外层门在 ==cap 时无独立动作。失效条件：内层 while 的 set.len()<cap 守卫被移除/修改 → 须回补。
  5. **download.rs:190:9 `learn_ranges→false/true`（死返回值）**：双调用点均忽略返回值、副作用完整。失效条件：出现使用返回值的调用点 → 直接转真突变体。
  6. **download.rs:609:29/53 `delete !`（初始 spawn 环冗余）**：初始 spawn 与 630 收敛门冗余（门按需补 spawn）、停止期额外 spawn 的 worker 经 gate/None 退出不可见。失效条件：初始环承担 630 门不具备的语义（如 probe-body worker 的 first 配对）→ 须回补。
  7. **worker.rs:145:38 `>`→`>=`（solo 相位 learning 残留窄窗）**：capped 仍要求 working ≥ cap ≥ 1，solo 相位 seen 提前计数的可观察面与 solo/多 worker 相位互斥。失效条件：协议允许 solo 失败后立即多 worker 且首失败即判 capped → 须回补时序断言。（注：该体最终由宽面既有测试捕获，登记为 caught——失效条件仅供回补参考。）
- **⑪真幸存 5 体移交（非等价、弱观察面，均在 bonus 区）**：download.rs:312:5 ×2（direct_client——杀灭配方：hostname+DNS 解析 fixture）、336:23（first_try 重试守卫——杀灭配方：计数型探测服务器断言梯长）、336:49 ×3（`<`→`==`/`>`/`<=`——同上梯计数边界）。回补触发：操作者立项补杀轮，或协议变更使探针梯时长成为可观察契约。
- **覆盖缺口 10 格（⑨）销项对账**：6 杀（145:38 ==/<、134:24、138:9→true、122:9、630:22 ==/>）+ 4 等价（41:32、124:65、630:37、630:22 <=）——与 20261205 handoff ④清单逐格对应，全部闭合。
