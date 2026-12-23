# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/specifier（20261222-4 判据修订与受限口径裁决轮：操作者钦定 specifier「遇到问题在合理和正确的前提下（而不是偷懒简化），自行决策，解决遗留问题，参考 libtorrent2.1.x 源码的实现」——上轮移交三项判据文本修订 + 两项受限口径待裁全部收口，规格三层（mission/phase-03 v1.9 + features/16 v1.3 + qa/16 v1.2）+ XH 显示面三处同步，产品代码零改动）**
> 路径：specifier（20261221 同窗更长行裁决轮）✓ → coder（20261222 runner 臂专项轮）✓ → coder（20261222-2 S 账长期项专项轮）✓ → coder（20261222-3 对照审计轮）✓ → **specifier（本轮，20261222-4）**
> 会话：six-pack-specifier-20261222-4（上游交接 = 上轮 coder handoff + 操作者 chat 指令「执行 six-pack/specifier，遇到问题在合理和正确的前提下（而不是偷懒简化），自行决策，解决遗留问题，参考 libtorrent2.1.x 源码的实现；ezr 不需要兼容旧的版本；不要并发执行，不要后台执行」；本轮任务 = 上轮移交五项：EF-04①/④ 判据修订、XH 显示面裁决、allowed-fast-while-choked 保留/退役、BEP-42 改判与否——Inversion 受限退化沿先例，操作者授权「自行决策」即阶段 1 答案，无待批遗留）
> 环境：仓库落位 /home/z/projects/draft-c8d27f7c-4d2e-4d6d-9b08-fed5c952b8c3/swarm-ezr2（fresh clone HEAD 20c5892 = 上轮 D173–D176 审计轮产物，fetch --deepen 3 核验上轮 diff 后续做）；本轮为纯规格轮零构建——rust-toolchain.toml 钉版 nightly-2026-12-20 沿袭生效、cargo rsproxy sparse 用户级与 QA python 依赖五件（pyte/wcwidth/bencodepy/libtorrent 2.1.3）**本沙箱未重建**（本轮未需要，下游构建/QA 轮按 notes/environment.md 先重建）；APS 工具链本轮重建：bb v1.13.232（.tools/bin/bb，release 资产名先经 api.github.com 清单核实）+ Acceptance-Pipeline-Specification clone（.tools/，bb 任务在工具仓目录内调用）+ libtorrent v2.1.3 参考源码 clone（.tools/libtorrent，审计锚来源）；rustup 经 TUNA 前台装齐 stable（当期 sha256 探针 TUNA 0.060s 最快）；GitHub 直连 clone 首试 TLS -110 间歇中断、原样重试即过

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 MDM 移植 + BT 引擎 + TUI + libtorrent crate 协议核心）。需求权威 = `mission.md`（**v1.86**）+ `mission/phase-01.md`（v1.62）+ `phase-02.md`（v1.30）+ `phase-03.md`（**v1.9**）+ `phase-04.md`（v1.2）+ `phase-05.md`（v1.7）；ezr 不做旧版本兼容（操作者钦定沿袭）。
- ezr-demo：仓内 TUI 界面演示原型（镜像参照物，永久豁免六包各角色，历轮零触碰沿袭）。
- 前轮链条：specifier（裁决收口 20261221）✓ → coder（runner 臂专项 20261222）✓ → coder（S 账专项 20261222-2）✓ → coder（libtorrent 2.1.3 对照审计 20261222-3）✓ → **specifier（本轮）**。
- QA runner 基建既有：27 套件 + harness.py + mini fixture 族；qa/14/15/16/18 四套件 runner 臂 P=21 F=0 S=2 恒等（上轮收账）。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| 历轮至 coder（20261222-3 对照审计） | 规格三层（features 18 + qa 18）+ 产品全量实现 + libtorrent crate + 加固/差分变异族 + 27 runner 套件 + 四项线上互操作缺陷修复（D173 BEP-6 choke/reject 方向、D174 DHT nodes 线序分族 want、D175 holepunch 分型定长、D176 帧长 1MiB） | 已交付（历轮 handoff 归档） | 上轮基线八项全绿（fmt CLEAN/clippy 0/bin 1433P/crate 583P/集成 2505P/hardening 18P/arch_check 25 规则/属性 12）+ 网络四套件 P=21 F=0 S=2 + 回归六套件全绿 |
| **specifier（本轮判据修订与受限口径裁决轮）** | ①features/16 v1.3（场景 04 ①②④ 臂方向锚修订 + 场景 05 立项注 + 头注/场景清单行同步）；②qa/16 v1.2（落地注 + QA-EF-04 判据行修订 + QA-EF-05 立项注 + 行为口径同步）；③mission/phase-03.md v1.9（v1.9 注记块 + FR-03-10④⑤ + D130③⑤ + D125② 审计注）；④mission.md v1.86（注记 + 分期索引行）；⑤XH 拨号定格三处（features/09 旗标行 + qa/09 QA-BE-16 + qa/18 落地注与 QA-DW-03 判据行）；⑥notes 三件（INDEX 顶行 + testing 三条 + environment 一条）+ 本 handoff | 已交付（本轮归档） | APS parser 4/4 exit 0（16/09 现行 + HEAD 基线同语境）；dry-check 对账 16: 24→13 收敛零新增、09: 136→136 恒等零新增；git diff 10 文件全为规格/notes（49+/22−），产品代码零改动；不运行 Gherkin 验收变异（SKILL.md 验证节） |

