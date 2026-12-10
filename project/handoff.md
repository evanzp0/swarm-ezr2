# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/specifier（20261210 遗留清理轮）——规格就绪待批**
> 路径：specifier（本轮）✓ → coder → cleaner → architect →（hardender 可选，按需显式 begin）→ QA → Done（前轮链条 specifier→coder→cleaner→architect→hardender→QA 已于 20261210 终验收口；本轮为收口后新一轮起点）
> 会话：six-pack-specifier-20261210-leftover-cleanup（上游交接 = handoff.md 历史总账；操作者 chat 指令：执行 six-pack/specifier 清理本角色可处理的遗留和待办——规格类项（④ 单流降级感知热切、D91/D95 恢复、小盒滚动条）把裁决写进 mission.md/规格，自主决策不应有待办遗留，串行前台）
> 环境：**RUSTUP_TOOLCHAIN=nightly-2026-12-07**（rustc 1.102.0-nightly d25cb0721，rsproxy 装机，沙箱重建与上游交接精确对齐）；APS = babashka 1.12.196（~/.local/bin 新装，ghfast 镜像）+ APS 仓 `.tools/Acceptance-Pipeline-Specification`（本轮 clone）；RAG 索引 `.work/rag`（245 文件/2390 分块，本轮重建+两轮增量）；度量件（cargo-llvm-cov/PMD CPD/python harness 依赖）位置沿 20261210 QA 轮登记
> 任务定性 = 规格类遗留销项轮：三项裁决（D108/D109/D118）+ 同类脱节追认（PC-05/DE-04~07）落 mission/phase/features/qa 四层；**产品零改动**（D118 追认轮）；D108 引擎面归下一 coder 轮、D109 三用例 runner 可执行化归下一 QA/coder 轮

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 MDM 移植 + BT 引擎 + TUI）。需求权威 = `mission.md`（v1.73）+ `mission/phase-01.md` + `mission/phase-02.md` + `mission/phase-05.md`；**ezr 不做旧版本兼容（操作者钦定沿袭）**。
- 前轮链条（20261210 终验收口）：specifier → coder → cleaner → architect → hardender（20261209 可选节点）→ QA 全绿——bin 1527P/0F + g_live 1093P/0F + 工具 bin 全 0F + 双端 clippy 0 + CRAP 103 恒等 + DRY 276 组恒等 + 22 套件全 P + BT 互操作三方 SHA-256 一致 PASS（终验轮登记 S 三处见下）。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| （历轮至 hardender） | 规格三层 + 产品端实现 + 多轮 bug 修复 + Cookies 盒/引擎归一 + 对话框滚动条状态机 + demo 同构 + 行为不变清理 + 16 加固测试 | 已交付（历轮 handoff 归档） | hardender 交接：bin 1525P/0F + g_live 1091P/0F + 双端 clippy 0 + CRAP 103 + CPD 276 组恒等 |
| QA（20261210 终验轮） | 最终独立验证全 battery + 轮内最小缺陷修复（产品 2 处 + 套件 5 处）+ 22 套件全绿收口 + BT 互操作 PASS | 已交付 | bin **1527P/0F** + g_live **1093P/0F** + 工具 bin 42/9/21 全 0F + 22 套件全 P 0F + CRAP/DRY 恒等 + swarm_e2e PASS |
| **specifier（本轮，20261210 遗留清理轮）** | 三项规格裁决（D108 单流端点热切感知 / D109 退役留空场景收口 / D118 小盒滚动条量化口径）+ mission/phase/features/qa 四层同步 + 规格文档陈旧行修正 + 经验沉淀 | 已交付，规格就绪待批 | APS parser+dry-check 5 文件 0 findings；RAG 索引增量刷新+抽检命中；残留旧口径 rg 自查零残留（现行断言行）；产品零改动（不适用回归） |

