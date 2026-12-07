//! The launcher's only network code: HTTPS requests to a fixed list of hosts, for the update
//! check (GitHub Releases of NonbigR) and the downloads the player starts (rustup, Visual
//! Studio Build Tools). Nothing is sent but the request itself: no telemetry, no account, a
//! generic user agent.
//!
//! - Only `https://` URLs on [`ALLOWED`] hosts are asked for, and a redirect must end on one
//!   of them too (GitHub sends release files from its own download hosts).
//! - Downloads go to `<file>.part` and are resumed from there after an interruption (an HTTP
//!   range request), then checked (size, SHA-256 when one is known) before they are renamed
//!   into place; a file that fails a check is deleted.

use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{Duration, Instant};

/// Hosts the launcher may reach, and why.
pub const ALLOWED: &[(&str, &str)] = &[
    ("api.github.com", "the update check: NonbigR's latest release"),
    ("github.com", "NonbigR's release files"),
    ("objects.githubusercontent.com", "GitHub's download host for release files"),
    ("release-assets.githubusercontent.com", "GitHub's download host for release files"),
    ("static.rust-lang.org", "rustup, the Rust installer (only to build the runtime yourself)"),
    ("win.rustup.rs", "rustup's Windows download address"),
    ("aka.ms", "Microsoft's link to Visual Studio Build Tools"),
    ("download.visualstudio.microsoft.com", "Microsoft's download host for Build Tools"),
];

/// The user agent: the program and its version only.
fn agent_name() -> String {
    format!("NonbigR-launcher/{}", env!("CARGO_PKG_VERSION"))
}

/// The host of an `https://` URL, if it is one.
pub fn host_of(url: &str) -> Option<&str> {
    let rest = url.strip_prefix("https://")?;
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let host = &rest[..end];
    // No user info or port: `user@host` and `host:443` are refused, not parsed.
    (!host.is_empty() && !host.contains(['@', ':'])).then_some(host)
}

/// Whether the launcher may ask `url` for anything.
pub fn allowed(url: &str) -> bool {
    host_of(url).is_some_and(|h| ALLOWED.iter().any(|(a, _)| a.eq_ignore_ascii_case(h)))
}

fn agent() -> Result<ureq::Agent, String> {
    let tls = native_tls::TlsConnector::new().map_err(|e| format!("TLS: {e}"))?;
    Ok(ureq::AgentBuilder::new()
        .tls_connector(Arc::new(tls))
        .timeout_connect(Duration::from_secs(10))
        .timeout_read(Duration::from_secs(30))
        .redirects(5)
        .user_agent(&agent_name())
        .build())
}

fn get(url: &str, range_from: u64) -> Result<ureq::Response, String> {
    if !allowed(url) {
        return Err(format!("{url}: not a host the launcher may reach"));
    }
    let mut req = agent()?.get(url);
    if url.contains("api.github.com") {
        req = req.set("Accept", "application/vnd.github+json").set("X-GitHub-Api-Version", "2022-11-28");
    }
    if range_from > 0 {
        req = req.set("Range", &format!("bytes={range_from}-"));
    }
    let resp = req.call().map_err(|e| match e {
        ureq::Error::Status(code, r) => format!("{} answered {code} {}", host_of(url).unwrap_or(url), r.status_text()),
        ureq::Error::Transport(t) => format!("{}: {t}", host_of(url).unwrap_or(url)),
    })?;
    // The redirect's end must be allowed too.
    if !allowed(resp.get_url()) {
        return Err(format!(
            "{url} redirected to {}, which the launcher does not reach",
            host_of(resp.get_url()).unwrap_or("another host")
        ));
    }
    Ok(resp)
}

/// A small text answer (JSON), at most 4 MiB.
pub fn get_text(url: &str) -> Result<String, String> {
    let mut body = String::new();
    get(url, 0)?.into_reader().take(4 << 20).read_to_string(&mut body).map_err(|e| e.to_string())?;
    Ok(body)
}

/// A download's live state, shared with the window.
#[derive(Default)]
pub struct Progress {
    pub done: AtomicU64,
    /// 0 while the size is unknown.
    pub total: AtomicU64,
    pub cancel: AtomicBool,
}

impl Progress {
    pub fn fraction(&self) -> Option<f32> {
        let t = self.total.load(Ordering::Relaxed);
        (t > 0).then(|| (self.done.load(Ordering::Relaxed) as f64 / t as f64).min(1.0) as f32)
    }
}

/// Speed and time left, from the bytes seen over the last seconds (not a guess: nothing is
/// said until three seconds of transfer were measured).
#[derive(Default, Clone)]
pub struct Rate {
    samples: std::collections::VecDeque<(Instant, u64)>,
}

impl Rate {
    pub fn note(&mut self, bytes: u64) {
        let now = Instant::now();
        self.samples.push_back((now, bytes));
        while self.samples.front().is_some_and(|(t, _)| now.duration_since(*t) > Duration::from_secs(6)) {
            self.samples.pop_front();
        }
    }

