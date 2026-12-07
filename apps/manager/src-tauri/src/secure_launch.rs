//! Arming secure content in the running game — the app half of the injected client, so a
//! player does none of it by hand.
//!
//! When you lock a file and bind it to your account, the app remembers the mapping (below).
//! When the game starts, this writes the manifest next to `mxbsecure.dll` and injects the DLL
//! into the running process. No environment to set, no manifest to write, no `inject.exe`.
//!
//! Injection is into the **running** game rather than at launch, because MX Bikes is usually
//! started by Steam and we don't create that process. The DLL goes in shortly after the game
//! appears — at the menu, before a track is loaded — which is in time for the reads that
//! matter. The DLL reads its manifest from its own directory (no inherited environment), which
//! is why the manifest is written there — and the key lease beside it ([`renew_lease`]), without
//! which a DLL built with the lease key unseals nothing.

use crate::devdirs::AppDirs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

/// One secured asset the app knows how to serve: the name the game opens, the blob, and the
/// key sealed to the buyer (`.mxbkey`).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SecureAsset {
    /// The file name the game opens (e.g. `pinehill.pkz`).
    pub game_name: String,
    pub blob_path: String,
    pub mxbkey_path: String,
}

/// Where the registry of secured assets lives.
fn registry_path(app: &AppHandle) -> Option<PathBuf> {
    Some(app.path().profile_local_data_dir().ok()?.join("secure_assets.json"))
}

/// The assets provisioned on this machine, or an empty list.
pub fn load_assets(app: &AppHandle) -> Vec<SecureAsset> {
    registry_path(app)
        .and_then(|p| std::fs::read(p).ok())
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

/// The secured assets actually present on disk: every `*.mxbsecure` under the mods trees that
/// has a sibling `.mxbkey`. Secured content can be any asset type — a track, a bike paint, rider
/// gear, a whole bike — so every tree the game loads from is walked, not just tracks. This is how
/// a **buyer** works with no provisioning: they drop the two files into the right folder and the
/// manifest is built from what's there, the same way MX Bikes discovers content by scanning.
/// Anything provisioned on this machine is folded in.
pub fn scan_secured(app: &AppHandle) -> Vec<SecureAsset> {
    let mut found: Vec<SecureAsset> = Vec::new();
    if let Ok(cfg) = crate::config::load(app) {
        // The whole mods tree: secured content is any asset type and a buyer may drop it in any
        // sub-folder (a `mxbsecure` folder of their own included), so walk all of `mods` rather
        // than only tracks/bikes/rider.
        let root = crate::library::mods_subdir(&cfg.mods_path, "mods");
        collect_mxbsecure(app, &root, &mut found);
    }
    for a in load_assets(app) {
        if !found.iter().any(|f| f.blob_path.eq_ignore_ascii_case(&a.blob_path)) {
            found.push(a);
        }
    }
    found
}

/// Walk `dir` for `*.mxbsecure` blobs that have a key beside them, pushing a [`SecureAsset`] for
/// each. Recursive, because content lives in sub-folders (tracks, bikes and their paints, rider
/// gear). A blob whose key was deleted gets it back from the vault here
/// ([`ensure_key_present`]), so arming a game after a tidy-up is not a re-provision.
fn collect_mxbsecure(app: &AppHandle, dir: &std::path::Path, out: &mut Vec<SecureAsset>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_mxbsecure(app, &path, out);
            continue;
        }
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else { continue };
        if !mxb_core::securesource::is_secured_name(name) {
            continue; // key siblings end in .mxbsecurekey / .mxbkey, so they're skipped here
        }
        let blob_path = path.to_string_lossy().to_string();
        let Some(mxbkey) = ensure_key_present(app, &blob_path) else {
            continue; // no key here and none vaulted — it can't be opened, so don't list it
        };
        out.push(SecureAsset {
            game_name: game_name_of(&path, name),
            blob_path,
            mxbkey_path: mxbkey,
        });
    }
}

// In core so MXB Coach finds the same keys.
pub use mxb_core::securesource::{existing_key_path, key_path_for};

// ── the key vault ──────────────────────────────────────────────────────────────────────────
//
// The `.mxbsecurekey` beside a blob lives in the mods tree, which is exactly where a player
// tidies up, unzips over the top, or moves a folder — and a key deleted by accident used to
// mean the asset silently stopped appearing in game. So every key the app provisions is also
// copied into the app's own data directory, keyed by the account and asset it belongs to, and
// the sibling is put back from that copy whenever it goes missing. That restore is a file copy:
// no server, no network, no re-grant. Losing both copies is still free (the entitlement is
// perpetual and `/v1/keys/grant` re-issues the same key and secret), it just needs to be online.

/// `<app-data>/secure/keys/` — the app's own copy of every key it has provisioned. Outside the
/// mods tree on purpose: nothing a player cleans up, unzips into, or syncs touches it.
#[cfg_attr(not(mxbsecure), allow(dead_code))]
pub fn key_vault_dir(app: &AppHandle) -> Option<PathBuf> {
    Some(secure_dir(app)?.join("keys"))
}

/// One path component, made safe to join: an `asset_id` or Steam ID comes from a blob header or
/// a VDF, so it is treated as untrusted. Everything outside `[A-Za-z0-9._-]` becomes `_`, and a
/// name that is empty or only dots (`.`, `..`) is refused rather than escaping the directory.
#[cfg_attr(not(mxbsecure), allow(dead_code))]
fn vault_component(raw: &str) -> Option<String> {
    let cleaned: String = raw
        .trim()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.') { c } else { '_' })
        .collect();
    (!cleaned.is_empty() && !cleaned.chars().all(|c| c == '.')).then_some(cleaned)
}

/// Where this account's copy of an asset's key lives: `keys/<steam_id>/<asset_id>.mxbsecurekey`.
/// Per account as well as per asset, because a key is sealed to one Steam ID — two accounts on
/// the same PC each own their own copy and must not overwrite each other's.
#[cfg_attr(not(mxbsecure), allow(dead_code))]
pub fn vault_key_path(app: &AppHandle, steam_id: &str, asset_id: &str) -> Option<PathBuf> {
    let steam = vault_component(steam_id)?;
    let asset = vault_component(asset_id)?;
    Some(key_vault_dir(app)?.join(steam).join(format!("{asset}.mxbsecurekey")))
}

/// Keep a copy of a freshly provisioned key. Best-effort: the sibling beside the blob is what
/// plays, so a vault write that fails is logged and nothing else changes.
#[cfg_attr(not(mxbsecure), allow(dead_code))]
pub fn vault_store(app: &AppHandle, steam_id: &str, asset_id: &str, sealed: &[u8]) {
    let Some(path) = vault_key_path(app, steam_id, asset_id) else {
        log::warn!("[secure] no vault path for asset {asset_id:?} — key not backed up");
        return;
    };
    let wrote = path
        .parent()
        .map(std::fs::create_dir_all)
        .transpose()
        .and_then(|_| std::fs::write(&path, sealed));
    match wrote {
        Ok(()) => log::info!("[secure] key for {asset_id} backed up to the vault"),
        Err(e) => log::warn!("[secure] couldn't back up the key for {asset_id}: {e}"),
    }
}

/// This account's vaulted key for an asset, if there is one.
#[cfg_attr(not(mxbsecure), allow(dead_code))]
pub fn vault_read(app: &AppHandle, steam_id: &str, asset_id: &str) -> Option<Vec<u8>> {
    std::fs::read(vault_key_path(app, steam_id, asset_id)?).ok()
}

/// Write a vaulted key back beside its blob, returning where it landed. Used both to replace a
/// deleted sibling and to overwrite one that no longer opens.
#[cfg_attr(not(mxbsecure), allow(dead_code))]
pub fn write_key_beside(blob_path: &str, sealed: &[u8]) -> Result<String, String> {
    let out = key_path_for(blob_path);
    std::fs::write(&out, sealed).map_err(|e| format!("restoring the key beside the blob: {e}"))?;
    Ok(out)
}

/// Delete every key file beside a blob — the `.mxbsecurekey` the app writes and the legacy
/// `.mxbkey` sibling — returning whether one was actually there. Both names, because
/// [`existing_key_path`] reads both and leaving the legacy one behind would leave the asset
/// playing.
///
/// This is the revocation half of [`write_key_beside`], and it is only ever called after the
/// control plane has said this account may no longer hold the key (see the app's revocation
/// sweep). A missing file is success, not an error: the outcome asked for is "no key here".
#[cfg_attr(not(mxbsecure), allow(dead_code))]
pub fn remove_key_beside(blob_path: &str) -> bool {
    let mut removed = false;
    for path in [key_path_for(blob_path), format!("{blob_path}.mxbkey")] {
        match std::fs::remove_file(&path) {
            Ok(()) => removed = true,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => log::warn!("[secure] couldn't delete {path}: {e}"),
        }
    }
    // A sibling in another letter case on a case-sensitive file system (both names at most).
    for _ in 0..2 {
        let Some(path) = existing_key_path(blob_path) else { break };
        match std::fs::remove_file(&path) {
            Ok(()) => removed = true,
            Err(e) => {
                log::warn!("[secure] couldn't delete {path}: {e}");
                break;
            }
        }
    }
    removed
}

