#!/usr/bin/env bash
# arch_check.sh — EZR 自动化架构边界检查（six-pack/architect 交付）
#
# 依据 packs/_common/notes/rust.md「架构边界与适配器方向」条款的 grep 级方案：
# 零依赖、可读、易维护，覆盖本项目二十五条分层规则；CI 可作为 && 链一环集成。
# （v1.3 后复核批次，architect 第二轮：新增规则 7/8，见 POSITIVE-CONTROL 尾注；
# architect 第四轮：新增规则 11——model 纯同步逻辑护栏，阳性对照实测本轮会话；
# architect v116：新增规则 12——ui 层 IO 框架导入禁令，阳性对照实测本轮会话；
# architect v126：新增规则 13——app 层零 ui 依赖（组装根在 main.rs）；
# 规则 14——ui 渲染路径对 App 写操作只允许回填字段白名单，阳性对照实测本轮会话；
# architect v145：新增规则 15——supervisor 目录化后实现子模块保持私有
# （pub(super) 暴露纪律），阳性对照实测本轮会话；
# architect v151：新增规则 16——engine/model 机制层禁入渲染框架导入，
# 阳性对照实测本轮会话；
# architect 20261220：新增规则 20–23、25——引擎编排层下沉 libtorrent 后的新边界
# （bt 门面只准再导出=25 / 引擎实现不得回流 ezr / 协议库自足 / BtEvt 映射单源），
# 阳性对照实测本轮会话；
# architect 20261221：新增规则 24——展示层协议库隔离（ui 禁入 libtorrent 导入，
# 阳性对照实测本轮会话）
#
# 分层基线（依赖方向：低层指向高层，model 为最内层纯逻辑）：
#   main.rs → app → engine → model；ui → app + model；model → ∅
#
# 用法：bash scripts/arch_check.sh   （在 ezr crate 根目录执行；任何规则命中
#       违规即非零退出。POSITIVE-CONTROL 验证见文件尾注释）

set -u
cd "$(dirname "$0")/.." || exit 1   # 固定到 crate 根（路径确定性，engineering.md）

fails=0

# 规则 1【依赖方向】model 为最内层：不得引用 app/ui/engine/bt（否则分层倒置/环；
# architect 本轮 2026-11-22 扫描域扩至 crate::bt——评审实测并销除 model↔bt 产品级
# 模块环：model/config.rs 曾反向依赖 bt::tracker::TrackerUrl / bt::webrtc::PeerTransport
# 做键校验，两类型纯语法词表已迁入 model/bt.rs，bt 单向依赖 model）
hit=$(grep -rnE '^[[:space:]]*use[[:space:]]+crate::(app|ui|engine|bt)' src/model/ --include='*.rs' || true)
if [ -n "$hit" ]; then
  echo "[FAIL] model 层出现对 app/ui/engine/bt 的依赖（内层不得依赖外层）:"; echo "$hit"; fails=$((fails+1))
else
  echo "[ OK ] model 层零外层依赖（含 bt）"
fi

# 规则 2【依赖方向】engine 不得引用 app/ui（engine 是被 app 消费的低层机制）
hit=$(grep -rnE '^[[:space:]]*use[[:space:]]+crate::(app|ui)' src/engine/ --include='*.rs' || true)
if [ -n "$hit" ]; then
  echo "[FAIL] engine 层出现对 app/ui 的依赖:"; echo "$hit"; fails=$((fails+1))
else
  echo "[ OK ] engine 层不依赖 app/ui"
fi

# 规则 3【依赖方向】ui 不得直接触 engine（展示层经 app 间接消费引擎）
# architect 本轮（2026-12-02）：ConnActivity（纯数据视图枚举）下沉 model/conns.rs，
# engine 门面 re-export 保持既有路径，ui/conns.rs 改走 model——历史命中销除，
# 修复后复跑全绿（依赖方向真修复，非豁免放宽）。
hit=$(grep -rnE '^[[:space:]]*use[[:space:]]+crate::engine' src/ui/ --include='*.rs' || true)
if [ -n "$hit" ]; then
  echo "[FAIL] ui 层出现对 engine 的直接依赖（应经 app）:"; echo "$hit"; fails=$((fails+1))
else
  echo "[ OK ] ui 层不直接依赖 engine"
fi

# 规则 4【入口边界】main.rs 不扩展应用主类型 impl（notes/rust.md 自动化检查条款：
# 入口特有逻辑归应用层模块，如 app/cli.rs）
hit=$(grep -nE '^impl App \{' src/main.rs || true)
if [ -n "$hit" ]; then
  echo "[FAIL] main.rs 内出现 impl App（入口不得扩展应用主类型）:"; echo "$hit"; fails=$((fails+1))
else
  echo "[ OK ] main.rs 无 impl App 块"
