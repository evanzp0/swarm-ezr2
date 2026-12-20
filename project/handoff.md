# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/coder（20261220 遗留销项轮：交接遗留两条销案——nightly 1.103 lint 漂移双销 + demo 镜像漂移两处；mission v1.81 只读）**
> 路径：specifier（20261217 锁值同步）✓ → coder（20261218 crate 化轮）✓ → coder（20261218 余量移植轮）✓ → coder（20261219 轮二～轮十一）✓ → specifier（20261219/20 收口一轮）✓ → specifier（20261220 收口二轮）✓ → specifier（20261220 收口三轮）✓ → **coder（本轮，20261220 遗留销项轮）**
> 会话：six-pack-coder-20261220-leftover-closeout（上游交接 = project/handoff.md 收口三轮产物 + 操作者 chat 指令「执行 six-pack/coder，自行决策解决遗留问题」；授权轴与收口二/三轮同源——交接遗留销案清单 + FR-03-14⑤⑥ demo 面为既定授权面，本轮零越界改动）
> 环境：fresh git clone（gh-proxy 前缀）起点，.tools/.work 全缺按配方复刻——stable 1.100.1 开工即在位（rustup 1.29.4）+ nightly **1.103.0-nightly (1e69bab43 2026-12-19)** 经 rsproxy 官方双变量前台补装（与收口三轮基线同 commit）；bb v1.12.197 + APS clone 落 .tools/（gh-proxy ~1 分钟）；cargo rsproxy sparse 零失败；cargo 须 PATH 注入；RAG 索引重建 284 文件/3023 分块（产出后增量刷新）。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 MDM 移植 + BT 引擎 + TUI）。需求权威 = `mission.md`（**v1.81**）+ `mission/phase-01.md`（v1.61）+ `phase-02.md`（v1.30）+ `phase-03.md`（v1.6）+ `phase-04.md`（v1.0 定稿 + 定案注记 + 定案补记）+ `phase-05.md`（v1.7）；ezr 不做旧版本兼容（操作者钦定沿袭）。
- ezr-demo：仓内 TUI 界面演示原型（镜像参照物）。本轮触 meta.rs 文案 + ui/mod.rs 守卫 + docs 设计规范三文件（FR-03-14⑤⑥ 授权面）。
- 前轮链条：specifier（20261217 锁值同步）✓ → coder（20261218 crate 化轮）✓ → coder（20261218 余量移植轮）✓ → coder（轮二～轮十一）✓ → specifier（收口一轮）✓ → specifier（收口二轮）✓ → specifier（收口三轮）✓ → **coder（本轮：遗留销项轮）**。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| 历轮至 20261219 第十一轮 | phase-01/02/03/05 规格三层 + 产品端全量实现 + MDM 引擎 + 加固测试族 + libtorrent crate + BEP-52 全链 + v2-only 磁力 + mktorrent + hybrid + rendezvous + uTP 全链 + PEX 对齐 + socks5 UDP/hub 透传 + v6 双栈 + BEP-47 | 已交付（历轮 handoff 归档） | crate 342P + bin 1620P + 集成 2876P（轮十一基线） |
| specifier（收口一轮～三轮，20261219/20） | phase-04 v1.0 定稿 + mission v1.79–v1.81 + v2-only 磁力规格三层回补 + 授权模板对齐落地（227 行钦定文本）+ 过期内容清扫 + QA-PC-13 三方对账拨正 | 已交付 | APS 8/8 + template_ 族 11P + QA-CT 5P + 上轮 handoff 为准 |
| **coder（本轮，20261220 遗留销项轮）** | ①**nightly 1.103 lint 漂移双销**：pieceio.rs `UploadSrc::Zeros.dst` 字段级 `#[allow(dead_code)]`（字段仅 derive(Debug) 展开与测试模式匹配使用，沿 conn.rs:162 先例，零行为）+ ezr-mktorrent.rs:157 `bool_assert_comparison` 机械改写 `assert!`（轮十一 crate 面同 lint 的 bin 面残留，交接「1 warning」系 build 口径、clippy --all-targets 口径另有此条）；②**demo 镜像漂移两处销案（FR-03-14⑤⑥）**：meta.rs 零连接文案 `未发现 peer，持续重试中…` → `正在发现并连接 peer…`（D123②③ v1.3 八轮口径，与产品 popups.rs:148 同构）+ ui/mod.rs 守卫同步（文案断言三处 + bar 全宽 58→63 列/填充 29→31 按 META_W=69 实渲染值 + 新增「窗口 69×9」守卫断言补 demo 侧，v1.3 ①「双侧锁定」补全）+ docs 设计规范现行化（§6.14 尺寸 64×9→69×9、内框 62×7→67×7、bar 全宽 58→63 列、零连接文案改版 + §4.3 尺寸表/定版速查同步 + 修订头注 v1.74，历史注记不改写） | 已交付 | 见下验证证据 |

