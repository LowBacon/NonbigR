//! Updates from NonbigR's GitHub Releases: the latest release is asked for (at start when the
//! player allows it, or on the button), compared with this build's version, and offered with
//! its notes and size. Installing downloads `NonbigR.exe` from the release, checks its size
//! and its SHA-256 (GitHub's digest of the uploaded file, or a published `.sha256`), keeps a
//! backup of the running launcher, and swaps the new one in. Settings stay in their own file,
//! untouched. A failed swap puts the old executable back.

use serde::Deserialize;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::Receiver;

use crate::net::{self, Expect, Progress};

pub const REPO: &str = "LowBacon/NonbigR";
pub const ASSET: &str = "NonbigR.exe";

#[derive(Deserialize, Clone, Debug, Default)]
pub struct Asset {
    pub name: String,
    pub size: u64,
    pub browser_download_url: String,
    /// `sha256:<hex>`: GitHub's digest of the uploaded file (releases since 2025 carry it).
    #[serde(default)]
    pub digest: Option<String>,
}

#[derive(Deserialize, Clone, Debug, Default)]
pub struct Release {
    pub tag_name: String,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub body: Option<String>,
    #[serde(default)]
    pub html_url: String,
    #[serde(default)]
    pub published_at: Option<String>,
    #[serde(default)]
    pub assets: Vec<Asset>,
}

impl Release {
    pub fn version(&self) -> Option<Version> {
        Version::parse(&self.tag_name)
    }

    pub fn exe(&self) -> Option<&Asset> {
        self.assets.iter().find(|a| a.name.eq_ignore_ascii_case(ASSET))
    }

    /// The SHA-256 to check the download against: GitHub's digest, else none (then the
    /// published `.sha256` file is read when installing).
    pub fn digest(&self) -> Option<String> {
        let d = self.exe()?.digest.as_deref()?;
        let hex = d.strip_prefix("sha256:")?;
        (hex.len() == 64 && hex.chars().all(|c| c.is_ascii_hexdigit())).then(|| hex.to_ascii_lowercase())
    }

    pub fn checksum_asset(&self) -> Option<&Asset> {
        self.assets.iter().find(|a| a.name.eq_ignore_ascii_case("NonbigR.exe.sha256"))
    }
}

/// `major.minor.patch`, from tags such as `v0.4.0`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version(pub u32, pub u32, pub u32);

impl Version {
    pub fn parse(s: &str) -> Option<Self> {
        let s = s.trim().trim_start_matches(['v', 'V']);
        let core = s.split(['-', '+']).next()?;
        let mut it = core.split('.').map(|p| p.parse::<u32>());
        let v = Version(it.next()?.ok()?, it.next().unwrap_or(Ok(0)).ok()?, it.next().unwrap_or(Ok(0)).ok()?);
        Some(v)
    }

    pub fn current() -> Self {
        Self::parse(env!("CARGO_PKG_VERSION")).unwrap_or(Version(0, 0, 0))
    }
}

impl std::fmt::Display for Version {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}.{}.{}", self.0, self.1, self.2)
    }
}

pub enum State {
    Idle,
    Checking(Receiver<Result<Release, String>>),
    UpToDate(Version),
    Available(Release),
    Downloading {
        release: Release,
        progress: Arc<Progress>,
        rate: net::Rate,
        done: Receiver<Result<PathBuf, String>>,
    },
    /// Swapped in: the new launcher starts on the next start (or the Restart button).
    Installed(Version),
    Failed(String),
}

impl State {
    pub fn busy(&self) -> bool {
        matches!(self, State::Checking(_) | State::Downloading { .. })
    }
}

pub fn latest_url() -> String {
    format!("https://api.github.com/repos/{REPO}/releases/latest")
}

/// Asks GitHub for the latest release, on a thread of its own.
pub fn check() -> State {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let r = net::get_text(&latest_url())
            .and_then(|t| serde_json::from_str::<Release>(&t).map_err(|e| format!("GitHub's answer did not read: {e}")));
        let _ = tx.send(r);
    });
    State::Checking(rx)
}

/// What a finished check means for this build.
pub fn judge(release: Release, skipped: &str) -> State {
    match release.version() {
        Some(v) if v > Version::current() && release.exe().is_some() && skipped != release.tag_name => State::Available(release),
        Some(_) | None => State::UpToDate(Version::current()),
    }
}

pub fn updates_dir() -> PathBuf {
    crate::config::app_dir().join("updates")
}

