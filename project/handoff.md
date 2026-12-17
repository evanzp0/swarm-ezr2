# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/specifier（20261217 十四/十五轮锁值同步轮：D148/D149/D150 锁值入规格 + QA-MB-14 判据扩面 + 规格面同步，phase-03 v1.4 / phase-02 v1.28 / features-08 v1.55 / qa-08 v1.55 / mission v1.78）**
> 路径：specifier（20261210 遗留清理轮）✓ → coder ✓ → cleaner ✓ → architect ✓ → hardender ×3 ✓ → QA ×2 ✓ → specifier（20261214 phase-03 建档）✓ → coder（20261214 demo 同构 + bug 轮）✓ → QA（20261214-2）✓ → coder（20261215 一轮 FR-03-01–13）✓ → coder（二轮 磁力四根因）✓ → coder（三轮 实网闭环 + 退出）✓ → coder（四轮 DHT traversal）✓ → coder（五轮 假 toast）✓ → coder（六轮 DHT/PEX 默认值 + 退出延迟）✓ → coder（七轮 元数据 DHT/BEP-9）✓ → coder（八轮 BEP-10 发送口径）✓ → coder（九轮 DHT/PEX peer 获取差距）✓ → coder（十轮 做种态重启十缺陷）✓ → coder（十一轮 做种重启跨界 piece + 进度长平台）✓ → coder（十二轮 做种校验窗页签归属 + 空格停止消失）✓ → coder（十三轮 磁力部分勾选进度口径）✓ → specifier（20261217 规格面同步）✓ → coder（十四轮 重启进度清零）✓ → coder（十五轮 修改窗口文件进度）✓ → **specifier（本轮，20261217 十四/十五轮锁值）**
> 会话：six-pack-specifier-20261217-222418（上游交接 = handoff.md 历史总账 + 操作者指令「执行 six-pack/specifier, 解决需要本角色处理的遗留和待办问题」——即 coder 十四轮登记「D148/D149 编号与入规格归下一 specifier 轮裁决」+ 十五轮登记「D150 待 specifier 下轮锁值入规格 + QA-MB-14 判据扩面」两项待办；Inversion 受限退化沿同步轮先例；ezr 不需要兼容旧版本）
> 环境：nightly（rust-toolchain.toml）经 rsproxy 镜像装齐（rustup 1.29.3 / rustc 1.100.1 stable + nightly，本会话开工前经 rsproxy 重装验证）；cargo 经 `$HOME/.cargo/bin`（新 shell 先补 PATH 注入）；cargo registry rsproxy（`~/.cargo/config.toml`）；全量测试 `CARGO_INCREMENTAL=0 cargo test --bin ezr` 沿十五轮 ≈216s；沙箱盘 9.9G（bin/swarm complete 自动清理 target/）；PTY 探针 pyte/torf 沿袭。**本轮零产品代码改动，全量测试基线沿十五轮 1740P/0F/3I。**

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 MDM 移植 + BT 引擎 + TUI）。需求权威 = `mission.md`（v1.78）+ `mission/phase-01.md` + `phase-02.md`（v1.28）+ `phase-03.md`（v1.4）+ `phase-04.md` + `phase-05.md`；ezr 不做旧版本兼容（操作者钦定沿袭）。
- ezr-demo：仓内 TUI 界面演示原型（镜像参照物）。本轮零改动（锁值轮纯规格面）。
- 前轮链条：specifier → coder → cleaner → architect → hardender（×3）→ QA（×2）→ specifier（phase-03）→ coder（demo 同构 + bug 轮）→ QA（遗留清理）→ coder（FR-03-01–13）→ coder（磁力四根因）→ coder（实网闭环 + 退出修复）→ coder（DHT traversal）→ coder（假 toast）→ coder（DHT/PEX 默认值 + 退出延迟）→ coder（元数据 DHT/BEP-9）→ coder（BEP-10 发送口径）→ coder（DHT/PEX peer 差距）→ coder（做种态重启十缺陷）→ coder（十一轮 双缺陷）→ coder（十二轮 双缺陷）→ coder（十三轮 进度统计口径）→ specifier（规格面同步）→ coder（十四轮 重启进度清零）→ coder（十五轮 修改窗口文件进度）→ **specifier（本轮 锁值同步）**。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| （历轮至 20261217 十五轮 + specifier 规格同步） | phase-01/02/05 规格三层 + 产品端全量实现 + MDM 引擎移植 + 加固测试族 + FR-03 全量 + 磁力会话根因链 + DHT traversal/PEX/LSD + 做种态重启十缺陷 + trusted_done 跨界 piece 采信（D145→D148）+ requests_per_piece 整片申领（D144）+ in_done_group 页签分组（D147）+ partial_selected_bytes/report_downloaded 进度口径（D146）+ 逐文件到手字节事件链（D150 实现）+ 规格锁值 D135–D147 入 phase-03 v1.3 | 已交付（历轮 handoff 归档） | 全量 1740P/0F/3I 基线（十五轮） |
| **specifier（本轮，20261217 十四/十五轮锁值）** | **三锁值入规格 + 判据扩面**：①D148 = trusted_done 跨界 piece 采信解除 spec.seeding 门控（预填环 sidecar 快路径/recheck 路径同口径，下载态/做种态一致，qBt fastresume 同源；十轮 D140 遗留销项）；②D149 = q 退出链按协议分流 Cmd::PauseBt（引擎 Pause 臂 save_bt_sidecar_full 收尾，原 Shutdown→Cancel 臂形态退役；注册表快照 ≤1s 陈旧窗伴随登记）；③D150 = 修改任务窗口文件进度列值口径升级 = 逐文件到手字节（done+partial 事件源单源分摊、Σ 文件值 ≡ 任务 downloaded 守恒、Task.bt_file_bytes 落库持久化、几何交集降为回退臂）；④features/08 场景 14 v1.55 判据修订 + QA-MB-14 v1.55 判据扩面 | 已交付 | 见下验证证据 |

