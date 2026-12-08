use std::io::BufReader;

pub(crate) fn read_request_head(c: &std::net::TcpStream) -> String {
    use std::io::{BufRead, BufReader};
    let mut head = String::new();
    let mut reader = BufReader::new(c);
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).unwrap_or(0) == 0 {
            break;
        }
        if line == "\r\n" || line == "\n" {
            break;
        }
        head.push_str(&line);
    }
    head
}

pub(crate) fn drain_request_head(c: &std::net::TcpStream) {
    use std::io::{BufRead, BufReader};
    let mut r = BufReader::new(c.try_clone().expect("try_clone"));
    let mut line = String::new();
    while r.read_line(&mut line).unwrap_or(0) > 0 {
        if line == "\r\n" {
            break;
        }
        line.clear();
    }
}

fn stub_per_conn(
    response: &'static [u8],
    after: impl Fn(&mut std::net::TcpStream) + Clone + Send + 'static,
) -> std::net::SocketAddr {
    let listener = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let addr = listener.local_addr().unwrap();
    std::thread::spawn(move || {
        for conn in listener.incoming().flatten() {
            let after = after.clone();
            std::thread::spawn(move || {
                use std::io::Write;
                let mut c = conn;
                drain_request_head(&c);
                let _ = c.write_all(response);
                let _ = c.flush();
                after(&mut c);
            });
        }
    });
    addr
}

pub(crate) fn stub_trickle() -> std::net::SocketAddr {
    stub_per_conn(
        b"HTTP/1.1 200 OK\r\nContent-Length: 1000000\r\nAccept-Ranges: bytes\r\nConnection: close\r\n\r\n",
        |c| {
            use std::io::Write;
            for _ in 0..100 {
                let _ = c.write_all(&[9u8; 200]);
                let _ = c.flush();
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
        },
    )
}

pub(crate) fn stub_serve(
    mut handler: impl FnMut(&mut std::net::TcpStream, &str) + Send + 'static,
) -> std::net::SocketAddr {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    std::thread::spawn(move || {
        for c in listener.incoming().flatten() {
            let mut c = c;
            let head = read_request_head(&c);
            handler(&mut c, &head);
        }
    });
    addr
}

pub(crate) fn stub_always_500() -> std::net::SocketAddr {
    stub_per_conn(
        b"HTTP/1.1 500 Internal Server Error\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
        |_| {},
    )
}

pub(crate) async fn pump(
    app: &mut crate::app::App,
    secs: u64,
    done: impl Fn(&crate::app::App) -> bool,
) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(secs);
    while std::time::Instant::now() < deadline {
        app.tick().await;
        if done(app) {
            return;
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
}

pub(crate) async fn add_task_and_wait(
    cfg: crate::model::config::Config,
    reg: &std::path::Path,
    dir: &std::path::Path,
    addr: std::net::SocketAddr,
    target: crate::model::TaskState,
) -> crate::app::App {
    let mut a = crate::app::App::new(cfg, reg.to_string_lossy().into_owned());
    a.add_cli_task(
        format!("http://{addr}/f.bin"),
        Some(dir.to_string_lossy().into_owned()),
        Some(1),
        None,
    );
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
    while std::time::Instant::now() < deadline {
        a.tick().await;
        if a.tasks[0].state == target {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    a
}

pub(crate) fn read_mock_request(r: &mut BufReader<std::net::TcpStream>) -> Option<Option<String>> {
    use std::io::BufRead;
    let mut line = String::new();
    if r.read_line(&mut line).is_err() || line.is_empty() {
        return None;
    }
    let mut range = None;
    loop {
        let mut h = String::new();
        if r.read_line(&mut h).is_err() || h.trim().is_empty() {
            break;
        }
        if let Some((k, v)) = h.split_once(':') {
            if k.trim().eq_ignore_ascii_case("range") {
                range = Some(v.trim().to_string());
            }
        }
    }
    Some(range)
}

pub(crate) fn serve_mock_body(
    w: &mut std::net::TcpStream,
    start: u64,
    limit: u64,
    slow_ms: Option<u64>,
    fill: impl Fn(&mut [u8], u64),
) {
    use std::io::Write;
    let mut buf = vec![0u8; 8192];
    let mut pos = start;
    while pos < limit {
        let n = (limit - pos).min(8192) as usize;
        fill(&mut buf[..n], pos);
        if w.write_all(&buf[..n]).is_err() {
            break;
        }
        pos += n as u64;
        if let Some(ms) = slow_ms {
            std::thread::sleep(std::time::Duration::from_millis(ms));
        }
    }
}

pub(crate) const TORRENT_FILES: &[(&str, u64)] = &[("sub/a.txt", 5), ("b.bin", 7)];

pub(crate) fn write_announce_list_torrent(
    dir: &std::path::Path,
    file_name: &str,
    files: Option<&[(&str, u64)]>,
) -> String {
    let pieces = [0u8; 20];
    let mut buf = Vec::new();
    buf.extend_from_slice(b"d8:announce14:udp://seed/ann");
    buf.extend_from_slice(b"13:announce-listl");
    buf.extend_from_slice(b"l12:udp://l1/annee");
    match files {
        None => {
            buf.extend_from_slice(b"4:infod6:lengthi12e4:name3:tor12:piece lengthi4e6:pieces20:");
        }
        Some(entries) => {
            buf.extend_from_slice(b"4:infod5:filesl");
            for (path, len) in entries {
                buf.extend_from_slice(format!("d6:lengthi{len}e4:pathl").as_bytes());
                for seg in path.split('/') {
                    buf.extend_from_slice(format!("{}:{seg}", seg.len()).as_bytes());
                }
                buf.extend_from_slice(b"ee");
            }
            buf.extend_from_slice(b"e4:name3:tor12:piece lengthi4e6:pieces20:");
        }
    }
    buf.extend_from_slice(&pieces);
    buf.push(b'e');
    buf.push(b'e');
    let path = dir.join(file_name);
    std::fs::write(&path, &buf).unwrap();
    path.to_string_lossy().to_string()
}

pub(crate) fn parse_torrent_at(path: &str) -> crate::bt::metainfo::TorrentMeta {
    let bytes = std::fs::read(path).unwrap();
    crate::bt::metainfo::TorrentMeta::parse(&bytes).unwrap()
}
