use std::collections::HashMap;
use std::io;
use std::net::SocketAddr;
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};
use std::time::Instant;

use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite};
use tokio::net::UdpSocket;
use tokio::sync::{broadcast, mpsc, oneshot};

use crate::proxy::{
    frame_udp_datagram, parse_udp_datagram, retry_delay_secs, udp_associate, Socks5Endpoint,
};
use crate::utp::{decode_packet, decode_packet_full, CoreEffects, UtpCore, UtpPhase, ST_SYN};

type SessionKey = (std::net::IpAddr, u16, u16);
type SessionMap = Arc<Mutex<HashMap<SessionKey, mpsc::Sender<HubPkt>>>>;

const SESSION_INBOX: usize = 512;
const CMD_INBOX: usize = 64;
const READ_EVT_INBOX: usize = 128;
const TICK_MS: u64 = 100;
pub const CONNECT_TIMEOUT_MS: u64 = 4000;
const SOFT_WRITE_CAP: usize = 8 * 1024 * 1024;
const GRACE_CLOSE_MS: u64 = 5000;
const MAX_DATAGRAM: usize = 65536;

#[derive(Clone)]
pub enum TunnelState {
    None,
    Pending,
    Active { relay: SocketAddr },
}

pub type RelayChannel = (mpsc::UnboundedSender<(Vec<u8>, SocketAddr)>, SocketAddr);

pub struct UtpGate {
    pub(crate) sock4: Option<Arc<UdpSocket>>,
    pub(crate) sock6: Option<Arc<UdpSocket>>,
    tunnel: Mutex<TunnelState>,
    tunnel_spawned: AtomicBool,
}

impl UtpGate {
    #[must_use]
    pub fn from_tokio(sock: UdpSocket) -> Arc<UtpGate> {
        let v6 = sock.local_addr().is_ok_and(|a| a.is_ipv6());
        let (sock4, sock6) = if v6 {
            (None, Some(Arc::new(sock)))
        } else {
            (Some(Arc::new(sock)), None)
        };
        Arc::new(UtpGate {
            sock4,
            sock6,
            tunnel: Mutex::new(TunnelState::None),
            tunnel_spawned: AtomicBool::new(false),
        })
    }

    #[must_use]
    pub fn from_tokio_dual(sock4: UdpSocket, sock6: Option<UdpSocket>) -> Arc<UtpGate> {
        Arc::new(UtpGate {
            sock4: Some(Arc::new(sock4)),
            sock6: sock6.map(Arc::new),
            tunnel: Mutex::new(TunnelState::None),
            tunnel_spawned: AtomicBool::new(false),
        })
    }

    pub fn from_std(sock: std::net::UdpSocket) -> Option<Arc<UtpGate>> {
        sock.set_nonblocking(true).ok()?;
        let s = Arc::new(UdpSocket::from_std(sock).ok()?);
        let v6 = s.local_addr().is_ok_and(|a| a.is_ipv6());
        Some(Arc::new(UtpGate {
            sock4: (!v6).then_some(Arc::clone(&s)),
            sock6: v6.then_some(Arc::clone(&s)),
            tunnel: Mutex::new(TunnelState::None),
            tunnel_spawned: AtomicBool::new(false),
        }))
    }

    pub fn from_std_dual(
        sock4: std::net::UdpSocket,
        sock6: Option<std::net::UdpSocket>,
    ) -> Option<Arc<UtpGate>> {
        sock4.set_nonblocking(true).ok()?;
        let s4 = Arc::new(UdpSocket::from_std(sock4).ok()?);
        let s6 = sock6.and_then(|s| {
            s.set_nonblocking(true).ok()?;
            UdpSocket::from_std(s).ok().map(Arc::new)
        });
        Some(Arc::new(UtpGate {
            sock4: Some(s4),
            sock6: s6,
            tunnel: Mutex::new(TunnelState::None),
            tunnel_spawned: AtomicBool::new(false),
        }))
    }

    #[must_use]
    pub fn local_addr(&self) -> Option<SocketAddr> {
        self.sock4
            .as_ref()
            .and_then(|s| s.local_addr().ok())
            .or_else(|| self.sock6.as_ref().and_then(|s| s.local_addr().ok()))
    }

    pub(crate) fn sock_for(&self, dst: &SocketAddr) -> Option<Arc<UdpSocket>> {
        if dst.is_ipv6() {
            self.sock6.as_ref().map(Arc::clone)
        } else {
            self.sock4.as_ref().map(Arc::clone)
        }
    }

    #[must_use]
    pub(crate) fn local_addr_for(&self, dst: &SocketAddr) -> Option<SocketAddr> {
        self.sock_for(dst).and_then(|s| s.local_addr().ok())
    }

    fn snapshot(&self) -> TunnelState {
        self.tunnel.lock().expect("隧道状态锁").clone()
    }

    async fn send_raw(&self, dst: SocketAddr, pkt: &[u8]) -> bool {
        match self.sock_for(&dst) {
            Some(s) => s.send_to(pkt, dst).await.map(|_| true).unwrap_or(false),
            None => false,
        }
    }

