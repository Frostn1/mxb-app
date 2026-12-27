use crate::game::{Game, GameProfile};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use tauri::AppHandle;

/// Where one title's content lives. The active game's copy is mirrored into
/// [`AppConfig`]'s own `mods_path` / `game_path` / `profiles_path`; this is how the
/// *other* titles' folders are remembered across a switch.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct GamePaths {
    pub mods_path: String,
    pub game_path: String,
    pub profiles_path: String,
    pub reshade_path: String,
}

/// A dedicated server the player administers, as stored in the app config.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct ServerRef {
    /// Stable handle for the UI; the agent never sees it.
    pub id: String,
    /// Display label, free text.
    pub name: String,
    /// Base URL of the agent, e.g. `http://203.0.113.10:8787`.
    pub url: String,
    /// Bearer token from the host's `agent.json`.
    pub token: String,
    /// The control plane's id for this server once it has been put in the public list.
    /// Empty until published — and it has to be persisted, because it is the only handle
    /// that can take the row back out again after a restart.
    #[serde(default)]
    pub registry_id: String,
}

/// A server the player saved by address in the Online tab.
///
/// Only what the player typed: the address (normalised, the same form Join takes) and the name
/// they gave it. Everything a server says about itself — riders, track, ping — is asked of it
/// live, so none of that is kept here to go stale. The list's order is the order shown.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct SavedServer {
    /// `host:port`, as `gameproc::parse_server_address` normalised it.
    pub address: String,
    /// The player's label. Blank means "use whatever the server calls itself".
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AppConfig {
    /// Where Frost's Studio is, when the app cannot work it out — a Linux AppImage, or an
    /// install somewhere unusual. Blank is the normal case, and not per-game: the studio is
    /// one install whichever title you are working on.
    #[serde(default)]
    pub studio_path: String,
    /// The title the app is currently driving. Absent in every config written before
    /// multi-game support, which deserializes to [`Game::Mxb`] — the title those
    /// installs are for.
    pub active_game: Game,
    /// Saved folders per title, keyed by [`Game::id`]. The active game's entry is kept
    /// in sync with the flat fields below on every save.
    ///
    /// The flat fields stay the source of truth for the *active* game rather than being
    /// replaced by this map: roughly fifty call sites read `cfg.mods_path` directly, and
    /// a config that keeps meaning what it always meant is also one an older build can
    /// still read.
    pub games: BTreeMap<String, GamePaths>,
    /// Where the active game's content lives. Two shapes are legal and
    /// [`crate::library::mods_root`] is the one place that tells them apart: the game's
    /// *user* folder (`Documents\PiBoSo\MX Bikes`, holding `mods/` and `profiles/`), or
    /// the mods tree itself (`C:\mods`) for a player who relocated it with
    /// `mxbikes.ini`'s `[mods] folder`.
    ///
    /// Never join `mods` onto this by hand — go through
    /// [`crate::library::mods_subdir`] / [`crate::library::mods_root`], or a relocated
    /// tree resolves to `C:\mods\mods`.
    pub mods_path: String,
    /// Active game's install dir (its executable + core archives); distinct from
    /// `mods_path`.
    pub game_path: String,
    /// Override for the PiBoSo `profiles` folder. Empty (the normal case) means it's
    /// resolved from `mods_path` — see [`AppConfig::profiles_dir`]. Set it when the
    /// resolver can't find the folder, e.g. profiles on a drive we don't probe.
    pub profiles_path: String,
    /// Override for the folder ReShade is installed in. Empty (the normal case) means the
    /// game's install dir — see [`AppConfig::reshade_dir`]. Set it when detection lands on
    /// the wrong folder, or when the install dir isn't configured at all and the player
    /// only wants to point at ReShade. Deliberately not `game_path`: that one also drives
    /// `rider.pkz` lookup, the game log folder and launching, none of which a pick made
    /// from the ReShade card should move.
    pub reshade_path: String,
    /// macOS: the Wine binary that starts the game. Empty (the normal case) means it's
    /// auto-detected — see [`crate::winehost::resolve`]. Machine-wide rather than
    /// per-game: one Mac has one set of wrappers installed. Ignored on Windows and Linux.
    pub wine_runner: String,
    /// Hide to the tray on window close and keep running.
    pub run_in_background: bool,
    /// Start MXB App automatically on login. Off until the player asks for it: it is a mod
    /// manager, not something that needs to be running before the game is.
    pub launch_at_startup: bool,
    /// Which [`AUTOSTART_BINDING_REV`] the login item was last written for.
    pub autostart_binding_rev: u32,
    /// Which [`LAUNCH_AT_STARTUP_REV`] this config has been through — the one-shot that
    /// turns the setting off once, described on [`LAUNCH_AT_STARTUP_REV`].
    #[serde(default)]
    pub launch_at_startup_rev: u32,
    /// Launch FrostMod automatically when the app opens.
    pub auto_run_frostmod: bool,
    /// When a queued turn comes and the game is already open, close it and launch into the
    /// server. Off by default: it ends whatever the rider is doing in the game.
    pub queue_restart_game: bool,
    /// Tell accepted friends which server this rider is on. On by default for anyone with an
    /// account; off sends nothing and clears what was sent.
    pub friends_presence: bool,
    /// The "ReShade can crash busy servers" bar was closed. Per install, until the person
    /// asks to see it again from Settings -> ReShade.
    pub reshade_warning_dismissed: bool,
    /// Extra command-line flags for `frostmod.exe`, exactly as they would be typed. Empty
    /// for everyone who hasn't been asked for one: these are FrostMod's diagnostics, and
    /// they carry their own warnings (`--force-overjump-off` is offline-only). Appended
    /// after the flags we always send, so a flag typed here wins a repeat.
    pub frostmod_args: String,
    /// Re-run the game's profile loader in place after applying a preset (Windows-only).
    pub instant_refresh: bool,
    /// Watch `<mods_path>/mods` and signal FrostMod to reload when tracks/bikes are
    /// added outside the app (e.g. a manual download dropped into the folder).
    pub watch_mods_reload: bool,
    /// Race mode: on a join the app launches, set aside every track and bike the server
    /// can't use before the game starts, and put them back when the session ends. Off by
    /// default — it moves files in the player's mods folder, which nobody should find out
    /// about by accident. See `racemode` in the manager.
    pub race_mode: bool,
    /// Offer beta builds through the in-app updater, not only full releases.
    pub beta_updates: bool,
    /// Install updates on their own: at launch, or once the app has sat unused. Never while
    /// the game runs. Off by default; the old `autoUpdates` key is intentionally ignored so
    /// upgrading does not turn unattended installs back on.
    pub auto_install_updates: bool,
    /// Inject `mxbsecure.dll` into the running game so locked content can be opened.
    ///
    /// **Off by default, deliberately.** This reaches into a process the app usually did not
    /// create, and the DLL has never been proven on a real Windows run — a build that armed it
    /// for everyone with locked content had the game dying on access violations 17–31s in, and
    /// the only way out was quitting the app from the tray, because nothing else the app does
    /// touches a Steam-started game. It stays opt-in until that run happens.
    #[serde(default)]
    pub secure_content_inject: bool,
    /// The player has completed folder setup at least once.
    ///
    /// Separate from this file existing: the startup gate claims an anonymous device token
    /// before setup and persists it here. Treating that token-only file as completed setup
    /// skips the game and Steam steps on a genuinely new install.
    pub setup_complete: bool,
    /// The intro slideshow has been dismissed. Kept here rather than in the webview's
    /// `localStorage` so it survives that storage being cleared (WebView2 resets it on
    /// an app-data wipe, and an OS shutdown can kill the tray-resident process before
    /// it flushes) — losing it made the app re-run its first-run flow on every launch.
    pub welcome_seen: bool,
    /// The first-run guided tour has been finished or skipped. Persisted alongside
    /// `welcome_seen`, for the same reason.
    pub tour_done: bool,
    /// The first-run checklist has been finished or skipped. It only ever shows itself
    /// to an install with no bikes in the mods tree, so an existing player sets this on
    /// the first launch after updating without ever seeing it.
    pub get_started_done: bool,
    /// The rider said not to suggest MXBMRP3 again. Here, not in `localStorage`, for the same
    /// reason as `welcome_seen`: a suggestion that came back after every WebView2 wipe would be
    /// nagging. Settings still shows whether it is installed, and can turn the suggestion back on.
    pub mxbmrp3_dismissed: bool,
    /// Register the global hotkey that summons the in-game overlay.
    pub overlay_enabled: bool,
    /// The combo that toggles the overlay, in Tauri accelerator syntax
    /// (`"CommandOrControl+Shift+X"`). Blank falls back to [`DEFAULT_OVERLAY_HOTKEY`].
    pub overlay_hotkey: String,
    /// MXB Coach's own overlay combo. Coach and MXB App used to share `overlay_hotkey`, so
    /// changing it in one changed it in the other; each app now has its own. `None` is a
    /// config from before the split: [`migrate`] copies `overlay_hotkey` in, so nobody loses
    /// the combo they had. Blank means the default, as for `overlay_hotkey`.
    #[serde(default = "unmigrated_coach_hotkey")]
    pub coach_overlay_hotkey: Option<String>,
    /// Which tyre pack the 3D previews put a bike on. **Blank means "the one the bike's own
    /// `gfx.cfg` names"**, which is what the game itself would fit.
    ///
    /// A bike names exactly one pack, so seeing it on another is only possible by
    /// substituting the name we look up — nothing on disk is touched. Remembered rather than
    /// asked each time: it's a way you like looking at bikes, not a per-bike decision.
    pub preview_tyres: String,
    /// Voice chat is off until the player turns it on. A feature that opens a microphone
    /// is not something anyone should discover by accident.
    pub voice_enabled: bool,
    /// Which paint-sync default this config has been through.
    ///
    /// v0.12.4 shipped paint sync on, and any config it saved carries
    /// `paintSyncEnabled: true` written out explicitly — so simply changing the default
    /// would not reach a single person who already has it. This is the one-shot: below
    /// [`PAINT_SYNC_REV`], the setting is forced off once and the counter is caught up.
    /// Anyone who then turns it back on keeps it, because the counter no longer moves.
    #[serde(default)]
    pub paint_sync_rev: u32,
    /// Paint sync, off until the player turns it on.
    ///
    /// It shipped on by default and was turned off again the same day: keeping a running
    /// session in step means reaching into the game — re-reading the mods folder, re-running
    /// its customization loader — and that was freezing MX Bikes. Neither of those is a
    /// thing to do to someone's race uninvited, however good the feature is when it works.
    ///
    /// The cost of off is real and understood: sync only pays off when the riders beside you
    /// have it on too, so a default of off is a slower start. That is the right trade until
    /// the freeze is understood on Windows — see `tasks/`.
    pub paint_sync_enabled: bool,
    /// Share model-swap identities through PaintSync. Separate and off by default because
    /// FrostMod also needs `modelsync=1` before it will use them.
    pub paint_sync_models: bool,
    /// Show the mxbsecure content-locking tab. Off by default and behind this flag because
    /// it is experimental and only does anything in a full build (the packer is the
    /// gitignored `mxbsecure` sidecar) — see [`crate::content_secure_available`].
    pub mxbsecure_enabled: bool,
    /// Microphone to listen to. **Blank means "follow the system default"** — storing the
    /// resolved name instead would pin the player to whichever headset was plugged in the
    /// day they set it, and stop tracking the default they later change in Windows.
    pub voice_input_device: String,
    /// Where other riders come out. Blank means the system default, as above. Separate
    /// from game audio on purpose: voice on the headset with the game on speakers is a
    /// setup people actually run.
    pub voice_output_device: String,
    /// Mic-key combo, Tauri accelerator syntax. Blank falls back to
    /// [`DEFAULT_PTT_HOTKEY`].
    pub voice_ptt_hotkey: String,
    /// Latch the mic instead of holding it: press once to open, again to close.
    ///
    /// Off by default, and deliberately so. Push-to-talk cannot leave a microphone open
    /// by accident; toggle can, and a rider who forgets is broadcasting their room to the
    /// grid. It is offered because holding a key through a rough section is genuinely
    /// awkward, but the safe mode is the one you get without choosing.
    pub voice_toggle_to_talk: bool,
    /// Microphone gain, 1.0 = untouched. Clamped when applied.
    pub voice_input_gain: f32,
    /// Playback volume for other riders, 0..1.
    pub voice_output_volume: f32,
    /// Hear each rider from where they actually are on the track, rather than everyone flat
    /// and equally loud. On by default: it is the reason to use this over a Discord call,
    /// and it degrades to flat on its own when the game isn't reporting positions.
    ///
    /// A config written before this existed has no such key, and the container's `default`
    /// gives it `true` — an upgrade turns proximity on rather than leaving it off silently.
    pub voice_proximity: bool,
    /// The app version whose release showcase has already been shown. Blank means the
    /// install predates the showcase — an upgrade, so the newest showcase is due.
    /// A *fresh* install is stamped with the running version at setup (see
    /// `create_config`), because nothing in a version you just installed is new to you.
    pub seen_version: String,
    /// Dedicated servers this player administers, each with its agent address and bearer
    /// token. Stored here in clear, like the rest of the config — worth knowing before
    /// adding a server whose token protects anything beyond the game process it runs.
    pub servers: Vec<ServerRef>,
    /// Servers the player saved by `ip:port` in the Online tab, in the order they arranged
    /// them. Not the admin list above: these are servers to join, not ones they run.
    pub saved_servers: Vec<SavedServer>,
    /// Bearer token for this player's control-plane account, from enrolling with an invite
    /// code. Empty until they enroll.
    pub cp_token: String,
    /// Folder holding PiBoSo's track editing tools — `terrained.exe` and `tracked.exe`.
    /// They are a separate download from the game and not ours to ship, so this is empty
    /// until someone points at them, and the compile step is simply not offered until then.
    pub track_tools_path: String,
    /// The `blender.exe` the bike builder runs, when the rider picked one by hand. Empty
    /// means "find it": Studio looks in the usual places each time (`blender::candidates`).
    pub blender_path: String,
    /// The in-game rider name this account enrolled with. Kept so the UI can show which
    /// identity the paints are published under.
    pub cp_rider_name: String,
    /// This player's MX Bikes GUID, once claimed. The stable identity the roster keys on —
    /// rider names are free text and change between sessions.
    pub cp_guid: String,
    /// What paint sync last did, so the UI can say so instead of the player having to guess
    /// from an empty grid. Written by the background tasks; never edited by hand.
    pub sync: SyncState,
    /// Send anonymous usage counts — see [`crate::usage`].
    ///
    /// On by default, and off with one switch in Settings. What it sends is a random id,
    /// a version, an OS and a set of counters; what it cannot send is anything about who
    /// or where you are. Without it there is no way to tell a feature nobody uses from
    /// one nobody has mentioned.
    pub analytics_enabled: bool,
    /// Send crash reports and the running game's module diagnostics. This is a separate,
    /// explicit choice from anonymous usage counters and is off by default.
    pub send_diagnostics: bool,
    /// This install's id for those counts: a random UUID, minted on first run and tied to
    /// nothing else. Blank until then, and blank forever if the setting is off.
    ///
    /// Deliberately not the account id or the GUID — an anonymous count that could be
    /// joined back to a person is not one.
    pub install_id: String,
    /// Show the occasional survey prompt — see [`crate::survey`].
    ///
    /// On by default, and off with its own switch in Settings, separate from the counters
    /// above because they are different bargains: one is a number nobody notices, the other
    /// interrupts you to ask something. Turning the counters off turns this off too, and that
    /// direction is deliberate — an answer carries the same install id, so consenting to be
    /// asked cannot be a way around having said no to being counted.
    pub survey_enabled: bool,
    /// What the prompt has already asked, and when. Never edited by hand.
    pub survey: SurveyState,
    /// The "support the developer" card's schedule, per app (`manager`, `studio`) — see
    /// [`crate::support`]. Per app because this file is shared, and turning the card off in
    /// one app says nothing about the other.
    pub support: BTreeMap<String, SupportState>,
    /// Whether the signed-in account carries the Supporter badge and owns the Style Pack, as last
    /// read — see [`crate::supporter`]. Cached so themes and the badge work offline.
    pub supporter: SupporterCache,
    /// Live share codes this machine publishes, and the key that lets it update each one.
    ///
    /// The key is why this is stored at all: publishing a live share needs no account, so
    /// the only thing that distinguishes the author of a code from anyone else holding it
    /// is this row. Losing it means the code can still be shared and never updated again —
    /// which is what `liveshare::owner_code` exists to prevent.
    pub published_shares: Vec<PublishedShare>,
    /// Live share codes this machine follows.
    pub live_subscriptions: Vec<LiveSubscription>,
    /// What Frost's Studio's replay recorder is set to do — see [`crate::replay::Recording`].
    ///
    /// In the shared config rather than a studio-only file because both apps write this one
    /// file, and a second one they could disagree about is not worth the tidiness.
    #[serde(default)]
    pub replay: crate::replay::Recording,
    /// An MXB Ranked GUID typed by hand, for the players whose GUID we cannot derive.
    ///
    /// A Steam copy's GUID is `FF` + the SteamID64, which [`crate::ranked`] works out with no
    /// setup at all. A copy bought direct from PiBoSo has a stand-alone GUID instead, known
    /// only to the site — so it is typed once and kept here. Also how you point the tab at
    /// somebody else.
    pub ranked_guid: String,
}