### 遗留受限项（当前有效）
- **交接遗留清单余量（均沿袭未动）**：QA fixture 可执行化（qa/17 runner 套件新建 + 「先试 uTP 回退 TCP」「PEX 旗标新语义」「协议列 uTP」「QA-MG-08 v2 磁力链路」等新判据接线 + **qa/01-persistence runner `_case_13` 键集补齐（+8 键 = 发现四键 + 回补四键，含 upnp/natpmp 真值臂 toast 干扰面评估）**——全部归 QA 轮）；demo PTY verify 家族沿袭失败（20261110 裁决不修）；LSD 多播端到端沙箱受限；引擎编排层下沉 libtorrent（需先解耦 EngineShared/sidecar/testenv，大重构项）。
- 工具链：cargo 须 PATH 注入（project/ezr/scripts/env.sh 或 export PATH=$HOME/.cargo/bin:$PATH）；APS 工具链 `.tools/bin/bb` + `.tools/Acceptance-Pipeline-Specification`（本轮复刻）；runner 前置双二进制（本轮 build 已产 target/debug/ezr 与 ezr-fixture 同 env 工件）+ pyte/wcwidth（本沙箱未装，QA 轮开工 aliyun pip 补装）。
- 环境纪律沿袭（详见 notes/environment.md）：被杀任务段产物视为零、前台 ≤595s 分块；磁盘 9.9G 盘余量敏感（本轮全程峰值 68%/余 3.0G）；测试输出重定向日志后读取；bash 回显吞 `[m`/`[h` 序列——文件核对用 Read/python 布尔探针；rm -rf 纪律。
- 本轮无 blocked 事项。

### 实现定义值登记
- **D151–D162 实现定义值与 D163–D166 常量登记定案沿袭生效**（phase-04 §3）；features/01-config-template v1.69 钦定文本（227 行/45 键/48 取值范围注释）为产品端实况——本轮产品全量测试（含 template_ 族）零改动全绿背书。
- phase-02 既有 D44–D109、phase-03 既有 D120–D150 与 phase-05 既有 D91–D100 不变；本轮零新增登记（lint 机械对齐 + demo 同构落地均属既定钦定值/规格面执行，非新定义值；demo docs 修订以 v1.74 头注承载，phase-03 v1.3 ①②钦定值不变）。

## 二、当前产出情况

### 本会话产物清单
1. `project/ezr/src/bt/engine/pieceio.rs`：`UploadSrc::Zeros.dst` 字段级 `#[allow(dead_code)]`（1 处属性，零行为面）。
2. `project/ezr/src/bin/ezr-mktorrent.rs`：测试断言 `assert_eq!(pad.attrs.pad, true)` → `assert!`（1 行，测试代码零行为面）。
3. `ezr-demo/src/ui/meta.rs`：零连接文案改版（1 行字符串，D123②③ v1.3 口径）。
4. `ezr-demo/src/ui/mod.rs`：元数据窗口守卫同步（文案断言三处 + bar 几何 58→63 列/填充 29→31 + 「窗口 69×9」守卫新增，共 4 处断言编辑）。
5. `ezr-demo/docs/ezr-demo UI界面及交互设计规范.md`：§6.14 尺寸/内框/bar 全宽/零连接文案现行化 + §4.3 尺寸表与定版速查同步 + 修订头注 v1.74（历史注记 v1.73 段不改写）。
6. `project/notes/testing.md` +1 节（2 条）、`notes/environment.md` +1 节（4 条）、`notes/INDEX.md` 轮条目。
7. `project/handoff.md`：本文件。
8. `.tools/`：bb v1.12.197 + Acceptance-Pipeline-Specification（工具缓存，不进归档包）。
9. 既有测试零删除；产品行为零改动（两处均为属性/测试断言）；demo 行为面仅零连接文案字符串（守卫全绿）。