    fn try_send_raw(&self, dst: SocketAddr, pkt: &[u8]) -> bool {
        self.sock_for(&dst)
            .is_some_and(|s| s.try_send_to(pkt, dst).is_ok())
    }

    pub async fn send_to(&self, dst: SocketAddr, pkt: &[u8]) -> bool {
        match self.snapshot() {
            TunnelState::None => self.send_raw(dst, pkt).await,
            TunnelState::Pending => false,
            TunnelState::Active { relay } => match frame_udp_datagram(dst, pkt) {
                Ok(frame) => self.send_raw(relay, &frame).await,
                Err(_) => false,
            },
        }
    }

    #[must_use]
    pub fn try_send_to(&self, dst: SocketAddr, pkt: &[u8]) -> bool {
        match self.snapshot() {
            TunnelState::None => self.try_send_raw(dst, pkt),
            TunnelState::Pending => false,
            TunnelState::Active { relay } => match frame_udp_datagram(dst, pkt) {
                Ok(frame) => self.try_send_raw(relay, &frame),
                Err(_) => false,
            },
        }
    }

    pub fn enable_tunnel(self: &Arc<Self>, ep: Socks5Endpoint) {
        self.enable_tunnel_with(ep, retry_delay_secs);
    }

    pub(crate) fn enable_tunnel_with(self: &Arc<Self>, ep: Socks5Endpoint, delay: fn(u32) -> u64) {
        if self.tunnel_spawned.swap(true, Ordering::SeqCst) {
            return;
        }
        *self.tunnel.lock().expect("隧道状态锁") = TunnelState::Pending;
        let gate = Arc::clone(self);
        tokio::spawn(async move {
            let mut failures: u32 = 0;
            loop {
                match udp_associate(&ep).await {
                    Ok(assoc) => {
                        failures = 0;
                        *gate.tunnel.lock().expect("隧道状态锁") =
                            TunnelState::Active { relay: assoc.relay };
                        let mut ctrl = assoc.control;
                        loop {
                            let mut buf = [0u8; 16];
                            match ctrl.read(&mut buf).await {
                                Ok(0) | Err(_) => break,
                                Ok(_) => {}
                            }
                        }
                        *gate.tunnel.lock().expect("隧道状态锁") = TunnelState::Pending;
                    }
                    Err(_) => {
                        failures = failures.saturating_add(1);
                    }
                }
                let secs = delay(failures);
                if secs > 0 {
                    tokio::time::sleep(std::time::Duration::from_secs(secs)).await;
                }
            }
        });
    }

    #[must_use]
    pub fn relay_channel(self: &Arc<Self>) -> RelayChannel {
        let (tx, mut rx) = mpsc::unbounded_channel::<(Vec<u8>, SocketAddr)>();
        let gate = Arc::clone(self);
        tokio::spawn(async move {
            while let Some((pkt, dst)) = rx.recv().await {
                let _ = gate.send_to(dst, &pkt).await;
            }
        });
        let local = self
            .local_addr()
            .unwrap_or(SocketAddr::from(([0, 0, 0, 0], 0)));
        (tx, local)
    }

    #[must_use]
    pub fn attach_hub(
        self: &Arc<Self>,
        dht_tx: Option<std::sync::mpsc::Sender<(Vec<u8>, SocketAddr)>>,
    ) -> Arc<UtpHub> {
        let (accept_tx, _) = broadcast::channel(16);
        let hub = Arc::new(UtpHub {
            gate: Arc::clone(self),
            sessions: Arc::new(Mutex::new(HashMap::new())),
            accept_tx,
            dht_tx,
            id_seed: AtomicUsize::new(0),
        });
        if let Some(s) = self.sock4.as_ref().map(Arc::clone) {
            let hub_for_loop = Arc::clone(&hub);
            tokio::spawn(async move { recv_loop_on(hub_for_loop, s).await });
        }
        if let Some(s) = self.sock6.as_ref().map(Arc::clone) {
            let hub_for_loop = Arc::clone(&hub);
            tokio::spawn(async move { recv_loop_on(hub_for_loop, s).await });
        }
        hub
    }
}

pub fn bind_udp_v6_only(port: u16) -> Option<std::net::UdpSocket> {
    use socket2::{Domain, Socket, Type};
    let sock = Socket::new(Domain::IPV6, Type::DGRAM, None).ok()?;
    sock.set_only_v6(true).ok()?;
    sock.bind(&SocketAddr::from(([0u8; 16], port)).into())
        .ok()?;
    Some(sock.into())
}

enum SessionCmd {
    Write(Vec<u8>),
    Fin,
}

enum SessionEvt {
    Data(Vec<u8>),
    Eof,
    Error(String),
}

enum HubPkt {
    Packet(Vec<u8>),
}

struct SessionShared {
    soft_bytes: AtomicUsize,
    write_wake: Mutex<Option<Waker>>,
    connect_done: Mutex<Option<oneshot::Sender<io::Result<()>>>>,
}

