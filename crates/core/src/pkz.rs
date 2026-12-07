use anyhow::{bail, Context, Result};
use base64::Engine;
use image::ImageDecoder;
use serde::{Deserialize, Serialize};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::io::{Cursor, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::{Condvar, Mutex, Once, OnceLock};

/// ZIP local-file-header magic ("PK\x03\x04").
const ZIP_MAGIC: [u8; 4] = [0x50, 0x4b, 0x03, 0x04];

/// Longest edge of the card thumbnail, in pixels.
const THUMB_MAX: u32 = 192;

/// Longest edge of the full-size preview, in pixels.
const PREVIEW_MAX: u32 = 1100;

/// Longest edge of a manufacturer badge. It rides in the corner of a card, so it needs a
/// fraction of the pixels the card's own art does.
const LOGO_MAX: u32 = 96;

/// Ceiling on what a single preview decode may allocate. Track previews are often
/// uncompressed TGAs, and one oversized file shouldn't be able to claim hundreds of
/// megabytes just to end up as a 192px thumbnail.
const MAX_DECODE_BYTES: u64 = 64 * 1024 * 1024;

/// Widest/tallest preview we'll decode. Anything bigger is a mistake in the mod, not
/// something a card needs.
const MAX_DECODE_EDGE: u32 = 8192;

/// Largest legacy creator/GUID-locked archive the desktop app will materialize in memory.
/// These archives cannot be streamed by the optional reader, so accepting an arbitrarily large
/// backing file means one library card can allocate the entire file before preview decoding even
/// starts. Real locked tracks can be several hundred megabytes; this leaves room for those while
/// refusing multi-gigabyte archives that would push an ordinary PC into swap.
#[cfg(sidecar)]
const MAX_LOCKED_ARCHIVE_BYTES: u64 = 512 * 1024 * 1024;

// ===========================================================================
// Inspection gate
//
// Cracking a `.pkz` open is expensive: a seek-heavy read off disk, then a preview
// image decoded to a full-size bitmap before it's downscaled. The Library renders a
// card per installed mod and every card asks for its metadata at once, so a large
// collection would otherwise fan out into hundreds of concurrent blocking tasks —
// each holding tens of megabytes of decoded pixels and competing for the same disk.
// That is enough to push the whole machine into swap, not just stall the app.
//
// A small permit count keeps the work bounded no matter how many callers pile in.
// ===========================================================================

struct Gate {
    free: Mutex<usize>,
    ready: Condvar,
}

static INSPECT_GATE: OnceLock<Gate> = OnceLock::new();
static PROTECTED_READ_GATE: OnceLock<Gate> = OnceLock::new();

fn gate() -> &'static Gate {
    INSPECT_GATE.get_or_init(|| Gate {
        // Two to four at a time: enough to keep a disk busy, few enough that the
        // peak memory of concurrent image decodes stays bounded.
        free: Mutex::new(
            std::thread::available_parallelism()
                .map(|n| n.get().clamp(2, 4))
                .unwrap_or(2),
        ),
        ready: Condvar::new(),
    })
}

/// Held for the duration of one archive inspection; releases its slot on drop.
struct Permit(&'static Gate);

impl Drop for Permit {
    fn drop(&mut self) {
        // Recover from poisoning rather than propagating it — a panic in one
        // inspection must not wedge the gate for every later caller.
        *self.0.free.lock().unwrap_or_else(|e| e.into_inner()) += 1;
        self.0.ready.notify_one();
    }
}

fn acquire() -> Permit {
    let gate = gate();
    let mut free = gate.free.lock().unwrap_or_else(|e| e.into_inner());
    while *free == 0 {
        free = gate.ready.wait(free).unwrap_or_else(|e| e.into_inner());
    }
    *free -= 1;
    Permit(gate)
}

/// Legacy creator/GUID-locked archives are not stream-readable: their local reader first holds
/// the complete encrypted file. Keep those reads strictly serial while ordinary ZIP archives and
/// unpacked folders retain the wider inspection gate above.
fn acquire_protected_read() -> Permit {
    let gate = PROTECTED_READ_GATE.get_or_init(|| Gate {
        free: Mutex::new(1),
        ready: Condvar::new(),
    });
    let mut free = gate.free.lock().unwrap_or_else(|e| e.into_inner());
    while *free == 0 {
        free = gate.ready.wait(free).unwrap_or_else(|e| e.into_inner());
    }
    *free -= 1;
    Permit(gate)
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PkzMeta {
    pub locked: bool,
    pub name: Option<String>,
    pub author: Option<String>,
    pub location: Option<String>,
    /// In metres.
    pub length: Option<u32>,
    /// In metres.
    pub altitude: Option<i32>,
    pub thumbnail: Option<String>,
    /// The manufacturer's mark, as a `data:image/png;base64,…` badge. A bike ships one as
    /// `logo.tga`; tracks have none, and plenty of community bikes don't either.
    pub logo: Option<String>,
}

#[derive(Serialize, Deserialize)]
struct CacheEntry {
    mtime_ns: u128,
    size: u64,
    /// File name the entry was built from. Guards the (vanishingly unlikely) case of
    /// two different mods hashing to the same cache file.
    #[serde(default)]
    name: String,
    meta: PkzMeta,
}

/// Identity of a mod file for caching purposes: its name, size and mtime.
///
/// Deliberately *not* its full path. Pointing the app at a different MX Bikes folder —
/// a moved install, a second copy on another drive — used to change every key at once,
/// so a warm library went cold and re-inspected every archive in one burst. Windows
/// preserves both timestamps and sizes across a move or copy, so identity survives.
#[derive(Clone, Copy)]
struct Stamp {
    size: u64,
    mtime_ns: u128,
}

fn stamp(path: &str) -> Result<Stamp> {
    let file_meta = std::fs::metadata(path).with_context(|| format!("stat {path}"))?;
    Ok(Stamp {
        size: file_meta.len(),
        mtime_ns: file_meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_nanos())
            .unwrap_or(0),
    })
}

fn file_name_of(path: &str) -> String {
    Path::new(path)
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// What the cache calls one archive — or one track inside a shared one.
///
/// The stock tracks all live in a single `tracks.pkz`, so the file's own name identifies
/// fifteen different things. Without the prefix here they collide on one key and the Library
/// paints Forest Raceway's name and art on every one of them.
fn cache_name(path: &str, prefix: Option<&str>) -> String {
    let name = file_name_of(path);
    match prefix.map(str::trim).filter(|p| !p.is_empty()) {
        Some(p) => format!("{name}#{}", p.trim_matches('/').to_ascii_lowercase()),
        None => name,
    }
}

pub fn read_meta_cached(app: &tauri::AppHandle, path: &str) -> Result<PkzMeta> {
    read_meta_cached_under(app, path, None)
}

/// Metadata for one track inside a shared archive, cached per track.
///
/// `prefix` names the folder inside `path` — `tracks/motocross/forest` for a stock track. With
/// `None` this is [`read_meta_cached`] and reads the whole archive.
///
/// Worth caching hard: the uncached read walks a 1.7 GB central directory and decodes a
/// full-size TGA, and the Library asks for fifteen of them the moment the Tracks tab opens.
pub fn read_meta_cached_under(
    app: &tauri::AppHandle,
    path: &str,
    prefix: Option<&str>,
) -> Result<PkzMeta> {
    let stamp = stamp(path)?;
    let cache_file = cache_path(app, path, prefix, stamp);
    if let Some(meta) = cache_file.as_deref().and_then(|cf| read_cache(cf, path, prefix, stamp)) {
        return Ok(meta);
    }

    // Only genuine misses queue for the disk + decode work.
    let _permit = acquire();
    // Someone ahead of us in the queue may have been inspecting this very file.
    if let Some(meta) = cache_file.as_deref().and_then(|cf| read_cache(cf, path, prefix, stamp)) {
        return Ok(meta);
    }

    let meta = match prefix {
        // `read_meta_and_preview_under` takes its own permit, and we are already holding one.
        Some(p) => inspect_zip_under(Path::new(path), Some(p))?.0,
        None => read_meta(Path::new(path))?,
    };
    if let Some(cf) = &cache_file {
        write_cache(cf, path, prefix, stamp, &meta);
    }
    Ok(meta)
}

/// Metadata for `path` only if it's already cached — never opens the archive.
///
/// Lets the Library paint every card it has seen before in one pass, leaving the
/// gated inspection above for the handful of entries that are genuinely new.
pub fn read_meta_if_cached(app: &tauri::AppHandle, path: &str) -> Option<PkzMeta> {
    read_meta_if_cached_under(app, path, None)
}

/// The same, for one track inside a shared archive.
pub fn read_meta_if_cached_under(
    app: &tauri::AppHandle,
    path: &str,
    prefix: Option<&str>,
) -> Option<PkzMeta> {
    let stamp = stamp(path).ok()?;
    let cache_file = cache_path(app, path, prefix, stamp)?;
    read_cache(&cache_file, path, prefix, stamp)
}

fn read_cache(cache_file: &Path, path: &str, prefix: Option<&str>, stamp: Stamp) -> Option<PkzMeta> {
    let bytes = std::fs::read(cache_file).ok()?;
    let entry: CacheEntry = serde_json::from_slice(&bytes).ok()?;
    let same_file = entry.mtime_ns == stamp.mtime_ns
        && entry.size == stamp.size
        && entry.name == cache_name(path, prefix);
    same_file.then_some(entry.meta)
}

fn write_cache(cache_file: &Path, path: &str, prefix: Option<&str>, stamp: Stamp, meta: &PkzMeta) {
    if let Some(parent) = cache_file.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let entry = CacheEntry {
        mtime_ns: stamp.mtime_ns,
        size: stamp.size,
        name: cache_name(path, prefix),
        meta: meta.clone(),
    };
    if let Ok(bytes) = serde_json::to_vec(&entry) {
        let _ = std::fs::write(cache_file, bytes);
    }
}

/// Bumped when the key changes shape, so stale entries are ignored rather than
/// misread. The previous generation was keyed on the absolute path.
// v4: a bike's `logo.tga` is carried as its own badge rather than ranked as preview art,
// so every v3 bike entry holds the wrong picture.
// v5: transparent padding is removed from badges, so the mark itself (rather than its source
// canvas) is centred on the card.
const CACHE_DIR: &str = "pkz-meta-v5";

fn cache_path(
    app: &tauri::AppHandle,
    source: &str,
    prefix: Option<&str>,
    stamp: Stamp,
) -> Option<PathBuf> {
    let cache_root = crate::config::cache_dir(app)?;
    drop_stale_cache(&cache_root);

    let mut hasher = DefaultHasher::new();
    cache_name(source, prefix).hash(&mut hasher);
    stamp.size.hash(&mut hasher);
    stamp.mtime_ns.hash(&mut hasher);
    Some(cache_root.join(CACHE_DIR).join(format!("{:016x}.json", hasher.finish())))
}

/// Clear out superseded generations once per run — nothing will ever read them again.
fn drop_stale_cache(cache_root: &Path) {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        for old in ["pkz-meta", "pkz-meta-v2", "pkz-meta-v3", "pkz-meta-v4"] {
            let _ = std::fs::remove_dir_all(cache_root.join(old));
        }
    });
}

