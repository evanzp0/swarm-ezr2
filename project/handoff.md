# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/coder（20261201 速度优化轮：外网死寂缺陷修复 + http1_only 显式对齐 + tuna 同带对表）——已完成**
> 路径：**six-pack/coder（速度优化轮）** ✓ → cleaner → architect → QA
> 会话：six-pack-coder-speed-opt（上游交接 = 遗留销项轮 handoff + 操作者指令：ezr HTTP 峰值 4.5MiB/s 低于 MDM 7MiB/s，追平参考实现；串行前台；产物复制 download/）
> 环境：nightly 1.102.0-nightly (2be539647 2026-11-29，与批次 4/5 同 commit 带，rustup 经 USTC 前台装齐) + rsproxy sparse + MDM 参考仓（`.tools/misterdownloadmanager` @ aeeb8789a10f6374f4aebe2637b28369491276f1，ghfast.top fetch-by-SHA 重建）+ PMD 7.29.0（`.tools/pmd-bin-7.29.0`，ghfast.top 下载）+ pyte/wcwidth/libtorrent 2.1.3（pip3）+ cargo-mutants 27.1.0 + llvm-tools（stable 通道，lcov export）
> 受限项：①QA runner APS verdict 层未重建（.work 清空，沿 QA 轮重建口径，四件套接口清单在 notes/testing）；②MDM GUI 无法在沙箱运行——性能基准以 MDM 引擎 headless 驱动实测（见三、遗留③ 已闭环）；③chat 选择题面板不可用沿袭

## 〇、本轮（20261201 速度优化轮）完成情况

### 操作者指令与结论
- 指令：swarm-20261201-095001-six-pack-coder.tar.gz 版本 HTTP 下载同一文件峰值 4.5MiB/s，MDM 达 7MiB/s，追平。
- **根因（外网实锤复现）**：真实网络断连/限流风暴下（取证代理实拍 USTC 429 + 单连接 ~10.6MB/31-35s 强制断开），worker 反复失败退出；**全部退出后 supervisor 兜底重连的自增 id 超过并发配额 → worker `id > quota` 自检立即自毁 → 无限 spawn-exit 空转**——任务无连接无进展死寂（/proc/net/tcp 观测 established 8→0 后 opened_cum 完全停止 58s+）。UI 峰值 4.5MiB/s = 连接塌缩期的显示口径。loopback fixture 无断连风暴 → QA/集成全绿假阴性。
- **修复**：supervise 身份回收复用（JoinSet 返回值携带 WorkerId → 退出入 free 集 → 兜底/cap 扩容 spawn 经 take_id 纯函数：优先复用 ≤ 配额的已退出身份 → 新额度 → None 时等配额热调）。修复后外网 opened 持续增长（死寂解除）。
- **附带**：base_client_builder 显式 `.http1_only()`（MDM download.rs 对齐；当前 reqwest 无 http2 feature 行为本等价，显式化防未来 feature 漂移静默退化到 h2 多路复用——行为级 ALPN 双形态测试锁定，内嵌自签 DER 证书 src/engine/certs/）。
- **对表（tuna 无限速基线，同 URL 85MB 三轮）**：**ezr 修复版 2.21/3.01/2.51s（28-38MB/s）vs MDM headless 2.12/2.27/2.11s（37-40MB/s）= 同带**（R1 达 96%，ezr PTY 驱动含 TUI+观察开销）。USTC 对压测 IP 有 abuse 限速（curl 单连接 8.6→2.0MB/s 劣化实录）——外网对表前必须 curl 对照复测环境基线。