/// Delete this account's vaulted copy of an asset's key, returning whether one was there.
///
/// Deleting the sibling alone would be undone by the next pass: the vault exists precisely to put
/// a missing key back, offline, with no server call ([`ensure_key_present`]). So a revocation has
/// to take both, and this is why a removal on the site can be made real at all — after this there
/// is nothing left on the machine that opens the blob, and `/v1/keys/grant` will not issue another.
#[cfg_attr(not(mxbsecure), allow(dead_code))]
pub fn vault_remove(app: &AppHandle, steam_id: &str, asset_id: &str) -> bool {
    let Some(path) = vault_key_path(app, steam_id, asset_id) else { return false };
    match std::fs::remove_file(&path) {
        Ok(()) => {
            log::info!("[secure] removed the vaulted key for {asset_id}");
            true
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => false,
        Err(e) => {
            log::warn!("[secure] couldn't remove the vaulted key for {asset_id}: {e}");
            false
        }
    }
}

/// Drop a blob from the provisioned-assets registry, so it is not re-listed by [`scan_secured`]
/// from the registry after its key files are gone. Best-effort: [`scan_secured`] only folds in a
/// registry entry, and an entry whose key no longer exists can't be armed anyway.
#[cfg_attr(not(mxbsecure), allow(dead_code))]
pub fn forget_asset(app: &AppHandle, blob_path: &str) {
    let Some(path) = registry_path(app) else { return };
    let mut assets = load_assets(app);
    let before = assets.len();
    assets.retain(|a| !a.blob_path.eq_ignore_ascii_case(blob_path));
    if assets.len() == before {
        return;
    }
    match serde_json::to_vec_pretty(&assets).map_err(|e| e.to_string()).and_then(|json| {
        std::fs::write(&path, json).map_err(|e| e.to_string())
    }) {
        Ok(()) => {}
        Err(e) => log::warn!("[secure] couldn't drop {blob_path} from the registry: {e}"),
    }
}

/// The key beside `blob_path`, restoring it from the vault first if it has gone missing.
///
/// This is the accidental-deletion path, and it is deliberately offline: the asset id comes from
/// the blob's own (authenticated) header and the bytes come from `<app-data>`, so a player who
/// deleted the key file gets it back the next time the app looks at that blob, with no server
/// call and nothing to click. `None` means there is no key here and none vaulted — that asset
/// needs a re-provision (see the app's repair pass), which is free but needs to be online.
pub fn ensure_key_present(app: &AppHandle, blob_path: &str) -> Option<String> {
    if let Some(p) = existing_key_path(blob_path) {
        return Some(p);
    }
    #[cfg(mxbsecure)]
    {
        let steam_id = crate::steamid::current_steam_id64()?;
        let asset_id = header_asset_id(std::path::Path::new(blob_path))?;
        let sealed = vault_read(app, &steam_id, &asset_id)?;
        match write_key_beside(blob_path, &sealed) {
            Ok(p) => {
                log::info!("[secure] restored the deleted key for {asset_id} from the vault");
                return Some(p);
            }
            Err(e) => log::warn!("[secure] couldn't restore the key for {asset_id}: {e}"),
        }
    }
    let _ = app;
    None
}

/// The `asset_id` from a blob's authenticated header — what a key is vaulted under. Reads only
/// the header prefix, not the whole (often ~200 MB) file.
#[cfg(mxbsecure)]
pub fn header_asset_id(path: &std::path::Path) -> Option<String> {
    use std::io::Read;
    let mut f = std::fs::File::open(path).ok()?;
    let mut head = vec![0u8; 8192];
    let n = f.read(&mut head).ok()?;
    head.truncate(n);
    let (asset_id, _key, _len, _orig) = crate::mxbsecure::header_of(&head).ok()?;
    (!asset_id.is_empty()).then_some(asset_id)
}

/// The filename the game opens for a blob. New `X.mxbsecure` blobs carry the original name
/// (`X.pkz`) in their v2 header; older `X.pkz.mxbsecure` blobs don't, so fall back to stripping the
/// `.mxbsecure` suffix, which recovers `X.pkz` for them.
pub fn game_name_of(path: &std::path::Path, file_name: &str) -> String {
    #[cfg(mxbsecure)]
    if let Some(orig) = header_orig_name(path) {
        if !orig.is_empty() {
            return orig;
        }
    }
    let _ = path;
    mxb_core::securesource::strip_secured_ext(file_name).unwrap_or(file_name).to_string()
}

/// The original game filename from a blob's v2 header, or `None` for a v1 blob (no name) or an
/// unreadable file. Reads only the header prefix, not the whole blob.
#[cfg(mxbsecure)]
fn header_orig_name(path: &std::path::Path) -> Option<String> {
    use std::io::Read;
    let mut f = std::fs::File::open(path).ok()?;
    let mut head = vec![0u8; 8192];
    let n = f.read(&mut head).ok()?;
    head.truncate(n);
    let (_asset, _key, _len, orig) = crate::mxbsecure::header_of(&head).ok()?;
    Some(orig)
}

/// Every `*.mxbsecure` blob under the mods trees, whether or not it has a key beside it — what
/// auto-unlock walks to find files that still need a key. ([`scan_secured`] lists only ones that
/// already have one.)
#[cfg_attr(not(mxbsecure), allow(dead_code))]
pub fn scan_blobs(app: &AppHandle) -> Vec<String> {
    let mut out = Vec::new();
    if let Ok(cfg) = crate::config::load(app) {
        let root = crate::library::mods_subdir(&cfg.mods_path, "mods");
        collect_blobs(&root, &mut out);
    }
    out
}

fn collect_blobs(dir: &std::path::Path, out: &mut Vec<String>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_blobs(&path, out);
            continue;
        }
        if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
            if mxb_core::securesource::is_secured_name(name) {
                out.push(path.to_string_lossy().to_string());
            }
        }
    }
}

/// Record a newly provisioned asset, replacing any earlier entry for the same game name so a
/// re-lock doesn't leave two. Only the full (mxbsecure) build provisions, so it is otherwise
/// unused.
#[cfg_attr(not(mxbsecure), allow(dead_code))]
pub fn record_asset(app: &AppHandle, asset: SecureAsset) -> Result<(), String> {
    let path = registry_path(app).ok_or("no app data dir")?;
    let mut assets = load_assets(app);
    assets.retain(|a| !a.game_name.eq_ignore_ascii_case(&asset.game_name));
    assets.push(asset);
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let json = serde_json::to_vec_pretty(&assets).map_err(|e| e.to_string())?;
    std::fs::write(&path, json).map_err(|e| e.to_string())
}

/// Where the shipped `mxbsecure.dll` is found, in priority order: an explicit override, the
/// Tauri resource dir (a packaged build bundles it there), then beside the app's own
/// executable (a dev build's `build.rs` copies it there). The build places it, so there is
/// nothing to configure.
///
/// A build pinned to a downloaded DLL ([`MODULE_SHA256`], the Windows release) uses that copy
/// and nothing else. Its installer carries no DLL, so one in the resource dir or beside the exe
/// is a leftover from an older install (0.19.0 bundled one, and an update never deletes it).
/// Picking that up staged a DLL with no host guard, and MXB App's own process loads the staged
/// copy for its seal/unseal calls: the old `DllMain` started its hook thread inside the app,
/// which then died without a word a few seconds after launch.
fn source_dll(app: &AppHandle) -> Option<PathBuf> {
    if MODULE_SHA256.is_some() {
        return downloaded_dll(app).filter(|p| p.exists());
    }
    if let Ok(res) = app.path().resource_dir() {
        // The bundler places `resources/*.dll` under `<resource_dir>/resources/`; also accept
        // it at the root, in case a build stages it there.
        for p in [res.join("resources").join("mxbsecure.dll"), res.join("mxbsecure.dll")] {
            if p.exists() {
                return Some(p);
            }
        }
    }
    let exe = std::env::current_exe().ok()?;
    let p = exe.parent()?.join("mxbsecure.dll");
    if p.exists() {
        return Some(p);
    }
    downloaded_dll(app).filter(|p| p.exists())
}

/// Every `mxbsecure.dll` this process could end up loading or staging that isn't this build's
/// pinned one: beside the exe and in the resource dir (leftovers of an installer that bundled
/// it), and the copy staged in `<app-data>/secure/`. The seal/unseal layer loads the first
/// `mxbsecure.dll` it finds in exactly these places, so a stale one there is loaded into MXB
/// App itself.
fn dll_copies(app: &AppHandle) -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Ok(res) = app.path().resource_dir() {
        out.push(res.join("resources").join("mxbsecure.dll"));
        out.push(res.join("mxbsecure.dll"));
    }
    if let Some(dir) = std::env::current_exe().ok().and_then(|e| e.parent().map(|p| p.to_path_buf())) {
        out.push(dir.join("resources").join("mxbsecure.dll"));
        out.push(dir.join("mxbsecure.dll"));
    }
    if let Some(secure) = secure_dir(app) {
        out.push(secure.join("mxbsecure.dll"));
    }
    out.sort();
    out.dedup();
    out
}

