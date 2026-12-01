# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/coder（20261130 MDM 完全移植批次 5/5：测试收编与全量回归）——已完成（5 批实现全部收官）**
> 路径：**six-pack/coder（5 批实现）** ✓ → cleaner → architect → QA
> 会话：six-pack-coder-mdm-port-b5（上游交接 = 批次 4 handoff + 操作者指令沿袭：5 批计划/每批 complete 交接/不并发不后台/待办遗留 CHAT 详述/最终产物复制 download/）
> 环境：nightly 1.102.0-nightly (2be539647 2026-11-29)（与批次 4 同 commit 带，rustup 经 rsproxy 前台装齐）+ rsproxy sparse registry + MDM 参考仓（`.tools/misterdownloadmanager` @ aeeb8789a10f6374f4aebe2637b28369491276f1）在位（重建实录见 notes/environment 批次 5 节）
> 受限项：①chat 选择题面板不可用沿袭；②runner 不可执行沿袭（归 QA 轮）；③MDM 性能基准 = 操作者线下口径（唯一待办，见二待办节）

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器。需求权威 = `mission.md`（v1.65）+ `mission/phase-05.md`（v1.3：FR-05-01~14 + D95–D100，MDM 完全移植唯一依据）；ezr 不做旧版本兼容沿袭。
- ezr-demo：仓库内独立子项目；历轮零接触，本轮零接触。
- **5 批改写计划（批次 2 会话重划版）——全部完成**：
  1. **批次 1（已完成）**：planner 完整移植（FR-05-01）——`src/engine/planner/` + proptest 五不变量，20 测试。
  2. **批次 2（已完成）**：策略模块面——Limiter/HostLimits/Error 族（fault.rs）+ 关键耦合面核实（throttle.rs BT 留守）。
  3. **批次 3（已完成）**：引擎下载编排移植与切换（FR-05-02~04 核心）+ DNS 竞速重写 + 删除面全量执行。
  4. **批次 4（已完成）**：状态与配置面——sidecar D98 平铺格式 + validators / sync 保存（FR-05-09）/ sparse 5 MiB 门槛（FR-05-10）/ 磁盘预检（FR-05-11）/ config 键面（FR-05-14/D97）/ D100 复核与 allow 摘除 / UI 动态段网格（FR-05-13/D99⑤）。
  5. **批次 5（本轮，已完成）**：#[ignore] 10 项收编清零（语义改判 + 桩合规化 + 断言随新面）+ 单流暂停悬挂复验闭环（遗留项⑤）+ 全量回归 14 目标 + clippy 0 + fmt 0。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| （历轮 + 规格轮 + 批次 1/2/3） | 沿上轮账 | 已交付 | 批次 3 口径 13 目标全绿（批次 3 handoff 归档/notes） |
| 批次 4（20261130） | sidecar v2 重写（validators 入库/旧格式无台账/台账不占名）+ 磁盘预检 disk.rs + sparse 门槛 + Synced fits 门控保存（snapshot→flush→write + 强制首存）+ 事件面 segments 投影与 UI 四色动态段网格（块机器全退役）+ config 退役键拒绝启动（模板 37 键）+ throttle 常量化 + fault.rs 枚举级 allow 摘除 | 已交付（状态与配置面） | bin 1199P/0F + clippy 零警告（批次 4 口径；集成账见本轮 +1 漂移注记） |
| **批次 5（本轮，20261130）** | **①#[ignore] 10 项收编清零（rg 终审全仓 0 命中）：hardening_g_v147 ×8（worker_block_403→`worker_block_403_link_dead_no_retry_fails_fatal`=link_dead 语义/Fatal/无重试梯；single_stream_burst_cut→`progressive_range_cut_keeps_downloading_with_reset`=有进展重置面；single_stream_downgrade 并发 1→2=learn_ranges(NO) toast 新触发点；periodic_flush 判据升级为台账 downloaded ≥ sync_bytes 门槛；zero_length_206→`zero_length_file_completes_cleanly`=0 字节干净完成面；conns_match_quota/engine_conns_quota 去 ignore=坡道断言不变；sidecar_500ms→`sidecar_first_save_present_and_claims_nothing`=首存存在 + 声称纪律）+ hardening_v115 unknown_size_resume_restarts（B4-① 口径：冻结稳定窗 + 无台账 + 恢复回落）+ hardening_mutation mut_single_m015→`mut_norange_first_range_200_answer_emits_toast_then_fallback_completes`（toast 经 learn_ranges + NoRanges 收口完成）；②桩合规家族再扩容：stub_206_then_403/stub_206_trickle 补 Content-Range 且 Range-aware（覆叠 from-64 起点），新桩 stub_206_progressive_cut/stub_206_burst_trickle/stub_200_empty；③遗留项⑤复验闭环：批次 3 单流暂停悬挂在批次 4 代码 4 次复跑未复现（B4-① 摘除旧 Paused 臂 blocks 台账写 = 唯一 await 段，悬挂根因消失）** | **已交付（5 批实现收官）** | **bin 1199P/0F（273.69s）+ 13 集成/hardening 目标全绿（g_supervisor 931/g_engine 957/g_appcore 961/g_throttle_err 571/engine_backfill 1089/v115 1112/0ign/g_v147 945/0ign/ui_backfill 1120/mutation 1098/0ign/g_slots 234/g_proxy 16/g_main 2/hardening 240）+ clippy --all-targets 零警告 + fmt 无 diff + #[ignore] 全仓 0** |

