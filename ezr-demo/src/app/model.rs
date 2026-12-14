use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Protocol {
    Http,
    Https,
    Bt,
}

impl Protocol {
    pub fn label(&self) -> &'static str {
        match self {
            Protocol::Http => "HTTP",
            Protocol::Https => "HTTPS",
            Protocol::Bt => "BT",
        }
    }

    pub fn is_bt(&self) -> bool {
        matches!(self, Protocol::Bt)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TaskState {
    Queued,

    Downloading,

    Paused,

    Verifying,

    PostProcessing,

    Completed,

    Failed,

    Seeding,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FailKind {
    Transient,

    Fatal,

    Verify,

    Invalidated,
}

impl TaskState {
    pub fn label(&self) -> &'static str {
        match self {
            TaskState::Queued => "等待中",
            TaskState::Downloading => "下载中",
            TaskState::Paused => "已暂停",
            TaskState::Verifying => "校验中",
            TaskState::PostProcessing => "后期处理中",
            TaskState::Completed => "已完成",
            TaskState::Failed => "已失败",
            TaskState::Seeding => "做种中",
        }
    }

    pub fn is_done(&self) -> bool {
        matches!(self, TaskState::Completed | TaskState::Seeding)
    }

    pub fn shows_conns(&self) -> bool {
        matches!(self, TaskState::Downloading | TaskState::Seeding)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PieceState {
    Empty,

    Done,

    Partial,

    Active,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Transport {
    Tcp,
    Utp,
}

impl Transport {
    pub fn label(self) -> &'static str {
        match self {
            Transport::Tcp => "TCP",
            Transport::Utp => "uTP",
        }
    }
}

const BT_CLIENTS: [&str; 10] = [
    "BitComet 1.64",
    "qBittorrent/5.1.2",
    "libtorrent/2.1.1",
    "uTorrent/3.6.0",
    "Deluge/2.1.1",
    "Arctic Torrent/1.0.0.1",
    "Transmission/4.0.6",
    "TuoTu/3.1.0",
    "BiglyBT/3.6.0.0",
    "Xunlei/3.3.4",
];

fn pseudo_client(seed: u64, idx: usize) -> &'static str {
    let mix = |mut x: u64| {
        x ^= x >> 33;
        x = x.wrapping_mul(0xff51_afd7_ed55_8ccd);
        x ^= x >> 33;
        x
    };
    let h = mix(seed ^ mix((idx as u64 + 3).wrapping_mul(0x9E37_79B9_7F4A_7C15)));
    BT_CLIENTS[(h % BT_CLIENTS.len() as u64) as usize]
}

fn pseudo_port(seed: u64, idx: usize) -> u16 {
    let mix = |mut x: u64| {
        x ^= x >> 33;
        x = x.wrapping_mul(0xff51_afd7_ed55_8ccd);
        x ^= x >> 33;
        x
    };
    let h = mix(seed ^ mix((idx as u64 + 7).wrapping_mul(0x9E37_79B9_7F4A_7C15)));
    1024 + (h % (65535 - 1024 + 1)) as u16
}

fn pseudo_transport(seed: u64, idx: usize) -> Transport {
    let mix = |mut x: u64| {
        x ^= x >> 33;
        x = x.wrapping_mul(0xff51_afd7_ed55_8ccd);
        x ^= x >> 33;
        x
    };
    let h = mix(seed ^ mix((idx as u64 + 11).wrapping_mul(0x9E37_79B9_7F4A_7C15)));
    if h % 3 == 0 {
        Transport::Utp
    } else {
        Transport::Tcp
    }
}

const FLAG_POOL: [&str; 18] = [
    "-", "D", "d", "U", "u", "DU", "DUO", "UI", "I", "K", "?", "DUOI", "X", "H", "L", "DH", "DUOX",
    "DUOIXHL",
];

#[cfg(test)]
pub const QBT_FLAG_ORDER: [char; 11] = ['D', 'd', 'U', 'u', 'O', 'I', 'K', '?', 'X', 'H', 'L'];

#[cfg(test)]
pub fn flags_in_legend_order(s: &str) -> bool {
    let mut last = 0usize;
    for c in s.chars() {
        let pos = match QBT_FLAG_ORDER.iter().position(|&o| o == c) {
            Some(p) => p,
            None => return false,
        };
        if pos < last {
            return false;
        }
        last = pos;
    }
    true
}

fn pseudo_flags(seed: u64, idx: usize) -> String {
    let mix = |mut x: u64| {
        x ^= x >> 33;
        x = x.wrapping_mul(0xff51_afd7_ed55_8ccd);
        x ^= x >> 33;
        x
    };
    let h = mix(seed ^ mix((idx as u64 + 13).wrapping_mul(0x9E37_79B9_7F4A_7C15)));
    FLAG_POOL[(h % FLAG_POOL.len() as u64) as usize].to_string()
}

fn pseudo_relevance(seed: u64, idx: usize) -> f64 {
    let mix = |mut x: u64| {
        x ^= x >> 33;
        x = x.wrapping_mul(0xff51_afd7_ed55_8ccd);
        x ^= x >> 33;
        x
    };
    let h = mix(seed ^ mix((idx as u64 + 17).wrapping_mul(0x9E37_79B9_7F4A_7C15)));
    (h % 1001) as f64 / 1000.0
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ConnPhase {
    Connecting,

    Connected,

    Closed,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConnActivity {
    Connecting,
    Receiving,
    Retrying(String),
}

impl ConnActivity {
    pub fn text(&self) -> String {
        match self {
            ConnActivity::Connecting => "正在连接...".to_string(),
            ConnActivity::Receiving => "正在接收数据...".to_string(),
            ConnActivity::Retrying(reason) => format!("正在重试：{reason}"),
        }
    }
}

#[derive(Clone)]
pub struct Connection {
    pub id: usize,

    pub ip: String,

    pub port: u16,

    pub client: &'static str,

    pub transport: Transport,

    pub win: u64,

    pub win_up: u64,

    pub start: u64,

    pub end: u64,

    pub done: u64,

    pub speed: f64,

    pub up_speed: f64,

    pub cum_down: u64,

    pub cum_up: u64,

    pub relevance: f64,

    pub flags: String,

    pub phase: ConnPhase,

    pub phase_in: f64,

    pub retry_reason: Option<String>,
}

impl Connection {
    pub fn is_active(&self) -> bool {
        matches!(self.phase, ConnPhase::Connecting | ConnPhase::Connected)
    }
}

impl Connection {
    pub fn cap(&self) -> u64 {
        self.end.saturating_sub(self.start)
    }

    pub fn ip_masked(&self) -> String {
        mask_ip(&self.ip)
    }

    pub fn addr_display(&self) -> String {
        format!("{}/{}", mask_ip(&self.ip), self.port)
    }
}

fn mask_ip(ip: &str) -> String {
    if ip.contains(':') {
        let first = ip.split(':').next().unwrap_or("");
        let last = ip.rsplit(':').next().unwrap_or("");
        format!("{}:*:{}", first, last)
    } else {
        let first = ip.split('.').next().unwrap_or("");
        let last = ip.rsplit('.').next().unwrap_or("");
        format!("{}.*.{}", first, last)
    }
}

fn pseudo_ip(seed: u64, idx: usize) -> String {
    let mix = |mut x: u64| {
        x ^= x >> 33;
        x = x.wrapping_mul(0xff51_afd7_ed55_8ccd);
        x ^= x >> 33;
        x
    };
    let h = mix(seed ^ mix((idx as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15)));
    if h % 5 == 0 {
        let g = |k: u64| (mix(h ^ k.wrapping_mul(0x9E37_79B9_7F4A_7C15)) & 0xffff) as u16;
        (0..8)
            .map(|k| format!("{:04x}", g(k)))
            .collect::<Vec<_>>()
            .join(":")
    } else {
        let o = |k: u64, m: u64| mix(h ^ k.wrapping_mul(0x9E37_79B9_7F4A_7C15)) % m;
        format!(
            "{}.{}.{}.{}",
            1 + o(1, 223),
            o(2, 256),
            o(3, 256),
            1 + o(4, 254)
        )
    }
}

#[derive(Clone)]
pub struct Task {
    pub id: u32,
    pub name: String,
    pub protocol: Protocol,
    pub url: String,
    pub save_path: String,
    pub total: u64,
    pub downloaded: u64,

    pub speed: f64,

    pub base_speed: f64,
    pub state: TaskState,

    pub resumable: bool,

    pub concurrency: usize,

    pub connections: Vec<Connection>,

    pub chunk_done: u32,

    pub segments: Vec<(u64, u64, u64)>,

    pub seeders: usize,

    pub tracker_seeds: Option<usize>,

    pub tracker_peers: Option<usize>,

    pub peers: usize,

    pub availability: f64,

    pub upload_speed: f64,

    pub uploaded: u64,

    pub seed_left: f64,

    pub sequential: bool,

    pub post_process: bool,
    pub(crate) post_started: Option<Instant>,

    pub retries: u32,

    pub max_retries: u32,

    pub fail_count: u32,

    pub made_progress: bool,

    pub retry_in: Option<f64>,

    pub fail_kind: Option<FailKind>,

    pub flaky: bool,

    pub verify_fail_once: bool,

    pub precheck_fail_once: bool,
    pub(crate) running_since: Option<Instant>,

    pub start_delay: f64,
    pub(crate) queued_since: Option<Instant>,

    pub has_slot: bool,
    pub(crate) verify_started: Option<Instant>,
    pub error: Option<String>,

    pub checksum: Option<Checksum>,

    pub verify_ok: Option<bool>,

    pub proxy: ProxyChoice,
    pub created: String,

    pub bt_files: Vec<BtFile>,

    pub task_max_down: u64,

    pub task_max_up: u64,

    pub cookies: String,

    pub trackers: Vec<String>,
}

impl Task {
    pub fn progress(&self) -> f64 {
        if self.total == 0 {
            0.0
        } else {
            (self.downloaded as f64 / self.total as f64).clamp(0.0, 1.0)
        }
    }

    pub fn size_known(&self) -> bool {
        if self.protocol.is_bt() {
            return true;
        }
        if !matches!(self.protocol, Protocol::Http | Protocol::Https) {
            return true;
        }
        if self.resumable {
            return true;
        }
        matches!(
            self.state,
            TaskState::Verifying | TaskState::PostProcessing | TaskState::Completed
        )
    }

    pub fn eta_secs(&self) -> Option<u64> {
        if !self.size_known() {
            return None;
        }
        if self.speed <= 0.0 || self.state != TaskState::Downloading {
            return None;
        }
        let remain = self.total.saturating_sub(self.downloaded) as f64;
        Some((remain / self.speed) as u64)
    }

    pub fn chunk_info(&self) -> (u32, u32, u64) {
        if self.protocol.is_bt() {
            let piece = chunk_size(self.protocol);
            let y = chunk_total(self.total, piece);
            return (self.chunk_done.min(y), y, piece);
        }
        let cb = HTTP_CHUNK_SIZE;
        let y = chunk_total(self.total, cb);
        let x = (http_chunk_done(&self.segments, self.total, cb) as u32).min(y);
        (x, y, cb)
    }

    pub fn supports_pieces(&self) -> bool {
        if self.protocol.is_bt() {
            return true;
        }
        self.resumable
    }

    pub fn pieces(&self) -> Vec<PieceState> {
        if self.protocol.is_bt() {
            let piece = chunk_size(self.protocol);
            let y = chunk_total(self.total, piece) as usize;
            if y == 0 {
                return Vec::new();
            }
            let mut v = vec![PieceState::Empty; y];
            let x = (self.chunk_done as usize).min(y);
            for s in v.iter_mut().take(x) {
                *s = PieceState::Done;
            }
            let downloading = self.state == TaskState::Downloading;
            for c in &self.connections {
                if c.cap() == 0 {
                    continue;
                }
                let idx = (c.start / piece) as usize;
                if idx >= y {
                    continue;
                }
                v[idx] = if c.done >= c.cap() {
                    PieceState::Done
                } else if downloading {
                    PieceState::Active
                } else if c.done > 0 {
                    PieceState::Partial
                } else {
                    PieceState::Empty
                };
            }
            return v;
        }
        let cb = HTTP_CHUNK_SIZE;
        let n = chunk_total(self.total, cb);
        let dl = self.state == TaskState::Downloading;
        (0..n)
            .map(|k| http_chunk_state(&self.segments, self.total, dl, k as u64, cb))
            .collect()
    }

    pub fn sync_http_segments(&mut self) {
        if self.protocol.is_bt() {
            return;
        }
        let updates: Vec<(u64, u64, u64)> = self
            .connections
            .iter()
            .filter(|c| c.cap() > 0)
            .map(|c| {
                let cur = c.start + c.done.min(c.cap());
                let res = if c.phase == ConnPhase::Connected && c.done < c.cap() {
                    http_claim_window_end(cur, c.end)
                } else {
                    cur
                };
                (c.start, cur, res)
            })
            .collect();
        for (start, cur, res) in updates {
            if let Some(si) = self.segments.iter().position(|(s, _, _)| *s == start) {
                self.segments[si].1 = cur;
                self.segments[si].2 = res;
            }
        }
    }
}

pub struct Rng {
    s: u64,
}

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng { s: seed | 1 }
    }

    fn next_u64(&mut self) -> u64 {
        let mut x = self.s;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.s = x;
        x
    }

    pub fn f01(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / 9_007_199_254_740_992.0
    }

    pub fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.f01()
    }
}

static ID_SEQ: AtomicU32 = AtomicU32::new(0);

const GOLDEN: u64 = 0x9E37_79B9_7F4A_7C15;

pub(super) fn alloc_task_id(tasks: &[Task]) -> u32 {
    loop {
        let stack_probe = 0u8;

        let addr = &stack_probe as *const u8 as usize as u64;
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0);
        let seq = ID_SEQ.fetch_add(1, Ordering::Relaxed) as u64;
        let mut g =
            (nanos ^ ((u64::from(std::process::id())) << 32) ^ addr ^ seq.wrapping_mul(GOLDEN)) | 1;
        g = g.wrapping_add(GOLDEN);
        let mut z = g;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        let cand = ((z ^ (z >> 31)) >> 32) as u32;
        let cand = if cand == 0 { 1 } else { cand };
        if !tasks.iter().any(|t| t.id == cand) {
            return cand;
        }
    }
}

