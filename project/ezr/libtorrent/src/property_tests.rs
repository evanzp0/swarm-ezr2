use proptest::prelude::*;

use crate::model::{BtFile, BtPartialBlock, BtPartialPiece, BtSidecar};
use crate::proxy::{proxy_fingerprint, ProxyEndpoint, ProxyKind};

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
            .map(|nm| BtFile { path: format!("tor/{nm}"), size: 4, selected: true })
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
