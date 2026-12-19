use std::collections::BTreeMap;

use sha1::{Digest, Sha1};
use sha2::Sha256;

use crate::bencode::{self, BValue};
use crate::error::BtError;
use crate::merkle::MerkleFile;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FileAttrs {
    pub pad: bool,
    pub symlink: bool,
    pub hidden: bool,
    pub executable: bool,
    pub readonly: bool,
}

impl FileAttrs {
    #[must_use]
    pub fn parse(attr: &str) -> FileAttrs {
        let mut out = FileAttrs::default();
        for c in attr.chars() {
            match c {
                'p' => out.pad = true,
                'l' => out.symlink = true,
                'h' => out.hidden = true,
                'x' => out.executable = true,
                'r' => out.readonly = true,
                _ => {}
            }
        }
        out
    }

    #[must_use]
    pub fn encode(self) -> String {
        let mut s = String::new();
        if self.pad {
            s.push('p');
        }
        if self.symlink {
            s.push('l');
        }
        if self.hidden {
            s.push('h');
        }
        if self.executable {
            s.push('x');
        }
        if self.readonly {
            s.push('r');
        }
        s
    }
}

#[derive(Clone, Debug)]
pub struct TorrentFile {
    pub path: String,
    pub length: u64,
    pub attrs: FileAttrs,
    pub symlink_target: Option<String>,
}

impl TorrentFile {
    #[must_use]
    pub fn is_pad_file(&self) -> bool {
        self.attrs.pad || is_pad_path(&self.path)
    }
}

fn parse_attr_of(f: &BValue) -> FileAttrs {
    f.get_str("attr").map(FileAttrs::parse).unwrap_or_default()
}

fn parse_symlink_target(f: &BValue) -> Option<String> {
    let segs = f.get("symlink path").and_then(BValue::as_list)?;
    let mut parts = Vec::with_capacity(segs.len());
    for s in segs {
        parts.push(s.as_str()?.to_string());
    }
    if parts.is_empty() {
        return None;
    }
    Some(parts.join("/"))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MetaVersion {
    V1,
    V2,
    Hybrid,
}

impl MetaVersion {
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            MetaVersion::V1 => "v1",
            MetaVersion::V2 => "v2",
            MetaVersion::Hybrid => "hybrid",
        }
    }
}

#[derive(Clone, Debug)]
pub struct V2TreeFile {
    pub path: String,
    pub length: u64,
    pub root: Option<[u8; 32]>,
    pub attrs: FileAttrs,
    pub symlink_target: Option<String>,
}

impl V2TreeFile {
    #[must_use]
    pub fn is_pad_file(&self) -> bool {
        self.attrs.pad || is_pad_path(&self.path)
    }
}

#[derive(Clone, Debug)]
pub struct V2FileEntry {
    pub path: String,
    pub start: u64,
    pub size: u64,
    pub start_piece: u32,
    pub tree: MerkleFile,
}

#[derive(Clone, Debug, Default)]
pub struct V2Verify {
    pub piece_len: u32,
    pub files: Vec<V2FileEntry>,
}

impl V2Verify {
    pub fn new(
        files: &[V2TreeFile],
        layers: &BTreeMap<[u8; 32], Vec<u8>>,
        piece_len: u32,
    ) -> Result<V2Verify, BtError> {
        let mut entries = Vec::new();
        let mut acc = 0u64;
        for tf in files {
            if tf.length == 0 || tf.is_pad_file() {
                continue;
            }
            let start = acc;
            acc = (start + tf.length).div_ceil(u64::from(piece_len)) * u64::from(piece_len);
            let Some(root) = tf.root else {
                return Err(BtError::Meta(format!("v2 文件 {} 缺 pieces root", tf.path)));
            };
            let layer_bytes = match layers.get(&root) {
                Some(b) => b.clone(),
                None if tf.length <= u64::from(piece_len) => root.to_vec(),
                None => {
                    return Err(BtError::Meta(format!(
                        "piece layers 缺文件 {} 根对应条目",
                        tf.path
                    )))
                }
            };
            let tree = MerkleFile::from_parts(root, &layer_bytes, tf.length, piece_len)?;
            entries.push(V2FileEntry {
                path: tf.path.clone(),
                start,
                size: tf.length,
                start_piece: (start / u64::from(piece_len)) as u32,
                tree,
            });
        }
        Ok(V2Verify {
            piece_len,
            files: entries,
        })
    }

    pub fn verify_piece(&self, piece: u32, buf: &[u8], stream_piece: bool) -> bool {
        let pl = u64::from(self.piece_len);
        for f in &self.files {
            let end_piece = f.start_piece + f.size.div_ceil(pl) as u32;
            if piece < f.start_piece || piece >= end_piece {
                continue;
            }
            let p_start = u64::from(piece) * pl;
            let overlap_lo = p_start.max(f.start);
            let overlap_hi = (p_start + pl).min(f.start + f.size);
            if overlap_lo >= overlap_hi {
                return false;
            }
            if stream_piece {
                let off = (overlap_lo - p_start) as usize;
                let end = off + (overlap_hi - overlap_lo) as usize;
                if buf.len() < end {
                    return false;
                }
                return f.tree.verify_piece(piece - f.start_piece, &buf[off..end]);
            }
            if buf.len() != (overlap_hi - overlap_lo) as usize {
                return false;
            }
            return f.tree.verify_piece(piece - f.start_piece, buf);
        }
        false
    }

    #[must_use]
    pub fn file_starts(&self) -> Vec<u64> {
        self.files.iter().map(|f| f.start).collect()
    }
}

#[derive(Clone, Debug)]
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
    pub meta_version: MetaVersion,
    pub infohash_v2: Option<[u8; 32]>,
    pub v2_tree_files: Vec<V2TreeFile>,
    pub v2_files: Vec<TorrentFile>,
    pub piece_layers: BTreeMap<[u8; 32], Vec<u8>>,
    pub v2_verify: Option<V2Verify>,
}

const PAD_DIR_SEG: &str = ".pad";

#[must_use]
pub fn is_pad_path(path: &str) -> bool {
    path.split('/').any(|seg| seg == PAD_DIR_SEG)
}

fn parse_meta_version(info: &BValue) -> Result<MetaVersion, BtError> {
    match info.get_int("meta version") {
        None => Ok(MetaVersion::V1),
        Some(2) => Ok(MetaVersion::V2),
        Some(other) => Err(BtError::Meta(format!(
            "meta version {other} 超出支持范围（仅支持 2）"
        ))),
    }
}

fn sha256_32(data: &[u8]) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(data);
    h.finalize().into()
}

fn walk_file_tree(
    dict: &BValue,
    prefix: &[String],
    name: &str,
    root_single_file: bool,
    out: &mut Vec<V2TreeFile>,
) -> Result<(), BtError> {
    let BValue::Dict(entries) = dict else {
        return Err(BtError::Meta("file tree 结构非法".into()));
    };
    let self_file = entries.get(&Vec::new());
    if self_file.is_some() && entries.len() > 1 {
        return Err(BtError::Meta("file tree 文件条目必须无同级键".into()));
    }
    if let Some(f) = self_file {
        let length = f
            .get_int("length")
            .filter(|v| *v >= 0)
            .ok_or_else(|| BtError::Meta("file tree 条目缺合法 length".into()))?;
        let root = f
            .get("pieces root")
            .and_then(BValue::as_bytes)
            .filter(|b| b.len() == 32)
            .map(|b| {
                let mut h = [0u8; 32];
                h.copy_from_slice(b);
                h
            });
        let path = if root_single_file {
            name.to_string()
        } else {
            let mut parts = vec![name.to_string()];
            parts.extend(prefix.iter().cloned());
            parts.join("/")
        };
        out.push(V2TreeFile {
            path,
            length: length as u64,
            root,
            attrs: parse_attr_of(f),
            symlink_target: parse_symlink_target(f),
        });
        return Ok(());
    }
    for (k, v) in entries {
        let seg = std::str::from_utf8(k)
            .map_err(|_| BtError::Meta("file tree 键非 UTF-8".into()))?
            .to_string();
        let mut next = prefix.to_vec();
        next.push(seg);
        walk_file_tree(v, &next, name, root_single_file, out)?;
    }
    Ok(())
}

