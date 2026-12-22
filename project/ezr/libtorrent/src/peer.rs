use std::collections::{BTreeMap, HashMap};
use std::net::IpAddr;
use std::time::Duration;

use sha1::{Digest, Sha1};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

use super::tracker::PeerAddr;
use super::BtError;
#[cfg(test)]
use super::REQUEST_BLOCK_LEN;
use crate::bencode::{self, BValue};
#[cfg(test)]
use crate::tunables::DEFAULT_HANDSHAKE_TIMEOUT_SECS;

pub const MAX_MSG_LEN: u32 = 1024 * 1024;

const PSTR: &[u8; 19] = b"BitTorrent protocol";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HandshakeOk {
    pub reserved: [u8; 8],
    pub peer_id: [u8; 20],
    /// 入站侧：对端握手用的是备选 hash（混合任务的 v2 截断 hash）。
    pub v2_matched: bool,
}

#[must_use]
pub const fn with_v2_support(mut reserved: [u8; 8]) -> [u8; 8] {
    reserved[7] |= 0x10;
    reserved
}

/// libtorrent bt_peer_connection.cpp 解析侧同源：reserved[7] & 0x10 = 对端声明 v2 支持。
#[must_use]
pub const fn supports_v2(reserved: &[u8; 8]) -> bool {
    reserved[7] & 0x10 != 0
}

#[must_use]
pub const fn reserved_bits(ext_metadata: bool, fast: bool) -> [u8; 8] {
    let mut r = [0u8; 8];
    if ext_metadata {
        r[5] = 0x10;
    }
    if fast {
        r[7] |= 0x04;
    }
    r
}

pub async fn handshake<S: AsyncRead + AsyncWrite + Unpin>(
    io: &mut S,
    infohash: &[u8; 20],
    peer_id: &[u8; 20],
    ext_metadata: bool,
    fast: bool,
    timeout_secs: u64,
) -> Result<HandshakeOk, BtError> {
    handshake_dual(
        io,
        infohash,
        None,
        peer_id,
        ext_metadata,
        fast,
        false,
        timeout_secs,
    )
    .await
}

