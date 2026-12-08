# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/specifier（20261208，操作者 UI 修订轮——mission v1.70：LT 零速 dash + 修改 BT 对话框下载进度列 + 按钮映射漂移修复，demo 同构落地）——已完成**
> 路径：specifier ✓ → coder ✓ → cleaner ✓ → architect ✓ → hardender ✓ → QA ✓ → coder（修改任务三 bug 修复轮）✓ → coder（BT 勾选分块视图修复轮）✓ → coder（HTTP 并发热调收敛轮）✓ → cleaner（chunk_done 收敛轮）✓ → architect（遗留清理轮）✓ → architect（测试基建迁移轮）✓ → hardender（20261205 变异加固轮）✓ → hardender（20261206 遗留清理轮）✓ → hardender（20261207 补杀收敛轮）✓ → hardender（四件套执行层重建轮）✓ → specifier（遗留项收口轮）✓ → specifier（mission 修订注记结案轮）✓ → hardender（⑯ 销项轮）✓ → QA（runner 构建 + 终验轮）✓ → QA（⑱⑲ 裁决轮）✓ → **specifier（本轮，v1.70 UI 修订轮）** ✓
> 会话：six-pack-specifier-20261208-ui-revision（上游交接 = handoff.md 历史总账 + 操作者指令「① http/bt 任务列表下载速度为 0 时 LT 显示 '-'；② BT 修改窗口 tree panel 末列新增『下载进度』；③ ezr-demo 实现上述 UI 与交互 + 修复 BT 修改窗口『取消』按钮失效 bug 并排查 http 修改窗口同病」；会话中途中断后由操作者指令「排查原因然后继续，刚才执行到：PTY 验证脚本前先看 MiniTerm harness 的网格语义」续跑）
> 环境：stable 1.100.1（沙箱回收后 rustup 默认工具链；ezr-demo 无 toolchain 钉定，构建/单测/clippy 全部 stable 通道验证；产品端 ezr 的 nightly 钉定归 coder 轮环境）
> 本轮任务定性：specifier 会话按操作者显式指令直接落地 ezr-demo（历轮先例：demo 源码 + docs 设计规范 + PTY 验证 + 规格/QA/mission 同步），**产品端 ezr 实现归下一 coder 轮**。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 + BT 引擎 + TUI）。需求权威 = `mission.md`（**v1.70**）+ `mission/phase-05.md`（v1.6）+ `mission/phase-02.md`（**v1.26**）+ `mission/phase-01.md`（v1.59）；ezr 不做旧版本兼容（操作者钦定沿袭）。
- 本轮新增需求三层归位：FR-02-38 v1.23（LT 零速 dash，D108）、FR-02-03 v1.17（修改 BT 对话框文件树「下载进度」列，D109）、D110（按钮命中映射 demo 漂移修复，规格语义零改动）。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| （历轮至 QA ⑱⑲ 裁决轮） | 规格三层 + 产品端实现 + 四轮 bug 修复 + 测试基建迁移 + 变异加固（263 体差分）+ runner 交付 + ⑱⑲ 规格表述收口 | 已交付（历轮 handoff 归档） | bin 1445P/0F + clippy 0 + 软变异 352/352/0/0 + 13 套件 18P + 2S |
| **specifier（本轮，20261208）** | ① mission.md v1.70 + phase-02 v1.26（FR-02-38 v1.23 / FR-02-03 v1.17 / D108–D110 登记）；② features/09-bt-engine v1.56（场景 21 LT dash）+ features/01-tui-display v1.53（场景 02 HTTP 臂）+ features/08-modify-bt v1.53（场景 14 新增 + D110 注记）+ features/07-add-bt v1.53 注记（添加框不渲染列）；③ qa/09 v1.56 + qa/01 v1.53 + qa/08 v1.53（QA-MB-14 新增）+ qa/07 注记；④ ezr-demo 同构落地（ui/list.rs 两臂 LT dash + ui/tree.rs/ui/dialogs.rs/app/dialog.rs 进度列 + app/dialogs.rs 按钮映射 + ui_v170_tests 单测 4 项）；⑤ docs 设计规范 v1.70（头部注 + §5.2/§6.9/§6.10）+ README 变更记录 49；⑥ PTY scripts/verify_v170.py（30 项） | 已交付 | demo 单测 **95P/0F** + clippy 0 + fmt clean；PTY verify_v170 **30/30** + 回归 v153/v167/v168 全过（v166 5 项失败 = v1.67 改判后历史遗留，基线对比确证与本轮无关） |

