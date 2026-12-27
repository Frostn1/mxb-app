//! The shared core: the game's own file formats, and the pieces of the app that read them.
//!
//! Everything here is consumed by more than one binary, which is the only reason a module
//! belongs in this crate. Anything that serves one app — installing, launching, the mod
//! browser, the track compilers — stays with that app.
//!
//! Modules keep the names they had in the app, and the apps re-export them at their own
//! root (`pub(crate) use mxb_core::edf;`), so the several thousand `crate::edf::…` call
//! sites elsewhere kept resolving through the move unchanged.

pub mod bikefiles;
pub mod clientlog;
pub mod cloudfiles;
pub mod config;
pub mod docsdir;
pub mod game;
pub mod gamefolders;
pub mod gamewindow;
pub mod library;
pub mod overlay;
pub mod overlaylink;
pub mod modelswap;
pub mod presets;
pub mod soundmods;
pub mod proton;
pub mod update_channel;
pub mod upload;
pub mod logshare;
pub mod usage;
pub mod winehost;
pub mod account;
pub mod antidebug;
pub mod appgate;
pub mod device;
pub mod cfg;
pub mod edf;
pub mod frostmodcmd;
pub mod gamesdk;
pub mod gate;
pub mod geomfallback;
pub mod gfxedit;
pub mod gripliner;
pub mod heightfield;
pub mod keylease;
pub mod linkwalk;
pub mod lru;
pub mod map;
pub mod names;
pub mod paint;
pub mod paintproxy;
pub mod paintwatch;
pub mod pkz;
pub mod extensions;
pub mod fileinfo;
pub mod extmcp;
pub mod extpublish;
pub mod plugins;
pub mod replay;
pub mod scenery;
pub mod searchmiss;
pub mod securesource;
pub mod steamid;
pub mod support;
pub mod supporter;
pub mod survey;
pub mod uninstall;
pub mod texstore;
pub mod track;
pub mod tracksource;
pub mod trackstock;
pub mod trackview;
pub mod viewer;

/// The public, headless MX Bikes API used by applications outside this internal crate.
pub use mxb_public_core as public;
/// Public MX Bikes game-plugin manifest and filesystem operations.
pub use mxb_public_plugins as game_plugins;

/// The optional local-only module. Absent from the public tree; `build.rs` sets `cfg(sidecar)`
/// when the file is there and publishes that decision to dependent crates.
#[cfg(sidecar)]
pub mod sidecar;

/// The secure-content packer. Absent from the public tree, like `sidecar`.
#[cfg(mxbsecure)]
pub mod mxbsecure;
