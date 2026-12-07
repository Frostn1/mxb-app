//! Web pages on display channels (`mxb.display.page`): the page loads in a hidden webview that
//! streams each picture it paints (DevTools screencast), and each call returns the newest one as a
//! JPEG, which the bridge then draws like any frame.
//!
//! The rider is in the game while this runs, so the window never shows and never takes focus,
//! and the page can't open windows or downloads. It has its own profile folder because its
//! browser flags differ from the main window's, and WebView2 refuses two sets of flags on one.

use std::sync::{
    atomic::{AtomicU64, Ordering},
    Arc, LazyLock, Mutex,
};
use std::time::Duration;
use tauri::{AppHandle, Manager, Url, WebviewUrl, WebviewWindowBuilder};
use tokio::sync::watch;

const WINDOW: &str = "display-page";
/// Layout size in CSS pixels: the tablet's 512 x 256 under the app's 28-pixel bar (Back, Home,
/// the address), scaled 1.5 times. 512 wide gives phone layouts, and twice that makes text
/// unreadable once it is scaled onto the bike.
const SIZE: (f64, f64) = (768.0, 342.0);
/// Software rendering, so the page never competes with the game for the GPU. A window that is
/// never shown counts as occluded and backgrounded, and Chromium stops painting it without the rest.
const ARGS: &str = "--disable-gpu --mute-audio --autoplay-policy=no-user-gesture-required \
    --disable-features=CalculateNativeWinOcclusion --disable-background-timer-throttling \
    --disable-renderer-backgrounding --disable-backgrounding-occluded-windows";
/// A scrollbar would only eat the tablet's right edge; the wheel scrolls without one. On a YouTube
/// video the tablet shows the video alone, full frame, with the player's own controls when the
/// cursor is on it: YouTube's embed player refuses to play as a page of its own (error 153), so
/// the watch page's player is stretched over the page instead.
const PAGE_STYLE: &str = r#"addEventListener("DOMContentLoaded", () => {
  const s = document.createElement("style");
  s.textContent = "html, body { scrollbar-width: none !important; }";
  if (/(^|\.)youtube\.com$/.test(location.hostname)) {
    s.textContent += `
    html.mxb-watch #movie_player { position: fixed !important; inset: 0 !important; width: 100vw !important; height: 100vh !important;
      z-index: 2147483647 !important; background: #000 !important; }
    html.mxb-watch #movie_player video { left: 0 !important; top: 0 !important; width: 100vw !important; height: 100vh !important;
      object-fit: cover !important; }
    html.mxb-watch #movie_player :is(.ytp-chrome-top, .ytp-gradient-top, .ytp-ce-element,
      .ytp-watermark, .ytp-pause-overlay, .ytp-paid-content-overlay, .ytp-overlays-container) { display: none !important; }`;
    // YouTube moves between its pages without loading a new one, so the video page is told apart as it goes.
    const watch = () => document.documentElement.classList.toggle("mxb-watch", location.pathname === "/watch");
    watch();
    addEventListener("yt-navigate-finish", watch);
  }
  document.documentElement.append(s);
});"#;

/// The address last asked for. The window's own URL moves with redirects and links, and comparing
/// against that would reload the page on every frame.
static ASKED: Mutex<Option<Url>> = Mutex::new(None);
/// The newest picture the page painted, numbered so a call can tell a new one from the last it sent.
static FRAMES: LazyLock<watch::Sender<(u64, Option<Arc<Vec<u8>>>)>> = LazyLock::new(|| watch::channel((0, None)).0);
static SENT: AtomicU64 = AtomicU64::new(0);

