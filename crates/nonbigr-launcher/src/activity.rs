//! Recent activity: what the launcher did (setup, downloads, builds, updates), with the time,
//! kept in `%LOCALAPPDATA%\NonbigR\activity.json` (the last 40 entries).

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Entry {
    pub when: u64,
    pub text: String,
}

fn path() -> std::path::PathBuf {
    crate::config::app_dir().join("activity.json")
}

pub fn load() -> Vec<Entry> {
    std::fs::read_to_string(path()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

pub fn note(text: &str) {
    let mut all = load();
    all.insert(0, Entry { when: crate::library::now(), text: text.to_string() });
    all.truncate(40);
    if let Ok(t) = serde_json::to_string(&all) {
        let _ = std::fs::create_dir_all(crate::config::app_dir());
        let _ = std::fs::write(path(), t);
    }
}