/// Delete each of `paths` that exists and isn't the DLL with digest `pinned`. Returns what was
/// removed. A copy that can't be removed is logged and left; nothing here is fatal.
fn purge_stale_dlls_in(paths: &[PathBuf], pinned: &str) -> Vec<PathBuf> {
    let mut removed = Vec::new();
    for path in paths {
        let Ok(bytes) = std::fs::read(path) else { continue };
        if mxb_core::plugins::sha256_hex(&bytes).eq_ignore_ascii_case(pinned) {
            continue;
        }
        match std::fs::remove_file(path) {
            Ok(()) => removed.push(path.clone()),
            Err(e) => log::warn!("[secure] couldn't remove the stale {}: {e}", path.display()),
        }
    }
    removed
}

/// Clear out every `mxbsecure.dll` that isn't this build's pinned one, before anything in the
/// app can seal or unseal a key (which loads the DLL in-process). Call once, first thing in
/// `setup`. A no-op in builds without a pinned DLL (local, public, Linux and macOS).
pub fn purge_stale_dlls(app: &AppHandle) {
    let Some(pinned) = MODULE_SHA256 else { return };
    for path in purge_stale_dlls_in(&dll_copies(app), pinned) {
        log::info!("[secure] removed a stale mxbsecure.dll left by an older install: {}", path.display());
    }
}

/// The release build's `mxbsecure.dll`: its SHA-256 and the release it is attached to, baked in
/// by the workflow. The Windows installer no longer carries the DLL at all (Defender scored
/// the installer on it); it is fetched from that release when Game Integration is on, and
/// only a file with exactly this digest is ever used. Absent in local and public builds.
const MODULE_SHA256: Option<&str> = option_env!("MXB_SECURE_DLL_SHA256");
const MODULE_TAG: Option<&str> = option_env!("MXB_SECURE_DLL_TAG");
/// The Linux and macOS release builds' bundled `mxbsecure.dll` and `mxbsecure-inject.exe`,
/// baked in by the workflow from the files it bundles. Not [`MODULE_SHA256`]: that one also
/// means "download the DLL", which only Windows does.
const BUNDLED_DLL_SHA256: Option<&str> = option_env!("MXB_SECURE_BUNDLED_DLL_SHA256");
#[cfg(any(target_os = "linux", target_os = "macos"))]
const INJECTOR_SHA256: Option<&str> = option_env!("MXB_SECURE_INJECTOR_SHA256");

/// Where the downloaded DLL lives: named by its digest, so a new build never reuses an old file.
fn downloaded_dll(app: &AppHandle) -> Option<PathBuf> {
    let sha = MODULE_SHA256?;
    Some(secure_dir(app)?.join("modules").join(format!("mxbsecure-{}.dll", &sha[..16.min(sha.len())])))
}

/// Download this build's `mxbsecure.dll` from its own GitHub release, if it isn't here yet.
///
/// Verified against [`MODULE_SHA256`] before it is written: the digest is part of the signed
/// app, so a swapped release asset, a proxy, or a truncated download can never become the DLL
/// the game loads. `Ok(None)` when this build has no downloadable module (a local build that
/// ships the file beside itself, or one without the private module).
#[cfg_attr(not(windows), allow(dead_code))]
async fn ensure_module(app: &AppHandle) -> Result<Option<PathBuf>, String> {
    let (Some(sha), Some(tag), Some(dest)) = (MODULE_SHA256, MODULE_TAG, downloaded_dll(app)) else {
        return Ok(None);
    };
    if std::fs::read(&dest).is_ok_and(|b| mxb_core::plugins::sha256_hex(&b) == sha) {
        return Ok(Some(dest));
    }
    let url = format!("https://github.com/Frostn1/mxb-app/releases/download/{tag}/mxbsecure.dll");
    let client = crate::paintsync::client().map_err(|e| e.to_string())?;
    let bytes = client
        .get(&url)
        .send()
        .await
        .and_then(|r| r.error_for_status())
        .map_err(|e| format!("downloading the secure-content module: {e}"))?
        .bytes()
        .await
        .map_err(|e| format!("downloading the secure-content module: {e}"))?;
    if mxb_core::plugins::sha256_hex(&bytes) != sha {
        return Err("the downloaded secure-content module isn't the one this build expects".into());
    }
    let dir = dest.parent().ok_or("no modules folder")?;
    std::fs::create_dir_all(dir).map_err(|e| format!("creating {}: {e}", dir.display()))?;
    // Older builds' copies go: they are named by a digest nothing asks for any more.
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten() {
            if e.path() != dest {
                let _ = std::fs::remove_file(e.path());
            }
        }
    }
    let tmp = dest.with_extension("part");
    std::fs::write(&tmp, &bytes).map_err(|e| format!("writing {}: {e}", tmp.display()))?;
    std::fs::rename(&tmp, &dest).map_err(|e| format!("placing {}: {e}", dest.display()))?;
    log::info!("[secure] downloaded the secure-content module ({} bytes)", bytes.len());
    Ok(Some(dest))
}

/// Is Game Integration on? The secure-content plugin is part of it: off means nothing of ours
/// in the game's folder or injected into it, and nothing downloaded.
fn game_integration_on(app: &AppHandle) -> bool {
    crate::config::load(app).map(|c| c.auto_run_frostmod).unwrap_or(false)
}

/// The writable directory the DLL is run from — `<app-data>/secure/`. The shipped DLL may sit
/// in a read-only place (a packaged app's resource dir under Program Files), and the DLL needs
/// to read a `manifest.tsv` written beside it, so it is staged here where both can live.
fn run_dir(app: &AppHandle) -> Option<PathBuf> {
    let dir = secure_dir(app)?;
    std::fs::create_dir_all(&dir).ok()?;
    Some(dir)
}

/// `<app-data>/secure/`, without creating it — where the DLL writes `mxbsecure.log`, so the
/// log bundle can pick it up.
pub fn secure_dir(app: &AppHandle) -> Option<PathBuf> {
    Some(app.path().profile_local_data_dir().ok()?.join("secure"))
}

/// Stage the DLL into the run dir, copying it only when it isn't already the same bytes — so a
/// running game holding the previous copy open doesn't block a launch, but an updated DLL does
/// replace it.
fn stage_dll(app: &AppHandle, run_dir: &std::path::Path) -> Result<PathBuf, String> {
    let src = source_dll(app).ok_or("no mxbsecure.dll shipped with the app")?;
    stage_pinned(&src, &run_dir.join("mxbsecure.dll"), MODULE_SHA256.or(BUNDLED_DLL_SHA256))
}

/// Copy `src` to `dst`. With a `pinned` digest, a file with any other one is refused before it
/// is staged: the staged copy is what the game, the injector and this app run.
fn stage_pinned(src: &std::path::Path, dst: &std::path::Path, pinned: Option<&str>) -> Result<PathBuf, String> {
    let bytes = std::fs::read(src).map_err(|e| format!("reading {}: {e}", src.display()))?;
    if pinned.is_some_and(|sha| !mxb_core::plugins::sha256_hex(&bytes).eq_ignore_ascii_case(sha)) {
        return Err(format!("{} isn't the file this build expects", src.display()));
    }
    // Bytes, not length: a rebuilt DLL is often the exact same size (PE sections are padded),
    // and comparing lengths kept injecting the old one.
    let same = std::fs::read(dst).is_ok_and(|old| old == bytes);
    if !same {
        std::fs::write(dst, &bytes).map_err(|e| format!("staging {}: {e}", dst.display()))?;
    }
    log::info!(
        "[secure] {} from {} ({} bytes, {})",
        dst.display(),
        src.display(),
        bytes.len(),
        if same { "already staged" } else { "staged" }
    );
    Ok(dst.to_path_buf())
}

/// Make sure this session's `mxbsecure.dll` is downloaded and staged before any DPAPI seal or
/// unseal call reaches `mxb_core::mxbsecure::device` — the DLL is the only place the Windows
/// machine layer and its entropy secret live (see the module doc there).
///
/// The periodic `watch` loop ([`sync_plugin`]) keeps the staged copy in step while the game is
/// shut, but that is a background pass on a timer: a fresh install's first unlock, or one that
/// lands between passes, can race it and call seal/unseal before the DLL has ever been fetched.
/// `device::api()` only caches a *hit*, never a miss, so a seal/unseal that ran too early doesn't
/// wedge anything — but it does fail the way DPAPI itself failing always meant: a refused seal in
/// release, or a machine-bound key that won't open. Call this first from every path that seals or
/// unseals a key (manual unlock, auto-unlock), not only from the game-launch arm/sync path.
///
/// Best-effort and quiet on its own: a failure here is logged, and the caller's own seal/unseal
/// still runs and reports in its usual way (there's nothing better to do — the debug-only
/// identity envelope and the non-Windows machine layers don't need a DLL at all).
#[cfg_attr(not(windows), allow(dead_code, unused_variables))]
pub async fn ensure_secure_dll(app: &AppHandle) {
    #[cfg(windows)]
    {
        if let Err(e) = ensure_module(app).await {
            log::warn!("[secure] couldn't fetch mxbsecure.dll before a seal/unseal: {e}");
            return;
        }
        let Some(dir) = run_dir(app) else {
            log::warn!("[secure] no writable run dir to stage mxbsecure.dll before a seal/unseal");
            return;
        };
        if let Err(e) = stage_dll(app, &dir) {
            log::warn!("[secure] couldn't stage mxbsecure.dll before a seal/unseal: {e}");
        }
    }
}

