# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/coder（20261202 pieces 在传窗口产品端实现轮：D106/D107 同构落地 + D101 对齐 + D105 默认值 + QA runner 同步）——已完成**
> 路径：specifier（pieces 显示轮 / min_split 1024 轮 / pieces 在传窗口 bug 修复轮）✓ → **coder（本轮）** ✓ → cleaner → architect → QA
> 会话：six-pack-coder-pieces-inflight-product（上游交接 = pieces 在传窗口 bug 修复轮 handoff；串行前台）
> 环境：rustup USTC 镜像装齐（stable 1.100.1 + nightly 1.102.0 minimal+rustfmt+clippy，DIST_SERVER=USTC 单路径最快 3.77 MB/s）+ rsproxy sparse + APS bb 1.13.230（ghfast.top 直链 tar.gz，落 ~/.local/bin；APS 仓 .tools/Acceptance-Pipeline-Specification）+ pyte 0.8.2（pip 阿里云）
> 受限项：①QA runner APS verdict 层未重建沿袭（9 套件为产品面 runner/PTY 端到端；qa/05 runner 本轮已按 v1.68 判据同步）；②qa/05 文档 ④ 臂注记探测形态漂移（v148「Range 416 → 已失败」注记在 MDM 裸 GET 探测下失效——runner 已按 feature 05 场景 06 ④ 现行口径同步为「任务内容为空」臂可达，文档注记修订归 specifier/QA 轮复核，非阻塞）；③MDM 参考仓 `.tools/misterdownloadmanager` 丢失沿袭——微口径裁决以 phase-05 条款与 D 登记为权威源；④verify_ezr.py S 段漂移沿袭（verify_v166/v167/v168 三脚本为现行 pieces 验证链，S 段重建归 QA 轮）

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器。需求权威 = `mission.md`（v1.68）+ `mission/phase-05.md`（v1.6：FR-05-01~14 + D95–D107，MDM 移植 + pieces 分块显示 + min_split 1024 + 在传窗口/x-y 同源）+ `mission/phase-01.md`；ezr 不做旧版本兼容沿袭。
- ezr-demo：仓库内独立子项目，pieces 在传窗口修正（v1.68）已在前轮交付（demo 90P/0F + PTY v168/v167 全过）；本轮为产品端同构落地轮，demo 零改动。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| （历轮 + MDM 移植批次 1~5 + 遗留销项轮 + 速度优化轮 + pieces 显示轮 + min_split 1024 轮 + pieces 在传窗口 bug 修复轮） | 规格三层（phase-05 v1.6 + mission v1.68 + features/05 v1.68 + qa/05 v1.68）+ ezr-demo 段快照/计数修正 | 已交付 | 上轮口径：demo 90P/0F + APS dry-check Δ0 + PTY v168 10 项/v167 24 项全过（历轮 handoff 归档） |
| **pieces 在传窗口产品端实现轮（本轮，20261202 coder）** | 产品端固定分块四态网格 + x/y 同源计数 + 在传窗口（写前沿块锚定）+ Task.block_size 快照 + planner D101 对齐 + config D105 默认 1024 + QA runner v1.68 同步 | 已交付 | 产品 bin 1216P/0F + 13 集成目标 9291P/0F + clippy 零警告 + fmt 无 diff + QA runner 05 套件 7P/0F/0S + release 构建过 |

### 遗留受限项（当前有效）
- **①全仓 >100 变异点存量（重测账沿袭）**：21 文件 >100，归 architect 轮模块边界裁决（rust.md §7）。
- **②CPD/CRAP 重测账沿袭**：226 组 / ACTIONABLE=122，归 cleaner/architect 轮。
- **③QA runner APS verdict 层未重建**：9 套件为产品面 runner（PTY 端到端）；qa/05 runner 已于本轮按 v1.68 判据同步（UP-01 元信息 1.00 MiB + x/网格 🟩 同源、UP-03 🟦 ≤ 并发 + 同源、UP-06 ④ 臂改现行空内容口径），其余套件沿袭；verdict 层重建归 QA 轮。
- **④qa/05 文档 ④ 臂注记漂移（本轮登记）**：qa/05 v1.48 注记「0 字节 → 探测 416 → 已失败 → D35 未探测臂（第 4 臂端到端不可达）」基于旧探测形态（Range: bytes=0-）；MDM 移植（phase-05 v1.3）探测改裸 GET → 0 字节 200 CL:0 → 任务立即已完成 → 第 4 臂「任务内容为空，无分块信息」端到端可达（runner 已按 feature 05 场景 06 ④ 现行口径同步）。文档注记的探测形态描述修订归 specifier/QA 轮复核（非阻塞，不影响判据执行）。
- **⑤verify_ezr.py S 段漂移（v1.66 起沿袭）**：verify_v166/v167/v168 三脚本为现行 pieces 验证链（demo 侧）；verify_ezr.py S 段重建归 QA 轮。

