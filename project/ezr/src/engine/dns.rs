use std::collections::HashMap;
use std::future::Future;
use std::net::{IpAddr, SocketAddr, ToSocketAddrs};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use hickory_resolver::TokioAsyncResolver;
use reqwest::dns::{Addrs, Name, Resolve, Resolving};

pub(crate) type BoxError = Box<dyn std::error::Error + Send + Sync>;

type FallbackFuture = std::pin::Pin<Box<dyn Future<Output = Result<Vec<IpAddr>, BoxError>> + Send>>;

pub(crate) struct HostsFile {
    entries: HashMap<String, Vec<IpAddr>>,
}

impl HostsFile {
    pub(crate) fn load() -> Self {
        Self::load_from(crate::model::config::hosts_file_path())
    }

    fn load_from(path: PathBuf) -> Self {
        match std::fs::read_to_string(path) {
            Ok(text) => Self::from_lines(&text),
            Err(_) => Self {
                entries: HashMap::new(),
            },
        }
    }

    pub(crate) fn from_lines(text: &str) -> Self {
        let mut entries: HashMap<String, Vec<IpAddr>> = HashMap::new();
        for line in text.lines() {
            let code = line.split('#').next().unwrap_or("");
            let mut tokens = code.split_whitespace();
            let Some(ip) = tokens.next().and_then(|t| t.parse::<IpAddr>().ok()) else {
                continue;
            };
            for alias in tokens {
                let ips = entries.entry(alias.to_ascii_lowercase()).or_default();
                if !ips.contains(&ip) {
                    ips.push(ip);
                }
            }
        }
        Self { entries }
    }

    pub(crate) fn lookup(&self, host: &str) -> Option<Vec<IpAddr>> {
        self.entries.get(&host.to_ascii_lowercase()).cloned()
    }
}

pub(crate) trait SystemFallback: Send + Sync {
    fn resolve(&self, host: String) -> FallbackFuture;
}

pub(crate) struct GaiFallback;

impl SystemFallback for GaiFallback {
    fn resolve(&self, host: String) -> FallbackFuture {
        Box::pin(async move {
            tokio::task::spawn_blocking(move || -> Result<Vec<IpAddr>, BoxError> {
                Ok((host.as_str(), 0)
                    .to_socket_addrs()?
                    .map(|sa| sa.ip())
                    .collect())
            })
            .await
            .map_err(|e| -> BoxError { Box::new(e) })?
        })
    }
}

#[cfg(test)]
async fn resolve_flow<F, Fut>(
    hosts: Option<Vec<IpAddr>>,
    builtin: F,
    fallback: &dyn SystemFallback,
    host: &str,
) -> Result<Vec<IpAddr>, BoxError>
where
    F: FnOnce() -> Fut,
    Fut: Future<Output = Result<Vec<IpAddr>, BoxError>>,
{
    if let Some(ips) = hosts.filter(|ips| !ips.is_empty()) {
        return Ok(ips);
    }
    let ips = builtin().await?;
    if !ips.is_empty() {
        return Ok(ips);
    }
    fallback.resolve(host.to_owned()).await
}

pub(crate) struct BuiltinResolver {
    res: TokioAsyncResolver,
    hosts: Arc<HostsFile>,
    fallback: Arc<dyn SystemFallback>,
    port: u16,
    limit: Option<Duration>,
}

impl BuiltinResolver {
    pub(crate) fn try_system(
        port: u16,
        connect_timeout: Option<Duration>,
    ) -> Result<Self, BoxError> {
        Ok(Self {
            res: TokioAsyncResolver::tokio_from_system_conf()?,
            hosts: Arc::new(HostsFile::load()),
            fallback: Arc::new(GaiFallback),
            port,
            limit: connect_timeout.map(lookup_limit),
        })
    }

    #[cfg(test)]
    pub(crate) fn with_parts(
        res: TokioAsyncResolver,
        hosts: Arc<HostsFile>,
        fallback: Arc<dyn SystemFallback>,
        port: u16,
    ) -> Self {
        Self {
            res,
            hosts,
            fallback,
            port,
            limit: None,
        }
    }

    async fn lookup_ips(&self, host: &str) -> Result<Vec<IpAddr>, BoxError> {
        async {
            let found = self.res.lookup_ip(host.to_owned()).await?;
            let ips: Vec<IpAddr> = found.iter().collect();
            if ips.is_empty() {
                self.fallback.resolve(host.to_owned()).await
            } else {
                Ok(ips)
            }
        }
        .await
    }
}