impl SessionShared {
    fn wake_writer(&self) {
        if let Some(w) = self.write_wake.lock().expect("写唤醒锁").take() {
            w.wake();
        }
    }
}

#[derive(Clone)]
pub struct Claimable(Arc<Mutex<Option<UtpStream>>>);

impl Claimable {
    #[must_use]
    pub fn claim(&self) -> Option<UtpStream> {
        self.0.lock().expect("认领锁").take()
    }
}

pub struct UtpHub {
    gate: Arc<UtpGate>,
    sessions: SessionMap,
    accept_tx: broadcast::Sender<Claimable>,
    dht_tx: Option<std::sync::mpsc::Sender<(Vec<u8>, SocketAddr)>>,
    id_seed: AtomicUsize,
}

pub struct UtpStream {
    cmd_tx: mpsc::Sender<SessionCmd>,
    read_rx: mpsc::Receiver<SessionEvt>,
    read_pending: Vec<u8>,
    shared: Arc<SessionShared>,
    peer_addr: SocketAddr,
    local_addr: SocketAddr,
}

impl UtpStream {
    #[must_use]
    pub fn peer_addr(&self) -> SocketAddr {
        self.peer_addr
    }

    #[must_use]
    pub fn local_addr(&self) -> SocketAddr {
        self.local_addr
    }
}

fn now_ms_since(start: Instant) -> u64 {
    start.elapsed().as_millis().min(u64::MAX as u128) as u64
}

fn ts_micros_since(start: Instant) -> u32 {
    start.elapsed().as_micros().min(u128::from(u32::MAX)) as u32
}

async fn apply_effects(
    core: &mut UtpCore,
    effects: CoreEffects,
    evt_tx: &mpsc::Sender<SessionEvt>,
    shared: &SessionShared,
    dst: SocketAddr,
    gate: &UtpGate,
) -> bool {
    for d in &effects.datagrams {
        let _ = gate.send_to(dst, d).await;
    }
    shared.soft_bytes.store(
        core.write_pending() + core.in_flight_bytes(),
        Ordering::Relaxed,
    );
    if effects.established {
        if let Some(tx) = shared.connect_done.lock().expect("连接通知锁").take() {
            let _ = tx.send(Ok(()));
        }
    }
    let had_data = !effects.data.is_empty();
    for chunk in effects.data {
        if evt_tx.send(SessionEvt::Data(chunk)).await.is_err() {
            return true;
        }
    }
    if effects.eof && evt_tx.send(SessionEvt::Eof).await.is_err() {
        return true;
    }
    if let Some(err) = effects.error {
        let msg = match err {
            crate::utp::UtpError::Reset => "uTP 对端重置",
            crate::utp::UtpError::Timeout => "uTP 超时",
        };
        let _ = evt_tx.send(SessionEvt::Error(msg.into())).await;
        return true;
    }
    if effects.window_opened || had_data {
        shared.wake_writer();
    }
    false
}

#[allow(clippy::too_many_arguments)]
fn spawn_pump(
    gate: Arc<UtpGate>,
    dst: SocketAddr,
    key: SessionKey,
    sessions: SessionMap,
    core: UtpCore,
    mut pkt_rx: mpsc::Receiver<HubPkt>,
    mut cmd_rx: mpsc::Receiver<SessionCmd>,
    evt_tx: mpsc::Sender<SessionEvt>,
    shared: Arc<SessionShared>,
    start: Instant,
) {
    tokio::spawn(async move {
        let mut core = core;
        let mut ticker = tokio::time::interval(std::time::Duration::from_millis(TICK_MS));
        ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        let mut grace_deadline: Option<u64> = None;
        let mut done = false;
        while !done {
            tokio::select! {
                pkt = pkt_rx.recv() => {
                    match pkt {
                        Some(HubPkt::Packet(raw)) => {
                            if let Some(dp) = decode_packet_full(&raw) {
                                let sack = dp.sack;
                                let effects = core.on_packet_ext(
                                    &dp.header,
                                    dp.payload,
                                    sack,
                                    now_ms_since(start),
                                );
                                let reopen = effects.window_opened;
                                if apply_effects(&mut core, effects, &evt_tx, &shared, dst, &gate).await {
                                    done = true;
                                } else if reopen {
                                    let mut flush_fx = CoreEffects::default();
                                    core.flush(&mut flush_fx);
                                    if apply_effects(&mut core, flush_fx, &evt_tx, &shared, dst, &gate).await {
                                        done = true;
                                    }
                                }
                            }
                        }
                        None => { done = true; }
                    }
                }
                _ = ticker.tick() => {
                    let mut effects = core.tick(now_ms_since(start));
                    let mut flush_fx = CoreEffects::default();
                    core.flush(&mut flush_fx);
                    effects.datagrams.extend(flush_fx.datagrams);
                    if apply_effects(&mut core, effects, &evt_tx, &shared, dst, &gate).await {
                        done = true;
                    }
                    shared.wake_writer();
                    if core.phase == UtpPhase::Closed
                        || (core.fin_acked() && core.readable_eof())
                    {
                        done = true;
                    }
                }
                cmd = cmd_rx.recv() => {
                    match cmd {
                        Some(SessionCmd::Write(data)) => {
                            let mut effects = CoreEffects::default();
                            core.write(&data);
                            core.flush(&mut effects);
                            if apply_effects(&mut core, effects, &evt_tx, &shared, dst, &gate).await {
                                done = true;
                            }
                            shared.wake_writer();
                        }
                        Some(SessionCmd::Fin) => {
                            core.finish();
                            let mut effects = CoreEffects::default();
                            core.flush(&mut effects);
                            if apply_effects(&mut core, effects, &evt_tx, &shared, dst, &gate).await {
                                done = true;
                            }
                        }
                        None => {
                            core.finish();
                            let mut effects = CoreEffects::default();
                            core.flush(&mut effects);
                            let _ = apply_effects(&mut core, effects, &evt_tx, &shared, dst, &gate).await;
                            if grace_deadline.is_none() {
                                grace_deadline = Some(now_ms_since(start) + GRACE_CLOSE_MS);
                            }
                        }
                    }
                }
            }
            if core.fin_acked() && grace_deadline.is_none() {
                grace_deadline = Some(now_ms_since(start) + GRACE_CLOSE_MS);
            }
            if let Some(deadline) = grace_deadline {
                if now_ms_since(start) >= deadline || (core.fin_acked() && core.readable_eof()) {
                    done = true;
                }
            }
        }
        if let Some(tx) = shared.connect_done.lock().expect("连接通知锁").take() {
            let _ = tx.send(Err(io::Error::new(
                io::ErrorKind::ConnectionAborted,
                "uTP 会话关闭",
            )));
        }
        sessions.lock().expect("会话表锁").remove(&key);
    });
}