pub fn read_meta(path: &Path) -> Result<PkzMeta> {
    Ok(inspect(path)?.0)
}

pub fn read_preview(path: &Path) -> Result<Option<String>> {
    read_preview_at(path, PREVIEW_MAX)
}

/// [`read_preview`] no larger than `max` on its longest edge, for small cards.
pub fn read_preview_at(path: &Path, max: u32) -> Result<Option<String>> {
    let _permit = acquire();
    let (_, image) = inspect(path)?;
    Ok(image.and_then(|(name, bytes)| make_thumbnail(&name, &bytes, max)))
}

/// The metadata and full-size preview for **one folder** inside a plain-zip archive.
///
/// [`read_meta`] and [`read_preview`] answer about a whole archive, which is right for a mod:
/// one `.pkz` is one thing. The game's own content is packed the other way round — every stock
/// track sits in a single `tracks.pkz` under `tracks/<category>/<id>/` — so asking those two
/// about it would return whichever track happened to sort first. Scoping the name list to a
/// prefix lets the same `.ini`-and-image logic answer about the track actually wanted.
///
/// `prefix` is matched case-insensitively and needs no trailing slash. Only plain zips are
/// handled: this exists for the game's archives, which are plain zips.
pub fn read_meta_and_preview_under(
    path: &Path,
    prefix: &str,
) -> Result<(PkzMeta, Option<String>)> {
    let _permit = acquire();
    let (meta, image) = inspect_zip_under(path, Some(prefix))?;
    let preview = image.and_then(|(name, bytes)| make_thumbnail(&name, &bytes, PREVIEW_MAX));
    Ok((meta, preview))
}

/// Top-level `.ini`: fewest path segments, then shortest. Never Windows' `desktop.ini`: a pack
/// zipped from an Explorer-customised folder carries one next to the real file, and being
/// shorter it won, so the pack read as having no `pic`, no name and no length.
fn top_ini_index(names: &[String]) -> Option<usize> {
    names
        .iter()
        .enumerate()
        .filter(|(_, n)| n.to_ascii_lowercase().ends_with(".ini") && base_stem(n) != "desktop")
        .min_by_key(|(_, n)| (n.matches('/').count(), n.len()))
        .map(|(i, _)| i)
}

fn dir_of(name: &str) -> String {
    name.rsplit_once('/')
        .map(|(d, _)| d.to_string())
        .unwrap_or_default()
}

fn inspect(path: &Path) -> Result<(PkzMeta, Option<(String, Vec<u8>)>)> {
    if path.is_dir() {
        inspect_dir(path)
    } else {
        inspect_zip(path)
    }
}

fn inspect_zip(path: &Path) -> Result<(PkzMeta, Option<(String, Vec<u8>)>)> {
    inspect_zip_under(path, None)
}

/// `inspect_zip`, optionally narrowed to one folder inside the archive.
///
/// The entry indices are carried alongside the names rather than assumed to line up with
/// them: a name list built by dropping unreadable entries no longer indexes the archive,
/// and a filtered one never did.
fn inspect_zip_under(
    path: &Path,
    prefix: Option<&str>,
) -> Result<(PkzMeta, Option<(String, Vec<u8>)>)> {
    let mut file = std::fs::File::open(path).with_context(|| format!("open {path:?}"))?;

    // Plain `.pkz` starts with the ZIP local-file magic; else it's a non-plain
    // archive. If this build has the optional reader it can still surface the name +
    // preview (see `inspect_locked`); otherwise it stays an anonymous locked entry.
    let mut magic = [0u8; 4];
    if file.read(&mut magic).unwrap_or(0) < 4 || magic != ZIP_MAGIC {
        // A prefix only ever addresses the game's own archives, which are plain zips.
        return match prefix {
            None => inspect_locked(path),
            Some(_) => Ok((locked(), None)),
        };
    }
    file.seek(SeekFrom::Start(0))?;

    let mut archive = match zip::ZipArchive::new(file) {
        Ok(a) => a,
        // Had the magic but won't open (truncated/odd) — treat like locked.
        Err(_) => return Ok((locked(), None)),
    };

    // The prefix is compared against the entry with its separators normalised, so an
    // archive written with backslashes matches too.
    let keep = prefix.map(|p| {
        let p = p.replace('\\', "/").trim_matches('/').to_ascii_lowercase();
        format!("{p}/")
    });
    let entries: Vec<(usize, String)> = (0..archive.len())
        .filter_map(|i| archive.by_index(i).ok().map(|f| (i, f.name().map(|n| n.replace('\\', "/")).unwrap_or_default())))
        .filter(|(_, n)| match &keep {
            None => true,
            Some(k) => n.to_ascii_lowercase().starts_with(k),
        })
        .collect();
    let names: Vec<String> = entries.iter().map(|(_, n)| n.clone()).collect();
    let at = |i: usize| entries[i].0;

    let mut meta = PkzMeta::default();
    let mut pic: Option<String> = None;
    let mut ini_dir = String::new();

    if let Some(idx) = top_ini_index(&names) {
        ini_dir = dir_of(&names[idx]);
        if let Ok(mut f) = archive.by_index(at(idx)) {
            let mut bytes = Vec::new();
            if f.read_to_end(&mut bytes).is_ok() {
                parse_ini(&String::from_utf8_lossy(&bytes), &mut meta, &mut pic);
            }
        }
    }

    let mut image = None;
    let picked = pick_decodable(&names, &ini_dir, pic.as_deref(), |i| {
        let mut f = archive.by_index(at(i)).ok()?;
        let mut bytes = Vec::new();
        f.read_to_end(&mut bytes).ok()?;
        Some(bytes)
    });
    if let Some((i, bytes, thumb)) = picked {
        meta.thumbnail = Some(thumb);
        image = Some((names[i].clone(), bytes));
    }

    if let Some(logo_idx) = logo_index(&names) {
        if let Ok(mut f) = archive.by_index(at(logo_idx)) {
            let mut bytes = Vec::new();
            if f.read_to_end(&mut bytes).is_ok() {
                meta.logo = make_badge(&names[logo_idx], &bytes, LOGO_MAX);
            }
        }
    }

    Ok((meta, image))
}

fn inspect_dir(dir: &Path) -> Result<(PkzMeta, Option<(String, Vec<u8>)>)> {
    // Walk a few levels deep — enough to find the `.ini` and a preview.
    let mut rels: Vec<(String, PathBuf)> = Vec::new();
    for entry in crate::linkwalk::walk_depth(dir, 3)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        if !entry.file_type().is_file() {
            continue;
        }
        if let Ok(r) = entry.path().strip_prefix(dir) {
            rels.push((
                r.to_string_lossy().replace('\\', "/"),
                entry.path().to_path_buf(),
            ));
        }
    }
    let names: Vec<String> = rels.iter().map(|(n, _)| n.clone()).collect();

    let mut meta = PkzMeta::default();
    let mut pic: Option<String> = None;
    let mut ini_dir = String::new();

    if let Some(idx) = top_ini_index(&names) {
        ini_dir = dir_of(&names[idx]);
        if let Ok(bytes) = std::fs::read(&rels[idx].1) {
            parse_ini(&String::from_utf8_lossy(&bytes), &mut meta, &mut pic);
        }
    }

    let mut image = None;
    let picked = pick_decodable(&names, &ini_dir, pic.as_deref(), |i| {
        std::fs::read(&rels[i].1).ok()
    });
    if let Some((i, bytes, thumb)) = picked {
        meta.thumbnail = Some(thumb);
        image = Some((names[i].clone(), bytes));
    }

    if let Some(logo_idx) = logo_index(&names) {
        if let Ok(bytes) = std::fs::read(&rels[logo_idx].1) {
            meta.logo = make_badge(&names[logo_idx], &bytes, LOGO_MAX);
        }
    }

    Ok((meta, image))
}

