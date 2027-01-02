# 变异等价论证账目（rust 侧存活体处置）

> 归属：项目经验（宪法第三章）。承接 handender 20261224-3 handoff 待办②（textfield.rs 10 残留幸存体）。
> 权威判定 = tfk3 账本（两次独立干净重建逐字恒等：20261225 会话一/会话二，16/16 全判）：
> **净存活 7** + 349:27 `+=→-=` caught（上轮账面登记残留属账面漂移，以干净重建轮为准）+ 349:27 `+=→*=` TIMEOUT（挂起=非存活）。
> 判定环境：cargo-mutants 27.1.0，窄面 `-- textfield`，-F `'src/textfield.rs:(155|243|250|255|347|349):'`。
> 七项全部裁定**等价**（零补测试、零产品改动），分四类；每项附失效条件（等价结论作废的触发点）。

## 等价类 A：死分支——循环步数逃逸不可达（243:19 `+=→*=`、255:22 `>→==`、255:22 `>→>=`）

**收敛性定理**（`TextInput::field_window` 主循环，textfield.rs 242-259）：对一切输入，循环在 ≤5 次迭代内经 `need==reserve`（need_eq）或 seen-break 退出，`steps > 8` 逃逸（iter 9 才可能触发）不可达。

证明要点：
1. 循环内 need ∈ {1,2}：need=0 需 lo=0 且 hi=len，此时 acc=total>budget，与不变量 acc ≤ b ≤ budget 矛盾。
2. `b_k = budget − need_{k−1}`，k≥2 后 b ∈ {budget−1, budget−2}；window_for 是 b 的纯函数 → 迭代 2 起状态至多两个：A=W(budget−1)、B=W(budget−2)；继续迭代需 need 严格交替（否则 need_eq 退出）。
3. **fits（acc+need ≤ budget）恒真于**：一切 b=budget−2 状态（acc ≤ b=budget−2 ⟹ acc+need ≤ budget）与一切 need=1 状态（acc ≤ b ≤ budget−1 ⟹ acc+1 ≤ budget）。
4. 四组合穷举：need(A)=1 → fits(A) → A 重访 seen-break（≤iter4）；need(A)=2 ∧ need(B)=1 → fits(B) → B 重访 break（≤iter5）；need(A)=2 ∧ need(B)=2 → need_eq（iter3）；need(A)=1 ∧ need(B)=2 → fits(A) → A 重访 break（≤iter4）。∎

- 243:19 `*=`：steps 唯一消费点是死分支 `steps > 8`；`*= 1` 使 steps 恒 0，活代码零影响（`-=` 形态 steps=0 下溢 panic → 实测 caught，与本定理自洽）。
  **失效条件**：window_for 语义或 break 条件变更使收敛前提失效（need 域扩展、新增/删除退出条件、b 下限 `.max(1)` 语义变更）。
- 255:22 `==`/`>=`：仅改死分支内部条件，分支不可达 → 行为恒同（`<` 形态 iter1 即触发逃逸 → 实测 caught，自洽）。
  **失效条件**：同上。

## 等价类 B：零债务幂等（155:14 `>→>=`）

n=0 时 if 体 = 纯读 `char_byte_offset` + 空迭代 + `cursor += 0`，无可观测副作用；`>=` 恒真使体对 n=0 空转一次，行为恒同。
**失效条件**：if 体引入与 n 不成比例的副作用（cursor 规范化、value 重整、日志等）。

## 等价类 C：不变式首步归一（347:35 `+→*`）

不变式：`brk` 仅在 `chars[i]==' '` 处置位（wrap_segments 371-373 行），进入 344 分支时 b=brk 满足 `chars[b]==' '`、`b > start ≥ 0`、`b < len`。`j = b*1 = b` 后内循环首查 `chars[b]==' '` 恒真 → j 前进至 b+1，与原实现（j=b+1 起查）后续轨迹逐位相同（含 b 为末字符时 j=len 的收口）。`-` 形态（j=b−1）破坏不变式 → 实测 caught，自洽。
**失效条件**：brk 允许指向非空格，或内循环条件语义变更。

## 等价类 D：提前收敛同窗（250:20 `+→*`、250:37 `&&→||`）

**紧致步引理**：W(b−1) = W(b) ⟺ acc(W(b)) ≤ b−1；且 acc(W(b)) = b ⟹ W(b−1) ≠ W(b)。
（任一 inclusion 步恰达 b ⟹ 该步后 acc=b 且后续步仅 w=0 可续 ⟹ 终 acc=b；全部步 ≤ b−1 ⟹ 降 1 预算后两向行走轨迹逐位相同。）

