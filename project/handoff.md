# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/architect（20261211 遗留清理轮）——架构评审与遗留裁决完成，待 hardender（可选）/QA**
> 路径：specifier（20261210 遗留清理轮）✓ → coder（20261210 遗留清理实现轮）✓ → cleaner（20261211 遗留清理轮）✓ → **architect（本轮）✓** →（hardender 可选，按需显式 begin）→ QA → Done
> 会话：architect-20261211-leftover-cleanup（上游交接 = handoff.md 历史总账；操作者 chat 指令：执行 six-pack/architect 清理本角色可处理的遗留和待办，自主决策不应有待办遗留，串行前台；完成后 bin/swarm complete）
> 环境：**RUSTUP_TOOLCHAIN=nightly-2026-12-07**（rustc 1.102.0-nightly d25cb0721，USTC dist 镜像钉版装机，与上游精确对齐）；cargo-llvm-cov 0.9.4 / cargo-mutants 27.1.0（rsproxy sparse 源 cargo install）；PMD 7.30.0（ghfast.top 镜像，`.tools/pmd-bin-7.30.0`）；rust-lld 桥接 `~/.local/bin/ld.lld`；RAG 索引 `.work/rag` 本会话重建（228 文件/2302 分块）；APS 与 QA 依赖未重建（architect 按 SKILL 忽略 QA 套件，本轮未运行）。

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器（HTTP 动态分段引擎 MDM 移植 + BT 引擎 + TUI）。需求权威 = `mission.md`（v1.73）+ `mission/phase-01.md` + `mission/phase-02.md` + `mission/phase-05.md`；**ezr 不做旧版本兼容（操作者钦定沿袭）**。
- 前轮链条：specifier（规格就绪）→ coder（D108/D114/D118 实现就绪）→ cleaner（D108 清理收敛）→ 本轮 architect 架构评审与遗留裁决。更早链条（20261210 终验收口）：specifier → coder → cleaner → architect → hardender → QA 全绿（bin 1527P/0F + g_live 1093P/0F 基线）。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| （历轮至 QA 终验） | 规格三层 + 产品端全量实现 + 对话框滚动条状态机 + Cookies 盒 + MDM 引擎移植 + 16 加固测试 + demo 同构 | 已交付（历轮 handoff 归档） | QA 终验：bin 1527P/0F + g_live 1093P/0F + 22 套件全 P + CRAP/DRY 恒等 + swarm_e2e PASS |
| specifier（20261210 遗留清理轮） | 三项规格裁决（D108/D109/D118）+ mission/phase/features/qa 四层同步 | 已交付 | APS parser+dry-check 5 文件 0 findings；产品零改动 |
| coder（20261210 遗留清理实现轮） | ①D108 引擎实现 ②D114 落库归一纠偏 ③fixture 注入层三源归一 ④runner 可执行化 ⑤小修面 ⑥单测 +5 | 已交付 | bin 1532P/0F + g_live 1098P/0F + 双端 clippy 0 + fmt 0 + fixture 46P + QA 电池零产品回归 |
| cleaner（20261211 遗留清理轮） | ①flow.rs 清理（死参数删除 + single_flow/reissue_end/reissue_rejection/status_fault 抽取 + 进度事件单源）②测试补齐 ③夹具单源 ④度量复核 ⑤notes 沉淀 | 已交付 | bin 1535P/0F + g_live 1101P/0F + clippy 0 + fmt 0 + CRAP ACTIONABLE 104 + CPD 261 恒等 |
| **architect（本轮，20261211 遗留清理轮）** | ①四阶段架构评审（flow.rs 边界复核通过）②遗留裁决（download.rs 152/dialogs.rs 111 变异点 >100 维持不拆 + run_single 契约复核干净）③属性测试门面 re-export 三级链 + 属性测试 +2 ④文档计数陈旧修正（README/arch_check）⑤notes 三文件 + INDEX 沉淀 | 已交付，architect 域欠账清零 | bin **1537P/0F** + g_live **1101P/0F** + fixture 46P + g_main 2P + g_proxy 1P + clippy 0 + fmt 0 + arch_check 20 规则全绿 + CRAP ACTIONABLE 104 + CPD 261=261 + mutants 7142 恒等 |

