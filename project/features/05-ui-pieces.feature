# mutation-stamp: sha256=6ac64916d6db91a031abe4f6d2c324917010f7f3c9cf20f3cccfa36f9d249cac
# acceptance-mutation-manifest-begin
# {"version":1,"tested_at":"2026-11-25T03:26:02.646286341Z","feature_name":"05-ui-pieces P 键 pieces 分块弹窗（FR-01-106，对齐 ezr-demo 重构版 §6.5）","feature_path":"/home/z/swarm-ezr2/project/features/05-ui-pieces.feature","background_hash":"66c2c0e287504399af9d1b02879b2e1cdb5626174588d6f0d19bb250590bd6b0","implementation_hash":"unknown","scenarios":[{"index":0,"name":"05-ui-pieces-01 P 键打开分块弹窗与窗口形态","scenario_hash":"8f51323166973f58dfcf4fab6b9ba225be75cc7e35ca66ca891b53219419a585","mutation_count":8,"result":{"Total":8,"Killed":8,"Survived":0,"Errors":0},"tested_at":"2026-11-21T14:15:58.577153402Z"},{"index":1,"name":"05-ui-pieces-02 四态色块与元信息行口径（非下载中）","scenario_hash":"b37ffd954696b7729092f9bda3454a48ac7b27d7ac172e31244350e291aaf2ad","mutation_count":10,"result":{"Total":10,"Killed":10,"Survived":0,"Errors":0},"tested_at":"2026-11-21T14:15:58.577153402Z"},{"index":2,"name":"05-ui-pieces-03 下载中任务的 🟦 在传块与 🟦 优先","scenario_hash":"f60d772420db11cf6867ce065ab6ac17f91b75a7e638e32e30c1b35eb92a12da","mutation_count":4,"result":{"Total":4,"Killed":4,"Survived":0,"Errors":0},"tested_at":"2026-11-21T14:15:58.577153402Z"},{"index":3,"name":"05-ui-pieces-04 打开定位下载前沿与滚动","scenario_hash":"ad9b4d1dc0a48950be8844011615826ee4209353f6d7393d71d34fa6844d1e2f","mutation_count":5,"result":{"Total":5,"Killed":5,"Survived":0,"Errors":0},"tested_at":"2026-11-21T14:15:58.577153402Z"},{"index":4,"name":"05-ui-pieces-05 弹窗模态与关闭","scenario_hash":"0e4b2da37c303c1d4505846d0796ae77089a33abaa13cd2d4b28e0eaf217ca87","mutation_count":2,"result":{"Total":2,"Killed":2,"Survived":0,"Errors":0},"tested_at":"2026-11-21T14:15:58.577153402Z"},{"index":5,"name":"05-ui-pieces-06 功能门槛拒绝臂","scenario_hash":"8ecda589b7e1b0c8095d1dc508c79eeca03edc8d61137393f36a16d93bcfc9ce","mutation_count":3,"result":{"Total":3,"Killed":3,"Survived":0,"Errors":0},"tested_at":"2026-11-21T14:15:58.577153402Z"},{"index":6,"name":"05-ui-pieces-07 鼠标滚轮/拖拽/点击外部","scenario_hash":"0fe9c2d7285677f1da85afc4cca95ad2685ec1633efcfc969567a98a79c799bd","mutation_count":4,"result":{"Total":4,"Killed":4,"Survived":0,"Errors":0},"tested_at":"2026-11-21T14:15:58.577153402Z"}]}
# acceptance-mutation-manifest-end

