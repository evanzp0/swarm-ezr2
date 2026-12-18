use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::{Duration, Instant};

use tokio::net::TcpStream;
use tokio::sync::{mpsc, oneshot};

use crate::alert::Alert;
use crate::bitfield::Bitfield;
use crate::dht::{DhtClient, DhtNode};
use crate::peer::{PeerCmd, PeerContext, PeerEvent, PeerFrame, PeerTask};
use crate::peerwire::{BlockRequest, ExtensionCaps, Handshake};
use crate::piece_picker::{PieceBlock, PiecePicker, PiecePriority};
use crate::resume_data::ResumeData;
use crate::storage::Storage;
use crate::torrent_info::TorrentMeta;
use crate::tracker::{
    build_http_announce_url, http_get, parse_tracker_response, AnnounceEvent, AnnounceRequest,
    PeerAddr, TrackerResponse,
};

pub const TICK: Duration = Duration::from_millis(250);
pub const RESUME_AUTOSAVE: Duration = Duration::from_secs(15);
pub const MAX_BLOCK_SIZE: u32 = 16 * 1024;
pub const PEER_RETRY_CAP: Duration = Duration::from_secs(60);

#[derive(Clone, Debug)]
pub struct Tunables {
    pub peer_pipeline: usize,
    pub upload_slots: usize,
    pub max_connections: usize,
    pub connect_timeout: Duration,
    pub handshake_timeout: Duration,
    pub request_timeout: Duration,
    pub tracker_numwant: i32,
    pub rechoke_interval: Duration,
    pub tracker_backoff_start: Duration,
    pub tracker_backoff_cap: Duration,
    pub use_dht: bool,
    pub use_pex: bool,
    pub use_lsd: bool,
    pub dht_routers: Vec<String>,
}

