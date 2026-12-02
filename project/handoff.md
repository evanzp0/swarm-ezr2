# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/specifier（20261202 pieces 在传窗口 bug 修复轮：🟦 计数与并发数不符核查修正 + x/y 同源计数 + demo 同构落地）——已完成**
> 路径：**six-pack/specifier（本轮）** ✓ → cleaner → architect → QA（产品端 coder 实现轮从本 handoff 直接开工）
> 会话：six-pack-specifier-pieces-inflight-window（上游交接 = min_split 1024 轮 handoff + 操作者 bug 报告指令；串行前台）
> 环境：stable 1.96.0（rustup 阿里云镜像装齐沿袭）+ rsproxy sparse + APS bb 1.13.230（bb 现存 ~/.local/bin 与 APS 仓库内两处，旧 .tools/bin/bb 记录失效）+ pyte（PTY harness）
> 受限项：①QA runner APS verdict 层未重建（沿袭，接口清单在 notes/testing）；②MDM 参考仓 `.tools/misterdownloadmanager` 丢失沿袭——本轮微口径裁决以 phase-05 v1.6 条款与 D106/D107 为权威源，无碍；③chat 选择题面板不可用沿袭（受限退化，操作者指令文本即阶段 1 答案）；④verify_ezr.py S 段与 pieces 分块口径漂移沿袭（见遗留受限项⑤）

## 〇、本轮（20261202 pieces 在传窗口 bug 修复轮）完成情况

### 操作者指令与核查结论
- 指令：bug 报告——「通过 ezr-demo 观察到 http 任务的 pieces 窗口中的块显示不符合逻辑，比如『正在下载』的 block 和并发数不符，仔细检查 spec 和 ezr-demo 中不同状态的 block 是否符合逻辑，不符合逻辑的就把 spec、qa 和 demo 修改正确」。
- **核查结论（四态逐一）**：规格四态字节覆盖映射（D103）本身自洽（🟩 整块落盘/🟦 在传且下载中优先/🟨 有落盘无在传/⬜ 无字节无在传；暂停臂、重启臂、门槛臂均符合逻辑）——缺陷在 **demo 段快照实现**：①`make_http_leases` 把 reserved 建为整段（未领段亦整段在传）且 tick 不逐帧推进 cursor（仅收口快照）→ 下载中**全网格 🟦 ≫ 并发数**（bug 根因）；②`http_chunk_done` = Σ⌊(cursor−start)/分块⌋ 逐段下取整违反「x/y 与网格同源」（完成态 x = y−1 漏末块零头、续传跨段零头漏计）；③docs §6.5 正文残留 v1.63「单位段/动态分段/分配即算」文案与头部注矛盾。规格侧缺口 = 在传窗口尺度未钉住（D106 补齐）。
- Inversion 受限退化沿 v1.45–v1.67 先例：操作者指令文本即阶段 1 答案；阶段 2 未触发——残余微口径 2 项按源裁决登记 **D106/D107**（phase-05 v1.6 §11，可回退；细节见本 CHAT 答复与「实现定义值登记」节）。
- 规格三层同步完成：phase-05 v1.6（头部修订注 + §3 新增「pieces 在传窗口与计数同源」条款 + §3 D104 行示例对齐 v1.5 现行值 + §11 D106/D107）+ mission.md v1.68（修订注）+ features/05-ui-pieces v1.68（修订注 + 场景 03 增补 🟦 计数约束断言 + 场景 01 元信息行 x/y 同源口径钉死 + 清单行注）+ qa/05 v1.68（v1.68 同步注 + QA-UP-01/03 判据增补）；**features/13 与 qa/13 核证零变化**（pieces 显示面归 05，13 面切分对齐断言不受本轮影响）。

