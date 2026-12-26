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
    use super::{remove_missing_ok, save_json_atomic};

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

    #[test]
    fn mut_persist_save_json_atomic_persists_changed_value() {
        let root = crate::model::testenv::uniq_tmp_dir("ezr-hard-sja");
        let path = root.join("state.json");
        let p = path.to_str().unwrap().to_string();
        let v1 = serde_json::json!({"gen": 1});
        let v2 = serde_json::json!({"gen": 2});
        save_json_atomic(&v1, &p).unwrap();
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(&std::fs::read(&path).unwrap()).unwrap(),
            v1,
            "首写必须落盘（save_json_atomic 体替换 mutant 必杀）"
        );
        assert!(
            !path.with_extension("json.tmp").exists(),
            "原子写完成后 tmp 必须已改名消失"
        );
        save_json_atomic(&v2, &p).unwrap();
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(&std::fs::read(&path).unwrap()).unwrap(),
            v2,
            "内容变化必须重写（同内容短路判据 ==→!= mutant 必杀）"
        );
        std::fs::remove_dir_all(&root).ok();
    }
}