/// Where the shipped `mxbsecure-inject.exe` is found (the Wine platforms — Linux/Proton and
/// macOS), same priority as the DLL: the Tauri resource dir, then beside
/// the app's executable. The release build cross-builds it once with mingw and both bundles
/// carry it alongside the DLL.
#[cfg(any(target_os = "linux", target_os = "macos"))]
fn source_injector(app: &AppHandle) -> Option<PathBuf> {
    const NAME: &str = "mxbsecure-inject.exe";
    if let Ok(res) = app.path().resource_dir() {
        for p in [res.join("resources").join(NAME), res.join(NAME)] {
            if p.exists() {
                return Some(p);
            }
        }
    }
    let exe = std::env::current_exe().ok()?;
    let p = exe.parent()?.join(NAME);
    p.exists().then_some(p)
}

/// Stage the injector beside the DLL so both are reachable from inside the prefix. Byte-compared
/// like [`stage_dll`], so a rebuilt injector replaces the old one but an unchanged one isn't
/// recopied while the prefix might hold it open. Refused unless it is [`INJECTOR_SHA256`] when
/// the build pins one.
#[cfg(any(target_os = "linux", target_os = "macos"))]
fn stage_injector(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = run_dir(app).ok_or("no writable run dir for the injector")?;
    let src = source_injector(app).ok_or("no mxbsecure-inject.exe shipped with the app")?;
    stage_pinned(&src, &dir.join("mxbsecure-inject.exe"), INJECTOR_SHA256)
}

/// Write the manifest the DLL reads — `manifest.tsv` in the run dir, one tab-separated line per
/// asset: game name, blob, `.mxbkey`.
fn write_manifest(assets: &[SecureAsset], dir: &std::path::Path) -> Result<(), String> {
    let mut out = String::new();
    for a in assets {
        // `game_name` originates in the secured blob's header, and the paths can originate in a
        // user-selected mods directory.  The plugin consumes TSV, so reject separators rather
        // than allowing one asset to forge a second manifest record.
        for (field, value) in [
            ("game name", a.game_name.as_str()),
            ("blob path", a.blob_path.as_str()),
            ("key path", a.mxbkey_path.as_str()),
        ] {
            if value.contains(&['\t', '\r', '\n'][..]) {
                return Err(format!("secure manifest {field} contains a record separator"));
            }
        }
        out.push_str(&format!("{}\t{}\t{}\n", a.game_name, a.blob_path, a.mxbkey_path));
    }
    std::fs::write(dir.join("manifest.tsv"), out).map_err(|e| e.to_string())
}

/// Renew the key lease in the DLL's run dir if it needs it (`mxb_core::keylease`): the signed,
/// 30-day permission the DLL wants beside a `.mxbkey` before it unseals it. Written here, beside
/// `manifest.tsv`, whether or not the game is running, so a launch that starts offline still finds
/// the last one. Kept as it is when the app is offline or not enrolled; deleted on a block, which
/// the caller follows with a revocation sweep.
#[cfg_attr(not(mxbsecure), allow(dead_code))]
pub async fn renew_lease(app: &AppHandle, force: bool) -> mxb_core::keylease::Renewal {
    let Some(dir) = run_dir(app) else { return mxb_core::keylease::Renewal::Kept };
    let token = crate::config::load(app).map(|c| c.cp_token).unwrap_or_default();
    let live = crate::steamid::current_steam_id64();
    mxb_core::keylease::renew(&token, &dir, live.as_deref(), force).await
}

/// Name the signed-in account for the DLL — an `identity` file in the run dir, the SteamID64 on
/// one line.
///
/// Only the Wine platforms need it, and only because of where the game comes from. Inside a
/// bottle the DLL's own lookup reads an empty Wine registry and a `C:\` Steam that was never
/// installed; the environment can't carry the answer either, since a DLL loaded into the game
/// sees the *game's* environment and under Proton the game is Steam's child, not ours. A file
/// beside the DLL crosses the wall whoever started the game. On Windows the DLL reads the real
/// Steam install and this is never written.
///
/// It only names the account a key is checked against — the key itself is bound to that account,
/// the machine and a per-provision secret — so a wrong or stale id unseals nothing.
#[cfg(any(target_os = "linux", target_os = "macos"))]
fn write_identity(dir: &std::path::Path) {
    let path = dir.join("identity");
    match crate::steamid::current_steam_id64() {
        Some(id) => {
            if let Err(e) = std::fs::write(&path, format!("{id}\n")) {
                log::warn!("[secure] couldn't name the account for the DLL: {e}");
            }
        }
        // Nobody signed in: take the stale name away rather than leave the DLL checking keys
        // against whoever played last.
        None => {
            let _ = std::fs::remove_file(&path);
        }
    }
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn write_identity(_dir: &std::path::Path) {}

/// Watch for the game and, if this install has opted in, inject shortly after it appears —
/// early matters, because MX Bikes reads a track's content to list it, so the hook has to be
/// live before the track browser opens or a protected track won't show.
///
/// Exactly one decision per run of the game, latched. That matters more than it sounds: this
/// used to re-test `!scan_secured(..).is_empty()` on every tick, and since an install with
/// nothing protected never made that true, it never latched — so a player with no locked
/// content at all got a **recursive walk of the whole `mods/tracks` tree every two seconds**
/// for as long as they played. On a cloud-synced mods folder (OneDrive et al, where a single
/// directory read can take seconds) that alone is enough to ruin the session. The old comment
/// here claimed the opposite: "a no-op run to run when nothing is protected". It wasn't.
///
/// So: decide once, latch, and only re-decide when the game has gone away.
pub fn watch(app: &AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let mut decided_this_run = false;
        #[cfg_attr(not(windows), allow(unused_variables, unused_mut))]
        let mut shut_ticks: u32 = 0;
        // How long the DLL's log was while the game was last seen shut: everything past it was
        // written by the game process that starts next. `None` until the app has seen the game
        // shut once (the app was opened with the game already running).
        let mut dll_log_mark: Option<u64> = None;
        loop {
            tokio::time::sleep(std::time::Duration::from_secs(2)).await;
            if !crate::gameproc::is_game_running() {
                dll_log_mark = Some(
                    secure_dir(&app)
                        .and_then(|d| std::fs::metadata(d.join(DLL_LOG)).ok())
                        .map(|m| m.len())
                        .unwrap_or(0),
                );
                // With the game shut, keep the plugin in step with what is locked: the next
                // start is the only moment it loads. Right after the game closes, then once a
                // minute, since the scan walks the tracks folder and must not run every tick.
                if decided_this_run || shut_ticks % 30 == 0 {
                    #[cfg(windows)]
                    sync_plugin(&app).await;
                }
                shut_ticks = shut_ticks.wrapping_add(1);
                decided_this_run = false; // game gone: decide again for the next run
                continue;
            }
            if decided_this_run {
                continue;
            }
            // Latch first, whatever we decide below: every path here is a once-per-run
            // decision, and none of them should be retried on a two-second timer.
            decided_this_run = true;

            // The game just started: pull keys for anything owned but not yet unlocked first, so
            // content bought while the app stayed open is playable this session without a restart.
            // `arm` then serves whatever now has a key.
            #[cfg(mxbsecure)]
            {
                crate::auto_unlock_now(&app, true).await;
            }

            // Always arm when there is secured content to serve — `arm` is a no-op when the scan
            // finds nothing, so a player with no locked content pays only a config + scan and
            // never sees an injection. However the game was started — Play or Steam — like FrostMod.
            arm(&app, dll_log_mark.take());
        }
    });
}

/// Arm secure content for the session that just started: stage the DLL, write the manifest
/// beside it, and inject. Best-effort and quiet on the common "nothing to secure" — a player
/// with no locked content should see no trace of this.
pub fn arm(app: &AppHandle, dll_log_mark: Option<u64>) {
    #[cfg(not(windows))]
    let _ = dll_log_mark;
    let assets = scan_secured(app);
    if assets.is_empty() {
        return;
    }
    let Some(dir) = run_dir(app) else {
        log::warn!("[secure] no writable run dir for secured content");
        return;
    };
    let dll = match stage_dll(app, &dir) {
        Ok(p) => p,
        Err(e) => {
            log::warn!("[secure] {e} (have {} secured asset(s))", assets.len());
            return;
        }
    };
    if let Err(e) = write_manifest(&assets, &dir) {
        log::warn!("[secure] couldn't write the manifest: {e}");
        return;
    }
    write_identity(&dir);
    // Off means off on every platform: no plugin on Windows, no injection under Proton or Wine.
    if !game_integration_on(app) {
        log::info!("[secure] Game Integration is off; the secure-content plugin stays out");
        return;
    }
    #[cfg(windows)]
    {
        // The game loaded its plugins when it started, so there is nothing to do in it now:
        // a plugin already in place is serving, and one written now serves from next start.
        match plugins_dir(app).ok_or_else(|| "the game folder isn't known".to_string())
            .and_then(|plugins| {
                let result = install_plugin(&plugins, &dll, &dir);
                if result.is_ok() {
                    crate::plugin_manifest::record_dir(&plugins);
                }
                result
            })
        {
            Ok(Plugin::Current) => {
                log::info!("[secure] game plugin serving {} asset(s)", assets.len());
                // The plugin was in place when this game started, so it is loading now.
                rebuild_lists_once_ready(app, &dir, dll_log_mark, &assets);
            }
            Ok(Plugin::Installed) => log::info!(
                "[secure] game plugin installed for {} asset(s); it loads when the game next starts",
                assets.len()
            ),
            Err(e) => log::warn!("[secure] couldn't install the game plugin: {e}"),
        }
    }
    #[cfg(not(windows))]
    inject_and_rescan(app, &dll, &dir, assets.len());
}

