# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/cleaner（20261211 遗留清理轮）——D108 实现清理收敛完成，待架构评审**
> 路径：specifier（20261210 遗留清理轮）✓ → coder（20261210 遗留清理实现轮）✓ → **cleaner（本轮）✓** → architect →（hardender 可选，按需显式 begin）→ QA → Done
> 会话：cleaner-20261211-leftover-cleanup（上游交接 = handoff.md 历史总账；操作者 chat 指令：执行 six-pack/cleaner 清理本角色可处理的遗留和待办，自主决策不应有待办遗留，串行前台；完成后 bin/swarm complete）
> 环境：**RUSTUP_TOOLCHAIN=nightly-2026-12-07**（rustc 1.102.0-nightly d25cb0721，rsproxy 装机，与上游精确对齐）；cargo-llvm-cov 0.9.4 / cargo-mutants 27.1.0（rsproxy sparse 源 cargo install）；PMD 7.30.0（ghfast.top 镜像，`.tools/pmd`）；RAG 索引 `.work/rag` 本会话重建（250 文件/2426 分块）；APS 与 QA 依赖未重建（cleaner 按 SKILL 忽略 QA 套件，本轮未运行）。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 MDM 移植 + BT 引擎 + TUI）。需求权威 = `mission.md`（v1.73）+ `mission/phase-01.md` + `mission/phase-02.md` + `mission/phase-05.md`；**ezr 不做旧版本兼容（操作者钦定沿袭）**。
- 前轮链条：specifier（20261210 遗留清理轮，规格就绪）→ coder（20261210 遗留清理实现轮，D108/D114/D118 实现就绪）→ 本轮 cleaner 清理收敛。更早链条（20261210 终验收口）：specifier → coder → cleaner → architect → hardender → QA 全绿（bin 1527P/0F + g_live 1093P/0F 基线）。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| （历轮至 QA 终验） | 规格三层 + 产品端全量实现 + 对话框滚动条状态机 + Cookies 盒 + MDM 引擎移植 + 16 加固测试 + demo 同构 | 已交付（历轮 handoff 归档） | QA 终验：bin 1527P/0F + g_live 1093P/0F + 22 套件全 P + CRAP/DRY 恒等 + swarm_e2e PASS |
| specifier（20261210 遗留清理轮） | 三项规格裁决（D108/D109/D118）+ mission/phase/features/qa 四层同步 | 已交付 | APS parser+dry-check 5 文件 0 findings；产品零改动 |
| coder（20261210 遗留清理实现轮） | ①D108 引擎实现（run_single 值比较门 + single_reissue §3 分类 + single_stream skip 参数 + NoRanges 回退臂 reroute_guard_hot 分频器进度保持）②D114 落库归一纠偏（normalize_cookies add/modify 两路 + ezr-demo 同构 + 旧单测翻转）③fixture 注入层三源归一（FileMode + marker 运行期切换 + closed 事件独立文件 + chunked-8m/norange-8m 文件族）④runner 可执行化（QA-HT-12/13b 重写 + QA-HT-21 新增 + QA-01-22/23 新增）⑤小修面（crap_calc.py 路径随脚本定位）⑥单测 +5（4 D108 + 1 cookies 探针） | 已交付，实现就绪待 cleaner | bin **1532P/0F** + g_live **1098P/0F** + 双端 clippy 0 + fmt 0 + fixture 46 单测全绿 + QA 电池 22 套件零产品回归 |
| **cleaner（本轮，20261211 遗留清理轮）** | ①flow.rs 清理（run_single 死参数 `_total` 删除 + 尾部 match 抽 single_flow + 重发 Err 抽 reissue_end + 应答分类抽 reissue_rejection/status_fault + 进度事件单源 single_progress_evt）②测试补齐（Cancel 命令臂 + 重发拒绝面四臂 + retry_after HTTP-date 纯函数）③测试夹具单源（single_source + HitLog 别名 + stub_serve 复用）④度量复核（CRAP/DRY/变异点）⑤notes 经验沉淀 | 已交付 | bin **1535P/0F** + g_live **1101P/0F** + fixture 46P + g_main 2P + g_proxy 1P + clippy 0 + fmt 0 + CRAP ACTIONABLE 104 + CPD 261 恒等 |