### ezr-demo 同构落地（操作者指令显式授权面）
- **在传窗口修正（D106）**：段快照三元组 = (start, cursor, reserved)（段尾由平铺衔接派生 = 下一段 start 或 total；sidecar 持久化口径 (start,cursor,end) 不变）；`make_http_leases` 创建/领用认领未发生（reserved = cursor，未领段 (s,s,s)）；认领在写窗口 = 前沿所在显示块内（`http_claim_window_end` = min(段尾, 前沿块尾)）；`Task::sync_http_segments` 逐帧 cursor = start + conn.done 推进（tick HTTP 臂收尾调用）→ **🟦 块数 = 持有在传认领的活动连接数（≤ 并发）**。
- **x/y 同源计数修正（D107）**：`http_chunk_done`/`http_frontier_chunk` 改已提交并集归并扫描逐块覆盖判定（与网格同一判定语义，O(段数+块数)）；完成态 x = y = ⌈size/分块⌉。
- **种子任务**：新增 `feed-pack-24m.zip`（HTTP 下载中，24 MiB = 24 块、并发 4、已下载 8 MiB、400 KB/s——全网格单屏可视确定性观察窗）。
- docs 设计规范头部 v1.68 注 + §6.5 正文 v1.68 化（元信息行/四色表/前沿定位/残余 v1.63 文案清退）+ README 变更记录 48。
- 产品端 ezr 实现归下一 coder 轮（同构面：Task::pieces/chunk_info 段快照 reserved 语义 + x/y 同源计数 + 在传窗口口径，D106/D107 为唯一依据）。

### 验证证据
| 验证项 | 结果 | 命令（cwd = ezr-demo，前台串行） |
|---|---|---|
| bin 单测全量 | **90P / 0F**（83 + 新增 7：🟦=活动连接数 / cursor-reserved 同步与窗口钳段尾 / Connecting 认领释放 / 认领窗口不越前沿块 / 完成态 x=y 含末块零头 / x 与网格 🟩 同源多形态 / 续传跨段零头满块计入） | `cargo test --bin ezr-tui-demo` |
| clippy --all-targets | 零警告（type_complexity 机械 type alias，行为不变） | `cargo clippy --all-targets` |
| rustfmt | 无 diff | `cargo fmt --check` |
| PTY 端到端（新增） | **scripts/verify_v168.py 10 判据全过**（G0-G3/G1b：feed-pack 🟦 块数 == 4 = 并发 4 逐连接点亮 + ubuntu 视口 🟦 ≤ 8 上界 + 元信息并发口径 + C 暂停臂 🟦=0；H0-H2：ffmpeg 完成态 **92/92 块** + 全 🟩 无 🟨/⬜） | `python3 scripts/verify_v168.py` |
| PTY 回归 | **scripts/verify_v167.py 24 判据全过**（D 臂随 feed-pack 占槽同步为三删——排队任务即时抢占释放槽位，两删不再净腾一槽） | `python3 scripts/verify_v167.py` |
| APS dry-check（05-ui-pieces 修订 vs HEAD 基线） | **Δ0**：findings 逐字相同 26/26（1 high 沿袭旧发现同集）、parse exit 0、step_occurrences 89 vs 88（新增 And 步骤零新发现） | `(cd .tools/Acceptance-Pipeline-Specification && bb gherkin-parser … && bb gherkin-ir-dry-checker …)`（修订版与 `git show HEAD:` 基线同跑） |
| release 构建 | target/release/ezr-tui-demo 与源码一致；bin/ezr-tui-demo 副本待 complete 前重建 | `cargo build --release --bin ezr-tui-demo` |

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器。需求权威 = `mission.md`（v1.68）+ `mission/phase-05.md`（v1.6：FR-05-01~14 + D95–D107，MDM 移植 + pieces 分块显示 + min_split 1024 + 在传窗口/x-y 同源）+ `mission/phase-01.md`（v1.58 注记）；ezr 不做旧版本兼容沿袭。
- ezr-demo：仓库内独立子项目；本轮按操作者显式指令直接实现（源码 + docs + README 变更记录 48 + verify_v168.py + fixture）。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| （历轮 + MDM 移植批次 1~5 + 遗留销项轮 + 速度优化轮 + pieces 显示轮 + min_split 1024 轮） | 沿上轮账 | 已交付 | 上轮口径：demo 83P/0F + 产品 bin 1286P + 13 集成/hardening 全绿 + QA runner 9 套件 128P（历轮 handoff 归档） |
| **pieces 在传窗口 bug 修复轮（本轮，20261202）** | **规格三层（phase-05 v1.6 + mission v1.68 + features/05 v1.68 + qa/05 v1.68）+ ezr-demo 段快照/计数修正与 PTY 套件 + feed-pack fixture** | **已交付（bug 修正全落：spec/qa/demo 三面）** | demo 90P/0F + clippy 零警告 + fmt 无 diff + APS dry-check Δ0 + PTY v168 10 项全过 + v167 回归全过 |

