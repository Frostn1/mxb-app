//! What the app has downloaded, kept so it can be looked back at.
//!
//! Nothing else remembers. The library is a scan of the mods folder, which says what is there but
//! not when it arrived or what it was called on the site — and a *failed* download leaves no trace
//! at all once its toast is gone, so a mod can simply be missing with no record it was ever tried.
//!
//! Same shape as [`crate::shop_installed`]: a small JSON file, best-effort, a corrupt one reads as
//! empty. History is never worth failing an install over.

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// Newest first; appending past this drops the oldest. A few hundred covers "what did I grab this
/// week" without the file growing forever.
const MAX_RECORDS: usize = 300;

/// One download, as recorded. `status` is `installed` or `failed`; `source` is `site`, `shop` or
/// `file` (imported or dragged in).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadRecord {
    pub id: String,
    /// Unix milliseconds, stamped here rather than by the caller so ordering is one clock's.
    pub at: u64,
    pub title: String,
    /// Empty for a dragged-in file: it has no page to go back to.
    #[serde(default)]
    pub slug: String,
    #[serde(default)]
    pub subpath: String,
    #[serde(default)]
    pub dest_folder: String,
    #[serde(default)]
    pub category_id: Option<u32>,
    pub source: String,
    /// Which mirror served it — MediaFire, Google Drive, MEGA…
    #[serde(default)]
    pub host: Option<String>,
    /// The link it came from, kept so a failed download can be retried straight from the row
    /// rather than sending the user back to find the mod again. Absent for shops and files.
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default)]
    pub bytes: Option<u64>,
    pub status: String,
    #[serde(default)]
    pub error: Option<String>,
}

/// What a caller supplies. `id` and `at` are ours to assign.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewDownload {
    pub title: String,
    #[serde(default)]
    pub slug: String,
    #[serde(default)]
    pub subpath: String,
    #[serde(default)]
    pub dest_folder: String,
    #[serde(default)]
    pub category_id: Option<u32>,
    pub source: String,
    #[serde(default)]
    pub host: Option<String>,
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default)]
    pub bytes: Option<u64>,
    pub status: String,
    #[serde(default)]
    pub error: Option<String>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct Store {
    /// Bumped per record, so two downloads inside the same millisecond still get distinct ids.
    #[serde(default)]
    seq: u64,
    #[serde(default)]
    records: Vec<DownloadRecord>,
}

fn store_path(dir: &Path) -> PathBuf {
    dir.join("download-history.json")
}

fn load(dir: &Path) -> Store {
    match fs::read_to_string(store_path(dir)) {
        Ok(text) => serde_json::from_str(&text).unwrap_or_default(),
        Err(_) => Store::default(),
    }
}

/// Write the history, replacing the old file in one step.
///
/// Written straight over itself, a crash, a full disk or antivirus holding the file mid-write
/// left half a JSON file, and [`load`] reads that as empty: the whole history gone. So it's
/// written to a temp file beside it and renamed over the old one, which leaves either the old
/// history or the new, never a mix. A failure is logged, since nothing on screen says the row
/// wasn't kept.
fn save(dir: &Path, store: &Store) -> anyhow::Result<()> {
    let result = write_atomically(&store_path(dir), &serde_json::to_string_pretty(store)?);
    if let Err(e) = &result {
        log::warn!("download history: couldn't save {}: {e:#}", store_path(dir).display());
    }
    result
}

