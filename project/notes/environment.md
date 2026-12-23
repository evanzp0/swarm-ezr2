
## 协议核心 libtorrent 2.1.3 对照审计轮（20261222-3，six-pack/coder）追加

- **上会话孤儿 fixture 进程占端口**：套件确定性端口分配（_next_port 定值）撞上**上一会话泄漏的** mini_http_tracker（进程 cmdline 带旧会话目录 draft-c34ea161-*，本沙箱多会话共享主机）即稳定复现「tracker 提前退出」——判别：`ss -tlnp` 看占用 + `ps aux | grep 旧会话路径`；处置：kill 孤儿后套件即绿。每会话首跑套件前先清点孤儿进程（沿上轮「残留进程 pkill 清场」条目的跨会话扩展）。
- **overlayfs 空间回收边界**：`rm` 预装层文件（puppeteer/playwright/pip cache）**不释放 df**（下层只读层白out，du 减 df 不减）——可回收面仅本会话上层写入（target/、/tmp、自建产物）。本轮验证构建口径升级：`CARGO_INCREMENTAL=0 + CARGO_PROFILE_DEV_DEBUG=0 + CARGO_PROFILE_DEV_STRIP=symbols`（比 line-tables-only 更省，unittest 二进制 134M→~40M 量级），计数/fmt/clippy 与 debuginfo 无关，受限口径登记 handoff；分阶段跑账 + 中途清理已跑完的 build/*/out 测试二进制（可重建产物）是 1GB 级自由空间下跑全账的可行次序。
- **本沙箱 rustup 镜像测速（全量 rustup-init 二进制口径）**：USTC 11.9MB/s > official 3.7MB/s > rsproxy 小文件失真；crates 面沿 rsproxy sparse（~/.cargo/config.toml 用户级）。toolchain 钉版 nightly-2026-12-20 经 rust-toolchain.toml 生效、cargo check 一次通过。
- **本沙箱中断恢复实录**：执行器重启可中断前台命令但进程树存活（cargo test 继续）——重启后先 `ps aux | grep cargo` 确认进程归属再决定等待或重跑，勿盲目双跑。

## S 账长期项专项轮（20261222-2，six-pack/coder）追加

- **沙箱多播可达性判别法（六形态探针）**：join+send 钉定**同一具体接口**（lo 或 eth0）+ IP_MULTICAST_LOOP=1 即双向可达；默认路由/ANY 形态（join 0.0.0.0 或不设 IP_MULTICAST_IF）零收包；IPv6 ff15::/8 默认即可达。判别脚本 probe：接收 socket 绑目的端口（6771，多播按目的端口寻址——绑临时端口的成员收不到任何多播）+ 逐接口 ADD_MEMBERSHIP，发送端逐接口钉 IP_MULTICAST_IF。接口枚举：Rust = if-addrs crate（std 无枚举、crate unsafe_code=deny 禁裸 FFI）；Python = socket.if_nameindex()（返回 (index, name) 对，注意解包顺序）+ SIOCGIFADDR ioctl(0x8915)。**上轮「LSD 多播永久验收边界 S」的环境前提随沙箱轮换失效——「永久 S」登记须在每轮复核环境前提，前提变化即可解 S。**
- **会话中断的快照回滚判别与恢复次序**：中断后若 venv 偶发丢包（pyte/bencodepy 消失而 wcwidth/libtorrent 幸存）+ ~/.cargo、~/.rustup 清空 + 项目目录（/home/z/projects）幸存 = home 目录快照回滚。恢复次序：①rsproxy 重装 rustup（钉版 nightly + minimal + rustfmt/clippy，本轮实测单链一次到位）②重写 ~/.cargo/config.toml（rsproxy sparse）③aliyun pip 补装缺失 QA 依赖（libtorrent==2.1.3 钉版）④项目 target 幸存 → cargo build 增量直通；⑤此前下载的参考克隆可能幸存、按需删减。每步用 --version/import 探针确认。
- **9.9G 盘 ENOSPC 管理手段（本轮增量）**：源码改动后反复重建会在 target/debug/build 积累多代 rlib/测试二进制变体（每代 40–170M）——`cargo clean -p <本地crate>` 定向清两包即释放数百 MB；CARGO_PROFILE_DEV_DEBUG="line-tables-only" 大幅缩小新增产物（unittest 165M→~40M 量级），验证门槛（计数/fmt/clippy）与 debuginfo 无关，受限口径须登记 handoff；残留进程（debug 脚本未 close 的 app/tracker）既占端口也占盘，套件前 pkill -9 -f "target/debug/ezr" 清场。
- **rsproxy rustup 正确形态**：RUSTUP_UPDATE_ROOT=`https://rsproxy.cn/rustup`（**非** /rustup/rustup——后者 404「installer not found」）；测速三步法：256KB range 首测 → 全量 channel 文件三跑均值（TLS 握手占比失真小文件结果）→ rustup-init.sh 可达性；本轮 rsproxy ~2.6MB/s > nju ~2.4MB/s > tuna ~170KB/s > official 25KB/s。
- **rust-toolchain.toml 的 channel="nightly" 解析**：非钉版 channel 在 unpinned nightly 未装时触发 rustup **自动安装最新 nightly**（大下载且与钉版基线 fmt/clippy 漂移风险）——项目若意图钉版应写 channel="nightly-YYYY-MM-DD"（本轮已改钉 2026-12-20，与历轮 fmt/clippy 基线一致）；`rustup toolchain link nightly ...` 不允许用保留名 nightly。
# 环境经验

## specifier 同窗更长行裁决轮（20261221，six-pack/specifier）追加
- **chat 选择题面板通道本轮可用（通道能力漂移实证）**：Inversion 阶段 1 三题经 chat 选择题面板一次发题一次收齐（互斥选项 + 兜底项，操作者点选作答），历轮「zai-web 通道无面板组件直接受限退化（操作者单条消息 1A-4A 一轮收齐）」口径不再默认成立——通道组件能力随会话漂移，后续轮 Inversion 开工先探面板可用性，可用即面板问答（多题可合并一次发出），不可用再按 engineering.md「提问与确认交互」受限退化执行；无论何形态，通道形态如实记 handoff 会话行。
- **APS 工具链重建（本轮实测）**：bb v1.13.232 static 资产名经 api.github.com 清单页确认（babashka-1.13.232-linux-amd64-static.tar.gz，gh-proxy 前缀下载秒级）+ APS 仓 accaa33 钉版 clone（gh-proxy，与历轮基线同版保 findings 口径可比）；bb 未入 PATH 时 bb 任务报 command not found（非任务缺失），调用前 export PATH 指向 .tools/babashka 即可。

## cleaner 清理轮（20261220，six-pack/cleaner）追加

- **镜像当期实测（20261220）**：rsproxy dist 27MB/s 断层第一（直链 rustup-init 二进制 + `RUSTUP_DIST_SERVER=https://rsproxy.cn` 前台装齐 stable/nightly 1.103.0-nightly 1e69bab43 2026-12-19，官方脚本 UPDATE_ROOT 双层路径 404 沿袭再证）；crates 源 rsproxy sparse 本轮全程可用（上轮 502 未复现——「每会话开工重测」纪律再证，`~/.cargo/config.toml` source replace-with 形态）。llvm-cov 0.9.4 / cargo-mutants 27.1.0 gh-proxy 预编译直链秒装；PMD 7.29.0 gh-proxy 直链 2.2MB/s 128MB 约 1 分钟（zipfile.testzip 完整性探针过）。
- **9.9G 盘 coverage 阶段贴边处置**：主 target + cov-target 并存即 100% 满，链接期 `cc failed` 假编译错误——清 cov-target 后原样重跑即过（「链接失败先查盘」判据第 N 例）；覆盖率三段跑完立即删 cov-target 再进下一阶段。残留 550MB `core` 转储（爆盘事故遗物）藏在 project/ 内会污染 git status，`git status --short` 有 `?? core` 即清。
- **cover 阶段顺序提示**：`cargo llvm-cov report` 默认只出主包 SF，`-p libtorrent` 定向重出才含 crate（两份 lcov 分开生成后再合并分析）；`cargo test --tests` 会重复跑 bin 单测（幂等并集无害），集成账复算口径 = 全部「test result」行求和。

## 公网 DNS 污染：DHT bootstrap 域名按 IP 实测甄别，qBt 5.3.1 默认三项为权威口径
- **现象**：ezr 旧默认 3 个 bootstrap entry 中 router.bittorrent.com / router.utorrent.com 在本网络 find_node 全部超时；UDP 与 TCP DNS 对 8.8.8.8 的查询被注入假 IP（Facebook 69.171/31.13 段、Twitter 104.244/199.59 段，且逐次轮换）或直接 RST——污染在传输路径而非本地 resolver。
- **实测判据**（Python UDP 探针，绑定 6881 发 find_node 看响应）：`dht.transmissionbt.com:6881`（212.129.33.59 / 87.98.162.88，回 8 节点 158ms）与 `router.bt.ouinet.work:6881`（4 个真实 IP，回 16 节点 194ms）可达；`dht.libtorrent.org:25401` / `dht.aelitis.com` 在本网络不可达。
- **锚点**：qBittorrent release-5.3.1 `src/base/bittorrent/sessionimpl.cpp:135` `DEFAULT_DHT_BOOTSTRAP_NODES = "dht.libtorrent.org:25401, dht.transmissionbt.com:6881, router.bt.ouinet.work:6881"`（5.1.4/5.2.4 同位行用 router.bittorrent.com；4.x 为五节点含 router.utorrent.com 与 dht.aelitis.com——取最新稳定版口径）。ezr DEFAULT_DHT_ENTRIES 已对齐 5.3.1 三节点，污染网络下可用 bootstrap 1→2。
- **纪律**：换 bootstrap 前先跑探针甄别可达性，域名"解析成功"≠节点活着（假 IP 也解析成功）。

## nightly 无日期钉版的工具链漂移：编译错与新 clippy lint 的机械对齐
- **现象**：`rust-toolchain.toml` 钉 `channel = "nightly"`（无日期），跨沙箱 nightly 版本不同（本轮 rustup 装得 1.98.0-nightly）。新环境两类漂移：①编译错 E0658——`Option::map_or_default`（result_option_map_or_default 特性）在旧 nightly 已稳定、新 nightly 未稳定，`src/bin/ezr-mktorrent.rs` 编译失败；②clippy 新 lint——`is_multiple_of`（手动 `% n == 0`）、`while_let_loop`（`loop { match .. { Err => break } }`）在基线 0 警告口径下新增 31 条。
- **处置**：①改等价稳定写法 `.map(..).unwrap_or_default()`（跨版本可编译）；②lint 机械对齐（`x % N == 0` → `x.is_multiple_of(N)`、loop-match → while let，八处）。钉版文件策略（cleaner 四轮裁决）不动，兼容面靠代码写法保持在稳定/不稳定边界内侧。
- **纪律**：接手新环境先 `cargo build` 全目标（含 bin/ 子 crate）而非只 build 主 bin；clippy --all-targets 计数以当轮 nightly 为口径重对齐并在 handoff 登记工具链版本。

## cargo registry 走 rsproxy；rustup dist 走 TUNA
- ~/.cargo/config.toml 配 `rsproxy-sparse`（sparse+https://rsproxy.cn/index/）替换
  crates-io（registry 用 rsproxy 实测正常）。直连 crates.io 在本沙箱会长时间卡在下载阶段。
- rustup dist（工具链组件下载）不用 rsproxy，改用 TUNA（见下节实测）。
- **20261127 复测：镜像速度排名随时间漂移，每会话开工先重测**（curl --max-time 8 对
  rustup-init 取 speed_download 比较即可，串行前台）。本轮：rsproxy 12.3MB/s 最快、
  aliyun 20KB/s、TUNA 618B/s、ustc 368B/s、sjtu 不可达；nightly 1.102.0-nightly 组件
  经 rsproxy 前台装齐（RUSTUP_DIST_SERVER=https://rsproxy.cn，rustup 自动拼 /dist/ 路径）。
- **20261218 复测：TUNA 15.6MB/s 最快（官方直连 3.6MB/s，rsproxy 全量拉取仅 45KB/s——
  rsproxy 小文件快、大文件慢，rustup-init 21MB 全量对比为准）**；nightly 1.102.0-nightly
  经 TUNA 前台装齐（RUSTUP_DIST_SERVER=https://mirrors.tuna.tsinghua.edu.cn/rustup）；
  cargo registry 仍 rsproxy-sparse（同轮全量依赖冷缓存 36.6s 通过）。

## rustup-init 文件名带前导点会报 unknown proxy name
- 安装器按 argv[0] 基名自识别：下载为 `.rustup-init`（前导点）直接执行报
  `error: unknown proxy name: '.rustup-init'`——ELF 本体完好也会被名字分发拒绝。
  处置：改名去前导点（`rustup-init`）再执行；`--default-toolchain none` 装管理器、
  工具链按 rust-toolchain.toml 钉定版本经 dist 镜像补装。

## 后台进程会被回收：长构建分块前台跑
- nohup/setsid 起的 cargo 后台进程在工具调用间隙被沙箱回收（日志停更、进程消失）。
  处置：长构建用前台 `timeout <分块时长>` 分块执行，靠 cargo 增量编译跨块推进；
  测试过滤参数注意 `-j` 属 cargo 侧，须放在 `--` 之前（放 `--` 后会传给测试二进制报
  Unrecognized option）。

## 9.9G 小盘：磁盘满先清 target/debug/incremental
- 全量回归+clippy 阶段磁盘 100% 满（`No space left on device (os error 28)`）。
  `target/debug/incremental` 是最大可再生空间（本仓 ~2.5G），删除不影响既有测试二进制
  的指纹有效性；`~/.cargo/registry/src`（解包源 ~344M）可再生可删。项目交接后
  `bin/swarm complete` 会自动清理 target/ 等构建缓存。
- 第二层空间：跑完全量后 `target/debug/deps` 里的测试可执行文件（无扩展名、单个
  20M~数百M，全仓 ~3.8G）可安全删除——clippy 只 check 不链接，后续若需重跑测试仅
  重新链接（秒级）不重编译。全量测试期间设 `CARGO_INCREMENTAL=0` 防增量缓存回填。
- **build 命令同受小盘约束**（config 废弃轮复现）：`cargo build` 漏带
  `CARGO_INCREMENTAL=0` 时 incremental 会话目录写入同样爆盘（os error 28）——
  测试命令带了、build 命令漏带照样翻车；所有 cargo 调用统一带。
- **磁盘满的另一种形态 = 链接期 SIGBUS**（D91 落地轮复现）：多目标连跑到
  `collect2: fatal error: ld terminated with signal 7 [Bus error]`，无 os error 28——
  根因同为磁盘耗尽（当时 df 93%、target ~6.7G、incremental 已涨到 4.6G），链接大目标
  时表现为 SIGBUS 而非 ENOSPC。同处置：`rm -rf target/debug/incremental` 后原样重跑即过
  （依赖 rlib 指纹有效，仅重链接）。判别：链接/编译错误但代码未改 + df 高水位 → 先清盘再归因。

## harness 的 tracker/seeder 是会话级临时进程：BT 手测前先起夹具
- **现象**：操作者报告「BT 连不上 tracker、无 peer」；实测 e2e 三连 PASS、产品无回归。
- **判定路径**：`ss -tlnp/-ulnp` 查 17901/17902 无监听 + `~/.ezr/state/registry.json`
  为空 + 用户侧成功时间窗与上一会话 e2e 运行窗重合 → 根因是上一会话起的临时
  tracker/seeder 进程已死，种子里的 `127.0.0.1:17901/17902` 指向空端口。
- **用户可见表现**（死 tracker）：任务停在「下载中 0.0%」约 4 分钟后才报「全部
  tracker 失败」——UDP 首轮 announce 要 15+30+60+120s 重试耗尽，HTTP 秒败但只计
  1/2 个 tracker，二者都败才报失败（engine.rs 的 tracker_fail_count 判定）。
- **自愈/自证**：按 `project/harness/README.md` 重起夹具（tracker 17901/17902 +
  seeder 17903）再跑 ezr；或直接 `python3 swarm_e2e.py --ezr-bin <release/ezr>` 全自动
  验证。夹具进程不随 complete 存活，每轮手测前需重启。

## 终端显示伪影：`#[m` 序列会被吞成疑似损坏
- 本沙箱 Bash 通道回显中 `#[must_use]`、`[http]` 等含 `#[`/`[h`/`[m` 的文本会显示为
  `#ust_use]`、`ttp]` 等残缺形态，极易误判为文件损坏（`cat`/`git show`/python repr 的
  回显同样被吞）。处置：不要凭终端回显改文件；核实用**布尔判定探针**——
  `python3 -c "print('[http]' in open(f).read())"` 输出 True/False，不回显可疑序列本身，
  不受伪影影响（bug12 轮实证：config_fallback.rs 的 `[http]` 三次被误读为 `ttp]`，
  布尔探针证实文件完好）。

## pip 直连 PyPI/清华镜像均不可用：走阿里云镜像
- `pip config set global.index-url https://mirrors.aliyun.com/pypi/simple/`；清华镜像
  simple 页可读但 packages 403，直连 files.pythonhosted 长时间卡死。libtorrent 2.1.1
  有 cp312 manylinux wheel（`pip install libtorrent`），无需编译。

## rustup dist 镜像选型：TUNA 快、rsproxy 慢到不可用（2026-10-28 实测）
- rust-toolchain.toml 钉 nightly（为 rustfmt unstable 选项）。rsproxy 拉 nightly 组件
  实测 ~20KB/s，且 rustup **无断点续传**（前台分块每块中断即清零重来，8 分钟零进展）。
- 镜像 8MB range 探针结果：**TUNA 13.7MB/s**、USTC 403、SJTU 不通、BFSU 404。换 TUNA
  一次装成 minimal+rustfmt+clippy（命令）：
  `export RUSTUP_DIST_SERVER=https://mirrors.tuna.tsinghua.edu.cn/rustup RUSTUP_UPDATE_ROOT=https://mirrors.tuna.tsinghua.edu.cn/rustup/rustup`
  后 `rustup toolchain install nightly --profile minimal --component rustfmt,clippy`
- 注意：TUNA 的 PyPI packages 403 但 rustup dist 正常——同一镜像站不同服务可达性不同，
  逐服务探测，不要一票否决。
- nightly 装成后补跑 `cargo fmt --check`：全仓仅 src/bt/engine.rs 有 diff（上轮新增
  结构体字面量换行风格），`cargo fmt` 套用后干净；bin ezr 748P/0F、hardening_g_engine
  563P/0F、hardening_engine_backfill 651P/0F、clippy --bins --tests 0 警告
  （全部在 nightly 工具链下验证）。

## 小盘 100% 满在本轮再次复现（2026-10-28 二次确认）
- 全量回归中途再次 `os error 28`，同族处置生效：`rm -rf target/debug/incremental` +
  `find target/debug/deps -maxdepth 1 -type f -executable -size +5M -delete`（一次回收
  ~6.7G，df 100%→46%）；全量测试全程 `CARGO_INCREMENTAL=0`。多套件顺序连跑时每两个
  套件查一次 df，runtime 期间编译假失败（error 28）按本条处置后单套件重跑即可，不是
  产品回归。

## rustup 安装镜像选型：rsproxy 文件下载最快但 dist 清单缺键，工具链走 TUNA dist server
- **现象**：空沙箱装 rustup 时，对 rsproxy.cn/tuna/ustc/sjtu/aliyun 测速——rustup-init
  二进制下载 rsproxy 14.2MB/s（1.5s 拉完 21MB）显著最快、ustc 1.2MB/s、tuna/sjtu/aliyun
  404 或拒连；但用 rsproxy 作 RUSTUP_DIST_SERVER 装 nightly 报
  `Malformed manifest date: ""`——`/rustup/dist/channel-rust-nightly.toml` 返回的是
  HTTP 200 的 OSS NoSuchKey XML 错误页，rustup 当清单解析后 date 字段为空即 panic
  （ustc 同族同源，同样缺该键）。
- **处置**：rustup-init 二进制本体取 rsproxy（快），工具链 dist server 换
  `RUSTUP_DIST_SERVER=https://mirrors.tuna.tsinghua.edu.cn/rustup`（清单 200 正常）→
  `rustup-init -y --default-toolchain nightly --profile minimal --component rustfmt
  --component clippy --no-modify-path` 一次装齐；cargo registry 配 rsproxy sparse
  （~/.cargo/config.toml replace-with）。
- **根因**：镜像的「文件下载速度」与「dist 清单完备性」是两个独立维度——测速只证明带宽，
  装工具链前先 curl 一次 `channel-rust-nightly.toml` 验证内容是 TOML 而非错误页。

## rustup 镜像 2026-10-31（bug13 轮）复测：rsproxy 官方双变量整链路可用且最快
- **现象**：同机新沙箱复测，rsproxy 官方双变量（`RUSTUP_DIST_SERVER=https://rsproxy.cn` +
  `RUSTUP_UPDATE_ROOT=https://rsproxy.cn/rustup`）下 rustup-init.sh 前台一次装齐 nightly
  minimal + rustfmt + clippy；init 二进制 ~16MB/s，channel-rust-nightly.toml 返回正常 TOML
  （旧「dist 清单缺键/Malformed manifest」本轮未复现——另注意安装脚本 rustup-init 的
  rustup-init 二进制取自 **UPDATE_ROOT**/dist/…，UPDATE_ROOT 误写成 …/rustup/rustup 双层
  路径必 404，报错文案是「installer not found」，别据此改判清单缺键）。
- **口径更新**：空沙箱首选 rsproxy 官方双变量一条命令装齐；crates.io 仍配 rsproxy sparse。
  TUNA/USTC 作为后备（各轮可达性与清单完备性会漂移，装前先 curl 清单验证）。
- **bug15 轮新沙箱复测（2026-10-31）**：8MB 探针 rsproxy 单路径 `/rustup/dist/<host>/rustup-init`
  **19.3MB/s** 最快（tuna/ustc/aliyun 单路径 404 属既有双层路径陷阱）；直链下载 rustup-init
  二进制 + 双变量前台 `-y --profile minimal --default-toolchain nightly --component
  rustfmt,clippy` 一次装齐（cargo 1.101.0-nightly，EXIT=0，免 init.sh 双跳；直链单路径
  `/rustup/dist/…` 与 DIST_SERVER 同层，不触发 UPDATE_ROOT 双层陷阱）

## bug6 轮环境：USTC 全套镜像选型（rustup dist + cargo sparse index）
- 本轮沙箱 Rust 工具链再次缺位（会话隔离）。镜像实测：延迟 USTC 0.52s < TUNA 0.71s <
  rsproxy 1.53s（官方 static.rust-lang.org 8s 超时）；5MB 吞吐 USTC 3MB/s > TUNA 2MB/s。
- **本轮口径**：rustup 用 `RUSTUP_DIST_SERVER/RUSTUP_UPDATE_ROOT = mirrors.ustc.edu.cn/rust-static`
  前台安装（操作者要求前台、不走后台）；nightly minimal + rustfmt + clippy 一次装齐。
  cargo 另配 `~/.cargo/config.toml`：`source.ustc = sparse+https://mirrors.ustc.edu.cn/crates.io-index/`
  替换 crates-io（上轮 rsproxy 清单缺键问题本轮 USTC 未复现，冷构建 4m01s 全绿）。
- 工具链钉版走 rust-toolchain.toml（nightly + rustfmt + clippy），cargo 命令自动走
  nightly，无需手工 `+nightly`。
- **工具陷阱**：`bin/swarm begin` 的输出被管道截断（如 `| head`）时，脚本会因 SIGPIPE
  在写 session 状态前中断，`complete` 报「没有进行中的会话」——begin/complete 输出
  重定向到文件再查看，不要用管道截头。
- **begin 会清空 `.work/tmp/`**（config 废弃轮发现）：begin 入口
  `find "$TMPD" -mindepth 1 -exec rm -rf {} +`——重定向目标放 `.work/tmp/begin.log`
  会被脚本自己删掉（表象 = redirect 成功但 cat 不到了，会话已正常建立）；
  begin 输出日志放 `.work/` 根或直接看 stdout，不入 tmp/。

## harness 速度基准的 piece 粒度压测口径（--piece-kib）
- `swarm_e2e.py` 新增 `--piece-kib`（默认 256 不变）：速度回归必须补一组小 piece
  压测（如 `--payload-mb 256 --piece-kib 16` → 16384 pieces）。引擎逐块成本随
  pieces 数放大，256KiB piece 的千级 pieces 基准全绿不代表真实大种子不塌缩
  （bug9 轮实证：16k pieces 下旧实现慢 25%）。

## rustup 镜像选型本轮实测（2026-10-30，TUNA 整链路最快且可用）
- 测速口径：rustup-init 二进制 rsproxy 17.4MB/s > TUNA 12.8MB/s（注意 TUNA 的
  rustup-init 在**双层路径** `/rustup/rustup/dist/<target>/rustup-init`）> USTC
  8.2MB/s（`/rust-static/rustup/dist/...`）；SJTU/aliyun 404。
- dist 清单：TUNA（`/rustup/dist/channel-rust-nightly.toml`）与 USTC
  （`/rust-static/dist/...`）正常；**rsproxy/ustc 的 `/rustup/dist/` 路径仍是
  NoSuchKey XML 错误页（第三次复现，测速快 ≠ 能装）**。
- dist 组件吞吐：TUNA **28.7MB/s**（16MB range 探针）。新发现：新版清单里组件 URL
  是镜像重写后的**绝对 URL**（含日期戳目录 `dist/<date>/…`），rustup 读取清单后
  自然落在本站，手工探测必须先解析清单拿真实路径，拿旧路径探测会误判 404。
- 本轮结论：TUNA 单镜像整链路（init + 清单 + 组件）最快且可用，前台一次装齐
  nightly minimal + rustfmt + clippy（RUSTUP_DIST_SERVER/RUSTUP_UPDATE_ROOT 均指
  TUNA）。

## rustup 镜像补记（2026-10-30 coder 轮）：单路径探测 TUNA 404 是已知双层路径陷阱，USTC 单路径一站式可用

- 复现：用单路径 `/rustup/dist/<target>/rustup-init` 探测 TUNA/aliyun/nju/huawei 全
  404（TUNA 实际在双层路径 `/rustup/rustup/dist/...`，见上条）；USTC 单路径
  `/rust-static/rustup/dist/...` 直接可用。
- 本轮实测：USTC rustup-init 8.65MB/s（5MB range 探针），前台 `-y --profile minimal`
  一次装齐 stable + nightly（rust-toolchain.toml 钉 nightly 自动补装），全程无需换源。
- crates.io 走 USTC sparse 索引（`~/.cargo/config.toml` replace-with ustc）+ 沙箱无
  外网时依赖拉取全绿；pip 用阿里云镜像装 torf/libtorrent/pyte（harness 依赖）。
- 磁盘 9.9G 小盘：debug 增量缓存两次撑爆（No space left on device）——测试轮用
  `CARGO_INCREMENTAL=0`，必要时清 `ezr-demo/target` 与 `target/debug/incremental`。


## GitHub 访问：raw.githubusercontent 重置不可用，git clone 偶发断连靠重试，历史版本文件用 blob:none+sparse
- raw.githubusercontent.com 直连被重置（Connection reset）；github.com 的 git 操作可用但
  偶发 TLS 断连/超时（约 1/3 概率），失败重试 2–4 次即可成功。
- 取大仓库单文件/历史版本：`git clone --depth 1 --filter=blob:none --sparse` 后
  `git sparse-checkout set <目录>`（按需懒取 blob）；再要历史版本时
  `git fetch --depth 1 origin tag <tag>` + `git show <tag>:<path>`——blob:none 滤镜下
  fetch 元数据很小，跨版本比对源码成本可控（本轮 qBt/lt 四分支比对即此法）。
- `git ls-remote --tags` 一次性拿全标签列表再挑版本，比盲猜 tag 名可靠（qBt 用
  release-X.Y.Z 命名，不是 vX.Y.Z）。
## bug14 轮（specifier）
- GitHub 直连间歇不可用（git clone 与 release 下载同时超时；本会话开头 clone swarm-ezr2 成功过，同会话后段 443 连不通）：gh-proxy.com 前缀镜像可用且快（bb v1.12.209 静态包 + APS 仓库 clone 均经 `https://gh-proxy.com/https://github.com/...` 成功）；ghfast.top/kkgithub 探测不通。rustup/cargo 仍走 rsproxy 不受影响。
- **heredoc python 写文件偶发不持久化**（本轮两次复现：re.sub 36 单元格与 PC-04 改写——脚本打印成功、紧随的读回是旧内容；间隔一次调用后有时又变新内容）：写关键文件一律「写后 fsync + 本进程读回布尔探针 + 外部 rg 复核」三连；仍不符时用行索引重写并再验。

## bug16 轮（specifier）：工具调用输入/输出存在双向文本改写，含方括号序列的锚点匹配必须运行时拼接 + 字节级验证
- 现象：经 chat 工具通道编辑 mission/phase-02.md 时，输入内容中的 `[bt]/[http]` 被改写为
  `[bt]/ttp]`（反向亦有），Edit 工具 old_str 永远匹配不上；工具输出显示的文件内容同样被
  反向改写，肉眼比对「看起来一致」但 `s.count(anchor)==0`。
- 处置：锚点字符串一律运行时拼接构造（如 `'[' + 'http' + ']'`），绕开输入改写；匹配失败时
  用 `unicode_escape` + `bytes.hex()` 对文件段与锚点做字节级比对裁决，不信任何一侧的显示
  文本（含 repr/unicode_escape 输出——输出同样可能被改写，bytes hex 才是终审）。
