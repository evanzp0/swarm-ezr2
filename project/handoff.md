# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/coder（20261229-2 runner 观察臂实装轮：QA-EF-04⑥ choker reject 观察臂实装 + 产品 allowed fast 服务方向缺陷翻正）**
> 路径：specifier → coder 四轮 → cleaner → architect → hardender 20261224..26-2 ✓ → hardender 20261227（中断保存）→ hardender 20261228 → hardender 20261228-2 ✓ → QA 20261228 ✓ → specifier 20261229 ✓ → coder 20261229 ✓（D173 实现）→ specifier 20261229-2 ✓（spec 三层同步收口）→ **本轮 coder 20261229-2**
> 会话：six-pack-coder-20261229-2（会话任务标签 =「coder 20261229-3 runner 观察臂实装轮」，序号笔误如实登记；上游交接 = specifier 20261229-2 handoff 待批①「QA runner choker reject 观察臂立项」+ 操作者 chat 指令：「执行 six-pack/coder……遇到问题在合理和正确的前提下自行决策，解决遗留问题；ezr 不需要兼容旧版本」——待批①视为已批准）
> 环境：全新沙箱（按 notes/environment.md 既有协议重建）。仓库落位 /home/z/my-project/swarm-ezr2；**符号链接桥 /home/z/swarm-ezr2 → /home/z/my-project/swarm-ezr2 已重建**（套件断言短路径几何依赖，勿删）。Rust 工具链已重建：rsproxy 镜像 + rustup 钉版 nightly-2026-12-20（rustc 1.103.0-nightly (1e69bab43 2026-12-19)，manifest 核验一致）+ minimal + rustfmt/clippy + lld 桥（~/.local/bin/rust-lld 符号链接 + ~/.cargo/config.toml rustflags 紧凑形）+ RUSTUP_TOOLCHAIN 显式钉定。venv QA 依赖已补装（pyte/torf/libtorrent==2.1.3 --only-binary/bencodepy 分条，aliyun pip）。bb 1.13.233 落 .tools/bin/bb；APS 仓落 .tools/Acceptance-Pipeline-Specification（已 apply mutator 等价扩展 patch，parser/dry-checker 探针 exit 0，findings 13 与基线一致）。RAG 索引健康（300 文件/3211 分块）。**本轮镜像布局当轮实测漂移**：rsproxy DIST_SERVER=裸根（dated 清单 /dist/<date>/）+ UPDATE_ROOT 单层 /rustup/dist/<arch>/（与 20261229 specifier 轮「双层」记录不同——每轮重测纪律再证）。顺序执行不并发、全程前台。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 + BT 引擎 + TUI + libtorrent crate 协议核心）。需求权威 = `mission.md` + `mission/phase-01..05.md`；ezr 不做旧版本兼容。
- ezr-demo：仓内演示原型（永久豁免六包各角色）。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| 历轮至 specifier 20261229-2 | 规格三层 + 产品全量实现 + 修复族 + 测试 + 套件实跑账 + spec 三层同步欠账收口（phase-03 v1.12 + features/16 v1.4 + qa/16 v1.3） | 已交付（归档沿袭） | 上轮口径 |
| coder 20261229 | DHT/LSD 来源并入连接面 + choker reject（D173）落地：peerwire.rs Request 终 reject 臂 `else if st.fast` + 四臂单测矩阵 | 已交付 | 两新单测先红后绿；workspace 3286P/0F；fmt/clippy 0/0；受影响七套件 71P/0F/2S |
| **coder 20261229-2（本轮）** | ①QA-EF-04⑥ runner 观察臂实装（suite_bep10_fast.py 专用 stage：双数据源 Have 镜像 + 8 片小载荷 cap 覆盖全集 + 非 fast 无位图入连；mini_ext_peer/mini_pex_peer 零改动）；②**产品 allowed fast 服务方向缺陷翻正**（BEP-6 声明方义务锚）：ConnStat 新增 declared_fast（mod.rs 连接建立声明发送时入账）+ peerwire.rs 服务矩阵改判 `st.declared_fast.contains` + 新单测 choker_serves_declared_allowed_fast_while_choked（先红后绿）；③工具侧待批②沉淀：packs/_common/notes/rust.md 增「async 闭包捕获 &mut 跨 await → 本地 macro_rules! 跑表」条目（操作者本轮指令批准）；④qa/16 落地注 20261229-2 + QA-EF-04 行回填；⑤notes 经验四条（architecture 方向双锚 + testing 三条） | 已交付 | 本轮见下表验证证据 |

