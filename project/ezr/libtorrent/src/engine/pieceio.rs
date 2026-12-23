use std::collections::{BTreeMap, HashMap, HashSet};
use std::net::IpAddr;
use std::sync::Arc;

use tokio::io::AsyncWriteExt;
use tokio::sync::mpsc;

use super::conn::{
    new_conn_stat, refill_visit_order, ConnStat, DlFlow, PeerCandidate, PeerIn, PeerOut,
    PieceOrderCache,
};
use super::peerwire::{assemble_contiguous, send, BanKind, BAD_PIECE_BAN_THRESHOLD};
use super::trackpool::spawn_outgoing_peer;
use super::{addr_sock, PartialPieces};
#[cfg(test)]
use crate::engine::make_meta;
use crate::engine::BtShared;
use crate::metainfo::TorrentMeta;
use crate::model::PeerTransport;
use crate::pieces::PieceMap;
use crate::tracker::PeerAddr;
use crate::tunables::BtTunables;
use crate::{peer, BtError, REQUEST_BLOCK_LEN};

pub(super) async fn write_piece_to_files(
    files: &mut HashMap<usize, tokio::fs::File>,
    pmap: &PieceMap,
    index: u32,
    buf: &[u8],
) -> bool {
    if let Ok(path) = std::env::var("EZR_QAPROBE") {
        if let Ok(mut lf) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
        {
            let _ =
                std::io::Write::write_all(&mut lf, format!("write-piece {}\n", index).as_bytes());
        }
    }
    use tokio::io::{AsyncSeekExt, SeekFrom};
    for (fi, off_in_file, off_in_piece, len) in pmap.write_plan(index) {
        if let Some(fh) = files.get_mut(&fi) {
            let seek_ok = fh.seek(SeekFrom::Start(off_in_file)).await.is_ok();
            let write_ok = seek_ok
                && fh
                    .write_all(&buf[off_in_piece as usize..(off_in_piece + len) as usize])
                    .await
                    .is_ok();
            let flush_ok = write_ok && fh.flush().await.is_ok();
            if !flush_ok {
                return false;
            }
        }
    }
    true
}

pub(super) async fn restore_sidecar_partial(
    entries: &[crate::model::BtPartialPiece],
    pmap: &PieceMap,
    meta: &TorrentMeta,
    files_handles: &mut HashMap<usize, tokio::fs::File>,
    done: &mut HashSet<u32>,
    partial: &mut PartialPieces,
    downloaded: &mut u64,
) {
    for entry in entries {
        let piece = entry.piece;
        if done.contains(&piece) || !pmap.covers(piece) {
            continue;
        }
        let plen = pmap.piece_len(piece) as usize;
        let mut blocks: BTreeMap<u32, Vec<u8>> = BTreeMap::new();
        let mut next_begin = 0u64;
        for b in &entry.blocks {
            let Some(data) = b.decode_data() else {
                continue;
            };
            let begin = u64::from(b.begin);
            if data.is_empty()
                || begin % u64::from(REQUEST_BLOCK_LEN) != 0
                || begin < next_begin
                || begin + data.len() as u64 > plen as u64
            {
                continue;
            }
            next_begin = begin + data.len() as u64;
            blocks.insert(b.begin, data);
        }
        if blocks.is_empty() {
            continue;
        }
        if let Some(buf) = assemble_piece(&blocks, pmap, piece) {
            if verify_piece(&buf, meta, piece)
                && write_piece_to_files(files_handles, pmap, piece, &buf).await
            {
                done.insert(piece);
                *downloaded += selected_bytes_of_piece(pmap, piece);
            }
            continue;
        }
        partial.insert(piece, blocks);
    }
}

pub(super) fn claimed_blocks(
    conns: &HashMap<usize, ConnStat>,
    partial: &PartialPieces,
) -> HashSet<(u32, u32)> {
    let mut claimed: HashSet<(u32, u32)> = HashSet::new();
    for c in conns.values() {
        claimed.extend(c.inflight.keys().copied());
    }
    for (piece, blocks) in partial.iter() {
        for begin in blocks.keys() {
            claimed.insert((*piece, *begin));
        }
    }
    claimed
}

pub(super) fn endgame_active(
    claimed: &HashSet<(u32, u32)>,
    pmap: &PieceMap,
    done: &HashSet<u32>,
) -> bool {
    if done.len() >= pmap.covered_pieces().len() {
        return false;
    }
    pmap.covered_pieces().iter().all(|&p| {
        if done.contains(&p) {
            return true;
        }
        let plen = pmap.piece_len(p) as usize;
        let pad_blocks: HashSet<u32> = pad_only_blocks(pmap, p, plen)
            .into_iter()
            .map(|(b, _)| b)
            .collect();
        let mut begin = 0usize;
        while begin < plen {
            if pad_blocks.contains(&(begin as u32)) {
                begin += REQUEST_BLOCK_LEN as usize;
                continue;
            }
            if !claimed.contains(&(p, begin as u32)) {
                return false;
            }
            begin += REQUEST_BLOCK_LEN as usize;
        }
        true
    })
}

pub(super) async fn issue_requests(
    conn_id: usize,
    st: &mut ConnStat,
    claimed: &HashSet<(u32, u32)>,
    pmap: &PieceMap,
    tun: &BtTunables,
    done: &HashSet<u32>,
    partial: &PartialPieces,
    order: &mut PieceOrderCache,
) {
    let target = st.pipe_target;
    if order.suspended {
        return;
    }
    let fast_mask: Option<HashSet<u32>> = if st.peer_choking {
        if !st.fast {
            return;
        }
        let mask: HashSet<u32> = st
            .allowed_fast
            .intersection(&st.has)
            .copied()
            .filter(|&p| pmap.covers(p) && !done.contains(&p))
            .collect();
        if mask.is_empty() {
            return;
        }
        Some(mask)
    } else {
        None
    };
    if st.inflight.len() >= target {
        return;
    }
    if order.dirty {
        order.rebuild(pmap);
    }
    let visit = match &fast_mask {
        Some(mask) => {
            let masked_has: HashSet<u32> = st.has.intersection(mask).copied().collect();
            refill_visit_order(&masked_has, done, partial, &order.order)
        }
        None => refill_visit_order(&st.has, done, partial, &order.order),
    };
    if visit.is_empty() {
        return;
    }
    let inflight_claims: HashSet<(u32, u32)> = claimed
        .iter()
        .copied()
        .filter(|(p, b)| !partial.get(p).is_some_and(|m| m.contains_key(b)))
        .collect();
    let mut issued = 0usize;
    for &piece in &visit {
        issued += request_blocks_of_piece(
            conn_id,
            st,
            &inflight_claims,
            pmap,
            tun,
            partial,
            piece,
            false,
            target,
        )
        .await;
        if st.inflight.len() >= target {
            return;
        }
    }
    if issued == 0 && endgame_active(claimed, pmap, done) {
        for &piece in &visit {
            request_blocks_of_piece(
                conn_id,
                st,
                &inflight_claims,
                pmap,
                tun,
                partial,
                piece,
                true,
                target,
            )
            .await;
            if st.inflight.len() >= target {
                return;
            }
        }
    }
}

fn block_touches_selected(segs: &[(usize, usize)], begin: usize, end: usize) -> bool {
    segs.iter().any(|&(s, l)| begin < s + l && s < end)
}

fn claim_visit_begins(pmap: &PieceMap, piece: u32, plen: usize) -> Vec<usize> {
    let block = REQUEST_BLOCK_LEN as usize;
    let segs: Vec<(usize, usize)> = pmap
        .write_plan(piece)
        .iter()
        .map(|&(_, _, s, l)| (s as usize, l as usize))
        .collect();
    let real: Vec<(u64, u64)> = pmap.real_file_spans(piece);
    let mut selected_first = Vec::new();
    let mut rest = Vec::new();
    let mut begin = 0usize;
    while begin < plen {
        let end = begin + block;
        if block_touches_selected(&segs, begin, end) {
            selected_first.push(begin);
        } else if real.iter().any(|&(s, l)| {
            u64::try_from(begin).is_ok_and(|b| b < s + l)
                && s < u64::try_from(end).unwrap_or(u64::MAX)
        }) {
            rest.push(begin);
        }
        begin = end;
    }
    selected_first.extend(rest);
    selected_first
}

fn pad_only_blocks(pmap: &PieceMap, piece: u32, plen: usize) -> Vec<(u32, usize)> {
    let block = REQUEST_BLOCK_LEN as usize;
    let real: Vec<(u64, u64)> = pmap.real_file_spans(piece);
    let mut out = Vec::new();
    let mut begin = 0usize;
    while begin < plen {
        let end = (begin + block).min(plen);
        if !real.iter().any(|&(s, l)| {
            u64::try_from(begin).is_ok_and(|b| b < s + l)
                && s < u64::try_from(end).unwrap_or(u64::MAX)
        }) {
            out.push((begin as u32, end - begin));
        }
        begin += block;
    }
    out
}

pub(super) fn assemble_piece(
    blocks: &BTreeMap<u32, Vec<u8>>,
    pmap: &PieceMap,
    piece: u32,
) -> Option<Vec<u8>> {
    let plen = pmap.piece_len(piece) as usize;
    let mut eff = blocks.clone();
    for (begin, len) in pad_only_blocks(pmap, piece, plen) {
        eff.entry(begin).or_insert_with(|| vec![0u8; len]);
    }
    assemble_contiguous(&eff, plen)
}

fn block_covered_len(entry: &BTreeMap<u32, Vec<u8>>, begin: usize, end: usize) -> usize {
    entry
        .range(..(end as u32))
        .filter(|(&off, d)| off as usize + d.len() > begin)
        .map(|(&off, d)| {
            let s = off as usize;
            let e = s + d.len();
            e.min(end).saturating_sub(s.max(begin))
        })
        .sum()
}

fn merge_block_entry(entry: &mut BTreeMap<u32, Vec<u8>>, begin: u32, data: Vec<u8>) {
    let lo = begin as usize;
    let hi = lo + data.len();
    let stale: Vec<u32> = entry
        .range(..hi as u32)
        .rev()
        .map(|(&off, d)| (off, d.len()))
        .take_while(|&(off, l)| off as usize + l > lo)
        .map(|(off, _)| off)
        .collect();
    for off in stale {
        entry.remove(&off);
    }
    entry.insert(begin, data);
}

