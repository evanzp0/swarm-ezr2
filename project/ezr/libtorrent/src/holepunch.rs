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

#[must_use]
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
    let mut out = Vec::with_capacity(12 + addr_bytes.len());
    out.push(msg_type);
    out.push(addr_type);
    out.extend_from_slice(&addr_bytes);
    out.extend_from_slice(&port.to_be_bytes());
    out.extend_from_slice(&err.to_be_bytes());
    out
}

pub fn parse_holepunch(payload: &[u8]) -> Result<HolepunchMsg, BtError> {
    if payload.len() < 2 {
        return Err(BtError::Peer("holepunch 载荷截断".into()));
    }
    let msg_type = payload[0];
    let addr_type = payload[1];
    let addr_len = match addr_type {
        0x00 => 4,
        0x01 => 16,
        other => return Err(BtError::Peer(format!("holepunch addr_type 非法：{other}"))),
    };
    let expect = 2 + addr_len + 2 + 4;
    if payload.len() != expect {
        return Err(BtError::Peer(format!(
            "holepunch 载荷长度非法：{expect} 期望，实际 {}",
            payload.len()
        )));
    }
    let ip: IpAddr = match addr_type {
        0x00 => IpAddr::V4(std::net::Ipv4Addr::new(
            payload[2], payload[3], payload[4], payload[5],
        )),
        _ => {
            let mut o = [0u8; 16];
            o.copy_from_slice(&payload[2..18]);
            IpAddr::V6(o.into())
        }
    };
    let port_off = 2 + addr_len;
    let port = u16::from_be_bytes([payload[port_off], payload[port_off + 1]]);
    let err_off = port_off + 2;
    let err_code = u32::from_be_bytes([
        payload[err_off],
        payload[err_off + 1],
        payload[err_off + 2],
        payload[err_off + 3],
    ]);
    let addr = SocketAddr::new(ip, port);
    Ok(match msg_type {
        MP_RENDEZVOUS => HolepunchMsg::Rendezvous(addr),
        MP_CONNECT => HolepunchMsg::Connect(addr),
        MP_ERROR => HolepunchMsg::Error(addr, HolepunchError::from_code(err_code)),
        other => return Err(BtError::Peer(format!("holepunch msg_type 非法：{other}"))),
    })
}

#[cfg(test)]
mod tests {
    use std::net::Ipv4Addr;

    use super::*;

    #[test]
    fn encode_connect_exact_bytes() {
        let msg = HolepunchMsg::Connect("203.0.113.5:4444".parse().unwrap());
        let enc = encode_holepunch(&msg);
        let mut expect = vec![0x01, 0x00];
        expect.extend_from_slice(&[203, 0, 113, 5]);
        expect.extend_from_slice(&4444u16.to_be_bytes());
        expect.extend_from_slice(&0u32.to_be_bytes());
        assert_eq!(enc, expect);
        assert_eq!(enc.len(), 12);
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
        assert_eq!(enc.len(), 24);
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