impl UtpHub {
    /// 无代理直连形态：uTP/DHT 共享 socket 直发直收。
    #[must_use]
    pub fn start(
        socket: UdpSocket,
        dht_tx: Option<std::sync::mpsc::Sender<(Vec<u8>, SocketAddr)>>,
    ) -> Arc<UtpHub> {
        UtpGate::from_tokio(socket).attach_hub(dht_tx)
    }

    /// socks5 透传形态（libtorrent udp_socket 同策略）：开启隧道任务后挂载 hub。
    #[must_use]
    pub fn start_with_proxy(
        socket: UdpSocket,
        dht_tx: Option<std::sync::mpsc::Sender<(Vec<u8>, SocketAddr)>>,
        proxy: Socks5Endpoint,
    ) -> Arc<UtpHub> {
        let gate = UtpGate::from_tokio(socket);
        gate.enable_tunnel(proxy);
        gate.attach_hub(dht_tx)
    }

    #[must_use]
    pub fn subscribe(&self) -> broadcast::Receiver<Claimable> {
        self.accept_tx.subscribe()
    }

    fn roll_conn_id(&self) -> u16 {
        for _ in 0..8 {
            let nanos = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.subsec_nanos() as u64)
                .unwrap_or(0);
            let raw = self.id_seed.fetch_add(1, Ordering::Relaxed) as u64 ^ nanos.rotate_left(17);
            let id = (raw & 0xFFFF) as u16;
            if id != 0 {
                return id;
            }
        }
        1
    }

    pub async fn connect(&self, dst: SocketAddr) -> io::Result<UtpStream> {
        let start = Instant::now();
        let recv_id = self.roll_conn_id();
        let (core, init) = UtpCore::connect(0, recv_id, ts_micros_since(start));
        let (pkt_tx, pkt_rx) = mpsc::channel(SESSION_INBOX);
        let (cmd_tx, cmd_rx) = mpsc::channel(CMD_INBOX);
        let (evt_tx, read_rx) = mpsc::channel(READ_EVT_INBOX);
        let (connect_tx, connect_rx) = oneshot::channel();
        let shared = Arc::new(SessionShared {
            soft_bytes: AtomicUsize::new(0),
            write_wake: Mutex::new(None),
            connect_done: Mutex::new(Some(connect_tx)),
        });
        let local_addr = self
            .gate
            .local_addr_for(&dst)
            .ok_or_else(|| io::Error::other("无对应地址族 UDP socket"))?;
        let key = (dst.ip(), dst.port(), recv_id);
        self.sessions.lock().expect("会话表锁").insert(key, pkt_tx);
        for d in &init {
            let _ = self.gate.send_to(dst, d).await;
        }
        spawn_pump(
            Arc::clone(&self.gate),
            dst,
            key,
            Arc::clone(&self.sessions),
            core,
            pkt_rx,
            cmd_rx,
            evt_tx,
            Arc::clone(&shared),
            start,
        );
        match tokio::time::timeout(
            std::time::Duration::from_millis(CONNECT_TIMEOUT_MS),
            connect_rx,
        )
        .await
        {
            Ok(Ok(Ok(()))) => Ok(UtpStream {
                cmd_tx,
                read_rx,
                read_pending: Vec::new(),
                shared,
                peer_addr: dst,
                local_addr,
            }),
            Ok(Ok(Err(e))) => Err(e),
            Ok(Err(_)) => Err(io::Error::new(
                io::ErrorKind::ConnectionReset,
                "uTP 会话早退",
            )),
            Err(_) => Err(io::Error::new(io::ErrorKind::TimedOut, "uTP 连接超时")),
        }
    }

    fn deliver(&self, key: SessionKey, raw: &[u8]) -> bool {
        let sessions = self.sessions.lock().expect("会话表锁");
        if let Some(tx) = sessions.get(&key).cloned() {
            drop(sessions);
            match tx.try_send(HubPkt::Packet(raw.to_vec())) {
                Ok(()) => true,
                Err(tokio::sync::mpsc::error::TrySendError::Full(_)) => true,
                Err(tokio::sync::mpsc::error::TrySendError::Closed(_)) => {
                    self.sessions.lock().expect("会话表锁").remove(&key);
                    false
                }
            }
        } else {
            false
        }
    }

    fn dispatch(self: &Arc<Self>, raw: &[u8], src: SocketAddr) {
        let looks_utp = raw.len() >= 20
            && (raw[0] & 0x0F) == crate::utp::UTP_VERSION
            && (raw[0] >> 4) <= crate::utp::ST_SYN;
        if !looks_utp {
            if let Some(tx) = &self.dht_tx {
                let _ = tx.send((raw.to_vec(), src));
            }
            return;
        }
        let Some((h, _)) = decode_packet(raw) else {
            return;
        };
        let key = (src.ip(), src.port(), h.conn_id);
        if self.deliver(key, raw) {
            return;
        }
        if h.ptype == ST_SYN {
            let syn_key = (src.ip(), src.port(), h.conn_id.wrapping_add(1));
            if self.deliver(syn_key, raw) {
                return;
            }
            let start = Instant::now();
            let (core, init) = UtpCore::accept(&h, 0, ts_micros_since(start));
            let (pkt_tx, pkt_rx) = mpsc::channel(SESSION_INBOX);
            let (cmd_tx, cmd_rx) = mpsc::channel(CMD_INBOX);
            let (evt_tx, read_rx) = mpsc::channel(READ_EVT_INBOX);
            let (connect_tx, _) = oneshot::channel();
            let shared = Arc::new(SessionShared {
                soft_bytes: AtomicUsize::new(0),
                write_wake: Mutex::new(None),
                connect_done: Mutex::new(Some(connect_tx)),
            });
            self.sessions
                .lock()
                .expect("会话表锁")
                .insert(syn_key, pkt_tx);
            for d in &init {
                let _ = self.gate.try_send_to(src, d);
            }
            let local_addr = self
                .gate
                .local_addr_for(&src)
                .unwrap_or(SocketAddr::from(([0, 0, 0, 0], 0)));
            let stream = UtpStream {
                cmd_tx,
                read_rx,
                read_pending: Vec::new(),
                shared: Arc::clone(&shared),
                peer_addr: src,
                local_addr,
            };
            spawn_pump(
                Arc::clone(&self.gate),
                src,
                syn_key,
                Arc::clone(&self.sessions),
                core,
                pkt_rx,
                cmd_rx,
                evt_tx,
                shared,
                start,
            );
            let _ = self
                .accept_tx
                .send(Claimable(Arc::new(Mutex::new(Some(stream)))));
        }
    }
}

