# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/hardender（20261225 变异加固轮·截断保存点）**
> 路径：specifier（20261221）✓ → coder（20261222 系列四轮）✓ → specifier（20261222-4）✓ → coder（20261223 门控）✓ → coder（20261223-2 精简）✓ → coder（20261223-3 BT 三项修复）✓ → coder（20261223-4 经验库精简）✓ → cleaner（20261223 清理轮）✓ → coder（20261224 bug 修复轮）✓ → specifier（20261224 锁值与遗留收口轮）✓ → specifier（20261224-2 裁决落实）✓ → coder（20261224-2 规格面顺手项消化轮）✓ → cleaner（20261224 清理轮）✓ → architect（20261224 架构评审与改进轮）✓ → hardender（20261224 首轮）✓ → hardender（20261224-2）✓ → **hardender（本轮 20261224-3，20261224-3 已收口待办②⑤⑥⑦⑧；20261225 本轮：待办② 全收口（七存活体等价落账）+ 待办③ bt_tree 部分放量，见「⚡ 本会话增量」）**
> 会话：six-pack-hardender-20261225（上游交接 = hardender 20261224-3 handoff 待办 + 操作者 chat 指令「执行 six-pack/hardender，自行决策，解决遗留问题，参考 libtorrent2.1.x；不并发、不后台」；前置同名轮次沙箱回收未及归档，本会话原样重建）
> 20261224-3 会话：six-pack-hardender-20261224-3（上游交接 = hardender 20261224-2 轮 handoff 待办①-⑧ + 操作者 chat 指令「执行 six-pack/hardender，遇到问题在合理和正确的前提下自行决策，解决遗留问题，参考 libtorrent2.1.x 源码；不并发、不后台」）
> 环境：新沙箱 git clone --depth 1 原样重建；rustup 1.29.0 经 aliyun 镜像装入（本轮实测最快 0.05s 探针；rustup-init 直链落盘执行）；钉版 nightly-2026-12-20（rustc 1.103.0-nightly 1e69bab43，与前轮逐字恒等；minimal + rustfmt/clippy/llvm-tools-preview 一次装齐）经 TUNA 装入（aliyun 无 dated 清单 404 / TUNA 200 实证，rust.md 镜像三轴判据再证）；stable 已卸、default=钉版；cargo registry aliyun sparse；rust-lld 桥 ~/.local/bin/ld.lld + config rustflags `-Zunstable-options -Clinker-features=+lld`（紧凑形，cargo run 探针过）；度量工具全量重装：cargo-mutants 27.1.0、cargo-llvm-cov 0.9.4（GitHub release 预编译直链，expanded_assets 实名）、PMD 7.30.0（.tools/pmd-bin-7.30.0，java 21）、bb 1.13.232（.tools/bin/bb，sha256 恒等）+ APS 仓 clone 至 .tools/Acceptance-Pipeline-Specification + 双 patch apply（bb tasks 探针过）；仓库落位符号链接 /home/z/swarm-ezr2 → /home/z/my-project/swarm-ezr2（feature_path 逐字一致前提，stamp 钉死旧路径）；顺序执行不并发、全程前台、570-590s 分块


## ⚡ 本会话增量（hardender 20261225 · 截断保存，续做以本节为准）

