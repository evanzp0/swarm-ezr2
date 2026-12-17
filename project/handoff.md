# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/coder（20261217 十二轮 做种校验窗页签归属 + 空格停止消失双缺陷修复——in_done_group 分组谓词（is_done ∪ 做种绑定校验窗 seed_verify_done_group 登记集）统一 filtered/tab_counts 分组；restore 做种恢复臂与 BugH 空格臂登记、tick 随态自愈清理；1726P/0F + fmt CLEAN + clippy 0 警告）**
> 路径：specifier（20261210 遗留清理轮）✓ → coder ✓ → cleaner ✓ → architect ✓ → hardender ×3 ✓ → QA ×2 ✓ → specifier（20261214 phase-03 建档）✓ → coder（20261214 demo 同构 + bug 轮）✓ → QA（20261214-2）✓ → coder（20261215 一轮 FR-03-01–13）✓ → coder（二轮 磁力四根因）✓ → coder（三轮 实网闭环 + 退出）✓ → coder（四轮 DHT traversal）✓ → coder（五轮 假 toast）✓ → coder（六轮 DHT/PEX 默认值 + 退出延迟）✓ → coder（七轮 元数据 DHT/BEP-9）✓ → coder（八轮 BEP-10 发送口径）✓ → coder（九轮 DHT/PEX peer 获取差距）✓ → coder（十轮 做种态重启十缺陷）✓ → coder（十一轮 做种重启跨界 piece + 进度长平台）✓ → **coder（本轮，20261217 十二轮）**
> 会话：six-pack-coder-20261217-014955（上游交接 = handoff.md 历史总账 + 操作者十二轮指令：做种任务重启先落正在下载 tab + 做种空格停止任务消失重现 两缺陷；不要并发、不要后台；ezr 不需要兼容旧的版本）
> 环境：nightly（rust-toolchain.toml channel=nightly，rustc 1.102.0-nightly 2026-12-15）经 USTC 镜像装齐（rustup-init + nightly minimal + rustfmt/clippy）；cargo 经 `$HOME/.cargo/bin`（新 shell 先补 PATH 注入）；cargo test 全量 437s/轮；沙箱盘 9.9G。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 MDM 移植 + BT 引擎 + TUI）。需求权威 = `mission.md`（v1.76）+ `mission/phase-01.md` + `phase-02.md` + `phase-03.md`（v1.2）+ `phase-04.md` + `phase-05.md`；ezr 不做旧版本兼容（操作者钦定沿袭）。
- ezr-demo：仓内 TUI 界面演示原型（镜像参照物）。本轮零改动。
- 前轮链条：specifier → coder → cleaner → architect → hardender（×3）→ QA（×2）→ specifier（phase-03）→ coder（demo 同构 + bug 轮）→ QA（遗留清理）→ coder（FR-03-01–13）→ coder（磁力四根因）→ coder（实网闭环 + 退出修复）→ coder（DHT traversal）→ coder（假 toast）→ coder（DHT/PEX 默认值 + 退出延迟）→ coder（元数据 DHT/BEP-9）→ coder（BEP-10 发送口径）→ coder（DHT/PEX peer 差距）→ coder（做种态重启十缺陷）→ coder（十一轮 双缺陷）→ **coder（本轮 十二轮双缺陷）**。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| （历轮至 20261216 十一轮） | phase-01/02/05 规格三层 + 产品端全量实现 + MDM 引擎移植 + 加固测试族 + FR-03 全量 + 磁力会话根因链 + DHT traversal/PEX/LSD + 做种态重启十缺陷 + trusted_done 跨界 piece 采信 + requests_per_piece 整片申领 | 已交付（历轮 handoff 归档） | 全量 1723P/0F 基线（十一轮归档） |
| **coder（本轮，20261217 十二轮）** | **双缺陷修复（同一根因族）**：页签分组此前纯看 `TaskState::is_done()`，做种绑定校验窗（restore 做种恢复 Seeding→Verifying、十轮 BugH 已完成空格→Verifying）被归入「正在下载」世界——①重启后做种任务先落「正在下载」页签、BtVerified 后才移「已完成」；②做种中按空格停止后按键重复/双击把第二次按压送进 BugH 臂，校验窗使任务从「已完成」列表消失、校验完成回做种中「重现」。修复 = `in_done_group`（is_done ∪ 校验中且在 `seed_verify_done_group: HashSet<u32>` 登记集）统一承载 `filtered()`/`tab_counts()` 两个消费点；标记只在两个做种绑定校验入口登记（App::new restore 臂 + toggle_pause BugH 臂），tick 每帧 `prune_done_group_seed_verify` 随态自愈清理；recheck_all/完整性检查臂无标记不归（下载世界校验语义保留，QA-BE-17 口径不变）；+3 新测试（restore 分组首帧 / BugH 校验窗分组 / 无标记 Verifying 负臂） | 已交付 | 见下验证证据 |