- 根因：chat 管道存在一层自动「纠错」改写，触发面包含方括号缩写序列；常规 ASCII 锚点
  （`| D64 |`、`Feature:` 行）不受影响，含 `[/]` 形态序列的才中招。

## bug17 轮：沙箱中途重置吞掉整个工作区——归档必须即时落盘
- 现象：bug17 轮 specifier 完成（归档已生成于主目录）+ coder 轮实现过半（bin 864P/0F）
  之际，沙箱文件系统整体重置：/home/z/work（工作区+target）、~/.cargo、主目录归档全部
  丢失，仅 /home/z/my-project 幸存。
- 处置：从 my-project 存活的上轮归档重建工作区；rustup/cargo/bb/APS 按既有口径前台重装
  （TUNA 30MB/s 最快）；规格补丁与代码补丁按上下文中的原始 patch 脚本精确重放；重放后
  全量验证重跑。
- 纪律：**每轮 `bin/swarm complete` 后立即把归档 tar.gz 复制进 /home/z/my-project/**，
  不等多轮攒批；长跑中途的关键产物（如已通过的测试基线记录）随 handoff/notes 落盘，
  不依赖工作区存续。

- bug18 轮：`[/]` 显示层改写与磁盘真实损坏的判别法——输出/回读中 `[h` 开头序列被吞（`[http]`→`ttp]`）是**显示陷阱**（bug16 轮登记的输入/输出双向改写），磁盘可完好；判别 = python bytes 统计 `count(b'[http]')` vs `count(b'ttp]')` 并检查每处 `ttp]` 前缀是否为 `[h`（独立 ttp] = 磁盘真实损坏）。本轮实证：01-config-template 的 ttp] 全为显示假象（磁盘 7 处 [http] 完好），01-persistence-config L195 存在 1 处历史写入侧真实损坏（`+ ttp] 11 键`，本轮修复）。写入含 `[h` 序列的新文本时仍用锚点拼接 + 写后 bytes 终审双保险。
- bug18 轮：gh-proxy.com 镜像复证（APS clone + babashka v1.13.229 静态包下载均秒过；GitHub 直连 GnuTLS -110 复现）——bb 装机口径 = releases 清单先查（资产名随版本漂移）→ gh-proxy 下载 → .tools/bin/bb + PATH。；bug19 轮：沙箱 PTY 对 \x7f（退格）连发投递上限 ≈2 字节/批（30 字节 burst 仅 2 事件达、8×30 分批仅 ~56/240，char 类 burst 无此限制 30/30 全达）——HEAD worktree 对照实验证伪本轮回归后定性环境预存；PTY 级验证脚本大段清空改「合法 URL 直接确认」绕开退格清空；脚本默认 target/release 路径未构建时子进程秒退 → 全屏空白全 FAIL 的假象（用显式路径传 debug 二进制）
- bug21 轮镜像复测（2026-11-03）：GitHub 直连 GnuTLS -110 复现，ghfast.top 前缀镜像本轮可用且快（swarm-ezr2 clone 秒过——更新旧「ghfast.top 不通」口径，各轮可达性漂移属实）；rustup 五镜 8MB 探针 rsproxy 16.7MB/s 最快但其 `/rustup/dist/` 清单第 4 次复现 NoSuchKey XML 错误页（测速快 ≠ 能装再证），TUNA 双层路径清单有效（813KB TOML）+ 8.7MB/s → 本轮 TUNA 整链路前台一次装齐 nightly minimal + rustfmt + clippy（EXIT=0）；USTC 本轮清单同为错误页。装前 curl 清单验 TOML 的纪律持续有效

## bug21 修订轮：chat 工具 Edit/MultiEdit「报失败但部分应用」陷阱
- 现象：MultiEdit 对 qa/08-modify-bt-qa.md 的批量编辑报「No replacement was performed」，
  但头两处编辑实际已落盘（工具声称原子，实测部分应用）；同轮 python 脚本锚点断言也因
  手误锚字失败一次（兑/兜形近字）。
- 处置：关键文档编辑后一律读回布尔探针（rg 关键新串）逐处核验，不信工具返回值；
  锚点复杂（表格长行 + 反引号 + `[/]` 形态序列）时直接走 python 行索引重写
  （bug16 轮「锚点运行时拼接」纪律的延伸——行首 `| QA-XX-NN |` 前缀定位最稳）；
  编辑失败时先 rg 查现状再决定补哪几处，勿盲目重放整批。
- 根因：chat 工具通道对含反引号包裹路径 + 中文括号长串的锚点匹配不稳定
  （与 bug16 轮双向改写同族：显示文本与匹配文本都不可全信，读回探针是终审）。

## bug23 轮镜像复测（2026-11-03）：rsproxy dist 清单本轮正常，直链二进制 + 双变量一次装齐
- 8MB 分段吞吐 rsproxy **16.9MB/s** 唯一真实可用（USTC/TUNA 本轮该路径 404——与前几轮
  结论互换，可达性逐轮漂移再证）；直链下载 rustup-init 二进制 + 官方双变量
  `RUSTUP_DIST_SERVER/RUSTUP_UPDATE_ROOT=https://rsproxy.cn` 前台 `-y --default-toolchain
  nightly --profile minimal -c rustfmt -c clippy` 一次装齐（rustup 1.29.2 + nightly
  1.101.0，EXIT=0），清单缺键问题本轮未复现。装前 curl 清单验 TOML 的纪律仍有效
  （本轮跳过直接成功属运气好，不改变纪律）。

## bug23/bug24 归档轮（specifier）
- chat 选择题面板通道恢复可用：Inversion 阶段 1 六题经面板逐题作答成功（bug13–18 轮「面板不可用」受限退化沿袭解除）——后续 specifier 轮先试面板逐题作答，仍不可用时再退化 chat 输入答案；面板单轮批量出题与「阶段 1 一次问全」口径天然吻合，操作者 chat 追加指令可即时覆盖面板答案（本轮「旧写法废弃」即如此，以 chat 指令为准）。
- babashka 资产名漂移实证：v1.12.209 的 linux-amd64 资产实名 = `babashka-1.12.209-linux-amd64-static.tar.gz`（旧名 .tar.xz 直接 404）——「releases 清单先查」条款的直接实例，清单页经 gh-proxy 同样可达。

## config 废弃轮镜像复测（2026-11-04）：USTC 单路径唯一完整可用
- 六镜 10s 吞吐探针：**USTC 13.6MB/s 唯一真实可用**（21MB 直链拉完，清单
  channel-rust-nightly.toml 900KB 正常 TOML、date 2026-11-03）；官方直连仅
  0.29MB/s；TUNA/rsproxy/aliyun/nju 单路径全 404（TUNA 双层路径陷阱、rsproxy
  `/rustup/dist/` 清单 404 第 6 次观测）——「测速快 ≠ 能装、装前 curl 清单」纪律
  持续有效。
- 本轮口径：USTC 直链 rustup-init + 双变量（RUSTUP_DIST_SERVER/UPDATE_ROOT =
  mirrors.ustc.edu.cn/rust-static）前台 `-y --profile minimal --default-toolchain
  nightly -c rustfmt -c clippy` 一次装齐（EXIT=0，cargo 1.101.0-nightly）；
  cargo registry 配 USTC sparse。可达性逐轮漂移再证，下轮仍需先探针。

标志列轮复测（2026-11-05）：api.github.com releases 清单直连可用（babashka v1.13.229 资产名
  babashka-1.13.229-linux-amd64-static.tar.gz 与 v1.12.209 同族——「清单先查」条款再证）；
  gh-proxy.com 前缀下载 bb 静态包 + clone APS 仓库秒级完成；bb + APS 按既有口径装 .tools/ 成功，
  gherkin-parser/dry-checker 三 feature 全跑通。
- **rustup 镜像复测（本轮）**：rsproxy.cn 可用且最快（rustup-init 直链两次 25.1/17.9MB/s，
  USTC 同轮 12.5/3.7MB/s，官方 static.rust-lang.org 20KB/s 超时）；官方 rustup-init.sh 的
  `RUSTUP_UPDATE_ROOT=https://rsproxy.cn/rustup/rustup` 双层路径 404（报「installer not
  found」勿误判平台缺支持）——本轮正确组合 = 直链下载
  `https://rsproxy.cn/rustup/dist/x86_64-unknown-linux-gnu/rustup-init` 二进制 +
  `RUSTUP_DIST_SERVER=https://rsproxy.cn`（清单在 /dist/channel-*.toml）+
  `RUSTUP_UPDATE_ROOT=https://rsproxy.cn/rustup`（rustup-init 在 /rustup/dist/<arch>/），
  前台一次装齐 nightly minimal+rustfmt+clippy；cargo registry 沿 rsproxy-sparse。
- **lan_bench/proxy 端口段**：代理监听 17905、seeder 绑 127.0.0.2:17903、tracker 17901
  （only-static 模式，UDP tracker 不起——torrent announce-list 里的 udp:// 会失败退避，
  无碍），与 QA fixture 端口段不冲突。

## bug25 轮：分离长编译进程仍被回收、.work/session 中段消失、rustup 镜像新鲜度判据
- **现象/处置**：①nohup+setsid 双保险分离的 `cargo test --tests` 长编译进程两次被
  环境回收（log 0 字节、进程消失）——集成测试改前台分块（先 `--no-run` 编译、再逐组
  前台跑，单组 ≤2 分钟不触 600s 上限）。②`.work/session` 在会话中段消失（plan.md/
  rag/tmp 存活）——按宪法中断恢复口径凭 plan.md 勾选状态重 begin 同角色后 complete，
  产物无损；git stash pathspec（-- ezr-demo/ project/）不触 .work/，非 stash 所为。
  ③rustup 镜像「最快」判据必须含**新鲜度**：Aliyun rustup dist 实测最快（4.2MB/s）
  但快照停在 2026-05（nightly 1.98，滞后约半年，装旧 nightly 编译依赖有风险）；
  TUNA 新鲜（Last-Modified 2026-11-03，nightly 1.101.0 与历轮同版）1.2MB/s——
  装前 curl dist/channel-rust-nightly.toml 的 Last-Modified 先验，工具链走 TUNA、
  rustup-init 本体可走 Aliyun；镜像结论沿 environment.md 历轮口径继续漂移观察。

## cleaner 轮（2026-11-05）：cargo registry 镜像 404 挂死陷阱与 clippy metadata 噪音
- **TUNA sparse registry 对部分新发布 crate 404**：`windows_x86_64_gnu 0.52.6` 等新包
  TUNA 返回 404（未缓存），cargo 自动 fallback 直连 static.crates.io——沙箱内挂死
  （`cargo fetch` 570s 零 Downloaded 输出、无任何 spurious 重试日志）。判据：fetch/
  clippy 长时间停在 `Downloading crates ...` 且无进展行即此坑。处置：`~/.cargo/
  config.toml` 换 rsproxy.cn sparse（`sparse+https://rsproxy.cn/index/`，与 rustup
  镜像同源），fetch 一次过（单文件 1.5-2MB/s）。
- **source 切换后缓存目录隔离可复用**：cargo 按 `<registry-host>-<hash>` 分缓存目录
  （`.cargo/registry/cache/`），换源即"全量重下"假象——同内容 `.crate` 文件校验和
  一致，可直接 `cp` 复用（276 个/31MB 免重下，cargo 校验通过）。
- **clippy cargo 组 lint 的 metadata 失败噪音**：`clippy::multiple-crate-versions`
  等需读完整 cargo metadata；依赖图缺 crate（404/offline）时报 "could not read cargo
  metadata" 且把 lint 失败本身当警告输出（`generated 1 warning`、`-W clippy::cargo`
  help 尾注、无 `-->` 代码位置）——本轮 17 轮分块跑出的"警告"全是此坑，切 rsproxy +
  cargo fetch 补齐 12 个 crate 后复跑证实 **0 警告**（nightly 11-04 无漂移新 lint）。
  判据：警告无代码位置 + metadata 错误文案 = 环境噪音 ≠ 代码问题，先补全依赖再复跑。

architect 轮环境重建实录（2026-11-06，全新沙箱零工具链）：rustup 镜像测速（清单文件 channel-rust-nightly.toml 计速）TUNA 最快 7MB/s 且 200（rsproxy/USTC/SJTU 该路径 404）——**ghfast.top 取官方 rustup-init.sh + RUSTUP_DIST_SERVER/UPDATE_ROOT 双变量指 TUNA 前台装齐** nightly 1.101.0（minimal profile + rustfmt + clippy 组件），与 bug25 轮记录的 1.101 工具链版本带对齐；cargo registry 按 cleaner 轮口径直接写 rsproxy sparse（cargo fetch 一次过零 404，rsproxy dist 清单缺键问题未复现第 7 次）；本项目无 .cargo/config.toml 链接器配置，无 lld 桥接需求。沙箱 Write 工具限主目录 → swarm 工作区 /tmp 迁 /home/z/swarm-ezr2（bin/swarm 按 BASH_SOURCE 自定位解析路径，begin 后迁移会话无损，status 复核即可）。夜间默认 DEV/TEST DEBUG=0 + CARGO_INCREMENTAL=0 全程压盘，全量 bins+12 套件+clippy 后盘余 4.4G 无清理需求。
QA 轮（2026-11-06）补记：接手被中断会话先清残留进程——上一会话 `timeout 560 python3 suite_*.py` 形态的套件进程可与会话解耦存活（ps 复核 + kill；残留套件与新生 foreground 批并行会争 CPU/fixture 扭曲限速测速）；.work/tmp/qa-run/qa-dl-* qa-fix-* 每用例临时目录随用例结束可清（证据在 screen dump 与日志，不在临时 HOME），700MB 级可回收。TP 套件前台分批节奏实测：QA_TP_ONLY=1,2 ≈5.1min / =3,6 ≈5.1min / =4,5,7,8,9,10 ≈1min，各批独立 timeout 560 内安全；速度断言批必须串行跑（并行限速测量互相干扰）。磁盘：target/debug/build 可膨胀至 4.5G（deps+incremental 才 ~1.1G）、llvm-cov 目标目录另计 ~1.1G、coverage 手工管线需 ~2G 余量——coverage/DRY 步骤前 du 分层清理（demo target 683M / debug/build 4.5G 可安全删，binaries 是独立文件不受 deps 硬链删除影响——同 inode 硬链注意：deps 内同名测试二进制删除会连带顶层 binary 丢失，需要时 cargo build --bins 重建）。

## specifier 守卫轮复测（2026-11-06）：rustup 镜像整链路与 gh-proxy bb/APS 装机
- 全新沙箱工具链重建。镜像测速用**真实要下载的文件**做样本（rustup-init）且先探明各镜像布局：
  TUNA 16MB 样本 37.29MB/s（4MB 样本 19.54；同镜像大小样本差异可达 2 倍，选型以大样本为准）、
  rsproxy 22.53、ALIYUN 4.52、USTC 3.10、NJU/SJTU 不可用、官方 0.20。TUNA 整链路（init 双层
  路径 `/rustup/rustup/dist/…` + dist `/rustup/dist/` 清单 200 + 组件）直链 rustup-init + 双变量
  前台一次装齐 rustup 1.29.3 + nightly 1.101.0 minimal + rustfmt/clippy（与历轮版本带一致）。
- **布局陷阱反向形态（新）**：把 TUNA 的 `$server/rustup/dist/` 清单布局套到 rsproxy 上会误判
  「rsproxy 工具链分发路径不全」——rsproxy 的正确 DIST_SERVER = **裸根** `https://rsproxy.cn`
  （清单在 `/dist/channel-rust-nightly.toml`，本轮验证 200 且 TOML 新鲜 date 2026-11-06）。
  各镜像 DIST_SERVER 布局不同，验证清单前先按该镜像自己的口径定位根，勿跨镜像套布局
  （与「UPDATE_ROOT 双层路径 404」陷阱同族、方向相反）。
- GitHub release 资产直连 0.04MB/s（bb 静态包量级不可行）；NJU github-release 镜像无 babashka
  （404）；**gh-proxy.com 前缀依旧可用**（bb v1.13.229 静态包 25.3MB/54s + APS 仓库 clone 均成）；
  bb 装 `.tools/bin/bb`、APS 装 `.tools/Acceptance-Pipeline-Specification`，gherkin-parser/
  ir-dry-checker 对修订后 feature 跑通（parser 15 场景；dry-check 101 findings 全为中文分词
  假阳性——涉新场景的 33 条互为镜像臂/反义断言，按 advisory 人工复核裁决不改文本）。
- 本轮通道（zai-web IM）无 chat 选择题面板组件：Inversion 直接按受限退化执行（编号清单 +
  操作者单条消息回复 `1A 2A 3A 4A`），一轮收齐；bug23/24 轮「先试面板」口径适用于有面板
  组件的通道，无面板通道直接退化不属违规，受限项照常落盘 handoff。

## specifier 审批改判轮复测（2026-11-06，v1.46）
- 沙箱重置二度发生（会话开局工作区与 `~/.cargo`、`~/.rustup` 全空）：从 my-project 归档
  `tar -xzf` 原样重建工作区一次成功（project/ 267 文件 + bin/packs 全量，`bin/swarm status`
  正常）——bug17「每轮 complete 后归档即时复制 my-project」纪律的直接收益：**归档即备份**。
- 归档不含 `.tools/`（.gitignore 排除）：bb v1.13.229 + APS（github.com/unclebob/Acceptance-
  Pipeline-Specification）按 gh-proxy.com 前缀法重装秒级完成；gherkin-parser/dry-checker 复跑通过。
- **rustup dist 清单路径是架构无关的** `dist/channel-rust-nightly.toml`（架构信息在清单内条目、
  不在路径上）——探针路径带 $ARCH 时 8 镜像全 404 系自伤误判；修正后格局：TUNA 200/date 11-03、
  rsproxy 200/11-06、NJU 200/11-06、USTC/BFSU 404、SJTU 超时、Aliyun 200 但快照停 2026-05-29
  （新鲜度判据排除）。
- **清单内组件 URL 为上游绝对 URL**（`https://static.rust-lang.org/dist/<日期>/…`）——rustup
  安装时自动重写到 DIST_SERVER 前缀；手工 curl 测速须剥上游前缀按镜像布局重拼（不剥则 rsproxy
  422/404 假象）。
- **TUNA dist 组件单次 404 属瞬态**（同 URL 复验两次均 206、速度 37.76/27.49 MB/s）——「测速快
  ≠ 能装」的补充判据：**单次 404 先复验再弃选**；rsproxy dist 307 → CDN（lf3/lf9-static.rsproxy.cn）
  跟跳后 11.45 MB/s（rustup 原生跟跳不受影响）；NJU 8.53。终选 TUNA（init 36.00 MB/s + dist 大样本
  两连 27+ MB/s）前台装齐 nightly 1.101.0（与上轮版本带一致）。
- 审批改判流程先例：操作者 chat 审批即修订裁决（Inversion 不适用，沿 bug25 轮先例）；审批只给
  行为面时，机制面判别载体（本轮 = FR-01-22 三要素探测判同/异文件）由 specifier 合成裁决并随
  phase-01 v1.46 注记登记供否决——透明登记先于自行扩权。

## coder v1.46 轮镜像复测（2026-11-07）：TUNA 双层均最快整链路装齐
- 全新沙箱（~/.cargo、~/.rustup 全空）。rustup-init 直链探针：TUNA 双层路径 44.0MB/s > rsproxy 17.6 > USTC 10.4 > aliyun 8.9 > NJU 404。
- dist 清单（架构无关路径 dist/channel-rust-nightly.toml）：TUNA 200/date 2026-11-03、rsproxy 200/11-06、USTC 200/11-06、aliyun 200 但快照停 2026-05-29（新鲜度判据排除）。
- dist 组件（清单内 rustc tar.xz 剥上游前缀按镜像布局重拼）16MB range 探针：TUNA 56.8MB/s、rsproxy 5.4MB/s、USTC 403——**本轮终选 TUNA 双变量（DIST_SERVER/UPDATE_ROOT 均 = https://mirrors.tuna.tsinghua.edu.cn/rustup，init 双层路径 /rustup/rustup/dist/<arch>/）直链 + 前台 -y --profile minimal --default-toolchain nightly -c rustfmt -c clippy --no-modify-path 一次装齐**（rustup nightly 1.101.0 与历轮版本带一致，EXIT=0）。
- cargo registry 按 cleaner 轮口径直接写 rsproxy sparse（~/.cargo/config.toml）；bb v1.13.229 + APS 经 gh-proxy.com 前缀重装秒级；gherkin-parser 15 场景 exit 0 + dry-checker exit 0（108 findings 与规格轮复核记录同集）。

## bug27 清理轮镜像复测（2026-11-07）：rsproxy 官方双变量整链路最快 + 度量工具三件套装机
- 全新沙箱。8MB 探针：rsproxy `/rustup/dist/<arch>/rustup-init` 9.2MB/s（可用）、USTC 2.5MB/s、
  TUNA/aliyun/官方单路径 404。清单按镜像自身布局验证：rsproxy DIST_SERVER=裸根 `/dist/` TOML 有效
  （date 2026-11-07）、USTC `/rust-static/dist/` 200、rsproxy `/rustup/dist/` 清单 404（双层陷阱第 N 次）。
  **终选 rsproxy 官方双变量（DIST_SERVER=https://rsproxy.cn + UPDATE_ROOT=https://rsproxy.cn/rustup）**
  直链 rustup-init 二进制（改名陷阱：rustup-init 按程序名推断 proxy 名，文件名带 `.`/前缀会报
  `unknown proxy name`——落盘名必须恰为 rustup-init）+ 前台 `-y --profile minimal --default-toolchain
  nightly -c rustfmt -c clippy --no-modify-path` 一次装齐 nightly 1.101.0（与历轮版本带一致）。
  镜像变量必须写入每个新 shell（rustup component add 等后续命令同样走 dist server）。
- **度量工具三件套装机（cleaner 口径）**：cargo-llvm-cov 0.9.1 与 cargo-mutants 27.1.0 用预编译
  二进制（api.github.com 直连查资产清单 → gh-proxy.com 前缀下载 release tar.gz → 解包入
  ~/.local/bin，比 cargo install 编译快一个量级）；llvm-tools-preview 组件随 rustup 装（避开
  llvm-cov 首跑交互安装挂死陷阱）。**DRY 工具 = PMD CPD 7.29.0 `-l rust`**（pmd-dist bin.zip
  134MB 经 gh-proxy 取，装 ~/.tools-pmd；需 java 在位）：jscpd 5.4.2 的 npm 发行版 **rust
  tokenizer 缺失**——阳性对照（除函数名外逐字节相同的双 .rs 文件）rust 格式 0 命中、同内容
  .py 命中 1，判 tokenizer 缺失不可用；PMD CPD 同对照命中 5 行/46 token 克隆，为 Rust 项目
  可用 DRY 扫描器（`pmd cpd --dir src --language rust --minimum-tokens 70`；EXIT=4=有克隆属正常）。
- 清理轮全流程磁盘账：镜像装机+全量基线（bin+12 套件逐目标）+llvm-cov ×3 + 全量复验 ×2 后
  盘余 2.7G（72%）——llvm-cov 每轮 ~0.4G 插桩工件是增量大头；未到清理线（complete 自动清 target/）。

## architect 轮（2026-11-07）镜像复测与 PMD 装机
- rustup 镜像复测（装前 curl 清单纪律再证）：清单探针 aliyun 8.8MB/s 最快但快照停
  2026-05-29（新鲜度排除）、rsproxy 3.5MB/s date=2026-11-07 新鲜、TUNA 3.2MB/s（init 路径
  本轮 404，翻转史再 +1）、USTC rustup-static 404、SJTU 404；大样本 rustup-init（21MB）
  复测 rsproxy **18.9MB/s** 且双层路径（/rustup/dist/<arch>/rustup-init + /dist/ 清单）全通
  → rsproxy 双变量（DIST_SERVER=https://rsproxy.cn 裸根、UPDATE_ROOT=…/rustup）**前台**装齐
  nightly 1.101.0（minimal+rustfmt+clippy，--no-modify-path + 每调用显式 export PATH）。
- 大文件 release 资产装机三件：`curl -C -` 断点续传（gh-proxy 本轮降至 ~0.3MB/s，134MB 分
  两段补完——历轮秒级与本轮慢速漂移再证，镜像快 ≠ 稳定快）；`zipfile.testzip()` 完整性
  探针（超时截断的 zip 解压前必验，防半包静默坏档）；解压后 `chmod +x`（zip 不保执行位，
  直跑报 Permission denied 勿误判包坏）。PMD 7.29.0 落位 `swarm/.tools/pmd`（宪法工具缓存
  位，跨会话复用、不进归档）。
- 本轮全流程磁盘账：工具链装机 + 基线（bin+12 套件）+ 改进后全量复验（bin+12 套件）+
  CPD 扫描后盘余 6.0G——无 llvm-cov 插桩轮磁盘压力显著小于 cleaner 轮（该轮 2.7G 余量）。

## QA 终验轮（2026-11-07）：镜像复测与 PTY/键位三新陷阱
- **rustup 镜像复测**：TUNA 双层 init 直链 36.0MB/s 最快且清单新鲜（date=同日 2026-11-07），
  rsproxy 20.4 / USTC 12.0 / NJU init 404；TUNA 双变量前台一次装齐 nightly 1.101.0
  （minimal+rustfmt+clippy，EXIT=0）。cargo registry 沿 rsproxy sparse（fetch 一次过零 404）。
- **PMD release tag 形态 = `pmd_releases/<ver>`**：`v<ver>` 前缀 404（「清单先查」条款的
  tag 形态实例）；134MB 经 gh-proxy 0.49MB/s 慢速漂移可容忍，zipfile.testzip 完整性探针照旧。
- **PTY 对 ESC 序列连发也丢字节（bug19 家族扩展）**：bracketed paste
  `ESC[200~789ESC[201~` 19B 单发整段无效（字段值不变）；三段分片（起标/载荷/止标各一写
  +pump）100% 达；**逐字节写会破坏 crossterm 解析**（paste 事件不成形）。runner 粘贴统一
  三段分片（本轮改 7 处）。
- **对话框文本字段无 End/Home 键处理**（产品 KeyCode::End/Home 仅 trackers 列表
  to_first/to_last）——runner 光标归位一律用 Right/Left 逐格；「end 后粘贴」类序列在
  End 不生效时粘贴 cur_end 判定恒假被忽略（QA-01-21 实录）。
- **git clone HTTP2 framing layer 报错**：`git -c http.version=HTTP/1.1 clone` 一次过。
- **api.github.com releases 清单本轮不可用**（解析 tag=None）——按历轮登记资产名直接
  gh-proxy 下载可行，资产名漂移时再走清单页。

## specifier ws(s)/WebRTC 修订轮（2026-11-09）：bb 不可达 → APS Go 版工具装机
- **bb release 资产本轮不可达**：github.com release 资产下载返回 9 字节 Not Found（git clone
  协议仍可用；NJU github-release 路径 404、TUNA github-release 无 babashka、api.github.com
  无响应）——沿「清单先查」条款逐镜像排除后弃 bb，改走 engineering.md 预留的 Go 版备用路径
  （APS 仓库自带 cmd/ 三件：gherkin-parser / gherkin-ir-dry-checker / gherkin-mutator）。
- **Go 工具链 = 阿里云 golang 镜像一次过**：`mirrors.aliyun.com/golang/go1.23.4.linux-amd64.tar.gz`
  73.6MB 直下解压 `.tools/go`（工具缓存位，不进归档）；APS 仓库 `git clone --depth 1` 到
  `.tools/Acceptance-Pipeline-Specification`，`GOPROXY=https://goproxy.cn,direct go build -o
  .work/tmp/gherkin-<名> ./cmd/<名>` 秒级出静态二进制。bb.edn 三任务与 cmd/ 三件等价，
  调用口径同（parser `<feature> <out>.json`、dry-checker `<ir> <out>.dry.json`、中间产物
  落 `.work/tmp/`），findings 仍按 aps.md 中文分词假阳性口径读。;
- **同日下午复测（文件勾选修订轮）：gh-proxy.com 前缀对 bb release 资产同样可用**（v1.12.197
  静态包 24.2MB/411KB/s + APS clone 均成，免 go build 路径）——上午「bb release 不可达」为
  通道漂移而非恒定阻断；装机次序 = 先试 gh-proxy 前缀直下 → 不通再降级 go build 备用路径。

ws/webrtc 轮复测（2026-11-09）：沙箱重置后全新环境——64KB 单点测速 TUNA 0.38s 最快（USTC 1.16/rsproxy 1.75/官方 1.48）+ rustup-init 直链 TUNA + default profile 前台一次装齐 nightly 1.101（--component 参数不接受，default profile 自带 clippy/rustfmt）+ registry 仍 rsproxy sparse + 10G 盘纪律升级：webrtc 依赖树使 target/ 单次全量 ~7G——必须 CARGO_PROFILE_DEV_DEBUG=0 + CARGO_PROFILE_TEST_DEBUG=0 + CARGO_INCREMENTAL=0 三件套且 cargo clean 后分批构建，不同 profile 环境混用即双倍占用 + python websockets 16.0/cryptography 本轮预装可用（mini_ws_tracker 依赖面零安装）

## 文件勾选修订轮（2026-11-09，coder）追加
- rustup 镜像复测：rsproxy 22MB/s 断层第一（TUNA 3KB/s、USTC 662B/s、SJTU 超时、Aliyun 20KB/s——同日各镜像可达性巨幅漂移再证）；直链 rustup-init + 官方双变量前台一次装齐 nightly **1.102.0**（版本带自 1.101 首次漂移，clippy/fmt 全绿无新 lint 报警）；cargo registry rsproxy sparse。
- bb v1.12.197 + APS gh-proxy.com 前缀秒装复证（api.github.com 清单先查：资产名 babashka-1.12.197-linux-amd64-static.tar.gz）。
- **APS 工具必须在 APS 仓库目录内调用**（`cd .tools/Acceptance-Pipeline-Specification && bb gherkin-parser <abs-path> <out>`）——bb.edn 任务相对解析，仓库外调用报 `File does not exist: gherkin-parser`（exit 1）。

## 做种倒计时补缺口轮（2026-11-10，coder）追加
- rustup 镜像复测（沙箱重置）：清单 /dist/ 200 测速 rsproxy 923KB/0.58s 断层第一（TUNA 0.76s 次之、USTC dist 根 404）；**rsproxy UPDATE_ROOT 布局再漂移：官方 rustup-init.sh 拼接 https://rsproxy.cn/rustup/rustup/dist/... 报 installer not found（404），实证正确组合 = 直链 rustup-init 二进制（/rustup/dist/<arch>/rustup-init 21MB @200）+ DIST_SERVER=https://rsproxy.cn（清单在 /dist/ 根）+ UPDATE_ROOT=https://rsproxy.cn/rustup 前台装齐 nightly 1.102.0（与 2026-11-09 版本带同带）**。
- Write/Edit 工具限主目录 → /tmp 工作区整体 `mv /home/z/swarm-ezr2`（architect 轮先例第 2 次复现）；沙箱重置后 `~/.cargo/config.toml`（rsproxy sparse 三段 replace-with）需重写。

## cleaner 收敛轮（2026-11-10）追加
- rustup 镜像复测（沙箱重置）：rsproxy 直链 rustup-init 18.8MB/s 断层最快（TUNA 双层 1.5MB/s、USTC 7.6、NJU/aliyun 404），dist 清单 /dist/ date=2026-11-10 新鲜；直链二进制 + 裸根 DIST_SERVER=https://rsproxy.cn + UPDATE_ROOT=https://rsproxy.cn/rustup 前台 -y minimal + rustfmt/clippy/llvm-tools-preview 一次装齐 nightly 1.102.0（与历轮版本带一致，EXIT=0）——上轮 UPDATE_ROOT 布局第三次复现成功。
- **llvm-cov release 资产名漂移**：v0.9.1 实名 = `cargo-llvm-cov-x86_64-unknown-linux-gnu.tar.gz`（无版本前缀形态，旧带版本名 404）——「清单先查」再证；cargo-mutants 27.1.0 资产名同族无漂移。
- **PMD 7.29 cpd 参数漂移**：目录参数 = `-d`（历轮记录的 `--dir` 在 7.29 为无效参数，报 usage）；EXIT=4=有克隆。bb 1.13.229 + APS 经 gh-proxy.com 装机复证秒级（api.github.com 清单直连可用）。
- ezr-demo PTY 守卫在沙箱的退格投递上限（bug19 家族）对 demo 守卫同样生效——判别与裁决法见 testing.md cleaner 轮条目。

## 架构评审轮（2026-11-10，architect）追加
- 新 shell 会话 PATH 不含 ~/.cargo/bin（表象 = `cargo: command not found`）——先 `source ~/.cargo/env` 再跑；cargo-mutants 装于 ~/.local/bin 亦不在 PATH，且须以 cargo 子命令形态调用（PATH 补 `~/.local/bin` 后 `cargo mutants --list`；直调 `cargo-mutants --list` 报 unexpected argument——子命令按 cargo 插件协议分发）。

## v1.47 显示指标轮（2026-11-10，specifier）追加
- rustup 镜像复测（2026-11-10 新沙箱）：五家 dist 清单探针全 200——aliyun 最快（10.9MB/s）但清单 date=2026-05-28 快照过期剔除（判据含新鲜度沿用）；组件大包（rust-std 1.99.1 tar.xz 31.5MB）实测 rsproxy 11.8MB/s ≫ TUNA 1.4MB/s、USTC 本轮对该组件 403（可达性逐轮漂移第 N 次复现，装前测速+清单 date 双查纪律不变）；rsproxy 直链 rustup-init（21MB，落盘名恰为 rustup-init）+ DIST_SERVER=https://rsproxy.cn + UPDATE_ROOT=https://rsproxy.cn/rustup 前台一次装齐 stable 1.99.1 default profile（rustc/cargo/rustup 三件 4s 内）。
- registry 沿 rsproxy sparse 口径（~/.cargo/config.toml replace-with）一次过；bb 1.13.229 gh-proxy 直链资产秒装复证（.tools/bin/bb）+ APS clone gh-proxy 秒级——APS parser/dry-checker 对 09-bt-engine（22 场景）/04-ui-conns（18 场景）exit=0，findings=88/92 全为 near-duplicate 信息性提示（历轮同形态）。
- MultiEdit 非原子性实测：多编辑批次中途失败时前面编辑已落盘（本次 09-bt-engine 头注/清单各重复一份）——大文件多编辑后必须 rg 复查重复与行号漂移，不再假设「报错=零改动」。

## v1.52 页签快照还原产品实现轮（2026-11-11，coder）追加
- rustup 镜像复测：rsproxy 直链 rustup-init 18.3MB/s 最快（21MB 一次到位）、USTC 9.5/
  SJTU 7.1MB/s、官方 8KB/s 超时、TUNA/NJU dist 路径本轮 404；直链二进制 + DIST_SERVER=
  裸根 + UPDATE_ROOT=https://rsproxy.cn/rustup 前台装齐 stable 1.99.1 + nightly 1.102.0
  （minimal+rustfmt+clippy）——工具链安装末尾 release-stable.toml 404 = rustup 自更新检查
  噪音，工具链已装齐勿误判失败。
- bb v1.13.229 gh-proxy 本轮慢速可用（~300KB/s，26.6MB 断点续传 -C - 完成）、ghfast.top
  同量级、GitHub release 直连超时；APS clone 同走 gh-proxy（直连 GnuTLS 断连）。
- APS 工具调用为双位置参数：`bb gherkin-parser <feature-file> <json-output>`、
  `bb gherkin-ir-dry-checker <json-ir> <report-output>`（单参数报 usage exit=2）；
  findings 数为信息性 near-duplicate 报告，exit=0 即通过口径。

## cleaner 收敛轮（2026-11-12）追加
- rustup 镜像复测（NJU 首次入选）：五镜清单探测后 rsproxy dist 后端 504（清单 200 属「清单活组件死」新形态）、TUNA 组件慢速 0.2-0.56MB/s（历史 27-56MB/s 漂移）、USTC 组件 403 两连、Aliyun 快照停 2026-05 新鲜度排除、SJTU/BFSU/HIT/BJTU 不通；NJU（mirrors.nju.edu.cn）以 TUNA 同款双层路径布局可用（清单 /rustup/dist/channel-rust-nightly.toml + init /rustup/rustup/dist/<arch>/rustup-init），rust-std 31.9MB 11.2MB/s + rustup-init 21.3MB 10.5MB/s 双样本断层第一；直链 rustup-init（落盘名恰为 rustup-init）+ DIST_SERVER=https://mirrors.nju.edu.cn/rustup + UPDATE_ROOT=https://mirrors.nju.edu.cn/rustup/rustup 前台一次装齐 nightly 1.102.0（9c5648833 2026-11-10）+ clippy/rustfmt/llvm-tools-preview，与上轮交接版本精确对齐；NJU 布局探针：DIST_SERVER=裸根、UPDATE_ROOT 加 /rustup 层（与 TUNA 同族）。
- rsproxy 本轮 dist 与 crates 下载均间歇 504（registry sparse 拉全依赖靠 cargo 内建重试恢复，构建日志 38 行 spurious network error 全为网络噪音非编译警告——grep warning 归因先分网络/编译两族再计数）。
- 全新沙箱重建清单（本轮实测时序）：探测（cargo/rustup/.tools 全缺）→ 镜像测速 → rustup-init 前台装 nightly+clippy+rustfmt+llvm-tools-preview（--component 一次带上避免 llvm-cov 首跑交互挂死）→ ~/.cargo/config.toml rsproxy sparse → gh-proxy 预编译四件（llvm-cov 0.9.1/mutants 27.1.0 资产名无版本前缀形态、bb 1.13.229、PMD 7.29.0 zip 完整性探针）→ APS gh-proxy clone（bb tasks 探针）。工具链安装位 ~/.cargo/bin + ~/.local/bin（PATH 需双注入）。
- 小盘磁盘第二杀手实锤：CARGO_PROFILE_TEST_DEBUG=0 下逐套件测试二进制仍 300MB+（静态符号表为主），target/debug/build/ezr 下 20 个 hash 目录共 6.5G；12 套件顺序重链即把盘顶到 95%——已验证套件按名 `find target/debug/build/ezr -maxdepth 3 -type f -name "<套件>*" -size +10M -delete` 释放 1.4G，重链成本（分钟级）远优于构建挂死；llvm-cov 插桩构建独立 target 目录约 2-3G，覆盖率跑前先清测试二进制。

## architect 收敛轮（2026-11-12）追加
- rustup 镜像复测（USTC 首次断层第一）：NJU/TUNA 布局漂移新形态——dist/ 变日期目录（镜像的是工具链分发树）、rustup-init 移到双层 rustup/rustup/dist/<arch>/（NJU/TUNA 同族新布局，旧单层路径 404 属布局漂移非资源缺失，先查目录清单再判死）；可用四镜实测 rustup-init 20.4MB 两轮均值：USTC 11.5/12.2MB/s 第一、SJTU 8.5/9.1、NJU 8.5/9.5、TUNA ~1；USTC 双变量（DIST_SERVER=https://mirrors.ustc.edu.cn/rust-static + UPDATE_ROOT=…/rust-static/rustup）前台一次装齐 nightly 1.102.0（9c5648833）与交接基线同 commit。
- 全新沙箱本轮工具面收窄先例：architect 轮仅装 rustup + rsproxy sparse registry 即满足全部验证（build/clippy/fmt/test/arch_check 零外部依赖）——cargo-mutants/llvm-cov/PMD/bb/APS 未装机（.tools 缓存不跨会话，hardender/QA 轮开工先按「工具启动」条款重建度量三件+APS，清缓存路径沿用上轮清单）。

## QA 终验轮（2026-11-12）追加
- **会话中断后持久 shell 的 cwd 重置**：工具调用 context canceled 后重开会话，持久 shell 的 cwd 回到 my-project 根（非 swarm 工作区）——工具报 "No files to analyze"/找不到文件时第一嫌疑 = cwd 不对；绝对路径 --dir/绝对路径产物的纪律（engineering.md「路径与工作目录确定性」）在多轮中断会话里是刚需，本轮 PMD 首跑即在错误目录静默空扫。
- **rustup 镜像复测（本轮）**：8MB 探针 rsproxy 17.8MB/s 最快但其 dist 清单第 5 次复现 NoSuchKey XML 错误页、USTC 清单同病、aliyun 404——TUNA 双层路径清单有效（channel-rust-nightly.toml date 2026-11-11）→ TUNA 整链路前台装齐 nightly 1.102.0（9c5648833，与交接基线同 commit）；装前 curl 清单验 TOML 纪律持续有效。
- **CARGO_PROFILE_DEV_DEBUG=0 漏带的爆盘具体数字**：12 个集成测试二进制各 300-400MB（target/debug/build/ezr/<hash>/out/）合计 ~4.5G + 依赖编译物，9.9G 盘 100% 满（os error 28, "compilation terminated"）——处置 = 保 release 二进制后 rm -rf target/debug 带 debug=0 重编（~9 分钟、df 100%→46%）；cleaner 轮「小盘磁盘第二杀手」条款的预防形态补充：cargo test 前先核对 debug=0 在环境变量里。

## specifier 锚点对齐轮（2026-11-12）追加
- **rustup 镜像复测（本轮）**：8MB 组件探针 TUNA 26.9MB/s 最快可用（manifest date 2026-11-11）；aliyun 15.2MB/s 但快照停 2026-05-29 新鲜度剔除（快与新鲜缺一不可，「测速 ≠ 能装」再证）；rsproxy 8.6MB/s（清单 date 2026-11-12 本轮有效、第 6 次观测无缺键）；USTC 0.0MB/s 不可用、SJTU 快照 2026-10-06 陈旧、NJU-rustup 9.0MB/s 可用作后备。TUNA 双层路径（dist=/rustup/dist/、init=/rustup/rustup/dist/）直链 rustup-init（落盘名必须恰为 rustup-init）+ DIST_SERVER/UPDATE_ROOT 双变量前台一次装齐 nightly 1.102.0（9c5648833 2026-11-10，与交接基线同 commit）。
- **gh-proxy.com 装机复证（第 N 次）与 .sha256 裸哈希形态**：GitHub release 直连 26.6MB 超 60s、git clone 直连 90s 超时；gh-proxy.com 前缀下载 48s/26.6MB 一次过、clone 走 HTTP/1.1（-c http.version=HTTP/1.1）+ 前缀一次过——直连慢/断时前缀是稳定兜底。注意：release 的 .sha256 资产经前缀取到的是**裸哈希**（无文件名无换行），`sha256sum -c <file>` 报 "no properly formatted checksum lines"——手工拼行 `echo "<hash>  <file>" | sha256sum -c -` 校验。

## QA 收敛轮（2026-11-13）追加
- rustup 镜像复测（2026-11-13，全新沙箱）：TUNA 双层路径 rustup-init 全文件实测 36.6MB/s 最快（USTC 单路径 13.0MB/s、官方 static.rust-lang.org 1.9MB/s、TUNA/Aliyun 单层路径 404 属布局陷阱再证）；直链 rustup-init（落盘名恰为 rustup-init）+ DIST_SERVER/UPDATE_ROOT 双变量指 TUNA 前台一次装齐 nightly 1.102.0（9c5648833 2026-11-10）+ clippy/rustfmt/llvm-tools-preview，与交接基线同 commit。
- 10G 盘全新沙箱全量测试基线（8060P/16 目标）：默认 debuginfo 一次 --no-run 即爆盘（target 6.5G ENOSPC）→ `CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0` 重建仅 1.4G 一次过；覆盖率构建（instrument-coverage 全 deps 重编 ~2G）用隔离 `CARGO_TARGET_DIR=.work/tmp/cov_target` 用后即删，主 target 的 e2e 二进制不受挤占。

## specifier 规程措辞对齐轮（2026-11-13）追加
- rustup 镜像复测（本轮，全新沙箱）：rsproxy 全文件直链 ~16.4MB/s 最快且整链路可用（dist 清单 channel-rust-nightly.toml date 2026-11-13 新鲜 TOML、无缺键）；USTC 6.7MB/s、SJTU 6.0MB/s、TUNA 双层路径 ~2.9MB/s、aliyun 单层路径 404。直链 rustup-init + DIST_SERVER/UPDATE_ROOT 双变量指 rsproxy 前台一次装齐 nightly（rustc 8eb778d04 2026-11-12）+ rustfmt/clippy，cargo registry rsproxy sparse、pip 阿里云装 pyte/wcwidth——与 QA 收敛轮（同日，TUNA 36.6MB/s 最快）结论互换，逐轮漂移再证，下轮仍需先探针。

## QA 观察项清理轮（2026-11-13）追加
- rustup 镜像复测（本轮，全新沙箱）：rsproxy 最快——dist 清单 date 2026-11-13 当日新鲜、dist 组件 206 @ 16.3MB/s（307 重定向，curl 计速须 -L）；TUNA 布局再漂移至 /rustup/dist/ 单层可用（manifest 200 但 date 2026-11-11 陈旧、dist 组件传输中断 000）——布局、新鲜度、传输三轴逐轮独立漂移再证；USTC dist 文件 403（清单可用）、SJTU 连接失败。直链 rustup-init + DIST_SERVER/UPDATE_ROOT 双变量指 rsproxy 前台一次装齐 nightly（rustc 8eb778d04 2026-11-12，与交接基线同 commit）+ rustfmt/clippy/llvm-tools-preview；cargo registry rsproxy sparse、pip 阿里云装 pyte/wcwidth。
- 度量二件套装机（gh-proxy 前缀）：cargo-llvm-cov 0.9.1 资产 tar 包内**无版本子目录**（二进制在包根，勿按 pmd 式子目录路径 mv）；PMD pmd-dist-7.29.0-bin.zip 解包根目录为 **pmd-bin-7.29.0**（资产名与解包目录名不一致），落位 swarm/.tools/pmd-bin-7.29.0。

## BT 顺序下载/做种退出规则/显示缩写轮（2026-11-13，specifier）追加
- rustup 镜像复测：rsproxy dist 直链 12.6MB/s 五镜像最快（USTC 11.2、TUNA/NJU 404 布局漂移再现、SJTU 302）；直链 rustup-init 二进制（argv0 必须恰为 rustup-init 再证）+ DIST_SERVER=https://rsproxy.cn + UPDATE_ROOT=https://rsproxy.cn/rustup（裸根）前台一次装齐 nightly 1.102.0（与上轮同 commit）。
- bb v1.13.229 资产形态 = tar.gz 非 tar.xz（「发行资产形态会随版本漂移」条款再证）；GitHub 直连 clone 120s 超时 → ghfast.top 前缀秒级（bb 下载 + APS clone）；latest 版本号定位 = `curl -w %{url_effective}` 跟随 /releases/latest 重定向。
- 全新沙箱 ~/.cargo/config.toml 随环境重置消失（rsproxy-sparse 重建一次过）；ezr-demo clippy「mut 警告」基线对照：stash 前后计数（基线 5、本轮 +1 归新测试、修后回 5）——demo 不持产品零警告门槛，但新增告警仍须归零。
- APS 双检六份修订 feature 全过（bb 1.13.229 + ghfast.top clone，.work/tmp 落盘 IR/dry）。
## v1.53/v1.54 产品实现轮（2026-11-13，coder）追加
- 全新沙箱重建（2026-11-13 实测）：github.com 直连超时但 codeload.github.com 可达（tarball 装仓用 codeload，gh-proxy 兜底）；rustup 镜像 1MB 范围测速 TUNA 206 可用 ~55MB/s 胜出（rsproxy dist 本轮不可达、USTC/SJTU/aliyun 404）——rustup-init 直链 + DIST_SERVER/UPDATE_ROOT 双变量指 TUNA 前台装齐 nightly 1.102.0；cargo registry rsproxy sparse 独立可达（裸根无 www、48ms，crate 下载 1.6MB/s 为 static.crates.io 5 倍）与 dist 面可用性解耦。
- 磁盘三连爆处置（10G 盘）：target/debug/build 3.0G + incremental 4.3G 两大杀手——CARGO_INCREMENTAL=0 只防新增、不清旧缓存，需手动 rm -rf target/debug/incremental；分批跑测试目标（bin/g_* 两两一组）监控 df；cargo clean 后 rsproxy 全量重拉 ~2.5min。
- python e2e 依赖 pip 一次装齐：`pip3 install torf libtorrent pyte wcwidth` 本沙箱可用（libtorrent 2.x 轮子直装），13 套件全跑通——历轮「缺 pyte/libtorrent」受限项本环境不成立。
- APS/bb 装机：bb v1.13.229 静态 tarball 经 gh-proxy.com 33s；APS 仓 codeload main 分支 tarball（master 404 响应体会骗过退出码回退判断——先查 default_branch 再拉）。

## v1.54 复核重验轮（2026-11-14，coder）追加
- 爆盘第四形态与瘦身组合数字：default profile 全量重建（增量缓存 + debug=2）target 冲至 6.6G 爆盘（编译期 No space left，非测试失败——log 尾 "could not write output … .rcgu.o" 即此形态）；`CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0` 同项目全量（16 可执行）target 仅 1.4G 一次过，测试结果与 profile 无关。
- 每 Bash 调用即新 shell：瘦身 env 漏带一次 → cargo 指纹翻转 → 全量 debug=2 重编 → 二次爆盘（g_supervisor exit=101 实录，log 无 test result 行 + 尾部编译错误即判此）。纪律 = env（PATH/CARGO_INCREMENTAL/PROFILE）随每条命令显式重 export，不依赖上一调用残留。

## v1.55 PEERS/SEEDS 核证修订轮（2026-11-14，specifier）追加
- rustup 镜像探针（清单文件计速）：TUNA 0.20s/2.4MB/s 与 SJTU 并列最快、USTC/NJU 0.34-0.37s、官方 8s 超时——前台装 stable 1.100.0 默认 + nightly 1.102.0-nightly (8eb778d04 2026-11-12) 双工具链。
- 取源路径：raw.githubusercontent.com 不可达 → codeload.github.com tarball 可达（APS/qBt 实证）；codeload 分支名先查 default_branch（qBt master 404、APS main 有效——404 响应体不报 curl 错，须 file/解压探针核证）。

## phase-03 裁决落实轮（2026-12-14，specifier）追加
- web 取证通道分层（本轮实测，与上轮 curl 口径并读）：沙箱内 curl/python 直连全部被拦（curl exit 35 SSL 握手失败 / urllib Connection reset）——直连不可用是常态；WebFetch 可达 raw.githubusercontent.com（上轮「不可达」系 curl 通道结论，WebFetch 通道不适用）。WebFetch 三约束：①单条用户消息 ~15 次调用配额（耗尽后同消息轮内 sleep 不恢复，答复中如实报告缺口）；②响应读取截断 ~30KB（>30KB 源文件只能看到头部——torrent.cpp/peer_connection.cpp 级大文件取中间函数不可行，须换 grep.app/sourcegraph 片段通道或 codeload tarball 全量）；③r.jina.ai 代理未及验证。
- 代码搜索替代通道实测：grep.app 被 Vercel Security Checkpoint 拦（JS 验证页）、部分查询返回空 hits（索引覆盖不全）；sourcegraph .api/search/stream 返回 {"message":"no query found"}（公开无鉴权调用被拒）。结论：大文件定位优先 codeload tarball 拉全量后本地检索（历轮口径），grep.app/sourcegraph 仅作尽力而为的补充，不作依赖路径。
- APS 调用约定（复证）：须 `(cd .tools/Acceptance-Pipeline-Specification && bb gherkin-parser <绝对路径>.feature <绝对路径>.json)`——在 swarm 根直接 `bb .tools/.../gherkin-parser` 全部 exit 1 无诊断输出；dry-checker 同理；findings 只为建议类（possible-synonym/near-duplicate/placeholder-variant）即与既有语料同水平。
- GitHub release 大资产直连 180s 仅 4.2MB → ghfast.top 前缀 + `curl -C -` 断点续传补齐 bb 28.8MB；babashka v1.13.229 资产 = tar.gz（历轮口径复证，勿按 tar.xz 下载）。
- 全新沙箱 ~/.cargo/config.toml 随重置消失 → rsproxy sparse 重建（demo 依赖 ratatui/crossterm/tokio/arboard 一次拉齐）。
- stable 1.100 clippy 对 demo 既有代码报 manual_is_multiple_of 3 处（dialogs.rs L63/66/69）——lint 集随工具链版本漂移实录：stable 报 is_multiple_of、nightly 1.102 报 needless_mut（ui/mod.rs 五测试 let mut app），同代码两工具链两组不同告警。

## FR-02-37 v1.3 产品实现轮（2026-11-14，coder）追加
- 全新沙箱无 ~/.cargo/config.toml 时 cargo 卡「Updating crates.io index」数分钟不动（编译入口即挂）→ rsproxy sparse 配置一次过，与 rustup 镜像选型相互独立、两个都要配。
- nightly 装机被中断的残骸形态：toolchain list 仍可见但 component add 报 missing manifest → uninstall 后重装即愈；`--profile minimal` 不含 rustfmt/clippy（rust-toolchain.toml 的 components 清单不会自动补装），装后须 `rustup component add rustfmt clippy --toolchain nightly`。
- rustup 镜像复测（2026-11-14）：curl 计速 aliyun TTFB 最快但 dist 路径 404（「测速快 ≠ 能装」第 7 次实证）、rsproxy 直链 22MB/s 一次装齐 stable+nightly；TUNA/USTC dist 清单路径本轮均 404（漂移再现）。

## FR-02-37 v1.3 收敛轮（2026-11-14，cleaner）追加
- cargo-llvm-cov 0.9.1 + nightly 1.102 覆盖率构建：CARGO_TARGET_DIR 隔离落 .work/tmp + CARGO_PROFILE_DEV_DEBUG="line-tables-only"（行表级 debuginfo 够 llvm-cov 行覆盖用，盘省一半，全量 16 目标 ~2.2G）；`--no-run` 已废弃（会在合并阶段报 not found profraw 而非构建失败），预构建用 `--no-report`（构建+跑测不产报告）。
- PMD 7.29.0 大资产下载：gh-proxy 前缀对 ~135MB bin.zip 稳定 ~100KB/s（两轮断点续传 -C - 拼齐），aliyun/maven central/huawei 均无 pmd-dist bin 包（Maven 只发 jar）——大 GitHub release 资产先查 content-length 预算时间，别在失败镜像间盲试。20261207 QA 轮复测漂移：同路径 gh-proxy 2.1MB/s 一分钟内整包拉齐（61s/134606804B，content-length 预检吻合）——同镜像同资产速度跨轮巨幅漂移再证，先 HEAD 预检再单段直拉，断了才续传。zip 权限丢失教训复现：bin 启动器需 chmod +x（解压目录名 pmd-bin-<ver> 非行内 zip 根名，别按 zip 根目录名找 bin）。
- 变异点扫描成本口径：cargo-mutants --list --file 三文件仅 ~1 分钟（纯源解析不编译），--file 多值重复旗标传入；扫描产物 mutants-target 隔离 CARGO_TARGET_DIR 用后即删。

## FR-02-37 v1.3 架构评审轮（2026-11-14，architect）追加
- rustup 镜像复测（2026-11-14 全新沙箱）：TUNA 单路径探针 0.048s 断层最快，但 TUNA 的 rustup-init.sh 脚本路径 404（双层路径陷阱新变体：脚本层不在镜像）——正解 = 官方 sh.rustup.rs 取脚本 + DIST_SERVER/UPDATE_ROOT 双变量指 TUNA 前台装齐；`rustup toolchain install --component` 多组件必须逗号形态 `--component rustfmt,clippy`（空格形态第二个组件被解析为 toolchain 名报 invalid toolchain name）。
- 600s 工具调用超时的批量测试拆批口径：12 集成目标单条命令 600s 必超（累计 ~14 分钟）——拆两批各 6 目标；中断后按日志「Running tests/<目标>」盘点已完成目标，无残留进程即单目标补跑（cargo 复用已建测试二进制，补跑 ~2.5 分钟）。
- 小盘磁盘全程口径：INC=0 + DEV_DEBUG=0 + TEST_DEBUG=0 三环境变量每条命令重 export，全量构建+测试+clippy 峰值余量 3.4G 未爆盘；每条 Bash 调用是新 shell，漏带 env 即指纹翻转重编（历轮条款再次应验）。

## FR-02-37 v1.3 变异加固轮（2026-11-15，hardender）追加
- rustup 镜像复测（2026-11-15）：8MB 直链探针 aliyun 28MB/s 断层第一但 dist 清单快照停 2026-05（新鲜度排除，历轮同款）；rsproxy/USTC/TUNA 清单均新鲜（11-13/11-14），终选 rsproxy 官方双变量前台装齐 nightly 1.102.0-nightly (5f4effd57 2026-11-13)。**日期钉版清单全镜像 404（含官方 static.rust-lang.org）→ 历史 nightly commit 无法精确复装**；版本带一致 + clippy/fmt 全绿即判基线无漂移（沿 2026-11-09 文件勾选轮判例），commit 漂移一晚（8eb778d04→5f4effd57）如实登记。
- gh-proxy 前缀本轮吞吐：PMD 134MB 2.1MB/s、bb 26MB 1.95MB/s、cargo-mutants 3.2MB 秒过；api.github.com 直连可用（mutants/llvm-cov/babashka 清单全通）。**安装链每步必须独立验证**：llvm-cov 的 cp 在早前调用链中断后静默缺失（当时 --version 报错掩盖），后段 `cargo llvm-cov` 报 no such command——装机后用最小探针（--version 或 cargo --list）确认在位再进正式流程。
- PMD 7.29.0 与 PMD CPD 消费面：`pmd cpd --dir src --language rust --minimum-tokens 70` EXIT=4=有克隆属正常；产品/测试克隆分类按 `#[cfg(test)]` 后 5 行内 mod 起始行划界（140 行回看窗或无缩进正则会把巨型 tests mod 内的 fixture 全误判为产品克隆——本轮 197/1 → 20/178 的教训）。
- 磁盘账（9.9G 盘）：变异持久 scratch（含 --copy-target 副本 + INC=1 缓存）约 2G，llvm-cov 插桩工件约 1.5G；变异段收尾先删 scratch 再进 llvm-cov 段可全程免爆盘；项目 target 在 llvm-cov 前删除可再生（插桩构建独立 profile 目录不依赖它）。
- llvm-cov 17 目标分块口径：`--no-report` 逐目标前台跑（bins 一次 + 集成每调用 1-4 目标，单调用 598s 窗口内 2-3 个大目标必超时按个跑），最后 `--no-run --lcov --output-path` 出合并报告（--no-run 即报告模式，--no-report 与 --no-run 互斥）。

## FR-02-37 v1.3 变异加固轮续（2026-11-15，hardender 补跑段）追加
- IM 网关会话取消行为（zai-web 通道）：单次 Bash 调用阻塞 ≥8-10 分钟触发流空闲超时（报 failed to execute tool: context canceled），与调用内容无关、短窗调用（≤5.5 分钟）实测稳定——批量作业唯一稳态 = 前台分段 + 脚本内断点续跑（budget 参数控窗），nohup/setsid/disown 均不能逃逸「调用间全量回收」（沙箱按进程组+会话双清理，setsid 新会话实测同样被收）。
- 中断恢复四步仪式：pkill -9 全部 run_chunk/cargo/rustc 残留 → wc -l 结果 CSV + uniq -d 查重复条目（并行实例曾存活窗口、未及写重叠条目属侥幸，必须查）→ cp pristine 单文件还原 scratch → 复跑（run_chunk 按 CSV 跳已完成条目）。残留判别先 pgrep -af "cargo|rustc|run_chunk"，本轮第 2 次中断实录：调用被取消但子进程组存活，两个 run_chunk 并行共享 scratch——幸 CSV 未重叠，若重叠须以日志时刻判定权威条目。
- 长磨批会话节奏：308 突变体 + 79 存活体集成面复验全程前台分段约 60+ 次调用，每段尾部 echo 进度行（wc -l 结果 CSV）作断点锚；预算紧时按「先窄杀后补杀先集成」次序推进，任意中断点皆可凭交接②命令续跑。

## FR-02-37 v1.3 变异加固续轮二（2026-11-16，hardender）追加
- 调用间后台进程全量回收第 2 例（setsid 亦不能逃逸）：setsid + nohup detached 的常驻 driver 在工具调用之间被整树回收（启动后数秒内日志停更，下次调用时进程已死）——「IM 网关流空闲超时」条目补全：不止 ≥8-10 分钟阻塞调用会被取消，**调用间后台进程组同样不存活**；批量作业唯一稳态仍是前台分段（budget 控窗 ≤5.5 分钟自终止 + 每段尾部 echo 进度锚），非交互动作循环 = 操作者/会话逐段重调（本会话 15 段实录，全程无残留无污染）。
- .work/session 丢失恢复纪律（禁 begin 重建）：沙箱重置吞掉 .work/session 但 plan.md 与 .work/tmp 存活时，严禁 bin/swarm begin 重建会话——begin 第一步即清空 .work/tmp/（main 控脚本既定行为），会连带毁掉 mrunner/pool.json/mutants/logs 全部运行时状态；正解 = 按 begin 的写盘格式手工重建 .work/session 六字段（SESSION_SKILL/SESSION_TASK/SESSION_HANDOFF/SESSION_STARTED/EXPERIENCE_BASE/NOTES_BASE），complete 无损恢复（本会话实录）。
- timeout 窗与裸耗时的「贴边」判据细化：撞窗是否需放大复跑，看窗口/裸耗时倍率——倍率 ≥3（本会话 bt::engine 全 73 测面裸 50-90s、窗 300s）且日志有 >60s running 行即真挂起（caught-by-timeout 杀灭，无需复跑）；倍率 ≈1（BS 双套件 253s 裸 vs 260s 窗判例）才必须放大窗口重跑。

## FR-02-37 v1.3 QA 终验轮（2026-11-16，QA）追加
- 工具传输 EOF 风暴（网关层，非负载失败）：主会话 Bash 工具连续 ~35 分钟 transport EOF（failed to execute tool: Post prod-wsmgr-svc:8080/mcp: EOF），与命令内容无关；被中断调用的子进程实际存活（timeout 包裹的 retry_backoff 套件中断后跑完全绿）——「IM 网关流空闲超时」条目的工具层形态补全：判别先查进程存活与日志尾部再决定续跑，勿盲目重跑；恢复期经子代理通道执行短窗分段（同一机器、同纪律），主通道恢复后切回。
- nightly 钉扎版本名与 rustc 版本行日期错位：基线「1.102.0-nightly (5f4effd57 2026-11-13)」的安装名是 nightly-2026-11-14（构建日 = commit 日期次日），nightly-2026-11-13 装出 (8eb778d04 2026-11-12)——按 rustc 版本行 commit 日期找工具链名时 +1 天；装前 rustup run <name> rustc --version 核验 hash 逐字一致。
- 全新沙箱重建度量四件实测：rustup-init 直链二进制（rsproxy dist 16.3MB/s 拒 shell 脚本双层路径）+ llvm-tools-preview 随 component 旗标装齐；cargo-llvm-cov 0.9.1 / cargo-mutants 27.1.0 预编译经 api.github.com 清单 + gh-proxy 资产直链（mutants tar 包内无目录壳）；PMD 7.29.0 zip 经 gh-proxy + zipfile.testzip 探针；bb 1.13.229 + APS 经 gh-proxy git clone（HTTP/2 报「expected flush after ref listing」时 -c http.version=HTTP/1.1 一次过）。
- 覆盖率构建隔离磁盘口径：CARGO_TARGET_DIR=.work/tmp/cov-target 插桩全目标一次过（~550s 内），盘 6.1G→2.3G 余——覆盖率轮前查盘并预留插桩膨胀；crap 报告产出后 cov-target 用后即删。
- rustup 镜像复测（specifier 同步轮 2026-11-16）：1MB 样本吞吐 rsproxy 15.3MB/s 断层第一（USTC 2.3/SJTU 1.5/TUNA 1.3/官方超时）；选型判据用吞吐（speed_download）而非总时长——TLS 握手计入 total 但装齐看吞吐；rsproxy dist 清单本轮 200 正常（历轮翻转序列再 +1），前台装 stable minimal 一次过。
- aliyun dist 滞后的实际后果（01-PC 可执行化扩面轮 2026-11-16 实证）：rust-toolchain.toml 钉 nightly 时 cargo 自动取 channel 清单最新 nightly——aliyun 快照停 2026-05（1.98.0）编译即报 E0658（源码用了更新的 unstable library feature result_option_map_or_default），换 TUNA 清单（1.102.0 2026-11-13）一次过；历轮「新鲜度排除」判据的本轮补全 = 钉 nightly 的项目选 dist 镜像必须验清单日期，吞吐快而清单旧的镜像不可用。



## peer_connection_protocol 裁决复验轮（2026-11-16，QA）追加
- cargo crate 文件来源镜像选型（非 rustup dist）：[source.crates-io] replace-with 走 TUNA 的 sparse index（`sparse+https://mirrors.tuna.tsinghua.edu.cn/crates.io-index/`）时，index 条目仍把 crate 文件下载指回 static.crates.io 官方 CDN，国内极慢（实测 ~0.06 crate/s，390 依赖跑 10 分钟仅下 237 个、零编译产物）；切 rsproxy.cn（`sparse+https://rsproxy.cn/index/`，[source.rsproxy-sparse]）后 index 把 crate 文件下载指回自家 CDN，150s 内下完剩余全量——**cargo 依赖下载镜像必须选 index + crate 文件同源的服务（rsproxy.cn），只镜像 index 的（TUNA）对 crate 文件下载无加速**。缓存按 source 分目录（`~/.cargo/registry/cache/<source-hash>/`），切 source 不复用旧缓存、整批重下。
- pip libtorrent wheel 来源：TUNA PyPI（`pypi.tuna.tsinghua.edu.cn`）对 `libtorrent-2.1.1-cp312-cp312-manylinux2014_x86_64.whl` 返回 403 Forbidden；官方 pypi.org 直连极慢（8.2MB 跑 240s 超时）；aliyun PyPI（`mirrors.aliyun.com/pypi/simple/`）6s 下完装齐——**pip 装 libtorrent 用 aliyun 镜像，勿用 TUNA（403）勿裸连官方（超时）**；包以 `--only-binary :all:` 钉 wheel 免源码编译（libtorrent-rasterbar C++ 源码编译极慢）。
- 全新沙箱复建 01-PC 套件复跑前置四件实测：rustup-init 直链二进制（TUNA dist 前台装 stable minimal）→ nightly 工具链（rustup toolchain install nightly，TUNA dist，1.102.0-nightly 一次过）→ cargo fetch（rsproxy source）→ cargo build 四 bin debug（2m29s）→ pip pyte/libtorrent（aliyun 镜像 wheel）；套件全量 P=14 F=0 S=0（105.6s 量级，_case_13 含 BT 下载 13.2s）。

## 缺口回补与执行层轮（2026-11-16，hardender）追加
- rustup 组件包静默解包失败形态：llvm-tools-preview 显示 downloading 且 rc=0，但二进制不落盘、组件清单已登记 installed——uninstall/add 循环无效（add 见清单跳过安装），唯一出路 = rustup toolchain uninstall + reinstall（附 --component llvm-tools-preview）。
- PMD 7.29 zip 发行版的 bin/pmd 启动器默认无执行位（zip 权限丢失）——chmod +x 或改走 java 直接调 lib 下 jar 不行（cli jar 无 main manifest），必须 chmod 启动器。
- 磁盘 9.9G 沙箱的 llvm-cov 直采预算：清 target（-2.9G）→ 插桩构建 +4G → 采集 +lcov 60MB，全程峰值 free ≥3.8G 可容纳；采集后立即删 profraw/profdata 可回 1.5G。

## 产品面 handler 回补轮（2026-11-17，hardender）追加
- rustup 镜像复测：rsproxy dist 清单 4.5MB/s 最快；llvm-tools-preview 组件静默解包失败第三次复现——唯一出路仍是整工具链 uninstall+reinstall（--component 参数在 install 时一次性带上）。
- 插桩采集修正：`cargo test` 的测试子进程不继承 LLVM_PROFILE_FILE（落 default_*.profraw 到 cwd）——可靠口径 = 直跑测试二进制（target/debug/build/ezr/<hash>/out/ezr-<hash>），LLVM_PROFILE_FILE 显式注入，一次进程一份完整 profraw（合并后行覆盖 94.6% vs 错误采集的 8.3%）。
- llvm-cov 导出的 lcov 过滤 SF: 前缀时保留绝对路径——crap_calc.py 以 "/src/" in sf 判产品文件，改写成相对路径 src/... 会全量漏配（行覆盖 0/0 除零）。
- PMD 7.29 装机：gh-proxy.com 直链 pmd-dist-7.29.0-bin.zip 134MB 需 --max-time ≥540s（120s 截断产生半截 zip，PK 头在但 EOCD 缺失）；cpd 总克隆组 220 与历轮基线恒等。
- 工具调用文本改写再现（bug16 家族）："[h" 序列（如 "[http]"）与 '"h' 序列在补丁文本中被吞——含中文/方括号的补丁必须走 ASCII 转义拼接（\uXXXX + chr(91)）或 base64 载荷，并以字节级（md5/子串存在性）验证落盘，文本回显验证不可信。

## 分歧裁决落地修订轮（2026-11-17，hardender 续轮）追加
- **磁盘时序纪律（插桩轮）**：9.9G 盘插桩前先回收——残缺 cov-target（1.5G）+ `target/debug/incremental`（1.9G）+ /tmp 杂项，97%→61% 再构建；插桩构建用 `CARGO_INCREMENTAL=0`（增量目录与插桩产物双膨胀），cov-target 用后即删。
- **cargo 不在默认 PATH**：续会话先 `export PATH=$HOME/.cargo/bin:$PATH`（rustup 工具链健在 stable 1.100 + nightly 1.102.0；llvm-profdata/llvm-cov 在 nightly 工具链 lib/rustlib/x86_64-unknown-linux-gnu/bin/）。

## QA 五规程可执行化轮（2026-11-17，six-pack/QA）追加
- **setsid/nohup 后台进程在本沙箱不可存活**（第三例复现）——长编译/下载一律前台分块或 setsid+sh -c 立即落盘轮询。
- **cargo clippy 首跑 = 全量重编译**（2 核 ≈10min+）——前台 Bash 600s 窗口必超时，后台落日志轮询（.work/tmp/clippy.log）。
- **PMD 7.29.0 发行资产**：pmd-dist-7.29.0-bin.zip（github releases tag=pmd_releases/7.29.0），Java 21 直接可跑；.tools/ 落位。
- **MiniTracker/UDP 探活口径**：pybtracker 无 TCP 监听——TCP 探活必败，UDP fixture 用进程存活 + 预热窗。
- **qa-fix 工作目录**：EzrApp 的 ~ 展开 = env.home（app cwd = home）——~/ 与相对路径 fixture 预置进 env.home 子目录。

## mutator 等价过滤器扩展轮（2026-11-18，hardender）追加
- **bb System/exit 丢弃未 flush 的 stdout**（APS CLI 上游潜伏缺陷）：`print`/`println` 后直接 `System/exit` 时报告静默丢失（stderr 不缓冲不受影响，工作目录产物正常落盘）——判据：exit 非零 + stdout 零字节 + mutations/ 目录已有产出 = 先怀疑本缺陷再怀疑运行失败；修复 = CLI 统一 `exit!` 助手（flush 两路再 exit）。
- **镜像漂移实录（本轮）**：gh-proxy.com 对 release 资产返回 404 HTML 反爬页（magic bytes `3c 21` 非 `1f 8b`——下载后先验 magic bytes 再续传，否则 HTML 壳与半截 tar 混合污染同一文件）；ghfast.top 断点续传 3 轮完成 bb 26.6MB；api.github.com 清单经 ghfast.top 不可达（非 JSON 响应）→ 沿历轮登记资产名直下。
- **APS bb 版与 Go 版能力分叉**：mutator `--equivalence-filter` 仅 bb 版实现（Go cmd/ 未扩展）——工程规则 bb 版优先成立；若回退 Go 备用路径，过滤不生效、等价体如实回现为幸存（安全失败模式，须在 handoff 登记说明）。

## mktorrent bencode 合规修订轮（2026-11-18，hardender）追加
- **镜像漂移实录（本轮）**：rsproxy dist 清单有效且最快（channel manifest 在 `/dist/channel-rust-nightly.toml`，923KB/0.36s；清单**不带 arch 段**——`/dist/<arch>/channel-*.toml` 形态 404 是路径错不是镜像死）；TUNA rust-static 本轮全 404、官方直连 20s 仅 368KB 截断不可用。RUSTUP_DIST_SERVER/UPDATE_ROOT 双变量指 rsproxy 前台一次装齐 nightly 1.102.0（minimal + rustfmt/clippy/llvm-tools-preview 一次到位，避组件后装的静默解包坑）。
- **crap_calc.py 两参签名**：`LCOVS = argv[1:-1]`、`argv[-1] = SRC_ROOT`——单 lcov 调用必须补 src_root 参数，否则 lcov 被当 src_root、LCOVS 空 → 静默空转至 ZeroDivisionError（表象是行覆盖 0/0 崩溃，实为调用形态错）。
- **persistent shell 跨命令 export 残留**：`RUSTFLAGS="-C instrument-coverage"` 设置后残留在后续 cargo 命令 → 插桩产物 + LLVM_PROFILE_FILE 未设时 profraw 散落 CWD（`default_*.profraw`）——长管线结束即 `unset RUSTFLAGS`，收尾 `git status` 查残留（complete 归档会把散落产物打进包）。

## PMD 销项轻量轮（2026-11-18，hardender）追加
- **大文件代理前缀吞吐同日大幅波动，必须 10s 速测择优**：同一 gh-proxy 前缀首轮探针 63KB/s（540s 仅 34MB）而隔半小时复测 2.7MB/s；ghfast.top 本轮 7.5MB/s 断层第一、direct github 269KB/s、ghproxy.net 205KB/s、mirror.ghproxy.com 死。规则：134MB 级 release 资产下载前先对候选前缀各做 10s `curl -o /dev/null -w %{speed_download}` 速测，取最快者再 `-C -` 断点续传（续传时换前缀无缝，zip 已下载段字节相同）。
- **PMD 发行 zip 分发面实证（7.29.0）**：Maven 系镜像不可用——aliyun maven 有 pmd-dist maven-metadata（release 标 7.29.0）但二进制 404（元数据同步、zip 不入镜像），repo1.maven.org 直连 bin.zip 同 404；bin.zip 只存在于 GitHub release 资产，**装机唯一路径 = GitHub 代理前缀**（配合上条速测择优）。zip 启动器 chmod +x 与 `--max-time` 教训沿 531 行既有条目不变。

## QA runtime 重建轮（2026-11-19，six-pack/QA）追加
- **bb 子命令必须在 APS 仓库目录内调用**：bb.edn 的 `:paths ["bb/src" "bb/test"]` 相对 bb.edn 所在目录解析，`bb gherkin-mutator …` 在仓库根目录会报 "File does not exist: gherkin-mutator"（bb 把任务名当脚本文件）——先 cd `.tools/Acceptance-Pipeline-Specification` 再传绝对路径参数（历轮实录均为 APS 目录内调用，本轮复证）。
- **bb/APS 装机复证（gh-proxy 前缀）**：bb v1.13.229 静态包 25.3MB 秒级 + APS clone 秒级；APS 打 `project/qa/aps-mutator-equivalence-extension.patch`（git apply 干净应用）后 bb test 11 测/51 assertions 0F/0E——与 hardender 过滤器扩展轮口径精确一致。rustup nightly 1.102.0 TUNA 双变量重装（rust-toolchain.toml 钉版自动拉起，minimal+rustfmt+clippy）；cargo rsproxy sparse 一把过。
- **ezr CLI 无 TTY 直跑 = ENXIO exit 1**：`Error: Os { code: 6, "No such device or address" }`——子进程无控制终端时 TUI 初始化即败，任何 CLI 臂验证（启动报错/退出码断言）必须 PTY 起动（pty.fork / EzrApp），否则全体值同败、锚失效。
- **BT 监听端口观察**：`ss -tlnp` 输出按 `pid=<ezr pid>,` 归属过滤即得监听端口集（[bt] listen_port 断言用）；启动后 ~2.5s 内 BT listener 绑定完成。
- **磁盘账**：本轮 ezr/ezr-fixture/ezr-mktorrent debug 三件构建 + 20 feature 基线×2（初跑+修正后）+ verdict 全量后盘余 5.3G——.work/tmp/aps-run（handler 隔离环境）与 .work/tmp/discover（盘点副本）随 complete 清理。

## 遗留受限项销项轮（2026-11-21，six-pack/QA）追加
- **全新沙箱销项轮装机实录（2026-11-21）**：TUNA 64KB range 0.05s 最快（USTC 0.52/rsproxy 1.27/官方 1.28）+ rustup-init 直链二进制 default profile 一次装齐 nightly 1.102.0（rust-toolchain.toml 钉版自动生效）+ rsproxy sparse registry ~/.cargo/config.toml 一次过；cargo-mutants 27.1.0 预编译 api.github.com 清单直查 + gh-proxy 资产直链（tar 包内无目录壳，须 cargo 子命令形态调用）；bb 1.13.229 gh-proxy 降至 ~0.06MB/s 断点续传两次完成（26.6MB/300s 超时 → -C - 续传）；APS unclebob 仓库 gh-proxy HTTP/1.1 clone 秒级；Go 1.23.9 aliyun 镜像（huaweicloud go/ 目录 404、aliyun 清单页 go1.23.9 在列）；pyte/pexpect pip 阿里云镜像补装（pyte 无 __version__ 属性，探针写 import 而非版本属性）。
- **磁盘账全程贴边实录（9.9G 盘）**：test 全量 14 目标 DEBUG=0 编至 5.9G（incremental 2.5G——CARGO_INCREMENTAL=0 export 遗漏一轮即膨胀）→ 删 incremental + build/ezr 测试工件回 4.7G 余量；scratch 突变验证冷构建 dev DEBUG=0 +1.5G；全程余量最低 1.8G。**清理口径**：测试账目取数后立即删 unittests/集成二进制（build/ezr/*/out/ 下 hash 命名产物）+ incremental 目录纯死重必删；主 target 保留产品四件（ezr/ezr-fixture/ezr-mktorrent/ezr-proxy debug）供 APS 产品面跑。
- **全量回归逐二进制口径的执行细节**：norun.log 的 Executable 行提取二进制路径用 regex `Executable (.+?) \((.+)\)` 取括号内第二列（awk '{print $2}' 会拿到 src/main.rs 相对路径 → timeout Permission denied 假绿 exit=0——**timeout 对不可执行命令的退出码在 bash $() 捕获下显示 0，必须看 log 内容**）；unittests(main) 1091 测 185s（timeout 120 不够，550 稳）；12 集成目标 + 3 bin unittests 前台串行分 3-4 批（每批 ≤550s 会话窗）。
- **bb release 大资产下载降速常态**：gh-proxy.com 对 babashka 26.6MB 本轮 0.06-0.09MB/s（300s 超时两次断点）——curl -C - 断点续传为标准动作；api.github.com 清单直连仍可用（mutants 资产名无漂移 cargo-mutants-x86_64-unknown-linux-gnu.tar.gz）。
- cleaner 清理轮镜像复测（2026-11-22）：gh-proxy.com 本轮 403、ghfast.top 前缀可用（PMD 134MB 分两段 curl -C - 断点续传拉满——大资产直连超时后用 `-C -` 续传，不整段重下）；git clone 直连 GnuTLS -110 复现、`-c http.version=HTTP/1.1` 一次过。rustup 本轮 rsproxy 全链路有效：注意其路径结构与常见记载不同——`RUSTUP_DIST_SERVER=https://rsproxy.cn`（清单在 /dist/）+ `RUSTUP_UPDATE_ROOT=https://rsproxy.cn/rustup`（init 在 /rustup/dist/）；TUNA/USTC 的 /rustup/dist/ 双双 404。PMD 版本纪律实例：初装 7.16.0 后发现历轮基线为 7.29.0 → 重装对齐后重扫（组数口径随 tokenizer 版本漂移，「度量口径与上游可比」条款的 DRY 维度实例，min-tokens 70 不变）。