### 遗留受限项（当前有效）
- **PieceMap 字节布局与树序 flatten 的潜在错位登记（十五轮登记；操作者 20261217 裁定开专项 coder 轮修复，本轮未修，待开工）**：`PieceMap::new` 以 `spec.files`（对话框树序 flatten 产物）为字节布局基准、`spec.meta`（metainfo）只供 piece 哈希——若种子的 info.files 顺序与树序 flatten 产物不一致（metainfo 文件列表按目录交错排列时 bt_build_tree/bt_tree_files 的 DFS 输出会重排，如 `[a/x.txt, b/y.txt, a/z.txt]` → 树序 `[a/x.txt, a/z.txt, b/y.txt]`），write_plan 的字节映射将偏离真实全局布局，piece 哈希过验后数据写入错误文件偏移（**静默数据损坏风险**）。全部自测夹具与 QA fixture 均为树序==metainfo 序（同序时两者自洽），缺陷未显形；修法 = 任务创建时以 metainfo 序落库 files、树仅作展示序（任务创建落库面改动，与十五轮事件/显示面正交），交错布局 fixture 补测试。
- **demo 镜像漂移两处（沿袭，归后续 coder 轮 FR-03-14⑤ demo 同构面）**：①demo 元数据窗口零连接文案仍为 `未发现 peer，持续重试中…`（产品已改 `正在发现并连接 peer…`，demo src/ui/meta.rs:75 + 守卫 ui/mod.rs:2574/2584 同旧形态）；②demo docs《ezr-demo UI界面及交互设计规范》元数据窗口几何仍载 64×9 两处（910/2030 行）+ 零连接文案引用一处（2042 行）。ezr-demo/ 在 project/ 工作区之外，操作者指令即可销项。
- **边界 piece 未选中前缀调度语义（十三轮登记沿袭，非缺陷）**：piece 内块申领自 begin=0 线性铺开，首个边界 piece 的未选中前缀先占管线——64 KiB/s × 1 MiB 前缀 ≈ 14-16 s 内速度 > 0 而选中进度仍 0%。属调度语义非统计缺陷；优化口（refill 对边界 piece 选中段优先申领）归后续轮裁决。
- **跨界 piece 采信的信任锚边界（十四轮登记沿袭，D148 同源）**：下载态/做种态重启对跨界 piece 均按快照位图采信免盘验——跨重启的盘上损坏若恰好只落在跨界 piece 选中段，盘验无法发现；整块选中 piece 照常盘验（缺损仍降级）。qBt fastresume 同源口径，操作者如要求更强校验可指令后续轮。
- **重启后修改窗口列值的 ≤1s 陈旧窗（十五轮登记，低影响，D149/D150 已入规格登记）**：q 退出链 save_registry 先于退出窗内 BtStopped 事件消费——注册表 bt_file_bytes 快照相对 sidecar 终态最多 ≤1s 陈旧；重启后 paused 态修改窗口列值以注册表快照为底数，引擎一旦重启运行即被 BtProgress 精确值覆盖。qBt 同为秒级刷新口径，无用户可见影响。
- **QA fixture 仍未开工**（沿袭，归 QA 轮可执行化）：suite_dht/suite_pex_lsd/suite_bep10_fast/suite_magnet_task 对应 14/15/16/17-qa.md；判据登记已齐——「q 重启进度保留」（十四轮，两引擎测试）、「部分勾选下载初期进度/大小非零」（十三轮）、「修改窗口文件进度部分片非零」（十五轮判据，本轮已入 QA-MB-14 v1.55 扩面：部分片窗口列值非零 + Σ 守恒对账 + 重启快照底数；「2-piece 步进集合」降为整片窗口情形）。
- **LSD 多播端到端沙箱受限**（沿袭）：多播组回环无路由，纯函数级覆盖；多播端到端验收归 QA harness（15-pex-lsd-qa 场景 04）。
- **磁力会话 tracker 通道暂未接代理**（沿袭）：MetaSessionSpec 无 proxy_endpoint，tracker 直连。
- **沿袭登记（非本轮域）**：PTY verify 家族环境沿袭失败（20261110「不修」沿袭）；live 三件套 #[ignore] 沿袭，实网复测以操作者实机为准；沙箱对 0314831 磁力链的实网会话未收敛（非代码缺陷，live 复测以 92438be 为准）；历史轮沙箱探针脚本会话级不归档。
- pyte/torf 依赖脚本需 pip install；cargo 经 `$HOME/.cargo/bin`；磁盘空间沙箱盘 9.9G。
- **工具显示伪影纪律（沿袭，environment.md 已沉淀）**：bash 通道回显把 `[h` 序列吞掉（`[http]` 显示为 `ttp]`）——文件内容核对必须 Read 工具/python 布尔断言，看到 `ttp]` 先怀疑显示伪影再定案。
- 本轮无 blocked 事项。

