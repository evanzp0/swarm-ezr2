# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/specifier（20261229 spec 同步欠账收口轮 · leech_ban_minutes 规格三层同步 + 黑名单两层语义落规格 + QA-DW-03-XH 按 qBt 5.x 策略收口 → 20261229 操作者追认落账轮：bad_piece/protocol 永久封禁策略裁定维持，待批闭环）**
> 路径：specifier → coder 四轮 → cleaner → architect → hardender 20261224..26-2 ✓ → hardender 20261227（中断保存）→ hardender 20261228 → hardender 20261228-2 ✓ → QA 20261228 ✓（工作流曾于 QA 轮宣告完结）→ **specifier 20261229（操作者显式重启收 spec 欠账与 DW-03-XH 待决）→ 本轮**
> 会话：six-pack-specifier-20261229（上游交接 = 20261228-QA handoff 待批项 + 操作者 chat 裁决：「QA-DW-03-XH（18-trackers-discovery）：这个你参考 qtorrent 5.x 的源码的策略来设计就行」「待批项 leech_ban_minutes：这个根据代码实现来修改 spec」「黑名单策略应该是两层：一个是运行中反吸血等发现的需要临时 block 的按照 leech_ban_minutes 的设的时长进行 block；另一个是以前的 blacklist 机制，人工写入 ip4/ip6，永久 block ip」）
> 环境：全新沙箱第 11 次重建。rustup 1.29.0（rsproxy dated dist 装 nightly-2026-12-20 rustc 1.103.0-nightly **1e69bab43**，hash 与上轮钉版逐字一致；aliyun 无 dated dist 不可用于钉版）；cargo config aliyun sparse + git-fetch-with-cli；产品面构建 = `RUSTUP_TOOLCHAIN=nightly-2026-12-20 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 cargo build --bin ezr --bin ezr-fixture --bin ezr-mktorrent`（target/debug 三件就位）；venv /home/z/.venv 补装 pyte/torf/libtorrent==2.1.3/bencodepy（aliyun pip）；bb 1.13.233 + APS 仓落 .tools/（本轮安装）；仓库落位 /home/z/my-project/swarm-ezr2；**符号链接桥 /home/z/swarm-ezr2 → /home/z/my-project/swarm-ezr2 已重建**（套件断言短路径几何依赖，勿删）。顺序执行不并发、全程前台。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 + BT 引擎 + TUI + libtorrent crate 协议核心）。需求权威 = `mission.md` + `mission/phase-01..05.md`；ezr 不做旧版本兼容。
- ezr-demo：仓内演示原型（永久豁免六包各角色）。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| 历轮至 QA 20261228 | 规格三层 + 产品全量实现 + 修复族 + 测试 + 27 套件全量实跑 + CRAP/DRY 双锚 | 已交付（归档沿袭） | 上轮口径 |
| **specifier 本轮 20261229** | ①**features/01-config-template v1.70**：[bt] 表新增 leech_ban_minutes 五行块（插于 udp_retries 后 default_seed_duration_m 前），45 → 46 键、227 → 232 行，内嵌钦定原文与实现 AUTHORIZED_TEMPLATE 逐字节一致（python 复核 byte-identical=True）；②**phase-02 v1.32 / FR-02-30 v1.32**：两层封禁语义重写（详见下）+ blacklist.yaml 条目三字段 → 四字段（+expires_at 可选）；③**features/10-bt-anti-leech** 两层语义同步（限时/永久分判据 + 手工写入臂）+ **qa/10** 同步；④**features/01-persistence-config 场景 13** 46 键 + **qa/01-persistence-config** QA-PC-13 行同步 + **qa/01-config-template** / **qa/01-persistence-config** 双收口注销案；⑤**phase-03 v1.11 / FR-03-13②**：XH 显示面改判「来源集实时累加」（20261222-4 拨号定格退役）+ **features/18 场景 03** + **features/09 场景 18** + **qa/18** + **qa/09（QA-BE-18）** 三层同步 + **suite_trackers_discovery.py XH 臂 skip → 断言**；⑥mission.md v1.88 注 | **主体交付（产品代码零改动）** | 见二节验证证据 |

### 遗留受限项（当前有效）
- **沿袭登记（非本轮新增）**：QA-PL-02-LOCALNET、QA-HT-10 稀疏兜底、QA-AB-07 规程钦定退役、QA-MG-07 demo 豁免、choker reject 未实现（D173 登记未来可选）、QA-HT-09 类沙箱 4G/2 核约束（当期沙箱 8G/2 核，构建与实跑无碍）。
- **QA-AL-07（黑名单三面过滤）runner 现行为 S**：suite_bt_anti_leech.py `_case_7` 无条件 skip（TEST-NET 192.0.2.x 沙箱不可达，判据面不可观察）。**与 20261228-QA handoff「S=5 明细未含 AL-07」不符——本轮以 runner 代码为准复核：现行代码实跑应得 6 S（含 AL-07），上轮总账 S 明细疑漏记**。本轮未动该 runner 与其规程（QA 职责面），如实登记待操作者/QA 轮复核拨正。

