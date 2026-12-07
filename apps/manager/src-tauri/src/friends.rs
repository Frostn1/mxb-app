//! Friends: who is on your list, and telling them where you are.
//!
//! The control plane keeps the list and the presence (`control-plane/src/friends.ts`); this
//! side does two things it cannot. It reads the server name out of FrostMod's session block
//! and heartbeats it, and it proxies the panel's calls so the session token never reaches the
//! webview.
//!
//! ## Presence is a promise to the rider
//!
//! It is on by default for anyone who has an account, and `friends_presence` turns it off in
//! one switch. Off, nothing is sent, and a row already stored is deleted at once. The control
//! plane also has its own "hide my presence" for the same purpose; this is the local half, so
//! the app can stop reporting without a round trip.
//!
//! Only a server *name* is certain: FrostMod publishes it for every online session. An address
//! is known only when this app launched the game itself, and is attached only while the session
//! is still on the server that launch went to.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use std::time::Duration;
use std::{path::Path, path::PathBuf};

use base64::{engine::general_purpose::STANDARD, Engine as _};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tauri::AppHandle;

use crate::modelsync::RiderModels;
use crate::paintroom::RoomRider;
use crate::paintsync::{client, control_plane, PaintEntry};
use crate::voice::gamesession::Reader;
use crate::voice::session::room_key;

/// How often presence is reported. The control plane lets a report go stale after two minutes.
const BEAT: Duration = Duration::from_secs(30);

/// The address of the last server this app launched into, and the server name it turned out to
/// be once FrostMod reported one.
struct JoinNote {
    address: String,
    name: Option<String>,
}

static LAST_JOIN: Mutex<Option<JoinNote>> = Mutex::new(None);
static PAINT_THUMBS: OnceLock<Mutex<HashMap<String, String>>> = OnceLock::new();

/// Remember where this app just sent the game, so a heartbeat can carry the address too.
pub fn note_join(address: &str) {
    if let Ok(mut note) = LAST_JOIN.lock() {
        *note = Some(JoinNote { address: address.trim().to_string(), name: None });
    }
}

/// The remembered address, if the session is still on the server the launch reached.
///
/// The first session seen after a launch binds the address to that server's name. A later
/// session under another name means the rider moved on inside the game, and the address no
/// longer describes where they are, so it is dropped rather than guessed at.
fn address_for(server_name: &str) -> Option<String> {
    let mut guard = LAST_JOIN.lock().ok()?;
    let note = guard.as_mut()?;
    let key = room_key(server_name);
    match &note.name {
        None => note.name = Some(key),
        Some(bound) if *bound != key => {
            *guard = None;
            return None;
        }
        Some(_) => {}
    }
    guard.as_ref().map(|n| n.address.clone())
}

/// Forget the launch once there is no session, so the next one starts clean.
fn forget_join() {
    if let Ok(mut note) = LAST_JOIN.lock() {
        *note = None;
    }
}

/// The standing reporter. Call once, from `setup`.
pub fn start(app: &AppHandle) {
    static STARTED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    if STARTED.swap(true, std::sync::atomic::Ordering::SeqCst) {
        return;
    }
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let reader = Reader::default();
        // Whether the control plane currently holds a row for us, so a quiet app sends nothing.
        let mut reporting = false;
        loop {
            tokio::time::sleep(BEAT).await;
            let cfg = crate::config::load_or_detect(&app).unwrap_or_default();
            let token = cfg.cp_token.trim().to_string();
            let session = if cfg.friends_presence && !token.is_empty() {
                reader.read().filter(|s| s.on_a_server())
            } else {
                None
            };

            let Some(session) = session else {
                forget_join();
                if reporting && !token.is_empty() {
                    match send(&token, "DELETE", "/v1/friends/presence", None).await {
                        Ok(_) => reporting = false,
                        Err(e) => log::debug!("[friends] couldn't clear presence: {e}"),
                    }
                }
                continue;
            };

            let body = json!({
                "serverName": session.server_name.trim(),
                "address": address_for(&session.server_name),
                "track": Some(session.track_id.trim()).filter(|t| !t.is_empty()),
                "riders": u8::try_from(session.riders.len()).ok(),
            });
            match send(&token, "PUT", "/v1/friends/presence", Some(body)).await {
                Ok(_) => reporting = true,
                Err(e) => log::debug!("[friends] presence report failed: {e}"),
            }
        }
    });
}

