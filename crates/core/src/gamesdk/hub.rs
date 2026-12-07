//! The Game SDK hub: reads FrostMod's feed, runs it through the [`Engine`], and hands the
//! result to three consumers:
//!
//! - **extensions**, through the app window (`gamesdk://frame` / `gamesdk://event`, only while
//!   one is subscribed; the bridge gates them behind `game.read`);
//! - **the local endpoint**, a localhost-only HTTP + WebSocket server for overlays, dashboards,
//!   bots and sim-rig hardware. Off until the person turns it on, and every request needs the
//!   token shown in Settings;
//! - **AI agents**, through MCP at `POST /mcp` on the same endpoint.
//!
//! All three read the same fair output: the engine withholds what the rules say to withhold
//! before anything reaches here. Nothing in this file can send anything to the game.

use super::{capabilities, feed, mcp, replay, Engine, GameEvent, LapRecord, Snapshot, SDK_VERSION};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::sync::broadcast;

pub const DEFAULT_PORT: u16 = 47_820;
/// Set by the headless example (`examples/gamesdk_replay.rs`) so a release build of it replays.
pub static REPLAY_ALLOWED: AtomicBool = AtomicBool::new(false);
/// The engine polls the feed this often. FrostMod's session plugin samples at 50 Hz.
const TICK: Duration = Duration::from_millis(20);
/// Extensions get at most this many frames a second.
const EXT_MAX_HZ: u32 = 20;
/// A WebSocket client may ask for at most this many frames a second.
const WS_MAX_HZ: u32 = 60;
const MAX_CONNECTIONS: usize = 16;
/// Requests a second across the whole endpoint, WebSocket frames not included.
const REQUESTS_PER_SEC: u32 = 50;
const MAX_BODY: usize = 64 * 1024;

#[derive(Clone, Debug)]
pub enum Msg {
    State(Arc<str>),
    Event(Arc<str>),
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub enabled: bool,
    pub port: u16,
    pub token: String,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { enabled: false, port: DEFAULT_PORT, token: String::new() }
    }
}