fn parse_file_tree(info: &BValue, name: &str) -> Result<Vec<V2TreeFile>, BtError> {
    let tree = info
        .get("file tree")
        .ok_or_else(|| BtError::Meta("v2 info 缺 file tree".into()))?;
    let BValue::Dict(entries) = tree else {
        return Err(BtError::Meta("file tree 结构非法".into()));
    };
    let root_single_file =
        entries.len() == 1 && entries.values().next().is_some_and(|v| v.get("").is_some());
    let mut out = Vec::new();
    walk_file_tree(tree, &[], name, root_single_file, &mut out)?;
    if out.is_empty() {
        return Err(BtError::Meta("file tree 为空".into()));
    }
    Ok(out)
}

fn parse_piece_layers(root: &BValue) -> Result<BTreeMap<[u8; 32], Vec<u8>>, BtError> {
    let mut out = BTreeMap::new();
    let Some(BValue::Dict(entries)) = root.get("piece layers") else {
        return Ok(out);
    };
    for (k, v) in entries {
        if k.len() != 32 {
            return Err(BtError::Meta("piece layers 键非 32 字节根".into()));
        }
        let mut key = [0u8; 32];
        key.copy_from_slice(k);
        let bytes = v
            .as_bytes()
            .ok_or_else(|| BtError::Meta("piece layers 值非字节串".into()))?;
        if bytes.is_empty() || bytes.len() % 32 != 0 {
            return Err(BtError::Meta("piece layers 值长度非 32 的倍数".into()));
        }
        out.insert(key, bytes.to_vec());
    }
    Ok(out)
}

struct MetaCore {
    name: String,
    piece_length: u32,
    pieces: Vec<[u8; 20]>,
    files: Vec<TorrentFile>,
    private: bool,
    meta_version: MetaVersion,
    v2_tree_files: Vec<V2TreeFile>,
    v2_files: Vec<TorrentFile>,
    piece_layers: BTreeMap<[u8; 32], Vec<u8>>,
    v2_verify: Option<V2Verify>,
}

fn validate_v2_piece_length(piece_length: u32, version: MetaVersion) -> Result<(), BtError> {
    if version == MetaVersion::V1 {
        return Ok(());
    }
    if !piece_length.is_power_of_two() || piece_length < crate::merkle::V2_BLOCK_LEN {
        return Err(BtError::Meta(
            "v2 piece length 必须为 16KiB 及以上的 2 的幂".into(),
        ));
    }
    Ok(())
}

fn build_meta_core(root: &BValue, info: &BValue, strict_layers: bool) -> Result<MetaCore, BtError> {
    let meta_version = parse_meta_version(info)?;

    let name = info
        .get_str("name")
        .ok_or_else(|| BtError::Meta("info 缺 name".into()))?
        .to_string();

    let piece_length = info
        .get_int("piece length")
        .filter(|v| *v > 0)
        .ok_or_else(|| BtError::Meta("info 缺合法 piece length".into()))?;
    let piece_length =
        u32::try_from(piece_length).map_err(|_| BtError::Meta("piece length 越界".into()))?;
    validate_v2_piece_length(piece_length, meta_version)?;

    let pieces_raw = info.get("pieces").and_then(BValue::as_bytes);
    let pieces: Vec<[u8; 20]> = match pieces_raw {
        None if meta_version == MetaVersion::V1 => {
            return Err(BtError::Meta("info 缺 pieces".into()));
        }
        None => Vec::new(),
        Some(raw) => {
            if raw.is_empty() || raw.len() % 20 != 0 {
                return Err(BtError::Meta("pieces 长度非 20 的倍数".into()));
            }
            raw.as_chunks::<20>()
                .0
                .iter()
                .map(|c| {
                    let mut h = [0u8; 20];
                    h.copy_from_slice(c);
                    h
                })
                .collect()
        }
    };

    let (files, meta_version) = if let Some(len) = info.get_int("length") {
        if len < 0 {
            return Err(BtError::Meta("单文件 length 为负".into()));
        }
        (
            vec![TorrentFile {
                path: name.clone(),
                length: len as u64,
                attrs: parse_attr_of(info),
                symlink_target: parse_symlink_target(info),
            }],
            if meta_version == MetaVersion::V2 {
                MetaVersion::Hybrid
            } else {
                meta_version
            },
        )
    } else if let Some(fl) = info.get("files").and_then(BValue::as_list) {
        let mut out = Vec::with_capacity(fl.len());
        for f in fl {
            let length = f
                .get_int("length")
                .filter(|v| *v >= 0)
                .ok_or_else(|| BtError::Meta("files 条目缺 length".into()))?;
            let segs = f
                .get("path")
                .and_then(BValue::as_list)
                .ok_or_else(|| BtError::Meta("files 条目缺 path".into()))?;
            let mut parts = vec![name.clone()];
            for s in segs {
                parts.push(
                    s.as_str()
                        .ok_or_else(|| BtError::Meta("path 段非字节串".into()))?
                        .to_string(),
                );
            }
            out.push(TorrentFile {
                path: parts.join("/"),
                length: length as u64,
                attrs: parse_attr_of(f),
                symlink_target: parse_symlink_target(f),
            });
        }
        if out.is_empty() {
            return Err(BtError::Meta("files 为空".into()));
        }
        (
            out,
            if meta_version == MetaVersion::V2 {
                MetaVersion::Hybrid
            } else {
                meta_version
            },
        )
    } else if meta_version == MetaVersion::V2 {
        (Vec::new(), meta_version)
    } else {
        return Err(BtError::Meta("info 缺 length/files".into()));
    };

    let piece_layers = if meta_version == MetaVersion::V1 {
        BTreeMap::new()
    } else {
        parse_piece_layers(root)?
    };

    let v2_tree_files = if meta_version == MetaVersion::V1 {
        Vec::new()
    } else {
        parse_file_tree(info, &name)?
    };

    let v2_files: Vec<TorrentFile> = v2_tree_files
        .iter()
        .map(|tf| TorrentFile {
            path: tf.path.clone(),
            length: tf.length,
            attrs: tf.attrs,
            symlink_target: tf.symlink_target.clone(),
        })
        .collect();

    let files = if files.is_empty() && meta_version == MetaVersion::V2 {
        v2_files.clone()
    } else {
        files
    };

    let v2_verify = match meta_version {
        MetaVersion::V1 => None,
        _ => {
            let synthesizable = v2_tree_files
                .iter()
                .all(|tf| tf.length <= u64::from(piece_length) || tf.is_pad_file());
            if !strict_layers && piece_layers.is_empty() && !synthesizable {
                None
            } else {
                Some(V2Verify::new(&v2_tree_files, &piece_layers, piece_length)?)
            }
        }
    };

    if meta_version == MetaVersion::Hybrid {
        let v1_non_pad: Vec<u64> = files
            .iter()
            .filter(|f| !f.is_pad_file())
            .map(|f| f.length)
            .collect();
        let v2_sizes: Vec<u64> = v2_files
            .iter()
            .filter(|f| !f.is_pad_file())
            .map(|f| f.length)
            .collect();
        if v1_non_pad != v2_sizes {
            return Err(BtError::Meta("hybrid 种子 v1/v2 文件大小序列不一致".into()));
        }
    }

    Ok(MetaCore {
        name,
        piece_length,
        pieces,
        files,
        private: info.get_int("private").is_some_and(|v| v == 1),
        meta_version,
        v2_tree_files,
        v2_files,
        piece_layers,
        v2_verify,
    })
}