async fn recv_loop_on(hub: Arc<UtpHub>, sock: Arc<UdpSocket>) {
    let mut buf = vec![0u8; MAX_DATAGRAM];
    loop {
        match sock.recv_from(&mut buf).await {
            Ok((n, src)) => {
                let raw = &buf[..n];
                match hub.gate.snapshot() {
                    TunnelState::None => hub.dispatch(raw, src),
                    TunnelState::Pending => {}
                    TunnelState::Active { relay } => {
                        if src != relay {
                            continue;
                        }
                        if let Ok((inner, payload)) = parse_udp_datagram(raw) {
                            hub.dispatch(payload, inner);
                        }
                    }
                }
            }
            Err(_) => break,
        }
    }
}

impl AsyncRead for UtpStream {
    fn poll_read(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut tokio::io::ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        let this = self.get_mut();
        loop {
            if !this.read_pending.is_empty() {
                let n = this.read_pending.len().min(buf.remaining());
                let rest = this.read_pending.split_off(n);
                buf.put_slice(&this.read_pending);
                this.read_pending = rest;
                return Poll::Ready(Ok(()));
            }
            match this.read_rx.poll_recv(cx) {
                Poll::Ready(Some(SessionEvt::Data(d))) => {
                    this.read_pending = d;
                }
                Poll::Ready(Some(SessionEvt::Eof)) | Poll::Ready(None) => {
                    return Poll::Ready(Ok(()));
                }
                Poll::Ready(Some(SessionEvt::Error(e))) => {
                    return Poll::Ready(Err(io::Error::other(e)));
                }
                Poll::Pending => return Poll::Pending,
            }
        }
    }
}

