//! The pages: Play, Library, Performance, Build Manager, Settings, Diagnostics and About, and
//! the update window. Every control does what it says; every number shown comes from what is
//! on disk or measured, never made up.

mod builds;
mod diagnostics;
mod performance;
mod settings;
mod update;

use eframe::egui::{self, Align, Align2, Color32, Layout, Pos2, Rect, RichText, Rounding, Sense, Vec2};
use std::path::Path;

use crate::deps::State;
use crate::installer::{self, Found, Step};
use crate::library::{ago, duration};
use crate::presets::Preset;
use crate::setup::Status;
use crate::style::Icon;
use crate::{App, Page, style, system};

pub fn label_value(ui: &mut egui::Ui, k: &str, v: &str) {
    ui.label(RichText::new(k).color(style::muted()));
    // Long values end in an ellipsis inside the card (the whole value shows on hover).
    ui.add(egui::Label::new(RichText::new(v).color(Color32::WHITE).font(style::semibold(14.0))).truncate()).on_hover_text(v);
    ui.end_row();
}

pub fn status_look(s: &Status) -> (&'static str, Color32, String) {
    match s {
        Status::Pending => ("waiting", style::muted(), String::new()),
        Status::Running(d, Some(t)) => ("running", style::accent3(), format!("{d} of {t}")),
        Status::Running(d, None) => ("running", style::accent3(), if *d > 0 { format!("{d} so far") } else { String::new() }),
        Status::Done(m) => ("done", style::GOOD, m.clone()),
        Status::NotApplicable(m) => ("not needed", style::accent2(), m.clone()),
        Status::Blocked(m) => ("blocked", style::WARN, m.clone()),
        Status::Failed(m) => ("failed", style::STOP, m.clone()),
    }
}

/// A step's indicator: a tick, a cross, a dash, a spinning ring or a dot.
pub fn indicator(painter: &egui::Painter, c: Pos2, look: &str, color: Color32, fraction: Option<f32>, t: f32) {
    match look {
        "running" => {
            painter.circle_filled(c, 13.0, style::alpha(color, 0.15));
            style::ring(painter, c, 10.0, 2.5, fraction, color, t);
        }
        "done" => {
            painter.circle_filled(c, 11.0, style::alpha(color, 0.9));
            painter.line_segment([c + Vec2::new(-4.5, 0.0), c + Vec2::new(-1.0, 3.5)], egui::Stroke::new(2.0_f32, Color32::WHITE));
            painter.line_segment([c + Vec2::new(-1.0, 3.5), c + Vec2::new(5.0, -3.5)], egui::Stroke::new(2.0_f32, Color32::WHITE));
        }
        "failed" => {
            painter.circle_filled(c, 11.0, style::alpha(color, 0.9));
            painter.line_segment([c + Vec2::new(-4.0, -4.0), c + Vec2::new(4.0, 4.0)], egui::Stroke::new(2.0_f32, Color32::WHITE));
            painter.line_segment([c + Vec2::new(4.0, -4.0), c + Vec2::new(-4.0, 4.0)], egui::Stroke::new(2.0_f32, Color32::WHITE));
        }
        "waiting" => {
            painter.circle_stroke(c, 10.0, egui::Stroke::new(1.5_f32, style::alpha(Color32::WHITE, 0.25)));
        }
        _ => {
            painter.circle_filled(c, 11.0, style::alpha(color, 0.25));
            painter.circle_stroke(c, 11.0, egui::Stroke::new(1.5_f32, color));
            painter.line_segment([c + Vec2::new(-4.0, 0.0), c + Vec2::new(4.0, 0.0)], egui::Stroke::new(2.0_f32, Color32::WHITE));
        }
    }
}

/// One row of a stage list: indicator, label, detail, and a time on the right.
pub fn stage_row(
    ui: &mut egui::Ui,
    n: usize,
    label: &str,
    status: &Status,
    took: Option<std::time::Duration>,
    running_for: Option<std::time::Duration>,
    t: f32,
) {
    let (look, color, detail) = status_look(status);
    let fraction = match status {
        Status::Running(d, Some(total)) if *total > 0 => Some(*d as f32 / *total as f32),
        _ => None,
    };
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(Vec2::new(34.0, 34.0), Sense::hover());
        indicator(ui.painter(), r.center(), look, color, fraction, t);
        ui.vertical(|ui| {
            ui.set_max_width(ui.available_width() - 120.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("{n:02}")).font(style::semibold(11.0)).color(style::muted()));
                ui.label(RichText::new(label).font(style::semibold(14.0)).color(if look == "waiting" {
                    style::soft()
                } else {
                    Color32::WHITE
                }));
            });
            if !detail.is_empty() {
                ui.label(RichText::new(&detail).size(12.0).color(if look == "failed" { style::STOP } else { style::soft() }));
            }
            if look == "running" {
                style::bar(ui, fraction, 4.0, color, t);
            }
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let time = took.or(running_for).map(clock).unwrap_or_default();
            ui.label(RichText::new(time).font(style::semibold(12.0)).color(style::muted()));
        });
    });
}