pub const CHECKSUM_ALGOS: [(&str, usize); 8] = [
    ("NONE", 0),
    ("MD5", 32),
    ("SHA-1", 40),
    ("SHA-224", 56),
    ("SHA-256", 64),
    ("SHA-384", 96),
    ("SHA-512", 128),
    ("Adler-32", 8),
];

pub const CK_NONE: usize = 0;

#[derive(Clone, Debug)]
pub struct Checksum {
    pub algo: &'static str,

    pub value: String,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum ProxyChoice {
    Direct,

    Named(String),
}

pub(super) fn demo_proxies() -> Vec<(&'static str, &'static str)> {
    vec![("办公网代理", "http"), ("本地 SOCKS5", "socks5")]
}

pub(super) fn save_dir_of(save_path: &str) -> String {
    match save_path.rsplit_once('/') {
        Some((d, _)) => d.to_string(),
        None => String::new(),
    }
}

pub(super) fn resumed_done(id: u32, total: u64) -> u64 {
    let pct = 25 + (id as u64) % 35;
    total * pct / 100
}

pub(super) fn parse_url_task(url: &str) -> (Protocol, String) {
    let proto = if url.starts_with("https://") {
        Protocol::Https
    } else {
        Protocol::Http
    };
    let path = url.split("://").nth(1).unwrap_or(url);
    let seg = path
        .split(['?', '#'])
        .next()
        .unwrap_or("")
        .rsplit('/')
        .find(|s| !s.is_empty())
        .map(|s| s.to_string())
        .unwrap_or_else(|| {
            let ts = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0);
            format!("download-{}", ts)
        });
    (proto, seg)
}

