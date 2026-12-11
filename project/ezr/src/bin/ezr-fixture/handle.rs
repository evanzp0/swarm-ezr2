use std::io::BufReader;
use std::net::TcpStream;
use std::path::PathBuf;
use std::sync::Arc;

use crate::gate::{next_ordinal, ordinal_scope};
use crate::query::parse_query;
use crate::request::{read_request, AccessLog};
use crate::respond::{emit, plan_response, EmitEnd};

pub fn handle(mut stream: TcpStream, root: Arc<PathBuf>, log: Arc<AccessLog>) {
    let mut reader = BufReader::new(stream.try_clone().expect("clone 失败"));
    let req = read_request(&mut reader).ok().flatten();
    let Some(req) = req else { return };
    let (path_raw, kv) = parse_query(&req.target);
    let ordinal = next_ordinal(&path_raw, &ordinal_scope(&kv));
    let file_name = path_raw.trim_start_matches('/').to_string();
    let base = root.join(&file_name);
    let plan = plan_response(
        &kv,
        &base,
        &file_name,
        &req.target,
        req.range.as_deref(),
        ordinal,
    );
    log.log(
        &req.method,
        &req.target,
        req.range.as_deref(),
        req.accept_encoding.as_deref(),
        plan.status(),
    );
    if matches!(emit(&mut stream, plan), EmitEnd::PeerClosed) {
        log.log_closed(&req.target);
    }
}

#[cfg(test)]
mod handle_tests {
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::Arc;

    use super::*;
    use crate::request::AccessLog;

    fn spawn_fixture() -> (u16, PathBuf) {
        let dir = crate::testenv::uniq_tmp_dir("ezr-fx-h");
        let data: Vec<u8> = (0..3000u32).map(|i| (i % 251) as u8).collect();
        std::fs::write(dir.join("f.bin"), &data).unwrap();
        std::fs::write(dir.join("streamy.bin"), &data).unwrap();
        std::fs::write(dir.join("chunked-x.bin"), &data).unwrap();
        std::fs::write(dir.join("norange-8m.bin"), &data).unwrap();
        std::fs::write(dir.join("eight-m.bin"), &data).unwrap();
        let big = std::fs::File::create(dir.join("big-100m.bin")).unwrap();
        big.set_len(100 * 1024 * 1024).unwrap();
        std::fs::create_dir_all(dir.join("page")).unwrap();
        std::fs::write(dir.join("page/app.html"), b"<html><body>app</body></html>").unwrap();
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        let log = Arc::new(AccessLog::open(None));
        let root_dir = dir.clone();
        std::thread::spawn(move || {
            for conn in listener.incoming().flatten() {
                let root = Arc::new(root_dir.clone());
                let log = Arc::clone(&log);
                std::thread::spawn(move || handle(conn, root, log));
            }
        });
        (port, dir)
    }

    fn get(port: u16, target: &str, extra: &[&str]) -> Vec<u8> {
        let mut c = TcpStream::connect(("127.0.0.1", port)).unwrap();
        c.set_read_timeout(Some(std::time::Duration::from_secs(5)))
            .unwrap();
        let mut req = format!("GET {target} HTTP/1.1\r\nHost: t\r\n");
        for e in extra {
            req.push_str(e);
            req.push_str("\r\n");
        }
        req.push_str("\r\n");
        c.write_all(req.as_bytes()).unwrap();
        let mut buf = Vec::new();
        let _ = c.read_to_end(&mut buf);
        buf
    }

    fn body_of(resp: &[u8]) -> Vec<u8> {
        resp.windows(4)
            .position(|w| w == b"\r\n\r\n")
            .map(|p| resp[p + 4..].to_vec())
            .unwrap_or_default()
    }

    fn head_of(resp: &[u8]) -> String {
        String::from_utf8_lossy(
            resp.split_once_str(b"\r\n\r\n")
                .map(|(h, _)| h)
                .unwrap_or(resp),
        )
        .into_owned()
    }

