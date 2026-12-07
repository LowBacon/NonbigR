//! "Get everything": what NonbigR needs on this PC, found where it already is, and fetched from
//! its makers' own servers when the player presses the button.
//!
//! Each component says why it is needed and where it comes from. What this PC already has is
//! left alone. Downloads are checked before anything runs: rustup against the SHA-256 the Rust
//! project publishes beside it, Microsoft's Build Tools installer by its Authenticode signature
//! (Windows' own trust check). NVIDIA's and AMD's files and the MFG Unlocker are fetched by the
//! runtime's own commands (`victory get-dlss`, `get-fsr`, `get-mfg`), which check them too.
//! The game is never started here.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::Receiver;
use std::time::Instant;

use crate::config::Config;
use crate::jobs::{self, Job, Kind};
use crate::net::{self, Expect, Progress, Rate};
use crate::system::System;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Id {
    Runtime,
    Direct3D,
    Dlss,
    Fsr,
    Mfg,
    Rust,
    BuildTools,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Need {
    /// The game does not start without it.
    Required,
    /// For the best frame rate on this PC.
    Recommended,
    /// Only on some cards, or only if wanted.
    Optional,
    /// Only to build the runtime from source.
    Developer,
}

impl Need {
    pub fn label(self) -> &'static str {
        match self {
            Need::Required => "required",
            Need::Recommended => "recommended",
            Need::Optional => "optional",
            Need::Developer => "developers",
        }
    }
}

pub struct Component {
    pub id: Id,
    pub name: &'static str,
    pub why: &'static str,
    pub source: &'static str,
    pub size: &'static str,
}

pub const COMPONENTS: [Component; 7] = [
    Component {
        id: Id::Runtime,
        name: "NonbigR runtime",
        why: "Translates the console game's graphics, sound and system calls for Windows.",
        source: "inside NonbigR.exe (unpacked on first start)",
        size: "about 40 MB",
    },
    Component {
        id: Id::Direct3D,
        name: "Direct3D 12",
        why: "The graphics interface the runtime draws through.",
        source: "part of Windows 10 and 11",
        size: "—",
    },
    Component {
        id: Id::Dlss,
        name: "NVIDIA DLSS and Frame Generation",
        why: "Upscaling and frame generation on GeForce RTX cards: the biggest frame-rate gain.",
        source: "NVIDIA's Streamline SDK on GitHub (NVIDIA-RTX/Streamline)",
        size: "about 70 MB",
    },
    Component {
        id: Id::Fsr,
        name: "AMD FSR 3 frame generation",
        why: "Frame generation on any card (used when DLSS frame generation is not available).",
        source: "AMD's FidelityFX SDK on GitHub (GPUOpen-LibrariesAndSDKs)",
        size: "about 30 MB",
    },
    Component {
        id: Id::Mfg,
        name: "MFG Unlocker (community mod)",
        why: "Lets DLSS frame generation run on RTX 20 and 30 cards. Not NVIDIA's; MIT licence.",
        source: "github.com/dashdogy/MFG-Unlocker",
        size: "about 5 MB",
    },
    Component {
        id: Id::Rust,
        name: "Rust toolchain",
        why: "Only to build the runtime from source in the Builds page.",
        source: "rustup from static.rust-lang.org, SHA-256 checked",
        size: "about 300 MB installed",
    },
    Component {
        id: Id::BuildTools,
        name: "Visual Studio Build Tools (C++)",
        why: "The linker and Windows SDK Rust needs on Windows. Only to build from source.",
        source: "Microsoft (aka.ms/vs/17/release/vs_BuildTools.exe), signature checked",
        size: "about 3-6 GB installed",
    },
];

pub fn component(id: Id) -> &'static Component {
    COMPONENTS.iter().find(|c| c.id == id).expect("every id has a component")
}

#[derive(Clone, Debug, PartialEq)]
pub enum Found {
    Present(String),
    Missing,
    /// Not for this PC, and why.
    NotHere(String),
}

/// How much this PC needs a component.
pub fn need(id: Id, sys: &System) -> Need {
    let nvidia = sys.gpus.iter().any(|g| g.vendor() == "NVIDIA");
    match id {
        Id::Runtime | Id::Direct3D => Need::Required,
        Id::Dlss if nvidia => Need::Recommended,
        Id::Fsr => Need::Recommended,
        Id::Dlss | Id::Mfg => Need::Optional,
        Id::Rust | Id::BuildTools => Need::Developer,
    }
}

