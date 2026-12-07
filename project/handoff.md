# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/QA（20261207，⑱⑲ 待批裁决轮——操作者授权自裁，规格 v1.68 收口 + 遗留终态）——已完成**
> 路径：specifier ✓ → coder ✓ → cleaner ✓ → architect ✓ → hardender ✓ → QA ✓ → coder（修改任务三 bug 修复轮）✓ → coder（BT 勾选分块视图修复轮）✓ → coder（HTTP 并发热调收敛轮）✓ → cleaner（chunk_done 收敛轮）✓ → architect（遗留清理轮）✓ → architect（测试基建迁移轮）✓ → hardender（20261205 变异加固轮）✓ → hardender（20261206 遗留清理轮，⑩软 Gherkin 收口）✓ → hardender（20261207 补杀收敛轮，⑪补杀 + ⑧深收敛）✓ → hardender（20261206 四件套执行层重建 + 漂移 348 格复判轮）✓ → specifier（20261206 遗留项收口轮，⑤⑬ 规格文字收口）✓ → specifier（⑭ mission 修订注记结案轮）✓ → hardender（⑯ 销项轮）✓ → QA（⑮ runner 同步 + ① 13-http-turbo 20 场景 runner 构建 + CRAP/DRY 终验轮）✓ → **QA（本轮，⑱⑲ 裁决 + 遗留终态）** ✓
> 会话：six-pack-QA-20261207-ruling（上游交接 = handoff.md 历史总账 + 操作者 chat 指令「待批内容按代码目前的实现和合理性，你自行裁决，继续 QA 轮，解决遗留与待批」）
> 环境：nightly 1.102.0-nightly（rust-toolchain.toml 钉定；rustup 双工具链在位）；bin 1445P/0F + clippy 0 + fmt clean + fixture 42P（上轮证据，rust 树位级等同）；13 套件 18P + 2S（上轮全量）+ 本轮受影响 2 用例复跑 P；PMD 7.29.0 重装（gh-proxy 2.1MB/s）
> 本轮任务（操作者指令）：⑱（QA-HT-19 cap 值）+ ⑲（QA-HT-16 公式张力）按代码实现与合理性自行裁决；遗留受限项逐项复核销项；全程前台串行

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器。需求权威 = `mission.md`（v1.69）+ `mission/phase-05.md`（v1.6）+ `mission/phase-01.md`；ezr 不做旧版本兼容沿袭（操作者重申）。
- 本轮任务：⑱⑲ 待批项裁决（操作者授权 QA 按「代码目前的实现和合理性」自行裁决）——两项均为 **实现维持零改动、features/qa 规格表述收口**；遗留受限项终态复核。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| （历轮至 QA ⑮+① 终验轮） | 规格三层 + 产品端实现 + 四轮 bug 修复 + 测试基建迁移 + 变异加固（263 体差分）+ ⑨⑪补杀 + ⑧mock fixture 四单源收敛 + ⑫四件套执行层重建 + 漂移 348 格复判 + ⑤⑬⑭ 规格与 mission 文字收口 + ⑯ 三锚重推 + 20 场景 runner 交付 | 已交付（历轮 handoff 归档） | bin 1445P/0F + clippy 0 + 软变异 352/352/0/0 + bb test 51 断言 + 13 套件全量 18P + 2S |
| **QA 裁决轮（本轮，20261207）** | ① ⑲ 裁决落地：features/13 v1.68（场景 16 公式改述「初始并发拨号上界」+ planner 懒增长收窄注记）+ qa/13 v1.68 同步 + runner docstring + notes/testing.md；② ⑱ 裁决落地：features/13 v1.68（场景 19 学习上限语义增注：= 被拒时刻在收连接数，拓扑敏感实测 3；例列 cap = fixture 拒绝阈值）+ qa/13 v1.68 同步 + runner docstring + notes/testing.md；③ 遗留终态复核（⑰⑦②④⑥，见下）；④ PMD 重装 + CPD 双语言复扫；⑤ notes/environment.md PMD 条目漂移更新 | 已交付 | QA-HT-16 P（17.2s）+ QA-HT-19 P（77.3s）；python CPD 68 组与基线精确一致、修订面零克隆；rust CPD 252 组（csv 253 行含表头，与历轮「253」差 1 = 行/组计数约定，树位级等同） |