    /// Bytes a second, once there is enough to say.
    pub fn per_second(&self) -> Option<f64> {
        let (t0, b0) = *self.samples.front()?;
        let (t1, b1) = *self.samples.back()?;
        let secs = t1.duration_since(t0).as_secs_f64();
        (secs >= 3.0).then(|| b1.saturating_sub(b0) as f64 / secs)
    }

    pub fn eta(&self, done: u64, total: u64) -> Option<Duration> {
        let rate = self.per_second()?;
        (rate > 1.0 && total > done).then(|| Duration::from_secs_f64((total - done) as f64 / rate))
    }
}

/// What a finished download is checked against.
#[derive(Clone, Debug, Default)]
pub struct Expect {
    pub size: Option<u64>,
    /// Lower-case hex.
    pub sha256: Option<String>,
}

pub fn sha256_file(path: &Path) -> std::io::Result<String> {
    let mut f = std::fs::File::open(path)?;
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 1 << 20];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Ok(hex(&h.finalize()))
}

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Downloads `url` to `dest`, through `dest.part` (resumed if it is there), and checks it.
pub fn download(url: &str, dest: &Path, expect: &Expect, progress: &Progress) -> Result<PathBuf, String> {
    let part = dest.with_extension(format!("{}part", dest.extension().map(|e| format!("{}.", e.to_string_lossy())).unwrap_or_default()));
    if let Some(dir) = dest.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("cannot make {}: {e}", dir.display()))?;
    }
    let have = std::fs::metadata(&part).map_or(0, |m| m.len());
    let resp = get(url, have)?;
    let resumed = have > 0 && resp.status() == 206;
    let start = if resumed { have } else { 0 };
    let length = resp.header("Content-Length").and_then(|l| l.parse::<u64>().ok());
    let total = length.map(|l| l + start).or(expect.size).unwrap_or(0);
    progress.total.store(total, Ordering::Relaxed);
    progress.done.store(start, Ordering::Relaxed);
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .write(true)
        .append(resumed)
        .truncate(!resumed)
        .open(&part)
        .map_err(|e| format!("cannot write {}: {e}", part.display()))?;
    let mut reader = resp.into_reader();
    let mut buf = vec![0u8; 256 * 1024];
    let mut done = start;
    loop {
        if progress.cancel.load(Ordering::Relaxed) {
            return Err("cancelled (the part kept so far resumes next time)".into());
        }
        let n = reader.read(&mut buf).map_err(|e| format!("the transfer broke off: {e} (it resumes next time)"))?;
        if n == 0 {
            break;
        }
        file.write_all(&buf[..n]).map_err(|e| format!("cannot write: {e}"))?;
        done += n as u64;
        progress.done.store(done, Ordering::Relaxed);
    }
    file.flush().map_err(|e| e.to_string())?;
    drop(file);
    if let Err(why) = check(&part, expect) {
        let _ = std::fs::remove_file(&part);
        return Err(why);
    }
    let _ = std::fs::remove_file(dest);
    std::fs::rename(&part, dest).map_err(|e| format!("cannot move the download into place: {e}"))?;
    Ok(dest.to_path_buf())
}

/// Size and SHA-256 against what was expected.
pub fn check(path: &Path, expect: &Expect) -> Result<(), String> {
    let len = std::fs::metadata(path).map_err(|e| e.to_string())?.len();
    if let Some(size) = expect.size
        && size != len
    {
        return Err(format!("the file is {len} bytes, {size} expected: deleted"));
    }
    if let Some(want) = &expect.sha256 {
        let got = sha256_file(path).map_err(|e| e.to_string())?;
        if !got.eq_ignore_ascii_case(want) {
            return Err(format!("SHA-256 {got} is not the published {want}: deleted"));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_https_on_listed_hosts_is_allowed() {
        assert!(allowed("https://api.github.com/repos/LowBacon/NonbigR/releases/latest"));
        assert!(allowed("https://static.rust-lang.org/rustup/dist/x86_64-pc-windows-msvc/rustup-init.exe"));
        assert!(!allowed("http://api.github.com/x"), "plain http");
        assert!(!allowed("https://evil.example/x"));
        assert!(!allowed("https://api.github.com.evil.example/x"), "a look-alike host");
        assert!(!allowed("https://user@api.github.com/x"), "user info");
        assert!(!allowed("https://api.github.com:8443/x"), "a port");
        assert!(!allowed("file:///C:/Windows"));
    }

    #[test]
    fn a_files_hash_and_size_are_checked() {
        let dir = std::env::temp_dir().join(format!("nonbigr-net-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("x.bin");
        std::fs::write(&f, b"abc").unwrap();
        // SHA-256 of "abc" (FIPS 180-2's example).
        let abc = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
        assert!(check(&f, &Expect { size: Some(3), sha256: Some(abc.into()) }).is_ok());
        assert!(check(&f, &Expect { size: Some(4), sha256: None }).is_err());
        assert!(check(&f, &Expect { size: None, sha256: Some("00".repeat(32)) }).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn rate_says_nothing_until_it_has_measured() {
        let r = Rate::default();
        assert!(r.per_second().is_none() && r.eta(0, 100).is_none());
    }
}
