use std::fmt;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

pub(crate) const RETRY_DELAY: Duration = Duration::from_secs(1);
pub(crate) const RETRY_CAP: Duration = Duration::from_secs(30);
pub(crate) const RETRY_AFTER_CAP: Duration = Duration::from_secs(300);
pub(crate) const MAX_RETRIES: u32 = 5;

pub(crate) const RANGES_UNKNOWN: u8 = 0;
pub(crate) const RANGES_YES: u8 = 1;
pub(crate) const RANGES_NO: u8 = 2;

pub(crate) const MAX_REDIRECTS: usize = 20;

/// MDM Error 族移植（批次 2 交付，MDM download.rs Error 逐变体对位，遗留项④裁决
/// 20261201 coder）：分类面（to_failure/is_fatal/transient/link_dead/Display）为
/// D95「完全移植」语义的一部分，变体集与 MDM 逐一对应不裁剪。零 ezr 触发源变体的
/// 归属：BotCheck = MDM 浏览器化/sites 机制（cf-mitigated，#376）——D96 不移植面；
/// LinkExpired = MDM 链接刷新流（应用层）——D96；BadState = MDM 续传状态机——ezr
/// 由 consistency::check 的 Invalidated/FileChanged 臂承载；ChecksumMismatch = MDM
/// 引擎摘要发布校验——ezr 校验在应用层（D96 应用层职责保留）。NoSpace/DiskFull/TooBigForDrive/DriveGone 由 From<io::Error> 磁盘写路径构造（在消费）；
/// DestinationUnavailable 零 ezr 触发源（D96 完全移植面保留，同上分支归属）。
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NetKind {
    Connect,
    Timeout,
    Lost,
    Tls,
}

#[allow(dead_code)]
#[derive(Clone, Debug)]
pub(crate) enum Error {
    Http(Arc<reqwest::Error>),
    Status(reqwest::StatusCode),
    BotCheck,
    Throttled(reqwest::StatusCode, Option<Duration>),
    BadRange(String),
    ShortBody,
    FileChanged,
    NoRanges,
    BadState(String),
    Io(Arc<std::io::Error>),
    NoSpace { needed: u64, free: u64 },
    DiskFull,
    TooBigForDrive { size: u64, file_system: String },
    Cancelled,
    DestinationUnavailable(PathBuf),
    DriveGone,
    GotWebPage,
    RangesUnavailable,
    LinkExpired,
    SlowConnection,
    ChecksumMismatch(&'static str),
    Net { kind: NetKind, cause: String },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Http(e) => write!(f, "{}", describe_http(e)),
            Error::Status(s) => write!(f, "server answered {s}"),
            Error::BotCheck => write!(f, "the site's bot check refused the download"),
            Error::Throttled(s, _) => write!(f, "server busy ({s})"),
            Error::BadRange(what) => write!(f, "server sent an unexpected range: {what}"),
            Error::ShortBody => write!(f, "connection closed before the segment was complete"),
            Error::FileChanged => write!(f, "the file changed on the server"),
            Error::NoRanges => write!(f, "the server does not support ranges"),
            Error::BadState(what) => write!(f, "cannot resume: {what}"),
            Error::Io(e) => write!(f, "disk: {e}"),
            Error::NoSpace { needed, free } => {
                write!(f, "not enough disk space: {needed} needed, {free} free")
            }
            Error::DiskFull => write!(f, "the disk is full"),
            Error::TooBigForDrive { size, file_system } => {
                write!(f, "{size} is too big for this {file_system} drive")
            }
            Error::Cancelled => write!(f, "cancelled"),
            Error::DestinationUnavailable(p) => {
                write!(f, "the folder {} is not available", p.display())
            }
            Error::DriveGone => write!(f, "the drive or network share is no longer available"),
            Error::GotWebPage => write!(f, "the site sent a web page instead of the file"),
            Error::RangesUnavailable => write!(f, "the server did not send the requested part"),
            Error::LinkExpired => write!(f, "the download link has expired"),
            Error::SlowConnection => write!(f, "much slower than the other connections"),
            Error::ChecksumMismatch(algo) => write!(f, "the file's {algo} checksum doesn't match"),
            Error::Net { kind, cause } => write!(f, "{}", describe_net(*kind, cause)),
        }
    }
}

