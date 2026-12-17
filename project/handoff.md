# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/specifier（20261217 十三轮后规格面同步轮——九/十/十一/十二/十三轮登记值 13 项锁值入规格 = phase-03 v1.3 D135–D147 + 元数据窗口 69×9 与状态行 established 口径 + dht_entries/bt_concurrency/requests_per_piece 默认值落规格 + 模板钦定文本 v1.68 与产品 AUTHORIZED_TEMPLATE 逐字节对齐；phase-03 v1.3 + phase-02 v1.22 + features/01-config-template v1.68 + features/17 v1.2 + mission v1.77）**
> 路径：specifier（20261210 遗留清理轮）✓ → coder ✓ → cleaner ✓ → architect ✓ → hardender ×3 ✓ → QA ×2 ✓ → specifier（20261214 phase-03 建档）✓ → coder（20261214 demo 同构 + bug 轮）✓ → QA（20261214-2）✓ → coder（20261215 一轮 FR-03-01–13）✓ → coder（二轮 磁力四根因）✓ → coder（三轮 实网闭环 + 退出）✓ → coder（四轮 DHT traversal）✓ → coder（五轮 假 toast）✓ → coder（六轮 DHT/PEX 默认值 + 退出延迟）✓ → coder（七轮 元数据 DHT/BEP-9）✓ → coder（八轮 BEP-10 发送口径）✓ → coder（九轮 DHT/PEX peer 获取差距）✓ → coder（十轮 做种态重启十缺陷）✓ → coder（十一轮 做种重启跨界 piece + 进度长平台）✓ → coder（十二轮 做种校验窗页签归属 + 空格停止消失）✓ → coder（十三轮 磁力部分勾选进度口径）✓ → **specifier（本轮，20261217 规格面同步）**
> 会话：six-pack-specifier-20261217-sync（上游交接 = handoff.md 历史总账 + 操作者十三轮指令：执行 six-pack/specifier 解决本角色可处理的遗留和待办问题；不要并发、不要后台；ezr 不需要兼容旧的版本）
> 环境：nightly（rust-toolchain.toml）经 USTC 镜像装齐（rustup 1.29.3 / rustc 1.100.1，本轮重装验证）；cargo 经 `$HOME/.cargo/bin`（新 shell 先补 PATH 注入）；cargo registry rsproxy（~/.cargo/config.toml 已配）；全量测试 `CARGO_INCREMENTAL=0 cargo test --bin ezr` 沿袭 ≈433s/轮；沙箱盘 9.9G；PTY 探针 pyte/torf 已装。**本轮验证口径 = 规格文本零产品代码改动，跑单测 template_v16_parses_to_defaults 1 件 PASS（编译 2m36s）确认模板解析契约不受规格改动影响；全量测试基线沿十三轮 1730P/0F（产品代码本轮零改动，计数不变）。**

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 MDM 移植 + BT 引擎 + TUI）。需求权威 = `mission.md`（v1.77）+ `mission/phase-01.md` + `phase-02.md` + `phase-03.md`（v1.3）+ `phase-04.md` + `phase-05.md`；ezr 不做旧版本兼容（操作者钦定沿袭）。
- ezr-demo：仓内 TUI 界面演示原型（镜像参照物）。本轮零改动（demo 在 project/ 工作区之外，漂移登记待办见下）。
- 前轮链条：specifier → coder → cleaner → architect → hardender（×3）→ QA（×2）→ specifier（phase-03）→ coder（demo 同构 + bug 轮）→ QA（遗留清理）→ coder（FR-03-01–13）→ coder（磁力四根因）→ coder（实网闭环 + 退出修复）→ coder（DHT traversal）→ coder（假 toast）→ coder（DHT/PEX 默认值 + 退出延迟）→ coder（元数据 DHT/BEP-9）→ coder（BEP-10 发送口径）→ coder（DHT/PEX peer 差距）→ coder（做种态重启十缺陷）→ coder（十一轮 双缺陷）→ coder（十二轮 双缺陷）→ coder（十三轮 进度统计口径）→ **specifier（本轮 规格面同步）**。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| （历轮至 20261217 十三轮） | phase-01/02/05 规格三层 + 产品端全量实现 + MDM 引擎移植 + 加固测试族 + FR-03 全量 + 磁力会话根因链 + DHT traversal/PEX/LSD + 做种态重启十缺陷 + trusted_done 跨界 piece 采信 + requests_per_piece 整片申领 + in_done_group 页签分组 + partial_selected_bytes/report_downloaded 进度口径 | 已交付（历轮 handoff 归档） | 全量 1730P/0F 基线（十三轮归档） |
| **specifier（本轮，20261217 十三轮后规格面同步）** | **规格面同步四处 + 登记值锁值 13 项**：①phase-03 v1.3——D123②/D134⑧/FR-03-03① 元数据窗口 64×9→**69×9**（20261215 操作者钦定 +5，产品/demo 双守卫锚）+ D123②③ 状态行 **c = 已握手 established 连接数**、零连接文案 = **`正在发现并连接 peer…`**（八轮口径，产品守卫锁定）+ D131/FR-03-11④ dht_entries 默认改 **qBt 5.3.1 三节点** `["dht.libtorrent.org:25401","dht.transmissionbt.com:6881","router.bt.ouinet.work:6881"]`（六轮指令，sessionimpl.cpp:135 锚点）；②phase-02 FR-02-25 **v1.22 注记**：bt_concurrency 默认 20→**64**（六轮）、requests_per_piece 默认 4→**64**（十一轮整片优先申领）；③**D135–D147 新增 13 行**（九/十/十一/十二/十三轮登记值锁值，见「实现定义值登记」）；④features/01-config-template.feature **v1.68**——内嵌钦定原文与产品 AUTHORIZED_TEMPLATE **逐字节一致恢复**（四键 16 行块按实测位置内嵌 + bt_concurrency/requests_per_piece 两键值修订 + requests_per_piece 注释行改整片优先申领，实测 211 行 = 195+16）+ 取值范围表三行同步；⑤qa/runners/suite_config_template.py 解析锚 195→211、活跃行 40→44、取值范围注释 40→44、键值行断言 4 键增补 + 2 键值修订；⑥qa/01-config-template-qa.md v1.68 同步注 + features/17-magnet-task.feature **v1.2** + qa/17-magnet-task-qa.md **v1.2**（69×9 + c 口径 + 零连接文案）；⑦mission.md **v1.77** 注记 | 已交付 | 见下验证证据 |