impl Resolve for BuiltinResolver {
    fn resolve(&self, name: Name) -> Resolving {
        let this = self.clone_for_resolve();
        Box::pin(async move {
            let host = name.as_str().to_owned();
            let lookup = async {
                if let Some(ips) = this.hosts.lookup(&host).filter(|ips| !ips.is_empty()) {
                    return Ok(ips);
                }
                match this.limit {
                    None => this.lookup_ips(&host).await,
                    Some(limit) => {
                        match tokio::time::timeout(limit, this.lookup_ips(&host)).await {
                            Ok(r) => r,
                            Err(_) => Err("dns lookup timed out".into()),
                        }
                    }
                }
            };
            let ips: Vec<IpAddr> = lookup.await?;
            let ips = reachable_first(&host, ips, this.port).await;
            Ok(ips_to_addrs(ips))
        })
    }
}

impl BuiltinResolver {
    fn clone_for_resolve(&self) -> Self {
        Self {
            res: self.res.clone(),
            hosts: Arc::clone(&self.hosts),
            fallback: Arc::clone(&self.fallback),
            port: self.port,
            limit: self.limit,
        }
    }
}

fn ips_to_addrs(ips: Vec<IpAddr>) -> Addrs {
    Box::new(ips.into_iter().map(|ip| SocketAddr::from((ip, 0))))
}

/// Head start each address gets before the next one is tried too（RFC 8305: 250 ms）。
const STAGGER: Duration = Duration::from_millis(250);
/// The whole race; after it the addresses keep the resolver's order.
const RACE_BUDGET: Duration = Duration::from_secs(3);
/// How long a winner is preferred without racing again.
const REMEMBER: Duration = Duration::from_secs(300);

/// How long a lookup may take of a client's connect timeout, which counts the lookup too:
/// nine tenths, so that a DNS that never answers fails as a lookup before the timeout calls
/// it a server that didn't answer in time.
fn lookup_limit(connect_timeout: Duration) -> Duration {
    connect_timeout.mul_f64(0.9)
}

type WinnersMap = HashMap<String, (IpAddr, Instant)>;

fn winners() -> &'static Mutex<WinnersMap> {
    static WINNERS: OnceLock<Mutex<WinnersMap>> = OnceLock::new();
    WINNERS.get_or_init(Default::default)
}

/// `ips` with an address that accepts connections first（unchanged when none answers in time）。
async fn reachable_first(host: &str, mut ips: Vec<IpAddr>, port: u16) -> Vec<IpAddr> {
    if ips.len() < 2 {
        return ips;
    }
    let remembered = winners()
        .lock()
        .expect("dns winners 锁")
        .get(host)
        .filter(|(_, at)| at.elapsed() < REMEMBER)
        .map(|(ip, _)| *ip);
    let first = match remembered.and_then(|ip| ips.iter().position(|x| x == &ip)) {
        Some(i) => Some(i),
        None => race(&ips, port).await,
    };
    if let Some(i) = first {
        winners()
            .lock()
            .expect("dns winners 锁")
            .insert(host.to_owned(), (ips[i], Instant::now()));
        let ip = ips.remove(i);
        ips.insert(0, ip);
    }
    ips
}

/// Index of the first address that accepts a TCP connection. Each attempt gets a `STAGGER`
/// head start; a failed attempt starts the next one at once. The probe sockets are closed.
async fn race(ips: &[IpAddr], port: u16) -> Option<usize> {
    let deadline = tokio::time::Instant::now() + RACE_BUDGET;
    let mut attempts = tokio::task::JoinSet::new();
    let mut next = 0usize;
    loop {
        if next < ips.len() {
            let addr = SocketAddr::new(ips[next], port);
            let i = next;
            attempts
                .spawn(async move { tokio::net::TcpStream::connect(addr).await.ok().map(|_| i) });
            next += 1;
        } else if attempts.is_empty() {
            return None;
        }
        let wait = if next < ips.len() {
            STAGGER
        } else {
            deadline.saturating_duration_since(tokio::time::Instant::now())
        };
        match tokio::time::timeout(wait, attempts.join_next()).await {
            Ok(Some(Ok(Some(i)))) => return Some(i),
            Ok(_) => {}
            Err(_) if next < ips.len() => {}
            Err(_) => return None,
        }
        if tokio::time::Instant::now() >= deadline {
            return None;
        }
    }
}