impl Error {
    pub(crate) fn link_dead(&self) -> bool {
        matches!(self, Error::Status(s) if matches!(s.as_u16(), 401 | 403 | 404 | 410 | 416))
            || matches!(
                self,
                Error::GotWebPage | Error::LinkExpired | Error::BotCheck
            )
    }

    pub(crate) fn is_fatal(&self) -> bool {
        matches!(
            self,
            Error::FileChanged
                | Error::NoRanges
                | Error::BadState(_)
                | Error::Io(_)
                | Error::NoSpace { .. }
                | Error::DiskFull
                | Error::TooBigForDrive { .. }
                | Error::DestinationUnavailable(_)
                | Error::DriveGone
                | Error::Cancelled
                | Error::ChecksumMismatch(_)
        )
    }

    pub(crate) fn transient(&self) -> bool {
        match self {
            Error::Throttled(..) => true,
            Error::Status(s) => matches!(s.as_u16(), 500 | 502 | 504),
            Error::Http(h) => h.is_connect() || h.is_timeout() || h.is_request() || h.is_body(),
            Error::ShortBody => true,
            Error::Net { kind, .. } => *kind != NetKind::Tls,
            _ => false,
        }
    }

    pub(crate) fn refused(&self) -> bool {
        match self {
            Error::Throttled(..) => true,
            Error::Status(s) => s.as_u16() == 403,
            Error::Http(h) => h.is_connect(),
            Error::Net { kind, .. } => *kind == NetKind::Connect,
            _ => false,
        }
    }
}

pub(crate) fn retry_wait(failures: u32, e: &Error) -> Option<Duration> {
    match e {
        Error::Throttled(_, Some(after)) => Some((*after).min(RETRY_AFTER_CAP)),
        _ if failures > 1 => Some((RETRY_DELAY * 2u32.pow((failures - 2).min(10))).min(RETRY_CAP)),
        _ => None,
    }
}

fn describe_http(e: &reqwest::Error) -> String {
    let what = if e.is_timeout() {
        "the server did not answer in time"
    } else if e.is_connect() {
        "cannot connect to the server"
    } else if e.is_body() || e.is_decode() {
        "the connection was lost while receiving data"
    } else if e.is_redirect() {
        "too many redirects"
    } else {
        "network error"
    };
    let mut cause = None;
    let mut source = std::error::Error::source(e);
    while let Some(s) = source {
        cause = Some(s.to_string());
        source = s.source();
    }
    match cause.map(|c| strip_os_error_code(&c)) {
        Some(c) if !c.is_empty() && !c.contains("://") => format!("{what} ({c})"),
        _ => what.to_owned(),
    }
}

fn describe_net(kind: NetKind, cause: &str) -> String {
    let what = match kind {
        NetKind::Connect => "cannot connect to the server",
        NetKind::Timeout => "the server did not answer in time",
        NetKind::Lost => "the connection was lost while receiving data",
        NetKind::Tls => "the secure connection failed",
    };
    if cause.is_empty() {
        what.to_owned()
    } else {
        format!("{what} ({cause})")
    }
}

pub(crate) fn strip_os_error_code(s: &str) -> String {
    let s = match s.rfind(" (os error ") {
        Some(i) if s.ends_with(')') => &s[..i],
        _ => s,
    };
    s.trim().trim_end_matches('.').to_owned()
}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        #[cfg(unix)]
        if matches!(e.raw_os_error(), Some(6 | 19))
            || (cfg!(target_os = "linux") && e.raw_os_error() == Some(123))
        {
            return Error::DriveGone;
        }
        match e.kind() {
            std::io::ErrorKind::StorageFull | std::io::ErrorKind::QuotaExceeded => Error::DiskFull,
            _ => Error::Io(Arc::new(e)),
        }
    }
}

