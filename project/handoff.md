# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/QA（20261210 终验轮）——已完成，工作流完结**
> 路径：specifier ✓ → coder ✓ → cleaner ✓ → architect ✓ → hardender（20261209 可选节点）✓ → **QA（本轮，末位角色）** ✓ → Done
> 会话：six-pack-QA-20261210-final-verify（上游交接 = handoff.md 历史总账；操作者 chat 指令：执行 six-pack/QA、ezr 不需兼容旧版本、串行前台、自主决策无遗留）
> 任务定性 = 最终独立验证轮：全量回归 + CRAP/DRY 度量 + 22 套件 UI 层端到端 + BT 互操作发布检查 + 轮内缺陷最小修复
> 环境：**RUSTUP_TOOLCHAIN=nightly-2026-12-07**（rustc 1.102.0-nightly d25cb0721，rsproxy 装机，与上游交接精确对齐）；度量件 = cargo-llvm-cov 0.9.1（~/.local/bin 预编译）+ PMD CPD 7.29.0（.tools/pmd-bin-7.29.0，java 21）+ python harness 依赖（torf/pyte/libtorrent 2.1.3/bencodepy，阿里云镜像）；前台串行单 worker 口径沿袭

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 + BT 引擎 + TUI）。需求权威 = `mission.md`（v1.71）+ `mission/phase-01.md` + `mission/phase-02.md` + `mission/phase-05.md`；**ezr 不做旧版本兼容（操作者钦定沿袭）**。
- FR-01-120 对话框滚动条交互缺陷三轮已闭环；cleaner 轮行为不变清理；hardender 轮变异加固（20261209，非等价存活率 0）；本轮为末位 QA 终验与工作流收口。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| （历轮至 hardender） | 规格三层 + 产品端实现 + 多轮 bug 修复 + Cookies 盒/引擎归一 + 对话框滚动条状态机 + demo 同构 + 行为不变清理 + 16 加固测试 + 软 Gherkin 全杀 | 已交付（历轮 handoff 归档） | hardender 交接：bin 1525P/0F + g_live 1091P/0F + 双端 clippy 0 + CRAP 103 + CPD 276 组恒等 |
| **QA（本轮，20261210 终验轮）** | 最终独立验证全 battery + 轮内最小缺陷修复（产品 2 处 + 套件 5 处）+ 22 套件全绿收口 + BT 互操作三方对账 PASS + 经验沉淀 | 已交付 | bin **1527P/0F**（+2 契约测试）+ g_live **1093P/0F**（include 同源 +2）+ g_main/g_proxy 2P/1P + 工具 bin 42/9/21 全 0F + 双端 clippy 0/fmt clean + arch_check 15 条全过 + demo 107P/0F + CRAP **103 精确恒等** + DRY **276 组恒等**（1 平移对零净新增）+ 22 套件全 P 0F（登记 S 见遗留项）+ swarm_e2e 三方 SHA-256 一致 PASS |

### 遗留受限项（当前有效）
- **本轮无新增遗留**。沿袭登记（非待办）：ezr-proxy handle_socks5 写误臂 4 行（cov 地板 0.962）；④ 单流降级路径不感知代理热切、⑰ HT-10 稀疏 S 口径不变；6 行 Cookies 盒垂直滚动条 track_len=2 为小盒固有量化非缺陷。
- **登记 S（套件内置环境判据，非欠账）**：AL-07 黑名单三面过滤（fixture 无法在 192.0.2.x TEST-NET 发起真实连接）；HT-10 稀疏预分配 du 判据（本沙箱文件系统不支持稀疏 du≈名义）；HT-12/13b（D91/D95 退役场景留空不重排，qa/13 注记口径）。
- **CRAP 登记口径沿袭**：bin ezr 单目标口径 comp≥7 且 cov<1 的可修点 **103 项（= 历史登记基线 103 精确一致）**——构成 = 进程边界（main.rs/sentinel.rs）、外部协议构造面（bt/webrtc.rs 285 行未覆盖、tracker ws_connect 等需真实 PeerConnection/ws/TLS）、分发/交互核心（REG 类）——均为既定登记类非欠账。集合级逐位恒等不可证（沙箱测量熵 ±1 位：textfield.rs:330 熵位本轮翻回 REG），计数锚与函数锚（webrtc 285 行、mouse.rs:178 REG(cov=1)）逐位恒等。
- **demo 侧范围裁决（沿袭）**：ezr-tui-demo 955 存活为原型夹具范围裁决非缺陷，回补触发已登记。
- 本轮无 blocked 事项。

### 实现定义值登记（累计覆盖为最新全量）
- **D111–D120 沿袭全部有效，本轮零新增零修订**（D111 顺延语义本轮由 enter 路由修复补全实现，契约值不变）。

## 二、当前产出情况

