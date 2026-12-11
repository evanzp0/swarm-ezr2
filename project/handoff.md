# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/coder（20261210 遗留清理实现轮）——D108/D109/D118 实现就绪待清理**
> 路径：specifier（20261210 遗留清理轮）✓ → **coder（本轮）✓** → cleaner → architect →（hardender 可选，按需显式 begin）→ QA → Done
> 会话：six-pack-coder-20261210-leftover-impl（上游交接 = handoff.md 历史总账；操作者 chat 指令：执行 six-pack/coder 清理本角色可处理的遗留和待办——按新规格实现，先小修面后大件（fixture 注入层改造、D91/D95、滚动条），全程合并吸收三规（enter 臂随顺延+契约锁）；自主决策不应有待办遗留，串行前台；完成后 bin/swarm complete）
> 环境：**RUSTUP_TOOLCHAIN=nightly-2026-12-07**（rustc 1.102.0-nightly d25cb0721，rsproxy 装机，与上游交接精确对齐）；APS = babashka 1.12.196（~/.local/bin，ghfast 镜像，资产 .tar.gz 形态）+ APS 仓 `.tools/Acceptance-Pipeline-Specification`（本轮 clone）；QA 依赖 pyte/wcwidth/torf/libtorrent 2.1.3/bencodepy（aliyun PyPI）；RAG 索引 `.work/rag`（本轮重建+增量）；度量件位置沿 20261210 QA 轮登记（crap_calc.py 默认路径已修为随脚本定位）
> 任务定性 = 规格实现轮：产品唯一改动面 = D108 单流降级端点热切（run_single/single_stream 路径 + NoRanges 回退臂进度保持）+ D114 落库归一纠偏（确认点 normalize_cookies，注册表=trim/去空行/"; " 单串）+ fixture 注入层三源改造（chunked-/norange- 文件名前缀、同 URL 运行期 marker 切换、closed 事件独立文件）；runner 面 = suite_http_turbo QA-HT-12/13b/21 可执行化 + suite_add_task QA-01-22/23 可执行化

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 MDM 移植 + BT 引擎 + TUI）。需求权威 = `mission.md`（v1.73）+ `mission/phase-01.md` + `mission/phase-02.md` + `mission/phase-05.md`；**ezr 不做旧版本兼容（操作者钦定沿袭）**。
- 前轮链条：specifier（20261210 遗留清理轮，规格就绪）→ 本轮 coder 实现。更早链条（20261210 终验收口）：specifier → coder → cleaner → architect → hardender → QA 全绿（bin 1527P/0F + g_live 1093P/0F 基线）。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| （历轮至 QA 终验） | 规格三层 + 产品端全量实现 + 对话框滚动条状态机 + Cookies 盒 + MDM 引擎移植 + 16 加固测试 + demo 同构 | 已交付（历轮 handoff 归档） | QA 终验：bin 1527P/0F + g_live 1093P/0F + 22 套件全 P + CRAP/DRY 恒等 + swarm_e2e PASS |
| specifier（20261210 遗留清理轮） | 三项规格裁决（D108/D109/D118）+ mission/phase/features/qa 四层同步 | 已交付 | APS parser+dry-check 5 文件 0 findings；产品零改动 |
| **coder（本轮，20261210 遗留清理实现轮）** | ①D108 引擎实现（run_single 值比较门 + single_reissue §3 分类 + single_stream skip 参数 + NoRanges 回退臂 reroute_guard_hot 分频器进度保持）②D114 落库归一纠偏（normalize_cookies add/modify 两路 + ezr-demo 同构 + 旧单测翻转）③fixture 注入层三源归一（FileMode + marker 运行期切换 + EmitEnd/closed 事件独立文件 + chunked-8m/norange-8m 文件族）④runner 可执行化（QA-HT-12/13b 重写 + QA-HT-21 新增 + QA-01-22/23 新增）⑤小修面（crap_calc.py 路径随脚本定位）⑥单测 +5（4 D108 + 1 cookies 探针） | 已交付，实现就绪待 cleaner | bin **1532P/0F**（基线 1527+5 恰合）+ g_live **1098P/0F**（+5 挂载双计入恰合）+ 双端 clippy 0 + fmt 0 + fixture 46 单测全绿 + QA 电池 22 套件零产品回归（明细见当前节验证证据） |

