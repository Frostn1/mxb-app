/**
 * The app's end of the `postMessage` bridge: the only door out of an extension's frame.
 *
 * Every message is checked in this order, and the first failure answers with an error:
 *   1. it came from *this* frame's window (`event.source`), not another frame or the app;
 *   2. it is shaped like a call (`mxbext: 1`, numeric id, known method);
 *   3. the extension is still installed and enabled;
 *   4. the method's permission (`METHOD_PERMISSION`) is in the extension's *granted* list,
 *      read fresh on every call so a revoke in the Extensions page takes effect at once;
 *   5. it is inside the rate limit.
 *
 * Nothing here calls `invoke` on the frame's behalf with frame-chosen arguments. Each method
 * is a fixed function of the app's own, and its answer goes through `data.ts`, which builds
 * the reply field by field.
 */

import { cleanLabel, type InstalledExtension, type ExtSetting } from "./manifest";
import { METHOD_PERMISSION } from "./permissions";
import { extensionData, STUDIO_SCREENS, type StudioScreen } from "./data";
import { getSnapshot } from "./store";
import {
  extDisplayFrame,
  extDisplayInput,
  extDisplayPage,
  extDisplayPageBack,
  extDisplayPageClose,
  extDisplayPageGo,
  extDisplayPageInput,
  extDisplayPageUrl,
  extDisplayPresses,
  type PageInput,
} from "./api";

export type ToastKind = "info" | "success" | "error";

export interface BridgeHost {
  toast(text: string, kind: ToastKind, ext: InstalledExtension): void;
  /** Ask the person before opening a link an extension handed over. */
  confirmOpen(url: string, ext: InstalledExtension): Promise<boolean>;
  openUrl(url: string): Promise<void>;
  /** The app's current theme, as a view gets it. */
  theme(): { css: string; mode: "light" | "dark" };
  locale(): string;
}

interface Handle {
  ext: string;
  main: boolean;
  emit(event: string, data: unknown): void;
}

const frames = new Map<string, Set<Handle>>();
const logs = new Map<string, { at: number; level: string; text: string }[]>();
const LOG_LINES = 300;

/** The last console lines and errors from an extension's frames (for extension_logs). */
export function extensionLogs(id: string): { at: number; level: string; text: string }[] {
  return [...(logs.get(id) ?? [])];
}
const toolCalls = new Map<string, { ext: string; resolve: (v: unknown) => void; reject: (e: Error) => void }>();

const STORAGE_CAP = 512 * 1024;
const RATE_PER_SEC = 60;

function current(id: string): InstalledExtension | undefined {
  return getSnapshot().installed.find((e) => e.id === id && e.enabled && !e.suspended);
}

function kvKey(id: string, kind: "kv" | "settings") {
  return `mxbext:${id}:${kind}`;
}

function readJson(key: string): Record<string, unknown> {
  try {
    const v = JSON.parse(localStorage.getItem(key) ?? "{}");
    return v && typeof v === "object" && !Array.isArray(v) ? v : {};
  } catch {
    return {};
  }
}

/** Settings with the manifest's defaults filled in, and only keys the manifest declares. */
export function extensionSettings(ext: InstalledExtension): Record<string, unknown> {
  const decl: ExtSetting[] = Array.isArray(ext.manifest.contributes?.settings) ? ext.manifest.contributes!.settings! : [];
  const stored = readJson(kvKey(ext.id, "settings"));
  const out: Record<string, unknown> = {};
  for (const s of decl) {
    const v = stored[s.key];
    const ok =
      (s.type === "boolean" && typeof v === "boolean") ||
      (s.type === "number" && typeof v === "number" && Number.isFinite(v)) ||
      (s.type === "string" && typeof v === "string") ||
      (s.type === "enum" && typeof v === "string" && (s.options ?? []).includes(v));
    out[s.key] = ok ? v : (s.default ?? null);
  }
  return out;
}

