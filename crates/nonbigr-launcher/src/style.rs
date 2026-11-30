//! NonbigR's look: a Miami night drawn in code (a sunset sky, a striped sun over the ocean, a
//! skyline, swaying palms, slow neon glows) under panels of frosted "liquid glass". Every
//! shape is drawn here; no image of any game is used. The type is NonbigR Display (our own
//! slanted face, made from Poppins by `tools/make_font.py`) for headings and buttons, and
//! Poppins (SIL Open Font License) for text.

use eframe::egui::{
    self, Align2, Color32, FontFamily, FontId, Mesh, Pos2, Rect, Response, RichText, Rounding, Sense, Shape, Stroke, Ui, Vec2,
};

// The palette.
pub const NIGHT: Color32 = Color32::from_rgb(11, 6, 32);
pub const INK: Color32 = Color32::from_rgb(18, 9, 40);
pub const PINK: Color32 = Color32::from_rgb(255, 62, 165);
pub const CYAN: Color32 = Color32::from_rgb(45, 226, 230);
pub const VIOLET: Color32 = Color32::from_rgb(139, 92, 246);
pub const SUN: Color32 = Color32::from_rgb(255, 159, 69);
pub const GOLD: Color32 = Color32::from_rgb(255, 214, 102);
pub const GOOD: Color32 = Color32::from_rgb(53, 224, 161);
pub const WARN: Color32 = Color32::from_rgb(255, 200, 87);
pub const STOP: Color32 = Color32::from_rgb(255, 84, 112);
pub const SOFT: Color32 = Color32::from_rgb(222, 214, 245);
pub const MUTED: Color32 = Color32::from_rgb(160, 150, 196);

pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgba_unmultiplied(l(a.r(), b.r()), l(a.g(), b.g()), l(a.b(), b.b()), l(a.a(), b.a()))
}

pub fn alpha(c: Color32, a: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (a.clamp(0.0, 1.0) * 255.0) as u8)
}

pub fn regular(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}

pub fn semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("semibold".into()))
}

/// NonbigR Display Bold (`tools/make_font.py`): headings and the wordmark.
pub fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("display".into()))
}

/// NonbigR Display SemiBold: buttons.
pub fn display(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("display-semibold".into()))
}

pub fn apply(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    for (name, bytes) in [
        ("poppins", &include_bytes!("../assets/fonts/Poppins-Regular.ttf")[..]),
        ("poppins-semibold", &include_bytes!("../assets/fonts/Poppins-SemiBold.ttf")[..]),
        ("nonbigr-display", &include_bytes!("../assets/fonts/NonbigRDisplay-Bold.ttf")[..]),
        ("nonbigr-display-semibold", &include_bytes!("../assets/fonts/NonbigRDisplay-SemiBold.ttf")[..]),
    ] {
        fonts.font_data.insert(name.into(), egui::FontData::from_static(bytes));
    }
    let fallback = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    let family = |first: &str| std::iter::once(first.to_string()).chain(fallback.iter().cloned()).collect::<Vec<_>>();
    fonts.families.insert(FontFamily::Proportional, family("poppins"));
    fonts.families.insert(FontFamily::Name("semibold".into()), family("poppins-semibold"));
    fonts.families.insert(FontFamily::Name("display".into()), family("nonbigr-display"));
    fonts.families.insert(FontFamily::Name("display-semibold".into()), family("nonbigr-display-semibold"));
    ctx.set_fonts(fonts);

    let mut v = egui::Visuals::dark();
    v.panel_fill = Color32::TRANSPARENT;
    v.window_fill = alpha(INK, 0.96);
    v.extreme_bg_color = alpha(Color32::from_rgb(8, 4, 22), 0.75);
    v.faint_bg_color = alpha(Color32::WHITE, 0.04);
    v.selection.bg_fill = alpha(PINK, 0.45);
    v.selection.stroke = Stroke::new(1.0_f32, PINK);
    v.window_rounding = Rounding::same(22.0);
    v.hyperlink_color = CYAN;
    for (w, fill, stroke) in [
        (&mut v.widgets.noninteractive, alpha(Color32::WHITE, 0.05), alpha(Color32::WHITE, 0.10)),
        (&mut v.widgets.inactive, alpha(Color32::WHITE, 0.08), alpha(Color32::WHITE, 0.16)),
        (&mut v.widgets.hovered, alpha(Color32::WHITE, 0.14), alpha(PINK, 0.8)),
        (&mut v.widgets.active, alpha(PINK, 0.7), PINK),
        (&mut v.widgets.open, alpha(Color32::WHITE, 0.12), VIOLET),
    ] {
        w.rounding = Rounding::same(12.0);
        w.bg_fill = fill;
        w.weak_bg_fill = fill;
        w.bg_stroke = Stroke::new(1.0_f32, stroke);
    }
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, SOFT);
    v.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);
    v.widgets.hovered.fg_stroke = Stroke::new(1.5_f32, Color32::WHITE);
    v.widgets.active.fg_stroke = Stroke::new(1.5_f32, Color32::WHITE);
    ctx.set_visuals(v);
    ctx.style_mut(|s| {
        s.spacing.button_padding = Vec2::new(14.0, 8.0);
        s.spacing.item_spacing = Vec2::new(10.0, 8.0);
        s.spacing.slider_width = 220.0;
        s.spacing.scroll.bar_width = 6.0;
        s.text_styles.insert(egui::TextStyle::Body, regular(14.5));
        s.text_styles.insert(egui::TextStyle::Button, semibold(14.5));
        s.text_styles.insert(egui::TextStyle::Small, regular(12.0));
        s.text_styles.insert(egui::TextStyle::Heading, bold(28.0));
        s.text_styles.insert(egui::TextStyle::Monospace, FontId::monospace(12.0));
        s.animation_time = 0.18;
    });
}

