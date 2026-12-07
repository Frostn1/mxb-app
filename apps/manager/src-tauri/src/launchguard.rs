//! A launch that dies straight away, and the mods that came in since one that didn't.
//!
//! "MX Bikes doesn't open and gives an error": the game reads every mod while it loads, so a
//! broken one takes the launch down before FrostMod's crash handler is up, and no report is
//! ever sent. What the app does see is a process that lived a few seconds. After a launch
//! that got past [`DIED_WITHIN`], the enabled mods are written down; one that dies inside it
//! names the mods enabled since, and the user is offered a start without them.

use crate::modstate::ModEntry;
use serde::Serialize;
use std::collections::BTreeSet;
use std::path::Path;
use std::time::Duration;
use tauri::{AppHandle, Emitter};

/// A game that closes sooner than this never got as far as the menus.
pub const DIED_WITHIN: Duration = Duration::from_secs(30);

const LAST_GOOD: &str = "last_good_launch.json";

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct Died {
    lived_secs: u64,
    code: u32,
    mods: Vec<Suspect>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct Suspect {
    rel: String,
    name: String,
}

/// Record a finished launch. A good one replaces the list of mods it ran with; one that died
/// returns the enabled mods that list doesn't have. Before the first good launch there is
/// nothing to compare with, so nothing is named.
pub fn after_launch(dir: &Path, lived: Duration, enabled: &[ModEntry]) -> Vec<ModEntry> {
    let path = dir.join(LAST_GOOD);
    if lived >= DIED_WITHIN {
        let rels: Vec<&str> = enabled.iter().map(|m| m.rel.as_str()).collect();
        if !matches!(serde_json::to_vec(&rels).map(|b| std::fs::write(&path, b)), Ok(Ok(()))) {
            log::warn!("[launch] couldn't write down the mods of a good launch to {}", path.display());
        }
        return Vec::new();
    }
    let Some(good) = std::fs::read(&path)
        .ok()
        .and_then(|b| serde_json::from_slice::<BTreeSet<String>>(&b).ok())
    else {
        return Vec::new();
    };
    enabled.iter().filter(|m| !good.contains(&m.rel)).cloned().collect()
}

/// The game has exited. Off the async runtime: it scans the mods folder.
pub fn on_ended(app: &AppHandle, lived: Duration, code: u32) {
    let Some(dir) = crate::config::data_dir(app) else { return };
    let cfg = crate::config::load_or_detect(app).unwrap_or_default();
    let enabled: Vec<ModEntry> = crate::modstate::scan(&cfg, &crate::sound_bikes_of(app))
        .into_iter()
        .filter(|m| m.enabled)
        .collect();
    let suspects = after_launch(&dir, lived, &enabled);
    if lived >= DIED_WITHIN {
        return;
    }
    let names: Vec<&str> = suspects.iter().map(|m| m.name.as_str()).collect();
    log::warn!(
        "[launch] the game closed {:.1}s after it started (exit 0x{code:08X}); enabled since the last launch that got going: {}",
        lived.as_secs_f64(),
        if names.is_empty() { "nothing".to_string() } else { names.join(", ") }
    );
    if suspects.is_empty() {
        return;
    }
    let died = Died {
        lived_secs: lived.as_secs(),
        code,
        mods: suspects.into_iter().map(|m| Suspect { rel: m.rel, name: m.name }).collect(),
    };
    if let Err(e) = app.emit_to(crate::MAIN_WINDOW, "launch-died", died) {
        log::debug!("could not tell the main window the launch died: {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(rel: &str) -> ModEntry {
        ModEntry {
            rel: rel.into(),
            name: rel.rsplit('/').next().unwrap().into(),
            category: "track".into(),
            folder: String::new(),
            size: 0,
            enabled: true,
            is_dir: false,
        }
    }

    /// The survey's "MX Bikes doesn't open": after a good launch with A, B is installed and
    /// the next launch dies in 4 s. B, and only B, is what to start without.
    #[test]
    fn a_launch_that_dies_names_the_mods_added_since_the_last_good_one() {
        let dir = std::env::temp_dir().join(format!("frost-launchguard-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let (a, b) = (m("mods/tracks/a.pkz"), m("mods/bikes/b.pkz"));

        assert!(after_launch(&dir, Duration::from_secs(4), &[a.clone()]).is_empty(), "no good launch yet");
        assert!(after_launch(&dir, Duration::from_secs(600), &[a.clone()]).is_empty());

        let died = after_launch(&dir, Duration::from_secs(4), &[a.clone(), b.clone()]);
        assert_eq!(died.iter().map(|m| m.rel.as_str()).collect::<Vec<_>>(), ["mods/bikes/b.pkz"]);
        // A second failure still compares with the last launch that worked, not with itself.
        let again = after_launch(&dir, Duration::from_secs(3), &[a.clone(), b.clone()]);
        assert_eq!(again.len(), 1);

        let _ = std::fs::remove_dir_all(&dir);
    }
}