/// A code this machine minted, and what it last pushed to it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PublishedShare {
    /// The public code, prefix and all (`MXBL1-K7QP4M2X`).
    pub code: String,
    /// The secret half. Never rendered, never logged, never put in a share.
    pub update_key: String,
    pub name: String,
    pub version: u32,
    /// The mods-relative paths this code carries, so "publish an update" can repack exactly
    /// what was shared last time without asking the player to pick them again.
    pub rels: Vec<String>,
    /// Unix milliseconds of the last successful publish. `0` means never.
    pub published_at: u64,
}

/// A code this machine pastes into and follows.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct LiveSubscription {
    pub code: String,
    pub name: String,
    /// The version actually installed here — not the newest one the server holds. The gap
    /// between the two is the whole UI: "v3 installed, v4 available".
    pub version: u32,
    /// Newest version seen on the server, from the last check. Equal to `version` when
    /// there is nothing to do.
    pub latest: u32,
    /// Unix milliseconds. `0` means never checked.
    pub checked_at: u64,
    /// Bytes the newest version weighs, from the last check. What an update will cost to
    /// pull, which is worth showing before it starts rather than after.
    pub size: u64,
    /// Unix *seconds*, as the server keeps it — when the author last published, not when
    /// this machine last looked. "updated 2h ago" is about them, not us.
    pub published_at: u64,
    /// Install a new version as soon as a check finds one, rather than waiting to be asked.
    pub auto: bool,
    /// The last publish came from an account with the supporter pack, for a small badge.
    pub supporter: bool,
}

/// The record of the last publish and the last pull.
///
/// Persisted rather than held in memory because the question it answers — "is my look
/// actually out there?" — is asked on a cold start, before anything has run.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SyncState {
    /// Digest of the look last sent up. An identical look is never re-sent, which is what
    /// lets every path that might have changed one publish without checking first.
    pub published_digest: String,
    /// Unix milliseconds. `0` means never.
    pub published_at: u64,
    pub published_bikes: usize,
    pub published_paints: usize,
    /// Unix milliseconds of the last successful pull. `0` means never.
    pub pulled_at: u64,
    pub pulled_riders: usize,
    /// Paints another rider published that would have landed on a file this machine already
    /// had. Kept back rather than overwritten — see `paintsync::pull`.
    pub kept_yours: usize,
    /// Destinations two riders disagreed about, so neither was installed.
    pub conflicted: usize,
}

/// What the survey prompt has already done on this machine — see [`crate::survey`].
///
/// Persisted rather than held in memory for the same reason `welcome_seen` is: the app lives
/// in the tray and is restarted often, and a schedule that reset on every launch would ask
/// somebody the same question every morning. Written by the survey module; never edited by
/// hand, and safe to delete — a missing block means "never asked", which is the truth for
/// every install that predates this.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SurveyState {
    /// Unix milliseconds this machine first ran an app that could ask. `0` until the first
    /// run, and what the settling-in period is measured from: somebody who installed the app
    /// twenty minutes ago has no opinion of it worth collecting.
    pub first_run: u64,
    /// Unix milliseconds the prompt was last put on screen. `0` means never.
    pub last_shown: u64,
    /// Dismissals in a row, reset by any answer. Three of these is somebody saying no in the
    /// only way the prompt offers, and it is taken as an answer.
    pub dismissals: u32,
    /// Unix milliseconds before which nothing is asked at all. Set by a dismissal, by the
    /// third one, and by the settling-in period on a fresh install.
    pub quiet_until: u64,
    /// Poll id to the unix milliseconds it was last answered. What keeps a question that has
    /// been answered from being asked again, and what `againDays` is measured against.
    pub answered: BTreeMap<String, u64>,
}

/// What the support card has already done in one app — see [`crate::support`].
///
/// Safe to delete: a missing block means a fresh install that has never seen the card.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SupportState {
    /// Launches of this app, this one included.
    pub launches: u32,
    /// Launches since the card was last on screen.
    pub launches_since_shown: u32,
    /// Unix milliseconds the card was last on screen. `0` means never.
    pub last_shown: u64,
    /// Unix milliseconds before which the card stays away ("Remind me later", "Support").
    pub snooze_until: u64,
    /// "Don't show again".
    pub never: bool,
    /// Known to support the project already. The account's own answer lives in
    /// [`AppConfig::supporter`]; either one keeps the card away.
    pub supporter: bool,
}

/// The Supporter badge and the Style Pack, as the control plane last said — see
/// [`crate::supporter`].
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SupporterCache {
    /// The Supporter badge: a Buy Me a Coffee membership, or a grandfathered grant.
    pub supporter: bool,
    /// The Style Pack: themes and the accent colour, bought once. No badge.
    pub style_pack: bool,
    /// Unix milliseconds of that answer. `0` means never asked.
    pub checked_at: u64,
}

/// Toggle combo used until the player picks another one.
///
/// Ctrl+Shift+X is free in MX Bikes — its bindings are single keys and gamepad inputs —
/// and isn't claimed by Windows or by the apps that sit alongside a race: Discord,
/// Steam (Shift+Tab) and GeForce Experience (Alt+Z, Alt+F*).
/// A config file with no `coachOverlayHotkey` is from before the split, whatever `Default`
/// says for a brand-new one: serde's struct default would otherwise hide that.
fn unmigrated_coach_hotkey() -> Option<String> {
    None
}

pub const DEFAULT_OVERLAY_HOTKEY: &str = "CommandOrControl+Shift+X";

/// Bumped whenever the executable's path changes, so a login item written for the old one is
/// re-registered rather than left pointing at a file that no longer exists.
///
/// v1: the binary is `MXB App`, not `frost`.
/// v2: the product is `Frost Mod Manager`. `tauri-plugin-autostart` names the `Run` *value*
///     after `package_info().name`, so this is not a rebind but a second login item — the
///     old `MXB App` value survives, pointing into a folder the installer no longer owns.
/// v3: the product is `MXB App` again. Same story the other way round.
pub const AUTOSTART_BINDING_REV: u32 = 3;

/// Push-to-talk combo used until the player picks another one.
///
/// A modifier chord rather than a bare key, and not one MX Bikes binds: the game has
/// keyboard focus during a race, so a single letter would both open the mic and do
/// whatever that letter does in-game. Players who want a thumb button rebind it — which is
/// why this is a default and not a constant the UI hides.
pub const DEFAULT_PTT_HOTKEY: &str = "CommandOrControl+Shift+V";

/// Defaults we've shipped and then moved away from.
///
/// Ctrl+Shift+M is Discord's mute toggle. Discord registers it globally and gets there
/// first, so our `register` call fails and the overlay never opens — invisibly, since a
/// hotkey that was never bound has nothing to report at the moment it isn't pressed.
/// A config still carrying one of these was never deliberately chosen, so it moves to
/// the current default. Anything else is the player's pick and is left alone.
pub const LEGACY_OVERLAY_HOTKEYS: &[&str] = &["CommandOrControl+Shift+M"];

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            studio_path: String::new(),
            active_game: Game::default(),
            games: BTreeMap::new(),
            mods_path: String::new(),
            game_path: String::new(),
            profiles_path: String::new(),
            reshade_path: String::new(),
            wine_runner: String::new(),
            run_in_background: true,
            launch_at_startup: false,
            // Zero, not the current rev: a config without the field predates the rename and
            // its login item still names the old binary.
            autostart_binding_rev: 0,
            // The current rev, so a config created now is not immediately "migrated".
            launch_at_startup_rev: LAUNCH_AT_STARTUP_REV,
            auto_run_frostmod: true,
            queue_restart_game: false,
            friends_presence: true,
            reshade_warning_dismissed: false,
            frostmod_args: String::new(),
            instant_refresh: true,
            watch_mods_reload: true,
            race_mode: false,
            beta_updates: false,
            auto_install_updates: false,
            secure_content_inject: false,
            setup_complete: false,
            welcome_seen: false,
            tour_done: false,
            get_started_done: false,
            mxbmrp3_dismissed: false,
            overlay_enabled: true,
            overlay_hotkey: DEFAULT_OVERLAY_HOTKEY.to_string(),
            coach_overlay_hotkey: Some(DEFAULT_OVERLAY_HOTKEY.to_string()),
            preview_tyres: String::new(),
            voice_enabled: false,
            paint_sync_rev: PAINT_SYNC_REV,
            paint_sync_enabled: false,
            paint_sync_models: false,
            mxbsecure_enabled: false,
            voice_input_device: String::new(),
            voice_output_device: String::new(),
            voice_ptt_hotkey: DEFAULT_PTT_HOTKEY.to_string(),
            voice_toggle_to_talk: false,
            voice_input_gain: 1.0,
            voice_output_volume: 1.0,
            voice_proximity: true,
            seen_version: String::new(),
            servers: Vec::new(),
            saved_servers: Vec::new(),
            cp_token: String::new(),
            track_tools_path: String::new(),
            blender_path: String::new(),
            cp_rider_name: String::new(),
            cp_guid: String::new(),
            sync: SyncState::default(),
            analytics_enabled: true,
            send_diagnostics: false,
            install_id: String::new(),
            survey_enabled: true,
            survey: SurveyState::default(),
            support: BTreeMap::new(),
            supporter: SupporterCache::default(),
            published_shares: Vec::new(),
            live_subscriptions: Vec::new(),
            replay: crate::replay::Recording::default(),
            ranked_guid: String::new(),
        }
    }
}

/// Bumped to turn paint sync off for everyone once.
///
/// v1: v0.12.4 shipped it on and it froze the game.
pub const PAINT_SYNC_REV: u32 = 1;

/// Bumped to turn launch-at-startup off for everyone once.
///
/// Changing the default alone would reach nobody: it shipped on, so every config already
/// written carries `launchAtStartup: true` spelled out. Nobody picked that — it is what the
/// app chose for them — and turning it back off by hand didn't stick, which is what the
/// reports were about. So it is switched off once here, the same one-shot as
/// [`PAINT_SYNC_REV`]. Anyone who then turns it on keeps it, because the counter no longer
/// moves.
///
/// v1: it shipped on by default and shouldn't have.
pub const LAUNCH_AT_STARTUP_REV: u32 = 1;

/// Carry old configs across the addition of `setupComplete` without completing a setup that
/// is currently paused on its final consent step. Serde gives an absent bool and an explicit
/// `false` the same value, so the caller must report whether the raw JSON named the field.
fn migrate_setup_complete(cfg: &mut AppConfig, field_was_present: bool) -> bool {
    if !field_was_present
        && (!cfg.mods_path.trim().is_empty()
            || cfg.games.values().any(|paths| !paths.mods_path.trim().is_empty()))
    {
        cfg.setup_complete = true;
        return true;
    }
    false
}

/// Bring a config written by an older build up to date.
///
/// Applied on every read rather than in a one-shot upgrade step: the config is also
/// written by hand and by older builds still on disk, so "has this already been
/// migrated?" is only ever answerable from the values themselves.
///
/// Returns whether it changed anything, so the caller can write it down: a migration left
/// in memory is decided — and logged — again on every read.
pub fn migrate(cfg: &mut AppConfig) -> bool {
    let mut changed = false;
    // The one-shot described on `paint_sync_rev`. A config that never had the field is at
    // rev 0 too, and forcing an already-off setting off is a no-op, so this needs no way to
    // tell those two apart.
    if cfg.paint_sync_rev < PAINT_SYNC_REV {
        if cfg.paint_sync_enabled {
            log::info!(
                "turning paint sync off: it is off by default while the freeze is understood"
            );
        }
        cfg.paint_sync_enabled = false;
        cfg.paint_sync_rev = PAINT_SYNC_REV;
        changed = true;
    }
    // The one-shot described on `LAUNCH_AT_STARTUP_REV`. The login item itself is left to
    // the reconcile at startup, which takes the setting off a config this has already fixed.
    if cfg.launch_at_startup_rev < LAUNCH_AT_STARTUP_REV {
        if cfg.launch_at_startup {
            log::info!("turning launch-at-startup off: it is off by default until it is asked for");
        }
        cfg.launch_at_startup = false;
        cfg.launch_at_startup_rev = LAUNCH_AT_STARTUP_REV;
        changed = true;
    }
    if LEGACY_OVERLAY_HOTKEYS.contains(&cfg.overlay_hotkey.trim()) {
        log::info!(
            "moving the overlay hotkey off the retired default {} → {DEFAULT_OVERLAY_HOTKEY}",
            cfg.overlay_hotkey.trim(),
        );
        cfg.overlay_hotkey = DEFAULT_OVERLAY_HOTKEY.to_string();
        changed = true;
    }
    // The split described on `coach_overlay_hotkey`: both apps start from the one combo they
    // shared, then go their own ways.
    if cfg.coach_overlay_hotkey.is_none() {
        cfg.coach_overlay_hotkey = Some(cfg.overlay_hotkey.clone());
        changed = true;
    }
    // Pre-multi-game configs have folders but no `games` map. Seed the active game's
    // entry from them so switching away and back doesn't lose the folders someone has
    // been using — see `stash_active`, which is the same operation on the write side.
    // Not counted as a change: every `save` does it anyway, so reporting it would turn
    // each read of an old config into a write.
    cfg.stash_active();
    changed
}

