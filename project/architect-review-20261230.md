# 架构评审与裁决报告（architect 20261230）

> 会话：six-pack-architect-20261230。上游交接 = cleaner 20261230-r4 handoff。
> 本报告为四阶段架构评审结论 + 三项裁决收口 + 属性测试覆盖评估的评审产物，
> 供 cleaner/hardender 兑现合并吸收；验证证据与移交建议在 `project/handoff.md`。

## 一、四阶段架构评审（结论 + 清单 + 改进动作）

### 阶段 1：UI/核心分离

- **现状评估**：分离成立。arch_check 规则 3/11/12/13/16/24/26 全绿（ui 零 engine 直引、
  model 零异步/HTTP、ui 零 IO 框架导入、app 零 ui 依赖、机制层零渲染框架、ui 零 libtorrent、
  tracker 池单点）；核心行为可在无 UI/IO 下测试——engine/planner/model 纯逻辑单测与属性测试
  全量跑于 `cargo test --bin ezr`（1525P/0F），无 UI/IO 参与。
- **违规清单**：无。
- **改进动作**：无（基线保持）。

### 阶段 2：依赖规则

- **现状评估**：分层方向实测（`use crate::` 分布）：ui→app/model/ui 内层共通件（scrollbar/
  textfield/multiline，app 与 ui 双消费的既定放置）、app→model/engine/bt、engine→model/bt
  （1 处，门面契约）、model→∅；bt（libtorrent crate）零 ezr 反向引用。arch_check 规则
  1/2/20/21/22/23/25 全绿；engine↔bt 双向类型引用为受护栏的协调枢纽（BtEvt 单源映射），
  非依赖环。
- **违规清单**：无。
- **改进动作**：无。

### 阶段 3：信息隐藏与封装

- **现状评估**：门面窄接口成立——engine/mod.rs re-export 10 处（其中 6 处 cfg(test) 门控）、
  bt/mod.rs 3 处（纯再导出，规则 22 锁死）、supervisor/mod.rs 3 处；实现子模块私有
  （规则 9/15）；意外公共 API 扫描无发现（model 层 pub fn 为其对外契约面，属分层预期）。
  低层数据形态无泄漏（Connection 纯数据视图下沉 model，规则 5/26 锁死）。
- **违规清单**：无。
- **改进动作**：无。

### 阶段 4：局部代码质量对架构清晰度的影响

- **现状评估**：CRAP 正本（interim/cleaner-20261230-r4）ACTIONABLE_COUNT=2、REG=4，
  comp≤6 低覆盖项属环境边界登记口径；全库最大 comp=22（multiline.rs:22，REG(cov=1) 本征）。
  命名/控制流抽样（worker 接收循环、planner 申领、dialog_keys 路由、cmd 补全）无边界模糊；
  测试区与产品区划界清晰（大文件产品区占比 32%–44%）。
- **违规清单**：无新增（登记口径项见裁决 ②③）。
- **改进动作**：属性测试补缺完成（见第四节）；三项裁决收口（见第二节）。

**评审总结论**：26 条自动化边界规则全绿，四阶段均无违规形态；本轮无新的架构改进改造面，
产出为三项裁决 + 属性测试补缺（零产品代码改动）。

## 二、三项裁决收口

### 裁决 ①：request_end comp=95 拆分方案（沿袭账目）

- **裁决：账目销案（载体已不存在，无可拆分对象）。**
- **证据**：现行树 `request_end` 为 4 行 comp=1 函数（engine/supervisor/download/worker.rs:24，
  room 查询 + 闭区间封口）；r4 CRAP 正本全库最大 comp=22（multiline.rs:22 REG），无任何
  comp=95 载体；interim 各轮正本（cleaner-20261230/r2/r3/r4、QA-20261229）均无 comp=95 行。
  该账目所指的高复杂度载体已在 r2/r3 的分发核 helper 化（六 helper）与 download/ 子模块化
  （flow/headers/pace/stop/validate/worker/writer）中被消化，handoff 引用为陈旧沿袭。
