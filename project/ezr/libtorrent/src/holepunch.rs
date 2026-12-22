use std::net::{IpAddr, SocketAddr};

use crate::BtError;

pub const UT_HOLEPUNCH_NAME: &str = "ut_holepunch";
pub const LOCAL_UT_HOLEPUNCH_ID: u8 = 4;

pub const MP_RENDEZVOUS: u8 = 0x00;
pub const MP_CONNECT: u8 = 0x01;
pub const MP_ERROR: u8 = 0x02;

pub const ERR_NO_SUCH_PEER: u32 = 0x01;
pub const ERR_NOT_CONNECTED: u32 = 0x02;
pub const ERR_NO_SUPPORT: u32 = 0x03;
pub const ERR_NO_SELF: u32 = 0x04;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HolepunchError {
    NoSuchPeer,
    NotConnected,
    NoSupport,
    NoSelf,
    Other(u32),
}

impl HolepunchError {
    #[must_use]
    pub fn code(self) -> u32 {
        match self {
            HolepunchError::NoSuchPeer => ERR_NO_SUCH_PEER,
            HolepunchError::NotConnected => ERR_NOT_CONNECTED,
            HolepunchError::NoSupport => ERR_NO_SUPPORT,
            HolepunchError::NoSelf => ERR_NO_SELF,
            HolepunchError::Other(c) => c,
        }
    }

    #[must_use]
    pub fn from_code(code: u32) -> HolepunchError {
        match code {
            ERR_NO_SUCH_PEER => HolepunchError::NoSuchPeer,
            ERR_NOT_CONNECTED => HolepunchError::NotConnected,
            ERR_NO_SUPPORT => HolepunchError::NoSupport,
            ERR_NO_SELF => HolepunchError::NoSelf,
            other => HolepunchError::Other(other),
        }
    }

    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            HolepunchError::NoSuchPeer => "NoSuchPeer",
            HolepunchError::NotConnected => "NotConnected",
            HolepunchError::NoSupport => "NoSupport",
            HolepunchError::NoSelf => "NoSelf",
            HolepunchError::Other(_) => "Other",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HolepunchMsg {
    Rendezvous(SocketAddr),
    Connect(SocketAddr),
    Error(SocketAddr, HolepunchError),
}

impl HolepunchMsg {
    #[must_use]
    pub fn msg_type(self) -> u8 {
        match self {
            HolepunchMsg::Rendezvous(_) => MP_RENDEZVOUS,
            HolepunchMsg::Connect(_) => MP_CONNECT,
            HolepunchMsg::Error(..) => MP_ERROR,
        }
    }

    #[must_use]
    pub fn endpoint(self) -> SocketAddr {
        match self {
            HolepunchMsg::Rendezvous(a) | HolepunchMsg::Connect(a) | HolepunchMsg::Error(a, _) => a,
        }
    }
}

/// libtorrent ip_helpers.cpp `is_local` 同源口径：中继臂禁止桥接本地与
/// 非本地对端（rendezvous 接收侧静默 break，不回错误消息）。
#[must_use]
pub fn is_local(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => {
            let o = u32::from_be_bytes(v4.octets());
            (o & 0xff00_0000) == 0x0a00_0000
                || (o & 0xfff0_0000) == 0xac10_0000
                || (o & 0xffff_0000) == 0xc0a8_0000
                || (o & 0xffff_0000) == 0xa9fe_0000
                || (o & 0xff00_0000) == 0x7f00_0000
                || (o & 0xffc0_0000) == 0x6440_0000
        }
        IpAddr::V6(v6) => {
            let s = v6.segments();
            v6.is_loopback()
                || (s[0] & 0xffc0) == 0xfe80
                || (s[0] & 0xffc0) == 0xfec0
                || s[0] == 0xff02
                || s[0] == 0xff05
                || (s[0] & 0xfe00) == 0xfc00
        }
    }
}

pub fn encode_holepunch(msg: &HolepunchMsg) -> Vec<u8> {
    let (msg_type, addr, port, err) = match *msg {
        HolepunchMsg::Rendezvous(a) => (MP_RENDEZVOUS, a.ip(), a.port(), 0u32),
        HolepunchMsg::Connect(a) => (MP_CONNECT, a.ip(), a.port(), 0u32),
        HolepunchMsg::Error(a, e) => (MP_ERROR, a.ip(), a.port(), e.code()),
    };
    let (addr_type, addr_bytes): (u8, Vec<u8>) = match addr {
        IpAddr::V4(v4) => (0x00, v4.octets().to_vec()),
        IpAddr::V6(v6) => (0x01, v6.octets().to_vec()),
    };
    let mut out = Vec::with_capacity(6 + addr_bytes.len());
    out.push(msg_type);
    out.push(addr_type);
    out.extend_from_slice(&addr_bytes);
    out.extend_from_slice(&port.to_be_bytes());
    if matches!(*msg, HolepunchMsg::Error(..)) {
        out.extend_from_slice(&err.to_be_bytes());
    }
    out
}