#[tauri::command]
pub async fn display_page_frame(app: AppHandle, url: String) -> Result<tauri::ipc::Response, String> {
    let url: Url = url.trim().parse().map_err(|_| "that isn't a web address".to_string())?;
    if !matches!(url.scheme(), "http" | "https") {
        return Err("a page needs an http or https address".into());
    }
    match app.get_webview_window(WINDOW) {
        Some(window) => {
            let mut asked = ASKED.lock().map_err(|e| e.to_string())?;
            if asked.as_ref() != Some(&url) {
                window.navigate(url.clone()).map_err(|e| e.to_string())?;
                *asked = Some(url);
            }
        }
        None => {
            let dir = app.path().app_local_data_dir().map_err(|e| e.to_string())?.join("display-page");
            let window = WebviewWindowBuilder::new(&app, WINDOW, WebviewUrl::External(url.clone()))
                .title("MXB App display page")
                .visible(false)
                .position(-32000.0, -32000.0)
                .inner_size(SIZE.0, SIZE.1)
                .skip_taskbar(true)
                .decorations(false)
                .focused(false)
                .disable_drag_drop_handler()
                .data_directory(dir)
                .additional_browser_args(ARGS)
                .initialization_script(PAGE_STYLE)
                .on_new_window(|_, _| tauri::webview::NewWindowResponse::Deny)
                .on_download(|_, _| false)
                .build()
                .map_err(|e| e.to_string())?;
            screencast(&window).map_err(|e| e.to_string())?;
            *ASKED.lock().map_err(|e| e.to_string())? = Some(url);
        }
    }
    let mut frames = FRAMES.subscribe();
    let sent = SENT.load(Ordering::Relaxed);
    // A new picture if one comes within about a frame; a page that isn't moving keeps its last one.
    let fresh = tokio::time::timeout(Duration::from_millis(100), frames.wait_for(|f| f.1.is_some() && f.0 > sent))
        .await
        .ok()
        .and_then(|f| f.ok().map(|f| f.clone()));
    let frame = match fresh {
        Some(f) => f,
        // A page that never paints (still loading, or a stalled renderer) would hold the call forever.
        None => match tokio::time::timeout(Duration::from_secs(10), frames.wait_for(|f| f.1.is_some())).await {
            Ok(Ok(f)) => f.clone(),
            _ => return Err("the page isn't drawing".into()),
        },
    };
    SENT.store(frame.0, Ordering::Relaxed);
    Ok(tauri::ipc::Response::new(frame.1.map(|jpeg| (*jpeg).clone()).unwrap_or_default()))
}

/// Go to `url` now, even if it was the last address asked for (the tablet's Home, or an address
/// typed on it).
#[tauri::command]
pub fn display_page_go(app: AppHandle, url: String) -> Result<(), String> {
    let url: Url = url.trim().parse().map_err(|_| "that isn't a web address".to_string())?;
    if !matches!(url.scheme(), "http" | "https") {
        return Err("a page needs an http or https address".into());
    }
    let window = app.get_webview_window(WINDOW).ok_or("no page is open")?;
    window.navigate(url.clone()).map_err(|e| e.to_string())?;
    *ASKED.lock().map_err(|e| e.to_string())? = Some(url);
    Ok(())
}

/// The tablet's Back.
#[tauri::command]
pub fn display_page_back(app: AppHandle) -> Result<(), String> {
    let window = app.get_webview_window(WINDOW).ok_or("no page is open")?;
    window.eval("history.back()").map_err(|e| e.to_string())
}

/// Where the page is now, for the tablet's address bar.
#[tauri::command]
pub fn display_page_url(app: AppHandle) -> Option<String> {
    app.get_webview_window(WINDOW).and_then(|w| w.url().ok()).map(|u| u.to_string())
}

/// What the rider does on the page, as the bridge passes it on. `x` and `y` are 0..1 across the
/// page; `mods` is 1 shift, 2 ctrl, 4 alt.
#[derive(serde::Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum PageInput {
    Mouse { action: String, x: f64, y: f64, button: u8, mods: u8 },
    Wheel { x: f64, y: f64, delta: i16, mods: u8 },
    Key { down: bool, vk: u16, mods: u8 },
    Text { text: String },
}