impl TorrentMeta {
    pub fn parse(data: &[u8]) -> Result<TorrentMeta, BtError> {
        let (root, info_span) = bencode::decode_with_info_span(data)?;
        let info = root
            .get("info")
            .ok_or_else(|| BtError::Meta("缺 info 字典".into()))?;

        let info_bytes = match &info_span {
            Some(span) => data[span.clone()].to_vec(),
            None => return Err(BtError::Meta("info 区间定位失败".into())),
        };
        let recheck = bencode::decode_all(&info_bytes)?;
        if &recheck != info {
            return Err(BtError::Meta("info 精确字节切片错位".into()));
        }

        let mut hasher = Sha1::new();
        hasher.update(&info_bytes);
        let infohash: [u8; 20] = hasher.finalize().into();

        let core = build_meta_core(&root, info, true)?;
        let infohash_v2 = match core.meta_version {
            MetaVersion::V1 => None,
            _ => Some(sha256_32(&info_bytes)),
        };
        let infohash = match core.meta_version {
            MetaVersion::V1 | MetaVersion::Hybrid => infohash,
            MetaVersion::V2 => {
                let mut h = [0u8; 20];
                h.copy_from_slice(&infohash_v2.unwrap()[..20]);
                h
            }
        };

        let announce = root.get_str("announce").map(str::to_string);
        let mut announce_list = Vec::new();
        if let Some(tiers) = root.get("announce-list").and_then(BValue::as_list) {
            for tier in tiers {
                if let Some(urls) = tier.as_list() {
                    for u in urls {
                        if let Some(s) = u.as_str() {
                            announce_list.push(s.to_string());
                        }
                    }
                }
            }
        }

        Ok(TorrentMeta {
            info_bytes,
            infohash,
            name: core.name,
            piece_length: core.piece_length,
            pieces: core.pieces,
            files: core.files,
            announce,
            announce_list,
            private: core.private,
            meta_version: core.meta_version,
            infohash_v2,
            v2_tree_files: core.v2_tree_files,
            v2_files: core.v2_files,
            piece_layers: core.piece_layers,
            v2_verify: core.v2_verify,
        })
    }

    pub fn from_info_bytes(info_bytes: &[u8]) -> Result<TorrentMeta, BtError> {
        let info = bencode::decode_all(info_bytes)?;
        let mut hasher = Sha1::new();
        hasher.update(info_bytes);
        let infohash: [u8; 20] = hasher.finalize().into();

        let core = build_meta_core(&BValue::Dict(BTreeMap::new()), &info, false)?;
        let infohash_v2 = match core.meta_version {
            MetaVersion::V1 => None,
            _ => Some(sha256_32(info_bytes)),
        };
        let infohash = match core.meta_version {
            MetaVersion::V1 | MetaVersion::Hybrid => infohash,
            MetaVersion::V2 => {
                let mut h = [0u8; 20];
                h.copy_from_slice(&infohash_v2.unwrap()[..20]);
                h
            }
        };

        Ok(TorrentMeta {
            info_bytes: info_bytes.to_vec(),
            infohash,
            name: core.name,
            piece_length: core.piece_length,
            pieces: core.pieces,
            files: core.files,
            announce: None,
            announce_list: Vec::new(),
            private: core.private,
            meta_version: core.meta_version,
            infohash_v2,
            v2_tree_files: core.v2_tree_files,
            v2_files: core.v2_files,
            piece_layers: core.piece_layers,
            v2_verify: core.v2_verify,
        })
    }

    /// 重启侧 piece 层恢复（libtorrent fastresume 保存 merkle 树同源）：
    /// 把 sidecar/restored 层写入 meta 并按需重建 v2 校验器；根不匹配或层
    /// 校验失败返回 false（恢复失败走原 hash fetch 路径）。
    pub fn restore_piece_layers(
        &mut self,
        layers: &std::collections::BTreeMap<[u8; 32], Vec<u8>>,
    ) -> bool {
        if self.meta_version == MetaVersion::V1 || layers.is_empty() {
            return false;
        }
        let known: std::collections::HashSet<[u8; 32]> =
            self.v2_tree_files.iter().filter_map(|tf| tf.root).collect();
        let mut restored = self.piece_layers.clone();
        for (root, layer) in layers {
            if known.contains(root) {
                restored.insert(*root, layer.clone());
            }
        }
        if restored == self.piece_layers {
            return false;
        }
        match V2Verify::new(&self.v2_tree_files, &restored, self.piece_length) {
            Ok(v) => {
                self.piece_layers = restored;
                self.v2_verify = Some(v);
                true
            }
            Err(_) => false,
        }
    }

    #[must_use]
    pub fn verify_piece(&self, piece: u32, buf: &[u8]) -> bool {
        match self.meta_version {
            MetaVersion::V1 => self.verify_piece_v1(piece, buf),
            MetaVersion::V2 => self
                .v2_verify
                .as_ref()
                .is_some_and(|v| v.verify_piece(piece, buf, false)),
            MetaVersion::Hybrid => {
                self.verify_piece_v1(piece, buf)
                    && self
                        .v2_verify
                        .as_ref()
                        .is_some_and(|v| v.verify_piece(piece, buf, true))
            }
        }
    }

    fn verify_piece_v1(&self, piece: u32, buf: &[u8]) -> bool {
        self.pieces.get(piece as usize).is_some_and(|expect| {
            let mut h = Sha1::new();
            h.update(buf);
            h.finalize().as_slice() == expect
        })
    }

    /// pad-only piece 校验（BEP-47：padding 内容恒为零）：v1 层 SHA-1 对全零
    /// 缓冲；hybrid 的 v2 层不含 pad 叶（树跳过），v2 侧无义务。v2-only 无
    /// v1 pieces 恒 false（pad-only piece 在 v2 层不可校验，不预填）。
    #[must_use]
    pub fn verify_zero_piece(&self, piece: u32) -> bool {
        match self.meta_version {
            MetaVersion::V1 | MetaVersion::Hybrid => {
                let pl = u64::from(self.piece_length);
                let total: u64 = self.files.iter().map(|f| f.length).sum();
                let start = u64::from(piece) * pl;
                let len = (total - start).min(pl) as usize;
                self.verify_piece_v1(piece, &vec![0u8; len])
            }
            MetaVersion::V2 => false,
        }
    }

    #[cfg(test)]
    #[must_use]
    pub fn total_len(&self) -> u64 {
        self.files.iter().map(|f| f.length).sum()
    }

