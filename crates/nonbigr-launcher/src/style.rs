//! NonbigR's look, drawn in code: the colours of the theme in force (Settings → Appearance,
//! [`crate::theme`]), the backdrops (an aurora, a neon grid, a gradient, a plain colour or the
//! game's own art), cards of glass, solid, outline or neon, and the controls: the Orb, status
//! lights, tabs, the dock, the icons. No image of any game is drawn here; the game's own art is
//! only ever its own files. The type is NonbigR Display (our own slanted face, made from Poppins
//! by `tools/make_font.py`) for headings and buttons, and Poppins (SIL Open Font License) for
//! text.

use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, Ordering::Relaxed};

use eframe::egui::{
    self, Align2, Color32, FontFamily, FontId, Mesh, Pos2, Rect, Response, RichText, Rounding, Sense, Shape, Stroke, Ui, Vec2,
};

use crate::theme::{Look, Palette, THEMES};

// ---------------------------------------------------------------------------------------------
// The colours in force.

/// Good, needs a look, stopped: the same in every theme.
pub const GOOD: Color32 = Color32::from_rgb(53, 224, 161);
pub const WARN: Color32 = Color32::from_rgb(255, 200, 87);
pub const STOP: Color32 = Color32::from_rgb(255, 84, 112);

const FIRST: Palette = THEMES[0].palette;

const fn pack(c: Color32) -> u32 {
    u32::from_be_bytes(c.to_array())
}

/// The theme's colours as drawn now, in [`Palette`]'s order. Atomics, so every widget reads
/// them without a lock; [`set_palette`] changes them.
static LIVE: [AtomicU32; 12] = [
    AtomicU32::new(pack(FIRST.bg)),
    AtomicU32::new(pack(FIRST.surface)),
    AtomicU32::new(pack(FIRST.surface_hi)),
    AtomicU32::new(pack(FIRST.accent)),
    AtomicU32::new(pack(FIRST.accent2)),
    AtomicU32::new(pack(FIRST.accent3)),
    AtomicU32::new(pack(FIRST.warm)),
    AtomicU32::new(pack(FIRST.highlight)),
    AtomicU32::new(pack(FIRST.soft)),
    AtomicU32::new(pack(FIRST.muted)),
    AtomicU32::new(pack(FIRST.night)),
    AtomicU32::new(pack(FIRST.ink)),
];

fn live(i: usize) -> Color32 {
    let [r, g, b, a] = LIVE[i].load(Relaxed).to_be_bytes();
    Color32::from_rgba_premultiplied(r, g, b, a)
}

/// Puts a theme's colours in force.
pub fn set_palette(p: &Palette) {
    let all = [p.bg, p.surface, p.surface_hi, p.accent, p.accent2, p.accent3, p.warm, p.highlight, p.soft, p.muted, p.night, p.ink];
    for (slot, c) in LIVE.iter().zip(all) {
        slot.store(pack(c), Relaxed);
    }
}

/// The window.
pub fn bg() -> Color32 {
    live(0)
}

/// A card, and a raised surface on it (buttons, rows).
pub fn surface() -> Color32 {
    live(1)
}

pub fn surface_hi() -> Color32 {
    live(2)
}

/// The call to action, the page shown, selections.
pub fn accent() -> Color32 {
    live(3)
}

/// The second and third colours: glows, charts, the Orb's ring.
pub fn accent2() -> Color32 {
    live(4)
}

pub fn accent3() -> Color32 {
    live(5)
}

pub fn warm() -> Color32 {
    live(6)
}

/// The next step's line on the Play page.
pub fn highlight() -> Color32 {
    live(7)
}

/// Secondary and quiet text.
pub fn soft() -> Color32 {
    live(8)
}

pub fn muted() -> Color32 {
    live(9)
}

/// Veils and the darkest fills.
pub fn night() -> Color32 {
    live(10)
}

pub fn ink() -> Color32 {
    live(11)
}

// ---------------------------------------------------------------------------------------------
// The look's other knobs, in force the same way.

static ROUND: AtomicU32 = AtomicU32::new(16.0_f32.to_bits());
static CARDS: AtomicU8 = AtomicU8::new(0);
static MOTION: AtomicBool = AtomicBool::new(true);
static COMPACT: AtomicBool = AtomicBool::new(false);

/// Puts the look's roundness, cards and density in force, and whether things move.
pub fn set_knobs(look: &Look, motion: bool) {
    ROUND.store(look.roundness.to_bits(), Relaxed);
    CARDS.store(look.cards, Relaxed);
    MOTION.store(motion, Relaxed);
    COMPACT.store(look.compact, Relaxed);
}

/// A corner radius made for the default roundness (16), scaled to the one chosen.
pub fn round(base: f32) -> f32 {
    base * f32::from_bits(ROUND.load(Relaxed)) / 16.0
}

/// Whether anything moves (the animations switch, and not the lite mode).
pub fn motion() -> bool {
    MOTION.load(Relaxed)
}

pub fn compact() -> bool {
    COMPACT.load(Relaxed)
}

/// The room inside a card.
pub fn pad() -> f32 {
    if compact() { 14.0 } else { 20.0 }
}

/// The room between cards.
pub fn gap(ui: &mut Ui) {
    ui.add_space(if compact() { 9.0 } else { 14.0 });
}

/// Text that reads on a fill of this colour: near-black on a light fill, white on a dark one.
pub fn on(fill: Color32) -> Color32 {
    let l = 0.299 * fill.r() as f32 + 0.587 * fill.g() as f32 + 0.114 * fill.b() as f32;
    if l > 165.0 { Color32::from_rgb(16, 14, 24) } else { Color32::WHITE }
}

/// `a` moved `t` of the way to `b`, in premultiplied colour (so translucent colours mix right).
pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgba_premultiplied(l(a.r(), b.r()), l(a.g(), b.g()), l(a.b(), b.b()), l(a.a(), b.a()))
}

/// An opaque colour at `a` opacity.
pub fn alpha(c: Color32, a: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (a.clamp(0.0, 1.0) * 255.0) as u8)
}

// ---------------------------------------------------------------------------------------------
// Type.

pub fn regular(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}

pub fn semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("semibold".into()))
}

/// Headings and the wordmark: NonbigR Display Bold (`tools/make_font.py`), or Poppins SemiBold
/// with the slanted headings off.
pub fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("display".into()))
}

/// Buttons: NonbigR Display SemiBold, or Poppins SemiBold with the slanted headings off.
pub fn display(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("display-semibold".into()))
}

/// The faces. The slanted display faces are loaded only when they are used.
pub fn fonts(ctx: &egui::Context, slanted: bool) {
    let mut fonts = egui::FontDefinitions::default();
    let mut faces: Vec<(&str, &'static [u8])> = vec![
        ("poppins", &include_bytes!("../assets/fonts/Poppins-Regular.ttf")[..]),
        ("poppins-semibold", &include_bytes!("../assets/fonts/Poppins-SemiBold.ttf")[..]),
    ];
    if slanted {
        faces.push(("nonbigr-display", &include_bytes!("../assets/fonts/NonbigRDisplay-Bold.ttf")[..]));
        faces.push(("nonbigr-display-semibold", &include_bytes!("../assets/fonts/NonbigRDisplay-SemiBold.ttf")[..]));
    }
    for (name, bytes) in faces {
        fonts.font_data.insert(name.into(), egui::FontData::from_static(bytes));
    }
    let fallback = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    let family = |first: &str| std::iter::once(first.to_string()).chain(fallback.iter().cloned()).collect::<Vec<_>>();
    let (heading, button) =
        if slanted { ("nonbigr-display", "nonbigr-display-semibold") } else { ("poppins-semibold", "poppins-semibold") };
    fonts.families.insert(FontFamily::Proportional, family("poppins"));
    fonts.families.insert(FontFamily::Name("semibold".into()), family("poppins-semibold"));
    fonts.families.insert(FontFamily::Name("display".into()), family(heading));
    fonts.families.insert(FontFamily::Name("display-semibold".into()), family(button));
    ctx.set_fonts(fonts);
}

