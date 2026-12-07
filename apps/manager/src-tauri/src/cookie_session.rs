//! Persisted cookie jars for the Cloudflare-fronted WordPress sites the app talks to.
//!
//! `shop_session` and `mxb_session` want the same mechanics and differ only in the domain,
//! the file they persist to, and how patient a request may be: cookies minted by a real
//! WebView, replayed by a reqwest client whose User-Agent matches that WebView, and kept
//! across restarts so one doesn't arrive at the bot filter cold.
//!
//! Kept in the OS credential store (Windows Credential Manager, macOS Keychain), never in a
//! file: these cookies are a signed-in store account. Older builds wrote them as plain JSON
//! beside the app's data; the first read moves such a file in and deletes it.

use reqwest::cookie::Jar;
use reqwest::{Client, ClientBuilder, Url};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::time::Duration;
use tauri::{AppHandle, WebviewWindow};

/// One of the sites we keep a jar for.
///
/// `ua` is not cosmetic: Cloudflare ties a `cf_clearance` to the User-Agent that earned it,
/// so the WebView we harvest from and the client that replays the cookie have to agree, or
/// the cookie fails exactly as if we'd sent none.
pub struct Site {
    pub base: &'static str,
    pub domain: &'static str,
    pub file: &'static str,
    pub ua: &'static str,
    pub timeout: Duration,
}

pub type Cookies = Vec<(String, String)>;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct Stored {
    cookies: Cookies,
}

/// Add `cookies` to `jar` as if the site had set them.
pub fn fill(jar: &Jar, site: &Site, cookies: &[(String, String)]) -> anyhow::Result<()> {
    let url: Url = site.base.parse()?;
    for (name, value) in cookies {
        jar.add_cookie_str(
            &format!("{name}={value}; Domain={}; Path=/", site.domain),
            &url,
        );
    }
    Ok(())
}

/// A builder rather than a `Client`, so a caller can add its own default headers before
/// building. Everything common to both sites is already applied.
pub fn client_builder(site: &Site, jar: Arc<Jar>) -> ClientBuilder {
    Client::builder()
        .user_agent(site.ua)
        .cookie_provider(jar)
        .connect_timeout(Duration::from_secs(15))
        .timeout(site.timeout)
}

/// The credential store's service name; the site's file name tells its entries apart. A dev
/// profile (`MXB_DEV_PROFILE_ROOT`) gets its own, so a test run never signs the installed app
/// out or into someone else's account.
fn keyring_service() -> String {
    match mxb_core::config::dev_profile_root() {
        Some(root) => format!("{}.dev:{}", mxb_core::config::DATA_ID, root.display()),
        None => mxb_core::config::DATA_ID.to_string(),
    }
}

/// Windows refuses a credential over 2560 bytes, and a jar holding a Cloudflare clearance and
/// a WordPress login can outgrow that, so a jar is kept as numbered entries of at most this.
const CHUNK: usize = 2560;

fn chunk(site: &Site, i: usize) -> anyhow::Result<keyring::Entry> {
    Ok(keyring::Entry::new(&keyring_service(), &format!("{}#{i}", site.file))?)
}

/// Delete the entries from `from` on. A shorter jar written over a longer one leaves the old
/// tail behind otherwise, and the read would glue it back on.
fn erase_from(site: &Site, from: usize) -> anyhow::Result<()> {
    for i in from.. {
        match chunk(site, i)?.delete_credential() {
            Ok(()) => {}
            Err(keyring::Error::NoEntry) => return Ok(()),
            Err(e) => return Err(e.into()),
        }
    }
    Ok(())
}

fn store(site: &Site, cookies: &Cookies) -> anyhow::Result<()> {
    let blob = serde_json::to_vec(&Stored {
        cookies: cookies.clone(),
    })?;
    let chunks: Vec<&[u8]> = blob.chunks(CHUNK).collect();
    for (i, part) in chunks.iter().enumerate() {
        chunk(site, i)?.set_secret(part)?;
    }
    erase_from(site, chunks.len())
}

fn load(site: &Site) -> Option<Cookies> {
    let mut blob = Vec::new();
    for i in 0.. {
        match chunk(site, i).ok()?.get_secret() {
            Ok(part) => blob.extend(part),
            Err(keyring::Error::NoEntry) => break,
            Err(_) => return None,
        }
    }
    let stored: Stored = serde_json::from_slice(&blob).ok()?;
    (!stored.cookies.is_empty()).then_some(stored.cookies)
}

/// Move an older build's plain-text jar into the credential store, then delete the file.
/// The file goes even when it can't be read or moved: it must not outlive this run.
fn migrate(legacy: &std::path::Path, site: &Site) {
    let Ok(text) = std::fs::read_to_string(legacy) else {
        return;
    };
    let moved = match serde_json::from_str::<Stored>(&text) {
        Ok(stored) if !stored.cookies.is_empty() && load(site).is_none() => store(site, &stored.cookies),
        _ => Ok(()),
    };
    if let Err(e) = moved {
        log::warn!("could not move {} into the credential store: {e:#}", site.file);
    }
    if let Err(e) = std::fs::remove_file(legacy) {
        log::warn!("could not delete the old {}: {e}", site.file);
    }
}