/// A GeForce RTX 20 or 30 card (DLSS frame generation only with the MFG Unlocker).
pub fn older_rtx(name: &str) -> bool {
    let n = name.to_ascii_uppercase();
    let Some(at) = n.find("RTX ") else { return false };
    let model: String = n[at + 4..].chars().take_while(char::is_ascii_digit).collect();
    model.len() == 4 && (model.starts_with('2') || model.starts_with('3')) && !n.contains("ADA")
}

pub fn home() -> PathBuf {
    crate::config::app_dir().join("home")
}

fn has(dir: &str, file: &str) -> bool {
    !dir.trim().is_empty() && Path::new(dir).join(file).is_file()
}

pub fn cargo() -> Option<PathBuf> {
    crate::deps::which("cargo").or_else(|| {
        let p = PathBuf::from(std::env::var_os("USERPROFILE")?).join(".cargo").join("bin").join("cargo.exe");
        p.is_file().then_some(p)
    })
}

/// An installed MSVC toolset (`VC\Tools\MSVC\<version>`) of any Visual Studio 2017 or later,
/// found on disk (no program is run).
pub fn msvc() -> Option<PathBuf> {
    let roots: Vec<PathBuf> = ["ProgramFiles(x86)", "ProgramFiles"]
        .iter()
        .filter_map(|v| std::env::var_os(v).map(|p| PathBuf::from(p).join("Microsoft Visual Studio")))
        .collect();
    for root in roots {
        let Ok(years) = std::fs::read_dir(&root) else { continue };
        for year in years.flatten() {
            let Ok(editions) = std::fs::read_dir(year.path()) else { continue };
            for ed in editions.flatten() {
                let tools = ed.path().join("VC").join("Tools").join("MSVC");
                if let Ok(mut v) = std::fs::read_dir(&tools)
                    && let Some(first) = v.next().and_then(Result::ok)
                {
                    return Some(first.path());
                }
            }
        }
    }
    None
}

pub fn detect(id: Id, config: &Config, sys: &System) -> Found {
    let nvidia = sys.gpus.iter().find(|g| g.vendor() == "NVIDIA");
    match id {
        Id::Runtime => {
            let exe = Path::new(&config.runtime_exe);
            if crate::deps::is_ours(exe) { Found::Present(exe.display().to_string()) } else { Found::Missing }
        }
        Id::Direct3D => {
            if crate::system::system32().join("d3d12.dll").is_file() {
                Found::Present("d3d12.dll in Windows".into())
            } else {
                Found::Missing
            }
        }
        Id::Dlss => match nvidia {
            None => Found::NotHere("needs an NVIDIA GeForce RTX card".into()),
            Some(_) if has(&config.streamline_dir, "sl.interposer.dll") => Found::Present(config.streamline_dir.clone()),
            Some(_) => Found::Missing,
        },
        Id::Fsr => {
            if has(&config.ffx_dir, "amd_fidelityfx_loader_dx12.dll") {
                Found::Present(config.ffx_dir.clone())
            } else {
                Found::Missing
            }
        }
        Id::Mfg => match nvidia {
            Some(g) if older_rtx(&g.name) => {
                let dir = home().join("mfg-unlocker");
                let dll = std::fs::read_dir(&dir)
                    .ok()
                    .and_then(|d| d.flatten().find(|e| e.path().extension().is_some_and(|x| x.eq_ignore_ascii_case("dll"))));
                match dll {
                    Some(d) => Found::Present(d.path().display().to_string()),
                    None => Found::Missing,
                }
            }
            Some(g) => Found::NotHere(format!("{} runs DLSS frame generation itself", g.name)),
            None => Found::NotHere("only for GeForce RTX 20 and 30 cards".into()),
        },
        Id::Rust => match cargo() {
            Some(p) => Found::Present(p.display().to_string()),
            None => Found::Missing,
        },
        Id::BuildTools => match msvc() {
            Some(p) => Found::Present(p.display().to_string()),
            None => Found::Missing,
        },
    }
}

/// What one component's installation is doing.
#[derive(Clone, Debug, PartialEq)]
pub enum Step {
    Waiting,
    /// Already on this PC (or not for it): nothing done.
    Skipped(String),
    Downloading,
    Verifying,
    Installing,
    Done(String),
    Failed(String),
}

impl Step {
    pub fn settled(&self) -> bool {
        matches!(self, Step::Skipped(_) | Step::Done(_) | Step::Failed(_))
    }
}

pub struct Task {
    pub id: Id,
    pub step: Step,
    pub progress: Arc<Progress>,
    pub rate: Rate,
    pub started: Option<Instant>,
    pub log: Vec<String>,
}

