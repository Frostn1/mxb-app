//! The Game SDK's local endpoint without the game or the app: plays an MXB Coach recording
//! (`.mxbc`) as if FrostMod were feeding it, and serves it on 127.0.0.1 like MXB App does.
//! For building overlays, dashboards and tools against real data.
//!
//!   cargo run -p mxb-core --example gamesdk_replay -- <recording.mxbc> [--port 47820] [--token <token>]
//!
//! Prints the address and token to use. Ctrl+C stops it.
use mxb_core::gamesdk::hub::{self, NoSink, Settings, DEFAULT_PORT, REPLAY_ALLOWED};
use std::sync::atomic::Ordering;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let flag = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    let Some(file) = args.iter().find(|a| !a.starts_with("--") && Some(*a) != flag("--port").as_ref() && Some(*a) != flag("--token").as_ref()) else {
        eprintln!("usage: gamesdk_replay <recording.mxbc> [--port N] [--token T]");
        std::process::exit(2);
    };
    let port = flag("--port").and_then(|p| p.parse().ok()).unwrap_or(DEFAULT_PORT);
    let token = flag("--token").filter(|t| t.len() >= 32).unwrap_or_else(hub::new_token);
    std::env::set_var("MXB_GAMESDK_REPLAY", file);
    REPLAY_ALLOWED.store(true, Ordering::Relaxed);

    let dir = std::env::temp_dir().join(format!("mxb-gamesdk-replay-{}", std::process::id()));
    let path = dir.join("gamesdk.json");
    let _ = std::fs::create_dir_all(&dir);
    let settings = Settings { enabled: true, port, token: token.clone() };
    std::fs::write(&path, serde_json::to_string(&settings).unwrap()).expect("write settings");

    let _hub = hub::start(Some(path), "replay".into(), NoSink);
    println!("Game SDK replay on http://127.0.0.1:{port}");
    println!("token: {token}");
    println!("overlay key: {token}");
    loop {
        std::thread::sleep(std::time::Duration::from_secs(3600));
    }
}
