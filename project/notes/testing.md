
## 协议核心 libtorrent 2.1.3 对照审计轮（20261222-3，six-pack/coder）追加

- **BEP-6 choke/reject 方向语义（本轮四缺陷之一）**：reject_request 只能由 **choker** 回给**它收到的** request（lt `send_choke`：写 choke 后逐 reject `m_requests`（入站待决）排除 accept_fast；lt `on_choke`：被 choke 一侧零外发，仅对非 fast 对端本地假定拒绝）——ezr 原实现对自家 outbound 在途请求外发 reject（规格 features/16-04①/qa/16 EF-04①/runner/code 四方一致地钉住该反向，沿 EF-04④ 先例处置：实现翻正 + runner 承载新事实（rejects_seen()==0）+ 判据文本修订登记移交 specifier）。ezr 无 per-request 超时 reaper，被 choke 臂保留 inflight 会卡请求窗口——本地清空（= lt 非 fast 臂语义）为受限对齐；完整 lt fast 语义（保留待显式 reject）需先建 reaper，登记未做面。
- **holepunch 线格式分型定长（本轮四缺陷之一）**：rendezvous/connect 载荷 = 2+addr+2（v4 8B/v6 20B，**无** err 字段），仅 failed 追加 u32 错误码（lt `write_holepunch_msg`：`if (type == hp_message::failed) write_uint32`）——ezr 原实现一律附加 4B 零 err 且 parse 严格 12B，双向失配（ezr 拒收 lt 的 8B rendezvous/connect，静默忽略）；parse 按 lt `on_holepunch` 容忍语义（读足 msg_type+addr_type+端点即成义，尾部忽略；error 缺 4B 码必拒）。
- **peer wire 通用帧长上限的判定面**：lt 无通用帧长上限（仅 piece > block_size → packet_too_large + PEX 500KB 专属），ezr 原 64KiB（REQUEST_BLOCK_LEN*4）上限会误断超大种子 bitfield（>524288 piece，即 ≥8GiB@16KiB piece 形态）——放宽 1MiB（bitfield 容量 ≥800 万 piece）；DoS 面仍是长度前置检查后的有界分配。
- **DHT 节点回应族与 want（BEP-32）**：lt `write_nodes_entries` 无 want 时仅回查询到达协议族的键、want（n4/n6）逐所请族回键；compact_nodes/compact_nodes6 按族过滤（原实现 v6 条目混入 v4 字段破坏 26B 对齐——对端整段丢弃或解析错位）。响应键 omit-empty 语义保持。
- **「规格钉死与参考实现相反」的处置沿例**：本轮第 2 例（EF-04① choke→reject）与上轮 EF-04④（未请求 piece 断连）同构——specs/qa 文本与实现一致地偏离 BEP/lt 时，coder 轮 = 实现按参考锚翻正 + runner 判据按实现承载改写 + 规格文本修订登记移交 specifier（handoff 待批），不静默也不偷懒维持错行为。
- **上轮错误经验的判别与修正纪律**：notes 条目引用外部锚时必须给**函数级引用**（本轮翻正时 lt `write_nodes_entry`/`read_node_endpoint` 两个方向函数同看即秒判）——上轮「BEP-5 addr 在前」条目只有结论无锚，错误被 fixtures/测试/notes 三层固化放大；修正条目保持原结构、错判历史在条目内标注（轮次+翻正锚）。

## S 账长期项专项轮（20261222-2，six-pack/coder）追加

- **「单测直调服务内部方法」的运行时盲区**：单测绕过服务主循环直调 on_packet/tick 等纯函数时，主循环自身缺陷（如 LSD pump 阻塞 recv 使 run() 首轮永久卡死、register 永不消费）全部不可见——QA e2e 又被环境限制 S 掉时，产品面可能整体死亡而账面全绿。判别法：凡有 std::thread::spawn 服务主循环的模块，至少一条单测要「真启动句柄 + 真等帧」（本轮 service_loop_drains_register_and_announces_multicast 形态）。
- **同机同端口多 socket 的投递判别**：多播 = join 该接口的**每个** socket 各得一份（与绑定顺序无关）；单播 = 「最后绑定者得」（ezr 与 fixture 共享 6771 时，BT-MSG 单播落点随双方 bind 顺序漂移）。fixture 侧对策：发送用常驻独立 TX socket（临时端口，应答无歧义）+ 读取线程；候选触发类帧（BT-MSG）走多播承载，绕开单播歧义。
- **自指回环帧污染去重键**：服务 loop 回送自己的宣告帧后若对 src 回应答，应答帧 (ih, src) 与同机成员的真帧同键——去重表先被自指帧占用即压制真帧 60s。处置：自指判定前置到去重之前（自指帧直接丢弃、不进 dedup）；「别对疑似自己的帧回复」在多 fixture 同端口场景不可判定（同机成员 src 相同），只能收侧过滤。
- **时间注入通道的缩放面**：env 缩放（EZR_TIME_SCALE）只作用「周期调度阈值族」（announce/sample/table_refresh/token_rotate 及其派生窗口与让步），超时/重试/限速/轮询节拍不缩放——部分缩放下 token 有效窗若不随 rotate 同步缩放会出现「令牌语义超期」错位；advertised wire 值不缩放（对外契约恒语义值）。判据里 ±2s 采样容差直接复用，断言取「第 1 与第 2 帧间隔」而非「末帧差」（捕获时点竞态）。
- **让步/推迟类状态回填的符号纪律**：把「下次到期」实现为对 last 时间戳的回填时，让步（延长）= 时间戳前移（now + lead）而非后移（now − lead）——后移使 elapsed 立即满足阈值、下轮立即到期（本轮 sample interval=1800 让步缺陷实录；原实现从未被观测因其判据属 ≥900s 不可观测面）。
- **多行 f-string 断言消息的续行符**：`f"..."` 相邻拼接的续行每行行尾都要 `\`，漏一行即 IndentationError（本轮三踩）；断言消息超 runner 400 字符截断——关键字段放最前（frame 计数/端口/config 存在性），长上下文（raw tail）弃用。
- **QA 仪器 env 通道先例扩展**：EZR_QAPROBE（连接事件）之外本轮新增 EZR_LSD_TRACE/EZR_DHT_TRACE（env-gated 落盘帧追踪，默认无 env 零开销零行为变化）——「send 后无响应」类谜题一次仪器运行即归因（本轮靠它区分「没上线/上线未应答/应答未达」三段）。诊断期测试（igmp 大小写、eth0 IP 硬编码）在归因后立即拆除，不留环境耦合断言。
- **compact node 字节序判别**：BEP-5/32 wire 序 = **id(20B) + addr（v4 6B / v6 18B）**（id 在前——lt `write_nodes_entry` 的 `std::copy(n.id)` 先行 + `read_node_endpoint` 先读 20B id，双函数同序；BEP-5 原文同口径）——fixture 注入响应 nodes 线序错即被解析为垃圾节点（如 34.34.34.34:8738），包进虚空并按 XOR 距离呈现 ~50% 概率抖动（ezr self_id 随机）。**20261222-2 轮曾误判为 addr 在前并把产品与 fixtures 一并写错（本轮 notes 旧条目即其固化），20261222-3 轮以 lt 2.1.3 源码逐行翻正并同步 fixture 三处（suite_dht 147/543/284）**；自洽往返单测判别不了线序错误（encode/parse 同错即自洽），金样锚必须取自外部参考实现的函数级引用。
# 测试经验

## cleaner 清理轮（20261220，six-pack/cleaner）追加

- **CRAP 受限近似口径重建登记（历史 crap_calc.py 失传后的重推版）**：lcov `FN:<行>,<符号>` 起始行分域 + 闭包 FN（名含 `{{closure}}`）并入外层、span=[起始行, 下一外层起始行−1]；comp = 1 + 语法决策点（仅计 `if`/`while`/`for`/`loop`，match 臂/`&&`/`||`/`?` 不计——分发核心按分支数膨胀即口径漂移主源）；cov = span 内 DA 行命中比；CRAP=comp²(1−cov)³+comp，actionable=CRAP>6；cfg(test) 测试函数按符号含 `5test`/proptest 剔除。本轮起点重算 actionable=181（ezr 83/crate 98），补 20 测收敛至 169（ezr 81/crate 88）；登记基线 62 与本口径不可直比（脚本失传、决策点集不同），后续轮沿用本口径对比。
- **满载假 FAIL 第三实例入册**：`ezr-fixture` `stall_ms_delays_body_after_headers`（handle.rs「stall 后 body 应继续供数」）整账并发跑偶发 FAIL，隔离复跑 0.80s 绿 + 整账复跑绿——判据沿用本文件既有「双测试二进制并发跑的假 FAIL 判据」条，与 `reconfigure_task_limit_slows_within_burst_window`、`socks5_non_connect_command_replies_07` 同族，后续整账偶发先按判别法处置。
- **度量脚本被管道下游杀死后残留陈旧账**：`python3 calc.py … | head` 触发 SIGPIPE 使脚本死在 json.dump 之前，输出摘要（内存中、已打印）是新值而落盘 json 是旧值——下游读 json 得到与摘要矛盾的旧清单且极难察觉；度量脚本一律 `> 文件` 纯落盘再读文件，与 engineering.md「长验证输出禁管道下游消费器」同根因在度量链路的实例。

## 磁力判重可达性裁决轮（20261220，six-pack/specifier）追加

- **规格「经 UI 入口可达」臂的可达性判定法（模态族）**：规格臂引用主界面入口（命令窗口/按键）时，先核 keys/mod.rs 浮层优先消费链（cmd_open→val_open→meta_open→err_open→dialog→about→pieces→trackers→help，命中即 return）——模态浮层（meta_open 等）激活期间主界面入口不可达，其下游分支（如 meta.rs `magnet_session_active` 会话域判重）是实现护栏而非用户可观测行为；规格修订以「模态阻断断言」（按 A 无响应、命令窗口不可打开）替代「模态下经被阻断入口再触发的臂」，产品代码零改动（D134① v1.7 先例；QA 实测 'a' 无响应 + 代码消费链双证后再定案）。
- **既有 feature 修订的 dry-check 零回归证明**：修订前后各跑 parser+dry-check，并以 `git show HEAD:` 原文跑基线 findings 对照（本轮 17 号 30→25、06 号 29→29、09 号 136→136）——修订零新增 findings 才算干净；对本轮修订步骤命中的配对 findings 逐条人工复核（同构判重臂刻意对称保留、中文分词假阳性保留，aps.md 规则）。

## libtorrent v2.1.x 余量移植轮（20261218 第二轮，six-pack/coder）追加

- **树形 fixture 双层包装坑：bencode dict 构造助手自带 path 键时，外层再包一次键 = 路径翻倍**：file tree 测试夹具把 {"": {length, root}} 文件叶经 v2_file_entry(path, ...) 包装出 {path: leaf}，再放进目录 dict {dir: {path: entry}} 时又包一层，解析出 "name/dir/path/path" 翻倍路径。处置——叶构造与路径包装分离（v2_file_leaf 只造 {"": {...}}，路径键在树结构里显式逐层写）。**判据：嵌套结构（树/表）的测试构造器按「一层一职责」拆分，键包装与叶子内容不混在同一个函数里**。
- **reqwest 假服务端读请求必须循环读到 headers 结束，单次 read 常拿半截请求**：SOAP 测试假路由器一次 read() 就断言 SOAPACTION 头，实际 hyper 分段写入，首读常只有请求行 + 部分头（断言失败 + 连接早关导致 reqwest "error sending request" 双失败）。处置——read_until_headers_end 循环读至 "\r\n\r\n"；断言头名用 to_ascii_lowercase（hyper 头名全小写，"SOAPACTION" 大写匹配必假败）。**判据：HTTP 假服务端 fixture 的「读请求」必须是循环拼接而非单发 read；头名断言大小写不敏感**。
- **定长协议帧长度按「字段和」复核：RFC 6886 map 请求是 10 字节不是 12**：NAT-PMP map 请求初版按记忆写成 12 字节数组（尾部多 2 字节零），与测试期望逐字节对比当场红——RFC 6886 帧字段 = version(1)+opcode(1)+internal port(2)+requested public port(2)+lifetime(4) = 10；响应才是 16（多 result code 2 + epoch 4）。**判据：定长二进制协议先列表逐字段算和再定数组长度，测试的逐字节期望值是最便宜的正确性锚**。
- **handle_peer_msg 这类宽签名测试调用点的参数增补：解析式批量补参而不是正则替换**：签名加一个参数后 24 个测试调用点全红；调用点以「最后一个顶层参数为 upload_paused 的 false/true」为特征，正则跨行匹配括号配平易碎。处置——python 扫描 handle_peer_msg( 的括号配平区间，剥尾逗号取末参字符串 == false/true 判定调用点，插 `&mut None`；定义点（before 以 fn 结尾 / 体以 conn_id: usize, 开头）跳过。**判据：宽签名函数加参后，用「括号配平 + 尾参识别」的解析式补参脚本，先小样本验证再全量跑；正则一次都不靠谱**。

## PTY 探针复测纪律：registry 预清、AddBt 双 Enter、overlay 吞键归因、shutdown_timeout 语义
- **registry 必须预清**：registry.json 跨进程持久化（shutdown 落盘、启动恢复）。上轮探针创建的任务会在下轮启动时恢复为 Downloading，再走添加流程触发「该链接的任务已存在」错误窗口（err_open），错误窗口内 q 语义 = 关窗不退出——探针表现为「按 q 不退出」假象。跑前 `rm ~/.ezr/state/registry.json` 或用独立 EZR_HOME。
- **添加种子文件 = 两次 Enter**：A 开命令窗口 → 输入路径 → Enter（cmd_confirm 解析种子、关命令窗、开 AddBt 对话框）→ 再 Enter（对话框确认建任务、关窗）。只按一次 Enter 时任务未建，任务名出现在 AddBt 对话框的 task_name 静态行——以「UI 缓冲含任务名」判定任务建成是**假阳性**，必须以 registry.json 内容判定。
- **退出链归因法**：stderr 插桩（[LOOP] tick/event arm 时间戳）区分三类现象——tick 持续+event arm 进了但未退出 = overlay 吞键；loop 完全静默 = select 卡死（本轮未发生）；UI 还原序列已发但进程不退 = shutdown 链阻塞（本轮真根因：spawn_blocking 中继卡死 + rt.shutdown_timeout(5s) 语义 = 等待全部 blocking 任务完成，有界但等满）。/proc/<pid>/task/*/comm+wchan+syscall 采样可定位卡点线程（std 线程 hrtimer/recvfrom = DHT/LSD 服务，futex = block_on 主线程）。
- **探针种子合法性**：.torrent 的 pieces 字节数必须 = ceil(length/piece_length)×20，否则元信息解析拒绝、对话框不关，q 被对话框吞——先验种子合法性再怀疑退出路径。

# 测试经验

## PTY 实测滚动交互三坑：宽字空格胞 / 连发不确定步数 / demo 模拟噪声
- **坑 1（字形扫描）**：pyte 单元胞矩阵里宽字右半胞 data 为空串，`cell in "↑↓"` 因
  `"" in "↑↓" == True` 误命中——筛选滚动条箭头必须用 `== "↑"`/`== "↓"` 精确比较；跨列
  文本查找要用「跳过空胞 + 列号映射」的 find，不能对拼接串 find 后直接当列号（宽字
  使列号错位）。
- **坑 2（连发步数不确定）**：按住滚动条箭头 0.25s 再松开，实际步进 1~3 行不等（按压
  步进 + 400ms 首振前的调度抖动），「点击 ↑ 一次后滚轮下滚必到 X」式断言必然flake——
  正解是先把视口**锚定到已知位置**（滚轮反复按向目标端直到锚点行出现），再做单步断言；
  稳定性断言比「松开后画面不再变」，不比绝对位置。
- **坑 3（demo 模拟噪声）**：ezr-demo 的模拟任务每 tick 刷速度/进度，全屏 diff 会被
  无关面板污染——画面签名只裁对话框盒区域（锚点行 ±几行 × 盒列宽），产品端无任务
  时全屏 diff 也会被启动状态条「就绪」过期咬一口，同样适用区域裁剪或启动后先等状态条
  过期。

## proptest 随机种子敏感：f64 守恒类断言写相对容差
- **现象**：`prop_throttle_bucket_step_invariants` 在无任何相关代码改动的情况下突然失败
  （预算守恒 1-ULP 差：`487326933.1084516` vs `487326933.10845166`），复跑又时过时不过。
- **处置**：把 `taken + tokens_after == available` 改为相对容差断言
  `|taken + tokens_after - available| <= |available| * 1e-9`，复跑 3 次稳定绿。
- **根因**：proptest 每次运行随机种子，新增测试会改变进程内用例执行序与 RNG 流，命中
  此前从未抽到的极端输入（`remaining/available ≈ 0.448` 不满足 Sterbenz 引理适用域，
  `clamped - taken` 舍入一轮）；f64 精确相等守恒在极端量级下本就不可满足。回归基线 0F
  结论要意识到属性测试的种子敏感性——新增/删除测试可能"翻转"既有属性测试的命中面。

## BT 路由测试夹具：种子文件走 testenv 唯一目录
- 写 BT 启动路由类单测时，.torrent 夹具用 `crate::model::testenv::uniq_tmp_dir` 建唯一
  目录落盘（并发套件收编时避免路径碰撞），用例结束 `remove_dir_all` 清理；引擎 spy 用
  `EngineHandle::from_sender`（cfg(test) 构造器）替换 `app.engine` 断言收到的 Cmd。

## tokio::fs::File 写后即读必须 flush：write_all Ok ≠ 数据落 OS
- **现象**：BT 引擎 BtDone 即发后，外部立刻读产物文件偶发读到全零（约 1/30 概率），
  单元测试 30 连绿也无法排除。
- **处置**：piece 落盘路径 `seek → write_all → flush().await` 三步全查错，任一失败即
  中断不标记完成（顺带修掉原代码 seek 失败被静默吞掉的隐患）。
- **根因**：tokio 1.53 `File::poll_write` 把数据拷入内部缓冲（上限 2MB）后**立即**返回
  Ok，真正 write 系统调用由 `spawn_mandatory_blocking` 异步执行；官方文档明确 drop 不
  flush。任何"写完马上读/校验/发完成事件"的路径都必须显式 flush。

## tokio::select! 里放非取消安全读循环会丢字节：peer 连接必须读写分离
- **现象**：与真实客户端（libtorrent 流式连发 block）互通时连接必死，错误为
  「消息超长：<随机大数>」（帧错位）；自研一问一答 fixture 下永不复现。
- **处置**：peer_pump 拆 reader/writer 两个任务——reader 独占读半部裸循环 read_msg
  （永不取消），writer 只管出站；writer 退出 drop 写半部并限时 5s 收割 reader。
- **根因**：`read_msg` 内含多段 `read_exact`，被 select! 在"部分已消费"状态取消时，
  已从 socket 读走的字节随 future 一起丢失，下一帧把 piece 载荷当长度前缀。出站消息
  （request/have/interested）与入站流几乎持续并发，碰撞概率极高。教训：**同一条流的
  读循环绝不放进 select!**（channel recv/accept/定时器是取消安全的，read_exact 不是）。

## 同源 fixture 是互操作盲区：piece_len==单块长度的测试种子掩盖拼装缺陷
- **现象**：phase-02 交付时 5685P/0F 全绿，但真实 .torrent（256KB piece = 16 块/piece）
  下载零进度、死循环重取同一批块。
- **处置**：新增 `engine_downloads_multi_block_pieces`（64KB piece = 4 块/piece + 尾块
  部分）先红后绿；互操作夹具（project/harness/）用 torf 造真实规格种子常态化回归。
- **根因**：自研 fixture 的测试种子 piece length 恰等于 REQUEST_BLOCK_LEN（16KB），
  "整 piece 单块到达"的特例路径掩盖了多块拼装缺失。写协议层测试时，**夹具参数要覆盖
  真实世界的常见规格**（piece 256KB 是主流），不要只用等边特例。

## pty 驱动 TUI 的等待循环必须持续 pump，否则会人为冻死被测程序
- **现象**：夹具驱动 ezr 时 UI 永远停在首帧、事件"丢失"，疑似产品 bug；单独诊断时
  一切正常。
- **处置**：等待观察期间每轮 `pty.pump(0.3~0.4)` 再读屏。
- **根因**：ezr 把 `terminal.draw` 与 `app.tick()` 放同一 async 任务——pty 无人读时
  内核缓冲（约 64KB）写满，draw 阻塞即整个 TUI 冻结；引擎等后台任务不受影响（会呈现
  "引擎在跑、UI 不动"的假象）。另外 pty 缓冲写满属于普适问题：任何驱动 TUI 程序的
  脚本（QA harness、互操作夹具）都不得在观察窗内停止读 pty。

## 速度滑窗喂窗的单测写法：回拨 last_speed_tick + 两次 push
- App 速度采样受 `last_speed_tick` 节流（SPEED_TICK=1s）而 `Instant` 不可注入——测试直接
  回拨字段 `app.last_speed_tick -= Duration::from_secs(2)` 再调 `tick_speed_and_session`
  （App 私有字段对 app 模块子树内的测试可见；tick_speed_and_session 为可测性升
  pub(super)，与 sample_conn_speed_display 同例）。
- SpeedWindow 单样本 rate=0（front==back 同一样本），断言非 0 速度需两次 push 不同累计
  值；两次 push 近同时时 dt 被 `.max(0.05)` 钳制、rate 被放大——断言取 `> 0.0` 口径，
  不锚定具体数值。

## 挂载套件自动收编产品源测试：对账按「每挂载套件 +N」计
- 产品源（如 src/app/**）下的 cfg(test) 用例会被挂载同一源文件的套件各自重复运行：
  挂载 app/mod.rs 的 7 个套件（engine_backfill/g_appcore/g_engine/g_supervisor/g_v147/
  ui_backfill/v115）对 app 子树新用例各 +N。全量对账公式：bin ezr +N、7 挂载套件各 +N、
  不挂载该源的套件计数不变；反向纪律：改 app 子树共享源码后这 7 个套件必须重跑，
  只跑 bin ezr 不构成回归口径。

## 双测试二进制并发跑的假 FAIL 判据与重跑口径
- **现象**：一条命令并发跑两个挂载套件（--test A --test B，cargo 并行起两进程）时，
  g_v147 `conns_match_quota_with_unique_ids` 失败（fixture 任务在观察窗内转 Failed，
  错误详情未被断言消息捕获）；该套件单独全量跑 553P/0F，失败用例单测复跑亦绿。
  2026-10-28 复现同族一次：批量串行连跑刚结束重构建后，`engine_conns_quota_exact_and_unique_ids`
  两连败且签名变体（连接视图得 0 行而非预期 4 行），单测 ×3 绿 + 整套件单跑 553P/0F 绿。
- **处置**：按「失败用例单测复跑 + 全套件单独重跑」两步确认，三证齐（仅此一例 FAIL、
  单测复跑绿、全套件单跑绿）判环境性假 FAIL 并修正结果，不追产品根因；重跑一律
  一条命令只带一个 --test。
- **根因**：并发二进制/重构建刚结束的机器负载升高（fixture 均 127.0.0.1:0 临时端口，
  非端口冲突），真实网络栈时序被拉宽，任务在固定观察窗内走入失败路径——与分块验收
  块首竞态同族。断言失败信息宜附 t.error 便于归因（改进建议移交，不越权自行加）。

## pty 复现终端态残留 bug：oracle 用回显数而非退出后 FIONREAD，且 bash 必须当会话首进程
- **现象**：用 pty 复现「q 退出乱码」时，子进程（ezr）退出后测 tty 输入队列
  （FIONREAD）恒得 0——伪绿；而实际用户屏幕上鼠标事件字节被行规程 ECHO 上屏。
- **处置**：oracle 改为统计 master 输出中 `?1006l` 之后出现的鼠标事件字节数（回显数）；
  复现拓扑用 `pty.fork()` + `bash -c '<被测程序>; sleep 3'`（bash 当会话首进程持有
  tty，父进程另在子进程存活时经 /proc/<pid>/fd/0 解析 slave 路径开 fd 防 tty 解绑）。
- **根因**：pty slave 最后一个 fd 关闭（会话首进程退出）时内核冲刷输入队列——直接
  exec 被测程序时它自己就是会话首进程，退出即冲刷，事后 FIONREAD 测不到任何东西；
  真实场景 bash 才是会话首进程，被测程序退出后残留字节仍会被读/回显。pyte 渲染后
  再搜中文 needle（ratatui 逐 cell 绘制时 SGR 序列穿插在字间，原始字节流中连续中文
  未必存在）。

## 引擎级黑名单 e2e 测试：shared 复用 + 轮询断言 + 二次 run 模拟续跑
- 引擎行为测试三件套：fake UDP tracker 返回 `interval=1`（真实 tracker 给 60s，测试内
  等不起二轮 announce）；seeder 用 loop-accept + `Arc<AtomicUsize>` 计数（连接数是黑
  名单门禁的唯一外部可观察量，seeder 会话体独立成 `serve_seeder_session` 供逐连接
  spawn——内层 spawn 捕获引用不 'static，数据要 `Arc<Vec<u8>>` clone 进每个连接）。
- `BtTaskCmd::Disconnect` 由引擎异步消费，发送后**不能立即**断言
  `shared.is_blacklisted`——轮询（20ms 步进 + 截止）等黑名单落位；「暂停→继续仍拒绝」
  用同一 `Arc<EngineShared>` 二次 `spawn(run(...))` 模拟，断言计数不涨 + 收到
  `Evt::BtPeers`（tracker 正常）但无 `BtConns` 非空（连接被拒）。

## issue_requests 需要「全局认领集」时的借用拆分：先算 claimed 再 get_mut
- `issue_requests` 要看全部连接的在飞块（防多 peer 重复请求），又要 `&mut` 目标连接的
  stat——同一 HashMap 不能同时可变/不可变借。拆两阶段：`claimed_blocks(conns, partial)`
  先产出 `HashSet<(u32,u32)>`（借用即还），再 `conns.get_mut(&cid)` 传 `&claimed` 进
  issue。调用点（handle_peer_msg 顶部、on_block 尾部、tick 清扫后逐 cid）都遵循
  「先算集、再取连接」；tick 清扫循环内每个 cid 重算一次（前一 conn 的补发会改变
  claimed）。

## 引擎级 sidecar 生命周期测试的确定性写法：预填 sidecar + 立即 Pause
- 引擎下载速度在 loopback 上不可控（1.5MB 可能亚秒完成），「先等进度再 Pause」会与
  BtDone 竞态。确定性做法：磁盘预写完整内容 + sidecar 预填一半 piece → 引擎启动时
  磁盘校验通过半量 → **立即**发 Pause → 断言 BtStopped 后 sidecar.done_pieces 恰为
  预填量。同型可测「启动即写」（轮询文件存在）与「完成即删」（全量预填秒完成）。
- 断言 sidecar 内容时逐字段核对（version/id/name/save_dir/concurrency/data.trackers/
  piece_length/files/source），防止未来结构漂移静默破坏续传。

## fake seeder 会话必须容忍本端任意协议消息（`Ok(_) => {}` 而非 `_ => return`）
- **现象**：`serve_seeder_session` 用 `_ => return` 兜底——本端连接后先发 bitfield，会话
  立即退出；引擎按候选池退避重连 → 再退出的死循环，e2e 下载测试 30s 超时（旧用例未暴露
  是因为它们只断言连接数不断言下载完成）。
- **处置**：fixture 消息循环只对「关心的请求」响应（Request → 回块），其余 `Ok(_) => {}`
  吞掉，仅 `Err(_) => return`；与 `fake_seeder` 的既有口径一致。
- **根因**：BT 握手后本端必然发 bitfield（有数据时）——「对端只该收 Request」的假设
  不成立；fixture 的消息循环必须按协议现实（对端消息集不可枚举）设计兜底分支。

## 引擎 e2e 的 peer 状态断言用轮询计数（AtomicUsize）而非事件推断
- seeder 连接次数是连接行为的唯一外部可观察量：`counting_seeder`（每 accept 计数 +
  逐连接 spawn 会话）+ `fetch_add` 返回值区分首个/后续会话（flaky fixture：首个会话
  直接 drop 模拟掉线）。断言「重连」= 计数恰为 2 + BtDone；断言「多 peer 并发连接」=
  多 seeder 计数各 ≥1 的轮询等待（deadline 内 sleep 50ms 步进）。
- 退避时序入账：候选重试冷却 5s×2^fails →「断开后重连」e2e 至少 ~12s（首轮 2s announce
  + 连接失败 + 10s 冷却），deadline 给 30s；不要用 5s 级 deadline 测带退避的行为。

## 事件节流后，小负载 e2e 的进度断言必须等到完成后的 tick
- **现象**：引擎逐块事件加 250ms 节流后，`engine_downloads_via_udp_tracker_and_seeder`
  偶发 saw_progress=false——首 announce 的 2s 延迟与 1s tick 节拍对齐，tick 刚刷新
  last_emit，小负载（<250ms 下完）落在节流窗内，BtDone 先于任何 BtProgress 到达；
  负载放大或加探针后时序漂移又通过——典型竞速 flaky。
- **处置**：事件循环不在 BtDone 处 break，继续收到「完成后的 1s tick 必发」的
  BtProgress/BtConns（downloaded=total>0、连接仍在）再退出断言；节流闸门本身用
  纯函数单测钉住（`progress_emit_due` 249ms 拒 / 250ms 放），e2e 不测节流时序。
- **根因**：断言依赖「完成前必有中间事件」的隐含时序假设，而该假设被节流设计
  合法地打破；e2e 断言只锚定设计保证（tick 必发 + 完成事件必达），不锚定实现细节。

## 新旧二进制同工况对照：备份源码 → checkout HEAD → 独立 target-dir 构建 → 恢复
- 速度优化的证据链要有「同 harness 同参数新旧对照」：①先 `cp` 改动文件到
  `.work/tmp/new-src/`（分目录防同名覆盖）；②`git checkout HEAD -- <改动文件>`
  还原旧实现；③`cargo build --release --target-dir .work/tmp/old-target`
  （独立 target-dir，不动现行构建缓存）；④跑同一基准；⑤从备份恢复文件重编。
- 注意：工作树含未提交改动时不要用 `git stash`（会把 harness 等配套改动一起卷走，
  旧二进制跑不了新参数）；只 checkout 明确列出的改动文件。

- libtorrent seeder 限速必须 `handle.set_upload_limit(bytes/s)`：对已建 session
  `apply_settings({"upload_rate_limit": …})` 实测不生效（场景 A 仍跑满 49MB/s），
  两个都设才稳。回环不限速时页缓存全开 ~50MB/s，任何「多 peer 速度」结论都必须在
  seeder 限速口径下取数。
- 多 peer 对照实验的方法纪律：①同机三方（seeder/leecher/ezr 全 127.0.0.1）会触发
  客户端同 IP 去重交互，late seeder 必须绑 127.0.0.2+ 区分 IP；②ezr 进度采样用
  `.ezr` sidecar（引擎 1s tick 落盘的 done_pieces JSON，完成后即删，删除即完成），
  不能用文件大小（BT 预分配 set_len）；③终帧只有完成后状态，定位引擎级卡点要在
  下载中途每 5s 落盘屏幕快照（screens.log）对照 leecher 实时状态
  （handle.status() 的 payload rate）——「0 进度 + 并发 1 指向空 peer」这类结论只能
  从中途快照得出。
- 小盘跑 12 个 hardening 套件必爆盘（每测试二进制 ~200MB × 12 ≈ 2.5G）：全量套件
  编译运行加 `CARGO_PROFILE_TEST_DEBUG=0`（二进制缩到 ~25MB，断言与运行时行为不变，
  仅丢回溯符号），配合 `CARGO_INCREMENTAL=0`；编译用 `--no-run` 分块（crate 级产物
  跨块累计），运行按二进制逐个前台跑、只取 `test result` 行。
- 规格钉定列宽的变更必须同步 feature 文件引用：`04-ui-conns.feature` L128 钉死
  「IP(11)/…内容宽 59 列」，bug10 按操作者指令改为「地址(15)/内容宽 63」——feature
  文件属 specifier 职责未改，QA 复核时以 handoff 登记的偏离为准（操作者指令级偏离）。

## 钦定模板文本的 runner 解析锚点：改模板必须同步三处断言
- `suite_config_template.py` 不内嵌模板——运行时从 `features/01-config-template.feature`
  注释块解析钦定原文：块起点 = 以「specifier v<N.N>）：」结尾的说明行，块终点 = 独立「）」行，
  内容行统一剥 2 空格缩进。改模板（v1.10→v1.11 54→168 行）必须同步：①起点锚版本号
  `specifier v1.10）：` → 新版本；②`len(body)` 断言数字；③键行抽验清单（新增键行加入）。
  陷阱：示例块行数计入块体（`# [[common.proxy]]` 表头行算 1 行，双示例块各 7 行不是 6），
  行数手工推算容易少 2。

- **runner 不可执行期间，钦定原文 ↔ 代码常量会静默漂移**（D91 落地轮实测三重漂移）：
  代码侧模板单测只钉 counts/substrings（键数/行数/取值范围计数/键行存在），不做逐字节；
  cmp 逐字节只在 runner（QA-CT-01）里——runner 未可执行的沿袭期里，v1.51 起的漂移无人
  发现：[http] 键序不同（钦定 = scheduler/min_split 前置，代码 = block_size 前置 + 两键
  后置）、block_size_http 注释停留在 v1.16 文案（下限（1 MB）未随 v1.51 256 KiB 同步）。
  重建口径：以规格内嵌钦定原文为唯一字节权威，**双路径构建互证**（v1.62 原文减三行 vs
  v1.63 原文减注记行，diff 为空才写入）+ tomllib 解析断言（41 键/默认值/键序）+ 尾部单
  换行。钦定文本内嵌的退役注记行（「（v1.63/族A 退役：…）」）是规格编辑器留痕，不是
  模板行——构建时剔除；QA 轮执行 suite_config_template.py 时注意其解析锚点（起点锚
  「specifier v<N.N>）：」行 + 终点「）」行）对 v1.63 修订注的适配。

## QA 套件 write_config 的键路径随三大表重构整体迁移（13 套件 ~57 处）
- runner 写配置一律顶层平铺（`download_slots = 2`），三大表后这些键全部变成「未知键静默
  忽略」→ 用例假绿（回退默认恰好等于期望值时）或假红。迁移清单（v1.17 登记）：
  suite_slots_queue ×9（→[common]）、suite_throttle_proxy ×8（→[common]）、
  suite_persistence_config ×11、suite_named_proxy ×15（proxies_toml 生成器 [[proxies]] →
  [[common.proxy]]）、suite_ui_conns ×3、suite_tui_display ×2、suite_retry_backoff ×2、
  suite_modify_task ×2、suite_config_template ×2、suite_add_task ×1（→[common]）、
  suite_resume_sidecar ×1、suite_integrity_check ×1、harness.py ×1。机械规则：
  标量键写入 = 对应表头行 + 键值行（同一 [表] 段内多键合并）。

## phase-02 交互变更必须同步 QA runner 帮助层：添加任务唯一入口已改命令窗口

- 现象：QA 套件全线假红「添加对话框未打开」——`add_task_via_dialog` 仍按 phase-01
  口径发 A 直接等「添加任务：HTTP(S)」，而 06-cmd-window（phase-02）后 A = 命令窗口
  （标题「请输入命令或链接」），http URL 经 Enter 分流才开 HTTP 框；页脚 chip 同步改名
  「A 添加」→「A 命令」，空态引导文案改「按 A 打开命令窗口添加任务」。
- 处置：harness 新增 `open_add_dialog_via_cmd(app, url)`（A → 命令窗口 → 输 URL →
  Enter → 等对话框），`add_task_via_dialog` 与 23 处直开点全部改走该 helper（ftp 等
  对话框级校验用例 = 先 DUMMY_URL 开框再 bs 清空预填注入）；chip/空态文案断言同步。
- 根因：phase-02 改交互时只改了产品与 feature，runner 帮助层未随动——**交互类需求
  落地时必须把 QA runner 的入口/文案锚点一并过一遍**，否则全套件假红掩盖真回归。
- 注意：tui_display 有两处特殊入口（页脚 chip 点击、Ctrl+C 浮层循环）需按命令窗口
  口径单独改写；`A 添加`→`A 命令` 的全文替换会误伤「按 A 添加下载任务」类空态
  断言（该文案本身也已改），替换后须逐点核对。

## 状态转场窗口注入按键存在丢键/瞬时窗口：断言要落在稳定可观察物上

- 现象（QA-SQ-13）：`wait_for("已失败")` 后立即 `send("r")`，偶发整套重试流程无响应
  （无 toast 无重排队）；加 0.5s settle pump 后 toast 稳定出现，但「等待中」行仍可能
  抓不到——重排队 → 1s tick 授槽 → probe 404 再败，整链 <1.5s，等待中窗口可能短于
  0.1s 轮询粒度（授槽 tick 对齐时 <100ms）。
- 处置：转场后先 `pump(0.4~0.5)` 再注入按键；断言优先落在长驻可观察物（toast 约 4s、
  终态行），瞬时中间态（等待中）断言天然竞态，判读按 testing.md 假 FAIL 口径复跑。
- 根因：pty 驱动与被测端 1s tick 异步，事件循环在状态切换批次内可能吞掉恰逢其时的
  键事件；产品侧行为经单测与手工复验均正确（toast + 重排队语义在）。

## 配置解析语义变更时，单元测试与 runner 同在键路径迁移清单内
- **现象**：bug11 三大表重构后，`tests/hardening_v115.rs` 的 `config_keeps_positive_block_size_http`
  仍断言顶层平铺键 `block_size_http = 2097152` 被保留——旧格式按未知键静默忽略后该键回退
  默认，断言失败（750P/1F）。
- **处置**：改 `[http]` 表形态断言 + 补旧格式回退负对照（顶层键 → DEFAULT，与
  01-persistence-config-12 口径对齐）。
- **根因**：迁移清单只覆盖了 QA runner 的 write_config（~57 处），单元测试里硬编码的
  `Config::from_toml("裸键 = 值")` 形态漏排。改配置解析语义时必须 grep 全部 `tests/` 的
  from_toml 裸键形态（顶层键断言 = 旧格式残留）。
- **runner 对话框预填的清场辅助（v1.38/D62 起）**：HTTP 添加对话框保存目录/URL 字段打开即预填配置链值——runner 一律经 `clear_dir_prefill`/`clear_url_prefill`（harness.py，一次写 64 个 `\x7f` + 单次 0.06s pump，空字段上 bs 为无害 no-op）清空后再输入显式值；留空确认 = 走预填（恰为原「留空走默认」语义）。**清场节奏是时序敏感面**：逐键 0.008s pump 的 64 连发会把对话框停留时间拉长 ~0.5s，曾放大 QA-PC-06 的「worker 重开文件失败」竞态窗口（详见 architecture 同日条目）；一次写整段 + 单 pump 后 3 连跑稳定。**预填字段断言按尾部可见段**：字段超宽左截断显示（`…`+尾部），`assert_in(完整路径)` 必假红——用 `cfg_dir[-16:]` 这类尾部锚。**D44 迁移残留修复**：QA-01-07（坏 URL 现被命令窗口预过滤，对话框级校验可达路径 = 对话框内改写 URL 字段）与 QA-01-17（粘贴前先清 URL 预填，防 300 上限截断拼接）——凡「直开对话框」时代的用例迁移到命令窗口分流后，都要重推一遍「字段预填 + 光标在尾」前提。
- **A/B 归因先核对 runner 与二进制的组合矩阵**：本轮曾把「旧 runner + 新二进制」的失败（预填拼接 → 下载落错目录 → sidecar 找不到）误读为产品回归——stash/pop 序列中 runner 与 binary 的版本组合极易错位；归因前先确认（binary mtime vs 源码 stash 状态、runner 是否含本轮 helper）。对照法同 testing.md 既有「新旧二进制同工况对照」，但必须连同 runner 一起锁版本。
## bug14 轮（specifier）
- 模板改版（v1.13 活跃键值行）的 runner 锚点三处同步：块起点锚 `specifier v1.12）：` → v1.13（len(body)==174 不变）；表声明行断言 `# [common]` → `[common]`；键行抽验 `# <key> = <值>` → `<key> = <值>`；「每条非空行以 # 开头」全注释断言退役，新增 tomllib 解析等价断言（解析值=代码默认逐键）。
- QA-CT-03 行为翻转的 runner 驱动方式变化：从「启动并 pump 画面」改为「启动收退出码 + stderr 后收尸」（损坏配置现期望非零退出）；负向探测单发，不重试。
- TestBackend 探针直读 buffer 比字符串比对可靠：terminal.backend().buffer() 按 (x,y) 取 symbol，可精确定位宽字边界处的渲染结果；别依赖 to_string() 的行形态（含坐标注记，断言锚易错）。

## bug14 轮（coder 实现）
- TestBackend 断言两形态差异：backend().to_string() 会压缩宽字符跳格（「协议」可直接 contains），裸 buffer 遍历（cell by cell push symbol）则宽字后带跳格单元（「协 议」空格形态）——断言宽字完整性用 to_string() 行匹配（套件既有模式），别混用两种形态的期望串。
- QA-PC-04① 语义翻转的 runner 改法：类型不匹配（字符串进数字键）改断言「进程退出 + exit_code!=0 + 报错含『配置文件解析失败』」，用 app.exit_code 轮询（EZR 致命臂在 TUI 之前退出，stderr 直写 PTY 可断言）；语义非法值腿（0/256KB/-1）维持启动+逐键回退断言。
- throttle 套件单调用装不下（TP-02/03 各 ~210s）：`python3 -c` 外部驱动 import 套件类、只调 `_case_05..07` 补跑尾部（原文件零改动），与整跑日志拼对账。
- MT-03（重启应续传）本轮 2 连败与 bug13 登记一致（基线同败、A/B 已证与二进制无关、本轮续传路径零改动）——沿袭已知项，QA 轮 refinement 归属不变。
- demo pty 验证脚本（verify_ezr.py）的表头查找断言隐含列宽假设：N5 查找「下载速度+累计下载」同行在 44 列视口下依赖累计下载单元格（37..45 列）完整可见——bug11 列宽改版（内容 59→86/94）后该单元格被视口右缘裁成「累计下」，查找 not found 连锁 N5b/N10/N11 四项假 FAIL（A/B 对照 max(12)/max(26) 同败已证与 D64 无关）；列宽改版轮必须同步核对 demo 脚本的视口可见性断言（查找锚应选列起点不受 client_w 影响的列，如「地址/下载速度/上传速度」，或放宽滚动次数到 hmax）。
- pyte 是 demo pty 脚本依赖（本沙箱 pip 阿里云镜像装 0.8.2 即可）；跑单场景 `python3 scripts/verify_ezr.py n`（参数=场景字母过滤器），release 二进制先 cargo build --release（增量 18s）。

## bug16 轮（specifier）：binary-only crate 的 spy 探针法与临时测试插桩还原纪律
- 本仓无 lib.rs（binary-only），tests/ 集成测试访问不了内部——行为探针只能做 crate 内
  测试模块（cfg(test)）。
- 探针插桩纪律：改前 `cp` 备份原文件到 `.work/tmp/`；探针测试以 `panic!` 携带诊断载荷
  （命令序列 fmt 列表）主动失败输出证据；跑完 `cp` 还原并 `git diff` 复核零残留。
- spy 引擎命令序列断言模式：`EngineHandle::from_sender(spy_tx)` 替换 app.engine，逐条
  `timeout(recv)` 收集 `Cmd` 的 Debug 串——比逐命令断言更适合「发生了什么」类归因。
- APS dry-check 增量口径：改 feature 前先对 `git show HEAD:` 版本跑 parser+dry-checker
  存基线，改后 diff findings（同类配对增减），套件级增减才是本轮净效应（本轮 08：
  29→28，03：8→8）。

## bug16 轮（coder）：BT 引擎多 seeder 夹具三纪律 + 磁盘满复现
- **互异 peer_id**：多 seeder 夹具每个实例必须用不同 peer_id（serve_seeder_session_as 支持传入）——同 peer_id 会被引擎「单 peer 单连接」去重臂正确断开，tracker 周期 announce 又把候选加回，形成「拨号→dup 断开→重拨」死循环（探针 Closed reason=引擎断开 连锁复现）。
- **0.0.0.0 绑定**：多回环地址（127.0.0.2–4）拨号测多连接时，seeder 必须 bind 0.0.0.0:0（counting_seeder_any）——绑 127.0.0.1 的 listener 不接受 127.0.0.2 目的连接（连接拒绝假象）；沙箱 127/8 全段可连（python 探针实测）。
- **piece 数学**：done 集 × selected_bytes_of_piece 的重算断言要按 piece_length 跨文件边界推演（a=100+b=100、块 64：done{0..3} 全选=200、b 取消后=100=64+36）——别想当然按文件大小直加。
- 磁盘 100% 二次复现（集成目标链接期 Bus error + No space left）：清 target/debug/incremental（3.2G）+ 全程 CARGO_INCREMENTAL=0 再跑 13 目标（累计 ~10 分钟逐目标前台跑，禁 --tests 一把梭）。

## bug17 轮（coder）：会话级单例与生命周期测试纪律
- 会话级 peer_id（OnceLock）使同进程所有引擎共享 peer_id——既有夹具固定 -QX7777- 前缀与自连守卫（peer_id 全等才拒）互不冲突，21 处测试 spec 构造点零改动；新测试断言「跨 run 全等」而非「跨 run 互异」。
- 暂停收口判据轮询 seeder 探针的 close_kind（deadline 10s），断言 `contains("eof") && !contains("reset")`——不要断言具体 io 文案（tokio/std 文案不同且版本可漂移）。
- 自关冷却测试的时序锚：冷却锚定在 **shed 时刻**（last_try 刷新点）而非 grow 时刻——grow 在 shed 后 ~300ms 才发送，断言阈值按 shed→established ≥ 700ms（base=1s tunable）留 300ms 偏斜余量；被收缩候选是唯一非连接候选（同 IP 去重过滤另一在连候选），重拨路径确定。
- 先让连接成熟（sleep 1.5s > base）再收缩：否则旧 last_try 未过期，旧实现也天然带冷却，红测失效。；bug19 轮：回归归因用 git worktree add /tmp <HEAD> + 独立构建跑同一脚本对照（失败集合 HEAD 与工作区完全同形 = 环境预存非本轮回归；比 stash 快且不动工作区，用后 git worktree remove --force）；PTY 验证脚本几何断言随对话框加字段整体平移（trackers 行号 tr_y 每新增一字段行 +1）；焦点表膨胀后 Tab 步进数不稳，改鼠标点击面板聚焦（click → focus_field）更稳

## bug18-coder 轮

- 对话框焦点矩阵变更（新增字段/nfocus 变化）的测试同步面实测清单：①dialog_keys 走焦类测试的 Tab 步进数与终态 focus 断言（每测试单独数步，勿批量替换）；②text_field_at/text_backspace/text_char 的 (kind,focus) 矩阵断言与 proptest 的 is_text/is_bs_field 矩阵（两处独立硬编码，漏一处假绿）；③paste 分发矩阵（dlg_apply_paste 焦点入参）；④mouse 对话框热区测试的 dlg_field_rects/dlg_btn_rects 登记下标；⑤确认链按钮序号（dlg_activate_* match 臂）；⑥挂载套件（hardening_v115 等几何 exact 断言）的 y 平移 = dh 增量/2（居中对话框 y = (H−dh)/2，行号与按钮行 y 同步平移、下拉框锚点 y 随所属行平移）。
- TestBackend 宽字残影新形态：对话框 y 平移后若标题行与底层列表宽字行重叠，buffer 内出现「标题宽字与底层宽字逐格交错」（两套宽字各占奇偶格），to_string 与 buffer 直读都呈现交错串——文本 contains 断言在这种行上不可靠，改用 ASCII 连续子串锚点（如标题里的 "HTTP(S)"）或 ASCII 邻域探针。幂因：ratatui diff 对空符号（宽字右半格）跳过回写，后端缓冲残留前帧字符。
- 压缩口径分工再确认：to_string()（压缩宽字、保文字序列）适合 contains 文本断言；裸 buffer 直读适合几何/单格字符断言，但对宽字第二半格返回空格而非空串——跨宽字的子串匹配只能走 to_string。
- 引擎封禁类 e2e 夹具：探测 peer 常驻 accept 循环 + 行为闭包（Arc<dyn Fn(TcpStream)->Pin<Box<Future>>>），观察面用「轮询 evt_rx 收 Evt::Toast(⛔) + shared.is_blacklisted(ip)」双证据；fake peer 等 Unchoke 的陷阱 = 引擎对同一连接只发一次 Unchoke（am_choking 置位），等多次 Unchoke 的夹具永远凑不齐触发次数——首个 Unchoke 后立即发齐全部违规帧。bad_piece 夹具 = corrupt_seeder（bitfield 全有 + request 应答纯垃圾数据），依赖引擎坏片重下机制自然凑满 3 次。
- 挂载套件对账：src 内 #[cfg(test)] 新增测试会被全部 hardening_* 挂载套件自动收编（每套件 +N 重复计数），总账对账按「bin 增量 × 套件数 + 套件自有增量」复算，勿把收编增量误记为独立新测试。
- 时序 flake 复跑口径沿 bug17 轮：单套件单点 FAIL（v115/v147 各 1 次）原样复跑全绿即判环境性时序，非回归；不要为 flake 放宽断言。

## bug21 轮（coder）：输入字段三类交互的测试口径
- **满容量重启录入（数字封顶字段）**：容量封顶的数字字段（并发 2 位）语义 = 光标在字段末尾且已满时键入数字 → clear+insert（"键入即替换"）；光标在中间位置不重启不插入。单测须同时覆盖：满容量末尾重启、满容量中位不动、非数字拒收；预填值（BT 默认 20 恒满容量）就是触发面——旧实现 insert 容量满静默返回 0，HTTP 默认 4（1 位）未满故仅 BT 显现「并发无法修改」。
- **限速输入规范化三件套缺一不可**：①insert 后全缓冲 canonical 化（二进制单位 + 前导零剥离）；②canonical 完成态对续入 `b/i/s/` 吸收（否则 `512k`→`512 KiB/s` 后补键 `b` 变残渣 `512 KiB/sb`）；③退格不回写规范化（否则删 `/s` 尾缀被立刻补回，永远删不掉）。测试锚点：`512k`→`512 KiB/s`、`512 kb` 逐字符、`1 M`、纯整数原样、退格后不回写。
- **multiline 接缝光标的行为耦合**：合并行光标从「合并行行尾」改「接缝（前一行长度处）」后，行中插入内容的右侧残留字符退格不可达（光标左侧语义）——任何依赖「退格连发清空缓冲」的 PTY 脚本计数语义随之改变；脚本清屏须先 End（`\x1b[F`）归位缓冲末尾再退格（verify_phase2_ui B-TR 实证：旧行尾光标 10 次清空，接缝光标下 `tr1⏎trY2` 行中 Y 右侧的 2 残留 → 先 End 再 12 次退格）。改光标语义 = 全量排查 PTY 脚本的退格清屏流。
- 焦点矩阵变更（HTTP Add 11→10 / Modify 8→7）同步面 = 六处登记点（text_field_at/text_backspace/text_char/mouse ck_i+proxy_i/下拉 Tab 跳焦/nfocus+enter/char 处理器）+ 单测断言 + TestBackend 几何断言（行 y 坐标、按钮 y、下拉锚点 y）+ property 测试字段矩阵；几何断言按新布局重推（对话框高度变 1 行时居中 y 与内部行全变，部分断言因居中取整恰好不变——逐条重推勿抄旧值）。

## bug21 修订轮（specifier）：多轮几何变更后的 QA 用例行对账口径
- 现象：QA-AB-01（78×26/九段布局无限速字段）与 QA-MB-01（78×24/九段）滞留在 v1.38/v1.5
  之前的形态——bug18 轮只改了套件头部「对应规格」行，漏改用例表行；07-add-bt 场景清单
  缺 09/10 两条目（v1.37/v1.38 新增场景未回填清单）。
- 处置：规格几何/字段面变更轮的对账面 = ①feature 场景清单注释逐条与 Scenario 行数核对；
  ②QA 套件「对应规格」行 + 每条涉及几何/字段/焦点的用例行逐一核对（头部同步 ≠ 用例同步）；
  ③APS dry-check 基线 diff 只验步骤形态，验不出「用例行陈述旧几何」——几何数字必须
  人工/rg 扫旧值（74×12/78×26 这类字符串直搜）。
- 附：APS 装机复证——bb v1.13.229 静态包 + APS clone 均 gh-proxy.com 一次过
  （与 bug14/18 轮口径一致）；dry-check findings 增减判读：本轮 6 文件
  （158→163/9→9/86→85/45→45/44→38/29→29），仅 possible-synonym/near-duplicate
  类增减（步骤结构变化净效应），无错误类新增。

## bug21 修订轮（coder）：引擎事件观察环的「先落库后发事件」竞态
- 现象：hardening_v147 三处封禁测试（unknown_message_id / illegal_requests /
  corrupt_seeder）满负载并行跑偶发 FAIL（⛔ toast 可观察），单测过滤恒绿、产品代码未动。
- 根因：引擎 ban 路径 blacklist_add_with 先于 evt_tx.send(Evt::Toast) —— 测试环
  「banned 命中即 break」在负载抖动下先翻转 banned 就退出，toast 事件还在通道里没被
  观察。断言的两个可观察物有先后依赖时，break 条件必须等齐全部条件。
- 处置：观察环改为 `if banned && saw_toast { break; }`（deadline 不变，失败时依然
  跑满 10s 才红）；同类「断言多事件 + 中途 break」的测试环写法一律套用双条件。
- 判读口径：单测过滤绿 + 全套件偶发红 + 产品零改动 = 先查测试观察环与事件顺序，
  不要急着归因产品回归（与既有「挂载套件自动收编对账」条目同族）。

## bug22 轮（coder）：字段行光标列/点击 value_x 公式的「标签宽硬编码」缺陷族
- 现象：BT 添加/修改对话框「下载限速/上传限速」聚焦时终端光标压在最后字符上
  （并发框正常）——用户报「无法用退格删最后字符」。
- 根因：`ui/bt_dialog.rs bt_text_row` 终端光标 x 与点击 value_x 硬编码 `+9`
  （= 标签 7 列 + "> " 2 列），但「下载限速/上传限速」标签 4 个 CJK = **8 显示列**
  （`pad_right(s, 7)` 超宽不截断），实际文本起点 = 行首 + 10 → 光标/点击基准左偏
  1 列。**标签宽 ≤ 7 的行（种子/保存到/并发）恰好不触发**——同函数同公式，缺陷只
  在宽标签行显形，属「公式对参数域假设过窄」族。
- 修法：`label_cols = w(label).max(7)` 动态化（对齐 ui/dialog.rs HTTP 对话框与
  ezr-demo 同位点公式）；回归测试用「自校准矩形」写法——渲染后从 `dlg_field_rects`
  反查聚焦行 rect，断言 `dlg_cursor_screen.x == rect.x + label_cols + 2 + w(value)`，
  勿硬编码整屏坐标（居中取整一变全崩）；点击映射补 value_x + 首字符格/末字符格/
  越尾三判据 + 末尾光标退格删最后字符的行为语义断言。
- 对账纪律：修「产品端 vs demo」同构位点时**先审 demo 是否同款**（本轮 demo
  `bt_text_row` 素来动态计算、零改动）——对账结论与守卫测试同样要落 demo 侧
  （cursor_tests + README 变更记录 + 规范文档规则 bullet），防止「修了 A 侧、
  B 侧将来重引入」。
- 集成收编面按**测试所在模块**分流：bin 测试收编进挂载套件不是全集——
  `app::bt_dialog` 测试收编 7 套件（bug21 修订轮口径），`ui::bt_dialog` 测试
  收编 3 套件（engine_backfill/ui_backfill/v115）；对账算术用「基线 + Σ收编」
  核总数，别套用上一轮的收编套件清单。

## bug23 轮：假 peer 请求日志（反吸血断言）与恢复单测的确定性写法
- **wire 级「没发过某请求」断言 = 假 peer 收集 (index,begin) 到共享 BTreeSet**：
  fake_logging_peer 循环 accept（跨阶段重建连接）+ Request 全量入账 + serve 集合
  控制服务行为；「未重请求恢复块」的断言放在**任务完成之后**（sidecar 移除 = 全部
  请求已发生），不用时间窗内轮询（无法证明「将来也不会发」）。
- partial 形成的确定性信号不存在（BtProgress 只在整 piece 完成时发、partial 块
  无事件）：用「假 peer 服务了 (0,0)」的 served 通道信号 + 1.5s settle 再 Pause；
  断言 sidecar partial 非空本身就是竞态探测器（若 flaky 说明 settle 不足）。
- restore/save 纯函数单测不用网络：restore_sidecar_partial 直接喂
  BtPartialPiece 列表 + 真 PieceMap + open_selected_file_handle；**读盘断言用
  std::fs::read 而不是句柄 read_to_end**（写后句柄 seek 停在 EOF，读回恒空——
  曾据此误判「没写盘」）；「未落盘」断言注意句柄打开即 set_len 预分配（稀疏
  全量零填充），应断言内容全零而非文件为空。
- 私有字段构造绕法：BtPartialBlock.data_b64 私有，引擎测试里构造坏 b64 条目走
  serde_json::from_str 反序列化（derive 的 Deserialize 不受字段私有影响）。
- ezr-demo 的 sel_task() 走过滤视图（selected 下标 ≠ tasks 下标）：demo 交互测试
  打开对话框后用 **d.task_id 回查 tasks 位置**再断言，别假设 selected 与 tasks
  同序（本次 idx=2 打开的是 id=4 的任务）。
- 测试内文件读断言与句柄生命周期：handles.remove(&0) 拿回句柄后原 read_to_end
  方案已废，统一 std::fs::read(path)（写路径 = save_dir/name 平铺）。
- 基于 Instant 的 UI 倒计时断言要**抗秒级漂移**（bug24）：测试进程插入 next_at 与
  渲染函数内部两次 `Instant::now()` 之间可能流逝 ≥1s（test 二进制启动/调度延迟），
  钉具体文案（`下轮 120s`）会随机翻车（实测渲染出 `下轮 119s`）。正确姿势：解析
  「下轮 」后取连续 ASCII 数字段断言**位数 ≥3** + 后随 's' 收尾——既验证「不被
  截断成 '…'」（截断时数字段只有 2 位且无 s），又对任意合法剩余秒数恒真。
- 负载敏感 e2e（真 TCP 桩 + 截止时间）在高负载时段会 2 连败（v147
  engine_conns_quota_exact_and_unique_ids，25s 截止没跑满即断言失败；单跑 0.31s
  即绿）：沿 bug17 轮口径复跑判环境性，但**要先把用例单独跑绿 + 确认改动无接触面**
  再下「非回归」结论；连续复跑仍红时优先怀疑环境负载而非代码。config 键废弃轮
  再证（连续两轮四次 full-run FAIL、单跑绿 ×5 且 0.3s 级）：判法稳定，同用例
  负载敏感实录直接引用，无需每次重查接触面（本轮改动面 parse_speed/CLI 测试
  与连接视图 quota 零交集）。
- **废弃类口径变更的测试翻转面三件套**：删单位/改语义类变更（如 SPEED_UNITS
  移除旧写法）不能只翻单元断言——①rg 全 src 找旧形态引用（**property_tests.rs
  在 bin 目标内**，全量 bin 跑才暴露）；②proptest 生成器里的单位枚举表与派生
  断言（`{n} KB == n*1000` 型）同翻；③CLI 路径补实机探针（构建后直接跑
  `--max-speed "2 MB/s"` 验报错退出 + 文案）。实测：单元翻转后 proptest 2 例
  立即红，漏翻即交付缺口；兼容旧行为的 fixture 字符串（如已退役键的无关值）
  不在翻转面内，键已废弃时值串不参与解析。
- **标志列轮 coder：ezr-demo 文档计数登记以源码实测为准**：demo 帮助行数在
  规范文档 §6.6 登记 68 行，历轮条目增量（v1.35–bug24 各轮加条目）从未同步
  计数，源码 `help_lines().len()` 实测基线实为 76——计数类登记（行数/条目数/
  列宽合计）直接以源码常量或运行时实测回填，测试断言同步钉实测值；同步轮
  顺序 = 先实测 → 再写 docs/README → 断言钉同一实测值，避免「文档钉旧登记、
  测试钉猜测」双源漂移。另：demo 渲染测试选任务必须走 `filtered()` 视图
  （`selected` 是过滤后下标，raw `tasks.position` 与其错位——bug23 轮既有
  条目「selected 下标 ≠ tasks 下标」的渲染测试面同型，复证实例 = position
  选中的 Seeding BT 任务不在「正在下载」页签渲染出 0/y 空态）。

## 标志列轮 coder 续：QA runner 执行层同步（2026-11-04）

- **runner 同步欠账的三层形态盘点**：①断言落后于规格版本（TD-19 帮助 44 行旧口径，实际内容
  经 v1.34/v1.36/v1.42/v1.44 四轮涨到 80 行、八组→十二组）；②语义退役未翻转（TD-07 仍断言
  T 循环页签，而 phase-02 v1.9/FR-02-31 已把 T/t 改 trackers 弹窗门控键——runner 假红）；
  ③既定形态注记缺失（UC-08 的「BT 判据由单测锁 + QA 会话覆盖、runner 维持 HTTP 驱动」注记
  先例见 v1.36/37/38 同步注，新判据轮照此登记即可，HTTP 断言零改动）。
- **滚动收集步数公式**：内容 L 行、可视 V 行、PgDn 步长 8 → 收集步数 = ⌈(L−V)/8⌉ + 冗余
  （80−20=60 → 8 步，取 10 冗余）。内容行数每轮上涨时旧步数静默漏读——但组标题断言落在
  文本尾部会假 FAIL 而非假绿，恰是暴露点；改步数时同步核对新组标题列表（本次 8→12 组，
  补【字段值弹窗】【命令窗口（A）】【BT 对话框（添加/修改：BT）】【trackers 弹窗（T）】，
  逐字取 help.rs sec() 调用清单，勿凭 QA 文档转写）。
- **环境 FAIL 归因三连口径**：复跑×3 判 flake → HEAD worktree 对照同形判环境预存 → 不放宽
  断言只登记。本轮实测：TD-23（下拉展开期点按时序）工作区 F 3/3 + HEAD F 2/2；UC-07/17/18
  （校验码填入链：下拉 ↓×4 选 SHA-256 + Tab + 输码在本沙箱 pty 时序下不生效，详情无校验行）
  UC-07 工作区 F 3/3 + HEAD F 1/1——四例全部环境预存，与本轮 runner 注记/断言改动零交集。
- **HEAD worktree 对照操作细节**：`git worktree add /tmp/<name> HEAD` + 独立 target 构建
  （~2min）+ 同一 runner 单用例直调（`s._case_XX()`）；`worktree remove --force` 必须在
  主仓库目录执行（在 worktree 内执行报 not a working tree）；worktree 内 harness 的
  EZR_BIN 相对路径自解析到 worktree 内二进制，无需改代码。
- **pyte 环境重建**：runner 依赖 pyte（pty 画面捕获），沙箱重置后 `pip3 install pyte`
  即可（无 __version__ 属性，验证用 Screen 实例化探针）。
- **延迟代理基准实验口径（.work/tmp/lan/lan_bench.py + proxy_delay.py）**：`--workdir` 必须绝对
  路径（相对路径经 pty chdir 后 torrent 失效 →「无法读取种子文件」错误弹窗，与
  bench_multipeer `--ezr-bin` 同坑族）；only-static tracker 模式下 seeder 也会收到代理 peer
  地址并经代理自拨自己，产生「c2s 握手已发、s2c 永不回复」的假 hung 连接——用握手载荷
  peer_id 前缀区分（-EZ2000- = ezr，-LT2110- = libtorrent seeder 自连），勿误判 ezr 握手
  缺陷；outstanding 计数必须合并两方向（c2s.req − s2c.block − c2s.cancel），单方向流上
  恒为负值；libtorrent 对照组在飞深度 ~440（3s 排队时间语义），ezr 优化前后 64 → 514+ 是
  管线优化生效的直接证据；EMA 速率驱动的动态深度单测断言用区间（如 470..=480）不钉值
  （Instant 计时漂移 ±1）；管线目标 > visits×requests_per_piece 时首拍不满、靠逐块
  refill 1:1 补满（每拍每 piece 再发 4 个未请求块），小种子几次到达内收敛，属预期。
- **负载敏感 flake 复验沿例**：v147 `engine_conns_quota_exact_and_unique_ids` 本轮 full-run
  FAIL（left: 0 = 连接窗口内未建立）单跑即刻绿，改动无接触面（失败形态是少连接非多连接，
  与管线/重拨改动方向相反），沿 notes 既有非回归口径登记。

## 速度追查第二轮（2026-11-06）
- **slow-start 起步深度改变了假 peer 测试的可达性前提**：管线目标初值 64→4
  （libtorrent 成员初始化口径）后，「假 peer 只服务单一指定块」的旧形态会死锁——首访
  piece 由 jitter 随机决定，单块 serve 集大概率永远等不到请求；改法 = serve 集 = 全块
  减去目标 piece 的其余块（目标 piece 永不完整 → done 不含它是确定性断言），partial
  断言按 piece 定位（`iter().find(|p| p.piece == 0)`）而非下标/全集计数；推论：任何
  「假 peer 部分服务」测试在 slow-start 语义下都必须保证目标块之前的请求链能被喂饱。
- **负载敏感 flake 两例沿例（失败形态与改动方向相反）**：`pause_persists_partial…`
  全量首跑 FAIL（假 peer 15s 窗口未等到块）实为初值 64→4 的真回归，serve 集改造后
  连续全绿；`periodic_flush_writes_sidecar_mid_download`（HTTP 206 滴流，v147 套件）
  FAIL 属已登记负载敏感家族——BT 轮改动不可能影响 HTTP 下载状态迁移，单跑即刻绿、
  全量复跑绿，沿非回归口径继续观察。
- **bench_multipeer 结果判读口径**：s1l1（竞享 seeder）修复后 ezr 稳态吃满 seeder
  上限且为中继（lt leecher 显示 >2.5MB/s 的瞬时值 = 从 ezr 拉取），均速包含 ~14s
  第三方拓扑启动段；判定修复有效看三件：死区消失（curve 无 60s 零增长段）、
  均速接近 payload/(seeder 上限理论时停 + 启动段)、s1l0 对照无回归。

## bug25 轮：EMA 收敛显示断言取值、载体改判断言翻转面、demo PTY 基线对照归因
- **EMA 收敛显示断言**：SmoothedSpeed push 30 次收敛 99.9% 仍可能跨档回退显示
  （1024 seed → 1023.998 → `{:.0}` = "1024 B/s"，KiB 档断言假红）——显示档位断言
  seed 取档位中段值（1100 → 稳落 KiB 档 "1 KiB/s"）+ push ≥60 次（0.8^60 ≈ 1.5e-6）。
- **载体改判（toast→错误窗口）断言翻转面**：err_open/err_msg 正断言 + toast 不再承载
  该文案；「toast 为空」断言须用 assert_ne（同轮早前的成功 toast 仍在槽位，is_none
  假红）；对话框保持打开断言保留（错误窗口 z 序在对话框之上，keys/mouse err_open
  先于 dialog 消费）。
- **demo PTY 场景预存 FAIL 归因**：`git stash push -- <目录> → 跑基线 → pop` 对照——
  基线同败 = 环境预存非回归（verify_ezr.py 场景 R1-1 基本添加亦败，同
  verify_phase2_ui.py A 段沙箱预存同形）；stash 带 pathspec 不触 .work/ 未跟踪状态。

## cleaner 轮（2026-11-05）：挂载套件 ±N 对账与 quota flake 间歇态确认
- **挂载套件对账双向适用**：src `#[cfg(test)]` 测试的增删在包含该模块的每个集成套件
  同步反映——本轮 bt.rs 删 2 个窗口守护测试 → engine_backfill/g_appcore/g_engine/
  g_supervisor/ui_backfill/v115 六套件各 **-2**；bt_dialog.rs 追加 5 + app/mod.rs
  追加 2 → 同六套件各 **+7**。对账 = 每套件前后计数差必须与改动面精确吻合，差值即
  隐性丢失/意外收编信号。
- **g_v147 quota flake 间歇态**：`engine_conns_quota_exact_and_unique_ids` 本轮 4 次
  全量跑 2 次 FAIL（701P/1F、708P/1F）+ 1 次全量绿 + 单跑恒绿（3 连）——比上轮
  "1 次复现"更频但仍符合单跑绿沿例口径；与改动面（UI 展示层/对话框报错/App.windows
  死状态）零接触面，2 核调度压力敏感。沿袭登记不阻断。
- **只写不读字段的守护测试随守护对象退役**：删除死状态字段时，专测"不该发生行为"
  的守护测试（`bt_progress_does_not_feed_speed_window` 等）随字段一并删除，改名类
  测试（`progress_seeds_window_and_updates_task_view` → `progress_updates_task_view`）
  同步去掉名称与断言中的窗口语义——改名不改变断言覆盖面。

architect 轮（2026-11-06）：proptest 断言消息**内联捕获 {var} 在 prop_assert! 与 prop_assert_eq! 全系编译失败**（error: there is no argument named）——两宏都经 concat 展开格式串，rust.md「prop_assert_eq! 不能隐式捕获」条款实证扩展到 prop_assert!；一律显式位置参数（"msg {} {}", var）。属性测试揭穿测试侧错误断言的判别法：proptest 自动 shrink 给出最小失败输入直接指认过界断言（逐 piece 守恒假不变量 88B 未选文件/pl=1、selected 零区间假不变量 362B 未选文件），先读实现源码核对真实契约再改断言——本轮 2 轮揭穿全是测试错、实现对，**实现零改动**；属性红 ≠ 产品回归，先归因断言侧。属性测试收敛后并入 cargo test --bins 的计数对账（925→928，+3 属性随主 bin 计数），独立命令口径不变（cargo test property_tests::）。clippy::needless_range_loop 在「下标要传参 + 元素要用」双需求场景（pieces_of_file(i)/files[i]）改 `for (i, f) in files.iter().enumerate()`，不要回退索引循环。
QA 轮（2026-11-06）：对话框焦点几何漂移的探针实证法——添加对话框打开焦点恒 URL0、Tab 序 URL0→保存到1→并发2→下载限速3→校验4→校验码5→代理6→按钮行，v1.39/v1.40 上传限速字段退役后下载限速前移一档（从保存到起 Tab×2、从打开起 Tab×3），runner 仍按旧几何 tab×3 即越位到校验字段，断言落错字段（「键入 500k 应规范化」假红）与提交失败（enter 未落立即下载）是同一根因的两种显形；判定用哨兵字符串探针（每 tab 后键入唯一标记读屏落位）比静态读源码/数注释可靠，修复=重推现行几何+落位后 clear 预填再键入；fixture `cd=` 查询参数 = Content-Disposition filename 覆盖（namegen::derive_name 优先级 1），落盘名 ≠ URL 末段——runner 的完成观测路径必须与 cd= 值严格一致（tp10.bin ≠ cd=tp10 落盘的 tp10，任务早已完成但观测路径永不出现 → 「90s 未完成」假红）。前台 10min 上限的套件内过滤机制推广：QA_TP_ONLY 先例复制为 QA_AT_ONLY（Suite.run() 读环境变量过滤 _case_NN，缺省全量、结果仅含所跑用例、汇总由调用方合并各批），修复后只需复跑失败用例（QA_TP_ONLY=9 / QA_AT_ONLY=20 单用例秒级-分钟级）。llvm-cov 沙箱工件挥发对策：cargo-llvm-cov 跑完 deps/.fingerprint 可能被清（profraw 残留）→ 手工管线替代：RUSTFLAGS=-C instrument-coverage cargo test --bin ezr --no-run --target-dir <临时> → 测试二进制在 build/<hash>/out/ 下 → LLVM_PROFILE_FILE=... 跑二进制 --skip property_tests（engineering:53 属性测试不进覆盖率命令）→ llvm-profdata merge -sparse → llvm-cov report <bin> --instr-profile=... --show-functions --sources <src>；每函数多实例化行，取无泛型后缀的主实例化行（泛型变体 100% 是噪声）；CRAP 复算 cov 用 region 列（covered/total），comp 沿登记口径。DRY 基线口径失传的 A/B 恒等判法：历史「N 文件 M clones」文件集未随归档留存时，穷举重构不可靠 → 改扫全生产源码并做工作区 vs git archive HEAD 双扫描，clone 集逐位置 diff=0 即证本轮改动不增不减（无恶化无需复现历史口径），新口径数字与口径差异记 handoff。

复验轮（2026-11-06，操作者指令「遗留受限项再验证，有问题则修复，没问题则移除」）：

## 测试 stub 不读请求先写响应 = 「unexpected message」假 FAIL 家族真根因
- **现象**：hardening_g_v147 quota 双用例间歇 left:0（连接视图全程 0 行、烧满 deadline）；
  此前历轮按「2 核调度压力敏感」登记沿例，复跑判据三证齐。
- **定位**：采样循环临时探针（打印全部 Evt）——失败运行全程**仅一个 Evt::Failed**
  （`received unexpected message from connection`）随后死寂：探测秒败 → Transient →
  无 worker 行。stub_206_trickle / stub_200_norange_slow（同文件 8 stub 中仅此 2 个）
  accept 后**不读请求头立即写响应**；loopback 通常侥幸，调度抖动时 hyper 在请求发送
  中途收到响应即协议态错乱。负载越重抖动越大——「压力敏感」只是表层。
- **处置**：两 stub 补 BufReader 读头循环（同文件 stub_nocl_trickle/range_recorder 本就
  正确——同批手笔漏网两处）；quota 采样窗加宽（起步 150→300ms、单事件 400→800ms）。
  修复前定向压测 ~1/6 失败率（复现 3 次全抓到 Failed 实证）→ 修复后 15 连绿 +
  全套件 709P ×2。
- **教训**：write-before-read 是 HTTP fixture 的协议级违约，任何手写 stub 必须先读完
  请求头再响应；「间歇性环境 FAIL」家族在归因环境前值得先用事件探针抓全程事件流，
  单事件 + 死寂形态直指任务早夭而非调度延迟。

## 定宽单读断言改轮询判据（sidecar 中途落盘）
- periodic_flush_writes_sidecar_mid_download 固定 4.6s 睡眠后单读 sidecar：滴流节奏 ×
  2 核负载下首次 flush 可晚至 10s+（复验实测 10.4s 样本——旧口径必挂）。
- 改最长 20s 轮询（flush 周期 2s，≈10 倍余量），判据语义不变（中途落盘本身即判据），
  flush_sidecar→() 突变体仍被超时杀伤；3 连绿。

## 同路径多实例任务必须 cd= 专名隔离（FR-01-26 接续臂边界）
- QA-RS-06 三重根因实锤（屏面转储定位）：①5 个占槽任务同 URL 路径仅查询参数互异 →
  前一任务周期 sidecar（2s）落盘后，后续添加命中 dialogs.rs:244 接续臂
  （Sidecar::load(dir/推导名) 按路径基、无「活任务占用」守卫）复用同名 → 两活任务
  共享 dl 文件互踩 → 一方 fatal「不自动重试 · 0 B」→ 槽位释放 → 排队前进 →
  「排队第」判据失真；②3MB@100KB/s=30s < 降速沙箱 6 次对话框添加的 setup 窗口 →
  持有者提前完成、槽位全空、第 6 任务直接下载无排队（屏面实证「已完成 (7)」）；
  ③恢复初期 End 注入吞键（QA-SQ-13 同源）。
- **处置**：①持有者 `cd=rs06-h{i}.bin`（derive_name 优先级 1 = Content-Disposition）
  专名隔离，彻底绕开接续边界——产品侧缺口（FR-01-22 兜底不覆盖并发写 sidecar）移交
  specifier，不越权热修（FR-01-26 v1.28 明文「不按 FR-01-02 追加序号」）；②体量改
  5MB@60KB/s ≈ 83s 覆盖 setup 窗口（kill9 即止无收尾成本）；③End settle + 有界重注。
  修复前 ~1/3 失败率 → 修复后 5 连绿且耗时稳定 20.7s。
- **教训**：e2e 多任务编排的夹具体量/速度必须按「降速沙箱 setup 耗时」预算，不是按
  正常机速；同路径多实例是 FR-01-26 接续臂的显式危险区，runner 一律 cd= 专名。

## 断言锚从瞬时中间态迁到长驻可观察物（SQ-13 复验落地）
- QA-SQ-13 原断言 `wait_for("等待中") or wait_for("下载中")`——「等待中」窗口可 <100ms
  （授槽 tick 对齐），天然竞态。改锚 requeue_failed 专有 toast「↻ 手动重试（等待中）」
  （≈4s 长驻）+ 再探回「已失败」（全链走通证据）；3×15P/0F。

## 工具链补记（复验轮）
- rustup 分发镜像与 crates 下载镜像**分开选型**：rustup 走 TUNA（manifest 实测
  3.08MB/s 最快），cargo registry 走 rsproxy sparse——TUNA sparse index 的 config.json
  `dl` 仍指向官方 static.crates.io（慢且可停滞，195/285 crate 后零进展）；rsproxy
  index+dl 一体，285 crate 2min 拉齐。
- 沙箱后台进程随 Bash 调用结束被回收（setsid/nohup 皆不保）：cargo 构建一律前台
  timeout 分块 + 增量缓存续跑；clippy `--force-warn` 不是 cargo 侧参数，crate 级 allow
  需 `RUSTFLAGS="--force-warn clippy::cognitive_complexity"` 压制。

## 规格改判轮的测试前提翻转面（v1.45+v1.46 实录）
- **现象**：实现 v1.46 改道臂后三个既有测试转红——`invalidated_resets_and_toasts`（g_engine）、`unknown_size_resume_invalidates_not_transient_fail` 与 `inconsistent_block_count_invalidates_even_when_size_matches`（g_v147）。共同前提 = 「添加时点带异名 sidecar → 一致性不符 → 原地作废 + streak +1」，该前提恰是 v1.46 废弃的路径基孤儿臂旧行为。
- **处置**：①g_engine 拆双测——原测改「自有臂」口径（add 后手动 `resume_orphan = false` 模拟已收编/注册表恢复态，断言作废 toast 不变）；新增 `orphan_adopt_mismatch_redirects_silently_and_preserves_sidecar`（断言改名 f.bin.1 + Queued + 无作废 toast + sidecar 仍在盘）。②v147 两测试保留突变体守卫价值但断言翻转：突变体（>→>=、&&→||）失效形态从「误接续」变「不致改道/暂态失败」，断言改 `name == "f.bin.1"` + `state != Failed`。
- **根因**：载体/行为改判轮（toast→错误窗口、原地作废→序号改道一类）的测试翻转面判定法沿 bug25 轮口径扩展——先 rg 全部以「旧行为可观察物」为断言的测试（streak>=1、作废 toast、is_none 类），按「该测试场景在新规格下属哪一臂」逐个改写；突变体守卫的断言方向随行为翻转，守卫点本身（被守护的代码行）不变。
- **bug26 轮（限速不生效）验证法四件**：①pty 真机 e2e 三坑——ezr 预分配目标文件 set_len 后 size 恒等于 total（文件大小不能当进度判据，用 TUI 屏百分比/做种态）；`wait_for("命令窗口")` 只匹配空列表占位符文案，列表非空时改锚「EZR Downloader」标题；EzrPty.send_key 的 "Backspace" 会把字面 8 字符敲进字段，真退格须 `os.write(fd, b"\x7f")` 且退格次数按预填长度清场（单次退格清不空 "2 MiB/s" → 残串拼新输入 → 非法 toast 假象）。②fast mock + 限速下事件间隔不可钉死：回环缓冲聚合使 chunk 从 8KB 长到百 KB 级，单次 acquire 可 >2s 无 Progress 事件——限速断言的事件窗按「限速值 × 最大 chunk」预算（30s）+ 总 deadline 兜底，别用固定 2s（会误判挂起）。③Throttle 隔离单测过 ≠ 集成通：集成挂起先二分「acquire 前 vs 完成」插桩定位，别急着改桶实现（本轮隔离测 4.74s 精确限速、集成"卡死"实为测试窗太窄）。④断言下限取 ≥ 理论时长 × 0.85（如 512KiB@100KB/s 应 ≥4.5s），上限靠总 deadline；速度峰值采样 ≈ 限速值 ± 突发窗为生效证据（512 限速实测峰值 487-497）。
- **bug26 轮根因与修复**：任务级限速"不起作用"的实锚 = CLI 添加路径漏接 config 任务级默认（add_cli_task 不设 t.max_download_speed → 0=不限）——「新建任务的默认值」类规格（FR-02-29）的接线核对法 = rg 全部任务创建路径（dlg_finish_add/dlg_confirm_add_bt/add_cli_task）逐个验证默认值落位，对话框路径全对 ≠ 全路径对。附带 harness 修复：bench_multipeer.py config 模板 `ttp]` 缺 `[`（TOML 语法损坏，try_load 报错退出——上一轮终端伪影经验此处真损坏，boolean 探针判别法再次必要）。

**bug27 轮（2026-11-07，coder）**：判重口径翻转的测试翻转面三件——①旧口径测试按名翻转而非删除（finish_add_different_dir_is_not_duplicate → _is_duplicate，断言整体反向 + 消息注明新规格依据），保留同 URL 异目录这条边界线的测试覆盖连续性；②同 URL 二次添加类测试（cli_add_dedupes_duplicate_names 同 URL 两连加）在新口径下语义变化，改异 URL 同推导名保全「名字去重」语义、另立同 URL 拒绝测试——翻转时先问「这条测试原本守的是哪个不变式」，不变式仍成立的换数据、不成立的才翻转断言；③盘点 blast radius 的机械法：rg add_cli_task 调用点 → 按所属测试函数聚合 → 只有多次调用同测试的才可能受判重收紧影响（本轮 30+ 调用点仅 1 个多调用函数且异 URL，零集成翻转）。小盘跑法复用：逐目标 --no-run + touch 强制重链（cargo 判 fresh 不重建被手删的二进制）+ 测试输出落 /tmp 日志文件再 rg（管道 tail 在 timeout 截断下丢输出的假象坑）+ 磁盘 99% 链接 Bus error 先删 target/debug/incremental（2.6G，CARGO_INCREMENTAL=0 下纯死重）。

## bug27 清理轮（2026-11-07）：llvm-cov 收尾花括号幻影行与判重错误臂补测
- **llvm-cov lcov 的 if-let 收尾 `}` 行是幻影未覆盖行**：if-let 臂体为单条赋值/表达式时，
  LLVM 区域计数器终止于臂体行，臂的收尾 `}` 行 DA=0——臂实测已执行（toast 断言通过）但该行
  恒报未覆盖。判据：`}` 行且其所在 if-let 的臂体行已覆盖 → 幻影，不计入真实缺口；覆盖率
  口径里这类行不可归零，CRAP 受限近似按「可达臂全绿 + 幻影行登记」收口，不为凑 cov=1.0
  硬造测试。
- **CRAP 受限近似口径（bin 套件 llvm-cov + 语法决策点代 comp）**：comp=if/loop/match/&&/||/? 计数+1，
  cov=函数行覆盖；comp≤6 是拆分门槛（comp≥7 覆盖率再高也过不了 6）。函数级归属沿 rust.md
  闭包共享行区间取极值纪律。本轮批次函数实测：dlg_finish_add 拆分后 comp 12→5、
  dlg_confirm_add_bt comp=6 cov=0.947（残余 = 3 行幻影 `}`）→ CRAP≈6.005 属幻影噪音级，
  登记不硬凑。
- **纯追加 4 测（bug27 判重错误臂与 BT 边界）**：confirm_add_rejects_corrupt_torrent_file
  （可读非 bencode → 解析失败 toast 臂）、confirm_add_rejects_unsupported_tracker_protocol
  （ftp:// tracker 拒绝臂）、confirm_add_bt_paused_announces_paused_toast（BT 暂停添加 toast 臂 +
  无对话框确认空操作）、confirm_add_bt_empty_selection_rejected（空选守卫臂）。挂载对账：
  bin 945→949、7 挂载套件各 +4（845→849 等），差值即对账信号。
- ui_backfill `graceful_close_sends_fin_then_force_closes_after_grace` 全量中 FAIL、单测复跑
  0.20s 绿、全套件单跑 879P/0F 绿——三证齐判时序 flake（第 4 例，同族判据沿用）；本轮改动
  面与 bt::engine 零接触佐证非回归。

## architect 轮（2026-11-07）：Dialog 字面量收编等价口径与限速往返属性的 2^53 域
- **Dialog 测试字面量 → testutil::dialog 收编的逐字段等价口径**：`TextInput::set(x)` ≡
  `with_value(x)`（value + cursor_end 同语义）；工厂默认 `ck_type/ck_sel = 4` 与测试口径
  `CK_NONE = 0` 不同，收编时**必须显式覆写这两个字段**；bt_follow/conns_edited 等其余默认
  与字面量逐字段核对一致。收编形态：本地 `add_dlg(url, dir)` 助手（差分点参数化）+
  `d.url.set(...)`，8 处字面量全收编（判据：字面量与工厂差集 ≤ 2 个语义字段即值得收编，
  差集更大时字面量自文档更优）。
- **fmt→parse 往返属性的域必须限 f64 整数精确带（2^53）**：`parse_speed_limit(fmt_speed_limit(v))
  == Some(v)` 对全域 u64 不成立——fmt 走十进制裸整数（B/s 臂）、parse 走 f64，v ≥ 2^53 时
  f64 舍入可把 parse 顶到 u64::MAX clamp 臂（实测 u64::MAX−1 → Some(u64::MAX)）；全域属性
  断言必假红。属性域限 `0..(1<<53)`；固定值单测（含 u64::MAX clamp 边界值，恰好自洽）探不出
  舍入带——**固定值单测绿 ≠ 全域属性成立，属性域约束不可省**。
- 属性缺口定位法：`grep` 属性清单中被测函数名——单测有固定值往返（fmt_speed_limit_round_trips_
  through_parse 10 值）≠ 属性覆盖存在；本轮补 2 条（fmt→parse 往返 + 单位全别名二进制乘表
  域表征 `n × mult` 对 select 全别名 × 空格 × /s 全组合），proptest 23→25，独立命令
  `cargo test property_tests::` 76P/0F；bin 949→951、7 挂载套件 +2 各计（对账隔离：集成
  6357 不变，属性增量单独报数）。
- 限速解析双口径在案再确认：config 侧 `parse_speed` 旧写法 KB/MB/GB 拒识（v1.40 废弃）、
  对话框侧 `parse_speed_limit` 全别名（含 KB/MB/GB）按二进制乘表（bug21 口径）——两口径
  各有属性/单测，混同即假绿。

## QA 终验轮（2026-11-07）：判重翻转面、清场自适应与三竞态锚定
- **清场必须自适应判空，不可假设预填长度**：v1.38/D62 保存目录字段预填配置链值，长度随
  工作区路径深度变化（/home/z/my-project/swarm-ezr2 下 75 字符 > 旧固定 64 退格）→ 残留
  与键入路径拼接 → save_dir 畸变（registry 实录 `/home/z/my` + 全路径）→ 伴随校验全家
  假红。修 = 单字节退格 ×16 一轮 → 读屏判空（空态含占位符形态 `/srv/downloads`，dialog.rs
  逐字段定义）→ 未空再来一轮；单字节写入同时规避 PTY \x7f 连发投递上限。
- **pyte display 对超宽字段做「…头截断」**：全路径包含断言在深工作区必败——预填断言锚
  可见尾部两段（如 `<home basename>/cfgdl`），或对字段值断言改走落盘证据。
- **完成 toast 同刻顶替竞态**（TD-02）：并发慢任务恰同刻完成时，新完成 toast 可见窗
  ~0.2s，wait_for 轮询粒度必失——toast 观测与落盘 wait_file_size 双臂锚定。
- **v1.43/v1.47 判重的套件翻转面（同 URL 即任务身份、与保存目录解耦）**：同一 env.home
  内多相位/多迭代复用同 URL 的用例（子目录隔离 = 旧「同 URL+同目录」口径假设）全族改查询
  参数差异化（fixture 忽略未知键）；本轮实录 IC-01 / PC-05 / PC-09 / NP-08 / NP-14/16/17
  / TP-05（含循环尾变量复用形态）/ MT-02 / MT-04 / AT-12。判别法：空 note F =
  无消息 `wait_for("下载中")` 断言，即判重拒绝后无任务。
- **重排队类 toast 被再探失败 toast 顶替**（SQ-13）：回环「R→重排队→授槽→404 再探」全链
  87ms（20ms 细粒度连拍取证：toast 22ms 出现、87ms 被顶替）——改锚 fixture 访问日志
  新增请求（磁盘持久证据）+ 已失败回环断言。
- **满容量中位忽略的前提 = 字段已满**（feature When「且字段已满 2 位」+ 单测锚「满容量非
  行尾不重启不插入」）：runner 顺序须先补满再验中位；无 End 键见 environment.md 本轮条目。
- **大任务完成时点须预算出用例序列**（UC-13/TD-06）：100MB@16 连接×150KB/s ≈ 42s 与
  加任务序列同长 → 完成迁移污染列表锚（列表塌缩/视口顶变化）；12 任务排队场景须让任务
  活过加序列（rate 压至 8KB/s）。门控速度按「每连接限速 × 并发数」折算总耗时代价。
- **CRAP 本轮实测**：`cmd_complete_path`（命令窗口 Tab 补全）comp 24 × bin 套件 0 覆盖
  （CRAP 600 全仓最差、无任何单测）→ 补 3 测（唯一目录 / 多候选 lcp / 无匹配）→ cov 0.824、
  CRAP 27.17；对账 bin 951→954、7 个挂载套件各 +3（6357→6378，8×3 自洽）。`ezr_main` /
  `on_mouse_trackers` bin 套件 0 覆盖属承载面差异（e2e/集成承载），登记观察项不硬凑。
- **QA 规程↔runner 版本欠账三层形态再证**：规程行已随 v1.46 改判同步而 runner 未改
  （RS-14 全套断言仍是 v1.28 原地作废口径）→ 以 feature 场景 Then 链逐条重写 runner，
  断言锚全部改持久物（改道名、孤儿保留、.1 独立 sidecar 生成/删除）。

- specifier ws(s)/WebRTC 修订轮（2026-11-09）：钦定文案全角括号通道改写陷阱第二例（bug18
  `ttp]` 写入侧同族）——toast 钦定文案 `（仅 http(s)/ws(s)/udp）：` 的**外层全角闭括号经
  编辑通道落盘成半角 `)`**（内层 `(s)` 保持半角属正常混排，肉眼难辨）；写入后必须
  `grep -c "udp）：" / cat -A` 字节级终审外层全角括号，python bytes 级 replace 修复；
  本轮 features 2 处 + qa 3 处同修。mini_ws_tracker harness 端口段 17905（ws）/17906
  （wss 自签）随夹具段 17901–17904 顺延（登记 harness/README.md 与 D70⑦）。;

ws/webrtc 轮（2026-11-09）：ws announce 单测用 tokio_tungstenite::accept_async 同 crate 起本地服务（无需外部 harness 即可验 JSON 往返+信令字段）+ 沙箱重置后重建的「每里程碑 git commit」纪律（上一轮全部未提交改动一次丢失）+ hardening 垫片第三形态（include config.rs 的测试根需最小 bt 垫片：BtError 五变体+Display+From<io> 与 bencode/tracker/webrtc 三个 #[path] 子模块——tracker.rs 内嵌测试引用 crate::model::config 时垫片根再挂 mod model{pub use crate::config_fallback 的 pub config}）+ webrtc 测试目标挂载面（凡 #[path] 引 src/model/mod.rs 或 config.rs 的测试根都要有 crate::bt 可达，g_slots 系漏挂=E0433 crate 根无 bt）+ #[path] 在内联 mod 里相对基目录会追一层 mod 名目录（tests/hardening/bt/…）改独立文件 tests/hardening/bt.rs 基目录才是 tests/hardening + 协议列对齐翻转的测试断言面（cell→cell_left 后 right-aligned pad_left 期望串逐处改 16/17 空格差，显示层吞字符时用 python 结构化 repl（'x'+' '*N）勿手抄字面量）+ 全量回归以「统一环境变量先 --no-run、再逐二进制 timeout 前台跑」最稳（不同 CARGO_PROFILE_* 环境混跑 = 指纹失效双倍构建撑爆小盘；nohup 后台脚本仍会被会话回收）

裁决落账轮（2026-11-09，操作者 chat 十一项）：D71 八项（①③④「与参考实现同策略」核证落账 = qBt/libtorrent 无 WebRTC、参考实为 WebTorrent 家族线协议、peer_id 角色分裂为防 glare 确定性补充且线协议兼容；⑥ DataChannel label 改 "data_channel"——发起侧 create_data_channel 单点、应答侧 on_data_channel 随对端故仅一处）+ QA 终验轮未决三项全结案：判重张力（url_task_exists 本无状态过滤=钦定口径，规格删「非完成」限定零码变）、hardender 定可选节点（CONSTITUTION/chains/INDEX/SKILL 同步）、QA-01-11 双锚断言（pyte「…头截断」从「必败障碍」转正为「有意深路径渲染行为锚」+ 短路径整值逐字符断言恢复全路径口径——教训：屏幕捕获断言要先锁「被测值在可视宽内」这一前提，短路径整值锚与深路径尾部锚双管齐下才同时覆盖准确性与正确性）；harness 新增 QA_ONLY 环境变量单用例复跑入口（默认不设=全量行为不变，长套件复跑不再整跑）。另：沙箱第二次重置（仓库/rustup 全失），从 my-project 归档 081517 恢复重建 git 基线 839b8e4 后续做——归档含已提交全态，恢复成本 ≈ 解包+rustup 前台重装，「每里程碑 commit + complete 后归档同步 my-project」纪律再次验证必要。;

bug28 轮（2026-11-09）：tokio::spawn 借用参数必 'static——ws_tracker_session(&url,&ctx,&tx) 全引用签名无法直接 spawn，测试内改「spawn 的 async move 块里构造 ctx + channel 再调用」（url/reannounce Arc move 进去）；AnnounceCtx 字段扩展时 start_tracker_pool 三处调用点（初始/UpdateTrackers/proxy 重建）同改易漏，编译器兜底即可但测试夹具构造体也要同步（ws_test_ctx 集中构造防漂移）；tokio::time::Instant 与 std::time::Instant 不可互赋（next_announce 混用 E0308，统一 tokio 版）；WsAnnounceResponse 此前漏解析 "min interval" 字段——补字段时 Default 派生让结构体扩展零破坏（..Default::default() 尾随）；clippy unnecessary_get_then_check 新 lint（HashMap get().is_none() → !contains_key）；删除文件类函数「先 is_dir 分支再删」对不存在路径天然幂等（remove_file 对目录无效且静默——多文件 BT 目录树删除缺陷的教训是删除函数要按落盘形态分支，不是加错误处理）。

文件勾选修订轮（2026-11-09，coder）测试经验：

- **引擎 evt 通道容量 256 是测试死线**：磁盘轮询循环不消费 evt_rx → 引擎 `evt_tx.send().await` 满阻塞 → 引擎整体冻结（表象 = 连接活着、零事件、零进度，与「下载停滞」同形极易误诊为业务 bug）。轮询必须 `while evt_rx.try_recv().is_ok() {}` 排水。
- **handle 的 set_len 立即创建稀疏零字节文件**：「文件存在」≠「补下完成」——勾回补下轮询若先判存在即断言，会在 set_len 瞬间读到全零假绿（或字节不符假红）。轮询条件必须字节 == 期望（bug23 轮「预分配 set_len 未落盘断言全零」的轮询形态姊妹坑）。
- 结构体加字段的全仓同步面：BtSpec/BtTaskData 字面量遍布 src 测试 + `tests/gen/*_stripped.rs` 副本（rg 全 tests/）。python 大括号匹配批量补丁的两个假阳性：`-> BtTaskData {`（返回类型+函数体括号被当字面量，字段插进函数体）与 `impl BtTaskData {`（impl 块被当字面量）——补丁后必须 brace-match 复扫 missing + 抽样布尔探针，肉眼比对不可靠。
- 做种任务在 `filter=0`（进行中视图）不可见（`is_done` 含 Seeding）——M 键修改对话框链路测试须 `app.filter = 1`（已完成视图），否则 `modify_dialog_entry` 走「没有选中的任务」臂、dialog 恒 None（表象 = `dialog.unwrap()` panic 于 None）。
- 引擎级集成范式：`reconfigure_deselect_deletes_then_reselect_redownloads`（真 seeder + 首下载 BtDone → 删除+目录清理断言 → 勾回字节断言），多文件 meta 构建器 `make_meta_files`（files 列表 + name 首段路径）可复用。

## 做种倒计时补缺口轮（2026-11-10，coder）追加
- **tick 类逻辑直调 + 合成 dt 测法**：倒计时勿依赖真实 Instant（dt 被 clamp 0.001~0.5 且随机器抖动）——测试直调 `tick_seed_countdown(1.0)` 得确定性断言（1800→1799.0）；主 tick 接线另立独立回归锁，断言用开区间 `seed_left < 1800.0`（钉值会被首帧 dt 漂移随机打破，bug24 轮「不钉具体数值」纪律同源）。
- **「接线缺失」类缺口的回归锁形态**：本缺口本质是 tick() 漏挂递减臂——直调私有函数的测试即便全绿也防不住漏挂回归，必须有一条走 `app.tick()` 全链路的接线测试；再配 `assert_no_cmd` 锁「未归零不发命令」与「归零后二次递减不重复触发」。
- 挂载收编对账：app::engine::tick 新 3 测 → g_appcore 790→793 / g_engine 786→789 各 +3，与 bin 994→997 同源三方一致。

## cleaner 收敛轮（2026-11-10）追加
- **ezr-demo 守卫 FAIL 的三步归因与修否裁决法**：①先验 demo 树状态（git status 于 HEAD clean + 从源码全新构建再跑——缺二进制时守卫子进程秒退，全屏空白产生成片假 FAIL，A5/A6b/B0/T3 即此类，显式传参 target/debug 二进制后消散）；②A 族（multiline 清场链）根因 = 守卫清场依赖退格连发，沙箱 PTY 对 \x7f 投递上限（bug19 登记限制）使 400×3/100×10 连发大量丢失，残留 'xxx' 贯穿后续断言（FAIL 消息携带残留字符即铁证），bug19 的缓解方案（合法输入直接确认）只回移植了 QA runner、未回移植 demo 守卫；③主守卫（verify_ezr.py）75 FAIL 为场景时间线/锚点钉历史轮次同步口径的基线漂移。裁决 = 否（不修）：demo 侧守卫重定基线需操作者权威裁决哪一版行为口径为准，超出 cleaner 本地可验证规模；产品面守卫（bin/集成套件）全绿不受影响。
- **CPD 对账口径**：双阈值读数（200 = 结构级克隆、70 = 全量）+ 阳性对照先行（同内容双 .rs 除函数名外逐字节相同，PMD 7.29 在 ≥93 token 对照稳定命中，阈值 70 下小对照不命中属正常非失灵）；EXIT=4=有克隆、0=无克隆（经管道 tail 时 $? 是 tail 的，探针要直跑或 PIPESTATUS）。
- **变异点扫描口径再证**：cargo-mutants 27.1 `--list` 全仓 5994 点，交互层千行文件 200+ 点（mouse 220/textfield 216/multiline 204）——变更文件 >100 点按 rust.md 登记 handoff 移交（hardender --file 分块兑现），cleaner 不强拆。

## 架构评审轮（2026-11-10，architect）追加
- **中断恢复的 mtime 时序校验法**：恢复被中断会话时，以「产物文件 mtime vs 验证日志时间戳」决定哪些验证仍有效——源文件 mtime 晚于验证时刻 → 该验证作废重跑（本轮 property_tests.rs 06:50 > t_bin_final 06:46 → bin/clippy/fmt 重跑）；源文件 mtime 早于验证时刻且被改文件不在该验证的编译域 → 验证结果沿用（engine/ 05:48 < 集成 05:55–06:25 → 集成 6869P 沿用）。前提核验 = 被改文件是否在验证目标编译域（`rg 'path = "\.\./src' tests/` 白名单比对，本轮集成目标不含 property_tests.rs）。
- **过滤运行的双重收益**：`cargo test property_tests::` 单命令同时拿到①属性测试独立报告（82P/0F，对账隔离口径）与②全仓 13 目标编译通行证（其余目标 `0 passed; N filtered out` 的 N 即各目标测试总数，编译过 = 当前源码态全目标可构建）——中断后重验先跑过滤运行最省。
- **bin 对账的属性测试分层**：bin 计数天然含 proptest（同 bin 目标编译），对账按分层口径书写：1003 = 921 非属性 + 82 属性（基线 997 = 921 + 76 同式）——非属性面零变动 + 属性测试独立报告，+6 全归属属性测试交付物，不与单测基线混对。

## QA 终验轮（2026-11-10）追加：上传暂停协议化修复与 BT e2e 门控三课
- **上传暂停必须协议级 Choke，静默丢请求会让恢复永久失效**：现象 = MB-10 做种回退后回做种，leecher total_done 永久冻结（对端视角 dlq=9 请求悬挂 + snubbed 置位、flags 0x3413 恒定），上传速度 0——回做种后上传从未恢复。根因 = 原实现暂停期 `allowed=false` 静默忽略 Request 不回 Choke（BT 语义违规），libtorrent 侧 9 个请求进入悬挂队列且 snubbed 后不再重发，恢复后门控放行也无请求到达。修复 = 暂停进入统一 Choke（am_choking=true + 发帧）+ 暂停期跳过 apply_choker（否则 rechoke 周期会把 choke 再解开）；恢复时既有 apply_choker(seeding=true) 因状态迁移自动发 Unchoke；peerwire allowed 门控保留为第二防线。判别工具 = lt python `get_peer_info()` 的 flags/download_queue_length 双侧观测（对端视角一眼定性「谁 choke 谁、请求挂在哪」）。
- **BT e2e 门控三课（MB-10/MB-03 轮实证）**：①「文件存在/大小」均非完成证据——set_len 全尺寸稀疏预分配使新勾选文件确认瞬间即存在，等待类门控（`all(_disk_file(...))`）0 秒塌缩（勾回补下轮「轮询须字节比对」条目的门控形态姊妹坑）；等待循环与断言一律字节级比对。②piece 完成序由调度决定非索引序（16KB/s 实测 b→c→a→d），相邻完成间隔 ≈ piece_size/限速（16s）远大于轮询间隔但相邻件交叉使固定序门控（a∧b∧¬c）不可达——顺序无关门控取「恰 N 文件完成」态并动态选取消目标。③lt seeder **不按 file_priority 限制服务**（MB-12「seeder1 只供 a/b」是窗口短未暴露的假象）——制造未完成窗口唯一可靠手段 = upload_limit 限速，窗宽按完成间隔 ≈ piece_size/rate 预算（限速值每降一档窗口线性拉长）。
- **断言数值先验**：进度显示 = done_pieces×piece_size/1e6 保留 1 位（2 文件 = 4×256KiB = 1MiB → "1.0/1.6 MB"·66.7%，勿按文件数心算成 0.5）；toast 尺寸同 sizefmt 口径。

## v1.47 显示指标轮（2026-11-10，specifier）追加
- ezr-demo PTY capture 验证三坑（新增）：①capture.py 的 `j` 是列表滚动不是选中（任务选择用 `down` 命名键，j×N 只滚视口、详情面板不换任务）；②发键节奏 = 45%×duration 起每 0.18s 一键——长串 right×40 需 duration ≥ 键数×0.18/0.55，否则横滚半途而废貌似「吸附失灵」（cap_conns3 半程实录）；③并发表横滚验证优先 unit TestBackend 全宽渲染（render_conns 130 宽一次看全九列），PTY 只做主屏文案级抽查（健康度/分享率行 + 表尾相关度/协议）。
- demo 守卫预存漂移不新增破坏的确认法（新增）：N5b/P20b 断言算术停留在 m3 时代（「表宽 59 − 44 + 1 = 16」），v1.43 内容宽 115 后 hmax=72 早已 >16——本轮改列前先用几何推演确认该两案在 HEAD 上同败（基线漂移类、cleaner 轮裁决=否），新增列只是让未来重定基线时的目标算式再 +7+1；N5/P20「客户端/协议不在首屏」类断言对列插入不敏感（新列偏移 99+ 更在视口外）——改列前先扫 guards 的列偏移假设，只登记不修。

## v1.48 轮（specifier）：宽字表格水平窗口对齐的测试口径
- TestBackend 裸 buffer 的 cell 下标 = 显示列（render_text 对宽字 x += width，占位格不写），
  表头「协」与数据 "TCP" 的同列断言可直读 buffer 坐标；但把 buffer 符号逐格 join 成字符串时
  宽字会多出占位格偏移——几何断言一律按 (x,y) 直读，不要 join 后 find。
- pyte 侧同理：cursor 按字符显示宽推进、宽字后一格为空串占位——cell 下标即终端列；但把
  各格 data join 成串后 `find("相关度")` 的命中下标 ≠ cell 下标（占位格不贡献字符但坐标已
  前移），按 join 串下标换算显示列必错。
- 复现条件探查法：错位只在「hscroll = 表头某 CJK 起点 p+1」时出现（ratatui 整字回退臂），
  hmax = 内容宽 − 视口宽 + 1 随终端宽度连续变化——扫描多档终端宽度（90–190 列）的最大
  滚动位即可撞到复现点（本轮 150/160 列）；键盘步进 2 的偶数偏移也有跨界位（如 64/66/68）。
- 守卫覆盖面：slice_spans 对每个 cut 断言「切片后可见宽度 = 总宽 − cut」恒等 + 表头/数据
  单元格起点恒等，cut 全域扫描（0..=总宽）；另加 TestBackend 渲染级对账（直接置
  conns_hscroll=59、61 列终端）——纯函数守卫防不住渲染接线回归。

## v1.49 全类型扩面轮（2026-11-11，specifier）
- **pyte 宽字符占位格双形态重建法**：占位格 `data == ''` 跳过 → 逻辑行（子串断言用）、
  补空格 → 显示行（快照/列位用）——单一形态两用必错：占位格当空格会让 CJK 子串断言
  全假阴性（"[做种中]" 重建为 "[做 种 中 ]"）；`screen.display` 直接塌缩宽字少一列，
  列位敏感检查不可用。
- **ratatui Buffer 占位格符号 = 空格（非空串）**：TestBackend 渲染对账后逐格 join 的
  字符串含插入空格（同上 "[做 种 中 ]" 形态），CJK 徽标子串断言须先 `replace(' ', "")`
  归一化；与 pyte `data=''` 行为不同——两库两口径，别把一方的处理经验直接搬给另一方。
- **模拟动态窗口的键序设计法**：demo 状态迁移有仿真时限（PostProcessing 3400ms、
  flaky fail_after ≈6s、重试回等待），验证脚本键序按模拟时钟排布：快速键序（0.12s
  间隔）在窗口内走到目标行、慢速等待状态翻转后再切页签；帧并集（union of frames）
  覆盖滚动路径全貌，但页签后覆盖依赖 scroll 自愈正确性——本轮验证脚本先暴露了
  产品缺陷本身（PTY 实证兼做缺陷探测，两个价值一次交付）。
- **尺寸不变量正则断言**：对每个已知总尺寸断言 `\[(HTTP|HTTPS|BT)\] \[(状态枚举)\] <size>`
  命中，比逐状态点查覆盖仿真动态（失败/重试/转做种随仿真漂移，状态不可预先钉死）；
  缺席断言用「无空格 x/y 特征串」（`GB/6.21 GB`）与详情面板「带空格 x / y」形态区分，
  同屏两种形态不误伤；未知尺寸任务的缺席断言锚 `MB/? B`（无空格）而非裸 `? B`。
- **跨行拼接陷阱**：终端整行 = 列表面板 + 详情面板同行拼接，子串断言在整行上做时
  须确认特征串跨面板无歧义（如 ` · 96.4 MB` 只会出现在列表行 3，详情面板为带空格
  形态）。

## v1.51 页签状态快照还原轮（2026-11-11，specifier）追加
- **PTY 帧对断言法（还原类实证）**：还原行为断言需「切走前帧 vs 切回后帧」逐项对账——
  脚本按时间窗缓存全部显示行帧（latest_in(lo,hi) 取窗内末帧），对比列表计数行（k/y 项）、
  光标 ▌ 行号、首可见任务行的协议+状态+尺寸 token 三元组；速度/进度/spinner 随仿真漂移，
  禁做整屏文本等值断言。
- **pyte 显示行 CJK 带字间空格**：标题「下载任务」在 pyte 显示行呈「下 载 任 务」形态
  （CJK 渲染逐字空格间隔），标题行定位不能按连续 CJK 串匹配；改锚面板标题行的计数徽标
  `\d+/\d+ 项`（首个命中 = 列表标题行，位于并发面板标题行之前）。
- **还原实证的确定性键序设计**：还原断言需要可预知的目标态——Home 回顶 + 定数 ↓ 构造
  「计数 3/10 项、▌ 行号固定、scroll=0」基准态；差异制造臂（切走期间对目标页签
  End/Home/↓）保证「还原值 ≠ 目标页签自然态」，防还原断言被「恰好没变」假阳性通过；
  状态 A/B 两次往返覆盖重复快照与不同还原值；时窗避开任务状态迁移（~2.2s neovim 移页签
  后集合成员稳定，win11 重试/再失败均不换页签，计数 k/y 可硬断言）。

## v1.52 页签快照还原产品实现轮（2026-11-11，coder）追加
- **TDD 红阶段失败消息即缺陷指纹**：三守卫红点与三缺陷形态一一对应——共享 selection
  选错任务（Some(5)≠Some(3)）/ 纯索引选中错位邻居（Some(4)≠Some(3)，操作者报告形态）/
  越界无夹紧（selected=9/len=9）；红形态核对无误即覆盖成立，绿后无须人工推演守卫覆盖度。
- **防视口吸附断言用「选中离屏态」构造**：scroll 原样还原守卫取 scroll=4 > selected=2
  （滚轮只移视口不动选中的合法态，合法性前提 flen−vis ≥ scroll）替代「scroll=0 还原」
  ——scroll_to_selection 类吸附回归会把 scroll 吸回选中窗（≤selected），离屏态断言
  才能抓住吸附回归；scroll=0 形态对吸附回归天然免疫（吸回后仍 0）。
- **bin-only crate 测试目标运行口径**：cargo test --lib 报 no library targets（单元测试
  挂在 bin 目标）；cargo test --bin a --bin b 多值混跑遇无测试目标（如 ezr-proxy-certs）
  整体 exit 1——逐目标跑各自收数；全量 cargo test 管道超 600s 会话超时丢输出，落盘
  .work/tmp + --tests --no-run 预编译 + --test 分块（3 块 ≤150s/块）是唯一稳态。

## cleaner 收敛轮（2026-11-12）追加
- CRAP 受限近似分析器两坑（自制分析器首次投产实录）：① lcov FN 行区间切割必须按「非闭包 FN 起始行」定界且切片用源码行列表（先 "\n".join 再按行号切字符位是错位 bug，comp 全错、on_evt 报 comp=2 假象）；② 闭包 FN 记录（mangled _RNC*）不得切分外层区间——否则大分发表被切碎成 comp 1-2 的假低值（815 函数 0 超 6 假阴性），闭包并入外层后 run comp=110/on_evt comp=32 现形；零发现结论先跑阳性对照（cmd.rs 历史 cmd_complete_path 家族可见）再采信。
- llvm-cov 幻影未覆盖行第三形态：**普通 if 块的收尾 `}`**（body 已覆盖）同幻影（app/mod.rs:528、task.rs:279/292/293 复核均幻影——restore/pieces 实际 cov=1.0）；幻影判据从「if-let 单行臂」放宽为「行文本恰为 } 且向上 5 行内存在已覆盖的块开启行（{ 或 => 收尾）」，不为幻影行造测试。
- 挂载收编增量逐套件实测口径：8 条新守卫（evt_arm_tests 6 + supervisor_tests 2）→ engine_backfill/g_appcore/g_engine/g_supervisor/g_v147/ui_backfill/v115 各 +8、g_throttle_err 仅 +2（只挂 supervisor_tests）、hardening/g_main/g_proxy/g_slots +0——挂载面按各套件 include 树差异，±N 对账必须逐套件实测不套「×N 套件」公式。
- spawn+watch 型函数（start_bt_task）可达覆盖上界与收敛组合拳：快乐路径（登记发送端/引擎起停/Cancel 干净退出无 BtFailed）单测可达；join Err panic 臂无产品面确定性触发（run() 全程优雅报错无 unwrap 面）——「纯函数提准收 comp」（join_panic_reason 三载荷 &str/String/未知直测 cov=1）+ 快乐路径单测把 CRAP 30→≤6，panic 臂留白属登记不属硬凑；引擎级单测构造用 shared_for_tests + make_meta 门面 re-export + 不可达 tracker（udp://127.0.0.1:1）+ Cancel 收尾 + try_recv 排水（evt 通道 256 死线纪律）。
- 夹具 DRY 收编两通道：跨测试模块重复夹具升 testutil 共享（bt_task：bt.rs 改委托一行、调用点零改动）；跨 crate 模块测试助手用「门面 re-export」（make_meta pub(crate) 于 tests 模块 + 父级 #[cfg(test)] pub(crate) use，零外部 API 增量）；收编后旧导入即死代码，clippy unused import 清单跟改。
- lint 警告清零的 nightly 漂移形态本轮实录：同版本号 nightly（1.102.0）不同 commit（9c5648833）引入 5 条 unused/mut 需要 lint（4 处测试死 setup files+pmap 构造后未用、1 处多余 mut）——「上轮 clippy 0」复核必须在本沙箱重跑才算数；unused 类是死代码免费信号，先查死因（本例：上一轮 coder 补字段时构造点成死 setup）再删。

## architect 收敛轮（2026-11-12）追加
- 判定表全域属性先例（conn_flags 8 臂）：逐臂语义 oracle（we_want 单行重推 `covered.iter().any(|&p| !done.contains(&p) && has.contains(&p))`）+ 结构断言（字符域 ⊆ 判定表字符集或单 "-"、旗标不重复、ORDER 表 windows(2) 严格递增——一箭双雕锁顺序与互斥臂唯一）；表驱动重写的属性锁定形态，比固定值单测覆盖全域组合。
- 跨模块属性测试可达性选 fn 门面而非类型门面：flags_case 升 pub(crate) + `#[cfg(test)] pub(crate) use tests::{flags_case, make_meta}` —— ConnStat 字段是 pub(super)，跨子树 re-export 类型名不给字段访问权（构造仍不可见），暴露「测试包装 fn」才是正确粒度（零产品 API 增量不变）。
- 同一工具族两属性域不同，域按属性语义选不按工具选：strip-identity 属性域排除 VS15（输入自身含 VS15 时 strip 后 ≠ 输入，变换只保证「自己插入的不丢」）；幂等属性全域成立（插入位被 VS15 隔断二次零增量）——break_links 一族两属性两种域。
- prop_assert_eq! 按值移动 E0382 再实录：同值多断言场景比较断言改 prop_assert!(a == b, "…: len={} len={}", x.len(), y.len()) 借用形态，或先借用断言后消费断言排序；rust.md 既有条款第三次踩中，断言消息统一显式位置参数。
- 属性分层对账口径续：bin 1028 = 942 单测 + 86 属性（独立命令 `cargo test --bin ezr property_tests::` 86P/0F；+4 全部落在 property 层，单测基线 942 不动）。

## QA 终验轮（2026-11-12）追加
- **显示退役类修订的观察锚漂移是 QA 套件假红高发位**：v1.49 把明细行尺寸对/「未知」项整项退役后，规程行与 runner 断言未同步的锚三例连发（DE-15 等待行「未知」/MB-03 `1.0/1.6 MB` 尺寸对/TD-17 明细行 `↓ 速度 <dl>/` 锚）——修复模式 = 用例按实现口径断言 + docstring 偏差注记 + handoff 待批（待 specifier 修订 feature/规程行），产品零改动；新锚选取 = 同语义的存活可观察物（无预取 → fixture 请求日志；重算 → 任务行[状态]徽标后总字节+进度百分数；块内推进 → 头部「会话已下载」，同源 Evt::Progress 的 t.downloaded）。
- **proptest 随机探索中签「全量绿」探不到的臂 + 回归文件常驻守卫**：属性测试每轮随机熵，普通运行绿 ≠ 全域成立——llvm-cov 轮中签 prop_scrollbar_bar_geometry_monotone 最小失败输入（`page==0 && total>page` 时属性期待 thumb_pos=0，实现按几何 max=total>0 算出 2）；裁决法 = 实现+守卫层+单测三方对读（scrollbar.rs thumb_pos 几何合法、render/hit 的 page==0 守卫与 TD-20 显示条件一致、单测 stat_queued 同口径）→ 属性过宽非产品 bug，最小修复 = 拆臂（`total<=page` 保归零断言、`page==0` 只断 hit None）；proptest 自动落盘回归文件（proptest-regressions/）在修复后成为该输入的永久守卫，不删。
- **llvm-cov 全目标覆盖超单调用时限的逐目标跑+并集合并**：全目标单次 `cargo llvm-cov --lcov` 插桩测试运行 ~40min 超 10min 上限 → 逐目标 `--bin/--test <t> --output-path` 各产出 lcov（插桩编译一次后缓存，每次调用只跑该目标）+ 合并脚本同行取 max（=覆盖并集语义）；mangled 符号名跨编译单元不同 → FN 记录按 (start,name) 不去重不影响行级 cov；CRAP 受限近似计算脚本随产物流转 `qa/runners/crap_calc.py`（口径头注内嵌）。
- **属性文件改动的 mtime 编译域核验实例**：property_tests.rs 是 bin 模块（main.rs `mod` 声明、无 lib.rs、tests/ 零引用）→ 修改后 12 集成目标结果沿用有效（中断恢复 mtime 校验法前提核验的实证）。

## specifier 锚点对齐轮（2026-11-12）追加
- **移交待批清单是 QA 视角的最小集，接手角色必须做同形全查**：QA 终验轮移交「观察锚漂移 4 处」，specifier 接手后按同一退役形态（尺寸对/「未知」显示锚）grep 全量扫描 features/ + qa/，发现第 5 处同类漂移（05-ui-pieces 场景 06 未探测臂描述性括号「列表大小显示『未知』」——runner 断言行为锚不受影响，QA e2e 全绿故未入清单）——漂移清单的完备性判据 = 形态学全查而非移交清单照抄；超出清单的修订走「头部注记登记供否决」通道（审批改判轮先例），不扩权不改 runner。
- **锚点对齐轮的闭环形态与遗留尾注**：移交目标角色按移交口径落文档后，修订措辞与 runner 现行断言逐字对齐（断言先例 = QA 轮偏差注记），runner docstring 的「待 specifier 修订后对齐」尾注随即转为过时叙述——断言已一致、仅叙述陈旧，清理属 qa/runners 改动面（specifier 不改 runner），登记移交不阻塞——移交指针注释（「已移交 X 待办」形态）同此（规程措辞对齐轮 20261113 结案 QA 收敛轮 T/t 门控移交指针再证）；「语义零变更、仅观察载体对齐」的修订不递增 feature 版本号，头部注记锚定语义版本（v1.49）而非新版本。
- **mission 只读约束下的口径张力处理**：发现 mission 条款措辞（FR-01-116① 统计行 `<已下载>/? B`）与已批准退役口径（v1.49/QA-TD-28 列表统计行退役、详情保留）张力时——不移改 mission，登记 handoff 待批由操作者裁决；流程角色对 mission 的边界 = 只读 + 观察项上报，与「缺失时报告不得臆造」同族。**裁决闭环（操作者裁决轮实证）**：操作者 chat 显式指令「修改 mission」即宪法第一章「除非用户明确要求修订」例外成立，首角色出修订注记结案（mission.md v1.52 总注记 + phase-01 v1.51 注记 + FR-01-116① 行内注记三层落点，规格与 QA 套件零改动）；同轮对上轮「登记供否决」类注记做结案回填（保留 → 头部注记追加「操作者裁决保留，结案」；否决 → 回退注记与正文两处）——登记类注记不是终态，裁决后必须回填，否则下游读到悬挂审批态。

## QA 收敛轮（2026-11-13）追加
- harness 级 `QA_ONLY`（case_id 全名逗分隔，如 `QA_ONLY=QA-TP-05,QA-TP-06`）与套件级 `QA_TP_ONLY`/`QA_RB_ONLY`（_case_NN 号）双机制并存；全套墙钟 >600s 单调用上限时（throttle_proxy 10 案实测：TP-03 单案 202s、全套 ~750s）用 QA_ONLY 分段对账——整跑段（TP-01..04）+ 点名段（05,06,07,14,10,13）各自 `== 汇总 ==` 全绿后拼接即全套对账，两段日志分落独立文件防互覆，点名段结果计数按段口径计入不冒充单套整跑。
- CRAP 受限近似复跑口径简化：cargo-llvm-cov 0.9.1 标准管线本轮零工件挥发（沙箱对策手工管线无需启用）；`--skip property_tests` 可省时，但「与不跳过完全同数」经 QA 观察项清理轮（2026-11-13）同工具链复测证伪——带 skip 翻转一条 ACT↔REG 并 -10 行覆盖（详见该轮条目），精确对账须不带 skip。

## QA 观察项清理轮（2026-11-13）追加
- **CRAP 登记口径 = bin ezr 单目标全量 1028 单测（无 skip）**：多目标 lcov 并集（12 集成测试 `#[path]` 收编 src 模块 + 3 辅助 bin 自带 cfg(test)）会把行清单膨胀至 41446（+1887）、ACTIONABLE 漂至 106——那是另一口径，不是登记基线；跨轮对账只在 bin ezr 单目标口径内进行。本轮 37251/39559/103/36 与基线精确一致：分母清单逐行恒等，覆盖分子 ±2 行漂移 = proptest 随机探索噪声，REG 家族与登记完全对账。
- **`--skip property_tests` 省时可行但非覆盖恒等（修正 QA 收敛轮「完全同数」条目）**：带 skip=37239 覆盖/104 ACT/35 REG，不带 skip=37251/103/36——被跳过属性函数自身 cov<1 翻转一条 ACT↔REG 并 -10 行覆盖；精确对账必须不带 skip 复跑（属性测试运行仅 +55s，省时收益有限）。
- **harness `QA_ONLY` 过滤键是完整用例号**（`QA_ONLY=QA-TD-01,QA-TD-02,…`），传裸数字 = 过滤器全不命中 → 零用例静默通过（EXIT=0、P=0 F=0 S=0）——分段复跑先验首段 P>0 再续跑，勿把空跑当绿。
- **过时移交指针的清理面 = 移交目标角色**：「已移交 X 待办」形态注释随移交事项结案转为过时叙述，清理归被移交角色的改动面（本 QA 轮清 QA-TD-07 指针）；同形全查中「历史缘由注释」（修订已落地）与「协议登记注释」（待操作者裁决偏差）不属过时态，维持不动。

## BT 顺序下载/做种退出规则/显示缩写轮（2026-11-13，specifier）追加
- demo 做种演示任务的 seed_left=0 会被 sim 首 tick 立即收割转「已完成」（`seed_left -= dt; if <= 0 → Completed`）——做种形态的 PTY/演示验证必须给 fixture 正 seed_left（本轮 v[2].seed_left=1800.0，与 docs 示例 29:56 同源）；单元测试不受影响（fresh App 未跑 tick）。
- 做种任务在「已完成」页签（`is_done` 含 Seeding）——「正在下载」页签里上下滚动找不到做种行属页签归属、不是渲染缺陷；PTY 断言序 = 先按 `]` 切页签再扫描，C/B 段之间用 `[` 切回（页签快照还原保证往返无损）。
- 对话框焦点环插入式扩展（新增字段行）的同步面清单：nfocus / trackers_focus / proxy 下拉 Tab·BackTab 跳转 / enter 焦点表注释 / 按钮焦点索引 / reject_bad_trackers 焦点回跳 / Dialog 构造点 ×N（漏一处 = E0560 编译错或默认值假绿）/ mouse 字段点击映射 / 键层早退分支（复选项 Space·Enter = 切换语义必须在 Enter 分发前短路，否则 enter 表 else 臂兜底成确认）。struct literal 内引用 `t.field` 与同函数 `&mut self.xxx` 冲突（E0502/E0506）——标量提前拷贝再入 literal。
- PTY 断言「其余行不受影响」类检查要考虑添加任务后 set_filter 跳转 + 选中跟随会把视口拉走：先 scroll_until 回目标锚再断言，别在跳转后的视口里做缺席断言。
## v1.53/v1.54 产品实现轮（2026-11-13，coder）追加
- 计时型 e2e 断言依赖 RST 异步回达（graceful_close 对端写失败）时，单发写入判定间歇假红——改为有界重试窗（≤2s @10ms 持续写直到首次报错），断言「最终失败」性质不与内核回包竞速（沙箱负载抖动实测一绿一红）。
- MultiEdit 部分应用实录：old_str 不匹配报错时先前编辑已落盘（非原子）——每步编辑后 grep 核状态再续，不信「失败=零变更」。
- e2e 套件 fixture 漂移归因：suite 内嵌旧焦点链（树到按钮 6×Tab）与旧行数基线（模板 190 行）撞 v1.21+ 规格 = 套件面欠账非产品回归；coder 不维护 QA 套件（SKILL 边界），登记 handoff 移交 QA；判据 = 套件 docstring 内嵌的 UI 结构事实 vs 现行规格焦点表逐项对照。
- 帮助/模板类「行数+计数」断言群（lines().count/取值范围 matches/拒绝启动 matches/End 钳制值）是模板与 help 修订的必查翻转面；lines() 与 split 计数差 1（EOF 单换行），钦定文本「207 行」= split 口径，lines() 断言写 206。

## v1.54 复核重验轮（2026-11-14，coder）追加
- 剥头副本漂移实测归因：`gen_fixtures_match_product_sources` 红 = fixture 侧手改 `sequential: false` 少尾逗号（src 侧经 cargo fmt 有逗号）——cargo fmt 不覆盖 include! 的 tests/gen/*.rs（根因条目见 packs/_common/notes/rust.md），双侧手改必漂；修复 = 按契约测试的剥头变换（跳过起始 `//!` 行后逐行相等）机械重生成 4 份副本，diff 预验零差异后复跑目标即绿（958P/0F）。重生成单行模板：`awk 'BEGIN{h=1} h && /^\/\/!/ {next} {h=0; print}' src.rs > fixture.rs`。
- 总账对 ≠ 分项对：上轮 handoff 分项目标计数 6 处归属错位（928/951/797/500/16/2 六个数字在 v115/g_v147/engine_backfill/g_throttle_err/g_proxy/g_main 间错挂）而总数 8100 恒等——复核轮以逐目标实测为分项权威口径，实测对账按「总数先对、分项再核、错位修正入账不改总数」处理，分项数字必须能从逐目标日志复算。

## v1.55 PEERS/SEEDS 核证修订轮（2026-11-14，specifier）追加
- demo clippy 基线口径：历轮「clippy 零警告」疑似 bin-only 口径（--all-targets 下测试模块 needless_mut 5 处为既有）——本轮顺手修为不可变绑定后 nightly --all-targets 零警告；后续轮一律 --all-targets 口径声明。
- verify_trackers_popup.py T2/T3 共 3F 为既有失败（git stash 前后同 3F 归因，方法沿 bug25 轮先例）：「T2 弹窗打开」「T3 修改对话框打开」，疑 v1.51 焦点环扩位/沙箱 PTY 时序漂移，与本轮 diff 无关；移交后续轮修复（判据面 verify_v153.py 28 项全过不受影响）。
- 显示层取值减法（y1 = peers − seeders 饱和减法）的字段语义保真判据：显示面减法与数据面重定义观测等价时，选不动字段的方案（trackers 弹窗等共享字段读者零波及）——D80④ demo 承接口径实录。

## v1.56 D80 裁决落实轮（2026-11-14，specifier）追加
- 字段语义对齐替代显示层换算（D80④ 修订实录）：操作者裁定「demo SEEDS/PEERS 定义与产品一致」——上轮「显示层减法保字段语义」判据被否决回退，demo seeders=x1/peers=y1 直存直读；经验：显示面换算层是需要向每个读者解释的额外间接层，操作者偏好「字段语义即显示语义」的单层定义（D80④ 新旧口径对照存 handoff/phase-02 v1.24）。
- 字段语义变更的共享显示面联动排查：改 seeders/peers 字段语义后逐个排查消费方——Trackers 弹窗 per-tracker 假值原锚连接值，做种态 x1=0 会退化弹窗数据，改锚 tracker 报告值（tracker_seeds/tracker_peers，fallback 连接值）；守卫测试与 verify 判据同帧同步，PTY C1 实屏复验（0(45)/35(120)/2.418）。
- 样例数据语义化：做种臂 fixture 从「渲染样本」（任意可显示值）升级为「语义样本」（seeders=0 呈现做种态 SEEDS=0 而 PEERS 有数）——演示数据应贴合其声称模拟的真实场景语义，避免观者误读口径。

## FR-02-37 v1.3 产品实现轮（2026-11-14，coder）追加
- 测试目标口径对账：全目标 16 = 4 bin（ezr 1040 + fixture 30 + mktorrent 1 + proxy 15）+ 12 hardening 集成；coder 单测基线口径 13 目标 = ezr bin + 12 集成（本轮 8100 与历轮基线总数精确吻合），3 工具 bin 46P 不入基线——总账对账先分清口径再比数字。
- nightly 版本带漂移 lint 新实录：2026-11-14 构建 unnecessary_to_owned 新覆盖 `.contains(&"字面".to_string())` 形态（产品仓两处既有测试代码报警，昨轮 0 警告基线的漂移源）——先归因「工具链漂移非回归」再动手，`iter().any(|i| i == "…")` 等价改写；注意 `Vec<String>::contains` 需要 `&String`，直接传 `&str` 是编译错。
- ENOSPC 处置新面：集成测试二进制落 `target/debug/build/<pkg>/<hash>/out/`（两层通配删除已完成目标的 out 目录 + incremental，保留 deps 编译产物免全量重编，单次释放 4G+）；bash 层级 glob 少一层会静默删不到东西，删后必 `du`/`df` 复核。

## FR-02-37 v1.3 收敛轮（2026-11-14，cleaner）追加
- 覆盖率直采管线（cargo-llvm-cov 自动合并不可信时）：`LLVM_PROFILE_FILE=<dir>/%p-%m.profraw` 直驱每个单测二进制 → llvm-profdata merge -sparse → llvm-cov export <bin> --instr-profile --format=lcov（2026 LLVM 已弃 --lcov 单旗标）；逐二进制 lcov 交 crap_calc.py 多文件并集。cargo-llvm-cov 自动模式三坑实录：四个不同 --test 目标产出 md5 相同的 lcov（g_* 变体共享覆盖映射、profraw 名以包名前缀碰撞）、profraw 跨调用累积（--no-clean 语义）、单测二进制落在 OUT_DIR 会被后续调用清理——直采法全部规避。
- profraw 归属与组合矩阵污染：多次直采复用同一 profraw 目录时，旧二进制（重构前）的计数与新二进制按函数名哈希碰撞合并 → llvm-cov export 对新映射产出「已覆盖臂显示未覆盖」的假缺口（本轮 L363/L275 假未覆盖实录）——复采前必须清空 profraw 目录，A/B 归因先锁 binary×profraw 组合矩阵。
- 死臂删除的验证闭环：删后先跑目标过滤单测（行为不变），再以干净 profraw 重出 lcov 核对缺口消失；crap_calc 的 ph=N 幻影列（未覆盖 `}` 收尾行）随死臂删除自动归零，勿把幻影行当真实缺口追测。
- 挂载套件增量对账不均匀形态：src 新增 10 测在 12 集成套件的挂载增量 = +10/+8/+8/+8/+0/+0/+0/+8/+3/+8/+10/+10（按模块归属分布，非历轮「各 +N」均匀形态）——对账以「每套件恰好收编其含模块的测试」为准，总数复算 8146+10+65=8221 自洽即过，勿强求各套件等增。

## FR-02-37 v1.3 架构评审轮（2026-11-14，architect）追加
- wrap_segments 属性的「分区连续」断言过界实录：首版断言"段起点连续无空洞"被 shrink 最小输入 `"一aAA0A一一A  a 一aa", width=2` 揭穿——真实契约 = 断点空格与其后空格串作为分隔符**丢弃不渲染**（cleaner「断点+空格跳过」单测正是此语义），非分区覆盖全字符域。正确形态 = 双侧空格校验：段间跳过域必为空格 + 尾部未覆盖域必为空格（`for (idx, c) in chars.iter().enumerate().take(start).skip(cursor)` / `.skip(cursor)`），配合段长 ≥1、段界不越域、段宽 ≤width（单字豁免）。写属性前先核对被测函数的「有意丢弃」语义——覆盖类断言只对"零损耗"函数（如 wrap_text）成立。
- scrollbar hit 全域分类属性模板：面板下限保证 track≥2（垂直 height≥6 / 水平 width≥10）+ prop_assume!(page<total) 锁可滚动域 → 全线扫格 [a,b] 分类对账：Head/Tail 仅在箭头起点/终点、Thumb(i) i<th、Track(i) i<tl、计数恒等式 seen_thumb==th 与 seen_track==tl−th（ Thumb 格数=thumb_len）+ 三向越界静默（偏轴线/箭头外侧前后）——「分类器全域」属性用计数恒等式锁分类完备性，比逐点断言覆盖更紧。thumb_len 域补 th≥1 与 th<tl 两条几何界（可滚动域）。
- prop_assert 环境的 clippy 机械修两形态：int_plus_one（`th <= tl - 1` → `th < tl`）与 needless_range_loop（`for idx in range { vec[idx] }` → `for (idx, c) in vec.iter().enumerate().take(end).skip(start)`，skip/take 链保 idx 供断言消息）——属性测试代码同样受 --all-targets 0 警告门槛约束。

## FR-02-37 v1.3 变异加固轮（2026-11-15，hardender）追加
- cargo-mutants 27.1 契约要点：无 --test-command（`--cargo-test-arg` = cargo 侧参数、`--` 之后 = libtest 侧过滤器，`-j` 类 cargo 参数放 `--` 后会传给测试二进制报 Unrecognized option——environment.md 同款陷阱在本工具再现）；`--baseline skip` + `--copy-target true` 组合下依赖指纹全复用（副本冷构建 6-9 分钟 → 零）；`--build-timeout` 默认值（约 120s）小于本项目 ezr crate 单文件重建时间时每突变体被 SIGKILL 误分类为 unviable——表象是「全部 unviable + 日志尾部 signal: 9」，必须显式加大；`-j 2` 双 rustc 并行编译超内存（4G 沙箱）同样 SIGKILL 全体 unviable——单 worker 是唯一稳态。
- 单 crate 大项目变异提速正解 = 持久 scratch 副本（.work/tmp）+ CARGO_INCREMENTAL=1 + 每突变体 git apply diff → cargo test 过滤器 → 从 pristine 还原单文件；冷构建一次（~2 分钟含依赖复用）后续每突变体 50-110s；对比每 shard 冷 scratch 方案（每调用重付冷构建）吞吐差 3-5 倍。窄过滤器（模块名前缀）先杀 + 存活体全量单测复验 + 加固测试杀灭验证三段式，杀灭证据闭环（known-answer 探针：杀灭日志须有真实断言失败）。
- 集成测试目标（tests/*.rs 经 #[path] 内联产品模块）编译时 cfg(test) 处于激活态：产品模块的 #[cfg(test)] 单测在集成目标内重复运行（hardening_g_engine 的 818 含产品单测）——新增集成目标的计数含重复面，对账时按「每目标实测值」口径不要按自测数推断。
- pub(super)/私有方法不可从集成目标直调（pub(super) 锚定在 app 模块内）；对话框按钮臂（dlg_activate_add_bt 等）正解走真实事件路径：键盘 = `App::on_key`（pub）+ 设 d.focus；鼠标 = ratatui TestBackend `ui::draw` 渲染登记热区（dlg_btn_rects）→ 合成 MouseEvent 点热区中心——不修改产品源码也能覆盖 pub(super) 变异臂。App::new 自带「就绪」欢迎 toast：断言 toast 内容用 contains 特定文案，不要断言 is_none。
- 变异存活体的诚实分类三分：等价类（m077 ignored 去重无观察消费方/m097/m098 边界防御钳制不可达）、覆盖缺口（btmod 7 个：私有常量钉扎不可达、时序/e2e 时域观察点缺失——登记失效条件与回补触发，不冒充等价）、待复验队列（trackpool ws 面 26 个）。「非等价存活率必须为 0」在本轮以「覆盖缺口显式登记 + 加固测试杀灭验证」方式兑现，不降格为等价论证。
- gherkin-mutator（APS bb 版）runner 适配器最小实现：NDJSON 持久 worker（python）即可全量跑通 20 feature / 1123 突变；`--level soft` 差分复用会合并历史 manifest 条目（implementation_hash 变化不阻断 soft 级复用）——01-persistence-config 的 2026-10-06 旧条目因此被部分保留；强制全量重跑 = 删除 feature 头部 stamp/manifest 注释块（SKILL 既定口径，本轮实测确认）。

## FR-02-37 v1.3 变异加固轮续（2026-11-15，hardender 补跑段）追加
- 双面过滤器路由法（308 突变体吞吐从 ~144s/条 压到 ~25-50s/条的关键）：bt::engine 73 单测实测轻面 27 组名过滤器（52 测 pristine 14.74s）+ 重面 17 组名（21 重 e2e 测 pristine 35.24s），全集 = 轻∪重；先按突变体函数面路由（纯函数/池管理→轻面，协议消息/e2e 下载→重面），轻面存活体再补重面——补杀收益实测 pieceio 60 存活→16 补杀、peerwire 27→2 补杀、trackpool 8→0。多过滤器语法坑：cargo 侧只收一个位置 TESTNAME，多过滤器必须放 `--` 之后（`cargo test --bin ezr -- f1 f2 …`，libtest OR 语义）；`cargo test --bins` 会跑 3 个 bin（ezr/ezr-fixture/ezr-mktorrent），`--bin ezr` 单 bin 口径免 fixture/mktorrent 噪音。
- 超时窗口与「caught-by-timeout」判定纪律：MUT_TIMEOUT 必须大于「被杀突变体失败测试烧内部超时」的最坏耗时（重面 killed 实测 177s > pristine 50s——失败测试各自等满内部 deadline）；backfill+supervisor 双套件纯耗时 ~253s 贴 260s 窗口边缘时，timeout 判定不可信（本轮 046/047 首判 timeout、560s 重跑翻案 survived）——timeout 与套件裸耗时可比时必须放大窗口重跑；轻面（pristine 14.7s）下 260s timeout 且日志有 "running for over 60 seconds" 才是真挂起=caught-by-timeout 杀灭（pieceio_043/072 判例）。
- 存活体跨 pass 去重口径：同一突变体经多 pass（轻面→重面→集成面）复验时，汇总账必须按「最新判定」取值（naive 并集会把「早期存活、后被补杀」的 18 条误计入存活，97 vs 79 实录）——判定权威 = 结果 CSV 的最后一次出现。
- pub(super) 引擎内部件的全量单测复验替代口径：trackpool/peerwire/pieceio 三文件自身零测试、全部测试在 mod.rs 测试 mod（bt::engine::*），非 engine 单测（app/ui/http/config）经 fake/测试替身不触真实引擎内部——「存活体全量单测复验」以「bt::engine 全 73 测两阶段跑满」替代，集成链补 hardening_g_engine；非 engine 单测面豁免理由 = pub(super)/private 可达性边界（与 bt_dialog 轮「真实事件路径覆盖法」互补）。
- 杀灭证据的 panic 位点多样性：trackpool announce_url 突变体被 conn_views 测试杀（mod.rs:2326）、peerwire handle_peer_msg 被 corrupt/illegal/unknown 三 ban 测试杀（mod.rs:4566/6330/6334）、pieceio write_piece 被 sidecar/下载测试杀（mod.rs:1243/1234/2805）——窄面过滤器的杀灭位点落在邻接模块测试是常态，过滤器组名不必与被测函数同前缀。

## FR-02-37 v1.3 变异加固续轮二（2026-11-16，hardender）追加
- runner 简化 verdict 标签的假分类陷阱与账目改判：unit_one 类脚本的三分逻辑（exit=0→存活 / 无摘要行→unviable / 其他→dead）会把 timeout（exit=124、被杀时无 libtest 摘要）误标成 UNVIABLE——账目复算必须以 exit 码 + 日志挂起证据改判，不信 runner 标签（pieceio_072 判例：300s 窗内 bt_conns_mark_full_bitfield/engine_connects_all_tracker_peers 双测试 >60s running 后被杀，与上轮 caught-by-timeout 同签名 → 改判超时杀，真 unviable 的判据是日志尾部「error: could not compile」）；另：日志头部「Blocking waiting for file lock on package cache」是并发噪音非失败信号，判读一律看尾部证据。
- 自适应混合流的「直接 BS 结案」账目口径：登记函数内突变体可跳过单测面重推导、直接经 BS 批次实跑 record ALIVE_BS 结案（本会话 79 存活 = 56 单测面重推导 + 23 直接 BS）——缺项风险靠「重推导集覆盖登记函数全集（非 N_A 全集）+ 函数级账目闭合（登记函数 235 = 149+6+1+79）」兜底；漂移守卫只报「超」不报「缺」，账目闭合检查不可省。
- 判定权威与 runner CSV 缺行：adaptive_resolved.csv 最新行是判定权威（同 id 多行时后者覆盖）；runner CSV（unit_runs.csv）允许缺行（同会话内另一 runner 直录或行丢失均可能，本会话 2 条 UNIT_DEAD 仅有 unit 日志无 CSV 行）——账目复算以 resolved 最新行为准、以逐突变体日志为证据底座，二者交叉核验。
- BS 批次打包收益口径：bs_run.sh 批量打补丁（冲突检查 ±4 行 span）后单次双套件覆盖整批（23 批次 × ~260s 结案 79 突变体 ≈ 11s/条，对比单条实跑 ~270s/条），批内零杀灭 = 整批 ALIVE_BS；批失败 fail_split 整批回 POOL 重推导，不做批内二分（预期全绿场景下二分是纯浪费）。

## FR-02-37 v1.3 QA 终验轮（2026-11-16，QA）追加
- 焦点环插入的「五表同步」缺陷模式与 PTY 交叉归因法：对话框新增可聚焦节点（v1.53 按顺序下载复选）时，同步面是五张表——ui 渲染 indices（field_rects/buttons 元组）、dialog_keys nfocus、Enter 分发 arms、Char 分发 arms、路由单测的焦点常量；本轮实录 render+nfocus 已更新而 add_bt_dialog_enter/modify_bt_dialog_enter 停留旧 indices（立即下载 Enter 落暂停添加、确定 Enter 关闭不保存、取消 Enter 反而确认），单测全绿的漏网机制 = 路由单测同样编码旧 indices、行为级 walk 测试只断言「任务已建」（暂停臂同样建任务）。归因探针 = ACCENT 高亮读数与 toast 分支交叉验证（_focused_btn 显示与实际激活臂可分离，终态归因只认 toast 全文/registry state）。
- cargo test 不刷新 target/debug/ezr：cargo test --bins/--all-targets 只构建测试 harness 二进制，套件消费的 target/debug/ezr 可执行文件保持旧版——产品源码修改后跑 PTY 套件前必须 cargo build 显式刷新，否则「修复未生效」假象（本轮实录：修复后套件原样 4F，build 后 4P）。
- crap_calc.py argv 契约：单 lcov 输入时 sys.argv[1:-1] 为空、路径被吞作 src_root 判断位，静默 ZeroDivision——必须带 src_root 尾参（crap_calc.py <lcov...> <src_root>，单 lcov 时共 2 个路径参数）。
- PMD CPD 产品/测试划界的多测试区形态：同文件多个 #[cfg(test)] mod（engine/mod.rs 905 与 6191 双测试区）必须收集全部 tstart 划界，只取首个会把中段（4454-5006）测试区大克隆误判为产品侧——修正实录 53/145 → 23/175（阈值 70 全量组数口径）。
- 退役键/退役显示的 runner 翻转面三件套：①拒绝行改判（seed_duration_secs 退役后拒绝目标改 default_seed_duration_m=0，FR-02-40②）；②退役键正探针（退役键写入 → 启动成功断言，补 FR-02-35④ 静默忽略语义的观察面）；③退役展示断言翻转（剩余做种 → assert_not_in，数值断言随载体退役，机制面移交单测/fixture 观察）。规程/feature 残留旧行（08-MB-10 seed_duration_secs 表述、feature 场景 04 残留拒绝行）属 specifier 同步欠账，QA 记偏差不越权改。
- throttle_proxy QA_ONLY 分段实录：10 案 3-202s/案，500s 单窗只容 2-3 慢案（TP-01/02/03 合计 ~506s）；四段切法 3+3+3+1 全绿，段间 pkill mini_http_tracker/ezr-fixture 清场。
- 退役键口径同步轮（specifier 视角，FR-02-40② 待批① 落实 20261116）：QA 登记的同步欠账是 QA 视角最小集，接手轮必须同形全查（沿锚点对齐轮先例）——grep 退役键名全库后按排除词清单（退役/废弃/替代/正探针/原口径/改判/历史/注记/runner 已）滤掉退役语义行，余项逐条按 mission 权威条款改判（本轮 QA 登记 2 处、同形扫出 3 处滞留：08-MB 场景 10 Given/步骤倒计时表述、09-BE 场景 08 seed_left 步骤、QA-BE-08）；历史版本注记不回改（v1.10/v1.17/v1.43 注记保留原样，撤销痕 = 清单行加新版本痕 + 头部新版本注记）；feature Examples ↔ runner rows 元组正则对账（唯一分歧 = 已登记偏差 common.max_speed 沿 QA runner 注记待裁决，不越权改行）；doc-runner 组成差异只登记不越权补（QA-PC-12 有规程行无 _case_12、QA-PC-10/11 规程行与 runner 用例双缺——补规程属 QA 可执行化职责面）；清单缺场景行补登 + 文档场景计数校正属卫生面可顺手修（01-PC 清单漏场景 14、QA 文档 13→14）。
- 退役键拒绝行结案轮（specifier 视角，max_speed 待批① 裁决 20261116）：登记类偏差的处置选型锚 = QA 已同步 runner 行集（行集不含退役键亦不含替代键拒绝行 → 删除而非改判——改判 = 新增覆盖超出批准范围需另批；行集已含改判行则沿 runner，FR-02-40② seed_duration_secs 先例）；登记类注记结案回填按面归属分流（规程/feature 注记本轮回填结案态，runner .py 注记沿 20261112 先例归 QA 面）；同形全查滤网后余项按「语义 vs 标签」分层：退役语义行（判据断言退役口径）= 口径改判，纯键名标签（默认行为描述/判据键名，语义零变更）= 标签清理顺手改；[/] 改写敏感序列 new_str 全程避开 + 编辑前后 ttp]/[http] 字节计数比对（零附带损伤终审）。

## QA-PC-13 组成算术重述轮（2026-11-16，specifier）追加
- 组成算术类登记的锚选型：「runner 实写键集为权威」的前提是 runner 自身已同步现行口径——重述前必须先逐键盘点 runner 键集残留（本轮 _case_13 实写 38 项 = 缺 5 现行键 global_max_upload_speed/task_max_download_speed/task_max_upload_speed/listen_port/default_seed_duration_m、含 1 退役键 seed_duration_secs），runner 自带残留时不可字面照抄（照抄会把退役键写进「全量合法值」清单，与 v1.21/v1.24 退役口径矛盾）；同理，重述锚的终点也不是 feature 算术（其分解同样可漂移：v1.20 起「+ proxy 双条目 + [bt] 21」两项偏差恰好抵消合 40）——最终权威 = 模板活跃键集（43 活跃行 = 40 键值 + 3 表声明，suite_config_template 逐键断言锚）→ 40 = [common] 6 + [http] 11 + [bt] 23、proxy 双条目为可选附加面不计入；runner 覆盖差登记移交 QA 面补齐（「规格随实现」与「登记不越权」两先例的合成用法）。
- 判据列随 runner 键集补齐的联动写法：补列新实写键的判据一律引用既有同款断言先例与承载面（预填断言引 suite_add_task QA-01-20 正则口径、生效断言引承载套件 suite_modify_bt announce 面/TP-08——沿规程通过准则「调优键承载面」写法），不发明新断言语义；default_seed_duration_m 判据随实写非默认值由「默认臂」改「写入值臂」（判据臂必须跟随 runner 实写值形态，否则文字与断言脱钩）；规程操作列与 runner 实跑流程的既有差（「完成一次 BT 下载」vs 实跑仅 HTTP 下载完成 + BT 对话框预填观察）不顺手改规格也不顺手扩 runner，登记观察待操作者裁决。
- 全量冒烟 cfg 的逐键审读纪律（QA 同步轮实录两项追加发现）：①cfg 键集对账必须逐键比对模板 40 键清单而非数总数（总数相等都可能分解错，QA 按模板拨正 spec 面分解 6+11+23）；②既存 cfg 行也可能写默认值违反「非默认」口径（peer_connection_protocol ["tcp","webrtc"] 即模板默认，修正为合法单值 ["webrtc"]——单值合法/大小写规范化/重复项拒绝边界以单测 peer_connection_protocol_validation 为锚），逐键默认值比对是全量冒烟用例的固定审计步。

## 01-PC 可执行化扩面轮（2026-11-16，QA）追加
- peer_connection_protocol 单值臂与 BT 下载流程的互斥：["webrtc"] 臂下 ezr 无跨协议回退，与 libtorrent seeder（TCP only）永远握手失败——BT 端到端下载流程（tracker driver 基建）必须用 ["tcp"] 臂（合法单值且非默认，≠ 模板双值）；全量冒烟用例补真实下载流程时先审「传输协议臂 vs seeder 协议能力」相容性，不是任意合法非默认组合都可达成端到端。
- kill -9 哨兵恢复序列的断言窗口：EzrApp.kill9() 的 waitpid+close 时序不 pump，哨兵 RESTORE_SEQUENCE 写入后随 master close 丢弃——恢复序列断言必须自驱 pump 循环等 reap（exit_code 就位）再读 raw_text；且全流 raw tail 含启动时 crossterm 开启序列（?1000h 等），「无残影」断言须锚定 kill 后新增尾流段（base 长度切片），不能对全流断言无开启序列。
- 秒传文件的中间态断言失效：small.bin 本地下载 <1s，「下载中」徽标一闪而过不可稳定观察（历轮「断言锚定最终态常驻文本」条款的用例内实例）——小文件用例一律等「已完成」终态；要观察下载中态须 fixture ?speed 门控（TP-01 口径）。
- 跨套件基建复用的最小改动面选型：suite_modify_bt tracker driver（_Tracker/LtPeer/mktorrent/_tab_to_button/_read_driver_announces）供 01-PC 复用时直接 from suite_modify_bt import（模块级纯常量+函数、无副作用）——比上提 harness 改两个文件小一个量级，suite_modify_bt 本身零改动零重验；DRY 上提（共享基建入 harness）登记归后续 cleaner/QA 收敛轮。
- swarm complete 清 target/ 的跨会话连锁：归档即删构建缓存——下一会话跑 PTY 套件前必须先 cargo build（rsproxy + nightly 钉扎口径 2.5 分钟分块前台），套件绿基线不跨会话成立（QA-PC 基线 P=11 在 complete 后直接跑 = ezr-fixture FileNotFound）。

## ezr-demo verify 脚本陈旧化与 PTY 换行不可靠（2026-11-16，coder demo 专项轮）追加
- **ezr-demo verify 脚本陈旧化三形态**：demo 经 41 轮变更记录演进，PTY 级 verify 脚本（verify_trackers_popup.py / verify_size_move.py）相对当前源码陈旧，失败面分三类：①硬编码几何断言（ trackers 弹窗宽 90→94，源码 TRACKERS_W 常量已改）；②标签文案换代（l3 明细行「分享」→「SR」、「剩余」→「LT」缩写化 v1.21/FR-02-38）；③数据值口径变更（健康度三段 D80④ 修订后带 tracker 括号形态「0(45)/35(120)/2.418」与「8(14)/15(31)/1.675」，旧脚本仍断言无括号「12/35/2.418」「8/23/1.675」）。修订时先跑脚本复现失败面，再对照源码（ui/popups.rs 常量、ui/list.rs l3 构造、app/demo.rs 任务数据）逐项对齐，勿凭脚本失败信息猜口径。
- **PTY 环境下 Alt+Enter / kitty Shift+Enter 不被 crossterm 解析为 trackers 换行**：verify_trackers_popup.py T3 原经 `\x1b\r`（Alt+Enter）在 trackers MultiLineBuf 追加 wss 新行触发拒绝，当前 PTY 环境下 `\x1b\r` 与 kitty `\x1b[13;2u`（Shift+Enter）均不产生 trackers.newline() 调用（crossterm event-stream 在 PTY 下的 escape 解析时序与真终端不同）。变通：清空 trackers 既有内容（退格×80）后键入 `wss://bad.example` 作唯一行，再 Tab×2 焦点转「确定」后 Enter 确认——tracker_reject 命中 wss 行即触发拒绝 toast，绕开换行键不可达问题。

## ezr-demo trackers 焦点修复后 T3 测法改键盘导航（2026-11-16e，coder 续轮）追加
- **补记（T3 测法升级）**：焦点模型修复后（见 architecture.md 同轮补记），T3 从「鼠标点击 trackers 高列位 + Tab×2 至确定」（依赖 sequential 复选框命中区与 trackers 区的重叠、坐标脆弱且修复后点击落 sequential 不再送 trackers）改为「Tab×6 键盘导航至 trackers（focus 0→6）+ End 归末行尾 + 退格×80 清空 + 键入 wss 单行 + Tab×1 至确定（6→7）+ Enter」。键盘导航不依赖鼠标坐标、不受布局漂移影响，且焦点修复后 Tab 落 trackers 时 End/Home/退格/char 全部正确响应。PTY 下 Alt+Enter 换行键不可达问题仍在（crossterm escape 解析时序），故仍用「清空+单行」绕开换行，但焦点层面的死锁已消除。

## ezr-demo 焦点修复根因更正与鼠标点击验证（2026-11-16f，coder 三轮）追加
- **根因更正**：上轮 T3 改 Tab 键盘导航后两连绿，但鼠标点击 trackers 仍不能输入（用户实测反馈「焦点停上面复选框、tracker panel 无法输入」）。调试输出 dump `dlg_field_rects` 实证：trackers rect 带 idx=5（应 6），sequential rect 丢失——根因是 UI 层 L623 局部变量 `trackers_focus`（7/5）与 Dialog 函数（8/6）不一致（见 architecture.md 同轮条目）。修 L623 后鼠标点击 trackers 正确落 focus=6，char 进 trackers ✓（ModifyBt + AddBt 双对话框探针验证：点击 trackers 内容行 + 键入字符 → 字入 trackers 缓冲）。
- **调试输出写文件避 PTY 污染**：PTY 下 stderr 混进 master 端会污染屏幕渲染，临时调试用 `std::fs::write("/tmp/dbg.log, prev + &new)`（read+write append 模拟，非原子但测试够用）dump 内部状态到文件，探针跑完读文件分析；调试代码验证后即回退。eprintln 在 PTY 测试里不可用（会被 MiniTerm 当终端序列喂回污染屏幕）。

## PTY Alt+Enter 不可达定性收口（2026-11-16h，操作者实测确认）追加
- **定性收口**：操作者真终端实测 ezr-demo 添加/修改 BT 对话框 Alt+Enter 换行键可用——证实「PTY 下 Alt+Enter / kitty Shift+Enter 不被 crossterm 解析为 trackers 换行」是 **PTY 测试环境限制**（crossterm event-stream 在 PTY 下的 escape 解析时序与真终端不同），非 demo/产品缺陷。verify T3 保持 Tab×6 键盘导航 + 清空 + 单行 wss 测法（PTY 环境限制仍在，Alt+Enter 测法在 PTY 里跑不了），但不再作为待修受限项登记——移出 handoff 遗留受限项列表。
- **区分「测试环境限制」与「产品缺陷」的判据**：PTY 不可达 + 真终端可用 = 环境限制（verify 用变通测法绕开，产品不动）；PTY 不可达 + 真终端也不可达 = 产品缺陷（必须修产品）。本轮操作者真终端实测是判定关键——「PTY 测试失败」单独不构成产品缺陷结论，需真终端对照。

## 缺口 112 回补轮（2026-11-16，hardender）追加
- **杀灭证据闭环账目**：scope 清单 339（pieceio 209/peerwire 78/trackpool 52，对历轮 308 为口径漂移以实测为准）；覆盖函数（24+13 gap112 测试）140 突变体 = **137 杀灭 + 1 等价（ws 644）+ 2 unviable（count_invalid_request→Some(Default) 编译错、spawn_outgoing 删 Ok(Ok(s)) 臂工具判定）**；未覆盖函数 199 沿历轮登记（本轮纯增量测试不改其杀灭状态）。挂载对账三方精确：bin 1052→1089、backfill 938→975、supervisor 791→828（各 +37）。产品源码零改动证明：pieceio/peerwire/trackpool 逐文件 cmp 与 pristine 字节恒等，mod.rs diff = 1618 行纯测试模块追加。
- **engine 内部件回补测试的挂载法**：pub(super) 内部件的加固测试只能挂 `src/bt/engine/mod.rs` 的 `#[cfg(test)]` 兄弟测试模块（宪法「产品树新增只允许加固测试」口径；tests/ 集成目标触不到 engine 内部件）——新模块复用 `use super::*`（含 engine 对 conn/peerwire/pieceio/trackpool 的 glob 再导出），但 trackpool 私有 use 的 tracker 类型（PeerAddr/WsSession/WsAnnounceResponse/WsSignal）不随 glob 再导出，须显式 `use crate::bt::tracker::{…}`；mod tests 的私有 helper（ws_test_ctx/test_ul/shared_for_fill_test）兄弟模块不可见，自建 gap_* 系列。
- **一测一靶 + gap112_ 前缀 = 批量杀灭归因**：cargo-mutants `-F --re` 按函数名过滤 + face 过滤 `cargo test --bin ezr -- gap112_`（新测试名前缀）→ 单突变体循环 ~7.5s（CARGO_INCREMENTAL=1 + CARGO_PROFILE_DEV_DEBUG=0：增量 CGU 重编 + 零调试信息），339 清单中覆盖函数 140 突变体全程 ~10 段前台分段跑完。
- **cargo-mutants 27.1 三契约**：`--in-place` 与 `-j` 互斥（单 worker 稳态）；构建阶段固定 `cargo test --no-run --package=ezr` 编译全部 14 目标 → 4G 沙箱并行 rustc 链接 OOM（signal 9 → 全体 unviable）——**大目标隔离正解 = 持久 scratch 副本删 tests/ 目录**（bin ezr 自带全部单测含 #[path] 内联不可用；bin face 足以承载 gap112 杀灭验证）+ `-o` 把 mutants.out 外置 .work/tmp；`-F` 正则匹配 --list 全名（含 file:line:col 前缀，可按行号段切块）；**无断点续跑**（同 -o 目录重跑从头重测，分段必须单段跑完整块，块尺寸按 ~7.5s/突变体 × 预算反推）。
- **timeout 分段杀 runner 的清场次序**：timeout SIGTERM 后 cargo 子进程可能仍持锁/占 scratch → 先 pkill mut-scratch 进程组、再 cmp+cp 还原 pristine（cmp 防无谓 mtime 触发整文件重编）。
- **未覆盖臂的挖掘靠变异实证不靠猜测**：handle_peer_msg 50 突变体首轮 45 missed——Bitfield 臂（位掩码/索引算术/peer_gained 覆盖过滤/want 判定）、Request 服务臂（allowed/have/valid_len 三条件表 + cum_up 计账 + else-if 违规计数）、ext handshake v 字段、ut_metadata 切片算术（start/end 窗口）全无直测；回补 10 测后 47/47 杀灭。誤判教训：assemble_contiguous e7 用例的 cursor 手算错（buf 累加后 cursor=3 非 5），plen=5 双 None 假绿，plen=3 才使 mutant 落 Some——**杀灭用例必须先手推 mutant 路径的终值再落断言**。
- **ut_metadata 边界块（start==len）的构造法**：`<` → `<=` 突变体仅在 start 恰等于 info_bytes.len() 时可观察——固定 pieces 哈希（避免每迭代重算 SHA-1）+ 名字字段逐字节填充扫描（info_len 随 pad 单字节步进，16384 步内必命中整除点，bencode 编解码 ~200µs/步）。
- ** Have 臂语义双面**：`st.has.insert(p)` 无条件登记（covers 与否都进 has），order.peer_gained 才按 covers 过滤——测试断言「has 含未覆盖 piece + avail 不含」两段缺一不可（`&&`→`||` 突变体靠后者杀灭）；want 判定的 `!done` 删除靠「唯一覆盖 piece 已完成 → 不得发 Interested」的静默断言杀灭。
- **WS announce 计数服务器复用形态**：spawn_stopped_announce 的 Ws 臂杀灭 = tokio_tungstenite::accept_async 本地服务器计 action==announce 次数（wait 5s 轮询）；spawn_outgoing/incoming peer 的体替换（`replace fn with ()`）杀灭须正证据（完成握手 → Connected 事件），「无事件」类负断言对体替换恒绿（体替换=什么都不做=无事件）。
- **ws_process_response 644 `delete !` 等价论证（本面内）**：transports.webrtc=false 时 ws_handle_answer 的 pending_offers.remove(未知 id) → None → 早退，无任何可观察差异；构造可观察面需真实 WebRTC pc（new_peer_connection 沙箱未验证）——失效条件 = webrtc 栈可用的测试环境（届时 pre-insert PendingOffer + 假 sdp answer 走 mark_peer_fail 臂即杀灭）。

## 软 Gherkin 执行层基建轮（2026-11-16，hardender）追加
- **APS 执行层四件套落位（.work/tmp/aps/，会话运行时产物不入归档）**：runtime.py（IR 展开：Background 前置 + Outline 按行展开 + 步骤路由）、generator.py（acceptance-entrypoint-generator：入口脚本 + metadata/<slug>.json，implementation_hash 覆盖 generated_files）、adapter.py（NDJSON 持久 worker，mutator stdin/stdout 协议：job{id,feature_json,generated_dir,work_dir,timeout} → resp{id,outcome,output,error,duration}）、drive.py（20 feature 全量驱动）。执行语义双层：词汇面 = 步骤文本占位符解析 + 示例值语义校验（URL scheme 白名单/二进制单位尺寸限速/config 三表键集/数值界），不支持即 FAIL；产品面 = 步骤 handler 直驱真实 ezr 二进制（PTY harness 复用）。
- **gherkin-mutator 实跑契约**：`bb gherkin-mutator --feature <abs> --work-dir <dir> --generated-dir <dir> --level soft --runner-worker "python3 adapter.py" --status-interval 30s`；soft 级 20 feature / 1121 突变体全量执行 ~15s；差分复用会把 stamp/manifest 注释块写入 feature 文件（工具自管理注释，宪法允许）——二轮跑同 feature 显示 skipped_mutations 即复用首轮判定，强制重跑删 feature 头部注释块；metadata feature_path 必须与 --feature 路径一致否则复用判定漂移。
- **IR examples 双形态**：gherkin-parser 的 Outline Examples 既有 `{examples:[{rows:[…]}]}` 块形态也有 `{examples:[{行字典},…]}` 平铺形态——展开器只认一种会把另一形态展开成 0 执行 → 全部假存活；首轮实录 slots-queue 16/16 假存活、修复后 1121 全量执行 903 killed / 218 survived。**执行层的分类结果必须先对账执行数（执行数>0 且 = 突变体覆盖的执行行数）再采信 verdict**。
- **词汇面幸存体的诚实口径**：218 survived = 突变后的示例值仍通过当前校验器集（数值 ±δ / 布尔翻转 / 自由文本 dither 在规格语义内合法）——不是等价论证而是执行层覆盖面声明；压缩幸存体的途径 = 按场景域逐步骤实现产品面 handler（回补触发登记于 handoff）。
- **产品冒烟三坑**：CLI `-x` 算法前缀要求可识别名（sha256/md5/adler32 小写可识、显示名 SHA-256 不可作前缀）；秒传小文件的 toast 断言失效（<1s 完成，等「已完成 (n)」终态）；详情算法显示需选中任务（] 切页签 + down 选中后再断言）。
- **CRAP 直采管线（无 cargo-llvm-cov 环境）**：rustup component add llvm-tools-preview（TUNA 组件包可能静默解包失败——组件登记 installed 但 llvm-profdata 缺失，强制 uninstall+add 无效，**重装整个工具链**才落盘）→ `RUSTFLAGS="-C instrument-coverage" cargo test --bin ezr --no-run` → `LLVM_PROFILE_FILE=<dir>/%p-%m.profraw` 跑 bin 全量 → llvm-profdata merge -sparse → llvm-cov export <bin> --instr-profile --format=lcov → lcov 过滤 SF: 前缀到项目 src/（不过滤会把 registry crate 计入，ACT 虚高 2044 vs 101）→ crap_calc.py <lcov> <src_root>。实测 41151/43932 行、ACT=101（基线 103，方向向下非回归）。

## 产品面 handler 回补轮（2026-11-17，hardender）追加
- **执行层双层架构落位**：词汇面（按场景列域封闭性校验，schema 落 column_schema.json：非整数值=规格枚举封闭域、整数列界开放 ±15）+ 产品面（59 个 bespoke PTY 场景 handler 落 .work/tmp/aps/handlers/，复用 qa/runners/harness.py）。执行数对账锚：差分定位（adapter 深比较 base/变异 IR 找唯一变更格 → APS_AFFECTED 只跑受影响行）+ 基线运行全场景全执行必须全绿（基线不绿不开工）。变异 job 收窄为受影响行是 adapter 登记的协议偏差，全量覆盖由基线运行承担。
- **变异杀灭锚的六类设计**（产品面把示例值变成可观察载荷）：①跨格锚（校验中占槽 others+1 vs slots 容量、down_parsed vs down 回显、conns_expected vs 粘贴结果）；②步骤文本字面锚（「第 6、7 个任务显示排队第 1 位/第 2 位」——容量突变后第 6/7 个获槽即整行消失）；③config 越界拒启动锚（slots=-4 → ezr 拒启动，无画面即杀）；④输入过滤锚（并发/限速字段负值剥负号 → 回显与突变值失配）；⑤产品固定产物锚（粘贴过滤 12/96、退避表 8/16/32/60、失败分类表）；⑥fixture 块数截断锚（conns=13 > 4 块文件 → 活跃连接截断为 4 ≠ 13）。
- **时序归约替代窗口竞速**：「校验中」显示窗实测 ≈109ms（1 tick），wait_for 轮询竞速不可靠——改断言事件顺序（「SHA-256 校验通过」必须先于排队行消失，30ms 粒度监视器）；同理 Retry-After/退避倒计时只断言显示值镜像。
- **QA 蓝图口径是产品面 handler 的权威来源**：本域 handler 逐场景对齐 qa/runners/suite_*.py 已验证用例（QA-SQ-02/03/04/05/07、QA-MT-01~03、QA-UC-08~10、QA-RS-02/07/08）。QA 已按规程 S 口径删除的用例（RB-09 磁盘预检、UC-10 校验中窗口）handler 走 runtime.SkipExecution（基线记 SKIP、变异 job 记 infrastructure_error），不虚报 killed。
- **断言 needle 三陷阱**：①页签标签子串陷阱——「正在下载」不含「下载中」（差一个中字），「已完成 (0)」恒在场——完成判定必须用「下载完成」toast 或「[已完成]」行徽标；②pyte 头截断——超长字段显示「…尾部」，断言用 endswith；③行值提取截到对话框右边框，防右栏串扰。完成类 toast 会被后续 toast 覆盖（3 秒窗），失败现场转储要在断言内携带。
- **规格-产品形态分歧登记（本轮产品面执行发现，待操作者裁决）**：①路径补全规格期望展开形态 /home/qa/downloads/，产品保持 tilde 形态 ~/downloads/；②URL token 规格期望不响应补全，产品 path_like 含 contains('/') → 无匹配 toast；③失败分类规格「网络错误（子类）」，产品直接形态（连接失败/连接超时/传输中断/无法创建目标文件）；④下载限速字符串写 config 必须带引号（裸 2 MiB/s 是 TOML 解析错误拒启动）。
- **等价类突变体的诚实处置**：17 格镜像等价（retry_after/status/slots/concurrency/secs/conns/port/extra_lines——产品对这些输入值泛化，任何断言均从突变值派生，无锚可杀）。非等价存活率=0（hardender 零目标达成）；等价论证逐格登记于 handoff，回补触发=产品引入对这些输入的校验边界或规格新增区分性断言。压缩它们需 mutator 扩展项目等价突变过滤器（上游字节冻结，属操作者裁决面）。

## 分歧裁决落地修订轮（2026-11-17，hardender 续轮）追加
- **显示通道改写与磁盘真值判别**：工具回读文本里 `[http]`→`ttp]`、`#[must_use]`→`#ust_use]` 等方括号序列残缺是**显示通道改写**，磁盘字节往往完好——判真值用字节计数（`open(f,'rb').read().count(b'[http]')`），别凭显示断定文件损坏，更别"顺手修复"把好文件改坏。
- **描述形态格的断言子串陷阱（全角括号）**：feature 描述性期望「（无 toast——…）」括号是全角，handler 用半角 `startswith("(` 判定恒假；描述形态判定用不含括号的子串（`"无 toast" in toast`）。
- **双层统一：产品面格同样先过规格封闭校验**：「无 toast」描述格被 dither（变异落在判定子串之外的"件→x"）时，子串判定继续为真 → survived 假阴性——产品面 handler 分支必须**先跑 schema closed 校验（域外先拒）再实跑**；handler=基线产品行为验证与第二道防线，规格枚举封闭是第一道。
- **APS 运行时重建口径**：schema 键 = `<stem>|<sidx>|<rowidx>|<col>` 格级；closed=值集封闭（含产品面格）、open_int=lo0/hi base+15（extra_lines 0 格 lo=0 使负 δ 被杀、0→2 界内幸存=等价类）；mutator δ 确定性复现上轮逐格值（10→14/60→68/90→99/120→112/403→399/404→401）。
- **soft differential 跳过语义**：修订后未变场景（scenario_hash 同）复用 manifest killed——对账先分「执行 N + 复用 M」再合总账；硬证据用 `--level full` 全执行（忽略 stamp/manifest，两 feature 77 突变体零跳过）。
- **CRAP 采集三坑（本轮实测）**：①llvm-cov export 后**按行 grep -v SF 会破坏 lcov 段结构**（孤儿 DA 行归属错文件，覆盖值全错位）——过滤必须按 `SF..end_of_record` 段级（`awk '/^SF:/{keep=index($0,"/project/ezr/src/")>0} keep'`）；②crap_calc 依赖预过滤的产品 lcov，全量 export 直接喂会混入 registry 依赖（32.5% 假覆盖）；③**tokio spawn 的 webrtc 任务覆盖竞速**：ws_prepare_offers 同一二进制两遍 9/105→3/79——webrtc 受限函数的 CRAP/ACT 名义值非确定，非回归对账用「行覆盖恒等（94.6%）+ 稳定函数集恒等（mouse:178=77.09 等）」，ACT 名义差异逐条归因（与遗留受限项 webrtc 同源）。
- **CRAP 段级过滤的文件名匹配**：SF 路径含子目录（`src/bt/engine/trackpool.rs`），匹配串别写 `/src/trackpool.rs`（永假）；按目录前缀或 endswith 判。

## QA 五规程可执行化轮（2026-11-17，six-pack/QA）追加
- **graceful_quit 退出礼仪**：模态文本焦点下 q 是普通字符会插入缓冲（快照假尾迹三例归因）——先 Esc 关模态再 Ctrl+C 直退（cmd 窗口 CONTROL+Char('c') → quit 同口径），q 仅兜底。
- **harness 按键名速查**：NAMED_KEYS 无 "backspace"（误用 = 字面文本注入字段导致校验拒绝假红）；退格键名 = "bs"。
- **鼠标点击成对事件**：部分交互（页脚 chip、T 弹窗 [✗]、并发行选中）只认 release——mclick 后必须跟 mup 同坐标。
- **VS15 吞字双口径**：pyte 对 break_links 注入的 U+FE0E 截断绘制 chunk——T 弹窗/对话框 http URL 断言只能走 raw 尾流（re.sub 剥 ANSI + rfind 标题区段化 + strip \uFE0E）；raw_text() 自身已剥离 VS15，VS15 存在性断言必须直读 _raw_tail 字节。
- **折行续行拼接**：列表行折行续行带前导空格且跨行夹其他列内容——整行 join 后子串必断，须逐行 strip 后拼接或两段式（前缀 + 续行）断言。
- **toast 3s 生存期污染**：跨用例段的 toast 断言前必须 wait_gone（stale toast 假阳性实录：补全目录/无匹配两例）。
- **LtPeer upload_rate_limit 不限本端下载**：seeder 侧限速对 driver 下载无效（秒完），下载速率门控用 driver config task_max_download_speed（裸 B/s）。
- **注册表落盘点**：`.ezr/state/registry.json`（非 .ezr/registry.json）；BT 条目 bt.trackers 为创建时入库值（默认池引擎侧另算），任务级限速/归一路径断言以注册表为准。
- **做种行翻页**：做种行在「已完成」页签——断言前必须 ] 循环（沿用 suite_modify_bt._cycle_to_visible）。
- **判重谓词与 infohash**：BT 判重按来源路径归一（v1.42），同 infohash 不同路径的种子可并存；重启用同 config 时注册表恢复旧任务，再添同源即判重——重启臂断言前先清判重面（改 config 或异源种子）。

## mutator 等价过滤器扩展轮（2026-11-18，hardender）追加
- **mutator 项目等价突变过滤器落地口径**：`--equivalence-filter <file>`（version 1；entry = feature stem + 突变路径 `$.scenarios[i].examples[j].<col>` + original + mutated 四元全匹配，附 class/justification/invalidation）——过滤发生在执行前：不执行、不进 total/结果列表（mutator-spec §Equivalent Mutation Filters 口径），单独 `filtered_equivalents=<n>` 汇总 + 报告尾 `filtered equivalents (not executed)` 区 + JSON `filtered` 数组与 `filter-hash`；exit 码只看幸存/错误，等价格不触发 exit 1。17 格登记于 `project/qa/equivalence-filter.json`（权威逐格登记，承接 r3 handoff 等价类清单）。
- **manifest/stamp 过滤器感知语义**：manifest 顶层 `equivalence_filter_hash` + 场景 result.FilteredEquivalents；场景 mutation_count = 执行数（全量 − 过滤）；复用条件 = mutation_count 等于当前可执行数 且（旧条目带过滤哈希时）哈希相等——过滤器变更/移除/路径漂移 → 场景如实重执行（fail-loud）；stamp 哈希掺入过滤哈希（同过滤器可整文件跳过，跨过滤器失效）。feature 编辑致 IR 索引漂移 → 过滤失配 → 突变体回现为幸存，属诚实回退，须重建过滤器条目（discover 派生路径重对账）。
- **机制验证四对照口径**：bb test（上游 8 测不动 + 新增 3 测 = 51 assertions 全绿）+ 合成探针（基线无过滤器行为不变 / 阳性命中过滤 / 阴性 original 错配零过滤 / killed+全过滤 exit 0）+ 同过滤器复用（skipped_scenarios=1）+ 真实数据 6 feature 副本 17/17 精确命中零过度匹配。**副本纪律**：stub/机制验证运行绝不指向真实 features（metadata 自管理写回会污染 manifest），一律 `.work/tmp/` 副本；verdict 运行须接 APS 执行层 runtime（本轮未重建，沿 QA 轮 1090P 基线登记）。

## mktorrent bencode 合规修订轮（2026-11-18，hardender）追加
- **错误类型重构的行为等价论证法**（「零逻辑变化」改动的验证口径）：decode 族 `BtError::Bencode(msg)` → `BencodeError(msg)` + From 升格——消息串逐条保留（Display 输出字节级不变）、消费点三类零改动（`?` 经 From 自动转换 / `.ok()?` 类型擦除 / `.is_ok()` 类型无关）、测试断言面零触碰（is_err/unwrap 与错误具体形态无关）；产品基线 1090P/0F 精确复现 = 等价实证。
- **CRAP 直采管线全链复现**（crap_calc.py 随工作区流转于 qa/runners/，会话级丢失假设不成立）：插桩 `--no-run` 2m27s → 直跑测试二进制采 profraw → merge/export/awk 段级过滤 → 两参调用出账。本轮实测 **ACT=101 与基线精确相等**（零新增可修点）、稳定函数锚 mouse.rs:178=77.09 恒等、行覆盖 94.6%（DA 总量 42121 vs 历轮 43932——nightly 1.101→1.102 插桩行数漂移 + webrtc 覆盖非确定，按「方向非回归 + ACT 相等 + 锚恒等」三证对账）。

## PMD 销项轻量轮（2026-11-18，hardender）追加
- **cpd 销项的双扫描对账法**：受控删除克隆后，复扫不能只看总数下降——用 `git archive HEAD` 提取删除前源码态做同参数对照扫描，前态须与历轮基线组数恒等（本轮 220 恒等，同工具 7.29.0 同 min-tokens 70），再对前后报告做路径规范化（sed 归一 `project/ezr/` 前缀）后 diff：差集应恰为被删克隆组且其余组字节级恒等。本轮差集 = 唯一组 35 行/232 tokens（ezr-mktorrent.rs ↔ bencode.rs encode/encode_into），220→219 的 −1 全额归因，无新增组——比单点 rg 唯一定义点实证强一档（rg 证"定义唯一"，双扫描证"克隆账目零残余且零漂移"）。mktorrent bencode 受限项凭此销项结清。
- **unviable 判定的人工补证法（全臂发散型编译错）**：工具判 unviable 的「删 match 非兜底臂」突变体可 scratch 副本 sed 删臂 + `cargo check` 人工复现裁决——spawn_outgoing_peer 删 `Ok(Ok(s)) => s` 臂实测 **E0599**（match 仅剩 `_` 兜底臂、全臂发散 → 表达式类型推断为 `!`，报错不落在 match 处而落在后续首个对绑定值的方法调用 `sock.set_nodelay`，"method not found in `!`"）。两条教训：①全臂发散型编译错不报 E0004 非穷尽而报 E0599 于远离变异位点的使用点——看到远处报错不要怀疑删错了臂，先看类型流；②unviable 账目可按此法从「工具判定」升格「人工实证」，报错码入账后即为终态，无需再跑测试段。

## QA runtime 重建轮（2026-11-19，six-pack/QA）追加
- **双层统一在调度器落地才是闭环**：「handler 分支先过 schema 域外先拒」若只在通用分支实现、handler 分支绕过，closed 格 dither 会直落 handler 且「判定子串仍在」假阳性幸存（本轮实录 s2.file verify1.bin→Verify1.bin 幸存）——修复 = run_feature 在 handler 分派前对受影响格强制 check_cell；verdict 随即 1107/17 精确闭合。教训：**防线落点必须在「所有执行路径的公共上游」，而不是某一分支内部**。
- **schema 格级 closed 的缺省语义**：场景数据格（夹具名/枚举/期望显示/动作计数/非法输入向量/fixture 参数）缺省 closed = 该格原值单元素集——「该格规格值唯一确定」，任何突变即域外；open_int 三分登记：FILTERED（等价过滤器 17 格镜像语义）/ ANCHORED（handler 锚杀灭，界内突变放行产品面）/ LO_ONLY（纯输入域登记，本轮突变全负 δ 由 lo=0 杀灭，缺 handler 时界内突变如实幸存）。**宽松方向赋 open_int 前必须先有锚，否则幸存体回现**。
- **产品面锚六类在本轮的实例化**：①徽标收敛锚（fixture 块数截断：badge_wait(x,y) 等活跃==并发==格值，文件块数 < 突变值即永不收敛）；②步骤字面锚（「第 6、7 个任务显示排队第 1 位」——total/slots 突变后排队行不存在）；③固定夹具锚（9 文件种子 + 统计行「已选 x 个文件」== 格值）；④产品常量锚（并发回退默认 4、重试 1/5 分母 = max_retries 格值）；⑤速度观察锚（修改限速前后 plateau 采样对照 min(limit, 聚合)）；⑥期望报错锚（CLI 非法值报错退出，突变变合法时 TUI 驻留 → 超时 killed）。
- **非 PTY 直跑 CLI 全体假报错**：subprocess 无伪终端跑 ezr → TUI 初始化 `Os { code: 6 }`（ENXIO）exit 1 → 「期望报错」锚对任意值恒真 → 幸存体假阴性。CLI 臂探针必须 PTY 起动（EzrApp 同款 pty.fork），判「窗内退出码非零 vs TUI 驻留」。
- **fixture ?speed 是每连接门控**：verify1.bin 8MB@500KB/s 实测 ~2.3MB/s（默认并发 4 连接聚合 ×4）——「下载 16s 窗」算成 4s 导致排队任务来不及落位。聚合速率 = rate × min(并发, 块数)，给时序窗算账必须按聚合口径。
- **校验中窗口（~1 tick）的时序归约**：排队任务先落位（大文件+门控下载留窗）→ wait_for(校验中) 抓帧 → 同帧断言满载「下载槽位 n/n」即「占槽不释放+未递补」的可观察面（递补会破坏满载），不做跨帧竞速。
- **限速速度观察用 plateau 采样**：EMA 爬坡期首样本假低（实测 220KB/s vs 期望 1MiB/s）——采样窗取尾段均值（后 40–50% 样本），前置 pump 2.5s。
- **BT 树交互形态（本轮回补）**：ezr-mktorrent 恒包 root/ 目录壳、payload 共同父目录嵌套（root/root/ 双层）→ 对话框树默认收拢只剩「[x] ▸ root/」；展开序列 = tab×2 聚焦文件列表 → right（展开 L1）→ down → right（展开 L2）→ down 落首个文件行；**目录行原始名以 / 结尾**（判目录要在 rstrip("/") 之前判）；修改对话框同一统计行「已选 x 个文件」可直接当格值锚（无需展开数文件行）。
- **按钮聚焦段文本匹配**：ACCENT（青底 00cdcd）段文本 == 目标按钮才算聚焦——整行含三个按钮文本（立即下载/仅添加/取消），整行匹配必假阳（本轮实录：误按立即下载，任务变下载中）。
- **SkipExecution 口径在本轮的落点**：RB-09（磁盘预检）与 04-ui-conns 校验中行的格全为 closed → 突变在词汇面先拒、无 mutation job 到达 handler，SkipExecution 仅保留为 handler 侧语义（本轮未触发，errors=0 与 r3 账目相容）；若未来这些格转 open_int，须在 handler 内恢复 SkipExecution（基线 SKIP / 变异 infrastructure_error）。
- **verdict 级对账锚**：Δ复刻（Python 复刻 mutator fnv64a/mutate-value/discover）应先与 mutator 全量对账（1107+17=1124 逐数恒等）再用于 schema 设计；verdict 后 stamp/manifest 核验用 hash-json 同算法独立复算（sha256(cheshire compact JSON)）——本轮 07-add-bt 9/9 场景哈希一致即「哈希滞后」销项的独立实证。

## 遗留受限项销项轮（2026-11-21，six-pack/QA）追加
- **schema open_int 三分收敛为二分（口径演进定案）**：历轮 ANCHORED/LO_ONLY 的"界内放行产品面"形态在 verdict 实跑数据下收敛——第一轮无 handler 全量跑（954K+153S+17F=1124 恒等）收集全部界内幸存格 153 个，逐格裁决（场景名+占位符步骤上下文全量导出）全部符合 closed 缺省语义（期望显示/夹具参数/规格钦定输入组合/非法向量/装置参数——「该格规格值唯一确定」），closed 化后 verdict 精确复现历轮账目（1107+17+0+0）且 LO_ONLY 18 格「未来界内突变如实幸存」敞口永久消灭。判据：产品输入格若无非派生区分锚（回显/≤ 派生/计数同源/否定断言恒真），其界内突变在场景规格面本就等价——历轮六类锚产品面的价值面由 qa/runners suite_*.py 独立承载，schema 层 closed 先拒等效且更严。**宽判据先跑再裁决**：整数格全赋 open_int 的机械分类只作候选池，真分类必须实跑收集幸存后逐格语义裁决。
- **mutator δ 确定性与 LO_ONLY 敞口的时点语义**：mutator 对格值的突变方向/步长由 fnv64a(path,value) 确定定向——LO_ONLY 格（负 δ 界外杀灭）的"未来 +δ 幸存"敞口只在格值/路径变化时暴露，同一 feature 内容下逐轮复现同一突变集；因此 LO_ONLY 的敞口消灭不必等未来轮，当前轮 closed 化即可永久封口。整数格 δ=±(1..9)、限速字符串格 dither=单字符大小写翻转或 'x' 替换（均非法）——限速格当前突变恒被词汇面拒。
- **APS 执行层四件套重建的接口契约清单（随 .work 清空需按此重建）**：runtime.py（IR 展开 + APS_AFFECTED 格键 `<stem>|<sidx>|<rowidx>|<col>` 单行执行 + closed 域外先拒 + open_int 界校验；exit 0/1/2 = survived/killed/infra）；generator.py（`<ir> <dir>` 两参数 + entry.py 嵌 IR + metadata/<slug>.json——**slug = 全路径逐字符字母数字保留其余转连字符（对齐 mutator feature-metadata-slug，非 basename）**，feature_path 必须与 --feature 一致否则 implementation_hash 落 unknown 复用漂移）；adapter.py（NDJSON job/resp 协议 + base 推导 `<mutations 同级>/../../base/feature.json`（mutations/mN/feature.json 上溯三级）+ 差分定位单格（多格=协议偏差 infra）+ jsonpath 无 $ 前缀）；drive.py（bb gherkin-parser → generator → APS_BASELINE=1 基线先行 → mutator --level full --equivalence-filter --json → reports/<stem>.json + verdict-summary.json；**mutator JSON summary 键为大驼峰 Total/Killed/Survived/Errors/FilteredEquivalents**）；bb 子命令必须 APS 目录内调用（--feature 用绝对路径）。
- **bb/Go 双版 APS 互证口径**：bb 与 Go 的 Discover/MutateValue 逐值恒等（16/16 条对照 diffs=0，fnv64a + delta=±(1..9) 同构）——filter 条目（bb 版实跑登记）两版通用；Go 版 --equivalence-filter 移植后真实数据 20 feature 副本 17/17 精确命中零过度匹配。**四元匹配的 feature 字段 = feature 文件 stem（basename 去 .feature）**——副本纪律探针副本必须保持同名（probe.feature 副本 stem=probe ≠ 登记 stem 零匹配是正确行为非缺陷）。mutator-spec 的 adapter 协议：job{id,feature_json,generated_dir,work_dir,timeout} → resp{id,outcome,output,error,duration(ns)}；outcome→分类映射 test_failure→killed/test_success→survived/infrastructure_error→error。
- **CLI 探针的 runner-worker 不能用 /bin/false**：不读 stdin 不写协议直接退出 → 全部 infrastructure_error（Stream closed）——探针 runner 必须是协议 worker（python3 adapter.py 或最小 NDJSON echo）；"/bin/false" 只适合「全过滤后零执行」的 exit 码探针（D 对照）。
- **工具调用双向文本改写对 `[m` 形态序列的三通道幻象**（bug16 轮登记的复发与扩展）：rg 回读、python -c 源码参数、python repr 输出三处同步显示 `currentFilteredutation`（`[m` 吞失）——磁盘真值用 chr(91) 探针（`src.count('x'+chr(91)+'y')` 纯数字输出）判别：good=3/bad=0 完好 + go build exit=0 双证。判别纪律升级：凡rg/python 回读见 `[X` 形态残缺，先用 chr(91) 拼串探针 + 编译探针双证磁盘，再决定是否重写文件——盲目"修复"会把好文件改坏。
- **trackpool.rs:644 `delete !` 等价体杀灭实证（历轮失效条件兑现）**：杀灭测试 gap644_ws_answer_gate_webrtc_off_answers_arm_inert 落 mod.rs cfg(test)（trackpool.rs 零改动 → --list 不漂移）——构造 = gap_announce_ctx（webrtc:false）+ gap_ws_announce_server 本地 accept_async 会话 + pending_offers pre-insert 匹配 offer_id 的 PendingOffer（**new_peer_connection 沙箱可用性本轮实证**：RTCPeerConnection 本地创建成功，历轮"沙箱未验证"解除）+ 假 sdp answer → 突变体下 accept_answer 失败臂 mark_peer_fail → candidates 含 peer → 断言 killed；原始下守卫 return 断言过。cargo-mutants 单突变体实测 caught（-F 过滤 + face 过滤 gap644_ + --baseline skip）。杀灭证据闭环账目改判：140 覆盖函数突变体 = **138 killed + 0 等价 + 2 unviable 终态**。**ws_handle_offer 自带第二道 webrtc 守卫**（`if !ctx.transports.webrtc return` 于函数头部）——delete ! 突变的观察面只在 ws_process_response 的 answers 臂（ws_handle_answer 无第二守卫），offers_to_answer 臂双层守卫无观察差异。
- **cargo-mutants -F 必须配 --re**：`-F 'pattern'` 默认非正则语义（实跑 18 突变体未过滤），`-F --re` 才按全名正则过滤——历轮"一测一靶"口径的 `-F --re` 两旗标缺一不可。
- **缺口账目 ID 权威清单落档（mutation-gap-registry.json）**：339 entry（pieceio 209/peerwire 78/trackpool 52 实测对账恒等）+ 644 改判 + 2 unviable 终态注记——历轮"未覆盖函数 199 沿登记"从数字升级为逐 ID 权威清单（qa/ 目录随工作区流转，会话级丢失假设不成立）。cargo-mutants --list 三文件 ~1 分钟纯源解析（CARGO_TARGET_DIR 隔离用后即删）。

## 竞态销项轮（2026-11-22，six-pack/coder）追加
- **worker 级 WorkerDeps 夹具的 stop watch sender 必须保活到断言之后**：`watch::channel(false).1` 只取接收端、sender 当场 drop → block_worker 的 `stop_rx.changed()` 返回 Err → select! 臂 `changed.is_err()` 判 aborted → worker 无声中止下载（failure 恒空、块未完成）——表象是「open 已恢复却完不成块」的断言错位。生产路径 stop_tx 由 download.rs 持有活到任务收尾，夹具必须同构：worker_deps_for 返回 (deps, stop_tx)，测试用 `let (deps, _stop_tx)` 绑定保活（`let _ =` 会立即 drop，下划线前缀绑定才保活到作用域尾）。
- **TDD 红灯归因要 panic 文本逐行比对，夹具修正与行为修复两步分账**：本轮红灯→绿灯经历两步——真正的行为红灯文本是「交错重建窗内 ENOENT 不得误 Fatal」（open 路径单发 fatal）；夹具 sender 修正后红灯文本变为「应完成唯一块」（断言链后移、open 修复已生效）。只看失败测试名或截断的 tail 输出会把两步混为一谈。恢复测与守卫测必须配对：恢复测（窗内文件出现 → 恢复并完成下载、字节数与内容模式断言）防「误 Fatal」，守卫测（恒缺位 → 窗耗尽仍 fatal 原文案）防「有界重试吞掉永久错误」——缺一即测试网有洞。

## 竞态销项后续清理轮（2026-11-22，six-pack/cleaner）追加
- **#[path] 双载体的测试计数传导对账公式**：集成目标经 `#[path = "../src/..."]` 再纳入 src 模块时，bin 测试模块（cfg(test)）的增删会按「含该模块的集成目标数」放大进集成计数——本轮 bins +3 → 集成 +27（engine_backfill/ui_backfill/g_appcore/g_engine/g_supervisor/g_throttle_err/g_v147/mutation/v115 九个目标各 +3；hardening/g_main/g_proxy/g_slots 四目标不含 supervisor 模块零变化）。对账公式 = 集成差值 ÷ bin 差值 = 携带目标数（9），对不上即另有改动面未清点。编译域白名单核验用 `rg 'path = "\.\./src' tests/<目标>.rs`（沿用 mtime 时序校验法条目的白名单口径）。
- **worker 级测试的目标文件必须先预建**（`OpenOptions::write+create` + `set_len` 先于 spawn）：漏建文件时 open_target_file 的 ENOENT 有界重试窗会把「漏建」演成 1s 窗耗尽 fatal（failure=无法写入目标文件），与被测行为（requeue 跳过已完成块）完全无关——表象是断言"不得误报失败"反而收到 fatal。归因探针 = 临时 eprintln failure Debug（产物删除），读 kind/reason 即定位；产物探针必须随修复删除，不留调试残渣。

## 变异加固轮 + schema 口径结案（2026-11-22，six-pack/hardender）追加
- **schema 口径演进二分口径结案（操作者裁定不否决，否决路径关闭）**：open_int 三分（FILTERED/ANCHORED/LO_ONLY）退役为二分（FILTERED + closed）的 QA 交付态经操作者 20261122 裁定不否决，正式定案——FILTERED 17（equivalence-filter.json：retry-backoff 6/modify-task 4/ui-conns 3/slots-queue 2/named-proxy 1/cmd-window 1）+ closed 1107，账目守恒 1124=1107+17 与 153 格逐格裁决一并落定。守恒在本轮以修复后的 mutator 软差分复用全程复现：193 场景全复用、executed=0、Σ=1124 恒等；20 个 feature 的 stamp/manifest 经本轮软跑刷新（fh 键仅 6 个 filter 命中 feature 持有，与 QA 轮口径一致）。
- **APS mutator patch 的复用路径回归（本轮发现并修复）**：等价过滤器扩展 patch 把 manifest 复用判据的「本场景可执行数」写成了 remove 语义（count(非本场景且未滤选)）——与 stamped mutation_count（本场景滤选后计数）永失配，soft/hard 级差分复用整体失效（--level full 不受影响，QA 轮全量跑未暴露）。修复 = filter+not contains 的本场景滤选后计数；修复后单 feature 探针（SkippedScenarios=全部）验证再放量；patch 交付件已重生成（qa/aps-mutator-equivalence-extension.patch）。判据校准法：bb 内直调 accepted-skips/manifest-entry-reusable? 逐条件打印（#' 私有函数语法），比读码猜快一个量级。
- **本轮 cargo-mutants 账目（batch = architect 轮新增产品逻辑 model/bt.rs + model/persist.rs，82 变异点）**：killed 75 + unviable 6（Default 替换型：BtPartialBlock/BtSidecar/TrackerUrl/PeerTransport 均无 Default 派生，E0277 活体探针实证，逐类型 derive 核验在案）+ 幸存 1（bt.rs:79:19 `lo < hi`→`lo <= hi` 边界空转型无条件等价：lo==hi 时 sum += hi-lo = 0，任何语料无可观察面，非等价存活率=0）。两个覆盖缺口（bt.rs:44:45 `o.path == f.path` 的 ==→!=、persist.rs:4:19 NotFound 守卫→true）由 tests/hardening/bt_vocab_hard.rs 三测杀灭（一测一靶：先前选中才删 + 从未选中必不删 + 非 NotFound 错误必须传播，kill 输入 = remove_file(目录) 的 EISDIR）。测试命令口径：`cargo test --bin ezr --test hardening -- model:: bt::tracker:: bt::webrtc:: bt_vocab_hard::`（属性测试不并入变异被测命令）。
- **等价体的失效条件（回补触发）**：span_sum_over_selected_files 的 lo==hi 分支加 0 等价依赖「sum += 为纯数值累加」——若未来该累加引入副作用（日志/计数）或改用饱和/panic 算术使 lo==hi 可观察，bt.rs:79:19 等价论证失效，须回补边界测试（新增文件使 hi==lo 边界可观察即触发回补）。
- **DRY 几何再登记残留**：CPD 双扫描（worktree vs git archive HEAD，min-tokens 70，同 PMD 7.29.0）逐字节恒等 221 组；vs cleaner 轮基线 219 的 +2 为 architect 纯移动轮的几何再登记残留（无克隆组涉 model/bt.rs/model/persist.rs，克隆面集中在 bt/engine/mod.rs 148 组与 supervisor 22 组的既有账），本轮零漂移。
- **CRAP 无回归判定按历轮口径复验**：行覆盖 39828/42084=94.6% 与 QA 轮登记恒等；mouse.rs:178=77.09 稳定锚恒等；ACTIONABLE_COUNT=101 全部为历轮既定账（受限项 5 处 cov=0 登记在列：mouse:516/main:303/metainfo:52 等；trackpool 竞速对账条目现存行号 413，历轮登记 412 为 FN 行漂移）；本轮零新增 ACTIONABLE（src 零改动 + 覆盖集不变）。

## QA 轮（20261123）：runner 时序加固 / hover 残留 / 弹窗内容锚 / CPD 对账 / llvm-cov 漂移
- **「等待中」状态的先臂遮蔽（BE-11 型 runner 时序）**：B 键断开的 HTTP 拒绝臂断言前，任务若
  处于等待中（探测未完成）会命中更早的「当前状态无可断开的并发连接」臂——多臂 toast 断言
  必须先等前置状态到位（wait_for 下载中/占槽）再断言专用臂，pump 固定等待撑不过负载抖动。
- **✗ hot 渲染的 hover 残留不是按压粘滞**：SGR 点击后 pointer 停位若落在 [✗] 热区，✗ 呈
  红+粗是悬停渲染（btn.rs hot = x_press || hovered，pressed 在 Up 分支无条件清除、无粘滞）——
  套件断言常态配色前先点外部移出 pointer 再抓帧；「按压态跨弹窗实例残留」的误判要先排除
  hover 语义再怀疑状态机。
- **字段值弹窗的套件定位锚**：弹窗标题与详情面板字段名同串冲突（panel_span 首
  命中落在详情行）——用内容锚（完整值的前 32 位等单行内唯一子串）向上找 ╭ 提取几何；
  wrap 断点 = 内容区 42 列（46 内框 − 2×2 阅读内边距），64 位码 42/20 分断；
  弹窗体文本提取必须裁剪列范围（l..r），右侧重叠区的详情面板 tick 刷新会污染全文 diff。
- **CPD A/B 对账的 strip 前缀陷阱**：PMD CPD 输出绝对路径——双扫描逐位置对账时
  strip_prefix 必须与 PMD 实际输出的绝对路径根逐字对齐（相对前缀静默不截取 → 路径残留
  差异 → 恒等误判 False）；对账脚本先用一个已知组验证截取非空再采信结论。
- **llvm-cov 行覆盖随 nightly build 漂移**：分母（LF 插桩行数）随 rustc coverage mapping
  微版本变化（本轮 42084→43940，+4.4%，nightly c7d5ba59d-20261120 vs 基线 bdf712ee8-20261121），
  行覆盖百分比不可跨 nightly build 直接对账；CRAP 回归判定锚 = ACTIONABLE_COUNT 与
  具体函数 CRAP 锚（mouse.rs:178=77.09）恒等，行覆盖仅在口径注记中登记。
- **QA 套件覆盖欠账的检测与补齐口径**：md 表格用例集（`^\| QA-XX-NN \|`）与 suite 用例集
  diff——md 独有 = 可执行化欠账（补实现）；py 独有 = 跨文档引用噪声（甄别后放行）；
  规程钦定等价覆盖（头部注记「≡ 其他 suite 实跑 / 单测锁」）不算欠账。补齐时 suite 头部
  「N 用例」声明同步改写，防止声明数与注册数继续漂移。
- **IC-07 块首竞速假 FAIL 三证复判再证**：完成瞬态「校验中占槽」观察窗单点 FAIL，原样复跑
  全量即绿——块首竞速三证判别法（engineering.md）在沙箱回收重建后的首次全量再证有效。
- **新建 feature 的 dry-check 基线对照口径**：新文件无 `git show HEAD:` 基线可 diff 时，
  以既有同风格 feature 的 findings 类型分布为对照（01-resize 量级：near-duplicate ~49/
  possible-synonym ~59）——near-duplicate/possible-synonym 属中文步骤风格的顾问性发现
  （medium/low 置信），不是必改项；**high 置信的 duplicate-in-scenario（同场景逐字重复步）
  与 placeholder-variant（同动作仅占位符名不同）才是本轮必改项**（措辞区分/占位符统一即可
  清零）。
- **demo PTY toast 验证须逐帧捕获（capture.py 末帧假阴性）**：ezr-demo 模拟器周期性产生
  事件 toast（如「后期处理完成」），"一次只显示最新一条"口径下按键触发的 toast 会被覆盖——
  capture.py 只报最终帧，toast 落在窗口中段即假阴性 MISS。正解 = 逐帧捕获：每次
  stream.feed 后立即断言当前 screen.display（帧级 HIT 任一即过），时长取 键注入时刻 +
  toast 存活窗（3s）内即可；另注意 needle 逐字匹配无正则（传 `Ctrl\+R` 反斜杠即字面量
  必 MISS）。（two-pack/coder Ctrl+R toast 轮实证：末帧法 MISS、逐帧法 66 帧 HIT）

## Ctrl+R 配置热加载实现轮（2026-11-24，coder）追加
- **reload_config_from(Option<&Path>) 参数化注入口避 env 竞态**：App 级 reload 测试全部走显式路径注入，`config_path()` 读 env 的 glue 保持零测试——不重蹈 config.rs 既有 set_var/remove_var 跨测试并行竞态面（EZR_HOME 是进程级全局，并行测试互相改写）。App::new 的测试实例用 testutil::make_app_in（隔离 registry），reload 路径用 uniq_tmp_dir 手写 config.toml。
- **引擎 spy 下 reload 命令序固定可断言**：ApplyGlobals 恒为首条 + reconfigs 按任务序——`recv_all(n)` 收满计数 + `timeout(150ms).expect_err` 断言「不应有第二条命令」（无变化臂/暂停臂的负向单发断言）。timeout abort 的 acquire/receive 取消安全，无状态残留。
- **帮助行数守卫是双断言面**：help_window_geometry 的 End 钳制值（62→63）与 help_scroll_clamps 的总行数守卫（82→83）两处独立断言同源同步——加一条目漏改一处 = 单跑绿全量红（本轮实录第二处即全量跑出）。改帮助内容先 `rg -n "82|62" src/ui/help.rs` 找齐守卫点。
- **注册表落库断言用 pretty JSON 形态**：save_json_atomic 走 to_string_pretty，`"proxy": "direct"` 带空格——字面 contains 断言按实际序列化形态写，不看 serde 默认假设。
- **网关取消调用 ≠ 测试进程死亡**：集成套件串行轮询中工具调用被 context canceled，timeout 包装的 cargo test 进程可能存活继续跑完——恢复时先 pgrep 探针 + 日志尾部核对，进程在则继续轮询采信落盘结果（g_engine 实录：canceled 后进程跑完 882P/0F 落盘）。

## 进度条行尾恒空 bug 修复轮（2026-11-24，coder）追加
- **行尾恒空的守卫测试形态**：两条断言正交缺一不可——①内容断言：五状态（Verifying/PostProcessing/Downloading/Failed/Completed）× 携带 SHA-512 checksum 的 progress_row 输出不含「分块校验/后期处理中/SH」任何残字（直接钉住操作者报告的观测形态）；②预算断言：行 spans 显示宽度恒 = 2 + bar(width−4)（`w()` 累加求和），任何未来「往行尾再加点什么」的改动立即被预算断言击穿；③窄宽度参数化（20/24/31/40）防「只在典型宽度测过」盲区。
- **旧断言反转而非删除**：progress_row_activity_hints（断言提示在场）改判为 progress_row_tail_always_empty（断言提示缺席）——测试名与断言同步反转保留测试点位，git 历史可溯「同一显示面的语义翻转」；全部 progress_row 调用点同步去 spinner 参数（编译器兜底找全）。
- **变异测试随宿主代码退役**：spinner 表的变异测试（hardening_g_appcore）在宿主方法删除后必须同步退役——变异测试的生命周期绑定其宿主实现，宿主亡则测试亡；集成套件计数因此 -1（886→885）属预期位移，非回归。

## 清理轮（2026-11-24，cleaner）追加
- **bin 侧新增测试经 include! 树复制进集成套件，对账按每套件差值登记**：本轮新增 16 个 bin 侧测试（app/keys/engine/list），集成合计 8646→8768（+122）——增量 = 各套件 include 树所含新测之和（含 app/mod.rs+keys.rs+engine/mod.rs 的套件各 +14、仅含 engine 的 +2、含 list 的 ui/engine_backfill/v115/mutation 各 +16），逐套件差值精确自洽；对账不做「全局 +16」单值推断，以每套件实测差值入账。
- **一切构造 App 的测试必须 #[tokio::test]**：App::new 内嵌引擎 main_loop 的 tokio::spawn（engine/mod.rs），同步 #[test] 下构造即 panic「there is no reactor running」——TestBackend 纯渲染断言测试同样中招（draw_list 不触引擎也无济于事），收尾统一 shutdown().await。
- **cfg(test) re-export 的 #[allow(unused_imports)] 是 include! 集成测试服务路径，删前先查引用面**：bin 编译口径看不到 include! 树里的使用（engine::classify_reqwest 被 hardening_g_throttle_err 直接调用），删 allow 即 bin 口径报 unused——但同组其余 3 个 re-export（HostsFile/parse_retry_after_header/bucket_step 组）确属死抑制器，删除后 clippy --all-targets 0 警告裁决。判据：rg tests/ 里 include! 树对该符号的调用，有调用 = allow 必需，无调用 = 删。
- **clippy field_reassign_with_default 在测试代码同样算数**：Config::default() 构造后字段赋值改 struct update 语法（`Config { warnings: vec![…], ..Config::default() }`），与 lint 清零纪律同口径。

## 变异加固轮（2026-11-25，hardender）追加
- **cargo-mutants 真实仓库 = sourcefrog/cargo-mutants**（sourcegraph 路径 404；crates.io 直连被沙箱拦、sparse index 路径探测亦不可靠——GitHub 搜索 API 找仓最稳）。`--in-place` 与 `-j` 互斥复证（单 worker 稳态）。
- **CARGO_TEST_ARGS 是 cargo test 的直接参数**：工具把 `--` 后参数原样追加到 cargo test 命令（无分隔符），cargo test 只收一个 TESTNAME 位置参数——多滤选串必须写成 `-- -- f1 f2`（第一个 `--` 归 mutants、第二个归 cargo，libtest 多滤选 = OR 子串、无匹配滤串为空操作）。libtest 滤选语义实证：`-- --list -- f1 f2` 列出的是 OR 并集。
- **基线闸门的超时假死形态**：`--timeout` 低于滤选面裸耗时（宽面 480 测 ≈62s < timeout 60）→ 工具把基线判 Timeout 直接拒跑（表象与 OOM/编译错同形）。宽面跑变异一律 timeout ≥ 3× 裸耗时（180s）。
- **三角复判协议（窄面快跑 + 补面定真伪）**：发现面按击杀密度裁剪（省 40-50% 墙钟）→ 每个幸存体用「被裁模块 + ui::」补面复判——补面被杀 = 伪幸存（既有测试他面击杀，记 killed）；补面仍 MISSED = 真缺口 → 一测一靶补杀。本轮 97 幸存体 → 56 真缺口 + 12 伪幸存（keys/mod 12 + stats 13 + app/mod 7）+ 12 等价 + 17 直接击杀面外。
- **--iterate 只跳 caught，MISSED 每轮重测**：幸存体 >9 个时每块全预算被重测吃光 → 用 `-E 'file\.rs:(行号列表):'` 排除已判行（行粒度无法分选同行多突变体，同行含等价体时整行重测）。`-F '^path:行号:'` 行号段推进绕开重测区。
- **追加式加固测试的收敛捷径**：测试只追加在文件尾/测试模块尾 → 产品码突变体位置零位移，`cargo mutants --list` 计数恒等（87/46/27/68/59/20 实测恒等）→ 既有 killed/unviable 判定保持有效，仅需定向复验幸存体（无需删会话状态全量重跑）。--list 计数恒等 = 零新增突变体证明。
- **等价体高频模式新增三类**（承接 mutation-hardening.md 模式库）：①**mod-2 环同余**：FILTERS.len()==2 时 cycle_filter 的 ±delta rem_euclid(2) 恒等（失效条件：FILTERS 扩至 >2）；②**双层卫语句嵌套冗余**：外层 `if n > 0` 与被调函数内层 `n==0` 早退嵌套，外层比较符翻转不可观察（失效条件：内层守卫移除/改动）；③**死函数**：#[allow(dead_code)] 全仓零调用点函数的任何突变不可观察（失效条件：出现任何调用点）。死钳位（卫语句先行子类）：早退卫语句保证 min(x, len-1) 恒等 x。
- **小盘磁盘时序（变异+插桩同轮）**：mutants 场景 INC=1 缓存把 scratch target 推到 3.3G——变异收尾先删 scratch 再进插桩段；插桩 cov-target ~1.3G 用后即删；中途爆盘先删可再生大头再跑（cp -a 项目树务必显式排除 target/，整树 cp 会把 1.6G target 拷爆盘）。

**reload 套件轮（2026-11-25，QA）**：12-reload-config 可执行化十四坑沉淀——①**reload/完成 toast 单槽竞态**：BT 任务的完成 toast 会顶掉 reload toast（3s 窗），reload 断言必须锚定在无完成事件的观察窗；BT 用 `task_max_download_speed = 200000` 钉任务生命周期（bt 套件 _driver_config(rate) 同款），HTTP 用 fixture 门控拉长（seeder upload_rate_limit 实测不收敛，勿依赖）。②**长周期与块周转双约束**：reload 后「重拨直连/新端点」观察依赖块翻转会重拨（每块一次请求），1MB 块下限 `MIN_HTTP_BLOCK_SIZE` 钳制使小块方案不可行——组合公式 = 大文件（big-100m）× 中速门控（300K/s×4 连接 ≈83s 生命周期、~3.4s 块周转），20K/s×1MB 块 = 51s/块（重拨窗 30s 恒空）。③**auto_retry 两相位的失败确定性**：disconnect ≥ 残余片长时截断落在响应体末尾，请求完成与对端重置竞速、失败判定非确定（disconnect=1000000 重试轮静默完成）——两相位用块内中截 `disconnect=65536`（< 残余片长恒为网络错误，有进展重置计数不触上限）。④**修改框时序约束**：'m' 对已完成任务不开修改框（实测 20261125）——规程的修改框检查须在任务下载中打开；完成任务从「正在下载」移入「已完成」页签，选任务助手需两页签回退（harness.select_task_by_needle）。⑤**窄终端长 toast 渲染截断**：120 列页脚只呈现失败 toast 前 ~95 字符（含路径后「键 common」即断），完整键点路径判据（逐键文案）须 160 列启动（产品支持 90–190 列，其余用例仍 120×44）。⑥**BT announce 落账 ~2s**：announce 断言用带泵轮询窗（20s），不即时断言；driver peer_id = -EZ2000- 前缀、announce port 字段即 listen_port（t2 新增 started 行 + port 断言 = listen_port 启动绑定一次的持久证据）。

**phase-05 规格轮（2026-11-25，specifier）**：gherkin-ir-dry-checker findings 为**建议性口径**——
未改动 feature 基线 117–215 条（near-duplicate/possible-synonym medium 为主，09-bt-engine 117/
12-reload-config 206/01-tui-display 215 对照实测）；判读 = 基线对照 + 高置信度
（duplicate-in-scenario/high）逐条人工核对（本轮 01-add-task 唯一 high = 场景 05 有意重复
「按 Enter 确认」两臂，既有非本轮引入）；bb v1.13.230 静态包 gh-proxy 直连快（GitHub 直连
120s 超时再证）+ APS clone 直连可用，7 个涉改 feature parser/dry-check 全绿。

## 动态引擎测试（2026-11-25，coder phase-05）追加
- e2e 竞速与暂停触发：全速 mock 下 2 MiB 秒完，「进度>256 KiB 即 Pause」的暂停触发会输给下载完成——暂停类测试用 slow mock（8 KiB/15ms）把窗口拉到秒级；测字节完整性用确定性 fill(pos) 内容（跨服务器实例续传也成立）。
- cargo test 超时误判：大 crate 增量编译 60-90s，杀掉编译后再跑会反复触发重编——长时间编译单独跑一次（build --tests），测试运行与编译分开限时；被杀的编译留下脏状态是「测试挂死」假象的主因之一。

## 集成套件既有失败的基线对照纪律（2026-11-26，coder 蓝块轮）
- **现象**：全量集成实跑发现 10 个失败（hardening_g_engine 2、g_v147 5、v115 2、ui_backfill 1），其中失败断言信息直指"突变体被放行"等历史加固语义，与当轮改动面（dynamic.rs sidecar 快照）无文件交集。
- **处置**：`git stash push` → 同命令复跑失败用例 → `git stash pop`，三条家族代表用例在基线上逐一复现失败 → 判定既有失败，登记 handoff 遗留项并按族归因，不顺手越权修复；对照必须 stash 前后同语境（同命令、同环境）。
- **根因（三族）**：①phase-05 D84 把默认 scheduler 改 dynamic 后，blocks sidecar 也被路由进 download_dynamic，其一致性/孤儿裁决只包在 `if resume`（dynamic sidecar）臂内 → 作废/改道臂失效；②动态引擎 D87 降级 rescue（Range 失效改单流）与旧失败语义预期冲突（403 块请求被 rescue 完成、body EOF 分类 Transient）；③gen 剥头副本在 phase-05 改 src/ui/detail.rs 后未重新生成。教训：默认开关翻转轮（mode-flip）必须全量实跑集成套件而不是子集，"上轮账全绿"只对其实跑过的子集有效。

## HTTP 续传 e2e 桩服务两条纪律：206 必带 Content-Range + 逐连接线程
- **现象**：app 层暂停→继续 e2e 两族假象——①桩 206 不带 Content-Range → 续传探测
  `head.total` 落到 Content-Length（剩余长度）→ consistency 失效作废断点 → 静默从头
  重下，断言全绿但根本没测续传；②桩 accept 循环单线程逐个服务连接 → 多 worker 只有
  一个在传，其余饿死并触发 preempt 抖动（60s 不完成假红）。
- **处置**：①stub 206 响应必带 `Content-Range: bytes {start}-{end}/{total}`（产品
  `probe_head` 的 content_range_total 优先于 Content-Length，缺头时 total=剩余长度）；
  ②桩 accept 循环逐连接 `thread::spawn`；e2e 加「downloaded 不得回退」断言锁死作废
  重下路径（回退即作废，静默污染无所遁形）。
- **根因**：桩服务的协议完备度决定被测路径的真实性——产品按 RFC 把「206 缺
  Content-Range」当无法核验总长处理是正确行为；测试污染的表象是「测试通过」而非报错，
  判别探针 = 引擎 Progress 的 conns 数与 done 增长（饿死 = 多数 conn done 恒 0）。

## coder 轮复现操作者 TUI 报告：harness.EzrApp + Fixture 一次性探针（.work/tmp）
- **处置**：PTY 驱动真实 TUI 的诊断探针脚本放 `.work/tmp/`（会话级，不入 project/）：
  `sys.path.insert` 引 `qa/runners/harness.py`，EzrApp（按键注入 + pyte 画面）+
  Fixture（`?speed=` 门控稳定观察窗）+ screen buffer 逐格计数四色块；引擎侧探针用
  「feature 门控 + 文件落盘」而非 eprintln——PTY 会把 stderr 混进画面污染 pyte；
  交付前删除探针代码与 feature。
- **根因**：操作者报告的 TUI 显示缺陷在单元/app e2e 层可能根本不复现（本轮 app 层
  四态 e2e 全绿、真实 TUI 却 🟦=0 全程）——端到端 PTY 逐帧采样是 TUI 投影类报告的
  唯一可信复现层，也是修复效果的最终验收层。

## 四态 e2e 断言必须以暂停形状为条件（2026-11-26，coder 续传残留轮）
- **现象**：续传 e2e「续传过程应存在 ⬜」断言偶发失败——暂停时 4 个 worker 各自跨过块
  边界，全部块已被触碰（done∪partial=全块），续传期间合法地没有 ⬜；旧代码却长期
  通过，因为旧暂停显示滞后最后一次 Progress（白块残影），断言靠假象通过。
- **处置**：先在暂停采样点记录 `untouched_at_pause`（pieces 为 Empty 的块），续传断言
  改为「暂停时存在未触碰块 ⇒ 续传过程必须出现 ⬜」；并把暂停触发提前到首块绿
  （pre_done ≥1）使白块在续传窗口内稳定存在。
- **根因**：暂停快照的块形状由 worker 写入位置决定（对齐分段下每 worker 跨 2 块 =
  全触碰），显示修复（陈旧→精确）会把旧断言的运气翻转成失败——**四态 e2e 的状态
  存在性断言必须以被测时刻的真实集合形状为前提，不能用上一版渲染缺陷当期望值**。

## 分配顺序的外部证据法：fixture JSONL Range 日志（2026-11-26，coder 续传残留轮）
- **处置**：验证「续传是否优先续下部分块」无需引擎插桩——Fixture `--log` 落 JSONL
  （ts/method/path/range），续传批次的 Range 起点即 worker 分配点；全部命中部分段
  终点（如 bytes=246000- / 1294576-）即证明 planner 从黄块残留字节续下。配套单元
  特征测试：`from_gaps_resume_starts_inside_partial_block_residues`（注意 from_gaps
  入参是缺口=已下载区间的补集，不是已下载区间本身）。
- **根因**：分配顺序属引擎内部时序，UI 断言只能看结果色块；请求日志是无侵入的外部
  真值源，把「分配语义」验证从推理变成逐字节对账。

## 速度回退修复轮（20261126）追加
- burst_server 夹具不解析 Range 头：非 primed worker 的 `bytes=N-` 请求收 200 → range_ignored
  退出，只剩 primed 单连接——并行度类 e2e 必须用 mock_server（206 + Content-Range + slow 模式），
  服务器侧并行实证走 fixture JSONL 日志（Range 请求条数 + 起点 = 并行数 + 对齐双证据）。
- 细化网格 vacated 不变式 e2e 的哨兵选型：跨块租约会被空闲 worker 在首个内部块边界切走
  （限速桶 burst=rate×burst_secs 让首 worker 提前完成是触发器），前沿越界瞬间恰逢租约旋转时
  50ms 进度帧采样抓不到越界帧 → saw_vacated「必须观测到越界」哨兵间歇假失败；换 saw_spanning
  （鸽笼：块数 > 并发数 ⟹ 必存在跨块租约）+ frames ≥ 10 采样充足哨兵，不变式断言本体保持
  逐帧全检。哨兵断言必须区分「性质验证」（可确定性保证）与「事件观测」（依赖时序窗口）。
- 负载敏感 e2e 三连判据沿用：单跑绿 + 全量复跑绿 + 探针帧模式取证（临时 EZR_PROBE eprintln
  注入 → 跑 6 次 → 对比失败样本帧序列）定性根因后撤探针。
- app 侧 Probed 细化接线测试注意：全部既有 app Probed 测试均 dynamic:false——新增 dynamic:true
  用例才覆盖 t.block_size 回写链；blocks 模式不变式需独立反例用例钉住。
- spec 三层同步的 examples 行退役操作细节（20261127 族A 轮）：退役 Examples 表中的行不能写
  「单格占位行」——Gherkin 要求 example row 列数 = header 列数，占位行 parse 即报
  "example row has N cells, header has M"（APS gherkin-parser line 146 实证）；正确形态 =
  整行删除 + 撤销痕写进场景清单注释/头部注记（修订纪律的留空只适用于「场景」整体退役，
  不适用于表行）。
- APS dry-check 是两步流水线：`gherkin-parser <feature> <ir.json>` 产出 IR 后才能
  `gherkin-ir-dry-checker <ir.json> <dry.json>`——直接把 feature 原文喂 dry-checker 报
  "Unexpected character '#'"（输入不是 JSON）；bb 任务必须在 .tools/Acceptance-Pipeline-Specification
  目录内调用（engineering.md 调用约定）。

## v1.64 轮追加
- APS `gherkin-ir-dry-checker` 的 findings（near-duplicate/possible-synonym）是提示级输出
  （exit 0），不阻断；轮内回归判据 = 与 HEAD 基线 findings 计数对比（本轮两 feature
  12→12、92→92 持平 = 零新增）。基线对比法：`git show HEAD:<feature>` 落 .work/tmp 后
  同管道跑 parser + dry-checker 对计数。

## D94 实现轮追加
- update_conn_stats 签名变更的剥头副本三触点联动：tests/gen/update_conn_stats_stripped.rs
  （逐字节重生成 = type 别名两行 + fn 全文）+ ucs_fix.call 形参 + pure_targets 构造点/新
  map 断言三处同步；凡改 product fn 签名，收尾前先 grep tests/gen/ 剥头副本面。gen_ucs_
  fixture 对比锚 = `fn update_conn_stats(` 起至列 0 `}` 止，剥头副本含别名两行。
- clippy --all-targets 是测试目标编译断裂的第一道网：`cargo test --bin ezr` 不编译
  tests/ 目标，构造点新增字段这类签名断裂只有 --all-targets（或显式 --test <名>）先红——
  全量验证序列里 clippy 必须先于 test 跑，红灯定位比 test 全量后置发现便宜得多。

## 20261127 启动延迟与峰值优化轮追加
- **默认下载目录（~/Downloads）是集成测试共享状态陷阱**：`add_cli_task(dir=None)` 落
  `default_download_dir`，同名 `f.bin` 的 `.ezr` sidecar 残留 → 下一轮任务带断点恢复 →
  stub 一律 200 → 「未支持 Range」Failed → 「应进入下载中」假失败；判别法 = 看任务
  err 文案 + `ls ~/Downloads`。修复模式 = 每用例 `temp_dir()+进程 id` 独立目录 + 收尾
  `remove_dir_all`（同套件 shutdown_pauses 早是该模式）；本轮已修
  speed_window_tracks_downloading_task 并清空 ~/Downloads 残留。
- **e2e 时限断言的负载抖动家族**：`assert!(completed, "…任务应完成")` 类 30s deadline
  在全量并行负载下偶发超时（g_engine dynamic_vacated_blocks 四次全量两失败；单测复跑
  3/3 绿 3.2s）；判别 = 失败点是否 deadline 类断言（非不变量断言）+ 单测复跑；处置 =
  复跑确认全绿即登记放行，不为抖动改引擎。
- **规格缺口由优化暴露的改写授权（QA v1.63「stale hardening 断言归 coder 轮按 D93
  改写」）**：failure_freezes_all_worker_progress 触发器从「403 快速任务失败」（废弃
  口径）改写为「403 原地重试耗尽」——新 stub_probe_then_trickle_then_403（conn0=probe
  206 EOF / conn1=滴流 206 / conn2+=403）保住 stop_workers no-op 突变体杀伤（失败收口
  时另一 worker 正在滴流接收）；同 stub 的 blocks 引擎孪生用例
  engine_progress_freezes_after_failure_event 不动（blocks 引擎未改，403 仍快速失败）。
- **probe 时序变化的套件敏感面**：动态引擎 probe 不再预读首 chunk 后，探测阶段 body
  EOF 错位到 worker 阶段——stub_206_then_403 家族用例的真实通过路径从「探测 EOF 瞬败
  （0.2s）」变为「D93 原地重试耗尽（≈15s）」，套件总时长上涨属预期；worker_block_403
  类用例断言不变（Transient+传输中断）但机制已按 D93 真实路径成立。

## MDM 完全移植轮（20261128）testing 追加
- **Examples 表退役行的安全形态再证**：非 | 行插在 Examples 行间不破坏 APS 解析（IR 行序完整、后续行正常入表，本轮 38 行实测）——但沿 20261127 先例「撤销痕进注释」仍是首选（# 注释行零歧义）；非 | 行属可解析但非惯例形态，coder/QA 轮改写 Examples 时统一收编为注释。
- **dry-checker findings 基线对比法沿用**：本轮 9 文件 findings 全为中文分词假阳性（near-duplicate score=1/possible-synonym 空 token 集）+ 1 例 placeholder-variant（<cap>/<concurrency> 同文异名，规范化修复）+ 1 例既有场景刻意重复断言（05-05 两臂弹窗关闭，保留）；回归判据 = 与上轮基线同性质，无新增真阳性。
- **封闭区间断言面迁移提醒（QA 轮）**：全部「开区间 bytes=N-」请求日志断言随 D99③ 退役（13-http-turbo-01/14、01-resume-sidecar-03）；续传断言形态 = bytes=(cursor−64)-(end−1)（覆叠 64B 重取）——fixture 需支持覆叠区间比对（前 64B 与盘上字节一致断言）；旧断言残留在 suite_*.py 属 QA 轮同步面。
- **退役键拒绝启动的探针矩阵**（13-13/PC-04）：四键各一行「合法值 + 键名」组合（值无关性证明）+ min_split_kib=0 标量非法行；顶层平铺旧格式忽略口径不变（PC-12 主臂）——两臂同跑防「孤儿键拒绝」误伤旧格式兼容探针。

## MDM planner 移植批次 1（20261129）testing 追加
- **测试面基线**：bin 单测 1266 → 1286（+20：MDM planner/tests.rs 17 用例全量移植 + 坡道 2 用例 + proptest 1）；proptest `random_workers_write_every_byte_exactly_once` 与 MDM 原版同参数域（size 1..60000/min_split 1..3000/300 op/8 worker/中途模拟重启 resume），仿真自带真实时钟不冻结（preempt_after=ZERO 初始下抢占路径直接参与随机混跑，Lost-再领路径由 Sim.pos=None 承载）——旧 planner 仿真「须冻结 MIN_PREEMPT」口径不适用于新 planner，勿回搬。
- **失败归因两分**：proptest 失败先看消息形态——「byte N written twice」= 字节唯一性破（claim/commit/release 链缺陷）；「stuck」= 收敛破（assign 拒切或 absorb 条件错）；「segments contiguous」= 平铺破（resume/切分点错）。检查函数 check_invariants 在每个 apply 后调用，定位到具体 op。
- **验证门槛沿 D94 先例**：clippy --bin ezr --all-targets 全绿先于 cargo test 全量（测试目标断裂第一道网）；本轮全量 1286P/0F + clippy 零警告 + fmt 无 diff 为批次 1 放行口径。

## MDM 移植批次 2（20261129）testing 追加
- **Limiter 测试移植纪律**：MDM limiter 测试依赖 tokio 暂停时钟（start_paused）+ Waker::noop() 手工 poll 断言「热改后等待提前结束」——ezr dev-deps 已有 test-util 直接可用；clippy unnecessary-box-pin 会拦 MDM 原版 Box::pin 写法，一律 std::pin::pin! 化。
- **测试自写用例的语义先行核对**：hosts 衰减用例首版把「首次 refused=None」误当既定态（MDM 语义：一次拒绝=扰动不学习，两次才生效）——移植模块的自写补充用例必须先对 MDM 原版用例核对基态，防「移植正确、用例错误」假失败。
- **批次 2 基线**：bin 1286 → 1304（+18：limiter 7/hosts 3/fault 8）；全量 214s 前台单块跑完。

## MDM 完全移植批次 3 轮（20261129，coder）追加：删除面收编与硬ening 套件绿账
- **收编清单（删除面牵连）**：blocks_hard.rs + tests/hardening/model/chunk/blocks.rs 影子模块删除（Blocks 模型随 blocks 引擎退役）；error.rs 的 classify_reqwest/into_block_retry 机器整体退役（D93），hardening_g_throttle_err 三个 classify 断言测试删除（to_failure 新映射在 download.rs 有同面单测）；property_tests 的 prop_blocks_op_sequence_invariants 与 prop_merge_answers 删除（race_with_grace 退役）；chunk/mod.rs 的 Blocks/merge_byte_ranges re-export 清理。
- **测试桩合规化（MDM CR 起点校验暴露）**：reqwest 发**小写**头名——桩按 `strip_prefix("Range: bytes=")` 大小写敏感匹配必漏（range_start 恒 0 → CR 起点错 → BadRange 风暴死循环）；一律 `to_ascii_lowercase()` 后再剥前缀。206 应答必须带 Content-Range（MDM parse_content_range 对 206 缺 CR = BadRange）——v115/v147/ghost/mutation 四套桩已修复；v115 桩的 `bytes=0-` 特判臂已成死码（新引擎只发封闭区间）。
- **探测阶梯的 deadline 面放宽**：bogus-url/死代理类测试（连接拒绝 = transient）现在耗 ~15s 探测阶梯（立即+1+2+4+8s）才 Failed——tick_drives_failed(40s)/retry_expiry(40+60s)/retry_resend(40s)/transient_auto_retries(40s)/named_dead_proxy(40s) 已放宽；新套件写此类用例 deadline ≥40s。
- **批次 5 收编清单（#[ignore] 已挂、树绿）**：hardening_g_v147 ×8（worker_block_403=D93 退役；single_stream_burst_cut=节奏改判；single_stream_downgrade=单流暂停悬挂待查；periodic_flush=桩合规复核；zero_length_206=分类改判；conns/engine_conns_quota=坡道语义）+ hardening_v115 unknown_size_resume_restarts（单流 Stopped 落账后应用恢复链路悬挂待查，探针实证：toggle_pause state=Downloading ✓ → Pause cmd ✓ → run_single Stopped(2400) ✓ → **run() Paused 臂未达**——download() 返回前悬挂，无 panic 无死锁锁持有者，疑似 tokio select 与 watch 交互问题，留批次 5 带完整探针线索排查）+ hardening_mutation mut_single_m015（守卫对象旧 toast 臂已删；MDM 坡道下快速小文件由探测流直接吸收，norange toast 改在首个区间请求 200 时触发）。
- **gen 剥头副本族C 顺带清账**：detail_stripped.rs 已按 assert_fixture_matches 的剥头口径（//! 头行跳过）重生成，gen_fixtures_match_product_sources 恢复绿——「产品源码动了先跑 gen_fixture 对比测试」的收尾纪律再次验证。
- **套件绿账（逐目标实跑）**：bin 1231P/0F（257s）+ hardening_g_supervisor 956P + hardening_g_engine 982P + hardening_g_appcore 986P + hardening_mutation 1123P/1ign + hardening_engine_backfill 1115P + hardening_v115 1137P/1ign + hardening_g_v147 962P/8ign + hardening_ui_backfill 1147P + hardening_g_throttle_err 593P + hardening 285P + hardening_g_slots 261P + hardening_g_proxy 16P + hardening_g_main 2P + fixture 30P + 其余杂项 24P——clippy --all-targets 零警告 + fmt 无 diff。
- **调试纪律实证**：跨 await 持借用编译错、select 守卫语法、watch &mut——本轮 8 处编译错全部由「错误信息 → 精读对应 MDM/ezr 源码段 → 单点修复」收敛；行为级 bug（ramp 绕过/热调不补位/缩容全停/桩 CR）由「eprintln 探针 + 单测试 --nocapture」二分定位，探针用完即删（rg b3-dbg 终审为零）。

## MDM 完全移植批次 4 轮（20261130，coder）追加：状态与配置面收编绿账
- **移植测试的逐名核收纪律**：plan 勾选「单测对齐 MDM」须以 `rg "fn <MDM 测试名>"` 终审实存，防「逻辑已移植、测试未随迁」漂移——本轮终审发现 MDM `flush_step_scales_with_the_file`（sync_bytes 24MiB→1.5MiB/100KiB→1MiB/10GiB→64MiB 三断言）未随 Synced 移植带上，补齐后 bin 1198→1199。Synced 本体（due/fits/expected）ezr 内嵌 elapsed（at: Instant）与 MDM 外参 elapsed 签名不同属结构内聚改判，非缺陷。
- **中断恢复的日志-代码一致性复核**：会话中断后「最后一条日志」≠「当前代码状态」——修复可能落在日志缺失窗口（本轮 throttle_err 14:23 失败旧 0.5s burst 断言 → 收编改写后无重跑日志，复跑实测 570P/0F 才闭环）。恢复会话先复跑失败目标再收尾，不以 plan 勾选为准。
- **常量改判的断言收编形态**：throttle burst cap 0.5s→1.0s 改判，测试名 `throttle_burst_cap_is_rate_times_half_second` → `throttle_burst_cap_is_rate_times_burst_window`（断言 11MB>10MB 应等待）——常量语义改判时测试名同步改判，防旧名留存误导下轮语义考古。
- **批次 4 对账（bin 1231→1199，-32）**：删除面 = 块机器断言（chunk_done/done_blocks/partial_blocks 字段测试）+ config 退役键/scheduler 字段 + sidecar v1 形态 + throttle 参数面测试，合计 -33；新增面 = sidecar v2 ×11 + disk ×5 + sparse ×4 + flush_step 补移植 ×1 = +21 净入 bin（其余新增落在 hardening 目标）。各集成目标普遍 -23~-28（共享断言模块同源收编），g_proxy/g_main 零变化（与块机器无耦合）。
- **-final 日志语义**：大目标（bin ~270s、集成 210~240s）多轮迭代产生 test-bin.log~7 等中间痕迹，终审只认 `*-final.log` 与复跑实测；failures 中途日志（t-gengine2/3、ui_backfill 14:44）已被后续 final 绿覆盖，不构成遗留。
- **套件绿账（批次 4 终审，逐目标实跑）**：bin 1199P/0F（269s）+ g_supervisor 930P + g_engine 956P + g_appcore 960P + g_throttle_err 570P（复跑确认）+ engine_backfill 1088P + v115 1110P/1ign + g_v147 936P/8ign + ui_backfill 1119P（含 gen_fixtures 对比）+ mutation 1096P/1ign + g_slots 234P + g_proxy 16P + g_main 2P + hardening 240P——clippy --all-targets 零警告 + fmt 无 diff。

## MDM 完全移植批次 5 轮（20261130，coder）追加：#[ignore] 清零收编与全量回归绿账
- **编排切换遗留悬挂的复验法：先核对「悬挂区间是否还有 await 残留」**：批次 3 单流暂停悬挂（run_single Stopped → run() Paused 臂未达）在批次 4 代码上 4 次复跑（2.6s 级）全绿未复现——暂停路径 Stopped(pos)→Flow::Paused→PausedDone 之间在 B4-① 后已无任何 await 段（旧 Paused 臂的 blocks 形态台账写 = 唯一 await 段，B4-① 摘除后悬挂根因随之消失）；改判测试 unknown_size_resume_restarts 的收口证据改用「盘上下载文件尺寸冻结」稳定窗（两采样 400ms 无增长）+ 无 sidecar 断言 + 恢复回落三件套，不再等待 sidecar 文件出现（单流无台账）。
- **收编改判的语义映射（#[ignore] 清零 10 项，逐项新面）**：worker_block_403 → link_dead 语义（403 不重试/唯一连接退场即任务级 Fatal/文案含 403/耗时 <10s 钉「无重试梯」）+ 桩补 Content-Range 与探测流滴流；single_stream_burst_cut → 有进展重置面（合规 206 桩逐连断供：每连 512B×5 后 cut，10s 窗不失败 + 持续增长——重置失效则 5 连败 ~3s 内 Failed 被杀伤；旧 norange burst-cut 场景在新引擎=NoRanges toast + 单流重启 ShortBody + 应用级 auto-retry 循环，不再「永不失败」，测试场景随之改判）；single_stream_downgrade 并发 1→2（并发 1 无区间请求面 → learn_ranges(NO) 永不触发；toast 触发点 = 首个区间请求得 200）；periodic_flush → 判据从「sidecar 文件存在」升级为「台账 downloaded ≥ sync_bytes 门槛」（首存恒 downloaded:0，文件存在判据被强制首存恒真化失去杀伤力；桩 burst 600KiB ≥ sync_bytes(8MiB)=512KiB）；zero_length_206 → 0 字节干净完成面（合规 200+CL:0：planner 空段立即收口/最终文件就位/台账移除；旧降级 toast 守卫已删，toast 面由 single_stream_downgrade 承载）；conns/engine_conns_quota 直接去 ignore（3MiB 文件坡道 initial_connections=配额 3，断言不变）；sidecar_500ms 负断言翻转 → sidecar_first_save_present_and_claims_nothing（首存存在 + 未达门槛台账恒 0 = snapshot→flush→write 声称纪律双向钉死）；mutation m015 → mut_norange_first_range_200_answer_emits_toast_then_fallback_completes（守卫对象已删，toast 面迁移 + NoRanges 收口完成断言沿用）。
- **测试桩合规家族再扩容**：206 无 Content-Range 在新引擎探测面即 BadRange（fresh() 对 206 强制 parse_content_range）——v147 三桩（206_then_403/206_trickle/新桩族）补齐 CR；并发 ≥2 的桩必须 Range-aware（CR 起点 = 请求起点，含覆叠 from-64），否则 BadRange 风暴（批次 3 判例的桩侧延伸）；Range-aware 解析一律 to_ascii_lowercase 后剥前缀（reqwest 小写头名判例沿用）。
- **make_single 的空段语义**：make_single(w) 成功条件 = 首段归 w 且其余段 cursor==start（无数据）——已 assign 未收数据的并发连接不妨碍探测流收口整文件；norange 场景的降级链 = learn_ranges(false) toast → worker NoRanges 臂 make_single/holds → 全员退场 → seg_to_flow 单流重启兜底，桩桩闭环。
- **集成账基线漂移判例：收尾补移植的测试落在共享源码测试模块时，集成账必须随终审复跑**：批次 4 集成账（930/956/960/570/1088/1110+1ign/936+8ign/1119/1096+1ign）早于其收尾提交 flush_step_scales_with_the_file（落 src/engine/supervisor/download.rs 的 #[cfg(test)]，被 9 个含全引擎接线的目标编译）——本轮实跑逐目标 +1（931/957/961/571/1089/1112/945/1120/1098）即该测试的迟到入账，非本批改动；bin 1199 无漂移（批次 4 已复跑）。对账纪律延伸：ledger 数字必须标注「对应树状态」，收尾提交后受影响目标一律复跑再收尾。
- **批次 5 终审绿账（逐目标实跑，全量前台串行，CARGO_INCREMENTAL=0/DEBUG=0）**：bin 1199P/0F（273.69s）+ g_supervisor 931P（208.74s）+ g_engine 957P（231.61s）+ g_appcore 961P（213.89s）+ g_throttle_err 571P（108.05s）+ engine_backfill 1089P（223.65s）+ v115 1112P/0ign（242.22s）+ g_v147 945P/0ign（233.41s，fmt 修正后复跑确认）+ ui_backfill 1120P（225.33s）+ mutation 1098P/0ign（224.94s）+ g_slots 234P + g_proxy 16P + g_main 2P + hardening 240P——clippy --all-targets 零警告 + fmt 无 diff + #[ignore] 全仓清零（rg 终审 0 命中）。

## 遗留销项轮（20261201，coder）追加：runner 同步销项 + 产品两缺陷修复 + 三项重测
- **MDM 引擎长连接下「新连接经新端点」的可观察面只能由重拨承载**：端点热切/引用消失后存量连接不重拨（健康连接无块界轮换），规格 12-reload-config-05 的 pb 流量观察面以探测流断连重拨承载（disconnect=800000 → 引擎级立即重拨走新端点），12-reload-config-06/14 的直连观察面以「优雅暂停收尾即自动重排」承载（PausedDone 即重排 → tick 新 download 直连端点，直连请求亚秒级在案）——规格 THEN 的「新连接」语义在 MDM 引擎下的实现形态 = R-① 登记。
- **resume 路径的 Range 证据必须逐响应重学习**：resume Hub 原钉死 advertised=true/ranges=YES（「台账存在 = 服务器支持 Range」的采集时点假设）——norange 服务器上恢复段请求 200 分类走 per_node（advertised 捷径使同 ETag 也命中）/YES 臂 → RangesUnavailable 梯耗尽 → 应用级自动重试（made_progress 重置）无限循环（DE-03 实录 343 请求）。修正 = 初始 false/UNKNOWN（MDM 逐响应学习 #136：无通告服务器 200 立即告知）→ 200 → NO → NoRanges（fatal）→ NoRanges 收口臂（seg_to_flow allow_fallback 对恢复路径 true）单流完成/重启。**per_node 的 advertised 捷径（MDM #136 原注释）= 「无通告服务器的 200 立即告知而非一轮重试」——advertised 捷径只在服务器真通告过时成立，恢复路径不得预设**。
- **计数快照口径的时间窗适用边界**：IC-09/12 的「R 后无新 Range 请求」断言在 1MB@loopback 全程 <1s 时时间窗过滤（ts ≥ ts_before−1）会把整个下载相吞入窗口——改计数快照（len(requests()) 前后差分）；**适用边界 = 被测相与基线相的时间尺度可比时用计数快照，尺度悬殊时时间窗仍可用**。
- **16KB 级断点续传测试的 Progress 观察竞速**：全速 loopback 下 16KB 下载微秒级完成，100ms 进度 tick 可能一次不触发（segmented select 的 supervise_fut 完成臂先就绪）——slow 桩（15ms/8KB ≈ 530KB/s）+ spec.progress_tick_ms=10 使下载跨越 ≥3 tick，断点续传断言确定化（sidecar_resume_continues/orphan_sidecar_match 两测试实录）。
- **暂停台账语义三件套（本轮定稿）**：①暂停无条件落台账（批次 5 语义，R-② 后维持——单连接场景无 Range 证明机会，门控会误伤）；②NoRanges 回退臂（多连接回退单流）清除分段期种子台账；③单流收口 finalize 删台账（既有）——norange 任务的可续性裁决统一收敛到恢复探测（200 → NO → 收口臂）。
- **QA runner 同步的九套件分账**：CT5（钦定原文 v1.66 195 行/37 键/退役键不在模板含注释态/动态分段观察/槽位并发 8 时序钉）/RB9（RB-02 引擎级重试链请求日志证据 + RB-10 fixture 下线编排）/RS15（百分比暂停 + 覆叠容差 + ts_resume 基线 + 单连接钉）/IC12（计数快照 + 新探测证据）/TD25（动态分段 + 同帧采样 + 单连接钉 ×4 + redirect=25）/UC18（四列解析器 + 信息列断言 + 编排改 fixture 下线）/DE16（动态分块行 + redirect=25 + 网络错误文案 + 单连接钉 ×2 + 计数快照）/PC14（探针矩阵 + 129 合法域 + min_split 接受探针 + 37 键）/RC14（观察窗放宽 + 死端口失败源 + 断连重拨承载 + 基线前置 + 加窗 + B/C 类键改判）。
- **三项重测口径**：变异点 = cargo-mutants 27.1 --list 纯源解析（6929/21 文件 >100）；CPD = PMD 7.29 cpd min-tokens 70（226 组，bt/engine/mod.rs 测试夹具 362 起点 + supervisor 测试族为 MDM 轮增量主源）；CRAP = llvm-cov export --format=lcov（stable 通道 llvm-tools；nightly 通道组件装齐但 find 未命中）+ crap_calc.py 过滤 ezr/src（ACTIONABLE_COUNT=122；mouse.rs:178=77.09 锚恒等；property_tests ×9 cov=0 = 既定排除形态）。

## 速度优化轮（20261201，coder）追加
- **外网基准驱动**（.work/tmp/bench2/，会话级）：drive_net.py（getsize 采样，sparse 预分配下失效）、drive_net2.py（st_blocks 采样，fallocate 下失效）、drive_net3.py（UI 台账采样 + 并发页签快照 + 峰值显示口径）、netwatch.py（/proc/net/tcp × fd inode 连接级观测，无 root）、forensic_proxy.py（python 明文取证代理 + ezr 命名代理，记录请求头/Range/响应码/断开时机；ThreadingTCPServer 内嵌线程起）。**UI 台账是外网进度唯一可信源**（任务行「大小 x MB / y MB」详情行正则），UI 峰值显示（头部「峰值 ↓」）= 用户观察口径的对齐面。
- **MDM headless 基准重建口径（ring 覆盖完整版）**：workspace Cargo.toml 四处——rustls aws-lc-rs→ring、tokio-rustls aws-lc-rs→ring、suppaftp tokio-rustls-aws-lc-rs→tokio-rustls-ring、hickory-resolver tls-aws-lc-rs,https-aws-lc-rs→tls-ring,https-ring（**https-ring 漏配 = ConnectionConfig::https 不存在编译错**）；构建 `cargo build -p mdm-engine --no-default-features`；驱动 = crates/engine/examples/bench.rs（`fetch(url, path, opts, progress)` 入口，总时长为核心对表指标）；对表前必须 curl 对照（USTC 对压测 IP 有 abuse 限速，基线漂移误判产品回归）。
- **QA 分段跑**：大套件（TD 25 用例 ~10 分钟）600s 窗口不够——QA_ONLY 按 ID 段分组串跑，分段前必须**先数注册用例全集**（rg '@self.case'）避免漏跑（TD-26/27 漏跑实录）；编号跳空/退役用例（TD-04/14/16）QA_ONLY 点名也不出现属正常（未注册）。

## pieces 在传窗口 bug 修复轮（20261202，specifier）追加

- **新增 fixture 必须同步核查既有 PTY 脚本的槽位腾挪算术**：开机即 Downloading 的任务占槽，排队任务在槽位释放时**即时抢占**（删 N 个下载中任务 ≠ 净腾 N 槽）——本轮 feed-pack 占第 4 槽后 verify_v167 D 臂「两删腾一」失效（D1 恢复臂饿死 12s），改三删恢复。新 fixture 落地 = rg 全部 verify_*.py 的删除/恢复臂逐一复核。
- **PTY 恢复臂（暂停→恢复→观察推进）的槽位竞争者有三类回流源，删除优于暂停**（20261208 verify_v166 D1 修复轮扩充）：sim 是活系统——①等待队列任务瓜分任何释放的槽（v1.67 轮已登记）；②**Failed 任务按 max_retries 自动重试获槽**（win11 开机 Failed→数秒后自动回下载中）；③**Verifying 任务校验完成后回流下载**（gpt4all 同理）。预置状态 ≠ 开机后状态（PTY 脚本跑数秒后预置 Failed/Verifying/Queued 都可能已自动回流占槽）——恢复类断言的目标任务必须用实时 badge 断言锚定（如 D0c「行呈已暂停」），且槽位腾挪必须**物理删除**全部竞争者（删除移除任务不回流；暂停释放的槽立即被等待任务瓜分，暂停 N 个 ≠ 净腾 N 槽）。verify_v166 D1 修复实例：删 3 等待任务仍 FAIL（win11/gpt4all/sintel/feed-pack 占满 5/5）→ 删至仅剩恢复目标+暂停载体+BT 零接触载体（占用 1/5）后恒绿。
- **计数类断言需要确定性观察窗**：🟦 计数 == 并发 数的 PTY 断言必须用「全网格单屏可视」的小 fixture（24 块 < 341 块一屏，且慢速 400 KB/s 保证观察窗内不完成）——大文件任务视口只能看到 1-2 个前沿块，等式断言不可达；采样循环内不 rd 则样本同帧无意义。
- **x/y 完成态判据必须选非整倍文件**：Σfloor 漏末块零头的回归杀手 = 完成态元信息 x/y（96.4 MB → 92/92 块，整倍文件 5 MiB → 5/5 两形态同值杀不掉）；已完成任务在默认「正在下载」页签不可见（filtered() 两页签制：0 = 非完成态、1 = Completed/Seeding），先 `]` 切「已完成」页签再选中。

## pieces 在传窗口产品端实现轮（20261202 coder）追加
- **min_split 默认 12→1024（D105）的测试夹具涟漪面**：min_split 放大后多并发断言的 stub 文件必须 ≥ 2ᵏ×min_split（并发 3 = 三次切分各半 ≥ min_split → ≥ 4 MiB）；小文件在 1 MiB 下**不切分 → 连接数塌缩** → quota 类断言假 FAIL（v147 conns_match 3MB 实录，total 提到 4_194_304 后单跑即绿——负载敏感 flake 判据沿例：单跑绿 + 改动方向解释 = 非 regression）。排查顺序：先算 planner 切分算术（unclaimed/2 ≥ min_split 才切）再怀疑产品。
- **「Range 请求 200 → toast」类测试的前提 = 切分产生 Range 请求**：probe 裸 GET 200 只置 RANGES_UNKNOWN（不学习不发 toast），learn_ranges(false) + toast 在 range 请求分类处（request() 的 200 臂）——min_split 放大后小文件无切分 → 无 Range 请求 → toast 永不可达（mutation m015 实录：300KB→4MiB + 桩节奏 60ms→8ms 后绿）。夹具放大时同步复核**桩吞吐节奏 × 用例 deadline**（4 MiB @ 8 KiB/60ms ≈ 30s > 25s 窗，提速后 4.7s）。
- **QA runner 断言的探测形态漂移先例（④ 臂两代形态）**：v148 注记「探测携 Range: bytes=0- → 0 字节恒 416 → 已失败 → D35 未探测臂」在 MDM 裸 GET 探测（phase-05 v1.3「探测即数据流」）后失效——0 字节资源 200 CL:0 → 任务立即已完成（probed && total == 0）→ 门槛第 4 臂「任务内容为空」端到端**可达**（feature 05 场景 06 ④ 现行口径）。runner 同步以**现行 feature 原文**为权威（qa 文档注记漂移交接 specifier/QA 复核）；完成信号用页签计数「已完成 (1)」防页签头「已完成 (0)」contains 假阳性（wait_for 全屏 contains 口径）。
- **piece-big（2 GiB）套件的磁盘前置**：FR-05-11 预检 need = total−downloaded ≈ 2.1 GB，与 target/（4.6 GB）+ qa-run 临时目录同盘挤压——UP-04 两轮 F 空注记（harness 把非 AssertionError 异常吞为空 F）实为「磁盘空间不足」预检拒绝。**环境性 FAIL 先读快照任务详情「失败」行**（快照 6-14 行即错误原文），再谈断言；磁盘分层清理第三层 = build/<hash>/out 测试可执行物（nightly cargo 新布局，13 目标 ≈ 2.5 GB）+ incremental + qa-run 残留。


## cleaner 重测账轮（2026-12-02）追加

- testing.md — 集成套件挂载对账口径（#[path] 直挂 cfg(test) 模块按挂载面收编新增 src 测试：config(+6)/plan(+1) 在 hardening 双挂载计双份、其余套件 +9/+7/+0 按包含集；ledger 沿袭数与实测差值先按模块分布对账再定归属——v115 974 为多轮沿袭旧数、实测 1138，共享模块分布与 v147 逐模块一致证非回归）+ from_toml 级错误臂测试口径（toml 字符串值才走 parse_speed_strict：\"512\" 触发整数直取臂、\"kib\" 空数臂、\"-1.5kib\" 非有限臂；seed_exit_rule 空表=any_configured 假臂）+ 集成测试目标名以 tests/ 文件名为准（hardening_v115.rs 无 g_ 前缀，ledger 速记名≠目标名）

## architect 轮（20261202）：Planner 属性测试 + 挂载套件计数不变性
- **Planner（MDM 移植）状态机属性用「手写 op 序列折叠」而非 prop::state_machine**：生成 Vec<Op>（Assign/Claim/Commit/Release/Absorb）逐 op 折叠，每步断言分区不变式（分段首尾相接恰好覆盖 [0,size)、start≤cursor≤reserved≤end、worker 不重复持有、downloaded=Σ(cursor−start)），收尾做 save→resume 往返（Ok + 进度守恒）；再加「切一刀→存档→resume→持续认领/提交必收尾」的续传收敛属性。proptest 的 prop_assert! 在 helper fn 内使用时 helper 须返回 `Result<(), TestCaseError>`、调用点加 `?`，早退分支显式 `return Ok(())`。
- **挂载套件测试计数对文件迁移不敏感**：集成套件 #[path] 挂载 bt/mod.rs 全树，产品文件内 cfg(test) 测试随挂载编译运行——同一子树内把测试 fn 从 A 文件搬到 B 文件，套件计数不变（模块路径变、计数不变），可放心做测试就近迁移；跨子树迁移或增删测试 fn 才动对账口径。
- **Segment::unclaimed 是私有方法**：同 crate 的属性测试读不到，用字段运算（end−reserved）替代；pub(crate) struct 的私有方法对外部模块测试不可见是常态，属性测试写「字段级」断言更稳。

## hardender 变异加固轮（20261203）追加

- **Planner 语义快照（加固测试设计输入）**：assign 三段优先级 = ①open 且 start==after 精确匹配（give 全段）→ ②preempt（start==after 且他人持有、非 receiving、空闲达窗）→ ③**仅当无 open 段时**才走 max_by_key 分裂（half<min_split 拒分）；give 统一重置 reserved=cursor、receiving=false；fresh() 头段无主——新 worker 首个 assign 拿全文件、头段留无主，claim 按「首个 worker==Some 的段」定位。加固测试断言流：fresh→assign(1)→claim→assign(2)（此时才分裂）。
- **paused-time 确定性断言替代毫秒窗口**（limiter/refund 类）：`#[tokio::test(start_paused = true)]` + `advance()` + `Poll::Pending/Ready` 探针（Waker::noop() 手工 poll）——比 elapsed 窗口断言（如 750..760ms）抗抖动；cap 边界类（rate+1 vs rate×1.0）必须先 advance 越过 cap 再 poll，earned<cap 时 cap 突变体不可区分。refund 不 notify 在途 waiter，只能影响下一次 take——退款语义测试一律「refund 后再 acquire」形态。f64 cap 突变（×1.0→/1.0）在 BURST_SECS 常量 1.0 下恒等价（const-fold 等价类）。
- **timeout 类突变体确定性杀灭模板**：while 条件/减法方向突变致 acquire 挂死 → `tokio::time::timeout(2s, acquire(N)).await.expect(...)` 真实时钟包装（正确路径毫秒级完成、突变体超时即红），比逐 ms 窗口断言稳。
- **chunk/plan 语义**：fmt_block_size 分支序 = ==MB → ==BT_CHUNK_SIZE → (≥MB && 多倍) → (≥KB && 多倍) → B；0 是 MB/KB 的「多倍数」但被 ≥ 门拦下（`&&`→`||` 突变体令 0 → "0 MB"，一测即杀）。http_chunk_state inflight 条件 = reserved>cursor && cursor/cb==k（reserved==cursor 全领段不算在传）；http_committed_union 零宽段（cursor==start）经唯一消费点 http_block_covered 不可观察 = 等价。dhi>dlo 的 `>=` 突变体等号分支 `done += 0` 贡献为零 = 等价（死差异类：累加无副作用）。
- **可见性受限存活体的处置边界**：模块私有 fn（如 dns::reachable_first 的 len<2 短路臂）被 `#[path]` 挂载的集成测试不可达（Rust 私有仅子孙可见），在不放宽产品可见性的前提下集成侧无杀灭路径——如记录为真存活（非等价）+ 精确杀灭配方（暴露测试缝或 cfg(test) 内补测），移交架构轮裁决，不硬造等价论证。

## QA 终验轮（20261203）追加

- **可见性受限存活体 cfg(test) 杀灭闭环（遗留③销项实录）**：模块内补测配方三要素 = ①唯一 host 名（防 winners 静态缓存跨测试串扰）②3 候选 = TEST-NET-1 不可达×2 + 127.0.0.1 listener（len==3 下突变体提前返回原序即显形）③断言「胜者重排至首位 + 候选数不变」双锚；执行序 = 先人工三态实证（pristine PASS → sed 注入突变 FAIL → 恢复 PASS）再 cargo-mutants 定向收编账目，集成测试不可达的模块私有 fn 只有 cfg(test) 内补测一条杀灭路径（配方见 handoff 遗留③）。
- **定向 cargo-mutants 单点实证与滤选口径假 MISSED**：`-f <file> -F '<file>:<line>' -o <work> -j 1 --no-shuffle --iterate --test-tool nextest --cargo-arg=--bin --cargo-arg=ezr -- <测试滤选>`；-F/--re 是 examine 正则（按 file:line 圈定突变体）。**窄滤选（仅挂新杀灭测试）下其余杀手测试不参战 → 同点位老突变体假 MISSED**（215:18 `==`/`<=` 被 2 候选用例杀、gap215 滤选下显 MISSED）——--iterate 同输出目录换宽滤选（dns::tests）重跑即转 caught；定向实证账目 = 分滤选两段跑的并集，MISSED 先按滤选面归因再入账，不新增账目不重扫。
- **PTY 探针先探后写法（verify_ezr.py S 段重建）**：断言依据 = 双轮独立探针捕获 fixture 稳态值（demo 仿真帧锁确定性：跨运行四色计数、x 值、per-conn cumulative KB 逐字节一致 → 单轮观测值可信钉死）；时间推进值（下载中 x）用结构断言 `\d+/y`、稳态值（y/并发/块大小标签/paused prefill x）钉死；强断言（D107 x==🟩 同源、D106 🟦==并发、四色和=总块数）落**全块可见的小 fixture**（feed-pack 24 块），窗口化大任务（ubuntu 5923 块）只有结构断言可承载（可见 🟩 ≠ x）。列表增项使旧键序漂移（down×10 sintel→feed-pack）——重建前先探针重验行位，旧键序照抄 = 断言错对象。
- **qa/05 ④ 臂注记复核法**：文档注记 = 事实登记非规格原文，改判前双依据 = 源码链路核证（fresh() 探测 range=None 裸 GET + `advertised = status==206 || accept_ranges` → Probed{total=0, resumable=true} → 零字节立即已完成）+ 套件实测对账（UP-06 ④ 臂 7P/0F）——修订保留旧口径退役痕迹（v148 Range 416 形态注记留档），承载面转移（S 登记 → 套件实测）同步改写。
- **wait_file_size 漏传 app= 的停摆陷阱（QA-MT-08 两连 F 根因）**：阻塞式轮询（不泵 PTY）塞满输出缓冲使被测应用停摆——下载/校验/改名全程冻结、终名文件 90s 恒 None，失败快照反而显示「校验通过」toast（snapshot 时 app.text() 泵了一下让其追赶完成，**快照状态 ≠ 轮询期状态**的判读陷阱）；沿袭套件缺陷（HEAD 同形）+ v1.62 代理续传时序移位后咬合。修复 = 传 app=app（MT-04 同款正确形态），复跑 22.3s 到位。判据：deadline 类断言超时且「当前 None」→ 先查轮询是否带泵，再查产品。
；20261205 晚退场回补测试：断言「跨过耗尽时点后的稳态」而非瞬时 dip（电平式收敛下掉行窗是微秒级，100ms tick 不可观测，dip 断言对修复后代码必假红）；确定性构造梯耗尽用 fixture 时间窗（dropuntil_ms：窗口 > 重试梯总时长 ≈15s，退场 attempt 落窗内、回补拨号落窗外，双边界余量 ≥1s），比 seq 计数/Range 匹配鲁棒；三段式（到位→跨窗→稳态收敛）中间段用固定 sleep 跨过而非轮询瞬态
；cleaner 轮（20261205 chunk_done 收敛轮）：CRAP ≥ comp 数学下界（CRAP = comp + comp²(1-cov)³ ≥ comp，cov→1 只能逼近 comp 而非 6）——comp>6 的函数补覆盖永远到不了 6，「CRAP ≤6」必经保持行为拆分降 comp，cov=0.926 的 comp=9 函数 CRAP=9.03 是结构性值不是覆盖缺口，按「拆不动登记口径」处置不硬凑；DRY A/B 双扫的行号漂移噪声：会话内有删行时「逐位置 diff」全是移位噪声不可用，恒等证明改用「(行数,token) 形状多重集 + 文件集」双恒等判据，形状差逐个归因到具体克隆后才可下不增结论（本轮唯一形状差 16行133tok→15行123tok = 死行删除同步缩小 BtProgress 双发送块克隆对，属改进）；写-only 死状态的删除面 = 字段+构造+事件载体链一次清（Task.chunk_done 实例：Task 字段 + Evt::BtProgress 变体字段 + 发送端构造 + on_bt_progress 参数 + 17 文件测试断言同步）——只删 struct 字段会连锁编译错且事件管线残留半截；cargo-llvm-cov 0.9.3 分段管线（--no-report 超被 600s 窗两次被杀后缓存续跑一跳完成、profraw 落 cov-target/llvm-cov-target/、--no-run 报废弃但 report 模式仍工作）；变异点 >100 登记判例沿袭再证（15 文件 964 点、>100 四文件登记移交 hardender --file 分块，cleaner 不强拆）

## architect 遗留清理与枢纽常态化轮（20261205）追加

- **proptest `prop_assert_eq!` 按值取参（移动语义）**：宏展开取所有权——被移动值在断言后仍有借用即 E0382；处置两法：恒等断言放最终使用位（先做借用型域断言再恒等断言，零 clone 零分配），或改 `prop_assert!(a == b)` 引用比较。
- **属性测试触达私有 mod 内 pub(crate) fn 的路径**：app 层 cfg(test) `pub(crate) use` re-export（沿 dialogs::fmt_speed_limit 先例）——引用点写 `crate::app::<fn>` 而非 `crate::app::<mod>::<fn>`（私有 mod 路径不可达）；re-export 只在 cfg(test) 生效不扩产品 API 面。
- **属性测试独立命令与计数口径**：`cargo test --bin ezr -- property_tests`（本轮 89P/62s）——与单测基线对账分离（对账公式只计单测；同 `cargo test --bin ezr` 套件内运行但计数独立登记）。

## 测试基建迁移施工轮（20261205，architect）追加

- **测试搬移的参数语义守恒（file_len ≠ downloaded）**：retry 验证类夹具的「任务 downloaded 字段」与「盘上 .downloading 文件长度」是两个独立自由度——`file_short` 场景故意让二者相异（字段称 1024、盘上 100）。夹具提取（mkapp→retry_verify_fixture）若把两值合并成单参数，该场景静默变质（文件不再短 → 断言翻转）。判据：**从多个相似 setup 提取 helper 时，逐字段核对「哪些值在各站点不同」——同值不同义的字段必须拆参数，不能因数值恰好相等而合并**。
- **Rust 顶层项切分的坑族**：括号计数会被 format!/字符串内花括号与断言消息破坏；跨行属性（#[tokio::test(flavor = ...,\n worker_threads = 2)]）会骗过「向上有 #[ 就吞」的属性行走；`pub(crate)` 不匹配 `^pub ` 前缀正则。可靠做法 = 行边界法：顶层项永远顶格、函数体缩进，剪取区间 = [首个属性行, 下一个顶格行)，fn 的收尾 = 顶格 `}` 行（含之）；迁移完立即 cargo check 兜底，勿攒批。
- **测试块迁移的写路径纪律**：add_cli_task 块收尾是 `    );` 不是 `});`；`async fn` 与其属性行之间的 `async ` 前缀行会让「向上吞属性」停在函数中段（丢 async/属性）——剪切必须含属性块 + 签名整行。收编对账口径：迁移后 bin 计数 = 基线 + 各落位 fn 数（本轮 1240+196=1436），逐模块 `cargo test -- --list` 按前缀分组复核。
- **等待循环提取的语义保真**：deadline 循环（`while now < deadline { tick; if state==X break; sleep }`）提取成 helper 时不得引入「超时即 panic」——原语义是静默落穿、由后续 assert 给出诊断；helper 返回 App 本体、assert 留在站点（消息文案逐站保留）。wait_until 型站点提取为 (App, bool) 返回值对，断言文案不收编。

## hardender 加固轮（20261205）追加
- **靶面与账目**：R1 planner/mod.rs 138 体（136 caught + 1 hang-kill + 3 unviable 编译错 + 1 等价）0 非等价存活；R2 limiter.rs 53 体（42 caught + 7 hang-kill + 2 日志改判 killed + 2 等价）；R5 model/bt.rs 定点 42 体（41 caught + 1 等价）；R6 model/task.rs BT 分支 16 体（15 caught + 1 unviable）；R7 worker.rs 定点 5/35 判（1 hang-kill + 4 覆盖缺口登记）；R8 download.rs 定点 9/60 判（5 caught + 2 hang-kill + 2 覆盖缺口）+ 收敛门 4 体覆盖缺口登记。共 263 体入账、10 覆盖缺口移交（清单见 handoff ④）。
- **等价类四则（按模式库归类）**：①planner assign 抢占门 `unclaimed()>0` → `>=0`＝防御性条件等价——状态机不变量「worker 在位 ⟹ unclaimed>0 或 receiving=true」（give 后 reserved=cursor 且 picked 段 unclaimed>0；cursor==end 即 commit 原子清 worker）使门冗余，失效条件 = commit 非原子清 worker 或新增直构 Segment 路径；②limiter refill `rate*BURST_SECS` 的 `*`→`/`＝常量退化等价（BURST_SECS=1.0 时乘除恒等），失效条件 = BURST_SECS 偏离 1.0；③limiter take `<`→`<=`＝零债务哨兵等价（tokens==0 时 Mark.at=earned，owed=earned₀−earned_t≤0 → left 恒 None），失效条件 = owed 阈值改 0 或 earned 单调性破坏；④bt span_sum `lo<hi`→`lo<=hi`＝空交集加零恒等，失效条件 = sum 改非加性合成。
- **加固测试杀灭二则**：limiter `refill_at_zero_rate_leaves_banked_tokens_untouched`（Bucket 直构 tokens=5 调 refill(0)——杀灭 `>=` 卫语句恒真变体，防 min(tokens,0) 清零已存令牌）；bt `zero_size_selected_files_do_not_panic_and_do_not_cover`（零尺寸选中首文件 acc+size-1 u64 下溢 panic 杀灭 `size>0`→`>=0`）。bin 1436→1438、g_live 1021→1023（文件尾测试经挂载收编双计数 +2/+2 自洽）。
- **hang-kill 判据复证**：限速器/规划器突变体高挂死率真实（limiter refill 系 6/53、planner release→()/absorb_next→true 各 60-300s timeout，≥3× 裸耗时）；timeout=杀灭入账，与 MISSED（测试全绿通过）严格区分——套件截断产生的「日志含 FAILED 但 verdict=missed」按日志证据底座改判为 killed（limiter 105:9/111:28 实录）。
- **覆盖缺口十格移交口径**：worker 臂（stop 门 ||、NoRanges make_single||holds、Cancelled 不标 Retrying、refused cap `>=`）+ download（ep_snapshot→Default 需 proxy-only fixture、reroute_guard_hot→true 需 refused 学习集成断言）+ 收敛门（`set.len()<cap && can_grow` 的 `&&`→`||`/`<`→`<=`/`==`/`>`——行为可辨 [churn/过度 spawn] 但现套件不断言 spawn 计数）——建议下一 hardender 轮以定向 fixture 补杀（细节见 handoff ④）。
- **软 Gherkin 漂移地图（symlink 桥接后）**：22 feature = 11 全复用（integrity-check 74/slots-queue 14/throttle-proxy 101/tui-display 74/named-proxy 46/modify-task 52/cmd-window 36/add-bt 69/modify-bt 18/bt-anti-leech 10/trackers 17）+ 11 漂移 348 格（config-template 152/http-turbo 62/persistence 66/add-task 10/ui-pieces 22/resume-sidecar 18/reload-config 10/bt-engine 3/retry-backoff 2/ui-conns 2/download-engine 1）——漂移 = v1.64/13-http-turbo v1.3/MDM 期规格编辑后场景哈希失配，须重建执行层（runtime.py/adapter.py 按 notes 928 契约）方可收口。
- **⑦ CRAP 复核结论**：supervise 行覆盖 0.8316（llvm-cov 全 bin 口径；未命中 633/647/673-692 = set-empty dead-end 错误臂，沿袭「误差臂归集成套件」）→ CRAP=9.39（登记口径 9.01；均 ≥ comp=9 数学下界）→ 维持「连贯单元不拆」登记；take_id 100%。

## hardender 遗留清理轮（20261206）追加
- **⑨覆盖缺口十格收口（4 gapk 加固测试杀灭 6 格 + 4 等价论证）**：加固测试落 supervisor::tests（供 fixture），非文件尾新模块；①`gapk_refused_cap_exit_shrinks_conns_while_others_work`——429 全拒 + 台账双开段 + 3s 内 conns 2→1 断言，杀 worker 145:38 `>`→`==`/`<` 与 download 138:9 guard→true（cap 学习后他人仍在场时 capped 主动退出， mutants 145:38 `>=` 不可观察=solo 相位 learning 残留效应窄窗，随 41:32 家族宽面捕获）；②`gapk_fatal_fault_marks_conn_retrying_with_reason`——**fatal 标记的杀灭面必须选 FileChanged（digest 失配）而非 NoRanges/404**：NoRanges 走 122 臂不经 134 标记臂、404 非 is_fatal 走重试梯（failures 169 行标记在原/变体两可观察）；x-oss-hash 失配 206 → FileChanged fatal → 134 臂 Retrying(非已取消) 断言，服务端阶梯延迟 30ms+seq×70ms 扩 mark→clear 窗口至 ~70ms 供 1ms tick 捕获；③`gapk_worker_exit_mid_download_recovers_to_cap`——降额 2→1→复升 2 的配额舞步（唯一恢复路径 = 630 收敛门，无 is_empty 分支混淆），杀 630:22 `<`→`==`/`>`；④`gapk_proxy_configured_workers_use_ep_snapshot`——**首字节延迟 200ms 服务模式是 ep_snapshot→Default 的确定性杀灭面**：chunk 未就绪而 ep_reroute 立即就绪 → select 恒走 Gate::Ep → Lost 循环永不完成（loopback 快服务下 chunk 与 Ep 随机竞速、下载仍完成=假 MISSED 的根因）；⑤等价论证 4 则：41:32 `||`→`&&`（门是快路径——worker 停止时全部经 receive/retry 的 cancellable 内停观测或 arm131 退出、循环顶重入窗口微秒级、release/claim 状态不入 sidecar、conns 被 stop_connections 清空=死差异）、124:65 `||`→`&&`（分歧前提 seg[1..] 有进度 ⟹ 字节来自 206 ⟹ RANGES_YES ⟹ 后续 200 走 per_node/RangesUnavailable 而非 NoRanges=分歧不可达）、630:37 `&&`→`||`（ghost spawn 仅在 can_grow=false 时发生而 assign 必 None、ghost 无 conn 行无字节=不可见）、630:22 `<`→`<=`（内层 while 重新守卫 set.len()<cap、外层门无独立动作=死差异）。
- **fixture 设计三坑（room 竞态族）**：①fresh 探针体 worker 的 room 在 w2 split 前后取值竞态——w1 可拿到全文件 room → 秒完成遮蔽杀灭面（122:9 首次假 MISSED 的根因），**台账双开段（committed [(0,1MB),(2.5MB,3MB)]）使每个 worker 的 room = 自身整段、无 split 无竞态**；②.resume 台账的 .downloading 文件须预分配全长（total 字节、committed 区填 pattern）否则一致性拒绝「断点文件大小与台账不符」；③Service 响应把 Range 回显进 Content-Range 时 start 必须等于请求 from，否则 BadRange。
- **cargo-mutants 快面/宽面两段并集判据实效再证**：快面（--skip 慢测 17 项，face 87s→31s）判 52 幸存体 → 宽面（全 supervisor::tests 87s）捕获 42 = 假幸存——**快面幸存体不可直接入账，必须宽面确认**；宽面真幸存 10 中 4 等价（上）+ 6 超台账区（190:9 learn_ranges 返回值双调用点均忽略=死返回值等价、312:5 direct_client ×2、336:23/336:49 ×3 first_try 梯计数弱观察面）移交；manifest（worker 13-182=35 位点 + download 105-260+578-730=59 位点，与上游 R7 5/35、R8 9/60 记录精确重构对齐）内零非等价存活。
- **僵尸 profraw 泄漏**：instrument-coverage 手工管线的测试二进制在 LLVM_PROFILE_FILE 未覆盖的路径（cargo test 直跑）会在 cwd 撒 default_*.profraw——交付前 pristine diff 前先清理，pristine-ezr 比对应排除 target/ 与 profraw。
- **CRAP DA-行口径**：行号区段覆盖率必须只计 lcov DA 行——把注释/空行行号计入分母会把无 DA 的行误判未覆盖（supervise 区 123 行→96 DA 行，0.6504→0.8333 修正实录）；CRAP 回归判定锚 = missed 行集恒等（本轮 633/647/673-692 与登记完全一致）+ take_id 100%。
- **软 Gherkin closed-先拒执行层重建实录（⑩收口）**：四件套（generator.py 嵌 IR entry + metadata/slug；adapter.py NDJSON worker 差分定位单格、base = feature_json 上溯三级；drive.py 逐 feature parse→generate→baseline→mutator --level soft --equivalence-filter --json）落 .work/tmp/aps/；**IR examples 的 rows 列名陷阱**：普通列名恰为 "rows"（05-ui-pieces 的 rows=3 显示格）会误触发 rows-form 启发式——判定必须 `isinstance(ex[0].get("rows"), list)`；**退役占位场景（无步骤无示例）是合法 IR 形态**（13-http-turbo-12/13b「退役，留空不重排」），baseline 校验不得要求 steps 非空；baseline 语义 = closed 域词法校验全绿（产品面锚由 qa/runners 独立承载，20261121 定案），变异 job 一律单格差异（多格=协议偏差 infra）。22 feature 收口账：漂移 348 格全杀（152+62+66+22+18+10+10+3+2+2+1）+ 11 feature 全复用（executed=0、SkippedScenarios=全）+ FilteredEquivalents 17 精确消耗（retry 6/modify-task 4/ui-conns 3/slots 2/named 1/cmd 1）+ Survived=0/Errors=0 全绿；跑完 git checkout -- project/features/ 恢复字节原样（mutator stamp/manifest 回写是正常行为）。
- **DRY +4 克隆的归零路径（新增强化测试过 DRY 纪律实例）**：gapk 测试引入的克隆 = ①done-pump 循环与既有测试同形、②服务端 206+流式体双份、③Range 头解析循环第三份拷贝——处置 = `gapk_serve_range`/`gapk_wait_done` 本地 helper + **read_range_header 共享 helper（mock_server 与 gapk_http_server 双侧调用，机械等价提取）**；残差 (8,72) 对（281↔2511）经共享提取消解，CPD 244 恒等且 (20,161)→(12,93) 克隆族缩小=净改进；mock_server 机械重构后 bin 1442/g_live 1027 全量复跑证零回归。

## hardender 补杀收敛轮（20261207）追加
- **⑪真幸存补杀的合成闭包单测配方（计数型探测不必起真服务器）**：first_try 是泛型异步
  fn——合成 attempt 闭包（AtomicU32 计数 + Fault::Status(500) 瞬态）即可直接单测重试梯；
  `#[tokio::test(start_paused = true)]`（dev-deps tokio test-util）虚拟时钟把 1+2+4+8s 真实
  睡眠梯压到 0.03s。杀灭矩阵：梯界恢复测试（MAX_RETRIES 次失败后成功，断言 Ok 且恰
  MAX_RETRIES+1 次尝试）杀守卫→false 与 `<`→`==`/`>`；越界放弃测试（MAX_RETRIES+1 次失败，
  断言 Err 且次数恒等）杀 `<`→`<=`——**整守卫替换语义（guard→true）与 &&→|| 也由越界测试
  顺带杀灭**（guard→true = 无界重试，第 MAX_RETRIES+2 次成功即暴露）。direct_client 单测
  双断言杀双向：hostname URL（localhost）得 Some（try_system 仅读 /etc/resolv.conf 构造，
  不发网络请求）+ 空串得 None（parse 失败臂）——→None 与 →Some(Default) 一测双杀。
- **cargo-mutants fn 体替换突变体的定位行惯例**：fn 体替换（→false/true/None/Some(Default)）
  的台账定位 = **体首行（签名行 +1）**，非签名行——ledger 行号对位前先 `--list` 校准再圈定
  （-F 用定位行）；本轮实测 learn_ranges 台账 190:9 = 签名 189、direct_client 312:5 = 签名 311。
- **哨兵 worker 探测软 Gherkin 复用/漂移面（绝不伪造 verdict）**：--runner-worker 挂只回
  infrastructure_error 的哨兵进程——manifest 复用判据（feature_path 逐字 + scenario_hash +
  filter hash + 存档 Survived/Errors=0 + mutation_count 可复算）全过的场景被跳过
  （SkippedScenarios/Mutations），漂移格真实执行命中哨兵 = fail-loud Errors。漂移面**逐轮
  确定性复现**：本轮 348 格（152+62+66+22+18+10+10+3+2+2+1）与 20261206 登记逐项一致、
  11 feature 全复用（executed=0）同构——复用面本身就是零漂移回归判据。复跑后必须
  `git checkout -- project/features/` 恢复字节原样（stamp/manifest 回写沿袭）。
- **四件套执行层为会话级资产，跨沙箱按 notes:928 契约重建但 closed-域表需重新推导**：
  runtime.py 的 closed 域/open_int 界值表随旧沙箱 .work 丢失；契约（IR 展开、格键、
  exit 0/1/2、slug 算法、base 上溯三级、大驼峰 summary 键）可完整复原，**域值表内容不在
  契约内**——从 qa/01-*.md 规程重新推导属立轮工作量，不得凭记忆或语义猜测拼装（伪判据）。
- **⑧mock fixture 收敛的四个单源落点**：①请求读骨架 8 处 → `support::read_mock_request`
  （返回 `Option<Option<String>>`：外层 None = 无请求行（EOF/错）由调用方决定 return/continue
  语义，内层 Option = Range 头捕获——排干型站点用 `.is_none()` 判别）；②body 流式写循环
  3 处 → `serve_mock_body(w, start, limit, slow_ms, fill)`（**闭包参数传 fill 避免第三份
  fill 拷贝**；inclusive end 统一为排他 limit=end+1；慢速 sleep 移到 pos 递增后—时序无观察差）；
  ③Failed 等待循环 3 处 → `wait_failed_downloaded(rx, deadline, invalidated_msg)`（panic 消息
  参数化，各测试期望断言留站点）；④既有 read_range_header 折叠删除（唯一调用点全数收编）。
  mock_server 的 opts 矩阵响应构造区与形状分歧对**不强行提取**——强提取引入闭包链/参数链
  膨胀违反参数链纪律；CPD 244→233 为新口径（涉及文件克隆族 30→21）。
- **⑦CRAP DA-行口径复核恒等再证**：supervise 区 578-699 DA 行 96、覆盖 80 = 0.8333 恒等；
  missed 行集实测 {633,647,673-685,688-690,692} 全部落于登记区间 {633,647,673-692}（非 DA
  行不计分母——同族行号 676/684-687/691 为注释空行无 DA 记录）；take_id 720-729 DA 行 8 全
  覆盖；CRAP=81×(1-0.8333)³+9=9.38 恒等 → 维持不拆登记。crap_calc 原始表含测试码函数与
  bt/engine 已登记缺口区（mutation-gap-registry 沿袭），热点判读先扣除非产品区与已登记区。
- **测试基建迁移轮新增 dkil 测试的双树收编自洽**：加固测试落 src 内 tests 模块后同时被
  bin 全量与 g_live 白盒树收编（bin 1442→1445、g_live 1027→1030，双计数 +3 一致）——
  src 内测试 = 双树双计数，对账时两处同增量即自洽。

## hardender 四件套执行层重建轮（20261206，hardender）追加
- **closed_table 物化设计（runtime 免 base IR）**：closed-域值表 = 逐格原值单元素域物化进 column_schema.json（键 `<stem>|<sidx>|<rowidx>|<col>`，本轮 1171 格）——runtime 判变异只需 schema + 变异 IR，不依赖 base IR；baseline 双语义 = schema 覆盖完整性（每格必有域条目，缺即 infra fail-loud）+ 值恒等（IR 值 == schema 值，特征漂移即 stale fail-loud）。显式条目只收裁定面（open_int 界值 / 多元素 closed 值集），缺省 closed-singleton 由表承载——「不得凭语义猜测拼装」的落点 = 无一值系臆造，全部经规程绑定台账（qa-row/qa-doc/runner/feature-embedded 四源）承载。
- **探针先行 + scratch 副本校准跑（批量判定采信前置）**：已知答案探针族（slug 双版 22 路径恒等 / 基线绿 runtime+entry 双路 / closed 阳性杀 + 无操作变异存活 / open_int 合成条目界内活·界外杀·非整数杀 / closed 集合域双向 / stem 失配·缺列·多格差分·坏行 infra / adapter e2e test_failure）全过后才采信批量 verdict；校准跑用 features 副本——副本路径 ≠ 存档 feature_path → manifest 复用全失效 → 全变异体执行（16/16 killed），零接触真实工作区。
- **手动复刻 mutator 命令的 env 断链陷阱**：adapter 的 stem 依赖 APS_FEATURE_PATH 经 mutator → adapter（ProcessBuilder 继承）传递——手动命令忘设该 env → 全部 job infrastructure_error（"APS_FEATURE_PATH not set"）＝fail-loud 正确行为，不是四件套缺陷；drive.py 是唯一权威入口，手动探跑必须带全 APS_FEATURE_PATH/APS_SCHEMA/APS_FEATURES_DIR。
- **IR 文件名 = `<stem>.json` 纪律**：generator 从 IR 文件名推 stem 再拼 feature_path（两参数契约下唯一来源）——IR 存成别名（如 ir.json）→ stem='ir' → schema 键全失配 → 基线 fail-loud（16 格 no-entry 实录）。
- **entry.py 生成模板的 format 花括号陷阱**：json.dumps 的 `{}` 与 str.format 占位符冲突——IR 字面量必须经 repr() 包装成带引号 Python 字面量再入模板，否则生成 entry.py 语法/类型错误（json.loads 收到裸 dict 实录）。
- **QA 用例 id 两族形态**：qa/NN-*-qa.md 用例表 id = `QA-<两字符>-NN`，两字符段可含数字（QA-01-06/QA-01-14 属 phase-01 文档）——提取正则必须 `[A-Z0-9]{2}`，纯 `[A-Z]{2}` 会漏 phase-01 全部行（21 行漏绑定实录）。
- **rows 列名陷阱现役实证**：05-ui-pieces 场景 04（sidx 3）现存名为 rows 的显示格（值 '3'）——block-form 判定 `isinstance(ex[0].get("rows"), list)` 在本轮 IR 上正确区分（str 非 list → 平铺行），契约条目继续有效。
- **runtime 行内复核（单行执行的第二道防线）**：受影响行全部格复检域内——单格变异下其余格必原值，若出现域外格 = job 损坏 → infra，不给假存活。
- **本轮收口账（对账锚）**：total=348 killed=348 survived=0 errors=0 filtered=17 skipped_scenarios=175 skipped_mutations=806 reused_features=11；守恒式 348+806=1154=Σmuts−17filt；逐 feature 漂移面与 20261206/07 登记逐项恒等（config-template 152/http-turbo 62/persistence 66/ui-pieces 22/resume-sidecar 18/add-task 10/reload-config 10/bt-engine 3/retry-backoff 2/ui-conns 2/download-engine 1）；杀灭样本抽查 = 逐格 closed-singleton 域外先拒（δ 形态：dither 大小写翻转 / 整数 ±(1..9)）。

## specifier 遗留项收口轮（20261206，specifier）追加
- **QA 套件文档两记录面纪律（⑬ 型漂移形态与收口）**：qa/NN-*-qa.md 的用例行「操作」字段 = 对应规格场景示例表值的**镜像**（边界值以规格为准；规格改版必须同步行字段——重定向上限 10→20 后「11 跳」已不再超限，行字段留旧口径 = 该操作已无法触发待测行为，用例行沉默失效）；表头同步注记 = runner 实录（执行层参数可与规格边界例不等值，但须同判据域并显式声明等价性）。两记录面混用（注记已记新值、行字段沿旧口径）即 ⑬ 型漂移——下游以用例行作钦定依据复判时会拿旧口径当现行。仅操作字段同步、判据面零改动的收口，注记必须三事并声明：判据零改动 + runner 实录值 + 等价域范围，避免收口后读出新的「行↔runner」漂移疑云。
- **引擎修复恢复判据可达性后的绕过退役三层收口法（⑤ 型）**：执行层因判据不可达而引入的绕过手法（v1.62 期 runner「暂停→恢复」确定性重连触发——动态分段长连接下大文件新连接遥不可及）在引擎修复（20261204 端点改道门）恢复判据直接可达后必须三层收口：①规格条款改判（feature 场景出修订注记并升版本；场景正文只写可观察链——「存量连接经端点改道立即以新端点重发 + 任务不暂停 + 连接数守恒 + 字节单调」，引擎机制名（watch 通道/改道门）只入修订注记作溯源，不进步骤正文）；②QA 套件行判据同步 + 通过准则分臂（并发臂 D19+D30 / 代理臂端点改道口径分离，不共用一句「立即生效」判定）；③runner 移除绕过归执行层角色移交（规格角色不越权改 runner，移交项在 handoff 与答复中显式登记）。绕过登记的 handoff 待批项随收口结案回填——悬挂审批态不清即 ⑤ 类沿袭轮次重登记的根因（同 testing.md「登记类注记不是终态」条款）。
- **规格文字修订的 APS 权威验证路径（bb 阻断期的 Go 兜底执行）**：bb v1.13.230 发行资产经 ghfast/gh-proxy 双镜像 404（资产名漂移，「先查清单再装」纪律再证）→ 沿 engineering.md Go 版兜底规则与 2026-11-09 specifier 先例：gh-proxy clone APS 仓（cmd/ 三件）+ aliyun Go 1.23.4 + goproxy.cn build parser/dry-checker。验证形态 = **parser + dry-checker 双基线对比**：HEAD 版经 `git show HEAD:<feature>` 落临时 feature 产 IR，与修订版 IR 各跑 dry-checker，findings 集合对比——本轮结果 = 修订版 7 findings ⊆ HEAD 9 findings（消除 2 条旧场景 03 文本引发的 near-duplicate/possible-synonym，零新增），文字修订同时改善 dry-check 画像属修订质量正面信号。gherkin-official（官方 Python 解析器）只作方言预检：不识别项目 6 空格步骤续行方言（15/22 全绿、7 份既有失败集 = 基线形态非回归），不可作权威判据。

## hardender ⑯ APS 复判锚重推轮（20261206）追加
- **四件套最小重建口径（closed 二分定案后立轮工作量坍缩）**：open_int 退役、全格 closed 后，closed 域表语义裁定面归零——generator 从 base IR 机械物化每格 closed-singleton 域（原值单元素域，键 <sidx>|<eidx>|<col>），FILTERED 17 由 equivalence-filter.json（随工作区流转，mutator 侧 --equivalence-filter 消耗）承载——「closed 域值表需从 qa 规程重新推导」的立轮工作量（20261206 四件套重建轮登记）坍缩为纯机械物化 + 基线自检（覆盖完整性 + 值恒等回读）。域表格数 = Σmuts（含 filtered）自校（03-modify-task 56 = 52+4 实证）。
- **差分复用判据口径校算表（soft 级锚重推的对账公式）**：manifest mutation_count = executable = summary.Total（FilteredEquivalents 另计不占 Total）；equivalence_filter_hash = sha256(filter 文件原始字节)——文件字节不变即恒等（工作区流转保真即恒等）；feature_path 逐字匹配是复用前提（副本探针因路径失配全执行——校准探针已知答案的正向利用）；场景哈希失配 → 该场景 executable 格全部重执行、其余场景复用合并（merge 沿旧 tested_at）。守恒式：ΣKilled+ΣSkipped = Σexecutable，Σmuts = Σexecutable+17filt 恒定（规格格数不变时）。
- **mutator job 协议实测（bb 1.13.230 + patch）**：job 四键 {id, feature_json, generated_dir, work_dir}（spec 的 timeout 键未实现）；base = feature_json 上溯三级 + /base/feature.json（<work>/mutations/mN/feature.json → <work>/base/）；runner-worker 命令按空格切分为 argv、ProcessBuilder env 继承——adapter 的 schema 路径经外层 export APS_SCHEMA 注入（无需 mutator 侧传递）；job.feature_json 文件名恒为 feature.json（stem 不可从 job 推导——schema 键设计避免依赖 stem）。
- **漂移面稳态语义（每轮 soft 跑的确定性重执行账）**：features/ 经 git checkout 恢复字节原样后，mutator 回写的 manifest 同步回退——历史漂移格（348：config-template 152/http-turbo 62/persistence 66/ui-pieces 22/resume-sidecar 18/add-task 10/reload-config 10/bt-engine 3/retry-backoff 2/ui-conns 2/download-engine 1）每轮 soft 跑都重执行并全杀（登记哈希恒旧 → 判据持续 fail-loud）；新规格改版漂移（本轮 v1.39 场景 03 +4）叠加其上 348+4=352——漂移面是稳态账（复用判据的确定性重执行），不是一次性修复项；SkippedScenarios 175→174、SkippedMutations 806→802、reused_features 11→10 与 ⑯ 预期逐项精确一致。

## QA 终验轮（20261207，six-pack/QA ⑮+①）追加

- **回环亚秒下载的三重瞬态陷阱（13 套件终验实录）**：①「下载中」亚帧瞬态不可锚定（QA-DE-16 判例扩面：ten-m/8MB 级回环 <1s 完成），断言锚「已完成 (N)」页签计数 + 终文件 rename 落定；②wait_file_size 必须锚**终文件**——part 完成即改名（锚 part = 永远 None）且 part 名义尺寸经稀疏预分配**即刻满额**（锚 part 尺寸 = 假完成）；③「已完成 (N)」计数随同 case 累积（registry 同 HOME）——N 硬编码必假红，用「wait 前读基数 +1」或「终文件已存在 && 计数 ≥1」早退形态。
- **fixture 序号门控面（QA 工具入口扩展，单测 42 钉死）**：per-(path, `?w=`) 请求序号 + fail/stall/slow 三族 from/until 窗口（缺省全量 = 旧行为零漂移）+ `speed2`（慢窗外速率）+ `stall_ms` 体延迟（headers 即发——TTFB 延迟会让 planner 无尺寸可用，段内新请求判据必须体延迟）+ 访问日志 status 字段（arrival 语义保留）。日志行序 ≠ 序号序（并发写互锁乱序）——按序号断言只能经参数预判，不能按行序。
- **端到端请求形态断言三律**：①开区间 `bytes=N-` 禁入（D99③）全用例统一终审；②区间两两不重叠**不可从日志判定**（抢占截断使被截段与重认领段合法重叠，twelve-m 实录 [2MiB,5MiB] 与 [3MiB,5MiB] 并存）→ 起点唯一性 + D101 对齐承载，planner 不变量归产品单测；③并发波次 = 首波前 N 条时差 ≤400ms（坡道波），piece 完成触发的后续切分拨号不混入首波判定。
- **产品缺口两处（QA 职权处置）**：①**探测流路径无 text/html 检查**——GotWebPage 只在 worker 分段拨号路径生效，小网页（探测流覆盖全文件）被当文件保存——flow.rs fresh() 补 4 行（`mime_is_page` → `Flow::Failed(to_failure(&Fault::GotWebPage))`），bin 1445P/0F 复验零回归；②**HostLimits 学习 = 进程级 EngineShared**——跨任务生效前提 = 同进程（第二任务必须同 app 添加，新进程学习表全空）；cap := 拒绝时刻 receiving_workers（hosts.rs 单测钉定语义），拓扑敏感（探测流持续在途 + 重拨竞速 → 本拓扑 cap=3），规格例列 cap=2 为 fixture 拒绝阈值非学习值本身（已裁决：features/13 v1.68 / qa/13 v1.68，按实现语义增注学习值口径）。
- **令牌桶突发预算进测量口径**：burst = rate × 1.0s（throttle_burst_cap_is_rate_times_burst_window）——稳态速率测量的 skip 必须 > rate×1s（HT-06 20MiB/s 臂 skip=10MB 实测 25.11MiB/s 假超额 = 突发未耗尽；skip=26MiB 后 ±10% 达标）；任务级热改测量窗需避开在途排水（confirm+4MB 起窗 + conns=2 降缓冲存量）。
- **20 场景拨号经济学**：HT-19 conns=4 + 403 窗 [3,4] 恰落增长拨号（conns=2 时全文件仅 2 拨、窗不可达）；HT-16 不可切分臂 = 探测流单连接完成（planner 懒增长：piece 完成事件驱动，不可切分文件无增长需求，规格 conns_cap=1 例列自洽，min(8,⌈size÷64KiB⌉) 公式为坡道拨号上界——已裁决：features/13 v1.68 增注懒增长收窄，规格表述歧义消解）；HT-18 shed 需 `speed2` 把其余连接降到 1.5MB/s 保证下载时长 ≥2s 覆盖 SHED_GRACE（全速回环 <1s 完成则 shed 永不触发）；HT-05 退避梯 8→16 观测 ≈52s（6 次连接尝试耗尽 ~15s + 应用层倒计时）。
- **v1.39 端点改道 e2e 直测成立（⑮ 销项）**：QA-MT-03 移除「暂停→恢复」绕过后 48.6s 一次全绿——切代理确认后 proxy 日志 <10s 新请求 + 任务不暂停 + 连接守恒 + 字节单调全部直接可达，v1.62 期的绕过手法与偏差登记正式退役。

## MiniTerm PTY 断言的坐标空间混用三坑（2026-12-08，specifier v1.70 轮追加）
- **坑一：CONT 过滤串与原始网格列混用**：check_popup_integrity.py 的 MiniTerm 用
  CONT（\u0000）占宽字符右半格；`rows()` 过滤 CONT 后的字符串索引 ≠ 原始网格列。
  locate_dialog 类「在标题行找 ╭/╮ 定框」得到的框列属于**标题行的过滤空间**（标题行
  CJK 产生 CONT 压缩 ≈ 每字 1 列），拿去切片**几乎全 ASCII 的数据行**（无压缩）会整体
  偏左若干列——树行尾「下载进度」百分比列被恰好截掉（verify_v170 B 组首跑全灭根因）。
  处置：框定位与行切片统一走 `raw_rows()` 原始网格空间，CONT 仅在最终拼文本时过滤
  （`proj()` 返回 (文本, 原始列映射) 供按钮中心等换算）。
- **坑二：整屏行断言不能用 endswith**：任务条目行 3 是**整屏行**——列表内容之后还有
  列表面板右边框（║/│）与右侧详情面板内容，`l3.endswith(" LT -")` 永假（伪 FAIL 与
  真实零速窗并存，A 组首跑全灭根因之一）。处置：项值断言用正则取值（` LT (\S+)` →
  与 "-" / "--:--" / 数字比对），不锚行尾。
- **坑三：工具输出层吞 `[h` 序列的显示伪象**：Bash/rg 回显含 `[h` 的文本（如
  `filtered()[hi]]`）会吞掉 `[h` 显示成 `filtered()i]]`，与 Read 工具输出互斥、疑似
  文件损坏——实测 hexdump 字节级裁决文件无损，纯显示伪象（与 v1.64 轮 `ttp]` 伪象
  同族）。凡「两工具输出矛盾」先 hexdump 终裁再动手改文件。
- **编排：demo 零速拨号窗与槽位饿死**：手动恢复任务（空格）→ Queued（start_delay
  1.5s）→ Downloading + 全连接 ConnPhase::Connecting（phase_in 0.2–1.5s 交错）→
  speed 恒 0.0 直到首个带进度的全局速度 tick（SPEED_TICK 1s，EMA 0.2）——零速显示窗
  ≈ 0.2–1.2s，确定性捕获 = 0.03s 紧轮询 + 2 轮兜底。任务级下载槽位 5 个：paused 释放、
  **Failed + retry_in=Some 占槽**（enforce_slots：Downloading 强制 true / Failed =
  retry_in.is_some()）、补位按 tasks **数组序**而非排队序——恢复任务不先暂停占槽任务会
  **饿死在队列**（「排队第 N 位」长期滞留，verify 首两轮 A 组失败根因）。确定性编排 =
  先暂停全部下载任务腾空槽位（含目标任务自身）→ 恢复目标（队列前位的初始排队任务先吃
  3 槽，目标拿第 4 槽）→ 捕获后为下一臂再暂停目标腾槽。
- **导航与定位**：demo 默认页签 = 正在下载（11 项非完成任务；seed 顺序 sintel=9、
  feed-pack=10 为末项）；goto 键盘扫描必须**双向**（从末项向下找上邻项永不收敛——
  首跑 sintel 暂停失败根因）；`row_of(任务名)` 命中的是条目**行 1**（名称行），速度/LT
  在 i+2 行（item_l3 辅助）；单测（TestBackend 120×40）与 PTY（120×44）行为一致性
  依赖同一数据源，但 TestBackend 测不出 PTY 的坐标空间类伪 FAIL，两者互补不可替代。

## 产品端 QA runner 断言锚定与零速窗构造（2026-12-08，coder v1.70 轮追加）
- **任务行断言锚定 = `││` 左段切分**：EZR 主屏 pyte display 的任务列表行与
  「任务详情」面板同行拼接（120 列布局），详情面板显示的是**当前选中任务**——
  按整行找「目标任务名 + [HTTP]」会命中详情面板显示目标任务内容、列表左段
  实为另一任务的行（QA-TD-02 停滞臂首跑误配根因）。处置：行过滤与项值断言
  一律先 `row.split("││")[0]`（左段 = 任务列表语义区）再匹配；百分比是任务
  行内**右对齐列**（与任务名不相邻），取数式 = 左段 rstrip 后 `(\d+\.\d)%$`。
  与既有「跨行拼接陷阱」（683 行）同族，此为产品端 runner 的可执行口径。
- **HTTP 零速观察窗构造（D108 runner 臂）**：`?stall_from=2` 不构成零速窗——
  探测连接（ordinal 1）不受门控且会**整流交付全文件**（2MB 秒完，「会话已
  下载 2.0 MB」；planner 后续段请求认领时字节已被探测连接喂满）。正解 =
  config `[http] http_concurrency = 1` 钉单连接 + `?stall_ms=600000&stall_until=1`
  钉探测连接体延迟——headers 即发（尺寸已知/支持断点续传）、body 停滞、无段
  请求接管 → 读超时（30s）前为稳定 `↓ 0 B/s  LT -` 观察窗（QA-HT-03 探测
  连接语义同源）。roots 检查：探测请求 = 序号 1（QA-HT-03 stall_until=1 同源）。
- **BT 零速任务构造（D108 runner 臂）**：tracker 指向死端口（本机未监听端口）
  → announce 失败无 peer → 任务下载中恒 `0 B/s`（明细行 ` LT -` 稳定）。第二
  实例必须**独立 home**（产品 UDS 单例锁按 home 隔离；复用 home 会撞已在运行
  单例守卫直接退出）；save_dir 可与主实例共享只读（无 peer 无落盘字节，无写
  冲突）；config 落 `<home2>/.ezr/config.toml`（EZR_BIN 仅经 config 取
  download_dir，EZR 的 save_dir 参数只 mkdir 不下发）。
- **BT 任务行百分比按 piece 粒度步进**：列表行百分数 = downloaded/total，
  downloaded 随 piece 完成跳变（piece 256KiB/total 2MiB = 12.5% 步进）——
  门控带必须按步进落点设计（26–40% 带内唯一落点 37.5% = 3 piece）；seeder
  `upload_limit` 按 libtorrent settings `upload_rate_limit` 生效（24KB/s →
  ~10.7s/piece）。**修复轮 20261208 改判**：BT 文件级分布 = rarest-first 乱序，
  「a 灌满/b 半灌」的顺序分布形态退役——门控带只保证混合分布（非空非满）。
- **真实 piece 分布的 E2E 断言写结构不变式，不写具体分布**：rarest-first 选片
  不可预测 → 文件行值断言 = ① piece 粒度步进集合（2 piece/文件 →
  {0.0%, 50.0%, 100.0%}）；② piece 数守恒 Σ 文件值（每 50% = 1 piece）==
  任务行百分数 × 8/100；③ 目录行 = 子树合计 == 任务行百分数。算法级乱序
  判别（首文件非灌满而后置文件先有字节）下沉到确定性产品单测（固定
  done_blocks fixture 的几何交集断言）——E2E 层不赌随机分布。
- **编辑态判别窗 = 先暂停冻结 piece 集**：下载中任务树列值随 piece 完成跳变，
  「勾选前后读数不变」判别式会被恰好落进的 piece 击穿（旧 c/d=0.0% 锚在真实
  分布下失效）。正解 = 空格暂停（`_cycle_to_visible "已暂停"`）→ BtProgress
  停发（on_bt_progress 只在 Downloading/Seeding 落值）、on_bt_stopped 一次性
  落终态 done/partial/downloaded 同帧一致 → 取消勾选后四文件读数**逐行严格
  相等**（比锚点判别更强，且不受分布影响）。
- **ui 层集成测试的树导航走 on_key 用户路径**：`bt_list_move/bt_toggle_expand_
  at_cursor/bt_toggle_cursor` 是 `pub(super)`（app 模块内）——ui 测试（crate::ui）
  不可达，cleaner 纪律「不为可测性放宽可见性」下的正解 = 走 `app.on_key`
  （pub 入口，Right 展开/Down 移动/Space 勾选，dialog_keys 的 bt_special
  分支按 focus 路由）。app 侧单测（crate::app 内）才可用直接方法调用。
- **g_live 集成目标计数含产品模块 cfg(test) 测试**：tests/hardening_g_live.rs
  经 `#[path]` 挂载 src/app、src/bt、src/engine、src/model 等产品模块——产品
  src 内新增 `#[cfg(test)]` 测试会**同时计入 bins 与 g_live 两个目标**（本轮
  app/bt_dialog.rs +4 → g_live 1030→1034；对账时两目标数字必须按此口径复算，
  「数量对不上」先查挂载结构再怀疑丢测试）。
- **BT 添加对话框树导航 key 序列陷阱：初始焦点 0 = 种子输入框，树列表焦点 2——树导航 key 序列前必须 Tab×2**：open_add_bt_dialog_with 走 `..Dialog::blank()`（focus=0），照抄修改对话框（初始焦点 0 = 树列表）的树导航序列会整段落空——Right/Down 在非树焦点走焦点移动臂（0→1→2），space 落到焦点 2 才进树，但树光标仍 0（收拢的 tor 目录行）→ bt_toggle_node 目录臂把全树取消勾选（on = !(selected && !partial) = false）→ confirm 因 sel_cnt==0 拒绝建任务，表现为后续 tasks[0] index 越界（距真实错误点隔两步）。正解 = key(Tab)×2 先入树列表（焦点 2）再 Right/Down/space；space 后加 sel 计数状态断言锁树态（诊断断言带 tree_rows 快照直接指认落点）；modify 框初始焦点 0 = 树列表无需 Tab。

## cleaner 基线复查清理轮（20261208，six-pack/cleaner）追加
- **TestBackend 渲染断言用「行内百分号 token 列表精确相等」口径**：`contains("100.0%")` 会被子串 `0.0%` 互相污染（"100.0%".contains("0.0%") 为真，反向断言 `!contains("0.0%")` 恒假红）——按行提取 `split_whitespace().filter(ends_with('%'))` 收集为 Vec 再 assert_eq 精确判别；面板行尾有右边框，行尾 token 不是百分比。
- **BT 对话框树序 dirs-first 判别法与 modify 框折叠重置**：既有测试 key 序列（Right,Down,Down 落 b.bin）反证目录行排在文件行前——同 fixture 新场景按此推导导航；modify_dialog_entry 重开对话框树**重置为折叠态**（add 阶段的展开不保留），渲染断言涉及子目录行前必须重新展开（Right 进根 → Down 落首目录 → Right 展开它）。
- **守卫合同死分支证明法（证据化删除的可行形态）**：下游防御分支的不可达性可由上游早退守卫的算术合同证明——`inner.width < 30` 早退守卫下，按钮 all_x = inner.x + width − 18，裁剪条件 all_x ≤ box_x+1 要求 width ≤ 21 < 30，矛盾即死；删除证据 = 合同引用 + 不等式推导（非编译器警告可达此形态），删除后 comp −1 直接收线该函数 CRAP（6.000015 → 5），行为保持由全量 bins+集成+QA 点单复跑背书。
- **crap_calc 锚恒等再证与 ACTIONABLE 时序账**：mouse.rs:178 = 77.09 与 QA 终验轮逐位一致（工具口径跨轮稳定，可直接对账）；ACTIONABLE_COUNT 时序 = 122（旧基线）→ 105（QA 终验 20261207）→ 107（本轮前），总账漂移须逐个归属到引入轮（D109 两轮产品改动净 +2），本轮改动面收敛后 107→107（收敛函数 comp=5 不进 comp≥7 口径）、CRAP>6 全表 314→313。
- **CPD 轮内 delta 精确归因 = stash 双扫**：`git stash push -- <改动文件>` → 前置态扫描 → `stash pop` → 同口径复扫，两数之差即本轮净增量（241→244，+3 全为新测试沿用既有 idiom 的测试克隆）；登记基线（252）可能是更早轮口径，接手先实测前置态再对账，勿拿登记数硬凑「零新增」结论。

## specifier 改判落账轮（20261208，six-pack/specifier）追加
- **PTY 任务列表选中的扫描必须双向，删除序列后光标常落在已删项原位**：删除重排使 selected 钳制在删除点附近，剩余目标大概率在光标**上方**——单向 scroll_until（只 `↓`）永不收敛假 FAIL（verify_v166 D0 win11/sintel 实录）。正解 = 双向扫描（先 `↓` 后 `↑`，v170 goto 同构）；选中行判定 `▌ in r and frag in r` 的 frag 锚定任务行 1 安全（进度条行 2 也含半块 ▌ 但不含任务名），跨删除序列复用同一 pred 不引入误判。
- **过时 PTY 验证脚本的处置 = 断言适配 + 操作序列根因重构，不是删除**：脚本断言过期先查其承载的独立回归价值（verify_v166 的四态网格 PTY 端到端——暂停臂/恢复臂/重启续传臂——是单测不可替代的载体）。本轮两处根因重构：①块大小断言 12 KiB → 1.00 MiB（D105 改判适配，判据语义不变）；②D1 恢复臂按槽位瓜分根因重构操作序列（删竞争者至占用 1/5），而非放宽轮询窗硬扛时序。

## architect 收敛裁决轮（20261208，six-pack/architect）追加
- **属性守恒 oracle 的预处理必须与被测函数逐项同口径**：bt_progress_map 内部对 done 做 sort+dedup，oracle 直接迭代原始 done 使重复 piece 双计 → 守恒断言假红（最小反例 Σ1≠Σ2，唯一差异源就是重复项）；独立 oracle 只对「算术形态」独立（per-piece 交集 vs per-file 交集），预处理步骤（去重/排序/钳制/过滤）必须先审计函数体再逐项复刻——oracle 与实现的差异面越窄，假红越不可能，但保留双形态算术仍能抓 off-by-one 与双重计数。
- **loopback 协议读臂收敛的分段设计（全序截断 ≠ 分段截断）**：SOCKS5 类多段握手上，「写前缀即 drop」只能覆盖认证前读臂——服务端每个写都先于后续读且 loopback 首写入缓冲成功，认证完成后的读臂仍 0 覆盖；认证后读臂的正解 = 客户端保活并把每个应答读干净 → 再写截断的请求尾 → drop，服务端阻塞在 read_exact 上收 EOF 即返。按 atyp × 部分尾长参数化一测覆盖 6 个读臂（atyp/addr/domain/ipv6/port）。
- **写误臂（write_all err → return）在 loopback 上不可确定性强制**：std `TcpStream::set_linger` 属 unstable `tcp_linger`（E0658），plain drop 后首写仍入缓冲成功、次写撞 RST 时序不定——写误臂按误差臂登记口径处理（cov 地板 = 全读臂 + 全决策臂），不为凑 cov=1.0 硬造测试；handle_socks5 实测地板 cov=0.962（106 DA 行剩 4 写误臂）。
- **弹窗滚动条测试先探针后断言**：thumb 长度/轨道区间是 page/total 派生几何（Bar::vertical(Rect(62,3,1,14),40,14,0) 实测 row4=Head、5–8=Thumb(0..3)、9–14=Track、15=Tail、3/16+=None），凭直觉写坐标必错；先 `--nocapture` 打印整列 hit 表再落断言。夹具漏设 `trackers_max_scroll` 时 sb_set 被 sb_max min 钳制静默归 0——Track 页滑后断言 0 的假失败根因是夹具缺字段而非产品缺陷（先查夹具再疑产品）。
- **交互层 match 的通配臂 `_ => {}` 是真覆盖缺口不是幻影行**：非左键事件落入通配臂无任何断言路径，补一枚 `Down(Right)` 即闭（mouse.rs:178 cov 0.977→1.000）；if-let 收尾 `}` 行恒为幻影（crap_calc ph 计数中和，rust.md 判据）不追。CRAP 收敛的可执行终点 = 通配臂闭 + 全决策臂覆盖 → REG(cov=1)，ACTIONABLE 107→105。

## 加字段轮的测试面同步清单（20261209 coder Cookies 轮，与 architecture.md 九处锚点清单配对）
- 产品九处锚点之外，**测试面也有五处必须同步**，漏一处即红或漏覆盖：
  ①旧按钮索引直调测试（dlg_activate_add/dlg_btn_rects 夹具序号整体顺延）；
  ②Tab/BackTab 环绕与 wrap 断言的目标值（nfocus 变化）；
  ③proptest 消费矩阵（is_text/is_bs_field 表 + match 臂）随字段锚点扩展，
  矩阵漏改 = 属性测试红（旧按钮位落入新字段域）或假绿（新字段位未覆盖）；
  ④v115 精确几何基线随 dh 平移（居中 y = (H−dh)/2，dh 13→18 → 全部行号 −2、
  按钮行 = inner.y+n_rows+2+盒高5）；min_h 提高会把「浮层高于终端」类用例
  逼出早退——终端尺寸随 min_h 一起换大（80×12 → 80×24），语义（上翻钳制）
  不变，行号按新 ph 重算（注意 items = 配置代理数 + 直连，勿按代理数算 ph）；
  ⑤arch_check 规则 14 回填白名单（新增渲染回填字段须显式扩列，脚本注释即
  裁决记录，扩列前 FAIL 行即阳性对照）。
- **headless 键路由测试的 MultiLineBuf 几何发布**：wrap 模式 ↑↓ 走可视行
  （wrap_rows(text_w)），无渲染帧时 text_w=0 → 每字符一段、方向键原地不动
  （假失败）。测试在按键前手动发布渲染层契约字段 `buf.wrap = true;
  buf.text_w = <盒内容宽>`（发布语义与 draw_multi_line_input 逐字段一致），
  不拉真渲染帧——g_live 类 include 复用编译无 ui 模块，crate::ui::draw 会
  E0433 炸掉非 bin 测试目标。
- **跨目标编译口径自检**：`cargo check --all-targets` 过 ≠ 全绿——include 型
  测试（hardening_g_live）对源文件的编译上下文与 bin 不同（模块树裁剪），
  测试代码引用 crate::ui 等根路径前先确认该文件是否被 include 复用。

## 盒高 +1 行轮的几何基线平移清单（20261209 滚动条交互修复轮，加字段轮清单的 dh 特例）
- 盒高 +1（dh 18→19/16→17）时居中 y = (H−dh)/2 整体上移 1、Cookies 盒可视行
  3→4、按钮行 = inner.y + n_rows + 2 + 盒高 6（−1 + 1 抵消，120×40 下按钮 y=26
  不变）——v115 行基线（URL 13→12 起全部 −1）、下拉 y（优先下方展开随 type_row
  −1；21 高终端下 (21−19)/2 = (21−18)/2 例外不变）、原生光标位、点击定位行号、
  ui/mod.rs 光标/点击断言全部随之；改完先跑 v115 + 光标两个测试模块即可收敛。
- 命中/滚动断言注意 follow 吸附：focus_field 置 follow=true 后首帧渲染即吸附到
  光标末行（view = total−visible），随后箭头/滚轮步进在吸附位上累计——断言
  「点击下箭头 +1」前先 scroll_to(0) + 重绘归零，否则断言值 = 钳制上限（假失败
  根因是视口吸附非点击失效）。

## 视口回拽回归的断言与复现（20261209 视口回拽修复轮）
- 断言「边缘空操作不回拽视口」用「滚离态」构造：`follow=false; view=2` 后调用
  `down()`（光标已在末行）——断 `follow` 仍 false 且 view 不变；配对断言「真实移动
  才武装」（滚离态下 `up()` 到中间行 follow 必须为 true）。只断 follow 布尔不够，
  必须同时断 view 数值，否则回拽回归（下一帧 scroll_follow 拉回光标）漏网。
- PTY 复现口径（repro_cookies_scroll.py，capture.py 扩 altenter/paste/mdrag）：
  粘贴 8 行 → mwu×3 → 发一个 no-op 方向键 → 末帧首行应仍是滚后内容（修复前 =
  视口弹回底部）；镜像场景光标先 up×7 到顶、mwd×3、no-op ↑（修复前 = 弹回顶部）。
  键序内 mwu/mwd 的 SGR 参数是「列:行」（mwd:51:19 = 51 列 19 行），别写反。
- `set_text` 预填光标落缓冲首后：模拟「用户已输入」的测试（cmd 补全、trackers
  尾部退格）需在 set_text 后显式 `line_mut().cursor_end()` 或走 `focus_field`
  （to_last 到缓冲末），直接退格会因光标在 (0,0) 而空操作——旧行为（set_text
  留光标在缓冲末）已被语义修订取代，别沿用旧构造。

## allow 抑制器全量取证与跨编译单元 dead_code 假阳性（cleaner 20261209 轮）
- **现象**：43 处 #[allow(dead_code)] 抑制器来历不一；仅凭「移除 allow 后
  cargo check --all-targets 的警告清单」处置会把 3 项活体误删——thread_count/
  active_conn_count/BtSpec.source 在其他文件的 cfg(test) 区被加固杀伤断言引用
  （注释明标 mutant 描述），警告只来自非测试编译单元，--all-targets 也无法区分
  「仅测试使用」与「全死」。
- **处置**：两段取证法——①移除全部 allow 编译取警告清单；②逐项以**编译错误现场**
  为终审（真删/转换后重编译，E0609/E0599 即暴露跨文件测试引用）。终态三分类：
  全仓零引用 → 删；仅 cfg(test) 引用 → `#[allow(dead_code)]` 换 `#[cfg(test)]`
  （方法在非测试构建整体不存在，警告根除且加固观察面保留）；D95/D96 契约面
  （MDM 完全移植变体集）与多 bin include!/unsafe 面 → allow 承重保留。
- **根因**：rustc dead_code 分析按编译单元判定，cfg(test) 引用对非测试单元
  不可见；derived Debug/Clone 不豁免字段告警（nightly 1.102 实测）。分类器只扫
  定义文件必漏跨文件引用，编译错误才是全仓引用面的权威证据。

## reqwest 0.12 错误分类实测口径与 loopback fixture 两坑（fault.rs describe_http 轮）
- **分类口径（错误构造不可伪造 → loopback 实测锚定）**：hyper 头解析错误
  （Parse(Version)）归 **Request** 类（is_decode=false）→ describe_http 落 else 臂；
  body 读错误（IncompleteBody）外层包 **Decode**（is_body=false、is_decode=true）；
  is_connect/is_redirect/is_timeout 环回可构造。describe 各臂输出实测：
  connect = `cannot connect to the server (Connection refused)`（cause 括注 +
  os error 码剥离）；redirect = `too many redirects (too many redirects)`（cause
  与主文同词仍括注）；timeout = `... (operation timed out)`；decode =
  `the connection was lost while receiving data (...)`。reqwest::Error 无公开
  构造器，头解析类与 body 类只能经真实环回场景区分——断言必须锚定实测输出
  而非文档直觉。
- **坑 1（bind→drop→rebind 竞速）**：fixture 先 bind 取 addr 后 drop、spawn 任务内
  重新 bind——客户端连接落在 drop→rebind 间隙即 ConnectionRefused 假红（表象 =
  「connect refused」出现在本应 decode/timeout 的场景）。正解：测试内 bind 后把
  **已绑定 listener 移交 spawn 任务**（bind-first）。
- **坑 2（fmt 重排锚点）**：cargo fmt 会拆长 format! 字符串与 else 块为多行——
  以「fmt 前文本」为锚点的补丁脚本静默失配（assert 失败即中止，写盘不发生）。
  补丁锚点必须取 fmt 后实文，或补丁后统一 fmt 再回归。

## PMD CPD 克隆集 A/B 恒等判法的行号平移噪声（cleaner DRY 轮）
- **现象**：工作区 vs git archive HEAD 双扫描 diff 出 57 增 53 删，绝大多数
  形如 `-mod.rs:1794<->1812` 对 `+mod.rs:1790<->1808`——同一克隆因本轮删行
  整体平移，逐位置 diff 全是噪声；真正新增只有 fault.rs 测试内 4 个 spawn-server
  块的骨架重复。
- **处置**：A/B 判据改按 **(行数, tokens, 双文件, 双行号) 四元组集合差**归因后，
  行号平移对仍两两配对出现；净新增仅真实新克隆。产品克隆 43=43 即「零新增」
  证据；测试内新克隆按 fixture 提取纪律收敛（serve_loopback helper 吸收四块）
  后复扫 new=0，工作区克隆集与 HEAD 逐位恒等（277/43/234）。
- **根因**：CPD 报告无克隆 ID，位置即身份；删行必然平移后续行号。判读时
  必须先按形状配对再谈增减，禁止单边计数下结论。

## 变异加固轮 + 软 Gherkin 四件套重建（20261209，six-pack/hardender）追加
- **⑯ 最小重建口径全落地**：四件套（runtime/generator/adapter/drive）+ 12 探针全绿后批量 verdict。closed-singleton 域表 = generator 从 base IR 机械物化（键 `<stem>|sidx|rowidx|col`），runtime 判变异只需 schema + 变异 IR；守恒式 1185 = 1168 执行全杀 + 17 FILTERED，Survived=0/Errors=0。
- **APS_FEATURE_PATH 注入机制定位**：bb mutator 不自设任何 env——stem 必须由 drive 在**逐 feature 调用 mutator 时**注入 APS_FEATURE_PATH，经 ProcessBuilder 继承传至 adapter→runtime（mutator 把突变 IR 恒写为 feature.json，stem 不可从 job 推导）。手动探跑忘设该 env = 全部 infra（fail-loud 正确行为）。
- **mutator JSON 报告嵌套**：--json 的 summary 键在 `summary` 对象下（Total/Killed/Survived/Errors），FilterEquivalents/Skipped* 同层；直接按顶层键解析得全 null。
- **bb -e 子进程必须 stdin=DEVNULL**：探针经 subprocess.run 不喂 stdin 时 bb 挂死（等输入）；加 stdin=DEVNULL 秒回。
- **探针教训：rows_of 类展开助手返回脱离容器的新字典**——在副本上「改格子」必须容器内定位（block 形态改 rows[1+i]、flat 形态改 ex[rowidx]），否则变异不落盘 → 阳性探针假存活（P3 首跑实录）；IR examples 双形态 rows-form 判据（isinstance(ex[0].get('rows'), list)）在本轮 IR 上复证有效。
- **cargo-mutants 滚动 -E 的行级陷阱**：-E 按 `file:行号:` 排除时，**同行未判位点一并被跳过**（行粒度无法分选同行多突变体）——滚动 -E 磨完后必须跑无 -E 收敛轮全量重列幸存者；另外 missed/timeout 每轮全量重跑，missed 集超过单调用处理量时轮询续跑整窗空转（§8 条款再次应验），处置 = 分文件/分片跑 + 行域 -E 切窗（每片预算内**完整收场**，中断轮的 caught 不落盘、excludes 计数不增长）。
- **cargo-mutants 共享 CARGO_TARGET_DIR 注入**：mutants 的 temp 构建目录每调用重建（无复用），但 env 注入 `CARGO_TARGET_DIR=<持久目录>` 后依赖物跨调用复用（冷构建 ~2.5min 一次 + 每调用仅重建被测 crate），吞吐 ~2×；代价 = bash timeout SIGTERM 杀 Build/Test 阶段会污染共享 target 指纹（表象：下次调用构建 33s→更长），中断恢复必须 rm -rf 共享 target 冷重建。
- **宽面复验闭环实录**：multiline 窄面 45 假 MISSED 被 `multiline ui::` 组合面全数转杀；mouse 45 假 MISSED 被 `mouse ui:: g_appcore:: v115::` 全数转杀；dialogs 窄面无假 MISSED（`app::dialogs:: dialog` 面一次全杀）——窄面→宽面两段跑的并集为权威账。
- **demo 侧变异账目口径（首轮全判定）**：ezr-tui-demo 5 文件 1438 点 = 467 杀/unviable + 16 超时杀 + 955 存活（107 测回归套件的杀手力 ~32%）；存活集中在伪数据管线（alloc_task_id/make_chunk_conns/bt_tree_*）与渲染/交互路径（draw_*/mouse 路由/dialog confirm 卫语）——伪数据值域对任意实现自洽（镜像族）+ 几何/交互覆盖深度缺口（诚实登记，不冒充等价）；回补触发 = demo 契约升级为交付物或 QA 几何套件扩面。
- **unviable 家族扩充**：泛型无界型（rect_hit -> Option<T> with Some(Default)——T 无 Default 界，E0277）；WS 构造器不存在型（WebSocketStream::new/from_iter 全族，E0433/E0599）；rustls 验证类型无 Default（ServerCertVerified/HandshakeSignatureValid/SignatureScheme）。

## D111 按钮顺延双 bug 互消假绿与 enter 路由同步（QA 终验轮 20261210）
- **现象**：Cookies 加字段轮（D111 按钮顺延：Add 7/8/9→8/9/10、Modify 5/6→6/7）后 QA 套件
  全绿，但键盘 Enter 在「立即下载」上落暂停任务、「取消」上确认任务（add）、「确定」上静默
  关闭（modify）——MT-09 的校验下拉展开断言才首次翻红。
- **根因**：`add_dialog_enter`/`modify_dialog_enter` 的按钮焦点臂漏随 D111 移位（仍指旧索引
  6/9 等），而鼠标路径 `dlg_activate_*` 已随移——双缺陷互消：套件旧 tab 算术落在新 Cookies/
  确定位上，经 else 臂或旧臂「碰巧」得到预期结果（如 tabs=5 落 Cookies5→Enter→确认，
  D113 契约「Cookies 盒 Enter 确认」恰与旧确认钮同效）。enter 路由的单测只锁
  「focus 0 → 确认」，不锁按钮钮位 → 顺延漏改不可见。
- **处置**：①路由随 D111 移位（add: 9=仅添加/10=取消、8 落 else 确认；modify: 7=取消、
  6 落 else 确认）；②契约单测锁死钮位（add_dialog_button_enter_routes 三钮全臂 +
  modify_dialog_enter_routes 扩展确定/取消双臂带值生效断言）；③套件多 tab 算术与
  渲染钮位逐位同步（MT-09 tab×7 环绕 / tab×4 确定钮、QA-01-18 tab×8 仅添加 / tab×11
  环绕、MT-01 取消臂 tab×7）。**加字段轮测试面同步清单再加一条：enter 路由钮位臂 +
  契约单测锁钮位**（旧清单只有渲染钮位/按钮索引）。
- **判别手法**：ui 测试锁定的按钮渲染序（btns vec!）与 enter 路由分支索引逐位对读；
  「套件断言全绿 + 手工键位语义反转」的组合即路由漂移信号。

## RawPeer fixture 帧格式三 bug 与「choke 不获 unchoke」误诊（QA 终验轮 20261210）
- **现象**：反吸血套件 7/8 例永久 S，登记理由「fixture 无互惠能力不获 unchoke，上传计数
  恒 0」；实测 RawPeer 任何模式连入即被 ezr 以「协议违规」首封（EOF + blacklist
  reason=protocol）。
- **根因**：三处帧格式 bug——①握手 peer_id 21 字节（BEP3 应 20）→ 字节流整体错位；
  ②bitfield 用 `pack(">B",4)` 单字节伪长度前缀 → ezr 读出超长帧 → 帧长违规；
  ③坏块应答 `pack(">IBI", …)` 少一参数（应 `">IBII"`）→ 首个 request 即 Python 崩溃。
  历轮把「连入即断」误诊为 choke 策略行为——判据缺失：**fixture 日志 eof 与
  blacklist.yaml reason=protocol 互证即帧错位铁证**（choke 不产生封禁）。
- **处置**：三处帧格式修复 + leech 模式改**合规请求方**（只请求对端 bitfield/have 宣告
  过的 piece——unchoked 端请求我方未有的 piece 累计 3 会命中 invalid request 封禁，
  这是 ezr 的既定反探测语义）+ bad_piece 模式补发 UNCHOKE（`issue_requests` 的
  `!st.peer_choking` 门控要求对端先 unchoke 我方，否则 ezr 永不请求它）。
- **教训**：S 登记的「不可驱动」结论必须排除 fixture 自身协议缺陷：先做「连入即封 +
  名单落盘」布尔互证，再谈调度策略限制。

## 黑名单按 IP 去重：manual+auto 共存场景须分 IP（QA 终验轮 20261210）
- ezr 黑名单按 IP 去重（同 IP 重复 ban 不重复记条目）——manual B 与自动封禁同 IP 时
  「两条目共存」不可观察（manual 条目被 leech 条目去重吞掉，或反之）。
- 处置：seeder 经 LtPeer `host=` 参数绑 127.0.0.2（loopback 别名，libtorrent
  listen_interfaces 参数化已泛化），手动条目落 127.0.0.2、leech 条目落 127.0.0.1。
- 同族事实：手动 B 与自动封禁的先后顺序无关共存成立（两者命中条件独立）；同 IP 下
  自动条目也不落盘（去重），**断言黑名单条目数时必须以分 IP 为前提**。

## 瞬态状态锚定的大文件版与做种页签不可见（QA 终验轮 20261210）
- **回环全速大文件（100MB 无门控）下载亚帧完成**：「下载中」为亚帧瞬态，首轮 0.1s 轮询
  即已「校验中」——QA-DE-16 瞬态纪律的大文件版。处置：改锚「任务已推进」三态之一
  （下载中/校验中/已完成页签计数），终态细节由完成落盘探测收口。
- **做种态任务行不可见**：任务完成后移入已完成页签，当前页签无行——`wait_for("做种中")`
  必超时。处置：锚页签计数「已完成 (N)」（UI 计数器为跨页签常驻文本）。

## Cookies/D118/热切 runner 面（20261210 coder 遗留清理轮）
- **几何读数必须走 buffer 单元格**：pyte display 串对 CJK 宽字符串列位漂移（添加框标题行 display 宽 69 vs buffer 74 实录——5 个全角字符各吞 1 列）；`_cells(app, y) = buffer[y][x].data` 逐格读，╭/╮/╯ 角标与盒内内容全部按 buffer 列空间断言（notes 既定「右栏 buffer 列空间读取」纪律的全屏推广）。
- **D118 小盒滚动条 E2E 几何**：垂直滚动条画在盒右框列（Bar::paint fixed = panel.x+width−1 = ╮ 列，非 ╮−1——↑/│/║/↓ 直接覆绘边框列）；键入第 5 行后 follow 使视口=view 1（首行 l2，断言前先读实际视口）；track_len=2 时 thumb 在 view=0 居轨道首行（track_origin=head+1），可观察交互三态 = 箭头点击 / thumb 下方轨行点击（上方行点击=view 0 无变化不可断言）/ thumb 按住下移 1 行拖拽。
- **ALT+ENTER 注入**：单次写入 `b"\x1b\r"`（同帧到达示 Alt 修饰）；拆两次写会被 crossterm 解析为 Esc+Enter（Esc 关框）。64 行上限断言 = 一次 bracketed paste 64 行 + ALT+ENTER 一次（逐行键入 63 次换行不可取）。
- **D114 落库归一是钦定规格**：注册表 cookies = 各行 trim、去空行、"; " 连接单串（features/01 场景 23 Gherkin 钦定）——产品存原文属偏离（旧单测 add_confirm_stores_raw_cookies 锁的是错语义），修复面 = 确认点 normalize_cookies（add/modify 两路 + ezr-demo 同构镜像）+ 旧测试翻转 + 引擎 identity_get 归一保持（幂等）。多行输入框 text() 原文往返是输入层语义，与落库归一分层不冲突。
- **已完成任务 m 禁入**（toast「已完成任务不可修改」，既有裁决）→ D115 重启回读面用暂停任务承载：同任务 Space 暂停 → Q 重启 → m 回显（规格意图=任务保持可修改态；Gherkin 占位 URL fixture.local 不可解析即此意图）。
- **自写 add 流程用例必须填保存目录**：open_add_dialog_via_cmd 后 tab×7 直奔 Cookies 会把保存到留在预填（任务落 <home>/Downloads）——「60s 文件未达」假失败实为目录错位；先 tab→clear_dir_prefill→type_text(save)→tab×6 再到 Cookies7。
- **cookies+节流单流「假停滞」甄别**：detail_bytes 冻结 + fixture 恰 1 行请求 + 注册表 state=Completed/downloaded=total = 目录错位非引擎停滞——先核落盘路径与注册表终态再疑引擎。不可续传任务行百分比恒 ?%（size_known 判定），进度门控用 detail_bytes。
- **AL 套件环境归因三连**：AL-01/02（BT 恶意 peer 观察窗）本环境复现 F → `git worktree add .work/tmp/ab-head HEAD` + 独立 target 构建（~2min）→ HEAD 同形 F = 环境受限非回归（libtorrent 2.1.3 同版；BT swarm 时序在本沙箱不可达判据窗），不放宽断言只登记。

## D108 重发拒绝面与纯函数补测（20261211 cleaner 轮）
- **重发拒绝面四臂单测**：`single_stream_reissue_rejections_fail_task` 以 `tests::support::stub_serve` 起罐头代理（canned 响应），四 case 循环各建独立源站与下载目录——web page（Content-Type: text/html）/ 429|503（Retry-After）/ 其余状态（418）/ 文件变更（ETag 变更）均断言 Evt::Failed 升级任务级失败；复用 `switch_endpoint_cmd` 触发 D108 热切。
- **Cancel 命令臂单测**：`single_stream_cancel_command_is_cancelled` 在单流下载进度 >0 后发 TaskCmd::Cancel，断言 Evt::Cancelled；覆盖 run_single 的 Cancel 臂与 single_flow 的 Cancelled 臂（stop_cancel=Some(true)）。
- **纯函数补测**：`retry_after_of_parses_http_date` 用 `httpdate::fmt_http_date` 构造未来时刻（手写 "Mon, 09 Feb 2098..." 会因星期失配 parse 失败），补 HTTP-date 解析臂；CRAP 7.35→5.00（comp 5，cov 1）。
- **测试夹具单源**：`single_source(tag, total)` 返回 (dir, url, HitLog) 供同值热调/Cancel/拒绝面测试共用；`HitLog` 类型别名消 clippy type_complexity；`stub_serve` 复用替代自写 canned 服务器——CPD 261=261 与 HEAD 基线恒等（零新增克隆）。
- **度量终态**：CRAP ACTIONABLE 104（本轮重测基线 106；-2 = run_single 8.07 + single_reissue 9.38 收敛；登记 103 的差 +1 属沙箱测量熵 ±1 注记，非新增可修点）；行覆盖 47411/49513=95.8%；变异点 flow.rs 82 / download.rs 152 / dialogs.rs 111（>100 两文件按沿袭判例登记，cleaner 不强拆）。

## hardender 加固轮（20261211，六文件消费面）追加
- **cargo-mutants 27.1.0 的 revert 恢复原始 mtime（§7 陷阱的工具内变体）**：apply→test→revert 自洽循环中 revert 以原始 mtime 还源文件，此后任何 cargo 构建（含下一调用基线与人工 cargo 命令）被指纹判"仍新鲜"而跳过，复用上一突变体二进制——表象：未变异树跑出变异行为（min_len 测试在纯净树失败）。突变体判定本身不受污染（每突变体强制重建），但**跨调用/人工命令前必须 touch 被测文件**；基线行 "0s build" 即陈旧二进制告警。
- **滚动 -E 同行泄漏实录（§8 条款应验）**：mouse.rs 以 missed 行集构造 -E 排除滚动磨面后，plan 收缩到 4——同行**未判位点**被一并排除且 --iterate 持久化排除并集；308 行排查法 = 全清单 − previously_caught − missed 快照 = 未判集，再以 -F 定向补判。修法沿既定条款：滚动 -E 磨完必须跑无 -E 收敛轮。
- **突变体二进制陈旧判据与账目修复序**：文件级账目 = 各阶段 -o 目录账目并集（caught 持久于 previously_caught.txt，missed/timeout 每轮重写）；被 timeout 杀死的调用其 caught 不入账——以「全清单 − previously_caught」重算 pending 再 -F 定向收编，勿信单轮文件。
- **六文件消费面账目**：scrollbar 223 = 208C + 4U + 11 等价（9 条 sb_hard 测试杀 15）；textfield 226 = 219C + 3T + 4 等价（4 条 tf_hard 杀 17=宽面转 12+直杀 5）；multiline 216 = 216C 全杀（4 条 ml_hard，越界 row 经 pub 字段直构杀钳制族）；dialogs 111 = 105C + 5 等价 + 1 QA 域承载（6 条 dlg_hard 杀 16）；mouse.rs 100 真幸存登记（见 handoff）；download.rs 53C + 99 待判登记。
- **宽面转杀率与滤选面设计**：inline 窄面假 MISSED 由模块族宽面转杀（multiline 36/45、dialogs 23/39、textfield 17/26）；mouse/dialogs 的 UI 路由幸存对 `ui:: g_appcore:: v115:: mutation:: v172:: g_v147:: g_slots:: dialog` 全免疫——路由臂级缺口需 App+draw+click 级新测，非滤选面问题。**面的耗时画像**：inline 面 0.3-2s；ui:: 族 25-50s；supervisor::tests 95s（mock server tokio 测试占大头）——大文件先 inline 磨面、幸存者再升宽面。
- **等价高频模式库新增三型**：①防御性钳制恒等（min(row, len-1) 在 row≤len-1 不变量下 +/÷ 不可分——可经 pub 字段直构越界态杀灭，ml_hard 判例；失效条件 = 越界路径出现）；②窗口收敛单调性（need=切边数随 b 单调不降 → seen-break 与 steps>8 死分支，250:37/250:20/243:19 判例；失效条件 = 宽度函数非单调）；③parse 失败收敛（num 空或多点均经 parse::f64 失败归 None，||→&& 不可分，57:23 判例）。
- **f64 字面量算术恒等族**：2+2≡2*2、a+b*c≡a*(b*c)（常量 1 下）等阈值恒等突变体（scrollbar 227 行 6 个 + 224:31）——数字敏感断言杀不死，等价论证 + 失效条件（常量改动）。
- **插桩直采管线 SF 域过滤两段式**：llvm-cov export 全量 lcov 含 registry 依赖（3479 SF）——先限 `project/ezr/src/` 域再排 tests 口径（kept 105），否则 ACTIONABLE 虚高（2035 vs 103）。CRAP 103 精确命中登记口径；行覆盖 95.8% 恒等（+273 DA 行 = 新加固测试自身行）。
- **软 Gherkin 复用层路径敏感性（20261207 哨兵判例的根因补全）**：stamp/manifest 的 feature_path 为**生成时沙箱绝对路径**——跨沙箱必失配 → 哨兵探针呈全量执行形态；差分复用验证须同路径重建 work-dir 或改按 content-hash 锚定。本轮探针后 `git checkout -- project/features/` 恢复字节原样（stamp 被探针覆写为空 scenarios）。

## hardender 遗留清理轮（20261212，mouse 战役 + 度量 + 陷阱）追加
- **对话框鼠标路由加固测试形态（mouse_hard 38 测）**：不走渲染，直接手工登记热区（dlg_*_rects/dlg_*_area/popup_close_rect 置手工 Rect）+ `mev(kind,col,row)` 直驱 `on_mouse`，断言状态字段（ck_open/proxy_sel/bt_counts/bt_cursor/bt_follow/cookies.row/x_press/footer_press/sb_pressed/drag/pos/focus）——覆盖 btbtn 全选/全不选、btfile 目录展开/复选框/文件行、ck 下拉（含 CK_NONE 清值）、proxy 下拉、seq 翻转、对话框四向滚轮、对话框滚动条、拖拽/关闭 latch、footer press-release、页签点击、conns/list 滚轮分流、val/cmd/err 三窗 scroll/x/drag/确认、入口分派。热区几何必须与处理器判定同构（field rect 需覆盖 cookies/trackers 区行、滚动条 head/tail 在 arrow_span y+1..y+h-2）。
- **产品缺陷：app/scrollbar.rs BtTrackersH 双臂同向**：ScrollLeft/ScrollRight 两臂都调 `scroll_x_by(+n)`（=scroll_by_x(+n)），横向左滚实际右移——`delete -` 突变体在缺陷代码下 ±1 同效等价幸存（433:56 实录）。修复 = 单臂 `scroll_by_x(delta)`（带 0..max 钳制）。判据 = mouse_hard ScrollLeft 回退断言；加固测试先行红、修复后绿即为杀灭证据。修产品码后全量双树回归（bin 1560→1598、g_live 1124→1162，+38 = mouse_hard 恰合）。
- **cargo-mutants 27.1 的 -F/--re 同旗标**：`-F` 就是 `--re` 的短形（regex 语义），`"-F --re <pat>"` 会把 `--re` 当参数值报错——正则直接跟在 -F 后。
- **--baseline skip 的自动测试超时陷阱**：跳过基线时无法实测基线耗时，默认按 300s（本轮被慢基线抬到 393s）——慢突变体（测试内等待/超时类）每个吃满预算，单调用 10 分钟只够 1-2 个。处置 = 显式 `-t <秒>` 封顶每个 cargo 命令，或带基线跑（自动超时 ≈ 基线测试 ×3）。`-t` 过小会误杀 114-146s 的首次全量构建（tmp 新路径指纹失效 → 每调用必全量重编 ezr），下限 ≥150。
- **分块变异的账目口径**：previously_caught.txt 跨轮累积（权威 caught 账）；caught/missed/timeout.txt **每轮重写**——中途查 missed 必须立刻抄录，否则被下一轮覆盖；收尾跑一次「全 keep 正则 -F + 无 -E」复收 missed 权威账。--iterate 只跳 caught/unviable。
- **CRAP 直采管线全链（20261212 复现，ACTIONABLE 103 恒等）**：①`rustup component add llvm-tools-preview` ②`RUSTFLAGS="-C instrument-coverage" cargo test --bin ezr --no-run --target-dir <独立目录>` ③直跑测试二进制 `--skip property_tests`（LLVM_PROFILE_FILE 落 profraw）④`llvm-profdata merge -sparse` ⑤`llvm-cov export --format=lcov --instr-profile=… <bin> --ignore-filename-regex '.cargo/registry'` ⑥SF 域过滤 = 保留 `/ezr/src/` 且排除 `/src/tests/` 与 `property_tests.rs`（不过滤则 118-121 虚高、registry 不过滤则 2000+ 虚高）⑦`crap_calc.py <lcov> project/ezr`。修产品码/加测试后管线数字与登记口径恒等性核对（103=103、CPD 261=261）。

## 软 Gherkin 四件套重建（20261212，hardender）实录补充
- **最小重建四文件（.work/tmp/aps/，会话级资产）**：schema.py（从 base IR 机械物化 closed-singleton 域表，键 `<stem>|<sidx>|<rowidx>|<col>`，值单元素域）→ runtime.py（逐格查域表：缺条目=infra、域外=killed、全格域内=survived；exit 0/1/2）→ generator.py（`<ir> <dir>` 两参，写 metadata/<slug>.json——slug=全路径小写字母数字保留其余转连字符去首尾连字符，与 mutator feature-metadata-slug 逐字对齐——feature_path 必须与 --feature 一致）→ adapter.py（NDJSON 持久 worker：job{id,feature_json,generated_dir,work_dir} → resp{id,outcome,output,error,duration}；base=feature_json 上溯三级 /base/feature.json；差分定位单格，多格=infra）→ drive.py（逐 feature：bb gherkin-parser → schema → generator → runtime 基线自检（exit 0）→ bb gherkin-mutator --level soft --equivalence-filter --json --runner-worker）。
- **全量收口账（22 feature，20261212 实测）**：Total 1170 / Killed 1170 / Survived 0 / Errors 0 / FilteredEquivalents 17（retry-backoff 6、modify-task 4、ui-conns 3、slots-queue 2、named-proxy 1、cmd-window 1）——逐 feature 01-add-task 145/01-config-template 152/01-download-engine 20/01-integrity-check 74/01-persistence-config 72/01-resume-sidecar 40/01-retry-backoff 34/01-slots-queue 14/01-throttle-proxy 101/01-tui-display 74/02-named-proxy 46/03-modify-task 54/04-ui-conns 33/05-ui-pieces 36/06-cmd-window 36/07-add-bt 69/08-modify-bt 18/09-bt-engine 48/10-bt-anti-leech 10/11-trackers-window 17/12-reload-config 15/13-http-turbo 62；跑后 `git checkout -- project/features/` 恢复字节原样（stamp/manifest 回写是工具自管理行为）。
- **runtime 只需 schema + 变异 IR（免 base IR）**：closed-singleton 全格物化后「域外先拒」覆盖一切单格突变——基线自检 = 每格有域条目（缺=infra fail-loud）+ 值恒等回读；判定语义等价于「任何与原值不同的格 = killed」，FILTERED 17 由 mutator 侧 equivalence-filter 在执行前消耗，不占 Total。

## hardender 遗留清理轮二（20261212-2，mouse 全量复验 + download 域判定）追加
- **j=2 + 共享 CARGO_TARGET_DIR = 跨 worker 二进制路径碰撞污染**：ezr 测试二进制落 `<target>/debug/build/ezr/<metadata-hash>/out/`，哈希与突变内容无关——两 worker 并发构建互相覆写同一路径，nextest 按路径逐测起进程，跑者可能执行另一 worker 的突变体（表象：同一突变体跨轮 missed↔caught 摆动、语义上必有杀手的位点稳定 missed）。处置 = 作废缺陷期全部判定（§2）、改 **j=2 + 不注入共享 target**（每 worker 独立 scratch target，路径天然互异）；共享 target 提速杠杆仅在 j=1 时安全。二进制路径同哈希复用可作污染诊断探针（grep 各场景 log 的 command 路径）。
- **滤选面子串勘误**：`supervisor::tests` 不命中 `engine::supervisor::download::tests`（download.rs 自带 tests 模块 17 测，含 first_try 梯界杀灭矩阵）——滤选串按全路径子串匹配，`download::tests` 中无 `supervisor::tests` 连续子串。download 域判据面应为 `supervisor::`（79 测，基线仅 +2s）；面收窄会系统性制造假 MISSED（339 梯界对实录）。j=2 无共享 target 配置下基线 146-154s/调用为结构性下限，--baseline skip 可省每调用基线耗时（本链验证充分后）。
- **missed re-run 税与 -E 切出协议**：--iterate 只跳 caught/unviable，missed 每调用全量重跑；批量 missed 累积后（每对 ~150-250s）单调用窗口被 re-run 吃满、零推进。处置 = 已证 missed 位点即入 `-E` 排除正则（省窗），处置阶段经杀手测试收编后再撤 -E；最终收敛跑无 -E 复收权威账。download 域 132 突变体经主战役 73 + 处置 pass1（supervisor:: 面）+ pass2（宽面 supervisor::+mutation::+g_v147::+g_slots::+g_appcore::）59 全捕。
- **等价突变体的 flaky-catch 假阳性**：535:25（btfile list_focus 的 ModifyBt 显式臂值恒等于兜底 `_ => 0`，删除臂语义恒同）在负载批次被误判 caught，j=1 solo 定向复跑 missed 实证等价——等价候选位点的账面 caught 须 solo 复核定性的依据；等价论证登记入 handoff 四要素④。
- **磁盘耗尽的 unviable 误报**：461:55 在盘 83% 满时报 unviable（scratch 全量依赖构建盘满编译失败），手工 `cargo check` 同突变编译通过——unviable 判定必须查编译日志归因（error 是真编译错还是资源性失败）；9.9G 盘跑变异前先清真实树 target/旧账目、卸闲置工具链（stable 卸载回收 ~1G）。
- **Dialog::focus_field 的 to_last 副作用**：字段命中即无条件 `to_last()` + `follow=true`（cookies/trackers 字段）——区外/边界外点击也跳末行；守卫类加固测试的断言基准 = to_last 值而非 0，区外判据应断言 `row == last_index`（mutant 经 u16 下溢 panic 或 click_at_nowrap 提前 return 与 to_last 分离）。click_at（cookies）对超界 rel_row 钳制到末 wrap 段，click_at_nowrap 提前 return——二者超界行为不同，杀手设计须区分。
- **矩形命中边界杀手的三类形态**：①命中谓词 `<`→`<=`：恰在界+1 处点击（63 而非 64——点击位= mutant 接受的第一位置）；②双臂同终态的分支（关闭钮 close 臂与点外收起臂终态同）：以「第三状态」区分（proxy_open 只在 close 臂被清）——边界测试须构造能分离两臂的状态组合；③几何巧合等价（x=2 时 2×2≡2+2）：换测试几何（x=3）破巧合。
- **度量恒等账**：CRAP 直采管线（qa/runners/crap_calc.py 在库）ACTIONABLE_COUNT=103 恒等（新测试全覆盖 cov=1 不进 ACTIONABLE，行覆盖 95.8%→96.1% 为新测试自身行，先例同型）；PMD CPD 7.30.0 261 组恒等——新测试 2 组样板克隆（setup 与既有测试同构 ≥75 token）经提取 `btbtn_dialog_app`/`btfile_row_app` helpers 双侧归零后复扫恒等；阳性对照样本须 ≥70 token（10 行小样本 0 命中不算通过）。
- **复发 flake 登记**：`tests::mutation::mut_norange_first_range_200_answer_emits_toast_then_fallback_completes` 基线假红 4 次/~30 批（≈13%），单跑双跑恒绿三证据齐——mock-server 时序敏感，负载下偶发；假红方向 = 阻断批次（无害），重试协议照旧。cargo-mutants 基线失败整批不测（"cargo test failed in an unmutated tree"），无账目污染。

## QA 终验遗留清理轮（20261213，six-pack/QA）：QA-BE-23 套件竞态诊断与修复
- **症状与归因链**：QA-BE-23 间歇 F（本会话 4 次/~26 跑 ≈15%），失败形态唯一——任务持续做种（tracker periodic 每 5s 不断、left=0）、无 stopped 公告、断言 90s 超窗；app 进程全程存活（pump 存活录像 194 次零死亡）、画面无 panic 痕迹。三向对齐（Gherkin 规格 vs 单测 seed_exit_rule_and_combination_and_x1_semantics vs 实现 tick.rs x1>=b）三方一致 → 缺陷在套件夹具，不在产品。
- **根因**：LT 种子端 libtorrent `close_redundant_connections` 默认 true——ezr 下载完成转做种后 seed↔seed 连接属冗余连接被 LT 端关闭，x1（实际连接种子数）跌至 0，`seeders_count_gt` 按操作者钦定 x1 语义永不满足 → 无限做种。触发与否 = LT 断连与做种退出规则评估 tick 的竞速（胜率 ~85%），非产品回归。
- **修复（套件侧最小修复）**：LtPeer 增 `extra_settings` 参数（不传时行为不变，其余套件零影响）；BE-23 的 s1/s2 传 `close_redundant_connections=False` 保持 x1=2 稳定；断言消息同步修正为 x1 口径（原文「tracker complete(=3) > seeders_count_gt(2)」系语义误述——规则从不读 tracker complete，那是展示层 x2 字段）。验证：BE-23 单例 10/10 绿 + bt_engine 全套 17P/0F/7S。
- **e2e 间歇失败诊断三件套（会话级驱动，.work/tmp）**：①monkeypatch `sys.modules["harness"].shutil.rmtree` 禁清理保现场（tracker jsonl/registry 全留）；②monkeypatch 套件模块 `_tracker_log` 做 tee 录像——注意其返回为**全量累积快照**，逐 poll 追加会产生 N 倍重复，去重须按事件首次出现口径，勿按 (event,left,秒) 键误判；③patch `EzrApp.pump` 录 (t, alive, exit_code) 存活时间线，直接回答「app 是否死亡」。产品侧疑点再加环境变量门控临时插桩（如 EZR_STOPTRACE 写文件不经 PTY，避免污染 pyte 画面），修完即除。
- **判别教训**：①快照画面「已完成 (1)」页签容纳做种中任务——做种任务显示在已完成页签，快照状态栏不能当作任务已退出做种的证据；②断言消息里写的语义（如 tracker complete）与规则实现语义（x1）可能不一致，诊断时以规格条款为准绳逐句核对；③周期性 announce 持续 = 引擎任务存活且未收停止命令，静默 = 公告循环死——两种形态指向完全不同的根因方向。

## QA demo 清理裁决轮（20261213-2，six-pack/QA）：demo 注释清零与守卫翻转
- **「仅注释删除」的三件套证明法**（比逐行 diff 目检强）：①词法级剥离器跨行状态机（字符串/原始串 r#*"/字节串/C 串/Python 三引号/多行字符串内容零触碰、shebang 保留、docstring 是字符串不删）+ 内置词法自测用例先行全绿；②**幂等复核**——对剥离产物二次扫描必须 0 变更（残留注释的权威判据：词法器视角零命中，rg 粗扫会把字符串内 URL 误报为残留）；③**token 级等价审计**——HEAD 源码经同一剥离器处理后与工作树做「全空白剔除后全串对照」，任何非空白字符差（代码被删/标识符改动/次序变化）都会破坏相等；本轮 40 文件唯差异 = 守卫翻转 hunks（预期内）。
- **剥离器自测抓出的 for-continue 陷阱（可复用）**：前缀匹配 `for p in prefixes` 内的 `continue` 只续 for 不续 while——字符串单元消费后 while 体尾部的 `buf.append(c); i+=1` 照跑，前缀字符重复入 buf 且 i 越界（表象：`r#"x"#;` 剥出 `r#"x"#r`）。跨层循环的「消费即跳过」必须 hit+break+**while 级 continue** 模式（与 strip_python 的 hit 探测同构）。
- **全行注释删除遗留双空行**：注释行夹在两空行之间时剥后成双空行，rustfmt 必红——HEAD fmt 本绿 ⇒ 剥后跑一次 `cargo fmt`，其 diff ⊆ 本轮触碰区域（空白归一），再 `--check` 复绿。
- **显示层吞字陷阱（rg/sed/管道均中招）**：`app.tasks[hi].id` 在工具输出中显示为 `app.tasksi].id`（`[h` 被渲染层当 ANSI CSI 类序列吞掉）——**显示 ≠ 内容**，据显示"修文件"必引入真损坏；权威判据 = python repr/逐字符 codepoint/`cat -A`。判定文件损坏前先字节级复核（本轮实证：cargo check 全绿与"语法错误"矛盾即其信号）。
- **显示层吞字陷阱实例二（`[http]` → `ttp]` 假象，20261214 phase-03 轮实证）**：工具输出把 `[h` 两字节吞掉，`[http]` 全部显示为 `ttp]`、`[common]/[http]/[bt]` 显示为 `[common]/ttp]/[bt]`——与 v1.64 轮「磁盘字节完好、终端显示伪象」记载完全一致；本轮 specifier 初判为磁盘损坏，用字节级子串替换「修复」反把合法 `[http]` 双重化为 `[[h[http]]` 形态（`[http]` 尾四字节恰为 `ttp]`，子串替换命中合法尾部），随后 git checkout 整文件恢复干净基线。两条硬纪律：①判定损坏必先字节级分类（python repr + 前导字节判别——`ttp]` 前导为 `h` 即合法 `[http]` 尾部、非 `h` 才是真损坏）；②子串替换禁止用于含 `[http]` 等尾包含关系的文本，必须整行锚定或用 Edit 工具（本轮 Edit 工具全程可靠，python 裸 replace 不可靠）。
- **D114 demo 镜像欠账收口（20261210 钦定的同步面补完）**：demo 代码已归一（normalize_cookies 在确认点调用）但守卫仍旧口径——`add_confirm_stores_raw_cookies` 断言原文落库必假红（HEAD 实测 106P/1F）。与 20261110「demo 守卫重定基线需操作者裁决」条款的边界：该条款管行为口径未定的守卫重定基线（PTY verify 家族），本例口径已由 D114 钦定，翻转 = 机械完成同步面不需再裁决。翻转后 107P/0F。陈旧断言消息（"原文口径"措辞）随翻转一并改判为归一口径。
- **demo 测试计数随轮漂移**：档案里 61P/0F 是历史轮数字，HEAD 实测 107 测——基线计数一律先实测再对账，不沿用档案值。

## coder phase-03 demo 同构轮（20261214，six-pack/coder）：磁力链路 + sticky 三行 + 旗标扩充的测试面

- **TestBackend 全屏渲染断言的「非弹窗透出文本」污染**：`draw()` 全屏渲染时弹窗 Clear 只覆盖自身矩形，同一屏幕行的弹窗外列仍显示底层任务列表/边框——`text.contains` 型全屏断言（`!text.contains('…')`、`█`/`░` 排他存在性）与「同屏行」扫描断言会被底层 UI 假红/假绿（本轮三例：任务列表自身的 █ 进度条击穿全局 `!contains('█')`；trackers 分隔线行的同屏行含透出的「排队第 1」；客户端列收缩断言被策展旗标的 `DUO…` 击穿）。处置：锚定弹窗内独有字符串定位行号后按**行区间**断言（状态行 +1 = 进度条行）；排他性断言限定目标窗口区域；分隔线判据用 `matches('─').count() >= 30` 计数区分通栏线与边框残段，不做字符集排他。
- **演示策展旗标的任务选择面**：策展断言锚定 `state == Downloading` 的 BT 任务（demo v[13]）——Seeding BT 任务不在「正在下载」页签（`filtered()` 排除，`tasks.iter().position` 直选后 `filtered().position` 必 None，既有条目的渲染测试面同型复现）；做种任务策展单独锚定（本轮 `UX`）。
- **磁力判重/会话终止的断言方向**：判重命中时错误窗口是唯一拦截载体，**进行中会话不终止**（meta_open 保持 true）——断言「判重后不开窗」必假红；关闭会话（close_meta_window）后同 btih 重入 = 开新会话（D124① 会话不持久化），与「判重不开窗」是两个状态域，测试须分开断言。
- **PTY verify 家族「不修沿袭」的失败归因协议**：①脚本默认跑 `./target/release/ezr-tui-demo`——源码改动后必须**重建 release 再跑**，stale 二进制产生大面积假 FAIL（本轮实测 stale 版 v170/v168/v167/v166/v153 报 9–30 项失败，重建后全部回绿，假失败面 90%+）；②基线对照 = `git stash` → 基线 release 构建 → 同脚本失败名单逐项对照 → `git stash pop` → 重建——名单完全一致即零新增（本轮 trackers T0/T3、phase2_ui C1×2、v172 A3/A4/B3 与基线逐项一致）；③改判处补充 = 只改被规格变更影响的断言期望值并注明依据（本轮 trackers T2 seps 3→4 = sticky 组末线 D132③、T1 seps 1→2、新增 sticky 三行存在性断言），沿袭失败只登记不修。
- **pyte 0.8.2 display 的宽字符边界 IndexError**（既有 pyte 条目补充）：`screen.display` 在缓冲区含跨边界宽字/未完成序列时 `render` 抛 `IndexError: string index out of range`——冒烟脚本改手工拼缓冲单元（`cell.data or " "`）；注意该拼法每个 CJK 后多一空格（宽字第二胞 data 空），仅可做形态冒烟、不可做列对齐断言。
- **帮助行数守卫的同步面**：行数断言（83→87）与条目文案断言在同一测试内同步更新，docs §6.6 计数、help_lines 源码、守卫断言三处同值（源码实测回填口径沿既有条款）。

## coder 操作者 bug 轮（20261214-2，six-pack/coder）：字段改名轮的同步四面 + 冒烟取样协议

- **UI label 改名轮的同步四面（漏一面必留假红/文档失真）**：①渲染 label 本体（dialogs.rs bt_text_row 调用点）；②帮助窗文案（help_lines 字段焦点循环条目）；③PTY 断言切片端点按**显示宽**重算——label 从 CJK（种子=4 列）改 ASCII（url=3 列）时切片 `[inner_x+2 : inner_x+2+显示宽]` 端点必须随宽度类别改（[2:6]→[2:5]），沿用旧端点 = 改判后必假红；④文档布局示例/焦点表/实例表与 toast 口径逐条核对（toast 文案属行为面，改名轮不动除非操作者点名）。守卫断言消息里的旧称呼（"种子行"）同步改判为新口径，保持消息与行为一致。
- **元数据窗口（磁力行）与 BT 对话框（url 行）的术语分域**：磁力原文在两个窗口各有一行展示面——获取元数据窗口的两行 wrap 行文档口径称**磁力行**（无字段 title，只读展示），就绪转出 BT 对话框的首行字段 title 称 **url 行**（v1.73 改名）；两者值同源（本轮 magnet 原文）但名词域不同，文档/测试消息按域选用，不得混称。
- **冒烟/验证脚本的时间轴取样协议（既有坑 2 条目的推广）**：演示链状态推进（如元数据会话 0–1.5s 无 peer → 1.5s 起 peer+分片 → 5.1s 就绪转）的断言一律 **poll-until-state 再取样**（`poll(cond, timeout)` 轮询锚定），禁止「rd(N 秒) 后直接断言」的绝对时刻取样——send() 等待累积 + PTY 处理延迟使会话实际起点相对脚本计时漂移 ≥1.4s（本轮实测两连败样本），轮询版 9/9 全过。
- **全屏渲染断言进度条几何的取样法**：进度条宽度断言用「仅渲染目标浮层」的定向渲染（draw_meta 直呼 TestBackend）取进度条行，`matches('█').count() + matches('░').count() == 内容全宽`——全屏 draw() 断言会被任务列表自身的 █/░ 污染（同屏行透出，既有条目同型）；定向渲染把污染源整体剔除，宽度/填充数可精确等值断言。

## QA 操作者遗留清理轮（20261214-2，six-pack/QA）：BE-19 混跑判据 + flake 加固 + 规格补证

- **同 peer_id 单连接去重是 WebRTC 混跑并发双行的硬约束**：engine PeerIn::Connected 按 peer_id 去重（出连+入连双通道并存的 libtorrent 单连接口径）——同一 peer 的 TCP 与 WebRTC 谁的握手后到谁被 Drop，混跑臂「同一 seeder 同时显 TCP+WebRTC 两行」按产品行为不可观测。规格 ③「两值均可按 peer 能力出现」的正确实现 = **能力分化双 seeder**（A 只 ["tcp"]、B 只 ["webrtc"]、leecher 全开）：两行分属不同 peer_id，无去重竞争；入连 accept 有 transports.allows(Tcp) 门控（B 的 TCP 入连被丢流）→ 重拨臂不可能跨协议回退。
- **断开重拨必须在下载进行中执行**：下载完成后引擎收口 shed 连接（块队列耗尽连接逐个断开、QA-UC-08 既有口径），断开窗不可观测；10KiB/s 限速拉长下载窗（2MiB ≈ 200s）承载「断开→重拉→同传输重拨复出」全序列。
- **对端进程退出无 SCTP SHUTDOWN，死连行经空闲驱逐才消失**：webrtc DataChannel 静默死亡的检测路径 = idle_eviction_secs（默认 60s，(cum_down,cum_up) 停变 + !seeding 门控）或 keep-alive（90s）发送失败兜底——「断开后 WebRTC 行应消失」等待窗必须 ≥120s；断开窗内 TCP 行持续断言做「无跨协议回退连带断开」的反证。做种任务不参与空闲置换（!seeding 门控）→ 下载完成后的连接靠 keep-alive 维持。
- **同 torrent 多臂用例必须逐臂独立 EZR_HOME**：任务唯一性按 infohash 全局判重（bt_dialog「该链接的任务已存在」错误窗）撞裸断言（F 消息为空 = 定位裸 assert 的指纹）；且 env.home 多任务重启后 space 恢复的是**首行任务**——BE-19 四臂（seed-tcp/webrtc/mixed/upper）与 BE-20 wss 臂（seed-wss）双例证；`_ws_app_pair` 增 seed_home/seed_transport/rate 三参承载。
- **并发面板传输形态的地址形态判据（无需水平滚动）**：WebRTC 行地址 = 对端 peer_id 前 5 字节 hex_lower（恰好 10 个十六进制字符 + 旗标列，D71⑤ 口径）、TCP 行 = mask_ip 后 `127.*.1/port`（首尾组缩写，127.0.0.1 → 127.*.1）——`[0-9a-f]{10}\s+[DdUuOI?K-]` 与 `127\.\*\.1(/\d{4,5})?\s` 两正则即可在 120 列视口判定传输形态，Tab+60×right 的滚动路径（协议列在第 9 列）退役。
- **ws tracker announce interval=2s（harness DEFAULT_INTERVAL）**：webrtc offer/answer 随 announce 捎带 → 重连/重拨延迟以秒计，90s 重拨窗在 4× 负载裕度内；mini_ws_tracker 盲 offer 随机转发 + 定向 to_peer_id 转发双形态。
- **头部「并发 N」= 活跃连接数非配置值（QA-01-01 观测窗公式）**：5MiB/1MiB×4 chunk 的首代 4-worker 窗 = 首块传输时长；fixture ?speed 为**每连接**限速 → 700000→窗 ≈1.4s、200000→≈1.7s，均窄于 add 对话框流（~6.5s）结束后的观测延迟，三连复跑暴露假红；100000→≈10s 裕度充分。**ten-m.bin 不可用**：10 chunk 引擎开 8 连接（探针序列 8→2→1→0）恒不显「并发 4」——文件变大不等于窗口变大。规程判据「任务出现在列表」无 toast 判据：3s 瞬态 toast 断言是 PTY 批量排水假红源，删除断言改判任务行 wait_for。
- **stub_206 滴流速率就是 UI tick 测试的观测窗**：受控复现协议（把桩 sleep 改 0 → 下载瞬时完成 → 「首段 🟦」断言确定性失败）证明插桩负载 flake 的竞态本质 = 观测延迟 ≈ 下载时长；加固 = 拉长被观测窗（5ms→25ms/4KiB = 每连 160KiB/s，8MiB 窗 ~12s）而非放宽断言，姊妹用例（paused_task 2MiB、reconfigure 6MiB）随桩受益。受控复现是插桩全量复跑（467s）的低成本替身。
- **门控桩「先 200 后 stall，采样后放行」的静默窗语义**：mut_norange 假红（13%/批）根因假说 = 负载下慢 tick 批量排水时 toast 被后续事件顶替——桩先回 200 头（learn_ranges(NO)→toast），体静默 6s 使 toast 成为窗内唯一事件（无任何后续事件可顶替），App 泵必然完成 flag 采样，然后 2ms/8KiB 快速放行；**仅首连门控**（AtomicBool swap）：单流重启兜底路径第二连立即供体，总时长不翻倍（6+1s，25s 泵窗 4× 负载裕度内）。对端死连检测 = 空闲驱逐 60s，读超时不存在（product 无 body read timeout）。
- **收官 fmt/clippy 必须在全部代码改动之后终跑**：上会话未提交的 EZR_QAPROBE 探针钩子（evt.rs:297/bt-engine mod.rs/pieceio.rs:290）带 fmt diff + clippy 借用警告（useless_borrows_in_formatting `&abs`）——基线核对跑在其之前形成「fmt 干净」假象；探针钩子是产品源码内的 QA 插桩，fmt/clippy 口径一视同仁。
- **插桩负载 flake 的验证链**（本轮三例通式）：①受控复现（加速竞态因子/断供采样通道）→ ②确定性红证明机制存在 → ③结构加固（拉长观测窗/门控静默窗）→ ④常规三连绿 + ⑤插桩全量复跑绿（1619P/466s）。单跑恒绿 + 批次偶发假红的 flake，隔离三连不能证伪，必须复现一次红。
- **D125⑥/D130④ 补证落点**：lt RC_1_2 `dht_announce_interval` 默认 15*60（settings_pack.cpp SET + libtorrent.org settings 参考 + issue #6638 调度佐证）——规格 announce 周期 10 分钟口径退役修正 15 分钟（phase-03 v1.2 五文件同步）；D130④ 宽容裁定获源码测试级锚点（test_fast_extension.cpp reject_fast/reject_suggest 连接存活 + request_dropped_alert/unwanted_block_alert 信息性语义），cpp 行级锚点配额受限未采得、缺口如实登记——「可回退待补证」门的正确用法 = 补证结果可维持可修正，修正时主裁定行/注记/feature/QA 四面同步。

- **服务线程 channel 断开退出 + 空闲降频（测试实例泄漏干扰定位法）**：单测隔离跑绿、全量跑大面积失败/超时 → 排查顺序 = ①测试进程级共享资源泄漏（永不退出的 std::thread 服务线程、未关闭的 socket/文件句柄）②全局环境变量 ③端口冲突。本例：DHT/LSD 服务线程 `loop { try_recv; sleep(10ms) }` 永不退出——每 App 测试实例泄漏 2-3 线程，全量千级实例线程爆炸 + CPU 轮询竞争把 197s 全量拖到 600s+ 超时。修法 = `try_recv()` 返回 Disconnected 即 return（cmd_tx 全 drop 触发：测试 runtime drop → main_loop abort → Arc<EngineShared> 释放 → handle drop）+ 空闲（无订阅/无 pending）sleep 250ms 活跃 10ms 自适应。配套纪律：`make_app_in` 测试构造显式关发现服务（bt_use_dht/bt_use_lsd=false），真实服务线程不进单测进程。
- **`as_chunks::<N>().0` 不含余块**：分包逻辑（LSD 单包 ≤5 条 Infohash，12 条应出 3 包）用 `as_chunks::<5>().0` 得 2 包（余 2 条被 `.1` 静默吞掉）——必须用 `slice::chunks(N)`（余块并入最后一个 chunk）。同类陷阱：任何「按 N 均分且余数也要出」的场景，as_chunks 的 `(完整块, 余块)` 二元结构只适合两侧都消费的编解码。
- **紧凑 peer 列表 v4/v6 解析必须按键域分流，不能长度猜测**：ut_pex `added`（6 字节/条）与 `added6`（18 字节/条）是不同键——合并解析时 18 字节 IPv6 列表满足 %6==0 被误拆成 3 个「IPv4」peer（port 解析错乱）。修法 = `compact_peers_v4/compact_peers_v6` 分函数，`added*` 键恒走 v4、`*6` 键恒走 v6；混合长度猜测（%6 优先 %18 兜底）在 18%6==0 数学冲突下必然误判。
- **clippy --all-targets 0 警告基线的从零清零路径**：新模块（dht/lsd/magnet/metasession ~4000 行）一口气落地后 75 条警告按「自动化 fix（--fix 先吃掉 16 条机械项）→ 死代码 API 单点 allow（契约/QA harness 承重，沿 cleaner 43 处三态处置先例登记）→ 结构项重构（Default::default() 后逐字段赋值改字面量构造、循环索引改 iter().enumerate()、复杂类型 type alias、loop counter 改 take(N)）→ 语义消费（KRPC e 错误码读出后按 204 豁免 mark_fail、BEP 51 interval 让步真实实现）」四层递进。金样测试向量以协议原文为准：BEP 6 allowed fast 附录 = ip 80.4.4.200 + 0xaa×20 + sz=1313 → k=7 [1059,431,808,1217,287,376,1188]（sz=9 是讹传）。
- **任务间状态隔离缺陷 = 「事件在发、就绪永不触发」的根因模板**：metasession 首版 pull_from_peer 任务内自持 got/total 组装+Ready，会话循环的 got/total 是隔 isolated 副本（恒空）——Progress 事件照发、SHA-1 对账永不达成。修法 = `Arc<Mutex<ShardState>>` 单源（got/total/failed_peer/retriable 四字段）：Data 臂写共享、会话循环读快照做对账；failed_peer=true 时循环清空重拉（SHA-1 失败臂）、retriable 池 drain 后 tried.remove + candidates 回灌（reject 臂「下一轮重试」语义）。同类多任务协作面先画状态归属表再写代码。
- **跨 runtime 通道桥接**：std 线程服务（DHT/LSD）的 `std::sync::mpsc::Receiver` 不能直接进 tokio `select!`——`tokio::task::spawn_blocking` 内 `recv()` 阻塞 + `blocking_send` 转发到 tokio mpsc（256 缓冲）；服务退出时 sender drop → 转发任务自然终止，引擎侧 select 臂零泄漏。

## phase-03 DHT/PEX peer 获取差距对照轮（20261215 九轮，six-pack/coder）追加
- **手工编码 BT 帧的长度前缀 = 帧体全字节（id 与 ext_id 都计入）**：extended 消息线格式 [4B len][id=20][ext_id][payload] 的 len 是 1+1+payload.len()；测试侧手写帧差一字节（漏计 ext_id）会把后续帧流整体错位——表象：引擎侧帧正常到达、但测试发出的请求零响应、读循环「卡住」实为流错位后 read_exact 读到错长度。处置——测试帧一律 `peer::encode_msg(&PeerMsg::Extended{..})` 构造；确需手写时按 [len][id][ext_id][payload] 四段核对再写。**判据：长度前缀覆盖「id 之后全部字节」，手工拼帧先数 id/ext_id 各占 1**。
- **同一测试的多个 fixture 对端必须逐端唯一 peer_id**：引擎按 peer_id 判重（libtorrent duplicate_peer_id 口径）——第二条同 peer_id 连接的 Connected 事件直接判重踢除；多连接场景（如 PEX 首条全量快照断言需要 A/B 两端）共用同一 peer_id 字面量时 B 被静默丢弃、快照恒空。处置——握手辅助函数参数化 peer_id（A/B/…逐端唯一）。
- **live DHT 探针（live_real_network_dht_peer_discovery）观测窗后 join 挂起属既定形态**：drain 线程 `while let Ok(v) = rx.recv()` 等通道关闭，而 DhtHandle 在测试作用域持活 → 18×5s 观测窗打完后 `drain.join()` 永不返回；用法 = 外层 `timeout` 截停、以窗口内（t=90s 行 + int] 累计）统计为证据，不因挂起误判测试失败。

## 做种态重启十缺陷修复轮（20261216 十轮，six-pack/coder）追加
- **引擎级 recheck/降级 e2e 测试：meta 哈希必须取自原始数据、盘上写损坏数据**——若 meta 与盘上数据从同一损坏缓冲生成，逐块 SHA-1 校验恒通过，降级断言假绿。正确构造 = 原始数据生成 meta → 克隆后改字节写盘 → 断言 ok<total。**判据：校验类测试的「坏数据」必须相对元数据而言，两者同源即假绿**。
- **做种重启 e2e 的三态断言模板**：完整数据 seeding=true → `BtVerified{ok=total,seeding=true}` 后断言窗口内无 `BtDone`（本来就已完成，不重发）且无 sidecar 落盘；缺损数据 → `BtVerified{ok<total,seeding=false}` + sidecar 只含已验子集 + seeder 缺席时负探测窗内无 BtDone（未对缺损数据做种）；下载态 recheck → BtVerified 后随 BtDone（全验完即翻做种）。负探测用有界窗口轮询，不裸 recv。
- **调度类测试手工置 `has_slot=true` 会绕过 allocate 授予循环**：`allocate` 只授予 `Queued && !has_slot`，预置 true 的任务永不在 granted 列表 → `tick_grant_and_start` 不发 StartBt（表象：spy 通道超时空手）。处置——要么 `has_slot=false` 走正常授予，要么改走 `send_retry_start`（绕过调度直达启动）。
- **修改窗口/做种页签类 UI 测试先 `app.filter = 1`**：`filtered()` 按 `is_done()`（含 Seeding/Completed）分页签，filter=0（下载页签）看不到做种任务 → `sel_task()` None → dialog 打不开（表象：「修改窗口应打开」panic）。与 QA 条款「种子状态避开后台自动化」同族：fixture 前先核对面板过滤口径。
- **`cargo check` 全新沙箱首跑先确认工具链就绪再计时**：rust-toolchain.toml 钉 nightly 时，全新环境的首次 cargo 调用 = rustup 全量下载工具链（分钟级），夹在编译超时里会误判「编译挂起」。处置——先 `rustup toolchain install`（配 dist 镜像）再进编译；编译按块续跑（cargo 断点续编，依赖一次性 2 核 4G 约 25-30 分钟跨 3-4 个 10 分钟块）。

- **BT seeder fixture 的握手帧字节纪律：peer_id 恰 20 字节 + bitfield 必发**：现象——自写 seeder fixture（握手回包 + unchoke + Request 服务循环）下引擎连上却整测试零下载、零进度（probe 日志 conn-connected 后 choker conns=0）。根因两处——①peer_id 字符串 21 字节（`-QX7777-` 8 + 13）使握手回包 69 字节，引擎按 68 字节读帧后流内错位，后续全部消息解析报废、连接悄然死亡；②漏发 bitfield，引擎 `st.has` 为空 → refill_visit_order 过滤 `st_has.contains(p)` 后空集 → 永不发 Request。处置——peer_id 定长 20 字节（如 `-QX7777-slowseed0000`）；握手后先发 bitfield（msg 5 全 1）再 unchoke，与 serve_seeder_stream 同构。**判据：fixture 自写握手时字节长度逐段数过（1+19+8+20+20=68）；「连接建立了但零流量」先数握手帧字节数，再查 bitfield 缺失**。
- **piece 申领/完成类断言必须与选片顺序无关**：rarest-first + jitter 使「队首 piece」每次运行不同（avail 相同时 jitter 哈希决定序），锚定 piece 索引 0 的断言会随机假红。处置——断言集中度的不变量而非具体索引：在飞 distinct piece 数 = ceil(管线深度 ÷ 每片块数)、每片申领块数相等（整片申领）、或「存在 piece 申领为 0」。**判据：涉及 PieceOrderCache 的测试，凡依赖顺序的位置信息一律换算成计数不变量**。

## 做种校验窗页签归属与空格停止消失双缺陷修复轮（20261217 十二轮，six-pack/coder）追加
- **ezr↔ezr 做种 e2e 复现法（零 libtorrent 依赖，沙箱可跑）**：seeder 端 ezr 建 .torrent 任务 → q 退出 → registry 手工补 `downloaded=total` + 删除 `<save_dir>/<name>.ezr` sidecar → 重启触发 recheck_all（十轮 BugD 路径）逐块盘验转做种——不需要外部 seeder 客户端；leecher 端 ezr 命令窗口输入 `magnet:?xt=urn:btih:<hex>&tr=http://127.0.0.1:<port>/announce`，元数据经 HTTP tracker 互换 peers + BEP-9 从 seeder ezr 拉取（QA-BE-07/D53 做种侧元数据响应），确认对话框 **Tab×2 到「立即下载」再 Enter**（焦点默认在文件树，直接 Enter 只翻转勾选不建任务）。数据量 128MiB（8→512 pieces）时 SHA-1 校验窗 ≈0.3-0.5s，够 UI 层观察校验态；2MiB 级任务校验窗 <100ms，只能靠 tab 计数差分观察。
- **校验窗口的 UI 观察采样：盯 tab 计数行而非任务行文本**：PTY 探针重启观察要 `init_pump≈0.02` + 30-50ms 采样间隔，断言对象用页签计数行 `正在下载 (n) │ 已完成 (n)` 而非任务行文本——行文本受活动页签可见性限制（任务在非活动页签时行不存在，row=None 是常态不是异常），tab 计数恒可见且直接表达分组归属；缺陷1 的断言形态 = 「`正在下载 (1)` 出现次数 == 0」负口径 + `已完成 (1)` 首见时刻（修复后 t≈0.03s，修复前为整个校验窗时长）。
- **操作型单键切换的复现必须覆盖按键重复臂**：单次空格验证绿不代表操作者真实输入绿——终端按键重复（长按/快速双击）会把第二次按压送进同一键位的下一状态臂（做种中→已完成→[重复]→BugH 校验中），产生「消失-重现」复合体感；复现探针用连续两次 `send_key("Space", gap=0.10)` 模拟，断言「行从列表消失的样本数 == 0」（修复前 BugH 校验窗使任务离开已完成列表，修复后校验中在列表内可见）。**判据：缺陷报告里「按一下却出现两段现象」先查按键重复再查单事件路径；操作型测试补一臂双击样本即可覆盖**。

## 磁力部分勾选进度 0%/已下载 0 B 修复轮（20261217 十三轮，six-pack/coder）追加
- **EzrPty.send_key 方向键必须发转义序列，键名字符串会被当字面文本逐字符注入**：harness `send_key` 映射表只有 Enter/Tab/Esc/Space，`send_key("Right")` 实际注入 `R-i-g-h-t` 五个字符——在 BT 对话框文件树焦点下 `i` 命中 bt_invert（全树反选）、`n` 命中 bt_select_all(false)，探针「全不选→Right 展开→下移→空格」整段序列的每一步都在互相拆台（表象：n 后已选 0 ✓、Right 后已选 4 且树仍收拢， 恍如对话框被重置）。处置——Up/Down/Left/Right 一律 `\x1b[A/B/D/C` 单次 write（crossterm 一次 parse 成一个 KeyEvent）；新增按键先查 harness 映射表再上探针。**判据：PTY 探针里「上一步明明生效、下一步却回到初始态」，先怀疑字面字符撞了快捷键（i/n/a/h/A…全是大杀器），再查程序状态**。
- **seeder 侧 ezr 做种夹具的唯一可行路径 = 添加任务→退出→registry `state` 改 `"Seeding"`→重启**：fresh add 的引擎预填臂对「全新下载」返回空集不校验（十轮 BugD 注释④），盘上数据完备也不会被采信——seeder 无 peer 可下（tracker 回自己、自连被拒）→ 恒 0%/0 连接永不做种；recheck_all 臂需 downloaded>0 同样不可达。restore 声明做种臂（App::new `Seeding→Verifying + pending_seed_resume`）是唯一「盘上数据直通做种」的管道：重启后逐块盘验（16MiB 秒级）→ 做种中。前提：payload 必须先落在 `<seed_home>/dl/<name>/` 下（保存目录语义），否则盘验全败降级下载补差、依旧卡死。**判据：BT seeder 夹具「建任务后永不下载/不做种」先核对预填臂四分支（seeding 声明/sidecar/recheck/空集），fresh add 走的是空集**。
- **做种任务在「已完成」页签：探针观察徽标要先 `]` 切页签**：做种中任务的行（含 [做种中] 徽标）在已完成页签，默认页签是正在下载——wait_for("做种中") 在默认页签永远等不到（任务行不在屏）。十二轮分组语义的探针侧应用：切换页签后再等徽标；leecher 下载完成瞬间任务也会移入已完成页签，采样循环末尾若当前页签看不到 [BT] 行，`]` 后复查。**判据：断言对象在非活动页签时行文本不存在是常态（十二轮已登记），涉及终态徽标的 wait_for 前先切到任务所在页签**。
- **「大小 X / Y」行的解析正则要容 fmt_size 的十进制空格**：fmt_size 输出 "0 B"/"512 KB"/"3.4 MB"/"1.00 GB"（数值与单位间有空格），`(\S+)\s*/\s*(\S+)` 会把 "0" 当值、"/" 匹配失败 → 恒 None → 平台期判据（size=="0 B"）永不命中、A/B 对照假红。处置——`(\d[\d.]*) (B|KB|MB|GB)` 逐 token 捕获。**判据：探针断言挂在一类显示值上时，先打印一帧真实屏文本核对该值的精确形态（含空格/单位/精度）再写正则**。
- **A/B 对照探针的几何要先剥离调度语义**：验证「进度统计口径」时勾选文件必须 piece 对齐——边界 piece 的未选中前缀按块序线性先下（本轮实测 64 KiB/s × 1 MiB 前缀 ≈ 14.2s 0% 窗），那是「调度先下什么」不是「统计漏什么」，混进判据会把修复版也判 FAIL。同族经验（十一轮）：piece 完成速率 = 管线集中度 × 到块速率。**判据：进度类 e2e 先画字节流图（哪些 wire 字节计入选中合计），把不 selected 的流量从判据窗口里剔除或让几何归零**。

## 磁力部分勾选下载重启进度清零修复轮（20261217 十四轮，six-pack/coder）追加
- **「重启采信」类引擎测试必须无 seeder 钉死负路径（有 seeder 会把「重下」洗成假绿）**：夹具 = 多文件 metainfo（BValue 手拼 info.files 列表，piece 哈希按文件拼接流切块）+ 盘上只写选中文件段（与 write_plan 同构：跨界片未选区就是稀疏零）+ sidecar 预写 done 集 / trusted_done 传注册表快照 + `fake_udp_tracker_multi(vec![])`（零 peer tracker）。修复前代码把跨界片盘验淘汰后只能等 peer（10s deadline 必红）；修复后采信快照 1s tick 内 BtDone。若挂真 seeder，修复前代码会重下成功 → BtDone 照常出现 → 测试假绿，缺陷逃逸。**判据：验证「免重下/免重算」类修复时，把「重下」路径的依赖（seeder/peer/tracker 数据源）全部撤走，让错误实现饿死在等待里而不是靠另一条路径凑出同一可观察结果**。
- **多文件 BT 夹具的 BtFile.path 必须含 name 首段（`mseed/f1.bin` 而非 `f1.bin`）**：metainfo 多文件解析 `parts.join("/")` 保证 path 带 name 前缀（单文件 = name 本身），`file_abs_path = save_dir/rel` 直接拼接；夹具写盘与 spec.files 若漏 name 段，read/write 落到 `save_dir/f1.bin` 而真实写入计划按 `save_dir/mseed/f1.bin` 算，盘验/预填全部静默落空（表象=「预填 0 命中」而非报错）。**判据：BT 夹具的文件路径与 metainfo 解析产物同构（多文件 = name/…），盘上写什么要与 file_abs_path 的拼接结果逐字节对齐**。

## 修改任务窗口文件进度部分片清零修复轮（20261217 十五轮，six-pack/coder）追加
- **`bt_list_move` 是相对增量不是绝对行号，夹具定位必须换算 delta**：`bt_rows().position()` 求得的是绝对行下标，直接塞给 `bt_list_move` 会在光标已漂移时命中错行——本轮实测：展开 root（光标 0）→ `bt_list_move(sub_row=1)` 到 sub → 展开后 `a_row=2` 被当作 delta → 光标 1+2=3 恰落 b.bin，toggle 打在错误行上（表象=断言勾选态 `[true, false]` 与预期相反，离真实落点隔一步）。正解 = `bt_list_move(目标绝对行 as i32 - d.bt_cursor as i32)`；toggle 后必须紧跟勾选态断言（`files.iter().map(|f| f.selected)` 逐位比对）锁树态，把导航错误钉在落点而不是放任下游断言报假象。另注意添加对话框初始全选中——`bt_toggle_cursor` 是开关不是「勾上」，单选夹具要用 toggle 关掉不需要的文件。**判据：夹具里「定位 + 操作」的每一步都要有状态断言衔接，导航 API 的语义（相对/绝对）以源码为准不凭调用处直觉**。

## crate 拆分后的测试基线账目：总测试数按宿主/库分账，勿直接对 1740 比对
- libtorrent crate 化后 `cargo test --bin ezr` 与 `cargo test -p libtorrent --lib`
  分账（本轮 ezr 1584P/0F/0I + libtorrent 171P/0F/3I = 1755，历史 1740 + 新增 15：
  proxy 6 + udp 中继 1 + metasession 无代理回归 1 + 交错布局 2 + 策略门 2 + peer 隧道
  1 + 对话框映射/e2e 2）；跨 crate 数字对账先做账目迁移再比增量。

## libtorrent v2.1.x 余量移植轮二（20261219，six-pack/coder）追加
- **「层缺失」场景的 v2 夹具必须经 from_info_bytes（宽松模式）构造**：.torrent 路径（TorrentMeta::parse 严格模式）拒绝「多 piece 文件缺 piece layers 条目」——这正是要测的行为本身，用 parse 造夹具直接 unwrap panic（表象=夹具坏了，实际是走了被测拒绝路径）。magnet 元数据没有根字典，宽松解析才允许 verify=None。**判据：测「解析器拒绝 X」时，夹具构造器若复用同一解析器就会先于断言失败；要测的输入形态只能绕开严格入口（本例 = info dict 直喂宽松解析）**。
- **suspension 门控测试解除后必须先 peer_gained 再 rebuild**：PieceOrderCache::rebuild 只保留 avail>0 的 piece——夹具不喂可用度时 order 恒空，解除门控后仍无请求发出（表象=「门控失效」假 FAIL，根因是夹具漏了 order.peer_gained(piece)）。**判据：缓存型调度器的测试夹具要显式喂满缓存依赖（可用度/位图），否则解除开关的对照臂测不到真实路径**。
- **清理临时目录前先 cd 出去——rm -rf 自己的 cwd 会杀死 Bash 工具的后续 spawn**：shell 的 cwd 是进程级状态，目录删除后每条命令 spawn 都报 "No such file or directory (os error 2)"，连 /bin/ls 都无法执行；恢复手段 = 让该路径重新存在（经由不依赖死 cwd 的另一会话/子代理 mkdir）→ cd 回有效目录 → 再清理。**判据：任何 rm/cleanup 的落点如果就是当前 shell 的 pwd，先 cd 到稳定根再删；「删除 + 停留原地」组合必杀后续命令**。

## libtorrent v2.1.x 余量移植轮三（20261219，six-pack/coder）追加
- **fixture 的手写握手缓冲必须按字段长度断言写**：seeder fixture 的 peer_id 字面量 21 字节（应为 20）→ 回包 69 字节 → 客户端消息流整体错位 1 字节 → 首条消息长度前缀解析成 0x30000000 报「消息超长」。表象像协议 bug，根因是 fixture 字面量长度。判据：手写二进制 fixture 的变长字段（peer_id 20B、reserved 8B、ih 20B）用常量或长度断言钉住；「消息超长/流错位」类失败先查 fixture 对齐再查协议。
- **出连升级链（v1 拨号 → 记忆位 → v2 重拨）用双监听 + 记录数组测**：首连断言 seen=(v1 hash, reserved[7]&0x10==0x10)；shared.note_peer_v2 后第二监听断言 seen=(v2 截断 hash, 升级位 0)——两端点各验一次，单监听无法区分「拨号 hash 选错」与「声明位漏置」。**判据：状态迁移驱动的拨号行为按「迁移前/迁移后」各开一个监听端点，逐字节断言握手 buffer**。
- **hash fetch e2e 的 seeder fixture 要同时服务两条消息流**：数据面（Request→Block）与哈希面（HashRequest→Hashes 层切片 index×32 偏移）互不依赖，fixture 先发位图+unchoke 再进循环；隔离测试（直连 fixture 发 HashRequest 断言 Hashes==build_layer 全层）先于引擎 e2e——引擎停滞时先证明 fixture 对，再查引擎接线（本轮即此顺序定位出「挂起解除不补发」缺陷）。**判据：双面 fixture 先做「隔离对话测试」锁 fixture 语义，引擎级 e2e 失败才有归因基准**。
- **测试数量对账按「新增面」逐项映射**：本轮 ezr +9（bep52 三件套 3 + 双 hash announce 1 + v2 e2e 1 + fixture 隔离 1 + holepunch_initiate 2 + sidecar 层 roundtrip 1）+ crate +6（handshake_dual 4 + reserved 位 1 + restore_piece_layers 1）；hardening_g_live 随 #[path] 模块镜像自动 +9，总账 = 基线 + 增量逐条可指认。**判据：每轮新测试数要在写测试时按模块记账，跑全量后先对账再报数——镜像目标会让增量翻倍，逐项指认防虚报**。

## libtorrent v2.1.x 余量移植轮四（20261219，six-pack/coder）追加
- **引入者择优三态测法**：①候选带 0x08 旗标 + 连接 pex_introduced 含目标 → 该连接收 Rendezvous 且「能力相同但未引入目标」的连接零消息（择优证明）；②tracker 来源候选无旗标 → 不发（旗标闸门）；③引入集合清空 → 不发且不回退（fallback 撤除证明）。单测直调 holepunch_initiate（构造 ConnStat/PeerCandidate），全链由 engine_pex_introduction_rendezvous_e2e 补验。
- **BEP-10 e2e 的 peer 侧帧模板**（三次字节级踩坑后的定式）：握手 68B（peer_id 恰 20）→ `frame = [len=2+payload][20][ext_id][payload]`（ext 握手 ext_id=0、PEX 用对端 m 字典声明的 id）→ reserved[5]=0x10 声明 BEP-10（byte5！byte4 是错位）、fast 位 byte7=0x04。引擎事件流探针（pex-in/hp-initiate/frame-head）定位顺序：先 fixture 字节、再消息 id、再帧长、最后才查引擎逻辑。**判据：e2e 挂死先在 reader 层放 frame-prefix/frame-head 探针看线上字节——五个失败表象（超时/超长/id0 载荷/ext_id=100/early eof）全是 fixture 字节错位，引擎逻辑无辜**。
- **测试进程内双端 read_msg 探针共用一个 QAPROBE 文件**：引擎 reader 与测试 peer loop 都走 crate read_msg，frame-prefix 交织出现——按「conn-connected 前后 + 帧长特征（ext-hs 70/107、unchoke 1、have 5）」区分归属，勿按时间戳猜。**判据：同进程双端日志先按帧特征分角色再归因**。

## libtorrent v2.1.x 余量移植轮五（20261219，six-pack/coder）追加
- **fixture 握手字节长度是隐形杀手：peer_id 必须 20 字节**——手写握手少 1 字节（如 "-QX7777-utpintro000" 19B）→ 发出 67B，引擎 read_exact(68) 会吞掉下一帧的**首字节**（长度前缀高位 0x00）→ 握手「成功」（peer_id 混入 0x00）→ 流错位 → 后续所有帧解析失败/静默丢——表现为「连接建立但消息永不到达」。判据：fixture 的 peer_id 写完用 python 数一遍；「握手 echo 到了但消息不到」先查字节长度再查逻辑。
- **cargo test 捕获 stderr：通过测试的 eprintln 不可见**——调试插桩在 PASS 测试里静默（只 FAILED 测试回显输出），分层排查必须 `-- --nocapture`；「探针没打印」≠「代码没执行」。配套分层插桩法：wire 层（hub dispatch/accept）→ 引擎层（arm 触发）→ 拨号层（spawn 参数）逐层 eprintln 二分定位，取证后即拆。
- **tokio mpsc::Sender 无 poll_ready**——AsyncWrite::poll_write 里用 `try_send`（Full → 挂 waker 于共享槽，pump 每轮 tick/事件后无条件 wake 重试；Closed → BrokenPipe）。泛型 S 上的 set_nodelay 不可直调（TcpStream 特有）——上移到调用点（TCP 臂）执行。
- **rasterbar（pip libtorrent）live 夹具三件**：①`lt.set_piece_hashes(t, dir)` 不调则 generate 报 missing 'hash'；②`h.is_seeding()` 不存在（用 `h.status().state == lt.torrent_status.seeding`）；③listen 口取不到 → 测试侧先 TcpListener bind(0) 探口再传入固定口。文件 root 从 torrent 字典 `piece layers` 的键提取（file tree 遍历易错）。判据：python 绑定 API 名与 C++ 文档不一致是常态，先探针后定案。
- **裸 socket 探针定性「对端不回话」**：手工握手 + 分帧（`[len u32][payload]`）+ 逐条 dump id/len/head hex——把「无响应」拆成「格式拒收（连接被断）」「静默丢弃（格式收了不回）」「逻辑不满足」三态。本轮三连用：①42B 请求 → 对端 disconnect（格式拒收）；②48B 请求 → id=22 回包 177B（通过）；③回包尾 132B 非整除 → 头部宽度 49→48 修正。报错消息（「哈希串非 32 的倍数」）直接指向修正量。
- **环境性 FAIL 单跑复验判据沿袭**：全套件高盘压（89%）下时序抖动测试单跑恒绿 + 改动无接触面 → 判环境性不放宽断言；g_live 目标整体复跑拿绿账。

## libtorrent v2.1.x 余量移植轮六（20261219，six-pack/coder）追加
- **fake socks5 的「转发一包→等一回复」单线程模型会吞第二个客户端数据包**——reply-wait 的 recv_from 不区分来源，客户端下一包（无回包场景）被当回包转发回客户端，断言端超时假败。多包测试必须 echo 侧补 pong 驱动状态机（每收一包回一包），或改 fake 为 select 双向泵。判据：「第二条消息超时而 fake 日志显示已转发」先查 fixture 状态机假设。
- **uTP 核心测试断言随包尺寸几何迁移**：深化后首包=探测 mid(1010)、常规包=floor(548)，包数断言按「探测+floor 序列」重推（如 3×990B 数据 = 探测 990 + 2×528 = 3 包）；写测试先心算 flush 序列（cwnd>>16 是否 >floor×3 决定首包形态）再钉数字。
- **cwnd 收缩断言锚「触发重传的那一轮」pre/post**——慢启动期每个成功 ack 都 +线性增益，跨多轮比较会被中间增长吞掉收缩信号；正确形态 = 每轮记录 pre、process_ack 后仅在「该轮产生了重传数据报」时断言 post<pre。配套：快重传是**重发不移出** outbuf（包保留至被 ack），断言 outbuf 无该包必错。
- **SACK 链路测试用 decode_packet_full 提取位图直调 process_ack**——经 on_packet 喂 ack 会丢 sack 参数（on_packet 硬编码 None）造成「实现了却不生效」假红；跨层参数（扩展头、旗标）的测试必须走带参入口。
- **金样字节断言防帧函数重写回归**：`frame_udp_datagram_target(Ip)` 的 v4 帧必须与旧 frame_udp_datagram 字节恒等（含端口）——本轮缺端口缺陷被 tracker 层 txid 假错暴露，金样断言可让它在 proxy 层当场现形。

## libtorrent v2.1.x 余量移植轮七（20261219，six-pack/coder）追加
- **handshake 里的隐式采样会污染延迟基线断言**：synack/ack 都带时间戳回声，UtpCore 测试断言 delay_hist/their_delay_hist/delay_sample_ring 前必须把「handshake 已写入的样本」计入账本（synack echo 4_000 → 我方基线 4_000、a.reply 8_000 → their 基线 8_000）；ring 的 idx 也被握手消耗（synack 写 ring[0]）。判据：「环第 n 槽的值对不上手算」先把握手链的样本逐包列时间线再断言。
- **回绕域时间戳测试直接用 wrapping_sub 构造样本**：reply = now_micros(now) − ts 在回绕域才有真实形态；要造「their 基线微降」必须让 reply 递减且差值落在 (−10000,0)，样本值跨越 u32 回绕点时用 wrapping 算 ts（如 reply 目标 4e9 → ts = now.wrapping_sub(4e9)）。直接给「常识上合理」的小时戳会撞上握手已建立的小基线而永不触发基线移动。
- **Nagle 包数断言先推演「首个欠尺寸不扣留」**：2500B = 990+528+528+454 四包上线（454 是首个欠尺寸→直接发、登记 nagle_seq_nr），只有**后续** flush 的欠尺寸包才扣留；心算口诀「欠尺寸首包免票、同飞第二张扣」。pickup 续写后恰好填满 allocated 时立即上线（528 payload = 548 total ≠ 欠尺寸），期望「续写后仍扣留」的断言必错。
- **插桩定位协议时序缺陷用 eprintln PROBE 标签 + 单测 --nocapture**：本轮 pickup 双发同序号缺陷（seq_nr 未随实发递增）靠 PROBE-send/hold 逐包打印 seq/undersized/acked/nagle_seq 四元组当场定位；插桩必须收敛在 hold/send 两个决策点，跑完即删（round-5/6 同款纪律）。
- **pip libtorrent 沙箱重置后需重装**：pypi 官方源下载超时、TUNA 镜像 403（proxy 屏蔽 /packages/），可用路径 = 阿里云镜像 `pip download -d /tmp/ltwheel -i https://mirrors.aliyun.com/pypi/simple/ libtorrent` 再 `pip install /tmp/ltwheel/*.whl`（14.5 MB/s，2.1.3.0 与历史版本一致）。

## libtorrent v2.1.x 余量移植轮八（20261219，six-pack/coder）追加
- **假 socks5 中继「转发一包→同步等一回复（2s）」的串行窗会吞掉后续帧**：激活探测类流量一旦穿过隧道，真实载荷排在 reply-wait 窗后被吞/超时假败（轮六条目的多包版加剧形态）。正确姿势 = **激活态等待走状态快照（gate.snapshot() 轮询 TunnelState）而非往隧道里塞探针包**——零流量等待激活，后续断言的包序列干净。判据：「echo 接收超时而 fake 日志显示已转发」先查探针包占了中继的串行窗。
- **亚轮询粒度的状态窗口不能作断言锚**：挂断-重连测试中 Active#1 窗口（假服务端秒关控制连接）短于 20ms 轮询间隔，`等待 Active 后断言 conns==1` 必然竞态（首轮 Active 被跳过，观察到的已是重连后的 Active#2）。时序锚改用**单调计数器**（fake 的 conns_seen：等待 ≥2 后断言 ==2），状态断言只锚终态（重连后再 Active + 往返可达）。判据：断言「中间态恰好发生过一次」先量窗口宽度 vs 轮询粒度，量不过就换计数器锚。
- **std::sync::mpsc Receiver 不是 future**：`tokio::time::timeout(dur, rx.recv())` 编译错（RecvError 非 Future）——std 通道在 async 测试里用 `try_recv + sleep(10ms)` 轮询辅助函数等待，别把阻塞 recv 塞进超时组合子。
- **测试夹具引入 tokio 资源后，非 async 测试必须翻 #[tokio::test]**：EngineShared 夹具改为初始化期 `UdpSocket::from_std`（gate 化）后，三个原 `#[test]` 在无 reactor 上下文 panic（"there is no reactor running"）。翻转 async 后主体同步代码零改动可编译。判据：struct 字段新增 tokio 类型时，全仓 grep 该 struct 的构造点逐一核对测试属性。
- **假服务端形态参数化优于复制 spawn 函数**：serve_fake_client 加 `drop_after_associate: bool` 参数 + FakeMode 枚举（Full | HangupAfterFirstAssociate，ordinal==0 才挂断）——「首连挂断、重连常驻」的挂断重连语义一个 spawn 闭环承载，不复制第二份握手代码。

## libtorrent v2.1.x 余量移植轮九（20261219，six-pack/coder）追加
- **无 recv 循环的 socket 不能直接测 try_send_to**：新建 tokio UdpSocket 未被 reactor poll 过，try 臂恒 WouldBlock（测试假败但产品形态无此路径）——gate 族路由测试必须先 attach_hub（spawn recv 任务）+ sleep/yield 让渡一拍（current-thread runtime 下 spawn 仅在主任务 await 时被轮询）；既有 accept 臂测试全绿正因 recv_loop 常驻。判据：「try_send_to 恒 false 而同路径 send_to().await 成功」= 注册缺失，不是族路由错。
- **#[path] 双挂载使新测试双计（bin + g_live 各 +1）**：bin 内 #[cfg(test)] 测试经 hardening_g_live 的 #[path] 挂载同源文件后，同一测试在两个目标各计一次——本轮 +1 唯一测试 = 总账 +2（bin 1608→1609、g_live 1170→1171）。对账口径：净增测试数按唯一测试数计，双挂载计数差是合法形态（clippy 警告也会双份出现在两个 target）。
- **申领序断言用 peer_out 真通道排空收集**：new_conn_stat 的 dummy 通道（rx 被 drop）替换为真实 (tx, rx) 后，排空 try_recv 收集 Request.begin 序列断言——比 inflight 键集（HashMap 无序）精确到顺序；可观察性来自 tun.requests_per_piece 上限（n=1 时「先申领谁」才唯一可断言），几何取「piece 内未选前缀 + 选中段各恰一块」（2×16384B piece + 16384B 文件跨界）。
- **MultiEdit 大编辑后必须核 Compiling 行**：见 environment.md 轮九「cargo 缓存短路」条——测试断言与旧实现语义一致而新测试应红未红时，先查编译新鲜度再怀疑逻辑。

## coder 轮十（20261219）追加
- **双挂载对账（+3 唯一 = bin +3 / g_live +3 / 总账 +9）**：本轮新增测试全在 src（crate listen.rs 3 件 + engine/mod.rs listener_tests 1 件 + bt/engine tests 2 件）——crate 无挂载单计、src 件 bin 与 g_live 双计；净增唯一 6，账面 crate 331→334、bin 1609→1612、g_live 1171→1174、集成合计 2854→2860，既有测试零删除。
- **V6ONLY 拒绝断言用内核确定性而非超时窗**：bind_tcp_v6_only_rejects_v4_clients 用 std TcpStream::connect_timeout(127.0.0.1) 断言 Err（V6ONLY socket 无 v4 监听 → 内核 RST，确定性），不用 accept 超时窗（负断言 + 超时 = 慢且 flake）；同端口共存正断言（v6 local_addr 端口 == v4 端口）与占用负断言（v6 占位后 bind None）构成三态覆盖。
- **e2e 改族镜像法**：uTP 入站 e2e → TCP 入站 v6 e2e 只换传输载体（UtpHub::connect(dst) → TcpStream::connect("[::1]:p")），断言面逐项保留（echo 握手 28..48==ih + BtConns 行 protocol=="TCP" + flags 'I' + addr 含 "[::1]"）；shared_for_tests 附加 v6 监听后旧测试零改动全绿 = 双栈化对 v4 路径零扰动的行为锚。

## coder 轮十一（20261219）追加
- **pad 行为测试必须 piece_len > 块长（16KiB）才显形**：REQUEST_BLOCK_LEN=16KiB 且 pad 直接续接真实数据尾 ⇒ piece_len==块长时 pad 永远混在含真实字节的块里，claim 跳过/零填充路径全不可达；夹具用 piece_len=64KiB + a.bin=40000（pad [40000..65536) 跨块 3 全 pad）才打到 pad-only 块三挂点。e2e 用 mktorrent build 现造种子（两次 build 换 announce，info 不含 announce → infohash 恒等）+ fake_seeder 喂含 pad 零的整流，断言 BtDone total=选中字节 + .pad 目录不存在 + 两文件逐字节一致。
- **手写 bencode 夹具改 BValue 构造**：嵌套 file tree 手写字节串三连失败（键序、闭合计数、32B 二进制根嵌入），换 dict()/BValue::Dict + bencode_dict_from_parts 一次过——32 字节二进制串绝不出现在手写 ASCII 字面量里。
- **断言面三处翻转向前兼容零回退**：v1 直列测试改 optimize_alignment=false 显式关闭（旧行为可复现而非删除）；hybrid 空文件 pad 断言改 1 块（RC_2_1 fe.size>0 锚，空文件前不插 pad）；crate 测试 bool 断言全量 assert! 化（clippy bool_assert_comparison/const_is_empty 三型机械修）。

## specifier 收口三轮（20261220）追加
- **钦定文本类同步的产品锚点清点五件套**：模板/钦定原文对齐落地时，锚点分散于多个测试函数（本轮实例：行数断言、取值范围计数、活跃行计数、键数组长度+`keys.len()` 断言、历史命名测试内的注释行断言 template_v16_*）——收口判据 = `rg <旧数字>` 全仓零残留（本轮 `rg 211` 于 src/tests/features/qa/mission 全零）+ 字节级 difflib 逐行一致 + runner 实跑 cmp 臂绿三连；只改行数锚不改计数/数组锚会漏红。
- **探针本身也会踩子串陷阱**：验证「无 ttp] 损坏」的布尔探针若写 `count('ttp]') == 0` 会把合法 `[http]`（含 ttp] 子串）误判为损坏——验证探针与业务代码一样要用负向前瞻口径（`(?<!\[h)ttp\]`），写探针前先过一遍 notes 伪象条目。
- **删除类行内句同步的「总账对≠分项对」又一例**：QA-PC-13 行总账（41）已随期号 03 更新、分项（6+12+23）仍是 v1.63 口径，且判据值（min_split 256）与 runner 实写（512）脱节——规格行修订时总账/分项/实写值三方对账缺一不可；判定表长行整行重写用 python 行索引替换（锚点断言 + 读回布尔探针），沿 bug21 轮纪律。

## coder 遗留销项轮（20261220）追加
- **clippy 新 lint 漂移按 target 面分账，修一处 ≠ 清零**：bool_assert_comparison 轮十一已在 crate 测试面全量 assert! 化，本轮 nightly 1.103 在 bin 测试面（ezr-mktorrent.rs:157）再现同 lint——clippy --all-targets 口径下 crate/bin/集成各 target 测试面独立报账，交接登记「1 warning」是 build --bin ezr 口径，接手轮先跑全 target clippy 重对账再销。
- **守卫几何断言与代码常量脱节会静默红，归因先跑守卫取实渲染值**：demo META_W 64→69 改码时守卫断言（bar 全宽 58 列、填充 29）未同步，测试红了但被登记为「文档面漂移」掩盖——实跑守卫取渲染真值（bar 63 列 = 内框 67 − 4 padding，python 探针数 ░ 字节 189/3 终审）再按实值改断言，比推算可靠；窗口宽同步四件套 = 代码常量 + 守卫断言 + docs 尺寸/速查 + docs 内框推算列。

## architect 引擎下沉轮（20261220）测试口径追加
- **基线对账按测试归属复算（双计消除）**：本轮迁移后基线 = bin 1430P/0F/0ig + crate 536P/0F/4ig（含随迁引擎族 190 + 新属性 5）+ 集成 2496P/0F/0ig（hardening_g_live 992 = 1182−190，#[path] 双树不再重复编译引擎测试）。对账明细见 architecture.md「测试计数随迁移重排」条目。
- **libtorrent 属性测试面新增（independent 口径，`cargo test -p libtorrent property_tests`）**：5 属性 256/64 cases——①BtSidecar::build_full 归一不变量（done 排序去重/partial 严格升序/空块组丢弃/非 done 块集守恒/JSON 往返）；②piece_layers hex+base64 往返稳定；③bt_socks5_endpoint 通道准入策略（仅 socks5 放行+凭证透传）；④proxy_fingerprint ⟺ 四元组全等；⑤delete_deselected_files 只删取消选中（fs 实盘 64 cases）。proptest 以 dev-dependency 进 libtorrent（`proptest = "1"`，不进发布物）。
- **proptest 借用陷阱再一例**：`prop_assert_eq!(sc.done_pieces, …)` 按值接参会 move 掉后续断言所需的 sc——传 `&sc.done_pieces` 借用形态（同 rust.md 既有条目口径）。

## QA 销项轮（20261220）追加
- **BEP-3 建种语义漂移的 runner 全族同步**：v2 建种轮「v1 path 不含 name 段」修正后，ezr-mktorrent 多文件 rels = 裸文件名（中段目录不再进 torrent），落盘/对比布局 = save_dir/<info.name>/<rel 裸名>（save_path+name+rel）——旧 root/root 双层夹具全族过期；同步面 = _make_payload/_make_torrent/_make_payload_n/_make_payload2 的 lay 单层化 + 全部 `src = lambda n: join(pay,"root","root",n)` 对账路径 + 跨行 join 残段（整串替换漏跨行形态，二次 grep 残留清剿）——8 套件夹具布局漂移是 v2 建种轮（20261219）后 runner 全停跑的积欠，QA 轮恢复实跑即暴露。
- **原始 BT fixture 的 BEP-10 帧三段式**：扩展消息 wire = `[len][0x14 家族 id][ext_id][payload]`（encode_msg=frame(20,[ext_id]+payload)）——UtmPeer 初版漏 0x14 家族字节被双客户端（ezr/pip lt）断连；扩展握手 ext_id=0（BEP-10「0 号保留给握手」，非 20）；BEP-9 回复/请求用「对端声明的 ut_metadata id」（请求发对端声明 id、回复按己方声明 id——方向相反极易写反）；握手 reserved 第 5 字节 0x10（ext）第 7 字节 0x01/0x04（DHT/FAST）。
- **元数据会话 fixture 四件**：①metadata-only peer（只发 eh+元数据、无 bitfield 无 piece）与 pip-lt seeder 分离——下载阶段由真 seeder 承载，元数据阶段由 UtmPeer 承载；②size_only 模式（eh 声明 metadata_size 不回分片）撑起 MG-02/05 长稳观察窗；③pex 模式（对端 eh 后按其声明 ut_pex id 注入 added）——注入目标设为唯一供数据 peer（其余 size_only），就绪即证 PeX 源；④MG-05 稳态断言 = peer 撤离+tracker 停服后 ≥2min 观察窗 + mini DHT get_peers 轮计数（30s 周期）。
- **mini DHT 节点 id 必须 20 字节**：ezr parse_response 对 r.id 非二十字节直接丢弃响应——`[:20]` 截断 18/19 字节串不补齐是静默黑洞（get_peers 有查询无候选拨号的根因）。
- **BT 任务旗标路径观察窗三件套**：①tracker 动态回源会泄漏 seeder 地址绕过 PEX 旗标路径——MiniTracker only_static 钉死唯一候选；②协议列观察窗 = global_max_download_speed 512KiB/s（引擎全局桶 BT dl_throttle 同桶）拉长回环下载至 5s + 380 列视口（并发面板宽 ≥128，内容宽 123 整表可见免横向滚动）；③peer_connection_protocol 默认 ["tcp","webrtc"] 不含 utp——出站 uTP 试探被 transports 门拒绝，旗标臂须显式 ["tcp","utp"]。
- **BT 下载完成判定禁用文件存在**：ezr 预分配落盘（set_len）即刻存在——bt_done 必须字节对账轮询（QA-PC-13 同款），pre-allocation ≠ completion。
- **MB-14 v1.55 部分片双臂 runner 化**：整片窗口（步进集合 {0,50,100}%、Σ piece 数=任务%×8/100）与部分片窗口（块粒度部分值、Σ 文件到手字节==任务 downloaded 字节、0.5% 显示舍入容差）按实测冻结形态分派；目录行 vs 任务行百分数在部分片窗有 0.1 显示刃差（两侧各自舍入）容差 0.15。
- **MB-10 补下窗 uploaded 冻结断言退役**：修改勾选补下窗（引擎在位）中 c/d 补下与 a/b 对 leecher 上传并行属设计语义，「uploaded 冻结」判据归做种暂停流（QA-BE 空格臂）——窗内 uploaded 增长非缺陷，tracker 帧仅留档。
- **RC-09 toast 预算 = EZR_HOME 重定位短实目录**：失败 toast = 前缀+配置文件全路径+try_load 逐键文案，沙箱深路径把键路径挤出 160 列；EZR_HOME 指 /tmp 短实目录（config = $EZR_HOME/config.toml，**无 .ezr 子段**——ezr_dir 语义：EZR_HOME 即内容目录本体），键路径回预算内；本地 write_cfg 绕开 env.write_config（其锚定 env.home）。
- **BE-19 完成窗贴边**：10KiB/s 限速窗内混跑臂尾段 150s 不够（LT 95s @73.4% 实测）——贴边必放大（timeout=300，P 346.8s）；runner 大套件（26 用例 ~15min）分块跑（QA_ONLY 逗号组，注意组内用完整用例 ID）。
- **ebusy 回归盘点的对照形态**：布局语义变更（BEP-3）后 runner 全族对账 = grep '"root", "root"' 残段 + src lambda 抽样 + 全套实跑三证；显示层 `[/]`/`[h` 序列吞显陷阱在 grep 残段核对时同样适用（布尔探针/python 负向前瞻）。

## coder 销项轮（20261220：QA-BE-25 ④⑤ 引擎级 e2e + mktorrent 嵌套树）追加

- **BT 握手 fixture 的 peer_id 长度是静默假死陷阱**：握手总长必须恰 68B（1+19+8+20+20）；peer_id 写成 19 字节时整包 67B，对端 `read_exact(68)` 永等——无长度校验、无报错，表象是「握手回读超时/入站行永不出现」的全量超时假失败。判别：对照既有 fixture 的 peer_id 字面逐字节数一遍（`-QX7777-` 8 + 街区 12 = 20）。
- **入站 seeder fixture 的服务循环不随 BtDone 退出**：引擎下载完成后不立刻关闭入站连接（做种收尾/keepalive 语义），join 该任务必须用有界超时（超时路径 = 正常服务中），只在退出路径断言不 panic；把「任务退出」当完成断言会假红。
- **claim-once 的可观测断言法**：测试先于 run() 对 `shared.utp_hub(None)` 订阅 spy，广播会把同一条 `Claimable`（同一 Arc 内层）投递给引擎与 spy 两个订阅者；引擎认领后 spy `claim()` 必为 None——两条订阅者拿到同一 Option 的所有权语义正是 claim-once 本体。
- **socks5 隧道 e2e 的挂断臂必须只对首个连接生效**：hangup-after 作用于每个 accept 时，gate 无限重连（assoc 计数线性膨胀、Active 窗口碎片化），下载窗口撞不上 Active 常假超时；按 ordinal 首连挂断后 assoc=2、gap=挂断延时+delay(0)≈6.5s，断言 `gap ≥ 4.5s` 即钉住「重连 delay = min(120,n²/2)+5s」的 5s 级形态。
- **隧道 e2e 的中继夹具要全双工分帧泵**：既有 fake 的「转发一帧→等一回复」窗形态只适配单请求 roundtrip；uTP/BT 双向流必须按「可解帧 = 客户端出站帧 / 不可解帧 = 对端回包」在同一 recv 循环分派双向转发，并记录 frames/targets/associate 时刻作为 Active 帧化与重连断言的观察面。
- **mktorrent CLI 嵌套树测试的平铺回归锚**：rels 推导改嵌套树后，同目录平铺形态（QA runner 建种入口）必须保留显式断言（flat_same_dir_inputs_keep_bare_name_rels）——CLI 行为变更的 runner 兼容性以单测锚定，不靠 runner 实跑发现。

## coder 全新环境基线轮（20261220）追加

- **满载敏感点两处登记（判据沿用「双测试二进制并发跑的假 FAIL 判据与重跑口径」条）**：①`engine::supervisor::tests::reconfigure_task_limit_slows_within_burst_window`——限速切换过渡窗的在途缓冲字节随负载放大（断言界 600KB 在 4 核满载整账跑实测破界 1016KB；隔离复跑绿 + 整账复跑全绿即假 FAIL，非产品限速缺陷——限速行为另有 task_speed_limit_throttles_multi_conn_aggregate 独立锁定）；②`proxy_tests::socks5_non_connect_command_replies_07`——探针 `read_exact().unwrap()` 在负载下可吃 ECONNRESET（engineering.md「网络 fixture」条的同款形态；隔离复跑 ×3 全绿）。判别命令：`cargo test --bin ezr-proxy <测试名>` 子串过滤隔离复跑。
；architect 属性测试轮（20261221）：①proptest `any::<SocketAddr>()` 会生成带 scope_id（%zone）的 v6 地址——wire 编解码（BEP-55 holepunch 12B/24B 定长载荷无 scope 字段）的往返属性必假红，生成器须 prop_map 去 scope（SocketAddrV6::new(ip, port, 0, 0)）或断言按去 scope 值比较——「属性域必须限」判例的 SocketAddr 维度实例；②既有属性生成器域越界会以偶发形态潜伏多轮（prop_delete_deselected 的 names 策略可产重名 → 同盘路径只删一次而断言按条目数计 2；前轮整账全绿、本轮全量跑现形）——合法域镜像纪律：metainfo 文件表路径唯一（BEP 语义），生成器 enumerate 拼接保唯一；修正后持久化回归样例可复放通过，proptest-regressions 文件保留即守卫；③TestCaseError::fail 在属性体内 return 须包 Err(...)（match 臂 `=> return Err(TestCaseError::fail(...))`），裸 return 即 E0308。
；hardender 变异消费面加固轮（20261221）testing 追加：
- **cargo-mutants 27.1.0 树副本模式五条实录**：①`-f` 路径基准 = 工作区根——`-p libtorrent` 时须 `libtorrent/src/x.rs` 前缀，包内相对路径（src/x.rs）静默 0 命中（"Found 0 mutants" + exit 0，无任何告警）；②`--in-place` 与 `-j` 互斥（报错即拒），并行只能走树副本模式；③`-C` 单值限制——`--test hardening_protocol` 要用 `--cargo-test-arg=--test --cargo-test-arg=hardening_protocol` 两段传（`-C --test` 会把套件名落成裸位置参数报 unexpected argument）；④mutants.out 轮转只保一轮——unviable.txt 等账目随 --iterate 重跑被重写，跨轮账目 = 各轮 stdout 行 + log 目录并集重建（本轮 unviable 30 枚的证据 = 首轮 stdout + 代表位点活体 cargo check E0277 实证）；⑤共享 CARGO_TARGET_DIR + j=2 + INC=1 全程无二进制路径碰撞（每突变体 ~4s：增量构建 3s + 滤选测试 0.2s），单文件 26-117 点 2-7 分钟。
- **等价类四则新实例（本轮 9 枚非等价存活率 0 的论证面）**：①位域不相交恒等（magnet hex 半字节合并 `(hi<<4)|lo` ≡ `^`——hi≤0xF 故 hi<<4 ∈ [0,240] 与 lo ∈ [0,15] 位域恒不重叠，三个 |→^ 全等价；同型即 20261209 轮「位域不相交恒等」模式的 hex 维度实例）；②短路卫语句（parse 前缀守卫 `len<N || !t[..N].eq...` 中 `<`→`<=` 不可达差异——len==8 且前缀匹配的输入必落第二守卫臂同返 Invalid）；③游标取模溢出等价（superseed `cursor=(piece+1)%n` 的 `%`→`+`：cursor 仅被 `(cursor+i)%n` 消费，+n 不改变任何余数——失效条件：cursor 被序列化/裸比较）；④防御性条件（superseed release_piece `==`→`!=` 与整函数删除：引擎唯一 assign 调用点恒传 prev=None（engine/mod.rs:1034），Some(prev) 路径属测试域；prev==stored 契约下 remove 与 insert-overwrite 终态同 map——失效条件：引擎改传 Some(prev) 或新调用点出现）。每个等价论证都附失效条件，回补触发见 handoff 四要素④。
- **杀手测试选位教训**：杀 `||`→`&&` 型守卫变异时，两操作数必须一真一假才可观察——hex20 的 `len!=N || !all_hexdigit` 用 "zzzzz"（len 错∧非 hex）两条件同真杀不动，须用全 hexdigit 错长度（41/39 字符 "a"×n）制造 len 假∧hex 真的反例；`|`→`^` 的 nibble 合并位无杀手（位域不相交），别浪费用例。
- **CRAP 受限近似口径漂移实录（同脚本同工具同产品代码）**：llvm-cov 0.9.4 + crap_calc.py + 日常相同产物，actionable 169→181（ezr 63 + crate 118 精确可加拆分），两侧行覆盖均升（ezr 96.0→96.7%、crate 89.7→91.5%，归因 architect 属性测试 7 条 + 本轮 hardening_protocol 18 测的覆盖并集）——覆盖率无回归而计数上升 → 漂移源在 FN 分段级（debuginfo 构建形态差异影响函数区间切分），非代码劣化；+12 登记不立案（残余维持 architect 判例裁决：不拆）。下游对账时以「行覆盖 + 分包 actionable」双指标并读，勿单看总数。
- **CPD 组数对扫描范围极度敏感（口径先例再证）**：单包扫描（--dir src / --dir libtorrent/src）= 116/326 组；全产品合并扫描（--dir project/ezr）= 468 组（ezr-only 131 + crate 337 + 跨包 11）；基线 592 对（130+462）不可逐字节复现（crate 侧 -125，PMD 组数随范围/旗标漂移，「扩面反降」先例同族）——ezr-only 131≈基线 130（±1 熵）✓。下游对账必须同范围同旗标：`pmd cpd --dir project/ezr --language rust --minimum-tokens 70`，按组内文件路径分箱后比较。
- **集成账构成核证（2505 的分解）**：`cargo test --tests` = 根包 unittests 四件（bin 1433 + fixture 46 + mktorrent 6 + proxy 24）+ g 三套件（993/2/1）——g_main/g_proxy 的全量门控常态即 2/1 测（历轮同口径）；crate 侧测试（lib 565 + 新 hardening_protocol 18）不入该账，经 `cargo test -p libtorrent` 独立跑。对账公式：bin 1433 + crate 583（565+18）+ 集成 2505。

## hardender 遗留销项轮（20261221-2，hardender）追加：软 Gherkin 四件套重建与全量实跑收口

- **四件套最小执行层按 notes:1671 契约重建一次走通（五文件 .work/tmp/aps/，会话级资产）**：schema.py（base IR → closed-singleton 域表，键 `<stem>|<sidx>|<rowidx>|<col>`，stem = APS_FEATURE_PATH basename 去 .feature，schema/runtime 必须同源推导 stem——本 设计把 stem 放 env 链而非 IR 文件名，mutator 只传 IR 绝对路径不传 feature 路径）；runtime.py（逐格查域表 + **双向结构守卫**：IR 格缺域=infra、域格缺 IR=infra（防行删除静默存活）、值域外=killed）；generator.py（metadata/<slug>.json，slug=全路径小写字母数字保留其余转连字符去首尾，与 mutator feature-metadata-slug 逐字对齐）；adapter.py（NDJSON 持久 worker，base = feature_json 上溯三级 /base/feature.json，差分定位单格、多格=infrastructure_error）；drive.py（逐 feature parse→schema→generator→runtime 基线自检 exit 0→mutator --level soft --equivalence-filter --json --runner-worker --workers 4）。
- **runtime 崩溃路径必须 fail-loud 到 infra**：未捕获异常的 python 默认 exit 1 与 killed 同码——IR 缺失/schema 缺失等故障态会被计成「杀灭」（假绿账）。正解 = main 全量 try/except 归 exit 2 + schema 文件存在性前置探针；adapter 侧 returncode 只认 0/1/2 三值，其他（含负值信号）一律 infra。
- **校准三探针（known-answer，缺一不可）**：①真实 adapter 单 feature 探针（01-slots-queue：cells=16 → total=14 killed=14 filtered=2 守恒）验全链；②双格差异直接调 adapter（协议偏差=infrastructure_error）；③哨兵必答成功 worker（sentinel_success.py）→ survived=14、mutator exit 1——证明 mutator 如实采信 worker 判定，杀灭非伪造（「看不见蓄意失败的验证入口会批量制造假存活」的反向校验）。
- **mutator 实跑契约补充（0.9.x 验证）**：runner-worker 命令经空白切分为 argv（不经 shell），env 由 bb 进程继承传递（APS_FEATURE_PATH/APS_SCHEMA 由 drive.py 在 bb 调用时注入）；JSON 报告走 **stdout**（capture 后自行落盘，mutator 不写报告文件）；`report` 子命令**无** `--lcov-output-path` 选项（那是 llvm-cov 主命令的），report 模式 lcov 同样走 stdout 重定向；feature stamp/manifest 由 mutator 写回（write-stamp? 仅当 Survived=0 ∧ Errors=0），mutator exit 1 = survived>0 ∨ errors>0。
- **全量实跑账（27 feature / 1426 格）**：1409 全杀 + 17 FilteredEquivalents（retry 6/slots 2/modify-task 4/ui-conns 3/named 1/cmd 1，与 equivalence-filter.json 17 条逐条精确对上），Survived=0/Errors=0/零复用（strip 后全量实跑），守恒式 Σcells = ΣTotal + ΣFiltered + ΣSkippedMuts 逐 feature 自校全过。**closed-singleton 语义下 Survived 恒 0**：mutate-value 全形态（case 翻转/'x' 替换/数值 ±/true-false 翻转/逗号列表递归）必产生 ≠ 原值的串，域外先拒；「等价」面由 filter 文件承载（17 条 class/justification/invalidation 登记在案）。
- **上轮 handoff「config-template 无 Examples 表」口径过期实证**：现行 01-config-template 场景 01 带 46 行 Examples（key/default_line/purpose/range 四列，v1.69 钦定文本锚）→ soft 变异面扩至 184 格。历轮「soft 级 0 变异」结论不可沿用——soft 未跑的轮次里规格面在变，过期结论只能靠重跑刷新。
- **强制全量重跑纪律（旧 manifest 同路径陷阱）**：工作区目录名跨沙箱不变（/home/z/swarm-ezr2）→ 旧 stamp/manifest 的 feature_path 与新沙箱逐字同值，feature_path 失配防复用失效；content 未变场景（scenario_hash 同）会真实复用 2026-11/12 旧账。全量重跑 = 先 `drive.py --strip-stamps`（剥离算法对齐 mutator strip-mutation-metadata；**剥离后 parser IR 逐字节恒等自证**为剥离安全证据）再跑；跑完 `git checkout -- project/features/` 恢复字节原样（mutator 回写为工具自管理行为）。历轮 stamp 按只读对待：manifest tested_at 2026-11-25 全复用场景 = 上轮 merge 沿旧时间戳的形态，非异常。
- **llvm-cov report 合并语义（本轮新增实录）**：`--no-report` 采数后块间删二进制、末段 report → **报告只并入「现存二进制」可对应的 profraw**——删档二进制的 profraw 计数静默丢失（表象：ezr 行覆盖 14%、DA 总数 18037 vs 全量 43216，SF 集不变仅 DA 命中崩塌，极难归因）。正解二选一：①report 前重跑被删目标的 --no-report（relink 增量很快）再 report；②不删二进制（盘够时）。删 profraw 与删二进制同罪：重采数 = 全目标重跑。
- **CRAP/DRY 终账（20261221-2）**：CRAP actionable **182**（ezr 64 + crate 118）vs 上轮 181（63+118）——**crate 侧精确恒等**、ezr +1 在 FN 分段漂移噪声带（notes:1885 判例「+12 不立案」同族，双指标并读）；行覆盖 ezr 96.0%/crate 90.2%（合并 94.5%）vs 上轮 96.7/91.5——同族测量熵（llvm-cov report 合并口径 + line-tables-only 构建形态）。DRY CPD **468 组精确恒等**（ezr-only 131 亦恒等；crate/跨包分箱 328/9 vs 登记 337/11 属分箱启发式差异，总数与 ezr-only 双锚恒等）。
- **CRAP 直采管线本次全链（可复现）**：`CARGO_TARGET_DIR=.work/tmp/cov-target` + `CARGO_PROFILE_{DEV,TEST}_DEBUG=line-tables-only` + INC=0 → `cargo llvm-cov --no-report` 九目标（bins 4 + g 三套件 + crate lib + hardening_protocol）→ `cargo llvm-cov report --lcov`（stdout 重定向双份）→ `python3 project/qa/runners/crap_calc.py <lcov-ezr> <lcov-crate> project/ezr`；官方计数 = 输出第二节「comp≥7 且 cov<1.0」清单（**第一节「CRAP>6」清单含 cov=1 的 REG 行，勿按第一节行数对账**——271 行 vs 官方 182 的差 = REG(cov=1) 面）。

## QA 终验全量实跑轮（20261221，six-pack/QA）追加

- **23 套件全量实跑账（304P / 0F / 4S）**：runner 与 qa/*.md 通过准则逐套对账；4S 全为钦定/环境判据（AB-07 D53 退役留空、AL-07 TEST-NET 环境判据、MG-07 demo 臂判例、HT-10 稀疏兜底）。**QA_ONLY 分批是绕「前台 600s + 后台 10min」双上限的标准形态**——套件级循环被移入托管后台时限截断时（日志无 `== summary ==` 尾行），按 case 清单用 QA_ONLY 补跑缺块，不整块重跑。
- **runner 断言滞后于规格修订是 QA 全量实跑的高发假红**：cmd_window 三处（BT 并发预填 20→64 v1.77/FR-02-25 v1.22、帮助「输入内容」磁力文案恢复 FR-03-01⑦、磁力臂退役归 QA-MG）——QA 文档已现行化而 runner 未跟。判法：FAIL 先查现行 spec 三层（feature/qa doc/产品单测）再查 runner；修复 = runner 对齐现行口径 + QA doc 行注记，不动产品。
- **假红三型与 fixture 侧加固（本轮实测，三证判法：单点 FAIL + 探针/单跑恒绿 + 原样复跑全绿）**：①**TW-03 窗口快照空帧**——announce 状态就绪后单发采集撞上 trackers 窗口重排空帧（sticky 三行后内容区瞬时无 tracker 行），有界重试轮询（8 次 × esc/pump/sleep）根治，产品零改动；②**MB-03 门控百分比过钉**——「恰 2 文件完成」门控下未取消在途文件携带部分字节（D150 Σ文件值 ≡ downloaded 守恒），地板百分数合法地 >66.6%，精确锚 66.6% 改下界 ≥66.6（重算证据锚 = 任务行 1.6 MB 不变），套件内两连假红/单跑恒绿（165.5s）实证；③**BE-19 负载边界超时**——混跑臂末段等待 300s 逼近单跑实测 315.9s 总时长，套件累计负载下溢出，300→420s。共性：凡「状态就绪后单发采集/单发等待」的断言，套件级负载抖动即假红——按 engineering「正向探测加有界重试窗」补界。
- **QA-PC-15 可执行化（C 类需重启语义双层观察口径，实现事实为锚）**：①sticky 三行 = **配置镜像显示**（popups.rs 读 app.cfg，reload 后即时翻转）；②引擎门 = **任务启动快照**（BtTunables 于 engine start 读，无热停/无热启）——引擎层 C 类由 MiniDhtNode 流量观察承载（翻转臂补 dht_entries 指向本地 node：reload 后零帧=无热启、重启后恰 1 帧 find_node=单条目引导）；③**bootstrap = find_node 而非 ping**（dht.rs bootstrap 循环；入表后 5s tick 对 oldest_unqueried 补 1 帧 ping）——规程「收 1 帧 ping」措辞与实现互斥，runner 按 find_node 计数断言并登记 handoff；④重复 dht_entries = 拒绝启动（FR-02-35；config.rs dht_entries_val/单测/模板注释/QA-PC-04 行集四方一致）——feature 场景 15 And 行「字符串精确去重」与 FR-02-35 互斥（其引用「与 tracker 池同构」亦为拒绝语义），runner 按拒绝启动断言（报错含键点路径 + 配置字节不变），互斥条款登记 handoff 待 specifier/操作者裁决。
- **CRAP/DRY 终账（20261221 QA 轮，产品零改动轮）**：CRAP actionable **181 = ezr 63 + crate 118** vs 上轮 182（64+118）——crate 侧精确恒等、ezr −1 与上轮 +1 同为 FN 分段噪声带（方向向下非恶化，notes:1885 判例同族）；行覆盖合并 94.5% 恒等。DRY CPD **468 组精确恒等 + ezr-only 131 恒等**（crate/跨包分箱 326/11 vs 328/9 属分箱启发式差异，双锚恒等）。llvm-cov 九目标管线在本轮一次走通：`--no-report --package ezr --package libtorrent --bins --lib --test hardening_g_live/main/proxy --test hardening_protocol` 单调用收齐九目标。
- **帮助窗渲染口径判例（CW-07）**：帮助窗 70×24 基线单行裁剪（demo 同构），kd 条目值超宽即截断——全文案在数据层（help.rs kd 行）而屏幕只见头段。runner 断言锚渲染可见段（与产品 help.rs 自身测试同锚：基础段 + 「磁力链接」头段）；全文案显式化（加宽/折行）属 UI 基线偏离，须操作者裁决，QA 不擅改。


## runner 臂覆盖缺口专项轮（20261222，six-pack/coder）追加

- **四套件落地收账（21 用例 P=18 F=0 S=7）**：suite_dht（7 用例 P=6 S=2：DH-06 采样臂 + DH-03 announce 二轮臂 S=沙箱 600s 调用上限 + ANNOUNCE/SAMPLE_INTERVAL_SECS=900 编译期常量无注入通道）/ suite_pex_lsd（5 用例 P=5 S=2：PL-04 LSD 网络面 S=多播探针不可达 v1.3 沿袭复核 + PL-02-LOCALNET 臂 S=无非本地对端）/ suite_bep10_fast（6 用例 P=6 S=1：EF-03「仅对端」臂 S=fast 位编译期恒置）/ suite_trackers_discovery（3 用例 P=1 S=2：DW-03-LSD 臂 + DW-03-XH 双源旗标显示面）。
- **探针顺序纪律（本轮最大假象源，耗时数小时归因）**：独立探针脚本里 `EzrApp` 构造必须放在 `env.write_config` **之后**——构造在前 = 应用以默认配置运行（dht_entries 缺失 → DHT 引导零帧、trackers 缺失 → announce 零发），表象为「announce/引导链路回归」的假象。判法 = 对话框「保存到」预填读默认路径即配置未生效。套件内不受影响（Suite._run_case 先写后起）。
- **tracker/元数据 announce「间歇失效」判别三步**：①先查 df（ENOSPC 下 mini_http_tracker 写日志静默崩死，表象「tracker 提前退出」stderr=StorageFull，announce 链路随之断——本轮 g_live 61F 假红同根因，清盘复跑 993P 恒等）；②再查探针 config-first 顺序；③最后才怀疑产品。手动 announce 阳性对照（urllib 直打 /announce）是 tracker 侧存活的最快判据。
- **conns 面板旗标/地址读取两口径**：①地址列渲染为掩码形态 `127.*.1/<port>`（本地隐私显示），完整形态 `<ip>:<port>`——读行正则须双形态兼容；②旗标列随 tick 刷新，单发读数撞刷新窗即 None——旗标断言一律 wait_flags 轮询（discovery_common），勿单发。
- **LtPeer 限速两形态**：构造参数 upload_limit 经 settings["upload_rate_limit"] 在 pip libtorrent 2.1.3 不生效；`handle.set_upload_limit(n)` 才生效（libtorrent 语义：session 级设置不覆盖 torrent handle）。本轮 DH-03 观察窗依赖此修正。
- **DW-03 双源 XH 旗标定格发现**：候选源合并为单元级事实（PeerSources::merge，tracker/PEX/DHT hint 三路 merge 单测承载），但连接旗标在**拨号时**定格——PEX 即时补拨（秒级）vs DHT lookup 30s 重试轮的结构性时序差使「双源报告先于拨号」不可确定。XH 显示载体裁决登记 handoff 待批；本轮按实现一致面承载（单连接不变式 + [DHT] 1/1 计数 P，[PeX] 行=0 旗标定格口径）。
- **DW-03 臂 2 双 MiniPeer 载体**：isSeed = st.has ⊇ covered 的分类要求对端位图确定性——LtPeer（libtorrent）的位图/HAVE 处理时序不受控，改双 MiniPeer（seed=HaveAll、leech=HaveNone+HAVE(0) 部分位图）后 [DHT] 行 1/1 确定性落地。eye 类 fixture 必须显式 have_all=False，否则 HaveAll 默认使 [DHT] Seeds 计数 +1（实测 (2,1) 假红形态）。
- **任务完成页签漂移**：无全局限速时 2MiB 级任务秒级完成并移「已完成」页签——观察类断言（T 窗口/计数轮询）前必须 select_task_by_needle 重选（其内部含页签切换），且配置全局限速（32 KiB/s）保持群组稳定是观察窗标配。
- **executor 重启与假红族**：本会话 executor 两次重启（600s 上限截断）——重启后先 `bin/swarm status` 核会话、pkill 残留 ezr/tracker、再按 plan.md 续做；QA_ONLY 分批补跑缺块，不整块重跑。
- **判据方向性先核协议锚，勿从实现臂抄判据**：spec 判据行若从实现观察直接转写，会把实现 bug 三层固化（EF-04①「choke 后在飞逐个收 Reject」把 ezr 收 choke 臂外发未经请求 reject 的方向 bug 同时固化进实现/runner/规格——runner 臂轮按旧判据建臂、审计轮才靠 lt 双函数锚揭穿）。修订/新建协议类判据前先核协议双向语义（谁发给谁）：BEP-6/lt 双函数锚 = on_choke 接收侧 + send_choke 发送侧分开读，三层（spec/runner/实现）方向一致后才承载；「runner 已 P」不等于「判据方向正确」——runner 只是实现的镜子。
- **BEP-6/lt 2.1.3 规格裁决锚全集（specifier 20261222-4 引用）**：①on_choke fast 对端零动作（bt_peer_connection.cpp:824 区，仅非 fast 对端本地假拒清下载队列）；②send_choke 拒绝入站待决、allowed fast 除外（peer_connection.cpp:3856 区）——choker 义务面 BEP-6 MUST，ezr spawn-and-forget 无入站待决队列故结构缺席（登记未来可选）；③被 choke 时仅从 allowed fast 集拣选（request_blocks.cpp fast_mask 区）+ choked∧集非空仍 request（torrent.cpp:5298）——allowed-fast-while-choked 判据保留的锚；④未请求 piece = unwanted_block_alert 信息性 + add_redundant_bytes 不断连（peer_connection.cpp:2915 区），而 BEP-6 原文「MUST close」——宽容裁定属对 BEP-6 文本的既登记偏离（与 D130④ 同型）；⑤BEP-42：enforce_node_id=false 默认（dht_settings.hpp:95）但 lt 自身 id 外部地址已知时按 BEP-42 派生（node.cpp calculate_node_id→generate_id）——「同源」判断必须分 enforce 侧/派生侧两面。
- **dry-check findings 对账判据**：修订判据行后 findings 数可双向漂移（16-bep10-fast 基线 24 → 修订后 13 收敛，措辞更独特使近重复群组减少）——对账判据 = 零新增 finding（新条目逐条核对高置信度项）而非数值恒等，数值减少是合法改善非异常；基线对照须与实验同语境（同工具版本同 feature 全文）。
