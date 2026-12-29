# QA 套件 · 01-config-template 配置模板自动生成（期号 01 · v1.4/FR-01-85）

> 对应规格：`project/features/01-config-template.feature`（5 场景）。
> **20261228-QA 轮同步（six-pack/QA 终验轮；QA 矛盾处置规则：实现/单测三方一致者优先，按实现口径断言并注记偏差）**：**cmp 字节锚从 feature v1.69 钦定文本改取产品 `src/model/config.rs` AUTHORIZED_TEMPLATE 字面量**——coder 20261223-3 轮按操作者指令落地「反吸血限时封禁 `bt.leech_ban_minutes`」（模板 +5 行：3 行键注释 + `leech_ban_minutes = 60` + 空行，插于 udp_retries 之后 default_seed_duration_m 之前），实现模板 232 行 / 46 键 / 49 活跃行 / 49 取值范围注释，而 feature v1.69 钦定文本（227 行 / 45 键）与 mission FR-02-30「无自动过期」均未随之同步（spec 欠账）。runner 锚同步（227→232、48→49×2、键值行 +leech_ban_minutes=60 + 退役键负断言保留）；QA-CT-01/05 cmp 臂按实现口径恢复全绿（5P/0F）。钦定文本回补与 FR-02-30 限时封禁语义对齐（无自动过期 → leech 判据限时 + 到期自动解封）归 specifier 待办（handoff 待批登记，待操作者追认）。
> **v1.70 spec 同步收口（specifier 20261229，spec 同步欠账收口轮）**：上注「钦定文本回补与 FR-02-30 限时封禁语义对齐（无自动过期 → leech 判据限时 + 到期自动解封）归 specifier 待办（handoff 待批登记，待操作者追认）」就此销案——features/01-config-template v1.70 钦定文本回补 leech_ban_minutes 五行块（插于 udp_retries 之后 default_seed_duration_m 之前；45 → 46 键、227 → 232 行），与产品 AUTHORIZED_TEMPLATE 逐字节一致（本轮 python 复核 byte-identical=True）；mission FR-02-30 v1.32 两层封禁语义重写（操作者裁决「根据代码实现来修改 spec」+「黑名单策略两层」）。QA-CT-01/05 cmp 锚（实现口径）不变，spec/实现/runner 三方一致恢复。

> **收口三轮同步（specifier 20261220，操作者指令「根据 ezr 的实现的代码，回补文档，并删除过期的内容，按合理性自行决策解决遗留问题」——模板对齐遗留经操作者「自行决策解决遗留问题」授权由本轮 specifier 落地，沿授权越界轮先例透明登记）**：**产品端 `AUTHORIZED_TEMPLATE`（config.rs）对齐 v1.69 钦定文本落地**——[bt] 表 listen_port 之后 seed_exit_rule 注释块之前插入 super_seeding/anonymous_mode/upnp/natpmp 四键三行式块（16 行，值全 false）+ peer_connection_protocol 取值范围注释行改「tcp / utp / webrtc（大小写不敏感、去重，1–3 项）」+ config.rs 测试锚同步（`template_line_count_is_212` 211 → 227、取值范围注释 44 → 48、活跃行 44 → 48、键数组 41 → 45、template_v16 注释断言随 utp 口径更新、template_defaults_match_contract 四键增补）；纯模板文本零行为面（解析面四键/utp 此前已接线，config.rs:546/561 与 728–731 锚）。**验证：template_ 族 11 测全绿 + QA-CT-01–05 实跑全 P（真实二进制启动 + 逐字节 cmp 恢复绿，227 行逐字节一致 python 复核）**。上轮「对齐前 cmp 臂预期红」状态就此销案。

