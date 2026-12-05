# 交接（handoff）

> 流程：six-pack　当前节点：**six-pack/architect（20261205 遗留清理与枢纽常态化轮）——已完成**
> 路径：specifier ✓ → coder ✓ → cleaner ✓ → architect ✓ → hardender ✓ → QA ✓ → coder（修改任务三 bug 修复轮）✓ → coder（BT 勾选分块视图修复轮）✓ → coder（HTTP 并发热调收敛轮）✓ → cleaner（chunk_done 收敛轮）✓ → **architect（本轮，遗留③④清理 + 架构评审 + 属性测试）** ✓
> 会话：six-pack-architect-20261205-094956（上游交接 = handoff.md 历史总账 + 操作者 chat 指令「执行 six-pack/architect，清理属于本角色的遗留和代办」；**全程前台串行**，操作者指令：不并发、不后台、ezr 不做旧版本兼容）
> 环境：nightly 1.102.0-nightly（rust-toolchain.toml 钉定；本轮 rustup stable+nightly 经 TUNA 镜像前台装齐）+ rsproxy sparse registry；工具链 PATH 注入 `export PATH="$HOME/.cargo/bin:$PATH"`、构建统一 `CARGO_INCREMENTAL=0`；度量四件本轮重建：cargo-llvm-cov 0.9.3 + cargo-mutants 27.1.0（均 cargo install）+ PMD 7.29.0（`.tools/pmd-bin-7.29.0`，ghfast.top 直链）+ `project/qa/runners/crap_calc.py`（在位）
> 本轮产品面改动 = **b64 手写双胞胎单源化**（clipboard osc52 载荷 + ezr-proxy Basic 认证 → base64 crate STANDARD 引擎，行为逐字节不变）+ **arch_check 规则 20**（b64 单源护栏，阳性对照实测）+ **属性测试 +2 条**；行为面零变化（四要素①命令清单全部复跑通过，集成目标计数与上轮恒等）

## 一、产物历史完成情况

### 项目与需求
- ezr：Rust TUI 下载器。需求权威 = `mission.md`（v1.68）+ `mission/phase-05.md`（v1.6）+ `mission/phase-01.md`；ezr 不做旧版本兼容沿袭（操作者重申）。
- 本轮任务（操作者指令）：执行 six-pack/architect，清理属于本角色的遗留与待办（= 遗留③测试基建/lib target 裁决 + 遗留④engine↔bt 枢纽复核）。

### 产物总账
| 节点 | 产物 | 完成情况 | 验证状态 |
|---|---|---|---|
| （历轮至 cleaner chunk_done 收敛轮 20261205） | 规格三层 + 产品端实现 + 变异加固 + 终验对账 + 三轮 bug 修复 + chunk_done 死状态删除 | 已交付 | bin 1238P/0F + 7 集成目标全绿 + clippy 0 + arch_check 全过（历轮 handoff 归档） |
| **architect 遗留清理轮（本轮，20261205）** | b64 单源化 + 规则 20 护栏 + 属性测试 +2 + 四阶段评审三段式 + ③④裁决落账 + 经验沉淀 | 已交付 | bin **1240P**/0F + 属性独立命令 89P + hardening 324 / g_appcore 997 / v115 1148 / g_engine 993 / g_supervisor 967 / g_throttle_err 606 / g_proxy 16 / ui_backfill 1156 / proxy bin 15 全 0F + clippy 0 + fmt 无 diff + arch_check 20 规则全过 + CPD 215 |

### 遗留受限项（当前有效）
- **①13-http-turbo PTY runner 欠账（沿袭，移交首位）**：20 场景 runner 构建归下一会话首位（判据 qa/13 v1.3 全文 + features/13 v1.67）。
- **②CPD 存量 215 组（口径更新）**：本轮 b64 双胞胎退役 216→215（clipboard.rs 已完全出榜；ezr-proxy.rs 剩 2 处为其文件内部既有克隆，沿袭口径）。
- **③测试基建迁移 + lib target：裁决在案（本轮出裁决，待独立施工轮）**——裁决全文见「待办与待批」；方向 = 三选一（#[path] 维持／内联搬移／pub 扩面），lib target 不单独落地、与迁移绑定作为施工轮第一步。
- **④单流降级路径不感知代理热切（原⑤沿袭）**：不变，实际影响面 ≈ 0。
- **⑤QA-MT-03 的「暂停→恢复」绕过手法已过时（原⑥沿袭）**：套件判据仍有效，规程文字修订归 specifier 轮按需处理。
- **⑥handoff 总账自洽纪律（原⑧沿袭有效）**：后续会话 handoff 总账数字必须能从分项明细复算自洽。
- **⑦supervise comp=9 / worker 退场区 CRAP 9.01（原⑨沿袭）**：调度核心连贯单元、拆分引入 7 参链违反参数链纪律，cov=0.93（bin 套件口径）误差臂归集成套件；hardender 轮可按需复核。
- 原遗留④engine↔bt 枢纽：**本轮销项**（转常态化登记，见当前产出）；原遗留⑦chunk_done：cleaner 轮已销项。

