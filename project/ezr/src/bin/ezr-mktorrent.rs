#![allow(clippy::cognitive_complexity, clippy::too_many_lines)]
#![allow(missing_docs)]
#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::cast_possible_wrap
)]

use std::path::{Component, Path, PathBuf};

use libtorrent::metainfo::MetaVersion;
use libtorrent::mktorrent::{build, MktFile, MktInput};

#[derive(Debug)]
struct Derived {
    name: String,
    files: Vec<(String, PathBuf)>,
}

fn expand_dir(
    dir: &Path,
    prefix: &[String],
    out: &mut Vec<(String, PathBuf)>,
) -> Result<(), String> {
    let mut entries: Vec<_> = std::fs::read_dir(dir)
        .map_err(|e| format!("遍历 {} 失败：{e}", dir.display()))?
        .collect::<Result<_, _>>()
        .map_err(|e| format!("遍历 {} 失败：{e}", dir.display()))?;
    entries.sort_by_key(std::fs::DirEntry::file_name);
    for e in entries {
        let ft = e.file_type().map_err(|e| e.to_string())?;
        let mut seg = prefix.to_vec();
        seg.push(e.file_name().to_string_lossy().into_owned());
        let path = e.path();
        if ft.is_dir() {
            expand_dir(&path, &seg, out)?;
        } else if ft.is_file() {
            out.push((seg.join("/"), path));
        }
    }
    Ok(())
}

fn normal_segments(p: &Path) -> Vec<String> {
    p.components()
        .filter(|c| matches!(c, Component::Normal(_)))
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect()
}

fn common_ancestor(canonical: &[PathBuf]) -> Option<PathBuf> {
    let lists: Vec<Vec<String>> = canonical.iter().map(|p| normal_segments(p)).collect();
    let first = lists.first()?;
    let mut common: Vec<String> = Vec::new();
    for (i, seg) in first.iter().enumerate() {
        if lists.iter().all(|l| l.get(i) == Some(seg)) {
            common.push(seg.clone());
        } else {
            break;
        }
    }
    if common.is_empty() {
        return None;
    }
    let mut p = PathBuf::new();
    for seg in common {
        p.push(seg);
    }
    Some(p)
}

fn relative_components(base: &Path, p: &Path) -> Result<Vec<String>, String> {
    let b = normal_segments(base);
    let f = normal_segments(p);
    if f.len() < b.len() || f[..b.len()] != b[..] {
        return Err(format!(
            "{} 不在公共父目录 {} 之下",
            p.display(),
            base.display()
        ));
    }
    Ok(f[b.len()..].to_vec())
}

