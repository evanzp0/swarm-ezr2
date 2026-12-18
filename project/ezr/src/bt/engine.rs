use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use libtorrent::alert::Alert;
use libtorrent::torrent::{TorrentState, TorrentStatus};
#[cfg(test)]
use libtorrent::torrent_info::TorrentMeta;
#[cfg(test)]
use sha1::{Digest, Sha1};
use tokio::sync::{mpsc, OnceCell};

use crate::bt::qbt::session::{
    LoadTorrentParams, Session as QbtSession, SessionSettings, TorrentHandle,
};
use crate::engine::supervisor::{BtSpec, BtTunables};
use crate::engine::{EngineShared, Evt};
use crate::model::FailKind;

type Subs = Arc<Mutex<HashMap<[u8; 20], Vec<mpsc::Sender<Alert>>>>>;

struct GlobalBt {
    session: QbtSession,
    subs: Subs,
}

static GLOBAL: OnceCell<GlobalBt> = OnceCell::const_new();
static SHARED_TUNABLES: OnceLock<BtTunables> = OnceLock::new();

#[cfg(test)]
pub fn make_meta(data: &[u8], piece_len: usize, tracker: &str) -> TorrentMeta {
    let mut pieces = Vec::new();
    for chunk in data.chunks(piece_len) {
        let mut h = Sha1::new();
        h.update(chunk);
        pieces.extend_from_slice(&h.finalize());
    }
    let mut info = libtorrent::bencode::Entry::Dict(Vec::new());
    info.insert("length", libtorrent::bencode::Entry::Int(data.len() as i64));
    info.insert("name", libtorrent::bencode::Entry::str("e2e.bin"));
    info.insert(
        "piece length",
        libtorrent::bencode::Entry::Int(piece_len as i64),
    );
    info.insert("pieces", libtorrent::bencode::Entry::Str(pieces));
    let mut root = libtorrent::bencode::Entry::Dict(Vec::new());
    root.insert("announce", libtorrent::bencode::Entry::str(tracker));
    root.insert("info", info);
    TorrentMeta::parse(&libtorrent::bencode::encode(&root)).unwrap()
}

pub(crate) fn tunables_to_lt(
    tun: &BtTunables,
    concurrency: usize,
    routers: Vec<String>,
) -> libtorrent::torrent::Tunables {
    libtorrent::torrent::Tunables {
        peer_pipeline: tun.requests_per_piece.max(1).min(8),
        upload_slots: tun.upload_slots.max(1),
        max_connections: concurrency.max(1),
        connect_timeout: Duration::from_secs(tun.connect_timeout_secs.max(1)),
        handshake_timeout: Duration::from_secs(tun.handshake_timeout_secs.max(1)),
        request_timeout: Duration::from_secs(tun.request_timeout_secs.max(1)),
        tracker_numwant: tun.tracker_numwant as i32,
        rechoke_interval: Duration::from_secs(tun.rechoke_interval_secs.max(1)),
        tracker_backoff_start: Duration::from_secs(tun.tracker_backoff_start_secs.max(1)),
        tracker_backoff_cap: Duration::from_secs(tun.tracker_backoff_cap_secs.max(1)),
        use_dht: tun.use_dht,
        use_pex: tun.use_pex,
        use_lsd: tun.use_lsd,
        dht_routers: routers,
    }
}

fn priority_of_files(spec: &BtSpec) -> Vec<bool> {
    let selected: Vec<bool> = spec.files.iter().map(|f| f.selected).collect();
    if selected.is_empty() {
        vec![true; spec.meta.files.len()]
    } else {
        selected
    }
}

async fn ensure_global(spec: &BtSpec, shared: &Arc<EngineShared>) -> &'static GlobalBt {
    SHARED_TUNABLES.get_or_init(|| spec.tunables.clone());
    GLOBAL
        .get_or_init(|| async {
            let tunables = tunables_to_lt(
                &spec.tunables,
                24,
                shared
                    .dht
                    .as_ref()
                    .map(|d| d.routers().to_vec())
                    .unwrap_or_default(),
            );
            let listener = shared.bt_listener_std_clone().map(std::sync::Arc::new);
            let (alert_tx, mut alert_rx) = mpsc::channel::<Alert>(1024);
            let resume_root = crate::model::config::ezr_dir()
                .map(|d| d.join("BT_backup").to_string_lossy().into_owned())
                .unwrap_or_else(|| "BT_backup".into());
            let settings = SessionSettings {
                resume_root,
                tunables,
                listener,
                ip_filter: Some(shared.bt_ip_filter.clone()),
            };
            let session = QbtSession::start(settings, alert_tx)
                .await
                .expect("全局 BT 会话启动失败");
            let subs: Subs = Arc::new(Mutex::new(HashMap::new()));
            let dispatch_subs = subs.clone();
            let dispatch_shared = shared.clone();
            tokio::spawn(async move {
                while let Some(alert) = alert_rx.recv().await {
                    if let Some((ip, reason)) = alert.banned_peer() {
                        dispatch_shared.blacklist_add_with(ip, &reason);
                    }
                    let Some(infohash) = alert.infohash() else {
                        continue;
                    };
                    let targets: Vec<mpsc::Sender<Alert>> = {
                        let guard = dispatch_subs.lock().unwrap();
                        guard.get(&infohash).cloned().unwrap_or_default()
                    };
                    for target in targets {
                        let _ = target.send(alert.clone()).await;
                    }
                }
            });
            GlobalBt { session, subs }
        })
        .await
}

