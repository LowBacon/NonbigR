//! The network policy, enforced by tests, not just shown.
//!
//! - The launcher's only network code is `net.rs`: HTTPS GETs to a fixed list of hosts
//!   (`net::ALLOWED`). It asks GitHub for NonbigR's latest release at start when the player
//!   allows it (on by default, a switch in Settings), and downloads only what the player asks
//!   for (an update, rustup, Build Tools). No telemetry, no account, a generic user agent.
//! - NVIDIA's and AMD's files and the MFG Unlocker are fetched by the runtime's own commands
//!   when the player presses their button.
//! - The game reaches loopback only: the runtime answers every way out of Winsock and WinHTTP
//!   the title can use (connects and sends to anything but 127.0.0.0/8 and ::1 fail, name
//!   lookups fail, WinHTTP connects to other hosts fail, proxies and WPAD are off). That is the
//!   runtime's own `victory-hle` `modules::net`, always on: no switch turns it off.

/// What the Settings page says.
pub const POLICY: &[&str] = &[
    "Update check: at start (you can turn it off above), one request to api.github.com for NonbigR's latest release. Nothing about you or this PC is sent.",
    "Downloads only when you press a button: updates from NonbigR's GitHub releases (SHA-256 checked), rustup from static.rust-lang.org (SHA-256 checked), Build Tools from Microsoft (signature checked), DLSS and FSR from NVIDIA's and AMD's GitHub.",
    "No telemetry, no sign-in, no cloud saves.",
    "The game reaches only this PC (loopback): the runtime refuses every other connection and name lookup.",
];

#[cfg(test)]
mod tests {
    const SOURCES: &[(&str, &str)] = &[
        ("activity.rs", include_str!("activity.rs")),
        ("builds.rs", include_str!("builds.rs")),
        ("config.rs", include_str!("config.rs")),
        ("deps.rs", include_str!("deps.rs")),
        ("diagnostics.rs", include_str!("diagnostics.rs")),
        ("installer.rs", include_str!("installer.rs")),
        ("jobs.rs", include_str!("jobs.rs")),
        ("library.rs", include_str!("library.rs")),
        ("main.rs", include_str!("main.rs")),
        ("monitor.rs", include_str!("monitor.rs")),
        ("net.rs", include_str!("net.rs")),
        ("presets.rs", include_str!("presets.rs")),
        ("progress.rs", include_str!("progress.rs")),
        ("scan.rs", include_str!("scan.rs")),
        ("setup.rs", include_str!("setup.rs")),
        ("style.rs", include_str!("style.rs")),
        ("system.rs", include_str!("system.rs")),
        ("update.rs", include_str!("update.rs")),
        ("pages/mod.rs", include_str!("pages/mod.rs")),
        ("pages/builds.rs", include_str!("pages/builds.rs")),
        ("pages/diagnostics.rs", include_str!("pages/diagnostics.rs")),
        ("pages/performance.rs", include_str!("pages/performance.rs")),
        ("pages/settings.rs", include_str!("pages/settings.rs")),
        ("pages/update.rs", include_str!("pages/update.rs")),
    ];

    /// Links shown to the player (copied, never fetched).
    const SHOWN_ONLY: &[&str] = &["https://github.com/LowBacon/NonbigR", "https://discord.gg/g6FZ9XwW8j", "https://fluxer.gg/Z36ZMTp9"];

    #[test]
    fn the_only_network_crates_are_https_through_windows_tls() {
        let toml = include_str!("../Cargo.toml");
        for banned in ["reqwest", "hyper", "curl", "tokio", "attohttpc", "isahc", "surf", "minreq", "webbrowser", "rustls", "open ="] {
            assert!(!toml.contains(banned), "the launcher depends on {banned}");
        }
    }

    #[test]
    fn only_net_rs_speaks_to_the_network() {
        let banned = [["ureq", "::"].concat(), ["native", "_tls::"].concat()];
        for (name, s) in SOURCES.iter().filter(|(n, _)| *n != "net.rs") {
            for b in &banned {
                assert!(!s.contains(b.as_str()), "{name} uses {b}");
            }
        }
    }

    #[test]
    fn no_source_opens_sockets_or_a_browser() {
        let banned = [
            ["std", "::net"].concat(),
            ["Tcp", "Stream"].concat(),
            ["Udp", "Socket"].concat(),
            ["open", "_url"].concat(),
            ["Open", "Url"].concat(),
            ["Shell", "Execute"].concat(),
        ];
        for (name, s) in SOURCES {
            for b in &banned {
                assert!(!s.contains(b.as_str()), "{name} contains {b}");
            }
        }
    }

    #[test]
    fn every_address_in_the_code_is_an_allowed_host_or_only_shown() {
        let scheme = ["http", "s://"].concat();
        for (name, s) in SOURCES {
            let mut rest = *s;
            while let Some(at) = rest.find(&scheme) {
                let url: String = rest[at..].chars().take_while(|c| !matches!(c, '"' | ' ' | ')' | '`' | '\'' | '>' | '\n')).collect();
                rest = &rest[at + scheme.len()..];
                if url.contains('{') || SHOWN_ONLY.iter().any(|u| url.starts_with(u) && !url.contains("/releases/download")) {
                    continue;
                }
                // Test inputs that check refusals.
                if name == &"net.rs" || url.contains("evil.example") {
                    continue;
                }
                assert!(crate::net::allowed(&url), "{name}: {url} is not on net::ALLOWED");
            }
        }
    }
}
