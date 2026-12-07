//! A disk cache for remote thumbnails, served to the webview over a custom URI scheme.
//!
//! Both catalogs put remote URLs straight into `<img src>`, so every scroll through a grid
//! re-fetched the same images across the internet. This puts a cache in front of that, for
//! mxb-mods.com and mxbikes-shop.com alike.
//!
//! Why a URI scheme rather than a command returning base64: the shop catalog is ~1300 items.
//! Data URIs would hold tens of megabytes of inflated strings in React state, cost an IPC
//! round-trip per image, bypass the webview's own image cache, and defeat `loading="lazy"`
//! outright — you have to fetch an image to build its `src`, so nothing can be deferred. A
//! scheme URL is a short string the webview resolves only when the image scrolls into view.
//!
//! The frontend never constructs these URLs by hand; see `cachedImage()` in
//! `src/lib/imgcache.ts`, which uses Tauri's `convertFileSrc` because the scheme resolves to
//! a different shape on Windows than on macOS and Linux.

use crate::devdirs::AppDirs;
use percent_encoding::percent_decode_str;
use std::collections::hash_map::DefaultHasher;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, SystemTime};
use tauri::{AppHandle, Manager, UriSchemeResponder};

pub const SCHEME: &str = "imgcache";

/// Bumped when the on-disk layout changes, so old entries are dropped rather than misread.
const CACHE_DIR: &str = "img-v1";

/// The stores' hosts. `mxbikes-shop.b-cdn.net` is that store's own Bunny pull zone, named in
/// full rather than as `b-cdn.net` — that suffix is shared by every Bunny customer, and
/// matching it would open the proxy to all of them. A few dozen product descriptions embed
/// images from it.
///
/// MXB Hub serves everything from its own origin: a sweep of 40 listings, thumbnails, srcsets
/// and description markup included, found no host but `shop.mxb-hub.com`. It is listed as the
/// registrable domain anyway, which covers the subdomain it actually uses and any sibling the
/// store adds later.
const SHOP_HOSTS: [&str; 3] = ["mxbikes-shop.com", "mxbikes-shop.b-cdn.net", "mxb-hub.com"];

/// Is `host` one we're willing to fetch from?
///
/// Not paranoia: the scheme handler will fetch whatever URL it's handed, so without this it
/// would be a general-purpose proxy that any injected markup could aim anywhere.
///
/// The catalogs come from the game table rather than a list written out here, because a list
/// written out here is a list that gets forgotten: gpb-mods.com wasn't on it, so every GP
/// Bikes thumbnail was refused and Browse showed a grid of blank cards. A third title's
/// catalog is now covered the moment its `GameProfile` exists.
fn is_allowed(host: &str) -> bool {
    let under = |domain: &str| host == domain || host.ends_with(&format!(".{domain}"));
    crate::game::Game::ALL
        .iter()
        .any(|g| under(g.profile().catalog_domain))
        || SHOP_HOSTS.iter().any(|h| under(h))
}

/// Roughly a few thousand thumbnails. Generous, because the whole point is not refetching.
const MAX_CACHE_BYTES: u64 = 256 * 1024 * 1024;
/// How far below the cap a prune goes, so pruning is occasional rather than constant.
const PRUNE_TO: f64 = 0.8;

/// Concurrent image jobs, from starting the download until its body has either been rejected,
/// cached, or decoded and downscaled. The permit deliberately spans both network and CPU work:
/// releasing it as soon as a download finished let eight 32 MB bodies queue behind blocking
/// decodes while another eight downloads began, so a fast scroll could still grow without a
/// useful bound.
const MAX_CONCURRENT_IMAGE_JOBS: usize = 4;

/// …and how many of those may be MXB Hub's at once. See the gate in [`handle`] for why this
/// store gets its own, far smaller, number.
const MAX_CONCURRENT_HUB_FETCHES: usize = 2;

/// Ceiling on a single download.
///
/// The whole body is held in memory to be sniffed and downscaled, and being on the allowlist
/// says only where a URL points, never how big what it points at is: an `<img>` on a mod page
/// can name whatever its author uploaded. Uncapped, one such link costs however large that
/// file happens to be — and [`MAX_CONCURRENT_IMAGE_JOBS`] of them can be in flight at once, so
/// the grid decides how many times over. Generous for a card rendered around 300px wide: the
/// store's own product images, the largest thing normally seen here, are ~0.5 MB.
const MAX_FETCH_BYTES: usize = 32 * 1024 * 1024;

/// How a refusal was arrived at. Bumped when the reasoning below changes in a way that
/// could give a different answer for the same URL, which retires every row the old way wrote.
const MISS_VERSION: u32 = 3;

/// How long a URL that answered with nothing an image could be made of is left alone. Long,
/// because that is the answer least likely to change: a thumbnail a catalog 404s today, or an
/// `<img>` pointing at a file that was never an image, is the same tomorrow — and it is
/// exactly the URL a grid would otherwise re-ask for on every pass, every session.
const KEEP_DEAD: u64 = 7 * 24 * 60 * 60 * 1000;

/// How long a refusal that was about this moment rather than this URL is left alone — a robot
/// challenge, a timeout, a 5xx. Minutes, because the picture is probably still there.
const KEEP_BUSY: u64 = 5 * 60 * 1000;

/// The longest a block is left alone, however many times in a row it has come back. A 403 or a
/// robot challenge is about the client and the minute, not the picture, so it must never sit
/// out a week the way a 404 does: that is what left the store's cards blank for days.
const KEEP_BLOCKED_MAX: u64 = 6 * 60 * 60 * 1000;

/// The most refusals the book will hold. Oldest-checked rows go first.
const MAX_MISSES: usize = 4096;

/// Sweep for size every this many writes, plus once at startup.
const PRUNE_EVERY: u64 = 200;

// ───────────────────────────────── entry points ─────────────────────────────────

/// The scheme handler. Registered on the Builder in `main.rs`, so every window — including
/// the overlay — can use it.
pub fn handle(
    ctx: tauri::UriSchemeContext<'_, tauri::Wry>,
    request: http::Request<Vec<u8>>,
    responder: UriSchemeResponder,
) {
    let app = ctx.app_handle().clone();
    tauri::async_runtime::spawn(async move {
        responder.respond(serve(&app, request.uri().to_string()).await);
    });
}

/// Images handed to the webview this session, and how many bytes that came to. Read by
/// [`crate::memwatch`], which is trying to answer "what was the app doing when it grew?" —
/// a grid being scrolled looks very different here from an app nobody is touching.
static SERVED: AtomicU64 = AtomicU64::new(0);
static SERVED_BYTES: AtomicU64 = AtomicU64::new(0);

/// `(images, bytes)` served since launch.
pub fn traffic() -> (u64, u64) {
    (SERVED.load(Ordering::Relaxed), SERVED_BYTES.load(Ordering::Relaxed))
}

/// Drop superseded cache generations, and bring the current one under its size cap. Spawned
/// at startup so it never sits in front of the first image.
pub fn start_maintenance(app: &AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        if let Ok(root) = app.path().profile_cache_dir() {
            // Nothing will ever read these again.
            for old in ["img-cache"] {
                let _ = std::fs::remove_dir_all(root.join(old));
            }
        }
        prune(&app);
    });
}

// ───────────────────────────────── serving ─────────────────────────────────

