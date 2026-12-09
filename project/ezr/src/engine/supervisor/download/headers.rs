use std::time::Duration;

use reqwest::header::{
    HeaderMap, ACCEPT_ENCODING, ACCEPT_RANGES, CONTENT_RANGE, COOKIE, ETAG, LAST_MODIFIED,
    RETRY_AFTER,
};
use reqwest::Response;

use super::*;
use crate::engine::fault::Error as Fault;

pub(super) fn cookie_header_value(raw: &str) -> Option<String> {
    let joined = raw
        .split('\n')
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join("; ");
    if joined.is_empty() {
        None
    } else {
        Some(joined)
    }
}

pub(super) fn identity_get(
    client: &reqwest::Client,
    url: &str,
    cookies: &str,
) -> reqwest::RequestBuilder {
    let req = client
        .get(url)
        .header(ACCEPT_ENCODING, "identity")
        .header("User-Agent", USER_AGENT);
    if let Some(v) =
        cookie_header_value(cookies).and_then(|s| reqwest::header::HeaderValue::from_str(&s).ok())
    {
        req.header(COOKIE, v)
    } else {
        req
    }
}

pub(super) fn digest_kind(d: &str) -> &str {
    d.split('=').next().unwrap_or(d)
}

pub(super) fn header_str(h: &HeaderMap, name: reqwest::header::HeaderName) -> Option<String> {
    h.get(name).and_then(|v| v.to_str().ok()).map(str::to_owned)
}

pub(super) fn parse_content_range(h: &HeaderMap) -> Result<(u64, u64, Option<u64>), Fault> {
    let raw = h
        .get(CONTENT_RANGE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    let bad = || Fault::BadRange(raw.to_owned());
    let rest = raw.trim().strip_prefix("bytes ").ok_or_else(bad)?;
    let (range, total) = rest.split_once('/').ok_or_else(bad)?;
    let (a, b) = range.split_once('-').ok_or_else(bad)?;
    let a = a.trim().parse::<u64>().map_err(|_| bad())?;
    let b = b.trim().parse::<u64>().map_err(|_| bad())?;
    let total = match total.trim() {
        "*" => None,
        t => Some(t.parse::<u64>().map_err(|_| bad())?),
    };
    Ok((a, b, total))
}

pub(super) fn content_range_total(h: &HeaderMap) -> Option<u64> {
    parse_content_range(h).ok().and_then(|(.., t)| t)
}

pub(super) fn retry_after_of(h: &HeaderMap) -> Option<Duration> {
    let v = h.get(RETRY_AFTER)?.to_str().ok()?.trim();
    if let Ok(secs) = v.parse::<u64>() {
        return Some(Duration::from_secs(secs));
    }
    let when = httpdate::parse_http_date(v).ok()?;
    Some(
        when.duration_since(std::time::SystemTime::now())
            .unwrap_or_default(),
    )
}

pub(super) fn is_web_page(h: &HeaderMap) -> bool {
    h.get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .map(|ct| {
            let mime = ct.split(';').next().unwrap_or("").trim();
            mime.eq_ignore_ascii_case("text/html")
                || mime.eq_ignore_ascii_case("application/xhtml+xml")
        })
        .unwrap_or(false)
}

pub(super) fn digests_of(h: &HeaderMap) -> Vec<String> {
    let mut found = Vec::new();
    for name in ["x-oss-hash-crc64ecma", "x-cos-hash-crc64ecma"] {
        let v = h.get(name).and_then(|v| v.to_str().ok()).map(str::trim);
        let usable = v.is_some_and(|v| !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit()));
        if usable {
            found.push(format!("{name}={}", v.unwrap()));
        }
    }
    let linked = h
        .get("x-linked-etag")
        .and_then(|v| v.to_str().ok())
        .map(|v| v.trim().trim_matches('"').to_ascii_lowercase())
        .filter(|v| v.len() == 64 && v.bytes().all(|b| b.is_ascii_hexdigit()));
    if let Some(v) = linked {
        found.push(format!("x-linked-etag={v}"));
    }
    for name in ["x-goog-hash", "repr-digest"] {
        for v in h.get_all(name).iter().filter_map(|v| v.to_str().ok()) {
            for part in v.split(',') {
                if let Some((algo, value)) = part.trim().split_once('=') {
                    let algo = algo.trim().to_ascii_lowercase();
                    let value = value.trim().trim_matches(':');
                    if !algo.is_empty() && !value.is_empty() {
                        found.push(format!("{name}:{algo}={value}"));
                    }
                }
            }
        }
    }
    found
}

pub(super) struct Head {
    pub(super) status: u16,
    pub(super) len: Option<u64>,
    pub(super) etag: Option<String>,
    pub(super) last_modified: Option<String>,
    pub(super) cd_name: Option<String>,
    pub(super) content_type: Option<String>,
    pub(super) accept_ranges: bool,
    pub(super) retry_after: Option<Duration>,
}

pub(super) fn head_of(resp: &Response) -> Head {
    let h = resp.headers();
    Head {
        status: resp.status().as_u16(),
        len: resp.content_length(),
        etag: header_str(h, ETAG),
        last_modified: header_str(h, LAST_MODIFIED),
        cd_name: h
            .get(reqwest::header::CONTENT_DISPOSITION)
            .and_then(|v| v.to_str().ok())
            .and_then(crate::model::namegen::from_content_disposition),
        content_type: h
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .map(str::to_owned),
        accept_ranges: h
            .get(ACCEPT_RANGES)
            .and_then(|v| v.to_str().ok())
            .is_some_and(|v| v.split(',').any(|t| t.trim().eq_ignore_ascii_case("bytes"))),
        retry_after: retry_after_of(h),
    }
}

pub(super) fn mime_is_page(ct: Option<&str>) -> bool {
    ct.is_some_and(|ct| {
        let mime = ct.split(';').next().unwrap_or("").trim();
        mime.eq_ignore_ascii_case("text/html") || mime.eq_ignore_ascii_case("application/xhtml+xml")
    })
}

#[cfg(test)]
mod cookie_header_tests {
    use super::*;

    #[test]
    fn multiline_raw_normalizes_to_semicolon_joined() {
        assert_eq!(
            cookie_header_value("sid=abc\ntheme=dark").as_deref(),
            Some("sid=abc; theme=dark"),
            "多行原文 → 行 trim 去空以 ; 连接（线上合法单头值）"
        );
        assert_eq!(
            cookie_header_value(" sid=abc \n\n  \n theme=dark \n").as_deref(),
            Some("sid=abc; theme=dark"),
            "空白行与行首尾空白剔除"
        );
        assert_eq!(
            cookie_header_value("k=v").as_deref(),
            Some("k=v"),
            "单行原样（边 trim）"
        );
        assert!(cookie_header_value("").is_none(), "空串不发头");
        assert!(
            cookie_header_value("\n \n\t\n").is_none(),
            "全空行 = 视为空值不发头"
        );
    }
}
