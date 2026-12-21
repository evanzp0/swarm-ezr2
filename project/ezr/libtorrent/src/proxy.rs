use std::fmt;
use std::net::{IpAddr, SocketAddr};
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpStream, UdpSocket};

pub const SOCKS5_VERSION: u8 = 0x05;
const METHOD_NO_AUTH: u8 = 0x00;
const METHOD_USER_PASS: u8 = 0x02;
const CMD_CONNECT: u8 = 0x01;
const CMD_UDP_ASSOCIATE: u8 = 0x03;
const ATYP_IPV4: u8 = 0x01;
const ATYP_DOMAIN: u8 = 0x03;
const ATYP_IPV6: u8 = 0x06;
const REPLY_SUCCEEDED: u8 = 0x00;
pub const AUTH_VERSION: u8 = 0x01;
pub const UDP_FRAME_HEADER_MIN: usize = 10;
pub const DEFAULT_SOCKS5_HANDSHAKE_TIMEOUT_SECS: u64 = 10;
const KEEPALIVE_IDLE_SECS: u64 = 30;
#[cfg(unix)]
const KEEPALIVE_INTERVAL_SECS: u64 = 1;
#[cfg(windows)]
const KEEPALIVE_INTERVAL_SECS: u64 = 30;

#[must_use]
pub fn enable_control_keepalive(stream: &TcpStream) -> bool {
    let keepalive = socket2::TcpKeepalive::new()
        .with_time(Duration::from_secs(KEEPALIVE_IDLE_SECS))
        .with_interval(Duration::from_secs(KEEPALIVE_INTERVAL_SECS));
    socket2::SockRef::from(stream)
        .set_tcp_keepalive(&keepalive)
        .is_ok()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Socks5Error {
    Protocol(String),
    Io(String),
    Auth,
    Reply(u8),
}

impl fmt::Display for Socks5Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Socks5Error::Protocol(m) => write!(f, "socks5 协议错误：{m}"),
            Socks5Error::Io(m) => write!(f, "socks5 IO 错误：{m}"),
            Socks5Error::Auth => write!(f, "socks5 认证失败"),
            Socks5Error::Reply(c) => write!(f, "socks5 服务端拒绝（code {c}）"),
        }
    }
}

impl std::error::Error for Socks5Error {}