/// One authenticated call to the control plane. A refusal comes back as the server's own
/// `error` sentence, which the panel shows as it is.
async fn send(token: &str, method: &str, path: &str, body: Option<Value>) -> Result<Value, String> {
    let client = client().map_err(|e| format!("{e:#}"))?;
    let url = format!("{}{}", control_plane(), path);
    let request = match method {
        "GET" => client.get(url),
        "PUT" => client.put(url),
        "POST" => client.post(url),
        "DELETE" => client.delete(url),
        other => return Err(format!("unsupported method {other}")),
    }
    .bearer_auth(token);
    let request = match body {
        Some(body) => request.json(&body),
        None => request,
    };
    let response = request.send().await.map_err(|e| format!("{e:#}"))?;
    let status = response.status();
    let text = response.text().await.unwrap_or_default();
    let parsed: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
    if status.is_success() {
        return Ok(parsed);
    }
    crate::gate::note_refusal(status.as_u16(), None);
    Err(parsed
        .get("error")
        .and_then(Value::as_str)
        .map(str::to_string)
        .unwrap_or_else(|| format!("friends request failed ({status})")))
}

/// The panel's calls. The account is claimed here if the app does not have one yet, which is
/// the same silent claim voice and the server queue make.
async fn call(app: &AppHandle, method: &str, path: &str, body: Option<Value>) -> Result<Value, String> {
    let cfg = crate::config::load_or_detect(app).unwrap_or_default();
    let token = crate::voice::signal::account(app, &cfg).await?;
    send(&token, method, path, body).await
}

fn account_path(account_id: &str) -> Result<String, String> {
    if account_id.is_empty()
        || !account_id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    {
        return Err("that isn't an account".into());
    }
    Ok(format!("/v1/friends/{account_id}/profile"))
}