> **v1.69 同步（specifier spec 后补债收口轮 20261219；phase-02 v1.29/FR-02-41 回补 + FR-02-34 v1.16 取值集修订）**：钦定原文 v1.69 版实测 **227 行**（211 + 16 期号 02 回补四键块；45 键 + 3 表声明 + 48 取值范围注释）——[bt] 表新增 super_seeding/anonymous_mode/upnp/natpmp 四键三行式（插于 listen_port 键之后 [bt.seed_exit_rule] 注释块之前，默认全 false）+ peer_connection_protocol 取值范围注释行修订（元素限 tcp/utp/webrtc、1–3 项；键值行 ["tcp","webrtc"] 不变）；QA-CT-01 判据同步（41 → 45 键、四新键三行式/默认值/取值范围注释逐键断言）；runner 解析锚/键集断言同步（211 → 227、活跃行 44 → 48、取值范围注释 44 → 48、键值行 4 键增补）。**产品端 AUTHORIZED_TEMPLATE 尚未收录四键（当前 211 行）——模板对齐（含 config.rs template_line_count 测试 211 → 227）归下一 coder 轮，对齐前 QA-CT-01 cmp 臂预期红（spec 先行驱动器）**。否决窗口开放（v1.68 先例）。
> **v1.68 同步（specifier 20261217 十三轮后规格面同步轮；phase-03 v1.3 + FR-02-25 v1.22 联动；了结期号 03 注「runner 键集补齐归下一 coder/QA 轮」的模板面 + 六轮/十一轮键值修订落规格）**：钦定原文 v1.68 版实测 **211 行**（195 + 16 四键块；41 键 + 3 表声明 + 44 取值范围注释；v1.66 注「195 行」为 v1.67 及以前口径）——四键块按实测产品模板内嵌（插于 trackers 键之后、peer_connection_protocol 键之前）+ bt_concurrency 默认 20 → 64（六轮）+ requests_per_piece 默认 4 → 64 且注释行改整片优先申领口径（十一轮）+ dht_entries 默认改 qBt 5.3.1 三节点 ["dht.libtorrent.org:25401","dht.transmissionbt.com:6881","router.bt.ouinet.work:6881"]（六轮，20261214 钦定三节点退役，ezr 不做旧版本兼容）；内嵌块与产品 config 模板逐字节一致恢复（QA-CT-01 cmp 口径），runner 解析锚/键集断言同步（195→211、活跃行 40→44、取值范围注释 40→44、键值行 4 键增补 + 2 键值修订）。否决窗口开放（v1.66 先例）。
> **期号 03 同步（specifier 20261214，phase-03 v1.0/FR-03-11/D131）**：模板 37 → 41 键——[bt] 表
> 新增发现四键 use_dht/use_pex/use_lsd（默认 true）+ dht_entries（默认 ["router.bittorrent.com:6881",
> "router.utorrent.com:6881","dht.transmissionbt.com:6881"]，操作者钦定；v0.1 草稿 dht_entry 双条目口径
> 退役）；QA-CT-01 判据同步（37 → 41 键、四新键三行式/默认值/取值范围注释逐键断言、严格校验面
> 归 QA-PC-04/15）；runner 键集补齐归下一 coder/QA 轮。
> **v1.66 同步（QA runner 同步轮 20261201，coder；了结 v1.63/v1.64 登记的「runner 解析锚
> 归 QA 轮」待办 + v1.65 同步面）**：MDM 完全移植四键退役（D97①）同步落地——钦定原文
> v1.66 版实测 195 行（v1.65 注「165 行」为估计值，实测为准；37 键 + 3 表声明 + 40 取值
> 范围注释，内嵌块与产品 config 模板逐字节一致，规格头部同步注记）；QA-CT-01 判据同步
> （41 → 37 键、退役键不得在模板出现含注释态、min_split_kib=1024（v1.67/D105）、http_concurrency=8、
> 详情动态分段标签）；runner 解析锚/键集断言同步适配并实跑验证（遗留②销项）。
> **v1.64 同步（操作者裁决落实轮 20261127，phase-05 v1.2/D92）**：钦定文本 v1.64 版——
> min_split_kib/block_size_http 两注释行整短语删除适用范围标注「仅 dynamic 模式适用」「仅
> blocks 回退模式适用」（EZR 只有 dynamic 单形态，操作者裁决；注释行行内文本修订，行数
> 不变 177、键数不变 41，v1.63 修订注宣称的「同步退役」就此成立）；QA-CT-01 逐字节比对
> 基线随规格内嵌原文自动更新；runner 钦定原文解析锚同步归 QA 轮（沿 v1.63 待办口径，
> suite_config_template.py 解析锚 v1.63/v1.64 一并适配）。
> **v1.18 同步（操作者裁决落实 20261113「share_ratio_gt 允许小数，保留1位小数；seeders_count_gt/seed_duration_m 为正整数」——v1.17 轮 D75–D79 否决窗口关闭/D79① 细化，phase-02 v1.22/FR-02-40）**：QA-CT-01 判据同步——钦定文本 v1.18 版（207 行不变）：模板尾部 [bt.seed_exit_rule] 注释块 share_ratio_gt 取值范围注释行补「保留 1 位小数」（注释文本级改动，键面/活跃行集/行数均不变）；seeders_count_gt/seed_duration_m 正整数口径追认不变；整文本逐字节比对基准随之更新。
> 端到端 UI 层验证：CLI 启动/退出操作 + 磁盘产物观察（文件存在性/全注释/字节级对比）+
> TUI 默认值行为断言；不使用项目内部 API。
> v1.10（操作者第七批指令，模板最小化）：模板内容契约基线改为**操作者钦定文本整文本**
> （逐字节权威，规格内嵌原文行集）；QA-CT-01 判据同步为整文本逐字节比对。
> v1.11（操作者 bug11 轮指令，config 三大标准表重构）：钦定文本整体替换为 v1.11 三表版
> （168 行 = 标题行 + 3 表分隔头注释 + 36 键×3 行三行式 + [[common.proxy]] 一句头注释 +
> 双示例块各 7 行 + 41 空行，EOF 单换行收尾）；QA-CT-01 判据同步（36 键、三表头注释、
> [[common.proxy]] 双示例块）；QA-CT-02 前置配置改写为 [common] 表形态。
> v1.13（操作者 bug14 轮指令，D63；FR-01-85 v1.13/FR-01-71 v1.39）：钦定文本整体替换为
> v1.13 版（174 行，行集结构同 v1.12、仅 36 键值行与 3 表声明行取消注释成为活跃 TOML）；
> QA-CT-01 判据同步（活跃键值行 + 注释行保持 + 解析等价断言）；QA-CT-03 行为翻转
> （损坏配置 → 拒绝启动直接报错，FR-01-71 v1.39）。
> v1.12（操作者 bug12 轮指令，模板注释格式修正）：钦定文本整体替换为 v1.12 版
> （174 行 = 标题行 + 3 组「分隔头注释 + 空行 + 表声明行」+ 36 键×3 行三行式（首行注释
> 无键名前缀）+ [[common.proxy]] 一句头注释 + 双示例块 + 44 空行，EOF 单换行收尾）；
> QA-CT-01 判据同步（两行式表头、无键名前缀、174 行）。
> **v1.15 同步（bug23 归档轮，FR-02-28/29 v1.11）**：钦定文本替换为 v1.15 版（行数与行集
> 结构不变 = 191 行，仅四限速键取值范围注释行文本修订——`≥0；支持 "2 MiB/s" / "500 KiB/s"
> / 整数 B/s`，只列取值形态无换算/兼容性说明文字，操作者复核反馈钦定）；QA-CT-01/05 逐字节
> 比对基线随规格内嵌原文自动更新；runner 钦定原文解析起点锚与键集断言（36 → 40 键）由
> QA 轮同步核对（沿 v1.13 同步待办口径，本轮已把 QA-CT-01 判据的 36 键陈旧口径修为 40 键）。
> **v1.16 同步（操作者修订轮指令；phase-02 v1.15，FR-02-21 v1.15/FR-02-34/FR-02-35、D70）**：
> 钦定文本 [bt] 表两键替换——http_trackers/udp_trackers 退役废弃 → 统一单键 trackers
> （元素限 http(s)/ws(s)/udp scheme，大小写不敏感；未知 scheme 或重复项拒绝启动）+
> 新增 peer_connection_protocol（无序数组、默认 ["tcp","webrtc"]、元素限 tcp/webrtc 大小写
> 不敏感去重；未知值或重复项拒绝启动）；键总数不变（40 键、191 行行集结构不变）；全文取值
> 范围注释随 FR-02-35 fail-fast 翻转（「0 或非法值回退默认 / 越界钳制」→「拒绝启动」）；
> QA-CT-01 整文本逐字节比对与解析等价断言随 v1.16 版钦定文本同步。
> **v1.51 同步（phase-05 引擎提速轮 20261125，FR-05-05/12、D84/D85）**：钦定文本整体替换为
> v1.51 版（180 行 = 174 + scheduler/min_split_kib 两键×3 行，插于 [http] 表声明行之后）；
> QA-CT-01 判据同步：42 个键值行为活跃 TOML（v1.51：40 → 42 键）、解析值断言补
> scheduler="dynamic"/min_split_kib=256、http_concurrency 默认 4 → 8、throttle_burst_secs
> 默认 0.5 → 1.0、block_size_http 注记（仅 blocks 回退模式适用、下限 256 KiB）；启动行为
> 断言同步（并发 8/动态分段默认引擎）。runner 逐字节基线与键集断言（40 → 42 键）由 QA 轮同步。