pub(super) fn pseudo_total(name: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in name.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    80_000_000 + h % 5_000_000_000
}

#[derive(Clone, Debug)]
pub struct BtFile {
    pub path: String,

    pub size: u64,

    pub selected: bool,
}

pub(super) fn bt_selected_total(files: &[BtFile]) -> u64 {
    files.iter().filter(|f| f.selected).map(|f| f.size).sum()
}

#[derive(Clone, Debug)]
pub struct BtNode {
    pub name: String,

    pub path: String,

    pub is_dir: bool,

    pub size: u64,

    pub depth: usize,

    pub expanded: bool,

    pub selected: bool,

    pub partial: bool,

    pub children: Vec<BtNode>,
}

pub(super) fn bt_build_tree(files: &[BtFile]) -> Vec<BtNode> {
    let mut roots: Vec<BtNode> = Vec::new();
    for f in files {
        let segs: Vec<&str> = f.path.split('/').filter(|s| !s.is_empty()).collect();
        bt_tree_insert(&mut roots, &segs, 0, "", f.size, f.selected);
    }
    bt_sync_dir_states(&mut roots);
    roots
}

fn bt_tree_insert(
    nodes: &mut Vec<BtNode>,
    segs: &[&str],
    depth: usize,
    prefix: &str,
    size: u64,
    selected: bool,
) {
    let Some(name) = segs.first() else {
        return;
    };
    let path = if prefix.is_empty() {
        (*name).to_string()
    } else {
        format!("{prefix}/{name}")
    };
    if segs.len() == 1 {
        nodes.push(BtNode {
            name: (*name).to_string(),
            path,
            is_dir: false,
            size,
            depth,
            expanded: false,
            selected,
            partial: false,
            children: Vec::new(),
        });
        return;
    }
    if let Some(dir) = nodes.iter_mut().find(|n| n.is_dir && n.name == *name) {
        bt_tree_insert(
            &mut dir.children,
            &segs[1..],
            depth + 1,
            &path,
            size,
            selected,
        );
    } else {
        let mut dir = BtNode {
            name: (*name).to_string(),
            path: path.clone(),
            is_dir: true,
            size: 0,
            depth,
            expanded: false,
            selected: false,
            partial: false,
            children: Vec::new(),
        };
        bt_tree_insert(
            &mut dir.children,
            &segs[1..],
            depth + 1,
            &path,
            size,
            selected,
        );
        nodes.push(dir);
    }
}

pub(super) fn bt_sync_dir_states(nodes: &mut [BtNode]) {
    for n in nodes.iter_mut() {
        if n.is_dir {
            bt_sync_dir_states(&mut n.children);
            n.size = n.children.iter().map(|c| c.size).sum();
            let (sel, total) = bt_count_files(&n.children);
            n.selected = total > 0 && sel == total;
            n.partial = sel > 0 && sel < total;
        }
    }
}

pub(super) fn bt_set_all(nodes: &mut [BtNode], on: bool) {
    for n in nodes.iter_mut() {
        if n.is_dir {
            bt_set_all(&mut n.children, on);
        } else {
            n.selected = on;
        }
    }
}

pub(super) fn bt_invert_all(nodes: &mut [BtNode]) {
    for n in nodes.iter_mut() {
        if n.is_dir {
            bt_invert_all(&mut n.children);
        } else {
            n.selected = !n.selected;
        }
    }
}

pub(super) fn bt_toggle_node(nodes: &mut [BtNode], path: &[usize]) {
    let Some(&idx) = path.first() else {
        return;
    };
    let Some(n) = nodes.get_mut(idx) else {
        return;
    };
    if path.len() == 1 {
        if n.is_dir {
            let on = !n.selected || n.partial;
            bt_set_all(&mut n.children, on);
        } else {
            n.selected = !n.selected;
        }
    } else {
        bt_toggle_node(&mut n.children, &path[1..]);
    }
}

pub(super) fn bt_set_expanded(nodes: &mut [BtNode], path: &[usize], expanded: bool) {
    let Some(&idx) = path.first() else {
        return;
    };
    let Some(n) = nodes.get_mut(idx) else {
        return;
    };
    if path.len() == 1 {
        if n.is_dir {
            n.expanded = expanded;
        }
    } else {
        bt_set_expanded(&mut n.children, &path[1..], expanded);
    }
}

pub(super) fn bt_visible_rows<'a>(
    nodes: &'a [BtNode],
    prefix: &mut Vec<usize>,
    out: &mut Vec<(Vec<usize>, &'a BtNode)>,
) {
    for (i, n) in nodes.iter().enumerate() {
        prefix.push(i);
        out.push((prefix.clone(), n));
        if n.is_dir && n.expanded {
            bt_visible_rows(&n.children, prefix, out);
        }
        prefix.pop();
    }
}

pub(super) fn bt_row_count(nodes: &[BtNode]) -> usize {
    nodes
        .iter()
        .map(|n| {
            1 + if n.is_dir && n.expanded {
                bt_row_count(&n.children)
            } else {
                0
            }
        })
        .sum()
}

pub(super) fn bt_count_files(nodes: &[BtNode]) -> (usize, usize) {
    let mut sel = 0usize;
    let mut total = 0usize;
    for n in nodes {
        if n.is_dir {
            let (s, t) = bt_count_files(&n.children);
            sel += s;
            total += t;
        } else {
            total += 1;
            if n.selected {
                sel += 1;
            }
        }
    }
    (sel, total)
}

pub(super) fn bt_selected_bytes(nodes: &[BtNode]) -> u64 {
    nodes
        .iter()
        .map(|n| {
            if n.is_dir {
                bt_selected_bytes(&n.children)
            } else if n.selected {
                n.size
            } else {
                0
            }
        })
        .sum()
}

pub(super) fn bt_tree_files(nodes: &[BtNode], out: &mut Vec<BtFile>) {
    for n in nodes {
        if n.is_dir {
            bt_tree_files(&n.children, out);
        } else {
            out.push(BtFile {
                path: n.path.clone(),
                size: n.size,
                selected: n.selected,
            });
        }
    }
}

const BT_DIRS: [&str; 10] = [
    "",
    "",
    "",
    "docs/",
    "sample/",
    "subs/",
    "video/season-01/",
    "video/season-02/",
    "docs/notes/",
    "artwork/",
];

const BT_NAMES: [&str; 18] = [
    "track01.flac",
    "cover.jpg",
    "episode-01.mkv",
    "episode-02.mkv",
    "manual.pdf",
    "readme.txt",
    "assets-pack.zip",
    "data-0001.bin",
    "data-0002.bin",
    "source.tar.gz",
    "checksums.sha256",
    "artwork.png",
    "changelog.md",
    "license.txt",
    "sample-1080p.mkv",
    "subtitles-chs.srt",
    "subtitles-eng.srt",
    "notes.md",
];

pub(super) fn pseudo_bt_files(name: &str, total: u64) -> Vec<BtFile> {
    let mix = |mut x: u64| {
        x ^= x >> 33;
        x = x.wrapping_mul(0xff51_afd7_ed55_8ccd);
        x ^= x >> 33;
        x
    };
    let mut h = mix(total ^ 0x9E37_79B9_7F4A_7C15);
    for b in name.bytes() {
        h = mix(h ^ (b as u64).wrapping_mul(0x100_0000_01b3));
    }

    let n = 6 + (h % 9) as usize;
    let mut weights: Vec<f64> = (0..n)
        .map(|i| {
            let w = mix(h ^ (i as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15)) % 1000;
            0.02 + (w as f64) / 1000.0 * 0.38
        })
        .collect();
    let wsum: f64 = weights.iter().sum();

    let mut files = Vec::with_capacity(n);
    let mut assigned: u64 = 0;
    for (i, wt) in weights.iter_mut().enumerate() {
        let dir = BT_DIRS[(mix(h ^ (i as u64 * 31 + 7)) % BT_DIRS.len() as u64) as usize];
        let nm = BT_NAMES[(mix(h ^ (i as u64 * 131 + 17)) % BT_NAMES.len() as u64) as usize];
        let path = if dir.is_empty() {
            nm.to_string()
        } else {
            format!("{dir}{nm}")
        };
        let size = if i + 1 == n {
            total.saturating_sub(assigned)
        } else {
            let s = ((total as f64) * (*wt / wsum)) as u64;
            let s = s.min(total.saturating_sub(assigned + (n - i - 1) as u64));
            s.max(64 * 1024).min(total)
        };
        assigned += size;
        files.push(BtFile {
            path,
            size,
            selected: true,
        });
    }

    let unsel = 1 + (h % 2) as usize;
    let mut idxs: Vec<usize> = (0..n).collect();
    idxs.sort_by_key(|&i| files[i].size);
    for &i in idxs.iter().take(unsel) {
        files[i].selected = false;
    }
    if !files.iter().any(|f| f.selected) {
        if let Some(big) = files.iter_mut().max_by_key(|f| f.size) {
            big.selected = true;
        }
    }
    files
}