async fn serve(app: &AppHandle, uri: String) -> http::Response<Vec<u8>> {
    let Some(url) = source_url(&uri) else {
        // A 403 rather than a 404: the request was understood and refused.
        return reply(403, "text/plain", b"blocked".to_vec());
    };
    let width = requested_width(&uri);

    match load(app, &url, width).await {
        Some((bytes, mime)) => {
            SERVED.fetch_add(1, Ordering::Relaxed);
            SERVED_BYTES.fetch_add(bytes.len() as u64, Ordering::Relaxed);
            reply(200, mime, bytes)
        }
        // `ModCard`'s existing `onError` fallback fires on this, exactly as it does for a
        // dead remote URL — so a miss degrades to the placeholder icon, not a broken image.
        None => reply(404, "text/plain", b"not cached".to_vec()),
    }
}

fn reply(status: u16, mime: &str, body: Vec<u8>) -> http::Response<Vec<u8>> {
    http::Response::builder()
        .status(status)
        .header("Content-Type", mime)
        // On Windows the scheme resolves to `http://imgcache.localhost`, a different origin
        // from the app's own. `<img>` doesn't need CORS, but a future `fetch` or canvas read
        // would hit an opaque wall without this.
        .header("Access-Control-Allow-Origin", "*")
        .header("Cache-Control", "public, max-age=31536000, immutable")
        .body(body)
        .unwrap_or_else(|_| http::Response::new(Vec::new()))
}

/// Recover the origin URL from the scheme request, and refuse anything off the allowlist.
///
/// `convertFileSrc` percent-encodes the whole URL into the path, and the scheme arrives as
/// `imgcache://localhost/<encoded>` (macOS, Linux) or `http://imgcache.localhost/<encoded>`
/// (Windows), so only the path is meaningful here.
fn source_url(uri: &str) -> Option<String> {
    let parsed = reqwest::Url::parse(uri).ok()?;
    let encoded = parsed.path().trim_start_matches('/');
    if encoded.is_empty() {
        return None;
    }
    let decoded = percent_decode_str(encoded).decode_utf8().ok()?;

    let url = reqwest::Url::parse(&decoded).ok()?;
    if url.scheme() != "https" {
        return None;
    }
    let host = url.host_str()?.to_ascii_lowercase();
    is_allowed(&host).then(|| prefer_cdn(url).to_string())
}

/// The store's Cloudflare-protected origin answers image requests with a 403 challenge, while
/// the same files load from its CDN host. Catalog pictures are therefore fetched from the CDN.
/// Only `/wp-content/uploads/` on exactly `mxbikes-shop.com` / `www.mxbikes-shop.com` is
/// rewritten; every other host and path is left alone. Done before the cache key is derived,
/// so the key stays the same however the catalog spells the URL.
fn prefer_cdn(url: reqwest::Url) -> reqwest::Url {
    let origin = matches!(url.host_str(), Some("mxbikes-shop.com" | "www.mxbikes-shop.com"));
    if origin && url.path().starts_with("/wp-content/uploads/") {
        let mut cdn = url.clone();
        if cdn.set_host(Some("cdn.mxbikes-shop.com")).is_ok() {
            return cdn;
        }
    }
    url
}

/// The `?w=` the caller asked for, if any.
///
/// `None` means "give me the original", which is what the detail gallery wants. The grid
/// asks for a width because the store has no thumbnail size — it serves 1000-1280px product
/// images for cards rendered around 300px wide, so caching the originals meant roughly
/// half a megabyte per card for pixels nobody sees.
fn requested_width(uri: &str) -> Option<u32> {
    let parsed = reqwest::Url::parse(uri).ok()?;
    let raw = parsed
        .query_pairs()
        .find(|(k, _)| k == "w")
        .map(|(_, v)| v.into_owned())?;
    // Bounded: the width is attacker-reachable in principle, and a giant value would ask
    // the encoder to allocate accordingly.
    raw.parse::<u32>().ok().filter(|w| (16..=4096).contains(w))
}

// ───────────────────────────────── cache ─────────────────────────────────

fn cache_root(app: &AppHandle) -> Option<PathBuf> {
    Some(app.path().profile_cache_dir().ok()?.join(CACHE_DIR))
}

/// `<root>/<first two hex chars>/<hash>.img`, so no single directory holds thousands of
/// entries. `DefaultHasher` matches `pkz.rs` and needs no dependency; its instability across
/// Rust versions is harmless here, since a changed hash only misses the cache.
///
/// The width is part of the key, so the grid's downscaled copy and the detail view's
/// original are separate entries rather than one overwriting the other.
fn entry_path(app: &AppHandle, url: &str, width: Option<u32>) -> Option<PathBuf> {
    let hash = format!("{:016x}", key_of(url, width));
    Some(cache_root(app)?.join(&hash[..2]).join(format!("{hash}.img")))
}

fn key_of(url: &str, width: Option<u32>) -> u64 {
    let mut hasher = DefaultHasher::new();
    url.hash(&mut hasher);
    width.hash(&mut hasher);
    hasher.finish()
}

async fn load(app: &AppHandle, url: &str, width: Option<u32>) -> Option<(Vec<u8>, &'static str)> {
    let path = entry_path(app, url, width)?;

    if let Some(hit) = read_entry(&path) {
        return Some(hit);
    }
    if recently_failed(app, url, width) {
        return None;
    }

    // Single-flight: the first caller for a URL fetches, the rest wait and then read what it
    // wrote. Without this, a grid painting twenty copies of one placeholder would fetch it
    // twenty times.
    let gate = inflight_gate(url, width);
    let _turn = gate.lock().await;
    if let Some(hit) = read_entry(&path) {
        return Some(hit);
    }

    // A second, much tighter gate for the store that counts requests. Everything else here is
    // fetched four at a time, which is enough to keep a grid's first paint moving; MXB Hub
    // answers that burst by deciding we are a robot and refusing the whole site, images and API
    // alike, for everyone on this address. Two at a time costs a moment on the first paint of a
    // page and nothing at all afterwards, because the entry is then on disk.
    //
    // Taken *before* the shared permit below, never inside it. The other way round, Hub
    // thumbnails queued for their two slots sat on all four shared ones, and with the Hub
    // challenged or stalling (thirty seconds a request) the merged Mods grid showed no
    // pictures from any catalog: every mxb-mods and Shop thumbnail waited behind the Hub's,
    // and a request that never finishes never errors, so the webview's fallback never ran.
    let _polite = if is_hub(url) {
        Some(hub_semaphore().acquire().await.ok()?)
    } else {
        None
    };
    // This permit stays alive through sniffing and (when requested) the blocking decode. A
    // completed download is still a large resident body, so it must not stop counting merely
    // because it is waiting for the CPU rather than the network.
    let _image_job = image_job_semaphore().acquire().await.ok()?;
    let bytes = fetch(url).await;

    let bytes = match bytes {
        Ok(bytes) => bytes,
        Err(why) => {
            log_refusal_once(url, why);
            remember_failure(app, url, width, why);
            return None;
        }
    };

    // Sniffing decides whether this is cacheable at all, so an origin that answers a dead
    // thumbnail with an HTML error page — or a Cloudflare block page — never gets stored as
    // an "image".
    let Some(mime) = sniff(&bytes) else {
        log::debug!("imgcache: {url} did not answer with a recognisable image");
        let why = if looks_like_html(&bytes) { Refusal::Blocked } else { Refusal::Dead };
        log_refusal_once(url, why);
        remember_failure(app, url, width, why);
        return None;
    };

    // Only the resized copy is stored. The original is what we just downloaded and it is far
    // larger than anything the grid renders; keeping both would double the cache for pixels
    // that are never drawn.
    let (bytes, mime) = match width {
        Some(w) => downscale(bytes, mime, w).await,
        None => (bytes, mime),
    };

    write_entry(&path, &bytes);
    maybe_prune(app);
    Some((bytes, mime))
}