impl Default for Tunables {
    fn default() -> Self {
        Tunables {
            peer_pipeline: 4,
            upload_slots: 4,
            max_connections: 24,
            connect_timeout: Duration::from_secs(8),
            handshake_timeout: Duration::from_secs(10),
            request_timeout: Duration::from_secs(20),
            tracker_numwant: 50,
            rechoke_interval: Duration::from_secs(30),
            tracker_backoff_start: Duration::from_secs(5),
            tracker_backoff_cap: Duration::from_secs(600),
            use_dht: true,
            use_pex: true,
            use_lsd: true,
            dht_routers: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TorrentState {
    Checking,
    FetchingMetadata,
    Downloading,
    Seeding,
    Paused,
    Stopped,
}

#[derive(Clone, Debug)]
pub struct PeerStat {
    pub id: usize,
    pub addr: String,
    pub client: String,
    pub down_speed: f64,
    pub cum_down: u64,
    pub up_speed: f64,
    pub cum_up: u64,
    pub seeder: bool,
    pub flags: String,
    pub relevance: f64,
}

#[derive(Clone, Debug)]
pub struct TrackerStat {
    pub url: String,
    pub working: bool,
    pub peers: Option<u32>,
    pub seeds: Option<u32>,
    pub leechs: Option<u32>,
    pub next_in_secs: u64,
}

#[derive(Clone, Debug)]
pub struct TorrentStatus {
    pub infohash: [u8; 20],
    pub name: String,
    pub state: TorrentState,
    pub total_size: u64,
    pub downloaded: u64,
    pub uploaded: u64,
    pub dl_rate: f64,
    pub ul_rate: f64,
    pub num_peers: usize,
    pub complete: u32,
    pub incomplete: u32,
    pub done_pieces: Vec<u32>,
    pub partial_pieces: Vec<u32>,
    pub active_pieces: Vec<u32>,
    pub file_bytes: Vec<u64>,
    pub availability: f64,
    pub conns: Vec<PeerStat>,
    pub trackers: Vec<TrackerStat>,
}

impl TorrentStatus {
    pub fn progress(&self) -> f64 {
        if self.total_size == 0 {
            return 1.0;
        }
        (self.downloaded as f64 / self.total_size as f64).clamp(0.0, 1.0)
    }
}

#[derive(Debug)]
pub enum TorrentCmd {
    Pause,
    Resume,
    Cancel,
    StopSeed,
    Disconnect(usize),
    UpdateTrackers(Vec<String>),
    SeedPeers(Vec<PeerAddr>),
    Reconfigure {
        concurrency: usize,
        files: Vec<bool>,
        max_download_speed: u64,
        max_upload_speed: u64,
        sequential: bool,
    },
    SetSuperSeeding(bool),
    GetStatus(oneshot::Sender<TorrentStatus>),
    SaveResume(oneshot::Sender<ResumeData>),
}

#[derive(Clone)]
pub struct TorrentParams {
    pub infohash: [u8; 20],
    pub meta: Option<TorrentMeta>,
    pub save_path: String,
    pub name: Option<String>,
    pub trackers: Vec<String>,
    pub file_priorities: Vec<bool>,
    pub sequential: bool,
    pub max_download_speed: u64,
    pub max_upload_speed: u64,
    pub upload_paused: bool,
    pub recheck_all: bool,
    pub trusted_pieces: Vec<u32>,
    pub super_seeding: bool,
    pub listen_port: u16,
    pub tunables: Tunables,
}

impl TorrentParams {
    pub fn from_meta(meta: TorrentMeta, save_path: String) -> TorrentParams {
        let infohash = meta.infohash;
        let n = meta.files.len();
        TorrentParams {
            infohash,
            meta: Some(meta),
            save_path,
            name: None,
            trackers: Vec::new(),
            file_priorities: vec![true; n],
            sequential: false,
            max_download_speed: 0,
            max_upload_speed: 0,
            upload_paused: false,
            recheck_all: false,
            trusted_pieces: Vec::new(),
            super_seeding: false,
            listen_port: 6881,
            tunables: Tunables::default(),
        }
    }
}

#[derive(Clone)]
pub struct TorrentHandle {
    pub infohash: [u8; 20],
    cmd_tx: mpsc::Sender<TorrentCmd>,
    inbound_tx: mpsc::Sender<(TcpStream, SocketAddr, Handshake)>,
}

impl TorrentHandle {
    pub async fn cmd(&self, cmd: TorrentCmd) {
        let _ = self.cmd_tx.send(cmd).await;
    }

    pub async fn status(&self) -> Option<TorrentStatus> {
        let (tx, rx) = oneshot::channel();
        self.cmd_tx.send(TorrentCmd::GetStatus(tx)).await.ok()?;
        rx.await.ok()
    }

    pub async fn save_resume(&self) -> Option<ResumeData> {
        let (tx, rx) = oneshot::channel();
        self.cmd_tx.send(TorrentCmd::SaveResume(tx)).await.ok()?;
        rx.await.ok()
    }

    pub fn inbound(&self) -> mpsc::Sender<(TcpStream, SocketAddr, Handshake)> {
        self.inbound_tx.clone()
    }
}

#[derive(Clone)]
pub struct SessionServices {
    pub dht_client: Option<Arc<DhtClient>>,
    pub dht_node: Option<Arc<DhtNode>>,
    pub peer_id: [u8; 20],
    pub ip_filter: Option<Arc<crate::ip_filter::IpFilter>>,
}

pub struct RateWindow {
    window_secs: u64,
    samples: std::sync::Mutex<Vec<(Instant, u64)>>,
}

impl RateWindow {
    fn new(window_secs: u64) -> RateWindow {
        RateWindow {
            window_secs,
            samples: std::sync::Mutex::new(Vec::new()),
        }
    }

    fn add(&self, bytes: u64) {
        let mut samples = self.samples.lock().unwrap();
        samples.push((Instant::now(), bytes));
        let cutoff = Duration::from_secs(self.window_secs);
        samples.retain(|(t, _)| t.elapsed() < cutoff);
    }

    fn rate(&self) -> f64 {
        let samples = self.samples.lock().unwrap();
        let cutoff = Duration::from_secs(self.window_secs);
        let total: u64 = samples
            .iter()
            .filter(|(t, _)| t.elapsed() < cutoff)
            .map(|(_, b)| *b)
            .sum();
        total as f64 / self.window_secs as f64
    }
}

struct PeerSlot {
    addr: SocketAddr,
    display_id: usize,
    peer_id: [u8; 20],
    client: String,
    caps: ExtensionCaps,
    am_choking: bool,
    am_interested: bool,
    peer_choking: bool,
    peer_interested: bool,
    bitfield: Option<Bitfield>,
    bitfield_sent: bool,
    full_bitfield_sent: bool,
    cmd_tx: mpsc::Sender<PeerCmd>,
    outstanding: HashMap<BlockRequest, Instant>,
    cum_down: u64,
    cum_up: u64,
    down_window: Arc<RateWindow>,
    up_window: Arc<RateWindow>,
    connected_at: Instant,
}

struct TrackerSlot {
    url: String,
    working: bool,
    peers: Option<u32>,
    seeds: Option<u32>,
    leechs: Option<u32>,
    next_announce: Option<tokio::time::Instant>,
    in_flight: bool,
    failures: u32,
}

struct MetaFetch {
    total_size: Option<usize>,
    received: HashMap<u32, Vec<u8>>,
    last_request_at: Instant,
}

pub struct TorrentActor {
    params: TorrentParams,
    services: SessionServices,
    state: TorrentState,
    meta: Option<TorrentMeta>,
    storage: Option<Storage>,
    picker: Option<PiecePicker>,
    downloaded: u64,
    uploaded: u64,
    file_bytes: Vec<u64>,
    complete: u32,
    incomplete: u32,
    peers: HashMap<SocketAddr, PeerSlot>,
    next_display_id: usize,
    discovered: Vec<PeerAddr>,
    dialed: HashMap<SocketAddr, Instant>,
    trackers: Vec<TrackerSlot>,
    meta_fetch: Option<MetaFetch>,
    dl_window: Arc<RateWindow>,
    ul_window: Arc<RateWindow>,
    announce_key: u32,
    started_at: Instant,
    active_secs: u64,
    pending_event: Option<AnnounceEvent>,
    super_seeding_assign: HashMap<u32, SocketAddr>,
    finished_announced: bool,
    resume_dirty: bool,
    last_resume_save: Instant,
    frame_tx: mpsc::Sender<PeerFrame>,
}

impl TorrentActor {
    pub fn spawn(
        params: TorrentParams,
        services: SessionServices,
        alert_tx: mpsc::Sender<Alert>,
        capacity: usize,
    ) -> TorrentHandle {
        let (cmd_tx, cmd_rx) = mpsc::channel::<TorrentCmd>(capacity);
        let (frame_tx, frame_rx) = mpsc::channel::<PeerFrame>(256);
        let (inbound_tx, inbound_rx) = mpsc::channel::<(TcpStream, SocketAddr, Handshake)>(16);
        let handle = TorrentHandle {
            infohash: params.infohash,
            cmd_tx: cmd_tx.clone(),
            inbound_tx: inbound_tx.clone(),
        };
        let actor = TorrentActor {
            params,
            services,
            state: TorrentState::Checking,
            meta: None,
            storage: None,
            picker: None,
            downloaded: 0,
            uploaded: 0,
            file_bytes: Vec::new(),
            complete: 0,
            incomplete: 0,
            peers: HashMap::new(),
            next_display_id: 1,
            discovered: Vec::new(),
            dialed: HashMap::new(),
            trackers: Vec::new(),
            meta_fetch: None,
            dl_window: Arc::new(RateWindow::new(5)),
            ul_window: Arc::new(RateWindow::new(5)),
            announce_key: announce_key_of(&handle.infohash),
            started_at: Instant::now(),
            active_secs: 0,
            pending_event: None,
            super_seeding_assign: HashMap::new(),
            finished_announced: false,
            resume_dirty: false,
            last_resume_save: Instant::now(),
            frame_tx,
        };
        tokio::spawn(actor.run(cmd_rx, frame_rx, inbound_rx, alert_tx));
        handle
    }

    async fn run(
        mut self,
        mut cmd_rx: mpsc::Receiver<TorrentCmd>,
        mut frame_rx: mpsc::Receiver<PeerFrame>,
        mut inbound_rx: mpsc::Receiver<(TcpStream, SocketAddr, Handshake)>,
        alert_tx: mpsc::Sender<Alert>,
    ) {
        self.bootstrap();
        let mut ticker = tokio::time::interval(TICK);
        loop {
            tokio::select! {
                _ = ticker.tick() => {
                    self.on_tick(&alert_tx).await;
                }
                cmd = cmd_rx.recv() => {
                    match cmd {
                        Some(cmd) => {
                            if self.on_cmd(cmd, &alert_tx).await {
                                return;
                            }
                        }
                        None => return,
                    }
                }
                frame = frame_rx.recv() => {
                    if let Some(frame) = frame {
                        self.on_frame(frame, &alert_tx).await;
                    }
                }
                inbound = inbound_rx.recv() => {
                    if let Some((stream, addr, hs)) = inbound {
                        self.adopt_peer(stream, addr, hs);
                    }
                }
            }
        }
    }

    fn bootstrap(&mut self) {
        if self.params.meta.is_some() {
            self.init_from_meta();
            self.state = TorrentState::Checking;
        } else {
            self.meta_fetch = Some(MetaFetch {
                total_size: None,
                received: HashMap::new(),
                last_request_at: Instant::now() - Duration::from_secs(60),
            });
            self.state = TorrentState::FetchingMetadata;
        }
        self.refresh_tracker_slots();
        if let Some(storage) = &self.storage {
            let _ = storage;
        }
        let storage_ready = self
            .storage
            .as_ref()
            .map(|s| s.num_pieces() > 0)
            .unwrap_or(false);
        let _ = storage_ready;
    }

    fn init_from_meta(&mut self) {
        let meta = self.params.meta.clone().expect("bootstrap 前已校验");
        let layout = meta.storage();
        let storage = Storage::new(
            std::path::PathBuf::from(&self.params.save_path),
            layout.clone(),
            meta.pieces.clone(),
        );
        let mut picker = PiecePicker::new(meta.total_size(), meta.piece_length, meta.num_pieces());
        picker.set_sequential(self.params.sequential);
        self.apply_file_priorities(&mut picker, &layout);
        self.file_bytes = vec![0u64; meta.files.len()];
        self.storage = Some(storage);
        self.picker = Some(picker);
        self.meta = Some(meta);
    }

    fn apply_file_priorities(
        &self,
        picker: &mut PiecePicker,
        layout: &crate::file_storage::FileStorage,
    ) {
        let selected: Vec<bool> = self.params.file_priorities.clone();
        apply_file_priorities_into(picker, layout, &selected);
    }

    fn refresh_tracker_slots(&mut self) {
        let mut urls: Vec<String> = Vec::new();
        if let Some(meta) = &self.meta {
            for url in &meta.announce_list {
                if !urls.contains(url) {
                    urls.push(url.clone());
                }
            }
        }
        for url in &self.params.trackers {
            if !urls.contains(url) {
                urls.push(url.clone());
            }
        }
        self.trackers.retain(|slot| urls.contains(&slot.url));
        for url in urls {
            if !self.trackers.iter().any(|slot| slot.url == url) {
                self.trackers.push(TrackerSlot {
                    url,
                    working: false,
                    peers: None,
                    seeds: None,
                    leechs: None,
                    next_announce: Some(tokio::time::Instant::now()),
                    in_flight: false,
                    failures: 0,
                });
            }
        }
    }

    fn alert(&self, tx: &mpsc::Sender<Alert>, alert: Alert) {
        let _ = tx.try_send(alert);
    }

    fn offer_peer(&mut self, peer: PeerAddr) {
        let addr = peer_socket(peer);
        if self
            .services
            .ip_filter
            .as_ref()
            .is_some_and(|f| f.blocked(addr.ip()))
        {
            return;
        }
        if self.dialed.contains_key(&addr) || self.peers.contains_key(&addr) {
            return;
        }
        if self.discovered.iter().any(|p| peer_socket(*p) == addr) {
            return;
        }
        self.discovered.push(peer);
    }

    async fn on_cmd(&mut self, cmd: TorrentCmd, alerts: &mpsc::Sender<Alert>) -> bool {
        match cmd {
            TorrentCmd::Cancel => {
                self.pending_event = Some(AnnounceEvent::Stopped);
                self.tick_trackers(alerts).await;
                self.disconnect_all();
                self.state = TorrentState::Stopped;
                self.alert(
                    alerts,
                    Alert::TorrentStopped {
                        infohash: self.params.infohash,
                        downloaded: self.downloaded,
                    },
                );
                return true;
            }
            TorrentCmd::Pause => {
                self.pending_event = Some(AnnounceEvent::Paused);
                self.tick_trackers(alerts).await;
                self.disconnect_all();
                self.state = TorrentState::Paused;
                self.alert(
                    alerts,
                    Alert::TorrentPaused {
                        infohash: self.params.infohash,
                        downloaded: self.downloaded,
                    },
                );
            }
            TorrentCmd::Resume => {
                self.state = if self.is_seed() {
                    TorrentState::Seeding
                } else if self.meta.is_some() {
                    TorrentState::Downloading
                } else {
                    TorrentState::FetchingMetadata
                };
                self.pending_event = Some(AnnounceEvent::Started);
            }
            TorrentCmd::StopSeed => {
                if self.state == TorrentState::Seeding {
                    self.pending_event = Some(AnnounceEvent::Stopped);
                    self.tick_trackers(alerts).await;
                    self.disconnect_all();
                    self.state = TorrentState::Stopped;
                    self.alert(
                        alerts,
                        Alert::TorrentStopped {
                            infohash: self.params.infohash,
                            downloaded: self.downloaded,
                        },
                    );
                    return true;
                }
            }
            TorrentCmd::Disconnect(id) => {
                let target = self
                    .peers
                    .values()
                    .find(|slot| slot.display_id == id)
                    .map(|slot| slot.addr);
                if let Some(addr) = target {
                    if let Some(slot) = self.peers.remove(&addr) {
                        if let Some(picker) = self.picker.as_mut() {
                            if let Some(bf) = &slot.bitfield {
                                picker.dec_refcount(bf);
                            }
                        }
                        let _ = slot.cmd_tx.try_send(PeerCmd::Disconnect);
                    }
                }
            }
            TorrentCmd::UpdateTrackers(trackers) => {
                self.params.trackers = trackers;
                self.refresh_tracker_slots();
                self.pending_event = Some(AnnounceEvent::Started);
            }
            TorrentCmd::SeedPeers(peers) => {
                for peer in peers {
                    self.offer_peer(peer);
                }
            }
            TorrentCmd::Reconfigure {
                concurrency,
                files,
                max_download_speed,
                max_upload_speed,
                sequential,
            } => {
                self.params.max_download_speed = max_download_speed;
                self.params.max_upload_speed = max_upload_speed;
                self.params.tunables.max_connections = concurrency;
                if self.params.sequential != sequential {
                    self.params.sequential = sequential;
                    if let Some(picker) = self.picker.as_mut() {
                        picker.set_sequential(sequential);
                    }
                }
                if files.len() == self.params.file_priorities.len()
                    && files != self.params.file_priorities
                {
                    self.params.file_priorities = files;
                    if let Some(storage) = self.storage.as_ref() {
                        let layout = storage_files(storage);
                        if let Some(picker) = self.picker.as_mut() {
                            apply_file_priorities_into(
                                picker,
                                &layout,
                                &self.params.file_priorities,
                            );
                            self.file_bytes = storage.file_bytes_from_pieces(
                                picker.have(),
                                self.params.file_priorities.iter().copied(),
                            );
                            self.downloaded = self.file_bytes.iter().sum();
                        }
                    }
                    self.refresh_interest();
                }
            }
            TorrentCmd::SetSuperSeeding(on) => {
                let was = self.params.super_seeding;
                self.params.super_seeding = on;
                if !on && was {
                    let have_pieces: Vec<u32> = self
                        .picker
                        .as_ref()
                        .map(|p| {
                            (0..p.num_pieces())
                                .filter(|i| p.have().has(*i as usize))
                                .collect()
                        })
                        .unwrap_or_default();
                    for slot in self.peers.values_mut() {
                        if !slot.full_bitfield_sent && slot.bitfield.is_some() {
                            for piece in &have_pieces {
                                let _ = slot.cmd_tx.try_send(PeerCmd::SendHave(*piece));
                            }
                            slot.full_bitfield_sent = true;
                        }
                    }
                }
            }
            TorrentCmd::GetStatus(reply) => {
                let _ = reply.send(self.status());
            }
            TorrentCmd::SaveResume(reply) => {
                let _ = reply.send(self.build_resume());
            }
        }
        false
    }

    fn status(&self) -> TorrentStatus {
        let (done, partial, active) = self
            .picker
            .as_ref()
            .map(|p| p.blocks_partial_counts())
            .unwrap_or_default();
        let missing_total = self
            .picker
            .as_ref()
            .map(|p| p.have().count_zeros())
            .unwrap_or(0);
        let availability = if missing_total == 0 {
            0.0
        } else {
            let covered: usize = self
                .peers
                .values()
                .filter_map(|slot| slot.bitfield.as_ref())
                .map(|bf| bf.count_ones())
                .sum::<usize>()
                .min(missing_total * self.peers.len().max(1));
            let unique_gain: usize = self
                .peers
                .values()
                .filter_map(|slot| slot.bitfield.as_ref())
                .map(|bf| {
                    self.picker
                        .as_ref()
                        .map_or(0, |p| p.missing_pieces_from(bf))
                })
                .sum();
            let _ = covered;
            unique_gain as f64 / missing_total as f64
        };
        let conns: Vec<PeerStat> = self
            .peers
            .values()
            .map(|slot| {
                let seeder = slot.bitfield.as_ref().is_some_and(|bf| bf.all_set());
                let relevance = self
                    .picker
                    .as_ref()
                    .zip(slot.bitfield.as_ref())
                    .map(|(p, bf)| {
                        let missing = p.have().count_zeros();
                        if missing == 0 {
                            0.0
                        } else {
                            p.missing_pieces_from(bf) as f64 / missing as f64
                        }
                    })
                    .unwrap_or(0.0);
                PeerStat {
                    id: slot.display_id,
                    addr: slot.addr.to_string(),
                    client: slot.client.clone(),
                    down_speed: slot.down_window.rate(),
                    cum_down: slot.cum_down,
                    up_speed: slot.up_window.rate(),
                    cum_up: slot.cum_up,
                    seeder,
                    flags: format_flags(slot),
                    relevance,
                }
            })
            .collect();
        let trackers = self
            .trackers
            .iter()
            .map(|slot| TrackerStat {
                url: slot.url.clone(),
                working: slot.working,
                peers: slot.peers,
                seeds: slot.seeds,
                leechs: slot.leechs,
                next_in_secs: slot
                    .next_announce
                    .map(|t| {
                        t.saturating_duration_since(tokio::time::Instant::now())
                            .as_secs()
                    })
                    .unwrap_or(0),
            })
            .collect();
        TorrentStatus {
            infohash: self.params.infohash,
            name: self
                .params
                .name
                .clone()
                .or_else(|| self.meta.as_ref().map(|m| m.name.clone()))
                .unwrap_or_default(),
            state: self.state.clone(),
            total_size: self.meta.as_ref().map(TorrentMeta::total_size).unwrap_or(0),
            downloaded: self.downloaded,
            uploaded: self.uploaded,
            dl_rate: self.dl_window.rate(),
            ul_rate: self.ul_window.rate(),
            num_peers: self.peers.len(),
            complete: self.complete,
            incomplete: self.incomplete,
            done_pieces: done,
            partial_pieces: partial,
            active_pieces: active,
            file_bytes: self.file_bytes.clone(),
            availability,
            conns,
            trackers,
        }
    }

    fn build_resume(&self) -> ResumeData {
        let num_bits = self
            .picker
            .as_ref()
            .map(|p| p.num_pieces() as usize)
            .unwrap_or(0);
        let mut pieces = vec![0u8; num_bits.div_ceil(8)];
        if let Some(picker) = &self.picker {
            for piece in picker.have().ones() {
                pieces[piece / 8] |= 1 << (7 - piece % 8);
            }
        }
        ResumeData {
            infohash: self.params.infohash,
            name: self
                .params
                .name
                .clone()
                .or_else(|| self.meta.as_ref().map(|m| m.name.clone())),
            save_path: self.params.save_path.clone(),
            trackers: self.trackers.iter().map(|slot| slot.url.clone()).collect(),
            pieces,
            file_priority: self
                .params
                .file_priorities
                .iter()
                .map(|&on| if on { 4 } else { 0 })
                .collect(),
            paused: matches!(self.state, TorrentState::Paused),
            auto_managed: true,
            total_uploaded: self.uploaded,
            total_downloaded: self.downloaded,
            active_time: self.active_secs as i64,
            seeding_time: if self.state == TorrentState::Seeding {
                self.started_at.elapsed().as_secs() as i64
            } else {
                0
            },
            added_time: unix_now(),
            completed_time: if self.finished_announced {
                unix_now()
            } else {
                0
            },
            finished: self.finished_announced,
            sequential: self.params.sequential,
        }
    }

    fn is_seed(&self) -> bool {
        self.picker.as_ref().is_some_and(PiecePicker::is_seed)
    }

    async fn on_tick(&mut self, alerts: &mpsc::Sender<Alert>) {
        self.active_secs += TICK.as_secs();
        match self.state {
            TorrentState::Checking => {
                self.run_check_phase(alerts).await;
            }
            TorrentState::FetchingMetadata => {
                self.run_metadata_phase().await;
                self.maybe_dial_peers();
                self.tick_trackers(alerts).await;
            }
            TorrentState::Downloading => {
                self.maybe_dial_peers();
                self.tick_trackers(alerts).await;
                self.refresh_interest();
                self.tick_requests();
                self.tick_choke();
            }
            TorrentState::Seeding => {
                self.maybe_dial_peers();
                self.tick_trackers(alerts).await;
                self.refresh_interest();
                self.tick_choke();
            }
            TorrentState::Paused | TorrentState::Stopped => {}
        }
        if self.resume_dirty && self.last_resume_save.elapsed() >= RESUME_AUTOSAVE {
            let resume = self.build_resume();
            self.alert(
                alerts,
                Alert::SaveResumeData {
                    infohash: self.params.infohash,
                    resume,
                },
            );
            self.resume_dirty = false;
            self.last_resume_save = Instant::now();
        }
    }

    async fn run_check_phase(&mut self, alerts: &mpsc::Sender<Alert>) {
        let Some(storage) = self.storage.clone() else {
            self.state = TorrentState::Downloading;
            return;
        };
        if self.params.recheck_all {
            let (have, total) = storage.recheck_all().await;
            if let Some(picker) = self.picker.as_mut() {
                picker.restore_have(have.iter().copied());
            }
            self.apply_have_to_counters();
            let seeding = self.is_seed();
            self.alert(
                alerts,
                Alert::TorrentChecked {
                    infohash: self.params.infohash,
                    ok: have.len(),
                    total,
                    seeding,
                },
            );
        } else {
            let trusted = self.params.trusted_pieces.clone();
            let total = self
                .picker
                .as_ref()
                .map(|p| p.num_pieces() as usize)
                .unwrap_or(0);
            if let Some(picker) = self.picker.as_mut() {
                picker.restore_have(trusted.iter().copied());
            }
            self.apply_have_to_counters();
            self.alert(
                alerts,
                Alert::TorrentChecked {
                    infohash: self.params.infohash,
                    ok: trusted.len(),
                    total,
                    seeding: self.is_seed(),
                },
            );
        }
        self.state = if self.is_seed() {
            TorrentState::Seeding
        } else {
            TorrentState::Downloading
        };
        self.finished_announced = self.is_seed();
        self.pending_event = Some(AnnounceEvent::Started);
        self.resume_dirty = true;
        self.send_bitfields_after_check();
        self.refresh_interest();
    }

    fn send_bitfields_after_check(&mut self) {
        if self.picker.is_none() {
            return;
        }
        if self.params.super_seeding && self.is_seed() {
            let addrs: Vec<SocketAddr> = self
                .peers
                .values()
                .filter(|slot| !slot.bitfield_sent && slot.bitfield.is_some())
                .map(|slot| slot.addr)
                .collect();
            for addr in addrs {
                let assigned = self.assign_super_seeding_pieces(addr);
                if let Some(slot) = self.peers.get_mut(&addr) {
                    slot.bitfield_sent = true;
                    for piece in assigned {
                        let _ = slot.cmd_tx.try_send(PeerCmd::SendHave(piece));
                    }
                }
            }
            return;
        }
        let have_bytes = self
            .picker
            .as_ref()
            .map(|p| p.have().as_bytes().to_vec())
            .unwrap_or_default();
        for slot in self.peers.values_mut() {
            if !slot.bitfield_sent && slot.bitfield.is_some() {
                let _ = slot
                    .cmd_tx
                    .try_send(PeerCmd::SendBitfield(have_bytes.clone()));
                slot.bitfield_sent = true;
                slot.full_bitfield_sent = true;
            }
        }
    }

    fn apply_have_to_counters(&mut self) {
        if let Some(storage) = self.storage.as_ref() {
            let have = self
                .picker
                .as_ref()
                .map(|p| p.have().clone())
                .unwrap_or_else(|| Bitfield::new(0));
            self.file_bytes =
                storage.file_bytes_from_pieces(&have, self.params.file_priorities.iter().copied());
            self.downloaded = self.file_bytes.iter().sum();
        }
    }

    async fn run_metadata_phase(&mut self) {
        if std::env::var("LT_TRACE").is_ok() {
            eprintln!(
                "[meta phase] peers={} discovered={} total_size={:?}",
                self.peers.len(),
                self.discovered.len(),
                self.meta_fetch.as_ref().and_then(|f| f.total_size)
            );
        }
        if let Some(dht) = self.services.dht_client.clone() {
            if self.params.tunables.use_dht && !self.params.tunables.dht_routers.is_empty() {
                let infohash = self.params.infohash;
                let routers = self.params.tunables.dht_routers.clone();
                let found = dht.lookup_peers(&routers, infohash).await;
                if std::env::var("LT_TRACE").is_ok() {
                    eprintln!("[meta phase] dht lookup found {} peers", found.len());
                }
                for peer in found {
                    self.offer_peer(peer);
                }
            }
        }
        if self
            .meta_fetch
            .as_ref()
            .is_some_and(|f| f.total_size.is_none())
        {
            let from_caps = self.peers.values().find_map(|slot| slot.caps.metadata_size);
            if let Some(size) = from_caps {
                if let Some(fetch) = self.meta_fetch.as_mut() {
                    fetch.total_size = Some(size);
                }
            }
        }
        let Some(fetch) = self.meta_fetch.as_mut() else {
            return;
        };
        let total = match fetch.total_size {
            Some(size) => size,
            None => return,
        };
        if fetch.last_request_at.elapsed() < Duration::from_secs(5) {
            return;
        }
        fetch.last_request_at = Instant::now();
        let wanted: Vec<u32> = (0..total.div_ceil(crate::tracker::METADATA_PIECE_LEN) as u32)
            .filter(|p| !fetch.received.contains_key(p))
            .collect();
        for (addr, slot) in &self.peers {
            let Some(ext) = slot.caps.ut_metadata else {
                continue;
            };
            for &piece in &wanted {
                let _ = slot
                    .cmd_tx
                    .try_send(PeerCmd::SendMetadataRequest { ext_id: ext, piece });
            }
            let _ = addr;
        }
    }

    fn maybe_dial_peers(&mut self) {
        let target = self.params.tunables.max_connections;
        if self.peers.len() >= target || self.discovered.is_empty() {
            return;
        }
        let tun = self.params.tunables.clone();
        while self.peers.len() < target {
            let Some(peer) = self.discovered.pop() else {
                break;
            };
            let addr = peer_socket(peer);
            if let Some(last) = self.dialed.get(&addr) {
                if last.elapsed() < PEER_RETRY_CAP {
                    continue;
                }
            }
            self.dialed.insert(addr, Instant::now());
            self.spawn_dial(addr, tun.clone());
        }
    }

    fn spawn_dial(&mut self, addr: SocketAddr, tun: Tunables) {
        let ctx = self.peer_context(&tun);
        let (cmd_tx, cmd_rx) = mpsc::channel::<PeerCmd>(64);
        let frame_tx = self.frame_tx.clone();
        self.insert_slot(addr, cmd_tx);
        tokio::spawn(async move {
            match PeerTask::dial(addr, ctx, tun.connect_timeout).await {
                Ok(task) => {
                    task.run(cmd_rx, frame_tx, tun.handshake_timeout).await;
                }
                Err(reason) => {
                    let _ = frame_tx.try_send(PeerFrame {
                        addr,
                        evt: PeerEvent::Disconnected {
                            reason: format!("拨号失败：{reason}"),
                        },
                    });
                }
            }
        });
    }

    fn adopt_peer(&mut self, stream: TcpStream, addr: SocketAddr, hs: Handshake) {
        let tun = self.params.tunables.clone();
        let ctx = self.peer_context(&tun);
        let (cmd_tx, cmd_rx) = mpsc::channel::<PeerCmd>(64);
        let frame_tx = self.frame_tx.clone();
        if !self.peers.contains_key(&addr) {
            self.insert_slot(addr, cmd_tx.clone());
        }
        let task = PeerTask::adopt(stream, addr, ctx, hs);
        tokio::spawn(async move {
            task.run(cmd_rx, frame_tx, tun.handshake_timeout).await;
        });
    }

    fn insert_slot(&mut self, addr: SocketAddr, cmd_tx: mpsc::Sender<PeerCmd>) {
        let display_id = self.next_display_id;
        self.next_display_id += 1;
        self.peers.insert(
            addr,
            PeerSlot {
                addr,
                display_id,
                peer_id: [0; 20],
                client: String::new(),
                caps: ExtensionCaps::default(),
                am_choking: true,
                am_interested: false,
                peer_choking: true,
                peer_interested: false,
                bitfield: None,
                bitfield_sent: false,
                full_bitfield_sent: false,
                cmd_tx,
                outstanding: HashMap::new(),
                cum_down: 0,
                cum_up: 0,
                down_window: Arc::new(RateWindow::new(5)),
                up_window: Arc::new(RateWindow::new(5)),
                connected_at: Instant::now(),
            },
        );
    }

    fn peer_context(&self, tun: &Tunables) -> PeerContext {
        PeerContext {
            infohash: self.params.infohash,
            peer_id: self.services.peer_id,
            caps: ExtensionCaps {
                ut_metadata: Some(1),
                ut_pex: if tun.use_pex { Some(2) } else { None },
                metadata_size: self.meta.as_ref().map(|m| m.info_bytes.len()),
                client: Some("libtorrent/2.1.3.0".into()),
                reqq: Some(250),
            },
        }
    }

    fn disconnect_all(&mut self) {
        for (_, slot) in self.peers.drain() {
            let _ = slot.cmd_tx.try_send(PeerCmd::Disconnect);
        }
    }

    fn refresh_interest(&mut self) {
        let Some(picker) = self.picker.clone() else {
            return;
        };
        for slot in self.peers.values_mut() {
            let interested = slot
                .bitfield
                .as_ref()
                .is_some_and(|bf| picker.is_interesting(bf));
            if interested != slot.am_interested {
                slot.am_interested = interested;
                let msg = if interested {
                    PeerCmd::SendInterested
                } else {
                    PeerCmd::SendNotInterested
                };
                let _ = slot.cmd_tx.try_send(msg);
            }
        }
    }

    fn tick_requests(&mut self) {
        let timeout = self.params.tunables.request_timeout;
        let pipeline = self.params.tunables.peer_pipeline.max(1) as u32;
        let addrs: Vec<SocketAddr> = self.peers.keys().copied().collect();
        for addr in addrs {
            let expired: Vec<BlockRequest> = self
                .peers
                .get(&addr)
                .map(|slot| {
                    slot.outstanding
                        .iter()
                        .filter(|(_, sent)| sent.elapsed() >= timeout)
                        .map(|(req, _)| *req)
                        .collect()
                })
                .unwrap_or_default();
            for req in expired {
                if let Some(slot) = self.peers.get_mut(&addr) {
                    slot.outstanding.remove(&req);
                    let _ = slot.cmd_tx.try_send(PeerCmd::Cancel(req));
                }
                let pb = PieceBlock {
                    piece: req.index,
                    block: req.begin / MAX_BLOCK_SIZE,
                };
                if let Some(picker) = self.picker.as_mut() {
                    picker.mark_as_aborted(pb);
                }
            }
            let Some(slot) = self.peers.get(&addr) else {
                continue;
            };
            let free = pipeline.saturating_sub(slot.outstanding.len() as u32);
            let (am_interested, peer_choking) = (slot.am_interested, slot.peer_choking);
            let bf = slot.bitfield.clone();
            if !am_interested || peer_choking || free == 0 {
                continue;
            }
            let Some(bf) = bf else {
                continue;
            };
            let picked = match self.picker.as_mut() {
                Some(picker) => picker.pick_blocks(free, &bf),
                None => continue,
            };
            let mut reqs: Vec<BlockRequest> = Vec::new();
            for pb in &picked {
                let Some(storage) = &self.storage else {
                    continue;
                };
                let begin = pb.block * MAX_BLOCK_SIZE;
                let len = storage.block_len(*pb) as u32;
                if len == 0 {
                    continue;
                }
                reqs.push(BlockRequest {
                    index: pb.piece,
                    begin,
                    length: len,
                });
            }
            if !reqs.is_empty() {
                if let Some(slot) = self.peers.get_mut(&addr) {
                    let _ = slot.cmd_tx.try_send(PeerCmd::SendRequests(reqs.clone()));
                    for req in &reqs {
                        slot.outstanding.insert(*req, Instant::now());
                    }
                }
            }
        }
    }

    fn tick_choke(&mut self) {
        let slots = self.params.tunables.upload_slots;
        let upload_paused = self.params.upload_paused;
        let mut ranked: Vec<(SocketAddr, u64)> = self
            .peers
            .iter()
            .map(|(addr, slot)| (*addr, slot.cum_down + slot.cum_up))
            .collect();
        ranked.sort_by(|a, b| b.1.cmp(&a.1));
        let unchoked: Vec<SocketAddr> = ranked.iter().take(slots).map(|(a, _)| *a).collect();
        let peers_len = self.peers.len();
        let addrs: Vec<SocketAddr> = self.peers.keys().copied().collect();
        for addr in addrs {
            let Some(slot) = self.peers.get_mut(&addr) else {
                continue;
            };
            let want = !upload_paused
                && (unchoked.contains(&addr) || (slot.peer_interested && peers_len <= slots));
            if want != !slot.am_choking {
                slot.am_choking = !want;
                let msg = if want {
                    PeerCmd::SendUnchoke
                } else {
                    PeerCmd::SendChoke
                };
                let _ = slot.cmd_tx.try_send(msg);
            }
        }
    }

    async fn on_frame(&mut self, frame: PeerFrame, alerts: &mpsc::Sender<Alert>) {
        let addr = frame.addr;
        match frame.evt {
            PeerEvent::Connected {
                peer_id,
                client,
                caps,
                bitfield,
            } => {
                self.on_connected(addr, peer_id, client, caps, bitfield, alerts);
            }
            PeerEvent::CapsUpdate { client, caps } => {
                if let Some(slot) = self.peers.get_mut(&addr) {
                    slot.caps = caps;
                    slot.client = client_display(client.as_deref(), &slot.peer_id);
                }
            }
            PeerEvent::Bitfield { bytes } => {
                let Some(picker) = self.picker.as_ref() else {
                    return;
                };
                let mut bf = Bitfield::new(picker.num_pieces() as usize);
                if !bf.set_bytes(bytes) {
                    return;
                }
                if let Some(slot) = self.peers.get_mut(&addr) {
                    if let Some(old) = slot.bitfield.replace(bf.clone()) {
                        if let Some(picker) = self.picker.as_mut() {
                            picker.dec_refcount(&old);
                        }
                    }
                    if let Some(picker) = self.picker.as_mut() {
                        picker.inc_refcount(&bf);
                    }
                }
                self.refresh_interest();
            }
            PeerEvent::Choke => {
                if let Some(slot) = self.peers.get_mut(&addr) {
                    slot.peer_choking = true;
                }
            }
            PeerEvent::Unchoke => {
                if let Some(slot) = self.peers.get_mut(&addr) {
                    slot.peer_choking = false;
                }
            }
            PeerEvent::Interested => {
                if let Some(slot) = self.peers.get_mut(&addr) {
                    slot.peer_interested = true;
                }
            }
            PeerEvent::NotInterested => {
                if let Some(slot) = self.peers.get_mut(&addr) {
                    slot.peer_interested = false;
                }
            }
            PeerEvent::KeepAlive => {}
            PeerEvent::Have { index } => {
                if let Some(slot) = self.peers.get_mut(&addr) {
                    if let Some(bf) = slot.bitfield.as_mut() {
                        bf.set(index as usize);
                    }
                }
                if let Some(picker) = self.picker.as_mut() {
                    let mut inc = Bitfield::new(picker.num_pieces() as usize);
                    inc.set(index as usize);
                    picker.inc_refcount(&inc);
                }
                if self.params.super_seeding
                    && self.is_seed()
                    && self
                        .super_seeding_assign
                        .get(&index)
                        .is_some_and(|owner| *owner == addr)
                {
                    let assigned = self.assign_super_seeding_pieces(addr);
                    if let Some(slot) = self.peers.get_mut(&addr) {
                        for piece in assigned {
                            let _ = slot.cmd_tx.try_send(PeerCmd::SendHave(piece));
                        }
                    }
                }
            }
            PeerEvent::Piece { index, begin, data } => {
                self.on_piece(addr, index, begin, data, alerts).await;
            }
            PeerEvent::Request { block } => {
                self.on_request(addr, block).await;
            }
            PeerEvent::Cancel { block } => {
                if let Some(slot) = self.peers.get_mut(&addr) {
                    slot.outstanding.remove(&block);
                }
            }
            PeerEvent::Pex { added, dropped } => {
                for peer in added {
                    self.offer_peer(PeerAddr {
                        ip: peer.0,
                        port: peer.1,
                    });
                }
                let _ = dropped;
            }
            PeerEvent::Metadata {
                piece,
                total_size,
                bytes,
            } => {
                self.on_metadata_piece(piece, total_size, bytes, alerts)
                    .await;
            }
            PeerEvent::MetadataRequest { piece } => {
                self.on_metadata_request(addr, piece).await;
            }
            PeerEvent::Disconnected { reason } => {
                if let Some(slot) = self.peers.remove(&addr) {
                    if let Some(picker) = self.picker.as_mut() {
                        if let Some(bf) = &slot.bitfield {
                            picker.dec_refcount(bf);
                        }
                    }
                    self.alert(
                        alerts,
                        Alert::PeerDisconnect {
                            infohash: self.params.infohash,
                            addr: addr.to_string(),
                        },
                    );
                }
                let _ = reason;
            }
        }
    }

    fn on_connected(
        &mut self,
        addr: SocketAddr,
        peer_id: [u8; 20],
        client: Option<String>,
        caps: ExtensionCaps,
        bitfield: Option<Vec<u8>>,
        alerts: &mpsc::Sender<Alert>,
    ) {
        if !self.peers.contains_key(&addr) {
            let (cmd_tx, _) = mpsc::channel::<PeerCmd>(64);
            self.insert_slot(addr, cmd_tx);
        }
        let has_picker = self.picker.is_some();
        let peer_caps = self.peer_caps();
        let num_pieces = self.picker.as_ref().map(|p| p.num_pieces()).unwrap_or(0);
        let mut bf = Bitfield::new(num_pieces as usize);
        if let Some(bytes) = &bitfield {
            let _ = bf.set_bytes(bytes.clone());
        }
        let have_bytes = if has_picker {
            self.picker
                .as_ref()
                .map(|p| p.have().as_bytes().to_vec())
                .unwrap_or_default()
        } else {
            Vec::new()
        };
        let interested = if has_picker {
            self.picker.as_ref().is_some_and(|p| p.is_interesting(&bf))
        } else {
            false
        };
        if let Some(picker) = self.picker.as_mut() {
            picker.inc_refcount(&bf);
        }
        let super_seed_mode = has_picker
            && self.state != TorrentState::Checking
            && self.params.super_seeding
            && self.is_seed();
        let Some(slot) = self.peers.get_mut(&addr) else {
            return;
        };
        slot.peer_id = peer_id;
        slot.caps = caps.clone();
        slot.client = client_display(client.as_deref(), &peer_id);
        slot.connected_at = Instant::now();
        slot.bitfield = Some(bf.clone());
        slot.am_interested = interested;
        let _ = slot.cmd_tx.try_send(PeerCmd::SendExtHandshake(peer_caps));
        if has_picker && self.state != TorrentState::Checking {
            if super_seed_mode {
                slot.bitfield_sent = true;
            } else {
                let _ = slot.cmd_tx.try_send(PeerCmd::SendBitfield(have_bytes));
                slot.bitfield_sent = true;
                slot.full_bitfield_sent = true;
            }
            let msg = if interested {
                PeerCmd::SendInterested
            } else {
                PeerCmd::SendNotInterested
            };
            let _ = slot.cmd_tx.try_send(msg);
        }
        if super_seed_mode {
            let assigned = self.assign_super_seeding_pieces(addr);
            if let Some(slot) = self.peers.get_mut(&addr) {
                for piece in assigned {
                    let _ = slot.cmd_tx.try_send(PeerCmd::SendHave(piece));
                }
            }
        }
        self.alert(
            alerts,
            Alert::PeerConnect {
                infohash: self.params.infohash,
                addr: addr.to_string(),
            },
        );
    }

    fn peer_caps(&self) -> ExtensionCaps {
        ExtensionCaps {
            ut_metadata: Some(1),
            ut_pex: if self.params.tunables.use_pex {
                Some(2)
            } else {
                None
            },
            metadata_size: self.meta.as_ref().map(|m| m.info_bytes.len()),
            client: Some("libtorrent/2.1.3.0".into()),
            reqq: Some(250),
        }
    }

    async fn on_piece(
        &mut self,
        addr: SocketAddr,
        index: u32,
        begin: u32,
        data: Vec<u8>,
        alerts: &mpsc::Sender<Alert>,
    ) {
        let Some(storage) = self.storage.clone() else {
            return;
        };
        let Some(picker) = self.picker.clone() else {
            return;
        };
        let pb = PieceBlock {
            piece: index,
            block: begin / MAX_BLOCK_SIZE,
        };
        if !picker.peer_has_block(pb) && !picker.in_end_game() {
            return;
        }
        let Ok((offset, len)) = storage.absolute_span_of_block(index, begin, data.len() as u32)
        else {
            return;
        };
        if len != data.len() as u64 {
            return;
        }
        if let Some(slot) = self.peers.get_mut(&addr) {
            slot.outstanding.remove(&BlockRequest {
                index,
                begin,
                length: data.len() as u32,
            });
            slot.cum_down += data.len() as u64;
            slot.down_window.add(data.len() as u64);
        }
        self.downloaded = self.downloaded.saturating_add(data.len() as u64);
        self.dl_window.add(data.len() as u64);
        self.add_file_bytes(offset, data.len() as u64);
        if let Err(e) = storage.write_at(offset, &data).await {
            self.alert(
                alerts,
                Alert::TorrentError {
                    infohash: self.params.infohash,
                    reason: e,
                },
            );
            return;
        }

        self.resume_dirty = true;
        let complete = self.picker.as_mut().is_some_and(|p| p.mark_as_finished(pb));
        if complete {
            let passed = storage.recheck_piece(index).await;
            if passed {
                if let Some(picker) = self.picker.as_mut() {
                    picker.piece_passed(index);
                }
                self.broadcast_have(index);
                let resume = self.build_resume();
                self.alert(
                    alerts,
                    Alert::SaveResumeData {
                        infohash: self.params.infohash,
                        resume,
                    },
                );
                if self.is_seed() && !self.finished_announced {
                    self.finished_announced = true;
                    self.state = TorrentState::Seeding;
                    self.alert(
                        alerts,
                        Alert::TorrentFinished {
                            infohash: self.params.infohash,
                            total: self.meta.as_ref().map(TorrentMeta::total_size).unwrap_or(0),
                        },
                    );
                    self.pending_event = Some(AnnounceEvent::Completed);
                }
            } else {
                let piece_bytes = storage.piece_size(index);
                self.subtract_file_bytes(index, piece_bytes);
                self.downloaded = self.downloaded.saturating_sub(piece_bytes);
                if let Some(picker) = self.picker.as_mut() {
                    picker.piece_failed(index);
                }
                self.services
                    .ip_filter
                    .as_ref()
                    .map(|f| f.add_rule(addr.ip(), crate::ip_filter::BLOCKED));
                if let Some(slot) = self.peers.remove(&addr) {
                    if let Some(picker) = self.picker.as_mut() {
                        if let Some(bf) = &slot.bitfield {
                            picker.dec_refcount(bf);
                        }
                    }
                    let _ = slot.cmd_tx.try_send(PeerCmd::Disconnect);
                    self.alert(
                        alerts,
                        Alert::PeerBanned {
                            infohash: self.params.infohash,
                            addr: addr.to_string(),
                            reason: "bad_piece".into(),
                        },
                    );
                }
            }
        }
    }

    fn add_file_bytes(&mut self, offset: u64, len: u64) {
        let Some(storage) = &self.storage else {
            return;
        };
        let mut cursor = offset;
        let end = offset + len;
        while cursor < end {
            let Some(file_index) = storage
                .files()
                .iter()
                .position(|f| cursor >= f.offset && cursor < f.offset + f.length)
            else {
                break;
            };
            let entry = &storage.files()[file_index];
            let hi = (entry.offset + entry.length).min(end);
            if file_index < self.file_bytes.len() {
                self.file_bytes[file_index] += hi - cursor;
            }
            cursor = hi;
        }
    }

    fn subtract_file_bytes(&mut self, piece: u32, piece_bytes: u64) {
        let Some(storage) = &self.storage else {
            return;
        };
        let start = storage.piece_offset(piece);
        let end = start + piece_bytes;
        let mut cursor = start;
        while cursor < end {
            let Some(file_index) = storage
                .files()
                .iter()
                .position(|f| cursor >= f.offset && cursor < f.offset + f.length)
            else {
                break;
            };
            let entry = &storage.files()[file_index];
            let hi = (entry.offset + entry.length).min(end);
            if file_index < self.file_bytes.len() {
                self.file_bytes[file_index] =
                    self.file_bytes[file_index].saturating_sub(hi - cursor);
            }
            cursor = hi;
        }
    }

    fn broadcast_have(&mut self, piece: u32) {
        let owner = self.super_seeding_assign.get(&piece).copied();
        for slot in self.peers.values() {
            match owner {
                Some(owner_addr) if self.params.super_seeding => {
                    if slot.addr == owner_addr {
                        let _ = slot.cmd_tx.try_send(PeerCmd::SendHave(piece));
                    }
                }
                _ => {
                    let _ = slot.cmd_tx.try_send(PeerCmd::SendHave(piece));
                }
            }
        }
    }

    fn assign_super_seeding_pieces(&mut self, addr: SocketAddr) -> Vec<u32> {
        let Some(picker) = self.picker.as_ref() else {
            return Vec::new();
        };
        let assigned: Vec<u32> = (0..picker.num_pieces())
            .filter(|p| !self.super_seeding_assign.contains_key(p))
            .collect();
        let first = assigned.first().copied();
        if let Some(piece) = first {
            self.super_seeding_assign.insert(piece, addr);
            vec![piece]
        } else {
            let owned: Vec<u32> = self
                .super_seeding_assign
                .iter()
                .filter(|(_, owner)| **owner == addr)
                .map(|(piece, _)| *piece)
                .collect();
            owned
        }
    }

    async fn on_request(&mut self, addr: SocketAddr, block: BlockRequest) {
        if self.params.upload_paused {
            return;
        }
        let Some(storage) = self.storage.clone() else {
            return;
        };
        let Some(picker) = self.picker.as_ref() else {
            return;
        };
        if !picker.have().has(block.index as usize) {
            return;
        }
        if self.params.super_seeding && self.is_seed() {
            let owner_ok = self
                .super_seeding_assign
                .get(&block.index)
                .is_some_and(|owner| *owner == addr);
            let full_known = self
                .peers
                .get(&addr)
                .is_some_and(|slot| slot.full_bitfield_sent);
            if !owner_ok && !full_known {
                return;
            }
        }
        let Ok((offset, len)) =
            storage.absolute_span_of_block(block.index, block.begin, block.length)
        else {
            return;
        };
        let Ok(data) = storage.read_at(offset, len).await else {
            return;
        };
        let Some(slot) = self.peers.get_mut(&addr) else {
            return;
        };
        let _ = slot.cmd_tx.try_send(PeerCmd::SendPiece {
            index: block.index,
            begin: block.begin,
            data: Arc::new(data),
        });
        self.uploaded = self.uploaded.saturating_add(block.length as u64);
        self.ul_window.add(block.length as u64);
        slot.cum_up += block.length as u64;
        slot.up_window.add(block.length as u64);
    }

    async fn on_metadata_request(&mut self, addr: SocketAddr, piece: u32) {
        let Some(meta) = self.meta.clone() else {
            return;
        };
        let info = meta.info_bytes;
        let total = info.len();
        let start = piece as usize * crate::tracker::METADATA_PIECE_LEN;
        if start >= total {
            return;
        }
        let end = (start + crate::tracker::METADATA_PIECE_LEN).min(total);
        let data = info[start..end].to_vec();
        let Some(slot) = self.peers.get_mut(&addr) else {
            return;
        };
        if let Some(ext) = slot.caps.ut_metadata {
            let _ = slot.cmd_tx.try_send(PeerCmd::SendMetadataData {
                ext_id: ext,
                piece,
                total_size: total,
                data: Arc::new(data),
            });
        }
    }

    async fn on_metadata_piece(
        &mut self,
        piece: u32,
        total_size: usize,
        bytes: Vec<u8>,
        alerts: &mpsc::Sender<Alert>,
    ) {
        let Some(fetch) = self.meta_fetch.as_mut() else {
            return;
        };
        fetch.total_size = Some(total_size);
        fetch.received.insert(piece, bytes);
        let expected = total_size
            .div_ceil(crate::tracker::METADATA_PIECE_LEN)
            .max(1) as u32;
        let mut info = Vec::with_capacity(total_size);
        for idx in 0..expected {
            let Some(chunk) = fetch.received.get(&idx) else {
                return;
            };
            info.extend_from_slice(chunk);
        }
        info.truncate(total_size);
        let Ok(meta) = TorrentMeta::from_info_bytes(&info) else {
            return;
        };
        if meta.infohash != self.params.infohash {
            return;
        }
        self.meta_fetch = None;
        self.meta = Some(meta.clone());
        self.params.meta = Some(meta.clone());
        self.init_from_meta();
        self.state = TorrentState::Checking;
        self.refresh_tracker_slots();
        self.alert(
            alerts,
            Alert::MetadataReceived {
                infohash: self.params.infohash,
                meta,
            },
        );
        self.resume_dirty = true;
        if let Some(storage) = &self.storage {
            let _ = storage.ensure_files().await;
        }
    }

    async fn tick_trackers(&mut self, alerts: &mpsc::Sender<Alert>) {
        let urls: Vec<(usize, String)> = self
            .trackers
            .iter()
            .enumerate()
            .filter(|(_, slot)| {
                slot.next_announce
                    .is_some_and(|t| t <= tokio::time::Instant::now())
                    && !slot.in_flight
            })
            .map(|(idx, slot)| (idx, slot.url.clone()))
            .collect();
        for (idx, url) in urls {
            self.announce_one(idx, url, alerts).await;
        }
    }

    async fn announce_one(&mut self, idx: usize, url: String, alerts: &mpsc::Sender<Alert>) {
        let infohash = self.params.infohash;
        let peer_id = self.services.peer_id;
        let listen_port = self.params.listen_port;
        let numwant = self.params.tunables.tracker_numwant;
        let (downloaded, uploaded, left) = match (&self.picker, &self.meta) {
            (Some(picker), Some(meta)) => {
                let have_bytes = picker
                    .have()
                    .ones()
                    .map(|p| meta.piece_size(p as u32))
                    .sum::<u64>();
                (
                    self.downloaded,
                    self.uploaded,
                    meta.total_size().saturating_sub(have_bytes),
                )
            }
            _ => (self.downloaded, self.uploaded, 16384),
        };
        let event = self.pending_event.take().unwrap_or(AnnounceEvent::None);
        let req = AnnounceRequest {
            info_hash: infohash,
            peer_id,
            listen_port,
            uploaded,
            downloaded,
            left,
            corrupt: 0,
            key: self.announce_key,
            event,
            num_want: numwant,
        };
        self.trackers[idx].in_flight = true;
        let result = announce_tracker(&url, &req).await;
        let backoff = self.params.tunables.tracker_backoff_start;
        let cap = self.params.tunables.tracker_backoff_cap;
        let Some(slot) = self.trackers.get_mut(idx) else {
            return;
        };
        slot.in_flight = false;
        match result {
            Ok(resp) => {
                slot.working = true;
                slot.failures = 0;
                slot.seeds = Some(resp.complete);
                slot.leechs = Some(resp.incomplete);
                slot.peers = Some(resp.peers.len() as u32);
                self.complete = resp.complete;
                self.incomplete = resp.incomplete;
                let interval = resp.interval.max(60);
                slot.next_announce =
                    Some(tokio::time::Instant::now() + Duration::from_secs(u64::from(interval)));
                self.alert(
                    alerts,
                    Alert::TrackerReply {
                        infohash,
                        url: url.clone(),
                        peers: resp.peers.len(),
                        seeds: resp.complete as usize,
                        leechs: resp.incomplete as usize,
                        next_in_secs: u64::from(interval),
                    },
                );
                for peer in resp.peers {
                    self.offer_peer(peer);
                }
            }
            Err(reason) => {
                slot.working = false;
                slot.failures += 1;
                let mult = u64::from(slot.failures);
                let backoff_secs = cap.as_secs().min(backoff.as_secs().saturating_mul(mult));
                slot.next_announce =
                    Some(tokio::time::Instant::now() + Duration::from_secs(backoff_secs));
                self.alert(
                    alerts,
                    Alert::TrackerFail {
                        infohash,
                        url,
                        reason,
                    },
                );
            }
        }
    }
}

fn client_display(client: Option<&str>, peer_id: &[u8; 20]) -> String {
    crate::peer_id::client_display(client, peer_id)
}

fn format_flags(slot: &PeerSlot) -> String {
    let mut flags = String::new();
    if slot.peer_choking {
        flags.push('K');
    }
    if slot.am_choking {
        flags.push('U');
    }
    if slot.peer_interested {
        flags.push('I');
    }
    if slot.am_interested {
        flags.push('D');
    }
    flags
}

fn peer_socket(peer: PeerAddr) -> SocketAddr {
    SocketAddr::new(peer.ip, peer.port)
}

fn announce_key_of(infohash: &[u8; 20]) -> u32 {
    infohash[..4].iter().fold(0x5eed_1234u32, |acc, b| {
        acc.wrapping_mul(31).wrapping_add(u32::from(*b))
    })
}

fn unix_now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

fn storage_files(storage: &Storage) -> crate::file_storage::FileStorage {
    let entries: Vec<(String, u64)> = storage
        .files()
        .iter()
        .map(|f| (f.path.clone(), f.length))
        .collect();
    crate::file_storage::FileStorage::new(storage.piece_length(), entries)
}

async fn announce_tracker(url: &str, req: &AnnounceRequest) -> Result<TrackerResponse, String> {
    if let Some(rest) = url.strip_prefix("udp://") {
        return announce_udp(rest, req).await;
    }
    if url.starts_with("http://") {
        let full = format!("{url}{}", build_http_announce_url(url, req));
        let body = http_get(&full, Duration::from_secs(15)).await?;
        return Ok(parse_tracker_response(&body));
    }
    Err("不支持的 tracker 协议（https/i2p 通道为移植受限项）".into())
}

async fn announce_udp(
    hostport_path: &str,
    req: &AnnounceRequest,
) -> Result<TrackerResponse, String> {
    let (hostport, _path) = hostport_path.split_once('/').unwrap_or((hostport_path, ""));
    let addr: SocketAddr = tokio::net::lookup_host(hostport)
        .await
        .map_err(|e| e.to_string())?
        .next()
        .ok_or("无地址")?;
    let sock = tokio::net::UdpSocket::bind("0.0.0.0:0")
        .await
        .map_err(|e| e.to_string())?;
    let tid = req.key;
    let _ = sock
        .send_to(&crate::tracker::udp_connect_packet(tid), addr)
        .await
        .map_err(|e| e.to_string())?;
    let mut buf = [0u8; 2048];
    let connection_id = loop {
        let n = tokio::time::timeout(Duration::from_secs(5), sock.recv_from(&mut buf))
            .await
            .map_err(|_| "UDP tracker 超时".to_string())?
            .map_err(|e| e.to_string())?
            .0;
        if let Some(id) = crate::tracker::parse_udp_connect_response(&buf[..n], tid) {
            break id;
        }
    };
    let packet = crate::tracker::udp_announce_packet(req, connection_id, tid);
    let _ = sock
        .send_to(&packet, addr)
        .await
        .map_err(|e| e.to_string())?;
    let n = tokio::time::timeout(Duration::from_secs(5), sock.recv_from(&mut buf))
        .await
        .map_err(|_| "UDP tracker 超时".to_string())?
        .map_err(|e| e.to_string())?
        .0;
    crate::tracker::parse_udp_announce_response(&buf[..n], tid)
        .map(|(resp, _)| resp)
        .ok_or_else(|| "UDP announce 响应非法".to_string())
}

fn apply_file_priorities_into(
    picker: &mut PiecePicker,
    layout: &crate::file_storage::FileStorage,
    selected: &[bool],
) {
    let covered: Vec<(u32, PiecePriority)> = layout
        .selected_pieces_of_files(selected.iter().copied())
        .into_iter()
        .map(|p| {
            let full = (0..layout.num_files()).all(|idx| {
                !layout.piece_covers_file(p, idx) || selected.get(idx).copied().unwrap_or(true)
            });
            (
                p,
                if full {
                    PiecePriority::Default
                } else {
                    PiecePriority::Low
                },
            )
        })
        .collect();
    picker.set_file_priorities(&covered);
}
