// Prevents an additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

pub(crate) use mxb_core::bikefiles;
mod archive_guard;
mod devdirs;
mod bikeswap;
mod bundle;
mod cancel;
mod mxbmrp3;
mod protection;
mod frostserver_local;
pub(crate) use mxb_core::cfg;
mod trackbook;
mod trainerfix;
mod trashbin;
mod safedelete;

pub(crate) use mxb_core::cloudfiles;
pub(crate) use mxb_core::config;
pub(crate) use mxb_core::{antidebug, appgate as gate};
mod cookie_session;
mod crashreports;
mod downloads;
mod display_page;
mod dropzone;
mod feel;
mod fileshare;
mod firstpaint;
mod frostmod;
mod frostmod_manage;
pub(crate) use mxb_core::game;
pub(crate) use mxb_core::{docsdir, gamefolders};
use mxb_core::fileinfo;
mod gameproc;
mod gamesdk;
mod gameplugins;
mod game_cleanup;
mod plugin_manifest;
mod viewonly;
mod gamecache;
mod crashlog;
mod hub_clearance;
mod hub_session;
mod identity;
mod imgcache;
mod install;
#[cfg(test)]
mod install_layouts_tests;
mod launchguard;
mod ledger;
pub(crate) use mxb_core::library;
mod liveshare;
pub(crate) use mxb_core::linkwalk;
mod logs;
mod masterfeed;
mod masterstatus;
mod memwatch;
pub(crate) use mxb_core::modelswap;
mod mods;
mod modstate;
mod modwatch;
mod cf_check;
mod mxb_fetch;
mod mxb_session;
mod overlay;
mod profilecheck;
mod profilewatch;
pub(crate) use mxb_core::paint;
pub(crate) use mxb_core::paintwatch;
mod peident;
pub(crate) use mxb_core::pkz;
/// Paid plugins: what this install may run, and how it proves it offline. Shared, because a
/// plugin's panels now open in Frost's Studio while its licence is still bought, installed
/// and updated here — one licence check, compiled into both binaries.
pub(crate) use mxb_core::plugins;
/// What the running game has loaded, reported for diagnostics.
mod procmods;
mod roster;
/// Beta capture aid: logs the running build's fingerprint and, on request, a memory region's
/// bytes, so a clean-install baseline can be read off the app log to arm state invariants.
mod statedump;
mod storage;
/// What the running game's own memory says about itself — digests of named regions, compared
/// against a per-build baseline the control plane holds. The client half of state invariants.
mod stateinvariants;
#[cfg(sidecar)]
#[cfg(mxbsecure)]
pub(crate) use mxb_core::mxbsecure;
/// Linux only: the Proton prefix the game runs in, and how to put a Windows program in it.
#[cfg(target_os = "linux")]
pub(crate) use mxb_core::proton;

/// This Mac's hardware UUID, which secured content is keyed on — handed to the game at launch so
/// the DLL inside it can unwrap a macOS `.mxbkey` (see `mxbsecure::mac_machine_id`). `None` on a
/// build without the secure module, off macOS, or when IOKit won't answer.
#[cfg(mxbsecure)]
pub(crate) fn mxbsecure_machine_id() -> Option<String> {
    mxbsecure::mac_machine_id()
}
#[cfg(not(mxbsecure))]
pub(crate) fn mxbsecure_machine_id() -> Option<String> {
    None
}
/// The world-server browser: speaks the master-server protocol to list live servers.
/// Local-only, like [`sidecar`] — the public tree neither has the file nor the feature.
#[cfg(worldnet)]
mod worldnet;
use mxb_core::steamid;
mod secure_install;
mod secure_launch;
mod server_admin;
mod serverhold;

pub(crate) use mxb_core::presets;
mod paintroom;
mod paintsync;
mod modelsync;
mod racemode;
mod ranked;
mod health;
mod reshade;
mod reshade_pack;
mod tyres;
mod savedservers;
mod serverbook;
mod serverfilter;
mod friends;
mod serverqueue;
mod servers;
mod serverwatch;
mod sessionwatch;
mod shop_catalog_session;
mod shop_credentials;
mod shop_fetch;
mod shop_installed;
mod shop_session;
pub(crate) use mxb_core::soundmods;
pub(crate) use mxb_core::texstore;
/// The tracks that came with the game — the ones no scan of the mods tree can see.
pub(crate) use mxb_core::trackstock;
mod update_channel;
pub(crate) use mxb_core::upload;
pub(crate) use mxb_core::usage;
mod vcruntime;
mod voice;
pub(crate) use mxb_core::winehost;

use config::AppConfig;
use devdirs::AppDirs;
use frostmod::ReloadOutcome;
use frostmod_manage::{FrostmodProcess, FrostmodStatus, InstallReport};
use library::InstalledMod;
use modwatch::ModWatcher;
use paintwatch::{LookWatcher, PaintWatcher, SourceWatcher};
use serverwatch::CachedServers;
// Decoding a paint's textures is per-texture CPU work over no shared state, and every path
// that does it wants the same treatment — so this sits here rather than in one function.
use mods::mxb::WpModsSource;
use mods::{ModDetail, ModRating, ModSort, ModSource, ModSummary};
use profilecheck::ProfileCheckState;
use profilewatch::ProfileWatcher;
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    Emitter, Manager, State, WindowEvent,
};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt};

/// The app window, as opposed to the transient ones the app opens alongside it (the
/// overlay, the mxb-mods.com clearance check, the shop login). `tauri.conf.json` declares
/// it without an explicit label, which is Tauri's default of `main`.
pub(crate) const MAIN_WINDOW: &str = "main";

/// The shop login WebView, opened on demand and closed once the session is captured.
const SHOP_LOGIN_WINDOW: &str = "shop-login";
/// The MXB Hub sign-in window. Transient like the shop's: it is the user typing a password
/// into the store's own page, and it closes the moment the cookie appears.
const HUB_LOGIN_WINDOW: &str = "hub-login";

/// Whether closing this window should park it in the tray rather than destroy it.
///
/// Only the main window. The transient ones are owned by the code that opened them, and
/// hiding one instead of closing it keeps its label registered for the life of the
/// process — the next attempt to build it then fails with "a webview with label `…`
/// already exists" and never opens again. A tester hit exactly that on the mxb-mods.com
/// clearance window: the first Cloudflare handshake worked, and every Retry afterwards
/// silently did nothing.
fn parks_in_tray(label: &str) -> bool {
    label == MAIN_WINDOW
}

/// Whether closing the main window should park it in the tray instead of ending the app.
///
/// `painted` is the one that isn't a preference: a window that never painted has no close
/// button in it, so parking it leaves the player nothing — the process stays alive holding
/// the single-instance guard, and the next launch hands the same dead window straight back.
///
/// Never parks on Linux: the tray runs through libayatana-appindicator, which doesn't
/// deliver click events to Tauri and isn't present at all on a stock GNOME desktop, so
/// hiding there can strand the window with no way back. Never in a dev build either, or a
/// `tauri dev` run would linger in the tray and block the next one.
fn parks_on_close(painted: bool, run_in_background: bool) -> bool {
    let tray_can_restore = cfg!(not(target_os = "linux"));
    painted && run_in_background && tray_can_restore && !cfg!(debug_assertions)
}

/// Whether a window may make this IPC call.
///
/// Exists for the two windows that run a *remote* origin. [`mxb_fetch`] parks a hidden webview
/// on mxb-mods.com and hands catalog fetches back; [`shop_fetch`] parks one on
/// mxbikes-shop.com and hands the signed-in purchases page back. Giving each a capability is
/// what lets its page speak to us at all. But a capability grants IPC in general, and the
/// commands registered with `generate_handler!` are not covered by the permission ACL — so
/// without this, script on either site could call `create_config`, `install_mod` or anything
/// else the app exposes.
///
/// So both get an allowlist of exactly one call: emitting their result event. Every other
/// window is unaffected and keeps whatever its own capability file grants.
fn ipc_allowed(label: &str, command: &str) -> bool {
    if label != mxb_fetch::WINDOW && label != shop_fetch::WINDOW {
        return true;
    }
    command == "plugin:event|emit"
}

/// Whether first-run setup is actually complete.
///
/// This deliberately does not mean merely "a config can be loaded": folder detection and
/// the Steam sign-in gate may write config before the final integration choice. Returning
/// true for that partial state lets an older cached WebView call `get_config` and open Browse,
/// bypassing the choice. Keep the backend boundary authoritative as well as the React branch.
fn setup_ready(cfg: Option<&AppConfig>) -> bool {
    cfg.is_some_and(|cfg| cfg.setup_complete && !cfg.mods_path.trim().is_empty())
}

#[tauri::command]
fn is_configured(app: tauri::AppHandle) -> bool {
    let cfg = config::load_or_detect(&app);
    setup_ready(cfg.as_ref())
}

#[cfg(test)]
mod csp_tests {
    /// The main window renders remote HTML (mod descriptions) and can call every app command,
    /// so it must ship with a CSP that refuses inline event handlers and plugins. Extension
    /// views are srcdoc frames that inherit this policy and run inline `<script>`, which is why
    /// `script-src-elem` allows inline while `script-src-attr` does not.
    #[test]
    fn the_main_window_has_a_content_security_policy() {
        let conf: serde_json::Value =
            serde_json::from_str(include_str!("../tauri.conf.json")).expect("tauri.conf.json parses");
        let csp = conf["app"]["security"]["csp"].as_str().expect("csp is set, not null");
        for needed in ["default-src 'self'", "script-src-attr 'none'", "object-src 'none'", "frame-src 'none'"] {
            assert!(csp.contains(needed), "{needed} missing from {csp}");
        }
        assert!(!csp.contains("unsafe-eval"), "{csp}");
    }

    /// The sources one directive allows, or nothing when the policy doesn't set it.
    fn directive<'a>(csp: &'a str, name: &str) -> Vec<&'a str> {
        csp.split(';')
            .map(str::trim)
            .find_map(|d| {
                let mut words = d.split_whitespace();
                (words.next() == Some(name)).then(|| words.collect())
            })
            .unwrap_or_default()
    }

    /// A paid plugin's panels arrive as source text and are loaded with `import()` of a `blob:`
    /// URL (`packages/shared/src/lib/pluginHost.ts`), after the backend has checked the license
    /// and the bundle hash. A module `import()` is governed by `script-src-elem`, so without
    /// `blob:` there every paid plugin fails with "Failed to fetch dynamically imported module".
    /// A `blob:` URL can only be minted by script already running in the app, so this lets
    /// nothing new in.
    #[test]
    fn paid_plugin_modules_can_be_imported_from_blob_urls() {
        let conf: serde_json::Value =
            serde_json::from_str(include_str!("../tauri.conf.json")).expect("tauri.conf.json parses");
        let csp = conf["app"]["security"]["csp"].as_str().expect("csp is set, not null");
        for name in ["script-src-elem", "script-src"] {
            assert!(directive(csp, name).contains(&"blob:"), "{name} must allow blob: modules: {csp}");
        }
        assert!(directive(csp, "script-src-attr").contains(&"'none'"), "{csp}");
    }
}

#[cfg(test)]
mod setup_readiness_tests {
    use super::{setup_ready, AppConfig};

    #[test]
    fn a_saved_folder_does_not_bypass_an_incomplete_first_run() {
        let cfg = AppConfig {
            mods_path: "/games/MX Bikes".into(),
            setup_complete: false,
            ..Default::default()
        };

        assert!(!setup_ready(Some(&cfg)));
    }

    #[test]
    fn setup_needs_both_the_final_choice_and_a_folder() {
        let mut cfg = AppConfig {
            setup_complete: true,
            ..Default::default()
        };
        assert!(!setup_ready(Some(&cfg)));

        cfg.mods_path = "/games/MX Bikes".into();
        assert!(setup_ready(Some(&cfg)));
        assert!(!setup_ready(None));
    }
}

#[tauri::command]
fn create_config(
    app: tauri::AppHandle,
    watcher: State<ModWatcher>,
    config: AppConfig,
) -> Result<bool, String> {
    let mut cfg = config::finalize(config);
    // Detection came up empty and the user didn't pick a folder, so there is nothing to
    // save. Say so instead of writing a config with no folder in it: the setup screen
    // only reappears when `modsPath` is blank, so a silent save would bounce the user
    // straight back to the same screen with no explanation of what went wrong.
    if cfg.mods_path.trim().is_empty() {
        return Err(format!(
            "Couldn't find your {} folder automatically — choose it manually.",
            cfg.game().display
        ));
    }
    // A valid game-user folder can exist before the game has created its children (or after
    // the player cleaned an old install). Make it immediately usable: the Library resolves
    // content through `mods_root`, while presets resolve profiles through `profiles_dir`.
    // Using those same abstractions also handles a relocated mods tree without creating an
    // accidental `mods/mods` directory.
    config::ensure_game_user_folders(&cfg).map_err(|e| format!("{e:#}"))?;
    // Setup only sends the folders, so carry over first-run state from any config
    // that's already there — rewriting it would replay the intro and the tour.
    match config::load(&app) {
        Ok(prev) => {
            cfg.setup_complete |= prev.setup_complete;
            cfg.welcome_seen |= prev.welcome_seen;
            cfg.tour_done |= prev.tour_done;
            cfg.get_started_done |= prev.get_started_done;
            cfg.seen_version = prev.seen_version;
        }
        // Nothing came before: this install is new, and nothing in the version someone
        // just installed is news to them. Stamping it here is what keeps the release
        // showcase to upgrades — a first run gets the intro and the tour instead.
        Err(_) => cfg.seen_version = app.package_info().version.to_string(),
    }
    config::save(&app, &cfg).map_err(|e| format!("{e:#}"))?;
    // Begin watching straight away so a fresh setup doesn't need a restart before
    // manual downloads reload the game.
    if cfg.watch_mods_reload {
        modwatch::start(&app, &watcher, &cfg.mods_path);
    }
    Ok(true)
}

/// Finish first-run setup only after the optional Game Integration decision has been made.
/// Folder detection has to save a config first because both integration choices update it;
/// keeping this as a separate final write prevents a restart between those steps from
/// silently bypassing consent.
#[tauri::command]
fn complete_setup(app: tauri::AppHandle) -> Result<(), String> {
    let mut cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
    cfg.setup_complete = true;
    config::save(&app, &cfg).map_err(|e| format!("{e:#}"))
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct NormalizedGameFolder {
    path: String,
    correction: Option<&'static str>,
}

/// Preview how a folder-picker choice will be stored without writing configuration yet.
/// Setup uses this to explain when `mods` or `profiles` was one level too deep.
#[tauri::command]
fn normalize_game_folder(path: String) -> NormalizedGameFolder {
    match config::normalize_selected_game_folder(&path) {
        Some((adopted, correction)) => NormalizedGameFolder {
            path: adopted.to_string_lossy().into_owned(),
            correction: Some(correction),
        },
        None => NormalizedGameFolder {
            path,
            correction: None,
        },
    }
}

/// Check a folder-picker choice against where the game keeps its user folder on this PC
/// (the Documents known folder, which OneDrive or Properties > Location may have moved to
/// another drive). An empty `path` just reports the expected folder. `game` defaults to the
/// active one; setup passes its pick because nothing is saved yet.
#[tauri::command]
fn inspect_game_folder(
    app: tauri::AppHandle,
    path: String,
    game: Option<game::Game>,
) -> config::GameFolderCheck {
    let profile = match game {
        Some(g) => g.profile(),
        None => config::load(&app).unwrap_or_default().game(),
    };
    config::inspect_game_folder(&path, profile)
}

/// Run an mxb-mods.com call; if Cloudflare refuses it, run it again from inside a real
/// browser and keep using that transport for the rest of the session.
///
/// This used to earn a `cf_clearance` in a WebView and replay the cookie through the HTTP
/// client. A tester's log showed why that can't work: the challenge cleared in about a
/// second, the cookie was sent correctly, and Cloudflare served the interstitial to reqwest
/// anyway — a clearance is bound to the TLS fingerprint that earned it. So instead of moving
/// the cookie to the request, we move the request to the browser. See [`mxb_fetch`].
///
/// Once, not a loop, and only from the HTTP client. A refusal the WebView itself got has
/// already been through everything the WebView can do — including showing the check to the
/// user — so running it through the WebView again would only repeat that. Only refusals a
/// browser could plausibly satisfy get the fallback; a 429 wants patience, not a browser.
async fn with_clearance<T, F, Fut>(_app: &tauri::AppHandle, what: &str, op: F) -> Result<T, String>
where
    F: Fn() -> Fut,
    Fut: std::future::Future<Output = anyhow::Result<T>>,
{
    let via_webview = mods::mxb::on_webview();
    let err = match op().await {
        Ok(value) => return Ok(value),
        Err(err) => err,
    };
    if via_webview {
        // `mxb_fetch` has already logged whether the check was shown, cleared, dismissed or
        // timed out; this is the request's own outcome.
        log::warn!("{what} failed through the WebView: {err:#}");
        return Err(format!("{err:#}"));
    }
    match err.downcast_ref::<mods::mxb::Blocked>() {
        Some(blocked) if blocked.clearable() => {
            log::info!(
                "{what} blocked by Cloudflare ({}) — retrying it from inside the WebView",
                blocked
                    .status
                    .map_or_else(|| "interstitial".to_string(), |s| s.to_string())
            );
        }
        // Not a Cloudflare challenge — a parse failure, a timeout, a 429.
        _ => {
            log::warn!("{what} failed (not a Cloudflare challenge, no WebView fallback): {err:#}");
            return Err(format!("{err:#}"));
        }
    }
    // Latches for the session: once this client's fingerprint has been refused on this
    // network, every later request would be refused the same way, so there is nothing to
    // gain from trying the HTTP client again first.
    mods::mxb::use_webview("the HTTP client was refused");
    match op().await {
        Ok(value) => {
            log::info!("{what} succeeded through the WebView");
            Ok(value)
        }
        // Report the browser's failure, not the original 403 — it is the one that says whether
        // the user dismissed the check, let it time out, or has no WebView at all.
        Err(e) => {
            log::warn!("{what} failed through the WebView too: {e:#}");
            Err(format!("{e:#}"))
        }
    }
}

/// Retry on a refused mod page: if this session stopped asking — the user closed the check,
/// or left it — ask again on the next request.
#[tauri::command]
fn mods_verify_reset() {
    mxb_fetch::reset();
}

#[tauri::command]
async fn search_mods(
    app: tauri::AppHandle,
    query: String,
    category_id: u32,
    page: u32,
    sort: ModSort,
) -> Result<Vec<ModSummary>, String> {
    with_clearance(&app, "search", || {
        WpModsSource.search(&query, category_id, page, sort)
    })
    .await
}

/// How big a mod's download is, from its host, before anything is downloaded. `None` when
/// the host will not say; the interface then shows no size at all.
#[tauri::command]
async fn probe_download_size(url: String, host: String) -> Option<u64> {
    mods::size_probe::probe(&url, &host).await
}

/// Community scores for the mods currently on screen, keyed by post id. Ids the site
/// wouldn't answer for are left out rather than erroring — the cards just show no stars.
#[tauri::command]
async fn get_mod_ratings(ids: Vec<u64>) -> std::collections::HashMap<u64, ModRating> {
    mods::mxb::ratings(&ids).await
}

#[tauri::command]
async fn get_mod_detail(app: tauri::AppHandle, slug: String) -> Result<ModDetail, String> {
    with_clearance(&app, "mod detail", || WpModsSource.detail(&slug)).await
}

// ───────────────────────────── mxbikes-shop catalog ─────────────────────────────
//
// Browsing only. Nothing here installs or buys — the frontend opens the product page in
// the user's own browser. See `mods::shop_catalog`.

/// Whether this build has a shop credential at all. False hides the Shop tab entirely,
/// which is what forks and credential-less CI builds get.
#[tauri::command]
fn shop_catalog_available() -> bool {
    mods::shop_catalog::available()
}

/// Cheap and synchronous — it reports on what's already loaded and never fetches, so the
/// UI can poll it without cost.
#[tauri::command]
fn shop_catalog_status(app: tauri::AppHandle) -> mods::shop_catalog::ShopStatus {
    mods::shop_catalog::status(&app)
}

#[tauri::command]
async fn shop_catalog_categories(
    app: tauri::AppHandle,
) -> Result<Vec<mods::shop_catalog::ShopCategory>, String> {
    mods::shop_catalog::categories(&app)
        .await
        .map_err(|e| format!("{e:#}"))
}

#[tauri::command]
async fn shop_catalog_search(
    app: tauri::AppHandle,
    query: String,
    category_id: Option<u64>,
    page: u32,
    sort: mods::shop_catalog::ShopSort,
    on_sale_only: bool,
) -> Result<mods::shop_catalog::ShopPage, String> {
    mods::shop_catalog::search(&app, &query, category_id, page, sort, on_sale_only)
        .await
        .map_err(|e| format!("{e:#}"))
}

#[tauri::command]
async fn shop_catalog_detail(
    app: tauri::AppHandle,
    id: u64,
) -> Result<mods::shop_catalog::ShopModDetail, String> {
    mods::shop_catalog::detail(&app, id)
        .await
        .map_err(|e| format!("{e:#}"))
}

/// Ignores the cache age and any `ETag` we hold — "Refresh" has to mean refresh, not
/// "ask politely and accept a 304".
#[tauri::command]
async fn shop_catalog_refresh(
    app: tauri::AppHandle,
) -> Result<mods::shop_catalog::ShopStatus, String> {
    mods::shop_catalog::force_refresh(&app)
        .await
        .map_err(|e| format!("{e:#}"))
}

#[tauri::command]
async fn get_installed_mods(
    app: tauri::AppHandle,
    subpath: String,
) -> Result<Vec<InstalledMod>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
        library::scan_mods(&cfg.mods_path, &subpath).map_err(|e| format!("{e:#}"))
    })
    .await
    .map_err(|e| format!("get_installed_mods task failed: {e}"))?
}

/// Rate-limit for the Library-scan trigger. Switching tabs fires a scan each time, and
/// walking the whole tree once per tab would be work nobody asked for.
const LEDGER_MIN_GAP: std::time::Duration = std::time::Duration::from_secs(30);

/// Whether enough time has passed since the last Library-triggered reconcile. Claims the slot
/// when it answers yes, so two scans racing only produce one pass.
fn ledger_due() -> bool {
    use std::sync::Mutex;
    static LAST: Mutex<Option<std::time::Instant>> = Mutex::new(None);
    let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
    let now = std::time::Instant::now();
    if last.is_some_and(|t| now.duration_since(t) < LEDGER_MIN_GAP) {
        return false;
    }
    *last = Some(now);
    true
}

#[tauri::command]
async fn scan_model_swaps(app: tauri::AppHandle) -> Result<Vec<modelswap::BikeModels>, String> {
    tauri::async_runtime::spawn_blocking(move || scan_model_swaps_blocking(app))
        .await
        .map_err(|e| format!("scan_model_swaps task failed: {e}"))?
}

fn scan_model_swaps_blocking(app: tauri::AppHandle) -> Result<Vec<modelswap::BikeModels>, String> {
    let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
    Ok(modelswap::scan_model_swaps(&cfg.mods_path))
}

/// Outcome of a Locker model/sound swap — mirrors `PresetApplyOutcome` so the UI can
/// report the same "refreshed live in-game" feedback the presets flow gives.
#[derive(serde::Serialize)]
struct SwapApplyOutcome {
    content_reload: ReloadOutcome,
    game_running: bool,
    live_refresh: gameproc::LiveRefresh,
    /// Model swaps only (`None` for sound). Nothing here makes the mesh appear live —
    /// `live_refresh` re-runs the *customization* loader (paints/gear, never the mesh)
    /// and the verb below is only a notice. See `frostmod::signal_refresh_model`.
    model_refresh: Option<frostmod::CommandOutcome>,
    /// Liveries the swap couldn't move into or out of `paints/`, because MX Bikes holds
    /// bike files open while it runs. Zero on every other path. See
    /// `modelswap::reconcile_paints`.
    paints_stuck: usize,
}

/// Outcome of switching ReShade preset.
///
/// Much thinner than [`SwapApplyOutcome`] because switching a preset touches nothing this app
/// owns: no content to reload, no loader to re-run. ReShade picks the file up itself, so the
/// only thing the UI can't work out on its own is whether a session is already running and
/// therefore whether the player sees it now or next launch.
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct ReshadeApplyOutcome {
    game_running: bool,
}

/// Re-run the game's look loader live if instant refresh is enabled, else report it off.
fn live_refresh(app: &tauri::AppHandle, enabled: bool) -> gameproc::LiveRefresh {
    if enabled {
        gameproc::refresh_look(frostmod_manage::installed_version(app).as_deref())
    } else {
        gameproc::LiveRefresh::Disabled
    }
}

/// Shortest gap between two unattended look refreshes.
///
/// Every refresh re-runs the game's loader through FrostMod, and the watcher that drives
/// them fires without anyone asking. A painter saving repeatedly, or a sync pull landing
/// half a grid's paints, would otherwise queue one call per event; this collapses that
/// burst into one. Sized to outlast a save the debounce didn't already fold together,
/// while still being imperceptible to someone waiting to see their paint.
const LIVE_LOOK_COOLDOWN: std::time::Duration = std::time::Duration::from_secs(2);

/// When the last unattended refresh went out. Not shared with the apply paths — a refresh
/// the player asked for by clicking is never worth withholding.
static LAST_LIVE_LOOK: std::sync::Mutex<Option<std::time::Instant>> = std::sync::Mutex::new(None);

/// Has the cooldown passed? Records the attempt when it has, so two callers racing here
/// produce one refresh.
fn live_look_cooldown_passed() -> bool {
    let now = std::time::Instant::now();
    let mut last = LAST_LIVE_LOOK.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(at) = *last {
        if now.duration_since(at) < LIVE_LOOK_COOLDOWN {
            return false;
        }
    }
    *last = Some(now);
    true
}

/// Can a look change reach the running game at all?
///
/// Only for a title with a known customization loader ([`game::Caps::instant_refresh`]),
/// fixed for the life of the process. FrostMod runs that loader from inside the game
/// (`refresh_paints`) on every platform it runs on, so this is no longer Windows-only.
/// Asked before watching as well as before firing, so a title that could never act on a save
/// doesn't hold OS watch handles waiting for one.
fn can_refresh_live_look() -> bool {
    game::active().caps.instant_refresh
}

/// Push a look that changed on disk into the running game.
///
/// The trigger nobody clicked: a `.pnt` rewritten under the player's feet, or paints pulled
/// from the control plane mid-session. Everything else about it is the apply paths' refresh
/// — the same loader call, gated on the same Instant refresh setting, because that setting
/// already means "put look changes into the live game" and this is another way one arrives.
///
/// Silent when there is nothing to do: no game, no setting, or a title whose loader we don't
/// have an offset for. Only a real attempt is logged, so the log answers "did it fire, and
/// what did the game say" — which is the question a first Windows run has to settle.
fn refresh_live_look(app: &tauri::AppHandle) {
    if !can_refresh_live_look() {
        return;
    }
    let cfg = config::load_or_detect(app).unwrap_or_default();
    if !cfg.instant_refresh || !gameproc::is_game_running() {
        return;
    }
    if !live_look_cooldown_passed() {
        log::debug!("[look] a refresh went out moments ago; folding this one into it");
        return;
    }
    log::info!(
        "[look] refreshing the live game: {:?}",
        gameproc::refresh_look(frostmod_manage::installed_version(app).as_deref())
    );
}

/// The `.pnt` files the game is wearing right now — the bike's own paint and font, and every
/// piece of gear on the rider.
///
/// Read through the same resolver an upload uses, so a paint packed in a `.pkz`, sitting
/// loose beside it, or living under the rider profile is found the same way here as
/// everywhere else. [`bundle::plan_detailed`] rather than `plan`, for the reason Manage
/// needs it too: `plan` collapses a gear paint into the model folder that contains it, and a
/// folder is not a file to watch. Only the *active* bike — the others aren't on screen, and
/// re-running the game's loader for a paint nobody can see is a thread started for nothing.
///
/// Empty whenever the look can't be read — no profile, no bike, an unreadable `profile.ini`.
/// That stops the watcher rather than failing anything; the next `profile.ini` write rebuilds
/// it.
fn worn_paints(cfg: &AppConfig) -> Vec<String> {
    let profiles_dir = cfg.profiles_dir();
    let Some(profile) = sync_profile(cfg) else {
        return Vec::new();
    };
    let Some(bike) = presets::active_bike(&profiles_dir, &profile) else {
        return Vec::new();
    };
    let Ok(loadout) = presets::read_loadout(&profiles_dir, &profile, &bike) else {
        return Vec::new();
    };
    let Ok(plan) = bundle::plan_detailed(cfg, &loadout, Some(&bike)) else {
        return Vec::new();
    };
    plan.assets
        .iter()
        .filter(|a| !a.is_dir && paintsync::is_paint(std::path::Path::new(&a.abs_path)))
        .map(|a| a.abs_path.clone())
        .collect()
}

/// Point the look watcher at whatever the rider is wearing now, replacing what it watched
/// before. Called from every path that can change the answer, and cheap enough to be: one
/// `profile.ini` parse and one library walk.
fn watch_worn_paints(app: &tauri::AppHandle) {
    if !can_refresh_live_look() {
        return;
    }
    let cfg = config::load_or_detect(app).unwrap_or_default();
    let paths = worn_paints(&cfg);
    let handle = app.clone();
    paintwatch::start_with(
        &app.state::<LookWatcher>().0,
        "look watcher",
        &paths,
        move |_changed| refresh_live_look(&handle),
    );
}

/// Tell FrostMod that `bike`'s model changed, so it can say so in-game. `None` when
/// instant refresh is off — the same switch that gates `live_refresh`, since both
/// reach into the running game.
///
/// It does not make the model appear: FrostMod v0.9.11 removed the live re-apply (it
/// crashed the game), so the player still switches bike category away and back — that
/// is what re-reads the model; reselecting the same bike does not. All this buys is
/// the in-game notice.
///
/// The tag our installer recorded decides whether the command goes out at all. It used
/// to be sent unconditionally and only the *wording* adjusted afterwards, because the
/// worst an old FrostMod did was log an unknown verb and drop it. That is no longer the
/// worst: FrostMod v0.9.9 acts on the verb by replaying a bike-apply call it captured
/// earlier, which corrupts the game's bike state and crashes it to desktop at the next
/// bike the player picks by hand. So the check moved *before* the send — nothing is
/// written to the command file and no event is pulsed for a build we don't trust.
/// See `frostmod::MODEL_REFRESH_MIN_VERSION`.
fn model_refresh_cmd(
    app: &tauri::AppHandle,
    enabled: bool,
    bike: &str,
) -> Option<frostmod::CommandOutcome> {
    if !enabled {
        return None;
    }
    let tag = frostmod_manage::installed_version(app);
    if !frostmod::model_refresh_is_safe(tag.as_deref()) {
        return Some(frostmod::CommandOutcome::Withheld);
    }
    Some(frostmod::signal_refresh_model(bike))
}

/// The bike folders a model set could be moved to.
#[tauri::command]
async fn bike_folders(app: tauri::AppHandle) -> Result<Vec<String>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
        Ok(modelswap::bike_folders(&cfg.mods_path))
    })
    .await
    .map_err(|e| format!("bike_folders task failed: {e}"))?
}

/// The liveries a model owns outright — what a move offers to take with it.
#[tauri::command]
async fn model_swap_liveries(
    app: tauri::AppHandle,
    bike: String,
    variant: String,
) -> Result<Vec<String>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
        Ok(modelswap::liveries_owned_by(
            &cfg.mods_path,
            &bike,
            &variant,
        ))
    })
    .await
    .map_err(|e| format!("model_swap_liveries task failed: {e}"))?
}

#[tauri::command]
async fn move_model_swap(
    app: tauri::AppHandle,
    bike: String,
    variant: String,
    to_bike: String,
    carry: Vec<String>,
) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
        modelswap::move_model_swap(&cfg.mods_path, &bike, &variant, &to_bike, &carry)
            .map_err(|e| format!("{e:#}"))
    })
    .await
    .map_err(|e| format!("move_model_swap task failed: {e}"))?
}

#[tauri::command]
async fn delete_model_swap(
    app: tauri::AppHandle,
    bike: String,
    variant: String,
) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
        modelswap::delete_model_swap(&cfg.mods_path, &bike, &variant, trashbin::move_to_trash)
            .map(|_| ())
            .map_err(|e| format!("{e:#}"))
    })
    .await
    .map_err(|e| format!("delete_model_swap task failed: {e}"))?
}

#[tauri::command]
async fn apply_model_swap(
    app: tauri::AppHandle,
    bike: String,
    target: String,
) -> Result<SwapApplyOutcome, String> {
    tauri::async_runtime::spawn_blocking(move || apply_model_swap_blocking(app, bike, target))
        .await
        .map_err(|e| format!("apply_model_swap task failed: {e}"))?
}

fn apply_model_swap_blocking(
    app: tauri::AppHandle,
    bike: String,
    target: String,
) -> Result<SwapApplyOutcome, String> {
    let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
    let prev = modelswap::current_active(&cfg.mods_path, &bike);
    let paints_stuck = modelswap::apply_model_swap_reporting(&cfg.mods_path, &bike, &target)
        .map_err(|e| format!("{e:#}"))?;
    // Make a bound sound travel with the model (case 2); independent sounds are left
    // untouched (case 1). Best-effort — the model swap itself already succeeded.
    if let Err(e) = soundmods::reconcile_after_model_swap(&cfg.mods_path, &bike, &prev, &target) {
        eprintln!("sound reconcile after model swap failed: {e:#}");
    }
    let content_reload = frostmod::signal_reload();
    // Tell FrostMod the model changed so it prompts the player in-game. Gated on the same
    // instant-refresh setting as the look refresh — both poke the live game.
    let model_refresh = model_refresh_cmd(&app, cfg.instant_refresh, &bike);
    // A different model can resolve a slot to a different file, so the look watcher has to
    // follow the swap — nothing writes `profile.ini` here for it to notice on its own.
    watch_worn_paints(&app);
    Ok(SwapApplyOutcome {
        content_reload,
        game_running: gameproc::is_game_running(),
        live_refresh: live_refresh(&app, cfg.instant_refresh),
        model_refresh,
        paints_stuck,
    })
}

/// Every livery the bike has, wherever it currently sits — the loose `paints/` folder and
/// the shelf both — so the assignment picker lists a livery it has already shelved.
///
/// Reconciles first, which is what adopts liveries stranded inside a model-swap folder: a
/// livery the picker can't see is one nobody can assign, and adoption is the only thing
/// that moves them somewhere the picker looks. Deliberately here and not in `scan_*` —
/// this is a single bike the user has just opened the picker for, where a scan runs over
/// the whole tree on every refresh and has no business moving files.
#[tauri::command]
async fn list_bike_liveries(app: tauri::AppHandle, bike: String) -> Result<Vec<String>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
        modelswap::reconcile_paints(&cfg.mods_path, &bike);
        Ok(modelswap::bike_liveries(&cfg.mods_path, &bike))
    })
    .await
    .map_err(|e| format!("list_bike_liveries task failed: {e}"))?
}

/// Set which liveries a model swap owns, then move the folder to match.
#[tauri::command]
async fn set_model_paints(
    app: tauri::AppHandle,
    bike: String,
    model: String,
    paints: Vec<String>,
) -> Result<SwapApplyOutcome, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
        let paints_stuck = modelswap::set_model_paints(&cfg.mods_path, &bike, &model, &paints)
            .map_err(|e| format!("{e:#}"))?;
        // Liveries moved in or out of `paints/`, which is exactly what the customization
        // loader reads — same refresh the Locker's swaps ask for.
        let content_reload = frostmod::signal_reload();
        watch_worn_paints(&app);
        Ok(SwapApplyOutcome {
            content_reload,
            game_running: gameproc::is_game_running(),
            live_refresh: live_refresh(&app, cfg.instant_refresh),
            model_refresh: None, // the mesh didn't change, only which liveries sit beside it
            paints_stuck,
        })
    })
    .await
    .map_err(|e| format!("set_model_paints task failed: {e}"))?
}

#[tauri::command]
async fn scan_sound_swaps(app: tauri::AppHandle) -> Result<Vec<soundmods::BikeSounds>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
        Ok(soundmods::scan_sound_swaps(&cfg.mods_path))
    })
    .await
    .map_err(|e| format!("scan_sound_swaps task failed: {e}"))?
}

#[tauri::command]
async fn apply_sound_swap(
    app: tauri::AppHandle,
    bike: String,
    target: String,
) -> Result<SwapApplyOutcome, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
        soundmods::apply_sound_swap(&cfg.mods_path, &bike, &target)
            .map_err(|e| format!("{e:#}"))?;
        let content_reload = frostmod::signal_reload();
        Ok(SwapApplyOutcome {
            content_reload,
            game_running: gameproc::is_game_running(),
            live_refresh: live_refresh(&app, cfg.instant_refresh),
            model_refresh: None, // a sound swap doesn't touch the model
            paints_stuck: 0,     // nor the liveries
        })
    })
    .await
    .map_err(|e| format!("apply_sound_swap task failed: {e}"))?
}

/// The ReShade card's whole state, read fresh from the folder ReShade lives in — see
/// [`reshade`].
#[tauri::command]
async fn reshade_status(app: tauri::AppHandle) -> Result<reshade::Status, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
        let mut status = reshade::status(&cfg.reshade_dir());
        // Only this side knows where that folder came from, and the card has to say so
        // before it offers to hand the folder back to the game's install dir.
        status.custom = !cfg.reshade_path.trim().is_empty();
        Ok(status)
    })
    .await
    .map_err(|e| format!("reshade_status task failed: {e}"))?
}

/// Point the ReShade card at a folder of the player's choosing. An empty string clears the
/// override, back to the game's install dir.
///
/// The pick is taken as given rather than validated: a folder with no ReShade in it is a
/// perfectly ordinary thing to land on mid-setup, and `reshade_status` says so plainly on
/// the very next read. Refusing it would leave the player with a dialog and no way to see
/// what the app thinks is wrong.
#[tauri::command]
fn set_reshade_path(app: tauri::AppHandle, path: String) -> Result<(), String> {
    let mut cfg = config::load(&app).unwrap_or_default();
    cfg.reshade_path = path;
    config::save(&app, &cfg).map_err(|e| format!("{e:#}"))
}

#[tauri::command]
async fn apply_reshade_preset(
    app: tauri::AppHandle,
    name: String,
) -> Result<ReshadeApplyOutcome, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
        reshade::apply(&cfg.reshade_dir(), &name).map_err(|e| format!("{e:#}"))?;
        // Unlike a content swap there is nothing to signal: ReShade owns its own config and
        // FrostMod has no part in it. All the UI needs is whether the player will see this
        // now or on the next launch.
        Ok(ReshadeApplyOutcome {
            game_running: gameproc::is_game_running(),
        })
    })
    .await
    .map_err(|e| format!("apply_reshade_preset task failed: {e}"))?
}

#[tauri::command]
async fn delete_reshade_preset(app: tauri::AppHandle, name: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
        reshade::delete(&cfg.reshade_dir(), &name).map_err(|e| format!("{e:#}"))
    })
    .await
    .map_err(|e| format!("delete_reshade_preset task failed: {e}"))?
}

/// The ReShade and tyre health checks — see [`health`]. Read by the Home screen's
/// notices; the same report goes into the log export's summary.
#[tauri::command]
async fn health_check(app: tauri::AppHandle) -> Result<health::Report, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let cfg = config::load(&app).unwrap_or_default();
        Ok(health::check(&cfg))
    })
    .await
    .map_err(|e| format!("health_check task failed: {e}"))?
}


/// Turn ReShade off (rename `opengl32.dll` aside) or back on. Refused while the game runs.
#[tauri::command]
async fn set_reshade_enabled(
    app: tauri::AppHandle,
    enabled: bool,
) -> Result<reshade::Health, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
        let out = reshade::set_enabled(&cfg.reshade_dir(), enabled, gameproc::is_game_running())
            .map_err(|e| format!("{e:#}"))?;
        log::info!("[reshade] turned {} by the player", if enabled { "on" } else { "off" });
        Ok(out)
    })
    .await
    .map_err(|e| format!("set_reshade_enabled task failed: {e}"))?
}

/// MX Bikes' own high-res screenshots (F10) land in `hrsshots/`, beside `profiles/` in the
/// game's user folder.
fn hires_dir(cfg: &config::AppConfig) -> Option<std::path::PathBuf> {
    cfg.profiles_dir().parent().map(|p| p.join("hrsshots"))
}

/// [`reshade_pack::status`] plus the F10-shot folder, which only the config knows.
fn graphics_status(cfg: &config::AppConfig) -> reshade_pack::Status {
    let mut s = reshade_pack::status(&cfg.reshade_dir(), cfg.game().exe);
    if let Some(d) = hires_dir(cfg) {
        s.hires_pending = reshade_pack::hires_shots(&d).len() as u32;
        s.hires_folder = d.to_string_lossy().into_owned();
    }
    s
}

/// The Graphics preset setting (Off / MXB Clean / MXB Photo) — see [`reshade_pack`].
#[tauri::command]
async fn graphics_preset_status(app: tauri::AppHandle) -> Result<reshade_pack::Status, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
        Ok(graphics_status(&cfg))
    })
    .await
    .map_err(|e| format!("graphics_preset_status task failed: {e}"))?
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct GraphicsPresetOutcome {
    status: reshade_pack::Status,
    /// The player's own ReShade (or another `opengl32.dll`) is in the way. Nothing was
    /// changed; ask, then call again with `replaceExisting`.
    needs_confirm: Option<reshade_pack::Existing>,
    game_running: bool,
}

/// Switch the Graphics preset. Off restores whatever the player had before; Clean or Photo
/// from Off downloads ReShade from reshade.me and the effects from their repositories, each
/// checksum-pinned, and installs them. Clean ↔ Photo only rewrites `PresetPath`.
#[tauri::command]
async fn set_graphics_preset(
    app: tauri::AppHandle,
    preset: String,
    replace_existing: bool,
) -> Result<GraphicsPresetOutcome, String> {
    use reshade_pack::{Choice, Outcome};
    let choice = Choice::parse(&preset).ok_or_else(|| format!("unknown preset {preset:?}"))?;
    let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
    let dir = cfg.reshade_dir();
    let exe = cfg.game().exe;

    let before = reshade_pack::status(&dir, exe);
    // Installing or removing swaps the DLL the running game holds open; switching between
    // our two presets is only a config edit ReShade picks up itself.
    let swaps_dll = before.installed == (choice == Choice::Off);
    if swaps_dll && gameproc::is_game_running() {
        return Err("Close the game first — it has the graphics files open.".into());
    }

    let run = {
        let dir = dir.clone();
        move |payload: Option<reshade_pack::Payload>| {
            let dir = dir.clone();
            async move {
                tauri::async_runtime::spawn_blocking(move || {
                    reshade_pack::set(&dir, exe, choice, replace_existing, payload.as_ref())
                        .map_err(|e| format!("{e:#}"))
                })
                .await
                .map_err(|e| format!("set_graphics_preset task failed: {e}"))?
            }
        }
    };

    let mut outcome = run(None).await?;
    if outcome == Outcome::NeedsPayload {
        let client = install::build_download_client().map_err(|e| format!("{e:#}"))?;
        let payload = reshade_pack::fetch(&client)
            .await
            .map_err(|e| format!("Couldn't download ReShade: {e:#}"))?;
        outcome = run(Some(payload)).await?;
    }
    let needs_confirm = match outcome {
        Outcome::NeedsConfirm(e) => Some(e),
        _ => {
            log::info!("[reshade] graphics preset set to {preset}");
            None
        }
    };
    Ok(GraphicsPresetOutcome {
        status: graphics_status(&cfg),
        needs_confirm,
        game_running: gameproc::is_game_running(),
    })
}

/// Open the folder ReShade saves photo-mode shots into (`hires: false`) or MX Bikes' own F10
/// folder (`hires: true`). Neither exists before the first shot, so it is made here when the
/// player asks for it first.
#[tauri::command]
async fn open_photo_folder(app: tauri::AppHandle, hires: bool) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
        let dir = if hires {
            hires_dir(&cfg)
        } else {
            reshade_pack::photos_dir(&cfg.reshade_dir(), cfg.game().exe)
        }
        .ok_or_else(|| "the game folder isn't set".to_string())?;
        std::fs::create_dir_all(&dir).map_err(|e| format!("{e:#}"))?;
        library::open_folder(&dir.to_string_lossy()).map_err(|e| format!("{e:#}"))
    })
    .await
    .map_err(|e| format!("open_photo_folder task failed: {e}"))?
}

/// Write a PNG beside every F10 TGA in `hrsshots/` that has none. The TGAs stay.
#[tauri::command]
async fn convert_hires_shots(app: tauri::AppHandle) -> Result<reshade_pack::HiresConverted, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
        let dir = hires_dir(&cfg).ok_or_else(|| "the game's user folder isn't known".to_string())?;
        let out = reshade_pack::convert_hires_shots(&dir);
        log::info!("[reshade] F10 shots: {} converted, {} failed", out.converted, out.failed.len());
        Ok(out)
    })
    .await
    .map_err(|e| format!("convert_hires_shots task failed: {e}"))?
}

/// Move empty folders out of `mods/tyres` (they crash the bike list). Re-scans on the
/// backend, so the UI never passes a path. Returns where each folder went.
#[tauri::command]
async fn move_empty_tyre_folders(app: tauri::AppHandle) -> Result<Vec<String>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
        let moved = tyres::move_empty_for(&cfg, gameproc::is_game_running())
            .map_err(|e| format!("{e:#}"))?;
        let moved: Vec<String> = moved.iter().map(|p| p.display().to_string()).collect();
        log::info!("[tyres] moved empty tyre folders: {}", moved.join(", "));
        Ok(moved)
    })
    .await
    .map_err(|e| format!("move_empty_tyre_folders task failed: {e}"))?
}
#[tauri::command]
async fn bind_sound(
    app: tauri::AppHandle,
    bike: String,
    model: String,
    sound: String,
) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
        soundmods::bind_sound(&cfg.mods_path, &bike, &model, &sound).map_err(|e| format!("{e:#}"))
    })
    .await
    .map_err(|e| format!("bind_sound task failed: {e}"))?
}

#[tauri::command]
async fn unbind_sound(app: tauri::AppHandle, bike: String, model: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
        soundmods::unbind_sound(&cfg.mods_path, &bike, &model).map_err(|e| format!("{e:#}"))
    })
    .await
    .map_err(|e| format!("unbind_sound task failed: {e}"))?
}

#[tauri::command]
async fn detect_loose_swaps(
    app: tauri::AppHandle,
) -> Result<Vec<modelswap::LooseSwapBike>, String> {
    tauri::async_runtime::spawn_blocking(move || detect_loose_swaps_blocking(app))
        .await
        .map_err(|e| format!("detect_loose_swaps task failed: {e}"))?
}

fn detect_loose_swaps_blocking(
    app: tauri::AppHandle,
) -> Result<Vec<modelswap::LooseSwapBike>, String> {
    let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
    Ok(modelswap::detect_loose_swaps(&cfg.mods_path))
}

#[tauri::command]
async fn register_loose_swaps(
    app: tauri::AppHandle,
    move_files: bool,
) -> Result<modelswap::RegisterReport, String> {
    tauri::async_runtime::spawn_blocking(move || register_loose_swaps_blocking(app, move_files))
        .await
        .map_err(|e| format!("register_loose_swaps task failed: {e}"))?
}

fn register_loose_swaps_blocking(
    app: tauri::AppHandle,
    move_files: bool,
) -> Result<modelswap::RegisterReport, String> {
    let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
    modelswap::register_loose_swaps(&cfg.mods_path, move_files).map_err(|e| format!("{e:#}"))
}

#[tauri::command]
async fn detect_orphaned_setup(
    app: tauri::AppHandle,
) -> Result<Vec<modelswap::OrphanedSetup>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
        Ok(modelswap::detect_orphaned_setup(&cfg.mods_path))
    })
    .await
    .map_err(|e| format!("detect_orphaned_setup task failed: {e}"))?
}

#[tauri::command]
async fn repair_orphaned_setup(app: tauri::AppHandle, bike: String) -> Result<usize, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
        modelswap::repair_orphaned_setup(&cfg.mods_path, &bike).map_err(|e| format!("{e:#}"))
    })
    .await
    .map_err(|e| format!("repair_orphaned_setup task failed: {e}"))?
}

/// The troubleshooting switch: every bike back on the model the game ships with. Refused
/// while the game runs — it holds the bike files open, and half a revert is worse than none.
#[tauri::command]
async fn disable_all_model_swaps(
    app: tauri::AppHandle,
) -> Result<modelswap::DisableReport, String> {
    tauri::async_runtime::spawn_blocking(move || {
        if gameproc::is_game_running() {
            return Err("Close MX Bikes first — it holds the bike files open.".to_string());
        }
        let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
        let report = modelswap::disable_all_model_swaps(&cfg.mods_path);
        usage::track("modelswap.disable_all");
        Ok(report)
    })
    .await
    .map_err(|e| format!("disable_all_model_swaps task failed: {e}"))?
}

// ── Paint studio ────────────────────────────────────────────────────────────────────
//
// A `.pnt` is a packed container no image editor can write, so a livery drawn in GIMP has
// always needed somebody else's converter before the game would load it. These commands are
// both halves of that: images in (`paint_studio_save`), sheets out as editable TGA
// templates (`paint_studio_extract`), and the texture names a destination expects
// (`paint_studio_hints`) so a new paint binds to the same parts as the ones already there.

/// Download a mod and install it.
///
/// Answers `null` for the ordinary case — one mod, downloaded and placed. A download that
/// turns out to be a *pack* (several mods in one self-describing tree, like the OEM bike
/// pack's 54 bikes and its tyre set) answers with a plan instead, and nothing has been
/// written yet: the caller puts it up for review and commits it through `commit_drop`,
/// exactly as it would a dropped file. Until then the plan owns the staged bytes, and
/// `cancel_drop` is what frees them.
#[tauri::command]
async fn add_to_library(
    app: tauri::AppHandle,
    slug: String,
    url: String,
    host: String,
    subpath: String,
    dest_folder: String,
    password: Option<String>,
) -> Result<Option<dropzone::DropPlan>, String> {
    let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
    let _cancel = cancel::begin(&slug);
    let placed = install::add_to_library(
        &app,
        &cfg,
        &slug,
        &url,
        &host,
        &subpath,
        &dest_folder,
        password.as_deref(),
    )
        .await
        .map(install::Placed::review)
        .map_err(|e| format!("{e:#}"))?;
    usage::track("mod.install");
    Ok(placed)
}

/// Stop the install running under `slug`. `false` when nothing is running under it — the
/// frontend drops queued items itself and only reaches for this on the one in flight.
///
/// Only the transfer is interruptible: once the bytes are down and extraction has started
/// there is nothing safe to stop, so the flag is polled by the download loops alone.
#[tauri::command]
fn cancel_install(slug: String) -> bool {
    cancel::request(&slug)
}

#[tauri::command]
async fn import_file(
    app: tauri::AppHandle,
    path: String,
    subpath: String,
    dest_folder: String,
) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
        install::import_file(&app, &cfg, &path, &subpath, &dest_folder)
            .map_err(|e| format!("{e:#}"))
    })
    .await
    .map_err(|e| format!("import_file task failed: {e}"))?
}

/// Stage and classify dropped paths. Reads only — nothing is installed until `commit_drop`.
#[tauri::command]
async fn plan_drop(
    app: tauri::AppHandle,
    paths: Vec<String>,
) -> Result<dropzone::DropPlan, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
        dropzone::plan(&cfg.mods_path, &paths).map_err(|e| format!("{e:#}"))
    })
    .await
    .map_err(|e| format!("plan_drop task failed: {e}"))?
}

/// Re-cost one row after the user picked a different destination.
#[tauri::command]
async fn repreview_drop(
    app: tauri::AppHandle,
    plan_id: String,
    item_id: String,
    subpath: String,
    dest_folder: String,
) -> Result<DropPreview, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
        let (file_count, bytes, collisions) =
            dropzone::repreview(&cfg.mods_path, &plan_id, &item_id, &subpath, &dest_folder)
                .map_err(|e| format!("{e:#}"))?;
        Ok(DropPreview {
            file_count,
            bytes,
            collisions,
        })
    })
    .await
    .map_err(|e| format!("repreview_drop task failed: {e}"))?
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct DropPreview {
    file_count: usize,
    bytes: u64,
    collisions: Vec<String>,
}

/// Install the reviewed rows.
#[tauri::command]
async fn commit_drop(
    app: tauri::AppHandle,
    plan_id: String,
    items: Vec<dropzone::CommitItem>,
) -> Result<dropzone::CommitOutcome, String> {
    tauri::async_runtime::spawn_blocking(move || commit_plan(&app, &plan_id, &items))
        .await
        .map_err(|e| format!("commit_drop task failed: {e}"))?
}

/// Place a staged plan and do everything that has to follow it.
///
/// Shared by the review sheet's `commit_drop` and the shop's one-click install, so the
/// bookkeeping after a commit can't drift between them — a plan committed but never released
/// leaks its staging directory for the life of the process.
fn commit_plan(
    app: &tauri::AppHandle,
    plan_id: &str,
    items: &[dropzone::CommitItem],
) -> Result<dropzone::CommitOutcome, String> {
    let cfg = config::load(app).map_err(|e| format!("{e:#}"))?;
    let outcome = dropzone::commit(&cfg.mods_path, plan_id, items).map_err(|e| format!("{e:#}"))?;

    // Record which bikes gained a sound set, so the Library can tell them from stock.
    let ok: Vec<String> = outcome.installed.iter().map(|i| i.id.clone()).collect();
    let bikes = dropzone::sound_bikes(plan_id, &ok);
    if !bikes.is_empty() {
        if let Ok(dir) = app.path().profile_local_data_dir() {
            let _ = soundmods::record(&dir, &bikes, "drop");
        }
    }

    dropzone::cancel(plan_id);

    // One signal for the whole drop: `notify_frostmod` also emits `frostmod-reload`,
    // which every library scanner listens to — firing it per item would re-run them all
    // N times for a single user action.
    if !outcome.installed.is_empty() {
        usage::track("drop.import");
        install::notify_frostmod(app, "drop");
    }
    Ok(outcome)
}

/// Discard a plan the user dismissed, deleting anything staged for it.
#[tauri::command]
async fn cancel_drop(plan_id: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || dropzone::cancel(&plan_id))
        .await
        .map_err(|e| format!("cancel_drop task failed: {e}"))
}

#[tauri::command]
async fn move_mod(
    app: tauri::AppHandle,
    from_path: String,
    to_folder: String,
    subpath: String,
) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
        library::move_mod(&cfg.mods_path, &from_path, &to_folder, &subpath)
            .map_err(|e| format!("{e:#}"))
    })
    .await
    .map_err(|e| format!("move_mod task failed: {e}"))?
}

#[tauri::command]
async fn uninstall_mod(
    app: tauri::AppHandle,
    from_path: String,
    subpath: String,
) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
        let landed = trashbin::uninstall_mod(&cfg.mods_path, &from_path, &subpath)
            .map_err(|e| format!("{e:#}"))?;
        // Remember where the Trash put it, while we still know: that is what makes the
        // ledger row able to offer Restore rather than only a name to go hunting with.
        ledger_note_trashed(&app, &cfg, &from_path, landed);
        Ok(())
    })
    .await
    .map_err(|e| format!("uninstall_mod task failed: {e}"))?
}

/// Put a line from the webview into the app's own log file.
///
/// `tauri_plugin_log` writes what Rust logs; nothing the frontend prints to its console
/// reaches the file a player sends us. Facts only the webview knows — which GPU its WebGL
/// context landed on, say — would otherwise be invisible in exactly the report that needs
/// them.
#[tauri::command]
fn log_client(level: String, message: String) {
    mxb_core::clientlog::record(&level, &message);
}

/// Where MXB App's own logs are, where the game's are, and what's currently in each.
///
/// Read fresh on every call rather than cached: the whole reason someone opens this is
/// that something just went wrong, and a stale "no logs found" would send them looking in
/// the wrong place.
#[tauri::command]
fn logs_info(app: tauri::AppHandle) -> logs::LogsInfo {
    let cfg = config::load(&app).unwrap_or_default();
    logs::info(
        &app_log_dir(&app),
        &frostmod_manage::frostmod_dir(&app),
        &secure_launch::secure_dir(&app).unwrap_or_default(),
        &cfg,
    )
}

/// Open the folder one of the log sets lives in, newest file selected where the OS can do
/// that. `which` is `"app"`, `"frostmod"` or `"game"`.
#[tauri::command]
fn open_logs_folder(app: tauri::AppHandle, which: String) -> Result<(), String> {
    let info = logs_info(app);
    let group = match which.as_str() {
        "game" => &info.game,
        "frostmod" => &info.frostmod,
        _ => &info.app,
    };
    logs::open_location(group).map_err(|e| format!("{e:#}"))
}

/// Zip every set of logs to `dest` — a path the user just picked in a save dialog.
///
/// Blocking work (reads the whole of every log), so it goes off the UI thread: an app log
/// that has been growing for a month would otherwise freeze Settings while it's read.
#[tauri::command]
async fn export_logs(app: tauri::AppHandle, dest: String) -> Result<logs::ExportResult, String> {
    let version = app.package_info().version.to_string();
    let log_dir = app_log_dir(&app);
    let frostmod_dir = frostmod_manage::frostmod_dir(&app);
    let frostmod_version = frostmod_manage::installed_version(&app);
    let secure_dir = secure_launch::secure_dir(&app).unwrap_or_default();
    tauri::async_runtime::spawn_blocking(move || {
        let cfg = config::load(&app).unwrap_or_default();
        let info = logs::info(&log_dir, &frostmod_dir, &secure_dir, &cfg);
        let health = health::check(&cfg).summary_lines();
        let summary =
            logs::summary(&version, frostmod_version.as_deref(), &cfg, &info, &health);
        logs::export(std::path::Path::new(&dest), &info, &summary).map_err(|e| format!("{e:#}"))
    })
    .await
    .map_err(|e| format!("export_logs task failed: {e}"))?
}

/// Zip every set of logs and upload it, handing back the direct link.
///
/// The same archive `export_logs` writes to disk, taken one step further: what a bug
/// report needs is a link, and asking a player to find a save dialog, then a file, then an
/// upload box is where "send me your logs" usually stalls. The upload is the one the
/// Library's file share uses, so the ceiling and the slicing are already understood.
#[tauri::command]
async fn share_logs(app: tauri::AppHandle) -> Result<logs::ShareResult, String> {
    let version = app.package_info().version.to_string();
    let log_dir = app_log_dir(&app);
    let frostmod_dir = frostmod_manage::frostmod_dir(&app);
    let cfg = config::load(&app).unwrap_or_default();
    let secure_dir = secure_launch::secure_dir(&app).unwrap_or_default();
    let info = logs::info(&log_dir, &frostmod_dir, &secure_dir, &cfg);
    // Walks the mods tree's metadata, so off the async runtime like the export's own work.
    let health = {
        let cfg = cfg.clone();
        tauri::async_runtime::spawn_blocking(move || health::check(&cfg).summary_lines())
            .await
            .unwrap_or_default()
    };
    let summary = logs::summary(
        &version,
        frostmod_manage::installed_version(&app).as_deref(),
        &cfg,
        &info,
        &health,
    );
    logs::share(&app, &info, &summary)
        .await
        .map_err(|e| format!("{e:#}"))
}

/// FrostServer in a dedicated-server folder on this PC: what is there, the newest release,
/// and the running server's protection report.
#[tauri::command]
async fn frostserver_local_status(app: tauri::AppHandle, folder: String) -> frostserver_local::Status {
    let game = config::load_or_detect(&app).map(|c| std::path::PathBuf::from(c.install_dir()));
    frostserver_local::status(std::path::Path::new(&folder), game.as_deref()).await
}

/// Install or update FrostServer in that folder (never the player's own game folder).
#[tauri::command]
async fn frostserver_local_install(app: tauri::AppHandle, folder: String) -> Result<String, String> {
    let game = config::load_or_detect(&app).map(|c| std::path::PathBuf::from(c.install_dir()));
    frostserver_local::install(std::path::Path::new(&folder), game.as_deref()).await
}

/// What FrostMod's crash guards caught on this PC, newest first, with the table of known
/// crashes. Empty `caught` where FrostMod has never caught anything (or does not run).
#[tauri::command]
fn protection_report(app: tauri::AppHandle) -> protection::Report {
    protection::report(&frostmod_manage::frostmod_dir(&app))
}

/// Whether the last session ended by crashing, and a dump is sitting here unasked about.
///
/// The small JSON report has already gone on its own (see [`crate::crashreports`]); this is
/// only about the minidump, which is megabytes of the game's memory and never leaves the
/// machine without a press. Answers the number waiting, which the banner turns into one
/// sentence, and `0` on every platform where FrostMod does not run.
#[tauri::command]
fn crash_dumps_waiting(app: tauri::AppHandle) -> usize {
    crashreports::dumps_waiting(&frostmod_manage::frostmod_dir(&app)).len()
}

/// Record that the player has been asked. Called whether they send or dismiss.
#[tauri::command]
fn crash_dumps_offered(app: tauri::AppHandle) {
    crashreports::mark_dumps_offered(&frostmod_manage::frostmod_dir(&app));
}

/// Small crash reports waiting on disk; reading the count never sends them.
#[tauri::command]
fn pending_crash_reports(app: tauri::AppHandle) -> usize {
    crashreports::pending(&frostmod_manage::frostmod_dir(&app)).len()
}

#[tauri::command]
fn trainer_repair_status(app: tauri::AppHandle) -> trainerfix::Status {
    let cfg = config::load_or_detect(&app).unwrap_or_default();
    trainerfix::status(&cfg)
}

#[tauri::command]
fn trainer_repair_now(app: tauri::AppHandle) -> Result<trainerfix::Status, String> {
    if gameproc::is_game_running() {
        return Err("Close the game before repairing trainer files.".into());
    }
    let cfg = config::load_or_detect(&app).unwrap_or_default();
    Ok(trainerfix::repair_and_report(&app, &cfg))
}

/// Send pending crash reports once because the player pressed the button, even when the
/// standing diagnostics preference is off.
#[tauri::command]
async fn send_crash_reports_now(app: tauri::AppHandle) -> usize {
    if mxb_core::account::ensure_token(&app).await.is_err() {
        return 0;
    }
    let cfg = config::load_or_detect(&app).unwrap_or_default();
    let dir = frostmod_manage::frostmod_dir(&app);
    let version = app.package_info().version.to_string();
    let exe = std::path::PathBuf::from(cfg.install_dir()).join(cfg.game().exe);
    let build = paintsync::sha256_file(&exe).unwrap_or_default();
    crashreports::flush_now(&version, &cfg, &dir, &build).await
}

/// Where `tauri_plugin_log`'s `LogDir` target writes. Empty when the path can't be
/// resolved at all, which [`logs::info`] reports as a folder that isn't there — the same
/// as any other missing folder, rather than a special failure mode of its own.
fn app_log_dir(app: &tauri::AppHandle) -> std::path::PathBuf {
    app.path().profile_log_dir().unwrap_or_default()
}

/// Save the game's install folder. Only a folder holding the executable is accepted — the
/// Documents side (`…\PiBoSo`, `…\PiBoSo\MX Bikes`) is refused with a message saying which
/// folder is wanted — and a pick of the Steam library above it is taken down to the game's
/// folder. Blank clears it. Answers the folder actually saved.
///
/// This is where `Documents\PiBoSo` got in as an "install folder": setup and Settings saved
/// whatever was picked, and FrostMod then went into a `plugins` folder the game never reads.
#[tauri::command]
fn set_game_path(app: tauri::AppHandle, path: String) -> Result<String, String> {
    let mut cfg = config::load(&app).unwrap_or_default();
    let old = cfg.game_path.trim().to_string();
    let path = if path.trim().is_empty() {
        String::new()
    } else {
        let side = gamefolders::user_side_folders(&cfg, &docsdir::candidates());
        gamefolders::check_install_pick(&path, cfg.game(), &side)?
            .to_string_lossy()
            .into_owned()
    };
    cfg.game_path = path.clone();
    config::save(&app, &cfg).map_err(|e| format!("{e:#}"))?;
    if !old.is_empty() && !docsdir::same_folder(std::path::Path::new(&old), std::path::Path::new(&path)) {
        log::info!("{} install folder set: {old} → {path}", cfg.game().display);
        frostmod_manage::install_moved(&app, &cfg, std::path::Path::new(&old));
    } else {
        frostmod_manage::sync_if_shut(&app);
    }
    Ok(path)
}

/// Check a picked install folder without saving it — setup, before there is a config to
/// save it in. Answers the folder that would be saved, or why it isn't an install.
#[tauri::command]
fn check_install_folder(
    app: tauri::AppHandle,
    path: String,
    game: Option<game::Game>,
) -> Result<String, String> {
    let mut cfg = config::load(&app).unwrap_or_default();
    if let Some(g) = game {
        cfg.active_game = g;
    }
    let side = gamefolders::user_side_folders(&cfg, &docsdir::candidates());
    gamefolders::check_install_pick(&path, cfg.game(), &side).map(|p| p.to_string_lossy().into_owned())
}

/// Check the saved install and user folders against the disk and put them right: an install
/// folder without the executable (or one on the Documents side) is replaced by Steam's real
/// install or cleared; a user folder that moved is found again. Corrections are saved and
/// logged, a plugin left in the old install folder is taken back, and — with
/// `restart_watchers` — the watchers are re-pointed so nothing needs an app restart.
///
/// Answers the config as it now stands, or `None` without one. `fill_blank` also runs Steam
/// detection for a blank install folder (startup, Play), which the periodic check skips.
fn repair_game_folders(
    app: &tauri::AppHandle,
    why: &str,
    fill_blank: bool,
    restart_watchers: bool,
) -> Option<AppConfig> {
    let mut cfg = config::load(app).ok()?;
    let fix = gamefolders::repair(&mut cfg, fill_blank);
    if !fix.changed() {
        if let gamefolders::InstallRepair::Offline { path } = &fix.install {
            log::debug!("{} install folder {path} is on a drive that isn't connected", cfg.game().display);
        }
        return Some(cfg);
    }
    let game = cfg.game().display;
    match &fix.install {
        gamefolders::InstallRepair::Fixed { from, to, .. } if from.is_empty() => {
            log::info!("[{why}] auto-detected {game} install: {to}");
        }
        gamefolders::InstallRepair::Fixed { from, to, why: what } => {
            log::warn!("[{why}] {game} install folder corrected: {from} → {to} ({what})");
        }
        gamefolders::InstallRepair::Cleared { from, why: what } => {
            log::warn!(
                "[{why}] {game} install folder cleared: {from} ({what}); Steam doesn't know \
                 where the game is either — set it in Settings"
            );
        }
        _ => {}
    }
    if let Some((from, to)) = &fix.user.mods {
        log::warn!("[{why}] {game} folder moved: {from} → {to}");
    }
    if let Some(gone) = &fix.user.profiles_cleared {
        log::warn!("[{why}] profiles folder {gone} is gone — using the one in the {game} folder");
    }
    if let Err(e) = config::save(app, &cfg) {
        log::warn!("couldn't save the corrected folders: {e:#}");
        return Some(cfg);
    }
    if let Some(old) = fix.install.replaced() {
        frostmod_manage::install_moved(app, &cfg, std::path::Path::new(old));
    } else if fix.install.changed() {
        frostmod_manage::sync_if_shut(app);
    }
    if fix.user.changed() {
        if fix.user.mods.is_some() {
            // FrostMod's `frostmod_mods.txt` names the mods tree.
            frostmod_manage::sync_if_shut(app);
        }
        if restart_watchers {
            if cfg.watch_mods_reload {
                modwatch::start(app, &app.state::<ModWatcher>(), &cfg.mods_path);
            }
            let profiles = app.state::<ProfileWatcher>();
            profilewatch::start(app, &profiles, &cfg.profiles_dir(), watches_looks(&cfg));
            profilecheck::refresh(app, &cfg.profiles_dir());
            if watches_looks(&cfg) {
                watch_worn_paints(app);
            }
        }
    }
    let _ = app.emit("game-folders-changed", ());
    Some(cfg)
}

/// Re-check the folders once a minute, so a user folder moved while the app is open (out of
/// OneDrive, to another drive) is followed without a restart.
fn watch_game_folders(app: &tauri::AppHandle) {
    let app = app.clone();
    let _ = std::thread::Builder::new()
        .name("game-folders".into())
        .spawn(move || loop {
            std::thread::sleep(std::time::Duration::from_secs(60));
            let _ = repair_game_folders(&app, "periodic check", false, true);
        });
}

/// macOS: pick the Wine binary that starts the game. Blank hands it back to auto-detection.
#[tauri::command]
fn set_wine_runner(app: tauri::AppHandle, path: String) -> Result<winehost::HostInfo, String> {
    let mut cfg = config::load(&app).unwrap_or_default();
    cfg.wine_runner = path;
    config::save(&app, &cfg).map_err(|e| format!("{e:#}"))?;
    Ok(winehost::describe(&cfg.wine_runner))
}

/// macOS: what the app found to launch the game with, and which bottles it can see.
///
/// Reported rather than assumed — a player whose bottle we can't see needs to know that
/// before they press Play, not after.
#[tauri::command]
fn wine_host_info(app: tauri::AppHandle) -> winehost::HostInfo {
    let cfg = config::load(&app).unwrap_or_default();
    winehost::describe(&cfg.wine_runner)
}

/// Switch which game the app is driving.
///
/// The outgoing game's folders are parked and the incoming one's restored; a game being
/// opened for the first time has none saved, so `finalize` auto-detects them the same
/// way first-run setup does. Returns the resulting config so the UI can go straight to
/// the setup screen when detection came up empty.
///
/// Async for the same reason as `set_mods_path`: detection scans Steam libraries and the
/// watcher restart tears down a thread, neither of which belongs on the UI thread.
#[tauri::command]
async fn set_active_game(
    app: tauri::AppHandle,
    watcher: State<'_, ModWatcher>,
    frostmod_state: State<'_, FrostmodProcess>,
    game: game::Game,
) -> Result<AppConfig, String> {
    let mut cfg = config::load(&app).unwrap_or_default();
    if !cfg.switch_game(game) {
        return Ok(cfg);
    }
    let cfg = config::finalize(cfg);
    config::save(&app, &cfg).map_err(|e| format!("{e:#}"))?;
    log::info!("switched to {} ({})", cfg.game().display, cfg.mods_path);
    // Point the watcher at the new game's folder — otherwise it keeps reporting changes
    // in the game we just left.
    if cfg.watch_mods_reload {
        modwatch::start(&app, &watcher, &cfg.mods_path);
    }
    // FrostMod lives in the active game's own folder:
    // put it there now, so a launch from Steam before the next status poll still has it.
    frostmod_manage::sync_if_shut(&app);
    Ok(cfg)
}

/// Point the app at a different mods folder; an empty string re-runs detection.
/// Only the folder changes — unlike a full `create_config`, the rest of the settings
/// (startup, tray, FrostMod, first-run state) are left alone.
///
/// Async so the switch runs off the UI thread: `finalize` can scan Steam libraries and
/// restarting the watcher tears down its background thread, neither of which should be
/// able to lock up the window.
#[tauri::command]
async fn set_mods_path(
    app: tauri::AppHandle,
    watcher: State<'_, ModWatcher>,
    path: String,
) -> Result<String, String> {
    let mut cfg = config::load(&app).unwrap_or_default();
    let old_install = cfg.game_path.trim().to_string();
    let picked = path.trim().to_string();
    cfg.mods_path = path;
    let cfg = config::finalize(cfg);
    let game = cfg.game();
    if cfg.mods_path.trim().is_empty()
        && !picked.is_empty()
        && gamefolders::has_exe(std::path::Path::new(&picked), game)
    {
        // The install folder entered here, and no user folder to put in its place: refuse
        // rather than save a blank, which would drop the player back into first-run setup.
        // The install half of the mistake is still worth keeping.
        if let Ok(mut saved) = config::load(&app) {
            if saved.game_path.trim() != cfg.game_path.trim() {
                saved.game_path = cfg.game_path.clone();
                if config::save(&app, &saved).is_ok() && !old_install.is_empty() {
                    frostmod_manage::install_moved(&app, &saved, std::path::Path::new(&old_install));
                }
            }
        }
        return Err(format!(
            "{picked} is where {0} is installed (it holds {1}) — that goes in the install \
             folder setting. The {0} folder is the one in Documents: …\\Documents\\PiBoSo\\{2}.",
            game.display, game.exe, game.user_dir
        ));
    }
    config::save(&app, &cfg).map_err(|e| format!("{e:#}"))?;
    if cfg.watch_mods_reload {
        modwatch::start(&app, &watcher, &cfg.mods_path);
    }
    // An install folder entered here moved to the install setting; the plugin follows it.
    if !docsdir::same_folder(std::path::Path::new(&old_install), std::path::Path::new(cfg.game_path.trim())) {
        log::info!("{} install folder: {old_install} → {}", game.display, cfg.game_path);
        if old_install.is_empty() {
            frostmod_manage::sync_if_shut(&app);
        } else {
            frostmod_manage::install_moved(&app, &cfg, std::path::Path::new(&old_install));
        }
    }
    // The folder actually adopted, which isn't always the one picked: detection fills a
    // blank, and a pick of the `mods` folder resolves to the game folder above it. Settings
    // says which it took, so a corrected pick is visible rather than silently different.
    Ok(cfg.mods_path)
}

/// Remember that the intro slideshow / guided tour / first-run checklist is done.
/// No-ops before the config exists — writing one there would leave the app "configured"
/// with no folder set; the webview flag covers that short window instead.
#[tauri::command]
fn set_intro_seen(
    app: tauri::AppHandle,
    welcome: bool,
    tour: bool,
    get_started: bool,
) -> Result<(), String> {
    if !config::exists(&app) {
        return Ok(());
    }
    let mut cfg = config::load(&app).unwrap_or_default();
    cfg.welcome_seen |= welcome;
    cfg.tour_done |= tour;
    cfg.get_started_done |= get_started;
    config::save(&app, &cfg).map_err(|e| format!("{e:#}"))
}

/// Remember that the release showcase for `version` has been seen, so it doesn't come
/// back on the next launch. No-ops before the config exists, like `set_intro_seen`.
#[tauri::command]
fn set_seen_version(app: tauri::AppHandle, version: String) -> Result<(), String> {
    if !config::exists(&app) {
        return Ok(());
    }
    let mut cfg = config::load(&app).unwrap_or_default();
    cfg.seen_version = version;
    config::save(&app, &cfg).map_err(|e| format!("{e:#}"))
}

/// The profile problem found at the last check, for a window that opened after it ran.
#[tauri::command]
fn profile_problem(
    state: tauri::State<'_, ProfileCheckState>,
) -> Option<profilecheck::ProfileProblem> {
    state.0.lock().unwrap().clone()
}

/// Override the PiBoSo `profiles` folder for the split-folder edge case. An empty
/// string clears the override, falling back to `<mods_path>/profiles`.
#[tauri::command]
fn set_profiles_path(app: tauri::AppHandle, path: String) -> Result<(), String> {
    let mut cfg = config::load(&app).unwrap_or_default();
    cfg.profiles_path = path;
    config::save(&app, &cfg).map_err(|e| format!("{e:#}"))?;
    // Both watchers are pinned to a folder that just moved; re-point them, and publish in
    // case the new folder's look differs from what the old one last sent.
    let profiles = app.state::<ProfileWatcher>();
    profilewatch::start(&app, &profiles, &cfg.profiles_dir(), watches_looks(&cfg));
    profilecheck::refresh(&app, &cfg.profiles_dir());
    if watches_looks(&cfg) {
        watch_worn_paints(&app);
        publish_paints_soon(&app, &cfg, None);
    }
    Ok(())
}

/// Scan Steam for a game's install folder. `None` if not found.
///
/// `game` names which title to look for. Setup passes it explicitly because on a first
/// run the user has picked a game but nothing is saved yet — and persisting the pick just
/// to make detection work would write a config before setup finishes, which would then
/// look like an upgrade rather than a fresh install. Omitted, it means the active game.
#[tauri::command]
fn detect_game_path(app: tauri::AppHandle, game: Option<game::Game>) -> Option<String> {
    let profile = match game {
        Some(g) => g.profile(),
        None => config::load(&app).unwrap_or_default().game(),
    };
    config::detect_game_path(profile)
}

/// How many profiles (subdirs with a `profile.ini`) live under `path` — lets the
/// UI warn when a picked profiles folder has none.
#[tauri::command]
fn count_profiles_in(path: String) -> usize {
    presets::list_profiles(std::path::Path::new(&path)).len()
}

/// The folder the app actually reads content out of, and whether it's there.
///
/// `modsPath` alone doesn't answer this any more: it may be the game's user folder, whose
/// `mods` child is the real root, or a relocated tree that *is* the root. Which one it
/// landed on is the first thing to check when the library comes up empty, so Settings
/// shows it rather than leaving the player to infer it from a path that reads fine.
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct ModsRootInfo {
    path: String,
    exists: bool,
    /// The root is `modsPath` itself rather than its `mods` child — i.e. a relocated tree.
    relocated: bool,
}

#[tauri::command]
fn get_mods_root(app: tauri::AppHandle) -> ModsRootInfo {
    let cfg = config::load(&app).unwrap_or_default();
    let root = library::mods_root(&cfg.mods_path);
    ModsRootInfo {
        exists: root.is_dir(),
        relocated: !cfg.mods_path.trim().is_empty()
            && root == std::path::Path::new(cfg.mods_path.trim()),
        path: root.to_string_lossy().into_owned(),
    }
}

/// The cache holds generated track textures. It can become very large, but deleting it is safe:
/// MX Bikes re-creates only what the player rides next.
#[tauri::command]
fn game_cache_info(app: tauri::AppHandle) -> Result<gamecache::CacheInfo, String> {
    let cfg = config::load(&app).unwrap_or_default();
    gamecache::inspect(&library::mods_root(&cfg.mods_path))
}

#[tauri::command]
fn clear_game_cache(app: tauri::AppHandle) -> Result<gamecache::CacheInfo, String> {
    if gameproc::is_game_running() {
        return Err("Close MX Bikes before clearing its cache.".into());
    }
    let cfg = config::load(&app).unwrap_or_default();
    gamecache::clear(
        &library::mods_root(&cfg.mods_path),
        std::path::Path::new(cfg.mods_path.trim()),
    )
}

/// Whether this build can lock content with mxbsecure — the packer is the gitignored
/// `mxbsecure` sidecar, so a public build reports false and the Secure tab stays hidden.
#[tauri::command]
fn content_secure_available() -> bool {
    cfg!(mxbsecure)
}

/// Turn the experimental mxbsecure tab on or off.
#[tauri::command]
fn set_mxbsecure_enabled(app: tauri::AppHandle, enabled: bool) -> Result<(), String> {
    let mut cfg = config::load(&app).unwrap_or_default();
    cfg.mxbsecure_enabled = enabled;
    config::save(&app, &cfg).map_err(|e| format!("{e:#}"))
}



/// What provisioning a key produced.
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct SecureProvisionOutcome {
    mxbkey_path: String,
    steam_id: String,
    /// Where the blob is now. Differs from the picked path when Settings moved it into the mods
    /// tree after unlocking it.
    #[serde(skip_serializing_if = "Option::is_none")]
    installed_path: Option<String>,
}

/// What Settings needs to know before unlocking a picked file: what it is, and whether it is
/// already somewhere the game reads it.
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct SecureInstallInfo {
    game_name: String,
    kind: secure_install::Kind,
    in_mods_tree: bool,
}

fn secure_mods_root(app: &tauri::AppHandle) -> Option<std::path::PathBuf> {
    let cfg = config::load_or_detect(app)?;
    (!cfg.mods_path.trim().is_empty()).then(|| mxb_core::library::mods_root(&cfg.mods_path))
}

/// Read a picked `.mxbsecure` file's header for what it is (paint or package) and say whether
/// it already sits in the mods tree. Outside it, Settings asks where it goes before unlocking.
#[tauri::command]
fn mxbsecure_install_info(app: tauri::AppHandle, blob_path: String) -> Result<SecureInstallInfo, String> {
    let path = std::path::Path::new(&blob_path);
    let file_name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    let game_name = secure_launch::game_name_of(path, &file_name);
    let in_mods_tree = secure_mods_root(&app).is_some_and(|root| secure_install::is_inside(&root, path));
    Ok(SecureInstallInfo { kind: secure_install::kind_of(&game_name), game_name, in_mods_tree })
}

/// Seal a content key to this machine (the live Steam ID + the DPAPI machine layer), store the
/// key beside the blob, and record the asset so it arms on the next game start. The buyer's
/// [`mxbsecure_unlock`] calls it after `/v1/keys/grant` releases the key.
///
/// The seal is refused rather than downgraded: `seal_key_to_identity` returns `None` in a
/// release build if it could not machine-bind, and we surface that as an error and write
/// nothing — so a copiable, identity-only `.mxbkey` is never left on disk.
///
/// `rental` seals a key that ends (`mxbsecure::seal_rental_key`). It gets no vault copy: the vault
/// would put an ended key back, or one from before the clock it was last held to.
#[cfg(mxbsecure)]
async fn provision_and_record(
    app: &tauri::AppHandle,
    blob_path: &str,
    asset_id: &str,
    content_key: &[u8; 32],
    secret: &[u8],
    rental: Option<&mxbsecure::RentalTimes>,
) -> Result<SecureProvisionOutcome, String> {
    let steam_id = steamid::current_steam_id64()
        .ok_or("couldn't read your Steam ID — is Steam installed and signed in?")?;
    // Bind to this machine (DPAPI) as well as the identity. None = couldn't machine-protect;
    // fail loudly rather than storing a portable key.
    let sealed = match rental {
        Some(times) => mxbsecure::seal_rental_key(content_key, &steam_id, secret, times),
        None => mxbsecure::seal_key_to_identity(content_key, &steam_id, "", secret, true),
    }
    .ok_or("couldn't machine-protect this key on this device — nothing was stored")?;
    // The key file the app writes: `X.mxbsecure` → `X.mxbsecurekey` (older blobs kept a
    // `.mxbkey` sibling; discovery still reads those).
    let out = std::path::PathBuf::from(secure_launch::key_path_for(blob_path));
    tokio::fs::write(&out, &sealed).await.map_err(|e| format!("write key: {e}"))?;
    // And a copy in the app's own data dir, so deleting the file beside the blob — a tidy-up,
    // an unzip over the top, a moved folder — costs a file copy to undo instead of a re-grant.
    if rental.is_some() {
        secure_launch::vault_remove(app, &steam_id, asset_id);
    } else {
        secure_launch::vault_store(app, &steam_id, asset_id, &sealed);
    }

    // Remember the mapping so the app can arm this asset — write the manifest and inject the
    // DLL — the next time the game starts. The game name is the file the engine will ask for:
    // the v2 header's original name if present, else the blob name with `.mxbsecure` stripped.
    let path = std::path::Path::new(blob_path);
    let file_name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    let game_name = secure_launch::game_name_of(path, &file_name);
    if let Err(e) = secure_launch::record_asset(
        app,
        secure_launch::SecureAsset {
            game_name,
            blob_path: blob_path.to_string(),
            mxbkey_path: out.to_string_lossy().to_string(),
        },
    ) {
        log::warn!("[secure] couldn't record the provisioned asset: {e}");
    }

    // Put the game side in step too: a running plugin gets a new manifest and rescan, while a
    // closed game gets its plugin installed before the next launch.
    secure_launch::refresh_after_change(app).await;

    Ok(SecureProvisionOutcome {
        mxbkey_path: out.to_string_lossy().to_string(),
        steam_id,
        installed_path: None,
    })
}

/// Unlock purchased secured content for offline play — the only way a content key reaches a
/// machine.
///
/// The asset id is read from the blob's own authenticated header, so the buyer just drops the
/// `.mxbsecure` file in and clicks unlock. We prove entitlement at `/v1/keys/grant` (which
/// releases the content key and the per-provision secret only to an entitled account), then
/// seal both to *this* machine via [`provision_and_record`]. The resulting `.mxbkey` is
/// DPAPI-bound, so a copy is useless on any other machine or account. From then on it opens
/// offline for as long as the key lease beside the manifest holds — up to 30 days between
/// check-ins, renewed silently whenever the app is online (`mxb_core::keylease`).
#[tauri::command]
async fn mxbsecure_unlock(
    app: tauri::AppHandle,
    blob_path: String,
    target: Option<secure_install::Target>,
) -> Result<SecureProvisionOutcome, String> {
    #[cfg(mxbsecure)]
    {
        unlock_and_place(&app, &blob_path, target).await
    }
    #[cfg(not(mxbsecure))]
    {
        let _ = (app, blob_path, target);
        Err("this build can't unlock secured content".into())
    }
}

/// Unlock a picked file, then make sure it is where the game reads it.
///
/// A file already in the mods tree is unlocked in place. One outside it (Downloads, the
/// desktop) needs `target`, the folder the player picked, and is moved there with its key after
/// the unlock; success is only reported once both files are in place. The target is checked
/// before anything is unlocked, so a bad pick costs nothing.
#[cfg(mxbsecure)]
async fn unlock_and_place(
    app: &tauri::AppHandle,
    blob_path: &str,
    target: Option<secure_install::Target>,
) -> Result<SecureProvisionOutcome, String> {
    let path = std::path::Path::new(blob_path);
    let root = secure_mods_root(app);
    if root.as_deref().is_some_and(|r| secure_install::is_inside(r, path)) {
        let mut out = unlock_one(app, blob_path).await?;
        out.installed_path = Some(blob_path.to_string());
        return Ok(out);
    }
    let root = root.ok_or("Set your MX Bikes folder in Settings first, so the file can be put where the game reads it.")?;
    let file_name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    let game_name = secure_launch::game_name_of(path, &file_name);
    let kind = secure_install::kind_of(&game_name);
    let target = target.ok_or("This file is outside your mods folder. Choose where it goes.")?;
    let segments = secure_install::target_segments(kind, &target)?;
    let dest = secure_install::target_dir(&root, &segments);

    let mut out = unlock_one(app, blob_path).await?;
    let asset_id = secure_launch::header_asset_id(path);
    let moved = secure_install::move_into(path, &dest, |there| {
        asset_id.is_some() && secure_launch::header_asset_id(there) == asset_id
    })
    .map_err(|e| format!("Unlocked, but not installed: {e}"))?;
    let new_blob = moved.blob.to_string_lossy().to_string();
    let new_key = moved.key.to_string_lossy().to_string();
    secure_launch::forget_asset(app, blob_path);
    if let Err(e) = secure_launch::record_asset(
        app,
        secure_launch::SecureAsset { game_name, blob_path: new_blob.clone(), mxbkey_path: new_key.clone() },
    ) {
        log::warn!("[secure] couldn't record the installed asset: {e}");
    }
    log::info!("[secure] unlocked {blob_path} and installed it at {new_blob}");
    secure_launch::refresh_after_change(app).await;
    out.mxbkey_path = new_key;
    out.installed_path = Some(new_blob);
    Ok(out)
}

/// Read only a blob's header (asset id, key id, plaintext length, original name) without pulling
/// the whole file into memory — the header is tiny and lives at the front. For the status view,
/// which touches every secured file.
#[cfg(mxbsecure)]
async fn read_blob_header(path: &str) -> Result<(String, String, u64, String), String> {
    use tokio::io::AsyncReadExt;
    let mut f = tokio::fs::File::open(path).await.map_err(|e| format!("read blob: {e}"))?;
    let mut head = vec![0u8; 8192];
    let n = f.read(&mut head).await.map_err(|e| format!("read blob: {e}"))?;
    head.truncate(n);
    mxbsecure::header_of(&head).map_err(|e| format!("not a secured blob: {e}"))
}

/// Stream a blob once for both its header and its SHA-256, keeping only a 64 KB buffer and the
/// header prefix in memory rather than the whole (often ~200 MB) file.
#[cfg(mxbsecure)]
async fn blob_header_and_hash(
    path: &str,
) -> Result<(String, String, u64, String, String), String> {
    use sha2::{Digest, Sha256};
    use tokio::io::AsyncReadExt;
    let mut f = tokio::fs::File::open(path).await.map_err(|e| format!("read blob: {e}"))?;
    let mut hasher = Sha256::new();
    let mut head: Vec<u8> = Vec::with_capacity(8192);
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        let n = f.read(&mut buf).await.map_err(|e| format!("read blob: {e}"))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
        if head.len() < 8192 {
            let take = (8192 - head.len()).min(n);
            head.extend_from_slice(&buf[..take]);
        }
    }
    let (asset, key, len, orig) =
        mxbsecure::header_of(&head).map_err(|e| format!("not a secured blob: {e}"))?;
    let hash: String = hasher.finalize().iter().map(|b| format!("{b:02x}")).collect();
    Ok((asset, key, len, orig, hash))
}

/// The grant→provision core, shared by the manual unlock and auto-unlock. Reads the asset id from
/// the blob's authenticated header, checks entitlement at `/v1/keys/grant`, and seals the released
/// key to this machine via [`provision_and_record`].
///
/// Prechecks first, so a bad file or an already-unlocked one never touches the server: the header
/// must parse as a `.mxbsecure`, and if a `.mxbkey` beside it already validates for the live Steam ID
/// that is returned — no grant.
#[cfg(mxbsecure)]
async fn unlock_one(
    app: &tauri::AppHandle,
    blob_path: &str,
) -> Result<SecureProvisionOutcome, String> {
    // The DLL must be there before anything below seals or unseals a key (the vault restore
    // just past this, and `provision_and_record`'s seal) — see `ensure_secure_dll`.
    secure_launch::ensure_secure_dll(app).await;
    // Stream the file once for its header (the asset id) and its SHA-256 — the hash is sent to the
    // grant so the key is released only for this exact file. Streaming keeps a ~200 MB blob out of
    // memory.
    let (asset_id, _key_id, _len, _orig, blob_sha256) = blob_header_and_hash(blob_path).await?;

    // Already unlocked? A key beside it that opens for the live Steam ID means we're done — and
    // one that is only in the vault is restored here, so a deleted key never reaches the server.
    // A rental's key goes on to the grant while it still opens, once it is due for the next one.
    if let Some(id) = steamid::current_steam_id64() {
        if !rental_due(blob_path, &id) && restore_key_from_vault(app, blob_path, &id) {
            return Ok(SecureProvisionOutcome {
                mxbkey_path: secure_launch::existing_key_path(blob_path)
                    .unwrap_or_else(|| secure_launch::key_path_for(blob_path)),
                steam_id: id,
                installed_path: None,
            });
        }
    }

    let cfg = config::load_or_detect(app).unwrap_or_default();
    // No account yet: claim a self-serve one, as voice does. The grant keys on the Steam link.
    let cp_token = voice::signal::account(app, &cfg).await?;

    // A one-off session id for the grant's audit log.
    let mut sid = [0u8; 16];
    getrandom::getrandom(&mut sid).map_err(|e| e.to_string())?;
    let session: String = sid.iter().map(|b| format!("{b:02x}")).collect();

    let resp = reqwest::Client::new()
        .post(format!("{}/v1/keys/grant", crate::paintsync::control_plane()))
        .bearer_auth(&cp_token)
        .json(&serde_json::json!({ "assetId": asset_id, "sessionId": session, "blobSha256": blob_sha256, "rentalKeys": 1 }))
        .send()
        .await
        .map_err(|e| format!("couldn't reach the control plane: {e}"))?;
    if !resp.status().is_success() {
        // The control plane answers `{error}`; surface it (403 not entitled, 409 no key…).
        let status = resp.status();
        let detail = resp.text().await.unwrap_or_default();
        // A block refusal (`code: "blocked"`) re-asks the startup gate now.
        gate::note_refusal(status.as_u16(), Some(&detail));
        let msg = serde_json::from_str::<serde_json::Value>(&detail)
            .ok()
            .and_then(|v| v.get("error").and_then(|e| e.as_str()).map(str::to_string))
            .unwrap_or(detail);
        return Err(format!("couldn't unlock this content: {msg}"));
    }

    #[derive(serde::Deserialize)]
    struct Grant {
        #[serde(rename = "contentKey")]
        content_key: String,
        #[serde(rename = "provisionSecret")]
        provision_secret: Option<String>,
        rental: Option<Rental>,
    }
    /// When a rental and this key for it end, by the server's clock.
    #[derive(serde::Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Rental {
        now: i64,
        key_ends_at: i64,
        ends_at: i64,
    }
    let grant: Grant = resp.json().await.map_err(|e| format!("bad grant response: {e}"))?;
    let content_key =
        mxbsecure::key_from_b64(&grant.content_key).ok_or("the released key isn't 32 bytes")?;
    let secret = match grant.provision_secret.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        Some(s) => mxbsecure::secret_from_b64(s).ok_or("the provision secret isn't valid base64")?,
        None => Vec::new(),
    };

    let rental = match grant.rental {
        Some(r) => Some(
            mxbsecure::rental_times(r.now, r.key_ends_at, r.ends_at, ledger::now_ms() as i64)
                .ok_or("the rental's end makes no sense")?,
        ),
        None => None,
    };

    provision_and_record(app, blob_path, &asset_id, &content_key, &secret, rental.as_ref()).await
}

/// The key file beside `blob_path` when it is a rental's.
#[cfg(mxbsecure)]
fn rental_key_beside(blob_path: &str) -> Option<Vec<u8>> {
    let sealed = std::fs::read(secure_launch::existing_key_path(blob_path)?).ok()?;
    mxbsecure::is_rental_key(&sealed).then_some(sealed)
}

/// Whether the key beside `blob_path` is this account's for a rental, and ended or past half its
/// life: time to ask for the next one.
#[cfg(mxbsecure)]
fn rental_due(blob_path: &str, steam_id: &str) -> bool {
    rental_key_beside(blob_path).is_some_and(|sealed| mxbsecure::rental_key_due(&sealed, steam_id))
}

/// Whether a `.mxbkey` beside `blob_path` already opens for `steam_id` — i.e. it's unlocked on
/// this account and machine, so there is nothing to grant.
#[cfg(mxbsecure)]
fn has_valid_key(blob_path: &str, steam_id: &str) -> bool {
    secure_launch::existing_key_path(blob_path)
        .and_then(|p| std::fs::read(p).ok())
        .and_then(|sealed| mxbsecure::unseal_key(&sealed, steam_id, ""))
        .is_some()
}

/// Make the key beside `blob_path` one that actually opens for `steam_id`, using only what is
/// already on this machine — no server, no network.
///
/// Covers both ways a key stops working by accident: it was deleted, or the file that is there
/// no longer opens (truncated by a half-finished copy, a stale envelope from before a keybind
/// bump, a sibling that came from someone else's machine inside a re-zipped folder). The vault
/// copy is the one this app provisioned for this account, so it is preferred over whatever is
/// on disk — but only after it has been proved to unseal, so a stale vault entry never clobbers
/// a working key. `false` means nothing local can fix it and the asset needs a re-provision,
/// which is free but needs to be online.
#[cfg(mxbsecure)]
fn restore_key_from_vault(app: &tauri::AppHandle, blob_path: &str, steam_id: &str) -> bool {
    if has_valid_key(blob_path, steam_id) {
        // Working key, nothing to restore — but make sure the vault has it. This is what gives
        // everyone who unlocked before the vault existed a copy, on the first pass after the
        // update, instead of only protecting content unlocked from now on.
        vault_backfill(app, blob_path, steam_id);
        return true;
    }
    let Some(asset_id) = secure_launch::header_asset_id(std::path::Path::new(blob_path)) else {
        return false; // not a readable blob — there is nothing to look up
    };
    let Some(sealed) = secure_launch::vault_read(app, steam_id, &asset_id) else {
        return false;
    };
    if mxbsecure::unseal_key(&sealed, steam_id, "").is_none() {
        log::info!("[secure] the vaulted key for {asset_id} no longer opens — re-provisioning");
        return false;
    }
    match secure_launch::write_key_beside(blob_path, &sealed) {
        Ok(p) => {
            log::info!("[secure] restored the key for {asset_id} from the vault → {p}");
            true
        }
        Err(e) => {
            log::warn!("[secure] couldn't restore the key for {asset_id}: {e}");
            false
        }
    }
}

/// Copy a working key into the vault if it isn't there yet. Cheap enough to call on every pass:
/// it reads the blob's 8 KB header for the asset id, and stops at a `path.exists()` when the copy
/// is already held. Silent on failure — the key beside the blob is what plays, and [`vault_store`]
/// logs its own reason.
///
/// [`vault_store`]: secure_launch::vault_store
#[cfg(mxbsecure)]
fn vault_backfill(app: &tauri::AppHandle, blob_path: &str, steam_id: &str) {
    let Some(asset_id) = secure_launch::header_asset_id(std::path::Path::new(blob_path)) else {
        return;
    };
    if secure_launch::vault_key_path(app, steam_id, &asset_id).is_some_and(|p| p.exists()) {
        return;
    }
    let Some(sealed) = secure_launch::existing_key_path(blob_path).and_then(|p| std::fs::read(p).ok())
    else {
        return;
    };
    if mxbsecure::is_rental_key(&sealed) {
        return; // see `provision_and_record`
    }
    secure_launch::vault_store(app, steam_id, &asset_id, &sealed);
}

/// Register the cheap key-state check used by the Library. The manager never opens secured
/// content; only `mxbsecure.dll`, inside the game process, may decrypt a blob.
#[cfg(mxbsecure)]
fn register_secure_key_check() {
    mxb_core::securesource::set_unlocked_check(Box::new(|blob_path: &std::path::Path| {
        match (steamid::current_steam_id64(), blob_path.to_str()) {
            (Some(id), Some(p)) => has_valid_key(p, &id),
            _ => false,
        }
    }));
}

/// What the control plane says about one secured asset, for this account.
#[cfg(mxbsecure)]
#[derive(serde::Deserialize, Clone, Default)]
#[serde(rename_all = "camelCase")]
struct AssetStatus {
    #[allow(dead_code)]
    asset_id: String,
    title: Option<String>,
    registered: bool,
    owned: bool,
    available: bool,
    /// This account may no longer hold a key for this asset — the buyer was removed, or the
    /// asset was withdrawn, taken down, or removed from the site with its keys taken back.
    /// `#[serde(default)]` on purpose: a control plane too old to send the field reads as
    /// `false`, and `false` keeps the key. The answer that deletes a file is never the one we
    /// infer from a missing field.
    #[serde(default)]
    revoked: bool,
    /// Only for a rental: when it ends, in ms.
    ends_at: Option<i64>,
}

/// The whole answer to one `/v1/assets/status` call: the Steam ID the control plane made the
/// decisions for, and the assets by id.
#[cfg(mxbsecure)]
struct AssetStatusReply {
    steam_id: Option<String>,
    by_id: std::collections::HashMap<String, AssetStatus>,
}

/// Ask the control plane about a batch of assets. `None` for offline, a refusal, or a body we
/// can't read — every one of which means "we don't know", and every caller treats not knowing as
/// leave everything alone.
#[cfg(mxbsecure)]
async fn fetch_asset_status(cp_token: &str, asset_ids: &[&str]) -> Option<AssetStatusReply> {
    #[derive(serde::Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Reply {
        steam_id: Option<String>,
        assets: Vec<AssetStatus>,
    }
    let resp = reqwest::Client::new()
        .post(format!("{}/v1/assets/status", crate::paintsync::control_plane()))
        .bearer_auth(cp_token)
        .json(&serde_json::json!({ "assetIds": asset_ids }))
        .send()
        .await
        .ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let body: Reply = resp.json().await.ok()?;
    Some(AssetStatusReply {
        steam_id: body.steam_id,
        by_id: body.assets.into_iter().map(|a| (a.asset_id.clone(), a)).collect(),
    })
}

/// The asset this machine holds a key for at `blob_path`, or `None` if it holds none.
///
/// "Holds" is either copy: a `.mxbkey` beside the blob that opens for `steam_id`, or this
/// account's vaulted copy — because either one alone is enough to keep playing, the vault being
/// exactly what puts a deleted sibling back.
#[cfg(mxbsecure)]
fn held_asset_id(app: &tauri::AppHandle, blob_path: &str, steam_id: &str) -> Option<String> {
    let asset_id = secure_launch::header_asset_id(std::path::Path::new(blob_path))?;
    let beside = has_valid_key(blob_path, steam_id);
    let vaulted =
        secure_launch::vault_key_path(app, steam_id, &asset_id).is_some_and(|p| p.exists());
    (beside || vaulted).then_some(asset_id)
}

/// What a revocation sweep took back, so the caller can skip those files and the UI can say so.
#[cfg(mxbsecure)]
#[derive(Default)]
pub(crate) struct RevokeOutcome {
    /// The blobs whose keys are now gone — not to be re-unlocked in the same pass.
    pub blobs: std::collections::HashSet<String>,
    /// What to call them, for the message the player sees.
    pub names: Vec<String>,
}

/// What the UI is told when access to secured content is taken back.
#[cfg(mxbsecure)]
#[derive(Clone, serde::Serialize)]
struct SecureRevoked {
    names: Vec<String>,
}

/// Take back the keys for secured content this account may no longer open — the app half of
/// removing a buyer on mxbsecure.com.
///
/// Removing a buyer revokes the entitlement, and `/v1/keys/grant` refuses from that moment. On a
/// PC that had never unlocked the asset, that is the whole story. On one that had, it changed
/// nothing: the `.mxbkey` beside the blob is sealed to that machine and opens **offline** — its
/// key lease is about the account, not the asset — and the key vault puts the file back if it is
/// deleted. So the
/// removal was real everywhere except on the machines it was about. This is the missing half:
/// the app asks, on the same triggers that unlock, whether it may still hold what it holds, and
/// deletes both copies of the key when the answer is no.
///
/// Every step is chosen so that not knowing leaves the key alone — deleting a paying buyer's
/// access on a bad answer is far worse than an extra day of access on a stale one:
///
/// - Offline, a refused call, an unreadable body: nothing happens (`fetch_asset_status` → `None`).
/// - An asset the control plane doesn't know, or an account with no Steam link: the server sends
///   `revoked: false`, and a control plane too old to send the field at all reads the same way.
/// - An answer about a different Steam ID than the keys are sealed to (the player signed the app
///   in as one account and Steam is running as another) decides nothing, because `owned` there is
///   about the wrong person.
///
/// The keys are gone from disk by the time this returns; a game that is already running keeps
/// serving from the copy in its own memory until the DLL re-reads the manifest (~2 s) or the
/// session ends, which is why the pass runs before arming rather than after.
///
/// `force` skips the throttle, for the two moments the answer can have just changed under us: a
/// fresh sign-in or a game launch (both reach here through [`auto_unlock_now`]), and the explicit
/// **Restore keys** repair, where the player is waiting on a fresh answer.
#[cfg(mxbsecure)]
pub(crate) async fn revoke_sweep(app: &tauri::AppHandle, force: bool) -> RevokeOutcome {
    let mut out = RevokeOutcome::default();
    {
        // Throttled for the same reason the game-launch watcher latches: a pass walks the whole
        // mods tree and reads a header per blob, and on a cloud-synced mods folder that is
        // expensive enough to be felt. Opening Settings alone asks for the status list several
        // times, so without this one click would sweep four times over.
        let mut last = REVOKE_LAST.lock().unwrap_or_else(|e| e.into_inner());
        if !force {
            if let Some(t) = *last {
                if t.elapsed() < REVOKE_THROTTLE {
                    return out;
                }
            }
        }
        *last = Some(std::time::Instant::now());
    }
    // No live Steam ID means no key on this machine opens anyway, and nothing to compare the
    // server's answer against.
    let Some(live) = steamid::current_steam_id64() else { return out };
    let cfg = config::load_or_detect(app).unwrap_or_default();
    let cp_token = cfg.cp_token.trim().to_string();
    if cp_token.is_empty() {
        return out; // not enrolled: nothing to ask with
    }

    // Only files this machine actually holds a key for are worth asking about. A blob with no
    // key is already locked, and the grant decides that case on its own.
    let held: Vec<(String, String)> = secure_launch::scan_blobs(app)
        .into_iter()
        .filter_map(|blob| held_asset_id(app, &blob, &live).map(|asset| (blob, asset)))
        .collect();
    if held.is_empty() {
        return out;
    }
    let ids: Vec<&str> = {
        let mut seen = std::collections::HashSet::new();
        held.iter().map(|(_, a)| a.as_str()).filter(|a| seen.insert(*a)).collect()
    };
    let Some(reply) = fetch_asset_status(&cp_token, &ids).await else {
        return out; // offline or refused — we don't know, so we keep everything
    };
    // The decisions are about the account the app is signed in as. If Steam is running as
    // someone else, that answer says nothing about the keys on this disk.
    if reply.steam_id.as_deref() != Some(live.as_str()) {
        return out;
    }

    for (blob, asset_id) in held {
        let Some(status) = reply.by_id.get(&asset_id) else { continue };
        if !status.revoked {
            continue;
        }
        // A rental that ends while its mod is being played stays until the game closes.
        if status.ends_at.is_some() && gameproc::is_game_running() {
            continue;
        }
        // Both copies, or the next pass simply restores from the vault and nothing changed.
        let beside = secure_launch::remove_key_beside(&blob);
        let vaulted = secure_launch::vault_remove(app, &live, &asset_id);
        secure_launch::forget_asset(app, &blob);
        out.blobs.insert(blob.clone());
        if beside || vaulted {
            let name = status.title.clone().filter(|t| !t.is_empty()).unwrap_or_else(|| {
                let path = std::path::Path::new(&blob);
                let file = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                secure_launch::game_name_of(path, &file)
            });
            log::info!("[secure] access to {asset_id} was revoked — key removed for {name}");
            out.names.push(name);
        }
    }
    if !out.names.is_empty() {
        let _ = app.emit("mxbsecure-revoked", SecureRevoked { names: out.names.clone() });
        // Rewrite the manifest without them, so a running game stops being served them.
        secure_launch::refresh_after_change(app).await;
    }
    out
}

/// Keep the key lease fresh while the app is open: once at startup, then every few hours. The
/// lease runs 30 days and is renewed with fewer than 25 left, so most passes ask nothing; the
/// loop is what renews it for a player who leaves the app running and never opens the Library.
/// A block drops the lease and takes the keys back at once, like a removal on the site does.
#[cfg(mxbsecure)]
fn watch_lease(app: &tauri::AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        loop {
            if secure_launch::renew_lease(&app, false).await == mxb_core::keylease::Renewal::Blocked {
                revoke_sweep(&app, true).await;
                secure_launch::refresh_after_change(&app).await;
            }
            // A rental's key lasts a day and is due after half of it, so with the app open the
            // game always starts on one that is good.
            let due = steamid::current_steam_id64()
                .is_some_and(|id| secure_launch::scan_blobs(&app).iter().any(|b| rental_due(b, &id)));
            if due {
                auto_unlock_now(&app, true).await;
            }
            tokio::time::sleep(mxb_core::keylease::CHECK_EVERY).await;
        }
    });
}

/// When a revocation sweep last ran, so the several status reads one screen makes collapse into
/// one pass.
#[cfg(mxbsecure)]
static REVOKE_LAST: std::sync::Mutex<Option<std::time::Instant>> = std::sync::Mutex::new(None);
/// The shortest gap between two unforced revocation sweeps. Longer than the unlock throttle: this
/// is a "the next time their app is online" guarantee, not a live one, and the triggers that
/// actually change the answer (a sign-in, a game launch, the repair button) all force it anyway.
#[cfg(mxbsecure)]
const REVOKE_THROTTLE: std::time::Duration = std::time::Duration::from_secs(60);

/// When auto-unlock last ran, so a burst of triggers (an unzip firing many install signals, the
/// Library re-rendering, a status refresh) collapses to one pass instead of hammering the grant.
#[cfg(mxbsecure)]
static AUTO_UNLOCK_LAST: std::sync::Mutex<Option<std::time::Instant>> =
    std::sync::Mutex::new(None);
/// The shortest gap between two unforced auto-unlock passes.
#[cfg(mxbsecure)]
const AUTO_UNLOCK_THROTTLE: std::time::Duration = std::time::Duration::from_secs(15);

/// Try to unlock every secured blob that doesn't have a key yet, so content the buyer owns "just
/// works". Runs on the moments that can change the answer — startup, a Steam sign-in (`force`), an
/// install, opening the Library, and the game launching — rather than on a loop. A file that isn't
/// entitled just fails quietly and is retried on the next trigger (cheap: the throttle bounds it,
/// and the moment entitlement appears it unlocks). Returns how many were newly unlocked.
///
/// `force` (a fresh sign-in) skips the throttle and the not-yet-elapsed guard, because the identity
/// that decides entitlement just changed. Not enrolled unlocks nothing. Files left locked for a
/// reason the player can fix are reported on `mxbsecure-blocked` (see [`SecureBlocked`]).
#[tauri::command]
async fn mxbsecure_auto_unlock(app: tauri::AppHandle, force: Option<bool>) -> Result<usize, String> {
    #[cfg(mxbsecure)]
    {
        Ok(auto_unlock_now(&app, force.unwrap_or(false)).await)
    }
    #[cfg(not(mxbsecure))]
    {
        let _ = (app, force);
        Ok(0)
    }
}

/// Why secured files on disk stayed locked, when the player can fix it from the app: `"steam"`
/// (no Steam account linked, or no account yet — sign-in claims one), `"rental-ended"`, or
/// `"rental-offline"` (a rented file's key ran out and there was no internet to get the next one
/// with). The UI says it once a run.
#[cfg(mxbsecure)]
#[derive(Clone, serde::Serialize)]
struct SecureBlocked {
    reason: &'static str,
    count: usize,
}

/// The auto-unlock pass, callable from inside the app (the game-launch watcher) as well as the
/// command. `force` skips the throttle — used when the signing-in identity just changed or the
/// game just started, both of which can change what unlocks.
#[cfg(mxbsecure)]
pub(crate) async fn auto_unlock_now(app: &tauri::AppHandle, force: bool) -> usize {
    {
        let mut last = AUTO_UNLOCK_LAST.lock().unwrap_or_else(|e| e.into_inner());
        if !force {
            if let Some(t) = *last {
                if t.elapsed() < AUTO_UNLOCK_THROTTLE {
                    return 0;
                }
            }
        }
        *last = Some(std::time::Instant::now());
    }
    // The DLL before anything else here seals or unseals a key — `has_valid_key` and
    // `restore_key_from_vault` just below, and `unlock_one`'s own seal further down.
    secure_launch::ensure_secure_dll(app).await;
    // The key lease first: the DLL unseals nothing without a fresh one, and these are the moments
    // it can need renewing — a sign-in that changed the Steam account, a game about to start. A
    // block drops the lease, and forces the sweep below so the keys go with it.
    let blocked = secure_launch::renew_lease(app, force).await == mxb_core::keylease::Renewal::Blocked;
    // Before unlocking anything, hand back what this account may no longer hold. Same triggers,
    // same pass: a removal on the site lands the next time the app would have unlocked, which
    // includes the moment the game starts — before `arm` writes the manifest.
    let taken_back = revoke_sweep(app, force || blocked).await;
    let live = steamid::current_steam_id64();
    let locked: Vec<String> = secure_launch::scan_blobs(app)
        .into_iter()
        // A key we just deleted leaves the blob "locked", and asking the grant for it again
        // would only earn a 403 — it is revoked, that is the point.
        .filter(|b| !taken_back.blobs.contains(b))
        .filter(|b| !live.as_deref().is_some_and(|id| has_valid_key(b, id) && !rental_due(b, id)))
        .collect();
    let cfg = config::load_or_detect(app).unwrap_or_default();
    if cfg.cp_token.trim().is_empty() {
        // No account means no Steam link yet; signing in with Steam claims the account too.
        if !locked.is_empty() {
            let blocked = SecureBlocked { reason: "steam", count: locked.len() };
            let _ = app.emit("mxbsecure-blocked", blocked);
        }
        return 0;
    }
    let mut unlocked = 0usize;
    let mut needs_steam = 0usize;
    let mut rentals_ended = 0usize;
    let mut rentals_offline = 0usize;
    for blob in locked {
        // Asked for again only because it is a rental's: nothing the player would notice.
        let still_open = live.as_deref().is_some_and(|id| has_valid_key(&blob, id));
        if let Some(id) = live.as_ref().filter(|_| !still_open) {
            // A key that is simply missing (or no longer opens) is put back from the vault
            // here, offline — only a blob with no local key at all goes on to ask the server.
            if restore_key_from_vault(app, &blob, id) {
                // This is a newly usable asset too.  Counting only grants meant callers kept a
                // cached "locked" Library row and the Windows plugin was not synced until its
                // periodic watcher pass, even though the vault had just restored its key.
                unlocked += 1;
                continue;
            }
        }
        match unlock_one(app, &blob).await {
            Ok(_) if still_open => {}
            Ok(_) => unlocked += 1,
            Err(e) => {
                if !still_open && rental_key_beside(&blob).is_some() {
                    if e.starts_with("couldn't reach") {
                        rentals_offline += 1;
                    } else if e.ends_with("rental ended") && !gameproc::is_game_running() {
                        // The spent key goes with the news, so it is said once. Not under a
                        // running game, which may still be playing on it.
                        rentals_ended += 1;
                        secure_launch::remove_key_beside(&blob);
                        secure_launch::forget_asset(app, &blob);
                    }
                }
                // The grant's refusal for an account with no Steam ID behind it.
                if e.contains("no Steam account linked") {
                    needs_steam += 1;
                }
                log::info!("[secure] auto-unlock skipped {blob}: {e}");
            }
        }
    }
    if needs_steam > 0 {
        let blocked = SecureBlocked { reason: "steam", count: needs_steam };
        let _ = app.emit("mxbsecure-blocked", blocked);
    }
    for (reason, count) in [("rental-ended", rentals_ended), ("rental-offline", rentals_offline)] {
        if count > 0 {
            let _ = app.emit("mxbsecure-blocked", SecureBlocked { reason, count });
        }
    }
    if unlocked > 0 {
        secure_launch::refresh_after_change(app).await;
    }
    unlocked
}

/// What a repair pass did: how many secured files it looked at, how many keys it put back from
/// the vault (offline), how many it had to fetch again from the control plane, and how many it
/// could not fix at all (not entitled, not enrolled, no Steam, or offline with nothing vaulted).
#[derive(Default, serde::Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(not(mxbsecure), allow(dead_code))]
struct SecureRepairOutcome {
    checked: usize,
    restored: usize,
    reprovisioned: usize,
    unresolved: usize,
    /// Keys handed back because this account is no longer entitled. Repair is the one button a
    /// player presses when content stopped appearing, so it is also where they should be told
    /// that it stopped on purpose rather than left to read it as a broken repair.
    revoked: usize,
}

/// Put back every secured key that has gone missing — the "I deleted something I shouldn't have"
/// button, and the one thing to try when content stops showing up in game.
///
/// Two stages per file, cheapest first: restore this account's vaulted copy (a file copy, no
/// network), and only if that can't work ask `/v1/keys/grant` for the key again. Re-provisioning
/// is free — the entitlement is perpetual and the server re-issues the same content key and
/// per-provision secret — it just needs the app enrolled and online. Files that are already fine
/// are counted and left alone.
#[tauri::command]
async fn mxbsecure_repair_keys(app: tauri::AppHandle) -> Result<SecureRepairOutcome, String> {
    #[cfg(mxbsecure)]
    {
        // The DLL before any of the seals/unseals below (vault restores, re-provisioning).
        secure_launch::ensure_secure_dll(&app).await;
        // Take back revoked keys before putting any back: restoring from the vault would
        // otherwise "repair" content the buyer is no longer entitled to.
        let taken_back = revoke_sweep(&app, true).await;
        let live = steamid::current_steam_id64();
        let mut out = SecureRepairOutcome { revoked: taken_back.names.len(), ..Default::default() };
        for blob in secure_launch::scan_blobs(&app) {
            out.checked += 1;
            if taken_back.blobs.contains(&blob) {
                continue; // just revoked — not a key to put back
            }
            if let Some(id) = &live {
                let had_key = has_valid_key(&blob, id);
                if restore_key_from_vault(&app, &blob, id) {
                    // `restore_key_from_vault` also backfills the vault for a healthy file, so
                    // the count is about what the player would notice: a key put back.
                    if !had_key {
                        out.restored += 1;
                    }
                    continue;
                }
            }
            match unlock_one(&app, &blob).await {
                Ok(_) => out.reprovisioned += 1,
                Err(e) => {
                    log::info!("[secure] repair couldn't fix {blob}: {e}");
                    out.unresolved += 1;
                }
            }
        }
        if out.restored + out.reprovisioned > 0 {
            secure_launch::refresh_after_change(&app).await;
        }
        Ok(out)
    }
    #[cfg(not(mxbsecure))]
    {
        let _ = app;
        Ok(SecureRepairOutcome::default())
    }
}

/// One secured file the app found on disk, and what it can say about it without the key: the
/// name to show, whether it's unlocked here, and — from the store — its title and this account's
/// entitlement. A locked file can still be shown with a real name and a reason.
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(not(mxbsecure), allow(dead_code))]
struct SecureStatusItem {
    blob_path: String,
    game_name: String,
    asset_id: String,
    title: Option<String>,
    registered: bool,
    owned: bool,
    available: bool,
    /// Access was taken back: this account may no longer hold a key for it (the buyer was
    /// removed, or the asset was withdrawn). The key has already been deleted by the time this
    /// is reported, so `unlocked` is false beside it — this says *why*.
    revoked: bool,
    unlocked: bool,
    /// The blob's header parsed — false for a truncated or non-mxbsecure file, which is still
    /// listed (with its filename) so a broken drop-in isn't a silent no-show.
    readable: bool,
    /// A key file sits beside the blob (whether or not it opens for the live account).
    has_key: bool,
}

/// The secured files present on disk, each with its status — for a "Secured content" view that
/// can show a locked `.mxbsecure` (whose real info is encrypted) with its store name and why it
/// isn't playing yet. Local facts (name, unlocked) are read from disk; title/owned/available come
/// from the control plane when enrolled.
#[tauri::command]
async fn mxbsecure_status(app: tauri::AppHandle) -> Result<Vec<SecureStatusItem>, String> {
    #[cfg(mxbsecure)]
    {
        // The DLL before the vault-restore below can unseal anything.
        secure_launch::ensure_secure_dll(&app).await;
        // Opening the Secured-content view is one of the moments the answer can change, so it
        // is a revocation check as well as a repair — otherwise the view would restore a key
        // from the vault and report "Unlocked" for content the buyer no longer has.
        revoke_sweep(&app, false).await;
        let live = steamid::current_steam_id64();
        let mut items: Vec<SecureStatusItem> = Vec::new();
        let mut changed = false;
        for blob_path in secure_launch::scan_blobs(&app) {
            // A file whose header won't parse is still listed (as its filename, marked
            // unreadable) rather than silently dropped — a broken drop-in shouldn't just vanish.
            let header = read_blob_header(&blob_path).await.ok();
            let readable = header.is_some();
            let (asset_id, orig) = header.map(|(a, _k, _l, o)| (a, o)).unwrap_or_default();
            let game_name = if orig.is_empty() {
                std::path::Path::new(&blob_path)
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .map(|n| mxb_core::securesource::strip_secured_ext(&n).unwrap_or(&n).to_string())
                    .unwrap_or_default()
            } else {
                orig
            };
            // Put a deleted key back from the vault before reporting, so opening the view is
            // itself a repair rather than a list of things that are mysteriously missing.
            let unlocked = live
                .as_deref()
                .map(|id| {
                    let had_valid_key = has_valid_key(&blob_path, id);
                    let restored = restore_key_from_vault(&app, &blob_path, id);
                    changed |= restored && !had_valid_key;
                    restored
                })
                .unwrap_or(false);
            let has_key = secure_launch::existing_key_path(&blob_path).is_some();
            items.push(SecureStatusItem {
                blob_path,
                game_name,
                asset_id,
                title: None,
                registered: false,
                owned: false,
                available: false,
                revoked: false,
                unlocked,
                readable,
                has_key,
            });
        }
        if items.is_empty() {
            return Ok(items);
        }

        // Reading status is also allowed to restore a vaulted key.  Do not leave that restored
        // asset one watcher interval away from the Windows plugin, or visible in the app but
        // absent from the game on an immediate launch.
        if changed {
            secure_launch::refresh_after_change(&app).await;
        }

        let cfg = config::load_or_detect(&app).unwrap_or_default();
        let cp_token = cfg.cp_token.trim().to_string();
        if !cp_token.is_empty() {
            let asset_ids: Vec<&str> =
                items.iter().map(|i| i.asset_id.as_str()).filter(|a| !a.is_empty()).collect();
            if let Some(reply) = fetch_asset_status(&cp_token, &asset_ids).await {
                for item in &mut items {
                    if let Some(a) = reply.by_id.get(&item.asset_id) {
                        item.title = a.title.clone();
                        item.registered = a.registered;
                        item.owned = a.owned;
                        item.available = a.available;
                        item.revoked = a.revoked;
                    }
                }
            }
        }
        Ok(items)
    }
    #[cfg(not(mxbsecure))]
    {
        let _ = app;
        Ok(Vec::new())
    }
}

/// A client that always gives up eventually, for the two calls the Steam sign-in wall waits on.
///
/// `reqwest` has no timeout of its own, and a command that never resolves is a wall whose button
/// never comes back — the frontend cannot leave the state it entered to make the call. Twenty
/// seconds, matching `mxb_core::appgate`; the default client is the fallback so a builder failure
/// can't be the thing that stops sign-in working at all.
fn gate_http() -> reqwest::Client {
    reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(20))
        .build()
        .unwrap_or_default()
}

/// Start linking this account to a Steam identity: ask the control plane for a Steam OpenID
/// sign-in URL. The frontend opens it in the browser; the browser half lands on
/// `/v1/steam/return`, which sets `accounts.steam_id`. Returns the URL to open.
#[tauri::command]
async fn steam_link_start(app: tauri::AppHandle) -> Result<String, String> {
    let cfg = config::load_or_detect(&app).unwrap_or_default();
    // No account yet: claim a self-serve one. Steam is the identity; no invite needed.
    let tok = voice::signal::account(&app, &cfg).await?;
    let resp = gate_http()
        .post(format!("{}/v1/steam/login", crate::paintsync::control_plane()))
        .bearer_auth(&tok)
        .send()
        .await
        .map_err(|e| format!("couldn't reach the control plane: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("control plane refused the sign-in ({})", resp.status()));
    }
    #[derive(serde::Deserialize)]
    struct Login {
        url: String,
    }
    let login: Login = resp.json().await.map_err(|e| format!("bad response: {e}"))?;
    Ok(login.url)
}

/// The Steam ID this account is currently linked to on the control plane, or `None` if it is
/// not linked yet. Reflects sign-in state and lets the UI poll for completion after the
/// browser half.
#[tauri::command]
async fn steam_link_status(app: tauri::AppHandle) -> Result<Option<String>, String> {
    let cfg = config::load_or_detect(&app).unwrap_or_default();
    let tok = cfg.cp_token.trim().to_string();
    if tok.is_empty() {
        return Ok(None);
    }
    let resp = gate_http()
        .get(format!("{}/v1/entitlements", crate::paintsync::control_plane()))
        .bearer_auth(&tok)
        .send()
        .await
        .map_err(|e| format!("couldn't reach the control plane: {e}"))?;
    // Shown to the person when the sign-in wall gives up, so it has to read as a sentence
    // rather than as a log line.
    if !resp.status().is_success() {
        let status = resp.status();
        gate::note_refusal(status.as_u16(), Some(&resp.text().await.unwrap_or_default()));
        return Err(format!("couldn't check the sign-in ({status})"));
    }
    #[derive(serde::Deserialize)]
    struct Ent {
        #[serde(rename = "steamId")]
        steam_id: Option<String>,
    }
    let ent: Ent = resp.json().await.map_err(|e| format!("bad response: {e}"))?;
    Ok(ent.steam_id)
}

/// Re-ask the estate gate now, rather than at the next launch.
///
/// The frontend calls this after the Steam sign-in wall has been satisfied, so a freshly linked
/// account takes the wall down at once instead of on restart. It routes through the same
/// [`gate::check`] as startup, so the verdict — and any block — is decided in exactly one place.
#[tauri::command]
async fn recheck_gate(app: tauri::AppHandle) {
    gate::check(app).await;
}

/// Re-send the startup gate's verdict, for a frontend that mounted after it was emitted.
///
/// [`gate::check`] runs from `setup`, before this webview exists, and a Tauri event reaches only
/// the listeners attached when it fires. The sign-in wall asks for the verdict on mount so a slow
/// cold start cannot leave it never knowing one was reached — which is the wall never appearing,
/// on an install that has just been told it must sign in.
#[tauri::command]
async fn gate_verdict(app: tauri::AppHandle) {
    gate::replay_verdict(app).await;
}

#[tauri::command]
fn set_run_in_background(app: tauri::AppHandle, enabled: bool) -> Result<(), String> {
    let mut cfg = config::load(&app).unwrap_or_default();
    cfg.run_in_background = enabled;
    config::save(&app, &cfg).map_err(|e| format!("{e:#}"))
}

/// Count something the UI did.
///
/// The webview is where pages and most features are, so it needs a way in — but not a way
/// to invent the payload: it sends a name and nothing else, and a name that isn't one is
/// dropped by [`usage::track`] rather than stored.
#[tauri::command]
fn track_event(name: String) {
    usage::track(&name);
}

/// The one switch that stops anonymous usage counts.
///
/// Saves first and only then tells [`usage`], so a save that failed can never leave the app
/// counting things the player has said no to.
#[tauri::command]
fn set_analytics_enabled(app: tauri::AppHandle, enabled: bool) -> Result<(), String> {
    let mut cfg = config::load(&app).unwrap_or_default();
    cfg.analytics_enabled = enabled;
    config::save(&app, &cfg).map_err(|e| format!("{e:#}"))?;
    usage::set_enabled(&app, enabled, &cfg);
    Ok(())
}

#[tauri::command]
fn set_launch_at_startup(app: tauri::AppHandle, enabled: bool) -> Result<(), String> {
    let mut cfg = config::load(&app).unwrap_or_default();
    cfg.launch_at_startup = enabled;
    config::save(&app, &cfg).map_err(|e| format!("{e:#}"))?;
    let manager = app.autolaunch();
    if enabled {
        manager.enable()
    } else {
        manager.disable()
    }
    .map_err(|e| e.to_string())
}

/// What to do with the login item at startup.
#[derive(Debug, PartialEq, Eq)]
enum Autostart {
    Leave,
    Enable,
    /// It is there, but it was written for a binary this build no longer has.
    Rebind,
    Disable,
    /// Windows' own Startup list has the app switched off. Take that as the answer and
    /// turn the setting off to match, instead of writing over it.
    Adopt,
}

/// Reconcile the login item with the setting.
///
/// `stale` is the case that isn't obvious: the entry holds the executable's absolute path, so
/// renaming the binary leaves every existing one pointing at a file that is gone — while
/// `is_enabled` still answers yes, because all it looks for is the entry. Left alone, the app
/// simply stops starting at login and nothing ever says why.
///
/// `vetoed` is the other one, and it outranks everything: see [`startup_vetoed`].
fn autostart_action(wanted: bool, enabled: bool, vetoed: bool, stale: bool) -> Autostart {
    match (wanted, enabled) {
        (true, _) if vetoed => Autostart::Adopt,
        (true, false) => Autostart::Enable,
        (true, true) if stale => Autostart::Rebind,
        (false, true) => Autostart::Disable,
        _ => Autostart::Leave,
    }
}

/// Has the player switched the app off in Windows' own list of startup apps?
///
/// Task Manager → Startup apps (and Settings → Apps → Startup) does not remove the `Run`
/// entry. It leaves it where it is and stamps a flag beside it under `StartupApproved\Run`:
/// twelve bytes whose tail is all zeros for on, and carries the time it was switched off for
/// off. `auto-launch` folds that flag into `is_enabled()`, so a veto there reads back exactly
/// like "there is no entry" — and the reconcile above answered that by calling `enable()`,
/// which rewrites both the entry *and* the flag. Every launch quietly undid the choice, and
/// an update, which restarts the app, is where people noticed.
///
/// The value name is the app's own name, which is what `tauri-plugin-autostart` passes
/// `auto-launch` as the entry name.
#[cfg(windows)]
fn startup_vetoed(app_name: &str) -> bool {
    use std::os::raw::c_void;

    const HKEY_CURRENT_USER: isize = -2147483647; // 0x80000001
    const RRF_RT_REG_BINARY: u32 = 0x0000_0008;

    #[link(name = "advapi32")]
    unsafe extern "system" {
        fn RegGetValueW(
            hkey: isize,
            subkey: *const u16,
            value: *const u16,
            flags: u32,
            typ: *mut u32,
            data: *mut c_void,
            data_len: *mut u32,
        ) -> i32;
    }

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    let subkey =
        wide("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\Run");
    let value = wide(app_name);
    let mut buf = [0u8; 32];
    let mut len = buf.len() as u32;
    // SAFETY: a read-only registry query into a fixed stack buffer, length passed in bytes.
    let rc = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            subkey.as_ptr(),
            value.as_ptr(),
            RRF_RT_REG_BINARY,
            std::ptr::null_mut(),
            buf.as_mut_ptr() as *mut c_void,
            &mut len,
        )
    };
    // No flag at all is the normal case — nobody has been through that screen.
    if rc != 0 {
        return false;
    }
    startup_flag_is_veto(&buf[..(len as usize).min(buf.len())])
}

#[cfg(not(windows))]
fn startup_vetoed(_app_name: &str) -> bool {
    false
}

/// The product name this app shipped under in v0.14.x, before it went back to `MXB App`.
///
/// Kept as a literal rather than read from anywhere: it names things already written to a
/// user's machine, so it must not follow `productName` when that changes again.
const LEGACY_APP_NAME: &str = "Frost Mod Manager";

/// Delete the login item a previous product name left behind.
///
/// `tauri-plugin-autostart` names the `Run` value after `package_info().name`, which is
/// `productName`. A rename therefore does not move that value — it writes a second one and
/// leaves the first pointing into an install folder the new installer no longer owns, so the
/// player gets two startup entries, one of them dead. [`Autostart::Rebind`] cannot help: it
/// only fires when the item is already enabled under the *current* name, which right after a
/// rename it never is.
///
/// The `StartupApproved\Run` flag goes with it, so a stale row does not sit in Task
/// Manager's Startup list naming a program that is no longer installed.
#[cfg(windows)]
fn delete_legacy_login_item(app_name: &str) {
    const HKEY_CURRENT_USER: isize = -2147483647; // 0x80000001

    #[link(name = "advapi32")]
    unsafe extern "system" {
        fn RegDeleteKeyValueW(hkey: isize, subkey: *const u16, value: *const u16) -> i32;
    }

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    let value = wide(app_name);
    for subkey in [
        "Software\\Microsoft\\Windows\\CurrentVersion\\Run",
        "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\Run",
    ] {
        let sk = wide(subkey);
        // SAFETY: deletes one named value from a fixed HKCU subkey. Both strings are
        // NUL-terminated and outlive the call; a value that isn't there returns non-zero
        // and is the normal case on every launch after the first.
        let rc = unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, sk.as_ptr(), value.as_ptr()) };
        if rc == 0 {
            log::info!("removed the stale `{app_name}` login item from HKCU\\{subkey}");
        }
    }
}

#[cfg(not(windows))]
fn delete_legacy_login_item(_app_name: &str) {}

/// Read one `StartupApproved\Run` flag: enabled carries a zero tail, disabled carries the
/// FILETIME it was switched off. Anything too short to hold one is not a veto.
#[cfg_attr(not(windows), allow(dead_code))] // read only on Windows; the tests run anywhere
fn startup_flag_is_veto(bytes: &[u8]) -> bool {
    bytes.len() >= 8 && !bytes.iter().rev().take(8).all(|b| *b == 0)
}

/// The frontend has drawn its first frame — see [`firstpaint`].
#[tauri::command]
fn window_painted(app: tauri::AppHandle) {
    firstpaint::mark(&app);
}

pub(crate) fn show_main(app: &tauri::AppHandle) {
    if let Some(w) = app.get_webview_window(MAIN_WINDOW) {
        // Every path in — the tray, a second launch, the watchdog — can land here before
        // the webview has painted, and an undecorated window with no frontend in it has
        // nothing to close it by.
        firstpaint::decorate_unpainted(&w);
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}

#[tauri::command]
fn frostmod_reload() -> ReloadOutcome {
    frostmod::signal_reload()
}

#[tauri::command]
fn frostmod_running() -> bool {
    frostmod::is_running()
}

/// Whether FrostMod actually got into the running game — and what to do when it didn't.
///
/// `frostmod_running` only says the launcher is up, which is what made an elevated game so
/// confusing to be on the wrong side of: the app said FrostMod was running, and the game
/// had no pill in it. See [`frostmod::attachment`].
#[tauri::command]
fn frostmod_attachment() -> frostmod::Attachment {
    frostmod::attachment()
}

/// Why the last Play handed to Steam never started the game, if it didn't. The Play button
/// asks once its wait runs out, so a launch that went nowhere ends in a reason, not silence.
#[tauri::command]
fn launch_stall_reason() -> Option<String> {
    gameproc::take_launch_stall()
}

/// Start MX Bikes from the Play button in the sidebar.
#[tauri::command]
fn launch_game(app: tauri::AppHandle) -> Result<gameproc::LaunchOutcome, String> {
    // `load_or_detect`, not `load`: a missing config file shouldn't turn Play into an
    // error when the install is sitting exactly where the detector looks.
    let cfg = config::load_or_detect(&app).unwrap_or_default();
    // Every launch re-checks the folders: the install must be the one holding the exe, or
    // the plugin goes somewhere the game never reads and Play has to guess.
    let cfg = repair_game_folders(&app, "play", true, true).unwrap_or(cfg);
    // A plugin-only FrostMod is loaded by the game as it starts, so this is the last moment
    // an update that landed during the previous session can go in. The exit poll normally
    // got there first; a relaunch inside its fifteen seconds would not.
    frostmod_manage::sync_if_shut(&app);
    let outcome = gameproc::launch(&cfg).map_err(|e| format!("{e:#}"))?;
    if matches!(outcome, gameproc::LaunchOutcome::Launched) {
        usage::track("game.launch");
        // Both directions, because Play is the last moment before either one matters: the
        // grid needs everyone else's paints on disk, and everyone else needs ours. No
        // address to aim at — they'll pick from the in-game browser — so the pre-pull
        // covers the whole registry until the game says which server it really landed on.
        sync_on_game_started(&app, &cfg);
    }
    Ok(outcome)
}

/// Play again after a launch that died, with the mods [`launchguard`] named set aside the
/// way Manage parks them, so they can be turned back on from there.
#[tauri::command]
fn start_without(app: tauri::AppHandle, rels: Vec<String>) -> Result<gameproc::LaunchOutcome, String> {
    let cfg = config::load_or_detect(&app).unwrap_or_default();
    let moved = modstate::set_many(&cfg, &rels, false);
    if let Some((rel, why)) = moved.failed.first() {
        return Err(format!("couldn't set {rel} aside: {why}"));
    }
    launch_game(app)
}


/// The rule behind [`release_version`], split out because `option_env!` resolves at compile
/// time — testing it in place would mean a rebuild per case.
fn pick_release_version(tag: Option<&str>, packaged: String) -> String {
    tag.map(str::trim)
        .map(|tag| tag.strip_prefix('v').unwrap_or(tag))
        .filter(|tag| tag.starts_with(|c: char| c.is_ascii_digit()))
        .map(str::to_string)
        .unwrap_or(packaged)
}


/// Trade an invite code for a control-plane account, and remember the token.
#[tauri::command]
async fn enroll_account(
    app: tauri::AppHandle,
    code: String,
    rider_name: String,
) -> Result<String, String> {
    #[derive(serde::Deserialize)]
    struct Resp {
        token: String,
        #[serde(rename = "riderName")]
        rider_name: String,
    }
    let client = reqwest::Client::new();
    let resp = client
        .post(format!("{}/v1/enroll", paintsync::control_plane()))
        .json(&serde_json::json!({ "code": code, "riderName": rider_name }))
        .send()
        .await
        .map_err(|e| format!("Couldn't reach the control plane: {e}"))?;
    if !resp.status().is_success() {
        let detail = resp.text().await.unwrap_or_default();
        let msg = serde_json::from_str::<serde_json::Value>(&detail)
            .ok()
            .and_then(|v| v.get("error").and_then(|e| e.as_str()).map(str::to_string))
            .unwrap_or(detail);
        return Err(msg);
    }
    let body: Resp = resp.json().await.map_err(|e| format!("{e}"))?;

    let mut cfg = config::load_or_detect(&app).unwrap_or_default();
    cfg.cp_token = body.token;
    cfg.cp_rider_name = body.rider_name.clone();
    // A new account has published nothing, whatever this machine last sent under an older
    // one. Clearing the digest is what stops the first publish being skipped as unchanged.
    cfg.sync = config::SyncState::default();
    config::save(&app, &cfg).map_err(|e| format!("{e:#}"))?;

    // Enrolling and then pressing Play was the commonest way to end up in a roster wearing
    // nothing: publishing only ever ran off a preset apply, so a player who never opened the
    // Locker published nothing at all. This is that gap closed at its source.
    publish_paints_soon(&app, &cfg, None);
    Ok(body.rider_name)
}


/// Register `guid` against this account and remember it locally. See [`identity`].
async fn claim_guid(app: &tauri::AppHandle, guid: &str) -> Result<(), String> {
    identity::claim_guid(app, guid).await
}

/// Publish this rider's paints so everyone else on the server can see them.
///
/// The app does this on its own whenever the look changes; this is the button for when a
/// player wants to know it happened, or to force it after a failure. `force` drops the
/// digest so an identical look is sent anyway — otherwise pressing it after a successful
/// publish would look like it did nothing.
#[tauri::command]
async fn publish_paints(
    app: tauri::AppHandle,
    profile: Option<String>,
    force: bool,
) -> Result<paintsync::PublishOutcome, String> {
    let cfg = config::load_or_detect(&app).unwrap_or_default();
    if cfg.cp_token.trim().is_empty() {
        return Err("Enroll with an invite code first.".into());
    }
    if paint_sync_blocker(&app, &cfg).is_some() {
        return Err("Paint sync needs Game Integration.".into());
    }
    let profile = match profile.map(|p| p.trim().to_string()).filter(|p| !p.is_empty()) {
        Some(p) => p,
        None => sync_profile(&cfg).ok_or("No MX Bikes profile to publish.")?,
    };
    let known = (!force).then(|| cfg.sync.published_digest.clone());
    let outcome = paintsync::publish_all(&cfg, &cfg.cp_token, &profile, known.as_deref())
        .await
        .map_err(|e| format!("{e:#}"))?;
    remember_publish(&app, &outcome);
    emit_sync(&app, SyncEvent::published(&outcome));
    Ok(outcome)
}


/// The rider's own paints, each with View-only, Locked and its team list (`viewonly.rs`).
#[tauri::command]
async fn paint_policies(app: tauri::AppHandle) -> Result<viewonly::OwnPaints, String> {
    let cfg = config::load_or_detect(&app).unwrap_or_default();
    if cfg.cp_token.trim().is_empty() {
        return Err("Paint sync hasn't signed you up yet: start the game once with it on.".into());
    }
    viewonly::own_paints(&cfg.cp_token).await.map_err(|e| format!("{e:#}"))
}

/// Save View-only / Locked / the team list for one of the rider's own paints.
#[tauri::command]
async fn set_paint_policy(
    app: tauri::AppHandle,
    sha256: String,
    view_only: bool,
    locked: bool,
    team: Vec<viewonly::TeamEntry>,
) -> Result<(), String> {
    let cfg = config::load_or_detect(&app).unwrap_or_default();
    if cfg.cp_token.trim().is_empty() {
        return Err("Paint sync hasn't signed you up yet: start the game once with it on.".into());
    }
    viewonly::set_policy(&cfg.cp_token, &sha256, view_only, locked, &team)
        .await
        .map_err(|e| format!("{e:#}"))
}

/// Record what a publish achieved, so a cold start can still answer "is my look out there?".
fn remember_publish(app: &tauri::AppHandle, outcome: &paintsync::PublishOutcome) {
    // Re-read immediately before writing: the publish took a round trip, and `config::save`
    // rewrites the whole file.
    let mut cfg = config::load_or_detect(app).unwrap_or_default();
    cfg.sync.published_digest = outcome.digest.clone();
    cfg.sync.published_at = now_ms();
    cfg.sync.published_bikes = outcome.bikes;
    cfg.sync.published_paints = outcome.published;
    if let Err(e) = config::save(app, &cfg) {
        log::warn!("[sync] couldn't record the publish: {e:#}");
    }
}

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// The event the frontend listens on when an `mxb://` link is opened.
const DEEP_LINK_EVENT: &str = "deep-link";

/// What an `mxb://` link asks the app to open.
///
/// Every variant only ever *takes the player somewhere* with the fields filled in — none of
/// them acts on its own. A link is reachable by any page the player visits, so joining a
/// server, spending an invite and installing a mod all stay behind the button they always
/// were.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
enum DeepLink {
    /// `mxb://enroll?code=…` — opens enrollment with the invite code filled in.
    Enroll { code: String },
    /// `mxb://server?addr=1.2.3.4:54210` — opens the join dialog on that address.
    Server { address: String },
    /// `mxb://mod?game=mxb&type=tracks&slug=…&cat=12` — opens the mod's page.
    #[serde(rename_all = "camelCase")]
    Mod {
        game: String,
        slug: String,
        mod_type: String,
        category: Option<u32>,
    },
    /// `mxb://install?id=<uuid>` — a mod in the mxbsecure.com catalog, by its public id. Opens
    /// the install prompt for it; nothing is downloaded until the player confirms.
    Install { id: String },
}

/// Whether a value is a catalog mod's public id: a UUID, lowercase or not, and nothing else.
fn plain_uuid(value: &str) -> bool {
    let groups: Vec<&str> = value.split('-').collect();
    groups.len() == 5
        && groups.iter().zip([8, 4, 4, 4, 12]).all(|(g, n)| g.len() == n && g.chars().all(|c| c.is_ascii_hexdigit()))
}

/// One parameter out of a link's query string, undecoded.
///
/// Percent-encoding isn't decoded on purpose: every value we accept is a plain token, and
/// a `%` in one means it is either not what we asked for or an attempt to smuggle
/// something through the checks below.
fn link_param<'a>(query: &'a str, key: &str) -> Option<&'a str> {
    query
        .split('&')
        .find_map(|pair| pair.split_once('=').filter(|(k, _)| k.eq_ignore_ascii_case(key)))
        .map(|(_, v)| v.trim())
}

/// Whether a value is a plain token — what every field in a link is allowed to be.
fn plain_token(value: &str, max: usize) -> bool {
    !value.is_empty()
        && value.len() <= max
        && value.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

/// Whether a value is an `host:port` address the join dialog can be opened on.
///
/// The real check lives next to the spawn in `join_server` — this one only decides whether
/// the field is worth prefilling, so it stays deliberately narrow.
fn plain_address(value: &str) -> bool {
    let Some((host, port)) = value.rsplit_once(':') else {
        return false;
    };
    let port_ok = !port.is_empty()
        && port.len() <= 5
        && port.chars().all(|c| c.is_ascii_digit())
        && port.parse::<u32>().is_ok_and(|p| p > 0 && p <= u16::MAX as u32);
    let host_ok = !host.is_empty()
        && host.len() <= 64
        && host
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-');
    port_ok && host_ok
}

/// What an `mxb://…` link asks for, or `None` if it isn't one of ours.
///
/// Parsed by hand rather than with a URL crate because only a handful of shapes are
/// accepted and the values go straight into the UI: anything that isn't a route we know,
/// or carries a field that isn't a plain token, is dropped rather than guessed at. A deep
/// link is reachable by any page the player visits, so this is untrusted input and treated
/// as such.
fn parse_deep_link(url: &str) -> Option<DeepLink> {
    let rest = url.strip_prefix("mxb://")?;
    // `mxb://enroll?code=X` — the host is the route. A trailing slash is what some launchers
    // add, so it's tolerated rather than made to fail.
    let (route, query) = rest.split_once('?')?;
    let route = route.trim_end_matches('/');
    // Both spellings, because a link is written by a person handing out an invite and the
    // two are a genuine trap. Accepting one costs a comparison; rejecting it costs someone
    // an invite that silently does nothing.
    if route.eq_ignore_ascii_case("enroll") || route.eq_ignore_ascii_case("enrol") {
        // Invite codes are opaque tokens.
        let code = link_param(query, "code")?;
        return plain_token(code, 128).then(|| DeepLink::Enroll { code: code.to_string() });
    }
    if route.eq_ignore_ascii_case("server") {
        let address = link_param(query, "addr").or_else(|| link_param(query, "address"))?;
        return plain_address(address).then(|| DeepLink::Server {
            address: address.to_string(),
        });
    }
    if route.eq_ignore_ascii_case("mod") {
        let slug = link_param(query, "slug")?;
        // Catalog slugs are lowercase words joined by dashes — the tail of the mod's page
        // URL, and nothing else.
        if !plain_token(slug, 128) {
            return None;
        }
        // Which game's catalog, and which of its browse tabs. Both are needed to open the
        // page on the right folders; the frontend decides what to do when the link names a
        // game that isn't the one running.
        let game = link_param(query, "game").unwrap_or("mxb");
        let mod_type = link_param(query, "type")?;
        if !plain_token(game, 8) || !plain_token(mod_type, 32) {
            return None;
        }
        // The browse category the mod was opened under. Optional: without it the page falls
        // back to the tab's own category, which is what Browse does anyway.
        let category = match link_param(query, "cat") {
            Some(c) => Some(c.parse::<u32>().ok()?),
            None => None,
        };
        return Some(DeepLink::Mod {
            game: game.to_string(),
            slug: slug.to_string(),
            mod_type: mod_type.to_string(),
            category,
        });
    }
    if route.eq_ignore_ascii_case("install") {
        let id = link_param(query, "id")?;
        return plain_uuid(id).then(|| DeepLink::Install { id: id.to_ascii_lowercase() });
    }
    None
}

/// Bring the window up and hand the frontend what the link asked for.
///
/// Nothing here acts on the player's behalf: enrollment still needs the button, a server
/// link opens the join dialog rather than launching the game, a mod link opens the mod's
/// page, and an install link asks before it downloads anything. A URL a website can open must not be able to do
/// any of those by itself.
fn handle_deep_link(app: &tauri::AppHandle, urls: &[String]) {
    let Some(link) = urls.iter().find_map(|u| parse_deep_link(u)) else {
        log::warn!("[deep-link] ignored {urls:?} — not a link we answer");
        return;
    };
    show_main(app);
    // The event only says "a link arrived"; the UI then asks for it with `take_deep_link`.
    // The two remote-origin windows may emit events, and an event's payload can't be told
    // apart from ours, so the link itself only ever comes from here.
    *PENDING_DEEP_LINK.lock().unwrap_or_else(|p| p.into_inner()) = Some(link);
    if let Err(e) = app.emit(DEEP_LINK_EVENT, ()) {
        log::warn!("[deep-link] couldn't hand the link to the UI: {e}");
    }
}

/// The last link [`handle_deep_link`] parsed, until the UI takes it.
static PENDING_DEEP_LINK: std::sync::Mutex<Option<DeepLink>> = std::sync::Mutex::new(None);

/// The link behind the latest `deep-link` event, once. `None` for an event we didn't send.
#[tauri::command]
fn take_deep_link() -> Option<DeepLink> {
    PENDING_DEEP_LINK.lock().unwrap_or_else(|p| p.into_inner()).take()
}

/// Coalesces a burst of look changes into a single publish.
///
/// Bumped on every request; a waiting task whose generation has moved on drops out rather
/// than uploading a look that has already been replaced.
static PUBLISH_GEN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// How long to wait for the player to stop changing their look before publishing it.
/// Cycling through presets in the Locker is one publish, not one per click.
const PUBLISH_DEBOUNCE: std::time::Duration = std::time::Duration::from_millis(1500);

/// The event the frontend listens on to follow a background publish or pull.
const SYNC_EVENT: &str = "paint-sync";

/// What paint sync is doing, for the UI to show.
///
/// Publishing and pulling both happen in spawned tasks off actions the player didn't ask
/// for directly — an apply, a launch, a file changing under us. Without this they are
/// entirely invisible: the only report was a log line, so "is this working?" had no answer
/// anywhere on screen.
#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct SyncEvent {
    /// `publishing` | `published` | `pulling` | `pulled` | `failed`
    phase: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    publish: Option<paintsync::PublishOutcome>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pull: Option<paintsync::PullOutcome>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<String>,
}

impl SyncEvent {
    fn phase(phase: &'static str) -> Self {
        SyncEvent { phase, publish: None, pull: None, error: None }
    }
    fn published(outcome: &paintsync::PublishOutcome) -> Self {
        SyncEvent { publish: Some(outcome.clone()), ..SyncEvent::phase("published") }
    }
    fn pulled(outcome: &paintsync::PullOutcome) -> Self {
        SyncEvent { pull: Some(outcome.clone()), ..SyncEvent::phase("pulled") }
    }
    fn failed(error: impl std::fmt::Display) -> Self {
        SyncEvent { error: Some(error.to_string()), ..SyncEvent::phase("failed") }
    }
}

/// Why paint sync can't run on this machine, or `None` when it can.
///
/// It needs the game integration. The server a rider picked in the game's own browser is
/// only known through FrostMod, and so is the moment they leave it — without it, sync would
/// publish a look and then have no idea where anyone is.
fn paint_sync_blocker(app: &tauri::AppHandle, cfg: &AppConfig) -> Option<&'static str> {
    if !frostmod_manage::is_installed(app) {
        return Some("frostmodMissing");
    }
    if !cfg.auto_run_frostmod {
        return Some("frostmodDisabled");
    }
    None
}

/// Paint sync is switched on and has what it needs to run.
fn paint_sync_active(app: &tauri::AppHandle, cfg: &AppConfig) -> bool {
    cfg.paint_sync_enabled && paint_sync_blocker(app, cfg).is_none()
}

/// Whether paint sync can run, and if not, why — for Settings to grey the switch out.
#[derive(Debug, Clone, serde::Serialize)]
struct PaintSyncReadiness {
    ready: bool,
    /// `frostmodMissing` | `frostmodDisabled`
    reason: Option<&'static str>,
}

#[tauri::command]
fn paint_sync_readiness(app: tauri::AppHandle) -> PaintSyncReadiness {
    let cfg = config::load_or_detect(&app).unwrap_or_default();
    let reason = paint_sync_blocker(&app, &cfg);
    PaintSyncReadiness { ready: reason.is_none(), reason }
}

/// Publish because something outside the app changed the look on disk.
///
/// The watcher runs on the notify thread with no config in hand, so this reads it and hands
/// off to the ordinary debounced path. Separate from `publish_paints_soon` only because that
/// one takes the config its caller already has.
pub fn publish_look_now(app: &tauri::AppHandle) {
    let cfg = config::load_or_detect(app).unwrap_or_default();
    publish_paints_soon(app, &cfg, None);
}

/// Is a look change worth noticing? Paint sync publishes them, and the look watcher rebuilds
/// on them — either one is reason enough to watch `profile.ini`.
fn watches_looks(cfg: &AppConfig) -> bool {
    cfg.paint_sync_enabled || can_refresh_live_look()
}

/// The rider is wearing something different: re-point the look watcher at the new files, and
/// publish. One entry point rather than two calls at every site, because forgetting the
/// re-point leaves the watcher holding the paints of a look nobody is in any more.
pub fn look_changed(app: &tauri::AppHandle) {
    watch_worn_paints(app);
    publish_look_now(app);
}

fn emit_sync(app: &tauri::AppHandle, event: SyncEvent) {
    if let Err(e) = app.emit(SYNC_EVENT, event) {
        log::warn!("[sync] couldn't tell the UI: {e}");
    }
}

/// Publish the current look in the background, once the player has stopped changing it.
///
/// Called from every path that could have changed what this rider is wearing — an apply,
/// enrolling, starting up, launching the game, and the profile watcher. It does not try to
/// work out whether the look really changed: `publish_all` hashes it and sends nothing when
/// the digest matches, so calling this too often costs one local hash and no request.
///
/// Publishes the whole profile rather than one bike. Which bike a rider takes out is decided
/// in the game, so publishing only the one the app last touched is why a rider could look
/// right on one bike and default on the next.
///
/// Best-effort on purpose: publishing is a side errand of an action that has already
/// succeeded on disk, so a failure here logs and is dropped rather than surfacing as an
/// error on the apply the player actually asked for.
fn publish_paints_soon(app: &tauri::AppHandle, cfg: &AppConfig, profile: Option<&str>) {
    if !paint_sync_active(app, cfg) {
        return;
    }
    let generation = PUBLISH_GEN.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1;
    let app = app.clone();
    let profile = profile.map(str::to_string);
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(PUBLISH_DEBOUNCE).await;
        // A later change superseded this one; that request owns the publish.
        if PUBLISH_GEN.load(std::sync::atomic::Ordering::SeqCst) != generation {
            return;
        }
        // Re-read rather than reusing the captured config: the debounce is long enough for
        // the player to have enrolled, or re-enrolled, since the change that queued this.
        let cfg = config::load_or_detect(&app).unwrap_or_default();
        if !paint_sync_active(&app, &cfg) {
            return;
        }
        let Some(profile) = profile.or_else(|| sync_profile(&cfg)) else {
            return;
        };
        // Claimed here rather than required: a rider with no invite still has to be able to
        // publish, or the grid beside them stays default no matter what they wear.
        let token = match voice::signal::account(&app, &cfg).await {
            Ok(token) => token,
            Err(e) => {
                log::warn!("[sync] no account to publish with: {e}");
                return;
            }
        };
        let known = cfg.sync.published_digest.clone();
        emit_sync(&app, SyncEvent::phase("publishing"));
        match paintsync::publish_all(&cfg, &token, &profile, Some(known.as_str())).await {
            Ok(o) => {
                if o.unchanged {
                    log::debug!("[sync] {profile} is already published as {}", o.digest);
                } else {
                    log::info!(
                        "[sync] published {} paints across {} bikes for {profile}, {} uploaded",
                        o.published,
                        o.bikes,
                        o.uploaded
                    );
                    remember_publish(&app, &o);
                    usage::track("paint.publish");
                    // A room only hears about a new look through a join.
                    paintroom::note_look_changed();
                }
                emit_sync(&app, SyncEvent::published(&o));
            }
            Err(e) => {
                log::warn!("[sync] publishing {profile} failed: {e:#}");
                emit_sync(&app, SyncEvent::failed(format!("{e:#}")));
            }
        }
    });
}

/// Install everyone else's paints in the background, ahead of a session.
///
/// `address` is where the player is headed when we know it — joining by address — and
/// `None` when they pressed Play and will pick a server from the in-game browser. In that
/// second case there is nothing to resolve, so this syncs every server in the registry:
/// a superset of wherever they end up, which is the point.
///
/// Fired at launch rather than on a button because the paints have to be on disk *before*
/// the game reads them. The game loads a rider's look when they appear on track, so a sync
/// that happens after the grid forms is a sync that changes nothing this session.
fn sync_paints_soon(app: &tauri::AppHandle, address: Option<String>) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let cfg = config::load_or_detect(&app).unwrap_or_default();
        if !paint_sync_active(&app, &cfg) {
            return;
        }
        // A paint room pulls on joining, and only what is missing. The roster read is for a
        // control plane that has answered a join with 404.
        if !paintroom::rooms_unavailable() {
            return;
        }
        emit_sync(&app, SyncEvent::phase("pulling"));
        // Nobody asked for this one — it fires when the game starts, before the rider has
        // joined anything. With no server to aim at there is nothing worth reading.
        match pull_rosters(&app, address, Sweep::Never).await {
            Ok(o) => {
                log::info!(
                    "[sync] {} riders, {} paints installed, {} already held, {} kept as yours, \
                     {} clashed, {} refused",
                    o.riders,
                    o.installed,
                    o.already_had,
                    o.kept_yours,
                    o.conflicted,
                    o.rejected
                );
                emit_sync(&app, SyncEvent::pulled(&o));
            }
            Err(e) => {
                log::warn!("[sync] automatic sync failed: {e}");
                emit_sync(&app, SyncEvent::failed(&e));
            }
        }
    });
}

/// The fallback heartbeat while a session is running.
///
/// Not the gap between a rider arriving and their paint appearing — `GRID_POLL` below
/// watches the entry list and pulls within seconds of a new name, which is the case that
/// matters in a race. This only covers what the grid cannot announce: a rider who was
/// already there and has since changed their look, and keeping our own presence inside the
/// endpoint's ten-minute window.
///
/// Three minutes rather than the 45 seconds it ran at. At 45s every player in a session was
/// a request a minute and a half, and with paint sync on by default that was most of what
/// took the worker past its daily ceiling on 2026-08-31. Nothing was bought for it: an
/// unchanged roster is the overwhelmingly common answer, and the arrival path already
/// covers the change anyone would notice.
const LIVE_SYNC_EVERY: std::time::Duration = std::time::Duration::from_secs(180);

/// How often to read the grid out of FrostMod.
///
/// A shared-memory read and a set lookup, so this is close to free — it is the *pull* that
/// costs, and that still only happens when the grid changed or the heartbeat came due. Five
/// seconds is the gap between a rider appearing on track and their paint being fetched.
const GRID_POLL: std::time::Duration = std::time::Duration::from_secs(5);

/// How long to wait for the game to show up before giving up on a session.
///
/// MX Bikes takes a while to appear in the process list, and on a platform where we cannot
/// see processes at all it never will. Either way, stopping is right: the launch pull has
/// already run.
const LIVE_SYNC_STARTUP_GRACE: std::time::Duration = std::time::Duration::from_secs(120);

/// Paint sync for a session that has just begun, whoever started it.
///
/// The Play button knows the moment it launches the game, but Steam and the desktop
/// shortcut don't tell us anything — and a rider who starts the game the way they always
/// have is exactly the rider this feature is for. So the session watcher calls this too,
/// and the pieces are written to be asked twice: publishing is deduplicated by digest, the
/// pull installs only what is missing, and the live loop refuses to start a second copy of
/// itself.
pub(crate) fn sync_on_game_started(app: &tauri::AppHandle, cfg: &AppConfig) {
    publish_paints_soon(app, cfg, None);
    live_sync_session(app, None);
    sync_paints_soon(app, None);
}

/// Whether a live sync loop is already running, so the paths that all want one — the Play
/// button, a join by address, and the watcher that notices a game started from Steam — get
/// exactly one between them rather than one each.
static LIVE_SYNC_RUNNING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Clears [`LIVE_SYNC_RUNNING`] when dropped, however the loop it guards ended.
struct LiveSyncGuard;

impl Drop for LiveSyncGuard {
    fn drop(&mut self) {
        LIVE_SYNC_RUNNING.store(false, std::sync::atomic::Ordering::SeqCst);
    }
}

/// A session's worth of syncing, so a rider who arrives after you do still renders.
///
/// A paint room first ([`paintroom::Session`]): join the server the rider is on, follow the
/// room's socket, leave when they do. The roster loop below it is the fallback for a control
/// plane that answers the join with 404.
///
/// The pull used to happen once, at launch. That made the whole thing lopsided: whoever
/// joined last saw everybody, and whoever was there first never saw anyone who turned up
/// afterwards — they had pulled before those riders existed.
///
/// Runs until the game exits. Each pass also re-reports presence, which is what keeps this
/// rider in other people's rosters; the control plane forgets anyone who goes quiet.
fn live_sync_session(app: &tauri::AppHandle, address: Option<String>) {
    if LIVE_SYNC_RUNNING.swap(true, std::sync::atomic::Ordering::SeqCst) {
        return;
    }
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        // Cleared however the loop ends, or the first session would be the last one this
        // run of the app ever syncs.
        let _running = LiveSyncGuard;
        let started = std::time::Instant::now();
        let mut seen_running = false;
        let mut grid = GridWatch::default();
        let mut last_pull = std::time::Instant::now();
        let mut room = paintroom::Session::new(address.clone());
        let mut by_roster = paintroom::rooms_unavailable();
        // Set when the room turns out not to exist, so the roster pulls straight away rather
        // than a heartbeat later.
        let mut pull_now = false;
        loop {
            tokio::time::sleep(GRID_POLL).await;

            let cfg = config::load_or_detect(&app).unwrap_or_default();
            if !paint_sync_active(&app, &cfg) {
                room.end(&app, &cfg).await;
                return;
            }
            // The game is the session. Once it has been seen and then gone, so are we.
            if gameproc::is_game_running() {
                seen_running = true;
            } else if seen_running || started.elapsed() > LIVE_SYNC_STARTUP_GRACE {
                log::info!("[sync] session over, stopping the live sync");
                room.end(&app, &cfg).await;
                // View-only paints were for that session only.
                let handle = app.clone();
                let _ = tauri::async_runtime::spawn_blocking(move || {
                    viewonly::sweep_if_idle(&handle, "the game exited")
                })
                .await;
                // Leaving the paint room is the session ending too. The session watcher
                // restores Race mode at the same moment; whichever gets there first does it,
                // and the other finds no journal.
                let handle = app.clone();
                let _ = tauri::async_runtime::spawn_blocking(move || {
                    racemode::restore_if_idle(&handle, "paint sync left the server")
                })
                .await;
                return;
            }

            if !by_roster {
                let reported = live_session().filter(|s| s.on_a_server()).map(|s| s.server_name);
                match room.tick(&app, &cfg, reported).await {
                    paintroom::Tick::Live => continue,
                    paintroom::Tick::NotDeployed => {
                        log::info!("[sync] the control plane has no paint rooms; syncing by roster");
                        by_roster = true;
                        pull_now = true;
                    }
                }
            }

            // Someone new on the grid is the reason to pull; the heartbeat is the fallback
            // for everything the grid can't tell us — a rider who was already there when we
            // joined and has since changed their look, and keeping our own presence fresh so
            // we stay in everyone else's roster.
            let arrivals = match live_session().filter(|s| s.on_a_server()) {
                Some(session) => {
                    let key = voice::session::room_key(&session.server_name);
                    grid.arrivals(&key, session.riders.iter().map(|r| r.name.as_str()))
                }
                None => 0,
            };
            let due = std::mem::take(&mut pull_now) || last_pull.elapsed() >= LIVE_SYNC_EVERY;
            if arrivals == 0 && !due {
                continue;
            }
            if arrivals > 0 {
                log::info!("[sync] {arrivals} rider(s) joined the grid; pulling now");
            }
            last_pull = std::time::Instant::now();

            match pull_rosters(&app, address.clone(), Sweep::Never).await {
                // Only say so when something actually arrived: an unchanged grid is the
                // common case and does not need announcing every 45 seconds.
                Ok(o) if o.installed > 0 => {
                    log::info!("[sync] {} new paints mid-session", o.installed);
                    emit_sync(&app, SyncEvent::pulled(&o));
                    // The files are on disk but the game read its grid when it built it.
                    // Same loader call a save on disk gets, for the same reason: a rider
                    // who is already out there shouldn't have to rejoin to stop seeing
                    // default liveries.
                    refresh_live_look(&app);
                }
                Ok(_) => {}
                Err(e) => log::debug!("[sync] live pull failed: {e}"),
            }
        }
    });
}

/// The server the game is on right now, as the key every rider on it computes.
///
/// The roster has to be scoped to one grid, and for most of the game's life we had no way to
/// name that grid: an address only reaches the riders whose app launched the game with
/// `-directconnect`, and anyone who picked the server from the in-game browser never has
/// one. So paint sync fell back to the registry — our own servers — and a rider on a
/// community server synced with nobody.
///
/// FrostMod is inside the process and `EventInit` hands it the server *name*, which every
/// rider on that server sees identically. Voice already rooms on it. Sharing the key is what
/// makes both features work on servers whose operator has installed nothing and knows
/// nothing about us.
///
/// `None` when FrostMod isn't running, the game isn't up, or the rider is in the menus, in a
/// replay, or testing alone — none of which is a grid to sync with.
fn live_server_key() -> Option<String> {
    let session = live_session()?;
    session
        .on_a_server()
        .then(|| voice::session::room_key(&session.server_name))
}

/// True while FrostMod reports the game in an online session; a full content reload then
/// drops every remote rider.
pub(crate) fn game_on_a_server() -> bool {
    live_server_key().is_some()
}

/// The session FrostMod is publishing, if any.
///
/// One reader for the whole app, held open across calls: opening the mapping is the
/// expensive part and the block is read every few seconds.
fn live_session() -> Option<voice::gamesession::GameSession> {
    static GAME: std::sync::OnceLock<voice::gamesession::Reader> = std::sync::OnceLock::new();
    GAME.get_or_init(voice::gamesession::Reader::default).read()
}

/// Riders on this server's grid who aren't sharing paints, for the Settings panel. Empty when
/// the app isn't in a paint-sync room or the game isn't on a server.
#[tauri::command]
fn paint_sync_not_sharing() -> Vec<String> {
    let Some(room) = paintroom::room_rider_names() else { return Vec::new() };
    let Some(session) = live_session() else { return Vec::new() };
    if !session.on_a_server() {
        return Vec::new();
    }
    let grid: Vec<String> = session.riders.iter().map(|r| r.name.clone()).collect();
    paintroom::not_sharing(&grid, &session.rider_name, &room)
}

/// What the running game says this player is called, for [`identity::claim_from_game`].
///
/// `None` when there is no session to read — no FrostMod, or one that has not reached
/// `EventInit` yet — which is not the same as a session that reports empty fields.
pub fn seen_identity() -> Option<identity::SeenIdentity> {
    live_session().map(|s| identity::SeenIdentity {
        guid: s.guid,
        rider_name: s.rider_name,
    })
}

/// Who is on the grid, and who has turned up since we last looked.
///
/// A rider who joins after you is the case paint sync is worst at: they were not on the
/// roster when you pulled, so they render in default livery until something pulls again.
/// Waiting out the heartbeat means up to [`LIVE_SYNC_EVERY`] of a wrong-looking grid, and
/// the rider who joined is the one person guaranteed to be looking at it.
///
/// So the grid itself is the trigger. The game knows the entry list, FrostMod publishes it,
/// and a name that wasn't there last time is a reason to pull now.
#[derive(Default)]
struct GridWatch {
    /// The server these names belong to. A different one is a different grid, so the names
    /// carried over from the last server mean nothing and are dropped.
    server: String,
    seen: std::collections::HashSet<String>,
}

impl GridWatch {
    /// How many riders on `grid` we hadn't seen on `server` before.
    ///
    /// Folded like a room key, because the entry list is what the game reports and one
    /// rider must not read as two because their name arrived spaced differently.
    fn arrivals<'a>(&mut self, server: &str, grid: impl Iterator<Item = &'a str>) -> usize {
        if self.server != server {
            self.server = server.to_string();
            self.seen.clear();
        }
        grid.map(|name| name.trim().to_lowercase())
            .filter(|name| !name.is_empty())
            .filter(|name| self.seen.insert(name.clone()))
            .count()
    }
}

/// Pull the rosters for wherever the player is, or could be, riding.
///
/// Once the game is on a server, that server is the answer and `address` is ignored — see
/// [`live_server_key`]. Before then there is nothing to read, so `address` narrows this to
/// where they're headed when we launched them at one, and to the whole registry when they
/// pressed Play and will pick from the game's own browser.
/// Whether a pull with nowhere to aim may fall back to every server on the registry.
///
/// It is a whole-platform sweep — one roster read per registered server, each one returning
/// the paints of everybody on it — so it is only ever right when a person asked for it. On
/// 2026-09-01 the automatic paths doing this took the account past D1's daily row ceiling and
/// every endpoint that reads the database answered 500 for the rest of the day.
///
/// The same reasoning already applies to the write half: reporting presence for every key was
/// removed from this function for being untrue. Reading every roster is the other half of the
/// same mistake, and it is the expensive half.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Sweep {
    /// A person pressed something. One sweep, now.
    Allowed,
    /// Nobody asked. With no server and no address there is nothing to sync *for* — the
    /// grid this feature exists to render does not exist yet.
    Never,
}

/// Which servers to ask about, once it is settled that the rider is not on one.
///
/// An address is a server, whoever gave it to us. Without one, the registry is every server
/// there is, and asking all of them is a thing only a person may set off.
fn sync_targets(address_key: Option<String>, registry_ids: &[String], sweep: Sweep) -> Vec<String> {
    match address_key {
        Some(key) => vec![key],
        None => match sweep {
            Sweep::Allowed => registry_ids.to_vec(),
            Sweep::Never => Vec::new(),
        },
    }
}

async fn pull_rosters(
    app: &tauri::AppHandle,
    address: Option<String>,
    sweep: Sweep,
) -> Result<paintsync::PullOutcome, String> {
    let cfg = config::load_or_detect(app).unwrap_or_default();
    let token = voice::signal::account(app, &cfg).await?;

    // Where the rider actually is beats everything else we could guess. The name FrostMod
    // reads out of the running game is the one key every rider on that server can compute,
    // so it is the only one that works on a server we have nothing to do with — which is
    // most of them.
    let live = live_server_key();
    // Nothing to aim at and no sweep allowed: stop before the registry is even fetched. That
    // read is not free either — it was 20,869 calls the day the database hit its ceiling, and
    // every one of them was a prelude to reading a roster we had no business reading.
    if live.is_none() && address.is_none() && sweep == Sweep::Never {
        return Err("No servers to sync with yet.".into());
    }
    let keys: Vec<String> = if let Some(key) = live {
        vec![key]
    } else {
        // Not on a server yet. An unreachable registry doesn't have to sink a targeted sync
        // — the address is a usable key on its own — but with no address there's nothing
        // left to aim at.
        let registry = match paintsync::registry(Some(&token)).await {
            Ok(list) => list,
            Err(e) => {
                log::warn!("[sync] couldn't read the server registry: {e:#}");
                Vec::new()
            }
        };
        let ids: Vec<String> = registry.iter().map(|s| s.id.clone()).collect();
        sync_targets(address.as_deref().map(|a| paintsync::server_key_for(&registry, a)), &ids, sweep)
    };
    if keys.is_empty() {
        return Err("No servers to sync with yet.".into());
    }

    // Where we are rides along with the request that asks who else is here — the roster
    // records it and then scopes itself by it, so this is one request rather than two.
    //
    // Only the server the rider is actually on. Reporting presence for every key used to
    // happen here, which on a registry sweep meant claiming to be on every server at once:
    // untrue, and one write per server for the privilege.
    let here = live_server_key();
    let outcome = paintsync::pull(&cfg, &token, &keys, here.as_deref())
        .await
        .map_err(|e| format!("{e:#}"))?;
    // Re-read immediately before writing: the pull took a round trip, and `config::save`
    // rewrites the whole file.
    let mut cfg = config::load_or_detect(app).unwrap_or_default();
    cfg.sync.pulled_at = now_ms();
    cfg.sync.pulled_riders = outcome.riders;
    cfg.sync.kept_yours = outcome.kept_yours;
    cfg.sync.conflicted = outcome.conflicted;
    if let Err(e) = config::save(app, &cfg) {
        log::warn!("[sync] couldn't record the pull: {e:#}");
    }
    // Anything newly on disk is invisible to a running game until the loader re-reads the
    // mods folder — but only *newly*. This used to fire on every pull, and a pull that
    // installed nothing is the overwhelmingly common one: the grid is unchanged, everyone's
    // paints are already here, and there is nothing for the game to re-read. Asking it to
    // rescan the mods folder anyway, every time a rider joined, is work done to a process
    // that is mid-race.
    if paintroom::full_reload_after_paints(outcome.installed, serverhold::on_server_now()) {
        let _ = frostmod::signal_reload();
    } else if outcome.installed > 0 {
        log::info!(
            "[sync] on a server: paint refresh only; a content reload now would drop every rider"
        );
        refresh_live_look(app);
    }
    Ok(outcome)
}

/// Install every other rider's paints, so the grid renders correctly.
///
/// The app does this on its own at launch; this is the manual retry for when that ran
/// before a rider had published, or failed on a flaky connection.
#[tauri::command]
async fn sync_paints(app: tauri::AppHandle) -> Result<paintsync::PullOutcome, String> {
    if paint_sync_blocker(&app, &config::load_or_detect(&app).unwrap_or_default()).is_some() {
        return Err("Paint sync needs Game Integration.".into());
    }
    emit_sync(&app, SyncEvent::phase("pulling"));
    // The one place a sweep is right: a person pressed Sync, and if they are not on a server
    // the whole registry is the only answer to "whose paints do you mean".
    match pull_rosters(&app, None, Sweep::Allowed).await {
        Ok(o) => {
            emit_sync(&app, SyncEvent::pulled(&o));
            Ok(o)
        }
        Err(e) => {
            emit_sync(&app, SyncEvent::failed(&e));
            Err(e)
        }
    }
}

/// The servers the control plane knows about — what the join picker offers instead of
/// asking a player to find and type an IP address.
///
/// Works without an account. Gating it on enrollment meant the people most in need of the
/// list — the ones who have never joined a server and have no address to type — were the
/// only ones who couldn't see it.
#[tauri::command]
async fn cp_servers(app: tauri::AppHandle) -> Result<Vec<paintsync::RegisteredServer>, String> {
    let cfg = config::load_or_detect(&app).unwrap_or_default();
    let token = Some(cfg.cp_token.as_str()).filter(|t| !t.trim().is_empty());
    paintsync::registry(token).await.map_err(|e| format!("{e:#}"))
}

/// Start MX Bikes and connect it straight to a server.
///
/// The game reads the connect flag only at startup, so this reports `already_running`
/// rather than trying to steer a copy that's already up.
///
/// Off the main thread: with Race mode on, a join scans the library and moves files before
/// the game starts, and a synchronous command would hold the window still for all of it.
#[tauri::command]
async fn join_server(
    app: tauri::AppHandle,
    address: String,
    hint: Option<JoinHint>,
) -> Result<gameproc::LaunchOutcome, String> {
    tauri::async_runtime::spawn_blocking(move || join_server_now(app, address, hint))
        .await
        .map_err(|e| format!("join_server task failed: {e}"))?
}

/// [`join_server`]'s body, for the callers already off the main thread.
fn join_server_now(
    app: tauri::AppHandle,
    address: String,
    hint: Option<JoinHint>,
) -> Result<gameproc::LaunchOutcome, String> {
    let cfg = config::load_or_detect(&app).unwrap_or_default();
    let cfg = repair_game_folders(&app, "join", true, true).unwrap_or(cfg);
    // Race mode goes first: the game mounts the mods folder as it starts, so whatever is
    // going to step aside has to have done it by then. A no-op when it's off, and when the
    // game is already up (which `gameproc::join` is about to report anyway).
    racemode::before_join(&app, &cfg, &address);
    // `-directconnect` never asks for a password, so a locked server goes through the
    // game's own password dialog instead.
    let outcome = match password_prompt(hint.as_ref(), || serverbook::load(&app), &address) {
        Some((lan, name)) => gameproc::join_locked(&cfg, &address, &lan, &name),
        None => gameproc::join(&cfg, &address),
    };
    match &outcome {
        // The session watcher restores at exit; this covers a launch that never arrives.
        Ok(gameproc::LaunchOutcome::Launched) => racemode::watch_launch(&app),
        // No session of ours to end, so nothing will restore it later. A game that is up
        // (someone else started it a moment ago) keeps its files until it exits.
        _ => racemode::restore_if_idle(&app, "the launch didn't happen"),
    }
    let outcome = outcome.map_err(|e| format!("{e:#}"))?;
    if matches!(outcome, gameproc::LaunchOutcome::Launched) {
        friends::note_join(&address);
        usage::track("server.join");
        publish_paints_soon(&app, &cfg, None);
        live_sync_session(&app, Some(address.clone()));
        // We know exactly where they're going, so this syncs that server alone.
        sync_paints_soon(&app, Some(address));
    }
    Ok(outcome)
}

/// What the server list knows about a server being joined from it. Sent by the browser, which
/// has every field for every row; a typed address arrives without one.
#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct JoinHint {
    pub passworded: bool,
    pub name: String,
    pub lan_address: String,
}

/// `(lan, name)` for the password dialog when the server being joined needs a password, or
/// `None` for a direct join. The list's own row decides when the join came with one; only a
/// bare address falls back to the book (which only a `worldnet` build writes).
fn password_prompt(
    hint: Option<&JoinHint>,
    book: impl FnOnce() -> Vec<serverbook::Entry>,
    address: &str,
) -> Option<(String, String)> {
    match hint {
        Some(h) => h.passworded.then(|| (h.lan_address.clone(), h.name.clone())),
        None => locked_server(&book(), address).map(|r| (r.lan_address.clone(), r.name.clone())),
    }
}

/// The book's row for `address` when that server needs a password.
fn locked_server<'a>(book: &'a [serverbook::Entry], address: &str) -> Option<&'a WorldServer> {
    let address = gameproc::parse_server_address(address).ok()?;
    book.iter()
        .map(|e| &e.row)
        .find(|r| gameproc::parse_server_address(&r.address).ok().as_deref() == Some(address.as_str()))
        .filter(|r| r.passworded)
}

/// Point the active profile at a bike this server will accept before starting the game.
///
/// This is deliberately used only by joins originating from the live server list. A manual
/// address or deep link does not carry the server's category/model lists, so it keeps the
/// rider's selection untouched.
fn select_bike_for_listed_server(
    cfg: &AppConfig,
    categories: &[String],
    bike_ids: &[String],
) -> Result<(), String> {
    if categories.is_empty() && bike_ids.is_empty() {
        return Ok(());
    }

    let profiles_dir = cfg.profiles_dir();
    let profiles = presets::scan_profiles(&profiles_dir);
    let profile = profiles
        .active
        .or_else(|| profiles.profiles.first().cloned())
        .ok_or_else(|| "server_bike_no_profile".to_string())?;
    let installed = bikeswap::scan_installed_bikes(&cfg.mods_path);
    let active = presets::active_bike(&profiles_dir, &profile);
    let selected = bikeswap::bike_for_server(&installed, active.as_deref(), categories, bike_ids)
        .ok_or_else(|| "server_bike_no_match".to_string())?;
    if active.is_some_and(|id| selected.id.eq_ignore_ascii_case(&id)) {
        return Ok(());
    }
    presets::set_active_bike(&profiles_dir, &profile, &selected.id)
        .map_err(|e| format!("{e:#}"))?;
    log::info!(
        "[servers] selected {} ({}) for categories {:?}, bikes {:?}",
        selected.name,
        selected.id,
        categories,
        bike_ids
    );
    Ok(())
}

/// Join from a row in the app's server list, selecting a compatible installed bike first.
#[tauri::command]
async fn join_listed_server(
    app: tauri::AppHandle,
    address: String,
    categories: Vec<String>,
    bikes: Vec<String>,
    hint: Option<JoinHint>,
) -> Result<gameproc::LaunchOutcome, String> {
    tauri::async_runtime::spawn_blocking(move || {
        join_listed_server_now(app, address, categories, bikes, hint)
    })
    .await
    .map_err(|e| format!("join_listed_server task failed: {e}"))?
}

/// [`join_listed_server`]'s body. The bike is selected before Race mode runs, so the bike
/// Race mode keeps as "the player's" is the one they'll actually ride in.
pub(crate) fn join_listed_server_now(
    app: tauri::AppHandle,
    address: String,
    categories: Vec<String>,
    bikes: Vec<String>,
    hint: Option<JoinHint>,
) -> Result<gameproc::LaunchOutcome, String> {
    if gameproc::is_game_running() {
        return Ok(gameproc::LaunchOutcome::AlreadyRunning);
    }
    let cfg = config::load_or_detect(&app).unwrap_or_default();
    select_bike_for_listed_server(&cfg, &categories, &bikes)?;
    join_server_now(app, address, hint)
}

/// Close the running game, then join `address` with the copy that replaces it.
///
/// The way forward from `already_running`, which the tab could previously only report. The
/// game reads the connect flag at startup and nowhere else, so an open copy genuinely cannot
/// be steered into a server — the only join is a new process, and the only way to a new
/// process is for the old one to go first.
///
/// Deliberately a command of its own rather than something [`join_server`] does when it finds
/// a game up: closing somebody's game is not a detail to slip into a button they thought was
/// a join. The tab asks first.
#[tauri::command]
async fn close_and_join(
    app: tauri::AppHandle,
    address: String,
) -> Result<gameproc::LaunchOutcome, String> {
    if !gameproc::is_game_running() {
        return join_server(app, address, None).await;
    }
    if !serverqueue::close_and_settle().await {
        return Err(format!(
            "{} wouldn't close. Close it yourself and press Join again.",
            game::active().display
        ));
    }
    join_server(app, address, None).await
}

/// Close the running game, select a bike accepted by the listed server, then launch into it.
#[tauri::command]
async fn close_and_join_listed_server(
    app: tauri::AppHandle,
    address: String,
    categories: Vec<String>,
    bikes: Vec<String>,
    hint: Option<JoinHint>,
) -> Result<gameproc::LaunchOutcome, String> {
    if gameproc::is_game_running() && !serverqueue::close_and_settle().await {
        return Err(format!(
            "{} wouldn't close. Close it yourself and press Join again.",
            game::active().display
        ));
    }
    join_listed_server(app, address, categories, bikes, hint).await
}

/// Wait in line for a full server; the app launches into it when a slot is ours.
/// See [`serverqueue`].
#[tauri::command]
async fn queue_join(
    app: tauri::AppHandle,
    address: String,
    name: String,
    categories: Vec<String>,
    bikes: Vec<String>,
) -> Result<serverqueue::QueueState, String> {
    serverqueue::join(app, address, name, categories, bikes).await
}

#[tauri::command]
async fn queue_leave(app: tauri::AppHandle) {
    serverqueue::leave(app).await
}

#[tauri::command]
fn queue_status() -> Option<serverqueue::QueueState> {
    serverqueue::status()
}

/// How many are waiting for each server, keyed by normalized `host:port`.
#[tauri::command]
async fn queue_counts(
    app: tauri::AppHandle,
    addresses: Vec<String>,
) -> Result<std::collections::HashMap<String, u32>, String> {
    Ok(serverqueue::counts(&app, addresses).await?.into_iter().collect())
}

/// One live server as the Servers tab shows it. Filled by the local-only `worldnet` module
/// from the master-server list; a superset of [`paintsync::RegisteredServer`] so the tab's
/// Join button reuses [`join_server`]. The struct carries no protocol detail — that all lives
/// behind `cfg(worldnet)` — so it stays in the public tree and the command compiles either way.
// `Deserialize` and the container `default` are for `serverbook`, which stores the row whole
// and has to be able to read back one written by an older build — a book from before a field
// existed loads with that field defaulted rather than as a damaged file.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct WorldServer {
    /// Display name the operator gave the server.
    pub name: String,
    /// `ip:port`, the form the game's connect flag and [`join_server`] take.
    pub address: String,
    /// Whether the game can reach that address at all. False for a genuine IPv6 server: the
    /// client's own socket is `AF_INET`, so the row is worth showing but its Join is not.
    pub joinable: bool,
    /// The address the server reports for itself, which the master forwards untouched. Usually
    /// its LAN address, so it is shown as detail rather than offered as somewhere to connect.
    pub lan_address: String,
    /// Riders currently connected, and the seat cap.
    pub players: u32,
    pub max_players: u32,
    /// Round-trip to the server in milliseconds, or `None` if it wasn't measured. The master
    /// never sends this — it is timed against the server's own `GETINFO` reply.
    pub ping_ms: Option<u32>,
    /// Whether a password is required to join.
    pub passworded: bool,
    /// The operator's free-text `[connection] location` — "USA", "EU West". Not the track.
    pub location: String,
    /// The licence class the server requires: "D", "C", "B", "A", or empty for none.
    pub rating: String,
    /// What the server is running, from the event blob the game publishes about itself.
    pub track: String,
    pub track_layout: String,
    /// Bike categories and models the server allows; empty means anything.
    pub categories: Vec<String>,
    pub bikes: Vec<String>,
    /// The session in progress — "Practice", "Race 1", "Waiting" — and its length.
    pub session: String,
    pub race_length: String,
    /// "Sunny", "Cloudy", "Rainy", and whether weather evolves during the session.
    pub conditions: String,
    pub realistic_weather: bool,
    /// The three rules a rider notices before joining.
    pub force_cockpit: bool,
    pub no_aids: bool,
    pub limited_tyre_sets: bool,
    /// Why the spam filter would hide this row, or empty to show it. The row is sent either
    /// way: the tab shows a count of what was hidden and can reveal it, and someone who thinks
    /// a rule is wrong has to be able to see what it caught. See [`serverfilter`].
    pub hidden: String,
}

/// Who the app can name on a server, and where the names came from.
#[derive(Debug, Clone, Default, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerRiders {
    pub riders: Vec<String>,
    /// `"session"` when it is the game's own roster for the server you are on — every rider,
    /// named by the server. `"app"` when it is the riders whose own apps reported themselves
    /// there, which is a subset and has to be labelled as one.
    pub source: String,
}

/// The riders on a server, as far as anything can honestly say.
///
/// MX Bikes will not tell a stranger who is on a server. `GETINFO` answers with a rider count
/// and a seat count and nothing else, and the roster message is only ever built inside a live
/// session — so a full list for a server you are not on does not exist to be fetched.
///
/// That leaves two real answers, and the panel says which one it is showing. If you are on the
/// server, FrostMod is in the session and hands over the actual grid. Otherwise the control
/// plane knows where each rider's *app* said it was, which names the players who run MXB App
/// and nobody else.
#[tauri::command]
async fn server_riders(
    app: tauri::AppHandle,
    address: String,
    name: String,
) -> Result<ServerRiders, String> {
    // The game's own roster, when this is the server under us. `room_key` folds both sides so
    // capitalisation or a stray space can't make a server fail to match itself.
    if let Some(session) = live_session() {
        if session.on_a_server()
            && voice::session::room_key(&session.server_name) == voice::session::room_key(&name)
        {
            let riders = session.riders.into_iter().map(|r| r.name).collect();
            return Ok(ServerRiders { riders, source: "session".into() });
        }
    }

    let cfg = config::load_or_detect(&app).unwrap_or_default();
    let token = Some(cfg.cp_token.as_str()).filter(|t| !t.trim().is_empty());

    // Both key forms, because presence is recorded under whichever one the reporting app had:
    // the address for a rider who joined through the app, the folded server name for one whose
    // session FrostMod detected. See `paintsync::who_is_on`.
    let mut keys = Vec::new();
    if !address.trim().is_empty() {
        let registry = paintsync::registry(token).await.unwrap_or_default();
        keys.push(paintsync::server_key_for(&registry, &address));
    }
    let named = voice::session::room_key(&name);
    if !named.is_empty() && !keys.contains(&named) {
        keys.push(named);
    }
    if keys.is_empty() {
        return Ok(ServerRiders::default());
    }

    let riders = paintsync::who_is_on(token, &keys).await.map_err(|e| format!("{e:#}"))?;
    Ok(ServerRiders { riders, source: "app".into() })
}

/// One row of the server browser, as much of it as naming a server takes.
#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerRow {
    pub name: String,
    pub address: String,
}

/// How many riders on each of these servers are running paint sync, by address.
///
/// The detail panel asks [`server_riders`] who is on one server; a browser row only needs to
/// know whether joining would put the player among people they can actually sync with, and
/// asking that server-by-server would be one request per row. This is the whole list in one
/// request — plus the registry, which is what turns an address into the key a rider who
/// joined through the app was recorded under.
///
/// A row with nobody on it is absent rather than zero: the badge is a thing that is there or
/// isn't, and a map of mostly-zeroes is a bigger answer than the question deserves.
///
/// Best-effort throughout. A control plane that can't be reached means no badges, which is
/// the same as the browser has always looked — never an error over the list itself.
#[tauri::command]
async fn servers_with_paint_sync(
    app: tauri::AppHandle,
    servers: Vec<ServerRow>,
) -> Result<std::collections::HashMap<String, u32>, String> {
    let cfg = config::load_or_detect(&app).unwrap_or_default();
    let token = Some(cfg.cp_token.as_str()).filter(|t| !t.trim().is_empty());
    let counts = paintsync::presence_counts(token).await.map_err(|e| format!("{e:#}"))?;
    if counts.is_empty() {
        return Ok(Default::default());
    }
    // Only worth fetching once there is something to map onto, and only for the address key:
    // a server nobody registered is keyed by its own address either way.
    let registry = paintsync::registry(token).await.unwrap_or_default();

    Ok(match_presence(&counts, &registry, &servers))
}

/// The browser rows run by somebody with the supporter pack, by address, for a small badge.
///
/// Best-effort like [`servers_with_paint_sync`]: no control plane means no badges.
#[tauri::command]
async fn supporter_servers(app: tauri::AppHandle, servers: Vec<ServerRow>) -> Vec<String> {
    let cfg = config::load_or_detect(&app).unwrap_or_default();
    let token = Some(cfg.cp_token.as_str()).filter(|t| !t.trim().is_empty());
    let registry = paintsync::registry(token).await.unwrap_or_default();
    match_supporters(&registry, &servers)
}

/// Each row whose address resolves to a registered server whose owner has the pack.
fn match_supporters(registry: &[paintsync::RegisteredServer], servers: &[ServerRow]) -> Vec<String> {
    servers
        .iter()
        .filter(|row| {
            let key = paintsync::server_key_for(registry, &row.address);
            registry.iter().any(|s| s.supporter && s.id == key)
        })
        .map(|row| row.address.clone())
        .collect()
}

/// Resolve each browser row to the number of synced riders standing on it.
///
/// Split out from the command because this is the whole of the thinking: a server is recorded
/// under two different keys depending on how the reporting app found out where it was, so a
/// row has to be looked up twice and the answers reconciled.
///
/// **The larger of the two, never the sum.** Both keys can hold the same rider — their app
/// reported the address, the rider beside them reported the folded name — and nothing here can
/// tell a second rider from the same one counted twice. Adding them would show four riders on
/// a server holding two, which is worse than showing two on a server holding three.
fn match_presence(
    counts: &std::collections::HashMap<String, u32>,
    registry: &[paintsync::RegisteredServer],
    servers: &[ServerRow],
) -> std::collections::HashMap<String, u32> {
    let mut present = std::collections::HashMap::new();
    for row in servers {
        let by_address = counts.get(&paintsync::server_key_for(registry, &row.address));
        let by_name = counts.get(&voice::session::room_key(&row.name));
        let riders = by_address.into_iter().chain(by_name).copied().max().unwrap_or(0);
        // Absent rather than zero: the badge is a thing that is there or isn't.
        if riders > 0 {
            present.insert(row.address.clone(), riders);
        }
    }
    present
}

/// What track a server is running, matched against what the player has and what they could get.
#[derive(Debug, Clone, Default, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackGuess {
    /// The internal id the server published, e.g. `mmx_supercross`.
    pub id: String,
    /// The installed track's file or folder name, empty when it isn't installed. For a
    /// stock track this is the name the game shows — "Forest Raceway", not `forest`.
    pub installed: String,
    /// True when the track came with the game rather than being installed. Still counts as
    /// having it; the panel just says so differently, because there is nothing to go and get.
    pub stock: bool,
    /// The installed track's own preview image, as a data URL.
    pub preview: String,
    /// Where a copy could come from when it isn't installed: `"mods"` (mxb-mods.com),
    /// `"shop"`, `"hub"`, or empty.
    pub source: String,
    pub product_id: u64,
    pub product_name: String,
    pub product_url: String,
    pub product_image: String,
    /// False when the name only resembles the track rather than matching it. The panel says
    /// "we think" for these, because an internal id is not a product title and a fold of one
    /// onto the other is a guess however good it looks.
    pub exact: bool,
    /// The player has this track but Manage has switched it off: the `rel` that
    /// `mods_state_set` turns back on. Empty otherwise. `installed` stays empty for these,
    /// because the game cannot see the track until it is switched on.
    pub inactive: String,
}

/// Work out which track a server means.
///
/// The server publishes an internal id — `mmx_supercross` — and nothing else. That is not a
/// product title, not a folder name, and not something a player can search for, which is why
/// the tab has always shown it raw and left everyone to guess.
///
/// Answers in order of how much they are worth: the player already has it (installed, or it
/// came with the game); a catalogue matches the name outright; a catalogue has something the
/// name resembles, offered as a guess and labelled as one.
///
/// Three catalogues, and mxb-mods.com goes first because that is where tracks come from —
/// it holds around 1,600 of them and asks nothing for them. The shop and the Hub follow.
#[tauri::command]
async fn guess_server_track(
    app: tauri::AppHandle,
    track: String,
    hint: Option<String>,
) -> Result<TrackGuess, String> {
    let id = track.trim().to_string();
    let mut guess = TrackGuess { id: id.clone(), ..Default::default() };
    if id.is_empty() {
        return Ok(guess);
    }

    // Installed wins outright: nothing to buy, and the track's own artwork beats a shop photo.
    // A server names the folder inside a track's `.pkz`, which is often not the file's name.
    // "mods/tracks": `mods_path` is the user folder, so "tracks" scanned a folder that isn't
    // there and every installed track read as missing — which on this screen means offering to
    // sell the player a track they already have.
    if let Ok(entries) = server_track_entries(app.clone()).await {
        let want = id.clone();
        let (hit, parked) = tauri::async_runtime::spawn_blocking(move || {
            (entries.find(&want), entries.find_inactive(&want).map(|(_, rel)| rel.clone()))
        })
        .await
        .unwrap_or_default();
        // On disk but switched off in Manage. Not installed as far as the game is concerned,
        // and not something to download again either: the panel offers to switch it on.
        if let Some(rel) = parked {
            guess.inactive = rel;
        }
        if let Some(hit) = hit {
            guess.installed = mxb_core::library::strip_ext(&hit.name);
            guess.exact = true;
            guess.preview = if hit.secured {
                String::new()
            } else {
                cached(&CARD_ART, (hit.path.clone(), hit.size, hit.modified), || {
                    pkz::read_preview_at(std::path::Path::new(&hit.path), CARD_ART_MAX)
                        .ok()
                        .flatten()
                })
                .unwrap_or_default()
            };
            // Deliberately does NOT return. Finding the file answers "do I have it" and
            // supplies the picture; it says nothing about where the track came from, and the
            // panel links its title to that page. Gating the search on a missing preview —
            // which is what this did first — meant the tracks that read fine were exactly the
            // ones with no link on them.
            //
            // The cost is one search per distinct track, and the panel caches the answer for
            // the run: a rotation brings the same handful back every few minutes.
            //
            // What the catalogues must not do is undo `installed`, which is what keeps the
            // buy button off a track the player already has.
        }
    }

    // The stock tracks, which no scan of the mods tree can see: they live inside the install
    // dir's `tracks.pkz`. Without this a server on `forest` read as a track the player didn't
    // have, and the catalogue search below then offered them a bike livery to buy for it.
    if let Some(stock) = stock_track(&app, &id).await {
        guess.installed = stock.name;
        guess.preview = stock.preview;
        guess.stock = true;
        guess.exact = true;
        // A stock track is finished here, picture or no picture. It came with the game, so
        // there is no page to link and nothing to buy — and letting it fall through to the
        // catalogues on a missing preview, which is what this did, is how `forest` ended up
        // wearing a photo of somebody's "forest SX". A blank tile is the honest answer.
        return Ok(guess);
    }

    // What this id turned out to be last time, on any server and on any run of the app.
    // Identification is four requests at worst and the answer barely changes, so the panel
    // reads the book before it touches a catalogue — and a remembered "nowhere" counts, or
    // the tracks with no page would be the ones paying full price every rotation.
    if let Some(known) = trackbook::get(&app, &id) {
        guess.source = known.source;
        guess.product_id = known.product_id;
        guess.product_name = known.product_name;
        guess.product_url = known.product_url;
        guess.product_image = known.product_image;
        guess.exact = guess.exact || known.exact;
        return Ok(guess);
    }

    // A server's internal id is often its extracted folder (`2026_ARLMX_RD05_BUCHANAN_Pro`),
    // while its visible name carries the actual Shop product (`2026 ARL MX PRO Rotation 1`).
    // Resolve that title first when it is an unambiguous product-name match; otherwise the
    // regular id-based lookups below still decide.
    if let Some(hint) = hint.as_deref().filter(|hint| !hint.trim().is_empty()) {
        if let Some(hit) = shop_track_from_server_name(&app, hint).await {
            return Ok(learned(&app, shop_guess(guess, hit, true)));
        }
    }

    // The Shop titles its rounds without the server's folder suffix or zero padding:
    // `2026 ARLMX RD1 – PALA` versus `2026_ARLMX_RD01_PALA_Pro`. This is stronger than a
    // generic title hint because the course and round must both occur in the internal id.
    if let Some(hit) = shop_track_from_server_id(&app, &id).await {
        return Ok(learned(&app, shop_guess(guess, hit, true)));
    }

    // The id is snake_case and a product title is not, so the underscores become spaces
    // before any catalogue sees it.
    let words = id.replace('_', " ");
    let tracks_category = game::active().catalog_tracks_category;

    // Ask mxb-mods for the post whose slug is the track id before asking it to search. A
    // server's id is the folder inside the `.pkz` — `fort_red` — and the site's permalinks
    // are the same shape, so `fort-red` is a direct hit where its search engine returns
    // TheBackForty and Silver Rock and never the track itself. One request, no ranking.
    for slug in slug_candidates(&id) {
        let Ok(Some(hit)) = mods::mxb::by_slug(&slug, tracks_category).await else { continue };
        // A slug that resolves is not on its own a match. `forest` is a stock track and also
        // the address of a mod called "forest SX", so the title still has to fold onto the id
        // — the same test a search result gets — before this claims to have found the track.
        let Some((hit, true)) = best_track_hit(&id, vec![hit], |m| m.title.clone(), |_| true)
        else {
            continue;
        };
        guess.source = "mods".into();
        guess.product_id = hit.id;
        guess.product_name = hit.title;
        guess.product_url = hit.link;
        guess.product_image = hit.image.unwrap_or_default();
        guess.exact = true;
        return Ok(learned(&app, with_shop_track_art(&app, &id, &words, guess).await));
    }

    // mxb-mods.com. Scoped to its Tracks category: an unscoped search for `forest` comes
    // back four bike liveries deep, and a track is the only thing a server can be running.
    // Asked directly rather than through `with_clearance` — see the Hub note below.
    if let Ok(items) = mods::mxb::search(&words, tracks_category, 1, ModSort::default()).await {
        if let Some((hit, exact)) = best_track_hit(&id, items, |m| m.title.clone(), |_| true) {
            guess.source = "mods".into();
            guess.product_id = hit.id;
            guess.product_name = hit.title;
            guess.product_url = hit.link;
            guess.product_image = hit.image.unwrap_or_default();
            // `exact` describes the name fold, and it is already true for something found on
            // disk — a catalogue's opinion must not downgrade that to "we think".
            guess.exact = guess.exact || exact;
            return Ok(learned(&app, with_shop_track_art(&app, &id, &words, guess).await));
        }
    }

    // The shop's own matcher, which is the fold the Browse grid already trusts to decide
    // whether something is installed — reused here rather than a second opinion about names.
    if let Ok(hits) = mods::shop_catalog::match_products(&app, &[id.clone()]).await {
        if let Some(hit) = hits.into_iter().flatten().next() {
            return Ok(learned(&app, shop_guess(guess, hit, true)));
        }
    }
    if let Ok(page) =
        mods::shop_catalog::search(&app, &words, None, 1, mods::shop_catalog::ShopSort::default(), false).await
    {
        if let Some((hit, exact)) = best_track_hit(&id, page.items, |m| m.title.clone(), |m| {
            sells_tracks(&m.category_names)
        }) {
            return Ok(learned(&app, shop_guess(guess, hit, exact)));
        }
    }

    // Nothing in the shop; the hub is the other half of where paid tracks come from. Asked
    // directly rather than through `with_hub_clearance`: that answers the robot challenge by
    // opening a browser, and this runs from opening a panel. A browser window appearing
    // because someone clicked a server row would be an ambush, so a challenge here simply
    // means no guess.
    if let Ok(page) = mods::hub::search(&words, &[], 1, mods::hub::HubSort::default(), false).await {
        if let Some((hit, exact)) = best_track_hit(&id, page.items, |m| m.title.clone(), |m| {
            sells_tracks(&m.category_names)
        }) {
            guess.source = "hub".into();
            guess.product_id = hit.id;
            guess.product_name = hit.title;
            guess.product_url = hit.url.unwrap_or_default();
            guess.product_image = hit.image.unwrap_or_default();
            guess.exact = guess.exact || exact;
        }
    }
    // Reached whether or not the hub had it: a miss is worth remembering too.
    Ok(learned(&app, guess))
}

/// Put what a lookup found into the book, and hand the guess straight back.
///
/// Only the catalogue half is stored. Whether the track is installed is worked out afresh on
/// every call, because the library changes under us and a local scan is cheap.
fn learned(app: &tauri::AppHandle, guess: TrackGuess) -> TrackGuess {
    trackbook::remember(
        app,
        &guess.id,
        trackbook::Entry {
            source: guess.source.clone(),
            product_id: guess.product_id,
            product_name: guess.product_name.clone(),
            product_url: guess.product_url.clone(),
            product_image: guess.product_image.clone(),
            exact: guess.exact,
            checked: trackbook::now_ms(),
            version: trackbook::VERSION,
        },
    );
    guess
}

/// Slugs worth trying for a track id, best first.
///
/// WordPress slugs are lowercase words joined by hyphens, which is what a track id already
/// nearly is. The second candidate drops a trailing revision — `mmx_supercross_2024` is a
/// folder convention, not something a permalink carries.
fn slug_candidates(id: &str) -> Vec<String> {
    let base: String = id
        .trim()
        .to_ascii_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    let base = base.trim_matches('-').split('-').filter(|p| !p.is_empty()).collect::<Vec<_>>();
    let mut out = vec![base.join("-")];
    if base.len() > 1 && base.last().is_some_and(|p| p.chars().all(|c| c.is_ascii_digit())) {
        out.push(base[..base.len() - 1].join("-"));
    }
    out.retain(|s| !s.is_empty());
    out.dedup();
    out
}

/// A stock track's display name and artwork, off the blocking pool.
///
/// Both come out of a 1.7 GB archive in the install dir, so neither belongs on the async
/// runtime — and the preview is an image decode on top of that.
async fn stock_track(app: &tauri::AppHandle, id: &str) -> Option<StockGuess> {
    let install = config::load(app).map(|c| c.install_dir()).unwrap_or_default();
    let id = id.to_string();
    tauri::async_runtime::spawn_blocking(move || {
        let hit = trackstock::find(&install, &id)?;
        let folded = mxb_core::tracksource::key(&id);
        let preview = cached(&CARD_ART, (format!("stock:{folded}"), 0, 0), || {
            Some(trackstock::preview(&install, &hit).unwrap_or_default())
        })
        .unwrap_or_default();
        Some(StockGuess { name: hit.name, preview })
    })
    .await
    .ok()
    .flatten()
}

struct StockGuess {
    name: String,
    preview: String,
}

/// The longest edge of a server card's track art. The cards are about 260 px wide.
const CARD_ART_MAX: u32 = 560;

/// Server sweeps reuse one view of the installed track tree. The preview batch and the
/// per-track catalogue warmup start beside one another, so caching only their final answers
/// still let both walks rescan the same (sometimes very large) library. This cache coalesces
/// that first scan and keeps negative answers stable until an install explicitly invalidates it.
#[derive(Default)]
struct TrackLibraryState {
    key: String,
    entries: Option<std::sync::Arc<TrackLibrarySnapshot>>,
    loading: bool,
    generation: u64,
}

#[derive(Default)]
struct TrackLibraryCache {
    state: std::sync::Mutex<TrackLibraryState>,
    ready: std::sync::Condvar,
}

struct TrackLibrarySnapshot {
    entries: Vec<library::LibraryEntry>,
    installed: std::collections::HashMap<String, usize>,
    /// Tracks Manage has switched off: parked in `mxbapp_disabled/tracks`, out of the game's
    /// sight but still on disk. Each carries the `rel` that `mods_state_set` turns back on.
    parked: Vec<(library::LibraryEntry, String)>,
    inactive: std::collections::HashMap<String, usize>,
}

/// One scan of the track library: what the game can see, and what Manage has parked.
#[derive(Default)]
struct TrackScan {
    active: Vec<library::LibraryEntry>,
    parked: Vec<(library::LibraryEntry, String)>,
}

impl TrackLibrarySnapshot {
    fn new(scan: TrackScan) -> Self {
        let folder = |entry: &library::LibraryEntry| {
            cached(&TRACK_FOLDERS, (entry.path.clone(), entry.size, entry.modified), || {
                mxb_core::track::folder_name(std::path::Path::new(&entry.path))
            })
        };
        let installed = track_index(&scan.active, folder);
        let parked_entries: Vec<_> = scan.parked.iter().map(|(e, _)| e.clone()).collect();
        let inactive = track_index(&parked_entries, folder);
        Self { entries: scan.active, installed, parked: scan.parked, inactive }
    }

    fn find(&self, id: &str) -> Option<library::LibraryEntry> {
        self.installed
            .get(&mxb_core::tracksource::key(id))
            .and_then(|index| self.entries.get(*index))
            .cloned()
    }

    /// The `rel` that turns this track back on, when the player has it but Manage has parked
    /// it. `None` when it is active (that is [`Self::find`]'s answer) or not on disk at all.
    fn find_inactive(&self, id: &str) -> Option<&(library::LibraryEntry, String)> {
        let key = mxb_core::tracksource::key(id);
        if self.installed.contains_key(&key) {
            return None;
        }
        self.inactive.get(&key).and_then(|index| self.parked.get(*index))
    }
}

/// A fingerprint of every folder under `dir`: its path and modified time, all the way down.
///
/// The snapshot used to be keyed on `mods/tracks`' own mtime, which only moves when something
/// is added *directly* inside it. Tracks sorted into `mods/tracks/supercross/` change that
/// subfolder's mtime and nothing above it, so a track copied there while the app was open
/// read as missing until restart — and the server browser offered to download it again.
fn tree_stamp(dir: &std::path::Path) -> u64 {
    use std::hash::{Hash, Hasher};
    fn walk(dir: &std::path::Path, depth: u32, h: &mut std::collections::hash_map::DefaultHasher) {
        let Ok(meta) = std::fs::metadata(dir) else { return };
        dir.hash(h);
        library::mtime_ms(&meta).hash(h);
        // Deep enough for any category/track/subfolder layout; a cap so a junction loop
        // can't keep this walking.
        if depth >= 8 {
            return;
        }
        let Ok(rd) = std::fs::read_dir(dir) else { return };
        let mut dirs: Vec<_> = rd
            .flatten()
            .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
            .map(|e| e.path())
            .collect();
        dirs.sort();
        for d in dirs {
            walk(&d, depth + 1, h);
        }
    }
    let mut h = std::collections::hash_map::DefaultHasher::new();
    walk(dir, 0, &mut h);
    h.finish()
}

/// Parked tracks under `<root>/mxbapp_disabled/tracks`, each with the `rel` it is enabled by.
fn scan_parked_tracks(mods_path: &str, game: &game::GameProfile) -> Vec<(library::LibraryEntry, String)> {
    let shadow = modstate::shadow_root(mods_path);
    if !shadow.is_dir() {
        return Vec::new();
    }
    let shadow_str = shadow.to_string_lossy().into_owned();
    library::scan_library(&shadow_str, "tracks", &[], game)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|e| {
            let parked = std::path::Path::new(&e.path).strip_prefix(&shadow).ok()?;
            let rel = format!("mods/{}", parked.to_string_lossy().replace('\\', "/"));
            Some((e, rel))
        })
        .collect()
}

fn track_index(
    entries: &[library::LibraryEntry],
    mut folder: impl FnMut(&library::LibraryEntry) -> Option<String>,
) -> std::collections::HashMap<String, usize> {
    let key = mxb_core::tracksource::key;
    let mut installed = std::collections::HashMap::new();
    // Filename matches outrank every inner-folder match, even one appearing earlier in the
    // directory listing. Populate the two tiers separately to preserve that precedence.
    for (index, entry) in entries.iter().enumerate() {
        let folded = key(&library::strip_ext(&entry.name));
        if !folded.is_empty() {
            installed.entry(folded).or_insert(index);
        }
    }
    for (index, entry) in entries.iter().enumerate() {
        if protected_track_read_must_be_serial(entry) {
            continue;
        }
        if let Some(folded) = folder(entry).as_deref().map(key).filter(|key| !key.is_empty()) {
            installed.entry(folded).or_insert(index);
        }
    }
    installed
}

impl TrackLibraryCache {
    fn get_or_scan(
        &self,
        key: String,
        scan: impl FnOnce() -> Result<TrackScan, String>,
    ) -> Result<std::sync::Arc<TrackLibrarySnapshot>, String> {
        loop {
            let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
            if state.key == key {
                if let Some(entries) = &state.entries {
                    return Ok(entries.clone());
                }
            }
            if state.loading {
                state = self.ready.wait(state).unwrap_or_else(|e| e.into_inner());
                drop(state);
                continue;
            }
            state.loading = true;
            let generation = state.generation;
            drop(state);

            let result = scan().map(TrackLibrarySnapshot::new).map(std::sync::Arc::new);
            let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
            state.loading = false;
            if state.generation == generation {
                if let Ok(entries) = &result {
                    state.key = key;
                    state.entries = Some(entries.clone());
                }
            }
            self.ready.notify_all();
            return result;
        }
    }

    fn invalidate(&self) {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        state.entries = None;
        state.key.clear();
        state.generation = state.generation.wrapping_add(1);
        self.ready.notify_all();
    }
}

static SERVER_TRACK_LIBRARY: std::sync::LazyLock<TrackLibraryCache> =
    std::sync::LazyLock::new(Default::default);

async fn server_track_entries(
    app: tauri::AppHandle,
) -> Result<std::sync::Arc<TrackLibrarySnapshot>, String> {
    let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
    tauri::async_runtime::spawn_blocking(move || {
        // Every folder in both trees, not just the two roots: see `tree_stamp`.
        let tracks_dir = library::mods_subdir(&cfg.mods_path, "mods/tracks");
        let parked_dir = modstate::shadow_root(&cfg.mods_path).join("tracks");
        let key = format!(
            "{}\0{}\0{:x}\0{:x}",
            cfg.mods_path,
            cfg.game().id,
            tree_stamp(&tracks_dir),
            tree_stamp(&parked_dir),
        );
        SERVER_TRACK_LIBRARY.get_or_scan(key, || {
            let parked = scan_parked_tracks(&cfg.mods_path, cfg.game());
            let active = scan_library_blocking(app, "mods/tracks".into())?;
            Ok(TrackScan { active, parked })
        })
    })
    .await
    .map_err(|e| format!("server track library task failed: {e}"))?
}

#[tauri::command]
fn invalidate_server_track_cache() {
    SERVER_TRACK_LIBRARY.invalidate();
}

/// Of these track ids, the ones the player has but Manage has switched off, each mapped to the
/// `rel` that `mods_state_set` turns back on. Active and absent ids are left out. One call for
/// the whole list, off the same snapshot as [`server_track_previews`].
#[tauri::command]
async fn server_track_inactive(
    app: tauri::AppHandle,
    tracks: Vec<String>,
) -> Result<std::collections::HashMap<String, String>, String> {
    let snapshot = server_track_entries(app).await?;
    Ok(tracks
        .into_iter()
        .filter_map(|id| {
            let rel = snapshot.find_inactive(&id)?.1.clone();
            Some((id, rel))
        })
        .collect())
}

/// A file by path, size and mtime, so a cache entry dies with the file it came from.
type Stamped = (String, u64, u64);
struct CacheEntry {
    value: Option<String>,
    used: u64,
    bytes: usize,
}

struct StampCacheState {
    entries: std::collections::HashMap<Stamped, CacheEntry>,
    used: u64,
    bytes: usize,
}

struct StampCache {
    state: std::sync::Mutex<StampCacheState>,
    max_entries: usize,
    max_bytes: usize,
}

impl StampCache {
    fn new(max_entries: usize, max_bytes: usize) -> Self {
        Self {
            state: std::sync::Mutex::new(StampCacheState {
                entries: Default::default(),
                used: 0,
                bytes: 0,
            }),
            max_entries,
            max_bytes,
        }
    }

    fn get_or_insert_with(
        &self,
        key: Stamped,
        make: impl FnOnce() -> Option<String>,
    ) -> Option<String> {
        // Intentionally held through `make`: concurrent server refreshes requesting the same
        // archive must share one decode, not briefly hold two large source images at once.
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        state.used = state.used.wrapping_add(1);
        let used = state.used;
        if let Some(hit) = state.entries.get_mut(&key) {
            hit.used = used;
            return hit.value.clone();
        }

        // A changed stamp replaces the old version of this path instead of consuming another
        // slot forever. Stock keys use zero stamps and naturally have only one version.
        let stale: Vec<_> = state
            .entries
            .keys()
            .filter(|cached| cached.0 == key.0 && **cached != key)
            .cloned()
            .collect();
        for stale_key in stale {
            if let Some(old) = state.entries.remove(&stale_key) {
                state.bytes = state.bytes.saturating_sub(old.bytes);
            }
        }

        let value = make();
        let bytes = value.as_ref().map_or(0, String::len);
        if bytes <= self.max_bytes {
            state.bytes += bytes;
            state.entries.insert(key, CacheEntry { value: value.clone(), used, bytes });
            while state.entries.len() > self.max_entries || state.bytes > self.max_bytes {
                let Some(oldest) = state
                    .entries
                    .iter()
                    .min_by_key(|(_, entry)| entry.used)
                    .map(|(key, _)| key.clone())
                else {
                    break;
                };
                if let Some(old) = state.entries.remove(&oldest) {
                    state.bytes = state.bytes.saturating_sub(old.bytes);
                }
            }
        }
        value
    }
}

/// The folder inside each track archive, which costs opening the archive to learn.
static TRACK_FOLDERS: std::sync::LazyLock<StampCache> =
    std::sync::LazyLock::new(|| StampCache::new(1024, 512 * 1024));
/// Card art already made, which costs an image decode.
static CARD_ART: std::sync::LazyLock<StampCache> =
    std::sync::LazyLock::new(|| StampCache::new(128, 32 * 1024 * 1024));

fn cached(map: &StampCache, key: Stamped, make: impl FnOnce() -> Option<String>) -> Option<String> {
    map.get_or_insert_with(key, make)
}

/// Card art for the server browser: each track id the player has, mapped to its preview, or
/// to `""` when the track has no picture.
///
/// One call for the whole list. Per card, [`guess_server_track`] would scan the library once
/// a card and ask catalogues online. Ids the player doesn't have are left out. Everything is
/// kept for the session, so a refresh costs a directory listing.
#[tauri::command]
async fn server_track_previews(
    app: tauri::AppHandle,
    tracks: Vec<String>,
) -> Result<std::collections::HashMap<String, String>, String> {
    let snapshot = server_track_entries(app.clone()).await.ok();
    let install = config::load(&app).map(|c| c.install_dir()).unwrap_or_default();
    tauri::async_runtime::spawn_blocking(move || match snapshot {
        Some(snapshot) => track_previews_indexed(
            &snapshot.entries,
            &snapshot.installed,
            &install,
            tracks,
        ),
        None => Default::default(),
    })
        .await
        .map_err(|e| format!("server_track_previews task failed: {e}"))
}

enum ArtSource {
    Installed(usize),
    /// Not installed, so maybe stock. Carries an id as the server spelled it.
    Stock(String),
}

/// Whether inspecting this source can hold a complete protected archive in memory.
///
/// `.mxbsecure` must never be opened by this process. Legacy GUID-locked PKZs are not marked
/// `LibraryEntry::secured`, but their optional reader loads the complete archive before it can
/// decrypt the directory. Both must stay out of parallel discovery and preview work.
fn protected_track_read_must_be_serial(entry: &library::LibraryEntry) -> bool {
    if entry.secured {
        return true;
    }
    let path = std::path::Path::new(&entry.path);
    !path.is_dir() && !pkz::is_plain_zip(path)
}

fn track_previews(
    entries: &[library::LibraryEntry],
    install: &str,
    tracks: Vec<String>,
) -> std::collections::HashMap<String, String> {
    let stamp = |e: &library::LibraryEntry| (e.path.clone(), e.size, e.modified);
    let installed = track_index(entries, |entry| {
        cached(&TRACK_FOLDERS, stamp(entry), || {
            mxb_core::track::folder_name(std::path::Path::new(&entry.path))
        })
    });
    track_previews_indexed(entries, &installed, install, tracks)
}

fn track_previews_indexed(
    entries: &[library::LibraryEntry],
    installed: &std::collections::HashMap<String, usize>,
    install: &str,
    tracks: Vec<String>,
) -> std::collections::HashMap<String, String> {
    use rayon::prelude::*;
    use std::collections::HashMap;
    let stamp = |e: &library::LibraryEntry| (e.path.clone(), e.size, e.modified);

    // Keyed id to the spellings asked for, since two spellings can name one track. The key
    // is `find_installed`'s, so a tile and the detail panel agree about what is installed.
    let key = mxb_core::tracksource::key;
    let mut want: HashMap<String, Vec<String>> = HashMap::new();
    for id in tracks {
        let folded = key(&id);
        if !folded.is_empty() {
            want.entry(folded).or_default().push(id);
        }
    }

    // The shared index has already applied the order `guess_server_track` uses: every file
    // name first, then folders inside ordinary archives, then stock below.
    let mut found: HashMap<String, ArtSource> = HashMap::new();
    for folded in want.keys() {
        if let Some(index) = installed.get(folded) {
            found.insert(folded.clone(), ArtSource::Installed(*index));
        }
    }
    for (folded, ids) in &want {
        found
            .entry(folded.clone())
            .or_insert_with(|| ArtSource::Stock(ids[0].clone()));
    }

    // Preview extraction has the same distinction as folder discovery. Ordinary ZIPs and stock
    // tracks remain parallel; protected sources are deliberately read one at a time so several
    // large server tracks can never coexist as complete in-memory archives.
    let (protected, ordinary): (Vec<_>, Vec<_>) =
        found.into_iter().partition(|(_, source)| match source {
            ArtSource::Installed(i) => protected_track_read_must_be_serial(&entries[*i]),
            ArtSource::Stock(_) => false,
        });
    let render = |(folded, source)| {
            // Empty when the player has the track but it carries no picture: still installed,
            // so the tile mustn't offer to fetch it.
            let art = match source {
                ArtSource::Installed(i) => {
                    let e = &entries[i];
                    if e.secured {
                        // Server decoration is never a reason for the desktop process to open
                        // protected content. The DLL is the only plaintext boundary.
                        String::new()
                    } else {
                        cached(&CARD_ART, stamp(e), || {
                            pkz::read_preview_at(std::path::Path::new(&e.path), CARD_ART_MAX)
                                .ok()
                                .flatten()
                        })
                        .unwrap_or_default()
                    }
                }
                ArtSource::Stock(id) => {
                    cached(&CARD_ART, (format!("stock:{folded}"), 0, 0), || {
                        let hit = trackstock::find(install, &id)?;
                        Some(trackstock::preview(install, &hit).unwrap_or_default())
                    })?
                }
            };
            Some((folded, art))
        };
    let mut rendered: Vec<_> = ordinary.into_par_iter().filter_map(&render).collect();
    rendered.extend(protected.into_iter().filter_map(render));
    rendered
        .into_iter()
        .flat_map(|(folded, art)| {
            want[&folded].iter().map(move |id| (id.clone(), art.clone())).collect::<Vec<_>>()
        })
        .collect()
}

#[cfg(test)]
mod card_art_tests {
    use super::*;

    fn entry(name: &str) -> library::LibraryEntry {
        library::LibraryEntry {
            name: name.into(),
            path: name.into(),
            folder: String::new(),
            size: 1,
            modified: 1,
            kind: "folder".into(),
            category: "tracks".into(),
            parent: None,
            secured: false,
            locked: false,
            prefix: None,
            stock: false,
        }
    }

    #[test]
    fn server_track_library_is_single_flight_and_reused_until_invalidated() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        use std::sync::{Arc, Barrier};

        let cache = Arc::new(TrackLibraryCache::default());
        let scans = Arc::new(AtomicUsize::new(0));
        let start = Arc::new(Barrier::new(3));
        let mut threads = Vec::new();
        for _ in 0..2 {
            let cache = Arc::clone(&cache);
            let scans = Arc::clone(&scans);
            let start = Arc::clone(&start);
            threads.push(std::thread::spawn(move || {
                start.wait();
                cache
                    .get_or_scan("mods\0mxb".into(), || {
                        scans.fetch_add(1, Ordering::SeqCst);
                        std::thread::sleep(std::time::Duration::from_millis(20));
                        Ok(TrackScan { active: vec![entry("Walnut")], ..Default::default() })
                    })
                    .unwrap()
            }));
        }
        start.wait();
        for thread in threads {
            assert_eq!(thread.join().unwrap().entries[0].name, "Walnut");
        }
        assert_eq!(scans.load(Ordering::SeqCst), 1, "concurrent consumers share one scan");

        cache
            .get_or_scan("mods\0mxb".into(), || {
                scans.fetch_add(1, Ordering::SeqCst);
                Ok(TrackScan::default())
            })
            .unwrap();
        assert_eq!(scans.load(Ordering::SeqCst), 1, "an unchanged sweep does no scan");

        cache.invalidate();
        cache
            .get_or_scan("mods\0mxb".into(), || {
                scans.fetch_add(1, Ordering::SeqCst);
                Ok(TrackScan { active: vec![entry("New Track")], ..Default::default() })
            })
            .unwrap();
        assert_eq!(scans.load(Ordering::SeqCst), 2, "install invalidation permits one rescan");
    }

    #[test]
    fn distinct_track_ids_share_one_folder_discovery_pass() {
        use std::sync::atomic::{AtomicUsize, Ordering};

        let mut entries = vec![entry("bundle-a.pkz"), entry("bundle-b.pkz"), entry("bundle-c.pkz")];
        for entry in &mut entries {
            // A directory is an ordinary readable source; nonexistent `.pkz` fixture paths
            // correctly look protected to the production guard and would skip discovery.
            entry.path = ".".into();
        }
        let folders = ["Track One", "Track Two", "Track Three"];
        let discoveries = AtomicUsize::new(0);
        let index = track_index(&entries, |_| {
            let n = discoveries.fetch_add(1, Ordering::SeqCst);
            Some(folders[n].into())
        });
        let snapshot = TrackLibrarySnapshot {
            entries,
            installed: index,
            parked: Vec::new(),
            inactive: Default::default(),
        };

        for id in ["track_one", "TRACKTWO", "Track Three"] {
            assert!(snapshot.find(id).is_some(), "{id} should use the prebuilt index");
        }
        assert_eq!(
            discoveries.load(Ordering::SeqCst),
            3,
            "N lookups must not repeat the one discovery pass over three entries",
        );
    }

    /// A track dropped into a category subfolder while the app is open changes that
    /// subfolder's mtime and nothing above it. The snapshot key has to notice.
    #[test]
    fn tree_stamp_sees_a_track_added_to_a_subfolder() {
        let root = std::env::temp_dir().join(format!("mxb-tree-stamp-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let sub = root.join("supercross");
        std::fs::create_dir_all(&sub).unwrap();
        let before = tree_stamp(&root);
        let root_mtime = std::fs::metadata(&root).unwrap().modified().unwrap();
        std::thread::sleep(std::time::Duration::from_millis(30));
        std::fs::write(sub.join("Fakey Mx - FMX - Somewhere.pkz"), b"x").unwrap();
        assert_eq!(
            std::fs::metadata(&root).unwrap().modified().unwrap(),
            root_mtime,
            "the top folder's own mtime does not move (the old cache key)",
        );
        assert_ne!(tree_stamp(&root), before, "the tree stamp does");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_dashed_server_name_finds_its_file_and_parked_tracks_are_inactive() {
        let mut nested = entry("Fakey Mx - FMX - Somewhere.pkz");
        nested.path = "supercross/Fakey Mx - FMX - Somewhere.pkz".into();
        let scan = TrackScan {
            active: vec![nested],
            parked: vec![
                (entry("Parked Park.pkz"), "mods/tracks/motocross/Parked Park.pkz".into()),
                // Parked AND active: the active copy wins, nothing to switch on.
                (entry("Fakey Mx - FMX - Somewhere.pkz"), "mods/tracks/x.pkz".into()),
            ],
        };
        let snapshot = TrackLibrarySnapshot::new(scan);
        // The en-dash spelling a catalogue uses folds the same as the file's hyphens.
        assert!(snapshot.find("Fakey Mx - FMX - Somewhere").is_some());
        assert!(snapshot.find("fakey mx – fmx – somewhere").is_some());
        assert!(snapshot.find_inactive("Fakey Mx - FMX - Somewhere").is_none());

        assert!(snapshot.find("Parked Park").is_none(), "parked is not installed");
        let (_, rel) = snapshot.find_inactive("parked_park").expect("parked is inactive");
        assert_eq!(rel, "mods/tracks/motocross/Parked Park.pkz");
        assert!(snapshot.find_inactive("Nowhere Raceway").is_none());
    }

    #[test]
    fn stamp_cache_bounds_entries_bytes_and_replaces_stale_stamps() {
        let cache = StampCache::new(2, 7);
        assert_eq!(cached(&cache, ("a".into(), 1, 1), || Some("aaa".into())), Some("aaa".into()));
        assert_eq!(cached(&cache, ("b".into(), 1, 1), || Some("bbb".into())), Some("bbb".into()));
        assert_eq!(cached(&cache, ("c".into(), 1, 1), || Some("ccc".into())), Some("ccc".into()));
        {
            let state = cache.state.lock().unwrap();
            assert!(state.entries.len() <= 2);
            assert!(state.bytes <= 7);
            assert!(!state.entries.contains_key(&("a".into(), 1, 1)), "oldest entry evicted");
        }

        cached(&cache, ("b".into(), 2, 2), || Some("bb".into()));
        let state = cache.state.lock().unwrap();
        assert!(!state.entries.contains_key(&("b".into(), 1, 1)), "old stamp removed");
        assert!(state.entries.contains_key(&("b".into(), 2, 2)));
    }

    #[test]
    fn stamp_cache_coalesces_concurrent_preview_work_and_keeps_misses() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        use std::sync::{Arc, Barrier};

        let cache = Arc::new(StampCache::new(4, 1024));
        let decodes = Arc::new(AtomicUsize::new(0));
        let start = Arc::new(Barrier::new(3));
        let mut threads = Vec::new();
        for _ in 0..2 {
            let cache = Arc::clone(&cache);
            let decodes = Arc::clone(&decodes);
            let start = Arc::clone(&start);
            threads.push(std::thread::spawn(move || {
                start.wait();
                cached(&cache, ("preview".into(), 1, 1), || {
                    decodes.fetch_add(1, Ordering::SeqCst);
                    std::thread::sleep(std::time::Duration::from_millis(20));
                    None
                })
            }));
        }
        start.wait();
        for thread in threads {
            assert_eq!(thread.join().unwrap(), None);
        }
        assert_eq!(decodes.load(Ordering::SeqCst), 1, "one decode serves concurrent callers");
        assert_eq!(
            cached(&cache, ("preview".into(), 1, 1), || {
                decodes.fetch_add(1, Ordering::SeqCst);
                Some("unexpected".into())
            }),
            None,
            "a negative preview is cached",
        );
        assert_eq!(decodes.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn every_spelling_of_an_installed_track_gets_its_art() {
        let root = std::env::temp_dir().join(format!("card-art-{}", std::process::id()));
        let track = root.join("Walnut");
        std::fs::create_dir_all(&track).unwrap();
        // Not a flat fill: a flat preview is rejected as implausible.
        image::RgbImage::from_fn(1600, 900, |x, y| image::Rgb([(x / 7) as u8, (y / 4) as u8, 40]))
            .save(track.join("preview.png"))
            .unwrap();
        let entry = library::LibraryEntry {
            name: "Walnut".into(),
            path: track.to_string_lossy().into_owned(),
            folder: String::new(),
            size: 1,
            modified: 1,
            kind: "folder".into(),
            category: "tracks".into(),
            parent: None,
            secured: false,
            locked: false,
            prefix: None,
            stock: false,
        };

        // Installed, spaced unlike the id the server sends, and with no picture.
        let bare = root.join("Farm 14");
        std::fs::create_dir_all(&bare).unwrap();
        let bare_entry = library::LibraryEntry {
            name: "Farm 14".into(),
            path: bare.to_string_lossy().into_owned(),
            ..entry.clone()
        };

        let art = track_previews(
            &[entry, bare_entry],
            "",
            vec![
                "walnut".into(),
                "WALNUT".into(),
                "Farm14".into(),
                "not_installed".into(),
            ],
        );
        std::fs::remove_dir_all(&root).ok();

        assert!(art["walnut"].starts_with("data:image/jpeg;base64,"));
        assert_eq!(art["walnut"], art["WALNUT"]);
        assert_eq!(art["Farm14"], "");
        assert!(!art.contains_key("not_installed"));
    }

    #[test]
    fn protected_tracks_match_their_filename_without_inner_folder_discovery() {
        let root = std::env::temp_dir().join(format!("card-art-secure-{}", std::process::id()));
        let protected = root.join("Secret Folder");
        let guid_locked = root.join("Guid Locked.pkz");
        let ordinary = root.join("Ordinary Folder");
        std::fs::create_dir_all(&protected).unwrap();
        std::fs::create_dir_all(&ordinary).unwrap();
        std::fs::write(&guid_locked, b"not a plain ZIP").unwrap();

        let entry = |name: &str, path: &std::path::Path, secured: bool| library::LibraryEntry {
            name: name.into(),
            path: path.to_string_lossy().into_owned(),
            folder: String::new(),
            size: 1,
            modified: 1,
            kind: if secured { "mxbsecure" } else { "folder" }.into(),
            category: "tracks".into(),
            parent: None,
            secured,
            locked: false,
            prefix: None,
            stock: false,
        };

        let secured_entry = entry("Protected Track.mxbsecure", &protected, true);
        let guid_entry = entry("Guid Locked.pkz", &guid_locked, false);
        let ordinary_entry = entry("bundle.pkz", &ordinary, false);
        assert!(protected_track_read_must_be_serial(&secured_entry));
        assert!(protected_track_read_must_be_serial(&guid_entry));
        assert!(!protected_track_read_must_be_serial(&ordinary_entry));

        let art = track_previews(
            &[secured_entry, guid_entry, ordinary_entry],
            "",
            vec![
                "ProtectedTrack".into(),
                "GuidLocked".into(),
                "SecretFolder".into(),
                "OrdinaryFolder".into(),
            ],
        );
        std::fs::remove_dir_all(&root).ok();

        assert_eq!(art["ProtectedTrack"], "", "the protected basename is enough to match");
        assert_eq!(art["GuidLocked"], "", "the GUID-locked basename is enough to match");
        assert!(
            !art.contains_key("SecretFolder"),
            "a protected entry must not expose its inner folder during the parallel scan"
        );
        assert_eq!(art["OrdinaryFolder"], "", "ordinary folder discovery still works");
    }
}

/// A track the player doesn't have, as the control plane knows it: the catalogue product, our
/// copy of its picture, and the price when it's sold.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct CatalogTrack {
    /// `"mods"` (mxb-mods.com) or `"shop"`.
    source: String,
    exact: bool,
    name: String,
    url: String,
    /// mxb-mods.com's post slug, which is what an install needs.
    slug: Option<String>,
    image: Option<String>,
    price: Option<CatalogPrice>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct CatalogPrice {
    currency: Option<String>,
    base: Option<f64>,
    sale: Option<f64>,
    free: bool,
}

/// What the control plane knows about tracks the player doesn't have.
///
/// Asked of our server rather than the catalogue sites: one server looking tracks up on its
/// own schedule, instead of every install asking mxb-mods.com the same questions. Ids it
/// hasn't looked up yet are left out and it goes to find them, so asking later fills them in.
#[tauri::command]
async fn server_track_catalog(
    tracks: Vec<String>,
) -> Result<std::collections::HashMap<String, CatalogTrack>, String> {
    #[derive(serde::Deserialize)]
    struct Resp {
        tracks: std::collections::HashMap<String, CatalogTrack>,
    }
    let ids: Vec<(&str, &str)> = tracks.iter().take(100).map(|t| ("id", t.as_str())).collect();
    if ids.is_empty() {
        return Ok(Default::default());
    }
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(20))
        .build()
        .map_err(|e| e.to_string())?;
    let resp: Resp = client
        .get(format!("{}/v1/tracks", paintsync::control_plane()))
        .query(&ids)
        .send()
        .await
        .and_then(|r| r.error_for_status())
        .map_err(|e| e.to_string())?
        .json()
        .await
        .map_err(|e| e.to_string())?;
    Ok(resp.tracks)
}

fn shop_guess(mut guess: TrackGuess, hit: mods::shop_catalog::ShopMod, exact: bool) -> TrackGuess {
    guess.source = "shop".into();
    guess.product_id = hit.id;
    guess.product_name = hit.title;
    guess.product_url = hit.url.unwrap_or_default();
    guess.product_image = hit.image.unwrap_or_default();
    // Same rule as the other catalogues: a name fold cannot downgrade a track found on disk.
    guess.exact = guess.exact || exact;
    guess
}

/// Keep mxb-mods as the source and install route for a free track, but borrow the Shop's
/// artwork when it knows the same track. Some creators publish a bare mxb-mods post beside the
/// paid or secured release, so returning as soon as the first catalogue matched left server rows
/// with no picture even though the Shop had the one players recognise.
async fn with_shop_track_art(
    app: &tauri::AppHandle,
    id: &str,
    words: &str,
    mut guess: TrackGuess,
) -> TrackGuess {
    let image = mods::shop_catalog::match_products(app, &[id.to_string()])
        .await
        .ok()
        .and_then(|hits| hits.into_iter().flatten().next())
        .filter(|hit| sells_tracks(&hit.category_names))
        .and_then(|hit| hit.image);

    let image = match image {
        Some(image) => Some(image),
        None => mods::shop_catalog::search(
            app,
            words,
            None,
            1,
            mods::shop_catalog::ShopSort::default(),
            false,
        )
        .await
        .ok()
        .and_then(|page| {
            best_track_hit(&id, page.items, |m| m.title.clone(), |m| {
                sells_tracks(&m.category_names)
            })
            .and_then(|(hit, _)| hit.image)
        }),
    };

    if let Some(image) = image {
        guess.product_image = image;
    }
    guess
}

/// Find the Shop product named plainly in a server title.
///
/// Operators usually bracket the actual pack title with decoration such as
/// `12 | OPEN OEM | 2026 ARL MX PRO Rotation 1 | CBRSERVERS.COM`. The Shop search is an
/// all-words search, so each `|`-delimited segment is queried on its own. A result is accepted
/// only when its complete compact title occurs in the full server name.
async fn shop_track_from_server_name(
    app: &tauri::AppHandle,
    server_name: &str,
) -> Option<mods::shop_catalog::ShopMod> {
    let compact = compact_track_name(server_name);
    if compact.is_empty() {
        return None;
    }
    for query in server_name.split('|').map(str::trim).filter(|part| !part.is_empty()) {
        let Ok(page) = mods::shop_catalog::search(
            app,
            query,
            None,
            1,
            mods::shop_catalog::ShopSort::default(),
            false,
        )
        .await
        else {
            continue;
        };
        if let Some(hit) = page.items.into_iter().find(|item| {
            sells_tracks(&item.category_names) && title_in_server_name(&compact, &item.title)
        }) {
            return Some(hit);
        }
    }
    None
}

fn compact_track_name(value: &str) -> String {
    value
        .chars()
        .filter(|ch| ch.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

fn title_in_server_name(compact_server_name: &str, product_title: &str) -> bool {
    let compact_title = compact_track_name(product_title);
    !compact_title.is_empty() && compact_server_name.contains(&compact_title)
}

/// Find an exact Shop title expressed by a server's internal folder id.
async fn shop_track_from_server_id(
    app: &tauri::AppHandle,
    id: &str,
) -> Option<mods::shop_catalog::ShopMod> {
    let queries = shop_queries_for_server_id(id);
    if queries.is_empty() {
        return None;
    }
    let canonical_id = canonical_server_track_name(id);
    for query in queries {
        let Ok(page) = mods::shop_catalog::search(
            app,
            &query,
            None,
            1,
            mods::shop_catalog::ShopSort::default(),
            false,
        )
        .await
        else {
            continue;
        };
        if let Some(hit) = page.items.into_iter().find(|item| {
            sells_tracks(&item.category_names)
                && shop_title_matches_server_id(&canonical_id, &item.title)
        }) {
            return Some(hit);
        }
    }
    None
}

fn shop_title_matches_server_id(canonical_id: &str, title: &str) -> bool {
    let canonical_title = canonical_server_track_name(title);
    if canonical_id.is_empty() || canonical_title.is_empty() {
        return false;
    }
    // Most folder ids include the venue, so the product title must appear in the id. ARL SX
    // rotation ids are the exception: `2026_ARLSX_RD09` names a unique season/series/round
    // but omits Indianapolis. A title beginning with that complete round identity is equally
    // exact, while the round marker prevents a broad prefix such as `2026 ARL SX` matching.
    //
    // Both comparisons are on compact strings, so a number has to be matched whole: `round1`
    // is a string prefix of `round17`, and that is how `2026_ARLSX_RD01_PRO` was once
    // "exactly" `2026 SPX ARL SX ROUND 17`.
    contains_whole_numbers(canonical_id, &canonical_title)
        || (canonical_id.contains("round")
            && canonical_title.starts_with(canonical_id)
            && !splits_a_number(&canonical_title, 0, canonical_id.len()))
}

/// Whether `needle` occurs in `hay` somewhere that doesn't cut a number in two.
fn contains_whole_numbers(hay: &str, needle: &str) -> bool {
    !needle.is_empty()
        && hay
            .match_indices(needle)
            .any(|(at, _)| !splits_a_number(hay, at, at + needle.len()))
}

/// Whether `hay[start..end]` begins or ends in the middle of a run of digits.
fn splits_a_number(hay: &str, start: usize, end: usize) -> bool {
    let digit = |c: Option<char>| c.is_some_and(|c| c.is_ascii_digit());
    let inside_first = hay[start..end].chars().next();
    let inside_last = hay[start..end].chars().next_back();
    let before = hay[..start].chars().next_back();
    let after = hay[end..].chars().next();
    (digit(inside_first) && digit(before)) || (digit(inside_last) && digit(after))
}

fn shop_queries_for_server_id(id: &str) -> Vec<String> {
    let mut words: Vec<String> = fold_name(id)
        .split_whitespace()
        .map(str::to_string)
        .collect();
    // `Pro` describes the server's class, not the product name; keeping it makes the Shop's
    // all-words search reject the actual course page.
    if words.last().is_some_and(|word| word == "pro") {
        words.pop();
    }
    if words.is_empty() {
        return Vec::new();
    }

    // Folder ids compact a series and its round (`ARLSX_RD09`), whereas the Shop spells the
    // same product `ARL SX ROUND 09`. Ask both forms: catalog search deliberately requires
    // every term, so either spelling by itself otherwise filters the product out.
    let split_series = split_shop_series_words(&words);
    let round_words = shop_round_words(&words);
    let split_series_round = shop_round_words(&split_series);
    let split_series_spaced_round = shop_spaced_round_words(&split_series);

    let mut queries = Vec::new();
    for candidate in [
        words.clone(),
        normalized_track_words(&words),
        split_series,
        round_words,
        split_series_round,
        split_series_spaced_round,
    ] {
        let query = candidate.join(" ");
        if !queries.contains(&query) {
            queries.push(query);
        }
    }
    queries
}

fn canonical_server_track_name(value: &str) -> String {
    let words = fold_name(value)
        .split_whitespace()
        // Shop publishes the 2026 SX rounds under its SPX collection, while dedicated servers
        // use the same ARL SX folder ids without that store-only marker.
        .filter(|word| !matches!(*word, "pro" | "spx"))
        .map(str::to_string)
        .collect::<Vec<_>>();
    shop_round_words(&words).concat()
}

fn canonical_track_token(token: &str) -> String {
    let Some(number) = token.strip_prefix("rd").filter(|number| !number.is_empty()) else {
        return token.to_string();
    };
    let Ok(number) = number.parse::<u32>() else {
        return token.to_string();
    };
    format!("rd{number}")
}

fn normalized_track_words(words: &[String]) -> Vec<String> {
    words
        .iter()
        .map(|word| canonical_track_token(word))
        .collect()
}

fn split_shop_series_words(words: &[String]) -> Vec<String> {
    words
        .iter()
        .flat_map(|word| match word.as_str() {
            "arlmx" => vec!["arl".to_string(), "mx".to_string()],
            "arlsx" => vec!["arl".to_string(), "sx".to_string()],
            "arlfinals" => vec!["arl".to_string(), "finals".to_string()],
            _ => vec![word.clone()],
        })
        .collect()
}

/// Rewrite both the short server form (`RD09`) and Shop's prose form (`ROUND 09`) to a
/// shared pair of tokens. Keeping the number separate retains a useful Shop search query while
/// `canonical_server_track_name` joins it for an exact id/title comparison.
fn shop_round_words(words: &[String]) -> Vec<String> {
    let mut normalized = Vec::with_capacity(words.len());
    let mut index = 0;
    while let Some(word) = words.get(index) {
        let number = word
            .strip_prefix("rd")
            .filter(|number| !number.is_empty())
            .and_then(|number| number.parse::<u32>().ok());
        if let Some(number) = number {
            normalized.push("round".to_string());
            normalized.push(number.to_string());
            index += 1;
        } else if matches!(word.as_str(), "rd" | "round") {
            if let Some(number) = words
                .get(index + 1)
                .and_then(|number| number.parse::<u32>().ok())
            {
                normalized.push("round".to_string());
                normalized.push(number.to_string());
                index += 2;
            } else {
                normalized.push(word.clone());
                index += 1;
            }
        } else {
            normalized.push(word.clone());
            index += 1;
        }
    }
    normalized
}

/// The Shop has used both `RD2` and `RD 02` in product titles. This spelling covers the
/// latter while preserving the same normalized number as the other round aliases.
fn shop_spaced_round_words(words: &[String]) -> Vec<String> {
    words
        .iter()
        .flat_map(|word| {
            word.strip_prefix("rd")
                .filter(|number| !number.is_empty())
                .and_then(|number| number.parse::<u32>().ok())
                .map(|number| vec!["rd".to_string(), number.to_string()])
                .unwrap_or_else(|| vec![word.clone()])
        })
        .collect()
}

/// The best answer a catalogue page has to a track id, and whether it is a match rather than
/// a resemblance.
///
/// Not simply the first item. A catalogue asked for "forest" hands back everything it holds
/// that mentions the word, ordered by its own idea of relevance — which on mxb-mods put
/// "Senderville Snowcross Showdown" above the track actually named that. Taking the first row
/// is how a server on a track nobody sells came to be advertised as a product.
fn best_track_hit<T>(
    id: &str,
    items: Vec<T>,
    title: impl Fn(&T) -> String,
    eligible: impl Fn(&T) -> bool,
) -> Option<(T, bool)> {
    let mut resembles = None;
    for item in items {
        if !eligible(&item) {
            continue;
        }
        match name_answers(id, &title(&item)) {
            // An outright match ends it — nothing later in the page can beat it.
            Some(true) => return Some((item, true)),
            Some(false) if resembles.is_none() => resembles = Some(item),
            _ => {}
        }
    }
    resembles.map(|item| (item, false))
}

/// Whether a catalogue title answers to a track id: `Some(true)` for the same name folded,
/// `Some(false)` for a resemblance worth offering as a guess, `None` for a title that merely
/// happens to share a word with it.
///
/// A resemblance has to carry **every** word of the id, and the id has to account for at least
/// half of the title. The second half of that is what does the work: "forest" is in "Forest MX"
/// (one word of two) and also in "Club Forest Racing Park Winter Edition" (one of six), and
/// only the first is plausibly the same track.
fn name_answers(id: &str, title: &str) -> Option<bool> {
    let (want, got) = (fold_name(id), fold_name(title));
    if want.is_empty() || got.is_empty() {
        return None;
    }
    if want == got || want.replace(' ', "") == got.replace(' ', "") {
        return Some(true);
    }
    // A different number, year or edition is a different track: `Walnut 1` is not `Walnut 2`,
    // and a title carrying a version the id lacks (or the reverse) is not the same one.
    if version_of(id) != version_of(title) {
        return None;
    }
    // Zero padding is not a difference: `RD01` and `RD1` are the same round.
    let unpadded = |w: &str| -> String {
        if !w.is_empty() && w.bytes().all(|b| b.is_ascii_digit()) {
            match w.trim_start_matches('0') {
                "" => "0".into(),
                t => t.into(),
            }
        } else {
            w.into()
        }
    };
    let (want, got) = (split_digits(id), split_digits(title));
    let wanted: Vec<String> = want.split(' ').map(unpadded).collect();
    let have: Vec<String> = got.split(' ').map(unpadded).collect();
    if wanted == have {
        return Some(true);
    }
    if !wanted.iter().all(|w| have.contains(w)) {
        return None;
    }
    (wanted.len() * 2 >= have.len()).then_some(false)
}

/// `fold_name`, with letters and digits also parted: `walnut2` is `walnut 2`.
fn split_digits(raw: &str) -> String {
    let mut spaced = String::with_capacity(raw.len() + 4);
    let mut prev: Option<char> = None;
    for c in raw.chars() {
        if let Some(p) = prev {
            if (p.is_alphabetic() && c.is_numeric()) || (p.is_numeric() && c.is_alphabetic()) {
                spaced.push(' ');
            }
        }
        spaced.push(c);
        prev = Some(c);
    }
    fold_name(&spaced)
}

/// The version tokens of a name, in order: every number (`2`, `02`, `2026`, and the 2 of `v2`
/// or `mk2`) and the roman numerals II to IX. Trailing zeros after another number are dropped
/// (`Walnut 1.0` is `1`), and so is zero padding (`RD01` is `RD1`). Mirrors the control
/// plane's `versionOf`, so the app and the server agree on which tracks are different.
fn version_of(raw: &str) -> Vec<String> {
    let folded = split_digits(raw);
    let mut out: Vec<String> = Vec::new();
    for (i, w) in folded.split(' ').enumerate() {
        if !w.is_empty() && w.chars().all(|c| c.is_ascii_digit()) {
            out.push(w.trim_start_matches('0').to_string());
        } else if i > 0 {
            let n = match w {
                "ii" => "2",
                "iii" => "3",
                "iv" => "4",
                "vi" => "6",
                "vii" => "7",
                "viii" => "8",
                "ix" => "9",
                _ => continue,
            };
            out.push(n.to_string());
        }
    }
    while out.len() > 1 && out.last().is_some_and(|v| v.is_empty()) {
        out.pop();
    }
    out
}

/// Whether a product's categories say it is a track. An empty list is allowed through: a
/// catalogue that told us nothing about a product shouldn't be able to silence the guess.
fn sells_tracks(categories: &[String]) -> bool {
    categories.is_empty()
        || categories.iter().any(|c| c.to_ascii_lowercase().contains("track"))
}

#[cfg(test)]
mod numbered_track_tests {
    use super::{name_answers, version_of};

    /// mxb-mods' free "Walnut 1.0" must never answer a server running the paid "Walnut 2".
    #[test]
    fn a_different_number_is_a_different_track() {
        assert_eq!(name_answers("walnut2", "Walnut 1.0"), None);
        assert_eq!(name_answers("Walnut_2", "Walnut 1"), None);
        assert_eq!(name_answers("walnut", "Walnut 1"), None);
        assert_eq!(name_answers("walnut2", "Walnut 2"), Some(true));
        assert_eq!(name_answers("walnut1", "Walnut 1.0"), Some(false));
        assert_eq!(name_answers("fox_raceway_2023", "Fox Raceway 2026"), None);
        assert_eq!(name_answers("fox_raceway", "Fox Raceway 2026"), None);
        assert_eq!(name_answers("hangtown_v2", "Hangtown"), None);
        assert_eq!(name_answers("hangtown_ii", "Hangtown III"), None);
        assert_eq!(name_answers("2026_ARLMX_RD01_PALA", "2026 ARLMX RD2 PALA"), None);
        assert_eq!(name_answers("2026_ARLMX_RD01_PALA", "2026 ARLMX RD1 PALA"), Some(true));
        // Unchanged behaviour for names without a version.
        assert_eq!(name_answers("forest", "Forest MX"), Some(false));
        assert_eq!(name_answers("forest", "Club Forest Racing Park Winter Edition"), None);
        assert_eq!(name_answers("Farm14", "Farm 14"), Some(true));
    }

    #[test]
    fn versions_read_the_same_however_spelled() {
        assert_eq!(version_of("walnut2"), ["2"]);
        assert_eq!(version_of("Walnut 2.0"), ["2"]);
        assert_eq!(version_of("Walnut II"), ["2"]);
        assert_eq!(version_of("RD01"), ["1"]);
        assert!(version_of("Walnut").is_empty());
    }
}

#[cfg(test)]
mod server_title_art_tests {
    use super::{
        canonical_server_track_name, compact_track_name, shop_queries_for_server_id,
        shop_title_matches_server_id, title_in_server_name,
    };

    #[test]
    fn finds_a_complete_shop_title_inside_a_decorated_server_name() {
        let server_name =
            compact_track_name("12 | OPEN OEM | 2026 ARL MX PRO Rotation 1 | CBRSERVERS.COM");
        assert!(title_in_server_name(&server_name, "2026 ARL MX PRO"));
        assert!(!title_in_server_name(&server_name, "2026 ARL MX PRO X"));
    }

    #[test]
    fn matches_a_shop_round_to_its_server_folder_id() {
        let id = "2026_ARLMX_RD01_PALA_Pro";
        assert_eq!(
            shop_queries_for_server_id(id),
            [
                "2026 arlmx rd01 pala",
                "2026 arlmx rd1 pala",
                "2026 arl mx rd01 pala",
                "2026 arlmx round 1 pala",
                "2026 arl mx round 1 pala",
                "2026 arl mx rd 1 pala",
            ]
        );
        assert!(canonical_server_track_name(id).contains(&canonical_server_track_name(
            "2026 ARLMX RD1 - PALA"
        )));
        assert!(!canonical_server_track_name(id).contains(&canonical_server_track_name(
            "2026 ARLMX RD2 - RANCHO CORDOVA"
        )));
    }

    #[test]
    fn matches_an_sx_shop_round_to_its_compact_server_id() {
        let id = "2026_ARLSX_RD09";
        assert_eq!(
            shop_queries_for_server_id(id),
            [
                "2026 arlsx rd09",
                "2026 arlsx rd9",
                "2026 arl sx rd09",
                "2026 arlsx round 9",
                "2026 arl sx round 9",
                "2026 arl sx rd 9",
            ]
        );
        assert!(shop_title_matches_server_id(
            &canonical_server_track_name(id),
            "2026 SPX ARL SX ROUND 09"
        ));
        assert!(shop_title_matches_server_id(
            &canonical_server_track_name("2026_ARLSX_RD13"),
            "2026 SPX ARL SX ROUND 13"
        ));
        assert!(!shop_title_matches_server_id(
            &canonical_server_track_name(id),
            "2026 ARL SX ROUND 10 - DETROIT"
        ));
    }

    #[test]
    fn matches_the_shop_sx_and_finals_catalog_spellings() {
        assert!(shop_title_matches_server_id(
            &canonical_server_track_name("2026_ARLSX_RD14"),
            "2026 SPX ARL SX ROUND 14"
        ));
        assert_eq!(
            shop_queries_for_server_id("2026_ARLFINALS_RD02_PRO"),
            [
                "2026 arlfinals rd02",
                "2026 arlfinals rd2",
                "2026 arl finals rd02",
                "2026 arlfinals round 2",
                "2026 arl finals round 2",
                "2026 arl finals rd 2",
            ]
        );
        assert!(shop_title_matches_server_id(
            &canonical_server_track_name("2026_ARLFINALS_RD02_PRO"),
            "2026 ARL FINALS RD 02"
        ));
    }

    /// A round number is matched whole. `round1` is a string prefix of `round17`, which once
    /// made a server on round 1 read as the round 17 product (and the panel offer to join a
    /// track the player didn't have).
    #[test]
    fn round_one_is_not_round_seventeen() {
        let rd01 = canonical_server_track_name("2026_ARLSX_RD01_PRO");
        assert!(!shop_title_matches_server_id(&rd01, "2026 SPX ARL SX ROUND 17"));
        assert!(!shop_title_matches_server_id(&rd01, "2026 SPX ARL SX ROUND 10"));
        assert!(shop_title_matches_server_id(&rd01, "2026 SPX ARL SX ROUND 01"));
        assert!(shop_title_matches_server_id(&rd01, "2026 SPX ARL SX ROUND 1 - Fakeville"));
        // The other direction: an id on round 17 must not contain a round 1 title.
        let rd17 = canonical_server_track_name("2026_ARLMX_RD17_FAKEVILLE_Pro");
        assert!(!shop_title_matches_server_id(&rd17, "2026 ARLMX RD1"));
        assert!(shop_title_matches_server_id(&rd17, "2026 ARLMX RD17 - FAKEVILLE"));
    }
}

// Lowercase and reduce everything that isn't alphanumeric to a single space, so an internal
// id (`mmx_supercross`) and a folder or product name ("MMX Supercross") fold together. The
// same rule the shop catalogue and core's track matching use.
use mxb_core::trackstock::fold as fold_name;

/// Which GUID the Ranked tab will ask about, and where it came from.
#[derive(Debug, Clone, Default, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct RankedIdentity {
    /// Empty when we have nothing to go on and the player has to type one.
    guid: String,
    /// `"steam"` when it was derived from the signed-in Steam account, `"manual"` when the
    /// player typed it. The tab says which, because a wrong-but-plausible GUID would
    /// otherwise show somebody else's season with no clue why.
    source: String,
    /// What the Steam account WOULD give, when a typed one is winning. Reported so the tab
    /// can offer to go back to it: a GUID entered once shadows the sign-in for ever
    /// afterwards, silently, which reads as Ranked ignoring the account.
    steam_guid: String,
}

/// The GUID this machine's profile lives under.
///
/// Whose season the tab shows is decided in this order, and the order is the point:
///
/// 1. A GUID typed by hand — a copy bought direct from PiBoSo, or a friend being looked up.
///    Someone who typed one meant it.
/// 2. **The Steam account this app is signed in as.** That sign-in is verified by Valve and
///    the account's GUID is pinned from it, so it is the identity the player actually chose
///    rather than whichever account the Steam client on this machine was last opened with.
/// 3. The Steam client on this machine, as a fallback for an install that has never signed in.
///
/// A Steam copy therefore needs no setup at all either way: MX Bikes' GUID is `FF` + the
/// SteamID64, so knowing the account is knowing the GUID.
#[tauri::command]
async fn ranked_identity(app: tauri::AppHandle) -> RankedIdentity {
    let cfg = config::load_or_detect(&app).unwrap_or_default();
    let typed = ranked::normalise_guid(&cfg.ranked_guid);
    // Worked out even when a typed one wins, so the tab can say "that is not your Steam
    // account" and offer the swap in one click.
    let from_steam = match signed_in_guid(&app, &cfg).await {
        Some(guid) => Some(guid),
        None => ranked::local_guid(),
    };
    if let Some(guid) = typed {
        return RankedIdentity {
            guid,
            source: "manual".into(),
            steam_guid: from_steam.unwrap_or_default(),
        };
    }
    match from_steam {
        Some(guid) => RankedIdentity {
            guid: guid.clone(),
            source: "steam".into(),
            steam_guid: guid,
        },
        None => RankedIdentity::default(),
    }
}

/// The GUID of the Steam account this app is signed in as, or `None` when it isn't signed in.
///
/// Usually free: the sign-in pins the derived GUID on the account and [`identity`] keeps a copy
/// in `cp_guid`, so the answer is already on disk and works offline. The request is only for the
/// install that has signed in but never claimed — and if it fails, the caller falls through to
/// the local Steam read rather than the tab going blank over one unreachable endpoint.
async fn signed_in_guid(app: &tauri::AppHandle, cfg: &config::AppConfig) -> Option<String> {
    if let Some(guid) = ranked::normalise_guid(&cfg.cp_guid) {
        return Some(guid);
    }
    if cfg.cp_token.trim().is_empty() {
        return None;
    }
    let steam_id = gate::steam_link_status(app).await.ok().flatten()?;
    ranked::guid_from_steam_id64(&steam_id)
}

/// One rider's rank, season standings and last 50 races, read off mxb-ranked.com.
///
/// `guid` names whose — omit it for this machine's own. There is no sign-in: the profile is
/// public and server-rendered, so this is one request and no account. See [`ranked`].
#[tauri::command]
async fn ranked_profile(
    app: tauri::AppHandle,
    guid: Option<String>,
) -> Result<ranked::RankedProfile, String> {
    let asked = guid.unwrap_or_default();
    let guid = match ranked::normalise_guid(&asked) {
        Some(g) => g,
        // Not "invalid": an empty argument is the tab asking for the player's own.
        None if asked.trim().is_empty() => ranked_identity(app).await.guid,
        None => return Err(format!("{asked} isn't an MX Bikes GUID")),
    };
    if guid.is_empty() {
        return Err("No MX Bikes GUID — sign into Steam, or enter your GUID.".into());
    }
    ranked::fetch(&guid).await
}

/// Remember a hand-entered MXB Ranked GUID, or clear it with an empty string.
///
/// Only players whose copy didn't come from Steam need this — everyone else's GUID is derived
/// — so a value that isn't a GUID is refused here rather than silently showing an empty
/// profile for ever.
#[tauri::command]
fn set_ranked_guid(app: tauri::AppHandle, guid: String) -> Result<(), String> {
    let cleaned = if guid.trim().is_empty() {
        String::new()
    } else {
        ranked::normalise_guid(&guid).ok_or_else(|| format!("{guid} isn't an MX Bikes GUID"))?
    };
    let mut cfg = config::load(&app).unwrap_or_default();
    cfg.ranked_guid = cleaned;
    config::save(&app, &cfg).map_err(|e| format!("{e:#}"))
}


/// The list the Servers tab paints while the real one is being fetched.
///
/// A sweep is a Steam sign-in, a master login and a datagram to every server that answers, and
/// until all of it lands the tab has nothing on it. It has this instead: the rows from this
/// install's own last sweep, kept in the server book, which is the right answer for anybody
/// who has opened the tab before and is free.
///
/// A fresh install has no last sweep, and that is exactly the person least able to wait — so
/// the shared snapshot stands in, which is the same list somebody else's app read from the
/// master a minute ago. See [`roster`] for what makes that safe to take.
///
/// Never an error: everything here is an optimisation on top of a fetch that is happening
/// anyway, and a failure is simply the spinner the tab used to have.
#[tauri::command]
async fn cached_master_servers(app: tauri::AppHandle) -> CachedServers {
    // The beat has usually just been round, and what it left is fresher than anything on disk.
    // Never a sweep of its own: this runs while the tab is drawing, and the whole point of it is
    // that it answers at once.
    if let Some(list) = serverwatch::warm_list() {
        if !list.servers.is_empty() {
            return list;
        }
    }

    let (servers, as_of) = serverbook::last_sweep(&serverbook::load(&app));
    let mine = (!servers.is_empty())
        .then(|| CachedServers { servers, as_of, source: serverwatch::SOURCE_LOCAL.into() });

    // Whichever is newer, rather than ours first. A list this install swept last Tuesday is
    // worse than one another rider's app read a minute ago, and on a machine that has never run
    // MX Bikes there is no list of our own to be had at all.
    let shared = roster::snapshot().await.map(|(servers, as_of)| CachedServers {
        servers,
        as_of,
        source: serverwatch::SOURCE_SHARED.into(),
    });
    match (mine, shared) {
        (Some(mine), Some(shared)) => {
            if shared.as_of > mine.as_of {
                shared
            } else {
                mine
            }
        }
        (Some(mine), None) => mine,
        (None, Some(shared)) => shared,
        (None, None) => CachedServers::default(),
    }
}

/// The live MX Bikes server list, as the game's WORLD browser sees it.
///
/// All the work — the master-server protocol, the Steam auth ticket, the parsing — lives in
/// the local-only `worldnet` module. Without it (the public tree, or a build that never had
/// the file) the tab still exists but says the browser isn't included, rather than failing
/// opaquely.
///
/// The sweep itself, and the list it leaves behind, live in [`serverwatch`]: the app has been
/// sweeping on a beat since it started, so opening the tab usually costs nothing at all.
///
/// The answer says where it came from. A machine with no MX Bikes on it can't sweep at all, and
/// gets the pooled list every other app has been feeding — labelled `shared`, with the moment it
/// was true, so the tab draws its age rather than passing it off as live.
#[tauri::command]
async fn list_master_servers(app: tauri::AppHandle) -> Result<CachedServers, String> {
    serverwatch::list(app).await
}

#[tauri::command]
fn set_server_browser_active(active: bool) {
    serverwatch::set_active(active);
}

/// What every other app is seeing of the master server, right now.
///
/// The Servers tab asks after a failed fetch, and only then. One machine failing knows nothing
/// — that is the whole reason `connection timeout` sends people to reinstall a working game —
/// and one machine failing while twenty others are fine, or alongside twenty others, knows
/// exactly what to tell the player. `None` when the control plane couldn't be asked, which the
/// banner renders as the plain failure it was already going to show.
#[tauri::command]
async fn master_status() -> Option<masterstatus::MasterStatus> {
    masterstatus::fetch(std::time::Duration::from_secs(8)).await
}

/// Close the game's half-open master session, so its own server browser works again.
///
/// The in-game browser says `connection timeout` for the rest of a session after you leave a
/// server: the game's master login is left half-open and its opener refuses to send anything
/// while it stays that way. FrostMod recognises that state and clears it unprompted — this is
/// the manual half, for the cases its rule deliberately sits out (a run that never managed a
/// login, or one that has used up its automatic resets).
///
/// Withheld rather than sent to a FrostMod too old to know the verb: it would drop it silently
/// and the button would report success for nothing.
#[tauri::command]
async fn reset_server_browser(app: tauri::AppHandle) -> frostmod::CommandOutcome {
    let tag = frostmod_manage::installed_version(&app);
    if !frostmod::server_browser_reset_supported(tag.as_deref()) {
        return frostmod::CommandOutcome::Withheld;
    }
    frostmod::signal_reset_server_browser()
}

/// Check this machine's side of the connection, end to end, and say whose problem it is.
///
/// The button under a failed server list. It walks outwards from the machine — internet, the
/// master's name, outbound UDP, our own fetch — and finishes with what everyone else is
/// seeing, because that last one is the only check that can overturn the others.
#[tauri::command]
async fn connection_selftest(app: tauri::AppHandle) -> masterstatus::SelfTest {
    let out = serverwatch::master_list(app.clone()).await;
    let outcome = match &out {
        Ok((_, outcome)) => outcome.clone(),
        Err(e) => masterstatus::MasterOutcome::Failed(e.clone()),
    };
    masterstatus::report(&app, &outcome);
    masterstatus::self_test(app, &outcome, out.ok().map(|(list, _)| list.len())).await
}

/// Put a server on the shared address book deliberately, as its own operator.
///
/// The Servers tab already contributes every address a sweep turned up, and the control plane
/// holds each one back until distinct networks have independently seen it — which is what makes
/// an anonymous write safe to hand back to thousands of apps. This is the way round that for the
/// server two strangers will never happen to report: one nobody has found yet, or a private one
/// that was never in the master's list to be seen in. The account is what stands in for the
/// corroboration, so unlike a sighting it is recorded against somebody.
///
/// Returns the address as it was actually stored — normalised, with the default port filled in —
/// so the dialog can show what it registered rather than what was typed.
#[tauri::command]
async fn register_server_address(app: tauri::AppHandle, address: String) -> Result<String, String> {
    roster::register_mine(&app, &address).await
}

/// Ask one server about itself, right now.
///
/// The detail panel used to format whatever the list happened to hold, which on a busy evening
/// is minutes old — the rider count, the session and the track are all things that move while
/// somebody reads the row. `GETINFO` costs one datagram and no account, so the panel asks.
#[tauri::command]
async fn probe_server(address: String) -> Result<WorldServer, String> {
    serverwatch::probe(address).await
}

/// Is MX Bikes running? Polled by the sidebar so Play can show the live state.
#[tauri::command]
fn game_running() -> bool {
    gameproc::is_game_running()
}

/// Bring the running game's window to the front.
///
/// Exists because the app launches the game itself, which leaves it *behind* the app's own
/// window — so "the game is already running" reads as a lie to a player looking at our UI
/// with no MX Bikes in sight. Showing them the game they already have open is a better
/// answer than telling them it exists.
///
/// Best-effort: Windows only grants foreground rights to the process that owns the last
/// input, which we do here because the player just clicked our button. A refused activation
/// returns `false` and leaves them one alt-tab away.
#[tauri::command]
fn focus_game() -> bool {
    gameproc::focus_game()
}

/// Installed bikes with their class, for the garage bike-switch UI. The frontend
/// filters this to the current race's class before offering a swap.
#[tauri::command]
async fn garage_scan_bikes(app: tauri::AppHandle) -> Result<Vec<bikeswap::BikeIdentity>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
        Ok(bikeswap::scan_installed_bikes(&cfg.mods_path))
    })
    .await
    .map_err(|e| format!("garage_scan_bikes task failed: {e}"))?
}

/// Ask FrostMod to swap the active bike (offline, in-garage). FrostMod enforces the
/// offline/in-garage guard; this only sends the request.
#[tauri::command]
fn garage_swap_bike(bike_id: String) -> frostmod::CommandOutcome {
    frostmod::signal_swap_bike(&bike_id)
}

#[tauri::command]
async fn frostmod_status(app: tauri::AppHandle) -> FrostmodStatus {
    frostmod_manage::status(&app).await
}

#[tauri::command]
async fn frostmod_install(
    app: tauri::AppHandle,
    _state: State<'_, FrostmodProcess>,
) -> Result<InstallReport, String> {
    let report = frostmod_manage::install(&app)
        .await
        .map_err(|e| format!("{e:#}"))?;

    usage::track("frostmod.install");
    Ok(report)
}

/// Install a Visual C++ runtime `frostmod_status` reported missing.
///
/// Raises a UAC prompt — Microsoft's redistributables require admin, and only the shell
/// can ask. A declined prompt comes back as `cancelled`, not an error, so the UI can fall
/// back to handing over the download link instead of reading as broken.
/// Install every Visual C++ runtime this machine is short of, and sweep the game folder for
/// the loose `msvcr90.dll` older builds of this app left there.
///
/// Deliberately not gated on `frostmod_status` having reported anything missing. The
/// machine this exists for reported everything present and still couldn't start the game,
/// so a repair reachable only from the warning bar would never have run there.
#[tauri::command]
async fn frostmod_repair_runtimes(app: tauri::AppHandle) -> vcruntime::RepairReport {
    vcruntime::repair(&app, game_dir_for_runtimes(&app).as_deref()).await
}

/// Move a loose `msvcr90.dll` beside the game exe out of the loader's way.
///
/// The player-consented counterpart to the sweep, which only ever deletes a copy this app
/// made. Reachable only once `frostmod_status` has reported a `foreign` or `locked` stray,
/// because that report is what put the file in front of them to agree to.
#[tauri::command]
async fn frostmod_clear_stray_msvcr90(app: tauri::AppHandle) -> Result<String, String> {
    let Some(dir) = game_dir_for_runtimes(&app) else {
        return Err("No game folder is set, so there's nowhere to look.".into());
    };
    vcruntime::disable_stray_msvcr90(&dir)
        .map(|p| p.display().to_string())
        .map_err(|e| format!("{e:#}"))
}

/// Where the active title is installed, or `None` when we don't know.
///
/// `install_dir` hands back an empty string for "unset", which must not become the path
/// `""` — every runtime path that touches the game folder needs the same guard.
fn game_dir_for_runtimes(app: &tauri::AppHandle) -> Option<std::path::PathBuf> {
    config::load(app)
        .ok()
        .map(|c| c.install_dir())
        .filter(|d| !d.trim().is_empty())
        .map(std::path::PathBuf::from)
}

/// Microsoft's download page links for every runtime, so the UI can always offer the
/// manual route — the backstop for a declined UAC prompt or a PC that can't reach
/// `aka.ms`.
#[tauri::command]
fn runtime_downloads() -> Vec<(vcruntime::Runtime, &'static str, &'static str)> {
    vcruntime::Runtime::ALL
        .into_iter()
        .map(|r| (r, r.label(), r.url()))
        .collect()
}

#[tauri::command]
async fn frostmod_install_runtime(
    app: tauri::AppHandle,
    runtime: vcruntime::Runtime,
) -> Result<vcruntime::InstallOutcome, String> {
    // The game folder is part of the VC90 answer — a private assembly can sit there — so
    // the post-install re-check has to be asked the same question the banner was.
    let game_dir = game_dir_for_runtimes(&app);
    vcruntime::install(&app, runtime, game_dir.as_deref())
        .await
        .map_err(|e| format!("{e:#}"))
}

#[tauri::command]
fn frostmod_start(app: tauri::AppHandle, state: State<FrostmodProcess>) -> Result<bool, String> {
    frostmod_manage::start(&app, &state).map_err(|e| format!("{e:#}"))
}

/// Stop FrostMod now, whoever started it — ours to kill or not. `false` means it's still
/// running (elevated, or another user's), which the UI reports rather than papering over.
///
/// Async for the same reason as `set_mods_path`: a sync command runs on the UI thread, and
/// this one waits out the moment between the kill and the process actually going.
#[tauri::command]
async fn frostmod_stop(
    app: tauri::AppHandle,
    state: State<'_, FrostmodProcess>,
) -> Result<bool, String> {
    Ok(frostmod_manage::stop_running(&app, &state))
}

/// Game Integration on or off. For a plugin-only FrostMod this is also what installs or
/// removes the plugin — there is no process for the switch to start or stop.
///
/// Async so the plugin copy, which touches the game folder and on Linux looks up the Proton
/// prefix, stays off the UI thread.
#[tauri::command]
async fn set_auto_run_frostmod(app: tauri::AppHandle, enabled: bool) -> Result<(), String> {
    let mut cfg = config::load(&app).unwrap_or_default();
    cfg.auto_run_frostmod = enabled;
    config::save(&app, &cfg).map_err(|e| format!("{e:#}"))?;
    frostmod_manage::integration_changed(&app, &cfg);
    Ok(())
}

#[tauri::command]
fn set_queue_restart_game(app: tauri::AppHandle, enabled: bool) -> Result<(), String> {
    let mut cfg = config::load(&app).unwrap_or_default();
    cfg.queue_restart_game = enabled;
    config::save(&app, &cfg).map_err(|e| format!("{e:#}"))
}

/// Turn Race mode on or off. Turning it off doesn't strand anything: whatever the current
/// session set aside still comes back when that session ends.
#[tauri::command]
fn set_race_mode(app: tauri::AppHandle, enabled: bool) -> Result<(), String> {
    let mut cfg = config::load(&app).unwrap_or_default();
    cfg.race_mode = enabled;
    config::save(&app, &cfg).map_err(|e| format!("{e:#}"))
}

/// How many mods Race mode is holding aside right now, for the Settings line.
#[tauri::command]
fn race_mode_status(app: tauri::AppHandle) -> racemode::Status {
    racemode::status(&app)
}

/// Extra flags for `frostmod.exe`, stored as typed. Not validated here: FrostMod ignores a
/// flag it doesn't know, so an unknown one costs nothing, while checking against a list this
/// app carries would reject flags a newer FrostMod does understand.
#[tauri::command]
fn set_frostmod_args(app: tauri::AppHandle, args: String) -> Result<(), String> {
    let mut cfg = config::load(&app).unwrap_or_default();
    cfg.frostmod_args = args.trim().to_string();
    config::save(&app, &cfg).map_err(|e| format!("{e:#}"))
}

/// Whether the compressed-textures opt-in applies to the installed FrostMod, and if it is on.
#[tauri::command]
fn texcompress_state(app: tauri::AppHandle) -> frostmod_manage::TexCompress {
    frostmod_manage::texcompress_state(&app)
}

/// Write or remove `texcompress=1` in `frostmod_radar.cfg`. Off by default; FrostMod reads it
/// at game start, so a running game picks the change up on its next launch.
#[tauri::command]
fn set_texcompress(app: tauri::AppHandle, enabled: bool) -> Result<(), String> {
    if !frostmod_manage::texcompress_state(&app).supported {
        return Err("Compressed textures need FrostMod 0.49.9 or newer".into());
    }
    frostmod_manage::set_texcompress(&app, enabled).map_err(|e| format!("{e:#}"))
}

/// Whether the NaN crash trap applies to the installed FrostMod, and if it is on.
#[tauri::command]
fn nantrap_state(app: tauri::AppHandle) -> frostmod_manage::NanTrap {
    frostmod_manage::nantrap_state(&app)
}

/// Whether Aussie mode applies to the installed FrostMod, and if it is on.
#[tauri::command]
fn aussiemode_state(app: tauri::AppHandle) -> frostmod_manage::AussieMode {
    frostmod_manage::aussiemode_state(&app)
}

/// Write or remove `aussiemode=1` in `frostmod_radar.cfg`. Off by default; FrostMod reads it
/// at game start.
#[tauri::command]
fn set_aussiemode(app: tauri::AppHandle, enabled: bool) -> Result<(), String> {
    if !frostmod_manage::aussiemode_state(&app).supported {
        return Err("Aussie mode needs FrostMod 0.52.0 or newer".into());
    }
    frostmod_manage::set_aussiemode(&app, enabled).map_err(|e| format!("{e:#}"))
}

/// The app's pet switch, passed on to FrostMod (`pet=` in `frostmod_radar.cfg`), so Pip rides
/// along in game too. `first` is the app's start: it only fills in a missing key.
#[tauri::command]
fn set_game_pet(app: tauri::AppHandle, on: bool, first: bool) -> Result<(), String> {
    frostmod_manage::set_game_pet(&app, on, first).map_err(|e| format!("{e:#}"))
}

/// Where Pip stands in game (Settings > Appearance > Pip shows it, F8 > P in game moves it).
#[tauri::command]
fn get_game_pet_spot(app: tauri::AppHandle) -> frostmod_manage::PetSpot {
    frostmod_manage::game_pet_spot(&app)
}

/// A spot picked in Settings > Appearance > Pip, passed on to FrostMod.
#[tauri::command]
fn set_game_pet_spot(app: tauri::AppHandle, corner: i32, x: f32, y: f32) -> Result<(), String> {
    frostmod_manage::set_game_pet_spot(&app, frostmod_manage::PetSpot { corner, x, y })
        .map_err(|e| format!("{e:#}"))
}

/// Pip's look (Settings > Appearance > Pip), passed on to FrostMod so the in-game Pip matches.
#[tauri::command]
fn set_game_pet_look(
    app: tauri::AppHandle,
    color: u8,
    hat: u8,
    size: u8,
    name: String,
    show_name: bool,
    bike: Option<u8>,
) -> Result<(), String> {
    let look = frostmod_manage::PetLook { color, hat, size, name, show_name, bike: bike.unwrap_or(0) };
    frostmod_manage::set_game_pet_look(&app, &look).map_err(|e| format!("{e:#}"))
}

/// Write or remove `nantrap=1` in `frostmod_radar.cfg`. Off by default; FrostMod reads it
/// at game start.
#[tauri::command]
fn set_nantrap(app: tauri::AppHandle, enabled: bool) -> Result<(), String> {
    if !frostmod_manage::nantrap_state(&app).supported {
        return Err("The NaN crash trap needs FrostMod 0.49.10 or newer".into());
    }
    frostmod_manage::set_nantrap(&app, enabled).map_err(|e| format!("{e:#}"))
}

#[tauri::command]
fn set_instant_refresh(app: tauri::AppHandle, enabled: bool) -> Result<(), String> {
    let mut cfg = config::load(&app).unwrap_or_default();
    cfg.instant_refresh = enabled;
    config::save(&app, &cfg).map_err(|e| format!("{e:#}"))
}

/// Show or hide the in-game overlay. Also reachable from its global hotkey.
#[tauri::command]
fn overlay_toggle(app: tauri::AppHandle) -> Result<(), String> {
    overlay::toggle(&app)
}

/// Dismiss the overlay (its close button and Esc) and hand focus back to the game.
#[tauri::command]
fn overlay_hide(app: tauri::AppHandle) -> Result<(), String> {
    overlay::hide(&app)
}

/// The overlay's "Open full app" button: put the overlay away and bring the main
/// window forward. Deliberately not `overlay::hide` — that hands focus back to MX
/// Bikes, which is the opposite of what someone leaving for the full app wants.
#[tauri::command]
fn overlay_open_main(app: tauri::AppHandle) -> Result<(), String> {
    overlay::dismiss(&app)?;
    show_main(&app);
    Ok(())
}

#[tauri::command]
fn overlay_state(app: tauri::AppHandle) -> overlay::OverlayState {
    overlay::state(&app, &config::load(&app).unwrap_or_default())
}

#[tauri::command]
fn set_overlay_enabled(app: tauri::AppHandle, enabled: bool) -> Result<(), String> {
    let mut cfg = config::load(&app).unwrap_or_default();
    cfg.overlay_enabled = enabled;
    config::save(&app, &cfg).map_err(|e| format!("{e:#}"))?;
    // Turning it off should also take the overlay off the screen, not just stop the
    // hotkey from re-summoning it.
    if !enabled {
        let _ = overlay::hide(&app);
    }
    overlay::register(&app, &cfg)
}

/// Every microphone and speaker the machine currently offers.
///
/// Not cached: the point is to notice the headset plugged in after the app launched.
#[tauri::command]
fn voice_devices() -> voice::Devices {
    voice::devices()
}

/// Turn voice chat on or off. Rebinds shortcuts, since push-to-talk only exists while it's on.
#[tauri::command]
fn set_voice_enabled(
    app: tauri::AppHandle,
    monitor: State<voice::Monitor>,
    session: State<voice::session::Session>,
    enabled: bool,
) -> Result<(), String> {
    let mut cfg = config::load(&app).unwrap_or_default();
    cfg.voice_enabled = enabled;
    config::save(&app, &cfg).map_err(|e| format!("{e:#}"))?;
    // Turning voice off must close the microphone, not just stop transmitting from it — and
    // it must do so now. The supervisor would notice within a few seconds, which is the
    // wrong answer to "I turned it off, is my mic still open?".
    if !enabled {
        monitor.stop();
        session.leave();
    }
    overlay::register(&app, &cfg)
}

/// Turn paint sync on or off.
///
/// Off stops both halves at once — nothing of this rider's look goes up, and nothing anyone
/// else published comes down. Paints already installed stay installed: they are files the
/// player now owns, and deleting a grid's worth of liveries because a switch moved would be
/// a worse surprise than leaving them.
#[tauri::command]
fn set_paint_sync_enabled(app: tauri::AppHandle, enabled: bool) -> Result<(), String> {
    let mut cfg = config::load(&app).unwrap_or_default();
    if enabled && paint_sync_blocker(&app, &cfg).is_some() {
        return Err("Paint sync needs Game Integration installed and set to start automatically.".into());
    }
    cfg.paint_sync_enabled = enabled;
    config::save(&app, &cfg).map_err(|e| format!("{e:#}"))?;
    // Turning it back on shouldn't wait for the next thing that happens to change a look —
    // nor for the next session, when the game is already on a server.
    if enabled {
        publish_paints_soon(&app, &cfg, None);
        if gameproc::is_game_running() {
            live_sync_session(&app, None);
        }
    }
    Ok(())
}

/// Share model-swap ids inside the existing PaintSync room.
#[tauri::command]
fn set_paint_sync_models(app: tauri::AppHandle, enabled: bool) -> Result<(), String> {
    let mut cfg = config::load(&app).unwrap_or_default();
    cfg.paint_sync_models = enabled;
    config::save(&app, &cfg).map_err(|e| format!("{e:#}"))?;
    paintroom::note_models_changed();
    Ok(())
}

/// Take back the paints the sync installed.
///
/// Turning the sync off deliberately leaves them: they are files the player now has, and a
/// switch that wipes a grid's worth of liveries is a worse surprise than one that doesn't.
/// This is the other half of that — the way to actually get the folder back — and it only
/// touches what the manifest says we wrote and nobody has edited since.
#[tauri::command]
fn remove_synced_paints(app: tauri::AppHandle) -> Result<paintsync::RemoveOutcome, String> {
    let cfg = config::load_or_detect(&app).unwrap_or_default();
    let out = paintsync::remove_installed(&cfg);
    // A running game is holding paints that are no longer there; a rescan is what makes it
    // fall back to the default liveries rather than keep drawing them.
    if out.removed > 0 {
        let _ = frostmod::signal_reload();
    }
    Ok(out)
}

/// Pick the tyre pack the 3D previews fit. A blank name means "whatever the bike names".
#[tauri::command]
fn set_preview_tyres(app: tauri::AppHandle, tyres: String) -> Result<(), String> {
    let mut cfg = config::load(&app).unwrap_or_default();
    cfg.preview_tyres = tyres;
    config::save(&app, &cfg).map_err(|e| format!("{e:#}"))
}

/// Pick the microphone. A blank name means "follow the system default".
#[tauri::command]
fn set_voice_input_device(app: tauri::AppHandle, device: String) -> Result<(), String> {
    let mut cfg = config::load(&app).unwrap_or_default();
    cfg.voice_input_device = device;
    config::save(&app, &cfg).map_err(|e| format!("{e:#}"))
}

/// Pick where other riders come out. A blank name means "follow the system default".
#[tauri::command]
fn set_voice_output_device(app: tauri::AppHandle, device: String) -> Result<(), String> {
    let mut cfg = config::load(&app).unwrap_or_default();
    cfg.voice_output_device = device;
    config::save(&app, &cfg).map_err(|e| format!("{e:#}"))
}

/// Rebind push-to-talk. Registers before saving, so a combo another app owns leaves the
/// working one in place — same contract as the overlay hotkey.
#[tauri::command]
fn set_voice_ptt_hotkey(app: tauri::AppHandle, hotkey: String) -> Result<(), String> {
    let previous = config::load(&app).unwrap_or_default();
    let mut cfg = previous.clone();
    cfg.voice_ptt_hotkey = hotkey;
    if let Err(e) = overlay::register(&app, &cfg) {
        let _ = overlay::register(&app, &previous);
        return Err(e);
    }
    config::save(&app, &cfg).map_err(|e| format!("{e:#}"))?;
    // Coach keeps its own combo; tell it ours changed so it re-checks whether they collide.
    if let Some(link) = mxb_core::overlay::link(&app) {
        link.send(&mxb_core::overlaylink::Msg::Rebind { error: None });
    }
    Ok(())
}

/// Switch between push-to-talk and toggle. Rebinds, since the two modes differ only in
/// which key edges the handler acts on.
#[tauri::command]
fn set_voice_toggle_to_talk(app: tauri::AppHandle, toggle: bool) -> Result<(), String> {
    let mut cfg = config::load(&app).unwrap_or_default();
    cfg.voice_toggle_to_talk = toggle;
    config::save(&app, &cfg).map_err(|e| format!("{e:#}"))?;
    overlay::register(&app, &cfg)
}

/// Set mic gain and playback volume together — they're one slider pair in the UI, and
/// saving them separately would write the config file twice for one drag.
#[tauri::command]
fn set_voice_levels(
    app: tauri::AppHandle,
    session: State<voice::session::Session>,
    input_gain: f32,
    output_volume: f32,
) -> Result<(), String> {
    let mut cfg = config::load(&app).unwrap_or_default();
    cfg.voice_input_gain = input_gain.clamp(0.0, 4.0);
    cfg.voice_output_volume = output_volume.clamp(0.0, 1.0);
    // Straight through to a running session as well as to disk: dragging the volume slider
    // while people are talking should change what you hear, not what you hear next time.
    session.send(voice::engine::Command::Volume(cfg.voice_output_volume));
    config::save(&app, &cfg).map_err(|e| format!("{e:#}"))
}

/// Hear riders from where they are on the track, or flat.
///
/// Takes effect on the next session rather than mid-race: the engine reads it when it joins,
/// and a rider is far more likely to be flipping this while parked in the menus than while
/// racing. The setting is what persists; the switch is not a live mixer control.
#[tauri::command]
fn set_voice_proximity(app: tauri::AppHandle, proximity: bool) -> Result<(), String> {
    let mut cfg = config::load(&app).unwrap_or_default();
    cfg.voice_proximity = proximity;
    config::save(&app, &cfg).map_err(|e| format!("{e:#}"))
}

/// Who is in voice on this server right now, and who is talking.
///
/// The panel also gets this pushed as a `voice-status` event; this is for the first paint,
/// before anything has changed.
#[tauri::command]
fn voice_status(session: State<voice::session::Session>) -> voice::engine::Status {
    session.status()
}

/// Silence one rider, for as long as this session lasts.
#[tauri::command]
fn voice_mute(session: State<voice::session::Session>, peer_id: String, muted: bool) {
    session.send(voice::engine::Command::Mute { peer_id, muted });
}

/// Open the mic and start reporting its level as `voice-input-level`.
///
/// Returns a warning string when the saved device is gone and we fell back to the default
/// — the unplugged-headset case, which must be visible rather than silently mute.
#[tauri::command]
fn voice_meter_start(
    app: tauri::AppHandle,
    monitor: State<voice::Monitor>,
) -> Result<Option<String>, String> {
    let cfg = config::load(&app).unwrap_or_default();
    monitor.start(app.clone(), &cfg.voice_input_device, cfg.voice_input_gain)
}

/// Close the mic. Idempotent — the settings page calls it on unmount.
#[tauri::command]
fn voice_meter_stop(monitor: State<voice::Monitor>) {
    monitor.stop();
}

/// Play a short tone on the configured output, so the player can confirm which headset
/// voice will come out of before they're on a grid with twenty people.
#[tauri::command]
fn voice_test_output(app: tauri::AppHandle) -> Result<Option<String>, String> {
    let cfg = config::load(&app).unwrap_or_default();
    voice::test_output(&cfg.voice_output_device, cfg.voice_output_volume)
}

/// Rebind the overlay hotkey. Validates and registers before saving, so a combo that
/// another app already owns leaves the working one in place.
#[tauri::command]
fn set_overlay_hotkey(app: tauri::AppHandle, hotkey: String) -> Result<(), String> {
    let previous = config::load(&app).unwrap_or_default();
    let mut cfg = previous.clone();
    cfg.overlay_hotkey = hotkey;
    if let Err(e) = overlay::register(&app, &cfg) {
        // Put the old binding back — a rejected combo must not leave the player with
        // no way to open the overlay.
        let _ = overlay::register(&app, &previous);
        return Err(e);
    }
    config::save(&app, &cfg).map_err(|e| format!("{e:#}"))
}

#[tauri::command]
fn set_watch_mods_reload(
    app: tauri::AppHandle,
    state: State<ModWatcher>,
    enabled: bool,
) -> Result<(), String> {
    let mut cfg = config::load(&app).unwrap_or_default();
    cfg.watch_mods_reload = enabled;
    config::save(&app, &cfg).map_err(|e| format!("{e:#}"))?;
    // Start/stop the watcher live so the toggle takes effect without a restart.
    if enabled {
        modwatch::start(&app, &state, &cfg.mods_path);
    } else {
        modwatch::stop(&state);
    }
    Ok(())
}

/// Offer beta builds through the in-app updater. Read on each check, so nothing to restart.
#[tauri::command]
fn set_beta_updates(app: tauri::AppHandle, enabled: bool) -> Result<(), String> {
    let mut cfg = config::load(&app).unwrap_or_default();
    cfg.beta_updates = enabled;
    config::save(&app, &cfg).map_err(|e| format!("{e:#}"))
}

/// Install updates without asking. Read on each check, so nothing to restart.
#[tauri::command]
fn set_auto_install_updates(app: tauri::AppHandle, enabled: bool) -> Result<(), String> {
    let mut cfg = config::load(&app).unwrap_or_default();
    cfg.auto_install_updates = enabled;
    config::save(&app, &cfg).map_err(|e| format!("{e:#}"))
}

#[tauri::command]
async fn set_send_diagnostics(app: tauri::AppHandle, enabled: bool) -> Result<(), String> {
    if enabled {
        mxb_core::account::ensure_token(&app).await?;
    }
    let mut cfg = config::load(&app).unwrap_or_default();
    cfg.send_diagnostics = enabled;
    config::save(&app, &cfg).map_err(|e| format!("{e:#}"))
}

#[tauri::command]
async fn shop_login(app: tauri::AppHandle) -> Result<(), String> {
    if let Some(w) = app.get_webview_window(SHOP_LOGIN_WINDOW) {
        let _ = w.set_focus();
        return Ok(());
    }

    // Lands on `/robots.txt`, not `/all-my-downloads/`: every HTML path here is behind a
    // managed challenge, so the old redirect walked straight into a second one the moment
    // credentials were accepted. Static files aren't gated (measured: 200, no `cf-mitigated`).
    let target = format!(
        "{base}/wp-login.php?redirect_to={base}%2Frobots.txt",
        base = shop_session::SHOP_BASE
    );
    // A sign-in starts from a clean browser. An expired or mismatched `cf_clearance` is worse
    // than none — it's presented, rejected, and the challenge re-served, which is the loop.
    // Coarse on purpose: Tauri has no per-origin cookie delete, so mxb-mods.com re-clears its
    // own check on next use.
    let stale = shop_session::cookies_from_window_any(&app);
    log::info!(
        "opening the shop login window at {target} (clearing first; jar held: {})",
        shop_session::cookie_names(&stale)
    );
    // The hidden purchases window goes first, for the same reason sign-*out* drops it: it is a
    // browser parked on a page belonging to the session about to be thrown away. Clearing the
    // cookies out from under a window that stays up leaves it displaying the old DOM, and that
    // DOM is what the read straight after this sign-in would return — the login form, read back
    // as "your session expired", which signs the user out a moment after signing them in.
    shop_fetch::close(&app);
    if let Some(main) = app.get_webview_window(MAIN_WINDOW) {
        if let Err(e) = main.clear_all_browsing_data() {
            log::warn!("could not clear stale cookies before sign-in: {e}");
        }
    }
    let url = tauri::WebviewUrl::External(target.parse().map_err(|e| format!("{e}"))?);
    // No `.user_agent()` override: it claimed `Chrome/126.0` on Windows while actually being
    // WKWebView on macOS. Left alone, the WebView introduces itself honestly.
    let window = tauri::WebviewWindowBuilder::new(&app, SHOP_LOGIN_WINDOW, url)
        .title("Sign in to MX Bikes Shop")
        .inner_size(520.0, 760.0)
        .build()
        .map_err(|e| format!("{e:#}"))?;
    let _ = window;

    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        // ~5 minutes at 500ms intervals, then give up (user can retry).
        let mut last_seen = Vec::new();
        for _ in 0..600u32 {
            tokio::time::sleep(std::time::Duration::from_millis(500)).await;
            let Some(win) = app.get_webview_window(SHOP_LOGIN_WINDOW) else {
                // Closed by hand. That is a cancel rather than a failure, so it gets a log
                // line and no error toast — but it does get a log line, because "the user gave
                // up" and "the app stopped watching" are otherwise indistinguishable later.
                log::info!(
                    "the shop login window was closed before sign-in finished (cookies: {})",
                    shop_session::cookie_names(&last_seen)
                );
                return;
            };
            let cookies = shop_session::cookies_from_window(&win);
            if !shop_session::is_authenticated(&cookies) {
                last_seen = cookies;
                continue;
            }
            let ok = match shop_session::set_session(&app, cookies) {
                Ok(()) => {
                    log::info!("captured MX Bikes Shop session");
                    true
                }
                Err(e) => {
                    log::error!("failed to save shop session: {e:#}");
                    false
                }
            };
            let _ = app.emit("shop-auth", ok);
            let _ = win.close();
            return;
        }

        // Five minutes on the page and never signed in.
        //
        // This used to end here in silence — no event, no log line — which is what makes a
        // sign-in that cannot get past Cloudflare's challenge look like an app that has simply
        // hung. The store fronts every path with a *managed* challenge, and an embedded WebView
        // is exactly the visitor it is least willing to clear, so this is a real outcome and
        // not a corner case. The cookie names say which it was: a `cf_clearance` means the
        // challenge cleared and the sign-in itself never completed; no clearance means the
        // window never got off the interstitial.
        log::warn!(
            "shop sign-in did not complete within 5 minutes (cookies: {})",
            shop_session::cookie_names(&last_seen)
        );
        let _ = app.emit("shop-auth", false);
        // Closed rather than left up: nothing is watching it any more, so a sign-in finished
        // afterwards would go unnoticed. Retry reopens it.
        if let Some(win) = app.get_webview_window(SHOP_LOGIN_WINDOW) {
            let _ = win.close();
        }
    });
    Ok(())
}

#[tauri::command]
fn shop_status(state: State<shop_session::ShopSession>) -> bool {
    state.logged_in()
}

#[tauri::command]
fn shop_logout(app: tauri::AppHandle) {
    shop_session::clear_session(&app);
}

#[tauri::command]
async fn shop_my_downloads(
    app: tauri::AppHandle,
    state: State<'_, shop_session::ShopSession>,
    reload: Option<bool>,
) -> Result<Vec<mods::mxbshop::ShopItem>, String> {
    // The captured cookies are what "signed in" means now; the `reqwest` client they also build
    // is no longer what reads this page, because Cloudflare will not let it.
    if !state.logged_in() {
        return Err("Not signed in to MX Bikes Shop.".to_string());
    }
    // The hidden window keeps the page it loaded, so Refresh has to say so or it re-reads the
    // same DOM. Absent (first load) means the window is being built and navigates anyway.
    mods::mxbshop::fetch_my_downloads(&app, reload.unwrap_or(false))
        .await
        .map_err(|e| format!("{e:#}"))
}

/// The catalog entry for each purchased product name, positionally, so the purchases grid can
/// show real artwork instead of a grey placeholder.
#[tauri::command]
async fn shop_match_catalog(
    app: tauri::AppHandle,
    names: Vec<String>,
) -> Result<Vec<Option<mods::shop_catalog::ShopMod>>, String> {
    mods::shop_catalog::match_products(&app, &names)
        .await
        .map_err(|e| format!("{e:#}"))
}

/// Download a purchased file and install it, to a destination the caller already chose.
///
/// The shop half of [`install::download_and_place`]: the bytes come through
/// [`shop_fetch::download`] because the store's file URLs sit behind Cloudflare's managed
/// challenge, and everything after that is the same extract-and-place every other install uses.
///
/// `subpath`/`dest_folder` arrive from the same dialog Browse uses, so nothing here guesses.
#[tauri::command]
async fn shop_install(
    app: tauri::AppHandle,
    state: State<'_, shop_session::ShopSession>,
    item: mods::mxbshop::ShopItem,
    subpath: String,
    dest_folder: String,
) -> Result<(), String> {
    if !state.logged_in() {
        return Err("Not signed in to MX Bikes Shop.".to_string());
    }
    let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
    // Asked before the download: a track archive is several hundred megabytes to waste.
    if cfg.mods_path.trim().is_empty() {
        return Err("No MX Bikes folder is configured yet.".to_string());
    }

    let work = install::staging_dir("shop");
    std::fs::create_dir_all(&work).map_err(|e| format!("{e:#}"))?;

    let _cancel = cancel::begin(&item.slug);
    let archive = match shop_fetch::download(&app, &item.slug, &item.download_url, &work).await {
        Ok(path) => path,
        Err(e) => {
            let _ = std::fs::remove_dir_all(&work);
            return Err(format!("{e:#}"));
        }
    };

    // What identifies this purchase on disk afterwards. Both forms, because a `.pkz` is placed
    // under its own file name while an archive that extracts lands in a folder named for its
    // stem. Deliberately *not* the chosen destination folder: that is shared by everything
    // filed there, so matching on it would badge every other mod in the same folder.
    let names: Vec<String> = [archive.file_name(), archive.file_stem()]
        .into_iter()
        .flatten()
        .map(|s| s.to_string_lossy().into_owned())
        .collect();

    let placed = tauri::async_runtime::spawn_blocking({
        let app = app.clone();
        let cfg = cfg.clone();
        let slug = item.slug.clone();
        let work = work.clone();
        move || install::extract_and_place(
            &app,
            &cfg,
            &slug,
            &archive,
            &work,
            &subpath,
            &dest_folder,
            install::Packs::PlaceWhole,
            None,
        )
        .map(|_| dest_folder)
    })
    .await
    .map_err(|e| format!("shop_install task failed: {e}"))?;

    let _ = std::fs::remove_dir_all(&work);
    let dest_folder = placed.map_err(|e| format!("{e:#}"))?;

    // One place records what a purchase installed, so the badge is written on every path.
    let _ = dest_folder;
    if let Ok(dir) = app.path().profile_local_data_dir() {
        if let Err(e) = shop_installed::record(&dir, &item.product, &names) {
            log::warn!("could not record what {} installed: {e:#}", item.product);
        }
    }
    Ok(())
}

// ─────────────────────────────────── MXB Hub ───────────────────────────────────
//
// shop.mxb-hub.com — the community marketplace `mxbhub.com` redirects to. Two halves, like
// the shop: a public catalog anyone can browse, and the files this account owns.
//
// It is markedly simpler than the shop's equivalent because the store is not behind
// Cloudflare (measured 2026-08-30: `server: nginx`, no `cf-ray`, no interstitial on
// `/my-account/`). So there is no clearance to earn, no parked WebView reading pages out of
// the DOM, and no `with_clearance` wrapper: `reqwest` talks to it directly, browsing needs no
// credential at all, and the only window ever opened is the sign-in one.

/// Run a hub read, and if the store answers with its robot challenge, solve it and try again.
///
/// The sibling of [`with_clearance`] above, and the difference is where the browser comes in.
/// mxb-mods.com's fix is to move the *request* into a WebView and keep it there for the
/// session, because Cloudflare judges the client. SiteGround judges the request rate and hands
/// out a cookie once its script has run — so the browser is needed exactly once, and every
/// request after it is an ordinary one again.
async fn with_hub_clearance<T, F, Fut, B, BFut>(
    _app: &tauri::AppHandle,
    what: &str,
    op: F,
    browser_op: B,
) -> Result<T, String>
where
    F: Fn() -> Fut,
    Fut: std::future::Future<Output = anyhow::Result<T>>,
    B: Fn() -> BFut,
    BFut: std::future::Future<Output = anyhow::Result<T>>,
{
    let err = match op().await {
        Ok(value) => return Ok(value),
        Err(err) => err,
    };
    if err.downcast_ref::<mods::Blocked>().is_none() {
        log::warn!("{what} failed and a browser wouldn't help: {err:#}");
        return Err(format!("{err:#}"));
    }
    log::info!("{what} hit the MXB Hub robot challenge — answering it in a browser");
    #[cfg(target_os = "windows")]
    {
        return browser_op().await.map_err(|e| format!("{e:#}"));
    }
    #[cfg(not(target_os = "windows"))]
    let _ = browser_op;
    #[cfg(not(target_os = "windows"))]
    if let Err(e) = hub_clearance::earn(_app).await {
        return Err(format!("{e:#}"));
    }
    #[cfg(not(target_os = "windows"))]
    op().await.map_err(|e| format!("{e:#}"))
}

#[tauri::command]
async fn hub_search(
    app: tauri::AppHandle,
    query: String,
    category_ids: Vec<u64>,
    page: u32,
    sort: mods::hub::HubSort,
    on_sale_only: bool,
) -> Result<mods::hub::HubPage, String> {
    with_hub_clearance(
        &app,
        "hub search",
        || mods::hub::search(&query, &category_ids, page, sort, on_sale_only),
        || mods::hub::search_in_browser(&app, &query, &category_ids, page, sort, on_sale_only),
    )
    .await
}

#[tauri::command]
async fn hub_categories(
    app: tauri::AppHandle,
) -> Result<Vec<mods::hub::HubCategory>, String> {
    with_hub_clearance(
        &app,
        "hub categories",
        mods::hub::categories,
        || mods::hub::categories_in_browser(&app),
    )
    .await
}

#[tauri::command]
async fn hub_detail(
    app: tauri::AppHandle,
    id: u64,
) -> Result<mods::hub::HubModDetail, String> {
    with_hub_clearance(
        &app,
        "hub detail",
        || mods::hub::detail(id),
        || mods::hub::detail_in_browser(&app, id),
    )
    .await
}

#[tauri::command]
fn hub_status(state: State<hub_session::HubSession>) -> bool {
    state.logged_in()
}

#[tauri::command]
async fn hub_logout(app: tauri::AppHandle) {
    hub_session::clear_session(&app).await;
}

/// Open the store's own sign-in page and wait for the login cookie to appear.
///
/// The password is typed into WooCommerce's page, in a window of its own — the app never sees
/// it, and never asks for it. What we take is the cookie the store sets afterwards.
///
/// Two things the shop's version has to do are deliberately absent. It clears the whole
/// WebView's cookies first, because a stale `cf_clearance` there is worse than none; there is
/// no Cloudflare here, and clearing is app-wide, so doing it would sign the user out of the
/// *other* store on their way into this one. And it lands on `/robots.txt` to dodge a second
/// challenge; this one can land on the account page, which is also the page that proves the
/// sign-in worked.
#[tauri::command]
async fn hub_login(app: tauri::AppHandle) -> Result<(), String> {
    if let Some(w) = app.get_webview_window(HUB_LOGIN_WINDOW) {
        let _ = w.set_focus();
        return Ok(());
    }

    // The account page, plainly. It is both the login form when signed out and the proof of a
    // sign-in when not, so there is nothing to redirect to and no parameter worth inventing.
    let target = format!("{base}/my-account/", base = hub_session::HUB_BASE);
    let url = tauri::WebviewUrl::External(target.parse().map_err(|e| format!("{e}"))?);
    let window = tauri::WebviewWindowBuilder::new(&app, HUB_LOGIN_WINDOW, url)
        .title("Sign in to MXB Hub")
        .inner_size(520.0, 760.0)
        .build()
        .map_err(|e| format!("{e:#}"))?;
    let _ = window;

    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        // ~5 minutes at 500 ms. Long enough for a password reset mid-flow; the user can retry.
        let mut last_seen = Vec::new();
        for _ in 0..600u32 {
            tokio::time::sleep(std::time::Duration::from_millis(500)).await;
            let Some(win) = app.get_webview_window(HUB_LOGIN_WINDOW) else {
                // Closed by hand — a cancel, not a failure. Logged all the same, because "the
                // user gave up" and "the app stopped watching" are indistinguishable later.
                log::info!(
                    "the MXB Hub login window was closed before sign-in finished (cookies: {})",
                    hub_session::cookie_names(&last_seen)
                );
                return;
            };
            let cookies = hub_session::cookies_from_window(&win);
            if !hub_session::is_authenticated(&cookies) {
                last_seen = cookies;
                continue;
            }
            let ok = match hub_session::set_session(&app, cookies) {
                Ok(()) => {
                    log::info!("captured MXB Hub session");
                    true
                }
                Err(e) => {
                    log::error!("failed to save the MXB Hub session: {e:#}");
                    false
                }
            };
            let _ = app.emit("hub-auth", ok);
            let _ = win.close();
            return;
        }

        log::warn!(
            "MXB Hub sign-in did not complete within 5 minutes (cookies: {})",
            hub_session::cookie_names(&last_seen)
        );
        let _ = app.emit("hub-auth", false);
        // Closed rather than left up: nothing is watching it any more, so a sign-in finished
        // afterwards would go unnoticed. Retry reopens it.
        if let Some(win) = app.get_webview_window(HUB_LOGIN_WINDOW) {
            let _ = win.close();
        }
    });
    Ok(())
}

/// What this account owns, with its catalog entries alongside.
///
/// One command rather than the shop's two. A Hub download row links to its product page, so
/// the catalog lookup is a single request keyed on exact slugs — where the shop has to fold
/// product *names* together and match approximately, which is why its match is a separate
/// call the grid makes after the fact. Doing both here means the grid renders once, complete,
/// instead of popping in twice.
///
/// The listings are positional: `listings[i]` is `items[i]`'s catalog entry, or `null` where
/// the product has since been unlisted. Best-effort — a catalog that won't answer costs the
/// cards their artwork, not the list.
#[tauri::command]
async fn hub_my_downloads(
    app: tauri::AppHandle,
    state: State<'_, hub_session::HubSession>,
) -> Result<HubDownloads, String> {
    if !state.logged_in() {
        return Err("Not signed in to MXB Hub.".to_string());
    }
    let mut items = with_hub_clearance(
        &app,
        "hub purchases",
        || {
            // Re-read the client each attempt: answering the challenge rebuilds the signed-in
            // one with the clearance folded in, and the stale handle would just be challenged
            // again.
            let client = state.client();
            async {
                let client =
                    client.ok_or_else(|| anyhow::anyhow!("Not signed in to MXB Hub."))?;
                mods::hubaccount::fetch_my_downloads(&app, &client).await
            }
        },
        || mods::hubaccount::fetch_my_downloads_in_browser(&app),
    )
    .await?;

    let listings = match mods::hubaccount::match_products(&items).await {
        Ok(found) => found,
        Err(e) => {
            log::warn!("could not match MXB Hub purchases to the catalog: {e:#}");
            vec![None; items.len()]
        }
    };
    // Mirrored onto the rows themselves as well, because a purchase is handed to the install
    // queue on its own and has to still know what it is once the listing is out of scope.
    for (item, found) in items.iter_mut().zip(&listings) {
        let Some(found) = found else { continue };
        item.image = found.image.clone();
        item.author = found.author.clone();
        item.category_id = found.category_ids.first().copied().unwrap_or(0) as u32;
    }

    Ok(HubDownloads { items, listings })
}

/// The purchases page and the catalog, joined, in one answer.
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct HubDownloads {
    items: Vec<mods::hubaccount::HubItem>,
    /// Positional against `items`.
    listings: Vec<Option<mods::hub::HubMod>>,
}

/// Download a file this account owns and install it, to a destination the caller already chose.
///
/// The whole body after the client lookup is [`install`]'s — `download` streams with progress,
/// resume and cancellation, and `extract_and_place` does what every other install does. That
/// reuse is the point of the store having no Cloudflare in front of it: the shop needed a
/// WebView download path ([`shop_fetch::download`]) precisely because its file URLs are
/// challenged, and none of that is needed here.
#[tauri::command]
async fn hub_install(
    app: tauri::AppHandle,
    state: State<'_, hub_session::HubSession>,
    item: mods::hubaccount::HubItem,
    subpath: String,
    dest_folder: String,
) -> Result<(), String> {
    let Some(session) = state.client() else {
        return Err("Not signed in to MXB Hub.".to_string());
    };
    let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
    // Asked before the download: a track archive is several hundred megabytes to waste.
    if cfg.mods_path.trim().is_empty() {
        return Err("No MX Bikes folder is configured yet.".to_string());
    }

    let work = install::staging_dir("hub");
    std::fs::create_dir_all(&work).map_err(|e| format!("{e:#}"))?;

    let _cancel = cancel::begin(&item.slug);

    // Where the bytes come from decides both the client and whether the link needs resolving.
    //
    // A store-issued `?download_file=` URL is authorised by the user's session, so it is
    // fetched with it and is already a file. A handed-off link — MediaFire and friends, which
    // WooCommerce allows for any product and MXB Hub uses for a number of its free mods — is
    // fetched with the ordinary download client instead: sending the user's store cookies to a
    // third party would be wrong whichever way it turned out. It also has to be resolved
    // first, because a MediaFire *folder* is a web page listing files, not a file.
    let fetch = async {
        if item.external {
            let client = install::build_download_client()?;
            install::emit_resolving(&app, &item.slug);
            let direct = install::resolve_direct_url(&client, &item.download_url, &item.host)
                .await?;
            install::download(&app, &client, &item.slug, &direct, &work).await
        } else {
            // A dead cookie doesn't 401 here — WooCommerce answers a link it won't honour with
            // an HTML page, which `install::download` reports as "a web page instead of a
            // file". Left as it is rather than translated: guessing "session expired" from a
            // content type would sign the user out on a server hiccup.
            install::download(&app, &session, &item.slug, &item.download_url, &work).await
        }
    };
    let archive = match fetch.await {
        Ok(path) => path,
        Err(e) => {
            let _ = std::fs::remove_dir_all(&work);
            return Err(format!("{e:#}"));
        }
    };

    // What identifies this purchase on disk afterwards. Both forms, because a `.pkz` is placed
    // under its own file name while an archive that extracts lands in a folder named for its
    // stem.
    let names: Vec<String> = [archive.file_name(), archive.file_stem()]
        .into_iter()
        .flatten()
        .map(|s| s.to_string_lossy().into_owned())
        .collect();

    let placed = tauri::async_runtime::spawn_blocking({
        let app = app.clone();
        let cfg = cfg.clone();
        let slug = item.slug.clone();
        let work = work.clone();
        let subpath = subpath.clone();
        let dest_folder = dest_folder.clone();
        move || {
            install::extract_and_place(
                &app,
                &cfg,
                &slug,
                &archive,
                &work,
                &subpath,
                &dest_folder,
                install::Packs::PlaceWhole,
                None,
            )
            .map(|_| ())
        }
    })
    .await
    .map_err(|e| format!("hub_install task failed: {e}"))?;

    let _ = std::fs::remove_dir_all(&work);
    placed.map_err(|e| format!("{e:#}"))?;

    // Same record the shop's installs write, so both stores' grids get their badge from one
    // place — it is a claim about a product name and the folders it put on disk, and nothing
    // in it is specific to which store sold the thing.
    if let Ok(dir) = app.path().profile_local_data_dir() {
        if let Err(e) = shop_installed::record(&dir, &item.product, &names) {
            log::warn!("could not record what {} installed: {e:#}", item.product);
        }
    }
    Ok(())
}

/// Which purchased products have a recorded install, and the folders they claim.
///
/// The claim is not checked against disk here — the purchases grid already scans the library
/// for its badges, so it does the intersecting and this stays a cheap read.
#[tauri::command]
fn shop_installed_map(
    app: tauri::AppHandle,
) -> Result<std::collections::BTreeMap<String, Vec<String>>, String> {
    let dir = app.path().profile_local_data_dir().map_err(|e| format!("{e:#}"))?;
    Ok(shop_installed::recorded(&dir))
}

/// Note a finished download — installed or failed. Called from the two places every install
/// passes through (`Context/Install` and `Context/DropReview`), which is why nothing in the
/// download paths themselves has to know history exists.
#[tauri::command]
fn record_download(
    app: tauri::AppHandle,
    entry: downloads::NewDownload,
) -> Result<Option<downloads::DownloadRecord>, String> {
    let dir = app.path().profile_local_data_dir().map_err(|e| format!("{e:#}"))?;
    usage::track("mod.download");
    downloads::record(&dir, entry).map_err(|e| format!("{e:#}"))
}

/// Everything downloaded, newest first.
#[tauri::command]
fn download_history(app: tauri::AppHandle) -> Result<Vec<downloads::DownloadRecord>, String> {
    let dir = app.path().profile_local_data_dir().map_err(|e| format!("{e:#}"))?;
    Ok(downloads::history(&dir))
}

#[tauri::command]
fn forget_download(app: tauri::AppHandle, id: String) -> Result<(), String> {
    let dir = app.path().profile_local_data_dir().map_err(|e| format!("{e:#}"))?;
    downloads::forget(&dir, &id).map_err(|e| format!("{e:#}"))
}

#[tauri::command]
fn clear_download_history(app: tauri::AppHandle) -> Result<(), String> {
    let dir = app.path().profile_local_data_dir().map_err(|e| format!("{e:#}"))?;
    downloads::clear(&dir).map_err(|e| format!("{e:#}"))
}

// ===========================================================================
// Library ledger — what the mods tree used to hold
// ===========================================================================

/// What the ledger counts as a mod: everything Manage governs, plus bike liveries.
///
/// Manage leaves liveries out because it has no reason to move them. The ledger has every
/// reason to remember them — a livery you deleted is exactly as hard to name months later as
/// a track you deleted.
fn ledger_candidate(e: &library::LibraryEntry) -> bool {
    modstate::is_candidate(e) || e.category == "bikePaint"
}

/// Fold the current state of the mods tree into the ledger.
///
/// Blocking: it walks the content folders and the shadow tree. Every caller runs it off the
/// UI thread.
fn ledger_reconcile_blocking(app: &tauri::AppHandle) {
    let Ok(dir) = app.path().profile_local_data_dir() else {
        return;
    };
    let Ok(cfg) = config::load(app) else {
        return;
    };
    if cfg.mods_path.trim().is_empty() {
        return;
    }
    let game = cfg.active_game.id().to_string();

    let scanned = modstate::scan_with(&cfg, &sound_bikes_of(app), ledger_candidate);
    // Whether the tree was there to be read at all. Without this an unplugged drive and an
    // emptied library are the same observation, and only one of them means anything.
    let tree_ok = library::mods_root(&cfg.mods_path).is_dir();

    let mut store = ledger::load(&dir, &game);
    ledger::reconcile_store(&mut store, &cfg.mods_path, &scanned, tree_ok, ledger::now_ms());
    let pruned = ledger::prune(&dir, &game, &mut store, ledger::now_ms());
    if pruned > 0 {
        log::info!("ledger: pruned {pruned} row(s) gone longer than the keep window");
    }
    if let Err(e) = ledger::save(&dir, &game, &store) {
        log::warn!("ledger: could not save: {e:#}");
    }
}

/// Reconcile without making the caller wait. Used by the triggers that fire during normal
/// use, where the ledger being a moment behind costs nothing.
pub fn ledger_reconcile_detached(app: &tauri::AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn_blocking(move || ledger_reconcile_blocking(&app));
}

/// How many archives one capture pass may open to backfill a snapshot.
///
/// Most snapshots cost nothing — the Library warms the metadata cache on every load, so the
/// data is already on disk. This covers the rest: a library that predates the ledger has no
/// cached metadata for mods the player never scrolled past, and without a bounded inflating
/// pass those rows would record a name and no picture forever. Small, so a capture never
/// becomes something the user waits on; repeated, so it finishes across a few visits.
const LEDGER_BACKFILL_PER_PASS: usize = 12;

/// Take the snapshot — title, author, location, length, thumbnail — for installed mods whose
/// row hasn't got one yet.
///
/// This is the only chance: once the files are gone, so is any way to learn what they were.
#[tauri::command]
async fn ledger_capture(app: tauri::AppHandle) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        let Ok(dir) = app.path().profile_local_data_dir() else {
            return;
        };
        let Ok(cfg) = config::load(&app) else {
            return;
        };
        let game = cfg.active_game.id().to_string();
        let mut store = ledger::load(&dir, &game);

        // Only mods still on disk can be snapshotted, and only `.pkz` carries metadata to
        // read — an extracted track folder or a loose `.pnt` has none.
        let todo: Vec<String> = store
            .entries
            .values()
            .filter(|e| e.state == ledger::PRESENT && e.needs_snapshot() && !e.is_dir)
            .filter(|e| e.name.to_ascii_lowercase().ends_with(".pkz"))
            .map(|e| e.key.clone())
            .collect();
        if todo.is_empty() {
            return;
        }

        let mut inflated = 0usize;
        let mut captured = 0usize;
        let mut skipped = 0usize;
        for key in todo {
            let Some(rel) = store.entries.get(&key).map(|e| e.rel.clone()) else {
                continue;
            };
            let path = library::mods_subdir(&cfg.mods_path, &rel);
            if !path.is_file() {
                continue;
            }
            // A mod whose bytes are off in iCloud or OneDrive reads as an empty archive, and
            // recording *that* as the snapshot would be worse than having none: the row would
            // be marked done and never looked at again, so a mod that is merely offloaded
            // today would lose its name and picture permanently. Leave it for a pass when the
            // file is actually here. Attributes only — this never triggers a download.
            if cloudfiles::is_placeholder(&path) {
                skipped += 1;
                continue;
            }
            let path = path.to_string_lossy().into_owned();

            // Free first: whatever the Library already warmed costs a single file read.
            let meta = match pkz::read_meta_if_cached(&app, &path) {
                Some(m) => Some(m),
                None if inflated < LEDGER_BACKFILL_PER_PASS => {
                    inflated += 1;
                    pkz::read_meta_cached(&app, &path).ok()
                }
                None => None,
            };
            let (Some(meta), Some(entry)) = (meta, store.entries.get_mut(&key)) else {
                continue;
            };
            ledger::apply_snapshot(&dir, &game, entry, &meta, ledger::now_ms());
            captured += 1;
        }

        if skipped > 0 {
            log::info!("ledger: {skipped} mod(s) left for later — offloaded to the cloud");
        }
        if captured > 0 {
            log::info!("ledger: captured {captured} snapshot(s), {inflated} by opening the archive");
            if let Err(e) = ledger::save(&dir, &game, &store) {
                log::warn!("ledger: could not save snapshots: {e:#}");
            }
        }
    })
    .await
    .map_err(|e| format!("ledger_capture task failed: {e}"))
}

/// Mods under `subpath` that the tree no longer holds — deleted, or parked by Manage.
///
/// Only the missing ones: what is installed is already in the caller's scan, and inflating a
/// thumbnail for a mod the Library can see for itself is work for nothing.
#[tauri::command]
async fn library_ledger(app: tauri::AppHandle, subpath: String) -> Result<Vec<ledger::LedgerRow>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let dir = app.path().profile_local_data_dir().map_err(|e| format!("{e:#}"))?;
        let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
        let game = cfg.active_game.id().to_string();
        let prefix = format!("{}/", subpath.trim_end_matches('/').to_lowercase());

        let store = ledger::load(&dir, &game);
        let missing = store
            .entries
            .values()
            .filter(|e| e.state != ledger::PRESENT && e.key.starts_with(&prefix))
            .cloned();
        Ok(ledger::rows(&dir, &game, missing))
    })
    .await
    .map_err(|e| format!("library_ledger task failed: {e}"))?
}

/// Record where the Trash put a mod the app just uninstalled.
///
/// Best-effort throughout: losing the Restore option is a smaller harm than failing an
/// uninstall that has already happened.
fn ledger_note_trashed(
    app: &tauri::AppHandle,
    cfg: &config::AppConfig,
    from_path: &str,
    landed: trashbin::TrashedAt,
) {
    let Ok(dir) = app.path().profile_local_data_dir() else {
        return;
    };
    let root = library::mods_root(&cfg.mods_path);
    let Ok(rel) = std::path::Path::new(from_path).strip_prefix(&root) else {
        return;
    };
    let rel = format!("mods/{}", rel.to_string_lossy().replace('\\', "/"));
    ledger::note_trashed(&dir, cfg.active_game.id(), &rel, landed);
}

/// Put a mod the app deleted back where it came from.
#[tauri::command]
async fn restore_ledger_entry(app: tauri::AppHandle, key: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        let dir = app.path().profile_local_data_dir().map_err(|e| format!("{e:#}"))?;
        let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
        let game = cfg.active_game.id().to_string();

        let store = ledger::load(&dir, &game);
        let entry = store
            .entries
            .get(&key.to_lowercase())
            .ok_or_else(|| "no such entry".to_string())?;
        let original = library::mods_subdir(&cfg.mods_path, &entry.rel);

        trashbin::restore_from_trash(&original, entry.trashed_at.as_deref())
            .map_err(|e| format!("{e:#}"))?;

        // Straight back to the truth rather than patching the row by hand: the mod is on disk
        // again, and a scan is what says so.
        ledger_reconcile_blocking(&app);
        Ok(())
    })
    .await
    .map_err(|e| format!("restore_ledger_entry task failed: {e}"))?
}

#[tauri::command]
fn forget_ledger_entry(app: tauri::AppHandle, key: String) -> Result<(), String> {
    let dir = app.path().profile_local_data_dir().map_err(|e| format!("{e:#}"))?;
    let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
    ledger::forget(&dir, cfg.active_game.id(), &key).map_err(|e| format!("{e:#}"))
}

/// Forget everything no longer installed. What is still on disk stays — the next pass would
/// only write it straight back.
#[tauri::command]
fn clear_ledger(app: tauri::AppHandle) -> Result<(), String> {
    let dir = app.path().profile_local_data_dir().map_err(|e| format!("{e:#}"))?;
    let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
    ledger::clear_gone(&dir, cfg.active_game.id()).map_err(|e| format!("{e:#}"))
}


/// The player's profiles, plus the folder they were read from and whether it exists —
/// so an empty Presets tab can say *which* folder came up empty instead of leaving the
/// player to guess that a path is involved at all.
#[tauri::command]
fn presets_list_profiles(app: tauri::AppHandle) -> Result<presets::ProfilesScan, String> {
    let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
    Ok(presets::scan_profiles(&cfg.profiles_dir()))
}

#[tauri::command]
fn presets_list_bikes(app: tauri::AppHandle, profile: String) -> Result<Vec<String>, String> {
    let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
    presets::list_bikes(&cfg.profiles_dir(), &profile).map_err(|e| format!("{e:#}"))
}

/// Drop a bike from a profile — its saved loadout in every section, and the active-bike
/// pointer if it was the one.
///
/// The bike picker is a view of `profile.ini`, not of the mods folder, so a bike whose mod
/// was deleted long ago still sits in the list with nothing in the Library to uninstall.
#[tauri::command]
fn presets_forget_bike(
    app: tauri::AppHandle,
    profile: String,
    bikeid: String,
) -> Result<Vec<String>, String> {
    let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
    let dir = cfg.profiles_dir();
    presets::forget_bike(&dir, &profile, &bikeid).map_err(|e| format!("{e:#}"))?;
    presets::list_bikes(&dir, &profile).map_err(|e| format!("{e:#}"))
}

/// Which cosmetic slots this profile actually has, in `profile.ini` order.
///
/// The two games don't offer the same ones — GP Bikes has no goggles, boots or
/// protection — so the editor asks rather than rendering a fixed MX Bikes list with rows
/// that would do nothing.
#[tauri::command]
fn presets_slots(app: tauri::AppHandle, profile: String) -> Result<Vec<String>, String> {
    let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
    presets::slots_for(&cfg.profiles_dir(), &profile).map_err(|e| format!("{e:#}"))
}

#[tauri::command]
fn presets_read_loadout(
    app: tauri::AppHandle,
    profile: String,
    bikeid: String,
) -> Result<presets::Loadout, String> {
    let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
    let mut loadout =
        presets::read_loadout(&cfg.profiles_dir(), &profile, &bikeid).map_err(|e| format!("{e:#}"))?;
    let active = modelswap::current_active(&cfg.mods_path, &bikeid);
    if !active.eq_ignore_ascii_case(modelswap::ORIGINAL_LABEL) {
        loadout.model_swap = active;
    }
    Ok(loadout)
}

#[derive(serde::Serialize)]
struct PresetApplyOutcome {
    content_reload: ReloadOutcome,
    game_running: bool,
    live_refresh: gameproc::LiveRefresh,
    /// Set only when the preset actually performed a model swap — see the note on
    /// `SwapApplyOutcome::model_refresh`.
    model_refresh: Option<frostmod::CommandOutcome>,
}

#[tauri::command]
fn presets_apply(
    app: tauri::AppHandle,
    profile: String,
    bikeid: String,
    loadout: presets::Loadout,
    make_active: bool,
) -> Result<PresetApplyOutcome, String> {
    let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
    apply_loadout_now(&app, &cfg, &profile, &bikeid, &loadout, make_active)
}

/// Write a loadout into `profile.ini`, perform its model swap if it asks for one, and tell
/// a running game to pick it all up.
///
/// Shared by `presets_apply` and the Manage tab's race apply, which does this *and* takes
/// every mod the preset doesn't need out of the game's way — one action, not two.
fn apply_loadout_now(
    app: &tauri::AppHandle,
    cfg: &AppConfig,
    profile: &str,
    bikeid: &str,
    loadout: &presets::Loadout,
    make_active: bool,
) -> Result<PresetApplyOutcome, String> {
    presets::apply_loadout(&cfg.profiles_dir(), profile, bikeid, loadout, make_active)
        .map_err(|e| format!("{e:#}"))?;
    let want = loadout.model_swap.trim();
    let mut model_refresh = None;
    if !want.is_empty() && !want.eq_ignore_ascii_case(&modelswap::current_active(&cfg.mods_path, bikeid))
    {
        modelswap::apply_model_swap(&cfg.mods_path, bikeid, want)
            .map_err(|e| format!("Cosmetics applied, but the model swap failed: {e:#}"))?;
        // Same reason as the Locker path: the look loader won't reload the mesh.
        model_refresh = model_refresh_cmd(app, cfg.instant_refresh, bikeid);
    }
    let content_reload = frostmod::signal_reload();
    usage::track("preset.apply");
    // The look on disk just changed, so what the control plane holds for this rider is now
    // stale. Queued rather than awaited — this function is the synchronous apply path.
    publish_paints_soon(app, cfg, Some(profile));
    Ok(PresetApplyOutcome {
        content_reload,
        game_running: gameproc::is_game_running(),
        live_refresh: live_refresh(&app, cfg.instant_refresh),
        model_refresh,
    })
}

#[tauri::command]
fn presets_list(app: tauri::AppHandle) -> Result<Vec<presets::Preset>, String> {
    Ok(presets::load_presets(&presets_dir(&app)?))
}


#[tauri::command]
fn presets_delete(app: tauri::AppHandle, name: String) -> Result<(), String> {
    presets::delete_preset(&presets_dir(&app)?, &name).map_err(|e| format!("{e:#}"))
}

#[tauri::command]
fn presets_export(app: tauri::AppHandle, name: String) -> Result<String, String> {
    presets::export_code(&presets_dir(&app)?, &name).map_err(|e| format!("{e:#}"))
}

#[tauri::command]
fn presets_decode(text: String) -> Result<presets::Preset, String> {
    presets::decode_code(&text).map_err(|e| format!("{e:#}"))
}

#[tauri::command]
fn presets_import(app: tauri::AppHandle, text: String) -> Result<presets::Preset, String> {
    presets::import_code(&presets_dir(&app)?, &text).map_err(|e| format!("{e:#}"))
}

// ---------------------------------------------------------------------------
// Feel presets — the settings half of a profile.
// ---------------------------------------------------------------------------

#[tauri::command]
fn feel_list(app: tauri::AppHandle) -> Result<Vec<feel::Feel>, String> {
    Ok(feel::load_feels(&presets_dir(&app)?))
}

/// Read what the profile is set to right now, ready to be named and saved.
#[tauri::command]
fn feel_capture(app: tauri::AppHandle, profile: String) -> Result<feel::Feel, String> {
    let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
    feel::capture(&cfg.profiles_dir(), &profile).map_err(|e| format!("{e:#}"))
}

#[tauri::command]
fn feel_save(app: tauri::AppHandle, feel: feel::Feel) -> Result<(), String> {
    feel::save_feel(&presets_dir(&app)?, feel).map_err(|e| format!("{e:#}"))
}

#[tauri::command]
fn feel_delete(app: tauri::AppHandle, name: String) -> Result<(), String> {
    feel::delete_feel(&presets_dir(&app)?, &name).map_err(|e| format!("{e:#}"))
}

/// Write a saved feel back into a profile.
///
/// Refused while the game is up. MX Bikes reads both files once at startup and writes them
/// back when the Options screen closes, so an apply mid-session is invisible until the game
/// overwrites it — the rider would see nothing change and then lose the preset.
#[tauri::command]
fn feel_apply(
    app: tauri::AppHandle,
    profile: String,
    name: String,
) -> Result<feel::ApplyReport, String> {
    if gameproc::is_game_running() {
        return Err("Close MX Bikes first — it rewrites your settings when it exits.".into());
    }
    let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
    let saved = feel::find_feel(&presets_dir(&app)?, &name)
        .ok_or_else(|| format!("no feel preset named '{name}'"))?;
    if saved.is_empty() {
        return Err(format!("'{name}' has no settings saved in it."));
    }
    feel::apply(&cfg.profiles_dir(), &profile, &saved).map_err(|e| format!("{e:#}"))
}

#[tauri::command]
fn feel_export(app: tauri::AppHandle, name: String) -> Result<String, String> {
    feel::export_code(&presets_dir(&app)?, &name).map_err(|e| format!("{e:#}"))
}

#[tauri::command]
fn feel_decode(text: String) -> Result<feel::Feel, String> {
    feel::decode_code(&text).map_err(|e| format!("{e:#}"))
}

#[tauri::command]
fn feel_import(app: tauri::AppHandle, text: String) -> Result<feel::Feel, String> {
    feel::import_code(&presets_dir(&app)?, &text).map_err(|e| format!("{e:#}"))
}

#[tauri::command]
fn preset_bundle_stats(
    app: tauri::AppHandle,
    loadout: presets::Loadout,
) -> Result<bundle::BundlePlan, String> {
    let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
    bundle::plan(&cfg, &loadout).map_err(|e| format!("{e:#}"))
}

#[tauri::command]
async fn preset_bundle_create(app: tauri::AppHandle, name: String) -> Result<String, String> {
    let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
    let dir = presets_dir(&app)?;
    bundle::create(&app, &cfg, &dir, &name)
        .await
        .map_err(|e| format!("{e:#}"))
}

#[tauri::command]
async fn preset_bundle_import(
    app: tauri::AppHandle,
    text: String,
) -> Result<presets::Preset, String> {
    let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
    let dir = presets_dir(&app)?;
    bundle::import(&app, &cfg, &dir, &text)
        .await
        .map_err(|e| format!("{e:#}"))
}

/// What sharing these picked files would carry, and what it would leave out. Nothing is
/// packed or uploaded — this is the dialog's preview.
#[tauri::command]
async fn file_share_plan(
    app: tauri::AppHandle,
    paths: Vec<String>,
) -> Result<fileshare::SharePlan, String> {
    // Off the UI thread: sizing a picked folder walks it, and a track folder is thousands
    // of files.
    tauri::async_runtime::spawn_blocking(move || {
        let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
        Ok(fileshare::plan(&cfg, &paths))
    })
    .await
    .map_err(|e| format!("file_share_plan task failed: {e}"))?
}

/// Pack the picked files, upload them, and hand back the `MXBS1-` code.
#[tauri::command]
async fn file_share_create(
    app: tauri::AppHandle,
    paths: Vec<String>,
) -> Result<String, String> {
    let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
    fileshare::create(&app, &cfg, &paths)
        .await
        .map_err(|e| format!("{e:#}"))
}

/// Read a share code without downloading anything — the import dialog's preview. Says
/// which of its files the importer already has, since an import overwrites them.
#[tauri::command]
fn file_share_preview(
    app: tauri::AppHandle,
    text: String,
) -> Result<fileshare::SharePreview, String> {
    let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
    fileshare::preview(&cfg, &text).map_err(|e| format!("{e:#}"))
}

/// Download a share code's files and install them where they came from.
#[tauri::command]
async fn file_share_import(
    app: tauri::AppHandle,
    text: String,
) -> Result<fileshare::FileShare, String> {
    let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
    fileshare::import(&app, &cfg, &text)
        .await
        .map_err(|e| format!("{e:#}"))
}

/// Publish picked files under a live code, or push a new version to one already published.
///
/// `code` names an existing share to update and `None` mints a new one. Unauthenticated all
/// the way down — there is no account, no enrollment and nothing to sign into; the update
/// key that comes back from a first publish is written into the config and never shown.
#[tauri::command]
async fn live_share_publish(
    app: tauri::AppHandle,
    paths: Vec<String>,
    name: Option<String>,
    code: Option<String>,
) -> Result<liveshare::LiveShareInfo, String> {
    let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
    liveshare::publish(
        &app,
        &cfg,
        &paths,
        name.as_deref().unwrap_or_default(),
        code.as_deref(),
    )
    .await
    .map_err(|e| format!("{e:#}"))
}

/// Read a live code without installing anything — the import dialog's preview.
#[tauri::command]
async fn live_share_preview(
    app: tauri::AppHandle,
    text: String,
) -> Result<fileshare::SharePreview, String> {
    let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
    liveshare::preview(&cfg, &text)
        .await
        .map_err(|e| format!("{e:#}"))
}

/// Follow a live code and install what it points at now.
#[tauri::command]
async fn live_share_subscribe(
    app: tauri::AppHandle,
    text: String,
) -> Result<fileshare::FileShare, String> {
    let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
    liveshare::subscribe(&app, &cfg, &text)
        .await
        .map_err(|e| format!("{e:#}"))
}

/// Install the version a followed code points at now.
#[tauri::command]
async fn live_share_sync(
    app: tauri::AppHandle,
    text: String,
) -> Result<fileshare::FileShare, String> {
    let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
    liveshare::sync(&app, &cfg, &text)
        .await
        .map_err(|e| format!("{e:#}"))
}

/// Ask the control plane what version every followed code is on, and hand back the list.
#[tauri::command]
async fn live_share_check(
    app: tauri::AppHandle,
) -> Result<Vec<liveshare::LiveShareInfo>, String> {
    let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
    liveshare::check(&app, &cfg).await.map_err(|e| format!("{e:#}"))
}

/// Every live code this machine publishes or follows. Local only — no request is made.
#[tauri::command]
fn live_share_list(app: tauri::AppHandle) -> Result<Vec<liveshare::LiveShareInfo>, String> {
    let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
    liveshare::list(&app, &cfg).map_err(|e| format!("{e:#}"))
}

/// Stop following a code. The files it installed stay where they are.
#[tauri::command]
fn live_share_forget(app: tauri::AppHandle, text: String) -> Result<(), String> {
    let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
    liveshare::forget(&app, &cfg, &text).map_err(|e| format!("{e:#}"))
}

/// Install new versions of a followed code as soon as they appear, or stop doing that.
#[tauri::command]
fn live_share_set_auto(app: tauri::AppHandle, text: String, auto: bool) -> Result<(), String> {
    let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
    liveshare::set_auto(&app, &cfg, &text, auto).map_err(|e| format!("{e:#}"))
}

/// The code plus its update key, for moving a published share to another machine.
///
/// Deliberately its own command rather than a field on `live_share_list`: this string lets
/// whoever holds it replace the track for everyone following the code, so it is fetched
/// when the player asks for it and never rendered beside the code they hand out.
#[tauri::command]
fn live_share_owner_code(app: tauri::AppHandle, code: String) -> Result<String, String> {
    let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
    let want = liveshare::normalise(&code).ok_or("that isn't a live share code")?;
    cfg.published_shares
        .iter()
        .find(|s| liveshare::normalise(&s.code).as_deref() == Some(want.as_str()))
        .map(liveshare::owner_code)
        .ok_or_else(|| "this machine didn't publish that code".to_string())
}

/// Take over a share published on another machine, from its owner code.
#[tauri::command]
async fn live_share_adopt(
    app: tauri::AppHandle,
    text: String,
) -> Result<liveshare::LiveShareInfo, String> {
    let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
    liveshare::adopt(&app, &cfg, &text)
        .await
        .map_err(|e| format!("{e:#}"))
}

/// Every mod Manage can act on, enabled and disabled alike.
#[tauri::command]
async fn mods_state_scan(app: tauri::AppHandle) -> Result<Vec<modstate::ModEntry>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
        let sound_bikes = sound_bikes_of(&app);
        Ok(modstate::scan(&cfg, &sound_bikes))
    })
    .await
    .map_err(|e| format!("mods_state_scan task failed: {e}"))?
}

/// Sound-swap bookkeeping the bike scan needs to tell a sound folder from a bike folder.
fn sound_bikes_of(app: &tauri::AppHandle) -> Vec<String> {
    app.path()
        .profile_local_data_dir()
        .map(|d| soundmods::known_bikes(&d))
        .unwrap_or_default()
}

fn preset_by_name(app: &tauri::AppHandle, name: &str) -> Result<presets::Preset, String> {
    presets::find_preset(&presets_dir(app)?, name)
        .ok_or_else(|| format!("no preset named '{name}'"))
}

/// What racing this preset would enable and disable — the numbers the confirm dialog shows,
/// worked out before anything moves.
#[tauri::command]
async fn mods_state_plan(
    app: tauri::AppHandle,
    name: String,
) -> Result<modstate::StatePlan, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
        let preset = preset_by_name(&app, &name)?;
        modstate::plan(&cfg, &preset, &sound_bikes_of(&app)).map_err(|e| format!("{e:#}"))
    })
    .await
    .map_err(|e| format!("mods_state_plan task failed: {e}"))?
}

/// Outcome of a Manage operation: what moved, and what the game was told about it.
#[derive(serde::Serialize)]
struct ModsStateOutcome {
    #[serde(flatten)]
    state: modstate::StateOutcome,
    content_reload: ReloadOutcome,
    game_running: bool,
    /// Present only on a race apply, when a preset's cosmetics went in alongside the
    /// content shuffle.
    look: Option<PresetApplyOutcome>,
}

/// Run a bulk file shuffle with the mods watcher parked.
///
/// Moving hundreds of archives is hundreds of filesystem events, and the watcher would
/// answer them with its own reload on top of the one we send deliberately. Stop it, move,
/// start it again — the folder it watches hasn't changed, only its contents.
fn with_watcher_parked<T>(
    app: &tauri::AppHandle,
    cfg: &AppConfig,
    op: impl FnOnce() -> T,
) -> T {
    let watcher = app.state::<ModWatcher>();
    modwatch::stop(&watcher);
    let out = op();
    if cfg.watch_mods_reload {
        modwatch::start(app, &watcher, &cfg.mods_path);
    }
    out
}

fn finish_state_op(
    state: modstate::StateOutcome,
    look: Option<PresetApplyOutcome>,
) -> ModsStateOutcome {
    // One deliberate reload for the whole batch, the same signal a preset apply sends.
    let content_reload = if state.touched() > 0 {
        frostmod::signal_reload()
    } else {
        ReloadOutcome::NotRunning
    };
    ModsStateOutcome {
        state,
        content_reload,
        game_running: gameproc::is_game_running(),
        look,
    }
}

/// Enable or disable a hand-picked set of mods.
#[tauri::command]
async fn mods_state_set(
    app: tauri::AppHandle,
    rels: Vec<String>,
    enabled: bool,
) -> Result<ModsStateOutcome, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
        let out = with_watcher_parked(&app, &cfg, || modstate::set_many(&cfg, &rels, enabled));
        Ok(finish_state_op(out, None))
    })
    .await
    .map_err(|e| format!("mods_state_set task failed: {e}"))?
}

/// Race mode: put on the preset's look and leave the game with only the content it needs.
///
/// `profile`/`bikeid` are optional — blank means "just do the content", for a preset used
/// purely as a content list.
#[tauri::command]
async fn mods_state_apply(
    app: tauri::AppHandle,
    name: String,
    profile: String,
    bikeid: String,
) -> Result<ModsStateOutcome, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
        let preset = preset_by_name(&app, &name)?;

        // Cosmetics first: they're the part that can fail loudly (a missing profile), and
        // failing before anything has moved leaves the library untouched.
        let look = if profile.trim().is_empty() || bikeid.trim().is_empty() {
            None
        } else {
            Some(apply_loadout_now(
                &app,
                &cfg,
                profile.trim(),
                bikeid.trim(),
                &preset.loadout,
                true,
            )?)
        };

        let plan = modstate::plan(&cfg, &preset, &sound_bikes_of(&app))
            .map_err(|e| format!("{e:#}"))?;
        let out = with_watcher_parked(&app, &cfg, || modstate::apply(&cfg, &plan));
        Ok(finish_state_op(out, look))
    })
    .await
    .map_err(|e| format!("mods_state_apply task failed: {e}"))?
}

/// Send mods to the recycle bin, enabled or parked.
#[tauri::command]
async fn mods_state_delete(
    app: tauri::AppHandle,
    rels: Vec<String>,
) -> Result<ModsStateOutcome, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
        let out = with_watcher_parked(&app, &cfg, || modstate::delete_many(&cfg, &rels));
        Ok(finish_state_op(out, None))
    })
    .await
    .map_err(|e| format!("mods_state_delete task failed: {e}"))?
}

/// Put everything back the way it was.
#[tauri::command]
async fn mods_state_restore_all(app: tauri::AppHandle) -> Result<ModsStateOutcome, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
        let out = with_watcher_parked(&app, &cfg, || modstate::restore_all(&cfg));
        Ok(finish_state_op(out, None))
    })
    .await
    .map_err(|e| format!("mods_state_restore_all task failed: {e}"))?
}

/// Normally `Info`. `MXB_LOG=debug` turns on the per-request traces that would otherwise
/// write a line per keystroke in the search box — the switch to flip when chasing a
/// Cloudflare block on a machine that can reproduce one.
fn log_level() -> log::LevelFilter {
    match std::env::var("MXB_LOG").unwrap_or_default().to_lowercase().as_str() {
        "trace" => log::LevelFilter::Trace,
        "debug" => log::LevelFilter::Debug,
        _ => log::LevelFilter::Info,
    }
}

/// The values of `GDK_BACKEND` this code has to tell apart. Anything else — `broadway`, or a
/// comma-separated list of fallbacks — is somebody being deliberate, and is left alone.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
enum Backend {
    #[default]
    Unset,
    X11,
    Wayland,
    Other,
}

/// What the session looks like, read once so the choice below is a pure function of it —
/// the only way to test any of this from a machine that isn't the one it's for.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
struct GraphicsEnv {
    /// The compositor's socket — set on any Wayland session, gamescope included.
    wayland: bool,
    /// An X server is reachable, real or XWayland.
    x_server: bool,
    /// What `GDK_BACKEND` already says, whether the session exported it or a player did.
    /// The EGL correction below keys off the backend GTK will *actually* use, which is this
    /// when it's set and our own choice when it isn't.
    gdk_backend: Backend,
    /// `EGL_PLATFORM=wayland`, which SteamOS exports and everything it launches inherits.
    egl_wayland: bool,
    /// `MXB_SAFE_GRAPHICS=1`, or a previous run that died before it painted anything.
    safe_mode: bool,
}

impl GraphicsEnv {
    fn read(safe_mode: bool) -> Self {
        let set = |key: &str| std::env::var_os(key).is_some_and(|v| !v.is_empty());
        let var = |key: &str| std::env::var(key).unwrap_or_default().trim().to_lowercase();
        Self {
            wayland: set("WAYLAND_DISPLAY"),
            x_server: set("DISPLAY"),
            gdk_backend: match var("GDK_BACKEND").as_str() {
                "" => Backend::Unset,
                "x11" => Backend::X11,
                "wayland" => Backend::Wayland,
                _ => Backend::Other,
            },
            egl_wayland: var("EGL_PLATFORM") == "wayland",
            safe_mode: safe_mode || std::env::var("MXB_SAFE_GRAPHICS").unwrap_or_default() == "1",
        }
    }
}

/// Whether a variable may overwrite one that is already set.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Force {
    /// A default. An explicit choice already in the environment wins.
    IfUnset,
    /// A correction. Set even over an existing value, because what is there cannot work.
    Always,
}

/// The environment WebKitGTK should start under. Several separate faults all end as a white
/// window or an abort, and each has its own knob here.
fn webview_env_defaults(env: GraphicsEnv) -> Vec<(&'static str, &'static str, Force)> {
    // DMA-BUF asks the WebKit our AppImage carries from Ubuntu 22.04 to negotiate buffers
    // with whatever Mesa the host ships; where that fails it fails silently, painting
    // nothing. The shared-memory fallback costs a copy per frame — imperceptible on a UI
    // of mostly static lists — and paints everywhere.
    let mut vars = vec![("WEBKIT_DISABLE_DMABUF_RENDERER", "1", Force::IfUnset)];

    // The other fault — WebKitGTK 2.46+ aborting because it can't create an EGL display —
    // was the bundled libwayland, and it is fixed where it was made: the AppImage no longer
    // carries those libraries at all (scripts/appimage-drop-bundled-wayland.sh). An AppImage
    // also exports `GDK_BACKEND=x11` from its own AppRun hook, before this process starts,
    // so on the machine this was written for the backend is already spoken for by the time
    // we look — which is why the correction below keys off the backend GTK will actually
    // use rather than off our own choice.
    //
    // What's left here is the hand-operated fallback: an X server is a second graphics stack
    // to land on when a machine still won't paint. Guarded on there being one — forcing the
    // backend without it trades a white screen for no window at all — and on nothing having
    // chosen already, so an explicit `GDK_BACKEND=wayland` still wins.
    let choose_x11 =
        env.gdk_backend == Backend::Unset && env.safe_mode && env.wayland && env.x_server;
    if choose_x11 {
        vars.push(("GDK_BACKEND", "x11", Force::IfUnset));
    }

    // Putting GTK on X11 was supposed to be the end of that abort, and on a Steam Deck it
    // wasn't: `GDK_BACKEND=x11` still died on `EGL_BAD_PARAMETER` before the window existed.
    // The missing half is that SteamOS exports `EGL_PLATFORM=wayland`, and that variable —
    // not the GDK backend — is what Mesa reads to decide which platform the *default* EGL
    // display belongs to, the display named in the message WebKit aborts on. Left as it
    // came, it hands an X11 session to the Wayland platform, the one pairing that cannot
    // work. So the two are made to agree.
    //
    // Unsetting it isn't enough: with `WAYLAND_DISPLAY` still in the environment, Mesa's own
    // detection picks Wayland straight back. And this one is set over whatever is there,
    // rather than only when unset, because what's there *is* the fault — a value inherited
    // from a session that knows nothing about which backend we went on to choose.
    let on_x11 = choose_x11
        || env.gdk_backend == Backend::X11
        || (env.gdk_backend == Backend::Unset && !env.wayland && env.x_server);
    if on_x11 && env.egl_wayland {
        vars.push(("EGL_PLATFORM", "x11", Force::Always));
    }

    // Last resort, and where a run lands after one that aborted: take the GPU out of it
    // entirely. Software rasterisation is also what gets past a host DRI driver too new for
    // the Mesa loader we bundle, which is the other way that EGL display creation fails.
    if env.safe_mode {
        vars.push(("WEBKIT_DISABLE_COMPOSITING_MODE", "1", Force::IfUnset));
        vars.push(("LIBGL_ALWAYS_SOFTWARE", "1", Force::IfUnset));
    }

    vars
}

/// Defaults, not overrides — anything already set explicitly wins, so a machine whose driver
/// stack handles the fast paths can ask for them back with `GDK_BACKEND=wayland`. The one
/// exception is marked [`Force::Always`] above, and is there to resolve a contradiction
/// rather than to express a preference.
///
/// Has to run before the first window is built, since WebKit reads these when it spawns the
/// web process, and before any other thread exists — being `main`'s first statement gives
/// both.
fn prepare_webview_env(safe_mode: bool) {
    let env = GraphicsEnv::read(safe_mode);
    let vars = if cfg!(target_os = "linux") {
        webview_env_defaults(env)
    } else if cfg!(windows) {
        webview2_env_defaults(env)
    } else {
        Vec::new()
    };
    for (key, value, force) in vars {
        if force == Force::Always || std::env::var_os(key).is_none() {
            std::env::set_var(key, value);
        }
    }
    // An extension that draws on parts in the game (`display.write`) runs in a background
    // frame. Behind the game or in the tray, WebView2 would otherwise slow its timers to once
    // a second and pause its video, and the part in the game would freeze. Only then, so the
    // app costs nothing extra in the background for everyone else.
    if cfg!(windows) && mxb_core::extensions::wants_displays_at_startup() {
        const KEY: &str = "WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS";
        let mut args = std::env::var(KEY).unwrap_or_default();
        for flag in DISPLAY_FLAGS {
            if !args.split_whitespace().any(|a| a == *flag) {
                if !args.is_empty() {
                    args.push(' ');
                }
                args.push_str(flag);
            }
        }
        std::env::set_var(KEY, args);
    }
}

/// WebView2 flags that keep a hidden or covered window's frames running at full speed.
const DISPLAY_FLAGS: &[&str] = &[
    "--disable-background-timer-throttling",
    "--disable-renderer-backgrounding",
    "--disable-backgrounding-occluded-windows",
    "--disable-background-media-suspend",
];

/// Ordinary defaults: whatever [`webview_env_defaults`] settles on for the session.
const TIER_DEFAULT: u8 = 0;
/// Every knob at once, GPU included. The last thing there is to try, so nothing escalates
/// past it.
const TIER_SAFE: u8 = 1;

/// The bundle identifier, from `tauri.conf.json`. Duplicated because the record below is
/// read before Tauri exists to be asked.
const APP_IDENTIFIER: &str = "com.frost.mxbikes";

/// How far the last run got.
///
/// A failed EGL display is not an error anyone can catch: WebKitGTK prints one line and
/// aborts the process, before the window is on screen and with nothing for the app to
/// handle. So the tier is written down on the way in and marked again once the page has
/// actually loaded, and a run that finds the previous attempt still unmarked knows it died
/// getting there — and starts one tier safer.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
struct GraphicsAttempt {
    tier: u8,
    /// Set once the webview has loaded a page, which is proof the web process survived.
    painted: bool,
    /// The build that tried it. A new version gets to try the fast path again rather than
    /// inheriting a verdict about libraries it may no longer be built against.
    version: String,
}

/// Where to start, given what the last run left behind.
fn next_graphics_tier(last: Option<&GraphicsAttempt>, version: &str) -> u8 {
    match last {
        // Nothing recorded, or a record from a build that isn't this one.
        None => TIER_DEFAULT,
        Some(a) if a.version != version => TIER_DEFAULT,
        // It painted. Start where it worked — including at tier 0, which is the common case
        // and costs the machine nothing.
        Some(a) if a.painted => a.tier.min(TIER_SAFE),
        // It didn't. Whatever we tried, try less of it.
        Some(a) => a.tier.saturating_add(1).min(TIER_SAFE),
    }
}

/// The folder `profile_local_data_dir` resolves to, read before there is an app handle to ask.
fn graphics_attempt_path() -> Option<std::path::PathBuf> {
    Some(mxb_core::config::local_data_root()?.join("graphics-attempt.json"))
}

fn read_graphics_attempt() -> Option<GraphicsAttempt> {
    let raw = std::fs::read_to_string(graphics_attempt_path()?).ok()?;
    serde_json::from_str(&raw).ok()
}

/// Best-effort throughout: a machine that can't write this file should still start, it just
/// won't remember. Logged rather than surfaced — it changes nothing the player can act on.
fn write_graphics_attempt(tier: u8, painted: bool) {
    let Some(path) = graphics_attempt_path() else {
        return;
    };
    let record = GraphicsAttempt {
        tier,
        painted,
        version: env!("CARGO_PKG_VERSION").to_string(),
    };
    let written = path
        .parent()
        .map(std::fs::create_dir_all)
        .transpose()
        .and_then(|_| serde_json::to_string(&record).map_err(std::io::Error::other))
        .and_then(|json| std::fs::write(&path, json));
    if let Err(e) = written {
        log::warn!("[graphics] couldn't record the launch attempt: {e}");
    }
}

/// The tier this run started under, so the page-load hook can mark the right one good.
static GRAPHICS_TIER: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(TIER_DEFAULT);

/// Decide the tier and apply it. Only the decision is remembered here — the record isn't
/// written until the window is about to be built, because a second launch exits inside the
/// single-instance guard before that point, and a marker it left behind would read as a
/// crash and drop the *next* real launch into safe graphics for nothing.
fn begin_graphics_attempt() {
    // The record is a Linux story: only there does a failed EGL display abort the process
    // before anything can catch it. The environment itself is settled on every platform,
    // because WebView2 has a safe-graphics lever of its own.
    let tier = if cfg!(target_os = "linux") {
        // `MXB_SAFE_GRAPHICS=0` is the way back out: it ignores the record, so a machine
        // pinned to software rendering by one bad launch — a kill during startup looks
        // exactly like an abort from here — can be put back on the fast path without
        // hunting for a file.
        match std::env::var("MXB_SAFE_GRAPHICS").unwrap_or_default().as_str() {
            "0" => TIER_DEFAULT,
            "1" => TIER_SAFE,
            _ => next_graphics_tier(read_graphics_attempt().as_ref(), env!("CARGO_PKG_VERSION")),
        }
    } else {
        TIER_DEFAULT
    };
    GRAPHICS_TIER.store(tier, std::sync::atomic::Ordering::Relaxed);
    prepare_webview_env(tier >= TIER_SAFE);
}

/// The environment WebView2 should start under.
///
/// Nothing by default — WebView2 paints on virtually every Windows machine. `MXB_SAFE_GRAPHICS=1`
/// takes the GPU out of it, which is the lever to pull for a window that came up black and
/// stayed that way: a first frame that never arrives is the GPU path failing.
fn webview2_env_defaults(env: GraphicsEnv) -> Vec<(&'static str, &'static str, Force)> {
    if !env.safe_mode {
        return Vec::new();
    }
    vec![(
        "WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS",
        "--disable-gpu",
        Force::IfUnset,
    )]
}

/// Whether this process is running under Wine — CrossOver, Whisky, Kegworks or plain Wine.
///
/// `ntdll` exports `wine_get_version` under Wine and never on real Windows, which is the
/// check Wine documents for programs that need to tell. It matters here because Wine's
/// `ole32` faults inside `RegisterDragDrop`: the app came up as a transparent window and
/// died in `ole32` from its own window procedure, with WebView2 already running.
#[cfg(windows)]
fn under_wine() -> bool {
    use std::os::raw::{c_char, c_void};

    extern "system" {
        fn GetModuleHandleA(name: *const c_char) -> *mut c_void;
        fn GetProcAddress(module: *mut c_void, name: *const c_char) -> *mut c_void;
    }

    // SAFETY: both take a NUL-terminated name and return null rather than failing. `ntdll`
    // is always already loaded, so this never brings a library in.
    unsafe {
        let ntdll = GetModuleHandleA(b"ntdll.dll\0".as_ptr() as *const c_char);
        !ntdll.is_null()
            && !GetProcAddress(ntdll, b"wine_get_version\0".as_ptr() as *const c_char).is_null()
    }
}

#[cfg(not(windows))]
fn under_wine() -> bool {
    false
}

/// Whether to register the OS drag-drop handler on the main window.
///
/// Under Wine it is what crashes the app, so it comes off there and stays on everywhere
/// else — a Windows player keeps the dropzone. `MXB_DRAG_DROP` forces the answer either way
/// (`0` off, `1` on) so one build can be tried both ways.
fn drag_drop_enabled() -> bool {
    match std::env::var("MXB_DRAG_DROP").ok().as_deref() {
        Some("0") => false,
        Some("1") => true,
        _ => !under_wine(),
    }
}

fn main() {
    // A release build aborts on panic and has no console: without this, a panic or a native
    // crash anywhere ends the app with nothing in its log (0.19.2-beta.2/3 died that way).
    crashlog::install();

    // Before anything else: in a release build, refuse to run under a debugger. A live
    // debugger attached to the process defeats the static hardening the release profile
    // pays for (stripped symbols, fat LTO, no debug info), so this is the runtime half of
    // it. No-op in debug builds, so `tauri dev` and the tests stay debuggable. See
    // `antidebug`.
    antidebug::guard();

    devdirs::isolate_webviews();

    // A copy of this binary, asked for a Steam app ticket and nothing else. It prints the
    // ticket and exits, and the app proper never touches Steam's API itself.
    //
    // That separation is the whole point: `SteamAPI_Init` tells the Steam client that the
    // calling process *is* MX Bikes, and Steam then refuses to launch the game for a
    // `steam://rungameid` — it already has one running. Reading the master list used to do
    // that inside this process, which left every Steam launch in the app doing nothing at all.
    //
    // It runs here, before the single-instance guard, so the helper is not mistaken for
    // somebody opening a second copy of the app and killed before it answers.
    #[cfg(worldnet)]
    if let Some(code) = worldnet::ticket_cli() {
        std::process::exit(code);
    }

    // `MXB App --mcp`: the stdio MCP bridge an AI agent's client launches. It relays to the
    // running app and never starts one, so it goes before the single-instance guard for the
    // same reason as the ticket helper above. See `extmcp.rs`.
    if let Some(code) = mxb_core::extmcp::bridge_cli() {
        std::process::exit(code);
    }

    // `MXB App --cleanup-game`: the uninstaller taking our plugins back out of the game.
    // Before the single-instance guard too: it must never show or start the app.
    if let Some(code) = game_cleanup::cli() {
        std::process::exit(code);
    }

    begin_graphics_attempt();

    let builder = tauri::Builder::default();

    // One app, one process. Closing the window parks MXB App in the tray rather than
    // quitting it, so without this a second launch doesn't reveal the copy already
    // running — it builds a whole new one: another window, another tray icon, another
    // FrostMod, another mod watcher. Five launches in a day left five of everything, and
    // only the tray overflow to clean them up from.
    //
    // Registered before every other plugin: the guard's setup hook is what kills the
    // second process, and it should do so before anything else has started work that
    // would then need unwinding. `show_main` is the same path the tray's "Show MXB App"
    // takes, so relaunching behaves exactly like clicking the tray icon.
    //
    // Release builds only, for the same reason close-to-tray is (see `CloseRequested`
    // below): a `tauri dev` run must still start while the installed MXB App is sitting
    // in the tray, otherwise it would silently exit and just re-show the shipped app.
    //
    // The updater's restart is safe against this by construction, and it's worth knowing
    // why, because it looks like it shouldn't be: a restart spawns the replacement before
    // this process is gone, so a guard still held would make the new app mistake itself
    // for a second copy and quit — an update that leaves nothing running. It doesn't,
    // because `relaunch()` goes through `request_restart()`, and Tauri hands plugins
    // `RunEvent::Exit` — where this one releases the guard — before it spawns anything.
    // A restart that skipped the event loop would not be safe.
    #[cfg(not(debug_assertions))]
    let builder = builder.plugin(tauri_plugin_single_instance::init(|app, argv, _cwd| {
        log::info!("another instance was launched — showing the window already running");
        show_main(app);
        // Windows and Linux deliver an `mxb://` link by launching the app with the URL as
        // its only argument, so with the app already up the link arrives *here* and
        // nowhere else. Without this hand-off, every shared link clicked while MXB App is
        // running would do nothing but raise the window.
        #[cfg(any(windows, target_os = "linux"))]
        {
            use tauri_plugin_deep_link::DeepLinkExt;
            app.deep_link().handle_cli_arguments(argv.iter());
        }
        // macOS delivers links through `on_open_url` instead, so nothing reads the
        // arguments there.
        #[cfg(not(any(windows, target_os = "linux")))]
        let _ = argv;
    }));

    builder
        // Thumbnails for both catalogs, served from a disk cache instead of refetched on
        // every scroll. Registered here rather than per-window so the overlay — which
        // renders the same `ModCard` — gets it too.
        //
        // Asynchronous, so a cache miss that has to reach the origin never blocks the
        // webview's protocol thread.
        //
        // A URI scheme is not a permission subject, so no capability file changes with this.
        // If a CSP is ever enabled in `tauri.conf.json` (currently `null`), it must allow
        // `img-src imgcache: http://imgcache.localhost` or every thumbnail goes blank.
        .register_asynchronous_uri_scheme_protocol(imgcache::SCHEME, imgcache::handle)
        .plugin(
            tauri_plugin_log::Builder::new()
                .level(log_level())
                // Local time, not UTC. FrostMod's log is stamped in local time, and a
                // support thread that has to hold a timezone offset in its head while
                // reading the two side by side gets read wrong.
                .timezone_strategy(tauri_plugin_log::TimezoneStrategy::UseLocal)
                .targets([
                    tauri_plugin_log::Target::new(tauri_plugin_log::TargetKind::Stdout),
                    tauri_plugin_log::Target::new(devdirs::log_target()),
                ])
                .build(),
        )
        .plugin(tauri_plugin_shell::init())
        // `mxb://` links, so an invite can be handed out as something to click rather than
        // a code to transcribe. See `handle_deep_link`.
        .plugin(tauri_plugin_deep_link::init())
        .plugin(tauri_plugin_dialog::init())
        // Copying happens minutes after the click that started it — a share code is
        // born when the upload lands — so the web clipboard's focus and gesture rules
        // rule it out. This writes from the process instead.
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            None,
        ))
        // The overlay's hotkey has to fire while MX Bikes holds keyboard focus.
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .manage(FrostmodProcess::default())
        .manage(ModWatcher::default())
        .manage(ProfileWatcher::default())
        .manage(ProfileCheckState::default())
        .manage(PaintWatcher::default())
        .manage(LookWatcher::default())
        .manage(SourceWatcher::default())
        .manage(shop_session::ShopSession::default())
        .manage(hub_session::HubSession::default())
        .manage(voice::Monitor::default())
        .manage(voice::session::Session::default())
        .setup(|app| {
            // The loopback endpoint the MCP bridge talks to. It answers nothing until the
            // person turns on "Let AI agents connect".
            mxb_core::extmcp::start(app.handle().clone());
            log::info!("MXB App {} starting", env!("CARGO_PKG_VERSION"));
            // Before anything can seal or unseal a key, which loads `mxbsecure.dll` into this
            // process: an older install's DLL left beside the exe killed the app on start.
            secure_launch::purge_stale_dlls(app.handle());
            // The Game SDK: FrostMod's live feed for extensions, the opt-in local endpoint and
            // MCP. Reads only; the endpoint stays closed until turned on in Settings.
            gamesdk::manage(app.handle());

            // Before anything else, and before a window exists to flash: if a previous run was
            // told this installation is blocked, refuse now — instantly, and without needing the
            // network. `enforce_marker` shows the message and ends the process. A clean install
            // has no marker and sails past. See `gate.rs` for why the reason it gives is not the
            // real one.
            gate::enforce_marker(app.handle());
            // And ask the server afresh, off the startup path: this is what blocks a newly-banned
            // install on its first run, and what lets a lifted ban back in by clearing the marker.
            tauri::async_runtime::spawn(gate::check(app.handle().clone()));
            // And again every half hour while it runs, so a ban reaches an app left open all
            // evening rather than on its next launch.
            gate::watch(app.handle());

            // The main window is `"create": false` in tauri.conf.json so it is built here
            // rather than by Tauri's own startup loop, which is the only way to decide the
            // drag-drop handler per run: it can only be turned off while the window is
            // being built. Everything else about the window still comes from the config,
            // the macOS overrides in `tauri.macos.conf.json` included — and that file
            // replaces this array wholesale, so it has to repeat `"create": false` or
            // Tauri opens `main` itself and the build below aborts on the duplicate.
            let drag_drop = drag_drop_enabled();
            log::info!("wine={} drag-drop-handler={}", under_wine(), drag_drop);
            // The single-instance guard has had its say by now, so this process is the one
            // that will actually build a window: safe to claim the attempt. On Linux the
            // next statement is where a broken EGL stack takes the whole process down.
            let tier = GRAPHICS_TIER.load(std::sync::atomic::Ordering::Relaxed);
            if cfg!(target_os = "linux") {
                write_graphics_attempt(tier, false);
            }
            firstpaint::claim_parked(app.handle());
            for window_config in app
                .config()
                .app
                .windows
                .iter()
                .filter(|w| w.label == MAIN_WINDOW)
            {
                let mut builder =
                    tauri::WebviewWindowBuilder::from_config(app.handle(), window_config)?
                        // Also what puts the window on screen: it is hidden until the
                        // document is there to show, and a hidden webview never composites
                        // — so waiting for a painted frame here would wait forever.
                        .on_page_load(|window, payload| {
                            log::info!("[startup] main window {:?}", payload.event());
                            if payload.event() == tauri::webview::PageLoadEvent::Finished {
                                firstpaint::loaded(window.app_handle());
                            }
                        });
                if !drag_drop {
                    builder = builder.disable_drag_drop_handler();
                }
                // Proof of life for the tier above. A load event can only come from a web
                // process that started, and a broken EGL stack takes that process down
                // before it ever reaches one — so the first event, rather than the finished
                // one, is both enough to clear the tier and the harder of the two to miss.
                // Fires again on every navigation, and only the first is news.
                if cfg!(target_os = "linux") {
                    let marked = std::sync::atomic::AtomicBool::new(false);
                    builder = builder.on_page_load(move |_, _| {
                        if !marked.swap(true, std::sync::atomic::Ordering::Relaxed) {
                            write_graphics_attempt(tier, true);
                        }
                    });
                }
                builder.build()?;
            }
            // The window is built hidden and revealed by `window_painted`; this is what
            // rescues it when that never arrives.
            firstpaint::arm(app.handle());
            // A blank webview leaves nothing else behind to diagnose from, so record the
            // session this run started under and every knob `prepare_webview_env` settled on.
            if cfg!(target_os = "linux") {
                let on = |key: &str| std::env::var(key).unwrap_or_default() == "1";
                log::info!(
                    "webview env: appimage={} wayland={} x_server={} gdk_backend={} \
                     egl_platform={} dmabuf_disabled={} compositing_disabled={} \
                     software_gl={} tier={}",
                    std::env::var_os("APPIMAGE").is_some(),
                    std::env::var_os("WAYLAND_DISPLAY").is_some(),
                    std::env::var_os("DISPLAY").is_some(),
                    std::env::var("GDK_BACKEND").unwrap_or_else(|_| "default".into()),
                    std::env::var("EGL_PLATFORM").unwrap_or_else(|_| "default".into()),
                    on("WEBKIT_DISABLE_DMABUF_RENDERER"),
                    on("WEBKIT_DISABLE_COMPOSITING_MODE"),
                    on("LIBGL_ALWAYS_SOFTWARE"),
                    tier,
                );
            }
            if cfg!(windows) {
                log::info!(
                    "webview env: webview2_args={:?}",
                    std::env::var("WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS").unwrap_or_default(),
                );
            }
            if let Ok(dir) = app.path().profile_local_data_dir() {
                log::info!("data dir (config/session/frostmod): {}", dir.display());
            }
            // Linux and macOS drive FrostMod by leaving a file in its folder — the one
            // thing this side of the Wine prefix can reach. Told once here, because the
            // senders are called from watchers that hold no handle to resolve a data dir
            // with.
            #[cfg(any(target_os = "linux", target_os = "macos"))]
            frostmod::set_command_dir(frostmod_manage::frostmod_dir(app.handle()));
            if let Ok(dir) = app.path().profile_log_dir() {
                log::info!("log dir: {}", dir.display());
            }

            {
                use tauri_plugin_deep_link::DeepLinkExt;
                // Windows and Linux bind the scheme at runtime rather than at install, so a
                // build run from a folder — or a dev build — still answers `mxb://`. macOS
                // takes it from the bundle's Info.plist and has no runtime equivalent.
                // A dev profile (`MXB_DEV_PROFILE_ROOT`, debug builds only) is a test run beside
                // a real install: it must not take `mxb://` away from the app the player uses.
                #[cfg(any(windows, target_os = "linux"))]
                if mxb_core::config::dev_profile_root().is_some() {
                    log::info!("[deep-link] dev profile: leaving the mxb:// scheme to the installed app");
                } else if let Err(e) = app.deep_link().register_all() {
                    // Not fatal: everything except the link still works, and on a locked-down
                    // machine this is the one part that can legitimately be refused.
                    log::warn!("[deep-link] couldn't register the mxb:// scheme: {e}");
                }
                let handle = app.handle().clone();
                app.deep_link().on_open_url(move |event| {
                    let urls: Vec<String> = event.urls().iter().map(|u| u.to_string()).collect();
                    handle_deep_link(&handle, &urls);
                });
            }

            let show = MenuItem::with_id(app, "show", "Show MXB App", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show, &quit])?;
            let _tray = TrayIconBuilder::with_id("main")
                .icon(app.default_window_icon().unwrap().clone())
                .tooltip("MXB App")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "show" => show_main(app),
                    "quit" => {
                        frostmod_manage::stop(&app.state::<FrostmodProcess>());
                        usage::flush_on_exit(app);
                        app.exit(0);
                    }
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        show_main(tray.app_handle());
                    }
                })
                .build(app)?;

            let handle = app.handle();
            log::info!(
                "config: {} ({})",
                config::config_path(handle).display(),
                if config::exists(handle) { "found" } else { "missing" },
            );
            // `load_or_detect` rebuilds a missing/unreadable config from the standard
            // MX Bikes folder, so a lost config no longer means a trip through setup.
            if let Some(mut cfg) = config::load_or_detect(handle) {
                // Check both folders before anything uses them: a blank install folder is
                // auto-detected, one that doesn't hold the executable (a `Documents\PiBoSo`
                // saved by an older setup, a game moved to another library) is replaced by
                // Steam's real install, and a user folder that moved is found again. The
                // watchers below start on the corrected folders, so no restart is asked for.
                if let Some(fixed) = repair_game_folders(handle, "startup", true, false) {
                    cfg = fixed;
                }
                watch_game_folders(handle);
                let manager = handle.autolaunch();
                // A dev profile shares the product name, and so the login item, with the
                // installed app: reconciling it here would rewrite the player's startup entry.
                let dev_profile = mxb_core::config::dev_profile_root().is_some();
                let stale = !dev_profile && cfg.autostart_binding_rev < config::AUTOSTART_BINDING_REV;
                // Every call below is keyed on the *current* product name, so none of them
                // can see the entry the rename orphaned. Clear it before they run — but read
                // its veto first: a player who switched the app off in Task Manager did so
                // under the old name, and the new name carries no flag yet. Without carrying
                // it over, the reconcile below sees "wanted, not enabled, not vetoed" and
                // quietly switches it back on, which is the regression `Autostart::Adopt`
                // exists to prevent.
                let legacy_vetoed = if stale {
                    let vetoed = startup_vetoed(LEGACY_APP_NAME);
                    delete_legacy_login_item(LEGACY_APP_NAME);
                    vetoed
                } else {
                    false
                };
                let mut cfg_dirty = false;
                let action = if dev_profile {
                    log::info!("dev profile: leaving the login item to the installed app");
                    Autostart::Leave
                } else {
                    autostart_action(
                        cfg.launch_at_startup,
                        manager.is_enabled().unwrap_or(false),
                        startup_vetoed(&handle.package_info().name) || legacy_vetoed,
                        stale,
                    )
                };
                match action {
                    Autostart::Enable => {
                        let _ = manager.enable();
                    }
                    Autostart::Rebind => {
                        log::info!("re-binding the login item to this build's binary");
                        let _ = manager.disable();
                        let _ = manager.enable();
                    }
                    Autostart::Disable => {
                        let _ = manager.disable();
                    }
                    Autostart::Adopt => {
                        log::info!(
                            "Windows' startup list has the app switched off — turning \
                             Launch at startup off to match"
                        );
                        cfg.launch_at_startup = false;
                        cfg_dirty = true;
                    }
                    Autostart::Leave => {}
                }
                if stale {
                    cfg.autostart_binding_rev = config::AUTOSTART_BINDING_REV;
                    cfg_dirty = true;
                }
                if cfg_dirty {
                    let _ = config::save(handle, &cfg);
                }
                if cfg.auto_run_frostmod && frostmod_manage::is_installed(handle) {
                    let state = handle.state::<FrostmodProcess>();
                    // Not `let _ =`: a FrostMod that refused to start at launch is the
                    // reason half the "FrostMod isn't working" reports exist, and it used
                    // to leave nothing behind in the log to say so.
                    if let Err(e) = frostmod_manage::start(handle, &state) {
                        log::warn!("FrostMod didn't start at launch: {e:#}");
                    }
                }
                if cfg.watch_mods_reload {
                    let watcher = handle.state::<ModWatcher>();
                    modwatch::start(handle, &watcher, &cfg.mods_path);
                }
                // Catch up on whatever changed while the app was shut. The folder watcher
                // above only sees changes from here on, and it is a setting the player can
                // turn off — so without this pass, mods deleted between sessions would never
                // be noticed at all.
                ledger_reconcile_detached(handle);
                // Paint sync, both directions, from the moment the app opens:
                //  * publish, because the look may have changed in the game's garage while
                //    the app was shut, and nothing would ever have noticed;
                //  * watch, so the same change during this session is noticed as it happens.
                // The publish no-ops when paint sync is turned off; the watching is also
                // what keeps the look watcher pointed at the right files, which has nothing
                // to do with sync.
                publish_paints_soon(handle, &cfg, None);
                // Always started: it also watches `global.ini` for a profile the game can't load.
                let profiles = handle.state::<ProfileWatcher>();
                profilewatch::start(handle, &profiles, &cfg.profiles_dir(), watches_looks(&cfg));
                profilecheck::refresh(handle, &cfg.profiles_dir());
                // And watch the paints the rider is wearing, so saving one over the top
                // while the game runs reaches the game.
                watch_worn_paints(handle);
            } else {
                log::info!("no MX Bikes folder found — showing first-run setup");
            }
            // Outside the branch above on purpose: the overlay key and push-to-talk have
            // nothing to do with where the game is installed, and `start_link` below tells
            // MXB Coach this app is here and holding the key for both. Bound only inside it,
            // an install with no game folder yet announced itself as the holder and then
            // bound nothing — so Coach let go, MXB App never took it, and the key was held
            // by nobody.
            //
            // A combo another app already owns shouldn't stop the app from starting
            // — Settings reports the state and lets the player pick another.
            //
            // Read back rather than reusing the binding above: it lives inside that branch,
            // which doesn't run without a game folder, and the branch may have saved changes
            // to it. The defaults carry the default combo, which is the right key to bind
            // when there is no config yet.
            let hotkey_cfg = config::load(handle).unwrap_or_default();
            if let Err(e) = overlay::register(handle, &hotkey_cfg) {
                log::warn!("overlay hotkey not registered: {e}");
            }
            // Notice the game starting (Steam or Play button) to re-arm FrostMod for the
            // session and check the mods folder is really on disk.
            // Crash repair: a Race mode journal still on disk means a session whose mods
            // never came back — the app was closed or killed before the game exited. Put
            // them back now, unless the game is up, in which case its exit does it.
            {
                let handle = handle.clone();
                tauri::async_runtime::spawn_blocking(move || {
                    racemode::restore_if_idle(&handle, "startup found a Race mode journal")
                });
            }
            // The same for view-only paints: a session the app never saw end (killed, crashed)
            // left them on disk. Swept now unless the game is up, whose exit does it.
            {
                let handle = handle.clone();
                tauri::async_runtime::spawn_blocking(move || {
                    viewonly::sweep_if_idle(&handle, "app start");
                });
            }
            sessionwatch::start(handle);
            serverhold::start();
            // The link to MXB Coach: one overlay key for both apps.
            overlay::start_link(handle);
            secure_launch::watch(handle);
            #[cfg(mxbsecure)]
            watch_lease(handle);
            #[cfg(mxbsecure)]
            register_secure_key_check();
            // Voice follows the rider onto whatever server they join, and off it again.
            // There is nothing to press: the supervisor is the whole of "joining a room".
            voice::session::start(handle);
            // Tells accepted friends which server the rider is on, unless they switched it off.
            friends::start(handle);
            shop_session::load_session(handle);
            hub_session::load_session(handle);
            shop_catalog_session::load(handle);
            mxb_session::load(handle);
            imgcache::start_maintenance(handle);
            memwatch::start();
            // Anonymous counters. Started last of the startup tasks and after the config
            // work above, because the install id it mints is saved into that same config.
            usage::start(handle, usage::MANAGER);
            // The survey prompt. Started beside the counters and gated on the same consent:
            // it answers the question counters cannot, which is whether any of this is any
            // good. Nothing is fetched or asked when either switch is off.
            mxb_core::survey::start(handle, usage::MANAGER);
            // Whether the account has the supporter pack, cached for offline use.
            mxb_core::supporter::start(handle);
            // The support card's launch count. Counted whatever the build; whether it is ever shown
            // is decided in `support::due`.
            mxb_core::support::start(handle, usage::MANAGER);
            // Warm an empty address book from the shared one, once, before anybody needs it.
            // The Servers tab already rebuilds its whole list with `GETINFO` when the master
            // won't answer — but only from addresses this install has been told about, so on a
            // fresh install that fallback has nothing to fall back to. Doing it here rather
            // than waiting for the first failure means the book is ready before the outage
            // instead of during it, when the control plane is exactly what a player's flaky
            // afternoon may also be failing to reach.
            {
                let handle = handle.clone();
                tauri::async_runtime::spawn(async move {
                    if serverbook::load(&handle).is_empty() {
                        roster::seed(&handle).await;
                    }
                });
            }
            // Keep the server list warm from here on. The tab used to be the only thing that
            // ever read the master, which made every visit wait for a sweep and made an install
            // that never opened the tab invisible to the shared book and to the outage count.
            serverwatch::start(handle);
            // Only registers the result listener and stashes the handle — the hidden window
            // isn't built until something is actually refused.
            mxb_fetch::init(handle);
            // The WebView's real user-agent (logged, and borrowed by the mods client), and
            // whether an earlier session left a live cf_clearance to start on.
            mxb_fetch::inspect_on_startup(handle);
            // Same again for the shop's signed-in half. Nothing opens until the purchases tab
            // is actually used, so a user who never signs in never pays for the window.
            shop_fetch::init(handle);
            Ok(())
        })
        .on_window_event(|window, event| {
            // The overlay is a HUD over a running game, so clicking back into the game
            // has to put it away — an unfocused webview stops repainting and leaves an
            // empty frame over the game that still eats clicks.
            if let WindowEvent::Focused(false) = event {
                if window.label() == overlay::LABEL {
                    overlay::on_focus_lost(window.app_handle());
                    return;
                }
            }
            if let WindowEvent::CloseRequested { api, .. } = event {
                // Closing the overlay (Alt+F4, its own button) parks it rather than
                // destroying it, so the next hotkey press doesn't rebuild the webview.
                if window.label() == overlay::LABEL {
                    api.prevent_close();
                    let _ = overlay::hide(window.app_handle());
                    return;
                }
                // Everything else — the clearance check, the shop login — closes for real.
                if !parks_in_tray(window.label()) {
                    return;
                }
                let cfg = config::load(window.app_handle()).unwrap_or_default();
                let painted = firstpaint::painted();
                if parks_on_close(painted, cfg.run_in_background) {
                    api.prevent_close();
                    let _ = window.hide();
                    return;
                }
                // Closing for real: this is the last chance to report the session, and a
                // short one would otherwise never be counted at all.
                usage::flush_on_exit(window.app_handle());
                if !painted {
                    log::warn!(
                        "[startup] closing a main window that never painted — quitting \
                         rather than parking it in the tray"
                    );
                    frostmod_manage::stop(&window.app_handle().state::<FrostmodProcess>());
                }
            }
        })
        // Wrapped rather than passed straight in: `ipc_allowed` closes the hole that giving
        // the hidden mxb-mods.com window a capability would otherwise open. See its doc.
        .invoke_handler({
            // The macro is generic over the runtime; naming `Wry` here is what lets the
            // wrapper below infer what it is wrapping.
            let handler: fn(tauri::ipc::Invoke<tauri::Wry>) -> bool = tauri::generate_handler![
            window_painted,
            take_deep_link,
            friends::set_reshade_warning_dismissed,
            mxb_core::extensions::ext_list,
            mxb_core::extensions::ext_inspect_file,
            mxb_core::extensions::ext_inspect_url,
            mxb_core::extensions::ext_install,
            mxb_core::extensions::ext_set_enabled,
            mxb_core::extensions::ext_set_auto_update,
            mxb_core::extensions::ext_set_permissions,
            mxb_core::extensions::ext_uninstall,
            mxb_core::extensions::ext_set_developer_mode,
            mxb_core::extensions::ext_read_text,
            mxb_core::extensions::ext_read_asset,
            mxb_core::extensions::ext_check_updates,
            mxb_core::extensions::ext_coach_sessions,
            gamesdk::gamesdk_status,
            gamesdk::gamesdk_set_enabled,
            gamesdk::gamesdk_rotate_token,
            gamesdk::gamesdk_snapshot,
            gamesdk::gamesdk_track,
            gamesdk::display_frame,
            gamesdk::display_presses,
            gamesdk::display_input,
            display_page::display_page_frame,
            display_page::display_page_close,
            display_page::display_page_go,
            display_page::display_page_back,
            display_page::display_page_url,
            display_page::display_page_input,
            gamesdk::gamesdk_watch,
            mxb_core::extmcp::ext_mcp_reply,
            mxb_core::extmcp::ext_mcp_status,
            mxb_core::extmcp::ext_set_mcp_enabled,
            mxb_core::extensions::ext_catalog_search,
            mxb_core::extensions::ext_catalog_get,
            mxb_core::extensions::ext_catalog_latest,
            mxb_core::extensions::ext_catalog_inspect,
            mxb_core::extensions::ext_catalog_installed,
            mxb_core::extensions::ext_catalog_rate,
            mxb_core::extensions::ext_catalog_my_rating,
            mxb_core::extpublish::ext_publish_check,
            mxb_core::extpublish::ext_author_key_backup,
            mxb_core::extpublish::ext_author_key_restore,
            mxb_core::extpublish::ext_publish,
            mxb_core::extpublish::ext_my_listings,
            mxb_core::extpublish::ext_request_verified,
            studio_install,
            launch_studio,
            scan_rider_targets,
            scan_bike_targets,
            reveal_in_explorer,
            open_game_folder,
            open_ransomware_protection,
            presets_save,
            list_games,
            get_config,
            experimental_state,
            paint_sync_not_sharing,
            bike_preview_available,
            set_guid,
            scan_library,
            is_configured,
            create_config,
            complete_setup,
            normalize_game_folder,
            inspect_game_folder,
            launch_stall_reason,
            mxb_core::viewer::app_platform,
            search_mods,
            probe_download_size,
            get_mod_detail,
            get_mod_ratings,
            mods_verify_reset,
            get_installed_mods,
            mxb_core::trackview::get_pkz_meta_cached,
            mxb_core::trackview::get_pkz_meta,
            mxb_core::trackview::get_pkz_preview,
            mxb_core::trackview::read_track_info,
            mxb_core::trackview::load_track_terrain,
            mxb_core::trackview::load_track_overview,
            mxb_core::trackview::load_track_scenery,
            mxb_core::trackview::load_track_surfaces,
            mxb_core::trackview::read_track_placements,
            mxb_core::trackview::load_track_backdrop,
            mxb_core::trackview::load_track_ground,
            mxb_core::trackview::load_track_ground_layers,
            mxb_core::trackview::diagnose_track,
            mxb_core::trackview::resolve_track_source,
            mxb_core::trackview::list_stock_tracks,
            mxb_core::viewer::unpack_paint,
            mxb_core::viewer::texture_bytes,
            mxb_core::viewer::watch_paint_files,
            mxb_core::viewer::watch_viewer_source,
            content_secure_available,
            set_mxbsecure_enabled,
            mxbsecure_unlock,
            mxbsecure_install_info,
            mxbsecure_auto_unlock,
            mxbsecure_repair_keys,
            mxbsecure_status,
            steam_link_start,
            steam_link_status,
            recheck_gate,
            gate_verdict,
            mxb_core::viewer::load_bike_model,
            mxb_core::viewer::preview_model_swap,
            mxb_core::viewer::load_rider_model,
            mxb_core::viewer::load_rider_body_model,
            mxb_core::viewer::load_gear_model,
            mxb_core::viewer::load_stock_gear_model,
            mxb_core::viewer::list_gear_paints,
            mxb_core::viewer::list_installed_gear_paints,
            scan_model_swaps,
            apply_model_swap,
            bike_folders,
            model_swap_liveries,
            move_model_swap,
            delete_model_swap,
            list_bike_liveries,
            set_model_paints,
            scan_sound_swaps,
            apply_sound_swap,
            bind_sound,
            unbind_sound,
            reshade_status,
            set_reshade_path,
            apply_reshade_preset,
            delete_reshade_preset,
            health_check,
            set_reshade_enabled,
            graphics_preset_status,
            set_graphics_preset,
            open_photo_folder,
            convert_hires_shots,
            move_empty_tyre_folders,
            detect_loose_swaps,
            register_loose_swaps,
            detect_orphaned_setup,
            repair_orphaned_setup,
            disable_all_model_swaps,
            add_to_library,
            cancel_install,
            import_file,
            plan_drop,
            repreview_drop,
            commit_drop,
            cancel_drop,
            move_mod,
            uninstall_mod,
            storage::storage_scan,
            storage::storage_duplicates,
            storage::storage_leftovers,
            storage::storage_trash_archives,
            storage::storage_remove_mods,
            log_client,
            logs_info,
            share_logs,
            crash_dumps_waiting,
            pending_crash_reports,
            send_crash_reports_now,
            trainer_repair_status,
            trainer_repair_now,
            protection_report,
            frostserver_local_status,
            frostserver_local_install,
            crash_dumps_offered,
            open_logs_folder,
            export_logs,
            set_game_path,
            check_install_folder,
            set_wine_runner,
            wine_host_info,
            set_mods_path,
            set_intro_seen,
            set_seen_version,
            mxbmrp3::mxbmrp3_status,
            mxbmrp3::set_mxbmrp3_dismissed,
            gameplugins::game_plugins_list,
            gameplugins::game_plugins_latest,
            gameplugins::game_plugin_set_enabled,
            gameplugins::game_plugin_uninstall,
            gameplugins::game_plugins_disable_all,
            gameplugins::game_plugins_restore,
            gameplugins::game_plugin_open_config,
            gameplugins::game_plugin_reveal,
            gameplugins::game_plugin_set_race_off,
            gameplugins::game_plugin_install,
            gameplugins::game_plugin_detail,
            gameplugins::game_plugin_read_config,
            gameplugins::game_plugin_write_config,
            set_profiles_path,
            profile_problem,
            detect_game_path,
            count_profiles_in,
            get_mods_root,
            game_cache_info,
            clear_game_cache,
            set_run_in_background,
            set_analytics_enabled,
            track_event,
            mxb_core::survey::survey_due,
            mxb_core::survey::survey_shown,
            mxb_core::survey::survey_answer,
            mxb_core::survey::survey_dismiss,
            mxb_core::survey::set_survey_enabled,
            mxb_core::supporter::supporter_status,
            mxb_core::supporter::supporter_refresh,
            mxb_core::supporter::supporter_email_send,
            mxb_core::supporter::supporter_email_confirm,
            mxb_core::supporter::supporter_checkout,
            mxb_core::searchmiss::report_search_miss,
            mxb_core::support::support_due,
            mxb_core::support::support_shown,
            mxb_core::support::support_later,
            mxb_core::support::support_opened,
            mxb_core::support::support_never,
            mxb_core::uninstall::uninstall_info,
            mxb_core::uninstall::uninstall_app,
            set_launch_at_startup,
            set_auto_run_frostmod,
            set_queue_restart_game,
            friends::friends_list,
            friends::friends_enable,
            friends::friends_profile,
            friends::friends_my_profile,
            friends::friends_sync_paints,
            friends::friends_local_models,
            friends::friends_paint_thumb,
            friends::friends_search,
            friends::friends_request,
            friends::friends_respond,
            friends::friends_remove,
            friends::friends_hide_presence,
            friends::set_friends_presence,
            set_race_mode,
            race_mode_status,
            set_frostmod_args,
            texcompress_state,
            set_texcompress,
            nantrap_state,
            set_nantrap,
            set_game_pet,
            set_game_pet_look,
            get_game_pet_spot,
            set_game_pet_spot,
            aussiemode_state,
            set_aussiemode,
            set_instant_refresh,
            overlay_toggle,
            overlay_hide,
            overlay_open_main,
            overlay_state,
            set_overlay_enabled,
            set_overlay_hotkey,
            overlay::overlay_handoff,
            overlay::overlay_peer,
            voice_devices,
            voice_status,
            voice_mute,
            set_voice_proximity,
            set_voice_enabled,
            set_paint_sync_enabled,
            set_paint_sync_models,
            paint_sync_readiness,
            remove_synced_paints,
            paint_policies,
            set_paint_policy,
            set_preview_tyres,
            set_voice_input_device,
            set_voice_output_device,
            set_voice_ptt_hotkey,
            set_voice_levels,
            set_voice_toggle_to_talk,
            voice_meter_start,
            voice_meter_stop,
            voice_test_output,
            set_watch_mods_reload,
            set_beta_updates,
            set_auto_install_updates,
            set_send_diagnostics,
            firstpaint::park_for_update,
            update_channel::check_beta_update,
            frostmod_reload,
            frostmod_running,
            frostmod_attachment,
            garage_scan_bikes,
            garage_swap_bike,
            frostmod_status,
            frostmod_install,
            frostmod_install_runtime,
            frostmod_repair_runtimes,
            frostmod_clear_stray_msvcr90,
            runtime_downloads,
            frostmod_start,
            frostmod_stop,
            launch_game,
            start_without,
            join_server,
            join_listed_server,
            close_and_join,
            close_and_join_listed_server,
            queue_join,
            queue_leave,
            queue_status,
            queue_counts,
            list_master_servers,
            set_server_browser_active,
            cached_master_servers,
            master_status,
            connection_selftest,
            reset_server_browser,
            register_server_address,
            probe_server,
            savedservers::saved_servers,
            savedservers::add_saved_server,
            savedservers::edit_saved_server,
            savedservers::remove_saved_server,
            savedservers::reorder_saved_servers,
            savedservers::probe_saved_servers,
            server_riders,
            servers_with_paint_sync,
            supporter_servers,
            guess_server_track,
            server_track_previews,
            invalidate_server_track_cache,
            server_track_inactive,
            server_track_catalog,
            ranked_identity,
            ranked_profile,
            set_ranked_guid,
            enroll_account,
            // Plugins (all free): the catalogue and getting a bundle on disk.
            plugins::plugin_list,
            plugins::plugin_install,
            plugins::plugin_remove,
            plugins::plugin_runtime,
            plugins::plugin_read_file,
            plugins::plugin_write_file,
            plugins::plugin_list_dir,
            plugins::plugin_delete_file,
            plugins::plugin_install_payload,
            publish_paints,
            sync_paints,
            cp_servers,
            game_running,
            focus_game,
            shop_login,
            shop_status,
            shop_logout,
            shop_my_downloads,
            shop_match_catalog,
            shop_install,
            shop_installed_map,
            hub_search,
            hub_categories,
            hub_detail,
            hub_login,
            hub_status,
            hub_logout,
            hub_my_downloads,
            hub_install,
            record_download,
            download_history,
            forget_download,
            clear_download_history,
            library_ledger,
            ledger_capture,
            forget_ledger_entry,
            restore_ledger_entry,
            clear_ledger,
            shop_catalog_available,
            shop_catalog_status,
            shop_catalog_categories,
            shop_catalog_search,
            shop_catalog_detail,
            shop_catalog_refresh,
            presets_list_profiles,
            presets_list_bikes,
            presets_forget_bike,
            presets_read_loadout,
            presets_slots,
            set_active_game,
            presets_apply,
            presets_list,
            presets_delete,
            presets_export,
            presets_decode,
            presets_import,
            feel_list,
            feel_capture,
            feel_save,
            feel_delete,
            feel_apply,
            feel_export,
            feel_decode,
            feel_import,
            preset_bundle_stats,
            preset_bundle_create,
            preset_bundle_import,
            file_share_plan,
            file_share_create,
            file_share_preview,
            file_share_import,
            live_share_publish,
            live_share_preview,
            live_share_subscribe,
            live_share_sync,
            live_share_check,
            live_share_list,
            live_share_forget,
            live_share_set_auto,
            live_share_owner_code,
            live_share_adopt,
            mods_state_scan,
            mods_state_plan,
            mods_state_set,
            mods_state_delete,
            mods_state_apply,
                mods_state_restore_all
            ];
            move |invoke: tauri::ipc::Invoke<tauri::Wry>| {
                let (label, command) = (
                    invoke.message.webview().label().to_string(),
                    invoke.message.command().to_string(),
                );
                if !ipc_allowed(&label, &command) {
                    log::warn!("refused IPC '{command}' from the '{label}' window");
                    invoke.resolver.reject("not permitted from this window");
                    return true;
                }
                handler(invoke)
            }
        })
        .build(tauri::generate_context!())
        .expect("error while running tauri application")
        .run(|app, event| {
            // Coach reads our presence file to find us; a stale one is only ignored.
            if let tauri::RunEvent::Exit = event {
                // So a log that ends here reads as a quit, and one that just stops reads as a
                // freeze or a kill.
                log::info!("[app] exiting cleanly");
                overlay::stop_link(app);
            }
        });
}

#[cfg(test)]
mod server_track_tests {
    use super::*;

    /// The real fault, in the one place it can be checked without a network: mxb-mods'
    /// answer to "forest" led with a snowcross track, and the panel offered it. The names
    /// here are the site's own, taken from a live search on 2026-09-09.
    #[test]
    fn a_title_that_only_shares_a_word_is_not_an_answer() {
        for wrong in [
            "Senderville Snowcross Showdown",
            "Catheys Creek Motocross Park",
            "MacksTracks-ForestLoop",
            "Forest KTM 250 SX-F",
        ] {
            assert_eq!(name_answers("forest", wrong), None, "{wrong} should be refused");
        }
        assert_eq!(name_answers("forest", "Forest"), Some(true));
        assert_eq!(name_answers("forest", "Forest MX"), Some(false), "half the title is the id");
    }

    /// What the panel is for: an id that is a product's name in snake_case.
    #[test]
    fn an_id_matches_the_track_it_names() {
        assert_eq!(name_answers("sfdr", "SFDR"), Some(true));
        assert_eq!(name_answers("Briarcliff MX", "briarcliff_mx"), Some(true));
        assert_eq!(name_answers("mmx_supercross", "MMX Supercross"), Some(true));
        assert_eq!(
            name_answers("mmx_supercross", "MMX Supercross Arena"),
            Some(false),
            "a longer title is still worth offering, labelled as a guess",
        );
        assert_eq!(
            name_answers("mmx_supercross", "MMX Supercross 2024"),
            None,
            "a year the id doesn't carry is another edition, not a longer name",
        );
        assert_eq!(name_answers("", "Anything"), None);
    }

    /// A page is scanned for the best row, not read from the top — and an outright match
    /// wins wherever it sits.
    #[test]
    fn the_page_is_searched_rather_than_taken_in_order() {
        let page = vec![
            "Senderville Snowcross Showdown".to_string(),
            "Redwood".to_string(),
            "Forest MX".to_string(),
            "Forest".to_string(),
        ];
        let (hit, exact) =
            best_track_hit("forest", page.clone(), |t| t.clone(), |_| true).expect("a hit");
        assert_eq!((hit.as_str(), exact), ("Forest", true));

        // With the match removed, the resemblance is offered instead.
        let (hit, exact) =
            best_track_hit("forest", page[..3].to_vec(), |t| t.clone(), |_| true).expect("a hit");
        assert_eq!((hit.as_str(), exact), ("Forest MX", false));

        assert!(
            best_track_hit("forest", page, |t| t.clone(), |_| false).is_none(),
            "nothing eligible means no guess at all",
        );
    }

    /// The live catalogue, which is the half of this that no fixture can check: does
    /// mxb-mods, asked the way the panel asks it, actually find the track a server names?
    ///
    /// Track ids taken from installed tracks — the same strings a server publishes when it
    /// runs one. Run with `--ignored`; it needs the network.
    #[test]
    #[ignore = "hits mxb-mods.com"]
    fn mxb_mods_finds_the_tracks_servers_run() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        let cat = game::MXB.catalog_tracks_category;
        let mut found = 0;
        let ids = [
            "SFDR",
            "Briarcliff MX",
            "I40 MX",
            "Highland-Mx",
            "Mx Twenty-Three",
            "Blackpine_Park",
        ];
        for id in ids {
            let words = id.replace('_', " ");
            let items = rt
                .block_on(mods::mxb::search(&words, cat, 1, ModSort::default()))
                .unwrap_or_default();
            match best_track_hit(id, items, |m| m.title.clone(), |_| true) {
                Some((hit, exact)) => {
                    println!("{id} -> {} (exact: {exact})", hit.title);
                    found += 1;
                }
                None => println!("{id} -> nothing"),
            }
        }
        assert!(found >= 4, "only {found} of {} ids resolved", ids.len());

        // And why the stock check has to come first. Asked for `forest`, the catalogue
        // leads with a snowcross track — refused here — but it genuinely does carry
        // "Forest MX" and "Forest SX", which this rule cannot tell from the stock Forest
        // Raceway and never will. Only knowing the game's own tracks settles it.
        let items = rt
            .block_on(mods::mxb::search("forest", cat, 1, ModSort::default()))
            .unwrap_or_default();
        let titles: Vec<String> = items.iter().map(|m| m.title.clone()).collect();
        println!("forest page: {titles:?}");
        assert_eq!(
            name_answers("forest", titles.first().map(String::as_str).unwrap_or("")),
            None,
            "the row the catalogue puts first is not the answer",
        );
        assert!(
            best_track_hit("forest", items, |m| m.title.clone(), |_| true).is_some(),
            "the catalogue would still offer something, which is exactly why \
             `guess_server_track` asks trackstock before it asks any catalogue",
        );
        assert!(
            trackstock::find("", "forest").is_some(),
            "and trackstock is what stops it",
        );
    }

    /// A product filed under bikes is never the answer to a track — but a catalogue that
    /// published no categories must not be able to silence the guess.
    #[test]
    fn only_products_filed_as_tracks_are_offered() {
        assert!(sells_tracks(&["Tracks".to_string()]));
        assert!(sells_tracks(&["Race Tracks".to_string(), "Pro".to_string()]));
        assert!(sells_tracks(&[]));
        assert!(!sells_tracks(&["Liveries".to_string(), "Bikes".to_string()]));
    }
}


#[cfg(test)]
mod webview_env_tests {
    use super::*;
    use std::collections::HashMap;

    fn defaults(env: GraphicsEnv) -> HashMap<&'static str, &'static str> {
        webview_env_defaults(env).into_iter().map(|(k, v, _)| (k, v)).collect()
    }

    /// Whether a variable is set over one the session already exported, or only into a gap.
    fn force(env: GraphicsEnv, key: &str) -> Option<Force> {
        webview_env_defaults(env)
            .into_iter()
            .find(|(k, _, _)| *k == key)
            .map(|(_, _, f)| f)
    }

    /// SteamOS, both modes: Desktop is Plasma Wayland and gamescope is a compositor of its
    /// own, and each runs an XWayland the app can land on instead.
    const STEAMOS: GraphicsEnv = GraphicsEnv {
        wayland: true,
        x_server: true,
        gdk_backend: Backend::Unset,
        egl_wayland: true,
        safe_mode: false,
    };

    /// The cheap fix for the silent no-paint fault, and it costs a machine nothing that
    /// works already — so it goes on everywhere rather than being guessed at.
    #[test]
    fn the_shared_memory_renderer_is_always_the_default() {
        for env in [
            GraphicsEnv::default(),
            STEAMOS,
            GraphicsEnv { wayland: false, ..STEAMOS },
            GraphicsEnv { safe_mode: true, ..STEAMOS },
        ] {
            assert_eq!(
                defaults(env).get("WEBKIT_DISABLE_DMABUF_RENDERER"),
                Some(&"1"),
                "{env:?} should have fallen back to shared memory",
            );
        }
    }

    /// Nothing here forces a backend of its own accord any more. The EGL abort this used to
    /// answer for was the AppImage's bundled libwayland, taken out of the bundle itself; an
    /// AppImage is on XWayland regardless, because its AppRun hook says so before this
    /// process starts.
    #[test]
    fn a_wayland_session_is_left_on_its_own_backend() {
        assert_eq!(defaults(STEAMOS).get("GDK_BACKEND"), None);
    }

    /// Without an X server to fall back to, forcing the backend trades a white screen for
    /// no window at all.
    #[test]
    fn wayland_with_no_x_server_is_left_alone() {
        let no_xwayland = GraphicsEnv { x_server: false, ..STEAMOS };
        assert_eq!(defaults(no_xwayland).get("GDK_BACKEND"), None);

        let safe = GraphicsEnv { safe_mode: true, ..no_xwayland };
        assert_eq!(defaults(safe).get("GDK_BACKEND"), None);
    }

    /// GTK already picks X11 there; saying so again would only be noise in the log — and
    /// safe mode has nothing to move the session *to*.
    #[test]
    fn a_plain_x11_session_needs_no_override() {
        let x11_only = GraphicsEnv { wayland: false, ..STEAMOS };
        assert_eq!(defaults(x11_only).get("GDK_BACKEND"), None);

        let safe = GraphicsEnv { safe_mode: true, ..x11_only };
        assert_eq!(defaults(safe).get("GDK_BACKEND"), None);
    }

    /// The escape hatch to hand someone whose screen is still white: every knob at once.
    #[test]
    fn safe_mode_takes_the_gpu_out_of_it() {
        let vars = defaults(GraphicsEnv { safe_mode: true, ..STEAMOS });
        assert_eq!(vars.get("GDK_BACKEND"), Some(&"x11"));
        assert_eq!(vars.get("WEBKIT_DISABLE_COMPOSITING_MODE"), Some(&"1"));
        assert_eq!(vars.get("LIBGL_ALWAYS_SOFTWARE"), Some(&"1"));
    }

    /// Nothing is imposed on a desktop that was never broken.
    #[test]
    fn an_ordinary_session_gets_only_the_renderer_default() {
        let vars = defaults(GraphicsEnv::default());
        assert_eq!(vars.len(), 1);
        assert!(vars.contains_key("WEBKIT_DISABLE_DMABUF_RENDERER"));
    }

    /// The bug the XWayland fix didn't reach: a Deck aborts on `EGL_BAD_PARAMETER` under
    /// `GDK_BACKEND=x11` because the session's `EGL_PLATFORM=wayland` still points Mesa at
    /// the wrong platform for the default display. The two have to name the same thing —
    /// including when the move to X11 is ours, which is safe mode.
    #[test]
    fn egl_follows_the_backend_onto_xwayland() {
        let safe = GraphicsEnv { safe_mode: true, ..STEAMOS };
        assert_eq!(defaults(safe).get("GDK_BACKEND"), Some(&"x11"));
        assert_eq!(defaults(safe).get("EGL_PLATFORM"), Some(&"x11"));
    }

    /// The value came from a session that knew nothing about the backend we went on to pick,
    /// so this is the one variable set over what's already there rather than into a gap.
    #[test]
    fn the_egl_platform_correction_overrides_the_session() {
        let safe = GraphicsEnv { safe_mode: true, ..STEAMOS };
        assert_eq!(force(safe, "EGL_PLATFORM"), Some(Force::Always));
        assert_eq!(force(safe, "GDK_BACKEND"), Some(Force::IfUnset));
        assert_eq!(
            force(safe, "WEBKIT_DISABLE_DMABUF_RENDERER"),
            Some(Force::IfUnset),
        );
    }

    /// How the Deck report arrived: the player had already exported `GDK_BACKEND=x11`, so we
    /// added nothing and the contradiction went uncorrected. Their backend, our correction.
    #[test]
    fn a_hand_forced_x11_backend_still_gets_the_correction() {
        let by_hand = GraphicsEnv { gdk_backend: Backend::X11, ..STEAMOS };
        assert_eq!(defaults(by_hand).get("GDK_BACKEND"), None);
        assert_eq!(defaults(by_hand).get("EGL_PLATFORM"), Some(&"x11"));
    }

    /// A stale `EGL_PLATFORM` breaks a session with no compositor at all just as thoroughly.
    #[test]
    fn a_plain_x11_session_gets_the_correction_too() {
        let x11_only = GraphicsEnv { wayland: false, ..STEAMOS };
        assert_eq!(defaults(x11_only).get("EGL_PLATFORM"), Some(&"x11"));
    }

    /// Staying on Wayland means `EGL_PLATFORM=wayland` is right, and an installed build has
    /// no reason to leave. Correcting it here would break the machine instead of fixing it.
    #[test]
    fn a_session_left_on_wayland_keeps_its_egl_platform() {
        assert_eq!(defaults(STEAMOS).get("EGL_PLATFORM"), None);

        let asked_for_wayland = GraphicsEnv { gdk_backend: Backend::Wayland, ..STEAMOS };
        assert_eq!(defaults(asked_for_wayland).get("EGL_PLATFORM"), None);

        let no_xwayland = GraphicsEnv { x_server: false, ..STEAMOS };
        assert_eq!(defaults(no_xwayland).get("EGL_PLATFORM"), None);
    }

    /// Nothing to reconcile: a session that never named a platform leaves Mesa to work it
    /// out from the display it's handed, which is what we'd be asking for anyway.
    #[test]
    fn an_unset_egl_platform_is_left_unset() {
        let quiet = GraphicsEnv { egl_wayland: false, safe_mode: true, ..STEAMOS };
        assert_eq!(quiet.gdk_backend, Backend::Unset);
        assert_eq!(defaults(quiet).get("GDK_BACKEND"), Some(&"x11"));
        assert_eq!(defaults(quiet).get("EGL_PLATFORM"), None);
    }

    /// WebView2 paints on virtually every Windows machine, and forcing software rendering
    /// on all of them to cure the few would be a bad trade.
    #[test]
    fn windows_is_left_alone_unless_safe_graphics_is_asked_for() {
        assert!(webview2_env_defaults(GraphicsEnv::default()).is_empty());
    }

    /// The lever support has to pull for a window that came up black and stayed black.
    #[test]
    fn safe_graphics_takes_the_gpu_out_of_webview2() {
        let vars: HashMap<_, _> = webview2_env_defaults(GraphicsEnv {
            safe_mode: true,
            ..GraphicsEnv::default()
        })
        .into_iter()
        .map(|(k, v, _)| (k, v))
        .collect();
        assert_eq!(
            vars.get("WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS"),
            Some(&"--disable-gpu"),
        );
    }
}

#[cfg(test)]
mod graphics_tier_tests {
    use super::*;

    fn attempt(tier: u8, painted: bool, version: &str) -> GraphicsAttempt {
        GraphicsAttempt { tier, painted, version: version.into() }
    }

    /// The overwhelmingly common case, and it must not cost anything: no history, fast path.
    #[test]
    fn a_first_run_takes_the_ordinary_defaults() {
        assert_eq!(next_graphics_tier(None, "0.9.2"), TIER_DEFAULT);
    }

    /// The bug this exists for. WebKitGTK prints one line and aborts before the window is on
    /// screen — there is no error to catch, so the only evidence is an attempt never marked.
    #[test]
    fn a_launch_that_died_before_painting_escalates() {
        let died = attempt(TIER_DEFAULT, false, "0.9.2");
        assert_eq!(next_graphics_tier(Some(&died), "0.9.2"), TIER_SAFE);
    }

    /// Once it works, it keeps working the same way — otherwise every launch would abort
    /// once on the way to the tier that paints.
    #[test]
    fn a_tier_that_painted_is_where_the_next_run_starts() {
        for tier in [TIER_DEFAULT, TIER_SAFE] {
            let good = attempt(tier, true, "0.9.2");
            assert_eq!(next_graphics_tier(Some(&good), "0.9.2"), tier);
        }
    }

    /// Safe graphics is the last thing there is to try. Aborting there too means the fault is
    /// somewhere this can't reach, and climbing further would only invent tiers.
    #[test]
    fn nothing_escalates_past_safe_graphics() {
        let died = attempt(TIER_SAFE, false, "0.9.2");
        assert_eq!(next_graphics_tier(Some(&died), "0.9.2"), TIER_SAFE);
    }

    /// A verdict is about one build against one set of libraries. An update — of the app or,
    /// by way of it, the WebKit an AppImage carries — earns a fresh try at the fast path.
    #[test]
    fn a_new_build_retries_the_fast_path() {
        let pinned = attempt(TIER_SAFE, true, "0.9.1");
        assert_eq!(next_graphics_tier(Some(&pinned), "0.9.2"), TIER_DEFAULT);

        let died = attempt(TIER_DEFAULT, false, "0.9.1");
        assert_eq!(next_graphics_tier(Some(&died), "0.9.2"), TIER_DEFAULT);
    }

    /// A record written by a build that knew of tiers this one doesn't shouldn't strand the
    /// app above the top of its own ladder.
    #[test]
    fn a_tier_from_the_future_is_clamped() {
        let ahead = attempt(9, true, "0.9.2");
        assert_eq!(next_graphics_tier(Some(&ahead), "0.9.2"), TIER_SAFE);
    }

    /// It travels as JSON through the app-data folder, and a half-written or hand-edited file
    /// has to read as "no history" rather than take the app down on the way past.
    #[test]
    fn a_record_survives_a_round_trip() {
        let record = attempt(TIER_SAFE, true, "0.9.2");
        let json = serde_json::to_string(&record).expect("serialises");
        assert_eq!(
            serde_json::from_str::<GraphicsAttempt>(&json).expect("parses"),
            record,
        );
        assert!(serde_json::from_str::<GraphicsAttempt>("{ not json").is_err());
    }
}

/// The window that never painted is the one these are for: it has no close button drawn
/// in it, so whatever the player does next has to actually get rid of it.
#[cfg(test)]
mod close_behaviour_tests {
    use super::*;

    /// The whole bug: Alt+F4 on a black window parked it in the tray, the process stayed
    /// alive holding the single-instance guard, and reopening the app called `show_main`
    /// and handed the same dead window back. Task Manager was the only way out.
    #[test]
    fn a_window_that_never_painted_never_parks_in_the_tray() {
        assert!(!parks_on_close(false, true));
        assert!(!parks_on_close(false, false));
    }

    /// And the setting still means what it says for a window that works.
    #[test]
    fn a_painted_window_still_honours_run_in_background() {
        // Release builds on Windows and macOS park; this test binary is neither, so the
        // assertion is on the platform-and-build gate agreeing with itself rather than on
        // a fixed answer.
        let parks = cfg!(not(target_os = "linux")) && !cfg!(debug_assertions);
        assert_eq!(parks_on_close(true, true), parks);
        assert!(!parks_on_close(true, false), "turning it off always closes for real");
    }
}

#[cfg(test)]
mod release_version_tests {
    use super::*;

    /// The bug this exists for: a build cut from `v0.8.0-beta.1` packages itself as `0.8.0`,
    /// so the Beta badge — which keys off a pre-release suffix — never fired on any beta.
    #[test]
    fn a_release_tag_carries_its_prerelease_suffix() {
        assert_eq!(
            pick_release_version(Some("v0.8.0-beta.1"), "0.8.0".into()),
            "0.8.0-beta.1",
        );
    }

    /// Local builds, and the `workflow_dispatch` runs that pass an empty tag.
    #[test]
    fn no_tag_leaves_the_packaged_version_alone() {
        assert_eq!(pick_release_version(None, "0.8.0".into()), "0.8.0");
        assert_eq!(pick_release_version(Some("  "), "0.8.0".into()), "0.8.0");
    }

    /// `github.ref_name` is a *branch* outside a tag push. Believing it would put "main" in
    /// the About box, which reads as a broken build rather than a misconfigured workflow.
    #[test]
    fn a_tag_that_isnt_a_version_is_ignored() {
        for junk in ["main", "chore/harden-release-binary", "vNext"] {
            assert_eq!(
                pick_release_version(Some(junk), "0.8.0".into()),
                "0.8.0",
                "{junk} should not have been believed",
            );
        }
    }

    /// The `v` is a tag convention, not part of the version — the UI adds its own.
    #[test]
    fn the_tags_v_prefix_is_optional() {
        assert_eq!(pick_release_version(Some("0.9.0"), "0.8.0".into()), "0.9.0");
        assert_eq!(pick_release_version(Some("v0.9.0"), "0.8.0".into()), "0.9.0");
    }
}

#[cfg(test)]
mod sync_target_tests {
    use super::*;

    fn registry() -> Vec<String> {
        vec!["alpha".to_string(), "bravo".to_string(), "charlie".to_string()]
    }

    /// The bug that emptied the database: every automatic pull that ran before the rider had
    /// joined anything asked every server on the platform for its full roster — and each of
    /// those answers is the paints of everyone on that server.
    #[test]
    fn an_automatic_pull_with_nowhere_to_aim_asks_nobody() {
        assert!(sync_targets(None, &registry(), Sweep::Never).is_empty());
    }

    /// The manual button still works the way it reads: a person asked whose paints they are
    /// missing, and with no server of their own the registry is the only answer there is.
    #[test]
    fn a_person_pressing_sync_may_still_ask_everyone() {
        assert_eq!(sync_targets(None, &registry(), Sweep::Allowed), registry());
    }

    /// An address is a server. Whoever supplied it, and whatever the sweep rule says, that is
    /// the one to ask — a targeted sync is never the expensive case.
    #[test]
    fn an_address_is_asked_about_whatever_the_sweep_rule_says() {
        let one = vec!["bravo".to_string()];
        assert_eq!(sync_targets(Some("bravo".into()), &registry(), Sweep::Never), one);
        assert_eq!(sync_targets(Some("bravo".into()), &registry(), Sweep::Allowed), one);
    }

    /// An empty registry is not a reason to sweep something else — it is simply nothing.
    #[test]
    fn an_empty_registry_asks_nobody_either_way() {
        assert!(sync_targets(None, &[], Sweep::Allowed).is_empty());
        assert!(sync_targets(None, &[], Sweep::Never).is_empty());
    }
}

#[cfg(test)]
mod autostart_tests {
    use super::*;

    #[test]
    fn the_setting_is_honoured_when_the_binding_is_current() {
        assert_eq!(autostart_action(true, false, false, false), Autostart::Enable);
        assert_eq!(autostart_action(true, true, false, false), Autostart::Leave);
        assert_eq!(autostart_action(false, true, false, false), Autostart::Disable);
        assert_eq!(autostart_action(false, false, false, false), Autostart::Leave);
    }

    /// The rename bug: the entry exists, so nothing looks wrong, but it names a binary that
    /// is gone. Without this the app quietly stops starting at login for everyone upgrading.
    #[test]
    fn an_entry_written_for_the_old_binary_is_rewritten() {
        assert_eq!(autostart_action(true, true, false, true), Autostart::Rebind);
    }

    /// Whoever turned it off gets it off, however old their entry is — a stale binding is a
    /// reason to rewrite the entry, never to bring one back.
    #[test]
    fn a_stale_binding_never_revives_a_disabled_login_item() {
        assert_eq!(autostart_action(false, true, false, true), Autostart::Disable);
        assert_eq!(autostart_action(false, false, false, true), Autostart::Leave);
    }

    /// The report: turned off in Task Manager, back on after the next update. A veto there
    /// reads as "not enabled", so every one of these used to come out `Enable` — and
    /// `enable()` rewrites the very flag that was the player saying no.
    #[test]
    fn windows_own_startup_list_wins_over_the_setting() {
        assert_eq!(autostart_action(true, false, true, false), Autostart::Adopt);
        assert_eq!(autostart_action(true, false, true, true), Autostart::Adopt);
        // Belt and braces: a veto standing next to an entry that still reads as enabled.
        assert_eq!(autostart_action(true, true, true, false), Autostart::Adopt);
    }

    /// A veto is a reason to stop turning it on, never a reason to turn it on. With the
    /// setting already off there is nothing left to reconcile.
    #[test]
    fn a_veto_leaves_an_already_off_setting_alone() {
        assert_eq!(autostart_action(false, false, true, false), Autostart::Leave);
        assert_eq!(autostart_action(false, false, true, true), Autostart::Leave);
    }

    /// The twelve bytes Windows writes: `02 00…` while the app is allowed to start, `03 00`
    /// plus the FILETIME it was switched off once it isn't.
    #[test]
    fn the_startup_flag_is_read_off_its_tail() {
        assert!(!startup_flag_is_veto(&[2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]));
        assert!(startup_flag_is_veto(&[3, 0, 0, 0, 0x1e, 0x2b, 0x9c, 0x5f, 0x7a, 0x0d, 0xdc, 0x01]));
        // Too short to carry a timestamp, so there is nothing there that says "off".
        assert!(!startup_flag_is_veto(&[]));
        assert!(!startup_flag_is_veto(&[3, 0, 0, 0]));
    }
}

#[cfg(test)]
mod window_tests {
    use super::*;

    /// The regression a tester's log caught: the clearance window was being parked in the
    /// tray on close, which left its label registered, so every handshake after the first
    /// failed to build a window and Retry silently did nothing for the rest of the session.
    ///
    /// Only the main window may park. Every transient window has to close for real.
    #[test]
    fn only_the_main_window_parks_in_the_tray() {
        assert!(parks_in_tray(MAIN_WINDOW));

        for transient in [
            mxb_fetch::WINDOW,
            shop_fetch::WINDOW,
            SHOP_LOGIN_WINDOW,
            HUB_LOGIN_WINDOW,
            hub_clearance::WINDOW,
            overlay::LABEL, // handled earlier by its own branch, but never by this one
        ] {
            assert!(
                !parks_in_tray(transient),
                "{transient} must be destroyed on close, not hidden — a stranded label \
                 makes it unopenable for the life of the process"
            );
        }
    }

    /// The security boundary. Both fetch windows run a *remote* origin — mxb-mods.com's own
    /// page in one, mxbikes-shop.com's signed-in page in the other — and their capabilities
    /// grant IPC, which `generate_handler!` commands are not gated by. So each gets exactly one
    /// call and nothing else; if this test ever goes green on a second command, script on those
    /// sites can drive that command.
    ///
    /// The shop window is the sharper case of the two: it is signed in as the user, and
    /// `shop_install` writes files.
    #[test]
    fn the_remote_fetch_windows_may_only_emit_their_result() {
        for remote in [mxb_fetch::WINDOW, shop_fetch::WINDOW] {
            assert!(ipc_allowed(remote, "plugin:event|emit"), "{remote}");

            for forbidden in [
                "create_config",
                "install_mod",
                "mods_state_delete",
                "get_config",
                "shop_install",
                "shop_logout",
                "commit_drop",
                "record_download",
                "clear_download_history",
                "plugin:shell|open",
                "plugin:dialog|open",
                "plugin:event|listen",
                "plugin:process|restart",
            ] {
                assert!(
                    !ipc_allowed(remote, forbidden),
                    "script on {remote}'s remote origin must not be able to call {forbidden}"
                );
            }
        }
    }

    /// ...and the guard must not touch anything else. The app's own windows keep whatever
    /// their capability files grant.
    #[test]
    fn the_apps_own_windows_are_unaffected_by_the_guard() {
        for label in [MAIN_WINDOW, overlay::LABEL, SHOP_LOGIN_WINDOW, HUB_LOGIN_WINDOW] {
            for command in ["create_config", "install_mod", "plugin:event|emit"] {
                assert!(ipc_allowed(label, command), "{label} / {command}");
            }
        }
    }
}


#[cfg(test)]
mod deep_link_tests {
    use super::{parse_deep_link, take_deep_link, DeepLink, PENDING_DEEP_LINK};

    /// The UI reads a link from the backend, not from the event. An event anyone else emits
    /// on `deep-link` (the remote-origin windows can emit events) finds nothing to take.
    #[test]
    fn a_deep_link_is_taken_from_the_backend_once() {
        assert_eq!(take_deep_link(), None, "nothing parsed, nothing to take");
        *PENDING_DEEP_LINK.lock().unwrap() = parse_deep_link("mxb://enroll?code=abc");
        assert_eq!(take_deep_link(), Some(DeepLink::Enroll { code: "abc".into() }));
        assert_eq!(take_deep_link(), None, "taken once");
    }

    fn enroll_code(url: &str) -> Option<String> {
        match parse_deep_link(url) {
            Some(DeepLink::Enroll { code }) => Some(code),
            _ => None,
        }
    }

    #[test]
    fn reads_the_code_out_of_an_enroll_link() {
        assert_eq!(enroll_code("mxb://enroll?code=ABC-123").as_deref(), Some("ABC-123"));
        // A launcher that adds a trailing slash to the host must still work.
        assert_eq!(enroll_code("mxb://enroll/?code=xyz_9").as_deref(), Some("xyz_9"));
    }

    #[test]
    fn accepts_the_british_spelling_too() {
        // Whoever writes the invite link is a person, and the two spellings are a trap.
        assert_eq!(enroll_code("mxb://enrol?code=A1").as_deref(), Some("A1"));
    }

    #[test]
    fn finds_the_code_among_other_parameters() {
        assert_eq!(enroll_code("mxb://enroll?ref=discord&code=A1").as_deref(), Some("A1"));
    }

    #[test]
    fn ignores_links_that_are_not_a_route_we_answer() {
        // Any page the player visits can open one of these, so anything unrecognised has
        // to be dropped rather than interpreted.
        for bad in [
            "mxb://install?code=A1",
            "mxb://enroll",
            "https://example.com/enroll?code=A1",
            "mxb://",
            "",
        ] {
            assert!(parse_deep_link(bad).is_none(), "{bad:?} must be ignored");
        }
    }

    #[test]
    fn refuses_a_code_that_is_not_a_plain_token() {
        // These would each go straight into the enroll field; none is a real invite code.
        for bad in [
            "mxb://enroll?code=",
            "mxb://enroll?code=a b",
            "mxb://enroll?code=../../etc",
            "mxb://enroll?code=%2E%2E",
            "mxb://enroll?code=<script>",
        ] {
            assert!(parse_deep_link(bad).is_none(), "{bad:?} must be refused");
        }
    }

    #[test]
    fn refuses_an_absurdly_long_code() {
        let long = format!("mxb://enroll?code={}", "a".repeat(200));
        assert!(parse_deep_link(&long).is_none());
    }

    #[test]
    fn reads_a_server_link() {
        assert_eq!(
            parse_deep_link("mxb://server?addr=1.2.3.4:54210"),
            Some(DeepLink::Server { address: "1.2.3.4:54210".into() })
        );
        // A hostname is as valid an address as an IP, and `address=` is the spelling
        // someone writing one by hand reaches for.
        assert_eq!(
            parse_deep_link("mxb://server?address=eu.example.com:54210"),
            Some(DeepLink::Server { address: "eu.example.com:54210".into() })
        );
    }

    #[test]
    fn refuses_an_address_that_is_not_one() {
        for bad in [
            "mxb://server?addr=",
            "mxb://server?addr=1.2.3.4",
            "mxb://server?addr=1.2.3.4:0",
            "mxb://server?addr=1.2.3.4:99999",
            "mxb://server?addr=1.2.3.4:54210%20&x=1",
            "mxb://server?addr=localhost:54210;calc",
            "mxb://server?track=x",
        ] {
            assert!(parse_deep_link(bad).is_none(), "{bad:?} must be refused");
        }
    }

    #[test]
    fn reads_a_mod_link() {
        assert_eq!(
            parse_deep_link("mxb://mod?game=mxb&type=tracks&slug=some-track&cat=12"),
            Some(DeepLink::Mod {
                game: "mxb".into(),
                slug: "some-track".into(),
                mod_type: "tracks".into(),
                category: Some(12),
            })
        );
        // The game defaults to MX Bikes and the category is optional — the page falls back
        // to the tab's own category, exactly as Browse does.
        assert_eq!(
            parse_deep_link("mxb://mod?type=bikes&slug=a-bike"),
            Some(DeepLink::Mod {
                game: "mxb".into(),
                slug: "a-bike".into(),
                mod_type: "bikes".into(),
                category: None,
            })
        );
    }

    #[test]
    fn refuses_a_mod_link_that_is_missing_or_malformed() {
        for bad in [
            "mxb://mod?type=tracks",
            "mxb://mod?slug=some-track",
            "mxb://mod?type=tracks&slug=../../etc",
            "mxb://mod?type=../x&slug=some-track",
            "mxb://mod?type=tracks&slug=a&cat=abc",
        ] {
            assert!(parse_deep_link(bad).is_none(), "{bad:?} must be refused");
        }
    }

    #[test]
    fn reads_an_install_link() {
        assert_eq!(
            parse_deep_link("mxb://install?id=4DA58750-e032-431b-977d-d086e5fffd31"),
            Some(DeepLink::Install { id: "4da58750-e032-431b-977d-d086e5fffd31".into() })
        );
        assert_eq!(
            parse_deep_link("mxb://install/?id=4da58750-e032-431b-977d-d086e5fffd31"),
            Some(DeepLink::Install { id: "4da58750-e032-431b-977d-d086e5fffd31".into() })
        );
    }

    #[test]
    fn refuses_an_install_link_that_is_not_a_catalog_id() {
        for bad in [
            "mxb://install?id=",
            "mxb://install?id=12345",
            "mxb://install?id=4da58750-e032-431b-977d-d086e5fffd3",
            "mxb://install?id=4da58750-e032-431b-977d-d086e5fffd31x",
            "mxb://install?id=4da58750e032-431b-977d-d086e5fffd31-",
            "mxb://install?id=zzzzzzzz-e032-431b-977d-d086e5fffd31",
            "mxb://install?id=../4da58750-e032-431b-977d-d086e5fffd31",
            "mxb://install?url=https://example.com/x.pkz",
        ] {
            assert!(parse_deep_link(bad).is_none(), "{bad:?} must be refused");
        }
    }
}

#[cfg(test)]
mod grid_watch_tests {
    use super::GridWatch;

    /// The whole point: a rider who wasn't there a moment ago is a reason to pull.
    #[test]
    fn a_rider_who_joins_later_is_an_arrival() {
        let mut w = GridWatch::default();
        assert_eq!(w.arrivals("silver mx", ["Frost", "Nate"].into_iter()), 2, "the first look is all arrivals");
        assert_eq!(w.arrivals("silver mx", ["Frost", "Nate"].into_iter()), 0, "an unchanged grid pulls nothing");
        assert_eq!(w.arrivals("silver mx", ["Frost", "Nate", "Alice"].into_iter()), 1, "the newcomer is the trigger");
        assert_eq!(w.arrivals("silver mx", ["Frost", "Nate", "Alice"].into_iter()), 0);
    }

    /// A rider who leaves and comes back must not pull again — their paint is already here,
    /// and a grid where someone is rejoining repeatedly would pull on a loop.
    #[test]
    fn someone_returning_is_not_a_new_arrival() {
        let mut w = GridWatch::default();
        w.arrivals("silver mx", ["Frost", "Nate"].into_iter());
        assert_eq!(w.arrivals("silver mx", ["Frost"].into_iter()), 0, "Nate left");
        assert_eq!(w.arrivals("silver mx", ["Frost", "Nate"].into_iter()), 0, "and came back");
    }

    /// One rider must not read as two because the game spaced or capitalised their name
    /// differently between two reads of the block.
    #[test]
    fn a_name_is_folded_before_it_counts() {
        let mut w = GridWatch::default();
        assert_eq!(w.arrivals("silver mx", ["Frost"].into_iter()), 1);
        assert_eq!(w.arrivals("silver mx", ["  frost  ", "FROST"].into_iter()), 0);
    }

    /// An empty slot in the entry list is not a rider.
    #[test]
    fn blank_names_are_not_riders() {
        let mut w = GridWatch::default();
        assert_eq!(w.arrivals("silver mx", ["", "   ", "Frost"].into_iter()), 1);
    }

    /// Changing server is a new grid. Carrying the last one's names over would mean the
    /// riders on the new server were silently treated as already pulled for.
    #[test]
    fn another_server_starts_the_grid_again() {
        let mut w = GridWatch::default();
        assert_eq!(w.arrivals("silver mx", ["Frost", "Nate"].into_iter()), 2);
        assert_eq!(w.arrivals("other server", ["Frost", "Nate"].into_iter()), 2, "same names, new grid");
        assert_eq!(w.arrivals("other server", ["Frost", "Nate"].into_iter()), 0);
    }
}

#[cfg(test)]
mod live_look_tests {
    use super::*;
    use std::path::{Path, PathBuf};

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("frost-look-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    fn touch(p: &Path) {
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, b"x").unwrap();
    }

    /// A profile wearing a bike paint and a helmet paint, plus a helmet model and a tyre
    /// set that are emphatically not paints.
    fn fixture(root: &Path) -> AppConfig {
        touch(&root.join("mods/bikes/KTM450/paints/RedBud.pnt"));
        touch(&root.join("mods/bikes/KTM450/paints/Southwick.pnt")); // owned, not worn
        touch(&root.join("mods/rider/helmets/AGV/AGV.pkz"));
        touch(&root.join("mods/rider/helmets/AGV/paints/Blue.pnt"));
        touch(&root.join("mods/tyres/oem_mx.pkz"));
        touch(&root.join("profiles/Frost/profile.ini"));
        std::fs::write(
            root.join("profiles/Frost/profile.ini"),
            "[info]\nbikeid = KTM450\n\n\
             [paint]\nKTM450 = RedBud\n\n\
             [helmet]\nKTM450 = AGV\n\n\
             [helmet_paint]\nKTM450 = Blue\n\n\
             [tyres]\nKTM450 = oem_mx\n",
        )
        .unwrap();
        AppConfig {
            mods_path: root.to_string_lossy().into_owned(),
            profiles_path: root.join("profiles").to_string_lossy().into_owned(),
            ..Default::default()
        }
    }

    /// The set the watcher is pointed at: every `.pnt` the active bike is wearing, and
    /// nothing else. A helmet's mesh and a tyre archive are resolved by the same plan and
    /// must not become watches — re-running the game's loader can't change a mesh, so a
    /// watch on one is a thread started for nothing.
    #[test]
    fn only_the_paints_the_active_bike_is_wearing_are_watched() {
        let root = tmp("worn");
        let cfg = fixture(&root);

        let mut names: Vec<String> = worn_paints(&cfg)
            .iter()
            .map(|p| Path::new(p).file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        names.sort();

        assert_eq!(names, vec!["Blue.pnt".to_string(), "RedBud.pnt".to_string()]);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A profile that names a paint nobody installed leaves nothing to watch, rather than
    /// leaving the watcher pointed at the last look the rider was in.
    #[test]
    fn a_look_that_resolves_to_nothing_watches_nothing() {
        let root = tmp("empty");
        let cfg = fixture(&root);
        std::fs::write(
            root.join("profiles/Frost/profile.ini"),
            "[info]\nbikeid = KTM450\n\n[paint]\nKTM450 = A Paint Nobody Has\n",
        )
        .unwrap();

        assert!(worn_paints(&cfg).is_empty());
        let _ = std::fs::remove_dir_all(&root);
    }

    /// No profile, no bike, no `profile.ini` — every one of these is an ordinary state for
    /// a fresh install to be in, and none of them may panic on the way to an empty answer.
    #[test]
    fn an_unreadable_look_is_an_empty_answer_not_a_panic() {
        let root = tmp("unreadable");
        std::fs::create_dir_all(root.join("profiles")).unwrap();
        let cfg = AppConfig {
            mods_path: root.to_string_lossy().into_owned(),
            profiles_path: root.join("profiles").to_string_lossy().into_owned(),
            ..Default::default()
        };
        assert!(worn_paints(&cfg).is_empty());
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The cooldown is what keeps a burst of saves — or half a grid's paints landing at
    /// once — from becoming a queue of threads started inside the running game.
    #[test]
    fn a_burst_gets_one_refresh() {
        assert!(live_look_cooldown_passed(), "the first one always goes");
        for _ in 0..5 {
            assert!(!live_look_cooldown_passed(), "the rest fold into it");
        }
    }
}


/// Two cases that span both crates: the viewer builds the model, but resolving a model swap
/// and repairing a buried gear package are the manager's business. They live here rather
/// than in `mxb_core::viewer`'s own tests because that crate cannot see these modules.
#[cfg(test)]
mod viewer_crossing_tests {
    use crate::modelswap;
    use mxb_core::viewer::*;
    use std::path::{Path, PathBuf};

    fn copy_tree(src: &Path, dst: &Path) {
        std::fs::create_dir_all(dst).unwrap();
        for e in std::fs::read_dir(src).unwrap().flatten() {
            let (from, to) = (e.path(), dst.join(e.file_name()));
            if from.is_dir() {
                copy_tree(&from, &to);
            } else {
                std::fs::copy(&from, &to).unwrap();
            }
        }
    }

    fn shape(m: &BikeModel) -> Vec<(String, Vec<(String, Option<String>)>)> {
        m.nodes
            .iter()
            .map(|n| {
                (
                    n.name.clone(),
                    n.submeshes.iter().map(|s| (s.name.clone(), s.texture.clone())).collect(),
                )
            })
            .collect()
    }

    fn write_pkz(path: &Path, entries: &[(&str, &[u8])]) {
        use std::io::Write;
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let mut z = zip::ZipWriter::new(std::fs::File::create(path).unwrap());
        let opts = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Stored);
        for (name, data) in entries {
            z.start_file(*name, opts).unwrap();
            z.write_all(data).unwrap();
        }
        z.finish().unwrap();
    }

    fn named<'a>(files: &'a [(String, Vec<u8>)], base: &str) -> Option<&'a [u8]> {
        files
            .iter()
            .find(|(n, _)| {
                n.rsplit('/').next().unwrap_or(n).eq_ignore_ascii_case(base)
            })
            .map(|(_, d)| d.as_slice())
    }

    #[test]
    fn a_swap_preview_keeps_the_packed_bike_under_it() {
        let root: PathBuf =
            std::env::temp_dir().join(format!("frost-packed-under-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let mp = root.to_str().unwrap();
        let bike = "MX1OEM_2023_KTM_450_SX-F";
        let bikes = crate::library::mods_subdir(mp, "mods/bikes");
        std::fs::create_dir_all(bikes.join(bike)).unwrap();
        write_pkz(
            &bikes.join(format!("{bike}.pkz")),
            &[
                (&format!("{bike}/model.edf"), b"packed mesh"),
                (&format!("{bike}/gfx.cfg"), b"packed gfx"),
                (&format!("{bike}/chassis.hrc"), b"packed hrc"),
                (&format!("{bike}/{bike}.geom"), b"packed geom"),
                (&format!("{bike}/paints/stock.pnt"), b"packed paint"),
            ],
        );
        let variant = bikes.join(bike).join(modelswap::LIB_DIR).join("Factory");
        std::fs::create_dir_all(&variant).unwrap();
        std::fs::write(variant.join("model.edf"), b"swap mesh").unwrap();

        let set = modelswap::preview_set(mp, bike, "Factory").expect("preview set");
        let files = mxb_core::viewer::gather_preview_files(&set).expect("preview files");

        // The bike comes through underneath...
        for base in ["gfx.cfg", "chassis.hrc", &format!("{bike}.geom"), "stock.pnt"] {
            assert!(named(&files, base).is_some(), "{base} missing from {:?}",
                files.iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>());
        }
        // ...and the swap's mesh, not the packed one, is what gets drawn.
        assert_eq!(named(&files, "model.edf"), Some(&b"swap mesh"[..]));
        assert_eq!(
            files.iter().filter(|(n, _)| crate::bikefiles::is_mesh(n)).count(),
            1,
            "the packed mesh must be replaced, not added alongside",
        );
        let _ = std::fs::remove_dir_all(&root);
    }
    /// The contract behind the Locker's 3D preview: what it shows is what applying the
    /// swap would give you. Run against a **real** bike, because the in-memory overlay has
    /// to pick up the `.hrc`s, `.geom` and textures the root keeps while the mesh comes
    /// from the variant folder — a synthetic bike can't exercise that chain.
    ///
    /// MXB_REAL_BIKES=~/Projects/PiBoSo/"MX Bikes" \
    ///   cargo test preview_matches_the_applied_swap -- --ignored --nocapture
    #[test]
    #[ignore]
    fn preview_matches_the_applied_swap() {
        let Ok(src_root) = std::env::var("MXB_REAL_BIKES") else {
            eprintln!("set MXB_REAL_BIKES to the MX Bikes folder to run");
            return;
        };
        let src_bikes = Path::new(&src_root).join("mods").join("bikes");
        let Some((bike, src_dir)) = std::fs::read_dir(&src_bikes)
            .expect("read bikes")
            .flatten()
            .map(|e| (e.file_name().to_string_lossy().to_string(), e.path()))
            .find(|(_, p)| p.is_dir() && crate::bikefiles::dir_has_mesh(p))
        else {
            eprintln!("no extracted bike with a mesh found");
            return;
        };
        eprintln!("using real bike: {bike}");

        let root: PathBuf =
            std::env::temp_dir().join(format!("frost-preview-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let mp = root.to_str().unwrap();
        let dst = crate::library::mods_subdir(mp, "mods/bikes").join(&bike);
        copy_tree(&src_dir, &dst);

        // A realistic swap set: the bike's own mesh under a variant name, nothing else.
        // The preview must find everything else at the root.
        let mesh = std::fs::read_dir(&dst)
            .unwrap()
            .flatten()
            .filter_map(|e| e.file_name().to_str().map(str::to_string))
            .find(|f| crate::bikefiles::is_mesh(f))
            .expect("mesh");
        let variant = dst.join("FrostMod Models").join("Factory");
        std::fs::create_dir_all(&variant).unwrap();
        std::fs::copy(dst.join(&mesh), variant.join(&mesh)).unwrap();

        let set = modelswap::preview_set(mp, &bike, "Factory").expect("preview set");
        eprintln!("keeps {:?} + brings {:?}", set.root_keep, set.variant_files);
        let files = mxb_core::viewer::gather_preview_files(&set).expect("preview files");
        let previewed = mxb_core::viewer::build_bike_model(
            "preview",
            "preview-test".into(),
            files,
            mxb_core::viewer::installed_paints(&set.bike_dir),
            // What `load_bike_model_blocking` derives for the bike it's compared against.
            Some(crate::library::mods_subdir(mp, "mods/tyres")),
            None,
            std::time::Instant::now(),
        )
        .expect("preview builds");
        assert!(!previewed.nodes.is_empty(), "the preview drew nothing");

        modelswap::apply_model_swap(mp, &bike, "Factory").expect("swap applies");
        let applied = mxb_core::viewer::load_bike_model_blocking(dst.to_string_lossy().to_string(), None)
            .expect("the swapped bike loads");

        assert_eq!(shape(&previewed), shape(&applied), "preview differs from the real swap");
        assert_eq!(
            previewed.paints.iter().map(|p| p.name.clone()).collect::<Vec<_>>(),
            applied.paints.iter().map(|p| p.name.clone()).collect::<Vec<_>>(),
            "the preview offers different paints",
        );
        let _ = std::fs::remove_dir_all(&root);
    }
    /// Stock parks every loose override, so there'd be nothing to draw if the packed model
    /// didn't come through underneath. Needs a real `.pkz` — that's the whole mechanism.
    ///
    /// MXB_REAL_BIKES=~/Projects/PiBoSo/"MX Bikes" \
    ///   cargo test preview_of_stock_shows_the_packed_model -- --ignored --nocapture
    #[test]
    #[ignore]
    fn preview_of_stock_shows_the_packed_model() {
        let Ok(src_root) = std::env::var("MXB_REAL_BIKES") else {
            eprintln!("set MXB_REAL_BIKES to the MX Bikes folder to run");
            return;
        };
        let src_bikes = Path::new(&src_root).join("mods").join("bikes");
        // A bike that is both extracted *and* packed — the loose files hide a packed model.
        let Some((bike, src_dir)) = std::fs::read_dir(&src_bikes)
            .expect("read bikes")
            .flatten()
            .map(|e| (e.file_name().to_string_lossy().to_string(), e.path()))
            .find(|(_, p)| {
                p.is_dir()
                    && crate::bikefiles::dir_has_mesh(p)
                    && crate::library::sibling_pkz(p).exists()
            })
        else {
            eprintln!("no bike with both a loose mesh and a .pkz found");
            return;
        };
        eprintln!("using real bike: {bike}");

        let root: PathBuf =
            std::env::temp_dir().join(format!("frost-preview-stock-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let mp = root.to_str().unwrap();
        let bikes = crate::library::mods_subdir(mp, "mods/bikes");
        copy_tree(&src_dir, &bikes.join(&bike));
        std::fs::copy(crate::library::sibling_pkz(&src_dir), bikes.join(format!("{bike}.pkz")))
            .unwrap();

        let set = modelswap::preview_set(mp, &bike, "Stock").expect("preview set");
        eprintln!("keeps {:?}", set.root_keep);
        assert!(
            !set.root_keep.iter().any(|f| crate::bikefiles::is_mesh(f)),
            "Stock must park every loose mesh",
        );
        let files = mxb_core::viewer::gather_preview_files(&set).expect("preview files");
        let m = mxb_core::viewer::build_bike_model(
            "stock preview",
            "stock-preview-test".into(),
            files,
            mxb_core::viewer::installed_paints(&set.bike_dir),
            Some(crate::library::mods_subdir(mp, "mods/tyres")),
            None,
            std::time::Instant::now(),
        )
        .expect("stock preview builds");
        assert!(!m.nodes.is_empty(), "the packed model didn't come through");
        let _ = std::fs::remove_dir_all(&root);
    }
}

#[cfg(test)]
mod shared_data_dir_tests {
    /// `mxb_core::config::DATA_ID` names the folder every binary reads its config from, and
    /// it has to keep naming *this* app's bundle identifier — that folder already exists on
    /// every install, holding the mods path, the logs and the installed FrostMod.
    ///
    /// The two are deliberately not the same constant: the studio ships under its own
    /// identifier and still reads this folder, so they cannot be wired together. That is
    /// exactly why they can drift, and why this reads the shipped config rather than
    /// trusting a second copy of the string.
    #[test]
    fn data_id_still_names_this_app_s_bundle_identifier() {
        let conf = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tauri.conf.json"),
        )
        .expect("tauri.conf.json");
        let v: serde_json::Value = serde_json::from_str(&conf).expect("valid json");
        let identifier = v["identifier"].as_str().expect("identifier");
        assert_eq!(
            identifier,
            mxb_core::config::DATA_ID,
            "the bundle identifier moved without DATA_ID following it — every install's \
             config, logs and FrostMod are under the old one",
        );
    }
}

/// The version to *show*, which is the release tag when this build came from one.
///
/// `tauri.conf.json` carries a plain `x.y.z` that the release workflow never rewrites, so a
/// build cut from `v0.8.0-beta.1` packages itself as `0.8.0` — indistinguishable from the
/// full release that follows. The tag is baked in by `build.rs` (`MXB_RELEASE_TAG`) and is
/// the only place the pre-release suffix survives.
///
/// Deliberately scoped to what the UI displays: the updater and the release showcase compare
/// against `package_info().version` and must keep doing so.
///
/// A tag is only believed when it looks like a version, so a stray `MXB_RELEASE_TAG=main`
/// can't put a branch name in the About box.
fn release_version(packaged: String) -> String {
    pick_release_version(option_env!("MXB_RELEASE_TAG"), packaged)
}


fn scan_library_blocking(
    app: tauri::AppHandle,
    subpath: String,
) -> Result<Vec<library::LibraryEntry>, String> {
    let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
    // ReShade presets aren't in the mods tree, so the scanner below would look in a folder
    // that doesn't exist and report every preset as not installed. Browse compares these
    // names against catalog titles to draw its "Installed" badge, so it has to be the real
    // list. See `reshade::status`.
    if reshade::is_reshade_subpath(&subpath) {
        return Ok(reshade::status(&cfg.reshade_dir())
            .presets
            .into_iter()
            .map(|p| library::LibraryEntry {
                modified: std::fs::metadata(&p.path)
                    .map(|m| library::mtime_ms(&m))
                    .unwrap_or(0),
                name: p.name,
                path: p.path,
                folder: String::new(),
                size: 0,
                kind: "loose".into(),
                category: "reshade".into(),
                parent: None,
                secured: false,
                locked: false,
                prefix: None,
                stock: false,
            })
            .collect());
    }
    let sound_bikes = sound_bikes_of(&app);
    // Looking at the library is the moment its record of what used to be there most needs to
    // be current. Detached and rate-limited: the scan the user is waiting on never pays for it.
    if ledger_due() {
        ledger_reconcile_detached(&app);
    }
    let mut entries =
        library::scan_library(&cfg.mods_path, &subpath, &sound_bikes, cfg.game()).map_err(|e| format!("{e:#}"))?;
    // Paint sync's files are other riders' paints: the library never offers them to browse,
    // export or share (`viewonly.rs`).
    let synced = viewonly::SyncedSet::read(&library::mods_root(&cfg.mods_path));
    if !synced.is_empty() {
        entries.retain(|e| !synced.has_path(&e.path));
    }
    Ok(entries)
}

/// Claim this player's MX Bikes GUID.
///
/// The GUID is the stable identity: a rider name is free text that changes between sessions
/// and two people can pick the same one, while the dedicated server logs a GUID with every
/// connection. Claiming is first-come on the server side.
#[tauri::command]
async fn set_guid(app: tauri::AppHandle, guid: String) -> Result<(), String> {
    claim_guid(&app, &guid).await
}

// the manager wrote, and shows the same games.
/// Paint sync's state, and whether this build is a pre-release.
///
/// Named for a toggle that no longer exists: it used to answer "should the unfinished
/// multiplayer surface be shown". Server creation is out of the app for now, so what is
/// left is what paint sync has published and pulled, plus the version the About page
/// badges. Kept under the old name because six call sites read it and none of them cares
/// what it is called.
#[tauri::command]
fn experimental_state(app: tauri::AppHandle) -> serde_json::Value {
    let cfg = config::load_or_detect(&app).unwrap_or_default();
    let version = release_version(app.package_info().version.to_string());
    serde_json::json!({
        "version": version,
        // A semver pre-release suffix (`0.8.0-beta.1`) is what the release workflow uses to
        // mark a build as a pre-release, so it is also what makes this build a beta.
        "prerelease": version.contains('-'),
        // An account, however it was come by. Since paint sync claims one on its own the
        // first time it runs, this stopped meaning "typed in an invite code" and now means
        // "the control plane knows who this is" — which is what every caller wanted.
        "enrolled": !cfg.cp_token.trim().is_empty(),
        "paintSyncEnabled": cfg.paint_sync_enabled,
        "paintSyncModels": cfg.paint_sync_models,
        "riderName": cfg.cp_rider_name,
        "guid": cfg.cp_guid,
        // What paint sync last managed, so the panel can say so on a cold start rather than
        // showing nothing until something happens to run.
        "sync": cfg.sync,
        // Whether there is a profile to publish at all. A rider name that matches no profile
        // on disk publishes nothing, silently, and that is worth saying out loud.
        "profile": sync_profile(&cfg),
        // Other people's paints currently sitting in the mods folder. The sync writes them
        // and, until it was given something to press, nothing ever took them out again.
        "syncedPaints": paintsync::installed_count(&cfg),
    })
}

#[tauri::command]
fn get_config(app: tauri::AppHandle) -> AppConfig {
    config::load(&app).unwrap_or_default()
}

/// The titles this build can drive, with their per-game capabilities. Static data —
/// the switcher and the feature gating both read it.
#[tauri::command]
fn list_games() -> Vec<crate::game::GameInfo> {
    crate::game::all_info()
}








#[tauri::command]
fn reveal_in_explorer(path: String) -> Result<(), String> {
    library::reveal_in_explorer(&path).map_err(|e| format!("{e:#}"))
}

/// One of the two folders the Library sits on top of.
#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
enum GameFolder {
    /// The mods tree itself — where everything the Library lists lives.
    Mods,
    /// The install dir, with the executable and the core archives.
    Game,
}

/// Which of the active title's own mods folders a subpath names, if it names exactly one.
///
/// Returns the name from [`game::GameProfile::mods_dirs`] rather than the caller's string,
/// so the path is built from the title's own table and a subpath arriving over IPC decides
/// only *which* entry to use. [`library::mods_subdir`] joins the segments it is given, so a
/// `..` in one would otherwise walk back out of the mods tree.
fn mods_dir_named(subpath: &str) -> Option<&'static str> {
    let mut segs = subpath.split(['/', '\\']).filter(|s| !s.is_empty());
    let first = segs.next()?;
    // `installSubpath` is `mods/<dir>`, but the leading segment is optional here for the
    // same reason `mods_subdir` tolerates it: a relocated tree is already the mods root.
    let leaf = if first.eq_ignore_ascii_case("mods") { segs.next()? } else { first };
    if segs.next().is_some() {
        return None; // deeper than one folder under `mods` — not a Library tab
    }
    game::active().mods_dirs.iter().copied().find(|d| d.eq_ignore_ascii_case(leaf))
}

#[cfg(test)]
mod mods_dir_named_tests {
    use super::mods_dir_named;

    #[test]
    fn names_the_folder_behind_a_library_tab() {
        // What the tabs actually send: a mod type's `installSubpath`.
        assert_eq!(mods_dir_named("mods/tracks"), Some("tracks"));
        assert_eq!(mods_dir_named("mods/bikes"), Some("bikes"));
        assert_eq!(mods_dir_named("mods/rider"), Some("rider"));
        assert_eq!(mods_dir_named("mods/misc"), Some("misc"));
    }

    #[test]
    fn takes_the_folder_on_its_own_and_spelled_either_way() {
        // A relocated tree is already the mods root, so the leading segment is optional.
        assert_eq!(mods_dir_named("tracks"), Some("tracks"));
        assert_eq!(mods_dir_named("Mods\\Tracks"), Some("tracks"));
        assert_eq!(mods_dir_named("mods//bikes"), Some("bikes"));
    }

    #[test]
    fn refuses_anything_that_is_not_one_of_the_games_own_folders() {
        // The command is reachable over IPC, and `mods_subdir` joins what it is given —
        // so a `..` here would walk back out of the mods tree.
        for bad in [
            "mods/../../Windows",
            "..",
            "mods/tracks/../../..",
            "/etc",
            "C:\\Windows",
            "mods/profiles",
            "reshade",
            "mods/tracks/deeper",
            "mods",
            "",
        ] {
            assert!(mods_dir_named(bad).is_none(), "{bad:?} must be refused");
        }
    }
}

/// Open one of the active title's folders in the OS file manager.
///
/// The path is resolved here rather than passed in from the UI. `mods_path` is either the
/// user folder or the mods tree itself, so only [`library::mods_root`] can say which folder
/// "the mods folder" is; and taking a choice of two instead of a path means the UI can't
/// ask for anything else to be opened.
///
/// `subpath` narrows the mods case to the folder behind one Library tab — the tab's own
/// `installSubpath`. A subpath that isn't one of the title's mods folders is refused rather
/// than sanitised; one that is, but that the game hasn't created yet, falls back to the
/// tree above it, so an untouched tab still lands somewhere useful.
#[tauri::command]
fn open_game_folder(
    app: tauri::AppHandle,
    which: GameFolder,
    subpath: Option<String>,
) -> Result<(), String> {
    let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
    let dir = match which {
        GameFolder::Mods => match subpath.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            Some(sub) => {
                let name = mods_dir_named(sub)
                    .ok_or_else(|| format!("not one of this game's mods folders: {sub}"))?;
                let dir = library::mods_subdir(&cfg.mods_path, &format!("mods/{name}"));
                if dir.is_dir() { dir } else { library::mods_root(&cfg.mods_path) }
            }
            None => library::mods_root(&cfg.mods_path),
        },
        GameFolder::Game => {
            let p = cfg.game_path.trim();
            if p.is_empty() {
                return Err("the game folder hasn't been set yet".into());
            }
            std::path::PathBuf::from(p)
        }
    };
    library::open_folder(&dir.to_string_lossy()).map_err(|e| format!("{e:#}"))
}

/// Open Windows Security on Ransomware protection, where Controlled folder access lives.
#[tauri::command]
fn open_ransomware_protection() -> Result<(), String> {
    #[cfg(windows)]
    std::process::Command::new("explorer")
        .arg("windowsdefender://ransomwareprotection")
        .spawn()
        .map_err(|e| format!("{e:#}"))?;
    Ok(())
}

#[tauri::command]
async fn scan_bike_targets(app: tauri::AppHandle) -> Result<Vec<String>, String> {
    tauri::async_runtime::spawn_blocking(move || scan_bike_targets_blocking(app))
        .await
        .map_err(|e| format!("scan_bike_targets task failed: {e}"))?
}

#[tauri::command]
async fn scan_library(
    app: tauri::AppHandle,
    subpath: String,
) -> Result<Vec<library::LibraryEntry>, String> {
    tauri::async_runtime::spawn_blocking(move || scan_library_blocking(app, subpath))
        .await
        .map_err(|e| format!("scan_library task failed: {e}"))?
}

#[tauri::command]
async fn scan_rider_targets(app: tauri::AppHandle) -> Result<library::RiderTargets, String> {
    tauri::async_runtime::spawn_blocking(move || scan_rider_targets_blocking(app))
        .await
        .map_err(|e| format!("scan_rider_targets task failed: {e}"))?
}


fn scan_bike_targets_blocking(app: tauri::AppHandle) -> Result<Vec<String>, String> {
    let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
    Ok(library::scan_bike_targets(&cfg.mods_path, &cfg.profiles_dir()))
}


fn scan_rider_targets_blocking(app: tauri::AppHandle) -> Result<library::RiderTargets, String> {
    let cfg = config::load(&app).map_err(|e| format!("{e:#}"))?;
    Ok(library::scan_rider_targets(&cfg.mods_path))
}



#[tauri::command]
fn presets_save(app: tauri::AppHandle, preset: presets::Preset) -> Result<(), String> {
    presets::save_preset(&presets_dir(&app)?, preset).map_err(|e| format!("{e:#}"))?;
    usage::track("preset.save");
    Ok(())
}


fn presets_dir(app: &tauri::AppHandle) -> Result<std::path::PathBuf, String> {
    app.path()
        .profile_local_data_dir()
        .map_err(|e| format!("{e:#}"))
}

/// Which profile paint sync speaks for.
///
/// The name enrolled with, when it matches a profile on disk — that is the identity other
/// players' apps key on. Otherwise the only profile there is, which is the overwhelmingly
/// common shape and saves asking a question with one possible answer.
fn sync_profile(cfg: &AppConfig) -> Option<String> {
    let profiles = presets::list_profiles(&cfg.profiles_dir());
    let enrolled = cfg.cp_rider_name.trim();
    if !enrolled.is_empty() {
        if let Some(hit) = profiles.iter().find(|p| p.eq_ignore_ascii_case(enrolled)) {
            return Some(hit.clone());
        }
    }
    (profiles.len() == 1).then(|| profiles[0].clone()).or_else(|| profiles.first().cloned())
}


/// Whether this build can decode real bike geometry (the optional local module is
/// compiled in). Public builds without it return `false`, so the UI hides the bike
/// 3D preview instead of showing a broken/empty one.
#[tauri::command]
fn bike_preview_available() -> bool {
    cfg!(sidecar)
}
// ─────────────────────────────────────────────────────────────────────────────────────
// Finding and starting Frost's Studio.
// ─────────────────────────────────────────────────────────────────────────────────────

/// Where Frost's Studio is installed, if it is.
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct StudioInstall {
    /// The binary to start. Absolute.
    path: String,
    /// What the installer recorded, when it recorded one. Empty on macOS and Linux, where
    /// there is no registry to ask.
    version: String,
}

/// The product name the studio ships under. Its install is filed under this, not under the
/// Cargo target name — see `apps/studio/src-tauri/tauri.conf.json`.
const STUDIO_PRODUCT: &str = "Frost Studio";

/// Read one string value out of HKCU.
///
/// Same three-line `advapi32` shape as [`startup_vetoed`], asking for a string instead of
/// the binary blob that one reads.
#[cfg(windows)]
fn hkcu_string(subkey: &str, value: &str) -> Option<String> {
    use std::os::raw::c_void;

    const HKEY_CURRENT_USER: isize = -2147483647; // 0x80000001
    const RRF_RT_REG_SZ: u32 = 0x0000_0002;

    #[link(name = "advapi32")]
    unsafe extern "system" {
        fn RegGetValueW(
            hkey: isize,
            subkey: *const u16,
            value: *const u16,
            flags: u32,
            typ: *mut u32,
            data: *mut c_void,
            data_len: *mut u32,
        ) -> i32;
    }

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    let sk = wide(subkey);
    let v = wide(value);
    let mut buf = [0u16; 512];
    let mut len = (buf.len() * 2) as u32;
    // SAFETY: a read-only registry query into a fixed stack buffer. `data_len` is in bytes
    // going in and coming out, which is why it is sized from `len() * 2`.
    let rc = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            sk.as_ptr(),
            v.as_ptr(),
            RRF_RT_REG_SZ,
            std::ptr::null_mut(),
            buf.as_mut_ptr() as *mut c_void,
            &mut len,
        )
    };
    if rc != 0 {
        return None;
    }
    let chars = (len as usize / 2).saturating_sub(1).min(buf.len());
    let s = String::from_utf16_lossy(&buf[..chars]);
    (!s.trim().is_empty()).then(|| s.trim().to_string())
}

/// Is Frost's Studio installed, and where?
///
/// Windows can answer properly: Tauri's NSIS template records the install directory under
/// `Software\<publisher>\<product>` and the version under the Uninstall key. Elsewhere the
/// answer is a search of the usual places, because there is nothing to ask — and an AppImage
/// cannot be found at all, which is what `studio_path` in the config is for.
#[tauri::command]
fn studio_install(app: tauri::AppHandle) -> Option<StudioInstall> {
    // A path the player pointed at wins: it is the only thing that can find an AppImage, and
    // someone who has set it means it. Same shape as `reshade_path`.
    if let Ok(cfg) = config::load(&app) {
        let manual = cfg.studio_path.trim();
        if !manual.is_empty() && std::path::Path::new(manual).exists() {
            return Some(StudioInstall { path: manual.to_string(), version: String::new() });
        }
    }

    #[cfg(windows)]
    {
        let dir = hkcu_string(&format!("Software\\Frost\\{STUDIO_PRODUCT}"), "")?;
        let exe = std::path::Path::new(&dir).join(format!("{STUDIO_PRODUCT}.exe"));
        // The key outlives a failed uninstall, so the file is what actually answers this.
        if !exe.is_file() {
            return None;
        }
        let version = hkcu_string(
            &format!(
                "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\{STUDIO_PRODUCT}"
            ),
            "DisplayVersion",
        )
        .unwrap_or_default();
        return Some(StudioInstall { path: exe.to_string_lossy().into_owned(), version });
    }

    #[cfg(target_os = "macos")]
    {
        for base in ["/Applications", "~/Applications"] {
            let base = if let Some(rest) = base.strip_prefix("~/") {
                dirs_next::home_dir()?.join(rest)
            } else {
                std::path::PathBuf::from(base)
            };
            let bundle = base.join(format!("{STUDIO_PRODUCT}.app"));
            if bundle.is_dir() {
                return Some(StudioInstall {
                    path: bundle.to_string_lossy().into_owned(),
                    version: String::new(),
                });
            }
        }
        None
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let mut roots: Vec<std::path::PathBuf> = std::env::var("PATH")
            .map(|p| std::env::split_paths(&p).collect())
            .unwrap_or_default();
        if let Some(home) = dirs_next::home_dir() {
            roots.push(home.join(".local/bin"));
        }
        roots.push(std::path::PathBuf::from("/usr/bin"));
        roots.push(std::path::PathBuf::from("/usr/local/bin"));
        // Several names, because the one on PATH depends on how it was installed: the deb
        // and the AppImage take `mainBinaryName`, a `cargo install` takes the crate name.
        for r in roots {
            for stem in ["Frost Studio", "frost-studio", "frost_studio"] {
                let p = r.join(stem);
                if p.is_file() {
                    return Some(StudioInstall {
                        path: p.to_string_lossy().into_owned(),
                        version: String::new(),
                    });
                }
            }
        }
        None
    }
}

/// Start Frost's Studio, optionally on a named screen.
///
/// Spawned directly rather than through `plugin-shell`'s `open()`: that hands the path to the
/// OS default handler, which on Linux is `xdg-open` and will not run an AppImage, and is the
/// wrong thing entirely for a macOS bundle path. Doing it here also means a real error
/// string for the toast.
///
/// `view` is passed through as `--view <name>` and is how the Plugins page opens a plugin
/// whose panels moved to the Studio. It is filtered to a plain identifier before it goes
/// anywhere near a command line: the name reaches here from the window, and a value with a
/// space or a quote in it is an argument list nobody intended.
#[tauri::command]
fn launch_studio(app: tauri::AppHandle, view: Option<String>) -> Result<(), String> {
    let found = studio_install(app).ok_or("Frost's Studio isn't installed")?;
    let path = std::path::PathBuf::from(&found.path);
    let view = view.filter(|v| {
        !v.is_empty()
            && v.len() <= 40
            && v.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    });

    #[cfg(target_os = "macos")]
    let mut cmd = {
        let mut c = std::process::Command::new("open");
        c.arg(&path);
        // `open` takes the app's own arguments after `--args`, and only there.
        if let Some(v) = &view {
            c.arg("--args").arg("--view").arg(v);
        }
        c
    };
    #[cfg(not(target_os = "macos"))]
    let mut cmd = {
        let mut c = std::process::Command::new(&path);
        if let Some(v) = &view {
            c.arg("--view").arg(v);
        }
        c
    };

    cmd.spawn().map(|_| ()).map_err(|e| format!("couldn't start Frost's Studio: {e}"))
}


/// The server browser's paint-sync badge.
///
/// Presence is keyed two ways for one server, so every one of these is about a row being
/// looked up twice and the two answers reconciled into one number.
#[cfg(test)]
mod paint_sync_badge_tests {
    use super::*;

    fn counts(pairs: &[(&str, u32)]) -> std::collections::HashMap<String, u32> {
        pairs.iter().map(|(k, n)| ((*k).to_string(), *n)).collect()
    }

    fn row(name: &str, address: &str) -> ServerRow {
        ServerRow { name: name.into(), address: address.into() }
    }

    /// A community server nobody registered: its riders are recorded under the folded name,
    /// because that is the only key every rider in the session can compute.
    #[test]
    fn a_server_is_found_by_its_folded_name() {
        let counts = counts(&[("mxb hub public", 4)]);
        let got = match_presence(&counts, &[], &[row("MXB  Hub   Public", "1.2.3.4:54210")]);
        assert_eq!(got.get("1.2.3.4:54210"), Some(&4), "{got:?}");
    }

    /// A rider who joined through the app reports the address, not the name — so a row whose
    /// name we have never seen still has to resolve.
    #[test]
    fn a_server_is_found_by_its_address() {
        let counts = counts(&[("1.2.3.4:54210", 2)]);
        let got = match_presence(&counts, &[], &[row("Something Else Entirely", "1.2.3.4:54210")]);
        assert_eq!(got.get("1.2.3.4:54210"), Some(&2), "{got:?}");
    }

    /// Both keys holding riders is the ordinary case in a mixed session, and the two sets
    /// overlap by an unknowable amount. Summing them would put four riders on a server that
    /// might hold two.
    #[test]
    fn two_keys_are_the_larger_not_the_sum() {
        let counts = counts(&[("1.2.3.4:54210", 2), ("night league", 3)]);
        let got = match_presence(&counts, &[], &[row("Night League", "1.2.3.4:54210")]);
        assert_eq!(got.get("1.2.3.4:54210"), Some(&3), "{got:?}");
    }

    /// Only a registered server whose owner has the pack is marked, matched by address with or
    /// without its port the way paint sync matches it.
    #[test]
    fn a_supporters_server_is_marked_by_address() {
        let server = |id: &str, address: &str, supporter: bool| paintsync::RegisteredServer {
            id: id.into(),
            name: id.into(),
            region: "eu".into(),
            address: address.into(),
            supporter,
        };
        let registry = vec![
            server("fan", "5.6.7.8:54210", true),
            server("other", "9.9.9.9:54210", false),
        ];
        let got = match_supporters(
            &registry,
            &[
                row("Fan's", "5.6.7.8:54210"),
                row("Other's", "9.9.9.9:54210"),
                row("Unlisted", "1.1.1.1:54210"),
            ],
        );
        assert_eq!(got, vec!["5.6.7.8:54210".to_string()]);
    }

    /// A registered server's riders are recorded under its registry id, which is neither its
    /// address nor its name — that is what the registry is fetched for.
    #[test]
    fn a_registered_server_resolves_through_its_id() {
        let registry = vec![paintsync::RegisteredServer {
            id: "mxb-eu-1".into(),
            name: "MXB EU 1".into(),
            region: "eu".into(),
            address: "5.6.7.8:54210".into(),
            supporter: false,
        }];
        let counts = counts(&[("mxb-eu-1", 6)]);
        let got = match_presence(&counts, &registry, &[row("MXB EU 1", "5.6.7.8:54210")]);
        assert_eq!(got.get("5.6.7.8:54210"), Some(&6), "{got:?}");
    }

    /// An empty entry is not a badge that says nothing, it is no badge. The frontend keys on
    /// presence in the map, so a zero here would draw one.
    #[test]
    fn a_server_with_nobody_on_it_is_absent() {
        let counts = counts(&[("somewhere else", 3)]);
        let got = match_presence(&counts, &[], &[row("Quiet Server", "9.9.9.9:54210")]);
        assert!(got.is_empty(), "{got:?}");
    }
}

#[cfg(test)]
mod locked_server_tests {
    use super::*;

    fn entry(address: &str, passworded: bool) -> serverbook::Entry {
        serverbook::Entry {
            row: WorldServer { address: address.into(), name: "S".into(), passworded, ..Default::default() },
            ..Default::default()
        }
    }

    #[test]
    fn only_a_book_row_marked_passworded_takes_the_password_dialog() {
        let book = [entry("203.0.113.10:54210", true), entry("203.0.113.11:54210", false)];
        assert!(locked_server(&book, "203.0.113.10").is_some(), "default port still matches");
        assert!(locked_server(&book, "203.0.113.11:54210").is_none());
        assert!(locked_server(&book, "203.0.113.12:54210").is_none());
    }

    /// The public build has no book, so the browser's own row has to be enough.
    #[test]
    fn a_listed_passworded_server_prompts_with_no_book_at_all() {
        let hint = JoinHint { passworded: true, name: "Bennys dedi".into(), lan_address: "10.0.0.2:54323".into() };
        assert_eq!(
            password_prompt(Some(&hint), Vec::new, "51.81.210.185:54323"),
            Some(("10.0.0.2:54323".to_string(), "Bennys dedi".to_string()))
        );
        // The list's row wins over a stale book, both ways.
        let open = JoinHint { passworded: false, ..hint };
        let book = || vec![entry("51.81.210.185:54323", true)];
        assert_eq!(password_prompt(Some(&open), book, "51.81.210.185:54323"), None);
        // A typed address still falls back to the book.
        assert!(password_prompt(None, book, "51.81.210.185:54323").is_some());
        assert!(password_prompt(None, Vec::new, "51.81.210.185:54323").is_none());
    }
}
