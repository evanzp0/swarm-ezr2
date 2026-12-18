use crate::bencode::{encode, Entry};

pub const PROTOCOL_STRING: &[u8] = b"BitTorrent protocol";
pub const HANDSHAKE_LEN: usize = 68;
pub const KEEP_ALIVE: &[u8] = b"\x00\x00\x00\x00";

pub const MSG_CHOKE: u8 = 0;
pub const MSG_UNCHOKE: u8 = 1;
pub const MSG_INTERESTED: u8 = 2;
pub const MSG_NOT_INTERESTED: u8 = 3;
pub const MSG_HAVE: u8 = 4;
pub const MSG_BITFIELD: u8 = 5;
pub const MSG_REQUEST: u8 = 6;
pub const MSG_PIECE: u8 = 7;
pub const MSG_CANCEL: u8 = 8;
pub const MSG_PORT: u8 = 9;
pub const MSG_EXTENDED: u8 = 20;

pub const EXT_HANDSHAKE_ID: u8 = 0;
pub const UT_METADATA_NAME: &str = "ut_metadata";
pub const UT_PEX_NAME: &str = "ut_pex";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReservedBits(pub [u8; 8]);

impl ReservedBits {
    pub const NONE: ReservedBits = ReservedBits([0; 8]);

    pub fn with_dht(mut self) -> ReservedBits {
        self.0[7] |= 0x01;
        self
    }

    pub fn with_extension(mut self) -> ReservedBits {
        self.0[5] |= 0x10;
        self
    }

    pub fn supports_dht(self) -> bool {
        self.0[7] & 0x01 != 0
    }

