# Rust 专项注意事项

> 归属规则：跨语言通则见 `packs/_common/engineering.md`；本文件只收 Rust 语言、工具链
> 与生态专项的问题与解法（会话复盘沉淀，操作者维护）。含 Rust 的角色开工前先读本文件。
> 吸收合并原 `rust-lessons.md` 与 `rust-constraint.md`（配置模板为强制约束）。

## 1. 工具链与环境

- **PATH 注入不跨会话持久**：会话恢复/新 shell 中 `cargo` 会 not found（工具链本体
  完好，丢的是注入）。任何 cargo 命令前先 `command -v cargo` 探测；失败则
  `export PATH="$HOME/.cargo/bin:$PATH"` 补注入，再 `cargo --version` 复核在位。
  若项目构建同时依赖本地符号链接目录（见下条 ld.lld 桥接），PATH 还需含
  `~/.local/bin`。工具链的安装位置与版本写入 `project/handoff.md` 交接。
- **nightly 工具链漂移会在新会话引入新 lint 警告**：上轮 clippy 0 的代码，本轮
  nightly 可能新增 lint（如 `bool_assert_comparison` 收紧到 `clippy::all`）——
  接手会话开工先跑一次 `cargo clippy --all-targets` 复核 0 警告基线再动工；
  警告属测试断言写法类时机械修正（如 `assert_eq!(x, false)` → `assert!(!x)`）
  属基线恢复，不计行为改动面，但改动要计入本轮产物清单。
- **区分「丢注入」与「本体丢失」**：环境核验先探针安装目录（如 `ls ~/.cargo/bin`）——
  目录在位是丢 PATH 注入（export 即恢复）；目录不存在是全新沙箱/本体丢失，需完整重装
  （rustup minimal profile + clippy + rustfmt），交接记录的安装位置只对同机有效。
- **无 lld 环境的零改动桥接**：rustfmt/clippy 约束模板配套的 `-fuse-ld=lld` 在无 lld
  且无 root 装包权限的环境会挂掉一切链接。解法：用工具链自带 rust-lld 做符号链接——
  `ln -sf ~/.rustup/toolchains/<tc>/lib/rustlib/x86_64-unknown-linux-gnu/bin/rust-lld
  ~/.local/bin/ld.lld`（gcc 按 PATH 找 `ld.lld`），不改基线配置；该符号链接目录必须
  在 PATH 中，且零改动的增量构建会静默跳过链接阶段掩盖其缺失，验证见
  engineering.md「环境不跨会话持久」的强制重做条款。
- **交互式安装器的首次运行提示是长验证挂死的隐形根因**：`cargo llvm-cov` 首跑会交互
  询问是否安装 `llvm-tools-preview`，非交互会话表现为"600s 超时零产出"。装工具阶段先
  `rustup component add llvm-tools-preview`，或统一 `< /dev/null` 暴露错误
  （engineering.md「失败先归因」的挂起类形态）。

## 2. 强制配置模板

Rust 项目实现时，**必须**在项目创建时同步生成三个配置文件并逐字套用以下模板
（工作流的开发和测试中都使用），不留到事后补：

- `Cargo.toml`：`[lints.rust]` / `[lints.clippy]`（workspace 项目定义于
  `[workspace.lints]`，各成员经 `[lints] workspace = true` 继承）
- `clippy.toml`
- `rustfmt.toml`

```toml
# Cargo.toml
[lints.rust]
unsafe_code = "deny"
missing_docs = "warn"

[lints.clippy]
all = { level = "warn", priority = -1 }
pedantic = { level = "warn", priority = -1 }
nursery = { level = "warn", priority = -1 }
too_many_lines = "warn"
cognitive_complexity = "warn"
too_many_arguments = "warn"
cargo = { level = "warn", priority = -1 }
```

```toml
# clippy.toml
cognitive-complexity-threshold = 4
too-many-arguments-threshold = 4
type-complexity-threshold = 200
single-char-binding-names-threshold = 4
enum-variant-size-threshold = 200
literal-representation-threshold = 16384
```

```toml
# rustfmt.toml
unstable_features = true
max_width = 100
edition = "2024"
fn_single_line = false
imports_granularity = "Module"
group_imports = "StdExternalCrate"
```