- **可执行结论**：后续 handoff 不再引用「request_end comp=95」待裁决项；ACTIONABLE_COUNT
  口径（comp≥7 且 cov<1）只余 worker receive 分发核 2 段（裁决 ②）。

### 裁决 ②：worker receive 分发核 2 段（worker.rs:590 comp14 cov0.912、worker.rs:510 comp13 cov0.938）

- **裁决：登记不动（本征形态），附条件拆分方案移交 hardender。**
- **理由**：receive 是 per-chunk 状态机分发核——recv_gate select（Skip/Quota/Ep/Stop/Chunk
  五臂）× pay_for_chunk select（Quota/Stop/Paid 三臂）× 分块结果 match（chunk/Err/EOF 三臂）
  × 终态簿记（finish/complete/ended）的 comp=分支数本征，r3 已提取六 helper 后残余即核心
  分派面。继续拆分只有两条路：13 参级 helper（clippy too_many_arguments 门槛 4，参数链
  膨胀）或状态束结构体（Writer+pace+verify+checked+body+quota_rx 六件捆扎）——后者属
  SKILL「改造裁决边界」明示的不安全类：状态跨模块漂移、取消/finish 语义风险。覆盖率已
  0.912/0.938，CRAP 14.13/13.04，收益（CRAP 降 2 项）远低于风险（对取消/限速/改道语义
  的回归面）。
- **条件拆分方案（备案，供 hardender 兑现）**：仅当 hardender 全量变异在 worker.rs 出现
  幸存突变体时，针对 receive 的 `Ok(Some(chunk))` 臂（约 60 行）提取
  `receive_chunk_arm(RecvState, chunk) -> Control` helper：`RecvState` 捆扎
  （hub, id, body, quota_rx, out, pace, verify, checked）六件状态，`Control` 枚举
  （Continue/Lost/Cancelled/Slow/FileChanged/Io）承载臂出口；改造前先补锁定当前行为的
  定向回归（bt_dialog/supervisor/wk 面 + FullPipeline），两步各自全绿。无幸存体则维持登记。

### 裁决 ③：变异点 >100 十三文件的模块边界

- **总裁决：十三文件全部登记不拆，无一存在「混杂无关行为、模糊技术边界」违规形态；
  变异点计数 = 行数 × 算术密度的既定口径（rust.md），不是边界违规信号。**
- **证据**：本轮 `cargo mutants --list` 全量复扫，十三文件点数与 r3 正本逐文件恒等
  （mouse 265 / textfield 257 / app-bt_dialog 238 / ui-bt_dialog 197 / popups 168 /
  download 156 / dialogs 154 / tick 141 / planner 140 / dialog_keys 138 / worker 129 /
  writer 109 / cmd 104，无漂移）；产品/测试区划界实测见下表。
- **逐文件裁决**：

| 文件 | 行数 | 产品区 | 变异点 | 裁决 | 要点 |
|---|---|---|---|---|---|
| app/mouse.rs | 2395 | L1–903 | 265 | 不拆 | 单一职责（指针事件分派）；测试区 62%；分派臂×可点面=本征分支 |
| textfield.rs | 1024 | 全 | 257 | 不拆 | 内聚纯逻辑（编辑+几何+宽字）；点数≈算术密度；等价账已在账 |
| app/bt_dialog.rs | 3295 | L1–1050 | 238 | 不拆（缝合线备案） | 68% 测试区；产品区 BT 对话框域内聚（magnet/树/确认链同域） |
| ui/bt_dialog.rs | 1036 | 全 | 197 | 不拆 | r4 已收 BtFieldCtx 参数链；渲染几何内聚 |
| ui/popups.rs | 1135 | 全 | 168 | 不拆（缝合线备案） | 弹窗家族内聚（每弹窗一叶 draw fn） |
| supervisor/download.rs | 2302 | 全 | 156 | 不拆 | 拆分已发生：download/ 子模块七件已存在 |
| app/dialogs.rs | 1590 | L1–534 | 154 | 不拆 | 产品区 534 行内聚（校验/限速解析/开关）；66% 测试区 |
| app/engine/tick.rs | 1280 | L1–559 | 141 | 不拆 | 单一职责 tick 推进；56% 测试区 |
| engine/planner/mod.rs | 342 | 全 | 140 | 不拆 | 算术密度全库最高（0.41 点/行）；纯函数核心，属性测试已守护 |
| app/dialog_keys/mod.rs | 1684 | L1–449 | 138 | 不拆 | 已有 routing 子模块；键路由单一职责 |
| download/worker.rs | 633 | 全 | 129 | 不拆 | 同裁决 ② |
| download/writer.rs | — | 全 | 109 | 不拆 | 写流水线内聚 |
| app/cmd.rs | 677 | L1–358 | 104 | 不拆 | 命令窗口内聚（补全+分派）；73% 测试区 |