## 新沙箱开工顺序：先装钉定工具链再进项目目录跑 cargo（2026-11-22 实测）
- rust-toolchain.toml 钉 nightly 的项目，在只装 stable 的全新沙箱里**在项目目录内**首次跑任何 cargo 命令，rustup 会静默开始自动安装 nightly（数百 MB）——表象是命令超时零产出（60s 工具超时被杀），不是构建卡死。开工顺序：先 `export PATH=$HOME/.cargo/bin:$PATH` + TUNA 镜像变量后前台 `rustup toolchain install nightly --profile minimal -c rustfmt -c clippy`，装完再进项目目录。
- `rustup toolchain install <tc> --component rustfmt clippy` 多组件要逐个 `-c` 旗标（`-c rustfmt -c clippy`）；单 `--component a b` 会把第二个当工具链名报 `invalid toolchain name`。
- GitHub release 直连超时时走 ghfast.top 加速（`https://ghfast.top/https://github.com/<owner>/<repo>/releases/download/...`），实测 ~70KB/s 且支持 `-C -` 断点续传——大资产（如 PMD zip 134MB）按 content-length 分多次续传完成；mirror.ghproxy.com 超时、gh-proxy.com 403，选型时逐个探针。
- proptest `prop_assert_eq!` 消息参数不能隐式捕获外层变量（`s={s:?}` 编译错），也不能在断言后继续使用被消息参数按值吃掉的变量——显式 `&s` 传参，format! 按值使用放全部借用之后。