# 场景清单（场景名 = feature 名称 + 稳定序号）：
#   05-ui-pieces-01 P 键打开分块弹窗与窗口形态（v1.30 修订：64×21→64×19、提示行→图例行）
#   05-ui-pieces-02 四态色块与元信息行口径（非下载中）（v1.30 修订：图例行恒显）
#   05-ui-pieces-03 下载中任务的 🟦 在传块与 🟦 优先（v1.66 修订：分块口径；v1.68 增补 🟦 计数约束）
#   05-ui-pieces-04 打开定位下载前沿与滚动（v1.30 修订：滚动条字形 ▲│█▼、滑块恒绿；v1.32 修订：通用滚动条组件 ↑│║│↓ + 箭头连发/轨道翻页/滑块拖拽）
#   05-ui-pieces-05 弹窗模态与关闭（v1.30 修订：回归键 Ctrl+↑↓/Ctrl+B 改 ↑↓/B）
#   05-ui-pieces-06 功能门槛拒绝臂（v1.31 修订：未探测臂前置条件细化——!probed && total==0 大小未知态，D35 收窄）
#   05-ui-pieces-07 鼠标滚轮/拖拽/点击外部（v1.31 修订：浮层渲染口径零清屏注记）
#   （08 已随 v1.30 页脚收敛（P3/FR-01-107）退役：页脚 P 分块 提示项不复存在，序号留空不重排）
# v1.32 同步注（操作者 20261021 指令，对齐 ezr-demo m3）：①场景 04 滚动条改通用滚动条组件
# （↑ 箭头/│ 单线轨道/║ 双线滑块/↓ 箭头；箭头点击·按住连发、轨道翻页、滑块拖拽滚网格——
# m3 修复旧「拖滚动条误移窗口」，FR-01-109 v1.32）；②场景 07 点击弹窗外部改无任何操作
# （模态统一口径，原「点击外部关闭」退役）+ 滚动条上拖拽 = 滚内容不移窗口。
# v1.34 同步注（操作者 20261023 指令，对齐 ezr-demo 重构版 padding 统一 README 变更记录 17，
# 逐条经 ui.rs draw_pieces 源码核证）：①窗口 64×19 → 64×21（顶/底 padding 各 1 行、名称/元信息/
# 图例行与网格左右各 2 列——S2；每行 31 → 29 块、一屏 434 → 406 块（网格 14 行），FR-01-106/115）；
# ②关闭通道新增右上角 [✗]（FR-01-114：P/Esc/q/Q/[✗]）。
# v1.35 同步注（操作者指令「six-pack/specifier, ezr-demo 调整了分块窗口布局，请根据 ezr-demo
# 文档和代码同步到 ezr 项目」，对齐 ezr-demo README 变更记录 21+22（提交 817bdb5），逐条经
# ui.rs draw_pieces 源码核证，文档与源码一致无差异登记）：①窗口 64×21 → 68×20（两步演进：
# 64×21→67×23 呼吸行 + 加宽 3 列、67×23→68×20 高度收缩 3 行 + 网格右边扩 1 列；内框
# 62×19→66×18，FR-01-106 v1.35）；②布局六段→八段：分块网格与上方元信息行、下方图例行之间
# 各空 1 行（呼吸行）；网格 14→11 行、每行 29→31 块（视口 62 列整除无余列）、一屏 406→341 块；
# 其余（四态色块/前沿定位/滚动条/模态/关闭/鼠标）不变。
Feature: 05-ui-pieces P 键 pieces 分块弹窗（FR-01-106，对齐 ezr-demo 重构版 §6.5）
  v1.68 修订注（pieces 在传窗口 bug 修复轮 20261202，phase-05 v1.6/D106/D107）：
  操作者 bug 报告「正在下载的 block 和并发数不符」核查落地——①场景 03 增补 🟦 计数
  约束断言：🟦 判定的「在传」= 已认领在写（D106，claim 写前认领非整段预占），🟦 块数 =
  持有在传认领的活动连接数（≤ 并发），未领段/已收口段/连接中不亮 🟦，demo 在传窗口 =
  前沿所在显示块内、cursor 逐帧推进；②场景 01 元信息行 x/y 同源口径钉死（D107：逐块
  字节覆盖判定，含末块零头收口，完成态 x = y）。窗口形态/图例/交互/门槛/暂停/重启臂
  零变化。
  v1.67 修订注（min_split_kib 默认值改判轮 20261202，phase-05 v1.5/D97② v1.5/D105）：
  min_split_kib 默认 12 → 1024（= 1 MiB，操作者钦定）——分块显示单位 = min_split（v1.4
  双职责沿袭）随默认改判：元信息行块大小示例 = fmt(min_split) = 1.00 MiB（二进制 MiB 段
  两位小数，D105②），场景 01 bsize 示例列同步；分块四态/纯派生/暂停/重启臂（D102/D103）
  零变化。
  v1.66 修订注（pieces 分块显示轮 20261202，phase-05 v1.4 + phase-01 v1.58，D101–D104）：
  HTTP 网格显示单位从动态段改固定分块 = min_split（KiB，B 类快照）；四态 = 字节覆盖映射
  （🟩 整块落盘 / 🟦 块内在传字节且下载中（优先） / 🟨 有落盘字节无在传 / ⬜ 无字节无在传）；
  元信息行块大小 = fmt(min_split)（如 12 KiB）、计数 {x}/{y} 块；暂停 🟦→🟨/⬜、重启续传按
  sidecar 段游标恢复；切分边界 = min_split 倍数（D101）使块边界 = 段边界（无碎边）；网格纯
  派生不触发连接（D102）。窗口形态/图例/交互/门槛不变（场景 03 重写为分块口径 + 重启臂）。
  （v1.66 修订注原文中的块大小示例「如 12 KiB」随 v1.67 默认改判退役，现行示例 = 1.00 MiB。）
  v1.65 修订注（MDM 完全移植轮 20261128，phase-05 v1.3/D99⑤）：pieces 网格数据源改
  planner 动态段（SegmentView：🟩 已落盘 [start,cursor) / 🟦 在写 [cursor,reserved) / ⬜
  未认领）——「块」语义随 block_size_http 键退役（D92/D97①），v1.63 的 refine_http_grid
  网格细化口径退役；窗口形态/四色图例/交互/门槛语义不变（场景 03 行内措辞块→段同步）。

  期号 01。依据 project/mission/phase-01.md v1.29（FR-01-106、D35，操作者指令两批需求之一）；
  v1.30 修订（操作者指令，对齐 ezr-demo 重构版）：窗口 64×21→64×19（底部快捷键提示行改四色
  图例行）、滚动条滑块恒聚焦绿、模态优先级按 FR-01-107（帮助窗口 > pieces > 对话框 > 主界面）；
  v1.35 修订（操作者指令，对齐 ezr-demo README 变更记录 21+22）：窗口 64×21→68×20（呼吸行 +
  加宽 + 高度收缩，FR-01-106 v1.35）。
  v1.49 锚点对齐（specifier 遗留项处理轮 20261112，超出 QA 待批清单的同类漂移，登记供否决——
  操作者 20261112 裁决保留，结案）：
  场景 06 未探测臂括号内「列表大小显示『未知』」为 v1.28 期观察描述，随 v1.49（FR-02-38 v1.19）
  尺寸未知不显示口径改「列表行不显示尺寸」——D35 门槛谓词（probed = false 且 total = 0）与
  toast 文案零变更，仅描述性括号对齐。
  权威参照：ezr-demo/docs/ezr-demo UI界面及交互设计规范.md §6.5 与 ezr-demo 源码
  （open_pieces / draw_pieces / on_mouse pieces 分支；v1.29 权威参照 = docs/UI交互需求文档-定稿.md）。
  功能门槛：仅支持分块下载的任务才有此功能——BT 任务恒支持（phase-02 预留，01 期不触发）；
  HTTP(S) 任务需服务器支持断点续传，不支持续传（单流整段下载）按 P toast 拒绝且弹窗不打开。
  端到端口径：全部断言作用于伪终端用户可见画面，不进入项目内部 API。

  Background:
    Given ezr 以干净环境启动（独立 HOME，无历史注册表与配置文件）
    And 本地 fixture 服务器已启动且根目录含测试文件
    And 终端尺寸为 120×34

  Scenario: 05-ui-pieces-01 P 键打开分块弹窗与窗口形态
    Given 下载中的任务 "<file>"（并发 <conns>，fixture 慢速门控维持观察窗）被选中
    When 按 P
    Then 弹窗打开且为固定 <w>×<h> 圆角边框浮层、在终端内居中（v1.35：68×20——呼吸行 + 加宽 + 高度收缩，FR-01-106 v1.35；v1.34 的 64×21 口径由本修订取代）
    And 弹窗标题为「分块状态」且加粗青色
    And 弹窗内容自上而下八段：顶 padding 行 / 任务名行（超宽截尾白色加粗）/ 元信息行 / 网格上方空行（呼吸行）/ 分块网格 / 网格下方空行（呼吸行）/ 四色图例行 / 底 padding 行（v1.35：网格上下各空 1 行——分块图与文本行视觉分离；v1.34/FR-01-115 S2：名称/元信息/图例行与网格左右各 2 列维持；v1.30 图例行替代原快捷键提示行口径维持）
    And 元信息行 = " <protocol> · 块大小 <bsize> · {x}/{y} 块 · 并发 <conns> "（块大小 = fmt(min_split) 二进制标签，v1.67 现行示例 1.00 MiB（v1.66 时的 12 KiB 随默认改判退役，D105②）——HTTP 与 BT 同构呈现（D104）；{x}/{y} = 已完成分块数/总块数 ⌈total/分块⌉，与网格同源（v1.68/D107 口径钉死：x = 逐块字节覆盖判定的 🟩 计数同源，含末块零头收口——完成态 x = y）；详情面板「分块」行 = 字节对 · 动态分段（D83），不同面不同口径）
    And 网格分块 = min_split（B 类快照烘焙值，D104）：分块边界与调度段边界重合（D101 切分对齐——显示网格无碎边），网格为段快照纯派生视图（D102）
    And 图例行为 "🟩 已下载   🟦 正在下载   🟨 部分下载   ⬜ 未下载"（色块字符与网格同源，v1.30）
    And 弹窗下方主界面仍完整渲染（浮层覆盖、打开/关闭/拖拽帧由增量 diff 直接绘制不清屏、无宽字符残影无整屏闪烁——v1.31/FR-01-106⑧ 浮层翻转零清屏）
    When 按 Esc 关闭后将终端尺寸调整为 <small_cols>×<small_rows> 再按 P
    Then 弹窗尺寸钳制到终端内且网格行数随内框收缩、八段内容完整不溢出

    Examples:
      | file          | conns | w  | h  | protocol | bsize | small_cols | small_rows |
      | piece-dl8.bin | 4     | 68 | 20 | HTTP     | 1.00 MiB | 56         | 16         |

  Scenario: 05-ui-pieces-02 四态色块与元信息行口径（非下载中）
    Given 状态为 "<state>" 的任务 "<file>"（并发 <conns>）被选中且整块已落盘 <done> 块、另有 <partial> 个部分块与 0 个在传块
    When 按 P 观察分块网格
    Then 网格每块为一个宽 2 列的色块字符且同状态连续块合并为单段
    And 🟩 = 整块均已落盘（块字节序排列；含校验中/后期处理/已完成态的全量落盘块）
    And 网格内不出现 🟦（任务非「下载中」，D103 状态门）
    And 有落盘字节未满且无在传的块显示 🟨（暂停/等待态下沉冻结）
    And 无落盘字节且无在传的块显示 ⬜
    And 底部图例行恒显示四色说明（🟩🟦🟨⬜，v1.30：图例行随窗口形态恒在，与状态无关）

    Examples:
      | state  | file            | conns | done | partial |
      | 已暂停 | piece-pause.bin | 4     | 5    | 2       |
      | 已完成 | piece-done.bin  | 4     | 12   | 0       |

  Scenario: 05-ui-pieces-03 下载中任务的 🟦 在传块与 🟦 优先（v1.66/D103：网格 = min_split 固定分块；v1.68/D106：🟦 计数约束）
    Given 下载中的任务 "<file>"（并发 <conns>，整块已落盘 <done> 块、<active> 块在传、另有部分块）被选中
    When 按 P 观察分块网格
    Then 在传块（块内含认领在传字节）显示 🟦 且块内字节多少不影响（有在传字节即算）
    And 整块已落盘块显示 🟩、有落盘字节无在传块显示 🟨、无字节无在传块显示 ⬜
    And 同一块既有落盘前缀又在传时只显示 🟦（🟦 优先于 🟨）
    And 🟦 块数 = 持有在传认领的活动连接数且 ≤ 并发 <conns>（v1.68/D106 在传窗口：「在传」= 已认领在写——claim 写前认领非整段预占，每活动连接至多点亮其写前沿所在显示块；未领段（认领未发生）、已收口段（cursor = 段尾）与连接中（Connecting）无在传不亮 🟦；示例行 active = conns = <active> 逐连接点亮，demo 认领窗口 = 前沿块内、cursor 逐帧推进）
    And 网格为纯读侧派生（D102）：观察期间 fixture 连接数与请求计数不变（打开/刷新窗口不触发任何新连接或 Range 请求）
    When 按空格暂停该任务后再按 P 观察网格
    Then 网格内不再出现 🟦（原在传块按落盘字节转 🟨、无字节转 ⬜，🟩 不动）
    When 停止 ezr 进程（kill -9）后重启、选中该任务并等待续传恢复（Probed 后）再按 P 观察网格
    Then 网格按 sidecar 段游标恢复显示（D103）：🟩/🟨/⬜ 与重启前各块状态一致（已落盘字节不减），获槽续传后新认领块再现 🟦

    Examples:
      | file          | conns | done | active |
      | piece-act.bin | 4     | 3    | 4      |

  Scenario: 05-ui-pieces-04 打开定位下载前沿与滚动
    Given 下载中的任务 "<file>"（约 <pct>% 进度、总块数超过一屏）被选中
    When 按 P
    Then 打开首帧定位到下载前沿：第一块未完成块所在行滚动至网格垂直居中（上方 🟩、前沿行含 🟦/🟨、下方 ⬜）
    And 每块占 2 列且网格左 2 列起（S2/FR-01-115）：每行 31 块、一屏最多 341 块（网格 11 行，v1.35/FR-01-106——视口 62 列整除无余列；v1.34 的 29 块/行·406 块·网格 14 行随 68×20 改版退役）
    And 块数超一屏时弹窗右缘（右边框列）出现通用滚动条：↑ 顶部箭头（暗灰、紧贴角）/ │ 单线轨道（与边框同字形）/ ║ 双线滑块（恒聚焦绿加粗，在单线轨道上滑动）/ ↓ 底部箭头（暗灰），滑块位置与滚动偏移一致（v1.32/FR-01-109，原 ▲│█▼ 退役）
    When 连续观察 <secs> 秒下载推进
    Then 网格滚动位置不变（打开后不自动跟随下载前沿）
    When 按 ↓ ×<rows> 再按 PgDn 再按 End
    Then 网格逐行下滚后按页下滚（每页 <page> 行）再跳至末页且滚动上限按实际总行数钳制
    When 按 Home
    Then 网格回到首行
    When 按 PgUp
    Then 网格按页上滚（每页 <page> 行）
    When 鼠标左键按住 ↓ 箭头不放
    Then 立即步进 1 行后按住连发（0.4s 起振、0.12s 周期，松开即停）且按压高亮前景换滑块同款绿加粗、松开后 400ms 余辉（v1.32/FR-01-109）
    When 鼠标左键单击轨道下半段
    Then 网格朝点击方向整页滚动（可按住连发，v1.32）
    When 鼠标左键按住滑块拖拽到轨道中部后松开
    Then 网格视口按比例跟随滑块移动（拖拽滚网格，不移窗口——m3 修复，v1.32）

    Examples:
      | file          | pct | secs | rows | page |
      | piece-big.bin | 50  | 6    | 3    | 8    |

  Scenario: 05-ui-pieces-05 弹窗模态与关闭
    Given 下载中的任务 "<file>"（并发 <conns>）被选中
    When 按 P 打开弹窗
    And 依次按 Space、R、A、D、M、C、Tab、G、U、J（P/Esc/Q 与弹窗滚动键除外）
    Then 全部按键被弹窗消费为主界面无动作：任务不暂停/不重试/不增删、无对话框打开、页签不切换、右栏不收起、任务列表选择不动
    When 按 q
    Then 弹窗关闭且应用未退出（主界面恢复完整渲染；q/Q 先关窗不退出，v1.30 语义不变）
    When 再按 P 重新打开后点击顶边框行右端 [✗]
    Then 弹窗关闭且应用未退出（v1.34/FR-01-114：[✗] 关闭通道——按下 ✗ 高亮、原地松开关闭、拖出取消，细则见 01-tui-display-27）
    When 再按 P 重新打开后按 Q
    Then 弹窗关闭且应用未退出
    When 再按 P 重新打开后按 Esc
    Then 弹窗关闭且应用未退出
    When 再按 P 打开弹窗后按 Ctrl+C
    Then 应用退出且终端恢复正常（哨兵复原）
    When 重启 ezr、选中下载中任务、按 Tab 聚焦并发面板后按 ↓，再选中下载中任务按 B
    Then ↑↓ 明细选择与 B 断开在弹窗未打开时行为不变（v1.30 修订：原 Ctrl+↑↓/Ctrl+B 回归口径随 FR-01-97 v1.30 改键）

    Examples:
      | file          | conns |
      | piece-dl8.bin | 4     |

  Scenario: 05-ui-pieces-06 功能门槛拒绝臂
    When 无任何任务时按 P
    Then toast 显示 "未选中任务，无法查看分块" 且弹窗不打开
    When 等待中未探测的任务 "<ufile>"（列表行不显示尺寸——尺寸未知不显示（v1.49 锚点对齐），probed = false 且 total = 0 大小未知态，D35/v1.31 收窄口径）被选中后按 P
    Then toast 显示 "任务尚未探测，暂无分块信息" 且弹窗不打开
    And 恢复重探窗口（有断点任务获槽后 Probed 事件未至，total 已知）按 P 不落入本臂——落入正常三臂可开窗（v1.31 未探测臂收窄：!probed && total == 0，FR-01-106①；窗口过窄由产品单测承载，端到端不驱动）
    When 不支持断点续传的任务 "<nfile>"（服务器无 Range 支持，详情类型行「不支持断点续传」）被选中后按 P
    Then toast 显示 "该任务不支持分块下载（服务器不支持断点续传），无 pieces 信息" 且弹窗不打开
    When 探测完成的空内容任务 "<efile>"（total = 0）被选中后按 P
    Then toast 显示 "任务内容为空，无分块信息" 且弹窗不打开
    And 以上各拒绝臂按 P 后主界面均无弹窗浮层出现

    Examples:
      | ufile            | nfile             | efile           |
      | piece-unprob.bin | piece-norange.bin | piece-empty.bin |

  Scenario: 05-ui-pieces-07 鼠标滚轮/拖拽/点击外部
    Given 下载中的任务 "<file>"（总块数超过一屏）被选中
    When 按 P 打开弹窗后指针悬停在弹窗内滚动滚轮向下 <notches> 次
    Then 分块网格向下滚动 <notches>×2 行且任务列表不滚动
    When 左键按住弹窗内空白处（滚动条以外）拖动 <dx>,<dy> 后松开
    Then 弹窗随指针移动且新位置始终钳制在终端内
    And 按住滚动条滑块拖拽 = 滚动网格而非移动窗口（滚动条命中优先于窗口拖拽，v1.32/FR-01-109 m3 修复）
    When 按 P 关闭后再按 P 重新打开
    Then 弹窗重新在终端内居中（上次拖拽位置不保留——pieces 关闭即清位置，与帮助窗口跨次记忆不同，v1.30）
    And 弹窗开关/拖拽/位置变化帧由增量 diff 直接绘制且不清屏、无整屏闪烁（v1.31/FR-01-106⑧：浮层翻转零清屏，边界半格宽字符由 clip_wide_at_edges 缓冲区级清扫）
    When 左键点击弹窗外部（任务列表区域）
    Then 无任何操作（v1.32 修订：模态统一口径——不关闭、不穿透任务列表；关闭通道 = P/Esc/q/Q，原「点击外部关闭」退役）

    Examples:
      | file          | notches | dx | dy |
      | piece-big.bin | 3       | 10 | 4  |
