use std::collections::{HashMap, HashSet};
use std::net::IpAddr;
use std::sync::Arc;
use std::time::Duration;

use tokio::sync::mpsc;

use super::{addr_sock, PartialPieces};
#[cfg(test)]
use crate::engine::flags_case;
use crate::engine::BtConnView;
use crate::model::PeerTransport;
use crate::pieces::PieceMap;
use crate::throttle::Throttle;
use crate::{peer, REQUEST_BLOCK_LEN};

pub(super) const PIPELINE_QUEUE_TIME_SECS: u64 = 3;

pub(super) const PIPELINE_MIN: usize = 2;

pub(super) const PIPELINE_SLOW_START_SLACK_BYTES: u64 = 5000;

pub(super) fn ema_target(ema_rate_bps: u64, cap: usize) -> usize {
    let want = (PIPELINE_QUEUE_TIME_SECS * ema_rate_bps / u64::from(REQUEST_BLOCK_LEN)) as usize;
    want.max(PIPELINE_MIN).min(cap).max(1)
}

pub(super) fn tick_pipeline(st: &mut ConnStat, now: std::time::Instant, cap: usize) {
    let dt_ms = now.duration_since(st.pipe_sample.1).as_millis() as u64;
    let dt_ms = dt_ms.max(1);
    let sample = st
        .cum_down
        .saturating_sub(st.pipe_sample.0)
        .saturating_mul(1000)
        / dt_ms;
    st.pipe_ema = st.pipe_ema * 4 / 5 + sample / 5;
    st.pipe_sample = (st.cum_down, now);
    if st.pipe_slow_start {
        let cur = st.cum_down.saturating_sub(st.tick_prev_down);
        if !st.peer_choking
            && st.pipe_last_second > 0
            && st.pipe_last_second + PIPELINE_SLOW_START_SLACK_BYTES >= cur
        {
            st.pipe_slow_start = false;
        }
        st.pipe_last_second = cur;
    } else {
        st.pipe_target = ema_target(st.pipe_ema, cap);
    }
    st.tick_prev_down = st.cum_down;
}

pub(super) struct DlFlow {
    pub(super) global: Arc<Throttle>,
    pub(super) task: Arc<Throttle>,
}

pub(super) enum PeerIn {
    Connected {
        client: String,
        peer_id: [u8; 20],
        out: mpsc::Sender<PeerOut>,
        ext_metadata: bool,
        fast: bool,
        v2: bool,
        utp: bool,
    },
    Msg(peer::PeerMsg),
    Closed {
        reason: String,
    },
    ProtocolViolation,
}

#[derive(Debug)]
pub(super) enum PeerOut {
    Send(peer::PeerMsg),
    Drop,
}

pub(super) struct ConnStat {
    pub(super) peer_out: mpsc::Sender<PeerOut>,
    pub(super) addr: String,
    pub(super) protocol: PeerTransport,
    pub(super) client: String,
    pub(super) peer_id: Option<[u8; 20]>,
    /// 对端扩展握手 p 字段声明的监听端口（入连 PEX 转发资格与端口口径，
    /// libtorrent ut_pex.cpp send_peer / tick pi->port 同源）。
    pub(super) listen_port: Option<u16>,
    /// 收到的 ut_pex 消息时刻环形窗（容量 10）：60s 窗内第 11 条即判洪泛
    /// （libtorrent ut_pex_peer_plugin m_last_pex 环 + too_frequent_pex 同源）。
    pub(super) pex_recv_hist: std::collections::VecDeque<std::time::Instant>,
    pub(super) has: HashSet<u32>,
    pub(super) inflight: HashMap<(u32, u32), (u32, std::time::Instant)>,
    pub(super) peer_choking: bool,
    pub(super) am_choking: bool,
    pub(super) peer_interested: bool,
    pub(super) inbound: bool,
    pub(super) fast: bool,
    pub(super) ext_map: HashMap<String, u8>,
    pub(super) pex_hello_sent: bool,
    pub(super) allowed_fast: HashSet<u32>,
    pub(super) declared_fast: HashSet<u32>,
    pub(super) sources: PeerSources,
    pub(super) tit_prev: (u64, std::time::Instant),
    pub(super) cum_down: u64,
    pub(super) cum_up: u64,
    pub(super) down_window: (u64, std::time::Instant),
    pub(super) up_window: (u64, std::time::Instant),
    pub(super) idle_check: (u64, u64, std::time::Instant),
    pub(super) pipe_target: usize,
    pub(super) pipe_slow_start: bool,
    pub(super) pipe_ema: u64,
    pub(super) pipe_sample: (u64, std::time::Instant),
    pub(super) tick_prev_down: u64,
    pub(super) pipe_last_second: u64,
    pub(super) connected_at: std::time::Instant,
    pub(super) bad_pieces: u32,
    pub(super) invalid_requests: u32,
    pub(super) v2: bool,
    /// 本连接经 PEX 喂给我们的对端集合（libtorrent ut_pex_peer_store::m_peers
    /// 同源）：find_introducer 按「该连接引入过失败目标」择优选中继。
    pub(super) pex_introduced: HashSet<(IpAddr, u16)>,
}

impl ConnStat {
    pub(super) fn speed(cur: &(u64, std::time::Instant), cum: u64) -> f64 {
        let dt = cur.1.elapsed().as_secs_f64();
        if dt <= 0.0 {
            return 0.0;
        }
        (cum.saturating_sub(cur.0)) as f64 / dt
    }
}

