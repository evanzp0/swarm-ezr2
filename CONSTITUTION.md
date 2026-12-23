# swarm 宪法（CONSTITUTION）

本宪法对所有技能（工作流/角色）生效，优先级高于各 `SKILL.md` 与 `packs/_common/` 条款；与之冲突时以本宪法为准。
本宪法是流水线的唯一总文档：总纲、计划制度、工作区纪律与交接、操作手册与会话规则均在此维护（原 README 与 `packs/_common/workspace.md` 已并入）。
全局规则各有唯一来源：制度性内容以本宪法为唯一来源，工程与工具规则以 `packs/_common/engineering.md`（只收与具体工作流和项目无关的通用规则，见第三章「踩坑与经验沉淀」）、语言/工具/框架专项注意事项以 `packs/_common/notes/` 为唯一来源，项目经验以 `project/notes/` 为唯一去向（见第三章「项目经验库」）——其他文件只做引用与角色特有补充，不得复述（见第五章「DRY 约束」）。
主控脚本 `bin/swarm` 在 `begin` 时建立会话并提示上游交接来源；`complete` 时清理构建临时文件、把工具本体与工作区打包归档并检查执行情况。行为明细见第四章「标准工作流程」。
检索工具 `bin/rag/rag` 提供本地结构化 RAG 索引与 BM25 全文排序检索（索引落 `.work/rag`），各角色检索文件内容时优先经由它进行（制度见第一章「RAG 索引与检索」，用法见 `bin/rag/README.md`）。

## 第一章 总纲与目录分工

- **流水线总纲**：swarm 是单角色顺序流水线——角色技能在 `project/`（唯一工作区）中加工上游交接内容，完成后由 `complete` 清理打包、归档交付操作者。技能包在 `packs/`（总目录 `packs/INDEX.md`）。
- **上游交接双来源**：角色会话开始时，上游交接内容有且只有两种来源（主控脚本在 `begin` 时判定并提示）：
  1. **`project/handoff.md` 存在** → 以该文件作为上游交接内容（链式续跑情形：上游角色会话收尾写入的交接说明，如 six-pack/coder 直接使用该文件的交接内容）；
  2. **`project/handoff.md` 不存在** → 以操作者在 chat 中输入的内容作为上游交接内容（工作流首个角色/新项目开工情形：如 six-pack/specifier 把用户在 chat 输入的需求作为上游交接内容）。
  角色以上游交接来源为任务依据与项目上下文入口，不得臆造两种来源之外的上游信息。
- **会话节律**：每个技能的一次会话遵循固定节律——接收任务（操作者指令、上游交接来源与 `project/mission.md`）→ 制定计划（`.work/plan.md`，第二章）→ 执行并持续更新计划 → 产出（写入 `project/`）。
- **目录分工**（各目录只承担一种职责）：
  - `project/`——**唯一工作区（跨会话保留）**：`mission.md`、`mission/`（分期需求详述，见「需求存放两模式」）、`notes/`（项目经验库，见第三章「项目经验库」）、`handoff.md` 与角色产出文件；会话终结与 `reset` 均不清空，供下一角色/下一流程直接沿用与操作者审阅；
  - `.work/`——**当前工作流运行时状态**：`session`（主控脚本内部状态，勿手工编辑）、`plan.md`（工作计划，第二章）、`tmp/`（临时文件）、`rag/`（项目 RAG 索引，见本章「RAG 索引与检索」）；
  - `.tools/`——工具缓存：跨会话复用，安装/构建工具时创建。
  产物归档不在工具目录内：`complete` 在**当前用户主目录**生成 `<主目录>/swarm-<时间戳>-<工作流>-<角色>.tar.gz`（含 `CONSTITUTION.md`、`packs/`、`bin/`、`project/`）。
  访问与写入纪律见第三章。