/// Shrink an image to fit `width`, off the async runtime.
///
/// Falls back to the original bytes on any failure — an undecodable format, an encoder
/// error, or an image already smaller than asked for. A slightly-too-large thumbnail is a
/// far better outcome than a missing one, so nothing here is allowed to lose the image.
async fn downscale(bytes: Vec<u8>, mime: &'static str, width: u32) -> (Vec<u8>, &'static str) {
    // Animation doesn't survive a resize, and `image` would hand back only the first frame.
    if mime == "image/gif" {
        return (bytes, mime);
    }
    tokio::task::spawn_blocking(move || resize_blocking(&bytes, width).unwrap_or((bytes, mime)))
        .await
        .unwrap_or_else(|e| {
            log::warn!("imgcache: resize task failed: {e}");
            (Vec::new(), mime)
        })
}

fn resize_blocking(bytes: &[u8], width: u32) -> Option<(Vec<u8>, &'static str)> {
    use std::io::Cursor;

    let mut reader = image::ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .ok()?;
    let mut limits = image::Limits::default();
    limits.max_alloc = Some(64 * 1024 * 1024);
    limits.max_image_width = Some(8192);
    limits.max_image_height = Some(8192);
    reader.limits(limits);
    let img = reader.decode().ok()?;

    // Never upscale: a store image smaller than the grid asks for is already the right size,
    // and blowing it up would cost bytes to look worse.
    if img.width() <= width {
        return None;
    }
    let scaled = img.thumbnail(width, u32::MAX);

    // Transparency has to survive — a flattened PNG logo would gain a black box — so an
    // image with alpha only ever gets PNG.
    if scaled.color().has_alpha() {
        let mut png = Vec::new();
        scaled
            .write_to(&mut Cursor::new(&mut png), image::ImageFormat::Png)
            .ok()?;
        return (png.len() < bytes.len()).then_some((png, "image/png"));
    }

    // Otherwise try both and keep whichever is smaller. Photographs compress far better as
    // JPEG, but flat artwork — logos, plain-background product shots, the kind of thing a
    // mod store is full of — is often smaller as PNG, and picking JPEG blindly would make
    // those *bigger* and then get discarded by the check below, leaving the full-size
    // original in place. Trying both is one extra encode, once, off the async runtime.
    let rgb = image::DynamicImage::ImageRgb8(scaled.to_rgb8());
    let mut jpeg = Vec::new();
    rgb.write_to(&mut Cursor::new(&mut jpeg), image::ImageFormat::Jpeg)
        .ok()?;
    let mut png = Vec::new();
    rgb.write_to(&mut Cursor::new(&mut png), image::ImageFormat::Png)
        .ok()?;

    let (out, mime) = if jpeg.len() <= png.len() {
        (jpeg, "image/jpeg")
    } else {
        (png, "image/png")
    };

    // If the "optimised" copy still came out bigger, keep the original.
    (out.len() < bytes.len()).then_some((out, mime))
}

fn read_entry(path: &Path) -> Option<(Vec<u8>, &'static str)> {
    let bytes = std::fs::read(path).ok()?;
    let mime = sniff(&bytes)?;
    touch(path);
    Some((bytes, mime))
}

fn write_entry(path: &Path, bytes: &[u8]) {
    if let Some(parent) = path.parent() {
        if std::fs::create_dir_all(parent).is_err() {
            return;
        }
    }
    // Write beside, then rename, so a killed process can't leave a half-image that would
    // then be served — and sniffed — as a truncated file.
    let tmp = path.with_extension("part");
    if std::fs::write(&tmp, bytes).is_ok() && std::fs::rename(&tmp, path).is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
}

/// mtime doubles as the LRU stamp. Only restamp entries that are already a day old:
/// rewriting the timestamp on every scroll would be pure write amplification.
fn touch(path: &Path) {
    let Ok(meta) = std::fs::metadata(path) else {
        return;
    };
    let stale = meta
        .modified()
        .ok()
        .and_then(|m| SystemTime::now().duration_since(m).ok())
        .map(|age| age > Duration::from_secs(24 * 60 * 60))
        .unwrap_or(false);
    if stale {
        if let Ok(file) = std::fs::OpenOptions::new().write(true).open(path) {
            let _ = file.set_modified(SystemTime::now());
        }
    }
}

// ───────────────────────────────── fetching ─────────────────────────────────

/// Images are fetched with the same session as the catalog they belong to, so a
/// `cf_clearance` earned for a site applies to its images too.
///
/// Which site that is comes from the URL's host, not from the active game: the two catalogs
/// keep separate jars precisely because a clearance is scoped to the host that minted it, so
/// serving a gpb-mods.com thumbnail through mxb-mods.com's session — or, as it did before,
/// through the store's — sends a cookie that can only fail.
fn is_hub(url: &str) -> bool {
    reqwest::Url::parse(url)
        .ok()
        .and_then(|u| u.host_str().map(|h| h.to_ascii_lowercase()))
        .is_some_and(|h| h == "mxb-hub.com" || h.ends_with(".mxb-hub.com"))
}

fn hub_semaphore() -> &'static tokio::sync::Semaphore {
    static SEM: OnceLock<tokio::sync::Semaphore> = OnceLock::new();
    SEM.get_or_init(|| tokio::sync::Semaphore::new(MAX_CONCURRENT_HUB_FETCHES))
}

fn client_for(url: &str) -> Option<&'static reqwest::Client> {
    static MXB: OnceLock<Option<reqwest::Client>> = OnceLock::new();
    static GPB: OnceLock<Option<reqwest::Client>> = OnceLock::new();
    static SHOP: OnceLock<Option<reqwest::Client>> = OnceLock::new();

    let host = reqwest::Url::parse(url).ok()?.host_str()?.to_ascii_lowercase();
    let under = |domain: &str| host == domain || host.ends_with(&format!(".{domain}"));

    let catalog = |slot: &'static OnceLock<Option<reqwest::Client>>, site| {
        slot.get_or_init(|| crate::mxb_session::client_builder_for(site).build().ok())
            .as_ref()
    };
    if under(crate::mxb_session::MXB_SITE.domain) {
        catalog(&MXB, &crate::mxb_session::MXB_SITE)
    } else if under(crate::mxb_session::GPB_SITE.domain) {
        catalog(&GPB, &crate::mxb_session::GPB_SITE)
    } else if under("mxb-hub.com") {
        // MXB Hub's images are behind the same rate-based robot challenge as its API, so they
        // have to be fetched with the client that holds the clearance. Sending them through
        // the store client below is what left the grid full of placeholder icons: every
        // thumbnail came back as a 202 of challenge HTML.
        crate::mods::hub::client().ok()
    } else {
        SHOP.get_or_init(|| crate::shop_catalog_session::client_builder().build().ok())
            .as_ref()
    }
}