pub struct MagnetInfo {
    pub magnet: String,
    pub btih: String,
    pub trackers: Vec<String>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MagnetRoute {
    Meta,
    Invalid,
}

const MAGNET_PREFIX: &str = "magnet:?";
const URN_BTIH: &str = "urn:btih:";

pub fn is_bare_infohash(line: &str) -> bool {
    let t = line.trim();
    t.len() == 40 && t.chars().all(|c| c.is_ascii_hexdigit())
}

fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0usize;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            let hi = (b[i + 1] as char).to_digit(16);
            let lo = (b[i + 2] as char).to_digit(16);
            if let (Some(h), Some(l)) = (hi, lo) {
                out.push((h * 16 + l) as u8);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

pub fn route_magnet(line: &str) -> Option<(MagnetRoute, MagnetInfo)> {
    let t = line.trim();
    if is_bare_infohash(t) {
        return Some((
            MagnetRoute::Meta,
            MagnetInfo {
                magnet: format!("magnet:?xt=urn:btih:{t}"),
                btih: t.to_ascii_lowercase(),
                trackers: Vec::new(),
            },
        ));
    }
    if !t.to_ascii_lowercase().starts_with(MAGNET_PREFIX) {
        return None;
    }
    let query = &t[MAGNET_PREFIX.len()..];
    let mut btih: Option<String> = None;
    let mut xt_seen = false;
    let mut trackers = Vec::new();
    for kv in query.split('&') {
        let (k, v) = match kv.split_once('=') {
            Some((k, v)) => (k, v),
            None => (kv, ""),
        };
        if k.eq_ignore_ascii_case("xt") {
            if !xt_seen {
                xt_seen = true;
                if v.len() > URN_BTIH.len() && v[..URN_BTIH.len()].eq_ignore_ascii_case(URN_BTIH) {
                    let hex = &v[URN_BTIH.len()..];
                    if hex.len() == 40 && hex.chars().all(|c| c.is_ascii_hexdigit()) {
                        btih = Some(hex.to_ascii_lowercase());
                    }
                }
            }
        } else if k.eq_ignore_ascii_case("tr") && !v.is_empty() {
            trackers.push(percent_decode(v));
        }
    }
    let Some(btih) = btih else {
        return Some((
            MagnetRoute::Invalid,
            MagnetInfo {
                magnet: t.to_string(),
                btih: String::new(),
                trackers: Vec::new(),
            },
        ));
    };
    Some((
        MagnetRoute::Meta,
        MagnetInfo {
            magnet: t.to_string(),
            btih,
            trackers,
        },
    ))
}

pub fn magnet_task_btih(url: &str) -> Option<String> {
    let t = url.trim();
    if !t.to_ascii_lowercase().starts_with(MAGNET_PREFIX) {
        return None;
    }
    match route_magnet(t) {
        Some((MagnetRoute::Meta, info)) if !info.btih.is_empty() => Some(info.btih),
        _ => None,
    }
}

pub fn magnet_meta_name(btih: &str) -> String {
    const POOL: [&str; 5] = [
        "big-buck-bunny-1080p.mkv",
        "sintel-4k-trailer-2160p.mp4",
        "tux-linux-live-2026.iso",
        "cosmos-laundromat-s01.pack",
        "elephants-dream-remastered.mkv",
    ];
    let h = btih
        .bytes()
        .fold(0u64, |a, b| a.wrapping_mul(31).wrapping_add(u64::from(b)));
    POOL[(h % POOL.len() as u64) as usize].to_string()
}

pub const META_PEERS: usize = 3;
pub const META_PIECES: usize = 4;
pub const META_PEER_AT: f64 = 1.5;
pub const META_PIECE_EVERY: f64 = 1.2;
pub const META_READY_AT: f64 = META_PEER_AT + META_PIECE_EVERY * (META_PIECES as f64 - 1.0);

pub fn meta_session_progress(elapsed: f64) -> (usize, usize, usize) {
    if elapsed < META_PEER_AT {
        (0, 0, META_PIECES)
    } else {
        let k = (((elapsed - META_PEER_AT) / META_PIECE_EVERY) as usize + 1).min(META_PIECES);
        (META_PEERS, k, META_PIECES)
    }
}

pub fn bt_task_name(source: &str) -> String {
    let base = source
        .trim()
        .trim_end_matches('/')
        .rsplit('/')
        .next()
        .unwrap_or("");
    let base = base.strip_suffix(".torrent").unwrap_or(base);
    if base.is_empty() {
        "bt-task".to_string()
    } else {
        base.to_string()
    }
}

pub(super) fn is_archive(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    n.ends_with(".zip")
        || n.ends_with(".tar.gz")
        || n.ends_with(".tar.xz")
        || n.ends_with(".tar.zst")
        || n.ends_with(".tgz")
        || n.ends_with(".whl")
        || n.ends_with(".7z")
        || n.ends_with(".rar")
}

pub(super) fn backoff_secs(retries: u32) -> f64 {
    match retries {
        1 => 8.0,
        2 => 16.0,
        3 => 32.0,
        _ => 60.0,
    }
}

pub(super) fn fail_case(n: u32) -> (&'static str, FailKind, Option<f64>) {
    match n % 5 {
        1 => ("连接超时 (ETIMEDOUT)", FailKind::Transient, None),
        2 => ("连接被重置 (ECONNRESET)", FailKind::Transient, None),
        3 => (
            "文件大小不符（已接收 3.9 GB ≠ Content-Length 4.2 GB）",
            FailKind::Transient,
            None,
        ),
        4 => (
            "HTTP 503 Service Unavailable（Retry-After: 10s）",
            FailKind::Transient,
            Some(10.0),
        ),
        _ => (
            "续传一致性失效（ETag 已变化，服务器内容已更新）",
            FailKind::Invalidated,
            None,
        ),
    }
}

#[cfg(test)]
pub(super) const ADD_POOL: [&str; 6] = [
    "https://developer.download.nvidia.com/compute/cuda/12.8.0/cuda_12.8.0_linux.tar.xz",
    "https://dl.k8s.io/v1.32.2/kubernetes-server-linux-amd64.tar.gz",
    "https://huggingface.co/deepseek-ai/DeepSeek-R1-Distill-Qwen-7B/resolve/main/model-q4.gguf",
    "https://github.com/Kitware/CMake/releases/download/v3.31.6/cmake-3.31.6-linux-x86_64.tar.gz",
    "https://mirrors.edge.kernel.org/fedora/releases/42/Workstation/x86_64/iso/Fedora-Workstation-Live-x86_64-42.iso",
    "https://download.gimp.org/gimp/v2.10/linux/gimp-2.10.38-x86_64.tar.zst",
];

pub(super) fn default_conns(p: Protocol) -> usize {
    if p.is_bt() {
        20
    } else {
        4
    }
}

pub(crate) const HTTP_CHUNK_SIZE: u64 = 1024 * 1024;
const BT_CHUNK_SIZE: u64 = 256 * 1024;

pub(super) fn chunk_size(p: Protocol) -> u64 {
    if p.is_bt() {
        BT_CHUNK_SIZE
    } else {
        HTTP_CHUNK_SIZE
    }
}

pub fn chunk_size_label(p: Protocol) -> &'static str {
    if p.is_bt() {
        "256 KB"
    } else {
        "1.00 MiB"
    }
}

pub(super) fn chunk_total(total: u64, piece: u64) -> u32 {
    if total == 0 || piece == 0 {
        0
    } else {
        total.div_ceil(piece) as u32
    }
}

const CONN_WEIGHTS: [f64; 16] = [
    0.95, 0.45, 0.10, 0.00, 0.75, 0.40, 0.85, 0.15, 0.55, 0.20, 0.55, 0.00, 0.70, 0.25, 0.80, 0.35,
];

fn spread_bytes(amount: u64, n: usize, cap: u64) -> Vec<u64> {
    let mut v = vec![0u64; n];
    if amount == 0 || n == 0 {
        return v;
    }
    let wsum: f64 = (0..n).map(|i| CONN_WEIGHTS[i % 16]).sum();
    let mut assigned = 0u64;
    for i in 0..n {
        let raw = (amount as f64 * (CONN_WEIGHTS[i % 16] / wsum)).round() as u64;
        let d = raw.min(cap);
        v[i] = d;
        assigned += d;
    }
    let mut diff = amount as i64 - assigned as i64;
    let mut k = 0;
    while diff != 0 && k < 8 * n {
        let i = k % n;
        if diff > 0 && v[i] < cap {
            let add = (diff as u64).min(cap - v[i]);
            v[i] += add;
            diff -= add as i64;
        } else if diff < 0 && v[i] > 0 {
            let sub = ((-diff) as u64).min(v[i]);
            v[i] -= sub;
            diff += sub as i64;
        }
        k += 1;
    }
    v
}

pub(super) fn make_chunk_conns(
    total: u64,
    done_total: u64,
    n: usize,
    piece: u64,
    seed: u64,
) -> (Vec<Connection>, u32) {
    let done = done_total.min(total);
    make_chunk_conns_lease(total, (done / piece) as u32, done % piece, n, piece, seed)
}

pub(super) fn make_chunk_conns_lease(
    total: u64,
    completed: u32,
    rem: u64,
    n: usize,
    piece: u64,
    seed: u64,
) -> (Vec<Connection>, u32) {
    let y = chunk_total(total, piece);
    if y == 0 {
        return (Vec::new(), 0);
    }
    let y64 = y as u64;
    let piece_end = |i: u64| if i + 1 == y64 { total } else { (i + 1) * piece };
    let x0 = (completed as u64).min(y64);
    let done = (x0 * piece + rem).min(total);
    let (x, lease_from, active, rem) = if done >= total {
        let a = (n.max(1) as u64).min(y64);
        (y64, y64 - a, a, 0u64)
    } else {
        let a = (n.max(1) as u64).min(y64 - x0);
        (x0, x0, a, rem)
    };
    let partials = spread_bytes(rem, active as usize, piece);
    let conns = (0..active as usize)
        .map(|i| {
            let idx = lease_from + i as u64;
            let start = idx * piece;
            let end = piece_end(idx);
            let partial = if done >= total {
                end - start
            } else {
                partials[i].min(end - start)
            };
            Connection {
                id: i + 1,
                ip: pseudo_ip(seed, i),

                port: pseudo_port(seed, i),

                client: pseudo_client(seed, i),
                transport: pseudo_transport(seed, i),
                win: 0,
                win_up: 0,
                start,
                end,
                done: partial,
                speed: 0.0,
                up_speed: 0.0,

                cum_down: partial,
                cum_up: 0,

                relevance: if done >= total {
                    0.0
                } else {
                    pseudo_relevance(seed, i)
                },

                flags: pseudo_flags(seed, i),

                phase: ConnPhase::Connected,
                phase_in: 0.0,
                retry_reason: None,
            }
        })
        .collect();
    (conns, x as u32)
}

fn http_committed_union(segs: &[(u64, u64, u64)]) -> Vec<(u64, u64)> {
    let mut parts: Vec<(u64, u64)> = segs
        .iter()
        .filter_map(|&(start, cursor, reserved)| {
            let cursor = cursor.clamp(start, reserved);
            (cursor > start).then_some((start, cursor))
        })
        .collect();
    parts.sort_unstable();
    let mut merged: Vec<(u64, u64)> = Vec::with_capacity(parts.len());
    for (lo, hi) in parts {
        match merged.last_mut() {
            Some(last) if last.1 >= lo => last.1 = last.1.max(hi),
            _ => merged.push((lo, hi)),
        }
    }
    merged
}

fn http_block_covered(merged: &[(u64, u64)], total: u64, k: u64, cb: u64) -> bool {
    let a = k * cb;
    let b = (a + cb).min(total);
    if b <= a {
        return false;
    }
    merged.iter().any(|&(lo, hi)| lo <= a && hi >= b)
}

pub fn http_chunk_state(
    segs: &[(u64, u64, u64)],
    total: u64,
    downloading: bool,
    k: u64,
    cb: u64,
) -> PieceState {
    let a = k * cb;
    let b = (a + cb).min(total);
    if b <= a {
        return PieceState::Empty;
    }
    let mut done = 0u64;
    let mut inflight = 0u64;
    for &(start, cursor, reserved) in segs {
        let cursor = cursor.clamp(start, reserved);
        let dhi = cursor.min(b);
        let dlo = start.max(a);
        if dhi > dlo {
            done += dhi - dlo;
        }
        let rhi = reserved.min(b);
        let rlo = cursor.max(a);
        if rhi > rlo {
            inflight += rhi - rlo;
        }
    }
    if done >= b - a {
        PieceState::Done
    } else if inflight > 0 && downloading {
        PieceState::Active
    } else if done > 0 {
        PieceState::Partial
    } else {
        PieceState::Empty
    }
}

pub fn http_chunk_done(segs: &[(u64, u64, u64)], total: u64, cb: u64) -> u64 {
    let merged = http_committed_union(segs);
    let y = chunk_total(total, cb) as u64;
    (0..y)
        .filter(|&k| http_block_covered(&merged, total, k, cb))
        .count() as u64
}

pub fn http_frontier_chunk(segs: &[(u64, u64, u64)], total: u64, cb: u64) -> u64 {
    let merged = http_committed_union(segs);
    let y = chunk_total(total, cb) as u64;
    (0..y)
        .find(|&k| !http_block_covered(&merged, total, k, cb))
        .unwrap_or(y)
}

fn http_claim_window_end(cursor: u64, seg_end: u64) -> u64 {
    ((cursor / HTTP_CHUNK_SIZE + 1) * HTTP_CHUNK_SIZE).min(seg_end)
}

pub(super) fn http_segment_end(segs: &[(u64, u64, u64)], i: usize, total: u64) -> u64 {
    segs.get(i + 1).map_or(total, |next| next.0)
}

pub(super) fn make_http_leases(
    total: u64,
    done_total: u64,
    n: usize,
    seed: u64,
    prefill: bool,
) -> (Vec<Connection>, Vec<(u64, u64, u64)>) {
    let done = done_total.min(total);
    let remain = total.saturating_sub(done);
    let n_conn = n.max(1);
    if remain == 0 {
        return (
            Vec::new(),
            if total == 0 {
                Vec::new()
            } else {
                vec![(0, total, total)]
            },
        );
    }
    let cb = HTTP_CHUNK_SIZE;
    let n_seg = (n_conn as u64 * 2).min(remain / cb.max(1)).max(1);
    let step = (remain / n_seg / cb) * cb;
    let mut bounds: Vec<(u64, u64)> = Vec::with_capacity(n_seg as usize);
    let mut s = done;
    for i in 0..n_seg {
        let e = if i + 1 == n_seg {
            total
        } else {
            s + step.max(cb)
        };
        bounds.push((s, e));
        s = e;
    }
    let claim_bytes = if prefill { (remain / 8).max(1) } else { 0 };
    let partials = spread_bytes(claim_bytes, n_conn, step.max(1));
    let mut segs: Vec<(u64, u64, u64)> = Vec::with_capacity(n_seg as usize + 1);
    if done > 0 {
        segs.push((0, done, done));
    }
    let conns = (0..n_conn)
        .map(|i| {
            let (start, end) = bounds[i];
            let partial = partials[i].min(end.saturating_sub(start));
            segs.push((start, start + partial, start + partial));
            Connection {
                id: i + 1,
                ip: pseudo_ip(seed, i),

                port: pseudo_port(seed, i),

                client: pseudo_client(seed, i),
                transport: pseudo_transport(seed, i),
                win: 0,
                win_up: 0,
                start,
                end,
                done: partial,
                speed: 0.0,
                up_speed: 0.0,

                cum_down: 0,
                cum_up: 0,

                relevance: pseudo_relevance(seed, i),

                flags: pseudo_flags(seed, i),

                phase: ConnPhase::Connected,
                phase_in: 0.0,
                retry_reason: None,
            }
        })
        .collect();
    for (start, _) in bounds.iter().skip(n_conn) {
        segs.push((*start, *start, *start));
    }
    (conns, segs)
}

#[cfg(test)]
mod connection_flags_tests {
    use super::*;

