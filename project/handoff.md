# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/coder（20261220 全新环境基线轮：三账基线重建全绿恒等 + 两处满载敏感点假 FAIL 判别归档 + D167 嵌套树三层对账 CLI 实机探针 + .tools 完整态重建销 mutator 沿袭待办；产品代码零改动）**
> 路径：specifier（20261217 锁值同步）✓ → coder（20261218 crate 化轮）✓ → coder（20261218 余量移植轮）✓ → coder（20261219 轮二～轮十一）✓ → specifier（20261219/20 收口三轮）✓ → coder（20261220 遗留销项）✓ → architect（20261220 引擎下沉轮）✓ → QA（20261220 销项轮）✓ → specifier（20261220 遗留裁决轮）✓ → coder（20261220 销项轮）✓ → specifier（20261220 嵌套树改判轮）✓ → **coder（本轮，20261220 全新环境基线轮）**
> 会话：six-pack-coder-20261220-fresh-env-baseline（上游交接 = specifier 嵌套树改判轮产物——GitHub HEAD `ad1670a` clone 与该轮归档 project/ `diff -rq` 清零恒等——+ 操作者 chat 指令「执行 six-pack/coder 自行决策，不要留下遗留问题」）
> 环境：共享主目录留存上轮 rustup（nightly 1.103.0-nightly 27b02cce6 2026-12-18 + stable 1.100.1，rustfmt/clippy 组件在位）——本轮补装 stable 1.100.1（USTC 直链 `rust-static/rustup/dist/<arch>/rustup-init` 5.06MB/s 前台装齐）；**crates 源 rsproxy 大文件下载 502 → `~/.cargo/config.toml` 切 USTC sparse**（`sparse+https://mirrors.ustc.edu.cn/crates.io-index/`）；cargo 须 PATH 注入（~/.cargo/bin）；bb 1.13.232（gh-proxy 直链 + sha256 校验）+ APS 仓 HEAD `accaa33`（gh-proxy clone）+ **mutator 等价扩展 patch 已干净 apply（3 文件，加载探针正常）——「hardender 轮须补 patch」沿袭待办销案**；盘 9.9G：cargo 全程 `CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0`，build→clean→clippy→clean→test 分相清理。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 MDM 移植 + BT 引擎 + TUI + libtorrent crate 协议核心）。需求权威 = `mission.md`（**v1.83**）+ `mission/phase-01.md`（v1.61）+ `phase-02.md`（v1.30）+ `phase-03.md`（v1.7）+ `phase-04.md`（**v1.2**）+ `phase-05.md`（v1.7）；ezr 不做旧版本兼容（操作者钦定沿袭）。
- ezr-demo：仓内 TUI 界面演示原型（镜像参照物，本轮零触碰）。
- 前轮链条：specifier → coder（crate 化/余量移植 轮二～轮十一）→ specifier（收口三轮）→ coder（遗留销项）→ architect（引擎下沉）→ QA（销项）→ specifier（遗留裁决轮）→ coder（销项轮）→ specifier（嵌套树改判轮）→ **coder（本轮：全新环境基线重建，无分歧销项面）**。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| 历轮至 specifier 裁决轮 | phase-01/02/03/05 规格三层 + 产品端全量实现 + MDM 引擎 + libtorrent crate + 加固测试族 + 四项裁决收口 | 已交付（历轮 handoff 归档） | specifier 裁决轮基线：bin 1430P + crate 537P + 集成 2496P；APS 27/27 exit 0 |
| coder 销项轮（20261220） | ①QA-BE-25 ④⑤ 引擎级 e2e；②ezr-mktorrent CLI 嵌套树表达 + bin 契约测试族 6 测；③features/09 v1.68 + qa/09 v1.68；④notes 经验 10 条 | 已交付（归档 swarm-20261220-211417） | bin 1430P/0F + crate 541P（+4）+ 集成 2501P（+5）；clippy 0 警告 + fmt CLEAN |
| specifier 嵌套树改判轮（20261220） | mission/phase-04.md v1.2（D167 行改判嵌套树）+ mission.md v1.83 + notes 两则 | 已交付（归档 swarm-20261220-213212） | APS parse/dry exit 0、findings 136 恒等；产品代码零改动 |
| **coder（本轮，20261220 全新环境基线轮）** | ①全新沙箱三账基线重建全绿恒等（主 bin 1430P/0F + fixture 46P + mktorrent 6P + proxy 24P + crate 541P/0F + 集成全量 `cargo test` exit 0 合计 2501P）；②clippy 0 警告（nightly 1.103.0 无漂移）+ fmt CLEAN；③两处满载敏感点假 FAIL 判别归档（notes/testing.md）；④D167 嵌套树三层对账 + CLI 实机探针三臂全过；⑤.tools 完整态重建（bb sha256 校验 + APS accaa33 + mutator patch 落上销沿袭待办）+ 18 feature 解析全过 + features/09 dry findings 136 恒等；⑥notes 经验（environment.md 3 则 + testing.md 1 则 + INDEX 头行） | 已交付（本轮归档） | 验证证据见下节；产品代码 `git status` 零改动；三个测试日志经两次整账复跑全绿（含首次满载抖动两测复跑绿） |

