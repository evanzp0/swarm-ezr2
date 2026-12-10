# mutation-stamp: sha256=a9236414542ff949b7cd524d0dbb513ab24007d31b551f6cedc7a9d5411a6053
# acceptance-mutation-manifest-begin
# {"version":1,"tested_at":"2026-11-25T03:26:02.439232498Z","feature_name":"03-modify-task 任务修改对话框（并发/校验/代理热生效）","feature_path":"/home/z/swarm-ezr2/project/features/03-modify-task.feature","background_hash":"6e4875af5d237f938d0e23c355fd54873fe8093078e863a4ac956481199be330","implementation_hash":"unknown","scenarios":[{"index":0,"name":"03-modify-task-01 按 m 弹出修改对话框且五字段预填当前值（v1.32：标题更名；v1.36：+限速两字段 74×12；v1.37：上传限速退役 74×11）","scenario_hash":"fd3cc7d0d75485ea8238288216b63988fb421f97000d239257e293df48f12dae","mutation_count":11,"result":{"Total":11,"Killed":11,"Survived":0,"Errors":0,"FilteredEquivalents":1},"tested_at":"2026-11-21T14:15:56.394426646Z"},{"index":1,"name":"03-modify-task-02 修改并发立即生效（上调连接数上升 / 下调即时收缩，v1.16 修订）","scenario_hash":"7b136ee804adf0dbe7fb88b3a7dcfe14b9fa91840cc9293d5bafc7f7cc6be54c","mutation_count":3,"result":{"Total":3,"Killed":3,"Survived":0,"Errors":0,"FilteredEquivalents":1},"tested_at":"2026-11-21T14:15:56.394426646Z"},{"index":2,"name":"03-modify-task-03 修改代理立即对新连接生效","scenario_hash":"2a78017ee5ee3f6cdfa85c0541d5d821747464a44cb09233a2b6eccc8f037a98","mutation_count":4,"result":{"Total":4,"Killed":4,"Survived":0,"Errors":0},"tested_at":"2026-11-21T14:15:56.394426646Z"},{"index":3,"name":"03-modify-task-04 修改校验算法与校验码，完成校验按新值判定","scenario_hash":"d30e7707823214007d73148d051d8f1033c851b6cf5059473dcccecfdf8a93f6","mutation_count":10,"result":{"Total":10,"Killed":10,"Survived":0,"Errors":0},"tested_at":"2026-11-21T14:15:56.394426646Z"},{"index":4,"name":"03-modify-task-05 选择 NONE = 清除校验（v1.32 重写）","scenario_hash":"a0ca15d26b2fdfd18ed9c64267fc7a2eed8ff41ed1deae4a7d0eb4513e0ff105","mutation_count":1,"result":{"Total":1,"Killed":1,"Survived":0,"Errors":0},"tested_at":"2026-11-21T14:15:56.394426646Z"},{"index":5,"name":"03-modify-task-06 非法输入不生效并聚焦提示（不关闭对话框）","scenario_hash":"586c66763352ac9a483bb7d3814115850c2cb64239c3ef227fb6d9b1811be977","mutation_count":2,"result":{"Total":2,"Killed":2,"Survived":0,"Errors":0},"tested_at":"2026-11-21T14:15:56.394426646Z"},{"index":6,"name":"03-modify-task-07 已完成任务按 m 拒绝（toast 提示）","scenario_hash":"f0160549ee2bea074a135d2774185f0226e2d6a9a6fd82c93c82c9536b6b9da5","mutation_count":1,"result":{"Total":1,"Killed":1,"Survived":0,"Errors":0},"tested_at":"2026-11-21T14:15:56.394426646Z"},{"index":7,"name":"03-modify-task-08 修改后注册表立即落盘（重启保留新参数）","scenario_hash":"ec5c134bb48c5176db3dcfb3ff49eaaf1d7dac0532b9cbb67fd4d384fff69f07","mutation_count":2,"result":{"Total":2,"Killed":2,"Survived":0,"Errors":0,"FilteredEquivalents":1},"tested_at":"2026-11-21T14:15:56.394426646Z"},{"index":8,"name":"03-modify-task-09 修改对话框支持粘贴（校验码/并发字段）","scenario_hash":"1fcfa3ff2aed193d77bc8e48b1d626b34e721b8207a326ea4f10126110fe25d6","mutation_count":10,"result":{"Total":10,"Killed":10,"Survived":0,"Errors":0},"tested_at":"2026-11-21T14:15:56.394426646Z"},{"index":9,"name":"03-modify-task-10 修改下载限速立即生效（v1.37，FR-02-29/FR-02-26；v1.38：清空回填 + fmt 回显）","scenario_hash":"213d5d44ab980e7720fed3fa7820f5577e351c8152b474ef63f78b593ceca388","mutation_count":8,"result":{"Total":8,"Killed":8,"Survived":0,"Errors":0,"FilteredEquivalents":1},"tested_at":"2026-11-21T14:15:56.394426646Z"}],"equivalence_filter_hash":"4c27edfa2594dc8d2f00432118d1f2b4a058de24d22cd0f1515aaaea4e689bb2"}
# acceptance-mutation-manifest-end