    pub fn supports_extension(self) -> bool {
        self.0[5] & 0x10 != 0
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Handshake {
    pub infohash: [u8; 20],
    pub peer_id: [u8; 20],
    pub reserved: ReservedBits,
}

pub fn encode_handshake(
    infohash: &[u8; 20],
    peer_id: &[u8; 20],
    reserved: ReservedBits,
) -> Vec<u8> {
    let mut out = Vec::with_capacity(HANDSHAKE_LEN);
    out.push(19);
    out.extend_from_slice(PROTOCOL_STRING);
    out.extend_from_slice(&reserved.0);
    out.extend_from_slice(infohash);
    out.extend_from_slice(peer_id);
    out
}

pub fn parse_handshake(data: &[u8]) -> Option<Handshake> {
    if data.len() < HANDSHAKE_LEN || data[0] != 19 || &data[1..20] != PROTOCOL_STRING {
        return None;
    }
    let mut reserved = [0u8; 8];
    reserved.copy_from_slice(&data[20..28]);
    let mut infohash = [0u8; 20];
    infohash.copy_from_slice(&data[28..48]);
    let mut peer_id = [0u8; 20];
    peer_id.copy_from_slice(&data[48..68]);
    Some(Handshake {
        infohash,
        peer_id,
        reserved: ReservedBits(reserved),
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BlockRequest {
    pub index: u32,
    pub begin: u32,
    pub length: u32,
}

pub fn encode_frame(id: u8, payload: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(payload.len() + 5);
    out.extend_from_slice(&u32::to_be_bytes(
        u32::try_from(payload.len() + 1).unwrap_or(u32::MAX),
    ));
    out.push(id);
    out.extend_from_slice(payload);
    out
}

pub fn encode_request(r: BlockRequest) -> Vec<u8> {
    let mut p = Vec::with_capacity(12);
    p.extend_from_slice(&r.index.to_be_bytes());
    p.extend_from_slice(&r.begin.to_be_bytes());
    p.extend_from_slice(&r.length.to_be_bytes());
    encode_frame(MSG_REQUEST, &p)
}

pub fn encode_cancel(r: BlockRequest) -> Vec<u8> {
    let mut p = Vec::with_capacity(12);
    p.extend_from_slice(&r.index.to_be_bytes());
    p.extend_from_slice(&r.begin.to_be_bytes());
    p.extend_from_slice(&r.length.to_be_bytes());
    encode_frame(MSG_CANCEL, &p)
}

pub fn encode_piece(index: u32, begin: u32, data: &[u8]) -> Vec<u8> {
    let mut p = Vec::with_capacity(8 + data.len());
    p.extend_from_slice(&index.to_be_bytes());
    p.extend_from_slice(&begin.to_be_bytes());
    p.extend_from_slice(data);
    encode_frame(MSG_PIECE, &p)
}

pub fn encode_have(index: u32) -> Vec<u8> {
    encode_frame(MSG_HAVE, &index.to_be_bytes())
}

pub fn encode_bitfield(bytes: &[u8]) -> Vec<u8> {
    encode_frame(MSG_BITFIELD, bytes)
}

pub fn encode_port(port: u16) -> Vec<u8> {
    encode_frame(MSG_PORT, &port.to_be_bytes())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WireMessage {
    KeepAlive,
    Choke,
    Unchoke,
    Interested,
    NotInterested,
    Have(u32),
    Bitfield(Vec<u8>),
    Request(BlockRequest),
    Piece {
        index: u32,
        begin: u32,
        data: Vec<u8>,
    },
    Cancel(BlockRequest),
    Port(u16),
    Extended {
        ext_id: u8,
        payload: Vec<u8>,
    },
    Unknown {
        id: u8,
        payload: Vec<u8>,
    },
}

pub fn parse_message(id: u8, payload: &[u8]) -> Option<WireMessage> {
    match (id, payload.len()) {
        (0, 0) => Some(WireMessage::Choke),
        (1, 0) => Some(WireMessage::Unchoke),
        (2, 0) => Some(WireMessage::Interested),
        (3, 0) => Some(WireMessage::NotInterested),
        (4, 4) => Some(WireMessage::Have(u32::from_be_bytes(
            payload[0..4].try_into().ok()?,
        ))),
        (5, n) if n > 0 => Some(WireMessage::Bitfield(payload.to_vec())),
        (6, 12) => Some(WireMessage::Request(parse_block(payload)?)),
        (7, n) if n > 8 => Some(WireMessage::Piece {
            index: u32::from_be_bytes(payload[0..4].try_into().ok()?),
            begin: u32::from_be_bytes(payload[4..8].try_into().ok()?),
            data: payload[8..].to_vec(),
        }),
        (8, 12) => Some(WireMessage::Cancel(parse_block(payload)?)),
        (9, 2) => Some(WireMessage::Port(u16::from_be_bytes(
            payload[0..2].try_into().ok()?,
        ))),
        (20, n) if n >= 2 => {
            let ext_id = payload[0];
            Some(WireMessage::Extended {
                ext_id,
                payload: payload[1..].to_vec(),
            })
        }
        _ => None,
    }
}

fn parse_block(p: &[u8]) -> Option<BlockRequest> {
    Some(BlockRequest {
        index: u32::from_be_bytes(p[0..4].try_into().ok()?),
        begin: u32::from_be_bytes(p[4..8].try_into().ok()?),
        length: u32::from_be_bytes(p[8..12].try_into().ok()?),
    })
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct ExtensionCaps {
    pub ut_metadata: Option<u8>,
    pub ut_pex: Option<u8>,
    pub metadata_size: Option<usize>,
    pub client: Option<String>,
    pub reqq: Option<usize>,
}

pub fn encode_ext_handshake(caps: &ExtensionCaps) -> Vec<u8> {
    let mut m = Entry::Dict(Vec::new());
    if let Some(id) = caps.ut_metadata {
        m.insert(UT_METADATA_NAME, Entry::Int(i64::from(id)));
    }
    if let Some(id) = caps.ut_pex {
        m.insert(UT_PEX_NAME, Entry::Int(i64::from(id)));
    }
    let mut d = Entry::Dict(Vec::new());
    d.insert("m", m);
    if let Some(size) = caps.metadata_size {
        d.insert("metadata_size", Entry::Int(size as i64));
    }
    if let Some(client) = &caps.client {
        d.insert("v", Entry::str(client));
    }
    if let Some(reqq) = caps.reqq {
        d.insert("reqq", Entry::Int(reqq as i64));
    }
    let mut payload = encode(&d);
    let mut out = Vec::with_capacity(payload.len() + 1);
    out.push(EXT_HANDSHAKE_ID);
    out.append(&mut payload);
    encode_frame(MSG_EXTENDED, &out)
}

pub fn parse_ext_handshake(payload: &[u8]) -> Option<ExtensionCaps> {
    let (root, _) = decode_prefix(payload)?;
    let m = root.get("m")?;
    let g = |name: &str| {
        m.get(name)
            .and_then(|v| v.as_int())
            .and_then(|v| u8::try_from(v).ok())
    };
    Some(ExtensionCaps {
        ut_metadata: g(UT_METADATA_NAME),
        ut_pex: g(UT_PEX_NAME),
        metadata_size: root
            .get("metadata_size")
            .and_then(|v| v.as_int())
            .and_then(|v| usize::try_from(v).ok()),
        client: root.get("v").and_then(|v| v.as_str_lossy()),
        reqq: root
            .get("reqq")
            .and_then(|v| v.as_int())
            .and_then(|v| usize::try_from(v).ok()),
    })
}

pub fn decode_prefix(data: &[u8]) -> Option<(Entry, usize)> {
    let (entry, span) = crate::bencode::decode_with_span(data).ok()?;
    Some((entry, span.end))
}

pub const UT_METADATA_REQUEST: i64 = 0;
pub const UT_METADATA_DATA: i64 = 1;
pub const UT_METADATA_REJECT: i64 = 2;

pub fn encode_ut_metadata_request(ext_id: u8, piece: u32) -> Vec<u8> {
    let mut d = Entry::Dict(Vec::new());
    d.insert("msg_type", Entry::Int(UT_METADATA_REQUEST));
    d.insert("piece", Entry::Int(i64::from(piece)));
    let mut payload = encode(&d);
    let mut out = Vec::with_capacity(payload.len() + 1);
    out.push(ext_id);
    out.append(&mut payload);
    encode_frame(MSG_EXTENDED, &out)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UtMetadata {
    Request {
        piece: u32,
    },
    Data {
        piece: u32,
        total_size: usize,
        bytes: Vec<u8>,
    },
    Reject {
        piece: u32,
    },
}

pub fn encode_ut_metadata_data(ext_id: u8, piece: u32, total_size: usize, data: &[u8]) -> Vec<u8> {
    let mut d = Entry::Dict(Vec::new());
    d.insert("msg_type", Entry::Int(UT_METADATA_DATA));
    d.insert("piece", Entry::Int(i64::from(piece)));
    d.insert("total_size", Entry::Int(total_size as i64));
    let head = encode(&d);
    let mut out = Vec::with_capacity(head.len() + data.len() + 1);
    out.push(ext_id);
    out.extend_from_slice(&head);
    out.extend_from_slice(data);
    encode_frame(MSG_EXTENDED, &out)
}

pub fn parse_ut_metadata(payload: &[u8]) -> Option<UtMetadata> {
    let (root, consumed) = decode_prefix(payload)?;
    let msg_type = root.get("msg_type")?.as_int()?;
    let piece = u32::try_from(root.get("piece")?.as_int()?).ok()?;
    match msg_type {
        UT_METADATA_REQUEST => Some(UtMetadata::Request { piece }),
        UT_METADATA_DATA => {
            let total_size = usize::try_from(root.get("total_size")?.as_int()?).ok()?;
            Some(UtMetadata::Data {
                piece,
                total_size,
                bytes: payload[consumed..].to_vec(),
            })
        }
        UT_METADATA_REJECT => Some(UtMetadata::Reject { piece }),
        _ => None,
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct PexMessage {
    pub added: Vec<(std::net::IpAddr, u16)>,
    pub added_flags: Vec<u8>,
    pub dropped: Vec<(std::net::IpAddr, u16)>,
}

pub fn compact_peer(bytes: &[u8]) -> Option<(std::net::IpAddr, u16)> {
    match bytes.len() {
        6 => Some((
            std::net::IpAddr::V4(std::net::Ipv4Addr::new(
                bytes[0], bytes[1], bytes[2], bytes[3],
            )),
            u16::from_be_bytes([bytes[4], bytes[5]]),
        )),
        18 => {
            let octets: [u8; 16] = bytes[0..16].try_into().ok()?;
            Some((
                std::net::IpAddr::V6(std::net::Ipv6Addr::from(octets)),
                u16::from_be_bytes([bytes[16], bytes[17]]),
            ))
        }
        _ => None,
    }
}

pub fn encode_pex(msg: &PexMessage, ext_id: u8) -> Vec<u8> {
    let mut d = Entry::Dict(Vec::new());
    d.insert("added", Entry::Str(fold_peers(&msg.added)));
    d.insert("added.f", Entry::Str(msg.added_flags.clone()));
    d.insert("dropped", Entry::Str(fold_peers(&msg.dropped)));
    let head = encode(&d);
    let mut out = Vec::with_capacity(head.len() + 1);
    out.push(ext_id);
    out.extend_from_slice(&head);
    encode_frame(MSG_EXTENDED, &out)
}

fn fold_peers(peers: &[(std::net::IpAddr, u16)]) -> Vec<u8> {
    let mut out = Vec::with_capacity(peers.len() * 6);
    for (ip, port) in peers {
        match ip {
            std::net::IpAddr::V4(v4) => out.extend_from_slice(&v4.octets()),
            std::net::IpAddr::V6(v6) => out.extend_from_slice(&v6.octets()),
        }
        out.extend_from_slice(&port.to_be_bytes());
    }
    out
}

pub fn parse_pex(payload: &[u8]) -> Option<PexMessage> {
    let (root, _) = decode_prefix(payload)?;
    let unfold = |e: Option<&Entry>| -> Vec<(std::net::IpAddr, u16)> {
        e.and_then(|v| v.as_str_bytes())
            .map(|b| b.chunks_exact(6).filter_map(compact_peer).collect())
            .unwrap_or_default()
    };
    let added = unfold(root.get("added"));
    let added_flags = root
        .get("added.f")
        .and_then(|v| v.as_str_bytes())
        .map(<[u8]>::to_vec)
        .unwrap_or_default();
    let dropped = unfold(root.get("dropped"));
    Some(PexMessage {
        added,
        added_flags,
        dropped,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handshake_round_trip_with_reserved_bits() {
        let ih = [3u8; 20];
        let pid = [7u8; 20];
        let reserved = ReservedBits::NONE.with_dht().with_extension();
        let bytes = encode_handshake(&ih, &pid, reserved);
        assert_eq!(bytes.len(), HANDSHAKE_LEN);
        assert_eq!(bytes[0], 19);
        let hs = parse_handshake(&bytes).unwrap();
        assert_eq!(hs.infohash, ih);
        assert_eq!(hs.peer_id, pid);
        assert!(hs.reserved.supports_dht());
        assert!(hs.reserved.supports_extension());
        assert!(!ReservedBits::NONE.supports_dht());
    }

    #[test]
    fn handshake_rejects_wrong_protocol() {
        let mut bytes = encode_handshake(&[0u8; 20], &[0u8; 20], ReservedBits::NONE);
        bytes[5] = b'X';
        assert!(parse_handshake(&bytes).is_none());
        assert!(parse_handshake(&bytes[..48]).is_none());
    }

    #[test]
    fn block_messages_round_trip() {
        let r = BlockRequest {
            index: 3,
            begin: 12,
            length: 16 * 1024,
        };
        let fr = encode_request(r);
        assert_eq!(&fr[..4], &13u32.to_be_bytes());
        let WireMessage::Request(back) = parse_message(MSG_REQUEST, &fr[5..]).unwrap() else {
            panic!();
        };
        assert_eq!(back, r);
        let c = encode_cancel(r);
        let WireMessage::Cancel(back) = parse_message(MSG_CANCEL, &c[5..]).unwrap() else {
            panic!();
        };
        assert_eq!(back, r);
        let p = encode_piece(3, 12, b"payload");
        let WireMessage::Piece { index, begin, data } = parse_message(MSG_PIECE, &p[5..]).unwrap()
        else {
            panic!();
        };
        assert_eq!((index, begin), (3, 12));
        assert_eq!(data, b"payload");
    }

    #[test]
    fn simple_state_messages_round_trip() {
        assert_eq!(parse_message(MSG_CHOKE, &[]), Some(WireMessage::Choke));
        assert_eq!(parse_message(MSG_UNCHOKE, &[]), Some(WireMessage::Unchoke));
        assert_eq!(
            parse_message(MSG_INTERESTED, &[]),
            Some(WireMessage::Interested)
        );
        assert_eq!(
            parse_message(MSG_NOT_INTERESTED, &[]),
            Some(WireMessage::NotInterested)
        );
        let h = encode_have(9);
        assert_eq!(parse_message(MSG_HAVE, &h[5..]), Some(WireMessage::Have(9)));
        let b = encode_bitfield(&[0b1010_0000, 1]);
        assert_eq!(
            parse_message(MSG_BITFIELD, &b[5..]),
            Some(WireMessage::Bitfield(vec![0b1010_0000, 1]))
        );
        let port = encode_port(6881);
        assert_eq!(
            parse_message(MSG_PORT, &port[5..]),
            Some(WireMessage::Port(6881))
        );
        assert_eq!(parse_message(MSG_EXTENDED, &[0]), None);
        assert_eq!(
            parse_message(MSG_EXTENDED, &[5, 100]),
            Some(WireMessage::Extended {
                ext_id: 5,
                payload: vec![100]
            })
        );
    }

    #[test]
    fn malformed_messages_rejected() {
        assert!(parse_message(MSG_HAVE, &[1, 2]).is_none());
        assert!(parse_message(MSG_REQUEST, &[1, 2, 3]).is_none());
        assert!(parse_message(MSG_PIECE, &[1, 2, 3, 4, 5, 6, 7, 8]).is_none());
    }
    #[test]
    fn extended_handshake_round_trip() {
        let caps = ExtensionCaps {
            ut_metadata: Some(1),
            ut_pex: Some(2),
            metadata_size: Some(38_912),
            client: Some("libtorrent/2.1.3.0".into()),
            reqq: Some(250),
        };
        let frame = encode_ext_handshake(&caps);
        let WireMessage::Extended { ext_id, payload } =
            parse_message(MSG_EXTENDED, &frame[5..]).unwrap()
        else {
            panic!();
        };
        assert_eq!(ext_id, EXT_HANDSHAKE_ID);
        let back = parse_ext_handshake(&payload).unwrap();
        assert_eq!(back, caps);
    }

    #[test]
    fn ext_handshake_requires_m_dict() {
        assert!(parse_ext_handshake(b"").is_none());
        assert!(parse_ext_handshake(b"i1e").is_none());
    }

    #[test]
    fn ext_handshake_trailing_bytes_tolerated() {
        let caps = ExtensionCaps {
            ut_metadata: Some(2),
            ..Default::default()
        };
        let frame = encode_ext_handshake(&caps);
        let WireMessage::Extended { payload, .. } =
            parse_message(MSG_EXTENDED, &frame[5..]).unwrap()
        else {
            panic!();
        };
        let mut padded = payload.clone();
        padded.extend_from_slice(b"trailing-junk");
        assert_eq!(parse_ext_handshake(&padded).unwrap(), caps);
    }

    #[test]
    fn ut_metadata_data_carries_raw_info_dict_bytes() {
        let info = b"d4:name4:test12:piece lengthi1024e6:lengthi5ee";
        let frame = encode_ut_metadata_data(3, 0, info.len(), info);
        let WireMessage::Extended { ext_id, payload } =
            parse_message(MSG_EXTENDED, &frame[5..]).unwrap()
        else {
            panic!();
        };
        assert_eq!(ext_id, 3);
        let UtMetadata::Data {
            piece,
            total_size,
            bytes,
        } = parse_ut_metadata(&payload).unwrap()
        else {
            panic!();
        };
        assert_eq!(piece, 0);
        assert_eq!(total_size, info.len());
        assert_eq!(bytes, info);
        let req = encode_ut_metadata_request(3, 1);
        let WireMessage::Extended { payload, .. } = parse_message(MSG_EXTENDED, &req[5..]).unwrap()
        else {
            panic!();
        };
        assert_eq!(
            parse_ut_metadata(&payload),
            Some(UtMetadata::Request { piece: 1 })
        );
    }

    #[test]
    fn pex_round_trip() {
        let msg = PexMessage {
            added: vec![
                (
                    std::net::IpAddr::V4(std::net::Ipv4Addr::new(10, 1, 2, 3)),
                    51413,
                ),
                (
                    std::net::IpAddr::V4(std::net::Ipv4Addr::new(127, 0, 0, 1)),
                    6881,
                ),
            ],
            added_flags: vec![0x01, 0x02],
            dropped: vec![],
        };
        let frame = encode_pex(&msg, 5);
        let WireMessage::Extended { ext_id, payload } =
            parse_message(MSG_EXTENDED, &frame[5..]).unwrap()
        else {
            panic!();
        };
        assert_eq!(ext_id, 5);
        assert_eq!(parse_pex(&payload).unwrap(), msg);
    }
}
