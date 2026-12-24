# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/hardender（20261224 变异加固轮）**
> 路径：specifier（20261221）✓ → coder（20261222 系列四轮）✓ → specifier（20261222-4）✓ → coder（20261223 门控）✓ → coder（20261223-2 精简）✓ → coder（20261223-3 BT 三项修复）✓ → coder（20261223-4 经验库精简）✓ → cleaner（20261223 清理轮）✓ → coder（20261224 bug 修复轮）✓ → specifier（20261224 锁值与遗留收口轮）✓ → specifier（20261224-2 裁决落实）✓ → coder（20261224-2 规格面顺手项消化轮）✓ → cleaner（20261224 清理轮）✓ → architect（20261224 架构评审与改进轮）✓ → **hardender（本轮 20261224，未收敛见「待办」）**
> 会话：six-pack-hardender-20261224（上游交接 = architect 20261224 轮 handoff + 操作者 chat 指令「执行 six-pack/hardender，遇到问题在合理和正确的前提下自行决策，解决遗留问题，参考 libtorrent2.1.x 源码；不并发、不后台」）
> 环境：新沙箱 git clone --depth 1 原样重建；rustup 1.29.4 经 aliyun 镜像装入（实测最快 ~33MB/s，rustup-init 直链 `/rustup/rustup/dist/<arch>/` 双层布局）；钉版 nightly-2026-12-20（rustc 1.103.0-nightly 1e69bab43，rustfmt/clippy/llvm-tools-preview）经 USTC dated dist 装入，stable 已卸、default=钉版；cargo registry：rsproxy sparse 拉 rfc6979 0.4.0 大文件 502 → 切 aliyun sparse（sparse+https://mirrors.aliyun.com/crates.io-index/）后通过；rust-lld 桥接 ~/.local/bin/ld.lld（PATH 含 ~/.local/bin）；度量工具本轮新装：cargo-mutants 27.1.0（GitHub 预编译直链落 ~/.cargo/bin）、PMD 7.30.0（.tools/pmd-bin-7.30.0，java 21 直跑）、bb 1.13.232（.tools/bin/bb）+ APS 仓 clone 至 .tools/Acceptance-Pipeline-Specification 并 apply project/qa/aps-mutator-equivalence-extension.patch（3 文件，bb tasks 探针过）；顺序执行不并发、全程前台

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 MDM 移植 + BT 引擎 + TUI + libtorrent crate 协议核心）。需求权威 = `mission.md`（v1.87）+ `mission/phase-01.md`（v1.62）+ `phase-02.md`（v1.31）+ `phase-03.md`（v1.10）+ `phase-04.md`（v1.2）+ `phase-05.md`（v1.7）；ezr 不做旧版本兼容。
- ezr-demo：仓内 TUI 界面演示原型（永久豁免六包各角色，历轮零触碰沿袭）。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| 历轮至 architect（20261224） | 规格三层 + 产品全量实现 + libtorrent crate + 修复族（D151–D183）+ 测试 + tracker 池参数包结构体化 + arch_check 规则 26 + 属性测试 libtorrent 17 个 | 已交付（归档沿袭） | 上轮口径：fmt 0 + clippy 0 + 全量 3142P/0F/4I + CPD 107 组 + mutants 5980 点/18 文件 + arch_check 26 条全过 |
| **hardender（本轮 20261224）** | ①环境与工具链全量重建（见上）；②基线先行全套复核（见「验证证据」）；③变异校准轮（known-answer 探针，runner 判定可信）；④dialog_keys/mod.rs 窄面（dialog_keys 滤选）+ bt_dialog 宽面定向差分变异；⑤14 条加固测试新增（+375/−0 行，产品逻辑零改动）；⑥陈旧副本事故发现与处置（dk 账本封存 → dk5 干净重跑，经验入 notes/environment.md） | 部分交付（dialog_keys 未收敛，其余 17 文件未开工） | 33P/0F（dialog_keys 滤选）+ fmt 0 + clippy 0 + pristine diff 仅测试新增；dk5 账本 51 点测毕 = 47 杀 + 4 漏 |

