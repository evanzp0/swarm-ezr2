# 测试经验

## fixture 与夹具纪律

- **门控与中性应答**：fixture 门控面 = ?speed（每连接限速，聚合速率 = rate×min(并发,块数)，给时序窗算账按聚合口径）、?stall_ms/stall_from/stall_until、per-(path,?w=) 请求序号 + fail/slow 三族窗口、speed2（慢窗外速率）、访问日志（--log 落 JSONL：ts/method/path/range——分配顺序的无侵入外部真值源）；日志行序≠序号序（并发写乱序），按序号断言只能经参数预判。假 peer 消息循环用中性应答：只对关心的请求响应，其余 `Ok(_) => {}` 吞掉、仅 Err 退出——`_ => return` 兜底会因 BT 握手后本端必然发 bitfield 陷入「退避重连→再退出」死循环。门控桩可造静默窗（先回 200 头、体静默 N 秒使 toast 成为窗内唯一事件，仅首连门控 AtomicBool swap）。
- **发送端保活与夹具不吞发送端**：watch/channel 发送端必须保活到断言之后——`let (deps, _stop_tx)` 下划线前缀绑定（`let _ =` 立即 drop → changed() 返 Err → worker 无声中止下载）；生产路径 stop_tx 持活到任务收尾，夹具同构。worker 级测试的目标文件先预建（OpenOptions write+create + set_len 先于 spawn），漏建被 ENOENT 有界重试窗演成 fatal 假象；产物探针随修复删除。
- **无退出条件线程不 join**：`while let Ok(v) = rx.recv()` 等通道关闭的 drain 线程在 handle 仍持活时 join 永不返回——外层 timeout 截停、以窗口内统计为证据；入站 seeder 服务循环不随 BtDone 退出，join 用有界超时、超时路径=正常服务中。单测隔离绿而全量大面积超时，排查顺序 = 测试实例泄漏的无退出条件服务线程 → 全局环境变量 → 端口冲突；修法 = try_recv 返 Disconnected 即 return + 空闲降频（250ms/活跃 10ms），make_app_in 显式关 DHT/LSD 不让真实服务线程进单测进程。
- **种子状态避开后台自动化**：demo sim 首 tick 收割 seed_left=0（做种 fixture 给正 seed_left）；预置状态 ≠ 开机后状态——Failed 按重试上限自动重试获槽、Verifying 校验完回流、Queued 瓜分任何释放槽，恢复臂竞争者必须物理删除（暂停释放的槽即时被瓜分，暂停 N 个 ≠ 净腾 N 槽）；新 fixture 落地 = rg 全部 verify_*.py 的删除/恢复臂复核槽位腾挪算术。做种任务在「已完成」页签：修改对话框链路测试先切页签；选任务用 select_task_by_needle（含页签切换）。
- **BT seeder fixture 字节纪律**：握手恰 68B = 1+19+8+20+20、peer_id 恰 20B——字节数错使对端 read_exact(68) 吞下一帧首字节 → 流错位/「消息超长」/静默假死（无长度校验无报错）；变长字段用常量或长度断言钉住。握手后先发 bitfield（msg 5）再 unchoke——漏 bitfield 使 st.has 空、refill 过滤后空集、永不发 Request。手工帧长度前缀 = 帧体全字节（id 与 ext_id 都计入），测试帧一律 encode_msg 构造；「连接建立了但零流量」先数握手帧字节数再查 bitfield 缺失。
- **多 seeder/多 fixture 纪律**：每实例互异 peer_id（同 peer_id 被「单 peer 单连接」去重臂断开 + tracker 重加候选 = 拨号死循环）；0.0.0.0 绑定测多连接（127.0.0.1 listener 不接 127.0.0.2 目的连接）；黑名单按 IP 去重（manual+auto 共存断言分 127.0.0.1/127.0.0.2 两 IP）；同机同端口单播「最后绑定者得」→ fixture 发送用常驻独立 TX socket + 候选触发帧走多播绕开歧义。
- **HTTP stub 纪律**：先读完请求头再响应（write-before-read 是协议级违约，负载下协议态错乱 →「unexpected message」假 FAIL，「压力敏感」只是表层）；读请求循环读到 \r\n\r\n；头名 to_ascii_lowercase；206 必带 Content-Range（缺 → probe total 落 Content-Length 静默从头重下，测试假绿没测续传；Range 回显进 Content-Range 时 start 必须=请求 from）；Range-aware（CR 起点=请求起点、含覆叠 from-64）；并发≥2 桩逐连接线程/任务（单线程 accept 饿死多 worker → preempt 抖动）；引擎级限速 seeder 用 handle.set_upload_limit（session 级 settings 不生效）。
- **tokio 陷阱族**：tokio::fs::File 写后即读必须 flush（poll_write 拷入内部缓冲即返 Ok，写完马上读/校验/发完成事件的路径全要显式 flush）；select! 禁放非取消安全读循环（read_exact 部分消费被取消丢字节 → 帧错位——同一条流的读循环绝不进 select!，reader/writer 读写分离）；evt 通道容量 256 是测试死线（轮询循环必须 try_recv 排水，否则 send().await 满阻塞引擎整体冻结）；std mpsc Receiver 非 future（timeout 组合子不可用，try_recv+sleep 轮询）；tokio::spawn 借用参数必 'static；tokio Instant 与 std Instant 不可互赋；夹具引入 tokio 资源后非 async 测试翻 #[tokio::test]；跨 runtime 桥接 = spawn_blocking recv + blocking_send 转发；无 recv 循环的 socket try_send_to 恒 WouldBlock（先 spawn recv 任务 + yield 让渡一拍）。
- **测试环境隔离**：每用例 temp_dir+pid 独立目录（默认下载目录是共享状态陷阱：sidecar 残留 → 断点恢复 → 200 桩「未支持 Range」假失败）；同 torrent 多臂用例逐臂独立 EZR_HOME（infohash 全局判重 + 单例锁按 home 隔离），判重面用查询参数差异化。独立探针脚本 EzrApp 构造必须在 env.write_config 之后（构造在前 = 默认配置运行，DHT/announce 链路假象；判法 = 对话框「保存到」预填读默认路径）；临时插桩经「feature 门控 + 文件落盘」而非 eprintln（PTY 会把 stderr 混进画面污染 pyte）。
- **校验/采信类测试的负路径设计**：校验类「坏数据」必须相对元数据——meta 从原始数据生成、盘上写损坏字节（同源即假绿）；「重启采信/免重下」类修复把重下路径依赖（seeder/peer/tracker 数据源）全部撤走，让错误实现饿死在等待里而非靠另一条路径凑出同一可观察结果。seeder 侧 ezr 做种夹具唯一路径 = 添加任务→退出→registry state 改 Seeding→重启（restore 声明做种臂是唯一「盘上数据直通做种」管道；fresh add 走空集不校验；payload 先落保存目录语义位置）。ezr↔ezr 做种 e2e 可零外部客户端复现（registry 补 downloaded=total + 删 sidecar → 重启 recheck）。
- **「没发过某请求」类断言**：wire 级断言 = 假 peer 收集 (index,begin) 到共享 BTreeSet，断言放在任务完成之后（不用时间窗内轮询——无法证明「将来也不会发」）；partial 形成无确定性信号 → 用「假 peer 已服务」信号 + settle 再触发，断言本身即竞态探测器。引擎级 e2e 三件套：fake tracker interval=1、seeder loop-accept + Arc<AtomicUsize> 计数（连接数是唯一外部可观察量）、异步命令发完轮询等落位（20ms 步进+截止）不立即断言；「暂停→继续仍拒绝」用同一 Arc 二次 spawn(run) 模拟续跑。封禁类夹具等 Unchoke 陷阱 = 引擎对同一连接只发一次 Unchoke——首个 Unchoke 后立即发齐全部违规帧。
- **先证 fixture 后疑引擎**：引擎停滞时先做「隔离对话测试」锁 fixture 语义（直连发请求断言响应），再查引擎接线；裸 socket 探针把「对端不回话」拆成「格式拒收/静默丢弃/逻辑不满足」三态逐帧 dump。探针插桩纪律：改前 cp 备份、panic! 携带诊断载荷、跑完还原 + git diff 零残留；spy 引擎 = from_sender(spy_tx) 替换 app.engine 逐条 timeout(recv) 收 Cmd Debug 串。cargo test 捕获 stderr：PASS 测试的 eprintln 不可见——`-- --nocapture`，「探针没打印」≠「代码没执行」。
- **参数语义守恒的 helper 提取**：从多个相似 setup 提取 helper 逐字段核对「哪些值各站不同」——同值不同义必须拆参数（file_len ≠ downloaded，合并单参数即静默变质）；等待循环提取不得引入「超时即 panic」（原语义静默落穿由站点 assert 给诊断）；mock fixture 单源收敛（fill 传闭包防第三份拷贝；响应构造区强提取引参数链膨胀——不强行提取）；新增强化测试同样过 DRY（测试克隆也计数）。
- **对话框预填清场**：清场必须自适应判空不可假设预填长度（长度随工作区路径深变化）——单字节退格×N 一轮 → 读屏判空 → 未空再来一轮（同时规避 PTY \x7f 连发投递上限）；逐键连发会拉长对话框停留时间放大竞态（一次写整段+单 pump）；预填字段断言按尾部可见段（超宽左截断 `…`+尾部）；自写添加流程必须清保存目录预填（残留拼接 → 任务落错目录 → 「60s 未达」假失败）。
- **字段交互测试口径**：容量封顶数字字段「满容量末尾键入 = clear+insert、中位不动、非数字拒收」三臂齐测；限速规范化三件套 = insert 后全缓冲 canonical 化 + 完成态对续入单位字符吸收 + 退格不回写规范化；multiline 接缝光标改「行中插入」后依赖「退格连发清空」的 PTY 脚本先 End 归位缓冲末尾再退格；set_text 预填光标落缓冲首后显式 cursor_end()/focus_field 再退格。导航 API 语义以源码为准：bt_list_move 是相对增量非绝对行号（夹具换算 delta，每步操作后跟状态断言锁树态）；添加对话框树导航前 Tab×2 入树列表，bt_toggle_cursor 是开关不是「勾上」。
- **结构性夹具约束**：嵌套结构构造器一层一职责（键包装与叶子内容不混一个函数）；手写 bencode 改 BValue/dict() 构造（32B 二进制绝不出现在手写 ASCII 字面量）；BT 夹具文件路径与 metainfo 解析产物同构（多文件 = name/… 前缀，盘上写什么与 file_abs_path 拼接逐字节对齐）；pad 测试 piece_len > 块长才显形；「解析器拒绝 X」时夹具绕开严格入口（v2 层缺失经宽松模式/info dict 直喂）；缓存型调度器夹具显式喂满缓存依赖；多文件 piece 数学按 piece_length 跨文件边界推演；多文件 metainfo + 盘上只写选中段 + 零 peer tracker = 断点采信类确定性夹具。小文件秒传类断言等终态、观察中间态须门控拉长（stub 文件 ≥ 2^k×min_split 才切分出并发）。
- **JsonL/状态机 fixture 形态**：假服务端形态参数化优于复制 spawn（FakeMode 枚举 + drop_after 首连挂断 ordinal 判定——一 spawn 闭环）；假 socks5/中继「转发一包→等一回复」串行窗会吞后续帧——多包测试 echo 侧补驱动或 select 双向泵（按可解帧/不可解帧分派转发并记录时刻）；激活态等待走状态快照轮询而非往隧道塞探针包。引擎可达性前提：「假 peer 只服务单一指定块」会死锁——serve 集 = 全块减目标 piece（目标永不完整=确定性断言），「假 peer 部分服务」必须保证目标块之前的请求链被喂饱。
- **测试属性翻转与迁移**：断言面翻转向前兼容零回退（旧行为用显式参数关闭可复现而非删除）；常量改判时测试名同步改判（防旧名误导）；跨套件基建复用最小改动面 = 直接 import 既有套件模块级常量/函数（比上提 harness 小一个量级）；Dialog 字面量 → testutil 收编逐字段等价口径（工厂默认与测试口径不同的字段必须显式覆写；差集 ≤2 个语义字段才值得收编）；夹具 DRY 两通道 = 跨模块升 testutil 共享、跨树测试助手门面 re-export（cfg(test) pub(crate) use，零产品 API 增量）。
- **gen 剥头副本（include!）**：cargo fmt 不覆盖 include! 的 tests/gen/*.rs，双侧手改必漂——按剥头变换机械重生成，diff 预验零差异后复跑；凡改 product fn 签名先 grep tests/gen/ 剥头副本面（含 type 别名两行）；「产品源码动了先跑 gen_fixture 对比测试」是收尾纪律；#[path] 内联产品模块的集成目标编译时 cfg(test) 激活——产品单测在集成目标内重复运行，新增集成目标计数含重复面，按每目标实测不按自测数推断。
- **#[path]/include! 测试基建坑**：#[path] 在内联 mod 里相对基目录会追一层 mod 名目录；凡 #[path] 引 src/model 或 config 的测试根都要有 crate::bt 可达（垫片根挂最小 bt 垫片），漏挂=E0433；pub(super) 引擎内部件的加固测试只能挂同文件 #[cfg(test)] 兄弟模块（tests/ 集成触不到；私有 use 的类型不随 glob 再导出须显式 import）；cfg(test) re-export 的 #[allow(unused_imports)] 删前先 rg include! 树调用面；headless 键路由测试须手动发布渲染层契约字段（无渲染帧时 wrap_rows 全段、方向键原地不动假失败）；cargo check --all-targets 过 ≠ 全绿（include 型测试编译上下文不同）。

## 断言与观察锚

- **TestBackend 双形态**：to_string() 压缩宽字跳格（contains 文本断言用）；裸 buffer 直读适合几何/单格断言但宽字第二半格返回空格（跨宽字子串只能走 to_string）；buffer cell 下标 = 显示列，join 成串后 find 下标 ≠ cell 下标——几何断言一律 (x,y) 直读。宽字残影：对话框 y 平移后标题与底层宽字行重叠时 buffer 内两套宽字逐格交错（to_string 与直读都交错）——contains 断言不可靠，改 ASCII 连续子串锚或邻域探针；根因 = ratatui diff 对空符号跳过回写、后端缓冲残留前帧。
- **pyte 口径**：宽字符占位格双形态——data=='' 跳过得逻辑行（子串断言用）、补空格得显示行（快照/列位用），单一形态两用必错；screen.display 塌缩宽字少一列，列位敏感检查不可用；宽字右半胞 data 为空串，`cell in "↑↓"` 因 `"" in "↑↓" == True` 误命中——用 `==` 精确比较；显示行 CJK 带字间空格（标题行不按连续 CJK 匹配）；超宽字段做「…头截断」——全路径 contains 必败，锚可见尾部两段或改落盘证据；缓冲含跨边界宽字时 display 抛 IndexError；pyte 对 VS15 截断绘制 chunk——相关断言走 raw 尾流（剥 ANSI + rfind）或直读字节；CONT 占宽字右半格的过滤空间 ≠ 原始网格列（框定位与行切片统一 raw_rows）。
- **归一化口径与行断言纪律**：ratatui Buffer 占位格符号 = 空格（非空串），逐格 join 后 CJK 子串断言先 replace(' ','')——与 pyte data=='' 两库两口径不互搬；整屏行非行尾——禁 endswith，用正则取值；跨行拼接陷阱：列表与详情同行拼接，子串须确认跨面板无歧义或左段切分；「行内百分号 token 列表精确相等」：contains("100.0%") 与 "0.0%" 互污染——split_whitespace 收集 ends_with('%') 成 Vec 再 assert_eq。
- **不钉具体数值**：Instant 不可注入 → 回拨字段（last_speed_tick -= 2s）再调 tick；tick 类逻辑直调 + 合成 dt（dt 被 clamp 且随机器抖动），主 tick 接线另立独立回归锁；EMA/显示档位断言 seed 取档位中段值 + push ≥60 次；「下轮 Ns」类解析位数 ≥3 + 's' 收尾；「接线缺失」类缺口：直调私有函数的测试防不住漏挂回归——必须有一条走 app.tick() 全链路接线测试 + assert_no_cmd 锁「未归零不发命令/归零不重复触发」。
- **结构不变式替代具体值/分布**：rarest-first + jitter 使「队首 piece」每次不同——顺序无关断言：断言计数不变量（在飞 distinct piece 数 = ceil(管线深度÷每片块数)、每片申领块数相等、存在 piece 申领为 0）、piece 粒度步进集合 + Σ 守恒 + 目录行==任务行；E2E 不赌随机分布，算法级乱序判别下沉确定性产品单测；进度条类守卫 = 内容断言 + 预算断言（spans 宽度恒等式）+ 窄宽度参数化。
- **状态存在性断言以被测时刻真实集合形状为前提**：暂停快照块形状由 worker 写入位置决定（对齐分段每 worker 跨块 → 全触碰）——先在暂停采样点记录 untouched 集合再断言；不能用上一版渲染缺陷当期望值；「勾选前后读数不变」判别窗先暂停冻结 piece 集（BtProgress 停发、on_bt_stopped 同帧一致 → 取消勾选后逐行严格相等）。
- **瞬态锚迁移到长驻可观察物**：「等待中」窗口可 <100ms（授槽 tick 对齐）天然竞态——改锚 ≈4s toast/终态行/fixture 访问日志/页签计数；回环亚秒下载「下载中」为亚帧瞬态 → 锚「已完成 (N)」页签计数 + 终文件落定；秒传小文件「下载中」一闪而过——小文件用例一律等终态；转场后先 pump(0.4~0.5) 再注入按键；断言「中间态恰好发生过一次」先量窗口宽 vs 轮询粒度，量不过换单调计数器锚；断言「跨过耗尽时点后的稳态」而非瞬时 dip（dip 窗微秒级，100ms tick 不可观测——对修复后代码必假红）。
- **完成判定禁文件存在/大小**：set_len 稀疏预分配使文件即刻存在且名义尺寸满额——「文件存在≠补下完成」；等待类门控与断言一律字节级比对（轮询条件 == 期望字节/内容模式）；确定性内容用 fill(pos) 模式（跨服务器实例续传成立）。
- **竞速面三律**：断言两可观察物有先后依赖时 break 条件等齐全部条件（`if banned && saw_toast` 才 break）；事件节流后小负载进度断言等到「完成后的 tick 必发」的事件再退（e2e 只锚设计保证：tick 必发 + 完成事件必达，节流时序归纯函数单测）；RST 异步回达类计时断言改有界重试窗（≤2s@10ms 持续写直到首次报错）；慢门控事件窗按「限速值×最大 chunk」预算（回环缓冲聚合使 chunk 可到百 KB 级）+ 总 deadline 兜底；限速下限断言 ≥ 理论时长×0.85；周期 flush 类固定睡眠单读改轮询（sleep 上限 ≈ 周期×10 倍余量）；BT announce 落账 ~2s 用带泵轮询窗不即时断言。
- **哨兵选型**：性质验证（可确定性保证：鸽笼式——块数>并发数 ⟹ 必存在跨块租约）与事件观测（依赖时序窗：50ms 采样抓不到越界帧）分开——不变式断言本体保持逐帧全检；计数快照 vs 时间窗：被测相与基线相时间尺度可比用计数快照，悬殊时时间窗可用；时序归约替代窗口竞速：~1 tick 窗不 wait_for 竞速——改断言事件顺序或同帧断言满载不变式（递补会破坏满载）；多臂 toast 先臂遮蔽——先等前置状态到位再断言专用臂。
- **toast 3s 单槽与顶替竞速**：完成 toast 会被后续 toast 顶替（并发同刻完成可见窗 ~0.2s）——toast 观测与落盘 wait_file_size 双臂锚定；跨用例段 toast 断言前 wait_gone（stale toast 假阳性）；reload/完成 toast 单槽竞态——reload 断言锚无完成事件的观察窗；demo toast 验证逐帧捕获（末帧假阴性——事件 toast 会被覆盖，每次 feed 后立即断言）。
- **断言 needle 三陷阱**：页签标签子串陷阱——「正在下载」不含「下载中」，「已完成 (0)」恒在场（完成判定用 toast 或页签计数防 contains 假阳性）；pyte 头截断用 endswith；行值提取截到对话框右边框防右栏串扰；描述形态全角括号用半角判定恒假——用不含括号的子串；全角闭括号经编辑通道落盘成半角的字节级终审；fmt_size 输出带十进制空格——正则逐 token 捕获，先打印一帧真实屏文本核对精确形态再写正则。
- **全屏渲染断言防透出污染**：弹窗 Clear 只覆盖自身矩形，同屏行外列仍显示底层内容——contains 型全屏断言被底层假红/假绿；处置 = 锚弹窗内独有字符串定位行号后按行区间断言、排他性断言限定目标窗口区域、分隔线用 matches('─').count() 区分通栏线与边框残段；进度条几何用「仅渲染目标浮层」的定向渲染取行；「其余行不受影响」类检查先 scroll_until 回目标锚再断言（添加任务 set_filter 跳转会拉走视口）。
- **自校准几何断言**：渲染后从 dlg_field_rects 反查聚焦行 rect 再断言光标/点击位（勿硬编码整屏坐标——居中取整一变全崩）；弹窗滚动条先 `--nocapture` 打印整列 hit 表再落断言（thumb/轨道是派生几何，凭直觉写坐标必错；夹具漏设 max_scroll 字段被钳制静默归 0——先查夹具再疑产品）；视口吸附注意 follow：focus_field 置 follow=true 后首帧吸附到光标末行——断言前先 scroll_to(0)+重绘归零；「边缘空操作不回拽视口」用滚离态构造，且必须同时断 follow 布尔与 view 数值；断言失败先核 UI 结构事实 vs 现行规格焦点表（套件内嵌旧焦点链/旧几何 = 套件面欠账非产品回归）。
- **PTY 注入按键族**：方向键必须发转义序列 \x1b[A/B/D/C（send_key("Right") 会把 R-i-g-h-t 五字符当字面文本注入撞快捷键——「上一步生效、下一步回初始态」先疑字面字符撞快捷键）；退格 = 真写 \x7f；\x7f 连发有投递上限（大量丢失残留字符——FAIL 消息携带残留字符即铁证）；Alt+Enter 单次写 \x1b\r（拆两次=Esc+Enter 关框；PTY 下 Alt+Enter 不被 crossterm 解析为换行是测试环境限制——真终端可用即环境限制非产品缺陷，两者皆不可达才是缺陷）；鼠标点击成对事件（部分交互只认 release——mclick 后必跟 mup 同坐标）；SGR 点击后 pointer 停位落 [✗] 热区呈红+粗是 hover 渲染非按压粘滞；mwu/mwd 的 SGR 参数是「列:行」别写反。
- **滚动与连发**：按住箭头的连发步数不确定（1~3 行不等）——先把视口锚定到已知位置再做单步断言，比稳定性不比绝对位置；PTY 任务列表选中的扫描必须双向（删除序列后光标常落在已删项原位——单向只 ↓ 永不收敛假 FAIL）；goto 键盘扫描双向；demo 模拟任务每 tick 刷速度/进度污染全屏 diff——画面签名只裁对话框盒区域或先等状态条过期；demo capture 的 j 是列表滚动不是选中。
- **poll-until-state 再取样**：演示链状态推进的断言一律 poll-until-state（send 等待累积+PTY 处理延迟使会话起点相对脚本计时漂移 ≥1s——禁「sleep N 秒后直接断言」的绝对时刻取样）；wait_file_size 必须传 app= 带泵（阻塞轮询塞满输出缓冲使被测程序停摆——deadline 类断言超时先查轮询是否带泵）；pty 驱动 TUI 的等待循环必须持续 pump（无人读 pty → 内核缓冲写满 → draw 阻塞即整个 TUI 冻结）；PTY 探针先探后写：双轮独立探针捕获 fixture 稳态值钉死稳态、时间推进值用结构断言、强断言落全块可见的小 fixture、窗口化大任务只有结构断言可承载；列表增项使旧键序漂移——重建前先探针重验行位。
- **e2e 时序预算**：e2e 多任务编排的夹具体量/速度按「降速沙箱 setup 耗时」预算而非正常机速（3MB@100KB/s=30s < 六次对话框添加 setup 窗 → 持有者提前完成、排队判据失真）；大任务完成时点须预算出用例序列（完成迁移污染列表锚；门控速度按每连接限速×并发数折算）；16KB 级续传测试全速 loopback 微秒级完成、100ms tick 一次不触发——slow 桩 + progress_tick_ms 调小使下载跨越 ≥3 tick 断言确定化；头部「并发 N」观测窗 = 首块传输时长（文件变大不等于窗口变大——单连接钉 + stall_ms 钉探测连接体延迟才构成零速窗；BT 零速任务构造 = tracker 指死端口）。
- **显示通道伪象与文件真值**：工具回读文本吞 `[h`/`[m` 序列（`[http]` 显示为 ttp]）是显示通道改写，磁盘字节往往完好——判真值用字节计数/chr(91) 探针/hexdump/python repr，凡「两工具输出矛盾」「cargo check 全绿与语法错误矛盾」先字节级终裁再动手；据显示「修文件」必引入真损坏；子串替换禁用于含尾包含关系文本——整行锚定或 Edit 工具；验证探针本身也踩子串陷阱（count('ttp]')==0 会误判合法 [http]——用负向前瞻）。
- **注册表/JSON 断言**：save_json_atomic 走 to_string_pretty（键值带空格）——字面 contains 按实际序列化形态写；断言 sidecar 内容逐字段核对防结构漂移静默破坏续传；私有字段构造走 serde_json::from_str（derive Deserialize 不受字段私有影响）；读盘断言用 std::fs::read 而非句柄 read_to_end（写后句柄 seek 停在 EOF 读回恒空）；「未落盘」断言注意句柄打开即 set_len 预分配（断言内容全零而非文件为空）；demo 交互测试选任务走 filtered() 视图（selected 是过滤后下标 ≠ tasks 下标，用 task_id 回查再断言）。
- **立即退出/重启类观察窗**：kill -9 哨兵恢复序列的断言窗口——waitpid+close 时序不 pump，RESTORE_SEQUENCE 随 master close 丢弃——自驱 pump 循环等 reap（exit_code 就位）再读 raw_text；全流 raw tail 含启动时开启序列——「无残影」断言锚 kill 后新增尾流段（base 长度切片）；「q 退出乱码」复现 oracle 用回显数而非退出后 FIONREAD（slave 最后 fd 关闭时内核冲刷输入队列——bash 必须当会话首进程）；pyte 渲染后再搜中文 needle（ratatui 逐 cell 绘制 SGR 穿插字间，原始字节流连续中文未必存在）；V6ONLY 类拒绝断言用内核确定性（connect_timeout 断言 Err）不用 accept 超时窗（负断言+超时=慢且 flake）。

## flake 与假失败判别

- **三证判别法（双测试二进制并发跑的假 FAIL 判据）**：仅此一例 FAIL + 失败用例单测复跑绿 + 全套件单跑绿 → 环境性假 FAIL，修正结果不追产品根因，不放宽断言只登记；重跑一律一条命令只带一个 --test；根因 = 并发二进制/重构建刚结束的机器负载升高拉宽真实网络栈时序，任务在固定观察窗内走入失败路径——与分块验收块首竞态同族。判别前先把用例单独跑绿 + 确认改动无接触面再下「非回归」结论；连续复跑仍红优先怀疑环境负载而非代码。
- **负载敏感家族登记**：已知家族（conns_match_quota/engine_conns_quota、pause_persists_partial 假 peer 15s 窗、periodic_flush HTTP 206 滴流、socks5_non_connect_command_replies_07（探针 read_exact 负载下吃 ECONNRESET）、ezr-fixture stall_ms_delays_body_after_headers（stall 窗供数时序，重负载后单跑/全套复跑即绿）、reconfigure_task_limit_slows_within_burst_window（在途缓冲字节随负载放大）、graceful_close_fin、mutation mut_norange≈13%/批、stall_ms_delays_body_after_headers）——后续整账偶发先按三证判别法处置，复验沿例无需重查接触面；失败形态与改动方向相反（少连接非多连接）是「非回归」佐证；负载敏感 e2e 三连判据 = 单跑绿 + 全量复跑绿 + 探针帧模式取证定性根因后撤探针。
- **HEAD worktree 对照**：`git worktree add /tmp/<name> HEAD` + 独立 target 构建 + 同一 runner 单用例直调；`worktree remove --force` 必须在主仓库目录执行；worktree 内 harness 的 EZR_BIN 相对路径自解析。基线同败 = 环境预存非回归（比 stash 快且不动工作区）；stash 前后同语境对照亦有效（基线 release 构建 + 失败名单逐项对照——名单完全一致即零新增）；集成套件既有失败按族归因登记 handoff 不顺手越权修复；A/B 归因先锁 runner 与 binary 组合矩阵（「旧 runner+新二进制」失败易误读为产品回归）。
- **事件探针归因**：「间歇性环境 FAIL」在归因环境前先用事件探针抓全程事件流——单事件 + 死寂形态直指任务早夭而非调度延迟；「压力敏感」表层下常是 stub write-before-read 协议违约；e2e 间歇失败诊断三件套 = monkeypatch 禁清理保现场 + tee 录像（全量累积快照去重按事件首次出现）+ pump 录像存活性时间线（直接回答 app 是否死亡）。
- **盘满连坐分账（StorageFull）**：testenv tmp 目录创建遇盘满即 panic（Os code 28），表现为大批无关键测试齐红——先看 panic 消息再归因；ENOSPC 下 mini tracker 写日志静默崩死 → 「tracker 提前退出」announce 间歇失效（判别三步：①df ②探针 config-first 顺序 ③才怀疑产品；手动 announce 阳性对照是 tracker 存活最快判据）；环境性 FAIL 先读快照任务详情「失败」行再谈断言。
- **环境限制 vs 产品缺陷**：PTY 不可达 + 真终端可用 = 环境限制（变通测法绕开，产品不动）；两者皆不可达 = 产品缺陷；「PTY 测试失败」单独不构成缺陷结论，需真终端对照。
- **fixture 自身缺陷先排除**：S 登记「不可驱动」结论前先做布尔互证（连入即封 + 名单落盘 = 帧错位铁证）——RawPeer 三处帧格式 bug（peer_id 21B/bitfield 伪长度前缀/坏块应答少一参数）使「choke 不获 unchoke」误诊；leech 模式必须是合规请求方（请求未宣告 piece 累计 3 命中 invalid request 封禁是既定反探测语义）；bad_piece 模式补发 UNCHOKE（对端不 unchoke 我方则永不请求）。
- **proptest 种子敏感与属性归因**：新增/删除测试改变进程内 RNG 流，命中此前从未抽到的极端输入——f64 守恒类断言写相对容差（|a+b−c| ≤ |c|×1e-9），复跑 3 次稳定绿；属性红 ≠ 产品回归，先归因断言侧：shrink 最小失败输入直接指认过界断言，先读实现源码核对真实契约再改断言；属性测试会中签「全量绿探不到的臂」——实现+守卫层+单测三方对读定属性过宽，最小修复拆臂；proptest-regressions 回归文件常驻守卫不删；「上轮 clippy 0」复核必须在本沙箱重跑（nightly 同版本不同 commit 引入新 lint）。
- **TDD 红灯归因两步分账**：红灯→绿灯经历夹具修正与行为修复两步时，真正的行为红灯文本与夹具修正后的红灯文本不同（断言链后移）——panic 文本逐行比对；恢复测与守卫测必须配对（恢复测防「误 Fatal」、守卫测防「有界重试吞掉永久错误」，缺一即测试网有洞）。
- **插桩负载 flake 验证链**：①受控复现 → ②确定性红证明机制存在 → ③结构加固（拉长观测窗/门控静默窗而非放宽断言）→ ④常规三连绿 + ⑤插桩全量复跑绿；单跑恒绿 + 批次偶发假红的 flake，隔离三连不能证伪，必须复现一次红。
- **单测直调服务内部的运行时盲区**：凡有 spawn 服务主循环的模块至少一条「真启动句柄 + 真等帧」单测——直调 on_packet/tick 纯函数时主循环自身缺陷全部不可见。

## 验证与对账口径

- **挂载收编对账**：产品源 cfg(test) 测试被挂载同源文件的集成套件各自重复运行——对账按「每套件实测差值」登记（增量分布合法，勿套公式）；#[path] 双载体传导对账公式 = 集成差值 ÷ bin 差值 = 携带目标数；同子树内测试 fn 从 A 文件搬到 B 文件套件计数不变；bin 内 #[path] 挂载使新测试双计（净增按唯一测试数计）；集成测试目标名以 tests/ 文件名为准；每轮新测试数在写测试时按模块记账，跑全量后先对账再报数。
- **三账对账口径**：集成总账 = ezr 包全部 test result 行求和（主 bin + g_* 集成套件 + fixture/mkt/proxy 单测），分项和 = 台账总数自洽为判据；crate 侧测试经 -p libtorrent 独立跑不入该账；测试目标口径先分清（全目标 = 4 bin + 12 集成，3 工具 bin 不入基线）；总账对 ≠ 分项对——分项数字必须能从逐目标日志复算；收尾提交后受影响目标复跑再收尾。
- **中断恢复 mtime 时序校验法**：产物文件 mtime vs 验证日志时间戳——源文件 mtime 晚于验证时刻 → 该验证作废重跑；会话中断后「最后一条日志」≠「当前代码状态」——恢复会话先复跑失败目标再收尾，不以 plan 勾选为准；中断后重验先跑过滤运行（`cargo test property_tests::` 一命令同时拿属性独立报告 + 全目标编译通行证——`0 passed; N filtered out` 的 N 即各目标测试总数）。
- **新旧二进制同工况对照**：速度/行为优化的证据链要有「同 harness 同参数新旧对照」：备份改动文件 → checkout 还原旧实现 → 独立 target-dir 构建 → 跑同一基准 → 恢复重编；工作树含未提交改动时不要 git stash 卷走 harness 配套改动（只 checkout 明确列出的文件）。
- **默认开关翻转轮全量实跑**：mode-flip（默认 scheduler 改道类）必须全量实跑集成套件而非子集——「上轮账全绿」只对其实跑过的子集有效。
- **规格/载体改判的测试翻转面**：先 rg 全部以「旧行为可观察物」为断言的测试，按「该场景在新规格下属哪一臂」逐个改写；旧口径测试按名翻转而非删除；翻转时先问「这条测试守的是哪个不变式」——不变式仍成立的换数据、不成立的才翻转断言；突变体守卫断言方向随行为翻转、守卫点本身不变；废弃类口径变更三件套 = ①rg 全 src 找旧形态引用 ②proptest 生成器枚举表与派生断言同翻 ③CLI 路径实机探针；退役键/退役显示 runner 翻转面 = 拒绝行改判 + 退役键正探针 + 退役展示断言翻转；载体改判（toast→错误窗口）翻转面含正断言迁移 + 「toast 为空」用 assert_ne（同轮早前成功 toast 仍在槽位）+ 对话框保持打开断言；变异测试随宿主代码退役；只写不读字段的守护测试随守护对象退役。
- **runner/QA 套件同步面**：交互类需求落地必须把 QA runner 入口/文案锚点一并过一遍（只改产品与 feature 不改 runner = 全套件假红掩盖真回归）；钦定模板文本改版三处同步 = 起点锚版本号 + len(body) 断言数字 + 键行抽验清单；帮助/模板「行数+计数」断言群（lines().count/取值范围 matches/拒绝启动 matches/End 钳制值）是模板与 help 修订必查翻转面（漏一处 = 单跑绿全量红）；焦点环插入五表同步 = 渲染 indices/nfocus/Enter 分发/Char 分发/路由单测焦点常量；enter 路由钮位臂漏移 = 双缺陷互消假绿——契约单测锁死钮位；UI label 改名四面 = 渲染 label/帮助文案/PTY 切片端点按显示宽重算/文档与守卫消息；几何数字必须 rg 旧值直搜；滚动收集步数与内容行数上涨同步核对；列宽改版轮同步核对 demo/verify 脚本视口可见性断言（查找锚选列起点不受视口宽影响的列）。
- **write_config 键路径迁移**：runner 写配置顶层平铺在三大表重构后全部变「未知键静默忽略」——机械规则 = 标量键写入 = 对应表头行 + 键值行（同一表段内多键合并）；改配置解析语义时 grep 全部 tests/ 的 from_toml 裸键形态；runner 断言滞后于规格修订是 QA 全量实跑高发假红——FAIL 先查现行 spec 三层再查 runner，修复 = runner 对齐现行口径 + doc 行注记不动产品；qa doc 用例行「操作」字段 = 规格示例表值镜像；runner 探测形态漂移以现行 feature 原文为权威；Examples 表行退役 = 整行删除 + 撤销痕写进注释（Gherkin 要求 row 列数 = header 列数）；过时 PTY 验证脚本处置 = 断言适配 + 操作序列根因重构，不是删除（先查其承载的独立回归价值）。
- **APS dry-check 基线对比**：改 feature 前后各跑 parser+dry-checker，并以 `git show HEAD:` 原文跑基线 findings 对照——修订零新增 findings 才算干净；findings 数可双向漂移——对账判据 = 零新增而非数值恒等；基线对照须同语境；near-duplicate/possible-synonym 属中文分词假阳性（顾问性），high 置信 duplicate-in-scenario 与 placeholder-variant 才是必改项；两步流水线 = gherkin-parser 产 IR 后才能 dry-checker（直接喂 feature 原文报错）；新文件无 HEAD 基线时以既有同风格 feature 的 findings 类型分布为对照；gherkin-official 官方解析器只作方言预检（不识别项目 6 空格续行方言）。
- **同形全查与登记闭环**：移交待批清单是移交视角最小集，接手角色必须按同一退役/漂移形态 grep 全量扫描（完备性判据 = 形态学全查而非移交清单照抄）；登记类注记不是终态——裁决后必须回填结案；同形扫描后按「语义 vs 标签」分层；仅语义零变更、观察载体对齐的修订不递增版本号。
- **测试搬移与基建施工**：Rust 顶层项切分坑族 = 括号计数被字符串内花括号破坏、跨行属性骗过启发式——可靠做法行边界法（顶层项永远顶格，剪取区间 = [首个属性行, 下一个顶格行)；迁移完立即 cargo check 兜底勿攒批）；剪切必须含属性块 + 签名整行；allow 抑制器两段取证法 = ①移除全部 allow 编译取警告清单 ②逐项以编译错误现场终审——终态三分类：全仓零引用删 / 仅 cfg(test) 引用换 #[cfg(test)] / 契约面 allow 承重保留；写-only 死状态删除面 = 字段+构造+事件载体链一次清。
- **计数类登记以源码实测为准**：demo 帮助行数/条目数/列宽合计等计数类登记直接以源码常量或运行时实测回填（同步轮顺序 = 先实测 → 再写 docs/README → 断言钉同一实测值）；档案里的历史计数一律先实测再对账不沿用档案值。

## 工具口径（llvm-cov·CRAP·mutants·APS）

- **llvm-cov 直采管线**（cargo-llvm-cov 不可信时）：rustup component add llvm-tools-preview（组件登记 installed 但 llvm-profdata 缺失时重装整个工具链）→ `RUSTFLAGS="-C instrument-coverage" cargo test --bin ezr --no-run --target-dir <独立目录>` → LLVM_PROFILE_FILE=<dir>/%p-%m.profraw 直跑测试二进制 → llvm-profdata merge -sparse → llvm-cov export --format=lcov → SF 段级过滤（按行 grep -v SF 会破坏 lcov 段结构——过滤必须按 `SF..end_of_record` 段级；SF 路径含子目录，匹配串别写 /src/trackpool.rs 永假）→ crap_calc.py <lcov...> <src_root>（argv 契约：必须带 src_root 尾参否则静默 ZeroDivision）；过滤 = 保留项目 src 域 + 排除 /src/tests/ 与 property_tests.rs（不过滤 registry ACT 虚高）；cargo-llvm-cov 自动模式三坑 = 多个 --test 目标产出相同 lcov、profraw 跨调用累积、OUT_DIR 二进制被后续调用清理；全目标单调用超时限 → 逐目标 --output-path 各产 lcov + 合并脚本同行取 max（mangled 符号名跨编译单元不同，FN 按 (start,name) 不去重不影响行级 cov）。
- **cargo-llvm-cov 0.9.x 旗标语义漂移**：`--no-run` 已改报告模式语义（与 `--no-report` 互斥报错；无 profraw 时报 failed to merge profile data）——旧「--no-report 构建跑测 + 双 --no-run --lcov 出报告」分段配方在该版本全部失效，改走直采管线（RUSTFLAGS 手工管线上条）或按当版 --help 重核旗标组合；nightly 新布局测试二进制落 `build/<crate>/<hash>/out/`。
- **crap_calc.py 自身零路径过滤（过滤是调用方职责）**：src_root 尾参只参与默认路径构造，不过滤 SF——未段级过滤的 lcov 把 registry 依赖全量算成 0 覆盖（ACTIONABLE 数千、行覆盖 35% 假象）。调用前先段级过滤（保留项目 src 域 + 排除 tests/与 property_tests），过滤后行覆盖才是项目口径。
- **CRAP 对账的口径差异登记法**：插桩目标集与上游不一致（上游全量目标并集 vs 本轮 bin+crate 双目标）时，行覆盖与 ACTIONABLE 计数必然虚高（g_live 等目标覆盖的 e2e 臂显 cov=0）——对账以 **REG(cov=1) 锚恒等**（覆盖率满格的高 comp 函数集，双目标插桩下稳定复现）+ 逐函数 CRAP 锚为准，口径差异与虚增归因如实登记，不把本轮口径数字冒充基线口径。
- **llvm-cov 陷阱续**：profraw 组合矩阵污染——旧二进制计数与新二进制按函数名哈希碰撞合并 → 「已覆盖臂显示未覆盖」假缺口（复采前必须清空 profraw 目录）；cargo-llvm-cov --no-report 分段后删二进制再 report → 删档二进制计数静默丢失（report 前重跑被删目标再 report 或不删二进制）；instrument-coverage 手工管线的测试二进制在 LLVM_PROFILE_FILE 未覆盖路径会在 cwd 撒 default_*.profraw——交付前 pristine diff 先清理；llvm-cov 行覆盖随 nightly build 漂移（LF 插桩行数随 rustc coverage mapping 微版本 ±4.4%）不可跨 build 对账——CRAP 回归判定锚 = ACTIONABLE_COUNT 与具体函数 CRAP 锚恒等，行覆盖仅在口径注记登记；每函数多实例化行取无泛型后缀的主实例（泛型变体 100% 是噪声）。
- **幻影未覆盖行**：if-let 臂体为单条赋值/表达式时臂的收尾 `}` 行 DA=0 恒报未覆盖（臂实测已执行）；普通 if 块收尾同幻影——判据 = 行文本恰为 } 且向上 5 行内存在已覆盖的块开启行 → 幻影不计入真实缺口，不为凑 cov=1.0 硬造测试。
- **CRAP 受限近似口径**：lcov FN 起始行分域 + 闭包 FN 并入外层（闭包不得切分外层区间——否则大分发表被切碎 comp 假低值）；comp = 语法决策点计数+1（crap_calc.py 权威口径：正则 \b(if|while|for|match|loop)\b 关键词逐个计数 + 字面 &&、||、? 三类符号逐个计数——match 臂不另计但 match 关键词计 1，? 运算符计 1；跨轮只在同口径内对比）；cov = span 内 DA 行命中比（分母只计 DA 行）；CRAP = comp²(1−cov)³+comp，actionable = CRAP>6；CRAP ≥ comp 数学下界——comp>6 补覆盖永远到不了 6，必经行为保持拆分降 comp；零发现结论先跑阳性对照再采信；多目标 lcov 并集会把行清单膨胀——登记口径 = bin 单目标全量无 skip（对账必须不带 skip）；FN 分段级漂移可使 actionable ±N 而覆盖率无回归——「行覆盖 + 分包 actionable」双指标并读；tokio spawn 的 webrtc 任务覆盖竞速使同二进制两遍行数不同——对账用行覆盖恒等 + 稳定函数锚恒等。
- **cargo-mutants 契约**：--in-place 与 -j 互斥（单 worker 稳态；并行走树副本模式 + 持久 scratch 副本删 tests/）；CARGO_TEST_ARGS/-- 直接追加到 cargo test；-F 即 --re 的短形（`-F --re` 会把 --re 当参数值报错）；-f 路径基准 = 工作区根（-p libtorrent 时须 libtorrent/src/x.rs 前缀，包内相对路径静默 0 命中 exit 0 无告警）；--build-timeout 默认低于单文件重建时间 → 每突变体 SIGKILL 误分类 unviable（-t 下限 ≥150）；--baseline skip 时无法实测基线耗时自动按慢基线抬升——显式 -t 封顶或带基线跑；MUT_TIMEOUT 必须大于「被杀突变体失败测试烧内部超时」最坏耗时（timeout 与套件裸耗时可比时判定不可信必须放大窗口重跑）；轻面下 timeout 且日志有 running for over 60 seconds 才是真挂起；j=2 + 共享 CARGO_TARGET_DIR = 跨 worker 二进制路径碰撞污染（提速杠杆仅 j=1 安全）；revert 以原始 mtime 还源文件 → cargo 被指纹判新鲜跳过重编（跨调用前 touch 被测文件）；fn 体替换突变体台账定位 = 体首行——对位前 --list 校准；无断点续跑（同 -o 目录重跑从头重测，分段必须单段完整收场）；CARGO_TARGET_DIR env 注入共享依赖缓存可 ~2× 提速（SIGTERM 会污染指纹——中断恢复 rm -rf 冷重建）。
- **mutants 滤选与账目**：窄滤选下其余杀手测试不参战 → 同点位老突变体假 MISSED（换宽滤选重跑即转 caught；分滤选两段跑的并集为权威账）；滤选串按全路径子串匹配（面收窄系统性制造假 MISSED）；面耗时画像：inline 面 0.3-2s / ui:: 族 25-50s / supervisor::tests ~95s——大文件先 inline 磨面幸存者再升宽面（快面幸存体不可直接入账必须宽面确认）；--iterate 只跳 caught/unviable，missed/timeout 每轮全量重跑；-E 行粒度陷阱：同行未判位点一并被排除，滚动 -E 磨完必须跑无 -E 收敛轮复收权威账；caught/missed/timeout.txt 每轮重写（中途查 missed 立刻抄录；收尾跑一次全 keep 正则 -F 复收）；文件级账目 = 各阶段 -o 目录并集 + previously_caught.txt 跨轮累积（被 timeout 杀死的调用其 caught 不入账——以「全清单 − previously_caught」重算 pending 再 -F 定向收编）；存活体跨 pass 按「最新判定」取值；runner 标签不可信——账目复算以 exit 码 + 日志尾部证据改判（真 unviable 判据 = 日志尾部 could not compile；日志头部 file lock 是并发噪音）；盘满的 unviable 误报（手工 cargo check 同突变编译通过——查编译日志归因）；等价候选的账面 caught 须 solo 定向复跑定性；杀灭证据闭环 = known-answer 探针 + 哨兵 worker 证明上游如实采信判定；杀灭用例必须先手推 mutant 路径终值再落断言；一测一靶 + 测试名前缀 = 批量归因；窄面过滤器杀灭位点落邻接模块测试是常态；未覆盖臂挖掘靠变异实证不靠猜测；追加式加固测试的收敛捷径 = 测试只追加文件尾 → 突变体位置零位移 --list 计数恒等 → 既有判定保持有效仅需定向复验幸存体；矩形命中边界杀手三形态 = ①谓词 <→<= 恰在界+1 ②双臂同终态以第三状态分离 ③几何巧合换测试几何破巧合；杀手选位 = 杀 ||→&& 时两操作数一真一假；体替换/删除突变须正证据（「无事件」负断言对体替换恒绿）；unviable 人工补证 = scratch 副本 sed 删臂 + cargo check（全臂发散型编译错报 E0599 于远离变异位点的使用点——看到远处报错先看类型流）；双向杀灭 = 正例得 Some + 反例得 None 一测双杀。
- **等价类高频模式库**（每条附失效条件，登记入 filter/账目）：常量退化（乘除恒等）、mod-2 环同余、双层卫语句嵌套冗余、死函数/死返回值、死差异累加（+=0）、防御性条件（状态机不变量使门冗余）、零债务哨兵、空交集加零、f64 阈值恒等（2+2≡2*2）、位域不相交恒等（|→^）、短路卫语句第二臂兜底、游标取模溢出（%→+）、防御性钳制（可 pub 字段直构越界态杀灭）、窗口收敛单调性死分支、parse 失败收敛（||→&& 不可分）、通配臂显式值恒等兜底、镜像等价（产品对输入值泛化无锚可杀）；诚实分类三分 = 等价 / 覆盖缺口（登记失效条件与回补触发，不冒充等价）/ 待复验；等价论证逐格登记 class/justification/invalidation；可见性受限存活体在不放宽产品可见性前提下 = 真存活登记 + 精确杀灭配方（唯一 host 名防静态缓存串扰 + 候选集含不可达/可达混合 + 胜者重排双锚）。
- **APS 软 Gherkin 四件套**（会话级资产，按契约重建）：schema.py（base IR → closed-singleton 域表，键 <stem>|<sidx>|<rowidx>|<col>，双向结构守卫：IR 格缺域=infra、域格缺 IR=infra 防行删除静默存活）→ runtime.py（逐格查域表：缺条目=infra、域外=killed、全域内=survived；exit 0/1/2 = survived/killed/infra；崩溃路径必须 fail-loud 到 infra——python 未捕获异常默认 exit 1 与 killed 同码会假绿）→ generator.py（<ir> <dir> 两参；slug = 全路径转连字符；feature_path 必须与 --feature 一致否则 implementation_hash 落 unknown 复用漂移）→ adapter.py（NDJSON 持久 worker：job → resp；差分定位单格、多格=infrastructure_error；outcome→test_failure=killed/test_success=survived/infrastructure_error=error）→ drive.py（parse→schema→generator→runtime 基线自检→mutator --level soft --equivalence-filter --json --runner-worker）；APS_FEATURE_PATH 由 drive 注入、经 ProcessBuilder env 继承传 adapter（忘设 = 全部 infra=fail-loud 正确行为）；mutator JSON summary 键大驼峰嵌 summary 对象（直接顶层解析得全 null）；runner-worker 命令经空白切分 argv 不经 shell（/bin/false 探针不读 stdin = 全部 infrastructure_error；bb 子命令必须 APS 目录内调用 + 探针 stdin=DEVNULL）；bb 阻断期 Go 版兜底（逐值恒等互证，filter 条目两版通用）；closed-singleton 语义下 Survived 恒 0，「等价」面由 equivalence-filter 文件承载（过滤发生在执行前不进 total）；复用判据 = feature_path 逐字 + scenario_hash + filter hash + 存档 Survived=0 + mutation_count 可复算；强制全量重跑 = drive.py --strip-stamps（剥离后 parser IR 逐字节恒等自证为剥离安全证据）再跑；跑完 git checkout -- project/features/ 恢复字节原样（stamp/manifest 回写是工具自管理行为）；stamp 的 feature_path 为生成时沙箱绝对路径跨沙箱必失配 → 哨兵探针呈全量执行形态（复用验证须同路径重建 work-dir）；IR examples 双形态（block rows-form 判据 isinstance(ex[0].get("rows"), list)——普通列名恰为 "rows" 会误触发启发式）；退役占位场景（无步骤无示例）是合法 IR 形态；执行数>0 且 = 突变体覆盖执行行数再采信 verdict（展开器只认一种形态 → 0 执行全部假存活）；QA 用例 id 两族形态正则 [A-Z0-9]{2}（纯 [A-Z]{2} 漏 phase-01 全部行）；行内复核第二道防线 = 受影响行全部格复检域内（域外格 = job 损坏 infra 不给假存活）；mutation_count = executable = summary.Total。
- **注记级修订的结构中性核验**：注记/立项注回填类改动 = 改前改后双跑 parser + dry-checker——最强证据是 dry JSON 逐字节一致（findings 数与内容均不变，步文本注记尾不在任何 finding 成员内），IR diff 恰为预期注记文本一处即证零结构漂移；findings 数一致但 dry JSON 出现内容差异时逐条核对（near-duplicate/possible-synonym 成员文本参与步文本改动须重审语义相似度面）。
- **APS 产品面与校准**：双层统一 = handler 分支先过 schema 封闭校验——防线落点必须在「所有执行路径的公共上游」（只在通用分支实现 handler 绕过 = closed 格 dither 直落 handler 假阳性幸存）；schema 格缺省 closed = 该格原值单元素集（任何突变即域外）；产品面锚六类 = ①跨格锚 ②步骤文本字面锚（突变后该行不存在）③config 越界拒启动锚 ④输入过滤锚 ⑤产品固定产物锚 ⑥fixture 块数截断锚；QA 蓝图口径（suite_*.py 已验证用例）是产品面 handler 权威来源；QA 已按规程 S 删除的用例走 SkipExecution 不虚报 killed；CLI 探针必须 PTY 起动（非 PTY 直跑 TUI 初始化 ENXIO exit 1 → 「期望报错」锚对任意值恒真假阴性）；校准三探针缺一不可 = ①真实 adapter 单 feature 探针验全链守恒 ②双格差异直调 adapter ③哨兵必答成功 worker → survived + mutator exit 1；批量 verdict 采信前先过 known-answer 探针族 + features 副本校准跑；判据校准法 = bb 内直调私有判定函数逐条件打印，比读码猜快一个量级。
- **PMD CPD**：CPD 报告无克隆 ID、位置即身份，删行必然平移行号——A/B 恒等判法 = 按 (行数,tokens,双文件,双行号) 形状四元组集合差归因后再谈增减（会话内有删行时逐位置 diff 不可用）；strip_prefix 必须与 PMD 实际输出绝对路径根逐字对齐（相对前缀静默不截取——对账脚本先用已知组验证截取非空）；双扫描口径 = git archive HEAD 提取删除前源码态同参数对照；组数对扫描范围极度敏感——对账必须同范围同旗标（`pmd cpd --dir project/ezr --language rust --minimum-tokens 70`）；多测试区形态 = 同文件多个 #[cfg(test)] mod 收集全部 tstart 划界（只取首个把中段测试区大克隆误判为产品侧）；阳性对照先行（同内容双 .rs 稳定命中；<70 token 小对照不命中属正常）；EXIT=4=有克隆、0=无克隆（经管道 tail 时 $? 是 tail 的——直跑或 PIPESTATUS）；CPD 轮内 delta 精确归因 = stash 双扫（stash 改动文件 → 前置态扫描 → pop → 同口径复扫，两数之差即本轮净增量；登记基线可能是更早轮口径，先实测前置态勿拿登记数硬凑）。
- **proptest 宏与域纪律**：prop_assert_eq! 按值取参（移动语义 E0382）——借用形态或先借用断言后消费断言排序；断言消息内联捕获 {var} 全系编译失败——一律显式位置参数；TestCaseError::fail 在属性体内 return 须包 Err(...)；helper fn 内使用须返回 Result、调用点加 ?、早退分支显式 return Ok(())；fmt→parse 往返属性域限 f64 整数精确带 2^53（固定值单测绿 ≠ 全域属性成立）；any::<SocketAddr>() 生成带 scope_id 的 v6 地址——wire 编解码往返必假红，prop_map 去 scope 或按去 scope 值比较；既有属性生成器域越界会以偶发形态潜伏多轮；属性域按属性语义选不按工具选（strip-identity 排除 VS15、幂等全域——一族两属性两种域）；判定表全域属性模板 = 逐臂语义 oracle + 结构断言 + 计数恒等式锁分类完备性；覆盖类断言只对「零损耗」函数成立；状态机属性用「手写 op 序列折叠」而非 prop::state_machine；独立 oracle 的预处理必须与被测函数逐项同口径（先审计函数体再逐项复刻）；跨模块属性测试可达性选 fn 门面而非类型门面；属性缺口定位法 = grep 属性清单中被测函数名；paused-time 确定性断言替代毫秒窗口：#[tokio::test(start_paused = true)] + advance() + Waker::noop() 手工 poll（cap 边界类必须先 advance 越过 cap 再 poll；refund 不 notify 在途 waiter——退款语义测试一律「refund 后再 acquire」形态）；timeout 类突变体确定性杀灭模板 = tokio::time::timeout(2s, acquire(N)).await.expect；合成闭包单测配方 = 计数型探测（AtomicU32 计数 + Fault 注入）不必起真服务器；属性测试独立命令与计数口径 = cargo test --bin ezr -- property_tests（对账公式只计单测，属性增量单独报数）；proptest 以 dev-dependency 进 crate 不进发布物。

## 长测试执行纪律

- **前台分块 + 落盘轮询**：沙箱后台进程随 Bash 调用结束被回收（setsid/nohup 皆不保）——构建/测试一律前台 timeout 分块 + 增量缓存续跑；测试输出落盘文件再 rg（管道 tail 在 timeout 截断下丢输出；度量脚本被管道下游 SIGPIPE 杀死在 json.dump 前 → 摘要是新值而落盘 json 是旧值极难察觉——度量脚本一律 `> 文件` 纯落盘再读）；大目标多轮迭代只认 *-final.log 与复跑实测。
- **timeout 贴边判据**：deadline/timeout 与被测最坏耗时贴边时判定不可信——放大窗口重跑；长 deadline 预算按最坏路径（探测阶梯立即+1+2+4+8s ≈15s → 新套件写此类用例 deadline ≥40s）；「5s 级 deadline 不测带退避的行为」（退避 5s×2^fails，断开重连 e2e 至少 ~12s，deadline 30s）。
- **QA_ONLY 分批**：前台 600s 上限的标准形态——分批前先数注册用例全集（rg '@self.case'）防漏跑；harness 级 QA_ONLY=完整用例号（传裸数字过滤器全不命中 → 零用例静默通过 EXIT 0 P=0——先验首段 P>0 再续跑勿把空跑当绿）；套件级 QA_TP_ONLY/_case_NN 双机制并存；分段日志分落独立文件防互覆；单调用装不下时外部驱动 import 套件类只调 _case_NN 补跑尾部与整跑日志拼对账。
- **磁盘预算与 fingerprint 翻转**：满载跑 12 套件必爆盘（每测试二进制 ~200MB×12）——CARGO_PROFILE_TEST_DEBUG=0（二进制 ~25MB，断言与运行时行为不变）+ CARGO_INCREMENTAL=0；编译 --no-run 分块、运行逐二进制前台只取 test result 行；集成测试二进制落 target/debug/build/<pkg>/<hash>/out（两层通配删除已完成目标 out 目录，删后必 du/df 复核；bash 层级 glob 少一层静默删不到东西）；爆盘先删可再生大头（incremental 2.6-3.2G 纯死重）；cp -a 项目树显式排除 target/；cargo fingerprint 翻转放大链 = 中途切换 CARGO_PROFILE_DEV_STRIP=symbols → 全依赖重编 ~1G+ → 9.9G 盘爆——全程单一口径开工定死；strip 侧半成品有可用二进制先 stat 时间戳核「晚于最后源码编辑」再挪用。
- **构建新鲜度三查**：cargo test --bins/--all-targets 只构建测试 harness 不刷新 target/debug/ezr——产品源码修改后跑 PTY 套件前必须 cargo build 显式刷新（否则「修复未生效」假象）；clippy --all-targets 是测试目标编译断裂第一道网（必须先于 test 跑）；cargo test --lib 报 no library targets（bin-only）；--test 多值混跑遇无测试目标整体 exit 1——逐目标跑各自收数；release/demo verify 脚本改源码后必须重建 release 再跑（stale 二进制 90%+ 假失败面）；大编辑后核 Compiling 行（测试断言与旧实现语义一致而新测试应红未红 = 先查编译新鲜度）；MultiEdit 部分应用非原子——每步编辑后 grep 核状态再续。
- **编译与测试分开限时**：大 crate 增量编译 60-90s，杀掉编译后再跑反复触发重编——build --tests 单独跑一次，测试运行与编译分开限时。
- **复位与进程判别**：网关取消调用 ≠ 测试进程死亡（timeout 包装的 cargo test 可能继续跑完——先 pgrep 探针 + 日志尾部核对，进程在则继续轮询采信落盘结果）；executor 重启后先核会话状态 + pkill 残留 ezr/tracker + 按 plan 续做 + QA_ONLY 补跑缺块不整块重跑；「每里程碑 git commit + complete 后归档同步」纪律（沙箱重置全部未提交改动一次丢失）。
- **卫生与收尾**：fmt/clippy 必须在全部代码改动之后终跑（QA 探针钩子也是产品源码内插桩，一视同仁）；lint 警告清零按 target 面分账（--all-targets 口径下各 target 测试面独立报账——修一处 ≠ 清零；unused 类是死代码免费信号先查死因再删）；清理临时目录前先 cd 出去（rm -rf 自己的 cwd 杀死 Bash 工具后续 spawn——恢复须经另一会话 mkdir → cd 回 → 再清理）；探针/插桩用完即删（rg 终审零残留）；演示/验证脚本陈旧化先跑复现失败面再对照源码逐项对齐，勿凭脚本失败信息猜口径。

## 协议级测试锚

- **函数级引用纪律**：notes 条目引用外部锚必须给函数级引用（双方向函数同看即秒判）——只有结论无锚的错误会被 fixtures/测试/notes 三层固化放大（fixture 注入响应 nodes 线序错被解析为垃圾节点，按 XOR 距离呈现 ~50% 概率抖动）；自洽往返单测判别不了线序错误（encode/parse 同错即自洽）——金样锚必须取自外部参考实现的函数级引用；「规格钉死与参考实现相反」的处置 = 实现按参考锚翻正 + runner 判据按实现承载改写 + 规格文本修订登记移交。
- **BEP-6 choke/reject 方向与 fast_mask**：reject_request 只能由 choker 回给它收到的 request（参考实现 send_choke：写 choke 后逐 reject 入站待决并排除 accept_fast；on_choke：被 choke 一侧零外发仅对非 fast 对端本地假定拒绝）——ezr 无 per-request reaper，被 choke 臂保留 inflight 会卡请求窗口（本地清空 = 非 fast 臂语义）；fast_mask：choked 时 bits = allowed_fast ∩ 对端 bitfield、拣选整体（含 endgame）走该掩码；门 = peer_is_interesting（choked ∧ allowed_fast 空 → return）；AllowedFast 先于 bitfield/HAVE_ALL 到达时必须由后续 bitfield/HAVE_ALL 臂补触发；incoming_allowed_fast 在「对端持有 ∧ 本端需要」时直接触发；未请求 piece = 信息性告警 + 冗余字节计数不断连（BEP-6 原文 MUST close 属既登记偏离）；allowed_fast_set cap = min(10, n_pieces)——载荷 ≤10 片时集覆盖全部 piece，「unchoke 后恢复常规拣选」判据不可满足（恢复臂要求 n_pieces > 10）；Have 臂语义双面：st.has 无条件登记、order.peer_gained 才按 covers 过滤——断言「has 含未覆盖 piece + avail 不含」两段缺一不可。
- **判据方向性先核协议锚**：spec 判据行若从实现观察直接转写会把实现 bug 三层固化进实现/runner/规格——修订/新建协议类判据前先核协议双向语义（谁发给谁）：发送侧/接收侧函数分开读，三层方向一致后才承载；「runner 已 P」≠判据方向正确（runner 只是实现的镜子）。
- **holepunch 定长分型**：rendezvous/connect 载荷 = 2+addr+2（v4 8B/v6 20B，无 err 字段），仅 failed 追加 u32 错误码；parse 按容忍语义（读足 msg_type+addr_type+端点即成义；error 缺 4B 码必拒）；引入者择优三态测法 = ①候选带 0x08 旗标+连接后收 Rendezvous 且「能力相同未引入」连接零消息 ②tracker 来源无旗标不发 ③引入集合清空不发且不回退。
- **定长协议帧按字段和复核**：RFC 6886 map 请求 10B 响应才 16B——定长二进制协议先列表逐字段算和再定数组长度；测试的逐字节期望值是最便宜的正确性锚。
- **peer wire 通用帧长上限**：参考实现无通用帧长上限（仅 piece > block_size → packet_too_large + PEX 500KB 专属）——64KiB 上限会误断超大种子 bitfield（>524288 piece），放宽 1MiB；DoS 面仍是长度前置检查后的有界分配。
- **DHT 线序与键域**：BEP-5/32 wire 序 = id(20B)+addr（v4 6B/v6 18B，id 在前——lt write_nodes_entry/read_node_endpoint 双函数同序）；v6 条目混入 v4 字段破坏 26B 对齐；want（n4/n6）逐所请族回键、无 want 仅回查询到达协议族键；mini DHT 节点 id 必须 20 字节（parse 对非 20 字节直接丢弃响应——截断不补齐是静默黑洞，「有查询无候选拨号」根因）。
- **BEP-10/9 扩展帧三段式**：extended wire = [len=2+payload][20][ext_id][payload]；扩展消息家族 id = 0x14（漏被双客户端断连）；扩展握手 ext_id=0（0 号保留给握手非 20）；BEP-9 元数据请求/回复用「对端声明的 ut_metadata id」——请求发对端声明 id、回复按己方声明 id（方向相反极易写反）；握手 reserved 第 5 字节 0x10 声明 BEP-10（byte4 是错位）、fast 位 byte7=0x04、DHT byte7=0x01；出连升级链用双监听+记录数组测（单监听无法区分「hash 选错」与「声明位漏置」）；e2e 挂死先在 reader 层放 frame-prefix/frame-head 探针看线上字节——五个失败表象全是 fixture 字节错位引擎无辜；同进程双端 read_msg 探针共用文件时按「conn-connected 前后+帧长特征」区分归属勿按时间戳猜；元数据会话 fixture 四件 = metadata-only peer 与真 seeder 分离 / size_only 模式撑长稳观察窗 / pex 注入目标设为唯一供数据 peer / 稳态断言 ≥2min 观察窗。
- **v2/layer 锚**：「多 piece 文件缺 piece layers」被 .torrent 严格 parse 拒绝——测「解析器拒绝 X」时夹具绕开严格入口（magnet 无根字典经宽松模式才允许 verify=None）；hash fetch e2e 的 seeder fixture 同时服务数据面（Request→Block）与哈希面（HashRequest→Hashes 层切片 index×32 偏移）——先做隔离对话测试锁 fixture 语义。
- **金样向量与金样字节**：协议金样以协议原文为准（BEP-6 allowed fast 附录 = ip 80.4.4.200 + 0xaa×20 + sz=1313 → k=7 [1059,431,808,1217,287,376,1188]——sz=9 是讹传）；金样字节断言防帧函数重写回归（新帧函数必须与旧函数字节恒等含端口——缺端口缺陷在 tracker 层 txid 假错处当场现形）；clippy/KRPC 错误码等语义消费以协议枚举为锚。
- **传输细节锚**：libtorrent close_redundant_connections 默认 true——seed↔seed 冗余连接被 LT 端关闭（做种 x1 跌 0 → 无限做种假死，LtPeer extra_settings=False 修复；LT 断连与做种退出规则评估 tick 的竞速 ~85% 胜率）；LtPeer 构造参数 upload_limit 经 settings["upload_rate_limit"] 不生效、handle.set_upload_limit 才生效；同 peer_id 单连接去重是并发双行硬约束（混跑「TCP+WebRTC 两行」用能力分化双 seeder——A 只 ["tcp"] B 只 ["webrtc"]）；对端进程退出无 SCTP SHUTDOWN——死连经空闲驱逐（默认 60s）或 keep-alive（90s）发送失败兜底消失，「断开后行应消失」等待窗 ≥120s；uTP 包数断言随包尺寸几何迁移（探测包 mid(1010)/常规 floor(548)，先心算 flush 序列再钉数字）；cwnd 收缩断言锚「触发重传的那一轮」pre/post（慢启动跨多轮比较被中间增长吞掉收缩信号）；快重传是重发不移出 outbuf（包保留至被 ack）；SACK 链路用 decode_packet_full 提取位图直调 process_ack（经 on_packet 喂 ack 丢 sack 参数 = 「实现了却不生效」假红）；跨层参数的测试必须走带参入口；handshake 里的隐式采样污染延迟基线断言（时间戳回声先计入账本、ring idx 被握手消耗）；回绕域时间戳用 wrapping_sub 构造样本（直接给「常识合理」的小时戳撞上已建立的小基线永不触发）；Nagle 首个欠尺寸不扣留（只有后续 flush 的欠尺寸才扣留）。
- **协议解析锚**：compact peer 列表 v4/v6 按键域分流（added 恒 6B、added6 恒 18B——长度猜测在 18%6==0 数学冲突下必然误拆）；as_chunks::<N>().0 不含余块（余块并入最后 chunk 须用 slice::chunks(N)）；reqwest 发小写头名（桩 strip_prefix 大小写敏感匹配必漏——一律 to_ascii_lowercase 后剥前缀）；reqwest 0.12 错误分类不可伪造 → loopback 实测锚定（Error 无公开构造器：头解析错归 Request 类、body 读错包 Decode；is_connect/is_redirect/is_timeout 环回可构造）；BT 判重按来源路径归一（同 infohash 不同路径可并存——多相位复用同 URL 的用例全族查询参数差异化）；peer_connection_protocol ["webrtc"] 臂下无跨协议回退与 TCP-only seeder 永远握手失败——BT e2e 下载流程用 ["tcp"] 臂；默认双值不含 utp——旗标臂须显式 ["tcp","utp"]。
- **BEP-42**：enforce_node_id=false 默认但参考实现自身 id 外部地址已知时按 BEP-42 派生（node.cpp calculate_node_id）——「同源」判断必须分 enforce 侧/派生侧两面。

## hardender 加固测试写法三条（20261224）

- **对话框方向键测试先设 text_w**：Multiline 默认 wrap=true、text_w=0（视觉行=1 列），up()/down() 只动视觉行不动逻辑行 row——arrow 断言前必须 `trackers.text_w = 100`（或按 UI 渲染宽度）。
- **断言前置状态要有判别力**：set_text 落点 = row 0 + cursor_home；若随后 focus_field（to_last）再 set_text，则 Home 断言恒真杀不了 `==→!=` 类突变体。顺序纪律：先 populate（set_text）再 focus_field，再驱动按键。multiline 内层 insert_at_cursor 不滤控制字符，但 insert_str（paste 路径）滤——控制字符测试走 insert_char 路径有效，断言用 trim_lines/lines.len() 而非被净化的中间值。
- **突变体判别断言须双向**：`==→!=` 类突变只被「正例触发正确分支」杀灭（如 Add+焦点0 Backspace 必触发 conns 同步=8），「负例不触发」断言（非 Add 不同步）对条件翻转突变无判别力（翻转后负例仍不触发正例路径）。每个守卫条件补一正一负两例。

## 变异加固与 CRAP/DRY 锚（20261224-3 追加）

- **杀手测试双载体一轮收编进程级漏点**：bin 单元面（proxy_tests）不覆盖 main/run_proxy 族 → 漏点全聚进程入口；处置 = 单元测试（可捕获行为：ProxyLog 落盘 JSONL 断言、纯函数 auth_pair 四臂断言）+ 集成探针（spawn 真实二进制：socks5 问候应答字节 [5,0x02]、TLS 握手 NoVerifier+5s 快败超时、守卫缺凭证 exit(2)），`--cargo-arg=--bin X --cargo-arg=--test Y` 双载体一轮全收编。判据锚：非法请求回 400 文本（"HTTP/1.1 400"）保证探针字节断言鲁棒。
- **filter_lcov.py 硬编码 keep_prefixes 是断言几何**：SF 路径 = 构建路径形态（符号链接仓经 rustc 解析）。CRAP 直采管线必须经物理路径构建（本项目 = /home/z/my-project/swarm-ezr2/...），否则段级过滤空集、lcov 全弃。锚 = REG(cov=1) 38 恒等（bin 单目标直采、427s 插桩套件全程 570s 窗内）。
- **PMD CPD 锚漂移实证**：交接登记锚 107 与实测前置态 109（--dir src/ 口径）不符——§93「先实测前置态勿拿登记数硬凑」再证；全 crate 扫描（含 tests/+libtorrent）= 475 组、src-only = 109 组，组数对范围极度敏感；本轮 stash 双扫 109→109 形状四元组集合差 0（加固测试零克隆净增）。
- **软 Gherkin 四件套重建实录**：schema.py（域表 <stem>|sidx|ridx|col）+ runtime.py（exit 0/1/2=survived/killed/infra，双向结构守卫）+ generator.py（自包含 entry.py 嵌域表 + metadata 全路径 slugify + implementation_hash=entry 内容哈希）+ adapter.py（NDJSON 持久 worker：差分定位单格、多格/结构异常=infrastructure_error、entry exit→outcome）+ drive.py（parse→schema→generator→基线自检→mutator --level soft --equivalence-filter --json --runner-worker）。复用哨兵先单 feature 探针（SkippedScenarios>0 即复用生效）；27 feature 守恒：exec 409 + reuse 1000 = stamp 1409 逐字恒等、Survived=0/Errors=0；跑完 git checkout -- project/features/。xargs 传参必须绝对路径（bb 在 APS 仓 cwd 解析相对路径必失败）。

## hardender 滤选面·账本恢复·杀手配方（20261226-2 追加）

- **滤选面必须先直跑核命中数再进变异**：face 是测试全路径子串，mod 名非 `tests` 时约定名落空 = 整文件全 MISSED 假象（本轮四连实例：cli_add_tests / clipboard_tests / overlay_key_nav_tests / stop_tok_tests）。开工前 `cargo test --bin ezr "<face>"` 看 `N passed / M filtered out`，N=0 即面错；判据 = 基线日志的测试数必须与真实面命中一致。
- **stdout-only 行为的杀手测试 = 子进程探针**：写 stdout 无进程内捕获通道（libtest capture 不可读）——父测试 `Command::new(current_exe).args(["<唯一子测试名子串>", "--nocapture"]).output()` 起自身二进制跑单点子测试，断言子进程 stdout 含期望字节；突变体杀灭机制 = 子测试输出随突变体变化/消失。子测试名用唯一子串免 --exact 全路径。
- **SIGTERM 账本轮转丢失的确定性恢复**：-o 目录 txt 每次调用重写 + .old 只留上一轮 → 中断块判定散佚，只能从 chunk 日志 stdout MISSED 行 + previously_caught 并集 + 当轮直接观察重建（对账 = judged-all 全名并集差集找缺口）；缺口点用「预置 -E 新账本」（seeded judged-all = 已知判定并集，runner 的 -E 自动排除已知点）续扫，残点用**单点 -F 一次一判**（每点独立 cargo-mutants 调用、干净退出、即时抄录 verdict，绝不依赖跨调用 txt 持久化）。
- **共享 mutants-target 的真实树复核必须换默认 target**：mutants-target 里陈旧/突变二进制按指纹碰撞复用进直跑 → 干净树测试假 FAIL（§87 复发实证：mut_stop_tok 直跑 FAILED 而真实树默认 target 全绿）。真实树验证与变异运行分 target 口径。
- **TestBackend 缓冲区级断言先去空格归一化**：buffer cell 的宽字符续位是空格 cell，row_strings 拼出「【 全 局 】」而 Display 跳过续位——同一渲染两形态；行位/间距类断言一律 `row.replace(' ', "")` 后匹配，否则锚点永不命中（假 FAIL 浪费一轮杀手验证）。
- **零面积守卫的 ||→&& 不是等价**：守卫后渲染 Rect 恒 height=1，`inner.height==0 && width>0` 单零分支下突变体把内容画上边框行（可观察）——伪等价候选必须为杀灭配方找极小端几何（如 24×2 终端）实证，探针 rc 对比后再定等价或补测试；本轮 about.rs 26:25 实证推翻伪等价并收编 caught。
- **PMD CPD 默认输出是文本形态非 CSV**：每组以 `Found a N line (M tokens) duplication` 开头——组计数 = `grep -c '^Found a'`，形状四元组 = (行数, tokens, (line,file) 排序元组)；按 csv.reader 数行会虚增 17 倍。本轮 src-only 双扫 110→110 净增 0。
- **软 Gherkin 四件套 20261226-2 复建实测**：五件套（schema/runtime/generator/adapter/drive）按 §91 契约重建即插即用；哨兵探针 SkippedScen=8/SkippedMut=32 复用生效；27 feature 守恒 = exec 724 + reuse 685 = 1409 锚恒等（拆分与前轮 409/1000 不同属合法漂移——feature 修订轮后未复跑的场景重新执行，总和守恒为准），Survived=0/Errors=0 全量；stamp 失效面 = manifest-entry-reusable? 的 feature_path 逐字（/home/z/swarm-ezr2 符号链接桥恢复）+ scenario_hash + filter-hash；双格差分探针 rc=2（infra fail-loud）与基线零差分 rc=0（survived 路径）两探针随 drive 基线自检固化。

## wk44 收口追加分录（20261228 hardender）

- **「中途 claim」类杀灭前提必须先数批**：paced 服务器 50ms 逐块写，但 81B range 收敛为单 chunk 单批——150ms 中途 claim 任务在 receive 返回后才触发，测试对全部 431 位点恒绿（假杀灭面）。修测前先核「后批真实存在且晚于中途 claim」（range 字节数 ÷ 每块写入量）。
- **确定性双批杀灭模板（首/后批上报语义族 431:39）**：marker 通道服务器（header 即发、chunk1/chunk2 各等 go 信号）+ 主任务序 claim99→spawn receive→go1→sleep→claim98→go2：批1 计数=2、批2 计数=3，pre-seed cap=2 下首批上报无差别、后批上报（mutant `&&→||`）抬 cap→cap 值断言杀灭；250ms sleep 仅余量非依赖。
- **verify 零领取批是 431:44 `>→>=` 的真实杀灭面（等价论证被否决）**：verify=overlap=min(written,64)，chunk≤64B 时 slice(k..) 空 → want==0 → Granted(0) → `pace.received==0 ∧ n==0` 批可达——「首批 n 恒正」不变式在此不成立；杀灭 = verify=64 + 60B 单 chunk + resume 段 (0,100,200) + 校验窗按 fill 同构预写。
- **Planner::resume 要求段表从 0 起连续**：起点非 0 报 `resume: InvalidState`——mid-resume 用 (0,100,200) 的 cursor 形态表达。

## 收口轮归因与归零链（20261228-2 追加）

- **DRY 净克隆归因不必 stash：shallow clone 用 `git fetch --depth 2` + `git archive <父提交> <路径>` 提取 pre 态树**——工作树干净（改动已入库）时 stash 无物可 stash，父提交即上轮 pristine 基准；pre/post 同口径双扫后形状四元组集合差归因，`added/removed` 中的纯行位移对（同 (行数,tokens,文件集) 仅起始行漂移）不计净增。
- **测试区 helper 提取的零波及机械证明 = 重构后 `cargo mutants --list` 逐字节 diff**：cfg(test) 不进 list，产品函数行号不动即 list 恒等；杀手测试动过后校准探针必重判一轮（known-answer 点重判 caught）再采信沿用账本。加固测试样板克隆按「提取 helper 归零」处置，归零判据 = 终扫净增量 0（残差仅行位移）。
- **持久化 lcov 必须对应交付树**：测试区改动会使 tests 区行数进 DA 分母（+N 行源 ≈ +N/2 DA），采集在改动前的 lcov 与交付树 diff 会混入测试区行移位噪音——改动后重采一遍再持久化，逐函数 diff 才干净（产品函数锚不受影响，但总账口径会对不上）。
- **软 Gherkin 全量轮的守恒记账取每 feature 最新一轮**：探针轮已执行的 feature 在全量轮因 stamp 更新转为全复用，两轮数字不得合并双计（合计口径 = 每 feature 取最新 summary 的 Total+SkippedMut，Σ=1409 锚）；探针先行验证全链后，全量轮中断续跑按 summaries 追加日志的最新条目收账。


## QA 套件实跑锚（20261228-QA 追加）

- **钦定文本 cmp 锚与实现漂移时，cmp 字节锚改取产品源码字面量而非退化为二进制自比**：模板类
  逐字节用例的独立锚失效（spec 文本落后于操作者授权的实现轮）时，基线改从源码常量字面量提取
  （如 config.rs `AUTHORIZED_TEMPLATE` 的 `r#"…"#`），既保留「发射路径 vs 源码单源」的 cmp 强度，
  又把结构锚（总行数/活跃行/取值范围注释数/键值行）更新到实现口径并显式披露偏差来源与归属；
  不改钦定文本（spec 修订归 specifier 待批），不删断言（发射漂移仍被 cmp 抓住）。
- **注入观察窗前先量 fixture 下载几何，小 payload 的「下载推进不受影响」类中途断言一律改完成终态锚**：
  BT 小 payload（2 MiB/8 片）回环在注入用例的睡眠窗（秒级）内即下载完毕——「request 应持续」类
  中途增量窗必然空转（确定性失败非 flake）；处置 = 注入三臂 + 连接保持/零回包断言不动，
  「推进不受影响」改 `bt_done` 字节级完成终态锚（等终态条款在注入-观察复合用例的具体化）。
- **套件整跑墙钟 > 单调用上限时按 QA_ONLY 逐用例分批，批次首验 P>0 防空跑**：QA_ONLY 传完整
  用例号逗号串（裸数字全不命中 = 零用例静默 EXIT 0）；用例号非连续（退役留空位/追加尾号）时先
  `grep '@self.case('` 列真实 id 再分批；分段日志分落独立文件防互覆，全账 = 各段 P 行并集计数。

## 来源旗标与弹窗遮挡观察锚（20261229 specifier 追加）

- **trackers/命令等弹窗开着时并发面板不可读**：`conns_panel()` 以屏面「并发连接」表头定位，弹窗
  覆盖其区域时返回空串 → `flags_of()` 恒 None——凡「先开窗读计数、再轮询旗标」的顺序必先
  `esc` 关窗再轮询；读完窗内容立即关窗是硬纪律（QA-DW-03 XH 臂实测 None 假象根因）。
- **双源旗标 XH 的确定性构造法（实时累加口径）**：DHT 候选拨号建连（旗标 H）→ eye 对端经
  ut_pex added 报告该已连接 peer → 连接来源集并入 PEX（engine/mod.rs ut_pex 接收侧对已连接
  peer st.sources.merge(PEX)）→ 下一刷新帧旗标 XH 连写、[PeX] 行按连接行旗标计数（seed 臂
  = Peers 0/Seeds 1）。旗标列与三行计数同源（都读连接行 flags），无拨号定格语义
  （qBt 5.3.1 peerinfo.cpp determineFlags + lt RC_2_0 peer_list/get_peer_info 双锚）。
- **BT 上传面 TDD 的 piece 维度必须正交**：Request 服务矩阵三判据（allowed_fast ∈ 集、have、valid_len）——测试若让「未持有 piece」与「allowed fast piece」落在同一 index，请求静默走 allowed 臂，被测缺口面永不可达（先红断言变假绿）。held/allowed/length 三维各取不同 piece index（如 held=0、allowed=1、unheld=2）再摆臂。
- **表驱动 handle_peer_msg 测试用本地 macro_rules! 跑表**：async 闭包捕获 &mut 局部变量跨 await 返回 future = 生命周期逃逸编译错（FnMut 捕获不能逃逸）——闭包跑表不可行；宏展开让借用发生在调用点，语义同表驱动。
- **孤儿 fixture 进程跨用例残留**：套件失败路径（异常断言）不回收 tracker/mini peer 子进程，
  下轮复跑报「tracker 提前退出」（AddrInUse）假红——每次跑套件前后 `pkill -9 -f
  mini_http_tracker` 等五件 + `target/debug/ezr` 清点（绿跑退出路径同样有残留）。
- **Have 广播排除末块投递连接（20261229-2 轮实证）**：on_block 组装完成广播 Have 时发送方
  已从 conns 移除——单数据源 swarm 的 fixture **永远收不到 Have**（完成片必经它投递）。
  「观察 ezr 持有哪些片」类判据必须双数据源 fixture 互为 Have 镜像（held = 双源 Have 并集），
  并配限速保完成前观察窗（完成即 flip_to_seeding 全量 unchoke，choke 态矩阵窗口关闭）；
  「未持有片」拣选取 Have 并集 ∪ 双源 request 并集之外的片号（零 request 片不可能完成，
  reject 臂无完成竞速）。
- **choke 态服务矩阵的端到端观察臂设计**：choke 转换用 Interested→choker unchoke
  （rechoke 10s tick 内到达）→NotInterested→立即 Choke 驱动（NotInterested 臂同源，
  转换后非 interested 对端永不被重新选中，choke 态稳定）；非 fast 静默臂用无位图入连
  （下载态非 seeding 不 unchoke，初始态即 choked，免 unchoke 往返）。观察阶段断言逐消息
  锚定（RejectRequest 三元组集合相等 + Piece 头部二元组），失败注记附 log 尾帧序列。
- **QA 套件「done=True 但观察集为空」= 观察窗竞速非产品回归（BE-19 形态）**：下载完成
  而协议列/旗标集为空（protos=[]）时先查观察通道——toast 单槽 3s 覆盖并发面板区（弹窗
  开着 conns_panel 返回空串）或任务未选中（面板显示「未选中」无行）皆可吞掉整个限速下载窗；
  三证法处置 = 仅此一例红 + 单例复跑绿 + 改动零接触面 → 环境性假红登记，不加宽断言
  不追产品根因。

## QA 全量回归轮锚（20261229-QA 追加）

- **27 套件整跑窗 570s 的分块画像**：24 套整跑可容（最慢 http_turbo 448s）；必超窗三套 =
  throttle_proxy（TP-01..03 各 100-200s）、bt_engine（25 例 ~400-500s）、bt_anti_leech
  （单例 100-230s）——按 QA_ONLY 完整用例号 2-3 块分跑；**常驻 skip（如 AL-07 的 skip()
  注册）不受 QA_ONLY 过滤**，每块 summary 恒 S=1——套件总账 = 各块 P 并集 + S 只计一次，
  不按块 summary 求和（否则 S 双计）。be10/magnet 的 fixture 线程 ConnectionResetError 与
  download_engine https 桩 BrokenPipeError 为沙箱拆连噪声，对应用例全 P 即不追。
- **CRAP/DRY 账户轮登记纪律**：账户随轮登记工具版本号（PMD 组数对版本漂移敏感；本轮
  PMD 7.16.0 / nightly-2026-12-20 1e69bab43）；REG(cov=1) 锚在锚轮后产品/测试有变更时
  ±1 属合法漂移（FN 分段级漂移条款实证），处置 = 核心规范集锚（config.rs:613 comp=55 等
  高 comp 满格表）在位即可采信，登记本轮实测为新基线（REG=37 / ACTIONABLE=63 / 行覆盖
  97.0%，bin 单目标口径）；产品源克隆面与测试面克隆分区计数（cfg(test) 首行划界 +
  src/tests/ 文件属测试面）——src-only 总组数上升但产品源克隆稳定在个位数时，增量归测试面。
- **插桩子进程 profraw 泄漏面**：LLVM_PROFILE_FILE 显式注入主进程后，测试内
  Command::new(current_exe) 族子进程仍会在其 cwd 撒 default_*.profraw（本轮 39 个落
  project/ezr）——收尾清单加 `find project -name "*.profraw" -delete` 并以
  `git status --short ??` 清零复核，仅凭主进程注入不闭环。

## cleaner 质量收敛轮锚（20261230 追加）

- **CRAP 复算管线三坑（手工 llvm-cov 管线）**：①crap_calc.py 参数契约 = `<lcov...> <src_root>`
  至少两参——单参数时 LCOVS=argv[1:-1] 为空集，ZeroDivisionError 而非报参数错；②lcov 格式
  只在 `llvm-cov export --format lcov` 支持（`show` 报错）；③bin 单目标报告口径 = ezr/src
  单 crate 面，不含 libtorrent 路径依赖——filter_lcov.py 的 keep 面宽于报告口径（含
  libtorrent/src），直接喂全量过滤产物得 81.7% 假低覆盖与翻倍 ACTIONABLE（libtorrent 低 cov
  函数混入），复算前先按 SF 前缀二裁。
- **本轮度量基线（PMD 7.16.0 / nightly-2026-12-20 1e69bab43 / cargo-mutants 27.1.0）**：
  行覆盖 97.1%（41338/42581，bin 单目标）；CRAP>6 = 79 函数（REG=32 + ACTIONABLE=47，
  锚轮 100/37/63）；PMD src-only 112 组 = 测试面 112 恒等 + **产品源 0 组（5→0，去重全灭）**；
  ui/multiline.rs:22 comp=22 与 app/dialog_keys/mod.rs add_dialog_enter 族 comp=14 为
  FN 合并伪象跨轮恒等项（closure 与外层共享行区间，非真实函数复杂度）。

## cleaner 质量收敛第二轮锚（20261230-r2 追加）

- **[ACTIONABLE] 标签数 ≠ ACTIONABLE_COUNT**：报告第一节按 cov<1.0 打 [ACTIONABLE] 标签（含 comp≤6 的低 cov 环境边界项），节尾 ACTIONABLE_COUNT 只计 comp≥7 且 cov<1.0——对账读 ACTIONABLE_COUNT，或统一用「REG + comp≥7」口径（可跨轮与 handoff 总账直比）。
- **插桩二进制新鲜度指纹**：cov-target 二进制路径哈希在重编译后可能不变（metadata-hash 复用）——以 stat mtime 晚于最后一次源码编辑核新鲜度；profraw 目录清空 + profdata 重 merge 后报告才可采信。
- **拆分后 DRY 复算必做四元组集合差**：重构移动行号使 CPD 组行号维度漂移，新增/消失组大多为同形状平移；真正新增克隆 = 无法与基线组按（行数，tokens，文件对）配对的项。本轮实证：拆分去重把原低于阈值的重复调用窗推过 minimum-tokens（rustfmt 反缩进后窗对齐），产品源纯克隆对 0→2，均以共享原语回收（CellCtx 闭包组提取 + 公共行序列参数化）。
- **行为保持拆分的守卫丢失面**：把「if 守卫 + 大块体」整体搬入 helper 时守卫行留在外面、体在 helper 里会造成越界渲染（实证：draw_header_tabs 丢 height≥3 守卫，24×2 缓冲 index panic）——helper 提取后必须以最小尺寸渲染单测（TestBackend 小缓冲）+ 全量回归双证守卫未丢；被拆函数的早退 let-else/守卫链逐条对账进 helper 或留主函数。
- **本轮度量基线（PMD 7.16.0 / nightly-2026-12-20 1e69bab43 / cargo-mutants 27.1.0）**：行覆盖 97.1%（41834/43070，bin 单目标）；ACTIONABLE_COUNT 47→34、REG 32→35、REG+comp≥7 口径 79→69；高 comp 锚消除：draw_task_dialog 15 / draw_trackers 13+11 / draw_conns 12 / field_window 15 / cmd_complete_path 11 / worker request 19 / fresh 11→10 / writer step 11 / tick bt-speed 12 / draw_bt_dialog 12→10 全灭或降级；产品源纯克隆对 0（CellCtx + bt_common_rows 收口）；mutants scan 14 改动文件 1696 点（>100 文件 8 个登记移交）。

## cleaner 质量收敛第三轮锚（20261230-r3 追加）

- **渲染回填白名单是精确赋值字面**：arch_check 规则 14 对 ui 层 App 写入按精确字面豁免
  （如 `app.selected = idxs.len() - 1;`）——把此类赋值提取进 helper 时变量改名即红；
  处置 = helper 内保留逐字字面（helper 形参收 `&[usize]` 后写 `idxs.len() - 1`），
  不得为过检查改脚本白名单（白名单扩展是 architect 裁决面）。
- **CRAP 复算前必核插桩二进制新鲜度三件套**：`grep -c Compiling` 构建日志 = 1（仅 ezr 重编）
  + `stat` 二进制 mtime 晚于全部源码编辑（`find src -newer <bin>` 零命中）+ profraw 目录清空后
  重 merge；cov-target 二进制路径哈希跨轮不变（metadata-hash 复用），只看路径存在会采信旧产物。
- **[ACTIONABLE] 标签数/REG 计数从报告文本统计**：本轮终态 = 行覆盖 97.1%（42353/43601）、
  REG(cov=1)=5、ACTIONABLE_COUNT=11、REG+comp≥7 口径 16（锚轮 69）；其中 ACTIONABLE 11 =
  9 条测试函数 + worker receive 两段分发核（590/510，select×2+结果 match 的分支数本征，
  已提取 recv_gate/verify_chunk/pay_for_chunk/claim_span/refused_capped/retry_backoff 六 helper
  后残余，登记不硬凑）；REG 5 = multiline:22 与 dialog_keys:360 FN 合并伪象（跨轮恒等）+
  app/mod.rs:639 overlay_open（七浮层 OR 链，comp=浮层计数，分发核类）+ config.rs:730
  try_from_toml（key! 宏表驱动，? 密度本征）+ dialog_keys:617（测试函数）。
- **产品/测试归属逐项实测，不信上游清单**：r2 handoff 把 supervisor/mod.rs 1438/1812/1849/
  2362/2675/209 归「引擎核簇」，实测全部位于 `#[cfg(test)]` 区（测试函数/测试 helper），
  连同 2248/2764、download.rs:1417（fixture）、dialog_keys:617 共 10 条测试侧 comp 点——
  测试体内 comp 拆分属测试可读性清理，另行登记不阻塞。
- **DRY 四元组集合差零漂移即零新增**：r3 对 r2 正本 (行数,tokens,文件集) 集合差 added=0/
  removed=0（114=114，组行号整体 +37 类位移不计）；产品源纯克隆对 2 组
  （ui/bt_dialog.rs bt_add_fields/bt_common_rows/bt_modify_fields 三函数签名参数表 72-74 token，
  r2 正本同形状组 (320,390)/(320,464) 沿袭——上轮 handoff「产品源 0」与正本文件不符，
  对账以正本四元组实测为准）。
- **UI 拆分的守卫与白名单联动面**：draw_header_tabs 拆 tab_style/slot_span、draw_bt_dialog 拆
  frame/focus_counts/too_small/list_rows/clamp_bt_scroll/button_row/proxy_dropdown、
  conns 行循环拆 conns_row_lines/conns_row_spans/speed_cell、tree 拆 mark/dir_arrow/name/size/prog
  五 span helper——拆分后 TestBackend 小缓冲 + 全量回归双证守卫未丢（draw_header_tabs
  height≥3 守卫留在主函数）。

## cleaner 质量收敛第四轮锚（20261230-r4 追加）

- **crap_calc.py 的 lcov 参数走 argv[1:-1]**：单参数调用（`crap_calc.py <lcov>`）静默得空
  LCOVS → total_da=0 除零崩；末参数恒被当 src_root 吃掉，跑单份报告也必须补占位
  src_root 参数。
- **llvm-cov 23 无 `--lcov` 缩写**：export 用 `--format=lcov`（`--lcov` 报 Unknown argument）；
  llvm-cov/llvm-profdata 不在 PATH，直取工具链 `lib/rustlib/x86_64-unknown-linux-gnu/bin/`。
- **bin 单目标口径的 SF 面 = ezr/src 唯一**：ezr bin 插桩 lcov 必然带出被链接的
  libtorrent/src 记录（本轮 32 文件 ~12.6k DA 行），照单全收则行覆盖 97.2%→82%、
  ACTIONABLE 面被 libtorrent 低覆盖项淹没——filter_lcov 后需二次剥离 `/libtorrent/src/`
  记录再喂 crap_calc（r3 正本实测 0 条 libtorrent 即此口径）；filter_lcov.py
  keep_prefixes 钉死绝对路径，仓库落位变更时增补当期前缀（旧前缀保留不删）。
- **测试函数 comp 拆分三型**：事件泵等待循环 → helper 返回结果值
  （`wait_until_X(rx, deadline) -> T`，断言与诊断留调用点）；跨事件状态机 → probe 结构体 +
  异步方法（`send().await` 语义必须留在 async 方法内，改 try_send 属行为改变）；协议 stub
  握手 → 阶段化 `Option<T>`/bool helper（`?` 链替代 `if is_err() return`，调用点 let-else
  归零 comp）；拆分不拆用例、单测计数恒等。
- **BtFieldCtx 型签名参数链回收**：N 函数共享的参数尾（含 `&mut [Option<…>]` 切片）收进
  生命周期结构体；`&impl Fn` 闭包参数改「几何字段 + row_rect() 方法」（消泛型消闭包传参）；
  结构体持 `&mut` 切片时借用随 ctx 存活，NLL 下 ctx 最后使用后原绑定即复用；
  `#[allow(clippy::too_many_arguments)]` 随参数链消失一并删除。
- **CPD 键级位移对**：重构使重复窗跨函数边界重排时，同源碎片以不同 (行数,tokens) 键同时进
  removed/added（如 14L/114t ↔ 12L/106t）——净增归因必须按键差配对回看块内容再判定，
  同源位移对不计净增；只对键做集合差会把位移对误报为「新增克隆」。

## architect 属性补缺轮锚（20261230 追加）

- **MultiLineBuf 属性族**：13 条属性（property_tests.rs 追加，单测 1512→1525）覆盖——set_text
  原文往返、编辑流不变量（总量 Δ∈{0,±1}/行数上限 64/row 与光标恒界内）、up/down 视觉行单调
  收敛（步数 ≤ 视觉行数）、nowrap/wrap 点击↔cursor_visual 互逆（中点分派）、段首/段尾精确
  落点、wrap_rows 分段划分（接续/无重叠/段间仅断行空格/末段收行尾）、视觉坐标界内、滚动
  钳制与往返（y/x 双轴）、trim_lines oracle、行数钳制、控制符净化。独立命令
  `cargo test --bin ezr property_tests::prop_ml`。
- **净化域 = is_control 全集**：insert_str/set_text 净化按 `char::is_control()`——含 C1 控制区
  U+0080–U+009F，不止 ASCII 控制符；属性字符串策略域必须排除之，否则 set_text/text 往返
  与 is_buffer_empty 属性假红（最小失败输入 U+0080 即可指认）。域对齐通则见
  packs/_common/notes/rust.md proptest 条目。
- **wrap 分段的段间空格丢弃语义**：wrap_segments 在断行点丢弃 break 空格及其后连续空格
  （skip_spaces 只跳 ' '，NBSP 不跳）——段的并集 ≠ 整行，划分类属性按「有序/无重叠/
  段间被丢弃字符恒 ' '/末段收行尾」写，不按「无缝拼接」写。
- **零宽字符点击落点**：零宽字符（VS/ZWSP 等）中点宽 0，click 永不可选中「零宽簇之前的
  位置」（落点跳过零宽簇）——click↔cursor_visual 互逆属性只在无零宽域成立（策略域用
  窄字 + 全角宽字集，兼收两种宽度而不引入零宽噪声）。

## hardender 分块变异轮锚（20261231 追加）

- **tests/hardening/*.rs 是无挂载孤儿**：12 个 *_hard.rs 既无 `[[test]]` 声明也无 `#[path]` 挂载点，
  cargo 不编译不运行、`cargo test --test planner_hard` 报「no test target + 可用 target 清单」——
  加固测试落盘 ≠ 套件可跑，入口目标声明是套件的一部分（本轮补 `[[test]] planner_hard`，其余 11 文件
  同病待补）；补目标后 g_* 之外的纯逻辑加固面（planner::tests 经 #[path] 随目标重跑一遍）计数双载。
- **2 核沙箱分块变异吞吐画像（j=1 前台 570s 块窗）**：快内联面（planner 0.94s/cmd 5.2s/dialogs 4.7s）
  ≈ 130-200 点/小时；worker 类异步挂起面（27s 面 + 变异下挂起烧满 timeout）≈ 30-35 点/小时——
  排程先快面后挂起面；`--timeout 90` = 27s 面的 3.3×（§68 贴边判据下限），真挂起核验看场景日志
  "running for over" 签名。
- **-F 精确全名 vs 位点分组**：`-F 'file:line:col:'` 连带同位点全部兄弟突变体（planner 61:76 实证：
  想复判 `>=` 变体连 `==` 变体一起跑）——终审单点用完整全名转义锚定；位点分组适合「整点复验」场景。
- **cargo-mutants 27.1.0 旗标形态**：`-C/--cargo-arg` 每次恰一个值（`--cargo-arg=--bin --cargo-arg=ezr`
  两段式）；`-o` 目录下再套一层 `mutants.out/`；exit 码 0 全灭 / 2 有幸存 / 3 有 timeout / 1 中断；
  快面双载体杀伤 = `--cargo-arg=--test planner_hard` 进 build 选择器 + 滤选串同时命中 bin 面单测名与
  加固测名（加固测名带被测模块前缀）。
- **杀手测试文件任何改动（含 allow 头）后重判一轮**：planner 61:76 杀灭账本在 clippy 允许头补齐后
  重判 caught 保持——「杀手测试动过后校准探针必重判」条款对属性级改动同样适用。

## hardender 20261231 续跑轮锚（worker 全判收官 + 中面裁决阶梯）

- **宽面（全 bin 1525 测）裸耗时 ~382s → wide --timeout 下限 480**：宽面 runner 带 --timeout 90 时
  每个突变体测试相全被 90s 帽杀 → 全部误判 TIMEOUT、账目全废（本轮首轮 wide 裁决 134:24/145:38 即此
  假 timeout，后经中面 caught 翻正）。宽面单点 ≈ build 17-120s + test 382s，单窗口 570s 恰容一点；
  scratch 换源文件族后首调用全量重编 ~120s，宽面常超窗——中面阶梯优先。
- **中面裁决阶梯（省 3-4× 时间且证据强度不降）**：任何「比窄面宽的面」上的 caught/timeout 都是终局
  杀灭证据（杀灭在任何面成立即成立），只有 MISSED 才需继续升面；窄面 MISSED → 中面 caught 即闭账。
  面画像补充：supervisor 面 112T/109s、`supervisor --skip wk44` 中面 84T/99s、complete 面 / dialog
  220T/35s、err 41T/17s、app 571T/140s。--skip 只减少杀手参战 → 只可能造假 MISSED（升面兜底）
  不可能造假 caught，可放心用于剔除不稳定测试。
- **wk44_request_unproven_copy_awaits_only_on_200 面序敏感**：3s 贴边断言在子集面/单跑（冷进程首请求
  慢路径）必红、全量套件语境恒绿（暖进程）；基线全量两次 1525P/0F 佐证非产品回归——子集面裁决一律
  `--skip wk44`；QA 轮若在小面复跑遇此红，按面序敏感归因不当回归修。
- **StructFieldDeletion 突变体无视 -F 恒入扫描**（27.1.0 实测）：`delete field X from struct Y expression`
  类突变体对任意 -F 模式恒匹配（cmd.rs 157/158/159 三点对 12:5/52:16/95:32/141:9 全部连带）——
  定向 -F 跑的 Found 数偏大、宽面定向单点实为 4+ 点串跑（3×400s 必超窗）；定向跑前先 --list 验证
  Found 构成， unwanted 点用 -E 按全名排除。
- **previously_caught.txt 吞并 unviable**：unviable 点在后续调用的 previously_caught.txt 中复现
  （工具把它当 caught 记账）——跨快照合并账目时 unviable.txt 的行必须优先于 previously_caught 定性，
  否则 unviable 被误标 caught（本轮 10 点 Default 替换型全体中招，已按优先级规则重写权威账）。
- **worker.rs 全判收官口径**：129/129 = caught 87 + timeout 31 + unviable 10（Default 替换型，
  返回类型无 Default 实现）+ equivalence 1（25:5）= 零幸存；receive 分发核区（183-300 行）挂起主导
  ~106s/点，窄面 MISSED 率 ~40% 全部为中面假 missed；裁决②（RecvState 拆分）触发条件未成立维持登记。
- **cmd.rs 半程口径**：50/104（caught 32 含 158:13 dialog 面与 12:5 true 宽面、survivor-pending 1
  = 12:5 false 宽面真幸存待杀灭/等价、pending 17）；cmd.rs 依赖 super::App 不可单元挂载，谓词族
  杀灭测试需走 app 公共面或先解耦；其余 10 登记文件未开工。

## hardender 20261231-r2 锚（cmd 收官 + dialogs 首扫 + 属性域越界）

- **批量杀灭测试一次转换 21 个窄面 MISSED**：cmd.rs 18 pending + 剩余 54 未判一轮窄面扫出 29 MISSED 后，`src/app/cmd_hard.rs` 24 测（app 公共面直接驱动 pub(crate) 入口）两轮复判全部转 caught 或等价——先代码分析证等价性/可杀灭性再写测试，写完窄面复判即可闭账，不需逐点升面烧窗；nav Home/End 断言须先归位再触发（End 在末行是空操作），MultiLineBuf up/down 走 visual 行（wrap 几何）单测须先置 text_w。
- **refresh-excl 收割纪律**：分块续跑每窗后把全部已判位点并入 -E（harvest.py 只排 missed+timeout，caught 靠 --iterate 而SIGTERM 截断窗不累积 previously_caught）——否则每窗重跑已判点吞吐塌方；`-E` 排除集按全名锚定转义。
- **previously_caught 吞并 unviable 的自动修复**：harvest 合并顺序是快照在前、当前 mutants.out 在后，previously_caught（caught 键）会覆写快照里的 unviable 定性——合并账本按优先级 unviable > timeout > equivalence > survivor-pending > caught > pending > missed 重写（dialogs 197:9/253:9 Default 替换型曾误吞）。
- **proptest 生成器域越界潜伏形态**：`ml_printable_line` 放行零宽字符（U+FE00 变体选择符等），nav 走行属性在 wrap=true + tw=1 下撞出产品几何缺陷（零宽字符落在视觉行边界时 up() 驻留不进——行尾偏移与次行行首偏移共享同一 char offset）——全量套件语境绿（随机案例未命中）而滤选面红（命中），判别不是面序敏感而是随机案例离散：proptest 逐轮独立采样，滤选面红后先看是否已写入 regressions 回归行再归因。处置 = 生成器域对齐 click-line 既有「无零宽」纪律 + regressions 行移除归档 + 缺陷登记移交 coder（回放文件对生成器域外输入仍逐字重放，不删会永久误红）。
- **产品几何缺陷登记锚（移交 six-pack/coder）**：`up()` 视觉行走行在「零宽字符恰落 wrap 边界」时驻留不进，最小复现 = MultiLineBuf lines=["\u{fe00}⺀"] wrap=true tw=1，to_last 后 up() 不再降低视觉行；根因 = move_to_visual_row 落点与 cursor_visual 的边界归属歧义（零宽字符使行尾=次行首同 offset）。真实 UI 可达形态：行内零宽字符恰被 wrap 排到行尾预算边界。修复方向 = 走行落点同视觉行时再回退一格（或 cursor_visual 边界归属改行首侧）。
- **dialogs 面画像补充**：窄面（dialogs 滤选）57T/4.6s、dialog 面（dialog 滤选）220T/35s、app 面（app 滤选）596T/145s；dialogs 窄面 MISSED 27 点经 dialog 面升级转 caught 14，余 14 点双面 MISSED 待 app 面（prefill_dialog delete-field 6 点、dlg_activate/activate_delete 删臂 3 点、算术 6 点）。
- **滤选面命名陷阱**：dialogs 文件的窄面滤选串就是 "dialogs"——升面时滤选串换 "dialog" 才扩面，误填同名滤选 = 整窗空转重扫窄面（m1 窗教训）；升面前先核对滤选串确实扩大命中集。

## hardender 20270101 锚（dialogs 14 点闭账 + dialog_keys 全判 + routing 首扫）

- **cargo-mutants 27.1.0 的 -E 分阶段语义（实测三探针）**：run 阶段对普通突变体生效（-E 排除全部正则后 Found 恰剩 StructFieldDeletion 21 点）；**StructFieldDeletion 型绕过 -F 与 -E 恒入扫描**（-E 全排除正则下仍 Found 21）；**--list 阶段 -E 完全不显示排除效果**（list 恒全量，Found 构成核验必须用 run 阶段小探针或按 -F 单独算）。--iterate 只跳 caught/unviable，**missed 每窗全量重跑**——field-deletion MISSED 点既不能 -E 排除也不会被 iterate 跳过 → 每窗重判 ~157s/点吞吐塌方；对策 = MISSED 落定后立即转杀灭测试/等价路径，勿在窄面反复重判。
- **runner 形态差异**：run-chunk.sh 从 outdir 读 excluded-regex.txt 做 -E；medium-run.sh/wide-run.sh 的 -E 是第 4 参直传（不读文件）——中面升级窗复用 run-chunk 的排除文件会静默失效，重判已判 missed 点（本轮 dlg-app 窗 2 实证）；中面窗 -E 传空串即可。
- **-F 手打正则的元字符陷阱**：突变名含 `()`（如 `replace X with ()`）必须 re.escape——未转义 `()` 是空组，整段静默不匹配（Found 数对不上名单时先 --list 探针核构成）；**突变名含尾随空格**（`delete match arm "g" `、`replace && with ` 等空替换形态）时 `$` 锚贴不上——改前缀锚（去 `$`）或锚里保留空格；--list 探针 0 命中但 run 正常命中属两阶段行为差，以 run 的 Found 为准。
- **field-deletion 无视滤选的账目纪律**：定点复判 unwanted field-deletion 无法排除——它们在窄面重判出 caught 即与 r2 账一致无害；但「窄面 MISSED 的 field-deletion」是 r2 窄面同形态（r2 chunk-dlg-c7 里 512/526 同判 MISSED，其 caught 账来自 dialog 面升级窗）——复判 MISSED 先对 r2 分面日志归因再谈回归，dialog 面小窗一窗闭账。
- **dialog_keys 面画像与账目**：窄面（dialog_keys 滤选）34 测/4.7s ≈ 26 点/570s 窗；mod.rs 138 点 6 窗全判收官（137 caught + 1 unviable 25:5 Default 替换型，零幸存）；routing.rs（登记滞后文件，313 行无自有测试，杀手在同面 34 测经 on_dialog_key 分发参战）136 点 6 窗首扫（108 caught + 1 unviable + 31 missed→dialog 面升级 4 caught→余 27 pending 待 app 面）。
- **路由私有 fn 的杀灭测试入口**：dialog_keys 路由函数（modify_dialog_char 等）私有——杀灭测试追加到文件尾既有 cfg(test) 测试 mod 内、经 `on_dialog_key` 全链驱动（兼守路由接线），追加后 `cargo mutants --list` 逐字节 diff 恒等证零位移，既有判定保持有效。
- **rest 文件面画像（8 登记文件排程实测）**：textfield 31 测/0.00s、popups 2 测/0.34s、writer 1 测/0.09s、bt_dialog 74 测/12.4s、mouse 99 测/16.6s、download 100 测/46.9s、tick 44 测/66.9s——popups/writer 覆盖极薄（2/1 测）预计窄面 MISSED 密集，首扫前先备杀灭测试预算；tick/download 面慢（47-67s）单窗仅 4-6 点，排程置后。
- **账目锚（20270101）**：开工基线 1549P/0F（383.6s，与上游恒等）→ 收尾 **1560P/0F**（383.9s，+11 杀灭测试恒等增量）；属性独立命令 13P/0F；fmt/clippy 0/0；pristine cmp 差异仅 dialogs_hard.rs 新增 + app/mod.rs 3 行挂载 + dialog_keys/mod.rs 尾部 +16 行（全测试侧，产品源逐字节零差异）；--list 零位移证据 = dialog_keys/mod.rs 138 名单 diff 恒等。

## hardender 20270101-2 锚（routing 27 闭账 + textfield/popups/writer 首扫）

- **等价臂与通配同构的闭账路径**：显式臂体与同 match 尾部通配 `_` 臂体逐字相同时（routing.rs 167:9/191:9 Enter|Esc 臂 vs `_ => *_open=false`、197:17/207:17 内层焦点表 ModifyBt 值与通配同值），删除该臂=落入通配臂行为恒同——任何面都不可杀灭，直接按「冗余显式臂与通配臂同构」登记等价（第三面证据取 app 面 MISSED 即可收口，无需宽面）。内层 match 通配同值判据 = 删臂后落 `_` 的取值不变。
- **插入器内部钳制使上限守卫门冗余**：守卫 `len < CAP` 变异 `<=` 时分歧域（len ≥ CAP）上 `TextInput::insert` 的 `room = cap.saturating_sub(len)` = 0 → 空取零插零副作用且返回值无人消费——防御性门冗余等价（routing 72:56）；判据 = 插入路径全部经内部带 cap 的 insert 且返回值无消费方。
- **薄覆盖面首扫的账目预期**：popups 域（2 测）ui/popups.rs 58 点 = caught 45 + missed 13、app/popups.rs 7 点 = missed 7（零覆盖）；writer（1 测）109 点 missed 密集（实测 ~8 caught）——首扫前按此预期排程：thin 文件的 missed 清单直接移交杀灭测试轮（「一测一靶」先于升面），不要反复窄面重判。
- **harvest 的 unviable 吞并修复要做成脚本化收口**：previously_caught 吞并 unviable 每窗复发——按 `.work/ledger-snapshots/<outdir>-*/unviable.txt` 全快照并集回写 judged.csv（脚本 fix-unviable.py 每窗 harvest 后必跑），否则逐窗手工修复必漏（本轮 175:9 两度被吞）。
- **popups 域登记 168 与实测 65 的口径差**：popups 字面文件（src/ui/popups.rs 58 + src/app/popups.rs 7）= 65；登记 168 为 cleaner r2 扫描口径的域聚合（含邻接浮层文件），实测为准分文件记账。

## hardender 薄面闭账与慢面首扫锚（20270101-3 追加）

- **共享 target 全量回归前必须 touch 全部本轮改动文件**：cargo-mutants scratch 树编译的突变二进制与真实树共享 CARGO_TARGET_DIR，收尾全量 `cargo test` 可能按陈旧指纹复用带突变体的二进制——本轮实证：全量套件跑出 `wait` 的 180:33 `<=` 突变行为（spare 池 17 假失败），touch 改动文件强制重编后 1594P/0F 拨正。判据：孤立跑绿 + 全量跑红 + 失败值恰为某已判突变体的特征输出 = 指纹污染，不当测试缺陷修。
- **构造 Hub 的测试一律 #[tokio::test]**：Hub → EngineShared::for_test() → libtorrent utp_hub 需 tokio reactor 上下文，"纯同步"断言测试（pending/next 算术、push/close）裸 #[test] 起手即 panic「there is no reactor running」——同步测试也要挂 tokio::test（函数体无 await 是合法的）。
- **守卫测试的夹具自耗尽陷阱**：测「池满不再回收」类守卫（`spare.len() < SPARE_MAX`）时，夹具路径不得消耗被守卫的资源——首版 spare 测试经 push 消耗 2 个池位（16→14），`<=` 突变体 14 ≤ 16 与 pristine 14 < 16 同放行 → 假 MISSED；改直填 queue 绕过 buf 池消耗后 `<=` 即被杀灭。通用判据：守卫边界测试先推演夹具对守卫变量的净消耗。
- **空排除集 REG-GUARD 中止是正常路径**：harvest.py 对零 missed/timeout 的窗写出空 excluded-regex.txt，run-chunk.sh 的 REG-GUARD 按「空正则排除一切」防线中止——rm 该文件续跑即恢复无排除语义，不是脚本缺陷。
- **窄面滤选的测试名前缀纪律**：新杀灭测试统一 `wr_` 前缀（writer 域），`mouse`/`textfield` 等域面滤选子串不命中属性测试（property_tests::prop_* 命名无域前缀）；mouse 面 = `mouse` 子串（app::mouse + app::mouse_hard 99 测）。

## hardender 20270101-4 锚（mouse 全判收官 + 5 pending 杀灭闭账 + bt_dialog 域首扫收官）

- **跨会话账本连续性配方（seed 快照 + -E 全判排除）**：新 outdir 续跑历史文件时，先建 `.work/ledger-snapshots/<outdir>-seed/caught.txt`（历轮 caught 全名清单，从历史 judged CSV 生成）再跑首窗 harvest——合并 seed+当前使 judged 连续、remaining 对账准确；-E 排除集 = judged 全部行（refresh-excl.py），不止 missed/timeout（新 outdir 的 --iterate 不认识历轮 caught，只排 m/t 会让已判点整窗重跑）。seed missed 点同样放 `-seed/missed.txt` 进入排除与账目。
- **Default 替换型 unviable 的编译失败性质核验法**：`replace fn -> T with Some(Default::default())` 类 unviable 看 T 有无 Default 实现（泛型 `T: Copy` 无界即 E0277 必然 unviable）；算子替换型 unviable 看操作数类型的 trait 实现（`Instant + Duration` 有 Add 而 `Instant * Duration` 无 Mul 即 E0369）——unviable 是编译层确定性终态，无需行为验证。
- **meta 弹窗拖拽臂杀灭测试配方（App 字段直构 + 公共面 on_mouse 驱动）**：`meta_open/meta_area/meta_btn_rect` 均 pub 可直构（`meta_area=Some(rect(10,5,40,8))`），四测闭五点：Down 窗内设拖拽起点（断言 `meta_drag==Some((列-x,行-y))`）、点关闭按钮关窗、Drag 移窗（`meta_pos==Some((落点-起点))`）、Up 清空 drag——down 与 drag 两测各杀 2 点（body-replace 与臂删除同观测），btn-close 与 up-release 各补独立观测臂。测试名含 `mouse` 子串自动加入 mouse 面（99→103）。
- **mouse.rs 全判收官账目锚（20270101-4）**：265/265 = caught 263 + unviable 2（896:5 泛型 Default 替换、739:57 Instant*Duration）+ 0 missed/timeout/等价——历轮 168 + 本轮 97 全判零幸存；5 pending meta 拖拽臂全部转 caught（mouse_hard 4 测 + 三态实证 + -F 定向 5/5 caught）。
- **bt_dialog 域三文件首扫收官账目锚（20270101-4）**：confirm.rs 148 = 122c+22m+1t+3u、magnet.rs 47 = 23c+23m+1u、tree.rs 43 = 36c+6m+1u，域合计 238/238 全判、51 missed pending（窄面杀手缺席面——处置 = hardender 续跑轮杀灭测试或升中面）；「域聚合口径」先按 --list 逐文件计数核身再开工（238 = confirm 148+magnet 47+tree 43，非单文件），face 探针先直跑核命中数（bt_dialog 74 测/12.40s 与上游交接逐字一致）。

## hardender 20270101-5 锚（bt_dialog 域收官 + ui/bt_dialog 全判）

- **突变名含 `||` 时禁用 `awk -F'|'` 拆列**：`replace && with || in X` 形态的名单被按竖线切碎（`$2` 截断为前半），由其构造的 seed 快照/-E/账本全部失真——表象 = Found 数比剩余账多 K、remaining 对账虚高、历轮 missed 整窗重跑。正确做法 = `split('|', 1)`（只按首个竖线切 verdict 前缀），harvest.py 自身即此形态。跨会话 seed 快照构造走 python split，不走 awk。
- **守卫/样式杀灭点的重复绘制掩蔽面**：同一矩形被两个调用点先后绘制时（add 对话框按顺序复选 = bt_common_rows 419 与 bt_add_fields 375 两次 bt_checkbox_row），变异只改一处调用点的实参时末次绘制掩蔽差异——杀灭断言必须在**无重复绘制的对话框形态**上做（modify 框无第二次绘制）。同函数体变异（bt_checkbox_row 内部 `==→!=`）则两调用点同变，add 形态即可杀灭——先区分「调用点变异」与「函数体变异」再选测试几何。
- **`as u32` 截断路径必须进算子等价分析**：`((end-1)/pl) as u32` 的 `+`/`/` 替换在值域看似「边界外推恒被 min(end) 钳零」（伪等价），但 `as u32` 截断可把外推后的 p1 变成 **小于 p0** 的值——partition_point 区间反转 → 切片 panic（44:41）或 hi 缩小漏计贡献（44:36，end/pl ≡ 0 (mod 2^32) 时 p1 截为 0）。杀灭输入 = pl=2^16、文件 2^48 字节、done 含 piece 1（断言 d==65536）。教训：「钳零」论证不覆盖 cast 截断，宽位运算 + 窄 cast 的组合必须单独推演。
- **多文件域收官的账本归并纪律**：域内逐文件独立 seed 快照 + 独立 outdir；会话中若 ledger 被误清，从权威种子（interim 历轮 CSV）+ 会话翻转清单重建（翻转判定必须逐一引用当窗日志证据，不做无证据批量翻转）；fix-unviable 每窗必跑（targets 数与 judged unviable 行数短暂不一致属快照吞并修复中态，harvest 重建后收敛）。