### 遗留受限项（当前有效）
- **登记 S 收窄为 2 处 + 环境受限 2 处（均带证据，非欠账）**：AL-07 黑名单三面过滤（fixture 无法在 192.0.2.x TEST-NET 发起真实连接）；⑰ HT-10 稀疏预分配 du 判据（本沙箱文件系统不支持稀疏 du≈名义）；AL-01/02 BT 恶意 peer 观察窗（本沙箱 BT swarm 时序不可达判据窗——libtorrent 2.1.3 同版、HEAD worktree 对照同形 F，非回归；判据本身由 D67 契约单测承载）；QA-01-01 偶发时序 flake（头部并发 4 wait_for 15s 在负载下偶超——三连协议：单跑双 P + 全量三跑 P，改动无接触面）。
- **沿袭登记（非待办、非规格类）**：ezr-proxy handle_socks5 写误臂 4 行（cov 地板 0.962——本轮复核维持登记，cleaner 域无可确定性强制手段，见 notes/testing.md bug27 条）；demo 955 存活（hardender 范围裁决）；CRAP 103 登记口径（本轮实测 104，差 +1 属沙箱测量熵 ±1 注记，非新增可修点）；QA-AB-07 磁力链（D53 phase-03 计划内缓办）；QA-BE 族 7 项 S（沿袭登记）。
- **runner 面遗留全部销项**：suite_http_turbo 23 用例全可执行（HT-12/13b 恢复重填 + HT-21 新增，skip 退役注记拆除）；suite_add_task 24 用例全可执行（QA-01-22/23 新增）。
- 本轮无 blocked 事项。

### 实现定义值登记（累计覆盖为最新全量）
- **D83–D119 沿袭全部有效**（退役态逐条见 phase-05 §11/phase-01 D 表原文）；cleaner 不改 mission、本轮无新增实现定义值。

## 二、当前产出情况

### 本会话产物清单
1. **project/ezr/src/engine/supervisor/download/flow.rs**：run_single 死参数 `_total: Option<u64>` 删除（3 调用点同步）；尾部 `match end` 抽 `single_flow(&Hub, SingleEnd, Option<bool>) -> Flow`；重发 Err 的 stopped/failed 判定抽 `reissue_end`；重发应答分类抽 `reissue_rejection`（网页/文件变更）+ `status_fault`（429|503 Throttled/其余 Status）；进度事件抽 `single_progress_evt` 供 seg_to_flow 热回退与 single_reissue 共用。行为保持不变（无新行为、无错误处理策略变化）。
2. **project/ezr/src/engine/supervisor/download.rs**：新增 `retry_after_of_parses_http_date` 纯函数测试（HTTP-date 解析臂，`httpdate::fmt_http_date` 构造未来时刻）。
3. **project/ezr/src/engine/supervisor/mod.rs**：新增 `single_stream_cancel_command_is_cancelled`（单流 Cancel → Evt::Cancelled）与 `single_stream_reissue_rejections_fail_task`（web page / 429|503 / 418 / ETag 变更四臂循环，均升级任务级失败）；测试夹具 `single_source(tag, total)` + `HitLog` 类型别名 + 复用 `tests::support::stub_serve` 起罐头代理；`single_stream_reconfigure_same_endpoint_keeps_stream` 改用 single_source（零行为变化）。
4. **project/notes/architecture.md + testing.md + environment.md + INDEX.md**：本轮经验沉淀（见各文件尾部条目）。
5. **未改动**：ezr-fixture、dialogs.rs、ezr-proxy、mission.md、QA 套件（SKILL 边界）。