### 遗留受限项（当前有效）
- **demo 镜像漂移两处（本轮新登记，归下一 coder 轮 FR-03-14⑤ demo 同构面）**：①demo 元数据窗口零连接文案仍为 `未发现 peer，持续重试中…`（产品八轮已改 `正在发现并连接 peer…`，demo src/ui/meta.rs:75 + 守卫 ui/mod.rs:2574/2584 同旧形态）；②demo docs《ezr-demo UI界面及交互设计规范》元数据窗口几何仍载 64×9 两处（910/2030 行）+ 零连接文案引用一处（2042 行）——产品/demo 代码几何均已 69（同构达成），仅文案与文档未跟上。ezr-demo/ 在 project/ 工作区之外，specifier 按工作区纪律未触碰，操作者指令下一 coder 轮即可销项。
- **边界 piece 未选中前缀调度语义（十三轮登记，非缺陷）**：piece 内块申领自 begin=0 线性铺开（十一轮 requests_per_piece=64 整片优先口径），首个边界 piece 的未选中前缀先占管线——64 KiB/s × 1 MiB 前缀 ≈ 14-16 s 内速度 > 0 而选中进度仍 0%（实机实测 14.15 s）。属调度语义非统计缺陷；优化口（refill 对边界 piece 选中段优先申领）归后续轮裁决。
- **recheck_all 路径跨界片盘验失败重下**（沿袭，有意保留，已锁入 D140 沿袭注记）：下载态重启无 sidecar 时 covered 全集盘验，跨界片失败 → 重下（含未选段）；免重下须给 recheck 路径引入 trusted_done，归后续轮裁决。
- **旧归档无 bt_done_blocks 快照**：serde default 空集 → 跨界片不采信 → 降级重下（ezr 不做旧版本兼容，沿袭口径已锁入 D143 注记）。
- **QA fixture 仍未开工**（沿袭）：suite_dht/suite_pex_lsd/suite_bep10_fast/suite_magnet_task 对应 14/15/16/17-qa.md 归 QA 轮可执行化；十三轮建议把「部分勾选下载初期进度/大小非零」纳入 09-bt-engine / 01-tui-display 回归（判据 = 引擎级单测 `engine_progress_reports_partial_bytes_before_first_piece_done` + 探针 repro13.py A/B 对照法）。本轮已把 QA-CT-01 的模板契约面（feature 内嵌块 + runner 断言）同步完毕，suite_config_template.py 对产品现行为可执行。
- **LSD 多播端到端沙箱受限**（沿袭）：多播组回环无路由，纯函数级覆盖；多播端到端验收归 QA harness（15-pex-lsd-qa 场景 04）。
- **磁力会话 tracker 通道暂未接代理**（沿袭）：MetaSessionSpec 无 proxy_endpoint，tracker 直连。
- **沿袭登记（非本轮域）**：PTY verify 家族环境沿袭失败（20261110「不修」沿袭）；live 三件套 #[ignore] 沿袭，实网复测以操作者实机为准；沙箱对 0314831 磁力链的实网会话未收敛（非代码缺陷，live 复测以 92438be 为准）；历史轮沙箱探针脚本会话级不归档。
- pyte/torf 依赖脚本需 pip install；cargo 经 `$HOME/.cargo/bin`；磁盘空间沙箱盘 9.9G（bin/swarm complete 会自动清理 target/ 等构建缓存）。
- **工具显示伪影纪律（本轮新增，environment.md 已沉淀）**：bash 通道回显把 `[h` 序列吞掉（`[http]` 显示为 `ttp]`）——文件内容核对必须 Read 工具/python 布尔断言，看到 `ttp]` 先怀疑显示伪影再定案。
- 本轮无 blocked 事项。

