# 环境经验

## 镜像与工具链（20261218 移植轮实测口径）
- **rustup 走 rsproxy 最快**（RUSTUP_DIST_SERVER/RUSTUP_UPDATE_ROOT = https://rsproxy.cn，
  rustup-init 21MB 全量 1.5s、≈14MB/s）；USTC/TUNA 为备选；镜像新鲜度以实测
  speed_download 为准，历史轮多次复测结论不恒定——换环境先跑 2MB 探测。
- **cargo registry 走 rsproxy-sparse**：`~/.cargo/config.toml` 配
  `registry = "sparse+https://rsproxy.cn/index/"`（TOML 必须逐键换行，
  单行拼接会解析失败——本轮实踩）。直连 crates.io 长时间卡死。
- nightly 无日期钉版（rust-toolchain.toml）跨沙箱漂移：接手先
  `rustup toolchain install nightly --profile minimal --component rustfmt,clippy`
  + `cargo build` 全目标；不稳定特性写法保持在稳定边界内侧。

## 沙箱与进程
- **长构建/长测试分块前台跑**：后台与分离子进程会被回收；长验证用
  `> log 2>&1` 落盘 + tail 轮询，禁用管道下游消费器（SIGPIPE 级联）。
- **9.9G 小盘**：磁盘满先清 target/debug/incremental 与 target 中间产物；
  complete 归档前清构建缓存。
- **沙箱可能中途重置**：阶段产物即时落盘，不依赖内存态续跑。
- cargo test --workspace 不适用于本仓（crates/* 非 workspace 成员，
  dev-deps 报 cannot be tested）——按 crate 分 cwd 跑。

## 上游参照
- qBittorrent release tag 命名是 `release-5.3.1` 不是 `v5.3.1`；
  libtorrent 是 `v2.1.3`。ls-remote 按对应模式过滤再 clone --depth 1。
- GitHub 偶发断连靠重试；raw.githubusercontent 不可用。

## DHT bootstrap（公网污染网络）
- 本网络 DNS/传输被污染：qBt 5.3.1 默认三节点中 `dht.transmissionbt.com:6881`
  与 `router.bt.ouinet.work:6881` 实测可达（回 8/16 节点），
  `dht.libtorrent.org:25401` 不可达；换 bootstrap 前用 UDP find_node 探针
  甄别（解析成功 ≠ 节点活着）。

## 工具显示伪影
- bash 回显会吞控制序列：文件内容核对必须 Read 工具/python 布尔断言，
  看到 `ttp]` 之类残迹先怀疑显示伪影再定案。
- chat 工具 Edit/MultiEdit 存在「报失败但部分应用」陷阱：失败后先 Read
  实况再决定重试与否；含方括号序列的锚点匹配要运行时拼接 + 字节级验证。

## 杂项
- pip 走阿里云镜像；rustup-init 文件名带前导点会报 unknown proxy name；
  harness 的 tracker/seeder 夹具是会话级临时进程，手测前先起夹具。
- **工具输出管道会把 `#[must_use]` 显示成 `#ust_use]`**：输出消毒器把 `[m` 当
  ANSI reset 序列剥离，`#[must_use]` 缺了 `[m` 两字节——曾险些据此「修复」174 处
  完好属性（grep 计数 `must_use` 与 `ust_use` 同值、git diff 为零才证伪）。
  凡「疑似大规模文本损坏」先做三件事：cat -A 看字节、git diff 对 HEAD、
  子串计数两向对照——有其一不合即显示伪影，不动文件。

By coder, 20261218 移植轮二。