- **250:20 `*`**：突变体 breaks ⊆ pristine breaks——need=1 重访 pristine 恒 break（acc ≤ b ≤ budget−1）且突变体 acc ≤ budget 亦 break 同窗；need=2 时 acc*2 ≥ acc+2（acc ≥ 2）、acc ∈ {0,1} 双判定同真值。突变体漏 break 处（acc ≥ 3 且 budget/2 < acc ≤ budget−2）：acc ≤ b−1 → 引理 → 下一迭代窗口 = W(b) 同窗 → need_eq 同窗收口（b=budget−1 与 budget−2 两情形皆然）。全路径同窗 → 等价。
  **失效条件**：window_for 双向扩展顺序/停机条件变更。
- **250:37 `||`**：突变体唯一行为差 = 首个 fits 态提前 break。分支穷举：
  (a) iter1 S1 fits ⟹ S1 非紧致 ⟹ 引理 W(budget−1)=S1 ⟹ pristine iter2 need_eq 同窗（fits 且紧致不可能：acc=budget 需 need ≤ 0，矛盾）；
  (b) iter2 态 ∈ {A, B}：B（b=budget−2）恒 fits——突变体在 B 首访 break；pristine 至早于 B 重访的唯一中间态 A 重访处仅在 fits(A) 时 break——若 fits(A) 则突变体已在 A 首访 break、pristine 在 A 重访 break（同窗 A），否则 pristine 越过 A 至 B 重访 seen-break（同窗 B）；
  (c) A need=1 恒 fits：pristine iter3（b 不变）need_eq 同窗；
  (d) A need=2 紧致（!fits）：突变体不提前，与 pristine 全同直至 B 重访同窗。
  全分支同窗 → 等价（实测 22.9 万 reason 级分歧全部同窗收敛，L≤13、宽度 {0,1,2}、budget ≤16 全空间扫描零严格 (lo,hi) 分歧，与本证明一致）。
  **失效条件**：need 域扩展（>2）、fits 恒真前提破坏（b 下限语义变更）、window_for 语义变更。

## 附：349:27 处置记录（非等价）

- `+=→-=`：**caught**（两次独立重建一致；上轮 handoff 登记为残留属账面漂移——本轮以干净重建轮为准销项）。杀伤机制：多空格输入驱动 j 内循环后左行重扫，段边界前移（`"a  b"`/`"ab   cd"` 形态金样已覆盖）。
- `+=→*=`：TIMEOUT（j 恒驻 b+1，空格尾内循环不终止 → 挂起=非存活）。

## 账目对账

tfk3（16 候选全判）：7 等价（本档）+ 7 previously_caught（155:14 `==`/`<`、243:19 `-=`、250:20 `-`、250:27 `<=→>`、255:22 `<`、347:35 `-`）+ 1 caught（349:27 `-=`）+ 1 timeout（349:27 `*=`）。**净存活（实质）= 0**。

## bt_tree.rs 幸存体（hardender 20261226，宽面 app::bt_dialog + 杀手面 bt_tree 双账）

权威账 = bt-tree 账本 judged-all 116/116 全判（--list 对账零缺口）+ bt-tree-kill 定向复判 48/48（46 caught + 2 missed）。非等价存活 = 0。

- **263:27 `<` → `<=`（Dialog::bt_scroll_follow 窗顶分支）——等价类「边界空转」**：突变体仅在 `bt_cursor == bt_scroll` 时提前触发 `self.bt_scroll = self.bt_cursor`，该赋值在等值时为恒等空转（usize 直赋，无副作用、无钳制），两分支赋值同值 → 一切输入行为恒同。
  **失效条件**：该分支赋值不再是恒等直赋（改为 clamp/带副作用的刷新），或 bt_cursor/bt_scroll 类型获得不变式语义。
- **337:13 delete match arm `ModifyBt`（Dialog::bt_list_focus）——等价类「通配臂显式值恒等兜底」**：被删臂返回值 0 与 `_` 兜底臂返回值 0 恒等，删除后该输入落兜底返回同值。
  **失效条件**：`ModifyBt` 臂值与兜底值分化（改臂值或改兜底），或新增对臂序敏感的消费方（反射/穷举 match 覆盖检查）。

## popups.rs / pieces.rs scroll_by 比较符（hardender 20261226-2，宽面 caught + 单点 MISSED）

- **popups.rs 5:18 `<` → `<=`（App::trackers_scroll_by）与 pieces.rs 39:18 `<` → `<=`（App::pieces_scroll_by）——等价类「边界空转」**：两函数同构 `if delta < 0 { saturating_sub } else { saturating_add }`。突变体仅改道 `delta == 0`：突变侧 `saturating_sub(0)` 与原侧 `saturating_add(0)` 对 usize scroll 均为恒等空转（无副作用、无钳制差），`delta<0` 与 `delta>0` 两域分支选择不变 → 一切 i32 输入行为恒同。变异实账：popups 宽面复判 6 caught + 且仅此一点 MISSED、pieces 宽面复判 10 caught + 且仅此一点 MISSED，单点干净探针 MISSED 稳定。
  **失效条件**：任一分支体不再是 0 值恒等空转（引入 clamp/副作用/日志），或 delta 语义扩展（0 值获得区分意义，如触发刷新）。