/// `m:ss` (or `h:mm:ss`).
pub fn clock(d: std::time::Duration) -> String {
    let s = d.as_secs();
    if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) } else { format!("{}:{:02}", s / 60, s % 60) }
}

pub fn mb(bytes: u64) -> String {
    if bytes >= 1 << 30 { system::gb(bytes) } else { format!("{:.1} MB", bytes as f64 / 1e6) }
}

/// The next thing to do before playing ([`App::next_step`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum NextStep {
    ChooseFolder,
    GetEverything,
    Prepare,
    Play,
}

impl NextStep {
    fn hint(self) -> &'static str {
        match self {
            NextStep::ChooseFolder => "Step 1 of 4: choose the folder of your own copy of the game",
            NextStep::GetEverything => "Step 2 of 4: get what this PC still needs (DLSS, FSR, Direct3D 12)",
            NextStep::Prepare => "Step 3 of 4: build the shaders once (about 25 min, resumable), then press Play",
            NextStep::Play => "Ready: press Play",
        }
    }

    fn button(self) -> &'static str {
        match self {
            NextStep::ChooseFolder => "Choose folder",
            NextStep::GetEverything => "Get everything",
            NextStep::Prepare => "Build shaders",
            NextStep::Play => "Play",
        }
    }

    fn glyph(self) -> Icon {
        match self {
            NextStep::ChooseFolder => Icon::Folder,
            NextStep::GetEverything => Icon::Download,
            NextStep::Prepare => Icon::Spark,
            NextStep::Play => Icon::Play,
        }
    }

    fn color(self) -> Color32 {
        match self {
            NextStep::ChooseFolder | NextStep::GetEverything => style::accent3(),
            NextStep::Prepare => style::accent2(),
            NextStep::Play => style::accent(),
        }
    }
}

fn found_look(f: &Found) -> (&'static str, Color32) {
    match f {
        Found::Present(_) => ("installed", style::GOOD),
        Found::Missing => ("missing", style::WARN),
        Found::NotHere(_) => ("not for this PC", style::accent2()),
    }
}

fn step_look(s: &Step) -> (&'static str, Color32) {
    match s {
        Step::Waiting => ("waiting", style::muted()),
        Step::Skipped(_) => ("not needed", style::accent2()),
        Step::Downloading => ("running", style::accent3()),
        Step::Verifying => ("running", style::accent2()),
        Step::Installing => ("running", style::accent()),
        Step::Done(_) => ("done", style::GOOD),
        Step::Failed(_) => ("failed", style::STOP),
    }
}

/// What a click on the Play page asks for, done once the page is drawn.
enum HomeAction {
    Next(NextStep),
    ChooseCache,
    StopGame,
    Page(Page),
}

impl App {
    pub fn shader_cache_state(&self) -> (String, Color32) {
        let (bytes, files) = self.cache_stats.shaders;
        if !self.cache_stats.measured {
            ("not measured yet".into(), style::muted())
        } else if files == 0 {
            ("not prepared".into(), style::WARN)
        } else {
            (format!("{} in {files} files", system::gb(bytes)), style::GOOD)
        }
    }

    pub fn pipeline_cache_state(&self) -> (String, Color32) {
        if self.config.preset.classic() {
            return ("built while playing (Classic)".into(), style::accent2());
        }
        let (_, cache, _) = self.config.folders_for(self.config.preset);
        let dir = Path::new(cache).join("pipelines");
        let made = std::fs::read_to_string(dir.join("warm-done.txt")).map_or(0, |t| t.lines().count());
        if !dir.join("known-pipelines.bin").is_file() {
            ("needs one game session to record pipelines".into(), style::WARN)
        } else if made == 0 {
            ("recorded, not made ahead yet".into(), style::WARN)
        } else {
            (format!("{made} made ahead"), style::GOOD)
        }
    }