### 实现定义值登记
- 产品源码逻辑零触碰（`git status` 本轮仅 spec/QA 文档 + qa/runners 两件 + notes 两件，无 src/ 下任何文件）。
- 三判据阈值维持 D67 实现定义值；leech_ban_minutes 默认 60（config.rs DEFAULT_LEECH_BAN_MINUTES），校验 = min1_val fail-fast（0/负/非整数拒绝启动）。

## 二、当前产出情况

### 本轮核心裁决与依据（待操作者追认）
1. **leech_ban_minutes（按操作者裁决「根据代码实现来修改 spec」）**：coder 20261223-3 轮实现先行（模板 +5 行、默认 60、到期自动解封）——本轮把规格三层追平：钦定文本回补（v1.70，与实现逐字节一致）+ FR-02-30 重写。旧「无自动过期（手工删除条目并重启 = 解封）」口径退役。
2. **黑名单两层策略（操作者钦定）落 FR-02-30 v1.32**：
   - **层一 = 运行时限时封禁**：leech 判据命中按 `[bt] leech_ban_minutes`（默认 60 分钟）限时封禁；条目含 `expires_at`；到期自动解封（is_blacklisted 自 purge）；重启未到期条目按剩余时长续封；过期限时条目启动载入即剔除。
   - **层二 = 永久黑名单（以前的 blacklist 机制）**：bad_piece / protocol / B 键 manual / 操作者**手工写入 blacklist.yaml 的 ip4/ip6 条目**（expires_at 缺省）= 永久 block ip，重启续封无自动过期；手工编辑删除条目并重启 = 解封（两层同此，沿既有）。
   - **口径说明（操作者裁决的解释性落地，如有异议可回退）**：按「根据代码实现来修改 spec」，bad_piece/protocol 维持实现现状 = 永久（expires_at=None，engine/mod.rs 调用点传 None）——两层框架中层一覆盖「反吸血等需要临时 block 的运行时发现」（leech），bad_piece/protocol 属更严重性质归永久面；blacklist.yaml 条目 = ip（ip4/ip6）/ reason（leech|bad_piece|protocol|manual）/ banned_at / expires_at（可选）四字段。
3. **QA-DW-03-XH（按操作者裁决「参考 qtorrent 5.x 的源码的策略来设计」）**：qBt 5.3.1 源码核证（peerinfo.cpp determineFlags 对 H/X/L 逐位独立判定连写，fromDHT/fromPeX/fromLSD = `m_nativeInfo.source` 位测试）+ lt RC_2_0 源码核证（peer_list.cpp L933/962/1089 候选条目 source 全生命周期持续累加；peer_connection.cpp get_peer_info `p.source = pi->source` 取条目当前累加集）→ **显示面 = 来源集实时累加**（连接后新并入来源下一刷新帧回写旗标与三行计数），20261222-4「拨号定格」裁决退役（其 lt 同源锚引用有误，就此更正）。**XH 连写经「eye peer 经 ut_pex 报告已连接的 DHT 来源 seed」确定性构造**（实现 ut_pex 接收侧对已连接 peer `st.sources.merge(PEX)` 已承载），runner XH 臂 skip → 断言，S 待决收口。
4. **实现欠账登记（新，coder 小项）**：DHT/LSD 报文对已连接 peer 的连接来源并入未实现（仅候选面并入；qBt 语义下应同 PEX 路径并入连接 st.sources）——DW-03 四臂均不构造该角，非本套件判据面，对齐归下一 coder 轮。

### 本会话产物清单
- `project/features/01-config-template.feature`：v1.70 修订注 + 场景 01 键数链/Examples 行 + 内嵌钦定原文回补五行块。
- `project/features/01-persistence-config.feature`：场景 13 键数 45 → 46（[bt] 31 → 32）+ 键数链补 v1.70 段。
- `project/features/10-bt-anti-leech.feature`：v1.32 修订注 + 场景 01/03/04/05/06 两层语义与四字段口径。
- `project/features/18-trackers-discovery.feature`：v1.11 修订注 + 场景 03 实时累加判据行。
- `project/features/09-bt-engine.feature`：场景 18 旗标实时翻转账改判措辞。
- `project/mission.md`：v1.87 → v1.88 注。
- `project/mission/phase-02.md`：v1.31 → v1.32 注 + FR-02-30 重写。
- `project/mission/phase-03.md`：v1.10 → v1.11 注 + FR-03-13② 改判。
- `project/qa/10-bt-anti-leech-qa.md`：v1.32 同步注 + QA-AL-01/03/04/05/06 行。
- `project/qa/18-trackers-discovery-qa.md`：20261229 落地注 + QA-DW-03 行。
- `project/qa/09-bt-engine-qa.md`：QA-BE-18 行改判措辞。
- `project/qa/01-config-template-qa.md`、`project/qa/01-persistence-config-qa.md`：v1.70 收口注（待批指向销案）+ QA-PC-13 行 46 键。
- `project/qa/runners/suite_trackers_discovery.py`：XH 臂 skip → 断言（esc 关窗后轮询旗标 XH 连写 + [PeX] 行 Peers=0/Seeds=1 + [DHT] 1/1 稳定）；docstring 同步。
- `project/qa/runners/suite_config_template.py`：docstring 销案注（锚面不变）。
- `project/notes/environment.md`：镜像布局条目合并（aliyun 无 dated dist / rsproxy dated dist 可用 + 探针 -L 纪律）。
- `project/notes/testing.md`：+「来源旗标与弹窗遮挡观察锚（20261229）」3 条（弹窗遮挡并发面板、XH 确定性构造法、孤儿 fixture 清理）。
- `project/interim/specifier-20261229/logs/`：suite_trackers_discovery-20261229.txt（实跑证据）。
- `project/handoff.md`：本文件（重写）。

