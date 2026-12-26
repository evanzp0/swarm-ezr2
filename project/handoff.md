# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/hardender（20261226 · 部分完成截断保存点）**
> 路径：specifier（20261221）✓ → coder 四轮 ✓ → cleaner（20261223）✓ → coder/cleaner/architect（20261224）✓ → hardender（20261224/24-2/24-3）✓ → hardender（20261225 待办②全收口+③部分）✓ → hardender（20261225-2 环境重建+bt_tree 61/116）✓ → **hardender（本轮 20261226：环境第 5 次重建 + 基线九项全绿恒等 + bt_tree 116/116 全收口（44 杀灭+2 等价）+ 11 杀手测试入库 + 12 文件放量 4/12（sizefmt/error 全杀，cli/clipboard 待杀手测试）+ 等价落账 2 条；其余因会话窗口截断移交，见「恢复指南」）**
> 会话：six-pack-hardender-20261226（上游交接 = hardender 20261225-2 handoff + 操作者 chat 指令「执行 six-pack/hardender，自行决策解决遗留问题，参考 libtorrent2.1.x；不并发、不前台/后台限制照旧；遗留问题在 CHAT 详述；完成后 complete 并复制产物到 download/」）
> 环境：新沙箱第 5 次原样重建。rustup 1.29.0 经 **aliyun**（rustup-init 实测 708ms/20.8MB 全场最快）前台装入；**stable 装后即卸**（default=钉版）；钉版 **nightly-2026-12-20**（rustc 1.103.0-nightly **1e69bab43cb8** 逐字恒等）经 **TUNA dated 清单**装入（`dist/2026-12-20/channel-rust-nightly.toml` 200+commit 核验后 `toolchain install --profile minimal -c rustfmt -c clippy -c llvm-tools-preview`）；cargo config = **aliyun sparse** registry + 紧凑 rustflags `["-Zunstable-options","-Clinker-features=+lld"]` + git-fetch-with-cli；rust-lld 桥 `~/.local/bin/ld.lld`（LLD 23.1.8）；llvm-profdata/llvm-cov 23.1.8 符号链接在位；符号链接 `/home/z/swarm-ezr2` 已建。工具：cargo-mutants **27.1.0** + cargo-llvm-cov **0.9.4**（GitHub 直连 expanded_assets 实名→直链下载，未走代理前缀）+ bb **1.13.232**（静态 tar 落 `.tools/bin/bb`）+ PMD **7.30.0**（zip testzip OK，java 21 沙箱预装）+ APS clone + **双 patch apply**（bb tasks 三任务探针过）。顺序执行不并发、全程前台。

## ⚡ 恢复指南（下一 hardender 会话先读本节）

### 已保存的中间产物（宪法第三章条款：随 complete 打包进归档）
- `project/interim/mutants/bt-tree/`：**bt_tree 权威账本**——`judged-all.txt`（116 条全判并集）+ `missed-union.txt`（本轮 45 MISSED 名单）+ mutants.out（chunk-13 轮账）。
- `project/interim/mutants/bt-tree-kill/`：**杀手复判账本**——mutants.out/caught.txt 21 + previously_caught.txt 25 + missed.txt 2（即两条等价体）；48 候选全判对账零缺口（-F 正则见下）。
- `project/interim/mutants/{cli,clipboard,sizefmt,error}/`：12 文件已跑 4 个的单文件账本（各含 judged-all.txt 与 mutants.out）。
- `project/interim/logs/`：基线九项日志（baseline-*.log，本轮重跑恒等）+ bt-tree chunk 3-13 日志 + bt-tree-kill 日志。
- `project/interim/mut_chunk.sh`：分块 runner（原样可用；**新账本先 `mkdir -p .work/tmp/mutants/<名>/mutants.out`**，runner 要求目录已存在）。
- 恢复时把 `project/interim/` 整体复制回 `.work/tmp/` 对应路径（mutants/、logs/；runner 放 `.work/tmp/`）。

