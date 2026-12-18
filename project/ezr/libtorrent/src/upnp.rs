use std::net::SocketAddr;
use std::time::Duration;

use tokio::net::UdpSocket;

use crate::BtError;

pub const SSDP_ADDR: SocketAddr = SocketAddr::new(
    std::net::IpAddr::V4(std::net::Ipv4Addr::new(239, 255, 255, 250)),
    1900,
);

pub const WAN_SERVICE_PREFIX: &str = "urn:schemas-upnp-org:service:";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UpnpService {
    pub service_type: String,
    pub control_url: String,
}

#[must_use]
pub fn msearch_packet(st: &str) -> Vec<u8> {
    format!(
        "M-SEARCH * HTTP/1.1\r\nHOST: 239.255.255.250:1900\r\nMAN: \"ssdp:discover\"\r\nMX: 2\r\nST: {st}\r\n\r\n"
    )
    .into_bytes()
}

fn header_value(raw: &str, header: &str) -> Option<String> {
    for line in raw.lines() {
        let Some(colon) = line.find(':') else {
            continue;
        };
        let (name, value) = line.split_at(colon);
        if name.trim().eq_ignore_ascii_case(header) {
            return Some(value[1..].trim().to_string());
        }
    }
    None
}

pub async fn ssdp_discover(sts: &[&str], window_ms: u64) -> Result<Vec<String>, BtError> {
    ssdp_discover_to(SSDP_ADDR, sts, window_ms).await
}

pub async fn ssdp_discover_to(
    target: SocketAddr,
    sts: &[&str],
    window_ms: u64,
) -> Result<Vec<String>, BtError> {
    let bind: SocketAddr = "0.0.0.0:0".parse().expect("通配地址");
    let sock = UdpSocket::bind(bind)
        .await
        .map_err(|e| BtError::Io(format!("SSDP socket 绑定失败：{e}")))?;
    let mut sent_any = false;
    for st in sts {
        let pkt = msearch_packet(st);
        sock.send_to(&pkt, target)
            .await
            .map_err(|e| BtError::Io(format!("SSDP M-SEARCH 发送失败：{e}")))?;
        sent_any = true;
    }
    if !sent_any {
        return Ok(Vec::new());
    }
    let deadline = tokio::time::Instant::now() + Duration::from_millis(window_ms);
    let mut found: Vec<String> = Vec::new();
    let mut buf = vec![0u8; 2048];
    loop {
        let remain = deadline.saturating_duration_since(tokio::time::Instant::now());
        if remain.is_zero() {
            break;
        }
        match tokio::time::timeout(remain, sock.recv_from(&mut buf)).await {
            Ok(Ok((n, _))) => {
                let raw = String::from_utf8_lossy(&buf[..n]);
                if raw.starts_with("HTTP/1.1 200")
                    || raw.starts_with("HTTP/1.0 200")
                    || raw.starts_with("NOTIFY * HTTP/1.1")
                {
                    if let Some(loc) = header_value(&raw, "LOCATION") {
                        if !found.contains(&loc) {
                            found.push(loc);
                        }
                    }
                }
            }
            Ok(Err(e)) => return Err(BtError::Io(format!("SSDP 响应读取失败：{e}"))),
            Err(_) => break,
        }
    }
    Ok(found)
}

fn find_tag(xml: &str, local: &str) -> Option<String> {
    let open_start = find_open_tag(xml, local)?;
    let after_open = &xml[open_start.1..];
    let close_end = find_close_tag(after_open, local)?;
    Some(after_open[..close_end.0].trim().to_string())
}

fn find_open_tag(xml: &str, local: &str) -> Option<(usize, usize)> {
    let start = find_block_start(xml, local)?;
    let gt_rel = xml[start..].find('>')?;
    Some((start + gt_rel + 1, start + gt_rel + 1))
}

fn find_close_tag(xml: &str, local: &str) -> Option<(usize, usize)> {
    let mut cursor = 0usize;
    while let Some(lt) = xml[cursor..].find("</") {
        let abs = cursor + lt;
        let gt_rel = xml[abs..].find('>')?;
        let gt = abs + gt_rel;
        let name = xml[abs + 2..gt].trim();
        if tag_local_name(name) == local {
            return Some((abs, gt + 1));
        }
        cursor = gt + 1;
    }
    None
}

fn tag_local_name(tag: &str) -> &str {
    match tag.find(':') {
        Some(p) if p + 1 < tag.len() => &tag[p + 1..],
        _ => tag,
    }
}

