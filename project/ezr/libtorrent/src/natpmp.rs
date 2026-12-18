use std::net::SocketAddr;
use std::time::Duration;

use tokio::net::UdpSocket;

use crate::BtError;

pub const NATPMP_PORT: u16 = 53571;
pub const OP_PUBLIC_IP: u8 = 1;
pub const OP_MAP_TCP: u8 = 2;
pub const OP_MAP_UDP: u8 = 3;

pub const RESULT_SUCCESS: u16 = 0;
pub const RESULT_UNSUPPORTED_VERSION: u16 = 1;
pub const RESULT_NOT_AUTHORIZED: u16 = 2;
pub const RESULT_NETWORK_FAILURE: u16 = 3;
pub const RESULT_OUT_OF_RESOURCES: u16 = 4;
pub const RESULT_UNSUPPORTED_OPCODE: u16 = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MapProtocol {
    Tcp,
    Udp,
}

impl MapProtocol {
    #[must_use]
    pub fn opcode(self) -> u8 {
        match self {
            MapProtocol::Tcp => OP_MAP_TCP,
            MapProtocol::Udp => OP_MAP_UDP,
        }
    }

    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            MapProtocol::Tcp => "TCP",
            MapProtocol::Udp => "UDP",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MapResult {
    pub public_port: u16,
    pub lifetime_secs: u32,
    pub epoch_secs: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PublicIpResult {
    pub epoch_secs: u32,
    pub ip: std::net::Ipv4Addr,
}

pub fn encode_map_request(
    protocol: MapProtocol,
    internal_port: u16,
    public_port: u16,
    lifetime_secs: u32,
) -> [u8; 10] {
    let mut out = [0u8; 10];
    out[0] = 0;
    out[1] = protocol.opcode();
    out[2..4].copy_from_slice(&internal_port.to_be_bytes());
    out[4..6].copy_from_slice(&public_port.to_be_bytes());
    out[6..10].copy_from_slice(&lifetime_secs.to_be_bytes());
    out
}

pub fn encode_public_ip_request() -> [u8; 2] {
    [0, OP_PUBLIC_IP]
}

pub fn decode_map_response(payload: &[u8]) -> Result<MapResult, BtError> {
    if payload.len() != 16 {
        return Err(BtError::Tracker(format!(
            "NAT-PMP map 响应长度非法：{}",
            payload.len()
        )));
    }
    check_response_header(payload, OP_MAP_TCP, OP_MAP_UDP)?;
    let internal_port = u16::from_be_bytes([payload[8], payload[9]]);
    let public_port = u16::from_be_bytes([payload[10], payload[11]]);
    let lifetime = u32::from_be_bytes([payload[12], payload[13], payload[14], payload[15]]);
    let _ = internal_port;
    Ok(MapResult {
        public_port,
        lifetime_secs: lifetime,
        epoch_secs: u32::from_be_bytes([payload[4], payload[5], payload[6], payload[7]]),
    })
}

pub fn decode_public_ip_response(payload: &[u8]) -> Result<PublicIpResult, BtError> {
    if payload.len() != 12 {
        return Err(BtError::Tracker(format!(
            "NAT-PMP public ip 响应长度非法：{}",
            payload.len()
        )));
    }
    check_response_header(payload, OP_PUBLIC_IP, OP_PUBLIC_IP)?;
    Ok(PublicIpResult {
        epoch_secs: u32::from_be_bytes([payload[4], payload[5], payload[6], payload[7]]),
        ip: std::net::Ipv4Addr::new(payload[8], payload[9], payload[10], payload[11]),
    })
}

fn check_response_header(payload: &[u8], op_a: u8, op_b: u8) -> Result<(), BtError> {
    if payload[0] != 0 {
        return Err(BtError::Tracker("NAT-PMP 响应版本非 0".into()));
    }
    if payload[1] != op_a && payload[1] != op_b {
        return Err(BtError::Tracker(format!(
            "NAT-PMP 响应 opcode 不符：{}",
            payload[1]
        )));
    }
    let result = u16::from_be_bytes([payload[2], payload[3]]);
    if result != RESULT_SUCCESS {
        return Err(BtError::Tracker(format!(
            "NAT-PMP 失败：{} ({result})",
            result_label(result)
        )));
    }
    Ok(())
}

#[must_use]
pub fn result_label(result: u16) -> &'static str {
    match result {
        RESULT_SUCCESS => "成功",
        RESULT_UNSUPPORTED_VERSION => "版本不支持",
        RESULT_NOT_AUTHORIZED => "未授权",
        RESULT_NETWORK_FAILURE => "网络故障",
        RESULT_OUT_OF_RESOURCES => "资源耗尽",
        RESULT_UNSUPPORTED_OPCODE => "opcode 不支持",
        _ => "未知错误",
    }
}

async fn exchange(
    gateway: std::net::Ipv4Addr,
    request: &[u8],
    expect_len: usize,
) -> Result<Vec<u8>, BtError> {
    let bind: SocketAddr = "0.0.0.0:0".parse().expect("通配地址");
    let sock = UdpSocket::bind(bind)
        .await
        .map_err(|e| BtError::Io(format!("NAT-PMP socket 绑定失败：{e}")))?;
    let server: SocketAddr = (gateway, NATPMP_PORT).into();
    let mut delays = [250u64, 500, 1000, 2000, 4000];
    for wait in delays.iter_mut() {
        sock.send_to(request, server)
            .await
            .map_err(|e| BtError::Io(format!("NAT-PMP 请求发送失败：{e}")))?;
        let mut buf = vec![0u8; expect_len.max(64)];
        match tokio::time::timeout(Duration::from_millis(*wait), sock.recv_from(&mut buf)).await {
            Ok(Ok((n, from))) => {
                if from.ip() == std::net::IpAddr::V4(gateway) && n >= 4 {
                    buf.truncate(n);
                    return Ok(buf);
                }
                *wait = wait.saturating_mul(2);
                continue;
            }
            Ok(Err(e)) => return Err(BtError::Io(format!("NAT-PMP 响应读取失败：{e}"))),
            Err(_) => {
                *wait = wait.saturating_mul(2);
            }
        }
    }
    Err(BtError::Tracker("NAT-PMP 网关无响应".into()))
}

pub async fn map_port(
    gateway: std::net::Ipv4Addr,
    protocol: MapProtocol,
    internal_port: u16,
    public_port: u16,
    lifetime_secs: u32,
) -> Result<MapResult, BtError> {
    let req = encode_map_request(protocol, internal_port, public_port, lifetime_secs);
    let resp = exchange(gateway, &req, 16).await?;
    if resp.len() == 16 && resp[1] == protocol.opcode() {
        decode_map_response(&resp)
    } else {
        Err(BtError::Tracker("NAT-PMP 响应 opcode 不符".into()))
    }
}

pub async fn unmap_port(
    gateway: std::net::Ipv4Addr,
    protocol: MapProtocol,
    internal_port: u16,
) -> Result<MapResult, BtError> {
    map_port(gateway, protocol, internal_port, 0, 0).await
}

pub async fn public_ip(gateway: std::net::Ipv4Addr) -> Result<PublicIpResult, BtError> {
    let resp = exchange(gateway, &encode_public_ip_request(), 12).await?;
    if resp.len() == 12 && resp[1] == OP_PUBLIC_IP {
        decode_public_ip_response(&resp)
    } else {
        Err(BtError::Tracker(
            "NAT-PMP public ip 响应 opcode 不符".into(),
        ))
    }
}

/// 从 /proc/net/route 解析默认网关（Linux）；无默认路由返回 None。
#[must_use]
pub fn detect_gateway() -> Option<std::net::Ipv4Addr> {
    let text = std::fs::read_to_string("/proc/net/route").ok()?;
    for line in text.lines().skip(1) {
        let cols: Vec<&str> = line.split('\t').collect();
        if cols.len() >= 4 && cols[1] == "00000000" {
            let gw = u32::from_str_radix(cols[2], 16).ok()?;
            return Some(std::net::Ipv4Addr::from(gw.to_be()));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn map_request_exact_bytes() {
        let req = encode_map_request(MapProtocol::Tcp, 6881, 0, 7200);
        let mut expect = vec![0u8, OP_MAP_TCP];
        expect.extend_from_slice(&6881u16.to_be_bytes());
        expect.extend_from_slice(&0u16.to_be_bytes());
        expect.extend_from_slice(&7200u32.to_be_bytes());
        assert_eq!(req.to_vec(), expect);
        assert_eq!(req.len(), 10, "RFC 6886 map 请求 = 10 字节");
    }

    #[test]
    fn public_ip_request_two_bytes() {
        assert_eq!(encode_public_ip_request(), [0, 1]);
    }

    #[test]
    fn map_response_decode_round_trip() {
        let mut resp = vec![0u8, OP_MAP_UDP];
        resp.extend_from_slice(&0u16.to_be_bytes());
        resp.extend_from_slice(&12345u32.to_be_bytes());
        resp.extend_from_slice(&6881u16.to_be_bytes());
        resp.extend_from_slice(&6881u16.to_be_bytes());
        resp.extend_from_slice(&3600u32.to_be_bytes());
        let r = decode_map_response(&resp).unwrap();
        assert_eq!(r.public_port, 6881);
        assert_eq!(r.lifetime_secs, 3600);
        assert_eq!(r.epoch_secs, 12345);
    }

    #[test]
    fn public_ip_response_decode() {
        let mut resp = vec![0u8, OP_PUBLIC_IP];
        resp.extend_from_slice(&0u16.to_be_bytes());
        resp.extend_from_slice(&7u32.to_be_bytes());
        resp.extend_from_slice(&[192, 168, 1, 100]);
        let r = decode_public_ip_response(&resp).unwrap();
        assert_eq!(r.ip, std::net::Ipv4Addr::new(192, 168, 1, 100));
        assert_eq!(r.epoch_secs, 7);
    }

    #[test]
    fn error_result_codes_surface() {
        let mut resp = vec![0u8, OP_MAP_TCP];
        resp.extend_from_slice(&RESULT_NOT_AUTHORIZED.to_be_bytes());
        resp.extend_from_slice(&0u32.to_be_bytes());
        resp.extend_from_slice(&0u16.to_be_bytes());
        resp.extend_from_slice(&0u16.to_be_bytes());
        resp.extend_from_slice(&0u32.to_be_bytes());
        let err = decode_map_response(&resp).unwrap_err();
        assert!(err.to_string().contains("未授权"), "实际：{err}");
    }

    #[test]
    fn wrong_opcode_and_version_rejected() {
        let mut resp = vec![1u8, OP_MAP_TCP];
        resp.extend_from_slice(&[0u8; 14]);
        assert!(decode_map_response(&resp).is_err());
        let mut resp2 = vec![0u8, 9];
        resp2.extend_from_slice(&[0u8; 14]);
        assert!(decode_map_response(&resp2).is_err());
        assert!(decode_map_response(&[0u8; 8]).is_err());
    }

    #[test]
    fn lifetime_zero_means_unmap() {
        let req = encode_map_request(MapProtocol::Udp, 6881, 0, 0);
        assert_eq!(&req[6..10], &0u32.to_be_bytes(), "lifetime=0 即撤销映射");
    }

    #[test]
    fn gateway_detection_parses_proc_route() {
        let _ = detect_gateway();
    }
}
