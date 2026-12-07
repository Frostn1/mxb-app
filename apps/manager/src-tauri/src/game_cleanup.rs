//! `MXB App --cleanup-game`: take MXB App's own plugins back out of the game, for the uninstaller.
//!
//! The game lives outside the app's install folder, so the NSIS uninstaller can't find what the
//! app put there from its own file list. Uninstalling used to leave FrostMod in
//! `<game>\plugins`, and the game kept loading it: presets and the default gear FrostMod puts
//! on the rider still applied with MXB App gone.
//!
//! The uninstaller runs this binary once, before it deletes it (`installer-hooks.nsh`,
//! PREUNINSTALL, never on `/UPDATE`). It finds every game folder the app knows about the same
//! way the app does — the saved install folder of each game, FrostMod's own record of where it
//! put the plugin, the uninstall manifest beside the exe, then a Steam library lookup — and in
//! each one removes only what MXB App put there:
//!
//! - FrostMod: `frostmod.dlo` when our `frostmod.dir` pointer sits beside it or its bytes are the
//!   FrostMod this app manages (a copy the player installed by hand is neither and stays),
//!   with `frostmod.dir`, the log and server filter it writes beside itself and `frostmod_data\`;
//!   and the `frostmod_session.dlo` session copy and its log.
//! - MXB Secure: `mxbsecure.dlo`, `mxbsecure.dir` and its log. Only this app ships it.
//! - Copies an earlier pass renamed aside while the game held them (`*.in-use-<n>`,
//!   `*.staging`), for those names only.
//!
//! And it puts back what the app moved out of the way: plugins racing mode parked in
//! `mxbapp_disabled\plugins` go back into `plugins`, and mods Manage, a preset or Race mode set
//! aside go back into `mods`.
//!
//! Everything else — mods, bikes, tracks, ReShade, third-party plugins the player installed,
//! profiles and saves — is the player's and is not touched. The work is best effort and the
//! exit code is always 0: a failed cleanup must never block the uninstall itself.

use std::path::{Path, PathBuf};

pub const FLAG: &str = "--cleanup-game";
/// With [`FLAG`]: list the game folders that would be cleaned and change nothing.
pub const DRY_RUN: &str = "--dry-run";

/// Run the cleanup when the process was started with [`FLAG`]; `None` otherwise.
pub fn cli() -> Option<i32> {
    if !std::env::args().skip(1).any(|a| a == FLAG) {
        return None;
    }
    let Some(data) = data_dir() else {
        println!("cleanup-game: no app data folder; nothing to do");
        return Some(0);
    };
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf));
    let dry = std::env::args().skip(1).any(|a| a == DRY_RUN);
    let dev_root = crate::config::dev_profile_root();
    let steam = || steam_dirs_for(dev_root.as_deref(), &steam_game_dirs);
    let report = run(&data, exe_dir.as_deref(), &steam, dry);
    for line in report.lines() {
        println!("cleanup-game: {line}");
    }
    Some(0)
}

/// The shared app-data root, as [`crate::config::data_dir`] resolves it, without an app handle.
fn data_dir() -> Option<PathBuf> {
    if let Some(root) = crate::config::dev_profile_root() {
        return Some(root.join("data"));
    }
    Some(dirs_next::data_local_dir()?.join(crate::config::DATA_ID))
}

/// The Steam lookup, except under an isolated dev profile (`MXB_DEV_PROFILE_ROOT`): a test run
/// must only ever see the folders its own profile names, never the machine's real install.
fn steam_dirs_for(dev_root: Option<&Path>, lookup: &dyn Fn() -> Vec<PathBuf>) -> Vec<PathBuf> {
    if dev_root.is_some() {
        return Vec::new();
    }
    lookup()
}