/// DevTools calls for each input, in order.
fn devtools_calls(input: &[PageInput]) -> Vec<(&'static str, serde_json::Value)> {
    use serde_json::json;
    // DevTools counts alt 1, ctrl 2, shift 8.
    let mods = |m: u8| (m & 4 != 0) as u8 | ((m & 2 != 0) as u8) << 1 | ((m & 1 != 0) as u8) << 3;
    let at = |x: f64, y: f64| (x.clamp(0.0, 1.0) * SIZE.0, y.clamp(0.0, 1.0) * SIZE.1);
    input
        .iter()
        .filter_map(|i| match i {
            PageInput::Mouse { action, x, y, button, mods: m } => {
                let (x, y) = at(*x, *y);
                let kind = match action.as_str() {
                    "down" => "mousePressed",
                    "up" => "mouseReleased",
                    _ => "mouseMoved",
                };
                let button = if kind == "mouseMoved" { "none" } else { ["left", "right", "middle"].get(*button as usize).copied()? };
                Some(("Input.dispatchMouseEvent", json!({"type": kind, "x": x, "y": y, "button": button, "clickCount": 1, "modifiers": mods(*m)})))
            }
            PageInput::Wheel { x, y, delta, mods: m } => {
                let (x, y) = at(*x, *y);
                Some((
                    "Input.dispatchMouseEvent",
                    json!({"type": "mouseWheel", "x": x, "y": y, "deltaX": 0, "deltaY": -f64::from(*delta) * 100.0 / 120.0, "modifiers": mods(*m)}),
                ))
            }
            PageInput::Key { down, vk, mods: m } => {
                let key = match vk {
                    8 => "Backspace",
                    9 => "Tab",
                    13 => "Enter",
                    27 => "Escape",
                    33 => "PageUp",
                    34 => "PageDown",
                    35 => "End",
                    36 => "Home",
                    37 => "ArrowLeft",
                    38 => "ArrowUp",
                    39 => "ArrowRight",
                    40 => "ArrowDown",
                    46 => "Delete",
                    _ => "",
                };
                // Enter has to come as a key with its text to submit a form; the rest edit and
                // move as raw keys, and typed characters come as text.
                let kind = match (down, *vk) {
                    (false, _) => "keyUp",
                    (true, 13) => "keyDown",
                    (true, _) => "rawKeyDown",
                };
                let mut p = json!({"type": kind, "windowsVirtualKeyCode": vk, "key": key, "modifiers": mods(*m)});
                if kind == "keyDown" {
                    p["text"] = json!("\r");
                }
                Some(("Input.dispatchKeyEvent", p))
            }
            PageInput::Text { text } => Some(("Input.insertText", json!({"text": text}))),
        })
        .collect()
}

#[tauri::command]
pub fn display_page_input(app: AppHandle, input: Vec<PageInput>) -> Result<(), String> {
    let window = app.get_webview_window(WINDOW).ok_or("no page is open")?;
    send(&window, devtools_calls(&input)).map_err(|e| e.to_string())
}