### 遗留受限项（当前有效）
- **规格类遗留全部销项**：④ 单流降级感知热切（D108 规格）、HT-12/13b 永久 S（D109 恢复可执行）、小盒滚动条量化（D118 规格化）、PC-05/DE-04~07 文档脱节（D109③ 追认同步）。
- **登记 S 收窄为 2 处（均为环境受限、带失效条件，非欠账）**：AL-07 黑名单三面过滤（fixture 无法在 192.0.2.x TEST-NET 发起真实连接）；⑰ HT-10 稀疏预分配 du 判据（本沙箱文件系统不支持稀疏 du≈名义）。
- **沿袭登记（非待办、非规格类）**：ezr-proxy handle_socks5 写误臂 4 行（cov 地板 0.962——coder/cleaner 域）；demo 955 存活（hardender 范围裁决，回补触发已登记）；CRAP 103 登记口径沿袭（沙箱测量熵 ±1 位注记沿袭）。
- **runner 可执行化移交面（移交 coder/QA）**：suite_http_turbo.py 的 QA-HT-12/13b 仍 skip 记 S（退役注记待拆）+ QA-HT-21 未实现——三用例重写按 qa/13 v1.7 用例行执行，fixture 需新增 chunked 无长度应答、同 URL 运行期模式切换（Range ↔ 忽略 Range）、双 HTTP 代理三能力；D108 引擎实现（single_stream 端点感知）见移交建议。
- **D109③ 追认面（无需产品/runner 改动）**：PC-05 与 DE-04~07 的 runner 已是现行实现（v1.66），本轮仅规格/文档层追认对齐。
- 本轮无 blocked 事项。

### 实现定义值登记（累计覆盖为最新全量）
- **D83–D117 沿袭全部有效**（退役态逐条见 phase-05 §11/phase-01 D 表原文）；本轮新增 **D108（phase-05：单流降级端点热切感知）、D109（phase-05：退役留空场景收口）、D118（phase-01：小盒滚动条几何与量化口径）**——源裁决可回退，操作者否决 = 以裁决文本 begin six-pack/specifier（沿 handoff 待批先例）。

## 二、当前产出情况

### 本会话产物清单
1. **mission.md v1.73**：v1.73 遗留清理轮注记（三项裁决 + 同类脱节修正 + 移交面）+ 标题版本补齐（v1.71 → v1.73，v1.72 滞后一并修正）。
2. **mission/phase-05.md v1.7**：v1.7 修订注 + FR-05-12 增补第四臂「单流降级端点热切感知」（D108：在传响应体弃旧换新 + 跳过已落盘前缀续写，跳过字节不落盘不付限速不计速度）+ §11 新增 D108/D109 + 沿袭注更新。
3. **mission/phase-01.md v1.61**：v1.61 修订注（小盒滚动条几何追认 + 量化口径钉死）+ FR-01-120/D111/D112 行内注记 + §D 表新增 D118。
4. **features/13-http-turbo.feature v1.7**：场景 12 恢复重填（无长度单流下载与暂停重启，FR-05-12 第一臂）+ 场景 13b 恢复重填（恢复遇 norange 不可保收口 → 删台账单流重启）+ 场景 21 新增（单流降级端点热切感知）+ 场景清单/v1.7 修订注。
5. **features/01-add-task.feature v1.53**：场景 01/20/22 几何链 74×19、Cookies 盒外框 6 行可视 4 行、track_len=2 量化口径、粘贴步距 4 行恰满无滚动条 + 5 行出现可交互。
6. **features/03-modify-task.feature v1.41**：场景 01/11 几何链 74×17 + v1.41 同步注（含 13-http-turbo-21 单流热切臂交叉引用）。
7. **features/01-persistence-config.feature**：场景 05 恢复重填（min_split_kib 两轮合法值接受探针，随 runner v1.66 追认）。
8. **features/01-download-engine.feature**：场景 04/05/06/07 恢复重填（动态分段标签/完成行/无连接级明细+待命移除/覆叠容差续传四口径，随 runner v1.66 追认）+ v1.7 修订注。
9. **qa/13-http-turbo-qa.md v1.7**：头部同步注 + 环境前置 fixture 三能力（chunked 无长度/同 URL 模式切换/双 HTTP 代理）+ chunked-8m.bin 文件族 + QA-HT-12/13b 用例行恢复重填 + QA-HT-21 新增（23 用例）+ 通过准则新增无长度/不可保收口/单流热切三条判据 + 关联回归更新。
10. **qa/01-add-task-qa.md v1.53**：QA-01-01/18/22 几何链修正（74×13/74×18 陈旧正文行）+ 头部 v1.53 注记。
11. **qa/03-modify-task-qa.md v1.41**：QA-MT-01/11 几何链修正（74×11/74×16 陈旧正文行）+ 头部 v1.41 注记。
12. **qa/12-reload-config-qa.md**：QA-RC-07/QA-RC-08 用例表正文行随 v1.65/D97① 修正（block_size_http → min_split_kib；throttle_burst_secs → upload_read_concurrency）+ 头部 v1.7 同步注。
13. **qa/01-persistence-config-qa.md / qa/01-download-engine-qa.md**：QA-PC-05 行恢复（min_split_kib 两轮探针）+ QA-DE-04~07 行恢复（动态分段四口径）+ 头部注记。
14. **notes/architecture.md + notes/INDEX.md**：三条经验（单流热切跳过前缀与限速计费语义；规格「头部注记已同步 ≠ 正文行已改」逐行 rg 收口纪律；退役留空 slot 恢复选内容判别法）。

