#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileEntry {
    pub path: String,
    pub offset: u64,
    pub length: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileStorage {
    files: Vec<FileEntry>,
    pub piece_length: u32,
    total_size: u64,
    num_pieces: u32,
}

impl FileStorage {
    pub fn new(piece_length: u32, files: Vec<(String, u64)>) -> FileStorage {
        let mut offset = 0u64;
        let files = files
            .into_iter()
            .map(|(path, length)| {
                let entry = FileEntry {
                    path,
                    offset,
                    length,
                };
                offset += length;
                entry
            })
            .collect();
        let total_size = offset;
        let num_pieces = if total_size == 0 {
            0
        } else {
            u32::try_from(total_size.div_ceil(u64::from(piece_length))).unwrap_or(u32::MAX)
        };
        FileStorage {
            files,
            piece_length,
            total_size,
            num_pieces,
        }
    }

    pub fn files(&self) -> &[FileEntry] {
        &self.files
    }

    pub fn num_files(&self) -> usize {
        self.files.len()
    }

    pub fn total_size(&self) -> u64 {
        self.total_size
    }

    pub fn num_pieces(&self) -> u32 {
        self.num_pieces
    }

    pub fn file_at(&self, index: usize) -> Option<&FileEntry> {
        self.files.get(index)
    }

    pub fn piece_size(&self, piece: u32) -> u64 {
        if piece + 1 == self.num_pieces {
            self.total_size - u64::from(piece) * u64::from(self.piece_length)
        } else {
            u64::from(self.piece_length)
        }
    }

    pub fn file_at_offset(&self, offset: u64) -> Option<usize> {
        self.files
            .iter()
            .position(|f| offset >= f.offset && offset < f.offset + f.length)
    }

    pub fn map_offset_to_piece(&self, offset: u64) -> Option<u32> {
        if offset >= self.total_size {
            return None;
        }
        Some(u32::try_from(offset / u64::from(self.piece_length)).unwrap_or(u32::MAX))
    }

    pub fn selected_pieces_of_files(&self, selected: impl IntoIterator<Item = bool>) -> Vec<u32> {
        let flags: Vec<bool> = selected.into_iter().collect();
        let mut pieces = Vec::new();
        for (idx, file) in self.files.iter().enumerate() {
            if !flags.get(idx).copied().unwrap_or(true) {
                continue;
            }
            if file.length == 0 {
                continue;
            }
            let first = (file.offset / u64::from(self.piece_length)) as u32;
            let last = ((file.offset + file.length - 1) / u64::from(self.piece_length)) as u32;
            for p in first..=last {
                if !pieces.contains(&p) {
                    pieces.push(p);
                }
            }
        }
        pieces.sort_unstable();
        pieces
    }

    pub fn bytes_of_pieces(&self, selected: impl IntoIterator<Item = bool>, pieces: &[u32]) -> u64 {
        let flags: Vec<bool> = selected.into_iter().collect();
        let plen = u64::from(self.piece_length);
        let mut total = 0u64;
        for &p in pieces {
            let piece_start = u64::from(p) * plen;
            let piece_end = piece_start + self.piece_size(p);
            for (idx, file) in self.files.iter().enumerate() {
                if !flags.get(idx).copied().unwrap_or(true) {
                    continue;
                }
                let lo = file.offset.max(piece_start);
                let hi = (file.offset + file.length).min(piece_end);
                if hi > lo {
                    total += hi - lo;
                }
            }
        }
        total
    }

    pub fn piece_covers_file(&self, piece: u32, file_index: usize) -> bool {
        let Some(file) = self.files.get(file_index) else {
            return false;
        };
        let plen = u64::from(self.piece_length);
        let start = u64::from(piece) * plen;
        let end = start + self.piece_size(piece);
        file.offset < end && file.offset + file.length > start
    }

    pub fn write_span_for_file_piece(&self, piece: u32, file_index: usize) -> Option<(u64, u64)> {
        let file = self.files.get(file_index)?;
        let plen = u64::from(self.piece_length);
        let piece_start = u64::from(piece) * plen;
        let piece_end = piece_start + self.piece_size(piece);
        let lo = file.offset.max(piece_start);
        let hi = (file.offset + file.length).min(piece_end);
        (hi > lo).then_some((lo - file.offset, hi - lo))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_file_layout() {
        let fs = FileStorage::new(1024, vec![("a.bin".into(), 2500)]);
        assert_eq!(fs.num_pieces(), 3);
        assert_eq!(fs.piece_size(0), 1024);
        assert_eq!(fs.piece_size(2), 452);
        assert_eq!(fs.file_at_offset(1023), Some(0));
        assert_eq!(fs.map_offset_to_piece(2048), Some(2));
    }

    #[test]
    fn byte_layout_follows_metainfo_order_not_tree_order() {
        let fs = FileStorage::new(
            1024,
            vec![
                ("a/x.txt".into(), 600),
                ("b/y.txt".into(), 800),
                ("a/z.txt".into(), 700),
            ],
        );
        assert_eq!(
            fs.files()
                .iter()
                .map(|f| f.path.as_str())
                .collect::<Vec<_>>(),
            vec!["a/x.txt", "b/y.txt", "a/z.txt"],
            "交错目录布局：字节布局基准 = metainfo 原序（十五轮 PieceMap 错位缺陷的根治面）"
        );
        assert_eq!(fs.file_at_offset(700), Some(1));
        assert_eq!(fs.file_at_offset(1500), Some(2));
        assert_eq!(
            fs.write_span_for_file_piece(1, 2),
            Some((0, 648)),
            "piece 1 = 字节 1024..2048；a/z.txt 位于 1400..2100，交集写入偏移 0、长 648"
        );
    }

    #[test]
    fn selected_pieces_and_bytes() {
        let fs = FileStorage::new(
            1024,
            vec![
                ("one".into(), 2048),
                ("two".into(), 500),
                ("three".into(), 1024),
            ],
        );
        let sel = [false, true, true];
        let pieces = fs.selected_pieces_of_files(sel);
        assert_eq!(pieces, vec![2, 3]);
        assert_eq!(fs.bytes_of_pieces(sel, &pieces), 1524);
        assert!(fs.piece_covers_file(2, 1));
        assert!(fs.piece_covers_file(2, 2));
        assert!(!fs.piece_covers_file(2, 0));
    }
}