/// Downloads the release's `NonbigR.exe` and checks it, on a thread of its own.
pub fn download(release: Release) -> State {
    let progress = Arc::new(Progress::default());
    let (tx, rx) = std::sync::mpsc::channel();
    let p = progress.clone();
    let r = release.clone();
    std::thread::spawn(move || {
        let result = (|| {
            let asset = r.exe().ok_or("the release has no NonbigR.exe")?.clone();
            let sha = match r.digest() {
                Some(d) => Some(d),
                None => match r.checksum_asset() {
                    Some(a) => {
                        Some(parse_sha_file(&net::get_text(&a.browser_download_url)?).ok_or("the published .sha256 file does not read")?)
                    }
                    None => None,
                },
            };
            let Some(sha) = sha else {
                return Err("the release publishes no SHA-256 for NonbigR.exe, so it is not installed".to_string());
            };
            let dest = updates_dir().join(format!("NonbigR-{}.exe", r.tag_name.trim_start_matches('v')));
            net::download(&asset.browser_download_url, &dest, &Expect { size: Some(asset.size), sha256: Some(sha) }, &p)?;
            if !looks_like_windows_program(&dest) {
                let _ = std::fs::remove_file(&dest);
                return Err("the download is not a Windows program: deleted".to_string());
            }
            Ok(dest)
        })();
        let _ = tx.send(result);
    });
    State::Downloading { release, progress, rate: net::Rate::default(), done: rx }
}

/// The first 64 hex digits of a `sha256sum`-style line.
pub fn parse_sha_file(text: &str) -> Option<String> {
    let word = text.split_whitespace().next()?;
    (word.len() == 64 && word.chars().all(|c| c.is_ascii_hexdigit())).then(|| word.to_ascii_lowercase())
}

/// An `MZ` header with a `PE\0\0` signature where it points.
pub fn looks_like_windows_program(path: &Path) -> bool {
    let Ok(b) = std::fs::read(path) else { return false };
    if b.len() < 0x40 || &b[..2] != b"MZ" {
        return false;
    }
    let pe = u32::from_le_bytes([b[0x3c], b[0x3d], b[0x3e], b[0x3f]]) as usize;
    b.get(pe..pe + 4) == Some(b"PE\0\0")
}

/// The backup of this build, made before a swap.
pub fn backup_path() -> PathBuf {
    updates_dir().join(format!("NonbigR-{}-backup.exe", env!("CARGO_PKG_VERSION")))
}

/// Puts `new` where `current` is: the running file is renamed aside (Windows allows that), the
/// new one copied in; if the copy fails the old one is renamed back. A copy of the old one is
/// kept as the backup first.
pub fn swap_in(current: &Path, new: &Path, backup: &Path) -> Result<(), String> {
    if let Some(dir) = backup.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    std::fs::copy(current, backup).map_err(|e| format!("cannot keep a backup: {e}"))?;
    let aside = aside_path(current);
    let _ = std::fs::remove_file(&aside);
    std::fs::rename(current, &aside).map_err(|e| format!("cannot move the running launcher aside: {e}"))?;
    if let Err(e) = std::fs::copy(new, current) {
        let _ = std::fs::rename(&aside, current);
        return Err(format!("cannot put the new launcher in place ({e}); the old one is back"));
    }
    Ok(())
}

pub fn aside_path(current: &Path) -> PathBuf {
    current.with_extension("exe.old")
}

/// What a previous swap left beside the executable, and the updates folder kept small: the
/// [`BACKUPS_KEPT`] newest backups (Settings offers those to roll back to), the newest launcher
/// a roll back replaced, and the newest download.
pub fn clean_up() {
    if let Ok(exe) = std::env::current_exe() {
        let _ = std::fs::remove_file(aside_path(&exe));
    }
    trim_updates(&updates_dir());
}

/// How many backups of replaced launchers the updates folder keeps.
pub const BACKUPS_KEPT: usize = 2;

/// The kinds of file in the updates folder ([`backup_path`], a roll back's `-replaced.exe`, a
/// download `NonbigR-<version>.exe`), each kept to its newest few. Other files stay.
pub fn trim_updates(dir: &Path) {
    let program = |n: &str| n.starts_with("NonbigR-") && n.ends_with(".exe");
    crate::store::keep_newest(dir, |n| program(n) && n.ends_with("-backup.exe"), BACKUPS_KEPT);
    crate::store::keep_newest(dir, |n| program(n) && n.ends_with("-replaced.exe"), 1);
    crate::store::keep_newest(dir, |n| program(n) && !n.ends_with("-backup.exe") && !n.ends_with("-replaced.exe"), 1);
}

/// Deletes the downloaded launchers and unfinished downloads of the updates folder; the backups
/// stay (they are what a roll back needs). Returns how many files went.
pub fn clear_downloads(dir: &Path) -> usize {
    let download = |n: &str| {
        (n.starts_with("NonbigR-") && n.ends_with(".exe") && !n.ends_with("-backup.exe") && !n.ends_with("-replaced.exe"))
            || n.ends_with(".part")
    };
    crate::store::keep_newest(dir, download, 0)
}