// ---------------------------------------------------------------------------------------------
// The backdrop.

/// A vertical gradient through `stops` (position 0..1, colour) across `rect`.
pub fn vgradient(painter: &egui::Painter, rect: Rect, stops: &[(f32, Color32)]) {
    let mut mesh = Mesh::default();
    for (i, (t, c)) in stops.iter().enumerate() {
        let y = rect.top() + rect.height() * t;
        mesh.colored_vertex(Pos2::new(rect.left(), y), *c);
        mesh.colored_vertex(Pos2::new(rect.right(), y), *c);
        if i > 0 {
            let k = (i as u32 - 1) * 2;
            mesh.add_triangle(k, k + 1, k + 2);
            mesh.add_triangle(k + 1, k + 2, k + 3);
        }
    }
    painter.add(Shape::mesh(mesh));
}

/// A soft round glow: full colour at the centre fading to nothing at `r`.
pub fn radial(painter: &egui::Painter, c: Pos2, r: f32, color: Color32) {
    let mut mesh = Mesh::default();
    mesh.colored_vertex(c, color);
    let n = 48;
    for i in 0..=n {
        let a = i as f32 / n as f32 * std::f32::consts::TAU;
        mesh.colored_vertex(c + Vec2::new(a.cos(), a.sin()) * r, Color32::TRANSPARENT);
    }
    for i in 1..=n as u32 {
        mesh.add_triangle(0, i, i + 1);
    }
    painter.add(Shape::mesh(mesh));
}

/// A small fast hash, for the skyline's fixed randomness.
fn hash(i: u32) -> f32 {
    let mut x = i.wrapping_mul(0x9E37_79B9) ^ 0x85EB_CA6B;
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    (x & 0xFFFF) as f32 / 65535.0
}

/// One palm: a curved trunk and fronds of leaflets, swaying by `sway`.
fn palm(painter: &egui::Painter, base: Pos2, height: f32, lean: f32, sway: f32, color: Color32) {
    // The trunk: a tapering strip along a curve.
    let steps = 18;
    let mut left = Vec::new();
    let mut right = Vec::new();
    let mut top = base;
    for i in 0..=steps {
        let s = i as f32 / steps as f32;
        let x = base.x + lean * height * s * s + sway * height * 0.04 * s * s;
        let y = base.y - height * s;
        let w = height * (0.035 - 0.018 * s);
        left.push(Pos2::new(x - w, y));
        right.push(Pos2::new(x + w, y));
        top = Pos2::new(x, y);
    }
    right.reverse();
    left.extend(right);
    // A trunk is not convex when it bends: drawn as quads.
    let n = steps + 1;
    for i in 0..steps {
        let q = vec![left[i], left[i + 1], left[2 * n - 2 - i], left[2 * n - 1 - i]];
        painter.add(Shape::convex_polygon(q, color, Stroke::NONE));
    }
    // Fronds.
    let fronds = [-2.9f32, -2.45, -2.0, -1.45, -1.0, -0.55, -0.15, -3.3];
    for (k, a0) in fronds.iter().enumerate() {
        let a0 = a0 + sway * 0.05 * (1.0 + k as f32 * 0.1);
        let len = height * (0.42 + 0.08 * hash(k as u32 + 7));
        let droop = if a0.cos() > 0.0 { 0.9 } else { -0.9 };
        let mut prev = top;
        let segs = 14;
        for j in 1..=segs {
            let s = j as f32 / segs as f32;
            let a = a0 + droop * s * s;
            let p = Pos2::new(top.x + a.cos() * len * s, top.y + a.sin() * len * s + len * 0.35 * s * s);
            let leaf = height * 0.07 * (1.0 - s) + 1.0;
            let normal = Vec2::new(-(p.y - prev.y), p.x - prev.x).normalized();
            for side in [-1.0f32, 1.0] {
                let tip = p + normal * leaf * side + (p - prev) * 0.6;
                painter.add(Shape::convex_polygon(vec![prev, p, tip], color, Stroke::NONE));
            }
            painter.line_segment([prev, p], Stroke::new(height * 0.008 + 1.0, color));
            prev = p;
        }
    }
}