> **v1.67 同步（min_split_kib 默认值改判轮 20261202，phase-05 v1.5/D97② v1.5/D105）**：
> min_split_kib 默认 12 → 1024（= 1 MiB，操作者钦定，D105）——QA-CT-01 判据 min_split_kib=12 → 1024
> （tomllib 解析值 = 代码常量默认逐键一致；行数 195/键数 37 不变）。runner 面模板断言
> （suite_config_template.py 「min_split_kib = 12」）待产品端实现轮同步（产品 config.rs 仍为 12，
> 归下一 coder 轮，随实现同步改判）。

## 环境前置

- fixture 服务器（默认行为断言用简单下载即可）。
- 独立 HOME（每用例独立沙箱目录）；进程管理工具（pgrep/pkill）。
- `chmod`（目录只读场景）；字节级文件对比（`sha256sum`/`cmp`）。
- 模板内容契约基线（v1.13）：**操作者钦定模板文本整文本**（**177 行**（v1.63/族A：180 → 177，
  v1.64/D92：注释短语删除行数不变），权威原文
  见规格 `01-config-template.feature` 内嵌原文，v1.63：42 → 41 键整体替换，QA 会话脚本化时将其落盘为基线文件供
  `cmp` 逐字节比对）；另备 TOML 解析器（python3 tomllib）作活跃键值解析等价断言用。