#[cfg(windows)]
fn send(window: &tauri::WebviewWindow, calls: Vec<(&'static str, serde_json::Value)>) -> tauri::Result<()> {
    use webview2_com::CallDevToolsProtocolMethodCompletedHandler;
    use windows::core::HSTRING;
    window.with_webview(move |webview| {
        for (method, params) in calls {
            // SAFETY: on the webview's own thread (with_webview). DevTools runs the calls in order.
            let sent = unsafe {
                webview.controller().CoreWebView2().and_then(|core| {
                    core.CallDevToolsProtocolMethod(
                        &HSTRING::from(method),
                        &HSTRING::from(params.to_string()),
                        &CallDevToolsProtocolMethodCompletedHandler::create(Box::new(|_, _| Ok(()))),
                    )
                })
            };
            if let Err(e) = sent {
                log::warn!("display page: {method}: {e}");
            }
        }
    })
}

#[cfg(not(windows))]
fn send(_window: &tauri::WebviewWindow, _calls: Vec<(&'static str, serde_json::Value)>) -> tauri::Result<()> {
    Ok(())
}

/// Unload the page; the next frame loads it again.
#[tauri::command]
pub fn display_page_close(app: AppHandle) {
    if let Some(window) = app.get_webview_window(WINDOW) {
        let _ = window.destroy();
    }
    if let Ok(mut asked) = ASKED.lock() {
        *asked = None;
    }
    FRAMES.send_modify(|f| f.1 = None);
}

/// Has the page send each picture it paints, scaled to the tablet, as it paints it. Asking for a
/// screenshot per frame instead (CapturePreview) renders and encodes a fresh one each time and
/// tops out around 16 a second.
#[cfg(windows)]
fn screencast(window: &tauri::WebviewWindow) -> tauri::Result<()> {
    use base64::{engine::general_purpose::STANDARD, Engine as _};
    use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2_8;
    use webview2_com::{take_pwstr, CallDevToolsProtocolMethodCompletedHandler, DevToolsProtocolEventReceivedEventHandler};
    use windows::core::{w, Interface, HSTRING, PWSTR};

    #[derive(serde::Deserialize)]
    struct Frame {
        data: String,
        #[serde(rename = "sessionId")]
        session_id: i64,
    }
    let ignore = || CallDevToolsProtocolMethodCompletedHandler::create(Box::new(|_, _| Ok(())));

    window.with_webview(move |webview| {
        // SAFETY: on the webview's own thread (with_webview).
        let started = unsafe {
            (|| -> windows::core::Result<()> {
                let controller = webview.controller();
                // The window stays hidden, but a webview marked hidden paints about 16 times a
                // second; marked visible it paints at the display's rate.
                controller.SetIsVisible(true)?;
                let core = controller.CoreWebView2()?;
                // Silent, besides --mute-audio: the rider hears the game, never the page.
                core.cast::<ICoreWebView2_8>()?.SetIsMuted(true)?;
                let mut token = 0;
                core.GetDevToolsProtocolEventReceiver(w!("Page.screencastFrame"))?.add_DevToolsProtocolEventReceived(
                    &DevToolsProtocolEventReceivedEventHandler::create(Box::new(move |sender, args| {
                        let (Some(sender), Some(args)) = (sender, args) else { return Ok(()) };
                        let mut json = PWSTR::null();
                        args.ParameterObjectAsJson(&mut json)?;
                        let Ok(frame) = serde_json::from_str::<Frame>(&take_pwstr(json)) else { return Ok(()) };
                        // Chromium sends the next picture only once this one is acknowledged.
                        let ack = HSTRING::from(format!(r#"{{"sessionId":{}}}"#, frame.session_id));
                        sender.CallDevToolsProtocolMethod(w!("Page.screencastFrameAck"), &ack, &ignore())?;
                        if let Ok(jpeg) = STANDARD.decode(frame.data) {
                            FRAMES.send_modify(|f| *f = (f.0 + 1, Some(Arc::new(jpeg))));
                        }
                        Ok(())
                    })),
                    &mut token,
                )?;
                // The window never has focus, and a page without it ignores typing.
                core.CallDevToolsProtocolMethod(w!("Emulation.setFocusEmulationEnabled"), w!(r#"{"enabled":true}"#), &ignore())?;
                core.CallDevToolsProtocolMethod(
                    w!("Page.startScreencast"),
                    w!(r#"{"format":"jpeg","quality":85,"maxWidth":512,"maxHeight":228}"#),
                    &ignore(),
                )
            })()
        };
        if let Err(e) = started {
            log::warn!("display page: no screencast: {e}");
        }
    })
}

/// No screencast elsewhere, so the page never draws and each call says so.
#[cfg(not(windows))]
fn screencast(_window: &tauri::WebviewWindow) -> tauri::Result<()> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn input_lands_where_the_rider_points() {
        let calls = devtools_calls(&[
            PageInput::Mouse { action: "down".into(), x: 0.5, y: 1.2, button: 0, mods: 1 },
            PageInput::Wheel { x: 0.0, y: 0.0, delta: 120, mods: 0 },
            PageInput::Key { down: true, vk: 13, mods: 0 },
            PageInput::Key { down: true, vk: 8, mods: 2 },
            PageInput::Mouse { action: "down".into(), x: 0.5, y: 0.5, button: 7, mods: 0 },
        ]);
        assert_eq!(calls.len(), 4);
        let p = &calls[0].1;
        assert_eq!((p["type"].as_str(), p["x"].as_f64(), p["y"].as_f64(), p["modifiers"].as_u64()), (Some("mousePressed"), Some(384.0), Some(342.0), Some(8)));
        assert_eq!(calls[1].1["deltaY"].as_f64(), Some(-100.0));
        assert_eq!((calls[2].1["type"].as_str(), calls[2].1["text"].as_str()), (Some("keyDown"), Some("\r")));
        assert_eq!((calls[3].1["type"].as_str(), calls[3].1["key"].as_str(), calls[3].1["modifiers"].as_u64()), (Some("rawKeyDown"), Some("Backspace"), Some(2)));
    }
}
