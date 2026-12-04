//! The update window: shown over everything when GitHub has a newer NonbigR, with the versions,
//! the release notes, the size, and the download's live progress.

use eframe::egui::{self, Align, Color32, Layout, Order, RichText, Vec2};

use super::{clock, mb};
use crate::update::{self, State};
use crate::{App, style};

impl App {
    /// The update window is on screen (the toast waits meanwhile).
    pub fn update_window_shown(&self) -> bool {
        matches!(self.update, State::Available(_) | State::Downloading { .. } | State::Installed(_)) && !self.update_hidden
    }

    pub fn update_window(&mut self, ctx: &egui::Context, t: f32) {
        if !self.update_window_shown() {
            return;
        }
        // A veil over the window.
        let screen = ctx.screen_rect();
        let veil = ctx.layer_painter(egui::LayerId::new(Order::Middle, egui::Id::new("update-veil")));
        veil.rect_filled(screen, 0.0, style::alpha(style::night(), 0.55));
        let size = Vec2::new(560.0, 470.0);
        let mut action = None;
        egui::Area::new(egui::Id::new("update-window")).order(Order::Foreground).fixed_pos(screen.center() - size / 2.0).show(ctx, |ui| {
            let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
            style::glass_at(ui.painter(), rect, 28.0, style::accent(), 1.3);
            ui.painter().rect_filled(rect, 28.0, style::alpha(style::ink(), 0.55));
            ui.allocate_new_ui(egui::UiBuilder::new().max_rect(rect.shrink(28.0)), |ui| {
                style::overline(ui, "Update available");
                match &self.update {
                    State::Available(r) | State::Downloading { release: r, .. } => {
                        let name = r.name.clone().unwrap_or_else(|| format!("NonbigR {}", r.tag_name));
                        ui.label(RichText::new(name).font(style::bold(26.0)).color(Color32::WHITE));
                        ui.horizontal(|ui| {
                            style::chip(ui, &format!("installed {}", env!("CARGO_PKG_VERSION")), style::muted());
                            ui.label(RichText::new("→").color(style::soft()));
                            style::chip(ui, &format!("new {}", r.tag_name.trim_start_matches('v')), style::accent());
                            if let Some(a) = r.exe() {
                                style::chip(ui, &mb(a.size), style::accent2());
                            }
                            if r.digest().is_some() {
                                style::chip(ui, "SHA-256 checked", style::GOOD);
                            }
                        });
                        ui.add_space(8.0);
                        egui::Frame::none().fill(style::alpha(Color32::BLACK, 0.25)).rounding(14.0).inner_margin(12.0).show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            egui::ScrollArea::vertical().max_height(170.0).show(ui, |ui| {
                                let notes = update::notes(r, 40);
                                ui.label(RichText::new(if notes.is_empty() { "No release notes.".to_string() } else { notes }).size(13.0).color(style::soft()));
                            });
                        });
                        ui.add_space(10.0);
                    }
                    State::Installed(v) => {
                        ui.label(RichText::new(format!("NonbigR {v} is installed")).font(style::bold(26.0)).color(Color32::WHITE));
                        ui.label(RichText::new("It starts the next time NonbigR starts. Your settings, saves and caches are kept. The previous launcher is kept as a backup (Settings → Updates → Roll back).").color(style::soft()));
                        ui.add_space(10.0);
                    }
                    _ => {}
                }
                if let State::Downloading { progress, rate, .. } = &self.update {
                    let done = progress.done.load(std::sync::atomic::Ordering::Relaxed);
                    let total = progress.total.load(std::sync::atomic::Ordering::Relaxed);
                    style::bar(ui, progress.fraction(), 10.0, style::accent(), t);
                    let mut line = if total > 0 { format!("{} of {}", mb(done), mb(total)) } else { format!("{} so far", mb(done)) };
                    if let Some(r) = rate.per_second() {
                        line.push_str(&format!(" · {}/s", mb(r as u64)));
                    }
                    if let Some(eta) = rate.eta(done, total) {
                        line.push_str(&format!(" · {} left", clock(eta)));
                    }
                    ui.label(RichText::new(line).size(12.5).color(style::soft()));
                }
                ui.with_layout(Layout::bottom_up(Align::Max), |ui| {
                    ui.horizontal(|ui| {
                        match &self.update {
                            State::Available(r) => {
                                if style::liquid_button(ui, "Download and install", style::accent(), Vec2::new(230.0, 50.0), t).clicked() {
                                    action = Some(1);
                                }
                                if style::pill(ui, "Later", false).clicked() {
                                    action = Some(2);
                                }
                                if style::pill(ui, &format!("Skip {}", r.tag_name), false).clicked() {
                                    action = Some(3);
                                }
                            }
                            State::Downloading { progress, .. } => {
                                if style::pill_colored(ui, "Cancel", false, style::STOP).clicked() {
                                    progress.cancel.store(true, std::sync::atomic::Ordering::Relaxed);
                                }
                            }
                            State::Installed(_) => {
                                if style::liquid_button(ui, "Restart now", style::accent(), Vec2::new(200.0, 50.0), t).clicked() {
                                    action = Some(4);
                                }
                                if style::pill(ui, "Later", false).clicked() {
                                    action = Some(2);
                                }
                            }
                            _ => {}
                        }
                    });
                });
            });
        });
        match action {
            Some(1) => {
                if let State::Available(r) = std::mem::replace(&mut self.update, State::Idle) {
                    self.update = update::download(r);
                }
            }
            Some(2) => self.update_hidden = true,
            Some(3) => {
                if let State::Available(r) = &self.update {
                    self.config.skipped_version = r.tag_name.clone();
                    self.config.save();
                }
                self.update_hidden = true;
            }
            Some(4) => {
                // The new launcher, started from where this one is; this one closes.
                if let Ok(exe) = std::env::current_exe()
                    && std::process::Command::new(&exe).spawn().is_ok()
                {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
            _ => {}
        }
    }
}