### 遗留受限项（当前有效）
- **已定案验收边界（非待办）**：①LSD 多播 e2e 拨号臂 = 永久 S——沙箱多播 loopback 不可达（qa/15 v1.3 定案）；②QA-MG-07 demo 演示臂 S（demo 永久豁免沿袭 20261109）；③demo PTY verify 家族沿袭不修（20261110 裁决）。
- **QA-BE-25 ④⑤ 已改判 P**（验收载体 = libtorrent 引擎级 e2e，coder 销项轮落地）。
- **满载敏感点两处（非缺陷，判别法已归档 notes/testing.md）**：`reconfigure_task_limit_slows_within_burst_window`（限速切换过渡窗在途缓冲随负载放大）与 `socks5_non_connect_command_replies_07`（探针 unwrap 可吃 ECONNRESET）——整账满载跑偶发，隔离复跑 + 整账复跑全绿即假 FAIL；本轮两次整账复跑均已全绿。
- **工具链**：cargo 须 PATH 注入（~/.cargo/bin）；nightly 无日期钉版（rust-toolchain.toml channel=nightly，当期 1.103.0-nightly 27b02cce6 2026-12-18）；crates 源 = USTC sparse（rsproxy 502 沿袭登记）；bb 在 `.tools/bin/bb`、APS 仓在 `.tools/Acceptance-Pipeline-Specification`（HEAD accaa33 + mutator patch 已 apply——后续 mutation 轮直接可用，无需再补）；GitHub 直连超时时 gh-proxy.com 前缀（clone 与 release 通吃）；盘 9.9G 分相清理纪律见 notes/environment.md 本轮条。
- 本轮无 blocked、无待批、无待办。

### 实现定义值登记
- D151–D167 登记沿袭生效（D167 v1.2 嵌套树改判口径，phase-04 v1.2）；本轮产品面零改动、无新增产品契约值；D167 CLI 行为经本轮实机探针三臂复核与规格逐字一致。

## 二、当前产出情况

### 本会话产物清单
1. `project/notes/environment.md`：本轮追加 3 则（crates 源 502 形态与切换 / build→clippy 双份产物爆盘形态与分相纪律 / .tools 完整态重建口径销 mutator 沿袭待办）。
2. `project/notes/testing.md`：本轮追加 1 则（满载敏感点两处登记，判据沿用既有假 FAIL 条目）。
3. `project/notes/INDEX.md`：头部补本轮一行（既有惯例格式）。
4. `project/handoff.md`：本文件。
5. `.tools/` 完整态重建（运行时缓存非产物）：bb 1.13.232（sha256 校验）+ APS accaa33 + mutator patch apply。
- 产品代码 `project/ezr/` 本轮**零改动**（`git status` 干净）；mission/features/qa 规格三层零改动；ezr-demo 零触碰。

