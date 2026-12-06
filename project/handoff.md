# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/hardender（20261206 ⑯ 销项轮，APS 环境重建与复判锚重推）——已完成**
> 路径：specifier ✓ → coder ✓ → cleaner ✓ → architect ✓ → hardender ✓ → QA ✓ → coder（修改任务三 bug 修复轮）✓ → coder（BT 勾选分块视图修复轮）✓ → coder（HTTP 并发热调收敛轮）✓ → cleaner（chunk_done 收敛轮）✓ → architect（遗留清理轮）✓ → architect（测试基建迁移轮）✓ → hardender（20261205 变异加固轮）✓ → hardender（20261206 遗留清理轮，⑩软 Gherkin 收口）✓ → hardender（20261207 补杀收敛轮，⑪补杀 + ⑧深收敛）✓ → hardender（20261206 四件套执行层重建 + 漂移 348 格复判轮）✓ → specifier（20261206 遗留项收口轮，⑤⑬ 规格文字收口）✓ → specifier（⑭ mission 修订注记结案轮）✓ → **hardender（本轮，⑯ 销项）** ✓
> 会话：six-pack-hardender-20261206-aps-reanchor（上游交接 = handoff.md 历史总账 + 操作者 chat 指令「执行 six-pack/hardender，清理本角色遗留待办，续跑 ⑯」）
> 环境：bb v1.13.230 + APS（patch 后）重建完成（.tools/）；bb test / dry-check / 软变异复判三锚全部重推；零产品面、零 Gherkin 规格面改动
> 本轮任务（操作者指令）：⑯ 销项——①bb test 基线；②dry-check 03-modify-task 基线对比；③软变异复判重推期望值锚；全程前台串行

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器。需求权威 = `mission.md`（v1.69）+ `mission/phase-05.md`（v1.6）+ `mission/phase-01.md`；ezr 不做旧版本兼容沿袭（操作者重申）。
- 本轮任务（操作者指令）：⑯ APS 环境重建与复判锚重推销项——bb v1.13.230 + APS（含等价过滤器扩展 patch）重建后，三锚（bb test / dry-check 基线 / 软变异复判期望值）全部重推。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| （历轮至 specifier ⑭ 结案轮） | 规格三层 + 产品端实现 + 四轮 bug 修复 + 测试基建迁移 + 变异加固（263 体差分）+ ⑨⑪补杀 + ⑧mock fixture 四单源收敛 + ⑫四件套执行层重建 + 漂移 348 格复判 + ⑤⑬⑭ 规格与 mission 文字收口 | 已交付（历轮 handoff 归档） | bin 1445P/0F + g_live 1030P + clippy 0 + arch_check 20 规则 + CPD 233 + 软 Gherkin 漂移面 348 全杀 + bb test 51 assertions + Go 兜底 dry-check 修订版 7 ⊆ HEAD 9 |
| **hardender ⑯ 销项轮（本轮，20261206）** | bb v1.13.230 运行时 + APS 仓（patch 后）重建（.tools/，工具缓存不进归档）；project/notes/ 三文件经验沉淀（environment.md / testing.md / INDEX.md）；handoff 重写 | 已交付 | bb test 11 测 51 断言 0F/0E（锚①）；dry-check bb 版 7 findings = Go 版锚精确复现（锚②）；软变异复判 352/352/0/0 + filtered 17 + skipped 802 + 守恒 1154（锚③，与 ⑯ 预期逐项精确一致）；产品源码零改动（pristine cmp + git status 0） |

### 遗留受限项（当前有效）
- **①13-http-turbo PTY runner 欠账（沿袭，移交首位）——归属 QA 执行层**：20 场景 runner 构建（判据 qa/13 v1.3 全文 + features/13 v1.67）；hardender SKILL 明令忽略 QA 套件；13-http-turbo 漂移格规程绑定仅 qa/13 文档单源。归 QA 轮或操作者另行指派。
- **②CPD 存量口径（沿袭）**：总数 233 = 产品侧 + 测试 fixture 侧（PMD CPD，min-tokens 70，EXIT=4 属正常）；supervisor/mod.rs 余 21 组维持现口径不再收敛。
- **④单流降级路径不感知代理热切（沿袭）**：不变，实际影响面 ≈ 0。与 feature v1.39 自洽：场景 03 前提为「多块文件」（分段路径），不覆盖单流臂——维持登记。
- **⑥handoff 总账自洽纪律（沿袭有效）**：总账数字必须能从分项明细复算自洽。
- **⑦supervise comp=9 / worker 退场区 CRAP（沿袭维持登记）**：llvm-cov 实测 0.8333 → CRAP=9.38；维持「调度核心连贯单元、拆分引入 7 参链违反参数链纪律」不拆登记。
- 已销项归档：③测试基建迁移；⑤QA-MT-03 绕过（20261206 收口轮销项）；⑬QA-DE-09 操作字段（同轮销项）；⑭mission 观察项（specifier 轮销项）；**⑯APS 环境重建与复判锚重推（本轮销项结案**——bb/APS 环境重建 + 三锚重推全部达成，见当前节）。

