# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/hardender（20261207 真幸存补杀 + mock fixture 深收敛轮）——已完成**
> 路径：specifier ✓ → coder ✓ → cleaner ✓ → architect ✓ → hardender ✓ → QA ✓ → coder（修改任务三 bug 修复轮）✓ → coder（BT 勾选分块视图修复轮）✓ → coder（HTTP 并发热调收敛轮）✓ → cleaner（chunk_done 收敛轮）✓ → architect（遗留清理轮）✓ → architect（测试基建迁移轮）✓ → hardender（20261205 变异加固轮）✓ → hardender（20261206 遗留清理轮）✓ → **hardender（本轮，⑪补杀 + ⑧深收敛）** ✓
> 会话：six-pack-hardender-20261207（上游交接 = handoff.md 历史总账 + 操作者 chat 指令「执行 six-pack/hardender，清理所有属于本角色的遗留和待办；全程前台串行，不并发不后台；ezr 不做旧版本兼容；如有不得不产生的待办与遗留须在 CHAT 详述」）
> 环境：nightly 1.102.0-nightly（61893d563；rust-toolchain.toml 钉定；rustup dist = TUNA 前台装齐）+ rsproxy sparse registry + lld 桥（~/.local/bin/ld.lld）+ 工具装机 = cargo-mutants 27.1.0 / cargo-llvm-cov 0.9.3（gh-proxy 预编译直链落 ~/.cargo/bin）+ PMD 7.29.0（gh-proxy 直链实名 pmd-dist-7.29.0-bin.zip，testzip 验整，.tools/pmd-bin-7.29.0）+ bb 1.13.230（.tools/bin/bb）+ APS 仓库（gh-proxy clone + 授权 patch 干净应用，bb test 51 assertions 全绿）
> 本轮产品面改动 = **纯测试面**：dkil 补杀测试 3 枚（download.rs tests）+ ⑧fixture 四单源机械等价重构（mod.rs / engine_backfill.rs / support.rs / tests.rs / hardening_g_live.rs / tests/tests/mod.rs shim 全为测试基建）；pristine 逐文件 cmp 证产品区零改动，全量回归复跑证零行为差异

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器。需求权威 = `mission.md`（v1.68）+ `mission/phase-05.md`（v1.6）+ `mission/phase-01.md`；ezr 不做旧版本兼容沿袭（操作者重申）。
- 本轮任务（操作者指令）：执行 six-pack/hardender 并清理所有属于本角色的遗留和待办（⑪真幸存 6 体补杀 + ⑧mock fixture 深收敛）；全程前台串行，不并发不后台。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| （历轮至 hardender 20261206） | 规格三层 + 产品端实现 + 四轮 bug 修复 + 测试基建迁移 + 变异加固（263 体差分 + ⑨十格收口 + R7/R8 manifest 94 位点全判）+ ⑩软 Gherkin 348 收口 + DRY 归零 | 已交付 | bin 1442P/0F + g_live 1027P + clippy 0 + arch_check 20 规则 + CPD 244 + 软 Gherkin 348 全杀/17 过滤（历轮 handoff 归档） |
| **hardender 补杀收敛轮（本轮，20261207）** | ⑪真幸存 6/6 补杀（3 dkil 测试，三态实证 + cargo-mutants 定向收编）+ 190:9×2 等价宽面复证 + ⑧mock fixture 四单源收敛（CPD 244→233）+ ⑦CRAP 复核恒等 + 哨兵漂移面实测（348 与上轮逐项一致） | 已交付 | bin **1445P**/0F（+3 dkil）+ g_live **1030P**（+3 收编）+ 89P/2P/15P/2P/1P + clippy 0 + fmt 无 diff + arch_check 全过 + CPD **233** + CRAP 9.38 恒等 |