fi

# 规则 5【适配方向】低层不得构造高层连接模型（notes/rust.md「低层模块不得构造
# 高层模块的展示类型」：违规形态即 LowView::to_high 式构造——engine 事件视图
# 只暴露纯数据，适配为 model::Connection 的动作只能发生在消费侧 app）。
# ui/model 处的构造不属此规则：ui → model 是合规外层方向，测试夹具直接构建
# 领域对象亦属正常（本规则只盯低层 engine）。
hit=$(grep -rnE 'Connection[[:space:]]*\{' src/engine/ --include='*.rs' \
      | grep -vE ':[0-9]+:[[:space:]]*//' || true)
if [ -n "$hit" ]; then
  echo "[FAIL] engine 层字面构造 model::Connection（适配应移消费侧 app）:"; echo "$hit"; fails=$((fails+1))
else
  echo "[ OK ] engine 层不构造 Connection（纯数据视图，消费侧适配）"
fi

# 规则 6【单源】校验算法表唯一来源：CHECKSUM_ALGOS 只允许 model/checksum.rs 定义，
# 其他层只能 use/re-export（防双源漂移回归：app 层曾另有一份 2 元组同名表）
hit=$(grep -rnE '(pub )?const CHECKSUM_ALGOS' src/ --include='*.rs' | grep -v 'src/model/checksum.rs' || true)
if [ -n "$hit" ]; then
  echo "[FAIL] CHECKSUM_ALGOS 出现第二定义点（须单源于 model/checksum.rs）:"; echo "$hit"; fails=$((fails+1))
else
  echo "[ OK ] CHECKSUM_ALGOS 单源 model/checksum.rs"
fi

# 规则 7【适配器边界】sentinel 终端适配器只允许入口引用：app/ui/engine/model
# 不得依赖 crate::sentinel（哨兵是入口特使的 IO 外壳，业务层触达即分层泄漏；
# architect 第二轮新增——v1.3 新增面 sentinel.rs 的边界规则化）
hit=$(grep -rnE 'crate::sentinel|sentinel::' src/app/ src/ui/ src/engine/ src/model/ \
      --include='*.rs' | grep -vE ':[0-9]+:[[:space:]]*//' || true)
if [ -n "$hit" ]; then
  echo "[FAIL] sentinel 适配器被业务层引用（只允许入口 main.rs）:"; echo "$hit"; fails=$((fails+1))
else
  echo "[ OK ] sentinel 仅入口可见（业务层零依赖）"
fi

# 规则 8【环境变量收口】业务/机制层不直读环境变量：env 读取收口于适配缝
# （model/config.rs 路径重定位、sentinel.rs、入口 main.rs）；app/ui/engine 及
# model 其余模块出现 std::env::var(_os) 即违规（architect 第二轮新增）
hit=$(grep -rnE 'std::env::var(_os)?[[:space:]]*\(' src/app/ src/ui/ src/engine/ src/model/ \
      --include='*.rs' | grep -v 'src/model/config.rs' | grep -vE ':[0-9]+:[[:space:]]*//' || true)
if [ -n "$hit" ]; then
  echo "[FAIL] 业务/机制层直读环境变量（应收口 config/sentinel/入口）:"; echo "$hit"; fails=$((fails+1))
else
  echo "[ OK ] 环境变量读取收口适配缝（config/sentinel/入口）"
fi

# 规则 9【窄接口】engine 实现子模块保持私有：supervisor/error/throttle 只允许
# 以 `mod` 声明（architect 第三轮：payload 类型经门面 re-export 消费；重新
# `pub mod` 即窄接口破坏——app/ui 将能 reach 引擎内部）
hit=$(grep -nE '^[[:space:]]*pub[[:space:]]+mod[[:space:]]+(supervisor|error|throttle)' src/engine/mod.rs || true)
if [ -n "$hit" ]; then
  echo "[FAIL] engine 实现子模块被 pub mod（窄接口破坏，应为私有 mod + 门面 re-export）:"; echo "$hit"; fails=$((fails+1))
else
  echo "[ OK ] engine 实现子模块私有（窄接口经门面 re-export）"
fi

# 规则 10【单源】crate 级 lint 姿态单源于入口 main.rs：模块级姿态块（判别注释
# 「字节/速度/时间算术…」）不得再出现（architect 第三轮：曾 16 份拷贝致 CPD
# 重复，已收敛至 crate 根——再出现即重复姿态回归）
hit=$(grep -rln '字节/速度/时间算术在 u64-f64 间转换' src/ --include='*.rs' | grep -v '^src/main.rs$' || true)
if [ -n "$hit" ]; then
  echo "[FAIL] lint 姿态块出现第二拷贝（单源于 main.rs crate 级 allow）:"; echo "$hit"; fails=$((fails+1))