### 验证证据
| 验证项 | 结果 | 命令/方法（cwd = project/ezr 或 ezr-demo，可复现） |
|---|---|---|
| 产品 build 零警告 | **PASS**（0 warning，交接待办销案） | `PATH=$HOME/.cargo/bin:$PATH CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 cargo build --bin ezr`（nightly 1.103.0-nightly 1e69bab43） |
| 产品 bin 全量 | **PASS 1620P/0F/1 ig**（与轮十一基线精确一致；217s） | `cargo test --bin ezr`（同 env + CARGO_PROFILE_TEST_DEBUG=0） |
| libtorrent crate | **PASS 342P/0F/3 ig**（与基线一致） | `cargo test -p libtorrent` |
| 产品集成套件 | **PASS 2876P/0F**（3 hardening g_* + 4 bin unittests 目标，与轮十一基线 2876P 精确一致） | `cargo test --tests`（同 env） |
| 产品 clippy | **PASS 0 警告**（本轮双销后；改前 2 条 = pieceio dead-code + mktorrent bool_assert_comparison） | `cargo clippy --all-targets`（同 env） |
| 产品 fmt | **PASS**（exit 0） | `cargo fmt --check` |
| demo 全量测试 | **PASS 124P/0F**（v1.73 基线 124 数目守恒；metadata_window 原红转绿） | `(cd ezr-demo && cargo test)`（同 env） |
| demo clippy 对账 | **PASS**（本轮 0 = HEAD 基线 0，stash pathspec 双跑对账；nightly 1.103 口径） | `git stash push -- .` 前后各 `cargo clippy --all-targets` 计数 + `git stash pop` 复核 |
| demo fmt | **PASS**（exit 0） | `cargo +nightly fmt --check`（demo 无工具链钉文件、stable 缺 rustfmt 组件） |
| docs 终审 | **PASS**（69×9×5/63 列×4/新文案×2 在位；64×9 与 58 列残留行全为版本注记刻意引述——python 布尔探针，非回显） | python re 计数 + 行号定位 |
| RAG 索引 | 健康（284 文件/3023 分块，产出后增量刷新） | `bin/rag/rag status` |

### 对账口径
- **产品改动零行为面**：pieceio.rs 为字段级 allow 属性（构造/Debug/测试模式匹配全保留）；ezr-mktorrent.rs 为测试断言等价改写——三基线（bin 1620P + crate 342P + 集成 2876P）与轮十一逐位一致即为行为面守恒证据。
- **demo 改动授权面**：交接遗留销案清单（v1.77 登记「归 coder 轮 FR-03-14⑤ demo 面」）+ FR-03-14⑥ 守卫同步——文案/几何均以 phase-03 v1.3 ①②钦定值与产品实现为锚（meta.rs META_W=69 已在位，本轮拨正其守卫与 docs 呈现层）；bar 全宽断言按实渲染值（63 = 内框 67 − 4 padding）回填，非推算。
- **规格三层账目迁移**：mission v1.81 / phase-03 v1.3 零改动（coder 只读纪律）；demo docs 修订以自身 v1.74 头注承载（demo 文档版本链，独立于规格三层）；qa/ 全域零改动（QA 面归 QA 轮）。
- **历史注记不改写沿袭**：docs v1.73 头注段（58 列等）保留原样；本轮 v1.74 头注记录 64×9→69×9 过渡与文案改版退役链。
- **收口三轮否决窗口**：操作者未行使否决（本轮按「自行决策解决遗留问题」授权续用现行态）——授权模板 227 行钦定文本经本轮产品全量测试零改动全绿，销案生效沿收口二轮机制。
- **版本链**：libtorrent v0.1.0 / ezr v0.1.0 不变；nightly 工具链当期 = 1.103.0-nightly（1e69bab43 2026-12-19，rust-toolchain.toml 浮钉自动就位，与收口三轮交接同 commit）。
- **协议权威**：沿收口二轮口径不变（BEP 11 原文 + RC_2_1 + 本仓实现锚）。

### 待办与待批（未决项）
- 无 blocked。**待办（归下一 QA 轮）**：qa/01-persistence runner `_case_13` 键集补齐（+8 键，upnp/natpmp 真值臂 Toast 干扰面评估）+ qa/17 runner 套件新建 + 新判据接线（「先试 uTP 回退 TCP」「PEX 旗标新语义」「协议列 uTP」「QA-MG-08 v2 磁力链路」）；runner 前置 pyte/wcwidth 本沙箱未装，QA 轮开工 aliyun pip 补装。
- **沿袭不修**：demo PTY verify 家族（20261110 裁决）；LSD 多播端到端沙箱受限；引擎编排层下沉 libtorrent（大重构，需操作者另开需求轮）。
- 本轮无新增待批（改动全在交接既定授权面）。

### 移交建议
- **six-pack/QA（优先建议）**：销 QA 轮待办（runner _case_13 键集补齐 + qa/17 runner 套件新建 + 新判据接线），顺带核对新模板四键在 fixture 侧的可见性臂与 demo 新文案/69×9 几何在 e2e 面的可见性。
- 其后 cleaner/architect/hardender 常规加固链（引擎编排层下沉需操作者裁决立项）。

By coder.
