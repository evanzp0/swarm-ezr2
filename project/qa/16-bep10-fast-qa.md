# QA 套件 · 16-bep10-fast BEP 10 完整扩展框架与 Fast Extension（期号 03，v1.0 新建 / v1.1 注记同步 / v1.2 判据修订轮 / v1.3 D173 义务面落地同步轮）
> **落地注（EF-05 立项注回填结案轮 20261229-3，six-pack/specifier；上游 = coder 20261229-2 handoff 待办（specifier 面）「qa/16 QA-EF-05 行失效立项注回填结案」+ 操作者 chat 指令「执行 six-pack/specifier……自行决策，解决遗留问题」）**：本表 QA-EF-05 行「ezr issue_requests 现 peer_choking 短路面暂不可达，门控改造归 coder 专项轮，runner 未覆盖面」立项注（20261222-4 立项）按「登记闭环」纪律回填结案——同形全查 spec 三层五处一并置换（本表 QA-EF-05 行注 + 本表行为口径行提及 + features/16 头部 v1.3 注③ + features/16 场景 05 步骤注 + phase-03 FR-03-10⑤ 款注）：①门控改造已落地——FR-03-10⑤ v1.9 issue_requests 门控（被 choke 时以 allowed fast 集为拣选掩码仍发 request）已在产品实现（peerwire.rs Have 臂门控 `!st.peer_choking || (st.fast && st.allowed_fast.contains(&p))` 等处）；②runner 覆盖面已闭环——suite_bep10_fast.py QA-EF-05 阶段四「choke 期 allowed fast 全链」臂实装实跑绿（16 片载荷 cap=10 非全覆盖：被 choke 期限集申领（越界断言 fast_mask）、对端照常回 piece、零 reject、unchoke 后恢复常规拣选；fresh app + 独立 HOME，上轮实跑 EF-05 140.7s 绿——coder 20261229-2 轮验证证据）；③判据「被 choke 时 allowed fast piece request 不被 reject」语义零变更，三份文档版本维持不递增（qa/16 v1.3 / features/16 v1.4 / phase-03 v1.12——testing.md「仅语义零变更、观察载体对齐的修订不递增版本号」口径）。
> **落地注（runner 观察臂实装轮 20261229-2，six-pack/coder；上游 = specifier 20261229-2 handoff 待批①「QA runner choker reject 观察臂立项」+ 操作者 chat 指令「执行 six-pack/coder……自行决策，解决遗留问题」）**：QA-EF-04⑥「本端发送 choke 后 fixture 向本端发 request → 观察 RejectRequest 回执」runner 观察臂已实装并实跑绿（套件 6P/0F/0S）：专用 stage = 8 片小载荷（allowed fast cap=min(10,8)=8 覆盖全集，served 臂确定性可达）+ 双数据源 fixture 互为 Have 镜像（on_block Have 广播排除末块投递连接，单源 swarm 零 Have 可观察）+ 限速 32KiB/s 保完成前观察窗 + 非 fast 无位图入连（下载态非 seeding 不 unchoke，初始态即 choked）；臂断言 = Interested→choker unchoke→NotInterested→本端立即 Choke + 转换时刻零 reject + choke 态矩阵（声明集内持有合法长度→照常获得 piece；非法长度/未持有/集外→RejectRequest；非 fast→静默连接保持）。**实装发现并翻正产品方向缺陷（BEP-6 锚「if you ask for this piece, I'll give it to you even if you're choked」——义务在声明方）**：choker 服务矩阵原按入站 st.allowed_fast（对端向本端的声明）判 allowed fast 例外，应为**本端向该对端声明**的集合——修正 = ConnStat 新增 declared_fast（连接建立声明发送时入账）+ peerwire.rs Request 臂改判 declared_fast.contains；新增单测 choker_serves_declared_allowed_fast_while_choked（声明集内持有→服务 Block + 上传计账；仅对端声明→reject）先红后绿。既有 choked_fast_peer_requests_get_reject_not_silence 四臂矩阵判据不受影响（原四臂均 reject 面）。另：本表 QA-EF-05 行「issue_requests 门控改造归 coder 专项轮、runner 未覆盖面」立项注已失效（阶段四 choke 期 allowed fast 全链臂此前轮已实装实跑绿），登记移交 specifier 回填结案。
> **落地注（spec 三层同步欠账收口轮 20261229，six-pack/specifier；上游 = coder 20261229 handoff 遗留受限项「spec 三层同步欠账（specifier 面）」+ 操作者 chat 指令「执行 six-pack/specifier……解决遗留问题；ezr 不需要兼容旧版本」）**：D173 choker reject 义务面已落地（coder 20261229：peerwire.rs Request 终 reject 臂改 `else if st.fast` + 新单测 choked_fast_peer_requests_get_reject_not_silence 四臂矩阵先红后绿，受影响七套件实跑绿）——本表 QA-EF-04「本端发送 choke」臂判据注记与行为口径行按实现收口（20261222-4 落地注「结构缺席登记未来可选面」口径退役）：①义务面 = choke/上传暂停态下的入站 request 终态回执——fast 对端一律回 RejectRequest（未持有 piece、非法长度亦然，request 必应答闭环；reject 面零上传计账零违规计数），allowed fast piece 例外走正常服务面（choke 态持有且长度合法即服务；上传暂停时例外面一并收口为 reject），非 fast 对端保持静默丢弃（向下兼容不变）；②转换时刻零 reject 面（spawn-and-forget 无待决队列、不补发既有在飞）不变——runner 既有臂断言（零 Reject 外发 + 连接保持）在该口径下继续成立，本轮 runner 零改动实跑口径不变。runner 观察臂立项：QA-EF-04 新增「本端发送 choke 后 fixture 向本端发 request → 观察 RejectRequest 回执（未持有/非法长度亦然；allowed fast piece 照常获得 piece）」臂——mini_ext_peer.py 消息序列已支持 request 编排，实装实跑归下一 coder/QA 专项轮（本轮产品代码零改动、runner 零改动，specifier 不越权改 runner；沿 20261222-4 落地注③ runner docstring 顺手项同轨）。规格三层同步：phase-03 v1.12（FR-03-10④ + D130③）+ features/16 v1.4（场景 04 臂注记）。
> **落地注（specifier 判据修订与受限口径裁决轮 20261222-4，six-pack/specifier；操作者钦定「遇到问题在合理和正确的前提下自行决策，解决遗留问题，参考 libtorrent2.1.x 源码」）**：①QA-EF-04 ①②④ 判据行按 D173/BEP-6/lt 锚修订落规格——①被 choke 臂零 reject 外发 + 在飞本地忘却 + 连接保持（lt bt_peer_connection.cpp on_choke 锚：fast 对端零动作；原「在飞 3 个 request 逐个收 Reject」口径退役）+ 新增本端发送 choke 臂（仅外发 Choke、不动下载在途——D173 NotInterested→choke 臂同源；choker 侧入站待决 reject 义务面为 BEP-6 MUST，ezr spawn-and-forget 无入站待决队列结构缺席，登记未来可选面）+ ②改 unchoke 恢复 request 臂（原「choke 后随即 request→piece 或 reject」臂退役）+ ④宽容吸收（BEP-6 原文 MUST close 不采纳——lt unwanted_block_alert 信息性 + 冗余字节计数同源 peer_connection.cpp L2915 区，D130⑤ v1.9 修订；原「连接断开」口径退役）；②QA-EF-05「被 choke 时 allowed fast piece request 不被 reject」判据保留（BEP-6 even-if-choked 语义 + lt request_blocks.cpp fast_mask / torrent.cpp L5298 锚）+ issue_requests 门控改造立项注（runner 未覆盖面，归操作者届时显式启动的 coder 专项轮）；③runner 臂（suite_bep10_fast.py）20261222-3 已按翻正承载（rejects_seen()==0 + 连接保持 + unchoke 恢复实测 P），本轮规格文本追认对齐——runner docstring 第④臂残留旧「断连」措辞（代码断言已按宽容吸收承载，纯文案残留）归下一 coder/QA 轮顺手项。
> **落地注（libtorrent 2.1.3 对照审计轮 20261222-3，six-pack/coder 操作者钦定执行）**：QA-EF-04① 判据按 BEP-6/lt 方向语义翻正承载——本端**收到** choke 时零 reject_request 外发（BEP-6/lt `bt_peer_connection.cpp` `on_choke` 锚：被 choke 一侧不外发，reject 仅由 choker 回给其收到的 request；`send_choke` 侧 = choker 对**入站**待决请求逐 reject），runner 臂改断言 `rejects_seen()==0` + 连接保持 + unchoke 后 request 恢复（实测 P）；本表 EF-04① 判据行「在飞 3 个 request 逐个收 Reject」的文本修订（choke 接收臂零外发口径）登记 handoff 待批归 specifier。产品处置：被 choke 本地隐式忘却在途（ezr 无 per-request 超时 reaper 的受限对齐，testing.md 本轮条目）；NotInterested→choke 臂同步删 reject 外发与自家 outbound inflight 清理。套件收账 6P/0F/0S。
> **落地注（S 账长期项专项轮 20261222 二轮，six-pack/coder 操作者钦定执行）**：EF-03「仅对端」臂升级 P——产品新增 EZR_FAST_EXTENSION 注入通道（D170：出/入站握手 fast 保留位 byte7&0x04 开关，默认 true 行为零变化）+ **协商修正**：st.fast 由「仅对端位」改「对端位 ∧ 本端位」（BEP-6 双端与——原实现在本端位可关后会对已关闭协商使用 fast 语义）。收账（round B：EZR_FAST_EXTENSION=0 + 对端 fast 位）：本端 reserved byte7&0x04=0 实测（fixture hs-in 日志新增 reserved 元素）、经典 bitfield、零 fast 出站、对端 fast 消息忽略不断连、经典 request/piece 交换照常推进；fixture MiniPeer._after_handshake 改按协商结果（双端与）选 HaveAll/经典 bitfield。套件收账 6P/0F/0S。
> **落地注（runner 臂专项轮 20261222，six-pack/coder 操作者钦定执行）**：QA-EF-01–06 已落 runner 臂 （suite_bep10_fast.py + mini_ext_peer.py，收账 P=6 F=0 S=1）。观察载体定案：EF-03「仅对端」臂 S（ezr fast 位 reserved byte7&0x04 编译期恒置，协商矩阵只剩双置位/仅本端）；EF-04④ 未请求 piece 判据按实现一致面承载（宽容吸收无断连路径，on_block 对覆盖片入组、坏块走连续坏块封禁，判据文本分歧登记 handoff 待批）；EF-05 Allowed Fast 集复算 = x=0xFFFFFF00&ip 拼接 infohash SHA-1 迭代取模去重（与本轮发现并修复的 compact_nodes BEP-5/32 wire 序缺陷同域，缺陷登记 handoff）。