export function setExtensionSetting(ext: InstalledExtension, key: string, value: unknown): void {
  const k = kvKey(ext.id, "settings");
  const stored = readJson(k);
  stored[key] = value;
  localStorage.setItem(k, JSON.stringify(stored));
  emitTo(ext.id, "settings.changed", extensionSettings(ext));
}

/** Drop everything an extension stored. Called on uninstall. */
export function clearExtensionData(id: string): void {
  localStorage.removeItem(kvKey(id, "kv"));
  localStorage.removeItem(kvKey(id, "settings"));
}

/** Send an event to every frame of one extension. */
export function emitTo(ext: string, event: string, data: unknown): void {
  for (const h of frames.get(ext) ?? []) h.emit(event, data);
}

/** Send an event to every frame of every extension (theme changes). */
export function emitAll(event: string, data: unknown): void {
  for (const set of frames.values()) for (const h of set) h.emit(event, data);
}

// --- Screens: several extensions drawing on one display channel ----------------------------
// The tablet on a bike is one channel that several extensions draw on. Each extension that
// draws on a channel is a screen there (or several, `display.screens`); ] and [ in the game step
// through the screens of every channel that has more than one, and only the current screen's
// frames go out. For a moment after a switch the app draws the screen's title over it.

interface Screens {
  /** Extension ids by name, each with its screen titles. */
  list: { ext: string; name: string; titles: string[] }[];
  ext: string;
  page: number;
  titleUntil: number;
}
const channels = new Map<number, Screens>();
const TITLE_MS = 2500;

function flat(c: Screens) {
  return c.list.flatMap((s) => s.titles.map((title, page) => ({ ext: s.ext, page, title })));
}

function show(channel: number, c: Screens, ext: string, page: number) {
  if (c.ext !== ext) emitTo(c.ext, "display.screen", { channel, index: -1 });
  c.ext = ext;
  c.page = page;
  c.titleUntil = Date.now() + TITLE_MS;
  emitTo(ext, "display.screen", { channel, index: page });
}

function joinScreens(channel: number, ext: InstalledExtension, titles?: string[]): Screens {
  let c = channels.get(channel);
  if (!c) {
    c = { list: [], ext: ext.id, page: 0, titleUntil: 0 };
    channels.set(channel, c);
  }
  let s = c.list.find((x) => x.ext === ext.id);
  if (!s) {
    // Display extensions are named "Display: X" in the list; on the display itself, X says it.
    s = { ext: ext.id, name: ext.manifest.name, titles: [ext.manifest.name.replace(/^Display:\s*/, "")] };
    c.list.push(s);
    c.list.sort((a, b) => a.name.localeCompare(b.name));
    emitTo(ext.id, "display.screen", { channel, index: c.ext === ext.id ? 0 : -1 });
  }
  if (titles) {
    s.titles = titles;
    if (c.ext === ext.id && c.page >= titles.length) show(channel, c, ext.id, 0);
  }
  return c;
}

function leaveScreens(ext: string) {
  for (const [channel, c] of channels) {
    c.list = c.list.filter((s) => s.ext !== ext);
    if (!c.list.length) channels.delete(channel);
    else if (c.ext === ext) show(channel, c, c.list[0].ext, 0);
  }
}

function step(by: number) {
  for (const [channel, c] of channels) {
    const all = flat(c);
    if (all.length < 2) continue;
    const at = Math.max(0, all.findIndex((x) => x.ext === c.ext && x.page === c.page));
    const to = all[(at + by + all.length) % all.length];
    show(channel, c, to.ext, to.page);
  }
  emitAll("display.button", by > 0 ? "next" : "prev");
}