/// 补选文件缺口补下的盘上预填：把片内「已落盘选中段」读出为 partial 块条目
/// （libtorrent piece 优先级重算同源——已持有数据只补缺，不整片重下）。
/// 只采信本次勾选变更**之前就已选中**的文件段（old_selected）：新勾选文件
/// 的字节从未经 write_plan 落盘，其磁盘形态只是句柄预分配的零区，读出即
/// 误判全覆盖；段缺失/读失败按无数据处理（该块回落整块重取，自愈）。
pub(super) async fn prefill_done_from_disk(
    save_dir: &str,
    pmap: &PieceMap,
    piece: u32,
    old_selected: &HashSet<usize>,
) -> BTreeMap<u32, Vec<u8>> {
    use tokio::io::{AsyncReadExt, AsyncSeekExt, SeekFrom};
    let mut out = BTreeMap::new();
    for (fi, off_in_file, off_in_piece, seg_len) in pmap.write_plan(piece) {
        if seg_len == 0 || !old_selected.contains(&fi) {
            continue;
        }
        let abs = file_abs_path(save_dir, &pmap.files[fi].path);
        let Ok(mut fh) = tokio::fs::File::open(&abs).await else {
            continue;
        };
        let Ok(_) = fh.seek(SeekFrom::Start(off_in_file)).await else {
            continue;
        };
        let mut buf = vec![0u8; seg_len as usize];
        if fh.read_exact(&mut buf).await.is_err() {
            continue;
        }
        out.insert(off_in_piece as u32, buf);
    }
    out
}

pub(super) async fn request_blocks_of_piece(
    conn_id: usize,
    st: &mut ConnStat,
    inflight_claims: &HashSet<(u32, u32)>,
    pmap: &PieceMap,
    tun: &BtTunables,
    partial: &PartialPieces,
    piece: u32,
    endgame: bool,
    target: usize,
) -> usize {
    let plen = pmap.piece_len(piece) as usize;
    let mut asked = 0usize;
    for begin in claim_visit_begins(pmap, piece, plen) {
        if asked >= tun.requests_per_piece || st.inflight.len() >= target {
            break;
        }
        let key = (piece, begin as u32);
        let len = (plen - begin).min(REQUEST_BLOCK_LEN as usize) as u32;
        let fully_have = partial
            .get(&piece)
            .is_some_and(|m| block_covered_len(m, begin, begin + len as usize) == len as usize);
        if st.inflight.contains_key(&key)
            || (!endgame && inflight_claims.contains(&key))
            || fully_have
        {
            continue;
        }
        st.inflight.insert(key, (len, std::time::Instant::now()));
        send(
            conn_id,
            st,
            peer::PeerMsg::Request {
                index: piece,
                begin: begin as u32,
                length: len,
            },
        )
        .await;
        asked += 1;
    }
    asked
}

pub(super) fn shed_excess_conns(conns: &HashMap<usize, ConnStat>, target: usize) -> Vec<usize> {
    let excess = conns.len().saturating_sub(target.max(1));
    if excess == 0 {
        return Vec::new();
    }
    let mut order: Vec<(usize, usize, u64)> = conns
        .iter()
        .map(|(cid, st)| (*cid, st.inflight.len(), st.cum_down))
        .collect();
    order.sort_by_key(|&(_, inflight_n, cum)| (inflight_n, cum));
    order
        .into_iter()
        .take(excess)
        .map(|(cid, _, _)| cid)
        .collect()
}

pub(super) fn cancel_inflight_not_covered(
    st: &mut ConnStat,
    pmap: &PieceMap,
    cancelled: &mut Vec<(u32, u32)>,
) {
    let drop_keys: Vec<(u32, u32)> = st
        .inflight
        .keys()
        .copied()
        .filter(|(p, _)| !pmap.covers(*p))
        .collect();
    for key in drop_keys {
        if let Some((len, _)) = st.inflight.remove(&key) {
            cancelled.push(key);
            let _ = st.peer_out.try_send(PeerOut::Send(peer::PeerMsg::Cancel {
                index: key.0,
                begin: key.1,
                length: len,
            }));
        }
    }
}

pub(super) fn recompute_downloaded(done: &HashSet<u32>, pmap: &PieceMap) -> u64 {
    done.iter().map(|&p| selected_bytes_of_piece(pmap, p)).sum()
}

fn for_each_partial_overlap(
    pmap: &PieceMap,
    partial: &PartialPieces,
    mut f: impl FnMut(usize, u64),
) {
    for (&piece, blocks) in partial.iter() {
        let plan = pmap.write_plan(piece);
        if plan.is_empty() {
            continue;
        }
        let plen = pmap.piece_len(piece);
        for (&begin, data) in blocks.iter() {
            let lo = u64::from(begin);
            let hi = (lo + data.len() as u64).min(plen);
            if lo >= hi {
                continue;
            }
            for (fi, _, off_in_piece, seg_len) in &plan {
                let got = hi
                    .min(*off_in_piece + *seg_len)
                    .saturating_sub(lo.max(*off_in_piece));
                f(*fi, got);
            }
        }
    }
}

pub(super) fn partial_selected_bytes(pmap: &PieceMap, partial: &PartialPieces) -> u64 {
    let mut total = 0u64;
    for_each_partial_overlap(pmap, partial, |_, got| total += got);
    total
}

pub(super) fn report_downloaded(done_sum: u64, pmap: &PieceMap, partial: &PartialPieces) -> u64 {
    done_sum + partial_selected_bytes(pmap, partial)
}

pub(super) fn per_file_selected_bytes(
    pmap: &PieceMap,
    done: &HashSet<u32>,
    partial: &PartialPieces,
) -> Vec<u64> {
    let mut out = vec![0u64; pmap.files.len()];
    for &p in done {
        for (fi, _, _, seg_len) in pmap.write_plan(p) {
            let slot = out
                .get_mut(fi)
                .expect("write_plan 文件下标越界（pmap 与 files 同源）");
            *slot += seg_len;
        }
    }
    for_each_partial_overlap(pmap, partial, |fi, got| {
        if got > 0 {
            if let Some(slot) = out.get_mut(fi) {
                *slot += got;
            }
        }
    });
    out
}

pub(super) async fn open_selected_file_handle(
    save_dir: &str,
    f: &crate::model::BtFile,
) -> Result<tokio::fs::File, String> {
    let abs = file_abs_path(save_dir, &f.path);
    if let Some(parent) = std::path::Path::new(&abs).parent() {
        let _ = tokio::fs::create_dir_all(parent).await;
    }
    let fh = tokio::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .read(true)
        .open(&abs)
        .await
        .map_err(|e| e.to_string())?;
    if let Ok(path) = std::env::var("EZR_QAPROBE") {
        if let Ok(mut lf) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
        {
            let _ = std::io::Write::write_all(
                &mut lf,
                format!("open {} size={}\n", abs, f.size).as_bytes(),
            );
        }
    }
    if f.size > 0 {
        let _ = fh.set_len(f.size).await;
    }
    Ok(fh)
}

pub(super) fn fill_peer_slots(
    spec: &crate::engine::BtSpec,
    peer_id: &[u8; 20],
    peer_tx: &mpsc::Sender<(usize, PeerIn)>,
    shared: &BtShared,
    conns: &mut HashMap<usize, ConnStat>,
    candidates: &mut HashMap<(IpAddr, u16), PeerCandidate>,
    next_conn: &mut usize,
    dl_flow: &Arc<DlFlow>,
) {
    if !spec.tunables.transports.allows(PeerTransport::Tcp)
        && !spec.tunables.transports.allows(PeerTransport::Utp)
    {
        return;
    }
    // 端点级（ip:port）去重：候选 = tracker/PEX 给出的 ip:listen，连接 = 出连
    // ip:listen 或入连 ip:ephemeral。同 IP 不同端口的多个 peer（多客户端一台机/
    // NAT 共享出口）都必须可达；同一客户端实例的出连+入连双通道由握手后
    // peer_id 重复裁决收口（libtorrent duplicate_peer_id 口径），
    // 不再按裸 IP 拒绝——libtorrent peer_list::new_connection 只在
    // 同地址且有活连接时按方向裁决，连接死亡条目即刻可复用，
    // 永不因「同 IP 已有连接」拒绝不同端口的 peer。
    let connected_eps: HashSet<(IpAddr, u16)> = conns
        .values()
        .filter_map(|st| addr_sock(&st.addr))
        .collect();
    let emergency = conns.is_empty();
    let retry_base = if emergency {
        1
    } else {
        spec.tunables.peer_retry_base_secs
    };
    let retry_cap = if emergency {
        1
    } else {
        spec.tunables.peer_retry_cap_secs
    };
    while conns.len() < spec.concurrency.max(1) {
        let Some(key) = candidates
            .iter()
            .filter(|(k, c)| {
                !connected_eps.contains(k)
                    && !shared.is_blacklisted(k.0)
                    && c.cooldown_ok(retry_base, retry_cap)
            })
            .min_by_key(|(_, c)| (c.last_try, c.fails))
            .map(|(k, _)| *k)
        else {
            break;
        };
        if let Some(c) = candidates.get_mut(&key) {
            c.last_try = Some(std::time::Instant::now());
        }
        let (ip, port) = key;
        let supports_utp = candidates
            .get(&key)
            .map(|c| c.supports_utp)
            .unwrap_or(false);
        spawn_outgoing_peer(
            *next_conn,
            PeerAddr { ip, port },
            supports_utp,
            spec,
            peer_id,
            shared,
            peer_tx.clone(),
            dl_flow.clone(),
        );
        conns.insert(*next_conn, new_conn_stat(format!("{ip}:{port}")));
        *next_conn += 1;
    }
}