> 对应规格：`project/features/16-bep10-fast.feature`（6 场景）。
> 需求依据：`project/mission/phase-03.md` FR-03-09/10、D129/D130（BEP 10/6 原文核证；
> FR-02-18 最小子集升级承接；v1.1 二轮裁决 D130④ 改按 qBt/lt 源码核证——v1.2 补证（源码测试级）：lt RC_1_2 test_fast_extension.cpp reject_fast/reject_suggest REJECT 交换后连接存活 + request_dropped_alert 信息性语义；cpp 行级锚点配额受限未采得，宽容裁定（忽略 + 警告）维持，判据面不变。
> 行为口径：extended handshake（ext id 0）补全 m={ut_metadata,ut_pex}/p（listen_port）/v=`ezr 2.0`/
> reqq=5/metadata_size（yourip/e 裁剪不上报）；per-peer m 映射、未知扩展名忽略、重复握手增量
> 更新（id 置 0 停用）、未注册/未声明 ext 消息忽略不断连；Fast Extension：reserved[7]&0x04 双端
> 协商、五消息（Suggest 0x0D/Have All 0x0E/Have None 0x0F/Reject 0x10/Allowed Fast 0x11）编解码、
> **v1.2 增补（spec 后补债收口轮 20261219，FR-03-09 v1.1）**：m 字典实际注册 = {ut_metadata:1,
> ut_pex:2, ut_holepunch:4}（use_pex 裁剪 ut_pex 项）；BEP 52 hash 消息族（0x15/0x16/0x17），
> 定长头 48B = root32+base u32+index u32+length u32+proof u32（hashes = 头 + 32B×n）——真实
> rasterbar 2.1.3 对端核证，42B/u8 旧口径退役；reject 臂 = note_refused 转候选重拨连接不断。
> choke 接收臂零 reject 外发 + 在飞本地忘却 + unchoke 恢复 request（v1.2 方向锚修订 D173）、本端发送 choke 仅外发 Choke（不动下载在途；转换时刻零 reject 面——不补发既有在飞）、
> choker 停发态（choke/上传暂停）入站 request 必回执（v1.3——D173 落地：fast 对端一律回 RejectRequest（未持有/非法长度亦然）、allowed fast 例外照常服务（上传暂停时例外面一并收口为 reject）、非 fast 静默丢弃），
> request 必应答（piece 或 reject，服务侧）、未请求 piece 宽容吸收（v1.2 修订——原「断连」退役）、
> reject 未请求忽略+警告（宽容裁定维持，v1.1 待补证登记）、allowed fast k=10（BEP 6 算法仅 IPv4；被 choke allowed fast request 判据保留，立项注已结案 20261229-3）、Have All/None 仅恰全有/恰全无、
> 非 fast 对端向下兼容。
> 端到端验证：fixture 可编程对端消息序列注入 + wire 层逐帧对账 + 并发 panel/下载推进可观察面。
> **立项注（specifier 20261221 同窗更长行裁决轮，操作者 chat 选择题面板裁决「立项」；流程立项注，无判据改动不递增文档版本）**：本套件 QA-EF-01–06 六用例 runner 臂可执行化专项轮已立项——补独立 runner 臂（suite_bep10_fast.py 形态）与实跑验证归操作者届时显式启动的 QA/coder 专项轮；本表用例行（操作/通过判据）仍为规格权威，可执行化观察载体设计沿 QA-PC-15 先例（QA 终验轮 20261221）在专项轮内定案，验收 = runner 实跑全绿。——**立项已结案（specifier 20261229-4 同族四处回填轮）**：runner 臂已落地实跑绿（suite_bep10_fast.py，QA-EF-01–06 六用例 6P/0F/0S——含 EF-04⑥ choker reject 观察臂 20261229-2 实装后全绿），验收判据达成，本注转历史沿革。