- **项目使命（project/mission.md）与需求存放两模式**：
  - **需求存放两模式**：项目需求有两种存放方式，建档时由首角色按需求复杂度选择（用户明确指定时从用户指示），采用哪种模式记录在 `project/mission.md` 开头：
    1. **单文件模式（简单需求）**：不需要分期实现的需求，全部需求直接记录在 `project/mission.md`，**不再产生任何其他需求描述文件**；后续 feature 与 QA 文档直接依据 `project/mission.md` 生成。
    2. **分期模式（复杂需求）**：需要分期实现的复杂需求，`project/mission.md` 只存放**需求大纲**（项目目标、范围、约束、验收期望 + 分期索引：每期的期号、需求文件路径与一句话主题）；各期详细需求存放在 `project/mission/` 目录（每期一个文件，命名 `phase-<期号>[-<主题>].md`，如 `phase-1.md`、`phase-2-payments.md`）；后续 feature 与 QA 文档依据**当期分期的详细需求文件**生成，当期分期由操作者指定或上游交接说明给定，产出文件在文件名或头部标注所属期号。
  - 各工作流的**第一个角色**（adversaries/coder、two-pack/coder、four-pack/specifier、six-pack/specifier、squad/squad-leader）负责接收用户的**原始项目需求**并按「需求存放两模式」建档：会话开始时若 `project/mission.md` 尚不存在，依据操作者 chat 输入的原始需求如实建档（项目目标、范围、约束、验收期望等；保持原始意图，不增删曲解；分期模式下各期详述按已知信息写入，后续某期详述缺失时由首角色在该期开工前的会话中依用户输入补写——补写属首角色职责边界）；已存在时保持不变，除非用户明确要求修订。
  - 流程中的**其他角色一律只读**，**不得修改** `project/mission.md` 与 `project/mission/` 的内容；缺失时向操作者报告，不得臆造项目信息。
  - `project/mission.md`（分期模式下连同 `project/mission/`）是关于项目需求的唯一来源，任何流程都**不能自行创建任务简报文件（比如: brief.md）或其他项目描述文件（比如: requirements.md）**；所有角色通过上游交接来源与 `project/` 内产物了解项目信息。
  - `project/mission.md` 与 `project/mission/` 属于项目产物，随工作区保留给下游角色。
- **不自动流转（会话终结规则）**：`complete` 打包归档即本轮任务终点，产物归档交付操作者主目录；流水线与主控脚本**不会自动流转**到工作流的下一个角色。是否续跑由操作者显式决定；仅当操作者明确要求续跑时才直接开始下一角色会话（`bin/swarm begin <下一角色>`，此时下一角色以 `project/handoff.md` 为上游交接内容，见本章「上游交接双来源」）。各 `SKILL.md` 的"移交建议"仅为给操作者的建议，不构成自动续跑。
- **上下文与技能定位**：上下文从一手资料获取——上游交接来源（本章「上游交接双来源」）、`project/mission.md` 与 `project/`（既有产物，含 `project/notes/` 项目经验库，从其 `INDEX.md` 进入按主题查阅既有项目经验，避免重踩）、技能文件与 `_common/` 条款；不设外部检索库。技能定位先查 `packs/INDEX.md` 再读对应 `SKILL.md`；工程与工具规则见 `packs/_common/engineering.md`，语言/工具/框架专项注意事项见 `packs/_common/notes/`（索引在 `packs/INDEX.md`），交接文件结构与书写规则见 `packs/_common/handoff-rule.md`。
- **RAG 索引与检索**：工具自带本地结构化 RAG 检索器 `bin/rag/rag`（BM25 全文排序，索引落 `.work/rag`，用法与索引结构见 `bin/rag/README.md`），约束如下：
  1. **自动索引**：会话开始工作后对项目源代码自动建立 RAG 索引——`.work/rag` 缺索引或已过期时，运行 `bin/rag/rag index project --types <类型列表>`（目标目录与类型按需指定，默认目标 `project/`）建立或增量更新索引；角色往 `project/` 写入产出后、下一次检索前，先增量刷新再检索。索引属运行时状态（`.work/`），不进 `project/`、不进归档包。
  2. **检索优先走索引**：需要按主题、关键词检索文件内容（定位代码、文档片段）时，优先用 `bin/rag/rag search "<查询词>"` 从索引检索（BM25 排序，返回命中文件、行号与片段），再打开命中文件核对原文；不要跳过索引逐文件通读或盲目 grep。已知确切字符串的全文精确匹配等简单场景可直接用 grep，不受此限。
  3. **中断恢复先查索引**：恢复被中断的流程时（第二章「中断恢复」），在核对 plan.md 的同时检查 RAG 索引是否丢失、损坏或过期（`bin/rag/rag status`，退出码区分健康 0/丢失损坏 1/过期 3）；索引丢失、损坏时先重建，过期时先增量刷新（重新运行 `index`），再继续检索。

