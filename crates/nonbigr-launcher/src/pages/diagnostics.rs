//! Diagnostics (requirements, the last runs, the log with a filter, an exportable report) and
//! About (the project, its links, credits and licences).

use eframe::egui::{self, Align, Align2, Color32, Layout, RichText, Rounding, Sense, Vec2};

use super::status_look;
use crate::deps::{Need, State};
use crate::{App, style, system};

pub const GITHUB: &str = "https://github.com/LowBacon/NonbigR";
pub const RELEASES: &str = "https://github.com/LowBacon/NonbigR/releases";
/// The project's Discord, made by its owner. Kept exactly as it is.
pub const DISCORD: &str = "https://discord.gg/g6FZ9XwW8j";
/// The project's Fluxer community, made by its owner. Kept exactly as it is.
pub const FLUXER: &str = "https://fluxer.gg/Z36ZMTp9";

const CREDITS: &[(&str, &str)] = &[
    ("VIctory", "Marvisak and contributors: the Xbox Series runtime NonbigR's runtime descends from (GPL-3.0-or-later)"),
    ("foxhound", "readmet3xt-lab: the performance base VIctory-NVIDIA is built on"),
    ("VIctory-NVIDIA", "pepezin-ai and trustno1-coder: DLSS, frame generation, the F1 menu, and hundreds of merged fixes"),
    ("victory-gta6", "fxceless and contributors: the Classic runtime, the mouth fix (#927)"),
    ("Poppins", "Indian Type Foundry and Jonny Pinhorn: the launcher's typeface (SIL Open Font License 1.1)"),
    ("egui and eframe", "Emil Ernerfeldt and contributors: the interface toolkit (MIT or Apache-2.0)"),
    ("ureq, native-tls, sha2", "their authors: HTTPS and checksums for updates and downloads (MIT or Apache-2.0)"),
];

impl App {
    /// A text report of this PC, the settings, the requirements and the last log's summary.
    fn write_report(&self) -> std::io::Result<std::path::PathBuf> {
        let dir = std::path::PathBuf::from(&self.config.logs_dir);
        std::fs::create_dir_all(&dir)?;
        let path = dir.join(format!("nonbigr-report-{}.txt", crate::library::now()));
        let mut t = format!("NonbigR {} diagnostic report\n\n", env!("CARGO_PKG_VERSION"));
        t.push_str(&format!(
            "Windows: {}\nProcessor: {} ({} threads)\nMemory: {}\n",
            self.sys.windows,
            self.sys.cpu.trim(),
            self.sys.threads,
            system::gb(self.sys.ram_total)
        ));
        for g in &self.sys.gpus {
            t.push_str(&format!("Graphics: {} {}\n", g.name, g.vram.map(system::gb).unwrap_or_default()));
        }
        t.push_str(&format!(
            "\nPreset: {}\nRuntime: {} (NonbigR's: {})\n\nRequirements:\n",
            self.config.preset.label(),
            self.config.runtime_exe,
            crate::deps::is_ours(std::path::Path::new(&self.config.runtime_exe))
        ));
        for c in &self.deps {
            t.push_str(&format!("  {:<34} {:?} {}\n", c.name, c.state, c.detail));
        }
        for p in self.config.problems() {
            t.push_str(&format!("  problem: {p}\n"));
        }
        if let Some(s) = &self.log_summary {
            t.push_str(&format!("\nLast log: {} errors, {} warnings\n", s.errors, s.warnings));
            for (n, l, m) in &s.top {
                t.push_str(&format!("  {n:>6} x {l}: {m}\n"));
            }
        }
        t.push_str("\n(No personal data: user names in paths are as Windows shows them; share it only if you are fine with that.)\n");
        std::fs::write(&path, t)?;
        Ok(path)
    }