pub fn parse_holepunch(payload: &[u8]) -> Result<HolepunchMsg, BtError> {
    let Some((&msg_type, rest)) = payload.split_first() else {
        return Err(BtError::Peer("holepunch 载荷截断".into()));
    };
    let Some((&addr_type, rest)) = rest.split_first() else {
        return Err(BtError::Peer("holepunch 载荷截断".into()));
    };
    let addr_len = match addr_type {
        0x00 => 4,
        0x01 => 16,
        other => return Err(BtError::Peer(format!("holepunch addr_type 非法：{other}"))),
    };
    if rest.len() < addr_len + 2 {
        return Err(BtError::Peer("holepunch 载荷截断".into()));
    }
    let ip: IpAddr = match addr_type {
        0x00 => IpAddr::V4(std::net::Ipv4Addr::new(rest[0], rest[1], rest[2], rest[3])),
        _ => {
            let mut o = [0u8; 16];
            o.copy_from_slice(&rest[0..16]);
            IpAddr::V6(o.into())
        }
    };
    let port = u16::from_be_bytes([rest[addr_len], rest[addr_len + 1]]);
    let addr = SocketAddr::new(ip, port);
    let tail = &rest[addr_len + 2..];
    Ok(match msg_type {
        MP_RENDEZVOUS => HolepunchMsg::Rendezvous(addr),
        MP_CONNECT => HolepunchMsg::Connect(addr),
        MP_ERROR => {
            if tail.len() < 4 {
                return Err(BtError::Peer("holepunch error 消息缺错误码".into()));
            }
            let err_code = u32::from_be_bytes([tail[0], tail[1], tail[2], tail[3]]);
            HolepunchMsg::Error(addr, HolepunchError::from_code(err_code))
        }
        other => return Err(BtError::Peer(format!("holepunch msg_type 非法：{other}"))),
    })
}

#[cfg(test)]
mod tests {
    use std::net::Ipv4Addr;

    use super::*;

    #[test]
    fn encode_connect_exact_bytes_no_err_field() {
        let msg = HolepunchMsg::Connect("203.0.113.5:4444".parse().unwrap());
        let enc = encode_holepunch(&msg);
        let mut expect = vec![0x01, 0x00];
        expect.extend_from_slice(&[203, 0, 113, 5]);
        expect.extend_from_slice(&4444u16.to_be_bytes());
        assert_eq!(
            enc, expect,
            "rendezvous/connect 不携带错误码字段（lt write_holepunch_msg 同源）"
        );
        assert_eq!(enc.len(), 8);
        let rv = encode_holepunch(&HolepunchMsg::Rendezvous(
            "203.0.113.5:4444".parse().unwrap(),
        ));
        assert_eq!(rv.len(), 8, "rendezvous 载荷同为 8B");
    }

    #[test]
    fn parse_tolerates_legacy_padded_rendezvous() {
        let mut legacy = encode_holepunch(&HolepunchMsg::Connect("10.0.0.1:1".parse().unwrap()));
        legacy.extend_from_slice(&0u32.to_be_bytes());
        let dec = parse_holepunch(&legacy)
            .expect("带补零尾的 connect 应宽容接受（lt on_holepunch 尾部忽略）");
        assert_eq!(dec, HolepunchMsg::Connect("10.0.0.1:1".parse().unwrap()));
    }

    #[test]
    fn error_message_requires_err_code() {
        let full = encode_holepunch(&HolepunchMsg::Error(
            "10.0.0.1:1".parse().unwrap(),
            HolepunchError::NoSelf,
        ));
        assert_eq!(full.len(), 12, "error 载荷 = 8B 头 + 4B 错误码");
        assert!(
            parse_holepunch(&full[..8]).is_err(),
            "error 消息缺错误码必须拒绝"
        );
    }