/// The whole window's background: sky, sun, sea, skyline, palms and moving glows.
pub fn backdrop(painter: &egui::Painter, rect: Rect, t: f32, animate: bool) {
    let t = if animate { t } else { 0.0 };
    let horizon = rect.top() + rect.height() * 0.64;
    let sky = Rect::from_min_max(rect.min, Pos2::new(rect.right(), horizon));
    vgradient(
        painter,
        sky,
        &[
            (0.0, Color32::from_rgb(9, 5, 30)),
            (0.35, Color32::from_rgb(36, 10, 78)),
            (0.62, Color32::from_rgb(104, 22, 112)),
            (0.82, Color32::from_rgb(214, 46, 128)),
            (0.94, Color32::from_rgb(255, 104, 110)),
            (1.0, Color32::from_rgb(255, 158, 96)),
        ],
    );
    // Stars, faint, in the top third.
    for i in 0..70 {
        let x = rect.left() + hash(i) * rect.width();
        let y = rect.top() + hash(i + 999) * rect.height() * 0.35;
        let tw = 0.35 + 0.35 * ((t * 1.3 + i as f32).sin() * 0.5 + 0.5);
        painter.circle_filled(Pos2::new(x, y), 0.6 + hash(i + 77), alpha(Color32::WHITE, tw * 0.6));
    }
    // The sun: a disc of sunset colours, cut by bands below its middle.
    let r = rect.height().min(rect.width()) * 0.19;
    let sc = Pos2::new(rect.left() + rect.width() * 0.68, horizon - r * 0.35);
    radial(painter, sc, r * 3.2, alpha(PINK, 0.20 + 0.04 * (t * 0.7).sin()));
    radial(painter, sc, r * 1.7, alpha(SUN, 0.22));
    let rows = 64;
    for i in 0..rows {
        let y0 = sc.y - r + 2.0 * r * i as f32 / rows as f32;
        let y1 = y0 + 2.0 * r / rows as f32 + 0.6;
        if y1 > horizon {
            break;
        }
        let f = i as f32 / rows as f32;
        // Bands, wider towards the bottom, drifting down slowly.
        if f > 0.5 {
            let phase = ((f - 0.5) * 22.0 + t * 0.6).fract();
            if phase < 0.18 + (f - 0.5) * 0.9 {
                continue;
            }
        }
        let dy = ((y0 + y1) / 2.0 - sc.y).abs().min(r);
        let half = (r * r - dy * dy).sqrt();
        let c = if f < 0.5 { mix(GOLD, SUN, f * 2.0) } else { mix(SUN, PINK, (f - 0.5) * 2.0) };
        painter.rect_filled(Rect::from_min_max(Pos2::new(sc.x - half, y0), Pos2::new(sc.x + half, y1)), Rounding::ZERO, c);
    }
    // The sea.
    let sea = Rect::from_min_max(Pos2::new(rect.left(), horizon), rect.max);
    vgradient(painter, sea, &[(0.0, Color32::from_rgb(70, 18, 96)), (0.25, Color32::from_rgb(30, 10, 62)), (1.0, Color32::from_rgb(8, 4, 24))]);
    // The sun's reflection: shimmering streaks under it.
    for i in 0..26 {
        let f = i as f32 / 26.0;
        let y = horizon + 4.0 + f * f * sea.height() * 0.9;
        let w = r * (1.1 - f * 0.5) * (0.6 + 0.4 * ((t * 1.7 + i as f32 * 1.3).sin() * 0.5 + 0.5));
        let x = sc.x + (t * 0.9 + i as f32).sin() * 6.0 * f;
        let c = mix(GOLD, PINK, f);
        painter.rect_filled(Rect::from_center_size(Pos2::new(x, y), Vec2::new(w * 2.0, 1.5 + f * 2.5)), Rounding::same(2.0), alpha(c, 0.55 * (1.0 - f)));
    }
    // A neon horizon line.
    painter.line_segment([Pos2::new(rect.left(), horizon), Pos2::new(rect.right(), horizon)], Stroke::new(1.5_f32, alpha(PINK, 0.55)));
    // The skyline on the left: towers with stepped tops and a few lit windows.
    let city = Color32::from_rgb(20, 8, 44);
    let mut x = rect.left() - 10.0;
    let mut i = 0u32;
    while x < rect.left() + rect.width() * 0.52 {
        let w = 26.0 + 46.0 * hash(i);
        let h = rect.height() * (0.06 + 0.16 * hash(i + 31)) * (1.0 - (x - rect.left()) / rect.width() * 0.9);
        let b = Rect::from_min_max(Pos2::new(x, horizon - h), Pos2::new(x + w, horizon + 1.0));
        painter.rect_filled(b, Rounding::ZERO, city);
        if hash(i + 5) > 0.45 {
            let step = Rect::from_min_max(Pos2::new(x + w * 0.2, horizon - h - h * 0.12), Pos2::new(x + w * 0.8, horizon - h));
            painter.rect_filled(step, Rounding::ZERO, city);
        }
        for k in 0..((h / 9.0) as u32).min(18) {
            for c in 0..((w / 9.0) as u32) {
                let id = i * 997 + k * 31 + c;
                if hash(id) > 0.86 {
                    let p = Pos2::new(x + 5.0 + c as f32 * 9.0, horizon - 8.0 - k as f32 * 9.0);
                    let col = if hash(id + 3) > 0.5 { CYAN } else { GOLD };
                    let on = 0.35 + 0.25 * ((t * 0.5 + id as f32).sin() * 0.5 + 0.5);
                    painter.rect_filled(Rect::from_min_size(p, Vec2::new(2.5, 3.0)), Rounding::ZERO, alpha(col, on));
                }
            }
        }
        x += w + 2.0 + 10.0 * hash(i + 11);
        i += 1;
    }
    // Moving neon glows: the "liquid" light behind the glass.
    for (k, (col, ax, ay, sp)) in [(PINK, 0.20, 0.30, 0.11f32), (CYAN, 0.80, 0.22, 0.08), (VIOLET, 0.50, 0.75, 0.06)].iter().enumerate() {
        let c = Pos2::new(
            rect.left() + rect.width() * (ax + 0.10 * (t * sp + k as f32).sin()),
            rect.top() + rect.height() * (ay + 0.08 * (t * sp * 1.3 + k as f32 * 2.0).cos()),
        );
        radial(painter, c, rect.width().max(rect.height()) * 0.33, alpha(*col, 0.13));
    }
    // Palms, in silhouette, swaying.
    let palm_c = Color32::from_rgb(10, 4, 26);
    let s = (t * 0.6).sin();
    palm(painter, Pos2::new(rect.left() + rect.width() * 0.05, rect.bottom() + 10.0), rect.height() * 0.78, 0.18, s, palm_c);
    palm(painter, Pos2::new(rect.left() + rect.width() * 0.13, rect.bottom() + 30.0), rect.height() * 0.58, 0.32, s * 0.8, palm_c);
    palm(painter, Pos2::new(rect.right() - rect.width() * 0.04, rect.bottom() + 20.0), rect.height() * 0.72, -0.22, -s, palm_c);
    // A veil, so glass and text read over the picture.
    painter.rect_filled(rect, Rounding::ZERO, alpha(NIGHT, 0.52));
}