impl From<reqwest::Error> for Error {
    fn from(e: reqwest::Error) -> Self {
        Error::Http(Arc::new(e))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn status(n: u16) -> Error {
        Error::Status(reqwest::StatusCode::from_u16(n).expect("status"))
    }

    #[test]
    fn link_dead_family_matches_mdm() {
        for code in [401, 403, 404, 410, 416] {
            assert!(status(code).link_dead(), "{code} must be link dead");
        }
        assert!(Error::GotWebPage.link_dead());
        assert!(Error::BotCheck.link_dead());
        assert!(Error::LinkExpired.link_dead());
        assert!(!status(503).link_dead());
        assert!(!Error::ShortBody.link_dead());
    }

    #[test]
    fn fatal_family_matches_mdm() {
        assert!(Error::FileChanged.is_fatal());
        assert!(Error::NoRanges.is_fatal());
        assert!(Error::BadState("x".into()).is_fatal());
        assert!(Error::DiskFull.is_fatal());
        assert!(Error::DriveGone.is_fatal());
        assert!(Error::Cancelled.is_fatal());
        assert!(Error::ChecksumMismatch("sha-256").is_fatal());
        assert!(!status(503).is_fatal());
        assert!(!Error::ShortBody.is_fatal());
        assert!(!Error::SlowConnection.is_fatal());
    }

    #[test]
    fn transient_family_matches_mdm() {
        assert!(Error::Throttled(reqwest::StatusCode::TOO_MANY_REQUESTS, None).transient());
        for code in [500, 502, 504] {
            assert!(status(code).transient(), "{code}");
        }
        assert!(Error::ShortBody.transient());
        assert!(Error::Net {
            kind: NetKind::Connect,
            cause: String::new()
        }
        .transient());
        assert!(
            !Error::Net {
                kind: NetKind::Tls,
                cause: String::new()
            }
            .transient(),
            "TLS failure is fatal, not transient"
        );
        assert!(!status(404).transient());
    }

    #[test]
    fn refused_family_matches_mdm() {
        assert!(Error::Throttled(reqwest::StatusCode::SERVICE_UNAVAILABLE, None).refused());
        assert!(status(403).refused());
        assert!(Error::Net {
            kind: NetKind::Connect,
            cause: String::new()
        }
        .refused());
        assert!(!status(404).refused());
        assert!(!Error::ShortBody.refused());
    }

    #[test]
    fn retry_wait_ladder_is_mdm() {
        let busy = Error::Throttled(reqwest::StatusCode::TOO_MANY_REQUESTS, None);
        let delayed = Error::Throttled(
            reqwest::StatusCode::TOO_MANY_REQUESTS,
            Some(Duration::from_secs(120)),
        );
        assert_eq!(retry_wait(1, &busy), None, "first retry at once");
        assert_eq!(retry_wait(2, &busy), Some(Duration::from_secs(1)));
        assert_eq!(retry_wait(3, &busy), Some(Duration::from_secs(2)));
        assert_eq!(retry_wait(4, &busy), Some(Duration::from_secs(4)));
        assert_eq!(retry_wait(5, &busy), Some(Duration::from_secs(8)));
        assert_eq!(retry_wait(6, &busy), Some(Duration::from_secs(16)));
        assert_eq!(
            retry_wait(7, &busy),
            Some(Duration::from_secs(30)),
            "capped"
        );
        assert_eq!(retry_wait(8, &busy), Some(Duration::from_secs(30)));
        assert_eq!(
            retry_wait(2, &delayed),
            Some(Duration::from_secs(120)),
            "Retry-After wins"
        );
        let too_long = Error::Throttled(
            reqwest::StatusCode::SERVICE_UNAVAILABLE,
            Some(Duration::from_secs(400)),
        );
        assert_eq!(retry_wait(1, &too_long), Some(RETRY_AFTER_CAP));
    }

    #[test]
    fn io_errors_classify_like_mdm() {
        let full = std::io::Error::from(std::io::ErrorKind::StorageFull);
        assert!(matches!(Error::from(full), Error::DiskFull));
        let gone = std::io::Error::from_raw_os_error(6);
        assert!(matches!(Error::from(gone), Error::DriveGone), "ENXIO");
        let plain = std::io::Error::other("bad");
        assert!(matches!(Error::from(plain), Error::Io(_)));
    }

    #[test]
    fn os_error_codes_are_stripped_from_causes() {
        assert_eq!(
            strip_os_error_code("connection refused (os error 111)"),
            "connection refused"
        );
        assert_eq!(strip_os_error_code("no such file"), "no such file");
    }
    #[test]
    fn describe_net_arms_are_mdm_wording() {
        assert_eq!(
            describe_net(NetKind::Connect, ""),
            "cannot connect to the server"
        );
        assert_eq!(
            describe_net(NetKind::Timeout, ""),
            "the server did not answer in time"
        );
        assert_eq!(
            describe_net(NetKind::Lost, ""),
            "the connection was lost while receiving data"
        );
        assert_eq!(
            describe_net(NetKind::Tls, ""),
            "the secure connection failed"
        );
        assert_eq!(
            describe_net(NetKind::Connect, "no route"),
            "cannot connect to the server (no route)"
        );
    }

    async fn bind_loopback() -> (tokio::net::TcpListener, std::net::SocketAddr) {
        let l = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("loopback bind");
        let addr = l.local_addr().expect("addr");
        (l, addr)
    }

    async fn serve_loopback(l: tokio::net::TcpListener, payload: Vec<u8>, hold: bool) {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};

        loop {
            let Ok((mut s, _)) = l.accept().await else {
                break;
            };
            let mut buf = [0u8; 1024];
            let _ = tokio::time::timeout(Duration::from_millis(500), s.read(&mut buf)).await;
            if hold {
                tokio::time::sleep(Duration::from_secs(3)).await;
            } else {
                let _ = s.write_all(&payload).await;
            }
            let _ = s.shutdown().await;
        }
    }

