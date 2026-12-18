use crate::info_hash::{hex_lower, InfoHash};

pub const BTIH_HEX_LEN: usize = 40;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MagnetLink {
    pub btih: [u8; 20],
    pub btih_hex: String,
    pub raw: String,
    pub dn: Option<String>,
    pub tr: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MagnetParse {
    Valid(MagnetLink),
    Invalid,
}

pub fn is_bare_40hex(line: &str) -> bool {
    let t = line.trim();
    t.len() == BTIH_HEX_LEN && t.chars().all(|c| c.is_ascii_hexdigit())
}

pub fn bare_infohash_prefill(line: &str) -> Option<String> {
    let t = line.trim();
    is_bare_40hex(t).then(|| format!("magnet:?xt=urn:btih:{t}"))
}

pub fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            let hi = (b[i + 1] as char).to_digit(16);
            let lo = (b[i + 2] as char).to_digit(16);
            if let (Some(hi), Some(lo)) = (hi, lo) {
                out.push(((hi << 4) | lo) as u8);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

pub fn parse(input: &str) -> MagnetParse {
    let t = input.trim();
    if t.len() < "magnet:?".len() || !t[..8].eq_ignore_ascii_case("magnet:?") {
        return MagnetParse::Invalid;
    }
    let rest = &t[8..];
    let rest_lower_scheme_check = rest;
    if rest_lower_scheme_check.is_empty() {
        return MagnetParse::Invalid;
    }
    fn hex20(hex: &str) -> Option<[u8; 20]> {
        if hex.len() != BTIH_HEX_LEN || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
            return None;
        }
        let mut h = [0u8; 20];
        for (i, slot) in h.iter_mut().enumerate() {
            let hi = (hex.as_bytes()[i * 2] as char).to_digit(16)?;
            let lo = (hex.as_bytes()[i * 2 + 1] as char).to_digit(16)?;
            *slot = ((hi << 4) | lo) as u8;
        }
        Some(h)
    }

    let mut btih: Option<[u8; 20]> = None;
    let mut dn: Option<String> = None;
    let mut tr: Vec<String> = Vec::new();
    for pair in rest.split('&') {
        let Some((k, v)) = pair.split_once('=') else {
            continue;
        };
        match k.to_ascii_lowercase().as_str() {
            "xt" => {
                if btih.is_some() {
                    continue;
                }
                if let Some(hash) = v.strip_prefix("urn:btih:") {
                    if let Some(h) = hex20(hash) {
                        btih = Some(h);
                    } else if let Some(h) = InfoHash::from_base32(hash) {
                        btih = Some(h.0);
                    }
                }
            }
            "dn" => {
                if dn.is_none() {
                    dn = Some(percent_decode(v));
                }
            }
            "tr" => {
                let decoded = percent_decode(v);
                if !decoded.trim().is_empty() {
                    tr.push(decoded);
                }
            }
            _ => {}
        }
    }
    let Some(btih) = btih else {
        return MagnetParse::Invalid;
    };
    MagnetParse::Valid(MagnetLink {
        btih_hex: hex_lower(&btih),
        btih,
        raw: t.to_string(),
        dn,
        tr,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const HASH: &str = "08ada5a7a6183aae1e09d831df6748d566095a10";
    const HASH_UPPER: &str = "08ADA5A7A6183AAE1E09D831DF6748D566095A10";

    #[test]
    fn bare_40hex_detection_and_prefill() {
        assert!(is_bare_40hex(HASH));
        assert!(is_bare_40hex(HASH_UPPER));
        assert!(is_bare_40hex(
            "  08ada5a7a6183aae1e09d831df6748d566095a10  "
        ));
        assert!(!is_bare_40hex("zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz"));
        assert!(!is_bare_40hex(&format!("{HASH}x")));
        assert!(!is_bare_40hex("ftp://fixture.local/a.bin"));
        assert_eq!(
            bare_infohash_prefill(HASH_UPPER),
            Some(format!("magnet:?xt=urn:btih:{HASH_UPPER}"))
        );
        assert_eq!(bare_infohash_prefill("magnet:?xt=urn:btih:xx"), None);
    }

    #[test]
    fn parse_dn_tr_and_multixt_first_wins() {
        let m = format!(
            "magnet:?xt=urn:btih:{HASH}&dn=ubuntu-24.04.2-desktop-amd64.iso&tr=http%3A%2F%2Ft1.example%2Fannounce&tr=udp%3A%2F%2Ft2.example%3A6969"
        );
        let MagnetParse::Valid(link) = parse(&m) else {
            panic!("合法磁力应解析");
        };
        assert_eq!(link.btih_hex, HASH);
        assert_eq!(link.dn.as_deref(), Some("ubuntu-24.04.2-desktop-amd64.iso"));
        assert_eq!(link.tr.len(), 2);
        assert_eq!(link.tr[0], "http://t1.example/announce");
        assert_eq!(link.tr[1], "udp://t2.example:6969");
        assert_eq!(link.raw, m);
        let m2 = format!("magnet:?xt=urn:btih:{HASH}&xt=urn:btih:{HASH_UPPER}");
        let MagnetParse::Valid(link2) = parse(&m2) else {
            panic!("多 xt 取第一个");
        };
        assert_eq!(link2.btih_hex, HASH, "多 xt 取第一个后其余忽略（D121③）");
    }

    #[test]
    fn parse_base32_xt() {
        let hash = InfoHash::from_info_dict(b"base32-magnet");
        let m = format!("magnet:?xt=urn:btih:{}&dn=x", hash.to_base32());
        let MagnetParse::Valid(link) = parse(&m) else {
            panic!("base32 infohash 应解析");
        };
        assert_eq!(link.btih_hex, hash.to_hex());
    }

    #[test]
    fn parse_uppercase_btih_normalizes_lowercase() {
        let m = format!("magnet:?xt=urn:btih:{HASH_UPPER}");
        let MagnetParse::Valid(link) = parse(&m) else {
            panic!("大写 infohash 应解析");
        };
        assert_eq!(link.btih_hex, HASH, "btih 落库统一小写归一（D121③）");
        assert_eq!(link.raw, m, "磁力原文大小写保留（D121②）");
    }

    #[test]
    fn parse_invalid_arms() {
        assert_eq!(
            parse("magnet:?dn=ubuntu.iso"),
            MagnetParse::Invalid,
            "无 xt"
        );
        assert_eq!(
            parse("magnet:?xt=urn:sha1:0123456789012345678901234567890123456789"),
            MagnetParse::Invalid,
            "xt 非 urn:btih"
        );
        assert_eq!(
            parse("magnet:?xt=urn:btih:zzzz"),
            MagnetParse::Invalid,
            "infohash 非 40 hex"
        );
        assert_eq!(parse("magnet:"), MagnetParse::Invalid);
        assert_eq!(parse("http://example.com/a.bin"), MagnetParse::Invalid);
    }

    #[test]
    fn plus_in_dn_stays_literal() {
        let m = format!("magnet:?xt=urn:btih:{HASH}&dn=a+b+c");
        let MagnetParse::Valid(link) = parse(&m) else {
            panic!("应解析");
        };
        assert_eq!(link.dn.as_deref(), Some("a+b+c"), "+ 保留字面（D121④）");
    }

    #[test]
    fn scheme_case_insensitive_and_xt_case() {
        let m = format!("MAGNET:?XT=urn:btih:{HASH}&DN=name");
        let MagnetParse::Valid(link) = parse(&m) else {
            panic!("scheme 大小写不敏感");
        };
        assert_eq!(link.btih_hex, HASH);
        assert_eq!(link.dn.as_deref(), Some("name"));
    }
}