### 遗留受限项（当前有效）
- **①全仓 >100 变异点存量 / CRAP 100 / CPD 222**：沿袭；归 architect/cleaner 轮（批次 5 后重测）。
- **②runner 断言同步面（归 QA 轮）**：沿上轮账全清单（封闭区间/覆叠区间/退役键探针等改判面，见 notes/testing.md 批次 3 追加）。
- **③MDM 性能基准线下口径**：批次 5 已收官，等待操作者线下对表（唯一未决）。
- **④fault.rs 变体级 #[allow(dead_code)]（附依据）**：BotCheck/LinkExpired/BadState/ChecksumMismatch 等 MDM Error 族完整移植但 ezr 无触发源（D96 不移植面）；归 architect 轮裁决。
- **⑤e2e 时限断言负载抖动家族**：沿袭。
- **已关闭**：blocks 引擎删除（批 3）、旧 planner 并存（批 3）、throttle 字段裁决（批 4⑦）、gen 族C（批 3 + 批 4 重生成）、qa/09:70 字面残留（批 4 伪象终审关闭）、**#[ignore] 10 项收编（本轮清零）**、**单流暂停-恢复悬挂待查（本轮复验闭环——未复现，B4-① 口径下链路无悬挂点，4×复跑绿）**。

### 实现定义值登记（累计覆盖为最新全量）
- D95–D100 沿袭有效（操作者否决窗口开放）；批次 1~4 登记沿袭有效（B3-①~⑧、B4-①~⑨ 见对应批次 handoff 归档与 notes/architecture.md）。
- **批次 5 无新增实现定义值**：本轮全部为测试收编改判（断言随已登记语义面重排），产品源码零改动（git 终审：仅 tests/ 三文件改动）。

## 二、当前产出情况

### 本会话产物清单（20261130 批次 5/5）
1. `project/ezr/tests/hardening_g_v147.rs`：8 项收编（4 项测试改名 + 断言改判、2 项直接去 ignore、periodic_flush 判据升级、zero_length 场景改判）+ 4 个新/改合规桩（Range-aware + Content-Range）+ sidecar_downloaded_bytes 判读助手。
2. `project/ezr/tests/hardening_v115.rs`：unknown_size_resume_restarts B4-① 口径改写（去 ignore）。
3. `project/ezr/tests/hardening_mutation.rs`：mut_single_m015 → mut_norange_first_range_200_answer_emits_toast_then_fallback_completes（去 ignore，断言面迁移）。
4. `project/notes/testing.md`：批次 5 节六条（悬挂复验法/收编语义映射/桩合规扩容/make_single 空段语义/集成账基线漂移判例/终审绿账）。
5. `project/notes/environment.md`：批次 5 节五条（镜像双探针判选/rustup 同 commit 带/MDM 仓复位/磁盘账）。
6. `project/notes/INDEX.md`：批次 5 追加索引两行。
7. 产品源码（src/）零改动——批次 5 全部为测试收编与回归，引擎语义面沿批次 1~4 交付态。