### 实现定义值登记（累计覆盖为最新全量）
- D95–D105 沿袭有效（操作者否决窗口开放）；批次 1~5 与历轮登记沿袭有效。
- **本轮新增（coder 实现选型登记，可回退，操作者否决 = 以裁决文本 begin six-pack/specifier）**：
  - **D106 产品面·在传窗口显示派生（写前沿块锚定）**：🟦 判据 = ∃段 reserved > cursor ∧ cursor 所在显示块 == k（下载中）——规格「每活动连接至多点亮其写前沿所在显示块」（features/05 v1.68 场景 03 无条件条款）的逐字实现；planner 真值 reserved 仍为在传**判据**承载（reserved > cursor），显示窗按前沿块锚定收敛（批窗跨块尾的在飞字节不点亮下一块）。理由：planner 在飞批窗（writer batch ≈ 256 KiB）可跨 1 MiB 显示块边界，any-overlap 字面口径下单连接可点亮 2 块 → 🟦 块数可超并发、E2E 断言必 flake；锚定口径在 demo 数据上与 any-overlap 数学等价（demo reserved ≤ 前沿块尾），仅在产品真值下分叉。数据面（planner 真值 (start,cursor,reserved) 快照、sidecar (start,cursor,end)）零变化。
  - **D104 产品面·块大小标签 fmt 选型（fmt_min_split_label）**：二进制 KiB/MiB/GiB 家族——MiB/GiB 段两位小数（`1.00 MiB`，D105② 同款）、KiB/B 段整数（`512 KiB` / `500 B`）；BT 弹窗标签沿 fmt_block_size（`256 KB` 形态）不变（D104 BT = 沿 BT piece）。
  - **Task.block_size 快照不持久化**：B 类快照（任务启动烘焙：槽位启动/重试补发两路径 make_spec 前 + App::new 恢复面 cfg 重烘焙）；registry 不入该字段（恢复面烘焙值 = 下次引擎启动将用的 cfg 值，引擎一致性内聚）。

## 二、当前产出情况

### 本会话产物清单（20261202 pieces 在传窗口产品端实现轮）
1. **ezr 产品端（project/ezr/src/）**：
   - `model/chunk/plan.rs`：PieceState 迁入（挂载自足，原位经 chunk→task re-export 保路径）；新增 `chunk_total` / `http_chunk_state`（四态字节覆盖映射 + 写前沿块锚定在传）/ `http_chunk_done`（已提交并集归并扫描逐块覆盖判定，D107）/ `fmt_min_split_label`（D105②）+ 单测 5 项。
   - `model/task.rs`：`block_size` 字段（B 类快照）；`Task::pieces()` HTTP 腿改固定分块四态（⌈size/分块⌉）；`Task::chunk_info()` HTTP 腿改 x = http_chunk_done（与网格 🟩 同源，含末块零头收口）/ y = ⌈size/分块⌉ / plen = block_size；单测重写 5 项 + 新增 6 项（🟦=认领段数≤并发 / 跨块尾不点亮下一块 / 完成态 x=y / 续传跨段零头满块计入 / x 同源多形态 / 固定分块四态全景）。
   - `model/mod.rs`：sample_task 补 block_size。
   - `model/config.rs`：`DEFAULT_MIN_SPLIT_KIB` 12 → **1024**（D105①）；模板键值行 12 → 1024（D105③，注释行/行数/键数不变）；测试同步 3 处。
   - `engine/planner/mod.rs`：D101 切分对齐——4096 对齐常量退役，切分点向下对齐 min_split 倍数（对齐后前半未认领 ≥ min_split 即用）→ 不足则向上对齐一档（后半 ≥ min_split 才用）→ 无有效倍数不切分。
   - `engine/planner/tests.rs`：不变量钉死「每段 start = min_split 倍数」（check_invariants + proptest 全链）；ALIGN 断言改 4·MB；新增上对齐臂 / 不切分臂 / 起点倍数不变量 3 测。
   - `app/engine/mod.rs`：`bake_block_size`（B 类快照烘焙单点）；`App::new` 恢复面 HTTP 任务 block_size==0 → cfg 烘焙。
   - `app/engine/tick.rs`：槽位启动与重试补发两路径接入烘焙。
   - `ui/pieces.rs`：元信息行 = `<协议> · 块大小 <fmt> · x/y 块 · 并发 <实际连接数>`（HTTP = fmt_min_split_label、BT = fmt_block_size 沿袭；计数单位「块」双协议同构，D104）；前沿定位沿 states vec 首个非 Done 块（同源）；单测同步 3 处。
   - `model/registry.rs` / `app/restore.rs` / `app/mod.rs`：Task 构造补 block_size；恢复面 pieces 断言改块口径（显式烘焙）。
   - `tests/hardening_g_v147.rs`：stub_206_trickle 桩总量 3 MB → 4 MiB（D105 默认下三段切分算术）。
   - `tests/hardening_mutation.rs`：no_range 桩 300 KB → 4 MiB + 节奏 60ms → 8ms（Range-200-toast 前提 = 切分产生 Range 请求 + deadline 内完成）。
