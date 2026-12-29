use std::collections::{BTreeMap, HashMap, HashSet};
use std::net::IpAddr;
use std::sync::Arc;
use std::time::Duration;

use tokio::io::{AsyncRead, AsyncWrite, AsyncWriteExt};
use tokio::sync::mpsc;

use super::conn::{ConnStat, DlFlow, PeerCandidate, PeerIn, PeerOut, PieceOrderCache};
use super::pieceio::{
    claimed_blocks, issue_requests, on_block, read_upload_blocks, upload_read_plan,
};
use super::{addr_ip, addr_sock, PartialPieces};
use crate::engine::{BtEvt, BtShared};
use crate::pieces::PieceMap;
use crate::throttle::Throttle;
use crate::tunables::BtTunables;
use crate::{peer, BtError};

pub(super) const UPLOAD_BLOCK: usize = 16 * 1024;

pub(super) const BAD_PIECE_BAN_THRESHOLD: u32 = 3;

pub(super) const INVALID_REQUEST_BAN_THRESHOLD: u32 = 3;

/// 握手 hash 计划（BEP-52/libtorrent bt_peer_connection.cpp 同源）：
/// - `infohash`：出站 = 实际拨号 hash（混合任务对已声明 v2 的对端用 v2 截断 hash，
///   其余用 v1 hash；v2-only 任务恒为截断 v2 hash）；入站 = 任务主 hash；
/// - `alt`：入站备选 hash（混合任务的 v2 截断 hash，session_impl find_torrent
///   双 hash 归属同任务同源）；出站恒 None（echo 必须等于拨号 hash）；
/// - `v2_upgrade`：出站以 v1 hash 拨号但本端支持 v2（reserved[7] |= 0x10 声明升级）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct PeerDial {
    pub infohash: [u8; 20],
    pub alt: Option<[u8; 20]>,
    pub v2_upgrade: bool,
    /// 本连接拨号 hash 为 v2 截断 hash（libtorrent protocol_v2 同源）：
    /// v2-only 任务恒 true；hybrid 对已声明 v2 的对端升级重拨 true；
    /// v1 初拨 false。v2 归属以此为准——reserved[7] 0x10 在 lt 仅是
    /// 「hybrid 中 v1 对端的升级声明」（bt_peer_connection.cpp 同源），
    /// v2-only 拨号对端不会置位。
    pub v2: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum BanKind {
    Leech,
    BadPiece,
    Protocol,
}

pub(super) async fn run_peer_loop<S>(
    conn_id: usize,
    mut sock: S,
    dial: PeerDial,
    peer_id: &[u8; 20],
    handshake_timeout_secs: u64,
    initiator: bool,
    utp: bool,
    tx: mpsc::Sender<(usize, PeerIn)>,
    dl_flow: Arc<DlFlow>,
) where
    S: AsyncRead + AsyncWrite + Unpin + Send + 'static,
{
    let (out_tx, mut out_rx) = mpsc::channel::<PeerOut>(64);

    let our_fast = crate::tunables::fast_extension_enabled();
    let hs = peer::handshake_dual(
        &mut sock,
        &dial.infohash,
        dial.alt.as_ref(),
        peer_id,
        initiator,
        our_fast,
        dial.v2_upgrade,
        handshake_timeout_secs,
    )
    .await;
    match hs {
        Ok(ok) => {
            if ok.peer_id == *peer_id {
                let _ = sock.shutdown().await;
                let _ = tx
                    .send((
                        conn_id,
                        PeerIn::Closed {
                            reason: "self".into(),
                        },
                    ))
                    .await;
                return;
            }
            let peer_claims_v2 = peer::supports_v2(&ok.reserved);
            let dial_v2 = dial.v2;
            if !initiator && dial.alt.is_none() && peer_claims_v2 {
                let _ = sock.shutdown().await;
                let _ = tx
                    .send((
                        conn_id,
                        PeerIn::Closed {
                            reason: "invalid infohash".into(),
                        },
                    ))
                    .await;
                return;
            }
            let client = crate::peer_id::client_display(None, &ok.peer_id);
            let ext_metadata = ok.reserved[5] & 0x10 != 0;
            let fast = ok.reserved[7] & 0x04 != 0 && our_fast;
            let v2 = dial_v2 || ok.v2_matched || peer_claims_v2;
            if tx
                .send((
                    conn_id,
                    PeerIn::Connected {
                        client,
                        peer_id: ok.peer_id,
                        out: out_tx,
                        ext_metadata,
                        fast,
                        v2,
                        utp,
                    },
                ))
                .await
                .is_err()
            {
                return;
            }
            peer_pump(conn_id, sock, &mut out_rx, tx, dl_flow).await;
        }
        Err(e) => {
            let _ = tx
                .send((
                    conn_id,
                    PeerIn::Closed {
                        reason: e.to_string(),
                    },
                ))
                .await;
        }
    }
}

pub(super) async fn peer_pump<S>(
    conn_id: usize,
    sock: S,
    out_rx: &mut mpsc::Receiver<PeerOut>,
    tx: mpsc::Sender<(usize, PeerIn)>,
    dl_flow: Arc<DlFlow>,
) where
    S: AsyncRead + AsyncWrite + Unpin + Send + 'static,
{
    let (mut rd, mut wr) = tokio::io::split(sock);
    let tx_read = tx.clone();
    let reader = tokio::spawn(async move {
        loop {
            match peer::read_msg(&mut rd).await {
                Ok(m) => {
                    if let peer::PeerMsg::Block { data, .. } = &m {
                        if let Ok(path) = std::env::var("EZR_QAPROBE") {
                            if let Ok(mut lf) = std::fs::OpenOptions::new()
                                .create(true)
                                .append(true)
                                .open(&path)
                            {
                                let _ = std::io::Write::write_all(
                                    &mut lf,
                                    format!(
                                        "block-recv len={}
",
                                        data.len()
                                    )
                                    .as_bytes(),
                                );
                            }
                        }
                        dl_flow.global.acquire(data.len() as u64).await;
                        dl_flow.task.acquire(data.len() as u64).await;
                    }
                    if tx_read.send((conn_id, PeerIn::Msg(m))).await.is_err() {
                        return;
                    }
                }
                Err(e) => {
                    if matches!(e, BtError::Peer(_)) {
                        let _ = tx_read.send((conn_id, PeerIn::ProtocolViolation)).await;
                    } else {
                        let _ = tx_read
                            .send((
                                conn_id,
                                PeerIn::Closed {
                                    reason: e.to_string(),
                                },
                            ))
                            .await;
                    }
                    return;
                }
            }
        }
    });
    loop {
        // recv 是 channel 操作（取消安全），timeout 到期仅代表本窗内无出站帧，
        // 不存在半帧消费问题；读半部仍由独立 reader 任务独占。
        match tokio::time::timeout(
            std::time::Duration::from_secs(PEER_KEEPALIVE_SECS),
            out_rx.recv(),
        )
        .await
        {
            Ok(Some(PeerOut::Send(m))) => {
                let frame = peer::encode_msg(&m);
                if wr.write_all(&frame).await.is_err() {
                    let _ = tx
                        .send((
                            conn_id,
                            PeerIn::Closed {
                                reason: "写入失败".into(),
                            },
                        ))
                        .await;
                    break;
                }
                let _ = wr.flush().await;
            }
            Ok(Some(PeerOut::Drop)) | Ok(None) => {
                let _ = tx
                    .send((
                        conn_id,
                        PeerIn::Closed {
                            reason: "引擎断开".into(),
                        },
                    ))
                    .await;
                break;
            }
            Err(_idle) => {
                // 线路空闲超阈值：发 keep-alive（0 长帧）防对端按 ~2 分钟静默超时断连。
                // timeout 每轮重置，仅连续空闲达阈值才触发；被置换连接先收
                // PeerOut::Drop（优先级高于保活），二者不竞争。
                let frame = peer::encode_msg(&peer::PeerMsg::KeepAlive);
                if wr.write_all(&frame).await.is_err() {
                    let _ = tx
                        .send((
                            conn_id,
                            PeerIn::Closed {
                                reason: "写入失败".into(),
                            },
                        ))
                        .await;
                    break;
                }
                let _ = wr.flush().await;
            }
        }
    }
    graceful_close(wr, reader, Duration::from_secs(GRACE_CLOSE_SECS)).await;
}

pub(super) const GRACE_CLOSE_SECS: u64 = 5;

/// 线路空闲超过该秒数发送 keep-alive（0 长帧）：对端普遍按 ~2 分钟静默断连（BEP 3 惯例），
/// 90s 低于该阈值、高于空闲置换窗（默认 60s）——被置换连接先收 PeerOut::Drop，
/// keep-alive 不与之竞争。做种任务不参与空闲置换（!seeding 门控），
/// 其长闲置连接依赖本保活维持（遗留受限项「ezr 不发 KeepAlive」的修复）。
pub(super) const PEER_KEEPALIVE_SECS: u64 = 90;

pub(super) async fn graceful_close<W>(
    mut wr: W,
    reader: tokio::task::JoinHandle<()>,
    grace: Duration,
) where
    W: AsyncWrite + Unpin,
{
    let _ = wr.shutdown().await;
    drop(wr);
    let mut reader = reader;
    let _ = tokio::time::timeout(grace, &mut reader).await;
    reader.abort();
}
pub(super) struct PeerMsgOutcome {
    pub(super) ban: Option<BanKind>,
    pub(super) pex: Option<peer::PexState>,
    pub(super) ext_handshake: bool,
    pub(super) holepunch: Option<crate::holepunch::HolepunchMsg>,
    pub(super) hashes: Option<HashesIn>,
    pub(super) hash_reject: Option<[u8; 32]>,
}

#[derive(Clone, Debug)]
pub(super) struct HashesIn {
    pub(super) root: [u8; 32],
    pub(super) base: u32,
    pub(super) index: u32,
    pub(super) hashes: Vec<u8>,
}

