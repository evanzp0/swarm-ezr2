# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/specifier（20261224-2 裁决落实轮：操作者 chat 裁决——D181–D183 锁值注记、FR-02-03 v1.20、FR-03-04② 引导措辞修订「准确」→ 批准注记落账、否决窗口关闭定案生效）**
> 路径：specifier（20261221）✓ → coder（20261222 系列四轮）✓ → specifier（20261222-4）✓ → coder（20261223 门控）✓ → coder（20261223-2 精简）✓ → coder（20261223-3 BT 三项修复）✓ → coder（20261223-4 经验库精简 + 宪法修订）✓ → cleaner（20261223 清理轮）✓ → coder（20261224 bug 修复轮）✓ → specifier（20261224 锁值与遗留收口轮）✓ → **specifier（本轮 20261224-2 裁决落实）**
> 会话：six-pack-specifier-20261224-2（上游交接 = specifier 轮 handoff + 操作者 chat 裁决；本轮任务 = 批准注记落账——已收口）
> 环境：工作区曾被沙箱执行器回收清空（环境笔记已登记风险形态），从持久区归档 `/home/z/my-project/download/swarm-20261224-081730-six-pack-specifier.tar.gz`（md5 0b82e1fe… 与交付时一致）原样重建 `/home/z/swarm-ezr2` 后续跑——归档即时复制持久区纪律生效实证；.tools/（bb/APS/libtorrent-ref）不随归档流转，本轮零 cargo/APS 面未重建；顺序执行不并发、全程前台

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 MDM 移植 + BT 引擎 + TUI + libtorrent crate 协议核心）。需求权威 = `mission.md`（v1.87）+ `mission/phase-01.md`（v1.62）+ `phase-02.md`（v1.31）+ `phase-03.md`（v1.10）+ `phase-04.md`（v1.2）+ `phase-05.md`（v1.7）；ezr 不做旧版本兼容（操作者钦定沿袭）。
- ezr-demo：仓内 TUI 界面演示原型（镜像参照物，永久豁免六包各角色，历轮零触碰沿袭）。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| 历轮至 coder（20261224 bug 修复轮） | 规格三层 + 产品全量实现 + libtorrent crate + 修复族（D151–D180）+ 做种中补选缺陷修复（应用层磁盘感知重算 + 引擎层缺口补下五件套）+ 测试 +6 + 宪法修订 | 已交付（归档沿袭） | 上轮口径：fmt 零差异 + clippy 0 + crate 597P/0F/4I + bins 1442P/0F + 集成 g_live 1001P/0F 全绿 |
| specifier（20261224 锁值与遗留收口轮） | ①D181–D183 锁值入规格（phase-02 v1.31 + FR-02-03 v1.20）；②QA-DH-01 引导措辞三层修订（phase-03 v1.10 + features/14 v1.3 + qa/14 v1.2）；③QA-EF-05 立项注销案核证 + phase-02 标题版本行陈旧修正；④handoff 重写 | 已交付（归档 + 操作者合成确认裁决） | APS dry-check 双 feature 相对 git HEAD 基线零新增（08：103→101、14：16→16，step occurrences 109/44 不变）；产品代码零改动 |
| **specifier（本轮 20261224-2 裁决落实）** | 批准注记落账三处（phase-02 v1.31 注记尾 / phase-03 v1.10 注记尾 / mission.md v1.87 注记尾）+ handoff 重写 | 已交付（本轮归档） | 三项裁决定案生效；语义零变更不递增版本号（沿 v1.80 先例）；产品代码零改动 |

### 遗留受限项（当前有效）
- **已定案验收边界（非待办）**：①QA-PL-02-LOCALNET 本地网段臂 S；②QA-MG-07 demo 演示臂 S（demo 永久豁免）；③demo PTY verify 家族不修；④QA-AB-07 D53 退役留空位；⑤QA-AL-07 TEST-NET 沙箱无可达对端 S；⑥QA-HT-10 稀疏判据 S 兜底；⑦QA-DH-06 采样臂与 DH-03 重宣告二轮臂 S（EZR_TIME_SCALE 注入通道 20261222 已落地，剩余臂沿 20261222 口径）。
- **受限口径登记（当前有效）**：①choker 侧入站待决请求 reject 未实现（spawn-and-forget 结构缺席，登记未来可选面）；②per-request 超时 reaper 未建；③tracker announce 静态候选零拨号观察；④BEP-42 派生侧偏差登记既定接受面（D125② 对照审计注）。
- **沿袭登记（当前有效）**：①18 个文件变异点 >100（模块边界归 architect）；②CRAP comp>6 残余高 comp 点位为异步编排核心（归 architect）；③tracker-pool 15 参调用表重复（结构体化归 architect）；④做种恢复与 recheck_all 路径 announce 串行沿袭；⑤runner 臂覆盖缺口专项（qa/14/15/16/18 立项注）归操作者届时显式启动的 QA/coder 专项轮——原⑤「QA-EF-05 立项注回填归 specifier 轮」经 20261224 轮核证已由 20261222-4 轮回填承载（qa/16 v1.2 判据列 + features/16 v1.3 场景 05 双锚在位），销案。
- 本轮无 blocked。QA python 套件（suite_*.py）未跑——specifier 职责边界外（QA 轮执行）。