### 实现定义值登记（累计覆盖为最新全量）
- **产品侧 D44–D147 全部有效**：D44–D59 见 phase-02 §3、D60–D119 见 phase-02 各行、D120–D134 + **D135–D147（本轮新增）** 见 phase-03 v1.3 §3；四/六/八/九/十/十一/十二/十三轮登记值本轮全部锁值入规格（沿袭的「实现定义值登记」节就此并入 D 表——登记值不再漂浮于 handoff）。
- **本轮 D135–D147 一览**：D135 SESSION_CONCURRENCY=32（元数据会话并发槽位，qBt 100/lt boost 30 对照）+ 槽位三快弃；D136 seed_peers 交接链（App.meta_seed_peers → MagnetDialogState → BtTaskData.seed_peers ≤512 持久化 → Cmd::BtSeedPeers 喂候选池）；D137 PEX 出端口径（出站 id 取对端声明 + 首条全量门控对端声明后 + IPv6 added6 对称）；D138 pending_seed_resume 做种恢复管道（Seeding→Verifying + tick_seed_resume 串行直启 spec.seeding=true + BtVerified 降级翻转）；D139 Evt::BtVerified（校验完成事件两消费点）；D140 recheck_all（无 sidecar 全量盘验 + sidecar 重建，缺损降级补差；跨界片重下沿袭）；D141 已完成 BT 空格做种流程（先校验后做种 + 空格双向开关，十二轮裁决连按/长按属钦定行为勿误修）；D142 info_bytes_b64 创建时自足落库（qBt BT_backup 同源）；D143 快照 bt_done_blocks/bt_partial_blocks（旧归档无字段降级重下，不做旧版本兼容）；D144 DEFAULT_REQUESTS_PER_PIECE=64（整片优先申领）；D145 BtSpec.trusted_done（seeding 态跨界 piece 采信位图免盘验，门控 spec.seeding）；D146 partial_selected_bytes/report_downloaded 进度口径（选中数据到手字节 = 已验 ∪ 已收未验；速度/并发面板保持逐块线上口径；不变量单测锁定）；D147 seed_verify_done_group/in_done_group 页签分组谓词（标记仅 restore/BugH 两臂登记，prune 随态自愈）。

