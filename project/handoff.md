# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/hardender（20261206 软 Gherkin 四件套执行层重建 + 漂移 348 格复判轮）——已完成**
> 路径：specifier ✓ → coder ✓ → cleaner ✓ → architect ✓ → hardender ✓ → QA ✓ → coder（修改任务三 bug 修复轮）✓ → coder（BT 勾选分块视图修复轮）✓ → coder（HTTP 并发热调收敛轮）✓ → cleaner（chunk_done 收敛轮）✓ → architect（遗留清理轮）✓ → architect（测试基建迁移轮）✓ → hardender（20261205 变异加固轮）✓ → hardender（20261206 遗留清理轮，⑩软 Gherkin 收口）✓ → hardender（20261207 补杀收敛轮，⑪补杀 + ⑧深收敛）✓ → **hardender（本轮，⑫四件套执行层重建 + 漂移 348 格复判）** ✓
> 会话：six-pack-hardender-20261206-rebuild（上游交接 = handoff.md 历史总账 + 操作者 chat 指令「执行 six-pack/hardender，清理所有属于本角色的遗留和待办；必须处理软 Gherkin 四件套执行层重建——漂移 348 格复判需按 notes/testing.md 契约重建 runtime.py（closed-域 / open_int 域值表须从 qa/01-*.md 规程重新推导，禁止凭语义猜测拼装）+ generator / adapter / drive 三件；全程前台串行，不并发不后台；ezr 不做旧版本兼容；如有不得不产生的待办与遗留须在 CHAT 详述」）
> 环境：nightly 面沿用 rust-toolchain.toml（本轮零产品面改动、零 Rust 构建面）；APS = gh clone acca33 + qa/aps-mutator-equivalence-extension.patch 干净应用（bb 1.13.230 落 .tools/bin/bb；bb test 11 tests/51 assertions 全绿）；四件套 = python3.12 纯标准库
> 本轮产品面改动 = **零**（纯会话级执行层重建 + 复判；pristine 口径 = git 工作区仅 notes/testing.md、notes/INDEX.md、handoff.md 三文件变更，features/ 字节原样）

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器。需求权威 = `mission.md`（v1.68）+ `mission/phase-05.md`（v1.6）+ `mission/phase-01.md`；ezr 不做旧版本兼容沿袭（操作者重申）。
- 本轮任务（操作者指令）：six-pack/hardender 清理本角色全部遗留与待办——唯一在册遗留 ⑫（软 Gherkin 四件套执行层重建 + 漂移 348 格复判）本轮销项；全程前台串行。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| （历轮至 hardender 20261207） | 规格三层 + 产品端实现 + 四轮 bug 修复 + 测试基建迁移 + 变异加固（263 体差分 + ⑨十格收口 + R7/R8 manifest 94 位点全判）+ ⑪真幸存 6/6 补杀 + ⑧mock fixture 四单源收敛 | 已交付 | bin 1445P/0F + g_live 1030P + clippy 0 + arch_check 20 规则 + CPD 233 + 软 Gherkin 漂移面哨兵实测 348（历轮 handoff 归档） |
| **hardender 四件套重建轮（本轮，20261206）** | ⑫销项：执行层四件套按 notes:928 契约重建（runtime.py/generator.py/adapter.py/drive.py 落 .work/tmp/aps/，会话级资产）+ column_schema.json（closed-域值表 1171 格逐格物化 + open_int={} 29 候选列裁定 + 漂移列规程绑定台账）+ 漂移 348 格复判全量收口（348 全杀 + 11 feature 全复用 + 17 FILTERED 精确消耗 + 0S/0E） | 已交付 | 合成探针 19/19 + 校准跑 16/16 killed + 全量复判账目守恒（348+806=1154=Σmuts−17filt）+ bb test 51 assertions + features 字节原样恢复 + 复跑漂移面确定性复现 348 |

