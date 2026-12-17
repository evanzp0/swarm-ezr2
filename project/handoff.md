# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/coder（20261217 十五轮——修改任务窗口文件进度部分片清零修复轮：tree panel「下载进度」列升级为逐文件到手字节（done+partial），engine 事件源单源分摊 + Task.bt_file_bytes 落库持久化；phase-03 v1.3 + mission v1.77 沿袭）**
> 路径：specifier（20261210 遗留清理轮）✓ → coder ✓ → cleaner ✓ → architect ✓ → hardender ×3 ✓ → QA ×2 ✓ → specifier（20261214 phase-03 建档）✓ → coder（20261214 demo 同构 + bug 轮）✓ → QA（20261214-2）✓ → coder（20261215 一轮 FR-03-01–13）✓ → coder（二轮 磁力四根因）✓ → coder（三轮 实网闭环 + 退出）✓ → coder（四轮 DHT traversal）✓ → coder（五轮 假 toast）✓ → coder（六轮 DHT/PEX 默认值 + 退出延迟）✓ → coder（七轮 元数据 DHT/BEP-9）✓ → coder（八轮 BEP-10 发送口径）✓ → coder（九轮 DHT/PEX peer 获取差距）✓ → coder（十轮 做种态重启十缺陷）✓ → coder（十一轮 做种重启跨界 piece + 进度长平台）✓ → coder（十二轮 做种校验窗页签归属 + 空格停止消失）✓ → coder（十三轮 磁力部分勾选进度口径）✓ → specifier（20261217 规格面同步）✓ → coder（十四轮 重启进度清零）✓ → **coder（本轮，20261217 十五轮）**
> 会话：six-pack-coder-20261217-modify-tree-progress（上游交接 = handoff.md 历史总账 + 操作者十五轮指令：磁力多文件 BT 任务单勾选下载已有进度后，修改任务窗口 tree panel 文件进度仍 0；排查 .torrent 同病；不得改坏下载列表进度条，修复后连带验证列表进度条与详情面板已下载字节；ezr 不需要兼容旧的版本）
> 环境：nightly（rust-toolchain.toml）经 rsproxy 镜像装齐（rustup 1.29.3 / rustc 1.100.1 stable + 1.102.0-nightly，本轮会话开工前经 rsproxy 重装验证）；cargo 经 `$HOME/.cargo/bin`（新 shell 先补 PATH 注入）；cargo registry rsproxy（`~/.cargo/config.toml`）；全量测试 `CARGO_INCREMENTAL=0 cargo test --bin ezr` 本轮实测 ≈216s；沙箱盘 9.9G（本轮后余 ≈6.3G）；PTY 探针 pyte/torf 沿袭。**本轮验证口径 = 全量 1740P/0F/3I（基线 1730P + 十四轮 3 + 本轮 7 新测试）+ fmt CLEAN + clippy --all-targets 0 警告。**

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 MDM 移植 + BT 引擎 + TUI）。需求权威 = `mission.md`（v1.77）+ `mission/phase-01.md` + `phase-02.md` + `phase-03.md`（v1.3）+ `phase-04.md` + `phase-05.md`；ezr 不做旧版本兼容（操作者钦定沿袭）。
- ezr-demo：仓内 TUI 界面演示原型（镜像参照物）。本轮零改动（demo 无修改对话框进度列面，grep bt_progress_map/BtProgress 零命中，无需同构）。
- 前轮链条：specifier → coder → cleaner → architect → hardender（×3）→ QA（×2）→ specifier（phase-03）→ coder（demo 同构 + bug 轮）→ QA（遗留清理）→ coder（FR-03-01–13）→ coder（磁力四根因）→ coder（实网闭环 + 退出修复）→ coder（DHT traversal）→ coder（假 toast）→ coder（DHT/PEX 默认值 + 退出延迟）→ coder（元数据 DHT/BEP-9）→ coder（BEP-10 发送口径）→ coder（DHT/PEX peer 差距）→ coder（做种态重启十缺陷）→ coder（十一轮 双缺陷）→ coder（十二轮 双缺陷）→ coder（十三轮 进度统计口径）→ specifier（规格面同步）→ coder（十四轮 重启进度清零）→ **coder（本轮 修改窗口文件进度）**。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| （历轮至 20261217 十四轮 + specifier 规格同步） | phase-01/02/05 规格三层 + 产品端全量实现 + MDM 引擎移植 + 加固测试族 + FR-03 全量 + 磁力会话根因链 + DHT traversal/PEX/LSD + 做种态重启十缺陷 + trusted_done 跨界 piece 采信（做种态→下载态）+ requests_per_piece 整片申领 + in_done_group 页签分组 + partial_selected_bytes/report_downloaded 进度口径 + 规格锁值 D135–D147 入 phase-03 v1.3 + D148/D149（下载态重启跨界片采信 + q 退出 PauseBt 分流） | 已交付（历轮 handoff 归档） | 全量 1733P/0F 基线（十四轮） |
| **coder（本轮，20261217 十五轮）** | **修改任务窗口文件进度部分片清零修复**：①`bt/engine/pieceio.rs` 新增 `per_file_selected_bytes(pmap, done, partial)`——done 片按 `write_plan` 逐文件段拆分 + partial 片逐块与选中写计划求交（钳片长、未选中文件恒 0），spec.files 序向量，**Σ ≡ report_downloaded 守恒**（单测锁定）；②`Evt::BtProgress` 两发射点（事件臂 + 周期 tick 臂）与 `report_stopped` 增带 `file_bytes`；③`Task.bt_file_bytes` 落库（on_bt_progress/on_bt_stopped Paused 臂）+ `TaskSnapshot.bt_file_bytes` 持久化（serde default，From 转换双向 + 回填臂）；④`bt_progress_map`：快照长度对齐时优先精确向量（未选文件渲染前钳零），未对齐/旧档回退 done 几何交集（既有行为面零扰动） | 已交付 | 见下验证证据 |