// The game counts presses of ] and [ (see `display.rs`); one poll for every frame.
let pressTimer: number | null = null;
function watchPresses() {
  if (pressTimer !== null) return;
  let seen: [number, number] | null = null;
  pressTimer = window.setInterval(() => {
    extDisplayPresses().then(
      (n) => {
        if (seen) {
          for (let i = seen[0]; i < n[0]; i++) step(1);
          for (let i = seen[1]; i < n[1]; i++) step(-1);
        }
        seen = n;
      },
      () => {},
    );
  }, 50);
}

/** The channel's screens when a frame from `f` may go out now: its screen is showing, and the
 * channel's last frame from it was at least 1/30 s ago. */
function takes(ext: InstalledExtension, f: FrameState, channel: number): Screens | null {
  const screens = joinScreens(channel, ext);
  if (screens.ext !== ext.id) return null;
  const now = Date.now();
  // Up to 30 a second, with slack: in a window that isn't in front, a 30 fps timer fires on
  // Windows' 15.6 ms clock, about every 31 ms, and a strict 33.3 ms limit dropped every other frame.
  if (now - (f.displayAt.get(channel) ?? 0) < 25) return null;
  f.displayAt.set(channel, now);
  return screens;
}

function sendFrame(channel: number, screens: Screens, w: number, h: number, data: Uint8Array | Uint8ClampedArray) {
  const rgba =
    Date.now() < screens.titleUntil && flat(screens).length > 1
      ? withTitle(screens, w, h, data)
      : new Uint8Array(data.buffer, data.byteOffset, data.length);
  return extDisplayFrame(channel, w, h, rgba);
}

/** Unloads the hidden page a few seconds after the last `display.page`. */
let pageIdle = 0;

// --- A page on a display is a browser the rider uses with the cursor in the game -------------
// The game hit-tests the cursor on the display's parts (`extDisplayInput`). The top 28 rows are
// the app's bar: Back, Home (the extension's address) and the address, which a click lets the
// rider type into. Below it is the page, and everything there goes to the page.
const BAR = 28;
const URL_X = 92;
const tab = {
  /** The extension's address, and where the rider went instead from the bar. */
  home: "",
  at: null as string | null,
  /** The address being typed, while the bar has the keys. */
  typing: null as string | null,
  url: "",
  /** A button went down on the page, so its release goes there wherever the cursor is. */
  pressed: false,
};