### 实现定义值登记（累计覆盖为最新全量）
- **产品侧 D44–D150 全部有效**：D44–D59 见 phase-02 §3、D60–D119 见 phase-02 各行、D120–D150 见 phase-03 v1.4 §3（v1.4 新增 D148/D149/D150 十四/十五轮锁值行）。
- **本轮行为面变化 = 三锁值全部完成入规格**（十五轮 D150「待 specifier 下轮锁值入规格」待办销项；十四轮 D148/D149「编号与入规格归下一 specifier 轮裁决」待办销项；否决窗口开放——操作者对任一锁值有异议可回退，改动均为规格注记级）：D148/D149/D150 登记值与十五/十四轮 handoff 登记一致，实现事实为锚（代码锚点与测试名已写入 phase-03 v1.4 §3 依据列）。

## 二、当前产出情况

### 本会话产物清单（git 变更面 = 规格/QA 文档 5 文件 + handoff 本文件改写，零产品代码改动）
1. `project/mission/phase-03.md`：v1.3 → **v1.4**——头注 v1.4 同步注记 + §3 标题范围改 D120–D150 + **新增 D148/D149/D150 三行**（内容、依据列含代码锚点与测试名：bt_download_restart_trusts_boundary_pieces_from_sidecar / bt_download_recheck_trusts_boundary_pieces_from_snapshot / shutdown_sends_pausebt_to_bt_downloading_tasks / bt_progress_map_counts_partial_piece_bytes_for_single_selected_file 等；D145 行 seeding 门控句修订声明由 D148 行承载）。
2. `project/mission/phase-02.md`：v1.27 → **v1.28**——头注 v1.28 注记 + **FR-02-03 v1.19 行内修订**（列值主口径升级 = 逐文件到手字节、几何交集降为回退臂、目录行分子升级、bt_file_bytes 持久化，引 D150）。
3. `project/features/08-modify-bt.feature`：v1.54 → **v1.55**——场景清单行补 v1.55 摘要 + 头注 v1.55 修订注块 + **场景 14 判据面修订**（Given 扩部分片窗口；文件行主口径 = 逐文件到手字节（done+partial，Σ ≡ 任务 downloaded 守恒）、几何交集降为回退臂；目录行分子升级分母规则不变；列值磁盘态补重启快照底数面；列形态/添加框不渲染判据不变；场景名与稳定序号不变）。
4. `project/qa/08-modify-bt-qa.md`：v1.54 → **v1.55**——头注 v1.55 同步注 + **QA-MB-14 用例表落行扩面**（操作列补部分片窗口轮；判据列重写：整片窗口情形（步进集合仍成立）/部分片窗口情形（列值非零 + Σ 恒等——十五轮回归判据）/回退臂守恒/重启快照底数；算法级判别单测名更新两件）。
5. `project/mission.md`：v1.77 → **v1.78**——v1.78 大纲注记（三锁值 + 四文档版本链 + 否决窗口开放）。
6. `project/handoff.md`：本文件。

