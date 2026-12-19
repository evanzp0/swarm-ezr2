use std::collections::HashMap;
use std::io;
use std::net::SocketAddr;
use std::pin::Pin;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};
use std::time::Instant;

use tokio::io::{AsyncRead, AsyncWrite};
use tokio::net::UdpSocket;
use tokio::sync::{broadcast, mpsc, oneshot};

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
    socket: Arc<UdpSocket>,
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
    socket: &UdpSocket,
) -> bool {
    for d in &effects.datagrams {
        let _ = socket.send_to(d, dst).await;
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
    socket: Arc<UdpSocket>,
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
                                if apply_effects(&mut core, effects, &evt_tx, &shared, dst, &socket).await {
                                    done = true;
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
                    if apply_effects(&mut core, effects, &evt_tx, &shared, dst, &socket).await {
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
                            if apply_effects(&mut core, effects, &evt_tx, &shared, dst, &socket).await {
                                done = true;
                            }
                            shared.wake_writer();
                        }
                        Some(SessionCmd::Fin) => {
                            core.finish();
                            let mut effects = CoreEffects::default();
                            core.flush(&mut effects);
                            if apply_effects(&mut core, effects, &evt_tx, &shared, dst, &socket).await {
                                done = true;
                            }
                        }
                        None => {
                            core.finish();
                            let mut effects = CoreEffects::default();
                            core.flush(&mut effects);
                            let _ = apply_effects(&mut core, effects, &evt_tx, &shared, dst, &socket).await;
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
    #[must_use]
    pub fn start(
        socket: UdpSocket,
        dht_tx: Option<std::sync::mpsc::Sender<(Vec<u8>, SocketAddr)>>,
    ) -> Arc<UtpHub> {
        let (accept_tx, _) = broadcast::channel(16);
        let hub = Arc::new(UtpHub {
            socket: Arc::new(socket),
            sessions: Arc::new(Mutex::new(HashMap::new())),
            accept_tx,
            dht_tx,
            id_seed: AtomicUsize::new(0),
        });
        let hub_for_loop = Arc::clone(&hub);
        tokio::spawn(async move { recv_loop(hub_for_loop).await });
        hub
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
        let local_addr = self.socket.local_addr().map_err(io::Error::other)?;
        let key = (dst.ip(), dst.port(), recv_id);
        self.sessions.lock().expect("会话表锁").insert(key, pkt_tx);
        for d in &init {
            let _ = self.socket.send_to(d, dst).await;
        }
        spawn_pump(
            Arc::clone(&self.socket),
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
                let _ = self.socket.try_send_to(d, src);
            }
            let local_addr = self
                .socket
                .local_addr()
                .unwrap_or_else(|_| SocketAddr::from(([0, 0, 0, 0], 0)));
            let stream = UtpStream {
                cmd_tx,
                read_rx,
                read_pending: Vec::new(),
                shared: Arc::clone(&shared),
                peer_addr: src,
                local_addr,
            };
            spawn_pump(
                Arc::clone(&self.socket),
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

async fn recv_loop(hub: Arc<UtpHub>) {
    let mut buf = vec![0u8; MAX_DATAGRAM];
    loop {
        match hub.socket.recv_from(&mut buf).await {
            Ok((n, src)) => hub.dispatch(&buf[..n], src),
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
}
