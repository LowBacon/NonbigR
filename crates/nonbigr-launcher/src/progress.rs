//! The road to a playable build: `docs/progress.json`, built into the launcher (the README's
//! chart is drawn from the same file by `tools/make_status_images.py`). Each area is a measured
//! ratio where one exists, else its step on docs/STATUS.md's scale (20 % a step); the whole is
//! the weighted average.

use serde::Deserialize;

pub const DATA: &str = include_str!("../../../docs/progress.json");

#[derive(Deserialize, Clone, Debug)]
pub struct Area {
    pub name: String,
    pub weight: f32,
    pub kind: String,
    #[serde(default)]
    pub done: f64,
    #[serde(default)]
    pub total: f64,
    #[serde(default)]
    pub step: u8,
    pub evidence: String,
}

#[derive(Deserialize, Clone, Debug)]
pub struct Progress {
    pub title: String,
    pub updated: String,
    pub rule: String,
    pub areas: Vec<Area>,
}

impl Area {
    pub fn percent(&self) -> f32 {
        if self.kind == "measured" && self.total > 0.0 {
            ((self.done / self.total) * 100.0).min(100.0) as f32
        } else {
            20.0 * f32::from(self.step.min(5))
        }
    }

    /// "14.2 of 30", "25,693 of 25,694", or the step's name.
    pub fn note(&self) -> String {
        if self.kind == "measured" {
            let f = |v: f64| if v.fract() == 0.0 { thousands(v as u64) } else { format!("{v}") };
            format!("{} of {}", f(self.done), f(self.total))
        } else {
            ["", "found", "cause known", "fixed and waiting for a game test", "seen in game", "done"][usize::from(self.step.min(5))]
                .to_string()
        }
    }
}

fn thousands(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

impl Progress {
    pub fn load() -> Option<Self> {
        serde_json::from_str(DATA).ok()
    }

    /// The weighted average, 0 to 100.
    pub fn overall(&self) -> f32 {
        let w: f32 = self.areas.iter().map(|a| a.weight).sum();
        if w <= 0.0 {
            return 0.0;
        }
        self.areas.iter().map(|a| a.weight * a.percent()).sum::<f32>() / w
    }

    /// Areas, heaviest first.
    pub fn by_weight(&self) -> Vec<&Area> {
        let mut v: Vec<&Area> = self.areas.iter().collect();
        v.sort_by(|a, b| b.weight.total_cmp(&a.weight));
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_built_in_file_reads_and_weighs_to_a_hundred() {
        let p = Progress::load().expect("docs/progress.json reads");
        assert!(!p.areas.is_empty());
        let w: f32 = p.areas.iter().map(|a| a.weight).sum();
        assert!((w - 100.0).abs() < 0.01, "weights add to {w}");
        let o = p.overall();
        assert!((0.0..=100.0).contains(&o));
        for a in &p.areas {
            assert!(a.kind == "measured" && a.total > 0.0 || a.kind == "step" && (1..=5).contains(&a.step), "{}", a.name);
            assert!(!a.evidence.is_empty(), "{} has its evidence", a.name);
        }
    }

    #[test]
    fn percentages_follow_the_rule() {
        let a = |kind: &str, done: f64, total: f64, step: u8| Area {
            name: String::new(),
            weight: 1.0,
            kind: kind.into(),
            done,
            total,
            step,
            evidence: "x".into(),
        };
        assert_eq!(a("measured", 15.0, 30.0, 0).percent(), 50.0);
        assert_eq!(a("step", 0.0, 0.0, 3).percent(), 60.0);
        assert_eq!(a("measured", 25693.0, 25694.0, 0).note(), "25,693 of 25,694");
        assert_eq!(a("measured", 14.2, 30.0, 0).note(), "14.2 of 30");
    }
}