### 遗留受限项（当前有效）
- **demo 镜像漂移两处（沿袭，归后续 coder 轮 FR-03-14⑤ demo 同构面，本轮未触碰）**：①demo 元数据窗口零连接文案仍为 `未发现 peer，持续重试中…`（产品八轮已改 `正在发现并连接 peer…`，demo src/ui/meta.rs:75 + 守卫 ui/mod.rs:2574/2584 同旧形态）；②demo docs《ezr-demo UI界面及交互设计规范》元数据窗口几何仍载 64×9 两处（910/2030 行）+ 零连接文案引用一处（2042 行）。ezr-demo/ 在 project/ 工作区之外，操作者指令即可销项。本轮改动 demo 无对应面（grep 零命中），无需同构。
- **边界 piece 未选中前缀调度语义（十三轮登记沿袭，非缺陷）**：piece 内块申领自 begin=0 线性铺开，首个边界 piece 的未选中前缀先占管线——64 KiB/s × 1 MiB 前缀 ≈ 14-16 s 内速度 > 0 而选中进度仍 0%。属调度语义非统计缺陷；本轮 tree panel 列值升级后该窗口内文件进度仍可能短暂偏低（未选中前缀字节不计列值，正确口径），优化口（refill 对边界 piece 选中段优先申领）归后续轮裁决。
- **跨界 piece 采信的信任锚边界（十四轮登记沿袭，与 D145/D148 同源）**：下载态/做种态重启对跨界 piece 均按快照位图采信免盘验——跨重启的盘上损坏若恰好只落在跨界 piece 选中段，盘验无法发现。整块选中 piece 照常盘验（缺损仍降级）。qBt fastresume 同源口径，操作者如要求更强校验可指令后续轮。
- **重启后修改窗口列值的 ≤1s 陈旧窗（本轮登记，低影响）**：q 退出链 save_registry 先于退出窗内 BtStopped 事件消费（十四轮已登记的同款机制）——注册表 bt_file_bytes 快照相对 sidecar 终态最多 ≤1s 陈旧；重启后 paused 态修改窗口列值以注册表快照为底数，引擎一旦重启运行即被 BtProgress 精确值覆盖。qBt 同为秒级刷新口径，无用户可见影响。
- **本轮登记（沿袭候查，超出本轮职责边界，未修）**：`PieceMap::new` 以 `spec.files`（对话框树序 flatten 产物）为字节布局基准、`spec.meta`（metainfo）只供 piece 哈希——若种子的 info.files 顺序与树序 flatten 产物不一致（metainfo 文件列表按目录交错排列时 bt_build_tree/bt_tree_files 的 DFS 输出会重排，如 `[a/x.txt, b/y.txt, a/z.txt]` → 树序 `[a/x.txt, a/z.txt, b/y.txt]`），write_plan 的字节映射将偏离真实全局布局，piece 哈希过验后数据写入错误文件偏移（静默数据损坏风险）。本轮所有自测夹具与 QA fixture 均为树序==metainfo 序（同序时两者自洽），缺陷未显形；修复归属与优先级请操作者裁决（修法 = 任务创建时以 metainfo 序落库 files、树仅作展示序）。本轮不改（超 bug 范围），如实登记。
- **QA fixture 仍未开工**（沿袭）：suite_dht/suite_pex_lsd/suite_bep10_fast/suite_magnet_task 对应 14/15/16/17-qa.md 归 QA 轮可执行化；十三轮建议把「部分勾选下载初期进度/大小非零」纳入 09-bt-engine / 01-tui-display 回归；十四轮补「q 重启进度保留」判据（两引擎测试）；**本轮补「修改窗口文件进度部分片非零」回归判据 = `bt_progress_map_counts_partial_piece_bytes_for_single_selected_file`（QA-MB-14 现行判据「2-piece 步进集合」对部分片窗口不再充分，QA 轮同步时按本判据扩面）**。
- **LSD 多播端到端沙箱受限**（沿袭）：多播组回环无路由，纯函数级覆盖；多播端到端验收归 QA harness（15-pex-lsd-qa 场景 04）。
- **磁力会话 tracker 通道暂未接代理**（沿袭）：MetaSessionSpec 无 proxy_endpoint，tracker 直连。
- **沿袭登记（非本轮域）**：PTY verify 家族环境沿袭失败（20261110「不修」沿袭）；live 三件套 #[ignore] 沿袭，实网复测以操作者实机为准；沙箱对 0314831 磁力链的实网会话未收敛（非代码缺陷，live 复测以 92438be 为准）；历史轮沙箱探针脚本会话级不归档。
- pyte/torf 依赖脚本需 pip install；cargo 经 `$HOME/.cargo/bin`；磁盘空间沙箱盘 9.9G（bin/swarm complete 会自动清理 target/ 等构建缓存）。
- **工具显示伪影纪律（沿袭，environment.md 已沉淀）**：bash 通道回显把 `[h` 序列吞掉（`[http]` 显示为 `ttp]`）——文件内容核对必须 Read 工具/python 布尔断言，看到 `ttp]` 先怀疑显示伪影再定案。
- 本轮无 blocked 事项。

