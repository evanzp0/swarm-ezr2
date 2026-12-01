use crate::model::FailKind;

#[derive(Debug, Clone)]
pub struct EngineFailure {
    pub kind: FailKind,
    pub reason: String,
    pub retry_after: Option<f64>,
}

impl EngineFailure {
    #[must_use]
    pub fn network(reason: impl Into<String>) -> EngineFailure {
        EngineFailure {
            kind: FailKind::Transient,
            reason: reason.into(),
            retry_after: None,
        }
    }

    #[must_use]
    pub fn http(status: u16, retry_after: Option<f64>) -> EngineFailure {
        EngineFailure {
            kind: crate::model::retry::classify_http_status(status),
            reason: format!("HTTP {status} {}", status_text(status)),
            retry_after,
        }
    }

    #[must_use]
    pub fn fatal(reason: impl Into<String>) -> EngineFailure {
        EngineFailure {
            kind: FailKind::Fatal,
            reason: reason.into(),
            retry_after: None,
        }
    }
}

const STATUS_TEXTS: [(u16, &str); 12] = [
    (400, "Bad Request（请求非法）"),
    (401, "Unauthorized（需要认证）"),
    (403, "Forbidden（拒绝访问）"),
    (404, "Not Found（资源不存在）"),
    (408, "Request Timeout（请求超时）"),
    (410, "Gone（资源已移除）"),
    (416, "Range Not Satisfiable（区间不可满足）"),
    (429, "Too Many Requests（请求过多）"),
    (500, "Internal Server Error（服务器内部错误）"),
    (502, "Bad Gateway（网关错误）"),
    (503, "Service Unavailable（服务不可用）"),
    (504, "Gateway Timeout（网关超时）"),
];

#[must_use]
pub fn status_text(status: u16) -> &'static str {
    STATUS_TEXTS
        .iter()
        .find(|(code, _)| *code == status)
        .map_or("（服务器错误响应）", |(_, text)| text)
}

/// Retry-After 头秒值解析（property_tests 契约面保留；引擎运行时解析在
/// supervisor/download.rs 的 retry_after_of——HTTP 日期形态支持）。
#[cfg(test)]
#[must_use]
pub fn parse_retry_after_header(value: Option<&str>) -> Option<f64> {
    value
        .and_then(|v| v.trim().parse::<f64>().ok())
        .filter(|s| *s >= 0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn http_failure_classification_by_status() {
        let f = EngineFailure::http(404, None);
        assert_eq!(f.kind, FailKind::Fatal);
        assert!(f.reason.contains("404"));
        let f = EngineFailure::http(503, Some(10.0));
        assert_eq!(f.kind, FailKind::Transient);
        assert_eq!(f.retry_after, Some(10.0));
        let f = EngineFailure::http(408, None);
        assert_eq!(f.kind, FailKind::Transient);
    }

    #[test]
    fn retry_after_parsing() {
        assert_eq!(parse_retry_after_header(Some("10")), Some(10.0));
        assert_eq!(parse_retry_after_header(Some(" 90 ")), Some(90.0));
        assert_eq!(parse_retry_after_header(Some("abc")), None);
        assert_eq!(parse_retry_after_header(Some("-1")), None);
        assert_eq!(parse_retry_after_header(Some("NaN")), None, "NaN 拒绝");
        assert_eq!(parse_retry_after_header(None), None);
    }

    #[test]
    fn status_text_common_codes() {
        assert!(status_text(404).contains("不存在"));
        assert!(status_text(503).contains("不可用"));
    }

    #[test]
    fn status_text_all_known_codes_and_fallback() {
        for (code, text) in STATUS_TEXTS {
            assert_eq!(status_text(code), text, "code {code}");
        }
        assert_eq!(status_text(599), "（服务器错误响应）");
        assert_eq!(status_text(200), "（服务器错误响应）");
    }

    #[test]
    fn network_and_fatal_constructors() {
        let f = EngineFailure::network("连接被拒绝");
        assert_eq!(f.kind, FailKind::Transient);
        assert_eq!(f.reason, "连接被拒绝");
        assert_eq!(f.retry_after, None);
        let f = EngineFailure::fatal("证书校验失败");
        assert_eq!(f.kind, FailKind::Fatal);
        assert_eq!(f.reason, "证书校验失败");
        assert_eq!(f.retry_after, None);
    }
}