### 遗留受限项（当前有效）
- **①全仓 >100 变异点存量（重测账沿袭）**：21 文件 >100，归 architect 轮模块边界裁决（rust.md §7）。
- **②CPD/CRAP 重测账沿袭**：226 组 / ACTIONABLE=122，归 cleaner/architect 轮。
- **③QA runner APS verdict 层未重建**：9 套件为产品面 runner（PTY 端到端）；qa/05 本轮判据变化已落规格面，runner（suite_ui_pieces.py）同步归产品端 coder/QA 轮（产品 pieces 实现轮一并改判）。
- **④本轮 demo 侧遗留**：无。段快照语义/同源计数/在传窗口/文档/PTY 五面同步完成；产品端实现面归 coder 轮。
- **⑤verify_ezr.py S 段漂移（v1.66 起沿袭）**：其 pieces 断言仍为 v1.45 动态段口径，与分块四态口径相反——v1.66 轮以 verify_v166.py 为该面验证权威、v1.67 轮 verify_v167.py、本轮 verify_v168.py（三脚本构成现行 pieces 验证链）；verify_ezr.py S 段重建归 QA 轮。

### 实现定义值登记（累计覆盖为最新全量）
- D95–D100、D101–D104、D105 沿袭有效（操作者否决窗口开放）；批次 1~5 与历轮登记沿袭有效。
- **本轮新增（可回退，操作者否决 = 以裁决文本 begin six-pack/specifier）**：
  - **D106** pieces 在传窗口：🟦 判定「在传」= 已认领在写（§2 reserved 语义，claim 写前认领非整段预占）；窗口尺度 = 写前认领深度，demo = **前沿所在显示块内**（reserved = min(段尾, 前沿块尾(cursor))，cursor 逐帧 = start + conn.done）→ **🟦 块数 = 持有在传认领的活动连接数（≤ 并发）**；未领段/已收口段/Connecting 无在传不亮 🟦；demo 段快照三元组 = (start, cursor, reserved)，段尾由平铺衔接派生（sidecar (start,cursor,end) 不变）；产品端 reserved 由 planner 真值承载。根因依据 = 操作者 bug 报告 + demo 整段 reserved 核证。
  - **D107** x/y 同源计数：x = 已完成分块数 = 网格 🟩 计数同源（逐块字节覆盖判定，含末块零头收口——完成态 x = y = ⌈size/分块⌉）；demo Σ⌊(cursor−start)/分块⌋ 逐段下取整判废（末块零头漏计 → 完成态 x = y−1；续传跨段零头漏计）；前沿定位同源改判（首个非 Done 块）。依据 = 05-ui-pieces-01「x/y 与网格同源」既有条款 + 本轮核查发现。

## 二、当前产出情况

