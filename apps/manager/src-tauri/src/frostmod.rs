use serde::Serialize;

// Must match the event name in frostmod's launcher.cpp / frostmod.cpp exactly.
#[cfg(windows)]
const RELOAD_EVENT_NAME: &[u8] = b"Local\\FrostModReload\0";

// Non-Windows builds only construct `Unsupported`; silence the dead-code lint.
#[allow(dead_code)]
#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ReloadOutcome {
    /// FrostMod was running and we signalled it to reload.
    Signaled,
    /// FrostMod isn't running (the event doesn't exist).
    NotRunning,
    /// This platform can't talk to FrostMod (non-Windows dev builds).
    Unsupported,
    /// Delayed until the game has been off an online server for five minutes.
    Held,
}

#[cfg(windows)]
mod ffi {
    use std::os::raw::c_void;

    pub type Handle = *mut c_void;

    // kernel32 is auto-linked on Windows.
    extern "system" {
        pub fn OpenEventA(desired_access: u32, inherit_handle: i32, name: *const u8) -> Handle;
        pub fn SetEvent(handle: Handle) -> i32;
        pub fn CloseHandle(handle: Handle) -> i32;
    }

    /// Right to `SetEvent`/`ResetEvent` — all we need to poke the reload event.
    pub const EVENT_MODIFY_STATE: u32 = 0x0002;
}

/// Open FrostMod's reload event, returning a live handle if it exists.
#[cfg(windows)]
fn open_reload_event() -> ffi::Handle {
    // SAFETY: passing a valid NUL-terminated ANSI name; a null return just means
    // the event doesn't exist (FrostMod not running) or access was denied.
    unsafe { ffi::OpenEventA(ffi::EVENT_MODIFY_STATE, 0, RELOAD_EVENT_NAME.as_ptr()) }
}

/// Signal FrostMod to re-scan the mods folder. Best-effort.
#[cfg(windows)]
pub(crate) fn signal_reload_now() -> ReloadOutcome {
    // Only the plugin this app installed, as for commands. The event is named the same by
    // every FrostMod, so with Game Integration off it reaches whatever copy sits in the game's
    // plugins folder — one the app never updates. FrostMod 0.52.2 replayed an older build's
    // reload table on beta21g and closed the game right after a track install (2026-12-02).
    if !is_running() {
        return ReloadOutcome::NotRunning;
    }
    let handle = open_reload_event();
    if handle.is_null() {
        return ReloadOutcome::NotRunning;
    }
    // SAFETY: `handle` is a valid event handle we just opened; we own it and
    // close it below.
    let ok = unsafe { ffi::SetEvent(handle) } != 0;
    unsafe { ffi::CloseHandle(handle) };
    // Signal failed (e.g. FrostMod is elevated and we aren't) — treat as not usable.
    if ok {
        ReloadOutcome::Signaled
    } else {
        ReloadOutcome::NotRunning
    }
}

/// Is FrostMod's reload event there? (Can we open it?)
///
/// FrostMod's game plugin creates this event as it initialises.
#[cfg(windows)]
fn launcher_running() -> bool {
    let handle = open_reload_event();
    if handle.is_null() {
        return false;
    }
    unsafe { ffi::CloseHandle(handle) };
    true
}

/// Whether FrostMod's game plugin has created its reload event yet, i.e. a signal sent now is
/// one it will act on. FrostMod drops a signal that was already set when it initialised.
#[cfg(windows)]
pub fn reload_listener_present() -> bool {
    launcher_running()
}

/// Linux and macOS: FrostMod runs inside a Wine prefix — Proton's on Linux, a
/// CrossOver/Whisky bottle on macOS — and its reload event is a Wine kernel object we have
/// no way to open from out here, where this app is a native process outside that prefix.
/// The command file is the way in instead (see `send_command`), and `reload_mods` is the
/// verb FrostMod v0.13.0 added for exactly this. A FrostMod too old to read that file is
/// refused a start at all ([`reads_command_files`]), so anything running here can hear us.
#[cfg(any(target_os = "linux", target_os = "macos"))]
pub(crate) fn signal_reload_now() -> ReloadOutcome {
    match send_command(command_json("reload_mods", "")) {
        CommandOutcome::Signaled => ReloadOutcome::Signaled,
        CommandOutcome::NotRunning => ReloadOutcome::NotRunning,
        // A command we couldn't write is a reload that won't happen, and saying "not
        // running" about a FrostMod that is running would send the player looking in the
        // wrong place — but there is no truer answer in this enum, and the write failure
        // is logged where it happens.
        _ => ReloadOutcome::NotRunning,
    }
}

#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
pub(crate) fn signal_reload_now() -> ReloadOutcome {
    ReloadOutcome::Unsupported
}

/// Signal a full content reload, or hold it while an online session is active.
pub fn signal_reload() -> ReloadOutcome {
    if crate::serverhold::on_server_now() {
        crate::serverhold::hold(ReloadKind::Full, "full reload");
        ReloadOutcome::Held
    } else {
        signal_reload_now()
    }
}

/// The plugin copy the app installed while FrostMod runs as a game plugin.
///
/// Held here rather than asked of the app each time because `is_running` is reached from
/// the command senders, which hold no Tauri handle — the same reason as `COMMAND_DIR`.
/// Kept current by `frostmod_manage::sync_plugin`, which is what knows the version and the
/// game folder.
static PLUGIN_MODE: std::sync::Mutex<Option<std::path::PathBuf>> = std::sync::Mutex::new(None);

/// Set the plugin copy used by `is_running`. Called by `frostmod_manage`.
pub fn set_plugin_mode(dlo: Option<std::path::PathBuf>) {
    if let Ok(mut slot) = PLUGIN_MODE.lock() {
        *slot = dlo;
    }
}

/// The installed plugin copy, when FrostMod runs as a plugin alone.
pub fn plugin_mode() -> Option<std::path::PathBuf> {
    PLUGIN_MODE.lock().ok().and_then(|slot| slot.clone())
}

/// Is a plugin-only FrostMod active? It is whenever the game is up with the plugin in its
/// `plugins` folder: the game loads every `.dlo` there at startup, and there is no process
/// of FrostMod's own to look for. Pure so the rule is testable without a game.
pub fn plugin_running(game_running: bool, plugin_installed: bool) -> bool {
    game_running && plugin_installed
}