pub(super) async fn apply_choker(
    conns: &mut HashMap<usize, ConnStat>,
    seeding: bool,
    rotate_optimistic: bool,
    upload_slots: usize,
    mut optimistic_slot: Option<usize>,
    optimistic_cursor: &mut usize,
) -> Option<usize> {
    let now = std::time::Instant::now();
    if let Ok(path) = std::env::var("EZR_QAPROBE") {
        if let Ok(mut lf) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
        {
            let interested: Vec<usize> = conns
                .iter()
                .filter(|(_, st)| st.peer_interested)
                .map(|(cid, _)| *cid)
                .collect();
            let _ = std::io::Write::write_all(
                &mut lf,
                format!(
                    "choker seeding={seeding} conns={} interested={interested:?} slots={upload_slots}\n",
                    conns.len()
                )
                .as_bytes(),
            );
        }
    }
    if seeding {
        for st in conns.values_mut() {
            if st.am_choking {
                st.am_choking = false;
                let _ = st
                    .peer_out
                    .send(PeerOut::Send(peer::PeerMsg::Unchoke))
                    .await;
            }
        }
        return None;
    }
    let mut rates: Vec<(usize, f64)> = Vec::with_capacity(conns.len());
    for (cid, st) in conns.iter_mut() {
        let dt = now.duration_since(st.tit_prev.1).as_secs_f64();
        let rate = if dt > 0.0 {
            st.cum_down.saturating_sub(st.tit_prev.0) as f64 / dt
        } else {
            0.0
        };
        st.tit_prev = (st.cum_down, now);
        if st.peer_interested {
            rates.push((*cid, rate));
        }
    }
    rates.sort_by(|a, b| b.1.total_cmp(&a.1));
    let chosen: HashSet<usize> = rates
        .iter()
        .take(upload_slots)
        .map(|(cid, _)| *cid)
        .collect();
    let pool: Vec<usize> = rates
        .iter()
        .map(|(cid, _)| *cid)
        .filter(|cid| !chosen.contains(cid))
        .collect();
    if pool.is_empty() {
        optimistic_slot = None;
    } else if rotate_optimistic || !optimistic_slot.is_some_and(|s| pool.contains(&s)) {
        optimistic_slot = Some(pool[*optimistic_cursor % pool.len()]);
        *optimistic_cursor = optimistic_cursor.wrapping_add(1);
    }
    for (cid, st) in conns.iter_mut() {
        let want = chosen.contains(cid) || optimistic_slot == Some(*cid);
        if want && st.am_choking {
            st.am_choking = false;
            let _ = st
                .peer_out
                .send(PeerOut::Send(peer::PeerMsg::Unchoke))
                .await;
        } else if !want && !st.am_choking {
            st.am_choking = true;
            let _ = st.peer_out.send(PeerOut::Send(peer::PeerMsg::Choke)).await;
        }
    }
    optimistic_slot
}
pub(super) async fn on_block(
    conn_id: usize,
    index: u32,
    begin: u32,
    data: Vec<u8>,
    conns: &mut HashMap<usize, ConnStat>,
    pmap: &PieceMap,
    spec: &crate::engine::BtSpec,
    done: &mut HashSet<u32>,
    downloaded: &mut u64,
    files: &mut HashMap<usize, tokio::fs::File>,
    partial: &mut PartialPieces,
    order: &mut PieceOrderCache,
) -> Option<BanKind> {
    let mut st = match conns.remove(&conn_id) {
        Some(s) => s,
        None => return None,
    };
    st.inflight.remove(&(index, begin));
    if st.pipe_slow_start {
        st.pipe_target = st
            .pipe_target
            .saturating_add(1)
            .min(spec.tunables.peer_pipeline.max(1));
    }
    if !pmap.covers(index) {
        conns.insert(conn_id, st);
        let claimed = claimed_blocks(conns, partial);
        if let Some(st) = conns.get_mut(&conn_id) {
            issue_requests(
                conn_id,
                st,
                &claimed,
                pmap,
                &spec.tunables,
                done,
                partial,
                order,
            )
            .await;
        }
        return None;
    }
    st.cum_down += data.len() as u64;
    for other in conns.values_mut() {
        if let Some((len, _)) = other.inflight.remove(&(index, begin)) {
            let _ = other
                .peer_out
                .send(PeerOut::Send(peer::PeerMsg::Cancel {
                    index,
                    begin,
                    length: len,
                }))
                .await;
        }
    }

    if done.contains(&index) {
        conns.insert(conn_id, st);
        let claimed = claimed_blocks(conns, partial);
        if let Some(st) = conns.get_mut(&conn_id) {
            issue_requests(
                conn_id,
                st,
                &claimed,
                pmap,
                &spec.tunables,
                done,
                partial,
                order,
            )
            .await;
        }
        return None;
    }

    let assembled = {
        let entry = partial.entry(index).or_default();
        merge_block_entry(entry, begin, data);
        assemble_piece(entry, pmap, index)
    };

    if let Some(buf) = assembled {
        if verify_piece(&buf, &spec.meta, index) {
            if !write_piece_to_files(files, pmap, index, &buf).await {
                conns.insert(conn_id, st);
                return None;
            }
            done.insert(index);
            *downloaded += selected_bytes_of_piece(pmap, index);
            partial.remove(&index);
            for other in conns.values_mut() {
                let _ = other
                    .peer_out
                    .send(PeerOut::Send(peer::PeerMsg::Have(index)))
                    .await;
            }
        } else {
            partial.remove(&index);
            st.bad_pieces = st.bad_pieces.saturating_add(1);
            if st.bad_pieces >= BAD_PIECE_BAN_THRESHOLD {
                let kind = BanKind::BadPiece;
                conns.insert(conn_id, st);
                let claimed = claimed_blocks(conns, partial);
                if let Some(st) = conns.get_mut(&conn_id) {
                    issue_requests(
                        conn_id,
                        st,
                        &claimed,
                        pmap,
                        &spec.tunables,
                        done,
                        partial,
                        order,
                    )
                    .await;
                }
                return Some(kind);
            }
        }
    }
    conns.insert(conn_id, st);
    let claimed = claimed_blocks(conns, partial);
    if let Some(st) = conns.get_mut(&conn_id) {
        issue_requests(
            conn_id,
            st,
            &claimed,
            pmap,
            &spec.tunables,
            done,
            partial,
            order,
        )
        .await;
    }
    None
}

/// rel 已含 torrent name 首段（单文件 = name；多文件 = name/…，metainfo
/// 解析保证），落盘路径恒为 save_dir/rel——与任务详情展示的
/// target_path = save_dir/name 一致（bug28①：多文件不得再叠一层 name）。
pub(super) fn file_abs_path(save_dir: &str, rel: &str) -> String {
    format!("{save_dir}/{rel}")
}

/// 从盘上读一块 piece 并做 SHA-1 校验（启动重校验用）。
/// 独立成 async fn 以便在 select! 中与 Pause/Cancel 命令竞争，
/// 借用面只覆盖 files/pmap/meta，不与 done/partial 交叉。
pub(super) async fn verify_piece_from_disk(
    files: &HashMap<usize, tokio::fs::File>,
    pmap: &PieceMap,
    piece: u32,
    meta: &crate::metainfo::TorrentMeta,
) -> bool {
    matches!(
        read_piece_from_disk(files, pmap, piece).await,
        Ok(buf) if verify_piece(&buf, meta, piece)
    )
}

pub(super) async fn read_piece_from_disk(
    files: &HashMap<usize, tokio::fs::File>,
    pmap: &PieceMap,
    piece: u32,
) -> Result<Vec<u8>, BtError> {
    let plen = pmap.piece_len(piece) as usize;
    let mut buf = vec![0u8; plen];
    let mut any = false;
    for (fi, off_in_file, off_in_piece, len) in pmap.write_plan(piece) {
        if let Some(fh) = files.get(&fi) {
            use tokio::io::{AsyncReadExt, AsyncSeekExt, SeekFrom};
            let mut fh = fh
                .try_clone()
                .await
                .map_err(|e| BtError::Io(e.to_string()))?;
            fh.seek(SeekFrom::Start(off_in_file))
                .await
                .map_err(|e| BtError::Io(e.to_string()))?;
            fh.read_exact(&mut buf[off_in_piece as usize..(off_in_piece + len) as usize])
                .await
                .map_err(|e| BtError::Io(e.to_string()))?;
            any = true;
        }
    }
    if any {
        Ok(buf)
    } else {
        Err(BtError::Io("piece 无选中文件覆盖".into()))
    }
}

pub(super) fn save_bt_sidecar(path: &str, done: &HashSet<u32>) {
    let sc = crate::model::BtSidecar::build(done.iter().copied());
    let _ = sc.save(path);
}

pub(super) fn save_bt_sidecar_full(
    path: &str,
    done: &HashSet<u32>,
    partial: &PartialPieces,
    piece_layers: &std::collections::BTreeMap<[u8; 32], Vec<u8>>,
) {
    let pieces = partial
        .iter()
        .filter(|(p, _)| !done.contains(p))
        .map(|(piece, blocks)| crate::model::BtPartialPiece {
            piece: *piece,
            blocks: blocks
                .iter()
                .map(|(begin, data)| crate::model::BtPartialBlock::encode_block(*begin, data))
                .collect(),
        })
        .collect();
    let sc = crate::model::BtSidecar::build_full(done.iter().copied(), pieces)
        .with_piece_layers(piece_layers);
    let _ = sc.save(path);
}

pub(super) fn bitfield_bytes(done: &HashSet<u32>, num_pieces: u32) -> Vec<u8> {
    if num_pieces == 0 {
        return Vec::new();
    }
    let bytes = num_pieces.div_ceil(8) as usize;
    let mut v = vec![0u8; bytes];
    for &p in done {
        let (i, bit) = (p / 8, p % 8);
        if (i as usize) < bytes {
            v[i as usize] |= 0x80 >> bit;
        }
    }
    v
}

#[derive(Debug)]
pub(super) enum UploadSrc {
    File {
        path: String,
        off: u64,
        dst: usize,
        n: usize,
    },
    Zeros {
        #[allow(dead_code)]
        dst: usize,
        n: usize,
    },
}

pub(super) fn upload_read_plan(
    pmap: &PieceMap,
    save_dir: &str,
    piece: u32,
    begin: u32,
    len: usize,
) -> Option<Vec<UploadSrc>> {
    let plen = pmap.piece_len(piece) as usize;
    let begin = begin as usize;
    if begin + len > plen {
        return None;
    }
    let p_start = u64::from(piece) * u64::from(pmap.piece_length);
    let lo = p_start + begin as u64;
    let hi = lo + len as u64;
    let mut plan = Vec::new();
    for (fi, off_in_file, off_in_piece, seg_len) in pmap.write_plan(piece) {
        let seg_lo = p_start + off_in_piece;
        let seg_hi = seg_lo + seg_len;
        let o_lo = lo.max(seg_lo);
        let o_hi = hi.min(seg_hi);
        if o_lo >= o_hi {
            continue;
        }
        let dst = (o_lo - lo) as usize;
        let n = (o_hi - o_lo) as usize;
        let rel = &pmap.files.get(fi)?.path;
        plan.push(UploadSrc::File {
            path: file_abs_path(save_dir, rel),
            off: off_in_file + (o_lo - seg_lo),
            dst,
            n,
        });
    }
    for (s, l) in pmap.pad_only_spans(piece) {
        let seg_lo = p_start + s;
        let seg_hi = seg_lo + l;
        let o_lo = lo.max(seg_lo);
        let o_hi = hi.min(seg_hi);
        if o_lo >= o_hi {
            continue;
        }
        plan.push(UploadSrc::Zeros {
            dst: (o_lo - lo) as usize,
            n: (o_hi - o_lo) as usize,
        });
    }
    Some(plan)
}

