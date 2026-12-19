use std::collections::BTreeMap;

use sha1::{Digest, Sha1};

use crate::bencode::{self, BValue};
use crate::merkle::build_layer;
use crate::metainfo::{MetaVersion, TorrentMeta};
use crate::BtError;

#[derive(Clone, Debug)]
pub struct MktFile {
    pub rel: String,
    pub data: Vec<u8>,
}

#[derive(Clone, Debug)]
pub struct MktInput {
    pub name: String,
    pub version: MetaVersion,
    pub piece_len: u32,
    pub announce: Option<String>,
    pub announce_list: Vec<String>,
    pub private: bool,
    pub files: Vec<MktFile>,
    pub optimize_alignment: bool,
}

pub struct MktOutput {
    pub bytes: Vec<u8>,
    pub meta: TorrentMeta,
}

#[derive(Debug)]
enum Node {
    Dir(BTreeMap<Vec<u8>, Node>),
    Leaf { size: u64, rel: String },
}

fn split_rel(rel: &str) -> Result<Vec<&str>, BtError> {
    let segs: Vec<&str> = rel.split('/').collect();
    if rel.is_empty() || segs.iter().any(|s| s.is_empty() || *s == "." || *s == "..") {
        return Err(BtError::Meta(format!("mktorrent 非法相对路径：{rel}")));
    }
    Ok(segs)
}

fn insert_tree(
    root: &mut BTreeMap<Vec<u8>, Node>,
    segs: &[&str],
    size: u64,
    rel: &str,
) -> Result<(), BtError> {
    let mut cur = root;
    for (i, seg) in segs.iter().enumerate() {
        let key = seg.as_bytes().to_vec();
        if i + 1 == segs.len() {
            match cur.get(&key) {
                Some(Node::Leaf { .. }) => {
                    return Err(BtError::Meta(format!("mktorrent 路径冲突：{rel}")))
                }
                Some(Node::Dir(_)) => {
                    return Err(BtError::Meta(format!("mktorrent 路径冲突：{rel}")))
                }
                None => {}
            }
            cur.insert(
                key,
                Node::Leaf {
                    size,
                    rel: rel.to_string(),
                },
            );
            return Ok(());
        }
        let entry = cur.entry(key).or_insert_with(|| Node::Dir(BTreeMap::new()));
        match entry {
            Node::Dir(children) => cur = children,
            Node::Leaf { rel: taken, .. } => {
                return Err(BtError::Meta(format!(
                    "mktorrent 路径冲突：{rel} 与 {taken}"
                )))
            }
        }
    }
    Ok(())
}

type TreeEntry = (String, u64, Vec<String>);

fn tree_files(node: &BTreeMap<Vec<u8>, Node>, prefix: &mut Vec<String>, out: &mut Vec<TreeEntry>) {
    for (k, v) in node {
        let seg = String::from_utf8_lossy(k).into_owned();
        match v {
            Node::Dir(children) => {
                prefix.push(seg);
                tree_files(children, prefix, out);
                prefix.pop();
            }
            Node::Leaf { size, rel } => {
                let mut segs = prefix.clone();
                segs.push(seg);
                out.push((rel.clone(), *size, segs));
            }
        }
    }
}

fn build_tree_bvalue(node: &BTreeMap<Vec<u8>, Node>, roots: &BTreeMap<String, [u8; 32]>) -> BValue {
    let mut out = BTreeMap::new();
    for (k, v) in node {
        let value = match v {
            Node::Dir(children) => build_tree_bvalue(children, roots),
            Node::Leaf { size, rel } => {
                let mut inner = BTreeMap::new();
                inner.insert(b"length".to_vec(), BValue::Int(*size as i64));
                if let Some(r) = roots.get(rel) {
                    inner.insert(b"pieces root".to_vec(), BValue::Bytes(r.to_vec()));
                }
                BValue::Dict(std::iter::once((Vec::new(), BValue::Dict(inner))).collect())
            }
        };
        out.insert(k.clone(), value);
    }
    BValue::Dict(out)
}