pub(super) async fn handle_peer_msg(
    conn_id: usize,
    msg: peer::PeerMsg,
    conns: &mut HashMap<usize, ConnStat>,
    pmap: &PieceMap,
    spec: &crate::engine::BtSpec,
    tun: &BtTunables,
    permits: Arc<tokio::sync::Semaphore>,
    ul: &Arc<Throttle>,
    task_ul: &Arc<Throttle>,
    done: &mut HashSet<u32>,
    downloaded: &mut u64,
    files: &mut HashMap<usize, tokio::fs::File>,
    partial: &mut PartialPieces,
    order: &mut PieceOrderCache,
    upload_paused: bool,
    superseed: &mut Option<crate::superseed::SuperSeedState>,
) -> PeerMsgOutcome {
    let mut out = PeerMsgOutcome {
        ban: None,
        pex: None,
        ext_handshake: false,
        holepunch: None,
        hashes: None,
        hash_reject: None,
    };
    let Some(st) = conns.get_mut(&conn_id) else {
        return out;
    };
    match msg {
        peer::PeerMsg::Bitfield(bits) => {
            for (i, b) in bits.iter().enumerate() {
                for bit in 0..8u32 {
                    if b & (0x80 >> bit) != 0 {
                        let p = (i as u32) * 8 + bit;
                        if st.has.insert(p) && pmap.covers(p) {
                            order.peer_gained(p);
                        }
                    }
                }
            }
            let want = st.has.iter().any(|p| !done.contains(p) && pmap.covers(*p));
            if want {
                send(conn_id, st, peer::PeerMsg::Interested).await;
                let claimed = claimed_blocks(conns, partial);
                if let Some(st) = conns.get_mut(&conn_id) {
                    issue_requests(conn_id, st, &claimed, pmap, tun, done, partial, order).await;
                }
            }
        }
        peer::PeerMsg::Have(p) => {
            if st.has.insert(p) && pmap.covers(p) {
                order.peer_gained(p);
            }
            let want = !done.contains(&p) && pmap.covers(p);
            if want {
                send(conn_id, st, peer::PeerMsg::Interested).await;
                if !st.peer_choking || (st.fast && st.allowed_fast.contains(&p)) {
                    // 按需计算：claimed 只在确实要补请求时构建，
                    // 控制消息（KeepAlive/Request/Cancel/…）零开销直达。
                    let claimed = claimed_blocks(conns, partial);
                    if let Some(st) = conns.get_mut(&conn_id) {
                        issue_requests(conn_id, st, &claimed, pmap, tun, done, partial, order)
                            .await;
                    }
                }
            }
        }
        peer::PeerMsg::Unchoke => {
            st.peer_choking = false;
            let claimed = claimed_blocks(conns, partial);
            if let Some(st) = conns.get_mut(&conn_id) {
                issue_requests(conn_id, st, &claimed, pmap, tun, done, partial, order).await;
            }
        }
        peer::PeerMsg::Choke => {
            st.peer_choking = true;
            st.inflight.clear();
        }
        peer::PeerMsg::Block { index, begin, data } => {
            out.ban = on_block(
                conn_id, index, begin, data, conns, pmap, spec, done, downloaded, files, partial,
                order,
            )
            .await;
            return out;
        }
        peer::PeerMsg::Request {
            index,
            begin,
            length,
        } => {
            if let Some(ss) = superseed.as_mut() {
                if let Some(cur) = ss.assigned_of(u64::try_from(conn_id).unwrap_or(0)) {
                    if index != cur {
                        let next = ss.assign(u64::try_from(conn_id).unwrap_or(0), Some(cur));
                        if let Some(next) = next {
                            send(conn_id, st, peer::PeerMsg::Have(next)).await;
                        }
                        if st.fast {
                            send(
                                conn_id,
                                st,
                                peer::PeerMsg::RejectRequest {
                                    index,
                                    begin,
                                    length,
                                },
                            )
                            .await;
                        }
                        return out;
                    }
                }
            }
            let mut allowed = !st.am_choking || (st.fast && st.declared_fast.contains(&index));
            allowed = allowed && !upload_paused;
            let have = done.contains(&index);
            let valid_len = length > 0 && length as usize <= UPLOAD_BLOCK * 2;
            if allowed && have && valid_len {
                if let Some(plan) =
                    upload_read_plan(pmap, &spec.save_dir, index, begin, length as usize)
                {
                    st.cum_up += u64::from(length);
                    let out = st.peer_out.clone();
                    let ul = ul.clone();
                    let task_ul = task_ul.clone();
                    tokio::spawn(async move {
                        let data = {
                            let _permit = permits.acquire().await;
                            read_upload_blocks(plan, length as usize).await
                        };
                        if let Some(data) = data {
                            ul.acquire(data.len() as u64).await;
                            task_ul.acquire(data.len() as u64).await;
                            let _ = out
                                .send(PeerOut::Send(peer::PeerMsg::Block { index, begin, data }))
                                .await;
                        }
                    });
                } else if st.fast {
                    send(
                        conn_id,
                        st,
                        peer::PeerMsg::RejectRequest {
                            index,
                            begin,
                            length,
                        },
                    )
                    .await;
                } else {
                    out.ban = count_invalid_request(st);
                }
            } else if allowed && (!have || !valid_len) {
                if st.fast {
                    send(
                        conn_id,
                        st,
                        peer::PeerMsg::RejectRequest {
                            index,
                            begin,
                            length,
                        },
                    )
                    .await;
                } else {
                    out.ban = count_invalid_request(st);
                }
            } else if st.fast {
                send(
                    conn_id,
                    st,
                    peer::PeerMsg::RejectRequest {
                        index,
                        begin,
                        length,
                    },
                )
                .await;
            }
        }
        peer::PeerMsg::Cancel { .. } => {}
        peer::PeerMsg::Interested => {
            st.peer_interested = true;
        }
        peer::PeerMsg::NotInterested => {
            st.peer_interested = false;
            if !st.am_choking {
                st.am_choking = true;
                send(conn_id, st, peer::PeerMsg::Choke).await;
            }
        }
        peer::PeerMsg::KeepAlive | peer::PeerMsg::Port(_) | peer::PeerMsg::Suggest(_) => {}

        peer::PeerMsg::HaveAll => {
            if st.fast {
                for &p in pmap.covered_pieces() {
                    if st.has.insert(p) {
                        order.peer_gained(p);
                    }
                }
                let want = pmap
                    .covered_pieces()
                    .iter()
                    .any(|&p| !done.contains(&p) && pmap.covers(p));
                if want {
                    send(conn_id, st, peer::PeerMsg::Interested).await;
                    let claimed = claimed_blocks(conns, partial);
                    if let Some(st) = conns.get_mut(&conn_id) {
                        issue_requests(conn_id, st, &claimed, pmap, tun, done, partial, order)
                            .await;
                    }
                }
            }
        }
        peer::PeerMsg::HaveNone => {
            if st.fast {
                for &p in st.has.iter() {
                    if pmap.covers(p) {
                        order.peer_lost(p);
                    }
                }
                st.has.clear();
            }
        }
        peer::PeerMsg::AllowedFast(p) => {
            if st.fast && st.allowed_fast.insert(p) && !done.contains(&p) && pmap.covers(p) {
                send(conn_id, st, peer::PeerMsg::Interested).await;
                if st.has.contains(&p) {
                    let claimed = claimed_blocks(conns, partial);
                    if let Some(st) = conns.get_mut(&conn_id) {
                        issue_requests(conn_id, st, &claimed, pmap, tun, done, partial, order)
                            .await;
                    }
                }
            }
        }
        peer::PeerMsg::RejectRequest {
            index,
            begin,
            length,
        } => {
            if st.fast {
                let key = (index, begin);
                let _ = length;
                let _ = st.inflight.remove(&key);
            }
        }

        peer::PeerMsg::Extended { ext_id, payload } => {
            if ext_id == 0 {
                if let Some(eh) = peer::parse_ext_handshake(&payload) {
                    out.ext_handshake = true;
                    if eh.p.is_some() {
                        st.listen_port = eh.p;
                    }
                    for (name, id) in eh.m {
                        if id == 0 {
                            st.ext_map.remove(&name);
                        } else {
                            st.ext_map.insert(name, id);
                        }
                    }
                    if let Some(v) = eh.v {
                        let disp = crate::peer_id::client_display(
                            Some(&v),
                            &st.peer_id.unwrap_or([0u8; 20]),
                        );
                        if st.client != disp {
                            st.client = disp;
                        }
                    }
                }
            } else {
                if let Some(um) = peer::parse_ut_metadata(&payload) {
                    match um {
                        peer::UtMetadata::Request(piece) => {
                            let total = spec.meta.info_bytes.len() as u32;
                            let start = piece as usize * 16 * 1024;
                            let reply_id = st.ext_map.get("ut_metadata").copied().unwrap_or(1u8);
                            if start < spec.meta.info_bytes.len() {
                                let end = (start + 16 * 1024).min(spec.meta.info_bytes.len());
                                let data = spec.meta.info_bytes[start..end].to_vec();
                                let _ = total;
                                send(
                                    conn_id,
                                    st,
                                    peer::PeerMsg::Extended {
                                        ext_id: reply_id,
                                        payload: peer::encode_ut_metadata(
                                            &peer::UtMetadata::Data {
                                                piece,
                                                total_size: total,
                                                data,
                                            },
                                        ),
                                    },
                                )
                                .await;
                            } else {
                                send(
                                    conn_id,
                                    st,
                                    peer::PeerMsg::Extended {
                                        ext_id: reply_id,
                                        payload: peer::encode_ut_metadata(
                                            &peer::UtMetadata::Reject(piece),
                                        ),
                                    },
                                )
                                .await;
                            }
                        }
                        peer::UtMetadata::Data { .. } | peer::UtMetadata::Reject(_) => {}
                    }
                } else if payload.len() > 500 * 1024 {
                    out.ban = Some(BanKind::Protocol);
                } else if let Some(ps) = peer::parse_ut_pex(&payload) {
                    out.pex = Some(ps);
                } else if let Ok(hp) = crate::holepunch::parse_holepunch(&payload) {
                    out.holepunch = Some(hp);
                }
            }
        }
        peer::PeerMsg::HashRequest {
            root,
            base,
            index,
            length,
            proof,
        } => {
            let granule = crate::hashfetch::piece_granule(spec.meta.piece_length);
            let layer = if base == granule && proof == 0 && length > 0 {
                spec.meta.piece_layers.get(&root)
            } else {
                None
            };
            let served = layer.and_then(|bytes| {
                let off = index as usize * 32;
                (off < bytes.len()).then(|| {
                    let end = (off + length as usize * 32).min(bytes.len());
                    bytes[off..end].to_vec()
                })
            });
            match served {
                Some(hashes) => {
                    send(
                        conn_id,
                        st,
                        peer::PeerMsg::Hashes {
                            root,
                            base,
                            index,
                            length,
                            proof,
                            hashes,
                        },
                    )
                    .await;
                }
                None => {
                    send(
                        conn_id,
                        st,
                        peer::PeerMsg::HashReject {
                            root,
                            base,
                            index,
                            length,
                            proof,
                        },
                    )
                    .await;
                }
            }
        }
        peer::PeerMsg::Hashes {
            root,
            base,
            index,
            hashes,
            ..
        } => {
            out.hashes = Some(HashesIn {
                root,
                base,
                index,
                hashes,
            });
        }
        peer::PeerMsg::HashReject { root, .. } => {
            out.hash_reject = Some(root);
        }
        peer::PeerMsg::Unknown(..) => {
            out.ban = Some(BanKind::Protocol);
        }
    }
    out
}

pub(super) fn count_invalid_request(st: &mut ConnStat) -> Option<BanKind> {
    st.invalid_requests = st.invalid_requests.saturating_add(1);
    (st.invalid_requests >= INVALID_REQUEST_BAN_THRESHOLD).then_some(BanKind::Protocol)
}

pub(super) async fn ban_and_drop(
    conns: &mut HashMap<usize, ConnStat>,
    candidates: &mut HashMap<(IpAddr, u16), PeerCandidate>,
    order: &mut PieceOrderCache,
    pmap: &PieceMap,
    conn_id: usize,
    shared: &Arc<BtShared>,
    evt_tx: &mpsc::Sender<BtEvt>,
    kind: BanKind,
    until: Option<std::time::Instant>,
) {
    let Some(st) = conns.remove(&conn_id) else {
        return;
    };
    if let Some(ip) = addr_ip(&st.addr) {
        let reason = match kind {
            BanKind::Leech => "leech",
            BanKind::BadPiece => "bad_piece",
            BanKind::Protocol => "protocol",
        };
        match until {
            Some(u) => shared.blacklist_add_until(ip, reason, u),
            None => shared.blacklist_add_with(ip, reason),
        }
        let toast = match kind {
            BanKind::Leech => format!("⛔ 已封禁吸血对端 {ip}（只下载不上传）"),
            BanKind::BadPiece => format!("⛔ 已封禁对端 {ip}（连续提供坏块）"),
            BanKind::Protocol => format!("⛔ 已封禁对端 {ip}（协议违规）"),
        };
        let _ = evt_tx.send(BtEvt::Toast(toast)).await;
    }
    for &p in st
        .has
        .iter()
        .filter(|&p| pmap.covers(*p))
        .collect::<Vec<_>>()
    {
        order.peer_lost(p);
    }
    if let Some(key) = addr_sock(&st.addr) {
        candidates.remove(&key);
    }
    let _ = st.peer_out.send(PeerOut::Drop).await;
}

pub(super) async fn send(_conn_id: usize, st: &mut ConnStat, m: peer::PeerMsg) {
    let _ = st.peer_out.send(PeerOut::Send(m)).await;
}