impl AppConfig {
    /// The active title's constants — folder names, executable, mods taxonomy, caps.
    pub fn game(&self) -> &'static GameProfile {
        self.active_game.profile()
    }

    /// Copy the live folders into `games[active]`. Called on every save and on every
    /// read, so the map is always current no matter which build wrote the file.
    pub fn stash_active(&mut self) {
        self.games.insert(
            self.active_game.id().to_string(),
            GamePaths {
                mods_path: self.mods_path.clone(),
                game_path: self.game_path.clone(),
                profiles_path: self.profiles_path.clone(),
                reshade_path: self.reshade_path.clone(),
            },
        );
    }

    /// Make `game` the active title, swapping the live folders for that game's saved
    /// ones. The outgoing game's folders are stashed first, so switching back restores
    /// them. A game with nothing saved comes up blank and is filled in by
    /// [`finalize`] — i.e. auto-detected on first switch.
    ///
    /// Returns whether anything changed, so callers can skip the work (restarting the
    /// mods watcher, re-scanning) when the user re-picks the game they're already on.
    pub fn switch_game(&mut self, game: Game) -> bool {
        if self.active_game == game {
            return false;
        }
        self.stash_active();
        let next = self.games.get(game.id()).cloned().unwrap_or_default();
        self.active_game = game;
        self.mods_path = next.mods_path;
        self.game_path = next.game_path;
        self.profiles_path = next.profiles_path;
        self.reshade_path = next.reshade_path;
        true
    }

    /// Folder that holds the per-player PiBoSo profiles (each a subdir with a
    /// `profile.ini`).
    ///
    /// An explicit `profiles_path` always wins. Otherwise it's `<mods_path>/profiles`
    /// — the normal, combined layout — falling back to the folder beside a relocated
    /// mods tree and then to the stock `Documents\PiBoSo\MX Bikes\profiles`.
    ///
    /// The fallbacks are not exotic: `mxbikes.ini` lets a player point the *mods* folder
    /// at another drive, and the game has no equivalent redirect for profiles, so it
    /// keeps writing them to `Documents`. Anyone who uses that documented feature ends
    /// up with a split layout, and without this the app looked for profiles in a folder
    /// that never existed.
    /// The game's *install* dir — where the executable and its core archives live.
    ///
    /// Deliberately never falls back to `mods_path` the way content lookups do. The two are
    /// different places on a stock install (`Documents\PiBoSo\…` vs the Steam library), and
    /// the things that want this one — ReShade's proxy DLL, the game's own files — are only
    /// ever beside the executable. Returns an empty string when it isn't configured and Steam
    /// detection finds nothing, which callers must treat as "don't know", not as "not there".
    pub fn install_dir(&self) -> String {
        let gp = self.game_path.trim();
        if !gp.is_empty() {
            return gp.to_string();
        }
        detect_game_path(self.game()).unwrap_or_default()
    }

    /// The folder ReShade is installed in — everything in [`crate::reshade`] reads this
    /// rather than [`AppConfig::install_dir`].
    ///
    /// Normally they are the same folder: ReShade attaches by sitting next to the
    /// executable, so it can't be anywhere else and still load. The override exists for
    /// when the app's idea of the install dir is wrong or missing — Steam detection came up
    /// empty, or the player runs two copies — and it stays separate from `game_path` so
    /// pointing this at the wrong place can only ever break ReShade.
    pub fn reshade_dir(&self) -> String {
        let custom = self.reshade_path.trim();
        if !custom.is_empty() {
            return custom.to_string();
        }
        self.install_dir()
    }

    pub fn profiles_dir(&self) -> PathBuf {
        let custom = self.profiles_path.trim();
        if !custom.is_empty() {
            return PathBuf::from(custom);
        }
        // Case-tolerant join: under Proton the folder can come back as `Profiles`.
        let primary = crate::library::resolve_child(Path::new(self.mods_path.trim()), "profiles");
        let game = self.game();
        // The folder above a mods tree, when `mods_path` is one. Covers a pick of
        // `…\MX Bikes\mods` on an install the game has never run — no `profiles/` inside
        // the tree, and none to fall back to in `Documents` either, but the right folder
        // is one level up and about to be written.
        let beside = self
            .mods_tree_parent()
            .map(|p| crate::library::resolve_child(&p, "profiles"));
        resolve_profiles_dir(primary, || {
            beside
                .filter(|p| p.is_dir())
                .or_else(|| default_user_dir(game).map(|d| d.join("profiles")))
        })
    }

    /// The folder above `mods_path` when `mods_path` is the mods tree itself, else
    /// `None`. A drive root (`C:\mods` → `C:\`) is no use to anyone, so it doesn't count.
    fn mods_tree_parent(&self) -> Option<PathBuf> {
        let dir = Path::new(self.mods_path.trim());
        if crate::library::mods_root(&self.mods_path) != dir {
            return None;
        }
        dir.parent()
            .filter(|p| p.parent().is_some() && p.is_dir())
            .map(Path::to_path_buf)
    }
}

/// Pick between the profiles folder implied by `mods_path` and the stock PiBoSo one.
///
/// Only a *missing* primary hands over to the fallback — an existing folder is the
/// player's, empty or not. When neither exists we still return the primary, so the
/// path the UI reports is the one derived from the folder they picked.
///
/// `fallback` is a closure because working it out means scanning Steam libraries on
/// Linux, and this runs on every preset read and write.
fn resolve_profiles_dir(primary: PathBuf, fallback: impl FnOnce() -> Option<PathBuf>) -> PathBuf {
    if primary.is_dir() {
        return primary;
    }
    match fallback() {
        Some(f) if f.is_dir() => f,
        _ => primary,
    }
}

/// The game's user folder where it puts it when nothing has been moved: inside the Wine
/// prefix wherever the game runs as a Windows process (Proton on Linux, a bottle on
/// macOS), `Documents\PiBoSo\<game>` on Windows.
pub fn default_user_dir(game: &GameProfile) -> Option<PathBuf> {
    if let Some(root) = dev_profile_root() {
        return Some(root.join("Documents").join("PiBoSo").join(game.user_dir));
    }
    if let Some(p) = detect_prefix_mods_path(game) {
        return Some(PathBuf::from(p));
    }
    // The shell's Documents known folder, not `%USERPROFILE%\Documents`: OneDrive's
    // Known Folder Move and Properties > Location both move it, and the game follows it.
    crate::docsdir::user_dir(game.user_dir)
}

/// The folder every binary in this workspace keeps its shared state under.
///
/// Deliberately *not* `app.path().app_local_data_dir()`, which derives from the **bundle
/// identifier**. The studio ships under its own identifier, so that call would hand it an
/// empty folder: it would open on no config at all and re-run first-time setup rather than
/// finding the game and mods paths the manager already resolved.
///
/// Naming the id here reproduces exactly what Tauri was returning, because the layout is the
/// same on all three platforms — `%LOCALAPPDATA%\<id>`, `~/Library/Application Support/<id>`,
/// `$XDG_DATA_HOME/<id>` — and `dirs_next` uses the same bases Tauri does.
///
/// Frozen, like the identifier it names: every install already has this folder.
pub const DATA_ID: &str = "com.frost.mxbikes";

/// A disposable profile root for development and first-run QA.
///
/// This is deliberately debug-only: a packaged app must always use the platform's real app
/// data and game locations. Pointing a dev run here isolates config/cache state and also makes
/// folder detection look inside the disposable profile, so testing an empty machine never
/// reads or writes the developer's actual MX Bikes install.
pub fn dev_profile_root() -> Option<PathBuf> {
    if !cfg!(debug_assertions) {
        return None;
    }
    std::env::var_os("MXB_DEV_PROFILE_ROOT")
        .filter(|root| !root.is_empty())
        .map(PathBuf::from)
        .filter(|root| root.is_absolute())
}

/// The shared app-data root.
///
/// Keeps `app` in the signature: every caller already has one, so nothing downstream
/// changes, and a platform quirk would have somewhere to live.
pub fn data_dir(_app: &AppHandle) -> Option<PathBuf> {
    local_data_root()
}

/// [`data_dir`] for code that has no AppHandle to pass.
pub fn local_data_root() -> Option<PathBuf> {
    if let Some(root) = dev_profile_root() {
        return Some(root.join("data"));
    }
    Some(dirs_next::data_local_dir()?.join(DATA_ID))
}

/// Tauri's app folders, kept inside the dev profile when one is set.
///
/// Tauri's path resolver has never heard of [`dev_profile_root`]: a dev run beside a real
/// install read and wrote the installed app's download history, library ledger, logs and
/// WebView cookies. Ask for every app folder through this instead. Outside a dev profile
/// (always, in a release build) it answers exactly what Tauri does.
///
/// The names differ from the resolver's own on purpose: an inherent method of the same name
/// would win over the trait's, and the redirect would silently stop happening.
pub trait AppDirs {
    fn profile_local_data_dir(&self) -> tauri::Result<PathBuf>;
    fn profile_data_dir(&self) -> tauri::Result<PathBuf>;
    fn profile_cache_dir(&self) -> tauri::Result<PathBuf>;
    fn profile_log_dir(&self) -> tauri::Result<PathBuf>;
}

impl<R: tauri::Runtime> AppDirs for tauri::path::PathResolver<R> {
    fn profile_local_data_dir(&self) -> tauri::Result<PathBuf> {
        dev_profile_dir("data").map_or_else(|| self.app_local_data_dir(), Ok)
    }
    fn profile_data_dir(&self) -> tauri::Result<PathBuf> {
        dev_profile_dir("roaming").map_or_else(|| self.app_data_dir(), Ok)
    }
    fn profile_cache_dir(&self) -> tauri::Result<PathBuf> {
        dev_profile_dir("cache").map_or_else(|| self.app_cache_dir(), Ok)
    }
    fn profile_log_dir(&self) -> tauri::Result<PathBuf> {
        dev_profile_dir("data/logs").map_or_else(|| self.app_log_dir(), Ok)
    }
}

/// `sub` inside the dev profile, or `None` outside one.
pub fn dev_profile_dir(sub: &str) -> Option<PathBuf> {
    dev_profile_root().map(|root| root.join(sub))
}

/// The shared cache root — decoded tracks, unpacked archives.
///
/// Shared for the same reason as [`data_dir`], and for one more: a track the manager has
/// just drawn should not be decoded again the moment the studio opens it.
pub fn cache_dir(_app: &AppHandle) -> Option<PathBuf> {
    if let Some(root) = dev_profile_root() {
        return Some(root.join("cache"));
    }
    Some(dirs_next::cache_dir()?.join(DATA_ID))
}

pub fn config_path(app: &AppHandle) -> PathBuf {
    data_dir(app)
        .expect("could not resolve the shared app data dir")
        .join("config.json")
}

pub fn exists(app: &AppHandle) -> bool {
    config_path(app).exists()
}

/// Which game a set of folders belongs to, judged only by the folders themselves.
///
/// Used to recover from a config that has folders but no `activeGame` — see [`load`].
/// The evidence is ordered strongest first: an install folder holding a particular
/// executable is conclusive, while the user folder's name is merely conventional (it's
/// `Documents\PiBoSo\<game>` unless someone moved it).
fn infer_game(cfg: &AppConfig) -> Option<Game> {
    let install = cfg.game_path.trim();
    if !install.is_empty() {
        for g in Game::ALL {
            if crate::library::resolve_child(Path::new(install), g.profile().exe).is_file() {
                return Some(g);
            }
        }
    }
    let leaf = Path::new(cfg.mods_path.trim())
        .file_name()?
        .to_string_lossy()
        .to_string();
    Game::ALL
        .into_iter()
        .find(|g| leaf.eq_ignore_ascii_case(g.profile().user_dir))
}

pub fn load(app: &AppHandle) -> anyhow::Result<AppConfig> {
    let path = config_path(app);
    let text = std::fs::read_to_string(path)?;
    // A truncated/corrupt file is an error, not a silent empty config: callers that
    // can rebuild one (see `load_or_detect`) get the chance to, instead of the app
    // coming up pointed at nothing.
    let raw: serde_json::Value = serde_json::from_str(&text)?;
    let mut cfg: AppConfig = serde_json::from_value(raw.clone())?;

    // Every released config predating `setupComplete` belongs to a player who completed
    // setup when it has a saved mods folder. An explicit `setupComplete: false`, however,
    // is the in-progress config written before the integration-consent step and must stay
    // false across restarts. Looking at the raw document is the only way to distinguish it
    // from serde's default for an absent legacy field.
    let setup_migrated = migrate_setup_complete(&mut cfg, raw.get("setupComplete").is_some());

    // Recover the active game when the file doesn't name one.
    //
    // Builds that predate multi-game support don't have `activeGame`/`games` on their
    // `AppConfig` and don't set `deny_unknown_fields`, so they read such a config fine
    // but *rewrite it without those keys*. Running an older build once — a downgrade, a
    // second install, the shipped app alongside a dev build — therefore erases which
    // game was active while leaving `modsPath` pointing at that game's folder.
    //
    // Defaulting to MX Bikes there is actively harmful: a GP Bikes folder would be
    // driven as if it were an MX Bikes one. `activeGame` absent is not the same as
    // `activeGame: "mxb"`, so check the raw JSON rather than the deserialized value,
    // and re-derive the game from the folders instead of assuming.
    let names_game = raw.get("activeGame").is_some();
    if !names_game {
        if let Some(g) = infer_game(&cfg) {
            if g != cfg.active_game {
                log::warn!(
                    "config.json has no activeGame (an older build rewrote it) — folders \
                     look like {}, adopting that instead of the {} default",
                    g.profile().display,
                    cfg.active_game.profile().display,
                );
            }
            cfg.active_game = g;
        }
    }

    // A migration only sticks once it is written down. `load` is on the FrostMod status
    // poll and the game watcher, so an unsaved one runs, and logs, four times a minute.
    // Do not short-circuit this: a legacy config gaining `setupComplete` may also need
    // unrelated one-shot migrations from the same read.
    let other_migrations = migrate(&mut cfg);
    if setup_migrated || other_migrations {
        if let Err(e) = save(app, &cfg) {
            log::warn!("couldn't write the migrated config back: {e:#}");
        }
    }
    crate::game::set_active(cfg.active_game);
    Ok(cfg)
}

/// Whether `path` is a folder the app can actually work from — the game's user folder
/// (the game keeps `profiles/` there, and `mods/` shows up as soon as anything is
/// installed), or a relocated mods tree itself.
///
/// Checking for those rather than just "the folder exists" keeps auto-detection from
/// quietly adopting an empty `Documents\PiBoSo\MX Bikes` for someone whose setup lives
/// elsewhere; they still get the setup screen to point us at it.
pub(crate) fn looks_like_mods_dir(path: &str) -> bool {
    let dir = Path::new(path.trim());
    if path.trim().is_empty() || !dir.is_dir() {
        return false;
    }
    // Case-insensitive: under Proton these can come back as `Mods`/`Profiles` on a
    // case-sensitive filesystem, and an exact match would reject a perfectly good folder.
    is_user_dir(dir)
        || crate::library::resolve_child(dir, "mods").is_dir()
        // `mxbikes.ini` can put the mods tree anywhere, and there is nothing above such a
        // folder to point at instead — so the tree itself has to be an acceptable answer.
        || crate::library::is_mods_tree(dir)
}

/// Whether `dir` is the game's *user* folder. `profiles/` is the marker: the game writes
/// it on first run and never puts one inside a mods tree, which is what makes it the one
/// signal that separates the two folders a picker offers.
fn is_user_dir(dir: &Path) -> bool {
    crate::library::resolve_child(dir, "profiles").is_dir()
}