### 遗留受限项（当前有效）
- **①13-http-turbo PTY runner 欠账（沿袭，移交首位）——归属 QA 执行层**：20 场景 runner 构建（判据 qa/13 v1.3 全文 + features/13 v1.67）。hardender SKILL 明令忽略 QA 套件——不属本角色职责边界；本轮派生影响 = 13-http-turbo 无 suite_*.py，其漂移格规程绑定仅 qa/13 文档单源（13 个 url 类格以规程钦定文件名 + 环境前置 fixture 服务器为据），已如实登记于 schema 台账；归 QA 轮或操作者另行指派角色。
- **②CPD 存量口径（沿袭）**：总数 233 = 产品侧 + 测试 fixture 侧（PMD CPD，min-tokens 70，EXIT=4 属正常）；supervisor/mod.rs 余 21 组维持现口径不再收敛。
- **③测试基建迁移**：已销项（上游 architect 轮）。
- **④单流降级路径不感知代理热切（沿袭）**：不变，实际影响面 ≈ 0。
- **⑤QA-MT-03 的「暂停→恢复」绕过手法已过时（沿袭）**：归 specifier 轮按需处理（非本角色）。
- **⑥handoff 总账自洽纪律（沿袭有效）**：总账数字必须能从分项明细复算自洽。
- **⑦supervise comp=9 / worker 退场区 CRAP（沿袭维持登记）**：llvm-cov 实测 0.8333 → CRAP=9.38；维持「调度核心连贯单元、拆分引入 7 参链违反参数链纪律」不拆登记。
- **⑧⑪⑫**：均已销项（⑧/⑪ 上轮，⑫本轮——四件套执行层重建 + 348 格复判，见二节）。
- **⑬观察项（本轮新登记，非本角色可修）**：qa/01-download-engine-qa.md QA-DE-09 操作字段沿 v1.3 前「添加 11 跳重定向 URL」口径未同步（规格场景 v1.3 上限 10 → 20、超限链长 = 21）；判据面（「重定向次数超限」）不受影响，漂移格复判以规格场景名为钦定依据，不阻塞；归 specifier/coder 轮同步。

### 实现定义值登记（累计覆盖为最新全量）
- D95–D107 沿袭有效（操作者否决窗口开放）。**本轮无新增 D 值**：执行层重建与复判属会话级测试面，产品行为零改动。

## 二、当前产出情况

### 本会话产物清单（20261206 hardender 四件套重建轮）
1. **APS 环境重建**：bb 1.13.230 → `.tools/bin/bb`；APS 仓 `acca33` clone → `.tools/Acceptance-Pipeline-Specification` + `project/qa/aps-mutator-equivalence-extension.patch` 干净应用；`bb test` 11 tests/51 assertions 全绿（与历轮基线恒等）。
2. **四件套重建**（`.work/tmp/aps/`，会话级资产不入归档，复现方法见下）：
   - `runtime.py`：IR 展开（Background + Outline 按行展开 + rows 列名陷阱 isinstance 防御）+ APS_AFFECTED 格键 `<stem>|<sidx>|<rowidx>|<col>` 单行执行（行内全格复核为第二道防线）+ closed 域外先拒 + open_int 界校验；exit 0/1/2 = survived/killed/infra。
   - `generator.py`：`<ir> <dir>` 两参数 + entry.py 嵌 IR + metadata/<slug>.json（slug = 全路径字母数字折叠连字符，与 mutator feature-metadata-slug 22 路径逐字对账恒等；feature_path 与 --feature 逐字一致）；implementation_hash = sha256(entry.py)。
   - `adapter.py`：NDJSON 持久 worker（job{id,feature_json,generated_dir,work_dir[,timeout]} → resp{id,outcome,output,error,duration(ns)}）+ base 推导上溯三级 + 差分定位单格（多格/结构差分 = 协议偏差 infra）+ 协议偏差五条登记于文件头 docstring（timeout 接受即忽略 / 单行收窄 / stem 经 APS_FEATURE_PATH 进程链注入等）。
   - `drive.py`：逐 feature bb gherkin-parser → generator → APS_BASELINE=1 基线先行（基线不绿不开工）→ mutator --level soft --equivalence-filter --json（--runner-worker 绝对路径、workers=1 前台串行）→ reports/<stem>.json + verdict-summary.json。