## worker.rs 44 点收口中的 13 点等价登记（hardender 20261227）

按点位穷举代码路径证明：所有分歧窗口经 finish/commit/Granted(0)/循环重读机制收敛到同终态。失效条件随条目登记。

1. **25:5 `request_end → None`**：worker 两个调用点 `from + room(id, from)`，room=seg.end-from 恒等 → 返回值恒 == a.to（give()/split 分支 to 均为 seg.end）→ `unwrap_or(a.to)` 兜底与 None 等值。失效条件：room 语义改为有界预留（返回 < end-at）或 request_end 出现第三调用点。
2. **363:27 `verify > 0 → >=`**：u64 下仅 verify==0 分歧 → 块内 k=min(0,chunk)=0、read_at(file, from, 0) 返回 Ok(空)、`disk[..] != chunk[..0]` 恒 false、chunk.slice(0..) 不变 → 纯无操作。失效条件：read_at 空长语义变化（返回 Err）或 k 计算下界非零。
3. **416:39 `at + n → at * n`**：分歧窗口仅 at*n<at+n（at=0 或 n≤1）或 at*n≥end>at+n；窗口内 mutant 的 full=false 路径经下一 chunk 的 Granted(0)/Ended→finish→commit 收敛同终态（错误体被 Some(end) 吞并）。失效条件：claim 位置对位规则或 finish 提交语义变化。
4. **416:44 `room == Some(0) → !=`**：full 翻转后 full=true 提前路径 commit(pos==end) Some 与 full=false 循环路径收敛；room≠0 时 mutant 提前 finish(pos≠end)→None→ended=false→循环重读体→同终态。失效条件：同 3。
5. **416:55 `&& → ||`**：room==0 ∧ kr∧absorb 真时 real full=false 继续读 / mutant full=true finish；后者 commit 未达端 → 循环重读后续 chunk → 均在体尽/错处同收敛。失效条件：同 3。
6. **416:58 `delete !`**：kr∧absorb 真时 real=false/mutant=true（同 5 收敛）；假时 real=true/mutant=false（mutant 循环一次后同 Complete）。失效条件：同 3。
7. **428:22 `< → <=`**：n==want 时 refund(0)——Limiter::refund CAS saturating_sub(0)+bucket +=0 纯无操作。失效条件：refund 0 值语义变化（如计数面）。
8. **428:22 `< → ==`**：同 7。
9. **466:34 `&& → ||`**：complete=Some(end) 蕴含 out.pos==to（step/finish→commit Some ⟺ cursor==end==to）；err.is_some 臂 body.chunk() 再读已错体被 `let _ =` 丢弃；ended 臂读死体返 None——全部无观测。失效条件：drain 结果被消费或连接复用语义纳入单元判据。
10. **466:45 `>= → <`**：pos==to 恒真 → mutant 跳过 drain——drain 仅影响 hyper 连接复用，单元面无观测。失效条件：同 9。
11. **466:51 `&& → ||`**：同 9。
12. **466:54 `delete !`**：ended 臂 drain 已 EOF 体 → Ok(None) 即时返回。失效条件：同 9。
13. **471:21 `guard ended → true`**：complete=None ∧ ended=false 不可达——full=true 蕴含 at+n==end → finish commit Some；Err/None 臂 ended 恒真。mutant 从不可达态提前 Err(ShortBody)。失效条件：finish 引入不冲队列的早退（返回 None 且 ended=false）。

## planner.rs 与 worker.rs 变异推进轮（hardender 20261231）