pub(super) struct PeerCandidate {
    pub(super) fails: u32,
    pub(super) last_try: Option<std::time::Instant>,
    pub(super) sources: PeerSources,
    /// PEX 旗标 bit3（0x08，libtorrent peer_list.cpp 同源）：该对端声明支持
    /// ut_holepunch——出连失败触发 rendezvous 的前置闸门。
    pub(super) supports_holepunch: bool,
    /// PEX 旗标 bit2（0x04，pex_flags.hpp pex_utp 同源）：该对端声明支持 uTP
    /// ——出连「先试 uTP（UDP），失败回退 TCP」（操作者钦定 phase-04 口径）
    /// 与 holepunch Connect 直连传输选择的前置。
    pub(super) supports_utp: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct PeerSources(pub(super) u8);

impl PeerSources {
    pub(super) const TRACKER: PeerSources = PeerSources(1 << 0);
    pub(super) const DHT: PeerSources = PeerSources(1 << 1);
    pub(super) const PEX: PeerSources = PeerSources(1 << 2);
    pub(super) const LSD: PeerSources = PeerSources(1 << 3);

    pub(super) fn merge(&mut self, other: PeerSources) {
        self.0 |= other.0;
    }

    pub(super) fn has(&self, other: PeerSources) -> bool {
        self.0 & other.0 != 0
    }

    #[allow(dead_code)]
    pub(super) fn is_empty(&self) -> bool {
        self.0 == 0
    }
}

/// 全引擎共享的选片缓存：增量维护「多少 peer 报有」并按稀有度缓存
/// 排序结果。逐块 refill 只走缓存 O(小)，不再每块全量重算
/// availability（O(Σ|has|)）+ 全排序（O(P log P)）——真实大种子
/// （数万 piece）下曾把引擎任务 CPU 打满，socket 读取被饿死，速度
/// 塌到 100KB/s 以下（loopback 小 payload 基准测不出）。
pub(super) struct PieceOrderCache {
    pub(super) avail: HashMap<u32, usize>,
    pub(super) order: Vec<u32>,
    pub(super) dirty: bool,
    pub(super) sequential: bool,
    pub(super) suspended: bool,
}

impl PieceOrderCache {
    pub(super) fn new() -> Self {
        Self {
            avail: HashMap::new(),
            order: Vec::new(),
            dirty: true,
            sequential: false,
            suspended: false,
        }
    }

    pub(super) fn peer_gained(&mut self, p: u32) {
        *self.avail.entry(p).or_insert(0) += 1;
        self.dirty = true;
    }

    pub(super) fn peer_lost(&mut self, p: u32) {
        if let Some(c) = self.avail.get_mut(&p) {
            *c = c.saturating_sub(1);
            self.dirty = true;
        }
    }