/// egui's own widgets (text fields, sliders, menus) in the theme's colours, with the chosen
/// roundness, density and motion. Call after [`set_palette`] and [`set_knobs`].
pub fn visuals(ctx: &egui::Context) {
    let (a1, a3) = (accent(), accent3());
    let mut v = egui::Visuals::dark();
    v.panel_fill = Color32::TRANSPARENT;
    v.window_fill = alpha(ink(), 0.97);
    v.extreme_bg_color = alpha(mix(bg(), Color32::BLACK, 0.45), 0.8);
    v.faint_bg_color = alpha(Color32::WHITE, 0.04);
    v.selection.bg_fill = alpha(a1, 0.45);
    v.selection.stroke = Stroke::new(1.0_f32, a1);
    v.window_rounding = Rounding::same(round(22.0));
    v.menu_rounding = Rounding::same(round(10.0));
    v.hyperlink_color = accent2();
    v.slider_trailing_fill = true;
    let r = Rounding::same(round(12.0));
    for (w, fill, stroke) in [
        (&mut v.widgets.noninteractive, alpha(Color32::WHITE, 0.05), alpha(Color32::WHITE, 0.10)),
        (&mut v.widgets.inactive, alpha(Color32::WHITE, 0.08), alpha(Color32::WHITE, 0.16)),
        (&mut v.widgets.hovered, alpha(Color32::WHITE, 0.14), alpha(a1, 0.8)),
        (&mut v.widgets.active, alpha(a1, 0.7), a1),
        (&mut v.widgets.open, alpha(Color32::WHITE, 0.12), a3),
    ] {
        w.rounding = r;
        w.bg_fill = fill;
        w.weak_bg_fill = fill;
        w.bg_stroke = Stroke::new(1.0_f32, stroke);
    }
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, soft());
    v.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);
    v.widgets.hovered.fg_stroke = Stroke::new(1.5_f32, Color32::WHITE);
    v.widgets.active.fg_stroke = Stroke::new(1.5_f32, Color32::WHITE);
    ctx.set_visuals(v);
    let (tight, moving) = (compact(), motion());
    ctx.style_mut(|s| {
        s.spacing.button_padding = if tight { Vec2::new(10.0, 5.0) } else { Vec2::new(14.0, 8.0) };
        s.spacing.item_spacing = if tight { Vec2::new(8.0, 5.0) } else { Vec2::new(10.0, 8.0) };
        s.spacing.slider_width = 220.0;
        s.spacing.scroll.bar_width = 6.0;
        s.text_styles.insert(egui::TextStyle::Body, regular(if tight { 13.5 } else { 14.5 }));
        s.text_styles.insert(egui::TextStyle::Button, semibold(if tight { 13.5 } else { 14.5 }));
        s.text_styles.insert(egui::TextStyle::Small, regular(12.0));
        s.text_styles.insert(egui::TextStyle::Heading, bold(28.0));
        s.text_styles.insert(egui::TextStyle::Monospace, FontId::monospace(12.0));
        // No motion: every transition lands at once (egui takes 0 as "no animation").
        s.animation_time = if moving { 0.18 } else { 0.0 };
    });
}

// ---------------------------------------------------------------------------------------------
// The backdrops.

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

/// The whole window's background. `kind`: 0 aurora, 1 neon grid, 2 gradient, 3 solid, 4 the
/// game's art (`art`, darkened by `dim`; the aurora without it). `t` is the time (0 to hold
/// everything still).
pub fn backdrop(painter: &egui::Painter, rect: Rect, t: f32, kind: u8, art: Option<&egui::TextureHandle>, dim: f32) {
    match (kind, art) {
        (1, _) => grid(painter, rect, t),
        (2, _) => gradient(painter, rect),
        (3, _) => {
            painter.rect_filled(rect, Rounding::ZERO, bg());
        }
        (4, Some(tex)) => art_cover(painter, rect, tex, dim),
        _ => aurora(painter, rect, t),
    }
}

/// Three slow glows of the theme's colours over its ground.
fn aurora(painter: &egui::Painter, rect: Rect, t: f32) {
    painter.rect_filled(rect, Rounding::ZERO, bg());
    let (w, h) = (rect.width(), rect.height());
    let big = w.max(h);
    let at = |x: f32, y: f32| Pos2::new(rect.left() + w * x, rect.top() + h * y);
    radial(painter, at(0.18 + 0.07 * (t * 0.11).sin(), 0.12 + 0.05 * (t * 0.13).cos()), big * 0.55, alpha(accent(), 0.11));
    radial(painter, at(0.86 + 0.05 * (t * 0.09).cos(), 0.30 + 0.07 * (t * 0.07).sin()), big * 0.48, alpha(accent2(), 0.075));
    radial(painter, at(0.52 + 0.10 * (t * 0.05).sin(), 0.98), big * 0.62, alpha(accent3(), 0.10));
    let floor = Rect::from_min_max(Pos2::new(rect.left(), rect.top() + h * 0.55), rect.max);
    painter.add(Shape::mesh(vmesh(floor, 0.0, alpha(bg(), 0.0), alpha(bg(), 0.55))));
}

/// A night sky with stars, a striped sun on the horizon and a glowing floor grid that runs
/// towards you.
fn grid(painter: &egui::Painter, rect: Rect, t: f32) {
    let (a1, a2, a3) = (accent(), accent2(), accent3());
    let horizon = rect.top() + rect.height() * 0.58;
    let sky = Rect::from_min_max(rect.min, Pos2::new(rect.right(), horizon));
    painter.add(Shape::mesh(vmesh(sky, 0.0, mix(bg(), a3, 0.10), mix(bg(), a1, 0.22))));
    for i in 0..48u32 {
        let (x, y) = (hash(i * 2), hash(i * 2 + 1));
        let p = Pos2::new(rect.left() + rect.width() * x, rect.top() + (horizon - rect.top()) * y * 0.85);
        let twinkle = 0.5 + 0.5 * (t * (0.6 + x) + y * 9.0).sin();
        painter.circle_filled(p, 0.6 + 0.9 * hash(i + 97), alpha(Color32::WHITE, (0.10 + 0.35 * twinkle) * (1.0 - y)));
    }
    let r = rect.width().min(rect.height()) * 0.16;
    let sun_at = Pos2::new(rect.center().x, horizon - r * 0.32);
    radial(painter, sun_at, r * 2.4, alpha(a1, 0.16));
    sun(painter, sun_at, r, horizon);
    let floor = Rect::from_min_max(Pos2::new(rect.left(), horizon), rect.max);
    painter.add(Shape::mesh(vmesh(floor, 0.0, mix(bg(), a3, 0.18), mix(bg(), Color32::BLACK, 0.35))));
    let lines = painter.with_clip_rect(floor);
    let cx = rect.center().x;
    let spread = rect.width() / 9.0;
    for i in -14..=14 {
        let k = i as f32;
        lines.line_segment(
            [Pos2::new(cx + k * spread * 0.12, horizon), Pos2::new(cx + k * spread * 1.6, rect.bottom())],
            Stroke::new(1.0_f32, alpha(a2, 0.22)),
        );
    }
    let phase = (t * 0.22).fract();
    for k in 0..14 {
        let z = (k as f32 + phase) / 14.0;
        let y = horizon + (rect.bottom() - horizon) * z * z;
        lines.line_segment([Pos2::new(rect.left(), y), Pos2::new(rect.right(), y)], Stroke::new(1.0_f32, alpha(a2, 0.06 + 0.30 * z)));
    }
    painter.line_segment(
        [Pos2::new(rect.left(), horizon), Pos2::new(rect.right(), horizon)],
        Stroke::new(1.5_f32, alpha(mix(a1, warm(), 0.4), 0.8)),
    );
    radial(painter, Pos2::new(cx, horizon), rect.width() * 0.45, alpha(a1, 0.10));
}