### 遗留受限项（当前有效）
- **①13-http-turbo PTY runner 欠账（沿袭，移交首位）——归属 QA 执行层**：20 场景 runner 构建（判据 qa/13 v1.3 全文 + features/13 v1.67）。hardender SKILL 明令「忽略 specifier 的端到端 QA 套件；不要实现、运行或维护 QA 套件检查」——该欠账不属 hardender 职责边界，本轮未越权处理；归 QA 轮或操作者另行指派角色。
- **②CPD 存量口径（本轮更新）**：总数 **233** = 产品侧 + 测试 fixture 侧（PMD CPD，min-tokens 70，EXIT=4 属正常）。244→233 差额 = ⑧四单源收敛（请求读骨架 8 处 + body 写循环 3 处 + Failed 等待循环 3 处 + read_range_header 折叠删除）；涉 supervisor/mod.rs 余 21 组为 opts 参数化响应构造区与形状分歧对——强提取引入闭包链违反参数链纪律，维持现口径不再收敛。
- **③测试基建迁移**：已销项（上游 architect 轮）。
- **④单流降级路径不感知代理热切（沿袭）**：不变，实际影响面 ≈ 0。
- **⑤QA-MT-03 的「暂停→恢复」绕过手法已过时（沿袭）**：归 specifier 轮按需处理（非本角色）。
- **⑥handoff 总账自洽纪律（沿袭有效）**：总账数字必须能从分项明细复算自洽。
- **⑦supervise comp=9 / worker 退场区 CRAP（本轮复核后维持登记）**：llvm-cov 全 bin 实测 supervise 区（download.rs 578-699）行覆盖 0.8333（仅 DA 行口径；missed 行集 {633, 647, 673-692 区间内全部 DA 行} 与登记恒等）→ CRAP = 81×(1−cov)³+9 = **9.38**（登记口径 9.39/9.01）→ 维持「调度核心连贯单元、拆分引入 7 参链违反参数链纪律」不拆登记；take_id 720-729 DA 行 100% 覆盖。
- **⑪闭合说明（本轮销项）**：真幸存 6 体全部 caught（312:5×2 + 336:23 守卫→false + 336:49×3，另有 336:23 守卫→true 与 336:37 `&&`→`||` 同批 caught——两体历史已杀不在移交清单，本轮账面再次 caught 自洽）；**190:9 learn_ranges 体替换 true/false 维持等价登记**（本轮宽面 = 全量 supervisor::tests 91s×2 复证存活；等价论证沿袭：双调用点 worker.rs:266/284 均忽略返回值；失效条件 = 出现消费返回值的调用点或 worker 探针语义变更 → 直接转真突变体须回补）。
- **⑫软 Gherkin 四件套执行层重建（本轮新登记，移交）**：四件套（generator.py / adapter.py / drive.py + runtime.py 含 **closed-域与 open_int 域值表**）为会话级资产，随旧沙箱丢失。本轮以哨兵 worker 实测：22 feature 复用/漂移判据全部健康，漂移面 = **348 格**（config-template 152 / http-turbo 62 / persistence 66 / ui-pieces 22 / resume-sidecar 18 / add-task 10 / reload-config 10 / bt-engine 3 / retry-backoff 2 / ui-conns 2 / download-engine 1——与 20261206 登记逐项一致）+ 11 feature 全复用（executed=0）。**漂移格复判缺执行层，未产生任何 verdict（哨兵 fail-loud，绝不伪造）**。重建契约见 notes/testing.md（928 行接口契约清单 + 1262 行 soft 条目 + 20261207 追加）；closed-域表内容须从 qa/01-*.md 规程重新推导（不得凭语义猜测拼装）。

### 实现定义值登记（累计覆盖为最新全量）
- D95–D107 沿袭有效（操作者否决窗口开放）。**本轮无新增 D 值**：补杀与 fixture 收敛属测试面，产品行为零改动。

## 二、当前产出情况

