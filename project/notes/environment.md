# 环境经验

## 镜像选型与 rustup/cargo 配置

- **每会话开工重测**：各镜像的可达性、速度、布局三轴逐轮独立漂移——历史测速数字与排名不可跨沙箱沿用，每轮以当期探针为准（对真实要下载的文件做 speed_download，大样本为准，小文件 TLS 握手失真；curl 计速遇 307 须 `-L`）。
- **测速 ≠ 能装（三轴独立判据链）**：文件带宽、dist 清单完备性、清单新鲜度是三个独立维度。装前 curl 清单 `dist/channel-rust-nightly.toml` 验内容是 TOML 而非对象存储错误页；清单 200 再验 date 新鲜（快照过旧的镜像装旧 nightly 编译报 E0658 未稳定 feature，不要改代码迁就旧编译器）；钉版场景验 manifest `[pkg.rust]` 段 version+commit（首个 version 行是 [pkg.cargo]，按行序误读会错判版本带）；dated 钉版清单在 `dist/<date>/channel-rust-nightly.toml`（307 需跟跳）。单次 404 先复验再弃选。
- **镜像布局差异（DIST_SERVER/UPDATE_ROOT 双变量，勿跨镜像套布局）**：rsproxy：DIST_SERVER=裸根（清单在 `/dist/`）+ UPDATE_ROOT 带 `/rustup` 层（rustup-init 在 `/rustup/dist/<arch>/`）；TUNA/NJU：双变量均带 `/rustup` 层，rustup-init 在双层 `/rustup/rustup/dist/<arch>/`（单层 404 属布局陷阱非缺件）；USTC：rust-static 布局；aliyun：DIST_SERVER 带 `/rustup` 层（toolchain dist 在 `/rustup/dist/`；**无 dated dist**——`rustup toolchain install <钉版>` 报 no release found，钉版场景不可用）；rsproxy 的 dated dist 在裸根 `/dist/<date>/` 可用（探针须 `-L` 跟 307，漏 -L 会把 rsproxy/TUNA dated 清单误判 404——20261229 轮 rsproxy dated 全场唯一兼得速度（2.4MB/s）与钉版清单）+ UPDATE_ROOT 带 `/rustup/rustup` 双层（rustup-init 在 `/rustup/rustup/dist/<arch>/`，单层 `/rustup/dist/` 404 属布局陷阱非缺件）。官方 rustup-init.sh 对 rsproxy 拼双层路径必 404——直链 rustup-init 二进制绕过脚本（落盘名必须恰为 `rustup-init`，前导点/别名按 argv[0] 自识别报 `unknown proxy name`）；脚本 404 也不代表镜像不可用。
- **变量名与组件旗标陷阱**：镜像变量是 `RUSTUP_DIST_SERVER`/`RUSTUP_UPDATE_ROOT`（带 RUSTUP_ 前缀）——误用 `DIST_SERVER` 时 rustup 静默回退官方源龟速；变量必须写入每个新 shell。多组件逐个 `-c rustfmt -c clippy`（单 `--component a b` 把第二个当工具链名报错）。装末 release-stable.toml 404/504 = self-update 噪音无害。`--profile minimal` 不含 rustfmt/clippy/llvm-tools-preview，装后须 component add。
- **钉定工具链纪律（RUSTUP_TOOLCHAIN env 是唯一可靠钉定）**：rust-toolchain.toml 浮动 `channel="nightly"` 会静默自动装当期最新 nightly（大下载、60s 超时零产出假象；当期 train 与基线 clippy/lint 基线漂移）——每个含 cargo/rustup 的调用都显式带 `RUSTUP_TOOLCHAIN=<钉版名>`，不信任 override、不依赖钉版文件自动补装。漏带且被杀的清理：pkill -9 -f rustup + rm -rf 半装工具链 + 清 ~/.rustup/tmp/*_dir（半装工具链 rename conflict 死循环）。dated 清单全镜像 404 时历史 nightly commit 无法精确复装——版本带一致 + clippy/fmt 全绿即判基线无漂移；按 rustc 版本行 commit 日期找工具链名 +1 天（构建日=commit 次日），装前 `rustup run <name> rustc --version` 核验 hash 逐字一致。
- **先装钉定工具链再进项目目录**：全新沙箱只装 stable 时在项目目录内首跑任何 cargo 命令会触发 rustup 静默自动装 nightly——开工顺序：export PATH + 镜像变量 → 项目目录外前台 `rustup toolchain install nightly-<date> --profile minimal -c rustfmt -c clippy [-c llvm-tools-preview]` → 再进项目。llvm-tools-preview 随装一次带上。stable 用后即卸释放 ~600M-1.5G（钉 nightly 项目无需 stable）；卸载前先 `rustup default <钉版名>`——default 仍指 stable 时直接 uninstall 会触发 rustup 静默重装 stable（default 工具链按需自装）。
- **cargo registry（rsproxy sparse）**：全新沙箱无 `~/.cargo/config.toml` 时 cargo 卡「Updating crates.io index」数分钟不动——必配再编。首选 rsproxy sparse（`[source.crates-io] replace-with` + `[source.rsproxy-sparse]` 两节）：rsproxy 的 index 把 crate 文件指向自家 CDN；只镜像 index 的镜像对 crate 下载无加速，且对新发布 crate 404 时 cargo fallback 直连会挂死。只保留 source 两节，删 `[registry]` 节（保留则 cargo metadata 解析失败、fmt/clippy/test 全体起手即炸，表象与项目无关极易误诊）。rsproxy 大文件 crate 502 时切 USTC/aliyun sparse（索引通 ≠ 下载通）。
- **切源缓存不互通**：cargo 按 `<registry-host>-<hash>` 分缓存目录，换 source 即「全量重下」假象——同内容 .crate 校验和一致可直接 cp 复用；registry/src 删除后可从 cache 按需重解包（cache 完好即可）。
- **cargo 缓存假绿与指纹纪律**：编辑源码后 cargo test 可能 0.12s Finished 跑旧二进制（mtime/指纹竞态，MultiEdit 后高发）——touch 改动文件强制重编；mutants 与真实树共享 CARGO_TARGET_DIR 有跨路径指纹混淆产陈旧二进制——修产品码后先 touch 再全量回归。同链路命令 env 必须逐字一致（RUSTFLAGS/CARGO_* 漏带即指纹翻转全量重编爆盘）；RUSTFLAGS 用完即 unset，残留会散落 profraw/插桩产物。
- **lld 链接桥**：4G 内存沙箱 BFD ld 链接巨石测试二进制 SIGBUS——rust-lld 符号链接到 PATH 内 + config rustflags；`-C fuse-ld=lld` 已被新 nightly 移除，替代 `-Z unstable-options -C linker-features=+lld`（nightly only），探针=单文件编译运行。

## 沙箱与会话纪律

- **交互通道的长调用 120s 自动转托管**：长前台命令（全量测试/插桩跑测）会被交互工具层在约 120s 时转入托管继续运行并以完成通知回传——命令本体（timeout 包裹的前台进程）未被杀死，转托管 ≠ 中断；恢复动作 = 等完成通知或按落盘日志（tee 尾行）判进度，不要因转托管误判失败而重跑第二实例（并行实例会写重叠产物）。发起长命令时显式把调用超时放大（如 600s）可保持全程前台。
- **后台进程必被回收（前台分块唯一稳态）**：nohup/setsid/disown 起的后台进程在工具调用间隙被按进程组+会话双清理回收；单调用阻塞 ≥8-10 分钟触发 context canceled，短窗 ≤5.5 分钟稳定——长构建/长批量唯一稳态 = 前台分块（timeout ≤590s 分块，cargo 增量跨块推进；测试 `-j` 属 cargo 侧放 `--` 之前）。调用被取消 ≠ 进程死亡：先 pgrep -af "cargo|rustc" + 查日志尾部（0 字节日志才是被回收信号）再决定等待/补跑，勿盲目双跑（并行实例曾存活写重叠条目）。executor 中途重启截断前台命令但进程树可能存活——重启后先 ps 确认归属。被杀段产物视为零：其运行期写入的 target 产物失效，续跑前复核新鲜度。
- **PATH/env 不跨会话不跨调用持久（丢注入 vs 丢本体判别）**：新 shell cwd 回会话根、PATH 不含 ~/.cargo/bin ~/.local/bin（`cargo: command not found` ≠ 未安装——工具链本体完好，丢的是注入）：which 失败先 export PATH 再探针 --version，别急着重装。每条 Bash 调用即新 shell，env 随每条命令显式重 export；clone/写盘一律绝对路径或显式 cd。
- **begin/complete 纪律**：begin 输出禁管道截断（`| head` 触发 SIGPIPE 在写 session 状态前中断，complete 报「没有进行中的会话」）——重定向文件再看；begin 入口清空 `.work/tmp/`（重定向目标放 tmp/ 会被自己删掉）——日志/中间产物放 `.work/` 根不入 tmp/。heredoc python 写文件不持久化三连：写后 fsync + 本进程读回布尔探针 + 外部 rg 复核，仍不符用行索引重写再验。
- **追加型探针先核验目标文件存在**：`printf >> 文件` 对不存在路径会静默创建新文件（`>>` 语义即 create-or-append）——阳性对照探针注入前先 `git ls-files`/`ls` 核验目标在位；探针移除还原以 `git status` untracked 清点为准（untracked 新文件 = 误创建残留，`git diff` 看不到），不凭 sed 删行行数推断还原完成；多轮追加的探针要按内容锚点（函数名）清理而非按行数倒删。
- **每轮 complete 后归档即时复制持久区**（/home/z/my-project 或 download/），不等攒批——沙箱整机回收/重置多轮发生（/home/z 下非持久挂载全丢、my-project 持久），归档即备份，可 tar 解包原样重建工作区。恢复后先比对「最近归档 vs 现有 project/」以更新者为准（归档新则逐文件 cp + diff -rq 清零校验）。.tools/ 不随归档/git 流转，每会话按 handoff 清单重建。clone/mv 前先 ls 探前会话工作区在位性（存在即沿用；mv 目标已存在会嵌套进旧树）。
- **仓库落位路径是断言几何的一部分**：必须落 `/home/z/swarm-ezr2`（feature_path 逐字同值跨沙箱、套件断言按短路径屏宽设计，深路径致 toast 截断假红）；APS manifest 钉死旧路径时 `ln -sfn` 符号链接桥接后 feature_path 逐字一致可复用守恒。
- **落位目录与会话克隆的联动陷阱**：本沙箱曾观测 `/home/z/my-project/swarm-ezr2` 预置副本与另一路径的克隆内容联动——删除会话克隆连带清空落位目录副本（两路径疑共享 overlay 存储）。纪律：落位目录必须自持（直接 `git clone` 到落位路径，不以复制/跨目录引用代替）；删除任一克隆前先核对落位目录完整性（`git -C <落位> status` + 关键文件存在）；联动清空后恢复 = 向落位路径重克隆（GitHub HEAD + 工作树干净时零数据损失）。
- **残留进程/fixture 生命周期与孤儿清点**：harness tracker/seeder 是会话级临时进程不随 complete 存活——每会话首跑套件前先清点孤儿进程（`ss -tlnp` 看端口占用 + pkill -9 -f "target/debug/ezr"）：孤儿占端口（AddrInUse「tracker 提前退出」假红）也占盘、争 CPU 扭曲限速测速。长基准一律「拉起→使用→pkill」单调用一条龙。
- **TTY/PTY 形态**：ezr CLI 无 TTY 直跑 = ENXIO exit 1（TUI 初始化即败）——CLI 臂验证必须 PTY 起动，否则全体值同败锚失效。PTY 对 \x7f 退格连发投递上限 ≈2 字节/批（char 类 burst 无此限）；ESC 序列连发也丢字节（bracketed paste 19B 单发整段无效）——runner 粘贴统一三段分片（起标/载荷/止标各一写+pump），逐字节写破坏 crossterm 解析。脚本默认路径未构建时子进程秒退 → 全屏空白全 FAIL 假象（显式传 debug 二进制路径）。

## 9.9G 小盘磁盘管理

- **ENOSPC/SIGBUS/StorageFull 同根因连坐**：os error 28、链接期 SIGBUS、testenv StorageFull 假 FAIL、mini_http_tracker 写日志静默崩死——多为磁盘满伪失败。判据：编译/链接/测试错误但代码未改 + df 高水位 → 先清盘再归因；资源性失败单跑全绿即证，不得当回归修。磁盘满直接拖慢构建——构建异常变慢先查 df。cc failed「假编译错误」、clippy rmeta 临时目录失败、测试套件批量红而单跑绿，均是同族。
- **分层清理口径（按序）**：① `target/debug/incremental` 最大可再生（CARGO_INCREMENTAL=0 只防新增不清旧，需手动 rm）；② target/debug/build 与 deps 下测试二进制（无扩展名单个 20M-数百M；nightly 新布局落 `build/<crate>/<hash>/out/`）——已验证套件按名 find 删除（重链分钟级远优于构建挂死）；同 inode 硬链：deps 内同名删除连带顶层 binary；③ ~/.cargo/registry/src 可删（cache 完好即可按需重解包）；④ cov-target（~1-2.5G）、mutants scratch/mtarget（~2G）、/tmp/qa-* 与 /tmp/ezr-* 残留用后即删；⑤ 爆盘后 rustc 半成品 .tmpXXXX 孤儿文件可删；⑥ 同名 rlib 按名去重保最新代（按 `lib<name>-<hash>.rlib` 形态分组删旧代），单次回收数百 M。venv 内无关 ML 大包属其他会话面不清理。
- **全量测试压盘三件套**：`CARGO_INCREMENTAL=0 + CARGO_PROFILE_DEV_DEBUG=0 [+ CARGO_PROFILE_TEST_DEBUG=0]` 全程每命令显式 export（漏带一次即指纹翻转全量 debug=2 重编二次爆盘）；DEBUG=0 下全量 16 目标 target 仅 ~1.4G（默认 debuginfo 冲 6.5G+ 爆盘）。strip=symbols 与不带 strip 不可中途切换（指纹翻转=全依赖重编爆盘）。分相纪律：build→clean→clippy→clean→test 相间清理；回归/度量/变异三阶段不可并存；每两个套件查一次 df，<1.5G 门槛先清。
- **overlayfs 预装层删除不释放 df**：rm 下层预装文件只落 whiteout 不释放 df（du 减 df 不减）——腾盘只对上层新增产物有效。`/home/z/projects` 挂载点与 /home/z 不同设备：mv 跨设备退化为 copy+delete，磁盘不足半途而废文件分裂——先清可再生大头再 rsync --remove-source-files 续迁，最后补符号链接。
- **插桩/覆盖率隔离口径**：cov-target 用 `CARGO_TARGET_DIR` 隔离 + line-tables-only debuginfo + 用后即删；LLVM_PROFILE_FILE 必须显式注入（cargo test 子进程不继承，profraw 落 cwd 污染 git status——交付前 rm -f default_*.profraw）；可靠采集 = 直跑测试二进制显式注入 profraw 路径，磁盘紧张时直跑二进制是零 cargo 通路；cargo-llvm-cov 在 CARGO_TARGET_DIR 下再套 `llvm-cov-target/` 层（测试二进制落 `<TARGET>/llvm-cov-target/debug/build/<crate>/<hash>/out/`，直采按此找路径）；profraw/profdata 采集后立即删。错误采集（继承失败）行覆盖 8.3% vs 正确 94.6%。

## 工具装机（bb·APS·PMD·mutants·llvm-cov·Go·pip）

- **GitHub 大资产下载通用协议**：先 api.github.com releases 资产清单实名确认（资产名随版本漂移：bb 实名 `babashka-<v>-linux-amd64-static.tar.gz` 非 .tar.xz；cargo-mutants/llvm-cov 实名无版本前缀 `cargo-llvm-cov-x86_64-unknown-linux-gnu.tar.gz`；PMD 实名 `pmd-dist-<v>-bin.zip` 且 tag=`pmd_releases/<v>` 非 v 前缀）→ 代理前缀直链下载 → 完整性探针（zipfile.testzip / magic bytes 1f 8b；三种失败体先分流：9 字节 "Not Found" 体=实名 404、41KB HTML=反爬页、超时截断=续传补齐）→ chmod +x（zip 不保执行位）→ 最小探针（--version）确认在位再进正式流程——安装链每步独立验证。PMD 解包根目录名 pmd-bin-<v> 与资产名不一致。
- **bb（babashka）与 APS**：静态二进制落 .tools/bin/bb，调用前 export PATH；bb 不在 PATH 时 APS worker 测试面 Exec ENOENT 假红。APS 工具必须在 APS 仓库目录内调用（bb.edn 任务相对解析，仓库外报 `File does not exist` exit 1）：`(cd .tools/Acceptance-Pipeline-Specification && bb gherkin-parser <abs-feature> <abs-out>.json)`；APS 双位置参数：parser `<feature> <out>.json`、dry-checker `<ir> <out>.dry.json`（dry-checker 输入是 parser 的 IR JSON，直接喂 feature 报 JSON 解析错）；`$PWD` 陷阱：cd 后展开为 APS 目录——仓库内路径先 `REPO=$PWD` 固定变量再引用。bb System/exit 丢弃未 flush 的 stdout（exit 非零+stdout 零字节+产物已落盘 = 先怀疑此缺陷再怀疑运行失败）。mutator 等价过滤器仅 bb 版实现——回退 Go 备用路径时过滤不生效、等价体如实回现为幸存（安全失败模式，须 handoff 登记）。
- **PMD CPD（Rust 可用 DRY 扫描器；jscpd npm 版 rust tokenizer 缺失不可用）**：gh-proxy 直链 pmd-dist-<v>-bin.zip（~134MB；bin.zip 只存在于 GitHub release）→ 解包 chmod bin/pmd → java 21 直跑。`pmd cpd --dir/-d src --language rust --minimum-tokens 70`：目录参数版本间漂移，先 --help 再用；无 -l 时默认 registry=java 全忽略、0 组假绿——必须 `-l rust`；EXIT=4=有克隆属正常；csv 每行一组。阳性对照后方可采信空结果。产品/测试克隆按 `#[cfg(test)]` 后 mod 起始行划界（回看窗会把巨型 tests mod 内 fixture 误判为产品克隆）。
- **cargo-mutants / cargo-llvm-cov 预编译直链**：api.github.com 清单 + gh-proxy/ghfast 前缀下载 release tar.gz（秒级，比 cargo install 编译快一个量级）；tar 包内无目录壳（包根即二进制）落 ~/.cargo/bin 或 ~/.local/bin；必须 cargo 子命令形态调用（直调报 unexpected argument）。镜像无预编译时 `cargo install --locked` 备选（需 RUSTUP_TOOLCHAIN=钉版 env）。llvm-cov 分段管线：--no-report 构建跑测、`--no-run --lcov --output-path` 出报告（--no-run 即报告模式，与 --no-report 互斥）；report 默认只出主包 SF，`-p libtorrent` 定向重出双份合并分析。
- **llvm-tools-preview 静默解包失败唯一解**：downloading 且 rc=0 但二进制不落盘、组件清单已登记 installed——uninstall/add 循环无效（add 见清单跳过安装），唯一出路 = rustup toolchain uninstall + reinstall（--component 装时一次性带上）；llvm-profdata/llvm-cov 直取工具链 `lib/rustlib/x86_64-unknown-linux-gnu/bin/`。
- **Go 兜底路径（bb 阻断期 APS 权威验证）**：aliyun golang 镜像下载解压 .tools/go + APS 仓 `git clone --depth 1` + `GOPROXY=https://goproxy.cn,direct go build -o .work/tmp/gherkin-<名> ./cmd/<名>` 秒级出静态二进制（APS 仓自带 cmd/ 三件与 bb.edn 三任务等价，调用口径同）。
- **pip 走阿里云**：`pip config set global.index-url https://mirrors.aliyun.com/pypi/simple/`——官方 PyPI 直连卡死、TUNA PyPI packages 403（同一镜像站不同服务可达性不同，逐服务探测不一票否决）。QA 依赖：pyte/wcwidth/torf 普通 pip；libtorrent 钉版 wheel（`libtorrent==2.1.3` + `--only-binary :all:`，cp312 manylinux wheel 直装；源码编译 300s 超时勿试）；bencodepy 纯 sdist 无 wheel（与 `--only-binary :all:` 冲突报 404 排除，需分两条装）。pyte 无 __version__ 属性（存在性探针用 import 成功）。venv（/home/z/.venv）跨会话存活但包可能丢——先 import 探针再补装；live 测试 PATH 前置 venv bin。

## 网络通道

- **GitHub 直连间歇不可用 → gh-proxy.com/ghfast.top 前缀**：git clone（443 超时/GnuTLS -110/HTTP2 framing 报错——`-c http.version=HTTP/1.1` 一次过）与 release 资产下载均间歇失败，先重试 2-4 次再切镜像；两个前缀逐轮漂移——大资产下载前先对候选前缀各做 10s 速测择优，再 `-C -` 断点续传（同 URL 先续传再考虑换镜像；续传时换前缀无缝，已下载段字节相同）。代理 403/404 ≠ 续传不可用——直接 -C - 试传一段再下结论；下载前先 HEAD/content-length 预检预算时间。
- **api.github.com 与 codeload 分层**：api.github.com releases 清单多数轮直连可用（经 gh-proxy 中转会触发其 rate limit；直连 rate-limit 时反向经 gh-proxy 取清单同样可行——两向都可能限流，当期探针为准）；raw.githubusercontent.com curl 通道多轮 reset 不可用 → 取大仓库/参考源走 `git clone --depth 1 --filter=blob:none --sparse` 或 codeload.github.com tarball（分支名先查 default_branch——404 响应体不报 curl 错，须 file/解压探针核证）；历史版本 `git ls-remote --tags` 拿全标签再挑 + `git fetch --depth 1 origin tag <tag>`；浅克隆 fetch-by-SHA 需全 40 位 SHA（短 SHA 报 couldn't find remote ref——先 api.github.com 解析完整 SHA）。web 取证通道分层：WebFetch 可达 raw（15 次/轮配额、~30KB 截断）；grep.app/sourcegraph 公开 API 尽力而为不作依赖路径；大文件定位优先 codeload tarball 本地检索。
- **公网 DNS 污染与 DHT bootstrap 可达性探针**：UDP/TCP DNS 查询被注入假 IP（逐次轮换）或 RST——污染在传输路径非本地 resolver；域名「解析成功」≠节点活着（假 IP 也解析成功）。换 bootstrap 前先跑探针甄别可达性（Python UDP 探针绑定 6881 发 find_node 看响应）。qBt DEFAULT_DHT_BOOTSTRAP_NODES = dht.libtorrent.org:25401 + dht.transmissionbt.com:6881 + router.bt.ouinet.work:6881 为权威口径（污染网络下可用 bootstrap 1→2）。
- **沙箱多播可达性判别（六形态探针）**：join+send 钉定同一具体接口 + IP_MULTICAST_LOOP=1 即双向可达；默认路由/ANY 形态零收包；IPv6 ff15::/8 默认可达。接收 socket 绑目的端口（多播按目的端口寻址）。「永久 S」类登记须每轮复核环境前提，前提变化即可解 S。
- **lan_bench/proxy 端口段**：代理监听 17905、seeder 绑 127.0.0.2:17903、tracker 17901（only-static 模式 UDP tracker 不起——announce-list 里 udp:// 失败退避无碍），与 QA fixture 端口段不冲突。
- **沙箱出网对 BT peer 交换的 RST/注入干扰**：元数据交换阶段 ut_metadata 请求后 1s 内 RST/EOF、流内垃圾帧注入（超长长度前缀，ezr 以消息超长拒绝分配防护）；干扰与 infohash/对端组合相关非全有全无。判据：沙箱内「失败」结论须独立实现（Python 探针）与 ezr 双双失败才可采信为网络干扰，单侧失败先归因实现；最终验收以操作者实机复测为准（live 测试 #[ignore] 三件套作实网探针）。

## 显示伪象与工具通道陷阱

- **终端/管道吞 `[h]/[m]/[/]` 序列（显示 ≠ 内容）**：Bash 回显中 `#[must_use]`→`#ust_use]`、`[http]`→`ttp]`（rg/sed/cat/python repr/git diff 全中招）——极易误判文件损坏。判别法：①布尔探针 `python3 -c "print('[http]' in open(f).read())"` 输出 True/False 不回显可疑序列；②完整验证行真值用码点数字序列 `print([ord(c) for c in line])`（数字与逗号不受改写）；③字节级终审 od -c / bytes.hex()；④磁盘真损坏唯一判据 = python 负向前瞻 `(?<!\[h)ttp\]` 计数（`ttp]` 是 `[http]` 的子串，朴素 grep 假阳性数十行）。看到 ttp] 先怀疑显示伪影，不做「修复」；Edit old_str 按磁盘真字节写（"ttp]" 永不匹配磁盘上的 "[http]"）。
- **工具调用输入/输出双向文本改写**：chat 通道编辑时输入内容中 `[bt]/[http]` 被改写，Edit old_str 永不匹配；工具输出显示的文件内容同样被反向改写——锚点字符串一律运行时拼接（`'[' + 'http' + ']'`）或 chr(91)/base64 载荷，含 `[h` 起始序列的字符串字面量写入后必须 od 复核；不信任何一侧显示文本，bytes hex 才是终审。MultiEdit「报失败但部分应用」非原子——关键编辑后 rg/读回布尔探针逐处核验不信工具返回值；锚点复杂时 python 行索引重写。
- **chat 面板通道能力漂移**：选择题面板可用性逐会话漂移——Inversion 开工先探面板可用性，可用即面板问答（多题合并一次发出），不可用再按受限退化（编号清单+操作者单条消息回复一轮收齐）；操作者 chat 追加指令即时覆盖面板答案；通道形态如实记 handoff。

## 会话恢复与中断

- **中断恢复四步仪式**：①pkill -9 清全部残留（cargo/rustc/run_chunk/ezr/tracker/fixture）②账目查重（wc -l 结果 CSV + uniq -d 查重复条目）③pristine/CSV 还原 scratch ④按断点续跑（每段尾部 echo 进度行/wc -l 作断点锚）。
- **孤儿进程清点（先杀进程再删状态）**：中断/重启/接手会话后先 `pgrep -af "cargo|rustc|run_chunk"` + `ss -tlnp` 清点孤儿（占端口占盘争 CPU），再处理状态文件；timeout 包裹的套件被取消后常实际跑完并落盘——先查日志 result 行再决定补跑。
- **home 快照回滚判别与恢复次序**：venv 偶发丢包 + ~/.cargo、~/.rustup 清空 + 项目目录幸存 = home 快照回滚。恢复次序：①rsproxy 重装 rustup（钉版 minimal+rustfmt/clippy）②重写 ~/.cargo/config.toml（rsproxy sparse）③aliyun pip 补装 QA 依赖 ④项目 target 幸存则 cargo build 增量直通；每步 --version/import 探针确认。
- **.work/session 丢失恢复**：plan.md 与 .work/tmp 存活时严禁 begin 重建（begin 第一步清空 .work/tmp 连带毁掉运行时状态）——按 begin 写盘格式手工重建 .work/session 六字段后 complete 无损恢复；.work/tmp 无珍贵状态时凭 plan.md 勾选状态重 begin 同角色亦可。RAG 索引（.work/rag）属会话级运行时中断即丢——直接重建再检索。
- **timeout 贴边判据**：窗口/裸耗时倍率 ≥3 且日志有 >60s running 行 = 真挂起（无需复跑）；倍率 ≈1 才放大窗口重跑。磁盘 98% 满的批量假红指纹：失败集中于 fixture 建文件测试 + StorageFull，单跑全绿即资源性失败——先 df 再单跑归因，不当回归修。
- **执行器重启会清空工作区内容且时刻可能发生**：两次调用间隙工作区内容可整体消失（mount/glitch 非删除指令所致），随后另一处「副本」被 rm -rf 即唯一物理树丢失——两目录 diff 完全一致恰是同一物理树的证据，删除任一副本前必须核实两侧非同 inode/非符号链接（ls -la 看箭头、stat 比对 inode），唯一副本删除前先异地完整拷贝。Shell cwd 位于被删目录内时全部 Bash 调用 os error 2 连 echo 都失败（shell 起不来非命令失败）；解锁法 = 用 Write 工具向被删路径写占位文件重建目录链（Write 自动建父目录，不受 shell 依赖）。cargo test 中途被重启截断时进程树常存活——pgrep 探针 + 周期轮询等待退出，结果丢失（管道断裂无日志）才带落盘日志补跑，勿盲目双跑。

## cargo-mutants 陈旧副本陷阱（hardender 20261224 新增）

- **cargo-mutants copy 模式可能复用陈旧构建副本**：kill 中断后重入，build_dir（/tmp/cargo-mutants-ezr-*.tmp）若残留同名目录会被复用且源不刷新——表现为突变场景日志的测试数 < 当前套件真实数（本轮 30 vs 32），该批判定全部无效。防御：每次 cargo-mutants 调用前 `rm -rf /tmp/cargo-mutants-ezr-*.tmp`；每轮首看 baseline.log 的 `test result` 行核测试总数与当前套件一致；账本可按目录整体封存重跑（outcomes.json 只反映单次调用，跨轮并集需自维护）。
- outcomes.json/missed.txt/caught.txt 是单次调用账本；跨 chunk 权威账 = previously_caught.txt（caught 并集，下轮启动时合并）+ missed 每轮全量重跑。exit 码：0 全灭、2 有幸存、1 疑异常（本轮实测 exit=1 = 中断错误路径，需查日志 ERROR interrupted）。

## cargo 配置 rustflags 与 mutants 账目补充（20261224-2）

- **config rustflags 数组项禁内嵌空格**：`[build] rustflags` 数组写成 `"-Z unstable-options"`/`"-C linker-features=+lld"` 会把旗标值带前导空格传给 rustc（报 unknown unstable option: ` unstable-options`）——必须写紧凑形 `-Zunstable-options`、`-Clinker-features=+lld`；两个旗标逐个踩坑，报错只在正式 cargo run 探针出现（rustc --print 起手即炸）。
- **mutants stdout 判定行会因 SIGTERM 缓冲丢失**：timeout 截断的 cargo-mutants 调用，stdout 只剩早期已 flush 的判定行（表象 = 整块只跑 1-2 点），实际进度以落盘账本为准——caught.txt/previously_caught.txt/missed.txt 与 debug.log（含逐场景 build/test 耗时与 trace）才是权威，勿凭 chunk 日志行数估进度；--iterate 的 "Iteration excludes N" 行 + 账本 txt 计数是真实推进证据。
- **镜像测速三轴当轮复测实例**：本轮 rsproxy 6.4MB/s 全场第一（GitHub 直连也 4.7-7.6MB/s 可用，ghproxy 系反而慢）；api.github.com 共享出口 IP 限流常态化，release 资产实名改走 releases/expanded_assets HTML 页 grep 提取，绕开 API 配额。

## cargo-mutants 分块账本与排除集语义（20261224-3 追加）

- **共享 CARGO_TARGET_DIR 跨调用指纹污染窄面账目**：分块续跑（同 -o 目录多调用）下，被测文件 revert 保留原 mtime + 共享 target 指纹判新鲜 → 陈旧二进制复用进判定，同位点跨调用判定翻转（先 MISSED 后 caught），窄面漏点集合不可信。处置：runner 每块前 `touch` 被测文件强制指纹失效；发现判定矛盾时用小 -F 单点干净探针（看场景日志测试数=当前套件数 + 判定）仲裁；账目以 touch 纪律后的干净重建轮为准，污染期判定全部作废重跑。
- **账目 txt 是单调用账本，-E 排除集必须自持久化**：caught.txt/missed.txt/timeout.txt 每次调用重写，previously_caught.txt 只累积 caught——滚动 -E 排除的 missed/timeout 从后续轮账面静默消失（union 数倒退假象）。正确姿势：自维护跨调用 judged-all 全名清单（每轮把五个 txt 并入 sort -u）与 missed+timeout 排除集文件；并集账 = 持久清单，不读单轮 txt。
- **-E 位点分组排除会漏判同位点未判兄弟，名字级对账替代收敛轮**：-E 按 file:line:col 分组排除，同位点未判兄弟被静默跳过；无 -E 收敛轮在挂起主导文件会整窗空转不可行。替代：`cargo mutants --list` 全名清单 vs judged-all 集合差 = 0 即完整性证明（比位点对账更严），缺口位点再 -F 定向补判。
- **挂起主导文件（代理/异步 io::copy 族）timeout 口径**：突变体挂起烧满 timeout 是 legit 检出（非工具故障），但 120s 默认使单点成本失控。处置：--timeout 降至套件裸耗时的 ~6000×（本例 0.01s 套件 → 30s），挂起检出语义不变（timeout ≠ survivor）。

## cargo-mutants 分块 runner 三坑与提速实证（20261225-2 追加）

- **参数化 runner 的 --file 必须从工作区根拼 src/ 前缀**：runner 内变量存「src/ 下相对片段」再 `--file "src/$SRC"`——变量误存裸相对路径即静默 0 命中 exit 0「No mutants found」（§88 原型陷阱在参数化形态复发；防御 = DRY_RUN 打印最终 argv 对比）。
- **-E 空正则匹配一切 → Found 0**：REG 生成失败（python 静默异常）时 `-E ""` 把全部位点排除且 exit 0 无告警——runner 必须守卫「REG 为空即中止」；诊断落独立文件（chunk 日志会被 cargo `>` 截断覆盖）。
- **跨块并集 = U_prev ∪ 当前账 txt ∪ .old 账 txt**：单块 caught.txt/missed.txt 每次调用重写、previously_caught 只在工具内部合并且 SIGTERM 块不一定累积——权威并集必须自维护并合并 mutants.out.old；SIGTERM 下 stdout 判定行缓冲丢失但账本 txt 已落盘，以落盘为准。
- **专用 CARGO_TARGET_DIR 提速实证**：指向 `.work/tmp/mutants-target`（与真实树隔离、跨 scratch 路径键控）+ 每块 rm scratch —— 冷依赖编译 374s → 每块 baseline 30s，吞吐 5-6 点/块 → 16-20 点/块。
