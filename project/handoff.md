# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/hardender（20261225-2 · 部分完成截断保存点）**
> 路径：specifier（20261221）✓ → coder 四轮 ✓ → cleaner（20261223）✓ → coder/cleaner/architect（20261224）✓ → hardender（20261224 首轮）✓ → hardender（20261224-2）✓ → hardender（20261224-3）✓ → hardender（20261225 待办②全收口+③部分）✓ → **hardender（本轮 20261225-2：环境/工具/基线全量重建留证 + bt_tree 宽面变异放量 61/116 + 宪法增补条款；其余因会话窗口截断移交，见「恢复指南」）**
> 会话：six-pack-hardender-20261225-2（上游交接 = hardender 20261225 handoff 待办 + 操作者 chat 指令「执行 six-pack/hardender，自行决策，解决遗留问题，参考 libtorrent2.1.x；不并发、不后台；部分完成时中间文件入临时文件夹随 complete 打包并在 handoff 写明恢复方法——该条已按指令写入宪法第三章」）
> 环境：新沙箱原样重建（第 4 次）。rustup 1.29.0 经 aliyun 镜像前台装入（本轮实测 aliyun rustup-init 28.6MB/s 最快）；钉版 nightly-2026-12-20（rustc 1.103.0-nightly **1e69bab43cb8** 逐字恒等）经 TUNA 装入（dated 清单 rsproxy/TUNA/USTC/官方全 200，组件实测 TUNA 5.26MB/s 最快；aliyun 无 dated 清单 404 再证）；stable 已卸 default=钉版；cargo registry aliyun sparse + rustflags 紧凑形 `-Zunstable-options`/`-Clinker-features=+lld`；rust-lld 桥 ~/.local/bin/ld.lld；llvm-profdata/llvm-cov 23.1.8 在位；符号链接 /home/z/swarm-ezr2 已建。工具：cargo-mutants 27.1.0（sourcefrog 实名）+ cargo-llvm-cov 0.9.4 + PMD 7.30.0（zip testzip OK，java 21）+ bb 1.13.232（sha256 恒等）+ APS clone + 双 patch apply（bb tasks 三任务探针过）。顺序执行不并发、全程前台。

## ⚡ 恢复指南（下一 hardender 会话先读本节）

### 已保存的中间产物（宪法第三章新条款：随 complete 打包进归档）
- `project/interim/mutants/bt-tree/`：**权威账本**——`judged-all.txt`（61 条已判位点并集）+ `mutants.out/*.txt`（caught 31/missed 12/timeout 0/unviable 2/previously_caught 8 的最新轮）+ `mutants.out.old/*.txt`（上一轮）+ outcomes.json/mutants.json。
- `project/interim/logs/`：基线九项日志（baseline-*.log）+ bt-tree 分块日志（chunk1-9）+ reggen 诊断。
- `project/interim/mut_chunk.sh`：分块 runner（已修 --file src/ 前缀与并集算法）。
- 恢复时把 `project/interim/` 整体移回 `.work/tmp/` 对应路径（mutants/、logs/；runner 可放任意 PATH 内位置）。