fn locked() -> PkzMeta {
    PkzMeta {
        locked: true,
        ..Default::default()
    }
}

/// Build a `PkzMeta` (+ preview image) from already-decoded `(name, bytes)` entries,
/// reusing the same `.ini`/image selection as the plain-zip path.
#[cfg(sidecar)]
fn meta_from_entries(entries: &[(String, Vec<u8>)]) -> (PkzMeta, Option<(String, Vec<u8>)>) {
    let names: Vec<String> = entries.iter().map(|(n, _)| n.replace('\\', "/")).collect();
    let mut meta = PkzMeta::default();
    let mut pic: Option<String> = None;
    let mut ini_dir = String::new();

    if let Some(idx) = top_ini_index(&names) {
        ini_dir = dir_of(&names[idx]);
        parse_ini(&String::from_utf8_lossy(&entries[idx].1), &mut meta, &mut pic);
    }

    let mut image = None;
    let picked = pick_decodable(&names, &ini_dir, pic.as_deref(), |i| Some(entries[i].1.clone()));
    if let Some((i, bytes, thumb)) = picked {
        meta.thumbnail = Some(thumb);
        image = Some((names[i].clone(), bytes));
    }

    if let Some(logo_idx) = logo_index(&names) {
        meta.logo = make_badge(&names[logo_idx], &entries[logo_idx].1, LOGO_MAX);
    }
    (meta, image)
}

/// The entries worth inflating from a creator-locked archive, after its descriptor has been
/// read. The directory is cheap to inspect, while a track may contain hundreds of image
/// textures; reading all of those before choosing one made large locked tracks lose their card
/// art as soon as any unrelated texture failed.
fn locked_art_indices(names: &[String], ini_dir: &str, pic: Option<&str>) -> Vec<usize> {
    let mut out = Vec::new();
    if let Some(i) = pick_image(names, ini_dir, pic) {
        out.push(i);
    }
    if let Some(i) = logo_index(names) {
        if !out.contains(&i) {
            out.push(i);
        }
    }
    out
}

#[cfg(sidecar)]
fn same_entry(a: &str, b: &str) -> bool {
    a.replace('\\', "/")
        .eq_ignore_ascii_case(&b.replace('\\', "/"))
}

/// A non-plain (creator-locked) archive. If this build carries the optional reader, pull only
/// its descriptor and chosen preview so the entry shows its real name/author/thumb (still
/// flagged `locked`); otherwise the sidecar read bails and it stays anonymous.
///
/// Listing the encrypted directory does not inflate payloads. That lets this mirror the plain
/// ZIP path: choose one image by name first, then read only that image instead of every texture
/// the track happens to carry.
fn inspect_locked(path: &Path) -> Result<(PkzMeta, Option<(String, Vec<u8>)>)> {
    if crate::securesource::is_secured(path) {
        bail!(SECURED_IN_GAME_ONLY);
    }
    #[cfg(not(sidecar))]
    {
        let _ = path;
        Ok((locked(), None))
    }
    #[cfg(sidecar)]
    {
        inspect_locked_with_reader(path)
    }
}

#[cfg(sidecar)]
fn inspect_locked_with_reader(path: &Path) -> Result<(PkzMeta, Option<(String, Vec<u8>)>)> {
    // The optional legacy reader needs the complete encrypted file. Read that backing allocation
    // once, under the serial protected-read gate, then reuse it for the directory and selected
    // payload passes below. Calling the path-based readers here used to read the same large file
    // once for names, once for the descriptor, and once more for card art.
    // Keep the serial permit for the lifetime of the backing bytes, not just the disk call. If it
    // were dropped after `read`, four queued inspections could each retain a 512 MB allocation
    // while decrypting and decoding their previews.
    let _protected = acquire_protected_read();
    let bytes = read_locked_backing_once(path)?;
    let Ok(names) = entry_names_bytes(&bytes) else {
        return Ok((locked(), None));
    };

    let ini_name = top_ini_index(&names).map(|i| names[i].clone());
    let mut entries = match ini_name.as_deref() {
        Some(want) => {
            read_selected_bytes(&bytes, |name| same_entry(name, want)).unwrap_or_default()
        }
        None => Vec::new(),
    };

    let mut declared_pic = None;
    let ini_dir = ini_name.as_deref().map(dir_of).unwrap_or_default();
    if let Some((_, bytes)) = entries.first() {
        let mut scratch = PkzMeta::default();
        parse_ini(
            &String::from_utf8_lossy(bytes),
            &mut scratch,
            &mut declared_pic,
        );
    }

    let art_names: Vec<String> = locked_art_indices(&names, &ini_dir, declared_pic.as_deref())
        .into_iter()
        .map(|i| names[i].clone())
        .collect();
    if !art_names.is_empty() {
        match read_selected_bytes(&bytes, |name| {
            art_names.iter().any(|want| same_entry(name, want))
        }) {
            Ok(mut art) => entries.append(&mut art),
            Err(_) => return Ok((locked(), None)),
        }
    }

    if entries.is_empty() {
        return Ok((locked(), None));
    }

    let (mut meta, image) = meta_from_entries(&entries);
    // It's still creator-locked — keep the badge; we only surfaced its preview.
    meta.locked = true;
    Ok((meta, image))
}

/// Read one non-plain archive into its single caller-owned backing allocation.
///
/// The metadata check is intentionally before `std::fs::read`: that function sizes its initial
/// allocation from the file, so checking only the returned vector would already be too late for
/// the resource spike this guard exists to prevent.
#[cfg(sidecar)]
fn read_locked_backing_once(path: &Path) -> Result<Vec<u8>> {
    if crate::securesource::is_secured(path) {
        bail!(SECURED_IN_GAME_ONLY);
    }
    read_file_capped_with(path, MAX_LOCKED_ARCHIVE_BYTES, |path| std::fs::read(path))
}

fn read_file_capped_with(
    path: &Path,
    max_bytes: u64,
    read: impl FnOnce(&Path) -> std::io::Result<Vec<u8>>,
) -> Result<Vec<u8>> {
    let size = std::fs::metadata(path)
        .with_context(|| format!("stat {path:?}"))?
        .len();
    if size > max_bytes {
        bail!(
            "archive is {} MiB, past the {} MiB in-memory legacy archive limit",
            size / (1024 * 1024),
            max_bytes / (1024 * 1024),
        );
    }
    let bytes = read(path).with_context(|| format!("read {path:?}"))?;
    if bytes.len() as u64 > max_bytes {
        bail!("archive grew past the in-memory legacy archive limit while being read");
    }
    Ok(bytes)
}

fn parse_ini(text: &str, meta: &mut PkzMeta, pic: &mut Option<String>) {
    let mut section = String::new();
    let clean = |v: &str| {
        let v = v.trim();
        if v.is_empty() {
            None
        } else {
            Some(v.to_string())
        }
    };

    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
            continue;
        }
        if let Some(inner) = line.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
            section = inner.trim().to_ascii_lowercase();
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim().to_ascii_lowercase();
        let value = value.trim();

        match (section.as_str(), key.as_str()) {
            ("info", "name") => meta.name = clean(value),
            // Fall back to short_name only if a real name wasn't given.
            ("info", "short_name") => {
                if meta.name.is_none() {
                    meta.name = clean(value);
                }
            }
            ("info", "length") => meta.length = value.parse().ok().filter(|&l| l > 0),
            ("info", "altitude") => meta.altitude = value.parse().ok(),
            ("ui", "author") => meta.author = clean(value),
            ("ui", "location") => meta.location = clean(value),
            ("ui", "pic") => *pic = clean(value),
            _ => {}
        }
    }
}

fn pick_image(names: &[String], ini_dir: &str, pic: Option<&str>) -> Option<usize> {
    image_candidates(names, ini_dir, pic).into_iter().next()
}

/// Every image worth trying as the preview, best first: the `.ini`'s own `pic` (any format the
/// decoder knows, `.dds` included), then the remaining images by name score. Only the first
/// that decodes to something plausible is used, see [`pick_decodable`].
fn image_candidates(names: &[String], ini_dir: &str, pic: Option<&str>) -> Vec<usize> {
    let mut out = Vec::new();
    if let Some(pic) = pic {
        let want = join_entry(ini_dir, pic).to_ascii_lowercase();
        if let Some(i) = names.iter().position(|n| n.to_ascii_lowercase() == want) {
            out.push(i);
        }
    }

    // No usable `pic` (or it would not decode) — the best-scoring images, a handful at most.
    let mut ranked: Vec<usize> = names
        .iter()
        .enumerate()
        .filter(|(i, n)| {
            is_image(n) && !is_bike_artwork(n) && !is_hud_font(n) && !out.contains(i)
        })
        .map(|(i, _)| i)
        .collect();
    ranked.sort_by_key(|&i| (std::cmp::Reverse(image_score(&names[i])), std::cmp::Reverse(i)));
    out.extend(ranked.into_iter().take(MAX_PREVIEW_CANDIDATES));
    out
}

