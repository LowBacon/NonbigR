//! Settings, in sections: the look (theme, colours, layout, motion, memory), the game and its
//! graphics, downloads and dependencies, updates, folders, and the advanced rest (logging, the
//! network policy, reset and repair).

use eframe::egui::{self, Align, Color32, Layout, RichText};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::installer::{self, Id};
use crate::theme::{self, Look};
use crate::{App, style};

const SECTIONS: [&str; 6] = ["Appearance", "Game & graphics", "Downloads", "Updates", "Folders", "Advanced"];

/// A change made while a slider or colour was held: saved once the pointer lets go, not on
/// every frame of the drag.
static UNSAVED: AtomicBool = AtomicBool::new(false);

/// A setting: its name and help on the left, its control on the right (`room` wide).
fn row_with(ui: &mut egui::Ui, label: &str, help: &str, room: f32, right: impl FnOnce(&mut egui::Ui)) {
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.set_max_width((ui.available_width() - room).max(200.0));
            ui.label(RichText::new(label).font(style::semibold(14.0)).color(Color32::WHITE));
            ui.label(RichText::new(help).size(12.5).color(style::soft()));
        });
        ui.with_layout(Layout::right_to_left(Align::Center), right);
    });
    ui.add_space(8.0);
}

/// `row_with` around a segmented control.
fn choice(ui: &mut egui::Ui, label: &str, help: &str, options: &[&str], value: &mut u8) -> bool {
    let mut changed = false;
    row_with(ui, label, help, 460.0, |ui| {
        if let Some(i) = style::segmented(ui, options, usize::from(*value).min(options.len() - 1)) {
            *value = i as u8;
            changed = true;
        }
    });
    changed
}

fn note(ui: &mut egui::Ui, text: &str) {
    ui.label(RichText::new(text).size(12.5).color(style::soft()));
}

/// What a page section changed: the settings (to save) and the game folder or art (to read again).
#[derive(Default)]
struct Changes {
    settings: bool,
    folders: bool,
    art: bool,
}

impl App {
    pub fn page_settings(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, _t: f32) {
        if let Some(i) = style::segmented(ui, &SECTIONS, usize::from(self.settings_tab).min(SECTIONS.len() - 1)) {
            self.settings_tab = i as u8;
        }
        style::gap(ui);
        let mut c = Changes::default();
        match self.settings_tab {
            0 => self.appearance(ui, &mut c),
            1 => self.game_and_graphics(ui, &mut c),
            2 => self.downloads(ui, &mut c),
            3 => self.updates(ui, &mut c),
            4 => self.folders(ui, &mut c),
            _ => self.advanced(ui, &mut c),
        }
        let holding = ctx.input(|i| i.pointer.any_down());
        if c.settings && holding {
            UNSAVED.store(true, Ordering::Relaxed);
        } else if c.settings || (!holding && UNSAVED.swap(false, Ordering::Relaxed)) {
            self.save_config();
            self.deps = crate::deps::check(&self.config, &self.sys);
        }
        if c.folders {
            self.refresh(ctx);
        } else if c.art {
            self.load_art(ctx);
        }
    }