/// Every game the app supports, as Steam knows it.
fn steam_game_dirs() -> Vec<PathBuf> {
    crate::game::Game::ALL
        .iter()
        .filter_map(|g| crate::config::detect_game_path(g.profile()))
        .map(PathBuf::from)
        .collect()
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Report {
    /// The game folders looked at.
    pub games: Vec<PathBuf>,
    /// Files and folders removed.
    pub removed: Vec<PathBuf>,
    /// Ours, but held open (the game is running): renamed so the game won't load them again.
    pub retired: Vec<PathBuf>,
    /// Plugins racing mode had parked, put back.
    pub restored: usize,
    /// Mods Manage, a preset or Race mode had set aside, put back.
    pub mods_restored: usize,
}

impl Report {
    fn lines(&self) -> Vec<String> {
        let mut out: Vec<String> = self.games.iter().map(|g| format!("game folder {}", g.display())).collect();
        out.extend(self.removed.iter().map(|p| format!("removed {}", p.display())));
        out.extend(self.retired.iter().map(|p| format!("in use, renamed {}", p.display())));
        if self.restored > 0 {
            out.push(format!("restored {} plugin(s) racing mode had turned off", self.restored));
        }
        if self.mods_restored > 0 {
            out.push(format!("put back {} mod(s) MXB App had set aside", self.mods_restored));
        }
        if self.games.is_empty() {
            out.push("no game folders found".into());
        } else if self.removed.is_empty() && self.retired.is_empty() && self.restored == 0 && self.mods_restored == 0 {
            out.push("nothing of ours in the game".into());
        }
        out
    }
}

/// The cleanup against an explicit data folder, so it runs in a test.
pub fn run(data: &Path, exe_dir: Option<&Path>, steam: &dyn Fn() -> Vec<PathBuf>, dry: bool) -> Report {
    let frostmod_dir = data.join("frostmod");
    let managed_dll = std::fs::read(frostmod_dir.join("frostmod.dll")).ok();
    let cfg: Option<crate::config::AppConfig> = std::fs::read_to_string(data.join("config.json"))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok());

    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Some(cfg) = &cfg {
        candidates.push(PathBuf::from(cfg.game_path.trim()));
        candidates.extend(cfg.games.values().map(|g| PathBuf::from(g.game_path.trim())));
    }
    candidates.extend(crate::frostmod_manage::read_places(&frostmod_dir));
    if let Some(exe_dir) = exe_dir {
        // The manifest lists `plugins` folders; the game folder is the one above.
        let manifest = exe_dir.join(crate::plugin_manifest::FILE_NAME);
        if let Ok(text) = std::fs::read_to_string(manifest) {
            candidates.extend(
                text.lines()
                    .map(str::trim)
                    .filter(|l| !l.is_empty())
                    .filter_map(|l| Path::new(l).parent().map(Path::to_path_buf)),
            );
        }
    }
    candidates.extend(steam());

    let mut report = Report::default();
    for dir in candidates {
        if dir.as_os_str().is_empty() || !dir.is_absolute() || !dir.is_dir() {
            continue;
        }
        if report.games.iter().any(|g| crate::docsdir::same_folder(g, &dir)) {
            continue;
        }
        report.games.push(dir);
    }

    if dry {
        return report;
    }
    let journal = data.join(crate::gameplugins::RACING_JOURNAL);
    for game in report.games.clone() {
        clean_plugins_dir(&game.join("plugins"), managed_dll.as_deref(), &mut report);
    }
    // Racing mode parks plugins for one game: the active one, as the app saw it.
    if journal.exists() {
        let active = cfg
            .as_ref()
            .map(|c| c.game_path.trim().to_string())
            .filter(|g| !g.is_empty())
            .map(PathBuf::from)
            .or_else(|| report.games.first().cloned());
        if let Some(active) = active {
            match crate::gameplugins::restore_after_racing(&active, &journal) {
                Ok(n) => report.restored += n,
                Err(e) => println!("cleanup-game: couldn't restore parked plugins: {e:#}"),
            }
        }
    }
    // Mods set aside live in `mxbapp_disabled`, where the game never looks. With the app gone
    // nothing could put them back, and the player's tracks and bikes would just be missing.
    if let Some(cfg) = &cfg {
        let out = crate::modstate::restore_all(cfg);
        report.mods_restored += out.enabled;
        for (rel, e) in &out.failed {
            println!("cleanup-game: couldn't put back {rel}: {e}");
        }
    }
    report
}