### 验证证据
| 验证项 | 结果 | 命令/方法 |
|---|---|---|
| 交接态完整性 | GitHub HEAD `ad1670a` clone 的 project/ 与 specifier 轮归档 project/ `diff -rq` 清零 | 归档解包 .work/tmp/arch + diff -rq |
| 构建与 lint | `cargo build --all-targets` exit 0；`cargo clippy --all-targets` **0 警告**（nightly 1.103.0 无漂移）；`cargo fmt --check` CLEAN | CARGO_PROFILE_DEV_DEBUG=0 + CARGO_INCREMENTAL=0 全程 |
| 测试三账 | 主 bin **1430P/0F**（186.3s）+ ezr-fixture 46P + ezr-mktorrent 6P（D167 契约族）+ ezr-proxy 24P；libtorrent crate **541P/0F**（4 ignored，40.6s）——与 coder 销项轮基线恒等；集成全量 `cargo test` exit 0 合计 **2501P**（1506+992+2+1）恒等 | cargo test 分账 + 全量，两次整账复跑 |
| 满载假 FAIL 判别 | 首整账两测失败（限速窗 1016KB>600KB / socks5 探针 ECONNRESET）→ 隔离复跑（限速 1 次、proxy ×3）全绿 + 第二次整账全绿 → 判环境性假 FAIL | 判据沿 notes/testing.md「双测试二进制并发跑的假 FAIL 判据」条 |
| D167 三层对账 | CLI 实机探针三臂：嵌套多输入 rels = `2.bin`+`sub/1.bin`（name=root，`.pad/16381` 对齐插入、16384 边界精确）；单目录整树 name=pkg、零长文件保留；无公共父目录报错 exit 2（Normal 段语义，不相交树 /etc vs /home 探针） | ezr-mktorrent 实机 + bencode 解析（phase-04 v1.2 D167 ↔ features/09 v1.68 场景 27 ↔ qa/09 v1.68 口径一致） |
| APS 验收流水线 | features/09 gherkin-parser exit 0 + gherkin-ir-dry-checker exit 0、**findings 136 基线恒等**；全量 18 份 feature 解析 exit 0；mutator patch `git apply` 干净落上 accaa33 + `bb gherkin-mutator` 加载探针正常 | `(cd .tools/Acceptance-Pipeline-Specification && <swarm>/.tools/bin/bb <任务> <绝对路径>)` |

### 对账口径
- 本轮为纯验证/环境重建轮：产品代码与规格三层零改动，测试账数字与 coder 销项轮基线恒等（1430/541/2501），无新增/删除测试。
- 测试账口径补记：基线 headline「bin 1430P」= 主 bin（src/main.rs unittests）；另三个 bin（fixture 46P / mktorrent 6P / proxy 24P）实测并入集成全量 2501P 的复算（1506+992+2+1=2501，与 coder 销项轮口径自洽）。
- 满载假 FAIL 两例按 notes/testing.md 判据归档，结果以复跑全绿账为准；该两测为已知满载敏感点，后续整账跑偶发失败先按判别法处置，不追产品根因。
- 镜像速度随时间漂移（既有纪律）：本轮 USTC（rustup dist 5.06MB/s）最快；crates 源因 rsproxy 502 切 USTC sparse——`~/.cargo/config.toml` 为沙箱全局配置非项目基线，后续会话按当期实测重选。
- Inversion 受限退化沿先例：操作者授权「自行决策」即阶段 1 答案（本轮无规格歧义，未触发阶段 2；coder 职责面内的「遗留」经基线重建与对账确认为零）。

### 待办与待批（未决项）
- **无 blocked、无待批、无待办**——规格三层与实现处于对齐状态，「hardender 须补 mutator patch」沿袭待办本轮销案。
- 环境沿袭登记（非义务）：crates 源现为 USTC sparse（~/.cargo/config.toml）；rustup stable 1.100.1 + nightly 1.103.0 已在 ~/.rustup（共享主目录留存）。

### 移交建议
- 规格三层与实现对齐、三账全绿、工具链完整态（coder Done）。
- 可选下一步（均为独立轮次，操作者显式启动）：
  1. `six-pack/cleaner`/`hardender`：存量 CRAP ACTIONABLE 62 条 comp=7 形态族 + crate +4 测/bin +6 测的变异消费面——**.tools 已含 mutator patch，可直接起变异**；
  2. `six-pack/QA`：按 qa/09 v1.68 口径实跑 runner（④⑤ 记 P 需 Rust e2e 证据对账；前置 pyte/wcwidth/libtorrent/bencodepy aliyun pip）。
- 产品侧后续如需新 feature 迭代：specifier 新需求轮（经操作者显式启动）。

By coder.