/// Is FrostMod currently running?
///
/// FrostMod is running when the game is up with the managed plugin installed.
pub fn is_running() -> bool {
    plugin_mode().is_some_and(|dlo| plugin_running(crate::gameproc::is_game_running(), dlo.exists()))
}

// ===========================================================================
// Command channel — payload-carrying commands to FrostMod.
//
// The reload event carries no payload, so anything needing an argument (a bike
// id) needs its own channel: mxb-app writes a small JSON command file, then
// signals a DEDICATED event so FrostMod can't confuse a command with a mods
// rescan. FrostMod reads the file on wake and dispatches on its render thread
// (refusals are logged there, not returned here — this side is fire-and-forget).
// Must match `HandleFrostModCommand` in frostmod.cpp, verb names included.
//
// Verbs:
//   `refresh_bike_model` — the named bike's model changed on disk. FrostMod logs it and
//       puts a notice on screen; it does NOT re-apply the bike (v0.9.11 removed that —
//       the replay crashed the game). The player has to switch bike category away and
//       back; reselecting the same bike does not re-read the model.
//   `swap_bike` — switch the active bike outright. NOT implemented in FrostMod
//       yet (Stage B); it logs and ignores.
//   `refresh_gear` — rider gear (helmet, boots, rider model) changed on disk; rebuild only
//       the rider lists and their paints. See `GEAR_REFRESH_MIN_VERSION`.
//   `refresh_paints` — paints or gear changed on disk; re-run the game's customization
//       loader in-process so the look is live. Carries no bike id. See
//       `PAINT_REFRESH_MIN_VERSION`.
//   `reset_server_browser` — close the game's half-open master session so the next Browse
//       starts clean. FrostMod does this by itself when it recognises the wedge; this is
//       the button for when it declines to. Carries no bike id.
//
// A verb the running FrostMod predates is logged as unknown and dropped, which
// looks exactly like success from this side — see `supports_model_refresh`.
// ===========================================================================
// The file, its path, its JSON and the event live in `mxb_core::frostmodcmd`, so the Studio
// writes exactly the document this app does. Only *whether* to send stays here.
pub use mxb_core::frostmodcmd::CommandOutcome;
#[cfg(any(target_os = "linux", target_os = "macos"))]
pub use mxb_core::frostmodcmd::set_command_dir;
use mxb_core::frostmodcmd::command_json;
#[cfg(test)]
use mxb_core::frostmodcmd::command_json_at;

#[cfg(windows)]
fn send_command(json: String) -> CommandOutcome {
    mxb_core::frostmodcmd::write_and_signal(json)
}

/// Linux and macOS: the file is the whole signal. There is no event to pulse —
/// `Local\FrostModCommand` belongs to the Wine prefix FrostMod runs in, and this process is
/// outside it — so the write lands in FrostMod's folder and its poll picks it up within
/// about a fifth of a second. Whether it's running is asked of the process table first, so
/// a command isn't left on disk for a FrostMod that will read it at some unrelated future
/// start-up.
#[cfg(any(target_os = "linux", target_os = "macos"))]
fn send_command(json: String) -> CommandOutcome {
    if !is_running() {
        return CommandOutcome::NotRunning;
    }
    mxb_core::frostmodcmd::write_command_file(&json)
}

#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
fn send_command(json: String) -> CommandOutcome {
    // Still write the command file on dev builds so the contract can be inspected.
    let _ = mxb_core::frostmodcmd::write_command_file(&json);
    CommandOutcome::Unsupported
}

/// The oldest FrostMod that handles `refresh_paints`: v0.39.0. An older build logs the verb as
/// unknown and drops it, which from here looks like success, so it is never sent one.
const PAINT_REFRESH_MIN_VERSION: Option<&str> = Some("v0.39.0");

/// May we send `refresh_paints` to the installed FrostMod, tagged `tag`?
pub fn paint_refresh_supported(tag: Option<&str>) -> bool {
    let Some(min) = PAINT_REFRESH_MIN_VERSION else { return false };
    match (tag.and_then(version_parts), version_parts(min)) {
        (Some(have), Some(min)) => have >= min,
        _ => false,
    }
}

/// Ask FrostMod to re-run the game's customization loader, so changed paints show now.
/// Callers clear [`paint_refresh_supported`] first.
pub fn signal_refresh_paints() -> CommandOutcome {
    send_command(command_json("refresh_paints", ""))
}

/// The oldest FrostMod that handles `refresh_gear`: v0.39.3. An older one drops the verb as
/// unknown, which from here looks like success, so it gets the full reload instead.
const GEAR_REFRESH_MIN_VERSION: &str = "v0.39.3";

/// May we send `refresh_gear` to the installed FrostMod, tagged `tag`?
pub fn gear_refresh_supported(tag: Option<&str>) -> bool {
    match (tag.and_then(version_parts), version_parts(GEAR_REFRESH_MIN_VERSION)) {
        (Some(have), Some(min)) => have >= min,
        _ => false,
    }
}

/// The oldest FrostMod that replaces remote riders' model-swap ids from a LOOKS payload.
pub const RIDER_LOOKS_MIN_VERSION: &str = "v0.53.0";

pub fn rider_looks_supported(tag: Option<&str>) -> bool {
    match (tag.and_then(version_parts), version_parts(RIDER_LOOKS_MIN_VERSION)) {
        (Some(have), Some(min)) => have >= min,
        _ => false,
    }
}

/// Replace FrostMod's complete remote-rider model map. Callers apply the version gate.
pub fn signal_set_rider_looks(looks: &str) -> CommandOutcome {
    send_command(mxb_core::frostmodcmd::rider_looks_json(looks))
}

/// Ask FrostMod to rebuild the rider gear lists (helmets, boots, rider models, protections
/// and their paints). Callers clear [`gear_refresh_supported`] first.
pub fn signal_refresh_gear() -> CommandOutcome {
    if crate::serverhold::on_server_now() {
        crate::serverhold::hold(ReloadKind::Gear, "gear refresh");
        CommandOutcome::Held
    } else {
        send_command(command_json("refresh_gear", ""))
    }
}

/// The oldest FrostMod that handles `refresh_tracks` and `refresh_bikes` (frostmod#139). An
/// older one drops the verbs, so it gets the full reload instead.
const TRACKS_BIKES_REFRESH_MIN_VERSION: &str = "v0.49.8";

