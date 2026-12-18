use crate::bencode::{decode_with_info_span, BencodeError, Entry};
use crate::file_storage::FileStorage;
use crate::info_hash::InfoHash;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TorrentFile {
    pub path: String,
    pub length: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TorrentMeta {
    pub info_bytes: Vec<u8>,
    pub infohash: [u8; 20],
    pub name: String,
    pub piece_length: u32,
    pub pieces: Vec<[u8; 20]>,
    pub files: Vec<TorrentFile>,
    pub announce: Option<String>,
    pub announce_list: Vec<String>,
    pub private: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MetaError {
    Bencode(String),
    Malformed(String),
}

impl std::fmt::Display for MetaError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MetaError::Bencode(m) => write!(f, "bencode 解析失败：{m}"),
            MetaError::Malformed(m) => write!(f, "种子元数据无效：{m}"),
        }
    }
}

impl std::error::Error for MetaError {}

impl From<BencodeError> for MetaError {
    fn from(e: BencodeError) -> Self {
        MetaError::Bencode(e.0)
    }
}

impl TorrentMeta {
    pub fn parse(data: &[u8]) -> Result<TorrentMeta, MetaError> {
        let (root, info_span) = decode_with_info_span(data)?;
        let info = root
            .get("info")
            .ok_or_else(|| MetaError::Malformed("缺 info 字典".into()))?;
        let span = info_span.ok_or_else(|| MetaError::Malformed("info 区间定位失败".into()))?;
        let info_bytes = data[span].to_vec();
        let recheck = crate::bencode::decode(&info_bytes)?;
        if recheck != *info {
            return Err(MetaError::Malformed("info 精确字节切片错位".into()));
        }
        TorrentMeta::from_info_dict(&root, &info_bytes)
    }

    pub fn from_info_bytes(info_bytes: &[u8]) -> Result<TorrentMeta, MetaError> {
        let info = crate::bencode::decode(info_bytes)?;
        let mut root = Entry::Dict(Vec::new());
        root.insert("info", info);
        TorrentMeta::from_info_dict(&root, info_bytes)
    }