    #[test]
    fn rendezvous_connect_error_round_trip_v4() {
        let msgs = [
            HolepunchMsg::Rendezvous("198.51.100.9:7777".parse().unwrap()),
            HolepunchMsg::Connect("198.51.100.9:7777".parse().unwrap()),
            HolepunchMsg::Error(
                "198.51.100.9:7777".parse().unwrap(),
                HolepunchError::NotConnected,
            ),
        ];
        for m in msgs {
            let dec = parse_holepunch(&encode_holepunch(&m)).unwrap();
            assert_eq!(dec, m);
        }
    }

    #[test]
    fn v6_round_trip() {
        let m = HolepunchMsg::Connect("[2001:db8::1]:9000".parse().unwrap());
        let enc = encode_holepunch(&m);
        assert_eq!(enc[1], 0x01);
        assert_eq!(
            enc.len(),
            20,
            "v6 connect 载荷 = 2 + 16 + 2（无错误码字段）"
        );
        assert_eq!(parse_holepunch(&enc).unwrap(), m);
    }

    #[test]
    fn error_codes_round_trip() {
        for e in [
            HolepunchError::NoSuchPeer,
            HolepunchError::NotConnected,
            HolepunchError::NoSupport,
            HolepunchError::NoSelf,
            HolepunchError::Other(0x99),
        ] {
            let m = HolepunchMsg::Error("10.0.0.1:1".parse().unwrap(), e);
            let dec = parse_holepunch(&encode_holepunch(&m)).unwrap();
            assert_eq!(dec, m);
            if let HolepunchMsg::Error(_, dec_e) = dec {
                assert_eq!(dec_e.code(), e.code());
            }
        }
    }

    #[test]
    fn error_message_has_full_err_field() {
        let enc = encode_holepunch(&HolepunchMsg::Error(
            "10.0.0.1:1".parse().unwrap(),
            HolepunchError::NoSelf,
        ));
        assert_eq!(enc.len(), 12);
        assert_eq!(
            u32::from_be_bytes(enc[8..12].try_into().unwrap()),
            ERR_NO_SELF
        );
    }

    #[test]
    fn truncated_and_garbage_rejected() {
        assert!(parse_holepunch(&[]).is_err());
        assert!(parse_holepunch(&[0x00, 0x00]).is_err());
        let mut bad = encode_holepunch(&HolepunchMsg::Connect("10.0.0.1:1".parse().unwrap()));
        bad[1] = 0x07;
        assert!(parse_holepunch(&bad).is_err());
        let mut bad_type = encode_holepunch(&HolepunchMsg::Connect("10.0.0.1:1".parse().unwrap()));
        bad_type[0] = 0x09;
        assert!(parse_holepunch(&bad_type).is_err());
    }

    #[test]
    fn is_local_matches_libtorrent_ip_helpers() {
        let local4: Vec<&str> = vec![
            "10.0.0.1",
            "10.255.255.255",
            "172.16.0.1",
            "172.31.255.255",
            "192.168.1.1",
            "169.254.10.10",
            "127.0.0.1",
            "100.64.0.1",
            "100.127.255.255",
        ];
        for s in local4 {
            assert!(is_local(s.parse().unwrap()), "{s} 应判本地");
        }
        for s in [
            "8.8.8.8",
            "172.32.0.1",
            "100.128.0.1",
            "192.169.0.1",
            "11.0.0.1",
        ] {
            assert!(!is_local(s.parse().unwrap()), "{s} 应判非本地");
        }
        for s in [
            "::1", "fe80::1", "febf::1", "fec0::1", "feff::1", "ff02::1", "ff05::1", "fc00::1",
            "fdab::1",
        ] {
            assert!(is_local(s.parse().unwrap()), "{s} 应判本地");
        }
        for s in ["2001:db8::1", "ff0e::1", "fe00::1"] {
            assert!(!is_local(s.parse().unwrap()), "{s} 应判非本地");
        }
    }

    #[test]
    fn msg_type_and_endpoint_accessors() {
        let a: SocketAddr = "1.2.3.4:5".parse().unwrap();
        assert_eq!(HolepunchMsg::Rendezvous(a).msg_type(), MP_RENDEZVOUS);
        assert_eq!(HolepunchMsg::Connect(a).endpoint(), a);
        assert_eq!(
            HolepunchMsg::Error(a, HolepunchError::NoSupport).msg_type(),
            MP_ERROR
        );
    }

    #[test]
    fn ipv4_addr_is_four_octets() {
        let m = HolepunchMsg::Connect(SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 1234));
        assert_eq!(encode_holepunch(&m)[1], 0x00);
    }
}