    fn appearance(&mut self, ui: &mut egui::Ui, c: &mut Changes) {
        let own = self.sample().own_ram;
        let look = &mut self.config.look;
        let before = look.clone();
        style::card(ui, |ui| {
            style::heading(ui, "Theme");
            note(ui, "Every colour of the launcher follows the theme. Custom takes three colours of your own.");
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(10.0, 10.0);
                for th in &theme::THEMES {
                    let p = th.palette;
                    if style::swatch(ui, th.name, [p.accent, p.accent2, p.accent3], p.bg, look.theme == th.key).clicked() {
                        look.theme = th.key.into();
                    }
                }
                let mine = look.custom.map(|[r, g, b]| Color32::from_rgb(r, g, b));
                let custom = !theme::THEMES.iter().any(|t| t.key == look.theme);
                if style::swatch(ui, "Custom", mine, theme::derived(mine).bg, custom).clicked() {
                    look.theme = "custom".into();
                }
            });
            ui.add_space(8.0);
            if !theme::THEMES.iter().any(|t| t.key == look.theme) {
                ui.horizontal(|ui| {
                    for (i, name) in ["Buttons", "Glow", "Second glow"].into_iter().enumerate() {
                        ui.label(RichText::new(name).size(12.5).color(style::soft()));
                        let _ = ui.color_edit_button_srgb(&mut look.custom[i]);
                        ui.add_space(12.0);
                    }
                });
                ui.add_space(8.0);
            }
            style::toggle_row(
                ui,
                "Drifting colours",
                "The theme's colours turn slowly round the colour wheel (needs animations).",
                &mut look.drift,
            );
            style::toggle_row(ui, "Brighter text", "Lighter secondary text, easier to read.", &mut look.contrast);
        });
        style::gap(ui);
        style::card(ui, |ui| {
            style::heading(ui, "Layout");
            if look.lite {
                ui.label(
                    RichText::new("Lite mode is on: it uses the solid background and solid cards.").size(12.5).color(style::highlight()),
                );
                ui.add_space(6.0);
            }
            choice(
                ui,
                "Navigation",
                "Where the pages are: a rail on the left, tabs along the top, or a floating dock at the bottom.",
                &["Side rail", "Top tabs", "Dock"],
                &mut look.nav,
            );
            choice(
                ui,
                "Background",
                "Behind every page. Game art uses your copy's own key art.",
                &["Aurora", "Neon grid", "Gradient", "Solid", "Game art"],
                &mut look.backdrop,
            );
            choice(ui, "Cards", "How panels are drawn.", &["Glass", "Solid", "Outline", "Neon"], &mut look.cards);
            let mut face = u8::from(!look.slanted);
            if choice(ui, "Headings", "The slanted NonbigR face, or upright Poppins.", &["Slanted", "Upright"], &mut face) {
                look.slanted = face == 0;
            }
            let mut dense = u8::from(look.compact);
            if choice(ui, "Density", "Compact puts less room around and between things.", &["Roomy", "Compact"], &mut dense) {
                look.compact = dense == 1;
            }
            row_with(ui, "Roundness", "The corners of cards and buttons, square to very round.", 300.0, |ui| {
                ui.add(egui::Slider::new(&mut look.roundness, 0.0..=28.0).suffix(" px").step_by(1.0));
            });
            row_with(ui, "Size", "The whole interface, smaller or larger.", 300.0, |ui| {
                let mut pct = (look.scale * 100.0).round();
                if ui.add(egui::Slider::new(&mut pct, 80.0..=150.0).suffix(" %").step_by(5.0)).changed() {
                    look.scale = pct / 100.0;
                }
            });
            row_with(ui, "Art shade", "How dark the game's art is under the words.", 300.0, |ui| {
                let mut pct = (look.dim * 100.0).round();
                if ui.add(egui::Slider::new(&mut pct, 0.0..=90.0).suffix(" %").step_by(5.0)).changed() {
                    look.dim = pct / 100.0;
                }
            });
        });
        style::gap(ui);
        style::card(ui, |ui| {
            style::heading(ui, "Motion and light");
            if style::toggle_row(
                ui,
                "Animations",
                "Moving backgrounds and hover motion. Off, the launcher redraws far less often.",
                &mut self.config.animations,
            ) {
                c.settings = true;
            }
            style::toggle_row(ui, "Pointer light", "A soft glow follows the pointer.", &mut look.cursor_light);
            style::toggle_row(ui, "Live meters", "Processor, card and memory meters in the status bar.", &mut look.meters);
        });
        style::gap(ui);
        style::card(ui, |ui| {
            style::heading(ui, "Memory");
            let now = own.map_or_else(|| "not measured yet".to_string(), |b| format!("{:.0} MB", b as f64 / 1048576.0));
            ui.horizontal(|ui| {
                ui.label(RichText::new("The launcher itself uses").size(13.0).color(style::soft()));
                style::chip(ui, &now, style::accent2());
                if style::pill(ui, "Free memory now", false).clicked() {
                    crate::system::trim_memory();
                }
            });
            ui.add_space(8.0);
            if style::toggle_row(
                ui,
                "Lite mode",
                "The lightest launcher: no art kept in memory, no motion, a plain background, few redraws.",
                &mut look.lite,
            ) {
                c.art = true;
            }
            if choice(
                ui,
                "When the game starts",
                "Minimize or close the launcher so it takes no room while you play.",
                &["Keep open", "Minimize", "Close"],
                &mut self.config.after_play,
            ) {
                c.settings = true;
            }
            note(
                ui,
                "Task Manager lists the game under the launcher that started it, so the group's memory is mostly the game's. The number above is the launcher alone.",
            );
        });
        style::gap(ui);
        ui.horizontal(|ui| {
            if style::pill(ui, "Reset the look", false).clicked() {
                *look = Look::default();
            }
        });
        if *look != before {
            c.settings = true;
            c.art |= look.lite != before.lite;
        }
    }

    fn game_and_graphics(&mut self, ui: &mut egui::Ui, c: &mut Changes) {
        style::card(ui, |ui| {
            style::heading(ui, "Game");
            note(ui, "The folder of your own copy (with game_scarlett_master.exe and MicrosoftGame.Config)");
            if style::path_field(ui, &mut self.config.game_dir) {
                c.settings = true;
                c.folders = true;
            }
            ui.horizontal(|ui| {
                if self.scanning.is_some() {
                    ui.add(egui::Spinner::new().color(style::accent()));
                    ui.label(RichText::new(format!("Scanning… {} folders", self.scan_seen.load(Ordering::Relaxed))).color(style::soft()));
                } else if style::pill(ui, "Scan this PC", false).clicked() {
                    self.start_scan();
                }
            });
        });
        style::gap(ui);
        style::card(ui, |ui| {
            style::heading(ui, "Graphics");
            let cfg = &mut self.config;
            let mut memory = match cfg.memory {
                2 => 0,
                1 => 1,
                _ => 2,
            };
            if choice(
                ui,
                "Memory",
                "Auto fills the card with textures up to nine tenths of its memory. Balanced and Low cap that: less memory, more textures arriving late.",
                &["Low", "Balanced", "Auto"],
                &mut memory,
            ) {
                cfg.memory = 2 - memory;
                c.settings = true;
            }
            let mut cap = match cfg.fps_cap {
                30 => 0,
                60 => 1,
                _ => 2,
            };
            if choice(
                ui,
                "Frame cap",
                "A cap lets the processor and card rest between frames, and steadies the pacing.",
                &["30", "60", "Game's own"],
                &mut cap,
            ) {
                cfg.fps_cap = [30, 60, 0][usize::from(cap)];
                c.settings = true;
            }
            c.settings |= choice(
                ui,
                "Controls",
                "What the game reads and shows prompts for. Controller is best: keyboard and mouse support is not finished.",
                &["Controller", "Keyboard & mouse", "Auto"],
                &mut cfg.controls,
            );
            c.settings |= style::toggle_row(
                ui,
                "NVIDIA DLSS",
                "Upscaling through NVIDIA Streamline, from the folder set under Folders (Series X presets).",
                &mut cfg.dlss,
            );
            c.settings |= style::toggle_row(
                ui,
                "Draw every character effect",
                "Characters with blood decals, spatter or fire use programs too big for Direct3D 12 as they are; they are fitted to the pixel program they draw with. On: they draw. Takes effect after Prepare.",
                &mut cfg.mesh_link,
            );
            c.settings |= style::toggle_row(
                ui,
                "Estimated light",
                "Lights rooms and shaded sides where the game's ray tracing is off.",
                &mut cfg.ambient,
            );
            c.settings |=
                style::toggle_row(ui, "In-place memory (Classic)", "Opens the game's memory to the card directly.", &mut cfg.inplace);
            c.settings |=
                style::toggle_row(ui, "Wide hashing (Classic)", "Hashes copies on the card 64 threads a piece.", &mut cfg.hash_wide);
            row_with(ui, "Sound delay", "Holds speech back to meet the mouths at low frame rates (0: off).", 300.0, |ui| {
                c.settings |= ui.add(egui::Slider::new(&mut cfg.audio_delay_ms, 0..=600).suffix(" ms")).changed();
            });
        });
    }

    fn downloads(&mut self, ui: &mut egui::Ui, c: &mut Changes) {
        let mut get = None;
        style::card(ui, |ui| {
            style::heading(ui, "Downloads and dependencies");
            note(
                ui,
                "Nothing is fetched until you press a button. Each component comes from its makers' own server and is checked before use.",
            );
            ui.add_space(6.0);
            for (id, label) in [(Id::Dlss, "Get NVIDIA DLSS"), (Id::Fsr, "Get AMD FSR 3"), (Id::Mfg, "Get MFG Unlocker (mod)")] {
                let comp = installer::component(id);
                let found = installer::detect(id, &self.config, &self.sys);
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.set_max_width((ui.available_width() - 340.0).max(200.0));
                        ui.label(RichText::new(comp.name).font(style::semibold(14.0)).color(Color32::WHITE));
                        ui.label(RichText::new(format!("{} · {}", comp.why, comp.size)).size(12.0).color(style::soft()));
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if style::pill(ui, label, false).clicked() {
                            get = Some(id);
                        }
                        let (w, col) = match found {
                            installer::Found::Present(_) => ("installed", style::GOOD),
                            installer::Found::Missing => ("missing", style::WARN),
                            installer::Found::NotHere(_) => ("not for this PC", style::accent2()),
                        };
                        style::chip(ui, w, col);
                    });
                });
                ui.add_space(6.0);
            }
            c.settings |= style::toggle_row(
                ui,
                "Developer tools",
                "Get everything also installs Rust and Visual Studio Build Tools (C++), to build the runtime yourself. About 4-6 GB.",
                &mut self.config.developer,
            );
        });
        if let Some(id) = get {
            self.get_one(id);
            self.go(crate::Page::Home);
        }
    }

    fn updates(&mut self, ui: &mut egui::Ui, c: &mut Changes) {
        style::card(ui, |ui| {
            style::heading(ui, "Updates");
            c.settings |= style::toggle_row(
                ui,
                "Check for updates at start",
                "Asks api.github.com for NonbigR's latest release. Only the request itself is sent: no data about you or this PC.",
                &mut self.config.check_updates,
            );
            ui.horizontal_wrapped(|ui| {
                if !self.update.busy() && style::pill(ui, "Check now", false).clicked() {
                    self.update = crate::update::check();
                    self.update_hidden = false;
                }
                if !self.config.skipped_version.is_empty()
                    && style::pill(ui, &format!("Stop skipping {}", self.config.skipped_version), false).clicked()
                {
                    self.config.skipped_version.clear();
                    c.settings = true;
                }
                // Backups of earlier launchers, kept by updates.
                let backups: Vec<_> = std::fs::read_dir(crate::update::updates_dir())
                    .map(|d| d.flatten().map(|e| e.path()).filter(|p| p.to_string_lossy().ends_with("-backup.exe")).collect())
                    .unwrap_or_default();
                for b in backups.iter().take(2) {
                    let name =
                        b.file_name().map(|n| n.to_string_lossy().replace("-backup.exe", "").replace("NonbigR-", "")).unwrap_or_default();
                    if style::pill(ui, &format!("Roll back to {name}"), false).clicked() {
                        self.message = match std::env::current_exe().map_err(|e| e.to_string()).and_then(|cur| {
                            let keep = crate::update::updates_dir().join(format!("NonbigR-{}-replaced.exe", env!("CARGO_PKG_VERSION")));
                            crate::update::swap_in(&cur, b, &keep)
                        }) {
                            Ok(()) => format!("Launcher {name} is back: it starts on the next start."),
                            Err(e) => format!("Roll back failed: {e}"),
                        };
                    }
                }
            });
        });
    }

    fn folders(&mut self, ui: &mut egui::Ui, c: &mut Changes) {
        style::card(ui, |ui| {
            style::heading(ui, "Runtimes and folders");
            note(
                ui,
                "The shader and pipeline cache grows to several GB: put it on a drive with room (Browse...). \
                 A new cache folder starts empty, so the next start prepares the shaders again; files moved \
                 there from the old folder are used as they are.",
            );
            ui.add_space(4.0);
            // (label, value, whether it is a folder: the runtimes are files)
            for (label, value, folder) in [
                ("Runtime (NonbigR-Runtime.exe)", &mut self.config.runtime_exe, false),
                ("Classic runtime (optional)", &mut self.config.classic_exe, false),
                ("Shader and pipeline cache", &mut self.config.cache_dir, true),
                ("Saves and settings", &mut self.config.data_dir, true),
                ("Classic cache", &mut self.config.classic_cache_dir, true),
                ("Classic saves", &mut self.config.classic_data_dir, true),
                ("Logs", &mut self.config.logs_dir, true),
                ("AMD FidelityFX DLLs (FSR 3.1)", &mut self.config.ffx_dir, true),
                ("NVIDIA Streamline (DLSS)", &mut self.config.streamline_dir, true),
                ("Runtime source (for the Build Manager)", &mut self.config.source_dir, true),
            ] {
                note(ui, label);
                let changed = if folder { style::folder_field(ui, value, label) } else { style::path_field(ui, value) };
                if changed {
                    c.settings = true;
                    c.folders = true;
                }
            }
        });
    }

    fn advanced(&mut self, ui: &mut egui::Ui, c: &mut Changes) {
        style::card(ui, |ui| {
            style::heading(ui, "Logging");
            let levels = ["debug", "info", "warn"];
            let mut level = levels.iter().position(|l| *l == self.config.log_level).unwrap_or(1) as u8;
            if choice(ui, "Runtime log", "How much the runtime writes to its log.", &levels, &mut level) {
                self.config.log_level = levels[usize::from(level)].into();
                c.settings = true;
            }
        });
        style::gap(ui);
        style::card(ui, |ui| {
            style::heading(ui, "Network");
            for line in crate::offline::POLICY {
                ui.label(RichText::new(format!("•  {line}")).size(13.0).color(style::soft()));
            }
        });
        style::gap(ui);
        style::card(ui, |ui| {
            style::heading(ui, "Reset and repair");
            ui.horizontal_wrapped(|ui| {
                if style::pill(ui, "Prepare the game again", false).clicked() {
                    self.start_setup();
                }
                if style::pill(ui, "Reset preferences (keeps folders and look)", false).clicked() {
                    let keep = self.config.clone();
                    self.config = crate::config::Config {
                        game_dir: keep.game_dir,
                        runtime_exe: keep.runtime_exe,
                        classic_exe: keep.classic_exe,
                        classic_cache_dir: keep.classic_cache_dir,
                        classic_data_dir: keep.classic_data_dir,
                        source_dir: keep.source_dir,
                        cache_dir: keep.cache_dir,
                        data_dir: keep.data_dir,
                        logs_dir: keep.logs_dir,
                        ffx_dir: keep.ffx_dir,
                        streamline_dir: keep.streamline_dir,
                        shader_total: keep.shader_total,
                        last_build_units: keep.last_build_units,
                        look: keep.look,
                        ..crate::config::Config::default()
                    };
                    c.settings = true;
                }
                let clear = if self.confirm_clear { "Click again: delete the shader cache" } else { "Clear the shader cache" };
                if style::pill_colored(ui, clear, self.confirm_clear, style::STOP).clicked() {
                    if self.confirm_clear {
                        let (_, cache, _) = self.config.folders_for(self.config.preset);
                        let shaders = Path::new(cache).join("shaders");
                        self.message = match std::fs::remove_dir_all(&shaders) {
                            Ok(()) => "Shader cache cleared: prepare the game again before playing.".into(),
                            Err(e) => format!("Could not clear the shader cache: {e}"),
                        };
                        self.cache_stats.measured = false;
                        self.confirm_clear = false;
                    } else {
                        self.confirm_clear = true;
                    }
                }
                // The launcher's job logs (each kind already kept to its newest few); a job that is
                // running keeps its log.
                let logs = if self.confirm_logs { "Click again: delete the launcher's logs" } else { "Delete old logs" };
                if style::pill_colored(ui, logs, self.confirm_logs, style::STOP).clicked() {
                    if self.confirm_logs {
                        let running = self.job.as_ref().and_then(|j| j.log.file_name()).map(|n| n.to_string_lossy().into_owned());
                        let kinds: Vec<String> = crate::jobs::Kind::ALL.iter().map(|k| k.label().replace(' ', "-")).collect();
                        let gone = crate::store::keep_newest(
                            Path::new(&self.config.logs_dir),
                            |n| running.as_deref() != Some(n) && kinds.iter().any(|k| crate::store::is_job_log(n, k)),
                            0,
                        );
                        self.message = format!("{gone} old log{} deleted.", if gone == 1 { "" } else { "s" });
                        self.cache_stats.measured = false;
                        self.confirm_logs = false;
                    } else {
                        self.confirm_logs = true;
                    }
                }
                if style::pill(ui, "Delete downloaded updates", false).clicked() {
                    let gone = crate::update::clear_downloads(&crate::update::updates_dir());
                    self.message = format!(
                        "{gone} downloaded file{} deleted; the backups of earlier launchers are kept.",
                        if gone == 1 { "" } else { "s" }
                    );
                    self.cache_stats.measured = false;
                }
            });
        });
    }
}