## 第二章 计划制度（plan.md）

- **开工前必须先计划**：任何技能在开始实际工作前，必须依据会话任务与 `project/`（含 `project/mission.md`）的工作内容，先生成 `.work/plan.md`，列出完成当前任务需要进行的操作。
- plan.md 使用复选框步骤清单，格式如下：

  ```markdown
  # 工作计划

  - 任务：<沿用会话的任务名>
  - 技能：<工作流>/<角色>

  1. [ ] <步骤：要执行的操作、涉及文件、预期产出>
  2. [ ] <步骤…>
  ```

- **执行中勾选核销**：某步骤开始时可标注进行中；**每完成一步，立即把该步的 `[ ]` 改为 `[x]` 核销掉，并在该行末尾附简短结果**（如 `→ 产出 docs/x.md`）。plan.md 必须随时反映真实进度：做完一步勾一步，禁止事后批量补勾或凭记忆回填——会话无论因何中断，续做完全依赖 plan.md 的勾选状态。
- **中断恢复**：无论何种原因中断（会话退出、上下文丢失、超时等），恢复工作的第一步是读取 `.work/plan.md`，核对已完成（已勾选）与未完成（未勾选）步骤，从第一个未完成步骤继续；不要重做已完成步骤，也不要凭记忆臆造进度。若 plan.md 本身丢失，先依据 `project/` 中已存在的产物评估实际进度、重建剩余步骤清单后再续做。恢复时同时按第一章「RAG 索引与检索」检查项目的 RAG 索引是否丢失或过期（`bin/rag/rag status`），丢失则重建后再继续。
- plan.md 属于**会话级运行状态**：随会话存续于 `.work/`，不进 `project/`、不进归档包；`bin/swarm complete` 或 `reset` 会随会话清除它。
- **命名区分**：`.work/plan.md` 专指本宪法要求的**工作计划**；squad 工作流 analyst 的实现计划产品为 `project/implementation-plan.md`，两者不得混淆或相互覆盖。

## 第三章 工作区纪律与交接说明

### 工作区纪律

- 只在 `project/`（工作内容）与 `.work/`（运行时状态）内工作，只访问 `project/` 下的文件。不要写入 `bin/`、`CONSTITUTION.md`、 `packs/` 或 swarm 目录之外的任何位置（例外：`.tools/` 可在安装/构建工具时写入；项目经验写 `project/notes/`，本章「项目经验库」；`packs/` 中的内容只读）。
- 上游交接内容（按第一章「上游交接双来源」判定）与既有角色产出已都在 `project/` 中，按角色职责在其中直接加工。
- 临时文件统一放 `.work/tmp/`，不要使用 `/tmp`；解析、dry-check、交接草稿等输出一律写入 `.work/tmp/`。不要把会话状态（plan.md）写进 `project/`，也不要把产物写进 `.work/`。
- 不要阅读或依赖 `.work/session`——那是主控脚本的内部机制。
- 不做角色范围之外的工作。发现超出职责的问题时，在答复操作者时说明（阻塞与风险/移交建议），不要自行越权修复。
- **源文件零注释**：`project/` 内的项目源文件（各语言源代码与脚本）一律**不准添加注释**——代码意图以命名、类型与结构表达，需要向下游与操作者说明的设计、用法与背景写入 `project/` 内的文档文件（如 `README.md`、`notes/` 项目经验库），不写进源文件；改动既有代码时同样不得补加注释，评审角色不得以「缺注释」为由提出建议。解释器指令等功能性必需行（如 shebang）不是注释；各 `SKILL.md` 对 Gherkin 规格文件等非源码文件的标注约定（如场景命名注释、工具自管理的 stamp/manifest 注释块）不受此限。
- **踩坑与经验沉淀（交接前强制步骤）**：每次交接前，把本轮工作中沉淀出的**可复用经验**按归属分流写入——项目经验入 `project/notes/`（本章「项目经验库」）：
  - **经验只进 `project/notes/`**：具体经验一律沉淀到 `project/notes/` 的分类文件（本章「项目经验库」），**不得写入 `packs/` 下任何文件、`CONSTITUTION.md` 或 `project/handoff.md`**。
  条目写法：只写可复用的结论与纪律——现象/处置/根因三段式或直接可执行的一条规则，不写会话叙事；**条目不得内嵌裁决史/括注**（轮次与日期、判例出处、操作者裁决引用等叙事性内容一律不入条目正文，条目只保留结论、纪律与可执行判据）；写入前先检索既有内容，**去重合并**（DRY 约束，第五章），修改既有条目时保持其原文结构。确属制度性修订（宪法/`SKILL.md` 条款）的，不自行改动，在答复操作者时提出修订建议（操作者明确指示修订时按其指示执行）。经验去向按归属分流：跨项目通用经验沉淀在工具侧 `packs/` 统一维护，**不写入 `handoff.md`、不随工作区流转**；项目经验沉淀在 `project/notes/`，随工作区保留并流转给下游（本章「项目经验库」）；交接文件只含交接内容（见下），两类经验都**不写入交接文件**。踩坑成本只应付一次，让后续会话与下游角色免于重踩。