/// How many fallback images are decoded before giving up on a pack that has no picture.
const MAX_PREVIEW_CANDIDATES: usize = 6;

/// The first candidate that reads and decodes to a plausible picture: its index, bytes and
/// card thumbnail. A `pic` the decoder cannot read, or a glyph strip standing in for a photo,
/// falls through to the next candidate instead of becoming the hero image.
fn pick_decodable(
    names: &[String],
    ini_dir: &str,
    pic: Option<&str>,
    mut read: impl FnMut(usize) -> Option<Vec<u8>>,
) -> Option<(usize, Vec<u8>, String)> {
    for i in image_candidates(names, ini_dir, pic) {
        let Some(bytes) = read(i) else { continue };
        if let Some(thumb) = make_thumbnail(&names[i], &bytes, THUMB_MAX) {
            return Some((i, bytes, thumb));
        }
    }
    None
}

/// The digit and letter strips a track's `gfx.cfg` draws its timer and standings from
/// (`number.tga`, `number_standings.tga`): HUD fonts on transparency, never a picture of the
/// track. Their colour channel under the alpha is a flat fill with a fine stripe pattern.
fn is_hud_font(name: &str) -> bool {
    base_stem(name).starts_with("number")
}

/// A path's file name without its extension, folded to lower case.
fn base_stem(name: &str) -> String {
    let base = name.rsplit('/').next().unwrap_or(name);
    base.rsplit_once('.').map_or(base, |(stem, _)| stem).to_ascii_lowercase()
}

/// The three image slots a bike fills with its own artwork, none of which is a picture of
/// the bike: `logo` is the maker's mark (carried as a badge instead), `team` a 32x64 number
/// strip, `garage` the backdrop behind it. Ranked against each other one of them always won,
/// and since all three are drawn on transparency the card got a solid slab of whatever colour
/// sat under the alpha. An explicit `pic =` in the `.ini` still wins, as it always did.
fn is_bike_artwork(name: &str) -> bool {
    matches!(base_stem(name).as_str(), "logo" | "team" | "garage")
}

/// Where the manufacturer's mark lives, shallowest first. Only `logo` counts: the `team.tga`
/// beside it is the team's mark, not the maker's.
fn logo_index(names: &[String]) -> Option<usize> {
    names
        .iter()
        .enumerate()
        .filter(|(_, n)| is_image(n) && base_stem(n) == "logo")
        .min_by_key(|(_, n)| (n.matches('/').count(), n.len()))
        .map(|(i, _)| i)
}

fn join_entry(dir: &str, pic: &str) -> String {
    let pic = pic.replace('\\', "/");
    if dir.is_empty() {
        pic
    } else {
        format!("{dir}/{pic}")
    }
}

fn is_image(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    n.ends_with(".png") || n.ends_with(".jpg") || n.ends_with(".jpeg") || n.ends_with(".tga") || n.ends_with(".bmp")
}

fn image_score(name: &str) -> i32 {
    let n = name.to_ascii_lowercase();
    let mut score = 0;
    if n.contains("trackimage") || n.contains("preview") {
        score += 30;
    }
    if n.contains("image") || n.contains("info") || n.contains("thumb") {
        score += 10;
    }
    // Browser-native formats are cheaper/safer to decode than TGA.
    if n.ends_with(".png") || n.ends_with(".jpg") || n.ends_with(".jpeg") {
        score += 2;
    }
    score
}

/// Allocation ceiling applied to every preview decode. Without it a single
/// mis-authored image can claim far more memory than the thumbnail it produces.
fn decode_limits() -> image::Limits {
    let mut limits = image::Limits::no_limits();
    limits.max_alloc = Some(MAX_DECODE_BYTES);
    limits.max_image_width = Some(MAX_DECODE_EDGE);
    limits.max_image_height = Some(MAX_DECODE_EDGE);
    limits
}

/// TGA carries no magic a format guess can find, so it is named by its extension; everything
/// else is sniffed.
fn decode_image(name: &str, bytes: &[u8]) -> Option<image::DynamicImage> {
    if name.to_ascii_lowercase().ends_with(".tga") {
        let mut dec = image::codecs::tga::TgaDecoder::new(Cursor::new(bytes)).ok()?;
        dec.set_limits(decode_limits()).ok()?;
        image::DynamicImage::from_decoder(dec).ok()
    } else {
        let mut reader = image::ImageReader::new(Cursor::new(bytes))
            .with_guessed_format()
            .ok()?;
        reader.limits(decode_limits());
        reader.decode().ok()
    }
}

/// A logo, kept as PNG so its transparency survives. Every one of these marks is drawn on an
/// empty background — flattening a Honda badge to RGB hands you a solid red square.
fn make_badge(name: &str, bytes: &[u8], max: u32) -> Option<String> {
    let rgba = decode_image(name, bytes)?.to_rgba8();

    // OEM logos are authored on a square 250/256px canvas, but the mark is not necessarily
    // centred inside it. CSS can only centre that canvas; translating it by a fixed amount just
    // trades one manufacturer's error for another. Crop to the pixels that can actually be seen
    // first, then preserve their aspect ratio when the badge is reduced.
    let (mut left, mut top, mut right, mut bottom) = (rgba.width(), rgba.height(), 0, 0);
    for (x, y, pixel) in rgba.enumerate_pixels() {
        if pixel.0[3] != 0 {
            left = left.min(x);
            top = top.min(y);
            right = right.max(x);
            bottom = bottom.max(y);
        }
    }
    if left > right || top > bottom {
        return None;
    }

    let visible = image::imageops::crop_imm(
        &rgba,
        left,
        top,
        right - left + 1,
        bottom - top + 1,
    )
    .to_image();
    let badge = image::DynamicImage::ImageRgba8(visible).thumbnail(max, max);
    let mut png = Vec::new();
    badge
        .write_to(&mut Cursor::new(&mut png), image::ImageFormat::Png)
        .ok()?;
    let b64 = base64::engine::general_purpose::STANDARD.encode(&png);
    Some(format!("data:image/png;base64,{b64}"))
}

/// Whether a decoded picture can be a photo of anything: not a sliver (a font strip or a
/// mis-sized texture is 5:1 or worse), not a flat fill, and not nearly all transparent. The
/// last two are what a wrongly-decoded texture tends to look like.
fn plausible_picture(img: &image::DynamicImage) -> bool {
    let (w, h) = (img.width(), img.height());
    if w < 8 || h < 8 || w.max(h) > h.min(w).saturating_mul(MAX_PICTURE_ASPECT) {
        return false;
    }
    // Judge a small version: cheap, and averaging keeps the stripes of a bad decode visible
    // as variance only if they are real structure.
    let small = img.thumbnail(32, 32).to_rgba8();
    let (mut sum, mut sum_sq, mut n, mut opaque) = (0f64, 0f64, 0f64, 0u32);
    for p in small.pixels() {
        let [r, g, b, a] = p.0;
        if a >= 16 {
            opaque += 1;
        }
        let l = 0.299 * r as f64 + 0.587 * g as f64 + 0.114 * b as f64;
        sum += l;
        sum_sq += l * l;
        n += 1.0;
    }
    if n == 0.0 || (opaque as f64) < n * 0.25 {
        return false;
    }
    let mean = sum / n;
    let std = (sum_sq / n - mean * mean).max(0.0).sqrt();
    std >= MIN_PICTURE_STDDEV
}

/// The widest a preview may be before it is a strip rather than a picture.
const MAX_PICTURE_ASPECT: u32 = 5;
/// Luminance spread (0-255) below which an image is a flat fill.
const MIN_PICTURE_STDDEV: f64 = 3.0;

fn make_thumbnail(name: &str, bytes: &[u8], max: u32) -> Option<String> {
    let img = decode_image(name, bytes)?;
    if !plausible_picture(&img) {
        return None;
    }

    // Drop to RGB — JPEG can't hold the alpha a TGA may decode to.
    let thumb = image::DynamicImage::ImageRgb8(img.thumbnail(max, max).to_rgb8());
    let mut jpg = Vec::new();
    thumb
        .write_to(&mut Cursor::new(&mut jpg), image::ImageFormat::Jpeg)
        .ok()?;
    let b64 = base64::engine::general_purpose::STANDARD.encode(&jpg);
    Some(format!("data:image/jpeg;base64,{b64}"))
}

pub fn is_plain_zip(path: &Path) -> bool {
    mxb_content::is_plain_zip(path)
}

/// Whether these bytes are a sealed blob only the sidecar opens, judged from the header alone.
pub fn is_sidecar_blob(bytes: &[u8]) -> bool {
    #[cfg(sidecar)]
    {
        return crate::sidecar::handles(bytes);
    }
    #[cfg(not(sidecar))]
    {
        let _ = bytes;
        false
    }
}

/// Whether this player may open something locked to `locked_to`, as the game itself decides:
/// the public lock (all zeros) opens for anyone, a GUID lock only for the player it names.
/// `me` is that player's GUID as Steam reports it, asked only for a GUID lock, and never a GUID
/// anyone typed in: a typed one would let any player open anyone's work.
#[cfg(any(sidecar, test))]
fn owner_may_open(locked_to: Option<&str>, me: impl FnOnce() -> Option<String>) -> bool {
    match locked_to {
        None => true,
        Some(g) if g.bytes().all(|b| b == b'0') => true,
        Some(g) => me().is_some_and(|me| me.eq_ignore_ascii_case(g)),
    }
}