### 遗留受限项（当前有效）
- **沿袭登记（非本轮新增）**：QA-PL-02-LOCALNET（本轮复登记 S）、QA-HT-10 稀疏兜底、QA-AB-07 规程钦定退役、QA-MG-07 demo 豁免、QA-HT-09 类沙箱 4G/2 核约束（当期沙箱 8G/2 核，构建与实跑无碍）、QA-AL-07 runner 现行为 S（TEST-NET 192.0.2.x 沙箱不可达）。
- **spec 三层同步欠账（specifier 面，本轮移交）**：qa/16 QA-EF-05 行「issue_requests 门控改造归 coder 专项轮、runner 未覆盖面」立项注已失效（阶段四 choke 期 allowed fast 全链臂此前轮已实装实跑绿）——登记移交 specifier 回填结案（qa/16 落地注 20261229-2 已登记）。
- **产品行为变更面（本轮 direction 翻正）**：choked 态 fast 对端请求「本端已声明」的持有片从 reject 改为照常服务。loopback 下双端按同一算法（同 IP 同 infohash）算出的 allowed fast 集恒等，libtorrent 对端（LtPeer）场景行为不变；仅「对端未发声明而本端已声明」形态（mini fixture）行为改变——受影响七套件本轮全量实跑绿佐证无回归。
- **Rust 工具链与 venv 本沙箱已重建**（本轮起可用，见头部环境行）。

### 实现定义值登记
- 三判据阈值维持 D67 实现定义值；leech_ban_minutes 默认 60；allowed fast k=10（BEP 6 算法仅 IPv4）沿袭。
- 本轮无新增实现定义值：declared_fast 为声明记账结构（= peer::allowed_fast_set(ip, infohash, n_pieces, 10) 发送值入账），无自由裁量契约值。

## 二、当前产出情况

### 本会话产物清单
- `project/ezr/libtorrent/src/engine/conn.rs`：ConnStat 新增 `declared_fast: HashSet<u32>` 字段 + new_conn_stat_with 初始化（本端向该对端声明的 allowed fast 集记账）。
- `project/ezr/libtorrent/src/engine/mod.rs`：连接建立声明发送处同点入账 `st.declared_fast.insert(p)`（与 AllowedFast 出站消息同源单点）。
- `project/ezr/libtorrent/src/engine/peerwire.rs`：Request 服务矩阵 allowed 判据改 `st.declared_fast.contains(&index)`（原入站 allowed_fast 判据 = 方向倒置缺陷）；新增单测 choker_serves_declared_allowed_fast_while_choked（声明集内持有→Block 服务 + cum_up 计账；仅对端声明→reject）。
- `project/qa/runners/suite_bep10_fast.py`：QA-EF-04 ⑥ 观察臂实装（专用 stage ~130 行：双数据源 yc/ye + 非 fast yd + 独立 HOME/下载目录 + 限速观察窗；矩阵断言 = 转换零 reject / 声明集内持有→piece / 非法长度·未持有·集外→reject 集合相等 / 非 fast 静默）；docstring ⑥ 臂说明 + 头部 v1.3 引用同步（上轮 20261222-4 ③ 登记的 docstring 旧措辞残留经 grep 复核已在前轮收口，本轮无残留）。
- `project/qa/16-bep10-fast-qa.md`：新增落地注 20261229-2（观察臂实装 + 产品方向翻正 + EF-05 立项注失效移交登记）；QA-EF-04 行「runner 臂立项新增」回填为「已实装」（判据语义零变更，按 testing.md「观察载体对齐修订不递增版本号」口径版本维持 v1.3）。
- `project/notes/architecture.md`：choker reject 义务面条目更新（allowed 锚改 declared_fast）+ 新增「BEP-6 allowed fast 义务在声明方」方向双锚条目。
- `project/notes/testing.md`：新增三条（Have 广播排除末块投递连接→双源镜像设计；choke 态观察臂驱动配方；done=True 观察集为空=观察窗竞速三证法处置）。
- `packs/_common/notes/rust.md`：新增「async 闭包捕获 &mut 跨 await → 本地 macro_rules! 跑表」条目（待批②，操作者批准后由本角色落工具侧）。
- `.tools/`（bb + APS 仓 + patch）、venv、Rust 工具链、`/home/z/swarm-ezr2` 符号链接桥：本沙箱重建（工具缓存与环境，不进归档）。`.work/plan.md` 勾选账目；本文件重写。features/ 与 mission/ 零改动。

