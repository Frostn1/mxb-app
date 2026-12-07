//! Game plugin directories touched by this app, for the NSIS uninstaller.
//!
//! The game lives outside the app install, so NSIS cannot discover these files from its own
//! file list. We record directories (not arbitrary deletion targets) beside the executable;
//! the uninstaller removes only the fixed MXB App filenames from each listed directory.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

pub const FILE_NAME: &str = "installed-plugin-dirs.txt";
static LOCK: Mutex<()> = Mutex::new(());

fn path() -> Option<PathBuf> {
    Some(std::env::current_exe().ok()?.parent()?.join(FILE_NAME))
}

pub fn record_dir(dir: &Path) {
    if !dir.is_absolute() {
        return;
    }
    let display = dir.display().to_string();
    if display.contains('\r') || display.contains('\n') {
        return;
    }
    let Ok(_guard) = LOCK.lock() else { return };
    let Some(manifest) = path() else { return };
    let mut dirs: BTreeSet<String> = std::fs::read_to_string(&manifest)
        .unwrap_or_default()
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(str::to_owned)
        .collect();
    dirs.insert(display);
    // CRLF is deliberate: the NSIS reader removes exactly those two trailing characters.
    let text = dirs
        .into_iter()
        .map(|d| format!("{d}\r\n"))
        .collect::<String>();
    if let Err(e) = std::fs::write(&manifest, text) {
        log::warn!(
            "plugins: couldn't update uninstall manifest {}: {e}",
            manifest.display()
        );
    }
}