### 遗留受限项（当前有效）
- **登记 S 收窄为 2 处 + 环境受限 2 处（均带证据，非欠账）**：AL-07 黑名单三面过滤（fixture 无法在 192.0.2.x TEST-NET 发起真实连接）；⑰ HT-10 稀疏预分配 du 判据（本沙箱文件系统不支持稀疏 du≈名义）；AL-01/02 BT 恶意 peer 观察窗（本沙箱 BT swarm 时序不可达判据窗——libtorrent 2.1.3 同版、HEAD worktree 对照同形 F，非回归；判据由 D67 契约单测承载）；QA-01-01 偶发时序 flake（头部并发 4 wait_for 15s 负载下偶超——三连协议在案，改动无接触面）。
- **沿袭登记（非待办、非规格类）**：ezr-proxy handle_socks5 写误臂 4 行（cov 地板 0.962——cleaner 轮复核维持登记，无可确定性强制手段，见 notes/testing.md bug27 条）；demo 955 存活（hardender 范围裁决）；CRAP 103 登记口径（连续两轮实测 104，+1 属沙箱测量熵 ±1 注记）；QA-AB-07 磁力链（D53 phase-03 计划内缓办）；QA-BE 族 7 项 S（沿袭登记）。
- **越界观察（本角色不可处理，操作者裁决）**：`ezr-demo/src/app/dialogs.rs` 的 `normalize_cookies` 上方注释仍写「确认落库 = 盒内原文逐字保留（不去行、不加分号）」，与 D114 归一实现（demo 与产品均已归一）相悖。ezr-demo 位于 `project/` 工作区之外，宪法工作区纪律（第三章）禁止写入——cleaner 轮移交本角色复核，本轮裁决：**注释级漂移、不影响行为，维持原样登记**；修订需操作者显式授权越界或自行手工修订（详见 CHAT）。
- runner 面无欠账（suite_http_turbo 23、suite_add_task 24 全可执行）；`suite_named_proxy` 的 `_add_via_proxy` 旧几何 tab 序可收敛项属 QA 域（architect 按 SKILL 忽略 QA 套件），移交 QA。
- 本轮无 blocked 事项。

### 实现定义值登记（累计覆盖为最新全量）
- **D83–D119 沿袭全部有效**（退役态逐条见 phase-05 §11/phase-01 D 表原文）；architect 不改 mission、本轮无新增实现定义值。

## 二、当前产出情况

### 本会话产物清单
1. **project/ezr/src/engine/supervisor/download/headers.rs**：`cookie_header_value` / `parse_content_range` 可见性 `pub(super)` → `pub(crate)`（私有模块内不外泄，rust.md「门面 re-export」条款；零行为变化）。
2. **project/ezr/src/engine/supervisor/download.rs + supervisor/mod.rs + engine/mod.rs**：三级 `#[cfg(test)] pub(crate) use` re-export 链（headers → download → supervisor → engine），供 crate 根属性测试模块触达 engine 私有子树纯函数；每级 cfg(test) 门控，产品构建零 API 增量。
3. **project/ezr/src/property_tests.rs**：属性测试 92→94——`prop_cookie_header_normalization_idempotent`（Cookies 装配归一幂等 + 分段全非空）与 `prop_content_range_round_trip`（bytes a-b/total 与 `*` 形态解析往返，域限 2^40 + saturating_add）。
4. **project/ezr/README.md + scripts/arch_check.sh**：文档计数陈旧修正——README「1305 全部测试」退役为构成描述、「10 规则」→「20 规则」、「9 套」→「22 套」；arch_check 头注「十四条」→「二十条」。
5. **project/notes/architecture.md + environment.md + INDEX.md**：本轮经验沉淀（cleaner 三建议面裁决 / 门面 re-export 三级链 / 镜像资产在架复核 / llvm-cov export 直采形态）。
6. **未改动**：产品行为面（Flow/Hub/single_stream）、mission.md、QA 套件（SKILL 边界）、ezr-demo。