- **rustfmt unstable 选项必须配 nightly 工具链钉**（`imports_granularity` /
  `group_imports` / `fn_single_line` 仅 nightly 全量生效，stable 下警告提示但忽略）：
  项目根放 `rust-toolchain.toml`（`channel = "nightly"` +
  `components = ["rustfmt", "clippy"]`）使全项目 cargo 命令统一走 nightly，下游角色
  无需手工 `+nightly`；rustfmt/clippy 模板文件仍逐字保留。切换后必须整树回归：
  nightly rustc/clippy 可能引入新 lint（如 nightly 默认 `cargo::unused_dependencies =
  warn` 会揪出死依赖），按警告清零纪律处置；nightly 为移动目标，行为差异以测试
  全绿为准。

## 3. 编译、lint 与磁盘

- **生成代码要自带 lint allow，否则警告噪音淹没真实信号**：生成的测试/代码若函数名
  不符 `snake_case` 等约定，会一次产生大量 lint 警告。入口生成器必须在生成文件头部加
  `#![allow(non_snake_case)]`（或按需精确 allow）——排查失败时警告噪音是实打实的成本。
- **中断的重跑靠增量编译低成本恢复**：cargo 的 target 缓存使"测试跑到一半被取消"后
  重跑只重编改动部分；配合 engineering.md「预告 + tee 落盘日志 + 增量重跑」使用，
  长测试被交互消息打断的损失可控制在分钟级。
- **构建目录膨胀会写满磁盘并挂死构建**：长会话多轮增量构建后 `target/` 可膨胀至数 GB。
  构建前查 `df -h /`（余量 <1.5G 先 `cargo clean`，确认无在跑构建）；持续带
  `CARGO_PROFILE_DEV_DEBUG=0` 压制 debuginfo；长会话内每完成一个重构建阶段即复查一次。
  注意：删除 `target/` 后孤儿进程可能仍存活（运行中 inode 未释放），按「先杀进程、
  再删状态」次序处置（engineering.md「测试执行纪律」）。

## 4. 编码实践

- **`let _ = x;` 是通配符丢弃、不移动值**：`_` 模式不绑定所有权，`let _ = s;`（String）后
  `s` 仍可用。它贴在"下方实际在用"的变量上时是无操作死语句（多为历史未用抑制器残留），
  直接删除即可——不要因 E0382 直觉误判而不敢删；真正的未用抑制要用 `_var` 或改签名。
- **bencode/二进制协议手工编码一律走 builder 辅助，不手拼长度前缀**：手写字节串长度
  前缀极易出错，且报错位置远离笔误点。统一用"编码辅助函数 + 解析 round-trip 断言"
  （编码→解析→比对原文），笔误当场现形。

## 5. 平台与 IPC

- **`tokio::net::UnixListener`/`UnixStream` 仅 `cfg(unix)`，Windows 上编不过**：
  Windows 10 1803+ 内核虽有原生 AF_UNIX，但 tokio 未在 Windows 暴露该 API。跨平台
  本机 IPC 的 Rust 现实选型：Unix 用 UDS、Windows 用
  `tokio::net::windows::named_pipe`，或用 `interprocess` crate 抹平。
- **"本机 IPC"各平台惯用机制不同**：Linux/macOS 用 UDS；Windows 用命名管道；Android
  跨 App 走 Binder/AIDL（UDS 受沙盒 UID 隔离）；iOS 不允许常驻 daemon，惯用做法是把
  引擎做成 lib（`src/lib.rs`）经 FFI/JNI 嵌入。面向多平台的产品在规格期就要把平台
  矩阵摆上桌面（engineering.md「端点语义」通则）。
- **传输层伴生设计随选型整套变化，不是换一个 bind 调用**：UDS 方案通常包含"socket
  文件可连接 ⇒ 已有实例"的单实例探测与路径约定；改 TCP loopback 则单实例要换端口
  探测/锁文件、路径换平台惯例目录（用 `dirs` crate 而非手读 `HOME` 环境变量）。
  选型问题在规格期解决（engineering.md「端点语义」通则），实现期换选型 = 返工整套
  伴生机制。

## 6. 网络与异步

- **reqwest 关闭环境变量代理**：`ClientBuilder::proxy(p)` 或 `.no_proxy()` 任一调用都会
  关闭 `auto_sys_proxy`（不再读 `http_proxy`/`HTTPS_PROXY` 等环境变量）。需求为
  「代理仅经配置文件」时显式 `.proxy(cfg_proxy)` 即可，无需自行清洗环境变量。