### 验证证据
| 验证项 | 结果 | 命令（cwd=/home/z/my-project/swarm-ezr2/project/ezr，export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH" RUSTUP_TOOLCHAIN=nightly-2026-12-20） |
|---|---|---|
| 新单测（方向翻正双臂） | 先红（旧实现下声明集内持有被 reject）后绿 | `cargo test -p libtorrent choked` → 7P/0F（含 choked_fast_peer_requests_get_reject_not_silence 四臂矩阵不回归 + 新 choker_serves_declared_allowed_fast_while_choked） |
| fmt / clippy | 0 diff / 0 警告 | `cargo fmt --check`（先 fmt 后 clean）；`cargo clippy --all-targets` exit 0 |
| workspace 产品测试 | **3287P / 0F**（libtorrent 605 + hardening_protocol 18 + ezr bin 1512 + ezr_fixture 46 + ezr_mktorrent 6 + ezr_proxy 26 + g_live 1068 + g_main 2 + g_proxy 4；+1 新单测与上轮总账 3286 精确对账） | `cargo test -p libtorrent`；逐测试二进制直跑（.work/tmp/test-bins.txt 清单） |
| QA 受影响七套件 | **bep10 6P/0F/0S**（EF-01 87.8s / EF-02 70.0s / EF-03 20.7s / EF-04 52.2s 含⑥新臂 / EF-05 140.7s / EF-06 159.4s）；bt_engine **25P/0F**；anti_leech **7P/0F/1S**（AL-07 退役 S 沿袭）；dht **7P/0F**；pex_lsd **5P/0F/1S**（PL-02-LOCALNET 沿袭）；trackers_discovery **3P/0F**；ui_conns **18P/0F** | `cd project/qa/runners && QA_ONLY=<用例号逗号串> python3 suite_*.py`（分段日志落 .work/tmp/qa-run/） |
| RAG 索引 | 300 文件 / 3211 分块，status 健康（exit 0） | `bin/rag/rag index project --types py,md,rs,feature,toml && bin/rag/rag status` |
| APS 探针 | parser + dry-checker exit 0；findings 13 与 HEAD 基线一致（qa/16 注记级改动结构中性） | `(cd .tools/Acceptance-Pipeline-Specification && bb gherkin-parser <abs-feature> <abs-out>.json && bb gherkin-ir-dry-checker <abs-ir> <abs-out>.dry.json)` |

- 环境性假红登记（三证法收口，均单例复跑绿 + 改动零接触面，不追产品根因）：ezr_proxy 1 例（socks5_non_connect_command_replies_07，已知负载敏感家族）；bt_engine QA-BE-18（乐观槽旗标）、QA-BE-19（「tcp 臂协议列应全 TCP: []」——done=True 观察集为空 = 观察窗竞速，testing.md 本轮新增条目口径；复跑 329.6s 全四臂绿）。

### 对账口径
- workspace 总账 3287 = 3286（上轮）+ 1（本轮新单测 choker_serves_declared_allowed_fast_while_choked），分项和 605+18+1512+46+6+26+1068+2+4 = 3287 自洽。
- 受影响七套件 + bep10 全量 = 6+25+7+7+5+3+18 = 71 P（与上轮 71P 同规模口径），S 账 2（AL-07 沿袭 + PL-02-LOCALNET 沿袭）。
- 上游待批①（runner 观察臂）→ 本轮实装实跑绿收口；待批②（rust.md 条目）→ 已落工具侧（操作者本轮指令视为批准）。

### 待办与待批
- **待办（specifier 面）**：qa/16 QA-EF-05 行失效立项注回填结案（阶段四门控臂已实装实跑绿；登记见 qa/16 落地注 20261229-2）。
- **观察（登记即可，无动作项）**：QA-BE-19 观察窗竞速在本沙箱出现 2 次（批量中 + 单例各 1），三证法判环境性假红；后续整账再现按 testing.md 本轮条目口径处置，连续复跑仍红再议 runner 观察窗加固。
- 开放项：27 套件全局总账复算（QA 轮）；历轮受限登记沿袭。
- 本轮无阻塞、无未决澄清（操作者「自行决策」授权范围内全部收口；mission.md/features/phase-03 未动）。

### 移交建议
- 建议下一轮 `six-pack/cleaner`（本轮产品改动面小：1 字段 + 1 判据 + 1 单测；无已知 DRY 债，可按需跳过）；或径直 `six-pack/QA` 做全量 27 套件回归与全局总账复算。是否续跑由操作者显式决定（宪法「不自动流转」）。