#[cfg(sidecar)]
const LOCKED_TO_ANOTHER_PLAYER: &str = "locked to another player, and opens only for them";

#[cfg(sidecar)]
fn ensure_owner(locked_to: Option<String>) -> Result<()> {
    if !owner_may_open(locked_to.as_deref(), crate::steamid::local_guid) {
        bail!(LOCKED_TO_ANOTHER_PLAYER);
    }
    Ok(())
}

pub fn read_sidecar_blob(bytes: &[u8]) -> Option<Vec<u8>> {
    #[cfg(sidecar)]
    {
        if crate::sidecar::handles(bytes) {
            ensure_owner(crate::sidecar::locked_guid(bytes)).ok()?;
            let _protected = acquire_protected_read();
            return crate::sidecar::read_blob(bytes).ok();
        }
    }
    let _ = bytes;
    None
}

const SECURED_IN_GAME_ONLY: &str = "secured content is opened only inside the game process";

pub fn read_all(path: &Path) -> Result<Vec<(String, Vec<u8>)>> {
    if crate::securesource::is_secured(path) {
        bail!(SECURED_IN_GAME_ONLY);
    }
    if is_plain_zip(path) {
        return mxb_content::read_selected(path, u64::MAX, |_| true);
    }
    let _protected = acquire_protected_read();
    #[cfg(sidecar)]
    {
        ensure_owner(crate::sidecar::locked_guid_of(path))?;
        return crate::sidecar::read_all(path);
    }
    #[cfg(not(sidecar))]
    bail!("unsupported .pkz (can't read) for {path:?}");
}

pub fn read_selected(
    path: &Path,
    keep: impl Fn(&str) -> bool + Copy,
) -> Result<Vec<(String, Vec<u8>)>> {
    if crate::securesource::is_secured(path) {
        bail!(SECURED_IN_GAME_ONLY);
    }
    if is_plain_zip(path) {
        return mxb_content::read_selected(path, u64::MAX, keep);
    }
    let _protected = acquire_protected_read();
    #[cfg(sidecar)]
    {
        ensure_owner(crate::sidecar::locked_guid_of(path))?;
        return crate::sidecar::read_selected(path, keep);
    }
    #[cfg(not(sidecar))]
    bail!("unsupported .pkz (can't read) for {path:?}");
}

/// Just the entry names — no payload is inflated and no preview image is decoded.
///
/// "What kind of thing is this?" is answerable from the file list alone, and answering it
/// that way is the difference between a dropped 400 MB track being identified instantly and
/// the window sitting still while its preview art is decoded and rescaled. The name-collecting
/// `keep` closure always returns `false`, so the archive is walked but nothing is read out.
pub fn entry_names(path: &Path) -> Result<Vec<String>> {
    if crate::securesource::is_secured(path) {
        bail!(SECURED_IN_GAME_ONLY);
    }
    if is_plain_zip(path) {
        return mxb_content::entry_names(path);
    }
    let _protected = acquire_protected_read();
    // Past the owner check on purpose: names are not content, and without them a bike locked
    // to another player can't even be recognised as a bike when it is installed.
    #[cfg(sidecar)]
    {
        let names = std::cell::RefCell::new(Vec::new());
        crate::sidecar::read_selected(path, |n| {
            names.borrow_mut().push(n.replace('\\', "/"));
            false
        })?;
        return Ok(names.into_inner());
    }
    #[cfg(not(sidecar))]
    bail!("unsupported .pkz (can't read) for {path:?}");
}

// Kept beside the other archive readers; no caller today.
#[allow(dead_code)]
pub fn read_entry(path: &Path, file_name: &str) -> Result<Option<Vec<u8>>> {
    if crate::securesource::is_secured(path) {
        bail!(SECURED_IN_GAME_ONLY);
    }
    if is_plain_zip(path) {
        return Ok(mxb_content::read_selected(path, u64::MAX, |name| {
            name.rsplit('/')
                .next()
                .is_some_and(|base| base.eq_ignore_ascii_case(file_name))
        })?
        .into_iter()
        .next()
        .map(|(_, bytes)| bytes));
    }
    let _protected = acquire_protected_read();
    #[cfg(sidecar)]
    {
        ensure_owner(crate::sidecar::locked_guid_of(path))?;
        if let Some(bytes) = crate::sidecar::read_entry(path, file_name)? {
            return Ok(Some(bytes));
        }
        return Ok(None);
    }
    #[cfg(not(sidecar))]
    bail!("unsupported .pkz (can't read {file_name}) for {path:?}");
}

/// Whether an in-memory buffer is a plain zip (local-file or end-of-central-directory magic).
fn is_plain_zip_bytes(bytes: &[u8]) -> bool {
    bytes.starts_with(b"PK\x03\x04") || bytes.starts_with(b"PK\x05\x06")
}

/// Parse a caller-owned in-memory archive. This has no `.mxbsecure` path: desktop apps never
/// receive that format's plaintext.
#[allow(dead_code)]
pub(crate) fn read_selected_bytes(
    bytes: &[u8],
    keep: impl Fn(&str) -> bool + Copy,
) -> Result<Vec<(String, Vec<u8>)>> {
    if is_plain_zip_bytes(bytes) {
        return mxb_content::read_selected_bytes(bytes, u64::MAX, keep);
    }
    #[cfg(sidecar)]
    {
        ensure_owner(crate::sidecar::locked_guid(bytes))?;
        return Ok(crate::sidecar::decrypt_kcol_selected(bytes, keep)?
            .into_iter()
            .map(|e| (e.name.replace('\\', "/"), e.data))
            .collect());
    }
    #[cfg(not(sidecar))]
    bail!("unsupported archive (can't read from memory)");
}

/// [`read_all`] over an in-memory archive.
#[allow(dead_code)]
pub(crate) fn read_all_bytes(bytes: &[u8]) -> Result<Vec<(String, Vec<u8>)>> {
    read_selected_bytes(bytes, |_| true)
}

/// [`entry_names`] over an in-memory archive: walks the directory without inflating payloads.
#[allow(dead_code)]
pub(crate) fn entry_names_bytes(bytes: &[u8]) -> Result<Vec<String>> {
    let names = std::cell::RefCell::new(Vec::new());
    read_selected_bytes(bytes, |n| {
        names.borrow_mut().push(n.replace('\\', "/"));
        false
    })?;
    Ok(names.into_inner())
}

/// Resolve entry name under `out_dir`, dropping `..`/absolute (zip-slip guard).
///
/// Only the private sidecar's `try_extract` still names this, and nothing calls that: no app
/// may write a locked archive's entries to disk. Delete both together.
#[cfg(sidecar)]
pub(crate) fn safe_dest(out_dir: &Path, name: &str) -> Option<PathBuf> {
    if name.contains(':') || name.contains('\0') {
        return None;
    }
    let safe: PathBuf = name
        .replace('\\', "/")
        .split('/')
        .filter(|c| !c.is_empty() && *c != "." && *c != "..")
        .collect();
    if safe.as_os_str().is_empty() {
        None
    } else {
        Some(out_dir.join(safe))
    }
}

// ===========================================================================
// Writing an archive the game can read
// ===========================================================================

/// Pack `<dir>/<slug>/` into a `.pkz` at `to`, nested under the slug folder.
///
/// Everything under `<dir>/<slug>/` and nothing else. Anything beside it — a track's
/// heightmap, masks, sheets and shaders — is a couple of hundred megabytes the game never
/// opens, and every published track ships only what is inside the folder named after it.
///
/// **Use this rather than a `zip` command, and never repack a built track by hand.** MX Bikes
/// reads a `.pkz` with its own minimal reader and that reader makes no allowance for a local
/// header's extra field: it takes an entry's data to start right after the name. Info-ZIP —
/// the `zip` on every Mac and Linux box — writes a 28-byte `UT`/`ux` timestamp-and-owner extra
/// into every local header, so every entry in such an archive begins 28 bytes late and decodes
/// to rubbish. The track then lists nowhere, with nothing wrong in any file inside it; four
/// lidar builds were lost to exactly that on 2026-09-16. Every track of ours the game does
/// list was written here, and what makes it readable is that `ZipWriter` with these options
/// writes no extra field at all. [`tests::packaged_as_the_game_reads_it`] pins that.
///
/// Entries go in sorted by name so two builds of the same source produce the same archive.
///
/// It lives in the shared crate rather than beside the Studio's compilers because a second
/// copy of this is how the extra-field bug comes back.
pub fn pack_dir(dir: &Path, slug: &str, to: &Path) -> Result<u64> {
    let root = dir.join(slug);
    if !root.is_dir() {
        bail!("nothing was compiled: there's no {slug} folder in {dir:?}");
    }
    // Paths, not bytes: a track's source folder runs to hundreds of megabytes and only one
    // file of it is ever held at a time.
    let mut files: Vec<(String, PathBuf)> = Vec::new();
    let mut stack = vec![root.clone()];
    while let Some(at) = stack.pop() {
        for e in std::fs::read_dir(&at)
            .with_context(|| format!("read {at:?}"))?
            .flatten()
        {
            let path = e.path();
            if path.is_dir() {
                stack.push(path);
                continue;
            }
            // Named from the track folder up, so the archive nests the way the game expects.
            let rel = path
                .strip_prefix(dir)
                .unwrap_or(&path)
                .to_string_lossy()
                .replace('\\', "/");
            files.push((rel, path));
        }
    }
    if files.is_empty() {
        bail!("{root:?} is empty — nothing to package");
    }
    write_pkz(files, to)
}

