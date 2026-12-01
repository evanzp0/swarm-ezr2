pub const BT_CHUNK_SIZE: u64 = 256 * 1024;

#[must_use]
pub fn fmt_block_size(bytes: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = 1024 * 1024;
    if bytes == MB {
        "1 MB".to_string()
    } else if bytes == BT_CHUNK_SIZE {
        "256 KB".to_string()
    } else if bytes >= MB && bytes.is_multiple_of(MB) {
        format!("{} MB", bytes / MB)
    } else if bytes >= KB && bytes.is_multiple_of(KB) {
        format!("{} KB", bytes / KB)
    } else {
        format!("{bytes} B")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fmt_block_size_known_shapes() {
        assert_eq!(fmt_block_size(256 * 1024), "256 KB", "BT 块大小形态保留");
        assert_eq!(fmt_block_size(1024 * 1024), "1 MB");
        assert_eq!(fmt_block_size(2 * 1024 * 1024), "2 MB");
        assert_eq!(fmt_block_size(512 * 1024), "512 KB");
        assert_eq!(fmt_block_size(123), "123 B");
    }
}
