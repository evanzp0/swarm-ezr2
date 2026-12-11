use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};

use crate::gate::{fail_gate, slow_gate, stall_gate};
use crate::query::qget;
use crate::range::parse_range;

pub fn write_head(
    w: &mut impl Write,
    status: u16,
    reason: &str,
    headers: &[(&str, String)],
) -> std::io::Result<()> {
    let mut head =
        format!("HTTP/1.1 {status} {reason}\r\nServer: ezr-fixture\r\nConnection: close\r\n");
    for (k, v) in headers {
        head.push_str(&format!("{k}: {v}\r\n"));
    }
    head.push_str("\r\n");
    w.write_all(head.as_bytes())
}

#[derive(Debug)]
pub struct SimplePlan {
    pub status: u16,
    pub reason: &'static str,
    pub headers: Vec<(&'static str, String)>,
}

#[derive(Debug)]
pub struct FilePlan {
    pub status: u16,
    pub reason: &'static str,
    pub headers: Vec<(&'static str, String)>,
    pub body: Body,
    pub start: u64,
    pub length: u64,
    pub chunked: bool,
    pub speed: u64,
    pub disconnect_at: Option<u64>,
    pub stall_ms: u64,
}

#[derive(Debug)]
pub enum Body {
    Disk { path: PathBuf },
    Memory { data: std::rc::Rc<Vec<u8>> },
}

#[derive(Debug)]
pub enum Plan {
    Simple(SimplePlan),
    File(Box<FilePlan>),
}

impl Plan {
    pub fn status(&self) -> u16 {
        match self {
            Plan::Simple(p) => p.status,
            Plan::File(p) => p.status,
        }
    }
}

pub fn inject_plan(kv: &[(String, String)], ordinal: u32) -> Option<SimplePlan> {
    let status = qget(kv, "status")?;
    if !fail_gate(kv).contains(ordinal) {
        return None;
    }
    let code = status.parse::<u16>().unwrap_or(500);
    let mut headers = vec![("Content-Length", "0".to_string())];
    if let Some(ra) = qget(kv, "retry_after") {
        headers.push(("Retry-After", ra.to_string()));
    }
    Some(SimplePlan {
        status: code,
        reason: "Injected",
        headers,
    })
}

pub fn redirect_plan(target: &str, kv: &[(String, String)]) -> Option<SimplePlan> {
    let n = qget(kv, "redirect").and_then(|s| s.parse::<u32>().ok())?;
    if n == 0 {
        return None;
    }
    let next = target.replace(&format!("redirect={n}"), &format!("redirect={}", n - 1));
    Some(SimplePlan {
        status: 302,
        reason: "Found",
        headers: vec![("Location", next), ("Content-Length", "0".to_string())],
    })
}

fn etag_of(kv: &[(String, String)], file_name: &str, total: u64) -> Option<String> {
    match qget(kv, "etag") {
        Some(e) => Some(e.to_string()),
        None => Some(format!(
            "\"{}-{total}\"",
            file_name.replace(['/', '?', '&', '='], "_")
        )),
    }
    .filter(|_| qget(kv, "noheaders").is_none())
}

fn common_headers(
    kv: &[(String, String)],
    file_name: &str,
    total: u64,
    ignore_range: bool,
) -> Vec<(&'static str, String)> {
    let mut common: Vec<(&'static str, String)> = Vec::new();
    if let Some(e) = etag_of(kv, file_name, total) {
        common.push(("ETag", e));
    }
    if qget(kv, "noheaders").is_none() {
        common.push(("Last-Modified", "Mon, 09 Feb 2026 08:00:00 GMT".to_string()));
    }
    if let Some(cd) = qget(kv, "cd") {
        common.push(("Content-Disposition", format!("attachment; filename={cd}")));
    }
    if !ignore_range {
        common.push(("Accept-Ranges", "bytes".to_string()));
    }
    if file_name.ends_with(".html") {
        common.push(("Content-Type", "text/html".to_string()));
    }
    common
}

fn not_found() -> Plan {
    Plan::Simple(SimplePlan {
        status: 404,
        reason: "Not Found",
        headers: vec![("Content-Length", "0".to_string())],
    })
}

fn range_not_satisfiable() -> Plan {
    Plan::Simple(SimplePlan {
        status: 416,
        reason: "Range Not Satisfiable",
        headers: vec![("Content-Length", "0".to_string())],
    })
}

pub fn plan_response(
    kv: &[(String, String)],
    base: &Path,
    file_name: &str,
    raw_target: &str,
    range_header: Option<&str>,
    ordinal: u32,
) -> Plan {
    if let Some(p) = inject_plan(kv, ordinal) {
        return Plan::Simple(p);
    }
    if let Some(p) = redirect_plan(raw_target, kv) {
        return Plan::Simple(p);
    }
    if file_name.starts_with("ghost-404") {
        return not_found();
    }
    let Ok(file) = std::fs::File::open(base) else {
        return not_found();
    };
    let Ok(meta) = file.metadata() else {
        return not_found();
    };
    if !meta.is_file() {
        return not_found();
    }
    plan_file(
        kv,
        file_name,
        range_header,
        ordinal,
        meta.len(),
        base.to_owned(),
        file_mode(kv, file_name, base),
    )
}

pub struct FileMode {
    pub no_length: bool,
    pub ignore_range: bool,
}

fn marker_present(disk_path: &Path) -> bool {
    let mut m = disk_path.as_os_str().to_os_string();
    m.push(".norange");
    std::fs::metadata(Path::new(&m)).is_ok()
}

fn file_mode(kv: &[(String, String)], file_name: &str, disk_path: &Path) -> FileMode {
    FileMode {
        no_length: file_name.starts_with("streamy") || file_name.starts_with("chunked"),
        ignore_range: qget(kv, "norange").is_some()
            || file_name.starts_with("norange")
            || marker_present(disk_path),
    }
}

#[allow(clippy::too_many_lines)]
fn plan_file(
    kv: &[(String, String)],
    file_name: &str,
    range_header: Option<&str>,
    ordinal: u32,
    disk_len: u64,
    disk_path: PathBuf,
    mode: FileMode,
) -> Plan {
    let swap_n = qget(kv, "swapsize").and_then(|s| s.parse::<u64>().ok());
    let body = match swap_n {
        Some(n) => match std::fs::read(&disk_path) {
            Ok(mut d) => {
                d.resize(n as usize, 0xAB);
                Body::Memory {
                    data: std::rc::Rc::new(d),
                }
            }
            Err(_) => return not_found(),
        },
        None => Body::Disk { path: disk_path },
    };
    let total = swap_n.unwrap_or(disk_len);

    let mut common = common_headers(kv, file_name, total, mode.ignore_range);
    let range = range_header
        .and_then(parse_range)
        .filter(|_| !mode.ignore_range)
        .filter(|_| !mode.no_length);

    let (status, reason, headers, start, length, chunked) = match range {
        Some((start, end)) if start < total => {
            let end = end.min(total - 1);
            let slice_len = end
                .checked_sub(start)
                .expect("反向 Range（end<start）：沿用既有切片语义")
                + 1;
            common.push(("Content-Range", format!("bytes {start}-{end}/{total}")));
            let mut hs = common;
            hs.push(("Content-Length", slice_len.to_string()));
            (206, "Partial Content", hs, start, slice_len, false)
        }
        Some(_) => return range_not_satisfiable(),
        None => {
            let mut hs = common;
            if mode.no_length {
                hs.push(("Transfer-Encoding", "chunked".to_string()));
                (200, "OK", hs, 0, total, true)
            } else {
                hs.push(("Content-Length", total.to_string()));
                (200, "OK", hs, 0, total, false)
            }
        }
    };

    let speed = if slow_gate(kv).contains(ordinal) {
        qget(kv, "speed")
            .and_then(|s| s.parse::<u64>().ok())
            .unwrap_or(0)
    } else {
        qget(kv, "speed2")
            .and_then(|s| s.parse::<u64>().ok())
            .unwrap_or(0)
    };
    let disconnect_at = qget(kv, "disconnect")
        .and_then(|s| s.parse::<u64>().ok())
        .filter(|_| fail_gate(kv).contains(ordinal))
        .map(|n| n.min(length));
    let stall_ms = qget(kv, "stall_ms")
        .and_then(|s| s.parse::<u64>().ok())
        .filter(|_| stall_gate(kv).contains(ordinal))
        .unwrap_or(0);

    Plan::File(Box::new(FilePlan {
        status,
        reason,
        headers,
        body,
        start,
        length,
        chunked,
        speed,
        disconnect_at,
        stall_ms,
    }))
}

fn body_reader(plan: &FilePlan) -> Box<dyn Read + '_> {
    match &plan.body {
        Body::Memory { data } => {
            let s = (plan.start as usize).min(data.len());
            Box::new(&data[s..])
        }
        Body::Disk { path } => {
            let mut f = std::fs::File::open(path).expect("文件已确认存在");
            if plan.start > 0 {
                use std::io::Seek;
                f.seek(std::io::SeekFrom::Start(plan.start))
                    .expect("seek 失败");
            }
            Box::new(f)
        }
    }
}

pub enum EmitEnd {
    Completed,
    PeerClosed,
}

fn emit_simple(w: &mut TcpStream, plan: &SimplePlan) -> EmitEnd {
    let refs: Vec<(&str, String)> = plan.headers.iter().map(|(k, v)| (*k, v.clone())).collect();
    match write_head(w, plan.status, plan.reason, &refs) {
        Ok(()) => EmitEnd::Completed,
        Err(_) => EmitEnd::PeerClosed,
    }
}

fn emit_file(w: &mut TcpStream, plan: &FilePlan) -> EmitEnd {
    let refs: Vec<(&str, String)> = plan.headers.iter().map(|(k, v)| (*k, v.clone())).collect();
    if write_head(w, plan.status, plan.reason, &refs).is_err() {
        return EmitEnd::PeerClosed;
    }
    if plan.stall_ms > 0 {
        std::thread::sleep(std::time::Duration::from_millis(plan.stall_ms));
    }
    let mut src = body_reader(plan);
    if plan.chunked {
        emit_chunked(w, &mut src, plan.speed)
    } else {
        emit_stream(w, &mut src, plan.length, plan.speed, plan.disconnect_at)
    }
}

pub fn emit(w: &mut TcpStream, plan: Plan) -> EmitEnd {
    match plan {
        Plan::Simple(p) => emit_simple(w, &p),
        Plan::File(p) => emit_file(w, &p),
    }
}

pub fn emit_stream(
    w: &mut TcpStream,
    src: &mut impl Read,
    remaining: u64,
    speed: u64,
    disconnect_at: Option<u64>,
) -> EmitEnd {
    let limit = disconnect_at.map_or(remaining, |n| n.min(remaining));
    let sent_all = if speed == 0 {
        copy_n_quiet(w, src, limit)
    } else {
        emit_throttled(w, src, limit, speed)
    };
    if disconnect_at.is_some() {
        let _ = w.shutdown(std::net::Shutdown::Both);
    }
    if sent_all {
        EmitEnd::Completed
    } else {
        EmitEnd::PeerClosed
    }
}

fn copy_n_quiet(w: &mut TcpStream, src: &mut impl Read, mut remaining: u64) -> bool {
    let mut buf = vec![0u8; 64 * 1024];
    while remaining > 0 {
        let want = buf.len().min(remaining as usize);
        match src.read(&mut buf[..want]) {
            Ok(0) | Err(_) => break,
            Ok(n) => {
                if w.write_all(&buf[..n]).is_err() {
                    return false;
                }
                remaining -= n as u64;
            }
        }
    }
    let _ = w.flush();
    true
}

fn emit_throttled(w: &mut TcpStream, src: &mut impl Read, limit: u64, speed: u64) -> bool {
    let chunk_ms = 100u64;
    let per_tick = ((speed as u128 * chunk_ms as u128) / 1000).max(1) as usize;
    let mut buf = vec![0u8; per_tick.max(1)];
    let mut sent: u64 = 0;
    while sent < limit {
        let want = buf.len().min((limit - sent) as usize);
        match src.read(&mut buf[..want]) {
            Ok(0) | Err(_) => break,
            Ok(n) => {
                if w.write_all(&buf[..n]).is_err() || w.flush().is_err() {
                    return false;
                }
                sent += n as u64;
                if sent >= limit {
                    break;
                }
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(chunk_ms));
    }
    true
}

fn write_chunk(w: &mut TcpStream, chunk: &[u8]) -> std::io::Result<()> {
    writeln!(w, "{:x}\r", chunk.len())?;
    w.write_all(chunk)?;
    w.write_all(b"\r\n")?;
    Ok(())
}

pub fn emit_chunked(w: &mut TcpStream, src: &mut impl Read, speed: u64) -> EmitEnd {
    let per = if speed == 0 {
        64 * 1024
    } else {
        ((speed as usize * 100) / 1000).max(1)
    };
    let mut buf = vec![0u8; per.max(1)];
    loop {
        match src.read(&mut buf) {
            Ok(0) | Err(_) => break,
            Ok(n) => {
                if write_chunk(w, &buf[..n]).is_err() {
                    return EmitEnd::PeerClosed;
                }
                let _ = w.flush();
                if speed > 0 {
                    std::thread::sleep(std::time::Duration::from_millis(100));
                }
            }
        }
    }
    let _ = w.write_all(b"0\r\n\r\n");
    let _ = w.flush();
    EmitEnd::Completed
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::query::kv_pairs as kv;

    #[test]
    fn etag_override_and_noheaders() {
        let none = kv(&[]);
        assert_eq!(etag_of(&none, "f.bin", 100), Some("\"f.bin-100\"".into()));
        let over = kv(&[("etag", "X1")]);
        assert_eq!(etag_of(&over, "f.bin", 100), Some("X1".into()));
        let nh = kv(&[("noheaders", "1")]);
        assert_eq!(etag_of(&nh, "f.bin", 100), None);
        let none = kv(&[("a", "b"), ("c", "d")]);
        assert_eq!(
            etag_of(&none, "a/b?c&d=e", 7),
            Some("\"a_b_c_d_e-7\"".into())
        );
    }

    #[test]
    fn common_headers_respects_cd_and_norange() {
        let none = kv(&[]);
        let h = common_headers(&none, "f.bin", 10, false);
        assert!(h.contains(&("ETag", "\"f.bin-10\"".to_string())));
        assert!(h.contains(&("Last-Modified", "Mon, 09 Feb 2026 08:00:00 GMT".to_string())));
        assert!(h.contains(&("Accept-Ranges", "bytes".to_string())));
        assert!(!h.iter().any(|(k, _)| *k == "Content-Disposition"));
        assert!(!h.iter().any(|(k, _)| *k == "Content-Type"));

        let with = kv(&[("cd", "name.bin"), ("norange", "1"), ("noheaders", "1")]);
        let h = common_headers(&with, "f.bin", 10, true);
        assert!(!h.iter().any(|(k, _)| *k == "ETag"));
        assert!(!h.iter().any(|(k, _)| *k == "Last-Modified"));
        assert!(!h.iter().any(|(k, _)| *k == "Accept-Ranges"));
        assert!(h.contains(&(
            "Content-Disposition",
            "attachment; filename=name.bin".to_string()
        )));
    }

    #[test]
    fn html_files_get_text_html_content_type() {
        let h = common_headers(&kv(&[]), "page/app.html", 10, false);
        assert!(h.contains(&("Content-Type", "text/html".to_string())));
        let h = common_headers(&kv(&[]), "f.bin", 10, false);
        assert!(!h.iter().any(|(k, _)| *k == "Content-Type"));
    }

    #[test]
    fn inject_plan_gated_by_fail_window() {
        assert!(inject_plan(&kv(&[]), 1).is_none(), "无 status 不注入");
        let all = kv(&[("status", "503")]);
        let p = inject_plan(&all, 7).expect("缺省窗口 = 全量（旧行为兼容）");
        assert_eq!(p.status, 503);
        assert!(p.headers.contains(&("Content-Length", "0".to_string())));
        let windowed = kv(&[("status", "403"), ("fail_from", "3"), ("fail_until", "4")]);
        assert!(inject_plan(&windowed, 1).is_none(), "窗口外不注入");
        assert!(inject_plan(&windowed, 2).is_none());
        let p = inject_plan(&windowed, 3).expect("窗口内注入");
        assert_eq!(p.status, 403);
        assert!(inject_plan(&windowed, 4).is_some());
        assert!(inject_plan(&windowed, 5).is_none());
        let ra = kv(&[("status", "429"), ("retry_after", "1")]);
        let p = inject_plan(&ra, 1).expect("retry_after 头随注入");
        assert!(p.headers.contains(&("Retry-After", "1".to_string())));
        let bad = kv(&[("status", "zzz")]);
        assert_eq!(inject_plan(&bad, 1).map(|p| p.status), Some(500));
    }

    #[test]
    fn redirect_plan_decrements_and_zero_falls_through() {
        let p = redirect_plan(
            "/f.bin?redirect=3&x=1",
            &kv(&[("redirect", "3"), ("x", "1")]),
        )
        .expect("redirect>0 计划 302");
        assert_eq!(p.status, 302);
        assert!(p
            .headers
            .contains(&("Location", "/f.bin?redirect=2&x=1".to_string())));
        let p = redirect_plan(
            "/f.bin?speed=1000&redirect=1",
            &kv(&[("speed", "1000"), ("redirect", "1")]),
        )
        .expect("重定向保留其余 query 参数");
        assert!(p
            .headers
            .contains(&("Location", "/f.bin?speed=1000&redirect=0".to_string())));
        assert!(redirect_plan("/f.bin?redirect=0", &kv(&[("redirect", "0")])).is_none());
        assert!(redirect_plan("/f.bin", &kv(&[("redirect", "zz")])).is_none());
    }

    #[test]
    fn plan_file_gates_speed_disconnect_stall() {
        let dir = crate::testenv::uniq_tmp_dir("ezr-fx-plan");
        std::fs::write(dir.join("f.bin"), vec![0u8; 3000]).unwrap();
        let path = dir.join("f.bin");

        let p = plan_file(
            &kv(&[]),
            "f.bin",
            Some("bytes=100-199"),
            1,
            3000,
            path.clone(),
            file_mode(&kv(&[]), "f.bin", &path),
        );
        let Plan::File(ref f) = p else {
            panic!("应为文件计划")
        };
        assert_eq!(f.status, 206);
        assert_eq!(f.start, 100);
        assert_eq!(f.length, 100);
        assert_eq!(f.speed, 0);
        assert_eq!(f.disconnect_at, None);
        assert_eq!(f.stall_ms, 0);

        let gated = kv(&[
            ("speed", "1024"),
            ("slow_until", "2"),
            ("disconnect", "10"),
            ("fail_from", "3"),
            ("fail_until", "3"),
            ("stall_ms", "500"),
            ("stall_until", "1"),
        ]);
        let p = plan_file(
            &gated,
            "f.bin",
            Some("bytes=0-"),
            1,
            3000,
            path.clone(),
            file_mode(&gated, "f.bin", &path),
        );
        let Plan::File(ref f) = p else {
            panic!("应为文件计划")
        };
        assert_eq!(f.status, 206);
        assert_eq!(f.speed, 1024, "序号 1 ∈ slow 窗口");
        assert_eq!(f.disconnect_at, None, "序号 1 ∉ fail 窗口");
        assert_eq!(f.stall_ms, 500, "序号 1 ∈ stall 窗口");

        let p = plan_file(
            &gated,
            "f.bin",
            Some("bytes=0-"),
            3,
            3000,
            path.clone(),
            file_mode(&gated, "f.bin", &path),
        );
        let Plan::File(ref f) = p else {
            panic!("应为文件计划")
        };
        assert_eq!(f.speed, 0, "序号 3 ∉ slow 窗口（slow_until=2）");
        assert_eq!(f.disconnect_at, Some(10), "序号 3 ∈ fail 窗口");
        assert_eq!(f.stall_ms, 0, "序号 3 ∉ stall 窗口");

        let p = plan_file(
            &gated,
            "f.bin",
            Some("bytes=0-"),
            5,
            3000,
            path.clone(),
            file_mode(&gated, "f.bin", &path),
        );
        let Plan::File(ref f) = p else {
            panic!("应为文件计划")
        };
        assert_eq!(f.speed, 0, "序号 5 ∉ slow 窗口");
        assert_eq!(f.disconnect_at, None, "序号 5 ∉ fail 窗口");
        assert_eq!(f.stall_ms, 0);

        let p = plan_file(
            &kv(&[("disconnect", "10")]),
            "f.bin",
            Some("bytes=0-"),
            9,
            3000,
            path.clone(),
            file_mode(&kv(&[]), "f.bin", &path),
        );
        let Plan::File(ref f) = p else {
            panic!("应为文件计划")
        };
        assert_eq!(
            f.disconnect_at,
            Some(10),
            "disconnect 缺省窗口 = 全量（旧行为兼容）"
        );

        let p = plan_file(
            &kv(&[("swapsize", "3010")]),
            "f.bin",
            None,
            1,
            3000,
            path.clone(),
            file_mode(&kv(&[]), "f.bin", &path),
        );
        let Plan::File(ref f) = p else {
            panic!("应为文件计划")
        };
        assert_eq!(f.status, 200);
        assert_eq!(f.length, 3010);
        assert!(matches!(f.body, Body::Memory { .. }));

        let p = plan_file(
            &kv(&[]),
            "f.bin",
            Some("bytes=3000-"),
            1,
            3000,
            path.clone(),
            file_mode(&kv(&[]), "f.bin", &path),
        );
        assert_eq!(p.status(), 416);

        let p = plan_file(
            &kv(&[]),
            "streamy.bin",
            Some("bytes=0-9"),
            1,
            3000,
            path.clone(),
            file_mode(&kv(&[]), "streamy.bin", &path),
        );
        let Plan::File(ref f) = p else {
            panic!("应为文件计划")
        };
        assert_eq!(f.status, 200);
        assert!(f.chunked);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn plan_file_speed2_applies_outside_slow_window() {
        let dir = crate::testenv::uniq_tmp_dir("ezr-fx-plan2");
        std::fs::write(dir.join("f.bin"), vec![0u8; 3000]).unwrap();
        let kv = kv(&[("speed", "1024"), ("slow_until", "1"), ("speed2", "65536")]);
        let p = plan_file(
            &kv,
            "f.bin",
            None,
            1,
            3000,
            dir.join("f.bin"),
            file_mode(&kv, "f.bin", &dir.join("f.bin")),
        );
        let Plan::File(ref f) = p else {
            panic!("应为文件计划")
        };
        assert_eq!(f.speed, 1024, "慢窗内用 speed");
        let p = plan_file(
            &kv,
            "f.bin",
            None,
            2,
            3000,
            dir.join("f.bin"),
            file_mode(&kv, "f.bin", &dir.join("f.bin")),
        );
        let Plan::File(ref f) = p else {
            panic!("应为文件计划")
        };
        assert_eq!(f.speed, 65536, "窗外用 speed2");
        let p = plan_file(
            &kv,
            "f.bin",
            None,
            9,
            3000,
            dir.join("f.bin"),
            file_mode(&kv, "f.bin", &dir.join("f.bin")),
        );
        let Plan::File(ref f) = p else {
            panic!("应为文件计划")
        };
        assert_eq!(f.speed, 65536);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn plan_response_404_and_ghost() {
        let dir = crate::testenv::uniq_tmp_dir("ezr-fx-plan404");
        let p = plan_response(
            &kv(&[]),
            &dir.join("no-such.bin"),
            "no-such.bin",
            "/no-such.bin",
            None,
            1,
        );
        assert_eq!(p.status(), 404);
        let p = plan_response(
            &kv(&[]),
            &dir.join("ghost-404.bin"),
            "ghost-404.bin",
            "/ghost-404.bin",
            None,
            1,
        );
        assert_eq!(p.status(), 404);
        std::fs::write(dir.join("app.html"), b"<html></html>").unwrap();
        let p = plan_response(
            &kv(&[]),
            &dir.join("app.html"),
            "app.html",
            "/app.html",
            None,
            1,
        );
        let Plan::File(ref f) = p else {
            panic!("应为文件计划")
        };
        assert_eq!(f.status, 200);
        assert!(f
            .headers
            .contains(&("Content-Type", "text/html".to_string())));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn plan_response_inject_takes_priority_over_file() {
        let dir = crate::testenv::uniq_tmp_dir("ezr-fx-planinj");
        std::fs::write(dir.join("f.bin"), vec![0u8; 3000]).unwrap();
        let p = plan_response(
            &kv(&[("status", "503")]),
            &dir.join("f.bin"),
            "f.bin",
            "/f.bin?status=503",
            None,
            1,
        );
        assert_eq!(p.status(), 503, "status 注入优先于文件响应（旧行为）");
        let p = plan_response(
            &kv(&[]),
            &dir.join("f.bin"),
            "f.bin",
            "/f.bin",
            Some("bytes=100-199"),
            1,
        );
        let Plan::File(ref f) = p else {
            panic!("应为文件计划")
        };
        assert_eq!(f.status, 206);
        assert!(f
            .headers
            .contains(&("Content-Range", "bytes 100-199/3000".to_string())));
        std::fs::remove_dir_all(&dir).ok();
    }
}