### 本会话产物清单（20261210 终验轮）
1. **产品端最小修复 2 处（QA 轮发现缺陷，与已接受规格一致）**：
   - `src/app/dialog_keys/mod.rs`：`add_dialog_enter`/`modify_dialog_enter` 按钮焦点臂随 D111 顺延移位（add：仅添加 9/取消 10、立即下载落 else 确认；modify：取消 7、确定落 else 确认）——修复「键盘 Enter 立即下载=暂停添加、取消=确认添加、确定=静默关闭」的顺延漏改回归（鼠标路径 dlg_activate_* 已随移不受影响）；新增契约单测 `add_dialog_button_enter_routes`（三钮全臂）+ `modify_dialog_enter_routes` 扩展确定/取消带值生效断言。
   - `src/bt/engine/conn.rs`：`refresh_idle`/`idle_evict_due` 空闲判定改双向流量冻结（cum_up 活动同样刷新）——修复「纯吸血 peer 60s 闲置驱逐必然先于 D67 alive≥120s 封禁窗 → leech 自动封禁（下载态）不可达」的判据冲突；新增契约单测 `upload_served_peer_not_idle_evicted`，原零进账置换测试语义保持。
2. **QA 套件修复 5 处（可执行化与产品 D111 现实对齐）**：
   - `suite_modify_task.py`：MT-09 八站焦点算术（tab×7 环绕回校验 / tab×4 确定钮）+ MT-01 取消臂 tab×7 + `_confirm` 文档串与套件头布局注记更新（D111 八站/11 站）。
   - `suite_add_task.py`：QA-01-18 仅添加钮 tab×8（旧 tab×7 落立即下载、与旧错误路由互消假绿）+ Tab×11 环绕 + 焦点序文档更新。
   - `suite_resume_sidecar.py`：RS-15 瞬态 toast 锚定改 toast-first（先于长泵锚定，SKILL 瞬态纪律）+ 旧任务体量 3MB→8MB 拉开完成覆盖距离。
   - `suite_bt_anti_leech.py`：**7 例误登记 S 破除重写实跑**（7P）——RawPeer fixture 三处帧格式修复（peer_id 21B→20B、bitfield 补 4B 长度前缀、坏块应答 ">IBI"→">IBII"）+ bad_piece 补 UNCHOKE + leech 改合规请求方（只请求宣告过的 piece）+ AL-08 seeder 绑 127.0.0.2 分 IP（黑名单按 IP 去重）+ AL-01/02/03/04/05/08 全部实跑化（AL-07 维持 S：TEST-NET 沙箱不可达）；套件头修复实录注记。
   - `suite_http_turbo.py`：HT-09 「下载中」瞬态锚改三态推进锚（下载中/校验中/已完成计数，QA-DE-16 瞬态纪律大文件版）。
   - `suite_bt_engine.py`：LtPeer 增加 `host=` 参数（默认 127.0.0.1 向后兼容）。
3. **经验沉淀**：`notes/testing.md`（D111 双 bug 互消假绿判别 + RawPeer 帧格式误诊链 + 黑名单按 IP 去重 + 瞬态锚大文件版/做种页签锚）、`notes/architecture.md`（空闲驱逐与 leech 封禁窗判据冲突的修复裁决）、`notes/environment.md`（本轮沙箱重建清单）、`notes/INDEX.md` 补轮次行。
4. **会话运行时资产（不进归档）**：覆盖率 lcov 与 CRAP 快照（.work/tmp/ezr_final.lcov、crap_final.txt）、CPD 双扫描快照（cpd_ws2/cpd_head）、22 套件日志（.work/tmp/qa_suites/）、探针脚本（.work/tmp/probe_*.py）。