### 实现定义值登记（累计覆盖为最新全量）
- D95–D107 沿袭有效（操作者否决窗口开放）。**本轮无新增 D 值**：b64 单源化属行为不变清理（RFC4648 标准算法等价替换），无实现选型分叉。

## 二、当前产出情况

### 本会话产物清单（20261205 architect 遗留清理与枢纽常态化轮）
1. **四阶段架构评审（三段式结论，全绿）**：
   - **UI/核心分离**：现状 = ui 零 IO 框架导入（规则 12）、机制层零渲染导入（规则 16）、model 纯同步（规则 11）、核心行为无 UI/IO 可测（bin 单测 + 属性测试全离终端）；违规清单 = 空；改进动作 = 无（守护已规则化）。
   - **依赖规则**：现状 = 分层箭头 main→app→engine→model、ui→app+model、bt→model+engine、app→bt 纯解析，规则 1/2/3/13/17 全绿，model↔bt 环保持死状态；遗留④复扫实测 = bt→engine 六处 use 全为门面契约类型（BtTunables/EngineShared/BtConnView/Evt/Throttle）、engine→bt 全内联路径（BtTaskCmd 命令枚举 + bt::engine::run + TorrentMeta），与 2026-11-06 裁决完全一致；改进动作 = ④销项转常态化登记（护栏 = 规则 2/17，拆分仍归 hardender 不安全类）。
   - **信息隐藏与封装**：现状 = engine/supervisor 窄接口（规则 9/15）、env 收口（规则 8）、sentinel 仅入口（规则 7）、ui 写面白名单（规则 14）、crate 零外部 API 面（publish=false 无 lib target）；违规清单 = 空；改进动作 = 无可见性扩张（b64 改造全程私有 fn 内完成）。
   - **局部代码质量**：现状 = 单源规则 4/6/10/18/19 全绿；违规清单 = 1 项——clipboard.rs b64_encode 与 ezr-proxy.rs b64 同算法（RFC4648）手写双胞胎；改进动作 = 已执行（下条）。
2. **b64 手写双胞胎单源化（遗留③实际残留面清除）**：两处手写 RFC4648 实现（clipboard.rs:31 b64_encode ~22 行 + ezr-proxy.rs:92 b64 ~22 行）退役 → 单源 `base64::engine::general_purpose::STANDARD`（base64 crate 本就是全包共享依赖，model/bt.rs sidecar 在用；**跨 bin 单源不需要 lib target**，原 L1152 登记的前提被推翻）。行为锁定：两侧既有 RFC4648 向量单测逐字节断言不变（clipboard 5 向量 + proxy 7 向量）+ 新增属性测试双条 + 规则 20 护栏。`tests/gen/clipboard_stripped.rs` 剥离副本按守卫口径同步重生成（逐行一致实测确认）。
3. **arch_check.sh 规则 20【单源】b64 crate 引擎**：扫描域 = 64 字符标准字母表字面量（判例精确形态 = 手写 T 表常量）；阳性对照实测（注入即红 / 移除复绿）。
4. **属性测试 +2（独立交付物）**：`prop_b64_engine_round_trip_identity`（encode→decode 恒等 + 4 倍数长度 + 字母表域 + 填充形态）与 `prop_osc52_payload_is_standard_b64_of_text`（osc52 载荷 = 文本 UTF-8 字节的标准 b64，防引擎配置漂移如误换 URL_SAFE/NO_PAD）。覆盖评估结论 = 既有 87 条类别齐全（往返 8+/守恒 3/幂等 7/单调 4/域刻画 10+），唯一缺口即 b64 单源点属性，已补齐。
5. **遗留③裁决（lib target + 测试基建迁移，独立施工轮执行）**：取证 = 集成目标经 `#[path]` mod（主导）+ include!（仅 5 处）在测试 crate 内重编译产品树，是「窄接口纪律（规则 9/15 禁 pub）× 深度测试可见性」同时成立的唯一零代价机制；迁移收益 = 构建图去重（7 集成目标各 ~4min 全量重编 → lib 单次编译）+ gen 剥离副本退役；迁移代价 = 三难（pub 扩面违规则 15 精神 / 内联搬移 ~8000 测试 diff 巨面 / 维持 #[path] 保持现状）。裁决 = **维持独立施工轮，本轮不落地；lib target 不单独落地**（b64 单源化后单独落地无净收益——mktorrent 已自包含化、b64 已 crate 单源），与迁移绑定作为施工轮第一步。
6. **经验沉淀**：notes/architecture.md（跨 bin 单源不需要 lib target / 枢纽常态化 / 测试基建三难 / gen 副本同步守卫）+ notes/testing.md（prop_assert_eq 移动语义 / cfg(test) re-export 先例 / 属性独立命令口径）+ notes/environment.md（镜像漂移复测 / ghfast 直链 / 磁盘水位）+ INDEX.md 同步。