/// May we send `refresh_tracks` / `refresh_bikes` to the installed FrostMod, tagged `tag`?
pub fn tracks_bikes_refresh_supported(tag: Option<&str>) -> bool {
    match (tag.and_then(version_parts), version_parts(TRACKS_BIKES_REFRESH_MIN_VERSION)) {
        (Some(have), Some(min)) => have >= min,
        _ => false,
    }
}

/// The oldest FrostMod that reads `texcompress=1` from `frostmod_radar.cfg` (compressed
/// texture uploads, about 1-1.5 GB less RAM per track). An older one ignores the key.
pub const TEXCOMPRESS_MIN_VERSION: &str = "v0.49.9";

/// Does the installed FrostMod, tagged `tag`, honour `texcompress`? An unreadable tag is no.
pub fn texcompress_supported(tag: Option<&str>) -> bool {
    match (tag.and_then(version_parts), version_parts(TEXCOMPRESS_MIN_VERSION)) {
        (Some(have), Some(min)) => have >= min,
        _ => false,
    }
}

/// The oldest FrostMod that reads `nantrap=1` from `frostmod_radar.cfg` (logs where a physics
/// NaN starts). An older one ignores the key.
pub const NANTRAP_MIN_VERSION: &str = "v0.49.10";

/// Does the installed FrostMod, tagged `tag`, honour `nantrap`? An unreadable tag is no.
pub fn nantrap_supported(tag: Option<&str>) -> bool {
    match (tag.and_then(version_parts), version_parts(NANTRAP_MIN_VERSION)) {
        (Some(have), Some(min)) => have >= min,
        _ => false,
    }
}

/// The oldest FrostMod that reads `aussiemode=1` from `frostmod_radar.cfg` (other riders'
/// collision bodies on the Beta 20 spring). An older one ignores the key.
pub const AUSSIEMODE_MIN_VERSION: &str = "v0.52.0";

/// Does the installed FrostMod, tagged `tag`, honour `aussiemode`? An unreadable tag is no.
pub fn aussiemode_supported(tag: Option<&str>) -> bool {
    match (tag.and_then(version_parts), version_parts(AUSSIEMODE_MIN_VERSION)) {
        (Some(have), Some(min)) => have >= min,
        _ => false,
    }
}

/// Which of FrostMod's content refreshes to ask for. The smaller ones replay only some rows of
/// its verified reload table, so they skip the slow lists:
/// `Paints` the six paint lists; `Gear` the rider gear models and every paint list; `Tracks`
/// the track list; `Bikes` the bike list, the series and the bike paints; `Full` everything.
#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ReloadKind {
    Paints,
    Gear,
    Tracks,
    Bikes,
    Full,
}

fn held_kind(kind: ReloadKind, holding: bool) -> bool {
    holding && kind != ReloadKind::Paints
}

/// The verb for `kind`, or `None` when the installed FrostMod (tagged `tag`) can't do that
/// refresh and should get the full reload instead. Pure, so the fallback rule is testable.
pub fn reload_kind_verb(kind: ReloadKind, tag: Option<&str>) -> Option<&'static str> {
    match kind {
        ReloadKind::Paints if paint_refresh_supported(tag) => Some("refresh_paints"),
        ReloadKind::Gear if gear_refresh_supported(tag) => Some("refresh_gear"),
        ReloadKind::Tracks if tracks_bikes_refresh_supported(tag) => Some("refresh_tracks"),
        ReloadKind::Bikes if tracks_bikes_refresh_supported(tag) => Some("refresh_bikes"),
        _ => None,
    }
}

/// Ask FrostMod for one kind of content refresh, next to [`signal_reload`] (which stays the
/// full reload, on the reload event, for every FrostMod). A FrostMod too old for the kind, or
/// a command that couldn't be delivered, gets the full reload instead.
pub fn signal_reload_kind(kind: ReloadKind, tag: Option<&str>) -> ReloadOutcome {
    if held_kind(kind, crate::serverhold::on_server_now()) {
        crate::serverhold::hold(kind, "scoped content refresh");
        return ReloadOutcome::Held;
    }
    signal_reload_kind_now(kind, tag)
}

pub(crate) fn signal_reload_kind_now(kind: ReloadKind, tag: Option<&str>) -> ReloadOutcome {
    if kind == ReloadKind::Full {
        return signal_reload_now();
    }
    let Some(verb) = reload_kind_verb(kind, tag) else {
        return signal_reload_now();
    };
    match send_command(command_json(verb, "")) {
        CommandOutcome::Signaled => ReloadOutcome::Signaled,
        CommandOutcome::Unsupported => ReloadOutcome::Unsupported,
        _ => signal_reload_now(),
    }
}

pub(crate) fn signal_held_kind_now(kind: ReloadKind) -> ReloadOutcome {
    if kind == ReloadKind::Full {
        return signal_reload_now();
    }
    let verb = match kind {
        ReloadKind::Paints => "refresh_paints",
        ReloadKind::Gear => "refresh_gear",
        ReloadKind::Tracks => "refresh_tracks",
        ReloadKind::Bikes => "refresh_bikes",
        ReloadKind::Full => unreachable!(),
    };
    match send_command(command_json(verb, "")) {
        CommandOutcome::Signaled => ReloadOutcome::Signaled,
        CommandOutcome::Unsupported => ReloadOutcome::Unsupported,
        _ => signal_reload_now(),
    }
}

/// The oldest FrostMod that filters the game's content scan by `frostmod_racemode.txt`, which
/// Auto race mode hands it instead of moving files.
const RACE_FILTER_MIN_VERSION: &str = "v0.40.0";

/// Does the installed FrostMod, tagged `tag`, read Auto race mode's allow-list?
pub fn race_filter_supported(tag: Option<&str>) -> bool {
    match (tag.and_then(version_parts), version_parts(RACE_FILTER_MIN_VERSION)) {
        (Some(have), Some(min)) => have >= min,
        _ => false,
    }
}

/// Ask FrostMod to swap the active bike to `bike_id`.
/// NOTE: FrostMod does not implement this verb yet — it logs and ignores it.
pub fn signal_swap_bike(bike_id: &str) -> CommandOutcome {
    send_command(command_json("swap_bike", bike_id))
}