### 裁决记录（⑱⑲ 终态，操作者授权自裁）
- **⑲ 裁决：实现维持，规格表述修订（features/13 v1.68）**。依据：`planner::initial_connections = min(并发, ⌈size/64KiB⌉)（至少 1）` 与 phase-05 FR-05-01 原文**逐字一致**，planner/tests.rs 两组单测钉定边界与单调性；不可切分臂收窄非产品缺陷，而是 planner assign 语义的自然结果（worker.rs:51-54——assign 无工作即退、**拨号前**退出零请求，fixture 证据 = HT-16 不可切分臂全程恰 1 请求）。合理性：坡道公式本义 = 拨号资源上界（小文件不开满并发），实际并发由 planner 工作量决定——「上界」与「有效并发」两个量纲并存自洽；歧义仅存在于 features 层例列（conns_cap=1 与公式 4 并存同场景），修订措辞而非改代码为正解。修订内容：Then 句改述「初始并发拨号上界」+ 注记懒增长收窄（可切分臂首波到达数 = 上界；不可切分臂无工作坡道连接拨号前退出、fixture 零额外请求，有效初始并发 = conns_cap = 1）。
- **⑱ 裁决：实现维持，规格表述修订（features/13 v1.68）**。依据：`HostLimits::refused` 语义 = cap := 被拒时刻在收连接数（max(1) 下限）+ 在收数上浮修正，与 phase-05 FR-05-07 原文（「被拒时记录『被拒时在收连接数』为上限候选」「上限随在收数上浮修正」）**逐字一致**，hosts.rs 单测 `refusals_teach_the_most_that_worked` 钉定（含 working=3 上浮断言）。合理性：学「实际成功过的最大并发」比镜像 fixture 拒绝阈值更稳健——不会学到低于已证可行的值（MDM 同源语义）；规格例列 cap=2 把「fixture 拒绝阈值」与「引擎学习值」混同，学习值拓扑敏感（本 fixture 拓扑 = 探测流持续在收 + 坡道竞速 → 实测 3）。修订内容：Then 句增注学习上限语义与实测值口径，Retired{host, cap} 记号中 cap 注明 = 学习上限；runner 断言（rejected==2 / steady≤3 / peak2≤3）与实现口径一致，零改动。

### 遗留受限项（终态）
- **② CPD 存量口径（终态刷新）**：本轮实测 rust 252 组（csv 253 行含表头；历轮「253」与本次差 1 属行数/组数计数约定，rust 树经 mtime 证明位级等同上轮，无克隆增减）+ **python 68 组与基线精确一致**；修订面 suite_http_turbo.py 在 python 克隆表中**零命中**；download.rs↔flow.rs 1 组 MDM 期存量不变。
- **④ 单流降级路径不感知代理热切（维持登记）**：不变，实际影响面 ≈ 0。与 feature v1.39 自洽：场景 03 前提为「多块文件」，不覆盖单流臂——登记性质为等价缺口备忘非缺陷。
- **⑥ handoff 总账自洽纪律（维持有效）**：总账数字必须能从分项明细复算自洽。
- **⑦ supervise comp=9 / worker 退场区 CRAP（维持登记，证据沿袭）**：本轮 rust 树位级等同上轮（mtime 证明：project/ezr/src 无文件新于上轮归档包）→ 上轮 CRAP 证据原样沿袭（行覆盖 95.2%，锚 mouse.rs:178=77.09 恒等，fresh() 13.75，无新热点）；llvm-cov 两段 ≥580s×2 重跑对零改动树零信息增益，本轮不重跑（诚实声明，非跳过）。
- **⑰ HT-10 稀疏 S（维持登记，口径精确化）**：沙箱 fs（非 ntfs3）上产品走 FR-05-10 规格内回退链——mark_sparse（ntfs3 xattr）失败 → fs2 posix_fallocate **全额物理分配** → set_len，du 立即满额 = **规格内现象非缺陷**（fs2 源码 posix_fallocate 核证；单测 mark_sparse_on_ext4_is_rejected_gracefully 钉定优雅回退）。**升 P 前提精确化**：仅在稀疏标记可成功的 fs（Linux ntfs3 / Windows NTFS，或回退链上 du 能反映稀疏的 fs）复跑自动升 P；ext4/overlayfs 桌面环境复跑仍为 S（du 满额属规格内回退行为）。qa/13 QA-HT-10 内嵌判据「若文件系统不支持稀疏则记 S」口径已覆盖，无需改动。
- 已销项归档：③测试基建迁移；⑤QA-MT-03 绕过（⑮ 随 v1.39 直测销项）；⑬QA-DE-09；⑭mission 观察项；⑯APS 环境重建；①13-http-turbo runner 欠账；**⑱⑲（本轮随裁决落地销项）**。

### 实现定义值登记（累计覆盖为最新全量）
- D95–D107 沿袭有效（操作者否决窗口开放）。本轮无新增 D 值：产品行为面零改动（⑱⑲ 裁决均为规格表述收口，实现语义即 phase-05 FR-05-01/FR-05-07 原文）。

## 二、当前产出情况