    pub fn page_diagnostics(&mut self, ui: &mut egui::Ui) {
        style::card(ui, |ui| {
            ui.horizontal(|ui| {
                style::heading(ui, "Requirements");
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if style::pill(ui, "Export a report", false).clicked() {
                        match self.write_report() {
                            Ok(p) => {
                                ui.ctx().copy_text(p.display().to_string());
                                self.message = format!("Report written; its path is on the clipboard: {}", p.display());
                                self.report = Some(p);
                            }
                            Err(e) => self.message = format!("Could not write the report: {e}"),
                        }
                    }
                });
            });
            for c in &self.deps {
                let (word, color) = match (c.state, c.need) {
                    (State::Ok, _) => ("ok", style::GOOD),
                    (_, Need::Required) => ("missing", style::STOP),
                    (State::Low, _) => ("low", style::WARN),
                    (_, Need::Recommended) => ("recommended", style::WARN),
                    (_, Need::Optional) => ("optional", style::muted()),
                };
                let detail = if c.state == State::Ok { c.detail.clone() } else { format!("{} — {}", c.detail, c.fix) };
                style::status_row(ui, c.name, &detail, word, color);
            }
            for p in self.config.problems() {
                ui.label(RichText::new(format!("•  {p}")).color(style::WARN));
            }
            if let Some(r) = &self.report {
                ui.label(RichText::new(format!("Last report: {}", r.display())).size(12.0).color(style::muted()));
            }
        });
        if let Some(s) = &self.setup {
            style::gap(ui);
            style::card(ui, |ui| {
                style::heading(ui, "Last preparation");
                for (step, status) in &s.steps {
                    let (word, color, detail) = status_look(status);
                    style::status_row(ui, step.label(), &detail, word, color);
                }
            });
        }
        if let Some(sum) = &self.log_summary {
            style::gap(ui);
            style::card(ui, |ui| {
                style::heading(ui, "Last run's log");
                ui.label(RichText::new(format!("{} errors, {} warnings", sum.errors, sum.warnings)).color(style::soft()));
                if let Some(c) = &sum.crashed {
                    ui.label(RichText::new(format!("Ended by: {c}")).color(style::STOP));
                }
                for (n, level, msg) in &sum.top {
                    ui.label(RichText::new(format!("{n:>6} × {level}: {msg}")).monospace().size(11.5).color(if *level == "error" {
                        style::STOP
                    } else {
                        style::soft()
                    }));
                }
            });
        }
        style::gap(ui);
        style::card(ui, |ui| {
            ui.horizontal(|ui| {
                style::heading(ui, "Log");
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    for (k, name) in [(2u8, "Errors"), (1, "Warnings"), (0, "All")] {
                        if style::pill(ui, name, self.log_filter == k).clicked() {
                            self.log_filter = k;
                        }
                    }
                });
            });
            if self.log_text.is_empty() {
                ui.label(RichText::new("No log yet (the game's newest log is shown here).").color(style::soft()));
            } else {
                egui::Frame::none().fill(style::alpha(Color32::BLACK, 0.35)).rounding(12.0).inner_margin(12.0).show(ui, |ui| {
                    egui::ScrollArea::vertical().max_height(380.0).stick_to_bottom(true).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.add(egui::Label::new(RichText::new(&self.log_text).monospace().size(11.0).color(style::soft())).wrap());
                    });
                });
            }
        });
    }

    pub fn page_about(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let (hero, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 230.0), Sense::hover());
        let p = ui.painter();
        style::glass_at(p, hero, 28.0, style::accent(), 1.1);
        let logo = egui::Rect::from_center_size(egui::pos2(hero.left() + 125.0, hero.center().y), Vec2::splat(150.0));
        style::radial(p, logo.center(), 140.0, style::alpha(style::accent(), 0.3));
        if let Some(tex) = &self.brand {
            let mut shape = egui::epaint::RectShape::filled(logo, Rounding::same(36.0), Color32::WHITE);
            shape.fill_texture_id = tex.id();
            shape.uv = egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0));
            p.add(shape);
        }
        style::glow_text(
            p,
            egui::pos2(hero.left() + 240.0, hero.center().y - 34.0),
            Align2::LEFT_CENTER,
            "NonbigR",
            style::bold(48.0),
            Color32::WHITE,
            style::accent(),
        );
        p.text(
            egui::pos2(hero.left() + 242.0, hero.center().y + 10.0),
            Align2::LEFT_CENTER,
            format!("Launcher {} · GPL-3.0-or-later", env!("CARGO_PKG_VERSION")),
            style::semibold(15.0),
            style::soft(),
        );
        p.text(
            egui::pos2(hero.left() + 242.0, hero.center().y + 38.0),
            Align2::LEFT_CENTER,
            "Runs your own copy of the Xbox Series game on Windows. Contains no game data.",
            style::regular(13.0),
            style::muted(),
        );
        ui.add_space(16.0);
        ui.columns(2, |cols| {
            style::card(&mut cols[0], |ui| {
                style::heading(ui, "Links");
                for (name, url, what) in [
                    ("GitHub", GITHUB, "source, issues and documentation"),
                    ("Releases", RELEASES, "every version, with notes and checksums"),
                    ("Discord", DISCORD, "the community: help, test results, news"),
                    ("Fluxer", FLUXER, "the community on Fluxer"),
                ] {
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.set_max_width(ui.available_width() - 110.0);
                            ui.label(RichText::new(name).font(style::semibold(14.0)).color(Color32::WHITE));
                            ui.label(RichText::new(url).size(12.5).color(style::accent2()));
                            ui.label(RichText::new(what).size(11.5).color(style::muted()));
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if style::pill(ui, "Copy", false).clicked() {
                                ctx.copy_text(url.to_string());
                                self.message = format!("Copied {url}");
                            }
                        });
                    });
                    ui.add_space(6.0);
                }
            });
            style::card(&mut cols[1], |ui| {
                style::heading(ui, "Version");
                egui::Grid::new("ver").num_columns(2).spacing([20.0, 6.0]).show(ui, |ui| {
                    super::label_value(ui, "Launcher", env!("CARGO_PKG_VERSION"));
                    super::label_value(ui, "Runtime", if crate::deps::is_ours(std::path::Path::new(&self.config.runtime_exe)) { "NonbigR (VIctory-NVIDIA base)" } else { "not set" });
                    super::label_value(ui, "Folder", &crate::config::app_dir().display().to_string());
                    super::label_value(ui, "Settings", &crate::config::config_path().display().to_string());
                });
                ui.add_space(8.0);
                style::heading(ui, "Not affiliated");
                ui.label(
                    RichText::new("NonbigR is an independent open-source project. It is not made, endorsed or supported by the game's publisher or by Microsoft. You need your own legally obtained copy of the game; NonbigR contains none of its files.")
                        .size(12.5)
                        .color(style::soft()),
                );
            });
        });
        style::gap(ui);
        style::card(ui, |ui| {
            style::heading(ui, "Credits and licences");
            for (who, what) in CREDITS {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(*who).font(style::semibold(13.5)).color(Color32::WHITE));
                    ui.label(RichText::new(*what).size(12.5).color(style::soft()));
                });
            }
            ui.add_space(6.0);
            ui.label(
                RichText::new("The full list with versions and licence texts: THIRD_PARTY.md in the repository.")
                    .size(12.0)
                    .color(style::muted()),
            );
        });
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_discord_invite_is_the_owners() {
        assert_eq!(super::DISCORD, "https://discord.gg/g6FZ9XwW8j");
        assert_eq!(super::FLUXER, "https://fluxer.gg/Z36ZMTp9");
    }
}