### 验证证据
| 验证项 | 结果 | 命令（cwd = project/ezr，前台串行，CARGO_INCREMENTAL=0/DEBUG=0） |
|---|---|---|
| bin 单测全量 | **1204P / 0F**（271s，+4 = take_id 单测 + 不挂死集成 + ALPN 双测试） | `cargo test --bin ezr` |
| 13 集成/hardening 目标 | 全绿（g_supervisor 936 / g_engine 962 / g_appcore 966 / g_throttle_err 576 / engine_backfill 1094 / v115 1117 / ui_backfill 1125 / mutation 1103 / g_v147 950 / g_slots 234 / g_proxy 16 / g_main 2 / hardening 240；每目标 +4 = 影子模块传导） | `cargo test --test <目标>` |
| clippy --all-targets | 零警告 | `cargo clippy --all-targets` |
| rustfmt | 无 diff | `cargo fmt --check` |
| QA runner 9 套件 | **128P / 0F**（CT 5 + RB 9 + RS 15 + IC 12 + TD 25 分段 + UC 18 + DE 16 + PC 14 + RC 14） | `python3 suite_*.py`（TD 用 QA_ONLY 分三段：600s 窗口不够整跑） |
| 外网基准 | ezr 修复版 vs MDM headless 同带（tuna 85MB 三轮 28-38 vs 37-40MB/s） | .work/tmp/bench2/（会话级） |

### 本轮新增测试清单（bin +4）
1. `engine::supervisor::tests::take_id_reuses_exited_ids_within_quota`（纯函数三臂：free 复用/新额度/None）
2. `engine::supervisor::tests::exhausted_workers_terminate_without_hang`（间歇 429 风暴任务必须终结不挂死；mock 新增 `429seq=a-b` 与 `dropfirst=N` 参数）
3. `engine::http_version_tests::https_client_rejects_h2_only_server`（ALPN 行为：h2-only 服务器 TLS 层必拒）
4. `engine::http_version_tests::https_client_keeps_http1_with_h1_server`（h1-only 服务器协商/请求行/200 完好）

### 对账口径
- bin 1200→1204、每集成目标 +4 = 影子模块传导公式（mod.rs tests include 传导，与遗留销项轮 +1 同机制放大）。
- TD 套件实际注册 25 用例（TD-04/16 编号跳空、TD-14 退役——规程注释在案），分段跑合计 6+6+13=25P。

### 待办与待批（未决项）
- 无新增遗留。MDM 未移植项登记更新：http1_only 从潜在漏项销项（显式对齐 + 行为测试锁定）；TCP 竞速/BDP 沿登记；每 worker Writer 已在批次落地（登记沿袭）。
- 外网基线提醒（给后续轮）：USTC 对压测 IP 有 abuse 限速，任何外网对表前必须 curl 对照复测环境基线。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器。需求权威 = `mission.md`（v1.65）+ `mission/phase-05.md`（v1.3：FR-05-01~14 + D95–D100，MDM 完全移植唯一依据）；ezr 不做旧版本兼容沿袭。
- ezr-demo：仓库内独立子项目；历轮零接触，本轮零接触。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| （历轮 + 规格轮 + 批次 1~5） | 沿上轮账 | 已交付 | 批次 5 口径 14 目标全绿（批次 5 handoff 归档/notes） |
| **遗留销项轮（本轮，20261201）** | **①遗留② 销项：9 套件 runner 断言同步（CT/TD/UC/RB/RS/IC/DE/PC/RC 全部实跑绿）+ 产品两缺陷修复；②遗留④ 裁决：fault.rs MDM Error 族完整保留（逐变体触发源归属注释）；③遗留⑤ 闭环：登记载体随 blocks 引擎退役 + 两处断点观察竞态确定化；④遗留③ 闭环：MDM 引擎 headless 基准实测（EZR/MDM 同带）；⑤遗留① 重测：变异点/CRAP/CPD 全量重测落账** | **已交付（操作者指令的遗留/待办全清）** | **bin 1200P/0F + 13 集成/hardening 目标全绿（g_supervisor 932/g_engine 958/g_appcore 962/g_throttle_err 572/engine_backfill 1090/v115 1113/ui_backfill 1121/mutation 1099/g_v147 946/g_slots 234/g_proxy 16/g_main 2/hardening 240）+ clippy --all-targets 零警告 + fmt 无 diff + #[ignore] 全仓 0 + QA runner 9 套件 128 用例全 P** |

