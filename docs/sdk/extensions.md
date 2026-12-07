# Extensions

`mxb-extensions` and `@mxb/extensions` contain the portable extension package contract. The kit
exports manifest and permission types, `validateManifest`, `pack`, `keygen`, and `verify`.

```ts
import { keygen, pack, validateManifest, verify } from "@mxb/extensions";

const checked = validateManifest(JSON.parse(source));
keygen("author.pem");
pack("my-extension", { key: "author.pem" });
verify("yourname.my-extension-1.0.0.mxbext");
```

The CLI provides the same operations:

```bash
mxb ext validate extension.json --json
mxb ext keygen author.pem --json
mxb ext pack my-extension --key author.pem --json
mxb ext verify yourname.my-extension-1.0.0.mxbext --json
```

## Enforced package rules

Packages may contain only JSON, HTML, JavaScript, CSS, PNG, JPEG, WebP, GIF, SVG, WOFF, WOFF2,
TTF, OTF, MP4, WebM, text, and Markdown files. A compressed package is limited to 25 MiB, each unpacked
file to 10 MiB, the unpacked total to 60 MiB, and the package to 2,000 files.

Manifests may request only these permissions:

- `mods.read` — read mod information.
- `servers.read` — read server information.
- `friends.presence` — read other players' presence; it cannot be combined with `network`.
- `game.state` — read the current game state.
- `game.read` — read game data and streams.
- `presets.read` — read presets.
- `coach.read` — read coaching data.
- `studio.launch` — launch the studio.
- `network` — fetch from up to ten HTTPS origins listed by the manifest.
- `openExternal` — open an external address.
- `mcp.tools` — use contributed tool results.
- `display.write` — draw on display parts of bike and gear models in the game (`mxb.display`).

The `.mxbext` signature covers every accepted file path and SHA-256 digest, so any changed byte
fails verification. A package is `verified` when its Ed25519 key is in the host's trusted
publisher list, `signed` when the signature is valid but the key is not trusted, and `unsigned`
when it has no signature. Unsigned packages require developer mode. The signing-key fingerprint
is pinned at installation: updates must keep that key, except that a host-verified publisher key
may replace it; developer mode also permits the explicit unsigned transitions implemented by the
installer. IDs with host-reserved prefixes require a verified publisher signature.

## Displays in the game

A model can carry display parts: a dash on the bar pad, a watch, a screen on a jersey. A part
textured with one of the `frost_custom1` to `frost_custom8` templates shows whatever an extension
draws on that channel, live, while you ride. The game integration puts each frame on every part
with the same number; MXB App only needs to be running.

```js
// needs "display.write" in the manifest's permissions
const canvas = document.createElement("canvas");
canvas.width = 512;
canvas.height = 256;
const g = canvas.getContext("2d");
setInterval(() => {
  g.fillStyle = "#000";
  g.fillRect(0, 0, 512, 256);
  g.fillStyle = "#fff";
  g.font = "bold 96px monospace";
  g.fillText(new Date().toLocaleTimeString(), 20, 160);
  mxb.display.draw(1, canvas); // every frost_custom1 part
}, 100);
```

- `mxb.display.draw(channel, source)` takes a canvas, an `ImageData`, an image, a video or a
  `VideoFrame`. Channels are 1 to 8. A frame covers the whole part, bands included; draw at the
  template's shape (2:1, 512 x 256 at most; bigger is scaled down). It resolves `true` when the
  frame went out and `false` when it came sooner than the 30 a second a channel takes.
- Put the drawing in the manifest's `contributes.main` frame: it runs in the background for as
  long as the app does, so the display keeps going while you ride. After you first enable an
  extension with `display.write`, restart MXB App once, so it keeps its background frames running
  at full speed behind the game.
- A video plays from the package (`<video src="clip.mp4" muted loop autoplay>`, MP4 or WebM) and
  goes out with `mxb.display.draw(channel, video)`.
- An animated GIF doesn't animate in a background frame: decode its frames with `ImageDecoder`,
  as the Meme sample does.
- Until something draws on a channel, its parts show `CUSTOM <n>` and `NO SIGNAL`.
- Several extensions can draw on one channel, a tablet for example: each one is a screen
  there, and `]` and `[` in the game (with the game in front) step through them. Only the
  current screen's frames go out (`draw` resolves `false` for the others), and the app shows the
  screen's title on it for a moment after each switch. `mxb.display.screens(channel, titles)`
  gives an extension more than one screen, or a shorter title than its name;
  `mxb.display.onScreen(fn)` calls `fn({ channel, index })` with the index of the extension's
  screen now showing, or -1 when another extension's is. Needs Game Integration 0.60.0 or newer.
- `mxb.display.page(channel, url)` draws a web page (http or https) as it looks now: MXB App
  loads it in a hidden browser, without sound, and keeps it running while you call. Call it for
  every frame, waiting for each call before the next; it resolves like `draw`, and the app
  unloads the page a few seconds after the calls stop. The app draws a bar along the top (Back,
  Home for `url`, and the address) and the page below it, and the rider uses both with the
  cursor and keys in the game (with a game integration that sends them). Windows only.
- `mxb.display.onButton(fn)` calls `fn("next")` or `fn("prev")` on every press of `]` or `[`,
  and returns a function that stops listening.

The templates are on [mxbsecure.com/guides/lap-timer](https://mxbsecure.com/guides/lap-timer),
with the Blender steps for a display part. The samples:
[Metrics Dash](../../extensions/samples/display-dash/main.js) (channel 1: rpm bar, gear, speed,
lap time, place and gap), [Video Player](../../extensions/samples/display-video/main.js)
(channel 5, each clip a screen), [Meme](../../extensions/samples/display-meme/main.js) (channel 3),
[Race Graphics](../../extensions/samples/display-anim/main.js) (channel 5, a landscape screen: your
number on a plate that leans with the bike, your name, lap and speed, a pattern that runs with your
speed, a burst on each lap, best, holeshot and P1), [Feed](../../extensions/samples/display-feed/main.js) (channel 5: a social
feed being scrolled, for a tablet part),
[Rev Limiter](../../extensions/samples/display-revlimit/main.js) (channel 5: a shift-light bar up to
the bike's own rev limit, `bike.limiterRpm`, that flashes on the limiter, with gear and rpm),
[Track Nav](../../extensions/samples/display-nav/main.js) (channel 5: a map of the track that turns
with you, and the next turn or jump with its distance; the map is the game's own centreline, there from the first second),
[Roadbook](../../extensions/samples/display-roadbook/main.js) (channel 5: a rally roadbook of the corners
ahead from the same centreline, with tulips, danger marks, total and partial km, a trip meter and CAP) and
[Web](../../extensions/samples/display-web/main.js) (channel 5: the web page in its settings, live).