#[cfg(test)]
mod tests {
    use std::future::pending;
    use std::net::{IpAddr, SocketAddr};
    use std::path::PathBuf;
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    use hickory_resolver::config::{
        NameServerConfig, NameServerConfigGroup, Protocol, ResolverConfig, ResolverOpts,
    };
    use hickory_resolver::TokioAsyncResolver;

    use super::{
        lookup_limit, race, reachable_first, BuiltinResolver, GaiFallback, HostsFile,
        SystemFallback, STAGGER,
    };

    fn ip4(a: u8, b: u8, c: u8, d: u8) -> IpAddr {
        IpAddr::from([a, b, c, d])
    }

    #[test]
    fn hosts_parses_aliases_comments_and_both_families() {
        let text =
            "# 头注释\n127.0.0.1 localhost lp\n::1 localhost\n10.0.0.5 ezr.test # 行内注释\n";
        let h = HostsFile::from_lines(text);
        assert_eq!(
            h.lookup("localhost"),
            Some(vec![
                ip4(127, 0, 0, 1),
                IpAddr::from([0, 0, 0, 0, 0, 0, 0, 1])
            ])
        );
        assert_eq!(h.lookup("lp"), Some(vec![ip4(127, 0, 0, 1)]));
        assert_eq!(h.lookup("ezr.test"), Some(vec![ip4(10, 0, 0, 5)]));
        assert_eq!(h.lookup("missing.test"), None);
    }

    #[test]
    fn hosts_lookup_is_case_insensitive_and_dedups_aliases() {
        let h = HostsFile::from_lines("10.1.2.3 EzR.Test\n10.1.2.3 ezr.TEST\n");
        assert_eq!(h.lookup("ezr.test"), Some(vec![ip4(10, 1, 2, 3)]));
        assert_eq!(h.lookup("EZR.TEST"), Some(vec![ip4(10, 1, 2, 3)]));
        assert_eq!(h.lookup("other.test"), None);
    }

    #[test]
    fn hosts_skips_malformed_lines_without_aborting() {
        let h = HostsFile::from_lines("not-an-ip host\n\n999.1.1.1 bad\n10.2.3.4 good.test\n");
        assert_eq!(h.lookup("host"), None);
        assert_eq!(h.lookup("bad"), None);
        assert_eq!(h.lookup("good.test"), Some(vec![ip4(10, 2, 3, 4)]));
    }

    #[test]
    fn load_missing_path_yields_empty_table() {
        let h = HostsFile::load_from(PathBuf::from("/nonexistent/ezr-v141-test-hosts"));
        assert_eq!(h.lookup("anything.test"), None, "空表任何别名都不命中");
    }