### 本会话产物清单（20261207 QA 裁决轮）
1. **`features/13-http-turbo.feature` v1.68**：v1.68 修订注（裁决轮口径 + 授权来源）+ 场景 16 Then 句改述（拨号上界 + 懒增长收窄）+ 场景 19 Then/And 句增注（学习上限语义、例列 cap = fixture 拒绝阈值、Retired cap = 学习值）。
2. **`qa/13-http-turbo-qa.md` v1.68 同步**：v1.68 同步注 + QA-HT-16/QA-HT-19 判据列同步修订（与 features/13 同轮同口径）。
3. **`qa/runners/suite_http_turbo.py`**：_case_16/_case_19 docstring 更新为「已裁决」口径（断言零改动）。
4. **`notes/testing.md`**：两处登记语随裁决收口（产品缺口② cap 语义、拨号经济学 HT-16 公式注记）。
5. **`notes/environment.md`**：PMD 下载条目漂移更新（gh-proxy 2.1MB/s 单段直拉 + 解压目录名陷阱）。
6. **PMD 7.29.0 重装**（.tools/pmd-bin-7.29.0，zip 完整性探针 + chmod 启动器）。

### 验证证据（交接四要素①：本地验证命令清单，按序，cwd = swarm 根，前台串行）
| 序 | 验证项 | 结果 | 命令 |
|---|---|---|---|
| 0 | 工具链 | nightly 1.102.0-nightly（rust-toolchain.toml 钉定，双工具链在位） | `rustup show`（project/ezr 内） |
| 1 | 二进制重建（target/ 已被上轮 complete 清理） | 2m04s 零警告 | `cargo build --bin ezr --bin ezr-fixture`（CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0） |
| 2 | QA-HT-16（⑲ 裁决面） | P（17.2s） | `(cd project/qa/runners && QA_ONLY=QA-HT-16 python3 suite_http_turbo.py)` |
| 3 | QA-HT-19（⑱ 裁决面） | P（77.3s） | `(cd project/qa/runners && QA_ONLY=QA-HT-19 python3 suite_http_turbo.py)` |
| 4 | CPD rust | 252 组 / 修订面零命中 | `pmd cpd -d project --language rust --minimum-tokens 70 --format csv`（PMD 7.29.0） |
| 5 | CPD python | 68 组 = 基线精确一致 / suite_http_turbo.py 零命中 | `pmd cpd -d project --language python --minimum-tokens 70 --format csv` |
| 6 | rust 树位级等同证明 | src 无文件新于上轮归档 | `find project/ezr/src -newer <上轮归档.tar.gz> -type f`（空输出） |

### 对账口径
- 13 套件总账 = 上轮全量 18P + 2S（0F）不变；本轮受影响 2 用例（HT-16/HT-19）单测复跑均 P——总账与分项复算自洽。
- 产品面零改动：bin 1445P/0F + clippy 0 + fmt clean + fixture 42P 沿袭上轮证据（rust 树位级等同，mtime 证明），本轮不重跑（重跑对零改动树零信息增益，诚实声明）。
- 规格面改动仅 features/13 + qa/13 两文件（v1.68 表述收口），其余 20 个 features 文件与 12 份 qa 规程 pristine；mission.md / mission/ 零改动（QA 只读纪律）。
- CPD python 68 组与基线**精确一致** = 修订面零克隆的直接证据；rust 252 组与历轮「253」差 1 = 行/组计数约定（csv 行含表头），树位级等同无克隆增减。

### 交接四要素②③④（沿袭口径重申）
- ② 会话运行时产物：CPD csv（.work/tmp/qa-cpd-rust.csv / qa-cpd-python.csv）为会话级度量证据，complete 随会话清除；复现命令见验证证据表。PMD 重装落位 .tools/pmd-bin-7.29.0（跨会话工具缓存）。
- ③ 13 套件分批复跑口径：`QA_ONLY=QA-HT-01,...`（逗号点名）——全量单命令超沙箱 10min 前台窗，分批与 RB/TP 套件同款。
- ④ 等价突变体清单沿袭不变（FILTERED 17 = equivalence-filter.json 单源承载；本轮零规格语义改动，仅表述收口）。

### 待办与待批（未决项）
- **无**。⑱⑲ 已随本轮裁决落地销项；⑰⑦②④ 均为登记性受限项（终态见遗留清单），无 blocked 事项。
- 操作者指令「遗留与待办在 CHAT 详述」的答复：两项裁决理由与遗留终态已在本 CHAT 答复与 handoff 本节同步详述。

### 移交建议
- six-pack 链（specifier → coder → cleaner → architect → hardender → QA）全部走完，⑱⑲ 待批项清零、遗留全部收敛为登记性终态：规格、实现、加固、终验四层账目齐平，**工作流完结**。
- 如续跑新需求：按宪法「不自动流转」，由操作者显式 `bin/swarm begin <工作流>/<角色>` 开新会话（上游交接 = 本 handoff）。
