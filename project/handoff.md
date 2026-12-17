# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/coder（20261216 十一轮 做种重启跨界 piece + 请求铺开调度双缺陷修复——部分勾选任务进度长平台（requests_per_piece 4→64 整片优先申领）+ 做种重启降级（BtSpec.trusted_done 位图采信跨界 piece）；1723P/0F + fmt CLEAN + clippy 0 警告）**
> 路径：specifier（20261210 遗留清理轮）✓ → coder ✓ → cleaner ✓ → architect ✓ → hardender ×3 ✓ → QA ×2 ✓ → specifier（20261214 phase-03 建档）✓ → coder（20261214 demo 同构 + bug 轮）✓ → QA（20261214-2）✓ → coder（20261215 一轮 FR-03-01–13）✓ → coder（二轮 磁力四根因）✓ → coder（三轮 实网闭环 + 退出）✓ → coder（四轮 DHT traversal）✓ → coder（五轮 假 toast）✓ → coder（六轮 DHT/PEX 默认值 + 退出延迟）✓ → coder（七轮 元数据 DHT/BEP-9）✓ → coder（八轮 BEP-10 发送口径）✓ → coder（九轮 DHT/PEX peer 获取差距）✓ → coder（十轮 做种态重启十缺陷）✓ → **coder（本轮，20261216 十一轮）**
> 会话：coder-20261216-straddle-reseed-and-progress-plateau（上游交接 = handoff.md 历史总账 + 操作者十一轮指令：磁力部分勾选进度 0% 长平台突跳 + 做种重启变下载中 64% 两缺陷；不要并发、不要后台；ezr 不需要兼容旧的版本）
> 环境：nightly（无日期钉定，rust-toolchain.toml channel=nightly）经 TUNA 镜像装齐（rustup-init + nightly minimal + rustfmt/clippy）；cargo 经 `$HOME/.cargo/bin`（新 shell 先补 PATH 注入）；cargo test 全量 437s/轮；沙箱盘 9.9G。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 MDM 移植 + BT 引擎 + TUI）。需求权威 = `mission.md`（v1.76）+ `mission/phase-01.md` + `phase-02.md` + `phase-03.md`（v1.2）+ `phase-04.md` + `phase-05.md`；ezr 不做旧版本兼容（操作者钦定沿袭）。
- ezr-demo：仓内 TUI 界面演示原型（镜像参照物）。本轮零改动。
- 前轮链条：specifier → coder → cleaner → architect → hardender（×3）→ QA（×2）→ specifier（phase-03）→ coder（demo 同构 + bug 轮）→ QA（遗留清理）→ coder（FR-03-01–13）→ coder（磁力四根因）→ coder（实网闭环 + 退出修复）→ coder（DHT traversal）→ coder（假 toast）→ coder（DHT/PEX 默认值 + 退出延迟）→ coder（元数据 DHT/BEP-9）→ coder（BEP-10 发送口径）→ coder（DHT/PEX peer 差距）→ coder（做种态重启十缺陷）→ **coder（本轮 十一双缺陷）**。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| （历轮至 20261216 十轮） | phase-01/02/05 规格三层 + 产品端全量实现 + MDM 引擎移植 + 加固测试族 + FR-03 全量 + 磁力会话根因链 + DHT traversal/PEX/LSD + 做种态重启十缺陷（pending_seed_resume 管道 + Evt::BtVerified 降级判定 + recheck_all + info_bytes_b64 落库 + 快照 piece 集持久化 + 外拨五门控解除） | 已交付（历轮 handoff 归档） | 全量 1720P/0F 基线（十轮归档） |
| **coder（本轮，20261216 十一轮）** | **双缺陷修复**：①进度长平台——根因 `DEFAULT_REQUESTS_PER_PIECE(4)` 使 64 深管线铺开 16 片均匀填充、piece 整块才算数 → 首片验证推迟到整波填满（UI 已验字节长时间 0% 后突跳一整波）；修复 = 4→64（与 peer_pipeline 同值）整片优先申领（qBt prefer whole pieces 同源），refill 沿选片序队首片填满再下一片；②做种重启降级——根因跨界 piece 的未选区字节从未落盘（write_plan 只写选中段），盘验 SHA-1 必败 → `all_selected_done=false` 降级下载补差重拉跨界片 → 「下载中 64% + 下载速度」；修复 = `BtSpec.trusted_done`（app 传 `task.done_blocks` 快照，锚十轮 bt_done_blocks 持久化）+ 预填循环 `seeding && selected_bytes_of_piece(p) != piece_len(p)` 的 piece 采信位图免盘验，整块选中子集照常盘验（缺损仍降级，十轮 BugC 语义保留），门控锚定 `spec.seeding`（扩选改勾走 Downloading+recheck_all 不采信）；+3 新测试（整片申领集中度契约 / 部分勾选进度平滑 e2e / 部分勾选做种重启保持做种 e2e） | 已交付 | 见下验证证据 |

