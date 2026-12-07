//! Performance: live graphs of this PC (Windows' own counters, once a second), the runtime's
//! process while it runs, the session's frame rate from the runtime's log, and the caches.

use eframe::egui::{self, Color32, RichText, Vec2};

use super::{label_value, mb};
use crate::presets::Preset;
use crate::{App, style, system};

/// Whether a card does DirectX Raytracing in hardware, from its name.
pub fn hw_ray_tracing(name: &str) -> bool {
    let n = name.to_ascii_uppercase();
    let digits = |after: &str| {
        n.find(after).map(|i| n[i + after.len()..].chars().take_while(char::is_ascii_digit).collect::<String>()).unwrap_or_default()
    };
    (n.contains("RTX"))
        || (n.contains("RADEON") && {
            let d = digits("RX ");
            d.len() == 4 && matches!(&d[..1], "6" | "7" | "9")
        })
        || n.contains("ARC")
}

impl App {
    fn graph_card(
        ui: &mut egui::Ui,
        title: &str,
        now: String,
        sub: String,
        values: &std::collections::VecDeque<f32>,
        max: f32,
        color: Color32,
    ) {
        style::card_tinted(ui, color, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    style::overline(ui, title);
                    ui.label(RichText::new(now).font(style::bold(26.0)).color(Color32::WHITE));
                    ui.label(RichText::new(sub).size(12.0).color(style::soft()));
                });
            });
            ui.add_space(6.0);
            style::sparkline(ui, values, max, color, 86.0);
        });
    }

    pub fn page_performance(&mut self, ui: &mut egui::Ui, _t: f32) {
        let (now, cpu, gpu, vram, ram, samples) = match self.monitor.metrics.lock() {
            Ok(m) => (m.now.clone(), m.cpu.clone(), m.gpu.clone(), m.vram.clone(), m.ram.clone(), m.samples),
            Err(_) => Default::default(),
        };
        let card_vram = self.sys.gpus.iter().filter_map(|g| g.vram).max().unwrap_or(0);
        let pct = |v: Option<f32>| v.map_or("—".to_string(), |v| format!("{v:.0} %"));
        ui.columns(2, |cols| {
            Self::graph_card(
                &mut cols[0],
                "Processor",
                pct(now.cpu),
                format!("{} · {} threads", self.sys.cpu.trim(), self.sys.threads),
                &cpu,
                100.0,
                style::accent2(),
            );
            cols[0].add_space(12.0);
            let vram_now = now.vram.map_or("—".to_string(), mb);
            let vram_sub =
                if card_vram > 0 { format!("in use of {} on the card", system::gb(card_vram)) } else { "dedicated memory in use".into() };
            let vram_values: std::collections::VecDeque<f32> = vram.iter().map(|b| *b / (1u64 << 20) as f32).collect();
            Self::graph_card(
                &mut cols[0],
                "Graphics memory",
                vram_now,
                vram_sub,
                &vram_values,
                (card_vram.max(1) >> 20) as f32,
                style::accent3(),
            );
            let gpu_name = self.sys.gpus.iter().max_by_key(|g| g.vram.unwrap_or(0)).map_or("no card found".to_string(), |g| g.name.clone());
            Self::graph_card(&mut cols[1], "Graphics card (3D)", pct(now.gpu), gpu_name, &gpu, 100.0, style::accent());
            cols[1].add_space(12.0);
            let ram_now =
                if now.ram_total > 0 { format!("{} / {}", system::gb(now.ram_used), system::gb(now.ram_total)) } else { "—".into() };
            Self::graph_card(&mut cols[1], "System memory", ram_now, "in use by everything on this PC".into(), &ram, 100.0, style::warm());
        });
        if samples == 0 {
            ui.label(RichText::new("The first measurements arrive within two seconds.").small().color(style::muted()));
        }
        style::gap(ui);
        let running = self.job.as_ref().filter(|j| j.kind == crate::jobs::Kind::Game);
        style::card_tinted(ui, style::accent(), |ui| {
            style::heading(ui, "This session");
            match running {
                None => {
                    ui.label(RichText::new("The runtime is not running. While it runs, its own memory, its graphics memory and the frame rate it logs appear here.").color(style::soft()));
                }
                Some(job) => {
                    let w = ((ui.available_width() - 3.0 * 12.0) / 4.0).max(150.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(12.0, 12.0);
                        let live = self.live.unwrap_or_default();
                        style::tile(
                            ui,
                            w,
                            "Frames a second",
                            &if live.fps > 0.0 { format!("{:.1}", live.fps) } else { "—".into() },
                            "from the runtime's log",
                            if live.fps >= 30.0 { style::GOOD } else { style::WARN },
                        );
                        style::tile(
                            ui,
                            w,
                            "Frame time",
                            &if live.ms > 0.0 { format!("{:.1} ms", live.ms) } else { "—".into() },
                            "33.3 ms is 30 fps",
                            style::accent2(),
                        );
                        style::tile(ui, w, "Runtime memory", &now.proc_ram.map_or("—".into(), mb), "its working set", style::warm());
                        style::tile(
                            ui,
                            w,
                            "Runtime VRAM",
                            &now.proc_vram.map_or("—".into(), mb),
                            "its dedicated graphics memory",
                            style::accent3(),
                        );
                    });
                    ui.label(
                        RichText::new(format!("Running for {}.", super::clock(job.started.elapsed()))).size(12.0).color(style::muted()),
                    );
                }
            }
        });
        style::gap(ui);
        ui.columns(2, |cols| {
            style::card(&mut cols[0], |ui| {
                style::heading(ui, "This PC");
                egui::Grid::new("pc").num_columns(2).spacing([20.0, 7.0]).show(ui, |ui| {
                    label_value(ui, "Processor", self.sys.cpu.trim());
                    label_value(ui, "Threads", &self.sys.threads.to_string());
                    for g in &self.sys.gpus {
                        label_value(
                            ui,
                            "Graphics",
                            &format!("{}{}", g.name, g.vram.map_or(String::new(), |v| format!(" · {}", system::gb(v)))),
                        );
                    }
                    label_value(ui, "Memory", &system::gb(self.sys.ram_total));
                    label_value(ui, "Windows", &self.sys.windows);
                    let rt = self.sys.gpus.iter().any(|g| hw_ray_tracing(&g.name));
                    label_value(ui, "Hardware ray tracing", if rt { "yes (DXR)" } else { "no" });
                });
            });
            style::card(&mut cols[1], |ui| {
                style::heading(ui, "Graphics configuration");
                let p = self.config.preset;
                let profile = match p.console() {
                    Some("series-s") => "Series S profile: 720p inside",
                    Some(_) => "Series X profile: native 1440p",
                    None => "Classic: the game's choice",
                };
                let upscaler = if p.fsr() {
                    "AMD FSR 3.1"
                } else if self.config.dlss && !p.classic() {
                    "NVIDIA DLSS (if its files are set)"
                } else {
                    "the game's own"
                };
                egui::Grid::new("gfx").num_columns(2).spacing([20.0, 7.0]).show(ui, |ui| {
                    label_value(ui, "Preset", p.label());
                    label_value(ui, "Rendering", profile);
                    label_value(ui, "Upscaling", upscaler);
                    label_value(
                        ui,
                        "Ray tracing",
                        match p {
                            Preset::RayTracing => "hardware (DXR 1.1), experimental",
                            Preset::AllInOne => "the game's compute tracer, experimental",
                            _ => "off; light estimated",
                        },
                    );
                    label_value(ui, "Memory", ["Auto", "Balanced", "Low"][usize::from(self.config.memory.min(2))]);
                    label_value(
                        ui,
                        "Frame cap",
                        &if self.config.fps_cap > 0 { format!("{} a second", self.config.fps_cap) } else { "the game's own pacing".into() },
                    );
                });
            });
        });
        style::gap(ui);
        style::card(ui, |ui| {
            style::heading(ui, "Caches");
            let (s, sc) = self.shader_cache_state();
            style::status_row(ui, "Shader cache", &s, if sc == style::GOOD { "ready" } else { "to prepare" }, sc);
            let (pp, pc) = self.pipeline_cache_state();
            style::status_row(ui, "Pipeline cache", &pp, if pc == style::GOOD { "ready" } else { "pending" }, pc);
            if self.cache_stats.measured {
                let (b, f) = self.cache_stats.pipelines;
                ui.label(RichText::new(format!("Pipeline files: {} in {f} files", mb(b))).small().color(style::muted()));
            }
            if let Some(total) = self.config.shader_total {
                ui.label(RichText::new(format!("The last preparation counted {total} shaders.")).small().color(style::muted()));
            }
            if style::pill(ui, "Measure caches again", false).clicked() {
                self.cache_stats.measured = false;
                self.measure_caches();
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::hw_ray_tracing;

    #[test]
    fn ray_tracing_cards_are_known_by_name() {
        assert!(hw_ray_tracing("NVIDIA GeForce RTX 4070 Ti"));
        assert!(hw_ray_tracing("AMD Radeon RX 7900 XTX"));
        assert!(hw_ray_tracing("AMD Radeon RX 6600"));
        assert!(!hw_ray_tracing("AMD Radeon RX 580"));
        assert!(!hw_ray_tracing("NVIDIA GeForce GTX 1080"));
        assert!(hw_ray_tracing("Intel(R) Arc(TM) A770 Graphics"));
    }
}
