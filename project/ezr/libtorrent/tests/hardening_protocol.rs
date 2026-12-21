use std::net::{Ipv4Addr, SocketAddr};

use libtorrent::bencode::{decode, BValue};
use libtorrent::holepunch::{
    encode_holepunch, parse_holepunch, HolepunchError, HolepunchMsg, MP_RENDEZVOUS,
};
use libtorrent::magnet::{parse as magnet_parse, percent_decode, MagnetParse};
use libtorrent::merkle::{fold_root, leaf, MerkleFile, V2_BLOCK_LEN, ZERO_LEAF};
use libtorrent::superseed::SuperSeedState;

fn v4(a: u8, b: u8, c: u8, d: u8, port: u16) -> SocketAddr {
    SocketAddr::new(IpAddr::V4(Ipv4Addr::new(a, b, c, d)), port)
}

use std::net::IpAddr;

fn block(n: usize) -> Vec<u8> {
    (0..V2_BLOCK_LEN as usize)
        .map(|i| ((i * 7 + n) % 251) as u8)
        .collect()
}

#[test]
fn superseed_hard_scan_starts_at_cursor_with_free_earlier_piece() {
    let mut ss = SuperSeedState::new(4);
    assert_eq!(ss.assign(1, None), Some(0));
    assert_eq!(ss.assign(2, None), Some(1));
    ss.release(1);
    assert_eq!(ss.assign(3, None), Some(2));
}

#[test]
fn superseed_hard_cursor_advances_past_released_piece() {
    let mut ss = SuperSeedState::new(2);
    assert_eq!(ss.assign(1, None), Some(0));
    ss.release(1);
    assert_eq!(ss.assign(2, None), Some(1));
}

#[test]
fn holepunch_hard_labels_exact() {
    assert_eq!(HolepunchError::NoSuchPeer.label(), "NoSuchPeer");
    assert_eq!(HolepunchError::NotConnected.label(), "NotConnected");
    assert_eq!(HolepunchError::NoSupport.label(), "NoSupport");
    assert_eq!(HolepunchError::NoSelf.label(), "NoSelf");
    assert_eq!(HolepunchError::Other(7).label(), "Other");
}

#[test]
fn holepunch_hard_two_byte_payload_exact_error() {
    let err = parse_holepunch(&[MP_RENDEZVOUS, 0x00]).unwrap_err();
    assert_eq!(
        err.to_string(),
        "peer 协议错误：holepunch 载荷长度非法：12 期望，实际 2"
    );
}

#[test]
fn holepunch_hard_err_code_high_bytes_roundtrip() {
    let m = HolepunchMsg::Error(v4(10, 0, 0, 1, 1), HolepunchError::Other(0x0001_0002));
    let dec = parse_holepunch(&encode_holepunch(&m)).unwrap();
    assert_eq!(dec, m);
    match dec {
        HolepunchMsg::Error(_, e) => assert_eq!(e.code(), 0x0001_0002),
        other => panic!("期望 Error 消息，实际 {other:?}"),
    }
}

#[test]
fn merkle_hard_fold_root_pads_to_pow2() {
    let leaves: Vec<[u8; 32]> = (0..5).map(|i| leaf(&block(i))).collect();
    let mut padded = leaves.clone();
    padded.extend_from_slice(&[ZERO_LEAF; 3]);
    assert_eq!(fold_root(&leaves), fold_root(&padded));
}

#[test]
fn merkle_hard_blocks_per_piece_and_layer_pad() {
    let piece_len = V2_BLOCK_LEN;
    let mut data = Vec::new();
    for i in 0..16 {
        data.extend_from_slice(&block(i));
    }
    data.extend_from_slice(&vec![0xABu8; 1000]);
    let n_blocks = data.len().div_ceil(V2_BLOCK_LEN as usize) as u64;
    assert_eq!(n_blocks, 17);
    let mut leaves: Vec<[u8; 32]> = Vec::new();
    for c in data.chunks(V2_BLOCK_LEN as usize) {
        leaves.push(leaf(c));
    }
    let mut level = leaves.clone();
    level.extend_from_slice(&[ZERO_LEAF; 15]);
    let root = fold_root(&level);
    let mut layer_bytes = Vec::new();
    for h in &leaves {
        layer_bytes.extend_from_slice(h);
    }
    let mf = MerkleFile::from_parts(root, &layer_bytes, data.len() as u64, piece_len).unwrap();
    assert_eq!(mf.blocks_per_piece(), 1);
    assert_eq!(mf.layer_count(), 17);
}