/// Tell FrostMod that `bike_id`'s model changed on disk. It answers with an in-game
/// notice; the mesh does not reload on its own, and only a bike-category switch away
/// and back re-reads it (see the verb table above).
///
/// NOT safe to fire at every FrostMod — see `model_refresh_is_safe`, which every
/// caller must clear first.
pub fn signal_refresh_model(bike_id: &str) -> CommandOutcome {
    send_command(command_json("refresh_bike_model", bike_id))
}

/// Ask FrostMod to close the game's master session, so the next Browse starts from nothing.
///
/// For the bug where the in-game browser says "connection timeout" for the rest of a session
/// after you leave a server. The game's login state is left half-open — the socket keeps the
/// source port it has had since the first Browse, and the master may still hold a session for
/// the account — and the only thing that tears it down is a command the game reaches solely
/// through the browser's own cancel path. FrostMod watches for the wedge and clears it
/// unprompted; this is the manual half, for a case its rule declines to act on.
///
/// Safe to send to any FrostMod that understands it — see `server_browser_reset_supported`
/// for why an older one is withheld from rather than allowed to no-op.
pub fn signal_reset_server_browser() -> CommandOutcome {
    send_command(command_json("reset_server_browser", ""))
}

/// The oldest FrostMod that knows the `reset_server_browser` verb.
///
/// A capability floor, not a safety one — an older FrostMod logs the verb as unknown and
/// drops it, which costs nothing. It is here because from this side that is indistinguishable
/// from success, and a button that reports "done" while doing nothing is worse than one that
/// says it can't. Must stay in step with the FrostMod release that adds the verb.
pub const SERVER_BROWSER_RESET_MIN_VERSION: &str = "v0.34.0";

/// May we send `reset_server_browser` to the installed FrostMod, tagged `tag`?
///
/// An unreadable tag counts as unsupported, for the same reason the floor exists at all: we
/// would rather tell the player we can't than claim we did.
pub fn server_browser_reset_supported(tag: Option<&str>) -> bool {
    match (tag.and_then(version_parts), version_parts(SERVER_BROWSER_RESET_MIN_VERSION)) {
        (Some(have), Some(min)) => have >= min,
        _ => false,
    }
}

/// The oldest FrostMod we will send `refresh_bike_model` to.
///
/// This is a **safety** floor, not a capability floor. v0.9.9 introduced the verb and
/// handles it — badly: it replays the game's captured bike-apply call with a descriptor
/// it does not own, never validates the object that call mutates, and swallows the
/// resulting access violation, so the game keeps running on a half-swapped machine and
/// crashes to desktop at the *next* bike the player selects by hand. Withholding the
/// command is the only fix available from this side; v0.9.11 is the release that stops
/// replaying. Raise this again if a later FrostMod changes how the verb behaves.
///
/// Why v0.9.11 and not v0.9.10: a `v0.9.10-rc1` was published from a branch that never
/// removed the replay, and its own `version.h` reads 0.9.10. Since this gate compares
/// numerically, a v0.9.10 floor would read that pre-release as new enough and hand it the
/// verb that crashes it. FrostMod took the next number to put itself unambiguously above
/// that tag; the two constants must stay in step.
pub const MODEL_REFRESH_MIN_VERSION: &str = "v0.9.11";

/// Parse a release tag (`v0.9.9`, `0.10.0`, `v1.0.0-rc1`) into comparable parts.
/// `None` when the tag isn't a version we can read.
fn version_parts(tag: &str) -> Option<(u32, u32, u32)> {
    let core = tag.trim().trim_start_matches(['v', 'V']);
    // Drop any pre-release/build tail: `0.9.9-rc1` is 0.9.9 for our purposes, since
    // the verb either exists in that build or it doesn't.
    let core = core.split(['-', '+']).next()?;
    let mut it = core.split('.');
    let major = it.next()?.parse().ok()?;
    // A tag may be `v1` or `v1.2` — a missing part is zero, not a parse failure.
    let minor = it.next().map_or(Some(0), |s| s.parse().ok())?;
    let patch = it.next().map_or(Some(0), |s| s.parse().ok())?;
    Some((major, minor, patch))
}

/// May we send `refresh_bike_model` to the installed FrostMod, tagged `tag`?
///
/// A tag we can't read — absent `version.txt`, or one holding something that isn't a
/// version — counts as **unsafe**. That inverts the old rule, which gave an unreadable
/// tag the benefit of the doubt because the cost of being wrong was an over-cautious
/// toast. The cost is now a crash to desktop (see `MODEL_REFRESH_MIN_VERSION`), so an
/// unknown build is one we don't poke; the player re-selects the bike instead.
pub fn model_refresh_is_safe(tag: Option<&str>) -> bool {
    match (tag.and_then(version_parts), version_parts(MODEL_REFRESH_MIN_VERSION)) {
        (Some(have), Some(min)) => have >= min,
        _ => false,
    }
}

/// The oldest FrostMod that can be driven from outside a Wine prefix — Linux and macOS.
///
/// Not a safety floor like the two around it — a capability one. Every FrostMod before
/// v0.13.0 reads its command file only when the command *event* fires, and that event is a
/// Wine kernel object: a native app out here can't pulse it, so an older build under Proton
/// or in a bottle would take every write and never look. It would inject fine and reload on
/// `F8`, and every button in this app would quietly do nothing. v0.13.0 is the release that
/// polls the file, so off Windows it is the floor for starting FrostMod at all.
// Off-Windows question: on Windows the event channel is used instead.
#[cfg_attr(windows, allow(dead_code))]
pub const FILE_CHANNEL_MIN_VERSION: &str = "v0.13.0";

/// Does the installed FrostMod, tagged `tag`, read commands from a file?
///
/// An unreadable tag counts as no — same reasoning as the floors around it, with a milder
/// cost: the player is told to update rather than left with buttons that do nothing.
#[cfg_attr(windows, allow(dead_code))]
pub fn reads_command_files(tag: Option<&str>) -> bool {
    match (tag.and_then(version_parts), version_parts(FILE_CHANNEL_MIN_VERSION)) {
        (Some(have), Some(min)) => have >= min,
        _ => false,
    }
}

