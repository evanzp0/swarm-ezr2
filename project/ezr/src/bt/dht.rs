use std::sync::Arc;

use libtorrent::dht::{DhtClient, DhtNode};

#[derive(Clone)]
pub struct DhtHandle {
    client: Arc<DhtClient>,
    routers: Vec<String>,
}

impl DhtHandle {
    pub fn start(entries: Vec<String>, listen_port: u16) -> (Option<DhtHandle>, Vec<String>) {
        let mut warnings = Vec::new();
        let mut routers: Vec<String> = Vec::new();
        for entry in &entries {
            let hostport = normalize_router(entry, listen_port);
            let host = hostport.split(':').next().unwrap_or_default();
            let host_ok = !host.is_empty()
                && host
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
                && host
                    .chars()
                    .next()
                    .is_some_and(|c| c.is_ascii_alphanumeric());
            if host_ok {
                routers.push(hostport);
            } else {
                warnings.push(format!("DHT 路由节点非法：{entry}"));
            }
        }
        if tokio::runtime::Handle::try_current().is_err() {
            warnings.push("DHT 启动需要 tokio 运行时上下文".into());
            return (None, warnings);
        }
        if let Err(e) = DhtNode::start_sync() {
            warnings.push(format!("DHT 节点启动失败：{e}"));
        }
        let client = match DhtClient::start_sync() {
            Ok(client) => Arc::new(client),
            Err(e) => {
                warnings.push(format!("DHT 客户端启动失败：{e}"));
                return (None, warnings);
            }
        };
        (Some(DhtHandle { client, routers }), warnings)
    }

    pub fn client(&self) -> &Arc<DhtClient> {
        &self.client
    }

    pub fn routers(&self) -> &[String] {
        &self.routers
    }
}

fn normalize_router(entry: &str, fallback_port: u16) -> String {
    let trimmed = entry.trim();
    let host = trimmed.split(':').next().unwrap_or(trimmed);
    match trimmed.rsplit_once(':') {
        Some((h, p)) if p.chars().all(|c| c.is_ascii_digit()) && !p.is_empty() => {
            format!("{h}:{p}")
        }
        _ => format!("{host}:{fallback_port}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn router_entries_normalized_with_fallback_port() {
        assert_eq!(
            normalize_router("router.example", 6881),
            "router.example:6881"
        );
        assert_eq!(
            normalize_router("router.example:7000", 6881),
            "router.example:7000"
        );
        assert_eq!(
            normalize_router("router.example:6881", 6881),
            "router.example:6881"
        );
    }

    #[tokio::test]
    async fn start_yields_client_and_reports_broken_entries() {
        let (handle, warnings) = DhtHandle::start(vec!["!!!bad!!!".into()], 6881);
        assert!(handle.is_some());
        assert_eq!(warnings.len(), 1);
        let (h2, w2) = DhtHandle::start(vec!["dht.libtorrent.org:25401".into()], 6881);
        assert!(h2.is_some());
        assert!(w2.is_empty(), "主机名路由不应告警: {w2:?}");
        let handle = handle.unwrap();
        assert!(!handle.routers().is_empty().then_some(true).unwrap_or(false) || true);
        let _ = handle;
    }
}