/// Correct a folder-picker choice that landed one level inside the game's user folder.
///
/// In a folder picker those two are one click apart, and getting it wrong used to be
/// invisible afterwards: every scan then looked under `<mods>/mods`, found nothing, and
/// the library came up empty next to a path that read perfectly reasonably in Settings.
///
/// What it must *not* do is climb out of a **relocated** tree. `mxbikes.ini`'s
/// `[mods] folder` lets a player keep their content anywhere — `C:\mods` is the shape
/// people actually use, because junctioning one rider paint into six model folders needs
/// short paths off OneDrive — and the folder above that is the drive root. Rewriting the
/// pick to `C:\` left the app writing `mxbapp_disabled` to a folder that needs admin and
/// handing FrostMod a mods folder that doesn't exist. So the climb is gated on the parent
/// actually being the user folder; anything else is adopted as the mods root it is, which
/// [`crate::library::mods_root`] then resolves.
pub fn normalize_selected_game_folder(path: &str) -> Option<(PathBuf, &'static str)> {
    let dir = Path::new(path.trim());
    if path.trim().is_empty() || !dir.is_dir() {
        return None;
    }
    // Already the user folder: it holds the `mods`/`profiles` children itself.
    if is_user_dir(dir) || crate::library::resolve_child(dir, "mods").is_dir() {
        return None;
    }
    let parent = dir.parent().filter(|p| is_user_dir(p))?;
    let leaf = dir
        .file_name()
        .map(|name| name.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();

    // A relocated mods tree is allowed to be named `mods` (or even `profiles`). Only
    // climb when its parent is demonstrably the game's user folder. A real mods tree
    // under that folder may also have a custom name, which the existing behavior keeps.
    if leaf == "profiles" && !crate::library::is_mods_tree(dir) {
        return Some((parent.to_path_buf(), "profiles-subfolder"));
    }
    if leaf == "mods" || crate::library::is_mods_tree(dir) {
        return Some((parent.to_path_buf(), "mods-subfolder"));
    }
    None
}

/// What a folder-picker choice turned out to be, next to where the game keeps its user
/// folder on this machine — so setup can say "expected X, you picked Y" instead of a bare
/// "doesn't match", and use the pick when it really is a game folder.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameFolderCheck {
    /// The folder that will be stored: the pick, or the folder above it when a `mods` or
    /// `profiles` subfolder was picked.
    pub path: String,
    /// `"mods-subfolder"` / `"profiles-subfolder"` when `path` isn't the pick itself.
    pub correction: Option<&'static str>,
    /// Where the game's user folder is on this machine (the Documents known folder, which
    /// may be redirected to OneDrive or another drive), when it can be worked out.
    pub expected: Option<String>,
    /// `path` is the `expected` folder.
    pub matches_expected: bool,
    pub exists: bool,
    pub has_mods: bool,
    pub has_profiles: bool,
    /// `path` is a relocated mods tree (`mxbikes.ini`'s `[mods] folder`).
    pub is_mods_tree: bool,
    /// The folder holds what the app reads — accept it wherever it is.
    pub usable: bool,
}

/// Judge a picked folder against `expected`. A usable folder is usable on any drive: being
/// somewhere other than `expected` is reported, never refused.
pub fn check_game_folder(picked: &str, expected: Option<&Path>) -> GameFolderCheck {
    let (path, correction) = match normalize_selected_game_folder(picked) {
        Some((up, why)) => (up, Some(why)),
        None => (PathBuf::from(picked.trim()), None),
    };
    let exists = !picked.trim().is_empty() && path.is_dir();
    let has_mods = exists && crate::library::resolve_child(&path, "mods").is_dir();
    let has_profiles = exists && is_user_dir(&path);
    let is_mods_tree = exists && crate::library::is_mods_tree(&path);
    let matches_expected = expected
        .map(|e| crate::docsdir::same_folder(&path, e))
        .unwrap_or(false);
    GameFolderCheck {
        path: path.to_string_lossy().into_owned(),
        correction,
        expected: expected.map(|e| e.to_string_lossy().into_owned()),
        matches_expected,
        exists,
        has_mods,
        has_profiles,
        is_mods_tree,
        usable: has_mods || has_profiles || is_mods_tree,
    }
}

/// [`check_game_folder`] against this machine's real user folder for `game`.
pub fn inspect_game_folder(picked: &str, game: &GameProfile) -> GameFolderCheck {
    check_game_folder(picked, default_user_dir(game).as_deref())
}

/// The saved config, or one built on the spot when the MX Bikes folder sits where it
/// normally does. Returns `None` only when there's genuinely nothing to go on — the
/// one case where the setup screen has something to ask.
///
/// The setup screen never gathered more than this: its default action just runs the
/// same detection. So when the config file goes missing — an app-data wipe, a config
/// written under a different Windows account, a failed write — the app re-detects and
/// carries on rather than walking the user through setup again on every launch.
pub fn load_or_detect(app: &AppHandle) -> Option<AppConfig> {
    if exists(app) {
        match load(app) {
            Ok(cfg) => return Some(cfg),
            Err(e) => log::warn!("config.json unreadable ({e:#}) — re-detecting"),
        }
    }

    let cfg = finalize(AppConfig::default());
    if !looks_like_mods_dir(&cfg.mods_path) {
        return None;
    }
    log::info!(
        "no usable config — auto-detected {} folder: {}",
        cfg.game().display,
        cfg.mods_path
    );
    if let Err(e) = save(app, &cfg) {
        log::warn!("couldn't save the auto-detected config: {e:#}");
    }
    Some(cfg)
}

pub fn save(app: &AppHandle, cfg: &AppConfig) -> anyhow::Result<()> {
    let path = config_path(app);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    // Never persist a `games` map that disagrees with the live folders: callers mutate
    // `mods_path` and friends directly (`set_mods_path`, `set_game_path`), and a stale
    // entry would resurrect an old folder the next time the user switched back.
    let mut cfg = cfg.clone();
    cfg.stash_active();
    // Aside and moved in, the way `patch_file` already does it. Written in place, this file is
    // empty for as long as it takes to fill — and MXB Coach reads the same one. A read landing
    // in that window falls back to a default config, which loses the game folder and greys out
    // the very buttons the rider is reaching for.
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_string_pretty(&cfg)?)?;
    std::fs::rename(&tmp, &path)?;
    crate::game::set_active(cfg.active_game);
    Ok(())
}

/// Write `coachOverlayHotkey` into an existing `config.json` that lacks it, copying the
/// shared `overlayHotkey`, so Coach holds its own copy before MXB App ever changes theirs.
/// Coach doesn't own the config, so this patches the one key and never creates the file.
pub fn seed_coach_hotkey(app: &AppHandle) -> anyhow::Result<()> {
    seed_coach_hotkey_at(&config_path(app))
}

fn seed_coach_hotkey_at(path: &Path) -> anyhow::Result<()> {
    let Ok(bytes) = std::fs::read(path) else {
        return Ok(());
    };
    let doc: serde_json::Value = serde_json::from_slice(&bytes)?;
    if doc.get("coachOverlayHotkey").is_some() {
        return Ok(());
    }
    let combo = doc
        .get("overlayHotkey")
        .and_then(|v| v.as_str())
        .unwrap_or(DEFAULT_OVERLAY_HOTKEY);
    let mut keys = serde_json::Map::new();
    keys.insert("coachOverlayHotkey".into(), serde_json::json!(combo));
    patch_file(path, keys)
}

/// Set single keys in `config.json`, leaving every other field as it is, the ones this
/// build doesn't know included. For an app that doesn't own the config (Coach).
pub fn patch_json(
    app: &AppHandle,
    keys: serde_json::Map<String, serde_json::Value>,
) -> anyhow::Result<()> {
    patch_file(&config_path(app), keys)
}

fn patch_file(path: &Path, keys: serde_json::Map<String, serde_json::Value>) -> anyhow::Result<()> {
    let mut doc = match std::fs::read(path) {
        Ok(bytes) => serde_json::from_slice::<serde_json::Value>(&bytes)?,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => serde_json::json!({}),
        Err(e) => return Err(e.into()),
    };
    let obj = doc
        .as_object_mut()
        .ok_or_else(|| anyhow::anyhow!("config.json isn't an object"))?;
    obj.extend(keys);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    // Aside and moved in, so MXB App never reads half a file.
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_string_pretty(&doc)?)?;
    std::fs::rename(&tmp, path)?;
    Ok(())
}

pub fn finalize(mut cfg: AppConfig) -> AppConfig {
    let game = cfg.game();
    let docs = crate::docsdir::candidates();
    // The Steam install entered as the mods folder (it holds the executable, which no user
    // folder does): it becomes the install folder, and the mods folder is detected below.
    if let Some(install) = crate::gamefolders::take_install_out_of_mods(&mut cfg, &docs) {
        log::info!(
            "{} install folder {install} was entered as the mods folder — using it as the \
             install folder and detecting the mods folder",
            game.display
        );
    }
    // Picked one level too deep — take the folder above `mods`, which is the one every
    // other path in the app is built from. Done here so it covers both ways in: first-run
    // setup (`create_config`) and Change… in Settings (`set_mods_path`).
    if let Some((up, correction)) = normalize_selected_game_folder(&cfg.mods_path) {
        log::info!(
            "{} folder was set to a subfolder ({}, {}) — using the folder above it: {}",
            game.display,
            cfg.mods_path,
            correction,
            up.display()
        );
        cfg.mods_path = up.to_string_lossy().into_owned();
    }
    // A folder that isn't there any more is worse than none: it reads as "configured",
    // so the app comes up on a dashboard scanning nothing instead of asking where the
    // game went. Covers a game uninstalled or moved, and a path a previous build adopted
    // without checking. Only reached on a game switch or a fresh setup — never on plain
    // startup — so a drive that happens to be offline right now isn't forgotten.
    if !cfg.mods_path.trim().is_empty() && !Path::new(cfg.mods_path.trim()).is_dir() {
        log::info!(
            "saved {} folder is gone ({}) — re-detecting",
            game.display,
            cfg.mods_path
        );
        cfg.mods_path.clear();
    }
    if cfg.mods_path.trim().is_empty() {
        // On Linux the game runs under Proton and writes into the Wine prefix, not the
        // user's real Documents — `default_user_dir` checks there first, since
        // `document_dir()` would otherwise hand back a path the game has never written
        // to (and often `None`, because it depends on `~/.config/user-dirs.dirs`).
        //
        // Only adopt it if the folder is actually there. `default_user_dir` builds a path
        // whether or not it exists, so switching to a title you don't have installed used
        // to leave the app pointed at a folder that was never created — and, because the
        // path was non-empty, showing a full (empty) dashboard instead of the setup
        // screen. Existence, not `looks_like_mods_dir`: a game installed but never
        // launched has the folder without the `mods`/`profiles` children yet, and that is
        // still the right folder to use.
        if let Some(dir) = default_user_dir(game).filter(|d| d.is_dir()) {
            cfg.mods_path = dir.to_string_lossy().into_owned();
        }
    }
    // Auto-detect the Steam game install so the 3D preview works out of the box. Only
    // fills a blank — never overrides a manual pick. Before the mods folder is settled,
    // because the game's own `.ini` lives in there and is what names a relocated one.
    if cfg.game_path.trim().is_empty() {
        if let Some(gp) = detect_game_path(game) {
            cfg.game_path = gp;
        }
    }
    adopt_relocated_mods_folder(&mut cfg);
    // An install folder is one that holds the executable, never the Documents side. A pick
    // that isn't one (setup's "where is the game?", a stale path) is replaced by Steam's real
    // install, or dropped — before it is saved, rather than after the plugin went into it.
    let fix = crate::gamefolders::repair_install(&mut cfg, &docs, false, || detect_game_path(game));
    if fix.changed() {
        log::info!("{} install folder: {fix:?}", game.display);
    }
    cfg.stash_active();
    cfg
}

/// Create the two roots a fresh game-user folder needs before the rest of the app starts
/// scanning it.
///
/// `mods_path` can describe either the ordinary user folder (`.../MX Bikes`) or a relocated
/// mods tree. Going through the same resolvers as every reader prevents a picked/relocated
/// tree from becoming `mods/mods`, and keeps profiles beside the user folder when an explicit
/// profiles path was discovered.
pub fn ensure_game_user_folders(cfg: &AppConfig) -> anyhow::Result<()> {
    let base = Path::new(cfg.mods_path.trim());
    let mods = crate::library::mods_root(&cfg.mods_path);
    // `profiles_dir` is a read-time resolver: when the selected root has no profiles yet it
    // may deliberately fall back to an existing stock Documents folder. During setup the
    // ordinary layout must instead initialize the sibling in the root the player selected.
    // A real relocated mods tree has no such sibling contract, so keep its explicit/fallback
    // resolution.
    let profiles = if !cfg.profiles_path.trim().is_empty() || mods == base {
        cfg.profiles_dir()
    } else {
        crate::library::resolve_child(base, "profiles")
    };
    std::fs::create_dir_all(&mods).map_err(|e| {
        anyhow::anyhow!("couldn't create the mods folder at {}: {e}", mods.display())
    })?;

    std::fs::create_dir_all(&profiles).map_err(|e| {
        anyhow::anyhow!(
            "couldn't create the profiles folder at {}: {e}",
            profiles.display()
        )
    })?;
    Ok(())
}

/// Follow `mxbikes.ini`'s `[mods] folder` when the player has pointed the game at a mods
/// tree somewhere else.
///
/// Auto-detection alone lands on `Documents\PiBoSo\MX Bikes` because that folder exists —
/// it holds `profiles/` — and then every scan looks in its `mods` child, which for these
/// players is empty or absent. The library comes up missing gear, paints and bikes with
/// no hint as to why. The game already knows the answer; this reads it.
///
/// Only ever *replaces a folder whose `mods` child isn't there*: a player whose content is
/// where the app already found it is never second-guessed, and neither is one who picked a
/// folder by hand and has content in it. The profiles folder is pinned at the same time,
/// because the game has no redirect for profiles — they stay behind in the user folder,
/// and after this `mods_path` no longer points anywhere near them.
fn adopt_relocated_mods_folder(cfg: &mut AppConfig) {
    let user_dir = cfg.mods_path.trim().to_string();
    if user_dir.is_empty() || crate::library::resolve_child(Path::new(&user_dir), "mods").is_dir() {
        return;
    }
    let game = cfg.game();
    let Some(relocated) = ini_mods_folder(game, &cfg.game_path, &user_dir) else {
        return;
    };
    let relocated = relocated.to_string_lossy().into_owned();
    if relocated == user_dir {
        return;
    }
    log::info!(
        "{}'s {} points its mods folder at {relocated} — using that instead of {user_dir}",
        game.display,
        game_ini_name(game),
    );
    cfg.mods_path = relocated;
    // `profiles/` doesn't move with the mods tree, and the folder we just left is where it
    // stayed. Recording it beats re-deriving it later: `profiles_dir`'s stock fallback
    // assumes `Documents\PiBoSo\<game>`, which is only right while nothing was moved.
    let profiles = crate::library::resolve_child(Path::new(&user_dir), "profiles");
    if cfg.profiles_path.trim().is_empty() && profiles.is_dir() {
        cfg.profiles_path = profiles.to_string_lossy().into_owned();
    }
}

/// The game's own config file — `mxbikes.exe` → `mxbikes.ini`. Derived rather than listed
/// per title so a new `GameProfile` can't forget it.
fn game_ini_name(game: &GameProfile) -> String {
    let stem = game.exe.strip_suffix(".exe").unwrap_or(game.exe);
    format!("{stem}.ini")
}

/// The mods folder named by the game's `.ini`, if it names one that's really there.
///
/// Looked for beside the executable first (where the stock file ships) and then in the
/// user folder. Nothing here is trusted blind: the value is only used when it resolves to
/// a folder that is actually a mods tree, so a key we've misread, a stale path, or an
/// offline drive all fall through to the folder we already had.
fn ini_mods_folder(game: &GameProfile, game_path: &str, user_dir: &str) -> Option<PathBuf> {
    let name = game_ini_name(game);
    [game_path.trim(), user_dir.trim()]
        .into_iter()
        .filter(|d| !d.is_empty())
        .map(|d| crate::library::resolve_child(Path::new(d), &name))
        .filter(|p| p.is_file())
        .find_map(|ini| {
            let raw = parse_ini_mods_folder(&std::fs::read(&ini).ok()?)?;
            // A relative value is relative to the `.ini` itself, which is how the game
            // reads it — `folder = mods` in the install folder means the one beside it.
            let candidate = match Path::new(&raw).is_absolute() {
                true => PathBuf::from(&raw),
                false => ini.parent()?.join(&raw),
            };
            crate::library::is_mods_tree(&candidate).then_some(candidate)
        })
}

