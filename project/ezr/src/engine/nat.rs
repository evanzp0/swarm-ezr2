use std::net::Ipv4Addr;
use std::time::Duration;

use crate::bt::natpmp;
use crate::model::config::Config;

pub(crate) const UPNP_DISCOVER_WINDOW_MS: u64 = 3000;
pub(crate) const SSDP_ST_ROOT: &str = "upnp:rootdevice";
pub(crate) const SSDP_ST_WANIP: &str = "urn:schemas-upnp-org:service:WANIPConnection:1";
pub(crate) const SSDP_ST_WANPPP: &str = "urn:schemas-upnp-org:service:WANPPPConnection:1";

pub(crate) fn enabled(cfg: &Config) -> bool {
    !cfg.bt_anonymous_mode && (cfg.bt_upnp || cfg.bt_natpmp)
}

pub(crate) fn spawn(
    cfg: &Config,
    listen_port: u16,
    evt_tx: tokio::sync::mpsc::Sender<crate::engine::Evt>,
) {
    if !enabled(cfg) {
        return;
    }
    let upnp = cfg.bt_upnp;
    let natpmp = cfg.bt_natpmp;
    let lease = libtorrent::tunables::DEFAULT_UPNP_LEASE_SECS;
    let lifetime = libtorrent::tunables::DEFAULT_NATPMP_LIFETIME_SECS;
    tokio::spawn(async move {
        let client = crate::engine::base_client_builder()
            .build()
            .expect("HTTP 客户端构建失败");
        let mut msgs: Vec<String> = Vec::new();
        if upnp {
            msgs.extend(upnp_map_once(&client, listen_port, lease).await);
        }
        if natpmp {
            msgs.extend(natpmp_map_loop(listen_port, lifetime).await);
        }
        for m in msgs {
            let _ = evt_tx.send(crate::engine::Evt::Toast(m)).await;
        }
    });
}

async fn upnp_map_once(client: &reqwest::Client, listen_port: u16, lease_secs: u32) -> Vec<String> {
    let sts = [SSDP_ST_ROOT, SSDP_ST_WANIP, SSDP_ST_WANPPP];
    let discovered = match libtorrent::upnp::discover_wan_services(
        client,
        &sts,
        UPNP_DISCOVER_WINDOW_MS,
    )
    .await
    {
        Ok(v) => v,
        Err(e) => {
            return vec![format!("⚠ UPnP：{e}")];
        }
    };
    if discovered.is_empty() {
        return vec!["⚠ UPnP：未发现可映射网关设备".to_string()];
    }
    let mut msgs = Vec::new();
    for (base, svc) in discovered {
        let ip = libtorrent::upnp::local_ip_for(gateway_hint(&base))
            .map(|v| v.to_string())
            .unwrap_or_else(|| "0.0.0.0".to_string());
        match libtorrent::upnp::add_port_mapping(
            client,
            &svc,
            &base,
            listen_port,
            "TCP",
            listen_port,
            &ip,
            lease_secs,
        )
        .await
        {
            Ok(()) => {
                msgs.push(format!(
                    "UPnP 映射成功：{listen_port}/TCP 经 {}",
                    svc.service_type
                ));
                return msgs;
            }
            Err(e) => msgs.push(format!("⚠ UPnP 映射失败：{e}")),
        }
    }
    msgs
}

fn gateway_hint(base: &str) -> Ipv4Addr {
    let host = base
        .strip_prefix("http://")
        .or_else(|| base.strip_prefix("https://"))
        .and_then(|rest| rest.split('/').next())
        .and_then(|hostport| hostport.split(':').next())
        .and_then(|h| h.parse::<Ipv4Addr>().ok());
    host.unwrap_or(Ipv4Addr::UNSPECIFIED)
}

async fn natpmp_map_loop(listen_port: u16, lifetime_secs: u32) -> Vec<String> {
    let Some(gateway) = natpmp::detect_gateway() else {
        return vec!["⚠ NAT-PMP：未发现默认网关".to_string()];
    };
    let mut out = Vec::new();
    let mut mapped = false;
    loop {
        match natpmp::map_port(
            gateway,
            natpmp::MapProtocol::Tcp,
            listen_port,
            0,
            lifetime_secs,
        )
        .await
        {
            Ok(r) => {
                if !mapped {
                    out.push(format!(
                        "NAT-PMP 映射成功：公网端口 {}（lifetime {}s，网关 {gateway}）",
                        r.public_port, r.lifetime_secs
                    ));
                    mapped = true;
                }
            }
            Err(e) => {
                if !mapped {
                    out.push(format!("⚠ NAT-PMP 映射失败：{e}"));
                }
                return out;
            }
        }
        let renew = Duration::from_secs(u64::from(lifetime_secs / 2).max(1));
        tokio::time::sleep(renew).await;
    }
}