fn profile_path(account_id: &str) -> Result<String, String> {
    if account_id == "me" {
        Ok("/v1/friends/me/profile".into())
    } else {
        account_path(account_id)
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct FriendProfile {
    rider_name: String,
    loadout: FriendLoadout,
}

#[derive(Debug, Deserialize)]
struct FriendLoadout {
    #[serde(default)]
    bikes: Vec<FriendBike>,
    models: Option<RiderModels>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct FriendBike {
    bike_id: String,
    #[serde(default)]
    paints: Vec<PaintEntry>,
}

fn parse_profile(value: Value) -> Result<FriendProfile, String> {
    serde_json::from_value(value).map_err(|e| format!("bad friend profile: {e}"))
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncPaintsOutcome {
    installed: usize,
    skipped: usize,
}

#[derive(Debug, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct LocalModels {
    bikes: Vec<LocalBike>,
    rider: Option<String>,
    helmet: Option<String>,
    boots: Option<String>,
    rider_name: Option<String>,
    helmet_name: Option<String>,
    boots_name: Option<String>,
    helmet_paint: Option<String>,
    suit_paint: Option<String>,
    boots_paint: Option<String>,
    gloves_paint: Option<String>,
    goggles_paint: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct LocalBike {
    bike_id: String,
    model_source: Option<String>,
    paint_paths: Vec<String>,
    paint_name: Option<String>,
}

fn viewer_dir(path: PathBuf) -> Option<String> {
    (path.is_dir() && !mxb_core::securesource::is_secured(&path))
        .then(|| path.to_string_lossy().into_owned())
}

fn local_bike_dir(cfg: &crate::config::AppConfig, bike_id: &str) -> Option<String> {
    let bike_id = bike_id.trim();
    if bike_id.is_empty()
        || matches!(bike_id, "." | "..")
        || bike_id.contains('/')
        || bike_id.contains('\\')
        || bike_id.chars().any(char::is_control)
    {
        return None;
    }
    viewer_dir(crate::library::mods_subdir(
        &cfg.mods_path,
        &format!("mods/bikes/{bike_id}"),
    ))
    // Most bikes are installed packed: `mods/bikes/<id>.pkz` is the same bike as the folder.
    .or_else(|| {
        let packed = crate::library::mods_subdir(&cfg.mods_path, &format!("mods/bikes/{bike_id}.pkz"));
        (packed.is_file() && !mxb_core::securesource::is_secured(&packed))
            .then(|| packed.to_string_lossy().into_owned())
    })
}

fn matching_gear(mods: &Path, part: &str, area: &str, wanted: Option<&str>) -> Option<String> {
    let wanted = wanted?;
    let dir = mods.join("rider").join(area);
    std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .map(|entry| entry.path())
        .find(|path| {
            path.is_dir()
                && !mxb_core::securesource::is_secured(path)
                && crate::modelsync::gear_id(part, path).as_deref() == Some(wanted)
        })
        .map(|path| path.to_string_lossy().into_owned())
}

fn basename(path: Option<&str>) -> Option<String> {
    Path::new(path?).file_name()?.to_str().map(str::to_string)
}

fn local_paint(mods: &Path, paints: &[PaintEntry], slot: &str) -> Option<(String, String)> {
    let path = paints
        .iter()
        .find(|paint| paint.slot == slot)
        .and_then(|paint| crate::paintsync::safe_dest(mods, &paint.rel_dest))?;
    if !path.is_file() || mxb_core::securesource::is_secured(&path) {
        return None;
    }
    let name = path.file_stem()?.to_str()?.to_string();
    Some((path.to_string_lossy().into_owned(), name))
}

fn first_local_paint(profile: &FriendProfile, mods: &Path, slot: &str) -> Option<String> {
    profile
        .loadout
        .bikes
        .iter()
        .find_map(|bike| local_paint(mods, &bike.paints, slot).map(|(_, name)| name))
}

/// The image types a thumbnail may be, from the response's `Content-Type`.
fn thumb_kind(content_type: Option<&str>) -> Option<&'static str> {
    match content_type?.split(';').next()?.trim() {
        "image/png" => Some("image/png"),
        "image/svg+xml" => Some("image/svg+xml"),
        _ => None,
    }
}

/// The installed gear folder a friend's paint for `slot` lives in (`rider/<area>/<name>/...`),
/// for a friend whose app didn't share model ids. Not secured, and only if it is here.
fn gear_from_paint(profile: &FriendProfile, mods: &Path, slot: &str, area: &str) -> Option<String> {
    profile.loadout.bikes.iter().flat_map(|bike| &bike.paints).find_map(|paint| {
        if paint.slot != slot {
            return None;
        }
        let mut parts = paint.rel_dest.split('/');
        if parts.next()? != "rider" || parts.next()? != area {
            return None;
        }
        let name = parts.next()?;
        if name.is_empty() || matches!(name, "." | "..") || name.contains('\\') {
            return None;
        }
        let dir = mods.join("rider").join(area).join(name);
        (dir.is_dir() && !mxb_core::securesource::is_secured(&dir)).then(|| dir.to_string_lossy().into_owned())
    })
}

fn local_models(cfg: &crate::config::AppConfig, profile: &FriendProfile) -> LocalModels {
    let mods = crate::library::mods_root(&cfg.mods_path);
    let bikes = profile
        .loadout
        .bikes
        .iter()
        .map(|bike| {
            let paint_name = local_paint(&mods, &bike.paints, "paint").map(|(_, name)| name);
            LocalBike {
                bike_id: bike.bike_id.clone(),
                model_source: local_bike_dir(cfg, &bike.bike_id),
                paint_paths: bike
                    .paints
                    .iter()
                    .filter_map(|paint| crate::paintsync::safe_dest(&mods, &paint.rel_dest))
                    .filter(|path| path.is_file() && !mxb_core::securesource::is_secured(path))
                    .map(|path| path.to_string_lossy().into_owned())
                    .collect(),
                paint_name,
            }
        })
        .collect();
    let models = profile.loadout.models.as_ref();
    let rider = matching_gear(&mods, "rider", "riders", models.and_then(|m| m.rider.as_deref()))
        .or_else(|| gear_from_paint(profile, &mods, "suit_paint", "riders"));
    let helmet = matching_gear(&mods, "helmet", "helmets", models.and_then(|m| m.helmet.as_deref()))
        .or_else(|| gear_from_paint(profile, &mods, "helmet_paint", "helmets"));
    let boots = matching_gear(&mods, "boots", "boots", models.and_then(|m| m.boots.as_deref()))
        .or_else(|| gear_from_paint(profile, &mods, "boots_paint", "boots"));
    LocalModels {
        bikes,
        rider_name: basename(rider.as_deref()),
        helmet_name: basename(helmet.as_deref()),
        boots_name: basename(boots.as_deref()),
        rider,
        helmet,
        boots,
        helmet_paint: first_local_paint(profile, &mods, "helmet_paint"),
        suit_paint: first_local_paint(profile, &mods, "suit_paint"),
        boots_paint: first_local_paint(profile, &mods, "boots_paint"),
        gloves_paint: first_local_paint(profile, &mods, "gloves_paint"),
        goggles_paint: first_local_paint(profile, &mods, "goggles_paint"),
    }
}

#[tauri::command]
pub async fn friends_list(app: AppHandle) -> Result<Value, String> {
    // The panel polls this as soon as the Servers view opens, so it must not claim an account:
    // with none yet it answers an empty list, and the panel offers "Turn on friends"
    // (`friends_enable`), which is the click that creates one.
    let cfg = crate::config::load_or_detect(&app).unwrap_or_default();
    let token = cfg.cp_token.trim().to_string();
    if token.is_empty() {
        return Ok(serde_json::json!({
            "friendCode": "", "hidePresence": false, "friends": [], "incoming": [], "outgoing": []
        }));
    }
    send(&token, "GET", "/v1/friends", None).await
}

/// "Turn on friends": the user's click that claims the account the friends list needs.
#[tauri::command]
pub async fn friends_enable(app: AppHandle) -> Result<Value, String> {
    call(&app, "GET", "/v1/friends", None).await
}

#[tauri::command]
pub async fn friends_profile(app: AppHandle, account_id: String) -> Result<Value, String> {
    call(&app, "GET", &account_path(&account_id)?, None).await
}

#[tauri::command]
pub async fn friends_my_profile(app: AppHandle) -> Result<Value, String> {
    call(&app, "GET", "/v1/friends/me/profile", None).await
}

#[tauri::command]
pub async fn friends_sync_paints(app: AppHandle, account_id: String) -> Result<SyncPaintsOutcome, String> {
    let path = account_path(&account_id)?;
    let cfg = crate::config::load_or_detect(&app).unwrap_or_default();
    let token = crate::voice::signal::account(&app, &cfg).await?;
    let profile = parse_profile(send(&token, "GET", &path, None).await?)?;
    let paint_count = profile.loadout.bikes.iter().map(|bike| bike.paints.len()).sum::<usize>();
    let rider = RoomRider {
        rider_name: profile.rider_name.clone(),
        guid: None,
        joined_at: 0,
        paints: profile.loadout.bikes.iter().flat_map(|bike| bike.paints.clone()).collect(),
        models: profile.loadout.models.clone(),
    };
    let store = crate::config::data_dir(&app)
        .ok_or_else(|| "no data directory".to_string())?
        .join("paintstore");
    let mut local = crate::paintroom::Local::open(store);
    let riders = [&rider];
    crate::paintroom::download_grid(&cfg, &token, &mut local, &riders, crate::now_ms()).await;
    let out = crate::paintroom::apply_grid(&cfg, &mut local, &riders, crate::now_ms());
    if out.installed > 0 {
        let _ = crate::frostmod::signal_reload();
    }
    Ok(SyncPaintsOutcome {
        installed: out.installed,
        skipped: paint_count.saturating_sub(out.installed),
    })
}

#[tauri::command]
pub async fn friends_local_models(app: AppHandle, account_id: String) -> Result<LocalModels, String> {
    let value = call(&app, "GET", &profile_path(&account_id)?, None).await?;
    let profile = parse_profile(value)?;
    let cfg = crate::config::load_or_detect(&app).unwrap_or_default();
    Ok(local_models(&cfg, &profile))
}

#[tauri::command]
pub async fn friends_paint_thumb(app: AppHandle, sha256: String) -> Result<String, String> {
    if sha256.len() != 64 || !sha256.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) {
        return Err("that isn't a paint digest".into());
    }
    let cache = PAINT_THUMBS.get_or_init(|| Mutex::new(HashMap::new()));
    if let Ok(held) = cache.lock() {
        if let Some(data) = held.get(&sha256) {
            return Ok(data.clone());
        }
    }

    let cfg = crate::config::load_or_detect(&app).unwrap_or_default();
    let token = crate::voice::signal::account(&app, &cfg).await?;
    let response = client()
        .map_err(|e| format!("{e:#}"))?
        .get(format!("{}/v1/friends/paint-thumb/{sha256}", control_plane()))
        .bearer_auth(token)
        .send()
        .await
        .map_err(|e| format!("{e:#}"))?;
    let status = response.status();
    if !status.is_success() {
        let text = response.text().await.unwrap_or_default();
        let parsed: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
        return Err(parsed
            .get("error")
            .and_then(Value::as_str)
            .map(str::to_string)
            .unwrap_or_else(|| format!("paint thumbnail failed ({status})")));
    }
    // A PNG, or the control plane's small SVG card for a paint it won't draw ("sealed").
    let kind = thumb_kind(response.headers().get(reqwest::header::CONTENT_TYPE).and_then(|v| v.to_str().ok()))
        .ok_or_else(|| "paint thumbnail isn't available".to_string())?;
    let bytes = response.bytes().await.map_err(|e| format!("{e:#}"))?;
    let data = format!("data:{kind};base64,{}", STANDARD.encode(bytes));
    if let Ok(mut held) = cache.lock() {
        held.insert(sha256, data.clone());
    }
    Ok(data)
}

#[tauri::command]
pub async fn friends_search(app: AppHandle, query: String) -> Result<Value, String> {
    let mut url = reqwest::Url::parse("https://x.invalid/v1/friends/search").map_err(|e| e.to_string())?;
    url.query_pairs_mut().append_pair("q", query.trim());
    let path = format!("{}?{}", url.path(), url.query().unwrap_or_default());
    call(&app, "GET", &path, None).await
}

/// Ask by account id (from a search) or by friend code. Exactly one is given.
#[tauri::command]
pub async fn friends_request(
    app: AppHandle,
    account_id: Option<String>,
    friend_code: Option<String>,
) -> Result<Value, String> {
    let body = match (account_id, friend_code) {
        (Some(id), None) => json!({ "accountId": id }),
        (None, Some(code)) => json!({ "friendCode": code }),
        _ => return Err("give an account id or a friend code".into()),
    };
    call(&app, "POST", "/v1/friends/request", Some(body)).await
}

#[tauri::command]
pub async fn friends_respond(app: AppHandle, account_id: String, accept: bool) -> Result<Value, String> {
    call(&app, "POST", "/v1/friends/respond", Some(json!({ "accountId": account_id, "accept": accept }))).await
}

#[tauri::command]
pub async fn friends_remove(app: AppHandle, account_id: String) -> Result<Value, String> {
    account_path(&account_id)?;
    call(&app, "DELETE", &format!("/v1/friends/{account_id}"), None).await
}

/// The control plane's "hide my presence", which stops the row being stored at all.
#[tauri::command]
pub async fn friends_hide_presence(app: AppHandle, hide: bool) -> Result<Value, String> {
    call(&app, "PUT", "/v1/friends/settings", Some(json!({ "hidePresence": hide }))).await
}

/// The local switch: whether this app reports where the rider is. Off clears what was sent.
#[tauri::command]
pub async fn set_friends_presence(app: AppHandle, enabled: bool) -> Result<(), String> {
    let mut cfg = crate::config::load(&app).unwrap_or_default();
    cfg.friends_presence = enabled;
    crate::config::save(&app, &cfg).map_err(|e| format!("{e:#}"))?;
    if !enabled {
        forget_join();
        let token = cfg.cp_token.trim();
        if !token.is_empty() {
            let _ = send(token, "DELETE", "/v1/friends/presence", None).await;
        }
    }
    Ok(())
}

/// Close (or bring back) the ReShade busy-server warning for this install.
#[tauri::command]
pub fn set_reshade_warning_dismissed(app: AppHandle, dismissed: bool) -> Result<(), String> {
    let mut cfg = crate::config::load(&app).unwrap_or_default();
    cfg.reshade_warning_dismissed = dismissed;
    crate::config::save(&app, &cfg).map_err(|e| format!("{e:#}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One test, because the note is process-wide state and parallel tests would race on it.
    #[test]
    fn an_address_follows_its_server_and_not_the_next_one() {
        forget_join();
        assert_eq!(address_for("Fake Server"), None, "no launch, no address");

        note_join("203.0.113.7:54210");
        assert_eq!(address_for("  Fake   Server "), Some("203.0.113.7:54210".into()));
        assert_eq!(address_for("fake server"), Some("203.0.113.7:54210".into()), "same server, any spelling");

        assert_eq!(address_for("Another Fake Server"), None, "the rider moved on");
        assert_eq!(address_for("Fake Server"), None, "and the old address does not come back");

        note_join("198.51.100.2:54210");
        forget_join();
        assert_eq!(address_for("Fake Server"), None, "a session that ended forgets its launch");
    }

    #[test]
    fn a_thumbnail_is_a_png_or_the_sealed_card_and_nothing_else() {
        assert_eq!(thumb_kind(Some("image/png")), Some("image/png"));
        assert_eq!(thumb_kind(Some("image/svg+xml; charset=utf-8")), Some("image/svg+xml"));
        assert_eq!(thumb_kind(Some("text/html")), None);
        assert_eq!(thumb_kind(None), None);
    }

    #[test]
    fn profile_paths_accept_only_accounts_and_the_explicit_self_name() {
        assert_eq!(profile_path("acc_42").unwrap(), "/v1/friends/acc_42/profile");
        assert_eq!(profile_path("me").unwrap(), "/v1/friends/me/profile");
        assert!(profile_path("").is_err());
        assert!(profile_path("../someone").is_err());
    }

    #[test]
    fn viewer_sources_are_real_directories_not_secured_files() {
        let root = std::env::temp_dir().join(format!("mxb-friend-model-{}", std::process::id()));
        let dir = root.join("KTM450");
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(viewer_dir(dir.clone()), Some(dir.to_string_lossy().into_owned()));
        let secured = root.join("KTM450.mxbsecure");
        std::fs::write(&secured, b"sealed").unwrap();
        assert_eq!(viewer_dir(secured), None);
        let cfg = crate::config::AppConfig { mods_path: root.to_string_lossy().into_owned(), ..Default::default() };
        assert_eq!(local_bike_dir(&cfg, "../KTM450"), None);
        let bikes = root.join("mods").join("bikes");
        std::fs::create_dir_all(&bikes).unwrap();
        std::fs::write(bikes.join("Packed_Bike.pkz"), b"pkz").unwrap();
        assert!(local_bike_dir(&cfg, "Packed_Bike").is_some_and(|p| p.ends_with("Packed_Bike.pkz")), "a packed bike is installed too");
        std::fs::write(bikes.join("Sealed_Bike.pkz.mxbsecure"), b"sealed").unwrap();
        assert_eq!(local_bike_dir(&cfg, "Sealed_Bike"), None, "a sealed bike is not previewed");
        let _ = std::fs::remove_dir_all(root);
    }
}