/// The oldest FrostMod that may be installed as the session plugin.
///
/// A safety floor, and the sharpest one here. The session plugin is a copy of
/// `frostmod.dll` under the name `frostmod_session.dlo`, and FrostMod decides from that
/// name to install no hooks, draw nothing and only publish the server name. A build that
/// predates the name doesn't know it: dropped into the game's `plugins` folder it runs as a
/// *full* plugin, alongside the copy we inject, and two FrostMods hooking the same
/// functions in one process is how the game hangs at a black screen before the loading
/// screen. That has happened to a player once already, from a stale hand-installed plugin.
///
/// So an unreadable tag is a no, and so is anything below this: we would rather not know
/// which server a rider is on than take their game down finding out.
pub const SESSION_PLUGIN_MIN_VERSION: &str = "v0.17.0";

/// May we install the session plugin from the FrostMod tagged `tag`?
#[cfg_attr(not(any(windows, target_os = "linux", target_os = "macos")), allow(dead_code))]
pub fn session_plugin_is_safe(tag: Option<&str>) -> bool {
    match (tag.and_then(version_parts), version_parts(SESSION_PLUGIN_MIN_VERSION)) {
        (Some(have), Some(min)) => have >= min,
        _ => false,
    }
}

/// The first FrostMod that runs as a PiBoSo game plugin alone, with nothing injected.
///
/// From here on the app installs `frostmod.dll` as `<game>\plugins\frostmod.dlo`, points it
/// at our FrostMod folder with `frostmod.dir`, and never starts `frostmod.exe` — the injector
/// is what Windows Defender objects to, and a plugin needs none. v0.41.0 is the build that
/// reads `frostmod.dir` (without it the plugin would keep its log, flags and command file in
/// the game's `plugins` folder, where the app looks for none of them) and that publishes the
/// server name in its main session block, which retires `frostmod_session.dlo`.
///
/// Below it, and for a tag we can't read, everything stays as it was: an older plugin would
/// not find its files, and one next to the injected copy would install the same hooks twice.
pub const PLUGIN_ONLY_MIN_VERSION: &str = "v0.41.0";

/// Does the FrostMod tagged `tag` run as a game plugin alone?
pub fn plugin_only(tag: Option<&str>) -> bool {
    match (tag.and_then(version_parts), version_parts(PLUGIN_ONLY_MIN_VERSION)) {
        (Some(have), Some(min)) => have >= min,
        _ => false,
    }
}

/// The oldest FrostMod that is safe to run against GP Bikes.
///
/// Same shape as [`MODEL_REFRESH_MIN_VERSION`], and the same kind of reason. FrostMod
/// v0.10.0 is the first build that attaches to `gpbikes.exe` at all — but its reload ran
/// MX Bikes' step table inside GP Bikes, calling arbitrary functions and zeroing arbitrary
/// globals, which crashed the game on the first reload. v0.11.0 gives GP Bikes its own
/// table and refuses the reload outright for any title that has none.
///
/// So the floor is not "does this build know about GP Bikes" (v0.10.0 does) but "will this
/// build avoid taking the game down" — which starts at v0.11.0.
pub const GPB_MIN_VERSION: &str = "v0.11.0";

/// Is the installed FrostMod, tagged `tag`, safe to offer for `game`?
///
/// MX Bikes is unaffected: every FrostMod that ever shipped was built for it. An
/// unreadable tag is treated as unsafe for the same reason as `model_refresh_is_safe` —
/// the cost of guessing wrong is a crash to desktop, not an over-cautious toast.
pub fn supported_for_game(game: crate::game::Game, tag: Option<&str>) -> bool {
    let min = match game {
        crate::game::Game::Mxb => return true,
        crate::game::Game::Gpb => GPB_MIN_VERSION,
    };
    match (tag.and_then(version_parts), version_parts(min)) {
        (Some(have), Some(floor)) => have >= floor,
        _ => false,
    }
}

// ===========================================================================
// Is the game-loaded plugin connected?
//
// The integration now runs only as a game plugin. Its dedicated shared-memory session
// block is the handshake: if its sequence is advancing, the plugin is loaded and active.
// The old module-list check looked for an injected `frostmod.dll`, which correctly does not
// exist in plugin-only mode and therefore left the badge permanently Off.
// ===========================================================================

/// How long to give the game-loaded plugin to publish its first handshake.
const ATTACH_GRACE: std::time::Duration =
    crate::voice::gamesession::PLUGIN_HEARTBEAT_GRACE;

/// When we first saw a game with no FrostMod in it, for [`ATTACH_GRACE`]. Cleared whenever
/// the answer is anything else, so each game session gets its own grace period.
static WAITING_SINCE: std::sync::Mutex<Option<std::time::Instant>> = std::sync::Mutex::new(None);

/// Whether the full FrostMod plugin is connected to the running game.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AttachState {
    /// No game running, so nothing to be attached to.
    GameNotRunning,
    /// The game-loaded plugin's heartbeat is current.
    Attached,
    /// The game is up, the plugin isn't connected yet, and startup grace remains.
    Attaching,
    /// The game is up, but the plugin handshake is absent or stale.
    NotAttached,
    /// Kept for wire compatibility with older frontends; plugin mode does not use it.
    Blocked,
    /// This platform can't answer the question.
    Unknown,
}

/// The attach answer, plus what to do about it when it's bad news.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Attachment {
    pub state: AttachState,
    /// What is wrong and how to fix it. Empty unless the state calls for it — the good
    /// states are their own explanation.
    pub reason: String,
}

impl Attachment {
    fn plain(state: AttachState) -> Self {
        Self { state, reason: String::new() }
    }
}

/// Decide how long a game has been sitting there without FrostMod in it.
///
/// Split from [`attachment`] so the grace period is testable without a game: `now` is the
/// clock, and the `Option` is the stored "first seen like this" the caller keeps.
fn waiting_verdict(
    first_seen: &mut Option<std::time::Instant>,
    now: std::time::Instant,
) -> AttachState {
    let since = *first_seen.get_or_insert(now);
    if now.duration_since(since) >= ATTACH_GRACE {
        AttachState::NotAttached
    } else {
        AttachState::Attaching
    }
}

