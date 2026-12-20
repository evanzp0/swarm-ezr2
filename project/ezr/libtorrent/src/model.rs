use std::collections::BTreeMap;

use base64::Engine as _;
use serde::{Deserialize, Serialize};

use crate::metainfo::is_pad_path;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BtFile {
    pub path: String,
    pub size: u64,
    pub selected: bool,
}

impl BtFile {
    #[must_use]
    pub fn is_pad_file(&self) -> bool {
        is_pad_path(&self.path)
    }
}

pub fn covered_pieces_of(files: &[BtFile], piece_length: u32) -> Vec<u32> {
    let pl = u64::from(piece_length).max(1);
    let mut acc = 0u64;
    let mut set = std::collections::BTreeSet::new();
    for f in files {
        if (f.selected || f.is_pad_file()) && f.size > 0 {
            let first = acc / pl;
            let last = (acc + f.size - 1) / pl;
            for p in first..=last {
                set.insert(p as u32);
            }
        }
        acc += f.size;
    }
    set.into_iter().collect()
}

pub fn covered_pieces_of_v2(files: &[BtFile], piece_length: u32) -> Vec<u32> {
    let pl = u64::from(piece_length).max(1);
    let mut acc = 0u64;
    let mut set = std::collections::BTreeSet::new();
    for f in files {
        if f.selected && f.size > 0 {
            let first = acc / pl;
            let last = (acc + f.size - 1) / pl;
            for p in first..=last {
                set.insert(p as u32);
            }
            acc = (acc + f.size).div_ceil(pl) * pl;
        }
    }
    set.into_iter().collect()
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum TrackerUrl {
    Http(String),
    Ws(String),
    Udp(String),
}

impl TrackerUrl {
    #[must_use]
    pub fn parse(s: &str) -> Option<TrackerUrl> {
        let lower = s.to_ascii_lowercase();
        let rest = lower
            .strip_prefix("https://")
            .or_else(|| lower.strip_prefix("http://"))
            .or_else(|| lower.strip_prefix("wss://"))
            .or_else(|| lower.strip_prefix("ws://"))
            .or_else(|| lower.strip_prefix("udp://"))?;
        if rest.is_empty() {
            return None;
        }
        if lower.starts_with("udp://") {
            udp_host_port(s)?;
            Some(TrackerUrl::Udp(s.to_string()))
        } else if lower.starts_with("ws://") || lower.starts_with("wss://") {
            Some(TrackerUrl::Ws(s.to_string()))
        } else {
            Some(TrackerUrl::Http(s.to_string()))
        }
    }
}

pub fn udp_host_port(url: &str) -> Option<(String, u16)> {
    const SCHEME: &str = "udp://";
    if !url
        .get(..SCHEME.len())
        .is_some_and(|head| head.eq_ignore_ascii_case(SCHEME))
    {
        return None;
    }
    let authority = url[SCHEME.len()..].split(['/', '?']).next()?;
    if authority.is_empty() {
        return None;
    }
    let (host, port_str) = if let Some(bracketed) = authority.strip_prefix('[') {
        let close = bracketed.find(']')?;
        let after = &bracketed[close + 1..];
        (&bracketed[..close], after.strip_prefix(':')?)
    } else {
        let colon = authority.rfind(':')?;
        (&authority[..colon], &authority[colon + 1..])
    };
    if host.is_empty() {
        return None;
    }
    let port: u16 = port_str.parse().ok()?;
    if port == 0 {
        return None;
    }
    Some((host.to_string(), port))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PeerTransport {
    Tcp,
    Utp,
    WebRtc,
}

impl PeerTransport {
    #[must_use]
    pub fn parse(s: &str) -> Option<PeerTransport> {
        let lower = s.trim().to_ascii_lowercase();
        match lower.as_str() {
            "tcp" => Some(PeerTransport::Tcp),
            "utp" | "µtp" => Some(PeerTransport::Utp),
            "webrtc" => Some(PeerTransport::WebRtc),
            _ => None,
        }
    }

    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            PeerTransport::Tcp => "TCP",
            PeerTransport::Utp => "uTP",
            PeerTransport::WebRtc => "WebRTC",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PeerTransports {
    pub tcp: bool,
    pub utp: bool,
    pub webrtc: bool,
}

impl Default for PeerTransports {
    fn default() -> Self {
        Self {
            tcp: true,
            utp: true,
            webrtc: true,
        }
    }
}

impl PeerTransports {
    #[must_use]
    pub fn allows(self, t: PeerTransport) -> bool {
        match t {
            PeerTransport::Tcp => self.tcp,
            PeerTransport::Utp => self.utp,
            PeerTransport::WebRtc => self.webrtc,
        }
    }
}

pub(crate) fn remove_missing_ok(path: &str) -> std::io::Result<()> {
    match std::fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e),
    }
}

pub(crate) fn save_json_atomic<T: serde::Serialize>(value: &T, path: &str) -> std::io::Result<()> {
    let json = serde_json::to_string_pretty(value)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    if std::fs::read_to_string(path).is_ok_and(|old| old == json) {
        return Ok(());
    }
    let tmp = format!("{path}.tmp");
    std::fs::write(&tmp, json)?;
    std::fs::rename(&tmp, path)?;
    Ok(())
}

pub const BT_SIDECAR_VERSION: u32 = 1;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BtSidecar {
    pub version: u32,
    pub done_pieces: Vec<u32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub partial_pieces: Vec<BtPartialPiece>,
    /// v2/hybrid 任务的 piece 层哈希（root hex → 层哈希串 base64）。
    /// libtorrent fastresume 保存 merkle 树同源：重启免重取层，recheck 不空转。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub piece_layers: Option<BTreeMap<String, String>>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BtPartialPiece {
    pub piece: u32,
    pub blocks: Vec<BtPartialBlock>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BtPartialBlock {
    pub begin: u32,
    #[serde(default)]
    data_b64: String,
}

impl BtPartialBlock {
    #[must_use]
    pub fn encode_block(begin: u32, data: &[u8]) -> BtPartialBlock {
        BtPartialBlock {
            begin,
            data_b64: base64::engine::general_purpose::STANDARD.encode(data),
        }
    }

    #[must_use]
    pub fn decode_data(&self) -> Option<Vec<u8>> {
        base64::engine::general_purpose::STANDARD
            .decode(self.data_b64.as_bytes())
            .ok()
    }
}

impl BtSidecar {
    #[must_use]
    pub fn build(pieces: impl IntoIterator<Item = u32>) -> BtSidecar {
        BtSidecar::build_full(pieces, Vec::new())
    }

    #[must_use]
    pub fn build_full(
        pieces: impl IntoIterator<Item = u32>,
        partial: Vec<BtPartialPiece>,
    ) -> BtSidecar {
        let mut done: Vec<u32> = pieces.into_iter().collect();
        done.sort_unstable();
        done.dedup();
        let mut partial = partial;
        partial.sort_by_key(|p| p.piece);
        for p in &mut partial {
            p.blocks.sort_by_key(|b| b.begin);
            p.blocks.dedup_by_key(|b| b.begin);
        }
        partial.retain(|p| !p.blocks.is_empty());
        BtSidecar {
            version: BT_SIDECAR_VERSION,
            done_pieces: done,
            partial_pieces: partial,
            piece_layers: None,
        }
    }

    /// v2/hybrid 任务的 piece 层哈希落 sidecar（libtorrent fastresume 同源）。
    #[must_use]
    pub fn with_piece_layers(
        mut self,
        layers: &std::collections::BTreeMap<[u8; 32], Vec<u8>>,
    ) -> BtSidecar {
        if layers.is_empty() {
            return self;
        }
        let mut out = BTreeMap::new();
        for (root, layer) in layers {
            let root_hex: String = root.iter().map(|b| format!("{b:02x}")).collect();
            out.insert(
                root_hex,
                base64::engine::general_purpose::STANDARD.encode(layer),
            );
        }
        self.piece_layers = Some(out);
        self
    }

    /// 还原 sidecar 内的 piece 层哈希（root hex → 层字节）。
    #[must_use]
    pub fn decoded_piece_layers(&self) -> std::collections::BTreeMap<[u8; 32], Vec<u8>> {
        let mut out = BTreeMap::new();
        for (root_hex, layer_b64) in self.piece_layers.iter().flatten() {
            let Ok(root) = (|| {
                let mut root = [0u8; 32];
                if root_hex.len() != 64 {
                    return Err(());
                }
                for (b, hx) in root.iter_mut().zip(root_hex.as_bytes().chunks(2)) {
                    *b = u8::from_str_radix(std::str::from_utf8(hx).map_err(|_| ())?, 16)
                        .map_err(|_| ())?;
                }
                Ok(root)
            })() else {
                continue;
            };
            if let Ok(layer) = base64::engine::general_purpose::STANDARD.decode(layer_b64) {
                out.insert(root, layer);
            }
        }
        out
    }

    pub fn save(&self, path: &str) -> std::io::Result<()> {
        save_json_atomic(self, path)
    }

    #[must_use]
    pub fn load_full(path: &str) -> Option<BtSidecar> {
        let text = std::fs::read_to_string(path).ok()?;
        let sc: BtSidecar = serde_json::from_str(&text).ok()?;
        // 版本 1 为当前唯一版本；2 为内部开发期短暂出现过的同形版本号
        // （bug6 轮回退，遗留 v2 文件与 v1 字节同形），同形放行以还原
        // 遗留任务进度；其余版本/形状一律拒绝（v1 全量档兼容已删除）。
        if sc.version != BT_SIDECAR_VERSION && sc.version != 2 {
            return None;
        }
        Some(sc)
    }

    #[must_use]
    pub fn load_done(path: &str) -> Option<Vec<u32>> {
        Self::load_full(path).map(|sc| sc.done_pieces)
    }

    pub fn remove(path: &str) -> std::io::Result<()> {
        remove_missing_ok(path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp_dir(tag: &str) -> String {
        let ms = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0);
        let d = std::env::temp_dir().join(format!("ezr-btsc-{tag}-{}-{ms}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        d.to_string_lossy().to_string()
    }

    fn sample() -> BtSidecar {
        BtSidecar::build([5, 0, 2, 2])
    }

    #[test]
    fn piece_layers_roundtrip_and_bad_roots_dropped() {
        let dir = tmp_dir("layers");
        let p = format!("{dir}/tor.ezr");
        let mut layers = std::collections::BTreeMap::new();
        layers.insert([1u8; 32], vec![2u8; 16]);
        layers.insert([3u8; 32], vec![4u8; 32]);
        let sc = sample().with_piece_layers(&layers);
        assert!(sc.piece_layers.is_some(), "非空层落 sidecar");
        sc.save(&p).unwrap();
        let loaded = BtSidecar::load_full(&p).expect("加载成功");
        let decoded = loaded.decoded_piece_layers();
        assert_eq!(decoded.len(), 2, "两条根层均还原");
        assert_eq!(decoded.get(&[1u8; 32]), Some(&vec![2u8; 16]));
        assert_eq!(decoded.get(&[3u8; 32]), Some(&vec![4u8; 32]));

        let mut bad_layers = std::collections::BTreeMap::new();
        bad_layers.insert([5u8; 32], vec![6u8; 16]);
        let sc_no_layers = BtSidecar::build([0, 1]).with_piece_layers(&{
            let empty: std::collections::BTreeMap<[u8; 32], Vec<u8>> = BTreeMap::new();
            empty
        });
        assert!(
            sc_no_layers.piece_layers.is_none(),
            "空层不写字段（skip_serializing）"
        );
        let sc_bad = sample().with_piece_layers(&bad_layers);
        sc_bad.save(&p).unwrap();
        let loaded_bad = BtSidecar::load_full(&p).unwrap();
        let decoded_bad = loaded_bad.decoded_piece_layers();
        assert_eq!(decoded_bad.len(), 1);
        let mut odd = sample().with_piece_layers(&bad_layers);
        if let Some(map) = odd.piece_layers.as_mut() {
            map.insert("zz-short".into(), String::new());
        }
        odd.save(&p).unwrap();
        let loaded_odd = BtSidecar::load_full(&p).unwrap();
        assert_eq!(loaded_odd.decoded_piece_layers().len(), 1, "非法根跳过");
    }

    #[test]
    fn roundtrip_preserves_done_pieces() {
        let dir = tmp_dir("rt");
        let p = format!("{dir}/tor.ezr");
        let sc = sample();
        sc.save(&p).unwrap();
        let text = std::fs::read_to_string(&p).unwrap();
        let loaded: BtSidecar = serde_json::from_str(&text).unwrap();
        assert_eq!(loaded, sc, "存取后字段全等");
        assert_eq!(loaded.version, BT_SIDECAR_VERSION);
        assert_eq!(loaded.done_pieces, vec![0, 2, 5], "构建即排序去重");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn load_done_reads_v1_and_rejects_unknown() {
        let dir = tmp_dir("ver");
        let p = format!("{dir}/a.ezr");
        sample().save(&p).unwrap();
        assert_eq!(BtSidecar::load_done(&p), Some(vec![0, 2, 5]));
        // 遗留 v2（bug6 轮回退前的同形版本号）同形放行，进度可还原。
        std::fs::write(&p, "{\"version\":2,\"done_pieces\":[0,2,5]}").unwrap();
        assert_eq!(
            BtSidecar::load_done(&p),
            Some(vec![0, 2, 5]),
            "遗留 v2 同形文件放行"
        );
        std::fs::write(&p, "{\"version\":99,\"done_pieces\":[1]}").unwrap();
        assert!(BtSidecar::load_done(&p).is_none(), "未知版本拒绝");
        // 旧 v1 全量档（嵌套 data）形状不兼容，拒绝（bug6 定案不保留兼容）。
        let legacy = serde_json::json!({
            "version": 1,
            "id": 9,
            "name": "tor",
            "save_dir": "/dl",
            "concurrency": 4,
            "data": {"done_pieces": [0, 2, 5]}
        });
        std::fs::write(&p, legacy.to_string()).unwrap();
        assert!(BtSidecar::load_done(&p).is_none(), "旧全量档嵌套形状拒绝");
        std::fs::write(&p, "not json").unwrap();
        assert!(BtSidecar::load_done(&p).is_none(), "坏 JSON 拒绝");
        assert!(
            BtSidecar::load_done(&format!("{dir}/absent.ezr")).is_none(),
            "缺文件 None"
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn remove_is_idempotent() {
        let dir = tmp_dir("rm");
        let p = format!("{dir}/gone.ezr");
        sample().save(&p).unwrap();
        BtSidecar::remove(&p).unwrap();
        assert!(!std::path::Path::new(&p).exists());
        BtSidecar::remove(&p).unwrap();
        BtSidecar::remove("/nonexistent/x.ezr").unwrap();
        std::fs::remove_dir_all(&dir).ok();
    }

    fn partial_block(begin: u32, byte: u8, len: usize) -> BtPartialBlock {
        BtPartialBlock::encode_block(begin, &vec![byte; len])
    }

    #[test]
    fn partial_blocks_roundtrip_base64_and_ordering() {
        let dir = tmp_dir("partial");
        let p = format!("{dir}/tor.ezr");
        let sc = BtSidecar::build_full(
            [1],
            vec![
                BtPartialPiece {
                    piece: 7,
                    blocks: vec![partial_block(16384, 0xBB, 16), partial_block(0, 0xAA, 16)],
                },
                BtPartialPiece {
                    piece: 3,
                    blocks: vec![partial_block(0, 0xCC, 8)],
                },
            ],
        );
        sc.save(&p).unwrap();
        let loaded = BtSidecar::load_full(&p).unwrap();
        assert_eq!(loaded.done_pieces, vec![1]);
        assert_eq!(
            loaded
                .partial_pieces
                .iter()
                .map(|x| x.piece)
                .collect::<Vec<_>>(),
            vec![3, 7],
            "partial 按 piece 序归一"
        );
        let p7 = &loaded.partial_pieces[1];
        assert_eq!(
            p7.blocks.iter().map(|b| b.begin).collect::<Vec<_>>(),
            vec![0, 16384],
            "块按 begin 升序归一"
        );
        assert_eq!(p7.blocks[0].decode_data().unwrap(), vec![0xAA; 16]);
        assert_eq!(p7.blocks[1].decode_data().unwrap(), vec![0xBB; 16]);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn legacy_sidecar_without_partial_loads_empty_and_bad_b64_decodes_none() {
        let dir = tmp_dir("legacy");
        let p = format!("{dir}/old.ezr");
        std::fs::write(&p, "{\"version\":1,\"done_pieces\":[0,2]}").unwrap();
        let sc = BtSidecar::load_full(&p).unwrap();
        assert!(sc.partial_pieces.is_empty(), "旧格式 partial 缺省空");
        assert_eq!(sc.done_pieces, vec![0, 2]);

        let p2 = format!("{dir}/bad.ezr");
        std::fs::write(
            &p2,
            "{\"version\":1,\"done_pieces\":[],\"partial_pieces\":[{\"piece\":0,\"blocks\":[{\"begin\":0,\"data_b64\":\"!!!not-b64!!!\"}]}]}",
        )
        .unwrap();
        let sc2 = BtSidecar::load_full(&p2).unwrap();
        assert!(
            sc2.partial_pieces[0].blocks[0].decode_data().is_none(),
            "坏 base64 由消费侧逐块丢弃，不拖垮整档"
        );
        std::fs::remove_dir_all(&dir).ok();
    }
}

fn push_ancestor_dirs(
    abs: &std::path::Path,
    base: &std::path::Path,
    dirs: &mut Vec<std::path::PathBuf>,
) {
    let mut parent = abs.parent();
    while let Some(p) = parent {
        let pc: std::path::PathBuf = p.components().collect();
        if pc == base {
            break;
        }
        dirs.push(pc);
        parent = p.parent();
    }
}

pub fn delete_deselected_files(save_dir: &str, old: &[BtFile], new: &[BtFile]) -> usize {
    let base: std::path::PathBuf = std::path::Path::new(save_dir).components().collect();
    let mut dirs: Vec<std::path::PathBuf> = Vec::new();
    let mut deleted = 0usize;
    for f in new.iter().filter(|f| !f.selected) {
        let was = old.iter().any(|o| o.path == f.path && o.selected);
        if !was {
            continue;
        }
        let abs = base.join(&f.path);
        if std::fs::remove_file(&abs).is_ok() {
            deleted += 1;
            push_ancestor_dirs(&abs, base.as_path(), &mut dirs);
        }
    }
    dirs.sort_by_key(|p| std::cmp::Reverse(p.components().count()));
    dirs.dedup();
    for d in dirs {
        let _ = std::fs::remove_dir(&d);
    }
    deleted
}

#[cfg(test)]
mod delete_deselected_tests {
    use super::*;

    fn bf(path: &str, size: u64, selected: bool) -> BtFile {
        BtFile {
            path: path.into(),
            size,
            selected,
        }
    }

    #[test]
    fn delete_deselected_removes_files_and_empty_dirs_bottom_up() {
        let dir = crate::testutil::uniq_tmp_dir("ezr-bt-deldirs");
        std::fs::create_dir_all(dir.join("tor/sub/deep")).unwrap();
        std::fs::create_dir_all(dir.join("tor/keep")).unwrap();
        std::fs::write(dir.join("tor/sub/a.txt"), b"aaaa").unwrap();
        std::fs::write(dir.join("tor/sub/deep/b.bin"), b"bbbbbb").unwrap();
        std::fs::write(dir.join("tor/keep/c.txt"), b"cc").unwrap();
        let old = vec![
            bf("tor/sub/a.txt", 4, true),
            bf("tor/sub/deep/b.bin", 6, true),
            bf("tor/keep/c.txt", 2, true),
        ];
        let new = vec![
            bf("tor/sub/a.txt", 4, true),
            bf("tor/sub/deep/b.bin", 6, false),
            bf("tor/keep/c.txt", 2, true),
        ];
        let n = super::delete_deselected_files(dir.to_str().unwrap(), &old, &new);
        assert_eq!(n, 1, "只删取消选中的一个文件");
        assert!(!dir.join("tor/sub/deep/b.bin").exists(), "落盘数据已删除");
        assert!(
            !dir.join("tor/sub/deep").exists(),
            "变空目录自底向上整树清理（深）"
        );
        assert!(
            dir.join("tor/sub").exists(),
            "仍有选中文件 a.txt 的目录保留"
        );
        assert!(dir.join("tor/sub/a.txt").exists(), "保留文件不动");
        assert!(dir.join("tor").exists(), "非空祖先目录保留");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn delete_deselected_missing_skipped_and_io_failure_nonblocking() {
        let dir = crate::testutil::uniq_tmp_dir("ezr-bt-delskip");
        std::fs::create_dir_all(dir.join("tor")).unwrap();
        std::fs::write(dir.join("tor/plain"), b"x").unwrap();
        std::fs::write(dir.join("tor/keep.txt"), b"k").unwrap();
        let old = vec![
            bf("tor/never-downloaded.bin", 4, true),
            bf("tor/plain", 1, true),
            bf("tor/plain/enotdir-child", 1, true),
            bf("tor/keep.txt", 1, true),
        ];
        let new = vec![
            bf("tor/never-downloaded.bin", 4, false),
            bf("tor/plain", 1, false),
            bf("tor/plain/enotdir-child", 1, false),
            bf("tor/keep.txt", 1, true),
        ];
        let n = super::delete_deselected_files(dir.to_str().unwrap(), &old, &new);
        assert_eq!(n, 1, "目标不存在静默跳过（5A），可删的照常删除");
        assert!(!dir.join("tor/plain").exists(), "普通文件删除生效");
        assert!(dir.join("tor/keep.txt").exists(), "保留文件不动");
        assert!(dir.join("tor").exists(), "IO 失败不阻塞不扩散");
        std::fs::remove_dir_all(&dir).ok();
    }
}

pub const SIDECAR_EXT: &str = ".ezr";

#[must_use]
pub fn sidecar_path_of(dir: &str, name: &str) -> String {
    let dir = dir.trim_end_matches(['/', '\\']);
    let joined = if dir.is_empty() {
        name.to_string()
    } else {
        format!("{dir}/{name}")
    };
    format!("{joined}{SIDECAR_EXT}")
}