fn write_atomically(path: &Path, text: &str) -> anyhow::Result<()> {
    use anyhow::Context as _;
    use std::io::Write as _;
    let dir = path.parent().context("no parent folder")?;
    fs::create_dir_all(dir)?;
    // Named per write (process, counter), and created only if absent, so two saves can't share
    // a temp file and nothing already there is ever truncated.
    static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let name = path.file_name().context("no file name")?.to_string_lossy();
    let n = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let tmp = dir.join(format!(".{name}.{}-{n}.tmp", std::process::id()));
    // Only a file this call created is ever removed: if `create_new` fails, the name belongs
    // to someone else.
    let mut f = fs::OpenOptions::new().write(true).create_new(true).open(&tmp)?;
    let written = f
        .write_all(text.as_bytes())
        .and_then(|()| f.sync_all())
        .and_then(|()| {
            drop(f);
            fs::rename(&tmp, path)
        });
    if written.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    Ok(written?)
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// Note one download. Returns the stored record so the caller can show it without re-reading.
///
/// A record with nothing to name is dropped rather than stored: a row with a blank title tells
/// the user less than no row at all.
pub fn record(dir: &Path, new: NewDownload) -> anyhow::Result<Option<DownloadRecord>> {
    if new.title.trim().is_empty() && new.slug.trim().is_empty() {
        return Ok(None);
    }
    let mut store = load(dir);
    store.seq = store.seq.wrapping_add(1);
    let at = now_ms();
    let entry = DownloadRecord {
        id: format!("{at:x}-{}", store.seq),
        at,
        title: new.title,
        slug: new.slug,
        subpath: new.subpath,
        dest_folder: new.dest_folder,
        category_id: new.category_id,
        source: new.source,
        host: new.host,
        url: new.url,
        bytes: new.bytes,
        status: new.status,
        error: new.error,
    };
    if entry.status == "installed" && !entry.slug.is_empty() {
        // The mod is in now, so its earlier failures have nothing left to retry.
        store.records.retain(|r| !(r.slug == entry.slug && r.status == "failed"));
    }
    store.records.insert(0, entry.clone());
    store.records.truncate(MAX_RECORDS);
    save(dir, &store)?;
    Ok(Some(entry))
}

/// Everything recorded, newest first.
pub fn history(dir: &Path) -> Vec<DownloadRecord> {
    let mut records = load(dir).records;
    // Sorted on read as well as written: a store hand-edited or merged from another machine
    // should still come back in order.
    records.sort_by(|a, b| b.at.cmp(&a.at));
    records
}

/// Drop one row. Unknown ids are not an error — the row is gone either way.
pub fn forget(dir: &Path, id: &str) -> anyhow::Result<()> {
    let mut store = load(dir);
    let before = store.records.len();
    store.records.retain(|r| r.id != id);
    if store.records.len() != before {
        save(dir, &store)?;
    }
    Ok(())
}

/// Drop everything, keeping `seq` so ids stay unique against anything still on screen.
pub fn clear(dir: &Path) -> anyhow::Result<()> {
    let mut store = load(dir);
    store.records.clear();
    save(dir, &store)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "frost-downloads-test-{}-{name}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn sample(title: &str, status: &str) -> NewDownload {
        NewDownload {
            title: title.to_string(),
            slug: title.to_lowercase().replace(' ', "-"),
            subpath: "tracks".to_string(),
            dest_folder: "tracks".to_string(),
            category_id: Some(7),
            source: "site".to_string(),
            host: Some("MediaFire".to_string()),
            url: Some("https://example.invalid/file.pkz".to_string()),
            bytes: Some(1024),
            status: status.to_string(),
            error: None,
        }
    }

    #[test]
    fn a_record_round_trips() {
        let dir = tmp("roundtrip");
        record(&dir, sample("Cedar Ridge", "installed")).unwrap();

        let back = history(&dir);
        assert_eq!(back.len(), 1);
        assert_eq!(back[0].title, "Cedar Ridge");
        assert_eq!(back[0].host.as_deref(), Some("MediaFire"));
        assert!(back[0].at > 0, "a row with no time can't be sorted by time");
        let _ = fs::remove_dir_all(&dir);
    }

    /// The whole point of the page: the most recent download is the one at the top.
    #[test]
    fn history_comes_back_newest_first() {
        let dir = tmp("order");
        for n in 0..3 {
            record(&dir, sample(&format!("Track {n}"), "installed")).unwrap();
        }

        let back = history(&dir);
        assert_eq!(
            back.iter().map(|r| r.title.as_str()).collect::<Vec<_>>(),
            ["Track 2", "Track 1", "Track 0"]
        );
        let _ = fs::remove_dir_all(&dir);
    }

    /// Ids have to survive a burst: a bulk install writes several inside one millisecond, and a
    /// duplicate id would make dismissing one row dismiss another.
    #[test]
    fn ids_are_unique_across_a_burst() {
        let dir = tmp("ids");
        for n in 0..25 {
            record(&dir, sample(&format!("Track {n}"), "installed")).unwrap();
        }

        let ids: std::collections::HashSet<String> =
            history(&dir).into_iter().map(|r| r.id).collect();
        assert_eq!(ids.len(), 25);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_oldest_rows_fall_off_the_end() {
        let dir = tmp("cap");
        for n in 0..(MAX_RECORDS + 5) {
            record(&dir, sample(&format!("Track {n}"), "installed")).unwrap();
        }

        let back = history(&dir);
        assert_eq!(back.len(), MAX_RECORDS);
        assert_eq!(back[0].title, format!("Track {}", MAX_RECORDS + 4));
        assert!(
            !back.iter().any(|r| r.title == "Track 0"),
            "the cap drops the oldest, not the newest"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_failure_keeps_its_error() {
        let dir = tmp("failure");
        let mut failed = sample("Sandbox Park", "failed");
        failed.error = Some("Google Drive has hit this file's download limit".to_string());
        record(&dir, failed).unwrap();

        let back = history(&dir);
        assert_eq!(back[0].status, "failed");
        assert!(back[0].error.as_deref().unwrap().contains("download limit"));
        assert!(
            back[0].url.is_some(),
            "without the link the row can't offer a retry"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_install_resolves_that_mods_earlier_failures() {
        let dir = tmp("resolve");
        record(&dir, sample("Other", "failed")).unwrap();
        record(&dir, sample("WDR", "failed")).unwrap();
        record(&dir, sample("WDR", "failed")).unwrap();
        record(&dir, sample("WDR", "installed")).unwrap();

        let back = history(&dir);
        let rows: Vec<(&str, &str)> =
            back.iter().map(|r| (r.title.as_str(), r.status.as_str())).collect();
        assert_eq!(rows, [("WDR", "installed"), ("Other", "failed")]);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn forgetting_removes_only_that_row() {
        let dir = tmp("forget");
        record(&dir, sample("Keep", "installed")).unwrap();
        let drop = record(&dir, sample("Drop", "installed")).unwrap().unwrap();

        forget(&dir, &drop.id).unwrap();
        let back = history(&dir);
        assert_eq!(back.len(), 1);
        assert_eq!(back[0].title, "Keep");

        forget(&dir, "not-an-id").unwrap();
        assert_eq!(history(&dir).len(), 1, "an unknown id is a no-op");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn clearing_leaves_later_ids_unique() {
        let dir = tmp("clear");
        let first = record(&dir, sample("Old", "installed")).unwrap().unwrap();
        clear(&dir).unwrap();
        assert!(history(&dir).is_empty());

        let next = record(&dir, sample("New", "installed")).unwrap().unwrap();
        assert_ne!(first.id, next.id, "a cleared store must not reuse ids");
        let _ = fs::remove_dir_all(&dir);
    }

    /// Nothing here is worth failing an install over.
    #[test]
    fn missing_corrupt_and_nameless_are_survivable() {
        let dir = tmp("robust");
        assert!(history(&dir).is_empty(), "no file yet reads as no history");

        let mut nameless = sample("", "installed");
        nameless.slug = String::new();
        assert!(record(&dir, nameless).unwrap().is_none());
        assert!(history(&dir).is_empty(), "a nameless row is not worth a line");

        fs::write(store_path(&dir), "not json").unwrap();
        assert!(history(&dir).is_empty(), "a corrupt store reads as empty");
        // ...and writing over it recovers rather than erroring.
        record(&dir, sample("After", "installed")).unwrap();
        assert_eq!(history(&dir).len(), 1);
        let _ = fs::remove_dir_all(&dir);
    }

    /// Saving replaces the file whole and leaves no temp file behind.
    #[test]
    fn a_save_replaces_the_file_and_leaves_nothing_behind() {
        let dir = tmp("atomic");
        record(&dir, sample("One", "installed")).unwrap();
        record(&dir, sample("Two", "installed")).unwrap();
        let names: Vec<String> = fs::read_dir(&dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names, ["download-history.json"], "no temp file left over");
        assert_eq!(history(&dir).len(), 2);
        let _ = fs::remove_dir_all(&dir);
    }

    /// A save that can't be written fails and leaves the old history as it was, never half of
    /// a new one.
    #[test]
    fn a_failed_save_leaves_the_old_history_intact() {
        let dir = tmp("atomic-fail");
        record(&dir, sample("Kept", "installed")).unwrap();
        let before = fs::read(store_path(&dir)).unwrap();
        // Something in the way of the file's name: here, a folder at the temp's parent path.
        let blocked = dir.join("nested");
        fs::create_dir_all(&blocked).unwrap();
        fs::write(blocked.join("download-history.json"), "x").unwrap();
        let err = write_atomically(&blocked.join("download-history.json").join("child.json"), "new");
        assert!(err.is_err(), "writing under a file can't work");
        assert_eq!(fs::read(store_path(&dir)).unwrap(), before, "the real history untouched");

        // A rename that fails (the target is a folder) cleans up the temp it created.
        let target = dir.join("is-a-folder.json");
        fs::create_dir_all(target.join("inner")).unwrap();
        assert!(write_atomically(&target, "new").is_err());
        let leftovers = fs::read_dir(&dir)
            .unwrap()
            .filter(|e| e.as_ref().unwrap().file_name().to_string_lossy().ends_with(".tmp"))
            .count();
        assert_eq!(leftovers, 0, "no temp file left after a failed rename");
        let _ = fs::remove_dir_all(&dir);
    }

    /// Saves in the same instant each get their own temp file.
    #[test]
    fn saves_in_a_burst_do_not_share_a_temp_file() {
        let dir = tmp("atomic-burst");
        let handles: Vec<_> = (0..8)
            .map(|i| {
                let d = dir.clone();
                std::thread::spawn(move || write_atomically(&d.join("burst.json"), &format!("{i}")))
            })
            .collect();
        for h in handles {
            h.join().unwrap().expect("every save lands");
        }
        let names: Vec<String> = fs::read_dir(&dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names, ["burst.json"]);
        let _ = fs::remove_dir_all(&dir);
    }
}