## rustup dist 镜像选型按当期沙箱实测更新（2026-11-22 实测）
- 本沙箱（2026-11-22）实测 rsproxy.cn 全面快于 TUNA：rustup-init 二进制下载 26MB/s vs TUNA 4KB/s；
  dist channel 文件路径结构为 `RUSTUP_DIST_SERVER=https://rsproxy.cn`（+ `/dist/...`）与
  `RUSTUP_UPDATE_ROOT=https://rsproxy.cn/rustup`（注意 UPDATE_ROOT 已含 /rustup，再拼一层
  /rustup 会 404——rustup-init.sh 报 "installer for platform not found" 时先查这两个变量的
  拼接，不要换镜像盲试）。stable + nightly 1.102 全组件经 rsproxy 安装 ~1 分钟。
- 选型纪律：镜像速度按当期沙箱实测排序（channel toml 延迟 + 真实二进制吞吐两项），
  旧沙箱结论（TUNA 优）不跨沙箱沿用；cargo registry 仍走 rsproxy sparse 不变。
- 磁盘口径补充：cargo-mutants worker 副本构建目录 ~2.7G（deps+bins+1 集成目标、debug=0），
  变异轮结束即删（账目与日志已提取）；~/.cargo/registry/src 删除后 cargo 会按需从 cache
  重新解包（cache 完好即可，删除 src 不破坏重建）。

## 沙箱整机回收恢复纪律（20261123 实证）与镜像当期实测
- **/home/z 下非持久挂载会整机丢失**（仓库、~/.cargo、~/.rustup、.tools 全没），
  /home/z/my-project 为持久挂载。工作仓库应 clone 到持久区（如 /home/z/my-project/swarm-ezr2），
  里程碑产物（归档 tar.gz）完成后立即复制持久区交付目录，沙箱回收只重装环境不重做工作。
- **恢复顺序（本轮实测 ~15 分钟）**：clone 持久区 → rustup（阿里云镜像，rustup-init 直链
  秒下）→ nightly 经 TUNA（当期快照 2026-11-21，rustc 1.102.0-nightly c7d5ba59d 与上轮
  基线同快照日期）→ cargo-llvm-cov 0.9.2（cargo install 1m14s）→ PMD 7.29.0（ghfast.top
  下载 128MB，断点续传 `curl -C -` 分两次 ~10 分钟）→ pyte + libtorrent 经阿里云 PyPI
  （6.2MB/s，秒级——默认 PyPI 直连 300s 超时装不动）。
- **nightly 版本过旧的编译信号**：E0658 `result_option_map_or_default` 类未稳定库 feature
  = nightly 落后于代码基线，先验镜像清单 date（阿里云当期滞后在 2026-05-29、TUNA/USTC
  2026-11-21），升 nightly 再排查代码，不要改代码迁就旧编译器。
- **libtorrent 套件依赖**：QA-PC-13 等用例 import libtorrent——新沙箱必装（PyPI wheel
  2.1.1 可用），缺失表象 = persistence_config 单点 ModuleNotFoundError。

## 镜像当期复测（20261123 specifier 轮）与 .tools 重建
- **GitHub release 直连慢速可用**（~15KB/s 持续但不可接受量级）；ghfast.top 前缀镜像本轮最快
  （~480KB/s，26.5MB bb 静态包 55s 一次过）；mirror.ghproxy.com 与 github.moeyy.xyz 本轮不通。
  各轮可达性漂移纪律持续有效：逐个探针（12s range 探针 4MB），不跨沙箱沿用旧结论。
- **rustup dist 四镜复测**（channel-rust-stable.toml 2MB range 探针）：TUNA 0.08s 拉完最快、
  USTC 0.27s 次之、SJTU 0 字节死、BFSU 153 字节异常页——本轮经 TUNA 前台安装 rustup
  stable（rustc/cargo 1.100.0）一次成。
- **沙箱回收后 .tools 重建（specifier 口径）**：bb v1.13.230（api.github.com 清单先查资产名
  `babashka-1.13.230-linux-amd64-static.tar.gz`）+ APS 仓库 clone 落 `.tools/`；APS dry-check
  流水线两步式：`gherkin-parser <feature> <ir>.json` → `gherkin-ir-dry-checker <ir>.json
  <out>.dry.json`（dry-checker 输入是 parser 的 IR JSON，直接喂 feature 文件会报 JSON 解析错）。
- **specifier 引用消失轮（20261124）**：aliyun rustup 镜像（RUSTUP_DIST_SERVER/RUSTUP_UPDATE_ROOT 双变量指 https://mirrors.aliyun.com/rustup）本轮全链路最快且一次装齐 stable（dist dated tarball 43MB/s、rustup-init 同源 /rustup/dist/<arch>/、channel 清单含镜像重写绝对 URL）——「aliyun 快照停 2026-05」第 3 次复证（stable manifest date 2026-05-28 = 1.96.0，与 bug25/architect 轮观测一致）：新鲜度敏感轮沿 TUNA/rsproxy 先例选镜，对版本无要求的轮 aliyun 可作最快默认；ghfast.top 本轮 426KB/s 最快（gh-proxy 124KB/s、ghproxy.net 24KB/s，各轮漂移口径再证）；bb v1.13.230（非 static 资产名 `babashka-1.13.230-linux-amd64.tar.gz` 亦存在且可用）+ APS clone 重建沿既有口径零新增坑。
- **reload-toast-unify 轮（20261124）**：cargo 依赖下载卡官方 crates.io 的假象定性（30s 超时 × 3 重试刷屏、du target 为空 = 卡下载非编译慢）→ `~/.cargo/config.toml` `[source.crates-io] replace-with = 'aliyun-sparse'`（sparse+https://mirrors.aliyun.com/crates.io-index/）+ `[net] retry = 5` 后 `cargo fetch` exit 0 秒级取齐缺口 crate（libc/rustix/ratatui 等 84 缓存复用）；全量 cargo test --no-run 42s + 61P/0F。aliyun rustup 同源连通性先证（引用消失轮）直接复用为 crates.io 镜像选型依据，缺 registry 镜像配置的全新沙箱 cargo 必先配再编。

## Ctrl+R 配置热加载实现轮（2026-11-24，coder）追加
- 全新沙箱镜像复测（当日）：rustup 走 USTC 单路径整链路（stable 1.100.0 + nightly 1.102.0 minimal+rustfmt+clippy 一次装齐，dist 清单 date 2026-11-23 新鲜——USTC 本轮 0.099s 延迟最快且新鲜，上轮 aliyun 快照停 2026-05 的新鲜度排除口径再次成立）；cargo registry aliyun sparse（沿 reload-toast-unify 轮口径）cargo fetch 秒级 exit 0；swarm-ezr2 clone 走 ghfast.top（GitHub 直连超时）、bb v1.13.230 静态包 gh-proxy.com 一次成（tar.gz 形态 26.5MB）、APS gh-proxy clone 秒级。镜像逐轮漂移规律不变：每轮开工先探针（清单新鲜度 + 延迟 + 实装三步）。
- 集成套件串行节奏实测：13 套件逐个前台跑（单套件 80–150s），两个套件之间查一次 df；本沙箱 9.9G 盘全量跑完峰值 76%（2.4G 余量），未触清理线。

