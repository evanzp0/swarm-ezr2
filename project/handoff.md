# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/specifier（20261202 pieces 分块显示轮：min_split 双职责 + 切分对齐 + 网格四态 + ezr-demo 同构落地）——已完成**
> 路径：**six-pack/specifier（本轮）** ✓ → cleaner → architect → QA（产品端 coder 实现轮从本 handoff 直接开工）
> 会话：six-pack-specifier-pieces-display（上游交接 = 速度优化轮 handoff + 操作者指令四条：min_split_kib 双职责/pieces 纯显示不触发连接/四态全用且暂停重启正确显示/修改 ezr-demo；串行前台；产物复制 download/）
> 环境：stable 1.100.1（rustup TUNA 镜像前台装齐，本轮重测 TUNA 清单最快 1.2 MB/s 可用）+ rsproxy sparse + APS bb 1.12.197（gh-proxy 装机，.tools/aps）+ pyte（PTY harness）
> 受限项：①QA runner APS verdict 层未重建（沿袭，接口清单在 notes/testing）；②MDM 参考仓 `.tools/misterdownloadmanager` 随 .tools 清空丢失——本轮微口径裁决以产品 planner 移植版（`src/engine/planner/mod.rs`，v1.3 coder 轮逐算法移植件）为 MDM 语义权威源，无碍；③chat 选择题面板不可用沿袭（受限退化，操作者指令文本即阶段 1 答案）

## 〇、本轮（20261202 pieces 分块显示轮）完成情况

### 操作者指令与结论
- 指令四条：①min_split_kib 双职责（切分下限 + pieces 分块显示单位）且动态切分边界 = min_split_kib 倍数（对齐规则）；②pieces 网格纯显示——不影响调度切分、不触发 HTTP 重连；③四态（未下载/正在下载/部分下载/已下载）全部会用到，暂停与重启 ezr 都要正确显示；④修改 ezr-demo。
- Inversion 受限退化沿 v1.45–v1.65 先例：操作者指令文本即阶段 1 答案；阶段 2 未触发——残余微口径 4 项按源裁决登记 **D101–D104**（phase-05 v1.4 §11，可回退；操作者 20261128「遗留不需审批」预授权 + 本轮「遗留 CHAT 详细描述」指令，细节见本 CHAT 答复）。
- 规格三层同步完成：phase-05 v1.4（FR-05-01 对齐规则/FR-05-13 v1.4 分块四态/FR-05-14 双职责 + D101–D104）+ phase-01 v1.58（FR-01-106 四态语义改判注记 + 行内退役指针）+ mission.md v1.66 + features/05-ui-pieces v1.66（场景 01/02/03 修订，03 重写为分块口径 + kill -9 重启臂）+ features/13-http-turbo v1.66（场景 02/03 对齐断言 + split 示例列）+ qa/05 v1.66（QA-UP-01/02/03 判据 + v1.66 注）+ qa/13 v1.66（QA-HT-02/03 对齐判据 + 注）。
- **ezr-demo 同构落地完成**（操作者第 4 条显式指令，本轮直接实现）：分块四态网格 + 元信息行块大小 12 KiB + 前沿/计数纯函数 + 段表分块对齐 + 已提交前缀段（重启恢复）+ 连接租用窗在传映射；产品端 ezr 实现归下一 coder 轮。

### 验证证据
| 验证项 | 结果 | 命令（cwd = ezr-demo，前台串行） |
|---|---|---|
| bin 单测全量 | **83P / 0F**（+4 = 四态映射/重启恢复/段表对齐/认领索引前缀偏移） | `cargo test --bin ezr-tui-demo` |
| clippy --all-targets | 零警告 | `cargo clippy --all-targets` |
| rustfmt | 无 diff | `cargo fmt --check` |
| APS dry-check（05/13 修订后） | 0 高置信；findings 26/37 vs HEAD 基线 25/36 = Δ+1 提示级（possible-synonym，跨场景 D103 措辞族，刻意保留） | `.tools/aps && bb gherkin-parser / bb gherkin-ir-dry-checker`（两份同跑基线对比） |
| PTY 端到端 | **scripts/verify_v166.py 29 判据全过**（A 四态网格/元信息/B 纯派生幂等/C 暂停臂/D 恢复臂（删两任务腾槽后恢复 🟦 回归）/E 重启续传臂（🟩🟨⬜ 重现）/F BT 256 KB 零接触） | `python3 scripts/verify_v166.py` |

