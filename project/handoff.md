# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/coder（20261224-2 规格面顺手项消化轮：qa/16 runner docstring 顺手项收口——④臂旧措辞核证销案 + 模块 docstring 规格引用对齐 v1.2，纯文案零行为）**
> 路径：specifier（20261221）✓ → coder（20261222 系列四轮）✓ → specifier（20261222-4）✓ → coder（20261223 门控）✓ → coder（20261223-2 精简）✓ → coder（20261223-3 BT 三项修复）✓ → coder（20261223-4 经验库精简 + 宪法修订）✓ → cleaner（20261223 清理轮）✓ → coder（20261224 bug 修复轮）✓ → specifier（20261224 锁值与遗留收口轮）✓ → specifier（20261224-2 裁决落实）✓ → **coder（本轮 20261224-2 规格面顺手项消化轮）**
> 会话：six-pack-coder-20261224-2（上游交接 = specifier 20261224-2 轮 handoff + 操作者 chat 指令「执行 six-pack/coder，遇到问题在合理和正确的前提下自行决策，解决遗留问题，参考 libtorrent2.1.x 源码」；本轮任务 = 消化移交建议顺手项）
> 环境：新沙箱由操作者从 GitHub `evanzp0/swarm-ezr2` `git clone --depth 1` 原样重建（/home/z/swarm-ezr2，断言几何路径）；rust 1.96.0 stable 经 aliyun 镜像前台装入（布局实测已沉淀 notes/environment.md）；.tools/（bb/APS/libtorrent-ref）不随归档流转且本轮零 cargo/APS 面未重建；顺序执行不并发、全程前台

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 MDM 移植 + BT 引擎 + TUI + libtorrent crate 协议核心）。需求权威 = `mission.md`（v1.87）+ `mission/phase-01.md`（v1.62）+ `phase-02.md`（v1.31）+ `phase-03.md`（v1.10）+ `phase-04.md`（v1.2）+ `phase-05.md`（v1.7）；ezr 不做旧版本兼容（操作者钦定沿袭）。
- ezr-demo：仓内 TUI 界面演示原型（镜像参照物，永久豁免六包各角色，历轮零触碰沿袭）。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| 历轮至 specifier（20261224-2 裁决落实） | 规格三层 + 产品全量实现 + libtorrent crate + 修复族（D151–D183）+ 做种中补选缺陷修复 + 测试 + 批准注记落账（D181–D183 定案生效） | 已交付（归档沿袭） | 上轮口径：fmt 零差异 + clippy 0 + crate 597P/0F/4I + bins 1442P/0F + 集成 g_live 1001P/0F 全绿 |
| **coder（本轮 20261224-2 规格面顺手项消化轮）** | ①qa/16 runner（suite_bep10_fast.py）docstring 顺手项收口：模块 docstring 规格引用 v1.1→v1.2（唯一真实残留）；②第④臂旧「断连」措辞残留核证销案（AST 全量 docstring 提取 + 旧措辞形态全扫——旧措辞已在先前轮次清除，移交待办为陈旧账目）；③notes/environment.md 镜像布局条目增补 aliyun 实测布局（去重并入既有条目） | 已交付（本轮归档） | py_compile 通过 + AST docstring 断言全过（④臂宽容吸收口径在位、否定式断言 3 处完整、「断连（BEP」「连接断开（」旧现役形态零残留）；产品代码零改动、规格条款正文零改动 |

### 遗留受限项（当前有效）
- **已定案验收边界（非待办）**：①QA-PL-02-LOCALNET 本地网段臂 S；②QA-MG-07 demo 演示臂 S（demo 永久豁免）；③demo PTY verify 家族不修；④QA-AB-07 D53 退役留空位；⑤QA-AL-07 TEST-NET 沙箱无可达对端 S；⑥QA-HT-10 稀疏判据 S 兜底；⑦QA-DH-06 采样臂与 DH-03 重宣告二轮臂 S（EZR_TIME_SCALE 注入通道 20261222 已落地，剩余臂沿 20261222 口径）。
- **受限口径登记（当前有效）**：①choker 侧入站待决请求 reject 未实现（spawn-and-forget 结构缺席，登记未来可选面）；②per-request 超时 reaper 未建；③tracker announce 静态候选零拨号观察；④BEP-42 派生侧偏差登记既定接受面（D125② 对照审计注）。
- **沿袭登记（当前有效）**：①18 个文件变异点 >100（模块边界归 architect）；②CRAP comp>6 残余高 comp 点位为异步编排核心（归 architect）；③tracker-pool 15 参调用表重复（结构体化归 architect）；④做种恢复与 recheck_all 路径 announce 串行沿袭；⑤runner 臂覆盖缺口专项（qa/14/15/16/18 立项注）归操作者届时显式启动的 QA/coder 专项轮。
- 本轮无 blocked。QA python 套件（suite_*.py）未跑——纯文案轮零行为改动，按对账口径以文本断言收口（见二）。