#[test]
fn merkle_hard_partial_last_piece_verify_and_piece_len() {
    let piece_len = 4 * V2_BLOCK_LEN;
    let p0 = {
        let mut d = Vec::new();
        for i in 0..4 {
            d.extend_from_slice(&block(i));
        }
        d
    };
    let p1 = vec![0xCDu8; 1000];
    let file_len = (p0.len() + p1.len()) as u64;
    let h0 = fold_root(&[
        leaf(&p0[0..16384]),
        leaf(&p0[16384..32768]),
        leaf(&p0[32768..49152]),
        leaf(&p0[49152..65536]),
    ]);
    let h1 = fold_root(&[leaf(&p1), ZERO_LEAF, ZERO_LEAF, ZERO_LEAF]);
    let mf = MerkleFile {
        root: [9u8; 32],
        layer: vec![h0, h1],
        file_len,
        piece_len,
    };
    assert!(mf.verify_piece(0, &p0));
    assert!(mf.verify_piece(1, &p1));
    assert!(!mf.verify_piece(2, &p0));
    assert_eq!(mf.file_piece_len(0), 65536);
    assert_eq!(mf.file_piece_len(1), 1000);
}

#[test]
fn merkle_hard_split_layer_rejects_nonmultiple() {
    let layer33 = vec![0x55u8; 33];
    let err = MerkleFile::from_parts([0u8; 32], &layer33, 16384, V2_BLOCK_LEN).unwrap_err();
    assert!(err.to_string().contains("长度非 32 的倍数"), "实际 {err}");
}

#[test]
fn merkle_hard_empty_layer_rejected_exact() {
    let err = MerkleFile::from_parts([9u8; 32], &[], 0, V2_BLOCK_LEN).unwrap_err();
    assert_eq!(
        err.to_string(),
        "种子元数据无效：piece layers 长度非 32 的倍数"
    );
}

#[test]
fn bencode_hard_nested_list_consumed_exact() {
    let (v, n) = decode(b"ll4:spamee").unwrap();
    assert_eq!(n, 10);
    let list = v.as_list().unwrap();
    assert_eq!(list.len(), 1);
    let inner = list[0].as_list().unwrap();
    assert_eq!(inner.len(), 1);
    assert_eq!(inner[0].as_bytes().unwrap(), b"spam");
}

#[test]
fn bencode_hard_leading_zero_rules() {
    let (v, n) = decode(b"0:").unwrap();
    assert_eq!(n, 2);
    assert_eq!(v, BValue::Bytes(Vec::new()));
    let err = decode(b"00:").unwrap_err();
    assert_eq!(err.to_string(), "字节串长度前导零：00");
}

#[test]
fn bencode_hard_invalid_start_exact_error() {
    let err = decode(b"z").unwrap_err();
    assert_eq!(err.to_string(), "位置 0 非法 bencode 起始字节 Some(122)");
}

#[test]
fn magnet_hard_hex_nibble_overlap_exact() {
    let mut hex = String::from("ff");
    hex.push_str(&"00".repeat(19));
    let link = magnet_parse(&format!("magnet:?xt=urn:btih:{hex}"));
    match link {
        MagnetParse::Valid(l) => assert_eq!(l.btih[0], 0xFF),
        other => panic!("期望有效磁力，实际 {other:?}"),
    }
    let mut hex2 = String::from("ff");
    hex2.push_str(&"00".repeat(31));
    let link2 = magnet_parse(&format!("magnet:?xt=urn:btmh:1220{hex2}"));
    match link2 {
        MagnetParse::Valid(l) => {
            let v2 = l.btv2.unwrap();
            assert_eq!(v2[0], 0xFF);
            assert_eq!(&v2[..20], &l.btih[..]);
        }
        other => panic!("期望有效磁力，实际 {other:?}"),
    }
}

#[test]
fn magnet_hard_percent_decode_exact() {
    assert_eq!(percent_decode("magnet%20link"), "magnet link");
    assert_eq!(percent_decode("%41xyz"), "Axyz");
    assert_eq!(percent_decode("%AA"), "\u{FFFD}");
    assert_eq!(percent_decode("a%4"), "a%4");
    assert_eq!(percent_decode("%GG"), "%GG");
    assert_eq!(percent_decode(""), "");
}

#[test]
fn magnet_hard_short_prefix_invalid_no_panic() {
    assert!(matches!(magnet_parse("magnet:"), MagnetParse::Invalid));
}

#[test]
fn magnet_hard_hex20_garbage_invalid() {
    let long41 = "a".repeat(41);
    assert!(matches!(
        magnet_parse(&format!("magnet:?xt=urn:btih:{long41}")),
        MagnetParse::Invalid
    ));
    let short39 = "a".repeat(39);
    assert!(matches!(
        magnet_parse(&format!("magnet:?xt=urn:btih:{short39}")),
        MagnetParse::Invalid
    ));
}

#[test]
fn magnet_hard_tr_param_decoded_and_kept() {
    let mut hex = String::from("ff");
    hex.push_str(&"00".repeat(19));
    let link = magnet_parse(&format!("magnet:?xt=urn:btih:{hex}&tr=http%3A%2F%2Ft%2Fa"));
    match link {
        MagnetParse::Valid(l) => {
            assert_eq!(l.btih[0], 0xFF);
            assert_eq!(l.tr, vec!["http://t/a".to_string()]);
        }
        other => panic!("期望有效磁力，实际 {other:?}"),
    }
}