/// The one writer. Sorted by name, no directory entries, no extra fields.
///
/// Sorted so the archive doesn't come out in whatever order the filesystem handed the
/// directory over in, and two builds of the same source produce the same bytes. Nothing but a
/// file is written: the game's reader wants files, and a zero-length folder record is one more
/// thing for it to have an opinion about.
fn write_pkz(mut files: Vec<(String, PathBuf)>, to: &Path) -> Result<u64> {
    use std::io::Write;
    files.sort_by(|a, b| a.0.cmp(&b.0));
    let file = std::fs::File::create(to).with_context(|| format!("create {to:?}"))?;
    let mut zip = zip::ZipWriter::new(file);
    let opts: zip::write::SimpleFileOptions =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    for (name, path) in files {
        zip.start_file(&name, opts)?;
        zip.write_all(&std::fs::read(&path).with_context(|| format!("read {path:?}"))?)?;
    }
    zip.finish()?;
    Ok(std::fs::metadata(to).map(|m| m.len()).unwrap_or(0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_guid_lock_opens_only_for_the_steam_account_it_names() {
        let me = || Some("FF0110000111111111".to_string());
        assert!(owner_may_open(None, me));
        assert!(owner_may_open(Some("000000000000000000"), || panic!("the public lock asks nobody")));
        assert!(owner_may_open(Some("ff0110000111111111"), me));
        assert!(!owner_may_open(Some("FF0110000122222222"), me));
        assert!(!owner_may_open(Some("FF0110000111111111"), || None), "no Steam account, no GUID lock");
    }

    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;

    fn tmp_dir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("frost-pkz-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn desktop_archive_readers_never_open_mxbsecure_plaintext() {
        let path = Path::new("must-stay-in-game.mxbsecure");
        let errors = [
            read_all(path).unwrap_err(),
            read_selected(path, |_| true).unwrap_err(),
            entry_names(path).unwrap_err(),
            read_entry(path, "track.ini").unwrap_err(),
        ];
        for error in errors {
            assert_eq!(error.to_string(), SECURED_IN_GAME_ONLY);
        }

        // Metadata inspection reaches the format dispatch only after opening the file, so give
        // it a real non-ZIP body and prove that dispatch still refuses the secure format rather
        // than treating it as a legacy creator lock.
        let dir = tmp_dir("secure-metadata-refusal");
        let secure = dir.join("must-stay-in-game.mxbsecure");
        std::fs::write(&secure, b"not a desktop-readable archive").unwrap();
        assert_eq!(read_meta(&secure).unwrap_err().to_string(), SECURED_IN_GAME_ONLY);
        let _ = std::fs::remove_dir_all(dir);
    }

    /// The archive has to be readable by the game's own reader, not merely by a zip library.
    ///
    /// Every track of ours the game does list — Draycott Valley, Granite Peak, both Northgates
    /// — was written by [`pack_dir`], and all eleven entries of each carry a zero-length extra
    /// field, a zero-length central extra, and version 20 both ways. So that is the shape, and
    /// this test reads the raw headers rather than asking a zip library, because a zip library
    /// is exactly the thing that hides the difference.
    #[test]
    fn packaged_as_the_game_reads_it() {
        let dir = tmp_dir("headers");
        std::fs::create_dir_all(dir.join("mytrack/sub")).unwrap();
        std::fs::write(dir.join("mytrack/mytrack.map"), vec![7u8; 9000]).unwrap();
        std::fs::write(dir.join("mytrack/mytrack.ini"), b"[info]\r\nname = My Track\r\n").unwrap();
        std::fs::write(dir.join("mytrack/sub/deep.tga"), vec![3u8; 64]).unwrap();
        let pkz = dir.join("mytrack.pkz");
        pack_dir(&dir, "mytrack", &pkz).unwrap();
        let b = std::fs::read(&pkz).unwrap();

        let u16_at = |o: usize| u16::from_le_bytes(b[o..o + 2].try_into().unwrap());
        let u32_at = |o: usize| u32::from_le_bytes(b[o..o + 4].try_into().unwrap());

        // Walk the local headers from the front, the way a reader that never opens the central
        // directory does. Each one has to land exactly on the next.
        let mut at = 0usize;
        let mut seen = Vec::new();
        while at + 4 <= b.len() && b[at..at + 4] == ZIP_MAGIC {
            let (name_len, extra_len) = (u16_at(at + 26) as usize, u16_at(at + 28) as usize);
            let name = String::from_utf8_lossy(&b[at + 30..at + 30 + name_len]).into_owned();
            assert_eq!(extra_len, 0, "{name} carries a {extra_len}-byte local extra field");
            assert_eq!(u16_at(at + 4), 20, "{name} needs an unexpected zip version to extract");
            // Streamed entries hide their sizes behind a trailing descriptor, which the same
            // kind of reader also cannot follow. Bit 3 of the flags is that.
            assert_eq!(u16_at(at + 6) & 0x08, 0, "{name} was written with a data descriptor");
            assert!(!name.ends_with('/'), "{name} is a directory entry");
            let comp = u32_at(at + 18) as usize;
            assert!(comp > 0, "{name} has no data");
            seen.push(name);
            at += 30 + name_len + extra_len + comp;
        }
        assert_eq!(seen.len(), 3, "walked {seen:?} before losing the thread");
        // And sorted, so the same source packs to the same archive twice running.
        let mut want = seen.clone();
        want.sort();
        assert_eq!(seen, want, "entries came out in filesystem order");

        // The central directory agrees, and carries no extra field either — the two lengths
        // disagreeing is the specific thing that makes an Info-ZIP archive unreadable.
        let end = b.len() - 22;
        assert_eq!(&b[end..end + 4], b"PK\x05\x06", "no end-of-central-directory where expected");
        let mut cd = u32_at(end + 16) as usize;
        for _ in 0..seen.len() {
            assert_eq!(&b[cd..cd + 4], b"PK\x01\x02");
            assert_eq!(u16_at(cd + 30), 0, "a central header carries an extra field");
            let (n, e, c) = (u16_at(cd + 28) as usize, u16_at(cd + 30) as usize, u16_at(cd + 32) as usize);
            cd += 46 + n + e + c;
        }
    }

    #[test]
    fn packaging_nests_the_track_folder_and_leaves_the_source_behind() {
        let dir = tmp_dir("package");
        std::fs::create_dir_all(dir.join("mytrack/sub")).unwrap();
        std::fs::write(dir.join("mytrack/mytrack.map"), b"map").unwrap();
        std::fs::write(dir.join("mytrack/sub/deep.tga"), b"tga").unwrap();
        // The source beside it, which the game never opens.
        std::fs::write(dir.join("heightmap.raw"), vec![0u8; 4096]).unwrap();

        let pkz = dir.join("mytrack.pkz");
        assert!(pack_dir(&dir, "mytrack", &pkz).unwrap() > 0);

        let mut zip = zip::ZipArchive::new(std::fs::File::open(&pkz).unwrap()).unwrap();
        let mut names: Vec<String> = (0..zip.len())
            .map(|i| zip.by_index(i).unwrap().name().unwrap().to_string())
            .collect();
        names.sort();
        assert_eq!(names, ["mytrack/mytrack.map", "mytrack/sub/deep.tga"]);
    }

    #[test]
    fn packaging_a_folder_that_was_never_compiled_says_so() {
        let dir = tmp_dir("package-empty");
        let err = pack_dir(&dir, "mytrack", &dir.join("x.pkz"))
            .unwrap_err()
            .to_string();
        assert!(err.contains("nothing was compiled"), "{err}");
    }

    #[test]
    fn cached_metadata_survives_the_library_moving() {
        let dir = tmp_dir("cache-move");
        let cache_file = dir.join("entry.json");
        let stamp = Stamp { size: 1234, mtime_ns: 999 };
        let meta = PkzMeta {
            name: Some("Red Bud".into()),
            ..Default::default()
        };
        write_cache(&cache_file, "/old/mods/tracks/Red Bud.pkz", None, stamp, &meta);

        // Same file, different folder: pointing the app at a moved MX Bikes install
        // must not re-inspect every archive it already knows.
        let hit = read_cache(&cache_file, "/new/drive/mods/tracks/Red Bud.pkz", None, stamp);
        assert_eq!(hit.and_then(|m| m.name).as_deref(), Some("Red Bud"));

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_replaced_or_different_mod_is_not_a_cache_hit() {
        let dir = tmp_dir("cache-miss");
        let cache_file = dir.join("entry.json");
        let stamp = Stamp { size: 1234, mtime_ns: 999 };
        write_cache(&cache_file, "/mods/tracks/Red Bud.pkz", None, stamp, &PkzMeta::default());

        // Updated in place — same name and path, new contents.
        let resized = Stamp { size: 4321, ..stamp };
        assert!(read_cache(&cache_file, "/mods/tracks/Red Bud.pkz", None, resized).is_none());
        let retouched = Stamp { mtime_ns: 1000, ..stamp };
        assert!(read_cache(&cache_file, "/mods/tracks/Red Bud.pkz", None, retouched).is_none());
        // A different mod that happens to hash to the same cache file.
        assert!(read_cache(&cache_file, "/mods/tracks/Other.pkz", None, stamp).is_none());

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn inspection_gate_bounds_concurrent_reads() {
        // The Library asks for every card's metadata at once. Letting all of those
        // open archives and decode previews simultaneously is what locked machines
        // up, so the gate has to hold regardless of how many callers arrive.
        let live = Arc::new(AtomicUsize::new(0));
        let peak = Arc::new(AtomicUsize::new(0));

        let threads: Vec<_> = (0..32)
            .map(|_| {
                let (live, peak) = (Arc::clone(&live), Arc::clone(&peak));
                std::thread::spawn(move || {
                    let _permit = acquire();
                    let now = live.fetch_add(1, Ordering::SeqCst) + 1;
                    peak.fetch_max(now, Ordering::SeqCst);
                    std::thread::sleep(std::time::Duration::from_millis(5));
                    live.fetch_sub(1, Ordering::SeqCst);
                })
            })
            .collect();
        for t in threads {
            t.join().unwrap();
        }

        let peak = peak.load(Ordering::SeqCst);
        assert!(peak >= 1, "the gate must let work through at all");
        assert!(peak <= 4, "at most 4 inspections at once, saw {peak}");
    }

    #[test]
    fn protected_archive_gate_allows_only_one_full_file_read() {
        let live = Arc::new(AtomicUsize::new(0));
        let peak = Arc::new(AtomicUsize::new(0));
        let threads: Vec<_> = (0..12)
            .map(|_| {
                let (live, peak) = (Arc::clone(&live), Arc::clone(&peak));
                std::thread::spawn(move || {
                    let _permit = acquire_protected_read();
                    let now = live.fetch_add(1, Ordering::SeqCst) + 1;
                    peak.fetch_max(now, Ordering::SeqCst);
                    std::thread::sleep(std::time::Duration::from_millis(5));
                    live.fetch_sub(1, Ordering::SeqCst);
                })
            })
            .collect();
        for thread in threads {
            thread.join().unwrap();
        }
        assert_eq!(peak.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn capped_backing_reader_reads_an_accepted_file_exactly_once() {
        let dir = tmp_dir("single-backing-read");
        let path = dir.join("legacy.pkz");
        std::fs::write(&path, b"one backing allocation").unwrap();
        let calls = AtomicUsize::new(0);

        let bytes = read_file_capped_with(&path, 1024, |path| {
            calls.fetch_add(1, Ordering::SeqCst);
            std::fs::read(path)
        })
        .unwrap();

        assert_eq!(bytes, b"one backing allocation");
        assert_eq!(calls.load(Ordering::SeqCst), 1);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn oversized_backing_is_refused_before_the_reader_runs() {
        let dir = tmp_dir("oversized-backing");
        let path = dir.join("legacy.pkz");
        std::fs::write(&path, b"nine-byte").unwrap();
        let calls = AtomicUsize::new(0);

        let error = read_file_capped_with(&path, 8, |_| {
            calls.fetch_add(1, Ordering::SeqCst);
            Ok(Vec::new())
        })
        .unwrap_err();

        assert!(
            error.to_string().contains("in-memory legacy archive limit"),
            "{error:#}"
        );
        assert_eq!(calls.load(Ordering::SeqCst), 0, "the oversized file must never be read");
        let _ = std::fs::remove_dir_all(dir);
    }

    /// `MXB_DUMP_PKZ='…/rider.pkz' cargo test dump_pkz_layout -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn dump_pkz_layout() {
        let path = std::env::var("MXB_DUMP_PKZ").expect("set MXB_DUMP_PKZ");
        let entries = read_all(std::path::Path::new(&path)).expect("read pkz");
        eprintln!("=== {} entries in {path} ===", entries.len());
        // Group by extension so the shape is legible.
        let mut by_ext: std::collections::BTreeMap<String, usize> = Default::default();
        for (name, _) in &entries {
            let ext = name.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
            *by_ext.entry(ext).or_default() += 1;
        }
        eprintln!("--- extensions: {by_ext:?}");
        for (name, data) in &entries {
            eprintln!("  {name}  ({} bytes)", data.len());
        }
        // Dump text of every config-ish, non-huge entry.
        let is_text = |n: &str| {
            let l = n.to_ascii_lowercase();
            [".cfg", ".ini", ".skl", ".txt", ".xml", ".bones", ".rig", ".hrc", ".prm"]
            .iter()
            .any(|e| l.ends_with(e))
        };
        for (name, data) in &entries {
            if is_text(name) && data.len() < 200_000 {
                eprintln!("\n########## {name} ##########");
                eprintln!("{}", String::from_utf8_lossy(data));
            }
        }
    }

    /// `MXB_DUMP_PKZ='…/rider.pkz' MXB_ENTRY='rider/riders/default_mx/rider.edf' \
    ///  MXB_OUT='/tmp/rider.edf' cargo test extract_pkz_entry -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn extract_pkz_entry() {
        let path = std::env::var("MXB_DUMP_PKZ").expect("set MXB_DUMP_PKZ");
        let want = std::env::var("MXB_ENTRY").expect("set MXB_ENTRY").to_ascii_lowercase();
        let out = std::env::var("MXB_OUT").expect("set MXB_OUT");
        let got = read_selected(std::path::Path::new(&path), |n| {
            n.to_ascii_lowercase() == want
        })
        .expect("read pkz");
        let (name, data) = got.into_iter().next().expect("entry not found");
        std::fs::write(&out, &data).expect("write out");
        eprintln!("wrote {} bytes of {name} to {out}", std::fs::metadata(&out).unwrap().len());
    }

    #[test]
    fn parses_info_and_ui_sections() {
        let ini = "[info]\nname = FLRMX\nshort_name = FLR\nlength = 1235\naltitude = 67\n\n[ui]\npic = TrackImage.tga\nauthor = Mack\nlocation = Florida\n";
        let mut meta = PkzMeta::default();
        let mut pic = None;
        parse_ini(ini, &mut meta, &mut pic);
        assert_eq!(meta.name.as_deref(), Some("FLRMX"));
        assert_eq!(meta.length, Some(1235));
        assert_eq!(meta.altitude, Some(67));
        assert_eq!(meta.author.as_deref(), Some("Mack"));
        assert_eq!(meta.location.as_deref(), Some("Florida"));
        assert_eq!(pic.as_deref(), Some("TrackImage.tga"));
    }

    #[test]
    fn short_name_only_fills_when_name_absent() {
        let mut meta = PkzMeta::default();
        let mut pic = None;
        parse_ini("[info]\nshort_name = OnlyShort\n", &mut meta, &mut pic);
        assert_eq!(meta.name.as_deref(), Some("OnlyShort"));
    }

    #[test]
    fn zero_length_is_dropped() {
        let mut meta = PkzMeta::default();
        let mut pic = None;
        parse_ini("[info]\nlength = 0\n", &mut meta, &mut pic);
        assert_eq!(meta.length, None);
    }

    #[test]
    fn pic_joins_onto_ini_dir_and_normalizes_slashes() {
        assert_eq!(join_entry("FLRMX", "TrackImage.tga"), "FLRMX/TrackImage.tga");
        assert_eq!(join_entry("", "x.png"), "x.png");
        assert_eq!(join_entry("A", "sub\\y.tga"), "A/sub/y.tga");
    }

    #[test]
    fn declared_pic_is_matched_case_insensitively() {
        let names = vec![
            "FLRMX/FLRMX.ini".to_string(),
            "FLRMX/TrackImage.PNG".to_string(),
            "FLRMX/FLRMX.map".to_string(),
        ];
        assert_eq!(pick_image(&names, "FLRMX", Some("trackimage.png")), Some(1));
    }

    #[test]
    fn falls_back_to_best_scoring_image() {
        let names = vec![
            "T/T.map".to_string(),
            "T/road.tga".to_string(),
            "T/TrackImage.png".to_string(),
        ];
        assert_eq!(pick_image(&names, "T", None), Some(2));
    }

    #[test]
    fn locked_tracks_inflate_only_the_chosen_card_art() {
        let names = vec![
            "T/T.ini".to_string(),
            "T/ground/soil.tga".to_string(),
            "T/ground/grass.tga".to_string(),
            "T/TrackImage.PNG".to_string(),
            "T/objects/banner.png".to_string(),
        ];

        assert_eq!(locked_art_indices(&names, "T", Some("trackimage.png")), [3]);
    }

    #[test]
    fn locked_bike_art_selection_keeps_the_logo_without_reading_other_textures() {
        let names = vec![
            "B/B.ini".to_string(),
            "B/preview.jpg".to_string(),
            "B/paints/red/texture.tga".to_string(),
            "B/logo.tga".to_string(),
        ];

        assert_eq!(locked_art_indices(&names, "B", Some("preview.jpg")), [1, 3]);
    }

    #[test]
    fn no_image_returns_none() {
        let names = vec!["T/T.ini".to_string(), "T/T.map".to_string()];
        assert_eq!(pick_image(&names, "T", None), None);
    }

    /// An OEM bike carries no picture of itself at all — only these three, and every one of
    /// them is drawn on transparency, so picking any of them paints the card a solid colour.
    #[test]
    fn a_bikes_own_artwork_is_never_its_preview() {
        let names = vec![
            "B/B.cfg".to_string(),
            "B/logo.tga".to_string(),
            "B/team.tga".to_string(),
            "B/garage.tga".to_string(),
        ];
        assert_eq!(pick_image(&names, "B", None), None);
        // A mod that names one of them outright still gets what it asked for.
        assert_eq!(pick_image(&names, "B", Some("garage.tga")), Some(3));
    }

    #[test]
    fn the_logo_is_found_case_insensitively_and_the_team_mark_ignored() {
        let names = vec![
            "MX1OEM_2023_TM_MX_250/Logo.TGA".to_string(),
            "MX1OEM_2023_TM_MX_250/team.tga".to_string(),
        ];
        assert_eq!(logo_index(&names), Some(0));
    }

    #[test]
    fn a_bike_without_a_logo_simply_has_none() {
        let names = vec!["K85M/k85m.cfg".to_string(), "K85M/team.tga".to_string()];
        assert_eq!(logo_index(&names), None);
    }

    /// The shallowest wins: a paint folder deep inside a mod may carry a sponsor's `logo.tga`
    /// of its own, and the bike's is the one beside its config.
    #[test]
    fn the_shallowest_logo_wins() {
        let names = vec![
            "B/paints/red/logo.tga".to_string(),
            "B/logo.tga".to_string(),
        ];
        assert_eq!(logo_index(&names), Some(1));
    }

    /// PNG, because these marks are transparent and JPEG would flatten a Honda badge into a
    /// solid red square.
    #[test]
    fn a_badge_keeps_its_transparency() {
        let mut source = image::RgbaImage::from_pixel(80, 80, image::Rgba([204, 0, 0, 0]));
        for pixel in source
            .enumerate_pixels_mut()
            .filter_map(|(x, y, p)| (x >= 20 && x <= 59 && y >= 10 && y <= 69).then_some(p))
        {
            *pixel = image::Rgba([204, 0, 0, 255]);
        }
        // Leave a transparent hole within the visible bounds so the output proves it was not
        // flattened while also exercising the uneven source padding that badges must discard.
        for y in 30..40 {
            for x in 30..40 {
                *source.get_pixel_mut(x, y) = image::Rgba([204, 0, 0, 0]);
            }
        }

        let mut png = Vec::new();
        image::DynamicImage::ImageRgba8(source)
            .write_to(&mut Cursor::new(&mut png), image::ImageFormat::Png)
            .unwrap();

        let badge = make_badge("logo.png", &png, LOGO_MAX).expect("badge");
        assert!(badge.starts_with("data:image/png;base64,"));
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(badge.trim_start_matches("data:image/png;base64,"))
            .unwrap();
        let decoded = image::load_from_memory(&bytes).unwrap().to_rgba8();
        assert_eq!(decoded.dimensions(), (64, 96));
        assert_eq!(decoded.get_pixel(24, 40).0[3], 0);
    }

    /// A 16x16 DXT5 `.dds` whose blocks differ in colour, the shape of a track's `cover.dds`.
    fn dxt5_dds() -> Vec<u8> {
        let mut d = Vec::new();
        d.extend_from_slice(b"DDS ");
        let mut hdr = [0u32; 31];
        hdr[0] = 124; // dwSize
        hdr[1] = 0x0008_1007; // CAPS | HEIGHT | WIDTH | PIXELFORMAT | LINEARSIZE
        hdr[2] = 16; // height
        hdr[3] = 16; // width
        hdr[4] = 256; // linear size
        hdr[18] = 32; // pixel format size
        hdr[19] = 4; // DDPF_FOURCC
        hdr[20] = u32::from_le_bytes(*b"DXT5");
        hdr[26] = 0x1000; // DDSCAPS_TEXTURE
        for v in hdr {
            d.extend_from_slice(&v.to_le_bytes());
        }
        for block in 0..16u16 {
            d.extend_from_slice(&[255, 255, 0, 0, 0, 0, 0, 0]); // opaque alpha
            let c0 = block.wrapping_mul(0x1111) | 0x0841;
            d.extend_from_slice(&c0.to_le_bytes());
            d.extend_from_slice(&0u16.to_le_bytes());
            d.extend_from_slice(&[0, 0, 0, 0]); // every texel = colour 0
        }
        d
    }

    fn png_of(img: image::RgbaImage) -> Vec<u8> {
        let mut png = Vec::new();
        image::DynamicImage::ImageRgba8(img)
            .write_to(&mut Cursor::new(&mut png), image::ImageFormat::Png)
            .unwrap();
        png
    }

    fn photo(w: u32, h: u32) -> Vec<u8> {
        png_of(image::RgbaImage::from_fn(w, h, |x, y| {
            image::Rgba([(x * 7) as u8, (y * 5) as u8, 90, 255])
        }))
    }

    /// `WDR.MX.26.R01` names `pic = cover.dds`, a DXT5 texture the card never decoded.
    #[test]
    fn a_dxt5_cover_decodes() {
        let thumb = make_thumbnail("T/cover.dds", &dxt5_dds(), THUMB_MAX).expect("dds thumbnail");
        assert!(thumb.starts_with("data:image/jpeg;base64,"));
    }

    /// The `WDR.MX.26.R01` layout: Explorer's `desktop.ini` beside the track's own, shorter.
    #[test]
    fn desktop_ini_is_not_the_track_ini() {
        let names: Vec<String> = ["T/desktop.ini", "T/T.ini", "T/number.tga"].map(String::from).into();
        assert_eq!(top_ini_index(&names), Some(1));
    }

    #[test]
    fn implausible_pictures_are_rejected() {
        // A glyph strip: 792x108 like `number.tga`, 7:1.
        assert_eq!(make_thumbnail("number.png", &photo(792, 108), THUMB_MAX), None);
        // A flat fill.
        let flat = png_of(image::RgbaImage::from_pixel(64, 64, image::Rgba([160, 150, 40, 255])));
        assert_eq!(make_thumbnail("a.png", &flat, THUMB_MAX), None);
        // Almost entirely transparent.
        let ghost = png_of(image::RgbaImage::from_fn(64, 64, |x, _| {
            image::Rgba([(x * 4) as u8, 90, 20, if x < 4 { 255 } else { 0 }])
        }));
        assert_eq!(make_thumbnail("a.png", &ghost, THUMB_MAX), None);
        assert!(make_thumbnail("a.png", &photo(64, 48), THUMB_MAX).is_some());
    }

    #[test]
    fn a_pic_that_will_not_decode_falls_to_the_next_image() {
        let names: Vec<String> =
            ["T/T.ini", "T/cover.bin", "T/number.tga", "T/preview.png"].map(String::from).into();
        let files: Vec<Vec<u8>> =
            vec![vec![], b"not an image".to_vec(), photo(792, 108), photo(64, 48)];
        let got = pick_decodable(&names, "T", Some("cover.bin"), |i| Some(files[i].clone()));
        assert_eq!(got.map(|(i, _, _)| i), Some(3));
    }

    /// The `WDR` pack: a `cover.dds` it cannot read plus only HUD number strips beside it.
    #[test]
    fn hud_font_strips_are_never_the_preview() {
        let names: Vec<String> = ["T/T.ini", "T/cover.bin", "T/number.tga", "T/number_standings.tga"]
            .map(String::from)
            .into();
        let files: Vec<Vec<u8>> = vec![vec![], vec![0; 8], photo(64, 48), photo(64, 48)];
        assert!(pick_decodable(&names, "T", Some("cover.bin"), |i| Some(files[i].clone())).is_none());
    }

    #[test]
    fn an_empty_badge_is_ignored() {
        let mut png = Vec::new();
        image::DynamicImage::ImageRgba8(image::RgbaImage::new(8, 8))
            .write_to(&mut Cursor::new(&mut png), image::ImageFormat::Png)
            .unwrap();

        assert_eq!(make_badge("logo.png", &png, LOGO_MAX), None);
    }

    /// Against a bike off a real install, which is the only place the game's own archives are.
    ///
    /// `MXB_REAL_BIKE=<…/mods/bikes/MX1OEM_2023_TM_MX_250.pkz> cargo test
    /// a_real_bike_yields_a_logo_badge -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn a_real_bike_yields_a_logo_badge() {
        let Ok(src) = std::env::var("MXB_REAL_BIKE") else {
            eprintln!("set MXB_REAL_BIKE to run");
            return;
        };
        let meta = read_meta(Path::new(&src)).unwrap();
        let logo = meta.logo.expect("the bike carries a logo");
        assert!(logo.starts_with("data:image/png;base64,"));
        // An OEM bike ships no picture of itself, so the badge is all the card gets.
        assert_eq!(meta.thumbnail, None);
        eprintln!("{src}: logo badge of {} chars", logo.len());
    }

    /// `MXB_REAL_LOCKED_TRACK=<…/mods/tracks/track.pkz> cargo test
    /// a_real_locked_track_yields_a_thumbnail -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn a_real_locked_track_yields_a_thumbnail() {
        let Ok(src) = std::env::var("MXB_REAL_LOCKED_TRACK") else {
            eprintln!("set MXB_REAL_LOCKED_TRACK to run");
            return;
        };
        let meta = read_meta(Path::new(&src)).unwrap();
        assert!(meta.locked, "the creator lock must remain visible");
        let thumbnail = meta.thumbnail.expect("the locked track carries card art");
        assert!(thumbnail.starts_with("data:image/jpeg;base64,"));
        eprintln!("{src}: thumbnail of {} chars", thumbnail.len());
    }
}