### 遗留受限项（当前有效）
- **已定案验收边界（非待办）**：①QA-PL-02-LOCALNET 本地网段臂 S（沙箱对端全 127.0.0.1）；②QA-MG-07 demo 演示臂 S（demo 永久豁免）；③demo PTY verify 家族不修（20261110 裁决）；④QA-AB-07 D53 退役留空位；⑤QA-AL-07 TEST-NET 沙箱无可达对端 S；⑥QA-HT-10 稀疏判据 S 兜底。
- **受限口径登记（当前有效）**：①**choker 侧入站待决请求 reject 未实现**（BEP-6 choker MUST 义务面：ezr 上传 = spawn-and-forget 无入站待决队列，结构缺席——v1.9 已在 FR-03-10④ 注记规格锚，登记未来轮可选面）；②**per-request 超时 reaper 未建**（lt fast 对端被 choke 保留在途的前置能力，ezr 以本地忘却替代的受限对齐——testing.md 沿袭条目）；③tracker announce 静态候选零拨号观察（沿袭）；④QA-DH-01 引导帧族措辞（沿袭）；⑤满载敏感点三处 / CRAP·CPD 口径漂移 / 架构裁决登记沿袭生效。
- **DW-03 XH 臂 S 性质收窄（本轮裁决后）**：显示面语义已定格（拨号定格），S 收窄为「载体时序不可确定性构造」（PEX 即时补拨 vs DHT 30s 重试轮）——判据口径已结案，S 沿登记非待批。
- **负载敏感 flake 复验沿例**：QA-BE-19 断开窗臂 + 小 bin 账 ezr-fixture 首跑 F 复跑即绿（登记家族，与改动面无关）。
- 本轮无 blocked。

### 实现定义值登记
- D151–D176 登记沿袭生效（D173–D176 全文见上轮归档 handoff 与 notes/testing.md；本轮零新增 D 值——五项裁决全部落为现行条款的修订注记/立项注，未产生新实现定义值：EF-04①/④ 随 D173 与 D130⑤ 现行、XH = 显示面裁决（features/09 旗标行 + qa/09/qa/18 注记登记，无 D 号）、allowed-fast-while-choked = FR-03-10⑤ 判据保留 + 立项注、BEP-42 = D125② 维持 + 审计注）。

## 二、当前产出情况

### 本会话产物清单
1. `project/features/16-bep10-fast.feature`（v1.3）：场景 04 ①② 臂方向锚修订（被 choke 臂零 reject 外发 + 在飞本地忘却 + 连接保持；unchoke 恢复 request；原「本端发送 choke→在飞逐个收 Reject」「choke 后随即 request→piece 或 reject」两臂退役）+ 新增本端发送 choke 臂（仅外发 Choke、不动下载在途）+ ④ 臂未请求 piece 改宽容吸收（原「断连（BEP 6 强制）」退役）+ 场景 05 被 choke allowed fast 判据保留并附 issue_requests 门控改造立项注 + 头注/场景清单行/新增 v1.3 注记块。
2. `project/qa/16-bep10-fast-qa.md`（v1.2）：标题版本递增 + 本轮落地注 + 行为口径段同步 + QA-EF-04 操作/判据双列修订（①②④ 臂对齐 runner 翻正承载）+ QA-EF-05 判据列立项注。
3. `project/mission/phase-03.md`（v1.9）：标题版本 + v1.9 注记块（五项裁决全文）+ FR-03-10④ choke/reject 方向锚修订 + FR-03-10⑤ 立项注 + D130③⑤ 修订 + D125② 对照审计注。
4. `project/mission.md`（v1.86）：标题版本 + v1.86 注记 + 分期索引 phase-03 版本行同步。
5. `project/features/09-bt-engine.feature`：旗标行「拨号定格」裁决落文（连接后新并入来源仅入候选来源集与来源行计数、不改写已定格旗标；XH 连写仅在拨号时候选已合并多源时出现）。
6. `project/qa/09-bt-engine-qa.md`：QA-BE-16 连写口径附裁决注。
7. `project/qa/18-trackers-discovery-qa.md`：本轮落地注（裁决全文 + S 性质收窄）+ QA-DW-03 判据行对账口径同步（三行计数按候选来源集、旗标列按拨号定格来源集）。
8. `project/notes/`：INDEX.md 顶行 + testing.md 三条（判据方向性先核协议锚 / BEP-6·lt 2.1.3 规格裁决锚全集 / dry-check findings 对账判据）+ environment.md 一条（GitHub TLS 间歇中断重试即过、bb 1.13.232 装机、镜像当期探针）。
9. `project/handoff.md`：本文件。

