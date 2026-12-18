use sha1::{Digest, Sha1};

pub const SHA1_LEN: usize = 20;
pub const BASE32_ALPHABET: &[u8; 32] = b"abcdefghijklmnopqrstuvwxyz234567";

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct InfoHash(pub [u8; SHA1_LEN]);

impl InfoHash {
    pub fn from_info_dict(info_bytes: &[u8]) -> InfoHash {
        let mut hasher = Sha1::new();
        hasher.update(info_bytes);
        let out = hasher.finalize();
        let mut raw = [0u8; SHA1_LEN];
        raw.copy_from_slice(&out);
        InfoHash(raw)
    }

    pub fn from_hex(hex: &str) -> Option<InfoHash> {
        let t = hex.trim();
        if t.len() != SHA1_LEN * 2 || !t.chars().all(|c| c.is_ascii_hexdigit()) {
            return None;
        }
        let mut raw = [0u8; SHA1_LEN];
        for (i, slot) in raw.iter_mut().enumerate() {
            let hi = (t.as_bytes()[i * 2] as char).to_digit(16)?;
            let lo = (t.as_bytes()[i * 2 + 1] as char).to_digit(16)?;
            *slot = ((hi << 4) | lo) as u8;
        }
        Some(InfoHash(raw))
    }

    pub fn from_base32(s: &str) -> Option<InfoHash> {
        let t = s.trim();
        if t.len() != 32 {
            return None;
        }
        let mut raw = [0u8; SHA1_LEN];
        let mut acc: u32 = 0;
        let mut bits: u32 = 0;
        let mut idx = 0;
        for ch in t.bytes() {
            let v = BASE32_ALPHABET
                .iter()
                .position(|&a| a == ch.to_ascii_lowercase())? as u32;
            acc = (acc << 5) | v;
            bits += 5;
            if bits >= 8 {
                bits -= 8;
                raw[idx] = (acc >> bits) as u8;
                idx += 1;
            }
        }
        Some(InfoHash(raw))
    }

    pub fn to_hex(self) -> String {
        hex_lower(&self.0)
    }

    pub fn to_base32(self) -> String {
        let mut out = String::with_capacity(32);
        let mut acc: u32 = 0;
        let mut bits: u32 = 0;
        for byte in self.0 {
            acc = (acc << 8) | byte as u32;
            bits += 8;
            while bits >= 5 {
                bits -= 5;
                out.push(BASE32_ALPHABET[(acc >> bits) as usize & 31] as char);
            }
        }
        if bits > 0 {
            out.push(BASE32_ALPHABET[(acc << (5 - bits)) as usize & 31] as char);
        }
        out
    }
}

pub fn hex_lower(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push(char::from_digit((b >> 4) as u32, 16).unwrap());
        s.push(char::from_digit((b & 0xf) as u32, 16).unwrap());
    }
    s
}

impl std::fmt::Display for InfoHash {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.to_hex())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn infohash_sha1_of_bytes() {
        let h = InfoHash::from_info_dict(b"");
        assert_eq!(h.to_hex(), "da39a3ee5e6b4b0d3255bfef95601890afd80709");
    }

    #[test]
    fn hex_round_trip() {
        let h = InfoHash::from_info_dict(b"abc");
        let back = InfoHash::from_hex(&h.to_hex()).unwrap();
        assert_eq!(h, back);
        assert!(InfoHash::from_hex("zz").is_none());
        assert!(InfoHash::from_hex("0011").is_none());
    }

    #[test]
    fn base32_round_trip() {
        let h = InfoHash::from_info_dict(b"magnet-payload");
        let b32 = h.to_base32();
        assert_eq!(b32.len(), 32);
        assert_eq!(InfoHash::from_base32(&b32).unwrap(), h);
        assert_eq!(InfoHash::from_base32(&b32.to_ascii_uppercase()).unwrap(), h);
        assert!(InfoHash::from_base32("short").is_none());
    }
}