/// The same folder as `app_local_data_dir` in a release build; a dev profile gets its own, so a
/// dev run never moves (and deletes) the installed app's sign-ins.
fn legacy_path(app: &AppHandle, site: &Site) -> anyhow::Result<std::path::PathBuf> {
    Ok(mxb_core::config::data_dir(app)
        .ok_or_else(|| anyhow::anyhow!("could not resolve the app data dir"))?
        .join(site.file))
}

pub fn write(app: &AppHandle, site: &Site, cookies: &Cookies) -> anyhow::Result<()> {
    if let Ok(legacy) = legacy_path(app, site) {
        let _ = std::fs::remove_file(legacy);
    }
    store(site, cookies)
}

/// `None` when nothing usable is stored — missing, unreadable, or empty.
pub fn read(app: &AppHandle, site: &Site) -> Option<Cookies> {
    if let Ok(legacy) = legacy_path(app, site) {
        migrate(&legacy, site);
    }
    load(site)
}

pub fn remove(app: &AppHandle, site: &Site) {
    if let Ok(legacy) = legacy_path(app, site) {
        let _ = std::fs::remove_file(legacy);
    }
    if let Err(e) = erase_from(site, 0) {
        log::warn!("could not clear {} from the credential store: {e:#}", site.file);
    }
}

/// Includes HttpOnly cookies — `wordpress_logged_in_*` and `cf_clearance` alike — which
/// `document.cookie` cannot see.
pub fn cookies_from_window(window: &WebviewWindow, site: &Site) -> Cookies {
    let Ok(url) = site.base.parse::<Url>() else {
        return vec![];
    };
    match window.cookies_for_url(url) {
        Ok(list) => list
            .into_iter()
            .map(|c| (c.name().to_string(), c.value().to_string()))
            .collect(),
        Err(_) => vec![],
    }
}

pub fn has(cookies: &[(String, String)], name: &str) -> bool {
    cookies.iter().any(|(n, _)| n == name)
}

pub fn has_prefix(cookies: &[(String, String)], prefix: &str) -> bool {
    cookies.iter().any(|(n, _)| n.starts_with(prefix))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SITE: Site = Site {
        base: "https://example.com",
        domain: "example.com",
        file: "example.json",
        ua: "test-ua",
        timeout: Duration::from_secs(30),
    };

    /// The jar is what the client actually sends, so "did `fill` work" is really "does the
    /// cookie come back out for a URL on that site".
    #[test]
    fn fill_puts_cookies_where_the_client_will_find_them() {
        use reqwest::cookie::CookieStore;

        let jar = Jar::default();
        fill(
            &jar,
            &SITE,
            &[("cf_clearance".into(), "abc123".into())],
        )
        .unwrap();

        let header = jar
            .cookies(&"https://example.com/wp-json/wp/v2/posts".parse().unwrap())
            .expect("jar should hand out a cookie header");
        assert!(header.to_str().unwrap().contains("cf_clearance=abc123"));
    }

    /// A cookie for one site must never ride along on a request to the other.
    #[test]
    fn fill_scopes_cookies_to_the_site() {
        use reqwest::cookie::CookieStore;

        let jar = Jar::default();
        fill(&jar, &SITE, &[("cf_clearance".into(), "abc123".into())]).unwrap();

        assert!(jar
            .cookies(&"https://mxb-mods.com/wp-json".parse().unwrap())
            .is_none());
    }

    /// An older build's plain-text jar ends up in the credential store and off the disk, intact
    /// even past Windows' 2560-byte limit on one credential.
    #[test]
    fn an_old_cookie_file_moves_into_the_credential_store_and_is_deleted() {
        let site = Site {
            file: Box::leak(format!("test_session_{}.json", std::process::id()).into_boxed_str()),
            ..SITE
        };
        let cookies: Cookies = (0..40).map(|i| (format!("cookie_{i}"), "v".repeat(100))).collect();
        let dir = std::env::temp_dir().join(format!("frost-cookie-migrate-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let legacy = dir.join(site.file);
        std::fs::write(&legacy, serde_json::to_string(&Stored { cookies: cookies.clone() }).unwrap()).unwrap();

        migrate(&legacy, &site);
        assert!(!legacy.exists(), "the plain-text file is gone");
        assert_eq!(load(&site), Some(cookies));

        store(&site, &vec![("short".into(), "x".into())]).unwrap();
        assert_eq!(load(&site), Some(vec![("short".into(), "x".into())]), "no stale tail");
        erase_from(&site, 0).unwrap();
        assert_eq!(load(&site), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn has_and_has_prefix_distinguish_exact_from_family() {
        let cookies = vec![
            ("cf_clearance".to_string(), "x".to_string()),
            ("wordpress_logged_in_9f2".to_string(), "y".to_string()),
        ];
        assert!(has(&cookies, "cf_clearance"));
        assert!(!has(&cookies, "wordpress_logged_in"));
        assert!(has_prefix(&cookies, "wordpress_logged_in"));
    }
}