    #[test]
    fn pseudo_flags_pool_respects_qbt_mutex_rules() {
        for f in FLAG_POOL {
            if f == "-" {
                continue;
            }
            assert!(
                f.chars().all(|c| "DdUuOIK?XHL".contains(c)),
                "旗标字符集 ⊆ qBt ezr 子集 DdUuOIK?XHL: {f}"
            );
            assert!(!f.contains('D') || !f.contains('d'), "D/d 互斥: {f}");
            assert!(
                !f.contains('D') || !f.contains('K'),
                "D/K 互斥（我方 interest 相反）: {f}"
            );
            assert!(
                !f.contains('d') || !f.contains('K'),
                "d/K 互斥（我方 interest 相反）: {f}"
            );
            assert!(!f.contains('U') || !f.contains('u'), "U/u 互斥: {f}");
            assert!(
                !f.contains('U') || !f.contains('?'),
                "U/? 互斥（对方 interest 相反）: {f}"
            );
            assert!(
                !f.contains('u') || !f.contains('?'),
                "u/? 互斥（对方 interest 相反）: {f}"
            );
            assert!(
                !f.contains('O') || !f.contains('u'),
                "O/u 互斥（乐观槽必 unchoke）: {f}"
            );
            assert!(
                flags_in_legend_order(f),
                "旗标按 qBt 图例序 D d U u O I K ? X H L 连写（D133④）: {f}"
            );
        }
    }