### 遗留受限项（当前有效）
- **② CPD 存量口径（沿袭）**：rust 252 组（download.rs↔flow.rs 1 组 MDM 期存量）+ python 68 组与基线一致；本轮修订面（demo 源码/规格/QA）不在 CPD 扫描语义面（产品 ezr 树零改动）。
- **④ 单流降级路径不感知代理热切（沿袭登记）**：不变，实际影响面 ≈ 0。
- **⑦ supervise comp=9 / worker 退场区 CRAP（沿袭登记）**：产品树零改动，证据沿袭。
- **⑰ HT-10 稀疏 S（沿袭登记）**：口径不变（沙箱 fs 规格内回退链）。
- **NEW：verify_v166.py 断言过期（登记性）**：5 项失败（A2/A4/B1/D1/E1）= v1.67 轮 min_split 默认 12→1024 改判后 v166 脚本仍断言「块大小 12 KiB」形态；本轮以 git stash 基线对比确证改动前即失败、与本轮改动面无关。该脚本已过期（v1.67 起不再作回归载体），后续轮回归载体 = v167/v168/v170 + verify_ezr；是否重写 v166 归操作者裁量（S 级，不阻塞）。
- 已销项归档：历轮各项（见归档包 handoff）；本轮无新增 blocked 事项。

### 实现定义值登记（累计覆盖为最新全量）
- **D108（本轮，可回退）**：LT 零速 dash 显示口径 = 按**显示层**判定（fmt_speed 显示为 "0 B/s" 即 dash，覆盖速度恰 0 与微小速度取整为 0 两形态；不按原始 f64 比较——0.4 B/s 与 0.0 同臂）。
- **D109（本轮，可回退）**：①添加对话框不渲染进度列（无任务进度语义，progress = None 不占宽度）；②列值 = 磁盘态（打开时 downloaded 分配，对话框内勾选编辑不影响，确认后才按新勾选集落盘）；③分配基准 = downloaded 按**打开时**选中文件序依次灌满（每文件灌满其 size 再灌下一文件）；④未选文件恒 0（FR-02-19 未选不落盘），灌满选中文件后不溢出未选文件；⑤目录行 = 子树文件已下载合计 ÷ 子树大小合计；⑥progress 列宽 6（"100.0%"）、与尺寸列 2 列间隔、样式随尺寸列 DIM 族；任一行携带进度即整列渲染。
- **D110（本轮，可回退）**：按钮命中映射以**渲染 idx 为准**（添加 9 立即下载/10 仅添加/11 取消；修改 7 确定/8 取消）——激活映射与之同源对齐；HTTP 添加（7/8/9）与修改（5/6）映射同源核证无同病；产品端映射已是现行焦点表，本轮属 demo 侧漂移修复。
- D95–D107 沿袭有效（操作者否决窗口开放）。

## 二、当前产出情况

### 本会话产物清单（20261208 UI 修订轮）
1. **ezr-demo 源码（6 文件）**：ui/list.rs（两臂 LT 零速 dash——显示口径判定 + dash 臂注释）、ui/tree.rs（TreeRow.progress 字段 + 行尾右对齐百分比列渲染 + 名称预算让位）、ui/dialogs.rs（修改对话框树行携带列值：文件行/目录行聚合 + 添加框 progress=None）、app/dialog.rs（bt_prog_files 快照字段 + bt_progress_map 分配函数）、app/dialogs.rs（dlg_activate_add_bt 9/10/11 + dlg_activate_modify_bt 7/8 同源对齐）、ui/mod.rs（ui_v170_tests 单测 4 项，模块名由 ui_v169_tests 更名对齐轮次）。
2. **PTY scripts/verify_v170.py（新增）**：A 臂 LT 零速 dash 两臂拨号窗实证（11 项：BT/HTTP 基线 + 零速 dash + 无 --:-- + 回时长不粘滞）+ B 臂进度列（修改框行尾百分比/100.0%/非 100%/勾选列在位 + 添加框无列 11 项）+ C/D 臂按钮映射鼠标点击（取消=关窗、确定=确认链 toast、HTTP 同病排查 8 项），30 项全过。脚本含本轮 harness 坐标空间修正（raw_rows 定位/取值断言/双向导航/腾槽编排——经验已沉淀 notes/testing.md）。
3. **docs 设计规范**：头部 v1.70 修订注（D108–D110 四段）+ §5.2 两臂 LT dash 口径 + §6.9 按钮焦点 9/10/11 对齐与进度列归属说明 + §6.10 进度列规格与焦点表修正（0 文件树/1 并发/2·3 限速/4 代理/5 按顺序下载/6 trackers/7·8 按钮，陈旧 4·5/6·7 引用清退）。
4. **规格面**：features/09-bt-engine v1.56（v1.56 修订注 + 场景 21 LT dash 判据）、features/01-tui-display v1.53（v1.53 修订注 + 场景 02 表格行注记）、features/08-modify-bt v1.53（v1.53 修订注 + 场景清单 14 行 + 场景 14 新增）、features/07-add-bt v1.53 注记（不渲染列同源口径）。
5. **QA 面**：qa/09-bt-engine-qa v1.56（QA-BE-21 注记）、qa/01-tui-display-qa v1.53（QA-TD-02 注记）、qa/08-modify-bt-qa v1.53（QA-MB-14 新增 + 对应规格行 13→14 场景 + D110 注记）、qa/07-add-bt-qa 注记（QA-AB-01 缺席判据）。
6. **mission**：mission.md 标题 v1.70 + v1.70 条目（三需求 + D108–D110 + 归位索引）；mission/phase-02.md v1.26 修订注 + FR-02-03 行内 v1.17 注记 + FR-02-38 行内 v1.23 注记。
7. **README**：变更记录第 49 条（本轮四段）。
8. **经验沉淀**：notes/testing.md 追加「MiniTerm PTY 断言的坐标空间混用三坑 + 零速拨号窗/槽位饿死编排 + 导航定位」（宪法第三章）。