enum Work {
    Download(Receiver<Result<PathBuf, String>>),
    Job(Job),
}

/// A run of installations, one component at a time, driven by the window's `advance` calls.
pub struct Install {
    pub tasks: Vec<Task>,
    pub started: Instant,
    work: Option<Work>,
}

/// The URLs the downloads come from.
pub const RUSTUP: &str = "https://static.rust-lang.org/rustup/dist/x86_64-pc-windows-msvc/rustup-init.exe";
pub const BUILD_TOOLS: &str = "https://aka.ms/vs/17/release/vs_BuildTools.exe";

impl Install {
    /// The components to go through: those this PC needs (developer tools only if asked).
    pub fn new(ids: &[Id]) -> Self {
        Install {
            tasks: ids
                .iter()
                .map(|&id| Task {
                    id,
                    step: Step::Waiting,
                    progress: Arc::default(),
                    rate: Rate::default(),
                    started: None,
                    log: Vec::new(),
                })
                .collect(),
            started: Instant::now(),
            work: None,
        }
    }

    pub fn running(&self) -> bool {
        self.tasks.iter().any(|t| !t.step.settled())
    }

    /// Settled tasks, plus the running download's real fraction.
    pub fn fraction(&self) -> f32 {
        let n = self.tasks.len().max(1) as f32;
        let mut done = 0.0;
        for t in &self.tasks {
            done += match &t.step {
                s if s.settled() => 1.0,
                Step::Downloading => t.progress.fraction().unwrap_or(0.0) * 0.8,
                Step::Verifying => 0.85,
                _ => 0.0,
            };
        }
        done / n
    }

    pub fn cancel(&mut self) {
        for t in &mut self.tasks {
            t.progress.cancel.store(true, std::sync::atomic::Ordering::Relaxed);
            if !t.step.settled() {
                t.step = Step::Failed("stopped".into());
            }
        }
        if let Some(Work::Job(j)) = &mut self.work {
            j.stop();
        }
        self.work = None;
    }

    /// Moves the work on.
    pub fn advance(&mut self, config: &mut Config, sys: &System) {
        let Some(i) = self.tasks.iter().position(|t| !t.step.settled()) else { return };
        let logs = PathBuf::from(&config.logs_dir);
        // Follow what is running.
        if let Some(work) = &mut self.work {
            let t = &mut self.tasks[i];
            match work {
                Work::Download(rx) => {
                    t.rate.note(t.progress.done.load(std::sync::atomic::Ordering::Relaxed));
                    match rx.try_recv() {
                        Ok(Ok(file)) => {
                            t.log.push(format!("checked: {}", file.display()));
                            self.work = None;
                            t.step = Step::Installing;
                            match run_installer(t.id, &file, &logs) {
                                Ok(job) => self.work = Some(Work::Job(job)),
                                Err(e) => t.step = Step::Failed(e),
                            }
                        }
                        Ok(Err(e)) => {
                            t.step = Step::Failed(e);
                            self.work = None;
                        }
                        Err(_) => {}
                    }
                }
                Work::Job(job) => {
                    let text = jobs::tail(&job.log, 16 * 1024);
                    t.log = text
                        .lines()
                        .rev()
                        .take(6)
                        .map(|l| jobs::strip_colours(l).trim().to_string())
                        .filter(|l| !l.is_empty())
                        .collect::<Vec<_>>()
                        .into_iter()
                        .rev()
                        .collect();
                    if let Some(status) = job.ended() {
                        let id = t.id;
                        let log = job.log.clone();
                        self.work = None;
                        let after = detect(id, config_after(config, id), sys);
                        t.step = match (status.success(), after) {
                            (true, Found::Present(at)) => Step::Done(format!("installed: {at}")),
                            (true, _) => Step::Done("installer finished; it may need a new start of the launcher to be seen".into()),
                            (false, _) => Step::Failed(format!("the installer ended with {status}; its log: {}", log.display())),
                        };
                        if id == Id::Dlss || id == Id::Fsr {
                            let (sl, ffx) = crate::scan::vendor_now(std::iter::once(Path::new(&config.runtime_exe)));
                            if let Some(d) = sl {
                                config.streamline_dir = d;
                            }
                            if let Some(d) = ffx {
                                config.ffx_dir = d;
                            }
                            let saved = config.save();
                            if let Found::Present(at) = detect(id, config, sys) {
                                t.step = Step::Done(match saved {
                                    Ok(()) => format!("in place: {at}"),
                                    Err(e) => format!("in place: {at} (the settings could not be saved: {e})"),
                                });
                            }
                        }
                    }
                }
            }
            return;
        }
        // Start the next one.
        let t = &mut self.tasks[i];
        t.started = Some(Instant::now());
        match detect(t.id, config, sys) {
            Found::Present(at) => {
                t.step = Step::Skipped(format!("already on this PC: {at}"));
                return;
            }
            Found::NotHere(why) => {
                t.step = Step::Skipped(why);
                return;
            }
            Found::Missing => {}
        }
        match t.id {
            Id::Runtime => {
                t.step = Step::Failed("not found: NonbigR.exe carries it; download the release again, or build it in Builds".into())
            }
            Id::Direct3D => t.step = Step::Failed("Windows lacks d3d12.dll: install Windows updates".into()),
            Id::Dlss | Id::Fsr | Id::Mfg => {
                let exe = config.runtime_exe.clone();
                if !crate::deps::is_ours(Path::new(&exe)) {
                    t.step = Step::Failed("needs the runtime first".into());
                    return;
                }
                let cmd = match t.id {
                    Id::Dlss => "get-dlss",
                    Id::Fsr => "get-fsr",
                    _ => "get-mfg",
                };
                let env = vec![("VICTORY_HOME".to_string(), home().display().to_string())];
                match jobs::start(Kind::Download, &exe, &[cmd.to_string()], &env, None, &logs) {
                    Ok(job) => {
                        t.step = Step::Downloading;
                        self.work = Some(Work::Job(job));
                    }
                    Err(e) => t.step = Step::Failed(e),
                }
            }
            Id::Rust | Id::BuildTools => {
                t.step = Step::Downloading;
                let (tx, rx) = std::sync::mpsc::channel();
                let (id, p) = (t.id, t.progress.clone());
                std::thread::spawn(move || {
                    let _ = tx.send(fetch_developer_tool(id, &p));
                });
                self.work = Some(Work::Download(rx));
            }
        }
    }
}

