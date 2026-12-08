# mutation-stamp: sha256=ad5f56c1235f09fa2bb393a0026de019fcf36ac66a651185c19c0fdf12b42d16
# acceptance-mutation-manifest-begin
# {"version":1,"tested_at":"2026-11-25T03:26:02.952537175Z","feature_name":"08-modify-bt 修改任务：BT 对话框","feature_path":"/home/z/swarm-ezr2/project/features/08-modify-bt.feature","background_hash":"dc5339d0d9148b9bfeb76d8a6d672be1875ea572b8a116fb26944e80ea0f8cdc","implementation_hash":"unknown","scenarios":[{"index":0,"name":"08-modify-bt-01 M 键分流与布局","scenario_hash":"9f2938a3769f71348293f0200d48ff2d1b5092887f3e2f474d9a6e8a7285e32a","mutation_count":1,"result":{"Total":1,"Killed":1,"Survived":0,"Errors":0},"tested_at":"2026-11-21T14:16:02.465781014Z"},{"index":1,"name":"08-modify-bt-02 预填","scenario_hash":"00348055eb12fb5d2783fe97e4df55af6bd6832957c850db6f15acbb68843d36","mutation_count":1,"result":{"Total":1,"Killed":1,"Survived":0,"Errors":0},"tested_at":"2026-11-21T14:16:02.465781014Z"},{"index":2,"name":"08-modify-bt-03 修改文件勾选确认（v1.10：取消勾选删除 + 勾回从头补下）","scenario_hash":"a743c3f674f4584e54ce4148237051c7c1dc2db494e660ccfee02cc07eb8e14b","mutation_count":3,"result":{"Total":3,"Killed":3,"Survived":0,"Errors":0},"tested_at":"2026-11-21T14:16:02.465781014Z"},{"index":4,"name":"08-modify-bt-05 并发/代理热调立即生效（v1.3 修订：引擎不重启）","scenario_hash":"9dfc3e36c1e2e7632d5ff0804d95a1f711fc8cd93b28407ddd51548d268ad460","mutation_count":2,"result":{"Total":2,"Killed":2,"Survived":0,"Errors":0},"tested_at":"2026-11-21T14:16:02.465781014Z"},{"index":7,"name":"08-modify-bt-08 修改限速两字段立即生效（v1.6，FR-02-29/FR-02-26；v1.7：清空回填 + fmt 回显）","scenario_hash":"b7cf950c7f8976f1a64395c60662eebae08459e9801dcf783179dd424d9a745e","mutation_count":2,"result":{"Total":2,"Killed":2,"Survived":0,"Errors":0},"tested_at":"2026-11-21T14:16:02.465781014Z"},{"index":8,"name":"08-modify-bt-09 trackers scheme 校验确认（白名单外拒绝 / ws(s) 同权放行）（v1.9.1，FR-02-31；v1.8 反转，FR-02-31 v1.15）","scenario_hash":"15e696a5aaa6af6729941d52795f46088c534b4385fef2dd6433aee4fb7db04f","mutation_count":6,"result":{"Total":6,"Killed":6,"Survived":0,"Errors":0},"tested_at":"2026-11-21T14:16:02.465781014Z"},{"index":9,"name":"08-modify-bt-10 做种中任务勾选新文件回「下载中」（v1.10 新增，FR-02-03 v1.16/D73）","scenario_hash":"c8bff2cab27ba07e2eda2574bf70b2e30910417c1ce684473393bce73c96d531","mutation_count":1,"result":{"Total":1,"Killed":1,"Survived":0,"Errors":0},"tested_at":"2026-11-21T14:16:02.465781014Z"},{"index":10,"name":"08-modify-bt-11 做种中任务取消勾选已完成文件（v1.10 新增，FR-02-19 v1.16/D73）","scenario_hash":"7e792aed23e2856b48aa14625c7b57e43bdad35f8360a1f89293b993f5e9c773","mutation_count":1,"result":{"Total":1,"Killed":1,"Survived":0,"Errors":0},"tested_at":"2026-11-21T14:16:02.465781014Z"},{"index":11,"name":"08-modify-bt-12 已暂停任务文件勾选同口径（v1.10 新增，D73⑥）","scenario_hash":"7abbef0707304bc137c6a0b2eb021678e4e69905e3956a245baf3a3a30afceea","mutation_count":1,"result":{"Total":1,"Killed":1,"Survived":0,"Errors":0},"tested_at":"2026-11-21T14:16:02.465781014Z"}]}
# acceptance-mutation-manifest-end