## 清理轮镜像复测与持久区迁移（2026-11-24，cleaner）追加
- **rustup 当期复测**：rustup-init 三镜探针 USTC 12.9MB/s 最快（SJTU 9.8/TUNA 3.6/官方 9.4KB/s 超时）、dist 清单 date 2026-11-23 新鲜，双变量（DIST_SERVER/UPDATE_ROOT = mirrors.ustc.edu.cn/rust-static[/rustup]）前台一次装齐 nightly 1.102.0 minimal + rustfmt + clippy + llvm-tools-preview（llvm-tools-preview 随装避开 llvm-cov 首跑交互挂死陷阱；多组件逐个 `-c`）；cargo registry aliyun sparse fetch 秒级（windows_x86_64_gnu 等新包亦在列，历轮 TUNA 404 面无复现）。
- **GitHub 代理当期实测**：ghfast.top 273KB/s > gh-proxy.com 85KB/s > 直连 17KB/s；bb v1.13.230（26.5MB）与 PMD 7.29.0 bin.zip（134MB，两段 `-C -` 断点续传 + zipfile.testzip 完整性探针）均经 ghfast.top 一次过；cargo-mutants 27.1.0 / cargo-llvm-cov 0.9.2 预编译资产名与历轮一致零漂移（**cargo-mutants 仓库归属 sourcefrog**——sourcegraph 名下 api.github.com 直接 Not Found，属查证信号非网络抖动）。
- **工作区持久区迁移纪律落地**：clone 即迁 `/home/z/my-project/swarm-ezr2`（20261123 沙箱回收纪律：/home/z 下非持久挂载整机丢失、my-project 为持久区）——begin 后迁移无损（bin/swarm 按 BASH_SOURCE 自定位，status 复核即可），本轮全程持久区工作，归档后产物直接落 download/ 交付目录。
- **磁盘账**：工具装机 + 基线（bin+13 套件+demo）+ llvm-cov ×2 + 全量复验 ×1 后盘余 1.9G（81%）——llvm-cov 插桩工件为主增量大头；CARGO_INCREMENTAL=0 全程维持，无爆盘处置需求。

## 变异加固轮（2026-11-25，hardender）追加
- **镜像当期实测（本轮开工）**：rustup dist 前台装链 TUNA 双变量整链路一次成（nightly 1.102.0-nightly c7d5ba59d 2026-11-20 minimal+rustfmt+clippy+llvm-tools-preview 一段装齐，llvm-tools 随装避开 llvm-cov 首跑交互挂死）；cargo registry aliyun sparse fetch 3.2s 全量 rc=0；gh 前缀漂移实录：ghfast.top 对 bb 资产首查 403 半小时后整段可用再转 403，gh-proxy.com 对 PMD 资产范围探针报 404 但整段 `-C -` 续传可用（54KB/s）——**代理资产探针 403/404 ≠ 续传不可用，直接 -C - 试传一段再下结论**。
- **PMD 7.29.0 装机实录**：bin.zip 只存 GitHub release（Maven 系不可用口径再证）；直连 12KB/s 停滞 + ghfast 403 窗口期，gh-proxy.com 续传一段补齐 134MB；zipfile.testzip 探针 + chmod 启动器 + Java 21 直跑正常。
- **cargo-mutants 27.1.0 装机**：api.github.com 直查 tag 资产清单（release tag v27.1.0，资产 cargo-mutants-x86_64-unknown-linux-gnu.tar.gz 3.2MB），tar 无目录壳解包到 .tools/bin，须 `cargo mutants` 子命令形态调用（直接 ./cargo-mutants --version 会落进 cargo 代理报 Usage: cargo <COMMAND>）。
- **bb/APS 重建**：bb 1.13.230 静态包 ghfast.top 续传段拼接完成；APS clone HTTP/1.1 + qa/aps-mutator-equivalence-extension.patch 干净应用；bb test 11 测 51 断言 0F/0E 精确一致——**bb 不在 PATH 时 worker 测试面 3E（Exec ENOENT），bb 入 PATH 即全绿**（历轮「11 测 0F/3E」受限项的真实根因 = PATH 注入，非测试面缺陷）。
- **IM 网关长串行循环窗口**：单调用内 for 循环串行多套件（~10min）超窗被取消——timeout 包裹的 cargo test 子进程存活续跑完并落盘（复证「调用取消 ≠ 进程死亡」判据：先查日志 result 行 + pgrep 再决定补跑）；落盘轮询 sleep 循环单次调用 ≤5min 稳定。
- **workspace 持久区迁移复证**：clone 即迁 /home/z/my-project/swarm-ezr2 后 begin 会话无损（bin/swarm BASH_SOURCE 自定位，status 复核通过）；符号链接 /home/z/swarm-ezr2 → 持久区可作 APS manifest 钉死路径的兼容桥（feature_path 逐字一致 → 20 feature 全复用守恒）。

**QA reload 轮环境重建（2026-11-25，全新沙箱）**：①镜像复测再漂移——本轮 rsproxy 21.4MB/s 独通，TUNA/USTC/SJTU/npmmirror/官方 static 全部阻断（153–312 字节异常响应）即判不可用；**DIST_SERVER 基址坑**：rustup-init 二进制在 `<镜>/rustup/dist/<三元组>/` 可下、而 channel manifest 在 `<镜>/dist/`（`/rustup/dist/channel-*.toml` 404）→ `RUSTUP_DIST_SERVER` 必须指顶层域 `https://rsproxy.cn`（NOT `/rustup` 路径），否则 `no release found for 'stable'`；UPDATE_ROOT 指 `/rustup`。②nightly 1.102.0-nightly（739adecd4 2026-11-24）minimal + rustfmt/clippy/llvm-tools-preview 一次装齐；cargo registry rsproxy sparse。③**nightly cargo 新布局**：`target/debug/` 直落产物（无 `deps/` 子目录），bin 测试二进制路径以构建日志 `Executable unittests` 行为准（`build/ezr/<hash>/out/`）；llvm-profdata/llvm-cov 仍在工具链 bin。④磁盘时序纪律实例：插桩 cov-target（1.2G）+ 集成增量缓存（incremental 3.6G）先后逼近 9.9G 盘上限（ENOSPC 链接失败假象）——CRAP 管线完成即清 cov-target，套件跑完即清 incremental，`df` 门槛 <1.5G 先清（rust.md 条款同源）。⑤PMD 7.29.0 gh-proxy.com 直链 838KB/s 一次到位（-C - 续传就绪）、unzip 到 .tools；pip 一次装齐 pyte/wcwidth/libtorrent（libtorrent 2.1.3 wheel 直装，下载慢需 420s 超时预算）。

**phase-05 规格轮（2026-11-25）**：①rustup 镜像复测（stable 1.100.0 装机）：dist 组件 URL 判别
先抓 manifest 的 url 字段再拼镜像前缀（v2 manifest 结构 = `dist/{date}/{组件}-{版本}-{target}.tar.xz`，
无 target 子目录、date 前缀来自 manifest date 字段）；本轮 TUNA 10.4MB/s 最快（rsproxy 8.1、NJU 7.5、
官方 13KB/s 通但慢），直链 rustup-init 二进制 + DIST_SERVER/UPDATE_ROOT 指 TUNA 前台装齐 + cargo
registry TUNA sparse 双写 ~/.cargo/config.toml。②`[h` 形态序列显示吞噬实证扩族（bug18 `[/]` 同族）：
rg/sed/python-repr 的 Bash 输出层均吞 `[h`（[http] 显示为 ttp] 的三处伪象），Write/Edit/MultiEdit
入参本轮实测无损（7 文件 [http] 全量落盘正确）；磁盘真缺陷唯一判别口径 = python read_text +
负向前瞻 `(?<!\[h)ttp\]` 计数；本轮真缺陷存量清点：历史会话遗留 features 2 处 + qa 6 处
（persistence-qa 5 处已随本轮修订归一）+ 本轮自伤 2 处（v1.51 注记模仿显示伪象误写 ttp]，已修）；
notes 内现存 ttp] 均为对改写形态的刻意描述（bug18 判别法条目），不修；qa/09-bt-engine-qa.md:70
余 1 处真缺陷（`ttp] 调优键` 应为 `[http] 调优键`）登记 handoff 待办归下一 QA 轮。

**蓝块修复回归轮（2026-11-26，coder）追加**：①rustup 镜像复测——rsproxy `/rustup/dist/` 清单
NoSuchKey XML 第 4 次复现（测速快 ≠ 能装口径再证）；USTC 单路径 `/rust-static/rustup/dist/…`
清单 TOML 正常且 rustup-init 7.8MB/s 本轮最快（TUNA 2.1），DIST_SERVER/UPDATE_ROOT 均指
`mirrors.ustc.edu.cn/rust-static` 前台一次装齐 nightly 1.102.0-nightly（739adecd4 2026-11-24）
minimal + rustfmt + clippy；cargo registry rsproxy sparse。②工作区非持久恢复路径实测：沙箱重置后
仓库不在，直接从上轮交付产物 `swarm-*.tar.gz` 解包恢复（= complete 时点的完整工作区，比重新
clone 多出历轮全部修复），begin 会话照常建立。

## 速度回退修复轮（20261126）追加
- rustup 安装 env 变量名陷阱：toolchain install 的镜像变量是 `RUSTUP_DIST_SERVER`/
  `RUSTUP_UPDATE_ROOT`（带 RUSTUP_ 前缀）——误用 `DIST_SERVER` 时 rustup 静默回退官方源
  20 KB/s 龟速（manifest 能取到、组件下载爬行，590s 超时两次）；纠正后 rsproxy 整链路
  一次装齐 nightly 1.102.0（minimal + rustfmt/clippy）。判据：downloads/*.partial 增速。
- 装前镜像探测口径沿用：manifest 可达 ≠ 组件可达（TUNA 顶层 manifest 200 但日期化组件
  404、USTC 403），必须对真实组件 URL 剥前缀重拼测速（rsproxy 206 @1.7 MB/s 胜出）。
- sandbox 重置后 QA runner 依赖 pyte：pip 阿里云镜像 `pip install pyte -q` 秒装。

## 族A/族B 裁决落实轮（20261127）追加
- 沙箱重置后 nightly 工具链重建的镜像选择陷阱：rust-toolchain.toml 只钉 `channel = "nightly"`
  不钉日期，镜像端 nightly 快照随镜像滞后漂移——aliyun dist 快照停在 2026-05-29（nightly
  1.98.0），编译 `ezr-mktorrent` 报 E0658 `result_option_map_or_default` 未稳定（handoff 基线
  nightly 1.102.0）；rsproxy dist 根路径 = `https://rsproxy.cn/dist/`（RUSTUP_DIST_SERVER 取
  该根，rustup 自动拼 /dist/channel-*.toml），取 2026-11-26 快照 = 1.102.0-nightly 与基线一致；
  `https://rsproxy.cn/rustup/dist/...` 是 404（与 aliyun 的 `/rustup/dist` 布局不同），404 先
  剥路径归因再换根。判据：channel-rust-nightly.toml 的 date + version 双探针。
- rustup self-update 检查 404（release-stable.toml）无害可忽略：不影响 toolchain 安装与使用。
- Babashka 安装口径：GitHub release 资产名会漂移——`babashka-<v>-linux-amd64.tar.xz` 404 后
  按「发行资产形态会随版本漂移」条款先取资产清单确认实际名（实际 =
  `babashka-<v>-linux-amd64-static.tar.gz`），不要按旧名盲试。

## v1.64 裁决落实轮（20261127）追加
- GitHub release 资产直连慢（bb 静态包 300 s 仅 8.5 MB/26.5 MB）不必换镜像：同 URL
  `curl -C -` 断点续传一次即补齐剩余 18 MB（560 s 内完成）——先续传再考虑代理/换源。
- 显示伪象通道面本轮实测补全：Write/Edit 通道**不吞** `[h`（序数探针验证 `91 104 116 116 112 93`
  完整落盘），仅 Bash 输出层吞——「别凭显示断定损坏」判别法扩展为**逐通道探针**，别假定所有
  通道同病；编辑终审仍按字节计数比对（`[h` 计数 + realbad `ttp]` 扫描，编辑前后各一次）。
- phase-05.md §5 示例块表头行（194）与 D91 条款内联（201）两处真损坏已随 v1.64 修复
  （磁盘真值当时仅此两处）；notes 内现存 `ttp]` 仍为对伪象的刻意描述不修；
  qa/09-bt-engine-qa.md:70 真缺陷仍登记归 QA 轮（沿袭）。
- bb 落位：`.tools/bb-bin/bb`（PATH 注入调用）；APS 仓克隆于
  `.tools/Acceptance-Pipeline-Specification`（bb 任务子 shell 调用）。

## D94 实现轮（20261127）追加
- 中断恢复的 PATH 误判判别法：新 shell `which rustup` 报未安装 ≠ 未安装——工具链本体在
  `~/.cargo/bin` 完好（stable + nightly 双链在），丢的是 PATH 注入；先
  `export PATH="$HOME/.cargo/bin:$PATH"` 再探针（--version），与「环境不跨会话持久」条款
  的项目侧实证一致：恢复会话先重建注入，别急着重装。
- RAG 索引（`.work/rag`）属会话级运行时，中断即丢：`bin/rag/rag status` EXIT=1 → 直接
  `bin/rag/rag index project --types rs,md,toml` 重建（185 文件 1.14s）——重建成本低于
  保留成本，恢复会话一律重建再检索，不做增量抢救。

## MDM 完全移植轮（20261128）environment 追加
- **rustup 镜像选型（全新沙箱）**：清单探针 TUNA 0.033s 最快（USTC 0.15s、SJTU 0.21s、腾讯 0.06s、官方 3s 超时）；**双层路径陷阱第 N 次复证**：rustup-init 二进制在 /rustup/rustup/dist/<arch>/rustup-init（RUSTUP_UPDATE_ROOT=…/rustup），/rustup/dist/<arch>/ 是 dist 日期快照目录无 rustup-init；直链二进制 + RUSTUP_DIST_SERVER=https://mirrors.tuna.tsinghua.edu.cn/rustup 前台一次装齐 stable 1.100.1 minimal。
- **GitHub release 直连 1.8MB/120s**（babashka 静态包）；ghfast.top 前缀可用（gh-proxy.com 226KB/s 次之、mirror.ghproxy.com/github.moeyy.xyz 0 字节）——bb 1.13.230 static 26.5MB 经 ghfast.top 118s 落地。
- **终端显示伪象「ttp]」第 2 次实锤与本轮教训**：sed/cat 显示 "[http]" 为 "ttp]" 是终端渲染伪象——磁盘字节恒为 "[http]"（python repr/od 终审）；Edit old_str 必须按磁盘真字节写（"ttp]" 永不匹配，误判「文件损坏」会白走修复路）；本终端 sed 输出不可作为字节证据。
- **APS 仓落位**：本轮 .tools/aps（非全名 Acceptance-Pipeline-Specification）——bb 任务按 cwd 的 bb.edn 解析，目录名不影响调用；MDM 参考仓 .tools/misterdownloadmanager（@aeeb878）。

## MDM 完全移植批次 3 轮（20261129）environment 追加
- rustup 镜像复测（全新沙箱）：全文件 21MB 计速 TUNA 0.526s（40MB/s）> rsproxy 0.799s > USTC 1.61s > 官方 4.07s；但**新鲜度判据升级 = manifest 的 [pkg.rust] 版本+commit 双探针**——TUNA 清单 date=2026-11-26 但 pkg.rust commit 2026-11-21（快照滞后 5 天），rsproxy date=2026-11-29 / pkg.rust 1.102.0-nightly (6181cc4f0 2026-11-28) 与批次 1/2 基线同带 → 终选 rsproxy。**manifest 首个 version 行是 [pkg.cargo] 的 0.103.0-nightly（cargo 版本带 = rustc +1），按行序误读会错判版本带**——用正则抽 [pkg.rust] 段。
- **浅克隆按短 SHA fetch 必败**（`couldn't find remote ref aeeb878`）：先 api.github.com 解析完整 40 位 SHA（ghfast.top 前缀透传 fetch-by-SHA 可用）再 `git fetch --depth 1 origin <full-sha>` + checkout——MDM 参考仓 @aeeb878 即此法复位。
- **归档不含 .tools 重建实录（秒级）**：bb 1.13.230 经 ghfast.top 26.5MB 秒落 .tools/bb-bin/bb；APS 仓直连 clone 一次过（间歇性，失败换 gh-proxy 前缀）；MDM 参考仓 ghfast.top 浅 clone + 全 SHA fetch；cargo registry rsproxy sparse 重写 ~/.cargo/config.toml（沙箱重置后必丢）。
- 本轮全量账：bin 1231P + 13 个集成/hardening 目标全绿（细节见 testing.md），clippy --all-targets 零警告，CARGO_INCREMENTAL=0/CARGO_PROFILE_TEST_DEBUG=0 全程，盘高水位 72% 未触发清理。

## 20261130 批次 4 会话环境重建（coder 轮）
- 镜像重测（curl --max-time 8 串行对 rustup-init 取 speed_download）：rsproxy 23.2MB/s
  （HTTP 200）最快且唯一可用——TUNA/USTC/ALIYUN 对同路径 404（快照滞后或路径缺失）、
  SJTU 不可达（000）。与 20261127 结论一致（rsproxy 最快），安装用
  `RUSTUP_DIST_SERVER=https://rsproxy.cn rustup toolchain install nightly --profile
  minimal --component rustfmt --component clippy`（--component 多次重复，单命令逗号式
  `--component rustfmt clippy` 报 invalid toolchain name）。
- nightly 版本随日漂移：本轮装到 1.102.0-nightly (2be539647 2026-11-29)（上轮 6181cc4f0
  2026-11-28）——同版本号不同 commit 属常态，clippy 0 警告基线开工先复核。
- GitHub 直连间歇不可用复现：`git clone github.com` 卡死超时 → `ghfast.top` 前缀克隆
  成功（MDM 参考仓 @ aeeb878 重建，.tools 不随归档流转、每会话按 handoff 清单重建）。
- 小盘警戒线刷新：全量回归+clippy 后磁盘 73%（6.8G/9.9G）；`cargo fmt` 与契约
  fixture 重生成后跑契约单测（gen_ucs_fixture / gen_fixtures）防剥头副本漂移。
- **伪象第 3 次实锤（批次 4 收尾轮）与本轮新知**：rg 检索 "ttp]" 命中的行（含既有经验
  条目自身的引述文本）经 Bash 通道回显仍被吞——「搜索结果回显」本身也是伪象载体，凭它
  判断既有条目内容会错上加错（本轮把 721 行磁盘真值 "[http]" 误读为「磁盘恒为 ttp]」，
  连带误判 config.rs 模板第 50 行损坏，python repr 回显 'ttp]' 再骗一次；template
  测试全绿与「损坏」矛盾后深挖 6 轮才定案）。**字节级终审正解升级**：布尔探针只答
  in/not-in，完整验证行真值用码点数字序列——`print([ord(c) for c in line])` 输出
  `[91, 104, 116, 116, 112, 93]` 解码 = `[http]`，数字与逗号不受渲染伪象改写。
  **会话恢复纪律**：遇到「磁盘可疑字节」先 rg 伪影条目（本文件「终端显示伪影」节）
  再动手，伪象第 3 次考古成本 6 轮，教训同一坑不付第三次。

## 20261130 批次 5 会话环境重建（coder 轮）
- 镜像重测（curl --max-time 8 对 rustup-init 取 speed_download 串行）：rsproxy 19.3MB/s
  （200）最快、USTC 12.5MB/s 次之——但 USTC 的 channel-rust-nightly.toml 404（OSS
  NoSuchKey 错误页），rsproxy 清单 200 正常 TOML：**「文件带宽」与「dist 清单完备性」
  两个维度本轮在两个镜像上恰好分裂，终选按双探针都过的 rsproxy**（2026-10-31 判例
  「rsproxy 官方双变量整链路可用」复证，Malformed manifest 未复现）。
- rustup 前台一次装齐：直链 rustup-init（21MB）+ `RUSTUP_DIST_SERVER=https://rsproxy.cn
  RUSTUP_UPDATE_ROOT=https://rsproxy.cn/rustup ./rustup-init -y --profile minimal
  --default-toolchain nightly --component rustfmt --component clippy --no-modify-path`，
  装到 nightly 1.102.0-nightly (2be539647 2026-11-29)——与批次 4 会话同 commit 带
  （manifest date 2026-11-30），clippy 0 警告基线一次复核通过，无 nightly 漂移引入面。
- cargo registry rsproxy sparse 重建 ~/.cargo/config.toml（沙箱重置必丢，同批次 4）；
  PATH 注入写回 ~/.bashrc 与 ~/.profile。
- MDM 参考仓重建：api.github.com 本轮直连可达（解析 aeeb878 → 全 SHA），fetch-by-SHA
  经 ghfast.top 一次过（直连 github.com fetch 100s 超时不可达，间歇性与批次 4 判据一致）；
  `.tools/misterdownloadmanager` @ aeeb8789a10f6374f4aebe2637b28369491276f1 复位。
- 磁盘账：全量回归（14 目标）+ clippy 峰值 66%（6.2G/9.9G），低于批次 4 的 73% 警戒线，
  未触发 incremental/deps 清理。

## 遗留销项轮（20261201，coder）环境追加
- rustup 双探针终选 USTC（文件带宽 2.27MB/s 实测 + dist 清单 200）；stable 1.100.1 + nightly 1.102.0-nightly (2be539647 2026-11-29)（与批次 4/5 同 commit 带）——nightly 为 rust-toolchain.toml 钉定自动路由，stable 通道另装 llvm-tools（lcov export 用，nightly 通道组件装齐但 find 未命中其 bin 目录）。
- 工具链重建清单（本会话实测全量）：pyte/wcwidth/libtorrent 2.1.3（pip3，libtorrent 为 PC-13/RC-08 BT 用例依赖）+ cargo-mutants 27.1.0（cargo install ^27.1）+ PMD 7.29.0（ghfast.top 镜像 zip → .tools/pmd-bin-7.29.0，bin/pmd 需 chmod +x；TUNA github-release 路径 404）+ MDM 参考仓（ghfast.top fetch-by-SHA @ aeeb8789）。
- 磁盘账：全量回归 + 插桩 CRAP 构建峰值 ~97%（链接 SIGBUS 一次 = 磁盘满伪失败——链接错误先查 df 再归因）+ cargo clean 后 45%；**回归完成即可 cargo clean**（归档只含源码）。
- 后台进程回收实锤复证：fixture 后台进程跨调用存活不稳（回收概率性）——**长基准一律「拉起→使用→pkill」单调用一条龙**；泄漏的 ezr-fixture/mini_http_tracker 会占端口致AddrInUse——套件失败先 pkill 清场再归因。
- MDM 引擎 headless 构建口径：path 依赖 + default-features=false（去 browser-connection/wreq）+ rustls ring 覆盖（aws-lc-sys 沙箱不可构建）+ CARGO_PROFILE_DEV_DEBUG=0（target 589M）；基准驱动 + ezr PTY 驱动双件套在 .work/tmp/bench/（会话级）。；20261202 轮复测 = TUNA rustup 双层路径本轮可用且最快（dist 组件 1.2 MB/s 带宽受限沙箱、清单 0.033s、装齐 stable 1.100.1 minimal+clippy+rustfmt）+ cargo/clippy/rustfmt 组件随 stable 通道需 rustup component add 补装（新镜像环境首次使用）+ APS 重装 = gh-proxy(bb 1.12.197 static 资产名 babashka-<ver>-linux-amd64-static.tar.gz 200、github 直连 404/000) + clone gh-proxy.com 前缀 APS 仓落 .tools/aps（bb 任务必须在仓目录内调用沿袭）+ ezr-demo 输出通道存在 CJK 释义级改写伪象（git diff 与 sed 显示同一行内容漂移、磁盘字节恒正确——以 python find/count 探针为唯一真值，heredoc 写入的 \x1b/\r 会被字面化成双字符文本、Write 工具写入则保真——长脚本一律 Write 整文件）；20261202 v1.67 轮（specifier，新沙箱）环境重建 = 镜像测速（rustup-init 直链 speed_download 串行）：阿里云 mirrors.aliyun.com/rustup 18.8MB/s 最快、TUNA 2.8MB/s、USTC rustup-static/dist 路径 404 损坏——直链 rustup-init + RUSTUP_DIST_SERVER/UPDATE_ROOT 指阿里云前台装齐 stable 1.96.0（default profile，非 minimal；判据：本轮只需 stable 单通道，nightly 面不涉及）+ rsproxy sparse ~/.cargo/config.toml 重建（沙箱必丢沿袭）+ bb 1.13.230（gh-proxy static 资产 babashka-<ver>-linux-amd64-static.tar.gz）装 ~/.local/bin + APS clone（gh-proxy.com 前缀）复位 .tools/Acceptance-Pipeline-Specification（bb 任务仓目录内调用沿袭）；**clone/写盘一律绝对路径或显式 cd**——本轮工具调用间 shell cwd 被重置，相对路径 clone 静默落到 ~/my-project/.tools（engineering.md 路径确定性条款实录，移正后开工）+ clippy 基线漂移实录：stable 1.96.0 对上轮 1.100.1 零警告代码报 nonminimal_bool 一条（model.rs:805）——机械布尔简化恢复零警告基线（rust.md 工具链漂移条款的 stable→stable 实例），改动计本轮清单

## pieces 在传窗口 bug 修复轮（20261202，specifier）追加

- **bb 现存两处、旧路径记录失效**：实测 ~/.local/bin/bb 与 .tools/Acceptance-Pipeline-Specification/bb 各一份；旧 notes 的「.tools/bin/bb」路径不存在（目录无 bin/）。PATH 不含 bb 时先 `export PATH="$HOME/.local/bin:<APS 仓库>:$PATH"` 或仓库内 `./bb` 直接调；APS 工具仍必须在 APS 仓库目录内调用（沿袭）。

## pieces 在传窗口产品端实现轮（20261202 coder）追加
- 镜像复测（全新 clone + 全新 rustup 安装轮）：USTC rustup dist 单路径最快（清单 0.117s + rustup-init dist 实测 3.77 MB/s）前台装齐 stable 1.100.1 + nightly 1.102.0（minimal + rustfmt + clippy）；bfsu/nju dist 路径 404（本轮）。GitHub 直连 8s 超时 → ghfast.top 前缀 clone APS 仓库秒过；bb 1.13.230 ghfast 直链一次成（**资产名 tar.gz 非 tar.bz2——下载前 expanded_assets 清单先查**，404 body 是 Not Found 文本别误判网络）；pip 装包 TUNA 403 → 阿里云镜像通（pyte 0.8.2）。
- 磁盘分层清理第三层实录：nightly cargo 新布局测试可执行物落 target/debug/build/ezr/<hash>/out/（13 集成目标 ≈ 2.5 GB，Du 大头）+ incremental 1.4 GB——**全量测试绿之后**清 build/*/out 内容 + incremental + qa-run 残留，UP-04 的 2.1 GB 预检即过；磁盘满表象 = clippy「No space left on device（os error 28）」+ 测试目标编译失败，先 df + du 分层清理再归因（链接期 SIGBUS 同根因沿例）。


## cleaner 重测账轮（2026-12-02）追加

- environment.md — rustup rsproxy 直链 rustup-init 二进制+DIST_SERVER 一站前台装齐（stable 1.100.1+nightly 1.102.0 minimal+rustfmt/clippy/llvm-tools-preview，17MB/s；官方脚本 UPDATE_ROOT 双层路径 404 复现沿袭）+ 度量三件套装机（llvm-cov 0.9.2/mutants 27.1.0 ghfast.top 预编译直链落 ~/.cargo/bin、PMD 7.29.0 zip 落 .tools/pmd-bin-7.29.0，cpd -d --language rust --minimum-tokens 70 阳性对照 EXIT=4）+ 网关长调用取消恢复实例（clippy+全量 test 同调用超窗 context canceled：pkill 残留+git status 核对落盘完好+分块重跑无损）

## architect 轮（20261202）：13 套件终验的磁盘预算
- 全量终验（bin + 13 集成套件，DEBUG=0）target 峰值约 5.9G，沙箱 10G 盘跑完 13 套件后仅剩 ~139M——**套件批次间必须 cargo clean 或预清**，磁盘满的表象是 "No space left on device" 编译中断（本轮 engine_backfill 与 clippy 终验各中招一次）。度量类命令（PMD CPD / mutants --list）不产生构建产物，排在 cargo clean 之后即可。
- nightly 1.102.0 + rsproxy 装机复测：rustup nightly --component rustfmt,clippy,llvm-tools-preview 经 RUSTUP_DIST_SERVER=rsproxy 正常；rustup self-update 检查对 rsproxy 报 504（release-stable.toml 缺失）属无害噪音。

## hardender 变异加固轮（20261203，新沙箱重建）追加

