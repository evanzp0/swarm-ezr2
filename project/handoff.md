# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/specifier（20261229-2 spec 三层同步欠账收口轮：D173 choker reject 义务面落地口径改写）**
> 路径：specifier → coder 四轮 → cleaner → architect → hardender 20261224..26-2 ✓ → hardender 20261227（中断保存）→ hardender 20261228 → hardender 20261228-2 ✓ → QA 20261228 ✓ → specifier 20261229 ✓ → coder 20261229 ✓（D173 实现）→ **本轮 specifier 20261229-2**
> 会话：six-pack-specifier-20261229-2（上游交接 = coder 20261229 handoff 遗留受限项「spec 三层同步欠账（specifier 面）」+ 操作者 chat 指令：「执行 six-pack/specifier……解决遗留问题（含 spec 三层同步欠账归 specifier 轮）；ezr 不需要兼容旧版本；遗留问题在 CHAT 详细描述」）
> 环境：全新沙箱（续 20261229 环境口径重建）。仓库落位 /home/z/my-project/swarm-ezr2；**符号链接桥 /home/z/swarm-ezr2 → /home/z/my-project/swarm-ezr2 已重建**（沙箱回收丢失；套件断言短路径几何依赖，勿删）。bb 1.13.233 落 .tools/bin/bb（sha256 验证通过，调用前 export PATH）；APS 仓落 .tools/Acceptance-Pipeline-Specification（clone 后已 apply mutator 等价扩展 patch）。RAG 索引重建（300 文件 / 3207 分块，status 健康）。**Rust 工具链本沙箱未重建**（本轮零产品改动无编译验证需求；runner 臂实装轮按 notes/environment.md 既有协议重建：rustup + 钉版 nightly-2026-12-20 + rsproxy + lld 桥 + venv pyte/wcwidth/torf/libtorrent==2.1.3/bencodepy）。顺序执行不并发、全程前台。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 + BT 引擎 + TUI + libtorrent crate 协议核心）。需求权威 = `mission.md` + `mission/phase-01..05.md`；ezr 不做旧版本兼容。
- ezr-demo：仓内演示原型（永久豁免六包各角色）。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| 历轮至 QA 20261228 | 规格三层 + 产品全量实现 + 修复族 + 测试 + 27 套件全量实跑 + CRAP/DRY 双锚 | 已交付（归档沿袭） | 上轮口径 |
| specifier 20261229 | spec 三层同步（leech_ban_minutes v1.70、两层封禁语义 FR-02-30 v1.32、DW-03-XH 实时累加改判三层同步、runner XH 臂 skip→断言） | 已交付 | 上轮口径（APS 0/0、trackers_discovery 3P/0F/0S） |
| coder 20261229 | ①DHT/LSD 来源并入已连接 peer 连接面（FR-03-13「来源集实时累加」实现收口：engine/mod.rs `merge_connected_source` + DHT/LSD select 臂）；②choker reject（D173）落地：peerwire.rs Request 终 reject 臂改 `else if st.fast` | 已交付 | 两新单测先红后绿；workspace 3286P/0F；fmt/clippy 0/0；受影响七套件 71P/0F/2S（S = PL-02-LOCALNET / AL-07 沿袭） |
| **specifier 20261229-2（本轮）** | spec 三层同步欠账收口：phase-03 v1.12（FR-03-10④ + D130③ 义务面口径按实现改写）+ features/16 v1.4（场景 04「本端发送 choke」臂注记四处）+ qa/16 v1.3（落地注 + 行为口径 + QA-EF-04 臂判据三处）；runner 观察臂立项登记（qa/16 v1.3 落地注） | 已交付（产品与 runner 代码零改动） | APS parser + dry-checker exit 0，findings 13/49 与 HEAD 基线逐项一致（零新增零移除）；RAG 索引健康 |

### 遗留受限项（当前有效）
- **沿袭登记（非本轮新增）**：QA-PL-02-LOCALNET、QA-HT-10 稀疏兜底、QA-AB-07 规程钦定退役、QA-MG-07 demo 豁免、QA-HT-09 类沙箱 4G/2 核约束（当期沙箱 8G/2 核，构建与实跑无碍）、QA-AL-07 runner 现行为 S（TEST-NET 192.0.2.x 沙箱不可达）。
- **spec 三层同步欠账（coder 20261229 登记，specifier 面）——本轮全部收口**：FR-03-10④、features/16 场景 04 臂注记、qa/16 立项注/落地注三处口径已按实现改写（退役口径以新版本注记声明，v1.9 与 20261222-4 历史修订注按先例保留原貌）；全库检索复核 live 条款零残留。
- **Rust 工具链与 venv 本沙箱未重建**：影响面 = 仅套件实跑/编译类验证轮（本轮无此类需求）；重建协议沿 notes/environment.md 与历轮 handoff 记录。

### 实现定义值登记
- 三判据阈值维持 D67 实现定义值；leech_ban_minutes 默认 60（config.rs DEFAULT_LEECH_BAN_MINUTES），校验 = min1_val fail-fast。
- 本轮无新增实现定义值（纯规格文本轮）：choker reject 义务面为规格钦定义务面实现（BEP-6 MUST 映射），无自由裁量契约值；语义矩阵锚定 notes/architecture.md coder 轮条目与 peerwire.rs 服务矩阵 allowed = (!am_choking ∨ (fast ∧ allowed_fast)) ∧ !upload_paused。