### 实现定义值登记
- D151–D183 登记沿袭生效；**D181–D183 经操作者 20261224 合成确认裁决定案生效（否决窗口关闭，不可回退）**，全量登记以 phase-02/03/04/05 各 §3/注记为准：
  - **D181（补选缺口补下的盘上预填口径）**：stale-done 片降级（移出 done + 旧选中文件段自盘读入 partial，子块条目合法）；预填只采信本次勾选变更前已选中文件段（old_selected 门控——新选文件从未经 write_plan 落盘，句柄 set_len 预分配零区不是数据）；请求资格覆盖感知（部分覆盖块重取整块、全覆盖块跳过，inflight_claims 与在途认领分离）；收块先移除重叠条目再合并插入。效果 = 已落盘数据块级不重下、downloaded/逐文件字节全程单调不跳 0（FR-02-03 v1.16④「已落盘数据不重下」的块级实现口径）。
  - **D182（Reconfigure 臂即时进度发射）**：勾选变更处理完即发一帧 BtProgress/BtConns（不等 250ms 节流窗，节流窗口径本身不变）——确认后任务列表立即反映 total/完成度重算（与「状态列即时翻转」同族，进度/状态同帧呈现）。
  - **D183（勾选变更后 Interested 重发）**：对 has 含缺口 piece（covered 且未 done）的既有连接重发 Interested 再泵请求（lt 2.1.3 torrent::peer_is_interesting → peer_connection::send_interested L3949 → request_a_block 同源链）——Have/Unchoke 事件驱动的 interest 评估不感知选集变化，缺此臂补下静默卡死（对端 choke 状态无关）。

## 二、当前产出情况

### 本会话产物清单
1. **mission/phase-02.md**：v1.31 注记尾追加批准注记——D181/D182/D183 三锁值全项批准、否决窗口关闭定案生效；FR-02-03 v1.20 锁值注记与规格三层（features/08 v1.57 + qa/08 v1.57）一并定案。
2. **mission/phase-03.md**：v1.10 注记尾追加批准注记——FR-03-04② DHT 引导查询措辞修订批准定案生效；规格三层（features/14 v1.3 + qa/14 v1.2）一并定案。
3. **mission.md**：v1.87 注记尾追加批准注记——三项全项批准、否决窗口关闭定案生效（语义零变更不递增版本号，沿 v1.80 先例）。
4. **工作区恢复登记**：会话开工时 /home/z/swarm-ezr2 已被沙箱清空，从持久区归档原样重建（md5 校验一致 + 本轮编辑在位核验：phase-02 v1.31 + D18x 三行 / phase-03 v1.10 / mission v1.87 / handoff）——「每轮 complete 后归档即时复制持久区」纪律生效实证。
5. `project/handoff.md`：本文件。

### 验证证据
| 验证项 | 结果 | 命令（可复现） |
|---|---|---|
| 归档完整性 | gzip -t 通过 + md5 与交付时一致（0b82e1fe50ac9aaacefee7fba4bf663c） | `md5sum /home/z/my-project/download/swarm-20261224-081730-six-pack-specifier.tar.gz` |
| 恢复后编辑在位 | phase-02 v1.31 标题 + 3 条 D18x 行 / phase-03 v1.10 / mission v1.87 / 批准注记三处在位 | `head -1 project/mission/phase-02.md` + `grep -c "^| D18" project/mission/phase-02.md` 等 |
| 语义零变更 | 本轮 diff 仅三处注记尾追加批准注记 + handoff 重写；FR/D 条款正文零改动 | 逐文件比对 |
| 工作区落位 | /home/z/swarm-ezr2（断言几何路径）| `ls /home/z/swarm-ezr2` |

### 对账口径
- 本轮为批准注记落账轮：产品代码零改动、规格条款正文零改动（仅注记尾追加 + handoff 重写）；无测试基线数字变动（crate 597P / bins 1442P / g_live 1001P 沿口径不变）。
- features/08 mutation-stamp manifest 待下一次 Gherkin 变异轮自刷新（沿 v1.55/v1.56 先例，护栏不手工编辑）。

### 待办与待批（未决项）
- **已定案（本轮销案）**：上轮待批「D181–D183 锁值注记、FR-02-03 v1.20、FR-03-04② 引导措辞修订」经操作者 20261224 合成确认裁决「准确」——三项全项批准、否决窗口关闭定案生效，批准注记已落账三处。
- **下游待办**：①QA-BE 家族对「做种中补选共享片文件」场景的 QA 判据核对 + QA-MB-10 runner 断言同步（QA 轮）；②qa/16 runner docstring 第④臂残留旧「断连」措辞（代码断言已按宽容吸收承载，纯文案）归 coder/QA 轮顺手项；③runner 臂覆盖缺口专项（qa/14/15/16/18 立项注）归操作者届时显式启动的 QA/coder 专项轮。
- 无 blocked、无待批。

### 移交建议
- 本轮为批准注记落账轮（产品与规格正文零改动），按 SKILL 移交建议：**下一步运行 `six-pack/coder`**（消化规格面顺手项：qa/16 runner docstring 措辞），或由操作者显式启动 `six-pack/QA` 做 QA-BE 家族判据核对与 QA-MB-10 runner 断言同步。

By specifier.
