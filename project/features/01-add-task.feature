# mutation-stamp: sha256=6214e02f0316109fa667b23680d85f2772c82c9dc7ab7f62f9bc4adf30a759a1
# acceptance-mutation-manifest-begin
# {"version":1,"tested_at":"2026-11-25T03:26:01.132629100Z","feature_name":"01-add-task 任务添加（对话框与 CLI）","feature_path":"/home/z/swarm-ezr2/project/features/01-add-task.feature","background_hash":"ea68af8634f29da43ee298fb3cb4da8d212da2e7b56856c59005d5b86ffde2a8","implementation_hash":"unknown","scenarios":[{"index":0,"name":"01-add-task-01 对话框六字段创建任务（v1.39：+下载限速/上传限速 74×14；v1.40：上传限速退役 74×13）","scenario_hash":"e8d40faf658befa4e731be0d4871ba8d605159d3d500734a6db595398a08eca9","mutation_count":6,"result":{"Total":6,"Killed":6,"Survived":0,"Errors":0},"tested_at":"2026-11-21T14:15:35.570242332Z"},{"index":3,"name":"01-add-task-03 校验码非法字符逐键拒绝（输入即过滤；空提交拒绝臂 v1.32 增补）","scenario_hash":"13f2121354dde08b903189669d685e0a316b86fbeea9c207e0dfe735473f9df1","mutation_count":2,"result":{"Total":2,"Killed":2,"Survived":0,"Errors":0},"tested_at":"2026-11-21T14:15:35.570242332Z"},{"index":4,"name":"01-add-task-04 校验码位数与算法不符确认报错","scenario_hash":"4c432ea8d2de3c5da6b591957ed3e5509d9069e35e4b06adb3ba17359ca04761","mutation_count":6,"result":{"Total":6,"Killed":6,"Survived":0,"Errors":0},"tested_at":"2026-11-21T14:15:35.570242332Z"},{"index":6,"name":"01-add-task-06 并发数留空或非法回退默认 4","scenario_hash":"138fa8c2e6ace494e549963d51fde528f0b7423780bd8e7eceace5f1dbad4c08","mutation_count":4,"result":{"Total":4,"Killed":4,"Survived":0,"Errors":0},"tested_at":"2026-11-21T14:15:35.570242332Z"},{"index":7,"name":"01-add-task-07 URL 仅接受 http(s)（含无协议前缀拒绝）","scenario_hash":"eb429a04c1218f6f9dc199b88533b031b57038f83e559a65856a75686a862e38","mutation_count":3,"result":{"Total":3,"Killed":3,"Survived":0,"Errors":0},"tested_at":"2026-11-21T14:15:35.570242332Z"},{"index":8,"name":"01-add-task-08 文件名推导优先级","scenario_hash":"25477ea159ba8a774197060601fdf7ce498a0c806d4731ad2d03435c99a94cc5","mutation_count":15,"result":{"Total":15,"Killed":15,"Survived":0,"Errors":0},"tested_at":"2026-11-21T14:15:35.570242332Z"},{"index":10,"name":"01-add-task-10 目标文件已存在自动追加序号","scenario_hash":"db1c6c75c376201040adee78fca55840f5d12aa1a1b47a3683b6d178335822d8","mutation_count":2,"result":{"Total":2,"Killed":2,"Survived":0,"Errors":0},"tested_at":"2026-11-21T14:15:35.570242332Z"},{"index":11,"name":"01-add-task-11 保存目录缺省链、打开预填与归一（v1.35 重写：~ 展开 + 相对→绝对，FR-01-03 v1.38/D62）","scenario_hash":"9e235b0d6f00e16cdac45589a7c6384d0885140bffcbf8d46fbe7932d7a32a0e","mutation_count":20,"result":{"Total":20,"Killed":20,"Survived":0,"Errors":0},"tested_at":"2026-11-21T14:15:35.570242332Z"},{"index":12,"name":"01-add-task-12 CLI 参数创建任务且 -x <算法>=<校验码> 显式指定算法","scenario_hash":"555586abb507999f933f357cd85254c92fa0e82eba534ce36599a3d1f6c09ef7","mutation_count":15,"result":{"Total":15,"Killed":15,"Survived":0,"Errors":0},"tested_at":"2026-11-21T14:15:35.570242332Z"},{"index":13,"name":"01-add-task-13 CLI -x 非法（缺前缀/算法无法识别/位数不符）启动报错退出","scenario_hash":"c2367c892f1da1798e52a1bbb3a81c7f44492a47fb9fc02a6d0160808ae0ae4f","mutation_count":6,"result":{"Total":6,"Killed":6,"Survived":0,"Errors":0},"tested_at":"2026-11-21T14:15:35.570242332Z"},{"index":14,"name":"01-add-task-14 CLI -c 非法值启动报错退出","scenario_hash":"6a8b9615322c21901218413cc29ffcaf54aeb007963d7c026edaff30a5dfd899","mutation_count":6,"result":{"Total":6,"Killed":6,"Survived":0,"Errors":0},"tested_at":"2026-11-21T14:15:35.570242332Z"},{"index":15,"name":"01-add-task-15 CLI 多 URL 部分非法全部拒绝","scenario_hash":"e2d9692cdad75a2785121623750cbf6cc84d83e8923397f57eeaf8f06635cbd8","mutation_count":4,"result":{"Total":4,"Killed":4,"Survived":0,"Errors":0},"tested_at":"2026-11-21T14:15:35.570242332Z"},{"index":16,"name":"01-add-task-16 重复任务拒绝并提示（v1.43：判重 = 同 URL（与保存目录无关），bug27；v1.42：错误窗口「该链接的任务已存在」，bug25）","scenario_hash":"dcd44eac0d631b3c67d0fcec3baf6c98eb7a0ab1b5eb4b3c87c9d1e7cc4faf93","mutation_count":4,"result":{"Total":4,"Killed":4,"Survived":0,"Errors":0},"tested_at":"2026-11-21T14:15:35.570242332Z"},{"index":17,"name":"01-add-task-16a CLI 添加同 URL 拒绝（v1.43 新增，bug27）","scenario_hash":"e436950c560a43dbfe84e82b33d74d893372130eb4803b1f65e44f576a8b735c","mutation_count":1,"result":{"Total":1,"Killed":1,"Survived":0,"Errors":0},"tested_at":"2026-11-21T14:15:35.570242332Z"},{"index":18,"name":"01-add-task-17 对话框支持粘贴长文本","scenario_hash":"ab7d1e1b27abe6577020e1a8956632227b9fd508c96a59daa6c9fdeeb55b12b0","mutation_count":1,"result":{"Total":1,"Killed":1,"Survived":0,"Errors":0},"tested_at":"2026-11-21T14:15:35.570242332Z"},{"index":19,"name":"01-add-task-18 仅添加按钮：只添加任务不下载","scenario_hash":"90bc8c2f6209f876db414f76ad761871e6e648d3aaa94c8ec5772c4f551a1821","mutation_count":3,"result":{"Total":3,"Killed":3,"Survived":0,"Errors":0},"tested_at":"2026-11-21T14:15:35.570242332Z"},{"index":20,"name":"01-add-task-20 限速字段预填 config 任务级默认值且可修改（v1.40，FR-02-29；v1.41：预填 fmt 规范化 + 裸数字 B/s + 旧写法废弃回退）","scenario_hash":"2f2be0bf0e44244568f7508e99eee75ad2687d6c9e93a2696825014b06e9791d","mutation_count":35,"result":{"Total":35,"Killed":35,"Survived":0,"Errors":0},"tested_at":"2026-11-21T14:15:35.570242332Z"},{"index":21,"name":"01-add-task-21 并发字段满容量重启录入（v1.40）","scenario_hash":"4915e2e60fc17f767599e05a99bab8c25e646bc83bdabb2511d2bd1f14f005ea","mutation_count":4,"result":{"Total":4,"Killed":4,"Survived":0,"Errors":0},"tested_at":"2026-11-21T14:15:35.570242332Z"}]}
# acceptance-mutation-manifest-end