## 用例

| 用例 | 场景 | 操作 | 通过判据 |
|---|---|---|---|
| QA-CT-01 | 01-config-template-01 | 干净 HOME 启动 ezr（无 config.toml）后退出 | `<HOME>/.ezr/config.toml` 已生成；文件内容与钦定文本**逐字节一致**（整文本 `cmp` 比对，v1.13）；**v1.66 活跃模板判据**：3 个表声明行 `[common]`/`[http]`/`[bt]` 与 37 个键值行为活跃 TOML（无 `#` 前缀，v1.14：36 → 40 键；v1.51：40 → 42 键；v1.63/族A：42 → 41 键，D91；v1.65/MDM：41 → 37 键，block_size_http/throttle_burst_secs/throttle_sleep_ms/dns_race_grace_ms 四键随 MDM 完全移植整键退役，D97①），注释行（用途/取值范围注释、3 条 `# ===== … =====` 分隔头、`# 命名代理列表（可配置多个）` 一句头、双 `# [[common.proxy]]` 示例块、**[bt.seed_exit_rule] 做种退出条件子表注释块——含子表声明行整块 `#` 注释（v1.21/FR-02-40：share_ratio_gt/seeders_count_gt/seed_duration_m 三键全注释；v1.18：share_ratio_gt 取值范围注释含「保留 1 位小数」——D79① 细化；任一键取消注释 → default_seed_duration_m 失效）**）保持 `#` 注释；四退役键不得在模板出现（含注释态，v1.66）；`tomllib` 解析生成的 config.toml 成功且解析值 = 代码常量默认逐键一致（download_slots=5、bt_concurrency=20、http_concurrency=8、min_split_kib=1024（v1.67/D105；v1.65 的 12 改判退役）、idle_eviction_secs=60 等全 37 键（v1.65/MDM：41 → 37，D97①），含 global/task_max_* 四限速键与 listen_port、default_seed_duration_m（v1.21 替代 seed_duration_secs））⇒ 解析结果与文件缺失一致；proxy 表不存在（示例块未激活，D63②）；启动行为与缺失文件一致（并发 8/槽位 5/动态分段默认引擎（详情分块行「动态分段」标签，D83）/重试 5/auto_retry 开/不限速/默认目录=用户下载目录） |
| QA-CT-02 | 01-config-template-02 | 预置 `[common]` 表 + `download_slots = 2` 的合法 config.toml → 记录字节与 mtime → 启动 ezr 添加 3 任务 | 文件字节级不变（cmp 一致）；槽位按 2 生效（队列栏「下载槽位 n/2」，第 3 个任务排队） |
| QA-CT-03 | 01-config-template-03 | 预置损坏 config.toml（非法 TOML）→ 记录字节 → 启动 ezr（v1.13 行为翻转，FR-01-71 v1.39/D63①） | **ezr 拒绝启动**：进程以非零退出码退出、TUI 不进入；报错输出含配置文件路径与解析失败原因（含 TOML 错误位置/描述）；文件字节级不变（cmp 一致，不被重写不被模板覆盖）；将文件修复为合法 TOML 后再次启动正常进入 |
| QA-CT-04 | 01-config-template-04 | 干净 HOME 预建 `~/.ezr` 目录并 `chmod 555` → 启动 ezr | 启动正常不报错；无 config.toml 生成（或生成失败不留半截文件）；行为全默认；退出后 `chmod 755` 清理 |
| QA-CT-05 | 01-config-template-05 | `EZR_HOME=$X`（独立目录）启动 ezr | `$X/config.toml` 已生成且与钦定文本逐字节一致；`$HOME/.ezr/` 下无 config.toml |