### 实现定义值登记
- D151–D183 登记沿袭生效；D181–D183 经操作者 20261224 合成确认裁决定案生效（否决窗口关闭，不可回退），全量登记以 phase-02/03/04/05 各 §3/注记为准：
  - **D181（补选缺口补下的盘上预填口径）**：stale-done 片降级（移出 done + 旧选中文件段自盘读入 partial，子块条目合法）；预填只采信本次勾选变更前已选中文件段（old_selected 门控——新选文件从未经 write_plan 落盘，句柄 set_len 预分配零区不是数据）；请求资格覆盖感知（部分覆盖块重取整块、全覆盖块跳过，inflight_claims 与在途认领分离）；收块先移除重叠条目再合并插入。效果 = 已落盘数据块级不重下、downloaded/逐文件字节全程单调不跳 0（FR-02-03 v1.16④「已落盘数据不重下」的块级实现口径）。
  - **D182（Reconfigure 臂即时进度发射）**：勾选变更处理完即发一帧 BtProgress/BtConns（不等 250ms 节流窗，节流窗口径本身不变）——确认后任务列表立即反映 total/完成度重算（与「状态列即时翻转」同族，进度/状态同帧呈现）。
  - **D183（勾选变更后 Interested 重发）**：对 has 含缺口 piece（covered 且未 done）的既有连接重发 Interested 再泵请求（lt 2.1.3 torrent::peer_is_interesting → peer_connection::send_interested L3949 → request_a_block 同源链）——Have/Unchoke 事件驱动的 interest 评估不感知选集变化，缺此臂补下静默卡死（对端 choke 状态无关）。

## 二、当前产出情况

### 本会话产物清单
1. **project/qa/runners/suite_bep10_fast.py**：模块 docstring 规格引用 `qa/16-bep10-fast-qa.md v1.1` → `v1.2`（对齐现行版本，纯文案）；第④臂 docstring 与全部断言文本核证为宽容吸收现行口径（无改动——移交待办所述旧措辞残留经 AST 全量核验不存在，属陈旧账目）。
2. **project/notes/environment.md**：「镜像布局差异」条目增补 aliyun 实测布局（DIST_SERVER 带 `/rustup` 层 + UPDATE_ROOT 带 `/rustup/rustup` 双层，rustup-init 双层路径，单层 404 属布局陷阱），去重并入既有条目。
3. `project/handoff.md`：本文件。

### 验证证据
| 验证项 | 结果 | 命令（可复现） |
|---|---|---|
| 语法完整性 | py_compile 通过 | `python3 -m py_compile project/qa/runners/suite_bep10_fast.py` |
| docstring 断言 | 模块 docstring 引用 v1.2；`_case_4` docstring ④臂 =「宽容吸收 + 连接保持」；旧现役措辞（「断连（BEP」「连接断开（」）零残留；否定式断言 3 处完整 | AST 脚本断言（.work/tmp 执行，随会话清理） |
| 旧措辞形态全扫 | runner + fixture + features/16 + qa/16 全量 grep，非否定式旧口径零命中（features/16 与 qa/16 内「断连」命中均为修订注中的退役记载，属规格正文） | `grep -n "断连（BEP\|连接断开（" project/qa/runners/suite_bep10_fast.py` → 空 |
| 改动面核验 | git diff = 2 文件各 1 行（runner docstring 1 行 + notes 条目 1 行），无意外改动 | `git diff --stat` |
| 环境笔记纪律 | notes 全部文件 ≤500 行（最大 173）；environment.md 66 行无内嵌裁决史/括注；CONSTITUTION.md 第三章第 5 条「环境笔记与行数纪律」在位 | `wc -l project/notes/*.md` + `grep -n "环境笔记与行数纪律" CONSTITUTION.md` |

### 对账口径
- 本轮为纯文案收口轮：产品代码零改动、规格条款正文零改动（runner docstring 1 行 + notes 1 行）；测试基线数字沿上轮口径不变（crate 597P / bins 1442P / g_live 1001P；QA 套件 6P/0F/0S 口径不变——docstring 为惰性文本，py_compile + AST 断言足以收口，实跑不改变结论，工程上不重烧全套件）。
- features/08 mutation-stamp manifest 待下一次 Gherkin 变异轮自刷新（沿 v1.55/v1.56 先例，护栏不手工编辑）。

### 待办与待批（未决项）
- **本轮销案**：上轮待办②「qa/16 runner docstring 第④臂残留旧『断连』措辞」——经 AST 全量核验该残留已在先前轮次清除（代码断言与 docstring 均为宽容吸收现行口径），本轮以唯一真实残留（模块 docstring 版本引用 v1.1）收口，销案。
- **下游待办（沿袭，均非本轮范围）**：①QA-BE 家族对「做种中补选共享片文件」场景的 QA 判据核对 + QA-MB-10 runner 断言同步（QA 轮）；②runner 臂覆盖缺口专项（qa/14/15/16/18 立项注）归操作者届时显式启动的 QA/coder 专项轮——qa/16 的 EF-05 issue_requests 门控臂已由 20261223 门控轮承载，qa/14/15/18 立项注专项轮仍未启动；③qa/16 runner docstring 内「（runner 臂专项轮 20261222）」「立项注（specifier 20261221）」等历史注记属叙事性内容，是否按源文件精简纪律清理归 cleaner 轮裁决（本轮零注释纪律约束下不新增不扩散，既有文本未动）。
- 无 blocked、无待批。

### 移交建议
- 按 SKILL 移交建议：**下一步运行 `six-pack/cleaner`**（本轮产物面干净、遗留仅沿袭项）；或由操作者显式启动 `six-pack/QA`（下游待办①）或 qa/14/15/18 runner 臂专项轮（下游待办②，需操作者显式立项启动）。

By coder.