### 实现定义值登记（累计覆盖为最新全量）
- D95–D107 沿袭有效（操作者否决窗口开放）。本轮无新增 D 值：产品行为零改动、规格面零改动。

## 二、当前产出情况

### 本会话产物清单（20261206 hardender ⑯ 销项轮）
1. **工具缓存重建（.tools/，跨会话复用、不进归档）**：`.tools/bb-bin/bb`（babashka v1.13.230 静态包，gh-proxy.com 前缀下载）+ `.tools/bin/bb` 符号链接（上游钉死路径兼容桥接，源 → 目标 = .tools/bin/bb → .tools/bb-bin/bb）；`.tools/Acceptance-Pipeline-Specification/`（直连 clone，main 分支）+ `qa/aps-mutator-equivalence-extension.patch` 干净应用（bb/src/aps/mutation.clj +193、mutation_test.clj +147）。
2. **project/notes/ 经验沉淀**：`environment.md`（「双镜像 404=资产名漂移」结论修正——清单实名确认资产存在，404 属镜像侧瞬时漂移；range 206 探针定装法；bb/APS 重建时序）+ `testing.md`（closed 二分定案后四件套最小重建口径；差分复用判据校算表；mutator job 四键协议实测；漂移面稳态语义）+ `INDEX.md` 同步索引两行。
3. **本轮零产品面改动**：project/ezr 树与 project/features/ 22 文件 pristine cmp 字节级一致；git status 全树干净。会话级执行层（generator.py/adapter.py/drive_soft.sh，closed-singleton 域表机械物化）落 `.work/tmp/aps/`，随 complete 清除，复现方法见验证证据表注。

### 验证证据（交接四要素①：本地验证命令清单，按序，cwd = swarm 根，前台串行）
| 序 | 验证项 | 结果 | 命令 |
|---|---|---|---|
| 0 | bb 任务探针 | 4 任务在列（parser/dry-checker/mutator/test） | `export PATH=$PWD/.tools/bin:$PATH; (cd .tools/Acceptance-Pipeline-Specification && bb tasks)` |
| 1 | 锚① bb test 基线 | Ran 11 tests containing 51 assertions. 0 failures, 0 errors（历轮 patch 后口径精确一致） | `(cd .tools/Acceptance-Pipeline-Specification && bb test)` |
| 2 | 锚② dry-check 基线 | findings=7（3 near-duplicate score=1 + 4 possible-synonym score=0.5，全为中文分词假阳性 advisory）= Go 版 7 findings 基线锚精确复现，零新增 | `(cd .tools/Acceptance-Pipeline-Specification && bb gherkin-parser <abs>/project/features/03-modify-task.feature <abs>/.work/tmp/aps/03-modify-task.json && bb gherkin-ir-dry-checker <abs>/.work/tmp/aps/03-modify-task.json <abs>/.work/tmp/aps/03-modify-task.dry.json)` |
| 3 | 锚③ 软变异复判（校准探针先行） | 副本路径全执行 52/52 killed + 4 filtered（复用因 feature_path 失配全失效 = 已知答案校准）；域内 survived 臂阳性对照过（runner 双向判定证实） | `.work/tmp/aps/` 执行层 + `bb gherkin-mutator --level soft --equivalence-filter …`（见 testing.md ⑯ 节协议） |
| 4 | 锚③ 全量 22 feature soft 跑 | total=352 killed=352 survived=0 errors=0 filtered=17 skipped_scenarios=174 skipped_mutations=802 reused_features=10；守恒 352+802=1154=Σmuts−17filt | 逐 feature：parser → generator（closed-singleton 物化+基线自检）→ mutator `--level soft --equivalence-filter project/qa/equivalence-filter.json --json`；报告落 `.work/tmp/aps/reports/<stem>.json` |
| 5 | 03-modify-task 场景 03 重执行样本 | 4 格全 killed（`1876x`/`x连`/`proxyxa` dither 形态，逐格 closed-singleton 域外先拒）；mutator 回写 manifest：场景 03 新哈希条目（2a74fee6…，Killed=4）+ 其余 9 场景复用合并 + background/filter hash 恒等 | `.work/tmp/aps/reports/03-modify-task.json`（回写证据抓取于 checkout 前） |
| 6 | 产品零改动证明 | features 22 文件 + ezr 树 pristine cmp 字节级一致；`git status --short` = 0 行（checkout 恢复后） | `git checkout -- project/features/ && git status --short` |