### 遗留受限项（当前有效）
- **规格面同步待 specifier 轮**（沿袭 + 本轮新增）：①D123②/FR-03-14④ 仍载「模态 64×9」（现行 69×9，沿袭未决）；②D131/dht_entries 默认值三节点与 bt_concurrency 默认 64 与实现不同步（沿袭）；③九/十轮登记项（SESSION_CONCURRENCY=32、seed_peers 交接链、PEX 出端口径、pending_seed_resume 管道、Evt::BtVerified、recheck_all、info_bytes_b64、快照 bt_done/bt_partial_blocks、已完成 BT 空格做种流程）沿袭未锁；④本轮新实现定义值待锁：`DEFAULT_REQUESTS_PER_PIECE=64`（config 模板/注释/断言已同步）、`BtSpec.trusted_done` 字段与采信语义（快照 bt_done_blocks 升级为做种重启信任锚）。
- **recheck_all 路径跨界片仍盘验失败重下**（本轮有意保留）：下载态重启无 sidecar 时 covered 全集盘验，跨界片失败 → 重下（含未选段）。与 qBt force-recheck 语义同源（recheck 以盘上数据为准重推导），安全不视为缺陷；如需免重下须给 recheck 路径引入 trusted_done，归后续轮裁决。
- **旧归档无 bt_done_blocks 快照时**：serde default 空集 → 跨界片不采信 → 降级重下（ezr 不做旧版本兼容，沿袭口径可接受）。
- **LSD 多播端到端沙箱受限**（沿袭）：多播组回环无路由，纯函数级覆盖；多播端到端验收归 QA harness（15-pex-lsd-qa 场景 04）。
- **磁力会话 tracker 通道暂未接代理**（沿袭）：MetaSessionSpec 无 proxy_endpoint，tracker 直连。
- **沿袭登记（非本轮域）**：PTY verify 家族环境沿袭失败（20261110「不修」沿袭）；历史轮沙箱脚本（pty_magnet_probe.py 等）随沙箱重置丢失，未重建。
- pyte/bencodepy/libtorrent/websockets 依赖脚本需 pip install（沿袭；cargo 经 `$HOME/.cargo/bin`）。
- **QA 四新 fixture 仍未开工**（沿袭）：suite_dht/suite_pex_lsd/suite_bep10_fast/suite_magnet_task 对应 14/15/16/17-qa.md 归 QA 轮可执行化；本轮建议把「部分勾选进度平滑」「做种重启跨界片不降级」纳入 09-bt-engine 回归（测试已在引擎单测族，QA 侧按需引用场景）。
- **沙箱对 0314831 磁力链的实网会话未收敛**（沿袭，非代码缺陷）：判据见 notes/environment.md；live 复测以 92438be 为准。
- **磁盘空间**：沙箱盘 9.9G，`project/ezr/target` 约 2G+；full test 沿袭 `CARGO_INCREMENTAL=0`。
- 本轮无 blocked 事项。

### 实现定义值登记（累计覆盖为最新全量）
- **产品侧 D44–D134 沿袭全部有效**（全表见 `mission/phase-03.md` v1.2 §3）；四轮 traversal 与八/九/十轮登记值沿袭有效。
- **本轮 coder 实现定义值新增/修订（规格未锁定的实现裁量，登记供 QA/复审对账）**：
  1. **`DEFAULT_REQUESTS_PER_PIECE = 64`**（原 4）：单次 refill 对单 piece 的申领块上限；与 `DEFAULT_PEER_PIPELINE(64)` 同值 → 管线整片优先申领。config 模板注释/默认值/模板断言三处已同步；校验下限 ≥1 不变；用户配置小于管线深度时按比例铺开（语义不变）。
  2. **`BtSpec.trusted_done: Vec<u32>`**：app 侧 `make_bt_spec` 恒传 `task.done_blocks.clone()`；引擎仅在 `spec.seeding` 预填中对跨界 piece（`selected_bytes_of_piece(p) != piece_len(p)`）采信（在集合内 → 直接入 done 并按选中字节计 downloaded，跳过盘验）；非 seeding 路径忽略该字段（sidecar/recheck_all 语义不变）。
  3. **做种重启校验口径**：BtVerified{ok,total} = 盘验通过子集 ∪ 采信跨界子集 对 covered 全集的占比；健康部分勾选任务 ok==total==covered.len() 保持做种；数据缺损（整块选中子集盘验失败）仍降级下载补差。

## 二、当前产出情况