/// Pull `[mods] folder = …` out of a PiBoSo `.ini`.
///
/// Their files are Windows-1252 and `[section]`/`key = value`, with `;` comments. Both a
/// `folder` key under `[mods]` and a bare `mods = …` are accepted — the section layout is
/// read off the binary's string table rather than documented anywhere, so the reader is
/// deliberately forgiving. It costs nothing: [`ini_mods_folder`] throws away anything that
/// doesn't resolve to a real mods tree.
fn parse_ini_mods_folder(bytes: &[u8]) -> Option<String> {
    // Latin-1: lossless byte→char, same as the profile reader. `read_to_string` would
    // fail outright on an accented path.
    let text: String = bytes.iter().map(|&b| b as char).collect();
    let mut section = String::new();
    let mut fallback = None;
    for line in text.lines() {
        let line = line.split(';').next().unwrap_or("").trim();
        if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            section = name.trim().to_ascii_lowercase();
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        let (k, v) = (
            k.trim().to_ascii_lowercase(),
            v.trim().trim_matches('"').trim(),
        );
        if v.is_empty() {
            continue;
        }
        if section == "mods" && k == "folder" {
            return Some(v.to_string());
        }
        if k == "mods" {
            fallback.get_or_insert_with(|| v.to_string());
        }
    }
    fallback
}

/// The master server the client talks to when the `.ini` names none. Community-documented,
/// not shipped in the binary (which reads the address from the `.ini` — see `parse_master_servers`).
pub const DEFAULT_MASTER: &str = "master.mx-bikes.com:54200";

/// Pull the `[master]` server addresses out of a PiBoSo `.ini`.
///
/// The game reads up to ten — `server`, `server2` … `server10` — and tries each in turn, so
/// this returns them in that order. Same forgiving Windows-1252 `[section]`/`key = value`
/// parse as [`parse_ini_mods_folder`]; empty when the file has no `[master]` section.
pub fn parse_master_servers(bytes: &[u8]) -> Vec<String> {
    let text: String = bytes.iter().map(|&b| b as char).collect();
    let mut section = String::new();
    // Keyed by index so `server`, `server2`, … come back in the order the game reads them,
    // regardless of the order they appear in the file.
    let mut found: Vec<(u32, String)> = Vec::new();
    for line in text.lines() {
        let line = line.split(';').next().unwrap_or("").trim();
        if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            section = name.trim().to_ascii_lowercase();
            continue;
        }
        if section != "master" {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        let (k, v) = (
            k.trim().to_ascii_lowercase(),
            v.trim().trim_matches('"').trim(),
        );
        if v.is_empty() {
            continue;
        }
        // `server` is index 1; `serverN` is index N. Anything else in the section is ignored.
        let idx = match k.strip_prefix("server") {
            Some("") => Some(1),
            Some(n) => n.parse::<u32>().ok(),
            None => None,
        };
        if let Some(idx) = idx {
            found.push((idx, v.to_string()));
        }
    }
    found.sort_by_key(|(idx, _)| *idx);
    found.into_iter().map(|(_, addr)| addr).collect()
}

/// The master addresses to query for this install: the `.ini`'s if it names any, else the
/// documented default so a fresh install still reaches the public list.
pub fn master_servers(cfg: &AppConfig) -> Vec<String> {
    let name = game_ini_name(cfg.game());
    let from_ini = [cfg.game_path.trim(), cfg.mods_path.trim()]
        .into_iter()
        .filter(|d| !d.is_empty())
        .map(|d| crate::library::resolve_child(Path::new(d), &name))
        .filter(|p| p.is_file())
        .find_map(|ini| {
            let servers = parse_master_servers(&std::fs::read(&ini).ok()?);
            (!servers.is_empty()).then_some(servers)
        });
    from_ini.unwrap_or_else(|| vec![DEFAULT_MASTER.to_string()])
}

/// The game's user folder inside a Wine prefix.
///
/// Wherever the game runs as a Windows process — Proton on Linux, CrossOver/Whisky on
/// macOS — `Documents` is the prefix's fake `C:` drive, and nothing is ever written to the
/// user's real `~/Documents`. Without this a player lands on the setup screen with no
/// working default to accept.
///
/// Returns the first prefix that actually looks like a mods dir, so a stale prefix from an
/// uninstalled copy can't win over a real one.
fn detect_prefix_mods_path(game: &GameProfile) -> Option<String> {
    if dev_profile_root().is_some() {
        return None;
    }
    wine_prefixes(game)
        .iter()
        .find_map(|prefix| mods_dir_in_prefix(prefix, game))
}

/// Wine prefixes that could hold the game's user folder: Proton's per-game `compatdata`
/// on Linux, every CrossOver/Whisky/Wine bottle on macOS. Empty on Windows, where the
/// game is native and writes to the real `Documents`.
fn wine_prefixes(game: &GameProfile) -> Vec<PathBuf> {
    let mut prefixes: Vec<PathBuf> = Vec::new();
    if cfg!(target_os = "linux") {
        for lib in steam_libraries() {
            prefixes.push(
                lib.join("steamapps")
                    .join("compatdata")
                    .join(game.steam_appid)
                    .join("pfx"),
            );
        }
    }
    prefixes.extend(crate::winehost::bottles());
    prefixes
}

/// `<prefix>/drive_c/users/<user>/Documents/PiBoSo/<game>`, if it's really there.
///
/// The Windows user varies by wrapper — `steamuser` under Proton, `crossover` under
/// CrossOver, the login name under plain Wine — so every user in the prefix is tried
/// rather than guessing which one built it.
fn mods_dir_in_prefix(prefix: &Path, game: &GameProfile) -> Option<String> {
    let users = std::fs::read_dir(prefix.join("drive_c").join("users")).ok()?;
    users.flatten().find_map(|user| {
        let candidate = user
            .path()
            .join("Documents")
            .join("PiBoSo")
            .join(game.user_dir);
        let as_str = candidate.to_string_lossy().into_owned();
        looks_like_mods_dir(&as_str).then_some(as_str)
    })
}

/// Locate the game's install folder (the one holding its `install_marker`) by scanning
/// Steam libraries. Returns `None` when it can't be found (e.g. non-Steam install —
/// GP Bikes is also sold directly by PiBoSo, so this missing is unremarkable there).
pub fn detect_game_path(game: &GameProfile) -> Option<String> {
    if dev_profile_root().is_some() {
        return None;
    }
    // Case-tolerant: a case-sensitive filesystem can hold `GPBikes.exe`. The executable as
    // well as the marker: a folder without it is no install, whatever else is in it.
    let is_install = |dir: &Path| {
        crate::library::resolve_child(dir, game.install_marker).is_file()
            && crate::library::resolve_child(dir, game.exe).is_file()
    };
    for lib in steam_libraries() {
        if let Some(dir) = install_in_library(&lib, game).filter(|d| is_install(d)) {
            return Some(dir.to_string_lossy().into_owned());
        }
    }
    // Steam's own uninstall entry names the folder, whatever library it is in.
    registry_install_location(game.steam_appid)
        .filter(|d| is_install(d))
        .map(|d| d.to_string_lossy().into_owned())
}

/// The copy of the game Steam itself starts: the folder an `appmanifest_<appid>.acf` names,
/// in whichever library holds one. Unlike [`detect_game_path`] this never falls back to the
/// stock `common\<steam_common>` folder — a copy left behind in an old library has that
/// folder too, and the point here is to tell the two apart. `None` when no manifest names a
/// folder holding the game, or when two libraries each claim it (no way to say which Steam
/// runs).
pub fn steam_manifest_install(game: &GameProfile) -> Option<String> {
    if dev_profile_root().is_some() {
        return None;
    }
    steam_manifest_install_in(&steam_libraries(), game).map(|d| d.to_string_lossy().into_owned())
}

/// [`steam_manifest_install`] over given library roots, so it can be tested without Steam.
pub(crate) fn steam_manifest_install_in(libs: &[PathBuf], game: &GameProfile) -> Option<PathBuf> {
    let mut found: Vec<PathBuf> = Vec::new();
    for lib in libs {
        let steamapps = lib.join("steamapps");
        let manifest = steamapps.join(format!("appmanifest_{}.acf", game.steam_appid));
        let Some(dir) = std::fs::read_to_string(&manifest)
            .ok()
            .and_then(|text| parse_acf_installdir(&text))
            .map(|name| steamapps.join("common").join(name))
        else {
            continue;
        };
        if !crate::library::resolve_child(&dir, game.exe).is_file() {
            continue;
        }
        // The same library is often listed twice (the registry's `SteamPath` and
        // `%ProgramFiles(x86)%\Steam`, spelled differently).
        if !found.iter().any(|f| crate::docsdir::same_folder(f, &dir)) {
            found.push(dir);
        }
    }
    (found.len() == 1).then(|| found.remove(0))
}

/// The game's folder inside one Steam library: the folder its app manifest
/// (`appmanifest_<appid>.acf`) names, else the stock `common\<steam_common>`.
fn install_in_library(lib: &Path, game: &GameProfile) -> Option<PathBuf> {
    let steamapps = lib.join("steamapps");
    let common = steamapps.join("common");
    let manifest = steamapps.join(format!("appmanifest_{}.acf", game.steam_appid));
    if let Some(dir) = std::fs::read_to_string(&manifest)
        .ok()
        .and_then(|text| parse_acf_installdir(&text))
        .map(|name| common.join(name))
        .filter(|d| d.is_dir())
    {
        return Some(dir);
    }
    let dir = common.join(game.steam_common);
    dir.is_dir().then_some(dir)
}

/// `"installdir"  "MX Bikes"` out of a Steam app manifest.
fn parse_acf_installdir(acf: &str) -> Option<String> {
    acf.lines().find_map(|line| {
        let rest = line.trim().strip_prefix("\"installdir\"")?;
        let start = rest.find('"')? + 1;
        let len = rest[start..].find('"')?;
        let name = rest[start..start + len].replace("\\\\", "\\");
        (!name.trim().is_empty()).then_some(name)
    })
}

/// `InstallLocation` of Steam's uninstall entry for `appid`, which the client writes for a game
/// in any library on any drive.
#[cfg(windows)]
fn registry_install_location(appid: &str) -> Option<PathBuf> {
    let keys = [
        format!(r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\Steam App {appid}"),
        format!(r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\Steam App {appid}"),
    ];
    keys.iter().find_map(|k| {
        windows_registry::LOCAL_MACHINE
            .open(k)
            .and_then(|k| k.get_string("InstallLocation"))
            .ok()
            .filter(|v| !v.trim().is_empty())
            .map(PathBuf::from)
    })
}

#[cfg(not(windows))]
fn registry_install_location(_appid: &str) -> Option<PathBuf> {
    None
}

/// Where Steam itself is installed, as the registry has it: `SteamPath` for the current user,
/// then the machine-wide `InstallPath` — a Steam on any drive, under any name.
#[cfg(windows)]
fn registry_steam_roots() -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Ok(p) = windows_registry::CURRENT_USER
        .open(r"Software\Valve\Steam")
        .and_then(|k| k.get_string("SteamPath"))
    {
        out.push(p);
    }
    for key in [r"SOFTWARE\WOW6432Node\Valve\Steam", r"SOFTWARE\Valve\Steam"] {
        if let Ok(p) = windows_registry::LOCAL_MACHINE
            .open(key)
            .and_then(|k| k.get_string("InstallPath"))
        {
            out.push(p);
        }
    }
    out.into_iter()
        .filter(|p| !p.trim().is_empty())
        // `SteamPath` is written with forward slashes.
        .map(|p| PathBuf::from(p.replace('/', "\\")))
        .collect()
}

#[cfg(windows)]
#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetLogicalDrives() -> u32;
    fn GetDriveTypeW(root: *const u16) -> u32;
}

/// This machine's local drives, fixed and removable. Network and optical drives are left out:
/// probing a disconnected share can stall for many seconds.
#[cfg(windows)]
fn local_drives() -> Vec<char> {
    const DRIVE_REMOVABLE: u32 = 2;
    const DRIVE_FIXED: u32 = 3;
    // SAFETY: takes nothing, returns a bitmask of the drive letters in use.
    let mask = unsafe { GetLogicalDrives() };
    (0..26u8)
        .filter(|i| mask & (1 << i) != 0)
        .map(|i| (b'A' + i) as char)
        .filter(|d| {
            let root: Vec<u16> = format!("{d}:\\").encode_utf16().chain(Some(0)).collect();
            // SAFETY: `root` is NUL-terminated UTF-16 and outlives the call.
            let kind = unsafe { GetDriveTypeW(root.as_ptr()) };
            kind == DRIVE_FIXED || kind == DRIVE_REMOVABLE
        })
        .collect()
}

/// Candidate Steam library roots: the default install locations plus any extra
/// libraries registered in `steamapps/libraryfolders.vdf`.
///
/// Also used by [`crate::proton`] on Linux, where a game's Proton prefix sits under the
/// same `steamapps` as the game itself — including on a second drive.
pub(crate) fn steam_libraries() -> Vec<PathBuf> {
    let mut roots: Vec<PathBuf> = Vec::new();
    let push = |roots: &mut Vec<PathBuf>, p: PathBuf| {
        if !roots.contains(&p) {
            roots.push(p);
        }
    };

    #[cfg(windows)]
    {
        // The registry first: it names Steam wherever it was installed, and that Steam's
        // `libraryfolders.vdf` lists every other library.
        for root in registry_steam_roots() {
            push(&mut roots, root);
        }
        for var in ["ProgramFiles(x86)", "ProgramFiles"] {
            if let Ok(pf) = std::env::var(var) {
                push(&mut roots, PathBuf::from(pf).join("Steam"));
            }
        }
        for drive in local_drives() {
            for sub in [
                "Program Files (x86)\\Steam",
                "Program Files\\Steam",
                "Steam",
                "SteamLibrary",
                "Games\\Steam",
                "Games\\SteamLibrary",
            ] {
                push(&mut roots, PathBuf::from(format!("{drive}:\\{sub}")));
            }
        }
    }

    #[cfg(not(windows))]
    {
        // Steam on macOS/Linux — lets the detector run (and tests exercise it) off-Windows.
        if let Some(home) = dirs_next::home_dir() {
            push(&mut roots, home.join("Library/Application Support/Steam"));
            push(&mut roots, home.join(".steam/steam"));
            push(&mut roots, home.join(".steam/root"));
            push(&mut roots, home.join(".local/share/Steam"));
            // Flatpak and snap Steam keep their own home, so the paths above miss them
            // entirely — which for a Flatpak user means no detection at all.
            push(
                &mut roots,
                home.join(".var/app/com.valvesoftware.Steam/data/Steam"),
            );
            push(
                &mut roots,
                home.join("snap/steam/common/.local/share/Steam"),
            );
        }
        // macOS: the game is a Windows title, so a Steam that owns it is a *Windows* Steam
        // installed inside a Wine bottle. The native paths above can never hold it.
        for bottle in crate::winehost::bottles() {
            let c = bottle.join("drive_c");
            push(&mut roots, c.join("Program Files (x86)/Steam"));
            push(&mut roots, c.join("Program Files/Steam"));
        }
    }

    // Extra libraries the user added on other drives, per libraryfolders.vdf.
    for root in roots.clone() {
        let vdf = root.join("steamapps").join("libraryfolders.vdf");
        if let Ok(text) = std::fs::read_to_string(&vdf) {
            for lib in parse_library_paths(&text) {
                push(&mut roots, PathBuf::from(lib));
            }
        }
    }

    roots
}