### 对账口径
- 锚③ 与 ⑯ 预期逐项对账：killed 348→352（漂移面 +4 = 03-modify-task 场景 03 v1.39 改判格）✓；复用 feature 11→10（modify-task 退出全复用集）✓；skipped_mutations 806→802 ✓；skipped_scenarios 175→174 ✓；FilteredEquivalents 17 恒等 ✓；Σmuts 1171 恒定（规格格数不变）✓；守恒式 352+802=1154=1171−17 从分项复算自洽 ✓。
- 逐 feature 漂移面与历轮登记恒等（config-template 152/http-turbo 62/persistence 66/ui-pieces 22/resume-sidecar 18/add-task 10/reload-config 10/bt-engine 3/retry-backoff 2/ui-conns 2/download-engine 1）+ 本轮新漂移 modify-task 4——漂移面稳态语义（features/ checkout 恢复后历史漂移格每轮确定性重执行）见 notes/testing.md ⑯ 节。
- 本轮零产品面、零 Gherkin 规格面改动 → bin/clippy/CPD/CRAP/语言变异基线数字沿袭上轮 handoff（bin 1445P/0F、g_live 1030P、CPD 233、CRAP 9.38），未复跑（无接触面）。
- 上轮登记的「bb v1.13.230 双镜像 404（资产名漂移）」定性经本轮修正：资产存在（api.github.com 清单实名确认），404 属镜像侧瞬时漂移——Go 兜底口径与 bb 口径自此归一（bb 版可复现 Go 版全部锚定数字）。

### 交接四要素②③④（沿袭口径重申）
- ② 会话运行时产物：执行层四件套最小重建落 `.work/tmp/aps/`（generator.py closed-singleton 域表机械物化 + adapter.py NDJSON worker + drive_soft.sh 逐 feature 驱动 + reports/ 22 份 JSON）；complete 随会话清除，复现按 notes/testing.md ⑯ 节协议（notes 928 契约 + 本轮实测四键 job）。
- ③ feature 注释块与差分复用：stamp/manifest 由 mutator 自管理（本轮已回写并 checkout 恢复）；强制重跑删 feature 头部注释块；复用判据校算表（mutation_count=executable=Total、filter hash=sha256(filter 原始字节)、feature_path 逐字）见 notes/testing.md ⑯ 节。
- ④ 等价突变体清单及失效条件：沿袭不变（FILTERED 17 = equivalence-filter.json 单源承载；等价论证四则与失效条件见历轮 notes/testing.md，本轮零产品改动无新增）。

### 待办与待批（未决项）
- **⑮ QA 轮 runner 同步（移交，沿袭，归 QA 轮）**：suite_modify_task.py `_case_03` 移除「暂停→恢复」绕过、按 v1.39 判据直测（端点改道：目标 proxy 日志新请求 + 任务不暂停 + 连接数守恒 + 字节单调），其 docstring/注释中「偏差登记 handoff 待批」语随同步删除（待批项已随⑤结案）；suite_download_engine.py QA-DE-09 redirect=25→21 对齐规格边界例为**可选**（等价超限操作，非阻塞）。
- 本轮无 blocked 事项；无新增待批项（⑯ 已结案，hardender 归属遗留与待办清零）。

### 移交建议
- 下一会话优先级建议：QA 轮（⑮ runner 同步 + ①13-http-turbo runner 构建，两件可同轮）——hardender 侧无剩余待办；如需 further 加固可按历轮覆盖缺口登记（mutation-gap-registry.json）另立轮次，当前零存活/零缺口新增。
- 归档说明：本轮产物 = notes 三文件 + handoff 重写（随 tar.gz 归档）；.tools/ 不进归档（.gitignore 排除，重建按 notes/environment.md ⑯ 节时序，秒级）；.work/tmp/aps/ 执行层与报告为会话级运行时状态，complete 自动清除。
- 操作者指令「遗留与待办在 CHAT 详述」的答复以剩余两项为准：①（13-http-turbo runner 构建，归 QA 执行层）与 ⑮（QA runner 同步，归 QA 轮）——hardender 角色归属的 ⑯ 本轮已销项结案，CHAT 同步列出。