### 遗留受限项（当前有效）
- **规格面同步待 specifier 轮**（沿袭 + 本轮新增）：①D123②/FR-03-14④ 仍载「模态 64×9」（现行 69×9，沿袭未决）；②D131/dht_entries 默认值三节点与 bt_concurrency 默认 64 与实现不同步（沿袭）；③九/十/十一轮登记项（SESSION_CONCURRENCY=32、seed_peers 交接链、PEX 出端口径、pending_seed_resume 管道、Evt::BtVerified、recheck_all、info_bytes_b64、快照 bt_done/bt_partial_blocks、已完成 BT 空格做种流程、DEFAULT_REQUESTS_PER_PIECE=64、BtSpec.trusted_done）沿袭未锁；④本轮新实现定义值待锁：`seed_verify_done_group` 登记集与 `in_done_group` 分组谓词（做种绑定校验窗归已完成页签；校验中行标签不变，仍显「校验中」）。
- **recheck_all 路径跨界片仍盘验失败重下**（沿袭，有意保留）：下载态重启无 sidecar 时 covered 全集盘验，跨界片失败 → 重下（含未选段）。与 qBt force-recheck 语义同源；如需免重下须给 recheck 路径引入 trusted_done，归后续轮裁决。本轮未触碰该口径。
- **旧归档无 bt_done_blocks 快照时**：serde default 空集 → 跨界片不采信 → 降级重下（ezr 不做旧版本兼容，沿袭口径可接受）。
- **LSD 多播端到端沙箱受限**（沿袭）：多播组回环无路由，纯函数级覆盖；多播端到端验收归 QA harness（15-pex-lsd-qa 场景 04）。
- **磁力会话 tracker 通道暂未接代理**（沿袭）：MetaSessionSpec 无 proxy_endpoint，tracker 直连。
- **沿袭登记（非本轮域）**：PTY verify 家族环境沿袭失败（20261110「不修」沿袭）；历史轮沙箱脚本（pty_magnet_probe.py 等）已由本轮探针重建（repro12/repro12v 落 `.work/tmp/`，会话级不归档）。
- pyte/torf 依赖脚本需 pip install（本轮探针已装；libtorrent pip 安装超时未用，探针改 ezr↔ezr 做种链避开）；cargo 经 `$HOME/.cargo/bin`。
- **QA 四新 fixture 仍未开工**（沿袭）：suite_dht/suite_pex_lsd/suite_bep10_fast/suite_magnet_task 对应 14/15/16/17-qa.md 归 QA 轮可执行化；本轮建议把「做种重启页签归属」「空格停止列表成员稳定」纳入 09-bt-engine / 01-tui-display 回归（判据已在引擎/app 单测族 + 探针脚本，QA 侧按需引用场景）。
- **沙箱对 0314831 磁力链的实网会话未收敛**（沿袭，非代码缺陷）：判据见 notes/environment.md；live 复测以 92438be 为准。
- **磁盘空间**：沙箱盘 9.9G，`project/ezr/target` 约 2G+；full test 沿袭 `CARGO_INCREMENTAL=0`。
- 本轮无 blocked 事项。

