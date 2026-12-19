#![allow(clippy::cognitive_complexity, clippy::too_many_lines)]
#![allow(missing_docs)]
#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::cast_possible_wrap
)]

use std::path::PathBuf;

use libtorrent::metainfo::MetaVersion;
use libtorrent::mktorrent::{build, MktFile, MktInput};

fn main() {
    let mut args = std::env::args().skip(1);
    let mut out: Option<PathBuf> = None;
    let mut piece_len: usize = 16 * 1024;
    let mut announces: Vec<String> = Vec::new();
    let mut files: Vec<PathBuf> = Vec::new();
    let mut name_flag: Option<String> = None;
    let mut version = MetaVersion::V1;
    let mut optimize_alignment = true;
    while let Some(a) = args.next() {
        match a.as_str() {
            "--out" => out = args.next().map(PathBuf::from),
            "--no-optimize-alignment" => optimize_alignment = false,
            "--name" => name_flag = args.next(),
            "--piece-len" => {
                piece_len = args
                    .next()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(16 * 1024);
            }
            "--announce" => {
                if let Some(u) = args.next() {
                    announces.push(u);
                }
            }
            "--version" => match args.next().as_deref() {
                Some("v1") => version = MetaVersion::V1,
                Some("v2") => version = MetaVersion::V2,
                Some("hybrid") => version = MetaVersion::Hybrid,
                _ => {
                    eprintln!("--version 仅支持 v1|v2|hybrid");
                    std::process::exit(2);
                }
            },
            _ => files.push(PathBuf::from(a)),
        }
    }
    let Some(out) = out else {
        eprintln!(
            "用法：ezr-mktorrent --out <x.torrent> [--version v1|v2|hybrid] [--piece-len N] [--announce url] [--name root] [--no-optimize-alignment] <file>..."
        );
        std::process::exit(2);
    };
    if files.is_empty() {
        eprintln!("至少一个输入文件");
        std::process::exit(2);
    }
    let single = files.len() == 1;
    let root_name = if single {
        files[0]
            .file_name()
            .map_or_else(|| "root".into(), |n| n.to_string_lossy().into_owned())
    } else {
        name_flag.unwrap_or_else(|| "root".into())
    };
    let rels: Vec<String> = if single {
        vec![root_name.clone()]
    } else {
        files
            .iter()
            .map(|f| {
                f.file_name()
                    .map_or_else(|| "root".into(), |n| n.to_string_lossy().into_owned())
            })
            .collect()
    };
    let input = MktInput {
        name: root_name,
        version,
        piece_len: piece_len as u32,
        announce: announces.first().cloned(),
        announce_list: announces.clone(),
        private: false,
        optimize_alignment,
        files: files
            .iter()
            .zip(&rels)
            .map(|(f, rel)| MktFile {
                rel: rel.clone(),
                data: std::fs::read(f).unwrap_or_else(|e| panic!("读 {} 失败：{e}", f.display())),
            })
            .collect(),
    };
    let torrent = build(&input).unwrap_or_else(|e| {
        eprintln!("建种失败：{e}");
        std::process::exit(1);
    });
    if let Some(dir) = out.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    std::fs::write(&out, &torrent.bytes).expect("写种子失败");
    println!("{}", out.display());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn torrent_shape_contract() {
        let dir = std::env::temp_dir().join(format!(
            "ezr-mkt-{}-{}",
            std::process::id(),
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let f1 = dir.join("in-a.bin");
        let f2 = dir.join("in-b.bin");
        std::fs::write(&f1, vec![1u8; 50_000]).unwrap();
        std::fs::write(&f2, vec![2u8; 30_000]).unwrap();
        let input = MktInput {
            name: "root".into(),
            version: MetaVersion::V1,
            piece_len: 16 * 1024,
            announce: Some("udp://127.0.0.1:1/ann".into()),
            announce_list: vec![],
            private: false,
            optimize_alignment: true,
            files: vec![
                MktFile {
                    rel: "in-a.bin".into(),
                    data: vec![1u8; 50_000],
                },
                MktFile {
                    rel: "in-b.bin".into(),
                    data: vec![2u8; 30_000],
                },
            ],
        };
        let bytes = build(&input).unwrap().bytes;
        let text = String::from_utf8_lossy(&bytes);
        assert!(text.contains("4:name4:root"), "根名段: {text}");
        assert!(text.contains("5:files"), "多文件 files 段");
        assert!(text.contains("12:piece lengthi16384e"), "piece length 段");
        assert!(text.contains("6:pieces"), "pieces 段");
        assert!(text.contains("8:announce"), "announce 段");
        assert!(text.contains("4:.pad"), "优化对齐：v1 多文件插入 pad 条目");
        assert!(text.contains("4:attr1:p"), "pad 条目携带 attr p（BEP-47）");
        let meta = libtorrent::metainfo::TorrentMeta::parse(&bytes).unwrap();
        assert_eq!(meta.files.len(), 3, "a.bin + pad + b.bin");
        let pad = meta.files.iter().find(|f| f.is_pad_file()).unwrap();
        assert_eq!(pad.length, 16_384 - 50_000 % 16_384);
        assert_eq!(pad.attrs.pad, true);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