### 本轮新增测试清单（bin +4）
1. `http_pieces_grid_maps_fixed_chunks_four_states`（四态字节覆盖映射 + 🟦 优先 + 暂停转 🟨/⬜ + frontier/chunk_info）
2. `http_resume_sidecar_restores_chunk_states`（重启续传：前缀段恢复 🟩/🟨/⬜ + 整块计数不计零头）
3. `make_http_leases_aligns_fresh_tiling_to_chunk_multiples`（D101 镜像：段起止 = 分块倍数、平铺衔接恰覆盖）
4. 既有 prefill/partition 两测试扩前缀段特判（cursor=end 已提交段 + 租用段认领偏移）

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器。需求权威 = `mission.md`（v1.66）+ `mission/phase-05.md`（v1.4：FR-05-01~14 + D95–D104，MDM 移植 + pieces 分块显示）+ `mission/phase-01.md`（v1.58 注记）；ezr 不做旧版本兼容沿袭。
- ezr-demo：仓库内独立子项目；本轮按操作者显式指令直接实现（源码 + README 变更记录 46 + docs 设计规范头部注 + §6.5 注 + scripts/verify_v166.py）。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| （历轮 + MDM 移植批次 1~5 + 遗留销项轮 + 速度优化轮） | 沿上轮账 | 已交付 | 上轮口径：bin 1204P/0F + 13 集成/hardening 全绿 + QA runner 9 套件 128P（上轮 handoff 归档） |
| **pieces 显示轮（本轮，20261202）** | **规格三层（phase-05 v1.4 + phase-01 v1.58 + mission v1.66）+ features/05、13 v1.66 + qa/05、13 v1.66 + ezr-demo 同构实现与 PTY 套件** | **已交付（四条指令全落）** | demo 83P/0F + clippy 零警告 + fmt 无 diff + APS dry-check Δ+1 提示级 + PTY 29 项全过 |

### 遗留受限项（当前有效）
- **①全仓 >100 变异点存量（重测账沿袭）**：21 文件 >100，归 architect 轮模块边界裁决（rust.md §7）。
- **②CPD/CRAP 重测账沿袭**：226 组 / ACTIONABLE=122，归 cleaner/architect 轮。
- **③QA runner APS verdict 层未重建**：9 套件为产品面 runner（PTY 端到端）；本轮 qa/05 判据变化（UP-01/02/03）需 QA 轮同步 suite_ui_conns（pieces 部分未建 runner，沿 QA 轮重建口径）。
- **④本轮 demo 侧遗留**：无。demo 的 HTTP 段表为简化模型（预切分 + 租用两态），不实现 planner 动态对半切——显示面由字节覆盖映射承载，与产品语义一致（D102 纯派生）；产品端对齐规则落在 planner（D101），归 coder 轮。

### 实现定义值登记（累计覆盖为最新全量）
- D95–D100 沿袭有效（操作者否决窗口开放）；批次 1~5 与历轮登记沿袭有效。
- **本轮新增（可回退，操作者否决 = 以裁决文本 begin six-pack/specifier）**：
  - **D101** 切分对齐规则：动态切分边界必须是 min_split 倍数——半分点向下对齐（前半 ≥ min_split 即用）；不足则向上对齐一档（后半 ≥ min_split 才用）；无有效倍数 → 不切分。4096 对齐常量退役，对齐单位 = min_split 本身。不变量新增：任意可达状态每段 start 为 min_split 倍数（proptest，coder 轮落）。
  - **D102** 显示纯派生：pieces 网格 = 段快照纯读侧派生——不回写 planner、不触发任何连接/Range/探测；窗口打开与刷新前后连接数与请求计数不变。
  - **D103** 四态字节覆盖映射：固定分块（= min_split）四态：整块落盘=🟩；在传字节且下载中=🟦（优先）；有落盘字节无在传=🟨；其余=⬜。暂停后 🟦→🟨/⬜；重启续传按 sidecar 段游标恢复 🟩/🟨/⬜；四态全部可出现（操作者钦定）。FR-01-106 的「分配即算/块号 < 已完成块数」HTTP 口径随此退役（BT 臂不变）。
  - **D104** 显示口径：块大小标签 = fmt(min_split) 二进制（如 12 KiB）；x/y = 整块完成数/⌈total/分块⌉，单位「块」；HTTP 与 BT 同构呈现；demo 常量 12 KiB 镜像产品默认（D97②）；详情「分块」行 D83 动态分段口径不变（调度真相面）。

## 二、当前产出情况