## 通过准则

- 全部用例 P/F/S；S 内嵌环境判据（如只读目录在特定沙箱不可模拟时登记 S 并说明受限原因）。
- QA-CT-01/05 的模板内容断言与钦定文本整文本逐字节对账（`cmp` 口径，v1.10 起模板逐字节
  锁定，含空行/行序/EOF；v1.13 文本整体替换——活跃键值行 + 注释行保持）；模板行为等价性
  （QA-CT-01/04）与 `qa/01-persistence-config-qa.md` QA-PC-03 默认值口径一致；QA-CT-03
  为 v1.13 翻转项（拒绝启动），与 QA-PC 系列损坏语义不再相同（PC 侧无损坏场景，无连带）。

## 套件脚本

- 可执行套件：`project/qa/runners/suite_config_template.py`（QA 会话落，端到端 UI 层；`python3 suite_config_template.py` 于 runners 目录执行，依赖 `harness.py` 共享基建与 pyte/wcwidth）。
- **v1.13 同步待办（coder/QA 会话执行）**：`suite_config_template.py` 的钦定原文解析断言
  块起点锚 `specifier v1.12）：` → `specifier v1.13）：`（`len(body) == 174` 不变）；
  表声明行断言 `# [common]`/`# [http]`/`# [bt]` → 活跃形态 `[common]`/`[http]`/`[bt]`；
  36 键示例行断言 `# <key> = <值>` → 活跃 `<key> = <值>`；「文件内每条非空行均以 # 开头」
  类全注释断言移除，改为：注释行保持 `#`（用途/范围/分隔头/proxy 示例块）+ 活跃键集 =
  36 键白名单 + `tomllib` 解析等价断言（解析值 = 代码默认逐键）；QA-CT-03 用例语义翻转
  （启动期望非零退出码 + 报错文案断言），runner 驱动方式从「启动并 pump 画面」改为
  「启动收退出码与 stderr 后收尸」。