### 验证证据
| 验证项 | 结果 | 命令（cwd = swarm 根，可复现） |
|---|---|---|
| bin 全量单测 | **1535P/0F**（基线 1532 + 3 新增恰合） | `cd project/ezr && RUSTUP_TOOLCHAIN=nightly-2026-12-07 cargo test --bin ezr`（插桩直采同一测试二进制 1535P/0F，449s） |
| g_live 挂载套件 | **1101P/0F**（基线 1098 + 3 双计入恰合） | `cd project/ezr && cargo test --test hardening_g_live` |
| fixture 单测 | 46P/0F | `cargo test --bin ezr-fixture` |
| g_main / g_proxy | 2P / 1P | `cargo test --test hardening_g_main --test hardening_g_proxy` |
| clippy / fmt | 双端 0 警告 / 0 diff | `cargo clippy --all-targets`、`cargo fmt -- --check` |
| CRAP | **ACTIONABLE 104**；行覆盖 47411/49513=95.8% | 直采管线（RUSTFLAGS=-C instrument-coverage + 直跑测试二进制 + llvm-profdata merge + llvm-cov export --format=lcov）+ `python3 project/qa/runners/crap_calc.py <lcov> project/ezr` |
| DRY | CPD **261 = HEAD 基线 261**（零新增克隆） | `.tools/pmd/pmd-bin-7.30.0/bin/pmd cpd --dir project/ezr/src --language rust --minimum-tokens 70`（A/B 经 `git worktree add .work/tmp/dry-head HEAD`） |
| 变异点 | flow.rs **82** / download.rs **152** / dialogs.rs **111** | `cd project/ezr && cargo mutants --list`（>100 两文件沿袭判例登记，cleaner 不强拆） |
| flake 记录 | 插桩全量首跑 `resume_download_shows_active_blocks_and_four_states` FAIL；单跑 P + 全量复跑 P | 非回归（UI tick 测试在插桩负载下偶发，产品零接触面），详见 notes/testing.md |

### 对账口径
- bin 1532 → 1535（+3：Cancel 命令臂 / 重发拒绝面四臂循环 / retry_after HTTP-date）；g_live 1098 → 1101（同 +3 双计入）——挂载对账闭合。
- CRAP ACTIONABLE：本轮重测基线 106 → 104（-2 = run_single 8.07 + single_reissue 9.38 收敛为 REG）；登记基线 103，差 +1 属沙箱测量熵 ±1 注记（非新增可修点）。新代码全 CRAP ≤6：single_flow 3、reissue_end 2、single_reissue 4、reissue_rejection 6、status_fault 3、run_single 5。
- `identity_get`（headers.rs）DA 行零未覆盖——if-let 幻影行口径已由 coder 的 match 形态消除（本轮复核确认）。
- DRY：CPD 261=261 恒等（同 PMD 7.30 口径 A/B；本轮清理掉的重复进度事件与测试夹具克隆已归零）。
- 变异点：flow.rs 81→82（+1 为 status_fault 拆分新增函数点）；download.rs 152、dialogs.rs 111 >100 按沿袭判例登记（cleaner 不强拆，交 hardender `--file` 分块）。
- 产品源文件零注释：本轮新增产品代码零注释；新测试注释已移除（零注释纪律）。

### 待办与待批（未决项）
- **无待批**。本轮任务「清理本角色可处理的遗留与待办」已完成，无 cleaner 域欠账。
- **越界观察（非 cleaner 可处理，供操作者裁决）**：`ezr-demo/src/app/dialogs.rs` 的 `normalize_cookies` 上方注释仍写「确认落库 = 盒内原文逐字保留（不去行、不加分号）」，与 D114 归一实现（demo 与产品均已归一）相悖。ezr-demo 位于 `project/` 工作区之外，cleaner 按宪法工作区纪律不改写；属注释级、不影响行为，建议 operator/architect 裁决是否修订。

### 移交建议
- **下一角色 = six-pack/architect**（宪法建议链，是否续跑由操作者显式决定，不自动流转）：建议面 = ①本轮 flow.rs 清理后的模块边界与依赖方向复核（single_flow/reissue_end/reissue_rejection/status_fault 的小函数切分是否与架构层一致）②download.rs 152 / dialogs.rs 111 变异点 >100 的登记裁决（architect 域）③`_total` 死参数删除后的 run_single 契约复核。
- **suite_named_proxy 的 `_add_via_proxy` 旧几何 tab 序**（代理后 tab×1 落 Cookies7 经 D113 契约确认——与 suite_add_task 显式 tab×2 路线并存，可收敛）未动：QA 套件属 cleaner SKILL 明确「忽略/不实现/不运行/不维护」范围，移交 QA 角色收敛。
- QA 电池可直接全量复跑（本轮未运行 QA 套件；产品单测与集成全绿）。

By cleaner.