### 遗留受限项（当前有效）
- **登记 S 收窄为 2 处 + 环境受限 2 处（均带证据，非欠账）**：AL-07 黑名单三面过滤（fixture 无法在 192.0.2.x TEST-NET 发起真实连接）；⑰ HT-10 稀疏预分配 du 判据（本沙箱文件系统不支持稀疏 du≈名义）；**NEW 环境受限：AL-01/02 BT 恶意 peer 观察窗**（本沙箱 BT swarm 时序不可达判据窗——libtorrent 2.1.3 同版、HEAD worktree 对照同形 F，非回归；判据本身由 D67 契约单测承载）；**QA-01-01 偶发时序 flake**（头部并发 4 wait_for 15s 在负载下偶超——三连协议：单跑双 P + 全量三跑 P，改动无接触面）。
- **沿袭登记（非待办、非规格类）**：ezr-proxy handle_socks5 写误臂 4 行（cov 地板 0.962——coder/cleaner 域）；demo 955 存活（hardender 范围裁决，回补触发已登记）；CRAP 103 登记口径沿袭（沙箱测量熵 ±1 位注记沿袭）；QA-AB-07 磁力链（D53 phase-03 计划内缓办）；QA-BE 族 7 项 S（沿袭登记）。
- **runner 面遗留全部销项**：suite_http_turbo 23 用例全可执行（HT-12/13b 恢复重填 + HT-21 新增，skip 退役注记拆除）；suite_add_task 24 用例全可执行（QA-01-22/23 新增）。
- 本轮无 blocked 事项。

### 实现定义值登记（累计覆盖为最新全量）
- **D83–D118 沿袭全部有效**（退役态逐条见 phase-05 §11/phase-01 D 表原文）；本轮实现定义值新增 **D119（coder，可回退，操作者否决 = 以裁决文本 begin six-pack/coder）**：
  - **D119① NoRanges 回退臂热/冷分频**：`hub.reroute_guard_hot()`（REROUTE_GUARD 15s 窗内有过端点改道 mark）为真 → 回退探测以已落盘字节数为跳过量续写（D108 进度保持面）；为假 → skip=0 从头下载（D109②/HT-13b 既有语义不变）。依据 = D108「热切确定后原地以新端点重请求总语义不因服务器是否支持 Range 而异」+ D109② 从头语义，两规格条款经此分频器共存。
  - **D119② 回退跳过量基准** = `planner.downloaded()`（已提交字节数；out.finish 已把在途缓冲落盘，最后 Progress 事件的 downloaded+held ≤ 该值，进度单调不减成立）。
  - **D119③ fixture closed 事件独立文件**：`<log>.closed.jsonl`（method=CLOSE + event=closed + ts/path），主请求日志字节契约不变。
  - **D119④ fixture 同 URL 运行期模式切换** = `<root>/<name>.norange` marker 文件（每请求 stat，套件写/删驱动，零服务端状态）。

## 二、当前产出情况