    fn setup_panel(&mut self, ui: &mut egui::Ui, t: f32) {
        let ready = self.setup.as_ref().is_some_and(|s| s.ready());
        let running = self.setup.as_ref().is_some_and(|s| s.running());
        style::card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.set_max_width(ui.available_width() - 250.0);
                    style::overline(ui, "Step 2");
                    style::heading(ui, if ready { "Game prepared" } else { "Prepare the game" });
                    ui.label(
                        RichText::new("Translates the game's shaders into the shader cache and makes the recorded pipelines ahead, from your own copy, then writes a report. The game is not started.")
                            .size(13.0)
                            .color(style::soft()),
                    );
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if running {
                        if style::pill_colored(ui, "Stop", false, style::STOP).clicked()
                            && let Some(s) = &mut self.setup
                        {
                            s.cancel();
                        }
                    } else if style::liquid_button(ui, if self.setup.is_some() { "Run again" } else { "Prepare" }, style::accent3(), Vec2::new(190.0, 54.0), t).clicked() {
                        self.start_setup();
                    }
                });
            });
            if let Some(s) = &self.setup {
                ui.add_space(10.0);
                let f = s.fraction();
                style::bar(ui, Some(f), 8.0, style::accent3(), t);
                let text = if !s.running() {
                    if s.ready() { "Every step done.".to_string() } else { "Every step settled: see those blocked or failed.".to_string() }
                } else {
                    format!("{:.0} % of the steps", f * 100.0)
                };
                ui.label(RichText::new(text).size(12.0).color(style::soft()));
                ui.add_space(6.0);
                for (i, (step, status)) in s.steps.iter().enumerate() {
                    stage_row(ui, i + 1, step.label(), status, None, None, t);
                }
                if let Some(r) = &s.report {
                    ui.label(RichText::new(format!("Report: {}", r.display())).small().color(style::muted()));
                }
            }
        });
    }

    /// "Get everything": what this PC has and needs, and the run when one was started.
    fn install_panel(&mut self, ui: &mut egui::Ui, t: f32) {
        let running = self.install.as_ref().is_some_and(|i| i.running());
        style::card_tinted(ui, style::accent(), |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.set_max_width(ui.available_width() - 250.0);
                    style::overline(ui, "Step 1");
                    style::heading(ui, "Get everything");
                    ui.label(
                        RichText::new("Finds what this PC already has and fetches the rest from its makers' own servers: NVIDIA DLSS, AMD FSR 3 and, for RTX 20 and 30 cards, the MFG Unlocker. Each file is checked before use.")
                            .size(13.0)
                            .color(style::soft()),
                    );
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if running {
                        if style::pill_colored(ui, "Stop", false, style::STOP).clicked()
                            && let Some(i) = &mut self.install
                        {
                            i.cancel();
                        }
                    } else if style::liquid_button(ui, "Get everything", style::accent(), Vec2::new(210.0, 54.0), t).clicked() {
                        self.get_everything();
                    }
                });
            });
            ui.add_space(8.0);
            if let Some(run) = &self.install {
                style::bar(ui, Some(run.fraction()), 8.0, style::accent(), t);
                ui.label(
                    RichText::new(format!("{:.0} % · {}", run.fraction() * 100.0, clock(run.started.elapsed())))
                        .size(12.0)
                        .color(style::soft()),
                );
                ui.add_space(4.0);
                for task in &run.tasks {
                    let c = installer::component(task.id);
                    let (look, color) = step_look(&task.step);
                    ui.horizontal(|ui| {
                        let (r, _) = ui.allocate_exact_size(Vec2::new(30.0, 30.0), Sense::hover());
                        indicator(ui.painter(), r.center(), look, color, task.progress.fraction(), t);
                        ui.vertical(|ui| {
                            ui.label(RichText::new(c.name).font(style::semibold(14.0)).color(Color32::WHITE));
                            let detail = match &task.step {
                                Step::Downloading => {
                                    let done = task.progress.done.load(std::sync::atomic::Ordering::Relaxed);
                                    let total = task.progress.total.load(std::sync::atomic::Ordering::Relaxed);
                                    let mut s = if total > 0 {
                                        format!("{} of {}", mb(done), mb(total))
                                    } else if done > 0 {
                                        format!("{} so far", mb(done))
                                    } else {
                                        format!("from {}", c.source)
                                    };
                                    if let Some(rate) = task.rate.per_second() {
                                        s.push_str(&format!(" · {}/s", mb(rate as u64)));
                                    }
                                    if let Some(eta) = task.rate.eta(done, total) {
                                        s.push_str(&format!(" · {} left", clock(eta)));
                                    }
                                    if let Some(last) = task.log.last() {
                                        s.push_str(&format!(" · {last}"));
                                    }
                                    s
                                }
                                Step::Installing => task.log.last().cloned().unwrap_or_else(|| "installing…".into()),
                                Step::Verifying => "checking the file…".into(),
                                Step::Skipped(w) | Step::Done(w) | Step::Failed(w) => w.clone(),
                                Step::Waiting => c.why.to_string(),
                            };
                            ui.label(RichText::new(detail).size(12.0).color(if look == "failed" { style::STOP } else { style::soft() }));
                            if look == "running" {
                                style::bar(ui, task.progress.fraction(), 4.0, color, t);
                            }
                        });
                    });
                }
            } else {
                for c in installer::COMPONENTS
                    .iter()
                    .filter(|c| self.config.developer || installer::need(c.id, &self.sys) != installer::Need::Developer)
                {
                    let f = installer::detect(c.id, &self.config, &self.sys);
                    let (word, color) = found_look(&f);
                    let detail = match &f {
                        Found::NotHere(w) => w.clone(),
                        _ => format!("{} · {} · {}", installer::need(c.id, &self.sys).label(), c.size, c.source),
                    };
                    style::status_row(ui, c.name, &detail, word, color);
                }
            }
        });
    }

    /// What the player does next, in order: the folder, what the PC needs, the one-time
    /// preparation, then play. The Orb does it; the status lights show them all.
    fn next_step(&self) -> NextStep {
        let blocked = self.deps.iter().any(|c| c.blocks());
        let prepared = self.config.preset.classic() || !self.cache_stats.measured || self.cache_stats.shaders.1 > 0;
        if !self.game.found {
            NextStep::ChooseFolder
        } else if blocked {
            NextStep::GetEverything
        } else if !prepared {
            NextStep::Prepare
        } else {
            NextStep::Play
        }
    }

    /// The Play page: the game and the Orb, the status lights, the preset, what is running,
    /// then playtime, the card and recent activity, and the road to a playable build.
    pub fn page_home(&mut self, ui: &mut egui::Ui, t: f32) {
        if !self.cache_stats.measured {
            self.measure_caches();
        }
        let next = self.next_step();
        let running_game = self.job.as_ref().is_some_and(|j| j.kind == crate::jobs::Kind::Game);
        let working = if running_game { None } else { self.activity_line() };
        // The game's own art from its folder, darkened, behind the words (not twice when it is
        // already the window's backdrop).
        let art = if self.config.look.effective().backdrop == 4 { None } else { self.splash.clone() };
        let mut action: Option<HomeAction> = None;
        let (behind, hero) = style::panel(ui, style::accent(), 28.0, 292.0, egui::Margin::symmetric(34.0, 28.0), |ui| {
            let behind = ui.painter().add(egui::Shape::Noop);
            let inner = ui.max_rect();
            let h = 236.0;
            let d = 172.0;
            let orb = Rect::from_center_size(Pos2::new(inner.right() - d / 2.0 - 8.0, inner.top() + h / 2.0), Vec2::splat(d));
            let words = Rect::from_min_max(inner.min, Pos2::new(orb.left() - 30.0, inner.top() + h));
            ui.allocate_new_ui(egui::UiBuilder::new().max_rect(words), |ui| {
                let tags = if self.game.found {
                    format!("{}  ·  WINDOWS  ·  NONBIGR {}", self.config.preset.label().to_uppercase(), env!("CARGO_PKG_VERSION"))
                } else {
                    "WELCOME".into()
                };
                style::overline(ui, &tags);
                let name = if self.game.found { self.game.name.clone() } else { "Choose your game folder".into() };
                ui.add(egui::Label::new(RichText::new(name).font(style::bold(42.0)).color(Color32::WHITE)).truncate());
                if self.game.found {
                    ui.add(
                        egui::Label::new(
                            RichText::new(format!("Version {}  ·  {}", self.game.version, self.game.publisher))
                                .size(13.5)
                                .color(style::soft()),
                        )
                        .truncate(),
                    );
                }
                ui.add_space(10.0);
                ui.add(egui::Label::new(RichText::new(next.hint()).font(style::semibold(14.0)).color(style::highlight())).wrap());
                // Where the shader cache goes, chosen before a start (it grows to several GB).
                let cache = self.config.folders_for(self.config.preset).1.to_string();
                let free = system::free_space(Path::new(&cache)).map(system::gb).unwrap_or_else(|| "?".into());
                ui.add_space(6.0);
                ui.add(
                    egui::Label::new(
                        RichText::new(format!("Shader cache: {cache}  ·  {free} free on its drive")).size(12.5).color(style::soft()),
                    )
                    .truncate(),
                );
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if style::pill(ui, "Change game folder", false).clicked() {
                        action = Some(HomeAction::Next(NextStep::ChooseFolder));
                    }
                    if style::pill(ui, "Cache folder", false).on_hover_text("Where the shader and pipeline cache goes").clicked() {
                        action = Some(HomeAction::ChooseCache);
                    }
                    if style::pill(ui, "Library", false).clicked() {
                        action = Some(HomeAction::Page(Page::Library));
                    }
                });
            });
            let response = if running_game {
                style::orb(ui, orb, "Stop", Icon::Stop, style::STOP, None, t)
            } else if let Some((what, fraction)) = &working {
                style::orb(ui, orb, "Working", Icon::Spark, style::accent3(), *fraction, t).on_hover_text(what.as_str())
            } else {
                style::orb(ui, orb, next.button(), next.glyph(), next.color(), None, t)
            };
            if response.clicked() {
                action = Some(if running_game {
                    HomeAction::StopGame
                } else if working.is_some() {
                    HomeAction::Page(if self.build_run.as_ref().is_some_and(|b| b.running()) { Page::Builds } else { Page::Home })
                } else {
                    HomeAction::Next(next)
                });
            }
            behind
        });
        if let Some(tex) = art {
            let r = style::round(28.0);
            let cover = style::cover(hero, &tex, r, Color32::from_white_alpha(230));
            let veil = style::rounded_mesh(hero, r, style::alpha(style::bg(), 0.94), style::alpha(style::bg(), 0.35));
            ui.painter().set(behind, egui::Shape::Vec(vec![cover, egui::Shape::mesh(veil)]));
        }
        style::gap(ui);

        // The status lights: everything a start needs, each with its state; a click does what
        // is missing.
        let runtime_ok = crate::deps::is_ours(Path::new(self.config.folders_for(self.config.preset).0));
        let met = self.deps.iter().filter(|c| c.state == State::Ok).count();
        let blocked = self.deps.iter().filter(|c| c.blocks()).count();
        let (shaders, shaders_color) = self.shader_cache_state();
        let (pipelines, pipelines_color) = self.pipeline_cache_state();
        let shaders_built = shaders_color == style::GOOD;
        let setup_running = self.setup.as_ref().is_some_and(|s| s.running());
        let space = if style::compact() { 8.0 } else { 12.0 };
        let w = ((ui.available_width() - 4.0 * space) / 5.0).max(150.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(space, space);
            let game_detail = if self.game.found {
                format!("{}  ·  {} archives  ·  {}", self.game.executable, self.game.archives, system::gb(self.game.bytes))
            } else {
                "No game folder chosen: Settings → Game, or let the scan find it".into()
            };
            let (word, color) = if self.game.found { ("Ready", style::GOOD) } else { ("Choose its folder", style::WARN) };
            if style::light(ui, w, "Game files", word, color, !self.game.found, t).on_hover_text(game_detail).clicked() {
                action = Some(HomeAction::Next(NextStep::ChooseFolder));
            }
            let (word, color) = if runtime_ok { ("Ready", style::GOOD) } else { ("Missing: build it", style::STOP) };
            if style::light(ui, w, "Runtime", word, color, !runtime_ok, t)
                .on_hover_text("VIctory-NVIDIA with NonbigR's changes, inside this launcher")
                .clicked()
            {
                action = Some(HomeAction::Page(Page::Builds));
            }
            let word = if blocked == 0 { format!("{met} of {} met", self.deps.len()) } else { format!("{blocked} missing: get them") };
            if style::light(ui, w, "Requirements", &word, if blocked == 0 { style::GOOD } else { style::WARN }, blocked > 0, t)
                .on_hover_text("DLSS, FSR 3, the Direct3D 12 runtime and what the card needs")
                .clicked()
            {
                action = Some(HomeAction::Next(NextStep::GetEverything));
            }
            let word = if shaders_built {
                "Built"
            } else if shaders_color == style::muted() {
                "Checking"
            } else {
                "Not built"
            };
            let can_build = !shaders_built && !setup_running && self.cache_stats.measured;
            if style::light(ui, w, "Shaders", word, shaders_color, can_build, t)
                .on_hover_text(format!("Translated once from your copy (about 25 minutes, resumable): {shaders}"))
                .clicked()
            {
                action = Some(HomeAction::Next(NextStep::Prepare));
            }
            let word = if pipelines_color == style::GOOD {
                "Made ahead"
            } else if pipelines_color == style::accent2() {
                "While playing"
            } else {
                "Waiting"
            };
            style::light(ui, w, "Pipelines", word, pipelines_color, false, t).on_hover_text(pipelines);
        });
        style::gap(ui);

        style::card(ui, |ui| {
            ui.horizontal(|ui| {
                style::overline(ui, "Preset");
                ui.add_space(8.0);
                let labels: Vec<&str> = Preset::ALL.iter().map(|p| p.label()).collect();
                let chosen = Preset::ALL.iter().position(|p| *p == self.config.preset).unwrap_or(0);
                if let Some(i) = style::segmented(ui, &labels, chosen) {
                    self.config.preset = Preset::ALL[i];
                    self.save_config();
                    self.deps = crate::deps::check(&self.config, &self.sys);
                    self.cache_stats.measured = false;
                    self.caches = None;
                }
            });
            ui.add_space(4.0);
            ui.add(egui::Label::new(RichText::new(self.config.preset.blurb().replace('\n', " ")).size(12.5).color(style::soft())).wrap());
        });
        style::gap(ui);

        match action {
            Some(HomeAction::Next(NextStep::ChooseFolder)) => {
                self.settings_tab = 1;
                self.go(Page::Settings);
            }
            Some(HomeAction::Next(NextStep::GetEverything)) => self.get_everything(),
            Some(HomeAction::Next(NextStep::Prepare)) => {
                if self.setup.as_ref().is_none_or(|s| !s.running()) {
                    self.start_setup();
                }
            }
            Some(HomeAction::Next(NextStep::Play)) => self.play(),
            Some(HomeAction::ChooseCache) => {
                let preset = self.config.preset;
                let now = self.config.folders_for(preset).1.to_string();
                if let Some(dir) = system::pick_folder("Where the shader and pipeline cache goes", &now)
                    && dir != now
                {
                    *self.config.cache_dir_mut(preset) = dir.clone();
                    self.save_config();
                    self.deps = crate::deps::check(&self.config, &self.sys);
                    self.cache_stats.measured = false;
                    self.message = format!(
                        "The shader cache goes to {dir} from the next start. The old folder ({now}) is kept: \
                         move its files there to skip preparing again, or delete it to free its space."
                    );
                }
            }
            Some(HomeAction::StopGame) => {
                if let Some(job) = &mut self.job {
                    job.stop();
                }
            }
            Some(HomeAction::Page(p)) if p != Page::Home => self.go(p),
            _ => {}
        }

        // Runs in progress show their steps.
        if self.install.is_some() {
            self.install_panel(ui, t);
            style::gap(ui);
        }
        if self.setup.is_some() {
            self.setup_panel(ui, t);
            style::gap(ui);
        }

        let played = self.playtime.of(&self.game_key());
        let gpu = self.sys.gpus.iter().max_by_key(|g| g.vram.unwrap_or(0));
        let rt = self.sys.gpus.iter().any(|g| performance::hw_ray_tracing(&g.name));
        let (card_name, card_memory) = gpu.map_or(("No card found".to_string(), String::new()), |g| {
            (g.name.replace("NVIDIA GeForce ", ""), g.vram.map(system::gb).unwrap_or_default())
        });
        let last = played.last.map(ago).map_or("never played".into(), |a| format!("last {a}"));
        ui.columns(2, |cols| {
            let w = cols[0].available_width();
            cols[0].spacing_mut().item_spacing.y = space;
            style::tile(&mut cols[0], w, "Time played", &duration(played.seconds), &last, style::accent2());
            style::tile(&mut cols[0], w, "Graphics", &card_name, &card_memory, style::accent());
            style::tile(
                &mut cols[0],
                w,
                "Ray tracing",
                if rt { "Supported" } else { "Not on this card" },
                "DXR 1.1 on the card",
                if rt { style::GOOD } else { style::muted() },
            );
            style::card(&mut cols[1], |ui| {
                style::heading(ui, "Recent activity");
                if self.activity.is_empty() {
                    ui.label(RichText::new("Nothing yet: what the launcher does is listed here.").color(style::soft()));
                }
                for e in self.activity.iter().take(8) {
                    ui.horizontal(|ui| {
                        let (r, _) = ui.allocate_exact_size(Vec2::new(10.0, 18.0), Sense::hover());
                        ui.painter().circle_filled(r.center(), 3.0, style::accent());
                        ui.add(egui::Label::new(RichText::new(&e.text).size(13.0).color(Color32::WHITE)).truncate());
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(RichText::new(ago(e.when)).size(11.5).color(style::muted()))
                        });
                    });
                }
            });
        });
        style::gap(ui);
        self.progress_panel(ui, t);
    }

    /// The road to a playable build: the whole as a ring and a bar, then the areas.
    fn progress_panel(&mut self, ui: &mut egui::Ui, t: f32) {
        let Some(p) = crate::progress::Progress::load() else { return };
        let whole = p.overall();
        let show_all = self.show_all_progress;
        let mut toggle = false;
        style::card_tinted(ui, style::accent2(), |ui| {
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(Vec2::splat(112.0), Sense::hover());
                let painter = ui.painter();
                style::radial(painter, r.center(), 66.0, style::alpha(style::accent(), 0.16));
                style::ring(painter, r.center(), 46.0, 8.0, Some(whole / 100.0), style::accent(), t);
                painter.text(
                    r.center() - Vec2::new(0.0, 5.0),
                    Align2::CENTER_CENTER,
                    format!("{whole:.0}%"),
                    style::bold(26.0),
                    Color32::WHITE,
                );
                painter.text(r.center() + Vec2::new(0.0, 18.0), Align2::CENTER_CENTER, "playable", style::regular(10.5), style::muted());
                ui.add_space(14.0);
                ui.vertical(|ui| {
                    style::overline(ui, &format!("Updated {}", p.updated));
                    style::heading(ui, &p.title);
                    style::bar(ui, Some(whole / 100.0), 12.0, style::accent(), t);
                    ui.label(RichText::new(format!("{whole:.1} % of the way. ") + &p.rule).size(12.0).color(style::soft()));
                });
            });
            ui.add_space(8.0);
            let areas = p.by_weight();
            let n = if show_all { areas.len() } else { 6.min(areas.len()) };
            for a in areas.iter().take(n) {
                let pc = a.percent();
                let color = if pc >= 99.5 {
                    style::GOOD
                } else if pc >= 60.0 {
                    style::accent2()
                } else if pc >= 40.0 {
                    style::WARN
                } else {
                    style::STOP
                };
                ui.horizontal(|ui| {
                    ui.label(RichText::new(&a.name).font(style::semibold(13.0)).color(Color32::WHITE));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        // Never rounded up to 100: 99.996 shows as 99.99.
                        let shown =
                            if (99.0..100.0).contains(&pc) { format!("{:.2}", (pc * 100.0).floor() / 100.0) } else { format!("{pc:.0}") };
                        ui.label(
                            RichText::new(format!("{shown} %  ·  weight {:.0}  ·  {}", a.weight, a.note())).size(12.0).color(style::soft()),
                        );
                    });
                });
                style::bar(ui, Some(pc / 100.0), 6.0, color, t);
                ui.add(egui::Label::new(RichText::new(&a.evidence).size(11.5).color(style::muted())).wrap());
                ui.add_space(4.0);
            }
            if style::pill(ui, if show_all { "Show the heaviest six" } else { "Show every area" }, false).clicked() {
                toggle = true;
            }
        });
        if toggle {
            self.show_all_progress = !self.show_all_progress;
        }
    }

    pub fn page_library(&mut self, ui: &mut egui::Ui, t: f32) {
        if !self.cache_stats.measured {
            self.measure_caches();
        }
        style::card(ui, |ui| {
            if !self.game.found {
                style::heading(ui, "No game yet");
                ui.label(RichText::new("Choose its folder under Settings, or scan this PC.").color(style::soft()));
                if style::pill(ui, "Scan this PC", false).clicked() {
                    self.start_scan();
                }
                return;
            }
            ui.horizontal(|ui| {
                let side = 180.0;
                match &self.logo {
                    Some(tex) => {
                        ui.add(egui::Image::new(tex).fit_to_exact_size(Vec2::splat(side)).rounding(Rounding::same(style::round(22.0))));
                    }
                    None => {
                        let (r, _) = ui.allocate_exact_size(Vec2::splat(side), Sense::hover());
                        style::mark(ui.painter(), r.center(), side * 0.35);
                    }
                }
                ui.add_space(18.0);
                ui.vertical(|ui| {
                    ui.label(RichText::new(&self.game.name).font(style::bold(26.0)).color(Color32::WHITE));
                    ui.label(RichText::new(&self.game.publisher).color(style::soft()));
                    ui.add_space(8.0);
                    let played = self.playtime.of(&self.game_key());
                    egui::Grid::new("lib").num_columns(2).spacing([26.0, 7.0]).show(ui, |ui| {
                        label_value(ui, "Location", &self.game.dir.display().to_string());
                        label_value(ui, "Version", &self.game.version);
                        label_value(ui, "Size", &format!("{} in {} archives", system::gb(self.game.bytes), self.game.archives));
                        label_value(ui, "Time played", &format!("{} over {} sessions", duration(played.seconds), played.sessions));
                        label_value(ui, "Last played", &played.last.map(ago).unwrap_or_else(|| "never".into()));
                    });
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if style::pill(ui, "Play", true).clicked() {
                            self.play();
                        }
                        if style::pill(ui, "Prepare", false).clicked() {
                            self.start_setup();
                        }
                    });
                });
            });
        });
        style::gap(ui);
        style::card(ui, |ui| {
            style::heading(ui, "Installed runtimes");
            let mut runtimes: Vec<(String, std::path::PathBuf)> = Vec::new();
            for (label, p) in [("Current", &self.config.runtime_exe), ("Classic", &self.config.classic_exe)] {
                if !p.is_empty() && Path::new(p).is_file() {
                    runtimes.push((label.into(), p.into()));
                }
            }
            if let Ok(dir) = std::fs::read_dir(crate::config::app_dir().join("runtimes")) {
                for e in dir.flatten() {
                    if !runtimes.iter().any(|(_, p)| p == &e.path()) {
                        runtimes.push(("Built".into(), e.path()));
                    }
                }
            }
            if runtimes.is_empty() {
                ui.label(
                    RichText::new("None found: NonbigR.exe unpacks its own on start; the Build Manager makes more.").color(style::soft()),
                );
            }
            let mut choose = None;
            for (label, path) in &runtimes {
                let ours = crate::deps::is_ours(path);
                let size = std::fs::metadata(path).map_or(0, |m| m.len());
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.set_max_width(ui.available_width() - 260.0);
                        ui.label(RichText::new(format!("{label} runtime")).font(style::semibold(14.0)).color(Color32::WHITE));
                        ui.label(RichText::new(format!("{} · {}", path.display(), mb(size))).size(12.0).color(style::soft()));
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let current = path.display().to_string() == self.config.runtime_exe;
                        if !current && *label != "Classic" && ours && style::pill(ui, "Use this one", false).clicked() {
                            choose = Some(path.display().to_string());
                        }
                        style::chip(ui, if ours { "NonbigR" } else { "not NonbigR's" }, if ours { style::GOOD } else { style::STOP });
                        if current {
                            style::chip(ui, "in use", style::accent());
                        }
                    });
                });
                ui.add_space(4.0);
            }
            if let Some(c) = choose {
                self.config.runtime_exe = c;
                self.save_config();
                self.deps = crate::deps::check(&self.config, &self.sys);
            }
        });
        style::gap(ui);
        style::card(ui, |ui| {
            style::heading(ui, "Storage");
            let s = &self.cache_stats;
            if !s.measured {
                ui.horizontal(|ui| {
                    ui.add(egui::Spinner::new().color(style::accent()));
                    ui.label(RichText::new("Measuring…").color(style::soft()));
                });
                return;
            }
            let rows = [
                ("Shader cache", s.shaders, style::accent()),
                ("Pipeline cache", s.pipelines, style::accent3()),
                ("Runtimes", s.runtimes, style::accent2()),
                ("Downloads and updates", s.downloads, style::warm()),
                ("Logs", s.logs, style::muted()),
            ];
            let most = rows.iter().map(|r| r.1.0).max().unwrap_or(1).max(1);
            for (label, (bytes, files), color) in rows {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(label).font(style::semibold(13.0)).color(Color32::WHITE));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(RichText::new(format!("{} · {files} files", mb(bytes))).size(12.0).color(style::soft()))
                    });
                });
                style::bar(ui, Some(bytes as f32 / most as f32), 6.0, color, t);
                ui.add_space(4.0);
            }
            if let Some(free) = system::free_space(&crate::config::app_dir()) {
                ui.label(
                    RichText::new(format!("{} free on the drive of NonbigR's folder.", system::gb(free))).size(12.0).color(style::muted()),
                );
            }
            if style::pill(ui, "Measure again", false).clicked() {
                self.cache_stats.measured = false;
                self.measure_caches();
            }
        });
        ui.add_space(8.0);
        ui.label(
            RichText::new("What is shown about a game is read from its own folder on this PC; NonbigR carries nothing of it.")
                .small()
                .color(style::muted()),
        );
    }
}