/// A striped disc from the highlight colour down to the accent, cut at the horizon.
fn sun(painter: &egui::Painter, c: Pos2, r: f32, horizon: f32) {
    let steps = 32;
    for i in 0..steps {
        let y0 = c.y - r + 2.0 * r * i as f32 / steps as f32;
        if y0 >= horizon {
            break;
        }
        let y1 = (y0 + 2.0 * r / steps as f32 + 0.5).min(horizon);
        if i > steps / 2 && (i - steps / 2) % 3 == 0 {
            continue;
        }
        let dy = ((y0 + y1) / 2.0 - c.y).abs().min(r);
        let half = (r * r - dy * dy).sqrt();
        let u = i as f32 / (steps - 1) as f32;
        painter.rect_filled(
            Rect::from_min_max(Pos2::new(c.x - half, y0), Pos2::new(c.x + half, y1)),
            Rounding::ZERO,
            mix(highlight(), accent(), u),
        );
    }
}

/// The theme's colours in the corners, blended across the window.
fn gradient(painter: &egui::Painter, rect: Rect) {
    let base = bg();
    let mut m = Mesh::default();
    m.colored_vertex(rect.left_top(), mix(base, accent3(), 0.30));
    m.colored_vertex(rect.right_top(), mix(base, accent2(), 0.14));
    m.colored_vertex(rect.left_bottom(), mix(base, accent(), 0.20));
    m.colored_vertex(rect.right_bottom(), base);
    m.add_triangle(0, 1, 2);
    m.add_triangle(1, 2, 3);
    painter.add(Shape::mesh(m));
}

/// The game's art over the whole window, darkened so the words read.
fn art_cover(painter: &egui::Painter, rect: Rect, tex: &egui::TextureHandle, dim: f32) {
    painter.rect_filled(rect, Rounding::ZERO, bg());
    painter.add(cover(rect, tex, 0.0, Color32::WHITE));
    painter.rect_filled(rect, Rounding::ZERO, alpha(bg(), dim));
    let low = Rect::from_min_max(Pos2::new(rect.left(), rect.top() + rect.height() * 0.45), rect.max);
    painter.add(Shape::mesh(vmesh(low, 0.0, alpha(bg(), 0.0), alpha(bg(), 0.85))));
}

/// A texture filling `rect` without stretching (cut at the sides, or below), as a shape.
pub fn cover(rect: Rect, tex: &egui::TextureHandle, rounding: f32, tint: Color32) -> Shape {
    let size = tex.size_vec2();
    let image = size.x.max(1.0) / size.y.max(1.0);
    let frame = rect.width().max(1.0) / rect.height().max(1.0);
    let uv = if image > frame {
        let w = frame / image;
        Rect::from_min_max(Pos2::new(0.5 - w / 2.0, 0.0), Pos2::new(0.5 + w / 2.0, 1.0))
    } else {
        let h = image / frame;
        let top = (1.0 - h) * 0.3;
        Rect::from_min_max(Pos2::new(0.0, top), Pos2::new(1.0, top + h))
    };
    let mut shape = egui::epaint::RectShape::filled(rect, Rounding::same(rounding), tint);
    shape.fill_texture_id = tex.id();
    shape.uv = uv;
    shape.into()
}

/// A soft light under the pointer.
pub fn cursor_light(painter: &egui::Painter, at: Pos2) {
    radial(painter, at, 280.0, alpha(accent(), 0.07));
}

/// A number in 0..1 from `i`, the same every time (the stars' places).
fn hash(i: u32) -> f32 {
    let mut x = i.wrapping_mul(0x9E37_79B9) ^ 0x85EB_CA6B;
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    (x & 0xFFFF) as f32 / 65536.0
}

// ---------------------------------------------------------------------------------------------
// Surfaces.