### 本会话产物清单
1. **project/ezr/src/engine/supervisor/download/flow.rs**：run_single 端点值比较门 + single_reissue（连接行 Connecting + Progress 事件 + identity_get 重发 + §3 应答分类）+ single_reissue_changed（校验器/长度身份校验）+ seg_to_flow NoRanges 回退臂 reroute_guard_hot 分频（skip 续写 + 冷路径原语义）。
2. **project/ezr/src/engine/supervisor/download.rs**：single_stream 签名加 skip；跳过段免计费免速度；入口 conn(1) done=skip + Receiving。
3. **project/ezr/src/app/dialogs.rs**：normalize_cookies（D114）落库归一（add/modify 两确认路径）+ 单测翻转（add_confirm_stores_normalized_cookies）+ cookies_raw 语义措辞修正（输入层原文往返/落库归一分层）。
4. **ezr-demo/src/app/dialogs.rs**：normalize_cookies 同构镜像（D117 同构面）。
5. **project/ezr/src/bin/ezr-fixture/**：respond.rs FileMode 三源归一（file_mode/marker_present）+ EmitEnd 回报（emit/emit_stream/emit_chunked 全链）；request.rs AccessLog 拆分 closed 独立文件；handle.rs closed 事件落盘；files.rs 增 chunked-8m.bin/norange-8m.bin；单测 +4（norange 前缀/chunked 别名/marker 运行期切换/peer_close 事件行）。
6. **project/ezr/src/engine/supervisor/mod.rs**：D108 单测 +4（noclen 热切/norange 回退进度保持/同值门不重发/重发失败任务级失败）+ cookies 单流探针测 1。
7. **project/qa/runners/suite_http_turbo.py**：QA-HT-12（无长度单流暂停重启）/_case_13b（恢复遇 norange 不可保收口）重写可执行 + _case_21（双代理热切：pb 恰 1 条完整 GET/pa 请求止增/closed 事件/详情进度单调/连接行 1 经连接回接收/全程下载中）新增 + run 序列 +21 + 头部注记 + ht_gen 增 chunked-8m.bin + helpers（_wait_bytes_at_least/_wait_pct_at_least/pa_http_rows/closed_rows）。
8. **project/qa/runners/suite_add_task.py**：QA-01-22（Cookies 盒形态 + D118 滚动条量化全交互面 + wrap + 64 行上限）/_case_23（D114 落库归一 + D115 暂停回读 + 留空臂）新增 + run 序列扩至 23 + helpers（_cells/_cookies_box/_paste/_alt_enter）。
9. **project/qa/runners/harness.py**：Fixture.closed_requests()（closed 独立文件读取）+ QA_FILE_SIZES 增 chunked-8m.bin/norange-8m.bin。
10. **project/qa/runners/crap_calc.py**：默认 SRC_ROOT 随脚本定位（修面）。
11. **project/notes/architecture.md + testing.md + environment.md + INDEX.md**：本轮经验沉淀（D108 实现要点/回退连接行几何/fixture 三源+closed 分文件/buffer 单元格几何纪律/D118 E2E 几何/D114 纠偏实录/AL HEAD 对照归因法/环境重建口径）。

### 验证证据
| 验证项 | 结果 | 命令（cwd = swarm 根，可复现） |
|---|---|---|
| bin 全量单测 | **1532P/0F**（基线 1527 + 5 新增恰合） | `cd project/ezr && cargo test --bin ezr` |
| g_live 挂载套件 | **1098P/0F**（基线 1093 + 5 挂载双计入恰合，±N 对账闭合） | `cd project/ezr && cargo test --test hardening_g_live` |
| clippy / fmt | 双端 0 警告 / 0 diff | `cargo clippy --all-targets`、`cargo fmt -- --check`、ezr-demo `cargo check` |
| fixture 单测 | 46P/0F | `cargo test --bin ezr-fixture` |
| QA-HT-12/13b/14/15/21 | 5/5 P（本轮实现面全绿） | `QA_ONLY=QA-HT-12,QA-HT-13b,QA-HT-14,QA-HT-15,QA-HT-21 python3 suite_http_turbo.py` |
| 13-http-turbo 全量 | 22P + 1S（HT-10 沿袭登记）分两批全绿 | `QA_ONLY=QA-HT-01,...,QA-HT-11` / `QA_ONLY=QA-HT-13,QA-HT-16..20` |
| 01-add-task 全量 | **24P/0F**（含新 22/23；QA-01-01 偶发 flake 三连协议闭合） | `python3 suite_add_task.py` |
| QA 电池其余 20 套件 | 全绿零产品回归（明细：modify_task 10P、download_engine 16P、named_proxy 18P、retry_backoff 9P（RB-10 单跑+全量复跑双证）、resume_sidecar 15P、throttle_proxy 10P 三批、persistence_config 14P、slots_queue 15P、ui_conns 18P、ui_pieces 7P、tui_display 25P、trackers_window 6P、cmd_window 8P、config_template 5P、integrity_check 12P 三跑、reload_config 14P、add_bt 11P+1S、modify_bt 5P、bt_engine 17P+7S、bt_anti_leech 环境受限登记） | 各 `python3 suite_<name>.py` |
| AL-01/02 环境归因 | HEAD worktree 对照同形 F（非回归，libtorrent 同版 2.1.3） | `git worktree add .work/tmp/ab-head HEAD && cd .work/tmp/ab-head/project/qa/runners && python3 suite_bt_anti_leech.py` |

### 对账口径
- bin 1527 → 1532（+5：noclen 热切/norange 回退/同值门/重发失败/cookies 探针）；g_live 1093 → 1098（同 +5 双计入）——挂载对账闭合。
- suite_http_turbo 23 用例：22P + 1S（HT-10）；skip 退役注记 2 处拆除（HT-12/13b 恢复可执行）。
- suite_add_task 24 用例（01-23 + 16a）：24P；skip 0。
- D 值：phase-05 至 D109、phase-01 至 D118 沿袭（coder 不改 mission）；实现定义值 D119①–④ 登记于本文件（可回退）。
- 产品源文件零注释纪律：本轮改动面无新增注释（探针调试件已全部拆除，git diff 复核 conns.rs/writer.rs/worker.rs 零残留）。

### 待办与待批（未决项）
- **无待批**。D119①–④ 实现定义值按操作者「自主决策不应有待办遗留」授权落定，登记可回退（否决 = 以裁决文本 begin six-pack/coder）。
- 环境受限项（AL-01/02、QA-01-01 flake）登记于历史节「遗留受限项」，均带证据非欠账。

### 移交建议
- **下一角色 = six-pack/cleaner**（宪法建议链，是否续跑由操作者显式决定，不自动流转）：建议面 = ①本轮 D108/回退臂/fixture 注入层的保持行为不变清理与 CRAP/DRY 复核（bin 口径 103 恒等对账）②headers.rs identity_get 的 if-let 收尾幻影行口径复核（本轮已改 match 形态）③suite_named_proxy 的 _add_via_proxy 旧几何 tab 序（代理后 tab×1 落 Cookies7 经 D113 契约确认——与本轮 suite_add_task 显式 tab×2 路线并存，可收敛）。
- QA 套件可执行化已全部就绪（23+24 用例），QA 轮可直接全电池复跑。
- 如操作者只需实现交付（本轮任务「按新规格实现 + 清理遗留」已完成），可直接验收本归档包；cleaner/architect/QA 是否续跑由操作者决定。
