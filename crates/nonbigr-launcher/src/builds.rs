//! The Build Manager: the runtime built from its source, in thirteen stages that each say what
//! they really did. Progress comes from the tools' own output: cargo's JSON messages (one per
//! compiled unit), the runtime's shader and pipeline counts, the test summary. A total is shown
//! only when one is known (the last build's unit count), and a time left only once a tenth of a
//! known total is done.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use crate::config::Config;
use crate::jobs::{self, Job, Kind};
use crate::setup::Status;

/// The runtime source's layout: NonbigR's own runtime (`apps/nonbigr-runtime`, from 0.6),
/// Darner's (`apps/darner`) or VIctory's (`apps/victory`, earlier bases). Its package, its
/// shader crate and its program follow.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Source {
    pub package: &'static str,
    pub shader: &'static str,
}

impl Source {
    pub fn of(src: &Path) -> Option<Source> {
        if src.join("apps").join("nonbigr-runtime").is_dir() {
            Some(Source { package: "nonbigr-runtime", shader: "nonbigr-shader" })
        } else if src.join("apps").join("darner").is_dir() {
            Some(Source { package: "darner", shader: "darner-shader" })
        } else if src.join("apps").join("victory").is_dir() {
            Some(Source { package: "victory", shader: "victory-shader" })
        } else {
            None
        }
    }

    /// The built program: `target/release/<package>.exe`.
    pub fn exe(src: &Path) -> PathBuf {
        let package = Source::of(src).map_or("victory", |s| s.package);
        src.join("target").join("release").join(format!("{package}.exe"))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Environment,
    Dependencies,
    Configuration,
    Download,
    Source,
    Rust,
    Native,
    Shaders,
    ShaderCheck,
    Pipelines,
    Tests,
    Output,
    Finalize,
}

impl Stage {
    pub const ALL: [Stage; 13] = [
        Stage::Environment,
        Stage::Dependencies,
        Stage::Configuration,
        Stage::Download,
        Stage::Source,
        Stage::Rust,
        Stage::Native,
        Stage::Shaders,
        Stage::ShaderCheck,
        Stage::Pipelines,
        Stage::Tests,
        Stage::Output,
        Stage::Finalize,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Stage::Environment => "Checking environment",
            Stage::Dependencies => "Checking dependencies",
            Stage::Configuration => "Preparing build configuration",
            Stage::Download => "Downloading crate dependencies",
            Stage::Source => "Preparing source code",
            Stage::Rust => "Compiling Rust components",
            Stage::Native => "Compiling native components",
            Stage::Shaders => "Translating shaders",
            Stage::ShaderCheck => "Validating shaders",
            Stage::Pipelines => "Preparing pipelines",
            Stage::Tests => "Running automated tests",
            Stage::Output => "Validating build output",
            Stage::Finalize => "Finalizing installation",
        }
    }
}

pub struct Row {
    pub stage: Stage,
    pub status: Status,
    pub started: Option<Instant>,
    pub took: Option<Duration>,
}

/// One finished build, for the history.
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Record {
    pub when: u64,
    pub commit: String,
    pub ok: bool,
    pub seconds: u64,
    pub units: u64,
    pub sha256: String,
    pub exe: String,
    pub note: String,
}

pub fn history_path() -> PathBuf {
    crate::config::app_dir().join("builds.json")
}