## 二、当前产出情况

### 本会话产物清单
- `project/mission/phase-03.md`：标题升 **v1.12**；新增 v1.12 修订注（义务面落地收口 + 规格三层同步登记）；FR-03-10④ 与 D130③ 两处原位改写——新口径 = 义务面落在 choke/上传暂停态下的入站 request 终态回执：fast 对端一律回 RejectRequest（未持有/非法长度亦然，request 必应答闭环；reject 面零上传计账零违规计数），allowed fast 例外走正常服务面（上传暂停时例外面一并收口为 reject），非 fast 静默丢弃（向下兼容）；choke 转换时刻零 reject 面（不补发既有在飞）不变。
- `project/features/16-bep10-fast.feature`：升 **v1.4**——场景清单行（-04 摘要）+ 头部行为口径 + 新增 v1.4 修订注块 + 场景 04「本端发送 choke」Then 臂注记，四处同步；「结构缺席登记未来可选（D173 受限口径①）」退役。
- `project/qa/16-bep10-fast-qa.md`：升 **v1.3**——新增本轮落地注（义务面矩阵 + runner 观察臂立项）+ 行为口径行补「choker 停发态入站 request 必回执」+ QA-EF-04「本端发送 choke」臂判据注记改判（单测载体更新为 choked_fast_peer_requests_get_reject_not_silence 四臂矩阵），三处收口。
- `.tools/`：bb 1.13.233 + APS 仓（含 mutator 等价扩展 patch）本沙箱重建（工具缓存，不进归档）。
- `/home/z/swarm-ezr2` 符号链接桥重建 → `/home/z/my-project/swarm-ezr2`。
- `.work/plan.md` 勾选账目；本文件重写。产品代码与 qa/runners 代码零改动。

### 验证证据
| 验证项 | 结果 | 命令（cwd = /home/z/my-project/swarm-ezr2，APS 调用需 export PATH="$PWD/.tools/bin:$PATH"） |
|---|---|---|
| APS 结构检查（features/16 v1.4） | exit 0；findings 13 / steps 49，与 HEAD 基线逐项一致（零新增零移除——注记级改动结构中性） | `(cd .tools/Acceptance-Pipeline-Specification && bb gherkin-parser <abs-feature> <abs .work/tmp>/16.json && bb gherkin-ir-dry-checker <abs ir> <abs .work/tmp>/16.dry.json)`；基线 = `git show HEAD:project/features/16-bep10-fast.feature` 同两步（testing.md「APS dry-check 基线对比」口径） |
| RAG 索引 | 300 文件 / 3207 分块建立，status 健康（退出码 0） | `bin/rag/rag index project --types py,md,rs,feature,toml && bin/rag/rag status` |
| 产品面 | 零改动 → 承接 coder 20261229 轮验证口径：workspace 3286P/0F、fmt/clippy 0/0、受影响七套件 71P/0F/2S | 上轮 handoff 验证证据表沿袭 |
| 退役口径全库复核 | live 条款零残留（命中仅退役声明与历史修订注） | `grep -rn "受限口径①\|结构缺席\|未来可选" project/ --include="*.md" --include="*.feature"` |

### 对账口径
- 上游登记三处 spec 欠账 → 三处全部收口（phase-03 FR-03-10④ + D130③ / features/16 v1.4 / qa/16 v1.3）；数字口径：phase-03 两处条款句 + 1 条新版本注记，features/16 四处，qa/16 三处 + 1 条新落地注，均可从上表清单逐项复算。
- APS findings 对账判据 = 零新增（testing.md 既有条目口径），实测为数值恒等 13→13 且成员集合相等。

### 待办与待批
- **待批**：①**QA runner choker reject 观察臂立项**（qa/16 v1.3 落地注登记）：QA-EF-04 新增「本端发送 choke 后 fixture 向本端发 request → 观察 RejectRequest 回执（未持有/非法长度亦然；allowed fast piece 照常获得 piece；非 fast 臂静默可选）」观察臂——mini_ext_peer.py 已具备 request 编排与 Reject 断言载体，实装实跑归 coder/QA 专项轮（操作者批准即启动；本轮产品与 runner 代码零改动，specifier 不越权改 runner）；②**跨项目通用经验沉淀建议**（沿 coder 20261229 轮移交，批准后由工具侧维护）：`packs/_common/notes/rust.md` 增「async 闭包捕获 &mut 跨 await = 生命周期逃逸编译错，表驱动测试用本地 macro_rules! 跑表」条目。
- 开放项：27 套件全局总账复算（QA 轮）；历轮受限登记沿袭。
- 本轮无阻塞、无未决澄清（操作者授权「自行决策」范围内全部收口；mission.md 未动——用户欠账清单仅指名 mission/phase-03.md）。

### 移交建议
- 建议下一轮按待批①实装 runner 观察臂：`six-pack/coder`（suite_bep10_fast.py + mini_ext_peer.py 观察臂与实跑验证，产品代码预期零改动；Rust 工具链与 venv 需先按 notes/environment.md 重建）；或按需 `six-pack/cleaner`（本轮纯注记改动，无已知 DRY 债）。全量 27 套件回归归 QA 轮。
- 是否续跑由操作者显式决定（宪法「不自动流转」）。