### 遗留受限项（当前有效）
- **①全仓 >100 变异点存量（重测账）**：全仓 6929 变异点（cargo-mutants 27.1 --list），21 文件 >100：supervisor/download.rs 551 / textfield 226 / scrollbar 223 / mouse 223 / pieceio 209 / multiline 204 / peer_id 181 / bt_dialog(ui) 179 / config 170 / tracker 159 / routing 145 / ezr-proxy 127 / conn 125 / planner 122 / ui/text 122 / bt_dialog(app) 119 / bencode 118 / task 116 / bt_tree 111 / dialogs 101。归 architect 轮模块边界裁决（rust.md §7：--file 分块兑现，不强拆）。
- **②CPD 重测账**：226 组（PMD 7.29 min-tokens 70，vs 沿袭 222：+4 = MDM 移植轮 bt/engine/mod.rs 测试夹具族与 supervisor 测试新增）；CRAP 重测账：ACTIONABLE_COUNT=122（bin 套件口径 ezr-src；锚 mouse.rs:178=77.09 恒等；property_tests ×9 cov=0 为既定排除形态非缺口；trackpool.rs:413=186.96 沿登记；新增面 = MDM 移植引擎函数未覆盖臂）。归 cleaner/architect 轮。
- **③QA runner APS verdict 层未重建**：本轮 9 套件为产品面 runner（PTY 端到端）；APS mutator verdict 层（runtime/generator/adapter/drive 四件套）沿 .work 清空未重建，重建接口契约清单在 notes/testing.md。
- **已关闭**：**遗留② runner 断言同步面（本轮销项）**、**遗留④ fault.rs 裁决（本轮关闭：保留+逐变体依据）**、**遗留⑤ e2e deadline 抖动家族（本轮关闭：载体退役+确定性加固）**、**遗留③ MDM 性能基准（本轮闭环：headless 实测落账）**、**遗留① 重测承诺（本轮兑现：三项全量重测落账）**。

### 实现定义值登记（累计覆盖为最新全量）
- D95–D100 沿袭有效（操作者否决窗口开放）；批次 1~5 登记沿袭有效。
- **本轮新增（可回退，操作者否决 = 以裁决文本 begin six-pack/specifier）**：
  - **R-①**：引用消失直连热切实现口径——命名代理引用消失（删除/改名）时 Downloading 的 HTTP 任务走「优雅暂停（sidecar 收尾落盘）→ PausedDone 即自动重排（redial_resume 登记）→ tick 槽位派发新 download（直连端点）」，直连请求亚秒级在案、任务级不中断不失败；BT 任务走既有 ReconfigureBt。依据：12-reload-config-06/14 THEN「fixture 直连来源记录出现该任务的新连接，不中断不失败」（MDM 引擎长连接无块界重拨，端点内热切不可观察——规格 06 的观察面由重排承载）。
  - **R-②**：恢复路径 Range 证据逐响应重学习——resume 路径 Hub 初始 advertised=false / ranges=UNKNOWN（原钉死 true/YES），norange 服务器上恢复段请求 200 → NO → NoRanges → NoRanges 收口臂（seg_to_flow allow_fallback 对恢复路径同 true）单流完成/重启。依据：§3 三态学习（AtomicU8 语义 = MDM）+ FR-05-12 NoRanges 收口 + MDM #136「无通告服务器 200 立即告知而非一轮重试」；v1.63 旧口径（RangesUnavailable 梯耗尽保留断点）随 D87②/D93 v1.3 退役，测试 resume_entry 同步改判。
  - **R-③**：暂停落台账恢复批次 5 无条件语义 + NoRanges 回退臂清除分段期种子台账（norange 多连接回退单流时）；单流收口后 finalize 删台账（既有）。