pub(super) fn assemble_contiguous(entry: &BTreeMap<u32, Vec<u8>>, plen: usize) -> Option<Vec<u8>> {
    let mut cursor = 0usize;
    let mut buf: Vec<u8> = Vec::with_capacity(plen);
    for (off, blk) in entry.iter() {
        if *off as usize != cursor || cursor + blk.len() > plen {
            return None;
        }
        buf.extend_from_slice(blk);
        cursor += blk.len();
    }
    if cursor == plen {
        Some(buf)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    #[cfg(test)]
    use sha1::{Digest as _, Sha1};

    use super::super::conn::new_conn_stat;
    use super::super::tests::*;
    use super::*;
    use crate::bencode::{encode, BValue};
    use crate::engine::make_meta;
    use crate::metainfo::TorrentMeta;
    use crate::model::BtFile;

    #[tokio::test]
    pub(crate) async fn request_handler_serves_only_when_not_choking() {
        let piece_len = 16 * 1024;
        let data: Vec<u8> = (0..16_384usize).map(|i| (i % 211) as u8).collect();
        let dir = crate::testutil::uniq_tmp_dir("ezr-bteng-serve-gate");
        let save_dir = dir.to_string_lossy().into_owned();
        let files = vec![BtFile {
            path: "g.bin".into(),
            size: data.len() as u64,
            selected: true,
        }];
        std::fs::write(format!("{save_dir}/g.bin"), &data).unwrap();
        let mut handles: HashMap<usize, tokio::fs::File> = HashMap::new();
        let fh = tokio::fs::OpenOptions::new()
            .read(true)
            .open(format!("{save_dir}/g.bin"))
            .await
            .unwrap();
        handles.insert(0, fh);

        let meta = {
            let mut pieces = Vec::new();
            let mut h = Sha1::new();
            h.update(&data);
            pieces.extend_from_slice(&h.finalize());
            use crate::bencode::{encode, BValue};
            let mut info = BTreeMap::new();
            info.insert(b"length".to_vec(), BValue::Int(data.len() as i64));
            info.insert(b"name".to_vec(), BValue::Bytes(b"g.bin".to_vec()));
            info.insert(b"piece length".to_vec(), BValue::Int(piece_len as i64));
            info.insert(b"pieces".to_vec(), BValue::Bytes(pieces));
            let mut root = BTreeMap::new();
            root.insert(
                b"announce".to_vec(),
                BValue::Bytes(b"udp://127.0.0.1:1/announce".to_vec()),
            );
            root.insert(b"info".to_vec(), BValue::Dict(info));
            TorrentMeta::parse(&encode(&BValue::Dict(root))).unwrap()
        };
        let spec = crate::engine::BtSpec {
            id: 97,
            source: "/tmp/g.torrent".into(),
            meta,
            save_dir: save_dir.clone(),
            name: "g.bin".into(),
            files,
            trackers: vec![],
            concurrency: 4,
            proxy_endpoint: None,
            seeding: false,
            recheck_all: false,
            trusted_done: Vec::new(),
            upload_paused: false,
            max_download_speed: 0,
            max_upload_speed: 0,
            tunables: Default::default(),
            sequential: false,
        };
        let pmap = PieceMap::new(&spec.files, spec.meta.piece_length);
        let mut done: HashSet<u32> = HashSet::new();
        done.insert(0);
        let mut downloaded = data.len() as u64;
        let mut partial: PartialPieces = HashMap::new();

        let mut choking = new_conn_stat("10.0.0.9:999".into());
        let (tx_a, mut rx_a) = mpsc::channel(8);
        choking.peer_out = tx_a;
        let mut conns = HashMap::from([(1usize, choking)]);
        conns.get_mut(&1).unwrap().cum_up = 0;
        handle_peer_msg(
            1,
            peer::PeerMsg::Request {
                index: 0,
                begin: 0,
                length: 4096,
            },
            &mut conns,
            &pmap,
            &spec,
            &BtTunables::default(),
            Arc::new(tokio::sync::Semaphore::new(8)),
            &test_ul(),
            &test_ul(),
            &mut done,
            &mut downloaded,
            &mut handles,
            &mut partial,
            &mut PieceOrderCache::new(),
            false,
            &mut None,
        )
        .await;
        assert!(
            rx_a.try_recv().is_err(),
            "我方 choke 状态下 request 不被服务（反吸血闸门）"
        );

        if let Some(st) = conns.get_mut(&1) {
            st.am_choking = false;
        }
        handle_peer_msg(
            1,
            peer::PeerMsg::Request {
                index: 0,
                begin: 0,
                length: 4096,
            },
            &mut conns,
            &pmap,
            &spec,
            &BtTunables::default(),
            Arc::new(tokio::sync::Semaphore::new(8)),
            &test_ul(),
            &test_ul(),
            &mut done,
            &mut downloaded,
            &mut handles,
            &mut partial,
            &mut PieceOrderCache::new(),
            false,
            &mut None,
        )
        .await;
        let served =
            tokio::time::timeout(std::time::Duration::from_millis(2000), rx_a.recv()).await;
        match served {
            Ok(Some(PeerOut::Send(peer::PeerMsg::Block {
                index,
                begin,
                data: blk,
            }))) => {
                assert_eq!((index, begin), (0, 0));
                assert_eq!(blk, &data[..4096]);
            }
            other => panic!("unchoke 后 request 应被服务（spawn 任务送出 Block）：{other:?}"),
        }
        assert_eq!(
            conns[&1].cum_up, 4096,
            "serve 决策时计入 cum_up（读盘失败才可能多计）"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    pub(crate) async fn request_serve_does_not_block_engine_loop_when_out_channel_full() {
        let piece_len = 16 * 1024;
        let data: Vec<u8> = (0..16_384usize).map(|i| (i % 211) as u8).collect();
        let dir = crate::testutil::uniq_tmp_dir("ezr-bteng-serve-nonblock");
        let save_dir = dir.to_string_lossy().into_owned();
        let files = vec![BtFile {
            path: "g.bin".into(),
            size: data.len() as u64,
            selected: true,
        }];
        std::fs::write(format!("{save_dir}/g.bin"), &data).unwrap();
        let meta = {
            let mut pieces = Vec::new();
            let mut h = Sha1::new();
            h.update(&data);
            pieces.extend_from_slice(&h.finalize());
            use crate::bencode::{encode, BValue};
            let mut info = BTreeMap::new();
            info.insert(b"length".to_vec(), BValue::Int(data.len() as i64));
            info.insert(b"name".to_vec(), BValue::Bytes(b"g.bin".to_vec()));
            info.insert(b"piece length".to_vec(), BValue::Int(piece_len as i64));
            info.insert(b"pieces".to_vec(), BValue::Bytes(pieces));
            let mut root = BTreeMap::new();
            root.insert(
                b"announce".to_vec(),
                BValue::Bytes(b"udp://127.0.0.1:1/announce".to_vec()),
            );
            root.insert(b"info".to_vec(), BValue::Dict(info));
            TorrentMeta::parse(&encode(&BValue::Dict(root))).unwrap()
        };
        let spec = crate::engine::BtSpec {
            id: 98,
            source: "/tmp/g.torrent".into(),
            meta,
            save_dir: save_dir.clone(),
            name: "g.bin".into(),
            files,
            trackers: vec![],
            concurrency: 4,
            proxy_endpoint: None,
            seeding: false,
            recheck_all: false,
            trusted_done: Vec::new(),
            upload_paused: false,
            max_download_speed: 0,
            max_upload_speed: 0,
            tunables: Default::default(),
            sequential: false,
        };
        let pmap = PieceMap::new(&spec.files, spec.meta.piece_length);
        let mut done: HashSet<u32> = HashSet::new();
        done.insert(0);
        let mut downloaded = data.len() as u64;
        let mut partial: PartialPieces = HashMap::new();

        let mut st = new_conn_stat("10.0.0.9:999".into());
        st.am_choking = false;
        let (tx_a, rx_a) = mpsc::channel(1);
        tx_a.send(PeerOut::Drop).await.unwrap();
        st.peer_out = tx_a;
        let mut conns = HashMap::from([(1usize, st)]);
        let _keep_rx = rx_a;
        let mut handles: HashMap<usize, tokio::fs::File> = HashMap::new();
        let fh = tokio::fs::OpenOptions::new()
            .read(true)
            .open(format!("{save_dir}/g.bin"))
            .await
            .unwrap();
        handles.insert(0, fh);

        let serve = tokio::time::timeout(
            std::time::Duration::from_millis(2000),
            handle_peer_msg(
                1,
                peer::PeerMsg::Request {
                    index: 0,
                    begin: 0,
                    length: 4096,
                },
                &mut conns,
                &pmap,
                &spec,
                &BtTunables::default(),
                Arc::new(tokio::sync::Semaphore::new(8)),
                &test_ul(),
                &test_ul(),
                &mut done,
                &mut downloaded,
                &mut handles,
                &mut partial,
                &mut PieceOrderCache::new(),
                false,
                &mut None,
            ),
        )
        .await;
        assert!(
            serve.is_ok(),
            "out 通道满且无人排水时 request 服务不得阻塞引擎循环（上传读盘+发送必须移出引擎任务）"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    pub(crate) async fn request_serve_keeps_engine_handle_cursor_untouched() {
        let piece_len = 16 * 1024;
        let data: Vec<u8> = (0..16_384usize).map(|i| (i % 211) as u8).collect();
        let dir = crate::testutil::uniq_tmp_dir("ezr-bteng-serve-cursor");
        let save_dir = dir.to_string_lossy().into_owned();
        let files = vec![BtFile {
            path: "g.bin".into(),
            size: data.len() as u64,
            selected: true,
        }];
        std::fs::write(format!("{save_dir}/g.bin"), &data).unwrap();
        let meta = {
            let mut pieces = Vec::new();
            let mut h = Sha1::new();
            h.update(&data);
            pieces.extend_from_slice(&h.finalize());
            use crate::bencode::{encode, BValue};
            let mut info = BTreeMap::new();
            info.insert(b"length".to_vec(), BValue::Int(data.len() as i64));
            info.insert(b"name".to_vec(), BValue::Bytes(b"g.bin".to_vec()));
            info.insert(b"piece length".to_vec(), BValue::Int(piece_len as i64));
            info.insert(b"pieces".to_vec(), BValue::Bytes(pieces));
            let mut root = BTreeMap::new();
            root.insert(
                b"announce".to_vec(),
                BValue::Bytes(b"udp://127.0.0.1:1/announce".to_vec()),
            );
            root.insert(b"info".to_vec(), BValue::Dict(info));
            TorrentMeta::parse(&encode(&BValue::Dict(root))).unwrap()
        };
        let spec = crate::engine::BtSpec {
            id: 99,
            source: "/tmp/g.torrent".into(),
            meta,
            save_dir: save_dir.clone(),
            name: "g.bin".into(),
            files,
            trackers: vec![],
            concurrency: 4,
            proxy_endpoint: None,
            seeding: false,
            recheck_all: false,
            trusted_done: Vec::new(),
            upload_paused: false,
            max_download_speed: 0,
            max_upload_speed: 0,
            tunables: Default::default(),
            sequential: false,
        };
        let pmap = PieceMap::new(&spec.files, spec.meta.piece_length);
        let mut done: HashSet<u32> = HashSet::new();
        done.insert(0);
        let mut downloaded = data.len() as u64;
        let mut partial: PartialPieces = HashMap::new();

        let mut st = new_conn_stat("10.0.0.9:999".into());
        st.am_choking = false;
        let (tx_a, mut rx_a) = mpsc::channel(8);
        st.peer_out = tx_a;
        let mut conns = HashMap::from([(1usize, st)]);
        let mut handles: HashMap<usize, tokio::fs::File> = HashMap::new();
        let fh = tokio::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(format!("{save_dir}/g.bin"))
            .await
            .unwrap();
        handles.insert(0, fh);
        use tokio::io::AsyncSeekExt;
        let cursor_before = handles
            .get_mut(&0)
            .unwrap()
            .stream_position()
            .await
            .unwrap();

        handle_peer_msg(
            1,
            peer::PeerMsg::Request {
                index: 0,
                begin: 0,
                length: 4096,
            },
            &mut conns,
            &pmap,
            &spec,
            &BtTunables::default(),
            Arc::new(tokio::sync::Semaphore::new(8)),
            &test_ul(),
            &test_ul(),
            &mut done,
            &mut downloaded,
            &mut handles,
            &mut partial,
            &mut PieceOrderCache::new(),
            false,
            &mut None,
        )
        .await;
        let drained = tokio::time::timeout(std::time::Duration::from_millis(2000), rx_a.recv())
            .await
            .expect("上传任务应完成");
        assert!(matches!(
            drained,
            Some(PeerOut::Send(peer::PeerMsg::Block { .. }))
        ));
        let cursor_after = handles
            .get_mut(&0)
            .unwrap()
            .stream_position()
            .await
            .unwrap();
        assert_eq!(
            cursor_before, cursor_after,
            "上传读盘不得挪动引擎句柄的共享偏移（须独立 open file description）"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    pub(crate) async fn request_silenced_while_upload_paused() {
        let piece_len = 16 * 1024;
        let data: Vec<u8> = (0..16_384usize).map(|i| (i % 211) as u8).collect();
        let dir = crate::testutil::uniq_tmp_dir("ezr-bteng-upause");
        let save_dir = dir.to_string_lossy().into_owned();
        let files = vec![BtFile {
            path: "g.bin".into(),
            size: data.len() as u64,
            selected: true,
        }];
        std::fs::write(format!("{save_dir}/g.bin"), &data).unwrap();
        let mut handles: HashMap<usize, tokio::fs::File> = HashMap::new();
        let fh = tokio::fs::OpenOptions::new()
            .read(true)
            .open(format!("{save_dir}/g.bin"))
            .await
            .unwrap();
        handles.insert(0, fh);
        let meta = make_meta(&data, piece_len, "udp://127.0.0.1:1/announce");
        let spec = crate::engine::BtSpec {
            id: 98,
            source: "/tmp/g.torrent".into(),
            meta,
            save_dir: save_dir.clone(),
            name: "g.bin".into(),
            files,
            trackers: vec![],
            concurrency: 4,
            proxy_endpoint: None,
            seeding: false,
            recheck_all: false,
            trusted_done: Vec::new(),
            upload_paused: false,
            max_download_speed: 0,
            max_upload_speed: 0,
            tunables: Default::default(),
            sequential: false,
        };
        let pmap = PieceMap::new(&spec.files, spec.meta.piece_length);
        let mut done: HashSet<u32> = HashSet::new();
        done.insert(0);
        let mut downloaded = data.len() as u64;
        let mut partial: PartialPieces = HashMap::new();

        let mut unchoked = new_conn_stat("10.0.0.9:999".into());
        unchoked.am_choking = false;
        let (tx_a, mut rx_a) = mpsc::channel(8);
        unchoked.peer_out = tx_a;
        let mut conns = HashMap::from([(1usize, unchoked)]);
        handle_peer_msg(
            1,
            peer::PeerMsg::Request {
                index: 0,
                begin: 0,
                length: 4096,
            },
            &mut conns,
            &pmap,
            &spec,
            &BtTunables::default(),
            Arc::new(tokio::sync::Semaphore::new(8)),
            &test_ul(),
            &test_ul(),
            &mut done,
            &mut downloaded,
            &mut handles,
            &mut partial,
            &mut PieceOrderCache::new(),
            true,
            &mut None,
        )
        .await;
        tokio::time::sleep(Duration::from_millis(300)).await;
        assert!(
            rx_a.try_recv().is_err(),
            "做种回退下载态零上传（D73②）：request 不被服务、cum_up 不增长"
        );
        assert_eq!(conns.get(&1).unwrap().cum_up, 0, "上传累计必须为零");
        handle_peer_msg(
            1,
            peer::PeerMsg::Request {
                index: 0,
                begin: 0,
                length: 4096,
            },
            &mut conns,
            &pmap,
            &spec,
            &BtTunables::default(),
            Arc::new(tokio::sync::Semaphore::new(8)),
            &test_ul(),
            &test_ul(),
            &mut done,
            &mut downloaded,
            &mut handles,
            &mut partial,
            &mut PieceOrderCache::new(),
            false,
            &mut None,
        )
        .await;
        let served =
            tokio::time::timeout(std::time::Duration::from_millis(2000), rx_a.recv()).await;
        assert!(
            matches!(served, Ok(Some(PeerOut::Send(peer::PeerMsg::Block { .. })))),
            "解除暂停后同一 request 被服务（D58 互惠面不受影响）"
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn gap112_peerwire_assemble_contiguous_boundary_table() {
        let mut e0 = BTreeMap::new();
        e0.insert(0u32, vec![1u8, 2, 3]);
        assert_eq!(assemble_contiguous(&e0, 3), Some(vec![1, 2, 3]));
        let mut e1 = BTreeMap::new();
        e1.insert(0u32, vec![1u8, 2]);
        e1.insert(2u32, vec![3u8]);
        assert_eq!(assemble_contiguous(&e1, 3), Some(vec![1, 2, 3]));
        let mut e2 = BTreeMap::new();
        e2.insert(0u32, vec![1u8, 2]);
        e2.insert(3u32, vec![3u8]);
        assert_eq!(assemble_contiguous(&e2, 4), None);
        let mut e3 = BTreeMap::new();
        e3.insert(0u32, vec![1u8, 2, 3, 4]);
        assert_eq!(assemble_contiguous(&e3, 3), None);
        let mut e4 = BTreeMap::new();
        e4.insert(0u32, vec![1u8]);
        e4.insert(1u32, vec![2u8]);
        assert_eq!(assemble_contiguous(&e4, 2), Some(vec![1, 2]));
        let mut e5 = BTreeMap::new();
        e5.insert(0u32, vec![1u8]);
        assert_eq!(assemble_contiguous(&e5, 2), None);
        let empty: BTreeMap<u32, Vec<u8>> = BTreeMap::new();
        assert_eq!(assemble_contiguous(&empty, 0), Some(Vec::new()));
        assert_eq!(assemble_contiguous(&empty, 2), None);
    }

    #[test]
    fn gap112_peerwire_count_invalid_request_threshold_boundary() {
        let mut st = new_conn_stat("10.0.0.1:1".into());
        assert_eq!(count_invalid_request(&mut st), None);
        assert_eq!(count_invalid_request(&mut st), None);
        assert_eq!(count_invalid_request(&mut st), Some(BanKind::Protocol));
        assert_eq!(count_invalid_request(&mut st), Some(BanKind::Protocol));
        let mut st2 = new_conn_stat("10.0.0.2:1".into());
        st2.invalid_requests = u32::MAX;
        assert_eq!(count_invalid_request(&mut st2), Some(BanKind::Protocol));
    }

    #[tokio::test]
    async fn gap112_peerwire_send_pushes_message_to_peer_out() {
        let (tx, mut rx) = mpsc::channel(4);
        let mut st = new_conn_stat("10.0.0.1:1".into());
        st.peer_out = tx;
        send(1, &mut st, peer::PeerMsg::KeepAlive).await;
        let got = tokio::time::timeout(Duration::from_secs(2), rx.recv())
            .await
            .expect("send 未送达 peer_out");
        assert!(
            matches!(got, Some(PeerOut::Send(peer::PeerMsg::KeepAlive))),
            "send 应把消息推送入 peer_out"
        );
    }

    #[tokio::test]
    async fn gap112_peerwire_handle_peer_msg_have_arm_updates_state_and_interest() {
        let meta = gap_meta(&[0u8; 64], 64);
        let files = vec![BtFile {
            path: "gap112.bin".into(),
            size: 64,
            selected: true,
        }];
        let pmap = PieceMap::new(&files, 64);
        let spec = gap_spec(meta, files, "/tmp/gap112-have");
        let tun = BtTunables::default();
        let (tx, mut rx) = mpsc::channel(8);
        let mut st = new_conn_stat("10.0.0.1:1".into());
        st.peer_out = tx;
        st.peer_choking = false;
        let mut conns: HashMap<usize, ConnStat> = HashMap::new();
        conns.insert(3, st);
        let mut done: HashSet<u32> = HashSet::new();
        let mut partial: PartialPieces = HashMap::new();
        let mut order = PieceOrderCache::new();
        let permits = Arc::new(tokio::sync::Semaphore::new(1));
        let ul = gap_ul();
        let verdict = handle_peer_msg(
            3,
            peer::PeerMsg::Have(0),
            &mut conns,
            &pmap,
            &spec,
            &tun,
            permits,
            &ul,
            &ul,
            &mut done,
            &mut 0u64,
            &mut HashMap::new(),
            &mut partial,
            &mut order,
            false,
            &mut None,
        )
        .await
        .ban;
        assert_eq!(verdict, None);
        assert!(conns[&3].has.contains(&0), "Have 后 has 登记 piece 0");
        let got = tokio::time::timeout(Duration::from_secs(2), rx.recv())
            .await
            .ok()
            .flatten();
        assert!(
            matches!(got, Some(PeerOut::Send(peer::PeerMsg::Interested))),
            "未持有且未完成 → 发送 Interested"
        );
        assert!(
            !conns[&3].inflight.is_empty(),
            "未 choke 的 Have 臂补发请求"
        );
    }

    #[tokio::test]
    async fn allowed_fast_while_choked_triggers_masked_request_issue() {
        let meta = gap_meta(&[0u8; 256], 64);
        let files = vec![BtFile {
            path: "gap112af.bin".into(),
            size: 256,
            selected: true,
        }];
        let pmap = PieceMap::new(&files, 64);
        let spec = gap_spec(meta, files, "/tmp/gap112-allowedfast");
        let tun = BtTunables::default();
        let (tx, mut rx) = mpsc::channel(8);
        let mut st = new_conn_stat("10.0.0.1:2".into());
        st.peer_out = tx;
        st.fast = true;
        st.has.insert(0);
        let mut conns: HashMap<usize, ConnStat> = HashMap::new();
        conns.insert(5, st);
        let mut done: HashSet<u32> = HashSet::new();
        let mut partial: PartialPieces = HashMap::new();
        let mut order = PieceOrderCache::new();
        order.peer_gained(0);
        let permits = Arc::new(tokio::sync::Semaphore::new(1));
        let ul = gap_ul();
        let verdict = handle_peer_msg(
            5,
            peer::PeerMsg::AllowedFast(0),
            &mut conns,
            &pmap,
            &spec,
            &tun,
            permits,
            &ul,
            &ul,
            &mut done,
            &mut 0u64,
            &mut HashMap::new(),
            &mut partial,
            &mut order,
            false,
            &mut None,
        )
        .await
        .ban;
        assert_eq!(verdict, None);
        assert!(conns[&5].allowed_fast.contains(&0), "Allowed Fast 入账");
        let mut saw_request = false;
        for _ in 0..8 {
            let got = tokio::time::timeout(Duration::from_millis(300), rx.recv())
                .await
                .ok()
                .flatten();
            match got {
                Some(PeerOut::Send(peer::PeerMsg::Request { index: 0, .. })) => {
                    saw_request = true;
                    break;
                }
                Some(_) => continue,
                None => break,
            }
        }
        assert!(
            saw_request,
            "被 choke 收 Allowed Fast（对端持有该 piece）→ 立即拣选请求（lt incoming_allowed_fast 锚）"
        );
    }

    #[tokio::test]
    async fn allowed_fast_before_have_all_issues_on_have_all() {
        let meta = gap_meta(&[0u8; 256], 64);
        let files = vec![BtFile {
            path: "gap112af2.bin".into(),
            size: 256,
            selected: true,
        }];
        let pmap = PieceMap::new(&files, 64);
        let spec = gap_spec(meta, files, "/tmp/gap112-af2");
        let tun = BtTunables::default();
        let (tx, mut rx) = mpsc::channel(8);
        let mut st = new_conn_stat("10.0.0.1:3".into());
        st.peer_out = tx;
        st.fast = true;
        let mut conns: HashMap<usize, ConnStat> = HashMap::new();
        conns.insert(6, st);
        let mut done: HashSet<u32> = HashSet::new();
        let mut partial: PartialPieces = HashMap::new();
        let mut order = PieceOrderCache::new();
        let permits = Arc::new(tokio::sync::Semaphore::new(1));
        let ul = gap_ul();
        let verdict = handle_peer_msg(
            6,
            peer::PeerMsg::AllowedFast(0),
            &mut conns,
            &pmap,
            &spec,
            &tun,
            permits.clone(),
            &ul,
            &ul,
            &mut done,
            &mut 0u64,
            &mut HashMap::new(),
            &mut partial,
            &mut order,
            false,
            &mut None,
        )
        .await
        .ban;
        assert_eq!(verdict, None);
        assert!(conns[&6].allowed_fast.contains(&0));
        for _ in 0..8 {
            let got = tokio::time::timeout(Duration::from_millis(200), rx.recv())
                .await
                .ok()
                .flatten();
            assert!(
                !matches!(got, Some(PeerOut::Send(peer::PeerMsg::Request { .. }))),
                "对端尚未宣告持有（bitfield/HAVE_ALL 未到）→ 不得发 request，实际 {got:?}"
            );
        }
        let verdict = handle_peer_msg(
            6,
            peer::PeerMsg::HaveAll,
            &mut conns,
            &pmap,
            &spec,
            &tun,
            permits,
            &ul,
            &ul,
            &mut done,
            &mut 0u64,
            &mut HashMap::new(),
            &mut partial,
            &mut order,
            false,
            &mut None,
        )
        .await
        .ban;
        assert_eq!(verdict, None);
        let mut saw_request = false;
        for _ in 0..8 {
            let got = tokio::time::timeout(Duration::from_millis(300), rx.recv())
                .await
                .ok()
                .flatten();
            match got {
                Some(PeerOut::Send(peer::PeerMsg::Request { index: 0, .. })) => {
                    saw_request = true;
                    break;
                }
                Some(_) => continue,
                None => break,
            }
        }
        assert!(
            saw_request,
            "HAVE_ALL 到达补齐持有面 → choke 期按 allowed fast 掩码拣选（lt on_have_all → peer_is_interesting 锚）"
        );
    }

    #[tokio::test]
    async fn gap112_peerwire_handle_peer_msg_interested_notinterested_choke_arms() {
        let meta = gap_meta(&[0u8; 64], 64);
        let files = vec![BtFile {
            path: "gap112.bin".into(),
            size: 64,
            selected: true,
        }];
        let pmap = PieceMap::new(&files, 64);
        let spec = gap_spec(meta, files, "/tmp/gap112-arms");
        let tun = BtTunables::default();
        let (tx, mut rx) = mpsc::channel(8);
        let mut st = new_conn_stat("10.0.0.1:1".into());
        st.peer_out = tx;
        st.inflight.insert((0, 0), (16, std::time::Instant::now()));
        st.am_choking = false;
        st.peer_choking = false;
        let mut conns: HashMap<usize, ConnStat> = HashMap::new();
        conns.insert(4, st);
        let mut done: HashSet<u32> = HashSet::new();
        let mut partial: PartialPieces = HashMap::new();
        let mut order = PieceOrderCache::new();
        let permits = Arc::new(tokio::sync::Semaphore::new(1));
        let ul = gap_ul();
        let verdict = handle_peer_msg(
            4,
            peer::PeerMsg::Interested,
            &mut conns,
            &pmap,
            &spec,
            &tun,
            permits.clone(),
            &ul,
            &ul,
            &mut done,
            &mut 0u64,
            &mut HashMap::new(),
            &mut partial,
            &mut order,
            false,
            &mut None,
        )
        .await
        .ban;
        assert_eq!(verdict, None);
        assert!(conns[&4].peer_interested, "Interested 臂置位");
        let verdict = handle_peer_msg(
            4,
            peer::PeerMsg::Choke,
            &mut conns,
            &pmap,
            &spec,
            &tun,
            permits.clone(),
            &ul,
            &ul,
            &mut done,
            &mut 0u64,
            &mut HashMap::new(),
            &mut partial,
            &mut order,
            false,
            &mut None,
        )
        .await
        .ban;
        assert_eq!(verdict, None);
        assert!(conns[&4].peer_choking, "Choke 臂置位");
        assert!(conns[&4].inflight.is_empty(), "Choke 臂清空在途请求");
        let verdict = handle_peer_msg(
            4,
            peer::PeerMsg::NotInterested,
            &mut conns,
            &pmap,
            &spec,
            &tun,
            permits,
            &ul,
            &ul,
            &mut done,
            &mut 0u64,
            &mut HashMap::new(),
            &mut partial,
            &mut order,
            false,
            &mut None,
        )
        .await
        .ban;
        assert_eq!(verdict, None);
        assert!(!conns[&4].peer_interested, "NotInterested 臂复位");
        assert!(
            conns[&4].am_choking,
            "NotInterested 且未 choke → 主动 choke"
        );
        let got = tokio::time::timeout(Duration::from_secs(2), rx.recv())
            .await
            .expect("Choke 回发未达");
        assert!(
            matches!(got, Some(PeerOut::Send(peer::PeerMsg::Choke))),
            "NotInterested 未 choke → 主动 choke 回发"
        );
    }

    #[tokio::test]
    async fn choke_receive_forgets_inflight_without_transmitting_rejects() {
        let meta = gap_meta(&[0u8; 64], 64);
        let files = vec![BtFile {
            path: "gap112.bin".into(),
            size: 64,
            selected: true,
        }];
        let pmap = PieceMap::new(&files, 64);
        let spec = gap_spec(meta, files, "/tmp/gap112-chokerecv");
        let tun = BtTunables::default();
        let (tx, mut rx) = mpsc::channel(8);
        let mut st = new_conn_stat("10.0.0.1:1".into());
        st.peer_out = tx;
        st.fast = true;
        st.inflight.insert((0, 0), (16, std::time::Instant::now()));
        st.inflight
            .insert((1, 16384), (16, std::time::Instant::now()));
        let mut conns: HashMap<usize, ConnStat> = HashMap::new();
        conns.insert(4, st);
        let mut done: HashSet<u32> = HashSet::new();
        let mut partial: PartialPieces = HashMap::new();
        let mut order = PieceOrderCache::new();
        let permits = Arc::new(tokio::sync::Semaphore::new(1));
        let ul = gap_ul();
        let verdict = handle_peer_msg(
            4,
            peer::PeerMsg::Choke,
            &mut conns,
            &pmap,
            &spec,
            &tun,
            permits,
            &ul,
            &ul,
            &mut done,
            &mut 0u64,
            &mut HashMap::new(),
            &mut partial,
            &mut order,
            false,
            &mut None,
        )
        .await
        .ban;
        assert_eq!(verdict, None);
        assert!(conns[&4].peer_choking);
        assert!(
            conns[&4].inflight.is_empty(),
            "被 choke：本地按隐式拒绝忘却在途"
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
        let mut outbound = Vec::new();
        while let Ok(m) = rx.try_recv() {
            outbound.push(m);
        }
        assert!(
            !outbound
                .iter()
                .any(|m| matches!(m, PeerOut::Send(peer::PeerMsg::RejectRequest { .. }))),
            "BEP-6/lt 语义：被 choke 一侧不得外发 reject_request（bt_peer_connection on_choke 同源）"
        );
    }

    #[tokio::test]
    async fn choked_fast_peer_requests_get_reject_not_silence() {
        let data: Vec<u8> = (0..40000u32).map(|i| (i % 251) as u8).collect();
        let meta = gap_meta(&data, 16384);
        let dir = crate::testutil::uniq_tmp_dir("ezr-gap112-chokereject");
        std::fs::write(dir.join("gap112.bin"), &data).unwrap();
        let files = vec![BtFile {
            path: "gap112.bin".into(),
            size: 40000,
            selected: true,
        }];
        let pmap = PieceMap::new(&files, 16384);
        let save_dir = dir.to_string_lossy().into_owned();
        let spec = gap_spec(meta, files, &save_dir);
        let tun = BtTunables::default();
        let (tx, mut rx) = mpsc::channel(8);
        let mut st = new_conn_stat("10.0.0.1:1".into());
        st.peer_out = tx;
        st.fast = true;
        st.allowed_fast.insert(1);
        let mut conns: HashMap<usize, ConnStat> = HashMap::new();
        conns.insert(4, st);
        let mut done: HashSet<u32> = HashSet::new();
        done.insert(0);
        let mut partial: PartialPieces = HashMap::new();
        let mut order = PieceOrderCache::new();
        let permits = Arc::new(tokio::sync::Semaphore::new(1));
        let ul = gap_ul();
        let req = |index: u32, begin: u32, length: u32| peer::PeerMsg::Request {
            index,
            begin,
            length,
        };
        macro_rules! run_req {
            ($conns:expr, $partial:expr, $index:expr, $begin:expr, $len:expr) => {
                handle_peer_msg(
                    4,
                    req($index, $begin, $len),
                    $conns,
                    &pmap,
                    &spec,
                    &tun,
                    permits.clone(),
                    &ul,
                    &ul,
                    &mut done,
                    &mut 0u64,
                    &mut HashMap::new(),
                    $partial,
                    &mut order,
                    false,
                    &mut None,
                )
                .await
                .ban
            };
        }

        let verdict = run_req!(&mut conns, &mut partial, 1, 0, 0);
        assert_eq!(verdict, None);
        let got = tokio::time::timeout(Duration::from_secs(2), rx.recv())
            .await
            .expect(
                "被 choke + allowed fast piece + 非法长度 → reject（allowed 例外成立、不服务）",
            );
        assert!(
            matches!(
                got,
                Some(PeerOut::Send(peer::PeerMsg::RejectRequest { index: 1, .. }))
            ),
            "allowed fast 非法长度回 reject：{got:?}"
        );

        let verdict = run_req!(&mut conns, &mut partial, 0, 0, 16384);
        assert_eq!(verdict, None);
        let got = tokio::time::timeout(Duration::from_secs(2), rx.recv())
            .await
            .expect("被 choke + 持有 piece 合法 request → reject（choker 逐 reject 义务面）");
        assert!(
            matches!(
                got,
                Some(PeerOut::Send(peer::PeerMsg::RejectRequest { index: 0, .. }))
            ),
            "choked 持有 piece 回 reject：{got:?}"
        );

        let verdict = run_req!(&mut conns, &mut partial, 2, 0, 16384);
        assert_eq!(verdict, None);
        let got = tokio::time::timeout(Duration::from_secs(2), rx.recv())
            .await
            .expect("被 choke + 未持有 piece 合法 request → reject（D173 收口：request 必应答）");
        assert!(
            matches!(
                got,
                Some(PeerOut::Send(peer::PeerMsg::RejectRequest { index: 2, .. }))
            ),
            "choked 未持有 piece 回 reject：{got:?}"
        );

        let verdict = run_req!(&mut conns, &mut partial, 2, 0, 0);
        assert_eq!(verdict, None);
        let got = tokio::time::timeout(Duration::from_secs(2), rx.recv())
            .await
            .expect("被 choke + 非法长度（非 allowed fast）→ reject（D173 收口）");
        assert!(
            matches!(
                got,
                Some(PeerOut::Send(peer::PeerMsg::RejectRequest { index: 2, .. }))
            ),
            "choked 非法长度回 reject：{got:?}"
        );

        assert_eq!(conns[&4].cum_up, 0, "全程零服务（reject 面不产生上传计账）");
        assert_eq!(
            conns[&4].invalid_requests, 0,
            "reject 不计违规（非 ban 面）"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    async fn choker_serves_declared_allowed_fast_while_choked() {
        let data: Vec<u8> = (0..65536u32).map(|i| (i % 251) as u8).collect();
        let meta = gap_meta(&data, 16384);
        let dir = crate::testutil::uniq_tmp_dir("ezr-gap112-chokedeclared");
        std::fs::write(dir.join("gap112.bin"), &data).unwrap();
        let files = vec![BtFile {
            path: "gap112.bin".into(),
            size: 65536,
            selected: true,
        }];
        let pmap = PieceMap::new(&files, 16384);
        let save_dir = dir.to_string_lossy().into_owned();
        let spec = gap_spec(meta, files, &save_dir);
        let tun = BtTunables::default();
        let (tx, mut rx) = mpsc::channel(8);
        let mut st = new_conn_stat("10.0.0.1:1".into());
        st.peer_out = tx;
        st.fast = true;
        st.allowed_fast.insert(3);
        st.declared_fast.insert(0);
        st.declared_fast.insert(1);
        let mut conns: HashMap<usize, ConnStat> = HashMap::new();
        conns.insert(4, st);
        let mut done: HashSet<u32> = HashSet::new();
        done.insert(0);
        done.insert(3);
        let mut partial: PartialPieces = HashMap::new();
        let mut order = PieceOrderCache::new();
        let permits = Arc::new(tokio::sync::Semaphore::new(1));
        let ul = gap_ul();
        let req = |index: u32, begin: u32, length: u32| peer::PeerMsg::Request {
            index,
            begin,
            length,
        };
        macro_rules! run_req {
            ($conns:expr, $partial:expr, $index:expr, $begin:expr, $len:expr) => {
                handle_peer_msg(
                    4,
                    req($index, $begin, $len),
                    $conns,
                    &pmap,
                    &spec,
                    &tun,
                    permits.clone(),
                    &ul,
                    &ul,
                    &mut done,
                    &mut 0u64,
                    &mut HashMap::new(),
                    $partial,
                    &mut order,
                    false,
                    &mut None,
                )
                .await
                .ban
            };
        }

        let verdict = run_req!(&mut conns, &mut partial, 0, 0, 16384);
        assert_eq!(verdict, None);
        let got = tokio::time::timeout(Duration::from_secs(2), rx.recv())
            .await
            .expect("被 choke + 本端已声明 allowed fast + 持有 + 合法长度 → 照常服务（BEP-6 even-if-choked 义务在声明方）");
        assert!(
            matches!(
                got,
                Some(PeerOut::Send(peer::PeerMsg::Block { index: 0, .. }))
            ),
            "声明集内持有 piece 应照常服务 Block：{got:?}"
        );
        assert_eq!(
            conns[&4].cum_up, 16384,
            "服务面产生上传计账（choke 态 allowed fast 例外）"
        );

        let verdict = run_req!(&mut conns, &mut partial, 3, 0, 16384);
        assert_eq!(verdict, None);
        let got = tokio::time::timeout(Duration::from_secs(2), rx.recv())
            .await
            .expect("被 choke + 仅对端声明的 allowed fast（非本端声明）→ reject（方向锚：义务在声明方）");
        assert!(
            matches!(
                got,
                Some(PeerOut::Send(peer::PeerMsg::RejectRequest { index: 3, .. }))
            ),
            "非本端声明 piece 应 reject：{got:?}"
        );
        assert_eq!(conns[&4].cum_up, 16384, "reject 面零上传计账");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    async fn not_interested_choke_keeps_own_inflight_and_sends_choke_only() {
        let meta = gap_meta(&[0u8; 64], 64);
        let files = vec![BtFile {
            path: "gap112.bin".into(),
            size: 64,
            selected: true,
        }];
        let pmap = PieceMap::new(&files, 64);
        let spec = gap_spec(meta, files, "/tmp/gap112-nichoke");
        let tun = BtTunables::default();
        let (tx, mut rx) = mpsc::channel(8);
        let mut st = new_conn_stat("10.0.0.1:1".into());
        st.peer_out = tx;
        st.fast = true;
        st.am_choking = false;
        st.inflight.insert((0, 0), (16, std::time::Instant::now()));
        let mut conns: HashMap<usize, ConnStat> = HashMap::new();
        conns.insert(4, st);
        let mut done: HashSet<u32> = HashSet::new();
        let mut partial: PartialPieces = HashMap::new();
        let mut order = PieceOrderCache::new();
        let permits = Arc::new(tokio::sync::Semaphore::new(1));
        let ul = gap_ul();
        let verdict = handle_peer_msg(
            4,
            peer::PeerMsg::NotInterested,
            &mut conns,
            &pmap,
            &spec,
            &tun,
            permits,
            &ul,
            &ul,
            &mut done,
            &mut 0u64,
            &mut HashMap::new(),
            &mut partial,
            &mut order,
            false,
            &mut None,
        )
        .await
        .ban;
        assert_eq!(verdict, None);
        assert!(conns[&4].am_choking, "NotInterested → 主动 choke");
        assert!(
            conns[&4].inflight.contains_key(&(0, 0)),
            "choke 对端不影响本端下载在途请求（迟到的块照常入账）"
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
        let mut outbound = Vec::new();
        while let Ok(m) = rx.try_recv() {
            outbound.push(m);
        }
        assert_eq!(
            outbound.len(),
            1,
            "NotInterested 臂仅外发 Choke 一帧：{outbound:?}"
        );
        assert!(
            matches!(outbound.first(), Some(PeerOut::Send(peer::PeerMsg::Choke))),
            "外发应为 Choke：{outbound:?}"
        );
    }

    #[tokio::test]
    async fn gap112_peerwire_handle_peer_msg_bitfield_arm_exact_indices_and_coverage() {
        let meta = gap_meta(&[0u8; 128], 64);
        let files = vec![BtFile {
            path: "gap112.bin".into(),
            size: 128,
            selected: true,
        }];
        let pmap = PieceMap::new(&files, 64);
        let spec = gap_spec(meta, files, "/tmp/gap112-bf");
        let tun = BtTunables::default();
        let (tx, mut rx) = mpsc::channel(8);
        let mut st = new_conn_stat("10.0.0.1:1".into());
        st.peer_out = tx;
        st.peer_choking = false;
        let mut conns: HashMap<usize, ConnStat> = HashMap::new();
        conns.insert(5, st);
        let mut done: HashSet<u32> = HashSet::new();
        let mut partial: PartialPieces = HashMap::new();
        let mut order = PieceOrderCache::new();
        let permits = Arc::new(tokio::sync::Semaphore::new(1));
        let ul = gap_ul();
        let bits: Vec<u8> = vec![0b1010_0000, 0b0100_0000];
        let verdict = handle_peer_msg(
            5,
            peer::PeerMsg::Bitfield(bits),
            &mut conns,
            &pmap,
            &spec,
            &tun,
            permits.clone(),
            &ul,
            &ul,
            &mut done,
            &mut 0u64,
            &mut HashMap::new(),
            &mut partial,
            &mut order,
            false,
            &mut None,
        )
        .await
        .ban;
        assert_eq!(verdict, None);
        assert!(conns[&5].has.contains(&0), "字节 0 位 0 → piece 0");
        assert!(conns[&5].has.contains(&2), "字节 0 位 2 → piece 2");
        assert!(
            conns[&5].has.contains(&9),
            "字节 1 位 1 → piece 9（索引算术）"
        );
        assert_eq!(conns[&5].has.len(), 3, "零位不得误报 piece");
        assert_eq!(order.avail.get(&0), Some(&1));
        assert!(
            !order.avail.contains_key(&2) && !order.avail.contains_key(&9),
            "未覆盖 piece 不进选片缓存"
        );
        let got = tokio::time::timeout(Duration::from_secs(2), rx.recv())
            .await
            .ok()
            .flatten();
        assert!(
            matches!(got, Some(PeerOut::Send(peer::PeerMsg::Interested))),
            "bitfield 有可下内容 → Interested"
        );
    }

    #[tokio::test]
    async fn gap112_peerwire_handle_peer_msg_bitfield_want_excludes_done_and_uncovered() {
        let meta = gap_meta(&[0u8; 128], 64);
        let files = vec![BtFile {
            path: "gap112.bin".into(),
            size: 128,
            selected: true,
        }];
        let pmap = PieceMap::new(&files, 64);
        let spec = gap_spec(meta, files, "/tmp/gap112-bf2");
        let tun = BtTunables::default();
        let (tx, mut rx) = mpsc::channel(8);
        let mut st = new_conn_stat("10.0.0.1:1".into());
        st.peer_out = tx;
        st.has.insert(0);
        let mut conns: HashMap<usize, ConnStat> = HashMap::new();
        conns.insert(6, st);
        let mut done: HashSet<u32> = HashSet::new();
        done.insert(0);
        let mut partial: PartialPieces = HashMap::new();
        let mut order = PieceOrderCache::new();
        let permits = Arc::new(tokio::sync::Semaphore::new(1));
        let ul = gap_ul();
        let verdict = handle_peer_msg(
            6,
            peer::PeerMsg::Bitfield(vec![0b0000_0000, 0b0100_0000]),
            &mut conns,
            &pmap,
            &spec,
            &tun,
            permits,
            &ul,
            &ul,
            &mut done,
            &mut 0u64,
            &mut HashMap::new(),
            &mut partial,
            &mut order,
            false,
            &mut None,
        )
        .await
        .ban;
        assert_eq!(verdict, None);
        assert!(conns[&6].has.contains(&9), "piece 9 已登记");
        let got = tokio::time::timeout(Duration::from_millis(600), rx.recv()).await;
        assert!(
            got.is_err(),
            "唯一覆盖 piece 已完成且其余未覆盖 → 不得发 Interested"
        );
    }

    #[tokio::test]
    async fn gap112_peerwire_handle_peer_msg_have_uncovered_piece_no_gain_no_interest() {
        let meta = gap_meta(&[0u8; 64], 64);
        let files = vec![BtFile {
            path: "gap112.bin".into(),
            size: 64,
            selected: true,
        }];
        let pmap = PieceMap::new(&files, 64);
        let spec = gap_spec(meta, files, "/tmp/gap112-have2");
        let tun = BtTunables::default();
        let (tx, mut rx) = mpsc::channel(8);
        let mut st = new_conn_stat("10.0.0.1:1".into());
        st.peer_out = tx;
        st.peer_choking = false;
        let mut conns: HashMap<usize, ConnStat> = HashMap::new();
        conns.insert(11, st);
        let mut done: HashSet<u32> = HashSet::new();
        let mut partial: PartialPieces = HashMap::new();
        let mut order = PieceOrderCache::new();
        let permits = Arc::new(tokio::sync::Semaphore::new(1));
        let ul = gap_ul();
        let verdict = handle_peer_msg(
            11,
            peer::PeerMsg::Have(9),
            &mut conns,
            &pmap,
            &spec,
            &tun,
            permits.clone(),
            &ul,
            &ul,
            &mut done,
            &mut 0u64,
            &mut HashMap::new(),
            &mut partial,
            &mut order,
            false,
            &mut None,
        )
        .await
        .ban;
        assert_eq!(verdict, None);
        assert!(
            conns[&11].has.contains(&9),
            "Have 登记 has 集合（无论覆盖）"
        );
        assert!(order.avail.is_empty(), "未覆盖 piece 不得进选片缓存");
        let got = tokio::time::timeout(Duration::from_millis(600), rx.recv()).await;
        assert!(got.is_err(), "未覆盖 piece 不触发 Interested");
        done.insert(0);
        let verdict = handle_peer_msg(
            11,
            peer::PeerMsg::Have(0),
            &mut conns,
            &pmap,
            &spec,
            &tun,
            permits,
            &ul,
            &ul,
            &mut done,
            &mut 0u64,
            &mut HashMap::new(),
            &mut partial,
            &mut order,
            false,
            &mut None,
        )
        .await
        .ban;
        assert_eq!(verdict, None);
        let got = tokio::time::timeout(Duration::from_millis(600), rx.recv()).await;
        assert!(got.is_err(), "已完成 piece 不触发 Interested");
    }

    #[tokio::test]
    async fn gap112_peerwire_handle_peer_msg_request_serve_table_and_accounting() {
        let data: Vec<u8> = (0..25600u32).map(|i| (i % 251) as u8).collect();
        let meta = gap_meta(&data, 32768);
        let dir = crate::testutil::uniq_tmp_dir("ezr-gap112-req");
        std::fs::write(dir.join("gap112.bin"), &data).unwrap();
        let files = vec![BtFile {
            path: "gap112.bin".into(),
            size: 25600,
            selected: true,
        }];
        let pmap = PieceMap::new(&files, 32768);
        let save_dir = dir.to_string_lossy().into_owned();
        let spec = gap_spec(meta, files, &save_dir);
        let tun = BtTunables::default();
        let (tx, mut rx) = mpsc::channel(8);
        let mut st = new_conn_stat("10.0.0.1:1".into());
        st.peer_out = tx;
        st.am_choking = false;
        st.peer_choking = false;
        let mut conns: HashMap<usize, ConnStat> = HashMap::new();
        conns.insert(7, st);
        let mut done: HashSet<u32> = HashSet::new();
        done.insert(0);
        let mut partial: PartialPieces = HashMap::new();
        let mut order = PieceOrderCache::new();
        let permits = Arc::new(tokio::sync::Semaphore::new(1));
        let ul = gap_ul();

        let req = |index: u32, begin: u32, length: u32| peer::PeerMsg::Request {
            index,
            begin,
            length,
        };
        let serve = handle_peer_msg(
            7,
            req(0, 0, UPLOAD_BLOCK as u32),
            &mut conns,
            &pmap,
            &spec,
            &tun,
            permits.clone(),
            &ul,
            &ul,
            &mut done,
            &mut 0u64,
            &mut HashMap::new(),
            &mut partial,
            &mut order,
            false,
            &mut None,
        )
        .await
        .ban;
        assert_eq!(serve, None);
        let got = tokio::time::timeout(Duration::from_secs(2), rx.recv())
            .await
            .expect("合法 request 未回 Block");
        let ok = matches!(
            got,
            Some(PeerOut::Send(peer::PeerMsg::Block { data, .. })) if data.len() == 16 * 1024
        );
        assert!(ok, "合法 request 回等长 Block");
        assert_eq!(conns[&7].cum_up, 16384, "上传计账累计");

        conns.get_mut(&7).unwrap().am_choking = true;
        let _ = handle_peer_msg(
            7,
            req(0, 0, UPLOAD_BLOCK as u32),
            &mut conns,
            &pmap,
            &spec,
            &tun,
            permits.clone(),
            &ul,
            &ul,
            &mut done,
            &mut 0u64,
            &mut HashMap::new(),
            &mut partial,
            &mut order,
            false,
            &mut None,
        )
        .await
        .ban;
        let quiet = tokio::time::timeout(Duration::from_millis(500), rx.recv()).await;
        assert!(quiet.is_err(), "choke 下不得服务 request");
        assert_eq!(conns[&7].invalid_requests, 0, "choke 静默不计违规");
        let _ = handle_peer_msg(
            7,
            req(0, 0, 0),
            &mut conns,
            &pmap,
            &spec,
            &tun,
            permits.clone(),
            &ul,
            &ul,
            &mut done,
            &mut 0u64,
            &mut HashMap::new(),
            &mut partial,
            &mut order,
            false,
            &mut None,
        )
        .await
        .ban;
        assert_eq!(
            conns[&7].invalid_requests, 0,
            "choke 态下非法 request 也不计违规（allowed 短路）"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    async fn gap112_peerwire_handle_peer_msg_request_rejects_paused_invalid_and_missing_have() {
        let data: Vec<u8> = (0..25600u32).map(|i| (i % 251) as u8).collect();
        let meta = gap_meta(&data, 32768);
        let dir = crate::testutil::uniq_tmp_dir("ezr-gap112-req2");
        std::fs::write(dir.join("gap112.bin"), &data).unwrap();
        let files = vec![BtFile {
            path: "gap112.bin".into(),
            size: 25600,
            selected: true,
        }];
        let pmap = PieceMap::new(&files, 32768);
        let save_dir = dir.to_string_lossy().into_owned();
        let spec = gap_spec(meta, files, &save_dir);
        let tun = BtTunables::default();
        let (tx, mut rx) = mpsc::channel(8);
        let mut st = new_conn_stat("10.0.0.1:1".into());
        st.peer_out = tx;
        st.am_choking = false;
        st.peer_choking = false;
        let mut conns: HashMap<usize, ConnStat> = HashMap::new();
        conns.insert(8, st);
        let mut done: HashSet<u32> = HashSet::new();
        done.insert(0);
        let mut partial: PartialPieces = HashMap::new();
        let mut order = PieceOrderCache::new();
        let permits = Arc::new(tokio::sync::Semaphore::new(1));
        let ul = gap_ul();
        let ub2 = (UPLOAD_BLOCK * 2) as u32;

        let verdict = handle_peer_msg(
            8,
            peer::PeerMsg::Request {
                index: 0,
                begin: 0,
                length: 0,
            },
            &mut conns,
            &pmap,
            &spec,
            &tun,
            permits.clone(),
            &ul,
            &ul,
            &mut done,
            &mut 0u64,
            &mut HashMap::new(),
            &mut partial,
            &mut order,
            false,
            &mut None,
        )
        .await
        .ban;
        assert_eq!(verdict, None);
        assert_eq!(conns[&8].invalid_requests, 1, "零长度 request 计违规");

        let verdict = handle_peer_msg(
            8,
            peer::PeerMsg::Request {
                index: 0,
                begin: 0,
                length: ub2 + 1,
            },
            &mut conns,
            &pmap,
            &spec,
            &tun,
            permits.clone(),
            &ul,
            &ul,
            &mut done,
            &mut 0u64,
            &mut HashMap::new(),
            &mut partial,
            &mut order,
            false,
            &mut None,
        )
        .await
        .ban;
        assert_eq!(verdict, None);
        assert_eq!(conns[&8].invalid_requests, 2, "超上限 request 计违规");

        let verdict = handle_peer_msg(
            8,
            peer::PeerMsg::Request {
                index: 0,
                begin: 0,
                length: 20000,
            },
            &mut conns,
            &pmap,
            &spec,
            &tun,
            permits.clone(),
            &ul,
            &ul,
            &mut done,
            &mut 0u64,
            &mut HashMap::new(),
            &mut partial,
            &mut order,
            false,
            &mut None,
        )
        .await
        .ban;
        assert_eq!(verdict, None);
        let got = tokio::time::timeout(Duration::from_secs(2), rx.recv())
            .await
            .expect("区间内 20000 字节 request 应服务");
        assert!(
            matches!(got, Some(PeerOut::Send(peer::PeerMsg::Block { .. }))),
            "20000 ∈ (0, UB*2] → 服务"
        );

        let verdict = handle_peer_msg(
            8,
            peer::PeerMsg::Request {
                index: 1,
                begin: 0,
                length: 16384,
            },
            &mut conns,
            &pmap,
            &spec,
            &tun,
            permits.clone(),
            &ul,
            &ul,
            &mut done,
            &mut 0u64,
            &mut HashMap::new(),
            &mut partial,
            &mut order,
            false,
            &mut None,
        )
        .await
        .ban;
        assert_eq!(verdict, Some(BanKind::Protocol), "第三次违规达封禁阈值");
        assert_eq!(
            conns[&8].invalid_requests, 3,
            "未持有 piece 的 request 计违规"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    async fn gap112_peerwire_handle_peer_msg_ext_handshake_updates_client_display() {
        let meta = gap_meta(&[0u8; 64], 64);
        let files = vec![BtFile {
            path: "gap112.bin".into(),
            size: 64,
            selected: true,
        }];
        let pmap = PieceMap::new(&files, 64);
        let spec = gap_spec(meta, files, "/tmp/gap112-ext");
        let tun = BtTunables::default();
        let (tx, mut rx) = mpsc::channel(8);
        let mut st = new_conn_stat("10.0.0.1:1".into());
        st.peer_out = tx;
        let mut conns: HashMap<usize, ConnStat> = HashMap::new();
        conns.insert(9, st);
        let mut done: HashSet<u32> = HashSet::new();
        let mut partial: PartialPieces = HashMap::new();
        let mut order = PieceOrderCache::new();
        let permits = Arc::new(tokio::sync::Semaphore::new(1));
        let ul = gap_ul();
        let mut m = BTreeMap::new();
        m.insert(b"ut_metadata".to_vec(), BValue::Int(1));
        let mut dict = BTreeMap::new();
        dict.insert(b"m".to_vec(), BValue::Dict(m));
        dict.insert(b"v".to_vec(), BValue::Bytes(b"qBittorrent 5.0".to_vec()));
        let payload = encode(&BValue::Dict(dict));
        let verdict = handle_peer_msg(
            9,
            peer::PeerMsg::Extended { ext_id: 0, payload },
            &mut conns,
            &pmap,
            &spec,
            &tun,
            permits,
            &ul,
            &ul,
            &mut done,
            &mut 0u64,
            &mut HashMap::new(),
            &mut partial,
            &mut order,
            false,
            &mut None,
        )
        .await
        .ban;
        assert_eq!(verdict, None);
        assert!(
            !conns[&9].client.is_empty(),
            "ext handshake v 字段更新客户端显示"
        );
        assert!(
            conns[&9].client.contains("qBit"),
            "自报版本应保留客户端名，实际 {}",
            conns[&9].client
        );
        let _ = rx.try_recv();
    }

    #[tokio::test]
    async fn gap112_peerwire_handle_peer_msg_ut_metadata_slice_math() {
        let base_data: Vec<u8> = vec![0x5Au8; 2_600_000];
        let mut pieces_bytes = Vec::new();
        for chunk in base_data.chunks(1024) {
            let mut h = Sha1::new();
            h.update(chunk);
            pieces_bytes.extend_from_slice(&h.finalize());
        }
        let mut meta: Option<TorrentMeta> = None;
        for pad in 0..=16384u32 {
            let mut name = b"g".to_vec();
            name.extend(std::iter::repeat_n(b'x', pad as usize));
            let mut info = BTreeMap::new();
            info.insert(b"length".to_vec(), BValue::Int(base_data.len() as i64));
            info.insert(b"name".to_vec(), BValue::Bytes(name));
            info.insert(b"piece length".to_vec(), BValue::Int(1024));
            info.insert(b"pieces".to_vec(), BValue::Bytes(pieces_bytes.clone()));
            let mut root = BTreeMap::new();
            root.insert(
                b"announce".to_vec(),
                BValue::Bytes(b"http://127.0.0.1:1/announce".to_vec()),
            );
            root.insert(b"info".to_vec(), BValue::Dict(info));
            let m = TorrentMeta::parse(&encode(&BValue::Dict(root))).unwrap();
            if m.info_bytes.len().is_multiple_of(16 * 1024) {
                meta = Some(m);
                break;
            }
        }
        let meta = meta.expect("可构造整除 16KiB 的 info_bytes");
        let info_len = meta.info_bytes.len();
        assert!(info_len > 2 * 16 * 1024, "info_bytes 须跨两块以上");
        assert_eq!(info_len % (16 * 1024), 0, "边界块用例须整除 16KiB");
        let info_bytes = meta.info_bytes.clone();
        let files = vec![BtFile {
            path: "gap112.bin".into(),
            size: 64,
            selected: true,
        }];
        let pmap = PieceMap::new(&files, 64);
        let spec = gap_spec(meta, files, "/tmp/gap112-utm");
        let tun = BtTunables::default();
        let (tx, mut rx) = mpsc::channel(8);
        let mut st = new_conn_stat("10.0.0.1:1".into());
        st.ext_map.insert("ut_metadata".to_string(), 1u8);
        st.peer_out = tx;
        let mut conns: HashMap<usize, ConnStat> = HashMap::new();
        conns.insert(10, st);
        let mut done: HashSet<u32> = HashSet::new();
        let mut partial: PartialPieces = HashMap::new();
        let mut order = PieceOrderCache::new();
        let permits = Arc::new(tokio::sync::Semaphore::new(1));
        let ul = gap_ul();
        let req1 = peer::PeerMsg::Extended {
            ext_id: 1,
            payload: peer::encode_ut_metadata(&peer::UtMetadata::Request(1)),
        };
        let verdict = handle_peer_msg(
            10,
            req1,
            &mut conns,
            &pmap,
            &spec,
            &tun,
            permits.clone(),
            &ul,
            &ul,
            &mut done,
            &mut 0u64,
            &mut HashMap::new(),
            &mut partial,
            &mut order,
            false,
            &mut None,
        )
        .await
        .ban;
        assert_eq!(verdict, None);
        let got = tokio::time::timeout(Duration::from_secs(2), rx.recv())
            .await
            .expect("ut_metadata request 未回 Data");
        let payload = match got {
            Some(PeerOut::Send(peer::PeerMsg::Extended { ext_id: 1, payload })) => payload,
            Some(PeerOut::Send(_)) => panic!("期望 ut_metadata Extended 回包，实际其他消息"),
            Some(PeerOut::Drop) => panic!("期望 ut_metadata 回包，实际 Drop"),
            None => panic!("通道关闭"),
        };
        let expect = info_bytes[16384..16384 + 16 * 1024].to_vec();
        match peer::parse_ut_metadata(&payload) {
            Some(peer::UtMetadata::Data { piece, data, .. }) => {
                assert_eq!(piece, 1);
                assert_eq!(data, expect, "切片算术 = info_bytes[16384..32768] 窗口");
            }
            other => panic!("期望 Data 分片，实际 {other:?}"),
        }
        let boundary_piece = (info_len / (16 * 1024)) as u32;
        let req_boundary = peer::PeerMsg::Extended {
            ext_id: 1,
            payload: peer::encode_ut_metadata(&peer::UtMetadata::Request(boundary_piece)),
        };
        let verdict = handle_peer_msg(
            10,
            req_boundary,
            &mut conns,
            &pmap,
            &spec,
            &tun,
            permits.clone(),
            &ul,
            &ul,
            &mut done,
            &mut 0u64,
            &mut HashMap::new(),
            &mut partial,
            &mut order,
            false,
            &mut None,
        )
        .await
        .ban;
        assert_eq!(verdict, None);
        let got = tokio::time::timeout(Duration::from_secs(2), rx.recv())
            .await
            .expect("边界 request 未回包");
        let payload = match got {
            Some(PeerOut::Send(peer::PeerMsg::Extended { ext_id: 1, payload })) => payload,
            Some(PeerOut::Send(_)) => panic!("期望 ut_metadata Extended 回包，实际其他消息"),
            Some(PeerOut::Drop) => panic!("期望 ut_metadata 回包，实际 Drop"),
            None => panic!("通道关闭"),
        };
        assert!(
            matches!(
                peer::parse_ut_metadata(&payload),
                Some(peer::UtMetadata::Reject(_))
            ),
            "start == len 边界分片请求回 Reject"
        );
        let req_oob = peer::PeerMsg::Extended {
            ext_id: 1,
            payload: peer::encode_ut_metadata(&peer::UtMetadata::Request(99)),
        };
        let verdict = handle_peer_msg(
            10,
            req_oob,
            &mut conns,
            &pmap,
            &spec,
            &tun,
            permits,
            &ul,
            &ul,
            &mut done,
            &mut 0u64,
            &mut HashMap::new(),
            &mut partial,
            &mut order,
            false,
            &mut None,
        )
        .await
        .ban;
        assert_eq!(verdict, None);
        let got = tokio::time::timeout(Duration::from_secs(2), rx.recv())
            .await
            .expect("越界 request 未回 Reject");
        let payload = match got {
            Some(PeerOut::Send(peer::PeerMsg::Extended { ext_id: 1, payload })) => payload,
            Some(PeerOut::Send(_)) => panic!("期望 ut_metadata Extended 回包，实际其他消息"),
            Some(PeerOut::Drop) => panic!("期望 ut_metadata 回包，实际 Drop"),
            None => panic!("通道关闭"),
        };
        assert!(
            matches!(
                peer::parse_ut_metadata(&payload),
                Some(peer::UtMetadata::Reject(99))
            ),
            "越界分片请求回 Reject"
        );
    }

    #[test]
    fn gap112_peerwire_assemble_contiguous_overflow_and_gap_variants() {
        let mut e6 = BTreeMap::new();
        e6.insert(0u32, vec![1u8, 2, 3, 4]);
        e6.insert(4u32, vec![5u8, 6]);
        assert_eq!(assemble_contiguous(&e6, 6), Some(vec![1, 2, 3, 4, 5, 6]));
        let mut e7 = BTreeMap::new();
        e7.insert(0u32, vec![1u8, 2]);
        e7.insert(3u32, vec![3u8]);
        assert_eq!(assemble_contiguous(&e7, 3), None);
    }

    fn superseed_fixture(
        save_dir: &str,
        data: &[u8],
        piece_len: usize,
    ) -> (crate::engine::BtSpec, HashMap<usize, tokio::fs::File>) {
        let files = vec![BtFile {
            path: "g.bin".into(),
            size: data.len() as u64,
            selected: true,
        }];
        std::fs::write(format!("{save_dir}/g.bin"), data).unwrap();
        let mut handles: HashMap<usize, tokio::fs::File> = HashMap::new();
        let mut open = tokio::fs::OpenOptions::new();
        open.read(true);
        let fh = futures::executor::block_on(open.open(format!("{save_dir}/g.bin"))).unwrap();
        handles.insert(0, fh);
        let meta = {
            let mut pieces = Vec::new();
            for chunk in data.chunks(piece_len) {
                let mut h = Sha1::new();
                h.update(chunk);
                pieces.extend_from_slice(&h.finalize());
            }
            let mut info = BTreeMap::new();
            info.insert(b"length".to_vec(), BValue::Int(data.len() as i64));
            info.insert(b"name".to_vec(), BValue::Bytes(b"g.bin".to_vec()));
            info.insert(b"piece length".to_vec(), BValue::Int(piece_len as i64));
            info.insert(b"pieces".to_vec(), BValue::Bytes(pieces));
            let mut root = BTreeMap::new();
            root.insert(b"info".to_vec(), BValue::Dict(info));
            TorrentMeta::parse(&encode(&BValue::Dict(root))).unwrap()
        };
        let spec = crate::engine::BtSpec {
            id: 99,
            source: "/tmp/ss.torrent".into(),
            meta,
            save_dir: save_dir.to_string(),
            name: "g.bin".into(),
            files,
            trackers: vec![],
            concurrency: 4,
            proxy_endpoint: None,
            seeding: true,
            recheck_all: false,
            trusted_done: Vec::new(),
            upload_paused: false,
            max_download_speed: 0,
            max_upload_speed: 0,
            tunables: Default::default(),
            sequential: false,
        };
        (spec, handles)
    }

    #[tokio::test]
    pub(crate) async fn superseed_serves_only_assigned_and_advances_on_proof() {
        let piece_len = 16 * 1024;
        let data: Vec<u8> = (0..2 * piece_len).map(|i| (i % 173) as u8).collect();
        let dir = crate::testutil::uniq_tmp_dir("ezr-bteng-superseed-gate");
        let save_dir = dir.to_string_lossy().into_owned();
        let (spec, mut handles) = superseed_fixture(&save_dir, &data, piece_len);
        let pmap = PieceMap::new(&spec.files, spec.meta.piece_length);
        let mut done: HashSet<u32> = HashSet::new();
        done.insert(0);
        done.insert(1);
        let mut downloaded = data.len() as u64;
        let mut partial: PartialPieces = HashMap::new();
        let mut ss: Option<crate::superseed::SuperSeedState> =
            Some(crate::superseed::SuperSeedState::new(2));
        let assigned = match ss.as_mut().unwrap().assign(1, None) {
            Some(p) => p,
            None => unreachable!(),
        };
        let other = 1 - assigned;

        let mut st = new_conn_stat("10.0.0.9:999".into());
        st.am_choking = false;
        st.fast = true;
        let (tx, mut rx) = mpsc::channel(8);
        st.peer_out = tx;
        let mut conns = HashMap::from([(1usize, st)]);

        handle_peer_msg(
            1,
            peer::PeerMsg::Request {
                index: other,
                begin: 0,
                length: 4096,
            },
            &mut conns,
            &pmap,
            &spec,
            &BtTunables::default(),
            Arc::new(tokio::sync::Semaphore::new(8)),
            &test_ul(),
            &test_ul(),
            &mut done,
            &mut downloaded,
            &mut handles,
            &mut partial,
            &mut PieceOrderCache::new(),
            false,
            &mut ss,
        )
        .await;
        let have_next =
            tokio::time::timeout(std::time::Duration::from_millis(500), rx.recv()).await;
        match have_next {
            Ok(Some(PeerOut::Send(peer::PeerMsg::Have(p)))) => {
                assert_eq!(p, other, "证据触发换片：新分配片经 have 宣布");
            }
            other_evt => panic!("期望 Have(next)，实际 {other_evt:?}"),
        }
        let rejected = tokio::time::timeout(std::time::Duration::from_millis(500), rx.recv()).await;
        match rejected {
            Ok(Some(PeerOut::Send(peer::PeerMsg::RejectRequest { index, .. }))) => {
                assert_eq!(index, other, "fast 对端必须收到 reject");
            }
            other_evt => panic!("期望 RejectRequest，实际 {other_evt:?}"),
        }
        assert_eq!(
            conns.get(&1).unwrap().cum_up,
            0,
            "未分配片不被服务（cum_up 不增长）"
        );

        handle_peer_msg(
            1,
            peer::PeerMsg::Request {
                index: other,
                begin: 0,
                length: 4096,
            },
            &mut conns,
            &pmap,
            &spec,
            &BtTunables::default(),
            Arc::new(tokio::sync::Semaphore::new(8)),
            &test_ul(),
            &test_ul(),
            &mut done,
            &mut downloaded,
            &mut handles,
            &mut partial,
            &mut PieceOrderCache::new(),
            false,
            &mut ss,
        )
        .await;
        let served = tokio::time::timeout(std::time::Duration::from_millis(2000), rx.recv()).await;
        match served {
            Ok(Some(PeerOut::Send(peer::PeerMsg::Block { index, .. }))) => {
                assert_eq!(index, other, "新分配片被正常服务");
            }
            other_evt => panic!("期望 Block，实际 {other_evt:?}"),
        }
    }

    #[tokio::test]
    pub(crate) async fn superseed_no_state_serves_normally() {
        let piece_len = 16 * 1024;
        let data: Vec<u8> = (0..piece_len).map(|i| (i % 99) as u8).collect();
        let dir = crate::testutil::uniq_tmp_dir("ezr-bteng-superseed-off");
        let save_dir = dir.to_string_lossy().into_owned();
        let (spec, mut handles) = superseed_fixture(&save_dir, &data, piece_len);
        let pmap = PieceMap::new(&spec.files, spec.meta.piece_length);
        let mut done: HashSet<u32> = HashSet::new();
        done.insert(0);
        let mut downloaded = data.len() as u64;
        let mut partial: PartialPieces = HashMap::new();
        let mut st = new_conn_stat("10.0.0.9:999".into());
        st.am_choking = false;
        st.fast = true;
        let (tx, mut rx) = mpsc::channel(8);
        st.peer_out = tx;
        let mut conns = HashMap::from([(1usize, st)]);

        handle_peer_msg(
            1,
            peer::PeerMsg::Request {
                index: 0,
                begin: 0,
                length: 4096,
            },
            &mut conns,
            &pmap,
            &spec,
            &BtTunables::default(),
            Arc::new(tokio::sync::Semaphore::new(8)),
            &test_ul(),
            &test_ul(),
            &mut done,
            &mut downloaded,
            &mut handles,
            &mut partial,
            &mut PieceOrderCache::new(),
            false,
            &mut None,
        )
        .await;
        let served = tokio::time::timeout(std::time::Duration::from_millis(2000), rx.recv()).await;
        match served {
            Ok(Some(PeerOut::Send(peer::PeerMsg::Block { index, .. }))) => {
                assert_eq!(index, 0, "无 super-seed 状态时正常服务");
            }
            other_evt => panic!("期望 Block，实际 {other_evt:?}"),
        }
    }
    fn v2_meta_fixture(file_len: usize, piece_len: usize) -> TorrentMeta {
        use crate::merkle::build_layer;
        let data: Vec<u8> = (0..file_len).map(|i| (i % 233) as u8).collect();
        let (root, layer) = build_layer(&data, piece_len as u32);
        let mut inner = BTreeMap::new();
        inner.insert(b"length".to_vec(), BValue::Int(file_len as i64));
        inner.insert(b"pieces root".to_vec(), BValue::Bytes(root.to_vec()));
        let leaf = BValue::Dict(std::iter::once((Vec::new(), BValue::Dict(inner))).collect());
        let mut tree = BTreeMap::new();
        tree.insert(b"v2f.bin".to_vec(), leaf);
        let mut info = BTreeMap::new();
        info.insert(b"name".to_vec(), BValue::Bytes(b"v2f.bin".to_vec()));
        info.insert(b"piece length".to_vec(), BValue::Int(piece_len as i64));
        info.insert(b"meta version".to_vec(), BValue::Int(2));
        info.insert(b"file tree".to_vec(), BValue::Dict(tree));
        let mut layers = BTreeMap::new();
        layers.insert(root.to_vec(), BValue::Bytes(layer.clone()));
        let mut root_dict = BTreeMap::new();
        root_dict.insert(b"piece layers".to_vec(), BValue::Dict(layers));
        root_dict.insert(b"info".to_vec(), BValue::Dict(info));
        TorrentMeta::parse(&encode(&BValue::Dict(root_dict))).unwrap()
    }

    #[tokio::test]
    pub(crate) async fn hash_request_served_from_piece_layers() {
        let piece_len = 16 * 1024;
        let file_len = 50_000usize;
        let spec_meta = v2_meta_fixture(file_len, piece_len);
        let granule = crate::hashfetch::piece_granule(spec_meta.piece_length);
        assert_eq!(granule, 0, "16KiB piece → 叶层即 piece 层");
        let root = *spec_meta
            .v2_tree_files
            .first()
            .and_then(|tf| tf.root.as_ref())
            .unwrap();
        let spec = crate::engine::BtSpec {
            meta: spec_meta,
            ..superseed_spec_shell()
        };
        let mut st = new_conn_stat("10.0.0.9:999".into());
        st.am_choking = false;
        let (tx, mut rx) = mpsc::channel(8);
        st.peer_out = tx;
        let mut conns = HashMap::from([(1usize, st)]);
        handle_peer_msg(
            1,
            peer::PeerMsg::HashRequest {
                root,
                base: granule,
                index: 0,
                length: 4,
                proof: 0,
            },
            &mut conns,
            &PieceMap::new(&spec.files, spec.meta.piece_length),
            &spec,
            &BtTunables::default(),
            Arc::new(tokio::sync::Semaphore::new(8)),
            &test_ul(),
            &test_ul(),
            &mut HashSet::new(),
            &mut 0u64,
            &mut HashMap::new(),
            &mut HashMap::new(),
            &mut PieceOrderCache::new(),
            false,
            &mut None,
        )
        .await;
        let got = tokio::time::timeout(std::time::Duration::from_millis(500), rx.recv()).await;
        match got {
            Ok(Some(PeerOut::Send(peer::PeerMsg::Hashes { hashes, .. }))) => {
                assert_eq!(hashes.len(), 4 * 32, "整层 4 个哈希（50000/16384 上取整）");
            }
            other => panic!("期望 Hashes 应答，实际 {other:?}"),
        }
    }

    #[tokio::test]
    pub(crate) async fn hash_request_rejects_absent_layer_and_bad_base() {
        let mut spec_meta = v2_meta_fixture(50_000, 16 * 1024);
        let root = *spec_meta
            .v2_tree_files
            .first()
            .and_then(|tf| tf.root.as_ref())
            .unwrap();
        spec_meta.piece_layers.clear();
        let spec = crate::engine::BtSpec {
            meta: spec_meta,
            ..superseed_spec_shell()
        };
        for (base, proof, why) in [
            (0u32, 0u32, "层条目缺席"),
            (1, 0, "base 非层粒度"),
            (0, 2, "带 proof 请求"),
        ] {
            let mut st = new_conn_stat("10.0.0.9:999".into());
            st.am_choking = false;
            let (tx, mut rx) = mpsc::channel(8);
            st.peer_out = tx;
            let mut conns = HashMap::from([(1usize, st)]);
            handle_peer_msg(
                1,
                peer::PeerMsg::HashRequest {
                    root,
                    base,
                    index: 0,
                    length: 4,
                    proof,
                },
                &mut conns,
                &PieceMap::new(&spec.files, spec.meta.piece_length),
                &spec,
                &BtTunables::default(),
                Arc::new(tokio::sync::Semaphore::new(8)),
                &test_ul(),
                &test_ul(),
                &mut HashSet::new(),
                &mut 0u64,
                &mut HashMap::new(),
                &mut HashMap::new(),
                &mut PieceOrderCache::new(),
                false,
                &mut None,
            )
            .await;
            let got = tokio::time::timeout(std::time::Duration::from_millis(500), rx.recv()).await;
            match got {
                Ok(Some(PeerOut::Send(peer::PeerMsg::HashReject { .. }))) => {}
                other => panic!("{why}：期望 HashReject，实际 {other:?}"),
            }
        }
    }

    fn superseed_spec_shell() -> crate::engine::BtSpec {
        crate::engine::BtSpec {
            id: 0,
            source: String::new(),
            meta: v2_meta_fixture(1, 16 * 1024),
            save_dir: "/tmp/ezr-shell".into(),
            name: "shell".into(),
            files: Vec::new(),
            trackers: vec![],
            concurrency: 1,
            proxy_endpoint: None,
            seeding: false,
            recheck_all: false,
            trusted_done: Vec::new(),
            upload_paused: false,
            max_download_speed: 0,
            max_upload_speed: 0,
            tunables: Default::default(),
            sequential: false,
        }
    }
}
