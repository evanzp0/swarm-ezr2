# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/coder（20261223-2 经验库精简重打包轮：操作者 chat 指令「经验库太大了，你把它精简到 1000 行，重新打包下」——notes/ 四文件 5090 行/1.1MB 主题化精简至 372 行/197KB，产品代码零改动，重新归档）**
> 路径：specifier（20261221）✓ → coder（20261222 系列四轮）✓ → specifier（20261222-4）✓ → coder（20261223 issue_requests 门控改造轮）✓ → **coder（本轮 20261223-2 精简重打包，操作者直启微会话）**
> 会话：six-pack-coder-20261223-2（上游交接 = 上轮 coder handoff + 操作者 chat 指令；本轮任务 = 经验库精简 + 重新打包——单一任务已收口）
> 环境：沿用本轮沙箱（重建实录见 notes/environment.md「沙箱与会话纪律」节——上轮 full 口径：rustup stable rsproxy 直链 + 钉版 nightly-2026-12-20 经 TUNA dated 清单 = rustc 1.103.0-nightly 1e69bab43 与历轮基线同 commit + cargo rsproxy sparse + QA python 五件 aliyun pip + .tools 三件 bb 1.13.232/APS 补丁态/libtorrent v2.1.3 参考源码，.tools 不进归档）；本轮为纯文档精简轮零构建零测试；子代理顺序执行（不并发），每文件一个代理全程通读后主题化重写

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 MDM 移植 + BT 引擎 + TUI + libtorrent crate 协议核心）。需求权威 = `mission.md`（v1.86）+ `mission/phase-01.md`（v1.62）+ `phase-02.md`（v1.30）+ `phase-03.md`（v1.9）+ `phase-04.md`（v1.2）+ `phase-05.md`（v1.7）；ezr 不做旧版本兼容（操作者钦定沿袭）。
- ezr-demo：仓内 TUI 界面演示原型（镜像参照物，永久豁免六包各角色，历轮零触碰沿袭）。
- 前轮链条：specifier（同窗更长行 20261221）✓ → coder（runner 臂 20261222）✓ → coder（S 账 20261222-2）✓ → coder（对照审计 20261222-3）✓ → specifier（判据修订 20261222-4）✓ → **coder（本轮）**。
- QA runner 基建既有：27 套件 + harness.py + mini fixture 族；qa/14/15/16/18 四套件 runner 臂 P=21 F=0 S=2 恒等（20261222 收账）。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| 历轮至 specifier（20261222-4 判据修订与受限口径裁决） | 规格三层（features 18 + qa 18，features/16 v1.3 + qa/16 v1.2 + phase-03 v1.9 + mission.md v1.86）+ 产品全量实现 + libtorrent crate + 加固/差分变异族 + 27 runner 套件 + 线上互操作缺陷修复族（D173–D176） | 已交付（历轮 handoff 归档） | 上轮基线八项全绿 + 网络四套件 P=21 F=0 S=2 + 回归六套件全绿 |
| **coder（20261223 issue_requests 门控改造）** | ①产品三文件（pieceio.rs issue_requests 门控与 fast_mask 掩码 + peerwire.rs AllowedFast/Have/Bitfield/HaveAll 四臂触发 + mod.rs hash-ready 扇出过滤面）；②净增 5 测（pieceio 3 + peerwire 2）；③runner 两件（suite_bep10_fast _case_5 阶段四覆盖臂 + _case_4 docstring/分歧注收口）；④notes 三件（INDEX 顶行 + testing 五条 + environment 三条）+ 本 handoff | 已交付（本轮归档） | crate 588P/0F（583+5）+ bin 1433P/0F 恒等 + 集成 2505P 分项自洽（g_live 993 + g_main 2 + g_proxy 1 + fixture 46 + mkt 6 + proxy 24）+ hardening_protocol 18P + fmt CLEAN + clippy --all-targets 0 警告 + arch_check 全过 + suite_bep10_fast 6P/0F + 回归六套件全绿（bt_engine 25P / anti_leech 7P / magnet 7P / add_bt 11P / reload 14P / tui 25P） |

### 遗留受限项（当前有效）
- **已定案验收边界（非待办）**：①QA-PL-02-LOCALNET 本地网段臂 S（沙箱对端全 127.0.0.1）；②QA-MG-07 demo 演示臂 S（demo 永久豁免）；③demo PTY verify 家族不修（20261110 裁决）；④QA-AB-07 D53 退役留空位；⑤QA-AL-07 TEST-NET 沙箱无可达对端 S（本轮套件实跑同口径登记）；⑥QA-HT-10 稀疏判据 S 兜底。
- **受限口径登记（当前有效）**：①choker 侧入站待决请求 reject 未实现（BEP-6 choker MUST 义务面：ezr 上传 = spawn-and-forget 无入站待决队列，结构缺席——FR-03-10④ 注记规格锚，登记未来轮可选面）；②per-request 超时 reaper 未建（lt fast 对端被 choke 保留在途的前置能力，ezr 以本地忘却替代的受限对齐——testing.md 沿袭条目；**本轮门控改造后该受限口径语义不变**：choke 臂 inflight 本地忘却在 Choke 臂内先行，allowed fast 掩码只作用于新请求拣选）；③tracker announce 静态候选零拨号观察（沿袭）；④QA-DH-01 引导帧族措辞（沿袭）；⑤满载敏感点三处 / CRAP·CPD 口径漂移 / 架构裁决登记沿袭生效。
- **DW-03 XH 臂 S 性质收窄**：显示面语义已定格（拨号定格），S 收窄为「载体时序不可确定性构造」——判据口径已结案，S 沿登记非待批（沿袭）。
- **负载敏感 flake 家族复验（本轮三例）**：QA-BE-21 明细行断言、QA-BE-19 断开窗臂、QA-RC-08 announce 来源观察窗——三例首跑 F 单跑复验即绿，与改动面无接触，登记家族沿例。
- 本轮无 blocked。