// ---------------------------------------------------------------------------------------------
// Liquid glass.

/// A pane of dark frosted glass: a deep night fill that lets the scene show through faintly,
/// a thin rim brighter on top, a faint sheen at the top edge, and a soft shadow. `tint`
/// colours the glass a little.
pub fn glass_shapes(rect: Rect, round: f32, tint: Color32, strength: f32) -> Vec<Shape> {
    let r = Rounding::same(round);
    let mut out = Vec::new();
    for (grow, a) in [(18.0, 0.06), (10.0, 0.09), (4.0, 0.12)] {
        out.push(Shape::rect_filled(rect.expand(grow).translate(Vec2::new(0.0, 8.0)), Rounding::same(round + grow), alpha(Color32::BLACK, a)));
    }
    let base = mix(Color32::from_rgb(12, 7, 30), tint, 0.10);
    out.push(Shape::rect_filled(rect, r, alpha(base, (0.70 * strength).min(0.92))));
    // The sheen: a faint light across the top edge.
    let sheen = Rect::from_min_max(rect.min, Pos2::new(rect.right(), rect.top() + rect.height().min(90.0) * 0.5));
    out.push(Shape::mesh(vmesh(sheen, round, alpha(Color32::WHITE, 0.045), alpha(Color32::WHITE, 0.0))));
    out.push(Shape::rect_stroke(rect, r, Stroke::new(1.0_f32, alpha(Color32::WHITE, 0.08))));
    out.push(Shape::line_segment(
        [Pos2::new(rect.left() + round, rect.top() + 0.5), Pos2::new(rect.right() - round, rect.top() + 0.5)],
        Stroke::new(1.0_f32, alpha(Color32::WHITE, 0.18)),
    ));
    out
}

/// A vertical gradient inside the top corners' rounding (a sheen).
pub fn vmesh(rect: Rect, round: f32, top: Color32, bottom: Color32) -> Mesh {
    let mut m = Mesh::default();
    let inset = round * 0.55;
    m.colored_vertex(Pos2::new(rect.left() + inset, rect.top()), top);
    m.colored_vertex(Pos2::new(rect.right() - inset, rect.top()), top);
    m.colored_vertex(Pos2::new(rect.left(), rect.bottom()), bottom);
    m.colored_vertex(Pos2::new(rect.right(), rect.bottom()), bottom);
    m.add_triangle(0, 1, 2);
    m.add_triangle(1, 2, 3);
    m
}

pub fn glass_at(painter: &egui::Painter, rect: Rect, round: f32, tint: Color32, strength: f32) {
    painter.extend(glass_shapes(rect, round, tint, strength));
}

/// A glass card around `body`, as wide as there is room.
pub fn card<R>(ui: &mut Ui, body: impl FnOnce(&mut Ui) -> R) -> R {
    card_tinted(ui, VIOLET, body)
}

pub fn card_tinted<R>(ui: &mut Ui, tint: Color32, body: impl FnOnce(&mut Ui) -> R) -> R {
    panel(ui, tint, 20.0, 0.0, egui::Margin::same(20.0), body).0
}

