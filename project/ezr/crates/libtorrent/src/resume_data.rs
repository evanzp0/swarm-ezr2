use crate::bencode::{decode, encode, Entry};
use crate::info_hash::hex_lower;

pub const RESUME_FILE_FORMAT: &str = "libtorrent resume file";
pub const RESUME_FILE_VERSION: i64 = 1;
pub const PORT_VERSION: &str = "2.1.3.0";

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct ResumeData {
    pub infohash: [u8; 20],
    pub name: Option<String>,
    pub save_path: String,
    pub trackers: Vec<String>,
    pub pieces: Vec<u8>,
    pub file_priority: Vec<i64>,
    pub paused: bool,
    pub auto_managed: bool,
    pub total_uploaded: u64,
    pub total_downloaded: u64,
    pub active_time: i64,
    pub seeding_time: i64,
    pub added_time: i64,
    pub completed_time: i64,
    pub finished: bool,
    pub sequential: bool,
}

impl ResumeData {
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut d = Entry::Dict(Vec::new());
        d.insert("file-format", Entry::str(RESUME_FILE_FORMAT));
        d.insert("file-version", Entry::Int(RESUME_FILE_VERSION));
        d.insert("libtorrent-version", Entry::str(PORT_VERSION));
        d.insert("info-hash", Entry::Str(self.infohash.to_vec()));
        if let Some(name) = &self.name {
            d.insert("qBt-name", Entry::str(name));
        }
        d.insert("qBt-savePath", Entry::str(&self.save_path));
        d.insert("save_path", Entry::str(&self.save_path));
        let tiers: Vec<Entry> = self
            .trackers
            .iter()
            .map(|u| Entry::List(vec![Entry::str(u), Entry::Int(0)]))
            .collect();
        d.insert("trackers", Entry::List(tiers));
        d.insert("pieces", Entry::Str(self.pieces.clone()));
        let pr: Vec<Entry> = self.file_priority.iter().map(|&p| Entry::Int(p)).collect();
        d.insert("file_priority", Entry::List(pr));
        d.insert("paused", Entry::Int(i64::from(self.paused)));
        d.insert("auto_managed", Entry::Int(i64::from(self.auto_managed)));
        d.insert("total_uploaded", Entry::Int(self.total_uploaded as i64));
        d.insert("total_downloaded", Entry::Int(self.total_downloaded as i64));
        d.insert("active_time", Entry::Int(self.active_time));
        d.insert("seeding_time", Entry::Int(self.seeding_time));
        d.insert("added_time", Entry::Int(self.added_time));
        d.insert("completed_time", Entry::Int(self.completed_time));
        d.insert("qBt-seedStatus", Entry::Int(i64::from(self.finished)));
        d.insert("qBt-sequential", Entry::Int(i64::from(self.sequential)));
        encode(&d)
    }

    pub fn from_bytes(data: &[u8]) -> Option<ResumeData> {
        let root = decode(data).ok()?;
        if root
            .get("file-format")
            .and_then(|v| v.as_str_lossy())
            .as_deref()
            != Some(RESUME_FILE_FORMAT)
        {
            return None;
        }
        if root.get("file-version").and_then(|v| v.as_int()) != Some(RESUME_FILE_VERSION) {
            return None;
        }
        let raw = root.get("info-hash").and_then(|v| v.as_str_bytes())?;
        if raw.len() != 20 {
            return None;
        }
        let mut infohash = [0u8; 20];
        infohash.copy_from_slice(raw);
        let mut rd = ResumeData {
            infohash,
            name: root.get("qBt-name").and_then(|v| v.as_str_lossy()),
            save_path: root
                .get("qBt-savePath")
                .or_else(|| root.get("save_path"))
                .and_then(|v| v.as_str_lossy())
                .unwrap_or_default(),
            trackers: root
                .get("trackers")
                .and_then(|v| v.as_list())
                .map(|tiers| {
                    tiers
                        .iter()
                        .filter_map(|tier| tier.as_list().and_then(|l| l.first()))
                        .filter_map(|u| u.as_str_lossy())
                        .collect()
                })
                .unwrap_or_default(),
            pieces: root
                .get("pieces")
                .and_then(|v| v.as_str_bytes())
                .map(<[u8]>::to_vec)
                .unwrap_or_default(),
            file_priority: root
                .get("file_priority")
                .and_then(|v| v.as_list())
                .map(|l| l.iter().filter_map(|p| p.as_int()).collect())
                .unwrap_or_default(),
            paused: root.get("paused").and_then(|v| v.as_int()).unwrap_or(0) != 0,
            auto_managed: root
                .get("auto_managed")
                .and_then(|v| v.as_int())
                .unwrap_or(0)
                != 0,
            total_uploaded: root
                .get("total_uploaded")
                .and_then(|v| v.as_int())
                .unwrap_or(0)
                .max(0) as u64,
            total_downloaded: root
                .get("total_downloaded")
                .and_then(|v| v.as_int())
                .unwrap_or(0)
                .max(0) as u64,
            active_time: root
                .get("active_time")
                .and_then(|v| v.as_int())
                .unwrap_or(0),
            seeding_time: root
                .get("seeding_time")
                .and_then(|v| v.as_int())
                .unwrap_or(0),
            added_time: root.get("added_time").and_then(|v| v.as_int()).unwrap_or(0),
            completed_time: root
                .get("completed_time")
                .and_then(|v| v.as_int())
                .unwrap_or(0),
            finished: root
                .get("qBt-seedStatus")
                .and_then(|v| v.as_int())
                .unwrap_or(0)
                != 0,
            sequential: root
                .get("qBt-sequential")
                .and_then(|v| v.as_int())
                .unwrap_or(0)
                != 0,
        };
        rd.total_uploaded = rd.total_uploaded.min(i64::MAX as u64);
        rd.total_downloaded = rd.total_downloaded.min(i64::MAX as u64);
        Some(rd)
    }

    pub fn pieces_bitcount(&self, num_pieces: u32) -> usize {
        let bits = (num_pieces as usize).min(self.pieces.len() * 8);
        (0..bits)
            .filter(|&i| self.pieces[i / 8] >> (7 - i % 8) & 1 == 1)
            .count()
    }

    pub fn hex_id(&self) -> String {
        hex_lower(&self.infohash)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> ResumeData {
        ResumeData {
            infohash: [7u8; 20],
            name: Some("pack".into()),
            save_path: "/tmp/dl".into(),
            trackers: vec!["http://t1/a".into(), "udp://t2:80/a".into()],
            pieces: vec![0b1010_0000, 0b0100_0000],
            file_priority: vec![4, 0, 7],
            paused: true,
            auto_managed: true,
            total_uploaded: 123456,
            total_downloaded: 654321,
            active_time: 60,
            seeding_time: 30,
            added_time: 1700000000,
            completed_time: 1700000100,
            finished: false,
            sequential: true,
        }
    }

    #[test]
    fn round_trip_preserves_all_fields() {
        let rd = sample();
        let back = ResumeData::from_bytes(&rd.to_bytes()).unwrap();
        assert_eq!(rd, back);
        assert_eq!(back.hex_id(), "07".repeat(20));
    }

    #[test]
    fn rejects_foreign_format() {
        assert!(ResumeData::from_bytes(b"d10:file-format7:foreignee").is_none());
        let mut rd = sample();
        let mut data = rd.to_bytes();
        data[10] = b'9';
        assert!(ResumeData::from_bytes(&data).is_none());
        let _ = &mut data;
        rd.pieces.clear();
        let _ = &mut data;
    }

    #[test]
    fn pieces_bitcount_counts_set_bits() {
        let rd = ResumeData {
            pieces: vec![0b1010_0000, 0b0100_0000],
            ..sample()
        };
        assert_eq!(rd.pieces_bitcount(9), 2);
        assert_eq!(rd.pieces_bitcount(16), 3);
        assert_eq!(rd.pieces_bitcount(100), 3);
    }
}
