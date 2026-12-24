# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/hardender（20261224-2 变异加固轮·续作中断点）**
> 路径：specifier（20261221）✓ → coder（20261222 系列四轮）✓ → specifier（20261222-4）✓ → coder（20261223 门控）✓ → coder（20261223-2 精简）✓ → coder（20261223-3 BT 三项修复）✓ → coder（20261223-4 经验库精简）✓ → cleaner（20261223 清理轮）✓ → coder（20261224 bug 修复轮）✓ → specifier（20261224 锁值与遗留收口轮）✓ → specifier（20261224-2 裁决落实）✓ → coder（20261224-2 规格面顺手项消化轮）✓ → cleaner（20261224 清理轮）✓ → architect（20261224 架构评审与改进轮）✓ → hardender（20261224 首轮，未收敛）✓ → **hardender（本轮 20261224-2，dk5 窄面 94/104，见「待办」）**
> 会话：six-pack-hardender-20261224-2（上游交接 = hardender 20261224 轮 handoff + 操作者 chat 指令「执行 six-pack/hardender，遇到问题在合理和正确的前提下自行决策，解决遗留问题，参考 libtorrent2.1.x 源码；不并发、不后台」）
> 环境：新沙箱 git clone --depth 1 原样重建；rustup 1.29.4 经 rsproxy 镜像装入（本轮实测最快 6.4MB/s；rustup-init.sh 直链落盘执行）；钉版 nightly-2026-12-20（rustc 1.103.0-nightly 1e69bab43，与上轮逐字恒等；minimal + rustfmt/clippy/llvm-tools-preview 一次装齐）经 rsproxy dated dist 装入（dated 清单 200 + 版本带预验），stable 已卸、default=钉版；cargo registry 直配 aliyun sparse（上轮 rsproxy rfc6979 502 沿袭，本轮未复测 rsproxy）；rust-lld 桥 ~/.local/bin/ld.lld + config rustflags `-Zunstable-options -Clinker-features=+lld`（紧凑无空格形，cargo run 探针过）；度量工具本轮新装：cargo-mutants 27.1.0（expanded_assets 实名 + 直连 4.7MB/s，落 ~/.cargo/bin，cargo 子命令形态调用）、PMD 7.30.0（.tools/pmd-bin-7.30.0，沙箱预装 java 21）、bb 1.13.232（.tools/bin/bb，sha256 校验过）+ APS 仓 clone 至 .tools/Acceptance-Pipeline-Specification 并 apply aps-mutator-equivalence-extension.patch（3 文件，bb tasks 探针过）、cargo-llvm-cov 0.9.4（~/.cargo/bin）；顺序执行不并发、全程前台、570s 分块

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 MDM 移植 + BT 引擎 + TUI + libtorrent crate 协议核心）。需求权威 = `mission.md`（v1.87）+ `mission/phase-01.md`（v1.62）+ `phase-02.md`（v1.31）+ `phase-03.md`（v1.10）+ `phase-04.md`（v1.2）+ `phase-05.md`（v1.7）；ezr 不做旧版本兼容。
- ezr-demo：仓内 TUI 界面演示原型（永久豁免六包各角色，历轮零触碰沿袭）。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| 历轮至 architect（20261224） | 规格三层 + 产品全量实现 + libtorrent crate + 修复族（D151–D183）+ 测试 + tracker 池参数包结构体化 + arch_check 规则 26 + 属性测试 libtorrent 17 个 | 已交付（归档沿袭） | 上轮口径：fmt 0 + clippy 0 + 全量 3142P/0F/4I + CPD 107 组 + mutants 5980 点/18 文件 + arch_check 26 条全过 |
| hardender（20261224 首轮） | 环境与工具链全量重建 + 基线复核 + dialog_keys 14 条加固测试（+375/−0 行，上轮 dk5 账本 51 点 = 47 杀 + 4 漏） | 部分交付（测试已随仓流转） | 见本轮基线复核（33P 滤选面恒等） |
| **hardender（本轮 20261224-2）** | ①环境与工具链全量重建（见上）；②基线先行九项复核全绿；③dk5 窄面账本重建六块至 94/104（92 杀 + 2 漏 + 10 未处理）；④上轮测试遗留 unused_mut 修复（1 行测试代码）；⑤经验沉淀 notes/environment.md 三条 | 部分交付（中断续作点见「待办」） | 见「验证证据」表 |