impl AsyncWrite for UtpStream {
    fn poll_write(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>> {
        let this = self.get_mut();
        if this.shared.soft_bytes.load(Ordering::Relaxed) > SOFT_WRITE_CAP {
            *this.shared.write_wake.lock().expect("写唤醒锁") = Some(cx.waker().clone());
            return Poll::Pending;
        }
        match this.cmd_tx.try_send(SessionCmd::Write(buf.to_vec())) {
            Ok(()) => Poll::Ready(Ok(buf.len())),
            Err(tokio::sync::mpsc::error::TrySendError::Full(_)) => {
                *this.shared.write_wake.lock().expect("写唤醒锁") = Some(cx.waker().clone());
                Poll::Pending
            }
            Err(tokio::sync::mpsc::error::TrySendError::Closed(_)) => Poll::Ready(Err(
                io::Error::new(io::ErrorKind::BrokenPipe, "uTP 会话已关闭"),
            )),
        }
    }

    fn poll_flush(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Poll::Ready(Ok(()))
    }

    fn poll_shutdown(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        let this = self.get_mut();
        let _ = this.cmd_tx.try_send(SessionCmd::Fin);
        Poll::Ready(Ok(()))
    }
}

#[cfg(test)]
mod tests {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    use super::*;

    async fn hub_pair() -> (Arc<UtpHub>, Arc<UtpHub>, SocketAddr) {
        let sock_a = UdpSocket::bind("127.0.0.1:0").await.expect("bind a");
        let sock_b = UdpSocket::bind("127.0.0.1:0").await.expect("bind b");
        let addr_b = sock_b.local_addr().expect("local b");
        let hub_a = UtpHub::start(sock_a, None);
        let hub_b = UtpHub::start(sock_b, None);
        (hub_a, hub_b, addr_b)
    }

    #[tokio::test]
    async fn connect_accept_and_bidirectional_transfer() {
        let (hub_a, hub_b, addr_b) = hub_pair().await;
        let mut acceptor = hub_b.subscribe();
        let client = tokio::spawn(async move { hub_a.connect(addr_b).await.expect("connect") });
        let claimed = acceptor.recv().await.expect("accept");
        let mut server = claimed.claim().expect("claim");
        let mut client = client.await.expect("task");
        assert_eq!(client.peer_addr(), addr_b);
        client.write_all(b"ping-from-client").await.expect("write");
        let mut buf = [0u8; 32];
        let n = server.read(&mut buf).await.expect("read");
        assert_eq!(&buf[..n], b"ping-from-client");
        server.write_all(b"pong-from-server").await.expect("write");
        let mut buf2 = [0u8; 32];
        let n2 = client.read(&mut buf2).await.expect("read2");
        assert_eq!(&buf2[..n2], b"pong-from-server");
        let _ = client.shutdown().await;
    }

    #[tokio::test]
    async fn claim_is_once_per_inbound_stream() {
        let (hub_a, hub_b, addr_b) = hub_pair().await;
        let mut sub1 = hub_b.subscribe();
        let mut sub2 = hub_b.subscribe();
        let client = tokio::spawn(async move { hub_a.connect(addr_b).await.expect("connect") });
        let c1 = sub1.recv().await.expect("accept1");
        let c2 = sub2.recv().await.expect("accept2");
        let mut server = c1.claim().expect("首个认领者拿到流");
        assert!(
            c2.claim().is_none(),
            "claim-once：同一条入站流只能被认领一次"
        );
        let mut client = client.await.expect("task");
        client.write_all(b"once").await.expect("write");
        let mut buf = [0u8; 8];
        let n = server.read(&mut buf).await.expect("read");
        assert_eq!(&buf[..n], b"once");
        let _ = client.shutdown().await;
    }

    #[tokio::test]
    async fn one_mib_stream_survives_without_artificial_loss() {
        let (hub_a, hub_b, addr_b) = hub_pair().await;
        let mut acceptor = hub_b.subscribe();
        let payload: Vec<u8> = (0..=255u8).cycle().take(1024 * 1024).collect();
        let c = Arc::clone(&hub_a);
        let target = addr_b;
        let pay = payload.clone();
        let client = tokio::spawn(async move {
            let mut s = c.connect(target).await.expect("connect");
            s.write_all(&pay).await.expect("write all");
            s.flush().await.expect("flush");
            s.shutdown().await.expect("shutdown");
            s
        });
        let claimed = acceptor.recv().await.expect("accept");
        let mut server = claimed.claim().expect("claim");
        let mut got = Vec::new();
        server.read_to_end(&mut got).await.expect("read to end");
        let _ = client.await;
        assert_eq!(got.len(), payload.len());
        assert_eq!(got, payload);
    }

