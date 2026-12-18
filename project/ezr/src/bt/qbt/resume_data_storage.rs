use std::path::{Path, PathBuf};

use libtorrent::resume_data::ResumeData;
use libtorrent::torrent_info::TorrentMeta;

pub const BT_BACKUP_DIR: &str = "BT_backup";
pub const FASTRESUME_EXT: &str = "fastresume";
pub const TORRENT_EXT: &str = "torrent";

pub struct BencodeResumeDataStorage {
    root: PathBuf,
}

impl BencodeResumeDataStorage {
    pub fn new(root: impl AsRef<Path>) -> BencodeResumeDataStorage {
        BencodeResumeDataStorage {
            root: root.as_ref().to_path_buf(),
        }
    }

    pub fn backup_dir(&self) -> PathBuf {
        self.root.join(BT_BACKUP_DIR)
    }

    fn ensure_backup_dir(&self) -> std::io::Result<PathBuf> {
        let dir = self.backup_dir();
        std::fs::create_dir_all(&dir)?;
        Ok(dir)
    }

    fn fastresume_path(&self, infohash: &[u8; 20]) -> PathBuf {
        let hex = libtorrent::info_hash::hex_lower(infohash);
        self.backup_dir().join(format!("{hex}.{FASTRESUME_EXT}"))
    }

    fn torrent_path(&self, infohash: &[u8; 20]) -> PathBuf {
        let hex = libtorrent::info_hash::hex_lower(infohash);
        self.backup_dir().join(format!("{hex}.{TORRENT_EXT}"))
    }

    pub fn store(&self, resume: &ResumeData) -> std::io::Result<PathBuf> {
        self.ensure_backup_dir()?;
        let path = self.fastresume_path(&resume.infohash);
        let tmp = path.with_extension("fastresume.tmp");
        std::fs::write(&tmp, resume.to_bytes())?;
        std::fs::rename(&tmp, &path)?;
        Ok(path)
    }

    pub fn load(&self, infohash: &[u8; 20]) -> Option<ResumeData> {
        let path = self.fastresume_path(infohash);
        let bytes = std::fs::read(path).ok()?;
        ResumeData::from_bytes(&bytes)
    }

    pub fn store_torrent(&self, meta: &TorrentMeta) -> std::io::Result<PathBuf> {
        self.ensure_backup_dir()?;
        let path = self.torrent_path(&meta.infohash);
        std::fs::write(&path, &meta.info_bytes)?;
        Ok(path)
    }

    pub fn load_torrent(&self, infohash: &[u8; 20]) -> Option<TorrentMeta> {
        let path = self.torrent_path(infohash);
        let info = std::fs::read(path).ok()?;
        TorrentMeta::from_info_bytes(&info).ok()
    }

    pub fn remove(&self, infohash: &[u8; 20]) {
        let _ = std::fs::remove_file(self.fastresume_path(infohash));
        let _ = std::fs::remove_file(self.torrent_path(infohash));
    }

    pub fn list(&self) -> Vec<[u8; 20]> {
        let dir = self.backup_dir();
        let Ok(entries) = std::fs::read_dir(dir) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for entry in entries.flatten() {
            let name = entry.file_name();
            let Some(name) = name.to_str() else {
                continue;
            };
            let Some((hex, _)) = name.split_once('.') else {
                continue;
            };
            if let Some(hash) = libtorrent::info_hash::InfoHash::from_hex(hex) {
                out.push(hash.0);
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_resume(infohash: [u8; 20]) -> ResumeData {
        ResumeData {
            infohash,
            name: Some("pack".into()),
            save_path: "/tmp/x".into(),
            trackers: vec!["http://t/a".into()],
            pieces: vec![0b1010_0000],
            file_priority: vec![4, 0],
            paused: false,
            auto_managed: true,
            total_uploaded: 10,
            total_downloaded: 20,
            active_time: 1,
            seeding_time: 0,
            added_time: 1700000000,
            completed_time: 0,
            finished: false,
            sequential: false,
        }
    }

    #[test]
    fn fastresume_store_load_round_trip() {
        let dir = tempfile::tempdir().unwrap();
        let storage = BencodeResumeDataStorage::new(dir.path());
        let infohash = [7u8; 20];
        let resume = sample_resume(infohash);
        let path = storage.store(&resume).unwrap();
        assert!(path.ends_with("0707070707070707070707070707070707070707.fastresume"));
        assert_eq!(storage.load(&infohash), Some(resume));
        assert_eq!(storage.list(), vec![infohash]);
        storage.remove(&infohash);
        assert_eq!(storage.load(&infohash), None);
    }

    #[test]
    fn torrent_sidecar_store_and_load() {
        let dir = tempfile::tempdir().unwrap();
        let storage = BencodeResumeDataStorage::new(dir.path());
        let mut info = libtorrent::bencode::Entry::Dict(Vec::new());
        info.insert("name", libtorrent::bencode::Entry::str("side.bin"));
        info.insert("piece length", libtorrent::bencode::Entry::int(1024));
        info.insert("length", libtorrent::bencode::Entry::int(100));
        info.insert("pieces", libtorrent::bencode::Entry::Str(vec![1u8; 20]));
        let meta = TorrentMeta::from_info_bytes(&libtorrent::bencode::encode(&info)).unwrap();
        storage.store_torrent(&meta).unwrap();
        let back = storage.load_torrent(&meta.infohash).unwrap();
        assert_eq!(back.infohash, meta.infohash);
        assert_eq!(back.name, "side.bin");
    }
}