### 验证证据
| 验证项 | 结果 | 命令（cwd = swarm 根，可复现） |
|---|---|---|
| APS gherkin parser + IR dry-checker | **5 文件全过（0 findings）**：13-http-turbo / 01-add-task / 03-modify-task / 01-persistence-config / 01-download-engine | `export PATH="$HOME/.local/bin:$PATH"; (cd .tools/Acceptance-Pipeline-Specification && bb gherkin-parser <abs feature> .work/tmp/<stem>.json && bb gherkin-ir-dry-checker .work/tmp/<stem>.json .work/tmp/<stem>.dry.json)` |
| RAG 索引 | 245 文件 / 2390 分块增量刷新；抽检「单流降级端点热切」BM25 首位命中 phase-05 FR-05-12 v1.7 新条款 | `bin/rag/rag index project --types md,feature,py,rs`、`bin/rag/rag search "单流降级端点热切" --top 3` |
| 残留旧口径 rg 自查 | **零残留**：现行断言行无 74×13/74×16/74×18（命中均为修订链历史表述）；qa 正文无退役键现行值；「留空不重排」仅存于计划内缓办（07-add-bt-07 = D53 磁力链 phase-03）与功能整体移除销案注记（05-ui-pieces-08、01-tui-display-04/14/16） | `rg -n "74×13\|74×16\|74×18" project/features project/qa`、`rg -ln "留空不重排" project/features project/qa`、`rg -n "block_size_http = 1 MB\|throttle_burst_secs = 0.5" project/qa` |
| 产品端回归 | 本轮产品零改动（D118 追认轮；D108 实现归下一 coder 轮）——不适用，基线沿 QA 终验轮 bin 1527P/0F | — |

### 对账口径
- qa/13 用例数 22 → **23**（+QA-HT-21）；QA-HT-12/13b 由「退役记 S」恢复为可执行——套件登记 S 由 3 处（AL-07/HT-10/HT-12/13b）减至 **2 处**（AL-07/HT-10，均环境受限带失效条件）。
- 退役留空场景：features/13 场景 12/13b、features/01-persistence-config 场景 05、features/01-download-engine 场景 04/05/06/07 共 **7 处 → 0 处**（全部恢复可执行或追认可执行）。
- 规格文档陈旧行修正：qa/01（3 行）、qa/03（3 处）、qa/12（2 行）、qa/01-persistence（1 行）、qa/01-download-engine（4 行 + 头部）、features/01-add-task（1 处现行断言）。
- D 值：phase-05 至 D109（本轮 +2）、phase-01 至 D118（本轮 +1）。

### 待办与待批（未决项）
- **无待批**。三项裁决（D108/D109/D118）按操作者「根据设计合理性为原则，自主决策，不应有待办和遗留」授权落定，登记可回退（否决 = 以裁决文本 begin six-pack/specifier）。
- Inversion 受限项（沿袭登记）：chat 选择题面板不可用（IM 通道）——操作者指令文本 + 自主决策授权即阶段 1 答案；阶段 2 无遗留歧义未触发；合成确认闸门按同授权视同通过（沿 v1.70/v1.72 先例）。

### 移交建议
- **下一角色 = six-pack/coder**（宪法建议链，是否续跑由操作者显式决定，不自动流转）：唯一产品改动面 = **D108 单流降级端点热切感知**——run_single/single_stream 路径感知端点变更（Reconfigure watch 已在 run_single 分发，tuners.apply 后 single_stream 未观测）：在传响应体弃置 → 以新端点重发完整 GET → 跳过已落盘前缀（single_pos 口径）续写；跳过字节不付限速不计速度；重发经既有请求面（identity_get 装配点，Cookie 同源）；重发失败 = 任务级失败 auto_retry 接管。验收 = features/13 场景 21 + qa/13 QA-HT-21 + 既有全量回归不回退（bin 1527P/0F 基线）。
- **QA/coder 轮连带面**：suite_http_turbo.py 重写 QA-HT-12/13b/21 三用例（拆除 skip 记 S 的退役注记）+ fixture 三能力（chunked 无长度应答 / 同 URL 运行期 Range 模式切换 / 双 HTTP 代理，01-throttle-proxy 代理 fixture 能力族可复用）；DE-04~07/PC-05 的 runner 已是现行实现，无需改动。
- 如操作者只需规格交付（本轮任务「把裁决写进 mission.md/规格」已完成），可直接验收本归档包；D108 引擎实现与 QA 可执行化是否续跑由操作者决定。