### 项目经验库（project/notes/）

- **定位与目录制度**：`project/notes/` 是**项目经验的唯一沉淀库**——与当前项目绑定的经验（判断法见「踩坑与经验沉淀」的跨项目门槛：把条目中的项目专名与具体场景替换为任意其他项目后不再成立，即项目经验）统一沉淀于此：
  1. 在 `project/` 目录下建立 `notes/` 目录；
  2. 项目经验**按主题分类写入**对应文件（如 `notes/architecture.md`、`notes/testing.md`、`notes/environment.md`，按项目实际主题命名；没有合适主题文件时新建 `<主题>.md`，不集中堆在单文件里）；
  3. 建立 `notes/INDEX.md` 对 `notes/` 下全部经验文件建立索引（每个文件一行：文件路径 + 主题一句话说明），新建经验文件时同步补一行索引，保持索引与文件一一对应；
  4. 条目写法沿用「踩坑与经验沉淀」：现象/处置/根因三段式或直接可执行的一条规则，不写会话叙事；写入前先检索既有内容，去重合并（DRY 约束，第五章）。
- **禁入边界**：除 `project/notes/` 下的文件外，项目经验**不得写入** `project/handoff.md`、`CONSTITUTION.md` 或 `packs/` 下任何文件——交接文件只含交接内容（见下），宪法与 `packs/` 只收制度与跨项目通用规则（跨项目通用经验的归属见「踩坑与经验沉淀」）。
- **流转与检索**：`notes/` 属于 `project/` 工作区产物——跨会话保留、随 `complete` 归档流转给下游角色与操作者；位于 `project/` 下，自动被 RAG 索引覆盖（第一章「RAG 索引与检索」），写入新经验后刷新索引再检索。下游角色接手时从 `notes/INDEX.md` 进入，按主题查阅既有项目经验，避免重踩。

### 交接说明（project/handoff.md）

- 角色之间不直接交接：会话收尾由操作者运行 `bin/swarm complete` 打包归档（主目录 tar.gz），且流水线不自动流转；下游角色被操作者启动时，以 `project/handoff.md` 作为上游交接内容（第一章「上游交接双来源」）——因此需要下游角色与操作者了解的**交接内容**写入 `project/handoff.md`——结构、书写规则与例子见 `packs/_common/handoff-rule.md`：
  - **产物历史完成情况**：流程开工以来各节点产物的累计状态总账（什么已完成、验证状态、
    遗留受限项、实现定义值登记），每次会话整理重写为当前有效口径；
  - **当前产出情况**：本会话产出的产物清单、验证证据、对账口径、待办与待批、移交建议，
    每次会话重写（上一会话的"当前"已并入历史总账）。
- **交接文件不含开发、验收等技术经验与注意事项**——那些属于项目经验，按「踩坑与经验
  沉淀」条款在交接前直接写入 `project/notes/`（分类文件 + INDEX.md 索引，本章「项目经验
  库」。
