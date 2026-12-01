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
/// The flat look: the window, a surface on it, a raised surface (buttons, rows).
pub const BACKGROUND: Color32 = Color32::from_rgb(13, 12, 18);
pub const SURFACE: Color32 = Color32::from_rgb(22, 21, 29);
pub const SURFACE_HI: Color32 = Color32::from_rgb(31, 30, 40);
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

/// The whole window's background: a deep, nearly flat dark, a faint warm light at the top.
pub fn backdrop(painter: &egui::Painter, rect: Rect, t: f32, animate: bool) {
    let _ = (t, animate);
    painter.rect_filled(rect, Rounding::ZERO, BACKGROUND);
    let top = Rect::from_min_max(rect.min, Pos2::new(rect.right(), rect.top() + rect.height() * 0.45));
    painter.add(Shape::mesh(vmesh(top, 0.0, alpha(mix(PINK, VIOLET, 0.6), 0.06), alpha(BACKGROUND, 0.0))));
}

// ---------------------------------------------------------------------------------------------
// Surfaces.

/// A flat dark surface: a solid fill a step above the background, a hairline border and a
/// soft shadow under it. `tint` warms the border a little; no translucency, sheen or glow.
pub fn glass_shapes(rect: Rect, round: f32, tint: Color32, strength: f32) -> Vec<Shape> {
    let r = Rounding::same(round.min(16.0));
    let _ = strength;
    vec![
        Shape::rect_filled(rect.expand(1.0).translate(Vec2::new(0.0, 3.0)), r, alpha(Color32::BLACK, 0.28)),
        Shape::rect_filled(rect, r, SURFACE),
        Shape::rect_stroke(rect, r, Stroke::new(1.0_f32, mix(alpha(Color32::WHITE, 0.07), alpha(tint, 0.16), 0.3))),
    ]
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

/// The call to action: a flat button of solid accent colour, a little lighter on hover and
/// darker when pressed, crisp white text.
pub fn liquid_button(ui: &mut Ui, text: &str, color: Color32, size: Vec2, t: f32) -> Response {
    let _ = t;
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let hover = ui.ctx().animate_bool(response.id, response.hovered());
    let press = ui.ctx().animate_bool(response.id.with("p"), response.is_pointer_button_down_on());
    let painter = ui.painter();
    let round = Rounding::same(12.0);
    let fill = mix(mix(color, Color32::BLACK, 0.12), Color32::WHITE, 0.10 * hover - 0.0);
    let fill = mix(fill, Color32::BLACK, 0.15 * press);
    painter.rect_filled(rect, round, fill);
    let font = semibold((size.y * 0.3).clamp(13.0, 19.0));
    painter.text(rect.center(), Align2::CENTER_CENTER, text.to_uppercase(), font, Color32::WHITE);
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A glass pill button. `on` shows it chosen.
pub fn pill(ui: &mut Ui, text: &str, on: bool) -> Response {
    pill_colored(ui, text, on, PINK)
}

pub fn pill_colored(ui: &mut Ui, text: &str, on: bool, color: Color32) -> Response {
    let galley = ui.painter().layout_no_wrap(text.to_string(), semibold(13.5), Color32::WHITE);
    let size = galley.size() + Vec2::new(30.0, 16.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let hover = ui.ctx().animate_bool(response.id, response.hovered());
    let sel = ui.ctx().animate_bool(response.id.with("on"), on);
    let painter = ui.painter();
    let round = Rounding::same(10.0);
    painter.rect_filled(rect, round, mix(mix(SURFACE_HI, Color32::WHITE, 0.05 * hover), mix(color, Color32::BLACK, 0.2), sel));
    painter.rect_stroke(rect, round, Stroke::new(1.0_f32, alpha(Color32::WHITE, 0.08 + 0.08 * hover)));
    painter.galley(rect.center() - galley.size() / 2.0, galley, Color32::WHITE);
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// The icon rail's entry: a square button with the page's icon, an accent bar and a soft
/// gradient when it is the page shown, a dot for news, and the page's name on hover.
pub fn rail_item(ui: &mut Ui, icon: &str, label: &str, selected: bool, badge: Option<Color32>) -> Response {
    let size = Vec2::splat(52.0);
    let (rect, response) = ui.allocate_exact_size(Vec2::new(ui.available_width(), size.y), Sense::click());
    let rect = Rect::from_center_size(rect.center(), size);
    let hover = ui.ctx().animate_bool(response.id, response.hovered());
    let on = ui.ctx().animate_bool(response.id.with("sel"), selected);
    let painter = ui.painter();
    if on > 0.0 {
        painter.rect_filled(rect, Rounding::same(14.0), alpha(mix(PINK, Color32::BLACK, 0.55), on));
        let bar = Rect::from_min_size(Pos2::new(rect.left() - 12.0, rect.top() + 12.0), Vec2::new(4.0, rect.height() - 24.0));
        painter.rect_filled(bar, Rounding::same(2.0), alpha(PINK, on));
    }
    if hover > 0.0 && on < 1.0 {
        painter.rect_filled(rect, Rounding::same(16.0), alpha(Color32::WHITE, 0.08 * hover * (1.0 - on)));
    }
    painter.text(rect.center() - Vec2::new(0.0, 2.0 * hover), Align2::CENTER_CENTER, icon, regular(20.0), mix(MUTED, Color32::WHITE, hover.max(on)));
    if let Some(color) = badge {
        let at = rect.right_top() + Vec2::new(-10.0, 10.0);
        painter.circle_filled(at, 7.0, alpha(color, 0.25));
        painter.circle_filled(at, 4.0, color);
    }
    response.on_hover_text(label).on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// One line of a checklist: an icon in a rounded box, what it is and its detail, and on the
/// right its state as a coloured dot and word. The whole row is clickable.
pub fn check_row(ui: &mut Ui, icon: &str, label: &str, detail: &str, state: &str, color: Color32) -> Response {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 58.0), Sense::click());
    let hover = ui.ctx().animate_bool(response.id, response.hovered());
    let painter = ui.painter();
    painter.rect_filled(rect, Rounding::same(12.0), mix(SURFACE_HI, Color32::WHITE, 0.03 * hover));
    painter.rect_stroke(rect, Rounding::same(12.0), Stroke::new(1.0_f32, alpha(Color32::WHITE, 0.06 + 0.06 * hover)));
    let icon_box = Rect::from_center_size(Pos2::new(rect.left() + 32.0, rect.center().y), Vec2::splat(36.0));
    painter.rect_filled(icon_box, Rounding::same(10.0), alpha(color, 0.14));
    painter.text(icon_box.center(), Align2::CENTER_CENTER, icon, regular(16.0), mix(color, Color32::WHITE, 0.45));
    let x = rect.left() + 62.0;
    painter.text(Pos2::new(x, rect.center().y - 9.0), Align2::LEFT_CENTER, label, semibold(14.5), Color32::WHITE);
    let state_galley = painter.layout_no_wrap(state.to_string(), semibold(12.5), mix(color, Color32::WHITE, 0.25));
    let right = rect.right() - 18.0 - state_galley.size().x;
    let detail_width = (right - x - 24.0).max(40.0);
    let mut job = egui::text::LayoutJob::simple_singleline(detail.to_string(), regular(12.0), SOFT);
    job.wrap = egui::text::TextWrapping::truncate_at_width(detail_width);
    let detail_galley = painter.layout_job(job);
    painter.galley(Pos2::new(x, rect.center().y + 3.0), detail_galley, SOFT);
    painter.circle_filled(Pos2::new(right - 12.0, rect.center().y), 4.0, color);
    painter.circle_filled(Pos2::new(right - 12.0, rect.center().y), 8.0, alpha(color, 0.18));
    painter.galley(Pos2::new(right, rect.center().y - state_galley.size().y / 2.0), state_galley, Color32::WHITE);
    ui.add_space(6.0);
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A segmented control: one rounded track, the chosen segment filled. `Some(i)` when a
/// segment other than the chosen one is clicked.
pub fn segmented(ui: &mut Ui, options: &[&str], chosen: usize) -> Option<usize> {
    let widths: Vec<f32> = options.iter().map(|o| ui.painter().layout_no_wrap(o.to_string(), semibold(13.0), Color32::WHITE).size().x + 30.0).collect();
    let total = widths.iter().sum::<f32>() + 8.0;
    let (track, _) = ui.allocate_exact_size(Vec2::new(total, 40.0), Sense::hover());
    ui.painter().rect_filled(track, Rounding::same(12.0), SURFACE_HI);
    let mut x = track.left() + 4.0;
    let mut picked = None;
    for (i, (option, w)) in options.iter().zip(&widths).enumerate() {
        let seg = Rect::from_min_size(Pos2::new(x, track.top() + 4.0), Vec2::new(*w, track.height() - 8.0));
        let response = ui.interact(seg, ui.id().with(("segment", option)), Sense::click());
        let hover = ui.ctx().animate_bool(response.id, response.hovered());
        let on = ui.ctx().animate_bool(response.id.with("on"), i == chosen);
        let painter = ui.painter();
        if on > 0.0 {
            painter.rect_filled(seg, Rounding::same(9.0), alpha(mix(PINK, Color32::BLACK, 0.12), on));
        } else if hover > 0.0 {
            painter.rect_filled(seg, Rounding::same(9.0), alpha(Color32::WHITE, 0.07 * hover));
        }
        painter.text(seg.center(), Align2::CENTER_CENTER, *option, semibold(13.0), mix(SOFT, Color32::WHITE, on.max(hover)));
        if response.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() && i != chosen {
            picked = Some(i);
        }
        x += w;
    }
    picked
}

/// A compact meter for the top bar: a label, a short bar, the value.
pub fn top_meter(ui: &mut Ui, label: &str, value: Option<f32>, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(104.0, 30.0), Sense::hover());
    let painter = ui.painter();
    painter.text(Pos2::new(rect.left(), rect.top() + 8.0), Align2::LEFT_CENTER, label, semibold(10.5), MUTED);
    let shown = value.map_or("--".to_string(), |v| format!("{v:.0}%"));
    painter.text(Pos2::new(rect.right(), rect.top() + 8.0), Align2::RIGHT_CENTER, shown, semibold(11.5), Color32::WHITE);
    let track = Rect::from_min_size(Pos2::new(rect.left(), rect.bottom() - 8.0), Vec2::new(rect.width(), 5.0));
    painter.rect_filled(track, Rounding::same(3.0), alpha(Color32::WHITE, 0.08));
    if let Some(v) = value {
        let fill = Rect::from_min_size(track.min, Vec2::new(track.width() * (v / 100.0).clamp(0.0, 1.0), track.height()));
        painter.rect_filled(fill, Rounding::same(3.0), color);
    }
}

/// The rail's top: the logo alone, in its glow.
pub fn brand_mark(ui: &mut Ui, logo: Option<&egui::TextureHandle>) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 64.0), Sense::hover());
    let painter = ui.painter();
    let at = Rect::from_center_size(rect.center(), Vec2::splat(46.0));
    painter.circle_filled(at.center(), 34.0, alpha(PINK, 0.10));
    match logo {
        Some(tex) => {
            let mut shape = egui::epaint::RectShape::filled(at, Rounding::same(13.0), Color32::WHITE);
            shape.fill_texture_id = tex.id();
            shape.uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
            painter.add(shape);
        }
        None => mark(painter, at.center(), 19.0),
    }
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
    fn a_gradient_pill_closes_its_outline() {
        let m = rounded_mesh(Rect::from_min_size(Pos2::ZERO, Vec2::new(100.0, 30.0)), 15.0, PINK, VIOLET);
        assert_eq!(m.indices.len() % 3, 0);
        assert!(m.vertices.len() > 20);
    }
}