    #[cfg(test)]
    #[must_use]
    pub fn num_pieces(&self) -> u32 {
        let total = self.total_len();
        let pl = u64::from(self.piece_length);
        total.div_ceil(pl).max(1) as u32
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bencode::encode;

    fn mini_single_torrent() -> Vec<u8> {
        let data = b"0123456789";
        let mut pieces = Vec::new();
        for chunk in data.chunks(4) {
            let mut h = Sha1::new();
            h.update(chunk);
            pieces.extend_from_slice(&h.finalize());
        }
        let mut out = Vec::new();
        out.extend_from_slice(b"d8:announce4:urls");
        out.extend_from_slice(
            format!(
                "4:infod6:lengthi10e4:name4:aaab12:piece lengthi4e6:pieces{}:",
                pieces.len()
            )
            .as_bytes(),
        );
        out.extend_from_slice(&pieces);
        out.push(b'e');
        out.push(b'e');
        out
    }

    #[test]
    fn parse_single_file() {
        let bytes = mini_single_torrent();
        let m = TorrentMeta::parse(&bytes).unwrap();
        assert_eq!(m.name, "aaab");
        assert_eq!(m.piece_length, 4);
        assert_eq!(m.files.len(), 1);
        assert_eq!(m.files[0].path, "aaab");
        assert_eq!(m.files[0].length, 10);
        assert_eq!(m.num_pieces(), 3);
        assert_eq!(m.announce.as_deref(), Some("urls"));
        assert_eq!(m.pieces.len(), 3);
        assert_eq!(m.meta_version, MetaVersion::V1);
        assert!(m.infohash_v2.is_none());
        assert!(m.v2_verify.is_none());
    }

    #[test]
    fn parse_multi_file() {
        let pieces = [0u8; 20];
        let mut buf = Vec::new();
        buf.extend_from_slice(b"d4:infod5:filesl");
        buf.extend_from_slice(b"d6:lengthi5e4:pathl3:sub5:a.txtee");
        buf.extend_from_slice(b"d6:lengthi7e4:pathl5:b.binee");
        buf.extend_from_slice(b"e4:name3:tor12:piece lengthi16384e6:pieces20:");
        buf.extend_from_slice(&pieces);
        buf.push(b'e');
        buf.push(b'e');
        let m = TorrentMeta::parse(&buf).unwrap();
        assert_eq!(m.name, "tor");
        assert_eq!(m.files.len(), 2);
        assert_eq!(m.files[0].path, "tor/sub/a.txt");
        assert_eq!(m.files[0].length, 5);
        assert_eq!(m.files[1].path, "tor/b.bin");
        assert_eq!(m.total_len(), 12);
        assert_eq!(m.num_pieces(), 1);
    }

    #[test]
    fn hardening_zero_length_single_file_accepted() {
        let pieces = [0u8; 20];
        let mut buf = Vec::new();
        buf.extend_from_slice(b"d4:infod6:lengthi0e4:name1:a12:piece lengthi16384e6:pieces20:");
        buf.extend_from_slice(&pieces);
        buf.push(b'e');
        buf.push(b'e');
        let m = TorrentMeta::parse(&buf).expect("单文件 length=0 是合法种子，必须解析成功");
        assert_eq!(m.files.len(), 1);
        assert_eq!(m.files[0].path, "a");
        assert_eq!(m.files[0].length, 0);
        assert_eq!(m.total_len(), 0);
        assert_eq!(m.num_pieces(), 1);
    }

    #[test]
    fn announce_list_flattened() {
        let mut buf = mini_single_torrent();
        buf.splice(17..17, b"13:announce-listll3:tr1el3:tr2ee".iter().copied());
        let m = TorrentMeta::parse(&buf).unwrap();
        assert_eq!(m.announce_list, vec!["tr1", "tr2"]);
    }

    #[test]
    fn invalid_inputs_rejected() {
        assert!(TorrentMeta::parse(b"garbage").is_err());
        assert!(TorrentMeta::parse(b"de").is_err());
        assert!(
            TorrentMeta::parse(b"d4:infod6:lengthi1e4:name1:a12:piece lengthi16384ee").is_err()
        );
        let mut h = Sha1::new();
        h.update(b"x");
        let pieces = h.finalize();
        let mut buf = Vec::new();
        buf.extend_from_slice(b"d4:infod6:lengthi1e12:piece lengthi16384e6:pieces20:");
        buf.extend_from_slice(&pieces);
        buf.extend_from_slice(b"ee");
        assert!(TorrentMeta::parse(&buf).is_err());
        let mut buf2 = Vec::new();
        buf2.extend_from_slice(
            b"d4:infod6:lengthi1e4:name1:a12:piece lengthi16384e6:pieces3:abcee",
        );
        assert!(TorrentMeta::parse(&buf2).is_err());
    }

    #[test]
    fn info_bytes_round_trip_to_infohash() {
        let bytes = mini_single_torrent();
        let m = TorrentMeta::parse(&bytes).unwrap();
        assert!(bencode::decode_all(&m.info_bytes).is_ok());
        let mut h = Sha1::new();
        h.update(&m.info_bytes);
        assert_eq!(h.finalize().as_slice(), &m.infohash);
    }

    fn dict(pairs: &[(&str, BValue)]) -> BValue {
        BValue::Dict(
            pairs
                .iter()
                .map(|(k, v)| (k.as_bytes().to_vec(), v.clone()))
                .collect(),
        )
    }

    fn meta_err(data: &[u8]) -> String {
        match TorrentMeta::parse(data) {
            Err(BtError::Meta(m)) => m,
            other => panic!("期望 Meta 错误臂，实际: {other:?}"),
        }
    }

    #[test]
    fn parse_error_arms_are_reachable() {
        let pieces = BValue::Bytes(vec![0u8; 20]);

        assert_eq!(
            meta_err(&encode(&dict(&[(
                "info",
                dict(&[
                    ("length", BValue::Int(1)),
                    ("piece length", BValue::Int(16384)),
                    ("pieces", pieces.clone()),
                ]),
            )]))),
            "info 缺 name"
        );

        assert_eq!(
            meta_err(&encode(&dict(&[(
                "info",
                dict(&[
                    ("name", BValue::Bytes(b"a".to_vec())),
                    ("length", BValue::Int(1)),
                    ("piece length", BValue::Int(0)),
                ]),
            )]))),
            "info 缺合法 piece length"
        );

        assert_eq!(
            meta_err(&encode(&dict(&[(
                "info",
                dict(&[
                    ("name", BValue::Bytes(b"a".to_vec())),
                    ("piece length", BValue::Int(16384)),
                ]),
            )]))),
            "info 缺 pieces"
        );

        assert_eq!(
            meta_err(&encode(&dict(&[(
                "info",
                dict(&[
                    ("name", BValue::Bytes(b"a".to_vec())),
                    ("piece length", BValue::Int(16384)),
                    ("pieces", pieces.clone()),
                    ("length", BValue::Int(-1)),
                ]),
            )]))),
            "单文件 length 为负"
        );

        assert_eq!(
            meta_err(&encode(&dict(&[(
                "info",
                dict(&[
                    ("name", BValue::Bytes(b"a".to_vec())),
                    ("piece length", BValue::Int(16384)),
                    ("pieces", pieces.clone()),
                ]),
            )]))),
            "info 缺 length/files"
        );

        assert_eq!(
            meta_err(&encode(&dict(&[(
                "info",
                dict(&[
                    ("name", BValue::Bytes(b"a".to_vec())),
                    ("piece length", BValue::Int(16384)),
                    ("pieces", pieces.clone()),
                    (
                        "files",
                        BValue::List(vec![dict(&[(
                            "path",
                            BValue::List(vec![BValue::Bytes(b"a".to_vec())]),
                        )])]),
                    ),
                ]),
            )]))),
            "files 条目缺 length"
        );

        assert_eq!(
            meta_err(&encode(&dict(&[(
                "info",
                dict(&[
                    ("name", BValue::Bytes(b"a".to_vec())),
                    ("piece length", BValue::Int(16384)),
                    ("pieces", pieces.clone()),
                    (
                        "files",
                        BValue::List(vec![dict(&[("length", BValue::Int(1))])])
                    ),
                ]),
            )]))),
            "files 条目缺 path"
        );

        assert_eq!(
            meta_err(&encode(&dict(&[(
                "info",
                dict(&[
                    ("name", BValue::Bytes(b"a".to_vec())),
                    ("piece length", BValue::Int(16384)),
                    ("pieces", pieces.clone()),
                    (
                        "files",
                        BValue::List(vec![dict(&[
                            ("length", BValue::Int(1)),
                            ("path", BValue::List(vec![BValue::Int(1)])),
                        ])]),
                    ),
                ]),
            )]))),
            "path 段非字节串"
        );

        assert_eq!(
            meta_err(&encode(&dict(&[(
                "info",
                dict(&[
                    ("name", BValue::Bytes(b"a".to_vec())),
                    ("piece length", BValue::Int(16384)),
                    ("pieces", pieces),
                    ("files", BValue::List(vec![])),
                ]),
            )]))),
            "files 为空"
        );
    }

    #[test]
    fn parse_accepts_announce_list_tiers_of_any_shape() {
        let ok = TorrentMeta::parse(&encode(&dict(&[
            ("announce", BValue::Bytes(b"http://t/announce".to_vec())),
            (
                "announce-list",
                BValue::List(vec![
                    BValue::List(vec![BValue::Bytes(b"http://t/1".to_vec())]),
                    BValue::List(vec![BValue::Int(1)]),
                    BValue::Int(2),
                ]),
            ),
            (
                "info",
                dict(&[
                    ("name", BValue::Bytes(b"a".to_vec())),
                    ("piece length", BValue::Int(16384)),
                    ("pieces", BValue::Bytes(vec![0u8; 20])),
                    ("length", BValue::Int(1)),
                ]),
            ),
        ])))
        .unwrap();
        assert_eq!(ok.announce.as_deref(), Some("http://t/announce"));
        assert_eq!(ok.announce_list, vec!["http://t/1".to_string()]);
    }

    fn v2_file_leaf(length: u64, root: Option<&[u8; 32]>) -> BValue {
        let mut inner = vec![("length".to_string(), BValue::Int(length as i64))];
        if let Some(r) = root {
            inner.push(("pieces root".to_string(), BValue::Bytes(r.to_vec())));
        }
        let file = BValue::Dict(
            inner
                .into_iter()
                .map(|(k, v)| (k.into_bytes(), v))
                .collect(),
        );
        BValue::Dict(vec![(Vec::new(), file)].into_iter().collect())
    }

    struct V2Fixture {
        bytes: Vec<u8>,
        file_data: Vec<u8>,
        piece_len: u32,
    }

    fn v2_single_file_torrent(file_len: usize, piece_len: u32, seed: u8) -> V2Fixture {
        use crate::merkle::build_layer;
        let file_data: Vec<u8> = (0..file_len)
            .map(|i| (i as u8).wrapping_add(seed))
            .collect();
        let (root, layer_bytes) = build_layer(&file_data, piece_len);
        let mut layers = BTreeMap::new();
        layers.insert(root, layer_bytes);
        let layers_bv = BValue::Dict(
            layers
                .iter()
                .map(|(k, v)| (k.to_vec(), BValue::Bytes(v.clone())))
                .collect(),
        );
        let info = dict(&[
            ("name", BValue::Bytes(b"v2file".to_vec())),
            ("piece length", BValue::Int(i64::from(piece_len))),
            ("meta version", BValue::Int(2)),
            (
                "file tree",
                dict(&[("v2file", v2_file_leaf(file_len as u64, Some(&root)))]),
            ),
        ]);
        let full = bencode_dict_from_parts(&[
            (b"piece layers".to_vec(), layers_bv),
            (b"info".to_vec(), info),
        ]);
        V2Fixture {
            bytes: full,
            file_data,
            piece_len,
        }
    }

    fn bencode_dict_from_parts(pairs: &[(Vec<u8>, BValue)]) -> Vec<u8> {
        let sorted: std::collections::BTreeMap<Vec<u8>, BValue> = pairs.iter().cloned().collect();
        encode(&BValue::Dict(sorted))
    }

    #[test]
    fn v2_only_single_file_parses_and_verifies() {
        let fx = v2_single_file_torrent(50000, 16384, 1);
        let m = TorrentMeta::parse(&fx.bytes).unwrap();
        assert_eq!(m.meta_version, MetaVersion::V2);
        assert!(m.infohash_v2.is_some());
        assert_eq!(m.pieces, Vec::<[u8; 20]>::new(), "v2-only 无 v1 pieces");
        assert_eq!(m.files.len(), 1);
        assert_eq!(m.files[0].path, "v2file", "单文件 v2 path = name");
        assert_eq!(m.files[0].length, 50000);
        let v = m.v2_verify.as_ref().unwrap();
        for (p, chunk) in fx.file_data.chunks(fx.piece_len as usize).enumerate() {
            assert!(v.verify_piece(p as u32, chunk, false));
        }
        let mut bad = fx.file_data.clone();
        bad[100] ^= 1;
        assert!(!v.verify_piece(0, &bad[0..16384], false));
        assert!(m.verify_piece(0, &fx.file_data[0..16384]));
        assert!(!m.verify_piece(0, &bad[0..16384]));
    }

    #[test]
    fn v2_multi_file_piece_aligned_paths_name_prefixed() {
        use crate::merkle::build_layer;
        let d1: Vec<u8> = (0..40000).map(|i| i as u8).collect();
        let d2: Vec<u8> = (0..300).map(|i| i as u8).collect();
        let (r1, l1) = build_layer(&d1, 16384);
        let (r2, l2) = build_layer(&d2, 16384);
        let mut layers = BTreeMap::new();
        layers.insert(r1, l1);
        layers.insert(r2, l2);
        let layers_bv = BValue::Dict(
            layers
                .iter()
                .map(|(k, v)| (k.to_vec(), BValue::Bytes(v.clone())))
                .collect(),
        );
        let tree = dict(&[
            ("a", dict(&[("1.bin", v2_file_leaf(40000, Some(&r1)))])),
            ("b.bin", v2_file_leaf(300, Some(&r2))),
        ]);
        let info = dict(&[
            ("name", BValue::Bytes(b"mft".to_vec())),
            ("piece length", BValue::Int(16384)),
            ("meta version", BValue::Int(2)),
            ("file tree", tree),
        ]);
        let bytes = bencode_dict_from_parts(&[
            (b"piece layers".to_vec(), layers_bv),
            (b"info".to_vec(), info),
        ]);
        let m = TorrentMeta::parse(&bytes).unwrap();
        assert_eq!(m.v2_files.len(), 2);
        assert_eq!(
            m.v2_files[0].path, "mft/a/1.bin",
            "树序（a/1.bin 先于 b.bin）"
        );
        assert_eq!(m.v2_files[1].path, "mft/b.bin");
        let v = m.v2_verify.as_ref().unwrap();
        assert_eq!(v.files[0].start, 0);
        assert_eq!(
            v.files[1].start,
            40000usize.div_ceil(16384) as u64 * 16384,
            "b.bin 对齐到下一 piece 边界"
        );
        assert_eq!(v.files[0].start_piece, 0);
        assert_eq!(v.files[1].start_piece, 3);
        assert!(v.verify_piece(0, &d1[0..16384], false));
        assert!(v.verify_piece(2, &d1[2 * 16384..], false));
        assert!(v.verify_piece(3, &d2, false));
        assert!(!v.verify_piece(4, &d2, false), "越界 piece 拒绝");
    }

    #[test]
    fn v2_single_piece_file_without_layer_entry_parses() {
        use crate::merkle::build_layer;
        let d: Vec<u8> = (0..100).map(|i| i as u8).collect();
        let (root, _) = build_layer(&d, 16384);
        let info = dict(&[
            ("name", BValue::Bytes(b"tiny".to_vec())),
            ("piece length", BValue::Int(16384)),
            ("meta version", BValue::Int(2)),
            (
                "file tree",
                dict(&[("tiny", v2_file_leaf(100, Some(&root)))]),
            ),
        ]);
        let bytes = bencode_dict_from_parts(&[(b"info".to_vec(), info)]);
        let m = TorrentMeta::parse(&bytes).expect("BEP-52：单 piece 文件无需 piece layers 条目");
        let v = m.v2_verify.as_ref().expect("根在场即建 verify");
        assert!(v.verify_piece(0, &d, false));
        let mut bad = d.clone();
        bad[3] ^= 1;
        assert!(!v.verify_piece(0, &bad, false));
        assert!(TorrentMeta::from_info_bytes(&info_bytes_of(&bytes))
            .unwrap()
            .v2_verify
            .is_some());
    }

    fn info_bytes_of(bytes: &[u8]) -> Vec<u8> {
        let (_, span) = crate::bencode::decode_with_info_span(bytes).unwrap();
        bytes[span.unwrap()].to_vec()
    }

    #[test]
    fn v2_multi_piece_file_without_layer_entry_rejected() {
        use crate::merkle::build_layer;
        let d: Vec<u8> = (0..50000).map(|i| i as u8).collect();
        let (root, _) = build_layer(&d, 16384);
        let info = dict(&[
            ("name", BValue::Bytes(b"big".to_vec())),
            ("piece length", BValue::Int(16384)),
            ("meta version", BValue::Int(2)),
            (
                "file tree",
                dict(&[("big", v2_file_leaf(50000, Some(&root)))]),
            ),
        ]);
        let bytes = bencode_dict_from_parts(&[(b"info".to_vec(), info)]);
        assert!(
            TorrentMeta::parse(&bytes).is_err(),
            "多 piece 文件缺层条目必须拒绝"
        );
    }

    #[test]
    fn v2_only_infohash_is_truncated_sha256() {
        let fx = v2_single_file_torrent(50000, 16384, 10);
        let m = TorrentMeta::parse(&fx.bytes).unwrap();
        let full = sha256_32(&m.info_bytes);
        assert_eq!(m.infohash_v2, Some(full));
        assert_eq!(
            &m.infohash[..],
            &full[..20],
            "v2-only 标识 = sha256 截断 20B"
        );
        let mut s = Sha1::new();
        s.update(&m.info_bytes);
        let sha1_digest: [u8; 20] = s.finalize().into();
        assert_ne!(m.infohash, sha1_digest, "v2-only 不得退回 sha1 标识");
        let m2 = TorrentMeta::from_info_bytes(&m.info_bytes).unwrap();
        assert_eq!(m2.meta_version, MetaVersion::V2);
        assert_eq!(m2.infohash, m.infohash);
    }

    #[test]
    fn restore_piece_layers_rebuilds_v2_verify_and_rejects_forgery() {
        use crate::merkle::build_layer;
        let file_len: usize = 50000;
        let piece_len = 16384u32;
        let file_data: Vec<u8> = (0..file_len).map(|i| i as u8).collect();
        let (root, layer) = build_layer(&file_data, piece_len);
        let info = dict(&[
            ("name", BValue::Bytes(b"v2file".to_vec())),
            ("piece length", BValue::Int(i64::from(piece_len))),
            ("meta version", BValue::Int(2)),
            (
                "file tree",
                dict(&[("v2file", v2_file_leaf(file_len as u64, Some(&root)))]),
            ),
        ]);
        let mut m =
            TorrentMeta::from_info_bytes(&encode(&info)).expect("宽松模式：无层磁力组装形态可解析");
        assert!(m.v2_verify.is_none(), "缺层组装形态无校验器");
        let mut wrong_root_layers = std::collections::BTreeMap::new();
        wrong_root_layers.insert([9u8; 32], layer.clone());
        assert!(
            !m.restore_piece_layers(&wrong_root_layers),
            "未知根的层条目不采纳"
        );
        let mut forged = layer.clone();
        forged[0] ^= 1;
        let mut forged_layers = std::collections::BTreeMap::new();
        forged_layers.insert(root, forged);
        assert!(
            !m.restore_piece_layers(&forged_layers),
            "根重建失败的伪造层不采纳"
        );
        assert!(m.v2_verify.is_none(), "伪造恢复后仍无校验器");
        let mut layers = std::collections::BTreeMap::new();
        layers.insert(root, layer);
        assert!(m.restore_piece_layers(&layers), "合法层恢复成功");
        assert!(m.v2_verify.is_some(), "恢复后校验器在位");
        let pl = piece_len as usize;
        let n = file_len.div_ceil(pl);
        for p in 0..n as u32 {
            let lo = p as usize * pl;
            let hi = ((p as usize + 1) * pl).min(file_len);
            assert!(
                m.verify_piece(p, &file_data[lo..hi]),
                "piece {p} 恢复层校验通过"
            );
        }
        let mut bad = file_data.clone();
        bad[10] ^= 1;
        let lo = 0;
        assert!(!m.verify_piece(0, &bad[lo..pl]), "坏数据拒绝");
    }

    #[test]
    fn v2_tree_files_retain_roots_in_walk_order() {
        use crate::merkle::build_layer;
        let d1: Vec<u8> = (0..40000).map(|i| i as u8).collect();
        let d2: Vec<u8> = (0..300).map(|i| i as u8).collect();
        let (r1, l1) = build_layer(&d1, 16384);
        let (r2, l2) = build_layer(&d2, 16384);
        let mut layers = BTreeMap::new();
        layers.insert(r1, l1);
        layers.insert(r2, l2);
        let layers_bv = BValue::Dict(
            layers
                .iter()
                .map(|(k, v)| (k.to_vec(), BValue::Bytes(v.clone())))
                .collect(),
        );
        let tree = dict(&[
            ("a", dict(&[("1.bin", v2_file_leaf(40000, Some(&r1)))])),
            ("b.bin", v2_file_leaf(300, Some(&r2))),
        ]);
        let info = dict(&[
            ("name", BValue::Bytes(b"mft".to_vec())),
            ("piece length", BValue::Int(16384)),
            ("meta version", BValue::Int(2)),
            ("file tree", tree),
        ]);
        let bytes = bencode_dict_from_parts(&[
            (b"piece layers".to_vec(), layers_bv),
            (b"info".to_vec(), info),
        ]);
        let m = TorrentMeta::parse(&bytes).unwrap();
        assert_eq!(m.v2_tree_files.len(), 2);
        assert_eq!(m.v2_tree_files[0].path, "mft/a/1.bin");
        assert_eq!(m.v2_tree_files[0].root, Some(r1));
        assert_eq!(m.v2_tree_files[1].path, "mft/b.bin");
        assert_eq!(m.v2_tree_files[1].root, Some(r2));
    }

    #[test]
    fn v2_piece_length_not_power_of_two_rejected() {
        let fx = v2_single_file_torrent(100, 16384, 2);
        let mut bytes = fx.bytes;
        let pos = find_bytes(&bytes, b"12:piece lengthi16384e");
        bytes.splice(pos..pos + 21, b"12:piece lengthi20000e".iter().copied());
        assert!(TorrentMeta::parse(&bytes).is_err());
    }

    fn find_bytes(hay: &[u8], needle: &[u8]) -> usize {
        hay.windows(needle.len())
            .position(|w| w == needle)
            .expect("needle 必须存在")
    }

    #[test]
    fn newer_meta_version_rejected() {
        let fx = v2_single_file_torrent(100, 16384, 3);
        let mut bytes = fx.bytes;
        let pos = find_bytes(&bytes, b"i2e4:name");
        bytes.splice(pos..pos + 3, b"i3e".iter().copied());
        let err = meta_err(&bytes);
        assert!(err.contains("meta version"), "实际：{err}");
    }

    #[test]
    fn hybrid_torrent_requires_matching_file_sizes() {
        use crate::merkle::build_layer;
        let d: Vec<u8> = (0..40000).map(|i| i as u8).collect();
        let (root, layer_bytes) = build_layer(&d, 16384);
        let mut layers = BTreeMap::new();
        layers.insert(root, layer_bytes);
        let layers_bv = BValue::Dict(
            layers
                .iter()
                .map(|(k, v)| (k.to_vec(), BValue::Bytes(v.clone())))
                .collect(),
        );
        let mut pieces = Vec::new();
        let stream: Vec<u8> = d
            .iter()
            .chain(std::iter::repeat_n(&0u8, 16384 * 3 - 40000))
            .copied()
            .collect();
        for chunk in stream.chunks(16384) {
            let mut h = Sha1::new();
            h.update(chunk);
            pieces.extend_from_slice(&h.finalize());
        }
        let tree = dict(&[("f.bin", v2_file_leaf(40000, Some(&root)))]);
        let info = dict(&[
            ("name", BValue::Bytes(b"hy".to_vec())),
            ("piece length", BValue::Int(16384)),
            ("meta version", BValue::Int(2)),
            ("file tree", tree),
            ("pieces", BValue::Bytes(pieces.clone())),
            (
                "files",
                BValue::List(vec![dict(&[
                    ("length", BValue::Int(40000)),
                    ("path", BValue::List(vec![BValue::Bytes(b"f.bin".to_vec())])),
                ])]),
            ),
        ]);
        let bytes = bencode_dict_from_parts(&[
            (b"piece layers".to_vec(), layers_bv),
            (b"info".to_vec(), info),
        ]);
        let m = TorrentMeta::parse(&bytes).unwrap();
        assert_eq!(m.meta_version, MetaVersion::Hybrid);
        assert_eq!(m.files.len(), 1);
        assert_eq!(m.pieces.len(), 3);
        assert!(m.infohash_v2.is_some());
        for (p, chunk) in stream.chunks(16384).enumerate() {
            assert!(m.verify_piece(p as u32, chunk), "hybrid 双重校验 piece {p}");
        }
    }

    #[test]
    fn hybrid_v1_v2_size_mismatch_rejected() {
        let fx = v2_single_file_torrent(50000, 16384, 4);
        let mut bytes = fx.bytes;
        let pos = find_bytes(&bytes, b"d4:infod");
        bytes.splice(pos + 8..pos + 8, b"6:lengthi99e".iter().copied());
        assert!(
            TorrentMeta::parse(&bytes).is_err(),
            "v1/v2 大小不一致必须拒绝"
        );
    }

    #[test]
    fn v2_pad_path_detection() {
        assert!(is_pad_path("tor/.pad/65536"));
        assert!(is_pad_path(".pad/16384"));
        assert!(!is_pad_path("tor/normal.bin"));
        assert!(!is_pad_path("tor/.padding"));
    }

    #[test]
    fn v2_verify_hybrid_subrange_check() {
        let fx = v2_single_file_torrent(50000, 16384, 5);
        let m = TorrentMeta::parse(&fx.bytes).unwrap();
        let v = m.v2_verify.as_ref().unwrap();
        let padded: Vec<u8> = fx.file_data[..30000].to_vec();
        assert!(v.verify_piece(0, &padded[0..16384], false));
        assert!(!v.verify_piece(0, &[0u8; 100], false), "长度不匹配拒绝");
    }

    fn attr_encode(s: &str) -> BValue {
        BValue::Bytes(s.as_bytes().to_vec())
    }

    #[test]
    fn file_attrs_parse_and_encode_roundtrip() {
        let a = FileAttrs::parse("phxl");
        assert!(a.pad && a.symlink && a.hidden && a.executable);
        assert!(!a.readonly);
        let r = FileAttrs::parse("r");
        assert!(r.readonly && !r.pad && !r.hidden);
        let unknown = FileAttrs::parse("qz?");
        assert_eq!(unknown, FileAttrs::default(), "未知字符忽略（BEP-47）");
        for s in ["p", "l", "h", "x", "r", "phxl", "hx", "px"] {
            assert_eq!(FileAttrs::parse(s).encode(), {
                let mut v = FileAttrs::default();
                for c in s.chars() {
                    match c {
                        'p' => v.pad = true,
                        'l' => v.symlink = true,
                        'h' => v.hidden = true,
                        'x' => v.executable = true,
                        'r' => v.readonly = true,
                        _ => {}
                    }
                }
                v.encode()
            });
        }
    }

    #[test]
    fn v1_files_attr_p_l_h_x_r_parsed() {
        let pieces = [0u8; 20];
        let mut buf = Vec::new();
        buf.extend_from_slice(b"d4:infod5:filesl");
        buf.extend_from_slice(b"d4:attri1ee");
        buf.clear();
        buf.extend_from_slice(b"d4:infod5:filesl");
        buf.extend_from_slice(b"d4:attr4:phxl6:lengthi5e4:pathl3:sub5:a.txtee");
        buf.extend_from_slice(b"d4:attr1:x6:lengthi7e4:pathl5:b.binee");
        buf.extend_from_slice(b"e4:name3:tor12:piece lengthi16384e6:pieces20:");
        buf.extend_from_slice(&pieces);
        buf.push(b'e');
        buf.push(b'e');
        let m = TorrentMeta::parse(&buf).unwrap();
        assert!(m.files[0].attrs.pad && m.files[0].attrs.symlink && m.files[0].attrs.hidden);
        assert!(m.files[0].attrs.executable);
        assert!(m.files[1].attrs.executable && !m.files[1].attrs.pad);
        assert!(m.files[0].is_pad_file(), "attr p 即 pad，无论路径形态");
    }

    #[test]
    fn v1_symlink_path_parsed() {
        let pieces = [0u8; 20];
        let mut buf = Vec::new();
        buf.extend_from_slice(b"d4:infod5:filesl");
        buf.extend_from_slice(b"d4:attr1:l6:lengthi0e4:pathl4:linke12:symlink pathl3:sub5:a.txtee");
        buf.extend_from_slice(b"e4:name3:tor12:piece lengthi16384e6:pieces20:");
        buf.extend_from_slice(&pieces);
        buf.push(b'e');
        buf.push(b'e');
        let m = TorrentMeta::parse(&buf).unwrap();
        assert!(m.files[0].attrs.symlink);
        assert_eq!(
            m.files[0].symlink_target.as_deref(),
            Some("sub/a.txt"),
            "symlink path = 相对种子根目录的目标"
        );
    }

    #[test]
    fn v2_tree_attr_parsed_and_pad_leaf_without_root_tolerated() {
        let pl = 16384u32;
        let file_data = vec![7u8; 20_000];
        let (root_a, layer) = crate::merkle::build_layer(&file_data, pl);
        let tree = BValue::Dict(
            [
                (
                    b"a.bin".to_vec(),
                    BValue::Dict(
                        std::iter::once((
                            Vec::new(),
                            BValue::Dict(
                                [
                                    (b"length".to_vec(), BValue::Int(20_000)),
                                    (b"pieces root".to_vec(), BValue::Bytes(root_a.to_vec())),
                                    (b"attr".to_vec(), attr_encode("x")),
                                ]
                                .into_iter()
                                .collect(),
                            ),
                        ))
                        .collect(),
                    ),
                ),
                (
                    b".pad".to_vec(),
                    BValue::Dict(
                        std::iter::once((
                            b"9152".to_vec(),
                            BValue::Dict(
                                std::iter::once((
                                    Vec::new(),
                                    BValue::Dict(
                                        [
                                            (b"length".to_vec(), BValue::Int(9_152)),
                                            (b"attr".to_vec(), attr_encode("p")),
                                        ]
                                        .into_iter()
                                        .collect(),
                                    ),
                                ))
                                .collect(),
                            ),
                        ))
                        .collect(),
                    ),
                ),
            ]
            .into_iter()
            .collect(),
        );
        let info = dict(&[
            ("name", BValue::Bytes(b"mt".to_vec())),
            ("piece length", BValue::Int(16384)),
            ("meta version", BValue::Int(2)),
            ("file tree", tree),
        ]);
        let mut layers_map = BTreeMap::new();
        layers_map.insert(root_a, layer);
        let layers_bv = BValue::Dict(
            layers_map
                .iter()
                .map(|(k, v)| (k.to_vec(), BValue::Bytes(v.clone())))
                .collect(),
        );
        let bytes = bencode_dict_from_parts(&[
            (b"piece layers".to_vec(), layers_bv),
            (b"info".to_vec(), info),
        ]);
        let m = TorrentMeta::parse(&bytes).unwrap();
        assert_eq!(m.v2_tree_files.len(), 2, "pad 叶入树（解析保留）");
        let pad_tf = m
            .v2_tree_files
            .iter()
            .find(|tf| tf.is_pad_file())
            .expect("attr p 叶被识别");
        assert_eq!(pad_tf.path, "mt/.pad/9152");
        assert!(pad_tf.root.is_none(), "pad 叶无 pieces root（BEP-47/52）");
        assert_eq!(
            m.v2_verify.as_ref().unwrap().files.len(),
            1,
            "pad 叶不入 v2 校验器"
        );
        assert!(
            m.verify_piece(0, &file_data[0..16_384]),
            "非 pad piece 校验不受 pad 叶影响"
        );
    }

    #[test]
    fn hybrid_v1_attr_pad_excluded_from_consistency_check() {
        let leaf = |len: i64, root: [u8; 32]| {
            BValue::Dict(
                std::iter::once((
                    Vec::new(),
                    BValue::Dict(
                        [
                            (b"length".to_vec(), BValue::Int(len)),
                            (b"pieces root".to_vec(), BValue::Bytes(root.to_vec())),
                        ]
                        .into_iter()
                        .collect(),
                    ),
                ))
                .collect(),
            )
        };
        let pad_leaf = BValue::Dict(
            std::iter::once((
                Vec::new(),
                BValue::Dict(
                    [
                        (b"length".to_vec(), BValue::Int(3)),
                        (b"attr".to_vec(), attr_encode("p")),
                    ]
                    .into_iter()
                    .collect(),
                ),
            ))
            .collect(),
        );
        let tree = BValue::Dict(
            [
                (b"a.bin".to_vec(), leaf(5, [0u8; 32])),
                (
                    b".pad".to_vec(),
                    BValue::Dict(std::iter::once((b"512".to_vec(), pad_leaf)).collect()),
                ),
                (b"b.bin".to_vec(), leaf(7, [1u8; 32])),
            ]
            .into_iter()
            .collect(),
        );
        let files = BValue::List(vec![
            BValue::Dict(
                [
                    (b"length".to_vec(), BValue::Int(5)),
                    (
                        b"path".to_vec(),
                        BValue::List(vec![BValue::Bytes(b"a.bin".to_vec())]),
                    ),
                ]
                .into_iter()
                .collect(),
            ),
            BValue::Dict(
                [
                    (b"attr".to_vec(), attr_encode("p")),
                    (b"length".to_vec(), BValue::Int(3)),
                    (
                        b"path".to_vec(),
                        BValue::List(vec![
                            BValue::Bytes(b".pad".to_vec()),
                            BValue::Bytes(b"512".to_vec()),
                        ]),
                    ),
                ]
                .into_iter()
                .collect(),
            ),
            BValue::Dict(
                [
                    (b"length".to_vec(), BValue::Int(7)),
                    (
                        b"path".to_vec(),
                        BValue::List(vec![BValue::Bytes(b"b.bin".to_vec())]),
                    ),
                ]
                .into_iter()
                .collect(),
            ),
        ]);
        let info = dict(&[
            ("name", BValue::Bytes(b"tor".to_vec())),
            ("piece length", BValue::Int(16384)),
            ("meta version", BValue::Int(2)),
            ("files", files),
            ("file tree", tree),
            ("pieces", BValue::Bytes(vec![0u8; 20])),
        ]);
        let bytes = bencode_dict_from_parts(&[(b"info".to_vec(), info)]);
        let m = TorrentMeta::parse(&bytes).unwrap();
        assert_eq!(m.meta_version, MetaVersion::Hybrid);
        assert_eq!(m.files.len(), 3, "pad 条目保留");
        let pad = m.files.iter().find(|f| f.is_pad_file()).unwrap();
        assert_eq!(pad.length, 3);
        assert_eq!(
            m.v2_verify.as_ref().unwrap().files.len(),
            2,
            "v2 校验器只含非 pad 文件"
        );
    }

    #[test]
    fn verify_zero_piece_matches_zero_piece_hash() {
        let data = vec![0u8; 16_384];
        let mut h = Sha1::new();
        h.update(&data);
        let zero_hash = h.finalize();
        let mut pieces = Vec::new();
        pieces.extend_from_slice(&zero_hash);
        let mut buf = Vec::new();
        buf.extend_from_slice(b"d4:infod5:filesl");
        buf.extend_from_slice(b"d4:attr1:p6:lengthi16384e4:pathl4:.pad5:16384ee");
        buf.extend_from_slice(b"e4:name3:tor12:piece lengthi16384e6:pieces20:");
        buf.extend_from_slice(&pieces);
        buf.push(b'e');
        buf.push(b'e');
        let m = TorrentMeta::parse(&buf).unwrap();
        assert!(m.verify_zero_piece(0), "pad-only piece 全零哈希对账");
        assert!(!m.verify_zero_piece(1), "越界 piece 走 v1 恒 false 臂");
    }
}