pub fn new_token() -> String {
    let mut b = [0u8; 24];
    let _ = getrandom::getrandom(&mut b);
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn now_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

pub struct Hub {
    engine: Mutex<Engine>,
    latest: Mutex<Arc<str>>,
    tx: broadcast::Sender<Msg>,
    source: Mutex<&'static str>,
    pub settings: Mutex<Settings>,
    settings_path: Option<PathBuf>,
    /// Extension frames are only sent to the window while something is listening.
    pub watchers: AtomicUsize,
    clients: AtomicUsize,
    pub server_gen: AtomicU32,
    pub server_error: Mutex<Option<String>>,
    requests: Mutex<(Instant, u32)>,
    version: String,
    stop: AtomicBool,
}

impl mcp::GameData for Hub {
    fn snapshot(&self) -> Value {
        serde_json::from_str(&self.latest.lock().unwrap()).unwrap_or(Value::Null)
    }
    fn laps(&self) -> Vec<LapRecord> {
        self.engine.lock().unwrap().laps()
    }
    fn events(&self) -> Vec<GameEvent> {
        self.engine.lock().unwrap().events_since(0)
    }
}

impl Hub {
    fn load(path: Option<PathBuf>, version: String) -> Arc<Hub> {
        let mut settings: Settings = path
            .as_ref()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        if settings.token.len() < 32 {
            settings.token = new_token();
        }
        if settings.port < 1024 {
            settings.port = DEFAULT_PORT;
        }
        let (tx, _) = broadcast::channel(256);
        let hub = Arc::new(Hub {
            engine: Mutex::new(Engine::new("live")),
            latest: Mutex::new(Arc::from("null")),
            tx,
            source: Mutex::new("none"),
            settings: Mutex::new(settings),
            settings_path: path,
            watchers: AtomicUsize::new(0),
            clients: AtomicUsize::new(0),
            server_gen: AtomicU32::new(0),
            server_error: Mutex::new(None),
            requests: Mutex::new((Instant::now(), 0)),
            version,
            stop: AtomicBool::new(false),
        });
        hub.save();
        hub
    }

    pub fn save(&self) {
        let Some(p) = &self.settings_path else { return };
        if let Some(dir) = p.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let s = self.settings.lock().unwrap().clone();
        let _ = std::fs::write(p, serde_json::to_string_pretty(&s).unwrap_or_default());
    }

    pub fn subscribe(&self) -> broadcast::Receiver<Msg> {
        self.tx.subscribe()
    }

    pub fn latest(&self) -> Arc<str> {
        self.latest.lock().unwrap().clone()
    }

    fn token_ok(&self, given: &str) -> bool {
        let want = self.settings.lock().unwrap().token.clone();
        // Constant time over the expected length, so a timing probe learns nothing.
        let (a, b) = (want.as_bytes(), given.as_bytes());
        let mut diff = (a.len() ^ b.len()) as u8;
        for (i, x) in a.iter().enumerate() {
            diff |= x ^ b.get(i).copied().unwrap_or(0);
        }
        diff == 0 && !want.is_empty()
    }

    fn rate_ok(&self) -> bool {
        let mut r = self.requests.lock().unwrap();
        if r.0.elapsed() >= Duration::from_secs(1) {
            *r = (Instant::now(), 0);
        }
        r.1 += 1;
        r.1 <= REQUESTS_PER_SEC
    }

    pub fn status(&self) -> Value {
        let s = self.settings.lock().unwrap().clone();
        json!({
            "enabled": s.enabled,
            "port": s.port,
            "token": s.token,
            "url": format!("http://127.0.0.1:{}", s.port),
            "source": *self.source.lock().unwrap(),
            "clients": self.clients.load(Ordering::Relaxed),
            "error": self.server_error.lock().unwrap().clone(),
        })
    }
}

// ---------------------------------------------------------------------------------------------
// Sources
// ---------------------------------------------------------------------------------------------

enum Source {
    #[cfg(windows)]
    Live(Option<live::Mapped>),
    #[cfg(not(windows))]
    Live,
    Replay(Box<replay::Replay>, Instant),
}

impl Source {
    fn pick() -> Source {
        // Development only: play an MXB Coach recording as if the game were running. A release
        // build of the app never reads the variable; the headless example always may.
        if cfg!(debug_assertions) || REPLAY_ALLOWED.load(Ordering::Relaxed) {
            if let Some(path) = std::env::var_os("MXB_GAMESDK_REPLAY") {
                match std::fs::read(&path).map_err(|e| e.to_string()).and_then(|b| replay::Replay::open(&b)) {
                    Ok(r) => {
                        log::info!("[gamesdk] replaying {}", PathBuf::from(&path).display());
                        return Source::Replay(Box::new(r), Instant::now());
                    }
                    Err(e) => {
                        log::warn!("[gamesdk] replay {}: {e}", PathBuf::from(&path).display())
                    }
                }
            }
        }
        #[cfg(windows)]
        return Source::Live(None);
        #[cfg(not(windows))]
        return Source::Live;
    }

    /// The next copy of the feed, or None when there is nothing to read.
    fn read(&mut self) -> Option<feed::Feed> {
        match self {
            Source::Replay(r, last) => {
                let dt = last.elapsed().as_secs_f32();
                *last = Instant::now();
                Some(r.advance(dt).clone())
            }
            #[cfg(windows)]
            Source::Live(m) => {
                if m.is_none() {
                    *m = live::Mapped::open();
                }
                m.as_ref()?.read()
            }
            // On Linux and macOS the game runs under Wine/Proton, whose shared memory a native
            // process cannot open. The feed is Windows-only for now.
            #[cfg(not(windows))]
            Source::Live => None,
        }
    }

    fn name(&self) -> &'static str {
        match self {
            Source::Replay(..) => "replay",
            _ => "live",
        }
    }
}