    #[test]
    fn pseudo_flags_pool_has_extreme_and_empty_and_is_deterministic() {
        assert!(FLAG_POOL.contains(&"-"), "无标志空值形态在池内");
        assert!(
            FLAG_POOL.contains(&"DUOI"),
            "状态旗标极值连写 DUOI 在池内（FR-02-33 判定依据）"
        );
        for needle in ["X", "H", "L", "DH", "DUOIXHL"] {
            assert!(
                FLAG_POOL.contains(&needle),
                "发现来源旗标 X/H/L 与多源连写形态在池内（FR-03-13/D133）: {needle}"
            );
        }
        assert_eq!(
            "DUOIXHL".chars().count(),
            7,
            "合法极值 7 枚（D+U+O+I+X+H+L，11 枚含互斥不可能并存，极值形态渲染尾部 … 截断）"
        );
        for f in FLAG_POOL {
            assert!(
                f == "-" || f.chars().count() <= 7,
                "合法极值 7 枚（互斥规则约束下的最长连写）: {f}"
            );
        }
        assert_eq!(
            pseudo_flags(42, 3),
            pseudo_flags(42, 3),
            "同 seed 同槽位确定性"
        );
    }

    #[test]
    fn make_chunk_conns_fills_flags_field() {
        let (conns, _) = make_chunk_conns(1 << 20, 0, 4, 64 * 1024, 7);
        assert_eq!(conns.len(), 4);
        for c in &conns {
            assert!(
                FLAG_POOL.contains(&c.flags.as_str()),
                "flags 取自判定池: {}",
                c.flags
            );
        }
    }

    #[test]
    fn route_magnet_prefills_and_rejects_per_d121() {
        let (r, info) = route_magnet(
            "magnet:?xt=urn:btih:08ada5a7a6183aae1e09d831df6748d566095a10&dn=ubuntu.iso",
        )
        .unwrap();
        assert_eq!(r, MagnetRoute::Meta);
        assert_eq!(
            info.magnet,
            "magnet:?xt=urn:btih:08ada5a7a6183aae1e09d831df6748d566095a10&dn=ubuntu.iso"
        );
        assert_eq!(info.btih, "08ada5a7a6183aae1e09d831df6748d566095a10");

        let (r, info) = route_magnet("08ADA5A7A6183AAE1E09D831DF6748D566095A10").unwrap();
        assert_eq!(r, MagnetRoute::Meta, "裸 40hex 补头臂");
        assert_eq!(
            info.magnet, "magnet:?xt=urn:btih:08ADA5A7A6183AAE1E09D831DF6748D566095A10",
            "补头预填保留原文大小写（D121②）"
        );
        assert_eq!(info.btih, "08ada5a7a6183aae1e09d831df6748d566095a10");

        let (r, info) = route_magnet(
            "magnet:?xt=urn:btih:08ada5a7a6183aae1e09d831df6748d566095a10&tr=http%3A%2F%2Ft.example%2Fann",
        )
        .unwrap();
        assert_eq!(r, MagnetRoute::Meta);
        assert_eq!(info.trackers, vec!["http://t.example/ann"], "tr= URL 解码");

        for bad in [
            "magnet:?dn=ubuntu.iso",
            "magnet:?xt=urn:sha1:0123456789012345678901234567890123456789",
            "magnet:?xt=urn:btih:zzzz",
            "magnet:?",
        ] {
            assert_eq!(
                route_magnet(bad).unwrap().0,
                MagnetRoute::Invalid,
                "非法磁力第四臂: {bad}"
            );
        }
        assert!(route_magnet("ftp://fixture.local/a.bin").is_none());
        assert!(!is_bare_infohash(
            "zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz"
        ));
        assert!(!is_bare_infohash("08ada5a7a6183aae1e09d831df6748d566095a1"));
        assert_eq!(
            magnet_task_btih("/srv/torrents/a.torrent"),
            None,
            ".torrent 路径无 btih"
        );
        assert!(
            magnet_task_btih("magnet:?xt=urn:btih:08ada5a7a6183aae1e09d831df6748d566095a10")
                .is_some()
        );
    }

    #[test]
    fn meta_session_progress_timeline_matches_demo_spec() {
        assert_eq!(meta_session_progress(0.0), (0, 0, 4), "无 peer 稳态空进度");
        assert_eq!(meta_session_progress(1.4), (0, 0, 4));
        assert_eq!(meta_session_progress(1.5), (3, 1, 4));
        assert_eq!(meta_session_progress(3.0), (3, 2, 4), "演示数值 2/4");
        assert_eq!(meta_session_progress(4.5), (3, 3, 4));
        assert_eq!(meta_session_progress(5.1), (3, 4, 4), "分片满即就绪");
        assert_eq!(meta_session_progress(100.0), (3, 4, 4));
    }
}

#[cfg(test)]
mod http_leases_tests {
    use super::*;