### 实现定义值登记（累计覆盖为最新全量）
- **产品侧 D44–D134 沿袭全部有效**（全表见 `mission/phase-03.md` v1.2 §3）；四轮 traversal 与八/九/十/十一轮登记值沿袭有效。
- **本轮 coder 实现定义值新增/修订（规格未锁定的实现裁量，登记供 QA/复审对账）**：
  1. **`App.seed_verify_done_group: HashSet<u32>`**：做种绑定校验窗的「已完成」页签分组登记集。入口仅两处：App::new restore（BT 且 Seeding → Verifying 时登记）与 toggle_pause BugH 臂（已完成 BT 空格 → Verifying 时登记）；清理 = `prune_done_group_seed_verify`（tick 每帧，任务不存在或非 Verifying 即移除）。
  2. **`App::in_done_group(&Task) -> bool`**：页签分组唯一谓词 = `state.is_done()` ∪（state==Verifying ∧ 登记在册）；`filtered()`（app/mod.rs）与 `tab_counts()`（app/stats.rs）两消费点均经此谓词，「两页签不重不漏」不变量保持（doing = len − done）。
  3. **校验中行标签口径不变**：分组归已完成页签的做种绑定校验窗内，任务行仍显「校验中」（[校验中] 徽标），十轮「校验期显示校验中」的显示语义沿袭，仅页签归属变化。

## 二、当前产出情况

### 本会话产物清单（git 变更面 = packs 1 文件 + project/ezr 产品+测试面 4 文件 + notes 3 文件 + handoff，+约 117/−约 5 行）
1. `project/ezr/src/app/mod.rs`：App 字段 `seed_verify_done_group` + restore 做种臂登记 + `in_done_group` 谓词 + `filtered()` 改经谓词 + 2 新测试（restore 分组首帧 / 无标记 Verifying 负臂）。
2. `project/ezr/src/app/stats.rs`：`tab_counts()` 改经 `in_done_group`。
3. `project/ezr/src/app/tasks.rs`：toggle_pause BugH 臂登记标记 + 1 新测试（BugH 校验窗分组保持）。
4. `project/ezr/src/app/engine/tick.rs`：`prune_done_group_seed_verify` + tick 接线。
5. `packs/_common/engineering.md`：通用工程沉淀 1 条（操作型单键乐观切换验证含按键重复臂）。
6. `project/notes/architecture.md`（2 条）+ `testing.md`（3 条）+ `INDEX.md`（十二轮摘要行）。
7. `project/handoff.md`：本文件。

### 验证证据
| 验证项 | 结果 | 命令（cwd = project/ezr，可复现） |
|---|---|---|
| 全量单测 | **1726P / 0F**（基线 1723P（十一轮）+3 新增 = 1726，对账自洽；3 ignored = live 三件套不计入；431.98s） | `CARGO_INCREMENTAL=0 cargo test --bin ezr` |
| fmt / clippy | --check CLEAN；--all-targets 0 警告 | `cargo fmt --check`；`cargo clippy --all-targets` |
| TDD 红① | restore 分组首帧：旧代码无 `seed_verify_done_group` 字段/`in_done_group` 方法（编译错红）→ 实现后 `restore_seeding_task_groups_in_done_tab_from_first_frame` 绿（tab_counts==[0,1]、filter=1 含任务、filter=0 不含） | `cargo test --bin ezr restore_seeding_task_groups_in_done_tab_from_first_frame` |
| TDD 红② | BugH 校验窗分组：`space_on_completed_bt_keeps_done_tab_membership_while_verifying` 旧代码 tab_counts==[1,0]（红）→ 新代码 [0,1] 且 filtered 含任务（绿）；负臂 `plain_verifying_task_stays_in_downloading_tab`（无标记 Verifying 仍归正在下载，防回归）绿 | `cargo test --bin ezr done_tab`（3 件全绿） |
| 实机 PTY e2e | 128MiB 磁力任务 ezr↔ezr（探针 `.work/tmp/repro12v.py`，mini_http_tracker + seeder 端 recheck 臂做种 + leecher 端磁力 BEP-9）：①重启首帧起 tab 恒「已完成 (1)」（79 样本 `正在下载 (1)` 零出现、首见 t=0.036s）→ 缺陷1 修复实证；②双击空格（按键重复模拟）150 样本行零消失、校验中在已完成列表内可见（转移 做种中→校验中→做种中）；③单次空格 76 样本零消失、终态「已完成」→ 缺陷2 修复实证 | `python3 .work/tmp/repro12v.py`（前台一次性，产物落 `.work/tmp/repro12v/`） |
| 回归锚点 | 十轮/十一轮既有测试零改写零删除：seed_resume 四件、restore_seeding 四件、tab_counts 口径件全绿；BugH「已完成 BT 空格→校验→做种」流程语义未变（仅校验窗页签归属变化） | `cargo test --bin ezr seed_resume`；`cargo test --bin ezr restore_seeding` |