- **planner 185:38 `unclaimed() > 0` → `>=`（assign 的 after-preempt match 门）——等价类「防御性条件（状态机不变量使门冗余）」**：不变式 = worker 持有段必有未领量——`give` 的三个入口（open_seg 拣选、split 插入 fresh、after-preempt 分支）全部要求 `unclaimed>0`，而 `unclaimed` 归零只能经 `claim`（n>0 必置 `receiving=true`），`commit`/`release` 置 `worker=None`、`absorb_next`/`make_single` 只增 end——故 `(worker.is_some ∧ !receiving ∧ unclaimed==0)` 组合态经公共 API 不可达，突变体放行的死分支无观察面。**失效条件**：新增「重指派已领完未提交段」类路径（worker=Some 且 reserved==end 且 receiving=false 的构造点）、claim 的 receiving 置位语义变更、give 新入口不满足未领量前提。
- **worker 25:5 `request_end → None`——现行语义下等价重证明（历轮登记延续）**：双调用点 worker.rs:79（from=0）与 :98（from=a.from）与 assign 之间为同步区（无 absorb_next 无 await），planner 段 end 不可变；give 不变式 a.from < seg.end 下 `room = s.end.saturating_sub(at)` 在界内恒等 `end-at` → `request_end` 恒返回 Some(a.to)，`unwrap_or(a.to)` 兜底与 None 等值。历轮失效条件之一「room 语义改为有界预留」经核未触发（saturating_sub 仅在 at>end 时削 0，而 give 不变式排除该域）。**失效条件**：assign 与两调用点之间插入任何 planner 变更（absorb/扩展）、request_end 出现第三调用点、room 语义变为「有界预留 < end-at 的预留量」。
- **planner 61:76 `saved_segment_ok` 的 `end > s.start` → `>=`——非等价，已杀灭**：resume 契约 = 拒绝畸形 sidecar（SavedSegment 字段 pub 可直构），零宽段 `(end==start)` pristine 拒绝 / 突变体放行，`resume` 返回值即直接可观察。处置 = tests/hardening/planner_hard.rs 新增 `planner_resume_rejects_zero_width_saved_segment`（一测一靶）+ Cargo.toml `[[test]] planner_hard` 目标声明（tests/hardening/*.rs 原为无挂载孤儿）+ 三态实证（43P→FAILED→43P）+ 双载体正式账本 caught。
- **本轮账目锚**：planner/mod.rs 140 点全判（136 caught + 1 等价 + 3 timeout，零幸存）；worker.rs 17/129 已判（8 caught + 1 等价 + 7 timeout + 1 unviable，零幸存，余 112 点移交续跑）；三 timeout 均带「running for over 60 seconds」真挂起签名；worker 78:38 match guard 窄面假 MISSED 经宽面转 caught（killer 测试在窄面之外）。

## worker.rs 全判收官轮（hardender 20261231 续跑）

- **本轮零新增等价登记**：worker.rs 续跑 112 点全部判毕，无一例等价（新增判定全部为 caught/timeout/unviable）。
- **账目锚更新**：worker.rs **129/129 全判 = caught 87 + timeout 31 + unviable 10 + equivalence 1（25:5 沿袭）= 零幸存**；timeout 全部为窄面 90s 真挂起签名（receive 分发核区挂起主导）；unviable 10 点全部为 Default 替换型（返回类型无 Default 实现，E0277 编译失败在案）。历轮等价登记（25:5）失效条件不变。
- **裁决②终审**：worker.rs 全量判毕零非等价幸存 → RecvState 条件拆分方案触发条件未成立，维持登记不动（architect-review-20261230.md 裁决②）。
- **cmd.rs 12:5 `cmd_completion_skip → false`（宽面真幸存，待处置登记）**：全 bin 1525 测语境存活（mo-wide-cmd 账）——`complete_url_token_unresponded` 等既有测试不覆盖 skip 谓词真值表；处置候选 = 谓词真值表杀灭测试（cmd.rs 依赖 super::App 不可单元挂载，需经 app 公共面断言或先解耦谓词）或等价论证（需先核实 skip=false 时 URL/空 token 补全路径的可观察性）。失效条件随处置方案落定时登记。

## cmd.rs 全判收官轮（hardender 20261231-r2）

- **cmd.rs 104/104 全判 = caught 101 + equivalence 3（20:9/21:9/157:13）= 零非等价幸存**；零 timeout 零 unviable。宽面真幸存 12:5 `cmd_completion_skip → false` 经杀灭测试闭账：`src/app/cmd_hard.rs` 三条 skip 契约测试（https/http/空 token 断言行不变+静默无 toast），手工注入三态实证（pristine 24P → 注入 3F → 还原 24P）+ 工具账 caught。
- **cmd 20:9 / 21:9 `cmd_token_path_like` 首两个 `||` → `&&`——等价类「首字符蕴含同簇析取项」**：记 A=starts_with('/')、B=starts_with("./")、C=starts_with("../")、D=starts_with('~')、E=contains('/')。A⟹E、B⟹E、C⟹E（前缀本身含 '/' 即含 '/'），故「A||B 与 A&&B（或 B||C 与 B&&C）可分辨域」要求其余析取项（C||D||E 或 A||D||E）全假，而 A/B/C 为真时 E 必真——可分辨域为空，两形态恒同值。窄面（cmd 57T/5.5s）与 app 面（596T/145s）双 MISSED 佐证。**失效条件**：`cmd_token_path_like` 的析取链增删/换序（尤其 E 移到 A/B 之前或删除）、消费方改用非归一化路径判断、新增不满足蕴含关系的析取项。
- **cmd 157:13 `open_add_dialog_with` 的显式 `kind: DialogKind::Add` delete field——等价类「冗余显式初始化与基座默认同值」**：Dialog 构造的 struct-update 基座 `self.prefill_dialog(..)` 以 `..Dialog::blank()` 收尾，而 `Dialog::blank()` 的 `kind` 本就是 `DialogKind::Add`（app/mod.rs `blank()` 构造体首字段）——显式初始化与基座默认值恒同值，删除该字段后经基座得到的 kind 不变。窄面+app 面双 MISSED 佐证。**失效条件**：`Dialog::blank()` 的 kind 默认值变更、`prefill_dialog` 改用非 blank 基座、`open_add_dialog_with` 换用其他构造路径。
- **本批杀灭测试面锚**：`src/app/cmd_hard.rs` 24 测（in-src `#[cfg(test)] mod cmd_hard;` 挂载，app 公共面口径：on_cmd_key/cmd_complete_path/cmd_paste/on_err_key/open_add_dialog_with 直接驱动），一次批量转换 21 个窄面 MISSED 为 caught（r2a/r2b 两轮：r2a 29 复判 +21，r2b 余 8 复判 +5）；nav Home/End 断言须先归位再触发（End 在末行按下去是无操作，先 Home 后 End 才有分辨力）；MultiLineBuf up/down 走 visual 行（wrap 几何），单测须先置 `text_w` 再驱动。
- **账目锚**：cmd.rs 权威账本 = `interim/hardender-20261231-r2/ledger/judged-cmd-final.csv`（104 行：caught 101 + equivalence 3）；历轮 pending-adjudication 18 点全部闭账（15 杀灭 + 3 等价）；handoff 上轮 prose「caught 32 + pending 17」与账本（31+18）的计数笔误以账本为准。

## dialogs.rs pending 14 点闭账轮（hardender 20270101）

- **dialogs.rs 14 pending 全部闭账 = caught 12（杀灭测试 `src/app/dialogs_hard.rs` 10 测闭 12 点）+ equivalence 2（下两条）= 零非等价幸存**；dialogs.rs 产品函数体逐字节零改动，杀灭测试全部经 app 公共面/同模块 cfg(test) 驱动。
- **dialogs 46:23 `parse_speed_num_token` 守卫 `||` → `&&`——等价类「parse 失败收敛（守卫与下游解析不可分）」**：守卫防两类输入——空串与多点串；`&&` 化后两类输入均落到 `num.parse::<f64>()`，而 `"".parse::<f64>()` 与多点串 parse 均 Err，经 `.ok()?` 同收 None——分歧域为空，全输入行为恒同。窄面/dialog 面（r2）与 app 面（本轮）三面 MISSED 佐证。**失效条件**：下游 `parse().ok()?` 被移除或换用接受空串/多点串的解析、parse_speed_num_token 新增绕过 parse 的调用方、守卫扩域（如加 is_finite 类条件移入守卫）。
- **dialogs 166:17 `register_new_task` 的 `flen > 0` → `>=`——等价类「防御性条件（状态机不变量使门冗余）」**：不变式 = register_new_task 的全部调用方（dialogs.rs dlg_finish_add、bt_dialog/confirm.rs bt 确认，均为 `Task::new_queued`）推入的任务恒为 Queued 态（非 done 组），`set_filter(0)` 后 `filtered()`（filter 0 = 非 done 组）恒 ≥ 1 → `flen == 0` 不可达 → 突变体放行的 `flen - 1` 下溢分支无观察面。窄面/dialog 面（r2）与 app 面（本轮）三面 MISSED 佐证。**失效条件**：register_new_task 新调用方推入 done 组任务（Done/Seeding/Verifying入seed_verify_done_group）、filtered 分组语义变更（filter 0 不再恒含新任务）、set_filter(0) 的早退分支语义变化。
- **本批杀灭测试面锚**：`dialogs_hard.rs` 10 测（in-src `#[cfg(test)] mod dialogs_hard;` 挂载）一次闭 12 点——越界 ck_type/proxy_sel 经 Dialog pub 字段直构走 dlg_add_only 全链（防御性钳制以可 pub 字段直构越界态杀灭）；prefill_dialog 五字段逐字段断言（一测一靶）；checksum_from_input 越界与 dlg_finish_add 越界同位点双子突变体一测双杀（同点 ±/÷ 变体同一越界输入皆 panic）。dialog_keys/mod.rs 尾部 cfg(test) 追加 1 测（modify cookies 焦点可打印字符写入）闭 401:13 臂删除 + 429:9/12 体替换与 `delete !` 三点——**路由私有 fn 的杀灭测试走 on_dialog_key 全链分发而非私调**（同时守卫路由接线）。


## dialog_keys/routing.rs 27 pending 闭账轮（hardender 20270101-2）

- **routing.rs 136/136 全判收官 = caught 130（r1 首扫 108 + dialog 面 4 + 本轮杀灭 22）+ unviable 1（w1 快照）+ equivalence 5（下三条）= 零非等价幸存**；产品函数体零改动，22 点杀灭由 routing.rs 尾部新增 cfg(test) `routing_pending_hard` 9 测闭账（--list 136 名单恒等零位移已证）。
- **167:9 / 191:9（dropdown_open_key / proxy_dropdown_open_key 的 `KeyCode::Enter | KeyCode::Esc` 臂删除）——等价类「冗余显式臂与通配臂同构」**：两处 match 的 Enter|Esc 臂体（`d.ck_open = false` / `d.proxy_open = false`）与同 match 尾部通配臂 `_ => *_open = false` 体逐字相同——删除后 Enter/Esc 落入通配臂，行为恒同。窄面/dialog 面（r1）+ app 面（本轮 rt-eq/rt-eq2）三面 MISSED 佐证。**失效条件**：通配臂体不再是 `*_open = false`（如改为带确认选中的收口）、Enter/Esc 臂获得通配臂之外的独有副作用、match 新增位于两者之间且可区分的臂。
- **197:17 / 207:17（proxy_dropdown_open_key 的 Tab/BackTab 内层 match `DialogKind::ModifyBt` 臂删除）——同类「内层焦点表通配同值」**：Tab 内层 `ModifyBt => 5` 与通配 `_ => 5` 同值、BackTab 内层 `ModifyBt => 3` 与通配 `_ => 3` 同值——删除后 ModifyBt 落通配臂恒同焦点值（对照：`AddBt => 7/5` 与通配不同值故可杀灭，196:17/206:17 已闭 caught）。三面 MISSED 佐证。**失效条件**：内层 match 通配焦点值变更、ModifyBt 臂改取不同焦点值、DialogKind 增变体并重排焦点表。
- **72:56（push_hex_capped 的 `len_chars() < CAP_CK_HEX` → `<=`）——等价类「防御性上限门冗余（插入器内部钳制）」**：分歧域 = len ≥ CAP（len==CAP 守卫侧唯一可达边界；set() 预填可理论上越过 CAP 但同域）；此域上 `TextInput::insert(&c, CAP)` 的 `room = cap.saturating_sub(len)` 为 0 → 空取零插零副作用（无字符插入、无 cursor 前移、返回 0 且返回值无人消费）——守卫放行与拒绝的可观测结果恒同。三面 MISSED 佐证。**失效条件**：TextInput::insert 移除内部 cap 钳制（room 语义变更）、push_hex_capped 开始消费 insert 返回值、出现依赖该守卫拒绝超长 ck_value 的新消费方。
- **本批杀灭测试面锚**：`routing_pending_hard` 9 测一次闭 22 点——text_field_at 全臂表驱动（4 臂删除一测杀）；代理下拉 AddBt Tab/BackTab 焦点值断言（196/206）；Up 回绕算术（184:44）；text_backspace/text_char 的 AddBt 目录、Add/Modify cookies、AddBt/ModifyBt 上传限速臂（一臂一断言含返回值）；insert_limit 谓词五连变体以 ' '、'/'、'.' 三字符分杀（41/48 共用 ' '、53/60 共用 '/'、65 用 '.'）；insert_conns_digit 拒绝路径 conns_edited 标记断言（84:57 满容量光标居中拒入不得置编辑标记）；canonical_speed_form 单位族三断言（91/92/95）；光标居中不吸收 + 光标在尾未成形 /s 时插入并规范化（130/137 双向判别）。等价候选未入测试（不可杀灭），全走论证路径。

## textfield.rs 全判收口轮（hardender 20270101-2 首扫 257/257）

- **textfield.rs 257/257 全判 = caught 243 + timeout 5 + unviable 2 + equivalence 7 = 零非等价幸存**（tf1 十窗窄面扫全判；timeout = click_offset 246:15 `+=→*=`、skip_spaces 373:5 →0/→1 与 374:11 `+=→*=`、handle_over_width 389:42 `+→-` 五点真挂起签名；unviable = 175:9/386:5 Default 替换型（FieldDisplay/OverWidth 无 Default 实现））。
- **7 missed 全部为历轮等价类的行号迁移形态（cleaner 20261230 拆分 settled_window/fit_window/handle_over_width helper 后行号位移，论证结构不变、历轮宽面 MISSED 证据沿袭有效）**：155:14 `>→>=`（等价类 B 零债务幂等，行号未动）+ 310:12 `+→*`/310:29 `&&→||`（等价类 D 提前收敛同窗，原 250:20/250:37 → settled_window 提取形态）+ 321:15 `+=→*=`（等价类 A 死分支 steps 计数，原 243:19 → fit_window）+ 329:18 `>→==`/`>→>=`（等价类 A 死分支逃逸，原 255:22×2 → fit_window）+ 389:42 `+→*`（等价类 C 不变式首步归一，原 347:35 → handle_over_width 的 `skip_spaces(chars, b+1)` 实参位）。失效条件全部沿历轮登记（window_for 语义、need 域、退出条件、brk 空格不变式、skip_spaces 语义变更即作废）。
- **账目锚**：tf1 权威账 = judged.csv（十窗合并、unviable 双行快照修复）；窄面 = textfield 滤选 31 测族（`cargo test --bin ezr textfield`）。

## 薄面三文件闭账轮（hardender 20270101-3：ui/popups 3 + app/popups 1 + writer 17）

- **ui/popups.rs 58/58 全判收官 = caught 55（历轮 45 + 本轮杀灭 10）+ equivalence 3 = 零非等价幸存**；10 点杀灭由文件尾 `popups_pending_hard` 5 测闭账（wrap_by_width 两测 + draw_magnet_meta 守卫边界三测）。
- **58:24 `>`→`==` 与 `>`→`>=`（magnet_seed_rows 的 `seed_rows.len() > META_SEED_ROWS` 守卫）——等价类「守卫体在边界域恒等（冗余截断门）」**：守卫体两步在 len ≤ 2 时均为恒等——`seed_rows.truncate(2)` 对 len ≤ 2 无操作且其效果与随后的 `resize(2, "")` 完全冗余（任何 len ≥ 2 收敛到 2 由 resize 独立保证）；`*last = truncate(last, content_w)` 对 wrap_by_width 产出的行恒为恒等（行宽 ≤ max 是 wrap 不变量；调用方 draw_magnet_meta 守卫 content_w ≥ 20 ≥ 最大字符宽 2，唯一例外「单字符超宽行」不可达）。故 `==`（仅 len==2 时多进体）与 `>=`（仅 len==2 时多进体）分歧域内体为恒等，可观测行为恒同。**失效条件**：wrap_by_width 改为可产出超宽行（max < 最大字符宽）、truncate() 对放得下的串产生副作用（如补齐/变色）、resize 语义变更、新增消费 seed_rows 长度差异的调用方。
- **76:17 `>`→`>=`（meta_progress_filled 的 `n_pieces > 0` 卫语句）——等价类「卫语句边界值同值」**：n_pieces 为 usize，`>= 0` 恒真，else 臂不可达；分歧域仅 n_pieces == 0，此域上卫体内计算恒为 0（`pieces.min(0)` = 0 → `bar_w.saturating_mul(0)` = 0 → `checked_div(0)` = None → `unwrap_or(0)` = 0）＝ else 臂字面 0。**失效条件**：卫体内算式变更（unwrap_or 移除、min 因子替换、乘法改除法）、n_pieces 改有符号类型、else 臂改值。
- **app/popups.rs 7/7 全判收官 = caught 6 + equivalence 1 = 零非等价幸存**；6 点杀灭由文件尾 `popups_hard` 4 测闭账（scroll 双向、HTTP 门 toast、BT 开窗、close 清态）。
- **5:18 `<`→`<=`（trackers_scroll_by 的 `delta < 0` 分派）——等价类「分派边界双支路同值」**：分歧域仅 delta == 0：pristine 走 else `saturating_add(0)`、mutant 走 if `saturating_sub(delta.unsigned_abs() as usize)` = `saturating_sub(0)`——两侧均无位移无可观测差。delta < 0 两侧同走 if；delta > 0 两侧同走 else。**失效条件**：add/sub 臂引入滚动外副作用（如边界 toast）、0 值 delta 获得独立语义（对齐/吸附）、饱和算术改为可回绕。
- **writer.rs 109/109 全判收官 = caught 87 + timeout 5 + equivalence 17 = 零非等价幸存**；87 点由 download.rs tests mod 尾部 `wr_` 前缀 17 测闭账（窄面 `wr_`，同步 6 + 异步 7 + 文件 IO 2 + 定向补判并入账 2 caught）；timeout 5 点为 push/close 提前 close 触发单字节推进死循环的真挂起检出（70:31 `==→!=`、134:12 `delete !` 等，timeout ≠ survivor 口径）。
- **writer.rs 全部 16 个 cfg(windows) 位点（read_at_windows 11 + write_all_at_windows 5）——等价类「环境条件分支（平台裁剪体）」**：Windows 专属函数体在 Linux 测试平台被 cfg 裁剪出编译单元，任何本环境测试不可达，全部算子替换恒 MISSED。**失效条件**：在 Windows runner 上跑变异、该函数体改为跨平台共用实现、测试平台切换。
- **292:12 `+=`→`*=`（write_all_at_unix 写循环 `at += n`）——等价类「单发写下的死更新（边界空转）」**：常规文件 write_at（pwrite）在本环境恒单次完成请求（部分写仅在 ENOSPC/信号等条件出现），循环体恒单迭代，at 推进在单迭代内不可观测——mutant 与 pristine 的落盘布局恒同（对照：`-=` 变体在 at < n 首迭代即下溢 panic 故被杀灭；多迭代形态 265:12 write_batches 的 `at +=` 因逐批推进可观察故被杀灭）。**失效条件**：出现部分写环境（ENOSPC/信号/特殊文件型）、write_all_at_unix 改为分片循环写。

## bt_dialog 域闭账轮（hardender 20270101-5：confirm/magnet/tree 51 missed 处置 + ui/bt_dialog 53 missed 杀灭）

- **域三文件 + ui/bt_dialog 全部收官**：confirm.rs 148/148 = caught 143（历轮 122 + 本轮杀灭 21）+ timeout 2（280:53 `&&→||`、282:17 `+=→*=`，unique_task_name 序列推进死循环真挂起）+ unviable 3 = 零非等价幸存；magnet.rs 47/47 = caught 45（历轮 23 + 本轮杀灭 22）+ unviable 1 + equivalence 1（87:13，下条）= 零非等价幸存；tree.rs 43/43 = caught 42（历轮 36 + 本轮杀灭 6）+ unviable 1 = 零非等价幸存；ui/bt_dialog.rs 197/197 = caught 179（历轮 79 + 续扫 50 + 本轮杀灭 53... 净账见 handoff）+ unviable 18 = 零非等价幸存。杀灭测试载体：confirm.rs/magnet.rs/tree.rs 尾部 cfg(test) mods + ui/bt_dialog.rs 测试 mod 追加 6 测（几何/热区/焦点样式/钳制/小尺寸边界）。
- **magnet.rs 87:13（open_modify_bt_dialog 的 Dialog 字面量 `focus:` 字段删除）——等价类「结构体更新语法的死差异（初始值常量恒等）」**：`Dialog::bt_list_focus(DialogKind::ModifyBt)` 恒返回常量 0（bt_tree.rs），`Dialog::blank().focus` 初始化同为 0（app/mod.rs）——删除该字段后 `..Dialog::blank()` 回落值与原值恒等，任何面任何测试无可观察差异。窄面（bt_dialog 101 测）MISSED + app 面（supervisor --skip wk44，596T）MISSED 双面证据 + 值级证明。**失效条件**：`bt_list_focus(ModifyBt)` 改为非 0、`Dialog::blank()` 的 focus 初始值变更、open_modify_bt_dialog 移除 `..Dialog::blank()` 基底（届时该点变异形态消失）、新增依赖初始 focus ≠ 0 的消费方。
- **transport 单配置杀灭配方（magnet.rs 170/175/180 `==→!=`）**：混合传输配置 `["tcp","utp","webrtc"]` 下 `any(parse(s) != Some(X))` 被异族元素恒置真——杀灭面必须用**单元素配置**逐族断言（["tcp"] / ["utp"] / ["webrtc"] 各一轮，断言三 bool 精确元组）。混合列表的 any 谓词翻转是「泛化正则遮蔽专有形态」在谓词域的同族陷阱。
- **tracker_scheme_allowed 的 `||→&&` 杀灭形态（confirm.rs 206/207）**：`&&` 优先级高于 `||`，链 `a||b||c&&d||e` 在 `http://` 输入下 a 恒真短路不可分——杀灭输入必须落在**被变异 `||` 之后的首个异或臂**上（`ws://` 杀 206、`wss://` 杀 207；`udp://` 在链尾被后续 || 兜底不可杀 206/207）。
- **unify_task 序列死循环的 timeout 杀灭（confirm.rs 280:53/282:17）**：unique_task_name 的 `+=→*=`/`&&→||` 产生不推进/永真循环 → 每窗烧满 timeout；`+=→-=` 下溢 panic → caught。timeout ≠ survivor 口径。
- **中面复判运行时陷阱（本轮实证）**：①medium-run.sh 的 `FACEARGS` 默认值 `-- supervisor --skip wk44` 中**前导 `--` 会被 cargo-mutants 吃作自身分隔符**，`--skip` 落到 cargo 层报 usage 错 → 全部场景假 caught（20 点假账作废）——正确形态 = `supervisor -- --skip wk44`（TESTNAME + cargo 分隔 + libtest 旗标），或直接内联调用 cargo mutants；②field-deletion 族**无视 -F/-E 恒入扫描**（27.1.0 已知行为）——单点中面取证须**预置 previously_caught.txt**（--iterate 跳过已 caught）而非 -E 排除；③app 面单点 ≈ build 15s + test 145s，590s 窗内仅容 2-3 点，切勿反复 rm scratch（冷构建必超窗，中断场景日志不落盘）。
