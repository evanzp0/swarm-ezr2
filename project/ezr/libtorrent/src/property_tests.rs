use std::collections::BTreeMap;
use std::net::SocketAddr;

use proptest::prelude::*;

use crate::bencode::{decode_all, encode, BValue};
use crate::holepunch::{encode_holepunch, parse_holepunch, HolepunchError, HolepunchMsg};
use crate::magnet::{
    bare_infohash_prefill, is_bare_40hex, is_bare_64hex, parse as magnet_parse, percent_decode,
    MagnetParse,
};
use crate::merkle::{build_layer, MerkleFile};
use crate::metainfo::MetaVersion;
use crate::mktorrent::{build as mkt_build, MktFile, MktInput};
use crate::model::{BtFile, BtPartialBlock, BtPartialPiece, BtSidecar};
use crate::proxy::{proxy_fingerprint, ProxyEndpoint, ProxyKind};
use crate::superseed::SuperSeedState;
use crate::throttle::bucket_step;

fn arb_bvalue() -> impl Strategy<Value = BValue> {
    let leaf = prop_oneof![
        any::<i64>().prop_map(BValue::Int),
        prop::collection::vec(any::<u8>(), 0..24).prop_map(BValue::Bytes),
    ];
    let lvl1 = prop_oneof![
        leaf.clone(),
        prop::collection::vec(leaf, 0..5).prop_map(BValue::List),
    ];
    prop_oneof![
        lvl1.clone(),
        prop::collection::vec(lvl1.clone(), 0..4).prop_map(BValue::List),
        prop::collection::btree_map(prop::collection::vec(any::<u8>(), 1..6), lvl1, 0..4)
            .prop_map(BValue::Dict),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    #[test]
    fn prop_bt_sidecar_build_normalizes_and_conserves(
        done in prop::collection::vec(any::<u32>(), 0..64),
        partial in prop::collection::vec(
            (any::<u32>(), prop::collection::vec((0u32..16384u32, prop::collection::vec(any::<u8>(), 1..64)), 1..8)),
            0..16,
        ),
    ) {
        let partials: Vec<BtPartialPiece> = partial
            .iter()
            .map(|(p, blocks)| BtPartialPiece {
                piece: *p,
                blocks: blocks
                    .iter()
                    .map(|(b, data)| BtPartialBlock::encode_block(*b, data))
                    .collect(),
            })
            .collect();
        let sc = BtSidecar::build_full(done.iter().copied(), partials.clone());

        let mut expect: Vec<u32> = done.clone();
        expect.sort_unstable();
        expect.dedup();
        prop_assert_eq!(&sc.done_pieces, &expect, "done 归一 = 输入集排序去重");

        for w in sc.partial_pieces.windows(2) {
            prop_assert!(w[0].piece < w[1].piece, "partial 按 piece 严格升序");
        }
        for pp in &sc.partial_pieces {
            prop_assert!(!pp.blocks.is_empty(), "空块组被丢弃");
            for w in pp.blocks.windows(2) {
                prop_assert!(w[0].begin < w[1].begin, "块按 begin 严格升序");
            }
        }

        let done_set: std::collections::HashSet<u32> = done.iter().copied().collect();
        for (p, blocks) in &partial {
            if !done_set.contains(p) {
                let found = sc
                    .partial_pieces
                    .iter()
                    .find(|x| x.piece == *p)
                    .expect("非 done 的 partial 条目保留");
                let mut begins: Vec<u32> = blocks.iter().map(|(b, _)| *b).collect();
                begins.sort_unstable();
                begins.dedup();
                let got: Vec<u32> = found.blocks.iter().map(|b| b.begin).collect();
                prop_assert_eq!(got, begins, "块 begin 集守恒（排序去重）");
            }
        }

        let text = serde_json::to_string(&sc).unwrap();
        let loaded: BtSidecar = serde_json::from_str(&text).unwrap();
        prop_assert_eq!(&loaded, &sc, "JSON 往返全字段保真");
    }

    #[test]
    fn prop_bt_sidecar_piece_layers_roundtrip_stable(
        layers in prop::collection::vec((prop::collection::vec(any::<u8>(), 32..=32), prop::collection::vec(any::<u8>(), 1..48)), 0..6),
    ) {
        let map: std::collections::BTreeMap<[u8; 32], Vec<u8>> = layers
            .iter()
            .map(|(root, layer)| {
                let mut r = [0u8; 32];
                r.copy_from_slice(root);
                (r, layer.clone())
            })
            .collect();
        let sc = BtSidecar::build([0, 1, 2]).with_piece_layers(&map);
        let got = sc.decoded_piece_layers();
        prop_assert_eq!(got.len(), map.len(), "层条目数守恒");
        for (root, layer) in &map {
            prop_assert_eq!(got.get(root).expect("根还原在位"), layer, "层字节往返一致");
        }
    }

    #[test]
    fn prop_socks5_tunnel_admission_policy(
        kind_idx in 0usize..3,
        user in proptest::option::of("[a-z0-9]{0,6}"),
        pass in proptest::option::of("[a-z0-9]{0,6}"),
    ) {
        let kind = [ProxyKind::Http, ProxyKind::Https, ProxyKind::Socks5][kind_idx];
        let ep = ProxyEndpoint {
            url: "socks5://10.0.0.7:1080".to_string(),
            kind,
            username: user.map(String::from),
            password: pass.map(String::from),
        };
        let got = crate::proxy::bt_socks5_endpoint(Some(&ep));
        if kind == ProxyKind::Socks5 {
            let ep_socks5 = got.expect("socks5 放行并解析成功");
            prop_assert_eq!(ep_socks5.host, "10.0.0.7");
            prop_assert_eq!(ep_socks5.port, 1080);
            prop_assert_eq!(ep_socks5.username.as_deref(), ep.username.as_deref(), "凭证透传");
            prop_assert_eq!(ep_socks5.password.as_deref(), ep.password.as_deref(), "凭证透传");
        } else {
            prop_assert!(got.is_none(), "非 socks5 一律拒绝 peer/udp 通道");
        }
    }

    #[test]
    fn prop_proxy_fingerprint_iff_fields_equal(
        url_a in "[a-z0-9.:/]{2,16}",
        url_b in "[a-z0-9.:/]{2,16}",
        u_a in proptest::option::of("[a-z0-9]{0,5}"),
        u_b in proptest::option::of("[a-z0-9]{0,5}"),
        p_a in proptest::option::of("[a-z0-9]{0,5}"),
        p_b in proptest::option::of("[a-z0-9]{0,5}"),
    ) {
        let mk = |url: &str, u: Option<&str>, p: Option<&str>| ProxyEndpoint {
            url: url.to_string(),
            kind: ProxyKind::Socks5,
            username: u.map(String::from),
            password: p.map(String::from),
        };
        let a = mk(&url_a, u_a.as_deref(), p_a.as_deref());
        let b = mk(&url_b, u_b.as_deref(), p_b.as_deref());
        let same = proxy_fingerprint(&a) == proxy_fingerprint(&b);
        prop_assert_eq!(same, a == b, "指纹相等 ⟺ 四元组全等");
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    #[test]
    fn prop_delete_deselected_only_deselected(
        names in prop::collection::vec("[a-z]{1,4}[0-9]", 1..8),
        keep in prop::collection::vec(any::<bool>(), 1..8),
    ) {
        use crate::model::delete_deselected_files;

        let dir = crate::testutil::uniq_tmp_dir("ezr-prop-deldesel");
        let n = names.len().min(keep.len());
        let old: Vec<BtFile> = names[..n]
            .iter()
            .enumerate()
            .map(|(i, nm)| BtFile { path: format!("tor/{nm}{i}"), size: 4, selected: true })
            .collect();
        for f in &old {
            let p = dir.join(&f.path);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, b"dddd").unwrap();
        }
        let new: Vec<BtFile> = old
            .iter()
            .zip(&keep)
            .map(|(f, k)| BtFile { path: f.path.clone(), size: f.size, selected: *k })
            .collect();

        let expected_del = new.iter().filter(|f| !f.selected).count();
        let deleted = delete_deselected_files(dir.to_str().unwrap(), &old, &new);
        prop_assert_eq!(deleted, expected_del, "删除数 = 新取消选中数");

        for (o, k) in old.iter().zip(&keep) {
            let exists = dir.join(&o.path).exists();
            if *k {
                prop_assert!(exists, "选中文件不动: {}", o.path);
            } else {
                prop_assert!(!exists, "取消选中即删除: {}", o.path);
            }
        }
        std::fs::remove_dir_all(&dir).ok();
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    #[test]
    fn prop_bencode_encode_decode_roundtrip(v in arb_bvalue()) {
        let bytes = encode(&v);
        let dv = match decode_all(&bytes) {
            Ok(d) => d,
            Err(e) => return Err(TestCaseError::fail(format!("编码产物解码失败: {}", e.0))),
        };
        prop_assert_eq!(&dv, &v, "encode→decode_all 全结构往返保真");
    }

    #[test]
    fn prop_holepunch_codec_roundtrip(
        addr in any::<SocketAddr>().prop_map(|a| match a {
            SocketAddr::V6(v6) => {
                SocketAddr::V6(std::net::SocketAddrV6::new(*v6.ip(), v6.port(), 0, 0))
            }
            v4 => v4,
        }),
        err_code in any::<u32>(),
        typ in 0u8..3,
    ) {
        let msg = match typ {
            0 => HolepunchMsg::Rendezvous(addr),
            1 => HolepunchMsg::Connect(addr),
            _ => HolepunchMsg::Error(addr, HolepunchError::from_code(err_code)),
        };
        let wire = encode_holepunch(&msg);
        let base_len = if addr.is_ipv4() { 8 } else { 20 };
        let expect_len = match msg {
            HolepunchMsg::Error(..) => base_len + 4,
            _ => base_len,
        };
        prop_assert_eq!(wire.len(), expect_len, "载荷分型定长：rendezvous/connect v4 8B/v6 20B，error +4B");
        let back = match parse_holepunch(&wire) {
            Ok(m) => m,
            Err(e) => return Err(TestCaseError::fail(format!("自编码报文解析失败: {}", e))),
        };
        prop_assert_eq!(&back, &msg, "encode→parse 全消息族往返保真");
        prop_assert_eq!(back.msg_type(), msg.msg_type(), "消息类型守恒");
    }

    #[test]
    fn prop_merkle_build_layer_verify_all_pieces(
        data in prop::collection::vec(any::<u8>(), 1..40_000),
        piece_len in prop::sample::select(&[16384u32, 32768u32, 65536u32]),
    ) {
        let (root, layer) = build_layer(&data, piece_len);
        let count = data.len().div_ceil(piece_len as usize);
        prop_assert_eq!(layer.len(), count * 32, "层字节数 = piece 数 × 32");

        let mf = match MerkleFile::from_parts(root, &layer, data.len() as u64, piece_len) {
            Ok(m) => m,
            Err(e) => return Err(TestCaseError::fail(format!("from_parts 拒绝自建层: {}", e))),
        };
        prop_assert_eq!(mf.layer_count(), count as u64, "layer_count = ⌈len/pl⌉");
        let pl = piece_len as usize;
        for i in 0..count {
            let lo = i * pl;
            let hi = ((i + 1) * pl).min(data.len());
            prop_assert!(
                mf.verify_piece(i as u32, &data[lo..hi]),
                "piece {} 原文校验必真 (pl={})",
                i,
                piece_len
            );
        }
        let mut corrupted = data.clone();
        corrupted[0] ^= 0xff;
        prop_assert!(
            !mf.verify_piece(0, &corrupted[..pl.min(corrupted.len())]),
            "单字节翻转后 piece 0 校验必假"
        );

        let mut wrong_root = root;
        wrong_root[0] ^= 1;
        prop_assert!(MerkleFile::from_parts(wrong_root, &layer, data.len() as u64, piece_len).is_err(),
            "根与层不一致被拒绝");
        prop_assert!(MerkleFile::from_parts(root, &layer[..layer.len() - 32], data.len() as u64, piece_len).is_err(),
            "层条目缺失被拒绝");
    }

    #[test]
    fn prop_bucket_step_conservation_and_clamp(
        rate in 1f64..1_000_000.0,
        tokens in 0f64..2_000_000.0,
        elapsed in 0f64..5.0,
        remaining in 0f64..2_000_000.0,
    ) {
        let burst_secs = crate::throttle::BURST_SECS;
        let (tokens2, take, wait_ms) = bucket_step(rate, tokens, elapsed, remaining, burst_secs, 20);
        let cap = rate * burst_secs;
        let clamped = (tokens + elapsed * rate).min(cap);
        prop_assert!(take >= 0.0 && take <= clamped + 1e-9, "take ∈ [0, clamped]");
        prop_assert!(tokens2 >= 0.0 && tokens2 <= cap + 1e-9, "余量钳制在桶容量内");
        let left = remaining - take;
        prop_assert!((take + left - remaining).abs() < 1e-9 * remaining.max(1.0),
            "take + left 守恒 remaining");
        if left <= 0.0 {
            prop_assert_eq!(wait_ms, 0u64, "无剩余即不等待");
        } else {
            prop_assert!(wait_ms >= 1, "有剩余则至少等待 1ms");
        }
    }

    #[test]
    fn prop_superseed_distinct_assignment_and_release(
        num_pieces in 1u32..8,
        n_conns in 1u32..5,
    ) {
        let mut st = SuperSeedState::new(num_pieces);
        let mut seen: BTreeMap<u64, Option<u32>> = BTreeMap::new();
        for c in 0..u64::from(n_conns) {
            let prev = seen.get(&c).copied().flatten();
            let got = st.assign(c, prev);
            if let Some(p) = got {
                prop_assert!(p < num_pieces, "分配片号在界内");
                prop_assert_ne!(Some(p), prev, "换片必不重复宣布上一片");
                for (other, o) in &seen {
                    if *other != c {
                        prop_assert_ne!(o, &Some(p), "两连接不共片");
                    }
                }
            }
            seen.insert(c, got);
            prop_assert_eq!(
                st.allowed(c, got.unwrap_or(u32::MAX)),
                got.is_some(),
                "allowed ⟺ assigned_of"
            );
        }
        let all_assigned = seen.values().all(|v| v.is_some());
        if all_assigned && seen.len() == num_pieces as usize {
            let exhausted = st.assign(9999, None);
            prop_assert_eq!(exhausted, None, "片满且无释放时无可分配");
        }
        let mut st2 = SuperSeedState::new(num_pieces);
        let a0 = st2.assign(0, None);
        let a1 = st2.assign(1, None);
        if let (Some(x), Some(y)) = (a0, a1) {
            prop_assert_ne!(x, y, "双连接首分配互异");
        }
        st2.release(0);
        prop_assert_eq!(st2.assigned_of(0), None, "release 清空占用");
        let a2 = st2.assign(2, None);
        if a0.is_some() && a1.is_some() {
            prop_assert!(a2.is_some(), "释放后必有片可分");
            if let Some(z) = a2 {
                prop_assert!(Some(z) != a1, "重分配不撞在占连接的片");
            }
        }
    }

    #[test]
    fn prop_mktorrent_v1_alignment_and_conservation(
        sizes in prop::collection::vec(0u64..8192, 2..5),
        piece_len in prop::sample::select(&[16384u32, 32768u32]),
        optimize in any::<bool>(),
    ) {
        prop_assume!(sizes.iter().sum::<u64>() > 0);
        let mk = |opt: bool| MktInput {
            name: "t".to_string(),
            version: MetaVersion::V1,
            piece_len,
            announce: None,
            announce_list: Vec::new(),
            private: false,
            files: sizes
                .iter()
                .enumerate()
                .map(|(i, s)| MktFile {
                    rel: format!("a/f{}.bin", i),
                    data: vec![0xa5u8; *s as usize],
                })
                .collect(),
            optimize_alignment: opt,
        };
        let out = match mkt_build(&mk(optimize)) {
            Ok(o) => o,
            Err(e) => return Err(TestCaseError::fail(format!("build 失败: {}", e))),
        };
        let root = match decode_all(&out.bytes) {
            Ok(r) => r,
            Err(e) => return Err(TestCaseError::fail(format!("产物非法 bencode: {}", e.0))),
        };
        let info = root.get("info").expect("info 字典在场");
        let files = info
            .get("files")
            .and_then(BValue::as_list)
            .expect("多文件 files 表在场");
        let pl = u64::from(piece_len);
        let mut acc: u64 = 0;
        let mut real_idx: u64 = 0;
        for f in files {
            let len = u64::try_from(f.get_int("length").expect("length 在场")).unwrap_or(0);
            let path = f.get("path").and_then(BValue::as_list).expect("path 在场");
            let is_pad = path
                .first()
                .and_then(BValue::as_bytes)
                .is_some_and(|b| b == b".pad");
            if is_pad {
                prop_assert!(optimize, "关优化时不产生 .pad 条目");
                prop_assert_eq!(len, pl - acc % pl, "pad 恰补齐 piece 对齐");
                acc += len;
            } else {
                if real_idx > 0 && len > 0 && optimize {
                    prop_assert_eq!(acc % pl, 0, "优化开启时非首实文件起始对齐");
                }
                acc += len;
                real_idx += 1;
            }
        }
        prop_assert_eq!(real_idx, sizes.len() as u64, "实文件数守恒");
        let pieces = info
            .get("pieces")
            .and_then(BValue::as_bytes)
            .expect("pieces 在场");
        prop_assert_eq!(pieces.len() % 20, 0, "pieces 为 20 字节整数倍");
        prop_assert_eq!(
            pieces.len() / 20,
            acc.div_ceil(pl) as usize,
            "piece 数 = ⌈(Σ+pads)/pl⌉"
        );
    }

    #[test]
    fn prop_magnet_classify_prefill_and_percent_identity(
        s in ".*{0,80}",
        hex40 in "[0-9a-f]{40}",
        hex64 in "[0-9a-f]{64}",
    ) {
        let t = s.trim();
        prop_assert_eq!(
            is_bare_40hex(s.as_str()),
            t.len() == 40 && t.chars().all(|c| c.is_ascii_hexdigit()),
            "40hex 判定全域一致"
        );
        prop_assert_eq!(
            is_bare_64hex(s.as_str()),
            t.len() == 64 && t.chars().all(|c| c.is_ascii_hexdigit()),
            "64hex 判定全域一致"
        );
        let link40 = match bare_infohash_prefill(&hex40) {
            Some(m) => m,
            None => return Err(TestCaseError::fail("40hex 预填必 Some")),
        };
        prop_assert_eq!(&link40, &format!("magnet:?xt=urn:btih:{}", hex40), "40hex 预填形态");
        if let MagnetParse::Valid(l) = magnet_parse(&link40) {
            prop_assert_eq!(&l.btih_hex, &hex40, "预填磁力解析 btih 恒等");
            prop_assert!(l.btv2.is_none(), "btih 磁力无 v2 hash");
        } else {
            return Err(TestCaseError::fail("自预填磁力必解析为 Valid"));
        }
        let link64 = match bare_infohash_prefill(&hex64) {
            Some(m) => m,
            None => return Err(TestCaseError::fail("64hex 预填必 Some")),
        };
        prop_assert_eq!(&link64, &format!("magnet:?xt=urn:btmh:1220{}", hex64), "64hex 预填形态");
        if let MagnetParse::Valid(l) = magnet_parse(&link64) {
            prop_assert!(l.btv2.is_some(), "btmh 磁力携带 v2 hash");
            prop_assert_eq!(l.btih_hex.len(), 40, "btmh 磁力 btih 仍 40 位");
        } else {
            return Err(TestCaseError::fail("自预填 btmh 磁力必解析为 Valid"));
        }
        if !s.contains('%') {
            prop_assert_eq!(percent_decode(s.as_str()), s, "无百分号串解码恒等");
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    #[test]
    fn prop_compact_peers4_frame_parse_field_wise(
        peers in prop::collection::vec((any::<u32>(), any::<u16>()), 0..24),
        tail_bytes in 0usize..6,
    ) {
        let mut buf: Vec<u8> = Vec::new();
        for (ip, port) in &peers {
            buf.extend_from_slice(&ip.to_be_bytes());
            buf.extend_from_slice(&port.to_be_bytes());
        }
        buf.extend((0..tail_bytes).map(|i| (i as u8) ^ 0xa5));
        let got = crate::tracker::parse_compact_peers4(&buf);
        prop_assert_eq!(got.len(), peers.len(), "6B 整帧 peer 数守恒，余字节整丢弃");
        for (i, (ip, port)) in peers.iter().enumerate() {
            prop_assert_eq!(
                got[i].ip,
                std::net::IpAddr::V4(std::net::Ipv4Addr::from(*ip)),
                "v4 帧字段逐位对应 (peer={})",
                i
            );
            prop_assert_eq!(got[i].port, *port, "port 逐位对应 (peer={})", i);
        }
    }

    #[test]
    fn prop_compact_peers6_frame_parse_field_wise(
        peers in prop::collection::vec(
            (prop::collection::vec(any::<u8>(), 16..=16), any::<u16>()),
            0..12,
        ),
        tail_bytes in 0usize..18,
    ) {
        let mut buf: Vec<u8> = Vec::new();
        for (ip, port) in &peers {
            buf.extend_from_slice(ip);
            buf.extend_from_slice(&port.to_be_bytes());
        }
        buf.extend((0..tail_bytes).map(|i| (i as u8) ^ 0x3c));
        let got = crate::tracker::parse_compact_peers6(&buf);
        prop_assert_eq!(got.len(), peers.len(), "18B 整帧 peer 数守恒，余字节整丢弃");
        for (i, (ip, port)) in peers.iter().enumerate() {
            let octets: [u8; 16] = ip.clone().try_into().unwrap();
            prop_assert_eq!(
                got[i].ip,
                std::net::IpAddr::V6(std::net::Ipv6Addr::from(octets)),
                "v6 帧字段逐位对应 (peer={})",
                i
            );
            prop_assert_eq!(got[i].port, *port, "port 逐位对应 (peer={})", i);
        }
    }

    #[test]
    fn prop_bencode_decode_lenient_key_order_and_last_wins(
        k1 in "[a-z]{1,6}",
        k2 in "[A-Z]{1,6}",
        v1 in any::<i64>(),
        v2 in any::<i64>(),
        v3 in any::<i64>(),
    ) {
        let enc_int = |v: i64| format!("i{}e", v).into_bytes();
        let enc_entry = |k: &str, v: i64| -> Vec<u8> {
            let mut e = format!("{}:", k.len()).into_bytes();
            e.extend_from_slice(k.as_bytes());
            e.extend(enc_int(v));
            e
        };
        let frame = |parts: &[Vec<u8>]| -> Vec<u8> {
            let mut out = vec![b'd'];
            for p in parts {
                out.extend_from_slice(p);
            }
            out.push(b'e');
            out
        };
        let (k1_before_k2, swapped_frame) = {
            let a = enc_entry(&k1, v1);
            let b = enc_entry(&k2, v2);
            let ordered = k1.as_bytes() < k2.as_bytes();
            let f = if ordered {
                frame(&[a.clone(), b.clone()])
            } else {
                frame(&[b, a])
            };
            (ordered, f)
        };
        let decoded = decode_all(&swapped_frame)
            .map_err(|e| TestCaseError::fail(format!("乱序键帧被拒: {}", e.0)))?;
        let BValue::Dict(m) = &decoded else {
            return Err(TestCaseError::fail("字典帧解码为 Dict"));
        };
        prop_assert_eq!(m.len(), 2, "两键均被接收（键序任意合法）");
        let k1v = m.get(k1.as_bytes()).ok_or_else(|| TestCaseError::fail("k1 缺失"))?;
        let k2v = m.get(k2.as_bytes()).ok_or_else(|| TestCaseError::fail("k2 缺失"))?;
        prop_assert_eq!(k1v, &BValue::Int(v1), "k1 值守恒（乱序={}）", k1_before_k2);
        prop_assert_eq!(k2v, &BValue::Int(v2), "k2 值守恒");
        if k1 != k2 {
            let dup_frame = frame(&[enc_entry(&k1, v1), enc_entry(&k1, v3)]);
            let decoded_dup = decode_all(&dup_frame)
                .map_err(|e| TestCaseError::fail(format!("重复键帧被拒: {}", e.0)))?;
            let BValue::Dict(m2) = &decoded_dup else {
                return Err(TestCaseError::fail("重复键帧解码为 Dict"));
            };
            prop_assert_eq!(m2.len(), 1, "重复键合并为单条目");
            prop_assert_eq!(
                m2.get(k1.as_bytes()),
                Some(&BValue::Int(v3)),
                "同键后者覆盖"
            );
        }
    }

    #[test]
    fn prop_seq_lt_wrap_distance_semantics(
        a in any::<u16>(),
        d in 1u16..=0x7FFF,
    ) {
        let b = a.wrapping_add(d);
        prop_assert!(crate::utp::seq_lt(a, b), "前方 1..=0x7FFF 步判序为真");
        prop_assert!(!crate::utp::seq_lt(b, a), "反向距离落入后方带判假");
        prop_assert!(!crate::utp::seq_lt(a, a), "零距恒假");
        let far = a.wrapping_add(0x8000);
        prop_assert!(crate::utp::seq_lt(a, far), "0x8000 距离按实现口径判真（真域含歧义界）");
        let back = a.wrapping_sub(d);
        prop_assert!(!crate::utp::seq_lt(a, back), "后方 1..=0x7FFF 步判假");
        let mut prev = a;
        for _ in 0..8u16 {
            let nxt = prev.wrapping_add(d);
            prop_assert!(crate::utp::seq_lt(prev, nxt), "链式步进逐序为真");
            prev = nxt;
        }
    }

    #[test]
    fn prop_tracker_url_parse_scheme_classify_and_pass_through(
        host in "[a-z0-9.]{2,12}",
        port in 1u16..=65535,
    ) {
        let mk = |scheme: &str| format!("{scheme}://{host}:{port}/ann");
        let cases = [
            (mk("http"), "http"),
            (mk("https"), "http"),
            (mk("ws"), "ws"),
            (mk("wss"), "ws"),
            (mk("udp"), "udp"),
        ];
        for (url, family) in cases {
            let parsed = crate::model::TrackerUrl::parse(&url)
                .ok_or_else(|| TestCaseError::fail(format!("合法 URL 被拒: {}", url)))?;
            let fam = match &parsed {
                crate::model::TrackerUrl::Http(s) => {
                    prop_assert_eq!(s, &url, "原文透传 (url={})", url);
                    "http"
                }
                crate::model::TrackerUrl::Ws(s) => {
                    "ws"
                }
                crate::model::TrackerUrl::Udp(s) => {
                    prop_assert_eq!(s, &url, "原文透传 (url={})", url);
                    "udp"
                }
            };
            prop_assert_eq!(fam, family, "scheme 归类 (url={})", url);
        }
        prop_assert!(
            crate::model::TrackerUrl::parse(&format!("udp://{host}")).is_none(),
            "udp 缺端口拒绝"
        );
        prop_assert!(
            crate::model::TrackerUrl::parse(&format!("udp://{host}:0")).is_none(),
            "udp 零端口拒绝"
        );
        prop_assert!(
            crate::model::TrackerUrl::parse(&format!("ftp://{host}:{port}")).is_none(),
            "白名单外 scheme 拒绝"
        );
        prop_assert!(crate::model::TrackerUrl::parse("http://").is_none(), "空 authority 拒绝");
        prop_assert!(
            crate::model::TrackerUrl::parse(&format!("HTTP://{host}:{port}")).is_some(),
            "scheme 大小写不敏感"
        );
    }
}