### 产物
- 环境与工具全量重建（第三次原样重建，全部探针过）：rustup 1.29.4 前台装入（rsproxy；本轮实测 rsproxy installer ~7MB/s 为最快可用镜像，TUNA/USTC/SJTU 路径 404）→ 钉版 nightly-2026-12-20（rustc 1.103.0-nightly 1e69bab43 恒等；rsproxy 三轴探针）→ rsproxy sparse + rustflags 紧凑形 → ld.lld 桥 → cargo-mutants 27.1.0 / cargo-llvm-cov 0.9.4 / PMD 7.30.0 / bb 1.13.232 + APS 双 patch（bb tasks 探针过）→ 符号链接 /home/z/swarm-ezr2。
- **待办② 全收口**：tfk3 七位点 -F 复判 16/16 全判（账本 .work/tmp/mutants/tfk3/，两次独立干净重建逐字恒等）——**净存活 7，全部裁定等价（四类证明落账 `project/notes/mutation-equivalences.md`）**：A 死分支（243:19 `*=`、255:22 `==`/`>=`——收敛性定理：循环 ≤5 迭代必出，逃逸不可达）；B 零债务幂等（155:14 `>=`）；C 不变式首步归一（347:35 `*`）；D 提前收敛同窗（250:20 `*`、250:37 `||`——紧致步引理 + 分支穷举，22.9 万 reason 级分歧零严格分歧背书）。**实质净存活 0，零补测试零产品改动**。349:27 `+=→-=` 本环境 caught（上轮账面漂移再证销项）；`+=→*=` TIMEOUT 非存活。模式库沉淀 packs/_common/notes/mutation-hardening.md（收敛循环死分支 + 紧致步引理条目）。
- **待办③ 部分放量**：bt_tree.rs 116 点窄面 `-- bt_tree`（面 3 测试/0.00s）跑至 **67/116 全判形态 = 44 previously_caught + 6 caught + 14 MISSED + 3 unviable + 0 timeout**（账本 .work/tmp/mutants/bt-tree/，--iterate 续跑即续）；MISSED 14 点待 -F 定向升宽面（app::bt_dialog 面 10.4s）处置。
- 经验沉淀：`project/notes/mutation-equivalences.md`（新档）+ `notes/INDEX.md` 索引行。

### 验证证据（本轮）
| 验证项 | 结果 |
|---|---|
| fmt / clippy | 0 / 0 |
| 全量九目标 | 3189P/0F/4I 恒等（ezr-proxy 首轮 1F 为回环端口抖动，隔离 3/3 绿 + 全量复跑 26/0×2 定案非回归） |
| 属性 ×3 / arch_check | 17P×3 / 26 条全过 |
| mutants --list | 5980 恒等 |
| pristine cmp | 产品树零改动（仅 target 目录差异）|
| DRY src-only | **109 组 = 上轮锚 109 恒等**（加固测试零新增 → 零克隆净增自洽） |
| CRAP 锚 38 直采 | **未跑**（截断，管线与命令沿袭上轮验证证据表行） |
| 软 Gherkin 守恒复跑 | **未跑**（四件套为会话级资产已随回收丢失，契约见 notes/testing.md 91/134 行，按契约重建后复跑应全 reuse——本轮 features/ 零改动） |

### 待办（下一 hardender 会话）
1. **待办③ 续作（主体）**：bt-tree 账本 --iterate 续跑收口 116/116（约 2-3 块 570s）→ MISSED 14 点 -F 升 `-- "app::bt_dialog"` 宽面复判 → 补测试或等价论证；随后其余 12 文件按 handoff 20261224-3 待办③清单升序放量（跑法与面清单逐字沿袭该节）。
2. **待办③a**：worker.rs 宽面账本重建（113 点 × ~97s，`-- "supervisor::tests"`，MUT_TIMEOUT=120；上轮 3/113 + 8 timeout 账本已随回收丢失，从零重建）。
3. **待办④**：软 Gherkin 四件套按 notes/testing.md 契约重建（schema/runtime/generator/adapter/drive 五脚本入 .work/tmp/aps-suite/）→ 27 feature 守恒复跑（哨兵先单 feature 探针；应 exec≈0 + reuse=1409 + Survived=0；跑完 git checkout -- project/features/）。
4. **待办⑤⑥⑦⑧**：CRAP 锚 38 直采（管线沿袭验证证据表行：instrument-coverage bin 直采 + filter_lcov.py 物理路径断言 + crap_calc.py）；DRY 本轮 109 已恒等留证；全量九目标本轮已留证；pristine 零改动本轮已留证。
5. 全部收敛后移交 six-pack/QA。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 MDM 移植 + BT 引擎 + TUI + libtorrent crate 协议核心）。需求权威 = `mission.md`（v1.87）+ `mission/phase-01.md`（v1.62）+ `phase-02.md`（v1.31）+ `phase-03.md`（v1.10）+ `phase-04.md`（v1.2）+ `phase-05.md`（v1.7）；ezr 不做旧版本兼容。
- ezr-demo：仓内 TUI 界面演示原型（永久豁免六包各角色，历轮零触碰沿袭）。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| 历轮至 hardender（20261224-2） | 规格三层 + 产品全量实现 + libtorrent crate + 修复族（D151–D183）+ 测试 + arch_check 26 + 属性 17 + 基线 3172P + dk5 窄面 94/104 | 已交付（归档沿袭） | 上轮口径（handoff 20261224-2） |
| **hardender（本轮 20261224-3）** | ①环境与工具链全量重建；②基线九项复核全绿恒等；③待办①dk5 收官（104/104 全判）；④待办② MISSED 双点封账（66:32 宽面收编 + 141:29 新加固测试杀灭）；⑤待办③ ezr-proxy.rs 收官（104/104）+ textfield.rs 收敛（226/226 全判，10 残留登记）+ worker.rs 快面全判（110/113，挂起残留移交）；⑥新增加固测试 11 个（dialog_keys 1 + ezr-proxy 单元 2 + g_proxy 集成 3 + textfield 电池 5）；⑦待办④软 Gherkin 全量（27 feature 守恒 1409 恒等）；⑧待办⑤ CRAP 锚恒等；⑨待办⑥ DRY 恒等；⑩待办⑦全量复跑 3189P；⑪待办⑧零改动证明；⑫经验沉淀 notes 四条 | 部分交付（变异放量 13 文件未开工，见「待办」） | 见「验证证据」表 |