pub async fn run(
    spec: BtSpec,
    shared: Arc<EngineShared>,
    mut rx: mpsc::Receiver<crate::bt::BtTaskCmd>,
    evt_tx: mpsc::Sender<Evt>,
) {
    let global = ensure_global(&spec, &shared).await;
    let infohash = spec.meta.infohash;
    let params = LoadTorrentParams {
        meta: Some(spec.meta.clone()),
        infohash: Some(infohash),
        name: Some(spec.name.clone()),
        save_path: spec.save_dir.clone(),
        trackers: spec.trackers.clone(),
        file_priorities: priority_of_files(&spec),
        sequential: spec.sequential,
        super_seeding: spec.super_seeding,
        recheck_all: spec.recheck_all,
        trusted_pieces: spec.trusted_done.clone(),
        upload_paused: spec.upload_paused,
        max_download_speed: spec.max_download_speed,
        max_upload_speed: spec.max_upload_speed,
    };
    let (alert_tx, mut alert_rx) = mpsc::channel::<Alert>(256);
    {
        let mut guard = global.subs.lock().unwrap();
        guard.entry(infohash).or_default().push(alert_tx);
    }
    let handle = global
        .session
        .add_torrent(params)
        .await
        .expect("添加种子失败");
    let mut ticker = tokio::time::interval(Duration::from_millis(500));
    let mut conn_ticker = tokio::time::interval(Duration::from_secs(1));
    let mut tracker_ticker = tokio::time::interval(Duration::from_secs(2));
    let exit = run_inner(
        spec,
        &handle,
        global,
        &mut rx,
        &evt_tx,
        &mut alert_rx,
        &mut ticker,
        &mut conn_ticker,
        &mut tracker_ticker,
    )
    .await;
    {
        let mut guard = global.subs.lock().unwrap();
        if let Some(list) = guard.get_mut(&infohash) {
            list.retain(|tx| !tx.is_closed());
        }
    }
    if exit {
        let _ = global.session.remove_torrent(infohash, true).await;
    }
}

#[allow(clippy::too_many_arguments)]
async fn run_inner(
    spec: BtSpec,
    handle: &TorrentHandle,
    global: &GlobalBt,
    rx: &mut mpsc::Receiver<crate::bt::BtTaskCmd>,
    evt_tx: &mpsc::Sender<Evt>,
    alert_rx: &mut mpsc::Receiver<Alert>,
    ticker: &mut tokio::time::Interval,
    conn_ticker: &mut tokio::time::Interval,
    tracker_ticker: &mut tokio::time::Interval,
) -> bool {
    let _ = global;
    let mut last_progress: Option<(u64, u64)> = None;
    loop {
        tokio::select! {
            cmd = rx.recv() => {
                match cmd {
                    Some(crate::bt::BtTaskCmd::Pause) => {
                        handle.pause().await;
                    }
                    Some(crate::bt::BtTaskCmd::Cancel) => {
                        handle.cancel().await;
                        return true;
                    }
                    Some(crate::bt::BtTaskCmd::StopSeed) => {
                        handle.stop_seed().await;
                        return true;
                    }
                    Some(crate::bt::BtTaskCmd::Disconnect(id)) => {
                        handle.disconnect_peer(id).await;
                    }
                    Some(crate::bt::BtTaskCmd::UpdateTrackers(trackers)) => {
                        handle.update_trackers(trackers).await;
                    }
                    Some(crate::bt::BtTaskCmd::SeedPeers(peers)) => {
                        handle.inject_seed_peers(peers).await;
                    }
                    Some(crate::bt::BtTaskCmd::SetSuperSeeding(on)) => {
                        handle.set_super_seeding(on).await;
                    }
                    Some(crate::bt::BtTaskCmd::Reconfigure {
                        concurrency,
                        files,
                        proxy_endpoint,
                        max_download_speed,
                        max_upload_speed,
                        sequential,
                    }) => {
                        let _ = proxy_endpoint;
                        let selected: Vec<bool> = files.iter().map(|f| f.selected).collect();
                        handle
                            .reconfigure(
                                concurrency,
                                selected,
                                max_download_speed,
                                max_upload_speed,
                                sequential,
                            )
                            .await;
                    }
                    None => {
                        return true;
                    }
                }
            }
            alert = alert_rx.recv() => {
                match alert {
                    Some(alert) => {
                        if let Some(evt) = alert_to_evt(alert, handle, spec.id, evt_tx).await {
                            let _ = evt_tx.send(evt).await;
                        }
                    }
                    None => return true,
                }
            }
            _ = ticker.tick() => {
                let Some(status) = handle.status().await else {
                    continue;
                };
                if let Some(evt) = progress_evt(spec.id, &status, &mut last_progress) {
                    let _ = evt_tx.send(evt).await;
                }
                if status.state == TorrentState::Stopped {
                    let _ = evt_tx.send(stopped_evt(spec.id, &status)).await;
                    return true;
                }
            }
            _ = conn_ticker.tick() => {
                let Some(status) = handle.status().await else {
                    continue;
                };
                let conns: Vec<crate::engine::BtConnView> = status
                    .conns
                    .iter()
                    .map(|c| crate::engine::BtConnView {
                        id: c.id,
                        addr: c.addr.clone(),
                        protocol: "TCP".into(),
                        down_speed: c.down_speed,
                        cum_down: c.cum_down,
                        up_speed: c.up_speed,
                        cum_up: c.cum_up,
                        client: c.client.clone(),
                        seeder: c.seeder,
                        flags: c.flags.clone(),
                        relevance: c.relevance,
                    })
                    .collect();
                let _ = evt_tx
                    .send(Evt::BtConns {
                        id: spec.id,
                        conns,
                        availability: status.availability,
                    })
                    .await;
            }
            _ = tracker_ticker.tick() => {
                let Some(status) = handle.status().await else {
                    continue;
                };
                for tracker in &status.trackers {
                    let _ = evt_tx
                        .send(Evt::BtTrackers {
                            id: spec.id,
                            url: tracker.url.clone(),
                            working: tracker.working,
                            peers: tracker.peers,
                            seeds: tracker.seeds,
                            next_in_secs: tracker.next_in_secs,
                        })
                        .await;
                }
            }
        }
    }
}