### 续作步骤（按序）
1. 环境探针：`export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH" RUSTUP_TOOLCHAIN=nightly-2026-12-20`；缺啥按本文件环境段重建（.tools/ 不随归档流转，bb/PMD/APS 需重建；mutants/llvm-cov 二进制若 ~/.local/bin 幸存则免装）。
2. 基线复核（变异开工门槛）：fmt/clippy 0 + 全量九目标 3189P/0F/4I + 属性 17P×3 + arch_check 26 + `cargo mutants --list` 5980 恒等（本轮全部留证于 interim/logs/，逐字恒等后可快速抽验）。
3. **bt_tree 收口（61/116 → 116/116）**：`cd project/ezr && export CARGO_TARGET_DIR=$SW/.work/tmp/mutants-target`，续跑 `bash <runner> bt-tree app/bt_tree.rs ezr app::bt_dialog <块号>`（timeout 560 分块，每块自动滚动 -E 排除 judged-all 并集；预计 3-4 块）。
4. MISSED 处置（当前 12 点，名单在账本 missed.txt）：族 = bt_tree_insert(58:59/62:19/82:19)、bt_sync_dir_states(92:5/97:32×3/97:36/97:43/98:29×2/98:33/98:40×3 中已判部分)、bt_toggle_node(132:22/132:35/132:38)。bt_dialog 面不覆盖核心树函数 → 在 `src/app/bt_tree.rs` 文件尾 cfg(test) mod 追加杀手测试（**只在文件尾追加，突变体行号零位移，--list 计数保持 5980**；一测一靶、双向断言），再对残留点 `-F 'src/app/bt_tree.rs:(<行号交替>):'` 定向复判（面用 `-- bt_tree`）；任何面都杀不灭的写等价论证入 `project/notes/mutation-equivalences.md`（失效条件必写）。BT 语义争点参考 libtorrent2.1.x 源码（本轮残留体均在 UI 树/同步域，协议无关）。
5. 其余 12 文件按 handoff 20261225 待办③升序放量（runner 直接复用：`mut_chunk.sh <账本名> <src下路径> ezr <测试滤选> <块号>`；慢面文件加 MUT_TIMEOUT 处置沿袭 notes）。
6. 待办③a worker.rs 宽面重建（113 点 × ~97s，`-- "supervisor::tests"`，MUT_TIMEOUT=120，从零）。
7. 待办④ 软 Gherkin 四件套按 notes/testing.md 契约重建 → 哨兵单 feature 探针 → 27 feature 复跑（跑完 `git checkout -- project/features/`）。
8. 待办⑤⑥⑦⑧：CRAP 锚 38 直采（物理路径构建 + filter_lcov.py + crap_calc.py）/ DRY src-only 锚（前置态实测）/ 全量九目标复跑 / pristine cmp 零改动（pristine 在 `.work/tmp/pristine/`，若随会话丢失按 project/interim 之外用 `cp -a project/ezr` 重建后 cmp）。
9. 全部收敛后移交 six-pack/QA。

### 本轮决策记录（供下游理解账目口径）
- **bt_tree 直接上权威杀手面 `-- app::bt_dialog`**（跳过窄面 `-- bt_tree`：3 测试/0.00s 近乎无效，跑窄面只会产出全 MISSED 噪音再升宽面重跑，一轮两跑纯浪费；宽面 10.4s/点，30s build + 10s test 实测）。
- **专用 CARGO_TARGET_DIR=$SW/.work/tmp/mutants-target**（notes §88 2× 杠杆实证：冷依赖编译 374s → 共享后每块 baseline 30s；与真实树隔离、跨块路径键控，无指纹混淆）。
- **滚动 -E + 自维护 judged-all.txt 并集**（runner 内实现：每块从 U_prev ∪ 当前账 txt ∪ .old 账 txt 重建并集；单块被 timeout 截断时 stdout 判定行丢失但账本 txt 落盘，并集仍完整）。
- 宪法按操作者指令增补「部分完成时的中间产物保存」条款（第三章），本轮即按该条款执行。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 + BT 引擎 + TUI + libtorrent crate 协议核心）。需求权威 = `mission.md` + `mission/phase-01..05.md`；ezr 不做旧版本兼容。
- ezr-demo：仓内演示原型（永久豁免六包各角色）。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| 历轮至 hardender（20261225） | 规格三层 + 产品全量实现 + libtorrent crate + 修复族 + 测试 + arch_check 26 + 属性 17 + dk5/ezr-proxy/textfield 变异收口 + 待办② tfk3 七位点等价落账 | 已交付（归档沿袭） | 上轮口径（handoff 20261225） |
| **hardender（本轮 20261225-2）** | ①环境与工具链第 4 次重建全留证；②基线九项全绿恒等（见验证证据表）；③pristine 194 文件备份；④bt_tree 宽面变异 61/116 判定（caught 31 + missed 12 + unviable 2 + previously 8 …以 judged-all.txt 为准）+ 分块 runner 沉淀；⑤宪法增补条款；⑥project/interim/ 中间产物快照 | **部分交付**（bt_tree 剩 55 点 + MISSED 处置 + 12 文件放量 + worker 宽面 + 软 Gherkin + CRAP/DRY 移交，见恢复指南） | 见「验证证据」表 |

### 遗留受限项（当前有效）
- 沿袭上轮全部受限登记（QA-PL-02 等七项验收边界、choker reject 未实现、沙箱 4G×2 核前台窗口、.work/ 逐会话重建）。
- **本轮新增**：bt_tree 变异 61/116 判定截断（-E 排除集与账本已持久化到 project/interim/，续跑即续）；12 文件放量未开工；worker.rs 宽面未开工；软 Gherkin 四件套未重建（features/ 本轮零改动、零 stamp 污染）；CRAP/DRY 本轮未跑（无新增强化测试，锚沿袭上轮）。

