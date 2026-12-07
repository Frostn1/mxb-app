# mxb-sdk

Free, open tools for building on MX Bikes: find the game and its mods, install and check mods,
read the live game through MXB App, build MXB App extensions, describe game plugins, and give
AI assistants the game's data.

| Package | Rust crate | npm | For |
|---|---|---|---|
| core | `mxb-core` | `@mxb/core` | Find installs, list, identify, install, uninstall and verify mods; paints and presets |
| game | `mxb-game` | `@mxb/game` | Read-only live game data and events from MXB App |
| extensions | `mxb-extensions` | `@mxb/extensions` | Build, check, pack and sign MXB App extensions |
| plugins | `mxb-plugins` | `@mxb/plugins` | MX Bikes game plugins and the `.mxbplugin.json` manifest |
| mcp | `mxb-mcp` | `@mxb/mcp` | The MCP bridge for AI assistants |
| everything | `mxb-sdk` | `@mxb/sdk` | One dependency with features, and the `mxb` command line |

```toml
[dependencies]
mxb-sdk = { version = "0.1", features = ["core", "game"] }
```

```bash
npm install @mxb/sdk
```

Before the first crates.io release, use the git source instead:
`mxb-sdk = { git = "https://github.com/Frostn1/mxb-sdk", features = ["core", "game"] }`.

Start with the docs: [docs/sdk/README.md](docs/sdk/README.md).

## Quickstart: your first MXB App extension

An extension is a folder with an `extension.json` and plain HTML, CSS and JavaScript. The
[Lap Timer](extensions/samples/lap-timer/extension.json) sample adds a tab with live laps, splits and top speed.

1. Get the sample and give it your own id:

   ```bash
   git clone https://github.com/Frostn1/mxb-sdk
   cp -r mxb-sdk/extensions/samples/lap-timer my-timer
   ```

   In `my-timer/extension.json`, change `id` (for example `yourname.my-timer`), `name` and
   `author`. The author "Frost" is reserved, so a copy that keeps it is refused.

2. Load it: in MXB App open **Extensions → Marketplace → Build**, turn on **Developer mode**,
   click **Load folder…** and pick `my-timer`. Allow the `game.read` permission. A **Lap Timer**
   tab appears next to Marketplace. Load the folder again after each change.

3. Ride. With MXB App open, the tab fills in while you are on track: the current lap, last
   and best, splits, and every lap with its top speed. The code is
   [view/app.js](extensions/samples/lap-timer/view/app.js); `mxb.game.read()`,
   `mxb.game.subscribe()` and `mxb.game.onEvent()` are the whole API it uses.

4. Pack and sign it to share it (needs [Rust](https://rustup.rs)):

   ```bash
   cd mxb-sdk
   cargo run -p mxb-sdk --features extensions -- ext keygen ../me.pem
   cargo run -p mxb-sdk --features extensions -- ext pack ../my-timer --key ../me.pem
   ```

   That writes `yourname.my-timer-1.0.0.mxbext`. Anyone can install it with **Extensions →
   Marketplace → Installed → Install from file…**, without developer mode. Keep `me.pem`:
   updates must be signed with the same key.

More: [extensions](docs/sdk/extensions.md), [live game data](docs/sdk/game.md),
[samples](docs/sdk/samples.md).

## Promises

- The game clients only read; nothing can send input, commands, or settings to the game. Online,
  other riders are limited to what the game's timing screen shows.
- Installing never deletes your files; removing a mod sends it to the Recycle Bin.
- No private formats, keys or network services. Everything here works offline except the live
  game client, which talks only to MXB App on your own PC (127.0.0.1).

## This repository

It is published automatically from the private monorepo MXB App is built in, so a change here
arrives as a pull request upstream rather than being merged directly. See
[CONTRIBUTING.md](CONTRIBUTING.md).

Licensed under either of [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option. Not affiliated with PiBoSo; MX Bikes is PiBoSo's.