# 场景清单（场景名 = feature 名称 + 稳定序号）：
#   08-modify-bt-01 M 键分流与布局（BT 任务 → 修改任务：BT 78×27；HTTP 任务 → 原修改框；已完成拒绝；v1.5：+限速两字段；v1.51：+按顺序下载复选项）
#   08-modify-bt-02 预填（任务名静态行 / 文件勾选预填 / 并发 / 限速两字段 / 代理 / 按顺序下载预填 / trackers 预填；v1.51）
#   08-modify-bt-03 修改文件勾选确认（total 重算 / 已下载钳制 / 立即生效 toast；v1.10 反转：取消勾选 = 落盘数据删除、勾回从头补下）
#   08-modify-bt-04 确认校验（0 选中保留 toast）
#   08-modify-bt-05 并发/代理热调立即生效（v1.3 修订：引擎不重启；下调即时收缩同 FR-01-87 v1.16/D30）
#   08-modify-bt-06 修改 trackers 确认后立即生效（v1.2：热更新 tracker 池，无需停止再启动）
#   08-modify-bt-07 任意参数组合修改确认后立即生效且任务不中断（v1.3：FR-02-26 总规则）
#   08-modify-bt-08 修改限速两字段立即生效（v1.5 新增，FR-02-29/FR-02-26；v1.6 修订：二进制单位 + 非法 toast 统一新文案；v1.7 修订：清空回填 config 默认 + fmt 回显）
#   08-modify-bt-09 trackers scheme 校验确认（v1.9.1：拒绝不落库；v1.8 反转：ws(s) 同权放行 + 白名单外 ftp 等拒绝，FR-02-31 v1.15）
#   08-modify-bt-10 做种中任务勾选新文件回「下载中」（v1.10 新增：状态即时回退 / 上传暂停 / 完成度重算 / 回做种 seed_left 重置，FR-02-03 v1.16/D73；v1.52：剩余做种展示退役缺席判据 + seed_left 重置机制面改判，FR-02-38 v1.21/FR-02-40②④）
#   08-modify-bt-11 做种中任务取消勾选已完成文件（v1.10 新增：落盘删除 + 保持做种中，FR-02-19 v1.16/D73）
#   08-modify-bt-12 已暂停任务文件勾选同口径（v1.10 新增：确认时立即删除 / 不唤醒任务 / 恢复后补下，D73⑥）
#   08-modify-bt-13 按顺序下载修改立即生效（v1.51 新增，FR-02-39/D76：勾选确认策略切换不中断 / 取消恢复 rarest-first / 随任务持久化）
#   08-modify-bt-14 修改对话框文件树「下载进度」列（v1.53 新增，FR-02-03 v1.17/D109：列形态/磁盘态/添加框不渲染；v1.54 改判 D109③⑤：文件行 = done piece ∩ 文件字节范围几何交集（真实 piece 分布）/目录行 = 选中集聚合（未选剔出分子分母，分母 0 → 100% 空臂））
# 期号 02（phase-02）。需求依据 project/mission/phase-02.md FR-02-03/04/26。
# v1.4 修订（操作者 bug17 轮指令，FR-02-27 连接生命周期礼仪 + D66）：场景 05 补充收缩连接的
# 关闭礼仪判据 = 优雅关闭（对端 EOF 无 RST）+ 自关重拨冷却（不记对端失败、冷却内不重拨），
# 细则归口 features/09-bt-engine.feature 场景 15（FR-02-27），本文件只作路径级引用。
# v1.5 修订（操作者 bug18 轮指令五项功能之二「任务级上传/下载速度限制」；FR-02-29，D67）：
# ①修改任务：BT 对话框 78×24 → 78×26（布局 = 顶 padding / 任务名 / 文件列表框 / 并发 /
# 下载限速 / 上传限速 / 代理 / trackers / 按钮行 / 底 padding；两限速字段插在并发之后、
# 代理之前；焦点表 0–5 → 0–7）；②限速字段预填任务当前值（存量任务缺失 = 0）；输入接受
# 整数 B/s 或十进制单位字符串；留空 = 保持当前值；非法 = 不生效并聚焦提示；确认后立即生效
# （限速热调随 Reconfigure 载体，引擎不重启——08-modify-bt-08）。
# v1.6 修订注（操作者 bug21 修订轮批准；FR-02-29 v1.10/D67② 修订，细则同 01-add-task v1.40 注记）：
# ①BT 修改框两限速字段保留（预填/留空/非法口径不变），单位口径十进制改二进制 + 键入/粘贴即
# 规范化显示 + 占位退役；②非法 toast 统一 `⚠ 限速值非法（整数 B/s 或单位字符串，如 512 KiB/s）`
# （下载/上传两字段同文案；原上传字段十进制文案退役）；③并发字段满容量重启录入口径同
# 01-add-task-21。
# v1.7 修订注（操作者 bug23 轮批准；FR-02-29 v1.11，D67②）：①修改框限速字段**清空（留空）后
# 确认 = 回填 config 任务级默认**（task_max_download_speed / task_max_upload_speed 各自回填；
# 原 v1.5「留空 = 保持当前值」口径退役，操作者面板批准反转）；非法不生效并聚焦口径不变；
# ②预填/回显改 fmt 规范化显示（GiB→MiB→KiB→B 整除链、非 1024 整倍数显裸 N B/s、0 显 0；
# fmt→parse 恒等）——512 B/s 任务预填显示 `512 B/s`（操作者验收判据）；③裸数字输入确认恒
# 按 B/s。场景 02/08 随修订。
# v1.3 修订（操作者 bug16 轮指令，FR-02-26 总规则 + D65）：修复前缺陷 = 并发/total 变化走引擎
# 全量重启（CancelBt+StartBt 拆除重建+启动重校验），感知为「改并发未生效、需暂停重启才生效」；
# 修订后 = 并发热调（引擎不重启、不重新排队、无启动重校验窗，上调/下调同 FR-01-87 v1.16/D30），
# 并新增场景 07（任意参数组合确认后立即生效且任务不中断，QA 严格检查）。
# UI 基线 = ezr-demo phase2 源码（specifier 逐条核证：app/dialogs.rs open_modify_bt_dialog /
# dlg_confirm_modify_bt、ui/dialogs.rs draw_bt_dialog ModifyBt 臂；焦点表 0–5、
# 按钮 [ 确定 ][ 取消 ]、toast 文案照录源码）。
# M 键守卫（D45）= state != Completed（demo 核证）——「做种中」BT 任务同样可打开修改；仅「已完成」拒绝。
# v1.8 修订注（操作者修订轮指令「tracker 统一 + ws(s) 支持 + BT WebRTC + config 严格校验」；
# phase-02 v1.15，FR-02-31 v1.15/D70；Inversion 阶段 1 受限退化 chat 输入选择题答案 1a/2b/3a/4a/5a，
# 题目录重建登记见 phase-02 v1.15 注记与 handoff 待批）：场景 09 反转——tracker scheme 白名单
# 扩为 {http, https, ws, wss, udp}（大小写不敏感），ws:// 与 wss:// 行同权放行且立即生效
#（热更新 announce，原「wss 拒绝不落库」臂退役）；白名单外 scheme（如 ftp://）拒绝 toast 文案
# 钦定为 "⚠ 不支持的 tracker 协议（仅 http(s)/ws(s)/udp）：<url 截尾>"（截尾 = 首 44 显示字符
# 硬截尾；旧文案「仅 http/https/udp」退役）。
# v1.10 修订注（操作者修订轮指令 20261109「BT 多文件任务修改对话框文件勾选行为修订」三需求；
# phase-02 v1.16，FR-02-03/FR-02-19 v1.16，D73；Inversion 阶段 1 受限退化 chat 输入选择题答案
# 1A 2B 3B 4A 5A）：①场景 03 反转——取消勾选 = 该文件落盘数据删除（文件粒度 + 变空目录自底
# 向上整树清理，4A）+ 目标不存在静默跳过（5A）+ 勾回已删文件从头补下（原「数据不再推进
#（保留）/断点续传」双判据退役）；②新增场景 10——做种中任务勾选新文件确认：total/完成度
# 重算（< 100%）+ 状态即时改回「下载中」+ 上传暂停至再次全部完成（2B）+ 回做种时 seed_left
# 重置 config seed_duration_secs（3B）+ 再次完成 toast 照常；③新增场景 11——做种中任务取消
# 勾选已完成文件：落盘删除 + 保持做种中继续上传；④新增场景 12——已暂停任务同口径（D73⑥
# 派生：确认时立即删除、勾新文件不唤醒任务、恢复后补下）。
# v1.54 修订注（操作者两轮 bug 指令改判落账轮 specifier 20261208；phase-02 v1.27，D109③⑤；
# ezr 不需要兼容旧版本，退役形态零保留）：场景 14 判据面修订（场景名与稳定序号不变，
# v1.52 同步先例）——①文件行列值改判（D109③，第一轮 bug 指令）：任务 downloaded 按打开时
# 选中文件序依次灌满的分配基准退役（与 BT 乱序并行下载事实不符——首文件先 100% 的顺序
# 形态非真实落盘分布），改判为 done piece 集合与文件字节范围的几何交集（真实落盘
# 分布，与分块窗口 🟩 分布、任务 downloaded（recompute_downloaded）同源；未选文件行恒 0
# 不变——D109④）；②目录行列值改判（D109⑤，第二轮 bug 指令 + qBittorrent content panel
# recalculateProgress 口径）：子树文件已下载合计 ÷ 子树大小合计（未选按 0 计入分母）退役
# （选中全满目录被未选 size 稀释、永远到不了 100%），改判为子树选中文件已下载合计 ÷
# 子树选中文件 size 合计（未选文件剔出分子与分母；子树无选中文件（分母 0）→ 100.0%
# 空臂——qBt tSize==0 → progress 1.0 同态）；目录行 size 列仍显子树全部文件合计（D109⑦）；
# ③列形态（右对齐 100.0% / 列宽 6 / 2 列间隔 / DIM 族 / 整列渲染）、列值 = 磁盘态
# （打开时快照）、添加对话框不渲染（D109①）均不变；可执行 runner（suite_modify_bt.py
# QA-MB-14）与产品端 ezr 实现已先行同步且复验通过（piece 数守恒对账），本轮属规格/QA
# 文档面落账 + ezr-demo 镜像同构。
# v1.53 修订注（操作者修订轮指令 20261208「①BT 下载任务的修改窗口中的 tree panel 最后增加一个
# '下载进度' 列（显示下载进度百分比）；②附带修复 bug：BT 下载任务修改窗口的'取消'按钮不能用，
# 同时排查 http 下载任务修改窗口是否存在相同问题」——phase-02 v1.26，FR-02-03 v1.17/D109 + D110；
# Inversion 受限退化沿 v1.45–v1.55 先例，操作者指令文本即阶段 1 答案，残余微口径按源裁决登记
# D109 可回退）：①场景 14 新增——修改对话框文件树树行行尾「下载进度」列（右对齐 100.0% 形态，
# 列宽 6、与尺寸列 2 列间隔、样式随尺寸列 DIM 族；列值 = 任务 downloaded 按打开时选中文件序依次
# 灌满（每文件灌满其 size 再灌下一文件，未选文件恒 0——FR-02-19 未选不落盘），文件行 = 已下载/大小、
# 目录行 = 子树合计；列值 = 磁盘态，对话框内勾选为待确认编辑态不影响该列）；添加对话框无任务进度
# 语义不渲染该列（07-add-bt 同源口径：TreeRow progress = None 不占宽度）。②D110（按钮命中映射
# demo 漂移修复）——v1.53「按顺序下载」复选与 bug18 限速两字段两轮顺延后按钮渲染 idx 已升至
# 添加 9/10/11、修改 7/8，demo 激活映射（8/9/10 与 6/7）漂移未跟进：点「取消」落空、点「仅添加/
# 确定」误关窗不落库；修复 = 激活映射与渲染 idx 同源对齐（规格语义本身零改动——本文件「取消 =
# 关窗无操作」「确定 = 确认链」既有条款不变）；HTTP 添加/修改对话框映射（7/8/9 与 5/6）同源核证
# 无同病（03-modify-task 零改动）；产品端 ezr 映射已是现行焦点表（20261204 修改任务 bug 修复轮
# 已修），本轮属 demo 侧漂移修复。③ezr-demo 同构修改由本轮 specifier 会话按操作者显式指令直接
# 落地（demo 源码 + docs 设计规范 + PTY verify_v170.py B/C/D 组实证 + ui_v170_tests 单测），
# 产品端 ezr 实现归下一 coder 轮。
# v1.51 修订注（操作者修订轮指令 20261113「添加和修改任务窗口，增加'按顺序下载' 选项……确认后
# 应立即生效」；phase-02 v1.21，FR-02-39/D76；Inversion 受限退化沿 v1.45–v1.52 先例）：
# ①修改任务：BT 对话框 78×26 → 78×27（新增「按顺序下载」复选项行，插在代理之后、trackers 之前；
# 焦点表 0–7 → 0–8——按顺序下载 = 焦点 5，trackers 5→6、确定/取消 6/7 → 7/8；字段行 y +1、
# trackers 框与按钮行 y +1）；②复选项预填任务当前值；③Space/Enter/点击切换；确认后立即生效
# （引擎语义 09-bt-engine-24：勾选 → piece 索引升序线性领用；取消 → 恢复 rarest-first；任务不中断、
# 进度不重置）+ 随任务持久化（FR-02-22 机制）；④D73③ 交叉口径：[bt.seed_exit_rule] 生效臂
# 回做种时做种时长累计清零（FR-02-40/D79）。
# v1.52 同步注（操作者批准 QA 终验轮待批①，specifier FR-02-40② 退役键口径同步轮 20261116；
# phase-02 v1.24，FR-02-40②④/D79⑦ + FR-02-38 v1.21）：场景 10 判据面修订（场景名与稳定序号
# 不变）——①Given/回退步骤中「做种倒计时可见/停止显示」表述退役：做种统计行「剩余做种」项
# 已整项退役（FR-02-38 v1.21，QA-BE-14 口径样板），做种中/回做种改缺席判据（列表行无
# 「剩余做种」）；②回做种「做种剩余时长重置为 config seed_duration_secs 当前值」（D73③ 原口径）
# 改判——seed_duration_secs 退役键按未知键口径静默废弃（FR-02-40②），时长臂来源改
# default_seed_duration_m / [bt.seed_exit_rule]；seed_left 重置机制不可经 UI 观察（机制面由
# 引擎级单测承载，QA 终验轮口径），exit rule 生效臂 = 做种时长累计清零（FR-02-40④/D79⑦）；
# runner 已先行同步（suite_modify_bt.py QA-MB-10 QA 终验轮 20261116 口径）。
Feature: 08-modify-bt 修改任务：BT 对话框

  期号 02。M 键对 BT 任务分流进入：任务名静态行 + 文件列表框（预填当前勾选）+ 并发 +
  代理 + trackers（预填任务 tracker 列表）；确认后文件选择/并发/代理立即生效；trackers
  修改亦立即生效（v1.2：确认后热更新引擎 tracker 池，无需停止再启动任务——修复前
  仅改模型、需停止再启动才生效的缺陷，操作者 bug11 轮指令）。
  v1.3 修订（操作者 bug16 轮指令，FR-02-26 任务窗口参数改动确认后立即生效总规则）：
  确认后全部参数热生效——引擎不重启（无全量重挂、无重新排队、无启动重校验窗），任务
  保持下载中/做种中；并发热调口径同 FR-01-87 v1.16/D30。修复前缺陷：并发/total 变化
  走引擎全量重启（拆除重建），感知为「改并发未生效、需暂停重启才生效」。

  Background:
    Given ezr 以干净环境启动
    And 本地 BT fixture 已就绪（HTTP/UDP tracker + seeder peer）
    And 已有一个下载中的多文件 BT 任务（.torrent 添加、共 <total_files> 个文件、已完成部分 piece）

  Scenario: 08-modify-bt-01 M 键分流与布局
    When 选中 BT 任务按 M
    Then 打开 " 修改任务：BT " 对话框（78×27 圆角模态、居中、[✗] 关闭按钮；v1.5/FR-02-29：78×24 → 78×26 新增限速两字段；v1.51/FR-02-39：78×26 → 78×27 新增「按顺序下载」复选项行）而非「修改任务：HTTP(S)」
    And 布局自上而下 = 顶 padding 1 行 / 任务 「name」静态行 / 文件列表框（高 8 = 边框 2 + 6 可视行）/ 并发 / 下载限速 / 上传限速 / 代理 / 按顺序下载 / trackers 输入框（5 可视行）/ 按钮前空行 / 按钮行 / 底 padding
    And 「按顺序下载」复选项行 = 标签 "按顺序下载" + 复选框 ☐/☑（Space/Enter/点击切换；v1.51/FR-02-39）
    And 按钮行 = "[ 确定 ]  [ 取消 ]"、初始焦点在文件列表（焦点表 0–8：文件列表/并发/下载限速/上传限速/代理/按顺序下载/trackers/确定/取消——v1.51 焦点环扩展：trackers 5→6、按钮 6/7→7/8）
    And 文件列表框标题 " 选择下载文件 "、右上角 "[全选]" "[全不选]"、右下角统计 "已选 <k> 个文件，共 <z>"、树交互与添加对话框完全同口径
    When 选中 HTTP 任务按 M
    Then 打开的仍是「修改任务：HTTP(S)」对话框（原口径不变）
    When 选中已完成任务按 M
    Then toast 显示 "⚠ 已完成任务不可修改"（无对话框打开）
    When 选中做种中 BT 任务按 M（D45：守卫 = state != Completed，demo open_modify_dialog 核证）
    Then 正常打开 " 修改任务：BT " 对话框（做种中可修改文件勾选/并发/代理；不改做种计时）

    Examples:
      | total_files |
      | 9           |

  Scenario: 08-modify-bt-02 预填
    When 打开「修改任务：BT」对话框
    Then 任务名静态行显示 "任务 「<name>」"（白色加粗、超宽截断）
    And 文件列表框预填任务当前文件勾选状态（选中 = [x]、未选 = [ ]；按扁平 BtFile 重建树、目录默认收拢）
    And 并发预填任务当前并发值、下载限速/上传限速预填任务当前任务级限速值（fmt 规范化显示：KiB/MiB/GiB 整倍数带对应单位、非 1024 整倍数显裸 N B/s、0 显 0，v1.7；存量任务缺失按 0）、代理预填当前代理（不在选项表内时追加兜底项）
    And 「按顺序下载」复选项预填任务当前勾选状态（任务未开启 = ☐、已开启 = ☑；v1.51/FR-02-39；存量任务无该字段 = ☐）
    And trackers 输入框预填任务 tracker 列表（每行一条，含 config 默认与来源解析与手输合并结果）
    And http(s)/www 形态 URL 行渲染层反终端自动链接（VS15 U+FE0E 零宽注入 + 相邻 span ±1 微差色交替——打断终端 hover 自动下划线识别；udp 行不注入；仅影响显示，不改缓冲内容与光标/点击映射、列宽与滚动计算；bug20 追轮，与 trackers 弹窗 URL 列同口径）

    Examples:
      | name                         |
      | ubuntu-24.04.2-desktop-amd64 |

  # v1.10 反转（操作者修订轮 20261109，FR-02-19 v1.16/D73④；原「数据不再推进（保留）/断点
  # 续传」判据退役）：取消勾选 = 落盘数据删除 + 勾回从头补下。
  Scenario: 08-modify-bt-03 修改文件勾选确认（v1.10：取消勾选删除 + 勾回从头补下）
    When 取消 <cancel> 个未完成文件的勾选后按 Enter 确认
    Then 对话框关闭且 toast 逐字显示 "✓ BT 任务已更新：<k>/<n> 文件 · 共 <size>（立即生效）"
    And 任务 total 重算为选中文件大小合计、已下载量钳制 ≤ 新 total、列表进度即时更新
    And 取消选中的文件从保存目录删除（含部分下载的落盘数据；目标不存在静默跳过不报错；
      文件删除后变空的子目录自底向上整树清理——目录勾选取消 = 其下全部文件未选，目录树整体删除）
    And 未完成部分退出下载缺口（对应 piece 退出缺口记账）
    When 重新打开修改对话框勾回该文件后确认
    Then 该文件重新纳入下载缺口并从头补下（数据已删无断点；新缺口内全部字节重新下载）

    Examples:
      | cancel | k | n |
      | 1      | 7 | 9 |

  Scenario: 08-modify-bt-04 确认校验
    When 取消全部文件勾选后按 Enter 确认
    Then toast 显示 "⚠ 请至少保留一个要下载的文件（空格勾选）"、焦点回文件列表、对话框未关闭
    And 按 Esc 或 [✗] 或 [ 取消 ] 关闭时任务保持原状（无任何修改生效）

  Scenario: 08-modify-bt-05 并发/代理热调立即生效（v1.3 修订：引擎不重启）
    Given 任务下载中且多连接在传
    When 把并发改为 "<conns>" 并切换代理为 "<proxy>" 后按 Enter 确认
    Then 并发/代理立即生效且任务保持下载中不中断：引擎不重启（无全量重挂/重新排队/
      启动重校验窗，进度与速度不闪断归零）、既有连接不被整体拆除
    And 上调（<conns> > 原并发）：新连接在下一调度周期加入至新并发数
    And 下调（<conns> < 原并发）：超额连接即时收缩（在传块请求立即中断、块内已写字节保留、
      约 1 进度帧内连接行消失，同 FR-01-87 v1.16/D30 口径；分块进度不减、已下载字节单调不减）
    And 代理切换立即对新发起的连接生效（在途连接按旧代理完成，同 FR-01-87/D19 口径）
    And 头部「并发」与并发连接面板徽标随新并发数刷新
    And 下调收缩的连接按连接生命周期礼仪收尾（v1.4/FR-02-27）：对端读到 EOF 的优雅关闭
      （无 ConnectionReset/RST）、被收缩候选不计对端失败且自关冷却内不重拨该候选
      （细则与严格检查归口 09-bt-engine-15 / QA-BE-15）

    Examples:
      | conns | proxy |
      | 8     | 直连   |

  Scenario: 08-modify-bt-06 修改 trackers 确认后立即生效（v1.2）
    Given 任务下载中且任务 tracker 池含 tracker-A（fixture 日志可观察其周期 announce）
    When 按 M 打开修改对话框，在 trackers 输入框追加一行 tracker-B（另一台 fixture tracker）
      并删除一行 tracker-C（fixture tracker）后按 Enter 确认
    Then 对话框关闭且 toast 照旧显示 "✓ BT 任务已更新：<k>/<n> 文件 · 共 <size>（立即生效）"
    And 任务保持下载中不中断：已建立连接、进度与速度不受影响（不重挂引擎、无重新排队、
      并发明细不闪断）
    And tracker-B 立即被 announce（fixture 日志可证：确认后收到该任务 info_hash 的 announce，
      无需停止再启动）且其返回 peers 纳入候选
    And tracker-C 不再收到后续 announce（fixture 日志停止增长）
    And 修改对话框重开时 trackers 预填 = 确认后的新列表（修改结果持久）
    When 做种中任务同样修改 trackers 确认
    Then 同口径立即生效（做种 announce 按新列表继续）

  # v1.3 新增（操作者 bug16 轮指令，FR-02-26 总规则 + D65）：任意参数组合修改确认后立即
  # 生效且任务不中断——本场景为组合严格检查口径：任何参数组合都不得触发引擎全量重启，
  # 多项修改互不阻塞、互不重置对方已生效状态；QA 套件按本场景做严格检查（QA-MB-07）。
  Scenario: 08-modify-bt-07 任意参数组合修改确认后立即生效且任务不中断（v1.3）
    Given 任务下载中且多连接在传（观察窗 ≥ 10 进度帧）
    When 在同一确认中同时修改：文件勾选（勾回与取消各 1 个）、并发改为 24、下载限速改为 2 MiB/s（v1.6 二进制口径）、
      代理切换为直连、
      trackers 追加 1 条并删除 1 条，后按 Enter 确认
    Then 场景 03/05/06/08 的全部判据在同一确认中同时成立（文件缺口调整与 total 重算、
      并发热调上调/下调、代理新连接生效、tracker 池热更新——新增 tracker 立即 announce、
      被删 tracker 停止 announce），且各项互不阻塞、互不重置对方已生效状态
    And 任务保持下载中不中断：引擎不重启（判据同场景 05：无重新排队、无启动重校验窗、
      进度与速度不闪断归零、既有连接不整体拆除）


  # v1.5 新增（操作者 bug18 轮指令，FR-02-29/FR-02-26 + D67）：修改限速两字段立即生效。
  # v1.6 修订（FR-02-29 v1.10）：二进制单位 + 即时规范化显示 + 占位退役 + 非法 toast 统一新文案。
  # v1.7 修订（FR-02-29 v1.11，D67②）：清空确认 = 回填 config 任务级默认（原「留空保持」退役）+
  # 预填/回显 fmt 规范化显示（512 B/s 任务预填 `512 B/s`，操作者验收判据）。
  Scenario: 08-modify-bt-08 修改限速两字段立即生效（v1.6，FR-02-29/FR-02-26；v1.7：清空回填 + fmt 回显）
    Given 任务下载中（或做种中）且多连接在传
    When 按 M 将下载限速/上传限速改为 <after> 并确认（键入/粘贴即规范化显示为二进制形态，如输入 1M 显示 1 MiB/s）
    Then 引擎不重启（无 CancelBt+StartBt、无重新排队、无启动重校验窗），任务保持运行
    And 下载速度/上传速度（做种与互惠合计）约一进度帧内向 <after> 收敛（与全局取 min 合成，01-throttle-proxy-12）
    And toast 沿既有 "✓ BT 任务已更新…（立即生效）" 口径且注册表落盘（重开对话框预填新值）
    When 限速字段输入非法值（如 "abc"）后确认
    Then 不生效：toast 逐字显示 "⚠ 限速值非法（整数 B/s 或单位字符串，如 512 KiB/s）"、焦点回非法字段、对话框不关闭（下载/上传两字段同文案，v1.6）
    When config [common] task_max_download_speed = 2 MiB/s、task_max_upload_speed = 1 MiB/s，将下载限速与上传限速字段全部清空后直接确认
    Then 任务级下载限速回填 2 MiB/s、上传限速回填 1 MiB/s（各自回填 config 对应键，v1.7 反转：原「留空 = 保持当前值」退役，操作者批准；toast 与落盘同上）
    And 任务注册表任务级限速 = 512 / 0（裸整数 B/s）时重开对话框预填显示 "512 B/s" / "0"（fmt 回显：非 1024 整倍数显裸 N B/s、0 显 0，v1.7 操作者验收判据）

    Examples:
      | after         |
      | 1 MiB/s / 0   |
      | 0 / 1 MiB/s   |


  # v1.9.1 新增（操作者 bug18 追轮 UI 反馈；FR-02-31）：trackers scheme 校验拒绝不落库。
  Scenario: 08-modify-bt-09 trackers scheme 校验确认（白名单外拒绝 / ws(s) 同权放行）（v1.9.1，FR-02-31；v1.8 反转，FR-02-31 v1.15）
    Given 任务 tracker 池 <before> 条（全部 http/https/udp）
    When 按 M 在 trackers 追加 <input> 行并按 Enter 确认
    Then 白名单外 scheme（ftp:// 等，大小写不敏感）时拒绝：toast "⚠ 不支持的 tracker 协议（仅 http(s)/ws(s)/udp）：<url 截尾>"（截尾 = 首 44 显示字符硬截尾、无省略号后缀）、焦点回 trackers、对话框保持打开
    And 白名单外时任务 tracker 池保持 <before> 条不变（不落库、引擎池无变更、无 announce 变化；修改面板重开预填原 <before> 条）
    And ws:// 或 wss://（大小写不敏感）时同权放行（v1.8 反转，原 wss/ws 拒绝臂退役）：确认成功、池 <after> 条且立即生效（tracker 池热更新、后续 announce 含该 tracker；修改面板重开预填含该行）

    Examples:
      | before | input                     | after |
      | 2      | ftp://tracker.example/ann | —     |
      | 2      | wss://tracker.example/ws  | 3     |


  # v1.10 新增（操作者修订轮 20261109，FR-02-03 v1.16/D73①②③⑤）：做种中任务勾选新文件
  # 回「下载中」——需求①（已完成的 bt 任务正在做种中，勾选之前没有下载的文件/目录，确认后
  # 重新计算完成度不到 100%，状态改回「下载中」，继续下载新勾选的文件/目录）。
  Scenario: 08-modify-bt-10 做种中任务勾选新文件回「下载中」（v1.10 新增，FR-02-03 v1.16/D73）
    Given 上述下载中任务已全部下载完成转为「做种中」（任务列表做种形态；v1.52：列表行无
      「剩余做种」展示——该项已整项退役，FR-02-38 v1.21）
    When 按 M 打开修改对话框，勾选 <add> 个此前未下载的文件/目录后按 Enter 确认
    Then 对话框关闭且 toast 沿既有 "✓ BT 任务已更新：<k>/<n> 文件 · 共 <size>（立即生效）" 口径
    And 任务 total 重算 = 选中文件大小合计、完成度重算 < 100%（任务列表进度不再是 100%）
    And 任务状态由「做种中」即时改回「下载中」（状态列即时翻转、不等下一进度帧；v1.52：
      回退后列表无任何做种倒计时残留——「剩余做种」展示已整项退役，FR-02-38 v1.21）
    And 上传暂停（D73②）：该任务上传速度 0、uploaded 与并发行累计上传不再增长、
      tracker announce uploaded 不增长、fixture leecher 从本端拉不到数据
      （自确认起持续至再次全部完成；正常下载任务互惠上传不受影响）
    And 新勾选文件覆盖 piece 进入缺口补下（fixture 可观察下载推进；已落盘数据不重下）
    When 新勾选文件全部下载完成
    Then 任务状态自动转回「做种中」、toast 再次显示 "✓ 下载完成: <name>"
    And 回做种 seed_left 重置（D73③ v1.52 改判：seed_duration_secs 退役键按未知键口径静默废弃
      FR-02-40②，时长臂来源改 default_seed_duration_m / [bt.seed_exit_rule]；机制面不可经 UI
      观察、由引擎级单测承载，exit rule 生效臂 = 做种时长累计清零，FR-02-40④/D79⑦）
    And 上传恢复做种形态（fixture leecher 可从本端拉到数据）

    Examples:
      | add |
      | 2   |

  # v1.10 新增（操作者修订轮 20261109，FR-02-19 v1.16/D73）：做种中任务取消勾选已完成文件
  # = 落盘删除 + 保持做种中——需求②在已完成（做种中）任务上的形态。
  Scenario: 08-modify-bt-11 做种中任务取消勾选已完成文件（v1.10 新增，FR-02-19 v1.16/D73）
    Given 上述下载中任务已全部下载完成转为「做种中」（选中文件全部完成）
    When 按 M 打开修改对话框，取消 <cancel> 个已完成文件的勾选后按 Enter 确认
    Then 对话框关闭且 toast 沿既有更新口径
    And 被取消文件从保存目录删除（变空目录整树清理；目标不存在静默跳过）
    And 任务 total/完成度按剩余选中集合重算（仍 100%）、任务保持「做种中」继续做种
      （剩余文件做种与上传不中断）
    And 已删除文件对应 piece 退出可服务集合与缺口记账（fixture leecher 请求该文件区间无数据可给）

    Examples:
      | cancel |
      | 1      |

  # v1.10 新增（操作者修订轮 20261109，FR-02-19 v1.16 + D73⑥ 派生）：已暂停任务同口径——
  # 确认时立即删除、勾选新文件不唤醒任务。
  Scenario: 08-modify-bt-12 已暂停任务文件勾选同口径（v1.10 新增，D73⑥）
    Given 上述下载中任务已暂停（含已完成文件与未完成文件）
    When 按 M 打开修改对话框，取消 <cancel> 个文件勾选并勾选 1 个此前未选文件后按 Enter 确认
    Then 被取消文件从保存目录删除（确认时立即生效；变空目录整树清理、不存在静默跳过）
    And 任务保持「已暂停」不被唤醒（勾选的新文件不触发下载、不占下载槽位）
    And total/完成度按新选中集合重算、已下载量钳制 ≤ 新 total、注册表落盘
      （重开对话框预填新勾选状态）
    When 按空格恢复任务
    Then 任务进入下载后新勾选文件进入缺口补下（从头下载——数据此前未落盘或已被删除）

    Examples:
      | cancel |
      | 1      |

  # v1.51 新增（FR-02-39/D76）：「按顺序下载」修改立即生效与持久化。
  Scenario: 08-modify-bt-13 按顺序下载修改立即生效（v1.51 新增，FR-02-39/D76）
    Given 下载中 BT 任务「按顺序下载」= 未开启（☐）
    When 打开修改对话框勾选 ☑ 并确认
    Then 确认后立即生效——piece 领用顺序切为按 piece 索引升序线性推进（fixture seeder 侧 request 日志可观察；09-bt-engine-24）
    And 任务不中断（引擎不重启、进度不重置、已建立连接保持；FR-02-26 总规则）、toast 沿既有「✓ BT 任务已更新…（立即生效）」口径
    When 重开修改对话框
    Then 「按顺序下载」预填 ☑（随任务持久化，FR-02-22 机制）
    When 取消勾选 ☐ 并确认
    Then 立即恢复 rarest-first 领用（任务不中断；重开对话框预填 ☐）
    When 已暂停任务勾选 ☑ 确认后空格恢复任务
    Then 恢复下载后按顺序策略执行（D73⑥ 不唤醒派生口径同族）；做种中任务改勾只影响后续补下语义（D76④）


  # v1.53 新增（操作者修订轮 20261208，FR-02-03 v1.17/D109）；v1.54 改判（操作者两轮 bug
  # 指令，D109③⑤：文件行 = 真实 done piece 分布几何交集、目录行 = 选中集聚合，顺序灌满
  # 与未选计分母两旧形态退役）。
  Scenario: 08-modify-bt-14 修改对话框文件树「下载进度」列（v1.53 新增，FR-02-03 v1.17/D109）
    Given 下载中/已暂停/做种中/等待中 BT 任务已有部分 done piece（真实 piece 分布——BT
      乱序并行下载，done piece 未必落在靠前的文件上）
    When 按 M 打开修改对话框
    Then 文件树每个树行行尾以右对齐百分比显示「下载进度」列（"100.0%" 形态、列宽 6、
      与尺寸列 2 列间隔；样式随尺寸列 DIM 族、光标行白色——任一行携带进度即整列渲染）
    And 文件行列值 = 该文件字节范围内真实落盘字节 ÷ 文件大小——done piece 集合与文件
      字节范围的几何交集（v1.54/D109③ 改判：与分块窗口 🟩 分布、任务 downloaded
      同源，乱序分布下文件行值不按文件序递增、首文件不必先满——原「downloaded 按打开时
      选中文件序依次灌满」分配基准退役）；未选文件行恒 0（D109④——FR-02-19 未选不落盘）
    And 目录行列值 = 子树选中文件已下载合计 ÷ 子树选中文件 size 合计（v1.54/D109⑤ 改判 +
      qBittorrent recalculateProgress 口径：未选文件剔出分子与分母，选中全满目录 =
      100.0%——原「子树合计 ÷ 子树全部 size（未选按 0）」稀释分母形态退役；子树无选中
      文件（分母 0）→ 100.0% 空臂——qBt tSize==0 → progress 1.0 同态；目录行 size 列仍显
      子树全部文件合计——D109⑦）
    And 列值 = 磁盘态（打开时快照：勾选集与 done piece 均取打开时值）——对话框内勾选/
      取消勾选为待确认编辑态，不改变该列（确认后才按新勾选集落盘生效）
    And 添加任务：BT 对话框（07-add-bt）同组件不渲染该列（无任务进度语义，TreeRow
      progress = None、名称预算相应多还 8 列——D109①）