3. **column_schema.json（closed-域 / open_int 域值表，从规程重新推导）**：closed_table = 1171 格逐格原值单元素域物化（runtime 免 base IR）；open_int = {}（29 整数候选列经「宽判据先跑再裁决」逐列裁定 closed——无「非派生区分锚的纯输入域」，沿 20261122 二分定案）；closed 显式条目 = 空（二分定案下无多合法值格）；17 FILTERED 指向 project/qa/equivalence-filter.json；derivation 台账 = 22 feature 场景↔QA 用例行绑定 + 漂移场景逐列 kind/证据源（qa-row/qa-doc/runner/feature-embedded）——无一值系语义猜测拼装。推导器 `derive_schema.py` 可复跑（输出 coverage: ALL drift columns covered）。
4. **合成探针族 19/19 全过**（`.work/tmp/aps/probe_suite.py`）：slug 双版恒等 / 基线绿双路 / closed 阳性杀 + 无操作存活 / open_int 界内活·界外杀·非整数杀 / closed 集合双向 / stem 失配·缺列·多格差分·坏行 infra / adapter e2e；校准跑 = features 副本 16 变异体 16 killed / 0S / 0E（真实工作区零接触）。
5. **漂移 348 格复判收口**（`.work/tmp/aps/run/20261206-103526/reports/`）：全量 22 feature 前台串行（操作者指令），total=348 killed=348 survived=0 errors=0 filtered=17 skipped_scenarios=175 skipped_mutations=806 reused_features=11；逐 feature 漂移面与 20261206/07 登记逐项恒等；跑后 `git checkout -- project/features/` 恢复字节原样，哨兵探针复跑漂移面确定性复现 348。
6. **经验沉淀**：notes/testing.md 新节（closed_table 物化设计 / 探针先行 + 副本校准 / APS_FEATURE_PATH env 断链 / IR 文件名纪律 / entry 模板 format 花括号陷阱 / QA id 两族正则 / rows 列名陷阱现役实证 / 行内复核 / 收口账对账锚）+ INDEX.md 同步。

### 验证证据（四要素①：本地验证命令清单，按序，cwd = swarm 根，前台串行）
| 序 | 验证项 | 结果 | 命令 |
|---|---|---|---|
| 1 | APS 工具链 | 11 tests / 51 assertions / 0F | `(cd .tools/Acceptance-Pipeline-Specification && PATH=$PWD/../bin:$PATH bb test)` |
| 2 | mutator 复用/漂移面（哨兵确定性） | TOTAL-EXEC=348 | `cd .tools/Acceptance-Pipeline-Specification && bb .work/tmp/aps/probe_drift.bb` |
| 3 | schema 推导复跑 | coverage: ALL drift columns covered；int-pool 29/29 | `python3 .work/tmp/aps/derive_schema.py` |
| 4 | 合成探针族 | 19 passed / 0 failed | `python3 .work/tmp/aps/probe_suite.py` |
| 5 | 全量复判 | total=348 killed=348 survived=0 errors=0 filtered=17 reused_features=11 | `python3 .work/tmp/aps/drive.py`（串行前台 ~1min） |
| 6 | feature 字节原样 | git status 干净 | `git checkout -- project/features/ && git status --short project/features/`（复判后恢复，回写 = stamp/manifest 正常行为） |

注：本轮零产品面改动 → bin/g_live/clippy/CRAP/DRY 基线数字沿袭上轮 handoff（bin 1445P/0F、g_live 1030P、CPD 233、CRAP 9.38），未复跑（无接触面）。

### 会话运行时产物位置与复现方法（四要素②）
- 位置：`.work/tmp/aps/`（四件套 py 四件 + column_schema.json + derive_schema.py + probe_suite.py + probe_drift.bb + run/<时间戳>/reports/）。**complete 会清除 .work/tmp——本轮已另行打包为交付附件**（随归档一并移交操作者，见移交建议）。
- 复现（跨沙箱重建口径，沿 notes:928 契约）：①装 bb 至 .tools/bin + clone APS（gh acca33）+ 应用 qa/aps-mutator-equivalence-extension.patch + bb test；②`python3 .work/tmp/aps/derive_schema.py`（先 bb 产 22 份 IR 至 .work/tmp/aps/irs/<stem>.json——**文件名必须 <stem>.json**）→ column_schema.json；③`python3 .work/tmp/aps/probe_suite.py` 全过；④`python3 .work/tmp/aps/drive.py` → 期望账目 = 本轮收口账（348/348/0/0/17/11）。手动单 feature 探跑必须带全 env：APS_FEATURE_PATH/APS_SCHEMA/APS_FEATURES_DIR（缺 APS_FEATURE_PATH = 全部 job infrastructure_error，fail-loud 正确行为）。
- 期望值锚（重建后复判的验收口径）：逐 feature total = 漂移面登记值（152/62/66/22/18/10/10/3/2/2/1），killed=total，Survived=0，Errors=0，FilteredEquivalents=17（retry 6/modify-task 4/ui-conns 3/slots 2/named 1/cmd 1），reused_features=11，守恒式 total+skipped_mutations=1154。