## 环境前置

- 伪终端驱动 + 独立 HOME + 终端 120×44；本地 BT fixture 四件套（同 09-bt-engine-qa）。
- **新 fixture：mini_ext_peer.py**（端口 17909）——可编程 BT 对端：reserved 8 字节逐位可控
  （byte5&0x10 扩展位 / byte7&0x04 fast 位）、extended handshake m 字典可配（含未知扩展名）、
  消息序列脚本化（ut_metadata request/data/reject、ut_pex、fast 五消息、choke/unchoke/request/
  piece/cancel 任意编排）、逐帧记录收发。
- 对账口径：wire 层逐帧（消息 id/载荷字段字节级）+ 行为面（连接保持/断开/调度推进/旗标）。

## 用例

| 用例 | 场景 | 操作 | 通过判据 |
|---|---|---|---|
| QA-EF-01 | 16-bep10-fast-01 | fixture 与本端握手（双方扩展位）读取本端 extended handshake 载荷；对端 m 含未知扩展名 ut_foo；对端二次握手（新增扩展 + ut_pex id 置 0） | 载荷逐字段对账：m={ut_metadata:1, ut_pex:2, ut_holepunch:4}（use_pex=true 时；v1.2 补 ut_holepunch 项）+ p=listen_port 实际值 + v=`ezr 2.0` + reqq=5 + metadata_size（有元数据时）；无 yourip/e 字段；未知扩展名忽略（连接与映射不受影响）；二次握手增量更新（新 id 生效、置 0 后本端不再发该消息） |
| QA-EF-02 | 16-bep10-fast-02 | fixture 发送 ext id=99 / 对端 m 自报 ut_foo id / ext id=0 二次握手含未知字段 | 三臂均忽略消息、连接保持、无回包、既有映射与下载推进不受影响 |
| QA-EF-03 | 16-bep10-fast-03 | 三组 reserved 矩阵（双置位/仅本端/仅对端）握手；双置位组五消息编解码 round-trip 对账（fixture 发五消息各一帧，读本端响应面） | 双置位：fast 启用，五消息收发编解码逐字节对账（Suggest/Have All/Have None/Reject/Allowed Fast）；仅本端：零 fast 消息发送、普通语义不变；仅对端：对端 fast 消息按未知消息忽略、本端按普通 peer wire 交互 |
| QA-EF-04 | 16-bep10-fast-04 | 双 fast 对端下载中：①对端 choke（本端在飞 request <inflight> 个）观察本端外发面与连接；②对端 unchoke 观察本端 request 恢复；③cancel 竞态（cancel 后对端回 piece）；④fixture 发未请求 piece；⑤fixture reject 未发出的 request（另：本端发送 choke 臂 = fixture 观察转换时刻零 Reject 外发（不补发既有在飞）——runner 本轮未设臂；choker 停发态入站 request 必回执判据由产品单测 peerwire.rs choked_fast_peer_requests_get_reject_not_silence 四臂矩阵承载（v1.3——D173 落地，原「判据由 NotInterested/choke 臂承载、义务面结构缺席」口径退役）；「choke 后 fixture 发 request → 观察 RejectRequest 回执」runner 臂已实装（20261229-2 ⑥ 臂：转换时刻零 reject + choke 态服务矩阵 + 非 fast 静默，见落地注 20261229-2）） | ①本端零 Reject 外发 + 连接保持 + 在飞本地忘却（被 choke 一侧零外发——BEP-6/lt on_choke 方向锚 D173；v1.2 修订：原「在飞 3 个 request 逐个收 Reject」口径退役）；②unchoke 后本端立即恢复 request（调度恢复、piece 恢复到达；原「choke 后随即 request→piece 或 reject」臂退役）；③piece 照常入账或丢弃、不判违规不断连；④宽容吸收：连接保持（覆盖片入组装组、非覆盖块忽略、持续坏块走连续坏块封禁——BEP-6 原文 MUST close 不采纳，lt unwanted_block_alert 信息性同源，D130⑤ v1.9 修订；原「连接断开」口径退役）；⑤忽略 + 警告、连接不断（宽容裁定维持——v1.1 二轮裁决 qBt/lt 源码级补证 pending 登记可回退，phase-03.md D130④） |
| QA-EF-05 | 16-bep10-fast-05 | 双 fast 对端（piece 数 40）：读本端发出的 Allowed Fast 集并按 BEP 6 算法复算对账；IPv6 对端臂；seeder（恰全有）/零进度（恰全无）/中间进度三种首态消息 | Allowed Fast ≤10 条且与算法复算集一致（k=10、x=0xFFFFFF00&ip 拼接 infohash SHA-1 迭代取模去重）；IPv6 对端零 Allowed Fast（其余 fast 消息不受影响）；seeder → Have All（调度立即可请求）、零进度 → Have None（不调度）、中间进度 → bitfield；被 choke 时 allowed fast piece request 不被 reject（v1.2 判据保留 + BEP-6 even-if-choked 语义 + lt request_blocks.cpp fast_mask / torrent.cpp L5298 锚；v1.3 立项注已结案 20261229-3：issue_requests 门控已落地（FR-03-10⑤ v1.9——被 choke 时以 allowed fast 集为拣选掩码仍发 request）+ runner 阶段四全链臂实装实跑绿，见落地注 20261229-3） |
| QA-EF-06 | 16-bep10-fast-06 | v2/hybrid 任务 + fixture 对端：读本端发出的 hash request（id 0x15）逐字段对账；fixture 回 hashes（id 0x16，48B 头 + 32B×n）观察层就绪与 piece 校验；fixture 回 hash reject（id 0x17）观察 refused 记录与候选重拨；纯 v1 任务零 hash 消息 | hash request 载荷头 48 字节（root 32B + base/index/length/proof 各 u32 大端）；hashes 解析后对应 piece 层就绪、SHA-256 merkle 校验通过可下载完成；hash reject → 连接不断、note_refused 后转其他候选；纯 v1 零收发 |

## 通过准则

- 全部用例结果记 P/F/S；S 内嵌环境判据。
- 对账口径：wire 层逐帧字节级（消息 id + 载荷字段）+ 行为面（连接保持/断开、调度推进、
  下载完成、并发 panel 状态）；allowed fast 集以算法复算为锚（不逐位肉眼比对）。
- 联合回归：QA-EF-01 与 QA-PL-01（ut_pex 注册面）、QA-MG-03（ut_metadata 拉取侧）、
  QA-AB/QA-BE 既有扩展握手用例交叉——m 字典新增 ut_pex 不破坏 ut_metadata 既有臂。
- 向下兼容回归：非 fast fixture（byte7&0x04 不置）跑既有 QA-BE-06 下载用例全绿（fast 引入
  不改变普通对端语义）。
- mini_ext_peer.py 行为规格以本套件环境前置为准；端口 17909 与既有夹具段不冲突。