/// 出/入站共用握手（libtorrent bt_peer_connection.cpp 同源口径）：
/// - `alt` 入站侧备选 hash（混合任务的 v2 截断 hash）：对端握手 hash 命中主或备均接受，
///   `HandshakeOk.v2_matched` = 命中的是备选（session_impl find_torrent 双 hash 归属同源）；
/// - `v2_upgrade` 出站侧：本端以 v1 hash 拨号但支持 v2（reserved[7] |= 0x10 声明升级）。
#[allow(clippy::too_many_arguments)]
pub async fn handshake_dual<S: AsyncRead + AsyncWrite + Unpin>(
    io: &mut S,
    infohash: &[u8; 20],
    alt: Option<&[u8; 20]>,
    peer_id: &[u8; 20],
    ext_metadata: bool,
    fast: bool,
    v2_upgrade: bool,
    timeout_secs: u64,
) -> Result<HandshakeOk, BtError> {
    let mut reserved = reserved_bits(ext_metadata, fast);
    if v2_upgrade {
        reserved = with_v2_support(reserved);
    }
    let mut out = Vec::with_capacity(68);
    out.push(19);
    out.extend_from_slice(PSTR);
    out.extend_from_slice(&reserved);
    out.extend_from_slice(infohash);
    out.extend_from_slice(peer_id);

    let exchange = async {
        io.write_all(&out).await?;
        io.flush().await?;
        let mut len_byte = [0u8; 1];
        io.read_exact(&mut len_byte).await?;
        if len_byte[0] != 19 {
            return Err(BtError::Peer(format!(
                "握手协议名长度非法：{}",
                len_byte[0]
            )));
        }
        let mut name = [0u8; 19];
        io.read_exact(&mut name).await?;
        if &name != PSTR {
            return Err(BtError::Peer("握手协议名不匹配".into()));
        }
        let mut reserved = [0u8; 8];
        io.read_exact(&mut reserved).await?;
        let mut their_infohash = [0u8; 20];
        io.read_exact(&mut their_infohash).await?;
        let mut v2_matched = false;
        if &their_infohash != infohash {
            match alt {
                Some(a) if their_infohash == *a => v2_matched = true,
                _ => return Err(BtError::Peer("握手 infohash 不匹配".into())),
            }
        }
        let mut their_peer_id = [0u8; 20];
        io.read_exact(&mut their_peer_id).await?;
        Ok(HandshakeOk {
            reserved,
            peer_id: their_peer_id,
            v2_matched,
        })
    };
    match tokio::time::timeout(Duration::from_secs(timeout_secs), exchange).await {
        Ok(r) => r,
        Err(_) => Err(BtError::Peer(format!("握手超时（{timeout_secs}s）"))),
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PeerMsg {
    KeepAlive,
    Choke,
    Unchoke,
    Interested,
    NotInterested,
    Have(u32),
    Bitfield(Vec<u8>),
    Request {
        index: u32,
        begin: u32,
        length: u32,
    },
    Block {
        index: u32,
        begin: u32,
        data: Vec<u8>,
    },
    Cancel {
        index: u32,
        begin: u32,
        length: u32,
    },
    Port(u16),
    Suggest(u32),
    HaveAll,
    HaveNone,
    RejectRequest {
        index: u32,
        begin: u32,
        length: u32,
    },
    AllowedFast(u32),
    HashRequest {
        root: [u8; 32],
        base: u32,
        index: u32,
        length: u32,
        proof: u32,
    },
    Hashes {
        root: [u8; 32],
        base: u32,
        index: u32,
        length: u32,
        proof: u32,
        hashes: Vec<u8>,
    },
    HashReject {
        root: [u8; 32],
        base: u32,
        index: u32,
        length: u32,
        proof: u32,
    },
    Extended {
        ext_id: u8,
        payload: Vec<u8>,
    },
    Unknown(u8, Vec<u8>),
}

const fn be32(b: &[u8]) -> u32 {
    u32::from_be_bytes([b[0], b[1], b[2], b[3]])
}

fn triplet(index: u32, begin: u32, length: u32) -> [u8; 12] {
    let mut b = [0u8; 12];
    b[0..4].copy_from_slice(&index.to_be_bytes());
    b[4..8].copy_from_slice(&begin.to_be_bytes());
    b[8..12].copy_from_slice(&length.to_be_bytes());
    b
}

fn frame(id: u8, payload: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(5 + payload.len());
    out.extend_from_slice(&((payload.len() + 1) as u32).to_be_bytes());
    out.push(id);
    out.extend_from_slice(payload);
    out
}

/// BEP-52 hash 消息定长头（libtorrent RC_2_1 bt_peer_connection.cpp 线上口径，
/// read_msg 已剥 msg_id）：root32 + base u32 + index u32 + count u32 + proof u32
/// = 48 字节——base/proof 线宽 u32（live rasterbar 2.1.3 互操作实测锚定；
/// BEP-52 文本的 u8 宽度与 qBt 引擎实现不一致，以真实对端为准）。
fn hash_req_payload(root: &[u8; 32], base: u32, index: u32, length: u32, proof: u32) -> Vec<u8> {
    let mut out = Vec::with_capacity(48);
    out.extend_from_slice(root);
    out.extend_from_slice(&base.to_be_bytes());
    out.extend_from_slice(&index.to_be_bytes());
    out.extend_from_slice(&length.to_be_bytes());
    out.extend_from_slice(&proof.to_be_bytes());
    out
}

type HashReqFields = ([u8; 32], u32, u32, u32, u32);

fn parse_hash_req(payload: &[u8]) -> Option<HashReqFields> {
    if payload.len() != 48 {
        return None;
    }
    let mut root = [0u8; 32];
    root.copy_from_slice(&payload[0..32]);
    Some((
        root,
        be32(&payload[32..36]),
        be32(&payload[36..40]),
        be32(&payload[40..44]),
        be32(&payload[44..48]),
    ))
}

#[must_use]
pub fn encode_msg(m: &PeerMsg) -> Vec<u8> {
    match m {
        PeerMsg::KeepAlive => vec![0, 0, 0, 0],
        PeerMsg::Choke => frame(0, &[]),
        PeerMsg::Unchoke => frame(1, &[]),
        PeerMsg::Interested => frame(2, &[]),
        PeerMsg::NotInterested => frame(3, &[]),
        PeerMsg::Have(index) => frame(4, &index.to_be_bytes()),
        PeerMsg::Bitfield(bits) => frame(5, bits),
        PeerMsg::Request {
            index,
            begin,
            length,
        } => frame(6, &triplet(*index, *begin, *length)),
        PeerMsg::Cancel {
            index,
            begin,
            length,
        } => frame(8, &triplet(*index, *begin, *length)),
        PeerMsg::Block { index, begin, data } => {
            let mut payload = Vec::with_capacity(8 + data.len());
            payload.extend_from_slice(&index.to_be_bytes());
            payload.extend_from_slice(&begin.to_be_bytes());
            payload.extend_from_slice(data);
            frame(7, &payload)
        }
        PeerMsg::Port(port) => frame(9, &port.to_be_bytes()),
        PeerMsg::Suggest(index) => frame(13, &index.to_be_bytes()),
        PeerMsg::HaveAll => frame(14, &[]),
        PeerMsg::HaveNone => frame(15, &[]),
        PeerMsg::RejectRequest {
            index,
            begin,
            length,
        } => frame(16, &triplet(*index, *begin, *length)),
        PeerMsg::AllowedFast(index) => frame(17, &index.to_be_bytes()),
        PeerMsg::HashRequest {
            root,
            base,
            index,
            length,
            proof,
        } => frame(21, &hash_req_payload(root, *base, *index, *length, *proof)),
        PeerMsg::Hashes {
            root,
            base,
            index,
            length,
            proof,
            hashes,
        } => {
            let mut payload = hash_req_payload(root, *base, *index, *length, *proof);
            payload.extend_from_slice(hashes);
            frame(22, &payload)
        }
        PeerMsg::HashReject {
            root,
            base,
            index,
            length,
            proof,
        } => frame(23, &hash_req_payload(root, *base, *index, *length, *proof)),
        PeerMsg::Extended { ext_id, payload } => {
            let mut buf = Vec::with_capacity(payload.len() + 1);
            buf.push(*ext_id);
            buf.extend_from_slice(payload);
            frame(20, &buf)
        }
        PeerMsg::Unknown(id, payload) => frame(*id, payload),
    }
}

pub fn decode_msg(buf: &[u8]) -> Result<PeerMsg, BtError> {
    if buf.len() < 4 {
        return Err(BtError::Peer("消息帧缺失长度前缀".into()));
    }
    let len = be32(&buf[0..4]);
    if len == 0 {
        if buf.len() != 4 {
            return Err(BtError::Peer("keep-alive 帧带多余字节".into()));
        }
        return Ok(PeerMsg::KeepAlive);
    }
    if len > MAX_MSG_LEN {
        return Err(BtError::Peer(format!("消息超长：{len} > {MAX_MSG_LEN}")));
    }
    let body = buf.len() - 4;
    if body != len as usize {
        return Err(BtError::Peer(format!(
            "帧长度不符：声明 {len}，实际 {body}"
        )));
    }
    let id = buf[4];
    let payload = &buf[5..];
    match id {
        0..=3 => {
            if !payload.is_empty() {
                return Err(BtError::Peer(format!("消息 id {id} 不应携带载荷")));
            }
            Ok(match id {
                0 => PeerMsg::Choke,
                1 => PeerMsg::Unchoke,
                2 => PeerMsg::Interested,
                _ => PeerMsg::NotInterested,
            })
        }
        4 => {
            if payload.len() != 4 {
                return Err(BtError::Peer("have 载荷应 4 字节".into()));
            }
            Ok(PeerMsg::Have(be32(payload)))
        }
        5 => Ok(PeerMsg::Bitfield(payload.to_vec())),
        6 | 8 => {
            if payload.len() != 12 {
                return Err(BtError::Peer(format!("消息 id {id} 载荷应 12 字节")));
            }
            let msg = if id == 6 {
                PeerMsg::Request {
                    index: be32(&payload[0..4]),
                    begin: be32(&payload[4..8]),
                    length: be32(&payload[8..12]),
                }
            } else {
                PeerMsg::Cancel {
                    index: be32(&payload[0..4]),
                    begin: be32(&payload[4..8]),
                    length: be32(&payload[8..12]),
                }
            };
            Ok(msg)
        }
        7 => {
            if payload.len() < 8 {
                return Err(BtError::Peer("piece 消息载荷截断".into()));
            }
            Ok(PeerMsg::Block {
                index: be32(&payload[0..4]),
                begin: be32(&payload[4..8]),
                data: payload[8..].to_vec(),
            })
        }
        9 => {
            if payload.len() != 2 {
                return Err(BtError::Peer("port 载荷应 2 字节".into()));
            }
            Ok(PeerMsg::Port(u16::from_be_bytes([payload[0], payload[1]])))
        }
        13 => {
            if payload.len() != 4 {
                return Err(BtError::Peer("suggest 载荷应 4 字节".into()));
            }
            Ok(PeerMsg::Suggest(be32(payload)))
        }
        14 => {
            if !payload.is_empty() {
                return Err(BtError::Peer("have_all 不应携带载荷".into()));
            }
            Ok(PeerMsg::HaveAll)
        }
        15 => {
            if !payload.is_empty() {
                return Err(BtError::Peer("have_none 不应携带载荷".into()));
            }
            Ok(PeerMsg::HaveNone)
        }
        16 => {
            if payload.len() != 12 {
                return Err(BtError::Peer("reject_request 载荷应 12 字节".into()));
            }
            Ok(PeerMsg::RejectRequest {
                index: be32(&payload[0..4]),
                begin: be32(&payload[4..8]),
                length: be32(&payload[8..12]),
            })
        }
        17 => {
            if payload.len() != 4 {
                return Err(BtError::Peer("allowed_fast 载荷应 4 字节".into()));
            }
            Ok(PeerMsg::AllowedFast(be32(payload)))
        }
        21 | 23 => {
            let Some((root, base, index, length, proof)) = parse_hash_req(payload) else {
                return Err(BtError::Peer("hash 请求载荷应 48 字节".into()));
            };
            Ok(if id == 21 {
                PeerMsg::HashRequest {
                    root,
                    base,
                    index,
                    length,
                    proof,
                }
            } else {
                PeerMsg::HashReject {
                    root,
                    base,
                    index,
                    length,
                    proof,
                }
            })
        }
        22 => {
            if payload.len() < 48 {
                return Err(BtError::Peer("hashes 载荷头应 48 字节".into()));
            }
            let Some((root, base, index, length, proof)) = parse_hash_req(&payload[..48]) else {
                return Err(BtError::Peer("hashes 载荷头非法".into()));
            };
            let hashes = payload[48..].to_vec();
            if hashes.is_empty() || hashes.len() % 32 != 0 {
                return Err(BtError::Peer("hashes 哈希串非 32 的倍数".into()));
            }
            Ok(PeerMsg::Hashes {
                root,
                base,
                index,
                length,
                proof,
                hashes,
            })
        }
        20 => {
            let ext_id = *payload
                .first()
                .ok_or_else(|| BtError::Peer("扩展消息缺 ext_id".into()))?;
            Ok(PeerMsg::Extended {
                ext_id,
                payload: payload[1..].to_vec(),
            })
        }
        other => Ok(PeerMsg::Unknown(other, payload.to_vec())),
    }
}

pub async fn read_msg<S: AsyncRead + Unpin>(io: &mut S) -> Result<PeerMsg, BtError> {
    let mut prefix = [0u8; 4];
    io.read_exact(&mut prefix).await?;
    let len = be32(&prefix);
    if len == 0 {
        return Ok(PeerMsg::KeepAlive);
    }
    if len > MAX_MSG_LEN {
        return Err(BtError::Peer(format!(
            "消息超长：{len} > {MAX_MSG_LEN}（拒绝分配）"
        )));
    }
    let mut frame_buf = vec![0u8; 4 + len as usize];
    frame_buf[..4].copy_from_slice(&prefix);
    io.read_exact(&mut frame_buf[4..]).await?;
    decode_msg(&frame_buf)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UtMetadata {
    Request(u32),
    Data {
        piece: u32,
        total_size: u32,
        data: Vec<u8>,
    },
    Reject(u32),
}

fn ut_dict(msg_type: i64, piece: u32, total_size: Option<u32>) -> BValue {
    let mut m = BTreeMap::new();
    m.insert(b"msg_type".to_vec(), BValue::Int(msg_type));
    m.insert(b"piece".to_vec(), BValue::Int(i64::from(piece)));
    if let Some(ts) = total_size {
        m.insert(b"total_size".to_vec(), BValue::Int(i64::from(ts)));
    }
    BValue::Dict(m)
}

#[must_use]
pub fn encode_ut_metadata(m: &UtMetadata) -> Vec<u8> {
    match m {
        UtMetadata::Request(piece) => bencode::encode(&ut_dict(0, *piece, None)),
        UtMetadata::Data {
            piece,
            total_size,
            data,
        } => {
            let mut out = bencode::encode(&ut_dict(1, *piece, Some(*total_size)));
            out.extend_from_slice(data);
            out
        }
        UtMetadata::Reject(piece) => bencode::encode(&ut_dict(2, *piece, None)),
    }
}

#[must_use]
pub fn parse_ut_metadata(payload: &[u8]) -> Option<UtMetadata> {
    let (v, consumed) = bencode::decode(payload).ok()?;
    let msg_type = v.get_int("msg_type")?;
    let piece = u32::try_from(v.get_int("piece")?).ok()?;
    let rest = &payload[consumed..];
    match msg_type {
        0 => Some(UtMetadata::Request(piece)),
        2 => Some(UtMetadata::Reject(piece)),
        1 => {
            let total_size = u32::try_from(v.get_int("total_size")?).ok()?;
            Some(UtMetadata::Data {
                piece,
                total_size,
                data: rest.to_vec(),
            })
        }
        _ => None,
    }
}

#[must_use]
pub fn ext_handshake_payload(
    ext_map: &BTreeMap<&str, u8>,
    listen_port: u16,
    reqq: u32,
    metadata_size: Option<u32>,
    anonymous: bool,
) -> Vec<u8> {
    let mut inner = BTreeMap::new();
    for (k, id) in ext_map {
        inner.insert(k.as_bytes().to_vec(), BValue::Int(i64::from(*id)));
    }
    let mut outer = BTreeMap::new();
    outer.insert(b"m".to_vec(), BValue::Dict(inner));
    outer.insert(b"p".to_vec(), BValue::Int(i64::from(listen_port)));
    if !anonymous {
        outer.insert(b"v".to_vec(), BValue::Bytes(b"ezr 2.0".to_vec()));
    }
    outer.insert(b"reqq".to_vec(), BValue::Int(i64::from(reqq)));
    if let Some(sz) = metadata_size {
        outer.insert(b"metadata_size".to_vec(), BValue::Int(i64::from(sz)));
    }
    bencode::encode(&BValue::Dict(outer))
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ExtHandshake {
    pub ut_metadata: Option<u8>,
    pub ut_pex: Option<u8>,
    pub metadata_size: Option<u32>,
    pub v: Option<String>,
    pub p: Option<u16>,
    pub reqq: Option<u32>,
    pub m: HashMap<String, u8>,
}

#[must_use]
pub fn parse_ext_handshake(payload: &[u8]) -> Option<ExtHandshake> {
    let v = bencode::decode_all(payload).ok()?;
    let mut m: HashMap<String, u8> = HashMap::new();
    if let Some(BValue::Dict(md)) = v.get("m") {
        for (k, val) in md.iter() {
            if let (Some(name), Some(id)) = (
                std::str::from_utf8(k).ok(),
                val.as_int().and_then(|i| u8::try_from(i).ok()),
            ) {
                m.insert(name.to_string(), id);
            }
        }
    }
    let ut = v
        .get("m")
        .and_then(|m| m.get_int("ut_metadata"))
        .and_then(|i| u8::try_from(i).ok());
    let ut_pex = v
        .get("m")
        .and_then(|m| m.get_int("ut_pex"))
        .and_then(|i| u8::try_from(i).ok());
    let size = v
        .get_int("metadata_size")
        .and_then(|i| u32::try_from(i).ok());
    let client = v.get_str("v").map(str::to_string);
    let p = v.get_int("p").and_then(|i| u16::try_from(i).ok());
    let reqq = v.get_int("reqq").and_then(|i| u32::try_from(i).ok());
    Some(ExtHandshake {
        ut_metadata: ut,
        ut_pex,
        metadata_size: size,
        v: client,
        p,
        reqq,
        m,
    })
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PexState {
    pub added: Vec<u8>,
    pub added_f: Vec<u8>,
    pub dropped: Vec<u8>,
    pub added6: Vec<u8>,
    pub added6_f: Vec<u8>,
    pub dropped6: Vec<u8>,
}

impl PexState {
    pub fn added_peers(&self) -> Vec<PeerAddr> {
        compact_peers(&self.added)
    }

    pub fn dropped_peers(&self) -> Vec<PeerAddr> {
        compact_peers(&self.dropped)
    }

    pub fn added6_peers(&self) -> Vec<PeerAddr> {
        compact_peers_v6(&self.added6).unwrap_or_default()
    }

    pub fn dropped6_peers(&self) -> Vec<PeerAddr> {
        compact_peers_v6(&self.dropped6).unwrap_or_default()
    }

    #[allow(dead_code)]
    pub fn flags_of(&self, i: usize) -> u8 {
        self.added_f.get(i).copied().unwrap_or(0)
    }
}

fn compact_peers(raw: &[u8]) -> Vec<PeerAddr> {
    compact_peers_v4(raw).unwrap_or_else(|| compact_peers_v6(raw).unwrap_or_default())
}

fn compact_peers_v4(raw: &[u8]) -> Option<Vec<PeerAddr>> {
    if raw.is_empty() || !raw.len().is_multiple_of(6) {
        return None;
    }
    Some(
        raw.as_chunks::<6>()
            .0
            .iter()
            .map(|c| PeerAddr {
                ip: IpAddr::V4(std::net::Ipv4Addr::new(c[0], c[1], c[2], c[3])),
                port: u16::from_be_bytes([c[4], c[5]]),
            })
            .collect(),
    )
}

fn compact_peers_v6(raw: &[u8]) -> Option<Vec<PeerAddr>> {
    if raw.is_empty() || !raw.len().is_multiple_of(18) {
        return None;
    }
    Some(
        raw.as_chunks::<18>()
            .0
            .iter()
            .map(|c| PeerAddr {
                ip: IpAddr::V6(std::net::Ipv6Addr::from([
                    c[0], c[1], c[2], c[3], c[4], c[5], c[6], c[7], c[8], c[9], c[10], c[11],
                    c[12], c[13], c[14], c[15],
                ])),
                port: u16::from_be_bytes([c[16], c[17]]),
            })
            .collect(),
    )
}

#[must_use]
pub fn encode_ut_pex(st: &PexState) -> Vec<u8> {
    let mut outer = BTreeMap::new();
    if !st.added.is_empty() {
        outer.insert(b"added".to_vec(), BValue::Bytes(st.added.clone()));
    }
    if !st.added_f.is_empty() {
        outer.insert(b"added.f".to_vec(), BValue::Bytes(st.added_f.clone()));
    }
    if !st.dropped.is_empty() {
        outer.insert(b"dropped".to_vec(), BValue::Bytes(st.dropped.clone()));
    }
    if !st.added6.is_empty() {
        outer.insert(b"added6".to_vec(), BValue::Bytes(st.added6.clone()));
    }
    if !st.added6_f.is_empty() {
        outer.insert(b"added6.f".to_vec(), BValue::Bytes(st.added6_f.clone()));
    }
    if !st.dropped6.is_empty() {
        outer.insert(b"dropped6".to_vec(), BValue::Bytes(st.dropped6.clone()));
    }
    bencode::encode(&BValue::Dict(outer))
}

#[must_use]
pub fn parse_ut_pex(payload: &[u8]) -> Option<PexState> {
    if payload.is_empty() {
        return Some(PexState::default());
    }
    let v = bencode::decode_all(payload).ok()?;
    let g = |k: &[u8]| {
        let key = std::str::from_utf8(k).unwrap_or("");
        v.get(key)
            .and_then(BValue::as_bytes)
            .map(|b| b.to_vec())
            .unwrap_or_default()
    };
    Some(PexState {
        added: g(b"added"),
        added_f: g(b"added.f"),
        dropped: g(b"dropped"),
        added6: g(b"added6"),
        added6_f: g(b"added6.f"),
        dropped6: g(b"dropped6"),
    })
}

pub fn compact_peer_bytes(ip: IpAddr, port: u16) -> Vec<u8> {
    match ip {
        IpAddr::V4(v4) => {
            let o = v4.octets();
            let be = port.to_be_bytes();
            vec![o[0], o[1], o[2], o[3], be[0], be[1]]
        }
        IpAddr::V6(v6) => {
            let mut out = Vec::with_capacity(18);
            out.extend_from_slice(&v6.octets());
            out.extend_from_slice(&port.to_be_bytes());
            out
        }
    }
}

#[allow(dead_code)]
pub fn compact_node_bytes(ip: IpAddr, port: u16, node_id: &[u8; 20]) -> Vec<u8> {
    let mut out = Vec::with_capacity(26);
    out.extend_from_slice(node_id);
    out.extend_from_slice(&compact_peer_bytes(ip, port));
    out
}

#[must_use]
pub fn allowed_fast_set(ip: IpAddr, infohash: &[u8; 20], num_pieces: u32, k: u32) -> Vec<u32> {
    let v4 = match ip {
        IpAddr::V4(v4) => v4,
        IpAddr::V6(_) => return Vec::new(),
    };
    let o = v4.octets();
    let x = u32::from_be_bytes([o[0], o[1], o[2], o[3]]) & 0xFFFFFF00;
    let sz = num_pieces.max(1);
    let cap = k.min(sz);
    let mut out: Vec<u32> = Vec::new();
    let mut buf: Vec<u8> = Vec::with_capacity(24);
    buf.extend_from_slice(&x.to_be_bytes());
    buf.extend_from_slice(infohash);
    while out.len() < cap as usize {
        let mut h = Sha1::new();
        h.update(&buf);
        let digest = h.finalize();
        buf = digest.to_vec();
        for chunk in digest.as_chunks::<4>().0 {
            if out.len() >= cap as usize {
                break;
            }
            let y = u32::from_be_bytes(*chunk);
            let idx = y % sz;
            if !out.contains(&idx) {
                out.push(idx);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use tokio::io::duplex;

    use super::*;

    const DUR5: Duration = Duration::from_secs(5);

    #[test]
    fn reserved_bits_ext_metadata() {
        assert_eq!(reserved_bits(true, false), [0, 0, 0, 0, 0, 0x10, 0, 0]);
        assert_eq!(reserved_bits(true, true), [0, 0, 0, 0, 0, 0x10, 0, 0x04]);
        assert_eq!(reserved_bits(false, false), [0u8; 8]);
    }

    #[test]
    fn max_msg_len_allows_large_torrent_bitfield() {
        assert_eq!(MAX_MSG_LEN, 1024 * 1024);
        assert!(MAX_MSG_LEN > REQUEST_BLOCK_LEN * 4);
        let bitfield_cap_pieces = (u64::from(MAX_MSG_LEN) - 5) * 8;
        assert!(
            bitfield_cap_pieces >= 8_000_000,
            "上限必须容纳超大种子 bitfield（>52 万 piece 的 64KiB 旧上限误断连，lt 无通用帧长上限）"
        );
    }

    #[tokio::test]
    async fn read_msg_accepts_bitfield_beyond_legacy_64k() {
        let (mut a, mut b) = duplex(MAX_MSG_LEN as usize + 64);
        let bits = vec![0u8; 70 * 1024];
        let enc = encode_msg(&PeerMsg::Bitfield(bits));
        a.write_all(&enc).await.unwrap();
        drop(a);
        let m = read_msg(&mut b).await.unwrap();
        match m {
            PeerMsg::Bitfield(bits) => assert_eq!(bits.len(), 70 * 1024),
            other => panic!("应解析为 Bitfield：{other:?}"),
        }
    }

    #[test]
    fn msg_codec_round_trip_all_variants() {
        let cases = vec![
            PeerMsg::KeepAlive,
            PeerMsg::Choke,
            PeerMsg::Unchoke,
            PeerMsg::Interested,
            PeerMsg::NotInterested,
            PeerMsg::Have(7),
            PeerMsg::Bitfield(vec![0b1010_0001, 0xFF]),
            PeerMsg::Request {
                index: 1,
                begin: 2,
                length: REQUEST_BLOCK_LEN,
            },
            PeerMsg::Block {
                index: 3,
                begin: 4,
                data: vec![0xAB; 33],
            },
            PeerMsg::Cancel {
                index: 5,
                begin: 6,
                length: 7,
            },
            PeerMsg::Port(6881),
            PeerMsg::Extended {
                ext_id: 1,
                payload: b"d1:md11:ut_metadatai1ee".to_vec(),
            },
            PeerMsg::Unknown(99, b"xyz".to_vec()),
        ];
        for m in &cases {
            assert_eq!(
                decode_msg(&encode_msg(m)).unwrap(),
                *m,
                "round-trip 失败：{m:?}"
            );
        }
        assert_eq!(encode_msg(&PeerMsg::KeepAlive), vec![0, 0, 0, 0]);
    }

    #[test]
    fn decode_msg_rejects_bad_frames() {
        assert!(decode_msg(&[]).is_err());
        assert!(decode_msg(&[0, 0, 1]).is_err());
        let enc = encode_msg(&PeerMsg::Have(1));
        assert!(decode_msg(&enc[..enc.len() - 1]).is_err(), "截断帧应拒绝");
        assert!(decode_msg(&[0, 0, 0, 5, 4, 1, 2]).is_err(), "声明 5 实际 3");
        let mut extra = enc.clone();
        extra.push(0xEE);
        assert!(decode_msg(&extra).is_err(), "帧尾多余字节应拒绝");
        assert!(decode_msg(&[0, 0, 0, 0, 9]).is_err());
        assert!(decode_msg(&[0, 0, 0, 2, 0, 9]).is_err());
        assert!(decode_msg(&[0, 0, 0, 4, 4, 1]).is_err());
        assert!(decode_msg(&[0x00, 0x02, 0x00, 0x00]).is_err());
    }

    #[tokio::test]
    async fn read_msg_rejects_oversized_prefix() {
        let (mut a, mut b) = duplex(64);
        let oversized = (MAX_MSG_LEN + 1).to_be_bytes();
        a.write_all(&oversized).await.unwrap();
        drop(a);
        let err = read_msg(&mut b).await.unwrap_err();
        assert!(err.to_string().contains("超长"), "应报超长而非 EOF：{err}");
    }

    #[tokio::test]
    async fn read_msg_assembles_partial_writes() {
        let (mut a, mut b) = duplex(64);
        let enc = encode_msg(&PeerMsg::Block {
            index: 1,
            begin: 2,
            data: vec![0xAB; 10],
        });
        let writer = tokio::spawn(async move {
            a.write_all(&enc[..5]).await.unwrap();
            a.write_all(&enc[5..]).await.unwrap();
        });
        let m = read_msg(&mut b).await.unwrap();
        writer.await.unwrap();
        assert_eq!(
            m,
            PeerMsg::Block {
                index: 1,
                begin: 2,
                data: vec![0xAB; 10]
            },
            "分片写入应拼装为完整消息"
        );
    }

    #[tokio::test]
    async fn read_msg_streams_sequential_messages() {
        let (mut a, mut b) = duplex(256);
        let mut buf = encode_msg(&PeerMsg::Have(1));
        buf.extend_from_slice(&encode_msg(&PeerMsg::KeepAlive));
        buf.extend_from_slice(&encode_msg(&PeerMsg::Request {
            index: 9,
            begin: 8,
            length: 7,
        }));
        a.write_all(&buf).await.unwrap();
        drop(a);
        assert_eq!(read_msg(&mut b).await.unwrap(), PeerMsg::Have(1));
        assert_eq!(read_msg(&mut b).await.unwrap(), PeerMsg::KeepAlive);
        assert_eq!(
            read_msg(&mut b).await.unwrap(),
            PeerMsg::Request {
                index: 9,
                begin: 8,
                length: 7
            }
        );
        assert!(read_msg(&mut b).await.is_err());
    }

    async fn mock_peer_handshake<S: AsyncRead + AsyncWrite + Unpin>(
        io: &mut S,
        client_reserved: [u8; 8],
        reply_infohash: [u8; 20],
        reply_peer_id: [u8; 20],
    ) -> std::io::Result<()> {
        let mut head = [0u8; 28];
        io.read_exact(&mut head).await?;
        assert_eq!(head[0], 19, "pstr 长度");
        assert_eq!(&head[1..20], &PSTR[..], "协议名");
        assert_eq!(&head[20..28], &client_reserved, "客户端 reserved 扩展位");
        let mut client_ih = [0u8; 20];
        io.read_exact(&mut client_ih).await?;
        let mut out = Vec::with_capacity(68);
        out.push(19);
        out.extend_from_slice(&PSTR[..]);
        out.extend_from_slice(&client_reserved);
        out.extend_from_slice(&reply_infohash);
        out.extend_from_slice(&reply_peer_id);
        io.write_all(&out).await?;
        io.flush().await
    }

    #[tokio::test]
    async fn handshake_echoes_peer_and_reserved() {
        let (mut a, mut b) = duplex(128);
        let ih = [3u8; 20];
        let server_pid = [9u8; 20];
        let handle = tokio::spawn(async move {
            handshake(
                &mut a,
                &ih,
                &[4u8; 20],
                true,
                false,
                DEFAULT_HANDSHAKE_TIMEOUT_SECS,
            )
            .await
        });
        mock_peer_handshake(&mut b, reserved_bits(true, false), ih, server_pid)
            .await
            .unwrap();
        let ok = tokio::time::timeout(DUR5, handle)
            .await
            .expect("握手应在超时保护内完成")
            .unwrap()
            .unwrap();
        assert_eq!(
            ok.reserved,
            reserved_bits(true, false),
            "对端 reserved 原样回传"
        );
        assert_eq!(ok.peer_id, server_pid, "对端 peer id 原样回传");
    }

    #[tokio::test]
    async fn handshake_rejects_infohash_mismatch() {
        let (mut a, mut b) = duplex(128);
        let handle = tokio::spawn(async move {
            handshake(
                &mut a,
                &[5u8; 20],
                &[6u8; 20],
                true,
                false,
                DEFAULT_HANDSHAKE_TIMEOUT_SECS,
            )
            .await
        });
        mock_peer_handshake(&mut b, reserved_bits(true, false), [3u8; 20], [8u8; 20])
            .await
            .unwrap();
        let res = tokio::time::timeout(DUR5, handle).await.unwrap().unwrap();
        let err = res.expect_err("infohash 不匹配应失败");
        assert!(
            err.to_string().contains("infohash"),
            "错误应指明 infohash：{err}"
        );
    }

    #[tokio::test]
    async fn handshake_rejects_bad_protocol_name() {
        let (mut a, mut b) = duplex(128);
        let t = tokio::spawn(async move {
            handshake(
                &mut a,
                &[1u8; 20],
                &[2u8; 20],
                false,
                false,
                DEFAULT_HANDSHAKE_TIMEOUT_SECS,
            )
            .await
        });
        let mut head = Vec::new();
        head.push(19);
        head.extend_from_slice(b"BitTorrent protoc0l");
        head.extend_from_slice(&[0u8; 8]);
        head.extend_from_slice(&[1u8; 20]);
        head.extend_from_slice(&[2u8; 20]);
        b.write_all(&head).await.unwrap();
        b.flush().await.unwrap();
        let err = tokio::time::timeout(DUR5, t)
            .await
            .unwrap()
            .unwrap()
            .unwrap_err();
        assert!(
            err.to_string().contains("协议名"),
            "应报协议名不匹配：{err}"
        );
        drop(b);
        let (mut a2, mut b2) = duplex(128);
        let t2 = tokio::spawn(async move {
            handshake(
                &mut a2,
                &[1u8; 20],
                &[2u8; 20],
                false,
                false,
                DEFAULT_HANDSHAKE_TIMEOUT_SECS,
            )
            .await
        });
        b2.write_all(&[5]).await.unwrap();
        let err2 = tokio::time::timeout(DUR5, t2)
            .await
            .unwrap()
            .unwrap()
            .unwrap_err();
        assert!(
            err2.to_string().contains("长度"),
            "应报协议名长度非法：{err2}"
        );
        drop(b2);
    }

    #[tokio::test(start_paused = true)]
    async fn handshake_times_out_when_peer_silent() {
        let (mut a, b) = duplex(128);
        let res = handshake(
            &mut a,
            &[1u8; 20],
            &[2u8; 20],
            false,
            false,
            DEFAULT_HANDSHAKE_TIMEOUT_SECS,
        )
        .await;
        let err = res.expect_err("静默对端应握手超时");
        assert!(err.to_string().contains("超时"), "应报握手超时：{err}");
        drop(b);
    }

    #[tokio::test]
    async fn handshake_fails_on_immediate_eof() {
        let (mut a, b) = duplex(128);
        drop(b);
        assert!(handshake(
            &mut a,
            &[1u8; 20],
            &[2u8; 20],
            false,
            false,
            DEFAULT_HANDSHAKE_TIMEOUT_SECS
        )
        .await
        .is_err());
    }

    #[test]
    fn ut_metadata_request_exact_bytes() {
        assert_eq!(
            encode_ut_metadata(&UtMetadata::Request(5)),
            b"d8:msg_typei0e5:piecei5ee".as_slice()
        );
        assert_eq!(
            encode_ut_metadata(&UtMetadata::Reject(2)),
            b"d8:msg_typei2e5:piecei2ee".as_slice()
        );
        assert_eq!(
            encode_ut_metadata(&UtMetadata::Data {
                piece: 1,
                total_size: 10,
                data: b"ZZ".to_vec(),
            }),
            b"d8:msg_typei1e5:piecei1e10:total_sizei10eeZZ".as_slice()
        );
    }

    #[test]
    fn hash_request_codec_round_trip() {
        let root = [7u8; 32];
        let req = PeerMsg::HashRequest {
            root,
            base: 0,
            index: 12,
            length: 4,
            proof: 1,
        };
        let enc = encode_msg(&req);
        assert_eq!(&enc[4], &21);
        assert_eq!(enc.len(), 5 + 48);
        assert_eq!(decode_msg(&enc).unwrap(), req);
        let reject = PeerMsg::HashReject {
            root,
            base: 1,
            index: 8,
            length: 2,
            proof: 0,
        };
        let enc2 = encode_msg(&reject);
        assert_eq!(&enc2[4], &23);
        assert_eq!(decode_msg(&enc2).unwrap(), reject);
        let hashes = PeerMsg::Hashes {
            root,
            base: 0,
            index: 0,
            length: 2,
            proof: 1,
            hashes: vec![9u8; 64],
        };
        let enc3 = encode_msg(&hashes);
        assert_eq!(&enc3[4], &22);
        assert_eq!(decode_msg(&enc3).unwrap(), hashes);
    }

    #[test]
    fn hash_messages_reject_bad_lengths() {
        let mut enc = encode_msg(&PeerMsg::HashRequest {
            root: [0u8; 32],
            base: 0,
            index: 0,
            length: 2,
            proof: 0,
        });
        enc.pop();
        assert!(decode_msg(&enc).is_err());
        let mut enc2 = encode_msg(&PeerMsg::Hashes {
            root: [0u8; 32],
            base: 0,
            index: 0,
            length: 2,
            proof: 0,
            hashes: vec![1u8; 64],
        });
        enc2.push(0);
        assert!(decode_msg(&enc2).is_err(), "非 32 倍数哈希串拒绝");
    }

    #[test]
    fn reserved_v2_bit_round_trip() {
        let base = reserved_bits(true, true);
        assert!(!supports_v2(&base));
        let v2 = with_v2_support(base);
        assert!(supports_v2(&v2));
        assert!(v2[7] & 0x04 != 0, "fast 位保留");
        assert_eq!(v2[5], 0x10, "ext 位保留");
    }

    #[test]
    fn reserved_v2_bit_matches_libtorrent_0x10() {
        let base = reserved_bits(false, false);
        let v2 = with_v2_support(base);
        assert_eq!(v2[7], 0x10, "libtorrent write_handshake：*(ptr+7) |= 0x10");
        assert!(
            !supports_v2(&[0, 0, 0, 0, 0, 0, 0, 0x08]),
            "旧 0x08 位非 v2 支持位"
        );
    }

    #[tokio::test]
    async fn handshake_dual_accepts_alt_v2_hash() {
        let (mut a, mut b) = duplex(128);
        let ih = [3u8; 20];
        let alt = [4u8; 20];
        let server_pid = [9u8; 20];
        let alt_copy = alt;
        let handle = tokio::spawn(async move {
            handshake_dual(
                &mut a,
                &ih,
                Some(&alt_copy),
                &[6u8; 20],
                true,
                false,
                false,
                DEFAULT_HANDSHAKE_TIMEOUT_SECS,
            )
            .await
        });
        mock_peer_handshake(&mut b, reserved_bits(true, false), alt, server_pid)
            .await
            .unwrap();
        let ok = tokio::time::timeout(DUR5, handle)
            .await
            .expect("握手应在超时保护内完成")
            .unwrap()
            .unwrap();
        assert!(
            ok.v2_matched,
            "对端回 v2 截断 hash 应命中备选并标记 v2_matched"
        );
        assert_eq!(ok.peer_id, server_pid);
    }

    #[tokio::test]
    async fn handshake_dual_accepts_primary_hash_not_marked_v2() {
        let (mut a, mut b) = duplex(128);
        let ih = [3u8; 20];
        let alt = [4u8; 20];
        let server_pid = [9u8; 20];
        let alt_copy = alt;
        let handle = tokio::spawn(async move {
            handshake_dual(
                &mut a,
                &ih,
                Some(&alt_copy),
                &[6u8; 20],
                false,
                false,
                false,
                DEFAULT_HANDSHAKE_TIMEOUT_SECS,
            )
            .await
        });
        mock_peer_handshake(&mut b, reserved_bits(false, false), ih, server_pid)
            .await
            .unwrap();
        let ok = tokio::time::timeout(DUR5, handle)
            .await
            .expect("握手应在超时保护内完成")
            .unwrap()
            .unwrap();
        assert!(!ok.v2_matched, "命中主 hash（v1）不应标记 v2_matched");
    }

    #[tokio::test]
    async fn handshake_dual_rejects_third_hash() {
        let (mut a, mut b) = duplex(128);
        let ih = [3u8; 20];
        let alt = [4u8; 20];
        let alt_copy = alt;
        let handle = tokio::spawn(async move {
            handshake_dual(
                &mut a,
                &ih,
                Some(&alt_copy),
                &[6u8; 20],
                false,
                false,
                false,
                DEFAULT_HANDSHAKE_TIMEOUT_SECS,
            )
            .await
        });
        mock_peer_handshake(&mut b, reserved_bits(false, false), [7u8; 20], [8u8; 20])
            .await
            .unwrap();
        let res = tokio::time::timeout(DUR5, handle).await.unwrap().unwrap();
        let err = res.expect_err("第三方 hash 应拒绝");
        assert!(err.to_string().contains("infohash"), "{err}");
    }

    #[tokio::test]
    async fn handshake_dual_writes_v2_upgrade_reserved_bit_outbound() {
        let (mut a, mut b) = duplex(128);
        let ih = [3u8; 20];
        let handle = tokio::spawn(async move {
            handshake_dual(
                &mut a,
                &ih,
                None,
                &[6u8; 20],
                true,
                true,
                true,
                DEFAULT_HANDSHAKE_TIMEOUT_SECS,
            )
            .await
        });
        let mut head = [0u8; 28];
        b.read_exact(&mut head).await.unwrap();
        assert_eq!(head[0], 19);
        assert_eq!(&head[1..20], &PSTR[..]);
        assert_eq!(
            head[20..28],
            with_v2_support(reserved_bits(true, true))[..],
            "ext+fast 基础位 + v2 升级声明位"
        );
        assert_eq!(head[27] & 0x10, 0x10, "v2 升级声明位在 reserved[7]");
        assert_eq!(head[27] & 0x04, 0x04, "fast 位并存");
        let mut client_ih = [0u8; 20];
        b.read_exact(&mut client_ih).await.unwrap();
        let mut out = Vec::with_capacity(68);
        out.push(19);
        out.extend_from_slice(&PSTR[..]);
        out.extend_from_slice(&reserved_bits(true, true));
        out.extend_from_slice(&ih);
        out.extend_from_slice(&[9u8; 20]);
        b.write_all(&out).await.unwrap();
        b.flush().await.unwrap();
        let ok = tokio::time::timeout(DUR5, handle)
            .await
            .expect("握手应在超时保护内完成")
            .unwrap()
            .unwrap();
        assert!(!ok.v2_matched, "出站主 hash 命中不标记");
    }

    #[tokio::test]
    async fn handshake_dual_writes_fast_bit_off_when_disabled() {
        let (mut a, mut b) = duplex(128);
        let ih = [3u8; 20];
        let handle = tokio::spawn(async move {
            handshake_dual(
                &mut a,
                &ih,
                None,
                &[6u8; 20],
                true,
                false,
                false,
                DEFAULT_HANDSHAKE_TIMEOUT_SECS,
            )
            .await
        });
        mock_peer_handshake(&mut b, reserved_bits(true, false), [3u8; 20], [8u8; 20])
            .await
            .unwrap();
        let ok = tokio::time::timeout(DUR5, handle)
            .await
            .expect("握手应在超时保护内完成")
            .unwrap()
            .expect("fast 禁用出站握手应正常完成");
        assert_eq!(
            ok.reserved[7] & 0x04,
            0,
            "对端应答 reserved 不改变本端出站 fast 位断言（本端出站 = reserved_bits(true,false)，由 mock 断言）"
        );
        assert!(!ok.v2_matched);
    }

    #[test]
    fn ext_handshake_omits_version_when_anonymous() {
        let mut em = std::collections::BTreeMap::new();
        em.insert("ut_metadata", 1u8);
        let payload = ext_handshake_payload(&em, 51413, 5, Some(54321), true);
        let v = bencode::decode_all(&payload).unwrap();
        assert!(v.get("v").is_none(), "匿名模式不发版本串");
        assert_eq!(v.get_int("p"), Some(51413));
        let payload2 = ext_handshake_payload(&em, 51413, 5, Some(54321), false);
        let v2 = bencode::decode_all(&payload2).unwrap();
        assert_eq!(v2.get_str("v"), Some("ezr 2.0"));
    }

    #[test]
    fn ut_metadata_codec_round_trip() {
        let cases = vec![
            UtMetadata::Request(3),
            UtMetadata::Reject(7),
            UtMetadata::Data {
                piece: 0,
                total_size: 21,
                data: b"d4:infod6:lengthi1eee".to_vec(),
            },
            UtMetadata::Data {
                piece: 2,
                total_size: 16384,
                data: Vec::new(),
            },
        ];
        for m in &cases {
            let enc = encode_ut_metadata(m);
            assert_eq!(
                parse_ut_metadata(&enc).as_ref(),
                Some(m),
                "round-trip 失败：{m:?}"
            );
        }
    }

    #[test]
    fn ut_metadata_parse_rejects_garbage_and_unknown() {
        assert!(parse_ut_metadata(b"").is_none());
        assert!(parse_ut_metadata(b"garbage").is_none());
        let mut m = BTreeMap::new();
        m.insert(b"msg_type".to_vec(), BValue::Int(7));
        m.insert(b"piece".to_vec(), BValue::Int(0));
        let enc = bencode::encode(&BValue::Dict(m));
        assert!(parse_ut_metadata(&enc).is_none(), "未知 msg_type 应 None");
        let mut m2 = BTreeMap::new();
        m2.insert(b"msg_type".to_vec(), BValue::Int(0));
        let enc2 = bencode::encode(&BValue::Dict(m2));
        assert!(parse_ut_metadata(&enc2).is_none());
        let mut m3 = BTreeMap::new();
        m3.insert(b"msg_type".to_vec(), BValue::Int(1));
        m3.insert(b"piece".to_vec(), BValue::Int(0));
        let enc3 = bencode::encode(&BValue::Dict(m3));
        assert!(parse_ut_metadata(&enc3).is_none());
    }

    #[test]
    fn ext_handshake_round_trip_full_fields() {
        let mut em = BTreeMap::new();
        em.insert("ut_metadata", 1u8);
        em.insert("ut_pex", 2u8);
        let payload = ext_handshake_payload(&em, 51413, 5, Some(54321), false);
        let eh = parse_ext_handshake(&payload).expect("完整字段握手可解析");
        assert_eq!(eh.ut_metadata, Some(1));
        assert_eq!(eh.ut_pex, Some(2));
        assert_eq!(eh.p, Some(51413));
        assert_eq!(eh.reqq, Some(5));
        assert_eq!(eh.metadata_size, Some(54321));
        assert_eq!(eh.v.as_deref(), Some("ezr 2.0"));
        assert_eq!(
            eh.m.get("ut_metadata"),
            Some(&1),
            "per-peer m 映射含 ut_metadata"
        );
        assert_eq!(eh.m.get("ut_pex"), Some(&2), "per-peer m 映射含 ut_pex");
        assert!(
            std::str::from_utf8(&payload).unwrap().contains("4:reqqi5e"),
            "reqq 线格式含 reqq=5"
        );
        let mut em2 = BTreeMap::new();
        em2.insert("ut_metadata", 1u8);
        let p2 = ext_handshake_payload(&em2, 0, 250, None, false);
        let eh2 = parse_ext_handshake(&p2).expect("无 metadata_size 容忍");
        assert_eq!(eh2.metadata_size, None);
        assert_eq!(eh2.v.as_deref(), Some("ezr 2.0"));
    }

    #[test]
    fn ext_handshake_unknown_ext_names_preserved() {
        let mut m = BTreeMap::new();
        let mut md = BTreeMap::new();
        md.insert(b"ut_metadata".to_vec(), BValue::Int(3));
        md.insert(b"ut_pex".to_vec(), BValue::Int(4));
        md.insert(b"ut_holepunch".to_vec(), BValue::Int(9));
        m.insert(b"m".to_vec(), BValue::Dict(md));
        let payload = bencode::encode(&BValue::Dict(m));
        let eh = parse_ext_handshake(&payload).expect("未知扩展名保留在 m 映射");
        assert_eq!(eh.m.get("ut_holepunch"), Some(&9));
        assert_eq!(eh.ut_pex, Some(4));
    }

    #[test]
    fn ut_pex_round_trip_and_flags() {
        let st = PexState {
            added: compact_peer_bytes(
                std::net::IpAddr::V4(std::net::Ipv4Addr::new(127, 0, 0, 1)),
                6881,
            ),
            added_f: vec![0x02],
            dropped: compact_peer_bytes(
                std::net::IpAddr::V4(std::net::Ipv4Addr::new(10, 0, 0, 2)),
                5000,
            ),
            added6: compact_peer_bytes(std::net::IpAddr::V6("fe80::1".parse().unwrap()), 7000),
            dropped6: Vec::new(),
            added6_f: Vec::new(),
        };
        let enc = encode_ut_pex(&st);
        let back = parse_ut_pex(&enc).expect("ut_pex 往返");
        assert_eq!(back.added, st.added);
        assert_eq!(back.added_f, vec![0x02]);
        assert_eq!(back.dropped, st.dropped);
        assert_eq!(back.added6, st.added6);
        assert_eq!(back.dropped6, Vec::<u8>::new());
        let added = back.added_peers();
        assert_eq!(added.len(), 1);
        assert_eq!(added[0].port, 6881);
        assert_eq!(added[0].ip.to_string(), "127.0.0.1");
        assert_eq!(back.flags_of(0), 0x02, "added.f 旗标随索引取");
        assert_eq!(back.flags_of(1), 0x00, "缺旗标位宽容为 0");
        let d6 = back.dropped6_peers();
        assert!(d6.is_empty());
        let a6 = back.added6_peers();
        assert_eq!(a6.len(), 1);
        assert_eq!(a6[0].ip.to_string(), "fe80::1");
        assert_eq!(a6[0].port, 7000);
    }

    #[test]
    fn ut_pex_empty_state_encodes_minimal() {
        let enc = encode_ut_pex(&PexState::default());
        let back = parse_ut_pex(&enc).expect("空态可解析");
        assert_eq!(back, PexState::default());
        assert!(back.added_peers().is_empty());
    }

    #[test]
    fn ut_pex_parse_tolerates_garbage_and_partial() {
        assert!(parse_ut_pex(b"").is_some(), "空载荷 = 全空态（宽容）");
        let mut m = BTreeMap::new();
        m.insert(b"added".to_vec(), BValue::Bytes(vec![1, 2, 3]));
        let enc = bencode::encode(&BValue::Dict(m));
        let back = parse_ut_pex(&enc).expect("长度非 6 倍数容忍");
        assert!(back.added_peers().is_empty(), "非法长度解析为空");
    }

    #[test]
    fn allowed_fast_algorithm_known_vector() {
        let ih = [
            0xaa, 0xaa, 0xaa, 0xaa, 0xaa, 0xaa, 0xaa, 0xaa, 0xaa, 0xaa, 0xaa, 0xaa, 0xaa, 0xaa,
            0xaa, 0xaa, 0xaa, 0xaa, 0xaa, 0xaa,
        ];
        let ip = std::net::IpAddr::V4(std::net::Ipv4Addr::new(80, 4, 4, 200));
        let set = allowed_fast_set(ip, &ih, 1313, 7);
        assert_eq!(
            set,
            vec![1059, 431, 808, 1217, 287, 376, 1188],
            "BEP 6 附录金样（ip=80.4.4.200 k=7 sz=1313）"
        );
        let set9 = allowed_fast_set(ip, &ih, 1313, 9);
        assert_eq!(
            set9,
            vec![1059, 431, 808, 1217, 287, 376, 1188, 353, 508],
            "BEP 6 附录金样 k=9 组前缀恒等"
        );
    }

    #[test]
    fn allowed_fast_dedup_and_cap_and_ipv6_empty() {
        let ih = [0u8; 20];
        let ip = std::net::IpAddr::V4(std::net::Ipv4Addr::new(10, 0, 0, 1));
        let set = allowed_fast_set(ip, &ih, 5, 10);
        assert!(set.len() <= 5, "k 超过 piece 数时封顶");
        let mut sorted = set.clone();
        sorted.sort();
        sorted.dedup();
        assert_eq!(set.len(), sorted.len(), "allowed fast 集无重复");
        let v6 = std::net::IpAddr::V6("2001:db8::1".parse().unwrap());
        assert!(
            allowed_fast_set(v6, &ih, 100, 10).is_empty(),
            "IPv6 对端不发送"
        );
    }

    #[test]
    fn ext_handshake_v_capture() {
        let mut m = BTreeMap::new();
        m.insert(b"v".to_vec(), BValue::Bytes(b"BitComet 1.64".to_vec()));
        let payload = bencode::encode(&BValue::Dict(m));
        let eh = parse_ext_handshake(&payload).expect("仅 v 的扩展握手可解析");
        assert_eq!(eh.v.as_deref(), Some("BitComet 1.64"));
        assert_eq!(eh.ut_metadata, None);
        assert_eq!(eh.metadata_size, None);
    }

    #[test]
    fn ext_handshake_parse_tolerates_extra_keys_and_rejects_missing() {
        let mut m = BTreeMap::new();
        let mut md = BTreeMap::new();
        md.insert(b"ut_metadata".to_vec(), BValue::Int(3));
        md.insert(b"ut_pex".to_vec(), BValue::Int(4));
        m.insert(b"m".to_vec(), BValue::Dict(md));
        m.insert(b"metadata_size".to_vec(), BValue::Int(484));
        m.insert(b"p".to_vec(), BValue::Int(6881));
        let payload = bencode::encode(&BValue::Dict(m));
        let eh = parse_ext_handshake(&payload).expect("额外键容忍");
        assert_eq!(eh.ut_metadata, Some(3));
        assert_eq!(eh.metadata_size, Some(484));
        let mut m2 = BTreeMap::new();
        m2.insert(b"metadata_size".to_vec(), BValue::Int(484));
        let p2 = bencode::encode(&BValue::Dict(m2));
        let eh2 = parse_ext_handshake(&p2).expect("缺 m 容忍（v 优先口径）");
        assert_eq!(eh2.ut_metadata, None);
        assert_eq!(eh2.metadata_size, Some(484));
        let mut m3 = BTreeMap::new();
        let mut md3 = BTreeMap::new();
        md3.insert(b"ut_metadata".to_vec(), BValue::Int(1));
        m3.insert(b"m".to_vec(), BValue::Dict(md3));
        let p3 = bencode::encode(&BValue::Dict(m3));
        let eh3 = parse_ext_handshake(&p3).expect("缺 metadata_size 容忍");
        assert_eq!(eh3.ut_metadata, Some(1));
        assert_eq!(parse_ext_handshake(b"junk"), None);
    }
}