### 实现定义值登记
- 沿袭 architect 轮登记（本轮产品逻辑零改动，零新增测试）。

## 二、当前产出情况

### 本会话产物清单
- `CONSTITUTION.md`：+第三章「部分完成时的中间产物保存」条款（操作者 20261225 指令增补）。
- `project/interim/`：变异账本 + 基线/分块日志 + 分块 runner 快照（1.1MB/41 文件，随 complete 打包）。
- `.work/tmp/`：pristine/ezr 备份（194 文件）、mutants/bt-tree 账本、mutants-target 共享缓存（会话级）、baseline-*.log 九项留证。
- 产品源码：**零改动**（本轮无新增强化测试；bt_tree 杀手测试待残留位点收齐后一轮写入）。

### 验证证据（本轮）
| 验证项 | 结果 | 命令（project/ezr 下；`export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH" RUSTUP_TOOLCHAIN=nightly-2026-12-20 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0`） |
|---|---|---|
| fmt | 0 差异 | cargo fmt --all -- --check |
| clippy | 0 警告 | cargo clippy --all-targets |
| 全量九目标 | **3189P/0F/4I 恒等**：libtorrent lib 602P/4I + hardening_protocol 18P + bin ezr 1463P（375s）+ ezr-fixture 46P + ezr-mktorrent 6P + ezr-proxy 26P + hardening_g_live 1022P（243s）+ hardening_g_main 2P + hardening_g_proxy 4P | 逐目标 cargo test（日志 interim/logs/baseline-*.log） |
| 属性测试 | 17P/0F ×3 连绿 | cargo test -p libtorrent --lib property_tests |
| arch_check | 26 条全过 | bash scripts/arch_check.sh |
| mutants --list | **5980 恒等** | cargo mutants --list（interim/logs/baseline-mutants-list.log） |
| 变异·bt_tree 宽面 | **61/116 已判 = caught 31 + missed 12 + unviable 2 + previously_caught 8（+跨轮并集 judged-all.txt 61 条权威账）**；MISSED 12 点待杀手测试/等价论证 | runner 分块（见恢复指南第 3 步） |
| 镜像三轴 | aliyun rustup-init 28.6MB/s；dated 清单 TUNA 200 且 5.26MB/s；aliyun dated 404 再证 | curl 实测（本节环境段） |

### 本地验证命令清单（最终序列，按序）
1. 语言变异续作：bt_tree 收口 → 12 文件升序放量 → worker.rs 宽面（跑法见恢复指南）。
2. 软 Gherkin 变异：四件套重建后 drive.py 27 feature（哨兵单 feature 先探；跑完 git checkout -- project/features/）。
3. CRAP：直采管线（锚 REG(cov=1)=38；**必须经物理路径 /home/z/my-project/swarm-ezr2 构建**）。
4. DRY：pmd cpd --dir <src abs> --language rust --minimum-tokens 70（src-only 口径锚以当轮前置态实测为准）。
5. 新增强化测试后全量九目标 + 属性 ×3 + fmt/clippy/arch_check 复跑留证。

### 对账口径
- 基线九项与 handoff 20261225 数字逐字恒等（3189P = 分目标和复算自洽；5980 点恒等）。
- bt_tree 账目：judged-all.txt 为唯一权威（跨块并集）；单块 caught.txt/missed.txt 是单调用账本勿直接采信；timeout 截断块的 stdout 判定行会丢（SIGTERM 缓冲），账本 txt 已落盘。
- MISSED 12 点全部集中在 bt_tree_insert/bt_sync_dir_states/bt_toggle_node 族——bt_dialog 集成面不覆盖核心树函数的正确信号，处置 = 文件尾追加杀手测试 + -F 定向复判（注意：**-F/--file 路径基准 = 工作区根，须带 src/ 前缀**；参数化 runner 内拼 --file 时同样）。

### 待办与待批
- 全部未收口项与恢复方法见「⚡ 恢复指南」节（即待办清单，二者同源不重复）。
- 无待批事项。

### 移交建议
- 续跑 `bin/swarm begin six-pack/hardender`（上游交接 = 本文件），按恢复指南 1→9 顺序执行；全部收敛后 `bin/swarm complete` 移交 six-pack/QA。