- **`adler` crate（Adler-32）API 口径**：切片直算用 `adler::adler32_slice(data)`；
  流式累积用 `Adler32::new()` + `write_slice(&buf[..n])` + `checksum()`——
  该 crate 没有 `push_slice`/`adler32_by_chunk`，按记忆写 API 名会编译失败。
- **tokio 并发写同一文件的正确姿势**：每个 worker 独立 `OpenOptions::open` 打开
  同一路径 + `AsyncSeekExt::seek` 定位写入（不 truncate）。不要 clone `tokio::fs::File`
  句柄后各自 seek——std/tokio `File::try_clone` 共享游标，并发写会互相错位。
  预分配用先 `create(true)`（`truncate(false)` 保护续传场景）再 `set_len(total)` 稀疏分配。
- **令牌桶 acquire(n) 大于桶容量会死循环**： refill 被 `.min(capacity)` 钳制时，
  `n > capacity` 的请求永远凑不齐令牌。正确做法是分批取走（`remaining.min(tokens)`
  循环直到取足），而不是等单次凑满。
- **`Cargo.toml` 的 `[lints]` 表与 `publish = false`**：本地交付项目设 `publish = false`
  可豁免 clippy cargo 组的 metadata 类警告（license/keywords/categories）；
  依赖树固有的多版本重复用文件级 `#![allow(clippy::multiple_crate_versions)]` 豁免
  （入口 bin 顶部），不降低 `[lints]` 模板本身。
- **`cargo fix` 会误删测试专用导入**：cfg(test) 代码使用的符号在非 test 编译下视为
  未使用，`cargo fix` 跑完可能删掉 `use` 导致测试编译失败——跑完 fix 必须再跑一次
  `cargo test` 兜底（fix 的 diff 也要过目）。`--all-targets` 也不豁免：fix 按目标
  独立推进，跨目标的 cfg(test) 引用在单目标 pass 中不可见，产品文件里仅测试引用的
  导入照样被删（实测：bin pass 删掉 download.rs 测试模块专用导入，挂载 g_v147 时
  编译炸）；fix 后以 `cargo build --all-targets` 复核再进流程。
- **rustc 1.87+ 的 `u64::is_multiple_of`** 可替换 `x % m == 0`（clippy manual_is_multiple_of
  会提示）；`checked_div` 用于除数可能为 0 的展示算术。
- **tokio watch `Receiver::clone` 继承原接收者的 version，原接收者不更新则克隆永远滞后**：
  `Receiver::clone` 逐字段复制 `self.version`（已见代数），且 `borrow_and_update`/`changed`
  只推进「被调用的那个接收者」的 version——共享状态 version 由 `Sender::send` 递增。
  若宿主长期持有某 receiver 但所有读取都走它的克隆（典型：struct 字段存 receiver，
  方法里 `self.rx.clone()` 后再 `borrow_and_update`），宿主自身的 version 永远停在初值，
  之后再从它克隆出的接收者继承滞后 version → `changed()` 每次立即返回 Ok。
  两种事故形态：①「等下一次变更」的等待全部瞬时分节拍失效（退避/轮询节奏塌缩）；
  ②select! 分支里「值没变就等变更」的循环 `clone→changed()` 瞬回 → 忙旋转吃满一个执行线程。
  正解：用作 `changed()` 等待的接收者在创建时同步代数——`let mut rx = host.rx.clone(); rx.borrow_and_update();`
  （值比较门不依赖代数、不受此坑影响，`borrow()` 读到的总是当前值）。

## 7. 测试与变异度量

- **cargo-mutants 的每文件变异点数与文件行数近似线性（约 0.2 点/行）**：千行级交互层
  文件单文件即可产出 300+ 变异点（scan 模式 `cargo mutants --list` 直接统计，无需跑变异）。
  SKILL 的「>100 变异点做保持行为拆分」在模块边界上依赖 architect 裁决、验证依赖 e2e 套件
  （cleaner 不运行）时，不要强行拆——把每文件计数登记 handoff 移交，hardender 全量变异前
  由 architect 先收模块边界（`--file` 可按文件分块跑变异，拆分收益在 hardender 兑现）。