### 验证证据
| 验证项 | 结果 | 命令（cwd = project/ezr，前台串行，CARGO_INCREMENTAL=0） |
|---|---|---|
| clippy --all-targets | 零警告 | `cargo clippy --all-targets` |
| rustfmt | 无 diff | `cargo fmt --check` |
| 产品 bin 全量单测 | **1240P / 0F**（1238 基线 + 2 新属性） | `cargo test --bin ezr` |
| 属性测试独立命令 | **89P / 0F**（62s，独立计数不对账单测基线） | `cargo test --bin ezr -- property_tests` |
| 集成目标全量（标准 7 目标） | **全绿 0F 恒等**：hardening 324 / g_appcore 997 / v115 1148 / g_engine 993 / g_supervisor 967 / g_throttle_err 606 / g_proxy 16 | `cargo test --test <目标>` 逐目标 |
| ui_backfill（gen 剥离守卫面） | **1156P / 0F**（含 gen_fixtures_match_product_sources 逐行一致） | `cargo test --test hardening_ui_backfill` |
| ezr-proxy bin 自身测试 | 15P / 0F | `cargo test --bin ezr-proxy` |
| 架构边界 | 20 规则全过（新增规则 20 + 阳性对照双向实测） | `bash scripts/arch_check.sh` |
| 引擎级 TDD 双测 | 2P（17s） | `cargo test --bin ezr -- regrow_converges can_grow_mirrors` |
| DRY | **215 组**（216→215，退役对 = b64 双胞胎） | `.tools/pmd-bin-7.29.0/bin/pmd cpd --dir src --language rust --minimum-tokens 70` |

### 对账口径
- bin：1238 → **1240**（+2 = prop_b64_engine_round_trip_identity / prop_osc52_payload_is_standard_b64_of_text，属性独立交付物按对账隔离纪律单列）；属性独立命令 87 → 89（+2 同源）。
- 集成目标 7 件全部与上轮恒等（±0）；proxy bin 15 / ui_backfill 1156 为本轮新增对账面（gen 副本重生成触发守卫面复跑）。
- CPD：216 → **215**（-1 = clipboard.rs↔ezr-proxy.rs b64 双胞胎退役，clipboard.rs 出榜）。
- 产品行为面：零行为变化——b64 等价替换由两侧 RFC4648 向量测试 + 双属性锁定，全部验证矩阵恒等通过对账。

### 待办与待批（未决项）
- **测试基建迁移施工轮（③，需操作者择期显式 begin）**：裁决在案 + 执行方案 = ①方向三选一（建议 = 内联搬移：把需深度可见性的集成套件搬入 src 内联 #[cfg(test)]，#[path] 机制仅保留真黑盒面，pub 面零扩张，构建图去重收益同享；备选 = 维持 #[path] 现状不动，接受每目标 ~4min 重编成本——纯构建时间问题，无行为风险）→ ②若立 lib target 则第一步 Cargo.toml [lib] + src/lib.rs 模块树 + main.rs 薄壳化（含 bin 测试对账口径重排：cargo test --lib 接管 bin 1240P）→ ③分目标迁移、每目标迁移后四要素①全量复跑。**本裁决待操作者批准后单独立轮执行。**
- **13-http-turbo PTY runner 构建（①沿袭）**：20 场景可执行化，建议单独立会话首位执行。
- **qa/03 规程文字修订（⑤沿袭）**：归 specifier 轮按需处理。
- **⑦CRAP 登记项**：supervise/worker 退场区 comp=9 双点，hardender 轮按需复核。
- 提醒沿袭：USTC 对压测 IP 有 abuse 限速，外网对表前必须 curl 对照复测环境基线。