## 二、当前产出情况

### 本会话产物清单（20261201 遗留销项轮）
1. **产品修复（src/）**：
   - `engine/supervisor/download.rs`：①NoRanges 回退臂清除分段期种子台账（norange 多连接回退单流不再残留）；②恢复路径 allow_fallback=true + Hub 初始 advertised=false/ranges=UNKNOWN（R-②，DE-03 无限 churn 根治）；③类注释：遗留④裁决（MDM Error 族保留依据）。
   - `engine/fault.rs`：MDM Error 族裁决注释（逐变体触发源归属，遗留④关闭）。
   - `app/reload.rs` + `app/engine/evt.rs` + `app/mod.rs`：引用消失直连热切（R-①，redial_resume 登记 + PausedDone 自动重排）。
2. **QA runner 同步（qa/runners/）**：suite_config_template（v1.66 解析锚 195 行/37 键/退役键不在模板/动态分段观察）、suite_retry_backoff（RB-02 引擎级重试链日志证据 + RB-10 fixture 下线编排）、suite_resume_sidecar（RS-01/03/04/06/13/14/15 同步 + 单连接钉时序）、suite_integrity_check（IC-09/11/12 计数快照 + 封闭区间/覆叠）、suite_tui_display（TD-03/12/15/17/20/25/28）、suite_ui_conns（四列解析器 + UC-03/08/09）、suite_download_engine（DE-03/04/05/06/07/09/10/11/14/15/16）、suite_persistence_config（PC-03/04 探针矩阵/05/06/12/13/14）、suite_reload_config（RC-01/03/04/05/07/08 + RC-06/14 基线/加窗）。
3. **QA 规程同步（qa/*.md）**：7 份 v1.66 同步注记（resume/integrity/download-engine/persistence/reload/ui-conns/tui-display）+ config-template v1.66 注 + retry-backoff RB-02/RB-10 行改判。
4. **规格同步（features/）**：01-config-template 钦定原文 v1.66 版（195 行，与产品模板逐字节一致；v1.65 内嵌原文混入 3 行退役注记移出 + 漂移修复 + 「165 行」估计值改实测）。
5. **notes/ 三文件 + INDEX**：testing/environment/architecture 批次追加（详见各文件本轮节）+ INDEX 同步。
6. **基准工程**：`.work/tmp/bench/`（会话级，不入归档）：MDM 引擎 headless 驱动 + ezr PTY 驱动，同 fixture 同文件同口径三轮对测。

### 验证证据
| 验证项 | 结果 | 命令（cwd = project/ezr，前台串行，CARGO_INCREMENTAL=0/DEBUG=0） |
|---|---|---|
| bin 单测全量 | 1200P / 0F（265s） | `cargo test --bin ezr` |
| hardening_g_supervisor | 932P/0F | `cargo test --test hardening_g_supervisor` |
| hardening_g_engine | 958P/0F | `cargo test --test hardening_g_engine` |
| hardening_g_appcore | 962P/0F | `cargo test --test hardening_g_appcore` |
| hardening_g_throttle_err | 572P/0F | `cargo test --test hardening_g_throttle_err` |
| hardening_engine_backfill | 1090P/0F | `cargo test --test hardening_engine_backfill` |
| hardening_v115 | 1113P/0F | `cargo test --test hardening_v115` |
| hardening_ui_backfill | 1121P/0F | `cargo test --test hardening_ui_backfill` |
| hardening_mutation | 1099P/0F | `cargo test --test hardening_mutation` |
| hardening_g_v147 | 946P/0F | `cargo test --test hardening_g_v147` |
| hardening_g_slots | 234P/0F | `cargo test --test hardening_g_slots` |
| hardening_g_proxy | 16P/0F | `cargo test --test hardening_g_proxy` |
| hardening_g_main | 2P/0F | `cargo test --test hardening_g_main` |
| hardening | 240P/0F | `cargo test --test hardening` |
| clippy | --all-targets 零警告 exit 0 | `cargo clippy --all-targets` |
| rustfmt | 无 diff | `cargo fmt --check` |
| #[ignore] 终审 | 全仓 0 命中 | `rg "#\[ignore" tests/ src/` |
| QA runner（9 套件 128 用例） | 全 P | `python3 suite_*.py`（逐套件实跑，见各套件尾部汇总） |
| 变异点重测 | 全仓 6929 点 / 21 文件 >100 | `cargo mutants --list`（cargo-mutants 27.1） |
| CPD 重测 | 226 组（min-tokens 70） | `pmd cpd --dir src --language rust --minimum-tokens 70`（PMD 7.29） |
| CRAP 重测 | ACTIONABLE_COUNT=122；锚 mouse.rs:178=77.09 恒等 | llvm-cov export --format=lcov + `crap_calc.py`（bin 套件口径 ezr-src） |
| MDM 性能基准 | 见三、遗留③ | headless 对测（256MB/同 fixture/默认配置/三轮） |

### 对账口径
- **集成账 +1 现象**：v115 1112 → 1113、g_supervisor 931 → 932（+1 各）= 本轮新增测试（norange_resume_takes_fresh_path_and_completes 进 g_supervisor 集；bin 1199 → 1200 = norange 测试 +1）；ui_backfill 1120 → 1121 = orphan 测试 +1（影子模块传导，9 目标各 +1 的既有传导公式）。
- **v115 2 失败 → 修复**：failed_reports_completed_blocks（403 恢复实际 Completed）与 tampered_tiling（sidecar NotFound）= 本轮暂停台账门控误伤（单连接场景无 Range 证据证明机会）——回退门控恢复批次 5 无条件落台账语义 + resume 侧逐响应学习（R-②）+ NoRanges 收口臂覆盖恢复路径后双绿；两测试为 D98/403 语义面既有断言，行为面零改判。
- **g_supervisor 1 失败 → 加固**：sidecar_resume_continues（与 ui_backfill orphan 同族）= 16KB 断点续传在全速 loopback 微秒级完成、100ms 进度 tick 竞速（select 就绪臂竞速）——slow 桩 + 10ms tick 确定化（三连跑绿），断言本体未弱化。
- **QA runner 对账**：9 套件 = CT 5 + RB 9 + RS 15 + IC 12 + TD 25 + UC 18 + DE 16 + PC 14 + RC 14 = 128 用例全 P。

### 待办与待批（未决项）
- **操作者否决窗口**：D95–D100 沿袭开放 + 本轮 R-①/R-②/R-③ 可回退（裁决文本见一、登记）。
- **architect/cleaner 轮既定面**：>100 变异点文件模块边界裁决（21 文件清单）、CPD 226 组逐组裁决、CRAP 122 项处置（沿 rust.md §7/mutation-hardening 口径）。
- **无其他遗留**：#[ignore] 清零维持、无阻塞项、无待批项、**操作者指令的「之前 coder 的遗留和待办」全部处置完毕**（②⑤④③① 五项 + 批次 5 待办三项均闭环，详见三）。

### 移交建议
- 下一步 `bin/swarm begin six-pack/cleaner`：CPD 226 组逐组裁决（本轮重测账：bt/engine/mod.rs 测试夹具族 362 起点 + supervisor 测试族为增量主源）+ CRAP 122 项处置；入口 = handoff 一、重测账 + notes/testing.md 本轮节。
- 后续 architect 轮：21 个 >100 变异点文件的模块边界裁决（supervisor/download.rs 551 为 MDM 移植主体，拆分收益在 hardender 兑现）+ R-①/R-②/R-③ 结构评审。
- QA 轮：APS verdict 层四件套重建（接口契约清单 notes/testing.md）+ 13-http-turbo runner 可执行化缺口（13 号 feature 无对应 suite 文件，规程判据由单测/其他套件承载的 ≡ 注记核对）。

## 三、遗留项销项总账（操作者指令逐项闭环）

| 遗留项 | 处置 | 证据 |
|---|---|---|
| **② runner 断言同步面** | **销项**：9 套件 128 用例同步修复并全量实跑绿；过程中发现并修复产品缺陷 2 个（①norange 单流暂停台账残留 → 恢复 200 循环永不完成——resume 侧逐响应学习 + NoRanges 收口臂覆盖恢复路径；②引用消失直连热切不可观察 → 优雅暂停收尾即自动重排，直连请求亚秒级在案） | 各套件 `== P=N F=0 ==` 汇总（CT5/RB9/RS15/IC12/TD25/UC18/DE16/PC14/RC14） |
| **⑤ e2e 时限断言负载抖动家族** | **关闭**：登记载体 dynamic_vacated_blocks 随 blocks 引擎退役（D95/D92，grep 终审 0 命中）；现行集成套件无 deadline 类完成断言（grep 终审：v115 三处为确定性状态机轮询非负载敏感面）；本轮另将两处断点观察竞速（sidecar_resume_continues/orphan_sidecar_match）确定化（slow 桩 + 10ms tick，断言本体未弱化）；全量 14 目标实跑绿 = 抖动复验闭环 | grep 终审 + 三连跑绿 + 14 目标全绿 |
| **④ fault.rs 变体级 #[allow(dead_code)]** | **关闭**：对照 MDM download.rs Error 枚举逐变体核证——BotCheck/LinkExpired/BadState/ChecksumMismatch 为 MDM Error 族组成部分（Display 串逐字对位），ezr 零触发源归属 D96 不移植面（BotCheck=浏览器化/sites、LinkExpired=链接刷新流、BadState=MDM 续传状态机（ezr 由 consistency::check 承载）、ChecksumMismatch=引擎摘要发布校验（ezr 在应用层）；NoSpace/DiskFull/TooBigForDrive/DriveGone/DestinationUnavailable 在 disk 预检消费）。裁决 = 完整保留（D95「完全移植」分类面 + to_failure 全变体映射），逐变体依据写入 fault.rs 类注释；enum 级 allow 保留 | MDM 源码对照 + fault.rs 注释 + clippy/fmt 绿 |
| **③ MDM 性能基准（唯一待办）** | **闭环**：沙箱无 MDM GUI 运行环境——以 MDM 引擎（crates/engine）headless 驱动实测：同 fixture（ezr-fixture）、同文件（256MB）、默认配置（双方 8 连接/min_split 12KiB）、三轮对测。**EZR**：首请求 99/102/99ms、峰值（range 窗口）1.27/1.19/1.32 GB/s、256MB 总时长 316/338/316ms；**MDM**：首字节落盘 58/59/58ms、峰值（snapshot）1.09/0.98/1.21 GB/s、总时长 520/518/367ms。**结论 = 同带**（ezr 总时长略优 15-35%；首请求口径差 = ezr 含进程+TUI 启动而 MDM 为进程内调用；峰值口径差 = range 送达字节 vs 磁盘提交字节）。phase-05 §10.3 的「操作者线下对表」以本实测为基线登记，操作者如需 GUI 级对表可线下复测 | 三轮 JSON 落 /tmp（会话级）+ 本表 |
| **① 变异点/CRAP/CPD 批次 5 后重测** | **兑现**：三项全量重测落账（工具：cargo-mutants 27.1 --list / PMD 7.29 cpd min-tokens 70 / llvm-cov export lcov + crap_calc.py bin 套件口径）——数字见一、遗留受限项①②；处置面（>100 文件拆分/克隆组裁决/CRAP 项处置）沿既定归属归 architect/cleaner 轮 | 一、重测账 + 本轮 notes |

By coder (遗留销项轮，操作者指令遗留/待办全清).