/// A glass panel of at least `min_height`, its glass painted behind what `body` draws; the
/// space it takes is reserved in the layout (nothing after it overlaps it).
pub fn panel<R>(ui: &mut Ui, tint: Color32, round: f32, min_height: f32, margin: egui::Margin, body: impl FnOnce(&mut Ui) -> R) -> (R, Rect) {
    let behind = ui.painter().add(Shape::Noop);
    let out = egui::Frame::none().inner_margin(margin).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.set_min_height((min_height - margin.top - margin.bottom).max(0.0));
        body(ui)
    });
    ui.painter().set(behind, Shape::Vec(glass_shapes(out.response.rect, round, tint, 1.0)));
    (out.inner, out.response.rect)
}

/// Text with a soft neon glow behind it.
pub fn glow_text(painter: &egui::Painter, pos: Pos2, anchor: Align2, text: &str, font: FontId, color: Color32, glow: Color32) {
    for (d, a) in [(3.0, 0.05), (2.0, 0.07), (1.0, 0.10)] {
        for off in [Vec2::new(d, 0.0), Vec2::new(-d, 0.0), Vec2::new(0.0, d), Vec2::new(0.0, -d)] {
            painter.text(pos + off, anchor, text, font.clone(), alpha(glow, a));
        }
    }
    painter.text(pos, anchor, text, font, color);
}

// ---------------------------------------------------------------------------------------------
// Controls.