### 遗留受限项（当前有效）
- **已定案验收边界（非待办，沿袭）**：①QA-PL-02-LOCALNET 本地网段臂 S；②QA-MG-07 demo 演示臂 S；③demo PTY verify 家族不修；④QA-AB-07 D53 退役留空位；⑤QA-AL-07 TEST-NET 沙箱无可达对端 S；⑥QA-HT-10 稀疏判据 S 兜底；⑦QA-DH-06 采样臂与 DH-03 重宣告二轮臂 S。
- **受限口径登记（沿袭）**：choker 侧入站待决请求 reject 未实现（spawn-and-forget 结构缺席）。
- **本轮继承受限（沿袭，未变化）**：沙箱前台窗口 × 4G 内存 × 2 核；.work/ 账本逐会话重建（本轮已重建并随 download/ 快照流转）；软 Gherkin 四件套为本轮重建资产（.work/tmp/aps-suite/，会话级，契约与实录见 notes/testing.md「软 Gherkin 四件套重建实录」条）。
- **本轮新增受限**：①变异放量 13 文件未开工（bt_tree/ui-text/tick/popups/dialogs/routing/planner/download/config/ui-bt_dialog/app-bt_dialog/multiline/scrollbar+textfield 已收敛、mouse 241 点未跑）；②textfield.rs 10 个残留幸存体（详见待办②）；③worker.rs 宽面（supervisor::tests 面 97s/次）11 点未判 + 3 点 -E 兄弟位待补；④子代理参考 libtorrent2.1.x 源码的路径本轮未触达（本轮残留体均在 UI/文本域协议无关，无 BT 语义争点）。

### 实现定义值登记（累计，始终最新全量）
- 沿袭 architect 轮登记（本轮产品逻辑零改动，仅加固测试新增）。

## 二、当前产出情况

### 本会话产物清单
- `project/ezr/src/app/dialog_keys/mod.rs`：+24 行（bt_conns_field_down_end_not_trackers_branch 加固测试，杀 141:29 Down 臂删除突变体）。
- `project/ezr/src/bin/ezr-proxy.rs`：+29 行（proxy_log_writes_jsonl_line + auth_pair_some_only_when_both_provided 单元加固测试）。
- `project/ezr/tests/hardening_g_proxy.rs`：+136 行（socks5_serve_replies_userpass_method、socks5_serve_without_password_exits_2、https_serve_completes_tls_handshake 三集成探针 + NoVerifier + spawn_serve helper）。
- `project/ezr/src/textfield.rs`：+90 行（hardening_survivor_kills 电池 5 测试：right 钳制、click_offset 列映射、insert_at_cursor 宽字序、wrap_segments 金样电池、field_window 精确窗）。
- `project/notes/environment.md`/`testing.md`/`architecture.md`：四条经验沉淀（分块账本污染、-E 排除集语义、杀手测试双载体、rustls builder 链、filter_lcov 断言几何、CPD 锚漂移、软 Gherkin 重建实录）。
- `.work/`（会话级）：`tmp/mutants/{dk5,ezr-proxy-final,tfk2,worker-wide}`（权威账本）、`tmp/aps-suite/`（四件套 + drive）、`tmp/aps-run/`（27 报告）、`baseline-*.log`、`dk5-chunk1..6.log`、`*ledger-summary.txt`；快照随 download/ 流转（见下）。
- 归档外快照：`download/hardender-20261224-3-runtime/`（dk5/ezr-proxy-final/tfk2/worker-wide 账本 txt + judged-all/excl-acc + 27 份 APS 报告 + crap-report.txt + cpd 双扫 csv + 基线与分块日志）。

