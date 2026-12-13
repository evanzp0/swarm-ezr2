# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/hardender（20261212-2 遗留清理轮）——mouse.rs 232 全量复验 + download.rs 152 全判定收官 + 21 条加固测试 + 度量三恒等；非等价存活率 0，本角色域欠账清零（CHAT 已详述）**
> 路径：specifier（20261210 遗留清理轮）✓ → coder ✓ → cleaner（20261211）✓ → architect（20261211）✓ → hardender（20261211 六文件消费面）✓ → hardender（20261212 mouse 战役）✓ → **hardender（本轮，20261212-2 收官）✓** → QA → Done
> 会话：hardender-20261212-2-遗留清理（上游交接 = handoff.md 历史总账；操作者 chat 指令：清理本角色可处理的遗留待办、串行前台、自主决策不留待办遗留、完成后 bin/swarm complete 并交付产物）
> 环境：**RUSTUP_TOOLCHAIN=nightly-2026-12-07**（rustc 1.102.0-nightly d25cb0721，TUNA dist 钉版装机；aliyun 最快但无 dated nightly 清单）；cargo-mutants 27.1.0 / cargo-llvm-cov 0.9.4 / cargo-nextest 0.9.152（rsproxy sparse 源装）；PMD 7.30.0（ghfast.top 断点续传，`.tools/pmd-bin-7.30.0`，cpd 参数 `--dir`）；rust-lld 桥接 `~/.local/bin/ld.lld` + `~/.cargo/config.toml` rustflags `linker-features=+lld`；cargo registry rsproxy sparse；stable 工具链已卸载（全链钉版 nightly）。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 MDM 移植 + BT 引擎 + TUI）。需求权威 = `mission.md`（v1.73）+ `mission/phase-01.md` + `phase-02.md` + `phase-05.md`；**ezr 不做旧版本兼容（操作者钦定沿袭）**。
- 前轮链条：specifier → coder → cleaner → architect → hardender（20261209）→ QA 全绿 → 20261210-11 遗留清理轮（specifier/coder/cleaner/architect/hardender）五连 → hardender（20261211 六文件消费面）→ hardender（20261212 mouse 战役 + 软 Gherkin 收口）。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| （历轮至 QA 终验） | 规格三层 + 产品端全量实现 + MDM 引擎移植 + 加固测试族 | 已交付（历轮 handoff 归档） | QA 终验全绿（历轮归档） |
| specifier～architect（20261210-11 清理轮） | D108/D114/D118 实现 + flow.rs 清理 + 属性测试 94 + 文档计数修正 | 已交付 | bin 1537P + g_live 1101P + CRAP 104 + CPD 261 + mutants 7142 |
| hardender（20261211 六文件消费面） | 23 条 *_hard 加固测试 + 四文件全判定 + mouse/download 部分判定 | 已交付 | bin 1560P + g_live 1124P |
| hardender（20261212 mouse 战役） | mouse_hard 38 测 + BtTrackersH 缺陷修复 + 软 Gherkin 22 feature 收口 + 度量恒等 | 已交付 | bin 1598P + g_live 1162P + 软 Gherkin 1170/0 + CRAP 103 + CPD 261 |
| **hardender（本轮，20261212-2 收官）** | ①mouse.rs 232 全量复验（230 真杀 + 1 等价 + 1 unviable）②download.rs 152 全判定（域内 132 全杀）③21 条加固测试（mouse_hard 20 + download 1）④multiline 死包装 scroll_x_by 清除⑤CRAP 103 / CPD 261 恒等⑥共享 target 碰撞污染发现与健全配置协议⑦notes 三文件沉淀 | 已交付 | bin **1619P** + g_live **1183P** + fixture 46P + g_main 2P + g_proxy 1P + clippy 0 + fmt 0 + arch 全绿 + **非等价存活率 0（两文件）** |