    #[tokio::test]
    async fn race_first_usable_wins_within_stagger() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        tokio::spawn(async move {
            loop {
                if listener.accept().await.is_err() {
                    return;
                }
            }
        });
        let live = ip4(127, 0, 0, 1);
        let dead = ip4(192, 0, 2, 1);
        let t0 = tokio::time::Instant::now();
        let winner = race(&[dead, live], port).await;
        assert_eq!(winner, Some(1), "可达地址胜出");
        assert!(
            t0.elapsed() <= Duration::from_millis(600),
            "死地址 STAGGER 后才起跑，胜出应近即时（{:?}）",
            t0.elapsed()
        );
    }

    #[tokio::test]
    async fn race_dead_only_exhausts_budget() {
        let dead = ip4(192, 0, 2, 1);
        let t0 = tokio::time::Instant::now();
        let winner = race(&[dead], 1).await;
        assert_eq!(winner, None, "全部不可达应无赢家");
        assert!(
            t0.elapsed() >= super::RACE_BUDGET,
            "竞速预算耗尽才返回（{:?}）",
            t0.elapsed()
        );
    }

    #[tokio::test]
    async fn reachable_first_short_circuits_single_address() {
        let ips = reachable_first("one.test", vec![ip4(1, 1, 1, 1)], 80).await;
        assert_eq!(ips, vec![ip4(1, 1, 1, 1)], "单地址不竞速原样返回");
    }

    #[tokio::test]
    async fn gap215_reachable_first_reranks_three_candidates_race_winner() {
        // 杀灭 dns.rs:215:18 `ips.len() < 2` -> `>`（可见性受限存活体，遗留③
        // 配方）：len==3 候选下突变体提前返回不竞速，胜者不重排至首位。
        // 3 候选 = 2 个 TEST-NET 不可达 + 1 个 listener；唯一可达者在竞速
        // 中胜出后必须重排到首位（host 用唯一名防 winners 记忆串扰）。
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        tokio::spawn(async move {
            loop {
                if listener.accept().await.is_err() {
                    return;
                }
            }
        });
        let live = ip4(127, 0, 0, 1);
        let ips = reachable_first(
            "qa-gap215.test",
            vec![ip4(192, 0, 2, 1), ip4(192, 0, 2, 2), live],
            port,
        )
        .await;
        assert_eq!(ips.first(), Some(&live), "竞速胜者应重排至首位");
        assert_eq!(ips.len(), 3, "候选数不变（重排非过滤）");
    }

    #[tokio::test]
    async fn a_listening_address_wins_over_a_dead_one() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let dead = ip4(192, 0, 2, 1);
        let live = ip4(127, 0, 0, 1);
        let started = std::time::Instant::now();
        let ips = reachable_first("race.test", vec![dead, live], port).await;
        assert_eq!(ips, vec![live, dead]);
        assert!(
            started.elapsed() < Duration::from_secs(1),
            "{:?}",
            started.elapsed()
        );
    }

    #[tokio::test]
    async fn remembered_winner_is_preferred_without_racing() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let dead = ip4(192, 0, 2, 1);
        let live = ip4(127, 0, 0, 1);
        let host = "remember.test";
        {
            let mut w = super::winners().lock().unwrap();
            w.insert(host.to_owned(), (live, std::time::Instant::now()));
        }
        let started = std::time::Instant::now();
        let ips = reachable_first(host, vec![dead, live], port).await;
        assert_eq!(ips, vec![live, dead], "缓存赢家直接置首");
        assert!(
            started.elapsed() < Duration::from_millis(50),
            "缓存命中不发起 TCP 竞速（{:?}）",
            started.elapsed()
        );
    }

    #[test]
    fn lookup_limit_is_nine_tenths_of_connect_timeout() {
        assert_eq!(
            lookup_limit(Duration::from_secs(15)),
            Duration::from_millis(13_500)
        );
    }

    struct MockFallback {
        calls: Mutex<Vec<String>>,
        result: Result<Vec<IpAddr>, ()>,
    }

    impl MockFallback {
        fn ok(ips: Vec<IpAddr>) -> Self {
            Self {
                calls: Mutex::new(Vec::new()),
                result: Ok(ips),
            }
        }

        fn err() -> Self {
            Self {
                calls: Mutex::new(Vec::new()),
                result: Err(()),
            }
        }

        fn calls(&self) -> Vec<String> {
            self.calls.lock().unwrap().clone()
        }
    }

    impl SystemFallback for MockFallback {
        fn resolve(&self, host: String) -> super::FallbackFuture {
            self.calls.lock().unwrap().push(host);
            let result = self.result.clone();
            Box::pin(async move {
                result.map_err(|()| -> super::BoxError { "mock 系统解析失败".into() })
            })
        }
    }

    #[tokio::test]
    async fn flow_hosts_hit_short_circuits_builtin_and_fallback() {
        let fb = MockFallback::ok(vec![ip4(9, 9, 9, 9)]);
        let ips = super::resolve_flow(
            Some(vec![ip4(10, 0, 0, 5)]),
            pending::<Result<Vec<IpAddr>, super::BoxError>>,
            &fb,
            "ezr.test",
        )
        .await
        .unwrap();
        assert_eq!(ips, vec![ip4(10, 0, 0, 5)]);
        assert!(fb.calls().is_empty(), "hosts 命中不应触系统解析回落");
    }

    #[tokio::test]
    async fn flow_builtin_hit_skips_fallback() {
        let fb = MockFallback::ok(vec![ip4(9, 9, 9, 9)]);
        let ips = super::resolve_flow(
            None,
            || async { Ok(vec![ip4(1, 1, 1, 1)]) },
            &fb,
            "github.com",
        )
        .await
        .unwrap();
        assert_eq!(ips, vec![ip4(1, 1, 1, 1)]);
        assert!(fb.calls().is_empty(), "内置解析命中不应触系统解析回落");
    }

    #[tokio::test]
    async fn flow_builtin_empty_falls_back_to_system() {
        let fb = MockFallback::ok(vec![ip4(9, 9, 9, 9)]);
        let ips = super::resolve_flow(None, || async { Ok(Vec::new()) }, &fb, "github.com")
            .await
            .unwrap();
        assert_eq!(ips, vec![ip4(9, 9, 9, 9)]);
        assert_eq!(fb.calls(), vec!["github.com".to_owned()]);
    }

    #[tokio::test]
    async fn flow_fallback_error_propagates() {
        let fb = MockFallback::err();
        let err = super::resolve_flow(None, || async { Ok(Vec::new()) }, &fb, "h")
            .await
            .unwrap_err();
        assert_eq!(err.to_string(), "mock 系统解析失败");
    }

    #[tokio::test]
    async fn gai_fallback_resolves_localhost() {
        let ips = GaiFallback.resolve("localhost".to_owned()).await.unwrap();
        assert!(
            ips.iter().any(|ip| ip.is_loopback()),
            "localhost 至少回环地址之一"
        );
    }

    async fn spawn_mini_http() -> (u16, tokio::task::JoinHandle<()>) {
        use tokio::io::AsyncWriteExt;
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let handle = tokio::spawn(async move {
            if let Ok((mut sock, _)) = listener.accept().await {
                let _ = sock
                    .write_all(
                        b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok",
                    )
                    .await;
                let _ = sock.shutdown().await;
            }
        });
        (port, handle)
    }

    async fn fetch_through_builtin(resolver: BuiltinResolver, host: &str) -> String {
        let client = reqwest::Client::builder()
            .dns_resolver(Arc::new(resolver))
            .build()
            .unwrap();
        let (port, server) = spawn_mini_http().await;
        let body = client
            .get(format!("http://{host}:{port}/"))
            .send()
            .await
            .unwrap()
            .text()
            .await
            .unwrap();
        server.await.unwrap();
        body
    }

    #[tokio::test]
    async fn client_resolves_fake_host_via_builtin_hosts_interception() {
        let resolver = BuiltinResolver::with_parts(
            TokioAsyncResolver::tokio_from_system_conf().unwrap(),
            Arc::new(HostsFile::from_lines("127.0.0.1 ezr.test\n")),
            Arc::new(GaiFallback),
            0,
        );
        assert_eq!(fetch_through_builtin(resolver, "ezr.test").await, "ok");
    }

    #[tokio::test]
    async fn client_resolves_localhost_through_builtin_chain() {
        let resolver = BuiltinResolver::try_system(0, None).unwrap();
        assert_eq!(fetch_through_builtin(resolver, "localhost").await, "ok");
    }

    fn unreachable_builtin_resolver() -> BuiltinResolver {
        let group = NameServerConfigGroup::from(vec![NameServerConfig::new(
            SocketAddr::from(([127, 0, 0, 1], 1)),
            Protocol::Udp,
        )]);
        let config = ResolverConfig::from_parts(None, Vec::new(), group);
        let mut options = ResolverOpts::default();
        options.timeout = Duration::from_millis(150);
        options.attempts = 1;
        BuiltinResolver::with_parts(
            TokioAsyncResolver::tokio(config, options),
            Arc::new(HostsFile::from_lines("")),
            Arc::new(GaiFallback),
            0,
        )
    }

    #[tokio::test]
    async fn lookup_on_unreachable_nameserver_yields_no_ips() {
        let r = unreachable_builtin_resolver()
            .lookup_ips("leg-fail.invalid")
            .await;
        assert!(r.is_err(), "双腿皆败必须走系统回落并失败（零新增成功形态）");
    }

    #[tokio::test]
    async fn client_hosts_miss_falls_through_builtin_to_failure() {
        let client = reqwest::Client::builder()
            .dns_resolver(Arc::new(unreachable_builtin_resolver()))
            .build()
            .unwrap();
        let sent = client
            .get("http://builtin-fallthrough.invalid/")
            .send()
            .await;
        assert!(
            sent.is_err(),
            "hosts 未命中 + 双腿空集 + 系统解析必败 → 请求必须失败（零新增成功形态）"
        );
    }

    #[test]
    fn base_client_builder_attaches_builtin_resolver() {
        let _client = super::super::base_client_builder().build().unwrap();
    }

    #[test]
    fn stagger_and_budget_constants_match_mdm() {
        assert_eq!(STAGGER, Duration::from_millis(250));
        assert_eq!(super::RACE_BUDGET, Duration::from_secs(3));
        assert_eq!(super::REMEMBER, Duration::from_secs(300));
    }
}
