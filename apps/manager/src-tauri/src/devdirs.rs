//! The dev profile (`MXB_DEV_PROFILE_ROOT`) for the parts of the app that run before there is an
//! app handle: the log target and the WebView data folder. App folders themselves go through
//! [`AppDirs`].

pub(crate) use mxb_core::config::AppDirs;
use mxb_core::config::dev_profile_dir as dev;

/// Where `tauri_plugin_log` writes: `AppDirs::profile_log_dir`, decided before there is an app.
pub(crate) fn log_target() -> tauri_plugin_log::TargetKind {
    match dev("data/logs") {
        Some(path) => tauri_plugin_log::TargetKind::Folder { path, file_name: None },
        None => tauri_plugin_log::TargetKind::LogDir { file_name: None },
    }
}

/// Every WebView's data folder (cookies, cache, storage) inside the dev profile. WebView2 reads
/// `WEBVIEW2_USER_DATA_FOLDER` ahead of the folder Tauri passes it; a launcher that already set
/// it keeps its own.
pub(crate) fn isolate_webviews() {
    if let Some(dir) = dev("data/EBWebView") {
        if std::env::var_os("WEBVIEW2_USER_DATA_FOLDER").is_none() {
            std::env::set_var("WEBVIEW2_USER_DATA_FOLDER", dir);
        }
    }
}

#[cfg(test)]
mod tests {
    /// Each of these reaches the real app folders whatever the dev profile says. Only this
    /// module and core's `config.rs` may call them; everything else goes through `AppDirs`.
    const ESCAPES: &[&str] = &[
        ".app_local_data_dir()",
        ".app_data_dir()",
        ".app_cache_dir()",
        ".app_log_dir()",
        "TargetKind::LogDir",
        "dirs_next::data_local_dir()",
    ];

    fn rust_files(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
        for e in std::fs::read_dir(dir).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                rust_files(&p, out);
            } else if p.extension().is_some_and(|x| x == "rs") {
                out.push(p);
            }
        }
    }

    #[test]
    fn no_app_folder_escapes_the_dev_profile() {
        let manifest = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let core = manifest.join("../../../crates/core/src");
        let mut files = Vec::new();
        rust_files(&manifest.join("src"), &mut files);
        rust_files(&core, &mut files);
        assert!(files.len() > 100, "found only {} source files", files.len());
        // `config.rs` defines the dev-aware root; `uninstall.rs` cleans up the real install.
        // `display_page.rs` is also compiled into display-host, which has no mxb-core; in the
        // manager its WebView folder is moved by `isolate_webviews`, which WebView2 obeys first.
        let allowed = [
            manifest.join("src/devdirs.rs"),
            manifest.join("src/display_page.rs"),
            core.join("config.rs"),
            core.join("uninstall.rs"),
        ];
        let mut escaped = Vec::new();
        for f in files.iter().filter(|f| !allowed.contains(f)) {
            let text = std::fs::read_to_string(f).unwrap();
            for (n, line) in text.lines().enumerate() {
                let code = line.trim_start();
                if code.starts_with("//") {
                    continue;
                }
                if let Some(hit) = ESCAPES.iter().find(|e| code.contains(*e)) {
                    escaped.push(format!("{}:{}: {hit}", f.display(), n + 1));
                }
            }
        }
        assert!(escaped.is_empty(), "use devdirs::AppDirs instead:\n{}", escaped.join("\n"));
    }
}