/// Names only this app puts in a `plugins` folder, whoever's game it is.
const ALWAYS_OURS: [&str; 5] = [
    "frostmod_session.dlo",
    "frostmod_session.log",
    "mxbsecure.dlo",
    "mxbsecure.dir",
    "mxbsecure.log",
];

/// What our FrostMod writes beside itself, removed with it.
const FROSTMOD_BESIDE: [&str; 3] = ["frostmod.dir", "frostmod.log", "frostmod_serverfilter.yaml"];

/// Leftovers an earlier pass renamed aside, for our names only.
const RENAMED_ASIDE: [&str; 2] = [".in-use-", ".staging"];
const OUR_PLUGINS: [&str; 3] = ["frostmod.dlo", "frostmod_session.dlo", "mxbsecure.dlo"];

pub fn clean_plugins_dir(plugins: &Path, managed_dll: Option<&[u8]>, report: &mut Report) {
    if !plugins.is_dir() {
        return;
    }
    let dlo = plugins.join("frostmod.dlo");
    let pointer = plugins.join("frostmod.dir");
    let ours = pointer.is_file()
        || managed_dll.is_some_and(|want| std::fs::read(&dlo).is_ok_and(|have| have == want));
    if ours {
        remove(&dlo, report);
        for name in FROSTMOD_BESIDE {
            remove(&plugins.join(name), report);
        }
        let data = plugins.join("frostmod_data");
        if data.is_dir() {
            match std::fs::remove_dir_all(&data) {
                Ok(()) => report.removed.push(data),
                Err(e) => println!("cleanup-game: couldn't remove {}: {e}", data.display()),
            }
        }
    }
    for name in ALWAYS_OURS {
        remove(&plugins.join(name), report);
    }
    let Ok(entries) = std::fs::read_dir(plugins) else { return };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_lowercase();
        let leftover = OUR_PLUGINS.iter().any(|p| {
            name.strip_prefix(p)
                .is_some_and(|rest| RENAMED_ASIDE.iter().any(|mark| rest.starts_with(mark)))
        });
        if leftover && entry.path().is_file() {
            remove(&entry.path(), report);
        }
    }
}