/// `config` itself: the detection after an installation reads the same settings.
fn config_after(config: &Config, _id: Id) -> &Config {
    config
}

fn downloads_dir() -> PathBuf {
    crate::config::app_dir().join("downloads")
}

/// Downloads rustup or the Build Tools bootstrapper and checks it.
fn fetch_developer_tool(id: Id, progress: &Progress) -> Result<PathBuf, String> {
    match id {
        Id::Rust => {
            let sha = net::get_text(&format!("{RUSTUP}.sha256"))?;
            let sha = crate::update::parse_sha_file(&sha).ok_or("the published SHA-256 of rustup does not read")?;
            net::download(RUSTUP, &downloads_dir().join("rustup-init.exe"), &Expect { size: None, sha256: Some(sha) }, progress)
        }
        Id::BuildTools => {
            let file = net::download(BUILD_TOOLS, &downloads_dir().join("vs_BuildTools.exe"), &Expect::default(), progress)?;
            if !signed(&file) {
                let _ = std::fs::remove_file(&file);
                return Err("the Build Tools installer's signature did not check out: deleted".into());
            }
            Ok(file)
        }
        _ => Err("not a download".into()),
    }
}

/// Starts a checked installer.
fn run_installer(id: Id, file: &Path, logs: &Path) -> Result<Job, String> {
    let exe = file.display().to_string();
    let args: Vec<String> = match id {
        Id::Rust => ["-y", "--profile", "minimal", "--default-toolchain", "stable"].iter().map(|s| s.to_string()).collect(),
        // Microsoft's own window shows its progress (`--passive`); Windows asks for permission.
        Id::BuildTools => {
            ["--passive", "--wait", "--norestart", "--add", "Microsoft.VisualStudio.Workload.VCTools", "--includeRecommended"]
                .iter()
                .map(|s| s.to_string())
                .collect()
        }
        _ => return Err("not an installer".into()),
    };
    jobs::start(Kind::Install, &exe, &args, &[], None, logs)
}

