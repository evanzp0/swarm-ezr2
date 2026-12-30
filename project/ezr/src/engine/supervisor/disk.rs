use std::path::Path;
use std::time::Duration;

use crate::engine::fault::Error as Fault;

pub(crate) const MARGIN: u64 = 128 << 20;
pub(crate) const PROBE_TIMEOUT: Duration = Duration::from_secs(5);
pub(crate) const FAT32_MAX: u64 = (4 << 30) - 1;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Volume {
    pub(crate) free: u64,
    pub(crate) file_system: String,
}

pub(crate) fn volume_of(path: &Path) -> Option<Volume> {
    let path = if path.as_os_str().is_empty() {
        Path::new(".")
    } else {
        path
    };
    let path = std::path::absolute(path).ok()?;
    let dir = path.ancestors().find(|p| p.is_dir())?;
    let free = fs2::free_space(dir).ok()?;
    Some(Volume {
        free,
        file_system: file_system_of(dir).unwrap_or_default(),
    })
}

pub(crate) async fn probe(path: std::path::PathBuf) -> Option<Volume> {
    let task = tokio::task::spawn_blocking(move || volume_of(&path));
    tokio::time::timeout(PROBE_TIMEOUT, task).await.ok()?.ok()?
}

pub(crate) fn check(volume: &Volume, size: u64) -> Result<(), Fault> {
    let fs = volume.file_system.to_ascii_uppercase();
    if size > FAT32_MAX && matches!(fs.as_str(), "FAT32" | "FAT" | "VFAT" | "MSDOS") {
        return Err(Fault::TooBigForDrive {
            size,
            file_system: volume.file_system.clone(),
        });
    }
    let needed = size.saturating_add(MARGIN);
    if needed > volume.free {
        return Err(Fault::NoSpace {
            needed,
            free: volume.free,
        });
    }
    Ok(())
}

pub(crate) async fn preflight(path: &Path, size: u64) -> Result<(), Fault> {
    let Some(volume) = probe(path.to_path_buf()).await else {
        return Ok(());
    };
    check(&volume, size)
}

#[cfg(target_os = "linux")]
fn mount_entry(line: &str) -> Option<(String, String)> {
    let mut fields = line.split_whitespace();
    let _dev = fields.next()?;
    let mount = fields.next()?;
    let fs_type = fields.next()?;
    Some((unescape_mount(mount), fs_type.to_owned()))
}

fn better_mount(best: &mut Option<(usize, String)>, dir: &Path, mount: &str, fs_type: &str) {
    let m = std::path::PathBuf::from(mount);
    if dir.starts_with(&m) {
        let len = mount.len();
        if best.as_ref().is_none_or(|(l, _)| len > *l) {
            *best = Some((len, fs_type.to_owned()));
        }
    }
}

fn file_system_of(dir: &Path) -> Option<String> {
    let mounts = std::fs::read_to_string("/proc/mounts").ok()?;
    let dir = std::path::absolute(dir).ok()?;
    let mut best: Option<(usize, String)> = None;
    for line in mounts.lines() {
        let (mount, fs_type) = mount_entry(line)?;
        better_mount(&mut best, &dir, &mount, &fs_type);
    }
    best.map(|(_, fs)| fs)
}

#[cfg(target_os = "linux")]
fn unescape_mount(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'\\' && i + 3 < bytes.len() {
            let hex = &s[i + 1..i + 4];
            if let Ok(v) = u8::from_str_radix(hex, 8) {
                out.push(v as char);
                i += 4;
                continue;
            }
        }
        out.push(char::from(bytes[i]));
        i += 1;
    }
    out
}

#[cfg(not(target_os = "linux"))]
fn file_system_of(_dir: &Path) -> Option<String> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_no_space_reports_needed_and_free() {
        let vol = Volume {
            free: 100,
            file_system: String::new(),
        };
        let e = check(&vol, 1_000).expect_err("不足拒绝");
        match e {
            Fault::NoSpace { needed, free } => {
                assert_eq!(needed, 1_000 + MARGIN);
                assert_eq!(free, 100, "free 报真实剩余而非 needed");
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn check_exact_fit_with_margin_passes() {
        let vol = Volume {
            free: 1_000 + MARGIN,
            file_system: String::new(),
        };
        assert!(check(&vol, 1_000).is_ok(), "恰好含边际 = 通过");
        let tight = Volume {
            free: 1_000,
            file_system: String::new(),
        };
        assert!(check(&tight, 1_000).is_err(), "缺边际 = 拒绝");
    }

    #[test]
    fn check_fat32_too_big_only_on_fat_family() {
        let fat = Volume {
            free: u64::MAX,
            file_system: "vfat".to_string(),
        };
        let e = check(&fat, FAT32_MAX + 1).expect_err("FAT32 超限拒绝");
        match e {
            Fault::TooBigForDrive { size, file_system } => {
                assert_eq!(size, FAT32_MAX + 1);
                assert_eq!(file_system, "vfat");
            }
            other => panic!("{other:?}"),
        }
        let ext4 = Volume {
            free: u64::MAX,
            file_system: "ext4".to_string(),
        };
        assert!(check(&ext4, FAT32_MAX + 1).is_ok(), "ext4 无 4 GB 上限");
        assert!(check(&fat, FAT32_MAX).is_ok(), "恰 4 GiB-1 = FAT32 上限内");
    }

    #[test]
    fn volume_of_missing_dir_probes_nearest_ancestor() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-disk-probe");
        let p = dir.join("no/such/deep");
        std::fs::create_dir_all(&dir).unwrap();
        let v = volume_of(&p).expect("最近存在祖先可探测");
        assert!(v.free > 0, "空闲字节可读");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn linux_fs_detection_finds_mount_fs() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-disk-fs");
        std::fs::create_dir_all(&dir).unwrap();
        let fs = file_system_of(&dir);
        if let Ok(mounts) = std::fs::read_to_string("/proc/mounts") {
            let has_root = mounts
                .lines()
                .any(|l| l.split_whitespace().nth(2).is_some());
            if has_root {
                assert!(fs.is_some(), "/proc/mounts 可用时 fs 名可探测");
            }
        }
        std::fs::remove_dir_all(&dir).ok();
    }
}