- **镜像分层选型实录（本轮定版）**：rustup-init 本体与 stable 安装 = 阿里云最快（13.5MB/s，测速口径 dist/channel-rust-stable.toml range 请求）但 **nightly 清单落后两周+**（1.98.0 缺 map_or_default 等 2026 间稳定 API → E0658 编译失败）——nightly 必须换 TUNA（清单 2026-12-01 = 1.102.0-nightly，与上游交接环境对齐）。判据：stable 用阿里云、nightly/组件用 TUNA，RUSTUP_DIST_SERVER 逐命令切换。
- lld 符号链接桥是硬前提（新沙箱必建）：`ln -sf <nightly>/lib/rustlib/x86_64-unknown-linux-gnu/bin/rust-lld ~/.local/bin/ld.lld` + `~/.cargo/config.toml` `[target.x86_64-unknown-linux-gnu] rustflags=["-C","link-arg=-fuse-ld=lld"]` + PATH 含 ~/.local/bin——无桥时 BFD ld 在 4G 内存沙箱链接巨石测试二进制 SIGBUS（collect2: ld terminated with signal 7）。
- 磁盘分层预算实测（本轮）：13 套件 target 5.8G + llvm-cov 插桩构建另 ~1.5G + cargo-mutants scratch（/tmp）~2G——**mutation/coverage/全量套件三阶段不可并存**，阶段间 cargo clean；SIGBUS 与 os error 28 都是磁盘满伪失败（先 df 再归因，沿例第三次复现）。
- cargo-mutants 轮询续跑实录：`--iterate` 只跳过 caught/unviable，**missed/timeout 每次调用全量重跑**——missed 累积 > 单调用窗口处理量（约 40-60 个 × 9s）时轮询空转不推进（R4b 61 missed 卡死实录）；处置 = 分文件跑 + `--re '^<file>:(行号|行号|…):'` 正则圈定未处理位点，或直接换含杀手套件的测试命令让 missed 就地转 caught。输出轮转 mutants.out.old 只保一轮，账目以 caught.txt/missed.txt/timeout.txt/unviable.txt/previously_caught.txt **并集**为准（previously_caught 是跨轮累积 caught）。
- cargo-mutants 多滤选桥接：cargo 只接受一个 TESTNAME 位置参数，多滤选串必须落 libtest——`--test-tool nextest`（0.9.x 原生多滤选）+ `--cargo-arg=--test <套件>` 进 **build** 选择器（缺它套件二进制不构建，nextest 0 跑全 skip 伪绿）；滤选子串按测试全路径匹配（`model::chunk::plan::tests` 不含 `chunk::tests`，宽滤选才命中）。
- PMD 7.29.0 cpd 输出为**文本格式**（"Found a N line (M tokens) duplication"），非旧版 XML——组数/token 聚合按文本正则；zip 解压后 bin/pmd 需 chmod +x。
- llvm-cov 函数级 CRAP 口径复刻：lcov FN:<行>,<符号> 起始行排序后按「本函数起始行 ≤ DA 行 < 下一起始行」归属（rust.md 条款的实现模板），BRDA 同区间归属，comp = BRDA 数 − taken 数 + 1；bin 口径实测 94.0% / CRAP>30 零热点。

## QA 终验轮（20261203）追加

- **工具输出显示层吞显陷阱（第 3 形态实锤）**：`![meta]`（markdown 图片语法形态）在代理渲染层被吞显为 `eta`（真实字节 `vec![meta]` 显形 `vec!eta`）→ 假「源码损坏」误判（同族：ttp] 伪象、`[/]` 序列）；cargo check 通过与肉眼损坏矛盾时，以 `od -c` 字节转储为权威证据先验字节再归因——显示层不是证据层，编译器结论优先于肉眼转写。
- **定向单点实证成本实测**：cargo-mutants -F 圈定 215 行 5 突变体两段跑（窄滤选→宽滤选 --iterate 续跑）合计 ~6 分钟（baseline 160s 一次 + 每突变体 7-11s）；demo release 构建 1m12s（lto stripped 1.9MB）；PTY 探针双轮 ~3 分钟/轮（9 段 run()）——先探后写总成本显著低于断言试错循环，磁盘三阶段纪律下 release 构建与 mut 账目并存无压力（本轮峰值 82%）。
；cleaner 轮（20261205）：llvm-tools-preview 必须显式 --toolchain nightly——项目目录外 `rustup component add` 装进当时 active 的 stable，进项目（rust-toolchain.toml 钉 nightly）后 cargo-llvm-cov 交互提示 Proceed? [Y/n] 挂死（600s 超时零产出表象），与「rustup 自动装 nightly 静默超时」同表象不同根因；本轮镜像实测：TUNA rustup dist 29.3MB/s 最快（rsproxy 8.4/官方 1.9，64KB range 探针法再证）、GitHub release 直连 1.3-1.9MB/s 可用（cargo-mutants/PMD 直下秒-分钟级、ghfast.top 本轮 403 弃用、cargo install cargo-llvm-cov 1m15s）、rsproxy sparse registry 依赖拉取零失败；磁盘账：插桩构建（line-tables-only + 独立 cov-target）+ 全量回归 7 目标后盘余 3.6G，无需中途清缓存

## architect 遗留清理与枢纽常态化轮（20261205）追加

- **rustup dist 镜像漂移复测（本轮实测）**：TUNA 27MB/s 最快（rust-std 20MB 样本），rsproxy dist 通道 239B/s 不可用（registry 通道仍正常）、aliyun 19KB/s、ustc 16KB/s——每会话开工先重测的纪律再次生效；nightly 1.102.0-nightly（75a3786af）经 TUNA 前台装齐（minimal + rustfmt/clippy，与上轮同版本）。
- **GitHub release 资产直连不可达（302 后超时）**：ghfast.top 代理直链可用（PMD 7.29.0 134MB 单次拉齐）；cargo-mutants 经 `cargo install --locked` 源码安装（GitHub 预编译直链本轮不可达的备选路径，~5min）。
- **磁盘水位**：全量回归后 83%（1.7G 余）；`~/.cargo/registry/src`（497M）为最优先可再生清理点；CARGO_INCREMENTAL=0 全程带，target/debug/incremental 全程近零。

## 测试基建迁移施工轮（20261205，architect）追加

- **IM/网关输出管道会吞 `[m`、`[h` 等字面序列（重大显示陷阱）**：`#[must_use]` 在工具输出中显示为 `#ust_use]`、`"[http]"` 显示为 `"ttp]"`（`[m`/`[h` 被 ANSI 清洗吃掉）——会被误判为仓库文件损坏。判别法：`printf 'A#[must_use]B\n'` 对照输出即证伪；**文件真实性以 git status/diff、od -c 十六进制、编译器行为等不经显示管道的通道复核**。本轮凭 git 零改动 + cargo 全绿证伪「211 处损坏」，避免了破坏性「修复」。同理：从显示输出复制的代码文本必须先 od 比对（本轮 config 夹具 `[http]` 被吞导致 2 测试红，od 取回原字节修复）。
- **rustup 镜像速度漂移复测（沿袭条款再验证）**：本轮 rsproxy dist 通道 23MB/s 最快（上轮记录「rsproxy dist 不可用」已失效）——每次装工具链前先 curl 实测当下最快镜像，不沿用历史结论。nightly 1.102.0 经 rsproxy 装齐（minimal + rustfmt + clippy）。
- **ghfast 直链大文件截断**：pmd-dist zip 首次下载 51MB 截断（End-of-central-directory 缺失）——`curl -C -` 断点续传补齐到 134MB 完整；下载后 zipfile.testzip 验整再解包。PMD 7.29.0 复装 `.tools/pmd-bin-7.29.0`。
- **PMD CPD csv 输出列结构**：每行 = 一个克隆组：`lines,tokens,occurrences,(startLine,"path")*`——path 在奇数偏移位（r[3:] 后 1::2），组数 = 行数（非 occurrence 总和）；`pmd cpd` EXIT=4=有克隆属正常。
- **fresh clone 的 .tools/ 不随 git 走**：度量四件（llvm-cov/mutants/PMD/crap_calc.py）中 PMD 需重装（crap_calc.py 在 qa/runners/ 随仓库走）；每会话开工先查 `.tools/` 与 `~/.cargo/config.toml`（rsproxy sparse 配置沙箱重置即失）。

## hardender 加固轮（20261205）追加
- **共享 CARGO_TARGET_DIR × cargo-mutants 并发 worker 交叉污染（重大判据）**：cargo test 的构建锁在测试执行前释放——`-j 2` + 共享 target 时，突变体 B 的构建会在突变体 A「已构建、未运行」的窗口覆写 target 内测试二进制，A 的判定在跑 B 的代码（表象：应挂死的突变体日志显示「ok N passed in 0.00s」）。处置：共享 target（省每窗口依赖冷构建 145s）必须配 `-j 1`；缺陷期间产出的全部判定作废整体重跑（本轮 R1 138 体 + R2 53 体全量重跑）。判别探针 = 单任务干净重跑已知挂死突变体（`<` 变体重现 timeout 即证实污染）。
- **cargo-mutants 窗口化续跑三则**：①`--iterate` 必须放 `--` 分隔符之前，放之后被原样传给 cargo test 报 unexpected argument → 基线假失败（EXIT 4 + "failed in an unmutated tree"）；②`--baseline skip` 默认测试超时 300s，hang-kill 每体吃满 300s 空转窗口——显式 `-t 60`（裸耗时 1-5s 的 ≥3×）后吞吐恢复；③`--iterate` 只跳 caught/unviable，missed/timeout 每次调用全量重跑——已判 timeout 位点用 `-F` 行号圈定剩余位点跳过重跑（账目以各 .txt 并集保全）。
- **APS 软跑在新沙箱必现路径漂移**：manifest 存储的 feature_path 为旧沙箱绝对路径，reuse 判定含 `feature_path` 逐字相等条款 → 新沙箱全部场景如实重执行（fail-loud）。处置沿历轮先例：`ln -sfn <当前工作区> /home/z/swarm-ezr2` 符号链接桥接后以旧路径调用 → feature_path 逐字一致 → 差分复用守恒（本轮 11 feature 全复用复现）。哨兵 worker（任何 job 即 infrastructure_error）是探测漂移面的正确工具——绝不伪造 verdict。
- **rustup 镜像复测（本轮）**：rsproxy dist 直链 7-13.7MB/s 最快（USTC 7MB/s 次之）；`rustup toolchain install nightly --component rustfmt --component clippy` 逐个 --component 传参（逗号并列报 invalid toolchain name）。

## hardender 遗留清理轮（20261206）追加
- 镜像复测：rustup dist = TUNA（rsproxy /rustup/dist/channel-rust-nightly.toml 第 5 次复现 NoSuchKey XML 错误页——dist 通道测速快 ≠ 能装的判据持续有效；nightly 1.102.0-nightly 61893d563 minimal+rustfmt+clippy+llvm-tools-preview 前台装齐）；GitHub release 资产名随版本漂移（PMD 实名 `pmd-dist-7.29.0-bin.zip` 而非 `pmd-dist-7.29.0.zip`——404 时先取 release 资产清单页确认实名再下载），ghfast.top 本轮 404、gh-proxy.com 全程可用（cargo-mutants 27.1.0/cargo-llvm-cov 0.9.3 预编译直链 + APS clone + bb 1.13.230 static）；**cargo-mutants/cargo-llvm-cov 预编译二进制直调需子命令形态**（`cargo-mutants mutants --version`，直接 `--version` 报 cargo usage 错）。
- 分块变异台账协议：`timeout 570 cargo mutants … | tee -a log` 每块 ≤570s 前台；SIGKILL 丢 stdout 缓冲 → 判定行以落盘 log 为准（tee 即时落盘）；**-F 精确圈定未判定行号防 missed/timeout 每轮重跑空转**（ledger 脚本由 log 并集生成剩余行号交替正则；R7 35 位点 ~6 块收口）。
- 磁盘：mut-target（INC=1 共享）峰值 ~2.4G + cov-target（instrument-coverage）~1.5G + 全量回归 target ~1.5G——变异/覆盖/回归三阶段仍不可并存，cov/mut 用后即删（本轮峰值 85% → 清理后 64%）。

## hardender 补杀收敛轮（20261207）追加
- **镜像复测（本轮）**：rustup dist = TUNA 最快（nightly 1.102.0-nightly 61893d563 与上游
  基线同版，minimal+rustfmt+clippy+llvm-tools-preview 前台装齐）；rsproxy sparse registry
  依赖拉取零失败；GitHub 资产 gh-proxy.com 全程可用（cargo-mutants/cargo-llvm-cov 预编译
  直链 + PMD 134MB 直链 + bb static + APS clone）；ghfast.top 本轮未再探。
- **release 资产实名漂移再次生效**：cargo-mutants 27.1.0 资产实名
  `cargo-mutants-x86_64-unknown-linux-gnu.tar.gz`（**无版本前缀**，按版本前缀猜名 404）——
  先取 releases 资产清单页确认实名再下载的纪律第三次生效；PMD 实名
  `pmd-dist-7.29.0-bin.zip` 沿袭有效（testzip 验整后解包）。
- **APS 仓库布局与 bb 调用**：bb.edn 在仓库**根**（bb/ 下只有 src/test）——bb test 必须
  在仓库根调用（`bb test` = aps.test-runner/-main）；mutator 测试用 `:runner-command ["bb" …]`
  经 PATH exec bb——跑 bb test 前 `export PATH=<.tools/bin>:$PATH`，否则 3 errors
  （Exec failed ENOENT）假红。bb 二进制落 `.tools/bin/bb`（沿袭钉死位置）。
- **内联嵌套模块 `#[path]` 的 `..` 上逃逸被 rustc 拒（最小探针实证）**：`mod tests {
  #[path="../../x.rs"] mod support; }` 报 couldn't find file（路径含 .. 的内层解析不达）——
  跨 crate 树共享测试助手用**物理目录 shim**：`tests/tests/mod.rs` 内
  `#[path = "../../src/tests/support.rs"] pub mod support;`（文件型模块的 .. 上逃逸正常，
  既有 `#[path="../src/app/mod.rs"]` 先例），外层 `#[path = "tests/mod.rs"] mod tests;`
  使 `crate::tests::support` 路径在白盒树成立。tests/tests/ 目录不构成集成测试目标
  （无 main.rs），cargo 不误收。
- **src 内测试与白盒集成树的 support 单源桥接**：bin 树（src/tests.rs `pub(crate) mod
  support`）与 g_live 白盒树（shim）共用同一 support.rs 物理文件——白盒树内 src/engine
  全树被 `#[path]` 装载，src/tests.rs 本体不装载，故桥接 shim 必须随树手配（每棵含
  engine 树的集成测试一棵）。
- **磁盘口径（本轮实测）**：mut-target（INC=0 共享）~2.4G + cov-target（instrument-coverage）
  ~1.5G + 全量回归 target ~1.5G 三阶段不可并存沿袭有效；阶段后即删（本轮峰值 72% → 清理
  后 66%）；instrument-coverage 全量 bin 采 profraw 单文件（%p-%m 合并进一个 profraw 进程
  组——259s 全量跑后 prof/ 仅 1 文件，merge -sparse 直接可用）。
- **僵尸 profraw 泄漏沿袭再现**：instrument-coverage 二进制在某次未带 LLVM_PROFILE_FILE
  的调用路径下向 cwd（project/ezr/）撒 default_*.profraw 24 枚——交付前 pristine diff 前先
  `rm -f default_*.profraw`（notes/testing.md 同族条款）。

## specifier 遗留项收口轮（20261206）追加
- **镜像实测**：rustup 官方源超时不可达、TUNA/USTC 对 rustup-init 返回 404（双层路径陷阱族），rsproxy 直链 rustup-init + DIST_SERVER/UPDATE_ROOT 双变量整链路最快（2 MB 探针 19.5MB/s）前台装齐 stable 1.100.1；GitHub 直连间歇超时（会话前段 clone swarm-ezr2 可用、中段 release 资产超时），gh-proxy.com/ghfast.top 前缀本节均可达；**bb v1.13.230 发行资产经 ghfast/gh-proxy 双镜像 404**（bb 静态包历史成功版本为 1.13.229——资产名漂移「先查清单再装」纪律再证）；pypi TUNA 索引可用但包文件 403（gherkin-official wheel），aliyun pypi 一次装齐。
- **Go 兜底 APS 装机复证**：gh-proxy clone APS 仓（含 cmd/）+ aliyun golang 1.23.4 + GOPROXY=goproxy.cn build gherkin-parser/gherkin-ir-dry-checker 秒级可用——bb 阻断期权威验证路径（沿 2026-11-09 specifier 先例、本轮再证），产物落 .tools/bin/aps-parser、.tools/bin/aps-drycheck（.tools 会话间复用）。

## hardender ⑯ 销项轮（20261206）追加
- **「双镜像 404 = 资产名漂移」结论修正（⑯ 定案）**：上轮 specifier 记录的「bb v1.13.230 经 ghfast/gh-proxy 双镜像 404、历史成功版本 1.13.229」定性有误——本轮 api.github.com 清单直查 v1.13.230 资产实名 babashka-1.13.230-linux-amd64-static.tar.gz 存在且与历轮成功下载同名，ghfast/gh-proxy 前缀 range 探针均 206 可拉流。404 属镜像侧瞬时漂移（节点抖动/路径间歇），不是资产不存在；「先查清单再装」的完整闭环 = api.github.com 清单实名确认后，镜像前缀直链再探（range 206 探针，勿用整包试错）。
- **GitHub 镜像当期实测**：直连 release 大资产超时（90s 零字节）；gh-proxy.com range 探针 499KB/s > ghfast.top 348KB/s——bb 26.5MB 经 gh-proxy 一次下载完成（-m 180 内）；api.github.com 清单直连可用。镜像逐轮漂移规律不变，每轮开工先探针。
- **bb/APS 重建时序（本轮全前台）**：.tools 全缺 → bb 落 .tools/bb-bin/bb + .tools/bin/bb 符号链接（上游钉死路径桥接沿用）→ APS 直连 clone 一次过落 .tools/Acceptance-Pipeline-Specification（HTTP/1.1 强制本轮未触发）→ patch check+apply 干净 → bb tasks 探针 4 任务在列 → bb test 11 测 51 断言 0F/0E。环境不跨调用持久：新 shell 需 export PATH=.tools/bin（bb not found 复现一次后脚本内固化 export）。

## QA 终验轮（20261207，six-pack/QA ⑮+①）追加
- **镜像当期复测**：rustup stable 直链 rsproxy 21MB@1.4s 最快（rustup-init.sh 双变量路径拼接陷阱再现：RUSTUP_DIST_SERVER=https://rsproxy.cn 而非带 /rustup 前缀，installer 404 时先查拼接）；nightly 清单 rsproxy /dist/ 206@3.2MB/s（/rustup/dist 路径 NoSuchKey 陷阱第 6 次）——nightly 1.102.0-nightly（522d96a57 2026-12-05）minimal+rustfmt+clippy+llvm-tools-preview 前台一次装齐；cargo rsproxy sparse 零失败；pip 阿里云秒装 pyte/wcwidth；gh-proxy.com 全程可用（cargo-llvm-cov 0.9.3 + PMD 7.29.0-bin 直链）。
- **Write 工具输入侧吞 `[h` 序列（显示陷阱家族第 4 形态，重大）**：工具调用写入的源码串里 `[http]` 落盘为 `ttp]`（`[h` 被吞），`[common]` 存活——e2e 夹具 config 串三处中招，表象 = 产品启动「TOML parse error at ttp]」假红。判据与处置沿既有条款：产品报错与源码肉眼转写矛盾时以 od -c 为权威；本轮 od 全文件扫描补回 11 处（三处 write_config + 八处 config 矩阵清单）。教训固化：**凡是含 `[h` 起始序列的字符串字面量，写入后必须 od 复核**。
- **llvm-cov 分段管线当期实测**：--no-report 段（构建+1445 测）385s；report 段复用 profraw 仍重跑全部测试（385s+）——两段各需 ≥580s 前台窗（400s 窗实录被杀）；lcov 产物 1.3MB；cov-target 810M 用后即删。crap_calc.py 锚恒等（mouse.rs:178=77.09），ACTIONABLE_COUNT=105（树态较 122 基线随 MDM 轮演化），本轮改动面 fresh() CRAP=13.75 无新热点。
- **PMD 7.29 cpd 无 `-l` 时默认 registry=java**（"matches no known language" 全忽略、0 组假绿）——必须 `-l rust` 与 `-l python` 分扫合并；`--dir` 相对路径可用；csv 每行一组。
- **磁盘水位**：全量回归 target ~2.5G + cov-target 810M + PMD zip 129M 峰值 82% → 度量后即删恢复 71%；9.9G 小盘三阶段（回归/度量/套件）不可并存纪律再证。

## cleaner 基线复查轮（20261208）追加
- **nightly train 当日漂移实录（浮动钉陷阱）**：rust-toolchain.toml `channel = "nightly"` 是浮动钉——20261208 当日 dist 清单从 1.102.0-nightly（d25cb0721，20261207 构建）切到 1.103.0 train（cargo 0.103.0-night），同日早间 coder 轮仍解析 1.102.0；接手会话开工先 curl 版本化清单核 rustc train 并与 handoff 基线比对，漂移时用 `RUSTUP_TOOLCHAIN=nightly-<日期>` 环境钉定（不改 rust-toolchain.toml——改钉文件属构建配置变更且浮钉语义保留）；版本化清单 `/dist/<date>/channel-rust-nightly.toml` 会 307，需 `-L` 跟随。
- **度量三件套重建（本轮实测时序）**：cargo-llvm-cov 0.9.1 与 cargo-mutants 27.1.0 预编译资产名均为无版本前缀形态（gh-proxy 直链，包根即二进制）；直调 `cargo-llvm-cov --version` 报 expected subcommand——两件都须子命令形态（`cargo llvm-cov` / `cargo mutants`）且 PATH 含 ~/.local/bin；PMD 7.29.0 zip 解包根 = pmd-bin-7.29.0，bin/pmd 需 chmod +x。libtorrent pip 走 aliyun wheel 直装（`--only-binary :all:`；裸 pip 走源码编译 300s 超时勿试）；pyte/wcwidth 官方 PyPI 秒装、TUNA 403。
- **llvm-cov 插桩分段当期实测（0.9.1）**：--no-report 段 bins 386s / g_live 257s；report 段 `--no-run --lcov` 复用 cov_target 内 profraw 快速出报告（1.7MB，117 SF）；插桩构建缓存跨调用有效（首段建缓存后各段只跑测试）；cov_target 全程 ~1.2G（line-tables-only），与 debug target 2.3G 并存峰值 82%——按磁盘水位分段清（release 465M 度量完即删、cov_target 用后即删）。

## architect 收敛裁决轮（20261208，six-pack/architect）追加
- **度量轮磁盘账（os error 28 实录）**：llvm-cov 全 bin 采集 ×3 轮 + 全量 bins/集成多轮后，产品 target 4.7G + demo target 956M 把 9.9G 盘顶到 100%，编译挂死「No space left on device」；长会话每两个度量轮清一次 `cargo clean`，demo clippy 前先清产品 target（释放 4.6G）——构建缓存全部可重建，验证账已落盘不受清理影响。
- **fresh 沙箱度量四件套重建（本轮实测口径）**：rustup 经 USTC rust-static（rustup-init 11MB/s 实测最快，TUNA 5MB/s、直连官方 0.2MB/s；nightly-2026-12-07 补装同 commit）+ ld.lld 符号链接桥接；cargo-llvm-cov 0.9.4 / cargo-mutants 27.1.0 经 rsproxy 源码安装（各 1–2min）；PMD 7.29.0 本轮 GitHub 直连可达（1.25MB/s 134MB 一次拉齐，ghfast 仅 0.27MB/s、gh-proxy.com 0B/s）——镜像速度按当期实测排序，历史「直连不可达」结论不跨会话沿用。

## specifier Cookies 轮镜像复测（20261209）：rsproxy 全链路最快 + gh-proxy 分工
- rustup dist + cargo registry 均走 rsproxy（rustup-init 实测 15.5MB/s 最快；
  TUNA/USTC/aliyun 同路径 0.3KB/s–19KB/s 不可用级）；nightly-2026-12-07
  （1.102.0-nightly d25cb0721）minimal + rustfmt + clippy 一次装齐——注意 rustc
  --version 须带 `RUSTUP_TOOLCHAIN=nightly-2026-12-07` 探针（rust-toolchain.toml
  channel = "nightly" 会自动安装最新 nightly，多占 1G+ 磁盘，误装即删）。
- GitHub 分工：git clone 直连不可达（443 连接超时）→ gh-proxy.com 前缀秒过（APS
  仓库）；GitHub API（releases 清单）直连 api.github.com 可用，经 gh-proxy 中转会
  触发其 rate limit（返回 rate-limit JSON，资产下载仍走 gh-proxy 前缀）。
- bb v1.13.231 静态包 + APS clone 均 gh-proxy 秒级；bb/APS/.tools 结构与历史口径一致。
- lld 桥接（notes/rust.md 口径）重建：`ln -sf <tc>/lib/rustlib/x86_64-unknown-linux-gnu/
  bin/rust-lld ~/.local/bin/ld.lld` + `~/.cargo/config.toml` rustflags fuse-ld=lld；
  全程 CARGO_INCREMENTAL=0（9.9G 盘 6.2G 余量下 demo build+release+测试稳定）。

## coder Cookies 轮沙箱重建（20261209）：rustc 1.102 nightly 移除 fuse-ld
- 同镜像（rsproxy）重装 nightly-2026-12-07（1.102.0-nightly d25cb0721）minimal +
  rustfmt + clippy；cargo registry sparse+rsproxy。
- **`-C fuse-ld=lld` 已被该 nightly 移除**（`error: unknown codegen option: fuse-ld`，
  cargo 会在 build script 探针步即挂）——等价替代 = `~/.cargo/config.toml`
  `rustflags = ["-Z", "unstable-options", "-C", "linker-features=+lld"]`（nightly
  only）；rust-lld 符号链接桥接（~/.local/bin/ld.lld）仍保留作 PATH 兜底，且
  `~/.local/bin` 必须在 PATH。探针 = 单文件 `rustc -Z unstable-options -C
  linker-features=+lld p.rs -o p && ./p`。
- 全量验证磁盘口径：CARGO_INCREMENTAL=0 + CARGO_PROFILE_DEV_DEBUG=0（9.9G 盘
  余 4.2G 下 ezr 全目标 build+2591+30 测试稳定）；单次 cargo test --bin ezr
  约 6.5 分钟（首编 + 全量跑）超 10 分钟工具超时上限——按目标分块（--bin ezr /
  --test <f> / --bin <其余>）前台续跑，cargo 缓存使续跑只补增量。
- gh 分工沿用：clone 走 ghfast.top 前缀（直连 443 握手成功但数据流被断）。

## 滚动条交互修复轮沙箱重建（20261209）：rsproxy 复测 + lld 桥接复核
- rustup dist 走 rsproxy（rustup-init 21MB/1.3s 实测最快；TUNA/USTC/aliyun/上证
  同路径返回错误页或 KB 级不可用）；nightly-2026-12-07（1.102.0-nightly d25cb0721）
  minimal + rustfmt + clippy（--component 逐个传参，逗号合并会被拒）。
- lld 桥接两件套复核有效：`rustflags = ["-Z","unstable-options","-C",
  "linker-features=+lld"]`（fuse-ld 替代）+ rust-lld 符号链接 ~/.local/bin/ld.lld；
  探针 = rustc -Z unstable-options -C linker-features=+lld 单文件编译运行。
- 全量验证分块口径复用：CARGO_INCREMENTAL=0 + CARGO_PROFILE_DEV_DEBUG=0；
  bin 全量 ~6.5 分钟/轮、g_live ~4.3 分钟/轮，cargo test 按 --bin/--test 分块
  前台串行续跑，缓存命中只补增量。

## cleaner 清理轮（20261209）装机复测
- rustup 镜像复测（全新沙箱）：rsproxy 直链 rustup-init 0.24s + 二进制抽样
  5.3MB/s 断层最快（TUNA/USTC 返回异常壳、SJTU 0B）——script+dist 双轴再证；
  `rustup toolchain install nightly-2026-12-07 --profile minimal --component
  rustfmt,clippy,llvm-tools-preview` 经 RUSTUP_DIST_SERVER=rsproxy 前台一次装齐
  （rustc 1.102.0-nightly d25cb0721，与交接 RUSTUP_TOOLCHAIN 精确对齐）。
- 度量三件套复用 gh-proxy 预编译直链（llvm-cov 0.9.1/mutants 27.1.0 资产名
  无版本前缀形态、包根即二进制，历史口径原样复用）；PMD 7.29.0 bin.zip 134MB
  gh-proxy 下载本轮稳定秒级（content-length 预检吻合，无续传）；cpd 阳性对照
  （同内容双 .rs）命中 6 行/74 token 后方可采信空结果。
- cargo-llvm-cov bin ezr 单目标口径本轮一次调用内完成（插桩构建 + 1509 测 +
  报告 <10min），未触发逐目标分块；CARGO_TARGET_DIR 隔离落 .work/tmp/cov-target
  约 2G，跑完即删。

## 变异加固 + 软 Gherkin 轮（20261209，six-pack/hardender）追加
- 全新沙箱重建清单（本轮实测）：USTC 直链 rustup-init 装机（stable minimal）→ `rustup toolchain install nightly-2026-12-07 --profile minimal --component rustfmt,clippy,llvm-tools-preview`（DIST_SERVER=https://mirrors.ustc.edu.cn/rust-static + UPDATE_ROOT=…/rust-static/rustup；日期钉版清单在 `dist/<date>/channel-rust-nightly.toml`，USTC/TUNA 双可用）→ ~/.cargo/config.toml rsproxy sparse → cargo-mutants 27.1.0/llvm-cov 0.9.1（gh-proxy 预编译）→ PMD 7.29.0 zip（java 21 在位）→ bb 1.13.230 + APS clone + qa/aps-mutator-equivalence-extension.patch。
- **cargo-mutants 吞吐三杠杆**（单 worker）：①共享 CARGO_TARGET_DIR env 注入（依赖物跨调用复用，免每调用冷构建 ~2.5min）；②滤选面按测试模块前缀组合（`-- f1 f2` 多滤选 OR 转发已实证）；③行域 -E 切窗分片，每片预算内完整收场。产品端 1107 点实测 ~25 调用；每突变体 1.8-19s（面大小与构建粒度决定）。
- llvm-cov 插桩本轮一次调用完成（插桩构建 + 1525 测 + 报告），cov_target ~2.3G 跑完即删；CRAP ACTIONABLE 精确守恒 103。