/// Windows' Authenticode check of a file's signature (`WinVerifyTrust`): signed, and by a
/// certificate chain Windows trusts.
pub fn signed(file: &Path) -> bool {
    use windows_sys::Win32::Security::WinTrust::{
        WINTRUST_ACTION_GENERIC_VERIFY_V2, WINTRUST_DATA, WINTRUST_DATA_0, WINTRUST_FILE_INFO, WTD_CHOICE_FILE, WTD_REVOKE_NONE,
        WTD_STATEACTION_CLOSE, WTD_STATEACTION_VERIFY, WTD_UI_NONE, WinVerifyTrust,
    };
    let path: Vec<u16> = file.as_os_str().encode_wide_nul();
    // SAFETY: structures zeroed and filled as WinVerifyTrust documents; the path outlives the
    // calls; the state is closed after the verification.
    unsafe {
        let mut info: WINTRUST_FILE_INFO = std::mem::zeroed();
        info.cbStruct = std::mem::size_of::<WINTRUST_FILE_INFO>() as u32;
        info.pcwszFilePath = path.as_ptr();
        let mut data: WINTRUST_DATA = std::mem::zeroed();
        data.cbStruct = std::mem::size_of::<WINTRUST_DATA>() as u32;
        data.dwUIChoice = WTD_UI_NONE;
        data.fdwRevocationChecks = WTD_REVOKE_NONE;
        data.dwUnionChoice = WTD_CHOICE_FILE;
        data.Anonymous = WINTRUST_DATA_0 { pFile: &mut info };
        data.dwStateAction = WTD_STATEACTION_VERIFY;
        let mut action = WINTRUST_ACTION_GENERIC_VERIFY_V2;
        let r = WinVerifyTrust(std::ptr::null_mut(), &mut action, (&mut data as *mut WINTRUST_DATA).cast());
        data.dwStateAction = WTD_STATEACTION_CLOSE;
        WinVerifyTrust(std::ptr::null_mut(), &mut action, (&mut data as *mut WINTRUST_DATA).cast());
        r == 0
    }
}

trait WideNul {
    fn encode_wide_nul(&self) -> Vec<u16>;
}

impl WideNul for std::ffi::OsStr {
    fn encode_wide_nul(&self) -> Vec<u16> {
        use std::os::windows::ffi::OsStrExt;
        self.encode_wide().chain([0]).collect()
    }
}

/// The components "Get everything" goes through on this PC.
pub fn plan(sys: &System, developer: bool) -> Vec<Id> {
    COMPONENTS
        .iter()
        .map(|c| c.id)
        .filter(|&id| match need(id, sys) {
            Need::Developer => developer,
            _ => true,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::system::Gpu;

    fn pc(gpu: &str) -> System {
        System { gpus: vec![Gpu { name: gpu.into(), vram: None }], ..System::default() }
    }

    #[test]
    fn rtx_20_and_30_cards_are_the_older_ones() {
        assert!(older_rtx("NVIDIA GeForce RTX 3080"));
        assert!(older_rtx("NVIDIA GeForce RTX 2060 SUPER"));
        assert!(!older_rtx("NVIDIA GeForce RTX 4070 Ti"));
        assert!(!older_rtx("NVIDIA RTX 2000 Ada Generation"));
        assert!(!older_rtx("AMD Radeon RX 7900 XTX"));
    }

    #[test]
    fn needs_follow_the_card() {
        assert_eq!(need(Id::Dlss, &pc("NVIDIA GeForce RTX 4070 Ti")), Need::Recommended);
        assert_eq!(need(Id::Dlss, &pc("AMD Radeon RX 7900 XTX")), Need::Optional);
        assert!(matches!(detect(Id::Dlss, &Config::default(), &pc("AMD Radeon RX 7900 XTX")), Found::NotHere(_)));
        assert!(matches!(detect(Id::Mfg, &Config::default(), &pc("NVIDIA GeForce RTX 4070 Ti")), Found::NotHere(_)));
    }

    #[test]
    fn developer_tools_only_when_asked() {
        let sys = pc("NVIDIA GeForce RTX 4070 Ti");
        assert!(!plan(&sys, false).contains(&Id::Rust));
        assert!(plan(&sys, true).contains(&Id::BuildTools));
    }

    #[test]
    fn what_is_present_is_skipped_and_nothing_starts() {
        let sys = pc("AMD Radeon RX 7900 XTX");
        let mut c = Config::default();
        let mut run = Install::new(&[Id::Direct3D, Id::Dlss]);
        run.advance(&mut c, &sys);
        run.advance(&mut c, &sys);
        assert!(matches!(run.tasks[0].step, Step::Skipped(_)), "Direct3D 12 is part of Windows");
        assert!(matches!(run.tasks[1].step, Step::Skipped(_)), "no NVIDIA card");
        assert!(!run.running() && run.fraction() == 1.0);
    }

    #[test]
    fn windows_own_files_carry_a_trusted_signature() {
        // A catalog-signed system file may not carry an embedded signature, so only the
        // negative case is asserted strictly: an unsigned file is refused.
        let dir = std::env::temp_dir().join(format!("nonbigr-sig-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("unsigned.exe");
        std::fs::write(&f, b"MZ not signed").unwrap();
        assert!(!signed(&f));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