/// The big call to action: a pill of deep neon colour (pink into violet), a soft glow under
/// it, a light that drifts across, crisp white text.
pub fn liquid_button(ui: &mut Ui, text: &str, color: Color32, size: Vec2, t: f32) -> Response {
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let hover = ui.ctx().animate_bool(response.id, response.hovered());
    let press = ui.ctx().animate_bool(response.id.with("p"), response.is_pointer_button_down_on());
    let rect = rect.shrink(2.0 * press);
    let painter = ui.painter();
    let round = rect.height() / 2.0;
    for (grow, a) in [(14.0, 0.05), (7.0, 0.09), (3.0, 0.14)] {
        painter.rect_filled(rect.expand(grow).translate(Vec2::new(0.0, 4.0)), Rounding::same(round + grow), alpha(color, a * (0.6 + 0.6 * hover)));
    }
    let left = mix(color, Color32::BLACK, 0.18 - 0.1 * hover);
    let right = mix(mix(color, VIOLET, 0.55), Color32::BLACK, 0.22 - 0.1 * hover);
    painter.add(Shape::mesh(rounded_mesh(rect, round, left, right)));
    let clip = painter.with_clip_rect(rect.shrink(1.0));
    clip.add(Shape::mesh(vmesh(Rect::from_min_max(rect.min, Pos2::new(rect.right(), rect.center().y)), round, alpha(Color32::WHITE, 0.16), alpha(Color32::WHITE, 0.0))));
    let x = rect.left() + rect.width() * (((t * 0.25) % 1.8) - 0.4);
    radial(&clip, Pos2::new(x, rect.center().y), rect.height() * 0.9, alpha(Color32::WHITE, 0.07 + 0.05 * hover));
    painter.rect_stroke(rect, Rounding::same(round), Stroke::new(1.0_f32, alpha(Color32::WHITE, 0.22 + 0.2 * hover)));
    let font = display((size.y * 0.32).clamp(13.0, 23.0));
    painter.text(rect.center() + Vec2::new(0.0, 1.5), Align2::CENTER_CENTER, text, font.clone(), alpha(Color32::BLACK, 0.35));
    painter.text(rect.center(), Align2::CENTER_CENTER, text, font, Color32::WHITE);
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A glass pill button. `on` shows it chosen.
pub fn pill(ui: &mut Ui, text: &str, on: bool) -> Response {
    pill_colored(ui, text, on, PINK)
}

pub fn pill_colored(ui: &mut Ui, text: &str, on: bool, color: Color32) -> Response {
    let galley = ui.painter().layout_no_wrap(text.to_string(), semibold(14.0), Color32::WHITE);
    let size = galley.size() + Vec2::new(34.0, 16.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let hover = ui.ctx().animate_bool(response.id, response.hovered());
    let sel = ui.ctx().animate_bool(response.id.with("on"), on);
    let painter = ui.painter();
    let round = Rounding::same(size.y / 2.0);
    painter.rect_filled(rect, round, alpha(Color32::from_rgb(20, 10, 44), 0.75));
    painter.rect_filled(rect, round, alpha(Color32::WHITE, 0.04 + 0.05 * hover));
    if sel > 0.0 {
        painter.add(Shape::mesh(rounded_mesh(rect, size.y / 2.0, alpha(mix(color, Color32::BLACK, 0.2), 0.85 * sel), alpha(mix(VIOLET, Color32::BLACK, 0.25), 0.85 * sel))));
    }
    painter.rect_stroke(rect, round, Stroke::new(1.0_f32, mix(alpha(Color32::WHITE, 0.12 + 0.2 * hover), alpha(color, 0.9), sel)));
    painter.galley(rect.center() - galley.size() / 2.0, galley, Color32::WHITE);
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A sidebar entry: an icon, a label, an optional badge.
pub fn nav_item(ui: &mut Ui, icon: &str, label: &str, selected: bool, badge: Option<(&str, Color32)>) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 42.0), Sense::click());
    let hover = ui.ctx().animate_bool(response.id, response.hovered());
    let on = ui.ctx().animate_bool(response.id.with("sel"), selected);
    let painter = ui.painter();
    let round = Rounding::same(14.0);
    if on > 0.0 {
        let (a, b) = (alpha(mix(PINK, Color32::BLACK, 0.35), 0.55 * on), alpha(VIOLET, 0.08 * on));
        painter.add(Shape::mesh(rounded_mesh(rect, 14.0, a, b)));
        painter.rect_stroke(rect, round, Stroke::new(1.0_f32, alpha(PINK, 0.35 * on)));
        painter.rect_filled(Rect::from_min_size(Pos2::new(rect.left() + 3.0, rect.top() + 11.0), Vec2::new(3.0, rect.height() - 22.0)), Rounding::same(2.0), alpha(PINK, on));
    }
    if hover > 0.0 && on < 1.0 {
        painter.rect_filled(rect, round, alpha(Color32::WHITE, 0.07 * hover * (1.0 - on)));
    }
    let x = rect.left() + 16.0 + 3.0 * hover;
    painter.text(Pos2::new(x + 9.0, rect.center().y), Align2::CENTER_CENTER, icon, regular(16.0), mix(MUTED, Color32::WHITE, hover.max(on)));
    painter.text(Pos2::new(x + 30.0, rect.center().y), Align2::LEFT_CENTER, label, semibold(14.5), mix(SOFT, Color32::WHITE, hover.max(on)));
    if let Some((text, color)) = badge {
        let g = painter.layout_no_wrap(text.to_string(), semibold(11.0), Color32::WHITE);
        let b = Rect::from_center_size(Pos2::new(rect.right() - 14.0 - g.size().x / 2.0, rect.center().y), g.size() + Vec2::new(12.0, 4.0));
        painter.rect_filled(b, Rounding::same(b.height() / 2.0), color);
        painter.galley(b.center() - g.size() / 2.0, g, Color32::WHITE);
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A rounded rectangle filled with a left-to-right gradient.
pub fn rounded_mesh(rect: Rect, round: f32, left: Color32, right: Color32) -> Mesh {
    let mut m = Mesh::default();
    let r = round.min(rect.height() / 2.0).min(rect.width() / 2.0);
    let mut outline = Vec::new();
    let corners = [
        (Pos2::new(rect.right() - r, rect.top() + r), -90.0f32),
        (Pos2::new(rect.right() - r, rect.bottom() - r), 0.0),
        (Pos2::new(rect.left() + r, rect.bottom() - r), 90.0),
        (Pos2::new(rect.left() + r, rect.top() + r), 180.0),
    ];
    for (c, start) in corners {
        for k in 0..=6 {
            let a = (start + 90.0 * k as f32 / 6.0).to_radians();
            outline.push(c + Vec2::new(a.cos(), a.sin()) * r);
        }
    }
    let col = |p: Pos2| mix(left, right, (p.x - rect.left()) / rect.width().max(1.0));
    m.colored_vertex(rect.center(), col(rect.center()));
    for p in &outline {
        m.colored_vertex(*p, col(*p));
    }
    let n = outline.len() as u32;
    for i in 0..n {
        m.add_triangle(0, 1 + i, 1 + (i + 1) % n);
    }
    m
}

/// A small rounded label in a colour (a status).
pub fn chip(ui: &mut Ui, text: &str, color: Color32) {
    let g = ui.painter().layout_no_wrap(text.to_string(), semibold(11.5), mix(color, Color32::WHITE, 0.55));
    let size = g.size() + Vec2::new(20.0, 8.0);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, Rounding::same(size.y / 2.0), alpha(color, 0.18));
    p.rect_stroke(rect, Rounding::same(size.y / 2.0), Stroke::new(1.0_f32, alpha(color, 0.6)));
    p.circle_filled(Pos2::new(rect.left() + 9.0, rect.center().y), 2.5, color);
    p.galley(Pos2::new(rect.left() + 15.0, rect.center().y - g.size().y / 2.0), g, Color32::WHITE);
}

/// A progress bar of a real fraction (None: a moving band, "working", with no number made up).
pub fn bar(ui: &mut Ui, fraction: Option<f32>, height: f32, color: Color32, t: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), height), Sense::hover());
    bar_at(ui.painter(), rect, fraction, color, t);
}

pub fn bar_at(painter: &egui::Painter, rect: Rect, fraction: Option<f32>, color: Color32, t: f32) {
    let round = Rounding::same(rect.height() / 2.0);
    painter.rect_filled(rect, round, alpha(Color32::WHITE, 0.08));
    match fraction {
        Some(f) => {
            let w = rect.width() * f.clamp(0.0, 1.0);
            if w > 1.0 {
                let fill = Rect::from_min_size(rect.min, Vec2::new(w.max(rect.height()), rect.height()));
                painter.add(Shape::mesh(rounded_mesh(fill, rect.height() / 2.0, mix(color, VIOLET, 0.35), color)));
                // A light that runs along the filled part.
                let x = fill.left() + fill.width() * ((t * 0.5).fract());
                radial(&painter.with_clip_rect(fill), Pos2::new(x, fill.center().y), rect.height() * 3.0, alpha(Color32::WHITE, 0.28));
            }
        }
        None => {
            let w = rect.width() * 0.25;
            let x = rect.left() + (rect.width() - w) * ((t * 0.9).sin() * 0.5 + 0.5);
            let band = Rect::from_min_size(Pos2::new(x, rect.top()), Vec2::new(w, rect.height()));
            painter.add(Shape::mesh(rounded_mesh(band, rect.height() / 2.0, alpha(color, 0.2), color)));
        }
    }
}