pub(super) async fn read_upload_blocks(plan: Vec<UploadSrc>, len: usize) -> Option<Vec<u8>> {
    let mut buf = vec![0u8; len];
    let mut filled = 0usize;
    for src in plan {
        match src {
            UploadSrc::File { path, off, dst, n } => {
                let mut fh = tokio::fs::File::open(&path).await.ok()?;
                use tokio::io::{AsyncReadExt, AsyncSeekExt, SeekFrom};
                fh.seek(SeekFrom::Start(off)).await.ok()?;
                fh.read_exact(&mut buf[dst..dst + n]).await.ok()?;
                filled += n;
            }
            UploadSrc::Zeros { n, .. } => filled += n,
        }
    }
    if filled == len {
        Some(buf)
    } else {
        None
    }
}

pub(super) fn verify_piece(buf: &[u8], meta: &TorrentMeta, piece: u32) -> bool {
    meta.verify_piece(piece, buf)
}

pub(super) fn selected_bytes_of_piece(pmap: &PieceMap, piece: u32) -> u64 {
    pmap.write_plan(piece).iter().map(|(.., len)| *len).sum()
}

pub(super) fn partial_piece_list(partial: &PartialPieces, done: &HashSet<u32>) -> Vec<u32> {
    // 黄色集合：已收到部分块、尚未验完的 piece（引擎 partial 内存表）。
    let mut v: Vec<u32> = partial
        .keys()
        .filter(|p| !done.contains(p))
        .copied()
        .collect();
    v.sort_unstable();
    v
}

pub(super) fn inflight_piece_list(
    conns: &HashMap<usize, ConnStat>,
    done: &HashSet<u32>,
) -> Vec<u32> {
    // 蓝色集合：有在途请求的 piece（正在下载）。
    let mut set: HashSet<u32> = HashSet::new();
    for st in conns.values() {
        for (p, _) in st.inflight.keys() {
            if !done.contains(p) {
                set.insert(*p);
            }
        }
    }
    let mut v: Vec<u32> = set.into_iter().collect();
    v.sort_unstable();
    v
}

pub(super) fn uploaded_total(conns: &HashMap<usize, ConnStat>) -> u64 {
    conns.values().map(|s| s.cum_up).sum()
}