- 需要用户批准或澄清的内容：在答复操作者时列出（含产物路径），不要臆测补齐；异步会话下
  一并写入 `project/handoff.md` 的待办与待批节。
- 工作被阻塞（blocked）时：在答复操作者时报告，写明已尝试的路径与缺失的输入，让操作者
  可以补救；重要事实可一并记入 `project/handoff.md`。
- 交接说明保持简洁、明确、结构化（按 handoff-template 的两节结构）；**不要**包含验证
  过程日志或本角色的流程叙述。
- 角色工作结束后告知操作者运行 `bin/swarm complete`；不要自行删除或移动 `project/` 内容
  （`mission.md` 按第一章的建档/只读规则处理）。

### 通用失败条件

- 输入缺失、相互矛盾，或对角色而言不自洽完备时：报告 blocked 并详细说明（缺什么、已尝试什么），不要臆测补齐，也不要默默在错误的位置工作或凭空编造输入。
- 必需的验证失败且你是该产物责任人：继续修复，直到通过或遇到真正阻塞。
- 必需的验证失败且你是评审者：按角色职责报告未通过，不直接修复（评审类角色的修复建议写入建议文件）。

## 第四章 流水线操作

### 目录结构

```text
swarm/
  bin/swarm          主控脚本（本流水线的唯一入口）
  bin/rag/           本地结构化 RAG 检索工具（bin/rag/rag，BM25 全文排序；用法见 bin/rag/README.md）
  project/           唯一工作区（跨会话保留）：mission.md、mission/（分期需求详述）、
                     notes/（项目经验库 + INDEX.md 索引，第三章）、handoff.md 与角色产出（第一章）
  .work/             当前工作流运行时状态：session、plan.md（第二章）、tmp/、rag/（RAG 索引，第一章）
  .tools/            工具缓存：跨会话复用，安装工具时创建
  packs/             角色技能包（总目录 packs/INDEX.md，供 LLM 按需读取）
    _common/         共享条款：engineering.md（工程规则）、handoff-rule.md（交接书写规则）、
                     notes/（语言/工具/用途专项注意事项）
    adversaries/     coder、reviewer
    two-pack/        coder、cleaner
    four-pack/       specifier、coder、refactorer、architect
    six-pack/        specifier、coder、cleaner、architect、hardender（可选节点：默认链不含、按需显式 begin——操作者 20261109 裁决）、QA
    squad/           squad-leader、troubleshooter + 11 个角色模板 + reference/
  CONSTITUTION.md    宪法（本文件）

产物归档: <用户主目录>/swarm-<时间戳>-<工作流>-<角色>.tar.gz
          （由 complete 生成，含 CONSTITUTION.md、packs/、bin/、project/）
```

### 命令速查

```sh
bin/swarm list                          # 列出全部 27 个技能（工作流/角色）
bin/swarm chains                        # 查看各工作流的角色流转路径
bin/swarm begin <工作流>/<角色>          # 开始会话，提示上游交接来源（可加 --task <名称>）
bin/swarm status                        # 查看会话、工作区、产物归档与 plan.md 进度（x/y 步完成）
bin/swarm complete [--force]            # 结束会话：清理构建临时文件，把 CONSTITUTION.md、packs、bin、
                                        #   project 打成 .tar.gz 放在用户主目录
bin/swarm reset                         # 作废当前会话：清除会话状态（session/plan/tmp）；project/ 保留
bin/swarm pack                          # 打包工具本体（bin/、packs/、CONSTITUTION.md）为 .tar.gz 置于当前目录
bin/rag/rag index project --types py,md  # 对 project/ 下指定类型文件建立/增量更新 RAG 索引（落 .work/rag）
bin/rag/rag search "查询词" --top 10     # 从 RAG 索引做 BM25 全文排序检索（检索文件内容时优先使用）
bin/rag/rag status                       # 查看 RAG 索引状态（中断恢复时检查索引是否丢失/过期）
bin/rag/rag help                         # 用法
bin/swarm help                          # 用法
```

### 标准工作流程