pub fn parse_device_services(xml: &str) -> Vec<UpnpService> {
    let mut out = Vec::new();
    let mut cursor = 0usize;
    while let Some(rel) = find_block_start(&xml[cursor..], "service") {
        let start = cursor + rel;
        let Some(end_rel) = find_block_end(&xml[start..], "service") else {
            break;
        };
        let block = &xml[start..start + end_rel];
        let st = find_tag(block, "serviceType");
        let cu = find_tag(block, "controlURL");
        if let (Some(service_type), Some(control_url)) = (st, cu) {
            if service_type.starts_with(WAN_SERVICE_PREFIX)
                && (service_type.contains("WANIPConnection")
                    || service_type.contains("WANPPPConnection"))
            {
                out.push(UpnpService {
                    service_type,
                    control_url,
                });
            }
        }
        cursor = start + end_rel;
    }
    out
}

fn find_block_start(xml: &str, local: &str) -> Option<usize> {
    let mut cursor = 0usize;
    while let Some(lt) = xml[cursor..].find('<') {
        let abs = cursor + lt;
        let gt_rel = xml[abs..].find('>')?;
        let gt = abs + gt_rel;
        let inner = &xml[abs + 1..gt];
        let name = inner.split([' ', '\t', '\r', '\n']).next().unwrap_or("");
        if tag_local_name(name) == local && !inner.ends_with('/') {
            return Some(abs);
        }
        cursor = gt + 1;
    }
    None
}

fn find_block_end(xml: &str, local: &str) -> Option<usize> {
    find_close_tag(xml, local).map(|(_, end)| end)
}

#[must_use]
pub fn resolve_control_url(base: &str, control: &str) -> Option<String> {
    if control.starts_with("http://") || control.starts_with("https://") {
        return Some(control.to_string());
    }
    let scheme_end = base.find("://")?;
    let after_scheme = &base[scheme_end + 3..];
    let path_start = after_scheme.find('/').map(|p| scheme_end + 3 + p);
    let root = match path_start {
        Some(p) => &base[..p],
        None => base,
    };
    if control.starts_with('/') {
        Some(format!("{root}{control}"))
    } else {
        let base_path = path_start.map(|p| &base[p..]).unwrap_or("/");
        let dir = base_path.rsplit_once('/').map_or(base_path, |(d, _)| d);
        Some(format!("{root}{dir}/{control}"))
    }
}

#[must_use]
pub fn soap_action(service_type: &str, action: &str) -> String {
    format!("\"{service_type}#{action}\"")
}

#[must_use]
pub fn add_port_mapping_soap(
    service_type: &str,
    external_port: u16,
    protocol: &str,
    internal_port: u16,
    internal_ip: &str,
    lease_secs: u32,
    description: &str,
) -> String {
    let body = format!(
        "<u:AddPortMapping xmlns:u=\"{service_type}\">\
<NewRemoteHost></NewRemoteHost>\
<NewExternalPort>{external_port}</NewExternalPort>\
<NewProtocol>{protocol}</NewProtocol>\
<NewInternalPort>{internal_port}</NewInternalPort>\
<NewInternalClient>{internal_ip}</NewInternalClient>\
<NewEnabled>1</NewEnabled>\
<NewPortMappingDescription>{description}</NewPortMappingDescription>\
<NewLeaseDuration>{lease_secs}</NewLeaseDuration>\
</u:AddPortMapping>"
    );
    soap_envelope(&body)
}

#[must_use]
pub fn delete_port_mapping_soap(service_type: &str, external_port: u16, protocol: &str) -> String {
    let body = format!(
        "<u:DeletePortMapping xmlns:u=\"{service_type}\">\
<NewRemoteHost></NewRemoteHost>\
<NewExternalPort>{external_port}</NewExternalPort>\
<NewProtocol>{protocol}</NewProtocol>\
</u:DeletePortMapping>"
    );
    soap_envelope(&body)
}

fn soap_envelope(body: &str) -> String {
    format!(
        "<?xml version=\"1.0\"?>\
<s:Envelope xmlns:s=\"http://schemas.xmlsoap.org/soap/envelope/\" \
s:encodingStyle=\"http://schemas.xmlsoap.org/soap/encoding/\">\
<s:Body>{body}</s:Body></s:Envelope>"
    )
}

pub fn parse_soap_fault(body: &str) -> Option<(u32, String)> {
    let code = find_tag(body, "errorCode")?;
    let desc = find_tag(body, "errorDescription").unwrap_or_default();
    Some((code.parse().unwrap_or(0), desc))
}

