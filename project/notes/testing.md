# 测试经验（移植期）

- **回环 e2e 是移植正确性的终审**：双会话（种子/下载）+ 进程内 DHT 节点 + 元数据 fixture
  全在 127.0.0.1，无外网依赖（libtorrent session.rs 两条 e2e + ezr metasession 一条）。
  协议单测再绿，也可能在状态机接缝上断链（见下条）。
- **「请求发出但块被丢」类红灯先查共享状态克隆**：piece_picker 在 tick_requests 的
  self.picker.clone() 上申领、真 picker 从未标记 Requested → on_piece 以
  not-requested 拒收全部块。凡「读-判-改」共享状态的方法，克隆后改克隆 = 空转；
  两段式借用（先取请求窗口再 as_mut 改本体）是修法。
- **Bitfield MSB-first 尾掩码方向**：bits%8 余数对应的无效位是**低位**（大端位序），
  掩码应清尾部低位不是清高位；方向写反时 2-bit 位图 [0] 而非 [0xC0]，
  is_interesting 恒 false，回环空转。位图类 fixture 必须含非整字节位宽。
- **夹具的 piece 数目必须与文件总量自洽**：新 TorrentMeta 校验
  pieces.len() == ceil(total/piece_length)（lt 同源严格性）。旧夹具 12 字节/piece_len 4
  只给 1 个 piece hash → 全线 Malformed。fixture 改动清单：pieces 20→60 字节
  （support.rs / mutation.rs 同步）。
- **bencode 字面量测试体先过 python 解码器再落**：手写 `d…e` 测试体多一个 e、
  键长写错（6:peers vs 5:peers）都让断言变成「测解析器的宽松」；三处红灯
  均为测试体笔误而非实现缺陷——bencode fixture 落盘前先用独立解码器（python
  三行）验证一次。
- **磁力 e2e 必须给元数据 fixture 注入种子 peer 通道**：spec.trackers 为空、
  DHT=None 时 pool 为空集，会话永远等不到 peer；MetaSessionSpec 增加
  seed_peers 字段后 fixture 经该通道入池。测试超时不总是负载问题——先看会话
  有没有任何可达 peer 来源。
- **proptest 块删除要按 fn 级摘除**：多个 #[test] 同居一个 proptest!{} 块，
  正则按块删会把邻近测试一并带走（bencode 属性测试被连带删除后断言失败
  才暴露）；删属性测试用「前一个 #[test] 边界到下一个 fn 边界」的 fn 级锚点。
- **全量套件（非单测过滤）才能暴露运行时类型问题**：`#[tokio::test]` 默认
  current_thread；block_in_place / multi-thread 假设只在全套并发下炸。
  引擎层任何「需要多线程」的调用一律改同步构造器路径（见 architecture.md）。

By coder, 20261218 移植轮。
- **坏片封禁 e2e 夹具形态**：真下载方会话 + 假种子直连（PeerTask::dial 拨入
  下载方监听口 = 入站臂）：握手后 SendBitfield(vec![0x80])、Interested 时回
  SendUnchoke、Request 时回垃圾 SendPiece；断言三件套 = PeerBanned 告警（自持
  add_torrent 通道收）+ services().ip_filter.blocked(ip) + num_peers 归零。
- **协议级直连夹具是入站路径的唯一照妖镜**：回环 e2e 全走出站拨号，入站握手/
  位图分帧路径零覆盖；PeerTask::dial 拨入真会话监听口可以把入站臂当出站臂
  一样驱动（super-seeding 逐 have、坏片封禁两个语义都靠它抓到真缺陷）。
- **注册表落盘断言先看格式**：ezr 注册表 pretty-print（冒号后带空格），断言
  `"super_seeding": true` 而非紧凑 `"super_seeding":true`；写 contains 断言前
  先 cat 一眼实际 JSON，别按 serde_json 紧凑形态脑补。

By coder, 20261218 移植轮二（qbt 合并 + 反吸血 + super-seeding + BEP-51）。