- **交互层覆盖率可以在单测内打开（TestBackend + 桩服务器），不必依赖 PTY e2e**：ratatui 的
  draw_* 系函数用 `ratatui::backend::TestBackend`（0.29 无 feature 门控）直接渲染应用全状态
  并断言缓冲文本；事件处理用「非法输入 → 事件泵至错误终态」与「桩服务器 → 事件泵至成功
  终态」两条真实事件流覆盖（事件泵循环带谓词提前收束，勿跑满 deadline）。注意 TestBackend
  的 `Display` 会把宽字符半格单元隐藏并附 `Hidden by multi-width symbols` 注记——断言锚定
  不被 CJK 截断的稳定文本（如 ASCII 名称、选中行标记），不要断言与 CJK 相邻的边框/标题。
- **输出管道会吞 `#[m` 形态字符**：日志采集/展示层按 CSI 转义清洗 `[m` 等序列时，
  源码中的 `#[must_use]` 会显示成 `#ust_use]`（可复现、可误导"文件损坏"判断）。
  审计源码一律以 `od -c`/`xxd` 字节为准，不信显示层。
- **双向拷贝代理（io::copy 两线程对拷）的单测必须显式关闭客户端写侧**：`shutdown(Write)`
  后代理的 client→upstream 拷贝得到 EOF、两个 copy 线程才能收尾、socket 才会 drop；
  否则 read_to_end 与 copy 线程互等，测试永久挂起（真实客户端通常天然关写侧，故线上不显）。
  桩上游的"读一次→回一包"契约要与被测流量方向对齐（CONNECT 隧道：客户端先发一笔
  再读回包），否则双向互等死锁。
- **拆大文件（>100 变异点/行）时先机械分模块再提纯函数，两步各自全绿**：先按职责把
  impl 块切到子模块（同 crate 多 impl 合法、子模块可见父私有项），用 `git diff --stat`
  与全量测试确认"纯移动"；再做表驱动等数据化的纯函数抽取。切分脚本
  对 doc 注释/属性边界的 off-by-one 高发——每刀后先 `cargo build` 再继续，孤儿 doc 与
  双重 impl 头都是必踩点。
- **`cargo llvm-cov --lcov` 的 FNDA 行只有两字段（命中数, 符号名），不含行号**：做函数级
  覆盖率/受限近似 CRAP 分析时，行号必须从对应 `FN:<行>,<符号>` 记录取，再按"函数起始行
  ≤ 数据行 ≤ 下一起始行"归属 DA 行；`--hide-instantiations` 只合并泛型实例化，嵌套闭包
  仍各自独立成 FN 记录且与外层函数共享行区间——按起始行归属时闭包的 DA 会同时计入
  外层函数与闭包，函数级 CRAP 口径要把闭包记录与外层视为同一逻辑函数（取极值）再计算，
  否则分派器类函数的复杂度被重复放大（engineering.md「符号级输出不可直接精确匹配」的
  lcov 维度延伸）。
- **rustfmt/cargo fmt 不覆盖 `include!()` 装载的文件**：cargo fmt 只格式化从 target 根可达
  的模块树，`include!("gen/xxx.rs")` 类生成物不在其范围内——「源码 ↔ 剥头副本」双载体
  契约下对副本手工同步必漂移（尾逗号/缩进级差异即契约断言红，源码侧经 fmt 有逗号、
  副本侧手改无逗号实测一例）。正解：副本一律由源码机械重生成（剥头变换与契约测试的
  比较逻辑同构，如「跳过起始 `//!` 行后逐行相等」），不做双侧手改；防漂移守卫 = 契约
  测试本身（每次跑测试即全量比对）。
- **async 闭包捕获 `&mut` 局部变量跨 await = 生命周期逃逸编译错，表驱动测试用本地
  `macro_rules!` 跑表**：被测函数是 async fn 时，`rows.iter().map(|r| async { ... })`/
  `for r in rows { let h = |…| async move { 捕获 &mut conns … }.await }` 形态的闭包在
  返回的 future 里借用外层 `&mut` 状态，future 跨 await 逃逸当前作用域即
  「borrow may be used later」/higher-ranked lifetime 编译错（FnMut 捕获不能逃逸）。
  处置：宏展开让借用发生在调用点——在测试函数体内定义本地 `macro_rules!`，逐行
  `($index:expr, …) => { handle_peer_msg(..., &mut conns, …).await }` 展开为普通 await
  语句，语义与表驱动同构（每行断言仍集中成表状），借用检查按普通语句序列通过。

## 8. 架构边界与适配器方向

