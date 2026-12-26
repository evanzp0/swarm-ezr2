use serde::{Deserialize, Serialize};

use super::consistency::ServerStamp;
use super::{Checksum, Protocol};

pub const SIDECAR_VERSION: u32 = 2;

pub type SidecarSegment = (u64, u64, u64);

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Sidecar {
    pub version: u32,
    pub size: u64,
    pub validators: SidecarValidators,
    pub segments: Vec<SidecarSegment>,
    pub downloaded: u64,
    pub content_type: Option<String>,
    pub expected: Option<ChecksumCompat>,
    pub task: SidecarTask,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct SidecarValidators {
    pub etag: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub etag_host: Option<String>,
    pub last_modified: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub digests: Vec<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub by_digest: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ChecksumCompat {
    pub algo: String,
    pub value: String,
}

impl From<&Checksum> for ChecksumCompat {
    fn from(c: &Checksum) -> Self {
        ChecksumCompat {
            algo: c.algo.to_string(),
            value: c.value.clone(),
        }
    }
}

impl TryFrom<&ChecksumCompat> for Checksum {
    type Error = ();

    fn try_from(c: &ChecksumCompat) -> Result<Self, ()> {
        let idx = super::checksum::algo_index_by_name(&c.algo).ok_or(())?;
        Ok(Checksum {
            algo: super::checksum::CHECKSUM_ALGOS[idx].0,
            value: c.value.clone(),
        })
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct SidecarTask {
    pub id: u32,
    pub added_at: u64,
    pub save_dir: String,
    pub concurrency: usize,
    pub protocol: Protocol,
}

impl Sidecar {
    #[must_use]
    pub fn build(
        validators: SidecarValidators,
        size: u64,
        segments: &[SidecarSegment],
        content_type: Option<String>,
        expected: Option<&Checksum>,
        task: SidecarTask,
    ) -> Sidecar {
        let segs: Vec<SidecarSegment> =
            segments.iter().map(|&(s, c, e)| (s, c.min(e), e)).collect();
        let downloaded = segs.iter().map(|&(s, c, _)| c.saturating_sub(s)).sum();
        Sidecar {
            version: SIDECAR_VERSION,
            size,
            validators,
            segments: segs,
            downloaded,
            content_type,
            expected: expected.map(ChecksumCompat::from),
            task,
        }
    }

    #[must_use]
    pub fn stamp(&self) -> ServerStamp {
        ServerStamp {
            etag: self.validators.etag.clone(),
            last_modified: self.validators.last_modified.clone(),
            size: Some(self.size),
        }
    }

    pub fn save(&self, path: &str) -> std::io::Result<()> {
        super::save_json_atomic(self, path)
    }

    #[must_use]
    pub fn load(path: &str) -> Option<Sidecar> {
        let text = std::fs::read_to_string(path).ok()?;
        let sc: Sidecar = serde_json::from_str(&text).ok()?;
        if sc.version != SIDECAR_VERSION {
            return None;
        }
        Some(sc)
    }

    pub fn remove(path: &str) -> std::io::Result<()> {
        super::remove_missing_ok(path)
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;
    use crate::model::Protocol;

    fn tmp_dir() -> String {
        use std::sync::atomic::{AtomicU32, Ordering};
        static SEQ: AtomicU32 = AtomicU32::new(0);
        let seq = SEQ.fetch_add(1, Ordering::Relaxed);
        let d = std::env::temp_dir().join(format!(
            "ezr-side-{}-{}-{}",
            std::process::id(),
            seq,
            unix_ms()
        ));
        std::fs::create_dir_all(&d).unwrap();
        d.to_string_lossy().to_string()
    }

    fn unix_ms() -> u128 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0)
    }

    fn validators() -> SidecarValidators {
        SidecarValidators {
            etag: Some("\"abc123\"".to_string()),
            etag_host: Some("cdn.example".to_string()),
            last_modified: Some("Mon, 09 Feb 2026 00:00:00 GMT".to_string()),
            digests: vec!["x-oss-hash-crc64ecma=951".to_string()],
            by_digest: false,
        }
    }

    fn sample() -> Sidecar {
        Sidecar::build(
            validators(),
            10_000_000,
            &[
                (0, 2_000_000, 3_000_000),
                (3_000_000, 3_500_000, 10_000_000),
            ],
            Some("application/octet-stream".to_string()),
            Some(&Checksum {
                algo: "SHA-256",
                value: "ab".repeat(32),
            }),
            SidecarTask {
                id: 7,
                added_at: 1_700_000_000,
                save_dir: "/dl".to_string(),
                concurrency: 4,
                protocol: Protocol::Http,
            },
        )
    }

    #[test]
    fn roundtrip_preserves_everything() {
        let sc = sample();
        let dir = tmp_dir();
        let p = format!("{dir}/f.bin.ezr");
        sc.save(&p).unwrap();
        let loaded = Sidecar::load(&p).unwrap();
        assert_eq!(sc, loaded);
        assert_eq!(loaded.version, 2);
        assert_eq!(loaded.downloaded, 2_500_000, "downloaded = Σ(cursor-start)");
        assert_eq!(
            loaded.segments,
            vec![
                (0, 2_000_000, 3_000_000),
                (3_000_000, 3_500_000, 10_000_000)
            ]
        );
        assert_eq!(
            loaded.validators.digests,
            vec!["x-oss-hash-crc64ecma=951".to_string()],
            "摘要族 validators 入库（D98）"
        );
        assert_eq!(loaded.validators.etag_host.as_deref(), Some("cdn.example"));
        assert_eq!(loaded.task.id, 7);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn atomic_write_leaves_no_tmp() {
        let sc = sample();
        let dir = tmp_dir();
        let p = format!("{dir}/f.bin.ezr");
        sc.save(&p).unwrap();
        assert!(!Path::new(&format!("{p}.tmp")).exists());
        assert!(Path::new(&p).exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn corrupt_file_loads_none() {
        let dir = tmp_dir();
        let p = format!("{dir}/broken.ezr");
        std::fs::write(&p, "{not json").unwrap();
        assert!(Sidecar::load(&p).is_none());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn wrong_version_loads_none() {
        let dir = tmp_dir();
        let p = format!("{dir}/v.ezr");
        let mut sc = sample();
        sc.version = 99;
        sc.save(&p).unwrap();
        assert!(Sidecar::load(&p).is_none());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn v1_blocks_format_loads_none() {
        let dir = tmp_dir();
        let p = format!("{dir}/blocks.ezr");
        let v1 = serde_json::json!({
            "version": 1,
            "size": 2_500_000,
            "etag": "abc123",
            "last_modified": "Mon, 09 Feb 2026 00:00:00 GMT",
            "block_size": 1_000_000,
            "block_count": 3,
            "blocks": [1_000_000, 400_000, 0],
            "downloaded": 1_400_000,
            "non_resumable": false,
            "expected": null,
            "task": {
                "id": 7,
                "added_at": 1_700_000_000,
                "save_dir": "/dl",
                "concurrency": 4,
                "protocol": "Http"
            }
        });
        std::fs::write(&p, v1.to_string()).unwrap();
        assert!(
            Sidecar::load(&p).is_none(),
            "v1 blocks 台账按无台账处理（D98/D90 扩面）"
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn v1_dynamic_format_loads_none() {
        let dir = tmp_dir();
        let p = format!("{dir}/dyn.ezr");
        let v1 = serde_json::json!({
            "version": 1,
            "size": 10_000_000,
            "etag": "dyn123",
            "last_modified": null,
            "block_size": 0,
            "block_count": 0,
            "blocks": [],
            "downloaded": 2_500_000,
            "non_resumable": false,
            "expected": null,
            "task": {
                "id": 9,
                "added_at": 1_700_000_000,
                "save_dir": "/dl",
                "concurrency": 8,
                "protocol": "Http"
            },
            "scheduler": "dynamic",
            "segments": [[0, 2_000_000], [3_000_000, 3_500_000]]
        });
        std::fs::write(&p, v1.to_string()).unwrap();
        assert!(
            Sidecar::load(&p).is_none(),
            "v1.62 动态台账按无台账处理（D98/D90 扩面）"
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn sidecar_json_has_no_url_or_scheduler_keys() {
        let sc = sample();
        let text = serde_json::to_string(&sc).unwrap();
        assert!(!text.contains("url"), "台账不得含 url 键: {text}");
        assert!(!text.contains("final_url"), "台账不得含 final_url 键");
        assert!(!text.contains("scheduler"), "scheduler 字段退役（D98）");
        assert!(!text.contains("block_size"), "块字段随块语义退役");
    }

    #[test]
    fn no_url_fields_roundtrip_with_url_key_present_in_old_file() {
        let dir = tmp_dir();
        let p = format!("{dir}/legacy.ezr");
        let mut sc = sample();
        sc.version = 2;
        sc.save(&p).unwrap();
        let mut v: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&p).unwrap()).unwrap();
        v["url"] = "http://old.example/f.bin".into();
        v["final_url"] = "http://old.example/fin.bin".into();
        std::fs::write(&p, v.to_string()).unwrap();
        let loaded = Sidecar::load(&p).expect("未知键忽略（零迁移口径）");
        let p2 = format!("{dir}/rewritten.ezr");
        loaded.save(&p2).unwrap();
        let text = std::fs::read_to_string(&p2).unwrap();
        assert!(!text.contains("\"url\""), "新序列化不得回写 url 键: {text}");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn checksum_compat_roundtrip() {
        let orig = Checksum {
            algo: "Adler-32",
            value: "89d81b".to_string(),
        };
        let compat: ChecksumCompat = ChecksumCompat::from(&orig);
        let back = Checksum::try_from(&compat).unwrap();
        assert_eq!(back.algo, "Adler-32");
        assert_eq!(back.value, "89d81b");
        let bad = ChecksumCompat {
            algo: "CRC32".to_string(),
            value: "00".to_string(),
        };
        assert!(Checksum::try_from(&bad).is_err());
    }

    #[test]
    fn cursor_clamped_to_end_on_build() {
        let sc = Sidecar::build(
            SidecarValidators::default(),
            1_000,
            &[(0, 1_500, 1_000)],
            None,
            None,
            SidecarTask {
                id: 1,
                added_at: 0,
                save_dir: "/dl".to_string(),
                concurrency: 1,
                protocol: Protocol::Http,
            },
        );
        assert_eq!(sc.segments, vec![(0, 1_000, 1_000)]);
        assert_eq!(sc.downloaded, 1_000, "downloaded 不因越界 cursor 虚增");
    }

    #[test]
    fn remove_missing_is_ok() {
        assert!(Sidecar::remove("/nonexistent/x.ezr").is_ok());
    }

    #[test]
    fn mut_sidecar_stamp_reflects_validators_and_size() {
        let st = sample().stamp();
        assert_eq!(
            st.etag.as_deref(),
            Some("\"abc123\""),
            "stamp.etag 来自 validators（Default 替换 mutant 必杀）"
        );
        assert_eq!(
            st.last_modified.as_deref(),
            Some("Mon, 09 Feb 2026 00:00:00 GMT"),
            "stamp.last_modified 来自 validators"
        );
        assert_eq!(st.size, Some(10_000_000), "stamp.size 来自 sidecar.size");
    }

    #[test]
    fn mut_sidecar_remove_deletes_file_then_tolerates_missing() {
        let sc = sample();
        let dir = tmp_dir();
        let p = format!("{dir}/f.bin.ezr");
        sc.save(&p).unwrap();
        Sidecar::remove(&p).unwrap();
        assert!(
            !Path::new(&p).exists(),
            "remove 后盘上文件必须消失（Ok(()) 体替换 mutant 必杀）"
        );
        Sidecar::remove(&p).unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