### 本会话产物清单（git 变更面 = project/ezr 产品+测试面 6 文件 + notes 3 文件 + handoff，+约 330/−约 12 行）
1. `project/ezr/src/model/config.rs`：`DEFAULT_REQUESTS_PER_PIECE` 4→64 + 模板注释/值/断言同步。
2. `project/ezr/src/engine/supervisor/mod.rs`：`BtSpec` 新增 `trusted_done: Vec<u32>` 字段。
3. `project/ezr/src/bt/engine/mod.rs`：预填循环跨界 piece 采信分支（seeding 门控）+ 3 新测试（整片申领集中度 / 部分勾选进度平滑 e2e / 部分勾选做种重启 e2e）+ `fake_seeder_slow` 测试辅助（每请求注延迟）。
4. `project/ezr/src/bt/engine/peerwire.rs` + `project/ezr/src/engine/mod.rs`：既有测试 BtSpec 字面量机械补 `trusted_done: Vec::new()`（共 40 处，五文件分摊）。
5. `project/ezr/src/app/bt_dialog.rs`：`make_bt_spec` 传 `trusted_done: t.done_blocks.clone()`。
6. `project/notes/architecture.md`（2 条新经验 + tunables 总账条目过期值 4→64 修订）+ `project/notes/testing.md`（2 条）+ `project/notes/INDEX.md`（十一轮摘要行登记）。
7. `project/handoff.md`：本文件。

### 验证证据
| 验证项 | 结果 | 命令（cwd = project/ezr，可复现） |
|---|---|---|
| 全量单测 | **1723P / 0F**（基线 1720P（十轮）+3 新增 = 1723，对账自洽；3 ignored = live 三件套不计入） | `CARGO_INCREMENTAL=0 cargo test --bin ezr`（436.59s） |
| fmt / clippy | --check CLEAN；--all-targets 0 警告 | `cargo fmt --check`；`cargo clippy --all-targets` |
| TDD 红转绿① | 整片申领契约：旧默认下 12 片 × 4 块铺开（在飞 48≠64 断言红）→ 新默认 4 片 × 16 块整片申领（绿） | `cargo test --bin ezr issue_requests_concentrates_pipeline_on_leading_piece` |
| TDD 红转绿② | 部分勾选进度平滑：旧调度 50ms/块 fixture 下 40s 零 piece 完成（红）→ 新调度 2.41s 首片可见、≥5 档递增、8.5s 完成、BtDone total=选中合计、未选文件不落盘（绿） | `cargo test --bin ezr engine_partial_selection_progress_moves_without_long_zero_plateau` |
| TDD 红转绿③ | 部分勾选做种重启：旧代码 BtVerified{seeding=false} ok<total（降级，红）+ BtProgress 回退重下 → 新代码 BtVerified{seeding=true} ok==total==covered、BtProgress downloaded 恒=选中合计、无 sidecar、无 BtDone 重发（绿） | `cargo test --bin ezr bt_seed_restart_partial_selection_keeps_seeding_with_trusted_straddle` |
| 对照锚点核证 | qBt/libtorrent「prefer whole pieces」（每 peer 整片申领）↔ requests_per_piece=管线深度；qBt fastresume 重启采信位图不 recheck ↔ trusted_done 采信跨界片 + 整块子集仍盘验（较 qBt 更严，保十轮 BugC 校验语义） | web 检索 + 本轮 chat 记录 |

### 对账口径
- **测试计数链**：基线 1720P（十轮 handoff）→ 本轮 1723P（+3 新增，零改写零删除），实测 1723 自洽。
- **根因闭环**：①进度长平台 = 请求铺开调度（管线 64 ÷ requests_per_piece 4 = 16 片均匀填充）→ 整片优先申领；②做种重启降级 = 盘上校验不可验子集（未选区字节从未落盘）→ trusted_done 位图采信 + seeding 门控。两条根因链均在 e2e 中以旧代码复现（红）新代码消除（绿）。
- **qBt 对齐点**：prefer whole pieces ↔ 整片申领；fastresume 位图重启 ↔ trusted_done；recheck 以盘为准 ↔ recheck_all 路径保持盘验（跨界片重下有意保留）。

### 待办与待批（未决项）
- 无 blocked。操作者两项缺陷指令全部落地并以红转绿测试锁定。
- 提示（非本轮域）：①**操作者实机复测建议**：a) 磁力多文件部分勾选任务从 0 开始下载，观察进度条应在首片完成（秒级）后逐片平滑递增，不再长时间 0% 突跳；b) 该任务下载完进入做种中 100% 后按 q 退出 → 重启 ezr → 应显示「校验中」数秒后回「做种中」100%，并发面板无下载流量（做种不重下）；c) 修改窗口文件进度应保持 100%（十轮 BugF 语义沿袭）；②规格面同步归 specifier 轮（沿袭项 + 本轮两项登记值）；③QA fixture 可执行化归 QA 轮；④live 三件套 #[ignore] 沿袭，实网复测以操作者实机为准。

### 移交建议
- 本轮改动集中在 `bt/engine/mod.rs`（预填采信分支 + 3 测试）、`model/config.rs`（调度默认值）、`app/bt_dialog.rs`（spec 接线）。操作者确认后可选择：**six-pack/QA**（fixture 可执行化 + 本轮两场景回归）、specifier（规格面同步：本轮登记项锁值）或 cleaner/architect/hardender 常规加固链。

By coder.