- **缝合线方案（条件性备案，非现行动作）**：①app/bt_dialog.rs——若下一 coder 轮功能面
  触及 BT 对话框域，先按「机械分模块」把三个 impl App 块与 helper 切到 `app/bt_dialog/`
  目录（magnet.rs / tree.rs / confirm.rs 三缝），每刀 `cargo build` + 全量测试两步各自
  全绿（rust.md 拆大文件纪律）；②ui/popups.rs——trackers 窗口 sticky 三行区块可独立
  `ui/trackers_win.rs`。两者均为零当前收益的组织性优化，仅在对应文件被功能面触及或
  hardender 需要更细 `--file` 分块时执行。

## 三、合并吸收建议（移交 cleaner/hardender）

1. **cleaner**：无需第五轮动作——余量全部为登记口径项（本报告裁决 ②③ + 环境边界类
   沿袭），无新 ACTIONABLE 面。
2. **hardender**：全量变异按十三文件登记口径推进；worker.rs 幸存体触发裁决 ② 的
   RecvState 条件拆分方案；变异点分块可用 `--file` 按文件独立跑，无需先做模块拆分。
3. **specifier/coder（未来轮）**：触及 app/bt_dialog.rs 或 ui/popups.rs 的功能面时，
   先按缝合线备案机械分模块，再实现。

## 四、属性测试支持（覆盖评估 + 补缺）

- **评估**：既有 33 个 proptest! 块覆盖 70 条属性（config/sidecar/registry/planner/slots/
  speed/throttle/digest/endpoint/pieces/text 几何/对话框输入矩阵等），对账隔离纪律（独立
  模块、独立命令 `cargo test --bin ezr property_tests::`、独立计数）已确立。
- **唯一缺口**：`MultiLineBuf`（src/multiline.rs，907 行纯逻辑，13 条单测）零属性覆盖。
- **补缺（本轮落地）**：新增 13 条属性（同文件 property_tests.rs 追加，零产品改动）——
  set_text 往返、编辑流不变量（总量 Δ∈{0,±1}/行数上限/row 与光标恒界内）、up/down 视觉行
  单调收敛、nowrap/wrap 点击↔cursor_visual 互逆、段首/段尾精确落点、wrap_rows 分段
  划分（接续/无重叠/段间仅断行空格/末段收行尾）、cursor_visual 界内、滚动钳制与往返
  （y/x 双轴）、trim_lines oracle、行数上限 64 钳制、控制字符净化。
- **属性测试新发现（characterization，登记 notes/testing.md）**：
  1. 净化域 = `char::is_control()` 全集——含 C1 控制区 U+0080–U+009F（不止 ASCII 控制符），
     属性测试策略域必须排除 C1，否则 set_text/text 往返属性假红；
  2. wrap 分段的段间被丢弃字符恒为断行空格（skip_spaces 只跳 ' '，NBSP 不跳）；
  3. 零宽字符（VS/ZWSP 等）点击落点跳过零宽簇（中点宽 0 → 零宽字符前位置不可点击到达，
     cursor_visual↔click 互逆仅在无零宽字符域成立）。