### 验证证据
1. **本地验证命令清单（按序，cwd = project/ezr，demo 为 ezr-demo/；前台串行；env = RUSTUP_TOOLCHAIN=nightly-2026-12-07 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0，PATH 含 ~/.cargo/bin 与 ~/.local/bin）**：
   | 序 | 验证项 | 结果 | 命令 |
   |---|---|---|---|
   | 1 | 产品端全量单测（bin） | **1527P/0F**（基线 1525 + 新增契约 2） | `cargo test --bin ezr` |
   | 2 | 集成 hardening_g_live | **1093P/0F**（基线 1091 + include 同源 2） | `cargo test --test hardening_g_live` |
   | 3 | g_main / g_proxy | 2P/0F、1P/0F | `cargo test --test hardening_g_main --test hardening_g_proxy` |
   | 4 | 工具 bin（fixture/proxy/mktorrent） | 42P、9P、21P 全 0F | `cargo test --bin ezr-fixture --bin ezr-proxy --bin ezr-mktorrent` |
   | 5 | 产品端 clippy 全目标 / fmt | 0 警告 / clean | `cargo clippy --all-targets`、`cargo fmt --check` |
   | 6 | 架构边界 | 全部通过 | `bash scripts/arch_check.sh` |
   | 7 | ezr-demo 全量 | **107P/0F** + clippy 0 + fmt clean | `cargo test` / `cargo clippy --all-targets`（cwd = ezr-demo） |
   | 8 | CRAP（bin ezr 单目标登记口径） | 行覆盖 47009/49115；ACTIONABLE **103（= 基线精确恒等）** | `cargo llvm-cov --bin ezr --lcov --output-path <lcov>`（隔离 CARGO_TARGET_DIR、line-tables-only、不带 skip）+ `python3 qa/runners/crap_calc.py <lcov> <src>` |
   | 9 | DRY（PMD CPD `-d src,tests --language rust --minimum-tokens 70`） | 工作区 276 组 = HEAD 276 组，diff = 1 行号平移对（dialog_keys 契约测试插入所致），零净新增 | `pmd cpd` 双扫描（工作区 + `git archive HEAD`） |
   | 10 | **22 份 QA 套件 UI 层端到端（PTY，只走用户可达入口）** | **全 P 0F**：01-add-task 22P、01-config-template 5P、01-download-engine 16P、01-integrity-check 12P、01-persistence-config 14P、01-resume-sidecar 15P、01-retry-backoff 9P、01-slots-queue 15P、01-throttle-proxy 10P（TP-08/09/11/12 注记移交）、01-tui-display 25P、02-named-proxy 全 P、03-modify-task 10P、04-ui-conns 18P、05-ui-pieces 7P、06-cmd-window 8P、07-add-bt 11P/1S、08-modify-bt 5P、09-bt-engine 全 P、10-bt-anti-leech **7P/1S（AL-07）**、11-trackers-window 全 P、12-reload-config 14P、13-http-turbo **19P/3S**（HT-10/12/13b） | `python3 qa/runners/suite_*.py`（长套件经 QA_ONLY 分批） |
   | 11 | BT 互操作发布检查（harness/swarm_e2e） | **PASS**：ezr / libtorrent leecher / payload 三方 SHA-256 一致（HTTP+UDP 双 tracker announce 证据齐备） | `python3 project/harness/swarm_e2e.py --ezr-bin project/ezr/target/release/ezr --payload-mb 4 --timeout 150` |
2. **对账口径**：bin 1525 → 1527（+2 = add_dialog_button_enter_routes + upload_served_peer_not_idle_evicted）；g_live 1091 → 1093（同一契约模块 include! 同源计入，两处差值复算自洽）；demo 107 不变。CRAP 103 → 103 精确恒等（产品改动面由新增契约测试覆盖，textfield.rs:330 熵位翻回 REG 属测量熵，见遗留项注记）；CPD 276 → 276（+1 平移对 = 契约测试行插入，零净新增）。软 Gherkin 变异账（hardender 交付）本轮未重跑——QA 职责边界（SKILL「不负责的内容」条款），交接四要素沿 hardender 轮口径。
3. **合并吸收决策（请 specifier/coder/cleaner/architect/hardender 后续会话合并吸收）**：
   - enter 路由钮位臂必须随按钮顺延同步移位，且以契约单测锁钮位（coder/architect 域；本轮已落地，勿在后续轮重复改动）。
   - 空闲驱逐判定 = 双向流量冻结（hardender/cleaner 域；conn.rs 契约单测已锁，D67 三参未动）。
   - RawPeer fixture 帧格式契约（peer_id 20B、bitframe `>IB` 前缀、piece 应答 `>IBII`、bad_piece 须先 unchoke、leech 合规请求方）与黑名单按 IP 去重事实（共存场景须分 IP）—— specifier 的 qa/10 规程口径维持不变，套件已对齐。
4. **会话运行时产物位置与复现方法（不进工作区产物）**：lcov/CRAP/CPD 快照与套件日志均在 `.work/tmp/`（会话级，随 complete 清除）；复现 = 交接①命令表。
5. **feature 注释块与差分复用注意事项**：沿 hardender 轮口径不变（features/ 字节原样、APS 四件套重建法见 notes/testing.md）。

### 待办与待批（未决项）
- 无。登记 S 三处（AL-07/HT-10/HT-12/13b）均为带失效条件的既定受限项，不构成待办。

### 移交建议
- 本轮为末位 QA 节点，最终独立验证全绿（全量回归 + CRAP/DRY 恒等 + 22 套件 + BT 互操作），**six-pack 流转路径（specifier → coder → cleaner → architect → hardender → QA → Done）已走完，工作流完结**。直接交操作者验收（实测重点：22 套件套件面全 P、CRAP/DRY 恒等、BT 互操作三方对账、D111 键盘语义与反吸血判据两个产品修复的行为核对）。如需新一轮迭代（bug 修复或新需求），按宪法第一章以操作者 chat 输入或既有 handoff 为上游交接开启下一流程。
