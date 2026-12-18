use std::path::PathBuf;

use sha1::{Digest, Sha1};

use crate::bitfield::Bitfield;

#[derive(Clone)]
pub struct Storage {
    save_path: PathBuf,
    layout: crate::file_storage::FileStorage,
    pieces: Vec<[u8; 20]>,
}

impl Storage {
    pub fn new(
        save_path: PathBuf,
        layout: crate::file_storage::FileStorage,
        pieces: Vec<[u8; 20]>,
    ) -> Storage {
        Storage {
            save_path,
            layout,
            pieces,
        }
    }

    pub fn num_pieces(&self) -> u32 {
        self.layout.num_pieces()
    }

    pub fn piece_length(&self) -> u32 {
        self.layout.piece_length
    }

    pub fn files(&self) -> &[crate::file_storage::FileEntry] {
        self.layout.files()
    }

    fn abs_path(&self, file_path: &str) -> PathBuf {
        let mut path = self.save_path.clone();
        for seg in file_path.split('/') {
            path.push(seg);
        }
        path
    }

    pub async fn ensure_files(&self) -> std::io::Result<()> {
        for entry in self.layout.files() {
            if entry.length == 0 {
                continue;
            }
            let path = self.abs_path(&entry.path);
            if let Some(parent) = path.parent() {
                tokio::fs::create_dir_all(parent).await?;
            }
            if !tokio::fs::try_exists(&path).await.unwrap_or(false) {
                tokio::fs::File::create(&path).await?;
            }
        }
        Ok(())
    }

    pub async fn write_at(&self, absolute_offset: u64, data: &[u8]) -> Result<(), String> {
        let mut cursor = absolute_offset;
        let mut data_slice = data;
        while !data_slice.is_empty() {
            let Some(file_index) = self.layout.file_at_offset(cursor) else {
                return Err(format!("写入偏移越界：{cursor}"));
            };
            let entry = &self.layout.files()[file_index];
            let file_start = cursor - entry.offset;
            let space = entry.length - file_start;
            let take = space.min(data_slice.len() as u64) as usize;
            let path = self.abs_path(&entry.path);
            use tokio::io::{AsyncSeekExt, AsyncWriteExt};
            let mut file = tokio::fs::OpenOptions::new()
                .create(true)
                .write(true)
                .open(&path)
                .await
                .map_err(|e| format!("打开 {} 失败：{e}", entry.path))?;
            file.seek(std::io::SeekFrom::Start(file_start))
                .await
                .map_err(|e| e.to_string())?;
            file.write_all(&data_slice[..take])
                .await
                .map_err(|e| e.to_string())?;
            cursor += take as u64;
            data_slice = &data_slice[take..];
        }
        Ok(())
    }

    pub async fn read_at(&self, absolute_offset: u64, len: u64) -> Result<Vec<u8>, String> {
        let end = absolute_offset + len;
        let mut out = Vec::with_capacity(len as usize);
        let mut cursor = absolute_offset;
        while cursor < end {
            let Some(file_index) = self.layout.file_at_offset(cursor) else {
                break;
            };
            let entry = &self.layout.files()[file_index];
            let file_start = cursor - entry.offset;
            let want = (end - cursor).min(entry.length - file_start);
            let path = self.abs_path(&entry.path);
            use tokio::io::{AsyncReadExt, AsyncSeekExt};
            let mut file = tokio::fs::File::open(&path)
                .await
                .map_err(|e| format!("打开 {} 失败：{e}", entry.path))?;
            file.seek(std::io::SeekFrom::Start(file_start))
                .await
                .map_err(|e| e.to_string())?;
            let mut buf = vec![0u8; want as usize];
            let mut read_total = 0usize;
            while read_total < buf.len() {
                let n = file
                    .read(&mut buf[read_total..])
                    .await
                    .map_err(|e| format!("读取 {} 失败：{e}", entry.path))?;
                if n == 0 {
                    break;
                }
                read_total += n;
            }
            out.extend_from_slice(&buf);
            cursor += want;
        }
        Ok(out)
    }

    pub fn piece_offset(&self, piece: u32) -> u64 {
        u64::from(piece) * u64::from(self.layout.piece_length)
    }

    pub async fn read_piece(&self, piece: u32) -> Result<Vec<u8>, String> {
        let size = self.layout.piece_size(piece);
        self.read_at(self.piece_offset(piece), size).await
    }

    pub fn hash_matches(&self, piece: u32, data: &[u8]) -> bool {
        match self.pieces.get(piece as usize) {
            Some(expected) => {
                let mut hasher = Sha1::new();
                hasher.update(data);
                hasher.finalize()[..] == expected[..]
            }
            None => false,
        }
    }

    pub async fn recheck_piece(&self, piece: u32) -> bool {
        match self.read_piece(piece).await {
            Ok(data) => self.hash_matches(piece, &data),
            Err(_) => false,
        }
    }

    pub async fn recheck_all(&self) -> (Vec<u32>, usize) {
        let mut have = Vec::new();
        for piece in 0..self.num_pieces() {
            if self.recheck_piece(piece).await {
                have.push(piece);
            }
        }
        let total = self.num_pieces() as usize;
        (have, total)
    }

