//! The launcher's look as the player sets it under Settings → Appearance: a theme of colours,
//! the backdrop, the cards, the navigation, roundness, size, density, motion, and a lite mode
//! that keeps the launcher's memory and redraws low. Saved with the other settings;
//! [`crate::style`] holds the colours in force, and everything that draws reads them there.

use eframe::egui::Color32;
use serde::{Deserialize, Serialize};

/// What the player chose. The choices are small numbers into the lists the Appearance page
/// shows, and the whole is read leniently ([`lenient`]): a value this launcher does not know
/// never fails the settings file.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Look {
    /// A theme's key ([`THEMES`]), or `custom` for the three colours below.
    pub theme: String,
    /// The custom theme's colours: buttons and highlights first, then the two glow colours.
    pub custom: [[u8; 3]; 3],
    /// 0 aurora, 1 neon grid, 2 gradient, 3 solid, 4 the game's own art.
    pub backdrop: u8,
    /// 0 glass, 1 solid, 2 outline, 3 neon.
    pub cards: u8,
    /// 0 a rail on the left, 1 tabs along the top, 2 a dock at the bottom.
    pub nav: u8,
    /// The cards' corner radius in pixels, 0 (square) to 28.
    pub roundness: f32,
    /// The interface's size, 0.8 to 1.5.
    pub scale: f32,
    /// Less room around and between things.
    pub compact: bool,
    /// Headings in NonbigR Display (slanted) rather than upright Poppins.
    pub slanted: bool,
    /// A soft light under the pointer.
    pub cursor_light: bool,
    /// The theme's colours drift slowly round the colour wheel.
    pub drift: bool,
    /// Processor, card and memory meters in the top bar.
    pub meters: bool,
    /// Brighter secondary text.
    pub contrast: bool,
    /// How much the game's art is darkened under the words, 0 to 0.9.
    pub dim: f32,
    /// The lightest launcher: no art kept in memory, no motion, a plain backdrop, few redraws.
    pub lite: bool,
}

impl Default for Look {
    fn default() -> Self {
        Look {
            theme: "neon".into(),
            custom: [[255, 62, 165], [45, 226, 230], [139, 92, 246]],
            backdrop: 0,
            cards: 0,
            nav: 0,
            roundness: 16.0,
            scale: 1.0,
            compact: false,
            slanted: true,
            cursor_light: true,
            drift: false,
            meters: true,
            contrast: false,
            dim: 0.55,
            lite: false,
        }
    }
}

impl Look {
    /// The look as it is drawn: every number in its range, and the lite mode's choices made
    /// (a solid backdrop, solid cards, no pointer light, no drift).
    pub fn effective(&self) -> Look {
        let mut l = self.clone();
        l.backdrop = l.backdrop.min(4);
        l.cards = l.cards.min(3);
        l.nav = l.nav.min(2);
        l.roundness = l.roundness.clamp(0.0, 28.0);
        l.scale = l.scale.clamp(0.8, 1.5);
        l.dim = l.dim.clamp(0.0, 0.9);
        if l.lite {
            l.backdrop = 3;
            if l.cards == 0 {
                l.cards = 1;
            }
            l.cursor_light = false;
            l.drift = false;
        }
        l
    }
}

/// Reads the saved look, or the default one when it cannot be read; the other settings are
/// kept either way.
pub fn lenient<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Look, D::Error> {
    let value = serde_json::Value::deserialize(d)?;
    Ok(serde_json::from_value(value).unwrap_or_default())
}

/// A theme's colours, by what they are for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
    /// The window.
    pub bg: Color32,
    /// A card on it, and a raised surface (buttons, rows).
    pub surface: Color32,
    pub surface_hi: Color32,
    /// The call to action, the chosen page, selections.
    pub accent: Color32,
    /// The second and third colours: glows, charts, the Orb's ring.
    pub accent2: Color32,
    pub accent3: Color32,
    pub warm: Color32,
    /// The next step's line on the Play page.
    pub highlight: Color32,
    /// Secondary and quiet text.
    pub soft: Color32,
    pub muted: Color32,
    /// The veil behind the update window, and the toast's fill.
    pub night: Color32,
    pub ink: Color32,
}

pub struct Theme {
    pub key: &'static str,
    pub name: &'static str,
    pub palette: Palette,
}

const fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