pub fn history() -> Vec<Record> {
    std::fs::read_to_string(history_path()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

fn remember(r: Record) {
    let mut all = history();
    all.insert(0, r);
    all.truncate(20);
    if let Ok(t) = serde_json::to_string_pretty(&all) {
        let _ = crate::store::write_atomic(&history_path(), t.as_bytes());
    }
}

/// What cargo's JSON output says so far.
#[derive(Default, Clone, Debug, PartialEq)]
pub struct CargoProgress {
    pub units: u64,
    pub scripts: u64,
    pub fresh: u64,
    pub warnings: u64,
    pub errors: u64,
    pub current: String,
    pub finished: Option<bool>,
}

/// Reads `cargo build --message-format=json-render-diagnostics` output (stdout's JSON lines and
/// stderr's rendered diagnostics in one log).
pub fn parse_cargo(text: &str) -> CargoProgress {
    let mut p = CargoProgress::default();
    for line in text.lines() {
        let l = line.trim();
        if l.starts_with('{') {
            if l.contains(r#""reason":"compiler-artifact""#) {
                p.units += 1;
                if l.contains(r#""fresh":true"#) {
                    p.fresh += 1;
                }
                if let Some(name) = json_field(l, r#""target":{"#, "name") {
                    p.current = name;
                }
            } else if l.contains(r#""reason":"build-script-executed""#) {
                p.scripts += 1;
            } else if l.contains(r#""reason":"build-finished""#) {
                p.finished = Some(l.contains(r#""success":true"#));
            }
        } else if l.starts_with("warning:") && !l.contains("generated") {
            p.warnings += 1;
        } else if l.starts_with("error") && !l.starts_with("error: could not compile") {
            p.errors += 1;
        }
    }
    p
}

/// The string value of `key` inside the object that starts at `object` (no JSON crate needed
/// for one field of a large line).
fn json_field(line: &str, object: &str, key: &str) -> Option<String> {
    let at = line.find(object)? + object.len();
    let rest = &line[at..];
    let k = format!(r#""{key}":""#);
    let s = rest.find(&k)? + k.len();
    let end = rest[s..].find('"')?;
    Some(rest[s..s + end].to_string())
}

/// `test result: ok. 120 passed; 0 failed; ...` lines, summed.
pub fn parse_tests(text: &str) -> (u64, u64) {
    let (mut passed, mut failed) = (0, 0);
    for l in text.lines().filter(|l| l.contains("test result:")) {
        let num = |word: &str| {
            l.split(';')
                .find(|p| p.contains(word))
                .and_then(|p| p.split_whitespace().rev().nth(1).and_then(|n| n.parse::<u64>().ok()))
                .unwrap_or(0)
        };
        passed += num(" passed");
        failed += num(" failed");
    }
    (passed, failed)
}

/// The commit a checkout is at, read from its `.git` files (no program run).
pub fn commit(src: &Path) -> Option<String> {
    let dot = src.join(".git");
    let git_dir = if dot.is_file() {
        let t = std::fs::read_to_string(&dot).ok()?;
        let p = PathBuf::from(t.trim().strip_prefix("gitdir:")?.trim());
        if p.is_absolute() { p } else { src.join(p) }
    } else {
        dot
    };
    let head = std::fs::read_to_string(git_dir.join("HEAD")).ok()?;
    let head = head.trim();
    let Some(r) = head.strip_prefix("ref:") else { return Some(head.chars().take(12).collect()) };
    let r = r.trim();
    // A worktree's refs live in the main repository (`commondir`).
    let common = std::fs::read_to_string(git_dir.join("commondir")).ok().map(|c| git_dir.join(c.trim())).unwrap_or_else(|| git_dir.clone());
    for dir in [&git_dir, &common] {
        if let Ok(h) = std::fs::read_to_string(dir.join(r)) {
            return Some(h.trim().chars().take(12).collect());
        }
        if let Ok(packed) = std::fs::read_to_string(dir.join("packed-refs"))
            && let Some(line) = packed.lines().find(|l| l.ends_with(r))
        {
            return Some(line.chars().take(12).collect());
        }
    }
    None
}

pub struct Build {
    pub rows: Vec<Row>,
    pub started: Instant,
    pub ended: Option<Duration>,
    pub job: Option<Job>,
    pub cargo: CargoProgress,
    pub commit: Option<String>,
    pub built: Option<PathBuf>,
    pub sha256: Option<String>,
    pub shaders: Option<jobs::ShaderProgress>,
    /// The last lines of what is running, for the live log.
    pub tail: Vec<String>,
    /// Unit count of the last successful build: the total for this one's percentage.
    pub expected_units: Option<u64>,
}

impl Build {
    pub fn new(config: &Config) -> Self {
        Build {
            rows: Stage::ALL.iter().map(|&s| Row { stage: s, status: Status::Pending, started: None, took: None }).collect(),
            started: Instant::now(),
            ended: None,
            job: None,
            cargo: CargoProgress::default(),
            commit: None,
            built: None,
            sha256: None,
            shaders: None,
            tail: Vec::new(),
            expected_units: config.last_build_units,
        }
    }

    pub fn running(&self) -> bool {
        self.rows.iter().any(|r| !r.status.settled())
    }

    pub fn ok(&self) -> bool {
        self.rows.iter().all(|r| r.status.complete())
    }

    pub fn fraction(&self) -> f32 {
        let mut done = 0.0;
        for r in &self.rows {
            done += match &r.status {
                Status::Running(d, Some(t)) if *t > 0 => (*d as f32 / *t as f32).min(0.99),
                Status::Running(..) | Status::Pending => 0.0,
                _ => 1.0,
            };
        }
        done / self.rows.len() as f32
    }

    pub fn current(&self) -> Option<Stage> {
        self.rows.iter().find(|r| !r.status.settled()).map(|r| r.stage)
    }

    /// Time left in the compile, once a tenth of a known total is done.
    pub fn compile_eta(&self) -> Option<Duration> {
        let total = self.expected_units?;
        let row = self.rows.iter().find(|r| r.stage == Stage::Rust)?;
        let started = row.started?;
        let done = self.cargo.units;
        if done * 10 < total || done >= total || row.status.settled() {
            return None;
        }
        let per = started.elapsed().as_secs_f64() / done as f64;
        Some(Duration::from_secs_f64(per * (total - done) as f64))
    }

    fn set(&mut self, stage: Stage, status: Status) {
        if let Some(r) = self.rows.iter_mut().find(|r| r.stage == stage) {
            if r.started.is_none() {
                r.started = Some(Instant::now());
            }
            if status.settled() && r.took.is_none() {
                r.took = r.started.map(|s| s.elapsed());
            }
            r.status = status;
        }
    }

    fn stop_rest(&mut self, why: &str) {
        for r in &mut self.rows {
            if !r.status.settled() {
                r.status = Status::Blocked(why.into());
            }
        }
    }

    pub fn cancel(&mut self) {
        if let Some(j) = &mut self.job {
            j.stop();
        }
        self.job = None;
        self.stop_rest("cancelled");
        self.finish(None);
    }

    fn finish(&mut self, config: Option<&mut Config>) {
        if self.ended.is_some() {
            return;
        }
        let took = self.started.elapsed();
        self.ended = Some(took);
        let ok = self.ok();
        if let Some(c) = config
            && ok
        {
            c.last_build_units = Some(self.cargo.units);
            if let Err(e) = c.save() {
                crate::activity::note(&format!("The build's unit count was not saved: {e}"));
            }
        }
        let failed = self.rows.iter().find(|r| matches!(r.status, Status::Failed(_) | Status::Blocked(_)));
        remember(Record {
            when: crate::library::now(),
            commit: self.commit.clone().unwrap_or_default(),
            ok,
            seconds: took.as_secs(),
            units: self.cargo.units,
            sha256: self.sha256.clone().unwrap_or_default(),
            exe: self.built.as_ref().map(|p| p.display().to_string()).unwrap_or_default(),
            note: failed
                .map(|r| format!("{}: {}", r.stage.label(), status_text(&r.status)))
                .unwrap_or_else(|| "built and installed".into()),
        });
        crate::activity::note(if ok { "Runtime built and installed" } else { "Runtime build did not finish" });
    }

    #[expect(clippy::too_many_arguments, reason = "the stage plus the process description `jobs::start` takes, each used once")]
    fn start_job(
        &mut self,
        stage: Stage,
        kind: Kind,
        exe: &str,
        args: &[&str],
        cwd: Option<&Path>,
        env: &[(String, String)],
        logs: &Path,
    ) -> bool {
        let args: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        match jobs::start(kind, exe, &args, env, cwd, logs) {
            Ok(job) => {
                self.job = Some(job);
                self.set(stage, Status::Running(0, None));
                true
            }
            Err(e) => {
                self.set(stage, Status::Failed(e));
                false
            }
        }
    }

    /// Moves the build on; called twice a second by the window.
    pub fn advance(&mut self, config: &mut Config, sys: &crate::system::System) {
        let Some(stage) = self.current() else {
            self.finish(Some(config));
            return;
        };
        let src = PathBuf::from(&config.source_dir);
        let logs = PathBuf::from(&config.logs_dir);
        let cargo = crate::installer::cargo().map(|p| p.display().to_string()).unwrap_or_default();
        if let Some(job) = &mut self.job {
            let text = jobs::tail(&job.log, 4 << 20);
            self.tail = text
                .lines()
                .rev()
                .filter(|l| !l.trim_start().starts_with('{'))
                .take(8)
                .map(|l| jobs::strip_colours(l).trim_end().to_string())
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .collect();
            let ended = job.ended();
            match stage {
                Stage::Download => {
                    let n = text.lines().filter(|l| l.trim_start().starts_with("Downloaded ")).count() as u64;
                    match ended {
                        None => self.set(stage, Status::Running(n, None)),
                        Some(s) if s.success() => {
                            self.job = None;
                            self.set(
                                stage,
                                Status::Done(if n == 0 {
                                    "every crate was already here".into()
                                } else {
                                    format!("{n} crates downloaded from crates.io")
                                }),
                            );
                        }
                        Some(s) => {
                            self.job = None;
                            self.set(stage, Status::Failed(format!("cargo fetch ended with {s}: is the network reachable?")));
                            self.stop_rest("waits for the crates");
                        }
                    }
                }
                Stage::Rust | Stage::Native => {
                    self.cargo = parse_cargo(&text);
                    let total = self.expected_units.filter(|t| *t >= self.cargo.units);
                    match ended {
                        None => {
                            self.set(Stage::Rust, Status::Running(self.cargo.units, total));
                            self.set(Stage::Native, Status::Running(self.cargo.scripts, None));
                        }
                        Some(s) if s.success() => {
                            self.job = None;
                            let c = self.cargo.clone();
                            self.set(
                                Stage::Rust,
                                Status::Done(format!("{} units ({} up to date), {} warnings", c.units, c.fresh, c.warnings)),
                            );
                            self.set(
                                Stage::Native,
                                Status::Done(format!(
                                    "{} build scripts ran (Windows resources, shaders compiled at build time)",
                                    c.scripts
                                )),
                            );
                        }
                        Some(s) => {
                            self.job = None;
                            let why = format!("cargo ended with {s}: {} errors (see the log)", self.cargo.errors);
                            self.set(Stage::Rust, Status::Failed(why));
                            self.set(Stage::Native, Status::Blocked("the compile stopped".into()));
                            self.stop_rest("the compile stopped");
                        }
                    }
                }
                Stage::Shaders => {
                    let p = jobs::parse_shaders(&text);
                    match ended {
                        None => self.set(stage, Status::Running(p.done, config.shader_total)),
                        Some(s) => {
                            self.job = None;
                            if s.success() && p.finished {
                                config.shader_total = Some(p.done + p.failed);
                                let mut msg = format!("{} shaders translated and cached", p.done);
                                if let Err(e) = config.save() {
                                    msg.push_str(&format!(" (the count was not saved: {e})"));
                                }
                                self.set(stage, Status::Done(msg));
                            } else {
                                self.set(stage, Status::Failed(format!("the runtime ended with {s}")));
                            }
                            self.shaders = Some(p);
                        }
                    }
                }
                Stage::Pipelines => {
                    let p = jobs::parse_pipelines(&text);
                    match ended {
                        None => self.set(stage, Status::Running(p.done, p.to_make)),
                        Some(s) => {
                            self.job = None;
                            self.set(
                                stage,
                                if s.success() {
                                    Status::Done(format!("{} pipelines made, {} refused by the card", p.done, p.refused))
                                } else {
                                    Status::Failed(format!("ended with {s}"))
                                },
                            );
                        }
                    }
                }
                Stage::Tests => {
                    let (passed, failed) = parse_tests(&text);
                    match ended {
                        None => self.set(stage, Status::Running(passed + failed, None)),
                        Some(s) => {
                            self.job = None;
                            self.set(
                                stage,
                                if s.success() && failed == 0 {
                                    Status::Done(format!("{passed} passed, 0 failed"))
                                } else {
                                    Status::Failed(format!("{passed} passed, {failed} failed (see the log)"))
                                },
                            );
                        }
                    }
                }
                _ => self.job = None,
            }
            return;
        }
        match stage {
            Stage::Environment => {
                let free = crate::system::free_space(&src).unwrap_or(0);
                if sys.build < 17763 {
                    self.set(stage, Status::Failed(format!("{}: the runtime needs Windows 10 1809 or later", sys.windows)));
                    self.stop_rest("waits for a newer Windows");
                } else if free < 15 << 30 {
                    self.set(
                        stage,
                        Status::Blocked(format!("{} free where the source is; a build needs about 15 GB", crate::system::gb(free))),
                    );
                    self.stop_rest("waits for disk space");
                } else {
                    self.set(stage, Status::Done(format!("{}, {} threads, {} free", sys.windows, sys.threads, crate::system::gb(free))));
                }
            }
            Stage::Dependencies => {
                let mut missing = Vec::new();
                if cargo.is_empty() {
                    missing.push("Rust (cargo)");
                }
                if crate::installer::msvc().is_none() {
                    missing.push("Visual Studio Build Tools (C++)");
                }
                if missing.is_empty() {
                    self.set(stage, Status::Done("cargo and the MSVC toolset are installed".into()));
                } else {
                    self.set(
                        stage,
                        Status::Blocked(format!("missing {}: Home → Get everything, with developer tools on", missing.join(" and "))),
                    );
                    self.stop_rest("waits for the build tools");
                }
            }
            Stage::Configuration => {
                if !src.join("Cargo.toml").is_file() || Source::of(&src).is_none() {
                    self.set(
                        stage,
                        Status::Blocked(
                            "set the runtime's source folder (with Cargo.toml and apps\\darner or apps\\victory) in Settings".into(),
                        ),
                    );
                    self.stop_rest("waits for the source folder");
                } else {
                    let channel = std::fs::read_to_string(src.join("rust-toolchain.toml"))
                        .ok()
                        .and_then(|t| {
                            t.lines().find(|l| l.trim_start().starts_with("channel")).map(|l| l.split('"').nth(1).unwrap_or("").to_string())
                        })
                        .unwrap_or_else(|| "the default toolchain".into());
                    let package = Source::of(&src).map_or("victory", |s| s.package);
                    self.set(stage, Status::Done(format!("release profile, package {package}, {channel}")));
                }
            }
            Stage::Download => {
                self.start_job(stage, Kind::Build, &cargo, &["fetch"], Some(&src), &[], &logs);
            }
            Stage::Source => {
                self.commit = commit(&src);
                let msg = match &self.commit {
                    Some(c) => format!("at commit {c}"),
                    None => "not a git checkout: built as it is".into(),
                };
                self.set(stage, Status::Done(msg));
            }
            Stage::Rust => {
                let package = Source::of(&src).map_or("victory", |s| s.package);
                if self.start_job(
                    stage,
                    Kind::Build,
                    &cargo,
                    &["build", "--release", "-p", package, "--message-format=json-render-diagnostics"],
                    Some(&src),
                    &[],
                    &logs,
                ) {
                    self.set(Stage::Native, Status::Running(0, None));
                } else {
                    self.stop_rest("the compile did not start");
                }
            }
            Stage::Native => self.set(stage, Status::Done("built with the Rust components".into())),
            Stage::Shaders => {
                let exe = Source::exe(&src);
                if !config.build_shaders {
                    self.set(stage, Status::NotApplicable("off in Settings (Home → Initialize does it too)".into()));
                } else if !crate::scan::is_game_dir(Path::new(&config.game_dir)) {
                    self.set(stage, Status::NotApplicable("no game folder set: shaders are translated from your own copy".into()));
                } else {
                    let threads = sys.threads.saturating_sub(2).max(1).to_string();
                    let env = crate::presets::environment(config, config.preset);
                    let game = config.game_dir.clone();
                    self.start_job(
                        stage,
                        Kind::Shaders,
                        &exe.display().to_string(),
                        &["shaders", &game, "--jobs", &threads],
                        None,
                        &env,
                        &logs,
                    );
                }
            }
            Stage::ShaderCheck => {
                let msg = match &self.shaders {
                    Some(p) if p.failed == 0 => Status::Done(format!("all {} translated programs passed", p.done)),
                    Some(p) => {
                        Status::Done(format!("{} passed; {} the translator does not handle yet (listed in the log)", p.done, p.failed))
                    }
                    None => Status::NotApplicable("no shaders were translated in this build".into()),
                };
                self.set(stage, msg);
            }
            Stage::Pipelines => {
                let (_, cache, _) = config.folders_for(config.preset);
                let exe = Source::exe(&src);
                if !Path::new(cache).join("pipelines").join("known-pipelines.bin").is_file() || !config.build_shaders {
                    self.set(stage, Status::NotApplicable("no recorded pipelines yet (they are written during play)".into()));
                } else {
                    let env = crate::presets::environment(config, config.preset);
                    self.start_job(stage, Kind::Pipelines, &exe.display().to_string(), &["warm"], None, &env, &logs);
                }
            }
            Stage::Tests => {
                if config.build_tests {
                    let shader = Source::of(&src).map_or("victory-shader", |s| s.shader);
                    self.start_job(stage, Kind::Build, &cargo, &["test", "--release", "-p", shader, "--lib"], Some(&src), &[], &logs);
                } else {
                    self.set(stage, Status::NotApplicable("off in Settings (the shader tests take several minutes)".into()));
                }
            }
            Stage::Output => {
                let exe = Source::exe(&src);
                let name = exe.file_name().map_or_else(String::new, |n| n.to_string_lossy().into_owned());
                if !exe.is_file() {
                    self.set(stage, Status::Failed(format!("no target\\release\\{name}")));
                } else if !crate::update::looks_like_windows_program(&exe) {
                    self.set(stage, Status::Failed(format!("{name} is not a Windows program")));
                } else if !crate::deps::is_ours(&exe) {
                    self.set(stage, Status::Failed("this source is not NonbigR's runtime (its F1 menu does not name NonbigR)".into()));
                } else {
                    let sha = crate::net::sha256_file(&exe).unwrap_or_default();
                    let size = std::fs::metadata(&exe).map_or(0, |m| m.len());
                    self.set(stage, Status::Done(format!("{:.1} MB, SHA-256 {}…", size as f64 / 1e6, &sha[..sha.len().min(16)])));
                    self.sha256 = Some(sha);
                    self.built = Some(exe);
                }
            }
            Stage::Finalize => {
                let Some(exe) = self.built.clone() else {
                    self.set(stage, Status::Blocked("nothing to install".into()));
                    return;
                };
                let name = format!("NonbigR-Runtime-{}.exe", self.commit.clone().unwrap_or_else(|| crate::library::now().to_string()));
                let dir = crate::config::app_dir().join("runtimes");
                let dest = dir.join(name);
                match std::fs::create_dir_all(&dir).and_then(|_| std::fs::copy(&exe, &dest)) {
                    Ok(_) => {
                        config.runtime_exe = dest.display().to_string();
                        let msg = match config.save() {
                            Ok(()) => format!("installed as {}", dest.display()),
                            Err(e) => format!(
                                "installed as {}, but the settings could not be saved ({e}): after a restart, choose it again under Settings",
                                dest.display()
                            ),
                        };
                        self.set(stage, Status::Done(msg));
                    }
                    Err(e) => self.set(stage, Status::Failed(format!("cannot copy it to {}: {e}", dir.display()))),
                }
            }
        }
    }
}

pub fn status_text(s: &Status) -> String {
    match s {
        Status::Pending => "waiting".into(),
        Status::Running(d, Some(t)) => format!("{d} of {t}"),
        Status::Running(d, None) => format!("{d} so far"),
        Status::Done(m) | Status::NotApplicable(m) | Status::Blocked(m) | Status::Failed(m) => m.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Darner's source layout and VIctory's: the package, the shader crate and the program follow.
    #[test]
    fn the_source_layout_names_the_package_and_the_program() {
        let dir = std::env::temp_dir().join(format!("nonbigr-source-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(Source::of(&dir), None);
        std::fs::create_dir_all(dir.join("apps").join("victory")).unwrap();
        assert_eq!(Source::of(&dir).map(|s| (s.package, s.shader)), Some(("victory", "victory-shader")));
        assert!(Source::exe(&dir).ends_with(Path::new("target").join("release").join("victory.exe")));
        std::fs::create_dir_all(dir.join("apps").join("darner")).unwrap();
        assert_eq!(Source::of(&dir).map(|s| (s.package, s.shader)), Some(("darner", "darner-shader")));
        assert!(Source::exe(&dir).ends_with(Path::new("target").join("release").join("darner.exe")));
        std::fs::create_dir_all(dir.join("apps").join("nonbigr-runtime")).unwrap();
        assert_eq!(Source::of(&dir).map(|s| (s.package, s.shader)), Some(("nonbigr-runtime", "nonbigr-shader")));
        assert!(Source::exe(&dir).ends_with(Path::new("target").join("release").join("nonbigr-runtime.exe")));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn cargos_messages_are_counted() {
        let log = r#"{"reason":"compiler-artifact","package_id":"x","target":{"kind":["lib"],"name":"serde","src_path":"a"},"fresh":true}
{"reason":"build-script-executed","package_id":"y"}
{"reason":"compiler-artifact","package_id":"z","target":{"kind":["bin"],"name":"victory","src_path":"b"},"fresh":false}
warning: unused variable: `a`
warning: `victory-gpu` (lib) generated 1 warning
{"reason":"build-finished","success":true}"#;
        let p = parse_cargo(log);
        assert_eq!((p.units, p.fresh, p.scripts, p.warnings), (2, 1, 1, 1));
        assert_eq!(p.current, "victory");
        assert_eq!(p.finished, Some(true));
    }

    #[test]
    fn test_summaries_are_summed() {
        let t = "test result: ok. 120 passed; 0 failed; 3 ignored; 0 measured\ntest result: FAILED. 7 passed; 2 failed; 0 ignored";
        assert_eq!(parse_tests(t), (127, 2));
    }

    #[test]
    fn a_blank_source_folder_blocks_with_a_reason_and_starts_nothing() {
        let mut c = Config { source_dir: std::env::temp_dir().join("nonbigr-no-source").display().to_string(), ..Config::default() };
        let sys = crate::system::read();
        let mut b = Build::new(&c);
        for _ in 0..4 {
            b.advance(&mut c, &sys);
        }
        assert!(b.job.is_none(), "no process was started");
        assert!(!b.running(), "every stage settled");
        assert!(
            b.rows
                .iter()
                .any(|r| matches!(&r.status, Status::Blocked(w) if w.contains("source") || w.contains("tools") || w.contains("disk")))
        );
    }

    #[test]
    fn this_checkouts_commit_is_read_from_its_files() {
        // The repository this crate is in (a git checkout).
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(2).unwrap();
        if root.join(".git").exists() {
            let c = commit(root).expect("a commit");
            assert!(c.len() == 12 && c.chars().all(|x| x.is_ascii_hexdigit()), "{c}");
        }
    }
}
