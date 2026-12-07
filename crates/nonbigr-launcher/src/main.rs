//! NonbigR: a desktop launcher that sets up, builds, updates and starts the NonbigR runtime for
//! your own copy of the game.
//!
//! Modules: `config` (settings), `library` (games, their art and playtime), `system` (this PC),
//! `monitor` (live measurements), `deps` (what the runtime needs), `installer` ("Get
//! everything"), `setup` (preparing shaders and pipelines), `builds` (the Build Manager),
//! `update` (GitHub Releases), `net` (the only network code), `jobs` (processes and their
//! progress), `presets` (switch sets), `diagnostics` (logs), `scan` (finding things),
//! `activity` (recent events), `offline` (the network policy), `theme` (the looks to choose
//! from), `pages` and `style` (the interface).
#![windows_subsystem = "windows"]

mod activity;
mod builds;
mod config;
mod deps;
mod diagnostics;
mod installer;
mod jobs;
mod library;
mod mark;
mod monitor;
mod net;
mod offline;
mod pages;
mod presets;
mod progress;
mod scan;
mod setup;
mod store;
mod style;
mod system;
mod theme;
mod update;

use eframe::egui::{self, Align, Color32, Layout, RichText};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use config::Config;
use jobs::{Job, Kind, Live};
use style::Icon;
use theme::Look;

fn main() -> eframe::Result<()> {
    update::clean_up();
    let migrated = config::migrate_old_install();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("NonbigR")
            .with_inner_size([1320.0, 840.0])
            .with_min_inner_size([980.0, 640.0])
            .with_icon(icon()),
        centered: true,
        ..Default::default()
    };
    eframe::run_native("NonbigR", options, Box::new(move |cc| Ok(Box::new(App::new(cc, migrated)))))
}

/// NonbigR's logo (`tools/make_logo.py`), 256 pixels a side: the window icon and the brand.
pub const LOGO: &[u8] = include_bytes!("../assets/logo-256.png");

/// The window's icon: the logo (the executable's icon is the same, from `build.rs`), else the
/// drawn mark.
fn icon() -> egui::IconData {
    match library::decode_image(LOGO, 128) {
        Some(([w, h], rgba)) => egui::IconData { rgba, width: w as u32, height: h as u32 },
        None => {
            let (rgba, n) = mark_pixels(64);
            egui::IconData { rgba, width: n, height: n }
        }
    }
}

pub use mark::mark_pixels;

#[derive(PartialEq, Eq, Hash, Clone, Copy, Debug)]
pub enum Page {
    Home,
    Library,
    Performance,
    Builds,
    Settings,
    Diagnostics,
    About,
}

/// The pages in the order the navigation shows them.
pub const PAGES: [Page; 7] = [Page::Home, Page::Library, Page::Performance, Page::Builds, Page::Diagnostics, Page::Settings, Page::About];

/// A page's short name, for the rail, the tabs and the dock.
pub fn page_label(page: Page) -> &'static str {
    match page {
        Page::Home => "Play",
        Page::Library => "Library",
        Page::Performance => "Monitor",
        Page::Builds => "Builds",
        Page::Settings => "Settings",
        Page::Diagnostics => "Doctor",
        Page::About => "About",
    }
}

pub fn page_icon(page: Page) -> Icon {
    match page {
        Page::Home => Icon::Play,
        Page::Library => Icon::Library,
        Page::Performance => Icon::Pulse,
        Page::Builds => Icon::Cube,
        Page::Settings => Icon::Gear,
        Page::Diagnostics => Icon::Doc,
        Page::About => Icon::Info,
    }
}

/// How long a message stays on screen.
const TOAST_SECS: f32 = 7.0;

/// Caches as measured on demand (walking a cache of thousands of files is not done every frame).
#[derive(Default, Clone)]
pub struct CacheStats {
    pub shaders: (u64, u64),
    pub pipelines: (u64, u64),
    pub logs: (u64, u64),
    pub runtimes: (u64, u64),
    pub downloads: (u64, u64),
    pub measured: bool,
}