/// A ring: `fraction` of a circle in `color` over a faint track (None: a spinning arc).
pub fn ring(painter: &egui::Painter, c: Pos2, r: f32, width: f32, fraction: Option<f32>, color: Color32, t: f32) {
    painter.circle_stroke(c, r, Stroke::new(width, alpha(Color32::WHITE, 0.10)));
    let (start, sweep) = match fraction {
        Some(f) => (-90.0f32, 360.0 * f.clamp(0.0, 1.0)),
        None => (t * 300.0 % 360.0, 100.0),
    };
    if sweep <= 0.5 {
        return;
    }
    let n = ((sweep / 6.0) as usize).max(2);
    let pts: Vec<Pos2> = (0..=n).map(|i| {
        let a = (start + sweep * i as f32 / n as f32).to_radians();
        c + Vec2::new(a.cos(), a.sin()) * r
    }).collect();
    painter.add(Shape::line(pts, Stroke::new(width, color)));
}

/// A live graph: the values as a filled line, newest on the right, `max` at the top.
pub fn sparkline(ui: &mut Ui, values: &std::collections::VecDeque<f32>, max: f32, color: Color32, height: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), height), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, Rounding::same(10.0), alpha(Color32::BLACK, 0.18));
    for k in 1..4 {
        let y = rect.top() + rect.height() * k as f32 / 4.0;
        p.line_segment([Pos2::new(rect.left() + 6.0, y), Pos2::new(rect.right() - 6.0, y)], Stroke::new(1.0_f32, alpha(Color32::WHITE, 0.05)));
    }
    if values.len() < 2 || max <= 0.0 {
        p.text(rect.center(), Align2::CENTER_CENTER, "collecting…", regular(12.0), MUTED);
        return;
    }
    let n = crate::monitor::HISTORY.max(values.len());
    let step = rect.width() / (n - 1) as f32;
    let x0 = rect.right() - step * (values.len() - 1) as f32;
    let pts: Vec<Pos2> = values
        .iter()
        .enumerate()
        .map(|(i, v)| Pos2::new(x0 + step * i as f32, rect.bottom() - 2.0 - (v / max).clamp(0.0, 1.0) * (rect.height() - 6.0)))
        .collect();
    let mut fill = Mesh::default();
    for p2 in &pts {
        fill.colored_vertex(*p2, alpha(color, 0.30));
        fill.colored_vertex(Pos2::new(p2.x, rect.bottom()), alpha(color, 0.0));
    }
    for i in 0..(pts.len() as u32 - 1) {
        let k = i * 2;
        fill.add_triangle(k, k + 1, k + 2);
        fill.add_triangle(k + 1, k + 2, k + 3);
    }
    p.add(Shape::mesh(fill));
    p.add(Shape::line(pts.clone(), Stroke::new(2.0_f32, color)));
    if let Some(last) = pts.last() {
        p.circle_filled(*last, 3.5, color);
        p.circle_filled(*last, 7.0, alpha(color, 0.25));
    }
}

/// A card's heading.
pub fn heading(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).font(semibold(17.0)).color(Color32::WHITE));
    ui.add_space(4.0);
}

/// A small caps label above a group.
pub fn overline(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text.to_uppercase()).font(semibold(11.0)).color(mix(MUTED, PINK, 0.35)).extra_letter_spacing(1.2));
}

/// A tile: a label, a big value, a line under it, and a colour mark.
pub fn tile(ui: &mut Ui, width: f32, label: &str, value: &str, sub: &str, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 92.0), Sense::hover());
    let p = ui.painter();
    glass_at(p, rect, 18.0, color, 0.9);
    p.circle_filled(Pos2::new(rect.left() + 18.0, rect.top() + 20.0), 4.0, color);
    p.circle_filled(Pos2::new(rect.left() + 18.0, rect.top() + 20.0), 8.0, alpha(color, 0.25));
    p.text(Pos2::new(rect.left() + 32.0, rect.top() + 20.0), Align2::LEFT_CENTER, label.to_uppercase(), semibold(10.5), MUTED);
    let v = p.layout(value.to_string(), bold(21.0), Color32::WHITE, rect.width() - 32.0);
    p.galley(Pos2::new(rect.left() + 16.0, rect.top() + 34.0), v, Color32::WHITE);
    p.text(Pos2::new(rect.left() + 16.0, rect.bottom() - 14.0), Align2::LEFT_CENTER, sub, regular(11.5), SOFT);
}