    fn from_info_dict(root: &Entry, info_bytes: &[u8]) -> Result<TorrentMeta, MetaError> {
        let info = root
            .get("info")
            .ok_or_else(|| MetaError::Malformed("缺 info 字典".into()))?;
        let name = info
            .get("name")
            .and_then(|v| v.as_str_lossy())
            .ok_or_else(|| MetaError::Malformed("info 缺 name".into()))?;
        let piece_length = info
            .get("piece length")
            .and_then(|v| v.as_int())
            .ok_or_else(|| MetaError::Malformed("info 缺 piece length".into()))?;
        let piece_length = u32::try_from(piece_length.max(0))
            .map_err(|_| MetaError::Malformed("piece length 越界".into()))?;
        if piece_length == 0 {
            return Err(MetaError::Malformed("piece length 为零".into()));
        }
        let pieces_bytes = info
            .get("pieces")
            .and_then(|v| v.as_str_bytes())
            .ok_or_else(|| MetaError::Malformed("info 缺 pieces".into()))?;
        if pieces_bytes.is_empty() || pieces_bytes.len() % 20 != 0 {
            return Err(MetaError::Malformed("pieces 哈希表长度非法".into()));
        }
        let pieces: Vec<[u8; 20]> = pieces_bytes
            .chunks_exact(20)
            .map(|c| {
                let mut h = [0u8; 20];
                h.copy_from_slice(c);
                h
            })
            .collect();
        let mut files: Vec<TorrentFile> = Vec::new();
        if let Some(length) = info.get("length").and_then(|v| v.as_int()) {
            if length < 0 {
                return Err(MetaError::Malformed("单文件 length 为负".into()));
            }
            files.push(TorrentFile {
                path: name.clone(),
                length: u64::try_from(length).unwrap_or(0),
            });
        } else {
            let list = info
                .get("files")
                .and_then(|v| v.as_list())
                .ok_or_else(|| MetaError::Malformed("info 缺 length/files".into()))?;
            for item in list {
                let segs = item
                    .get("path")
                    .and_then(|v| v.as_list())
                    .ok_or_else(|| MetaError::Malformed("files 条目缺 path".into()))?;
                let mut rel = String::new();
                for seg in segs {
                    let seg = seg
                        .as_str_lossy()
                        .ok_or_else(|| MetaError::Malformed("path 段非字符串".into()))?;
                    if seg.is_empty() || seg.contains('/') || seg.contains('\\') || seg == ".." {
                        return Err(MetaError::Malformed(format!("path 段非法：{seg}")));
                    }
                    if !rel.is_empty() {
                        rel.push('/');
                    }
                    rel.push_str(&seg);
                }
                let path = format!("{name}/{rel}");
                let length = item
                    .get("length")
                    .and_then(|v| v.as_int())
                    .ok_or_else(|| MetaError::Malformed("files 条目缺 length".into()))?;
                if length < 0 {
                    return Err(MetaError::Malformed("files length 为负".into()));
                }
                files.push(TorrentFile {
                    path,
                    length: u64::try_from(length).unwrap_or(0),
                });
            }
        }
        if files.is_empty() {
            return Err(MetaError::Malformed("文件列表为空".into()));
        }
        let total: u64 = files.iter().map(|f| f.length).sum();
        let expected = total.div_ceil(u64::from(piece_length));
        if u64::try_from(pieces.len()).unwrap_or(u64::MAX) != expected {
            return Err(MetaError::Malformed(format!(
                "pieces 数目 {} 与文件总量期望 {} 不符",
                pieces.len(),
                expected
            )));
        }
        let private = info
            .get("private")
            .and_then(|v| v.as_int())
            .is_some_and(|v| v != 0);
        let mut announce_list: Vec<String> = Vec::new();
        if let Some(list) = root.get("announce-list").and_then(|v| v.as_list()) {
            for tier in list {
                if let Some(urls) = tier.as_list() {
                    for url in urls {
                        if let Some(u) = url.as_str_lossy() {
                            if !u.trim().is_empty() && !announce_list.contains(&u) {
                                announce_list.push(u);
                            }
                        }
                    }
                }
            }
        }
        let announce = root
            .get("announce")
            .and_then(|v| v.as_str_lossy())
            .filter(|u| !u.trim().is_empty());
        if let Some(a) = &announce {
            if !announce_list.contains(a) {
                announce_list.insert(0, a.clone());
            }
        }
        Ok(TorrentMeta {
            infohash: InfoHash::from_info_dict(&info_bytes).0,
            info_bytes: info_bytes.to_vec(),
            name,
            piece_length,
            pieces,
            files,
            announce,
            announce_list,
            private,
        })
    }

    pub fn num_pieces(&self) -> u32 {
        u32::try_from(self.pieces.len()).unwrap_or(u32::MAX)
    }

    pub fn total_size(&self) -> u64 {
        self.files.iter().map(|f| f.length).sum()
    }

    pub fn piece_size(&self, piece: u32) -> u64 {
        if piece + 1 == self.num_pieces() {
            self.total_size() - u64::from(piece) * u64::from(self.piece_length)
        } else {
            u64::from(self.piece_length)
        }
    }