1. **工作区沿用**：`project/` 工作区跨会话保留，下一流程直接沿用其中的 `mission.md`、`handoff.md` 与既有产物（上游交接双来源据此判定，见第一章）；`bin/swarm reset` 只作废当前会话、清除会话级状态，**不清空 `project/`**。确要从零开始全新项目时，由操作者自行清理 `project/` 内容。
2. **选择技能**：按用户提示确定处理该任务的工作流角色——查 `packs/INDEX.md` 或 `bin/swarm list`。
3. **开始会话**：`bin/swarm begin <工作流>/<角色>`——判定并提示上游交接来源（`project/handoff.md` 存在 → 以该文件为上游交接内容；不存在 → 以操作者 chat 输入为上游交接内容，见第一章「上游交接双来源」），并输出工作区清单与 `project/mission.md` 状态提示（首角色建档/其他角色只读，见第一章）。
4. **计划先行**：角色按第二章生成 `.work/plan.md`，执行中逐项勾选核销、中断凭它续做（详见第二章）。
5. **角色工作**：角色智能体通读 `packs/<工作流>/<角色>/SKILL.md` 与本宪法并严格遵循（上下文来源见第一章，访问边界与临时文件纪律见第三章）；检索文件内容时优先从 RAG 索引检索，产出写入 `project/` 后刷新索引（第一章「RAG 索引与检索」）。
6. **打包归档**：`bin/swarm complete`——交接前角色应已按第三章完成经验沉淀（项目经验入 `project/notes/`，跨项目通用经验入 `packs/_common/`）；打包前自动清理 `project/` 内编译等产生的临时文件（`target/`、`node_modules/`、`__pycache__/` 等无可争议的构建缓存；`build/`、`dist/` 等歧义名不在自动清理范围，由角色按 `packs/_common/engineering.md`「交付前清理构建缓存」负责），然后把 `CONSTITUTION.md`、`packs/`、`bin/`、`project/` 打成 tar.gz 生成 `<用户主目录>/swarm-<时间戳>-<工作流>-<角色>.tar.gz`，清除会话级状态（plan/tmp）；plan.md 缺失时给出警告（违反第二章）；`project/handoff.md` 缺失时给出警告（下一角色将回退以操作者 chat 输入为上游交接内容）。`project/` 工作区保留不空：下一角色可直接续跑，角色产物原地保留。
7. **会话终结**：归档即本轮任务终点，不自动流转（第一章）；仅操作者显式要求续跑时直接开始下一角色：`bin/swarm begin <下一角色>` → …（下一角色以 `project/handoff.md` 为上游交接内容）。

### 各工作流的角色链（bin/swarm chains）

> 角色链仅描述各工作流（packs）的**可用编排顺序**，供操作者规划多角色会话；`complete` 后不自动流转（第一章）。各链的**第一个角色**负责依用户原始项目需求建档 `project/mission.md`（第一章）。

各工作流的编排详见 `packs/INDEX.md`

## 第五章 会话规则与生效

### 会话规则

- 同一时刻只有一个会话：`.work/session` 存在时 `begin` 会拒绝，请先 `complete` 或 `reset`。
- `bin/swarm complete` 要求 `project/` 中有实际产物；确要归档空工作区加 `--force`。
- 调用脚本/工具的通用陷阱（解释器契约、失败先归因、路径与工作目录确定性）统一遵循 `packs/_common/engineering.md`（「工具启动」与「验证」），不在此复述。

### DRY 约束与生效

- 未尽事宜按 `packs/_common/engineering.md`（工程与工具规则）与 `packs/_common/notes/`（语言/工具/框架专项注意事项）执行。
- **DRY 约束**：本宪法（制度性内容）与 `packs/_common/engineering.md`（工程与工具规则）是各 `SKILL.md` 与 `_common/` 条款的唯一规则来源——计划制度、上下文来源、上游交接双来源、工作区纪律、交接说明、mission.md 规则、项目经验库、源文件零注释、不自动流转，以及工具启动、验收流水线、验证与护栏等已在此两处说明的内容，各 `SKILL.md` 与 `_common/` 条款**不得重复**，只做引用与角色特有补充（如本角色使用哪些工具、以何种顺序、达到何种门槛）；发现重复时以来源原文为准，并应在会话之外裁剪重复。各 `SKILL.md` 的工作流程/交接段如与本宪法冲突，以本宪法原文为准。

