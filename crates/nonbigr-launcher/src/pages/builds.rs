//! The Build Manager page: the runtime's build with its thirteen stages live, the log as it
//! comes, the build history, and the launcher's own update status.

use eframe::egui::{self, Align, Align2, Color32, Layout, RichText, Sense, Vec2};
use std::path::Path;

use super::{clock, mb, stage_row};
use crate::setup::Status;
use crate::update::State;
use crate::{App, library, style};

impl App {
    pub fn page_builds(&mut self, ui: &mut egui::Ui, t: f32) {
        let running = self.build_run.as_ref().is_some_and(|b| b.running());

        // The source and the button.
        style::card_tinted(ui, style::accent3(), |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.set_max_width(ui.available_width() - 260.0);
                    style::overline(ui, "Runtime source");
                    let src = if self.config.source_dir.is_empty() {
                        "not set (Settings → Runtimes and folders)".to_string()
                    } else {
                        self.config.source_dir.clone()
                    };
                    ui.label(RichText::new(src).font(style::semibold(15.0)).color(Color32::WHITE));
                    let commit = crate::builds::commit(Path::new(&self.config.source_dir));
                    ui.label(
                        RichText::new(match commit {
                            Some(c) => format!("at commit {c} · release build of package victory"),
                            None => "a checkout of github.com/LowBacon/NonbigR's runtime (see the README's build section)".into(),
                        })
                        .size(12.0)
                        .color(style::soft()),
                    );
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        let mut changed = false;
                        ui.label(RichText::new("Translate shaders").size(12.5).color(style::soft()));
                        changed |= style::toggle(ui, &mut self.config.build_shaders).changed();
                        ui.add_space(10.0);
                        ui.label(RichText::new("Run tests").size(12.5).color(style::soft()));
                        changed |= style::toggle(ui, &mut self.config.build_tests).changed();
                        if changed {
                            self.save_config();
                        }
                    });
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if running {
                        if style::liquid_button(ui, "Cancel", style::STOP, Vec2::new(200.0, 60.0), t).clicked()
                            && let Some(b) = &mut self.build_run
                        {
                            b.cancel();
                        }
                    } else if style::liquid_button(
                        ui,
                        if self.build_run.is_some() { "Build again" } else { "Build runtime" },
                        style::accent3(),
                        Vec2::new(220.0, 60.0),
                        t,
                    )
                    .clicked()
                    {
                        self.start_build();
                    }
                });
            });
        });
        style::gap(ui);

        if let Some(b) = &self.build_run {
            // The overview: a ring of the whole, times, the stage and what it is doing now.
            style::card_tinted(ui, style::accent(), |ui| {
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(120.0), Sense::hover());
                    let f = b.fraction();
                    let color = if !b.running() && !b.ok() {
                        style::STOP
                    } else if !b.running() {
                        style::GOOD
                    } else {
                        style::accent()
                    };
                    let p = ui.painter();
                    style::radial(p, r.center(), 70.0, style::alpha(color, 0.18));
                    style::ring(p, r.center(), 48.0, 8.0, Some(f), color, t);
                    p.text(
                        r.center() - Vec2::new(0.0, 6.0),
                        Align2::CENTER_CENTER,
                        format!("{:.0}%", f * 100.0),
                        style::bold(26.0),
                        Color32::WHITE,
                    );
                    p.text(r.center() + Vec2::new(0.0, 18.0), Align2::CENTER_CENTER, "of the stages", style::regular(10.5), style::muted());
                    ui.add_space(16.0);
                    ui.vertical(|ui| {
                        let state = if b.running() {
                            format!(
                                "Stage {} of 13: {}",
                                b.rows.iter().position(|r| !r.status.settled()).map_or(13, |i| i + 1),
                                b.current().map_or("", |s| s.label())
                            )
                        } else if b.ok() {
                            "Built, checked and installed".to_string()
                        } else {
                            "Stopped: see the stage in red or orange".to_string()
                        };
                        ui.label(RichText::new(state).font(style::bold(20.0)).color(Color32::WHITE));
                        let elapsed = b.ended.unwrap_or_else(|| b.started.elapsed());
                        let mut line = format!("Elapsed {}", clock(elapsed));
                        if let Some(eta) = b.compile_eta() {
                            line.push_str(&format!(
                                " · about {} left in the compile (from the last build's {} units)",
                                clock(eta),
                                b.expected_units.unwrap_or(0)
                            ));
                        }
                        ui.label(RichText::new(line).size(13.0).color(style::soft()));
                        let doing = if !b.cargo.current.is_empty() && b.current() == Some(crate::builds::Stage::Rust) {
                            format!("Compiling {}", b.cargo.current)
                        } else {
                            b.tail.last().cloned().unwrap_or_default()
                        };
                        if !doing.is_empty() && b.running() {
                            ui.add(egui::Label::new(RichText::new(doing).monospace().size(11.5).color(style::accent2())).truncate());
                        }
                        ui.add_space(6.0);
                        ui.horizontal_wrapped(|ui| {
                            let c = &b.cargo;
                            let total = b.expected_units.map_or(String::new(), |t| format!(" of ~{t}"));
                            style::chip(ui, &format!("{} units{total}", c.units), style::accent3());
                            style::chip(ui, &format!("{} build scripts", c.scripts), style::accent2());
                            style::chip(ui, &format!("{} warnings", c.warnings), if c.warnings > 0 { style::WARN } else { style::GOOD });
                            style::chip(ui, &format!("{} errors", c.errors), if c.errors > 0 { style::STOP } else { style::GOOD });
                            if let Some(sha) = &b.sha256 {
                                style::chip(ui, &format!("SHA-256 {}…", &sha[..12.min(sha.len())]), style::GOOD);
                            }
                        });
                    });
                });
            });
            style::gap(ui);
            style::card(ui, |ui| {
                style::heading(ui, "Stages");
                for (i, r) in b.rows.iter().enumerate() {
                    let running_for = (matches!(r.status, Status::Running(..))).then(|| r.started.map(|s| s.elapsed())).flatten();
                    stage_row(ui, i + 1, r.stage.label(), &r.status, r.took, running_for, t);
                }
            });
            style::gap(ui);
            style::card(ui, |ui| {
                ui.horizontal(|ui| {
                    style::heading(ui, "Live log");
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if style::pill(ui, if self.show_build_log { "Hide" } else { "Show" }, self.show_build_log).clicked() {
                            self.show_build_log = !self.show_build_log;
                        }
                    });
                });
                if self.show_build_log {
                    let text = if b.tail.is_empty() { "No output yet.".to_string() } else { b.tail.join("\n") };
                    egui::Frame::none().fill(style::alpha(Color32::BLACK, 0.35)).rounding(12.0).inner_margin(12.0).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(RichText::new(text).monospace().size(11.5).color(style::soft()));
                    });
                    ui.label(RichText::new(format!("Full logs: {}", self.config.logs_dir)).size(11.5).color(style::muted()));
                }
            });
            style::gap(ui);
        }

        ui.columns(2, |cols| {
            style::card(&mut cols[0], |ui| {
                style::heading(ui, "Build history");
                if self.history.is_empty() {
                    ui.label(RichText::new("No builds yet.").color(style::soft()));
                }
                for r in self.history.iter().take(8) {
                    ui.horizontal(|ui| {
                        let (c, _) = ui.allocate_exact_size(Vec2::new(26.0, 26.0), Sense::hover());
                        super::indicator(
                            ui.painter(),
                            c.center(),
                            if r.ok { "done" } else { "failed" },
                            if r.ok { style::GOOD } else { style::STOP },
                            None,
                            t,
                        );
                        ui.vertical(|ui| {
                            let commit = if r.commit.is_empty() { "no commit".to_string() } else { r.commit.clone() };
                            ui.label(
                                RichText::new(format!(
                                    "{commit} · {} · {} units",
                                    clock(std::time::Duration::from_secs(r.seconds)),
                                    r.units
                                ))
                                .font(style::semibold(13.0))
                                .color(Color32::WHITE),
                            );
                            ui.label(RichText::new(format!("{} · {}", library::ago(r.when), r.note)).size(11.5).color(style::soft()));
                        });
                    });
                }
            });
            style::card(&mut cols[1], |ui| {
                style::heading(ui, "Launcher updates");
                ui.label(RichText::new(format!("This launcher: {}", env!("CARGO_PKG_VERSION"))).color(Color32::WHITE));
                let (word, color, detail) = match &self.update {
                    State::Idle => ("not checked", style::muted(), "Checks run at start when allowed in Settings.".to_string()),
                    State::Checking(_) => ("checking", style::accent3(), "Asking GitHub…".into()),
                    State::UpToDate(v) => ("up to date", style::GOOD, format!("{v} is the newest release.")),
                    State::Available(r) => (
                        "available",
                        style::accent(),
                        format!("{} on GitHub: {} MB", r.tag_name, r.exe().map_or(0, |a| a.size) / 1_000_000),
                    ),
                    State::Downloading { progress, .. } => {
                        ("downloading", style::accent3(), format!("{:.0} %", progress.fraction().unwrap_or(0.0) * 100.0))
                    }
                    State::Installed(v) => ("installed", style::GOOD, format!("{v} starts on the next start.")),
                    State::Failed(e) => ("failed", style::STOP, e.clone()),
                };
                style::status_row(ui, "Status", &detail, word, color);
                ui.horizontal(|ui| {
                    if !self.update.busy() && style::pill(ui, "Check now", false).clicked() {
                        self.update = crate::update::check();
                    }
                    if matches!(self.update, State::Available(_)) && style::pill(ui, "See the update", true).clicked() {
                        self.update_hidden = false;
                    }
                });
                ui.add_space(6.0);
                style::overline(ui, "Downloads");
                ui.label(
                    RichText::new(format!(
                        "Kept in NonbigR's updates folder ({}), with a backup of each replaced launcher.",
                        mb(self.cache_stats.downloads.0)
                    ))
                    .size(12.0)
                    .color(style::soft()),
                );
            });
        });
    }
}
