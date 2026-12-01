//! Settings: the game, graphics, runtimes and folders, downloads and dependencies, updates,
//! builds, logging and appearance, the network policy, and reset.

use eframe::egui::{self, Align, Color32, Layout, RichText};
use std::path::Path;

use crate::installer::{self, Id};
use crate::{App, style};

fn row_with(ui: &mut egui::Ui, label: &str, help: &str, right: impl FnOnce(&mut egui::Ui)) {
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.set_max_width(ui.available_width() - 340.0);
            ui.label(RichText::new(label).font(style::semibold(14.0)).color(Color32::WHITE));
            ui.label(RichText::new(help).size(12.5).color(style::SOFT));
        });
        ui.with_layout(Layout::right_to_left(Align::Center), right);
    });
    ui.add_space(8.0);
}

impl App {
    pub fn page_settings(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, _t: f32) {
        let mut changed = false;
        let mut refresh = false;
        style::card(ui, |ui| {
            style::heading(ui, "Game");
            ui.label(RichText::new("The folder of your own copy (with game_scarlett_master.exe and MicrosoftGame.Config)").size(12.5).color(style::SOFT));
            if style::path_field(ui, &mut self.config.game_dir) {
                changed = true;
                refresh = true;
            }
            ui.horizontal(|ui| {
                if self.scanning.is_some() {
                    ui.add(egui::Spinner::new().color(style::PINK));
                    ui.label(RichText::new(format!("Scanning… {} folders", self.scan_seen.load(std::sync::atomic::Ordering::Relaxed))).color(style::SOFT));
                } else if style::pill(ui, "Scan this PC", false).clicked() {
                    self.start_scan();
                }
            });
        });
        ui.add_space(14.0);
        style::card(ui, |ui| {
            style::heading(ui, "Graphics");
            row_with(ui, "Memory", "Auto fills the card with textures up to nine tenths of its memory. Balanced and Low cap that: less memory, more textures arriving late.", |ui| {
                for (level, name) in [(2u8, "Low"), (1, "Balanced"), (0, "Auto")] {
                    if style::pill(ui, name, self.config.memory == level).clicked() {
                        self.config.memory = level;
                        changed = true;
                    }
                }
            });
            row_with(ui, "Frame cap", "A cap lets the processor and card rest between frames, and steadies the pacing.", |ui| {
                for (fps, name) in [(60u32, "60"), (30, "30"), (0, "Game's own")] {
                    if style::pill(ui, name, self.config.fps_cap == fps).clicked() {
                        self.config.fps_cap = fps;
                        changed = true;
                    }
                }
            });
            row_with(ui, "Controls", "What the game reads and shows prompts for. Controller is best: keyboard and mouse support is not finished.", |ui| {
                if let Some(i) = style::segmented(ui, &["Controller", "Keyboard & mouse", "Auto"], usize::from(self.config.controls.min(2))) {
                    self.config.controls = i as u8;
                    changed = true;
                }
            });
            changed |= style::toggle_row(ui, "NVIDIA DLSS", "Upscaling through NVIDIA Streamline, from the folder set below (Series X presets).", &mut self.config.dlss);
            changed |= style::toggle_row(
                ui,
                "Draw every character effect",
                "Characters with blood decals, spatter or fire use programs too big for Direct3D 12 as they are; they are fitted to the pixel program they draw with. On: they draw. Takes effect after Prepare.",
                &mut self.config.mesh_link,
            );
            changed |= style::toggle_row(ui, "Estimated light", "Lights rooms and shaded sides where the game's ray tracing is off.", &mut self.config.ambient);
            changed |= style::toggle_row(ui, "In-place memory (Classic)", "Opens the game's memory to the card directly.", &mut self.config.inplace);
            changed |= style::toggle_row(ui, "Wide hashing (Classic)", "Hashes copies on the card 64 threads a piece.", &mut self.config.hash_wide);
            row_with(ui, "Sound delay", "Holds speech back to meet the mouths at low frame rates (0: off).", |ui| {
                changed |= ui.add(egui::Slider::new(&mut self.config.audio_delay_ms, 0..=600).suffix(" ms")).changed();
            });
        });
        ui.add_space(14.0);
        style::card(ui, |ui| {
            style::heading(ui, "Downloads and dependencies");
            ui.label(
                RichText::new("Nothing is fetched until you press a button. Each component comes from its makers' own server and is checked before use.")
                    .size(12.5)
                    .color(style::SOFT),
            );
            ui.add_space(6.0);
            for (id, label) in [(Id::Dlss, "Get NVIDIA DLSS"), (Id::Fsr, "Get AMD FSR 3"), (Id::Mfg, "Get MFG Unlocker (mod)")] {
                let c = installer::component(id);
                let f = installer::detect(id, &self.config, &self.sys);
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.set_max_width(ui.available_width() - 340.0);
                        ui.label(RichText::new(c.name).font(style::semibold(14.0)).color(Color32::WHITE));
                        ui.label(RichText::new(format!("{} · {}", c.why, c.size)).size(12.0).color(style::SOFT));
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if style::pill(ui, label, false).clicked() {
                            self.get_one(id);
                            self.page = crate::Page::Home;
                        }
                        let (w, col) = match f {
                            installer::Found::Present(_) => ("installed", style::GOOD),
                            installer::Found::Missing => ("missing", style::WARN),
                            installer::Found::NotHere(_) => ("not for this PC", style::CYAN),
                        };
                        style::chip(ui, w, col);
                    });
                });
                ui.add_space(6.0);
            }
            changed |= style::toggle_row(
                ui,
                "Developer tools",
                "Get everything also installs Rust and Visual Studio Build Tools (C++), to build the runtime yourself. About 4-6 GB.",
                &mut self.config.developer,
            );
        });
        ui.add_space(14.0);
        style::card(ui, |ui| {
            style::heading(ui, "Updates");
            changed |= style::toggle_row(
                ui,
                "Check for updates at start",
                "Asks api.github.com for NonbigR's latest release. Only the request itself is sent: no data about you or this PC.",
                &mut self.config.check_updates,
            );
            ui.horizontal(|ui| {
                if !self.update.busy() && style::pill(ui, "Check now", false).clicked() {
                    self.update = crate::update::check();
                    self.update_hidden = false;
                }
                if !self.config.skipped_version.is_empty() && style::pill(ui, &format!("Stop skipping {}", self.config.skipped_version), false).clicked() {
                    self.config.skipped_version.clear();
                    changed = true;
                }
                // Backups of earlier launchers, kept by updates.
                let backups: Vec<_> = std::fs::read_dir(crate::update::updates_dir())
                    .map(|d| d.flatten().map(|e| e.path()).filter(|p| p.to_string_lossy().ends_with("-backup.exe")).collect())
                    .unwrap_or_default();
                for b in backups.iter().take(2) {
                    let name = b.file_name().map(|n| n.to_string_lossy().replace("-backup.exe", "").replace("NonbigR-", "")).unwrap_or_default();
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
        ui.add_space(14.0);
        style::card(ui, |ui| {
            style::heading(ui, "Runtimes and folders");
            for (label, value) in [
                ("Runtime (NonbigR-Runtime.exe)", &mut self.config.runtime_exe),
                ("Classic runtime (optional)", &mut self.config.classic_exe),
                ("Shader and pipeline cache", &mut self.config.cache_dir),
                ("Saves and settings", &mut self.config.data_dir),
                ("Classic cache", &mut self.config.classic_cache_dir),
                ("Classic saves", &mut self.config.classic_data_dir),
                ("Logs", &mut self.config.logs_dir),
                ("AMD FidelityFX DLLs (FSR 3.1)", &mut self.config.ffx_dir),
                ("NVIDIA Streamline (DLSS)", &mut self.config.streamline_dir),
                ("Runtime source (for the Build Manager)", &mut self.config.source_dir),
            ] {
                ui.label(RichText::new(label).size(12.5).color(style::SOFT));
                if style::path_field(ui, value) {
                    changed = true;
                    refresh = true;
                }
            }
        });
        ui.add_space(14.0);
        style::card(ui, |ui| {
            style::heading(ui, "Logging and appearance");
            row_with(ui, "Runtime log", "How much the runtime writes to its log.", |ui| {
                for level in ["debug", "info", "warn"] {
                    if style::pill(ui, level, self.config.log_level == level).clicked() {
                        self.config.log_level = level.into();
                        changed = true;
                    }
                }
            });
            changed |= style::toggle_row(ui, "Animations", "The moving sunset, the sea's shimmer and the hover motion. Off, the launcher redraws twice a second when idle.", &mut self.config.animations);
        });
        ui.add_space(14.0);
        style::card(ui, |ui| {
            style::heading(ui, "Network");
            for line in crate::offline::POLICY {
                ui.label(RichText::new(format!("•  {line}")).size(13.0).color(style::SOFT));
            }
        });
        ui.add_space(14.0);
        style::card(ui, |ui| {
            style::heading(ui, "Reset and repair");
            ui.horizontal_wrapped(|ui| {
                if style::pill(ui, "Prepare the game again", false).clicked() {
                    self.start_setup();
                }
                if style::pill(ui, "Reset preferences (keeps folders)", false).clicked() {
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
                        ..crate::config::Config::default()
                    };
                    changed = true;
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
            });
        });
        if changed {
            self.config.save();
            self.deps = crate::deps::check(&self.config, &self.sys);
        }
        if refresh {
            self.refresh(ctx);
        }
    }
}