pub struct App {
    pub config: Config,
    pub sys: system::System,
    pub monitor: monitor::Monitor,
    pub deps: Vec<deps::Check>,
    pub game: library::Game,
    pub splash: Option<egui::TextureHandle>,
    pub logo: Option<egui::TextureHandle>,
    /// NonbigR's own logo, for the navigation and About.
    pub brand: Option<egui::TextureHandle>,
    pub playtime: library::Playtime,
    pub page: Page,
    /// The Settings page's section shown.
    pub settings_tab: u8,
    pub job: Option<Job>,
    pub setup: Option<setup::Setup>,
    pub install: Option<installer::Install>,
    pub build_run: Option<builds::Build>,
    pub history: Vec<builds::Record>,
    pub update: update::State,
    /// The update window was closed for this session.
    pub update_hidden: bool,
    pub live: Option<Live>,
    /// The last thing the launcher has to say: shown as a toast for a few seconds.
    pub message: String,
    pub activity: Vec<activity::Entry>,
    pub scanning: Option<std::sync::mpsc::Receiver<scan::Found>>,
    pub scan_seen: Arc<AtomicUsize>,
    pub caches: Option<std::sync::mpsc::Receiver<CacheStats>>,
    pub cache_stats: CacheStats,
    pub log_text: String,
    pub log_filter: u8,
    pub log_summary: Option<diagnostics::LogSummary>,
    pub show_build_log: bool,
    /// Every area of the road to a playable build, not only the heaviest.
    pub show_all_progress: bool,
    pub confirm_clear: bool,
    /// The first click on Settings' "Delete old logs": the second one deletes.
    pub confirm_logs: bool,
    pub report: Option<PathBuf>,
    /// The look last put in force, and whether things moved then.
    applied: Option<(Look, bool)>,
    /// The message on screen, and since when.
    shown: (String, Instant),
    /// What the window does on the next frame after the game started (`Config::after_play`).
    after_start: Option<u8>,
    /// The memory was given back since the window was minimized.
    trimmed: bool,
    polled: Instant,
    played_tick: Instant,
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>, migrated: Option<String>) -> Self {
        cc.egui_ctx.set_theme(egui::Theme::Dark);
        // The size is Settings → Appearance's; Ctrl and +/- would fight it.
        cc.egui_ctx.options_mut(|o| o.zoom_with_keyboard = false);
        let (mut config, settings_note) = Config::load();
        unpack_runtime(&mut config);
        let sys = system::read();
        if let Some(m) = &migrated {
            activity::note(m);
        }
        if let Some(n) = &settings_note {
            activity::note(n);
        }
        let update = if config.check_updates { update::check() } else { update::State::Idle };
        let mut app = App {
            deps: deps::check(&config, &sys),
            game: library::read(&config.game_dir),
            monitor: monitor::start(),
            config,
            sys,
            splash: None,
            logo: None,
            brand: None,
            playtime: library::Playtime::load(),
            page: Page::Home,
            settings_tab: 0,
            job: None,
            setup: None,
            install: None,
            build_run: None,
            history: builds::history(),
            update,
            update_hidden: false,
            live: None,
            message: settings_note.or(migrated).unwrap_or_default(),
            activity: activity::load(),
            scanning: None,
            scan_seen: Arc::default(),
            caches: None,
            cache_stats: CacheStats::default(),
            log_text: String::new(),
            log_filter: 0,
            log_summary: None,
            show_build_log: false,
            show_all_progress: false,
            confirm_clear: false,
            confirm_logs: false,
            report: None,
            applied: None,
            shown: (String::new(), Instant::now()),
            after_start: None,
            trimmed: false,
            polled: Instant::now(),
            played_tick: Instant::now(),
        };
        app.apply_look(&cc.egui_ctx, 0.0);
        app.load_art(&cc.egui_ctx);
        // `--page <name>` opens on a page (for screenshots and shortcuts).
        let args: Vec<String> = std::env::args().collect();
        if let Some(name) = args.iter().position(|a| a == "--page").and_then(|i| args.get(i + 1)) {
            app.page = match name.as_str() {
                "library" => Page::Library,
                "performance" => Page::Performance,
                "builds" => Page::Builds,
                "settings" => Page::Settings,
                "diagnostics" => Page::Diagnostics,
                "about" => Page::About,
                _ => Page::Home,
            };
        }
        if !scan::is_game_dir(Path::new(&app.config.game_dir)) || !Path::new(&app.config.runtime_exe).is_file() {
            app.start_scan();
        }
        app
    }

    /// Puts the chosen look in force: the colours (turning slowly with the drift), roundness,
    /// cards, density, motion, the faces (only when the headings' face changed) and the size.
    fn apply_look(&mut self, ctx: &egui::Context, now: f32) -> Look {
        let look = self.config.look.effective();
        let motion = self.config.animations && !look.lite;
        let drifting = look.drift && motion;
        let changed = self.applied.as_ref().is_none_or(|(l, m)| *l != look || *m != motion);
        if changed || drifting {
            let base = theme::palette(&look);
            style::set_palette(&if drifting { theme::drifted(&base, now * 8.0) } else { base });
            style::set_knobs(&look, motion);
            if self.applied.as_ref().is_none_or(|(l, _)| l.slanted != look.slanted) {
                style::fonts(ctx, look.slanted);
            }
            style::visuals(ctx);
            self.applied = Some((look.clone(), motion));
        }
        // Not while a slider is held: the page would grow under the pointer.
        if (ctx.zoom_factor() - look.scale).abs() > 0.001 && !ctx.input(|i| i.pointer.any_down()) {
            ctx.set_zoom_factor(look.scale);
        }
        look
    }

    /// The title's own images, from its folder, and NonbigR's logo. The lite mode keeps none
    /// (the drawn mark stands in).
    pub fn load_art(&mut self, ctx: &egui::Context) {
        if self.config.look.lite {
            self.splash = None;
            self.logo = None;
            self.brand = None;
            return;
        }
        let tex = |path: &Option<PathBuf>, name: &str, side: u32| {
            let (size, px) = library::load_image(path.as_ref()?, side)?;
            Some(ctx.load_texture(name, egui::ColorImage::from_rgba_unmultiplied(size, &px), egui::TextureOptions::LINEAR))
        };
        self.splash = tex(&self.game.splash, "splash", 1280);
        self.logo = tex(&self.game.logo, "logo", 256);
        if self.brand.is_none() {
            self.brand = library::decode_image(LOGO, 256).map(|(size, px)| {
                ctx.load_texture("nonbigr", egui::ColorImage::from_rgba_unmultiplied(size, &px), egui::TextureOptions::LINEAR)
            });
        }
    }

    pub fn refresh(&mut self, ctx: &egui::Context) {
        self.game = library::read(&self.config.game_dir);
        self.deps = deps::check(&self.config, &self.sys);
        self.load_art(ctx);
    }

    pub fn note(&mut self, text: &str) {
        activity::note(text);
        self.activity = activity::load();
        self.message = text.to_string();
    }

    /// Shows a page (and measures the caches for the pages that show them).
    pub fn go(&mut self, page: Page) {
        self.page = page;
        if matches!(page, Page::Performance | Page::Library | Page::Home) {
            self.measure_caches();
        }
    }

    pub fn start_scan(&mut self) {
        if self.scanning.is_some() {
            return;
        }
        let (tx, rx) = std::sync::mpsc::channel();
        let seen = self.scan_seen.clone();
        seen.store(0, Ordering::Relaxed);
        std::thread::spawn(move || {
            let found = scan::scan(|n| seen.store(n, Ordering::Relaxed));
            let _ = tx.send(found);
        });
        self.scanning = Some(rx);
        self.message = "Looking for the game and the runtime on this PC…".into();
    }

    /// Takes what the scan found where nothing usable was chosen.
    fn take_scan(&mut self, found: scan::Found, ctx: &egui::Context) {
        let c = &mut self.config;
        let defaults = Config::default();
        let mut took = Vec::new();
        if let Some(g) = found.game_dir
            && !scan::is_game_dir(Path::new(&c.game_dir))
        {
            c.game_dir = g.display().to_string();
            took.push("game");
        }
        if let Some(r) = found.runtime_exe
            && !Path::new(&c.runtime_exe).is_file()
        {
            c.runtime_exe = r.display().to_string();
            took.push("runtime");
        }
        if let Some(r) = found.classic_exe
            && !Path::new(&c.classic_exe).is_file()
        {
            c.classic_exe = r.display().to_string();
        }
        if let Some(s) = found.source_dir
            && c.source_dir.is_empty()
        {
            c.source_dir = s.display().to_string();
        }
        for (slot, value, default) in [
            (&mut c.cache_dir, found.cache_dir, defaults.cache_dir),
            (&mut c.data_dir, found.data_dir, defaults.data_dir),
            (&mut c.classic_cache_dir, found.classic_cache_dir, defaults.classic_cache_dir),
            (&mut c.classic_data_dir, found.classic_data_dir, defaults.classic_data_dir),
            (&mut c.ffx_dir, found.ffx_dir, defaults.ffx_dir),
            (&mut c.streamline_dir, found.streamline_dir, defaults.streamline_dir),
        ] {
            if let Some(v) = value
                && (*slot == default || slot.is_empty())
            {
                *slot = v;
                took.push("folders");
            }
        }
        took.dedup();
        self.message = if took.is_empty() {
            format!("Scan done ({} folders): nothing new to take.", found.folders_seen)
        } else {
            format!("Found and set: {}.", took.join(", "))
        };
        self.save_config();
        self.refresh(ctx);
    }

    /// Saves the settings. A failure is said in the message line, never dropped: the player
    /// would otherwise believe a change was kept.
    pub fn save_config(&mut self) {
        if let Err(e) = self.config.save() {
            self.message = format!("Could not save the settings: {e}");
        }
    }

    fn busy(&self) -> bool {
        self.job.is_some()
            || self.setup.as_ref().is_some_and(setup::Setup::running)
            || self.install.as_ref().is_some_and(installer::Install::running)
            || self.build_run.as_ref().is_some_and(builds::Build::running)
    }

    /// "Get everything": the components this PC needs, fetched where missing.
    pub fn get_everything(&mut self) {
        if self.busy() {
            self.message = "Something is already running.".into();
            return;
        }
        let plan = installer::plan(&self.sys, self.config.developer);
        self.install = Some(installer::Install::new(&plan));
        self.note("Get everything started");
    }

    /// One component only (the Get buttons).
    pub fn get_one(&mut self, id: installer::Id) {
        if self.busy() {
            self.message = "Something is already running.".into();
            return;
        }
        self.install = Some(installer::Install::new(&[id]));
    }

    pub fn start_build(&mut self) {
        if self.busy() {
            self.message = "Something is already running.".into();
            return;
        }
        self.build_run = Some(builds::Build::new(&self.config));
        self.page = Page::Builds;
        self.note("Runtime build started");
    }

    pub fn play(&mut self) {
        if self.busy() {
            self.message = "Something is already running.".into();
            return;
        }
        let problems = self.config.problems();
        if let Some(p) = problems.first() {
            self.message = p.clone();
            return;
        }
        let preset = self.config.preset;
        let (exe, _, _) = self.config.folders_for(preset);
        let exe = exe.to_string();
        let game_exe = Path::new(&self.config.game_dir).join(&self.game.executable).display().to_string();
        // Only NonbigR's own runtime is started (`deps::is_ours`).
        if !deps::is_ours(Path::new(&exe)) {
            self.message = "That program is not NonbigR's runtime: set NonbigR's under Settings, or build it.".into();
            return;
        }
        // The current runtime through `victory play`, so its F1 menu saves and applies its
        // settings; Classic as before.
        let (args, env) = if preset.classic() {
            let mut args = vec!["run".to_string(), game_exe, "--execute".to_string()];
            if let Some(console) = preset.console() {
                args.splice(2..2, ["--console".to_string(), console.to_string()]);
            }
            (args, presets::environment(&self.config, preset))
        } else {
            presets::play_command(&self.config, preset, &game_exe)
        };
        self.save_config();
        match jobs::start(Kind::Game, &exe, &args, &env, None, Path::new(&self.config.logs_dir)) {
            Ok(job) => {
                self.playtime.begin(&self.game_key());
                self.playtime.save();
                self.played_tick = Instant::now();
                self.live = None;
                self.monitor.watch.store(job.pid(), Ordering::Relaxed);
                self.job = Some(job);
                let text = format!("{} started ({})", self.game.name, preset.label());
                self.note(&text);
                self.after_start = Some(self.config.after_play);
            }
            Err(e) => self.message = format!("Could not start the game: {e}."),
        }
    }

    pub fn start_setup(&mut self) {
        if self.busy() {
            self.message = "Wait for what is running to end first.".into();
            return;
        }
        self.setup = Some(setup::Setup::new());
        self.page = Page::Home;
    }

    /// The key playtime is kept under: the title's identity.
    pub fn game_key(&self) -> String {
        if self.game.id.is_empty() { "game".into() } else { self.game.id.clone() }
    }

    pub fn measure_caches(&mut self) {
        if self.caches.is_some() {
            return;
        }
        let (_, cache, _) = self.config.folders_for(self.config.preset);
        let cache = PathBuf::from(cache);
        let logs = PathBuf::from(&self.config.logs_dir);
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let app = config::app_dir();
            let stats = CacheStats {
                shaders: system::folder_size(&cache.join("shaders")),
                pipelines: system::folder_size(&cache.join("pipelines")),
                logs: system::folder_size(&logs),
                runtimes: system::folder_size(&app.join("runtimes")),
                downloads: {
                    let (a, b) = system::folder_size(&app.join("downloads"));
                    let (c, d) = system::folder_size(&app.join("updates"));
                    (a + c, b + d)
                },
                measured: true,
            };
            let _ = tx.send(stats);
        });
        self.caches = Some(rx);
    }

    fn poll(&mut self, ctx: &egui::Context) {
        if let Some(rx) = &self.scanning
            && let Ok(found) = rx.try_recv()
        {
            self.scanning = None;
            self.take_scan(found, ctx);
        }
        if let Some(rx) = &self.caches
            && let Ok(stats) = rx.try_recv()
        {
            self.cache_stats = stats;
            self.caches = None;
        }
        self.poll_update();
        if self.polled.elapsed() < Duration::from_millis(500) {
            return;
        }
        self.polled = Instant::now();
        if let Some(s) = &mut self.setup
            && s.running()
        {
            let env = presets::environment(&self.config, self.config.preset);
            s.advance(&mut self.config, &self.sys, &env);
            if !s.running() {
                let text = if s.ready() {
                    "Game prepared: shaders and pipelines ready"
                } else {
                    "Preparation ended: see the steps for what is left"
                };
                self.note(text);
                self.deps = deps::check(&self.config, &self.sys);
                self.cache_stats.measured = false;
            }
        }
        if let Some(i) = &mut self.install
            && i.running()
        {
            i.advance(&mut self.config, &self.sys);
            if !i.running() {
                let failed = i.tasks.iter().filter(|t| matches!(t.step, installer::Step::Failed(_))).count();
                let text = if failed == 0 {
                    "Every component is in place".to_string()
                } else {
                    format!("Get everything ended: {failed} component(s) did not install")
                };
                self.note(&text);
                self.deps = deps::check(&self.config, &self.sys);
            }
        }
        if let Some(b) = &mut self.build_run
            && (b.running() || b.ended.is_none())
        {
            b.advance(&mut self.config, &self.sys);
            if !b.running() && b.ended.is_some() {
                self.history = builds::history();
                self.activity = activity::load();
                self.deps = deps::check(&self.config, &self.sys);
            }
        }
        let mut ended = None;
        let key = self.game_key();
        if let Some(job) = &mut self.job {
            if job.kind == Kind::Game {
                let text = jobs::tail(&job.log, 96 * 1024);
                if let Some(l) = jobs::parse_live(&text) {
                    self.live = Some(l);
                }
                // Playtime counts while the game runs, saved every half minute.
                if self.played_tick.elapsed() >= Duration::from_secs(30) {
                    let secs = self.played_tick.elapsed().as_secs();
                    self.played_tick = Instant::now();
                    self.playtime.add(&key, secs);
                    self.playtime.save();
                }
            }
            if let Some(status) = job.ended() {
                ended = Some((job.kind, status.success()));
            }
        }
        if let Some((kind, ok)) = ended {
            self.monitor.watch.store(0, Ordering::Relaxed);
            if kind == Kind::Game {
                self.playtime.add(&key, self.played_tick.elapsed().as_secs());
                self.playtime.save();
            }
            if let Some(job) = &self.job {
                self.log_summary = Some(diagnostics::summarize(&jobs::tail(&job.log, 4 << 20)));
            }
            let text = format!("The {} ended{}", kind.label(), if ok { "" } else { " with an error (see Diagnostics)" });
            self.note(&text);
            self.job = None;
            self.deps = deps::check(&self.config, &self.sys);
        }
        if self.page == Page::Diagnostics {
            let log =
                self.job.as_ref().map(|j| j.log.clone()).or_else(|| diagnostics::newest_log(Path::new(&self.config.logs_dir), "game"));
            if let Some(log) = log {
                let text = jobs::tail(&log, 128 * 1024);
                let lines: Vec<&str> = text
                    .lines()
                    .filter(|l| match self.log_filter {
                        1 => l.contains(" WARN ") || l.contains(" ERROR "),
                        2 => l.contains(" ERROR "),
                        _ => true,
                    })
                    .collect();
                self.log_text = lines[lines.len().saturating_sub(300)..].join("\n");
            }
        }
    }

    fn poll_update(&mut self) {
        use update::State;
        let next = match &mut self.update {
            State::Checking(rx) => match rx.try_recv() {
                Ok(Ok(r)) => Some(update::judge(r, &self.config.skipped_version)),
                // No release yet (or the repository was renamed and not yet released): not a fault.
                Ok(Err(e)) if e.contains(" 404 ") => Some(State::UpToDate(update::Version::current())),
                Ok(Err(e)) => Some(State::Failed(e)),
                Err(std::sync::mpsc::TryRecvError::Empty) => None,
                Err(_) => Some(State::Failed("the check stopped".into())),
            },
            State::Downloading { release, progress, rate, done } => {
                rate.note(progress.done.load(Ordering::Relaxed));
                match done.try_recv() {
                    Ok(Ok(file)) => {
                        let current = std::env::current_exe().map_err(|e| e.to_string());
                        let v = release.version().unwrap_or(update::Version(0, 0, 0));
                        Some(match current.and_then(|c| update::swap_in(&c, &file, &update::backup_path())) {
                            Ok(()) => State::Installed(v),
                            Err(e) => State::Failed(e),
                        })
                    }
                    Ok(Err(e)) => Some(State::Failed(e)),
                    Err(_) => None,
                }
            }
            _ => None,
        };
        if let Some(n) = next {
            match &n {
                State::Installed(v) => self.note(&format!("NonbigR {v} installed: restart to use it")),
                State::Available(r) => self.message = format!("NonbigR {} is available", r.tag_name),
                _ => {}
            }
            self.update = n;
        }
    }

    /// One line on what is running, and its share done when known.
    fn activity_line(&self) -> Option<(String, Option<f32>)> {
        if let Some(b) = &self.build_run
            && b.running()
        {
            return Some((format!("Building: {}", b.current().map_or("", |s| s.label())), Some(b.fraction())));
        }
        if let Some(i) = &self.install
            && i.running()
        {
            return Some(("Getting components".into(), Some(i.fraction())));
        }
        if let Some(s) = &self.setup
            && s.running()
        {
            return Some((format!("Preparing ({:.0} %)", s.fraction() * 100.0), Some(s.fraction())));
        }
        let job = self.job.as_ref()?;
        let secs = job.started.elapsed().as_secs();
        Some((format!("{} running, {}:{:02}", capitalized(job.kind.label()), secs / 60, secs % 60), None))
    }

    /// The monitor's latest measurements.
    fn sample(&self) -> monitor::Sample {
        self.monitor.metrics.lock().map(|m| m.now.clone()).unwrap_or_default()
    }

    /// The pages for the navigation, each with its icon, short name and a dot for news.
    fn nav_items(&self) -> Vec<(Page, Icon, &'static str, Option<Color32>)> {
        let update_badge = matches!(self.update, update::State::Available(_)).then(style::accent);
        let build_badge = self.build_run.as_ref().filter(|b| b.running()).map(|_| style::accent3());
        PAGES
            .iter()
            .map(|&p| {
                let badge = match p {
                    Page::Builds => build_badge,
                    Page::Settings => update_badge,
                    _ => None,
                };
                (p, page_icon(p), page_label(p), badge)
            })
            .collect()
    }

    /// The rail on the left: the logo, the pages, what is running, the version.
    fn rail(&mut self, ctx: &egui::Context, t: f32) {
        let items = self.nav_items();
        egui::SidePanel::left("nav")
            .exact_width(if style::compact() { 78.0 } else { 88.0 })
            .resizable(false)
            .show_separator_line(false)
            .frame(egui::Frame::none().inner_margin(egui::Margin { left: 12.0, right: 4.0, top: 14.0, bottom: 14.0 }))
            .show(ctx, |ui| {
                let rect = ui.max_rect();
                style::glass_at(ui.painter(), rect, 24.0, style::accent3(), 1.0);
                ui.allocate_new_ui(egui::UiBuilder::new().max_rect(rect.shrink2(egui::vec2(3.0, 10.0))), |ui| {
                    style::brand_mark(ui, self.brand.as_ref());
                    ui.add_space(8.0);
                    ui.spacing_mut().item_spacing.y = 3.0;
                    for (page, glyph, label, badge) in &items {
                        if style::rail_item(ui, *glyph, label, self.page == *page, *badge).clicked() {
                            self.go(*page);
                        }
                    }
                    ui.with_layout(Layout::bottom_up(Align::Center), |ui| {
                        ui.label(RichText::new(format!("v{}", env!("CARGO_PKG_VERSION"))).size(11.0).color(style::muted()));
                        if let Some((what, f)) = self.activity_line() {
                            let (r, response) = ui.allocate_exact_size(egui::vec2(36.0, 36.0), egui::Sense::hover());
                            style::ring(ui.painter(), r.center(), 13.0, 3.5, f, style::accent(), t);
                            response.on_hover_text(what);
                        }
                    });
                });
            });
    }

    /// Tabs along the top: the wordmark, the pages and the meters.
    fn top_tabs(&mut self, ctx: &egui::Context, look: &Look) {
        let items = self.nav_items();
        egui::TopBottomPanel::top("top")
            .exact_height(if style::compact() { 58.0 } else { 66.0 })
            .show_separator_line(false)
            .frame(egui::Frame::none().inner_margin(egui::Margin { left: 14.0, right: 14.0, top: 12.0, bottom: 2.0 }))
            .show(ctx, |ui| {
                let rect = ui.max_rect();
                style::glass_at(ui.painter(), rect, 22.0, style::accent3(), 1.0);
                ui.allocate_new_ui(egui::UiBuilder::new().max_rect(rect.shrink2(egui::vec2(12.0, 0.0))), |ui| {
                    ui.horizontal_centered(|ui| {
                        style::wordmark(ui, self.brand.as_ref());
                        ui.add_space(12.0);
                        let room = (ui.available_width() - if look.meters { 230.0 } else { 0.0 }).max(200.0);
                        if let Some(page) = style::tabs(ui, &items, self.page, room) {
                            self.go(page);
                        }
                        if look.meters {
                            let m = self.sample();
                            let ram = (m.ram_total > 0).then(|| m.ram_used as f32 / m.ram_total as f32 * 100.0);
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                style::meter_bars(
                                    ui,
                                    &[("RAM", ram, style::accent3()), ("GPU", m.gpu, style::accent()), ("CPU", m.cpu, style::accent2())],
                                );
                            });
                        }
                    });
                });
            });
    }

    /// The status bar: the runtime, the game, the scan and what is running on the left; the
    /// update, the launcher's own memory and the meters on the right. Along the bottom, or along
    /// the top with the dock.
    fn status_bar(&mut self, ctx: &egui::Context, look: &Look) {
        let docked = look.nav == 2;
        let panel = if docked { egui::TopBottomPanel::top("status") } else { egui::TopBottomPanel::bottom("status") };
        panel
            .exact_height(if docked {
                56.0
            } else if style::compact() {
                40.0
            } else {
                46.0
            })
            .show_separator_line(false)
            .frame(egui::Frame::none().inner_margin(egui::Margin {
                left: 14.0,
                right: 14.0,
                top: if docked { 10.0 } else { 4.0 },
                bottom: if docked { 2.0 } else { 8.0 },
            }))
            .show(ctx, |ui| {
                let rect = ui.max_rect();
                style::glass_at(ui.painter(), rect, 16.0, style::accent3(), 0.8);
                ui.allocate_new_ui(egui::UiBuilder::new().max_rect(rect.shrink2(egui::vec2(12.0, 0.0))), |ui| {
                    ui.horizontal_centered(|ui| {
                        if docked {
                            style::wordmark(ui, self.brand.as_ref());
                            ui.add_space(8.0);
                        }
                        self.status_items(ui, look);
                    });
                });
            });
    }

    fn status_items(&mut self, ui: &mut egui::Ui, look: &Look) {
        let ours = deps::is_ours(Path::new(&self.config.runtime_exe));
        style::chip(ui, if ours { "Runtime ready" } else { "No runtime" }, if ours { style::GOOD } else { style::STOP });
        if self.job.as_ref().is_some_and(|j| j.kind == Kind::Game) {
            style::chip(ui, "Game running", style::accent());
        } else if let Some((what, _)) = self.activity_line() {
            style::chip(ui, &what, style::accent3());
        }
        if self.scanning.is_some() {
            style::chip(ui, &format!("Scanning ({} folders)", self.scan_seen.load(Ordering::Relaxed)), style::accent2());
        }
        let m = self.sample();
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            match &self.update {
                update::State::Available(r) => {
                    if style::pill(ui, &format!("Update {}", r.tag_name), true).clicked() {
                        self.update_hidden = false;
                    }
                }
                update::State::Checking(_) => style::chip(ui, "Checking for updates", style::accent3()),
                update::State::Installed(_) => style::chip(ui, "Restart to update", style::accent()),
                _ => {}
            }
            if let Some(own) = m.own_ram {
                style::chip(ui, &format!("Launcher {} MB", own / (1024 * 1024)), style::accent2());
            }
            if look.meters && look.nav != 1 {
                let ram = (m.ram_total > 0).then(|| m.ram_used as f32 / m.ram_total as f32 * 100.0);
                style::meter_bars(ui, &[("RAM", ram, style::accent3()), ("GPU", m.gpu, style::accent()), ("CPU", m.cpu, style::accent2())]);
            }
        });
    }

    /// A page's name and what it is for, above it.
    fn page_header(&self, ui: &mut egui::Ui) {
        let (title, sub) = page_info(self.page);
        ui.label(RichText::new(title).font(style::bold(if style::compact() { 24.0 } else { 28.0 })).color(Color32::WHITE));
        ui.label(RichText::new(sub).size(12.5).color(style::soft()));
        style::gap(ui);
    }

    /// The dock along the bottom.
    fn dock(&mut self, ctx: &egui::Context) {
        let items = self.nav_items();
        let size = if style::compact() { 40.0 } else { 46.0 };
        egui::Area::new(egui::Id::new("dock"))
            .anchor(egui::Align2::CENTER_BOTTOM, egui::vec2(0.0, -6.0))
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                if let Some(page) = style::dock(ui, size, &items, self.page) {
                    self.go(page);
                }
            });
    }

    /// The last message as a toast for a few seconds (a click puts it away).
    fn toast(&mut self, ctx: &egui::Context, docked: bool) {
        if self.message.is_empty() || self.update_window_shown() {
            return;
        }
        if self.shown.0 != self.message {
            self.shown = (self.message.clone(), Instant::now());
        }
        let age = self.shown.1.elapsed().as_secs_f32();
        if age > TOAST_SECS {
            self.message.clear();
            return;
        }
        let fade = if style::motion() { (age / 0.25).min((TOAST_SECS - age) / 0.5).clamp(0.0, 1.0) } else { 1.0 };
        let lift = if docked { 132.0 } else { 58.0 };
        let width = (ctx.screen_rect().width() * 0.4).clamp(300.0, 520.0);
        let mut dismissed = false;
        egui::Area::new(egui::Id::new("toast"))
            .anchor(egui::Align2::CENTER_BOTTOM, egui::vec2(0.0, -lift))
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                dismissed = style::toast(ui, &self.message, width, fade).clicked();
            });
        if dismissed {
            self.message.clear();
        }
        let soon = if style::motion() && !(0.3..=TOAST_SECS - 0.6).contains(&age) { 33 } else { 250 };
        ctx.request_repaint_after(Duration::from_millis(soon));
    }

    /// How soon to draw again: about 30 frames a second while something moves, slower when
    /// idle, rarely in the background or minimized (input always draws at once).
    fn pace(&self, look: &Look, focused: bool, minimized: bool) -> Duration {
        let busy = self.busy() || self.scanning.is_some() || self.update.busy();
        let moving = style::motion();
        let ms = if minimized {
            2000
        } else if !focused {
            1000
        } else if busy {
            if moving { 33 } else { 250 }
        } else if moving {
            33
        } else if look.lite {
            2000
        } else {
            1000
        };
        Duration::from_millis(ms)
    }

    /// Minimizes or closes the window once the game has started, as chosen; gives the
    /// launcher's memory back to Windows once while minimized.
    fn window_actions(&mut self, ctx: &egui::Context, minimized: bool) {
        match self.after_start.take() {
            Some(1) => ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true)),
            Some(2) => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            _ => {}
        }
        if minimized && !self.trimmed {
            system::trim_memory();
            self.trimmed = true;
        } else if !minimized {
            self.trimmed = false;
        }
    }
}

