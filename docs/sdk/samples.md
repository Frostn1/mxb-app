# Samples

| Sample | Language | What it shows |
|---|---|---|
| [Overlay](../../packages/mxb-game/samples/overlay/index.html) | HTML/JavaScript | OBS overlay over the WebSocket stream |
| [Lap timer extension](../../extensions/samples/lap-timer/extension.json) | HTML/JavaScript | Sandboxed extension using live game data |
| [Display: Metrics Dash](../../extensions/samples/display-dash/extension.json) | HTML/JavaScript | A live dash on a `frost_custom1` part of your model in the game |
| [Display: Video Player](../../extensions/samples/display-video/extension.json) | HTML/JavaScript | Looped, muted clips on `frost_custom5` parts (the tablet), one screen each |
| [Display: Track Nav](../../extensions/samples/display-nav/extension.json) | HTML/JavaScript | A track map with your position and the next turn or jump, on `frost_custom5` parts |
| [Display: Roadbook](../../extensions/samples/display-roadbook/extension.json) | HTML/JavaScript | A rally roadbook of the corners ahead (tulips, danger marks, km), a trip meter and CAP, on `frost_custom5` parts |
| [Display: Meme](../../extensions/samples/display-meme/extension.json) | HTML/JavaScript | An animated GIF on `frost_custom3` parts |
| [Display: Race Graphics](../../extensions/samples/display-anim/extension.json) | HTML/JavaScript | Your number on a plate, a speed pattern and lap / P1 bursts on `frost_custom5` parts |
| [Display: Feed](../../extensions/samples/display-feed/extension.json) | HTML/JavaScript | A social feed being scrolled on `frost_custom5` parts, for a tablet |
| [Display: Rev Limiter](../../extensions/samples/display-revlimit/extension.json) | HTML/JavaScript | A shift-light bar up to the bike's rev limit that flashes on the limiter, gear and rpm, on `frost_custom5` parts |
| [Display: Web](../../extensions/samples/display-web/extension.json) | HTML/JavaScript | A live web page (the address in its settings) on `frost_custom5` parts |
| [Node laps](../../packages/mxb-game/samples/node/laps.mjs) | JavaScript | Laps, passes, crashes, and a summary |
| [Node session logger](../../packages/mxb-game/samples/node/session-logger.mjs) | JavaScript | `node packages/mxb-game/samples/node/session-logger.mjs` writes laps, results, and optional telemetry |
| [Node Discord laps](../../packages/mxb-game/samples/node/discord-laps.mjs) | JavaScript | `node packages/mxb-game/samples/node/discord-laps.mjs` posts personal bests and final timing |
| `crates/mxb-game/examples/lap_logger.rs` | Rust | Typed live events and lap formatting |
| `crates/mxb-game/examples/session_logger.rs` | Rust | `cargo run -p mxb-game --example session_logger` writes lap CSV files |
| `crates/mxb-game/examples/discord_laps.rs` | Rust | `cargo run -p mxb-game --example discord_laps` posts personal bests and final timing |
| `crates/mxb-core/examples/list_and_install.rs` | Rust | Find an install, inspect a plan, and apply it |

The browser and Node samples need the local API token.