/// A card's shapes in the chosen card style: glass (translucent, a sheen, a light edge), solid
/// (a flat fill and a hairline), outline (a line and a faint fill) or neon (a glowing edge in
/// `tint`). `radius` is scaled to the chosen roundness.
pub fn glass_shapes(rect: Rect, radius: f32, tint: Color32, strength: f32) -> Vec<Shape> {
    let r = round(radius);
    let rr = Rounding::same(r);
    let white = |a: f32| alpha(Color32::WHITE, a);
    let shadow = Shape::rect_filled(rect.expand(1.0).translate(Vec2::new(0.0, 4.0)), rr, alpha(Color32::BLACK, 0.26));
    match CARDS.load(Relaxed) {
        1 => vec![
            shadow,
            Shape::rect_filled(rect, rr, surface()),
            Shape::rect_stroke(rect, rr, Stroke::new(1.0_f32, mix(white(0.07), alpha(tint, 0.16), 0.3))),
        ],
        2 => vec![
            Shape::rect_filled(rect, rr, alpha(surface(), 0.30)),
            Shape::rect_stroke(rect, rr, Stroke::new(1.2_f32, alpha(mix(Color32::WHITE, tint, 0.55), 0.30))),
        ],
        3 => vec![
            Shape::rect_filled(rect, rr, alpha(surface(), 0.88)),
            Shape::rect_stroke(rect.expand(3.0), Rounding::same(r + 3.0), Stroke::new(6.0_f32, alpha(tint, 0.05 * strength))),
            Shape::rect_stroke(rect.expand(1.0), Rounding::same(r + 1.0), Stroke::new(3.0_f32, alpha(tint, 0.12 * strength))),
            Shape::rect_stroke(rect, rr, Stroke::new(1.2_f32, alpha(mix(tint, Color32::WHITE, 0.2), 0.85))),
        ],
        _ => vec![
            shadow,
            Shape::rect_filled(rect, rr, alpha(surface(), 0.74)),
            Shape::mesh(rounded_vmesh(rect, r, white(0.055 * strength), white(0.0))),
            Shape::rect_stroke(rect, rr, Stroke::new(1.0_f32, mix(white(0.10), alpha(tint, 0.30), 0.35))),
        ],
    }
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

/// A card around `body`, as wide as there is room.
pub fn card<R>(ui: &mut Ui, body: impl FnOnce(&mut Ui) -> R) -> R {
    card_tinted(ui, accent3(), body)
}

pub fn card_tinted<R>(ui: &mut Ui, tint: Color32, body: impl FnOnce(&mut Ui) -> R) -> R {
    panel(ui, tint, 20.0, 0.0, egui::Margin::same(pad()), body).0
}

/// A card of at least `min_height`, painted behind what `body` draws; the space it takes is
/// reserved in the layout (nothing after it overlaps it).
pub fn panel<R>(
    ui: &mut Ui,
    tint: Color32,
    round: f32,
    min_height: f32,
    margin: egui::Margin,
    body: impl FnOnce(&mut Ui) -> R,
) -> (R, Rect) {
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

/// One line of text, cut with "…" to fit `width`; where it was drawn.
pub fn line_fit(painter: &egui::Painter, pos: Pos2, anchor: Align2, text: &str, font: FontId, color: Color32, width: f32) -> Rect {
    let mut job = egui::text::LayoutJob::simple_singleline(text.to_string(), font, color);
    job.wrap = egui::text::TextWrapping::truncate_at_width(width.max(8.0));
    let galley = painter.layout_job(job);
    let rect = anchor.anchor_size(pos, galley.size());
    painter.galley(rect.min, galley, color);
    rect
}

// ---------------------------------------------------------------------------------------------
// Icons, drawn as shapes (no icon font, nothing to load).

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Icon {
    Play,
    Library,
    Pulse,
    Cube,
    Gear,
    Doc,
    Info,
    Folder,
    Download,
    Spark,
    Stop,
}

/// `glyph` centred on `c`, about `2 × s` across.
pub fn icon(painter: &egui::Painter, glyph: Icon, c: Pos2, s: f32, color: Color32) {
    let line = Stroke::new((s * 0.2).max(1.4), color);
    let at = |x: f32, y: f32| c + Vec2::new(x, y) * s;
    match glyph {
        Icon::Play => {
            painter.add(Shape::convex_polygon(vec![at(-0.55, -0.8), at(0.85, 0.0), at(-0.55, 0.8)], color, Stroke::NONE));
        }
        Icon::Stop => {
            painter.rect_filled(Rect::from_center_size(c, Vec2::splat(1.4 * s)), Rounding::same(0.25 * s), color);
        }
        Icon::Library => {
            for (x, y) in [(-0.5, -0.5), (0.5, -0.5), (-0.5, 0.5), (0.5, 0.5)] {
                painter.rect_filled(Rect::from_center_size(at(x, y), Vec2::splat(0.78 * s)), Rounding::same(0.22 * s), color);
            }
        }
        Icon::Pulse => {
            painter.add(Shape::line(
                vec![at(-1.0, 0.1), at(-0.5, 0.1), at(-0.22, -0.75), at(0.18, 0.8), at(0.45, -0.15), at(1.0, -0.15)],
                line,
            ));
        }
        Icon::Cube => {
            let hex: Vec<Pos2> = (0..6)
                .map(|k| {
                    let a = (30.0 + 60.0 * k as f32).to_radians();
                    c + Vec2::new(a.cos(), a.sin()) * s
                })
                .collect();
            // From the middle to the lower, upper-left and upper-right corners.
            for k in [1, 3, 5] {
                painter.line_segment([c, hex[k]], line);
            }
            painter.add(Shape::closed_line(hex, line));
        }
        Icon::Gear => {
            for k in 0..8 {
                let a = (k as f32 * 45.0).to_radians();
                let d = Vec2::new(a.cos(), a.sin());
                painter.line_segment([c + d * 0.62 * s, c + d * s], Stroke::new(0.34 * s, color));
            }
            painter.circle_stroke(c, 0.55 * s, Stroke::new(0.3 * s, color));
        }
        Icon::Doc => {
            painter.rect_stroke(Rect::from_center_size(c, Vec2::new(1.45 * s, 1.85 * s)), Rounding::same(0.22 * s), line);
            for (y, w) in [(-0.4, 0.75), (0.0, 0.75), (0.4, 0.45)] {
                painter.line_segment([at(-0.37, y), at(-0.37 + w, y)], Stroke::new(line.width * 0.8, color));
            }
        }
        Icon::Info => {
            painter.circle_stroke(c, 0.95 * s, line);
            painter.circle_filled(at(0.0, -0.42), 0.13 * s, color);
            painter.line_segment([at(0.0, -0.1), at(0.0, 0.5)], line);
        }
        Icon::Folder => {
            painter.add(Shape::closed_line(
                vec![at(-1.0, -0.72), at(-0.3, -0.72), at(-0.12, -0.48), at(1.0, -0.48), at(1.0, 0.78), at(-1.0, 0.78)],
                line,
            ));
        }
        Icon::Download => {
            painter.line_segment([at(0.0, -0.95), at(0.0, 0.35)], line);
            painter.add(Shape::line(vec![at(-0.5, -0.1), at(0.0, 0.4), at(0.5, -0.1)], line));
            painter.line_segment([at(-0.85, 0.88), at(0.85, 0.88)], line);
        }
        Icon::Spark => {
            let mut m = Mesh::default();
            m.colored_vertex(c, color);
            for k in 0..=8 {
                let a = (k as f32 * 45.0 - 90.0).to_radians();
                let r = s * if k % 2 == 0 { 1.0 } else { 0.32 };
                m.colored_vertex(c + Vec2::new(a.cos(), a.sin()) * r, color);
            }
            for k in 1..=8u32 {
                m.add_triangle(0, k, k + 1);
            }
            painter.add(Shape::mesh(m));
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Controls.

/// The call to action: a button of solid colour with a sheen, a glow on hover and a slow light
/// passing over it; its words in the colour that reads on it.
pub fn liquid_button(ui: &mut Ui, text: &str, color: Color32, size: Vec2, t: f32) -> Response {
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let hover = ui.ctx().animate_bool(response.id, response.hovered());
    let press = ui.ctx().animate_bool(response.id.with("p"), response.is_pointer_button_down_on());
    let painter = ui.painter();
    let r = round(12.0);
    if hover > 0.0 {
        painter.rect_filled(rect.expand(3.0 * hover), Rounding::same(r + 3.0 * hover), alpha(color, 0.22 * hover));
    }
    let fill = mix(mix(color, Color32::BLACK, 0.10), Color32::WHITE, 0.10 * hover);
    let fill = mix(fill, Color32::BLACK, 0.15 * press);
    painter.rect_filled(rect, Rounding::same(r), fill);
    painter.add(Shape::mesh(rounded_vmesh(rect, r, alpha(Color32::WHITE, 0.16), alpha(Color32::WHITE, 0.0))));
    if motion() {
        let u = (t * 0.22).fract();
        let x = rect.left() + rect.width() * (u * 1.8 - 0.4);
        radial(&painter.with_clip_rect(rect), Pos2::new(x, rect.center().y), rect.height() * 0.9, alpha(Color32::WHITE, 0.10));
    }
    let font = display((size.y * 0.3).clamp(13.0, 19.0));
    line_fit(painter, rect.center(), Align2::CENTER_CENTER, &text.to_uppercase(), font, on(fill), rect.width() - 16.0);
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A pill button. `selected` shows it chosen.
pub fn pill(ui: &mut Ui, text: &str, selected: bool) -> Response {
    pill_colored(ui, text, selected, accent())
}

pub fn pill_colored(ui: &mut Ui, text: &str, selected: bool, color: Color32) -> Response {
    let galley = ui.painter().layout_no_wrap(text.to_string(), semibold(13.5), Color32::PLACEHOLDER);
    let room = if compact() { Vec2::new(22.0, 10.0) } else { Vec2::new(30.0, 16.0) };
    let size = galley.size() + room;
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let hover = ui.ctx().animate_bool(response.id, response.hovered());
    let sel = ui.ctx().animate_bool(response.id.with("on"), selected);
    let painter = ui.painter();
    let r = Rounding::same(round(10.0));
    let fill = mix(mix(surface_hi(), Color32::WHITE, 0.05 * hover), mix(color, Color32::BLACK, 0.2), sel);
    painter.rect_filled(rect, r, fill);
    painter.rect_stroke(rect, r, Stroke::new(1.0_f32, alpha(Color32::WHITE, 0.08 + 0.08 * hover)));
    painter.galley(rect.center() - galley.size() / 2.0, galley, on(fill));
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// The rail's entry: the page's icon over its name, a bar and a fill when it is the page shown,
/// a dot for news.
pub fn rail_item(ui: &mut Ui, glyph: Icon, label: &str, selected: bool, badge: Option<Color32>) -> Response {
    let h = if compact() { 54.0 } else { 62.0 };
    let (full, response) = ui.allocate_exact_size(Vec2::new(ui.available_width(), h), Sense::click());
    let rect = Rect::from_center_size(full.center(), Vec2::new(full.width().min(68.0) - 6.0, h - 6.0));
    let hover = ui.ctx().animate_bool(response.id, response.hovered());
    let sel = ui.ctx().animate_bool(response.id.with("sel"), selected);
    let painter = ui.painter();
    let a1 = accent();
    let r = Rounding::same(round(14.0));
    if sel > 0.0 {
        painter.rect_filled(rect, r, alpha(mix(a1, Color32::BLACK, 0.55), sel));
        let bar = Rect::from_min_size(Pos2::new(full.left(), rect.top() + 12.0), Vec2::new(3.0, rect.height() - 24.0));
        painter.rect_filled(bar, Rounding::same(1.5), alpha(a1, sel));
    }
    if hover > 0.0 && sel < 1.0 {
        painter.rect_filled(rect, r, alpha(Color32::WHITE, 0.07 * hover * (1.0 - sel)));
    }
    let tone = mix(muted(), Color32::WHITE, hover.max(sel));
    icon(painter, glyph, rect.center() - Vec2::new(0.0, 8.0 + 1.5 * hover), 8.5, tone);
    line_fit(painter, rect.center() + Vec2::new(0.0, 15.0), Align2::CENTER_CENTER, label, semibold(10.5), tone, rect.width() - 4.0);
    if let Some(color) = badge {
        let at = rect.right_top() + Vec2::new(-9.0, 9.0);
        painter.circle_filled(at, 7.0, alpha(color, 0.25));
        painter.circle_filled(at, 4.0, color);
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A segmented control: one rounded track, the chosen segment filled. `Some(i)` when a segment
/// other than the chosen one is clicked.
pub fn segmented(ui: &mut Ui, options: &[&str], chosen: usize) -> Option<usize> {
    let (room, h) = if compact() { (22.0, 34.0) } else { (30.0, 40.0) };
    let widths: Vec<f32> =
        options.iter().map(|o| ui.painter().layout_no_wrap(o.to_string(), semibold(13.0), Color32::WHITE).size().x + room).collect();
    let total = widths.iter().sum::<f32>() + 8.0;
    let (track, track_response) = ui.allocate_exact_size(Vec2::new(total, h), Sense::hover());
    ui.painter().rect_filled(track, Rounding::same(round(12.0)), surface_hi());
    let fill = mix(accent(), Color32::BLACK, 0.12);
    let mut x = track.left() + 4.0;
    let mut picked = None;
    for (i, (option, w)) in options.iter().zip(&widths).enumerate() {
        let seg = Rect::from_min_size(Pos2::new(x, track.top() + 4.0), Vec2::new(*w, track.height() - 8.0));
        let response = ui.interact(seg, track_response.id.with(i), Sense::click());
        let hover = ui.ctx().animate_bool(response.id, response.hovered());
        let sel = ui.ctx().animate_bool(response.id.with("on"), i == chosen);
        let painter = ui.painter();
        if sel > 0.0 {
            painter.rect_filled(seg, Rounding::same(round(9.0)), alpha(fill, sel));
        } else if hover > 0.0 {
            painter.rect_filled(seg, Rounding::same(round(9.0)), alpha(Color32::WHITE, 0.07 * hover));
        }
        let text = if sel > 0.5 { on(fill) } else { mix(soft(), Color32::WHITE, hover) };
        painter.text(seg.center(), Align2::CENTER_CENTER, *option, semibold(13.0), text);
        if response.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() && i != chosen {
            picked = Some(i);
        }
        x += w;
    }
    picked
}

/// Tabs along the top: icon and name (icons alone when they do not fit in `room`), an underline
/// that slides to the chosen one, a dot for news. `Some` when another tab is clicked.
pub fn tabs<T: Copy + PartialEq>(ui: &mut Ui, items: &[(T, Icon, &str, Option<Color32>)], chosen: T, room: f32) -> Option<T> {
    let font = semibold(13.5);
    let h = if compact() { 36.0 } else { 42.0 };
    let natural: Vec<f32> = items
        .iter()
        .map(|(_, _, label, _)| ui.painter().layout_no_wrap(label.to_string(), font.clone(), Color32::WHITE).size().x + 48.0)
        .collect();
    let icons_only = natural.iter().sum::<f32>() > room;
    let widths: Vec<f32> = if icons_only { vec![44.0; items.len()] } else { natural };
    let (strip, strip_response) = ui.allocate_exact_size(Vec2::new(widths.iter().sum::<f32>(), h), Sense::hover());
    let mut picked = None;
    let mut under = None;
    let mut x = strip.left();
    for (i, ((value, glyph, label, badge), w)) in items.iter().zip(&widths).enumerate() {
        let cell = Rect::from_min_size(Pos2::new(x, strip.top()), Vec2::new(*w, h));
        x += *w;
        let response = ui.interact(cell, strip_response.id.with(i), Sense::click());
        let hover = ui.ctx().animate_bool(response.id, response.hovered());
        let here = *value == chosen;
        if here {
            under = Some(cell);
        }
        let painter = ui.painter();
        if hover > 0.0 && !here {
            painter.rect_filled(cell.shrink2(Vec2::new(3.0, 5.0)), Rounding::same(round(10.0)), alpha(Color32::WHITE, 0.06 * hover));
        }
        let tone = if here { Color32::WHITE } else { mix(soft(), Color32::WHITE, hover) };
        if icons_only {
            icon(painter, *glyph, cell.center(), 8.0, tone);
        } else {
            icon(painter, *glyph, Pos2::new(cell.left() + 20.0, cell.center().y), 7.0, tone);
            painter.text(Pos2::new(cell.left() + 34.0, cell.center().y), Align2::LEFT_CENTER, *label, font.clone(), tone);
        }
        if let Some(color) = badge {
            painter.circle_filled(Pos2::new(cell.right() - 9.0, cell.top() + 9.0), 3.5, *color);
        }
        let response = if icons_only { response.on_hover_text(*label) } else { response };
        if response.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() && !here {
            picked = Some(*value);
        }
    }
    if let Some(cell) = under {
        let time = if motion() { 0.22 } else { 0.0 };
        let id = strip_response.id.with("under");
        let cx = ui.ctx().animate_value_with_time(id.with("x"), cell.center().x, time);
        let w = ui.ctx().animate_value_with_time(id.with("w"), cell.width() - 18.0, time);
        let line = Rect::from_center_size(Pos2::new(cx, strip.bottom() - 2.0), Vec2::new(w.max(8.0), 3.0));
        let painter = ui.painter();
        painter.rect_filled(line.expand(3.0), Rounding::same(4.0), alpha(accent(), 0.18));
        painter.rect_filled(line, Rounding::same(1.5), accent());
    }
    picked
}

/// A dock: one tile a page, the tiles under the pointer growing, the page's name above the
/// one pointed at, a dot under the page shown. `Some` when another page is clicked.
pub fn dock<T: Copy + PartialEq>(ui: &mut Ui, size: f32, items: &[(T, Icon, &str, Option<Color32>)], chosen: T) -> Option<T> {
    let n = items.len();
    let space = 10.0;
    let natural = n as f32 * size + n.saturating_sub(1) as f32 * space;
    let (area, area_response) = ui.allocate_exact_size(Vec2::new(natural + size * 1.4 + 32.0, size * 1.9 + 36.0), Sense::hover());
    let floor = area.bottom() - 14.0;
    let pointer = ui.input(|i| i.pointer.hover_pos()).filter(|p| area.contains(*p));
    let first = area.center().x - natural / 2.0 + size / 2.0;
    let scales: Vec<f32> = (0..n)
        .map(|i| match pointer {
            Some(p) if motion() => {
                let x = first + i as f32 * (size + space);
                1.0 + 0.4 * (1.0 - (p.x - x).abs() / (size * 2.2)).max(0.0)
            }
            _ => 1.0,
        })
        .collect();
    let total = scales.iter().map(|s| s * size).sum::<f32>() + n.saturating_sub(1) as f32 * space;
    let tray = Rect::from_min_max(
        Pos2::new(area.center().x - total / 2.0 - 14.0, floor - size - 18.0),
        Pos2::new(area.center().x + total / 2.0 + 14.0, floor + 6.0),
    );
    glass_at(ui.painter(), tray, 20.0, accent3(), 1.0);
    let mut x = area.center().x - total / 2.0;
    let mut picked = None;
    for (i, ((value, glyph, label, badge), s)) in items.iter().zip(&scales).enumerate() {
        let w = size * *s;
        let tile = Rect::from_min_size(Pos2::new(x, floor - 6.0 - w), Vec2::splat(w));
        x += w + space;
        let response = ui.interact(tile, area_response.id.with(i), Sense::click());
        let hover = ui.ctx().animate_bool(response.id, response.hovered());
        let here = *value == chosen;
        let painter = ui.painter();
        let fill = if here { mix(surface_hi(), accent(), 0.42) } else { mix(surface_hi(), Color32::WHITE, 0.06 * hover) };
        painter.rect_filled(tile, Rounding::same(round(w * 0.3)), fill);
        icon(painter, *glyph, tile.center(), w * 0.2, if here { on(fill) } else { mix(soft(), Color32::WHITE, hover) });
        if here {
            painter.circle_filled(Pos2::new(tile.center().x, floor + 1.0), 2.5, accent());
        }
        if let Some(color) = badge {
            painter.circle_filled(tile.right_top() + Vec2::new(-6.0, 6.0), 4.0, *color);
        }
        if hover > 0.01 {
            let g = painter.layout_no_wrap(label.to_string(), semibold(12.0), Color32::PLACEHOLDER);
            let tag = Rect::from_center_size(Pos2::new(tile.center().x, tile.top() - 16.0), g.size() + Vec2::new(16.0, 8.0));
            painter.rect_filled(tag, Rounding::same(round(8.0)), alpha(ink(), 0.95 * hover));
            painter.galley(tag.center() - g.size() / 2.0, g, Color32::WHITE.gamma_multiply(hover));
        }
        if response.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() && !here {
            picked = Some(*value);
        }
    }
    picked
}

/// A message that comes and goes: `fade` 1 shown, 0 gone. Clicked: dismissed.
pub fn toast(ui: &mut Ui, text: &str, width: f32, fade: f32) -> Response {
    let galley = ui.painter().layout(text.to_string(), regular(13.5), Color32::PLACEHOLDER, width - 64.0);
    let size = Vec2::new(width, galley.size().y.max(18.0) + 26.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let painter = ui.painter();
    let r = Rounding::same(round(14.0));
    let a1 = accent();
    painter.rect_filled(rect.translate(Vec2::new(0.0, 6.0)), r, alpha(Color32::BLACK, 0.3 * fade));
    painter.rect_filled(rect, r, alpha(ink(), 0.96 * fade));
    painter.rect_stroke(rect, r, Stroke::new(1.0_f32, alpha(a1, 0.55 * fade)));
    icon(painter, Icon::Spark, Pos2::new(rect.left() + 22.0, rect.center().y), 7.0, a1.gamma_multiply(fade));
    painter.galley(Pos2::new(rect.left() + 40.0, rect.center().y - galley.size().y / 2.0), galley, soft().gamma_multiply(fade));
    let x = Pos2::new(rect.right() - 18.0, rect.center().y);
    let tone = Stroke::new(1.5_f32, alpha(Color32::WHITE, 0.5 * fade));
    painter.line_segment([x + Vec2::new(-4.0, -4.0), x + Vec2::new(4.0, 4.0)], tone);
    painter.line_segment([x + Vec2::new(-4.0, 4.0), x + Vec2::new(4.0, -4.0)], tone);
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// The Orb, the Play page's one big button: a pulsing glow, a ring of the theme's three colours
/// turning slowly (or filling with `progress`), the next step's glyph and name in the middle.
pub fn orb(ui: &mut Ui, rect: Rect, label: &str, glyph: Icon, color: Color32, progress: Option<f32>, t: f32) -> Response {
    let response = ui.interact(rect, ui.id().with("orb"), Sense::click());
    let hover = ui.ctx().animate_bool(response.id, response.hovered());
    let press = ui.ctx().animate_bool(response.id.with("p"), response.is_pointer_button_down_on());
    let painter = ui.painter();
    let c = rect.center();
    let r = rect.width().min(rect.height()) / 2.0 * (1.0 - 0.03 * press);
    let pulse = if motion() { 0.5 + 0.5 * (t * 1.7).sin() } else { 0.5 };
    radial(painter, c, r * (1.3 + 0.08 * pulse + 0.08 * hover), alpha(color, 0.16 + 0.06 * pulse + 0.10 * hover));
    let width = r * 0.11;
    let ring_r = r * 0.86;
    painter.circle_stroke(c, ring_r, Stroke::new(width, alpha(Color32::WHITE, 0.07)));
    let (start, sweep) = match progress {
        Some(f) => (-90.0_f32, 360.0 * f.clamp(0.0, 1.0)),
        None => (if motion() { t * 40.0 } else { 0.0 }, 360.0),
    };
    if sweep > 0.5 {
        painter.add(Shape::mesh(arc_mesh(c, ring_r, width, start, sweep, [color, accent2(), accent3(), color])));
    }
    let inner = r * 0.72;
    painter.circle_filled(c, inner, mix(surface(), color, 0.14 + 0.10 * hover));
    radial(painter, c - Vec2::new(0.0, inner * 0.35), inner * 0.8, alpha(Color32::WHITE, 0.06 + 0.04 * hover));
    painter.circle_stroke(c, inner, Stroke::new(1.0_f32, alpha(color, 0.55)));
    icon(painter, glyph, c - Vec2::new(0.0, inner * 0.24), inner * 0.2, Color32::WHITE);
    let size = (inner * 0.17).clamp(11.0, 16.0);
    line_fit(painter, c + Vec2::new(0.0, inner * 0.30), Align2::CENTER_CENTER, label, display(size), Color32::WHITE, inner * 1.6);
    if let Some(f) = progress {
        painter.text(
            c + Vec2::new(0.0, inner * 0.58),
            Align2::CENTER_CENTER,
            format!("{:.0}%", f.clamp(0.0, 1.0) * 100.0),
            semibold(11.5),
            soft(),
        );
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A band round `c`: from `start` degrees through `sweep`, its colour running along `stops`.
fn arc_mesh(c: Pos2, r: f32, width: f32, start: f32, sweep: f32, stops: [Color32; 4]) -> Mesh {
    let n = ((sweep / 3.75).ceil() as u32).clamp(2, 96);
    let mut m = Mesh::default();
    for i in 0..=n {
        let u = i as f32 / n as f32;
        let a = (start + sweep * u).to_radians();
        let d = Vec2::new(a.cos(), a.sin());
        let col = along(&stops, u);
        m.colored_vertex(c + d * (r - width / 2.0), col);
        m.colored_vertex(c + d * (r + width / 2.0), col);
    }
    for i in 0..n {
        let k = i * 2;
        m.add_triangle(k, k + 1, k + 2);
        m.add_triangle(k + 1, k + 2, k + 3);
    }
    m
}

/// The colour `u` (0 to 1) of the way along four evenly placed stops.
fn along(stops: &[Color32; 4], u: f32) -> Color32 {
    let x = u.clamp(0.0, 1.0) * 3.0;
    let i = (x as usize).min(2);
    mix(stops[i], stops[i + 1], x - i as f32)
}

/// A status light: a lamp in `color` (blinking softly unless all is well), what it is and its
/// state. Clickable when there is something to do about it.
pub fn light(ui: &mut Ui, width: f32, label: &str, state: &str, color: Color32, clickable: bool, t: f32) -> Response {
    let h = if compact() { 52.0 } else { 62.0 };
    let sense = if clickable { Sense::click() } else { Sense::hover() };
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, h), sense);
    let hover = if clickable { ui.ctx().animate_bool(response.id, response.hovered()) } else { 0.0 };
    let painter = ui.painter();
    let r = Rounding::same(round(14.0));
    painter.rect_filled(rect, r, alpha(mix(surface_hi(), color, 0.06 + 0.05 * hover), 0.9));
    painter.rect_stroke(rect, r, Stroke::new(1.0_f32, alpha(color, 0.18 + 0.25 * hover)));
    let lamp = Pos2::new(rect.left() + 22.0, rect.center().y);
    let blink = if color != GOOD && motion() { 0.55 + 0.45 * (t * 2.6).sin().abs() } else { 1.0 };
    radial(painter, lamp, 18.0, alpha(color, 0.45 * blink));
    painter.circle_filled(lamp, 5.0, mix(color, Color32::WHITE, 0.25 * blink));
    let x = rect.left() + 40.0;
    let room = rect.right() - x - 10.0;
    line_fit(painter, Pos2::new(x, rect.center().y - 9.0), Align2::LEFT_CENTER, label, semibold(13.0), Color32::WHITE, room);
    line_fit(painter, Pos2::new(x, rect.center().y + 10.0), Align2::LEFT_CENTER, state, regular(11.5), mix(soft(), color, 0.25), room);
    if clickable { response.on_hover_cursor(egui::CursorIcon::PointingHand) } else { response }
}

/// A theme to pick: its three colours on its own ground, its name, a check when chosen.
pub fn swatch(ui: &mut Ui, name: &str, colors: [Color32; 3], back: Color32, chosen: bool) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(112.0, 74.0), Sense::click());
    let hover = ui.ctx().animate_bool(response.id, response.hovered());
    let painter = ui.painter();
    let r = Rounding::same(round(12.0));
    painter.rect_filled(rect, r, back);
    for (i, c) in colors.iter().enumerate() {
        let at = Pos2::new(rect.left() + 24.0 + i as f32 * 18.0, rect.top() + 26.0);
        painter.circle_filled(at, 11.0, *c);
        painter.circle_stroke(at, 11.0, Stroke::new(2.0_f32, back));
    }
    line_fit(
        painter,
        Pos2::new(rect.left() + 12.0, rect.bottom() - 15.0),
        Align2::LEFT_CENTER,
        name,
        semibold(12.5),
        Color32::WHITE,
        rect.width() - 24.0,
    );
    if chosen {
        painter.rect_stroke(rect, r, Stroke::new(2.0_f32, colors[0]));
        let at = Pos2::new(rect.right() - 15.0, rect.top() + 15.0);
        painter.circle_filled(at, 8.0, colors[0]);
        painter.add(Shape::line(
            vec![at + Vec2::new(-4.0, 0.0), at + Vec2::new(-1.0, 3.0), at + Vec2::new(4.0, -3.0)],
            Stroke::new(2.0_f32, on(colors[0])),
        ));
    } else {
        painter.rect_stroke(rect, r, Stroke::new(1.0_f32, alpha(Color32::WHITE, 0.08 + 0.14 * hover)));
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Small meters for the top bar: a label, the value and eight cells lit by it.
pub fn meter_bars(ui: &mut Ui, items: &[(&str, Option<f32>, Color32)]) {
    for &(label, value, color) in items {
        let (rect, _) = ui.allocate_exact_size(Vec2::new(64.0, 30.0), Sense::hover());
        let painter = ui.painter();
        painter.text(Pos2::new(rect.left(), rect.top() + 7.0), Align2::LEFT_CENTER, label, semibold(10.0), muted());
        let shown = value.map_or("--".to_string(), |v| format!("{v:.0}%"));
        painter.text(Pos2::new(rect.right(), rect.top() + 7.0), Align2::RIGHT_CENTER, shown, semibold(11.0), Color32::WHITE);
        let lit = value.map_or(0, |v| ((v / 100.0).clamp(0.0, 1.0) * 8.0).round() as usize);
        let w = (rect.width() - 7.0) / 8.0;
        for k in 0..8 {
            let cell = Rect::from_min_size(Pos2::new(rect.left() + k as f32 * (w + 1.0), rect.bottom() - 9.0), Vec2::new(w, 7.0));
            let fill = if k < lit { mix(color, Color32::WHITE, k as f32 / 16.0) } else { alpha(Color32::WHITE, 0.08) };
            painter.rect_filled(cell, Rounding::same(1.5), fill);
        }
    }
}

/// The rail's top: the logo alone, in its glow.
pub fn brand_mark(ui: &mut Ui, logo: Option<&egui::TextureHandle>) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 64.0), Sense::hover());
    let painter = ui.painter();
    let at = Rect::from_center_size(rect.center(), Vec2::splat(46.0));
    painter.circle_filled(at.center(), 34.0, alpha(accent(), 0.10));
    logo_at(painter, at, logo);
}

/// The top bar's brand: the logo and the name.
pub fn wordmark(ui: &mut Ui, logo: Option<&egui::TextureHandle>) {
    let name = ui.painter().layout_no_wrap("NonbigR".to_string(), bold(20.0), Color32::WHITE);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(44.0 + name.size().x, 40.0), Sense::hover());
    let painter = ui.painter();
    let at = Rect::from_center_size(Pos2::new(rect.left() + 17.0, rect.center().y), Vec2::splat(32.0));
    painter.circle_filled(at.center(), 24.0, alpha(accent(), 0.10));
    logo_at(painter, at, logo);
    painter.galley(Pos2::new(rect.left() + 42.0, rect.center().y - name.size().y / 2.0), name, Color32::WHITE);
}

/// NonbigR's logo in `rect` (the drawn mark without it).
pub fn logo_at(painter: &egui::Painter, rect: Rect, logo: Option<&egui::TextureHandle>) {
    match logo {
        Some(tex) => {
            let mut shape = egui::epaint::RectShape::filled(rect, Rounding::same(rect.width() * 0.28), Color32::WHITE);
            shape.fill_texture_id = tex.id();
            shape.uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
            painter.add(shape);
        }
        None => mark(painter, rect.center(), rect.width() * 0.42),
    }
}

/// A rounded rectangle filled with a colour that depends on the place.
fn rounded_fill(rect: Rect, round: f32, color: impl Fn(Pos2) -> Color32) -> Mesh {
    let mut m = Mesh::default();
    let r = round.min(rect.height() / 2.0).min(rect.width() / 2.0).max(0.0);
    let mut outline = Vec::with_capacity(28);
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
    m.colored_vertex(rect.center(), color(rect.center()));
    for p in &outline {
        m.colored_vertex(*p, color(*p));
    }
    let n = outline.len() as u32;
    for i in 0..n {
        m.add_triangle(0, 1 + i, 1 + (i + 1) % n);
    }
    m
}

/// A rounded rectangle filled with a left-to-right gradient.
pub fn rounded_mesh(rect: Rect, round: f32, left: Color32, right: Color32) -> Mesh {
    rounded_fill(rect, round, |p| mix(left, right, (p.x - rect.left()) / rect.width().max(1.0)))
}

/// A rounded rectangle filled with a top-to-bottom gradient.
pub fn rounded_vmesh(rect: Rect, round: f32, top: Color32, bottom: Color32) -> Mesh {
    rounded_fill(rect, round, |p| mix(top, bottom, (p.y - rect.top()) / rect.height().max(1.0)))
}

/// A small rounded label in a colour (a status).
pub fn chip(ui: &mut Ui, text: &str, color: Color32) {
    let g = ui.painter().layout_no_wrap(text.to_string(), semibold(11.5), mix(color, Color32::WHITE, 0.55));
    let size = g.size() + Vec2::new(20.0, 8.0);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let p = ui.painter();
    let r = Rounding::same(round(size.y / 2.0).min(size.y / 2.0));
    p.rect_filled(rect, r, alpha(color, 0.18));
    p.rect_stroke(rect, r, Stroke::new(1.0_f32, alpha(color, 0.6)));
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
                painter.add(Shape::mesh(rounded_mesh(fill, rect.height() / 2.0, mix(color, accent3(), 0.35), color)));
                if motion() {
                    // A light that runs along the filled part.
                    let x = fill.left() + fill.width() * ((t * 0.5).fract());
                    radial(&painter.with_clip_rect(fill), Pos2::new(x, fill.center().y), rect.height() * 3.0, alpha(Color32::WHITE, 0.28));
                }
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
    let pts: Vec<Pos2> = (0..=n)
        .map(|i| {
            let a = (start + sweep * i as f32 / n as f32).to_radians();
            c + Vec2::new(a.cos(), a.sin()) * r
        })
        .collect();
    painter.add(Shape::line(pts, Stroke::new(width, color)));
}

/// A live graph: the values as a filled line, newest on the right, `max` at the top.
pub fn sparkline(ui: &mut Ui, values: &std::collections::VecDeque<f32>, max: f32, color: Color32, height: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), height), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, Rounding::same(round(10.0)), alpha(Color32::BLACK, 0.18));
    for k in 1..4 {
        let y = rect.top() + rect.height() * k as f32 / 4.0;
        p.line_segment(
            [Pos2::new(rect.left() + 6.0, y), Pos2::new(rect.right() - 6.0, y)],
            Stroke::new(1.0_f32, alpha(Color32::WHITE, 0.05)),
        );
    }
    if values.len() < 2 || max <= 0.0 {
        p.text(rect.center(), Align2::CENTER_CENTER, "collecting…", regular(12.0), muted());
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
    ui.label(RichText::new(text.to_uppercase()).font(semibold(11.0)).color(mix(muted(), accent(), 0.35)).extra_letter_spacing(1.2));
}

/// A tile: a label, a big value, a line under it, and a colour mark.
pub fn tile(ui: &mut Ui, width: f32, label: &str, value: &str, sub: &str, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 92.0), Sense::hover());
    let p = ui.painter();
    glass_at(p, rect, 18.0, color, 0.9);
    p.circle_filled(Pos2::new(rect.left() + 18.0, rect.top() + 20.0), 4.0, color);
    p.circle_filled(Pos2::new(rect.left() + 18.0, rect.top() + 20.0), 8.0, alpha(color, 0.25));
    line_fit(
        p,
        Pos2::new(rect.left() + 32.0, rect.top() + 20.0),
        Align2::LEFT_CENTER,
        &label.to_uppercase(),
        semibold(10.5),
        muted(),
        rect.width() - 44.0,
    );
    let v = p.layout(value.to_string(), bold(21.0), Color32::WHITE, rect.width() - 32.0);
    p.galley(Pos2::new(rect.left() + 16.0, rect.top() + 34.0), v, Color32::WHITE);
    line_fit(p, Pos2::new(rect.left() + 16.0, rect.bottom() - 14.0), Align2::LEFT_CENTER, sub, regular(11.5), soft(), rect.width() - 28.0);
}

/// A row: a label and its detail on the left, a status chip on the right.
pub fn status_row(ui: &mut Ui, label: &str, detail: &str, chip_text: &str, color: Color32) {
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.set_max_width(ui.available_width() - 170.0);
            ui.label(RichText::new(label).font(semibold(14.0)).color(Color32::WHITE));
            if !detail.is_empty() {
                ui.label(RichText::new(detail).size(12.5).color(soft()));
            }
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| chip(ui, chip_text, color));
    });
    ui.add_space(5.0);
}