### 遗留受限项（当前有效）
- **已定案验收边界（非待办，沿袭）**：①QA-PL-02-LOCALNET 本地网段臂 S；②QA-MG-07 demo 演示臂 S；③demo PTY verify 家族不修；④QA-AB-07 D53 退役留空位；⑤QA-AL-07 TEST-NET 沙箱无可达对端 S；⑥QA-HT-10 稀疏判据 S 兜底；⑦QA-DH-06 采样臂与 DH-03 重宣告二轮臂 S。
- **受限口径登记（沿袭）**：choker 侧入站待决请求 reject 未实现（spawn-and-forget 结构缺席）。
- **本轮继承受限（上轮登记沿袭，未变化）**：沙箱前台窗口 × 4G 内存 × 2 核，单文件全点变异 ≈ 45-50 分钟/文件；软 Gherkin 四件套运行时（schema.py/runtime.py/generator.py/adapter.py/drive.py）为会话级资产未重建（待办③）；cargo-llvm-cov 本轮已装（待办④前提补齐）。
- **本轮新增受限**：本轮 17 个未开工文件变异账本均未建立（.work/ 不随 git/归档流转，账本逐会话重建）；dk5 账本快照仅以数字与文件清单形式随归档/ download/ 流转，mutants.out 运行时账本本体不流转。

### 实现定义值登记（累计，始终最新全量）
- 沿袭 architect 轮登记（无新增——本轮产品逻辑零改动，仅 1 行测试代码修复）。

## 二、当前产出情况

### 本会话产物清单
- `project/ezr/src/app/dialog_keys/mod.rs`：唯一改动 = 1257 行 `let mut d` → `let d`（上轮⑭号测试 bt_trackers_arrow_navigation 遗留 unused_mut，clippy 基线清零所需；净 0 行，产品逻辑零改动面，pristine 逐文件 diff 唯一差异行）。
- `.work/`：`tmp/mutants/dk5`（窄面权威账本 94/104）、`tmp/pristine/ezr`（产品源码字节级备份，194 文件）、`baseline-*.log` 九项基线日志、`dk5-chunk1..6.log`、`dk5-ledger-summary.txt`（账本快照）。
- `project/notes/environment.md`：新增三条经验（config rustflags 数组项禁内嵌空格；mutants stdout 判定行 SIGTERM 缓冲丢失以账本为准；镜像测速三轴当轮复测实例 + expanded_assets 绕 API 限流）。
- 归档外快照：`download/hardender-20261224-2-runtime/dk5-ledger/`（caught/missed/previously_caught/timeout/mutants.json + 全部基线与 chunk 日志）。

### 验证证据
| 验证项 | 结果 | 命令（project/ezr 下；`export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH"` + `RUSTUP_TOOLCHAIN=nightly-2026-12-20` + `CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0`） |
|---|---|---|
| fmt | 0 差异 | cargo fmt --all -- --check |
| clippy | 0 警告 | cargo clippy --all-targets |
| 全量测试 | 3172P/0F/4I（= 交接 3142 + 上轮 15 测试 ×2 载体，复算自洽） | 分目标：libtorrent lib 602P/4I + hardening_protocol 18P + bin ezr 1457P + ezr-fixture 46P + ezr-mktorrent 6P + ezr-proxy 24P + hardening_g_live 1016P + hardening_g_main 2P + hardening_g_proxy 1P |
| 属性测试 | 17P/0F ×3 连绿 | cargo test -p libtorrent --lib property_tests |
| arch_check | 26 条全过 | bash scripts/arch_check.sh |
| mutants --list | 5980 点恒等，>100 点 18 文件逐文件恒等 | cargo mutants --list |
| 加固测试 | 33P/0F（dialog_keys 滤选） | cargo test --bin ezr dialog_keys |
| 变异窄面（dk5 中断时点） | 104 点 = 92 杀 + 2 漏（66:32 / 141:29）+ 10 未处理（307:18×2 / 308:16 / 313:25 / 314:18 / 319:25 / 323:25 / 324:16 / 329:21 / 330:22，全部 modify_dialog_char 面） | cargo mutants -j 1 --no-shuffle --iterate -o <abs>/.work/tmp/mutants/dk5 --file src/app/dialog_keys/mod.rs --cargo-arg=--bin --cargo-arg=ezr --build-timeout 150 --timeout 120 -- dialog_keys（每调用前 rm -rf /tmp/cargo-mutants-ezr-*.tmp；timeout 570 分块前台；账本 lost 时从零重建，--iterate 跨块续跑实测有效：excludes N 单调递增） |

### 对账口径（基线对账）
- 基线九项与 hardender 20261224 首轮 handoff 数字恒等或可复算自洽：3172P = 3142 + 15×2（上轮新增 15 个测试函数经 #[path] 双载体各跑一遍）；5980 点与 >100 点 18 文件清单逐文件恒等；产品树仅 1 行测试修复（净 0 行），无行为改动面。
- 141:29 判定修正：上轮登记「123:29/124:29/141:29 待宽面确认（⑭ 已补齐覆盖）」——本轮 dk5 窄面实测 141:29 在 dialog_keys 滤选下（含⑭）仍 MISSED（123/124 已杀），⑭ 对 141:29（cookies 面 Down 臂删除）无判别力，需 bt_dialog 宽面复跑定性，宽面仍漏则属覆盖缺口需新加固测试或等价论证。