    trait SplitOnce {
        fn split_once_str(&self, sep: &[u8]) -> Option<(&[u8], &[u8])>;
    }
    impl SplitOnce for [u8] {
        fn split_once_str(&self, sep: &[u8]) -> Option<(&[u8], &[u8])> {
            (0..=self.len().saturating_sub(sep.len()))
                .find(|&i| &self[i..i + sep.len()] == sep)
                .map(|i| (&self[..i], &self[i + sep.len()..]))
        }
    }

    #[test]
    fn norange_filename_prefix_ignores_range_header() {
        let (port, dir) = spawn_fixture();
        let resp = get(port, "/norange-8m.bin", &["Range: bytes=0-9"]);
        let head = head_of(&resp);
        assert!(head.starts_with("HTTP/1.1 200 OK\r\n"), "{head}");
        assert!(!head.contains("Accept-Ranges"));
        assert_eq!(body_of(&resp).len(), 3000);
        drop(dir);
    }

    #[test]
    fn chunked_filename_prefix_serves_without_content_length() {
        let (port, dir) = spawn_fixture();
        let resp = get(port, "/chunked-x.bin", &[]);
        let head = head_of(&resp);
        assert!(head.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(!head.contains("Content-Length:"), "{head}");
        assert!(head.contains("Transfer-Encoding: chunked"));
        drop(dir);
    }

    #[test]
    fn marker_file_switches_same_url_mode_at_runtime() {
        let (port, dir) = spawn_fixture();
        let resp = get(port, "/eight-m.bin", &["Range: bytes=0-9"]);
        assert!(head_of(&resp).starts_with("HTTP/1.1 206 Partial Content\r\n"));
        std::fs::write(dir.join("eight-m.bin.norange"), b"").unwrap();
        let resp = get(port, "/eight-m.bin", &["Range: bytes=0-9"]);
        let head = head_of(&resp);
        assert!(head.starts_with("HTTP/1.1 200 OK\r\n"), "{head}");
        assert!(!head.contains("Accept-Ranges"));
        assert_eq!(body_of(&resp).len(), 3000);
        std::fs::remove_file(dir.join("eight-m.bin.norange")).unwrap();
        let resp = get(port, "/eight-m.bin", &["Range: bytes=0-9"]);
        assert!(head_of(&resp).starts_with("HTTP/1.1 206 Partial Content\r\n"));
        drop(dir);
    }

    #[test]
    fn peer_close_writes_closed_event_row() {
        let dir = crate::testenv::uniq_tmp_dir("ezr-fx-close");
        std::fs::write(dir.join("f.bin"), vec![0u8; 4 * 1024 * 1024]).unwrap();
        let log_path = dir.join("access.jsonl");
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        let log = Arc::new(AccessLog::open(log_path.to_str()));
        let root = Arc::new(dir.clone());
        std::thread::spawn(move || {
            for conn in listener.incoming().flatten() {
                let root = Arc::clone(&root);
                let log = Arc::clone(&log);
                std::thread::spawn(move || handle(conn, root, log));
            }
        });
        let mut c = TcpStream::connect(("127.0.0.1", port)).unwrap();
        c.write_all(b"GET /f.bin HTTP/1.1\r\nHost: t\r\n\r\n")
            .unwrap();
        c.set_read_timeout(Some(std::time::Duration::from_secs(5)))
            .unwrap();
        let mut head = vec![0u8; 1];
        let _ = c.read_exact(&mut head);
        drop(c);
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        let mut closed = false;
        while std::time::Instant::now() < deadline {
            let rows = std::fs::read_to_string(format!("{}.closed.jsonl", log_path.display()))
                .unwrap_or_default();
            if rows.contains("\"event\":\"closed\"") && rows.contains("/f.bin") {
                closed = true;
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        assert!(closed, "客户端中途断开应落 closed 事件行");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn full_200_bytes_exact() {
        let (port, dir) = spawn_fixture();
        let resp = get(port, "/f.bin", &[]);
        let head = head_of(&resp);
        assert!(head.starts_with("HTTP/1.1 200 OK\r\n"), "{head}");
        assert!(head.contains("Content-Length: 3000"));
        assert!(head.contains("Accept-Ranges: bytes"));
        assert!(head.contains("ETag: \"f.bin-3000\""));
        let expected: Vec<u8> = (0..3000u32).map(|i| (i % 251) as u8).collect();
        assert_eq!(body_of(&resp), expected);
        drop(dir);
    }

    #[test]
    fn range_206_bytes_exact() {
        let (port, dir) = spawn_fixture();
        let resp = get(port, "/f.bin", &["Range: bytes=100-199"]);
        let head = head_of(&resp);
        assert!(
            head.starts_with("HTTP/1.1 206 Partial Content\r\n"),
            "{head}"
        );
        assert!(head.contains("Content-Range: bytes 100-199/3000"));
        assert!(head.contains("Content-Length: 100"));
        let expected: Vec<u8> = (100..200u32).map(|i| (i % 251) as u8).collect();
        assert_eq!(body_of(&resp), expected);
        let resp = get(port, "/f.bin", &["Range: bytes=2990-"]);
        assert!(head_of(&resp).contains("Content-Range: bytes 2990-2999/3000"));
        assert_eq!(body_of(&resp).len(), 10);
        drop(dir);
    }

    #[test]
    fn range_out_of_bounds_is_416() {
        let (port, dir) = spawn_fixture();
        let resp = get(port, "/f.bin", &["Range: bytes=3000-"]);
        assert!(head_of(&resp).starts_with("HTTP/1.1 416 Range Not Satisfiable\r\n"));
        drop(dir);
    }

    #[test]
    fn norange_ignores_range_header() {
        let (port, dir) = spawn_fixture();
        let resp = get(port, "/f.bin?norange=1", &["Range: bytes=0-9"]);
        let head = head_of(&resp);
        assert!(head.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(!head.contains("Accept-Ranges"));
        assert_eq!(body_of(&resp).len(), 3000);
        drop(dir);
    }

    #[test]
    fn ghost_404_and_missing_file() {
        let (port, dir) = spawn_fixture();
        let resp = get(port, "/ghost-404.bin", &[]);
        assert!(head_of(&resp).starts_with("HTTP/1.1 404 Not Found\r\n"));
        let resp = get(port, "/no-such.bin", &[]);
        assert!(head_of(&resp).starts_with("HTTP/1.1 404 Not Found\r\n"));
        drop(dir);
    }

    #[test]
    fn status_injection_and_redirect_chain() {
        let (port, dir) = spawn_fixture();
        let resp = get(port, "/f.bin?status=503&retry_after=10", &[]);
        let head = head_of(&resp);
        assert!(head.starts_with("HTTP/1.1 503 Injected\r\n"), "{head}");
        assert!(head.contains("Retry-After: 10"));
        let resp = get(port, "/f.bin?redirect=2", &[]);
        let head = head_of(&resp);
        assert!(head.starts_with("HTTP/1.1 302 Found\r\n"));
        assert!(head.contains("Location: /f.bin?redirect=1"));
        let resp = get(port, "/f.bin?redirect=0", &[]);
        assert!(head_of(&resp).starts_with("HTTP/1.1 200 OK\r\n"));
        drop(dir);
    }

    #[test]
    fn fail_window_limits_status_injection_to_ordinals() {
        let (port, dir) = spawn_fixture();
        let head = head_of(&get(port, "/f.bin?status=403&fail_until=2&w=fw1", &[]));
        assert!(head.starts_with("HTTP/1.1 403 Injected\r\n"), "{head}");
        let head = head_of(&get(port, "/f.bin?status=403&fail_until=2&w=fw1", &[]));
        assert!(head.starts_with("HTTP/1.1 403 Injected\r\n"), "{head}");
        let head = head_of(&get(port, "/f.bin?status=403&fail_until=2&w=fw1", &[]));
        assert!(
            head.starts_with("HTTP/1.1 200 OK\r\n"),
            "窗口关闭后同路径请求不再注入: {head}"
        );
        let head = head_of(&get(port, "/f.bin?status=403&fail_until=2&w=fw2", &[]));
        assert!(
            head.starts_with("HTTP/1.1 403 Injected\r\n"),
            "新窗口域重新计数: {head}"
        );
        drop(dir);
    }

    #[test]
    fn slow_window_limits_speed_to_ordinals() {
        let (port, dir) = spawn_fixture();
        let t0 = std::time::Instant::now();
        let resp = get(port, "/f.bin?speed=1024&slow_until=1&w=sw1", &[]);
        let first = t0.elapsed();
        let _ = body_of(&resp);
        let t1 = std::time::Instant::now();
        let resp = get(port, "/f.bin?speed=1024&slow_until=1&w=sw1", &[]);
        let second = t1.elapsed();
        let _ = body_of(&resp);
        assert!(
            first >= std::time::Duration::from_millis(2800),
            "序号 1 限速（3000B @1KB/s ≈ 2.9s）实测 {first:?}"
        );
        assert!(
            second < std::time::Duration::from_millis(1500),
            "序号 2 窗口外全速实测 {second:?}"
        );
        drop(dir);
    }

    #[test]
    fn stall_ms_delays_body_after_headers() {
        let (port, dir) = spawn_fixture();
        let mut c = TcpStream::connect(("127.0.0.1", port)).unwrap();
        c.set_read_timeout(Some(std::time::Duration::from_secs(5)))
            .unwrap();
        c.write_all(b"GET /f.bin?stall_ms=800&stall_until=1 HTTP/1.1\r\nHost: t\r\n\r\n")
            .unwrap();
        let mut buf = vec![0u8; 8192];
        let t0 = std::time::Instant::now();
        let n = c.read(&mut buf).unwrap();
        let head_time = t0.elapsed();
        let head = String::from_utf8_lossy(&buf[..n.min(2048)]).into_owned();
        assert!(head.contains("Content-Length: 3000"), "{head}");
        assert!(
            head_time < std::time::Duration::from_millis(400),
            "headers 应即发（body 延迟语义）实测 {head_time:?}"
        );
        let mut rest = Vec::new();
        let _ = c.read_to_end(&mut rest);
        assert!(!rest.is_empty(), "stall 后 body 应继续供数");
        drop(c);
        drop(dir);
    }

    #[test]
    fn html_served_as_text_html() {
        let (port, dir) = spawn_fixture();
        let resp = get(port, "/page/app.html", &[]);
        let head = head_of(&resp);
        assert!(head.starts_with("HTTP/1.1 200 OK\r\n"), "{head}");
        assert!(head.contains("Content-Type: text/html"), "{head}");
        let body = String::from_utf8_lossy(&body_of(&resp)).into_owned();
        assert!(body.contains("<html>"));
        drop(dir);
    }

    #[test]
    fn swapsize_truncates_and_extends() {
        let (port, dir) = spawn_fixture();
        let resp = get(port, "/f.bin?swapsize=100", &[]);
        let head = head_of(&resp);
        assert!(head.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(head.contains("Content-Length: 100"));
        assert!(head.contains("ETag: \"f.bin-100\""));
        let expected: Vec<u8> = (0..100u32).map(|i| (i % 251) as u8).collect();
        assert_eq!(body_of(&resp), expected);
        let resp = get(port, "/f.bin?swapsize=3010", &[]);
        let body = body_of(&resp);
        assert_eq!(body.len(), 3010);
        assert!(body[3000..].iter().all(|&b| b == 0xAB));
        drop(dir);
    }

    #[test]
    fn streamy_chunked_no_content_length_and_range_falls_to_200() {
        let (port, dir) = spawn_fixture();
        let resp = get(port, "/streamy.bin", &[]);
        let head = head_of(&resp);
        assert!(head.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(!head.contains("Content-Length:"));
        assert!(head.contains("Transfer-Encoding: chunked"));
        let body = body_of(&resp);
        let mut data = Vec::new();
        let mut i = 0;
        while i < body.len() {
            let line_end = body[i..]
                .windows(2)
                .position(|w| w == b"\r\n")
                .expect("chunk size line")
                + i;
            let size =
                usize::from_str_radix(std::str::from_utf8(&body[i..line_end]).unwrap().trim(), 16)
                    .unwrap();
            if size == 0 {
                break;
            }
            data.extend_from_slice(&body[line_end + 2..line_end + 2 + size]);
            i = line_end + 2 + size + 2;
        }
        let expected: Vec<u8> = (0..3000u32).map(|i| (i % 251) as u8).collect();
        assert_eq!(data, expected);
        let resp = get(port, "/streamy.bin", &["Range: bytes=0-9"]);
        let head = head_of(&resp);
        assert!(head.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(!head.contains("Content-Range"));
        drop(dir);
    }

    #[test]
    fn disconnect_cuts_connection_mid_body() {
        let (port, dir) = spawn_fixture();
        let mut c = TcpStream::connect(("127.0.0.1", port)).unwrap();
        c.set_read_timeout(Some(std::time::Duration::from_secs(5)))
            .unwrap();
        c.write_all(b"GET /f.bin?disconnect=100 HTTP/1.1\r\nHost: t\r\n\r\n")
            .unwrap();
        let mut buf = Vec::new();
        let _ = c.read_to_end(&mut buf);
        let (h, b) = buf.split_once_str(b"\r\n\r\n").unwrap();
        assert_eq!(b.len(), 100);
        let head = String::from_utf8_lossy(h).into_owned();
        assert!(head.starts_with("HTTP/1.1 200 OK\r\n"), "{head}");
        assert!(head.contains("Content-Length: 3000"));
        drop(dir);
    }

    #[test]
    fn etag_override_and_noheaders_and_cd() {
        let (port, dir) = spawn_fixture();
        let resp = get(port, "/f.bin?etag=XYZ", &[]);
        assert!(head_of(&resp).contains("ETag: XYZ"));
        let resp = get(port, "/f.bin?noheaders=1", &[]);
        let head = head_of(&resp);
        assert!(!head.contains("ETag:"));
        assert!(!head.contains("Last-Modified:"));
        let resp = get(port, "/f.bin?cd=renamed.bin", &[]);
        assert!(head_of(&resp).contains("Content-Disposition: attachment; filename=renamed.bin"));
        drop(dir);
    }

    #[test]
    fn big_sparse_file_streams_without_materializing() {
        let (port, dir) = spawn_fixture();
        let mut c = TcpStream::connect(("127.0.0.1", port)).unwrap();
        c.set_read_timeout(Some(std::time::Duration::from_secs(5)))
            .unwrap();
        c.write_all(b"GET /big-100m.bin HTTP/1.1\r\nHost: t\r\n\r\n")
            .unwrap();
        let mut buf = vec![0u8; 8192];
        let n = c.read(&mut buf).unwrap();
        let head = String::from_utf8_lossy(&buf[..n.min(2048)]).into_owned();
        assert!(head.contains("Content-Length: 104857600"), "{head}");
        drop(c);
        drop(dir);
    }

    #[test]
    fn access_log_records_predicted_status() {
        let dir = crate::testenv::uniq_tmp_dir("ezr-fx-hlog");
        std::fs::write(dir.join("f.bin"), vec![0u8; 100]).unwrap();
        let log_path = dir.join("access.jsonl");
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        let log = Arc::new(AccessLog::open(log_path.to_str()));
        let root = Arc::new(dir.clone());
        std::thread::spawn(move || {
            for conn in listener.incoming().flatten() {
                let root = Arc::clone(&root);
                let log = Arc::clone(&log);
                std::thread::spawn(move || handle(conn, root, log));
            }
        });
        let _ = get(port, "/f.bin", &[]);
        let _ = get(port, "/f.bin", &["Range: bytes=0-9"]);
        let _ = get(port, "/f.bin?status=429&fail_until=1&w=lg1", &[]);
        let _ = get(port, "/ghost-404.bin", &[]);
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
        let mut rows = String::new();
        while std::time::Instant::now() < deadline {
            rows = std::fs::read_to_string(&log_path).unwrap_or_default();
            if rows.matches('\n').count() >= 4 {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        let statuses: Vec<u16> = rows
            .lines()
            .filter_map(|l| {
                let idx = l.find("\"status\":")?;
                l[idx + 9..]
                    .split(',')
                    .next()?
                    .trim_end_matches('}')
                    .parse()
                    .ok()
            })
            .collect();
        assert_eq!(
            statuses,
            vec![200, 206, 429, 404],
            "status 按序落日志: {rows}"
        );
        std::fs::remove_dir_all(&dir).ok();
    }
}