### 遗留受限项（当前有效）
- **本角色域欠账清零**：mouse.rs 尾域复验（105 keep + 58 域）与 download.rs 99 待判全部收口，无剩余本角色待办。
- **沿袭登记（非待办）**：ezr-proxy handle_socks5 写误臂 4 行（cov 地板 0.962）；demo 955 存活（原型夹具范围裁决，回补触发 = demo 契约升级为交付物）；QA-01-01 偶发时序 flake（三连协议在案）；QA-AB-07 磁力链（D53 phase-03 计划内缓办）；QA-BE 族 7 项 S（沿袭登记）。
- **新增复发 flake 登记**：`tests::mutation::mut_norange_first_range_200_answer_emits_toast_then_fallback_completes` 负载下偶发假红（本轮 4 次/~30 批 ≈13%，单跑恒绿三证据齐）；假红方向 = 阻断 cargo-mutants 基线批次（整批不测、无账目污染），重试协议照旧。
- **越界观察维持登记（操作者裁决项）**：ezr-demo normalize_cookies 注释漂移（workspace 边界外，修订需操作者显式授权）。
- 本轮无 blocked 事项。

### 实现定义值登记（累计覆盖为最新全量）
- **D83–D119 沿袭全部有效**（退役态逐条见 phase-05 §11/phase-01 D 表原文）；hardender 不改 mission、本轮无新增实现定义值。

## 二、当前产出情况

### 本会话产物清单
1. **project/ezr/src/app/mouse_hard.rs（+20 测，58 测全绿）**：mouse.rs 43 个处置位点的确定性杀手测试——滚轮方向（cookies/trackers 区上滚回退）、btbtn 全选（部分选中态驱动，破种子全选平凡恒真）、btfile 焦点路由（AddBt→2）、复选框几何（depth-1 窗外展开 + x=3 破 2×2≡2+2 巧合 + 窗右界外展开）、字段 kind 路由（ck-Modify=2 / proxy-{Modify,AddBt,ModifyBt}、seq-ModifyBt=5）、矩形命中边界（btfile/字段/conns/list 四区界外 1 列/行不命中）、pointer_in 边界（close 臂 vs 点外收起臂经 proxy_open 第三态分离）、主滚动条 Drag 臂、footer flash 未来窗、conns 滚轮步进（+→* 破巧合并）、footer 抬起行界、tracker 区行界/行偏移、cookie 区行偏移；另提取 `btbtn_dialog_app`/`btfile_row_app` setup helpers（DRY 归零 2 组新增克隆，双侧重构 5 既有测试）。
2. **project/ezr/src/engine/supervisor/download.rs（+1 测）**：`save_state_meta_only_change_persists_without_due`——非 due 路径元数据单字段变化即时持久化断言（validators / content_type 两用例），三态实证（pristine PASS → 手工注入 461:55 突变 FAIL → 恢复 PASS）后正式收编 461 三 mutant。
3. **project/ezr/src/multiline.rs（产品死代码清除，−4 行）**：`scroll_x_by` 死包装删除（上轮 BtTrackersH 修复后产品调用面归零、clippy dead_code 破基线）+ 两处自身测试调用迁移为等价 `scroll_by_x`。产品行为面零改动。
4. **变异判定收官**：mouse.rs 232（主战役 188 + unviable 1 + 处置 43 全捕 = 230 真杀 + 535:25 等价）；download.rs 152（域内 132：主战役 73 + 处置 59 全捕；域外 20 沿上游账）。**535:25 登记等价**（btfile list_focus 的 ModifyBt 显式臂值恒等于兜底 `_ => 0`；负载批次 flaky-catch 假阳性，j=1 solo 定向复跑 missed 实证；失效条件 = ModifyBt 的 list_focus 与兜底值分化）。
5. **滤选面勘误与健全配置协议**：`supervisor::tests` 子串不命中 `engine::supervisor::download::tests`（17 测）→ download 判据面改 `supervisor::`（79 测）；**j=2 + 共享 CARGO_TARGET_DIR 的跨 worker 二进制路径碰撞**（同 metadata-hash 路径互写）作废缺陷期判定并重建（详见 notes testing.md 20261212-2 节）。
6. **度量恒等**：CRAP 直采管线（qa/runners/crap_calc.py）→ **ACTIONABLE_COUNT=103 精确恒等**，行覆盖 96.1%（+0.3pp = 新测试自身行，先例同型）；PMD CPD 7.30.0 → **261 组精确恒等**（新测试 2 组样板克隆 helper 提取归零后复扫；阳性对照 ≥70 token）。
7. **未改动**：mouse.rs / features / mission.md / QA 套件 / ezr-demo；产品行为面零改动（pristine cmp 证仅 2 测试文件差异）。

