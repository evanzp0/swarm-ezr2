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