/// The Wine platforms: inject into the running game, then have FrostMod rescan once the hooks
/// are live. Windows loads the DLL as a plugin instead (see [`PLUGIN_NAME`]).
#[cfg(not(windows))]
fn inject_and_rescan(app: &AppHandle, dll: &std::path::Path, dir: &std::path::Path, count: usize) {
    let dll = dll.to_path_buf();
    // Where the DLL's log is now, so we only read what this injection adds.
    let dll_log = dir.join("mxbsecure.log");
    let log_from = std::fs::metadata(&dll_log).map(|m| m.len()).unwrap_or(0);
    match inject(app, &dll) {
        Ok(()) => {
            log::info!("[secure] injected mxbsecure.dll for {count} asset(s)");
            // The game lists its tracks at startup, usually before the DLL is in, so a
            // locked track never shows. Once the hooks are live, have FrostMod re-run the
            // content load so the scan sees it. Off-thread: the wait can take seconds.
            std::thread::spawn(move || {
                if !wait_for_hooks(&dll_log, log_from, std::time::Duration::from_secs(15)) {
                    log::warn!("[secure] the DLL never reported its hooks — see {}", dll_log.display());
                    return;
                }
                let outcome = crate::frostmod::signal_reload();
                log::info!("[secure] hooks live; asked FrostMod to rescan: {outcome:?}");
            });
        }
        Err(e) => log::warn!("[secure] injection failed: {e}"),
    }
}

/// The DLL's log, in the run dir beside the manifest.
const DLL_LOG: &str = "mxbsecure.log";

/// Whether any secured asset is something other than a track.
///
/// MX Bikes builds every content list once at boot: tracks, bikes, rider gear and the six paint
/// tables. On Windows the DLL loads as a plugin and unseals its keys on its own thread, so those
/// lists are usually built before the keys are ready, and a secured file is missing from them.
/// The DLL re-runs the track loader itself in its `Startup` export; nothing else is rebuilt there.
/// Everything else needs a FrostMod refresh, so only ask for it when there is something other
/// than a track to show.
///
/// The smallest FrostMod refresh that lists every secured asset, or `None` for tracks only.
/// A paint (bike or rider gear, under a `paints` folder) is in one of the six paint lists, so
/// the paint refresh covers it; other rider gear needs the gear refresh (gear models plus every
/// paint list); a bike needs the bikes refresh (bikes, series, bike paints); anything not
/// recognised, or a mix no single smaller refresh covers, needs the full reload.
#[cfg_attr(not(windows), allow(dead_code))]
fn list_rebuild_kind(assets: &[SecureAsset]) -> Option<crate::frostmod::ReloadKind> {
    use crate::frostmod::ReloadKind;
    let mut kind: Option<ReloadKind> = None;
    for a in assets {
        let has = |name: &str| a.blob_path.split(['/', '\\']).any(|c| c.eq_ignore_ascii_case(name));
        let this = if has("tracks") {
            continue;
        } else if has("paints") {
            ReloadKind::Paints
        } else if has("rider") {
            ReloadKind::Gear
        } else if has("bikes") {
            ReloadKind::Bikes
        } else {
            ReloadKind::Full
        };
        // Paints nests in Gear; any other mix of kinds is the full reload (as FrostMod merges).
        kind = Some(match (kind, this) {
            (None, k) => k,
            (Some(a), b) if a == b => a,
            (Some(ReloadKind::Paints), ReloadKind::Gear) | (Some(ReloadKind::Gear), ReloadKind::Paints) => {
                ReloadKind::Gear
            }
            _ => ReloadKind::Full,
        });
    }
    kind
}

/// Where in the DLL's log this game's lines start, when the app did not see the game start: the
/// last `[dll] attached` line, which the DLL writes first thing in every game process.
#[cfg_attr(not(windows), allow(dead_code))]
fn last_attach_offset(log: &std::path::Path) -> u64 {
    let bytes = std::fs::read(log).unwrap_or_default();
    let needle = b"[dll] attached";
    bytes
        .windows(needle.len())
        .rposition(|w| w == needle)
        .map(|i| i as u64)
        .unwrap_or(0)
}

/// Windows, once per game start: when the DLL reports its hooks (its keys and catalog are
/// ready), ask FrostMod to rebuild the game's content lists so secured paints, gear and bikes
/// appear: only the paint lists, or the gear and paint lists, when that is all they are
/// ([`list_rebuild_kind`]); the bikes refresh for a bike. This reuses FrostMod's verified content
/// reload rows, the same full reload the Wine platforms
/// send after injecting ([`inject_and_rescan`]) and a mid-session unlock sends
/// ([`refresh_after_change`]). FrostMod rebuilds every list from disk and re-applies paints to
/// riders already on track; the game's own boot scan ran before the DLL could serve them.
///
/// Without FrostMod nothing can rebuild those lists in the running game, so that is logged and
/// the app shows a hint.
#[cfg(windows)]
fn rebuild_lists_once_ready(app: &AppHandle, dir: &std::path::Path, mark: Option<u64>, assets: &[SecureAsset]) {
    let Some(kind) = list_rebuild_kind(assets) else {
        return; // tracks only: the DLL rebuilds the track list itself
    };
    let log = dir.join(DLL_LOG);
    let app = app.clone();
    let count = assets.len();
    std::thread::spawn(move || {
        let from = mark.unwrap_or_else(|| last_attach_offset(&log));
        // The DLL waits for its manifest and lease before installing hooks; give it a minute.
        if !wait_for_hooks(&log, from, std::time::Duration::from_secs(60)) {
            log::warn!(
                "[secure] startup: the DLL never reported its hooks, so the content lists were not rebuilt; see {}",
                log.display()
            );
            return;
        }
        // FrostMod creates its reload event as it initialises and drops any signal already set
        // then, so wait until it is listening, then a moment more, before signalling.
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
        while !crate::frostmod::reload_listener_present() && std::time::Instant::now() < deadline {
            std::thread::sleep(std::time::Duration::from_millis(250));
        }
        let outcome = if crate::frostmod::reload_listener_present() {
            std::thread::sleep(std::time::Duration::from_secs(1));
            // The smallest refresh that lists them: secured paints alone no longer rescan
            // tracks and bikes. An older FrostMod gets the full reload.
            let tag = crate::frostmod_manage::installed_version(&app);
            crate::frostmod::signal_reload_kind(kind, tag.as_deref())
        } else {
            crate::frostmod::ReloadOutcome::NotRunning
        };
        log::info!(
            "[secure] startup: hooks live; asked FrostMod for a {kind:?} refresh of the content lists for {count} secured asset(s): {outcome:?}"
        );
        if matches!(outcome, crate::frostmod::ReloadOutcome::NotRunning) {
            log::warn!(
                "[secure] FrostMod isn't running in the game, so secured paints, gear and bikes can't be added to the game's lists"
            );
            use tauri::Emitter;
            let _ = app.emit(
                "mxbsecure-blocked",
                serde_json::json!({ "reason": "frostmod", "count": count }),
            );
        }
    });
}

/// Bring secure-content serving in step after a key changes.
///
/// A Windows game plugin is loaded only during game startup.  Waiting for the periodic watcher
/// after an automatic unlock left a window where the key existed but `mxbsecure.dlo` had not yet
/// been installed; launching MX Bikes in that window meant the secured track could not appear.
/// Sync immediately while the game is shut, including downloading the digest-pinned release
/// module when needed.  Once the game is running its already-loaded plugin instead observes the
/// rewritten manifest and FrostMod is asked to rescan.
#[cfg_attr(not(mxbsecure), allow(dead_code))]
pub async fn refresh_after_change(app: &AppHandle) {
    if !crate::gameproc::is_game_running() {
        #[cfg(windows)]
        sync_plugin(app).await;
        return;
    }
    let Some(dir) = run_dir(app) else { return };
    let assets = scan_secured(app);
    if let Err(e) = write_manifest(&assets, &dir) {
        log::warn!("[secure] couldn't rewrite the manifest on unlock: {e}");
        return;
    }
    // The DLL polls the manifest (~2s) and reloads its catalog; give it a moment before the
    // rescan, or the rescan could run before the new asset is in the catalog.
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_secs(3));
        let outcome = crate::frostmod::signal_reload();
        log::info!("[secure] mid-session unlock: manifest rewritten, asked FrostMod to rescan: {outcome:?}");
    });
}