### 本会话产物清单（20261202 pieces 在传窗口 bug 修复轮）
1. **需求与规格（project/）**：
   - `mission/phase-05.md` v1.6：头部修订注（操作者 bug 报告 + Inversion 受限退化登记 + 核查结论）；§3 新增「pieces 在传窗口与计数同源（v1.6/D106/D107）」条款；§3 D104 行块大小示例对齐 v1.5 现行值（1.00 MiB）；§11 D106/D107 新增行 + 收尾注更新。
   - `mission.md` v1.68：修订注（bug 报告指令 + 核查结论 + D106/D107 摘要 + 同构面与归责）。
   - `features/05-ui-pieces.feature` v1.68：头部修订注；场景清单行 03 注；场景 01 元信息行 x/y 同源口径钉死（D107）；场景 03 标题注 + 新增 🟦 计数约束断言行（D106）。窗口形态/图例/交互/门槛/暂停/重启臂零变化。
   - `qa/05-ui-pieces-qa.md` v1.68：v1.68 同步注；QA-UP-01 判据增补（x/y 同源含末块零头收口）；QA-UP-03 判据增补（🟦 块数 = 持有在传认领的活动连接数 ≤ 并发，原 bug 形态判废）。
2. **ezr-demo 实现（ezr-demo/）**：
   - `src/app/model.rs`：段快照 (start, cursor, reserved) 语义收敛（段尾派生 `http_segment_end`）；`http_committed_union`/`http_block_covered` 归并扫描底座；`http_chunk_done(segs, total, cb)`/`http_frontier_chunk` 同源重写；`http_claim_window_end` 认领窗口；`Task::sync_http_segments` 逐帧同步；`make_http_leases` 创建/领用认领未发生（未领段 (s,s,s)）；chunk_info 传 total；新增单测 7 项 + 既有 3 测试口径更新。
   - `src/app/sim.rs`：HTTP 臂收口按派生段尾、领用谓词按段尾判定 + conn.end 派生段尾、逐帧 `sync_http_segments()`。
   - `src/app/demo.rs`：种子任务 feed-pack-24m.zip（24 MiB/并发 4/8 MiB 已下载/400 KB/s）。
   - `scripts/verify_v168.py` 新增：PTY 端到端 10 判据（G 臂 🟦 计数 vs 并发 + H 臂完成态 92/92 + C 暂停臂复核）。
   - `scripts/verify_v167.py`：D 臂三删同步（feed-pack 占槽）+ 头部注。
   - `bin/ezr-tui-demo`：release 构建重建副本（与当前源码一致）。
   - `README.md` 变更记录 48 + `docs/ezr-demo UI界面及交互设计规范.md` 头部 v1.68 注 + §6.5 正文 v1.68 化。
3. **notes/**：`architecture.md` 本轮节（D106 模型/D107 同源/三元组语义）+ `testing.md` 本轮节（fixture 槽位联动/确定性计数窗/完成态页签）+ `environment.md` 本轮节（bb 双位置）+ INDEX 同步。

### 验证证据
（见〇节表格；数字均可从命令复现。）

### 对账口径
- bin 测试 83 → 90（新增 7；既有 3 测试断言口径随段快照语义更新，数量不变）。
- clippy：1 条 type_complexity（测试内嵌类型别名 Segs 化解，行为不变）。
- APS dry-check：05-ui-pieces 修订版与 HEAD 基线逐字同跑，findings 26/26 相同 Δ0（1 high 沿袭旧发现）。
- PTY：verify_v168 10 项全过（新增面）+ verify_v167 24 项全过（回归面，D 臂三删同步）。
- features/13、qa/13：核证零修改（pieces 显示面归 05；13 的切分对齐断言与本轮无涉）。

### 待办与待批（未决项）
- **无未决阻塞项。** 微口径 2 项已按源裁决登记 D106/D107（可回退）并在 CHAT 答复中详细说明（如需否决，以裁决文本 begin six-pack/specifier 即可）。
- 提醒沿袭：USTC 对压测 IP 有 abuse 限速，外网对表前必须 curl 对照复测环境基线（上上轮登记）。

### 移交建议
- 产品端实现：`six-pack/coder`（同构面 = 产品 Task::pieces/chunk_info 段快照 reserved 语义 + x/y 同源计数 + 在传窗口口径 + QA runner suite_ui_pieces.py 同步）——以本 handoff、phase-05 v1.6 与 D106/D107 为唯一依据。
- 亦可按链顺 cleaner → architect → QA 继续（demo 侧已自验证，产品端实现完成后 QA 终验）。