### 验证证据
| 验证项 | 结果 | 命令（cwd = swarm 根，可复现） |
|---|---|---|
| bin 全量单测 | **1619P/0F**（1598 + 21 恰合） | `cd project/ezr && cargo test --bin ezr`（414s） |
| g_live 挂载套件 | **1183P/0F**（1162 + 21 双树同增量） | `cargo test --test hardening_g_live`（281s） |
| fixture / g_main / g_proxy | 46P / 2P / 1P（恒等） | `cargo test --bin ezr-fixture --test hardening_g_main --test hardening_g_proxy` |
| clippy / fmt / 架构 | 0 警告 / 0 diff / 全绿 | `cargo clippy --all-targets`、`cargo fmt -- --check`、`bash scripts/arch_check.sh` |
| mouse 变异 | 230 真杀 + 1 等价 + 1 unviable / 232 | 主战役：`cargo mutants -f src/app/mouse.rs -t 200 --cargo-arg=--bin --cargo-arg=ezr --test-tool nextest -j 2 --no-shuffle --iterate -o <work> -- mouse mouse_hard ui:: mutation:: dialog`；处置：同命令 + `-F 'mouse\.rs:(399\|410\|508\|527\|529\|534\|535\|547\|549\|563\|568\|569\|570\|575\|592\|595\|600\|602\|677\|707\|771\|793\|794\|799\|814\|831\|847):'` |
| download 变异 | 152 全判定 / 152 | 主战役：`cargo mutants -f src/engine/supervisor/download.rs -F 'download\.rs:(14[3-9]\|1[5-7][0-9]\|18[0-3]\|18[5-9]\|19[0-9]\|[2-7][0-9][0-9]\|8[0-5][0-9]\|86[0-2]):' … -- supervisor::`；处置宽面：`… -- supervisor:: mutation:: g_v147:: g_slots:: g_appcore::` |
| CRAP | **ACTIONABLE_COUNT=103 恒等**（行覆盖 96.1%） | 七步直采管线见 notes testing.md 20261212 节：插桩构建 → 直跑 `--skip property_tests`（1525P）→ profdata merge → lcov export（registry 过滤）→ SF 域过滤 → `python3 project/qa/runners/crap_calc.py <lcov> project/ezr` |
| DRY | **CPD 261 组恒等** | `.tools/pmd-bin-7.30.0/bin/pmd cpd --dir project/ezr/src --language rust --minimum-tokens 70 --format text`（阳性对照 ≥70 token 先行） |