async fn fetch(url: &str) -> Result<Vec<u8>, Refusal> {
    use futures_util::StreamExt;

    let resp = client_for(url)
        .ok_or(Refusal::Busy)?
        .get(url)
        .header("accept", "image/avif,image/webp,image/*,*/*;q=0.8")
        .send()
        .await
        // A connection that never landed says nothing about the URL, only about the minute
        // it was tried in.
        .map_err(|_| Refusal::Busy)?;
    // A robot challenge is a `202` full of HTML, which `is_success` waves through — so
    // without this the cache would happily store a web page under an image's name and keep
    // serving it long after the challenge was cleared. Refused rather than retried: the
    // catalog request alongside it is what triggers the handshake, and a page of thumbnails
    // all trying to solve the same challenge is the request storm that caused it.
    if crate::mods::hub::challenged(&resp) {
        log::debug!("imgcache: {url} came back as a robot challenge — not caching it");
        return Err(Refusal::Blocked);
    }
    if !resp.status().is_success() {
        let why = refusal_for(resp.status());
        log_once(
            format!("{}:{}", host_of(url), resp.status().as_u16()),
            format!("imgcache: {} answered {} ({})", host_of(url), resp.status(), why.tag()),
        );
        return Err(why);
    }

    // Refuse an oversized body before a byte of it is read, when the origin says how big it
    // is...
    if let Some(len) = resp.content_length() {
        if len > MAX_FETCH_BYTES as u64 {
            log::warn!("imgcache: {url} declares {len} bytes, past the cap — not fetching it");
            return Err(Refusal::Dead);
        }
    }
    // ...and again as it arrives, because that header is optional and can be wrong. Streaming
    // rather than `bytes()` also stops the body being held twice over: once whole, once copied
    // into a `Vec`.
    let mut body: Vec<u8> = Vec::new();
    let mut chunks = resp.bytes_stream();
    while let Some(chunk) = chunks.next().await {
        let chunk = chunk.map_err(|_| Refusal::Busy)?;
        if !push_capped(&mut body, &chunk) {
            log::warn!("imgcache: {url} went past the cap mid-download — dropped");
            return Err(Refusal::Dead);
        }
    }
    Ok(body)
}

fn host_of(url: &str) -> String {
    reqwest::Url::parse(url)
        .ok()
        .and_then(|u| u.host_str().map(str::to_ascii_lowercase))
        .unwrap_or_default()
}

/// Say a host refused us, once per host and reason a session.
///
/// Refusals were debug-only, so a report of "no pictures anywhere" came with a log that had
/// nothing to say about pictures at all. Once each is enough to tell a challenged catalog from
/// a dead connection, without a line per thumbnail.
fn log_refusal_once(url: &str, why: Refusal) {
    let host = host_of(url);
    log_once(
        format!("{host}:{}", why.tag()),
        format!("imgcache: {host} refused a thumbnail ({}); the webview loads it direct", why.tag()),
    );
}

fn log_once(key: String, line: String) {
    static SEEN: OnceLock<Mutex<std::collections::HashSet<String>>> = OnceLock::new();
    if lock(SEEN.get_or_init(Default::default)).insert(key) {
        log::info!("{line}");
    }
}

/// What a status code says about the URL rather than the moment.
///
/// A 404 or a 410 is the file, and that doesn't change on the next scroll. A 401 or 403 is a
/// bot filter or a hotlink rule deciding against this client right now, so it is retried with
/// a backoff rather than written off. A 429 or a 5xx is the server having a minute.
fn refusal_for(status: http::StatusCode) -> Refusal {
    match status.as_u16() {
        404 | 410 | 400 => Refusal::Dead,
        401 | 403 => Refusal::Blocked,
        _ => Refusal::Busy,
    }
}

/// A body that is a web page where a picture was asked for: a challenge or block page served
/// with a 200. That is the filter talking, not the file, so it is not a reason to give up.
fn looks_like_html(bytes: &[u8]) -> bool {
    let head: Vec<u8> = bytes
        .iter()
        .copied()
        .skip_while(|b| b.is_ascii_whitespace())
        .take(64)
        .map(|b| b.to_ascii_lowercase())
        .collect();
    head.starts_with(b"<!doctype html") || head.starts_with(b"<html") || head.starts_with(b"<head")
}

/// Append `chunk`, unless doing so would take `body` past [`MAX_FETCH_BYTES`].
///
/// Returns whether it was appended. The check is against the total rather than the chunk, so
/// a body arriving in small pieces can't walk past the ceiling one piece at a time.
fn push_capped(body: &mut Vec<u8>, chunk: &[u8]) -> bool {
    if body.len().saturating_add(chunk.len()) > MAX_FETCH_BYTES {
        return false;
    }
    body.extend_from_slice(chunk);
    true
}

fn image_job_semaphore() -> &'static tokio::sync::Semaphore {
    static SEM: OnceLock<tokio::sync::Semaphore> = OnceLock::new();
    SEM.get_or_init(|| tokio::sync::Semaphore::new(MAX_CONCURRENT_IMAGE_JOBS))
}

fn inflight_gate(url: &str, width: Option<u32>) -> Arc<tokio::sync::Mutex<()>> {
    static GATES: OnceLock<Mutex<HashMap<u64, Arc<tokio::sync::Mutex<()>>>>> = OnceLock::new();
    let gates = GATES.get_or_init(|| Mutex::new(HashMap::new()));
    let mut gates = lock(gates);
    // Bounded, so a long session can't accumulate a gate per image ever seen.
    if gates.len() > 4096 {
        gates.clear();
    }
    gates.entry(key_of(url, width)).or_default().clone()
}

// ───────────────────────── remembering refusals ─────────────────────────

/// Why a URL didn't come back as an image.
///
/// The distinction is the whole point of writing refusals down: one of these is about the
/// URL and one is about the minute it was asked in, and they are worth remembering for very
/// different lengths of time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Refusal {
    /// There is nothing here to fetch — a 404, a body that was never an image, a file past
    /// the cap. Asking again tomorrow gets the same answer.
    Dead,
    /// The origin wouldn't answer *now* — a 429, a 5xx, a dropped connection.
    Busy,
    /// A bot filter said no — a 401/403, an `SG-Captcha` challenge, a block page. Retried
    /// after [`KEEP_BUSY`], doubling on each repeat up to [`KEEP_BLOCKED_MAX`].
    Blocked,
}

impl Refusal {
    fn tag(self) -> &'static str {
        match self {
            Refusal::Dead => "dead",
            Refusal::Busy => "busy",
            Refusal::Blocked => "blocked",
        }
    }
}

/// One refused URL, keyed by the same hash the cache entry would have used.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
struct Miss {
    /// `"dead"` or `"busy"`; see [`Refusal`]. Anything else reads as busy, which is the
    /// forgiving way round.
    reason: String,
    /// Milliseconds since the epoch, from when the fetch was refused.
    checked: u64,
    /// The [`MISS_VERSION`] that wrote this row.
    version: u32,
    /// How many blocks in a row, for the backoff. Zero for any other reason.
    strikes: u32,
}

impl Miss {
    fn new(why: Refusal, now: u64) -> Self {
        let strikes = u32::from(why == Refusal::Blocked);
        Self { reason: why.tag().into(), checked: now, version: MISS_VERSION, strikes }
    }

