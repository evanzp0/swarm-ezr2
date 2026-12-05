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

#[cfg(test)]
mod tests {
    use super::remove_missing_ok;

    #[test]
    fn remove_missing_ok_propagates_non_notfound_error() {
        let root = crate::model::testenv::uniq_tmp_dir("ezr-hard-rmo");
        let missing = root.join("absent.bin");
        assert!(remove_missing_ok(missing.to_str().unwrap()).is_ok());
        let dir_path = root.join("nested");
        std::fs::create_dir(&dir_path).unwrap();
        let err = remove_missing_ok(dir_path.to_str().unwrap()).unwrap_err();
        assert_ne!(err.kind(), std::io::ErrorKind::NotFound);
        std::fs::remove_dir_all(&root).ok();
    }
}