### feature 注释块与差分复用注意事项（四要素③）
- 22 个 feature 头部携带工具自管理 stamp/manifest 注释块（`# mutation-stamp: sha256=…` + `# acceptance-mutation-manifest-begin/end`）——宪法允许的工具注释，verdict 运行会回写更新；跑后以 `git checkout -- project/features/` 恢复字节原样。
- soft 级复用判据（mutator manifest-entry-reusable?）：feature_path 与 --feature 逐字一致 + feature_name/background_hash 恒等 + 场景名/scenario_hash 恒等 + 存档 Survived=0 且 Errors=0 + mutation_count 可复算（= 当前 discover 数 − filter 命中数）+ equivalence_filter_hash 恒等（soft 不比 implementation_hash）。任一失配 = 该场景如实重执行（fail-loud）。
- 13-http-turbo 当前 skip 面 = 0（22 场景全漂移）；复判后若保留回写，下轮 soft 将全复用——按本轮口径跑后恢复字节原样即可维持哨兵可复现性。

### 等价突变体清单及失效条件（四要素④）
- 17 格 FILTERED（`project/qa/equivalence-filter.json`，四元匹配 feature+path+original+mutated）：retry-backoff 6（retry_after 10→14/60→68/90→99/120→112、status 403→399/404→401）、modify-task 4（concurrency 3→6/2→9、before 4→1/0→9）、ui-conns 3（secs 12→9/8→11、conns 16→7）、slots-queue 2（slots 2→5/5→9）、named-proxy 1（port 18766→18767）、cmd-window 1（extra_lines 0→2）。执行前滤选、不进 total。
- 失效条件（filter 文件逐条携带 invalidation）：feature 编辑致 IR 索引漂移 / δ 逻辑变化 / 规格新增区分性断言或校验边界——任一发生即四元失配，如实回退为执行判定（closed 缺省域会将其杀灭，非等价存活率维持 0）。
- 本轮复判佐证：漂移 feature 中 filter 命中格（retry 6/ui-conns 3）全部落在复用场景（s4/5/6、s4/8/12），漂移场景无 filter 重叠——348 执行数与登记漂移面逐项恒等的结构性原因。

### 对账口径
- 复判账目：348 executed（=漂移面 Σ152+62+66+22+18+10+10+3+2+2+1）+ 806 skipped（复用场景变异体）= 1154 = Σ discover muts − 17 filtered，恒等自洽。
- 17 filtered 分布与 equivalence-filter.json 逐条对上（retry 6/modify 4/ui-conns 3/slots 2/named 1/cmd 1）。
- 复用面：11 feature executed=0（integrity 12/slots 9/throttle 11/tui 12/named 18/modify-task 10/cmd 3/add-bt 9/modify-bt 9/anti-leech 5/trackers 5 场景复用，skipped_scenarios Σ=175）。
- 产品行为面：零改动（本轮全部产物位于 .work/tmp/aps/ 与 notes/handoff 文档面）。

### 待办与待批（未决项）
- **无本角色在册待办**：⑫ 已销项；①③④⑤⑥⑦ 沿袭登记（①⑤ 归 QA/specifier，非本角色职责）。
- **⑬观察项（登记供操作者裁决，非本角色可修）**：QA-DE-09 操作字段「11 跳」沿 v1.3 前口径（规格 21 跳/上限 20）；同步归 specifier/coder 轮。
- **四件套归属确认（操作者已裁决项的执行反馈）**：操作者本轮指令已将重建轮归属 hardender 并执行完毕；后续若需常态化复判，drive.py 单命令可复跑（见复现方法④）。

### 移交建议
- 下一会话优先级建议：13-http-turbo runner 构建轮（QA，①首位欠账——本轮 13-http-turbo 漂移格仅 qa/13 文档单源绑定）→ 规格文字收口轮（⑤ + ⑬，specifier）。
- 归档附件：swarm 归档 tar.gz（CONSTITUTION.md/packs/bin/project）+ 本轮会话级产物包（四件套 + column_schema.json + 探针 + 复判 reports，位于 .work/tmp/aps/，complete 会清除故另行打包）——两件均已复制至操作者指定的 download 目录。
- 回归确认复用四要素①命令清单（复判期望账目 = 本轮收口账）。
- 变异续跑口径沿袭上轮（cargo-mutants 分块前台落盘 + ledger 并集 + fn 体替换定位行 = 签名行 +1）。