### 对账口径
- **测试计数链**：基线 1723P（十一轮 handoff）→ 本轮 1726P（+3 新增，零改写零删除），实测 1726 自洽。
- **根因闭环**：两缺陷同一根因族 = 做种绑定校验窗被纯 `is_done()` 分组归入下载世界；缺陷1 入口 = restore 做种恢复臂，缺陷2 入口 = BugH 空格臂（按键重复/双击使第二次空格落进该臂）；统一以 `in_done_group` 谓词 + 入口登记 + 随态自愈清理闭环，双红转绿 + 实机 e2e 三面实证。
- **行为语义边界**：校验中「行标签」不变（仍显校验中）；变化仅在页签归属（分组）；下载世界校验窗（recheck_all/HTTP 完整性检查）零变化；QA-BE-13 空格停止臂（toast/转已完成/tracker stopped）与 QA-PC 重启还原口径不受影响。

### 待办与待批（未决项）
- 无 blocked。操作者两项缺陷指令全部落地并以红转绿测试 + 实机 e2e 双面锁定。
- **操作者裁决（20261217，针对移交时的待批点）：保持现状**——已完成 BT 任务连按/长按空格触发十轮「重新做种」流程（校验窗留在已完成列表内，终态回「做种中」）属钦定保留行为，**非缺陷、不改**。空格键语义就此定案为双向开关：做种中单次按压 = 停止转「已完成」；已完成后按压 = 重新做种（先校验后做种）。下游（QA/specifier/hardender）勿将连按空格终态「做种中」当缺陷误修。
- 提示（非本轮域）：①**操作者实机复测建议**：a) 磁力任务做种中按 q 退出 → 重启 ezr → 任务应直接出现在「已完成」页签（校验中数秒）后回「做种中」，全程不落「正在下载」页签；b) 做种中在「已完成」页签按空格 → 状态就地改「已完成」，任务不消失；c) 连按/长按空格（触发重新做种校验，钦定保留）时任务也应在「已完成」列表内显示「校验中」→「做种中」，不再消失重现；②规格面同步归 specifier 轮（沿袭项 + 本轮 `seed_verify_done_group`/`in_done_group` 登记值 + 本条空格开关语义定案）；③QA fixture 可执行化归 QA 轮；④live 三件套 #[ignore] 沿袭，实网复测以操作者实机为准。

### 移交建议
- 本轮改动集中 `app/mod.rs`（谓词 + restore 登记 + 2 测试）、`app/stats.rs`（tab_counts 接线）、`app/tasks.rs`（BugH 登记 + 1 测试）、`app/engine/tick.rs`（清理）。操作者确认后可选择：**six-pack/QA**（fixture 可执行化 + 本轮两场景回归）、specifier（规格面同步：历轮登记项 + 本轮两项锁值）或 cleaner/architect/hardender 常规加固链。

By coder.