### 验证证据（交接四要素①：本地验证命令清单，按序，cwd = swarm 根，前台串行）
| 序 | 验证项 | 结果 | 命令 |
|---|---|---|---|
| 1 | demo 单测 | 95P/0F | `(cd ezr-demo && cargo test --quiet)` |
| 2 | demo clippy | 0 警告 | `(cd ezr-demo && cargo clippy --quiet --all-targets)` |
| 3 | demo fmt | clean | `(cd ezr-demo && cargo fmt --check)` |
| 4 | release 构建 | 零警告 | `(cd ezr-demo && CARGO_INCREMENTAL=0 cargo build --release --quiet)` |
| 5 | 本轮 PTY | 30/30 | `(cd ezr-demo && python3 scripts/verify_v170.py)` |
| 6 | 回归 v153/v167/v168 | 全过 | `(cd ezr-demo && python3 scripts/verify_vXXX.py)` |
| 7 | v166 基线对比 | 改动前即 5 项失败（历史遗留确证） | git stash → verify_v166 → stash pop |

### 对账口径
- demo 单测 95P = 历轮 91P + 本轮 ui_v170_tests 4 项；无跳过。
- PTY 总账 = v170 30P + v153 全过 + v167 全过 + v168 全过 + v166 5F（过期断言登记，基线确证非本轮引入）。
- 产品端 ezr 树零改动（本轮全部改动面 = ezr-demo + project/{features,qa,mission} + notes）——bin 1445P/0F 等产品证据沿袭 20261207 轮。

### 交接四要素②③④（沿袭口径重申）
- ② 会话运行时产物：/tmp/vv_*.log 回归日志、/tmp/v170-fixture.torrent 会话级临时件，complete 随会话清除；复现命令见验证证据表。
- ③ PTY 验证串行口径：脚本间无并发；单脚本内自带等待/轮询。
- ④ 等价突变体清单沿袭不变（FILTERED 17 = equivalence-filter.json 单源承载；本轮规格语义新增 = D108–D109 判据面，产品树零改动，APS 不适用本轮）。

### 待办与待批（未决项）
- **无**。本轮三项需求 + 附带 bug 修复全部闭环（规格/规格 QA/mission/demo/docs/PTY/单测七层账目齐平）。
- 操作者指令「遗留与待办在 CHAT 详述」的答复：v166 过期断言（登记性，S 级）与 D108–D110 否决窗口（开放）已在上文与 CHAT 答复详述；产品端实现归下一 coder 轮属流程正常移交非待办。

### 移交建议
- **产品端 ezr 实现归下一 coder 轮**（沿 v1.53+ 先例）：LT 零速 dash（产品 task_lines 同构——注意 D108 显示层口径）+ 修改 BT 对话框文件树「下载进度」列（D109 分配基准/磁盘态口径）+ LT/进度列相关产品单测与 QA runner 断言；按钮映射产品端已是正确焦点表（20261204 轮已修，无需改动）。
- 如续跑新需求：按宪法「不自动流转」，由操作者显式 `bin/swarm begin <工作流>/<角色>` 开新会话（上游交接 = 本 handoff）。