/// The themes, the first the default.
pub const THEMES: [Theme; 8] = [
    Theme {
        key: "neon",
        name: "Neon",
        palette: Palette {
            bg: rgb(13, 12, 18),
            surface: rgb(22, 21, 29),
            surface_hi: rgb(31, 30, 40),
            accent: rgb(255, 62, 165),
            accent2: rgb(45, 226, 230),
            accent3: rgb(139, 92, 246),
            warm: rgb(255, 159, 69),
            highlight: rgb(255, 214, 102),
            soft: rgb(222, 214, 245),
            muted: rgb(160, 150, 196),
            night: rgb(11, 6, 32),
            ink: rgb(18, 9, 40),
        },
    },
    Theme {
        key: "sunset",
        name: "Sunset",
        palette: Palette {
            bg: rgb(21, 11, 16),
            surface: rgb(33, 19, 26),
            surface_hi: rgb(45, 27, 35),
            accent: rgb(255, 94, 77),
            accent2: rgb(255, 176, 59),
            accent3: rgb(214, 70, 160),
            warm: rgb(255, 138, 61),
            highlight: rgb(255, 214, 120),
            soft: rgb(247, 222, 216),
            muted: rgb(196, 158, 158),
            night: rgb(28, 8, 18),
            ink: rgb(40, 14, 26),
        },
    },
    Theme {
        key: "ocean",
        name: "Ocean",
        palette: Palette {
            bg: rgb(7, 14, 22),
            surface: rgb(13, 24, 36),
            surface_hi: rgb(19, 34, 50),
            accent: rgb(0, 170, 255),
            accent2: rgb(0, 226, 190),
            accent3: rgb(99, 102, 241),
            warm: rgb(255, 166, 87),
            highlight: rgb(255, 221, 128),
            soft: rgb(209, 228, 245),
            muted: rgb(137, 163, 191),
            night: rgb(3, 9, 24),
            ink: rgb(8, 18, 36),
        },
    },
    Theme {
        key: "aurora",
        name: "Aurora",
        palette: Palette {
            bg: rgb(7, 16, 17),
            surface: rgb(13, 27, 28),
            surface_hi: rgb(19, 38, 39),
            accent: rgb(64, 240, 160),
            accent2: rgb(72, 190, 255),
            accent3: rgb(176, 108, 255),
            warm: rgb(255, 190, 92),
            highlight: rgb(236, 255, 140),
            soft: rgb(212, 245, 232),
            muted: rgb(136, 188, 170),
            night: rgb(3, 14, 14),
            ink: rgb(7, 25, 24),
        },
    },
    Theme {
        key: "ember",
        name: "Ember",
        palette: Palette {
            bg: rgb(17, 10, 8),
            surface: rgb(29, 18, 14),
            surface_hi: rgb(41, 26, 20),
            accent: rgb(255, 84, 46),
            accent2: rgb(255, 183, 51),
            accent3: rgb(224, 48, 96),
            warm: rgb(255, 140, 40),
            highlight: rgb(255, 222, 125),
            soft: rgb(246, 226, 212),
            muted: rgb(192, 160, 140),
            night: rgb(20, 7, 4),
            ink: rgb(31, 13, 8),
        },
    },
    Theme {
        key: "sakura",
        name: "Sakura",
        palette: Palette {
            bg: rgb(19, 12, 19),
            surface: rgb(31, 20, 31),
            surface_hi: rgb(43, 29, 43),
            accent: rgb(255, 133, 190),
            accent2: rgb(148, 214, 255),
            accent3: rgb(196, 160, 255),
            warm: rgb(255, 178, 140),
            highlight: rgb(255, 229, 160),
            soft: rgb(246, 226, 240),
            muted: rgb(192, 160, 186),
            night: rgb(21, 8, 21),
            ink: rgb(33, 16, 31),
        },
    },
    Theme {
        key: "terminal",
        name: "Terminal",
        palette: Palette {
            bg: rgb(6, 12, 8),
            surface: rgb(11, 22, 14),
            surface_hi: rgb(17, 32, 20),
            accent: rgb(57, 255, 120),
            accent2: rgb(0, 210, 150),
            accent3: rgb(170, 255, 100),
            warm: rgb(225, 255, 90),
            highlight: rgb(200, 255, 160),
            soft: rgb(205, 245, 212),
            muted: rgb(122, 172, 132),
            night: rgb(2, 10, 4),
            ink: rgb(5, 20, 9),
        },
    },
    Theme {
        key: "mono",
        name: "Mono",
        palette: Palette {
            bg: rgb(12, 12, 13),
            surface: rgb(22, 22, 24),
            surface_hi: rgb(32, 32, 35),
            accent: rgb(236, 236, 240),
            accent2: rgb(168, 168, 176),
            accent3: rgb(120, 120, 128),
            warm: rgb(200, 200, 206),
            highlight: rgb(255, 255, 255),
            soft: rgb(220, 220, 224),
            muted: rgb(150, 150, 156),
            night: rgb(0, 0, 0),
            ink: rgb(16, 16, 18),
        },
    },
];

/// `a` moved `t` of the way to `b` (opaque colours).
fn blend(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    rgb(l(a.r(), b.r()), l(a.g(), b.g()), l(a.b(), b.b()))
}

/// The custom theme: the three chosen colours on a dark ground tinted by the first.
pub fn derived(colors: [Color32; 3]) -> Palette {
    let [a, b, c] = colors;
    Palette {
        bg: blend(rgb(11, 11, 15), a, 0.05),
        surface: blend(rgb(21, 21, 27), a, 0.07),
        surface_hi: blend(rgb(31, 31, 39), a, 0.09),
        accent: a,
        accent2: b,
        accent3: c,
        warm: blend(a, rgb(255, 160, 70), 0.5),
        highlight: blend(b, rgb(255, 222, 120), 0.6),
        soft: blend(rgb(226, 226, 236), a, 0.10),
        muted: blend(rgb(156, 156, 172), a, 0.18),
        night: blend(rgb(6, 6, 12), c, 0.10),
        ink: blend(rgb(14, 12, 22), c, 0.14),
    }
}