### 遗留受限项（当前有效）
- **已定案验收边界（非待办，沿袭）**：①QA-PL-02-LOCALNET 本地网段臂 S；②QA-MG-07 demo 演示臂 S；③demo PTY verify 家族不修；④QA-AB-07 D53 退役留空位；⑤QA-AL-07 TEST-NET 沙箱无可达对端 S；⑥QA-HT-10 稀疏判据 S 兜底；⑦QA-DH-06 采样臂与 DH-03 重宣告二轮臂 S。
- **受限口径登记（沿袭）**：choker 侧入站待决请求 reject 未实现（spawn-and-forget 结构缺席）。
- **本轮新增受限**：沙箱 5.5 分钟前台窗口 × 4G 内存 × 2 核，单文件全点变异 ≈ 45 分钟/文件——本轮仅 dialog_keys/mod.rs 进入权威账本（见待办①②）；软 Gherkin 四件套运行时（schema.py/runtime.py/generator.py/adapter.py/drive.py）为会话级资产未重建（待办③）；cargo-llvm-cov 未装（CRAP 管线依赖，待办④）。

### 实现定义值登记（累计，始终最新全量）
- 沿袭 architect 轮登记（无新增——本轮产品逻辑零改动）。

## 二、当前产出情况

### 本会话产物清单
- `project/ezr/src/app/dialog_keys/mod.rs`：+375/−0 行，全部为 `mod dialog_key_tests` 内加固测试新增（14 条），产品逻辑零改动（pristine 逐文件 diff 证明：全部产品树仅该文件有差异且全为新增行）。测试与目标位点：①`bt_list_arrow_navigation_and_expand`（88/89/90/91 臂 + 88:59 负号）；②`bt_trackers_arrow_navigation`（105–108）；③`cookies_arrow_navigation`（121/122）；④`bt_conns_field_up_home_not_trackers_branch`（98:21 `&&→||`）；⑤`url_change_syncs_default_conns_http`（20:9 体删除；BT 20 臂系 phase-02 预留位，mission.md:120，断言仅 http 臂）；⑥`bt_alt_enter_outside_trackers_does_not_newline`（159:21）；⑦`cookies_newline_cap_shows_toast`（171:28，MULTI_MAX_LINES=64）；⑧`non_add_dialog_backspace_does_not_sync_conns`（191:25/44）；⑨`add_dialog_backspace_syncs_default_conns`（191:53）；⑩`cookies_delete_key_edits_content`（199:49）；⑪`cookies_home_end_row_navigation`（208:49/217:49；**set_text 必须先于 focus_field，否则 Home 无判别力**）；⑫`control_char_not_inserted_into_cookies_add/_modify`（291:16/324:16，判定待 dk5 重验）；⑬`delete_dialog_key2_cancels`（229:21；'2' 臂语义=删除并清理文件非取消）；⑭`cookies_left_right_and_text_down_navigation`（123/124/141 缺口覆盖，杀灭验证待跑）。
- `.work/`：`mutants/dk5`（权威窄面账本）、`mutants/dk2`（bt_dialog 宽面定向账本）、`mutants/dk-stale-mtime`（陈旧源事故账本，封存仅供参考）、`logs/`（全套基线与变异日志）、`tmp/pristine/`（产品源码字节级备份）。
- `project/notes/environment.md`、`testing.md`：本轮经验沉淀（陈旧副本陷阱、加固测试写法三条）。