/// A row: a label and its detail on the left, a status chip on the right.
pub fn status_row(ui: &mut Ui, label: &str, detail: &str, chip_text: &str, color: Color32) {
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.set_max_width(ui.available_width() - 170.0);
            ui.label(RichText::new(label).font(semibold(14.0)).color(Color32::WHITE));
            if !detail.is_empty() {
                ui.label(RichText::new(detail).size(12.5).color(SOFT));
            }
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| chip(ui, chip_text, color));
    });
    ui.add_space(5.0);
}

/// A switch: a glass track with a sliding knob.
pub fn toggle(ui: &mut Ui, on: &mut bool) -> Response {
    let (rect, mut response) = ui.allocate_exact_size(Vec2::new(50.0, 28.0), Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    let t = ui.ctx().animate_bool(response.id, *on);
    let hover = ui.ctx().animate_bool(response.id.with("h"), response.hovered());
    let painter = ui.painter();
    let round = Rounding::same(14.0);
    painter.rect_filled(rect, round, mix(alpha(Color32::WHITE, 0.10), alpha(PINK, 0.9), t));
    painter.rect_stroke(rect, round, Stroke::new(1.0_f32, alpha(Color32::WHITE, 0.25)));
    let x = egui::lerp(rect.left() + 14.0..=rect.right() - 14.0, t);
    painter.circle_filled(Pos2::new(x, rect.center().y + 1.0), 11.0, alpha(Color32::BLACK, 0.25));
    painter.circle_filled(Pos2::new(x, rect.center().y), 10.0 + hover, Color32::WHITE);
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub fn toggle_row(ui: &mut Ui, label: &str, help: &str, on: &mut bool) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.set_max_width(ui.available_width() - 80.0);
            ui.label(RichText::new(label).font(semibold(14.0)).color(Color32::WHITE));
            ui.label(RichText::new(help).size(12.5).color(SOFT));
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            changed = toggle(ui, on).changed();
        });
    });
    ui.add_space(8.0);
    changed
}

/// A path text field; true when it was changed and left.
pub fn path_field(ui: &mut Ui, value: &mut String) -> bool {
    let response = ui.add(egui::TextEdit::singleline(value).desired_width(f32::INFINITY).margin(Vec2::new(12.0, 8.0)).hint_text("C:\\..."));
    response.lost_focus() || (response.changed() && !response.has_focus())
}

/// The fallback mark: a striped sunset disc.
pub fn mark(painter: &egui::Painter, center: Pos2, r: f32) {
    let steps = 24;
    for i in 0..steps {
        let t = i as f32 / (steps - 1) as f32;
        let y0 = center.y - r + 2.0 * r * i as f32 / steps as f32;
        let y1 = y0 + 2.0 * r / steps as f32 + 0.5;
        let c = if t < 0.5 { mix(SUN, PINK, t * 2.0) } else { mix(PINK, VIOLET, (t - 0.5) * 2.0) };
        let dy = ((y0 + y1) / 2.0 - center.y).abs().min(r);
        let half = (r * r - dy * dy).sqrt();
        let band = i > steps / 2 && (i - steps / 2) % 3 == 0;
        if !band {
            painter.rect_filled(Rect::from_min_max(Pos2::new(center.x - half, y0), Pos2::new(center.x + half, y1)), Rounding::ZERO, c);
        }
    }
}

/// The sidebar's top: the logo and the name.
pub fn brand(ui: &mut Ui, logo: Option<&egui::TextureHandle>) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 66.0), Sense::hover());
    let painter = ui.painter();
    let at = Rect::from_center_size(Pos2::new(rect.left() + 28.0, rect.center().y), Vec2::splat(48.0));
    painter.rect_filled(at.expand(5.0), Rounding::same(17.0), alpha(PINK, 0.10));
    match logo {
        Some(tex) => {
            let mut shape = egui::epaint::RectShape::filled(at, Rounding::same(13.0), Color32::WHITE);
            shape.fill_texture_id = tex.id();
            shape.uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
            painter.add(shape);
        }
        None => mark(painter, at.center(), 20.0),
    }
    glow_text(painter, Pos2::new(rect.left() + 62.0, rect.center().y - 8.0), Align2::LEFT_CENTER, "NonbigR", bold(23.0), Color32::WHITE, PINK);
    painter.text(Pos2::new(rect.left() + 63.0, rect.center().y + 15.0), Align2::LEFT_CENTER, format!("launcher {}", env!("CARGO_PKG_VERSION")), regular(11.5), MUTED);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mixing_reaches_both_ends() {
        assert_eq!(mix(PINK, CYAN, 0.0), PINK);
        assert_eq!(mix(PINK, CYAN, 1.0), CYAN);
        assert_eq!(alpha(PINK, 0.0).a(), 0);
    }

    #[test]
    fn the_skylines_randomness_is_fixed() {
        assert_eq!(hash(1), hash(1));
        assert!((0..100).map(hash).all(|v| (0.0..=1.0).contains(&v)));
    }

    #[test]
    fn a_gradient_pill_closes_its_outline() {
        let m = rounded_mesh(Rect::from_min_size(Pos2::ZERO, Vec2::new(100.0, 30.0)), 15.0, PINK, VIOLET);
        assert_eq!(m.indices.len() % 3, 0);
        assert!(m.vertices.len() > 20);
    }
}