    fn tunnel_ep(addr: SocketAddr) -> crate::proxy::Socks5Endpoint {
        crate::proxy::Socks5Endpoint {
            host: addr.ip().to_string(),
            port: addr.port(),
            username: None,
            password: None,
        }
    }

    async fn wait_tunnel_active(gate: &UtpGate) -> bool {
        let deadline = Instant::now() + std::time::Duration::from_secs(5);
        loop {
            if matches!(gate.snapshot(), TunnelState::Active { .. }) {
                return true;
            }
            if Instant::now() >= deadline {
                return false;
            }
            tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        }
    }

    async fn wait_dht_pkt(
        rx: &mut std::sync::mpsc::Receiver<(Vec<u8>, SocketAddr)>,
    ) -> (Vec<u8>, SocketAddr) {
        let deadline = Instant::now() + std::time::Duration::from_secs(2);
        loop {
            match rx.try_recv() {
                Ok(v) => return v,
                Err(_) => {
                    assert!(Instant::now() < deadline, "DHT 转投超时");
                    tokio::time::sleep(std::time::Duration::from_millis(10)).await;
                }
            }
        }
    }

    #[tokio::test]
    async fn dht_datagram_round_trips_through_socks5_relay_with_reused_control() {
        let fake = crate::proxy::tests::spawn_fake_socks5(None).await;
        let sock = UdpSocket::bind("127.0.0.1:0").await.expect("gate bind");
        let gate = UtpGate::from_tokio(sock);
        let (dht_tx, mut dht_rx) = std::sync::mpsc::channel::<(Vec<u8>, SocketAddr)>();
        let _hub = gate.attach_hub(Some(dht_tx));
        gate.enable_tunnel(tunnel_ep(fake.addr));
        assert!(wait_tunnel_active(&gate).await, "隧道未在窗口内激活");
        assert_eq!(
            fake.conns_seen.load(Ordering::SeqCst),
            1,
            "隧道激活仅应建立一次控制连接"
        );
        let echo = UdpSocket::bind("127.0.0.1:0").await.expect("echo bind");
        let echo_addr = echo.local_addr().expect("echo addr");
        let payload = b"d1:ad2:idi1e1:y1qre";
        assert!(
            gate.try_send_to(echo_addr, payload),
            "Active 态发送应被接受"
        );
        let mut buf = [0u8; 256];
        let (n, from) =
            tokio::time::timeout(std::time::Duration::from_secs(2), echo.recv_from(&mut buf))
                .await
                .expect("echo 接收超时")
                .expect("echo recv");
        assert_eq!(&buf[..n], &payload[..]);
        let _ = echo.send_to(b"krpc-reply", from).await;
        let (pkt, src) = wait_dht_pkt(&mut dht_rx).await;
        assert_eq!(pkt, b"krpc-reply");
        assert_eq!(src, echo_addr);
        let direct = UdpSocket::bind("127.0.0.1:0").await.expect("direct bind");
        let gate_addr = gate.local_addr().expect("gate addr");
        let _ = direct.send_to(b"d1:x1ye", gate_addr).await;
        tokio::time::sleep(std::time::Duration::from_millis(250)).await;
        assert!(
            dht_rx.try_recv().is_err(),
            "Active 期非 relay 源直连入包必须被丢弃"
        );
    }

    #[tokio::test]
    async fn tunnel_pending_drops_outbound_and_direct_inbound() {
        let dead = std::net::TcpListener::bind("127.0.0.1:0").expect("dead bind");
        let dead_addr = dead.local_addr().expect("dead addr");
        drop(dead);
        let sock = UdpSocket::bind("127.0.0.1:0").await.expect("gate bind");
        let gate = UtpGate::from_tokio(sock);
        let (dht_tx, dht_rx) = std::sync::mpsc::channel::<(Vec<u8>, SocketAddr)>();
        let _hub = gate.attach_hub(Some(dht_tx));
        gate.enable_tunnel(tunnel_ep(dead_addr));
        tokio::time::sleep(std::time::Duration::from_millis(150)).await;
        let anywhere: SocketAddr = "127.0.0.1:9".parse().expect("addr");
        assert!(!gate.try_send_to(anywhere, b"x"), "未激活期出包必须丢弃");
        let direct = UdpSocket::bind("127.0.0.1:0").await.expect("direct bind");
        let gate_addr = gate.local_addr().expect("gate addr");
        let _ = direct.send_to(b"d1:x1ye", gate_addr).await;
        tokio::time::sleep(std::time::Duration::from_millis(250)).await;
        assert!(dht_rx.try_recv().is_err(), "未激活期直连入包必须被丢弃");
    }

