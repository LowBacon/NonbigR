//! Writing the launcher's own files (settings, activity, playtime, build history) so that a crash
//! or power loss never leaves one half written. The new contents go to a temporary file beside
//! the target, are flushed to the disk, and then replace the target in one rename (on Windows
//! `std::fs::rename` is `MoveFileExW` with `MOVEFILE_REPLACE_EXISTING`). Until that rename the old
//! file is untouched, so a reader sees either the old contents or the new, never a mix.
//!
//! Errors are returned, not dropped: the caller decides whether the player has to hear of it.

use std::io::Write;
use std::path::{Path, PathBuf};

/// Writes `bytes` to `path` atomically, creating its folder if needed.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(dir) = path.parent()
        && !dir.as_os_str().is_empty()
    {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = temp_path(path);
    let written = (|| {
        let mut f = std::fs::File::create(&tmp)?;
        f.write_all(bytes)?;
        f.sync_all()?;
        drop(f);
        std::fs::rename(&tmp, path)
    })();
    if written.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    written
}

/// `<name>.<process id>.tmp` beside `path`: two launchers saving at once do not share one.
fn temp_path(path: &Path) -> PathBuf {
    let mut name = path.file_name().map(|n| n.to_os_string()).unwrap_or_default();
    name.push(format!(".{}.tmp", std::process::id()));
    path.with_file_name(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("nonbigr-store-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn a_write_creates_the_folder_and_replaces_the_old_contents() {
        let dir = scratch("replace");
        let file = dir.join("deep").join("settings.json");
        write_atomic(&file, b"first, and longer than the second").unwrap();
        write_atomic(&file, b"second").unwrap();
        assert_eq!(std::fs::read(&file).unwrap(), b"second");
        let left: Vec<_> = std::fs::read_dir(file.parent().unwrap()).unwrap().flatten().map(|e| e.file_name()).collect();
        assert_eq!(left, vec![std::ffi::OsString::from("settings.json")], "no temporary file is left behind");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_failed_write_is_reported_and_leaves_the_old_file() {
        let dir = scratch("fail");
        std::fs::create_dir_all(&dir).unwrap();
        // The target's folder is a file: the folder cannot be made, so nothing can be written.
        let blocker = dir.join("not-a-folder");
        std::fs::write(&blocker, b"x").unwrap();
        assert!(write_atomic(&blocker.join("settings.json"), b"new").is_err());
        assert_eq!(std::fs::read(&blocker).unwrap(), b"x");
        // A target that is a folder cannot be replaced: the error comes back and the folder stays.
        let folder = dir.join("taken");
        std::fs::create_dir_all(&folder).unwrap();
        assert!(write_atomic(&folder, b"new").is_err());
        assert!(folder.is_dir());
        let left = std::fs::read_dir(&dir).unwrap().flatten().filter(|e| e.file_name().to_string_lossy().ends_with(".tmp")).count();
        assert_eq!(left, 0, "the temporary file is removed after a failure");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