    #[tokio::test]
    async fn describe_http_arms_classify_on_loopback_errors() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};

        let client = reqwest::Client::builder()
            .no_proxy()
            .timeout(Duration::from_millis(800))
            .build()
            .expect("client");

        let refused_addr = {
            let l = tokio::net::TcpListener::bind("127.0.0.1:0")
                .await
                .expect("bind");
            let a = l.local_addr().expect("addr");
            drop(l);
            a
        };
        let e = client
            .get(format!("http://{refused_addr}/f.bin"))
            .send()
            .await
            .expect_err("已关闭端口必须拒连");
        assert!(e.is_connect(), "refused 场景应判 connect");
        let out = describe_http(&e);
        assert!(
            out.starts_with("cannot connect to the server"),
            "got: {out}"
        );
        assert!(!out.contains("os error"), "os error 码剥离，got: {out}");

        let (l, addr) = bind_loopback().await;
        tokio::spawn(serve_loopback(l, b"NOT-HTTP\r\n\r\n".to_vec(), false));
        let e = client
            .get(format!("http://{addr}/f.bin"))
            .send()
            .await
            .expect_err("非 HTTP 头必须解码失败");
        assert!(
            !e.is_decode(),
            "reqwest 0.12 实测：hyper 头解析错误归 Request 类而非 Decode，err={e:?}"
        );
        assert_eq!(
            describe_http(&e),
            "network error (invalid HTTP version parsed)",
            "Parse(Version) 落 else 臂 + cause 括注格式化"
        );

        let (l, addr) = bind_loopback().await;
        tokio::spawn(serve_loopback(
            l,
            b"HTTP/1.1 200 OK\r\nContent-Length: 100\r\n\r\nabc".to_vec(),
            false,
        ));
        let r = client
            .get(format!("http://{addr}/f.bin"))
            .send()
            .await
            .expect("头已到");
        let e = r.bytes().await.expect_err("截断 body 必报错");
        assert!(
            e.is_decode(),
            "reqwest 0.12 实测：body 读错误包 Decode 外层（is_body=false），err={e:?}"
        );
        let out = describe_http(&e);
        assert!(
            out.starts_with("the connection was lost while receiving data"),
            "got: {out}"
        );
        assert!(!out.contains("os error"), "got: {out}");

        let (l, addr) = bind_loopback().await;
        let redir =
            format!("HTTP/1.1 302 Found\r\nLocation: http://{addr}/r\r\nContent-Length: 0\r\n\r\n");
        tokio::spawn(serve_loopback(l, redir.into_bytes(), false));
        let e = client
            .get(format!("http://{addr}/r"))
            .send()
            .await
            .expect_err("重定向环必须报错");
        assert!(e.is_redirect(), "重定向环场景应判 redirect");
        assert_eq!(
            describe_http(&e),
            "too many redirects (too many redirects)",
            "cause 与主文同词时括注保留（hyper 重定向哨兵）"
        );

        let (l, addr) = bind_loopback().await;
        tokio::spawn(serve_loopback(l, Vec::new(), true));
        let e = client
            .get(format!("http://{addr}/slow"))
            .send()
            .await
            .expect_err("不应答必须超时");
        assert!(e.is_timeout(), "静默服务器场景应判 timeout");
        assert_eq!(
            describe_http(&e),
            "the server did not answer in time (operation timed out)"
        );
    }
}