### 本会话产物清单（20261207 hardender 补杀收敛轮）
1. **⑪补杀测试 3 枚**落 `src/engine/supervisor/download.rs` tests 模块（dkil_ 前缀，一测一靶，start_paused 虚拟时钟 0.03s）：
   - `dkil_first_try_retries_transient_failures_up_to_the_ladder_bound`（5 次瞬态失败后恢复，断言 Ok 且恰 MAX_RETRIES+1=6 次尝试——杀守卫→false、`<`→`==`、`<`→`>`）；
   - `dkil_first_try_gives_up_right_after_the_ladder_bound`（6 次瞬态失败后放弃，断言 Err 且次数恒等——杀 `<`→`<=`、整守卫→true、`&&`→`||`）；
   - `dkil_direct_client_builds_for_hostname_and_rejects_unparsable_url`（hostname 得 Some + 空串得 None 双断言——杀 →None 与 →Some(Default)）。
   - 三态实证：pristine 3P → 手工注入 `<=` 后越界测试红 → 手工注入 direct_client→None 后 hostname 测试红 → 恢复字节恒等；cargo-mutants 定向账（-F 190|312|336，dkil_ 窄滤选）10 体 8 caught / 2 missed，190:9×2 宽面（全量 supervisor::tests 91s）复证存活维持等价。
2. **⑧mock fixture 四单源收敛**：
   - `support::read_mock_request`（请求读骨架 8 处单源：mod.rs mock_server/redirect/first-flag×3/seq-server + engine_backfill×2；返回双层 Option——外层 None = 无请求行、内层 Option = Range 捕获；read_range_header 折叠删除）；
   - `support::serve_mock_body`（body 写循环 3 处单源：fill 闭包参数化避免第三份拷贝、inclusive end 统一排他 limit、慢速 sleep 时序无观察差）；
   - `wait_failed_downloaded`（supervisor::tests Failed 等待循环 3 处单源：panic 消息参数化）；
   - mock_server opts 矩阵响应构造区与形状分歧对不强行提取（参数链纪律），CPD 244→233。
3. **双树 support 单源桥接**：`src/tests.rs` support 提 pub(crate) + `tests/tests/mod.rs` 物理 shim + `tests/hardening_g_live.rs` 一行挂载——g_live 白盒树经 crate::tests::support 引用同一单源（内联嵌套模块 #[path] 的 .. 上逃逸被 rustc 拒，物理 shim 为唯一解，实证见 notes/environment.md）。
4. **软 Gherkin 哨兵漂移面实测**（哨兵 fail-loud，无 verdict 伪造）：漂移 348 格与 20261206 逐项一致 + 11 feature 全复用（executed=0、SkippedScenarios 全）——复用机制确定性复现，本轮零新增漂移；复跑后 features 字节原样恢复（git status 干净）。
5. **最终验证序列**（SKILL 硬性顺序，⑧ 重构后树上执行）：cargo-mutants（新账 8 caught + 2 等价）→ 软 Gherkin（哨兵漂移面）→ CRAP（⑦ 复核恒等）→ DRY（CPD 233）。
6. **经验沉淀**：notes/testing.md（补杀合成闭包配方 + fn 体替换定位行惯例 + 哨兵协议 + 四单源落点 + CRAP 恒等 + 双树双计数自洽）+ notes/environment.md（镜像复测 + 资产实名漂移 + APS 布局 + 内联 #[path] 探针 + shim 解 + 磁盘与 profraw）+ INDEX.md 同步。

### 验证证据
| 验证项 | 结果 | 命令（cwd = project/ezr，前台串行，CARGO_INCREMENTAL=0 + DEV/TEST_DEBUG=0） |
|---|---|---|
| clippy --all-targets | 零警告 | `cargo clippy --all-targets` |
| rustfmt | 无 diff | `cargo fmt --check` |
| 产品 bin 全量单测 | **1445P / 0F**（1442 基线 + 3 dkil） | `cargo test --bin ezr` |
| 属性测试独立命令 | **89P / 0F** | `cargo test --bin ezr -- property_tests` |
| 引擎级 TDD 双测 | 2P | `cargo test --bin ezr -- regrow_converges can_grow_mirrors` |
| ezr-proxy bin 自身测试 | 15P / 0F | `cargo test --bin ezr-proxy` |
| dkil 补杀专项入口 | 3P / 0F（0.03s） | `cargo test --bin ezr -- dkil_` |
| hardening_g_live | **1030P / 0F**（1027 + 3 收编自洽） | `cargo test --test hardening_g_live` |
| hardening_g_main | 2P / 0F | `cargo test --test hardening_g_main` |
| hardening_g_proxy | 1P / 0F | `cargo test --test hardening_g_proxy` |
| 架构边界 | 20 规则全过 | `bash scripts/arch_check.sh` |
| DRY | **233 组（244→233）** | `.tools/pmd-bin-7.29.0/bin/pmd cpd --dir src --language rust --minimum-tokens 70`（EXIT=4 属正常） |
| CRAP ⑦ 复核 | supervise 0.8333 / missed 行集恒等 / take_id 100% / 9.38 恒等 | instrument-coverage 手工管线（见四要素②）+ `python3 project/qa/runners/crap_calc.py <lcov> src` |
| 变异账目 | manifest 外 ⑪ 位点 10 体：8 caught + 2 等价（宽面复证） | 见四要素②复现方法 |
| 软 Gherkin 复用/漂移面 | 348 漂移（与上轮逐项一致）+ 11 feature 全复用 + 0 verdict 伪造 | 见四要素②哨兵协议 |
| APS 工具链 | bb test 51 assertions 全绿 | `.tools/Acceptance-Pipeline-Specification` 内 `PATH 含 bb` + `bb test` |
| pristine 零改动 | 产品区字节恒等，差异仅 5 个测试面文件 + tests/tests 新目录 | `diff -rq .work/tmp/pristine/src project/ezr/src` 等（会话级） |
| feature 字节原样 | git status project/features/ 干净 | 哨兵复跑后 `git checkout --` 恢复 |

