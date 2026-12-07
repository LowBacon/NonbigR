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

/// Deletes the files of `dir` whose names `matches`, all but the `keep` newest (by the time they
/// were last written). Folders and other files are left alone; a file that cannot be deleted is
/// skipped. Returns how many were deleted.
pub fn keep_newest(dir: &Path, matches: impl Fn(&str) -> bool, keep: usize) -> usize {
    let Ok(entries) = std::fs::read_dir(dir) else { return 0 };
    let mut found: Vec<(std::time::SystemTime, PathBuf)> = entries
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_file()) && matches(&e.file_name().to_string_lossy()))
        .map(|e| (e.metadata().and_then(|m| m.modified()).unwrap_or(std::time::UNIX_EPOCH), e.path()))
        .collect();
    // Newest first; the same time keeps the later name (names carry a time stamp).
    found.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| b.1.cmp(&a.1)));
    found.iter().skip(keep).filter(|(_, p)| std::fs::remove_file(p).is_ok()).count()
}

/// A job log of the launcher's: `<kind>-<seconds>.log`, the kind's spaces as `-` (`jobs::start`).
pub fn is_job_log(name: &str, kind: &str) -> bool {
    name.strip_prefix(kind)
        .and_then(|r| r.strip_prefix('-'))
        .and_then(|r| r.strip_suffix(".log"))
        .is_some_and(|stamp| !stamp.is_empty() && stamp.bytes().all(|b| b.is_ascii_digit()))
}

/// Whether files can be kept in `dir`. A folder that exists has a small file written and deleted
/// in it. One that does not is not made here (a mistyped path would leave a folder behind): it
/// passes when its nearest existing parent is a folder, where it can be made when needed. `Err`
/// says why not, in words for the player. Not for the saves folder, where the launcher writes
/// nothing.
pub fn check_writable(dir: &Path) -> Result<(), String> {
    if dir.as_os_str().is_empty() {
        return Err("not set".into());
    }
    if !dir.is_dir() {
        if dir.exists() {
            return Err("is a file, not a folder".into());
        }
        return match dir.ancestors().skip(1).find(|a| !a.as_os_str().is_empty() && a.exists()) {
            Some(a) if a.is_dir() => Ok(()),
            Some(a) => Err(format!("cannot be made: {} is a file", a.display())),
            None => Err("cannot be made: its drive is not there".into()),
        };
    }
    let probe = dir.join(format!(".nonbigr-write-check-{}", std::process::id()));
    let made = std::fs::OpenOptions::new().write(true).create_new(true).open(&probe);
    match made {
        Ok(f) => {
            drop(f);
            let _ = std::fs::remove_file(&probe);
            Ok(())
        }
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
            let _ = std::fs::remove_file(&probe);
            Ok(())
        }
        Err(e) => Err(format!("cannot be written: {e}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_newest_matching_files_are_kept() {
        let dir = scratch("keep");
        std::fs::create_dir_all(dir.join("game-9.log")).unwrap(); // a folder: left alone
        for (i, name) in ["game-1.log", "game-2.log", "game-3.log", "build-1.log", "game-x.log"].iter().enumerate() {
            let f = dir.join(name);
            std::fs::write(&f, b"x").unwrap();
            let t = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000 + i as u64);
            std::fs::File::options().write(true).open(&f).unwrap().set_modified(t).unwrap();
        }
        assert_eq!(keep_newest(&dir, |n| is_job_log(n, "game"), 2), 1);
        let mut left: Vec<_> = std::fs::read_dir(&dir).unwrap().flatten().map(|e| e.file_name().into_string().unwrap()).collect();
        left.sort();
        assert_eq!(left, ["build-1.log", "game-2.log", "game-3.log", "game-9.log", "game-x.log"]);
        assert_eq!(keep_newest(&dir.join("missing"), |_| true, 0), 0);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn job_logs_are_told_by_kind_and_stamp() {
        assert!(is_job_log("game-1733500000.log", "game"));
        assert!(is_job_log("shader-preparation-12.log", "shader-preparation"));
        assert!(!is_job_log("game-.log", "game"));
        assert!(!is_job_log("game-12.txt", "game"));
        assert!(!is_job_log("gamer-12.log", "game"));
        assert!(!is_job_log("game-12a.log", "game"));
    }

    #[test]
    fn a_folder_is_checked_for_writing() {
        let dir = scratch("writable");
        std::fs::create_dir_all(&dir).unwrap();
        assert!(check_writable(&dir).is_ok(), "an existing folder is written to");
        assert!(std::fs::read_dir(&dir).unwrap().next().is_none(), "no file is left");
        assert!(check_writable(&dir.join("new").join("deep")).is_ok(), "a missing folder can be made");
        assert!(!dir.join("new").exists(), "and is not made by the check");
        let file = dir.join("a-file");
        std::fs::write(&file, b"x").unwrap();
        assert!(check_writable(&file).is_err(), "a file is not a folder");
        assert!(check_writable(&file.join("below")).is_err(), "a folder under a file cannot be made");
        assert_eq!(check_writable(Path::new("")).unwrap_err(), "not set");
        let _ = std::fs::remove_dir_all(&dir);
    }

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