### 续作步骤（按序）
1. 环境探针：`export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH" RUSTUP_TOOLCHAIN=nightly-2026-12-20`；缺啥按本文件环境段重建（.tools/ 不随归档流转，bb/PMD/APS/工具链需重建；镜像选型照环境段：rustup-init=aliyun、dated 钉版=TUNA）。
2. 基线复核（变异开工门槛）：**bin ezr 预期 1474P**（1463 + 本轮新增 11 杀手测试）——fmt/clippy 0 + 其余八目标恒等（602P/4I、18P、46P、6P、26P、1022P、2P、4P）+ 属性 17P×3 + arch_check 26 + `cargo mutants --list` **5980 恒等**（杀手测试只加测试不改产品码，点数不变）。
3. **cli.rs（2 点）+ clipboard.rs（4 点）杀手测试**：全部 MISSED（无测试覆盖信号）。突变体清单在账本 missed.txt；函数 = `App::add_cli_task`（12:9 fn→()、12:12 delete !）与 `App::copy_to_clipboard`/`copy_osc52`/`osc52_sequence`（5:9 fn→()、20:5 fn→()、28:5 →String::new()/"xyzzy"）。在各自文件尾 cfg(test) mod 追加杀手测试（**只在文件尾追加，行号零位移，--list 保持 5980**；一测一靶、双向断言），再对残留点 `-F` 定向复判（面用各自 `::<file>::tests`；注意 **-F/--file 路径基准 = 工作区根须带 src/ 前缀**）。
4. **12 文件剩余 8 个升序放量**（61 点）：stop(6, src/engine/supervisor/download/stop.rs, 无测试)/persist(6, model/persist.rs, 1 测试)/popups(7, app/popups.rs, 无测试)/consistency(7, model/consistency.rs, 7 测试)/help(7, ui/help.rs)/about(8, ui/about.rs)/sidecar(9, model/sidecar.rs, 11 测试)/pieces(11, app/pieces.rs, mod tests 存在)。跑法：`mkdir -p .work/tmp/mutants/<账本名>/mutants.out && bash .work/tmp/mut_chunk.sh <账本名> <src下路径> ezr <面滤选> 1`；面滤选建议 `<模块>::tests` 形态（如 `consistency::tests`、`app::pieces::tests`——**pieces 有 app/ui 两同名 mod，必须用 `app::pieces::tests` 精确面**）；全 MISSED 文件按第 3 步处置；慢面文件加 MUT_TIMEOUT 沿袭 notes。
5. 待办③a worker.rs 宽面重建（113 点 × ~97s，`-- "supervisor::tests"`，MUT_TIMEOUT=120，从零）。
6. 待办④ 软 Gherkin 四件套按 notes/testing.md §91 契约重建 → 哨兵单 feature 探针 → 27 feature 复跑（跑完 `git checkout -- project/features/`）。
7. 待办⑤⑥⑦⑧：CRAP 锚 38 直采（物理路径构建 + filter_lcov.py + crap_calc.py）/ DRY src-only 锚（前置态实测）/ 全量九目标复跑（bin ezr 预期 1474P）/ pristine cmp 零改动（pristine 在 `.work/tmp/pristine/`，丢失则 `cp -a` 重建后 cmp；**注意本轮 bt_tree.rs 已有合法新增（杀手测试），cmp 应且仅应显示该文件 diff**）。
8. 全部收敛后移交 six-pack/QA。

