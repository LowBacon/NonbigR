//! What the launcher remembers, in `nonbigr-launcher.json` beside the executable (or under
//! `%LOCALAPPDATA%\NonbigR` when that folder cannot be written). No path of any one PC is
//! built in: everything is found by the scan or chosen by the player.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

use crate::presets::{self, Preset};

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct Config {
    pub game_dir: String,
    /// The runtime (VIctory-NVIDIA base with NonbigR's patch).
    pub runtime_exe: String,
    /// The earlier runtime (fxceless's victory-gta6 with NonbigR's patch), for "Classic".
    pub classic_exe: String,
    pub classic_cache_dir: String,
    pub classic_data_dir: String,
    /// 2 since the runtime moved to the VIctory-NVIDIA base (0.2.0); a config without it is
    /// older (0), not the default.
    #[serde(default)]
    pub version: u32,
    /// Read from launchers before 0.2.0 only.
    #[serde(skip_serializing)]
    pub nvidia_exe: String,
    pub source_dir: String,
    pub cache_dir: String,
    pub data_dir: String,
    pub logs_dir: String,
    /// AMD FidelityFX DLLs (FSR 3.1).
    pub ffx_dir: String,
    /// NVIDIA Streamline (DLSS); the runtime loads it from here if set.
    pub streamline_dir: String,
    /// DLSS through Streamline, when its files are in `streamline_dir`.
    pub dlss: bool,
    #[serde(deserialize_with = "presets::lenient")]
    pub preset: Preset,
    pub inplace: bool,
    pub hash_wide: bool,
    pub ambient: bool,
    pub audio_delay_ms: u32,
    /// 0 Auto (the runtime fills the card's budget with textures), 1 Balanced, 2 Low.
    pub memory: u8,
    /// Frames a second the runtime starts at most (0: the game's own pacing).
    pub fps_cap: u32,
    /// The runtime's log level: "warn", "info" or "debug".
    pub log_level: String,
    /// Interface animations (the header's drift, hover lifts).
    pub animations: bool,
    /// The shader count the last preparation reported, for a true percentage next time.
    pub shader_total: Option<u64>,
    /// Ask GitHub for a newer NonbigR at start (the only request the launcher makes by itself).
    pub check_updates: bool,
    /// A release the player chose to skip (its tag).
    pub skipped_version: String,
    /// "Get everything" includes the tools to build the runtime (Rust, Build Tools).
    pub developer: bool,
    /// Builds translate the game's shaders after compiling (needs the game folder).
    pub build_shaders: bool,
    /// Builds run the shader translator's tests.
    pub build_tests: bool,
    /// Units the last successful build compiled: the next build's total.
    pub last_build_units: Option<u64>,
    /// Mesh programs whose outputs pass D3D12's 32 KB are linked against the pixel program they
    /// draw with (`VICTORY_MESH_LINK=1`): characters with decals, spatter and fire draw.
    pub mesh_link: bool,
    /// What the game reads input from: 0 a controller (its prompts are a pad's), 1 keyboard and
    /// mouse, 2 the runtime's own choice. A controller by default: keyboard and mouse support
    /// is not finished (`VICTORY_CONTROLS`).
    pub controls: u8,
    /// The launcher's look (Settings → Appearance). Read leniently: a look this launcher cannot
    /// read is the default look, and the other settings are kept.
    #[serde(deserialize_with = "crate::theme::lenient")]
    pub look: crate::theme::Look,
    /// What the launcher's window does once the game has started: 0 stays, 1 minimizes (and
    /// gives its memory back to Windows), 2 closes (the game keeps running; playtime is then
    /// not counted).
    pub after_play: u8,
}

impl Default for Config {
    fn default() -> Self {
        let home = app_dir();
        Config {
            game_dir: String::new(),
            runtime_exe: String::new(),
            classic_exe: String::new(),
            classic_cache_dir: home.join("classic-cache").display().to_string(),
            classic_data_dir: home.join("classic-data").display().to_string(),
            version: 2,
            nvidia_exe: String::new(),
            source_dir: String::new(),
            cache_dir: home.join("cache").display().to_string(),
            data_dir: home.join("data").display().to_string(),
            logs_dir: home.join("logs").display().to_string(),
            ffx_dir: String::new(),
            streamline_dir: String::new(),
            dlss: false,
            preset: Preset::Fast,
            inplace: false,
            hash_wide: false,
            ambient: true,
            audio_delay_ms: 0,
            memory: 0,
            fps_cap: 0,
            log_level: "info".into(),
            animations: true,
            shader_total: None,
            check_updates: true,
            skipped_version: String::new(),
            developer: false,
            build_shaders: false,
            build_tests: false,
            last_build_units: None,
            mesh_link: true,
            controls: 0,
            look: crate::theme::Look::default(),
            after_play: 1,
        }
    }
}