### 验证证据
| 验证项 | 结果 | 命令（cwd = project/ezr，前台串行，CARGO_INCREMENTAL=0/DEBUG=0） |
|---|---|---|
| bin 单测全量 | 1199P / 0F（273.69s） | `cargo test --bin ezr` |
| hardening_g_supervisor | 931P/0F（208.74s） | `cargo test --test hardening_g_supervisor` |
| hardening_g_engine | 957P/0F（231.61s） | `cargo test --test hardening_g_engine` |
| hardening_g_appcore | 961P/0F（213.89s） | `cargo test --test hardening_g_appcore` |
| hardening_g_throttle_err | 571P/0F（108.05s） | `cargo test --test hardening_g_throttle_err` |
| hardening_engine_backfill | 1089P/0F（223.65s） | `cargo test --test hardening_engine_backfill` |
| hardening_v115 | 1112P/0F/0ign（242.22s） | `cargo test --test hardening_v115` |
| hardening_g_v147 | 945P/0F/0ign（233.41s，fmt 修正后复跑确认） | `cargo test --test hardening_g_v147` |
| hardening_ui_backfill | 1120P/0F（225.33s，含 gen fixture 对比） | `cargo test --test hardening_ui_backfill` |
| hardening_mutation | 1098P/0F/0ign（224.94s） | `cargo test --test hardening_mutation` |
| hardening_g_slots | 234P/0F | `cargo test --test hardening_g_slots` |
| hardening_g_proxy | 16P/0F | `cargo test --test hardening_g_proxy` |
| hardening_g_main | 2P/0F | `cargo test --test hardening_g_main` |
| hardening | 240P/0F | `cargo test --test hardening` |
| clippy | 全仓（--all-targets）零警告 exit 0 | `cargo clippy --all-targets` |
| rustfmt | 无 diff（fmt 修正 v147 两处换行后复跑确认） | `cargo fmt --check` |
| #[ignore] 终审 | 全仓 0 命中 | `rg "#\[ignore" tests/ src/` |
| 悬挂复验 | unknown_size_resume_restarts 单测 4 次连绿（2.6s 级） | `cargo test --test hardening_v115 unknown_size_resume_restarts -- --nocapture` ×4 |

### 对账口径
- **集成账 +1/目标（9 个含全引擎接线的目标）** = 批次 4 收尾提交 `flush_step_scales_with_the_file`（落 download.rs #[cfg(test)]，被 9 个目标编译）的迟到入账——批次 4 集成账（930/956/960/570/1088/1110+1ign/936+8ign/1119/1096+1ign）早于该收尾提交，本轮实跑（931/957/961/571/1089/1112/945/1120/1098）为当前树真值；g_slots/g_proxy/g_main/hardening 与 bin 零漂移（不编译该模块测试面）。
- **v147 总数 944→945**：收编改名 4 项 + 去 ignore 8 项，总数 +1 与上述 flush_step 迟到入账同源；本批无新增/删除测试（10 项收编均为改名/断言改判/去 ignore）。
- **行为面**：产品源码零改动，引擎/状态/配置语义沿批次 1~4 交付态；测试面 = 旧守卫对象（single.rs !multi_ok toast 臂、D93 4xx 原地重试、500ms 无 sidecar 负断言）退役后的新语义对位（link_dead/有进展重置/learn_ranges toast/sync_bytes 门槛/首存声称纪律/坡道）。

### 待办与待批（未决项）
- **操作者线下（唯一待办）**：EZR/MDM 同机性能对表基准（同 fixture 服务器、同文件、默认配置：「URL 确认 → 首字节落盘」时延与峰值速率）——本沙箱无 MDM 运行环境，登记为操作者线下验收口径（phase-05 §10.3，非自动化 QA 面）。
- **操作者否决窗口**：D95–D100 沿袭开放；B4-①~⑨ 沿袭可回退；本批无新登记。
- 无其他遗留：#[ignore] 已清零、悬挂已复验闭环、无阻塞项、无待批项。

### 移交建议
- 下一步 `bin/swarm begin six-pack/cleaner`（5 批实现收官后的清理轮）——上下文从零开始；handoff 产物总账 + notes/testing.md 批次 5 节（收编语义映射）是入口；cleaner 关注面沿上轮：jscpd 68 clones 逐个裁决口径沿袭 + 本轮新增桩族（Range-aware 模式在 4 桩重复，可评估提取共享 helper——以 DRY 实测数据为准）。
- cleaner 后 architect 轮：fault.rs 变体级 allow 裁决（遗留项④）+ sidecar v2/disk.rs/sparse.rs 新模块结构评审（沿批次 4 建议）+ 全仓变异点/CRAP/CPD 重测。
- QA 轮：runner 断言同步面（遗留项②）+ 性能基准操作者线下口径的对表结果登记。
- 本轮验证基线（14 目标全绿明细）已登记 notes/testing.md 批次 5 节，下游角色复跑时以本账为对照基线。

By coder (batch 5/5, 5 批实现全部收官).