    pub(super) fn rebuild(&mut self, pmap: &PieceMap) {
        let mut v: Vec<u32> = pmap
            .covered_pieces()
            .iter()
            .copied()
            .filter(|&p| self.avail.get(&p).copied().unwrap_or(0) > 0)
            .collect();
        if self.sequential {
            v.sort_unstable();
        } else {
            static ROUND: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
            let seed = ROUND.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            v.sort_by_key(|&p| (self.avail.get(&p).copied().unwrap_or(0), jitter(p, seed)));
        }
        self.order = v;
        self.dirty = false;
    }
}

/// 逐块 refill 的访问序：partial piece（按已收块数降序）优先，
/// 之后按缓存 order（稀有度+jitter）；done/无报有/已在 partial 阶段
/// 覆盖的 piece 跳过。与旧 order_wanted 的 partial-first 项同义。
pub(super) fn refill_visit_order(
    st_has: &HashSet<u32>,
    done: &HashSet<u32>,
    partial: &PartialPieces,
    cache_order: &[u32],
) -> Vec<u32> {
    let mut partials: Vec<u32> = partial
        .keys()
        .copied()
        .filter(|p| !done.contains(p) && st_has.contains(p))
        .collect();
    partials.sort_by_key(|&p| std::cmp::Reverse(partial.get(&p).map_or(0, |b| b.len())));
    partials
        .into_iter()
        .chain(
            cache_order
                .iter()
                .copied()
                .filter(|p| !partial.contains_key(p) && !done.contains(p) && st_has.contains(p)),
        )
        .collect()
}

pub(super) fn progress_emit_due(
    last_emit: std::time::Instant,
    now: std::time::Instant,
    min_interval_ms: u64,
) -> bool {
    now.duration_since(last_emit) >= Duration::from_millis(min_interval_ms)
}

pub(super) fn refresh_idle(st: &mut ConnStat, now: std::time::Instant) {
    if st.cum_down != st.idle_check.0 || st.cum_up != st.idle_check.1 {
        st.idle_check = (st.cum_down, st.cum_up, now);
    }
}

pub(super) fn idle_evict_due(st: &ConnStat, now: std::time::Instant, idle_secs: u64) -> bool {
    (st.cum_down, st.cum_up) == (st.idle_check.0, st.idle_check.1)
        && now.duration_since(st.idle_check.2).as_secs() >= idle_secs
}

pub(super) fn inbound_admitted(
    conns: &HashMap<usize, ConnStat>,
    addr: (IpAddr, u16),
    cap: usize,
) -> bool {
    conns.len() < cap && !conns.values().any(|st| addr_sock(&st.addr) == Some(addr))
}

/// piece 的伪随机权重：同一 (piece, seed) 恒定不变。
/// 排序键在单次排序内必须稳定，否则 sort_by_key 的 total order
/// 前提被破坏（panic: user-provided comparison function does not
/// correctly implement a total order）。
pub(super) fn jitter(piece: u32, seed: u64) -> u64 {
    let mut x = u64::from(piece).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ seed.rotate_left(17);
    x ^= x >> 33;
    x = x.wrapping_mul(0xFF51_AFD7_ED55_8CCD);
    x ^= x >> 33;
    x
}

impl PeerCandidate {
    pub(super) fn cooldown_ok(&self, base_secs: u64, cap_secs: u64) -> bool {
        match self.last_try {
            None => true,
            Some(t) => {
                let backoff = (base_secs << self.fails.min(5)).min(cap_secs);
                std::time::Instant::now().duration_since(t).as_secs() >= backoff
            }
        }
    }
}

pub(super) fn new_conn_stat(addr: String) -> ConnStat {
    new_conn_stat_with(addr, PeerTransport::Tcp)
}

pub(super) fn new_conn_stat_with(addr: String, protocol: PeerTransport) -> ConnStat {
    let (dummy_tx, _dummy_rx) = mpsc::channel(1);
    ConnStat {
        peer_out: dummy_tx,
        addr,
        protocol,
        client: String::new(),
        peer_id: None,
        listen_port: None,
        pex_recv_hist: std::collections::VecDeque::new(),
        has: HashSet::new(),
        inflight: HashMap::new(),
        peer_choking: true,
        am_choking: true,
        peer_interested: false,
        inbound: false,
        fast: false,
        v2: false,
        pex_introduced: HashSet::new(),
        ext_map: HashMap::new(),
        pex_hello_sent: false,
        allowed_fast: HashSet::new(),
        declared_fast: HashSet::new(),
        sources: PeerSources::default(),
        tit_prev: (0, std::time::Instant::now()),
        cum_down: 0,
        cum_up: 0,
        down_window: (0, std::time::Instant::now()),
        up_window: (0, std::time::Instant::now()),
        idle_check: (0, 0, std::time::Instant::now()),
        pipe_target: 4,
        pipe_slow_start: true,
        pipe_ema: 0,
        pipe_sample: (0, std::time::Instant::now()),
        tick_prev_down: 0,
        pipe_last_second: 0,
        connected_at: std::time::Instant::now(),
        bad_pieces: 0,
        invalid_requests: 0,
    }
}

pub(super) fn conn_flags(
    st: &ConnStat,
    covered: &[u32],
    done: &HashSet<u32>,
    optimistic_slot: Option<usize>,
    conn_id: usize,
) -> String {
    let we_want = covered
        .iter()
        .any(|&p| !done.contains(&p) && st.has.contains(&p));
    let download = match (we_want, st.peer_choking) {
        (true, false) => Some('D'),
        (true, true) => Some('d'),
        _ => None,
    };
    let upload = match (st.peer_interested, st.am_choking) {
        (true, false) => Some('U'),
        (true, true) => Some('u'),
        _ => None,
    };
    let idle = match (we_want, st.peer_choking) {
        (false, false) => Some('K'),
        _ => None,
    };
    let uninterested = match (st.am_choking, st.peer_interested) {
        (false, false) => Some('?'),
        _ => None,
    };
    let flags: String = [
        download,
        upload,
        (optimistic_slot == Some(conn_id)).then_some('O'),
        st.inbound.then_some('I'),
        idle,
        uninterested,
        st.sources.has(PeerSources::PEX).then_some('X'),
        st.sources.has(PeerSources::DHT).then_some('H'),
        st.sources.has(PeerSources::LSD).then_some('L'),
    ]
    .into_iter()
    .flatten()
    .collect();
    if flags.is_empty() {
        "-".to_string()
    } else {
        flags
    }
}

/// 种子健康度（FR-02-37）：qBt Availability / libtorrent distributed_copies
/// 同源。公式（D74 钦定口径）：每 piece 持有者计数 = 连接的非种子 peer 持有
/// 记 1 + 本端已有记 1；健康度 = 计数最小值 + 连接种子数 +（计数超出最小值
/// 的 piece 数 ÷ 总 piece 数）。连接 = 已握手连接（位图未知不计入，与并发
/// panel 显示口径一致）。
pub(super) fn distributed_copies(
    conns: &HashMap<usize, ConnStat>,
    covered: &[u32],
    done: &HashSet<u32>,
) -> f64 {
    if covered.is_empty() {
        return 0.0;
    }
    let known: Vec<(usize, &ConnStat)> = conns
        .iter()
        .filter(|(_, st)| st.peer_id.is_some())
        .map(|(cid, st)| (*cid, st))
        .collect();
    let seeds: HashSet<usize> = known
        .iter()
        .filter(|(_, st)| {
            st.has.len() >= covered.len() && covered.iter().all(|p| st.has.contains(p))
        })
        .map(|(cid, _)| *cid)
        .collect();
    let mut counts = vec![0usize; covered.len()];
    for (i, p) in covered.iter().enumerate() {
        let mut c = usize::from(done.contains(p));
        for (cid, st) in &known {
            if !seeds.contains(cid) && st.has.contains(p) {
                c += 1;
            }
        }
        counts[i] = c;
    }
    let min_c = counts.iter().copied().min().unwrap_or(0);
    let extra = counts.iter().filter(|c| **c > min_c).count();
    (min_c + seeds.len()) as f64 + extra as f64 / covered.len() as f64
}

pub(super) fn conn_views(
    conns: &mut HashMap<usize, ConnStat>,
    covered: &[u32],
    done: &HashSet<u32>,
    optimistic_slot: Option<usize>,
) -> (Vec<BtConnView>, f64) {
    let now = std::time::Instant::now();
    let mut views = Vec::with_capacity(conns.len());
    // 本端缺失 piece 集（FR-02-36 相关度分母）：covered − done。
    let missing: HashSet<u32> = covered
        .iter()
        .copied()
        .filter(|p| !done.contains(p))
        .collect();
    for (cid, st) in conns.iter_mut() {
        // 握手未完成（peer_id 未知）的连接不进并发 panel：对方交叉拨入
        // （我们出连的同时对方也拨入）在握手完成前会以同 IP 挂在表里，
        // 渲染出来就是「同一 peer 两行」，且客户端会周期性重拨使该窗口
        // 反复出现。并发 panel 只展示已建立（握手完成）的连接。
        if st.peer_id.is_none() {
            continue;
        }
        let seeder = !covered.is_empty()
            && st.has.len() >= covered.len()
            && covered.iter().all(|p| st.has.contains(p));
        // 相关度（FR-02-36，qBt PeerInfo::calcRelevance 同源）=
        // （对端拥有 ∧ 本端缺失的 piece 数）÷（本端缺失 piece 总数）；
        // 本端无缺失（做种中/已完成下载）时恒 0。
        let relevance = if missing.is_empty() {
            0.0
        } else {
            let overlap = st.has.iter().filter(|p| missing.contains(*p)).count();
            overlap as f64 / missing.len() as f64
        };
        let down_speed = ConnStat::speed(&st.down_window, st.cum_down);
        let up_speed = ConnStat::speed(&st.up_window, st.cum_up);
        st.down_window = (st.cum_down, now);
        st.up_window = (st.cum_up, now);
        views.push(BtConnView {
            id: *cid,
            addr: st.addr.clone(),
            protocol: st.protocol.label().to_string(),
            down_speed,
            cum_down: st.cum_down,
            up_speed,
            cum_up: st.cum_up,
            client: st.client.clone(),
            seeder,
            flags: conn_flags(st, covered, done, optimistic_slot, *cid),
            relevance,
        });
    }
    views.sort_unstable_by_key(|v| v.id);
    let availability = distributed_copies(conns, covered, done);
    (views, availability)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::super::apply_choker;
    use super::*;
    use crate::model::BtFile;

    #[test]
    fn picker_prefers_partial_piece_closest_to_completion() {
        let mut partial: PartialPieces = HashMap::new();
        partial.insert(3, BTreeMap::from([(0u32, vec![0u8; 16])]));
        let has: HashSet<u32> = HashSet::from([1, 3]);
        let done: HashSet<u32> = HashSet::new();
        let visit = refill_visit_order(&has, &done, &partial, &[1, 3]);
        assert_eq!(
            visit.first(),
            Some(&3),
            "部分到达的 piece 优先（尽管它在缓存序中靠后）"
        );
    }

    #[test]
    fn idle_conn_without_progress_evicted_after_threshold() {
        let now = std::time::Instant::now();
        let mut st = new_conn_stat("10.0.0.9:1".into());
        st.idle_check = (0, 0, now - std::time::Duration::from_secs(61));
        assert!(
            idle_evict_due(&st, now, 60),
            "零流量 60s 的连接到置换点（同 IP 无用 peer 挡住有价值 seeder 的根因）"
        );
        st.cum_down = 4096;
        refresh_idle(&mut st, now);
        assert!(!idle_evict_due(&st, now, 60), "有字节进账的连接不置换");
        let stale_cum = st.cum_down;
        st.idle_check = (stale_cum, 0, now - std::time::Duration::from_secs(61));
        assert!(
            idle_evict_due(&st, now, 60),
            "有历史进账但 60s 无新增的连接到置换点"
        );
        let fresh = new_conn_stat("10.0.0.9:2".into());
        assert!(!idle_evict_due(&fresh, now, 60), "新连接不置换");
    }

    #[test]
    fn upload_served_peer_not_idle_evicted() {
        let now = std::time::Instant::now();
        let mut st = new_conn_stat("10.0.0.9:3".into());
        st.cum_down = 0;
        st.cum_up = 512 * 1024;
        refresh_idle(&mut st, now);
        assert!(
            !idle_evict_due(&st, now, 60),
            "持续拉取（我方有上传）的连接不置换——leech 封禁窗（D67 alive≥120s）可达"
        );
        st.idle_check = (
            st.cum_down,
            st.cum_up,
            now - std::time::Duration::from_secs(61),
        );
        assert!(
            idle_evict_due(&st, now, 60),
            "双向流量均冻结 60s 的连接到置换点"
        );
    }

    #[test]
    fn inbound_admitted_blocks_same_endpoint_and_cap() {
        let mut conns: HashMap<usize, ConnStat> = HashMap::new();
        conns.insert(1, new_conn_stat("127.0.0.1:17903".into()));
        let same_ep: (IpAddr, u16) = ("127.0.0.1".parse().unwrap(), 17903);
        assert!(
            !inbound_admitted(&conns, same_ep, 28),
            "同端点已有连接时入连拒绝"
        );
        let same_ip_other_port: (IpAddr, u16) = ("127.0.0.1".parse().unwrap(), 55555);
        assert!(
            inbound_admitted(&conns, same_ip_other_port, 28),
            "同 IP 不同端口入连放行（多客户端一台机/NAT 共享出口场景）"
        );
        let other: (IpAddr, u16) = ("10.0.0.8".parse().unwrap(), 1234);
        assert!(inbound_admitted(&conns, other, 28), "不同 IP 入连放行");
        assert!(!inbound_admitted(&conns, other, 1), "容量满时入连拒绝");
        let unparseable = new_conn_stat("未知地址".into());
        conns.insert(2, unparseable);
        assert!(
            inbound_admitted(&conns, other, 28),
            "地址不可解析的既有连接不参与端点判定"
        );
    }

    #[test]
    fn picker_rarest_first_among_equally_partial() {
        let files = vec![BtFile {
            path: "a.bin".into(),
            size: 320 * 1024,
            selected: true,
        }];
        let pmap = PieceMap::new(&files, 32 * 1024);
        let mut cache = PieceOrderCache::new();
        cache.peer_gained(7);
        cache.peer_gained(9);
        cache.peer_gained(7);
        cache.peer_gained(7);
        cache.rebuild(&pmap);
        let pos = |p: u32| cache.order.iter().position(|&x| x == p).unwrap();
        assert!(
            pos(9) < pos(7),
            "稀有度低（副本少）的 piece 先选：9（1 份）在 7（3 份）前"
        );
    }

    #[test]
    fn jitter_is_deterministic_per_seed() {
        assert_eq!(jitter(7, 42), jitter(7, 42), "同 (piece, seed) 键必须恒定");
        assert_ne!(jitter(7, 1), jitter(7, 2), "不同种子应产生不同键");
    }

    #[test]
    fn piece_order_cache_dirty_on_gain_and_loss() {
        let files = vec![BtFile {
            path: "a.bin".into(),
            size: 64 * 1024,
            selected: true,
        }];
        let pmap = PieceMap::new(&files, 32 * 1024);
        let mut cache = PieceOrderCache::new();
        assert!(cache.dirty, "初始即待重建");
        cache.rebuild(&pmap);
        assert!(!cache.dirty, "重建后干净");
        assert!(cache.order.is_empty(), "无人报有的 piece 不进 order");
        cache.peer_gained(1);
        assert!(cache.dirty, "Have/Bitfield 报有必须标脏");
        cache.rebuild(&pmap);
        assert_eq!(cache.order, vec![1], "重建后纳入新报有 piece");
        cache.peer_lost(1);
        assert!(cache.dirty, "连接关闭失去报有必须标脏");
        cache.rebuild(&pmap);
        assert!(cache.order.is_empty(), "失去最后报有者后退出 order");
    }

    #[test]
    fn piece_order_cache_sequential_mode_sorts_by_index() {
        // FR-02-39/D76：顺序臂按 piece 索引升序线性领用，稀有度不再参与排序。
        let files = vec![BtFile {
            path: "a.bin".into(),
            size: 96 * 1024,
            selected: true,
        }];
        let pmap = PieceMap::new(&files, 32 * 1024);
        let mut cache = PieceOrderCache::new();
        cache.sequential = true;
        for p in [2u32, 0, 1] {
            cache.peer_gained(p);
        }
        cache.peer_gained(1);
        cache.peer_gained(1);
        cache.rebuild(&pmap);
        assert_eq!(
            cache.order,
            vec![0, 1, 2],
            "顺序臂按索引升序（与稀有度无关）"
        );
        cache.sequential = false;
        cache.dirty = true;
        cache.rebuild(&pmap);
        let pos = |p: u32| cache.order.iter().position(|&x| x == p).unwrap();
        assert!(
            pos(1) > pos(0) && pos(1) > pos(2),
            "取消勾选恢复 rarest-first（报有最多者最后领用）"
        );
    }

    #[test]
    fn piece_order_cache_rebuild_rarest_first() {
        let files = vec![BtFile {
            path: "a.bin".into(),
            size: 96 * 1024,
            selected: true,
        }];
        let pmap = PieceMap::new(&files, 32 * 1024);
        let mut cache = PieceOrderCache::new();
        for p in [0u32, 1, 2] {
            cache.peer_gained(p);
        }
        cache.peer_gained(1);
        cache.peer_gained(1);
        cache.rebuild(&pmap);
        let pos = |p: u32| cache.order.iter().position(|&x| x == p).unwrap();
        assert_eq!(cache.order.len(), 3, "全部报有 piece 在 order 中");
        assert!(
            pos(0) < pos(1) && pos(2) < pos(1),
            "副本最少的 piece 先于 3 副本的 piece"
        );
    }

    #[test]
    fn piece_order_cache_rebuild_is_permutation_of_covered() {
        let files = vec![BtFile {
            path: "a.bin".into(),
            size: 256 * 1024,
            selected: true,
        }];
        let pmap = PieceMap::new(&files, 32 * 1024);
        let mut cache = PieceOrderCache::new();
        for p in pmap.covered_pieces().iter().copied() {
            cache.peer_gained(p);
        }
        cache.rebuild(&pmap);
        let mut as_multiset = cache.order.clone();
        as_multiset.sort_unstable();
        assert_eq!(
            as_multiset,
            pmap.covered_pieces().to_vec(),
            "重建结果是 covered pieces 的排列（比较器 total order，大输入不 panic）"
        );
    }

    #[test]
    fn refill_visit_order_partial_first_then_cache_order() {
        let partial: PartialPieces = HashMap::from([
            (
                3u32,
                BTreeMap::from([(0u32, vec![0u8; 16]), (16384u32, vec![0u8; 16])]),
            ),
            (5u32, BTreeMap::from([(0u32, vec![0u8; 16])])),
        ]);
        let done: HashSet<u32> = HashSet::from([9]);
        let has: HashSet<u32> = HashSet::from([3, 5, 7, 9]);
        let cache_order = vec![9u32, 7, 5, 3];
        let visit = refill_visit_order(&has, &done, &partial, &cache_order);
        assert_eq!(
            visit,
            vec![3, 5, 7],
            "partial 优先（3 已收 2 块 > 5 的 1 块），缓存序跳过 partial/done"
        );
    }

    #[test]
    fn ema_target_floor_cap_and_rate_scaling() {
        assert_eq!(
            ema_target(0, 512),
            2,
            "零速率取下限 2（libtorrent min_request_queue）"
        );
        assert_eq!(ema_target(16_384, 512), 3, "3s × 16KiB/s ÷ 16KiB = 3");
        assert_eq!(
            ema_target(2_621_440, 512),
            480,
            "3s × 2.5MiB/s ÷ 16KiB = 480"
        );
        assert_eq!(ema_target(52_428_800, 512), 512, "高速率钳上限");
        assert_eq!(ema_target(2_621_440, 64), 64, "上限钳制生效");
        assert_eq!(ema_target(2_621_440, 1), 1, "极小上限不被抬升且不 panic");
    }

    #[test]
    fn tick_pipeline_slow_start_grows_and_exits_at_plateau() {
        let mut st = new_conn_stat("10.0.0.1:51413".into());
        let mut t = std::time::Instant::now();
        tick_pipeline(&mut st, t, 512);
        assert_eq!(
            st.pipe_target, 4,
            "首个 tick 无进账不退 slow-start（初始深度 = libtorrent 成员初始化 4）"
        );
        assert!(st.pipe_slow_start);
        t += Duration::from_secs(1);
        st.cum_down = 300_000;
        tick_pipeline(&mut st, t, 512);
        assert!(
            st.pipe_slow_start,
            "首秒有进账但无上一秒样本不退 slow-start"
        );
        t += Duration::from_secs(1);
        st.cum_down = 700_000;
        tick_pipeline(&mut st, t, 512);
        assert!(
            st.pipe_slow_start,
            "400KB > 300KB 仍在增长，slow-start 继续"
        );
        st.peer_choking = true;
        t += Duration::from_secs(1);
        st.cum_down = 703_000;
        tick_pipeline(&mut st, t, 512);
        assert!(
            st.pipe_slow_start,
            "choke 期间停滞不触发退出口径（对齐 libtorrent !m_peer_choked）"
        );
        st.peer_choking = false;
        t += Duration::from_secs(1);
        st.cum_down = 704_000;
        tick_pipeline(&mut st, t, 512);
        assert!(
            !st.pipe_slow_start,
            "未 choke 且增长停滞（1KB ≤ 3KB+5KB）退出 slow-start"
        );
        let ema_after = st.pipe_ema;
        t += Duration::from_secs(1);
        st.cum_down += 2_621_440;
        tick_pipeline(&mut st, t, 512);
        assert_eq!(
            st.pipe_target,
            ema_target(ema_after * 4 / 5 + 2_621_440 / 5, 512),
            "退出后目标 = 3s × EMA ÷ 16KiB（整数均值口径同 libtorrent stat_channel）"
        );
    }

    #[test]
    fn tick_pipeline_ema_stable_under_ui_snapshot_resets() {
        let mut st = new_conn_stat("10.0.0.1:51413".into());
        st.pipe_slow_start = false;
        st.pipe_ema = 2_621_440;
        let mut t = std::time::Instant::now();
        t += Duration::from_secs(1);
        st.cum_down += 2_621_440;
        tick_pipeline(&mut st, t, 512);
        st.down_window = (st.cum_down, t);
        assert_eq!(
            st.pipe_target, 480,
            "稳态 2.5MiB/s → 3s 队列深度 480；UI 快照重置 down_window 不影响管线口径"
        );
        t += Duration::from_secs(1);
        tick_pipeline(&mut st, t, 512);
        st.down_window = (st.cum_down, t);
        assert_eq!(
            st.pipe_target, 384,
            "单秒断流只衰减 1/5（480→384），不再随 UI 窗口重置塌向下限"
        );
    }

    #[test]
    fn progress_emit_due_throttles_bursts() {
        let t0 = std::time::Instant::now();
        assert!(!progress_emit_due(t0, t0, 250), "刚发过不再发");
        assert!(
            !progress_emit_due(t0, t0 + Duration::from_millis(249), 250),
            "249ms 内节流"
        );
        assert!(
            progress_emit_due(t0, t0 + Duration::from_millis(250), 250),
            "250ms 到点放行"
        );
    }

    fn interested_conn(addr: &str, cum_down: u64) -> ConnStat {
        let mut st = new_conn_stat(addr.to_string());
        st.peer_interested = true;
        st.cum_down = cum_down;
        st.tit_prev = (0, std::time::Instant::now() - Duration::from_secs(10));
        st
    }

    #[test]
    fn conn_views_hides_pre_handshake_connections() {
        // 回归：对方交叉拨入（我们出连的同时对方拨入）在握手完成前以同 IP
        // 挂在 conns 里；渲染成行就是「同一 peer 两行」。并发 panel 只展示
        // 已建立（握手完成、peer_id 已知）的连接。
        let mut conns: HashMap<usize, ConnStat> = HashMap::new();
        let mut established = new_conn_stat("10.0.0.7:51413".into());
        established.peer_id = Some([7u8; 20]);
        conns.insert(1, established);
        let mut dialing = new_conn_stat("10.0.0.7:53111".into());
        dialing.peer_id = None;
        conns.insert(2, dialing);
        let files = vec![BtFile {
            path: "a.bin".into(),
            size: 64 * 1024,
            selected: true,
        }];
        let pmap = PieceMap::new(&files, 32 * 1024);
        let (views, _availability) =
            conn_views(&mut conns, pmap.covered_pieces(), &HashSet::new(), None);
        assert_eq!(
            views.len(),
            1,
            "握手未完成的连接不得出现在并发 panel（同 IP 两行根因）"
        );
        assert_eq!(views[0].addr, "10.0.0.7:51413", "保留的是已建立连接");
    }

    #[test]
    fn conn_views_relevance_is_missing_overlap_ratio() {
        // FR-02-36：qBt calcRelevance 同源 =（对端有 ∧ 本端缺失）÷（本端缺失总数）。
        let covered: Vec<u32> = (0..8).collect(); // 8 piece
        let mut conns: HashMap<usize, ConnStat> = HashMap::new();
        let mut peer = new_conn_stat("10.0.0.1:6881".into());
        peer.peer_id = Some([1u8; 20]);
        // 对端持有 {0,1,2,3}；本端缺失全部 8 → 相关度 4/8 = 0.5
        peer.has = covered[..4].iter().copied().collect();
        conns.insert(1, peer);
        let done = HashSet::new();
        let (views, _) = conn_views(&mut conns, &covered, &done, None);
        assert_eq!(views[0].relevance, 0.5, "对端有∧本端缺 ÷ 本端缺: 4/8");
        // 本端已有 {0,1}（缺失 {2..8} 共 6）→ 交集 {2,3} = 2 → 2/6 ≈ 0.3333
        let done: HashSet<u32> = [0u32, 1].into_iter().collect();
        let (views, _) = conn_views(&mut conns, &covered, &done, None);
        assert!(
            (views[0].relevance - 2.0 / 6.0).abs() < 1e-9,
            "缺失收缩后相关度 2/6: {}",
            views[0].relevance
        );
        // 对端持有全部 → 1.0
        let mut conns: HashMap<usize, ConnStat> = HashMap::new();
        let mut full = new_conn_stat("10.0.0.2:6881".into());
        full.peer_id = Some([2u8; 20]);
        full.has = covered.iter().copied().collect();
        conns.insert(1, full);
        let (views, _) = conn_views(&mut conns, &covered, &HashSet::new(), None);
        assert!((views[0].relevance - 1.0).abs() < 1e-9, "全持有 → 1.0");
    }

    #[test]
    fn conn_views_relevance_zero_when_seeding() {
        // FR-02-36：本端无缺失（做种/已完成下载）时相关度恒 0（分母 0）。
        let covered: Vec<u32> = (0..2).collect();
        let mut conns: HashMap<usize, ConnStat> = HashMap::new();
        let mut peer = new_conn_stat("10.0.0.3:6881".into());
        peer.peer_id = Some([3u8; 20]);
        peer.has = [0u32].into_iter().collect();
        conns.insert(1, peer);
        let done: HashSet<u32> = covered.iter().copied().collect();
        let (views, _) = conn_views(&mut conns, &covered, &done, None);
        assert_eq!(views[0].relevance, 0.0, "做种中相关度恒 0");
    }

    #[test]
    fn distributed_copies_follows_d74_formula() {
        // FR-02-37/D74③：健康度 = 计数最小值 + 连接种子数
        // +（计数超出最小值的 piece 数 ÷ 总 piece 数）。
        // 场景：2 piece；本端无、1 个种子（全持有）、1 个普通 peer 持有 piece 0。
        //   计数（非种子 peer + 本端）：piece0 = 1、piece1 = 0 → min 0；种子 1；
        //   超出 min 的 piece 数 = 1 → 健康度 = 0 + 1 + 1/2 = 1.5。
        let covered: Vec<u32> = (0..2).collect();
        let mut conns: HashMap<usize, ConnStat> = HashMap::new();
        let mut seed = new_conn_stat("10.0.0.1:6881".into());
        seed.peer_id = Some([1u8; 20]);
        seed.has = covered.iter().copied().collect();
        let mut half = new_conn_stat("10.0.0.2:6881".into());
        half.peer_id = Some([2u8; 20]);
        half.has = [0u32].into_iter().collect();
        conns.insert(1, seed);
        conns.insert(2, half);
        let avail = distributed_copies(&conns, &covered, &HashSet::new());
        assert!((avail - 1.5).abs() < 1e-9, "种子 1 + 覆盖分数 0.5: {avail}");
        // 本端持有 piece1（计数 piece0=1、piece1=1）→ min 1；种子 1；
        // 超出 min 的 piece 数 0 → 1 + 1 + 0 = 2.0。
        let done: HashSet<u32> = [1u32].into_iter().collect();
        let avail = distributed_copies(&conns, &covered, &done);
        assert!((avail - 2.0).abs() < 1e-9, "本端持有抬升最小值: {avail}");
    }

    #[test]
    fn distributed_copies_excludes_pre_handshake_and_counts_local_have() {
        // 握手未完成连接不计入（与并发 panel 显示口径一致）；covered 空 → 0。
        let covered: Vec<u32> = vec![0];
        let mut conns: HashMap<usize, ConnStat> = HashMap::new();
        let mut dialing = new_conn_stat("10.0.0.4:6881".into());
        dialing.peer_id = None;
        dialing.has = [0u32].into_iter().collect();
        conns.insert(1, dialing);
        let avail = distributed_copies(&conns, &covered, &HashSet::new());
        assert!((avail - 0.0).abs() < 1e-9, "位图未知连接不计入: {avail}");
        let empty: Vec<u32> = Vec::new();
        assert_eq!(distributed_copies(&conns, &empty, &HashSet::new()), 0.0);
        // 做种（本端全持有）无连接：min 1 + 种子 0 + 0 = 1.0。
        let done: HashSet<u32> = covered.iter().copied().collect();
        let avail = distributed_copies(&HashMap::new(), &covered, &done);
        assert!((avail - 1.0).abs() < 1e-9, "纯做种基线健康度 1.0: {avail}");
    }

    #[test]
    fn conn_flags_decision_table_covers_all_eight_flags() {
        let covered = [0u32, 1, 2];
        let mut done = HashSet::new();
        done.insert(0u32);
        done.insert(1u32);
        done.insert(2u32);
        let dl_done: HashSet<u32> = done.clone();

        assert_eq!(
            flags_case(
                1,
                &covered,
                &HashSet::new(),
                false,
                true,
                false,
                &[0, 1],
                false,
                None
            ),
            "D",
            "D = 未 choke ∧ 我方有未完成需求"
        );
        assert_eq!(
            flags_case(
                1,
                &covered,
                &HashSet::new(),
                true,
                true,
                false,
                &[0, 1],
                false,
                None
            ),
            "d",
            "d = choke ∧ 我方有未完成需求"
        );
        assert_eq!(
            flags_case(1, &covered, &dl_done, true, false, true, &[], false, None),
            "U",
            "U = 对方 interested ∧ 我方未 choke（对方 choke 且我方无需求，避免 K/? 并入）"
        );
        assert_eq!(
            flags_case(1, &covered, &dl_done, true, true, true, &[], false, None),
            "u",
            "u = 对方 interested ∧ 我方 choke"
        );
        assert_eq!(
            flags_case(
                1,
                &covered,
                &dl_done,
                true,
                false,
                true,
                &[],
                false,
                Some(1)
            ),
            "UO",
            "O = 乐观槽命中（池 = interested 对端，必伴随 U；qBt 图例序 U 在 O 前）"
        );
        assert_eq!(
            flags_case(1, &covered, &dl_done, true, true, false, &[], true, None),
            "I",
            "I = 入连方向"
        );
        assert_eq!(
            flags_case(1, &covered, &dl_done, false, true, false, &[], false, None),
            "K",
            "K = 未 choke ∧ 我方无未完成需求"
        );
        assert_eq!(
            flags_case(1, &covered, &dl_done, true, false, false, &[], false, None),
            "?",
            "? = 我方未 choke ∧ 对方无 interest"
        );
    }

    #[test]
    fn conn_flags_multi_flag_ordering_and_mutual_exclusions() {
        let covered = [0u32, 1, 2];
        let all_done: HashSet<u32> = [0u32, 1, 2].into_iter().collect();

        assert_eq!(
            flags_case(
                1,
                &covered,
                &HashSet::new(),
                false,
                false,
                true,
                &[0, 1],
                false,
                None
            ),
            "DU",
            "下载互惠连接 = DU（qBt 图例序）"
        );
        assert_eq!(
            flags_case(
                1,
                &covered,
                &HashSet::new(),
                false,
                false,
                true,
                &[0, 1],
                false,
                Some(1)
            ),
            "DUO",
            "乐观槽互惠连接 = DUO（O 尾接）"
        );
        assert_eq!(
            flags_case(
                1,
                &covered,
                &HashSet::new(),
                true,
                false,
                true,
                &[],
                true,
                None
            ),
            "UI",
            "做种入连上传中 = UI"
        );
        assert_eq!(
            flags_case(
                1,
                &covered,
                &HashSet::new(),
                false,
                false,
                true,
                &[0, 1],
                true,
                Some(1)
            ),
            "DUOI",
            "极值组合 = DUOI 四枚（D+U+O+I）"
        );
        assert_eq!(
            flags_case(1, &covered, &all_done, false, false, false, &[], true, None),
            "IK?",
            "做种入连互不 choke 且双方无兴趣 = IK?（qBt 图例序 I 在 K/? 前）"
        );
        assert_eq!(
            flags_case(
                1,
                &covered,
                &HashSet::new(),
                true,
                true,
                true,
                &[0, 1],
                true,
                None
            ),
            "duI",
            "被 choke 候选源入连 = duI（小写互斥对）"
        );
    }

    #[test]
    fn conn_flags_empty_renders_dash_and_independent_flags_coexist() {
        let covered = [0u32, 1, 2];
        let mut done = HashSet::new();
        done.insert(0u32);
        done.insert(1u32);
        done.insert(2u32);
        let all_done: HashSet<u32> = done;

        assert_eq!(
            flags_case(
                1,
                &covered,
                &HashSet::new(),
                true,
                true,
                false,
                &[],
                false,
                None
            ),
            "-",
            "刚建立双方均 choke 且无 interest 的新连接 = -（空值占位）"
        );
        assert_eq!(
            flags_case(
                1,
                &covered,
                &all_done,
                false,
                false,
                false,
                &[],
                false,
                None
            ),
            "K?",
            "K 与 ? 条件独立可并存（对方未 choke 我方且我方无需求 + 我方未 choke 且对方无兴趣）"
        );
    }

    #[tokio::test]
    async fn choker_unchoke_top_rate_interested_and_one_optimistic() {
        let mut conns: HashMap<usize, ConnStat> = HashMap::new();
        for (i, down) in [10_000u64, 8_000, 6_000, 4_000, 2_000, 0]
            .iter()
            .enumerate()
        {
            conns.insert(
                i + 1,
                interested_conn(&format!("10.0.0.{}:1", i + 1), *down),
            );
        }
        let mut cursor = 0usize;
        let slot = apply_choker(&mut conns, false, false, 4, None, &mut cursor).await;
        let unchoked: Vec<usize> = conns
            .iter()
            .filter(|(_, st)| !st.am_choking)
            .map(|(id, _)| *id)
            .collect();
        assert_eq!(unchoked.len(), 4 + 1, "4 固定槽 + 1 乐观槽");
        for id in 1..=4usize {
            assert!(
                !conns[&id].am_choking,
                "下载最快的 interested peer 获得上传槽"
            );
        }
        assert_eq!(slot, Some(5), "乐观槽在剩余 interested 池中轮转");
        assert!(!conns[&5].am_choking);
        assert!(conns[&6].am_choking, "零速率 peer 仅在轮到乐观槽时放行");
    }

    #[tokio::test]
    async fn choker_chokes_previously_unchoked_not_interested_peer() {
        let mut conns: HashMap<usize, ConnStat> = HashMap::new();
        let mut st = new_conn_stat("10.0.0.1:1".to_string());
        st.am_choking = false;
        conns.insert(1, st);
        let mut cursor = 0usize;
        apply_choker(&mut conns, false, false, 4, None, &mut cursor).await;
        assert!(
            conns[&1].am_choking,
            "不 interested 的 peer 被回收上传槽（发 Choke）"
        );
    }

    #[tokio::test]
    async fn choker_seeding_unchoke_everyone() {
        let mut conns: HashMap<usize, ConnStat> = HashMap::new();
        for i in 1..=3usize {
            let mut st = new_conn_stat(format!("10.0.0.{i}:1"));
            st.am_choking = true;
            conns.insert(i, st);
        }
        let mut cursor = 0usize;
        let slot = apply_choker(&mut conns, true, false, 4, None, &mut cursor).await;
        assert_eq!(slot, None, "做种态无乐观槽");
        assert!(
            conns.values().all(|st| !st.am_choking),
            "做种全量 unchoke（D58）"
        );
    }
}