/// Wait for the DLL to finish installing its hooks. It sets up on its own thread, so
/// `LoadLibraryW` returns first; it says when it's done in its log, past `from`. `false` on
/// a failed install or a timeout.
fn wait_for_hooks(log: &std::path::Path, from: u64, timeout: std::time::Duration) -> bool {
    use std::io::{Read, Seek, SeekFrom};
    let deadline = std::time::Instant::now() + timeout;
    while std::time::Instant::now() < deadline {
        // Bytes, not a String: a path in the log needn't be UTF-8, and one bad byte would
        // hide the line we're waiting for.
        let mut bytes = Vec::new();
        if let Ok(mut f) = std::fs::File::open(log) {
            // A log shorter than the mark was replaced since: all of it is new.
            let len = f.metadata().map(|m| m.len()).unwrap_or(0);
            let from = if len < from { 0 } else { from };
            if f.seek(SeekFrom::Start(from)).is_ok() {
                let _ = f.read_to_end(&mut bytes);
            }
        }
        let tail = String::from_utf8_lossy(&bytes);
        if tail.contains("[dll] hooks installed") {
            return true;
        }
        if tail.contains("[dll] install failed") {
            return false;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    false
}

/// The copy of the DLL the game loads itself, from its own `plugins` folder.
///
/// A plugin is loaded by the game at startup, the way it loads FrostMod's session plugin, so
/// nothing has to reach into the game's process: this app used to inject the DLL with a
/// remote thread, which is what Windows Defender quarantined the 0.18 installers for. The DLL
/// answers the plugin exports and reads its manifest, lease and log from the run dir that
/// [`PLUGIN_POINTER`] beside it names.
#[cfg(windows)]
const PLUGIN_NAME: &str = "mxbsecure.dlo";

/// One line beside the plugin: the run dir, where [`arm`] writes the manifest.
#[cfg(windows)]
const PLUGIN_POINTER: &str = "mxbsecure.dir";

/// `<game>\plugins`, or `None` when the game folder isn't known.
#[cfg(windows)]
fn plugins_dir(app: &AppHandle) -> Option<PathBuf> {
    let cfg = crate::config::load(app).ok()?;
    let dir = cfg.install_dir();
    (!dir.trim().is_empty()).then(|| PathBuf::from(dir).join("plugins"))
}

/// What installing the plugin came to.
#[cfg(windows)]
#[derive(Debug, PartialEq)]
enum Plugin {
    /// Already there, byte for byte: the game loaded it at startup.
    Current,
    /// Written now. A game already running took its plugins at startup, so this one is live
    /// from the next start.
    Installed,
}

/// Put the DLL in the game's `plugins` folder as [`PLUGIN_NAME`], and the run dir beside it.
///
/// Byte-compared like [`stage_dll`]: a running game holds its plugins open, so an unchanged
/// copy must not be rewritten, and a changed one is only replaceable while the game is shut.
#[cfg(windows)]
fn install_plugin(plugins: &std::path::Path, dll: &std::path::Path, run_dir: &std::path::Path) -> Result<Plugin, String> {
    std::fs::create_dir_all(plugins).map_err(|e| format!("creating {}: {e}", plugins.display()))?;
    let pointer = plugins.join(PLUGIN_POINTER);
    let want = format!("{}\n", run_dir.display());
    if std::fs::read_to_string(&pointer).ok().as_deref() != Some(want.as_str()) {
        std::fs::write(&pointer, &want).map_err(|e| format!("writing {}: {e}", pointer.display()))?;
    }
    let bytes = std::fs::read(dll).map_err(|e| format!("reading {}: {e}", dll.display()))?;
    let dlo = plugins.join(PLUGIN_NAME);
    if std::fs::read(&dlo).is_ok_and(|old| old == bytes) {
        return Ok(Plugin::Current);
    }
    std::fs::write(&dlo, &bytes).map_err(|e| format!("writing {}: {e}", dlo.display()))?;
    Ok(Plugin::Installed)
}

/// Take the plugin out of the game's folder: a player with nothing locked carries none of it.
#[cfg(windows)]
fn remove_plugin(plugins: &std::path::Path) {
    for name in [PLUGIN_NAME, PLUGIN_POINTER] {
        let path = plugins.join(name);
        if path.exists() {
            if let Err(e) = std::fs::remove_file(&path) {
                log::warn!("[secure] couldn't remove {}: {e}", path.display());
            }
        }
    }
}

/// Keep the game's `plugins` folder in step with what is locked, while the game is shut.
///
/// Called from [`watch`] whenever the game isn't running, so the plugin is in place before
/// the first launch after an unlock rather than one launch late. Quiet when nothing changes.
#[cfg(windows)]
async fn sync_plugin(app: &AppHandle) {
    let Some(plugins) = plugins_dir(app) else { return };
    if !game_integration_on(app) {
        remove_plugin(&plugins);
        return;
    }
    let assets = scan_secured(app);
    if assets.is_empty() {
        remove_plugin(&plugins);
        return;
    }
    if let Err(e) = ensure_module(app).await {
        log::warn!("[secure] {e}");
        return;
    }
    let Some(dir) = run_dir(app) else { return };
    let staged = stage_dll(app, &dir).and_then(|dll| {
        write_manifest(&assets, &dir)?;
        install_plugin(&plugins, &dll, &dir)
    });
    match staged {
        Ok(Plugin::Installed) => {
            crate::plugin_manifest::record_dir(&plugins);
            log::info!("[secure] installed the game plugin for {} asset(s)", assets.len());
        }
        Ok(Plugin::Current) => crate::plugin_manifest::record_dir(&plugins),
        Err(e) => log::warn!("[secure] couldn't install the game plugin: {e}"),
    }
}

/// The injector's argv: attach to the running game by name and load `dll_win`, which is the DLL
/// as the *prefix* sees it. Pure, so the shape both Wine arms hand to a wrapper is covered by a
/// test on any host — the one thing that must not drift, since a wrong argv fails inside Wine,
/// where nothing on this side of the wall can see it.
#[cfg(any(target_os = "linux", target_os = "macos"))]
fn attach_args(exe_name: &str, dll_win: String) -> Vec<String> {
    vec!["--attach".into(), exe_name.into(), dll_win]
}

/// Inject `dll` into the running game under Proton (Linux/SteamOS).
///
/// The DLL is a Windows PE and the game runs under Wine, so the injection has to happen from
/// inside the same Proton prefix — exactly like FrostMod. We launch our small `inject.exe` in
/// `--attach` mode through the game's Proton runner: it finds the running `mxbikes.exe` in the
/// prefix and `LoadLibraryW`s the DLL, which it reads through Wine's `Z:` drive.
///
/// The DLL's own Steam lookup reads an empty Wine registry under Proton, so the live id is
/// resolved natively and left in the `identity` file beside the DLL (see [`write_identity`]).
/// Not the injector's environment: a DLL loaded into the game reads the *game's* environment, and
/// under Proton the game is Steam's child, not ours — nothing we set here would ever reach it.
#[cfg(target_os = "linux")]
fn inject(app: &AppHandle, dll: &std::path::Path) -> Result<(), String> {
    let cfg = crate::config::load(app).unwrap_or_default();
    let runner = crate::proton::find(cfg.game(), &cfg.wine_runner).map_err(|e| e.to_string())?;

    // The injector exe, staged beside the DLL so it too is reachable from inside the prefix.
    let injector = stage_injector(app)?;

    // FrostMod is a Windows program: hand it the DLL as the prefix sees it (`Z:\…`), not `/home/…`.
    let dll_win = crate::proton::windows_path(&runner.prefix(), dll);
    let exe_name = cfg.game().exe; // e.g. "mxbikes.exe" — matched by name inside the prefix.
    let args = attach_args(exe_name, dll_win);

    let mut cmd = runner.command(&injector, &args);
    // Proton is voluble on its way to starting a Windows program; keep it beside the DLL, next to
    // the log the collector already picks up, so a failed injection under Proton has an account.
    if let Ok(f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(dll.with_file_name("proton.log"))
    {
        if let Ok(err) = f.try_clone() {
            cmd.stdout(f).stderr(err);
        }
    }
    log::info!(
        "[secure] injecting via {}: {} --attach {} {}",
        runner.via(),
        injector.display(),
        exe_name,
        dll.display()
    );
    let status = cmd
        .status()
        .map_err(|e| format!("couldn't start the injector through {}: {e}", runner.via()))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("injector exited with {status} — see proton.log beside the DLL"))
    }
}

/// Inject `dll` into the running game under Wine (macOS — CrossOver, Whisky or plain Wine).
///
/// Same shape as the Proton arm and for the same reason: the DLL is a Windows PE, so the
/// `LoadLibraryW` has to come from inside the bottle that holds `mxbikes.exe`. The difference is
/// which wrapper owns that bottle, which [`crate::winehost`] answers — the same pair Play and
/// FrostMod's start already ask for.
///
/// What the DLL needs from this side of the wall does *not* ride on this command: a DLL loaded
/// into the game reads the game's environment, not the injector's. The Mac's hardware UUID — what
/// the macOS `.mxbkey` machine layer is keyed on — is put on the game at launch instead (see
/// [`crate::gameproc`]), which works because on macOS this app is what launches it, there being
/// no Mac build for Steam to launch. The Steam ID goes in a file beside the DLL, which the DLL
/// reads on attach, so it survives a game the player started themselves.
#[cfg(target_os = "macos")]
fn inject(app: &AppHandle, dll: &std::path::Path) -> Result<(), String> {
    let cfg = crate::config::load(app).unwrap_or_default();
    let (prefix, runner) =
        crate::gameproc::game_prefix_and_runner(&cfg).map_err(|e| format!("{e:#}"))?;
    // Without a Z: drive the bottle cannot see our data folder at all, so neither the injector
    // nor the DLL beside it is reachable. Say which setting fixes it rather than failing at a
    // path the player never typed.
    if !crate::winehost::has_z_drive(&prefix) {
        return Err(
            "This bottle has no Z: drive, so secured content can't be reached from inside it. \
             Add one mapped to / in your wrapper's drive settings (CrossOver: Bottle → Control \
             Panel → Drives), then start the game again."
                .into(),
        );
    }

    let injector = stage_injector(app)?;
    let dll_win = crate::winehost::windows_path(&prefix, dll);
    let exe_name = cfg.game().exe;
    let args = attach_args(exe_name, dll_win);
    let launch = crate::winehost::plan(&runner, &prefix, &injector, &args);

    let mut cmd = std::process::Command::new(&launch.program);
    cmd.args(&launch.args);
    for (key, value) in &launch.env {
        cmd.env(key, value);
    }
    // Wine is voluble on its way to starting a Windows program, and none of it would otherwise
    // be anywhere a player can reach. Beside the DLL, next to the log the collector picks up.
    if let Ok(f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(dll.with_file_name("wine.log"))
    {
        if let Ok(err) = f.try_clone() {
            cmd.stdout(f).stderr(err);
        }
    }
    log::info!(
        "[secure] injecting via {}: {} --attach {} {}",
        runner.via(),
        injector.display(),
        exe_name,
        dll.display()
    );
    let status = cmd
        .status()
        .map_err(|e| format!("couldn't start the injector through {}: {e}", runner.via()))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("injector exited with {status} — see wine.log beside the DLL"))
    }
}

