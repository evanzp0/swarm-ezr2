# mutation-stamp: sha256=628abe0d709d5851992eb4f733fdec95f4810f781d10e8bf1ad4739d341ed22c
# acceptance-mutation-manifest-begin
# {"version":1,"tested_at":"2026-11-25T03:26:01.682582292Z","feature_name":"01-persistence-config 持久化 · 配置 · 单实例与退出语义","feature_path":"/home/z/swarm-ezr2/project/features/01-persistence-config.feature","background_hash":"ea68af8634f29da43ee298fb3cb4da8d212da2e7b56856c59005d5b86ffde2a8","implementation_hash":"unknown","scenarios":[{"index":2,"name":"01-persistence-config-03 配置文件缺失时全部使用默认值","scenario_hash":"76e9f6a256c2a71861b4463d7b95a08194c218d13dd834e371bd2eee1d9f4da1","mutation_count":2,"result":{"Total":2,"Killed":2,"Survived":0,"Errors":0},"tested_at":"2026-11-21T14:15:45.621353364Z"},{"index":3,"name":"01-persistence-config-04 配置非法值拒绝启动并报错（v1.21 行为翻转，FR-01-71 v1.47 回退臂退役；FR-02-35）","scenario_hash":"1a97008fcae9a4ebd1ea2293f46a8a0da609a7a3dc8f1111484f522b510d6f9c","mutation_count":64,"result":{"Total":64,"Killed":64,"Survived":0,"Errors":0},"tested_at":"2026-11-21T14:15:45.621353364Z"},{"index":4,"name":"01-persistence-config-05 block_size_http 可配置生效（v1.16：下限 1 MB；v1.17：迁入 [http]）","scenario_hash":"ff7c74ac0407ef40e48368eb6095926f5d4574a9c14baa18a4bd21bd67e301f4","mutation_count":8,"result":{"Total":8,"Killed":8,"Survived":0,"Errors":0},"tested_at":"2026-11-21T14:15:45.621353364Z"},{"index":5,"name":"01-persistence-config-06 download_slots 可配置生效（v1.17：迁入 [common]）","scenario_hash":"62dedea08f53ebb0df31e0fd6bf6a743bf8aa1a99e29a26d7b10f5c8cce88847","mutation_count":1,"result":{"Total":1,"Killed":1,"Survived":0,"Errors":0},"tested_at":"2026-11-21T14:15:45.621353364Z"},{"index":7,"name":"01-persistence-config-08 Q 优雅退出断点保留重启恢复","scenario_hash":"0c1f36fa7534c122c169d217373eddf5145d9a6935fdf45d51b212329d889b0f","mutation_count":1,"result":{"Total":1,"Killed":1,"Survived":0,"Errors":0},"tested_at":"2026-11-21T14:15:45.621353364Z"}]}
# acceptance-mutation-manifest-end