/// `%LOCALAPPDATA%\NonbigR`.
pub fn app_dir() -> PathBuf {
    local().join("NonbigR")
}

fn local() -> PathBuf {
    std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir)
}

/// The folder (under `%LOCALAPPDATA%`) and settings file of installs before 0.4.0, which
/// [`migrate_old_install`] moves to NonbigR's: the only place the earlier name is kept.
const OLD_FOLDER: &str = "HybridGt";
const OLD_CONFIG: &str = "hybridgt-launcher.json";

/// Installs before 0.4.0 used another folder name ([`OLD_FOLDER`]): its folder (the F1 menu's
/// saves, caches, the
/// unpacked runtime) becomes NonbigR's, and its settings file is read once, with the old
/// folder's paths pointed at the new one. Nothing is deleted.
pub fn migrate_old_install() -> Option<String> {
    let (old, new) = (local().join(OLD_FOLDER), app_dir());
    let mut said = None;
    if old.is_dir() && !new.exists() && std::fs::rename(&old, &new).is_ok() {
        said = Some(format!("Moved {} to {}", old.display(), new.display()));
    }
    let path = config_path();
    if !path.exists() {
        let beside = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.join(OLD_CONFIG)));
        let candidates = [beside, Some(new.join(OLD_CONFIG))];
        if let Some(text) = candidates.iter().flatten().find_map(|p| std::fs::read_to_string(p).ok()) {
            let c = Config::from_text(&moved_paths(&text, &old, &new));
            said = Some(match c.save() {
                Ok(()) => "Settings carried over from the 0.3.x install".into(),
                Err(e) => format!("Settings of the 0.3.x install read, but not saved: {e}"),
            });
        }
    }
    said
}

/// `text` (JSON) with every path under `old` pointed under `new`.
pub fn moved_paths(text: &str, old: &std::path::Path, new: &std::path::Path) -> String {
    // In JSON a backslash is written twice.
    let esc = |p: &std::path::Path| p.display().to_string().replace('\\', "\\\\");
    text.replace(&esc(old), &esc(new))
}

/// Beside the executable when that folder takes files, else in the app folder.
pub fn config_path() -> PathBuf {
    let beside = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.join("nonbigr-launcher.json")));
    match beside {
        Some(p) if p.exists() || p.parent().is_some_and(writable) => p,
        _ => app_dir().join("nonbigr-launcher.json"),
    }
}

fn writable(dir: &std::path::Path) -> bool {
    let probe = dir.join(".nonbigr-write-test");
    let ok = std::fs::write(&probe, b"").is_ok();
    let _ = std::fs::remove_file(&probe);
    ok
}

/// Where a settings file that could not be read is kept: `<name>.broken` beside it.
pub fn broken_path(path: &std::path::Path) -> PathBuf {
    let mut name = path.file_name().map(|n| n.to_os_string()).unwrap_or_default();
    name.push(".broken");
    path.with_file_name(name)
}

impl Config {
    /// The settings, and what the player should hear about them (None: nothing to say).
    pub fn load() -> (Self, Option<String>) {
        Self::load_from(&config_path())
    }