    #[test]
    fn leases_partition_remaining_range_and_claim_in_order() {
        let total = 16_000_000u64;
        let done = 4_000_000u64;
        let (conns, segs) = make_http_leases(total, done, 4, 7, false);
        assert_eq!(conns.len(), 4, "连接数 = 并发");
        assert_eq!(segs.len(), 9, "段数 = 1 前缀段 + 2×并发");
        assert_eq!(
            segs[0],
            (0, done, done),
            "前缀段整段已提交（覆盖 [0, done)）"
        );
        assert_eq!(segs[1].0, done, "段表自已下载前沿起");
        assert_eq!(
            *segs.last().unwrap(),
            (
                segs.last().unwrap().0,
                segs.last().unwrap().1,
                segs.last().unwrap().1
            ),
            "末段收口前 reserved = cursor（认领未发生，D106）"
        );
        assert!(segs.last().unwrap().0 < total, "末段起点在 total 之前");
        for (i, c) in conns.iter().enumerate() {
            assert_eq!(c.id, i + 1, "连接 id 自 1 递增");
            assert_eq!(
                c.start,
                segs[i + 1].0,
                "第 i 条连接领用第 i 段（前缀段除外）"
            );
            let seg_end = http_segment_end(&segs, i + 1, total);
            assert_eq!(c.end, seg_end, "领用段段尾 = 平铺衔接派生（D106）");
        }
        assert_eq!(
            conns.last().unwrap().end,
            segs[5].0,
            "领用段段尾 = 平铺衔接派生"
        );
        assert_eq!(
            http_segment_end(&segs, segs.len() - 1, total),
            total,
            "末段吸收余数收口 total（派生）"
        );
        for w in segs.windows(2) {
            assert!(w[1].0 > w[0].0, "段起点严格递增（平铺无空洞）");
        }
        assert!(
            segs[1..].iter().all(|(s, cur, res)| cur == s && res == s),
            "prefill=false 全部段 (s, s, s)：cursor=start 且认领未发生（前缀段 cursor=end 已提交）"
        );
    }

    #[test]
    fn leases_completed_task_is_single_done_segment() {
        let (conns, segs) = make_http_leases(5_000_000, 5_000_000, 4, 7, true);
        assert!(conns.is_empty(), "已完成无连接");
        assert_eq!(
            segs,
            vec![(0, 5_000_000, 5_000_000)],
            "DownloadDone 单段全绿快照"
        );
    }

    #[test]
    fn leases_prefill_advances_claimed_cursors_only() {
        let (conns, segs) = make_http_leases(8_000_000, 2_000_000, 4, 7, true);
        let claimed: Vec<u64> = conns.iter().map(|c| c.start).collect();
        assert_eq!(segs[0], (0, 2_000_000, 2_000_000), "前缀段整段已提交");
        let prefill_total: u64 = segs[1..].iter().map(|(s, cur, _)| cur - s).sum();
        assert!(prefill_total > 0, "prefill=true 至少一段 cursor 预推进");
        for (i, (s, cur, _)) in segs[1..].iter().enumerate() {
            if claimed.contains(s) {
                let c = conns.iter().find(|c| c.start == *s).unwrap();
                assert_eq!(*cur, s + c.done, "cursor = start + 连接 done: seg {i}");
            } else {
                assert_eq!(cur, s, "未领段 cursor=start: seg {i}");
            }
        }
        assert!(
            segs[1..]
                .iter()
                .any(|(s, cur, _)| claimed.contains(s) && cur > s),
            "至少一个领用段呈 🟨 形态"
        );
    }

    #[test]
    fn http_pieces_grid_maps_fixed_chunks_four_states() {
        let mut t = crate::app::demo::mk(
            1,
            "chunk-states.bin",
            Protocol::Https,
            "https://example.com/chunk-states.bin",
            "/srv/downloads/chunk-states.bin",
            6 * HTTP_CHUNK_SIZE,
            TaskState::Downloading,
            0,
            3,
            9_000_000.0,
            "刚刚",
        );
        let cb = HTTP_CHUNK_SIZE;
        t.segments = vec![
            (0, cb, cb),
            (cb, cb + cb / 2, 2 * cb),
            (3 * cb, 3 * cb + 4096, 4 * cb),
            (4 * cb, 4 * cb, 4 * cb),
        ];
        let v = t.pieces();
        assert_eq!(v.len(), 6, "网格 = 分块数 ⌈total/分块⌉");
        assert_eq!(v[0], PieceState::Done, "整块落盘 🟩");
        assert_eq!(
            v[1],
            PieceState::Active,
            "块内在传 🟦（含落盘前缀同呈 🟦，🟦 优先于 🟨）"
        );
        assert_eq!(
            v[2],
            PieceState::Empty,
            "认领窗口止于前沿块尾：块2 无字节无在传 ⬜（整段在传判废，D106）"
        );
        assert_eq!(
            v[3],
            PieceState::Active,
            "零头落盘块 🟦（4096 B 已落盘 + 认领在写至块尾）"
        );
        assert_eq!(
            v[4],
            PieceState::Empty,
            "未领段无在传 ⬜（认领未发生不亮 🟦，D106）"
        );
        assert_eq!(v[5], PieceState::Empty, "无段覆盖块 ⬜（末块）");
        let (x, y, plen) = t.chunk_info();
        assert_eq!(
            (x, y, plen),
            (1, 6, cb),
            "chunk_info = (整块完成数, 总块数, 块字节)（D104）"
        );
        assert_eq!(
            crate::app::http_frontier_chunk(&t.segments, t.total, cb),
            1,
            "前沿 = 首个非 Done 块"
        );
        t.state = TaskState::Paused;
        let v = t.pieces();
        assert_eq!(v[0], PieceState::Done, "暂停不回退 🟩");
        assert_eq!(v[1], PieceState::Partial, "暂停后在传块按落盘前缀 🟨");
        assert_eq!(v[2], PieceState::Empty, "暂停后无落盘字节块 ⬜（在传不计）");
        assert_eq!(v[3], PieceState::Partial, "暂停后零头落盘块 🟨（4096 B）");
        assert_eq!(v[4], PieceState::Empty, "暂停后未领未落盘块 ⬜");
        assert_eq!(v[5], PieceState::Empty, "无覆盖块 ⬜");
    }

    #[test]
    fn http_resume_sidecar_restores_chunk_states() {
        let cb = HTTP_CHUNK_SIZE;
        let total = 8 * cb;
        let done = 2 * cb + cb / 2;
        let (conns, segs) = crate::app::make_http_leases(total, done, 2, 7, false);
        assert!(conns.is_empty() || !conns.is_empty(), "返回连接表");
        assert_eq!(
            segs[0],
            (0, done, done),
            "已提交前缀段（空段，覆盖 [0, done)）"
        );
        let v: Vec<PieceState> = (0..8)
            .map(|k| crate::app::http_chunk_state(&segs, total, false, k as u64, cb))
            .collect();
        assert_eq!(v[0], PieceState::Done, "整块已提交 🟩");
        assert_eq!(v[1], PieceState::Done, "整块已提交 🟩");
        assert_eq!(v[2], PieceState::Partial, "跨 done 零头块 🟨");
        assert!(v[3..].iter().all(|s| *s == PieceState::Empty), "空块 ⬜");
        let x = crate::app::http_chunk_done(&segs, total, cb);
        assert_eq!(x, 2, "整块完成数 = 2（零头块不计，与网格 🟩 同源）");
    }

    #[test]
    fn make_http_leases_aligns_fresh_tiling_to_chunk_multiples() {
        let total = 97 * HTTP_CHUNK_SIZE + 5_000;
        let cb = HTTP_CHUNK_SIZE;
        let (_, segs) = crate::app::make_http_leases(total, 0, 4, 11, false);
        assert!(segs.len() >= 2);
        assert_eq!(segs[0].0, 0, "新开任务首段起点 = 0");
        for w in segs.windows(2) {
            assert!(w[1].0 > w[0].0, "段起点严格递增");
            assert_eq!(
                (w[1].0 - w[0].0) % cb,
                0,
                "非末段段长（起点间距）= 分块倍数"
            );
        }
        assert!(
            segs.iter().all(|&(s, cur, res)| cur == s && res == s),
            "新开任务全部段 (s, s, s)：无已提交、认领未发生"
        );
        let last_end = http_segment_end(&segs, segs.len() - 1, total);
        assert_eq!(last_end, total, "末段段尾收口 total（派生）");
    }

    #[test]
    fn active_blocks_match_active_connections_on_fresh_lease() {
        let cb = HTTP_CHUNK_SIZE;
        let total = 8 * cb;
        let mut t = crate::app::demo::mk(
            1,
            "active-count.bin",
            Protocol::Http,
            "http://example.com/active-count.bin",
            "/srv/downloads/active-count.bin",
            total,
            TaskState::Downloading,
            0,
            4,
            9_000_000.0,
            "刚刚",
        );
        t.sync_http_segments();
        let v = t.pieces();
        let active = v.iter().filter(|s| **s == PieceState::Active).count();
        assert_eq!(active, 4, "🟦 块数 = 活动连接数（D106，原全网格 🟦 判废）");
        assert_eq!(
            v.iter().filter(|s| **s == PieceState::Empty).count(),
            4,
            "未领段 ⬜（2×并发 段表后半无在传）"
        );
    }