/// A switch: a track with a sliding knob.
pub fn toggle(ui: &mut Ui, value: &mut bool) -> Response {
    let (rect, mut response) = ui.allocate_exact_size(Vec2::new(50.0, 28.0), Sense::click());
    if response.clicked() {
        *value = !*value;
        response.mark_changed();
    }
    let t = ui.ctx().animate_bool(response.id, *value);
    let hover = ui.ctx().animate_bool(response.id.with("h"), response.hovered());
    let painter = ui.painter();
    let r = Rounding::same(14.0);
    painter.rect_filled(rect, r, mix(alpha(Color32::WHITE, 0.10), alpha(accent(), 0.9), t));
    painter.rect_stroke(rect, r, Stroke::new(1.0_f32, alpha(Color32::WHITE, 0.25)));
    let x = egui::lerp(rect.left() + 14.0..=rect.right() - 14.0, t);
    painter.circle_filled(Pos2::new(x, rect.center().y + 1.0), 11.0, alpha(Color32::BLACK, 0.25));
    painter.circle_filled(Pos2::new(x, rect.center().y), 10.0 + hover, Color32::WHITE);
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub fn toggle_row(ui: &mut Ui, label: &str, help: &str, value: &mut bool) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.set_max_width(ui.available_width() - 80.0);
            ui.label(RichText::new(label).font(semibold(14.0)).color(Color32::WHITE));
            ui.label(RichText::new(help).size(12.5).color(soft()));
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            changed = toggle(ui, value).changed();
        });
    });
    ui.add_space(if compact() { 4.0 } else { 8.0 });
    changed
}