/// The release notes, without Markdown's heaviest marks, at most `lines` lines.
pub fn notes(release: &Release, lines: usize) -> String {
    let body = release.body.clone().unwrap_or_default();
    body.lines()
        .map(|l| l.trim_end().trim_start_matches('#').trim_start().replace("**", ""))
        .filter(|l| !l.trim().is_empty())
        .take(lines)
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_compare_by_number() {
        assert!(Version::parse("v0.10.0").unwrap() > Version::parse("0.9.9").unwrap());
        assert_eq!(Version::parse("v1.2"), Some(Version(1, 2, 0)));
        assert_eq!(Version::parse("0.4.0-beta.1"), Some(Version(0, 4, 0)));
        assert_eq!(Version::parse("nightly"), None);
    }

    fn release(tag: &str, digest: Option<&str>) -> Release {
        Release {
            tag_name: tag.into(),
            assets: vec![Asset {
                name: "NonbigR.exe".into(),
                size: 10,
                browser_download_url: "https://github.com/x".into(),
                digest: digest.map(Into::into),
            }],
            ..Release::default()
        }
    }

    #[test]
    fn only_a_newer_release_with_the_launcher_is_offered() {
        assert!(matches!(judge(release("v99.0.0", None), ""), State::Available(_)));
        assert!(matches!(judge(release("v0.0.1", None), ""), State::UpToDate(_)));
        assert!(matches!(judge(release("v99.0.0", None), "v99.0.0"), State::UpToDate(_)), "skipped");
        let mut no_exe = release("v99.0.0", None);
        no_exe.assets.clear();
        assert!(matches!(judge(no_exe, ""), State::UpToDate(_)));
    }

    #[test]
    fn githubs_digest_is_read() {
        let hex = "ab".repeat(32);
        assert_eq!(release("v1", Some(&format!("sha256:{hex}"))).digest(), Some(hex));
        assert_eq!(release("v1", Some("md5:00")).digest(), None);
        assert_eq!(parse_sha_file(&format!("{}  NonbigR.exe\n", "CD".repeat(32))), Some("cd".repeat(32)));
    }

    #[test]
    fn a_release_json_reads() {
        let json = r###"{"tag_name":"v0.5.0","name":"NonbigR 0.5.0","body":"## New\n- **faster**","html_url":"https://github.com/LowBacon/NonbigR/releases/tag/v0.5.0",
            "assets":[{"name":"NonbigR.exe","size":123,"browser_download_url":"https://github.com/LowBacon/NonbigR/releases/download/v0.5.0/NonbigR.exe","digest":"sha256:0000000000000000000000000000000000000000000000000000000000000000"}]}"###;
        let r: Release = serde_json::from_str(json).unwrap();
        assert_eq!(r.version(), Some(Version(0, 5, 0)));
        assert_eq!(r.exe().unwrap().size, 123);
        assert_eq!(notes(&r, 5), "New\n- faster");
    }

    #[test]
    fn a_swap_keeps_a_backup_and_puts_the_new_file_in_place() {
        let dir = std::env::temp_dir().join(format!("nonbigr-swap-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (cur, new, bak) = (dir.join("NonbigR.exe"), dir.join("new.exe"), dir.join("b").join("backup.exe"));
        std::fs::write(&cur, b"old").unwrap();
        std::fs::write(&new, b"new").unwrap();
        swap_in(&cur, &new, &bak).unwrap();
        assert_eq!(std::fs::read(&cur).unwrap(), b"new");
        assert_eq!(std::fs::read(&bak).unwrap(), b"old");
        assert_eq!(std::fs::read(aside_path(&cur)).unwrap(), b"old");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_updates_folder_keeps_its_newest_files_of_each_kind() {
        let dir = std::env::temp_dir().join(format!("nonbigr-trim-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let names = [
            "NonbigR-0.3.0-backup.exe",
            "NonbigR-0.4.0-backup.exe",
            "NonbigR-0.5.0-backup.exe",
            "NonbigR-0.4.0-replaced.exe",
            "NonbigR-0.5.0-replaced.exe",
            "NonbigR-0.5.0.exe",
            "NonbigR-0.6.0.exe",
            "NonbigR-0.7.0.exe.part",
            "notes.txt",
        ];
        for (i, n) in names.iter().enumerate() {
            let f = dir.join(n);
            std::fs::write(&f, b"x").unwrap();
            let t = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000 + i as u64);
            std::fs::File::options().write(true).open(&f).unwrap().set_modified(t).unwrap();
        }
        let left = |dir: &Path| {
            let mut v: Vec<String> = std::fs::read_dir(dir).unwrap().flatten().map(|e| e.file_name().into_string().unwrap()).collect();
            v.sort();
            v
        };
        trim_updates(&dir);
        assert_eq!(
            left(&dir),
            [
                "NonbigR-0.4.0-backup.exe",
                "NonbigR-0.5.0-backup.exe",
                "NonbigR-0.5.0-replaced.exe",
                "NonbigR-0.6.0.exe",
                "NonbigR-0.7.0.exe.part",
                "notes.txt"
            ]
        );
        assert_eq!(clear_downloads(&dir), 2);
        assert_eq!(left(&dir), ["NonbigR-0.4.0-backup.exe", "NonbigR-0.5.0-backup.exe", "NonbigR-0.5.0-replaced.exe", "notes.txt"]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_file_that_is_not_a_program_is_seen() {
        let dir = std::env::temp_dir().join(format!("nonbigr-pe-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("x.exe");
        std::fs::write(&f, b"<html>not found</html>").unwrap();
        assert!(!looks_like_windows_program(&f));
        assert!(looks_like_windows_program(&std::env::current_exe().unwrap()), "this test program is one");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