### 验证证据
| 验证项 | 结果 | 命令（可复现） |
|---|---|---|
| APS parser | 16/09 现行与 HEAD 基线 4/4 exit 0 | `(cd .tools/Acceptance-Pipeline-Specification && .tools/bin/bb gherkin-parser <feature> <out>.json)` |
| APS dry-checker（16） | findings 24（HEAD 基线）→ 13（现行），零新增（收敛） | `(cd .tools/Acceptance-Pipeline-Specification && .tools/bin/bb gherkin-ir-dry-checker <ir> <out>.dry.json)` |
| APS dry-checker（09） | findings 136 → 136 恒等，零新增 | 同上 |
| 产品代码零改动 | git diff 10 文件全为规格/notes（49+/22−），无 src/tests 变化 | `git diff --stat` |
| RAG 索引 | 重建 281 文件 / 3144 分块 | `bin/rag/rag index project` |
| Gherkin 验收变异 | 不运行（SKILL.md 验证节： specifier 不跑变异） | — |

### 对账口径
- 本轮为规格裁决轮，无测试计数基线对账；dry-check 对账与 HEAD 基线同语境（同工具 bb v1.13.232、同 feature 全文）——16 findings 下降 11 条系判据措辞修订后近重复步收敛，非删除面；逐条核对零新增 finding。
- 五项裁决与 runner 现行口径一致性：EF-04①/②④ 判据行与 suite_bep10_fast.py 翻正承载（rejects_seen()==0 + 连接保持 + unchoke 恢复 / 宽容吸收连接保持）逐臂对齐；XH 与 suite_trackers_discovery.py 现行「旗标定格口径」同源追认。
- 上轮移交待批三项（EF-04① 新增 + XH 沿袭 + EF-04④ 沿袭）与受限口径待裁两项（allowed-fast-while-choked、BEP-42）全部结案，handoff 待批清单清零。

### 待办与待批（未决项）
- **无 blocked、无待批**（上轮移交五项全部结案）。移交 coder 立项一项（唯一新增实现面）+ 沿袭顺手项：
  1. **issue_requests 门控改造立项**（allowed-fast-while-choked 判据面落地——被 choke 时以 allowed fast 集为拣选掩码 issue request，lt request_blocks.cpp fast_mask + torrent.cpp L5298 双锚；features/16-05 与 qa/16 v1.2 立项注已登记，归操作者届时显式启动的 coder 专项轮；runner 覆盖臂随该轮一并补）。
  2. **runner docstring 顺手项**（纯文案零行为）：suite_bep10_fast.py `_case_4` docstring 第④臂残留旧「断连（连接行移除）」措辞，代码断言已按宽容吸收承载——归下一 coder/QA 轮顺手对齐。
  3. 沿袭登记：①choker 侧入站待决 reject 未实现（BEP-6 MUST 义务面，未来可选）；②per-request 超时 reaper 未建；③tracker announce 静态候选零拨号观察；④QA-DH-01 引导帧族措辞；⑤满载敏感点三处 / CRAP·CPD 口径漂移 / 架构裁决登记沿袭生效。
- **环境移交**：本沙箱 .tools/ 三件在位（bb v1.13.232、APS 仓、libtorrent v2.1.3 参考源码）但**不进归档**——下游会话按 environment.md 重建；cargo rsproxy sparse 用户级与 QA python 依赖五件本沙箱未装（本轮零构建零 QA 实跑），下游构建/QA 轮先按 notes 重建；上轮孤儿 fixture 进程清理与 overlayfs 空间边界沿袭（验证构建口径 CARGO_INCREMENTAL=0 + DEBUG=0 + strip=symbols）。

### 移交建议
- 本轮为规格裁决收口轮（产品代码零改动，规格三层与 runner 现行口径一致）。下游可选（均待操作者显式启动）：
  1. **six-pack/coder**：issue_requests 门控改造专项轮（allowed-fast-while-choked 判据面落地 + runner 覆盖臂）+ runner docstring 措辞顺手项——本轮唯一新增实现面。
  2. **six-pack/QA**：对本轮五项裁决做独立复核（D173/D130⑤/D125② 注与规格三层一致性 + XH 三处对账口径核验）。
  3. 若操作者认可规格收口，可径行归档（`bin/swarm complete`），无强制续跑节点。

By specifier.