/// A page's name and what it is for, above it.
pub fn page_info(page: Page) -> (&'static str, &'static str) {
    match page {
        Page::Home => ("Play", "Get everything, prepare the game, and play."),
        Page::Library => ("Library", "Your game, the runtimes on this PC, and what they take on disk."),
        Page::Performance => ("Monitor", "Live from Windows' performance counters, once a second. Nothing here is estimated."),
        Page::Builds => ("Build Manager", "Build the runtime from its source, watch every stage, keep track of what was built."),
        Page::Settings => ("Settings", "Saved as you change them, in nonbigr-launcher.json."),
        Page::Diagnostics => ("Doctor", "What this PC has, what the last runs said, and a report to share when asking for help."),
        Page::About => ("About", "NonbigR, its links, credits and licences."),
    }
}

pub fn capitalized(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str())
}

/// The file name NonbigR gives its runtime (the runtime's own build calls it `victory.exe`).
pub const RUNTIME_NAME: &str = "NonbigR-Runtime.exe";

/// With a runtime inside this executable (`NONBIGR_RUNTIME_EXE` at build time), it is unpacked
/// to `%LOCALAPPDATA%\NonbigR\runtime\NonbigR-Runtime.exe` when missing or different, and used
/// when no other runtime is set. The copy is known by its length and the fingerprint written
/// beside it (`build.rs`), so the runtime inside is not read at every start. The `victory.exe`
/// earlier versions unpacked there is removed and the setting moved to the new name.
fn unpack_runtime(config: &mut Config) {
    #[cfg(embedded_runtime)]
    {
        static RUNTIME: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/runtime.bin"));
        const RUNTIME_ID: &str = include_str!(concat!(env!("OUT_DIR"), "/runtime.id"));
        let dir = config::app_dir().join("runtime");
        let exe = dir.join(RUNTIME_NAME);
        let stamp = dir.join("NonbigR-Runtime.id");
        let same = std::fs::metadata(&exe).is_ok_and(|m| m.len() == RUNTIME.len() as u64)
            && std::fs::read_to_string(&stamp).is_ok_and(|s| s.trim() == RUNTIME_ID);
        if !same {
            let _ = std::fs::create_dir_all(&dir);
            if std::fs::write(&exe, RUNTIME).is_ok() {
                let _ = std::fs::write(&stamp, RUNTIME_ID);
            }
        }
        let old = dir.join("victory.exe");
        if old.is_file() {
            let _ = std::fs::remove_file(&old);
        }
        let set = Path::new(&config.runtime_exe);
        if config.runtime_exe.is_empty() || set == old || !set.is_file() || !deps::is_ours(set) {
            config.runtime_exe = exe.display().to_string();
        }
    }
    #[cfg(not(embedded_runtime))]
    let _ = config;
}