impl From<std::io::Error> for Socks5Error {
    fn from(e: std::io::Error) -> Self {
        Socks5Error::Io(e.to_string())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Socks5Endpoint {
    pub host: String,
    pub port: u16,
    pub username: Option<String>,
    pub password: Option<String>,
}

impl Socks5Endpoint {
    #[must_use]
    pub fn parse(url: &str) -> Option<Socks5Endpoint> {
        let lower = url.to_ascii_lowercase();
        let rest = if lower.starts_with("socks5://") {
            &url["socks5://".len()..]
        } else {
            return None;
        };
        let (auth, hostport) = match rest.rsplit_once('@') {
            Some((a, h)) if !a.is_empty() => (Some(a), h),
            _ => (None, rest),
        };
        let (host, port_raw) = split_host_port(hostport)?;
        if host.is_empty() {
            return None;
        }
        let port = port_raw.parse::<u16>().ok()?;
        let (username, password) = match auth {
            Some(creds) => {
                let (u, p) = creds.split_once(':').unwrap_or((creds, ""));
                (Some(u.to_string()), Some(p.to_string()))
            }
            None => (None, None),
        };
        Some(Socks5Endpoint {
            host: host.to_string(),
            port,
            username,
            password,
        })
    }

    #[must_use]
    pub fn with_auth(mut self, username: Option<String>, password: Option<String>) -> Self {
        self.username = username;
        self.password = password;
        self
    }
}

fn split_host_port(s: &str) -> Option<(&str, &str)> {
    if let Some(bracketed) = s.strip_prefix('[') {
        let close = bracketed.find(']')?;
        let after = &bracketed[close + 1..];
        let port = after.strip_prefix(':')?;
        return Some((&bracketed[..close], port));
    }
    let colon = s.rfind(':')?;
    Some((&s[..colon], &s[colon + 1..]))
}

async fn client_handshake(stream: &mut TcpStream, ep: &Socks5Endpoint) -> Result<(), Socks5Error> {
    let mut methods = vec![METHOD_NO_AUTH];
    if ep.username.is_some() && ep.password.is_some() {
        methods.push(METHOD_USER_PASS);
    }
    stream
        .write_all(&[SOCKS5_VERSION, methods.len() as u8])
        .await?;
    stream.write_all(&methods).await?;
    let mut choice = [0u8; 2];
    stream.read_exact(&mut choice).await?;
    if choice[0] != SOCKS5_VERSION {
        return Err(Socks5Error::Protocol(format!(
            "协议版本不符：{}",
            choice[0]
        )));
    }
    match choice[1] {
        METHOD_NO_AUTH => Ok(()),
        METHOD_USER_PASS => {
            let (Some(u), Some(p)) = (&ep.username, &ep.password) else {
                return Err(Socks5Error::Auth);
            };
            let mut req = Vec::with_capacity(3 + u.len() + p.len());
            req.push(AUTH_VERSION);
            req.push(u.len() as u8);
            req.extend_from_slice(u.as_bytes());
            req.push(p.len() as u8);
            req.extend_from_slice(p.as_bytes());
            stream.write_all(&req).await?;
            let mut rep = [0u8; 2];
            stream.read_exact(&mut rep).await?;
            if rep[0] != AUTH_VERSION || rep[1] != 0x00 {
                return Err(Socks5Error::Auth);
            }
            Ok(())
        }
        m => Err(Socks5Error::Protocol(format!(
            "服务端选择了不可用的认证方法：{m}"
        ))),
    }
}

fn encode_target(host: &str, port: u16) -> Vec<u8> {
    let mut out = Vec::with_capacity(host.len() + 8);
    if let Ok(v4) = host.parse::<std::net::Ipv4Addr>() {
        out.push(ATYP_IPV4);
        out.extend_from_slice(&v4.octets());
    } else if let Ok(v6) = host.parse::<std::net::Ipv6Addr>() {
        out.push(ATYP_IPV6);
        out.extend_from_slice(&v6.octets());
    } else {
        out.push(ATYP_DOMAIN);
        out.push(host.len() as u8);
        out.extend_from_slice(host.as_bytes());
    }
    out.extend_from_slice(&port.to_be_bytes());
    out
}

async fn socks5_exchange(
    stream: &mut TcpStream,
    ep: &Socks5Endpoint,
    cmd: u8,
    host: &str,
    port: u16,
) -> Result<SocketAddr, Socks5Error> {
    client_handshake(stream, ep).await?;
    let mut req = vec![SOCKS5_VERSION, cmd, 0x00];
    req.extend(encode_target(host, port));
    stream.write_all(&req).await?;
    let mut head = [0u8; 4];
    stream.read_exact(&mut head).await?;
    if head[0] != SOCKS5_VERSION {
        return Err(Socks5Error::Protocol(format!(
            "回复协议版本不符：{}",
            head[0]
        )));
    }
    if head[1] != REPLY_SUCCEEDED {
        return Err(Socks5Error::Reply(head[1]));
    }
    read_reply_bnd(stream, head[3]).await
}

async fn read_reply_bnd(stream: &mut TcpStream, atyp: u8) -> Result<SocketAddr, Socks5Error> {
    let port_buf;
    let bnd_ip: Option<IpAddr> = match atyp {
        ATYP_IPV4 => {
            let mut a = [0u8; 4];
            stream.read_exact(&mut a).await?;
            let mut o = [0u8; 2];
            stream.read_exact(&mut o).await?;
            port_buf = o;
            Some(IpAddr::V4(std::net::Ipv4Addr::new(a[0], a[1], a[2], a[3])))
        }
        ATYP_IPV6 => {
            let mut a = [0u8; 16];
            stream.read_exact(&mut a).await?;
            let mut segs = [0u16; 8];
            for (i, seg) in segs.iter_mut().enumerate() {
                *seg = u16::from_be_bytes([a[i * 2], a[i * 2 + 1]]);
            }
            let mut p = [0u8; 2];
            stream.read_exact(&mut p).await?;
            port_buf = p;
            Some(IpAddr::V6(std::net::Ipv6Addr::new(
                segs[0], segs[1], segs[2], segs[3], segs[4], segs[5], segs[6], segs[7],
            )))
        }
        ATYP_DOMAIN => {
            let mut l = [0u8; 1];
            stream.read_exact(&mut l).await?;
            let mut d = vec![0u8; usize::from(l[0])];
            stream.read_exact(&mut d).await?;
            let mut p = [0u8; 2];
            stream.read_exact(&mut p).await?;
            port_buf = p;
            None
        }
        a => return Err(Socks5Error::Protocol(format!("回复地址类型未知：{a}"))),
    };
    let port = u16::from_be_bytes(port_buf);
    match bnd_ip {
        Some(ip) => Ok(SocketAddr::new(ip, port)),
        None => Ok(SocketAddr::new(
            IpAddr::V4(std::net::Ipv4Addr::UNSPECIFIED),
            port,
        )),
    }
}

pub async fn connect_tunnel(
    target_host: &str,
    target_port: u16,
    ep: &Socks5Endpoint,
    timeout_secs: u64,
) -> Result<TcpStream, Socks5Error> {
    let connect = async {
        let mut stream = TcpStream::connect((ep.host.as_str(), ep.port)).await?;
        socks5_exchange(&mut stream, ep, CMD_CONNECT, target_host, target_port).await?;
        Ok::<TcpStream, Socks5Error>(stream)
    };
    tokio::time::timeout(Duration::from_secs(timeout_secs), connect)
        .await
        .map_err(|_| Socks5Error::Io("socks5 隧道建立超时".into()))?
}

pub struct UdpAssociation {
    pub control: TcpStream,
    pub relay: SocketAddr,
}

pub async fn udp_associate(ep: &Socks5Endpoint) -> Result<UdpAssociation, Socks5Error> {
    let bind = async {
        let mut control = TcpStream::connect((ep.host.as_str(), ep.port)).await?;
        let _ = enable_control_keepalive(&control);
        let bnd = socks5_exchange(&mut control, ep, CMD_UDP_ASSOCIATE, "0.0.0.0", 0).await?;
        let relay_ip = if bnd.ip().is_unspecified() {
            resolve_ep_host(&ep.host).await?
        } else {
            bnd.ip()
        };
        Ok::<UdpAssociation, Socks5Error>(UdpAssociation {
            control,
            relay: SocketAddr::new(relay_ip, bnd.port()),
        })
    };
    let assoc = tokio::time::timeout(
        Duration::from_secs(DEFAULT_SOCKS5_HANDSHAKE_TIMEOUT_SECS),
        bind,
    )
    .await
    .map_err(|_| Socks5Error::Io("socks5 UDP ASSOCIATE 超时".into()))??;
    Ok(assoc)
}

#[must_use]
pub fn retry_delay_secs(failures: u32) -> u64 {
    let capped = failures.min(200);
    u64::from(120u32.min(capped * capped / 2)) + 5
}

pub struct Socks5UdpRelay {
    _control_keepalive: TcpStream,
    sock: UdpSocket,
    relay: SocketAddr,
}

impl Socks5UdpRelay {
    #[must_use]
    pub fn relay_addr(&self) -> SocketAddr {
        self.relay
    }

    pub async fn send_to(&self, target: SocketAddr, data: &[u8]) -> Result<(), Socks5Error> {
        self.send_target(&UdpTarget::Ip(target), data).await
    }

    pub async fn send_target(&self, target: &UdpTarget, data: &[u8]) -> Result<(), Socks5Error> {
        let frame = frame_udp_datagram_target(target, data)?;
        self.sock
            .send_to(&frame, self.relay)
            .await
            .map_err(|e| Socks5Error::Io(e.to_string()))?;
        Ok(())
    }

    pub async fn recv_from(&self, buf: &mut [u8]) -> Result<(usize, SocketAddr), Socks5Error> {
        let mut raw = vec![0u8; buf.len() + UDP_FRAME_HEADER_MIN + 268];
        let (n, _src) = self
            .sock
            .recv_from(&mut raw)
            .await
            .map_err(|e| Socks5Error::Io(e.to_string()))?;
        let (src, payload) = parse_udp_datagram(&raw[..n])?;
        let take = payload.len().min(buf.len());
        buf[..take].copy_from_slice(&payload[..take]);
        Ok((take, src))
    }
}

pub fn frame_udp_datagram(target: SocketAddr, data: &[u8]) -> Result<Vec<u8>, Socks5Error> {
    frame_udp_datagram_target(&UdpTarget::Ip(target), data)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UdpTarget {
    Ip(SocketAddr),
    Domain(String, u16),
}

pub fn frame_udp_datagram_target(target: &UdpTarget, data: &[u8]) -> Result<Vec<u8>, Socks5Error> {
    let mut out = Vec::with_capacity(UDP_FRAME_HEADER_MIN + data.len() + 260);
    out.extend_from_slice(&[0x00, 0x00, 0x00]);
    match target {
        UdpTarget::Ip(sa) => {
            match sa.ip() {
                IpAddr::V4(v4) => {
                    out.push(ATYP_IPV4);
                    out.extend_from_slice(&v4.octets());
                }
                IpAddr::V6(v6) => {
                    out.push(ATYP_IPV6);
                    out.extend_from_slice(&v6.octets());
                }
            }
            out.extend_from_slice(&sa.port().to_be_bytes());
        }
        UdpTarget::Domain(host, port) => {
            let bytes = host.as_bytes();
            if bytes.is_empty() || bytes.len() > 255 {
                return Err(Socks5Error::Protocol("UDP 帧域名长度不合法".into()));
            }
            out.push(ATYP_DOMAIN);
            out.push(bytes.len() as u8);
            out.extend_from_slice(bytes);
            out.extend_from_slice(&port.to_be_bytes());
        }
    }
    out.extend_from_slice(data);
    Ok(out)
}

pub fn parse_udp_datagram_target(raw: &[u8]) -> Result<(UdpTarget, &[u8]), Socks5Error> {
    if raw.len() < UDP_FRAME_HEADER_MIN || raw[0..3] != [0x00, 0x00, 0x00] {
        return Err(Socks5Error::Protocol("UDP 帧头不合法".into()));
    }
    let atyp = raw[3];
    let (target, addr_len) = match atyp {
        ATYP_IPV4 => (
            UdpTarget::Ip(SocketAddr::new(
                IpAddr::V4(std::net::Ipv4Addr::new(raw[4], raw[5], raw[6], raw[7])),
                0,
            )),
            4usize,
        ),
        ATYP_IPV6 => {
            if raw.len() < 4 + 16 + 2 {
                return Err(Socks5Error::Protocol("UDP 帧头截断".into()));
            }
            let mut segs = [0u16; 8];
            for (i, seg) in segs.iter_mut().enumerate() {
                *seg = u16::from_be_bytes([raw[4 + i * 2], raw[5 + i * 2]]);
            }
            (
                UdpTarget::Ip(SocketAddr::new(
                    IpAddr::V6(std::net::Ipv6Addr::new(
                        segs[0], segs[1], segs[2], segs[3], segs[4], segs[5], segs[6], segs[7],
                    )),
                    0,
                )),
                16usize,
            )
        }
        ATYP_DOMAIN => {
            let len = usize::from(raw[4]);
            if raw.len() < 5 + len + 2 {
                return Err(Socks5Error::Protocol("UDP 帧域名截断".into()));
            }
            let host = String::from_utf8_lossy(&raw[5..5 + len]).to_string();
            let port = u16::from_be_bytes([raw[5 + len], raw[6 + len]]);
            (UdpTarget::Domain(host, port), len + 1)
        }
        a => return Err(Socks5Error::Protocol(format!("UDP 帧地址类型未知：{a}"))),
    };
    let port = u16::from_be_bytes([raw[4 + addr_len], raw[5 + addr_len]]);
    let payload_start = 4 + addr_len + 2;
    if raw.len() < payload_start {
        return Err(Socks5Error::Protocol("UDP 帧头截断".into()));
    }
    let target = match target {
        UdpTarget::Ip(mut sa) => {
            sa.set_port(port);
            UdpTarget::Ip(sa)
        }
        UdpTarget::Domain(host, _) => UdpTarget::Domain(host, port),
    };
    Ok((target, &raw[payload_start..]))
}

pub fn parse_udp_datagram(raw: &[u8]) -> Result<(SocketAddr, &[u8]), Socks5Error> {
    if raw.len() < UDP_FRAME_HEADER_MIN || raw[0..3] != [0x00, 0x00, 0x00] {
        return Err(Socks5Error::Protocol("UDP 帧头不合法".into()));
    }
    let atyp = raw[3];
    let (addr_len, ip) = match atyp {
        ATYP_IPV4 => (
            4usize,
            IpAddr::V4(std::net::Ipv4Addr::new(raw[4], raw[5], raw[6], raw[7])),
        ),
        ATYP_IPV6 => {
            if raw.len() < 4 + 16 + 2 {
                return Err(Socks5Error::Protocol("UDP 帧头截断".into()));
            }
            let mut segs = [0u16; 8];
            for (i, seg) in segs.iter_mut().enumerate() {
                *seg = u16::from_be_bytes([raw[4 + i * 2], raw[5 + i * 2]]);
            }
            (
                16usize,
                IpAddr::V6(std::net::Ipv6Addr::new(
                    segs[0], segs[1], segs[2], segs[3], segs[4], segs[5], segs[6], segs[7],
                )),
            )
        }
        a => return Err(Socks5Error::Protocol(format!("UDP 帧地址类型未知：{a}"))),
    };
    let port = u16::from_be_bytes([raw[4 + addr_len], raw[5 + addr_len]]);
    let payload_start = 4 + addr_len + 2;
    if raw.len() < payload_start {
        return Err(Socks5Error::Protocol("UDP 帧头截断".into()));
    }
    Ok((SocketAddr::new(ip, port), &raw[payload_start..]))
}

pub enum UdpChannel {
    Direct(UdpSocket),
    Relay(Socks5UdpRelay),
}

impl UdpChannel {
    pub async fn bind_direct(bind_addr: &str) -> Result<UdpChannel, Socks5Error> {
        Ok(UdpChannel::Direct(
            UdpSocket::bind(bind_addr)
                .await
                .map_err(|e| Socks5Error::Io(e.to_string()))?,
        ))
    }

    pub async fn via_socks5(ep: &Socks5Endpoint) -> Result<UdpChannel, Socks5Error> {
        let assoc = udp_associate(ep).await?;
        let sock = UdpSocket::bind("0.0.0.0:0").await?;
        Ok(UdpChannel::Relay(Socks5UdpRelay {
            _control_keepalive: assoc.control,
            sock,
            relay: assoc.relay,
        }))
    }

    pub async fn local_addr(&self) -> Result<SocketAddr, Socks5Error> {
        match self {
            UdpChannel::Direct(s) => s.local_addr().map_err(|e| Socks5Error::Io(e.to_string())),
            UdpChannel::Relay(r) => Ok(r.relay_addr()),
        }
    }

    pub async fn send_to(&self, target: SocketAddr, data: &[u8]) -> Result<(), Socks5Error> {
        self.send_target(&UdpTarget::Ip(target), data).await
    }

    pub async fn send_target(&self, target: &UdpTarget, data: &[u8]) -> Result<(), Socks5Error> {
        match self {
            UdpChannel::Direct(s) => {
                let resolved = match target {
                    UdpTarget::Ip(sa) => *sa,
                    UdpTarget::Domain(host, port) => {
                        tokio::net::lookup_host((host.as_str(), *port))
                            .await
                            .map_err(|e| Socks5Error::Io(format!("域名解析失败：{e}")))?
                            .next()
                            .ok_or_else(|| Socks5Error::Io("域名解析无结果".into()))?
                    }
                };
                s.send_to(data, resolved)
                    .await
                    .map(|_| ())
                    .map_err(|e| Socks5Error::Io(e.to_string()))
            }
            UdpChannel::Relay(r) => r.send_target(target, data).await,
        }
    }

    pub async fn recv_from(&self, buf: &mut [u8]) -> Result<(usize, SocketAddr), Socks5Error> {
        match self {
            UdpChannel::Direct(s) => s
                .recv_from(buf)
                .await
                .map_err(|e| Socks5Error::Io(e.to_string())),
            UdpChannel::Relay(r) => r.recv_from(buf).await,
        }
    }
}

async fn resolve_ep_host(host: &str) -> Result<IpAddr, Socks5Error> {
    tokio::net::lookup_host((host, 0u16))
        .await
        .map_err(|e| Socks5Error::Io(format!("socks5 服务端地址解析失败：{e}")))?
        .next()
        .map(|sa| sa.ip())
        .ok_or_else(|| Socks5Error::Io("socks5 服务端地址解析无结果".into()))
}

#[cfg(test)]
pub(crate) mod tests {
    use std::sync::Arc;

    use super::*;

    const LOOPBACK: &str = "127.0.0.1";

    pub(crate) struct FakeSocks5 {
        pub(crate) addr: SocketAddr,
        pub(crate) creds_seen: Arc<std::sync::Mutex<Vec<(String, String)>>>,
        pub(crate) conns_seen: Arc<std::sync::atomic::AtomicUsize>,
    }

    pub(crate) async fn spawn_fake_socks5(require_auth: Option<(&str, &str)>) -> FakeSocks5 {
        spawn_fake_socks5_mode(require_auth, FakeMode::Full).await
    }

    #[derive(Clone, Copy, PartialEq, Eq)]
    pub(crate) enum FakeMode {
        Full,
        HangupAfterFirstAssociate,
    }

    pub(crate) async fn spawn_fake_socks5_mode(
        require_auth: Option<(&str, &str)>,
        mode: FakeMode,
    ) -> FakeSocks5 {
        let listener = tokio::net::TcpListener::bind((LOOPBACK, 0)).await.unwrap();
        let addr = listener.local_addr().unwrap();
        let creds_seen = Arc::new(std::sync::Mutex::new(Vec::new()));
        let conns_seen = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let conns_task = Arc::clone(&conns_seen);
        let creds_task = Arc::clone(&creds_seen);
        let require_owned = require_auth.map(|(u, p)| (u.to_string(), p.to_string()));
        tokio::spawn(async move {
            loop {
                let Ok((mut conn, _)) = listener.accept().await else {
                    return;
                };
                let ordinal = conns_task.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                let creds_task = Arc::clone(&creds_task);
                let require_owned = require_owned.clone();
                tokio::spawn(async move {
                    let drop_after = mode == FakeMode::HangupAfterFirstAssociate && ordinal == 0;
                    if serve_fake_client(&mut conn, require_owned, &creds_task, drop_after)
                        .await
                        .is_err()
                    {
                        let _ = conn.shutdown().await;
                    }
                });
            }
        });
        FakeSocks5 {
            addr,
            creds_seen,
            conns_seen,
        }
    }

    async fn serve_fake_client(
        conn: &mut TcpStream,
        require_auth: Option<(String, String)>,
        creds_seen: &std::sync::Mutex<Vec<(String, String)>>,
        drop_after_associate: bool,
    ) -> Result<(), Socks5Error> {
        let mut head = [0u8; 2];
        conn.read_exact(&mut head)
            .await
            .map_err(Socks5Error::from)?;
        if head[0] != SOCKS5_VERSION {
            return Err(Socks5Error::Protocol("fake: 版本不符".into()));
        }
        let mut methods = vec![0u8; usize::from(head[1])];
        conn.read_exact(&mut methods)
            .await
            .map_err(Socks5Error::from)?;
        let want_userpass = require_auth.is_some() && methods.contains(&METHOD_USER_PASS);
        let choose = if want_userpass {
            METHOD_USER_PASS
        } else if methods.contains(&METHOD_NO_AUTH) {
            METHOD_NO_AUTH
        } else {
            conn.write_all(&[SOCKS5_VERSION, 0xFF]).await.ok();
            return Err(Socks5Error::Auth);
        };
        conn.write_all(&[SOCKS5_VERSION, choose])
            .await
            .map_err(Socks5Error::from)?;
        if choose == METHOD_USER_PASS {
            let mut ver = [0u8; 1];
            conn.read_exact(&mut ver).await.map_err(Socks5Error::from)?;
            let mut ulen = [0u8; 1];
            conn.read_exact(&mut ulen)
                .await
                .map_err(Socks5Error::from)?;
            let mut user = vec![0u8; usize::from(ulen[0])];
            conn.read_exact(&mut user)
                .await
                .map_err(Socks5Error::from)?;
            let mut plen = [0u8; 1];
            conn.read_exact(&mut plen)
                .await
                .map_err(Socks5Error::from)?;
            let mut pass = vec![0u8; usize::from(plen[0])];
            conn.read_exact(&mut pass)
                .await
                .map_err(Socks5Error::from)?;
            let user = String::from_utf8_lossy(&user).to_string();
            let pass = String::from_utf8_lossy(&pass).to_string();
            creds_seen
                .lock()
                .expect("creds")
                .push((user.clone(), pass.clone()));
            let (Some(want_u), Some(want_p)) = (
                require_auth.as_ref().map(|(u, _)| u.as_str()),
                require_auth.as_ref().map(|(_, p)| p.as_str()),
            ) else {
                unreachable!()
            };
            let ok = user == want_u && pass == want_p;
            conn.write_all(&[AUTH_VERSION, u8::from(!ok)])
                .await
                .map_err(Socks5Error::from)?;
            if !ok {
                return Err(Socks5Error::Auth);
            }
        }
        let mut req_head = [0u8; 4];
        conn.read_exact(&mut req_head)
            .await
            .map_err(Socks5Error::from)?;
        if req_head[0] != SOCKS5_VERSION {
            return Err(Socks5Error::Protocol("fake: 请求版本不符".into()));
        }
        let (target, consumed) = read_req_target(conn, req_head[3]).await?;
        match req_head[1] {
            CMD_CONNECT => {
                let relay_sock = tokio::net::TcpStream::connect(target)
                    .await
                    .map_err(Socks5Error::from)?;
                conn.write_all(&[
                    SOCKS5_VERSION,
                    REPLY_SUCCEEDED,
                    0x00,
                    ATYP_IPV4,
                    0,
                    0,
                    0,
                    0,
                    0,
                    0,
                ])
                .await
                .map_err(Socks5Error::from)?;
                let _ = tokio::io::copy_bidirectional(conn, &mut { relay_sock }).await;
                Ok(())
            }
            CMD_UDP_ASSOCIATE => {
                let udp = UdpSocket::bind((LOOPBACK, 0))
                    .await
                    .map_err(Socks5Error::from)?;
                let relay_port = udp.local_addr().unwrap().port();
                conn.write_all(&[
                    SOCKS5_VERSION,
                    REPLY_SUCCEEDED,
                    0x00,
                    ATYP_IPV4,
                    127,
                    0,
                    0,
                    1,
                    relay_port.to_be_bytes()[0],
                    relay_port.to_be_bytes()[1],
                ])
                .await
                .map_err(Socks5Error::from)?;
                let _ = consumed;
                if drop_after_associate {
                    return Ok(());
                }
                loop {
                    let mut frame = vec![0u8; 65536];
                    let (n, _src) = match udp.recv_from(&mut frame).await {
                        Ok(v) => v,
                        Err(_) => return Ok(()),
                    };
                    let Ok((target, payload)) = parse_udp_datagram_target(&frame[..n]) else {
                        continue;
                    };
                    let dst: SocketAddr = match target {
                        UdpTarget::Ip(sa) => sa,
                        UdpTarget::Domain(host, port) => {
                            if host.ends_with(".invalid") {
                                SocketAddr::from(([127, 0, 0, 1], port))
                            } else {
                                match tokio::net::lookup_host((host.as_str(), port)).await {
                                    Ok(mut it) => match it.next() {
                                        Some(sa) => sa,
                                        None => continue,
                                    },
                                    Err(_) => continue,
                                }
                            }
                        }
                    };
                    let _ = udp.send_to(payload, dst).await;
                    let mut back = vec![0u8; 65536];
                    if let Ok(Ok((bn, from))) =
                        tokio::time::timeout(Duration::from_secs(2), udp.recv_from(&mut back)).await
                    {
                        if bn == 0 {
                            continue;
                        }
                        if let Ok(f) = frame_udp_datagram(from, &back[..bn]) {
                            let _ = udp.send_to(&f, _src).await;
                        }
                    }
                }
            }
            c => Err(Socks5Error::Protocol(format!("fake: 未知 cmd {c}"))),
        }
    }

    pub(crate) struct FakeSocks5Relay {
        pub(crate) addr: SocketAddr,
        pub(crate) conns_seen: Arc<std::sync::atomic::AtomicUsize>,
        pub(crate) associate_instants: Arc<std::sync::Mutex<Vec<std::time::Instant>>>,
        pub(crate) frames_seen: Arc<std::sync::atomic::AtomicUsize>,
        pub(crate) targets_seen: Arc<std::sync::Mutex<Vec<SocketAddr>>>,
    }

    pub(crate) async fn spawn_fake_socks5_udp_relay(
        hangup_after_ms: Option<u64>,
    ) -> FakeSocks5Relay {
        let listener = tokio::net::TcpListener::bind((LOOPBACK, 0)).await.unwrap();
        let addr = listener.local_addr().unwrap();
        let conns_seen = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let associate_instants = Arc::new(std::sync::Mutex::new(Vec::new()));
        let frames_seen = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let targets_seen = Arc::new(std::sync::Mutex::new(Vec::new()));
        let conns_task = Arc::clone(&conns_seen);
        let instants_task = Arc::clone(&associate_instants);
        let frames_task = Arc::clone(&frames_seen);
        let targets_task = Arc::clone(&targets_seen);
        tokio::spawn(async move {
            let mut ordinal: usize = 0;
            loop {
                let Ok((mut conn, _)) = listener.accept().await else {
                    return;
                };
                let hangup = hangup_after_ms.filter(|_| ordinal == 0);
                ordinal += 1;
                let conns_conn = Arc::clone(&conns_task);
                let instants_conn = Arc::clone(&instants_task);
                let frames_conn = Arc::clone(&frames_task);
                let targets_conn = Arc::clone(&targets_task);
                tokio::spawn(async move {
                    let _ = conns_conn.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                    if serve_relay_client(
                        &mut conn,
                        &instants_conn,
                        &frames_conn,
                        &targets_conn,
                        hangup,
                    )
                    .await
                    .is_err()
                    {
                        let _ = conn.shutdown().await;
                    }
                });
            }
        });
        FakeSocks5Relay {
            addr,
            conns_seen,
            associate_instants,
            frames_seen,
            targets_seen,
        }
    }

    async fn serve_relay_client(
        conn: &mut TcpStream,
        instants: &std::sync::Mutex<Vec<std::time::Instant>>,
        frames_seen: &std::sync::atomic::AtomicUsize,
        targets_seen: &std::sync::Mutex<Vec<SocketAddr>>,
        hangup_after_ms: Option<u64>,
    ) -> Result<(), Socks5Error> {
        let mut head = [0u8; 2];
        conn.read_exact(&mut head)
            .await
            .map_err(Socks5Error::from)?;
        if head[0] != SOCKS5_VERSION {
            return Err(Socks5Error::Protocol("relay: 版本不符".into()));
        }
        let mut methods = vec![0u8; usize::from(head[1])];
        conn.read_exact(&mut methods)
            .await
            .map_err(Socks5Error::from)?;
        if !methods.contains(&METHOD_NO_AUTH) {
            conn.write_all(&[SOCKS5_VERSION, 0xFF]).await.ok();
            return Err(Socks5Error::Auth);
        }
        conn.write_all(&[SOCKS5_VERSION, METHOD_NO_AUTH])
            .await
            .map_err(Socks5Error::from)?;
        let mut req_head = [0u8; 4];
        conn.read_exact(&mut req_head)
            .await
            .map_err(Socks5Error::from)?;
        let (_target, _consumed) = read_req_target(conn, req_head[3]).await?;
        if req_head[1] != CMD_UDP_ASSOCIATE {
            return Err(Socks5Error::Protocol(format!(
                "relay: 仅支持 UDP ASSOCIATE，收到 cmd {}",
                req_head[1]
            )));
        }
        let udp = UdpSocket::bind((LOOPBACK, 0))
            .await
            .map_err(Socks5Error::from)?;
        let relay_port = udp.local_addr().unwrap().port();
        conn.write_all(&[
            SOCKS5_VERSION,
            REPLY_SUCCEEDED,
            0x00,
            ATYP_IPV4,
            127,
            0,
            0,
            1,
            relay_port.to_be_bytes()[0],
            relay_port.to_be_bytes()[1],
        ])
        .await
        .map_err(Socks5Error::from)?;
        instants
            .lock()
            .expect("associate instants")
            .push(std::time::Instant::now());
        if let Some(ms) = hangup_after_ms {
            tokio::time::sleep(Duration::from_millis(ms)).await;
            return Ok(());
        }
        let mut client_src: Option<SocketAddr> = None;
        loop {
            let mut buf = vec![0u8; 65536];
            let (n, src) = match udp.recv_from(&mut buf).await {
                Ok(v) => v,
                Err(_) => return Ok(()),
            };
            if let Ok((target, payload)) = parse_udp_datagram_target(&buf[..n]) {
                client_src = Some(src);
                let dst = match target {
                    UdpTarget::Ip(sa) => sa,
                    UdpTarget::Domain(host, port) => {
                        match tokio::net::lookup_host((host.as_str(), port)).await {
                            Ok(mut it) => match it.next() {
                                Some(sa) => sa,
                                None => continue,
                            },
                            Err(_) => continue,
                        }
                    }
                };
                frames_seen.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                targets_seen.lock().expect("targets").push(dst);
                let _ = udp.send_to(payload, dst).await;
            } else {
                if let Some(client) = client_src {
                    if let Ok(f) = frame_udp_datagram(src, &buf[..n]) {
                        let _ = udp.send_to(&f, client).await;
                    }
                }
            }
        }
    }

    async fn read_req_target(
        conn: &mut TcpStream,
        atyp: u8,
    ) -> Result<(SocketAddr, usize), Socks5Error> {
        match atyp {
            ATYP_IPV4 => {
                let mut buf = [0u8; 6];
                conn.read_exact(&mut buf).await.map_err(Socks5Error::from)?;
                let ip = std::net::Ipv4Addr::new(buf[0], buf[1], buf[2], buf[3]);
                let port = u16::from_be_bytes([buf[4], buf[5]]);
                Ok((SocketAddr::new(IpAddr::V4(ip), port), 6))
            }
            ATYP_DOMAIN => {
                let mut l = [0u8; 1];
                conn.read_exact(&mut l).await.map_err(Socks5Error::from)?;
                let mut buf = vec![0u8; usize::from(l[0]) + 2];
                conn.read_exact(&mut buf).await.map_err(Socks5Error::from)?;
                let host = String::from_utf8_lossy(&buf[..usize::from(l[0])]).to_string();
                let port = u16::from_be_bytes([buf[usize::from(l[0])], buf[usize::from(l[0]) + 1]]);
                let sa: SocketAddr = tokio::net::lookup_host((host.as_str(), port))
                    .await
                    .map_err(Socks5Error::from)?
                    .next()
                    .ok_or_else(|| Socks5Error::Protocol("fake: 域名解析无结果".into()))?;
                Ok((sa, buf.len()))
            }
            ATYP_IPV6 => {
                let mut buf = [0u8; 18];
                conn.read_exact(&mut buf).await.map_err(Socks5Error::from)?;
                let mut segs = [0u16; 8];
                for (i, seg) in segs.iter_mut().enumerate() {
                    *seg = u16::from_be_bytes([buf[i * 2], buf[i * 2 + 1]]);
                }
                let port = u16::from_be_bytes([buf[16], buf[17]]);
                Ok((
                    SocketAddr::new(
                        IpAddr::V6(std::net::Ipv6Addr::new(
                            segs[0], segs[1], segs[2], segs[3], segs[4], segs[5], segs[6], segs[7],
                        )),
                        port,
                    ),
                    18,
                ))
            }
            a => Err(Socks5Error::Protocol(format!("fake: atyp {a}"))),
        }
    }

    async fn spawn_echo_listener() -> SocketAddr {
        let listener = tokio::net::TcpListener::bind((LOOPBACK, 0)).await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            loop {
                let Ok((mut sock, _)) = listener.accept().await else {
                    return;
                };
                tokio::spawn(async move {
                    let mut buf = [0u8; 4096];
                    while let Ok(n) = sock.read(&mut buf).await {
                        if n == 0 || sock.write_all(&buf[..n]).await.is_err() {
                            return;
                        }
                    }
                });
            }
        });
        addr
    }

    pub(crate) fn ep_of(
        fake: &FakeSocks5,
        user: Option<&str>,
        pass: Option<&str>,
    ) -> Socks5Endpoint {
        Socks5Endpoint {
            host: LOOPBACK.into(),
            port: fake.addr.port(),
            username: user.map(str::to_string),
            password: pass.map(str::to_string),
        }
    }

    #[test]
    fn frame_udp_datagram_domain_bytes_and_target_roundtrip() {
        let frame = frame_udp_datagram_target(
            &UdpTarget::Domain("tracker.example".into(), 6881),
            b"payload",
        )
        .unwrap();
        assert_eq!(&frame[0..4], &[0, 0, 0, ATYP_DOMAIN]);
        assert_eq!(frame[4], 15u8);
        assert_eq!(&frame[5..20], b"tracker.example");
        assert_eq!(&frame[20..22], &6881u16.to_be_bytes());
        assert_eq!(&frame[22..], b"payload");
        let (target, rest) = parse_udp_datagram_target(&frame).unwrap();
        assert_eq!(target, UdpTarget::Domain("tracker.example".into(), 6881));
        assert_eq!(rest, b"payload");
        let ip_target: SocketAddr = "127.0.0.1:9000".parse().unwrap();
        let ip_frame = frame_udp_datagram_target(&UdpTarget::Ip(ip_target), b"x").unwrap();
        let (t2, r2) = parse_udp_datagram_target(&ip_frame).unwrap();
        assert_eq!(t2, UdpTarget::Ip(ip_target));
        assert_eq!(r2, b"x");
        assert!(frame_udp_datagram_target(&UdpTarget::Domain(String::new(), 1), b"").is_err());
    }

    #[tokio::test]
    async fn control_keepalive_sets_os_level_options() {
        let fake = spawn_fake_socks5(None).await;
        let stream = TcpStream::connect(fake.addr).await.unwrap();
        assert!(enable_control_keepalive(&stream), "keepalive 设置必须成功");
        let sref = socket2::SockRef::from(&stream);
        let idle = sref.tcp_keepalive_time().expect("读取 TCP_KEEPIDLE");
        assert_eq!(idle, Duration::from_secs(KEEPALIVE_IDLE_SECS));
        let intvl = sref.tcp_keepalive_interval().expect("读取 TCP_KEEPINTVL");
        assert_eq!(intvl, Duration::from_secs(KEEPALIVE_INTERVAL_SECS));
    }

    #[test]
    fn retry_delay_schedule_matches_libtorrent_backoff() {
        assert_eq!(retry_delay_secs(0), 5);
        assert_eq!(retry_delay_secs(1), 5);
        assert_eq!(retry_delay_secs(2), 7);
        assert_eq!(retry_delay_secs(3), 9);
        assert_eq!(retry_delay_secs(4), 13);
        assert_eq!(retry_delay_secs(15), 117);
        assert_eq!(retry_delay_secs(16), 125);
        assert_eq!(retry_delay_secs(200), 125);
        assert_eq!(retry_delay_secs(300), 125);
    }

    #[tokio::test]
    async fn udp_associate_channel_reused_without_new_control_conn() {
        let fake = spawn_fake_socks5(None).await;
        let ep = ep_of(&fake, None, None);
        let chan = UdpChannel::via_socks5(&ep).await.unwrap();
        let echo = tokio::net::UdpSocket::bind((LOOPBACK, 0)).await.unwrap();
        let eport = echo.local_addr().unwrap().port();
        for round in 0..2u32 {
            chan.send_target(
                &UdpTarget::Domain("echo.invalid".into(), eport),
                format!("ping-{round}").as_bytes(),
            )
            .await
            .unwrap();
            let mut buf = [0u8; 64];
            let (n, from) = tokio::time::timeout(Duration::from_secs(3), echo.recv_from(&mut buf))
                .await
                .unwrap()
                .unwrap();
            assert_eq!(&buf[..n], format!("ping-{round}").as_bytes());
            echo.send_to(b"pong", &from).await.unwrap();
        }
        assert_eq!(
            fake.conns_seen.load(std::sync::atomic::Ordering::SeqCst),
            1,
            "ASSOCIATE 控制连接必须复用"
        );
    }

    #[tokio::test]
    async fn parse_endpoint_accepts_auth_and_rejects_other_schemes() {
        let ep = Socks5Endpoint::parse("socks5://10.0.0.7:1080").unwrap();
        assert_eq!(ep.host, "10.0.0.7");
        assert_eq!(ep.port, 1080);
        assert_eq!(ep.username, None);
        let ep = Socks5Endpoint::parse("socks5://carol:pw123@[::1]:1180").unwrap();
        assert_eq!(ep.host, "::1");
        assert_eq!(ep.port, 1180);
        assert_eq!(ep.username.as_deref(), Some("carol"));
        assert_eq!(ep.password.as_deref(), Some("pw123"));
        assert!(Socks5Endpoint::parse("http://10.0.0.7:8080").is_none());
        assert!(Socks5Endpoint::parse("socks5://10.0.0.7").is_none());
        assert!(Socks5Endpoint::parse("socks5://:0").is_none());
    }

    #[tokio::test]
    async fn connect_tunnel_carries_payload_without_auth() {
        let fake = spawn_fake_socks5(None).await;
        let echo = spawn_echo_listener().await;
        let ep = ep_of(&fake, None, None);
        let mut stream = connect_tunnel(&echo.ip().to_string(), echo.port(), &ep, 5)
            .await
            .unwrap();
        stream.write_all(b"ezr-tunnel").await.unwrap();
        let mut buf = [0u8; 10];
        tokio::time::timeout(Duration::from_secs(5), stream.read_exact(&mut buf))
            .await
            .unwrap()
            .unwrap();
        assert_eq!(&buf, b"ezr-tunnel");
    }

    #[tokio::test]
    async fn connect_tunnel_negotiates_rfc1929_user_pass() {
        let fake = spawn_fake_socks5(Some(("u1", "p9"))).await;
        let echo = spawn_echo_listener().await;
        let good = ep_of(&fake, Some("u1"), Some("p9"));
        let mut stream = connect_tunnel(&echo.ip().to_string(), echo.port(), &good, 5)
            .await
            .unwrap();
        stream.write_all(b"authed").await.unwrap();
        let mut buf = [0u8; 6];
        tokio::time::timeout(Duration::from_secs(5), stream.read_exact(&mut buf))
            .await
            .unwrap()
            .unwrap();
        assert_eq!(&buf, b"authed");
        let creds = fake.creds_seen.lock().expect("creds").clone();
        assert!(creds.contains(&("u1".into(), "p9".into())));
        let bad = ep_of(&fake, Some("u1"), Some("wrong"));
        let res = connect_tunnel(&echo.ip().to_string(), echo.port(), &bad, 5).await;
        assert!(matches!(res, Err(Socks5Error::Auth)));
    }

    #[tokio::test]
    async fn udp_associate_relays_datagrams_with_framing_removed() {
        let fake = spawn_fake_socks5(None).await;
        let target = UdpSocket::bind((LOOPBACK, 0)).await.unwrap();
        let target_addr = target.local_addr().unwrap();
        let ep = ep_of(&fake, None, None);
        let chan = UdpChannel::via_socks5(&ep).await.unwrap();
        let chan = match chan {
            UdpChannel::Relay(r) => r,
            UdpChannel::Direct(_) => panic!("应为 Relay"),
        };
        chan.send_to(target_addr, b"ping-udp").await.unwrap();
        let mut buf = [0u8; 64];
        let (n, from) = target.recv_from(&mut buf).await.unwrap();
        assert_eq!(&buf[..n], b"ping-udp");
        target.send_to(b"pong-udp", from).await.unwrap();
        let mut rbuf = [0u8; 64];
        let (rn, src) = chan.recv_from(&mut rbuf).await.unwrap();
        assert_eq!(&rbuf[..rn], b"pong-udp");
        assert_eq!(src, target_addr);
    }

    #[tokio::test]
    async fn udp_channel_direct_roundtrip() {
        let target = UdpSocket::bind((LOOPBACK, 0)).await.unwrap();
        let taddr = target.local_addr().unwrap();
        let chan = UdpChannel::bind_direct((LOOPBACK, 0).into_str_addr().as_str())
            .await
            .unwrap();
        chan.send_to(taddr, b"direct").await.unwrap();
        let mut buf = [0u8; 16];
        let (n, _) = target.recv_from(&mut buf).await.unwrap();
        assert_eq!(&buf[..n], b"direct");
        let chan_addr = chan.local_addr().await.unwrap();
        target.send_to(b"back", chan_addr).await.unwrap();
        let mut rbuf = [0u8; 16];
        let (rn, _) = chan.recv_from(&mut rbuf).await.unwrap();
        assert_eq!(&rbuf[..rn], b"back");
    }

    #[tokio::test]
    async fn frame_and_parse_udp_datagram_roundtrip_v4_v6() {
        let v4: SocketAddr = "10.1.2.3:6881".parse().unwrap();
        let f = frame_udp_datagram(v4, b"ab").unwrap();
        assert_eq!(&f[..4], &[0x00, 0x00, 0x00, ATYP_IPV4]);
        let (src, payload) = parse_udp_datagram(&f).unwrap();
        assert_eq!(src, v4);
        assert_eq!(payload, b"ab");
        let v6: SocketAddr = "[2001:db8::1]:9999".parse().unwrap();
        let f6 = frame_udp_datagram(v6, b"xyz").unwrap();
        assert_eq!(f6[3], ATYP_IPV6);
        let (src6, payload6) = parse_udp_datagram(&f6).unwrap();
        assert_eq!(src6, v6);
        assert_eq!(payload6, b"xyz");
    }

    trait BindStr {
        fn into_str_addr(self) -> String;
    }
    impl BindStr for (&str, u16) {
        fn into_str_addr(self) -> String {
            format!("{}:{}", self.0, self.1)
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProxyKind {
    Http,
    Https,
    Socks5,
}

impl ProxyKind {
    #[must_use]
    pub fn from_label(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "http" => Some(Self::Http),
            "https" => Some(Self::Https),
            "socks5" => Some(Self::Socks5),
            _ => None,
        }
    }

    #[must_use]
    pub fn label(self) -> &'static str {
        self.scheme()
    }

    #[must_use]
    pub fn scheme(self) -> &'static str {
        match self {
            Self::Http => "http",
            Self::Https => "https",
            Self::Socks5 => "socks5",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProxyEndpoint {
    pub url: String,
    pub kind: ProxyKind,
    pub username: Option<String>,
    pub password: Option<String>,
}

pub fn proxy_fingerprint(ep: &ProxyEndpoint) -> String {
    format!(
        "{}\u{1f}{}\u{1f}{}",
        ep.url,
        ep.username.as_deref().unwrap_or(""),
        ep.password.as_deref().unwrap_or("")
    )
}

pub fn socks5_auth_url(base: &str, user: &str, pass: &str) -> Option<String> {
    let mut u = url::Url::parse(base).ok()?;
    if u.scheme() != "socks5" {
        return None;
    }
    u.set_username(user).ok()?;
    u.set_password(Some(pass)).ok()?;
    Some(u.to_string())
}

pub fn bt_socks5_endpoint(ep: Option<&ProxyEndpoint>) -> Option<Socks5Endpoint> {
    let ep = ep?;
    if ep.kind != ProxyKind::Socks5 {
        return None;
    }
    let parsed = Socks5Endpoint::parse(&ep.url)?;
    Some(parsed.with_auth(ep.username.clone(), ep.password.clone()))
}

fn build_endpoint_client(
    builder_factory: &dyn Fn() -> reqwest::ClientBuilder,
    ep: &ProxyEndpoint,
) -> Option<reqwest::Client> {
    let px = match ep.kind {
        ProxyKind::Socks5 => {
            let target = match (&ep.username, &ep.password) {
                (Some(u), Some(pw)) => {
                    socks5_auth_url(&ep.url, u, pw).unwrap_or_else(|| ep.url.clone())
                }
                _ => ep.url.clone(),
            };
            reqwest::Proxy::all(&target).ok()?
        }
        ProxyKind::Http | ProxyKind::Https => {
            let mut px = reqwest::Proxy::all(&ep.url).ok()?;
            if let (Some(u), Some(pw)) = (&ep.username, &ep.password) {
                px = px.basic_auth(u, pw);
            }
            px
        }
    };
    builder_factory().proxy(px).build().ok()
}

pub struct ClientPool {
    base: reqwest::Client,
    builder_factory: Box<dyn Fn() -> reqwest::ClientBuilder + Send + Sync>,
    clients: std::sync::Mutex<std::collections::HashMap<String, reqwest::Client>>,
}

impl ClientPool {
    #[must_use]
    pub fn new(
        builder_factory: impl Fn() -> reqwest::ClientBuilder + Send + Sync + 'static,
    ) -> Self {
        ClientPool {
            base: builder_factory().build().expect("HTTP 客户端构建失败"),
            builder_factory: Box::new(builder_factory),
            clients: std::sync::Mutex::new(std::collections::HashMap::new()),
        }
    }

    #[must_use]
    pub fn base(&self) -> &reqwest::Client {
        &self.base
    }

    #[must_use]
    pub fn client_for(&self, ep: Option<&ProxyEndpoint>) -> reqwest::Client {
        let Some(ep) = ep else {
            return self.base.clone();
        };
        let key = proxy_fingerprint(ep);
        let mut map = self.clients.lock().expect("代理客户端池锁");
        if let Some(c) = map.get(&key) {
            return c.clone();
        }
        let client =
            build_endpoint_client(&self.builder_factory, ep).unwrap_or_else(|| self.base.clone());
        map.insert(key, client.clone());
        client
    }

    #[cfg(test)]
    pub(crate) fn pooled_count(&self) -> usize {
        self.clients.lock().expect("代理客户端池锁").len()
    }
}

#[cfg(test)]
mod endpoint_tests {
    use super::*;

    fn pct_decode(s: &str) -> String {
        let b = s.as_bytes();
        let mut out: Vec<u8> = Vec::with_capacity(b.len());
        let mut i = 0;
        while i < b.len() {
            if b[i] == b'%'
                && i + 2 < b.len()
                && b[i + 1].is_ascii_hexdigit()
                && b[i + 2].is_ascii_hexdigit()
            {
                out.push(u8::from_str_radix(&s[i + 1..i + 3], 16).unwrap());
                i += 3;
            } else {
                out.push(b[i]);
                i += 1;
            }
        }
        String::from_utf8(out).expect("userinfo 解码应为 UTF-8")
    }

    fn ep(kind: ProxyKind, url: &str, user: Option<&str>, pass: Option<&str>) -> ProxyEndpoint {
        ProxyEndpoint {
            url: url.to_string(),
            kind,
            username: user.map(str::to_string),
            password: pass.map(str::to_string),
        }
    }

    fn plain_factory() -> reqwest::ClientBuilder {
        reqwest::Client::builder().no_proxy()
    }

    #[test]
    fn socks5_auth_url_basic() {
        let out =
            socks5_auth_url("socks5://127.0.0.1:1080", "u", "p").expect("socks5 应构造认证 url");
        let u = url::Url::parse(&out).expect("认证 url 应可解析");
        assert_eq!(u.scheme(), "socks5");
        assert_eq!(u.host_str(), Some("127.0.0.1"));
        assert_eq!(u.port(), Some(1080));
        assert_eq!(pct_decode(u.username()), "u");
        assert_eq!(pct_decode(u.password().unwrap_or_default()), "p");
    }

    #[test]
    fn socks5_auth_url_special_chars_roundtrip() {
        let out =
            socks5_auth_url("socks5://h:1", "p@ss:wo/rd", "100%").expect("特殊字符凭证应构造成功");
        let u = url::Url::parse(&out).expect("认证 url 应可解析");
        assert_eq!(u.host_str(), Some("h"), "凭证中的 @ 不破坏 authority");
        assert_eq!(u.port(), Some(1), "凭证中的 : 不破坏端口解析");
        assert_eq!(pct_decode(u.username()), "p@ss:wo/rd");
        assert_eq!(pct_decode(u.password().unwrap_or_default()), "100%");
    }

    #[test]
    fn socks5_auth_url_unicode_and_space_roundtrip() {
        let out =
            socks5_auth_url("socks5://h:1", "用 户", "密 码").expect("非 ASCII 凭证应构造成功");
        let u = url::Url::parse(&out).expect("认证 url 应可解析");
        assert_eq!(u.host_str(), Some("h"));
        assert_eq!(u.port(), Some(1));
        assert_eq!(pct_decode(u.username()), "用 户");
        assert_eq!(pct_decode(u.password().unwrap_or_default()), "密 码");
    }

    #[test]
    fn socks5_auth_url_rejects_non_socks5() {
        assert_eq!(socks5_auth_url("http://127.0.0.1:8080", "u", "p"), None);
        assert_eq!(socks5_auth_url("https://127.0.0.1:8443", "u", "p"), None);
        assert_eq!(
            socks5_auth_url(":://bad", "u", "p"),
            None,
            "解析失败 → None"
        );
    }

    #[test]
    fn build_client_socks5_with_credentials() {
        let e = ep(
            ProxyKind::Socks5,
            "socks5://127.0.0.1:1080",
            Some("u"),
            Some("p"),
        );
        let pool = ClientPool::new(plain_factory);
        let _c = pool.client_for(Some(&e));
        assert_eq!(pool.pooled_count(), 1, "socks5 带凭证 → 代理客户端入池");
    }

    #[test]
    fn build_client_socks5_without_credentials_defensive() {
        let e = ep(ProxyKind::Socks5, "socks5://127.0.0.1:1080", None, None);
        let pool = ClientPool::new(plain_factory);
        let _c = pool.client_for(Some(&e));
        assert_eq!(pool.pooled_count(), 1, "socks5 无凭证防御 → 代理客户端入池");
    }

    #[test]
    fn build_client_http_regression() {
        let anon = ep(ProxyKind::Http, "http://127.0.0.1:8080", None, None);
        let auth = ep(
            ProxyKind::Http,
            "http://127.0.0.1:8080",
            Some("u"),
            Some("p"),
        );
        let pool = ClientPool::new(plain_factory);
        let _a = pool.client_for(Some(&anon));
        let _b = pool.client_for(Some(&auth));
        assert_eq!(
            pool.pooled_count(),
            2,
            "http 匿名/成对凭证 → 代理客户端入池"
        );
    }

    #[test]
    fn build_client_https_with_credentials() {
        let auth = ep(
            ProxyKind::Https,
            "https://127.0.0.1:8443",
            Some("u"),
            Some("p"),
        );
        let anon = ep(ProxyKind::Https, "https://127.0.0.1:8443", None, None);
        let pool = ClientPool::new(plain_factory);
        let _a = pool.client_for(Some(&auth));
        let _b = pool.client_for(Some(&anon));
        assert_eq!(
            pool.pooled_count(),
            2,
            "https 成对凭证/匿名 → 代理客户端入池"
        );
    }

    #[test]
    fn bt_peer_and_udp_channels_only_accept_socks5_task_proxy() {
        assert!(
            bt_socks5_endpoint(Some(&ep(
                ProxyKind::Socks5,
                "socks5://10.0.0.7:1080",
                Some("u1"),
                Some("p1")
            )))
            .is_some(),
            "socks5 任务级代理应放行 peer/udp 通道"
        );
        assert!(
            bt_socks5_endpoint(Some(&ep(
                ProxyKind::Http,
                "http://10.0.0.7:8080",
                None,
                None
            )))
            .is_none(),
            "http 任务级代理不得用于 peer/udp 通道（仅 socks5）"
        );
        assert!(
            bt_socks5_endpoint(Some(&ep(
                ProxyKind::Https,
                "https://10.0.0.7:8443",
                None,
                None
            )))
            .is_none(),
            "https 任务级代理不得用于 peer/udp 通道"
        );
        assert!(bt_socks5_endpoint(None).is_none(), "无代理 = 直连");
    }

    #[test]
    fn bt_socks5_endpoint_carries_task_credentials() {
        let got = bt_socks5_endpoint(Some(&ep(
            ProxyKind::Socks5,
            "socks5://10.0.0.7:1080",
            Some("u1"),
            Some("p1"),
        )))
        .unwrap();
        assert_eq!(got.host, "10.0.0.7");
        assert_eq!(got.port, 1080);
        assert_eq!(got.username.as_deref(), Some("u1"));
        assert_eq!(got.password.as_deref(), Some("p1"));
    }

    #[test]
    fn client_for_caches_by_fingerprint_and_falls_back_to_direct() {
        let pool = ClientPool::new(plain_factory);
        let a = ep(ProxyKind::Socks5, "socks5://127.0.0.1:1080", None, None);
        assert_eq!(pool.pooled_count(), 0, "前置：池为空");

        let _first = pool.client_for(Some(&a));
        assert_eq!(pool.pooled_count(), 1, "首次构建入池");

        let _hit = pool.client_for(Some(&a));
        assert_eq!(
            pool.pooled_count(),
            1,
            "同指纹（url+user+pass 四元组）命中缓存不重建"
        );

        let b = ep(ProxyKind::Socks5, "socks5://127.0.0.1:1081", None, None);
        let _other = pool.client_for(Some(&b));
        assert_eq!(pool.pooled_count(), 2, "不同指纹独立入池");

        let _direct = pool.client_for(None);
        assert_eq!(pool.pooled_count(), 2, "直连臂不经过代理池");
    }

    #[test]
    fn proxy_fingerprint_distinguishes_url_user_and_password() {
        let base = ep(ProxyKind::Socks5, "socks5://127.0.0.1:1080", None, None);
        let with_user = ep(
            ProxyKind::Socks5,
            "socks5://127.0.0.1:1080",
            Some("u1"),
            None,
        );
        let other_user = ep(
            ProxyKind::Socks5,
            "socks5://127.0.0.1:1080",
            Some("u2"),
            None,
        );
        let other_url = ep(ProxyKind::Socks5, "socks5://127.0.0.1:1082", None, None);
        let f = |e: &ProxyEndpoint| proxy_fingerprint(e);
        assert_ne!(f(&base), f(&with_user), "无凭据与有凭据指纹不同");
        assert_ne!(f(&with_user), f(&other_user), "不同用户指纹不同");
        assert_ne!(f(&base), f(&other_url), "不同地址指纹不同");
        assert_eq!(
            f(&base),
            f(&ep(
                ProxyKind::Socks5,
                "socks5://127.0.0.1:1080",
                None,
                None
            )),
            "同构指纹稳定"
        );
    }

    #[test]
    fn socks5_error_display_covers_all_variants() {
        assert_eq!(
            Socks5Error::Protocol("坏帧".to_string()).to_string(),
            "socks5 协议错误：坏帧"
        );
        assert_eq!(
            Socks5Error::Io("连接中断".to_string()).to_string(),
            "socks5 IO 错误：连接中断"
        );
        assert_eq!(Socks5Error::Auth.to_string(), "socks5 认证失败");
        assert_eq!(
            Socks5Error::Reply(7).to_string(),
            "socks5 服务端拒绝（code 7）"
        );
    }
}