### 对账口径
- bin：1442 → **1445**（+3 = dkil 三测试）；g_live：1027 → **1030**（同 3 枚经白盒树收编，双计数自洽）。
- 变异：⑪ 移交清单勘误——上轮「5 体」实为 **6 体**（312:5×2 + 336:23→false + 336:49×3，工具账为准）；本轮 6/6 caught，另有 336:23→true、336:37 两体（历史已杀）再次 caught 自洽；190:9×2 等价维持；manifest（94 位点）本轮未动、沿袭零非等价存活。
- CPD：244 → **233**（⑧ 四单源收敛差额；涉及 supervisor/mod.rs 与 engine_backfill 的克隆族 30→21）。
- CRAP：supervise 区 0.8333/9.38 与登记恒等（missed 行集语义恒等，行号无漂移——本轮改动全部位于测试区）。
- 产品行为面：**零行为变化**（pristine cmp 仅测试面；全量回归双树复跑绿）。

### 待办与待批（未决项）
- **⑫四件套执行层重建轮（移交，首位建议）**：漂移 348 格复判需按 notes/testing.md 契约重建 runtime.py（closed-域/open_int 域值表从 qa/01-*.md 规程重新推导）+ generator/adapter/drive 三件——**操作者裁决项**：重建轮归属（hardender 或 QA 执行层）与时机；本角色不凭语义猜测拼装域值表（伪判据风险），故本轮以哨兵实测漂移面收口。
- **①13-http-turbo runner 的角色归属提示（沿袭欠账，非本角色职责）**：runner 构建属 QA 执行层（hardender SKILL 明令忽略 QA 套件）——是否单独立 QA 轮待操作者决定。
- **上轮 handoff 数字勘误（已在本轮对账修正）**：⑪移交清单「5 体」应为 6 体；上轮「待批 5 体补杀决策」已由本轮操作者指令（清理所有属于本角色的遗留）授权并执行完毕。

### 移交建议
- 下一会话优先级建议：⑫四件套执行层重建轮（漂移 348 格复判，hardender/QA）→ 13-http-turbo runner 构建轮（QA，①首位欠账）→ 规格文字收口轮（⑤，specifier）。
- 回归确认复用四要素①命令清单（**bin 权威计数已更新为 1445、g_live 1030**）。
- 变异续跑口径沿袭：cargo-mutants `-j 1` + 共享 CARGO_TARGET_DIR + `--baseline skip -t 60` + `--iterate`（置于 `--` 前）+ 分块前台落盘 + ledger 并集；**fn 体替换位点圈定前先 `--list` 校准定位行（体首行 = 签名行 +1）**。
- 测试支撑层入口 = `crate::tests::support` 沿袭（bin 树）+ g_live 白盒树经 tests/tests/mod.rs shim 同源；加固测试落 src 内 tests 模块即双树双计数（对账两处同增量即自洽）。