/// A path text field; true when it was changed and left.
pub fn path_field(ui: &mut Ui, value: &mut String) -> bool {
    let response = ui.add(egui::TextEdit::singleline(value).desired_width(f32::INFINITY).margin(Vec2::new(12.0, 8.0)).hint_text("C:\\..."));
    response.lost_focus() || (response.changed() && !response.has_focus())
}

/// A folder path to type, with a Browse button that opens Windows' folder dialog
/// (`title` above its tree). True when the path changed.
pub fn folder_field(ui: &mut Ui, value: &mut String, title: &str) -> bool {
    ui.horizontal(|ui| {
        let browse = 104.0;
        let response = ui.add(
            egui::TextEdit::singleline(value)
                .desired_width((ui.available_width() - browse).max(120.0))
                .margin(Vec2::new(12.0, 8.0))
                .hint_text("C:\\..."),
        );
        let typed = response.lost_focus() || (response.changed() && !response.has_focus());
        let picked = pill(ui, "Browse...", false).clicked() && {
            match crate::system::pick_folder(title, value) {
                Some(p) => {
                    *value = p;
                    true
                }
                None => false,
            }
        };
        typed || picked
    })
    .inner
}

/// The fallback mark: a striped sunset disc in the theme's colours.
pub fn mark(painter: &egui::Painter, center: Pos2, r: f32) {
    let (a1, a3, w) = (accent(), accent3(), warm());
    let steps = 24;
    for i in 0..steps {
        let t = i as f32 / (steps - 1) as f32;
        let y0 = center.y - r + 2.0 * r * i as f32 / steps as f32;
        let y1 = y0 + 2.0 * r / steps as f32 + 0.5;
        let c = if t < 0.5 { mix(w, a1, t * 2.0) } else { mix(a1, a3, (t - 0.5) * 2.0) };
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

    const PINK: Color32 = Color32::from_rgb(255, 62, 165);
    const CYAN: Color32 = Color32::from_rgb(45, 226, 230);

    #[test]
    fn mixing_reaches_both_ends() {
        assert_eq!(mix(PINK, CYAN, 0.0), PINK);
        assert_eq!(mix(PINK, CYAN, 1.0), CYAN);
        assert_eq!(alpha(PINK, 0.0).a(), 0);
        // Mixed as stored (premultiplied): halfway to nothing halves every channel, alpha too.
        let w = alpha(Color32::WHITE, 0.5);
        assert_eq!(mix(w, Color32::TRANSPARENT, 0.5).to_array(), w.to_array().map(|x| (f32::from(x) / 2.0).round() as u8));
    }

    #[test]
    fn a_gradient_pill_closes_its_outline() {
        let m = rounded_mesh(Rect::from_min_size(Pos2::ZERO, Vec2::new(100.0, 30.0)), 15.0, PINK, CYAN);
        assert_eq!(m.indices.len() % 3, 0);
        assert!(m.vertices.len() > 20);
        assert!(m.is_valid());
    }

    #[test]
    fn the_orb_ring_and_the_spark_are_whole_meshes() {
        for (start, sweep) in [(0.0, 360.0), (-90.0, 1.0), (10.0, 200.0)] {
            assert!(arc_mesh(Pos2::ZERO, 50.0, 6.0, start, sweep, [PINK, CYAN, PINK, CYAN]).is_valid());
        }
        assert_eq!(along(&[PINK, CYAN, PINK, CYAN], 0.0), PINK);
        assert_eq!(along(&[PINK, CYAN, PINK, CYAN], 1.0), CYAN);
    }

    #[test]
    fn text_reads_on_light_and_dark_fills() {
        assert_eq!(on(Color32::BLACK), Color32::WHITE);
        assert_ne!(on(Color32::WHITE), Color32::WHITE);
    }

    #[test]
    fn a_theme_put_in_force_is_what_is_drawn() {
        let p = THEMES[2].palette;
        set_palette(&p);
        assert_eq!((bg(), accent(), ink()), (p.bg, p.accent, p.ink));
        set_palette(&THEMES[0].palette);
        assert_eq!(accent(), THEMES[0].palette.accent);
    }
}