    /// No file: the defaults, silently (a first start). A file that cannot be read as settings
    /// (cut short by a crash under the plain writes of 0.5.0 and earlier, or edited by hand) is moved aside to
    /// [`broken_path`] and reported, and the defaults are used: it is never overwritten by
    /// them. An empty file has nothing to keep and is only reported.
    pub fn load_from(path: &std::path::Path) -> (Self, Option<String>) {
        let text = match std::fs::read_to_string(path) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return (Self::from_text(""), None),
            Err(e) => {
                return (
                    Self::from_text(""),
                    Some(format!("Could not read the settings in {}: {e}. The defaults are in use.", path.display())),
                );
            }
        };
        if text.trim().is_empty() {
            return (Self::from_text(""), Some(format!("The settings file {} was empty: the defaults are in use.", path.display())));
        }
        match serde_json::from_str::<Config>(&text) {
            Ok(_) => (Self::from_text(&text), None),
            Err(why) => {
                let kept = broken_path(path);
                let note = match std::fs::rename(path, &kept) {
                    Ok(()) => {
                        format!("The settings could not be read ({why}). They are kept as {}; the defaults are in use.", kept.display())
                    }
                    Err(e) => format!("The settings could not be read ({why}) nor kept aside ({e}); the defaults are in use."),
                };
                (Self::from_text(""), Some(note))
            }
        }
    }

    /// Parses a config, moving one of a launcher before 0.2.0 to the two-runtime layout:
    /// its runtime and folders become Classic's (saves and warm caches kept), and the
    /// VIctory-NVIDIA build it named, if any, the main runtime.
    pub fn from_text(text: &str) -> Self {
        let mut c: Config = serde_json::from_str(text).unwrap_or_default();
        if c.version < 2 && !text.trim().is_empty() {
            let defaults = Config::default();
            c.classic_exe = std::mem::take(&mut c.runtime_exe);
            c.classic_cache_dir = std::mem::replace(&mut c.cache_dir, defaults.cache_dir);
            c.classic_data_dir = std::mem::replace(&mut c.data_dir, defaults.data_dir);
            c.runtime_exe = std::mem::take(&mut c.nvidia_exe);
            // Presets before 0.2.0 meant other switch sets (one was also called
            // "Performance"): an older config starts on Fast.
            c.preset = Preset::Fast;
        }
        c.version = 2;
        if !matches!(c.log_level.as_str(), "warn" | "info" | "debug") {
            c.log_level = "info".into();
        }
        c
    }

    /// Saves the settings through [`crate::store::write_atomic`]: the old file stays whole until
    /// the new one replaces it.
    pub fn save(&self) -> std::io::Result<()> {
        self.save_to(&config_path())
    }

    pub fn save_to(&self, path: &std::path::Path) -> std::io::Result<()> {
        let text = serde_json::to_string_pretty(self).map_err(std::io::Error::other)?;
        crate::store::write_atomic(path, text.as_bytes())
    }

    /// The shader cache, saves folder and runtime a preset uses.
    pub fn folders_for(&self, preset: Preset) -> (&str, &str, &str) {
        if preset.classic() {
            (&self.classic_exe, &self.classic_cache_dir, &self.classic_data_dir)
        } else {
            (&self.runtime_exe, &self.cache_dir, &self.data_dir)
        }
    }

    /// The shader cache folder of `preset`, to change it.
    pub fn cache_dir_mut(&mut self, preset: Preset) -> &mut String {
        if preset.classic() { &mut self.classic_cache_dir } else { &mut self.cache_dir }
    }

    /// Problems a run would meet, said plainly (empty: none).
    pub fn problems(&self) -> Vec<String> {
        let mut out = Vec::new();
        if !crate::scan::is_game_dir(std::path::Path::new(&self.game_dir)) {
            out.push("The game folder is not set, or has no game_scarlett_master.exe and MicrosoftGame.Config.".into());
        }
        let (exe, cache, data) = self.folders_for(self.preset);
        if !std::path::Path::new(exe).is_file() {
            out.push(format!("No runtime for the {} preset (set it under Settings).", self.preset.label()));
        }
        for (what, dir) in [("shader cache", cache), ("saves", data), ("logs", self.logs_dir.as_str())] {
            if dir.trim().is_empty() {
                out.push(format!("The {what} folder is not set."));
            }
        }
        if self.preset.fsr() && self.ffx_dir.trim().is_empty() {
            out.push("FSR 3.1 needs the folder of AMD's FidelityFX DLLs (Settings).".into());
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_older_launchers_config_moves_to_classic() {
        let old =
            r#"{"game_dir":"G","runtime_exe":"old.exe","nvidia_exe":"new.exe","cache_dir":"C","data_dir":"D","preset":"Performance"}"#;
        let c = Config::from_text(old);
        assert_eq!(c.preset, Preset::Fast, "an unknown preset reads as Fast");
        assert_eq!((c.classic_exe.as_str(), c.classic_data_dir.as_str(), c.runtime_exe.as_str()), ("old.exe", "D", "new.exe"));
        assert_eq!(c.version, 2);
    }

    #[test]
    fn a_current_config_stays_as_it_is() {
        let c = Config { runtime_exe: "r.exe".into(), data_dir: "D".into(), log_level: "loud".into(), ..Config::default() };
        let back = Config::from_text(&serde_json::to_string(&c).unwrap());
        assert_eq!((back.runtime_exe.as_str(), back.data_dir.as_str(), back.log_level.as_str()), ("r.exe", "D", "info"));
    }

    #[test]
    fn an_old_installs_paths_move_to_nonbigrs() {
        let old = std::path::Path::new(r"C:\Users\x\AppData\Local").join(OLD_FOLDER);
        let new = std::path::Path::new(r"C:\Users\x\AppData\Local\NonbigR");
        let text = format!(r#"{{"version":2,"cache_dir":"C:\\Users\\x\\AppData\\Local\\{OLD_FOLDER}\\cache","game_dir":"E:\\Games\\G"}}"#);
        let c = Config::from_text(&moved_paths(&text, &old, new));
        assert_eq!(c.cache_dir, r"C:\Users\x\AppData\Local\NonbigR\cache");
        assert_eq!(c.game_dir, r"E:\Games\G");
    }

    #[test]
    fn an_empty_or_broken_file_is_the_defaults() {
        assert_eq!(Config::from_text("").runtime_exe, "");
        assert_eq!(Config::from_text("{ not json").preset, Preset::Fast);
    }

    #[test]
    fn a_config_from_before_the_looks_keeps_its_settings() {
        let c = Config::from_text(r#"{"version":2,"game_dir":"G","dlss":true}"#);
        assert_eq!((c.game_dir.as_str(), c.dlss), ("G", true));
        assert_eq!((c.look, c.after_play), (crate::theme::Look::default(), 1));
        let c = Config::from_text(r#"{"version":2,"game_dir":"G","look":{"cards":"glassy"},"after_play":2}"#);
        assert_eq!((c.game_dir.as_str(), c.after_play), ("G", 2), "a look it cannot read loses nothing else");
        assert_eq!(c.look, crate::theme::Look::default());
    }

    #[test]
    fn a_torn_settings_file_is_kept_aside_and_reported_never_overwritten() {
        let dir = std::env::temp_dir().join(format!("nonbigr-config-torn-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("nonbigr-launcher.json");
        let good = Config { game_dir: r"E:\Games\G".into(), dlss: true, ..Config::default() };
        good.save_to(&path).unwrap();
        let whole = std::fs::read_to_string(&path).unwrap();
        // A save cut short by a crash, as the plain writes of 0.5.0 and earlier could leave it.
        let torn = &whole[..whole.len() / 2];
        std::fs::write(&path, torn).unwrap();

        let (c, note) = Config::load_from(&path);
        let note = note.expect("the player is told");
        assert!(note.contains("could not be read") && note.contains(".broken"), "{note}");
        assert_eq!(c.game_dir, Config::default().game_dir, "the defaults are in use");
        assert_eq!(std::fs::read_to_string(broken_path(&path)).unwrap(), torn, "the torn file is kept as it was");
        // Saving the defaults now cannot destroy what was kept.
        c.save_to(&path).unwrap();
        assert_eq!(std::fs::read_to_string(broken_path(&path)).unwrap(), torn);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_saved_file_loads_back_and_a_missing_one_is_silent() {
        let dir = std::env::temp_dir().join(format!("nonbigr-config-round-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("nonbigr-launcher.json");
        let (_, note) = Config::load_from(&path);
        assert!(note.is_none(), "a first start says nothing");
        let c = Config { game_dir: "G".into(), audio_delay_ms: 120, ..Config::default() };
        c.save_to(&path).unwrap();
        let (back, note) = Config::load_from(&path);
        assert!(note.is_none());
        assert_eq!((back.game_dir.as_str(), back.audio_delay_ms), ("G", 120));
        std::fs::write(&path, "  \n").unwrap();
        assert!(Config::load_from(&path).1.unwrap().contains("empty"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn problems_are_said_for_a_blank_config() {
        let c = Config { game_dir: String::new(), ..Config::default() };
        let p = c.problems();
        assert!(p.iter().any(|s| s.contains("game folder")) && p.iter().any(|s| s.contains("runtime")));
    }
}