### 实现定义值登记
- D151–D176 登记沿袭生效；本轮零新增 D 值——FR-03-10⑤ 判据按既有锚（D130② allowed fast k=10 算法 + v1.9 立项注双锚）落地，无新实现定义值；issue_requests 门控的「可用集 = allowed_fast ∩ 对端持有 ∩ covers ∩ !done」为该判据的直接实现形态，无独立常量。

## 二、当前产出情况

### 本会话产物清单
1. `project/notes/testing.md`（1953 行/413KB → **117 行/82KB**）：主题化重写为 7 节 96 条（fixture 与夹具纪律 / 断言与观察锚 / flake 与假失败判别 / 验证与对账口径 / 工具口径 llvm-cov·CRAP·mutants·APS / 长测试执行纪律 / 协议级测试锚）——跨轮重复条目合并、会话叙事删除、被取代旧口径只留现行形态。
2. `project/notes/architecture.md`（1593 行/331KB → **169 行/86KB**）：主题化重写为 8 节 96 条（模块边界与依赖方向 / libtorrent 协议语义锚 / HTTP 引擎 MDM 移植要点 / 引擎不变式与单点化 / 异步与 tokio 结构陷阱 / UI 渲染与交互几何 / 配置与模板体系 / 重构与可见性手法）。
3. `project/notes/environment.md`（1213 行/207KB → **65 行/26KB**）：主题化重写为 7 节 31 条（镜像选型与 rustup/cargo 配置 / 沙箱与会话纪律 / 9.9G 小盘磁盘管理 / 工具装机 / 网络通道 / 显示伪象与工具通道陷阱 / 会话恢复与中断）；逐轮镜像测速数字实录删除，只留规则 + 「历史漂移不可跨沙箱沿用」声明。
4. `project/notes/INDEX.md`（331 行/186KB → **21 行/2.2KB**）：回归宪法口径的纯索引（文件索引表每文件一行主题说明 + 维护规则），历轮叙事总表删除（其可复用内容已归并入上述三文件）。
5. `project/handoff.md`：本文件。
- **精简总量：notes/ 四文件 5090 行 / 1.14MB → 372 行 / 197KB（行数 −93%、字节 −83%），远低于操作者给定的 1000 行上限**。精简方式：每文件由一个子代理全程通读后主题化重写（顺序执行、不并发），取舍规则 = 宪法第三章条目写法（只留可复用结论与纪律，删会话叙事、去重合并、旧口径留现行形态）+ 归属分流（环境→environment、测试→testing、架构→architecture）。
- 产品代码零改动：git diff 仅 notes/ 四文件 + 本 handoff；规格三层（mission/features/qa）、runner、ezr/libtorrent 源码零触碰。

### 验证证据
| 验证项 | 结果 | 命令（可复现） |
|---|---|---|
| 行数/字节核验 | 四文件 372 行 / 197KB（≤1000 行上限） | `wc -l -c project/notes/*.md` |
| 锚点存活抽查 | testing 26 锚 + architecture 40 锚 + environment 43 锚 grep 全部命中（fast_mask/StorageFull/2505P/块首竞态/BEP-52/can_grow/watch 代数/退役键/断点续传/ttp] 等高频引用经验一条未丢） | 逐锚 `grep -l <锚> project/notes/*.md` |
| 抽样质量核验 | 三文件头部人工复核：条目 = 加粗小标题 + 紧凑正文，主题分节清晰，无叙事残留 | `head` 抽查 |
| RAG 索引刷新 | 271 文件 / 2993 分块（精简后语料重建） | `bin/rag/rag index project --types rs,md,toml,py` |
| 产品代码零改动 | git diff 仅 notes/ + handoff | `git status --short` |
| 构建与测试 | 本轮零构建零测试（纯文档轮，不需要） | — |

### 对账口径
- 精简前后数字均以 `wc -l -c` 实测为准；三个子代理各回报了锚点清单与合并数量级，主会话以跨文件 grep 抽查复核（13 锚抽样全部落在预期归属文件）。
- 丢失面声明：删除的是会话过程性叙述、跨轮重复、被取代旧口径与逐轮测速数字；三轮开发中沉淀的**可复用经验条目全部保留**（96+96+31 条主题化条目）。
- 归档重打包 = `bin/swarm complete` 全新归档（工作区整体打包口径不变，notes/ 精简态生效）。

### 待办与待批（未决项）
- **无 blocked、无待批**。沿袭登记与上轮一致（①choker 侧入站 reject 未实现；②per-request reaper 未建；③tracker announce 静态候选零拨号观察；④QA-DH-01 措辞；⑤满载敏感点/CRAP·CPD 口径漂移/架构裁决沿袭）。
- **qa/16 QA-EF-05 判据列「runner 未覆盖面」立项注回填**仍归 specifier 轮（上轮登记沿袭）。
- 经验库后续维护口径：新条目按 INDEX.md 维护规则写入主题文件，不再恢复追加式历轮叙事。

### 移交建议
- 本轮为纯文档精简轮（产品/规格/runner 零改动），无强制续跑节点：
  1. 若操作者认可，径行 `bin/swarm complete` 归档即终点（本轮已执行归档）。
  2. 下游功能轮可选：**six-pack/cleaner**（门控改动面度量对账）或 **six-pack/QA**（门控复核 + qa/16 回填登记），均待操作者显式启动。

By coder.