pub async fn post_soap(
    client: &reqwest::Client,
    control_url: &str,
    service_type: &str,
    action: &str,
    body: &str,
) -> Result<String, BtError> {
    let resp = client
        .post(control_url)
        .header("SOAPACTION", soap_action(service_type, action))
        .header("Content-Type", "text/xml; charset=\"utf-8\"")
        .body(body.to_string())
        .send()
        .await
        .map_err(|e| BtError::Tracker(format!("UPnP SOAP 请求失败：{e}")))?;
    let text = resp
        .text()
        .await
        .map_err(|e| BtError::Tracker(format!("UPnP SOAP 响应读取失败：{e}")))?;
    if let Some((code, desc)) = parse_soap_fault(&text) {
        return Err(BtError::Tracker(format!(
            "UPnP {action} 失败：errorCode={code} {desc}"
        )));
    }
    Ok(text)
}

pub async fn add_port_mapping(
    client: &reqwest::Client,
    service: &UpnpService,
    control_base: &str,
    external_port: u16,
    protocol: &str,
    internal_port: u16,
    internal_ip: &str,
    lease_secs: u32,
) -> Result<(), BtError> {
    let url = resolve_control_url(control_base, &service.control_url)
        .ok_or_else(|| BtError::Tracker("UPnP controlURL 解析失败".into()))?;
    let body = add_port_mapping_soap(
        &service.service_type,
        external_port,
        protocol,
        internal_port,
        internal_ip,
        lease_secs,
        "ezr",
    );
    post_soap(client, &url, &service.service_type, "AddPortMapping", &body).await?;
    Ok(())
}

pub async fn delete_port_mapping(
    client: &reqwest::Client,
    service: &UpnpService,
    control_base: &str,
    external_port: u16,
    protocol: &str,
) -> Result<(), BtError> {
    let url = resolve_control_url(control_base, &service.control_url)
        .ok_or_else(|| BtError::Tracker("UPnP controlURL 解析失败".into()))?;
    let body = delete_port_mapping_soap(&service.service_type, external_port, protocol);
    post_soap(
        client,
        &url,
        &service.service_type,
        "DeletePortMapping",
        &body,
    )
    .await?;
    Ok(())
}

pub async fn fetch_device(client: &reqwest::Client, location: &str) -> Result<String, BtError> {
    let resp = client
        .get(location)
        .send()
        .await
        .map_err(|e| BtError::Tracker(format!("UPnP 设备描述获取失败：{e}")))?;
    resp.text()
        .await
        .map_err(|e| BtError::Tracker(format!("UPnP 设备描述读取失败：{e}")))
}

pub async fn discover_wan_services(
    client: &reqwest::Client,
    sts: &[&str],
    window_ms: u64,
) -> Result<Vec<(String, UpnpService)>, BtError> {
    let mut out = Vec::new();
    for location in ssdp_discover(sts, window_ms).await? {
        let Ok(xml) = fetch_device(client, &location).await else {
            continue;
        };
        for svc in parse_device_services(&xml) {
            out.push((location.clone(), svc));
        }
    }
    Ok(out)
}