    #[tokio::test]
    async fn tunnel_reestablishes_after_control_hangup() {
        let fake = crate::proxy::tests::spawn_fake_socks5_mode(
            None,
            crate::proxy::tests::FakeMode::HangupAfterFirstAssociate,
        )
        .await;
        let sock = UdpSocket::bind("127.0.0.1:0").await.expect("gate bind");
        let gate = UtpGate::from_tokio(sock);
        let (dht_tx, mut dht_rx) = std::sync::mpsc::channel::<(Vec<u8>, SocketAddr)>();
        let _hub = gate.attach_hub(Some(dht_tx));
        gate.enable_tunnel_with(tunnel_ep(fake.addr), |_| 1);
        let deadline = Instant::now() + std::time::Duration::from_secs(8);
        while Instant::now() < deadline && fake.conns_seen.load(Ordering::SeqCst) < 2 {
            tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        }
        assert_eq!(
            fake.conns_seen.load(Ordering::SeqCst),
            2,
            "首连关联后挂断，必须恰好重连一次"
        );
        assert!(wait_tunnel_active(&gate).await, "重连后未再激活");
        let echo = UdpSocket::bind("127.0.0.1:0").await.expect("echo bind");
        let echo_addr = echo.local_addr().expect("echo addr");
        assert!(gate.try_send_to(echo_addr, b"second-life"));
        let mut buf = [0u8; 64];
        let (n, from) =
            tokio::time::timeout(std::time::Duration::from_secs(2), echo.recv_from(&mut buf))
                .await
                .expect("echo 超时")
                .expect("echo recv");
        assert_eq!(&buf[..n], b"second-life");
        let _ = echo.send_to(b"reply-2", from).await;
        let (pkt, _) = wait_dht_pkt(&mut dht_rx).await;
        assert_eq!(pkt, b"reply-2");
    }

    #[tokio::test]
    async fn gate_v6_target_routes_to_v6_socket() {
        let s4 = UdpSocket::bind("127.0.0.1:0").await.expect("v4 绑定");
        let s6 = UdpSocket::bind("[::1]:0").await.expect("v6 绑定");
        let s6_local = s6.local_addr().expect("v6 本地");
        let gate = UtpGate::from_tokio_dual(s4, Some(s6));
        let _hub = gate.attach_hub(None);
        let echo = UdpSocket::bind("[::1]:0").await.expect("echo 绑定");
        let echo_addr = echo.local_addr().expect("echo 本地");
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        assert!(
            gate.try_send_to(echo_addr, b"v6-hello"),
            "v6 目标必须经 sock6 发出"
        );
        let mut buf = [0u8; 32];
        let (n, from) =
            tokio::time::timeout(std::time::Duration::from_secs(2), echo.recv_from(&mut buf))
                .await
                .expect("echo 接收超时")
                .expect("echo recv");
        assert_eq!(&buf[..n], b"v6-hello");
        assert_eq!(from, s6_local, "v6 出包源必须是 gate 的 v6 socket");
        assert_eq!(
            gate.local_addr_for(&echo_addr),
            Some(s6_local),
            "v6 目标的本地地址取自 sock6"
        );
    }

    #[tokio::test]
    async fn v6_target_without_v6_socket_drops() {
        let s4 = UdpSocket::bind("127.0.0.1:0").await.expect("v4 绑定");
        let gate = UtpGate::from_tokio(s4);
        let dst6: SocketAddr = "[::1]:9".parse().expect("v6 地址");
        assert!(
            !gate.try_send_to(dst6, b"x"),
            "无 v6 socket 时 v6 目标必须丢弃"
        );
        assert_eq!(gate.local_addr_for(&dst6), None, "v6 目标无本地地址");
    }

    #[tokio::test]
    async fn hub_v6_loopback_connect_accept_transfer() {
        let sock_a = UdpSocket::bind("[::1]:0").await.expect("bind a");
        let sock_b = UdpSocket::bind("[::1]:0").await.expect("bind b");
        let addr_b = sock_b.local_addr().expect("local b");
        let hub_a = UtpHub::start(sock_a, None);
        let hub_b = UtpHub::start(sock_b, None);
        let mut acceptor = hub_b.subscribe();
        let client = tokio::spawn(async move { hub_a.connect(addr_b).await.expect("connect") });
        let claimed = acceptor.recv().await.expect("accept");
        let mut server = claimed.claim().expect("claim");
        let mut client = client.await.expect("task");
        assert_eq!(client.peer_addr(), addr_b);
        client.write_all(b"v6-ping").await.expect("write");
        let mut buf = [0u8; 16];
        let n = server.read(&mut buf).await.expect("read");
        assert_eq!(&buf[..n], b"v6-ping");
        server.write_all(b"v6-pong").await.expect("write");
        let mut buf2 = [0u8; 16];
        let n2 = client.read(&mut buf2).await.expect("read2");
        assert_eq!(&buf2[..n2], b"v6-pong");
        let _ = client.shutdown().await;
    }

    #[test]
    fn bind_udp_v6_only_coexists_with_v4_same_port() {
        let v4 = std::net::UdpSocket::bind(("0.0.0.0", 0)).expect("v4 绑定");
        let port = v4.local_addr().expect("v4 本地").port();
        let v6 = bind_udp_v6_only(port).expect("同端口 v6 绑定成功");
        assert!(v6.local_addr().expect("v6 本地").is_ipv6());
        assert_eq!(v6.local_addr().expect("v6 本地").port(), port);
    }
}