# 场景清单（场景名 = feature 名称 + 稳定序号）：
#   01-persistence-config-01 任务注册表跨会话保留
#   01-persistence-config-02 数据与配置目录布局
#   （v1.4 注：config.toml 缺失时启动自动生成全注释默认模板，FR-01-85 ——
#    判据由「允许缺失」改为「缺失时自动生成」，生成细则见 01-config-template.feature）
#   01-persistence-config-03 配置文件缺失时全部使用默认值（v1.25：默认行为描述「max_speed 不限」改「不限速」，退役键名标签清理）
#   01-persistence-config-04 配置非法值拒绝启动并报错（v1.21 行为翻转：语义非法值 fail-fast，FR-02-35；v1.24：seed_duration_secs 拒绝行改判 default_seed_duration_m = 0；v1.25：max_speed 退役键拒绝行删除；v1.65/D97①：block_size_http/throttle_burst_secs/throttle_sleep_ms/dns_race_grace_ms 四行改判退役键拒绝启动——孤儿键无替代 = 拒绝，D91 口径推广）
#   01-persistence-config-05 min_split_kib 合法值两轮接受探针（v1.7/D109③ 恢复重填——原 block_size_http 块模型场景随 blocks 引擎退役；runner v1.66 min_split_kib 两轮探针追认）
#   01-persistence-config-06 download_slots 可配置生效
#   01-persistence-config-07 单实例保护
#   01-persistence-config-08 Q 优雅退出断点保留重启恢复
#   01-persistence-config-09 Esc 主界面无动作与 Ctrl+C 优雅退出终端无花屏（操作者 20261027 裁决：Esc 不退出，退出仅 Q/Ctrl+C）
#   01-persistence-config-10 EZR_HOME 环境变量重定位 .ezr 目录（v1.3/D16）
#   01-persistence-config-11 kill -9 异常终止终端自恢复（v1.3/FR-01-84）
#   01-persistence-config-12 旧格式顶层键与旧 [[proxies]] 表按未知键忽略（v1.17：config 三大标准表重构，操作者钦定不兼容旧格式；v1.21/v1.24：退役键 http_trackers/udp_trackers/seed_duration_secs 同口径静默忽略，FR-02-35/FR-02-40②；v1.25：默认行为描述「max_speed 不限」改「不限速」，退役键名标签清理）
#   01-persistence-config-13 全量配置键合法值生效冒烟（v1.18：bug13 轮操作者指令「所有 config.toml 中的配置项的都要测试验证是否可用」；v1.26：BT 判据 trackers 单键口径改标 + default_seed_duration_m 写入值口径，退役键名残留清理）
#   01-persistence-config-14 活跃模板起步改值生效链（v1.19 新增，D63②：操作者 bug14 复现路径回归——清单补登，specifier 同步轮 20261116）
#   01-persistence-config-15 发现四键严格校验与生效（期号 03 新增，FR-03-11/D131：bool 非法值/
#     dht_entries 元素非法拒绝启动 + 合法值生效 + use_* 关闭面 + C 类需重启语义）
# 期号 03 修订注（specifier 20261214，phase-03 v1.0，FR-03-11/D131；Inversion 受限退化沿
#   v1.45–v1.66 先例，操作者指令文本即阶段 1 答案）：①场景 04 拒绝集新增发现四键行——
#   [bt] use_dht/use_pex/use_lsd 非法值（非 true/false）拒绝启动；dht_entries 元素非法
#   （空 host/无端口/端口 0 或 >65535/重复条目）拒绝启动（FR-02-35 族，config 来源 fail-fast）；
#   ②场景 13 全量键合法值生效冒烟 37 → 41 键（+use_dht/use_pex/use_lsd/dht_entries）；
#   ③新增场景 15（发现四键生效与关闭面，详见场景体）；④空数组 [] 合法（仅监听被动接入，D126）；
#   运行时域名解析失败条目跳过 + 启动警告非 fail-fast（D126 运行时不可达非配置非法）。
# 期号 03 互斥裁决落注（specifier 20261221，操作者钦定「规格随实现：拒绝启动」）：场景 15
#   「重复项去重」臂退役改判拒绝启动——原「字符串精确去重（与 tracker 池同构）」与 FR-02-35
#   全局严格校验及 FR-03-11⑤、实现四方口径（config.rs dht_entries_val/单测/模板注释/QA-PC-04
#   行集）互斥，其「同构」引用的 tracker 池 config 来源实为拒绝语义；D126 尾句同轮修订；
#   产品源码零改动，runner ③ 臂断言不变（docstring 同步裁决落定）。
Feature: 01-persistence-config 持久化 · 配置 · 单实例与退出语义

  期号 01。依据 project/mission/phase-01.md FR-01-70~73、FR-01-84 与本会话澄清决定
  （默认并发键 http_concurrency，v1.5 自 default_concurrency 改名，FR-01-88；v1.3：EZR_HOME
  重定位 D16）。配置位于用户主目录
  .ezr/config.toml（或 $EZR_HOME/config.toml），注册表位于 .ezr/state/，均为原子写。
  v1.16 修订（FR-01-104/D31，操作者钦定块大小下限）：`block_size_http` 正值 < 1 MB →
  一律钳制为 1 MB 生效（场景 04 增钳制行；场景 05 原子 1 MB 下界示例行同步替换）；
  0/缺失/非法 → 默认 1 MB 口径不变；续传以 sidecar 块大小为准（一致性优先）。
  v1.17 修订（操作者 bug11 轮指令，config 三大标准表重构）：配置键迁入 [common]/[http]/[bt]
  三大标准表（键位分配见 01-config-template v1.11；proxies → [[common.proxy]] 改名迁入
  [common]）——本文件场景 Given/Examples 中的配置键一律按「<表>.<键名>」点路径书写
  （QA 会话写入 = 对应表头 + 键值行）；新增调优键（[http] 5 键 + [bt] 20 键，语义与
  缺省值见模板钦定文本）沿用本场景族的回退/生效口径：非法值回退代码常量默认、合法值
  生效。**旧格式不兼容（操作者钦定「代码开发中没发布过」）**：顶层平铺旧键与旧
  [[proxies]] 表按未知键静默忽略（零警告、零迁移，FR-01-71 未知键口径），相关项回退
  默认值——场景 12。

  v1.20 修订注（操作者 bug18 轮指令五项功能之一/二/五；FR-02-28/29/32，D67）：全量键集
  36 → 40——[common] 表 max_speed 退役（旧键按未知键静默忽略，场景 12 同口径；迁移 =
  改用 global_max_download_speed，FR-01-60 v1.42），改入四键 global_max_download_speed /
  global_max_upload_speed / task_max_download_speed / task_max_upload_speed（语义与回退见
  01-throttle-proxy v1.9 与 01-config-template v1.14）；(BT_TBL) 表新增 listen_port（0 =
  随机绑定；配置生效/占用回退随机+警告，09-bt-engine-16）。场景 13 冒烟键集同步 40 键、
  场景 14 活跃模板口径同步；新键非法值回退沿场景 04 统一回退口径。

  v1.24 同步注（操作者批准 QA 终验轮待批①，specifier FR-02-40② 退役键口径同步轮 20261116；
  FR-02-40②/FR-02-35 ③）：场景 04 Examples 残留拒绝行 bt.seed_duration_secs = 0 与
  FR-02-40②（seed_duration_secs 按未知键口径静默废弃，不报错不生效）互斥——改判
  bt.default_seed_duration_m = 0（新键标量非法 → 启动失败，FR-02-35 ③）；退役键静默忽略
  正探针（seed_duration_secs 任意取值启动成功）归口场景 12 退役键同口径条目。场景 12 判据
  面修订，场景名与稳定序号不变；runner 已按三方一致口径先行同步（suite_persistence_config.py
  QA-PC-04 v1.24）。

  v1.25 修订注（操作者批准 QA 终验轮登记待批①，specifier max_speed 退役键拒绝行同步轮
  20261116；FR-01-60 v1.42）：场景 04 Examples 拒绝行 common.max_speed = xyz 删除——
  max_speed 为 FR-01-60 v1.42 退役键，按未知键静默忽略（场景 12 同口径，单测
  legacy_max_speed_key_retired_as_unknown 承载），退役键不入拒绝集；替代键
  global_max_download_speed 拒绝行不新增——拒绝集以 runner QA-PC-04 行集（32 行）为锚
  （QA 终验轮已按三方一致口径裁定，改判 = 新增覆盖超出待批① 范围）。行为面 feature↔runner
  行集对账 32=32 归零；runner QA-PC-04 偏差注记的结案回填归 QA 面（沿 20261112 锚点对齐轮
  先例）。同形全查（沿退役键同步轮先例）另改判 2 处默认行为描述的退役键名标签：场景 03/12
  「max_speed 不限」→「不限速」（与 QA-PC-03/12 对应表述同形；行为语义零变更，仅去退役键名）。

  v1.26 修订注（操作者批准 B 案「规程重述 + runner 键集补齐」，specifier QA-PC-13 组成
  算术重述轮 20261116）：场景 13 BT 判据 trackers 表述改单键口径——原「http_trackers/
  udp_trackers = BT 对话框 trackers 预填合并来源」为 v1.21 前残留（两键已按未知键口径
  退役、不并入池，tracker 池只来自 [bt] trackers 键，场景 12 与 09-bt-engine-09 v1.41
  同口径），改「trackers = BT 对话框 trackers 预填（配置 trackers 与种子 announce 合并）」
  ；default_seed_duration_m 判据补写入值口径（exit rule 未配置时其生效：全量写入按写入
  非默认值生效、未配置默认 30 分钟——随 runner _case_13 键集补齐实写 25 对齐，QA 小轮
  紧随落实）。行为语义零变更；QA-PC-13 组成算术重述见 01-PC QA 规程 v1.26。组成算术
  按模板权威拨正（QA 同步轮）：40 活跃键 = [common] 6 + [http] 11 + [bt] 23（trackers/
  peer_connection_protocol/bt_concurrency 3 核心键 + 20 调优键），[[common.proxy]] 双条目
  为可选附加面不计入——v1.20 起沿用的「+ proxy 双条目 + [bt] 21」分解两项偏差（proxy
  误计入 +2、[bt] 少计 2）恰好抵消合 40，本轮拨正（模板权威 = 43 活跃行逐键断言锚，
  suite_config_template）。

  Background:
    Given ezr 以干净环境启动（独立 HOME，无历史注册表与配置文件）
    And 本地 fixture 服务器已启动且根目录含测试文件

  Scenario: 01-persistence-config-01 任务注册表跨会话保留
    Given 任务列表含各状态任务（下载中、等待中、已暂停、已失败、已完成）
    When 优雅退出后重新启动 ezr
    Then 全部任务（含已完成与已失败历史）与列表顺序完整还原
    And 各任务恢复到与其 sidecar/状态一致的续传点或终态

  Scenario: 01-persistence-config-02 数据与配置目录布局
    When 运行 ezr 并添加任务
    Then 用户主目录下存在 .ezr/config.toml（缺失时启动自动生成全注释默认模板，v1.4/FR-01-85，
      细则见 01-config-template.feature）与 .ezr/state/ 任务注册表
    And sidecar 文件随各自目标文件存放（不在 .ezr/ 集中存放）

  Scenario: 01-persistence-config-03 配置文件缺失时全部使用默认值
    Given 用户主目录不存在 .ezr/config.toml
    When 按默认配置下载文件 "<file>"
    Then 行为与默认值一致：并发默认 <http_concurrency>、槽位 5、块大小 1 MB、
      max_retries 5、auto_retry 开启、不限速、download_dir 为用户主目录下的下载目录

    Examples:
      | file       | http_concurrency |
      | five-m.bin | 4                   |

  Scenario: 01-persistence-config-04 配置非法值拒绝启动并报错（v1.21 行为翻转，FR-01-71 v1.47 回退臂退役；FR-02-35）
    # v1.21 修订（操作者修订轮指令「config 任意条目含未知值或重复项 → 直接启动失败并报错；
    # TOML 解析失败 → 拒绝启动；标量语义非法 → 拒绝启动」；phase-02 v1.15/FR-02-35/D70）：
    # 原「语义非法值逐键回退默认」（v1.19 口径）整臂退役——任何键的语义非法值（0/负/越界/
    # 非法字符串值/非法单位写法）= 启动失败并报错，与解析失败（01-config-template-03 v1.13）
    # 同为拒绝启动；报错含配置文件路径、键点路径与非法原因，非零退出码退出，配置文件字节级
    # 不变。Examples 键集合沿 v1.17/v1.19 点路径全量保留（「default」预期列剪除——翻转后
    # 各行预期一致无变异价值）；末行 udp_trackers 随键退役改写为 trackers / peer_connection_protocol
    # 数组行。未知键仍按静默忽略（FR-01-71 未知键口径不在本轮翻转面）。
    # v1.24 同步（操作者批准 QA 终验轮待批①，specifier FR-02-40② 退役键口径同步轮 20261116；
    # FR-02-40②/FR-02-35 ③）：seed_duration_secs 退役键按未知键口径静默废弃（不报错不生效，
    # FR-02-40②）——其拒绝行与该口径互斥，改判 default_seed_duration_m = 0（新键标量非法）；
    # 退役键静默忽略正探针（启动成功）归口场景 12。
    # v1.25 修订（操作者批准 QA 终验轮登记待批①，specifier max_speed 退役键拒绝行同步轮
    # 20261116；FR-01-60 v1.42）：common.max_speed = xyz 拒绝行删除——max_speed 退役键按
    # 未知键静默忽略（场景 12 同口径、单测 legacy_max_speed_key_retired_as_unknown 承载），
    # 退役键不入拒绝集；替代键拒绝行不新增，拒绝集以 runner QA-PC-04 行集（32 行）为锚。
    # v1.65 同步（MDM 完全移植轮 20261128，phase-05 v1.3/D97①）：block_size_http/
    # throttle_burst_secs/throttle_sleep_ms/dns_race_grace_ms 四键整键退役（孤儿键无替代）——
    # 原四行由「非法值拒绝」改判「退役键拒绝启动」（行值改合法值，证明键级拒绝与值无关）；
    # D91（scheduler）口径推广；与 seed_duration_secs/max_speed 等「有替代键 → 静默废弃」
    # 先例相区分。新增 min_split_kib = 0 非法拒绝行。
    Given 配置文件设 "<key>" = "<value>"（非法）
    When 启动 ezr
    Then 启动失败并报错（错误信息含配置文件路径、键点路径 "<key>" 与非法原因；非零退出码退出；配置文件字节级不变）

    Examples:
      | key                        | value |
      | http.block_size_http       | 1048576（键退役 = 未知键，D97①） |
      | http.throttle_burst_secs   | 1.0（键退役 = 未知键，D97①） |
      | http.throttle_sleep_ms     | 20（键退役 = 未知键，D97①） |
      | http.dns_race_grace_ms     | 1000（键退役 = 未知键，D97①） |
      | http.min_split_kib         | 0     |
      | common.download_slots      | 0     |
      | http.max_retries           | -1    |
      | http.http_concurrency      | 99    |
      | http.progress_tick_ms      | 0     |
      | http.sidecar_flush_secs    | 0     |
      | bt.bt_concurrency          | 0     |
      | bt.bt_concurrency          | 99    |
      | bt.peer_pipeline           | 0     |
      | bt.upload_slots            | 0     |
      | bt.upload_read_concurrency | 0     |
      | bt.idle_eviction_secs      | -1    |
      | bt.connect_timeout_secs    | 0     |
      | bt.handshake_timeout_secs  | 0     |
      | bt.request_timeout_secs    | 0     |
      | bt.requests_per_piece      | 0     |
      | bt.rechoke_interval_secs   | 0     |
      | bt.optimistic_interval_secs | 0    |
      | bt.progress_emit_min_interval_ms | 0 |
      | bt.tracker_numwant         | 0     |
      | bt.peer_retry_base_secs    | 0     |
      | bt.peer_retry_cap_secs     | 0     |
      | bt.tracker_backoff_start_secs | 0  |
      | bt.tracker_backoff_cap_secs | 0    |
      | bt.udp_base_timeout_secs   | 0     |
      | bt.udp_retries             | 0     |
      | bt.default_seed_duration_m      | 0     |
      | bt.trackers                | ["ftp://x/ann"]（白名单外 scheme = 未知值） |
      | bt.peer_connection_protocol | ["tcp","tcp"]（重复项） |

  Scenario: 01-persistence-config-05 min_split_kib 合法值两轮接受探针
    # v1.7 恢复重填（D109③；原「block_size_http 可配置生效」场景断言面 = blocks 块模型分块行
    # （v1.51 钉定 scheduler = "blocks"），随 blocks 引擎退役失去 premise（v1.63/族A 操作者裁决
    # 20261127，phase-05 v1.1/D91）——D91/D95 退役裁决不变、序号保留不重排；本场景按现行
    # 键面语义承载：块概念退役（D97①）后 min_split_kib = 切分下限唯一键，两轮合法值接受
    # 探针与 runner v1.66 同步追认；块大小无 UI 展示面（切分粒度无直读面，生效面由引擎
    # 单元测试承载，D83 动态分段标签承载健康观察）。
    Given ezr 以独立 EZR_HOME 启动且 config.toml 预置 [http] min_split_kib = <msk>（两轮：<msk> = 512 与 64）
    When 启动并添加 fixture 文件下载任务
    Then 启动成功零警告（min_split_kib 合法域正整数，无拒绝/无回退警告）且下载完成字节完整
    And 任务详情分块行显示动态分段口径（`<已下载>/<总字节> · 动态分段`，D83）且无块大小展示面（块概念退役，D97①/D92 沿袭）

    Examples:
      | msk |
      | 512 |
      | 64  |

  Scenario: 01-persistence-config-06 download_slots 可配置生效（v1.17：迁入 [common]）
    Given 配置文件设 [common] 表 download_slots = <slots>
    When 依次添加 <slots+2> 个下载任务
    Then 前 <slots> 个任务开始下载且任务队列栏显示「下载槽位 n/<slots>」
    And 其余任务排队等待

    Examples:
      | slots |
      | 2     |

  Scenario: 01-persistence-config-07 单实例保护
    Given ezr 实例已在运行
    When 再次启动 ezr
    Then 第二个实例在命令行提示「ezr 已在运行」并以非零退出码自动退出
    And 首个实例持续正常运行不受影响
    And 任意时刻进程中只有一个 ezr 实例

  Scenario: 01-persistence-config-08 Q 优雅退出断点保留重启恢复
    Given 任务下载至进度 ≥ <progress>
    When 按 Q 退出
    Then 传输停止且断点保留（sidecar 完整）
    And 终端恢复正常显示
    When 重新启动 ezr
    Then 任务从断点续传直至完成

    Examples:
      | progress |
      | 30%      |

  Scenario: 01-persistence-config-09 Esc 主界面无动作与 Ctrl+C 优雅退出终端无花屏
    Given 任务下载中
    When 在主界面（无浮层打开）按 "Esc"
    Then 应用无任何动作（不退出、任务继续下载；退出仅 Q/Ctrl+C，01-tui-display-07 口径）
    And 任务仍在下载（速度与进度继续推进）
    When 以 "Ctrl+C" 退出
    Then 退出语义与 Q 一致（停止传输、保留断点、保存注册表）
    And 终端无花屏残留（光标与配色恢复正常）

  Scenario: 01-persistence-config-10 EZR_HOME 环境变量重定位 .ezr 目录
    Given 环境变量 EZR_HOME 指向一个空目录
    When 运行 ezr 并添加任务（触发配置读取与注册表写入）
    Then 配置文件读取自 $EZR_HOME/config.toml 且任务注册表写入 $EZR_HOME/state/registry.json
    And 单实例锁文件位于 $EZR_HOME/state/ezr.lock
    And 用户主目录下不存在 .ezr/（默认路径未被创建）
    And EZR_HOME 为空串或未设置时回退缺省 ~/.ezr（D16 缺省口径）
    And 不同 EZR_HOME 的两组实例各自持有各自的锁与注册表（隔离语义，互不冲突）

  Scenario: 01-persistence-config-11 kill -9 异常终止终端自恢复
    Given ezr TUI 运行中（raw mode、鼠标捕获、bracketed paste 与备用屏幕已启用）
    When 从另一终端以 SIGKILL（kill -9）终止 ezr 进程
    Then 运行 ezr 的终端立即自恢复：不再出现 "32;64;10M" 形态的鼠标事件转义字符残影输出
    And 终端回到正常（cooked）模式：按键回显生效、CTRL+C 可正常产生 SIGINT 中断
    And 鼠标捕获、bracketed paste 与备用屏幕均已复位，光标与配色正常
    And 哨兵子进程随之退出，不留残留进程

  Scenario: 01-persistence-config-12 旧格式顶层键与旧 [[proxies]] 表按未知键忽略（v1.17）
    Given 配置文件为旧格式（顶层平铺键 download_slots = 2、block_size_http = 4194304、
      http_concurrency = 8、max_speed = "1 MB/s"，顶层 [[proxies]] 表含一个合法命名代理条目，
      无任何新表头）
    When 启动 ezr 并正常使用（含添加任务与打开添加对话框代理下拉）
    Then 全部旧键按未知键静默忽略：启动不报错、无任何忽略类 toast/警告（零警告零迁移，FR-01-71 口径）
    And 相关配置项全部按默认值生效（槽位 5、动态分段 min_split 默认 1 MiB、并发默认 8、不限速——现行口径：v1.62 并发默认 8、v1.65/D97① 块概念随 blocks 引擎退役）
    And 旧 [[proxies]] 条目不出现在代理下拉（proxy 键已改名迁入 [common.proxy]，旧表不读）
    And 同文件追加新表头（[common] download_slots = 3 等）后新表键正常生效（新格式不受旧键干扰）
    And 表内退役键拒绝启动口径（v1.65/D97①）：已知表含 block_size_http / throttle_burst_secs / throttle_sleep_ms / dns_race_grace_ms / scheduler 任一键（任意值）→ 启动失败并报错（孤儿键无替代 = 拒绝，D91 口径推广）——顶层平铺旧格式（无表头）整体忽略口径不变（本场景主臂）
    And 退役键同口径（v1.21，FR-02-35）：配置含旧键 http_trackers / udp_trackers 时按未知键静默忽略——不迁移、不兼容、不并入 tracker 池、不阻塞启动（旧条目直接废弃；tracker 池只来自 [bt] trackers 键，场景见 09-bt-engine-09 v1.41）
    And 退役键 seed_duration_secs 同口径（v1.24，FR-02-40②）：配置含旧键 [bt] seed_duration_secs（任意取值）时按未知键静默忽略——不迁移、不报错、无警告 toast、启动成功（退役键静默忽略正探针，与场景 04 拒绝行改判 default_seed_duration_m = 0 对账；runner 口径见 suite_persistence_config.py QA-PC-04 v1.24 正探针）

  Scenario: 01-persistence-config-13 全量配置键合法值生效冒烟（v1.18 新增，D62③）
    Given 配置文件一次性写入全部 46 键的合法非默认值（[common] 6 键 + [[common.proxy]] 双条目 + [http] 8 键 + [bt] 32 键——proxy 双条目不计入 46（可选附加面）；[bt] 32 = trackers/peer_connection_protocol/bt_concurrency 3 核心键 + 20 调优键 + leech_ban_minutes（v1.70/FR-02-30 v1.32 反吸血限时封禁）+ 发现四键（期号 03，FR-03-11/D131）+ 回补四键 super_seeding/anonymous_mode/upnp/natpmp（v1.69，FR-02-41）；v1.63/族A：scheduler 键退役（42 → 41 = 6+12+23，D91）；v1.65：block_size_http/throttle_burst_secs/throttle_sleep_ms/dns_race_grace_ms 四键退役（41 → 37 = 6+8+23，D97①）；期号 03：37 → 41（[bt] 23 → 27）；v1.69：41 → 45（[bt] 27 → 31）；v1.70：45 → 46（[bt] 31 → 32，leech_ban_minutes，FR-02-30 v1.32）；runner _case_13 键集 20261228-QA 轮已按实现口径先行补齐（含 leech_ban_minutes = 90 非默认写值臂）；另可选子表 [bt.seed_exit_rule] 保持未配置（默认形态，default_seed_duration_m 生效）；取值均在模板注明取值范围内且非代码默认）
    When 启动 ezr 并正常使用（添加 HTTP 下载、打开添加对话框与代理下拉、打开 BT 对话框）
    Then 启动不报错且无任何警告 toast（全量合法值零警告）
    And 可观察键逐项生效：download_dir = 添加对话框保存目录字段预填值；download_slots = 任务队列栏「n/<slots>」；global_max_download_speed = 下载限速生效（速度曲线封顶）、global_max_upload_speed = BT 上传限速生效、task_max_download_speed/task_max_upload_speed = 添加对话框（HTTP/BT）限速字段预填值；命名代理 = 代理下拉按配置顺序出现且可选；min_split_kib = 切分粒度按写入值生效（动态分段行为对齐，v1.65/D97②）；http_concurrency = HTTP 对话框并发自动回填值；auto_retry/max_retries/backoff_initial/backoff_cap = 失败重试行为按配置推进（序列与上限一致）；progress_tick_ms/sidecar_flush_secs = 运行期无异常（行为不劣化，无错误 toast）
    And BT 键逐项生效：listen_port = 实际监听端口生效（fixture announce port 可观察）;trackers = BT 对话框 trackers 预填（配置 trackers 与种子 announce 合并；v1.26 改标——退役键 http_trackers/udp_trackers 不并入池，v1.21/FR-02-35）；bt_concurrency = BT 对话框并发预填值；peer_pipeline/upload_slots/upload_read_concurrency/idle_eviction_secs/connect_timeout_secs/handshake_timeout_secs/request_timeout_secs/requests_per_piece/rechoke_interval_secs/optimistic_interval_secs/progress_emit_min_interval_ms/tracker_numwant/peer_retry_base_secs/peer_retry_cap_secs/tracker_backoff_start_secs/tracker_backoff_cap_secs/udp_base_timeout_secs/udp_retries/default_seed_duration_m（exit rule 未配置时其生效：全量写入按写入非默认值生效、未配置默认 30 分钟，做种倒计时正常；v1.26 写入值口径） = BT 下载与做种全程无错误（引擎行为正常、无致命 toast；v1.21：seed_duration_secs 键退役）
    And 下载正常完成且产物完整（全量配置下核心链路不致病）

  Scenario: 01-persistence-config-14 活跃模板起步改值生效链（v1.19 新增，D63②：操作者 bug14 复现路径回归）
    Given 干净 HOME 首启 ezr 生成 v1.14 活跃配置模板（40 键值行为活跃 TOML）后退出
    And 在生成的 config.toml 中直接改值：[bt] bt_concurrency = 10、[http] http_concurrency = 3、[common] download_slots = 2、[common] download_dir = "<tmp_dl>"
    When 再次启动 ezr 并正常使用
    Then 启动不报错且无任何警告 toast（活跃模板 + 手改值合法解析）
    And 下载槽位 = 2 生效（任务队列栏「n/2」，第 3 个任务排队）
    And 打开「添加任务：BT」对话框：并发字段预填 = 10（bt_concurrency 生效，修 bug：改值后仍显示默认 20）
    And 打开「添加任务：HTTP(S)」对话框：并发字段 = 3（http_concurrency 生效）、保存目录预填 = <tmp_dl>（download_dir 生效）
    And 操作者复现口径（v1.13 模板 + bt_concurrency = 10）全链路有证据：模板字节级 → 改值落盘 → 重启解析 → 对话框预填逐环可验

  Scenario: 01-persistence-config-15 发现四键严格校验与生效（期号 03 新增，FR-03-11/D131）
    Given 配置文件设 [bt] 发现四键组合 "<case>"
    When 启动 ezr 并正常使用
    Then <expect>
    And 重复项拒绝启动并报错（FR-02-35/FR-03-11⑤：报错含 bt.dht_entries 键点路径与重复项说明；specifier 20261221 互斥裁决落定——操作者钦定「规格随实现：拒绝启动」，原「字符串精确去重（与 tracker 池同构）」臂退役，tracker 池 config 来源同为拒绝语义）；空数组 [] = 仅监听被动接入无警告
    And Ctrl+R 热加载：四键变更 = C 类需重启语义（新进程生效，运行中不热切换，D81③ 口径）

    Examples:
      | case                                                          | expect                                   |
      | use_dht/use_pex/use_lsd 全缺省（未配置）                        | 默认 true 全生效（D131，与模板缺省一致）   |
      | 三 bool 全 false + dht_entries 缺省                            | 启动成功，发现面全停（零 KRPC/零 ut_pex/零多播） |
      | dht_entries = ["127.0.0.1:16999", "127.0.0.1:16999"]          | 启动失败，报错含重复项说明（FR-02-35）       |
      | dht_entries = []                                              | 启动成功，仅监听被动接入                  |