### 实现定义值登记（累计覆盖为最新全量）
- **产品侧 D44–D149 全部有效**：D44–D59 见 phase-02 §3、D60–D119 见 phase-02 各行、D120–D147 见 phase-03 v1.3 §3、D148/D149 见十四轮登记（编号与入规格归下一 specifier 轮裁决）。
- **本轮行为面变化（待 specifier 下轮锁值入规格，登记值如下）**：
  - **D150（建议编号）修改任务窗口文件进度列值口径升级**：列值 = 逐文件到手字节 ÷ 文件 size——done 片按 write_plan 逐文件段 + partial 片逐块与选中写计划求交（钳片长、未选中文件恒 0），**Σ 文件值 ≡ 任务 downloaded 守恒**（列表进度条/详情已下载同源对账，十三轮口径的自然延伸）；事件源单源分摊（`per_file_selected_bytes`），BtProgress/BtStopped 携带 `file_bytes`（spec.files 序），`Task.bt_file_bytes` 落库 + `TaskSnapshot.bt_file_bytes` 持久化（serde default）；快照长度未对齐或旧档（空向量）回退 done 几何交集（FR-02-03 v1.17/D109 的「done piece ∩ 文件字节范围」成为回退臂而非主口径）。目录行 = 子树选中文件到手字节合计 ÷ 子树选中文件 size 合计（口径随分子升级，分母规则不变）。QA-MB-14 现行「2-piece 步进集合」判据对部分片窗口不再充分，QA 轮按本轮复现测试判据扩面。