#[cfg(windows)]
pub(crate) mod live {
    use super::super::feed;
    use std::ffi::c_void;

    extern "system" {
        fn OpenFileMappingA(access: u32, inherit: i32, name: *const u8) -> *mut c_void;
        fn MapViewOfFile(m: *mut c_void, access: u32, hi: u32, lo: u32, bytes: usize) -> *mut c_void;
        fn UnmapViewOfFile(base: *const c_void) -> i32;
        fn CloseHandle(h: *mut c_void) -> i32;
    }
    const FILE_MAP_READ: u32 = 0x0004;

    pub struct Mapped {
        handle: *mut c_void,
        view: *const u8,
        len: usize,
    }
    // SAFETY: a mapping handle and a read-only view, valid for this value's life.
    unsafe impl Send for Mapped {}

    impl Mapped {
        pub fn open() -> Option<Mapped> {
            Self::open_named(feed::MAPPING_NAME, feed::BLOCK_BYTES)
        }

        /// Any of FrostMod's blocks: a NUL-terminated name, and its size.
        pub fn open_named(name: &[u8], len: usize) -> Option<Mapped> {
            // SAFETY: a NUL-terminated name; null just means FrostMod isn't there.
            let handle = unsafe { OpenFileMappingA(FILE_MAP_READ, 0, name.as_ptr()) };
            if handle.is_null() {
                return None;
            }
            // SAFETY: a mapping we just opened, created by FrostMod at `len`.
            let view = unsafe { MapViewOfFile(handle, FILE_MAP_READ, 0, 0, len) };
            if view.is_null() {
                // SAFETY: our own handle.
                unsafe { CloseHandle(handle) };
                return None;
            }
            Some(Mapped { handle, view: view as *const u8, len })
        }

        /// A whole copy, checked against the seqlock (an even count at offset 4, unchanged
        /// across the copy); None if a write was in flight every try.
        pub fn bytes(&self) -> Option<Vec<u8>> {
            for _ in 0..3 {
                // SAFETY: the view is `len` long and lives as long as self.
                let a = unsafe { std::slice::from_raw_parts(self.view, self.len).to_vec() };
                let before = u32::from_le_bytes([a[4], a[5], a[6], a[7]]);
                if before & 1 != 0 {
                    continue;
                }
                // SAFETY: as above; just the counter.
                let after = unsafe { std::ptr::read_volatile(self.view.add(4) as *const u32) };
                if after == before {
                    return Some(a);
                }
            }
            None
        }

        pub fn read(&self) -> Option<feed::Feed> {
            feed::parse(&self.bytes()?)
        }
    }