impl eframe::App for App {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        style::bg().to_normalized_gamma_f32()
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll(ctx);
        let now = ctx.input(|i| i.time) as f32;
        let look = self.apply_look(ctx, now);
        let t = if style::motion() { now } else { 0.0 };
        let (focused, minimized) = ctx.input(|i| (i.focused, i.viewport().minimized.unwrap_or(false)));
        ctx.request_repaint_after(self.pace(&look, focused, minimized));
        self.window_actions(ctx, minimized);
        if minimized {
            return;
        }

        let screen = ctx.screen_rect();
        let back = ctx.layer_painter(egui::LayerId::background());
        let art = if look.backdrop == 4 { self.splash.as_ref() } else { None };
        style::backdrop(&back, screen, t, look.backdrop, art, look.dim);
        if look.cursor_light
            && let Some(p) = ctx.input(|i| i.pointer.hover_pos())
        {
            style::cursor_light(&back, p);
        }

        match look.nav {
            1 => self.top_tabs(ctx, &look),
            2 => {}
            _ => self.rail(ctx, t),
        }
        self.status_bar(ctx, &look);
        let docked = look.nav == 2;
        let side = if style::compact() { 14.0 } else { 20.0 };
        let bottom = if docked { 132.0 } else { 10.0 };
        egui::CentralPanel::default()
            .frame(egui::Frame::none().inner_margin(egui::Margin { left: side, right: side + 4.0, top: 14.0, bottom }))
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().id_salt(self.page).auto_shrink([false, false]).show(ui, |ui| {
                    ui.set_max_width(ui.available_width().min(1400.0));
                    if self.page != Page::Home {
                        self.page_header(ui);
                    }
                    match self.page {
                        Page::Home => self.page_home(ui, t),
                        Page::Library => self.page_library(ui, t),
                        Page::Performance => self.page_performance(ui, t),
                        Page::Builds => self.page_builds(ui, t),
                        Page::Settings => self.page_settings(ui, ctx, t),
                        Page::Diagnostics => self.page_diagnostics(ui),
                        Page::About => self.page_about(ui, ctx),
                    }
                    ui.add_space(24.0);
                });
            });
        if docked {
            self.dock(ctx);
        }
        self.toast(ctx, docked);
        self.update_window(ctx, t);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_mark_is_round_with_clear_corners() {
        let (px, n) = super::mark_pixels(32);
        assert_eq!(px.len(), (n * n * 4) as usize);
        assert_eq!(px[3], 0, "the corner is clear");
        let centre = ((n / 4 * n + n / 2) * 4 + 3) as usize;
        assert_eq!(px[centre], 255, "the upper middle is the disc");
    }

    #[test]
    fn every_page_is_in_the_navigation_once() {
        for p in super::PAGES {
            assert_eq!(super::PAGES.iter().filter(|q| **q == p).count(), 1);
            assert!(!super::page_label(p).is_empty());
        }
    }
}