    /// The row to write for a refusal, given the one already there. A block that keeps
    /// coming back backs off; anything else starts over.
    fn next(prev: Option<&Miss>, why: Refusal, now: u64) -> Self {
        let mut row = Self::new(why, now);
        if why == Refusal::Blocked {
            if let Some(p) = prev.filter(|p| p.reason == Refusal::Blocked.tag()) {
                row.strikes = p.strikes.saturating_add(1);
            }
        }
        row
    }

    /// Still worth believing at `now`.
    fn fresh(&self, now: u64) -> bool {
        if self.version != MISS_VERSION {
            return false;
        }
        let keep = if self.reason == Refusal::Dead.tag() {
            KEEP_DEAD
        } else if self.reason == Refusal::Blocked.tag() {
            let doublings = self.strikes.saturating_sub(1).min(16);
            KEEP_BUSY.saturating_mul(1u64 << doublings).min(KEEP_BLOCKED_MAX)
        } else {
            KEEP_BUSY
        };
        now.saturating_sub(self.checked) < keep
    }
}

/// Every refusal worth remembering, keyed by the cache key's hex.
type MissBook = HashMap<String, Miss>;

fn miss_key(url: &str, width: Option<u32>) -> String {
    format!("{:016x}", key_of(url, width))
}

/// Beside the cache rather than inside it: [`prune`] walks `CACHE_DIR` deleting whatever it
/// finds by age, and the book is not a thumbnail.
fn miss_path(app: &AppHandle) -> Option<PathBuf> {
    Some(app.path().profile_cache_dir().ok()?.join("image-misses.json"))
}

/// The book, in memory for the run and written through on every new refusal.
///
/// It is on disk because what it saves is a whole session's worth of doomed requests: a
/// catalog full of dead thumbnails, or a description embedding an image that was never
/// there, used to be re-asked five minutes later and again from scratch on every launch.
fn miss_book(app: &AppHandle) -> &'static Mutex<MissBook> {
    static BOOK: OnceLock<Mutex<MissBook>> = OnceLock::new();
    BOOK.get_or_init(|| {
        let book = miss_path(app)
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|text| serde_json::from_str::<MissBook>(&text).ok())
            .unwrap_or_default();
        Mutex::new(book)
    })
}

fn recently_failed(app: &AppHandle, url: &str, width: Option<u32>) -> bool {
    let book = lock(miss_book(app));
    book.get(&miss_key(url, width))
        .is_some_and(|m| m.fresh(crate::trackbook::now_ms()))
}

/// Write a refusal down, and the book back to disk.
///
/// Best-effort: a book we couldn't write costs a repeated request next launch, not an error.
fn remember_failure(app: &AppHandle, url: &str, width: Option<u32>, why: Refusal) {
    let now = crate::trackbook::now_ms();
    let snapshot = {
        let mut book = lock(miss_book(app));
        let key = miss_key(url, width);
        let row = Miss::next(book.get(&key), why, now);
        book.insert(key, row);
        prune_misses(&mut book, now);
        book.clone()
    };
    write_misses(app, &snapshot);
}

/// Drop what has aged out, then the oldest rows until the book fits.
fn prune_misses(book: &mut MissBook, now: u64) {
    // A block that has served its time is kept a while longer anyway, so the next refusal can
    // see the streak and back off further instead of starting over at five minutes.
    book.retain(|_, m| {
        m.fresh(now)
            || (m.version == MISS_VERSION
                && m.reason == Refusal::Blocked.tag()
                && now.saturating_sub(m.checked) < 2 * KEEP_BLOCKED_MAX)
    });
    if book.len() <= MAX_MISSES {
        return;
    }
    let mut ages: Vec<(u64, String)> = book.iter().map(|(k, m)| (m.checked, k.clone())).collect();
    ages.sort_unstable();
    for (_, key) in ages.into_iter().take(book.len() - MAX_MISSES) {
        book.remove(&key);
    }
}

fn write_misses(app: &AppHandle, book: &MissBook) {
    let Some(p) = miss_path(app) else { return };
    if let Some(dir) = p.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Ok(text) = serde_json::to_string(book) {
        if let Err(e) = std::fs::write(&p, text) {
            log::warn!("imgcache: couldn't write {}: {e}", p.display());
        }
    }
}

/// Poison-tolerant: a panic in one request must not disable every thumbnail afterwards.
fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

// ───────────────────────────────── sniffing ─────────────────────────────────

/// The content type, from the bytes rather than the origin's `Content-Type` header.
///
/// Deciding from the bytes is both more robust — misconfigured origins mislabel images all
/// the time — and the check that keeps non-images out of the cache entirely.
///
/// SVG is deliberately absent. It is a scripting-capable format, and the app renders in a
/// webview with no CSP; an SVG "thumbnail" from a remote catalog is not something to serve
/// back to ourselves.
fn sniff(bytes: &[u8]) -> Option<&'static str> {
    const PNG: &[u8] = &[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
    if bytes.starts_with(PNG) {
        return Some("image/png");
    }
    if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        return Some("image/jpeg");
    }
    if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        return Some("image/gif");
    }
    if bytes.len() >= 12 && bytes.starts_with(b"RIFF") && &bytes[8..12] == b"WEBP" {
        return Some("image/webp");
    }
    // AVIF and friends: an ISO-BMFF box whose brand says it's an image.
    if bytes.len() >= 12 && &bytes[4..8] == b"ftyp" {
        let brand = &bytes[8..12];
        if brand == b"avif" || brand == b"avis" {
            return Some("image/avif");
        }
    }
    None
}

// ───────────────────────────────── eviction ─────────────────────────────────

fn maybe_prune(app: &AppHandle) {
    static WRITES: AtomicU64 = AtomicU64::new(0);
    if WRITES.fetch_add(1, Ordering::Relaxed) % PRUNE_EVERY != PRUNE_EVERY - 1 {
        return;
    }
    let app = app.clone();
    tauri::async_runtime::spawn(async move { prune(&app) });
}