### 验证证据
| 验证项 | 结果 | 命令/方法（cwd = swarm-ezr2 根，可复现） |
|---|---|---|
| APS dry-check（Gherkin 规范化与修剪） | **PASS（rc=0）**——features/08-modify-bt.parser rc=0 + dry-checker rc=0；findings 103 = 修改前基线 103 完全等价（possible-synonym 63→64 / near-duplicate 40→39，仅 1 条因改写文本重分类），零结构性新增 | `(cd .tools/Acceptance-Pipeline-Specification && bb gherkin-parser <feature> <ir> && bb gherkin-ir-dry-checker <ir> <out>)`（bb v1.13.232，输出落 `.work/tmp/`；基线对照 = git show HEAD:project/features/08-modify-bt.feature） |
| 产品测试基线 | 沿十五轮归档 1740P/0F/3I（本轮零代码改动，无重跑义务） | `CARGO_INCREMENTAL=0 cargo test --bin ezr`（cwd = project/ezr） |
| 锁值实现事实锚核证 | 三锁值锚点逐一 grep/Read 落实（预填环无 seeding 门控、shutdown 分流、per_file_selected_bytes 事件链、bt_file_bytes 落库/持久化/双臂回退） | 见 phase-03 v1.4 §3 依据列文件:行号 |
| RAG 索引 | 产出写入后增量刷新 | `bin/rag/rag index project --types md,rs,py,toml,yaml` |

### 对账口径
- **本轮改动面 = 规格/QA 文档 5 文件 + handoff，零产品代码、零测试代码改动**——全量测试基线沿十五轮 1740P/0F/3I 不变（无需重跑）。
- **版本链**：phase-03 v1.3→v1.4、phase-02 v1.27→v1.28、features/08 v1.54→v1.55、qa/08 v1.54→v1.55、mission v1.77→v1.78（五版本号递进互引一致）。
- **锁值来源对账**：D148/D149 登记值 = 十四轮 notes/INDEX.md 轮记（双根因①②修复描述）+ 代码锚点核证；D150 登记值 = 十五轮 handoff「实现定义值登记」原文 + 代码锚点核证；QA-MB-14 扩面判据 = 十五轮复现测试 bt_progress_map_counts_partial_piece_bytes_for_single_selected_file 判据（单勾选 done=∅ partial 非空 → 列值非零且 Σ=downloaded）。
- **退役声明**：D145「门控锚定 spec.seeding」句（由 D148 行承载修订）、FR-02-03 v1.18 几何交集主口径（由 v1.19 注记承载降级）、QA-MB-14「2-piece 步进集合」主判据（由 v1.55 承载降级为整片窗口情形）——均沿「历史条款句保留原文、以修订注记承载退役」先例。

### 待办与待批（未决项）
- 无 blocked。**裁决落账（操作者 20261217 chat 选择题面板）**：
  ①**合成确认「准确，无需修改」**：D148/D149/D150 三锁值与场景 14/QA-MB-14 v1.55 判据扩面全项批准，否决窗口关闭定案生效（批准注记已入 phase-03 v1.4 头注 / phase-02 v1.28 注记 / mission v1.78 注记）；
  ②**PieceMap 布局错位 = 裁定开专项 coder 轮修复**（遗留受限项第 1 条）：待开工专项轮，任务面 = 任务创建落库 metainfo 序 + 树展示序解耦 + 交错布局 fixture，与十五轮显示面正交；
  ③**QA fixture 可执行化**（归 QA 轮，沿袭待办）：四套件（14/15/16/17）+「q 重启进度保留」+「部分勾选初期进度非零」+「修改窗口文件进度部分片非零」（QA-MB-14 v1.55 判据已就位）纳入 09/01/08 回归。
- **demo 镜像同步**（归后续 coder 轮，FR-03-14⑤ 面，沿袭）：零连接文案 + docs 几何，与本轮改动面无关。
- **边界 piece 未选中前缀调度优化口**（十三轮登记沿袭）：归后续轮裁决。

### 移交建议
- **six-pack/coder（首选，操作者已裁定）**：PieceMap 布局错位专项轮——任务创建落库 metainfo 序 + 树展示序解耦 + 交错布局 fixture（数据正确性风险，与显示面正交）。
- 其后可选：**six-pack/QA**（fixture 可执行化 + QA-MB-14 v1.55 新判据覆盖面核对）、或 cleaner/architect/hardender 常规加固链。

By specifier.