### 本会话产物清单（20261202 pieces 分块显示轮）
1. **需求与规格（project/）**：
   - `mission/phase-05.md` v1.4：头部修订注（操作者四条 + Inversion 受限退化登记）；§2 FR-05-01 双职责 + 对齐规则 + 不变量新增（start 倍数）；§8 FR-05-13 v1.4 重写（分块四态 + 纯派生 + 元信息/计数）；§9 FR-05-14 min_split_kib 双职责（模板注释行同步）；§11 D101–D104 登记 + D99⑤ 替代注。
   - `mission/phase-01.md` v1.58：FR-01-106 显示单位/四态改判头部注 + 行内退役指针（「分配即算」HTTP 口径退役，BT 臂不变）。
   - `mission.md` v1.66：修订注（四条指令 + D101–D104 摘要 + 同构面与归责）。
   - `features/05-ui-pieces.feature` v1.66：头部修订注；场景 01 元信息行/块大小/对齐+纯派生行（bsize 例 12 KiB）；场景 02 四态字节覆盖口径；场景 03 整场景重写（分块口径 + 纯派生连接计数不变判据 + 暂停臂 + kill -9 重启臂）。
   - `features/13-http-turbo.feature` v1.66：修订注；场景 02 段边界倍数断言 + split 示例列（12 KiB）；场景 03 切分点倍数注。
   - `qa/05-ui-pieces-qa.md` v1.66：QA-UP-01 元信息判据（块大小 12 KiB · x/2048 块）+ 同口径断言退役；QA-UP-02 四态映射；QA-UP-03 重写（分块口径 + 纯派生 + kill -9 恢复臂）；v1.66 同步注（UP-04~07 不变）。
   - `qa/13-http-turbo-qa.md` v1.66：QA-HT-02/03 对齐判据 + v1.66 同步注。
2. **ezr-demo 实现（ezr-demo/）**：
   - `src/app/model.rs`：`HTTP_CHUNK_SIZE = 12 KiB`（pub(crate)，原 1 MiB 退役）+ `chunk_size_label` HTTP = "12 KiB"；`chunk_info()` HTTP = (整块完成数, ⌈total/分块⌉, 分块字节)；`pieces()` HTTP = 分块四态网格；新增 `http_chunk_state`（字节覆盖映射，在传窗参数化）/`http_chunk_done`（Σ 段内整块数）/`http_frontier_chunk`（首个非 Done 块）；`make_http_leases`：新开任务段表分块对齐（D101 镜像）+ 恢复态合成已提交前缀段 (0, done, done) + 认领索引前缀偏移；四态/恢复/对齐三新测试 + 既有两测试前缀段特判。
   - `src/ui/pieces.rs`：draw_pieces 重写——元信息行 HTTP = 块大小 fmt(min_split)（与 BT 同构）、计数单位「块」；HTTP 网格按可视窗口逐帧派生（纯读）；前沿定位改 `http_frontier_chunk`；BT 全量网格路径不变。
   - `src/app/demo.rs`/`src/app/sim.rs`：prefill 计数剔除合成前缀段（恢复下载量不再双计）。
   - `scripts/verify_v166.py` 新增：PTY 端到端 29 判据（详见验证证据）。
   - `README.md` 变更记录 46 + `docs/ezr-demo UI界面及交互设计规范.md` 头部 v1.66 注 + §6.5 注。
3. **notes/**：`architecture.md` 本轮节（分块派生/对齐/demo 同构要点）+ `environment.md`（TUNA 复测 + APS/bb gh-proxy 重装口径）+ INDEX 同步。

### 验证证据
（见〇节表格；数字均可从命令复现。）

### 对账口径
- bin 测试 79 → 83（+4 = 本轮新增四测试族；既有两测试改判为前缀段特判，数量不变）。
- APS dry-check：05 = 26 vs HEAD 25（+1 possible-synonym 提示级，跨场景 D103 措辞族）；13 = 37 vs HEAD 36（+1 同族）；0 高置信 finding；沿 v1.64「基线计数对比 + 刻意重复保留」口径。
- PTY 29 判据：A9 + B2 + C4 + D5 + E6 + F1（A8 转观察项——下载中视口 🟨/⬜ 属瞬态/远区，稳定态由 C2/C4/E4/E5 与单测确定性覆盖）。

### 待办与待批（未决项）
- **无未决阻塞项。** 微口径 4 项已按源裁决登记 D101–D104（可回退）并在 CHAT 答复中逐项详细说明（操作者本轮指令第 4 条要求 CHAT 详细描述，已满足；如需否决任何一项，以裁决文本 begin six-pack/specifier 即可）。
- 提醒沿袭：USTC 对压测 IP 有 abuse 限速，外网对表前必须 curl 对照复测环境基线（上轮登记）。

### 移交建议
- 产品端实现：`six-pack/coder`（planner D101 对齐 + Task/pieces D103/D104 网格 + 窗口化渲染 + proptest start 倍数不变量 + QA runner 同步面）——以本 handoff 与 phase-05 v1.4 为唯一依据。
- 亦可按链顺 cleaner → architect → QA 继续（demo 侧已自验证，产品端实现完成后 QA 终验）。