### 验证证据
| 验证项 | 结果 | 命令（project/ezr 下；`export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH"` + `RUSTUP_TOOLCHAIN=nightly-2026-12-20` + `CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0`） |
|---|---|---|
| fmt | 0 差异 | cargo fmt --all -- --check |
| clippy | 0 警告 | cargo clippy --all-targets |
| 全量九目标 | 3189P/0F/4I（= 3172 + 6 新测试×2 载体 + 2 单元 + 3 集成，复算自洽） | 分目标：libtorrent lib 602P/4I + hardening_protocol 18P + bin ezr 1463P + ezr-fixture 46P + ezr-mktorrent 6P + ezr-proxy 26P + hardening_g_live 1022P + hardening_g_main 2P + hardening_g_proxy 4P |
| 属性测试 | 17P/0F ×3 连绿 | cargo test -p libtorrent --lib property_tests |
| arch_check | 26 条全过 | bash scripts/arch_check.sh |
| mutants --list | 5980 点恒等，>100 点 18 文件逐项恒等 | cargo mutants --list |
| 变异·dk5（dialog_keys/mod.rs，104 点） | **104/104 全判 = 102 杀 + 2 漏（66:32、141:29）+ 0 timeout + 0 unviable；两漏点已封账（见下）→ 净存活 0** | timeout 570 cargo mutants -j 1 --no-shuffle --iterate -o <abs>/.work/tmp/mutants/dk5 --file src/app/dialog_keys/mod.rs --cargo-arg=--bin --cargo-arg=ezr --build-timeout 150 --timeout 120 -- dialog_keys（6 块前台；每调用前 rm -rf /tmp/cargo-mutants-ezr-*.tmp） |
| 变异·宽面封账（66|141 两点） | 66:32 bt_dialog 面 caught（dk5-wide 账）+ 141:29 dialog_keys 面 caught（dk5-narrow2 账，新加固测试杀灭）→ **两点均非存活，零等价论证** | cargo mutants -F 'src/app/dialog_keys/mod.rs:(66|141):' --file src/app/dialog_keys/mod.rs --cargo-arg=--bin --cargo-arg=ezr --build-timeout 150 --timeout 120 -- bt_dialog（-o dk5-wide）/ -- dialog_keys（-o dk5-narrow2） |
| 变异·ezr-proxy.rs（104 点，双载体） | **104/104 全判 = 55 杀 + 48 timeout 检出（挂起=非存活）+ 1 unviable + 0 MISSED；新测试杀灭全部 11 窄面漏点 → 净存活 0** | timeout 570 cargo mutants -j 1 --no-shuffle --iterate -o <abs>/.work/tmp/mutants/ezr-proxy-final --file src/bin/ezr-proxy.rs --cargo-arg=--bin --cargo-arg=ezr-proxy --cargo-arg=--test --cargo-arg=hardening_g_proxy --build-timeout 150 --timeout 30 -- proxy_tests |
| 变异·textfield.rs（226 点，窄面） | **226/226 全判（干净重建轮）= 201 杀 + 25 漏/挂；电池测试后 -F 定向复验：25 → 10 残留（7 杀 + 3 复判确认）→ 窄面净存活 10（登记移交）** | 同上换 --file src/textfield.rs -- "textfield"；终验 -F 'src/textfield.rs:(155|243|250|255|297|347|349):' -o tfk2 |
| 变异·worker.rs（113 点，快面） | 快面 110/113 全判（3 杀 + 107 漏/挂——快面近乎无效属正确信号）；宽面（supervisor::tests）3/113 已判 + 8 timeout 检出后挂起暂停（-E 排除集在位，--iterate 续跑即续） | 快面：-- "supervisor::download" -o worker；宽面：-- "supervisor::tests" -o worker-wide（MUT_TIMEOUT=120） |
| 软 Gherkin 变异（27 feature） | **exec 409 + reuse 1000 = 1409 = stamp 总账 1409 逐字恒等；Killed 1409、Survived=0、Errors=0；跑完 git checkout -- project/features/ 已还原** | python3 .work/tmp/aps-suite/drive.py <abs features...>（APS_REPO/APS_BB env；四件套契约见 notes/testing.md） |
| CRAP 锚核对 | **REG(cov=1) = 38 恒等 ✓**（bin 单目标直采口径；ACTIONABLE_COUNT=164 为单目标口径虚高，按 §84 归因登记） | 直采管线：RUSTFLAGS="-C instrument-coverage" cargo test --bin ezr --no-run --target-dir <独立> → LLVM_PROFILE_FILE 直跑二进制（1463P/427s）→ llvm-profdata merge → llvm-cov export --format=lcov → scripts/filter_lcov.py（**必须经物理路径 /home/z/my-project/swarm-ezr2 构建**，keep_prefixes 硬编码为断言几何）→ qa/runners/crap_calc.py <lcov> <src_root> |
| DRY 恒等核对 | **stash 双扫（src-only 口径）：前置态 109 组 = 后置态 109 组，形状四元组集合差 0（加固测试零克隆净增）**；交接登记锚 107 属更早轮口径，按 §93 以实测前置态为准 | pmd cpd --dir <project/ezr abs>/src --language rust --minimum-tokens 70 --format csv（EXIT=4 正常） |
| 零改动证明 | **pristine 逐文件 cmp：恰 4 文件差异 = 纯加固测试新增（dialog_keys +24 / ezr-proxy +29 / textfield +84 / g_proxy +136），产品逻辑零改动** | diff -rq .work/tmp/pristine/ezr project/ezr |