/// Is FrostMod actually in the game — and if not, why not?
pub fn attachment() -> Attachment {
    use crate::gameproc::GameModules;
    static PLUGIN: std::sync::OnceLock<crate::voice::gamesession::Reader> =
        std::sync::OnceLock::new();

    // Every answer but "the game is up and FrostMod isn't in it yet" ends the wait, so a
    // later session that comes back around to that state gets a fresh grace period rather
    // than inheriting the last one's — which would have it warn instantly.
    let forget_the_wait = || {
        if let Ok(mut slot) = WAITING_SINCE.lock() {
            *slot = None;
        }
    };

    match crate::gameproc::game_modules() {
        GameModules::NotRunning => {
            forget_the_wait();
            Attachment::plain(AttachState::GameNotRunning)
        }
        GameModules::Unavailable => {
            forget_the_wait();
            Attachment::plain(AttachState::Unknown)
        }
        GameModules::Denied | GameModules::Loaded(_)
            if PLUGIN
                .get_or_init(crate::voice::gamesession::Reader::default)
                .plugin_connected() =>
        {
            forget_the_wait();
            Attachment::plain(AttachState::Attached)
        }
        GameModules::Denied | GameModules::Loaded(_) => {
            let now = std::time::Instant::now();
            let state = match WAITING_SINCE.lock() {
                Ok(mut slot) => waiting_verdict(&mut slot, now),
                // A poisoned lock must not be what turns into a false alarm.
                Err(_) => AttachState::Attaching,
            };
            let reason = match state {
                AttachState::NotAttached => not_attached_reason(),
                _ => String::new(),
            };
            Attachment { state, reason }
        }
    }
}

/// The game is running but the plugin never began, or stopped, publishing its handshake.
fn not_attached_reason() -> String {
    let game = crate::game::active().display;
    // As a plugin there is nothing to stop and start: the game loads it as it opens, so a
    // game that was already open when the plugin went in is the whole explanation.
    if plugin_mode().is_some() {
        return format!(
            "FrostMod is installed as a {game} plugin but isn't in this session — no in-game \
             pill, no live reloads, no model swaps. The game loads it as it starts, so close \
             {game} and start it again."
        );
    }
    format!(
        "{game} is running, but its Game Integration plugin is not connected. Restart the \
         game so it can load the plugin; if this continues, repair Game Integration in Settings."
    )
}

#[cfg(test)]
mod tests {

    /// The allow-list is only handed to a FrostMod that reads it; an older one would ignore it
    /// and show everything, which is why the file-moving mode stays for it.
    #[test]
    fn the_race_filter_needs_v0_40_0() {
        assert!(race_filter_supported(Some("v0.40.0")));
        assert!(!race_filter_supported(Some("v0.39.4")));
        assert!(!race_filter_supported(None));
    }

    /// `refresh_gear` goes only to v0.39.3 and later; an older FrostMod gets the full reload.
    #[test]
    fn gear_refresh_waits_for_v0_39_3() {
        assert!(gear_refresh_supported(Some("v0.39.3")));
        assert!(gear_refresh_supported(Some("v0.40.0")));
        assert!(!gear_refresh_supported(Some("v0.39.2")));
        assert!(!gear_refresh_supported(None));
    }

    #[test]
    fn rider_looks_wait_for_v0_53_0() {
        assert!(rider_looks_supported(Some("v0.53.0")));
        assert!(rider_looks_supported(Some("v0.54.1")));
        assert!(!rider_looks_supported(Some("v0.52.9")));
        assert!(!rider_looks_supported(None));
    }

    /// Only a FrostMod that handles `refresh_paints` is sent it: an older one drops it
    /// silently, which would read as a refresh that happened.
    #[test]
    fn paint_refresh_waits_for_a_frostmod_that_has_it() {
        assert!(paint_refresh_supported(Some("v0.39.0")));
        assert!(paint_refresh_supported(Some("v0.40.1")));
        assert!(!paint_refresh_supported(Some("v0.38.0")));
        assert!(!paint_refresh_supported(None));
    }

    /// A kind goes out as its verb only to a FrostMod that has it; otherwise the full reload.
    #[test]
    fn reload_kind_falls_back_to_the_full_reload() {
        assert_eq!(reload_kind_verb(ReloadKind::Paints, Some("v0.49.7")), Some("refresh_paints"));
        assert_eq!(reload_kind_verb(ReloadKind::Gear, Some("v0.49.7")), Some("refresh_gear"));
        assert_eq!(reload_kind_verb(ReloadKind::Full, Some("v0.49.7")), None);
        assert_eq!(reload_kind_verb(ReloadKind::Gear, Some("v0.39.2")), None);
        assert_eq!(reload_kind_verb(ReloadKind::Paints, Some("v0.38.0")), None);
        assert_eq!(reload_kind_verb(ReloadKind::Paints, None), None);
        assert_eq!(reload_kind_verb(ReloadKind::Tracks, Some("v0.49.8")), Some("refresh_tracks"));
        assert_eq!(reload_kind_verb(ReloadKind::Bikes, Some("v0.50.0")), Some("refresh_bikes"));
        assert_eq!(reload_kind_verb(ReloadKind::Bikes, Some("v0.49.7")), None);
        assert_eq!(reload_kind_verb(ReloadKind::Tracks, None), None);
    }

    #[test]
    fn server_hold_excludes_only_paints() {
        assert!(held_kind(ReloadKind::Full, true));
        assert!(held_kind(ReloadKind::Gear, true));
        assert!(held_kind(ReloadKind::Tracks, true));
        assert!(held_kind(ReloadKind::Bikes, true));
        assert!(!held_kind(ReloadKind::Paints, true));
        assert!(!held_kind(ReloadKind::Full, false));
    }

    use super::*;

    /// A FrostMod the app didn't install (Game Integration off) still creates the reload
    /// event; it must not get the reload. Sean's game closed on 2026-12-02 when a stale
    /// 0.52.2 in the plugins folder took one after a track install.
    #[cfg(windows)]
    #[test]
    fn reload_skips_a_frostmod_the_app_did_not_install() {
        extern "system" {
            fn CreateEventA(attrs: *mut c_void, manual_reset: i32, initial: i32, name: *const u8) -> ffi::Handle;
            fn WaitForSingleObject(handle: ffi::Handle, ms: u32) -> u32;
        }
        use std::os::raw::c_void;
        set_plugin_mode(None);
        // SAFETY: valid NUL-terminated name; the handle is closed below.
        let event = unsafe { CreateEventA(std::ptr::null_mut(), 0, 0, RELOAD_EVENT_NAME.as_ptr()) };
        assert!(!event.is_null());

        let outcome = signal_reload_now();
        let signalled = unsafe { WaitForSingleObject(event, 0) } == 0;
        unsafe { ffi::CloseHandle(event) };

        assert!(matches!(outcome, ReloadOutcome::NotRunning));
        assert!(!signalled, "the reload event was set for an unmanaged FrostMod");
    }