    pub fn file_bytes_from_pieces(
        &self,
        have: &Bitfield,
        selected: impl IntoIterator<Item = bool>,
    ) -> Vec<u64> {
        let selected: Vec<bool> = selected.into_iter().collect();
        let mut out = vec![0u64; self.layout.num_files()];
        for piece in have.ones() {
            let piece_size = self.layout.piece_size(piece as u32);
            let start = u64::from(piece as u32) * u64::from(self.layout.piece_length);
            let end = start + piece_size;
            for (idx, entry) in self.layout.files().iter().enumerate() {
                if !selected.get(idx).copied().unwrap_or(true) {
                    continue;
                }
                let lo = entry.offset.max(start);
                let hi = (entry.offset + entry.length).min(end);
                if hi > lo {
                    out[idx] += hi - lo;
                }
            }
        }
        out
    }

    pub fn absolute_span_of_block(
        &self,
        index: u32,
        begin: u32,
        length: u32,
    ) -> Result<(u64, u64), String> {
        let piece_offset = self.piece_offset(index);
        if u64::from(begin) >= self.layout.piece_size(index) {
            return Err("块起始越界".into());
        }
        let max_len = self.layout.piece_size(index) - u64::from(begin);
        let length = u64::from(length).min(max_len);
        Ok((piece_offset + u64::from(begin), length))
    }

    pub fn piece_size(&self, piece: u32) -> u64 {
        self.layout.piece_size(piece)
    }

    pub fn block_len(&self, block: crate::piece_picker::PieceBlock) -> u64 {
        let size = self.piece_size(block.piece);
        let blocks = size.div_ceil(u64::from(crate::piece_picker::MAX_BLOCK_SIZE));
        if block.block + 1 == blocks as u32 {
            size - u64::from(block.block) * crate::piece_picker::MAX_BLOCK_SIZE
        } else {
            u64::from(crate::piece_picker::MAX_BLOCK_SIZE)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::file_storage::FileStorage;

    fn test_storage(dir: &std::path::Path) -> Storage {
        let layout = FileStorage::new(
            1024,
            vec![
                ("a/x.bin".into(), 700),
                ("b/y.bin".into(), 800),
                ("a/z.bin".into(), 700),
            ],
        );
        let mut pieces: Vec<[u8; 20]> = Vec::new();
        let content: Vec<Vec<u8>> = [
            (0..1024).collect::<Vec<u32>>(),
            (1024..2048).collect::<Vec<u32>>(),
            (2048..2200).collect::<Vec<u32>>(),
        ]
        .iter()
        .map(|range| range.iter().map(|&i| (i % 251) as u8).collect())
        .collect();
        for data in &content {
            let mut hasher = Sha1::new();
            hasher.update(data);
            let raw: [u8; 20] = hasher.finalize()[..].try_into().unwrap();
            pieces.push(raw);
        }
        Storage::new(dir.into(), layout, pieces)
    }

    #[tokio::test]
    async fn write_read_and_piece_hash_round_trip() {
        let dir = std::env::temp_dir().join(format!("lt-storage-{}", std::process::id()));
        tokio::fs::create_dir_all(&dir).await.unwrap();
        let storage = test_storage(&dir);
        storage.ensure_files().await.unwrap();
        let payload: Vec<u8> = (0..1024).map(|i| (i % 251) as u8).collect();
        storage.write_at(0, &payload).await.unwrap();
        assert!(storage.recheck_piece(0).await);
        let mid = storage.read_at(500, 100).await.unwrap();
        assert_eq!(mid.len(), 100);
        assert_eq!(mid[0], (500 % 251) as u8);
        assert!(!storage.recheck_piece(1).await);
        storage.write_at(1500, &[7u8; 500]).await.unwrap();
        let spanning = storage.read_at(650, 1024).await.unwrap();
        assert_eq!(spanning.len(), 1024);
        assert_eq!(&spanning[..374], &payload[650..]);
        assert_eq!(spanning[374], 0, "y.bin 1024..1500 未写入段补零");
        assert_eq!(spanning[850], 7, "z.bin 1500 起为已写入的 500 字节 7 段");
        let _ = tokio::fs::remove_dir_all(&dir).await;
    }

    #[tokio::test]
    async fn recheck_all_reports_only_matching_pieces() {
        let dir = std::env::temp_dir().join(format!("lt-storage-re-{}", std::process::id()));
        tokio::fs::create_dir_all(&dir).await.unwrap();
        let storage = test_storage(&dir);
        storage.ensure_files().await.unwrap();
        let payload: Vec<u8> = (2048u32..2200).map(|i| (i % 251) as u8).collect();
        storage.write_at(2048, &payload).await.unwrap();
        let (have, total) = storage.recheck_all().await;
        assert_eq!(have, vec![2]);
        assert_eq!(total, 3);
        let mut bf = Bitfield::new(3);
        bf.set(2);
        let bytes = storage.file_bytes_from_pieces(&bf, [true, true, true]);
        assert_eq!(bytes, vec![0, 0, 152]);
        let _ = tokio::fs::remove_dir_all(&dir).await;
    }
}