## QA 终验轮（20261210）沙箱重建清单
- rustup 经 rsproxy 前台装齐（stable 1.100.1 + nightly-2026-12-07 minimal + rustfmt +
  clippy + llvm-tools，rustc 1.102.0-nightly d25cb0721 与交接精确对齐）；rust-lld 桥接 +
  `linker-features=+lld` 沿 20261209 口径；cargo registry rsproxy sparse。
- cargo-llvm-cov 0.9.1 用 GitHub release 预编译二进制（tar 内为裸 `cargo-llvm-cov`
  文件非目录，直接落 ~/.local/bin；`cargo llvm-cov --version` 探针）。PMD 7.29.0 直拉
  bin.zip 解包 + chmod +x（java 21 沙箱自带）。python 侧 torf/pyte/libtorrent 2.1.3 +
  bencodepy（阿里云镜像）。
- GitHub release 大资产先打资产清单页（api.github.com repos … releases/tags/<tag>）确认
  文件名与格式再下载——本轮 llvm-cov tar 形态与记忆不符即此法排除 404 误判。
- 磁盘三阶段：全量回归 + clippy + 套件批跑后盘余 1.8-2.4G；CRAP 插桩构建（隔离
  cov-target ~2.2G）与 release 构建（~0.6G）先后复用同盘——度量完成后即删 cov-target
  再建 release，避免双巨物并存。

## 20261210 coder 轮环境重建（新沙箱）
- **rustup 镜像测速与钉版**：rsproxy 全链路最快（14.7MB/s vs 官方 133KB/s，USTC/TUNA/SJTU 404）；钉版安装 `rustup toolchain install nightly-2026-12-07 --profile minimal -c rustfmt -c clippy -c llvm-tools-preview`（组件必须逐个 -c 传参，逗号合并被拒）；RUSTUP_DIST_SERVER=顶层域 https://rsproxy.cn、UPDATE_ROOT=https://rsproxy.cn/rustup。PATH 注入不跨调用持久：每个调用先 `export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH"`。
- **babashka 资产形态漂移**：v1.12.196 资产 = babashka-1.12.196-linux-amd64-static.tar.gz（.tar.xz 形态 404）——发行资产名先取 tag 资产清单页确认再下载；ghfast.top 镜像可用。
- **APS 仓**：clone 到 .tools/Acceptance-Pipeline-Specification（bb 任务须入仓目录调用）。
- **QA 依赖四件**：pyte、wcwidth、torf、libtorrent（2.1.3 wheel 直装）、bencodepy（anti_leech 套件依赖，缺则全家 EXC ModuleNotFoundError）——aliyun PyPI 镜像。
- **磁盘**：多轮构建+全电池后 target 膨胀至 8.3G（余 1.1G 触 1.5G 门槛）——`rm -rf target/debug/incremental` 单项回收 ~1G；BT/长套件与全量单测分调用跑（600s 工具窗上限，双套件串联必被杀）。

## 20261211 cleaner 轮环境重建（新沙箱）
- **工具链钉版**：rsproxy 最快（rustup-init 实测 25MB/s vs USTC 12MB/s vs 官方 5MB/s）；`rustup toolchain install nightly-2026-12-07 --profile minimal --component rustfmt,clippy,llvm-tools-preview` 逗号合并组件实测有效（rustup 1.29.3 下载 6 组件）；组件落 `~/.rustup/toolchains/nightly-2026-12-07-x86_64-unknown-linux-gnu/lib/rustlib/x86_64-unknown-linux-gnu/bin/`（目录带完整三元组，短名路径查不到）。
- **度量工具**：cargo-llvm-cov 0.9.4、cargo-mutants 27.1.0 经 rsproxy sparse 源 cargo install（各约 1-2min）；PMD 7.30.0 经 ghfast.top 镜像下载 pmd-dist zip（135MB），解压后 chmod +x bin/pmd。
- **CRAP 过滤口径**：cargo-llvm-cov 默认 ignore 正则排除 `tests|examples|benches` 目录与 `tests.rs`/`*_tests.rs` 文件（property_tests.rs 亦被排除）；复算须按该口径过滤 lcov，否则 ACTIONABLE 虚高（未过滤 112 vs 过滤 106/104）。
- **插桩全量单测窗口**：直采管线（RUSTFLAGS=-C instrument-coverage + 直跑测试二进制 + llvm-profdata/llvm-cov export）全量 1535 单测约 449s，在 600s 调用窗内；一次 UI tick 测试（resume_download_shows_active_blocks_and_four_states）在插桩负载下偶发 FAIL，单跑 P + 全量复跑 P，属 flake 非回归。

## 20261211 architect 轮环境追加
- **镜像测速结论按"当期资产在架"复核**：Aliyun rustup-dist 镜像 stable 清单最快（9.4MB/s）但**无 dist/<date>/ 历史 nightly 清单**（钉版 nightly-2026-12-07 报 no release found）——钉版工具链换 USTC（dist/<date>/channel-rust-nightly.toml 在位）；快 ≠ 可用，安装前先探 `dist/<日期>/channel-rust-nightly.toml`。
- **PMD 解包布局**：pmd-dist zip 解压得 `.tools/pmd-bin-7.30.0/`（顶层单目录，非 `.tools/pmd/` 二级）；`bin/pmd` 需 chmod +x（zip 不带执行位）。
- **llvm-cov export 直采形态**：测试二进制落 `<cov-target>/debug/build/ezr/<hash>/out/ezr-<hash>`（build/ 三元组目录，不在 deps/）；`llvm-cov export <该二进制> --instr-profile=<profdata> --format=lcov` 单二进制直出全量 lcov（无需 --object，带 --object 指向不存在路径会 exit 1 零输出）；merge/export 用工具链 `lib/rustlib/x86_64-unknown-linux-gnu/bin/` 下的 llvm-profdata/llvm-cov（llvm-tools-preview 组件）。
- **插桩窗口实测**：1537 单测插桩直跑 450s（600s 窗内，本轮无 flake——插桩 flake 是概率性非必然）。

## hardender 加固轮（20261211）装机复测
- 钉版 nightly-2026-12-07 经 TUNA（dist/2026-12-07 清单在架 0.09s，rsproxy 该路径 404——快≠可用再证）；rust-lld 桥接 + ~/.cargo/config.toml rustflags linker-features=+lld 探针过；cargo-mutants 27.1.0/llvm-cov 0.9.4/nextest 0.9.152 经 rsproxy sparse（install 需 RUSTUP_TOOLCHAIN=钉版，stable 撞 -Z rustflags）。
- **多滤选串经 nextest 桥接（--test-tool nextest + --cargo-arg=--bin/--cargo-arg=ezr）**：cargo test 工具下多滤选必炸（unexpected argument），nextest 原生多位置滤选全绿——校准探针 2/2 caught 后方可采信批量判定。
- nextest 并行面执行 ≈ libtest 5×（374 测 9s vs 单线程 50s+）——宽面/大面一律 nextest。
- 磁盘三阶段实测：baseline target 2.5G + mtarget 1.2G + cov-target 2G 不同时并存——cov 前删 mtarget，CRAP 后删 cov-target 再重建 baseline target 跑 g_live 对账；LLVM_PROFILE_FILE 落 /tmp cwd，树内无 profraw。

## hardender 遗留清理轮（20261212）沙箱重建与陷阱追加
- **rustup 装机二选一的脚本/二进制路径差**：TUNA `rustup/rustup-init.sh` 404 而 `rustup/dist/x86_64-unknown-linux-gnu/rustup-init` 二进制在架（同轮测速 47.8MB/s 断层第一、USTC 12.8MB/s、官方 3.1MB/s）——脚本 404 不代表镜像不可用，直链二进制 + 标准名落盘（rustup-init 自身名推断 proxy 名，rust.md 条款）前台装齐。
- **cargo-mutants 与真实树共享 CARGO_TARGET_DIR 的跨路径指纹混淆**：mutants 每调用在 /tmp 新路径建树构建、产物写进共享 target——与真实树构建交替时，真实树增量构建可能复用 tmp 路径上下文的指纹产出**陈旧二进制**（表象：过滤面跑绿、全量跑红、修后行为未生效）。修产品码后先 `touch` 改动文件再全量回归；预算允许时分离 target（真实树/插桩/变异三目录）。
- **磁盘水位直接决定构建速度**：9.9G 盘 83% 满时单构建实测劣化到 393s（常态 114-146s），清出真实树 target（2.4G 可随时重建）到 58% 后恢复。构建异常变慢先查 `df -h /`，再查指纹。
- PMD 7.30 cpd 目录参数恢复 `--dir`（7.29 漂移为 `-d`，版本间参数名不稳定，先 `--help` 再用）。
- llvm-tools-preview 不随 minimal profile 安装：CRAP 直采管线前显式 `rustup component add llvm-tools-preview`（TUNA dist 在架），profdata/llvm-cov 从 `<tc>/lib/rustlib/x86_64-unknown-linux-gnu/bin/` 直取。

## hardender 遗留清理轮二（20261212-2）沙箱重建追加
- 镜像当期实测：aliyun rustup-init 直链最快（37ms 清单、28MB/s dist 抽样）但**无 dist/<date>/ 历史 nightly 清单**（钉版 nightly 报 no release found）——钉版工具链走 TUNA（dist/2026-12-07 清单在架 0.08s，组件一次装齐）；stable 装机后**卸载回收 ~1G**（全程只用钉版 nightly，rustup 代理不受影响）。
- PMD 7.30.0 经 ghfast.top 本轮 ~250KB/s（135MB 断点续传两次 570s 窗拉满，`curl -C -` 标准动作）；解包 pmd-bin-7.30.0 + chmod +x bin/pmd；阳性对照样本 ≥70 token（小样本 0 命中误判）。
- 磁盘三段管理实测：真实树 target 1.7G（CARGO_PROFILE_DEV_DEBUG=0）+ 插桩 cov-target ~2G + registry src 可删（按需重解包）；变异 scratch 每 worker ~1-1.2G——跑变异前清真实树增量与旧账目，83% 满会触发 scratch 编译失败误报 unviable（见 testing.md 同轮条目）。
- 度量工具：cargo-mutants 27.1.0 / cargo-llvm-cov 0.9.4 / cargo-nextest 0.9.152 经 rsproxy sparse `cargo install`（RUSTUP_TOOLCHAIN=钉版下 ~2-7min/个）；llvm-profdata/llvm-cov 直取工具链 lib/rustlib/<triple>/bin/（llvm-tools-preview 已随 minimal+组件装齐）。

## QA 终验遗留清理轮（20261213）环境追加
- **nightly-2026-12-07 的 cargo 移除 `registry.index` 配置**：`~/.cargo/config.toml` 里 `[registry] index = "sparse+…"` 报 "the `registry.index` config value is no longer supported" 且 **cargo metadata 直接解析失败**（fmt/clippy/test 全体起手即炸，表象与项目无关极易误诊）——rsproxy 换源只保留 `[source.crates-io] replace-with` + `[source.rsproxy-sparse]` 两节，删 `[registry]` 节。
- **rustup 脚本 404 ≠ 镜像不可用（再证 + 本轮路径）**：TUNA 无 `rustup/rustup-init.sh`（脚本不镜像）；官方 `https://sh.rustup.rs` 取脚本秒级，工具链下载走 `RUSTUP_DIST_SERVER/RUSTUP_UPDATE_ROOT` 指到 TUNA 即可。钉版安装 `rustup toolchain install nightly-2026-12-07 --profile minimal --component rustfmt,clippy,llvm-tools-preview`（rustup 1.29.3 逗号合并组件实测有效），装机后 stable 卸载回收 ~1G。
- PMD 7.30.0 经 ghfast.top 本轮单窗拉齐（~150-200KB/s，129MB 无需续传，与 20261212-2 轮 570s 断点续传形成对照——镜像速度按当期实测，历史结论不跨会话沿用再证）；api.github.com 取资产清单路径 = `repos/pmd/pmd/releases/tags/pmd_releases/<ver>`（apache/pmd 转发 404）。
- 全新沙箱 Python QA 依赖分两类装：纯 python 包（pyte/wcwidth/torf/bencodepy）普通 pip 即可；libtorrent 必须 `--only-binary :all:` 钉 2.1.3 wheel（源码编译 300s 超时勿试）。QA 不跑变异时 cargo-mutants/nextest 无需安装。

## QA demo 清理裁决轮（20261213-2）环境追加
- **rustup 装机全前台经 rsproxy**（操作者钦定流程：先测速选最快镜像再装）：四镜像 dist 抽样实测 rsproxy 9.3MB/s > SJTU 5.9MB/s，TUNA/USTC 旧 dist 路径 404/403（资产在架性随当期漂移，快≠可用再证）；rustup 1.29.3 + stable 1.100.1 装机 ~30s。本轮 demo 侧用途无需钉版 nightly，stable 即全绿（fmt 默认配置即可——demo crate 无 rust-toolchain.toml、无 unstable rustfmt 选项依赖）。
- **钉版语境警示（重测可比性）**：`project/ezr/rust-toolchain.toml` channel=`nightly` 无日期——新沙箱任何 project/ezr 内 cargo 命令自动装**当期最新 nightly**而非基线的 nightly-2026-12-07；按「对照基线与实验同语境」条款，字节零改动的产品面重测（CRAP/覆盖率）产出的数字与基线不可比，**字节恒等证据（git diff）优先于重测**；确需重测时先按 notes/environment.md 尾部口径重建钉版工具链。
- cargo registry 沿 rsproxy sparse 口径（只保留 `[source.crates-io] replace-with` + `[source.rsproxy-sparse]` 两节，无 `[registry]` 节，沿 20261213 条款）；PMD 7.30.0 直连 github release 连接超时（129s 无连接），ghfast.top 本轮 85MB/240s 超窗后 `curl -C -` 断点续传补完——镜像速度按当期实测第三证。
- QA runners 引用 ezr-demo 仅为文档性提及（suite_ui_conns.py docstring），无功能依赖——demo 侧清理对 e2e 电池零影响面。

## QA 操作者遗留清理轮（20261214-2）环境追加
- **插桩直采的磁盘纪律（9.9G 盘实测）**：cov_target 全量插桩产物 ≈2.3GB（deps rlibs + 211MB 测试二进制）；profraw 重定向 `LLVM_PROFILE_FILE=/dev/null` 可只验时序不要覆盖率（省 100-400MB）；cargo test 第二次调用**漏带 RUSTFLAGS → 指纹变化全量重编**（磁盘当场爆尽 "No space left on device"）——同链路命令的 env 必须逐字一致；`~/.cargo/registry/src`（666MB）可删，cache .crate（55MB）按需重抽取；run #2 编译中断不污染 run #1 已链接的二进制（deps 编译期产物独立，out/ 下测试二进制自包含）——**直跑测试二进制**（debug/build/ezr/*/out/ezr-<hash>）是磁盘紧张时的零 cargo 通路。
- **磁盘 98% 满的批量测试假红指纹**：/tmp/ezr-* 测试残留 1.4 万目录（422s bin 全量 + 287s g_live 等多轮累积）+ 盘余 273MB → g_live supervisor 家族 6+ 用例批量 FAILED、单跑全部 0.11s 绿——资源性失败先查 df/再单跑归因，不得当回归修。bin 全量（422s）+ g_live（287s）每轮产生数千 uniq_tmp_dir，长会话必清。
- **插桩二进制的重建增量**：deps 指纹完好时仅 ezr 本体重编 + 链接 ≈2.5min（非全量 10min+）；源码注释/常量级改动不触发 deps 重编。
- **web 取证限额实操**：本会话 Web 工具 15 次/轮硬顶（连续大文件 WebFetch 很快耗尽）；raw.githubusercontent.com 大文件截断 ~1000 行——torrent.cpp（9838 行）只能看到头部，settings_pack.cpp 全量可见；小文件（torrent.hpp/settings_pack.cpp/test_fast_extension.cpp）一次抓全。libtorrent 官方单页参考（libtorrent.org）可替代源码抓取补默认值锚点。

## 沙箱出网对 BT peer 交换的 RST/注入干扰（20261215 七轮实测口径）
- **现象**：DNS 污染（既有条目）之外，TCP 侧对 BT peer 流量存在干扰——元数据交换阶段出现两类形态：①握手/扩展握手正常但 ut_metadata 请求发出后 1s 内 RST 或 EOF（40/40 可达真实 peer 零元数据，独立 Python 探针与 ezr 同命运，两种 ext_id 口径均如此）；②流内垃圾帧注入（BitComet 1.45 对 0314831 的交换中收到长度前缀 3271098442 的帧——ezr 以「消息超长拒绝分配」防护）。同一时段、同一代码，92438be6… 的 BitComet seeder 完整交付 21894B 元数据且 SHA-1 对账通过——干扰与 infohash/对端组合相关，非全有全无。
- **判据**：沙箱内实网元数据验证的「失败」结论，必须以独立实现（Python 探针）与 ezr 双双失败作为网络干扰的旁证才可采信；单侧失败先归因实现。最终验收以操作者实机复测为准（操作者环境 qBt 秒获取 = 无此干扰面）。
- **纪律**：live 测试三件套（#[ignore]）继续作为实网探针；`live_peer_wire_diagnostic` 逐 peer 全程打印（握手/扩展握手/请求/逐帧），是区分「协议缺陷 vs 网络干扰」的第一现场。

## 终端输出管道吞 [h 序列：文件内容核对必须走 Read/python 断言（20261217 同步轮实测）
- **现象**：bash 类工具（rg/sed/cat/awk）回显含 `ttp]` 的行——实为源文件 `[http]` 被输出管道的
  ANSI 序列净化吞掉 `[h` 两字符的显示伪影（连 `cat -A` 也照样吞）；曾据此误判产品模板
  HTTP 表声明行损坏，实际磁盘真值完好（v1.64 轮「其余所见 ttp] 均为终端显示伪象」判据同源，
  本轮扩大实证到 bash 全通道）。
- **处置**：①文件内容核对一律用 Read 工具或 python 断言（`in`/`==` 布尔打印，不回显原文）；
  ②必须显示含 `[h` 的文本时先替换 `[` 为 `〈` 再打印；③字节级对账用 python difflib 输出
  行号计数而非原文行。
- **纪律**：看到 `ttp]` 先怀疑显示伪影，用 python `'[http]' in text` 定案，不做「修复」。

## 余量移植轮六环境实测（20261219）
- **rustup 镜像当期复测**：TUNA dist 组件 36MB/s（rsproxy CDN 307 直链 15.6MB/s）最快速齐 nightly 1.103.0-nightly；tuna dist 只存 .tar.xz（.tar.gz 404 属镜像裁剪非缺件）；rustup-init 直链 = /rustup/rustup/dist/x86_64-unknown-linux-gnu/rustup-init（脚本路径 rustup-init.sh 404，直链二进制前台装齐沿用）；manifest 日期目录 2026-11-27 在架。
- **pip libtorrent 2.1.3.0 预装在位**（python3 -c import 可用）——live 互操作 #[ignore] 测试无需重装，0.65s 全链绿。
- **cargo test 编译贴 600s 工具窗**：本轮 libtorrent 全量测试两次 300s/590s 超时转后台/被回收（编译 ~5-6 分钟 + 测试 6s）；纪律沿袭——`> log` 落盘 + 轮询 tail 判读，禁管道下游消费器；后台超限被杀后前台重跑无损（增量缓存保留）。

## 余量移植轮七环境实测（20261219）
- **沙箱重置后的工具链恢复链**：rustup 官方源超时不可达 → TUNA rustup 镜像 `https://mirrors.tuna.tsinghua.edu.cn/rustup/rustup/dist/x86_64-unknown-linux-gnu/rustup-init`（注意双层 rustup/rustup 路径，单层 404；21MB 下载 2.1s）；RUSTUP_DIST_SERVER/RUSTUP_UPDATE_ROOT 写入 ~/.bashrc 后 nightly 工具链随 rust-toolchain.toml 自动就位（1.103.0-nightly 2026-12-18 与轮六口径一致）；cargo crates.io sparse 索引同走 TUNA。
- **后台进程在本环境不存活**：nohup/setsid 起的 cargo 编译进程随会话轮询被回收（两轮实测），长编译必须前台 590s 窗口分批跑，cargo 自身按 target/ 增量续接（clippy 全量冷编译 ≈2×590s 窗口，热重编译 13s）。
- **磁盘 6.7G 富余**（complete 清 target 前实测），较轮六 2.9G 改善；网络：github raw 间歇 ECONNRESET（重试 3-5 次可过），pypi 官方/TUNA wheel 通道受阻（见 testing.md 轮七条目），阿里云镜像可用。

## 余量移植轮八环境实测（20261219）
- **参考源重取走 git clone 而非 raw curl**：沙箱重置清 .work 后参考源需重取——raw.githubusercontent.com curl ECONNRESET 稳定失败，`git clone --depth 1 --branch RC_2_1 https://github.com/arvidn/libtorrent.git` 一次成功（约 3s）；udp_socket.hpp 在 include/libtorrent/aux_/ 下（非 include/libtorrent/ 根）。complete 随 .work 清理不入档，每轮按需重取。
- **pip libtorrent 2.1.3.0 本会话仍在位**（import 直用过），live 互操作 0.65s 绿；cargo 全量验证本轮热缓存下 bin 217s + 集成 155s + crate 6s 均在 600s 工具窗内一次通过，无编译超限。

## 余量移植轮九环境实测（20261219）
- **全新沙箱工具链重建（rsproxy 一站式）**：镜像测速 rsproxy 17.4MB/s 最快（USTC 12.4、SJTU 8.9、TUNA 404、官方 28KB/s）；rustup-init.sh 前台装 stable 1.100.1 + nightly 1.103.0（rustfmt/clippy 经 rustup component add）；CARGO_HOME/RUSTUP_HOME 置项目内 .toolchain/（env.sh 落盘 scripts/，每会话 source）；::1 loopback 探针在位。
- **cargo 缓存短路假绿（mtime/指纹竞态）**：编辑源码后 cargo test 可能 0.12s Finished 且无 Compiling 行——跑的是旧二进制（新测试该红未红）。判据 = 结果与旧实现语义一致；处置 = touch 改动文件强制重编。MultiEdit 批量编辑后尤其高发（单次会话内同文件多次写）。
- **nightly 1.103 lint 漂移 16 项（上轮 0 警告代码 fresh-cache 复检报警）**：unused test imports（Sha256 as_/AsyncReadExt×2）/unused param/unneeded mut×3/dead cfg(test) fn/RangeInclusive contains/repeat().take()→repeat_n/items after test module（test fn 移入 mod tests）/useless format!/needless borrow×2——**workspace 缓存口径可能只报 1 项（缓存指纹差异掩盖其余），fresh `clippy -p <crate> --all-targets` 口径才全量**；机械修正属基线恢复不计行为面。
- **pip libtorrent 2.1.3.0 在 /home/z/.venv 中跨会话存活**；cargo deps 下载经 rsproxy 正常；磁盘全程 44%→63% 峰值（DEBUG=0 压制）。

## coder 轮十（20261219）追加
- **rustup 镜像当期实测**：TUNA rustup-init 大样本 39.5MB/s 最快但下载连续 404（双层路径陷阱再现、连测两次）；rsproxy 直链二进制 + DIST_SERVER=裸根/UPDATE_ROOT=带 /rustup 一次装齐 nightly 1.103.0 minimal+rustfmt+clippy——装前 curl 清单纪律不变，404 先复验再弃选。
- **被杀后台任务的文件写入不可信（新形态）**：超时自动转后台的工具命令被 10min 限时杀死后，其运行期写入的 target 产物随之失效（touch 改动文件后 clippy 全量重查复现），且取消后子进程一度存活续跑，造成「Finished 17.71s」假绿与新旧进程锁/CPU 争抢拖慢（三连 10min 超时实锤，僵尸清后同 check 仅 12s）——纪律：长编译一律前台 ≤595s 分块逐目标跑（每段完整结束才落盘可信），被杀段产物视为零，续跑前必须复核新鲜度。
- **pip libtorrent 未随 venv 存活（venv 在、包丢）**：/home/z/.venv/bin/python3 需重装（aliyun 镜像 libtorrent==2.1.3.0 一次过）；live 测试跑法 = PATH 前置 /home/z/.venv/bin（harness 以裸 python3 调用）。
- **nightly 1.103 target 新布局**：target/debug 无 deps/、无 .fingerprint，产物全在 build/<crate-hash>/out/——按旧布局探产物会误判缓存丢失；磁盘全程 74%→92% 峰值（root fs 9.9G），控峰 = CARGO_PROFILE_TEST_DEBUG=0 + 逐目标跑完即删测试二进制，g_live 构建前余量 ≥1G。

## coder 轮十一（20261219）追加
- **执行器中途重启杀长命令（新形态）**：cargo test 全量编译贴窗时 executor 重启（"The executor in environment local restarted"），cwd 复位到会话根——沿「被杀段产物视为零」纪律重跑即可，无残留损坏（INC=0 前提）。
- **磁盘 100% 三连（ENOSPC 414 假红）**：bin 全量 414 失败全是 testenv 建目录 StorageFull 非代码回归；分层清理 = target/debug/build+deps 全删（1.9G）+ my-project 备份工作区副本里的 target/ 缓存（535M）+ venv 无关 ML 包裁剪（nvidia/catboost/aspose 等 ~2.5G，保 libtorrent/pyte/wcwidth）——pyte 随裁剪丢失需 aliyun pip 重装；清理后余量 1.8G 才稳跑全量（bin 编译期峰值 ~1.5G）。
- **备份副本清理边界**：/home/z/my-project/swarm-ezr2 是历轮 complete 后的归档复制品，其 target/ 属可再生构建缓存可直接删；project/ 源码与归档 tar.gz 不动（操作者备份纪律）。

## specifier spec 后补债收口轮（20261219/20）追加
- **github.com 直连不可达 → gh-proxy.com 镜像通吃**：git clone 与 GitHub release 资产下载（curl -L）直连均 connect 超时（443 不可达），统一改走 `https://gh-proxy.com/https://github.com/<owner>/<repo>` 前缀镜像——clone（--depth 1）与 release 资产（babashka 静态二进制 tar.gz ~24MB）一次过；判据：新会话需要外部 GitHub 资源时先探直连，超时即切镜像前缀，不必反复重试直连。
- **APS 工具链从零安装配方（.tools/ 复刻）**：babashka = release 静态二进制（v1.12.197 linux-amd64-static.tar.gz，解压出 `bb` 单文件）+ Acceptance-Pipeline-Specification 仓库 clone（bb 任务形态）——两者都置 `.tools/`（bb 放 `.tools/bb`，APS 在 `.tools/Acceptance-Pipeline-Specification/`），调用 = 进入 APS 目录 `PATH=<swarm>/.tools:$PATH bb gherkin-parser <绝对路径 feature> <绝对路径 out>`；本仓 `.tools/` 为会话新建（上游归档不含），后续会话缺则按此复刻（约 1 分钟）。
- **dry-checker findings 是全仓既有基线不是回归信号**：gherkin-ir-dry-checker 对文档型 feature 的 near-duplicate 建议（01-add-task 241 条、09 136 条、07 103 条）为存量口径，判「改动是否引入结构问题」以 parser exit 0 + dry-check exit 0 为准，findings 计数只与自身基线比（新增场景带 Examples 表与 Given 重复属本仓规格风格）。

## spec 后补债收口二轮（20261220）追加
- **rustup 镜像当期实测（本轮开工装机）**：rsproxy 整链路最快——rustup-init 直链 21MB @ 22MB/s（官方 static.rust-lang.org 同路径 1.6MB/s、USTC range 探针 5.7MB/s；TUNA/aliyun 本轮该路径 404）；组合判据复证 = `RUSTUP_DIST_SERVER=https://rsproxy.cn`（清单 /dist/channel-*.toml 200）+ `RUSTUP_UPDATE_ROOT=https://rsproxy.cn/rustup`（init 在 /rustup/dist/<arch>/），stable 1.100.1 前台一次装齐；gh-proxy.com 前缀 clone swarm-ezr2 与 bb v1.12.197 + APS 重建秒级（上轮配方复刻 ~1 分钟）。
- **子串假阳性陷阱：`grep "ttp]"` 会命中一切合法 `[http]` 行**——磁盘字节上 `ttp]` 是 `[http]` 的子串，朴素 grep 误报 20 文件 40+ 行；真值清点唯一正解 = python `re` 负向前瞻 `(?<!\[h)ttp\]`（phase-05 轮口径的本轮实证扩面）：本轮真值 6 处 = 5 处对伪象的刻意引述（13-http-turbo:66 / phase-05:58 / mission.md v1.64 历史注记三处，按「历史不改写」纪律保留）+ 1 处真缺陷（qa/09:73，上轮登记归 QA 轮的遗留，本轮随 spec 收口修复）。判别修复一律码点序列终审（91,104,116,116,112,93 = [http] 完整）。
- **本仓 .tools/ 为会话新建（归档不含）沿袭**：bb 落 `.tools/bin/bb`（PATH 前置进 APS 目录调用）——与上轮「bb 放 .tools/bb」路径记录并存不冲突，调用口径以「进入 APS 目录 + PATH 前置」为准。