- **低层模块不得构造高层模块的展示类型（适配方向：high→low）**：低层的内部数据视图应
  暴露纯数据字段，由消费侧的高层适配为展示类型。错误形态：低层提供
  `LowView::to_high(&self) -> high::High` 之类的构造方法——低层反向依赖高层的结构体，
  依赖方向倒置。正确形态：高层在消费侧内联 `High { field: lv.field, ... }` 构造。
  判定法：画依赖箭头时，`低层 → 高层展示类型` 的箭头是否与既有分层方向（高层→低层
  单向依赖）相反——相反即违规。自动化检查：grep 高层类型的字面构造模式于低层目录
  应无命中（跳过 `///` 注释行；类型与目录名按项目替换）。

- **入口（main.rs）不扩展应用主类型的 impl**：`impl App { fn add_task_from_cli }` 写在
  main.rs 会让 main 与应用层互相 reach-in（main 调 app、又在 main 里实现 app 的方法），
  模块边界模糊。正确形态：入口特有逻辑属于应用层职责，放应用层模块（如 `app/cli.rs`）；
  main.rs 只 `app.add_task_from_cli(...)` 调用。自动化检查：
  `grep -nE '^impl App \{' src/main.rs` 应无命中（`App` 换成项目应用主类型名）。这条规则
  在 Rust 项目里尤其高发——Rust 的 `impl` 块可分散在多个文件，但不代表"应"分散到非自身
  模块。

- **需求修订移除展示后，死字段会跨边界流动**：UI 删除某段展示后，底层事件若仍携带
  原展示专用的字段，该字段在适配器里被丢弃，成为跨边界流动的死数据。删除展示时
  穷举其底层数据的全部读取点（含适配器）一并清理，否则规格已删而代码残留成僵尸。

- **`proptest` 作为 Rust 属性测试框架（dev-dependency）**：SKILL 要求 architect 负责
  属性测试支持；Rust 生态标准为 `proptest` crate，作为 `[dev-dependencies]` 引入
  （不进发布物）。属性测试与常规单测**分开**纪律（engineering.md「设计与可测试性」）：
  独立模块 `src/property_tests.rs`（`#[cfg(test)] mod property_tests`），独立运行
  `cargo test property_tests::`；全量 `cargo test` 也跑，但失败不与基线对账
  （对账只计既有单测）。覆盖目标：纯逻辑模块的不变量、守恒性、往返、幂等性、排序、
  解析/格式化稳定性等（按项目自身的纯函数清单选取）。`proptest!` 宏内的 `format_args!`
  不能隐式捕获外层变量——断言消息里的变量必须用 `format!("{}", var)` 显式传参，
  或用 `"msg (var={})"` + `var` 的位置参数形式。

- **`prop_assert_eq!` 按值接参（非 Copy 类型会移动）**：断言后的变量即被 move，
  后续再断言报 E0382——对 String/Vec 等类型要么传 `.clone()`，要么先取引用
  断言再消费；一个属性里对同一值断言多次时首选绑定引用。

- **私有子模块工具函数的测试可达性用「门面 re-export」而非改调用方**：内部
  纯函数需跨模块供属性测试时，在定义处升为 `pub`（私有模块内，不外泄）+ 父模块
  `#[cfg(test)] pub(crate) use`；直接对 `pub(super)` 项做 `pub(crate) use`
  会报 E0364（re-export 不可超越项自身可见性），以及非测试构建报 unused import——
  `#[cfg(test)]` 门控一并解决。零外部 API 面增量的测试基建手法。

- **proptest! 属性 fn 必须显式 `#[test]`，漏写即「编译通过但不注册测试」**：proptest!
  宏生成的 `fn` 不自带 `#[test]`——只重发用户写在属性 fn 前的 `$(#[$meta])*` 元属性
  （官方 README 同款显式形态）。漏写表象：`cargo test` 对该名过滤 0 命中、`--list`
  计数不变，而 fn 体内放编译错误探针仍报错（体被展开但非测试）。判别手法：块尾追加
  普通 `#[test]` 探针对比 `--list` 计数，即可定位「块内死区」是标注缺失而非模块未编译。
  变异点分桶同理可用 mutants `--list` 输出按行号区间统计（`src/x.rs:<line>:<col>` 格式）。
- **`proptest::sample::select` 需要借用或 `Cow<'static, [T]>`**：`select([a, b])`
  会因数组不是 `Cow` 而编译失败；正确形态 `select(&[a, b])`（借用切片）或
  `select(vec![a, b])`（`Vec` 实现 `Into<Cow>`）。自定义枚举类型需 `Clone + Debug + 'static`。

