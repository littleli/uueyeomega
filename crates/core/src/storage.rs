//! Disk operations belong on workers, never Rune frame/input handlers.
use crate::model::{Library, Result};
use std::{fs, io::Write, path::Path};
pub fn load(path: &Path) -> Result<Library> {
    match fs::read(path) {
        Ok(b) => Library::parse(&b),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Library::default()),
        Err(e) => Err(e.to_string()),
    }
}
pub fn save(path: &Path, library: &Library) -> Result<()> {
    atomic_write(path, &library.export()?)
}
pub fn atomic_write(path: &Path, bytes: &[u8]) -> Result<()> {
    let parent = path.parent().ok_or("missing parent directory")?;
    fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    let mut tmp = tempfile::NamedTempFile::new_in(parent).map_err(|e| e.to_string())?;
    tmp.write_all(bytes).map_err(|e| e.to_string())?;
    tmp.as_file().sync_all().map_err(|e| e.to_string())?;
    tmp.persist(path).map_err(|e| e.to_string())?;
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn imports_old_export_and_replaces_transactionally() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("library.json");
        let library = Library::parse(
            br#"{"version":1,"lights":{"AABBCCDDEEFF":{"name":"Desk","room":"Office"}}}"#,
        )
        .unwrap();
        save(&path, &library).unwrap();
        let loaded = load(&path).unwrap();
        assert_eq!(loaded.lights["aa:bb:cc:dd:ee:ff"].name, "Desk");
        let incoming = Library::parse(
            br#"{"version":1,"lights":{"aa-bb-cc-dd-ee-ff":{"name":"Lamp","room":"Study"}}}"#,
        )
        .unwrap();
        save(&path, &loaded.merged(&incoming).unwrap()).unwrap();
        assert_eq!(load(&path).unwrap().lights.len(), 1);
        assert_eq!(
            load(&path).unwrap().lights["aa:bb:cc:dd:ee:ff"].name,
            "Lamp"
        );
        assert!(Library::parse(br#"{"version":2,"lights":{}}"#).is_err());
    }
    #[test]
    fn merged_limit_is_enforced() {
        let mut a = Library::default();
        for n in 0..4096u32 {
            a.lights.insert(
                format!(
                    "00:00:00:{:02x}:{:02x}:{:02x}",
                    (n >> 16) & 255,
                    (n >> 8) & 255,
                    n & 255
                ),
                Default::default(),
            );
        }
        let mut b = Library::default();
        b.lights
            .insert("ff:ff:ff:ff:ff:ff".into(), Default::default());
        assert!(a.merged(&b).is_err());
    }
}