### 交接四要素
1. **本地验证命令清单（按序）**：①`cargo clippy --all-targets` ②`cargo fmt -- --check` ③`bash scripts/arch_check.sh` ④**加固套件入口**：`cargo test --bin ezr -- mouse_hard`（58 测）⑤`cargo test --bin ezr`（1619）⑥`cargo test --test hardening_g_live`（1183）⑦`cargo test --bin ezr-fixture --test hardening_g_main --test hardening_g_proxy` ⑧CRAP/DRY（见表）。**变异复现面**：mouse/download 主战役与处置命令见上表（j=2 无共享 CARGO_TARGET_DIR；download 面必为 `supervisor::` 非 `supervisor::tests`，勘误见 notes）。
2. **会话运行时产物**：`.work/tmp/mut-mouse2`（mouse 主战役账目）、`.work/tmp/mut-dl`（download 主战役）、`.work/tmp/mut-dlw`/`mut-dlw2`（download 宽面处置 + 稳定性复验）、`.work/tmp/mut-mouse-final`（mouse 处置收官账）、`.work/tmp/mut-535`（535:25 solo 等价实证）、`.work/tmp/ezr-crap-f2.lcov`（CRAP 输入）、`.work/tmp/cpd-real2.txt`（CPD 输出）、`.work/tmp/pristine/`（pristine 备份）；complete 后随会话清除，复现 = 上表命令重跑。
3. **feature 注释块与差分复用**：本轮 features/ 零触碰（软 Gherkin 未重跑，20261212 收口账 Total 1170 / Killed 1170 / Survived 0 / Errors 0 / Filtered 17 沿袭有效——产品行为面与 feature 双零改动，pristine cmp 证）；历轮 stamp/manifest 注意事项（feature_path 沙箱绝对路径、跨沙箱全量执行形态、强制重跑 = 删 stamp 块）见上一轮 handoff 归档与 notes testing.md 20261212 节。
4. **等价突变体清单及失效条件（28 个，沿袭 27 + 新增 1）**：scrollbar（11）/ textfield（4）/ dialogs（5）/ multiline（0）逐条失效条件见历轮 handoff 归档与 notes 1276 等价四则；**新增 535:25**（mouse.rs btfile list_focus 的 ModifyBt 显式臂值恒等于兜底 `_ => 0`，删除臂语义恒同；失效条件 = ModifyBt 的 list_focus 与兜底值分化，如未来改为 1/2——分化时该臂成为真分支须补 focus 断言测试）。mouse 433:56 等价已随上轮缺陷修复消灭；本轮 230 真杀位点无新增等价。

### 对账口径
- bin 1598 → 1619（+21 = mouse_hard 20 + download 1，双树同增量：g_live 1162 → 1183 +21）；fixture/g_main/g_proxy 恒等。
- 产品行为面改动 = 零（multiline 死包装删除为 dead-code 清除，无行为差；pristine cmp 证差异仅 mouse_hard.rs / download.rs 两测试文件）。
- mutants 全树清单 7137 恒等（scroll_x_by 删除 −1 已计入：7138 → 7137；#[cfg(test)] 测试代码不入清单）；mouse.rs 232 恒等、download.rs 152 恒等。
- CRAP 103 恒等（新测试全覆盖 cov=1 不进 ACTIONABLE；行覆盖 95.8% → 96.1% 为新测试自身 DA 行，与 20261212 轮 +273 行先例同型）；CPD 261 恒等（新测试 2 组克隆 helper 提取归零后复扫）。
- 软 Gherkin 22 feature 收口账 1170+17/0/0 沿袭（零改动轮不重跑，复现口径见 notes testing.md 20261212 节四件套契约）。

### 待办与待批（未决项）
- 无本角色待办。待批项沿袭：ezr-demo normalize_cookies 注释漂移（操作者裁决项）。
- 变异吞吐与判定纪律（碰撞污染协议、-E 切出、磁盘水位）已沉淀 notes，后续 hardender 轮按 notes testing.md 20261212-2 节执行。

### 移交建议
- **下一角色 = six-pack/QA**（宪法建议链）：本轮产品行为面零改动、+21 测试全绿双树同增量，QA 电池全量复跑验收即可；mouse/download 变异欠账已清零，QA 验收面（bin 1619 + g_live 1183）就绪。
- 若操作者选择再续 hardender：无已知欠账；新轮开工按 notes 环境节重建沙箱（~15 分钟）后先跑基线对账。

By hardender.