/// The colours of a look (before any drift): its theme's, or the custom ones.
pub fn palette(look: &Look) -> Palette {
    let mut p = match THEMES.iter().find(|t| t.key == look.theme) {
        Some(t) => t.palette,
        None => derived(look.custom.map(|[x, y, z]| rgb(x, y, z))),
    };
    if look.contrast {
        p.soft = blend(p.soft, Color32::WHITE, 0.6);
        p.muted = blend(p.muted, Color32::WHITE, 0.45);
    }
    p
}

/// The palette with its colourful entries turned `degrees` round the wheel (the drift).
pub fn drifted(p: &Palette, degrees: f32) -> Palette {
    let mut q = *p;
    q.accent = turned(p.accent, degrees);
    q.accent2 = turned(p.accent2, degrees);
    q.accent3 = turned(p.accent3, degrees);
    q.warm = turned(p.warm, degrees);
    q
}

/// `c` turned `degrees` round the colour wheel, its brightness and strength kept.
pub fn turned(c: Color32, degrees: f32) -> Color32 {
    let (r, g, b) = (c.r() as f32 / 255.0, c.g() as f32 / 255.0, c.b() as f32 / 255.0);
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let chroma = max - min;
    if chroma <= 1e-4 {
        return c;
    }
    let sector = if max == r {
        ((g - b) / chroma).rem_euclid(6.0)
    } else if max == g {
        (b - r) / chroma + 2.0
    } else {
        (r - g) / chroma + 4.0
    };
    let h = (sector * 60.0 + degrees).rem_euclid(360.0) / 60.0;
    let x = chroma * (1.0 - (h % 2.0 - 1.0).abs());
    let (r1, g1, b1) = match h as u32 {
        0 => (chroma, x, 0.0),
        1 => (x, chroma, 0.0),
        2 => (0.0, chroma, x),
        3 => (0.0, x, chroma),
        4 => (x, 0.0, chroma),
        _ => (chroma, 0.0, x),
    };
    let m = max - chroma;
    let to = |v: f32| ((v + m) * 255.0).round().clamp(0.0, 255.0) as u8;
    rgb(to(r1), to(g1), to(b1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_theme_has_its_own_key_and_a_dark_ground() {
        for (i, t) in THEMES.iter().enumerate() {
            assert!(THEMES.iter().skip(i + 1).all(|o| o.key != t.key), "{} twice", t.key);
            let b = t.palette.bg;
            assert!(b.r() < 40 && b.g() < 40 && b.b() < 40, "{} has a dark ground", t.key);
        }
        assert_eq!(THEMES[0].key, Look::default().theme);
    }

    #[test]
    fn a_broken_look_reads_as_the_default_and_a_partial_one_keeps_what_it_has() {
        #[derive(Deserialize)]
        struct Holder {
            #[serde(deserialize_with = "lenient")]
            look: Look,
        }
        let h: Holder = serde_json::from_str(r#"{"look":{"backdrop":"not a number"}}"#).unwrap();
        assert_eq!(h.look, Look::default());
        let h: Holder = serde_json::from_str(r#"{"look":{"nav":2}}"#).unwrap();
        assert_eq!((h.look.nav, h.look.theme.as_str()), (2, "neon"));
    }

    #[test]
    fn turning_a_colour_goes_round_the_wheel() {
        assert_eq!(turned(rgb(255, 0, 0), 120.0), rgb(0, 255, 0));
        assert_eq!(turned(rgb(255, 0, 0), 360.0), rgb(255, 0, 0));
        assert_eq!(turned(rgb(90, 90, 90), 45.0), rgb(90, 90, 90), "a grey stays grey");
    }

    #[test]
    fn the_lite_mode_turns_the_costly_parts_off() {
        let l = Look { lite: true, backdrop: 0, cards: 0, cursor_light: true, drift: true, ..Look::default() }.effective();
        assert_eq!((l.backdrop, l.cards, l.cursor_light, l.drift), (3, 1, false, false));
        let l = Look { scale: 9.0, roundness: -3.0, nav: 7, ..Look::default() }.effective();
        assert_eq!((l.scale, l.roundness, l.nav), (1.5, 0.0, 2));
    }

    #[test]
    fn the_custom_theme_uses_the_chosen_colours() {
        let l = Look { theme: "custom".into(), custom: [[10, 200, 30], [1, 2, 3], [4, 5, 6]], ..Look::default() };
        assert_eq!(palette(&l).accent, rgb(10, 200, 30));
        assert_eq!(palette(&Look::default()).accent, THEMES[0].palette.accent);
    }
}