### 对账口径（基线对账）
- 基线九项与 handoff 20261224-2 数字恒等或复算自洽（3172P = 分目标和；5980 点与 18 文件恒等；pristine 194 文件恒等）。
- dk5 与上轮 94/104 口径自洽：上轮 92 杀 + 2 漏 + 10 未处理；本轮干净重建 102 杀 + 2 漏（10 未处理全部收编 caught）。
- ezr-proxy 双载体单点成本 ~25-30s（proxy_tests 26 + g_proxy 4，proxy 滤选）；48 timeout 检出集中 io::copy/handle 族（挂起=测试等待永不结束，timeout 判定 ≠ 存活）。
- 软 Gherkin 复用口径：soft 级不校验 implementation_hash（工具设计语义）；feature_path 经符号链接逐字同值 → 复用守恒成立（reuse_m=1000）。SkippedScenarios=216 与 reuse_m 的差 = 同场景部分复用（场景内部分突变体重执行）。
- CRAP 直采口径 = bin 单目标全量无 skip（1463P 载体）；g_live 等集成目标未插桩（历轮同口径，ACTIONABLE 虚高归因登记沿袭）。

### 本地验证命令清单（最终序列，按序）
1. 语言变异（续作）：剩余 13 文件按升序放量（见待办③清单与跑法）；textfield 10 残留体按待办②处置；worker.rs 宽面按待办③a 续跑。
2. 软 Gherkin 变异：python3 .work/tmp/aps-suite/drive.py <27 abs feature 路径>（本轮已全量跑过，下轮复跑守恒应全部 reuse；跑完 git checkout -- project/features/）。
3. CRAP：直采管线（见验证证据表行；锚 REG(cov=1) 38）。
4. DRY：pmd cpd --dir <src abs> --language rust --minimum-tokens 70（src-only 口径锚 109，与本轮双扫恒等）。
5. 加固测试后全量九目标 + 属性 ×3 复跑留证（本轮 3189P 口径）。
6. fmt/clippy/arch_check 恒等。