pub fn build(input: &MktInput) -> Result<MktOutput, BtError> {
    if input.name.is_empty() {
        return Err(BtError::Meta("mktorrent 缺 name".into()));
    }
    if input.files.is_empty() {
        return Err(BtError::Meta("mktorrent 至少一个输入文件".into()));
    }
    if !input.piece_len.is_power_of_two() {
        return Err(BtError::Meta("mktorrent piece length 必须为 2 的幂".into()));
    }
    if input.version != MetaVersion::V1 && input.piece_len < crate::merkle::V2_BLOCK_LEN {
        return Err(BtError::Meta(
            "v2 piece length 必须为 16KiB 及以上的 2 的幂".into(),
        ));
    }

    let mut tree = BTreeMap::new();
    for f in &input.files {
        let segs = split_rel(&f.rel)?;
        insert_tree(&mut tree, &segs, f.data.len() as u64, &f.rel)?;
    }
    let mut ordered: Vec<TreeEntry> = Vec::new();
    tree_files(&tree, &mut Vec::new(), &mut ordered);
    let single_root = tree.len() == 1 && matches!(tree.values().next(), Some(Node::Leaf { .. }));
    let data_of: BTreeMap<&str, &[u8]> = input
        .files
        .iter()
        .map(|f| (f.rel.as_str(), f.data.as_slice()))
        .collect();

    let pl = u64::from(input.piece_len);
    let want_pads = match input.version {
        MetaVersion::V2 => false,
        MetaVersion::V1 => input.optimize_alignment,
        MetaVersion::Hybrid => true,
    };
    let mut pads: Vec<u64> = Vec::new();
    let mut stream: Vec<u8> = Vec::new();
    let mut acc = 0u64;
    for (i, (rel, size, _segs)) in ordered.iter().enumerate() {
        if i > 0 && want_pads && *size > 0 && !acc.is_multiple_of(pl) {
            let pad = pl - acc % pl;
            pads.push(pad);
            stream.resize(stream.len() + pad as usize, 0u8);
            acc += pad;
        }
        let bytes = data_of.get(rel.as_str()).copied().unwrap_or(&[]);
        debug_assert_eq!(bytes.len() as u64, *size);
        stream.extend_from_slice(bytes);
        acc += *size;
    }

    let mut piece_layers: BTreeMap<[u8; 32], Vec<u8>> = BTreeMap::new();
    let mut roots: BTreeMap<String, [u8; 32]> = BTreeMap::new();
    if input.version != MetaVersion::V1 {
        for (rel, size, _segs) in &ordered {
            if *size == 0 {
                continue;
            }
            let bytes = data_of.get(rel.as_str()).copied().unwrap_or(&[]);
            let (root, layer) = build_layer(bytes, input.piece_len);
            roots.insert(rel.clone(), root);
            if *size > pl {
                piece_layers.insert(root, layer);
            }
        }
    }

    let mut pieces: Vec<u8> = Vec::new();
    if input.version != MetaVersion::V2 {
        let chunks: Vec<&[u8]> = if stream.is_empty() {
            vec![&stream]
        } else {
            stream.chunks(pl as usize).collect()
        };
        for chunk in chunks {
            let mut h = Sha1::new();
            h.update(chunk);
            pieces.extend_from_slice(&h.finalize());
        }
    }

    let mut info = BTreeMap::new();
    info.insert(
        b"name".to_vec(),
        BValue::Bytes(input.name.clone().into_bytes()),
    );
    info.insert(
        b"piece length".to_vec(),
        BValue::Int(i64::from(input.piece_len)),
    );
    if input.version != MetaVersion::V1 {
        info.insert(b"meta version".to_vec(), BValue::Int(2));
        let tree_bv = build_tree_bvalue(&tree, &roots);
        info.insert(b"file tree".to_vec(), tree_bv);
    }
    if input.version != MetaVersion::V2 {
        info.insert(b"pieces".to_vec(), BValue::Bytes(pieces));
        if single_root {
            info.insert(b"length".to_vec(), BValue::Int(ordered[0].1 as i64));
        } else {
            let mut fl: Vec<BValue> = Vec::new();
            let mut pad_iter = pads.iter();
            for (i, (_rel, size, segs)) in ordered.iter().enumerate() {
                if i > 0 && want_pads && *size > 0 {
                    if let Some(&pad) = pad_iter.next() {
                        let mut m = BTreeMap::new();
                        m.insert(b"length".to_vec(), BValue::Int(pad as i64));
                        m.insert(
                            b"path".to_vec(),
                            BValue::List(vec![
                                BValue::Bytes(b".pad".to_vec()),
                                BValue::Bytes(pad.to_string().into_bytes()),
                            ]),
                        );
                        m.insert(b"attr".to_vec(), BValue::Bytes(b"p".to_vec()));
                        fl.push(BValue::Dict(m));
                    }
                }
                let path_segs: Vec<BValue> = segs
                    .iter()
                    .map(|s| BValue::Bytes(s.as_bytes().to_vec()))
                    .collect();
                let mut m = BTreeMap::new();
                m.insert(b"length".to_vec(), BValue::Int(*size as i64));
                m.insert(b"path".to_vec(), BValue::List(path_segs));
                fl.push(BValue::Dict(m));
            }
            info.insert(b"files".to_vec(), BValue::List(fl));
        }
    }
    if input.private {
        info.insert(b"private".to_vec(), BValue::Int(1));
    }

    let mut root_dict = BTreeMap::new();
    if let Some(a) = input.announce.as_ref() {
        root_dict.insert(b"announce".to_vec(), BValue::Bytes(a.clone().into_bytes()));
    }
    if !input.announce_list.is_empty() {
        let tiers: Vec<BValue> = input
            .announce_list
            .iter()
            .map(|u| BValue::List(vec![BValue::Bytes(u.clone().into_bytes())]))
            .collect();
        root_dict.insert(b"announce-list".to_vec(), BValue::List(tiers));
    }
    if input.version != MetaVersion::V1 {
        let layers_bv = BValue::Dict(
            piece_layers
                .iter()
                .map(|(k, v)| (k.to_vec(), BValue::Bytes(v.clone())))
                .collect(),
        );
        root_dict.insert(b"piece layers".to_vec(), layers_bv);
    }
    root_dict.insert(b"info".to_vec(), BValue::Dict(info));
    let bytes = bencode::encode(&BValue::Dict(root_dict));
    let meta = TorrentMeta::parse(&bytes)?;
    Ok(MktOutput { bytes, meta })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::metainfo::{is_pad_path, MetaVersion as MV};

    fn data_of(len: usize, seed: u8) -> Vec<u8> {
        (0..len).map(|i| (i as u8).wrapping_add(seed)).collect()
    }

    fn input(version: MV, files: Vec<(&str, Vec<u8>)>) -> MktInput {
        MktInput {
            name: "root".into(),
            version,
            piece_len: 16 * 1024,
            announce: Some("http://t/ann".into()),
            announce_list: vec!["udp://t2:6969".into()],
            private: false,
            optimize_alignment: true,
            files: files
                .into_iter()
                .map(|(rel, data)| MktFile {
                    rel: rel.into(),
                    data,
                })
                .collect(),
        }
    }

    #[test]
    fn v1_single_round_trip_and_verify() {
        let d = data_of(50_000, 1);
        let out = build(&input(MV::V1, vec![("a.bin", d.clone())])).unwrap();
        let m = &out.meta;
        assert_eq!(m.meta_version, MV::V1);
        assert_eq!(m.files.len(), 1);
        assert_eq!(m.files[0].path, "root");
        assert_eq!(m.pieces.len(), 4);
        assert_eq!(m.announce.as_deref(), Some("http://t/ann"));
        assert_eq!(m.announce_list, vec!["udp://t2:6969".to_string()]);
        for (p, chunk) in d.chunks(16 * 1024).enumerate() {
            assert!(m.verify_piece(p as u32, chunk), "v1 piece {p}");
        }
    }

    #[test]
    fn v1_multi_files_list_round_trip() {
        let d1 = data_of(100, 2);
        let d2 = data_of(150, 3);
        let mut i = input(MV::V1, vec![("b.bin", d2.clone()), ("a/1.bin", d1.clone())]);
        i.optimize_alignment = false;
        let out = build(&i).unwrap();
        let m = &out.meta;
        assert_eq!(m.files.len(), 2, "v1 关闭优化对齐 = BEP-3 直列形态");
        assert_eq!(m.files[0].path, "root/a/1.bin", "树序");
        assert_eq!(m.files[1].path, "root/b.bin");
        let mut stream = Vec::new();
        for f in &m.files {
            let d = if f.path.ends_with("1.bin") { &d1 } else { &d2 };
            stream.extend_from_slice(d);
        }
        for (p, chunk) in stream.chunks(16 * 1024).enumerate() {
            assert!(m.verify_piece(p as u32, chunk), "v1 piece {p}");
        }
    }

    #[test]
    fn v2_single_multi_piece_has_layer_and_truncated_infohash() {
        use sha2::{Digest, Sha256};
        let d = data_of(50_000, 2);
        let out = build(&input(MV::V2, vec![("v2.bin", d.clone())])).unwrap();
        let m = &out.meta;
        assert_eq!(m.meta_version, MV::V2);
        assert_eq!(m.pieces, Vec::<[u8; 20]>::new());
        assert_eq!(m.piece_layers.len(), 1, "多 piece 文件必须有层条目");
        let mut h = Sha256::new();
        h.update(&m.info_bytes);
        let full: [u8; 32] = h.finalize().into();
        let mut t = [0u8; 20];
        t.copy_from_slice(&full[..20]);
        assert_eq!(m.infohash, t);
        for (p, chunk) in d.chunks(16 * 1024).enumerate() {
            assert!(m.verify_piece(p as u32, chunk), "v2 piece {p}");
        }
    }

    #[test]
    fn v2_single_piece_file_omits_layer_entry() {
        let d = data_of(100, 3);
        let out = build(&input(MV::V2, vec![("tiny.bin", d.clone())])).unwrap();
        let m = &out.meta;
        assert_eq!(
            m.piece_layers.len(),
            0,
            "BEP-52：≤piece 文件不入 piece layers"
        );
        assert!(m.v2_verify.is_some());
        assert!(m.verify_piece(0, &d));
    }

    #[test]
    fn v2_multi_file_tree_order_and_verify() {
        let d1 = data_of(40_000, 4);
        let d2 = data_of(300, 5);
        let out = build(&input(
            MV::V2,
            vec![("b.bin", d2.clone()), ("a/1.bin", d1.clone())],
        ))
        .unwrap();
        let m = &out.meta;
        assert_eq!(m.v2_files.len(), 2);
        assert_eq!(m.v2_files[0].path, "root/a/1.bin", "树序 = bencode 字典序");
        assert_eq!(m.v2_files[1].path, "root/b.bin");
        let v = m.v2_verify.as_ref().unwrap();
        assert!(v.verify_piece(0, &d1[0..16 * 1024], false));
        assert!(v.verify_piece(2, &d1[2 * 16 * 1024..], false));
        assert!(v.verify_piece(3, &d2, false));
        assert!(!v.verify_piece(4, &d2, false));
    }

    #[test]
    fn hybrid_pads_align_files_and_both_hashes_verify() {
        let d1 = data_of(40_000, 6);
        let d2 = data_of(30_000, 7);
        let out = build(&input(
            MV::Hybrid,
            vec![("a.bin", d1.clone()), ("b.bin", d2.clone())],
        ))
        .unwrap();
        let m = &out.meta;
        assert_eq!(m.meta_version, MV::Hybrid);
        assert_eq!(m.pieces.len(), 5, "40000+9152pad+30000 共 79152B → 5 piece");
        let pads: Vec<&crate::metainfo::TorrentFile> =
            m.files.iter().filter(|f| is_pad_path(&f.path)).collect();
        assert_eq!(pads.len(), 1, "a.bin 40000 未对齐 → 一块 pad");
        assert_eq!(pads[0].length, 16_384 - 40_000 % 16_384);
        assert!(pads[0].path.contains(".pad/"));
        let mut acc = 0u64;
        for f in &m.files {
            if is_pad_path(&f.path) {
                acc += f.length;
            } else {
                assert_eq!(acc % 16_384, 0, "文件起点 {acc} 必须 piece 对齐");
                acc += f.length;
            }
        }
        let mut stream: Vec<u8> = Vec::new();
        for f in &m.files {
            if is_pad_path(&f.path) {
                stream.resize(stream.len() + f.length as usize, 0u8);
            } else {
                let d = if f.path.ends_with("a.bin") { &d1 } else { &d2 };
                stream.extend_from_slice(d);
            }
        }
        for (p, chunk) in stream.chunks(16 * 1024).enumerate() {
            assert!(m.verify_piece(p as u32, chunk), "hybrid piece {p} 双重校验");
        }
        assert_eq!(m.piece_layers.len(), 2, "两个文件均 >piece，各一条层");
    }

    #[test]
    fn hybrid_single_file_no_pad() {
        let d = data_of(20_000, 8);
        let out = build(&input(MV::Hybrid, vec![("solo.bin", d.clone())])).unwrap();
        let m = &out.meta;
        assert_eq!(m.files.len(), 1);
        assert_eq!(m.pieces.len(), 2);
        for (p, chunk) in d.chunks(16 * 1024).enumerate() {
            assert!(m.verify_piece(p as u32, chunk));
        }
    }

    #[test]
    fn hybrid_zero_length_file_pads_before_it() {
        let d1 = data_of(20_000, 9);
        let out = build(&input(
            MV::Hybrid,
            vec![
                ("a.bin", d1.clone()),
                ("empty.bin", Vec::new()),
                ("c.bin", data_of(100, 10)),
            ],
        ))
        .unwrap();
        let m = &out.meta;
        let pads: Vec<&crate::metainfo::TorrentFile> =
            m.files.iter().filter(|f| is_pad_path(&f.path)).collect();
        assert_eq!(pads.len(), 1, "树序 a→c→empty：仅未对齐非空文件 c 前一块 pad（RC_2_1 add_pad_file fe.size>0 锚点：空文件前不插 pad）");
        assert_eq!(pads[0].length, 16_384 - 20_000 % 16_384);
        assert!(pads[0].attrs.pad, "pad 条目必须携带 attr p（BEP-47）");
        let zero = m
            .files
            .iter()
            .find(|f| f.path.ends_with("empty.bin"))
            .expect("空文件入 files 列表");
        assert_eq!(zero.length, 0);
        assert_eq!(
            m.v2_files.iter().filter(|f| f.length == 0).count(),
            1,
            "空文件入 v2 树（无 pieces root）"
        );
    }

    #[test]
    fn v1_optimize_alignment_pads_unaligned_files_with_attr_p() {
        let d1 = data_of(40_000, 21);
        let d2 = data_of(30_000, 22);
        let out = build(&input(
            MV::V1,
            vec![("a.bin", d1.clone()), ("b.bin", d2.clone())],
        ))
        .unwrap();
        let m = &out.meta;
        assert_eq!(m.meta_version, MV::V1);
        let pads: Vec<&crate::metainfo::TorrentFile> =
            m.files.iter().filter(|f| f.is_pad_file()).collect();
        assert_eq!(pads.len(), 1, "a.bin 40000 未对齐 → 一块 pad");
        assert_eq!(pads[0].length, 16_384 - 40_000 % 16_384);
        assert!(
            pads[0].path.starts_with("root/.pad/"),
            "pad 路径 = name/.pad/<pad_len>（BEP-47 推荐形态）"
        );
        assert!(pads[0].attrs.pad, "v1 pad 条目 attr p");
        let mut acc = 0u64;
        for f in &m.files {
            if f.is_pad_file() {
                assert!(f.attrs.pad);
                acc += f.length;
            } else {
                assert_eq!(acc % 16_384, 0, "文件起点 piece 对齐");
                acc += f.length;
            }
        }
        let mut stream: Vec<u8> = Vec::new();
        for f in &m.files {
            if f.is_pad_file() {
                stream.resize(stream.len() + f.length as usize, 0u8);
            } else {
                let d = if f.path.ends_with("a.bin") { &d1 } else { &d2 };
                stream.extend_from_slice(d);
            }
        }
        for (p, chunk) in stream.chunks(16 * 1024).enumerate() {
            assert!(m.verify_piece(p as u32, chunk), "v1 piece {p} 校验");
        }
    }

    #[test]
    fn v1_without_optimize_alignment_has_no_pads() {
        let d1 = data_of(40_000, 23);
        let d2 = data_of(30_000, 24);
        let mut i = input(MV::V1, vec![("a.bin", d1.clone()), ("b.bin", d2.clone())]);
        i.optimize_alignment = false;
        let out = build(&i).unwrap();
        let m = &out.meta;
        assert!(
            m.files.iter().all(|f| !f.is_pad_file()),
            "v1 关闭优化对齐 = BEP-3 直列形态"
        );
        let mut stream = Vec::new();
        stream.extend_from_slice(&d1);
        stream.extend_from_slice(&d2);
        for (p, chunk) in stream.chunks(16 * 1024).enumerate() {
            assert!(m.verify_piece(p as u32, chunk));
        }
    }

    #[test]
    fn invalid_inputs_rejected() {
        assert!(build(&input(MV::V1, vec![])).is_err(), "空文件集");
        let mut small_piece = input(MV::V2, vec![("a", data_of(10, 1))]);
        small_piece.piece_len = 8 * 1024;
        assert!(build(&small_piece).is_err(), "v2 piece < 16KiB");
        let mut bad = input(MV::V2, vec![("a", data_of(10, 1))]);
        bad.piece_len = 20_000;
        assert!(build(&bad).is_err(), "非 2 的幂");
        assert!(
            build(&input(MV::V1, vec![("/abs", data_of(1, 1))])).is_err(),
            "空段"
        );
        assert!(
            build(&input(MV::V1, vec![("../up", data_of(1, 1))])).is_err(),
            ".."
        );
        assert!(
            build(&input(
                MV::V1,
                vec![("a", data_of(1, 1)), ("a/b", data_of(1, 1))]
            ))
            .is_err(),
            "文件/目录冲突"
        );
        assert!(
            build(&input(
                MV::V1,
                vec![("a", data_of(1, 1)), ("a", data_of(2, 1))]
            ))
            .is_err(),
            "重复路径"
        );
        let mut no_name = input(MV::V1, vec![("a", data_of(1, 1))]);
        no_name.name = String::new();
        assert!(build(&no_name).is_err());
    }

    #[test]
    fn private_flag_emitted() {
        let mut i = input(MV::V1, vec![("a", data_of(10, 11))]);
        i.private = true;
        let out = build(&i).unwrap();
        assert!(out.meta.private);
        assert!(out.bytes.windows(7).any(|w| w == b"private"));
    }
}
