use crate::tracker::hex_lower;

pub const BTIH_HEX_LEN: usize = 40;
pub const BTV2_HEX_LEN: usize = 64;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MagnetLink {
    pub btih: [u8; 20],
    pub btih_hex: String,
    pub btv2: Option<[u8; 32]>,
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

pub fn is_bare_64hex(line: &str) -> bool {
    let t = line.trim();
    t.len() == BTV2_HEX_LEN && t.chars().all(|c| c.is_ascii_hexdigit())
}

pub fn bare_infohash_prefill(line: &str) -> Option<String> {
    let t = line.trim();
    if is_bare_40hex(t) {
        return Some(format!("magnet:?xt=urn:btih:{t}"));
    }
    is_bare_64hex(t).then(|| format!("magnet:?xt=urn:btmh:1220{t}"))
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
    fn hex32(hex: &str) -> Option<[u8; 32]> {
        if hex.len() != BTV2_HEX_LEN || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
            return None;
        }
        let mut h = [0u8; 32];
        for (i, slot) in h.iter_mut().enumerate() {
            let hi = (hex.as_bytes()[i * 2] as char).to_digit(16)?;
            let lo = (hex.as_bytes()[i * 2 + 1] as char).to_digit(16)?;
            *slot = ((hi << 4) | lo) as u8;
        }
        Some(h)
    }

    let mut btih: Option<[u8; 20]> = None;
    let mut btv2: Option<[u8; 32]> = None;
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
                if let Some(hex) = v.strip_prefix("urn:btih:") {
                    if let Some(h) = hex20(hex) {
                        btih = Some(h);
                    }
                } else if let Some(hex) = v.strip_prefix("urn:btmh:1220") {
                    if btv2.is_some() {
                        continue;
                    }
                    if let Some(h) = hex32(hex) {
                        btv2 = Some(h);
                        if btih.is_none() {
                            let mut t = [0u8; 20];
                            t.copy_from_slice(&h[..20]);
                            btih = Some(t);
                        }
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
        btv2,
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

    const V2HASH: &str = "0e8f3b8ba7a26a2ed3b0e0e8e0e5e8e0a1b2c3d4e5f60718293a4b5c6d7e8f90";

    fn trunc20(hex: &str) -> String {
        hex[..40].to_ascii_lowercase()
    }

    #[test]
    fn btmh_v2_only_magnet_parses_with_truncated_btih() {
        let m = format!("magnet:?xt=urn:btmh:1220{V2HASH}&dn=v2.iso&tr=udp%3A%2F%2Ft1%2Fann");
        let MagnetParse::Valid(link) = parse(&m) else {
            panic!("btmh 磁力应解析");
        };
        assert_eq!(link.btv2.map(|h| hex_lower(&h)).as_deref(), Some(V2HASH));
        assert_eq!(
            link.btih_hex,
            trunc20(V2HASH),
            "btih = sha256 截断 20B（BEP-52）"
        );
        assert_eq!(link.dn.as_deref(), Some("v2.iso"));
        assert_eq!(link.tr.len(), 1);
    }

    #[test]
    fn btmh_uppercase_hex_normalized() {
        let m = format!("magnet:?xt=urn:btmh:1220{}", V2HASH.to_ascii_uppercase());
        let MagnetParse::Valid(link) = parse(&m) else {
            panic!("大写 btmh 应解析");
        };
        assert_eq!(link.btv2.map(|h| hex_lower(&h)).as_deref(), Some(V2HASH));
    }

    #[test]
    fn btmh_invalid_arms_rejected() {
        assert_eq!(
            parse(&format!("magnet:?xt=urn:btmh:1220{}", &V2HASH[..63])),
            MagnetParse::Invalid,
            "64 hex 不足"
        );
        assert_eq!(
            parse(&format!("magnet:?xt=urn:btmh:1220{}x", &V2HASH[..63])),
            MagnetParse::Invalid,
            "65 位拒绝"
        );
        assert_eq!(
            parse("magnet:?xt=urn:btmh:2200xx"),
            MagnetParse::Invalid,
            "multihash 前缀非 1220"
        );
        assert_eq!(parse("magnet:?dn=x"), MagnetParse::Invalid);
    }

    #[test]
    fn btmh_bare_64hex_prefill() {
        assert_eq!(
            bare_infohash_prefill(V2HASH),
            Some(format!("magnet:?xt=urn:btmh:1220{V2HASH}"))
        );
        assert!(is_bare_64hex(&format!(" {}", V2HASH)));
        assert!(!is_bare_64hex(&V2HASH[..63]));
        assert!(!is_bare_40hex(V2HASH));
    }

    #[test]
    fn hybrid_magnet_first_xt_wins_preserves_v1_join() {
        let m = format!("magnet:?xt=urn:btih:{HASH}&xt=urn:btmh:1220{V2HASH}");
        let MagnetParse::Valid(link) = parse(&m) else {
            panic!("hybrid 磁力应解析");
        };
        assert_eq!(link.btih_hex, HASH, "首个 xt 胜出（D121③ 沿袭）");
        assert_eq!(link.btv2, None, "btih 在前时 btmh 忽略，沿 v1 网格");
        let m2 = format!("magnet:?xt=urn:btmh:1220{V2HASH}&xt=urn:btih:{HASH}");
        let MagnetParse::Valid(link2) = parse(&m2) else {
            panic!("btmh 在前应解析");
        };
        assert_eq!(link2.btv2.map(|h| hex_lower(&h)).as_deref(), Some(V2HASH));
        assert_eq!(link2.btih_hex, trunc20(V2HASH));
    }
}