# 场景清单（场景名 = feature 名称 + 稳定序号）：
#   01-add-task-01 对话框创建任务（v1.32 修订：标题更名、校验默认 NONE；v1.39 修订：+下载限速/上传限速两字段，74×14；v1.40 修订：「上传限速」字段退役——七字段→六字段，74×14→74×13）
#   01-add-task-02 校验算法下拉八项含 NONE（v1.32 修订：七选一改八项、NONE 首行默认、占位提示删除）
#   01-add-task-03 校验码含非十六进制字符确认报错（v1.32 修订：空提交拒绝臂入本场景）
#   01-add-task-04 校验码位数与算法不符确认报错
#   01-add-task-05 校验码必填与 NONE 臂（v1.32 重写：非 NONE 算法留空提交拒绝；NONE = 不校验；大写统一小写）
#   01-add-task-06 并发数留空或非法回退默认 8（v1.51：默认 4 → 8，FR-05-05）
#   01-add-task-07 URL 仅接受 http(s)（含无协议前缀拒绝）
#   01-add-task-08 文件名推导优先级
#   01-add-task-09 文件名无法推导回退 download-<时间戳>
#   01-add-task-10 目标文件已存在自动追加序号
#   01-add-task-11 保存目录缺省链、打开预填与归一（v1.35 重写：~ 展开 + 相对→绝对）
#   01-add-task-12 CLI 参数创建任务且 -x <算法>=<校验码> 显式指定算法
#   01-add-task-13 CLI -x 非法（缺前缀/算法无法识别/位数不符）启动报错退出
#   01-add-task-14 CLI -c 非法值启动报错退出
#   01-add-task-15 CLI 多 URL 部分非法全部拒绝
#   01-add-task-16 重复任务拒绝并提示（v1.43 修订：判重谓词改「同 URL」——与保存目录无关，bug27 轮；v1.42 修订：toast 「⚠ 任务已存在」退役 → 弹出「错误」窗口（D56）消息「该链接的任务已存在」，bug25 轮）
#   01-add-task-17 对话框支持粘贴长文本
#   01-add-task-18 仅添加按钮：只添加任务不下载（v1.30 修订：对话框无提示行，P3/FR-01-107）
#   01-add-task-19 URL 输入自动回填默认并发与 Esc 取消（v1.30 新增，对齐 ezr-demo 重构版 §6.1）
#   01-add-task-20 限速字段预填 config 任务级默认值且可修改（v1.39 新增，FR-02-29；v1.40 修订：二进制单位 + 输入即规范化显示 + HTTP 单字段）
#   01-add-task-21 并发字段满容量重启录入（v1.40 新增，bug21 修订轮）
#   01-add-task-22 Cookies 多行输入盒形态与编辑（v1.52 新增，FR-01-120/D112/D113：74×13→74×18、代理之后焦点 7、按钮 8/9/10 顺延；v1.53/D118：盒外框 6 行可视 4 行、74×19、track_len=2 量化口径）
#   01-add-task-23 Cookies 有值落库与留空臂（v1.52 新增，FR-01-120/D114/D115）
# v1.52 修订注（操作者 20261209 轮指令「添加和修改 http 下载任务窗口，增加一个 Cookies 的多行文本输入框，要有垂直滚动条，高度有三行。如果 Cookies 有值，则在下载的 http 请求的 header 中需要带上 Cookies」+ 自主决策授权；FR-01-120 + D111–D117）：①添加对话框 74×13 → **74×18**（内框 16 = 字段 7 + Cookies 盒 5 + 空 1 + 按钮 1 + 底 padding 2；字段 7 行不变、Cookies 多行输入盒插在代理之后 = 焦点 7，按钮顺延 = 立即下载 8 / 仅添加 9 / 取消 10，D111）；②Cookies 输入盒 = 圆角边框 + 标题 ` Cookies ` + 可视内容 3 行（外框 5 行，「高度有三行」取文本可视行口径）+ wrap 自动换行 + 仅垂直滚动条（内容可视行 > 3 按需出现，ScrollablePanel 同 trackers 框口径；D112）；③编辑键位 = ALT+ENTER 换行（行满 64 toast `⚠ Cookies 最多 64 行`）+ Enter 确认对话框 + ↑↓←→ 框内光标 + Home/End 框首尾 + 粘贴多行自动分行（D113）；④值语义 = 各行 trim 去空行以 "; " 连接单串落 Task.cookies；非空 → 全部 HTTP 请求携带 Cookie 头（请求面断言见 01-download-engine-17）；修改框语义见 03-modify-task v1.40（D114/D115）。ezr-demo 同构由 specifier 会话按操作者显式指令直接落地。
# v1.53 修订注（遗留清理轮 20261210，phase-01 v1.61/D118）：Cookies 盒外框 5 → 6 行（可视 3 → 4 行——track_len ≥ 2 交互门槛 ⇒ 盒高 ≥ 6）、对话框 74×18 → 74×19、垂直滚动条 track_len = 2 全交互面 + thumb 小盒固有量化口径（非缺陷）；粘贴观察步距 4 行 → 5 行（可视容量 4 行，恰满无滚动条 > 4 才出现）。随 20261209 交互修复轮追认，产品零改动面。
# v1.39 修订注（操作者 bug18 轮指令五项功能之二「任务级上传/下载速度限制」；FR-02-29，D67）：
# ①添加对话框 74×12 → 74×14（字段 6→8：URL / 保存目录 / 并发 / 下载限速 / 上传限速 /
# 校验算法 / 校验码 + 空行；下载/上传限速两字段插在并发之后、校验算法之前；焦点表扩展
# （两新字段插入并发之后，按钮序号顺延 +2，字段行 y +1、按钮行 y +2）；②限速字段 = 文本输入框：预填 config
# [common] task_max_download_speed / task_max_upload_speed 解析后的整数 B/s（0 显示 0），
# 接受整数 B/s 或十进制单位字符串（parse_speed 同族）；留空或非法确认时回退 config 默认
# （沿并发字段非法回退默认口径，01-add-task-06）；③粘贴路由覆盖两新字段（FR-01-06
# 限速字段形态同 URL/目录：控制字符剔除、长度上限 32）。
# v1.40 修订注（操作者 bug21 修订轮批准；FR-02-29 v1.10/D67② 修订，phase-02 v1.10 注记）：
# ①「上传限速」字段自 HTTP 添加对话框退役（HTTP 无上传语义；BT 对话框两限速字段保留）：
# 74×14 → 74×13（字段 8→7：URL / 保存目录 / 并发 / 下载限速 / 校验 / 校验码 / 代理 + 空行；
# 焦点表回缩 = 字段 0–6、按钮 7/8/9；按钮行 y −1）；②限速字段（HTTP/BT 四对话框同口径）：
# 单位口径十进制改二进制（1 KiB = 1024 B/s、1 MiB = 1024²、1 GiB = 1024³；config 文件键
# task_max_* 解析口径不变仍十进制）——输入接受整数 B/s 或单位字符串（k/kb/kib/kbps→KiB/s、
# m/mb/mib/mbps→MiB/s、g/gb/gib/gbps→GiB/s、b/bps→B/s，支持小数）；键入/粘贴即规范化显示
# （canonical = 数字 + 空格 + 单位，如 512k/512 kb → 512 KiB/s、1 M → 1 MiB/s；前导零剥离；
# canonical 完成态吸收单位后缀续入 b/i/s//；退格不回写）；占位退役（空态纯空白，原假「0」占位废）；
# 留空或非法确认时回退 config 默认（口径不变）；③新增并发字段满容量重启录入（场景 21）。
# v1.41 修订注（操作者 bug23 轮批准；FR-02-29 v1.11，D67②）：①限速字段预填/回显改 fmt
# 规范化显示——config 解析后按 GiB→MiB→KiB→B 整除链显示（KiB/MiB/GiB 整倍数带对应单位、
# 非 1024 整倍数显裸 N B/s、0 显 0；fmt→parse 恒等；原「预填整数 B/s」口径退役）；
# ②裸数字输入确认恒按 B/s（512 → 512 B/s，操作者验收判据，场景 20 新增行）；
# ③config 键 task_max_* 旧写法 KB/MB/GB 十进制废弃不再识别（含旧写法的值 = 非法 →
# 回退 0 → 预填 0，FR-02-28 v1.11/FR-01-71；场景 20 新增行）；留空回退 config 默认口径不变。
# v1.32 同步注（操作者 20261021 指令，对齐 ezr-demo m3 §6.1 与 demo 源码，逐条核证）：①对话框标题
# 「 添加下载任务 」→「 添加任务：HTTP(S) 」（74×11 不变）；②校验下拉 8 项 = NONE（首行，默认，
# 右列 — 占位）+ 7 算法；NONE 选中即校验码实时清空且不可输入（逐键/粘贴同拦截）；其余算法校验码
# 必填——空提交拒绝 toast `⚠ {算法} 校验码不可为空（需 N 位十六进制）` 并聚焦校验码字段；
# ③URL/校验码字段占位提示与校验行「Enter 选择算法」尾注删除（P3）。
# v1.34 同步注（操作者 20261023 指令，对齐 ezr-demo 重构版 padding 统一 README 变更记录 17，
# 逐条经 ui.rs draw_task_dialog 源码核证）：①对话框尺寸 74×11 → 74×12（底部补齐 1 行 padding——
# 内框 = 顶 1 + 字段 6 + 空 1 + 按钮 1 + 底 1，FR-01-115/FR-01-103 v1.34；字段行/按钮行 y 不变、
# 字段行 x = 内框 + 2、行宽 = 内框 − 4、热区同步）；②下拉选项行左 2 列前缀缩进（前缀 2 空格，
# 高度「项数 + 2」紧凑特例不变，FR-01-115）；③顶边框行右端 [✗] 关闭按钮（FR-01-114：原地松开 =
# 取消，几何/配色细则见 01-tui-display-27）。
# v1.35 修订注（操作者 bug13 轮指令，D62；FR-01-03 v1.38）：①场景 11 重写——保存目录字段打开时
# 预填 = 配置 download_dir（未设/空白 → 代码默认 ~/Downloads 口径，与 BT 对话框 D48 同口径），
# 确认时按归一口径处理：~ 与 ~/ 前缀展开为用户主目录（主目录不可得时保持原样）、相对路径
# （非 / 开头且非 ~ 前缀）按创建时进程工作目录转绝对路径、末尾 / 去除；任务落注册表与详情
# 「路径」显示均为归一后绝对路径；②目录不存在时自动创建口径不变。
Feature: 01-add-task 任务添加（对话框与 CLI）

  期号 01。依据 project/mission/phase-01.md FR-01-01~06 与本会话澄清决定（重复任务拒绝、
  无协议前缀拒绝、CLI -c 非法报错退出、CLI 多 URL 部分非法全部拒绝、默认并发键
  http_concurrency，v1.5 自 default_concurrency 改名，FR-01-88）。UI 交互基线沿用
  ezr-tui-demo 定稿。
  v1.15 增补：场景 18（仅添加按钮，FR-01-103/D28/D29，操作者第十二批指令）。
  v1.30 修订（操作者指令，对齐 ezr-demo 重构版）：对话框 74×11、无底部操作提示行
  （P3 原则/FR-01-107，交互说明收敛帮助窗口）；按钮激活 = Enter/空格/鼠标点击；
  URL 输入自动回填默认并发（未手动改过并发时，HTTP 4 / BT 20 预留）。

  Background:
    Given ezr 以干净环境启动（独立 HOME，无历史注册表与配置文件）
    And 本地 fixture 服务器已启动且根目录含测试文件

  Scenario: 01-add-task-01 对话框六字段创建任务（v1.39：+下载限速/上传限速 74×14；v1.40：上传限速退役 74×13）
    When 按 A 打开「添加任务：HTTP(S)」对话框（74×18 圆角边框浮层、终端内居中；v1.32 标题更名，原「添加下载任务」退役；v1.34/FR-01-115：74×11 → 74×12 底部补齐 1 行 padding；v1.39/FR-02-29：74×12 → 74×14 新增限速两字段；v1.40/FR-02-29 v1.10：74×14 → 74×13「上传限速」字段退役，字段行 x = 内框 + 2、行宽 = 内框 − 4；v1.52/FR-01-120：74×13 → 74×18 新增 Cookies 多行输入盒——代理之后焦点 7，按钮顺延 8/9/10，D111；v1.53/D118：74×18 → 74×19（Cookies 盒外框 6 行，滚动条可交互门槛））
    And 在 URL 字段输入 "<url>"
    And 在保存目录字段输入 "<dir>"
    And 在并发数字段输入 "<concurrency>"
    And 下载限速字段保持预填（config 任务级默认，v1.39；v1.40 无上传限速字段）
    And 校验算法选 "SHA-256" 并在校验码字段输入 "<checksum>"（打开时默认 NONE，校验码禁输入）
    And 按 Enter 确认
    Then 任务列表出现任务 "<filename>" 且状态为「等待中」或「下载中」
    And 详情显示类型 "<scheme>"、并发数 <concurrency>、校验 "SHA-256"
    And 目标文件按保存目录 "<dir>" 落盘

    Examples:
      | url                                          | dir            | concurrency | checksum                                                          | filename   | scheme |
      | http://fixture.local/files/big-one.bin       | /tmp/qadl      | 4           | d869db7fe62fb06d1c488a04d5e68e93a4f0c0e0e0c0a1b2c3d4e5f60718293a | big-one.bin | HTTP   |

  Scenario: 01-add-task-19 URL 输入自动回填默认并发与 Esc 取消（v1.30 新增）
    When 按 A 打开「添加任务：HTTP(S)」对话框且并发字段留空
    And 在 URL 字段逐字输入 http(s) URL
    Then 并发字段自动回填该协议默认并发 4（HTTP；BT 20 为 phase-02 预留；v1.30/FR-01-01 注记）
    When 手动将并发改为 "6" 后继续修改 URL
    Then 并发字段保持 "6" 不再被回填（仅未手动改过时自动同步）
    When 按 Esc 取消
    Then 对话框关闭且无任务创建（Esc 取消语义，v1.30）

  Scenario: 01-add-task-02 校验算法下拉八项含 NONE（v1.32 重写）
    When 按 A 打开「添加任务：HTTP(S)」对话框
    And 观察校验算法字段
    Then 默认显示 "NONE"（不校验，右列 — 占位；校验码字段清空且不可输入——逐键/粘贴同拦截，v1.32）
    When 在校验算法字段按 Enter 展开下拉列表
    Then 下拉列出 8 项：首行 NONE（右列显示 — 占位）+ MD5 / SHA-1 / SHA-224 / SHA-256 / SHA-384 / SHA-512 / Adler-32（各右列显示期望位数；选项行左 2 列前缀缩进——前缀 2 空格，v1.34/FR-01-115；高度「项数 + 2」紧凑特例不变）
    And URL 字段与校验码字段无占位提示、校验行无「Enter 选择算法」尾注（提示删除，v1.32/P3）
    When 按 ↓ 选中 "SHA-512"
    Then 选中即时生效（算法字段显示 "SHA-512"，校验码可输入）——校验下拉 ↑↓ 移动选中即改值
    When 按 ↑ 回到 "NONE"
    Then 校验码字段实时清空且此后不可输入（逐键/粘贴同拦截，v1.32）
    When 按 ↓ 选中 "SHA-512" 后按 Enter 确认选中
    Then 算法字段显示 "SHA-512" 且下拉收起

  Scenario: 01-add-task-03 校验码非法字符逐键拒绝（输入即过滤；空提交拒绝臂 v1.32 增补）
    When 按 A 打开「添加任务：HTTP(S)」对话框
    And 输入合法 URL、校验算法选 "MD5"，在校验码字段输入 "<bad_input>"（含非十六进制字符）
    Then 非十六进制字符被逐键拒绝、不进入校验码字段（纯非法输入则字段保持空）
    And 按 Enter 确认
    Then 提交被拒绝（校验码为空——非 NONE 算法必填，v1.32）：toast 逐字显示 "⚠ MD5 校验码不可为空（需 32 位十六进制）"、焦点回校验码字段、对话框未关闭

    Examples:
      | bad_input  |
      | zz         |
      | ---------- |

  Scenario: 01-add-task-04 校验码位数与算法不符确认报错
    When 按 A 打开「添加任务：HTTP(S)」对话框
    And 输入合法 URL、选择算法 "<algo>" 并输入 "<digits>" 位十六进制校验码
    And 按 Enter 确认
    Then 出现校验码位数与算法不符的 toast 报错（期望 <expected> 位）
    And 焦点回到校验码字段且对话框未关闭

    Examples:
      | algo    | digits | expected |
      | SHA-256 | 32     | 64       |
      | MD5     | 64     | 32       |

  Scenario: 01-add-task-05 校验码必填与 NONE 臂；输入含大写确认统一小写（v1.32 重写）
    When 按 A 打开「添加任务：HTTP(S)」对话框
    And 输入合法 URL、校验算法保持默认 "NONE"（校验码清空且不可输入）
    And 按 Enter 确认
    Then 任务创建成功且详情校验行显示「无校验」（NONE = 不校验，v1.32——原「MD5 留空创建」路径退役）
    When 按 A 再次打开对话框
    And 输入合法 URL、校验算法选 "MD5" 且校验码留空
    And 按 Enter 确认
    Then 提交被拒绝且 toast 显示 "⚠ MD5 校验码不可为空（需 32 位十六进制）"、焦点回校验码字段（v1.32 必填）
    When 在校验码字段输入 "D869DB7FE62FB06D1C488A04D5E68E93" 后按 Enter 确认
    Then 任务创建成功且详情校验行显示校验码前缀 "d869db7f"（确认时统一小写）

  Scenario: 01-add-task-06 并发数留空或非法回退默认 8（v1.51：默认 4 → 8，FR-05-05）
    When 按 A 打开「添加任务：HTTP(S)」对话框
    And 输入合法 URL 且并发数字段输入 "<concurrency_input>"
    And 按 Enter 确认
    Then 任务创建成功且详情显示并发数 8

    Examples:
      | concurrency_input |
      | （留空）           |
      | 0                 |
      | 129               |
      | abc               |

  Scenario: 01-add-task-07 URL 仅接受 http(s)（含无协议前缀拒绝）
    When 按 A 打开「添加任务：HTTP(S)」对话框
    And 在 URL 字段输入 "<url>"
    And 按 Enter 确认
    Then 出现 URL 非法的 toast 报错（仅支持 http/https）
    And 任务列表不新增任何任务

    Examples:
      | url                        |
      | www.fixture.local/file.bin |
      | ftp://fixture.local/file   |
      | /local/path/file.bin       |

  Scenario: 01-add-task-08 文件名推导优先级
    Given fixture 提供下载项 "<case>"：Content-Disposition "<disposition>"、探测请求跳转落点 URL 路径末段 "<final_segment>"（该次连接的当前值，不持久化，v1.28/FR-01-02）、原始 URL 路径末段 "<origin_segment>"
    When 按对话框添加该下载项并确认
    Then 目标文件名为 "<expected_filename>"

    Examples:
      | case | disposition                          | final_segment | origin_segment | expected_filename |
      | 1    | attachment; filename="report.pdf"    | data.bin      | origin.bin     | report.pdf        |
      | 2    | （无）                               | dataset.tar.gz| origin.zip     | dataset.tar.gz    |
      | 3    | （无）                               | （末段为空）  | archive.iso    | archive.iso       |

  Scenario: 01-add-task-09 文件名无法推导回退 download-<时间戳>
    Given fixture 提供下载项：Content-Disposition 缺失、探测跳转落点与原始 URL 路径末段均为空
    When 按对话框添加该下载项并确认
    Then 目标文件名匹配 download-<数字时间戳> 格式

  Scenario: 01-add-task-10 目标文件已存在自动追加序号
    Given 保存目录 <dir> 已存在文件 "<filename>"
    When 按对话框添加一个将推导出同名目标文件的下载项并确认
    Then 新任务目标文件名为 "<filename>.1" 且既有文件内容未被改动

    Examples:
      | dir       | filename   |
      | /tmp/qadl | report.pdf |

  Scenario: 01-add-task-11 保存目录缺省链、打开预填与归一（v1.35 重写：~ 展开 + 相对→绝对，FR-01-03 v1.38/D62）
    Given 配置文件 download_dir 为 "<config_dir>"
    When 按 A 打开「添加任务：HTTP(S)」对话框且未触碰保存目录字段
    Then 保存目录字段预填 "<prefilled>"（配置未设/空白 → 代码默认；FR-01-01 v1.38/D48 同口径）
    When 按对话框添加下载项且保存目录字段输入 "<input_dir>"
    And 按 Enter 确认
    Then 目标文件落在 "<resolved_dir>" 下（目录不存在时已自动创建）
    And 详情「路径」与注册表保存目录均为归一后绝对路径 "<resolved_dir>"（~ 展开用户主目录、相对路径按创建时工作目录转绝对、末尾 / 去除）

    Examples:
      | config_dir      | input_dir      | prefilled       | resolved_dir             |
      | /tmp/qadl-home  | （留空）       | /tmp/qadl-home  | /tmp/qadl-home           |
      | （配置缺失）    | （留空）       | （用户主目录下载目录）| （用户主目录下载目录） |
      | /tmp/qadl-home  | /tmp/qadl-new  | /tmp/qadl-home  | /tmp/qadl-new            |
      | （配置缺失）    | ~/qadl-docs    | （用户主目录下载目录）| （用户主目录）/qadl-docs |
      | （配置缺失）    | qadl-rel/sub   | （用户主目录下载目录）| （启动时工作目录）/qadl-rel/sub |

  Scenario: 01-add-task-12 CLI 参数创建任务且 -x <算法>=<校验码> 显式指定算法
    When 以命令行启动 "ezr <url> -d <dir> -c <concurrency> -x <x_arg>"
    Then 启动成功且任务列表出现对应任务
    And 详情显示校验算法 "<algo>"

    Examples:
      | url                                  | dir       | concurrency | x_arg                                                                  | algo     |
      | http://fixture.local/files/a.bin     | /tmp/qadl | 4           | sha256=d869db7fe62fb06d1c488a04d5e68e93a4f0c0e0e0c0a1b2c3d4e5f60718293a | SHA-256  |
      | http://fixture.local/files/b.bin     | /tmp/qadl | 2           | MD5=d869db7fe62fb06d1c488a04d5e68e93                                   | MD5      |
      | http://fixture.local/files/c.bin     | /tmp/qadl | 8           | adler32=d869db7f                                                       | Adler-32 |

  Scenario: 01-add-task-13 CLI -x 非法（缺前缀/算法无法识别/位数不符）启动报错退出
    When 以命令行启动 "ezr <url> -x <x_arg>"
    Then 进程以非零退出码退出并提示 "-x" 校验参数非法（须为 <算法>=<校验码> 形式）
    And 未创建任何任务

    Examples:
      | url                              | x_arg                                                                  |
      | http://fixture.local/files/a.bin | d869db7fe62fb06d1c488a04d5e68e93a4f0c0e0e0c0a1b2c3d4e5f60718293a       |
      | http://fixture.local/files/a.bin | sha3=d869db7f                                                          |
      | http://fixture.local/files/a.bin | md5=d869db7fe62fb06d1c488a04d5e68e93a4f0c0e0e0c0a1b2c3d4e5f60718293a   |

  Scenario: 01-add-task-14 CLI -c 非法值启动报错退出
    When 以命令行启动 "ezr <url> -c <concurrency>"
    Then 进程以非零退出码退出并提示并发数非法
    And 未创建任何任务

    Examples:
      | url                              | concurrency |
      | http://fixture.local/files/a.bin | 0           |
      | http://fixture.local/files/a.bin | 129         |
      | http://fixture.local/files/a.bin | abc         |

  Scenario: 01-add-task-15 CLI 多 URL 部分非法全部拒绝
    When 以命令行启动 "ezr <good_url> <bad_url>"
    Then 进程以非零退出码退出并提示存在非法 URL
    And 未创建任何任务（合法 URL 亦不添加）

    Examples:
      | good_url                         | bad_url                    |
      | http://fixture.local/files/a.bin | ftp://fixture.local/file   |
      | http://fixture.local/files/a.bin | not-a-url                  |

  Scenario: 01-add-task-16 重复任务拒绝并提示（v1.43：判重 = 同 URL（与保存目录无关），bug27；v1.42：错误窗口「该链接的任务已存在」，bug25）
    Given 任务列表已存在 URL "<url>" 的任务（保存目录任意——同目录或异目录均命中）
    When 按对话框再次添加相同 URL（保存目录同或异）并确认
    Then 弹出「错误」窗口（D56 几何/交互口径：66×7 圆角模态居中可拖拽，标题 ` 错误 `，红色消息行 + [ 确定 ] 按钮）且消息为 **"该链接的任务已存在"**（v1.42/bug25：原「⚠ 任务已存在」toast 承载退役；v1.43/bug27：判重谓词由「同 URL + 同保存目录」改判「同 URL」——任务按 URL 唯一，与保存目录无关）
    And 添加对话框保持打开（错误窗口 z 序在对话框之上；关闭错误窗口——确定/Esc/q/Q/[✗]——后回到添加对话框，可修正 URL/目录或取消）
    And 错误窗口关闭前任务列表数量不变且未创建新任务
    And 该场景不出现 "暂不支持该类型的链接" 文案（D53 文案仅属命令窗口分流臂③非 http(s) 且非 .torrent 路径输入，与重复任务判定互斥）

    Examples:
      | url                              | dir           |
      | http://fixture.local/files/a.bin | /tmp/qadl     |
      | http://fixture.local/files/a.bin | /tmp/qadl-alt |

  Scenario: 01-add-task-16a CLI 添加同 URL 拒绝（v1.43 新增，bug27）
    Given 任务列表已存在 URL "<url>" 的任务
    When 以命令行再次添加相同 URL（-d 目录同或异）
    Then toast 显示 "⚠ 该链接的任务已存在"（CLI 无对话框/错误窗口载体，toast 语义沿 FR-01-80 ⚠ 前缀）且不创建新任务（列表数量不变）

    Examples:
      | url                              |
      | http://fixture.local/files/a.bin |

  Scenario: 01-add-task-17 对话框支持粘贴长文本
    When 按 A 打开「添加任务：HTTP(S)」对话框
    And 以终端粘贴（bracketed paste）向 URL 字段粘贴 <length> 字符的长 URL
    Then URL 字段完整显示粘贴内容
    And 按 Enter 确认后任务创建成功

    Examples:
      | length |
      | 200    |

  Scenario: 01-add-task-18 仅添加按钮：只添加任务不下载
    When 按 A 打开「添加任务：HTTP(S)」对话框
    Then 按钮行显示 [ 立即下载 ] [ 仅添加 ] [ 取消 ]（原「确认」钮已改名「立即下载」，FR-01-103；对话框 74×12、顶边框行右端 [✗] 关闭按钮——v1.34/FR-01-114/115，原地松开 = 取消）
    And 焦点经 Tab/↑↓ 环绕可达三钮（序 6/7/8）
    And 对话框无底部操作提示行（v1.30/FR-01-107 P3：交互说明收敛帮助窗口【弹窗】组；按钮激活 = Enter/空格/鼠标点击）
    When 输入合法 URL "<url>" 后激活「仅添加」（Enter 或空格或鼠标点击）
    Then 对话框关闭且任务列表出现任务 "<filename>" 且状态为「已暂停」
    And 下载槽位未被占用（下载槽位 x/5 中 x 不含该任务）且任务不开始下载
    And toast 显示 "已添加任务" 且文案含「已暂停，按空格开始下载」（D29 钦定文案）
    And 目标文件与 .downloading 未落盘（未发起传输）
    When 选中该任务按空格继续
    Then 任务转为「等待中」或「下载中」并开始传输（FR-01-33 既有链路）
    When 按 A 重新打开对话框、输入非法 URL "<bad_url>" 后激活「仅添加」
    Then 出现 URL 非法 toast 报错且对话框未关闭且未创建任务（校验链与立即下载一致）

    Examples:
      | url                                       | filename    | bad_url                    |
      | http://fixture.local/files/paused-one.bin | paused-one.bin | ftp://fixture.local/file   |


  # v1.39 新增（操作者 bug18 轮指令，FR-02-29 + D67）：限速两字段预填 config 任务级默认值且可修改。
  # v1.40 修订（FR-02-29 v1.10）：二进制单位 + 即时规范化显示 + HTTP 单字段（上传限速退役）。
  Scenario: 01-add-task-20 限速字段预填 config 任务级默认值且可修改（v1.40，FR-02-29；v1.41：预填 fmt 规范化 + 裸数字 B/s + 旧写法废弃回退）
    Given 配置文件 [common] 表 task_max_download_speed = "<cfg_down>"、task_max_upload_speed = "<cfg_up>"
    When 按 A 打开「添加任务：HTTP(S)」对话框（74×19；v1.53/D118 几何链沿场景 01：74×13 → 74×18 → 74×19）
    Then 下载限速字段预填 "<down_prefill>"（config 解析后 fmt 规范化显示：KiB/MiB/GiB 整倍数带对应单位、非 1024 整倍数显裸 N B/s、0 显 0，v1.41）且无上传限速字段（v1.40 退役）
    And 下载限速字段无占位提示（空态纯空白，v1.40）
    And 在下载限速字段输入 "<input>"
    Then 字段即时规范化显示 "<display>"（二进制单位族；前导零剥离；退格不回写）
    And 填其余必填项后确认
    Then 任务任务级下载限速落为 "<result>"（注册表落盘；留空或非法回退 config 默认，即预填值对应解析值）

    Examples:
      | cfg_down  | cfg_up    | down_prefill | up_prefill | input  | display     | result  |
      | 2 MiB/s   | 0         | 2 MiB/s      | 0          | 留空   | 2 MiB/s     | 2097152 |
      | 2 MiB/s   | 0         | 2 MiB/s      | 0          | 500k   | 500 KiB/s   | 512000  |
      | 0         | 1 MiB/s   | 0            | 1 MiB/s    | 1 M    | 1 MiB/s     | 1048576 |
      | 0         | 512 KiB/s | 0            | 500 KiB/s  | 512    | 512         | 512     |
      | 2000000   | 0         | 2000000 B/s  | 0          | 留空   | 2000000 B/s | 2000000 |
    # v1.45 修订（FR-02-35）：原末行「config 旧写法 2 MB/s → 非法回退 0 → 预填 0」随回退臂
    # 退役剪除——旧写法 config 值现在启动失败并报错（01-throttle-proxy-04 v1.12/01-persistence-config-04 v1.21），
    # 对话框预填臂不可达（行剪除留痕，场景序号不重排）。

  # v1.40 新增（操作者 bug21 修订轮，FR-02-29 v1.10；HTTP/BT 四对话框同口径，BT 侧见 07/08）。
  Scenario: 01-add-task-21 并发字段满容量重启录入（v1.40）
    When 按 A 打开「添加任务：HTTP(S)」对话框并在并发字段输入 "<before>"（已满 2 位）
    And 光标位于字段末尾时键入数字 "<typed>"
    Then 并发字段清空并显示 "<typed>"（满容量重启录入：旧值清除、新值自首位录入）
    When 光标移至字段中间（非末尾）时键入数字且字段已满 2 位
    Then 键入被忽略、字段内容不变（中位不动不插）
    And 粘贴数字到末尾满容量字段同重启录入口径（清空后录入粘贴值，2 位封顶）

    Examples:
      | before | typed |
      | 64     | 8     |
      | 12     | 3     |


  # v1.52 新增（操作者 20261209 轮指令，FR-01-120 + D111–D113）：Cookies 多行输入盒形态与编辑。
  # 74×13 → 74×18（内框 16 = 字段 7 + Cookies 盒 5 + 空 1 + 按钮 1 + 底 padding 2），
  # 焦点 7 = Cookies、按钮 8/9/10 顺延（D111）；盒形态与键位 D112/D113。
  # v1.53/D118：74×18 → 74×19（内框 17，Cookies 盒外框 6 行 = 边框 2 + 可视 4），
  # track_len = 2 全交互面、thumb 小盒固有量化口径（track_len = 2 下 thumb 钳 1 行非缺陷）。
  Scenario: 01-add-task-22 Cookies 多行输入盒形态与编辑（v1.52 新增，FR-01-120/D112/D113）
    When 按 A 打开「添加任务：HTTP(S)」对话框
    Then 对话框 74×19（v1.52/FR-01-120：74×13 → 74×18 新增 Cookies 输入盒；v1.53/D118：74×18 → 74×19 盒外框 +1 行）且 Cookies 输入盒位于代理字段之后：外框 6 行 = 圆角边框 + 标题 ` Cookies ` + 可视内容 4 行（v1.61/D118 可视行口径），聚焦时边框高亮同弹窗聚焦口径
    And Cookies 盒初始为空且无占位提示；按钮行显示 [ 立即下载 ] [ 仅添加 ] [ 取消 ]（序 8/9/10 顺延，v1.52/D111）
    And 焦点经 Tab/BackTab 环绕可达 Cookies 盒（校验码 → 代理 → Cookies → 立即下载；键入路由 = Cookies 聚焦时字符入盒）
    When 在 Cookies 盒键入 "<line1>" 后按 ALT+ENTER 换行再键入 "<line2>"
    Then 换行生效且两行分置（可视 4 行内、无滚动条）；↑↓ 在两行间移动光标、←←→→ 行内移动、Home 跳框首、End 跳框尾（D113）
    When 向 Cookies 盒以 bracketed paste 粘贴 4 行文本 "<pasted>"
    Then 粘贴自动分行（4 行落盒）且内容可视行 = 4 = 可视容量 → 无滚动条（按需门槛 = 可视行 > 4，D118）
    When 继续换行至 5 行
    Then 垂直滚动条出现且可交互（track_len = 2：拖拽/轨道/箭头全命中、thumb 长度按 max(1, track_len × 可视/内容) 钳 1 行 = 小盒固有量化非缺陷，D118；wrap 自动换行、无水平滚动条）；滚轮/拖拽可滚动查看被遮行
    When 继续换行至 64 行后再按 ALT+ENTER
    Then 换行被拒绝且 toast 显示 "⚠ Cookies 最多 64 行"（行上限，D113；单行超 300 字符静默截断沿文本字段上限口径）

    Examples:
      | line1 | line2 | pasted             |
      | k1=v1 | k2=v2 | a=1\nb=2\nc=3\nd=4 |

  Scenario: 01-add-task-23 Cookies 有值落库与留空臂（v1.52 新增，FR-01-120/D114/D115）
    When 按 A 打开「添加任务：HTTP(S)」对话框并输入合法 URL "<url>"
    And 在 Cookies 盒第一行输入 "<cookie_a>"、按 ALT+ENTER 换行后在第二行输入 "<cookie_b>"
    And 按 Enter 确认（Enter 在 Cookies 盒 = 确认对话框，D113）
    Then 任务创建成功且注册表该任务 cookies = "<joined>"（各行 trim、去空行、以 "; " 连接单串，D114）
    And 立即 Q 退出后重启，重开该任务修改框 Cookies 盒回显 "<joined>"（注册表持久化，D115）
    When 按 A 再开对话框、输入合法 URL "<url2>" 且 Cookies 盒保持空后确认
    Then 任务创建成功且注册表该任务 cookies 为空串（空 Cookies 任务下载请求不携带 Cookie 头——请求面断言见 01-download-engine-17，D114 空值臂）

    Examples:
      | url                                 | cookie_a  | cookie_b | joined       | url2                                |
      | http://fixture.local/files/ck-a.bin | k1=v1     | k2=v2    | k1=v1; k2=v2 | http://fixture.local/files/ck-b.bin |