## 二、当前产出情况

### 本会话产物清单（git 变更面 = 规格文本 10 文件 + notes 3 文件 + handoff 本文件改写；产品代码零改动）
1. `project/mission/phase-03.md`：v1.2 → **v1.3**（标题 + v1.3 同步注记 + FR-03-03①/FR-03-11④ 修订 + D123②③/D131/D134⑧ 修订 + §3 表头扩 D120–D147 + D135–D147 十三行新增）。
2. `project/mission/phase-02.md`：FR-02-25 行内 v1.22 注记 + bt_concurrency(64)/requests_per_piece(64) 行内改值。
3. `project/mission.md`：标题 v1.75 → **v1.77** + v1.77 同步注记行。
4. `project/features/01-config-template.feature`：**v1.68**（v1.68 同步注 14 行 + 内嵌钦定原文四键块 16 行内嵌 + 两键值行 + 注释行修订 + 取值范围表 3 行同步 + 行数台账补记）。
5. `project/qa/runners/suite_config_template.py`：docstring 锚 + len(body)==211 + active==44（两处）+ 取值范围==44 + 键值行断言（trackers 后 4 键 + bt_concurrency=64 + requests_per_piece=64）。
6. `project/qa/01-config-template-qa.md`：顶部 v1.68 同步注块。
7. `project/features/17-magnet-task.feature`：**v1.2**（头注 + v1.2 同步注 5 行 + 场景清单注释行 + Background + 场景 02 几何与 c 口径 + 场景 05 零连接文案）。
8. `project/qa/17-magnet-task-qa.md`：**v1.2**（标题 + v1.2 同步注 + 行为口径 69×9 + QA-MG-02 判据 + QA-MG-05 判据）。
9. `project/notes/environment.md`：新经验一条（终端输出管道吞 [h 序列显示伪影 + 安全对账纪律）；`notes/architecture.md`：config 三大标准表键位总账 bt_concurrency(20)→(64) 修订；`notes/INDEX.md`：本轮摘要行置顶。
10. `project/handoff.md`：本文件。
- 复验脚本 `.work/tmp/verify_sync.py`（会话级不归档；判据与复现法已沉淀 INDEX 摘要行）。

### 验证证据
| 验证项 | 结果 | 命令/方法（cwd = 仓库根，可复现） |
|---|---|---|
| 模板三方对账 | **feature 内嵌钦定原文 == 产品 AUTHORIZED_TEMPLATE，211 行 / 0 diff**（python difflib 逐行比对） | `python3 .work/tmp/verify_sync.py`（21 项断言全 PASS） |
| runner 解析锚实测 | `operator_template_text()` stub 导入实跑：解析 211 行 + EOF 单换行 + [http] 表声明行完好 + 四键/两键值断言全过 | python importlib 加载 qa/runners/suite_config_template.py（stub harness） |
| runner 语法 | py_compile 通过 | `python3 -m py_compile qa/runners/suite_config_template.py` |
| 产品模板解析契约 | `template_v16_parses_to_defaults` 单测 PASS（产品代码零改动，确认规格改动不影响实现契约；编译 2m36s） | `cargo test --bin ezr template_v16_parses_to_defaults` |
| 全量测试基线 | 沿十三轮 1730P/0F（本轮产品代码零改动，测试计数不变） | `CARGO_INCREMENTAL=0 cargo test --bin ezr`（沿袭口径，本轮未重跑全量） |
| 关键值抽查 | phase-03 标题 v1.3 / D135–D147 存在 / D131 新三节点；phase-02 FR-02-25 v1.22；mission v1.77；features/17 与 qa/17 无陈旧 64×9 断言（历史台账「64×9 →」除外）与旧零连接文案清零 | `python3 .work/tmp/verify_sync.py` 尾段 |
| RAG 索引 | 产出写入后增量刷新（239 文件，变更面已入索引） | `bin/rag/rag index project --types md,rs,py,toml,yaml` |

### 对账口径
- **同步方向**：全部同步以「实现事实 + 既有操作者裁决」为锚（产品守卫单测/常量锚点逐项核证后落规格），非实现追随规格——规格改动均为注记级/文本级，产品代码零改动；否决窗口开放（v1.66 先例），操作者对任一锁值有异议可回退。
- **测试计数链**：基线 1730P/0F（十三轮）不变——本轮零产品代码改动；QA-CT-01 的契约面（feature 内嵌块 ↔ 产品模板 ↔ runner 断言）恢复三方一致，suite_config_template.py 对产品现行为从「必 F」（内嵌块 195 行旧文 vs 产品 211 行）修复为可执行一致态。
- **行为语义边界**：元数据窗口 69×9 为 20261215 操作者钦定（+5，产品/demo 同构达成）；零连接文案与 established 计数为八轮已验收行为；dht_entries/bt_concurrency/requests_per_piece 默认值为六轮/十一轮操作者指令修订——本轮仅把上述已验收事实落规格，无新行为引入。

### 待办与待批（未决项）
- 无 blocked。**待操作者批准（否决窗口）**：本轮全部规格锁值（D135–D147 + D123②③/D131/FR-03-11④/D134⑧/FR-03-03① 修订 + FR-02-25 v1.22 + 模板钦定文本 v1.68 + features/17/qa/17 v1.2）——均为已验收实现事实的规格化，如对任一锁值有异议请指令回退（改动均为规格注记级）。
- **demo 镜像同步（归下一 coder 轮，FR-03-14⑤ 面）**：demo 元数据窗口零连接文案 `未发现 peer，持续重试中…` → `正在发现并连接 peer…`（demo src/ui/meta.rs:75 + 守卫 ui/mod.rs:2574/2584）+ demo docs 几何 64×9→69×9 两处（910/2030 行）与零连接文案引用（2042 行）。
- **边界 piece 未选中前缀**（十三轮登记沿袭）：优化口归后续轮裁决，操作者如遇此残留窗口（勾选文件起始于 piece 中部时首 14s 内有速度无进度）可指令下一轮处理。
- **QA fixture 可执行化**（归 QA 轮）：suite_dht/suite_pex_lsd/suite_bep10_fast/suite_magnet_task 四套件 + 「部分勾选初期进度非零」纳入 09/01 回归。
- 提示（非本轮域）：recheck_all 跨界片重下与旧归档降级重下为沿袭口径（已锁入 D140/D143 注记）；LSD 多播端到端归 QA harness；磁力 tracker 代理沿袭；live 三件套 #[ignore] 沿袭。

### 移交建议
- 本轮为纯规格轮（产品代码零改动）。操作者确认锁值后可选择：**six-pack/coder**（销 demo 镜像同步待办：零连接文案 + docs 几何，改面极小）、six-pack/QA（fixture 可执行化 + 本轮锁值的 QA 用例覆盖面核对）、或 cleaner/architect/hardender 常规加固链。
- 若操作者对 D135–D147 任一锁值有异议：直接指令修订对应 D 行（规格注记级改动，单文件可回退）。

By specifier.