### 验证证据
| 验证项 | 结果 | 命令（cwd = swarm 根，可复现） |
|---|---|---|
| bin 全量单测 | **1537P/0F**（基线 1535 + 2 属性恰合；非属性面 1443 恒等） | `cd project/ezr && RUSTUP_TOOLCHAIN=nightly-2026-12-07 cargo test --bin ezr`（402s） |
| 属性测试独立命令 | **94P/0F**（92 基线 + 2 新增） | `cargo test --bin ezr -- property_tests::`（62s，对账隔离口径） |
| g_live 挂载套件 | **1101P/0F**（基线恒等） | `cargo test --test hardening_g_live`（269s） |
| fixture / g_main / g_proxy | 46P / 2P / 1P | `cargo test --bin ezr-fixture --test hardening_g_main --test hardening_g_proxy` |
| clippy / fmt | 双端 0 警告 / 0 diff | `cargo clippy --all-targets`、`cargo fmt -- --check` |
| 架构边界 | **20 规则全绿** | `bash scripts/arch_check.sh` |
| CRAP | **ACTIONABLE 104**（基线恒等）；行覆盖 47410/49513=95.8%（vs 基线 47411 差 -1 行属测量熵 ±1）；flow.rs 新函数全 REG | 直采管线（RUSTFLAGS=-C instrument-coverage + 直跑测试二进制 + llvm-profdata merge + llvm-cov export --format=lcov，SF 域过滤 + tests 过滤口径）+ `python3 project/qa/runners/crap_calc.py <lcov> project/ezr` |
| DRY | CPD **261 = HEAD 基线 261**（A/B 恒等，零新增克隆） | `.tools/pmd-bin-7.30.0/bin/pmd cpd --dir project/ezr/src --language rust --minimum-tokens 70`（A/B 经 `git worktree add .work/tmp/dry-head HEAD`） |
| 变异点 | **7142 = 7142 恒等**（flow.rs 82 / download.rs 152 / dialogs.rs 111 恒等） | `cd project/ezr && cargo mutants --list` |

### 对账口径
- bin 1535 → 1537（+2 全归属属性测试：1537 = 1443 非属性（恒等）+ 94 属性（92+2））；g_live 1101 恒等——非属性产品面零触碰，对账闭合。
- CRAP ACTIONABLE 104 = 104 恒等（新 re-export 与属性测试不入 CRAP 面：cfg(test) 门控 + property_tests.rs 过滤口径）；CPD 261=261；mutants 7142=7142（可见性变更与测试 re-export 不产生变异点）。
- 行覆盖 47411 → 47410（-1 行）：门面 re-export 行号平移使一条 DA 行归组漂移，属测量熵 ±1 注记（非新增缺口），95.8% 口径不变。
- 产品源文件零注释：本轮产品代码零注释增删（README/arch_check 为文档非源码）。

### 待办与待批（未决项）
- **无待批、无本角色域欠账**。cleaner 交接三建议面全部裁决闭环（①边界复核通过 ②变异点 >100 维持不拆 ③run_single 契约复核干净）。
- **越界观察维持登记（不可处理项，非欠账）**：ezr-demo 注释漂移（workspace 边界，已在上文与 CHAT 详述处置口径：维持原样，修订需操作者授权）。

### 移交建议
- **下一角色 = six-pack/QA**（宪法建议链；hardender 为可选节点——操作者 20261109 裁决默认链不含、按需显式 begin）。本轮产品行为面零改动，QA 电池可直接全量复跑验收。
- 若操作者选择续跑 hardender：变异点 >100 四文件（mouse.rs 232 / textfield.rs 226 / scrollbar.rs 223 / multiline.rs 216）与 download.rs 152 / dialogs.rs 111 均为「hardender 消费面就绪」口径，`--file` 单文件点数 <250 可一次扫描（notes/architecture.md 20261208 收敛裁决轮判例）。
- ezr-demo 注释修订若获操作者授权，属一次一行注释级改动，可在任意后续轮顺带执行。

By architect.