### 待办与待批（未完成——下一 hardender 会话按此续作）
1. **②textfield.rs 10 残留幸存体处置**（tfk2 账本 + 本清单随 download/ 流转）：位点与突变族 = ①155:14 insert `> → >=`（候选等价：n=0 时 if 体空迭代 + cursor += 0 幂等，失效条件 = if 体引入副作用）；②243:19 field_window `acc += widths[lo]` ×2 形态（*）；③250:20 `+ → *`（acc + need 处）；④250:37 `&& → ||`（seen.contains 合取处）；⑤255:22 `steps > 8` → `==/>=`（循环步顶）；⑥347:35 wrap_segments `b + 1` → `*`（候选等价：chars[b]==' ' 恒真 → 内循环首步归一；`-` 同点已被金样电池杀灭）与 347:35 `+ → -`（- 已杀、* 残留——即 * 为残留）；⑦349:27 `j += 1` → `-=`（-= 残留；*= 已被电池 timeout/caught 收编）。处置顺序：先对 243/250/255 族做 field_window 循环内逐步 trace + 定向金样输入（宽字奇预算震荡输入驱 steps>8 路径）；155:14 与 347:35 * 走等价论证（写失效条件）；349:27 -= 构造软断点后多空格输入。注意：手推模型已三次与工具实测不符（Python 转写 vs 工具判定），**以单点 -F 干净探针 + 场景日志为准，模型只用于设计输入**。
2. **③其余 13 文件变异放量**（>100 点，升序建议；账本目录 .work/tmp/mutants/<名>，每文件 timeout 570 分块前台、-j 1 --no-shuffle --iterate、滚动 -E + 名字级对账；每块前 touch 被测文件）：bt_tree.rs 116（-- "bt_tree"，快面 3 测试/0.00s）、ui/text.rs 122（-- "text::tests"）、tick.rs 124（-- "engine::tick"，慢面 55s/次、MUT_TIMEOUT=120）、popups.rs 127（-- "popups"）、dialogs.rs 127（-- "app::dialogs"）、routing.rs 136（-- "dialog_keys"，残留升 -- "bt_dialog"）、planner/mod.rs 138（-- "planner"）、download.rs 152（-- "supervisor::download"，残留升 -- "supervisor::tests" 97s 面）、model/config.rs 174（-- "config::tests"）、ui/bt_dialog.rs 182（-- "ui::bt_dialog"）、app/bt_dialog.rs 203（-- "app::bt_dialog"，面 10.4s）、multiline.rs 215（-- "multiline"）、scrollbar.rs 223（-- "scrollbar"）、mouse.rs 241（-- "mouse"，面 16.6s）。窄面漏点先 -F 定向升宽面（mouse/app::bt_dialog/dialogs faces）再补测试或等价论证；快面近乎无效（如 worker 快面 3/113 杀）属「该模块无直接窄面覆盖」正确信号，直接升真实杀手面。
3. **③a worker.rs 收口**：快面 110/113 已判（3 杀 + 107 漏/挂，漏点清单 = worker-excl-acc.txt 随 download/ 流转）；宽面 worker-wide 账本 3/113 已判 + 8 timeout 检出（60s 窗），-E 排除集在位（worker-wide-excl-acc.txt）——续跑命令 = run_mut_chunk.sh worker-wide src/engine/supervisor/download/worker.rs ezr "supervisor::tests"（MUT_TIMEOUT=120，每块前 touch）；11 点未判 + 3 兄弟位补判 + 宽面残留按二处置。
4. **④软 Gherkin**：本轮已全量收口（守恒 1409 恒等）；下轮复跑守恒应全部 reuse（exec≈0），若失配先查 feature 是否被编辑（scenario_hash 失配如实重执行）。
5. **⑤⑥⑦⑧**：本轮已收口（CRAP 锚 38 恒等 / DRY 净增 0 / 全量 3189P / 零改动证明）；下轮新增强化测试后按同一管线重跑留证（CRAP 直采必须物理路径；DRY src-only 口径锚以当轮前置态为准）。
6. **移交**：全部收敛后移交 six-pack/QA。

### 移交建议
- 续跑 `bin/swarm begin six-pack/hardender`（上游交接 = 本文件）按待办②→③→③a 顺序续作；文本残留体处置与 13 文件放量可交错；全部收敛后走最终序列（本轮已完成一轮，下轮复跑守恒）后移交 six-pack/QA。