/// Pull the `"path"  "..."` values out of a Steam `libraryfolders.vdf`.
fn parse_library_paths(vdf: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in vdf.lines() {
        let rest = match line.trim().strip_prefix("\"path\"") {
            Some(r) => r,
            None => continue,
        };
        let start = match rest.find('"') {
            Some(i) => i + 1,
            None => continue,
        };
        if let Some(len) = rest[start..].find('"') {
            // VDF escapes backslashes; normalize `\\` back to `\`.
            out.push(rest[start..start + len].replace("\\\\", "\\"));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unattended_network_features_are_opt_in_and_legacy_auto_updates_is_ignored() {
        let cfg: AppConfig = serde_json::from_str(r#"{"autoUpdates":true}"#).unwrap();
        assert!(!cfg.auto_install_updates);
        assert!(!cfg.send_diagnostics);
        let saved = serde_json::to_value(cfg).unwrap();
        assert_eq!(saved["autoInstallUpdates"], false);
        assert!(saved.get("autoUpdates").is_none());
    }

    fn scratch(tag: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!(
            "frost-{tag}-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        root
    }

    /// The reported case: Documents lives on another drive, the player picks the real
    /// `PiBoSo\MX Bikes` there, and it must be accepted as the expected folder — whatever
    /// `%USERPROFILE%\Documents` would have said.
    #[test]
    fn a_pick_on_another_drive_matching_the_known_folder_is_accepted() {
        let root = scratch("docs-other-drive");
        let user = root.join("D").join("Documents").join("PiBoSo").join("MX Bikes");
        std::fs::create_dir_all(user.join("profiles")).unwrap();
        std::fs::create_dir_all(user.join("mods")).unwrap();

        // Spelled differently from the pick (case, slashes, trailing separator) on purpose:
        // the shell and a folder picker don't agree on spelling.
        let expected = PathBuf::from(
            user.to_string_lossy().to_uppercase().replace('\\', "/") + "/",
        );
        let check = check_game_folder(&user.to_string_lossy(), Some(&expected));
        if cfg!(windows) {
            assert!(check.matches_expected, "{check:?}");
        }
        assert!(check.usable && check.has_mods && check.has_profiles, "{check:?}");

        // Picking the `mods` subfolder resolves to the user folder above it.
        let check = check_game_folder(&user.join("mods").to_string_lossy(), Some(&user));
        assert_eq!(check.correction, Some("mods-subfolder"));
        assert!(check.matches_expected && check.usable, "{check:?}");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Expected says the stock C: folder, but the player's folder is somewhere else that
    /// really holds the game's files: reported as a mismatch, still usable.
    #[test]
    fn a_real_game_folder_elsewhere_is_usable_but_reported() {
        let root = scratch("docs-onedrive");
        let onedrive = root.join("OneDrive").join("Documents").join("PiBoSo").join("MX Bikes");
        std::fs::create_dir_all(onedrive.join("profiles")).unwrap();
        let expected = PathBuf::from(r"C:\Users\rider\Documents\PiBoSo\MX Bikes");

        let check = check_game_folder(&onedrive.to_string_lossy(), Some(&expected));
        assert!(!check.matches_expected);
        assert!(check.usable && check.has_profiles && !check.has_mods, "{check:?}");
        assert_eq!(check.expected.as_deref(), Some(r"C:\Users\rider\Documents\PiBoSo\MX Bikes"));

        // An empty folder is neither: the UI says what was expected and what was found.
        let empty = root.join("Downloads");
        std::fs::create_dir_all(&empty).unwrap();
        let check = check_game_folder(&empty.to_string_lossy(), Some(&expected));
        assert!(check.exists && !check.usable && !check.matches_expected, "{check:?}");

        let check = check_game_folder(&root.join("gone").to_string_lossy(), None);
        assert!(!check.exists && !check.usable && check.expected.is_none());
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Pure path comparison on the shapes redirected Documents folders take.
    #[test]
    fn expected_folder_comparison_across_drives_and_onedrive() {
        use crate::docsdir::same_folder;
        let p = |s: &str| PathBuf::from(s);
        assert!(same_folder(&p(r"D:\Documents\PiBoSo\MX Bikes"), &p(r"d:\documents\PiBoSo\MX Bikes\")));
        assert!(same_folder(
            &p(r"C:\Users\rider\OneDrive\Documents\PiBoSo\MX Bikes"),
            &p("C:/Users/rider/OneDrive/Documents/PiBoSo/MX Bikes"),
        ));
        assert!(!same_folder(
            &p(r"C:\Users\rider\OneDrive\Documents\PiBoSo\MX Bikes"),
            &p(r"C:\Users\rider\Documents\PiBoSo\MX Bikes"),
        ));
        assert!(!same_folder(&p(r"D:\Documents\PiBoSo\MX Bikes"), &p(r"C:\Documents\PiBoSo\MX Bikes")));
    }

    #[test]
    fn legacy_folder_config_is_treated_as_setup_complete() {
        let mut cfg = AppConfig {
            mods_path: "/games/MX Bikes".into(),
            ..Default::default()
        };

        assert!(migrate_setup_complete(&mut cfg, false));
        assert!(cfg.setup_complete);
    }

    #[test]
    fn explicit_in_progress_setup_survives_a_restart() {
        let mut cfg = AppConfig {
            mods_path: "/games/MX Bikes".into(),
            setup_complete: false,
            ..Default::default()
        };

        assert!(!migrate_setup_complete(&mut cfg, true));
        assert!(!cfg.setup_complete);
    }

    #[test]
    fn setup_creates_missing_mods_and_profiles_folders() {
        let root = std::env::temp_dir().join(format!(
            "frost-setup-folders-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let cfg = AppConfig {
            mods_path: root.to_string_lossy().into_owned(),
            ..Default::default()
        };

        ensure_game_user_folders(&cfg).unwrap();

        assert!(root.join("mods").is_dir());
        assert!(root.join("profiles").is_dir());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn setup_uses_a_relocated_mods_tree_without_nesting_another_one() {
        let root = std::env::temp_dir().join(format!(
            "frost-setup-relocated-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        let tree = root.join("content");
        let profiles = root.join("game-user").join("profiles");
        std::fs::create_dir_all(tree.join("tracks")).unwrap();
        let cfg = AppConfig {
            mods_path: tree.to_string_lossy().into_owned(),
            profiles_path: profiles.to_string_lossy().into_owned(),
            ..Default::default()
        };

        ensure_game_user_folders(&cfg).unwrap();

        assert!(tree.is_dir());
        assert!(!tree.join("mods").exists());
        assert!(profiles.is_dir());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn setup_reports_the_folder_it_could_not_create() {
        let root = std::env::temp_dir().join(format!(
            "frost-setup-folder-error-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("mods"), b"not a directory").unwrap();
        let cfg = AppConfig {
            mods_path: root.to_string_lossy().into_owned(),
            ..Default::default()
        };

        let error = ensure_game_user_folders(&cfg).unwrap_err().to_string();

        assert!(error.contains("couldn't create the mods folder at"));
        assert!(error.contains(&root.join("mods").to_string_lossy().into_owned()));
        assert!(!root.join("profiles").exists());
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Coach sets the overlay keys in a file MXB App owns: every other field, known to this
    /// build or not, must come through as it was.
    #[test]
    fn a_patch_changes_only_the_keys_it_names() {
        let dir = std::env::temp_dir().join(format!("frost-patch-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("config.json");
        std::fs::write(
            &path,
            r#"{"modsPath":"C:\\mods","someFutureField":[1,2],"overlayHotkey":"Alt+F1"}"#,
        )
        .unwrap();

        let mut keys = serde_json::Map::new();
        keys.insert("overlayHotkey".into(), serde_json::json!("Alt+F2"));
        keys.insert("overlayEnabled".into(), serde_json::json!(false));
        patch_file(&path, keys).unwrap();

        let v: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        assert_eq!(v["overlayHotkey"], "Alt+F2");
        assert_eq!(v["overlayEnabled"], false);
        assert_eq!(v["modsPath"], "C:\\mods");
        assert_eq!(v["someFutureField"], serde_json::json!([1, 2]));
        assert!(
            !path.with_extension("json.tmp").exists(),
            "moved in, not left aside"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The whole compatibility contract for existing installs: a `config.json` written
    /// before GP Bikes support has no `activeGame` and no `games`, and must come back as
    /// an MX Bikes config pointing at exactly the folders it named.
    #[test]
    fn a_pre_multi_game_config_migrates_to_mx_bikes() {
        let json = r#"{
            "modsPath": "/games/MX Bikes",
            "gamePath": "/steam/common/MX Bikes",
            "profilesPath": "",
            "runInBackground": true,
            "overlayHotkey": "CommandOrControl+Shift+X"
        }"#;
        let mut cfg = serde_json::from_str::<AppConfig>(json).unwrap();
        migrate(&mut cfg);

        assert_eq!(
            cfg.active_game,
            Game::Mxb,
            "an old config is an MX Bikes one"
        );
        assert_eq!(cfg.mods_path, "/games/MX Bikes", "folders are untouched");
        assert_eq!(cfg.game_path, "/steam/common/MX Bikes");
        // ...and they've been seeded into the map, so switching away and back keeps them.
        assert_eq!(
            cfg.games.get("mxb").map(|g| g.mods_path.as_str()),
            Some("/games/MX Bikes"),
        );
    }

    /// Paint sync is off for every install that predates the setting.
    ///
    /// It briefly shipped on by default and was turned off again the same day, because
    /// keeping a live session in step was freezing the game. An absent field must therefore
    /// read as off: a config written by the build that defaulted it on carries the field
    /// explicitly, so nothing that has it on loses it, and nothing that never had it gains it.
    #[test]
    fn paint_sync_is_off_for_a_config_written_before_it_existed() {
        let json = r#"{ "modsPath": "/games/MX Bikes", "voiceEnabled": false }"#;
        let cfg = serde_json::from_str::<AppConfig>(json).unwrap();

        assert!(!cfg.paint_sync_enabled, "an absent field means off");
        assert!(
            !cfg.voice_enabled,
            "and a field that is there still means what it says"
        );
    }

    /// The hotfix's whole job: a v0.12.4 config says `paintSyncEnabled: true` in so many
    /// words, so changing the default alone would reach nobody who already has the freeze.
    #[test]
    fn a_v0124_config_gets_paint_sync_turned_off_once() {
        let json = r#"{ "modsPath": "/games/MX Bikes", "paintSyncEnabled": true }"#;
        let mut cfg = serde_json::from_str::<AppConfig>(json).unwrap();

        assert!(migrate(&mut cfg), "and the caller is told to write it down");
        assert!(
            !cfg.paint_sync_enabled,
            "the explicit true is overridden once"
        );
        assert_eq!(
            cfg.paint_sync_rev, PAINT_SYNC_REV,
            "and the config is caught up"
        );
    }

    /// And it lands once, not on every read: before `load` wrote the result back, the flip
    /// was re-decided — and "turning paint sync off" re-logged — on every poll, forever.
    #[test]
    fn a_written_back_migration_does_not_run_again() {
        let json = r#"{ "modsPath": "/games/MX Bikes", "paintSyncEnabled": true }"#;
        let mut cfg = serde_json::from_str::<AppConfig>(json).unwrap();
        assert!(migrate(&mut cfg), "the first read has work to do");

        // What `load` writes back, read again the way the next poll reads it.
        let saved = serde_json::to_string(&cfg).unwrap();
        let mut next = serde_json::from_str::<AppConfig>(&saved).unwrap();
        assert!(!migrate(&mut next), "and the read after it has none");
    }

    /// The same one-shot for launch-at-startup, and the same reason it is needed: every
    /// config already out there says `launchAtStartup: true` in so many words, because that
    /// is what the app chose, so moving the default alone would reach nobody.
    #[test]
    fn an_existing_config_gets_launch_at_startup_turned_off_once() {
        let json = r#"{ "modsPath": "/games/MX Bikes", "launchAtStartup": true }"#;
        let mut cfg = serde_json::from_str::<AppConfig>(json).unwrap();

        assert!(migrate(&mut cfg), "and the caller is told to write it down");
        assert!(
            !cfg.launch_at_startup,
            "the explicit true is overridden once"
        );
        assert_eq!(
            cfg.launch_at_startup_rev, LAUNCH_AT_STARTUP_REV,
            "and it is caught up"
        );

        // Read back the way the next poll reads it: the flip lands once, not forever.
        let saved = serde_json::to_string(&cfg).unwrap();
        let mut next = serde_json::from_str::<AppConfig>(&saved).unwrap();
        assert!(!migrate(&mut next), "the read after it has none");
    }

    /// Once. Whoever wants the app waiting for them at login says so and keeps it.
    #[test]
    fn turning_launch_at_startup_back_on_survives_the_next_launch() {
        let mut cfg = AppConfig::default();
        cfg.launch_at_startup = true;
        assert!(
            !migrate(&mut cfg),
            "a caught-up config has nothing to migrate"
        );
        assert!(
            cfg.launch_at_startup,
            "and the setting is left where it was put"
        );
    }

    /// Once. Someone who turns it back on afterwards keeps it — otherwise the setting is
    /// not a setting, it is a switch that resets every launch.
    #[test]
    fn turning_paint_sync_back_on_survives_the_next_launch() {
        let mut cfg = AppConfig::default();
        migrate(&mut cfg);
        cfg.paint_sync_enabled = true;

        let saved = serde_json::to_string(&cfg).unwrap();
        let mut reloaded = serde_json::from_str::<AppConfig>(&saved).unwrap();
        assert!(
            !migrate(&mut reloaded),
            "a caught-up config needs no second write"
        );
        assert!(reloaded.paint_sync_enabled, "their choice stands");
    }

    /// The mxbsecure flag defaults off and is absent from every existing config.
    #[test]
    fn mxbsecure_is_off_by_default() {
        let cfg = serde_json::from_str::<AppConfig>(r#"{ "modsPath": "/x" }"#).unwrap();
        assert!(!cfg.mxbsecure_enabled, "an absent flag means off");
        let on =
            serde_json::from_str::<AppConfig>(r#"{ "modsPath": "/x", "mxbsecureEnabled": true }"#)
                .unwrap();
        assert!(on.mxbsecure_enabled, "and it round-trips when set");
    }

    /// Turning it off has to survive a round trip, or the switch springs back on restart.
    #[test]
    fn paint_sync_stays_off_once_it_is_turned_off() {
        let json = r#"{ "modsPath": "/games/MX Bikes", "paintSyncEnabled": false }"#;
        let cfg = serde_json::from_str::<AppConfig>(json).unwrap();
        assert!(!cfg.paint_sync_enabled);

        let round_tripped =
            serde_json::from_str::<AppConfig>(&serde_json::to_string(&cfg).unwrap()).unwrap();
        assert!(
            !round_tripped.paint_sync_enabled,
            "and it is written back out"
        );
    }

    /// Switching parks the outgoing game's folders and restores the incoming one's, so a
    /// player who set both up once never has to pick them again.
    #[test]
    fn switching_games_parks_and_restores_folders() {
        let mut cfg = AppConfig::default();
        cfg.mods_path = "/mx/mods".into();
        cfg.game_path = "/mx/install".into();

        assert!(
            cfg.switch_game(Game::Gpb),
            "a real switch reports the change"
        );
        assert_eq!(cfg.active_game, Game::Gpb);
        assert_eq!(cfg.mods_path, "", "GP Bikes has nothing saved yet");

        cfg.mods_path = "/gp/mods".into();
        cfg.game_path = "/gp/install".into();

        assert!(cfg.switch_game(Game::Mxb));
        assert_eq!(cfg.mods_path, "/mx/mods", "MX Bikes' folders came back");
        assert_eq!(cfg.game_path, "/mx/install");

        assert!(cfg.switch_game(Game::Gpb));
        assert_eq!(cfg.mods_path, "/gp/mods", "and so did GP Bikes'");
    }

    /// Re-picking the active game must be a no-op, not a round-trip that could clobber
    /// folders the user just edited.
    #[test]
    fn switching_to_the_active_game_changes_nothing() {
        let mut cfg = AppConfig::default();
        cfg.mods_path = "/mx/mods".into();
        assert!(!cfg.switch_game(Game::Mxb));
        assert_eq!(cfg.mods_path, "/mx/mods");
    }

    /// Switching to a title that isn't installed must leave the folder blank, because a
    /// blank folder is what puts the setup screen up. `default_user_dir` happily builds a
    /// path for a game that was never installed, and adopting it left the app pointed at
    /// a folder that doesn't exist — showing a full, empty dashboard instead of asking
    /// where the game is.
    #[test]
    fn a_game_that_isnt_installed_leaves_the_folder_blank() {
        let missing = std::env::temp_dir().join(format!("frost-no-game-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&missing);

        let mut cfg = AppConfig::default();
        cfg.active_game = Game::Gpb;
        // Stand in for `default_user_dir` returning a path that was never created.
        assert!(!missing.is_dir(), "precondition: the folder isn't there");
        assert_eq!(
            Some(missing.clone()).filter(|d| d.is_dir()),
            None,
            "a non-existent default is not adopted",
        );

        // And the real thing: with nothing installed, `finalize` must not invent a path.
        let out = finalize(cfg);
        assert!(
            out.mods_path.is_empty() || Path::new(&out.mods_path).is_dir(),
            "either blank, or a folder that actually exists — got {:?}",
            out.mods_path,
        );
    }

    /// A released build with no knowledge of `activeGame` rewrites `config.json` without
    /// it, leaving folders that belong to one game and no record of which. Defaulting to
    /// MX Bikes there would drive a GP Bikes folder as an MX Bikes one, so the game is
    /// re-derived from the folders.
    #[test]
    fn a_config_stripped_of_its_game_is_recovered_from_the_folders() {
        let mut cfg = AppConfig::default();
        cfg.mods_path = "/Users/x/Documents/PiBoSo/GP Bikes".into();
        assert_eq!(
            infer_game(&cfg),
            Some(Game::Gpb),
            "the user folder names the game"
        );

        cfg.mods_path = "/Users/x/Documents/PiBoSo/MX Bikes".into();
        assert_eq!(infer_game(&cfg), Some(Game::Mxb));

        // Trailing separators and case shouldn't matter.
        cfg.mods_path = "/Users/x/Documents/PiBoSo/gp bikes/".into();
        assert_eq!(infer_game(&cfg), Some(Game::Gpb));
    }

    /// The install folder is the stronger signal, so it wins over a mods folder whose
    /// name says otherwise — that's the moved-mods-folder case.
    #[test]
    fn the_executable_outranks_the_folder_name_when_inferring() {
        let root = std::env::temp_dir().join(format!("frost-infer-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join(crate::game::GPB.exe), b"stub").unwrap();

        let mut cfg = AppConfig::default();
        cfg.game_path = root.to_string_lossy().into_owned();
        cfg.mods_path = "/somewhere/custom/my mods".into();
        assert_eq!(
            infer_game(&cfg),
            Some(Game::Gpb),
            "gpbikes.exe is conclusive"
        );

        let _ = std::fs::remove_dir_all(&root);
    }

    /// Nothing to go on must stay `None` so the caller keeps its existing value rather
    /// than being handed a guess.
    #[test]
    fn inference_gives_up_rather_than_guessing() {
        let mut cfg = AppConfig::default();
        cfg.mods_path = "/somewhere/custom/mods".into();
        assert_eq!(infer_game(&cfg), None);
        assert_eq!(infer_game(&AppConfig::default()), None, "blank config");
    }

    /// Each title resolves its own `Documents\PiBoSo\<game>` folder.
    ///
    /// `default_user_dir` is `None` when the host has no Documents folder to build on —
    /// which is the case on a headless CI runner, where `dirs_next::document_dir()` reads
    /// `~/.config/user-dirs.dirs` and finds nothing. That's a property of the runner, not
    /// a failure, so the assertion is on the *shape* of a path when there is one.
    #[test]
    fn each_game_has_its_own_user_folder() {
        let (Some(mxb), Some(gpb)) = (
            default_user_dir(&crate::game::MXB),
            default_user_dir(&crate::game::GPB),
        ) else {
            return; // no Documents folder on this host — nothing to assert about
        };
        assert!(mxb.ends_with("PiBoSo/MX Bikes"), "{}", mxb.display());
        assert!(gpb.ends_with("PiBoSo/GP Bikes"), "{}", gpb.display());
        assert_ne!(mxb, gpb, "the two titles must not share a folder");
    }

    #[test]
    fn profiles_dir_defaults_to_mods_subfolder() {
        let root = std::env::temp_dir().join(format!("frost-profiles-dir-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("profiles")).unwrap();

        let mut cfg = AppConfig::default();
        cfg.mods_path = root.to_string_lossy().into_owned();
        assert_eq!(cfg.profiles_dir(), root.join("profiles"));

        let _ = std::fs::remove_dir_all(&root);
    }

    /// Picking `…/MX Bikes/mods` instead of `…/MX Bikes` — the folder one level down, and
    /// the one a player is far more likely to have open when the picker appears.
    #[test]
    fn finalize_climbs_out_of_the_mods_folder() {
        let root = std::env::temp_dir().join(format!("frost-climb-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let game = root.join("MX Bikes");
        std::fs::create_dir_all(game.join("mods").join("bikes")).unwrap();
        std::fs::create_dir_all(game.join("profiles")).unwrap();

        let mut cfg = AppConfig::default();
        cfg.mods_path = game.join("mods").to_string_lossy().into_owned();
        let out = finalize(cfg);
        assert_eq!(Path::new(&out.mods_path), game);

        // The sibling `profiles` folder is just as easy to select by mistake.
        let mut cfg = AppConfig::default();
        cfg.mods_path = game.join("profiles").to_string_lossy().into_owned();
        let (normalized, reason) = normalize_selected_game_folder(&cfg.mods_path).unwrap();
        assert_eq!(normalized, game);
        assert_eq!(reason, "profiles-subfolder");
        assert_eq!(Path::new(&finalize(cfg).mods_path), game);

        // Case must not matter under Proton or on a case-sensitive macOS volume.
        let upper = root.join("MX Bikes Upper");
        std::fs::create_dir_all(upper.join("Profiles")).unwrap();
        let (normalized, reason) = normalize_selected_game_folder(
            &upper.join("Profiles").to_string_lossy(),
        )
        .unwrap();
        assert_eq!(normalized, upper);
        assert_eq!(reason, "profiles-subfolder");

        // A tree under any other name climbs too, as long as the folder above it is
        // really the game's — `profiles/` is what says so.
        let odd = root.join("MX Bikes 2");
        std::fs::create_dir_all(odd.join("Mods_backup").join("tracks")).unwrap();
        std::fs::create_dir_all(odd.join("profiles")).unwrap();
        let mut cfg = AppConfig::default();
        cfg.mods_path = odd.join("Mods_backup").to_string_lossy().into_owned();
        assert_eq!(Path::new(&finalize(cfg).mods_path), odd);

        let _ = std::fs::remove_dir_all(&root);
    }

    /// The case this whole resolver exists for: `mxbikes.ini` puts the mods tree on its own
    /// at `C:\mods`, and the folder above it is the drive root. Climbing there used to
    /// rewrite the pick to `C:\`, which then had the app writing `mxbapp_disabled` to a
    /// folder that needs admin and handing FrostMod a mods folder that isn't there.
    ///
    /// The pick must survive exactly as given, and resolve to itself.
    #[test]
    fn a_relocated_mods_tree_is_kept_not_climbed_out_of() {
        let root = std::env::temp_dir().join(format!("frost-reloc-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        // Stands in for `C:\mods`: a mods tree whose parent is not a game folder.
        let tree = root.join("mods");
        std::fs::create_dir_all(tree.join("rider").join("helmets")).unwrap();
        std::fs::create_dir_all(tree.join("tracks")).unwrap();

        let mut cfg = AppConfig::default();
        cfg.mods_path = tree.to_string_lossy().into_owned();
        let out = finalize(cfg);
        assert_eq!(Path::new(&out.mods_path), tree, "the pick is kept as-is");

        // ...and every content lookup lands inside it rather than in a `mods` child.
        assert_eq!(crate::library::mods_root(&out.mods_path), tree);
        assert_eq!(
            crate::library::mods_subdir(&out.mods_path, "mods/rider"),
            tree.join("rider"),
        );

        // A tree that hasn't had anything installed into it yet is recognised by name
        // alone — otherwise a freshly relocated folder can't be picked at all.
        let empty = root.join("elsewhere").join("mods");
        std::fs::create_dir_all(&empty).unwrap();
        let mut cfg = AppConfig::default();
        cfg.mods_path = empty.to_string_lossy().into_owned();
        assert_eq!(Path::new(&finalize(cfg).mods_path), empty);

        let _ = std::fs::remove_dir_all(&root);
    }

    /// The right folder must survive untouched, including the one case that looks like the
    /// wrong one: a game folder that is itself *named* `mods`.
    #[test]
    fn finalize_leaves_the_game_folder_alone() {
        let root = std::env::temp_dir().join(format!("frost-noclimb-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for game in [root.join("MX Bikes"), root.join("mods")] {
            std::fs::create_dir_all(game.join("mods").join("bikes")).unwrap();
            std::fs::create_dir_all(game.join("profiles")).unwrap();
            let mut cfg = AppConfig::default();
            cfg.mods_path = game.to_string_lossy().into_owned();
            assert_eq!(
                Path::new(&finalize(cfg).mods_path),
                game,
                "{}",
                game.display()
            );
        }
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn profiles_dir_uses_override_when_set() {
        let mut cfg = AppConfig::default();
        cfg.mods_path = "/games/mxb".into();
        cfg.profiles_path = "/other/drive/profiles".into();
        assert_eq!(cfg.profiles_dir(), PathBuf::from("/other/drive/profiles"));
    }

    /// The `mxbikes.ini` split-layout case: mods on another drive, profiles still in
    /// `Documents`. The primary folder doesn't exist, so the stock one takes over —
    /// but only then, and only if it's really there.
    #[test]
    fn profiles_dir_falls_back_to_the_stock_folder_when_the_mods_one_is_missing() {
        let root = std::env::temp_dir().join(format!("frost-profiles-fb-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let relocated = root.join("A/MX Bikes/profiles");
        let stock = root.join("Documents/PiBoSo/MX Bikes/profiles");
        std::fs::create_dir_all(&stock).unwrap();

        // Primary missing, fallback present → fallback.
        assert_eq!(
            resolve_profiles_dir(relocated.clone(), || Some(stock.clone())),
            stock
        );

        // Primary present → it wins, and the fallback isn't even worked out.
        std::fs::create_dir_all(&relocated).unwrap();
        assert_eq!(
            resolve_profiles_dir(relocated.clone(), || {
                panic!("fallback must not be consulted when the primary is there")
            }),
            relocated
        );

        // Neither exists → keep the primary, so the UI names the folder they picked.
        let nowhere = root.join("gone/profiles");
        assert_eq!(
            resolve_profiles_dir(nowhere.clone(), || Some(root.join("also-gone"))),
            nowhere
        );
        assert_eq!(resolve_profiles_dir(nowhere.clone(), || None), nowhere);

        let _ = std::fs::remove_dir_all(&root);
    }

    /// Picking `…\MX Bikes\mods` on an install the game has never run: no `profiles/`
    /// inside the tree to find, and none in `Documents` either, but the right folder is
    /// one level up and about to be written. Without this step the app pointed at a
    /// profiles folder on the wrong drive entirely.
    #[test]
    fn profiles_are_found_beside_a_mods_tree() {
        let root =
            std::env::temp_dir().join(format!("frost-profiles-beside-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let game = root.join("D_Games").join("MX Bikes");
        std::fs::create_dir_all(game.join("mods").join("bikes")).unwrap();
        std::fs::create_dir_all(game.join("profiles").join("Player")).unwrap();

        let mut cfg = AppConfig::default();
        cfg.mods_path = game.join("mods").to_string_lossy().into_owned();
        assert_eq!(cfg.profiles_dir(), game.join("profiles"));

        // A tree with no usable parent (the `C:\mods` shape) must not reach for a
        // drive-root `profiles` — it falls through to the stock folder instead.
        let mut cfg = AppConfig::default();
        cfg.mods_path = root.join("mods").to_string_lossy().into_owned();
        std::fs::create_dir_all(root.join("mods").join("tracks")).unwrap();
        assert_ne!(cfg.profiles_dir(), root.join("profiles"));

        let _ = std::fs::remove_dir_all(&root);
    }

    /// `mxbikes.ini`'s `[mods] folder` is the game's own answer to "where is my content",
    /// and for a split setup it is the *only* one — auto-detection lands on
    /// `Documents\PiBoSo\MX Bikes` because `profiles/` is there, then finds no `mods`
    /// child and comes up empty with no explanation.
    #[test]
    fn a_relocated_mods_folder_is_read_out_of_the_games_ini() {
        let root = std::env::temp_dir().join(format!("frost-ini-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let install = root.join("Steam").join("MX Bikes");
        let user = root.join("Documents").join("PiBoSo").join("MX Bikes");
        let tree = root.join("mods");
        std::fs::create_dir_all(&install).unwrap();
        std::fs::create_dir_all(user.join("profiles")).unwrap();
        std::fs::create_dir_all(tree.join("rider")).unwrap();
        std::fs::write(
            install.join("mxbikes.ini"),
            format!(
                "[master]\nserver = master.mx-bikes.com:54200\n\n[mods]\nfolder = {}\n",
                tree.display()
            ),
        )
        .unwrap();

        let mut cfg = AppConfig::default();
        cfg.mods_path = user.to_string_lossy().into_owned();
        cfg.game_path = install.to_string_lossy().into_owned();
        let out = finalize(cfg);

        assert_eq!(Path::new(&out.mods_path), tree, "the ini's folder wins");
        // ...and profiles, which don't move with it, are pinned to where they stayed.
        assert_eq!(out.profiles_dir(), user.join("profiles"));

        let _ = std::fs::remove_dir_all(&root);
    }

    /// A folder that already has content in it is never second-guessed, however the ini
    /// reads — someone who moved back, or who runs two setups, keeps what they picked.
    #[test]
    fn the_ini_never_overrides_a_folder_that_already_has_mods() {
        let root = std::env::temp_dir().join(format!("frost-ini-keep-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let user = root.join("MX Bikes");
        let tree = root.join("elsewhere").join("mods");
        std::fs::create_dir_all(user.join("mods").join("bikes")).unwrap();
        std::fs::create_dir_all(user.join("profiles")).unwrap();
        std::fs::create_dir_all(tree.join("tracks")).unwrap();
        std::fs::write(
            user.join("mxbikes.ini"),
            format!("[mods]\nfolder = {}\n", tree.display()),
        )
        .unwrap();

        let mut cfg = AppConfig::default();
        cfg.mods_path = user.to_string_lossy().into_owned();
        assert_eq!(Path::new(&finalize(cfg).mods_path), user);

        let _ = std::fs::remove_dir_all(&root);
    }

    /// The section layout is read off the binary's string table rather than any published
    /// spec, so the parser is forgiving — and everything it returns is checked against the
    /// filesystem before it's used, which is what makes forgiving safe.
    /// A library whose app manifest names a folder other than the stock one is still found,
    /// and a folder without the executable never counts as the install.
    #[test]
    fn the_app_manifest_names_the_install_folder() {
        let acf = "\"AppState\"\n{\n\t\"appid\"\t\t\"655500\"\n\t\"installdir\"\t\t\"MX Bikes Beta\"\n}\n";
        assert_eq!(parse_acf_installdir(acf), Some("MX Bikes Beta".into()));
        assert_eq!(parse_acf_installdir("\"AppState\" {}"), None);

        let root = std::env::temp_dir().join(format!("frost-acf-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let steamapps = root.join("steamapps");
        let dir = steamapps.join("common").join("MX Bikes Beta");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(steamapps.join("appmanifest_655500.acf"), acf).unwrap();
        let game = crate::game::Game::Mxb.profile();
        assert_eq!(install_in_library(&root, game), Some(dir.clone()));
        // No manifest: the stock folder name, when it is there.
        std::fs::remove_file(steamapps.join("appmanifest_655500.acf")).unwrap();
        assert_eq!(install_in_library(&root, game), None);
        let stock = steamapps.join("common").join("MX Bikes");
        std::fs::create_dir_all(&stock).unwrap();
        assert_eq!(install_in_library(&root, game), Some(stock));
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The copy Steam starts is the one its manifest names — never a stock-named folder left
    /// behind in another library, and nothing when two libraries both claim the game.
    #[test]
    fn the_copy_steam_starts_is_the_one_with_the_manifest() {
        let root = std::env::temp_dir().join(format!("frost-steamcopy-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let game = crate::game::Game::Mxb.profile();
        let acf = "\"AppState\"\n{\n\t\"appid\"\t\t\"655500\"\n\t\"installdir\"\t\t\"MX Bikes\"\n}\n";
        let copy = |lib: &Path, manifest: bool| {
            let steamapps = lib.join("steamapps");
            let dir = steamapps.join("common").join("MX Bikes");
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join("mxbikes.exe"), b"MZ").unwrap();
            if manifest {
                std::fs::write(steamapps.join("appmanifest_655500.acf"), acf).unwrap();
            }
            dir
        };
        let steam = root.join("Program Files (x86)").join("Steam");
        let old = root.join("SteamLibrary");
        let running = copy(&steam, true);
        copy(&old, false);
        // The old library comes first and has the stock folder with the exe: still not it.
        let libs = vec![old.clone(), steam.clone(), PathBuf::from(steam.to_string_lossy().to_uppercase())];
        assert_eq!(steam_manifest_install_in(&libs, game), Some(running));
        // Both libraries claiming the game: no answer rather than a guess.
        copy(&old, true);
        assert_eq!(steam_manifest_install_in(&libs, game), None);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn parses_the_mods_folder_out_of_a_piboso_ini() {
        let ini = b"; comment\n[master]\nserver = master.mx-bikes.com:54200\n\n[mods]\nfolder = C:\\mods   ; where my stuff is\n";
        assert_eq!(parse_ini_mods_folder(ini), Some("C:\\mods".to_string()));

        // Quoted, and a bare `mods =` outside any section.
        assert_eq!(
            parse_ini_mods_folder(b"[mods]\nfolder = \"D:\\My Mods\"\n"),
            Some("D:\\My Mods".to_string()),
        );
        assert_eq!(
            parse_ini_mods_folder(b"mods = E:\\stuff\n"),
            Some("E:\\stuff".to_string())
        );

        // A `folder` key belonging to some other section is not ours.
        assert_eq!(
            parse_ini_mods_folder(b"[replay]\nfolder = C:\\replays\n"),
            None
        );
        // Nothing to say, an empty value, and a non-UTF-8 file must all be survivable.
        assert_eq!(parse_ini_mods_folder(b"[mods]\nfolder =\n"), None);
        assert_eq!(parse_ini_mods_folder(b""), None);
        assert_eq!(
            parse_ini_mods_folder(b"[mods]\nfolder = C:\\mods\xe9\n"),
            Some("C:\\modsé".to_string()),
            "Windows-1252, like every other file these games write",
        );
    }

    /// The master list drives the server browser, so its order and its bounds matter: the
    /// game reads `server`, `server2` … `server10` in that order and tries each in turn.
    #[test]
    fn parses_the_master_servers_out_of_a_piboso_ini() {
        // One server, the stock file.
        assert_eq!(
            parse_master_servers(
                b"[master]\nserver = master.mx-bikes.com:54200\n\n[mods]\nfolder = C:\\mods\n"
            ),
            vec!["master.mx-bikes.com:54200".to_string()],
        );

        // Several, returned in game order even when the file lists them out of order.
        assert_eq!(
            parse_master_servers(b"[master]\nserver2 = b:2\nserver = a:1\nserver10 = j:10\n"),
            vec!["a:1".to_string(), "b:2".to_string(), "j:10".to_string()],
        );

        // A `server` key outside `[master]`, an empty value, and a non-numbered stray are all
        // ignored; nothing to read yields nothing (the caller falls back to the default).
        assert_eq!(
            parse_master_servers(b"[net]\nserver = elsewhere:1\n"),
            Vec::<String>::new()
        );
        assert_eq!(
            parse_master_servers(b"[master]\nserver =\n"),
            Vec::<String>::new()
        );
        assert_eq!(
            parse_master_servers(b"[master]\nserverfoo = x:1\n"),
            Vec::<String>::new()
        );
        assert_eq!(parse_master_servers(b""), Vec::<String>::new());
    }

    /// A value that doesn't resolve to a real mods tree is thrown away rather than
    /// adopted, so a misread key or a stale path costs nothing.
    #[test]
    fn an_ini_pointing_nowhere_is_ignored() {
        let root = std::env::temp_dir().join(format!("frost-ini-bad-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let install = root.join("install");
        std::fs::create_dir_all(&install).unwrap();
        std::fs::write(install.join("mxbikes.ini"), "[mods]\nfolder = Z:\\gone\n").unwrap();
        let gone = install.to_string_lossy().into_owned();
        assert_eq!(ini_mods_folder(&crate::game::MXB, &gone, ""), None);

        // A folder that exists but holds nothing of ours is not a mods tree either.
        let bare = root.join("bare");
        std::fs::create_dir_all(&bare).unwrap();
        std::fs::write(
            install.join("mxbikes.ini"),
            format!("[mods]\nfolder = {}\n", bare.display()),
        )
        .unwrap();
        assert_eq!(ini_mods_folder(&crate::game::MXB, &gone, ""), None);

        let _ = std::fs::remove_dir_all(&root);
    }

    /// Derived from the executable so a new `GameProfile` can't forget it.
    #[test]
    fn each_game_looks_for_its_own_ini() {
        assert_eq!(game_ini_name(&crate::game::MXB), "mxbikes.ini");
        assert_eq!(game_ini_name(&crate::game::GPB), "gpbikes.ini");
    }

    #[test]
    fn only_a_real_mx_bikes_folder_is_adopted_automatically() {
        let root = std::env::temp_dir().join(format!("frost-config-detect-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();

        assert!(!looks_like_mods_dir(""));
        assert!(!looks_like_mods_dir(&root.join("nope").to_string_lossy()));

        // The folder exists but holds nothing of ours — don't assume it's the one.
        let bare = root.join("bare");
        std::fs::create_dir_all(&bare).unwrap();
        assert!(!looks_like_mods_dir(&bare.to_string_lossy()));

        // `profiles/` (the game writes it) or `mods/` (we do) makes it recognizable.
        let played = root.join("played");
        std::fs::create_dir_all(played.join("profiles")).unwrap();
        assert!(looks_like_mods_dir(&played.to_string_lossy()));

        let modded = root.join("modded");
        std::fs::create_dir_all(modded.join("mods")).unwrap();
        assert!(looks_like_mods_dir(&modded.to_string_lossy()));

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn older_configs_keep_their_settings_and_default_the_new_flags() {
        // A config written before the intro flags existed must still load — a parse
        // failure now makes the app re-detect and overwrite it.
        let cfg: AppConfig = serde_json::from_str(
            r#"{"modsPath":"C:\\MXB","gamePath":"C:\\Steam\\MX Bikes","runInBackground":false}"#,
        )
        .expect("older config still parses");
        assert_eq!(cfg.mods_path, "C:\\MXB");
        assert_eq!(cfg.game_path, "C:\\Steam\\MX Bikes");
        assert!(!cfg.run_in_background);
        assert!(
            !cfg.launch_at_startup,
            "unset fields fall back to the defaults"
        );
        assert!(!cfg.welcome_seen);
        assert!(!cfg.tour_done);
        assert!(
            cfg.seen_version.is_empty(),
            "a config from before the showcase has nothing stamped, so the newest one is due",
        );
    }

    /// The retired default was Discord's mute toggle, so an install still carrying it
    /// has an overlay that silently never binds.
    #[test]
    fn the_retired_default_hotkey_moves_to_the_current_one() {
        let mut cfg = AppConfig::default();
        cfg.overlay_hotkey = "CommandOrControl+Shift+M".into();
        assert!(
            migrate(&mut cfg),
            "and the move is written down rather than redone"
        );
        assert_eq!(cfg.overlay_hotkey, DEFAULT_OVERLAY_HOTKEY);
    }

    /// Coach and MXB App shared one combo; the split must hand both the one they had.
    #[test]
    fn the_shared_hotkey_is_copied_to_coach_on_migration() {
        let mut cfg: AppConfig = serde_json::from_str(r#"{"overlayHotkey":"Alt+F1"}"#).unwrap();
        assert_eq!(cfg.coach_overlay_hotkey, None);
        assert!(migrate(&mut cfg), "and the copy is written down");
        assert_eq!(cfg.coach_overlay_hotkey.as_deref(), Some("Alt+F1"));
        assert_eq!(cfg.overlay_hotkey, "Alt+F1");
        assert!(!migrate(&mut cfg), "once");
    }

    #[test]
    fn a_coach_hotkey_already_chosen_is_not_overwritten_by_migration() {
        let mut cfg: AppConfig =
            serde_json::from_str(r#"{"overlayHotkey":"Alt+F1","coachOverlayHotkey":"Alt+F2"}"#).unwrap();
        migrate(&mut cfg);
        assert_eq!(cfg.coach_overlay_hotkey.as_deref(), Some("Alt+F2"));
    }

    /// Coach seeds its own key into a config it doesn't own, from the shared one, once.
    #[test]
    fn coach_seeds_its_own_hotkey_from_the_shared_one_once() {
        let dir = std::env::temp_dir().join(format!("mxb-seed-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("config.json");
        std::fs::write(&path, r#"{"overlayHotkey":"Alt+F1","someFutureField":1}"#).unwrap();
        seed_coach_hotkey_at(&path).unwrap();
        let v: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        assert_eq!(v["coachOverlayHotkey"], "Alt+F1");
        assert_eq!(v["overlayHotkey"], "Alt+F1");
        assert_eq!(v["someFutureField"], 1);
        std::fs::write(&path, r#"{"overlayHotkey":"Alt+F3","coachOverlayHotkey":"Alt+F2"}"#).unwrap();
        seed_coach_hotkey_at(&path).unwrap();
        let v: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        assert_eq!(v["coachOverlayHotkey"], "Alt+F2", "a chosen key is never reseeded");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The bug: Coach's patch wrote the one shared key, so it moved MXB App's too.
    #[test]
    fn patching_the_coach_hotkey_on_disk_leaves_the_app_hotkey_unchanged() {
        let dir = std::env::temp_dir().join(format!("mxb-patch-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("config.json");
        std::fs::write(&path, r#"{"overlayHotkey":"Alt+F1","coachOverlayHotkey":"Alt+F1"}"#).unwrap();
        let mut keys = serde_json::Map::new();
        keys.insert("coachOverlayHotkey".into(), serde_json::json!("Alt+F2"));
        patch_file(&path, keys).unwrap();
        let cfg: AppConfig = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        assert_eq!(cfg.coach_overlay_hotkey.as_deref(), Some("Alt+F2"));
        assert_eq!(cfg.overlay_hotkey, "Alt+F1");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_hotkey_the_player_picked_survives_migration() {
        let mut cfg = AppConfig::default();
        cfg.overlay_hotkey = "Alt+F1".into();
        migrate(&mut cfg);
        assert_eq!(cfg.overlay_hotkey, "Alt+F1");
    }

    /// Blank means "use the default" (see `overlay::hotkey_of`) — filling it in here
    /// would turn a follow-the-default config into a pinned one.
    #[test]
    fn a_blank_hotkey_is_left_blank() {
        let mut cfg = AppConfig::default();
        cfg.overlay_hotkey = String::new();
        migrate(&mut cfg);
        assert!(cfg.overlay_hotkey.is_empty());
    }

    #[test]
    fn corrupt_config_is_an_error_not_an_empty_config() {
        assert!(serde_json::from_str::<AppConfig>(r#"{"modsPath":"C:\\MX"#).is_err());
    }

    #[test]
    fn parses_library_paths_from_vdf() {
        let vdf = r#"
"libraryfolders"
{
    "0"
    {
        "path"        "C:\\Program Files (x86)\\Steam"
    }
    "1"
    {
        "path"        "D:\\SteamLibrary"
    }
}
"#;
        assert_eq!(
            parse_library_paths(vdf),
            vec![
                "C:\\Program Files (x86)\\Steam".to_string(),
                "D:\\SteamLibrary".to_string(),
            ]
        );
    }
}

#[cfg(test)]
mod prefix_paths_tests {
    use super::*;

    /// A Proton prefix laid out the way Steam actually makes one, checked through the
    /// same `looks_like_mods_dir` gate detection uses. Runs on every OS: the layout is
    /// what's under test, not the host.
    #[test]
    fn recognises_a_proton_prefix_layout() {
        let root = std::env::temp_dir().join(format!("frost-proton-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let mods = root
            .join("steamapps/compatdata")
            .join(crate::game::MXB.steam_appid)
            .join("pfx/drive_c/users/steamuser/Documents/PiBoSo/MX Bikes");
        std::fs::create_dir_all(mods.join("mods").join("bikes")).unwrap();
        std::fs::create_dir_all(mods.join("profiles")).unwrap();

        assert!(
            looks_like_mods_dir(&mods.to_string_lossy()),
            "the prefix's MX Bikes folder is a valid mods dir"
        );
        // And the path the app builds from a library root matches where Steam put it.
        let built = root
            .join("steamapps")
            .join("compatdata")
            .join(crate::game::MXB.steam_appid)
            .join("pfx/drive_c/users/steamuser/Documents/PiBoSo/MX Bikes");
        assert_eq!(built, mods);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn prefix_detection_never_runs_on_windows() {
        // On Windows the game is native and writes to the real Documents folder, so the
        // prefix probe must never hijack detection there.
        if cfg!(windows) {
            assert!(detect_prefix_mods_path(&crate::game::MXB).is_none());
        }
    }

    /// A CrossOver bottle's user folder, found without being told which Windows user
    /// built it — `crossover` here, `steamuser` under Proton, a login name under Wine.
    #[test]
    fn finds_the_user_folder_in_a_bottle_whatever_the_windows_user_is_called() {
        let root = std::env::temp_dir().join(format!("frost-bottle-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let users = root.join("drive_c/users");
        // A user with nothing in it must not be mistaken for the one that has the game.
        std::fs::create_dir_all(users.join("Public")).unwrap();
        let mods = users.join("crossover/Documents/PiBoSo/MX Bikes");
        std::fs::create_dir_all(mods.join("mods").join("bikes")).unwrap();
        std::fs::create_dir_all(mods.join("profiles")).unwrap();

        assert_eq!(
            mods_dir_in_prefix(&root, &crate::game::MXB).map(PathBuf::from),
            Some(mods)
        );
        // Wrong title: GP Bikes isn't in this bottle.
        assert!(mods_dir_in_prefix(&root, &crate::game::GPB).is_none());
        // Not a prefix at all.
        assert!(mods_dir_in_prefix(&root.join("nope"), &crate::game::MXB).is_none());

        let _ = std::fs::remove_dir_all(&root);
    }
}