fn derive_inputs(inputs: &[PathBuf], name_flag: Option<&str>) -> Result<Derived, String> {
    let with_flag =
        |base: &str| -> String { name_flag.map_or_else(|| base.to_string(), str::to_string) };
    if inputs.len() == 1 {
        let p = &inputs[0];
        let meta = std::fs::metadata(p).map_err(|e| format!("输入 {} 不可读：{e}", p.display()))?;
        let base = p
            .file_name()
            .map_or_else(|| "root".into(), |n| n.to_string_lossy().into_owned());
        if meta.is_dir() {
            let mut files = Vec::new();
            expand_dir(p, &[], &mut files)?;
            if files.is_empty() {
                return Err(format!("目录 {} 不含任何文件", p.display()));
            }
            return Ok(Derived {
                name: with_flag(&base),
                files,
            });
        }
        let name = with_flag(&base);
        return Ok(Derived {
            name,
            files: vec![(base, p.clone())],
        });
    }
    let mut canon = Vec::with_capacity(inputs.len());
    for p in inputs {
        canon.push(
            std::fs::canonicalize(p).map_err(|e| format!("输入 {} 不可访问：{e}", p.display()))?,
        );
    }
    let anc = common_ancestor(&canon)
        .ok_or_else(|| "多文件输入须位于同一根目录之下（无公共父目录）".to_string())?;
    let mut files = Vec::new();
    for (raw, cp) in inputs.iter().zip(&canon) {
        let meta =
            std::fs::metadata(raw).map_err(|e| format!("输入 {} 不可读：{e}", raw.display()))?;
        let rel_base = relative_components(&anc, cp)?;
        if meta.is_dir() {
            let mut inner = Vec::new();
            expand_dir(raw, &rel_base, &mut inner)?;
            files.extend(inner);
        } else {
            files.push((rel_base.join("/"), raw.clone()));
        }
    }
    if files.is_empty() {
        return Err("输入未包含任何文件".into());
    }
    Ok(Derived {
        name: with_flag("root"),
        files,
    })
}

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
            "用法：ezr-mktorrent --out <x.torrent> [--version v1|v2|hybrid] [--piece-len N] [--announce url] [--name root] [--no-optimize-alignment] <file|目录>..."
        );
        eprintln!("多输入 rels = 相对公共父目录的嵌套树路径；单目录输入 = 递归整树（name 默认取目录名）；同目录平铺输入 rels = 裸文件名。");
        std::process::exit(2);
    };
    if files.is_empty() {
        eprintln!("至少一个输入文件或目录");
        std::process::exit(2);
    }
    let derived = derive_inputs(&files, name_flag.as_deref()).unwrap_or_else(|e| {
        eprintln!("{e}");
        std::process::exit(2);
    });
    let input = MktInput {
        name: derived.name,
        version,
        piece_len: piece_len as u32,
        announce: announces.first().cloned(),
        announce_list: announces.clone(),
        private: false,
        optimize_alignment,
        files: derived
            .files
            .into_iter()
            .map(|(rel, path)| MktFile {
                rel,
                data: std::fs::read(&path)
                    .unwrap_or_else(|e| panic!("读 {} 失败：{e}", path.display())),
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

    fn uniq_dir(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!(
            "ezr-mkt-{tag}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .subsec_nanos()
        ));
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn input(name: &str, files: Vec<(&str, Vec<u8>)>) -> MktInput {
        MktInput {
            name: name.into(),
            version: MetaVersion::V1,
            piece_len: 16 * 1024,
            announce: Some("udp://127.0.0.1:1/ann".into()),
            announce_list: vec![],
            private: false,
            optimize_alignment: false,
            files: files
                .into_iter()
                .map(|(rel, data)| MktFile {
                    rel: rel.into(),
                    data,
                })
                .collect(),
        }
    }

    #[test]
    fn single_file_name_and_rel_unchanged() {
        let d = uniq_dir("single");
        let f = d.join("solo.bin");
        std::fs::write(&f, vec![1u8; 32]).unwrap();
        let got_named = derive_inputs(&[d.join("solo.bin")], Some("custom")).unwrap();
        assert_eq!(got_named.name, "custom");
        let got = derive_inputs(&[f], None).unwrap();
        assert_eq!(got.name, "solo.bin");
        assert_eq!(got.files.len(), 1);
        assert_eq!(got.files[0].0, "solo.bin");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn flat_same_dir_inputs_keep_bare_name_rels() {
        let d = uniq_dir("flat");
        let a = d.join("a.bin");
        let b = d.join("b.bin");
        std::fs::write(&a, vec![1u8; 40_000]).unwrap();
        std::fs::write(&b, vec![2u8; 30_000]).unwrap();
        let got = derive_inputs(&[a, b], None).unwrap();
        assert_eq!(got.name, "root");
        assert_eq!(
            got.files
                .iter()
                .map(|(r, _)| r.as_str())
                .collect::<Vec<_>>(),
            vec!["a.bin", "b.bin"],
            "同目录平铺输入 rels = 裸文件名（QA runner 建种形态不变）"
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn nested_inputs_derive_tree_rels() {
        let d = uniq_dir("nested");
        let sub = d.join("pkg").join("sub");
        std::fs::create_dir_all(&sub).unwrap();
        let top = d.join("pkg").join("2.bin");
        let deep = sub.join("1.bin");
        std::fs::write(&top, vec![3u8; 10]).unwrap();
        std::fs::write(&deep, vec![4u8; 20]).unwrap();
        let got = derive_inputs(&[top, deep], None).unwrap();
        let rels: Vec<&str> = got.files.iter().map(|(r, _)| r.as_str()).collect();
        assert!(rels.contains(&"2.bin"), "rels = {rels:?}");
        assert!(rels.contains(&"sub/1.bin"), "rels = {rels:?}");
        let mkt: Vec<MktFile> = got
            .files
            .iter()
            .map(|(r, p)| MktFile {
                rel: (*r).clone(),
                data: std::fs::read(p).unwrap(),
            })
            .collect();
        let inp = MktInput {
            name: got.name,
            version: MetaVersion::V1,
            piece_len: 16 * 1024,
            announce: None,
            announce_list: vec![],
            private: false,
            optimize_alignment: false,
            files: mkt,
        };
        let out = build(&inp).unwrap();
        let m = &out.meta;
        let paths: Vec<&str> = m.files.iter().map(|f| f.path.as_str()).collect();
        assert!(paths.contains(&"root/2.bin"), "paths = {paths:?}");
        assert!(paths.contains(&"root/sub/1.bin"), "paths = {paths:?}");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn directory_input_walks_nested_tree_and_names_dir() {
        let d = uniq_dir("walk");
        let pkg = d.join("seedpkg");
        let deep = pkg.join("sub").join("inner");
        std::fs::create_dir_all(&deep).unwrap();
        std::fs::create_dir_all(pkg.join("emptydir")).unwrap();
        std::fs::write(pkg.join("top.bin"), vec![1u8; 10]).unwrap();
        std::fs::write(pkg.join("sub").join("zero.bin"), Vec::new()).unwrap();
        std::fs::write(deep.join("deep.bin"), vec![2u8; 10]).unwrap();
        let got = derive_inputs(&[pkg], None).unwrap();
        assert_eq!(got.name, "seedpkg", "单目录输入 name = 目录名");
        let rels: Vec<&str> = got.files.iter().map(|(r, _)| r.as_str()).collect();
        assert_eq!(
            rels,
            vec!["sub/inner/deep.bin", "sub/zero.bin", "top.bin"],
            "递归整树 + 确定性排序，空目录跳过，零长文件保留：{rels:?}"
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn common_ancestor_rejects_disjoint_components() {
        let a = PathBuf::from("/alpha/x.bin");
        let b = PathBuf::from("/beta/y.bin");
        assert!(
            common_ancestor(&[a, b]).is_none(),
            "无公共 Normal 分量 = 无公共父目录"
        );
        let c = PathBuf::from("/tmp/ra/x.bin");
        let d = PathBuf::from("/tmp/rb/y.bin");
        let got = common_ancestor(&[c, d]).expect("共享 tmp 祖先");
        assert_eq!(normal_segments(&got), vec!["tmp"]);
    }

    #[test]
    fn nested_tree_cli_contract() {
        let d = uniq_dir("contract");
        let sub = d.join("pkg").join("sub");
        std::fs::create_dir_all(&sub).unwrap();
        std::fs::write(d.join("pkg").join("a.bin"), vec![1u8; 50_000]).unwrap();
        std::fs::write(sub.join("b.bin"), vec![2u8; 30_000]).unwrap();
        let pkg = d.join("pkg");
        let got = derive_inputs(&[pkg], None).unwrap();
        assert_eq!(got.name, "pkg");
        let mkt: Vec<MktFile> = got
            .files
            .iter()
            .map(|(r, p)| MktFile {
                rel: (*r).clone(),
                data: std::fs::read(p).unwrap(),
            })
            .collect();
        let mut inp = input("pkg", vec![]);
        inp.files = mkt;
        inp.optimize_alignment = true;
        let bytes = build(&inp).unwrap().bytes;
        let text = String::from_utf8_lossy(&bytes);
        assert!(text.contains("4:name3:pkg"), "根名段: {text}");
        assert!(text.contains("3:sub"), "嵌套树目录段: {text}");
        assert!(text.contains("5:b.bin"), "嵌套树叶子段: {text}");
        assert!(text.contains("4:.pad"), "v1 默认优化对齐插入 pad");
        assert!(text.contains("4:attr1:p"), "pad 条目携带 attr p（BEP-47）");
        let meta = libtorrent::metainfo::TorrentMeta::parse(&bytes).unwrap();
        let pad = meta.files.iter().find(|f| f.is_pad_file()).unwrap();
        assert_eq!(pad.length, 16_384 - 50_000 % 16_384);
        assert!(pad.attrs.pad);
        let paths: Vec<&str> = meta.files.iter().map(|f| f.path.as_str()).collect();
        assert!(paths.contains(&"pkg/sub/b.bin"), "paths = {paths:?}");
        assert!(paths.contains(&"pkg/a.bin"), "paths = {paths:?}");
        let _ = std::fs::remove_dir_all(&d);
    }
}