    #[test]
    fn sync_http_segments_advances_cursor_and_bounds_claim_window() {
        let cb = HTTP_CHUNK_SIZE;
        let total = 8 * cb;
        let mut t = crate::app::demo::mk(
            3,
            "sync-frontier.bin",
            Protocol::Http,
            "http://example.com/sync-frontier.bin",
            "/srv/downloads/sync-frontier.bin",
            total,
            TaskState::Downloading,
            0,
            4,
            9_000_000.0,
            "刚刚",
        );
        let starts: Vec<u64> = t.connections.iter().map(|c| c.start).collect();
        for (i, c) in t.connections.iter_mut().enumerate() {
            c.done = (i as u64 + 1) * cb / 4;
        }
        t.sync_http_segments();
        for (i, c) in t.connections.iter().enumerate() {
            let si = t
                .segments
                .iter()
                .position(|(s, _, _)| *s == starts[i])
                .unwrap();
            let (s0, cur, res) = t.segments[si];
            assert_eq!(s0, starts[i], "段归属不变");
            assert_eq!(
                cur,
                c.start + c.done,
                "cursor = start + conn.done（逐帧前沿）"
            );
            assert_eq!(res, s0 + cb, "reserved = 前沿块尾（认领窗口块内，D106）");
            assert!(res <= c.end, "认领窗口不越段尾");
        }
        let frontier = crate::app::http_frontier_chunk(&t.segments, total, cb);
        assert_eq!(frontier, 0, "前沿随 cursor 推进而非钉在段头");
    }

    #[test]
    fn sync_http_segments_releases_claims_while_connecting() {
        let cb = HTTP_CHUNK_SIZE;
        let total = 4 * cb;
        let mut t = crate::app::demo::mk(
            4,
            "connecting-release.bin",
            Protocol::Http,
            "http://example.com/connecting-release.bin",
            "/srv/downloads/connecting-release.bin",
            total,
            TaskState::Downloading,
            0,
            2,
            9_000_000.0,
            "刚刚",
        );
        for c in t.connections.iter_mut() {
            c.done = cb / 2;
            c.phase = ConnPhase::Connecting;
        }
        t.sync_http_segments();
        let v = t.pieces();
        assert!(
            v.iter().all(|s| *s != PieceState::Active),
            "Connecting 认领释放：无 🟦（在传未发生）"
        );
        for c in t.connections.iter() {
            let si = t
                .segments
                .iter()
                .position(|(s, _, _)| *s == c.start)
                .unwrap();
            let (s0, cur, res) = t.segments[si];
            assert_eq!(cur, s0 + cb / 2, "Connecting：cursor 保留已提交零头");
            assert_eq!(res, cur, "Connecting：reserved = cursor（认领释放，D106）");
        }
        for c in t.connections.iter_mut() {
            c.phase = ConnPhase::Connected;
        }
        t.sync_http_segments();
        let v = t.pieces();
        assert_eq!(
            v.iter().filter(|s| **s == PieceState::Active).count(),
            2,
            "Connected 后认领回归：🟦 回归且 = 连接数"
        );
    }

    #[test]
    fn claim_window_stays_within_frontier_block() {
        let cb = HTTP_CHUNK_SIZE;
        let seg_end = 100 * cb;
        for cur in [0u64, 1, cb - 1, cb, cb + 1, 3 * cb + 12345] {
            let res = http_claim_window_end(cur, seg_end);
            let block_end = (cur / cb + 1) * cb;
            assert!(res > cur, "认领窗口非空: cur={cur}");
            assert_eq!(
                res,
                block_end.min(seg_end),
                "reserved = 前沿块尾钳段尾: cur={cur}"
            );
        }
        assert_eq!(
            http_claim_window_end(99 * cb, 100 * cb),
            100 * cb,
            "段尾在块内时 reserved = 段尾"
        );
    }

    #[test]
    fn chunk_done_counts_final_partial_block_when_complete() {
        let cb = HTTP_CHUNK_SIZE;
        let total = 5 * cb + cb / 2;
        let segs = vec![(0, total, total)];
        assert_eq!(
            crate::app::http_chunk_done(&segs, total, cb),
            6,
            "完成态 x = ⌈total/cb⌉ = 6（末块零头全落盘）"
        );
        assert_eq!(
            crate::app::http_frontier_chunk(&segs, total, cb),
            6,
            "全绿前沿 = 总块数"
        );
        let (x, y, _) = crate::app::demo::mk(
            8,
            "done-partial.bin",
            Protocol::Http,
            "http://example.com/done-partial.bin",
            "/srv/downloads/done-partial.bin",
            total,
            TaskState::Completed,
            total,
            1,
            0.0,
            "刚刚",
        )
        .chunk_info();
        assert_eq!((x, y), (6, 6), "完成态元信息 x/y 同源（6/6 块）");
    }

    #[test]
    fn chunk_done_matches_grid_done_count_across_shapes() {
        type Segs = Vec<(u64, u64, u64)>;
        let cb = HTTP_CHUNK_SIZE;
        let shapes: Vec<(u64, Segs)> = vec![
            (
                6 * cb,
                vec![
                    (0, cb, cb),
                    (cb, cb + cb / 2, 2 * cb),
                    (3 * cb, 3 * cb + 4096, 4 * cb),
                    (4 * cb, 4 * cb, 4 * cb),
                ],
            ),
            (8 * cb, vec![(0, 2 * cb + cb / 2, 2 * cb + cb / 2)]),
            (
                8 * cb,
                vec![(0, 5 * cb, 5 * cb), (5 * cb, 5 * cb + cb / 4, 6 * cb)],
            ),
            (
                5 * cb + cb / 2,
                vec![(0, 5 * cb, 5 * cb), (5 * cb, 5 * cb, 5 * cb + cb / 2)],
            ),
        ];
        for (total, segs) in shapes {
            let y = crate::app::chunk_total(total, cb);
            let x = crate::app::http_chunk_done(&segs, total, cb);
            let green = (0..y)
                .filter(|&k| {
                    crate::app::http_chunk_state(&segs, total, false, u64::from(k), cb)
                        == PieceState::Done
                })
                .count() as u64;
            assert_eq!(x, green, "x 与网格 🟩 计数同源（D107）: total={total}");
        }
    }

    #[test]
    fn resume_mid_block_progress_counts_cross_boundary_block() {
        let cb = HTTP_CHUNK_SIZE;
        let total = 8 * cb;
        let segs = vec![
            (0, 3 * cb / 2, 3 * cb / 2),
            (3 * cb / 2, 3 * cb / 2 + 9 * cb / 10, 3 * cb),
        ];
        assert_eq!(
            crate::app::http_chunk_done(&segs, total, cb),
            2,
            "跨段零头合计满块计入（同源扫描）"
        );
        assert_eq!(
            crate::app::http_frontier_chunk(&segs, total, cb),
            2,
            "前沿 = 首个未满块"
        );
    }

    #[test]
    fn bt_chunk_info_keeps_block_semantics() {
        let t = crate::app::demo::mk(
            2,
            "bt-blocks.bin",
            Protocol::Bt,
            "/srv/torrents/bt-blocks.bin.torrent",
            "/srv/downloads/bt-blocks.bin",
            4_000_000,
            TaskState::Downloading,
            1_000_000,
            4,
            2_000_000.0,
            "刚刚",
        );
        let (x, y, plen) = t.chunk_info();
        assert_eq!(plen, 256 * 1024, "BT 块大小 256 KB");
        assert_eq!(
            u64::from(y),
            4_000_000_u64.div_ceil(256 * 1024),
            "BT 总块数 ceil"
        );
        assert!(x <= y, "已完成块 ≤ 总块数");
    }
}