fn progress_evt(id: u32, status: &TorrentStatus, last: &mut Option<(u64, u64)>) -> Option<Evt> {
    let downloaded = status.downloaded;
    let uploaded = status.uploaded;
    if let Some((last_dl, last_ul)) = *last {
        if last_dl == downloaded && last_ul == uploaded && last_dl > 0 {
            return None;
        }
    }
    *last = Some((downloaded, uploaded));
    Some(Evt::BtProgress {
        id,
        downloaded,
        done_blocks: status.done_pieces.clone(),
        partial_blocks: status.partial_pieces.clone(),
        active_blocks: status.active_pieces.clone(),
        uploaded,
        file_bytes: status.file_bytes.clone(),
    })
}

fn stopped_evt(id: u32, status: &TorrentStatus) -> Evt {
    Evt::BtStopped {
        id,
        downloaded: status.downloaded,
        done_pieces: status.done_pieces.clone(),
        partial_pieces: status.partial_pieces.clone(),
        file_bytes: status.file_bytes.clone(),
    }
}

async fn alert_to_evt(
    alert: Alert,
    handle: &TorrentHandle,
    id: u32,
    evt_tx: &mpsc::Sender<Evt>,
) -> Option<Evt> {
    match alert {
        Alert::TorrentChecked {
            ok, total, seeding, ..
        } => Some(Evt::BtVerified {
            id,
            ok,
            total,
            seeding,
        }),
        Alert::TorrentFinished { total, .. } => Some(Evt::BtDone { id, total }),
        Alert::TorrentPaused { .. } | Alert::TorrentStopped { .. } => {
            let status = handle.status().await?;
            Some(stopped_evt(id, &status))
        }
        Alert::TorrentError { reason, .. } => Some(Evt::BtFailed {
            id,
            kind: FailKind::Transient,
            reason,
        }),
        Alert::TrackerReply {
            seeds,
            leechs,
            next_in_secs,
            url,
            ..
        } => {
            let _ = evt_tx.try_send(Evt::BtPeers {
                id,
                complete: seeds as u32,
                incomplete: leechs as u32,
            });
            Some(Evt::BtTrackers {
                id,
                url,
                working: true,
                peers: None,
                seeds: Some(seeds as u32),
                next_in_secs,
            })
        }
        Alert::TrackerFail { url, .. } => Some(Evt::BtTrackers {
            id,
            url,
            working: false,
            peers: None,
            seeds: None,
            next_in_secs: 0,
        }),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn make_meta_builds_valid_torrent() {
        let data = vec![7u8; 4000];
        let meta = make_meta(&data, 1024, "udp://127.0.0.1:1/announce");
        assert_eq!(meta.num_pieces(), 4);
        assert_eq!(meta.total_size(), 4000);
        assert_eq!(meta.name, "e2e.bin");
        assert_eq!(meta.announce.as_deref(), Some("udp://127.0.0.1:1/announce"));
    }

    #[test]
    fn tunables_map_to_lt() {
        let tun = BtTunables::default();
        let lt = tunables_to_lt(&tun, 5, Vec::new());
        assert_eq!(lt.max_connections, 5);
        assert!(lt.use_dht);
        assert!(lt.use_pex);
        assert!(lt.use_lsd);
        assert_eq!(lt.tracker_numwant, tun.tracker_numwant as i32);
    }
}