### 本轮决策记录（供下游理解账目口径）
- **12 文件清单系自行重建**（历轮 handoff 被重写、待办③原清单不可恢复）：口径 = `cargo mutants --list` 中**未收口文件按点数升序**，排除已完成 textfield.rs/bt_tree.rs 与单列的 worker.rs，取前 12：cli(2)/clipboard(4)/sizefmt(5)/error(6)/stop(6)/persist(6)/popups(7)/consistency(7)/help(7)/about(8)/sidecar(9)/pieces(11)，合计 78 点。下游若找到原待办③清单，以原清单为准替换并记 notes。
- **bt_tree 直接上权威杀手面 `-- app::bt_dialog`**（沿袭 20261225-2 决策）+ MISSED 处置面 `-- bt_tree`（杀手测试落文件尾 tests mod）。
- **专用 CARGO_TARGET_DIR=$SW/.work/tmp/mutants-target** + 每块 rm scratch + touch 被测文件（runner 内置）。
- **bt_tree 45 MISSED 的杀灭机制逐点推演后一轮写入 11 杀手测试**（未逐点人工三态实证，以 -F 工具复判 48/48 为正式账——46 caught 实证杀灭力；2 等价落账 notes/mutation-equivalences.md）。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 + BT 引擎 + TUI + libtorrent crate 协议核心）。需求权威 = `mission.md` + `mission/phase-01..05.md`；ezr 不做旧版本兼容。
- ezr-demo：仓内演示原型（永久豁免六包各角色）。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| 历轮至 hardender（20261225-2） | 规格三层 + 产品全量实现 + libtorrent crate + 修复族 + 测试 + arch_check 26 + 属性 17 + dk5/ezr-proxy/textfield 变异收口 + tfk3 等价落账 + bt_tree 61/116 + 宪法增补条款 | 已交付（归档沿袭） | 上轮口径 |
| **hardender（本轮 20261226）** | ①环境第 5 次重建全留证；②基线九项全绿恒等；③pristine 194 文件备份；④bt_tree 116/116 全收口 + 11 杀手测试入库（bt_tree.rs 文件尾，零位移）；⑤2 条等价论证落账；⑥12 文件放量 4/12（sizefmt 5/5、error 6/6 全杀；cli 2/2、clipboard 4/4 全 MISSED 待杀手测试）；⑦project/interim/ 中间产物快照 | **部分交付**（cli/clipboard 杀手测试 + 8 文件放量 + worker 宽面 + 软 Gherkin + CRAP/DRY + 全量复跑移交，见恢复指南） | 见「验证证据」表 |

### 遗留受限项（当前有效）
- 沿袭上轮全部受限登记（QA-PL-02 等七项验收边界、choker reject 未实现、沙箱 4G×2 核前台窗口、.work/ 逐会话重建）。
- **本轮新增**：cli/clipboard 6 点全 MISSED（无测试覆盖信号，杀手测试未写）；12 文件剩 8 个未开工；worker.rs 宽面未开工；软 Gherkin 四件套未重建（features/ 本轮零改动、零 stamp 污染）；CRAP/DRY 本轮未跑（锚沿袭上轮）；**bin ezr 基线数字已变**（1463→预期 1474，杀手测试入库），下游全量复跑按新口径对账。
- 12 文件原待办③清单不可恢复（历轮 handoff 被重写）——本轮以「未收口文件点数升序」自行重建（见决策记录）。

### 实现定义值登记
- 沿袭 architect 轮登记；本轮产品逻辑零改动，仅文件尾追加测试（bt_tree.rs）。

## 二、当前产出情况

### 本会话产物清单
- `project/ezr/src/app/bt_tree.rs`：**唯一产品树改动**——tests mod 文件尾追加 11 个杀手测试（mut_bt_* 前缀）+ 2 个局部 helper（leaf/dir_node/dialog_rows），零产品逻辑改动，零注释（源文件零注释纪律），fmt/clippy 0 差异。
- `project/notes/mutation-equivalences.md`：+2 条等价论证（bt_tree 263:27 `<=` 边界空转、337:13 删臂兜底恒等，各附失效条件）。
- `project/interim/`：bt-tree/bt-tree-kill/cli/clipboard/sizefmt/error 账本 + 全部 chunk 日志 + runner 快照。
- `.work/tmp/`：pristine/ezr 备份（194 文件，bt_tree.rs 修改前快照）、mutants 各账本、mutants-target 共享缓存、baseline-*.log 九项留证。