else
  echo "[ OK ] lint 姿态单源 main.rs（无模块级拷贝）"
fi

# 规则 11【纯逻辑层】model 禁入异步运行时与 HTTP 客户端（architect 第四轮：
# model 是最内层纯同步逻辑——"全部可单元测试"的模块声明需要护栏；tokio/
# reqwest 出现即引入 IO/运行时依赖，破坏纯函数面与属性测试可测性。扫描域
# 仅 model/ 目录——外层合法定向使用，不扩面）
hit=$(grep -rnE '^[[:space:]]*use[[:space:]]+(tokio|reqwest)' src/model/ --include='*.rs' || true)
if [ -n "$hit" ]; then
  echo "[FAIL] model 层引入 tokio/reqwest（纯同步逻辑层不得有运行时/HTTP 依赖）:"; echo "$hit"; fails=$((fails+1))
else
  echo "[ OK ] model 层零异步运行时/HTTP 客户端依赖（纯同步逻辑）"
fi

# 规则 12【展示层】ui 层禁入 IO 框架导入（architect v116：ui 是纯渲染层——
# 零文件/网络/剪贴板/运行时依赖，渲染输入只经 App 状态与 ui 层回填；本轮
# 评审实测 ui 产品代码零命中，规则化固化防漂移。扫描域 = 导入语句且只盯
# tokio/reqwest/arboard/fs2 四框架；不含 crossterm/ratatui（ui 的合法呈现
# 依赖，测试内 crossterm 亦属既有形态）与 #[tokio::test] 属性（非导入语句，
# 不在扫描域））
hit=$(grep -rnE '^[[:space:]]*use[[:space:]]+(tokio|reqwest|arboard|fs2)' src/ui/ --include='*.rs' || true)
if [ -n "$hit" ]; then
  echo "[FAIL] ui 层引入 IO 框架导入（展示层零 IO 依赖，输入只经 App 状态）:"; echo "$hit"; fails=$((fails+1))
else
  echo "[ OK ] ui 层零 IO 框架导入（纯渲染层）"
fi

# 规则 13【组装根】app 层零 ui 依赖（architect v126：组合根是 main.rs——
# app 是策略层，ui 是展示层，二者依赖必须经入口组装而非策略反向触达展示；
# 扫描域 = 导入语句，与规则 1–3 同口径）
hit=$(grep -rnE '^[[:space:]]*use[[:space:]]+crate::ui' src/app/ --include='*.rs' || true)
if [ -n "$hit" ]; then
  echo "[FAIL] app 层出现对 ui 的依赖（组装根在 main.rs，策略不得反向触达展示）:"; echo "$hit"; fails=$((fails+1))
else
  echo "[ OK ] app 层零 ui 依赖（组装根 main.rs）"
fi