#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
fn inject(_app: &AppHandle, _dll: &std::path::Path) -> Result<(), String> {
    Err("injection is supported on Windows, macOS and Linux (Proton)".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The 0.19.2-beta.2/3 "app won't open" bug: an install updated from 0.19.0 still had that
    /// build's `resources\mxbsecure.dll` (and the copy staged from it). The app loads the DLL
    /// into itself for seal/unseal, and the old one's `DllMain` started its hook thread there,
    /// killing the app silently seconds after launch. Every copy that isn't the pinned DLL goes;
    /// the pinned one, wherever it sits, stays.
    #[test]
    fn stale_dll_copies_are_removed_and_the_pinned_one_is_kept() {
        let dir = std::env::temp_dir().join(format!("frost-stale-dll-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let resources = dir.join("MXB App").join("resources");
        let secure = dir.join("com.frost.mxbikes").join("secure");
        std::fs::create_dir_all(&resources).unwrap();
        std::fs::create_dir_all(&secure).unwrap();

        let pinned_bytes = b"the DLL this build pins".to_vec();
        let pinned = mxb_core::plugins::sha256_hex(&pinned_bytes);
        let old_resource = resources.join("mxbsecure.dll");
        let old_staged = secure.join("mxbsecure.dll");
        let good_staged = secure.join("mxbsecure-good.dll");
        let missing = dir.join("mxbsecure.dll");
        std::fs::write(&old_resource, b"0.19.0's DLL, no host guard").unwrap();
        std::fs::write(&old_staged, b"0.19.0's DLL, no host guard").unwrap();
        std::fs::write(&good_staged, &pinned_bytes).unwrap();

        let paths = [old_resource.clone(), old_staged.clone(), good_staged.clone(), missing];
        let removed = purge_stale_dlls_in(&paths, &pinned.to_uppercase());
        assert_eq!(removed, vec![old_resource.clone(), old_staged.clone()]);
        assert!(!old_resource.exists() && !old_staged.exists(), "nothing stale is left to load");
        assert!(good_staged.exists(), "the pinned DLL is never touched");
        assert!(purge_stale_dlls_in(&paths, &pinned).is_empty(), "a second pass has nothing to do");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_dll_that_isnt_the_pinned_one_is_never_staged() {
        let dir = std::env::temp_dir().join(format!("frost-pinned-dll-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let run = dir.join("run");
        std::fs::create_dir_all(&run).unwrap();
        let good = dir.join("good.dll");
        let evil = dir.join("evil.dll");
        std::fs::write(&good, b"pinned module").unwrap();
        std::fs::write(&evil, b"someone else's module").unwrap();
        let pinned = mxb_core::plugins::sha256_hex(b"pinned module");

        let dst = run.join("mxbsecure.dll");
        assert!(stage_pinned(&evil, &dst, Some(&pinned)).is_err());
        assert!(!dst.exists());
        let staged = stage_pinned(&good, &dst, Some(&pinned)).unwrap();
        assert_eq!(std::fs::read(staged).unwrap(), b"pinned module");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_swapped_injector_never_replaces_the_pinned_one() {
        let dir = std::env::temp_dir().join(format!("frost-pinned-inject-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let shipped = dir.join("mxbsecure-inject.exe");
        let staged = dir.join("staged-inject.exe");
        std::fs::write(&shipped, b"pinned injector").unwrap();
        let pinned = mxb_core::plugins::sha256_hex(b"pinned injector");
        stage_pinned(&shipped, &staged, Some(&pinned)).unwrap();

        std::fs::write(&shipped, b"someone else's injector").unwrap();
        assert!(stage_pinned(&shipped, &staged, Some(&pinned)).is_err());
        assert_eq!(std::fs::read(&staged).unwrap(), b"pinned injector");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_secured_header_cannot_inject_a_second_manifest_record() {
        let dir = std::env::temp_dir().join(format!("frost-manifest-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let asset = SecureAsset {
            game_name: "pinehill.pkz\nother.pkz\tother.blob\tother.key".into(),
            blob_path: "pinehill.mxbsecure".into(),
            mxbkey_path: "pinehill.mxbsecurekey".into(),
        };

        assert!(write_manifest(&[asset], &dir).is_err());
        assert!(!dir.join("manifest.tsv").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The game loads the plugin only at startup, so whether a copy was already in place is
    /// the difference between "serving now" and "from the next start" — and an unchanged copy
    /// must not be rewritten under a running game that holds it open.
    #[cfg(windows)]
    #[test]
    fn the_plugin_is_written_once_and_names_the_run_dir() {
        let root = std::env::temp_dir().join(format!("frost-plugin-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let (plugins, run) = (root.join("game").join("plugins"), root.join("run"));
        std::fs::create_dir_all(&run).unwrap();
        let dll = run.join("mxbsecure.dll");
        std::fs::write(&dll, b"MZ plugin v1").unwrap();

        assert_eq!(install_plugin(&plugins, &dll, &run), Ok(Plugin::Installed));
        assert_eq!(std::fs::read(plugins.join(PLUGIN_NAME)).unwrap(), b"MZ plugin v1");
        assert_eq!(std::fs::read_to_string(plugins.join(PLUGIN_POINTER)).unwrap().trim(), run.display().to_string());
        assert_eq!(install_plugin(&plugins, &dll, &run), Ok(Plugin::Current));

        std::fs::write(&dll, b"MZ plugin v2").unwrap();
        assert_eq!(install_plugin(&plugins, &dll, &run), Ok(Plugin::Installed));

        remove_plugin(&plugins);
        assert!(!plugins.join(PLUGIN_NAME).exists() && !plugins.join(PLUGIN_POINTER).exists());
        let _ = std::fs::remove_dir_all(root);
    }
    use std::time::Duration;

    /// The whole macOS injection, short of Wine running it: the injector is started through the
    /// wrapper that owns the bottle, told to attach to the game by name, and handed the DLL as a
    /// `Z:` path — our data folder is outside the bottle, so `C:` could not name it.
    #[cfg(target_os = "macos")]
    #[test]
    fn the_mac_injector_attaches_through_the_wrapper_with_a_z_path() {
        let prefix = std::path::Path::new("/Users/rider/Bottles/MXB");
        let dll = std::path::Path::new(
            "/Users/rider/Library/Application Support/mxb-app/secure/mxbsecure.dll",
        );
        let runner = crate::winehost::Runner {
            program: "/usr/local/bin/wine".into(),
            kind: crate::winehost::RunnerKind::Wine { via: "Wine" },
        };
        let args = attach_args("mxbikes.exe", crate::winehost::windows_path(prefix, dll));
        let launch =
            crate::winehost::plan(&runner, prefix, std::path::Path::new("/opt/inject.exe"), &args);

        assert_eq!(launch.program, std::path::PathBuf::from("/usr/local/bin/wine"));
        assert_eq!(
            launch.args,
            vec![
                "/opt/inject.exe".to_string(),
                "--attach".into(),
                "mxbikes.exe".into(),
                r"Z:\Users\rider\Library\Application Support\mxb-app\secure\mxbsecure.dll"
                    .into(),
            ]
        );
        assert_eq!(
            launch.env,
            vec![("WINEPREFIX".to_string(), "/Users/rider/Bottles/MXB".to_string())]
        );
    }

    #[test]
    fn waits_for_this_injections_hooks_only() {
        let dir = std::env::temp_dir().join(format!("frost-secure-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let log = dir.join("mxbsecure.log");
        // A previous session's success is already in the file; it mustn't count.
        std::fs::write(&log, "[dll] hooks installed — secured reads now served from RAM\n").unwrap();
        let from = std::fs::metadata(&log).unwrap().len();
        assert!(!wait_for_hooks(&log, from, Duration::from_millis(300)));

        let mut body = std::fs::read_to_string(&log).unwrap();
        body.push_str("[dll] attached\n[dll] hooks installed — secured reads now served from RAM\n");
        std::fs::write(&log, &body).unwrap();
        assert!(wait_for_hooks(&log, from, Duration::from_millis(300)));

        // A failed install stops the wait at once rather than running out the clock.
        let from = std::fs::metadata(&log).unwrap().len();
        body.push_str("[dll] install failed: nope\n");
        std::fs::write(&log, &body).unwrap();
        let started = std::time::Instant::now();
        assert!(!wait_for_hooks(&log, from, Duration::from_secs(5)));
        assert!(started.elapsed() < Duration::from_secs(1));
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn asset(blob: &str) -> SecureAsset {
        SecureAsset { game_name: "x".into(), blob_path: blob.into(), mxbkey_path: String::new() }
    }

    #[test]
    fn only_non_track_content_asks_for_the_list_rebuild() {
        // The DLL rebuilds the track list itself; paints, gear and bikes need FrostMod's reload.
        let track = asset(r"C:\G\mods\Tracks\motocross\Pine.mxbsecure");
        let paint = asset(r"C:\G\mods\bikes\KTM450\paints\Red.mxbsecure");
        let helmet = asset("/home/r/mods/rider/helmets/Airoh/paints/Blue.MXBSECURE");
        assert!(list_rebuild_kind(&[track.clone()]).is_none());
        assert!(list_rebuild_kind(&[]).is_none());
        assert!(list_rebuild_kind(&[track, paint]).is_some());
        assert!(list_rebuild_kind(&[helmet]).is_some());
    }

    #[test]
    fn the_startup_refresh_is_the_smallest_that_lists_them() {
        use crate::frostmod::ReloadKind;
        let track = asset(r"C:\G\mods\Tracks\motocross\Pine.mxbsecure");
        let bike_paint = asset(r"C:\G\mods\bikes\KTM450\paints\Red.mxbsecure");
        let helmet_paint = asset("/home/r/mods/rider/helmets/Airoh/paints/Blue.MXBSECURE");
        let helmet = asset(r"C:\G\mods\rider\helmets\Airoh\model.mxbsecure");
        let bike = asset(r"C:\G\mods\bikes\KTM450.mxbsecure");
        assert_eq!(list_rebuild_kind(&[track.clone()]), None);
        assert_eq!(list_rebuild_kind(&[]), None);
        assert_eq!(list_rebuild_kind(&[track.clone(), bike_paint.clone()]), Some(ReloadKind::Paints));
        assert_eq!(list_rebuild_kind(&[bike_paint.clone(), helmet_paint]), Some(ReloadKind::Paints));
        assert_eq!(list_rebuild_kind(&[bike_paint.clone(), helmet]), Some(ReloadKind::Gear));
        assert_eq!(list_rebuild_kind(&[bike_paint, bike.clone(), track.clone()]), Some(ReloadKind::Full));
        assert_eq!(list_rebuild_kind(&[bike.clone(), track]), Some(ReloadKind::Bikes));
        assert_eq!(list_rebuild_kind(&[bike.clone(), bike.clone()]), Some(ReloadKind::Bikes));
        let helmet_model = asset(r"C:\G\mods\rider\helmets\Airoh\model.mxbsecure");
        assert_eq!(list_rebuild_kind(&[bike, helmet_model]), Some(ReloadKind::Full));
    }

    #[test]
    fn this_games_lines_start_at_its_attach() {
        let dir = std::env::temp_dir().join(format!("frost-secure-attach-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let log = dir.join("mxbsecure.log");
        let _ = std::fs::remove_file(&log);
        assert_eq!(last_attach_offset(&log), 0, "no log yet");
        let old = "[dll] attached; log at x\n[dll] hooks installed — secured reads now served from RAM\n";
        std::fs::write(&log, format!("{old}[dll] attached; log at x\n")).unwrap();
        let from = last_attach_offset(&log);
        assert_eq!(from, old.len() as u64);
        // The previous game's success is before the mark, so it doesn't count for this one.
        assert!(!wait_for_hooks(&log, from, Duration::from_millis(200)));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_log_replaced_since_the_mark_is_read_from_its_start() {
        let dir = std::env::temp_dir().join(format!("frost-secure-shrunk-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let log = dir.join("mxbsecure.log");
        std::fs::write(&log, "[dll] hooks installed\n").unwrap();
        // The mark was taken on a longer, older log that has since been deleted.
        assert!(wait_for_hooks(&log, 10_000, Duration::from_millis(300)));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn upper_case_blobs_are_scanned_for_unlock() {
        let dir = std::env::temp_dir().join(format!("frost-secure-case-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let paints = dir.join("bikes").join("KTM450").join("paints");
        std::fs::create_dir_all(&paints).unwrap();
        std::fs::write(paints.join("Red.MXBSECURE"), b"x").unwrap();
        std::fs::write(paints.join("Blue.mxbsecure"), b"x").unwrap();
        std::fs::write(paints.join("Blue.mxbsecurekey"), b"k").unwrap();
        let mut found = Vec::new();
        collect_blobs(&dir, &mut found);
        assert_eq!(found.len(), 2, "both blobs, no key: {found:?}");
        assert!(found.iter().any(|p| p.ends_with("Red.MXBSECURE")));
        let red = std::path::Path::new("Red.MXBSECURE");
        // A v1-style name with no readable header falls back to the file name, any case.
        assert_eq!(game_name_of(red, "Red.MXBSECURE"), "Red");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_vault_name_cannot_escape_the_vault() {
        // asset_id and Steam ID come from a blob header and a VDF — untrusted input that is
        // joined into a path, so traversal and separators must not survive.
        assert_eq!(vault_component("trk_pinehill").as_deref(), Some("trk_pinehill"));
        assert_eq!(vault_component("  76561198000000001 ").as_deref(), Some("76561198000000001"));
        assert_eq!(vault_component("../../etc/passwd").as_deref(), Some(".._.._etc_passwd"));
        assert_eq!(vault_component(r"a\b").as_deref(), Some("a_b"));
        assert_eq!(vault_component(".."), None, "dots only");
        assert_eq!(vault_component("."), None);
        assert_eq!(vault_component("   "), None, "empty");
    }

    #[test]
    fn a_restored_key_lands_at_the_name_the_scan_looks_for() {
        // The repair path writes the key back beside the blob; discovery has to find exactly
        // that file, or a restore would look like it did nothing.
        let dir = std::env::temp_dir().join(format!("frost-vault-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let blob = dir.join("pinehill.mxbsecure").to_string_lossy().to_string();
        std::fs::write(&blob, b"not a real blob").unwrap();
        assert_eq!(existing_key_path(&blob), None, "no key to start with");

        let wrote = write_key_beside(&blob, b"sealed-key-bytes").unwrap();
        assert_eq!(wrote, key_path_for(&blob));
        assert_eq!(existing_key_path(&blob).as_deref(), Some(wrote.as_str()));
        assert_eq!(std::fs::read(&wrote).unwrap(), b"sealed-key-bytes");

        // Restoring over a key that no longer opens replaces it rather than failing.
        let again = write_key_beside(&blob, b"a-newer-sealed-key").unwrap();
        assert_eq!(std::fs::read(&again).unwrap(), b"a-newer-sealed-key");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn revoking_takes_the_legacy_key_too() {
        // A blob can have either sibling name, and `existing_key_path` reads both — so a
        // revocation that only deleted the new name would leave the asset playing off the old
        // one. That is the whole failure this path exists to prevent, so it is asserted through
        // `existing_key_path` rather than by checking the file names.
        let dir = std::env::temp_dir().join(format!("frost-revoke-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let blob = dir.join("pinehill.mxbsecure").to_string_lossy().to_string();
        std::fs::write(&blob, b"not a real blob").unwrap();

        // Nothing to take back is success, not an error: the outcome asked for is "no key here".
        assert!(!remove_key_beside(&blob), "nothing was there");

        std::fs::write(key_path_for(&blob), b"sealed").unwrap();
        std::fs::write(format!("{blob}.mxbkey"), b"older-sealed").unwrap();
        assert!(existing_key_path(&blob).is_some());

        assert!(remove_key_beside(&blob));
        assert_eq!(existing_key_path(&blob), None, "both siblings are gone");
        // And the blob itself is left alone — it is the buyer's file, and it is worthless
        // without a key anyway.
        assert!(std::path::Path::new(&blob).exists());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
