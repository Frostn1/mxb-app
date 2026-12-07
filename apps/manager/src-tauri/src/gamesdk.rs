//! MXB App's half of the Game SDK: the hub itself lives in `mxb_core::gamesdk::hub`; this
//! forwards its frames and events to the window for extensions and exposes the settings to
//! Settings → Game SDK.

use mxb_core::gamesdk::hub::{self, Hub, Sink};
use mxb_core::gamesdk::{GameEvent, Snapshot};
use serde_json::Value;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use tauri::{AppHandle, Emitter, Manager};

pub struct GameSdk(pub Arc<Hub>);

struct Window(AppHandle);
impl Sink for Window {
    fn frame(&self, s: &Snapshot) {
        let _ = self.0.emit_to(crate::MAIN_WINDOW, "gamesdk://frame", s);
    }
    fn event(&self, e: &GameEvent) {
        let _ = self.0.emit_to(crate::MAIN_WINDOW, "gamesdk://event", e);
    }
}

// ---------------------------------------------------------------------------------------------
// Commands
// ---------------------------------------------------------------------------------------------

#[tauri::command]
pub fn gamesdk_status(sdk: tauri::State<GameSdk>) -> Value {
    sdk.0.status()
}

#[tauri::command]
pub fn gamesdk_set_enabled(sdk: tauri::State<GameSdk>, on: bool) -> Value {
    let hub = sdk.0.clone();
    let was = std::mem::replace(&mut hub.settings.lock().unwrap().enabled, on);
    hub.save();
    if on && !was {
        hub::serve(hub.clone());
    } else if !on {
        hub.server_gen.fetch_add(1, Ordering::SeqCst);
        *hub.server_error.lock().unwrap() = None;
    }
    hub.status()
}

#[tauri::command]
pub fn gamesdk_rotate_token(sdk: tauri::State<GameSdk>) -> Value {
    let hub = sdk.0.clone();
    hub.settings.lock().unwrap().token = hub::new_token();
    hub.save();
    // Every open stream was opened with the old token: close them.
    if hub.settings.lock().unwrap().enabled {
        hub::serve(hub.clone());
    }
    hub.status()
}

/// The current state, for extensions (the bridge checks `game.read` first).
#[tauri::command]
pub fn gamesdk_snapshot(sdk: tauri::State<GameSdk>) -> Value {
    serde_json::from_str(&sdk.0.latest()).unwrap_or(Value::Null)
}

/// The track's centreline as points from the start line (`mxb.game.track`, behind `game.read`),
/// null with no track loaded or an older FrostMod.
#[tauri::command]
pub fn gamesdk_track() -> Value {
    mxb_core::gamesdk::track::read().map_or(Value::Null, |t| serde_json::to_value(t).unwrap_or(Value::Null))
}

/// One display frame from an extension (`mxb.display.draw`, which the bridge gates behind
/// `display.write`): raw RGBA in the body, the channel and size in headers, so a 512 x 256 frame
/// crosses IPC as bytes rather than a JSON array of half a million numbers.
#[tauri::command]
pub fn display_frame(request: tauri::ipc::Request<'_>) -> Result<(), String> {
    let tauri::ipc::InvokeBody::Raw(rgba) = request.body() else {
        return Err("a display frame is raw bytes".into());
    };
    let num = |k: &str| -> Result<u32, String> {
        request
            .headers()
            .get(k)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.parse().ok())
            .ok_or_else(|| format!("the frame has no {k}"))
    };
    mxb_core::gamesdk::display::writer::draw(num("x-channel")?, num("x-width")?, num("x-height")?, rgba)
}

/// How many times the rider pressed the display buttons in the game: [next, previous].
#[tauri::command]
pub fn display_presses() -> Result<[u32; 2], String> {
    mxb_core::gamesdk::display::writer::presses()
}

/// What the rider did with the cursor and keys on the displays since the last call.
#[tauri::command]
pub fn display_input() -> Result<Vec<mxb_core::gamesdk::display::Input>, String> {
    mxb_core::gamesdk::display::writer::input()
}

/// Start or stop sending frames to the window for extensions.
#[tauri::command]
pub fn gamesdk_watch(sdk: tauri::State<GameSdk>, on: bool) {
    if on {
        sdk.0.watchers.fetch_add(1, Ordering::Relaxed);
    } else {
        // A stray extra "off" must not wrap the count; a lost race costs one frame, no more.
        if sdk.0.watchers.load(Ordering::Relaxed) > 0 {
            sdk.0.watchers.fetch_sub(1, Ordering::Relaxed);
        }
    }
}

pub fn manage(app: &AppHandle) {
    let path = mxb_core::config::data_dir(app).map(|d| d.join("gamesdk.json"));
    let hub = hub::start(path, app.package_info().version.to_string(), Window(app.clone()));
    app.manage(GameSdk(hub));
}

