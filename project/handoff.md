# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/coder（20261230 缝合线分模块执行轮）**
> 路径：specifier → coder 四轮 → cleaner → architect → hardender 20261224..26-2 ✓ → hardender 20261227（中断保存）→ hardender 20261228 → hardender 20261228-2 ✓ → QA 20261228 ✓ → specifier 20261229 ✓ → coder 20261229 ✓ → specifier 20261229-2..4 ✓ → QA 20261229 ✓（收口轮）→ cleaner 20261230 r1..r4 ✓ → architect 20261230 ✓ → specifier 20261230 ✓（遗留裁决轮：缝合线激活 + 施工单）→ **本轮 coder 20261230 ✓（施工单执行：缝合线两文件机械分模块收口，零行为变化）**
> 会话：six-pack-coder-20261230（上游交接 = specifier 20261230 handoff 施工单（第二节待办 1）+ 操作者 chat 指令「执行 six-pack/coder…解决遗留问题（bt_dialog/popups 缝合线分模块）」）
> 环境：仓库落位 /home/z/swarm-ezr2（沿用 specifier 轮落位；工作树基线 GitHub HEAD 781ac83「specifier:r3」）。工具链按 notes/environment.md 重建：TUNA rustup-init 直链 + rsproxy dated dist 2026-12-20 + 钉版 nightly-2026-12-20（rustc 1.103.0-nightly 1e69bab43，与 architect 轮基线同版 commit）+ ~/.cargo/config.toml 紧凑形 rustflags + rust-lld 桥 + cargo-mutants 27.1.0 预编译直链；bb/APS 未装（本轮零 .feature 改动、coder 不负责 QA 套件，无验收运行需求）。全程前台顺序执行、不并发不后台。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎（MDM 移植）+ BT 引擎（libtorrent crate 协议核心）+ TUI）。需求权威 = `mission.md`（v1.88）+ `mission/phase-01..05.md`；ezr 不做旧版本兼容。
- ezr-demo：仓内演示原型（永久豁免六包各角色）。
- 架构评审与裁决报告：`project/architect-review-20261230.md`（四阶段评审 + 三项裁决定案）。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| 历轮至 specifier 20261230 | 规格三层 + 产品全量实现 + 修复族 + 测试 + 27 套件全量回归总账 + CRAP/DRY 工具账 + spec 三层同步 + 三项裁决收口 + MultiLineBuf 属性族 13 条 + 缝合线施工单（遗留裁决轮，零产品代码/零 .feature 改动） | 已交付（归档沿袭） | specifier 轮基线：单测 1525P/0F、十三文件变异点恒等、fmt/clippy 0/0 |
| **coder 20261230（本轮，缝合线执行轮）** | ①**app/bt_dialog.rs（3295 行）目录化五文件**：mod.rs（纯声明 6 行）/ magnet.rs（trackers_buf + magnet_same_target + impl App 块一，187 行）/ tree.rs（impl Dialog 全块 + 树核算三自由函数，128 行）/ confirm.rs（impl App 块二+块三，744 行）/ tests.rs（61 测试 + 3 fixture，2243 行）；②**ui/popups.rs（1135 行）拆出 ui/trackers_win.rs**（TRACKERS_* 8 常量 + push_col/push_col_spans + trackers 域 10 项 + trackers 侧 4 测试 2 fixture，835 行；popups.rs 余量 meta 域全域 320 行）；③ui/mod.rs 消费点一行改道（popups::draw_trackers → trackers_win::draw_trackers）+ mod trackers_win 声明；④施工单勘误一处（wrap_by_width 双侧消费，见二待办 1）；⑤可见性按施工单升级（pub(crate) 7 项、pub(super) 4 项、余项维持）；⑥正本入 `project/interim/coder-20261230/`（点数对账 + 全部验证日志） | 已交付（零行为变化，纯机械分模块） | 逐刀 7 轮 cargo build + cargo test --bin ezr 各自全绿（1525P/0F ×7）；fmt --check 0 违规；clippy --all-targets 0/0；arch_check 26 规则全过；**点数对账：bt_dialog 域 47+43+148=238 恒等、popups 域 110+58=168 恒等（描述多重集逐条全等，搬运不增减）**；全量 cargo test --workspace **3300P/0F/4S**（= cleaner-r4 正本 3287 + architect 轮属性测试 13；4S 为 libtorrent live #[ignore] 实网探针，设计内） |

### 遗留受限项（当前有效）
- **沿袭登记（环境边界类）**：main.rs/nat.rs/sentinel.rs/evt.rs/engine/mod.rs:528/tick.rs:33 低 cov 低 comp（comp≤6）项属「不适合测试环境的模块」边界形态，非回归。沙箱类 S 项（QA-PL-02-LOCALNET/QA-HT-10/QA-AB-07/QA-AL-07/QA-MG-07）沿袭。
- **worker receive 分发核 2 段（裁决定案：登记不动）**（worker.rs:590 comp14、510 comp13）：条件拆分方案备案（RecvState 捆扎 + Control 枚举出口），仅当 hardender 全量变异在 worker.rs 出现幸存体时兑现（architect-review-20261230.md 裁决 ②）。
- **REG(cov=1) 登记口径 4 条**（multiline.rs:22、dialog_keys:360、config.rs:730、app/mod.rs:639）——维持登记。
- **变异点 >100 十三文件：其余十一文件登记不拆**（mouse 265/textfield 257/ui-bt_dialog 197/download 156/dialogs 154/tick 141/planner 140/dialog_keys 138/worker 129/writer 109/cmd 104）；缝合线两文件已于本轮完成分模块（见产物总账）。
- **DRY 残余组 111**（无产品源纯克隆对）：登记口径，无需动作。
- **环境面**：bb/APS 未装（本轮零 .feature 改动无需求）；QA 套件复跑需求出现时按 notes/environment.md 装机。