#[must_use]
pub fn local_ip_for(gateway: std::net::Ipv4Addr) -> Option<std::net::Ipv4Addr> {
    let sock = std::net::UdpSocket::bind("0.0.0.0:0").ok()?;
    sock.connect((gateway, 9)).ok()?;
    match sock.local_addr().ok()?.ip() {
        std::net::IpAddr::V4(v4) => Some(v4),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn msearch_packet_shape() {
        let pkt = String::from_utf8(msearch_packet("upnp:rootdevice")).unwrap();
        assert!(pkt.starts_with("M-SEARCH * HTTP/1.1\r\n"));
        assert!(pkt.contains("HOST: 239.255.255.250:1900"));
        assert!(pkt.contains("ST: upnp:rootdevice"));
        assert!(pkt.ends_with("\r\n\r\n"));
    }

    #[test]
    fn header_value_case_insensitive() {
        let raw = "HTTP/1.1 200 OK\r\nLoCaTiOn: http://a/desc.xml\r\nST: x\r\n";
        assert_eq!(
            header_value(raw, "location"),
            Some("http://a/desc.xml".to_string())
        );
        assert_eq!(header_value(raw, "USN"), None);
    }

    #[test]
    fn parse_services_filters_wan() {
        let xml = r#"<root><device>
<serviceList>
<service><serviceType>urn:schemas-upnp-org:service:WANCommonInterfaceConfig:1</serviceType><controlURL>/cm</controlURL></service>
<service><serviceType>urn:schemas-upnp-org:service:WANIPConnection:1</serviceType><controlURL>/ctl/IPConn</controlURL></service>
<service><serviceType>urn:schemas-upnp-org:service:WANPPPConnection:1</serviceType><controlURL>/ctl/PPPC</controlURL></service>
<service><serviceType>urn:schemas-upnp-org:service:Layer3Forwarding:1</serviceType><controlURL>/ctl/L3F</controlURL></service>
</serviceList></device></root>"#;
        let svcs = parse_device_services(xml);
        assert_eq!(svcs.len(), 2);
        assert!(svcs[0].service_type.contains("WANIPConnection"));
        assert_eq!(svcs[0].control_url, "/ctl/IPConn");
        assert!(svcs[1].service_type.contains("WANPPPConnection"));
    }

    #[test]
    fn parse_services_handles_prefixes_and_attributes() {
        let xml = r#"<d:service><d:serviceType>urn:schemas-upnp-org:service:WANIPConnection:2</d:serviceType><d:controlURL id="7">/x</d:controlURL></d:service>"#;
        let svcs = parse_device_services(xml);
        assert_eq!(svcs.len(), 1);
        assert_eq!(svcs[0].control_url, "/x");
    }

    #[test]
    fn control_url_resolution() {
        let base = "http://192.168.1.1:49152/desc.xml";
        assert_eq!(
            resolve_control_url(base, "/ctl/IPConn"),
            Some("http://192.168.1.1:49152/ctl/IPConn".to_string())
        );
        assert_eq!(
            resolve_control_url(base, "ctl/IPConn"),
            Some("http://192.168.1.1:49152/ctl/IPConn".to_string())
        );
        assert_eq!(
            resolve_control_url(base, "http://other/ctl"),
            Some("http://other/ctl".to_string())
        );
        assert_eq!(
            resolve_control_url("http://192.168.1.1", "/c"),
            Some("http://192.168.1.1/c".to_string())
        );
    }

    #[test]
    fn soap_envelope_contains_action_and_fields() {
        let body = add_port_mapping_soap(
            "urn:schemas-upnp-org:service:WANIPConnection:1",
            6881,
            "TCP",
            6881,
            "192.168.1.2",
            7200,
            "ezr",
        );
        assert!(body.contains(
            "<u:AddPortMapping xmlns:u=\"urn:schemas-upnp-org:service:WANIPConnection:1\">"
        ));
        assert!(body.contains("<NewExternalPort>6881</NewExternalPort>"));
        assert!(body.contains("<NewProtocol>TCP</NewProtocol>"));
        assert!(body.contains("<NewLeaseDuration>7200</NewLeaseDuration>"));
        assert!(body.starts_with("<?xml version=\"1.0\"?>"));
        assert_eq!(
            soap_action(
                "urn:schemas-upnp-org:service:WANIPConnection:1",
                "AddPortMapping"
            ),
            "\"urn:schemas-upnp-org:service:WANIPConnection:1#AddPortMapping\""
        );
    }

    #[test]
    fn fault_parse() {
        let fault = "<?xml?><s:Envelope><s:Body><s:Fault>\
<detail><UPnPError><errorCode>718</errorCode><errorDescription>Conflict</errorDescription></UPnPError>\
</detail></s:Fault></s:Body></s:Envelope>";
        assert_eq!(parse_soap_fault(fault), Some((718, "Conflict".to_string())));
        assert_eq!(parse_soap_fault("<ok/>"), None);
    }

    #[tokio::test]
    async fn ssdp_discover_to_fake_device() {
        let dev = tokio::net::UdpSocket::bind("127.0.0.1:0").await.unwrap();
        let dev_addr = dev.local_addr().unwrap();
        let responder = tokio::spawn(async move {
            let mut buf = [0u8; 1024];
            let (n, from) = dev.recv_from(&mut buf).await.unwrap();
            let req = String::from_utf8_lossy(&buf[..n]).to_string();
            assert!(req.contains("M-SEARCH"));
            let resp = format!(
                "HTTP/1.1 200 OK\r\nCACHE-CONTROL: max-age=1800\r\nLOCATION: http://192.0.2.1:49152/desc.xml\r\nST: upnp:rootdevice\r\nUSN: uuid:upnp-1\r\n\r\n"
            );
            let _ = dev.send_to(resp.as_bytes(), from).await;
        });
        let found = ssdp_discover_to(dev_addr, &["upnp:rootdevice"], 1000)
            .await
            .unwrap();
        responder.await.unwrap();
        assert_eq!(found, vec!["http://192.0.2.1:49152/desc.xml".to_string()]);
    }

    #[tokio::test]
    async fn ssdp_window_without_responder_returns_empty() {
        let dev = tokio::net::UdpSocket::bind("127.0.0.1:0").await.unwrap();
        let found = ssdp_discover_to(dev.local_addr().unwrap(), &["ssdp:all"], 120)
            .await
            .unwrap();
        assert!(found.is_empty());
    }

    #[tokio::test]
    async fn soap_add_and_delete_round_trip_with_fake_router() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let server = tokio::spawn(async move {
            let (sock, _) = listener.accept().await.unwrap();
            serve_http_get_desc(sock).await;
            let (sock2, _) = listener.accept().await.unwrap();
            serve_http_soap_ok(sock2).await;
            let (sock3, _) = listener.accept().await.unwrap();
            serve_http_soap_ok(sock3).await;
        });
        let client = reqwest::Client::new();
        let xml = fetch_device(&client, &format!("{base}/desc.xml"))
            .await
            .unwrap();
        let svcs = parse_device_services(&xml);
        assert_eq!(svcs.len(), 1);
        add_port_mapping(
            &client,
            &svcs[0],
            &base,
            6881,
            "TCP",
            6881,
            "192.168.1.2",
            7200,
        )
        .await
        .expect("AddPortMapping 应成功");
        delete_port_mapping(&client, &svcs[0], &base, 6881, "TCP")
            .await
            .expect("DeletePortMapping 应成功");
        server.await.unwrap();
    }

    async fn serve_http_get_desc(mut sock: tokio::net::TcpStream) {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let _ = read_until_headers_end(&mut sock).await;
        let body = "<root><serviceList><service>\
<serviceType>urn:schemas-upnp-org:service:WANIPConnection:1</serviceType>\
<controlURL>/ctl/IPConn</controlURL></service></serviceList></root>";
        let resp = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: text/xml\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        let _ = sock.write_all(resp.as_bytes()).await;
        let _ = sock.shutdown().await;
    }

    async fn serve_http_soap_ok(mut sock: tokio::net::TcpStream) {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let req = read_until_headers_end(&mut sock).await;
        assert!(
            req.to_ascii_lowercase().contains("soapaction"),
            "SOAP 请求应带 SOAPACTION 头"
        );
        let body = "<s:Envelope><s:Body><u:AddPortMappingResponse xmlns:u=\"urn:schemas-upnp-org:service:WANIPConnection:1\"/></s:Body></s:Envelope>";
        let resp = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: text/xml\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        let _ = sock.write_all(resp.as_bytes()).await;
        let _ = sock.shutdown().await;
    }

    async fn read_until_headers_end(sock: &mut tokio::net::TcpStream) -> String {
        use tokio::io::AsyncReadExt;
        let mut acc: Vec<u8> = Vec::new();
        let mut buf = [0u8; 512];
        loop {
            let n = sock.read(&mut buf).await.unwrap_or(0);
            if n == 0 {
                break;
            }
            acc.extend_from_slice(&buf[..n]);
            let s = String::from_utf8_lossy(&acc);
            if s.contains("\r\n\r\n") {
                break;
            }
            if acc.len() > 65536 {
                break;
            }
        }
        String::from_utf8_lossy(&acc).to_string()
    }

    #[tokio::test]
    async fn soap_fault_surfaces_error_code() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            let (mut sock, _) = listener.accept().await.unwrap();
            let _ = read_until_headers_end(&mut sock).await;
            let body = "<s:Envelope><s:Body><s:Fault><detail><UPnPError><errorCode>718</errorCode>\
<errorDescription>ConflictInMappingEntry</errorDescription></UPnPError></detail></s:Fault></s:Body></s:Envelope>";
            let resp = format!(
                "HTTP/1.1 500 Internal Server Error\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            use tokio::io::AsyncWriteExt;
            let _ = sock.write_all(resp.as_bytes()).await;
            let _ = sock.shutdown().await;
        });
        let client = reqwest::Client::new();
        let svc = UpnpService {
            service_type: "urn:schemas-upnp-org:service:WANIPConnection:1".to_string(),
            control_url: "/ctl".to_string(),
        };
        let base = format!("http://{addr}");
        let err = add_port_mapping(&client, &svc, &base, 6881, "TCP", 6881, "10.0.0.2", 0)
            .await
            .unwrap_err();
        assert!(err.to_string().contains("718"), "实际：{err}");
        server.await.unwrap();
    }
}