/** An address as typed: words search, a name like youtube.com gets https://. */
function typedUrl(t: string): string {
  const s = t.trim();
  if (/^https?:\/\//i.test(s)) return s;
  if (/^[^\s]+\.[^\s]+$/.test(s)) return "https://" + s;
  return "https://www.google.com/search?q=" + encodeURIComponent(s);
}

function goTo(url: string) {
  tab.at = url;
  void extDisplayPageGo(url).catch(() => {});
}

/** The rider's cursor and keys on `channel` since the last frame: the bar's own, and the page's. */
async function tabletInput(channel: number) {
  const events = (await extDisplayInput().catch(() => [])).filter((e) => e.channel === channel);
  const out: PageInput[] = [];
  for (const e of events) {
    const mouse = e.kind <= 4;
    const x = e.u * 512;
    const inBar = e.v * 256 < BAR;
    const onPage = { x: e.u, y: (e.v * 256 - BAR) / (256 - BAR), mods: e.mods };
    if (tab.typing !== null) {
      if (e.kind === 7) tab.typing += e.text;
      else if (e.kind === 5 && e.vk === 13) {
        if (tab.typing.trim()) goTo(typedUrl(tab.typing));
        tab.typing = null;
      } else if (e.kind === 5 && e.vk === 27) tab.typing = null;
      else if (e.kind === 5 && e.vk === 8) tab.typing = Array.from(tab.typing).slice(0, -1).join("");
      // A click anywhere but the address ends the typing, and does what it does.
      if (e.kind !== 2 || (inBar && x >= URL_X)) continue;
      tab.typing = null;
    }
    if (e.kind === 3 && tab.pressed) {
      tab.pressed = false;
      out.push({ type: "mouse", action: "up", button: e.button, ...onPage });
      continue;
    }
    if (!mouse) {
      out.push(e.kind === 7 ? { type: "text", text: e.text } : { type: "key", down: e.kind === 5, vk: e.vk, mods: e.mods });
      continue;
    }
    if (inBar) {
      if (e.kind === 2 && e.button === 0) {
        if (x < 44) void extDisplayPageBack().catch(() => {});
        else if (x < 88) goTo(tab.home);
        else if (x >= URL_X) tab.typing = "";
      }
      continue;
    }
    if (e.kind === 1) out.push({ type: "mouse", action: "move", button: 0, ...onPage });
    else if (e.kind === 2) {
      tab.pressed = true;
      out.push({ type: "mouse", action: "down", button: e.button, ...onPage });
    } else if (e.kind === 4) out.push({ type: "wheel", delta: e.wheel, ...onPage });
  }
  if (out.length) await extDisplayPageInput(out).catch(() => {});
}

/** The bar over the page. The game draws the cursor. */
function drawTablet(g: OffscreenCanvasRenderingContext2D) {
  g.fillStyle = "#1d1f23";
  g.fillRect(0, 0, 512, BAR);
  g.strokeStyle = "#e6e6e6";
  g.lineWidth = 2.5;
  g.lineCap = g.lineJoin = "round";
  g.beginPath();
  g.moveTo(26, 7);
  g.lineTo(18, 14);
  g.lineTo(26, 21);
  g.moveTo(57, 14);
  g.lineTo(66, 6);
  g.lineTo(75, 14);
  g.moveTo(60, 12);
  g.lineTo(60, 22);
  g.lineTo(72, 22);
  g.lineTo(72, 12);
  g.stroke();
  const typing = tab.typing !== null;
  g.fillStyle = typing ? "#fff" : "#33363b";
  g.beginPath();
  g.roundRect(URL_X, 4, 512 - URL_X - 4, 20, 10);
  g.fill();
  g.save();
  g.clip();
  g.font = "13px sans-serif";
  g.textBaseline = "middle";
  const text = typing ? tab.typing! : tab.url.replace(/^https?:\/\/(www\.)?/, "").replace(/\/$/, "");
  const room = 512 - URL_X - 24;
  const w = g.measureText(text).width;
  // Typing shows the end of what's typed; the address shows its start.
  const left = URL_X + 10 + (typing && w > room ? room - w : 0);
  g.fillStyle = typing ? "#111" : "#cfd1d4";
  g.fillText(text, left, 14.5);
  if (typing && Date.now() % 1000 < 500) g.fillRect(left + w + 1, 7, 1.5, 15);
  g.restore();
}

/** The current screen's title and its place among the channel's screens, over the frame. */
function withTitle(c: Screens, w: number, h: number, data: Uint8Array | Uint8ClampedArray): Uint8Array {
  const all = flat(c);
  const at = all.findIndex((x) => x.ext === c.ext && x.page === c.page);
  const canvas = new OffscreenCanvas(w, h);
  const g = canvas.getContext("2d")!;
  g.putImageData(new ImageData(new Uint8ClampedArray(data), w, h), 0, 0);
  // Centred, so a round gauge (which shows only the middle of the frame) shows it too.
  const u = h / 256;
  g.fillStyle = "rgba(0, 0, 0, 0.7)";
  g.fillRect(0, 140 * u, w, 80 * u);
  g.fillStyle = "#fff";
  g.font = `bold ${Math.round(34 * u)}px sans-serif`;
  g.textAlign = "center";
  g.textBaseline = "middle";
  g.fillText(all[at]?.title ?? "", w / 2, 168 * u, w - 16);
  all.forEach((_, i) => {
    g.beginPath();
    g.arc(w / 2 + (i - (all.length - 1) / 2) * 20 * u, 202 * u, 6 * u, 0, Math.PI * 2);
    g.fillStyle = i === at ? "#fff" : "rgba(255, 255, 255, 0.35)";
    g.fill();
  });
  const out = g.getImageData(0, 0, w, h).data;
  return new Uint8Array(out.buffer, out.byteOffset, out.length);
}

/** Run one of an extension's commands: delivered to its frames, which act on it. */
export function runCommand(ext: string, command: string): boolean {
  const set = frames.get(ext);
  if (!set?.size) return false;
  for (const h of set) h.emit("command", { id: command });
  return true;
}

/**
 * Call an MCP tool an extension declared and handles. The hook an MCP server inside the app
 * would use; see docs/extensions.md for how tools are exposed to an outside client.
 */
export function callExtensionTool(ext: string, name: string, args: unknown, timeoutMs = 10_000): Promise<unknown> {
  const e = current(ext);
  if (!e) return Promise.reject(new Error("that extension isn't enabled"));
  if (!e.granted.includes("mcp.tools")) return Promise.reject(new Error("mcp.tools isn't granted"));
  const tools = e.manifest.contributes?.mcp?.tools ?? [];
  if (!Array.isArray(tools) || !tools.some((t) => t?.name === name)) {
    return Promise.reject(new Error(`${ext} declares no tool '${name}'`));
  }
  const set = [...(frames.get(ext) ?? [])];
  const target = set.find((h) => h.main) ?? set[0];
  if (!target) return Promise.reject(new Error(`${e.manifest.name} isn't running`));
  const callId = crypto.randomUUID();
  return new Promise((resolve, reject) => {
    const timer = window.setTimeout(() => {
      toolCalls.delete(callId);
      reject(new Error(`${name} timed out`));
    }, timeoutMs);
    toolCalls.set(callId, {
      ext,
      resolve: (v) => {
        window.clearTimeout(timer);
        resolve(v);
      },
      reject: (err) => {
        window.clearTimeout(timer);
        reject(err);
      },
    });
    target.emit("mcp.call", { callId, name, args });
  });
}

/** Every tool from every enabled extension that may expose them. */
export function extensionTools(): { ext: string; name: string; description: string; inputSchema?: unknown }[] {
  return getSnapshot()
    .installed.filter((e) => e.enabled && !e.suspended && e.granted.includes("mcp.tools"))
    .flatMap((e) =>
      (e.manifest.contributes?.mcp?.tools ?? [])
        .filter((t) => typeof t?.name === "string" && /^[a-z0-9_]{1,64}$/.test(t.name))
        .map((t) => ({ ext: e.id, name: t.name, description: cleanLabel(t.description, 300), inputSchema: t.inputSchema })),
    );
}

type Method = (ext: InstalledExtension, params: Record<string, unknown>, h: FrameState) => unknown;

interface FrameState {
  gameTimer: number | null;
  /** The frame's live game subscription, if it asked for one (`game.stream`). */
  gameStop: (() => void) | null;
  /** When each display channel last took a frame from this frame (the 30 a second cap). */
  displayAt: Map<number, number>;
  lastGame: string;
  emit(event: string, data: unknown): void;
}

function need<T>(source: (() => Promise<T>) | undefined, what: string): Promise<T> {
  if (!source) return Promise.reject(new Error(`${what} isn't available in this app`));
  return source();
}

function makeMethods(host: BridgeHost): Record<string, Method> {
  return {
    ready: () => null,
    log: (ext, p) => {
      const level = ["log", "info", "warn", "error"].includes(String(p.level)) ? String(p.level) : "log";
      const list = logs.get(ext.id) ?? [];
      list.push({ at: Date.now(), level, text: String(p.text ?? "").slice(0, 500) });
      if (list.length > LOG_LINES) list.splice(0, list.length - LOG_LINES);
      logs.set(ext.id, list);
      return null;
    },
    "app.info": () => {
      const d = extensionData();
      return { app: d.app, version: d.appVersion, locale: host.locale(), theme: host.theme().mode };
    },
    "ext.permissions": (ext) => [...ext.granted],
    "storage.get": (ext, p) => readJson(kvKey(ext.id, "kv"))[String(p.key)] ?? null,
    "storage.keys": (ext) => Object.keys(readJson(kvKey(ext.id, "kv"))),
    "storage.set": (ext, p) => {
      const key = String(p.key ?? "");
      if (!key || key.length > 100) throw new Error("storage keys are 1 to 100 characters");
      const k = kvKey(ext.id, "kv");
      const all = readJson(k);
      all[key] = JSON.parse(JSON.stringify(p.value ?? null));
      const body = JSON.stringify(all);
      if (body.length > STORAGE_CAP) throw new Error("storage is full (512 KB per extension)");
      localStorage.setItem(k, body);
      return null;
    },
    "storage.remove": (ext, p) => {
      const k = kvKey(ext.id, "kv");
      const all = readJson(k);
      delete all[String(p.key)];
      localStorage.setItem(k, JSON.stringify(all));
      return null;
    },
    "settings.get": (ext) => extensionSettings(ext),
    "mods.list": () => need(extensionData().mods, "the mod list"),
    "servers.list": () => need(extensionData().servers, "the server list"),
    "friends.list": () => need(extensionData().friends, "the friends list"),
    "presets.list": () => need(extensionData().presets, "presets"),
    "coach.sessions": () => need(extensionData().coach, "MXB Coach sessions"),
    "studio.open": async (_ext, p) => {
      const screen = String(p.screen ?? "");
      if (!(STUDIO_SCREENS as readonly string[]).includes(screen)) throw new Error("unknown Studio screen");
      const open = extensionData().studio;
      if (!open) throw new Error("Frost's Studio can't be opened from this app");
      await open(screen as StudioScreen);
      return null;
    },
    "game.state": () => need(extensionData().gameState, "game state"),
    "game.subscribe": (ext, _p, f) => {
      if (!ext.granted.includes("game.state")) throw new Error("permission denied: game.state");
      const src = extensionData().gameState;
      if (!src || f.gameTimer !== null) return null;
      const tick = () =>
        void src()
          .then((s) => {
            const key = JSON.stringify(s);
            if (key !== f.lastGame) {
              f.lastGame = key;
              f.emit("game.changed", s);
            }
          })
          .catch(() => {});
      tick();
      f.gameTimer = window.setInterval(tick, 5000);
      return null;
    },
    // Displays in the game (`display.write`): a frame for frost_custom<channel> parts. At most
    // 30 a second per channel from one frame, and 512 x 256; the sandbox scales bigger canvases.
    "display.draw": async (ext, p, f) => {
      const channel = Number(p.channel);
      const width = Number(p.width);
      const height = Number(p.height);
      if (!Number.isInteger(channel) || channel < 1 || channel > 8) throw new Error("display channels are 1 to 8");
      if (!Number.isInteger(width) || !Number.isInteger(height) || width < 1 || height < 1 || width > 512 || height > 256)
        throw new Error("a display frame is at most 512 x 256");
      const data = p.data;
      if (!(data instanceof Uint8ClampedArray || data instanceof Uint8Array) || data.length !== width * height * 4)
        throw new Error("the pixels don't match the frame's size");
      const screens = takes(ext, f, channel);
      if (!screens) return false;
      await sendFrame(channel, screens, width, height, data);
      return true;
    },
    // A web page on a channel, as it looks now (`mxb.display.page`): the app loads it in a
    // hidden webview, and the extension calls this for every frame. The page unloads once its
    // screen stops asking, so a screen nobody is looking at costs nothing.
    "display.page": async (ext, p, f) => {
      const channel = Number(p.channel);
      if (!Number.isInteger(channel) || channel < 1 || channel > 8) throw new Error("display channels are 1 to 8");
      const screens = takes(ext, f, channel);
      if (!screens) return false;
      // The idle close counts from the end of a capture: under load one can take seconds, and
      // closing the page under it fails every capture after.
      window.clearTimeout(pageIdle);
      const home = String(p.url ?? "");
      if (home !== tab.home) Object.assign(tab, { home, at: null, typing: null });
      let jpeg: ArrayBuffer;
      try {
        await tabletInput(channel);
        jpeg = await extDisplayPage(tab.at ?? home);
        tab.url = (await extDisplayPageUrl().catch(() => null)) ?? tab.url;
      } finally {
        pageIdle = window.setTimeout(() => void extDisplayPageClose(), 3000);
      }
      const shot = await createImageBitmap(new Blob([jpeg]));
      const s = Math.min(512 / shot.width, (256 - BAR) / shot.height);
      const g = new OffscreenCanvas(512, 256).getContext("2d")!;
      g.fillStyle = "#000";
      g.fillRect(0, 0, 512, 256);
      g.drawImage(shot, (512 - shot.width * s) / 2, BAR, shot.width * s, shot.height * s);
      shot.close();
      drawTablet(g);
      await sendFrame(channel, screens, 512, 256, g.getImageData(0, 0, 512, 256).data);
      return true;
    },
    // This extension's screens on a channel, by title: ] and [ step through them in order.
    "display.screens": (ext, p) => {
      const channel = Number(p.channel);
      if (!Number.isInteger(channel) || channel < 1 || channel > 8) throw new Error("display channels are 1 to 8");
      const titles = Array.isArray(p.titles) ? p.titles.slice(0, 20).map((t) => cleanLabel(t, 40)) : [];
      if (!titles.length) throw new Error("a screen needs a title");
      joinScreens(channel, ext, titles);
      return null;
    },
    // The Game SDK. `game.read` gates both (METHOD_PERMISSION); the data is already fair.
    "game.read": () => {
      const live = extensionData().gameLive;
      if (!live) throw new Error("live game data isn't available in this app");
      return live.snapshot();
    },
    "game.track": () => {
      const live = extensionData().gameLive;
      if (!live) throw new Error("live game data isn't available in this app");
      return live.track();
    },
    "game.stream": (_ext, p, f) => {
      const live = extensionData().gameLive;
      if (!live) throw new Error("live game data isn't available in this app");
      f.gameStop?.();
      if (p.stop === true) {
        f.gameStop = null;
        return null;
      }
      // At most 20 frames a second into a frame: plenty for a tab, and a tab can't starve the app.
      const rate = Math.min(20, Math.max(1, Number(p.rate) || 10));
      const every = 1000 / rate;
      let last = 0;
      f.gameStop = live.subscribe(
        (s) => {
          const now = Date.now();
          if (now - last < every) return;
          last = now;
          f.emit("game.frame", s);
        },
        (e) => f.emit("game.event", e),
      );
      return null;
    },
    "ui.toast": (ext, p) => {
      const text = cleanLabel(p.text, 200);
      const kind: ToastKind = p.kind === "success" || p.kind === "error" ? p.kind : "info";
      if (text) host.toast(text, kind, ext);
      return null;
    },
    "ui.openExternal": async (ext, p) => {
      const url = String(p.url ?? "");
      let parsed: URL;
      try {
        parsed = new URL(url);
      } catch {
        throw new Error("not a URL");
      }
      if (parsed.protocol !== "https:" && parsed.protocol !== "http:") throw new Error("only http(s) links open");
      if (parsed.username || parsed.password) throw new Error("links with credentials don't open");
      if (!(await host.confirmOpen(parsed.href, ext))) return false;
      await host.openUrl(parsed.href);
      return true;
    },
    "mcp.result": (ext, p) => {
      const call = toolCalls.get(String(p.callId));
      if (!call || call.ext !== ext.id) return null;
      toolCalls.delete(String(p.callId));
      if (p.error) call.reject(new Error(cleanLabel(p.error, 300)));
      else call.resolve(JSON.parse(JSON.stringify(p.result ?? null)));
      return null;
    },
  };
}

/**
 * Wire one frame to the bridge. Returns a disposer. `main` marks the extension's invisible
 * background page, which is where MCP tool calls go first.
 */
export function attachBridge(
  frame: HTMLIFrameElement,
  extId: string,
  host: BridgeHost,
  opts: { main?: boolean; onBreach?: () => void } = {},
): () => void {
  const methods = makeMethods(host);
  let windowStart = 0;
  let count = 0;

  const emit = (event: string, data: unknown) => {
    // `*` because the frame's origin is opaque and has no name to target. Safe only because
    // the frame cannot navigate away (sandbox + the app's frame-src), and see `onLoad`.
    frame.contentWindow?.postMessage({ mxbext: 1, event, data }, "*");
  };
  const state: FrameState = { gameTimer: null, gameStop: null, lastGame: "", displayAt: new Map(), emit };
  const handle: Handle = { ext: extId, main: opts.main === true, emit };

  const reply = (id: number, body: { result?: unknown; error?: string }) =>
    frame.contentWindow?.postMessage({ mxbext: 1, id, ...body }, "*");

  const onMessage = (e: MessageEvent) => {
    if (!frame.contentWindow || e.source !== frame.contentWindow) return;
    const m = e.data as { mxbext?: unknown; id?: unknown; method?: unknown; params?: unknown };
    if (!m || m.mxbext !== 1 || typeof m.id !== "number" || typeof m.method !== "string") return;
    const id = m.id;
    const fn = Object.prototype.hasOwnProperty.call(methods, m.method) ? methods[m.method] : undefined;
    if (!fn) return reply(id, { error: `unknown method ${m.method.slice(0, 40)}` });
    const ext = current(extId);
    if (!ext) return reply(id, { error: "this extension is disabled" });
    const perm = METHOD_PERMISSION[m.method];
    if (perm && !ext.granted.includes(perm)) return reply(id, { error: `permission denied: ${perm}` });
    const now = Date.now();
    if (now - windowStart > 1000) {
      windowStart = now;
      count = 0;
    }
    // Console lines don't spend the budget real calls need; the log ring buffer bounds them.
    if (m.method !== "log" && ++count > RATE_PER_SEC) return reply(id, { error: "too many calls" });
    const params = m.params && typeof m.params === "object" ? (m.params as Record<string, unknown>) : {};
    Promise.resolve()
      .then(() => fn(ext, params, state))
      .then(
        (result) => reply(id, { result: result === undefined ? null : result }),
        (err) => reply(id, { error: String(err instanceof Error ? err.message : err).slice(0, 300) }),
      );
  };

  // A srcdoc frame loads once. A second load means it navigated, which the CSP should have
  // stopped; whatever it is now, it is not the extension we vetted, so it gets nothing more.
  let loads = 0;
  const onLoad = () => {
    loads += 1;
    if (loads > 1) {
      dispose();
      frame.removeAttribute("srcdoc");
      frame.src = "about:blank";
      opts.onBreach?.();
      return;
    }
    emit("theme", host.theme());
  };

  window.addEventListener("message", onMessage);
  frame.addEventListener("load", onLoad);
  if (!frames.has(extId)) frames.set(extId, new Set());
  frames.get(extId)!.add(handle);
  if (current(extId)?.granted.includes("display.write")) watchPresses();

  let disposed = false;
  function dispose() {
    if (disposed) return;
    disposed = true;
    window.removeEventListener("message", onMessage);
    frame.removeEventListener("load", onLoad);
    if (state.gameTimer !== null) window.clearInterval(state.gameTimer);
    state.gameStop?.();
    frames.get(extId)?.delete(handle);
    if (!frames.get(extId)?.size) leaveScreens(extId);
  }
  return dispose;
}