- **属性字符串策略域必须排除被测净化函数会剥离的字符类**：`char::is_control()` 全集
  含 C1 控制区 U+0080–U+009F——凡「原文逐字保留」类往返属性的策略域（string_regex
  字符类）必须把被测入口会剥离的全部字符类排除（ASCII 控制符 + C1 + 显式过滤集），
  否则单个 U+0080 即构成最小失败输入使属性恒假红；假红先查策略域与被测净化域是否
  对齐，再疑实现。

- **轻量架构检查脚本用 grep 即可覆盖大多数分层规则**：Rust 的 `use crate::xxx` 语句
  是依赖方向的显式标记，`grep -rnE "^[[:space:]]*use[[:space:]]+crate::(<高层模块名枚举>)"`
  按"低层目录内不得出现高层 use"过滤即可（模块枚举替换为项目自身的顶层分层名）。跳过
  `///` 注释行（文档可提及类型名，代码不得构造）。脚本放在 `project/<crate>/scripts/arch_check.sh`，CI 集成为 `&&` 链的一环；
  比起 `cargo-deny`/`cargo-modules` 等重量级工具，grep 脚本零依赖、可读、易维护，
  适合"分层依赖方向"这类规则简单的检查（复杂规则如 trait impl 方向才需重量级工具）。

- **有状态排序键是 total order 反模式**：`sort_by*` 的键/比较器在单次排序内必须恒定；
  在键闭包里读全局自增计数器/时钟等可变态，新排序实现（1.81+ driftsort/ipnsort）会检测
  出一致性破坏并 panic「user-provided comparison function does not correctly implement
  a total order」（小输入可能侥幸不炸，规模相关）。需要随机化时把种子在排序入口取一次
  再传入纯函数键；浮点排序用 `total_cmp`，不要 `partial_cmp().unwrap_or(Equal)`
  （NaN 传递性破坏同样不是全序）。

- **Rust 的 DRY 扫描器用 PMD CPD `-l rust`，jscpd 的 npm 发行版不可用于 Rust**：
  jscpd 5.4.x（npm `jscpd` 包）自带的 rust tokenizer 缺失/失效——同内容双 .rs 文件阳性对照
  0 命中（同内容 .py 可命中 1），凡"零发现"结论先做此阳性对照（engineering.md「静默空输出」
  在 DRY 工具维度的实例）。PMD 7.x 的 `pmd cpd --dir <src> --language rust --minimum-tokens N`
  对同阳性对照正常命中，为当前 Rust 生态可用的标准 CPD 工具（需 java 运行时；
  `--minimum-tokens 70` 起步可滤掉结构体字段表类小克隆）。
- **llvm-cov lcov 输出的 if-let 收尾 `}` 行是幻影未覆盖行**：if-let 臂体为单条表达式/语句时，
  LLVM 区域计数器终止于臂体行，臂的收尾花括号行 DA 恒 0——臂实际执行（断言可证）但该行
  永报未覆盖。行覆盖率与 CRAP 受限近似里这类行不可归零：判据为「`}` 行 + 所在 if-let 臂体行
  已覆盖」即幻影，不计入真实缺口，不为凑 cov=1.0 硬造测试（rust.md「受限近似」条款的
  llvm-cov 维度延伸）。
- **钉版 nightly 的历史清单并非所有 dist 镜像都在架**：Aliyun rustup-dist 只有最新
  channel 清单（stable 最快也不能装钉版 nightly，`toolchain install nightly-<日期>`
  报 no release found）；USTC/TUNA 的 `dist/<日期>/channel-rust-nightly.toml` 在位。
  镜像测速结论先按「当期目标资产是否在架」复核再选型——快 ≠ 可用。
- **rustup-init 二进制落盘名必须恰为 `rustup-init`**：rustup-init 按自身程序名推断要创建的
  proxy 名（cargo/rustc/rustfmt…），文件名带前缀/点号（如 `.work-rustup-init`）会报
  `unknown proxy name: '…'` 直接拒绝运行——直链下载后重命名为标准名再执行。