### 验证证据
| 验证项 | 结果 | 命令/说明 |
|---|---|---|
| 钦定文本逐字节一致 | **byte-identical=True（232 行）** | python3 -I .work/tmp/cmp_template.py（feature 内嵌块剥两空前缀 vs config.rs AUTHORIZED_TEMPLATE；脚本本轮临时件，complete 清理） |
| APS 规范化 | **parser=0 dry-checker=0 ×5** | 01-config-template / 01-persistence-config / 09-bt-engine / 10-bt-anti-leech / 18-trackers-discovery（bb 1.13.233 + .tools/Acceptance-Pipeline-Specification；dry.json 均有正常 findings 输出非空转） |
| **QA 套件实跑（本轮改动面）** | **suite_trackers_discovery：P=3 / F=0 / S=0**（DW-01 6.7s / DW-02 38.7s / DW-03 48.7s） | cd /home/z/swarm-ezr2/project/qa/runners && PATH=/home/z/.venv/bin:$PATH python3 suite_trackers_discovery.py；日志 = interim/specifier-20261229/logs/ |
| runner 语法 | py_compile 全过 | suite_trackers_discovery.py / suite_config_template.py |
| 产品面 | 零触碰 | git status：无 src/ 变更；CT/PC/AL 等套件 runner 逻辑未动（锚面不变） |
| 九目标/fmt/clippy/CRAP/DRY | 未复跑（产品代码零改动，上轮锚面继续有效） | 上轮命令见 QA 20261228 handoff |

### 交接四要素
1. **本地验证命令清单（按序）**：①钦定文本一致性 `python3 -I .work/tmp/cmp_template.py`（若 tmp 已清可按 handoff 命令重建）②APS dry-check 五改动 feature ③cd /home/z/swarm-ezr2/project/qa/runners && python3 suite_trackers_discovery.py（**跑前 pkill 五件 mini_* + target/debug/ezr 防孤儿假红**）④如需全量回归按 QA 20261228 handoff 命令清单。
2. **会话运行时产物位置**：套件日志 = `project/interim/specifier-20261229/logs/`（本轮全部任务已完成，按操作者 20261225 增补条款「仅当全部任务完成时才可省略 interim」——本轮仍保留证据目录供核对，不属恢复性中间产物）；RAG 索引 .work/rag 会话级不进归档，下游按需重建。
3. **feature 注释块**：本轮 5 个 feature 修订未触碰 stamp/manifest（工具自管理，下次变异轮回写）。
4. **待操作者裁决项**：①本轮三层同步与两层封禁语义——**已追认闭环（操作者 20261229 裁定原文「两层框架下 bad_piece/protocol 依实现现状归永久封禁——维持这个策略」）**：FR-02-30 v1.32 钦定口径（bad_piece/protocol 判据命中 = 数据破坏/协议违规性质，无自动解封，永久条目无 expires_at）就此定稿，spec 文本无需改动（裁定前 spec 即按此口径写定）；②QA-AL-07 S 账目差异复核（上文遗留受限项）——仍开放，归 QA 轮面。

### 待办与待批
- **待批**：无（spec 修订面经操作者 20261229 裁定追认闭环，见交接四要素④①）。
- 开放项：①QA-AL-07 S 账目复核（QA 轮面）；②实现欠账 DHT/LSD 报文对已连接 peer 的来源并入连接 st.sources（qBt 语义对齐小项，两处 merge 调用）——建议操作者显式启动 `bin/swarm begin six-pack/coder` 处理。
- 无其他新增待办；历轮受限登记沿袭。

### 移交建议
- 本轮为 spec 收口轮：三层一致已恢复（spec/实现/runner），**QA 面 27 套件总账口径更新为 P=326 / F=0 / S=5**（DW-03-XH 转 P 后 trackers_discovery 套件 3P/0F/0S；S 构成 = AB-07 / HT-10 / PL-02-LOCALNET / MG-07 / AL-07——AL-07 为上轮账目漏记的 runner 现行为，见遗留受限项）。
- 是否续跑由操作者显式决定（宪法「不自动流转」）。
