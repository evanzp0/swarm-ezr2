# mutation-stamp: sha256=3bc293c49c89daf8a0a06fc3d91f5f643ee059281ebfdfe9e67f670c6a3e0642
# acceptance-mutation-manifest-begin
# {"version":1,"tested_at":"2026-11-25T03:26:01.313303890Z","feature_name":"01-config-template 配置模板自动生成","feature_path":"/home/z/swarm-ezr2/project/features/01-config-template.feature","background_hash":"583fd58b1ded1e029b95cf3df44c2806450e0bf0b0407e2a08e6b3d93bbc4c06","implementation_hash":"unknown","scenarios":[{"index":0,"name":"01-config-template-01 首次运行生成全注释默认模板","scenario_hash":"da7b9543fec9c26e2aea4670a4d75420244a4977d9bd680bc513bd3279a26a43","mutation_count":164,"result":{"Total":164,"Killed":164,"Survived":0,"Errors":0},"tested_at":"2026-11-21T14:15:40.111315575Z"}]}
# acceptance-mutation-manifest-end

# 场景清单（场景名 = feature 名称 + 稳定序号）：
#   01-config-template-01 首次运行生成全注释默认模板（FR-01-85）
#   01-config-template-02 已有配置文件不重写不覆盖
#   01-config-template-03 损坏配置文件不触发重写且不阻塞启动
#   01-config-template-04 生成失败静默跳过不阻塞启动
#   01-config-template-05 EZR_HOME 重定位协同生成
# v1.51 修订注（phase-05 引擎提速轮 20261125，FR-05-05/12、D84/D85）：模板 40 键 → 42 键——
# [http] 表新增 scheduler（dynamic 动态分段 | blocks 块模型回退，默认 dynamic，大小写不敏感，
# 其他值拒绝启动，任务启动烘焙 B 类快照）与 min_split_kib（动态切分粒度下限 KiB，默认 256，
# 仅 dynamic 模式适用）两键（各 3 行，插于 [http] 表声明行之后）；既有键注记同步：
# block_size_http（仅 blocks 回退模式适用；下限 1 MB → 256 KiB）、http_concurrency（默认
# 4 → 8；范围 1–64 → 1–128）、throttle_burst_secs（默认 0.5 → 1.0）。钦定原文整体替换为
# v1.51 版（180 行，行集结构不变、仅 [http] 表增两键三行式并改三处键值/注释行）。
# v1.63 修订注（族A/族B 裁决落实轮 20261127，phase-05 v1.1/D91/D92）：scheduler 键随
# blocks 引擎退役整键退役——模板 42 → 41 键（180 → 177 行，去 scheduler 三行式，
# 行位保留追溯不重排）；config 含 scheduler 键（任意值）→ 未知键直接废弃拒绝启动
# （FR-02-35）；block_size_http 语义改判 = 动态模式网格细化上限（D92，模板注释行
# 「仅 blocks 回退模式适用」同步退役）。钦定原文整体替换为 v1.63 版（177 行）。
# v1.64 修订注（操作者裁决落实轮 20261127，phase-05 v1.2/D92）：D92 修订注与钦定原文
# 矛盾落地——钦定模板 min_split_kib/block_size_http 两注释行整短语删除适用范围标注
# 「仅 dynamic 模式适用」「仅 blocks 回退模式适用」（EZR 只有 dynamic 单形态：blocks
# 引擎随族A 退役后适用范围短语失去语义对象，操作者裁决删除）；注释行行内文本修订、
# 行数不变（177）、键数不变（41）；v1.63 修订注宣称的「『仅 blocks 回退模式适用』同步
# 退役」就此成立。场景 01 取值范围表残留短语同步删除。
# v1.65 修订注（MDM 完全移植轮 20261128，phase-05 v1.3/D95–D97）：四键随引擎整体移植
# 整键退役——block_size_http（MDM 无块概念，分段全由 planner 动态决定，D92/D97①）、
# throttle_burst_secs（MDM Limiter burst 为常量 1.0 s）、throttle_sleep_ms（MDM 无睡眠下限）、
# dns_race_grace_ms（MDM DNS 竞速固定常量）——模板 41 → 37 键（177 → 165 行，各去三行式，
# 行位保留追溯不重排）；config 已知表含任一退役键（任意值）→ 未知键拒绝启动（FR-02-35/
# D91 口径推广：孤儿键无替代 = 拒绝启动，与 seed_duration_secs/max_speed 等有替代键的
# 「静默废弃」先例相区分）；min_split_kib 默认 256 → 12（MDM min_split = 12 KiB，D97②）。
# 钦定原文整体替换为 v1.65 版（165 行，估计值；实测见 v1.66）。
# v1.66 同步注（QA runner 同步轮 20261201，coder）：v1.65 内嵌原文与产品模板漂移修复——
# 实测产品模板 = 195 行/37 键/40 取值范围注释（「165 行」为估计值，实测为准）；内嵌原文
# 中混入的 3 行退役追溯注记（（v1.63/族A 退役…）与（v1.65 退役…）×2）移出钦定块
# （退役事实以头部修订注为准，块内只保留模板正文）；min_split_kib 首行注释与产品模板
# 逐字对齐（「# 动态分段调度切分下限（KiB）」）+ 块内两处多余空行移除。钦定原文 v1.66 版
# （195 行）与产品生成的 config.toml 模板逐字节一致（本注随 sync 落盘，操作者否决窗口开放）。
# v1.67 修订注（min_split_kib 默认值改判轮 20261202，phase-05 v1.5/D97② v1.5/D105）：
# min_split_kib 默认 12 → 1024（KiB，= 1 MiB，操作者钦定覆盖 MDM 默认值口径）——模板键值行
# 12 → 1024（注释行「# 动态分段调度切分下限（KiB）」与取值范围注释行不变；行数 195/键数 37
# 不变，仅一处键值行修订）。钦定原文 v1.67 版（195 行）与产品生成的 config.toml 模板
# 逐字节一致（产品端实现归下一 coder 轮，本注先行对齐规格面）。
# 期号 03 修订注（specifier 20261214，phase-03 v1.0，FR-03-11/D131；Inversion 受限退化沿
#   v1.45–v1.67 先例，操作者指令文本即阶段 1 答案）：模板 37 键 → 41 键——[bt] 表新增发现
#   四键（各三行式，插于 [bt] 表声明行之后、trackers 键之前）：
#   ① `# 是否使用 DHT 网络（磁力与无 tracker 任务的 peer 发现）` + `# 取值范围：true / false` +
#      `use_dht = true`；
#   ② `# 是否使用 PeX（经扩展协议与已连接 peer 交换 peer 列表）` + `# 取值范围：true / false` +
#      `use_pex = true`；
#   ③ `# 是否使用 LSD（本地服务发现，同局域网 peer 多播宣告）` + `# 取值范围：true / false` +
#      `use_lsd = true`；
#   ④ `# DHT 引导节点（host:port 列表；空数组 = 仅监听被动接入）` +
#      `# 取值范围：元素 = host:port（port 1–65535）；非法元素拒绝启动` +
#      `dht_entries = ["router.bittorrent.com:6881", "router.utorrent.com:6881", "dht.transmissionbt.com:6881"]`。
#   严格校验（FR-02-35 族）：bool 值非 true/false → 启动失败；dht_entries 非字符串元素/空 host/
#   无端口/端口越界/重复条目 → 启动失败；空数组 [] 合法（D126）。钦定原文整体替换为期号 03 版
#   （195 → 约 207 行，行集结构不变、仅 [bt] 表增四键三行式；行数以实测为准——v1.66 先例）。
#   场景 01 键数断言与取值范围表同步（37 → 41）。
# v1.68 同步注（十三轮后规格面同步轮 20261217，specifier；phase-03 v1.3 同步 + FR-02-25 v1.22
#   注记联动；了结六轮 notes/architecture.md「模板与预填断言同步登记待 specifier 同步」待办）：
#   内嵌钦定原文 v1.68 版与产品 AUTHORIZED_TEMPLATE 逐字节一致恢复——①[bt] 表四键块
#   （use_dht/use_pex/use_lsd/dht_entries 各三行式 + 组间空行，共 16 行）按实测产品模板内嵌
#   （插于 trackers 键之后、peer_connection_protocol 键之前——期号 03 注「插于声明行之后
#   trackers 键之前」的位置随实现修正登记）；②dht_entries 默认 = qBt 5.3.1 三节点
#   ["dht.libtorrent.org:25401", "dht.transmissionbt.com:6881", "router.bt.ouinet.work:6881"]
#   （六轮操作者指令修订——sessionimpl.cpp:135 锚点 + DNS 污染实测旧三节点仅 transmissionbt
#   可达；20261214 钦定三节点退役，ezr 不做旧版本兼容）；③bt_concurrency 默认 20 → 64（六轮）、
#   requests_per_piece 默认 4 → 64 且注释行改「单次 refill 对单 piece 的申领块上限（默认与
#   peer_pipeline 同值 = 整片优先申领）」（十一轮整片优先申领）；④实测 211 行（195 + 16 四键块；
#   41 键 + 3 表声明 + 44 取值范围注释），QA-CT-01 逐字节 cmp 基线随内嵌原文自动更新，
#   runner 解析锚/键集断言同步（195→211、活跃行 40→44）。否决窗口开放（v1.66 先例）。
# v1.70 修订注（spec 同步欠账收口轮 specifier 20261229，phase-02 v1.32/FR-02-30 v1.32；上游 =
#   20261228-QA 终验轮 handoff 待批项「leech_ban_minutes 规格三层同步」+ 操作者 chat 裁决「根据
#   代码实现来修改 spec」）：[bt] 表新增 leech_ban_minutes 键（反吸血限时封禁时长，分钟）——
#   模板 45 → 46 键、227 → 232 行（五行块 = 空行 + 3 行注释 + 键值行，插于 udp_retries 键之后
#   default_seed_duration_m 键之前），内嵌钦定原文按产品 AUTHORIZED_TEMPLATE（config.rs）逐字节
#   回补（coder 20261223-3 轮实现先行，本注销案 spec 欠账；QA-CT-01/05 cmp 字节锚与实现口径
#   此前已对齐，本轮后 spec/实现/runner 三方一致）。键注释文本与取值范围注释逐字节随实现
#   （「反吸血封禁时长（分钟）：下载态命中 leech 判据（我方上传 ≥1MiB 且对端进账
#   <64KiB 且存活 ≥120s）后，对端 IP 在此时长内拒绝入连与拨号，到期自动解封」+
#   「取值范围：正整数（≥1）；0 或非法值拒绝启动」——min1_val fail-fast 校验，FR-02-35 族）。
#   严格校验：bool 语义不适用（整数键）；0/负/非整数 → 启动失败（拒绝启动，非回退）。
Feature: 01-config-template 配置模板自动生成

  期号 01。依据 project/mission/phase-01.md FR-01-85（v1.4 操作者指令）与 D17：
  配置文件不存在时按默认值生成全部行被注释的配置模板，每个参数注明用途与取值范围；
  已存在文件（含损坏）不重写，生成失败静默不阻塞启动。模板位置与解析语义沿 FR-01-71
  （含 EZR_HOME 重定位，D16）。v1.5 修订：键名 default_concurrency → http_concurrency
  （FR-01-88）；模板同步收录 [[proxies]] 命名代理注释示例块（FR-01-86，D18）。
  v1.9 修订（条目字段重构，FR-01-86/89）：proxies 段注释更新为 ip/port/type 字段说明 +
  三类型语义（https = 代理自身走 TLS）+ 凭证规则行（socks5 必填 / http 与 https 同级可选）；
  双示例块改为 ip/port 形态，不再含 url 行（url 键退役，按未知键忽略）。
  v1.10 修订（操作者第七批指令，模板最小化）：操作者钦定模板文本成为 default_template()
  输出的唯一权威（逐字节一致，EOF 以一个换行符收尾；v1.6 起的「契约锚点为键集与形态，
  空格/顺序可调」口径废止）。9 键保留「用途 + 取值范围 + 示例行」三行式。
  v1.11 修订（操作者 bug11 轮指令，config 三大标准表重构）：配置项划分 [common]/[http]/[bt]
  三大标准表——[common] = 公共配置（download_dir / download_slots / max_speed）+ 命名代理
  [[common.proxy]]（键名 proxies → proxy 改名迁入 [common]，字段 name/type/ip/port/username/
  password 不变）；[http] = HTTP 引擎全套（既有 block_size_http / http_concurrency /
  max_retries / auto_retry / backoff_initial / backoff_cap 六键迁入 + 新增调优键
  progress_tick_ms / sidecar_flush_secs / throttle_burst_secs / throttle_sleep_ms /
  dns_race_grace_ms——代码常量外置，缺省取代码常量）；[bt] = BT 引擎全套（既有
  http_trackers / udp_trackers 两键迁入 + 新增调优键 20 个：bt_concurrency / peer_pipeline /
  upload_slots / upload_read_concurrency / idle_eviction_secs（操作者已批默认 60）/
  connect_timeout_secs / handshake_timeout_secs / request_timeout_secs / requests_per_piece /
  rechoke_interval_secs / optimistic_interval_secs / progress_emit_min_interval_ms /
  tracker_numwant / peer_retry_base_secs / peer_retry_cap_secs / tracker_backoff_start_secs /
  tracker_backoff_cap_secs / udp_base_timeout_secs / udp_retries / seed_duration_secs——
  全部平铺表内不设子表，缺省取代码常量）。调优键统一回退口径：0/负值/非整数等非法值 →
  回退代码常量默认（与既有「0 或非法值回退默认」口径一致）；bt_concurrency 越界钳制 1–64
  （同 http_concurrency）。旧格式（顶层平铺键、[[proxies]] 表）不兼容：按未知键静默忽略、
  相关项回退默认值（操作者钦定「代码开发中没发布过，不需要兼容旧格式」，FR-01-71 未知键
  口径，零警告零迁移；场景见 01-persistence-config-12）。
  v1.12 修订（操作者 bug12 轮指令，模板注释格式修正）：①三表声明改两行式——每表改为
  `# ===== 公共配置 =====`（分隔头注释不含表名）+ 空行 + `# [common]`（表声明行），
  [http]/[bt] 同构（`# ===== HTTP 引擎配置 =====` + 空行 + `# [http]`、
  `# ===== BT 引擎配置 =====` + 空行 + `# [bt]`）；②全部 36 键三行式的首行注释
  去「键名：」前缀（如 `# rechoke_interval_secs：上传 choker 重排周期（秒）` →
  `# 上传 choker 重排周期（秒）`），「用途要点 + 取值范围要点」契约不变（键名由示例行
  本身承载，注释不重复键名）；proxy 一句头注释同步去前缀（`# proxy：命名代理列表
  （可配置多个）` → `# 命名代理列表（可配置多个）`）。模板钦定文本整体替换为 v1.12 版
  （行数与键集以 v1.14 内嵌原文实测为准 = 标题行 + 3 组「分隔头注释 + 空行 + 表声明行」+ 40 键三行式 +
  [[common.proxy]] 一句头注释 + 双示例块 + 空行分隔，权威机制沿 v1.10：default_template()
  输出与钦定原文逐字节一致，EOF 单换行收尾）。

  v1.14 修订注（操作者 bug18 轮指令五项功能之一/二/五：全局与任务级限速 + listen_port；
  FR-02-28/29/32，D67）：①模板 36 键 → 40 键——[common] 表 max_speed 退役（旧键按未知键
  静默忽略，01-throttle-proxy-14；FR-01-60 v1.42 改名注记），改入四键
  global_max_download_speed / global_max_upload_speed / task_max_download_speed /
  task_max_upload_speed（全部 = 0，格式 = 整数 B/s 或十进制单位字符串）；(BT_TBL) 表新增
  listen_port = 0（0 = 随机绑定）；②钦定文本整体替换为 v1.14 版（行集结构同 v1.13，键集
  变更如上，EOF 单换行收尾；v1.14 内嵌原文实测 = 191 行（含 48 空行））；③非法值回退沿统一回退口径（0/负/非法 → 代码默认；
  global/task 键回退 = 0 不限速，listen_port 回退 = 随机绑定）。

  v1.15 修订注（操作者 bug23 轮批准 + bug23 追轮复核反馈；FR-02-28/29 v1.11）：①四限速键
  取值范围注释改 `# 取值范围：≥0；支持 "2 MiB/s" / "500 KiB/s" / 整数 B/s`——只列取值
  形态，不含换算/兼容性说明文字（操作者复核反馈钦定：旧写法兼容性等说明不进模板）；
  ②config 键单位口径 = 新写法 KiB/MiB/GiB 二进制 + 裸整数/B 后缀 = B/s，旧写法 KB/MB/GB
  十进制废弃不再识别（含旧写法的值 = 非法 → 回退 0，FR-01-71；解析器行为，模板注释
  不展开）；③钦定文本整体替换为 v1.15 版（行数与行集结构不变 = 191 行，仅四键取值范围
  注释行文本修订，EOF 单换行收尾）。
  v1.16 修订注（操作者修订轮指令「tracker 统一 + ws(s) 支持 + BT WebRTC + config 严格校验」；
  phase-02 v1.15，FR-02-21 v1.15/FR-02-34/FR-02-35、D70；Inversion 阶段 1 受限退化 chat 输入
  选择题答案 1a/2b/3a/4a/5a，题目录重建登记见 phase-02 v1.15 注记与 handoff 待批）：
  ①[bt] 表两键替换——http_trackers/udp_trackers 退役废弃，统一单键 trackers（元素限
  http(s)/ws(s)/udp scheme，大小写不敏感；未知 scheme 或重复项拒绝启动，FR-02-35）+
  新增 peer_connection_protocol（无序数组、默认 ["tcp","webrtc"]、元素限 tcp/webrtc、
  大小写不敏感去重；未知值或重复项拒绝启动，FR-02-34）；键总数不变（40 键）；
  ②全文取值范围注释随 FR-02-35 fail-fast 翻转——「0 或非法值回退默认 / 越界钳制」类说明
  统一改「拒绝启动」（FR-01-71 回退臂退役，验收归口 01-persistence-config-04 v1.21）；
  ③模板行数不变（191 行，仅 [bt] 两键行与其注释块、各键取值范围注释文本替换）。

  v1.18 修订注（操作者裁决落实 20261113「share_ratio_gt 允许小数，保留1位小数；
  seeders_count_gt/seed_duration_m 为正整数」——v1.17 轮 D75–D79 否决窗口关闭/D79① 细化，
  phase-02 v1.22/FR-02-40）：①模板尾部 [bt.seed_exit_rule] 注释块 share_ratio_gt 取值
  范围注释行补「保留 1 位小数」（模板行数不变，仍 207 行；注释文本级改动，键面/活跃行集不变）；
  ②场景 01 取值范围表 [bt.seed_exit_rule] 行同步；③seeders_count_gt/seed_duration_m
  正整数口径追认不变。场景 01 内嵌钦定原文同步。

  v1.17 修订注（操作者修订轮指令 20261113「做种退出规则 + seed_duration_secs 废弃改
  default_seed_duration_m」；phase-02 v1.21，FR-02-40、D79；Inversion 受限退化沿
  v1.45–v1.52 先例，操作者指令文本即阶段 1 答案）：①[bt] 表键替换——seed_duration_secs
  废弃（按未知键口径直接废弃，FR-02-35 ⑤），改 default_seed_duration_m（分钟；未配置
  默认 30；正整数，0/负/非整数拒绝启动）；键总数不变（40 键）；②模板尾部新增
  [bt.seed_exit_rule] 做种退出条件注释块（整块 # 注释形态：share_ratio_gt 正浮点
  1.5 = 150% / seeders_count_gt 正整数（按实际连接种子数 x1 计算）/ seed_duration_m
  正整数（做种状态累计时长，跨重启续走）；三键全为可选，任一键取消注释配置后
  default_seed_duration_m 即失效、全部保持注释时其生效；三键任一 0/负/非整数拒绝启动；
  子表声明行保持注释——不改变活跃行集与「3 个表声明行」断言，且置于 listen_port 之后
  避免 TOML 表归属陷阱）；③钦定文本整体替换为 v1.17 版（207 行：191 + 尾部子表注释块
  16 行；seed_duration_secs 三行式原位替换为 default_seed_duration_m，行数不变；EOF 单
  换行收尾）。场景 01 的取值范围表行与内嵌钦定原文同步。

  v1.13 修订（操作者 bug14 轮指令，D63；FR-01-85 v1.13/FR-01-71 v1.39）：模板改版为
  「示例行活跃」形态——36 个键值行与 3 个表声明行（[common]/[http]/[bt]）取消注释成为
  活跃 TOML（示例值仍与代码常量默认逐键一致 ⇒ 解析结果与文件缺失一致，默认值生效不变）；
  用途/取值范围注释、3 条分隔头注释、[[common.proxy]] 双示例块保持注释（示例块含占位
  主机/凭证，取消注释会注入两个不可达的死代理，故维持注释形态——D63 登记，可回退）。
  钦定文本整体替换为 v1.13 版（174 行，行集结构与 v1.12 相同、仅键值行与表声明行去
  `# ` 前缀，EOF 单换行收尾）。场景 03 行为翻转（FR-01-71 v1.39）：损坏配置文件（非法
  TOML）→ ezr 拒绝启动并直接报错（原「不阻塞启动按默认值生效」口径退役）——解析失败
  静默回退全默认曾是「改了配置不生效」问题的根因载体（D63③）。

  Background:
    Given ezr 以独立 HOME 的干净环境启动

  Scenario: 01-config-template-01 首次运行生成全注释默认模板
    Given 不存在配置文件 <config_path>
    When 启动 ezr 并正常使用
    Then 配置文件 <config_path> 已生成
    And 3 个表声明行（[common]/[http]/[bt]）与 41 个键值行为活跃 TOML（v1.13 取消注释：无 # 前缀；v1.14：36 → 40 键；v1.17：seed_duration_secs → default_seed_duration_m 键数不变；v1.51：40 → 42 键，新增 scheduler/min_split_kib；v1.63/族A：42 → 41 键，scheduler 键随 blocks 引擎退役移除，D91；v1.65：41 → 37 键，block_size_http/throttle_burst_secs/throttle_sleep_ms/dns_race_grace_ms 四键随 MDM 完全移植退役移除，D97①；期号 03：37 → 41 键，[bt] 表新增 use_dht/use_pex/use_lsd/dht_entries 四键，FR-03-11/D131；v1.69：41 → 45 键，[bt] 表新增 super_seeding/anonymous_mode/upnp/natpmp 四键，FR-02-41；v1.70：45 → 46 键，[bt] 表新增 leech_ban_minutes，FR-02-30 v1.32 反吸血限时封禁）且其余行（用途/取值范围注释、3 条分隔头注释、proxy 一句头注释、双示例块、[bt.seed_exit_rule] 做种退出条件子表注释块——含子表声明行整块 # 注释）保持 # 注释
    And 生成的文件可解析且解析结果与文件缺失一致（示例值 = 代码常量默认逐键一致，全部默认值生效；活跃模板不改变默认行为）
    And 模板内容与操作者钦定文本逐字节一致（钦定原文行集内嵌于本场景下方注释块：标题行、3 组「分隔头注释 + 空行 + 表声明行（活跃）」、37 键三行式（首行注释无键名前缀、键值行活跃；v1.51：40 → 42 键；v1.63/族A：42 → 41 键；v1.65：41 → 37 键，四退役键移除，D97①）、[[common.proxy]] 一句头注释 + 双示例块、空行位置与行序、EOF 单换行收尾全部一致，v1.13）
    And 键 "<key>" 以注释形式给出默认值 "<default_line>"
    And 键 "<key>" 的注释说明含用途要点 "<purpose>" 与取值范围要点 "<range>"

    Examples:
      | key                          | default_line                              | purpose                                          | range                                       |
      | download_dir                 | download_dir = ""                       | 默认保存目录                                     | 留空或缺失 = 用户主目录下的下载目录         |
      | download_slots               | download_slots = 5                      | 全局下载槽位数                                   | 正整数（≥1）；0 或非法值拒绝启动            |
      | global_max_download_speed    | global_max_download_speed = 0           | 全局下载限速（全部任务合计）                     | ≥0；支持 "2 MiB/s" / "500 KiB/s" / 整数 B/s |
      | global_max_upload_speed      | global_max_upload_speed = 0             | 全局上传限速（BT 上传合计）                      | ≥0；支持 "2 MiB/s" / "500 KiB/s" / 整数 B/s |
      | task_max_download_speed      | task_max_download_speed = 0             | 新任务默认任务级下载限速                         | ≥0；支持 "2 MiB/s" / "500 KiB/s" / 整数 B/s |
      | task_max_upload_speed        | task_max_upload_speed = 0               | 新任务默认任务级上传限速                         | ≥0；支持 "2 MiB/s" / "500 KiB/s" / 整数 B/s |
      | min_split_kib                | min_split_kib = 1024                    | 动态分段调度初始切分粒度下限（KiB，v1.51 新增；v1.65/D97②：默认 256 → 12 = MDM/IDM；v1.67/D105：默认 12 → 1024 = 1 MiB，操作者钦定） | 正整数（≥1）；0 或非法值拒绝启动 |
      （v1.65 退役行：原 block_size_http 断言行——随键退役自 Examples 移除，D97①；行位保留追溯不重排）
      | http_concurrency             | http_concurrency = 8                    | 默认并发数（v1.51：默认 4 → 8）                  | 1–128 的整数；0 或越界拒绝启动（v1.51：上限 64 → 128） |
      | max_retries                  | max_retries = 5                         | 自动重试上限次数                                 | ≥1 的整数；0 或非法值拒绝启动               |
      | auto_retry                   | auto_retry = true                       | 失败后是否自动重试                               | true / false                                |
      | backoff_initial              | backoff_initial = 8.0                   | 自动重试退避初始秒                               | >0 的有限数；非法值拒绝启动                 |
      | backoff_cap                  | backoff_cap = 60.0                      | 自动重试退避封顶秒                               | >0 的有限数；非法值拒绝启动                 |
      | progress_tick_ms             | progress_tick_ms = 100                  | HTTP 下载进度事件节拍（毫秒）                    | 正整数（≥1）；0 或非法值拒绝启动            |
      | sidecar_flush_secs           | sidecar_flush_secs = 2                  | 断点 sidecar 落盘间隔（秒）                      | 正整数（≥1）；0 或非法值拒绝启动            |
      （v1.65 退役行：原 throttle_burst_secs / throttle_sleep_ms / dns_race_grace_ms 三断言行——随键退役自 Examples 移除，D97①；行位保留追溯不重排）
      | trackers                     | trackers = []                           | BT 任务默认 tracker 池（默认池来源之一，三来源合并） | 字符串数组；元素限 http(s)/ws(s)/udp scheme（大小写不敏感）；未知 scheme 或重复项拒绝启动 |
      | peer_connection_protocol     | peer_connection_protocol = ["tcp", "webrtc"] | BT peer 连接与数据传输的传输协议全局开关（v1.16 新增） | 无序字符串数组；元素限 tcp/utp/webrtc（大小写不敏感、去重，1–3 项；v1.69 修订）；未知值或重复项拒绝启动 |
      | super_seeding                | super_seeding = false                   | 超级种子模式（v1.69 新增，FR-02-41）             | true / false；非法值拒绝启动 |
      | anonymous_mode               | anonymous_mode = false                  | 匿名模式（v1.69 新增，FR-02-41）                 | true / false；非法值拒绝启动 |
      | upnp                         | upnp = false                            | UPnP IGD 端口映射（v1.69 新增，FR-02-41）        | true / false；非法值拒绝启动 |
      | natpmp                       | natpmp = false                          | NAT-PMP 端口映射（v1.69 新增，FR-02-41）         | true / false；非法值拒绝启动 |
      | bt_concurrency               | bt_concurrency = 64                     | BT 任务默认并发数（v1.68 同步：默认 20 → 64，六轮）    | 1–64 的整数；0 或越界拒绝启动                 |
      | peer_pipeline                | peer_pipeline = 64                      | 单 peer 在飞请求块数上限                         | 正整数（≥1）；0 或非法值拒绝启动            |
      | upload_slots                 | upload_slots = 4                        | 同时获得上传槽位的 peer 数                       | 正整数（≥1）；0 或非法值拒绝启动            |
      | upload_read_concurrency      | upload_read_concurrency = 128           | 上传读盘并发上限                                 | 正整数（≥1）；0 或非法值拒绝启动            |
      | idle_eviction_secs           | idle_eviction_secs = 60                 | 空闲连接置换阈值（秒）                           | 正整数（≥1）；0 或非法值拒绝启动            |
      | connect_timeout_secs         | connect_timeout_secs = 3                | 出连 TCP 拨号超时（秒）                          | 正整数（≥1）；0 或非法值拒绝启动            |
      | handshake_timeout_secs       | handshake_timeout_secs = 10             | peer 握手超时（秒）                              | 正整数（≥1）；0 或非法值拒绝启动            |
      | request_timeout_secs         | request_timeout_secs = 20               | 在飞块请求超时（秒）                             | 正整数（≥1）；0 或非法值拒绝启动            |
      | requests_per_piece           | requests_per_piece = 64                 | 单次 refill 对单 piece 的申领块上限（v1.68 同步：默认 4 → 64 整片优先申领，十一轮） | 正整数（≥1）；0 或非法值拒绝启动            |
      | rechoke_interval_secs        | rechoke_interval_secs = 10              | 上传 choker 重排周期（秒）                       | 正整数（≥1）；0 或非法值拒绝启动            |
      | optimistic_interval_secs     | optimistic_interval_secs = 30           | 乐观 unchoke 轮换周期（秒）                      | 正整数（≥1）；0 或非法值拒绝启动            |
      | progress_emit_min_interval_ms | progress_emit_min_interval_ms = 250    | 进度事件最小发送间隔（毫秒）                     | 正整数（≥1）；0 或非法值拒绝启动            |
      | tracker_numwant              | tracker_numwant = 200                   | announce 请求的 peer 数上限                      | 正整数（≥1）；0 或非法值拒绝启动            |
      | peer_retry_base_secs         | peer_retry_base_secs = 5                | peer 连接失败重试退避起始（秒）                  | 正整数（≥1）；0 或非法值拒绝启动            |
      | peer_retry_cap_secs          | peer_retry_cap_secs = 120               | peer 连接失败重试退避封顶（秒）                  | 正整数（≥1）；0 或非法值拒绝启动            |
      | tracker_backoff_start_secs   | tracker_backoff_start_secs = 8          | tracker 失败退避起始（秒）                       | 正整数（≥1）；0 或非法值拒绝启动            |
      | tracker_backoff_cap_secs     | tracker_backoff_cap_secs = 60           | tracker 失败退避封顶（秒）                       | 正整数（≥1）；0 或非法值拒绝启动            |
      | udp_base_timeout_secs        | udp_base_timeout_secs = 15              | UDP tracker 单轮超时起始（秒）                   | 正整数（≥1）；0 或非法值拒绝启动            |
      | udp_retries                  | udp_retries = 3                         | UDP tracker 超时重试次数                         | 正整数（≥1）；0 或非法值拒绝启动            |
      | leech_ban_minutes            | leech_ban_minutes = 60                  | 反吸血封禁时长（分钟）：下载态命中 leech 判据后对端 IP 限时封禁，到期自动解封（v1.70 新增，FR-02-30 v1.32） | 正整数（≥1）；0 或非法值拒绝启动 |
      | default_seed_duration_m      | default_seed_duration_m = 30            | 默认做种时长（分钟；[bt.seed_exit_rule] 任一键配置时失效） | 正整数（≥1）；0/负/非整数拒绝启动；未配置默认 30（v1.17，FR-02-40） |
      | [bt.seed_exit_rule]（注释块） | # [bt.seed_exit_rule] + 三注释键         | 做种退出条件（全部已配置条件 AND 满足 → 停止做种；未配置项不参与） | share_ratio_gt = 正浮点（保留 1 位小数，1.5 = 150%——v1.18/D79① 细化）；seeders_count_gt / seed_duration_m = 正整数（按实际连接种子数 x1 / 累计做种时长计）；任一键配置 → default_seed_duration_m 失效；0/负/非整数拒绝启动（v1.17，FR-02-40） |
      | listen_port                  | listen_port = 0                         | BT 监听端口（0 = 随机绑定）                      | 0 = 随机；1–65535 = 指定（占用回退随机+警告）；负/非法回退随机 |
      | use_dht                      | use_dht = true                          | 是否使用 DHT 网络（期号 03 新增，FR-03-11/D131） | true / false；非法值拒绝启动；false = 零 KRPC 流量 |
      | use_pex                      | use_pex = true                          | 是否使用 PeX（期号 03 新增）                     | true / false；非法值拒绝启动；false = 握手不上报 ut_pex |
      | use_lsd                      | use_lsd = true                          | 是否使用 LSD（期号 03 新增）                     | true / false；非法值拒绝启动；false = 不加入多播组 |
      | dht_entries                  | dht_entries = ["dht.libtorrent.org:25401", "dht.transmissionbt.com:6881", "router.bt.ouinet.work:6881"] | DHT 引导节点（期号 03 新增；v1.68 同步：默认改 qBt 5.3.1 三节点，六轮）   | 元素 = host:port（port 1–65535）；非字符串/空 host/无端口/端口越界/重复拒绝启动；空数组 = 仅监听被动接入 |

  （v1.13 操作者钦定模板原文——default_template() 输出与其逐字节一致，coder 不得增删改
  任何字符/空行；钦定原文共 165 行 = 标题行 + 3 组「分隔头注释 + 空行 + 表声明行（活跃）」+（v1.51：174 → 180 行，新增 scheduler/min_split_kib 两键×3 行；v1.63/族A：180 → 177 行，scheduler 键三行式退役移除，D91；v1.65：177 → 165 行，block_size_http/throttle_burst_secs/throttle_sleep_ms/dns_race_grace_ms 四键三行式退役移除，D97①；期号 03：165 → 约 207 行，[bt] 表新增 use_dht/use_pex/use_lsd/dht_entries 四键×3 行——插于 [bt] 表声明行之后 trackers 键之前，行数以实测为准；v1.68：实测 211 行（195 + 16 四键块），四键块内嵌于 trackers 键之后 peer_connection_protocol 键之前（位置随实现修正登记），bt_concurrency/requests_per_piece 两键值行修订；v1.69：实测 227 行（211 + 16 期号 02 回补四键块），[bt] 表新增 super_seeding/anonymous_mode/upnp/natpmp 四键×3 行——插于 listen_port 键之后 [bt.seed_exit_rule] 注释块之前（FR-02-41，spec 后补债收口轮），peer_connection_protocol 取值范围注释行修订（tcp/utp/webrtc 1–3 项）；v1.70：实测 232 行（227 + 5 leech_ban_minutes 五行块），[bt] 表新增 leech_ban_minutes（空行 + 3 注释行 + 键值行）——插于 udp_retries 键之后 default_seed_duration_m 键之前（FR-02-30 v1.32 反吸血限时封禁，钦定文本回补实现 AUTHORIZED_TEMPLATE 逐字节一致，spec 同步欠账收口轮））
  37 键×3 行三行式（首行注释无键名前缀、键值行活跃；v1.51：40 → 42 键；v1.63：42 → 41 键；v1.65：41 → 37 键；期号 03：37 → 41 键；v1.69：41 → 45 键；v1.70：45 → 46 键）+ [[common.proxy]] 一句头注释 +
  双示例块（各 7 行 = 1 表头行 + 6 字段行）+ 空行分隔（空行总数以内嵌原文实测为准），
  EOF 以一个换行符收尾。下为权威原文逐字节内嵌（空行即真实空行；示例值与代码常量
  默认逐键比对 40/40 一致，specifier v1.14；总行数 v1.14 实测见修订注）：
  # EZR Downloader 配置模板
  
  # ===== 公共配置 =====
  
  [common]
  
  # 默认保存目录（添加对话框目录留空时使用）
  # 取值范围：任意目录路径；留空或缺失 = 用户主目录下的下载目录
  download_dir = ""
  
  # 全局下载槽位数（同时下载的任务数上限）
  # 取值范围：正整数（≥1）；0 或非法值拒绝启动
  download_slots = 5
  
  # 全局下载限速（全部任务合计；0 = 不限）
  # 取值范围：≥0；支持 "2 MiB/s" / "500 KiB/s" / 整数 B/s
  global_max_download_speed = 0
  
  # 全局上传限速（BT 上传合计；0 = 不限）
  # 取值范围：≥0；支持 "2 MiB/s" / "500 KiB/s" / 整数 B/s
  global_max_upload_speed = 0
  
  # 新任务默认任务级下载限速（0 = 不限）
  # 取值范围：≥0；支持 "2 MiB/s" / "500 KiB/s" / 整数 B/s
  task_max_download_speed = 0
  
  # 新任务默认任务级上传限速（0 = 不限）
  # 取值范围：≥0；支持 "2 MiB/s" / "500 KiB/s" / 整数 B/s
  task_max_upload_speed = 0
  
  # 命名代理列表（可配置多个）
  # [[common.proxy]]
  # name = "办公网代理"
  # type = "http"
  # ip = "proxy.corp.example"
  # port = 8080
  # username = "alice"
  # password = "secret"
  
  # [[common.proxy]]
  # name = "本地 SOCKS5"
  # type = "socks5"
  # ip = "127.0.0.1"
  # port = 1080
  # username = "ezr"
  # password = "secret"
  
  # ===== HTTP 引擎配置 =====
  
  [http]
  
  
  # 动态分段调度切分下限（KiB）
  # 取值范围：正整数（≥1）；0 或非法值拒绝启动
  min_split_kib = 1024
  
  # 默认并发数
  # 取值范围：1–128 的整数；0 或越界拒绝启动
  http_concurrency = 8
  
  # 自动重试上限次数（达上限转停等，可按 R 手动重试）
  # 取值范围：≥1 的整数；0 或非法值拒绝启动
  max_retries = 5
  
  # 失败后是否自动重试
  # 取值范围：true / false
  auto_retry = true
  
  # 自动重试退避初始秒（指数退避序列起点）
  # 取值范围：>0 的有限数；非法值拒绝启动
  backoff_initial = 8.0
  
  # 自动重试退避封顶秒
  # 取值范围：>0 的有限数；非法值拒绝启动
  backoff_cap = 60.0
  
  # HTTP 下载进度事件节拍（毫秒）
  # 取值范围：正整数（≥1）；0 或非法值拒绝启动
  progress_tick_ms = 100
  
  # 断点 sidecar 落盘间隔（秒）
  # 取值范围：正整数（≥1）；0 或非法值拒绝启动
  sidecar_flush_secs = 2
  
  # ===== BT 引擎配置 =====
  
  [bt]
  
  # tracker 列表（BT 任务默认 tracker 池来源之一，三来源合并入池）
  # 取值范围：字符串数组，每项为 http(s)://、ws(s):// 或 udp:// 开头的 tracker announce URL（scheme 大小写不敏感）；未知 scheme 或重复项拒绝启动
  trackers = []
  
  # 是否使用 DHT（BEP 5 分布式哈希表发现）
  # 取值范围：true / false；非法值拒绝启动
  use_dht = true
  
  # 是否使用 PeX（BEP 11 peer 交换）
  # 取值范围：true / false；非法值拒绝启动
  use_pex = true
  
  # 是否使用 LSD（BEP 14 本地服务发现）
  # 取值范围：true / false；非法值拒绝启动
  use_lsd = true
  
  # DHT 引导入口（host:port 列表；空数组 = 合法，仅监听被动接入）
  # 取值范围：字符串数组，每项为 host:port（host 非空、port 1–65535）；非法元素或重复项拒绝启动
  dht_entries = ["dht.libtorrent.org:25401", "dht.transmissionbt.com:6881", "router.bt.ouinet.work:6881"]
  
  # BT peer 连接与数据传输的传输协议全局开关（无序数组；无跨协议回退）
  # 取值范围：无序字符串数组，元素限 tcp / utp / webrtc（大小写不敏感、去重，1–3 项）；未知值或重复项拒绝启动
  peer_connection_protocol = ["tcp", "webrtc"]
  
  # BT 任务默认并发数（新任务预填）
  # 取值范围：1–64 的整数；0 或越界拒绝启动
  bt_concurrency = 64
  
  # 单 peer 在飞请求块数上限（×16 KiB = 在飞窗口）
  # 取值范围：正整数（≥1）；0 或非法值拒绝启动
  peer_pipeline = 64
  
  # 同时获得上传槽位的 peer 数（choker 周期分配）
  # 取值范围：正整数（≥1）；0 或非法值拒绝启动
  upload_slots = 4
  
  # 上传读盘并发上限（进程级）
  # 取值范围：正整数（≥1）；0 或非法值拒绝启动
  upload_read_concurrency = 128
  
  # 空闲连接置换阈值（秒，无新增进账超时即断开重拨）
  # 取值范围：正整数（≥1）；0 或非法值拒绝启动
  idle_eviction_secs = 60
  
  # 出连 TCP 拨号超时（秒）
  # 取值范围：正整数（≥1）；0 或非法值拒绝启动
  connect_timeout_secs = 3
  
  # peer 握手超时（秒）
  # 取值范围：正整数（≥1）；0 或非法值拒绝启动
  handshake_timeout_secs = 10
  
  # 在飞块请求超时（秒）
  # 取值范围：正整数（≥1）；0 或非法值拒绝启动
  request_timeout_secs = 20
  
  # 单次 refill 对单 piece 的申领块上限（默认与 peer_pipeline 同值 = 整片优先申领）
  # 取值范围：正整数（≥1）；0 或非法值拒绝启动
  requests_per_piece = 64
  
  # 上传 choker 重排周期（秒）
  # 取值范围：正整数（≥1）；0 或非法值拒绝启动
  rechoke_interval_secs = 10
  
  # 乐观 unchoke 轮换周期（秒）
  # 取值范围：正整数（≥1）；0 或非法值拒绝启动
  optimistic_interval_secs = 30
  
  # 进度事件最小发送间隔（毫秒，节流）
  # 取值范围：正整数（≥1）；0 或非法值拒绝启动
  progress_emit_min_interval_ms = 250
  
  # announce 请求的 peer 数上限
  # 取值范围：正整数（≥1）；0 或非法值拒绝启动
  tracker_numwant = 200
  
  # peer 连接失败重试退避起始（秒，倍增）
  # 取值范围：正整数（≥1）；0 或非法值拒绝启动
  peer_retry_base_secs = 5
  
  # peer 连接失败重试退避封顶（秒）
  # 取值范围：正整数（≥1）；0 或非法值拒绝启动
  peer_retry_cap_secs = 120
  
  # tracker 失败退避起始（秒，倍增）
  # 取值范围：正整数（≥1）；0 或非法值拒绝启动
  tracker_backoff_start_secs = 8
  
  # tracker 失败退避封顶（秒）
  # 取值范围：正整数（≥1）；0 或非法值拒绝启动
  tracker_backoff_cap_secs = 60
  
  # UDP tracker 单轮超时起始（秒，倍增重试）
  # 取值范围：正整数（≥1）；0 或非法值拒绝启动
  udp_base_timeout_secs = 15
  
  # UDP tracker 超时重试次数
  # 取值范围：正整数（≥1）；0 或非法值拒绝启动
  udp_retries = 3
  
  # 反吸血封禁时长（分钟）：下载态命中 leech 判据（我方上传 ≥1MiB 且对端进账
  # <64KiB 且存活 ≥120s）后，对端 IP 在此时长内拒绝入连与拨号，到期自动解封
  # 取值范围：正整数（≥1）；0 或非法值拒绝启动
  leech_ban_minutes = 60
  
  # 默认做种时长（分钟，[bt.seed_exit_rule] 未配置任一键时生效）
  # 取值范围：正整数（≥1）；0/负/非整数拒绝启动；未配置默认 30
  default_seed_duration_m = 30
  
  # BT 监听端口（0 = 随机绑定）
  # 取值范围：0 = 随机绑定；1–65535 = 指定端口（占用时回退随机 + 启动警告）；负值或非法值回退随机
  listen_port = 0
  
  # 超级种子模式（任务做种期逐片分配，qBt/libtorrent super seeding 同源）
  # 取值范围：true / false；非法值拒绝启动（v1.69 新增，FR-02-41）
  super_seeding = false
  
  # 匿名模式（强制禁用 DHT/PeX/LSD/UPnP/NAT-PMP + 扩展握手 v 字段抑制）
  # 取值范围：true / false；非法值拒绝启动（v1.69 新增，FR-02-41）
  anonymous_mode = false
  
  # UPnP IGD 端口映射（会话级；SSDP 发现 → 设备服务扫描 → SOAP AddPortMapping，lease 7200s 半周期续约；匿名模式强制禁用）
  # 取值范围：true / false；非法值拒绝启动（v1.69 新增，FR-02-41）
  upnp = false
  
  # NAT-PMP 端口映射（会话级；UDP 53571 定长帧，lifetime 7200s 半周期续约；匿名模式强制禁用）
  # 取值范围：true / false；非法值拒绝启动（v1.69 新增，FR-02-41）
  natpmp = false
  
  # 做种退出条件（可选，[bt.seed_exit_rule]；全部已配置条件同时满足后任务停止做种，未配置项不参与判定）
  # 任一键取消注释后上方 default_seed_duration_m 即失效；三键全部保持注释时其生效
  # [bt.seed_exit_rule]
  
  # 分享率 ≥ a 即满足（比率语义，保留 1 位小数，1.5 = 150%）
  # 取值范围：正浮点数（保留 1 位小数，v1.18/D79①）；0 或负数拒绝启动
  # share_ratio_gt = 1.5
  
  # 种子数 ≥ b 个即满足（按实际连接种子数计算）
  # 取值范围：正整数（≥1）；0/负/非整数拒绝启动
  # seeders_count_gt = 3
  
  # 做种时间 ≥ c 分钟即满足（做种状态累计时长，跨重启续走）
  # 取值范围：正整数（≥1）；0/负/非整数拒绝启动
  # seed_duration_m = 60
  ）

  Scenario: 01-config-template-02 已有配置文件不重写不覆盖
    Given 配置文件已存在且设 [common] 表 download_slots = 2（合法生效值）
    When 启动 ezr 并正常使用
    Then 配置文件内容字节级不变（无重写、无模板追加、mtime 不因生成动作变化）
    And 下载槽位按已设值 2 生效（操作者手工配置优先于模板）

  Scenario: 01-config-template-03 损坏配置文件拒绝启动并直接报错（v1.13 行为翻转，FR-01-71 v1.39/D63③）
    Given 配置文件已存在但内容为非法 TOML（"not [valid toml ==="）
    When 启动 ezr
    Then ezr 拒绝启动（TUI 不进入、不生成任务界面）且进程以非零退出码退出
    And 报错输出含配置文件路径与「解析失败」语义（含 TOML 解析错误位置或原因，路径按 FR-01-71 语义含 EZR_HOME 重定位）
    And 配置文件内容字节级不变（损坏文件不被重写、不被模板覆盖）
    When 将配置文件修复为合法 TOML 后再次启动 ezr
    Then 启动成功并正常使用（同一文件路径，修复即恢复）

  Scenario: 01-config-template-04 生成失败静默跳过不阻塞启动
    Given 不存在配置文件且配置所在目录不可写
    When 启动 ezr 并正常使用
    Then 启动不报错、不崩溃（生成失败静默跳过，D17）
    And 全部配置项按默认值生效（与文件缺失口径一致）

  Scenario: 01-config-template-05 EZR_HOME 重定位协同生成
    Given 环境变量 EZR_HOME 指向独立目录 <ezr_home> 且其中不存在 config.toml
    When 启动 ezr 并正常使用
    Then <ezr_home>/config.toml 已生成且为全注释默认模板（生成位置随 FR-01-71/D16 语义）
    And 用户主目录 ~/.ezr/ 下未生成 config.toml（重定位生效时缺省位置不落盘）