    impl Drop for Mapped {
        fn drop(&mut self) {
            // SAFETY: produced by open, dropped once.
            unsafe {
                UnmapViewOfFile(self.view as *const c_void);
                CloseHandle(self.handle);
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// The loop
// ---------------------------------------------------------------------------------------------

/// What the app does with each frame besides serving it: MXB App forwards frames and events to
/// its window for extensions, while something there is subscribed (`watching`).
pub trait Sink: Send + 'static {
    fn frame(&self, snapshot: &Snapshot);
    fn event(&self, event: &GameEvent);
}

/// No window: the headless example, and tests.
pub struct NoSink;
impl Sink for NoSink {
    fn frame(&self, _: &Snapshot) {}
    fn event(&self, _: &GameEvent) {}
}

/// Load the settings at `settings_path` (made with the endpoint off if missing), start reading
/// the feed, and open the local endpoint if it is turned on.
pub fn start(settings_path: Option<PathBuf>, version: String, sink: impl Sink) -> Arc<Hub> {
    let hub = Hub::load(settings_path, version);
    let h = hub.clone();
    std::thread::Builder::new().name("gamesdk".into()).spawn(move || run(h, sink)).ok();
    if hub.settings.lock().unwrap().enabled {
        serve(hub.clone());
    }
    hub
}

fn run(hub: Arc<Hub>, sink: impl Sink) {
    let mut source = Source::pick();
    hub.engine.lock().unwrap().set_source(source.name());
    let mut last_ext = Instant::now() - Duration::from_secs(1);
    let mut idle_ticks = 0u32;
    let mut last_feed_tick = (u32::MAX, u32::MAX);
    while !hub.stop.load(Ordering::Relaxed) {
        let started = Instant::now();
        let now = now_ms();
        let read = source.read();
        let events = match &read {
            Some(f) => {
                // A block whose counters stop moving belongs to a game that has closed.
                let key = (f.telemetry_tick, f.ring_head);
                idle_ticks = if key == last_feed_tick { idle_ticks + 1 } else { 0 };
                last_feed_tick = key;
                // We hold the mapping open, so it outlives the game that made it. Letting go
                // after three quiet seconds is how a closed game is noticed (the next open
                // fails) and how a restarted one is picked up.
                #[cfg(windows)]
                if idle_ticks > 150 {
                    if let Source::Live(m) = &mut source {
                        *m = None;
                        idle_ticks = 0;
                    }
                }
                *hub.source.lock().unwrap() = source.name();
                hub.engine.lock().unwrap().apply(f, now)
            }
            None => {
                *hub.source.lock().unwrap() = "none";
                hub.engine.lock().unwrap().idle(now)
            }
        };
        let snap = hub.engine.lock().unwrap().snapshot(now);
        let state: Arc<str> = Arc::from(serde_json::to_string(&snap).unwrap_or_else(|_| "null".into()));
        *hub.latest.lock().unwrap() = state.clone();
        let _ = hub.tx.send(Msg::State(state.clone()));
        let watching = hub.watchers.load(Ordering::Relaxed) > 0;
        for ev in events {
            let s: Arc<str> = Arc::from(serde_json::to_string(&ev).unwrap_or_default());
            let _ = hub.tx.send(Msg::Event(s));
            if watching {
                sink.event(&ev);
            }
        }
        if watching && last_ext.elapsed() >= Duration::from_millis(1000 / EXT_MAX_HZ as u64) {
            last_ext = Instant::now();
            sink.frame(&snap);
        }
        // Nothing to read polls slower: a closed game costs nothing.
        let wait = if read.is_none() { Duration::from_millis(500) } else { TICK };
        if let Some(rest) = wait.checked_sub(started.elapsed()) {
            std::thread::sleep(rest);
        }
    }
}

// ---------------------------------------------------------------------------------------------
// The local endpoint
// ---------------------------------------------------------------------------------------------

pub fn serve(hub: Arc<Hub>) {
    let gen = hub.server_gen.fetch_add(1, Ordering::SeqCst) + 1;
    let port = hub.settings.lock().unwrap().port;
    // 127.0.0.1 only: nothing on the network can reach it.
    let listener = match TcpListener::bind(SocketAddr::from((Ipv4Addr::LOCALHOST, port))) {
        Ok(l) => l,
        Err(e) => {
            log::warn!("[gamesdk] can't listen on 127.0.0.1:{port}: {e}");
            *hub.server_error.lock().unwrap() = Some(format!("Port {port} is in use or blocked ({e})."));
            return;
        }
    };
    *hub.server_error.lock().unwrap() = None;
    let _ = listener.set_nonblocking(true);
    log::info!("[gamesdk] local endpoint on 127.0.0.1:{port}");
    std::thread::Builder::new()
        .name("gamesdk-http".into())
        .spawn(move || loop {
            let current = hub.server_gen.load(Ordering::SeqCst) == gen && hub.settings.lock().unwrap().enabled;
            if !current || hub.stop.load(Ordering::Relaxed) {
                log::info!("[gamesdk] local endpoint closed");
                return;
            }
            match listener.accept() {
                Ok((stream, peer)) if peer.ip().is_loopback() => {
                    if hub.clients.load(Ordering::Relaxed) >= MAX_CONNECTIONS {
                        let _ = respond(&stream, 503, "application/json", br#"{"error":"too many connections"}"#);
                        continue;
                    }
                    let (h, g) = (hub.clone(), gen);
                    hub.clients.fetch_add(1, Ordering::Relaxed);
                    std::thread::spawn(move || {
                        let _ = stream.set_nonblocking(false);
                        handle(&h, stream, port, g);
                        h.clients.fetch_sub(1, Ordering::Relaxed);
                    });
                }
                Ok(_) => {}
                Err(_) => std::thread::sleep(Duration::from_millis(50)),
            }
        })
        .ok();
}

struct Request {
    method: String,
    path: String,
    query: Vec<(String, String)>,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
}

impl Request {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers.iter().find(|(k, _)| k.eq_ignore_ascii_case(name)).map(|(_, v)| v.as_str())
    }
    fn q(&self, name: &str) -> Option<&str> {
        self.query.iter().find(|(k, _)| k == name).map(|(_, v)| v.as_str())
    }
}

fn decode_pct(s: &str) -> String {
    percent_encoding::percent_decode_str(&s.replace('+', " ")).decode_utf8_lossy().into_owned()
}

fn read_request(stream: &mut TcpStream) -> Option<Request> {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let mut buf = Vec::with_capacity(2048);
    let mut chunk = [0u8; 2048];
    let head_end = loop {
        let n = stream.read(&mut chunk).ok()?;
        if n == 0 {
            return None;
        }
        buf.extend_from_slice(&chunk[..n]);
        if let Some(p) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            break p;
        }
        if buf.len() > 16 * 1024 {
            return None;
        }
    };
    let head = String::from_utf8_lossy(&buf[..head_end]).into_owned();
    let mut lines = head.split("\r\n");
    let mut first = lines.next()?.split(' ');
    let method = first.next()?.to_string();
    let target = first.next()?.to_string();
    let headers: Vec<(String, String)> =
        lines.filter_map(|l| l.split_once(':').map(|(k, v)| (k.trim().to_string(), v.trim().to_string()))).collect();
    let (path, qs) = target.split_once('?').unwrap_or((&target, ""));
    let query = qs
        .split('&')
        .filter(|p| !p.is_empty())
        .map(|p| {
            let (k, v) = p.split_once('=').unwrap_or((p, ""));
            (decode_pct(k), decode_pct(v))
        })
        .collect();
    let mut body = buf[head_end + 4..].to_vec();
    let len: usize = headers
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case("content-length"))
        .and_then(|(_, v)| v.parse().ok())
        .unwrap_or(0);
    if len > MAX_BODY {
        return None;
    }
    while body.len() < len {
        let n = stream.read(&mut chunk).ok()?;
        if n == 0 {
            break;
        }
        body.extend_from_slice(&chunk[..n]);
    }
    body.truncate(len);
    Some(Request { method, path: path.to_string(), query, headers, body })
}

fn respond(mut stream: &TcpStream, code: u16, ctype: &str, body: &[u8]) -> std::io::Result<()> {
    let reason = match code {
        200 => "OK",
        202 => "Accepted",
        409 => "Conflict",
        204 => "No Content",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        429 => "Too Many Requests",
        _ => "Service Unavailable",
    };
    let head = format!(
        "HTTP/1.1 {code} {reason}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        body.len()
    );
    stream.write_all(head.as_bytes())?;
    stream.write_all(body)
}

fn json_resp(stream: &TcpStream, code: u16, v: &Value) {
    let _ = respond(stream, code, "application/json", v.to_string().as_bytes());
}

fn mcp_reply(msg: &Value, hub: &Hub) -> Option<Value> {
    if msg.is_array() {
        Some(
            json!({ "jsonrpc": "2.0", "id": null, "error": { "code": -32600, "message": "JSON-RPC batches are not supported" } }),
        )
    } else {
        mcp::handle(msg, hub, &hub.version)
    }
}

fn hello(hub: &Hub) -> Value {
    let caps = capabilities();
    json!({
        "schema": super::SCHEMA,
        "sdk": SDK_VERSION,
        "app": hub.version,
        "capabilities": caps,
        "deprecated": [],
    })
}

/// The Host header must name this endpoint, so a web page can't reach it through a DNS name
/// it re-points at 127.0.0.1 (DNS rebinding).
fn host_ok(host: Option<&str>, port: u16) -> bool {
    let Some(h) = host else { return false };
    [format!("127.0.0.1:{port}"), format!("localhost:{port}"), format!("[::1]:{port}")]
        .iter()
        .any(|ok| h.eq_ignore_ascii_case(ok))
}

/// Browser requests are accepted only when they came from this exact loopback endpoint.
/// Native clients omit Origin and are unaffected.
fn origin_ok(origin: Option<&str>, port: u16) -> bool {
    let Some(origin) = origin else { return true };
    origin == format!("http://127.0.0.1:{port}") || origin == format!("http://localhost:{port}")
}

fn websocket_token_protocol(req: &Request) -> Option<(&str, &str)> {
    req.header("sec-websocket-protocol")?
        .split(',')
        .map(str::trim)
        .find_map(|protocol| protocol.strip_prefix("mxb-token.").map(|token| (protocol, token)))
}

fn handle(hub: &Arc<Hub>, mut stream: TcpStream, port: u16, gen: u32) {
    let Some(req) = read_request(&mut stream) else {
        return;
    };
    if !host_ok(req.header("host"), port) {
        return json_resp(&stream, 403, &json!({ "error": "wrong host" }));
    }
    if req.method == "OPTIONS" || !origin_ok(req.header("origin"), port) {
        return json_resp(&stream, 403, &json!({ "error": "origin not allowed" }));
    }
    if req.path == "/v1/health" {
        return json_resp(
            &stream,
            200,
            &json!({ "ok": true, "schema": super::SCHEMA, "sdk": SDK_VERSION, "app": hub.version }),
        );
    }
    let bearer = req.header("authorization").and_then(|a| a.strip_prefix("Bearer ")).map(str::trim);
    let ws_protocol = (req.method == "GET"
        && req.path == "/v1/stream"
        && req.header("upgrade").is_some_and(|value| value.eq_ignore_ascii_case("websocket")))
    .then(|| websocket_token_protocol(&req))
    .flatten();
    let token = bearer.or_else(|| ws_protocol.map(|(_, token)| token)).unwrap_or("");
    if !hub.token_ok(token) {
        return json_resp(&stream, 401, &json!({ "error": "missing or wrong token (MXB App → Settings → Game SDK)" }));
    }
    if !hub.rate_ok() {
        return json_resp(&stream, 429, &json!({ "error": "too many requests" }));
    }
    let engine = || hub.engine.lock().unwrap();
    match (req.method.as_str(), req.path.as_str()) {
        ("GET", "/v1/hello") => json_resp(&stream, 200, &hello(hub)),
        ("GET", "/v1/state") => {
            let _ = respond(&stream, 200, "application/json", hub.latest().as_bytes());
        }
        ("GET", "/v1/events") => {
            let since = req.q("since").and_then(|s| s.parse().ok()).unwrap_or(0);
            let e = engine();
            json_resp(&stream, 200, &json!({ "events": e.events_since(since), "last": e.last_seq() }));
        }
        ("GET", "/v1/laps") => json_resp(&stream, 200, &json!({ "laps": engine().laps() })),
        ("GET", "/v1/stream") => stream_ws(hub, stream, &req, gen, ws_protocol.map(|(p, _)| p)),
        ("POST", "/mcp") => {
            let Ok(msg) = serde_json::from_slice::<Value>(&req.body) else {
                return json_resp(
                    &stream,
                    400,
                    &json!({ "jsonrpc": "2.0", "id": null, "error": { "code": -32700, "message": "parse error" } }),
                );
            };
            let reply = mcp_reply(&msg, hub);
            match reply {
                Some(v) => json_resp(&stream, 200, &v),
                None => {
                    let _ = respond(&stream, 202, "application/json", b"");
                }
            }
        }
        ("GET", "/mcp") => json_resp(&stream, 405, &json!({ "error": "this MCP endpoint answers POST only" })),
        _ => json_resp(&stream, 404, &json!({ "error": "not found" })),
    }
}

fn stream_ws(hub: &Arc<Hub>, stream: TcpStream, req: &Request, gen: u32, protocol: Option<&str>) {
    use tungstenite::protocol::{Role, WebSocket};
    use tungstenite::Message;
    let Some(key) = req.header("sec-websocket-key") else {
        return json_resp(&stream, 400, &json!({ "error": "this path is a WebSocket" }));
    };
    let accept = tungstenite::handshake::derive_accept_key(key.as_bytes());
    let protocol = protocol.map(|p| format!("Sec-WebSocket-Protocol: {p}\r\n")).unwrap_or_default();
    let head = format!(
        "HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: {accept}\r\n{protocol}\r\n"
    );
    let mut s = &stream;
    if s.write_all(head.as_bytes()).is_err() {
        return;
    }
    let hz = req.q("rate").and_then(|r| r.parse::<u32>().ok()).unwrap_or(20).clamp(1, WS_MAX_HZ);
    let topics = req.q("topics").unwrap_or("state,events");
    let (want_state, want_events) = (topics.contains("state"), topics.contains("events"));
    let _ = stream.set_read_timeout(Some(Duration::from_millis(10)));
    let mut ws = WebSocket::from_raw_socket(stream, Role::Server, None);
    let mut rx = hub.subscribe();
    let mut hello = hello(hub);
    hello["type"] = Value::from("hello");
    hello["rate"] = Value::from(hz);
    if ws.send(Message::text(hello.to_string())).is_err() {
        return;
    }
    if want_state {
        let first = format!(r#"{{"type":"state","data":{}}}"#, hub.latest());
        if ws.send(Message::text(first)).is_err() {
            return;
        }
    }
    let every = Duration::from_millis(1000 / hz as u64);
    let mut last = Instant::now();
    let mut pending: Option<Arc<str>> = None;
    loop {
        if hub.server_gen.load(Ordering::SeqCst) != gen || !hub.settings.lock().unwrap().enabled {
            let _ = ws.close(None);
            return;
        }
        match ws.read() {
            Ok(Message::Close(_)) => return,
            Ok(_) => {}
            Err(tungstenite::Error::Io(e))
                if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) => {}
            Err(_) => return,
        }
        loop {
            match rx.try_recv() {
                Ok(Msg::State(s)) => pending = Some(s),
                Ok(Msg::Event(e)) if want_events => {
                    if ws.send(Message::text(format!(r#"{{"type":"event","data":{e}}}"#))).is_err() {
                        return;
                    }
                }
                Ok(_) => {}
                Err(broadcast::error::TryRecvError::Lagged(_)) => {}
                Err(_) => break,
            }
        }
        if want_state && last.elapsed() >= every {
            if let Some(s) = pending.take() {
                last = Instant::now();
                if ws.send(Message::text(format!(r#"{{"type":"state","data":{s}}}"#))).is_err() {
                    return;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request(hub: &Arc<Hub>, request: &str) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let mut client = TcpStream::connect(addr).unwrap();
        client.write_all(request.replace("$PORT", &addr.port().to_string()).as_bytes()).unwrap();
        let (server, _) = listener.accept().unwrap();
        handle(hub, server, addr.port(), 0);
        std::io::read_to_string(client).unwrap()
    }

    #[test]
    fn host_must_be_this_endpoint() {
        assert!(host_ok(Some("127.0.0.1:47820"), 47820));
        assert!(host_ok(Some("localhost:47820"), 47820));
        assert!(!host_ok(Some("evil.example:47820"), 47820));
        assert!(!host_ok(Some("127.0.0.1:1"), 47820));
        assert!(!host_ok(None, 47820));
    }

    #[test]
    fn origins_are_exact_or_absent() {
        assert!(origin_ok(None, 47820));
        assert!(origin_ok(Some("http://127.0.0.1:47820"), 47820));
        assert!(origin_ok(Some("http://localhost:47820"), 47820));
        assert!(!origin_ok(Some("https://evil.example"), 47820));
        assert!(!origin_ok(Some("null"), 47820));
    }

    #[test]
    fn evil_origin_is_forbidden() {
        let hub = Hub::load(None, "test".into());
        let response =
            request(&hub, "GET /v1/health HTTP/1.1\r\nHost: 127.0.0.1:$PORT\r\nOrigin: https://evil.example\r\n\r\n");
        assert!(response.starts_with("HTTP/1.1 403"), "{response}");
    }

    #[test]
    fn no_origin_with_bearer_is_allowed_and_query_token_is_not() {
        let hub = Hub::load(None, "test".into());
        let token = hub.settings.lock().unwrap().token.clone();

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let mut client = TcpStream::connect(addr).unwrap();
        client
            .write_all(
                format!(
                    "GET /v1/hello HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nAuthorization: Bearer {token}\r\n\r\n",
                    addr.port()
                )
                .as_bytes(),
            )
            .unwrap();
        let (server, _) = listener.accept().unwrap();
        handle(&hub, server, addr.port(), 0);
        let response = std::io::read_to_string(client).unwrap();
        assert!(response.starts_with("HTTP/1.1 200"), "{response}");

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let mut client = TcpStream::connect(addr).unwrap();
        client
            .write_all(
                format!("GET /v1/hello?token={token} HTTP/1.1\r\nHost: 127.0.0.1:{}\r\n\r\n", addr.port()).as_bytes(),
            )
            .unwrap();
        let (server, _) = listener.accept().unwrap();
        handle(&hub, server, addr.port(), 0);
        let response = std::io::read_to_string(client).unwrap();
        assert!(response.starts_with("HTTP/1.1 401"), "{response}");
    }

    #[test]
    fn websocket_auth_uses_a_protocol_not_the_query() {
        let req = Request {
            method: "GET".into(),
            path: "/v1/stream".into(),
            query: vec![("token".into(), "query-secret".into())],
            headers: vec![("Sec-WebSocket-Protocol".into(), "mxb-token.header-secret".into())],
            body: Vec::new(),
        };
        assert_eq!(websocket_token_protocol(&req), Some(("mxb-token.header-secret", "header-secret")));
        assert_eq!(req.q("token"), Some("query-secret"));
    }

    #[test]
    fn ordinary_responses_never_add_wildcard_cors() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let client = TcpStream::connect(addr).unwrap();
        let (server, _) = listener.accept().unwrap();
        json_resp(&server, 200, &json!({ "ok": true }));
        drop(server);
        let text = std::io::read_to_string(client).unwrap();
        assert!(!text.to_ascii_lowercase().contains("access-control-allow-origin"));
    }

    #[test]
    fn tokens_compare_whole() {
        let hub = Hub::load(None, "t".into());
        let t = hub.settings.lock().unwrap().token.clone();
        assert_eq!(t.len(), 48);
        assert!(hub.token_ok(&t));
        assert!(!hub.token_ok(&t[..47]));
        assert!(!hub.token_ok(""));
        assert!(!hub.token_ok(&format!("{t}x")));
    }

    #[test]
    fn off_by_default() {
        assert!(!Settings::default().enabled);
    }

    #[test]
    fn mcp_batches_are_refused() {
        let hub = Hub::load(None, "t".into());
        let reply = mcp_reply(&json!([]), &hub).unwrap();
        assert_eq!(reply["error"]["code"], -32600);
    }
}
