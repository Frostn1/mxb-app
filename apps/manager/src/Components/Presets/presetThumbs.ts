import type { Loadout } from "@frost/shared/types";

export const THUMB_VERSION = 3;
const memory = new Map<string, string>();
const DB = "mxb-preset-thumbs";
const STORE = "thumbs";

function stable(value: unknown): string {
  if (Array.isArray(value)) return `[${value.map(stable).join(",")}]`;
  if (value && typeof value === "object") return `{${Object.entries(value).sort(([a], [b]) => a.localeCompare(b)).map(([k, v]) => `${JSON.stringify(k)}:${stable(v)}`).join(",")}}`;
  return JSON.stringify(value);
}

export function presetThumbKey(loadout: Loadout, bike: string, variant: string, tyres: string): string {
  const input = stable({ loadout, bike, variant, tyres, version: THUMB_VERSION });
  let hash = 2166136261;
  for (let i = 0; i < input.length; i += 1) hash = Math.imul(hash ^ input.charCodeAt(i), 16777619);
  return `v${THUMB_VERSION}-${(hash >>> 0).toString(36)}`;
}

function openDb(): Promise<IDBDatabase> {
  return new Promise((resolve, reject) => {
    const request = indexedDB.open(DB, 1);
    request.onupgradeneeded = () => request.result.createObjectStore(STORE, { keyPath: "key" });
    request.onsuccess = () => resolve(request.result);
    request.onerror = () => reject(request.error);
  });
}

function request<T>(value: IDBRequest<T>): Promise<T> {
  return new Promise((resolve, reject) => {
    value.onsuccess = () => resolve(value.result);
    value.onerror = () => reject(value.error);
  });
}

export function oldestThumbKeys(rows: { key: string; time: number }[], cap = 200): string[] {
  return [...rows].sort((a, b) => a.time - b.time).slice(0, Math.max(0, rows.length - cap)).map((row) => row.key);
}

export async function getPresetThumb(key: string): Promise<string | null> {
  if (memory.has(key)) return memory.get(key)!;
  try {
    const db = await openDb();
    const row = await request<{ key: string; src: string } | undefined>(db.transaction(STORE).objectStore(STORE).get(key));
    db.close();
    if (row?.src) memory.set(key, row.src);
    return row?.src ?? null;
  } catch { return null; }
}

export async function putPresetThumb(key: string, src: string): Promise<void> {
  memory.set(key, src);
  try {
    const db = await openDb();
    const tx = db.transaction(STORE, "readwrite");
    tx.objectStore(STORE).put({ key, src, time: Date.now() });
    await new Promise<void>((resolve, reject) => { tx.oncomplete = () => resolve(); tx.onerror = () => reject(tx.error); });
    const rows = await request<{ key: string; time: number }[]>(db.transaction(STORE).objectStore(STORE).getAll());
    const remove = oldestThumbKeys(rows);
    if (remove.length) {
      const trim = db.transaction(STORE, "readwrite");
      remove.forEach((old) => { trim.objectStore(STORE).delete(old); memory.delete(old); });
    }
    db.close();
  } catch { /* Thumbnails are an optional cache. */ }
}

type Rect = { x: number; y: number; w: number; h: number };

/**
 * The 4:3 window to cut from a capture: tight around whatever differs from the backdrop
 * (sampled at the top-left corner), padded, clamped to the image. The viewer frames for a
 * person to orbit, so the models sit small in the middle; a card wants them filling it.
 * Nothing found falls back to a centred cover-crop.
 */
export function thumbCrop(rgba: Uint8ClampedArray, width: number, height: number, aspect = 4 / 3): Rect {
  const [r0, g0, b0] = [rgba[0], rgba[1], rgba[2]];
  let x0 = width, y0 = height, x1 = -1, y1 = -1;
  for (let y = 0; y < height; y += 2) {
    for (let x = 0; x < width; x += 2) {
      const i = (y * width + x) * 4;
      if (Math.abs(rgba[i] - r0) + Math.abs(rgba[i + 1] - g0) + Math.abs(rgba[i + 2] - b0) <= 24) continue;
      if (x < x0) x0 = x;
      if (x > x1) x1 = x;
      if (y < y0) y0 = y;
      if (y > y1) y1 = y;
    }
  }
  let w: number, h: number, cx: number, cy: number;
  if (x1 < 0) {
    w = Math.min(width, height * aspect);
    h = w / aspect;
    cx = width / 2;
    cy = height / 2;
  } else {
    w = (x1 - x0 + 2) * 1.2;
    h = (y1 - y0 + 2) * 1.2;
    if (w / h < aspect) w = h * aspect;
    else h = w / aspect;
    // Never zoom in past the capture's own pixels by much, or a lone model turns to mush.
    const min = Math.min(width, height * aspect) * 0.35;
    if (w < min) { w = min; h = w / aspect; }
    if (w > width) { w = width; h = w / aspect; }
    if (h > height) { h = height; w = h * aspect; }
    cx = (x0 + x1) / 2;
    cy = (y0 + y1) / 2;
  }
  const x = Math.min(Math.max(cx - w / 2, 0), width - w);
  const y = Math.min(Math.max(cy - h / 2, 0), height - h);
  return { x, y, w, h };
}

export async function downscaleThumb(png: Uint8Array): Promise<string> {
  const bytes = new Uint8Array(png.byteLength);
  bytes.set(png);
  const blob = new Blob([bytes.buffer], { type: "image/png" });
  const bitmap = await createImageBitmap(blob);
  const full = new OffscreenCanvas(bitmap.width, bitmap.height);
  const fullCtx = full.getContext("2d");
  fullCtx?.drawImage(bitmap, 0, 0);
  const pixels = fullCtx?.getImageData(0, 0, bitmap.width, bitmap.height).data;
  const crop = pixels ? thumbCrop(pixels, bitmap.width, bitmap.height) : { x: 0, y: 0, w: bitmap.width, h: bitmap.height };
  const canvas = typeof OffscreenCanvas !== "undefined" ? new OffscreenCanvas(192, 144) : Object.assign(document.createElement("canvas"), { width: 192, height: 144 });
  // `canvas` is either kind, so its `getContext` overloads collapse to the generic union.
  const ctx = canvas.getContext("2d") as CanvasRenderingContext2D | OffscreenCanvasRenderingContext2D | null;
  if (ctx) {
    ctx.imageSmoothingQuality = "high";
    ctx.drawImage(bitmap, crop.x, crop.y, crop.w, crop.h, 0, 0, 192, 144);
  }
  bitmap.close();
  const out = "convertToBlob" in canvas ? await canvas.convertToBlob({ type: "image/webp", quality: 0.8 }) : await new Promise<Blob>((resolve) => (canvas as HTMLCanvasElement).toBlob((b) => resolve(b!), "image/webp", 0.8));
  return await new Promise<string>((resolve, reject) => { const reader = new FileReader(); reader.onload = () => resolve(String(reader.result)); reader.onerror = () => reject(reader.error); reader.readAsDataURL(out); });
}