# 规则 14【回填白名单】ui 渲染路径对 App 状态的写操作只允许回填字段
# （architect v126：ui 是纯渲染层，读 App 状态渲染 + 把命中区域/可视行数
# 回填 App 供鼠标交互——策略状态（quit/filter/selected/tasks/dialog 等）
# 从渲染路径改写即分层泄漏。扫描域 = 各 ui 文件首个 #[cfg(test)] 之前的产品区
# （测试夹具播种状态属合法豁免形态，不入扫描域）；写形态 = 字段赋值或容器方法
# 调用（push/clear/insert/remove/retain/swap/drain/resize/append/truncate）；
# 已知豁免：经别名改写（如 if let Some(d) = app.dialog.as_mut() 后经 d 赋值）
# 不在本规则扫描域，产品渲染路径现无此形态。
# cleaner v141 白名单扩展（17 行渲染回填存量收口，裁决移交自 coder v140）：
#   _pos（弹窗命中区域回填：about/dlg/help/pieces_pos）、
#   _scrollbar（滚动条渲染态回填：conns_v/h、help、list、pieces_scrollbar）、
#   max_hscroll/max_scroll（渲染派生滚动界回填：conns_max_hscroll、help/pieces_max_scroll）、
#   follow（下载前沿跟随标志回填：pieces_follow）、
#   (help|pieces|val)_scroll 面板滚动渲染期钳制（渲染期 min(max_scroll) 收口；
#   val_scroll 为 v1.34 字段值弹窗新增实例——与 help/pieces 同一「app 键盘
#   写 + ui 渲染期钳制」双写形态，architect v151 白名单扩展），
#   dlg_field_wins / dlg_cursor_screen（v1.34 原生光标轮渲染回填：字段
#   取窗几何与光标屏幕位发布，鼠标点击映射与 ui::draw 光标绘制消费——
#   命中几何回填同类，architect v151 白名单扩展，阳性对照实测本轮会话：
#   扩展前三行即红、扩展后全绿）。
#   注意：裸 scroll / conns_scroll / conns_hscroll 是键盘导航政策字段
#   （app 层写、ui 只读），不豁免——未来 ui 渲染路径改写它们即红（白名单
#   精确对齐判例，防误报压力放宽真规则，engineering.md）；新增面板的渲染钳制
#   写入会在此响亮失败，需显式扩白名单。）
#   dlg_(bt|trackers|trackers_h)_sb / cmd_sb / trackers_sb（对话框文件树、
#   BT/trackers 弹窗、命令窗滚动条渲染态回填：渲染重置 None + 渲染派生
#   SbBar 回填，消费点 app/scrollbar.rs SbKey 映射与 app/mouse.rs 命中测试——
#   与 _scrollbar 白名单同类命中几何回填；bug19/24 轮与命令窗新增面未登记的
#   存量收口，architect 本轮白名单扩展，阳性对照实测本轮会话：扩展前
#   即红、扩展后全绿、策略字段注入仍红。）
#   coder Cookies 轮（20261209）白名单扩展：dlg_cookies_sb（HTTP 对话框
#   Cookies 多行盒滚动条渲染态回填，dlg_(bt|trackers)_sb 同类——渲染派生
#   SbBar 回填，消费点 SbKey::DlgCookies 映射与 mouse 命中测试；
#   dlg_cookies_area 经 _area 后缀既有白名单命中，不另列。）
#   cmd_cursor_screen（命令窗原生光标屏幕位发布：渲染重置/发布，
#   ui::draw 光标绘制消费——dlg_cursor_screen 同款 v1.34 原生光标模式，
#   architect 本轮白名单扩展。）
#   trackers_scroll 追加至面板滚动钳制组（trackers 弹窗渲染期
#   min(max) 钳制：app 键盘/滚动写（popups.rs trackers_scroll_by、
#   scrollbar.rs 拖拽置位）+ ui 渲染期钳制双写形态——与 help/pieces/val
#   同款，architect 本轮白名单扩展。）
#   architect 收敛轮（2026-11-12）白名单扩展（2 项精确形态，阳性对照实测本轮
#   会话）：src/ui/list.rs draw_list 的 v1.49/v1.52 视口容量自愈——
#   `app.selected = idxs.len() - 1;`（选中越界夹紧到当帧过滤集）与
#   `app.scroll = max_scroll;`（滚动搁浅夹紧到当帧 max_scroll，max_scroll =
#   idxs.len().saturating_sub(rows) 当帧派生）。裁决依据：当帧 rows 自愈与
#   tick 层夹紧不可互替（tick 只有上一帧 visible_rows，notes/testing.md
#   v1.52 轮在案），移出渲染路径即行为等价改写不成立；写入与白名单既有
#   「渲染派生钳制回填」同类。按精确赋值字面豁免（判例对齐）——selected/
#   scroll 的其他写入形态（如 `app.scroll = 3;`、`app.selected = 0;`）仍
#   响亮失败，政策字段零整体豁免。
ui_product_lines=$(for f in src/ui/*.rs; do
  awk '/#\[cfg\(test\)\]/{exit} {print FILENAME":"FNR":"$0}' "$f"
done)
hit=$(printf '%s\n' "$ui_product_lines" \
  | grep -E 'app\.[a-z_]+([[:space:]]*=[^=]|\.(push|clear|insert|remove|retain|swap|drain|resize|append|truncate)\()' \
  | grep -vE 'app\.[a-z_]*(rect|area|visible|_pos|_scrollbar|max_hscroll|max_scroll|follow|dlg_field_wins|dlg_cursor_screen|cmd_cursor_screen|(dlg_(bt|trackers|trackers_h|cookies)|cmd|trackers)_sb)' \
  | grep -vE 'app\.(help|pieces|val|trackers)_scroll\b' \
  | grep -vE 'app\.selected[[:space:]]*=[[:space:]]*idxs\.len\(\) - 1;' \
  | grep -vE 'app\.scroll[[:space:]]*=[[:space:]]*max_scroll;' \
  | grep -vE ':[0-9]+:[[:space:]]*//' || true)
if [ -n "$hit" ]; then
  echo "[FAIL] ui 渲染路径改写非回填 App 字段（写面只限回填白名单，政策字段零豁免）:"; echo "$hit"; fails=$((fails+1))
else
  echo "[ OK ] ui 渲染路径只回填白名单字段（rect/area/visible/_pos/_scrollbar/max_*/follow/面板 scroll 钳制/对话框字段几何与原生光标回填/滚动条回填全家）"
fi

# 规则 15【窄接口】supervisor 实现子模块保持私有（architect v145：supervisor
# 自单文件目录化为 mod/http/finalize/workers/download/single 后，内部文件仅以
# pub(super) 暴露给 supervisor 子树——`pub mod` 出现即窄接口破坏，app/ui 将能
# reach 下载监督者内部；与规则 9（engine 门面）同法的 supervisor 层延伸）
hit=$(grep -rnE '^[[:space:]]*pub[[:space:]]+mod[[:space:]]+' src/engine/supervisor/ --include='*.rs' || true)
if [ -n "$hit" ]; then
  echo "[FAIL] supervisor 实现子模块被 pub mod（窄接口破坏，应为私有 mod + pub(super) 暴露）:"; echo "$hit"; fails=$((fails+1))
else
  echo "[ OK ] supervisor 实现子模块私有（内部仅 pub(super) 暴露）"
fi

# 规则 16【机制层纯度】engine/model/bt 禁入渲染框架导入（architect v151：
# engine 是贴近 IO 的机制层（网络/文件），model 是最内层纯同步逻辑，
# bt 是协议机制层（BT 引擎/peer/tracker）——三者均无渲染职责；本轮评审
# 实测零命中，规则化固化防漂移（机制层一旦引入 ratatui/crossterm 即跨入
# 展示职责，分层基线 main→app→engine→model 的「机制无 UI」前提失效）。
# 扫描域 = 导入语句且只盯 ratatui/crossterm 两渲染框架；tokio/reqwest 为
# 机制层合法 IO 依赖（规则 11 只约束 model）不在扫描域。依据条款：SKILL
# 「把高层模块视为远离 IO 的部分」+ engineering.md「grep 级检查扫描域与
# 判例对齐」。architect 本轮（2026-11-07）扫描域扩至 src/bt：评审实测
# bt 层零渲染导入，但原扫描域漏盖 bt 层，规则化收口防漂移）
hit=$(grep -rnE '^[[:space:]]*use[[:space:]]+(ratatui|crossterm)' src/engine/ src/model/ src/bt/ \
      --include='*.rs' || true)
if [ -n "$hit" ]; then
  echo "[FAIL] engine/model/bt 层引入渲染框架导入（机制层无渲染职责）:"; echo "$hit"; fails=$((fails+1))
else
  echo "[ OK ] engine/model/bt 层零渲染框架导入（机制层纯度）"
fi

# 规则 17【依赖方向】bt 层禁入 app/ui 导入（architect 本轮 2026-11-07：
# bt 是被 engine 调度、被 app 消费的协议机制层——分层箭头只允许
# app→bt（消费 TorrentMeta 纯解析）与 engine↔bt（协调枢纽，
# notes/architecture.md 在案裁决）；bt→app/ui 即机制层反向依赖展示/策略
# 层，分层倒置。评审实测 bt→model+engine、零 app/ui 导入，规则化固化。
# 扫描域 = use 语句（与既有规则的判例对齐））
hit=$(grep -rnE '^[[:space:]]*use[[:space:]]+crate::(app|ui)' src/bt/ \
      --include='*.rs' || true)
if [ -n "$hit" ]; then
  echo "[FAIL] bt 层出现对 app/ui 的依赖（机制层不得反向依赖展示/策略层）:"; echo "$hit"; fails=$((fails+1))
else
  echo "[ OK ] bt 层零 app/ui 依赖（机制层方向纯净）"
fi

# 规则 18【单源】反链接 VS15 工具族唯一定义点（architect 收敛轮 2026-11-12：
# break_links/fg_shadow/link_break_spans 双实现副本曾漂移出「语义分歧」误判
# （实为 fg_shadow 首臂捕获 b==0、两版对所有输入行为恒等），本轮已单源化到
# src/ui/text.rs（popups.rs 退役、multiline.rs 改指）。再出现第二定义点即
# CPD 双胞胎回归。扫描域 = 函数定义行（fn 定义而非调用点），跳过注释。
# break_links_deep 是逐字符注入的深变体（不同算法），不在本规则域。）
hit=$(grep -rnE '^[[:space:]]*(pub[^ ]*[[:space:]]+)?fn[[:space:]]+(break_links|fg_shadow|link_break_spans)[[:space:]]*[({]' \
      src/ui/ src/app/ src/engine/ src/bt/ src/model/ --include='*.rs' \
      | grep -v 'src/ui/text.rs' || true)
if [ -n "$hit" ]; then
  echo "[FAIL] 反链接 VS15 工具族出现第二定义点（单源于 src/ui/text.rs）:"; echo "$hit"; fails=$((fails+1))
else
  echo "[ OK ] 反链接 VS15 工具族单源 src/ui/text.rs（break_links/fg_shadow/link_break_spans）"
fi


# 规则 19【单源】会话恢复适配器单源（architect 本轮 2026-11-24：restore 自
# app/mod.rs 拆出为独立会话恢复适配器模块 src/app/restore.rs——注册表装载与
# 任务态/sidecar 映射单点化；Registry::load 的产品区调用点再出现第二处即
# 会话恢复边界破坏。产品区口径与规则 14 对齐：各文件首个 #[cfg(test)] 之前
# 为产品区，测试区直呼属合法豁免形态（app/engine/mod.rs tick_tests 在案））
hit=$(for f in $(grep -rlE 'Registry::load' src/ --include='*.rs' | grep -v 'src/app/restore.rs'); do
  awk '/#\[cfg\(test\)\]/{exit} {print FILENAME":"FNR":"$0}' "$f"
done | grep 'Registry::load' || true)
if [ -n "$hit" ]; then
  echo "[FAIL] Registry::load 产品区第二调用点（会话恢复单源 src/app/restore.rs）:"; echo "$hit"; fails=$((fails+1))
else
  echo "[ OK ] 会话恢复适配器单源 src/app/restore.rs（Registry::load 产品区唯一调用点）"
fi

# 规则 20【单源】base64 编码单源于 base64 crate 引擎（architect 本轮 2026-12-05：
# clipboard osc52 载荷与 ezr-proxy Basic 认证的手写 RFC4648 实现双胞胎退役——
# base64 crate 本就是全包共享依赖（model/bt.rs sidecar 在用），跨 bin 单源不需要
# lib target。再出现手写字母表常量即第二实现点回归：扫描域 = 64 字符标准字母表
# 字节串字面量（判例精确形态 = 手写实现的 T 表常量；fn b64/fn b64_encode 名下的
# 委托适配器不属违规形态，不在扫描域）。行为锁定：clipboard osc52 RFC4648 向量
# 单测 + ezr-proxy b64_rfc4648_vectors 单测 + property_tests
# prop_b64_engine_round_trip_identity / prop_osc52_payload_is_standard_b64_of_text
# 双属性。）
hit=$(grep -rn 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/' src/ \
      --include='*.rs' || true)
if [ -n "$hit" ]; then
  echo "[FAIL] base64 手写字母表出现第二实现点（单源于 base64 crate STANDARD 引擎）:"; echo "$hit"; fails=$((fails+1))
else
  echo "[ OK ] base64 编码单源 base64 crate 引擎（手写实现已退役）"
fi

# 规则 25【门面纯度】src/bt/ 门面只准再导出（architect 20261220：引擎编排层下沉
# libtorrent 后，bt 模块是 libtorrent::engine 的路径保持层，不得再承载逻辑定义）
hit=$(grep -nE '^[[:space:]]*(pub[^ ]*[[:space:]]+)?(async[[:space:]]+)?fn[[:space:]]+[a-z_]+' src/bt/*.rs || true)
if [ -n "$hit" ]; then
  echo "[FAIL] src/bt/ 门面出现函数定义（只准 use 再导出）:"; echo "$hit"; fails=$((fails+1))
else
  echo "[ OK ] src/bt/ 门面零函数定义（纯再导出）"
fi

# 规则 21【下沉不可逆】BT 引擎契约类型只在 libtorrent 定义（architect 20261220：
# BtShared/BtEvt/BtConnView/BtTaskCmd/BtSpec 不得在 ezr 侧重定义或回流）
hit=$(grep -rnE '(struct[[:space:]]+BtShared|enum[[:space:]]+BtEvt|struct[[:space:]]+BtConnView|enum[[:space:]]+BtTaskCmd|struct[[:space:]]+BtSpec)[[:space:]]*[{;:]' src/ --include='*.rs' || true)
if [ -n "$hit" ]; then
  echo "[FAIL] BT 引擎契约类型在 ezr 侧重定义（应 libtorrent::engine 单源）:"; echo "$hit"; fails=$((fails+1))
else
  echo "[ OK ] BT 引擎契约类型单源于 libtorrent"
fi

# 规则 22【协议库自足】libtorrent 不引用 ezr 专属模块路径（architect 20261220：
# 协议核心只依赖自身 crate；ezr-only 的 model 子模块/config/app/ui/sentinel 出现即耦合回流）
hit=$(grep -rnE 'crate::(app|ui|sentinel|engine::supervisor|model::(config|registry|sidecar|namegen|task)::)' libtorrent/src/ --include='*.rs' || true)
if [ -n "$hit" ]; then
  echo "[FAIL] libtorrent 出现 ezr 专属模块路径引用:"; echo "$hit"; fails=$((fails+1))
else
  echo "[ OK ] libtorrent 零 ezr 专属路径（协议库自足）"
fi

# 规则 23【映射单源】BtEvt→Evt 适配唯一收口 engine/mod.rs（architect 20261220：
# 引擎事件桥是单一适配缝；其他文件解包 BtEvt 即旁路适配层）
hit=$(grep -rln 'BtEvt' src/ --include='*.rs' | grep -v '^src/engine/mod.rs$' || true)
if [ -n "$hit" ]; then
  echo "[FAIL] engine/mod.rs 之外出现 BtEvt 解包（映射必须单源 bt_evt_relay）:"; echo "$hit"; fails=$((fails+1))
else
  echo "[ OK ] BtEvt 适配单源于 engine/mod.rs"
fi

# 规则 24【展示层协议库隔离】ui 层禁入 libtorrent 导入（architect 20261221：
# 引擎编排层下沉 libtorrent 后，协议库是 ezr 的低层机制 crate；ui 只消费
# model/engine 门面再导出的纯数据视图——展示层直接 import 协议库即绕过
# 适配缝（BtEvt 映射单源规则 23 的展示侧对偶）。本轮评审实测 ui 层零命中，
# 规则化固化防漂移。扫描域 = 导入语句 + 内联 libtorrent:: 路径表达式，
# 跳过注释行（文档可提及，代码不得引用）；app 层构造 libtorrent 纯数据
# 类型（metainfo/mktorrent 建种面）属合法消费不在扫描域。依据条款：SKILL
# 「让应用策略与框架细节保持隔离」+ engineering.md「grep 级检查扫描域对齐」）
hit=$(grep -rnE '^[[:space:]]*use[[:space:]]+libtorrent|libtorrent::' src/ui/ \
      --include='*.rs' | grep -vE '^\S+:[0-9]+:[[:space:]]*//' || true)
if [ -n "$hit" ]; then
  echo "[FAIL] ui 层出现 libtorrent 协议库引用（展示层经门面消费，不触协议库）:"; echo "$hit"; fails=$((fails+1))
else
  echo "[ OK ] ui 层零 libtorrent 引用（展示层协议库隔离）"
fi

# 规则 26【机制单点】tracker 池构建单点（architect 20261224：start_tracker_pool
# 参数包结构体化后，全仓只允许 trackpool.rs 定义 + engine/mod.rs 三处调用——
# 新调用点复制 13 参调用表即漂移复活，必须经参数包扩字段而非另起调用表。
# 依据条款：SKILL「定义由高层模块拥有的窄接口」+ handoff「tracker-pool 15 参
# 调用表重复结构体化」登记裁决）
hit=$(grep -rln 'start_tracker_pool' libtorrent/src/ --include='*.rs' | grep -vE 'trackpool\.rs$|engine/mod\.rs$' || true)
if [ -n "$hit" ]; then
  echo "[FAIL] tracker 池构建出现在单点之外（须经 TrackerPoolParams+start_tracker_pool 单点）:"; echo "$hit"; fails=$((fails+1))
else
  echo "[ OK ] tracker 池构建单点（trackpool.rs 定义 + engine/mod.rs 调用）"
fi

if [ "$fails" -gt 0 ]; then
  echo "arch_check: ${fails} 条规则未过"; exit 1
fi
echo "arch_check: 全部边界规则通过"

# architect 本轮（2026-11-22）规则 1 扩域阳性对照（本轮会话实测）：
#   向 src/model/config.rs 顶部临时插入真实 use 语句 `use crate::bt::peer_id::session_peer_id;`
#   → 规则 1 扩域后命中并非零退出（model 层 bt 依赖禁令生效）；移除后全过。
#   另：修复前 model/config.rs 的 crate::bt::tracker::TrackerUrl 真实引用使扩域规则
#   即红（真阳性），随词表迁入 model/bt.rs 转绿——规则扩域与修复同轮互证。

# ---- POSITIVE-CONTROL（一次性验证记录，非运行时步骤）------------------
# 首轮交付时已做阳性对照：向 src/engine/mod.rs 临时插入
#   `fn _probe() -> crate::model::Connection { crate::model::Connection { id: 0, start: 0, end: 0, done: 0 } }`
# 规则 5 即非零退出并命中该行；向 src/main.rs 临时插入 `impl App {}` 规则 4 命中；
# 向 src/ui/mod.rs 临时插入 `use crate::engine::EngineHandle;` 规则 3 命中；
# 对照后均已移除。
# architect 第二轮新增规则 7/8 阳性对照（本轮会话实测）：
#   向 src/app/mod.rs 临时插入 `use crate::sentinel::TerminalSentinel;`
#   → 规则 7 命中并非零退出；
#   向 src/engine/mod.rs 临时插入 `fn _probe_env() -> String { std::env::var("X").unwrap_or_default() }`
#   → 规则 8 命中并非零退出；对照后均已移除。
# architect 第四轮新增规则 11 阳性对照（本轮会话实测）：
#   向 src/model/mod.rs 末尾临时追加真实 use 语句 `use tokio::sync::mpsc;`
#   → 规则 11 命中并非零退出；移除后全过。注意探针必须是真实 use 语句——
#   注释形态（`// use tokio…`）不被扫描（规则只认代码行，与判例对齐），
#   以注释探针得「零发现」是假阴性而非规则失效。零发现结论以阳性对照生效为前提（engineering.md）。
# architect v116 新增规则 12 阳性对照（本轮会话实测）：
#   向 src/ui/chart.rs 顶部临时插入真实 use 语句 `use tokio::sync::mpsc;`
#   → 规则 12 命中并非零退出；移除后全过。#[tokio::test] 属性形态不命中
#   （非 use 语句，与判例对齐）。
# architect v126 新增规则 13/14 阳性对照（本轮会话实测）：
#   向 src/app/mod.rs 顶部临时插入真实 use 语句 `use crate::ui;`
#   → 规则 13 命中并非零退出；移除后全过。
#   向 src/ui/header.rs 产品区临时插入真实赋值语句 `let _ = { app.quit = true; };`
#   → 规则 14 命中并非零退出；移除后全过。注意规则 14 扫描域是各 ui 文件
#   首个 #[cfg(test)] 之前的产品区——把探针插进测试模块（如 mod.rs 底部
#   tests 内的合法夹具播种）不命中属扫描域对齐行为，非规则失效；探针必须是
#   真实赋值/容器调用行，注释形态（`// app.quit = true`）不被扫描。
# cleaner v141 白名单扩展阳性对照（本轮会话实测）：
#   ① 向 src/ui/header.rs 产品区临时插入 `app.scroll = 3;`（裸 scroll 政策字段）
#      → 规则 14 命中并非零退出（白名单收窄后政策字段仍被护栏覆盖）；
#   ② 17 行渲染回填存量（_pos/_scrollbar/max_hscroll/max_scroll/follow/
#      help_scroll/pieces_scroll）扩展后全部收口，规则全绿；
#   对照后均已移除。
# architect 本轮（2026-11-07）规则 16 扩域 + 规则 17 阳性对照（本轮会话实测）：
#   ① 向 src/bt/mod.rs 末尾临时追加真实 use 语句 `use crate::app;`
#      → 规则 17 命中并非零退出（bt 层 app/ui 禁令生效）；
#   ② 向 src/bt/mod.rs 末尾临时追加真实 use 语句 `use ratatui::layout::Rect;`
#      → 规则 16 扩域后命中并非零退出（bt 层渲染框架禁令生效）；
#   对照后均已移除，复跑全绿。
# architect 收敛轮（2026-11-12）规则 14 白名单扩展 + 规则 18 阳性对照（本轮会话实测）：
#   ① 规则 14：白名单扩展前现状即红（list.rs:81/86 两处 v1.49/v1.52 视口自愈写
#      未登记）；扩展后全绿；政策写探针 `app.scroll = 3;` 插入 list.rs 产品区
#      → 命中并非零退出（精确字面豁免未误放政策字段）；对照后已移除。
#   ② 规则 18：向 src/ui/popups.rs 临时插入真实第二定义
#      `fn break_links(s: &str) -> String { super::text::break_links(s) }`
#      → 命中并非零退出；移除后全绿。（探针必须是 fn 定义行——注释形态不被
#      扫描，与判例对齐。）

# architect 20261221 新增规则 24 阳性对照（本轮会话实测）：
#   向 src/ui/popups.rs 末尾临时插入真实 use 语句 `use libtorrent::model::BtFileSnapshot;`
#   → 规则 24 命中并非零退出（命中行 src/ui/popups.rs:1078）；移除后全过。
#   注意扫描域同时收内联 `libtorrent::` 路径表达式并跳过注释行——注释形态探针
#   （`// use libtorrent…`）不被扫描，以注释探针得「零发现」是假阴性非规则失效。
# 同轮账目修正：原 20261205 轮「规则 20【单源】base64」与 20261220 轮「规则 20【门面
# 纯度】」编号碰撞，后者重编号为规则 25（消息文本无编号、仅注释层账目，零行为面）。

# architect 20261224 新增规则 26 阳性对照（本轮会话实测）：
#   向 libtorrent/src/engine/ 下非单点文件临时追加真实引用
#   `fn _probe_pool_single_point() { let _ = crate::engine::trackpool::start_tracker_pool; }`
#   → 规则 26 命中并非零退出；移除后复跑全过（26 条 OK）。
#   探针操作纪律：追加型探针必须先核验目标文件存在（`>>` 对不存在文件会静默
#   创建新文件，本轮曾误创建 libtorrent/src/engine/supervisor.rs 空壳——已删除，
#   还原以 git status untracked 清点为准，不凭 sed 删行行数推断）。