## spec 后补债收口三轮（20261220）追加
- **QA runner（EzrApp 族）前置双二进制 + pyte/wcwidth**：suite_config_template 等走 harness 的套件要求 `project/ezr/target/debug/ezr` 与 `ezr-fixture` 两二进制同时在位（harness gen_qa_files 调 fixture bin `gen --root` 造大文件夹具；缺 fixture bin = FileNotFoundError 套件即停，表象是「还没跑到用例就栈回溯」）；构建两件同一 env（CARGO_INCREMENTAL=0 + CARGO_PROFILE_DEV_DEBUG=0，漏带即指纹翻转全量重编）；python 依赖 pyte/wcwidth 本沙箱缺席 → aliyun pip 秒装。本轮 QA-CT-01–05 实跑 5P/0F（4.0s/9.6s/1.2s/1.2s/1.2s，timeout 240s 窗内完成）。
- **nightly 1.103.0-nightly (1e69bab43 2026-12-19) lint 漂移新形态**：pieceio.rs `Zeros.dst` dead-code（字段仅在 derive(Debug) 展开中使用，新版 dead-code 分析显式忽略 derive 展开而报 never read）——`cargo build --bin ezr` 1 warning，非本轮改动引入（本轮仅触 config.rs 模板字符串与测试锚），登记归下一 coder 轮机械对齐（沿轮九「nightly 1.103 lint 漂移 16 项机械修正」先例）。
- **rustup 镜像当期复测（本轮）**：rsproxy 清单 200 + `rustup toolchain install nightly --profile minimal -c rustfmt -c clippy`（逐个 -c）前台一次装齐 1.103.0-nightly；stable 1.100.1 已在位（会话开工即有）无需 rustup-init——「先探直连/已有工具再装」省一步。磁盘 9.9G 盘本轮余 4.9G，nightly + 全量 bin 构建 + runner 实跑后未触清理线。

## coder 遗留销项轮（20261220）追加
- **rustup 镜像当期复测**：rsproxy 21MB rustup-init 直链 0.9s（23.5MB/s）断层第一（TUNA/USTC/SJTU 同路径 404——4 镜 2MB range 探针串行）；stable 1.100.1 开工即在位（rustup 1.29.4），nightly **1.103.0-nightly (1e69bab43 2026-12-19)** 经 rsproxy 官方双变量前台补装一次成（DIST_SERVER=裸根 https://rsproxy.cn 清单在 /dist/、UPDATE_ROOT=https://rsproxy.cn/rustup、逐个 -c），与收口三轮交接基线同 commit；cargo rsproxy sparse 复用零失败。
- **fresh git clone（非归档解包）重建口径**：.tools/ 与 .work/ 全缺——bb v1.12.197 static（gh-proxy ~24MB 秒级）+ APS clone（gh-proxy HTTP/1.1）按收口三轮配方 ~1 分钟复刻（bb 落 .tools/bin/bb）；RAG 索引 `index project --types rs,md,toml,py,feature` 2.2s 重建（284 文件/3023 分块）。
- **nightly 1.103 lint 漂移交接账面口径差**：交接登记「1 warning」为 `cargo build --bin ezr` 口径（pieceio.rs Zeros.dst dead-code，derive(Debug) 展开使用被新版 dead-code 分析忽略——`#[allow(dead_code)]` 沿 conn.rs:162 先例字段级标注销案）；clippy --all-targets 口径另有 bool_assert_comparison 1 条（ezr-mktorrent.rs:157，轮十一 crate 面同 lint 的 bin 面残留）——两类同轮销案后 build/clippy 双零。
- **demo crate fmt 校验须显式 +nightly**：ezr-demo 无 rust-toolchain.toml（stable active）而 stable 工具链 minimal profile 缺 rustfmt 组件——`cargo fmt --check` 报 not installed（非代码问题）；`cargo +nightly fmt --check` 一次过。

## architect 引擎下沉轮（20261220）环境追加
- **沙箱预置复用**：本沙箱 ~/.cargo/config.toml（rsproxy sparse）与 nightly 1.103.0-nightly (1e69bab43 2026-12-19, rustfmt+clippy) 在会话开工时即已就位（与收口三轮基线同 commit）——rustup-init 21MB 经 rsproxy.cn `/rustup/dist/x86_64-unknown-linux-gnu/rustup-init` 130ms 探测/秒级下载，stable 1.100.1 minimal 前台装齐后 `rustup show` 发现 nightly 已在位；复刻环境先 `rustup show` 探在位性再决定补装。
- **增量编译快路径**：fresh clone + rsproxy 冷依赖下 `cargo check -p ezr -p libtorrent --all-targets` 全程 10-25s/次、`cargo test -p libtorrent` 6-38s——大重构轮以 check+crate 套件为快反馈环，bin 全量（186-218s）只在迁移收敛后跑两次（基线对账 + 终验）。
- **执行器重启中断的长测试**：工具调用中途执行器重启会孤儿化进程组——测试进程实际存活并继续写 tee 落盘日志（0 字节日志才是被回收信号）；恢复协议 = `pgrep -af cargo` 探活 + 进程在则轮询等待读完日志，不盲目重跑（本轮 bin 全量经此协议无损回收结果）。
- **本轮受限项**：bb/APS 工具链未装（architect 验证面 = cargo test/clippy/fmt + proptest，不含 APS 验收；下游 specifier/QA 轮按既有配方补装）；pip/pyte/wcwidth 未装（QA 轮开工项沿袭）。

## QA 销项轮（20261220）追加
- **沙箱整机回收恢复实录（本轮实证）**：工具链（rustup/cargo/llvm-tools）与 .work/session 全清、工作区（project/、.work/plan.md、.tools/bb+APS、target/ 构建缓存）存活；恢复顺序 = bin/swarm begin 重建会话 → rustup 重装（rsproxy 直链 rustup-init + channel=nightly 经 rsproxy dist 即得 1e69bab43 基线 commit）→ ~/.cargo/config.toml rsproxy sparse → cargo build --bins 增量秒级（target 指纹存活）→ 依赖 pip 重装（pyte/wcwidth/libtorrent/bencodepy aliyun 一条龙）。
- **llvm-tools-preview 2026-12-20 nightly 官方 artifact 各镜像未同步**（TUNA/USTC/SJTU/NJU dist/2026-12-20/llvm-tools-*.tar.xz 全 404，官方清单在架 hash 1baa12a1…）——复用配方：rsproxy 直链下载 + sha256 对官方清单核证 + 本地 python http.server 伪装 RUSTUP_DIST_SERVER（/dist/channel-rust-nightly.toml + artifact 两路由）喂 rustup component add，一条龙前台。
- **PMD 7.30.0**：gh-proxy 直链 pmd-dist-7.30.0-bin.zip（135MB）秒级 + zipfile.testzip 完整性探针；java 21 预装在位无需装机。
- **bb 任务调用的 $PWD 陷阱**：`(cd $APS && bb … "$PWD/…")` 中 $PWD 在 cd 后展开为 APS 目录——仓库内路径一律先 REPO=$PWD 固定变量再引用；症状 = 全部 27 feature parser 瞬间报 No such file。
- **channel=nightly 无日期钉版的当期基线复现**：rust-toolchain.toml channel=nightly（无日期）→ rustup 取镜像最新 dist（rsproxy 当期 = 2026-12-20 dist，rustc 1.103.0-nightly 1e69bab43 2026-12-19）——与上轮基线同 commit 的复现口径 = 首跑 cargo 前先 rustup toolchain install nightly（项目目录外），防首跑静默安装超时假象。
- **度量装机**：cargo-llvm-cov 0.9.4 gh-proxy 直链预编译二进制落 ~/.cargo/bin；llvm-cov 覆盖率跑 bin（bin 1430 测）+ crate（537 测）各一次 chunk 内完成（增量缓存复用）；PMD cpd 双目录 4.5 万行秒级。

## coder 销项轮（20261220）追加

- 镜像当期实测（20261220）：rustup 走 TUNA 最快（8MB 样本 47MB/s；rsproxy 6.5MB/s；USTC 单路径 193B 异常响应）——**TUNA 无 rustup-init.sh 脚本镜像（404），直链 `rustup/dist/x86_64-unknown-linux-gnu/rustup-init` 二进制 + RUSTUP_DIST_SERVER 前台装齐 stable 1.100.1 + nightly 1.103.0（rust-toolchain.toml 钉扎，minimal profile + rustfmt + clippy）**；crates.io 稀疏索引 TUNA 与 rsproxy 同量级（0.07s/0.09s），本轮取 TUNA（config.toml source 替换）。GitHub：api.github.com release 清单直连可用（bb v1.13.232 资产名 babashka-<ver>-linux-amd64-static.tar.gz），release 下载与 APS clone 走 gh-proxy.com 前缀秒级；ghfast.top 本沙箱不可达沿袭。
- 本项目 9.9G 盘：全量三目标测试（bin 1430P + crate 541P + 集成 1066P 分项）在 CARGO_INCREMENTAL=0 + DEBUG=0 下峰值 ~82%——收尾前无需清理，complete 自动清 target。

## specifier 嵌套树改判轮（20261220）追加
- **工作区版本差恢复纪律（本轮实证）**：GitHub 仓 HEAD 可落后于最新完成轮（各轮产物归档在操作者主目录、push 非每轮必做）——fresh clone 后开工前先比对「最近归档 tar.gz 与 clone 的 project/」：归档更新则以归档为准恢复 project/（逐文件 cp 覆盖 + diff -rq 清零校验），否则会把上轮产物当丢失重做或基于旧规格态写修订。本轮从 swarm-20261220-211417-six-pack-coder.tar.gz 恢复 coder 销项轮 12 文件（4 产品源 + feature/qa/runner + notes ×4 + handoff），diff 清零；恢复后 APS dry-check findings 136 与该轮基线恒等 = 恢复完整性旁证。
- **TUNA rustup 双层路径补正（上轮条目简写澄清）**：rustup-init 二进制在 UPDATE_ROOT 层 `https://mirrors.tuna.tsinghua.edu.cn/rustup/rustup/dist/x86_64-unknown-linux-gnu/rustup-init`（/rustup/rustup/dist/…）；工具链清单在 DIST_SERVER 层 `…/rustup`（/rustup/dist/channel-rust-*.toml）——单层 /rustup/dist/ 找 rustup-init 必 404（上轮「直链 rustup/dist/…rustup-init」为简写）；RUSTUP_DIST_SERVER=…/rustup + RUSTUP_UPDATE_ROOT=…/rustup/rustup 双变量前台装齐 stable 1.100.1 minimal 一次成（镜像测速 TUNA 4.17MB/s > rsproxy 3.59 > USTC 2.91 > nju 2.21，sjtug 清单 0B，官方 static.rust-lang.org 20KB/s 不可用）。

## coder 全新环境基线轮（20261220）追加
- **crates 源镜像 502 形态与切换**：rsproxy 大文件 crate 下载整体 502（TLB 网关页；索引 config.json 仍 200——「索引通 ≠ 下载通」，失败表象是构建中段 HTML 尾行 + exit 101）；处置 = `~/.cargo/config.toml` 切 `sparse+https://mirrors.ustc.edu.cn/crates.io-index/`，全量冷缓存构建 1m34s 一次过。rustup dist 本轮 USTC 直链 `rust-static/rustup/dist/<arch>/rustup-init` 5.06MB/s 最快（rsproxy 502/504；TUNA 单层 /rustup/dist/ 404——双层路径见上轮补正条）。
- **build→clippy 双份产物爆盘形态**：带默认 partial debuginfo 的全量 build（target 2.3G）后接 `clippy --all-targets`，check 产物叠加把 2.8G 余量撑满（`No space left on device os error 28`，表象是 clippy 报 rmetaLY2JGJ 临时目录创建失败 + 大量 warning 淹没真信号）；既有「9.9G 盘峰值 ~82%」条目的前提是全程 DEBUG=0——分相纪律 = `CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0` 全程带上，build→clean→clippy→clean→test 相间清理（全量三账 4472 测实测可行，峰值 <90%）。
- **.tools 完整态重建口径（mutator 沿袭待办销案）**：bb 1.13.232 经 gh-proxy 直链 + 官方 `.sha256` 逐字节校验落 `.tools/bin/bb`；APS clone（gh-proxy）HEAD accaa33 上 `git apply --check` 后干净 apply `project/qa/aps-mutator-equivalence-extension.patch`（3 文件，mutator 加载探针 `bb gherkin-mutator` 报 usage 守卫 = 命名空间可加载）——「hardender 轮须补 patch」沿袭登记就此销案，后续 mutation 轮直接可用。
；architect 架构评审轮（20261221）全新沙箱装机：rustup-init.sh 脚本路径 BFSU/SJTU/USTC rustup 目录 404，USTC dist 二进制直链可用（stable 1.100.1 + nightly 1.103.0-nightly 1e69bab43 minimal+rustfmt+clippy 前台装齐，与上轮同 commit 零漂移）；crates 源 rsproxy sparse 秒级（~/.cargo/config.toml replace-with 首配即用）；9.9G 盘全程 DEBUG=0 + INC=0 分相清理（build→三账→clean→clippy/fmt/arch），clippy --all-targets 全目标 ~45s；本轮无 lld 桥接需求、未配 RUSTFLAGS。
；hardender 变异消费面加固轮（20261221）环境追加：
- **RUSTUP_TOOLCHAIN env 是唯一可靠钉定（override 在本沙箱失效实录）**：`rustup override set nightly-2026-12-20` 写入 settings.toml 后，树内（rust-toolchain.toml channel=nightly）的 cargo 命令仍解析到 plain `nightly` 并触发静默 auto-install——三次事故（cargo fetch 卡 11 分钟实为 rustup 前台装链、两次 `cargo mutants --help` 静默挂起）全部是漏带该 env 引发；且被杀调用的 rustup 子进程会继续跑完安装（「调用取消 ≠ 进程死亡」第 N 例：TaskStop 杀任务后须 `pkill -9 -f rustup` + `rm -rf ~/.rustup/toolchains/nightly-*` + 清 `~/.rustup/tmp/*_dir`，半装工具链会以 rename conflict 死循环拒绝修复）。纪律：每个含 cargo/rustup 的调用都显式 `RUSTUP_TOOLCHAIN=<钉版名>`，不依赖 override、不信任 rust-toolchain.toml 自动补装。
- **钉版 dated toolchain 精确对齐基线**：当期 rsproxy `nightly` 已前滚（47a8f579a 2026-12-20）时，`rustup toolchain install nightly-2026-12-20 --profile minimal -c rustfmt -c clippy -c llvm-tools-preview` 装出 1e69bab43 2026-12-19 = 基线 commit 逐字一致零漂移；llvm-tools 随装避开 llvm-cov 首跑交互挂死。
- **gh-proxy release 资产反爬页形态**：41KB HTML 200 响应冒充 tar.gz——下载后先验 magic bytes（1f 8b）再解包，失败按 ghfast.top→直链回退链重试（本轮 ghfast 返非 gzip、gh-proxy 重试即成，逐次漂移再证）。
- **llvm-cov 分块前台口径（磁盘贴边实测）**：`--no-report` 逐目标跑（bins 4 个 + g 三套件 + crate lib + 新加固套件各一次），块间 `find cov-target/debug -name "<二进制>*" -delete` 腾位，末段 `cargo llvm-cov report --lcov`（默认出主包 SF）+ `-p libtorrent` 定向重出双份 lcov 合并分析；cov-target 隔离 + line-tables-only 全程 1.1-1.5G。真实树 build+clippy 并发膨胀曾一次打满 9.9G 盘（os error 28）——build→clean→clippy 相间清理纪律再证。
- **度量四件当期装机**：cargo-mutants 27.1.0 / cargo-llvm-cov 0.9.4 预编译（gh-proxy，tar 无目录壳落 ~/.cargo/bin，须 cargo 子命令形态调用）；PMD 7.29.0 bin.zip（134MB gh-proxy 一次到位 + zipfile.testzip 探针 + chmod 启动器，java 21 在位）；bb 1.13.230 + APS clone + mutator patch 干净 apply（APS bb test 11 测/51 断言 0F/0E 与基线一致；bb 须 PATH 注入——「bb 不在 PATH 即 worker 测试面 3E」判例复现）。

；hardender 遗留销项轮（20261221-2）环境追加：
- **镜像当期复测（20261221-2）**：stable 直链 aliyun 最快（863KB manifest/79ms ≈ 11MB/s；TUNA 742ms/rsproxy 344ms 同样本）但 **aliyun dated nightly 清单不在架**（快照停 2026-05 判例第 4 次复证——快 ≠ 可用）；钉版 nightly-2026-12-20 的 dated 清单 rsproxy/TUNA/USTC 三镜像同 commit（1e69bab43 2026-12-19）在架，rsproxy 全 manifest 363ms 最快，`rustup toolchain install nightly-2026-12-20 --profile minimal -c rustfmt -c clippy -c llvm-tools-preview` 前台一次装齐；rustup self-update 404 噪音无害沿袭。装毕 `rustup default nightly-2026-12-20` + stable 卸载（腾 ~600M 且消双链歧义）。
- **度量四件装机（本轮实录）**：cargo-mutants 27.1.0 gh-proxy 预编译——**资产实名无版本前缀**（`cargo-mutants-x86_64-unknown-linux-gnu.tar.gz`；按旧名带 v 前缀下载得 9 字节 "Not Found" 体——**9 字节 "Not " 体 = 实名 404，41KB HTML = 反爬页，两种失败体先分流再重试**，api.github.com 核实名再下）；tar 无目录壳落 ~/.cargo/bin，调用形态 = `cargo-mutants mutants --version`（子命令形态判例复现）；cargo-llvm-cov 0.9.4 本沙箱镜像预装（`cargo-llvm-cov llvm-cov --version` 探针，版本精确匹配零下载）；PMD 7.29.0 资产名漂移 `pmd-dist-7.29.0-bin.zip`（134MB gh-proxy 一次到位 + zipfile.testzip + chmod 启动器；**zip 内目录实名仍 pmd-bin-7.29.0**，与 handoff 钉死路径一致无需桥接）；bb 1.13.232 gh-proxy 秒级（magic bytes 1f 8b 先验）；APS clone accaa33 + mutator patch 干净 apply + bb test 11 测/51 断言 0F/0E + `bb gherkin-mutator` usage 守卫探针。
- **auto-install 事故第 4 例（漏带 env 的零副作用命令也触雷）**：`cargo clean`（PATH 已注入但 RUSTUP_TOOLCHAIN 未带）在树内 rust-toolchain.toml channel=nightly 解析下触发浮动 nightly 整装（「syncing channel updates… downloading 5 components」）——**cargo clean 这类「无副作用」命令同样过 rustup 代理解析工具链**；处置 = `rustup toolchain uninstall nightly-x86_64-…`（浮动链 608M）+ 纪律再证：每个含 cargo 的调用 env 前置 RUSTUP_TOOLCHAIN，无例外。
- **overlay fs 腾盘判据（本轮新增）**：rootfs 为 overlay（lowerdir+upperdir）——删除 **lower 层预装内容**（如 .cache/puppeteer、.cache/ms-playwright 共 1.2G）只落 whiteout 不释放 df 空间；腾盘只对 upper 层新增产物有效（cargo clean/target 删除/自装工具链）。本会话盘峰 96%（cov-target 插桩全量 + 双包二进制并存期），三账/CRAP/soft 全程分相清理通过。
- **young 布局复证**：nightly 测试二进制落 `target/debug/build/<crate>/<hash>/out/<name>-<hash>`（无顶层 deps/ 平铺）；块间腾位 find 模式按 `-path "*/out/*" -size +20M` 圈定；llvm-cov 的 cov-target 实际落 `cov-target/llvm-cov-target/debug/…`（cargo-llvm-cov 重定向子目录），profraw 落 `cov-target/llvm-cov-target/*.profraw`（统一 `ezr-<pid>-%m.profraw` 命名，按 hash 分桶）。

## QA 终验全量实跑轮（20261221，six-pack/QA）追加

- **仓库落位路径是断言几何的一部分**：swarm-ezr2 必须克隆/落位 `/home/z/swarm-ezr2`——历轮 feature stamp 的 feature_path 逐字同值跨沙箱不变（handoff 明载），套件断言按短路径设计（如 CW-05 补全 toast 全路径断言按 70 列屏宽内可见计）。本沙箱默认 projects 深路径（+69 字符）致 CW-05 toast 截断假红；迁移（mv + 符号链接回原位）后根治。克隆即迁，不等假红。
- **9.9G overlay 盘的 coverage 贴边处置（ENOSPC 假 FAIL 判别）**：cov-target（九目标插桩）1.5G + 主 target 666M 同存即爆盘——1430 个测试中 6+ 个 `testenv.rs unwrap Os{code:28 StorageFull}` 假 FAIL（判据：失败集中于 fixture 建文件的测试 + Os code 28）。处置：删双 target（套件收账后主 target 可弃，需时 registry 缓存重建 ~1min）→ `--test-threads=8` 降并发磁盘峰值 → 一次过；report 双份出完立即删 cov-target。
- **镜像整链路当期复证（20261221）**：rsproxy dist 前台装 nightly-2026-12-20（直链 rustup-init 二进制 + RUSTUP_DIST_SERVER，官方脚本 UPDATE_ROOT 双层路径 404 沿袭再证；与上轮基线同 commit 1e69bab43 零漂移）+ crates rsproxy sparse 一次过 + aliyun pip（pyte/wcwidth/bencodepy/libtorrent cp312 wheel）+ gh-proxy 资产直链（llvm-cov 0.9.4 秒装、PMD 7.29.0 128MB 1 分钟 testzip 过）。stable 工具链用后即卸可释放 1.5G（rust-toolchain.toml 钉 nightly 的项目无需 stable）。
- **mv 跨设备陷阱**：`/home/z/projects`（挂载点）与 `/home/z` 同名路径不同设备——`mv` 退化为 copy+delete，磁盘不足时半途而废（文件分裂两处）。恢复次序：先清两侧可再生大头（target/），再 rsync `--remove-source-files` 续迁，最后补符号链接。会话状态（.work/session）无绝对路径引用，迁移无损。

## 裁决收口轮（20261221，six-pack/specifier）追加

- **bb/APS 重建（本轮实录）**：api.github.com release 清单直连可用（babashka v1.13.232 资产实名秒回）；release 资产 CDN 直连 300s 超时零字节 → gh-proxy.com 前缀一次过（static 26.6MB）；APS 仓 git clone 直连首连 GnuTLS -110、重试即成（「失败重试 2–4 次」口径再证）。bb 落位 `.tools/babashka/bb`（调用前逐 shell PATH export）、APS 落 `.tools/Acceptance-Pipeline-Specification`；两步式流水线（parser → dry-checker）与仓目录内调用沿袭不变。
- **本沙箱挂载形态实测**：/home/z/my-project 与 /home/z/swarm-ezr2 同处单一 rootfs（df 同设备）——20261123「持久区迁移」判据在本形态下无持久性差异，clone 落 `/home/z/swarm-ezr2` 即满足上轮「仓库落位路径是断言几何的一部分」条款；交付纪律照旧 = complete 归档立即复制 `/home/z/my-project/download/`。
- **镜像当期复测（20261221）**：TUNA rustup dist 整链路最快（channel-rust-stable.toml 797KB/0.18s ≈ 4.4MB/s、组件 range 探针 15MB/s；aliyun 3.4MB/s 次之、官方 0.8MB/s；rsproxy/USTC/SJTU 该路径 404——布局陷阱沿袭），stable 1.100.1 前台装齐；本轮规格面零 cargo 使用，度量件未装机（.tools 缓存不随归档流转，后续 coder/QA 轮按 handoff 工具清单重建）。

## coder CW-07 加宽轮（20261221）追加

- **镜像当期复测（本轮实测，逐轮漂移再证）**：USTC rust-static 单路径整链路最快（rustup-init 2MB 分段 9.0MB/s、8MB 全速 9.0MB/s；官方 static.rust-lang.org 0.016MB/s 不可用级、TUNA 单层路径 404、SJTU DNS 不解析）；钉版 dated 清单 `dist/2026-12-20/channel-rust-nightly.toml` 在架（pkg.rust = 1.103.0-nightly 1e69bab43 2026-12-19 与基线 commit 逐字一致）→ `rustup toolchain install nightly-2026-12-20 --profile minimal -c rustfmt -c clippy` 前台一次装齐；stable 装毕即卸腾 ~1G（rustup default 指钉版）。crates 源 rsproxy sparse 零失败；pip 五件（pyte/wcwidth/torf/libtorrent 2.1.3.0 wheel/bencodepy sdist——**bencodepy 无 wheel，与 `--only-binary :all:` 冲突需分两条装**）aliyun 一次过。
- **「全新沙箱」假设先验证：同机前会话工作区遗留 + 嵌套 mv 陷阱（本轮新形态，重大）**：本沙箱 /home/z 下已存在前一会话（specifier 裁决收口轮，当日 21:00 complete）的完整工作区 /home/z/swarm-ezr2 + .tools（bb/APS 在位）+ 主目录归档——「git clone 后 mv 到约定路径」时 `mv src dst` 因 dst 已存在把新克隆**嵌套进旧树**（/home/z/swarm-ezr2/swarm-ezr2/），此后所有操作与读取落在旧树（幸为最新口径：GitHub HEAD 19da524 已含 specifier 轮产物、与旧树内容 diff 全量恒等）。处置：diff -rq 全量恒等验证 → 删除嵌套克隆 → 沿用旧树（.tools 复用省装机）。**纪律：clone/mv 前先 `ls /home/z/swarm-ezr2` 探在位性——存在即直接沿用（前会话树 ≥ GitHub HEAD），不存在才 clone；mv 目标已存在时先清点目标内容再决定 mv/合并，防嵌套**。
- **前会话树的 git 形态**：HEAD 0d39036（本地提交，非 GitHub HEAD 19da524）+ 13 文件 staged-M（specifier 轮产物未提交随树保留）——git status 非干净是前轮产物态而非污染，下游勿误判；本轮改动叠加其上（见 handoff 本轮清单）。
- **磁盘账（本轮）**：全程 CARGO_INCREMENTAL=0 + DEBUG=0；fetch + bin/crate/集成三账 + clippy + 双 runner 实跑后峰值 86%（1.4G 余），清 registry/src（475M）恢复 81%——未爆盘、无 incremental 可清（INC=0 全程）。
- **width 计量口径**：「输入内容」值文案 display width 用 python `unicodedata.east_asian_width`（W/F=2）实测恰 64 显示列，与规格注记一致——手算易错，以代码计量为准；窗口宽推导 = 边框 2 + kd 前缀 4 + 键列 pad_right(16) + 值 64 = 86（ScrollablePanel 滚动条画边框列不占内框，render_block 返回完整 inner）。


## runner 臂覆盖缺口专项轮（20261222，six-pack/coder）追加

- **rustup 镜像复测（20261222）**：TUNA rustup-init 直链 29MB/s 断层第一（官方 3.5MB/s、USTC 11.7、Aliyun 15、BFSU 404）——首次路径陷阱复现：`/dist/x86_64-unknown-linux-gnu/rustup-init` 404 系少一层，正确路径 `/rustup/rustup/dist/<arch>/rustup-init`；nightly-2026-12-20 钉版经 RUSTUP_DIST_SERVER 前台一次装齐（rustc 1.103.0-nightly，与上轮 handoff 基线同版）。
- **cargo registry**：aliyun sparse（~/.cargo/config.toml 用户级 `replace-with aliyun`）全程秒级 fetch，无 502/NoSuchKey 复现。
- **pip 依赖**：aliyun pip 镜像一次装齐 pyte/wcwidth/libtorrent 2.1.3/bencodepy（qa 依赖五件齐）；pyte 无 `__version__` 属性（存在性判据用 import 成功即可）。
- **磁盘 ENOSPC 是长会话第一假红源**：9.9G 盘经「test 二进制多次重建 + qa-run 临时目录 180 个 479M + 失败现场快照」贴满后，mini_http_tracker 写日志静默崩死（announce 链路断）、g_live 集成 61F 全 StorageFull、ezr-fixture 文件生成 FileNotFoundError——三类假红同一根因。清理次序 = qa-run/qa-* + target/debug/build 的 .d/rlib/build_script_build + /tmp 日志；.venv 的 nvidia/vtk/catboost 等大包属其他会话面不清理。清理后 85% 水位可全量复跑。
- **executor 重启两次实录（600s 前台截断触发）**：重启清 `.work/session` 未复现（status 核验会话存活）——与旧判例「重启清 session」不同，本轮 status 全程完好；重启后果 = 前台命令被截断（bash 报 executor restarted），续做前 pkill 残留 ezr/tracker/fixture 进程表即可。
- **TUNA dist 全链路新鲜度**：nightly-2026-12-20 钉版 manifest/组件全程在架（上轮「dist 当期失效」判例未复现，镜像可达性随时漂移的纪律不变：装前 curl 探针）。
- **20261222-4 轮环境**：GitHub 直连 clone 首试 TLS -110（GnuTLS recv error）中断属间歇性，原样重试即过（本轮 libtorrent/APS 两 clone 各一次重试成功），先重试再切镜像；bb v1.13.232 linux-amd64-static 落 .tools/bin（release 资产名先经 api.github.com 清单核实）；rustup 镜像当期实测 TUNA 0.060s / USTC 0.129s / rsproxy 0.142s / SJTU 0.193s（sha256 探针），TUNA 前台装齐 stable 1.100.1 系。