2. **QA runner（project/qa/runners/）**：
   - `suite_ui_pieces.py`：v1.68 同步——头部基线注记；UP-01 元信息判据 `HTTP · 块大小 1.00 MiB · x/24 块 · 并发 4`（D105②）+ x/网格 🟩 同源断言（D107）；UP-03 🟦 块数 ≤ 并发 4 断言（D106 在传窗口，原 bug 形态判废）+ x 同源断言；UP-06 ④ 臂改现行口径（0 字节 → 立即已完成 → 页签计数定位 → P → `任务内容为空，无分块信息`，feature 05 场景 06 ④）。
3. **notes/**：architecture / testing / environment 本轮节 + INDEX 同步（前沿块锚定选型论证 / D105 夹具涟漪面 / ④ 臂两代探测形态漂移 / 磁盘第三层清理）。

### 验证证据
| 验证项 | 结果 | 命令（cwd = project/ezr，前台串行） |
|---|---|---|
| 产品 bin 全量单测 | **1216P / 0F**（模型 + planner + UI 面；含本轮新增/重写 21 项） | `cargo test --bin ezr` |
| 13 集成/hardening 目标 | **9291P / 0F 全绿**（hardening 248 / g_appcore 978 / g_slots 243 / g_throttle_err 588 / g_proxy 16 / g_main 2 / g_v115 974 / g_v147 962 / g_engine 974 / g_supervisor 948 / engine_backfill 1106 / ui_backfill 1137 / mutation 1115） | `cargo test --test <目标>` 逐目标 |
| clippy --all-targets | 零警告 | `cargo clippy --all-targets` |
| rustfmt | 无 diff | `cargo fmt --check` |
| QA runner 05 套件 | **7P / 0F / 0S**（UP-01~07 全过；含新增 D106/D107 断言与 ④ 臂现行口径） | `python3 qa/runners/suite_ui_pieces.py`（cwd = qa/runners） |
| release 构建 | target/release/ezr（13.2 MB）+ ezr-fixture 过 | `cargo build --release` |

### 对账口径
- bin 测试：历史账 1286P 为 MDM 移植废弃面删除前口径（v1.3 废弃 supervisor/throttle/dns 旧策略代码与其测试）；本轮实测 1216P（−70 归属 MDM 批次废弃面沿袭，历轮 handoff 归档；本轮净增 21 项 = chunk/plan 5 + task 新增 6 + planner 3 + 既有重写口径同步），以实测为准（engineering.md「计划估计与实测不符」条款）。
- planner proptest：随机 worker 写入每字节恰一次 + 起点倍数不变量全绿（check_invariants 全链增强，D101）。
- QA runner：7 用例全 P——UP-04 首轮 F 为环境性（磁盘余量 < 2.1 GB 触发 FR-05-11 预检拒绝，清理构建缓存后 P；预检行为本身 = 规格正确工作）。
- ezr-demo：零改动（demo 侧 v1.68 已在前轮交付）。

### 待办与待批（未决项）
- **无未决阻塞项。** 实现选型 3 项已登记（前沿块锚定 / fmt 选型 / block_size 不持久化，可回退）。
- **移交复核项（非阻塞）**：qa/05 文档 ④ 臂注记的探测形态描述漂移（遗留受限项④）——归 specifier/QA 轮修订。
- 提醒沿袭：USTC 对压测 IP 有 abuse 限速，外网对表前必须 curl 对照复测环境基线。

### 移交建议
- 按链顺：`six-pack/cleaner`（DRY/CRAP 重测账 + 死代码收敛）→ `six-pack/architect`（>100 变异点模块边界裁决）→ `six-pack/QA`（终验：9 套件全量 + verdict 层重建 + qa/05 文档 ④ 注记修订复核）。
- 产品端 pieces 实现轮已闭环：spec（phase-05 v1.6/feature 05 v1.68）→ demo（前轮）→ 产品（本轮）→ runner（本轮）四面对齐，QA 轮可直接终验。