# 场景清单（场景名 = feature 名称 + 稳定序号）：
#   03-modify-task-01 按 m 弹出修改对话框且预填当前值（v1.32 修订：标题更名；v1.36 修订：+下载限速/上传限速，74×12；v1.37 修订：「上传限速」退役——六字段→五字段，74×12→74×11）
#   03-modify-task-02 修改并发立即生效（上调连接数上升 / 下调即时收缩，v1.16 修订）
#   03-modify-task-03 修改代理立即生效（v1.39：存量连接端点改道——「在途请求按旧代理完成」退役）
#   03-modify-task-04 修改校验算法与校验码，完成校验按新值判定
#   03-modify-task-05 选择 NONE = 清除校验（v1.32 重写：清除路径改由 NONE 选项承载，原「清空校验码」退役）
#   03-modify-task-06 非法输入不生效并聚焦提示（不关闭对话框）
#   03-modify-task-07 已完成任务按 m 拒绝（toast 提示）
#   03-modify-task-08 修改后注册表立即落盘（重启保留新参数）
#   03-modify-task-09 修改对话框支持粘贴（校验码/并发字段，v1.17 新增）
#   03-modify-task-10 修改限速立即生效（v1.36 新增，FR-02-29/FR-02-26；v1.37 修订：下载限速单字段 + 二进制单位 + 非法 toast 新文案；v1.38 修订：清空回填 config 默认 + fmt 回显）
#   03-modify-task-11 修改对话框 Cookies 预填、修改立即生效与清空清除（v1.40 新增，FR-01-120/D114/D115：74×11→74×16、代理之后焦点 5、按钮 6/7 顺延；v1.41/D118：74×17、Cookies 盒外框 6 行可视 4 行）
# v1.40 修订注（操作者 20261209 轮指令「添加和修改 http 下载任务窗口，增加一个 Cookies 的多行文本输入框，要有垂直滚动条，高度有三行。如果 Cookies 有值，则在下载的 http 请求的 header 中需要带上 Cookies」+ 自主决策授权；FR-01-120 + D111–D117）：①修改对话框 74×11 → **74×16**（内框 14 = 字段 5 + Cookies 盒 5 + 空 1 + 按钮 1 + 底 padding 2；Cookies 多行输入盒插在代理之后 = 焦点 5，按钮顺延 = 确定 6 / 取消 7，D111）；②Cookies 盒形态/键位与添加框同口径（圆角边框 + 标题 ` Cookies ` + 可视 3 行 + wrap + 仅垂直滚动条；ALT+ENTER 换行、Enter 确定、↑↓←→ 框内光标、粘贴多行分行，D112/D113）；③打开预填 = 任务存储 cookies 原样；确认 = 各行 trim 去空行 "; " 连接落库，非空 → 全部 HTTP 请求携带 Cookie 头（请求面断言见 01-download-engine-17），清空确认 = 清除（落空串不再携带），未触碰不回写（D114/D115）。
# v1.38 修订注（操作者 bug23 轮批准；FR-02-29 v1.11，D67②）：①修改框限速字段**清空（留空）后
# 确认 = 回填 config 任务级默认** task_max_download_speed（HTTP 无上传字段；原 v1.36/v1.37
# 「留空 = 保持当前值」口径退役，操作者面板批准反转）；非法不生效并聚焦口径不变；
# ②预填/回显改 fmt 规范化显示（GiB→MiB→KiB→B 整除链、非 1024 整倍数显裸 N B/s、0 显 0；
# fmt→parse 恒等；原「预填整数 B/s」口径退役）——512 B/s 任务预填显示 `512 B/s`
# （操作者验收判据）；③裸数字输入确认恒按 B/s。场景 10 随修订。
# v1.37 修订注（操作者 bug21 修订轮批准；FR-02-29 v1.10/D67② 修订，细则同 01-add-task v1.40 注记）：
# ①「上传限速」字段自 HTTP 修改对话框退役：74×12 → 74×11（字段 6→5：并发 / 下载限速 / 校验 /
# 校验码 / 代理；焦点表回缩 = 字段 0–4、按钮 5/6；按钮行 y −1）；②限速字段（下载限速）单位口径
# 二进制化 + 键入/粘贴即规范化显示 + 占位退役；③修改框限速非法 toast 统一
# `⚠ 限速值非法（整数 B/s 或单位字符串，如 512 KiB/s）`（原十进制文案退役）；预填任务当前值、
# 留空保持当前值、非法不生效并聚焦、确认后立即生效口径均不变。
# v1.36 修订注（操作者 bug18 轮指令五项功能之二「任务级上传/下载速度限制」；FR-02-29，D67）：
# ①修改对话框 74×10 → 74×12（字段 4→6：并发 / 下载限速 / 上传限速 / 校验算法 / 校验码 /
# 代理；两限速字段插在并发之后；焦点表扩展、按钮序号顺延 +2，字段行 y +1、按钮行 y +2）；
# ②限速字段预填任务当前值（存量任务注册表无该字段 = 0（不限））；输入接受整数 B/s 或十进制
# 单位字符串；留空 = 保持当前值；非法 = 不生效并聚焦提示（沿 03-modify-task-06 口径，
# 不关窗）；③确认后立即生效（FR-02-26/FR-01-87 口径）且注册表落盘（03-modify-task-08）。
# v1.30 同步注（操作者指令，对齐 ezr-demo 重构版）：修改对话框 74×9、无底部提示行（P3/FR-01-107）——
# 本文件仅场景 07 toast 文案逐字校准（`⚠ 已完成任务不可修改`）与 D20 适用范围口径不变；
# 对话框通用语义（Tab/Enter/Esc、下拉、拖拽、点击外部忽略）见 01-tui-display-19 与帮助窗口【弹窗】组。
# v1.32 同步注（操作者 20261021 指令，对齐 ezr-demo m3 §6.2 与 demo 源码，逐条经源码核证）：
# ①标题「 修改任务 」→「 修改任务：HTTP(S) 」（74×9 不变）；②无校验码任务打开预填 NONE；
# 选中 NONE 即校验码实时清空且不可输入（逐键/粘贴同拦截），选 NONE 确定 = 清除校验——
# 原「清空校验码 = 清除校验」路径退役（场景 05 重写）；③非 NONE 算法校验码必填——空提交
# 拒绝 toast `⚠ {算法} 校验码不可为空（需 N 位十六进制）` + 聚焦校验码字段（与添加框同口径）。
# v1.34 同步注（操作者 20261023 指令，对齐 ezr-demo 重构版 padding 统一 README 变更记录 17，
# 逐条经 ui.rs draw_task_dialog 源码核证）：对话框尺寸 74×9 → 74×10（底部补齐 1 行 padding——
# 内框 = 顶 1 + 字段 4 + 空 1 + 按钮 1 + 底 1，FR-01-115/FR-01-87 v1.34；字段行/按钮行 y 不变、
# 字段行 x = 内框 + 2、行宽 = 内框 − 4）；顶边框行右端 [✗] 关闭按钮（FR-01-114，原地松开 = 取消）。
# v1.35 同步注（操作者 bug16 轮指令，FR-02-26 总规则 + D65）：本对话框 = 任务窗口参数改动
# 确认后立即生效总规则在 HTTP 任务窗口的既有实例——并发/校验/代理确认后立即生效口径
# （D19/v1.16/D30，场景 02/03/04/05）维持不变，无场景修订、无行为改判；BT 侧对齐口径
# （修改任务：BT 并发热调、引擎不重启）见 features/08-modify-bt.feature v1.3。
Feature: 03-modify-task 任务修改对话框（并发/校验/代理热生效）

  期号 01。依据 project/mission/phase-01.md FR-01-87（v1.5 操作者指令）与 D19/D20：
  列表选中任务按 m 弹出修改对话框（v1.32 起标题「 修改任务：HTTP(S) 」，原「 修改任务 」退役），可改并发/校验算法/校验码/代理，确定后立即生效；
  立即生效口径（D19）：并发 = 下一调度周期（上调新 worker 立即加入，下调多余 worker 完成当前
  块后退出）；代理 = 之后新发起的连接（在途请求按旧代理完成）；校验 = 完成校验时采用最新值。
  适用范围（D20，待操作者复核）：非「已完成」任务均可按 m；已完成任务 toast 拒绝。
  v1.16 修订（D30 改判）：并发下调由「块后收缩」改为**即时收缩**——超额 worker 在传块请求
  立即中断（块内已写字节保留，进度无损），连接面板对应连接行约一进度帧内消失；「全程已下载
  字节单调不减」断言继续成立（被中断块的字节保留，后续连接可从块内偏移接续）。
  v1.17 增补（FR-01-06 v1.17 修订）：bracketed paste 覆盖修改对话框文本字段（并发/校验码），
  过滤/容量与添加对话框同口径；算法/代理下拉展开时与按钮焦点不接收。
  v1.39 修订（specifier 遗留项收口轮 20261206，handoff 遗留⑤结案）：代理臂改判——热切确定后
  新端点经 Reconfigure watch 通道下发（20261204 修改任务三 bug 修复轮引擎语义，端点改道门），
  存量连接在传响应体弃旧提交游标、原地以新端点重请求（连接数守恒、字节单调、任务不暂停）；
  原 D19 期代理臂「之后新发起的连接（在途请求按旧代理完成）」在动态分段长连接语义下退役
  （原口径下大文件新连接遥不可及，「新请求出现在目标 proxy 日志」判据不可达——v1.62 期
  runner 曾以「暂停→恢复」作确定性重连触发，该绕过手法随本轮退役）。场景 03 随此改判。
  v1.41 同步注（遗留清理轮 20261210，phase-01 v1.61/D118）：对话框 74×16 → 74×17（Cookies 盒
  外框 5 → 6 行、可视 4 行，滚动条 track_len = 2 全交互面 + thumb 小盒固有量化口径——随
  20261209 交互修复轮追认，产品零改动面）；另：单流降级任务的端点热切臂 =
  13-http-turbo-21（v1.7/D108）——本场景断言面为分段路径存量连接改道，单流降级（无 Range
  服务器/无长度）任务热切 = 在传响应体弃旧换新 + 跳过已落盘前缀（FR-05-12 v1.7 第四臂）。

  Background:
    Given ezr 以干净环境启动（独立 HOME，无历史注册表与配置文件）
    And 本地 fixture 服务器已启动且根目录含测试文件
    And 本地 fixture 代理（可区分记录经手请求，支持 --name 多实例）已启动

  Scenario: 03-modify-task-01 按 m 弹出修改对话框且五字段预填当前值（v1.32：标题更名；v1.36：+限速两字段 74×12；v1.37：上传限速退役 74×11）
    Given 添加任务时设并发 <concurrency>、校验 <algo>/<value>、代理 <proxy>、任务级下载限速 <down>
    When 列表选中该任务按 m
    Then 弹出「修改任务：HTTP(S)」对话框（74×17；v1.32 标题更名，原「修改任务」退役；v1.34/FR-01-115：74×9 → 74×10 底部补齐 1 行 padding；v1.36/FR-02-29：74×10 → 74×12 新增限速两字段；v1.37/FR-02-29 v1.10：74×12 → 74×11「上传限速」字段退役，字段行 x = 内框 + 2；v1.40/FR-01-120：74×11 → 74×16 新增 Cookies 输入盒；v1.41/D118：74×16 → 74×17 Cookies 盒外框 6 行）：
      并发输入框 = <concurrency>、下载限速输入框 = <down_parsed>（无占位提示）、算法下拉 = <algo>、校验码输入框 = <value>、代理下拉 = <proxy>（v1.37 无上传限速字段）
    And 字段焦点次序 = 并发 → 下载限速 → 算法 → 校验码 → 代理 → 确定 → 取消（键盘可完整操作）
    When 另选一个无校验码任务（NONE 创建或清除校验后）按 m
    Then 算法下拉预填 "NONE" 且校验码输入框为空、不可输入（v1.32/FR-01-87：无校验任务预填 NONE）

    Examples:
      | concurrency | algo    | value                            | proxy    | down     | down_parsed |
      | 3           | SHA-256 | <fixture 摘要>                    | 直连     | 0        | 0           |
      | 3           | SHA-256 | <fixture 摘要>                    | 直连     | 1 MiB/s  | 1048576     |

  Scenario: 03-modify-task-02 修改并发立即生效（上调连接数上升 / 下调即时收缩，v1.16 修订）
    Given 任务以并发 <before> 下载中（文件足够大以维持多块在途）
    When 按 m 将并发改为 <after> 并确定
    Then 上调（<after> > <before>）：详情活跃连接数在下一调度周期升至 ≤ <after>
    And 下调（<after> < <before>）：确定后约 1 秒内（进度帧粒度）活跃连接数降至 ≤ <after>，
      多余连接的传输立即中断（不等待块边界）且其连接行从并发面板消失
    And 被中断块的块内已写字节保留（分块进度不减、已下载字节单调不减），
      后续连接可从块内偏移接续该块
    And 全程任务不暂停

    Examples:
      | before | after |
      | 1      | 4     |
      | 4      | 1     |

  Scenario: 03-modify-task-03 修改代理立即生效（v1.39：存量连接端点改道——「在途请求按旧代理完成」退役）
    Given 任务以 <before_proxy> 下载中（多块文件，传输持续）
    When 按 m 将代理改为 <after_proxy> 并确定
    Then 存量连接经端点改道立即以 <after_proxy> 重发，新发起连接同经 <after_proxy> 执行
      （fixture 目标代理日志出现该任务新请求；切换直连时两代理日志均不再增长）
    And 任务不暂停、活跃连接数守恒（连接行原地保持，不收缩回补）且已下载字节单调不减；
      任务最终完成且文件正确

    Examples:
      | before_proxy | after_proxy             |
      | 直连         | http://127.0.0.1:18766 |
      | proxy-a      | 直连                    |

  Scenario: 03-modify-task-04 修改校验算法与校验码，完成校验按新值判定
    Given 任务下载中且原校验为 <orig_algo>/<orig_value>（或无校验）
    When 按 m 将校验改为 <new_algo>/<new_value> 并确定
    Then 任务完成时按新算法/校验码校验：正确值 → 状态「已完成」+ 校验通过标识；
      错误值 → 校验失败提示（错误摘要入详情）

    Examples:
      | orig_algo | orig_value      | new_algo | new_value        | verdict |
      | 无        |                 | SHA-256  | <正确摘要>        | 通过    |
      | SHA-256   | <正确摘要>       | MD5      | <错误摘要>        | 失败    |

  Scenario: 03-modify-task-05 选择 NONE = 清除校验（v1.32 重写）
    Given 任务原设校验 SHA-256/<某摘要>
    When 按 m 将校验算法选为 "NONE"（选中即时生效：校验码输入实时清空且不可输入）并确定
    Then 详情显示无校验期望；任务完成时不校验直接「已完成」（无校验通过/失败标识）
    And 清除路径唯一 = NONE 选项（原「清空校验码 = 清除校验」退役——非 NONE 算法校验码必填，
      留空确定被拒绝：toast `⚠ SHA-256 校验码不可为空（需 64 位十六进制）` + 聚焦校验码字段，v1.32）

    Examples:
      | file       |
      | one-m.bin  |

  Scenario: 03-modify-task-06 非法输入不生效并聚焦提示（不关闭对话框）
    Given 修改对话框已打开
    When 校验码输入与所选算法位数不符的十六进制（如 SHA-256 配 32 位 hex）并确定
    Then 对话框不关闭、参数不生效（任务无变化）；校验码字段聚焦并提示位数不符
    And 修正为合法值后确定生效（正向路径恢复）

    Examples:
      | algo    | bad_value                        |
      | SHA-256 | deadbeef（8 位）                  |

  Scenario: 03-modify-task-07 已完成任务按 m 拒绝（toast 提示）
    Given 列表存在一个「已完成」任务
    When 选中它按 m
    Then 不弹对话框；toast 逐字显示 "⚠ 已完成任务不可修改"（v1.30 逐字校准，对齐 ezr-demo 重构版源码）

    Examples:
      | file       |
      | one-m.bin  |

  Scenario: 03-modify-task-08 修改后注册表立即落盘（重启保留新参数）
    Given 任务下载中（或暂停），按 m 修改并发/校验/代理并确定
    When 立即退出 ezr（Q）后重新启动
    Then 该任务的并发/校验算法/校验码/代理与修改后一致（详情与修改对话框预填可证）
    And 续传/重试按新参数执行

    Examples:
      | file       | concurrency | proxy    |
      | big-m.bin  | 2           | proxy-a  |

  # v1.17 新增（FR-01-06 v1.17 修订；操作者 20261009 第十四批指令缺陷 A）：
  # 粘贴路由扩展到修改对话框——原实现门条件仅放行添加对话框，修改对话框
  # 校验码字段无法粘贴。过滤/容量与逐键输入同口径（校验码仅 hex ≤128 位、
  # 并发仅数字 ≤2 位）；下拉展开与按钮焦点不接收。
  Scenario: 03-modify-task-09 修改对话框支持粘贴（校验码/并发字段）
    Given 列表选中任务按 m 弹出修改对话框
    When 以终端粘贴（bracketed paste）向校验码字段粘贴含杂质的 <algo> 摘要 <pasted>
    Then 校验码字段仅接收十六进制字符 <expected_hex>（≤128 位）
    And 以终端粘贴向并发字段粘贴 <conns_pasted>
    Then 并发字段仅接收数字且不超过 2 位，结果为 <conns_expected>
    When 算法下拉展开后（或焦点在按钮上）以终端粘贴任意文本
    Then 粘贴被忽略、参数无变化

    Examples:
      | algo    | pasted                     | expected_hex     | conns_pasted | conns_expected |
      | SHA-256 | "  zzFF88ff00!dead-beef  " | FF88ff00deadbeef | "1a2b3"      | 12             |
      | MD5     | "0123456789abcdefg"        | 0123456789abcdef | "9x64"       | 96             |


  # v1.36 新增（操作者 bug18 轮指令，FR-02-29/FR-02-26 + D67）：修改限速两字段立即生效。
  # v1.37 修订（FR-02-29 v1.10）：HTTP 修改框仅下载限速单字段；二进制单位；非法 toast 统一新文案。
  # v1.38 修订（FR-02-29 v1.11，D67②）：清空确认 = 回填 config 任务级默认（原「留空保持」退役）+
  # 预填/回显 fmt 规范化显示（512 B/s 任务预填 `512 B/s`，操作者验收判据）。
  Scenario: 03-modify-task-10 修改下载限速立即生效（v1.37，FR-02-29/FR-02-26；v1.38：清空回填 + fmt 回显）
    Given 任务以任务级下载限速 <before> 运行中（下载中/暂停均可，已完成拒绝不变）且 config [common] task_max_download_speed = <cfg>
    When 按 m 将下载限速改为 <after> 并确定（键入/粘贴即规范化显示为二进制形态，如输入 1M 显示 1 MiB/s）
    Then 对话框关闭、任务保持原状态（不重启、不重新排队），速度约束约一进度帧内向 <after> 收敛
    And toast 报告修改成功且注册表立即落盘（重启后保留新限速，03-modify-task-08 口径）
    When 限速字段输入非法值（如 "abc"）后确定
    Then 不生效：toast 逐字显示 "⚠ 限速值非法（整数 B/s 或单位字符串，如 512 KiB/s）"、焦点回下载限速字段、对话框不关闭（03-modify-task-06 口径）
    When 下载限速字段清空（删除全部预填字符）后直接确定
    Then 任务级下载限速回填 config 任务级默认 <cfg>（v1.38 反转：原「留空 = 保持当前值」口径退役，操作者批准；toast 与落盘同上，注册表落 config 默认值）
    And 重开对话框预填显示 <cfg> 的 fmt 形态（如 cfg = 2 MiB/s → 预填 "2 MiB/s"；cfg = 2000000 → 预填 "2000000 B/s"；cfg = 0 → 预填 "0"）
    And 任务注册表任务级下载限速 = 512（裸整数 B/s）时重开对话框预填显示 "512 B/s"（fmt 回显：非 1024 整倍数显裸 N B/s，v1.38 操作者验收判据；1 MiB/s → "1 MiB/s"、0 → "0" 同口径）

    Examples:
      | before    | cfg     | after     |
      | 0         | 2 MiB/s | 1 MiB/s   |
      | 1 MiB/s   | 2 MiB/s | 500 KiB/s |
      | 500 KiB/s | 2 MiB/s | 0         |

  # v1.40 新增（操作者 20261209 轮指令，FR-01-120 + D114/D115）：Cookies 预填、修改立即生效与清空清除。
  # 74×11 → 74×16（内框 14 = 字段 5 + Cookies 盒 5 + 空 1 + 按钮 1 + 底 padding 2），焦点 5 = Cookies、按钮 6/7 顺延（D111）。
  # v1.41/D118：74×16 → 74×17（内框 15 = 字段 5 + Cookies 盒 6 + 空 1 + 按钮 1 + 底 padding 2），盒外框 6 行 = 边框 2 + 可视 4。
  Scenario: 03-modify-task-11 修改对话框 Cookies 预填、修改立即生效与清空清除（v1.40 新增，FR-01-120/D114/D115）
    Given 任务以 Cookies "<orig>" 创建（Cookies 有值任务，下载中或已暂停）
    When 列表选中该任务按 m
    Then 弹出「修改任务：HTTP(S)」对话框 74×17（v1.40/FR-01-120：74×11 → 74×16 新增 Cookies 输入盒——代理之后焦点 5，按钮 6/7 顺延；v1.41/D118：74×16 → 74×17 盒外框 +1 行）且 Cookies 盒预填 "<orig>"（存储值原样回显，D115）
    And 焦点次序 = 并发 → 下载限速 → 算法 → 校验码 → 代理 → Cookies → 确定 → 取消（v1.40 顺延，键盘可完整操作）
    When 将 Cookies 改为 "<after>" 并确定（Enter 在 Cookies 盒 = 确定）
    Then 对话框关闭、任务参数更新且注册表 cookies = "<after>"（toast 与落盘沿 03-modify-task-08 口径；重启后下载请求按新值携带——请求面断言见 01-download-engine-17）
    And 重开修改框 Cookies 盒回显 "<after>"（回读一致，D115）
    When 清空 Cookies 盒（删除全部内容）后直接确定
    Then 注册表该任务 cookies 为空串（清空确认 = 清除，D114；后续请求不再携带 Cookie 头）且重开修改框 Cookies 盒为空
    When 按 m 修改其他参数（如并发）并确定（Cookies 盒不触碰）
    Then cookies 保持清空后的值不变（未触碰字段不回写）

    Examples:
      | orig         | after               |
      | k1=v1; k2=v2 | sid=abc; theme=dark |