## 二、当前产出情况

### 本会话产物清单（git 变更面 = 产品代码 8 文件 + notes 3 文件 + handoff 本文件改写）
1. `project/ezr/src/bt/engine/pieceio.rs`：新增 `per_file_selected_bytes`（+~40 行）+ 测试 2 件（跨文件拆分 + 单选中文件部分片前缀排除，含 Σ ≡ report_downloaded 守恒断言）。
2. `project/ezr/src/engine/mod.rs`：`Evt::BtProgress`/`Evt::BtStopped` 各加 `file_bytes: Vec<u64>` 字段（+2 行）。
3. `project/ezr/src/bt/engine/mod.rs`：两处 BtProgress 发射点 + `report_stopped` 填充 `file_bytes`（+3 行）。
4. `project/ezr/src/app/engine/evt.rs`：两事件臂透传 `file_bytes`（+4 行）+ 既有测试构造点补参。
5. `project/ezr/src/app/engine/bt.rs`：`on_bt_progress`/`on_bt_stopped`（Paused 臂）落库 `t.bt_file_bytes`（非空才覆盖，空向量不清空既有值）+ 新测试 2 件（存储/空向量保持 + 暂停终态落地）。
6. `project/ezr/src/model/task.rs`：`Task.bt_file_bytes: Vec<u64>` 字段（+2 处：字段 + new_queued 初始化）。
7. `project/ezr/src/model/registry.rs`：`TaskSnapshot.bt_file_bytes` 持久化（serde default + skip_serializing_if）+ From 双向转换 + 回填臂（BT 任务且空时回填）+ 往返测试 1 件。
8. `project/ezr/src/app/bt_dialog.rs`：`bt_progress_map` 精确向量优先/几何回退双臂 + 新测试 2 件（十五轮复现判据：单勾选 done=∅ partial 非空 → 列值非零且 Σ=downloaded；长度失配回退臂）。
9. `project/notes/architecture.md`：十五轮一条（逐文件到手字节事件源单源化 + 守恒式判据）。
10. `project/notes/testing.md`：十五轮一条（bt_list_move 相对增量陷阱 + 夹具状态断言衔接）。
11. `project/notes/INDEX.md`：十五轮摘要行置顶。
12. `project/handoff.md`：本文件。

### 验证证据
| 验证项 | 结果 | 命令/方法（cwd = project/ezr，可复现） |
|---|---|---|
| TDD 红相（pieceio 层） | 2 新测试编译红（E0425 函数不存在）→ 实现后绿 | `cargo test --bin ezr per_file_selected` |
| TDD 红相（app 层复现） | `bt_progress_map_counts_partial_piece_bytes_for_single_selected_file` 修复前 FAIL（left: 0 / right: 5，精确复现操作者报告的 tree panel 0）→ 实现后 PASS | `cargo test --bin ezr bt_progress_map` |
| 聚焦绿相 | file_bytes 相关 8 测试全 PASS（pieceio ×2 + 存储 ×2 + 对话框 ×2 + registry ×1 + 既有 bt_progress_map 族 ×9/10 含回退臂） | `cargo test --bin ezr bt_progress_map` + `cargo test --bin ezr file_bytes` + `cargo test --bin ezr bt_file_bytes` |
| 全量测试 | **1740P / 0F / 3I**（基线 1733P/0F + 本轮 7 新测试，计数自洽；216s） | `CARGO_INCREMENTAL=0 cargo test --bin ezr` |
| fmt 基线 | CLEAN（改动已收敛进 fmt） | `cargo fmt --all && git diff --stat`（仅 8 产品文件 + notes，无格式漂移面） |
| clippy 基线 | --all-targets **0 警告**（useless_conversion 1 处按提示修正后复跑 0） | `CARGO_INCREMENTAL=0 cargo clippy --all-targets` |
| RAG 索引 | 产出写入后增量刷新 | `bin/rag/rag index project --types md,rs,py,toml,yaml` |