### 移交建议
- 本轮为 architect 遗留清理轮（③裁决在案、④销项常态化）。后续按需单独立轮：测试基建迁移施工轮（③，方案见待办节）→ 13-http-turbo runner 构建轮（①首位欠账）→ 规格文字收口轮。
- 回归确认复用四要素①命令清单（cargo 8 目标 + ui_backfill + arch_check + 属性独立命令；UI 套件 21 件沿历轮清单）。
- b64 单源后语义权威入口 = `base64::engine::general_purpose::STANDARD`（Rust 生态标准引擎）；手写字母表字面量再现即规则 20 响亮失败。

---

## 附：交接四要素（SKILL 硬性要求）

### ①本地验证命令清单（按序）
```sh
cd project/ezr
export PATH="$HOME/.cargo/bin:$PATH"
export CARGO_INCREMENTAL=0
cargo clippy --all-targets                               # 零警告
cargo fmt --check                                        # 无 diff
cargo test --bin ezr                                     # 1240P/0F
cargo test --bin ezr -- property_tests                   # 89P/0F（属性独立计数）
cargo test --bin ezr-proxy                               # 15P/0F
cargo test --test hardening                              # 324P/0F
cargo test --test hardening_g_appcore                    # 997P/0F
cargo test --test hardening_v115                         # 1148P/0F
cargo test --test hardening_g_engine                     # 993P/0F
cargo test --test hardening_g_supervisor                 # 967P/0F
cargo test --test hardening_g_throttle_err               # 606P/0F
cargo test --test hardening_g_proxy                      # 16P/0F
cargo test --test hardening_ui_backfill                  # 1156P/0F（触及 tests/gen 副本时必跑）
bash scripts/arch_check.sh                               # 20 规则全过
# 引擎级双测：
#   cargo test --bin ezr -- regrow_converges can_grow_mirrors   # 2P 全过
# UI 套件（architect 角色不跑；沿历轮 handoff 清单：21 套件全绿，
#   cwd = 仓库根，python3 project/qa/runners/suite_<name>.py，
#   跑前 cargo build 四二进制 + aliyun pypi 装 pyte/wcwidth/libtorrent，
#   QA_TP_ONLY 分批对策沿历轮）
```

### ②会话运行时产物位置与复现方法
- 度量产物：`.work/tmp/`（clippy-baseline.log / test-bin-baseline.log / clippy-after-b64.log / test-bin-after.log / cpd-after.txt / 各集成目标日志）——会话级，complete 清理；复现按四要素①与验证证据表命令。
- pristine 基线：本轮产品树增量 = 10 文件（git diff 可见）：`project/ezr/src/app/clipboard.rs` + `src/app/mod.rs`（cfg(test) re-export osc52_sequence）+ `src/bin/ezr-proxy.rs` + `src/property_tests.rs`（+2 属性）+ `tests/gen/clipboard_stripped.rs`（同步重生成）+ `scripts/arch_check.sh`（规则 20）+ `project/notes/{architecture,testing,environment}.md` + `project/notes/INDEX.md`（净 +107/−69 行）。
- 工具装机（新沙箱复现）：rustup stable+nightly 1.102.0 经 TUNA（`RUSTUP_DIST_SERVER=https://mirrors.tuna.tsinghua.edu.cn/rustup` + `RUSTUP_UPDATE_ROOT=…/rustup`，本轮 dist 通道 27MB/s 最快、rsproxy dist 通道不可用）+ rsproxy sparse registry（~/.cargo/config.toml）+ `cargo install cargo-llvm-cov --locked` + `cargo install cargo-mutants --locked`（GitHub 直链不可达时 cargo install 为备选）+ PMD 7.29.0 ghfast.top 直链（134MB）解包 `.tools/pmd-bin-7.29.0`。

### ③feature 注释块与差分复用注意事项
- 本轮零 feature/QA 文档改动：21 个 feature 自带 acceptance-mutation-manifest 全部沿袭有效。
- mutator 每次运行会把新 manifest 写回 feature 文件——任何会话复跑后必须 `git checkout -- project/features/<name>.feature` 恢复（历轮账目保全纪律沿袭）。

### ④等价突变体清单及失效条件
- 历轮 13 项等价突变体清单沿袭有效（本轮产品面改动未触及任何点位语义；b64 手写实现退役使 clipboard.rs:31–52 与 ezr-proxy.rs:92–115 的既有变异位点退出被测面，复活体排查以 `cargo mutants --list` 复扫对账为准）。
- gen/clipboard_stripped.rs 为守卫镜像（逐行一致强制），其内容不产生独立变异面。