/// Delete `path`; when the game holds it, rename it to a name the game won't load.
fn remove(path: &Path, report: &mut Report) {
    if !path.is_file() {
        return;
    }
    match std::fs::remove_file(path) {
        Ok(()) => report.removed.push(path.to_path_buf()),
        Err(_) => {
            let base = path.as_os_str().to_string_lossy().into_owned();
            let Some(aside) = (0..100)
                .map(|n| PathBuf::from(format!("{base}.in-use-{n}")))
                .find(|p| !p.exists())
            else {
                return;
            };
            if std::fs::rename(path, &aside).is_ok() {
                report.retired.push(aside);
            } else {
                println!("cleanup-game: couldn't remove {}", path.display());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("mxb-cleanup-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    fn write(p: &Path, body: &[u8]) {
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, body).unwrap();
    }

    #[test]
    fn removes_ours_and_leaves_the_players() {
        let root = tmp("ours");
        let plugins = root.join("plugins");
        write(&plugins.join("frostmod.dlo"), b"fm");
        write(&plugins.join("frostmod.dir"), b"C:\\x\\frostmod\n");
        write(&plugins.join("frostmod_data/font.ttf"), b"f");
        write(&plugins.join("frostmod_session.dlo"), b"fm");
        write(&plugins.join("frostmod.dlo.in-use-0"), b"old");
        write(&plugins.join("mxbsecure.dlo"), b"s");
        write(&plugins.join("mxbsecure.dir"), b"run");
        write(&plugins.join("mxbmrp3.dlo"), b"theirs");
        write(&plugins.join("mxbmrp3.ini"), b"theirs");
        write(&plugins.join("frostmod.log"), b"log");
        write(&plugins.join("frostmod.dlo.disabled"), b"players old copy");
        write(&plugins.join("frostmod.dlo.bak-0.45.1"), b"players backup");
        let mut r = Report::default();
        clean_plugins_dir(&plugins, None, &mut r);
        let mut left: Vec<String> = fs::read_dir(&plugins)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        left.sort();
        assert_eq!(left, ["frostmod.dlo.bak-0.45.1", "frostmod.dlo.disabled", "mxbmrp3.dlo", "mxbmrp3.ini"]);
        assert_eq!(r.removed.len(), 8);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn a_hand_installed_frostmod_stays_unless_it_is_the_managed_build() {
        let root = tmp("hand");
        let plugins = root.join("plugins");
        write(&plugins.join("frostmod.dlo"), b"hand");
        let mut r = Report::default();
        clean_plugins_dir(&plugins, Some(b"managed"), &mut r);
        assert!(plugins.join("frostmod.dlo").is_file());

        write(&plugins.join("frostmod.dlo"), b"managed");
        clean_plugins_dir(&plugins, Some(b"managed"), &mut r);
        assert!(!plugins.join("frostmod.dlo").exists());
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn a_dev_profile_never_looks_up_steam() {
        let real = || vec![PathBuf::from("C:/Program Files (x86)/Steam/steamapps/common/MX Bikes")];
        assert!(steam_dirs_for(Some(Path::new("C:/rig/profile")), &real).is_empty());
        assert_eq!(steam_dirs_for(None, &real).len(), 1);
    }

    #[test]
    fn finds_games_from_config_places_and_manifest() {
        let root = tmp("find");
        let data = root.join("data");
        let (a, b, c, d) = (root.join("A"), root.join("B"), root.join("C"), root.join("D"));
        for g in [&a, &b, &c, &d] {
            write(&g.join("plugins/frostmod.dlo"), b"fm");
            write(&g.join("plugins/frostmod.dir"), b"p");
        }
        let cfg = serde_json::json!({
            "gamePath": a.to_string_lossy(),
            "games": { "gpb": { "gamePath": b.to_string_lossy() } },
        });
        write(&data.join("config.json"), cfg.to_string().as_bytes());
        write(&data.join("frostmod/plugin_places.txt"), c.to_string_lossy().as_bytes());
        let exe = root.join("app");
        write(
            &exe.join(crate::plugin_manifest::FILE_NAME),
            format!("{}\r\n", d.join("plugins").display()).as_bytes(),
        );
        let steam_dir = a.clone();
        let dry = run(&data, Some(&exe), &|| vec![steam_dir.clone()], true);
        assert_eq!(dry.games.len(), 4);
        assert!(dry.removed.is_empty() && a.join("plugins/frostmod.dlo").exists());
        let r = run(&data, Some(&exe), &|| vec![steam_dir.clone()], false);
        assert_eq!(r.games.len(), 4, "{r:?}");
        for g in [&a, &b, &c, &d] {
            assert!(!g.join("plugins/frostmod.dlo").exists(), "{}", g.display());
        }
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn uninstalling_puts_back_the_mods_set_aside() {
        let root = tmp("parked");
        let data = root.join("data");
        let docs = root.join("MX Bikes");
        write(&docs.join("mxbapp_disabled/tracks/RedBud.pkz"), b"t");
        write(&docs.join("mods/tracks/Farm14.pkz"), b"t");
        let cfg = serde_json::json!({ "modsPath": docs.to_string_lossy() });
        write(&data.join("config.json"), cfg.to_string().as_bytes());

        let r = run(&data, None, &Vec::new, false);
        assert_eq!(r.mods_restored, 1, "{r:?}");
        assert!(docs.join("mods/tracks/RedBud.pkz").is_file());
        assert!(docs.join("mods/tracks/Farm14.pkz").is_file());
        assert!(!docs.join("mxbapp_disabled").exists());
        let _ = fs::remove_dir_all(root);
    }
}