pub(super) fn all_selected_done(done: &HashSet<u32>, pmap: &PieceMap) -> bool {
    !pmap.covered_pieces().is_empty() && pmap.covered_pieces().iter().all(|p| done.contains(p))
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::super::tests::*;
    use super::*;
    use crate::model::BtFile;

    #[tokio::test]
    async fn prefill_done_from_disk_reads_selected_existing_spans_only() {
        let dir = crate::testutil::uniq_tmp_dir("ezr-bteng-prefill");
        let save_dir = dir.to_string_lossy().into_owned();
        std::fs::create_dir_all(format!("{save_dir}/mftor")).unwrap();
        std::fs::write(format!("{save_dir}/mftor/a.bin"), vec![1u8; 50]).unwrap();
        let files = vec![
            BtFile {
                path: "mftor/a.bin".into(),
                size: 50,
                selected: true,
            },
            BtFile {
                path: "mftor/b.bin".into(),
                size: 40,
                selected: true,
            },
        ];
        let pmap = PieceMap::new(&files, 16384);
        let mut old_selected = HashSet::new();
        old_selected.insert(0usize);
        let prefill = prefill_done_from_disk(&save_dir, &pmap, 0, &old_selected).await;
        assert_eq!(prefill.len(), 1, "非旧选中文件段不预填（回落整块重取）");
        assert_eq!(prefill.get(&0).unwrap().len(), 50, "已落盘段整段读出");
        assert_eq!(prefill.get(&0).unwrap()[0], 1, "预填字节来自盘上实况");

        // 预分配陷阱：新勾选文件的句柄预分配零文件（set_len）不可当作已落盘
        // 数据采信——即使文件存在且长度恰为 size，非旧选中段一律不预填。
        std::fs::write(format!("{save_dir}/mftor/b.bin"), vec![0u8; 40]).unwrap();
        let prefill2 = prefill_done_from_disk(&save_dir, &pmap, 0, &old_selected).await;
        assert_eq!(
            prefill2.len(),
            1,
            "预分配零文件存在也不得计入预填（fully_have 误判会永久 stall）"
        );
        let mut old_all = HashSet::new();
        old_all.insert(0usize);
        old_all.insert(1usize);
        let prefill3 = prefill_done_from_disk(&save_dir, &pmap, 0, &old_all).await;
        assert_eq!(prefill3.len(), 2, "旧选中且盘上有数据的段全部预填");
        assert_eq!(prefill3.get(&50).unwrap().len(), 40);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn block_covered_len_counts_partial_and_full_coverage() {
        let mut m = BTreeMap::new();
        m.insert(0u32, vec![1u8; 50]);
        assert_eq!(block_covered_len(&m, 0, 90), 50, "子块覆盖只计盘上段");
        m.insert(50u32, vec![2u8; 40]);
        assert_eq!(block_covered_len(&m, 0, 90), 90, "全覆盖判定");
        assert_eq!(block_covered_len(&m, 10, 60), 50);
        assert_eq!(block_covered_len(&m, 60, 90), 30);
        assert_eq!(block_covered_len(&m, 100, 130), 0, "块外区间计 0");
    }

    #[test]
    fn merge_block_entry_replaces_overlapping_prefill() {
        let mut m = BTreeMap::new();
        m.insert(0u32, vec![1u8; 50]);
        merge_block_entry(&mut m, 0, vec![9u8; 90]);
        assert_eq!(m.len(), 1, "整块重取替换盘上预填条目（无重叠残留）");
        assert_eq!(m.get(&0).unwrap().len(), 90);
        let mut m2 = BTreeMap::new();
        m2.insert(0u32, vec![1u8; 10]);
        merge_block_entry(&mut m2, 20, vec![2u8; 5]);
        assert_eq!(m2.len(), 2, "不相交条目共存");
        assert_eq!(m2.get(&20).unwrap()[0], 2);
    }

    #[tokio::test]
    async fn boundary_piece_claims_selected_segment_first() {
        let files = vec![
            BtFile {
                path: "a.bin".into(),
                size: 49152,
                selected: false,
            },
            BtFile {
                path: "b.bin".into(),
                size: 65536,
                selected: true,
            },
        ];
        let pmap = PieceMap::new(&files, 32768);
        let (tx, mut rx) = mpsc::channel(64);
        let mut st = new_conn_stat("127.0.0.9:7000".into());
        st.peer_out = tx;
        let tun = BtTunables {
            requests_per_piece: 1,
            ..Default::default()
        };
        let claimed = HashSet::new();
        let partial: PartialPieces = HashMap::new();
        let issued =
            request_blocks_of_piece(0, &mut st, &claimed, &pmap, &tun, &partial, 1, false, 64)
                .await;
        assert_eq!(issued, 1, "n=1 只申领一块");
        let mut begins = Vec::new();
        while let Ok(PeerOut::Send(peer::PeerMsg::Request { begin, .. })) = rx.try_recv() {
            begins.push(begin);
        }
        assert_eq!(
            begins,
            vec![16384],
            "边界 piece 选中段 [16384,32768) 必须先于未选中前缀 [0,16384) 申领"
        );
    }

    #[tokio::test]
    async fn upload_read_plan_multi_file_reads_only_requested_slice() {
        let files = vec![
            BtFile {
                path: "a.bin".into(),
                size: 100,
                selected: true,
            },
            BtFile {
                path: "b.bin".into(),
                size: 100,
                selected: true,
            },
        ];
        let pmap = PieceMap::new(&files, 64);
        let dir = crate::testutil::uniq_tmp_dir("ezr-bteng-rpr");
        let a: Vec<u8> = (0..100u32).map(|i| (i % 251) as u8).collect();
        let b: Vec<u8> = (100..200u32).map(|i| (i % 251) as u8).collect();
        std::fs::write(dir.join("a.bin"), &a).unwrap();
        std::fs::write(dir.join("b.bin"), &b).unwrap();
        let save_dir = dir.to_string_lossy().into_owned();
        let plan = upload_read_plan(&pmap, &save_dir, 1, 32, 32).expect("跨文件区间可出读盘计划");
        let out = read_upload_blocks(plan, 32).await.expect("跨文件区间可读");
        let mut expect = Vec::new();
        expect.extend_from_slice(&a[96..100]);
        expect.extend_from_slice(&b[0..28]);
        assert_eq!(out, expect, "仅读请求区间（piece1 全局 [96..128)）");
        assert!(
            upload_read_plan(&pmap, &save_dir, 1, 60, 8).is_none(),
            "越界区间拒绝"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn save_bt_sidecar_full_persists_done_and_partial_blocks() {
        let dir = crate::testutil::uniq_tmp_dir("ezr-btsc-full");
        let path = crate::model::sidecar_path_of(&dir.to_string_lossy(), "full.bin");
        let mut done = HashSet::new();
        done.insert(0);
        let mut partial: PartialPieces = HashMap::new();
        let mut blocks0 = BTreeMap::new();
        blocks0.insert(0u32, vec![0xAA; 16]);
        blocks0.insert(16384u32, vec![0xBB; 16]);
        partial.insert(1, blocks0);
        let mut blocks_done = BTreeMap::new();
        blocks_done.insert(0u32, vec![0xCC; 16]);
        partial.insert(0, blocks_done);
        save_bt_sidecar_full(&path, &done, &partial, &Default::default());
        let sc = crate::model::BtSidecar::load_full(&path).expect("sidecar 可读");
        assert_eq!(sc.done_pieces, vec![0]);
        assert_eq!(sc.partial_pieces.len(), 1, "done piece 的 partial 不导出");
        let p1 = &sc.partial_pieces[0];
        assert_eq!(p1.piece, 1);
        assert_eq!(
            p1.blocks.iter().map(|b| b.begin).collect::<Vec<_>>(),
            vec![0, 16384]
        );
        assert_eq!(p1.blocks[0].decode_data().unwrap(), vec![0xAA; 16]);
        assert_eq!(p1.blocks[1].decode_data().unwrap(), vec![0xBB; 16]);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn restore_sidecar_partial_writes_verified_and_filters_invalid() {
        let piece_len = 3 * REQUEST_BLOCK_LEN as usize;
        let data: Vec<u8> = (0..2 * piece_len).map(|i| (i % 211) as u8).collect();
        let dir = crate::testutil::uniq_tmp_dir("ezr-bt-restore");
        let save_dir = dir.to_string_lossy().into_owned();
        let meta = make_meta(&data, piece_len, "udp://127.0.0.1:1/announce");
        let files = vec![BtFile {
            path: "r.bin".into(),
            size: data.len() as u64,
            selected: true,
        }];
        let pmap = PieceMap::new(&files, piece_len as u32);
        let mut handles: HashMap<usize, tokio::fs::File> = HashMap::new();
        handles.insert(
            0,
            open_selected_file_handle(&save_dir, &files[0])
                .await
                .unwrap(),
        );

        let blk = |piece: u32, idx: usize| {
            crate::model::BtPartialBlock::encode_block(
                (idx * REQUEST_BLOCK_LEN as usize) as u32,
                &data[piece as usize * piece_len + idx * REQUEST_BLOCK_LEN as usize
                    ..(piece as usize + 1) * piece_len],
            )
        };
        let full0 = crate::model::BtPartialPiece {
            piece: 0,
            blocks: vec![blk(0, 0), blk(0, 1), blk(0, 2)],
        };
        let uncovered = crate::model::BtPartialPiece {
            piece: 9,
            blocks: vec![crate::model::BtPartialBlock::encode_block(0, &[1u8; 16])],
        };
        let misaligned = crate::model::BtPartialPiece {
            piece: 1,
            blocks: vec![crate::model::BtPartialBlock::encode_block(1, &[1u8; 16])],
        };
        let corrupt: crate::model::BtPartialPiece =
            serde_json::from_str(r#"{"piece":1,"blocks":[{"begin":16384,"data_b64":"!!!"}]}"#)
                .unwrap();
        let mut done = HashSet::new();
        done.insert(1);
        let mut partial = PartialPieces::new();
        let mut downloaded = 0u64;

        restore_sidecar_partial(
            &[full0, uncovered, misaligned, corrupt],
            &pmap,
            &meta,
            &mut handles,
            &mut done,
            &mut partial,
            &mut downloaded,
        )
        .await;

        assert!(done.contains(&0), "完整且校验通过 → 直接落盘转 done");
        assert_eq!(downloaded, selected_bytes_of_piece(&pmap, 0));
        assert!(partial.is_empty(), "无效条目全部滤除，不进入 partial");
        let buf = std::fs::read(format!("{save_dir}/r.bin")).unwrap();
        assert_eq!(&buf[..piece_len], &data[..piece_len], "piece 0 数据落盘");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn restore_sidecar_partial_keeps_incomplete_for_resume() {
        let piece_len = 3 * REQUEST_BLOCK_LEN as usize;
        let data: Vec<u8> = (0..piece_len).map(|i| (i % 223) as u8).collect();
        let dir = crate::testutil::uniq_tmp_dir("ezr-bt-restore-inc");
        let save_dir = dir.to_string_lossy().into_owned();
        let meta = make_meta(&data, piece_len, "udp://127.0.0.1:1/announce");
        let files = vec![BtFile {
            path: "i.bin".into(),
            size: data.len() as u64,
            selected: true,
        }];
        let pmap = PieceMap::new(&files, piece_len as u32);
        let mut handles: HashMap<usize, tokio::fs::File> = HashMap::new();
        handles.insert(
            0,
            open_selected_file_handle(&save_dir, &files[0])
                .await
                .unwrap(),
        );
        let entries = vec![crate::model::BtPartialPiece {
            piece: 0,
            blocks: vec![crate::model::BtPartialBlock::encode_block(
                0,
                &data[..REQUEST_BLOCK_LEN as usize],
            )],
        }];
        let mut done = HashSet::new();
        let mut partial = PartialPieces::new();
        let mut downloaded = 7u64;

        restore_sidecar_partial(
            &entries,
            &pmap,
            &meta,
            &mut handles,
            &mut done,
            &mut partial,
            &mut downloaded,
        )
        .await;

        assert!(done.is_empty(), "不完整 piece 不转 done");
        assert_eq!(downloaded, 7, "未校验字节不计入 downloaded");
        let blocks = partial.get(&0).expect("不完整 piece 留在 partial");
        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks.get(&0).unwrap(), &data[..REQUEST_BLOCK_LEN as usize]);
        let buf = std::fs::read(format!("{save_dir}/i.bin")).unwrap();
        assert_eq!(
            buf.len(),
            data.len(),
            "句柄打开即预分配全量（set_len 稀疏文件）"
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn file_abs_path_single_layer_for_multi_file() {
        // bug28①：rel 首段已含 torrent name（metainfo 解析保证：单文件 = name，
        // 多文件 = name/…），落盘路径 = save_dir/rel，不得再叠加任务名（旧实现
        // 多段 rel 拼成 save_dir/name/name/… 双层）。
        assert_eq!(file_abs_path("/a", "b"), "/a/b");
        assert_eq!(file_abs_path("/a", "b/sub/f.bin"), "/a/b/sub/f.bin");
        assert_eq!(file_abs_path("/a", "b/sub/dir/f.bin"), "/a/b/sub/dir/f.bin");
    }

    fn reconf_spec_conns(inflight: &[(u32, u32)], cum_down: u64) -> ConnStat {
        let (tx, _rx) = mpsc::channel::<PeerOut>(8);
        let mut st = new_conn_stat("127.0.0.9:1000".into());
        st.peer_out = tx;
        st.cum_down = cum_down;
        for (p, b) in inflight {
            st.inflight
                .insert((*p, *b), (16 * 1024, std::time::Instant::now()));
        }
        st
    }

    #[test]
    fn shed_excess_conns_prefers_uninflight_then_least_downloaded() {
        let mut conns = HashMap::new();
        conns.insert(1usize, reconf_spec_conns(&[(0, 0), (0, 16384)], 1000));
        conns.insert(2usize, reconf_spec_conns(&[], 5));
        conns.insert(3usize, reconf_spec_conns(&[(1, 0)], 50));
        let shed = shed_excess_conns(&conns, 1);
        assert_eq!(shed, vec![2usize, 3usize], "先收无在飞、再收累计下载最少");
        let shed = shed_excess_conns(&conns, 2);
        assert_eq!(shed, vec![2usize], "目标 2 只收一条");
        let shed = shed_excess_conns(&conns, 3);
        assert!(shed.is_empty(), "未超额不收");
    }

    #[test]
    fn cancel_inflight_not_covered_keeps_wanted_requests() {
        let files = vec![
            BtFile {
                path: "a.bin".into(),
                size: 200 * 1024,
                selected: true,
            },
            BtFile {
                path: "b.bin".into(),
                size: 200 * 1024,
                selected: false,
            },
        ];
        let pmap = PieceMap::new(&files, 128 * 1024);
        assert!(pmap.covers(0) && pmap.covers(1) && !pmap.covers(2) && !pmap.covers(3));
        let (tx, _rx) = mpsc::channel::<PeerOut>(8);
        let mut st = new_conn_stat("127.0.0.9:1000".into());
        st.peer_out = tx;
        for (p, b) in [(0u32, 0u32), (2u32, 0u32), (3u32, 16384u32)] {
            st.inflight
                .insert((p, b), (16 * 1024, std::time::Instant::now()));
        }
        let mut cancelled = Vec::new();
        cancel_inflight_not_covered(&mut st, &pmap, &mut cancelled);
        cancelled.sort_unstable();
        assert_eq!(
            cancelled,
            vec![(2u32, 0u32), (3u32, 16384u32)],
            "撤销集合 = 非覆盖 piece 的在飞请求（顺序不敏感）"
        );
        assert!(st.inflight.contains_key(&(0, 0)), "覆盖内请求保留");
    }

    #[test]
    fn recompute_downloaded_follows_new_selection() {
        let all = vec![
            BtFile {
                path: "a.bin".into(),
                size: 100,
                selected: true,
            },
            BtFile {
                path: "b.bin".into(),
                size: 100,
                selected: true,
            },
        ];
        let full = PieceMap::new(&all, 64);
        let done: HashSet<u32> = [0u32, 1, 2, 3].into();
        assert_eq!(
            recompute_downloaded(&done, &full),
            200,
            "全选：四块全完成 = 200"
        );
        let shrunk_files = vec![
            BtFile {
                path: "a.bin".into(),
                size: 100,
                selected: true,
            },
            BtFile {
                path: "b.bin".into(),
                size: 100,
                selected: false,
            },
        ];
        let shrunk = PieceMap::new(&shrunk_files, 64);
        assert_eq!(
            recompute_downloaded(&done, &shrunk),
            100,
            "取消勾选 b.bin：仅计入 a.bin 覆盖的字节（64+36，重算口径与完成计数同源）"
        );
    }

    #[test]
    fn gap112_pieceio_bitfield_bytes_boundary_table() {
        let mut done: HashSet<u32> = HashSet::new();
        done.insert(0);
        done.insert(1);
        done.insert(7);
        done.insert(8);
        assert_eq!(bitfield_bytes(&done, 16), vec![0xC1, 0x80]);
        assert!(bitfield_bytes(&HashSet::new(), 0).is_empty());
        let mut oob: HashSet<u32> = HashSet::new();
        oob.insert(99);
        assert_eq!(bitfield_bytes(&oob, 16), vec![0, 0]);
        assert_eq!(bitfield_bytes(&HashSet::new(), 9), vec![0, 0]);
    }

    #[test]
    fn gap112_pieceio_save_bt_sidecar_plain_roundtrip() {
        let dir = crate::testutil::uniq_tmp_dir("ezr-gap112-sc");
        let path = dir.join("t.ezr");
        let path_s = path.to_string_lossy().into_owned();
        let mut done: HashSet<u32> = HashSet::new();
        done.insert(1);
        done.insert(3);
        save_bt_sidecar(&path_s, &done);
        let sc = crate::model::BtSidecar::load_full(&path_s).expect("sidecar 可回读");
        let mut expect: Vec<u32> = vec![1, 3];
        expect.sort_unstable();
        assert_eq!(sc.done_pieces, expect);
        let empty: HashSet<u32> = HashSet::new();
        save_bt_sidecar(&path_s, &empty);
        let sc2 = crate::model::BtSidecar::load_full(&path_s).expect("空 sidecar 可回读");
        assert!(sc2.done_pieces.is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn gap112_pieceio_selected_bytes_of_piece_counts_selected_only() {
        let files_full = vec![BtFile {
            path: "a.bin".into(),
            size: 100,
            selected: true,
        }];
        let pmap = PieceMap::new(&files_full, 64);
        assert_eq!(selected_bytes_of_piece(&pmap, 0), 64);
        assert_eq!(selected_bytes_of_piece(&pmap, 1), 36);
        let files_mixed = vec![
            BtFile {
                path: "a.bin".into(),
                size: 64,
                selected: false,
            },
            BtFile {
                path: "b.bin".into(),
                size: 64,
                selected: true,
            },
        ];
        let pmap2 = PieceMap::new(&files_mixed, 64);
        assert_eq!(selected_bytes_of_piece(&pmap2, 0), 0);
        assert_eq!(selected_bytes_of_piece(&pmap2, 1), 64);
    }

    #[test]
    fn gap112_pieceio_partial_piece_list_excludes_done_and_sorts() {
        let mut partial: PartialPieces = HashMap::new();
        partial.insert(3, BTreeMap::new());
        partial.insert(1, BTreeMap::new());
        partial.insert(2, BTreeMap::new());
        let mut done: HashSet<u32> = HashSet::new();
        done.insert(2);
        assert_eq!(partial_piece_list(&partial, &done), vec![1, 3]);
        assert_eq!(partial_piece_list(&partial, &HashSet::new()), vec![1, 2, 3]);
    }

    #[test]
    fn gap112_pieceio_inflight_piece_list_dedup_filters_sorts() {
        let mut c1 = new_conn_stat("10.0.0.1:1".into());
        let mut c2 = new_conn_stat("10.0.0.2:1".into());
        let now = std::time::Instant::now();
        c1.inflight.insert((0, 0), (16, now));
        c1.inflight.insert((1, 0), (16, now));
        c2.inflight.insert((1, 0), (16, now));
        c2.inflight.insert((2, 0), (16, now));
        let mut conns: HashMap<usize, ConnStat> = HashMap::new();
        conns.insert(0, c1);
        conns.insert(1, c2);
        let mut done: HashSet<u32> = HashSet::new();
        done.insert(2);
        assert_eq!(inflight_piece_list(&conns, &done), vec![0, 1]);
        assert_eq!(inflight_piece_list(&conns, &HashSet::new()), vec![0, 1, 2]);
        assert_eq!(
            inflight_piece_list(&HashMap::new(), &done),
            Vec::<u32>::new()
        );
    }

    #[test]
    fn gap112_pieceio_uploaded_total_sums_all_conns() {
        let mut c1 = new_conn_stat("10.0.0.1:1".into());
        c1.cum_up = 5;
        let mut c2 = new_conn_stat("10.0.0.2:1".into());
        c2.cum_up = 7;
        let mut conns: HashMap<usize, ConnStat> = HashMap::new();
        conns.insert(0, c1);
        conns.insert(1, c2);
        assert_eq!(uploaded_total(&conns), 12);
        assert_eq!(uploaded_total(&HashMap::new()), 0);
    }

    #[test]
    fn gap112_pieceio_all_selected_done_requires_coverage_and_completion() {
        let files = vec![BtFile {
            path: "a.bin".into(),
            size: 128,
            selected: true,
        }];
        let pmap = PieceMap::new(&files, 64);
        let mut done: HashSet<u32> = HashSet::new();
        assert!(!all_selected_done(&done, &pmap));
        done.insert(0);
        assert!(!all_selected_done(&done, &pmap));
        done.insert(1);
        assert!(all_selected_done(&done, &pmap));
        let files_none = vec![BtFile {
            path: "a.bin".into(),
            size: 64,
            selected: false,
        }];
        let pmap_none = PieceMap::new(&files_none, 64);
        let mut done_all: HashSet<u32> = HashSet::new();
        done_all.insert(0);
        assert!(!all_selected_done(&done_all, &pmap_none));
    }

    #[test]
    fn gap112_pieceio_verify_piece_rejects_wrong_hash_and_out_of_range() {
        let data: Vec<u8> = (0..128u32).map(|i| (i % 251) as u8).collect();
        let meta = gap_meta(&data, 64);
        assert!(verify_piece(&data[0..64], &meta, 0));
        let mut bad = data[0..64].to_vec();
        bad[0] ^= 0xFF;
        assert!(!verify_piece(&bad, &meta, 0));
        assert!(!verify_piece(&data[64..128], &meta, 0));
        let n = meta.pieces.len() as u32;
        assert!(!verify_piece(&data[0..64], &meta, n));
    }

    #[tokio::test]
    async fn gap112_pieceio_read_verify_piece_from_disk_roundtrip() {
        let data: Vec<u8> = (0..128u32).map(|i| (i % 251) as u8).collect();
        let meta = gap_meta(&data, 64);
        let dir = crate::testutil::uniq_tmp_dir("ezr-gap112-disk");
        let file_path = dir.join("gap112.bin");
        std::fs::write(&file_path, &data).unwrap();
        let files = vec![BtFile {
            path: "gap112.bin".into(),
            size: 128,
            selected: true,
        }];
        let pmap = PieceMap::new(&files, 64);
        let fh = tokio::fs::File::open(&file_path).await.unwrap();
        let mut handles: HashMap<usize, tokio::fs::File> = HashMap::new();
        handles.insert(0, fh);
        let buf = read_piece_from_disk(&handles, &pmap, 0)
            .await
            .expect("选中覆盖的 piece 可读");
        assert_eq!(buf, data[0..64].to_vec());
        assert!(verify_piece_from_disk(&handles, &pmap, 0, &meta).await);
        std::fs::write(&file_path, vec![0u8; 128]).unwrap();
        assert!(
            !verify_piece_from_disk(&handles, &pmap, 0, &meta).await,
            "盘上数据损坏 → 校验失败"
        );
        let empty: HashMap<usize, tokio::fs::File> = HashMap::new();
        let err = read_piece_from_disk(&empty, &pmap, 0).await;
        assert!(err.is_err(), "无选中文件句柄 → 读盘失败");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn gap112_pieceio_claimed_blocks_merges_inflight_and_partial() {
        let mut c1 = new_conn_stat("10.0.0.1:1".into());
        let mut c2 = new_conn_stat("10.0.0.2:1".into());
        let now = std::time::Instant::now();
        c1.inflight.insert((0, 0), (16, now));
        c1.inflight.insert((1, 0), (16, now));
        c2.inflight.insert((2, 0), (16, now));
        let mut conns: HashMap<usize, ConnStat> = HashMap::new();
        conns.insert(0, c1);
        conns.insert(1, c2);
        let mut partial: PartialPieces = HashMap::new();
        let mut blocks = BTreeMap::new();
        blocks.insert(100u32, vec![9u8]);
        partial.insert(5, blocks);
        let claimed = claimed_blocks(&conns, &partial);
        assert!(claimed.contains(&(0, 0)));
        assert!(claimed.contains(&(1, 0)));
        assert!(claimed.contains(&(2, 0)));
        assert!(claimed.contains(&(5, 100)));
        assert_eq!(claimed.len(), 4);
    }

    #[tokio::test]
    async fn gap112_pieceio_write_piece_to_files_roundtrip_multi_file() {
        let data: Vec<u8> = (0..128u32).map(|i| (i % 251) as u8).collect();
        let files = vec![
            BtFile {
                path: "a.bin".into(),
                size: 64,
                selected: true,
            },
            BtFile {
                path: "b.bin".into(),
                size: 64,
                selected: true,
            },
        ];
        let pmap = PieceMap::new(&files, 64);
        let dir = crate::testutil::uniq_tmp_dir("ezr-gap112-wp");
        let mut handles: HashMap<usize, tokio::fs::File> = HashMap::new();
        for (fi, f) in files.iter().enumerate() {
            let fh = open_selected_file_handle(&dir.to_string_lossy(), f)
                .await
                .expect("句柄可开");
            handles.insert(fi, fh);
        }
        assert!(write_piece_to_files(&mut handles, &pmap, 0, &data[0..64]).await);
        assert!(write_piece_to_files(&mut handles, &pmap, 1, &data[64..128]).await);
        assert_eq!(
            std::fs::read(dir.join("a.bin")).unwrap(),
            data[0..64].to_vec()
        );
        assert_eq!(
            std::fs::read(dir.join("b.bin")).unwrap(),
            data[64..128].to_vec()
        );
        let mut empty: HashMap<usize, tokio::fs::File> = HashMap::new();
        assert!(
            write_piece_to_files(&mut empty, &pmap, 0, &data[0..64]).await,
            "无句柄面为空操作返回真"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    async fn gap112_pieceio_open_selected_file_handle_creates_parents_sets_len() {
        let dir = crate::testutil::uniq_tmp_dir("ezr-gap112-open");
        let f = BtFile {
            path: "sub/dir/gap112.bin".into(),
            size: 77,
            selected: true,
        };
        let fh = open_selected_file_handle(&dir.to_string_lossy(), &f)
            .await
            .expect("父目录自动创建后句柄可开");
        assert_eq!(fh.metadata().await.unwrap().len(), 77);
        assert!(dir.join("sub/dir/gap112.bin").exists(), "父目录已创建");
        drop(fh);
        let f0 = BtFile {
            path: "zero.bin".into(),
            size: 0,
            selected: true,
        };
        let fh0 = open_selected_file_handle(&dir.to_string_lossy(), &f0)
            .await
            .expect("零尺寸句柄可开");
        assert_eq!(fh0.metadata().await.unwrap().len(), 0);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn gap112_pieceio_recompute_downloaded_sums_selected_bytes() {
        let files = vec![BtFile {
            path: "a.bin".into(),
            size: 128,
            selected: true,
        }];
        let pmap = PieceMap::new(&files, 64);
        let mut done: HashSet<u32> = HashSet::new();
        assert_eq!(recompute_downloaded(&done, &pmap), 0);
        done.insert(0);
        done.insert(1);
        assert_eq!(recompute_downloaded(&done, &pmap), 128);
    }

    #[test]
    fn partial_selected_bytes_counts_selected_overlap_only() {
        let files = vec![
            BtFile {
                path: "f0.bin".into(),
                size: 100,
                selected: false,
            },
            BtFile {
                path: "f1.bin".into(),
                size: 150,
                selected: true,
            },
            BtFile {
                path: "f2.bin".into(),
                size: 50,
                selected: true,
            },
        ];
        let pmap = PieceMap::new(&files, 100);
        assert_eq!(pmap.selected_total(), 200);
        let mut partial: PartialPieces = HashMap::new();
        let mut b1 = BTreeMap::new();
        b1.insert(0u32, vec![0u8; 50]);
        b1.insert(50u32, vec![0u8; 50]);
        partial.insert(1, b1);
        assert_eq!(
            partial_selected_bytes(&pmap, &partial),
            100,
            "边界 piece 1 全部落入 f1 的选中范围"
        );
        let mut b2 = BTreeMap::new();
        b2.insert(0u32, vec![0u8; 60]);
        partial.insert(2, b2);
        assert_eq!(
            partial_selected_bytes(&pmap, &partial),
            160,
            "piece 2 块 [200,260)：f1 50 字节 + f2 10 字节"
        );
        let mut b0 = BTreeMap::new();
        b0.insert(0u32, vec![0u8; 100]);
        partial.insert(0, b0);
        assert_eq!(
            partial_selected_bytes(&pmap, &partial),
            160,
            "未选中文件的 piece 写计划为空，贡献 0"
        );
    }

    #[test]
    fn per_file_selected_bytes_splits_done_and_partial_by_file() {
        let files = vec![
            BtFile {
                path: "u.bin".into(),
                size: 100,
                selected: false,
            },
            BtFile {
                path: "s1.bin".into(),
                size: 150,
                selected: true,
            },
            BtFile {
                path: "s2.bin".into(),
                size: 50,
                selected: true,
            },
        ];
        let pmap = PieceMap::new(&files, 100);
        let mut done: HashSet<u32> = HashSet::new();
        let mut partial: PartialPieces = HashMap::new();
        assert_eq!(
            per_file_selected_bytes(&pmap, &done, &partial),
            vec![0, 0, 0],
            "无到手字节 → 全零向量"
        );
        done.insert(0);
        assert_eq!(
            per_file_selected_bytes(&pmap, &done, &partial),
            vec![0, 0, 0],
            "done piece 0 = 未选中文件段 → 贡献 0"
        );
        let mut b1 = BTreeMap::new();
        b1.insert(0u32, vec![0u8; 60]);
        partial.insert(1, b1);
        let v = per_file_selected_bytes(&pmap, &done, &partial);
        assert_eq!(v, vec![0, 60, 0], "partial piece 1 块 [100,160) 归 s1");
        assert_eq!(
            v.iter().sum::<u64>(),
            report_downloaded(recompute_downloaded(&done, &pmap), &pmap, &partial),
            "Σ 文件值 = report_downloaded（与列表进度条同源守恒）"
        );
        partial.remove(&1);
        done.insert(1);
        let mut b2 = BTreeMap::new();
        b2.insert(40u32, vec![0u8; 40]);
        partial.insert(2, b2);
        let v2 = per_file_selected_bytes(&pmap, &done, &partial);
        assert_eq!(
            v2,
            vec![0, 110, 30],
            "done piece 1 = s1 全 100；partial piece 2 块 [240,280) 跨界拆分：s1 10 + s2 30"
        );
        assert_eq!(
            v2.iter().sum::<u64>(),
            report_downloaded(recompute_downloaded(&done, &pmap), &pmap, &partial),
            "Σ 文件值 = report_downloaded 恒等"
        );
    }

    #[test]
    fn per_file_selected_bytes_single_selected_file_partial_prefix_excluded() {
        let files = vec![
            BtFile {
                path: "big.iso".into(),
                size: 200,
                selected: true,
            },
            BtFile {
                path: "rest.bin".into(),
                size: 100,
                selected: false,
            },
        ];
        let pmap = PieceMap::new(&files, 100);
        let mut partial: PartialPieces = HashMap::new();
        let mut b = BTreeMap::new();
        b.insert(0u32, vec![0u8; 40]);
        partial.insert(0, b);
        assert_eq!(
            per_file_selected_bytes(&pmap, &HashSet::new(), &partial),
            vec![40, 0],
            "单选中文件：piece 0 已收 40 块全部落选中文件——修改窗口文件进度应 40 而非 0"
        );
    }

    #[test]
    fn partial_selected_bytes_clamps_block_to_piece_len() {
        let files = vec![BtFile {
            path: "g.bin".into(),
            size: 50,
            selected: true,
        }];
        let pmap = PieceMap::new(&files, 100);
        let mut partial: PartialPieces = HashMap::new();
        let mut b = BTreeMap::new();
        b.insert(40u32, vec![0u8; 40]);
        partial.insert(0, b);
        assert_eq!(
            partial_selected_bytes(&pmap, &partial),
            10,
            "块越出尾片边界按片长钳制到 [40,50)"
        );
    }

    #[test]
    fn done_plus_partial_reaches_selected_total_when_all_bytes_received() {
        let files = vec![
            BtFile {
                path: "u.bin".into(),
                size: 50,
                selected: false,
            },
            BtFile {
                path: "s.bin".into(),
                size: 150,
                selected: true,
            },
        ];
        let pmap = PieceMap::new(&files, 100);
        let mut done: HashSet<u32> = HashSet::new();
        done.insert(0);
        let mut partial: PartialPieces = HashMap::new();
        let mut b = BTreeMap::new();
        b.insert(0u32, vec![0u8; 100]);
        partial.insert(1, b);
        let report = report_downloaded(recompute_downloaded(&done, &pmap), &pmap, &partial);
        assert_eq!(
            report, 150,
            "piece 0 已整片完成（f1 段 50）+ piece 1 部分收满 100"
        );
        assert_eq!(
            report,
            pmap.selected_total(),
            "全部字节到手时报告值收敛到选中总量"
        );
    }

    #[test]
    fn gap112_pieceio_bitfield_bytes_boundary_i_eq_bytes() {
        let mut done: HashSet<u32> = HashSet::new();
        done.insert(16);
        assert_eq!(bitfield_bytes(&done, 16), vec![0, 0]);
    }

    #[test]
    fn gap112_pieceio_save_bt_sidecar_full_filters_done_and_roundtrips() {
        let dir = crate::testutil::uniq_tmp_dir("ezr-gap112-scf");
        let path = dir.join("t.ezr");
        let path_s = path.to_string_lossy().into_owned();
        let mut done: HashSet<u32> = HashSet::new();
        done.insert(1);
        let mut partial: PartialPieces = HashMap::new();
        let mut b1 = BTreeMap::new();
        b1.insert(0u32, vec![1u8, 2, 3]);
        let mut b2 = BTreeMap::new();
        b2.insert(0u32, vec![4u8, 5, 6]);
        partial.insert(1, b1);
        partial.insert(2, b2);
        save_bt_sidecar_full(&path_s, &done, &partial, &Default::default());
        let sc = crate::model::BtSidecar::load_full(&path_s).expect("full sidecar 可回读");
        assert_eq!(sc.done_pieces, vec![1]);
        let pieces: Vec<u32> = sc.partial_pieces.iter().map(|p| p.piece).collect();
        assert_eq!(pieces, vec![2], "已完成 piece 的 partial 项被过滤");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    async fn gap112_pieceio_write_piece_to_files_readonly_handle_reports_false() {
        let data: Vec<u8> = (0..128u32).map(|i| (i % 251) as u8).collect();
        let files = vec![BtFile {
            path: "a.bin".into(),
            size: 128,
            selected: true,
        }];
        let pmap = PieceMap::new(&files, 64);
        let dir = crate::testutil::uniq_tmp_dir("ezr-gap112-ro");
        std::fs::write(dir.join("a.bin"), &data).unwrap();
        let fh = tokio::fs::File::open(dir.join("a.bin")).await.unwrap();
        let mut handles: HashMap<usize, tokio::fs::File> = HashMap::new();
        handles.insert(0, fh);
        assert!(
            !write_piece_to_files(&mut handles, &pmap, 0, &data[0..64]).await,
            "只读句柄写失败 → 返回 false"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    async fn gap112_pieceio_open_selected_file_handle_zero_size_preserves_existing() {
        let dir = crate::testutil::uniq_tmp_dir("ezr-gap112-open2");
        let abs = dir.join("pre.bin");
        std::fs::write(&abs, vec![7u8; 50]).unwrap();
        let f = BtFile {
            path: "pre.bin".into(),
            size: 0,
            selected: true,
        };
        let fh = open_selected_file_handle(&dir.to_string_lossy(), &f)
            .await
            .expect("句柄可开");
        assert_eq!(
            fh.metadata().await.unwrap().len(),
            50,
            "size=0 不得截断既有文件"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
    #[tokio::test]
    async fn suspended_order_cache_blocks_request_issue() {
        let files = vec![BtFile {
            path: "a.bin".into(),
            size: 16 * 1024,
            selected: true,
        }];
        let pmap = PieceMap::new(&files, 16 * 1024);
        let mut st = new_conn_stat("10.0.0.9:1".into());
        st.peer_choking = false;
        st.has.insert(0);
        let (tx, mut rx) = mpsc::channel(4);
        st.peer_out = tx;
        let claimed = HashSet::new();
        let done = HashSet::new();
        let partial: PartialPieces = HashMap::new();
        let mut order = PieceOrderCache::new();
        order.suspended = true;
        issue_requests(
            1,
            &mut st,
            &claimed,
            &pmap,
            &BtTunables::default(),
            &done,
            &partial,
            &mut order,
        )
        .await;
        let got = tokio::time::timeout(std::time::Duration::from_millis(300), rx.recv()).await;
        assert!(
            got.is_err() || got.ok().flatten().is_none(),
            "suspended 期间不得发出任何请求"
        );
        order.suspended = false;
        order.peer_gained(0);
        order.rebuild(&pmap);
        issue_requests(
            1,
            &mut st,
            &claimed,
            &pmap,
            &BtTunables::default(),
            &done,
            &partial,
            &mut order,
        )
        .await;
        let got = tokio::time::timeout(std::time::Duration::from_millis(300), rx.recv()).await;
        assert!(
            matches!(
                got,
                Ok(Some(PeerOut::Send(peer::PeerMsg::Request { index: 0, .. })))
            ),
            "解除后恢复请求，实际 {got:?}"
        );
    }

    async fn collect_requests(rx: &mut mpsc::Receiver<PeerOut>, budget: usize) -> Vec<(u32, u32)> {
        let mut out = Vec::new();
        for _ in 0..budget {
            let got = tokio::time::timeout(std::time::Duration::from_millis(200), rx.recv()).await;
            match got {
                Ok(Some(PeerOut::Send(peer::PeerMsg::Request { index, begin, .. }))) => {
                    out.push((index, begin))
                }
                Ok(Some(_)) => continue,
                _ => break,
            }
        }
        out
    }

    #[tokio::test]
    async fn choked_with_allowed_fast_issues_requests_masked_to_allowed_set() {
        let files = vec![BtFile {
            path: "a.bin".into(),
            size: 4 * 16 * 1024,
            selected: true,
        }];
        let pmap = PieceMap::new(&files, 16 * 1024);
        let mut st = new_conn_stat("10.0.0.9:1".into());
        st.fast = true;
        st.allowed_fast.insert(0);
        st.allowed_fast.insert(1);
        for p in 0..4u32 {
            st.has.insert(p);
        }
        let (tx, mut rx) = mpsc::channel(64);
        st.peer_out = tx;
        let claimed = HashSet::new();
        let done = HashSet::new();
        let partial: PartialPieces = HashMap::new();
        let mut order = PieceOrderCache::new();
        for p in 0..4u32 {
            order.peer_gained(p);
        }
        issue_requests(
            1,
            &mut st,
            &claimed,
            &pmap,
            &BtTunables::default(),
            &done,
            &partial,
            &mut order,
        )
        .await;
        let reqs = collect_requests(&mut rx, 64).await;
        assert!(
            !reqs.is_empty(),
            "被 choke 且 allowed fast 集非空 → 仍应发 request（lt torrent.cpp L5298 锚）"
        );
        let bad: Vec<&(u32, u32)> = reqs
            .iter()
            .filter(|(p, _)| !st.allowed_fast.contains(p))
            .collect();
        assert!(
            bad.is_empty(),
            "choke 期拣选必须限于 allowed fast 集（fast_mask），越界 {bad:?}"
        );
        let allowed_pieces: HashSet<u32> = reqs.iter().map(|(p, _)| *p).collect();
        assert!(
            !allowed_pieces.is_empty(),
            "choke 期至少应申领一个 allowed fast piece"
        );
        st.peer_choking = false;
        issue_requests(
            1,
            &mut st,
            &claimed,
            &pmap,
            &BtTunables::default(),
            &done,
            &partial,
            &mut order,
        )
        .await;
        let more = collect_requests(&mut rx, 64).await;
        assert!(
            more.iter().any(|(p, _)| !st.allowed_fast.contains(p)),
            "unchoke 后恢复常规拣选（非 allowed fast piece 也应被申领），实际 {more:?}"
        );
    }

    #[tokio::test]
    async fn choked_without_allowed_fast_stays_silent() {
        let files = vec![BtFile {
            path: "a.bin".into(),
            size: 4 * 16 * 1024,
            selected: true,
        }];
        let pmap = PieceMap::new(&files, 16 * 1024);
        let mut st = new_conn_stat("10.0.0.9:2".into());
        st.fast = true;
        for p in 0..4u32 {
            st.has.insert(p);
        }
        let (tx, mut rx) = mpsc::channel(64);
        st.peer_out = tx;
        let claimed = HashSet::new();
        let done = HashSet::new();
        let partial: PartialPieces = HashMap::new();
        let mut order = PieceOrderCache::new();
        for p in 0..4u32 {
            order.peer_gained(p);
        }
        issue_requests(
            1,
            &mut st,
            &claimed,
            &pmap,
            &BtTunables::default(),
            &done,
            &partial,
            &mut order,
        )
        .await;
        let reqs = collect_requests(&mut rx, 8).await;
        assert!(
            reqs.is_empty(),
            "choked ∧ allowed fast 集空 → 零请求（torrent.cpp peer_is_interesting 短路锚），实际 {reqs:?}"
        );
    }

    #[tokio::test]
    async fn choked_non_fast_conn_ignores_allowed_fast_set() {
        let files = vec![BtFile {
            path: "a.bin".into(),
            size: 4 * 16 * 1024,
            selected: true,
        }];
        let pmap = PieceMap::new(&files, 16 * 1024);
        let mut st = new_conn_stat("10.0.0.9:3".into());
        st.allowed_fast.insert(0);
        for p in 0..4u32 {
            st.has.insert(p);
        }
        let (tx, mut rx) = mpsc::channel(64);
        st.peer_out = tx;
        let claimed = HashSet::new();
        let done = HashSet::new();
        let partial: PartialPieces = HashMap::new();
        let mut order = PieceOrderCache::new();
        for p in 0..4u32 {
            order.peer_gained(p);
        }
        issue_requests(
            1,
            &mut st,
            &claimed,
            &pmap,
            &BtTunables::default(),
            &done,
            &partial,
            &mut order,
        )
        .await;
        let reqs = collect_requests(&mut rx, 8).await;
        assert!(
            reqs.is_empty(),
            "非 fast 对端 choke 期不适用 allowed fast 语义（fast 关闭全部 fast 行为，D130⑧），实际 {reqs:?}"
        );
    }
    fn pad_meta() -> (TorrentMeta, Vec<BtFile>, Vec<u8>) {
        let d1: Vec<u8> = (0..40_000u32).map(|i| (i % 191) as u8).collect();
        let d2: Vec<u8> = (0..30_000u32).map(|i| (i % 223) as u8).collect();
        let input = crate::mktorrent::MktInput {
            name: "ptor".into(),
            version: crate::metainfo::MetaVersion::V1,
            piece_len: 64 * 1024,
            announce: Some("udp://127.0.0.1:1/ann".into()),
            announce_list: vec![],
            private: false,
            optimize_alignment: true,
            files: vec![
                crate::mktorrent::MktFile {
                    rel: "a.bin".into(),
                    data: d1.clone(),
                },
                crate::mktorrent::MktFile {
                    rel: "b.bin".into(),
                    data: d2.clone(),
                },
            ],
        };
        let out = crate::mktorrent::build(&input).unwrap();
        let meta = out.meta;
        let files: Vec<BtFile> = meta
            .files
            .iter()
            .map(|f| BtFile {
                path: f.path.clone(),
                size: f.length,
                selected: !f.is_pad_file(),
            })
            .collect();
        let mut stream = Vec::new();
        for f in &meta.files {
            if f.is_pad_file() {
                stream.resize(stream.len() + f.length as usize, 0u8);
            } else if f.path.ends_with("a.bin") {
                stream.extend_from_slice(&d1);
            } else {
                stream.extend_from_slice(&d2);
            }
        }
        (meta, files, stream)
    }

    #[test]
    fn bep47_pad_only_blocks_skipped_in_claim() {
        let (meta, files, _stream) = pad_meta();
        let pmap = PieceMap::for_meta(&files, &meta);
        assert_eq!(pmap.num_pieces(), 2, "95536B / 64KiB = 2 piece");
        let pad_file_idx = files.iter().position(|f| f.is_pad_file()).unwrap();
        assert_eq!(files[pad_file_idx].path, "ptor/.pad/25536");
        assert_eq!(files[pad_file_idx].size, 25_536);
        let begins = claim_visit_begins(&pmap, 0, pmap.piece_len(0) as usize);
        assert_eq!(
            begins,
            vec![0, 16_384, 32_768],
            "piece 0 = a[0..40000)+pad[40000..65536)：块 [49152,65536) 全在 pad → 不申领"
        );
        assert!(
            pmap.pad_only_pieces().is_empty(),
            "pad < piece_len ⇒ 无 pad-only piece（防畸形形态保留）"
        );
    }

    #[tokio::test]
    async fn bep47_assembly_zero_fills_pad_and_download_without_pad_disk() {
        let (meta, files, stream) = pad_meta();
        let pmap = PieceMap::for_meta(&files, &meta);
        let dir = crate::testutil::uniq_tmp_dir("ezr-bep47-assemble");
        let save_dir = dir.to_string_lossy().into_owned();
        let mut handles: HashMap<usize, tokio::fs::File> = HashMap::new();
        for (i, f) in files.iter().enumerate() {
            if f.selected {
                handles.insert(i, open_selected_file_handle(&save_dir, f).await.unwrap());
            }
        }
        let piece0 = &stream[0..64 * 1024];
        assert!(verify_piece(piece0, &meta, 0));
        assert!(
            write_piece_to_files(&mut handles, &pmap, 0, piece0).await,
            "pad 段无句柄 → write_plan 跳过，写盘成功"
        );
        let piece1 = &stream[64 * 1024..];
        assert!(verify_piece(piece1, &meta, 1));
        assert!(write_piece_to_files(&mut handles, &pmap, 1, piece1).await);
        let a = std::fs::read(format!("{save_dir}/ptor/a.bin")).unwrap();
        let b = std::fs::read(format!("{save_dir}/ptor/b.bin")).unwrap();
        assert_eq!(a, &stream[0..40_000], "a.bin 落盘内容");
        assert_eq!(b, &stream[65_536..], "b.bin 落盘内容");
        assert!(
            !std::path::Path::new(&format!("{save_dir}/ptor/.pad/25536")).exists(),
            "pad 文件不落盘"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn bep47_write_plan_excludes_pad_files_and_selected_total_counts_real_only() {
        let (meta, files, _stream) = pad_meta();
        let pmap = PieceMap::for_meta(&files, &meta);
        assert_eq!(pmap.selected_total(), 70_000, "selected 总量不含 pad 字节");
        assert_eq!(
            selected_bytes_of_piece(&pmap, 0),
            40_000,
            "piece 0 选中字节 = a.bin 段（pad 不计入 downloaded 口径）"
        );
        assert_eq!(selected_bytes_of_piece(&pmap, 1), 30_000);
        let plan0 = pmap.write_plan(0);
        assert!(plan0.iter().all(|&(fi, ..)| !pmap.is_pad_file(fi)));
    }

    #[tokio::test]
    async fn bep47_upload_serves_pad_ranges_as_zeros_without_disk() {
        let (meta, files, stream) = pad_meta();
        let pmap = PieceMap::for_meta(&files, &meta);
        let dir = crate::testutil::uniq_tmp_dir("ezr-bep47-upload");
        let save_dir = dir.to_string_lossy().into_owned();
        for f in files.iter().filter(|f| f.selected) {
            let body = if f.path.ends_with("a.bin") {
                &stream[0..40_000]
            } else {
                &stream[65_536..]
            };
            let abs = file_abs_path(&save_dir, &f.path);
            std::fs::create_dir_all(std::path::Path::new(&abs).parent().unwrap()).unwrap();
            std::fs::write(&abs, body).unwrap();
        }
        let plan =
            upload_read_plan(&pmap, &save_dir, 0, 49_152, 16_384).expect("pad 区间可出读盘计划");
        let zeros_only = matches!(&plan[..], [UploadSrc::Zeros { dst: 0, n: 16_384 }]);
        assert!(zeros_only, "pad-only 块上传计划 = 纯零段，实际 {plan:?}");
        let out = read_upload_blocks(plan, 16_384).await.unwrap();
        assert!(out.iter().all(|&b| b == 0), "pad 区间上传恒为零");
        let plan2 =
            upload_read_plan(&pmap, &save_dir, 0, 32_768, 32_768).expect("混合区间可出计划");
        let mut expect = vec![0u8; 32_768];
        expect[..7_232].copy_from_slice(&stream[32_768..40_000]);
        let got = read_upload_blocks(plan2, 32_768).await.unwrap();
        assert_eq!(got, expect, "混合块 = a 尾 7232 实字节 + pad 25536 零");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn bep47_endgame_skips_pad_only_blocks() {
        let (meta, files, _stream) = pad_meta();
        let pmap = PieceMap::for_meta(&files, &meta);
        let mut claimed: HashSet<(u32, u32)> = HashSet::new();
        for b in [0u32, 16_384, 32_768] {
            claimed.insert((0, b));
        }
        claimed.insert((1, 0));
        claimed.insert((1, 16_384));
        assert!(
            endgame_active(&claimed, &pmap, &HashSet::new()),
            "两 piece 实块全部在飞、pad-only 块永不申领 → endgame 不被 pad 卡死"
        );
    }
}