### 验证证据（本轮）
| 验证项 | 结果 | 命令（project/ezr 下；`export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH" RUSTUP_TOOLCHAIN=nightly-2026-12-20 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0`） |
|---|---|---|
| fmt | 0 差异（杀手测试写入后复跑仍 0） | cargo fmt --all -- --check |
| clippy | 0 警告（--all-targets 与 --bin ezr 双口径） | cargo clippy --all-targets |
| 全量九目标 | **3189P/0F/4I 恒等**：libtorrent lib 602P/4I + hardening_protocol 18P + bin ezr 1463P（374.69s）+ ezr-fixture 46P + ezr-mktorrent 6P + ezr-proxy 26P + hardening_g_live 1022P（242.24s）+ hardening_g_main 2P + hardening_g_proxy 4P（**杀手测试入库前实测**） | 逐目标 cargo test（日志 interim/logs/baseline-*.log） |
| 属性测试 | 17P/0F ×3 连绿 | cargo test -p libtorrent --lib property_tests |
| arch_check | 26 条全过 | bash scripts/arch_check.sh |
| mutants --list | **5980 恒等**（杀手测试写入后复验仍 5980） | cargo mutants --list |
| 新杀手测试 | 11P/0F（cargo test --bin ezr mut_bt） | 本轮实测 |
| 变异·bt_tree 宽面 | **116/116 全判**：chunk-10~13 新判 55（13/17/17/8）；judged-all 与 --list 对账零缺口 | runner 分块（interim/logs/bt-tree-chunk-10~13.log） |
| 变异·bt_tree 杀手复判 | **48/48 全判零缺口：46 caught + 2 等价**（-F `'src/app/bt_tree.rs:(58\|62\|82\|92\|97\|98\|132\|261\|263\|266\|267\|337\|344\|345\|346\|352\|353\|354\|360\|361\|362):'` 面 `-- bt_tree`） | interim/mutants/bt-tree-kill 账本 |
| 变异·12 文件（4/12） | sizefmt **5/5 caught**（exit=0）、error **6/6 caught**（exit=0）、cli 2 MISSED、clipboard 4 MISSED | runner 单文件单块（interim/mutants/{sizefmt,error,cli,clipboard}） |
| 镜像三轴 | aliyun rustup-init 708ms/20.8MB 全场最快；TUNA dated 清单 200 且 commit 逐字恒等 | curl 实测（环境段） |

### 本地验证命令清单（最终序列，按序）
1. 语言变异续作：cli/clipboard 杀手测试 → 8 文件升序放量 → worker.rs 宽面（跑法见恢复指南）。
2. 软 Gherkin 变异：四件套重建后 drive.py 27 feature（哨兵单 feature 先探；跑完 git checkout -- project/features/）。
3. CRAP：直采管线（锚 REG(cov=1)=38；**必须经物理路径 /home/z/my-project/swarm-ezr2 构建**）。
4. DRY：pmd cpd --dir <src abs> --language rust --minimum-tokens 70（src-only 口径锚以当轮前置态实测为准）。
5. 全量九目标（**bin ezr 预期 1474P**）+ 属性 ×3 + fmt/clippy/arch_check 复跑留证 + pristine cmp（仅 bt_tree.rs 应有 diff）。

### 对账口径
- 基线九项与 handoff 20261225 数字逐字恒等（3189P = 分目标和复算自洽：602+18+1463+46+6+26+1022+2+4=3189；5980 点恒等）。
- bt_tree 账目：judged-all.txt（116）为唯一权威并集；bt-tree-kill 账本 48 判定 = 46 caught + 2 等价 missed；**114 killed + 2 等价 = 非等价存活率 0**。
- 12 文件已判 17 点：sizefmt 5 caught + error 6 caught + cli 2 MISSED + clipboard 4 MISSED。
- **bin ezr 测试总数已变**：1463 → 1474（+11 杀手测试）；下游全量复跑、挂载对账、三账对账均按 1474 口径。

### 待办与待批
- 全部未收口项与恢复方法见「⚡ 恢复指南」节（即待办清单，二者同源不重复）。
- 无待批事项。

### 移交建议
- 续跑 `bin/swarm begin six-pack/hardender`（上游交接 = 本文件），按恢复指南 1→8 顺序执行；全部收敛后 `bin/swarm complete` 移交 six-pack/QA。