### 验证证据
| 验证项 | 结果 | 命令（project/ezr 下；`export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH"` + `CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0`） |
|---|---|---|
| fmt | 0 差异 | cargo fmt --all -- --check |
| clippy | 0 警告 | cargo clippy --all-targets |
| 全量测试 | 3142P/0F/4I 恒等 | 分目标：libtorrent lib 602P/4I + hardening_protocol 18P + bin ezr 1442P + ezr-fixture 46P + ezr-mktorrent 6P + ezr-proxy 24P + hardening_g_live 1001P + hardening_g_main 2P + hardening_g_proxy 1P |
| 属性测试 | 17P/0F ×3 连绿 | cargo test -p libtorrent --lib property_tests |
| arch_check | 26 条全过 | bash scripts/arch_check.sh |
| mutants --list | 5980 点/18 文件恒等 | cargo mutants --list |
| 加固测试 | 33P/0F（dialog_keys 滤选） | cargo test --bin ezr dialog_keys |
| 变异窄面（dk5 权威） | 51 点测毕：47 杀 + 4 漏（66:32/123:29/124:29/141:29） | cargo mutants -j 1 --no-shuffle --iterate -o <abs>/.work/tmp/mutants/dk5 --file src/app/dialog_keys/mod.rs --cargo-arg=--bin --cargo-arg=ezr --build-timeout 150 --timeout 120 -- dialog_keys |
| 变异宽面定向（dk2） | 17 点定向：66:32/91:29/107:29 杀 | 同 dk5 命令换 -o dk2、-F 'src/app/dialog_keys/mod.rs:(20\|66\|88\|89\|90\|91\|98\|105\|106\|108\|121\|122\|123\|124\|140\|141):' -- bt_dialog |

### 对账口径（基线对账）
- 基线九项与 architect 轮 handoff 数字逐字恒等（3142P/0F/4I 分项复算自洽；5980 点与 >100 点 18 文件清单逐文件一致）。本轮产品树仅 +375 行测试（−0 行），无行为改动面。

### 待办与待批（未完成——下一 hardender 会话按此续作）
1. **dialog_keys/mod.rs 收敛**（104 点）：dk5 账本 51 点测毕，剩 ~53 点未跑（同一命令 --iterate 续跑即可，自动跳过已杀）。dk 面漏点 4 个中 66:32 已由 dk2 杀灭（并集口径已灭）；**123:29/124:29/141:29 待宽面确认**——覆盖缺口已由⑭号测试补齐，只需对这三行一次 -F 复跑验证翻转即结案。
2. **其余 17 文件变异放量**（>100 点清单，升序建议）：ezr-proxy.rs 104（需 --cargo-arg=--bin ezr-proxy 单独构建）、worker.rs 113、bt_tree.rs 116、ui/text.rs 122、tick.rs 124、popups.rs 127、dialogs.rs 127、routing.rs 136、planner/mod.rs 138、download.rs 152、model/config.rs 174、ui/bt_dialog.rs 182、app/bt_dialog.rs 203、multiline.rs 215、scrollbar.rs 223、textfield.rs 226、mouse.rs 241。跑法沿 dk5 命令换 --file 与滤选串；窄面漏点先做 -F 定向宽面复跑（邻接模块杀手是常态，如 bt_dialog 面杀 dialog_keys 点）再补测试或等价论证。
3. **软 Gherkin 变异**（最终序列②）：APS 仓+patch 已就位（bb tasks 探针过），四件套运行时按 notes/testing.md 契约重建与 gherkin-mutator 项目适配器（per-job 隔离、metadata 协议，落 .work/tmp/）未构建；--level soft --equivalence-filter 差分运行与守恒对账未跑。
4. **CRAP 锚核对**（最终序列③）：需 cargo-llvm-cov（未装；装后先 rustup component add llvm-tools-preview 防首跑交互挂死）+ scripts/filter_lcov.py 段级过滤 + crap_calc.py，锚 = REG(cov=1) 38 恒等。
5. **DRY 恒等核对**（最终序列④）：PMD 7.30.0 已装，跑 CPD（--minimum-tokens 70 -l rust 同范围同旗标）对 107 组恒等。
6. **加固测试后全量复跑**：本轮新增测试后仅复核 dialog_keys 滤选面（33P）；全量九目标与属性 ×3 需重跑留证（预期恒等，测试新增不触产品行为）。