    pub fn storage(&self) -> FileStorage {
        FileStorage::new(
            self.piece_length,
            self.files
                .iter()
                .map(|f| (f.path.clone(), f.length))
                .collect(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn single_file_torrent() -> Vec<u8> {
        use crate::bencode::Entry as E;
        let mut info = E::Dict(Vec::new());
        info.insert("name", E::str("hello.bin"));
        info.insert("piece length", E::int(16384));
        info.insert("length", E::int(32000));
        info.insert("pieces", E::Str(vec![7u8; 40]));
        let mut root = E::Dict(Vec::new());
        root.insert("announce", E::str("http://tracker.example/announce"));
        root.insert("info", info);
        crate::bencode::encode(&root)
    }

    #[test]
    fn parse_single_file_torrent() {
        let meta = TorrentMeta::parse(&single_file_torrent()).unwrap();
        assert_eq!(meta.name, "hello.bin");
        assert_eq!(meta.piece_length, 16384);
        assert_eq!(meta.num_pieces(), 2);
        assert_eq!(meta.files.len(), 1);
        assert_eq!(meta.files[0].length, 32000);
        assert_eq!(meta.piece_size(1), 32000 - 16384);
        assert_eq!(meta.announce_list.len(), 1);
        assert_eq!(meta.infohash, InfoHash::from_info_dict(&meta.info_bytes).0);
    }

    #[test]
    fn interleaved_multifile_layout_keeps_metainfo_order() {
        use crate::bencode::Entry as E;
        let mk_seg = |s: &str| E::Str(s.as_bytes().to_vec());
        let file = |segs: &[&str], len: i64| {
            let mut d = E::Dict(Vec::new());
            let path = segs.iter().map(|s| mk_seg(s)).collect();
            d.insert("path", E::List(path));
            d.insert("length", E::int(len));
            d
        };
        let mut info = E::Dict(Vec::new());
        info.insert("name", E::str("pack"));
        info.insert("piece length", E::int(1024));
        info.insert(
            "files",
            E::List(vec![
                file(&["a", "x.txt"], 600),
                file(&["b", "y.txt"], 800),
                file(&["a", "z.txt"], 700),
            ]),
        );
        info.insert("pieces", E::Str(vec![3u8; 60]));
        let mut root = E::Dict(Vec::new());
        root.insert("info", info);
        let meta = TorrentMeta::parse(&crate::bencode::encode(&root)).unwrap();
        assert_eq!(meta.num_pieces(), 3);
        let fs = meta.storage();
        assert_eq!(
            fs.file_at_offset(700),
            Some(1),
            "metainfo 序交错布局按字节序定位"
        );
        assert_eq!(fs.file_at_offset(1500), Some(2));
    }

    #[test]
    fn rejects_broken_metainfo() {
        use crate::bencode::Entry as E;
        let mut root = E::Dict(Vec::new());
        root.insert("announce", E::str("http://t/announce"));
        crate::bencode::encode(&root);
        assert!(TorrentMeta::parse(b"d8:announce20:http://t/announcee").is_err());
        let bad_pieces = b"d4:infod4:name1:a12:piece lengthi1024e6:lengthi100e6:pieces2:xxee";
        assert!(TorrentMeta::parse(bad_pieces).is_err());
        let mismatch = b"d4:infod4:name1:a12:piece lengthi1024e6:lengthi2000e6:pieces20:aaaaaaaaaaaaaaaaaaaaee";
        assert!(TorrentMeta::parse(mismatch).is_err());
        let unsafe_path = b"d4:infod4:name1:a12:piece lengthi1024e6:lengthi100e5:filesl d4:pathl2:..e6:lengthi100eee6:pieces20:aaaaaaaaaaaaaaaaaaaaee";
        assert!(TorrentMeta::parse(unsafe_path).is_err());
    }

    #[test]
    fn magnet_info_dict_round_trip() {
        let data = single_file_torrent();
        let meta = TorrentMeta::parse(&data).unwrap();
        let from_magnet = TorrentMeta::from_info_bytes(&meta.info_bytes).unwrap();
        assert_eq!(meta.infohash, from_magnet.infohash);
        assert_eq!(meta.files, from_magnet.files);
        assert!(from_magnet.announce.is_none());
    }

    #[test]
    fn private_flag_and_announce_tiers() {
        use crate::bencode::Entry as E;
        let mut info = E::Dict(Vec::new());
        info.insert("name", E::str("p.bin"));
        info.insert("piece length", E::int(1024));
        info.insert("length", E::int(100));
        info.insert("pieces", E::Str(vec![1u8; 20]));
        info.insert("private", E::int(1));
        let mut root = E::Dict(Vec::new());
        root.insert(
            "announce-list",
            E::List(vec![
                E::List(vec![E::str("http://t1/a"), E::str("http://t2/a")]),
                E::List(vec![E::str("udp://t3:1/a")]),
            ]),
        );
        root.insert("info", info);
        let meta = TorrentMeta::parse(&crate::bencode::encode(&root)).unwrap();
        assert!(meta.private);
        assert_eq!(meta.announce_list.len(), 3);
    }
}