### 实现定义值登记
- 三判据阈值维持 D67；leech_ban_minutes 默认 60；allowed fast k=10 沿袭。
- 本轮零新增实现定义值（零行为改动，模块布局不属实现定义值）。

## 二、当前产出情况

### 本会话产物清单
- `project/ezr/src/app/bt_dialog/`：mod.rs / magnet.rs / tree.rs / confirm.rs / tests.rs 五文件（原 app/bt_dialog.rs 目录化，git mv 保留历史）。
- `project/ezr/src/ui/trackers_win.rs`：新建（trackers 窗口全域独立）；`src/ui/popups.rs` 余量 meta 域；`src/ui/mod.rs` 一行改道 + mod 声明。
- `project/interim/coder-20261230/`：正本 README（布局/点数对账/勘误/可见性清单/验证证据表）+ mutants-post-split-all.txt + baseline/workspace/clippy/arch_check 五份日志。
- `project/notes/architecture.md`：缝合线条目现行化（五文件布局 + 点数恒等落账）+ 大文件机械分模块配方增补（内联 super:: 转绝对路径、逐刀 mod.rs 私有 use 桥接过渡、施工单与编译冲突时以编译为准并勘误登记）。
- `project/handoff.md`：本文件（整理重写）。
- features/、qa/、mission/、runners/、harness/ 零改动（零 .feature、零行为）。

### 验证证据
| 验证项 | 结果 | 命令/依据 |
|---|---|---|
| 逐刀协议（7 刀） | 每刀 cargo build 0 告警 + cargo test --bin ezr 1525P/0F 各自全绿 | .work/log-knife-*.txt（正本摘要入 interim README） |
| 点数对账 | bt_dialog 域 Σ=238、popups 域 Σ=168，与 architect 20261230 正本恒等且描述多重集逐条全等 | `cargo mutants --list`（正本 mutants-post-split-all.txt） |
| 收尾门 | fmt --check 0 违规；clippy --all-targets 0 error 0 warning；arch_check 26 规则全过 | interim/coder-20261230/{clippy-all-targets,arch_check}.log |
| 全量回归 | cargo test --workspace 3300P/0F/4S | interim/coder-20261230/workspace-final-3300P.log |
| 工作区基线 | 基线开工 @ 781ac83 干净树；本轮 diff = bt_dialog 目录化 + trackers_win + ui/mod.rs + notes + interim + handoff | `git -C /home/z/swarm-ezr2 status --short` |

### 对账口径
- 与上游基线（specifier 20261230，单测 1525P/0F）增量：零行为面（1525 恒等 ×7 轮）、模块布局面（bt_dialog.rs → 五文件、popups.rs → 两文件）、点数面（238/168 逐文件重分布、总量恒等）。
- 全量回归新基线 **3300P/0F/4S**（较 cleaner-r4 账面 3287P +13 = architect 轮 MultiLineBuf 属性族 13 条，数字自洽复算成立）。

### 待办与待批
**1. 施工单勘误登记（本轮唯一勘误，已按编译事实裁决并执行）**：施工单记 wrap_by_width「仅 meta 侧消费 L98」有误——trackers 侧 push_tracker_rows（原 L674）消费 `wrap_by_width(tr, TRACKERS_URL_WRAP)`。处置：留 popups.rs 升 pub(super)，trackers_win.rs 经 `use super::popups::wrap_by_width;` 引用。施工单其余逐项清单（三缝归属、可见性 7+4+9 项、消费点普查、点数 238/168）经执行全部证实。无待批项。
**2. hardender（沿袭移交，非本轮新增）**：全量变异按十三文件登记口径推进；缝合线两文件分模块后可按新文件更细分块（bt_dialog 域按 magnet/tree/confirm 三文件、popups 域按 trackers_win/popups 两文件 `--file` 分块）；worker.rs 幸存体触发裁决 ② 条件拆分方案。
**3. QA 文档 prose 漂移（非阻塞，QA 轮顺手项）**：`project/qa/01-persistence-config-qa.md` QA-PC-15 行记「popups.rs 读 app.cfg」——该读取点随分模块迁至 trackers_win.rs（L298-312）；QA 套件语义零变化，仅 prose 文件名过时，QA/specifier 轮修订。
**4. cleaner**：无第五轮动作需求（余量全为登记口径项）。
**5. 无阻塞、无未决澄清**。

### 移交建议
- 操作者显式决定下一步（宪法「不自动流转」）：本轮为纯重构收口轮、零行为变化、验证门全绿——**`bin/swarm complete` 直接归档即合理终点**；如需行为面复核可 `bin/swarm begin six-pack/QA`（复跑 27 套件，需先按 notes/environment.md 装机 bb/APS）；如推进加固面 `bin/swarm begin six-pack/hardender`（待办 2 口径）。
- 全新沙箱恢复路径：GitHub HEAD（或本归档 tarball 解包，注意 packaging.md「覆盖解压过期文件」先对清单）落位 `/home/z/swarm-ezr2`（notes/environment.md「仓库落位路径」纪律）→ 按其环境节重建工具链（钉版 nightly-2026-12-20）→ 以本 handoff 为上游交接内容 begin 下一角色。