/// Oldest-first by mtime until the cache is back under [`PRUNE_TO`] of its cap.
fn prune(app: &AppHandle) {
    let Some(root) = cache_root(app) else { return };
    if !root.exists() {
        return;
    }

    let mut entries: Vec<(PathBuf, u64, SystemTime)> = Vec::new();
    let mut total: u64 = 0;
    for entry in walkdir::WalkDir::new(&root)
        .max_depth(2)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_file())
    {
        let Ok(meta) = entry.metadata() else { continue };
        let modified = meta.modified().unwrap_or(SystemTime::UNIX_EPOCH);
        total += meta.len();
        entries.push((entry.into_path(), meta.len(), modified));
    }

    if total <= MAX_CACHE_BYTES {
        return;
    }

    entries.sort_by_key(|(_, _, modified)| *modified);
    let target = (MAX_CACHE_BYTES as f64 * PRUNE_TO) as u64;
    let mut removed = 0u64;
    for (path, size, _) in entries {
        if total <= target {
            break;
        }
        if std::fs::remove_file(&path).is_ok() {
            total = total.saturating_sub(size);
            removed += 1;
        }
    }
    log::info!("imgcache: pruned {removed} entries, now ~{} MB", total / 1_048_576);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn encoded(url: &str) -> String {
        // What `convertFileSrc` produces on macOS and Linux.
        format!(
            "imgcache://localhost/{}",
            percent_encoding::utf8_percent_encode(url, percent_encoding::NON_ALPHANUMERIC)
        )
    }

    #[test]
    fn a_body_within_the_cap_is_kept() {
        let mut body = Vec::new();
        assert!(push_capped(&mut body, &[1, 2, 3]));
        assert!(push_capped(&mut body, &[4, 5]));
        assert_eq!(body, [1, 2, 3, 4, 5]);
    }

    /// The bug: the cap has to be on the running total. Checking each chunk on its own lets a
    /// body of any size through as long as it arrives in small enough pieces — which is how
    /// bodies arrive.
    #[test]
    fn small_chunks_cannot_walk_past_the_cap() {
        let mut body = vec![0u8; MAX_FETCH_BYTES - 1];
        assert!(push_capped(&mut body, &[1]), "the last byte that fits");
        assert_eq!(body.len(), MAX_FETCH_BYTES);
        assert!(!push_capped(&mut body, &[1]), "one past the cap");
        assert_eq!(body.len(), MAX_FETCH_BYTES, "a refused chunk leaves nothing behind");
    }

    #[test]
    fn a_single_oversized_chunk_is_refused_whole() {
        let mut body = Vec::new();
        assert!(!push_capped(&mut body, &vec![0u8; MAX_FETCH_BYTES + 1]));
        assert!(body.is_empty());
    }

    #[tokio::test]
    async fn image_jobs_are_bounded_until_their_permits_are_released() {
        let gate = image_job_semaphore();
        let mut held = Vec::new();
        for _ in 0..MAX_CONCURRENT_IMAGE_JOBS {
            held.push(gate.acquire().await.expect("image-job permit"));
        }

        assert!(
            gate.try_acquire().is_err(),
            "a completed body waiting to decode must still block another download"
        );
        drop(held.pop());
        assert!(
            gate.try_acquire().is_ok(),
            "dropping the whole-job permit admits one more image"
        );

        assert_eq!(MAX_CONCURRENT_IMAGE_JOBS * MAX_FETCH_BYTES, 128 * 1024 * 1024);
    }

    #[test]
    fn accepts_the_catalog_origins_and_their_cdns() {
        for url in [
            "https://mxb-mods.com/wp-content/uploads/a.jpg",
            "https://gpb-mods.com/wp-content/uploads/a.jpg",
            "https://mxbikes-shop.com/img/1.png",
            "https://cdn.mxbikes-shop.com/img/1.png",
            // The store's Bunny pull zone — where some product descriptions embed from.
            "https://mxbikes-shop.b-cdn.net/wp-content/uploads/2024/05/a.jpg",
            // MXB Hub serves its product images from its own origin.
            "https://shop.mxb-hub.com/wp-content/uploads/2026/08/a.png",
            "https://mxb-hub.com/wp-content/uploads/2026/08/a.png",
        ] {
            assert_eq!(source_url(&encoded(url)).as_deref(), Some(url), "{url}");
        }
    }

    /// A lookalike host must not ride in on a store's name — the handler fetches whatever it
    /// is handed, and product descriptions are markup written by other people.
    #[test]
    fn a_lookalike_store_host_is_refused() {
        for url in [
            "https://mxb-hub.com.evil.com/x.png",
            "https://evil-mxb-hub.com/x.png",
            "https://mxb-hub.co/x.png",
        ] {
            assert!(source_url(&encoded(url)).is_none(), "{url} must be refused");
        }
    }

    /// Every catalog the app can browse has to be fetchable, or that title's Browse is a
    /// grid of blank cards — which is exactly what shipped for GP Bikes. Driven off the game
    /// table so adding a title can't quietly leave its thumbnails refused.
    #[test]
    fn every_titles_catalog_is_fetchable() {
        for game in crate::game::Game::ALL {
            let url = format!(
                "https://{}/wp-content/uploads/2026/01/thumb.jpg",
                game.profile().catalog_domain,
            );
            assert_eq!(
                source_url(&encoded(&url)).as_deref(),
                Some(url.as_str()),
                "{} browses {} — its images must load",
                game.id(),
                game.profile().catalog_domain,
            );
        }
    }

    /// End-to-end against the live catalog: take a real thumbnail off gpb-mods.com's API,
    /// put it through the same three steps a `<img src="imgcache://…">` does — allowlist,
    /// session-picked client, fetch — and check what comes back is a real image the cache
    /// would serve. The unit tests above prove the allowlist; only this proves a GP Bikes
    /// card actually gets pixels.
    ///
    /// Ignored by default because it hits the network. Run it with
    /// `cargo test gp_bikes_thumbnails_really_load -- --ignored --nocapture`.
    #[tokio::test]
    #[ignore = "hits live gpb-mods.com"]
    async fn gp_bikes_thumbnails_really_load() {
        let api = "https://gpb-mods.com/wp-json/wp/v2/posts\
                   ?categories=18&per_page=1&_embed=wp:featuredmedia";
        let posts: serde_json::Value = reqwest::get(api).await.unwrap().json().await.unwrap();
        let origin = posts[0]["_embedded"]["wp:featuredmedia"][0]["source_url"]
            .as_str()
            .expect("the catalog gives its posts a featured image")
            .to_string();

        let url = source_url(&encoded(&origin)).expect("a GP thumbnail must not be refused");
        let bytes = fetch(&url).await.expect("and it must actually fetch");
        let mime = sniff(&bytes).expect("what comes back has to be an image");
        assert!(bytes.len() > 1024, "{mime} of only {} bytes", bytes.len());
        println!("{origin}\n  -> {mime}, {} bytes", bytes.len());
    }

    /// The pull zone is allowed by its full name. `b-cdn.net` is Bunny's shared domain, so
    /// letting the suffix through would hand the proxy to every other Bunny customer.
    #[test]
    fn another_bunny_customer_is_not_covered_by_the_pull_zone() {
        for url in [
            "https://someone-else.b-cdn.net/x.png",
            "https://b-cdn.net/x.png",
            "https://evil-mxbikes-shop.b-cdn.net/x.png",
        ] {
            assert!(source_url(&encoded(url)).is_none(), "{url} must be refused");
        }
    }

    #[test]
    fn refuses_anything_that_would_make_it_an_open_proxy() {
        for url in [
            "https://evil.example.com/x.png",
            "http://mxb-mods.com/x.png",
            "file:///etc/passwd",
            // A lookalike must not pass the suffix check.
            "https://notmxb-mods.com/x.png",
            "https://mxb-mods.com.evil.example/x.png",
        ] {
            assert!(source_url(&encoded(url)).is_none(), "{url} must be refused");
        }
    }

    /// Windows resolves the scheme to a different shape; the handler must read both.
    #[test]
    fn reads_the_windows_form_of_the_scheme_url() {
        let url = "https://mxb-mods.com/a.jpg";
        let windows = format!(
            "http://imgcache.localhost/{}",
            percent_encoding::utf8_percent_encode(url, percent_encoding::NON_ALPHANUMERIC)
        );
        assert_eq!(source_url(&windows).as_deref(), Some(url));
    }

    #[test]
    fn an_empty_path_is_refused_rather_than_fetched() {
        assert!(source_url("imgcache://localhost/").is_none());
        assert!(source_url("imgcache://localhost").is_none());
    }

    #[test]
    fn sniffs_the_raster_formats_a_catalog_serves() {
        assert_eq!(sniff(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]), Some("image/png"));
        assert_eq!(sniff(&[0xFF, 0xD8, 0xFF, 0xE0]), Some("image/jpeg"));
        assert_eq!(sniff(b"GIF89a....."), Some("image/gif"));
        assert_eq!(sniff(b"RIFF\0\0\0\0WEBPVP8 "), Some("image/webp"));
        assert_eq!(sniff(b"\0\0\0\x20ftypavif"), Some("image/avif"));
    }

    #[test]
    fn refuses_to_cache_things_that_are_not_images() {
        assert_eq!(sniff(b"<!DOCTYPE html><html>"), None, "an HTML error page");
        assert_eq!(
            sniff(b"<html><title>Attention Required! | Cloudflare</title>"),
            None,
            "a Cloudflare block page must never be stored as a thumbnail"
        );
        assert_eq!(sniff(br#"<svg xmlns="http://www.w3.org/2000/svg">"#), None, "SVG can script");
        assert_eq!(sniff(b"<?xml version=\"1.0\"?><svg>"), None);
        assert_eq!(sniff(b""), None);
        assert_eq!(sniff(b"RIFF"), None, "truncated, not a webp");
    }

    /// The saving: a thumbnail that isn't there is left alone for days, while a store that
    /// was merely busy gets another chance in minutes.
    #[test]
    fn a_dead_url_is_left_alone_far_longer_than_a_busy_one() {
        let now = 10 * KEEP_DEAD;
        let dead = Miss::new(Refusal::Dead, now - KEEP_BUSY - 1);
        let busy = Miss::new(Refusal::Busy, now - KEEP_BUSY - 1);
        assert!(dead.fresh(now), "a 404 is still a 404 five minutes later");
        assert!(!busy.fresh(now), "a challenge is worth another look soon");
        assert!(!Miss::new(Refusal::Dead, now - KEEP_DEAD - 1).fresh(now));
    }

    /// The bug: a 403 or a robot challenge was filed as dead, so a store's cards stayed blank
    /// for a week after the filter had long since let go.
    #[test]
    fn a_block_is_retried_in_minutes_not_days() {
        let now = 10 * KEEP_DEAD;
        let first = Miss::next(None, Refusal::Blocked, now - KEEP_BUSY - 1);
        assert!(!first.fresh(now), "first block: another look after five minutes");
        assert!(first.fresh(now - 2), "but not before");
    }

    #[test]
    fn a_block_that_keeps_coming_back_backs_off_up_to_a_ceiling() {
        let now = 10 * KEEP_DEAD;
        let mut row = Miss::next(None, Refusal::Blocked, now);
        row = Miss::next(Some(&row), Refusal::Blocked, now);
        assert_eq!(row.strikes, 2);
        assert!(Miss { checked: now - KEEP_BUSY - 1, ..row.clone() }.fresh(now), "doubled");
        assert!(!Miss { checked: now - 2 * KEEP_BUSY - 1, ..row.clone() }.fresh(now));
        for _ in 0..40 {
            row = Miss::next(Some(&row), Refusal::Blocked, now);
        }
        assert!(!Miss { checked: now - KEEP_BLOCKED_MAX - 1, ..row.clone() }.fresh(now), "capped");
        // A different answer starts the count over.
        let busy = Miss::next(Some(&row), Refusal::Busy, now);
        assert_eq!(busy.strikes, 0);
    }

    #[test]
    fn a_challenge_page_in_place_of_an_image_is_a_block_not_a_dead_url() {
        assert!(looks_like_html(b"  <!DOCTYPE html><html><head><title>Robot Challenge"));
        assert!(looks_like_html(b"<html><body>sgcaptcha</body></html>"));
        assert!(!looks_like_html(&[0x89, b'P', b'N', b'G']));
        assert!(!looks_like_html(b""));
    }

    fn cdn(u: &str) -> String {
        prefer_cdn(reqwest::Url::parse(u).unwrap()).to_string()
    }

    #[test]
    fn origin_uploads_are_fetched_from_the_cdn() {
        assert_eq!(
            cdn("https://mxbikes-shop.com/wp-content/uploads/2024/05/a.jpg"),
            "https://cdn.mxbikes-shop.com/wp-content/uploads/2024/05/a.jpg"
        );
        assert_eq!(
            cdn("https://www.mxbikes-shop.com/wp-content/uploads/a.png"),
            "https://cdn.mxbikes-shop.com/wp-content/uploads/a.png"
        );
    }

    #[test]
    fn the_query_string_survives_the_rewrite() {
        assert_eq!(
            cdn("https://mxbikes-shop.com/wp-content/uploads/a.jpg?ver=3&x=1"),
            "https://cdn.mxbikes-shop.com/wp-content/uploads/a.jpg?ver=3&x=1"
        );
    }

    #[test]
    fn other_hosts_and_paths_are_not_rewritten() {
        for u in [
            "https://cdn.mxbikes-shop.com/wp-content/uploads/a.jpg",
            "https://mxbikes-shop.com/product/some-bike/",
            "https://mxbikes-shop.com/wp-content/plugins/a.jpg",
            "https://mxbikes-shop.com/wp-content/uploads",
            "https://evil-mxbikes-shop.com/wp-content/uploads/a.jpg",
            "https://mxbikes-shop.b-cdn.net/wp-content/uploads/a.jpg",
            "https://mxb-mods.com/wp-content/uploads/a.jpg",
            "https://shop.mxb-hub.com/wp-content/uploads/a.jpg",
        ] {
            assert_eq!(cdn(u), u);
        }
    }

    #[test]
    fn source_url_rewrites_before_the_cache_key() {
        let enc = "https%3A%2F%2Fmxbikes-shop.com%2Fwp-content%2Fuploads%2Fa.jpg";
        let got = source_url(&format!("http://imgcache.localhost/{enc}?w=300")).unwrap();
        assert_eq!(got, "https://cdn.mxbikes-shop.com/wp-content/uploads/a.jpg");
    }

    /// Blocks recorded by 0.20.0/0.20.1 (origin 403s) must be dropped on upgrade.
    #[test]
    fn blocked_rows_from_the_previous_version_are_dropped() {
        let now = 1_000_000;
        let old = Miss { version: MISS_VERSION - 1, ..Miss::new(Refusal::Blocked, now) };
        assert!(!old.fresh(now));
        assert!(Miss::new(Refusal::Blocked, now).fresh(now));
    }

    /// Rows a build before the fix wrote (403s filed dead for a week) must not outlive it.
    #[test]
    fn a_row_written_by_an_older_way_of_refusing_is_never_used() {
        let now = 10 * KEEP_DEAD;
        let stale = Miss { version: MISS_VERSION - 1, ..Miss::new(Refusal::Dead, now) };
        assert!(!stale.fresh(now));
    }

    /// An unreadable row must not refuse a picture for a week on the strength of a word we
    /// don't recognise.
    #[test]
    fn an_unknown_reason_is_treated_as_the_forgiving_one() {
        let now = 10 * KEEP_DEAD;
        let odd = Miss { reason: "something else".into(), ..Miss::new(Refusal::Dead, now) };
        assert!(odd.fresh(now));
        assert!(!Miss { checked: now - KEEP_BUSY - 1, ..odd }.fresh(now));
    }

    #[test]
    fn a_width_is_refused_on_its_own_merits() {
        let url = "https://mxb-mods.com/gone.jpg";
        assert_ne!(miss_key(url, None), miss_key(url, Some(600)));
    }

    /// What the status code is taken to mean. A 404 is the file and a 429 is the moment.
    #[test]
    fn a_status_code_says_whether_the_url_or_the_moment_refused() {
        use http::StatusCode;
        assert_eq!(refusal_for(StatusCode::NOT_FOUND), Refusal::Dead);
        assert_eq!(refusal_for(StatusCode::GONE), Refusal::Dead);
        assert_eq!(refusal_for(StatusCode::FORBIDDEN), Refusal::Blocked);
        assert_eq!(refusal_for(StatusCode::UNAUTHORIZED), Refusal::Blocked);
        assert_eq!(refusal_for(StatusCode::TOO_MANY_REQUESTS), Refusal::Busy);
        assert_eq!(refusal_for(StatusCode::BAD_GATEWAY), Refusal::Busy);
        assert_eq!(refusal_for(StatusCode::SERVICE_UNAVAILABLE), Refusal::Busy);
    }

    #[test]
    fn pruning_misses_drops_what_aged_out_then_the_coldest() {
        let now = 10 * KEEP_DEAD;
        let mut book = MissBook::new();
        book.insert("gone".into(), Miss::new(Refusal::Busy, now - KEEP_BUSY - 1));
        for i in 0..MAX_MISSES + 10 {
            book.insert(format!("m{i}"), Miss::new(Refusal::Dead, now - i as u64));
        }
        prune_misses(&mut book, now);
        assert!(!book.contains_key("gone"), "an aged-out row goes first");
        assert_eq!(book.len(), MAX_MISSES);
        assert!(book.contains_key("m0"), "the most recent refusal stays");
        assert!(!book.contains_key(&format!("m{}", MAX_MISSES + 9)), "the coldest goes");
    }

    /// The book has to survive a restart — re-asking for a session's worth of dead
    /// thumbnails on every launch is the traffic this is here to stop.
    #[test]
    fn the_book_survives_a_round_trip_through_json() {
        let mut book = MissBook::new();
        book.insert("abc".into(), Miss::new(Refusal::Dead, 1_700_000_000_000));
        let text = serde_json::to_string(&book).unwrap();
        assert_eq!(serde_json::from_str::<MissBook>(&text).unwrap(), book);
    }

    #[test]
    fn the_requested_width_is_read_and_bounded() {
        let base = "imgcache://localhost/https%3A%2F%2Fmxb-mods.com%2Fa.jpg";
        assert_eq!(requested_width(base), None, "no ?w= means the original");
        assert_eq!(requested_width(&format!("{base}?w=600")), Some(600));
        assert_eq!(requested_width(&format!("{base}?w=0")), None, "too small");
        assert_eq!(requested_width(&format!("{base}?w=99999")), None, "too large");
        assert_eq!(requested_width(&format!("{base}?w=abc")), None);
    }

    #[test]
    fn a_width_makes_a_distinct_cache_entry() {
        let url = "https://mxb-mods.com/a.jpg";
        assert_ne!(key_of(url, None), key_of(url, Some(600)));
        assert_eq!(key_of(url, Some(600)), key_of(url, Some(600)));
    }

    /// The whole point: a 1200px catalog image must come back much smaller for a card.
    #[test]
    fn downscaling_a_large_image_shrinks_it() {
        use std::io::Cursor;
        let big = image::DynamicImage::ImageRgb8(image::RgbImage::from_fn(1200, 1200, |x, y| {
            image::Rgb([(x % 256) as u8, (y % 256) as u8, 128])
        }));
        let mut original = Vec::new();
        big.write_to(&mut Cursor::new(&mut original), image::ImageFormat::Png)
            .unwrap();

        let (out, _mime) = resize_blocking(&original, 600).expect("should resize");
        assert!(out.len() < original.len(), "resized should be smaller");

        let decoded = image::load_from_memory(&out).unwrap();
        assert_eq!(decoded.width(), 600);
    }

    /// A photographic image should land on JPEG, which is where the big saving comes from.
    #[test]
    fn a_photographic_image_encodes_as_jpeg() {
        use std::io::Cursor;
        // A smooth gradient, i.e. the sort of thing JPEG is built for — unlike the
        // sharp-edged synthetic pattern above, which PNG wins.
        let photo = image::DynamicImage::ImageRgb8(image::RgbImage::from_fn(1200, 1200, |x, y| {
            image::Rgb([
                (x * 255 / 1200) as u8,
                (y * 255 / 1200) as u8,
                ((x + y) * 255 / 2400) as u8,
            ])
        }));
        let mut original = Vec::new();
        photo
            .write_to(&mut Cursor::new(&mut original), image::ImageFormat::Png)
            .unwrap();

        let (out, mime) = resize_blocking(&original, 600).expect("should resize");
        assert_eq!(mime, "image/jpeg");
        assert!(out.len() < original.len());
    }

    /// Flat artwork is often smaller as PNG. Encoding it blindly as JPEG would make it
    /// *bigger*, which the size guard would then reject — leaving the full-size original
    /// in place and defeating the whole point.
    #[test]
    fn flat_artwork_is_kept_as_png_when_that_is_smaller() {
        use std::io::Cursor;
        let flat = image::DynamicImage::ImageRgb8(image::RgbImage::from_fn(1200, 1200, |x, _| {
            if x < 600 {
                image::Rgb([255, 0, 0])
            } else {
                image::Rgb([0, 0, 255])
            }
        }));
        let mut original = Vec::new();
        flat.write_to(&mut Cursor::new(&mut original), image::ImageFormat::Png)
            .unwrap();

        let (out, mime) = resize_blocking(&original, 600).expect("should resize");
        assert_eq!(mime, "image/png", "two flat blocks compress far better as PNG");
        assert!(out.len() < original.len());
    }

    #[test]
    fn transparency_survives_the_resize() {
        use std::io::Cursor;
        let img = image::DynamicImage::ImageRgba8(image::RgbaImage::from_fn(900, 900, |x, _| {
            image::Rgba([255, 0, 0, (x % 256) as u8])
        }));
        let mut original = Vec::new();
        img.write_to(&mut Cursor::new(&mut original), image::ImageFormat::Png)
            .unwrap();

        if let Some((out, mime)) = resize_blocking(&original, 300) {
            assert_eq!(mime, "image/png", "flattening would put a black box behind a logo");
            assert!(image::load_from_memory(&out).unwrap().color().has_alpha());
        }
    }

    #[test]
    fn an_image_already_small_enough_is_left_alone() {
        use std::io::Cursor;
        let small = image::DynamicImage::ImageRgb8(image::RgbImage::new(200, 200));
        let mut bytes = Vec::new();
        small
            .write_to(&mut Cursor::new(&mut bytes), image::ImageFormat::Png)
            .unwrap();
        assert!(
            resize_blocking(&bytes, 600).is_none(),
            "upscaling costs bytes to look worse"
        );
    }

    #[test]
    fn undecodable_bytes_fall_back_rather_than_losing_the_image() {
        assert!(resize_blocking(b"not an image at all", 600).is_none());
    }
}