### 本地验证命令清单（最终序列，按序）
1. 语言变异：dk5 上述命令续跑至全量收敛 → MISSED 点 `-F 'src/app/dialog_keys/mod.rs:(66|141):'` 换 `-- bt_dialog` 滤选定向宽面复跑（窄宽并集封账）。
2. 其余 17 文件同法放量（见待办②清单）。
3. 软 Gherkin 变异：APS 四件套运行时重建后 drive.py --level soft --equivalence-filter（四件套契约见 notes/testing.md「APS 软 Gherkin 四件套」条）。
4. CRAP：cargo-llvm-cov 已装（0.9.4；llvm-tools-preview 已随工具链装）→ scripts/filter_lcov.py 段级过滤 + crap_calc.py，锚 = REG(cov=1) 38 恒等（0.9.x 旗标语义漂移与直采管线见 notes/testing.md「工具口径」条）。
5. DRY：PMD CPD `--minimum-tokens 70 -l rust` 同范围同旗标，对 107 组恒等（EXIT=4 属正常）。
6. 加固测试后全量九目标 + 属性 ×3 复跑留证。

### 待办与待批（未完成——下一 hardender 会话按此续作）
1. **dk5 收尾（10 点）**：同一命令 --iterate 续跑一轮（~10 点 × 28s + 基线 134s < 9 分钟单块）；未处理点全部在 modify_dialog_char（307–330 行 ==/</! 算子面），filter `-- dialog_keys` 不变。
2. **MISSED 两点定向宽面**：66:32 + 141:29 合并一次 `-F 'src/app/dialog_keys/mod.rs:(66|141):'` + `-- bt_dialog`（若 bt_dialog 面仍漏，为真覆盖缺口：写最小加固测试（一测一靶，正例触发 + 负例不触发双臂）或作等价论证；141:29 = cookies 对话框 Down 臂删除，疑 ⑭ 测试缺 Down 臂断言——上轮⑭覆盖缺口登记待复核）。
3. **其余 17 文件变异放量**（>100 点清单，升序建议）：ezr-proxy.rs 104（--cargo-arg=--bin ezr-proxy 单独构建）、worker.rs 113、bt_tree.rs 116、ui/text.rs 122、tick.rs 124、popups.rs 127、dialogs.rs 127、routing.rs 136、planner/mod.rs 138、download.rs 152、model/config.rs 174、ui/bt_dialog.rs 182、app/bt_dialog.rs 203、multiline.rs 215、scrollbar.rs 223、textfield.rs 226、mouse.rs 241。跑法沿 dk5 命令换 --file 与滤选串（每文件 ~45-50 分钟 ≈ 6 块 ×570s）；窄面漏点先 -F 定向宽面复跑再补测试或等价论证。每文件账本独立 -o 目录（.work/tmp/mutants/<名>）。
4. **软 Gherkin 变异**（最终序列②）：APS 仓+patch 已就位（bb tasks 探针过），四件套运行时按 notes/testing.md「APS 软 Gherkin 四件套」契约重建（schema/runtime/generator/adapter/drive.py 落 .work/tmp/）与 gherkin-mutator 项目适配器（per-job 隔离、metadata 协议）未构建；--level soft --equivalence-filter 差分运行与守恒对账未跑；跑完 git checkout -- project/features/ 恢复 stamp 回写。
5. **CRAP 锚核对**（最终序列③）：cargo-llvm-cov 0.9.4 已装 + llvm-profdata/llvm-cov 已在位（注意 0.9.x --no-run 语义漂移，直采管线见 notes）；scripts/filter_lcov.py 段级过滤 + crap_calc.py <lcov> <src_root>（尾参必带），锚 = REG(cov=1) 38 恒等。
6. **DRY 恒等核对**（最终序列④）：PMD 7.30.0 已装，`pmd cpd --dir <project/ezr 绝对路径> --language rust --minimum-tokens 70` 对 107 组恒等（组数对扫描范围极度敏感，同范围同旗标；对账按形状四元组集合差）。
7. **加固测试后全量复跑**：新增测试落地后全量九目标 + 属性 ×3 复跑留证（测试新增不触产品行为，预期 = 3172 + 新增数×载体数）。
8. **收尾零改动证明**：pristine 逐文件 cmp（预期唯一差异 = dialog_keys/mod.rs 1 行 mut 修复 + 新增加固测试文件/行）。

### 移交建议
- 续跑 `bin/swarm begin six-pack/hardender`（上游交接 = 本文件）按待办①→⑧顺序续作；全部收敛后最终序列（变异→软 Gherkin→CRAP→DRY）走完后移交 six-pack/QA。