    #[test]
    fn swap_command_json_shape_and_escaping() {
        assert_eq!(
            command_json_at("swap_bike", "MX2OEM_2023_KTM_250_SX-F", 1_723_600_000_000),
            r#"{"at":"1723600000000","bikeId":"MX2OEM_2023_KTM_250_SX-F","verb":"swap_bike"}"#
        );
        // Ids are arbitrary folder names — ensure quotes/backslashes are escaped.
        // frostmod.cpp's JsonStringField unescapes \" and \\ to match.
        assert_eq!(
            command_json_at("swap_bike", r#"a"b\c"#, 1),
            r#"{"at":"1","bikeId":"a\"b\\c","verb":"swap_bike"}"#
        );
    }

    /// What the stamp is for: on Linux the file is the signal, and FrostMod tells a new
    /// command from an old one by comparing bytes. Two presses of the same button have to
    /// come out as two different documents or the second one never happens.
    #[test]
    fn the_same_command_twice_is_two_different_documents() {
        assert_ne!(
            command_json_at("reload_mods", "", 1_723_600_000_000),
            command_json_at("reload_mods", "", 1_723_600_000_001),
        );
    }

    /// The floor exists because an older FrostMod fails *silently* off Windows: it takes
    /// the write, never polls, and every button in the app looks like it worked.
    #[test]
    fn only_a_frostmod_that_polls_is_driven_from_outside_the_prefix() {
        assert!(reads_command_files(Some("v0.13.0")));
        assert!(reads_command_files(Some("v0.13.1")));
        assert!(reads_command_files(Some("v1.0.0")));
        assert!(!reads_command_files(Some("v0.12.1")));
        // The numeric-not-lexical trap again: "v0.9.11" sorts above "v0.13.0" as a string.
        assert!(!reads_command_files(Some("v0.9.11")));
        assert!(!reads_command_files(None));
        assert!(!reads_command_files(Some("nightly")));
    }

    #[test]
    fn aussiemode_needs_0_52_0() {
        assert!(aussiemode_supported(Some("v0.52.0")));
        assert!(aussiemode_supported(Some("v0.53.1")));
        assert!(!aussiemode_supported(Some("v0.51.0")));
        assert!(!aussiemode_supported(None));
    }

    #[test]
    fn nantrap_needs_0_49_10() {
        assert!(nantrap_supported(Some("v0.49.10")));
        assert!(nantrap_supported(Some("v0.50.0")));
        assert!(!nantrap_supported(Some("v0.49.9")));
        assert!(!nantrap_supported(Some("v0.9.99")));
        assert!(!nantrap_supported(None));
    }

    #[test]
    fn texcompress_needs_0_49_9() {
        assert!(texcompress_supported(Some("v0.49.9")));
        assert!(texcompress_supported(Some("v0.50.0")));
        assert!(!texcompress_supported(Some("v0.49.8")));
        assert!(!texcompress_supported(Some("v0.9.99")));
        assert!(!texcompress_supported(None));
    }

    #[test]
    fn the_release_that_replays_unsafely_is_withheld_from() {
        // v0.9.9 has the verb and crashes the game with it — the floor is above it.
        assert!(!model_refresh_is_safe(Some("v0.9.9")));
        assert!(!model_refresh_is_safe(Some("v0.9.8")));
        assert!(!model_refresh_is_safe(Some("v0.8.12")));
        assert!(model_refresh_is_safe(Some("v0.9.11")));
        assert!(model_refresh_is_safe(Some("0.9.11"))); // tags carry the v, but be lenient
    }

    #[test]
    fn the_0_9_10_that_still_replays_is_withheld_from() {
        // A v0.9.10-rc1 was published from a branch that never removed the replay, which
        // is why the floor is 0.9.11 and not 0.9.10. Sending to it crashes the game, so
        // this is the case the floor exists to exclude — not a version-parsing nicety.
        assert!(!model_refresh_is_safe(Some("v0.9.10-rc1")));
        assert!(!model_refresh_is_safe(Some("v0.9.10")));
    }

    #[test]
    fn versions_compare_by_number_not_by_string() {
        // The trap: "v0.9.11" < "v0.9.9" lexically, and "v0.10.0" < "v0.9.9" too.
        assert!(model_refresh_is_safe(Some("v0.9.11")));
        assert!(model_refresh_is_safe(Some("v0.10.0")));
        assert!(model_refresh_is_safe(Some("v1.0.0")));
    }

    #[test]
    fn a_prerelease_of_the_minimum_counts_as_the_minimum() {
        // Our own release flow tags pre-releases with a `-` suffix (see release.yml),
        // and such a build carries the fix.
        assert!(model_refresh_is_safe(Some("v0.9.11-rc1")));
        assert!(!model_refresh_is_safe(Some("v0.9.9-rc1")));
    }

    #[test]
    fn a_version_we_cannot_read_is_withheld_from() {
        // Inverted deliberately: the old rule assumed support, because the cost of
        // guessing wrong was a needless "update FrostMod". It is now a crash.
        assert!(!model_refresh_is_safe(None)); // no version.txt at all
        assert!(!model_refresh_is_safe(Some("")));
        assert!(!model_refresh_is_safe(Some("nightly")));
        assert!(!model_refresh_is_safe(Some("v-broken-")));
    }

    /// The browser reset is withheld from anything that predates the verb, because an older
    /// FrostMod drops it silently and the button would claim to have done something.
    #[test]
    fn browser_reset_needs_a_frostmod_that_knows_the_verb() {
        assert!(server_browser_reset_supported(Some("v0.34.0")));
        assert!(server_browser_reset_supported(Some("v0.35.1")));
        assert!(server_browser_reset_supported(Some("v1.0.0")));
        assert!(!server_browser_reset_supported(Some("v0.33.0")));
        assert!(!server_browser_reset_supported(Some("v0.9.11")));
        // Unreadable is unsupported, same as every other gate here.
        assert!(!server_browser_reset_supported(None));
        assert!(!server_browser_reset_supported(Some("nightly")));
    }

    /// The verb carries no bike, so the field has to be there and empty — FrostMod reads it
    /// unconditionally and a missing key would read as garbage.
    #[test]
    fn browser_reset_command_carries_an_empty_bike() {
        assert_eq!(
            command_json_at("reset_server_browser", "", 7),
            r#"{"at":"7","bikeId":"","verb":"reset_server_browser"}"#
        );
    }

    /// Every FrostMod ever released was built for MX Bikes, so the GP floor must not
    /// touch it — including builds too old to have heard of GP Bikes, and unreadable ones.
    #[test]
    fn mx_bikes_accepts_every_build() {
        for tag in [Some("v0.9.9"), Some("v0.10.0"), Some("v0.11.0"), Some("nightly"), None] {
            assert!(
                supported_for_game(crate::game::Game::Mxb, tag),
                "MX Bikes should accept {tag:?}"
            );
        }
    }

    /// The case this floor exists for: v0.10.0 is the first build that attaches to GP
    /// Bikes, and its reload runs MX Bikes' offsets there. "Knows about GP Bikes" and
    /// "is safe on GP Bikes" are different versions, and this is the gap between them.
    #[test]
    fn gp_bikes_rejects_the_build_that_crashes_it() {
        assert!(!supported_for_game(crate::game::Game::Gpb, Some("v0.10.0")));
        assert!(!supported_for_game(crate::game::Game::Gpb, Some("v0.10.0-rc1")));
        assert!(!supported_for_game(crate::game::Game::Gpb, Some("v0.9.11")));
        assert!(supported_for_game(crate::game::Game::Gpb, Some("v0.11.0")));
        assert!(supported_for_game(crate::game::Game::Gpb, Some("v0.11.0-rc1")));
        assert!(supported_for_game(crate::game::Game::Gpb, Some("v1.0.0")));
    }

    /// Same numeric-not-lexical trap the model-refresh floor documents: "v0.11.0" sorts
    /// below "v0.9.11" as a string, and a GP floor is exactly where that would bite.
    #[test]
    fn the_gp_floor_compares_numerically() {
        assert!(supported_for_game(crate::game::Game::Gpb, Some("v0.11.0")));
        assert!(!supported_for_game(crate::game::Game::Gpb, Some("v0.9.99")));
    }

    /// An unreadable tag is a build we can't vouch for, and the cost of guessing wrong
    /// here is the game going down — so GP Bikes withholds, as the model refresh does.
    #[test]
    fn gp_bikes_withholds_from_a_version_it_cannot_read() {
        assert!(!supported_for_game(crate::game::Game::Gpb, None));
        assert!(!supported_for_game(crate::game::Game::Gpb, Some("")));
        assert!(!supported_for_game(crate::game::Game::Gpb, Some("nightly")));
    }

    #[test]
    fn short_tags_fill_the_missing_parts_with_zero() {
        assert!(model_refresh_is_safe(Some("v1")));
        assert!(!model_refresh_is_safe(Some("v0.9")));
    }

    #[test]
    fn refresh_command_json_uses_the_verb_frostmod_dispatches_on() {
        // The verb string is the contract with HandleFrostModCommand in frostmod.cpp.
        assert_eq!(
            command_json_at("refresh_bike_model", "MX1OEM_1996_Honda_CR250", 7),
            r#"{"at":"7","bikeId":"MX1OEM_1996_Honda_CR250","verb":"refresh_bike_model"}"#
        );
    }

    /// The Reload button's verb on Linux, where there is no event to send instead. Same
    /// contract file, same dispatcher — `reload_mods` in frostmod.cpp.
    #[test]
    fn reload_has_a_verb_of_its_own_for_a_platform_with_no_event() {
        assert_eq!(
            command_json_at("reload_mods", "", 7),
            r#"{"at":"7","bikeId":"","verb":"reload_mods"}"#
        );
    }

    /// v0.41.0 is the first build that reads `frostmod.dir` and publishes the server in its
    /// main block; anything older, or a tag we can't read, keeps the injector.
    #[test]
    fn plugin_only_starts_at_v0_41_0() {
        assert!(plugin_only(Some("v0.41.0")));
        assert!(plugin_only(Some("v0.41.1")));
        assert!(plugin_only(Some("v1.0.0")));
        assert!(plugin_only(Some("0.41.0")));
        assert!(!plugin_only(Some("v0.40.4")));
        // Numeric, not lexical: "v0.5.0" sorts above "v0.41.0" as a string.
        assert!(!plugin_only(Some("v0.5.0")));
        assert!(!plugin_only(Some("nightly")));
        assert!(!plugin_only(None));
    }

    /// A plugin has no process of its own: it is running exactly when the game is, with the
    /// plugin in its `plugins` folder to load.
    #[test]
    fn a_plugin_runs_when_the_game_does_and_the_plugin_is_there() {
        assert!(plugin_running(true, true));
        assert!(!plugin_running(true, false), "the game is up without it");
        assert!(!plugin_running(false, true), "installed, but nothing has loaded it");
        assert!(!plugin_running(false, false));
    }

    /// The game can appear before its plugin has published the first handshake. Warning in
    /// that normal startup window would flash Off on every launch.
    #[test]
    fn a_game_that_just_started_is_given_time_for_the_plugin() {
        let start = std::time::Instant::now();
        let mut first_seen = None;
        assert_eq!(waiting_verdict(&mut first_seen, start), AttachState::Attaching);
        assert_eq!(
            waiting_verdict(&mut first_seen, start + ATTACH_GRACE - std::time::Duration::from_secs(1)),
            AttachState::Attaching,
            "still inside the grace period",
        );
    }

    /// Past the grace period it is no longer "any moment now", and saying so is the whole
    /// point — this is the state the player is currently left to work out for themselves.
    #[test]
    fn a_game_whose_plugin_never_connected_is_reported() {
        let start = std::time::Instant::now();
        let mut first_seen = None;
        waiting_verdict(&mut first_seen, start);
        assert_eq!(
            waiting_verdict(&mut first_seen, start + ATTACH_GRACE),
            AttachState::NotAttached,
        );
    }

    /// The clock starts when we first see the game without FrostMod, not when we're asked.
    /// Without this a slow poll could hand out a fresh grace period every time.
    #[test]
    fn the_grace_period_runs_from_the_first_sighting() {
        let start = std::time::Instant::now();
        let mut first_seen = Some(start);
        assert_eq!(
            waiting_verdict(&mut first_seen, start + ATTACH_GRACE),
            AttachState::NotAttached,
        );
        assert_eq!(first_seen, Some(start), "the first sighting is not moved by a later look");
    }
}