- **u64 值域 fmt/parse 往返属性的域必须限 f64 整数精确带（2^53）**：fmt 侧输出十进制整数
  字符串、parse 侧经 f64 解析的往返对（限速/尺寸类 fmt↔parse 同族），`parse(fmt(v)) == v`
  对全域 u64 不成立——v ≥ 2^53 时 f64 舍入使 parse 偏离 v 或被上界 clamp 吞掉
  （如 u64::MAX−1 → Some(u64::MAX)），全域属性断言必假红。属性域限 `0..(1<<53)`，或断言
  放宽为「Some 且 clamp 单调」。固定值单测（含恰好自洽的 clamp 边界值）探不出舍入带，
  **单测绿 ≠ 全域属性成立**——属性域约束不可省。

- **子模块私有项对父模块测试不可见（E0603），测时窗区分用行为断言替代放宽可见性**：Rust 可见性只向子孙可见，父模块的 `#[cfg(test)] mod tests` 读子模块私有 `const` 直接 E0603（`WorkerDeps` 字段可见是因其 `pub(super)`）；cleaner 纪律「不为可测性放宽可见性」下的正解 = 改断言形态——如「即时返回 vs 重试窗耗尽」用时长字面量断言（`elapsed < 500ms`，窗耗尽路径 ≥1s 必假红）替代引用窗常量，语义等价且零产品改动。

- **词法级源码变换工具（注释剥离/自动重写）三纪律**：①**跨行状态机**——Rust 普通串可跨物理行、原始串 `r#*"…"#*` 与字节/C 串前缀（br/cr/b/c/r）需按最长前缀匹配、char 与生命周期 `'a` 需按「后继是否闭引号」区分，任何逐行/正则朴素实现都会切进字符串字面量；②**改动前内置词法自测用例先行**（行内/全行注释、字符串内 `//`、char 内 `/`、生命周期、原始串、多行串、块注释嵌套各一条）；③**幂等复核 + token 级审计**——对产物重跑必须零变更（残留注释的权威判据），并以「HEAD 经同一工具处理后 vs 工作树」做全空白剔除全串对照，任何非空白字符差都可定位到预期改动 hunks；rg 粗扫会把字符串内 URL 误报为残留注释，不作判据。
- **嵌套 for 内的消费式 continue 只续内层 for**：词法扫描「匹配即消费」的分支写在 `for p in prefixes` 内时，`continue` 跳不出 while 主循环——while 体尾部的逐字符 append 照跑，已消费单元的前缀字符重复入缓冲且游标越界（表象：输出尾部多出前缀字符）。正解 = hit+break 探测 + **while 级 continue**（先探测命中、break 出 for，再在 while 体判断后 continue）。
- **CLI 工具输出渲染层会吞 `[`+字母序列（ANSI CSI 联想）**：rg/sed/管道显示中 `app.tasks[hi].id` 可显示为 `app.tasksi].id`（`[h` 被吞）——**显示 ≠ 内容**，据显示"修复文件"必引入真损坏。判定源码损坏前先 python repr / 逐字符 codepoint / `cat -A` 字节级复核；「cargo check 全绿与显示出的语法错误矛盾」即其信号。

- **新增 `Result<_, BigEnum>` 辅助函数会触发 result_large_err**：把大返回类型（如含多 String 字段的 Flow/错误枚举，>128 字节）作为 Err 的 helper 提取出来时，clippy::result_large_err（all 组）逐函数告警——项目既有函数直接返回 BigEnum 值（非 Result）所以基线 0 警告；新 helper 要么沿用「返回值 + Option<Flow> 早退」形态，要么逐函数 `#[allow(clippy::result_large_err)]`（重复 allow 属性会再报 duplicated attribute，合并为一行）。
- **bin crate 抽取 lib crate 时 lint 姿态必须同步搬**：ezr 系项目 lint 口径 =
  Cargo.toml `[lints]`（pedantic/nursery/cargo 全 warn）+ `main.rs` 顶部 crate 级
  `#![allow(clippy::pedantic)]` 等姿态豁免——bin→lib 拆分时若只搬 `[lints]` 不搬
  main.rs 的 `#![allow(...)]`，同一份代码会在 lib 侧爆数百条 pedantic/nursery 警告
  （本轮实测 348 条：use_self/must_use_candidate/missing_errors_doc/cast_*）；
  且 `missing_docs` 在 bin 不生效、在 lib 生效（400+ 条），零注释纪律下 lib 侧
  `missing_docs = "allow"`。新 lib crate 的 lib.rs 头部照抄 main.rs 的 allow 组。