### 对账口径
- **测试计数链**：1733（十四轮基线）+ 7（本轮新测试：pieceio ×2 + app 存储 ×2 + 对话框复现/回退 ×2 + registry 往返 ×1）= 1740P/0F/3I，全量实跑复算自洽；既有测试零删除（4 处既有测试构造点因事件签名扩展机械补参 `Vec::new()`，断言零改动）。
- **产品代码改动面**：pieceio 新函数 + 事件字段/透传/落库/持久化/双臂 map 共 8 文件 +307/-10 行；`report_downloaded`/`partial_selected_bytes`/`recompute_downloaded` 逻辑**零改动**（列表进度条与详情已下载字节的既有路径原样，十三轮守恒不变量测试全绿佐证）；几何回退臂 = 原实现逐行保留（既有 bt_progress_map 族测试零翻转）。
- **行为语义边界**：①列值口径从「done 几何交集」升级为「逐文件到手字节（done+partial）」，与十三轮列表口径同源——Σ 文件值 = 任务 downloaded 成为跨显示面守恒式（测试锁定）；②.torrent 与磁力同构同修：引擎与显示层均无 magnet 分支，缺陷在 app 层分摊，单勾选 .torrent 任务同病同愈（复现测试本身即 .torrent fixture，磁力路径在任务创建处汇合同一数据面）；③未选文件恒 0 语义保留（精确向量渲染前按快照 f.selected 钳零，FR-02-19 不变）。
- **实机复测建议（可选）**：操作者实机对同一磁力链（多文件、单勾选）下载若干秒（有速度无整片窗口内）后按 M 打开修改任务窗口——预期 tree panel 选中文件行尾进度列 > 0% 且随下载增长；对照 .torrent 单勾选任务行为一致；列表进度条与详情「大小」已下载字节与 Σ 文件值一致。

### 待办与待批（未决项）
- 无 blocked。**待操作者批准（否决窗口）**：①本轮 D150 行为面（登记值见「实现定义值登记」；若操作者认为列值应保持「真实落盘字节」口径（仅 done 片）可指令回退——回退 = bt_progress_map 删除精确向量臂 + 事件字段留空即可，单点改动）；②D150 编号与入规格归属归下一 specifier 轮裁决；③**PieceMap 字节布局与树序 flatten 的潜在错位登记（见遗留受限项）**——属数据正确性风险（静默损坏）而非显示缺陷，修复需动任务创建落库面，请操作者裁决是否开专项轮。
- **demo 镜像同步**（归后续 coder 轮，FR-03-14⑤ 面，沿袭）：零连接文案 + docs 几何，与本轮改动面无关。
- **边界 piece 未选中前缀调度优化口**（十三轮登记沿袭）：归后续轮裁决。
- **QA fixture 可执行化**（归 QA 轮）：四套件 + 「q 重启进度保留」（十四轮判据）+「部分勾选初期进度非零」（十三轮判据）+「修改窗口文件进度部分片非零」（本轮判据）纳入 09/01/08 回归。

### 移交建议
- 操作者确认本轮锁值后可选择：**six-pack/specifier**（把 D150 落入 phase-03 v1.3 规格面与 features/08 对应断言，QA-MB-14 判据同步，沿十三轮后同步轮先例）、**six-pack/QA**（fixture 可执行化 + 本轮判据覆盖面核对）、或 cleaner/architect/hardender 常规加固链。
- **PieceMap 布局错位**若操作者裁定开修：建议单开 coder 轮（任务创建落库 metainfo 序 + 树展示序解耦 + 交错布局 fixture），与本轮改动面（事件/显示）正交。

By coder.
