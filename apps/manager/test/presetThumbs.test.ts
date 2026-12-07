import { expect, test } from "bun:test";
import { EMPTY_LOADOUT } from "@frost/shared/lib/presets";
import { oldestThumbKeys, presetThumbKey, thumbCrop } from "../src/Components/Presets/presetThumbs";
import { runSerialQueue } from "../src/Components/Presets/presetThumbQueue";

test("thumbnail keys are stable and include every scene input", () => {
  const reordered = Object.fromEntries(Object.entries(EMPTY_LOADOUT).reverse()) as typeof EMPTY_LOADOUT;
  const base = presetThumbKey(EMPTY_LOADOUT, "KTM", "Stock", "Dunlop");
  expect(presetThumbKey(reordered, "KTM", "Stock", "Dunlop")).toBe(base);
  expect(presetThumbKey({ ...EMPTY_LOADOUT, helmet: "Airoh" }, "KTM", "Stock", "Dunlop")).not.toBe(base);
  expect(presetThumbKey(EMPTY_LOADOUT, "Honda", "Stock", "Dunlop")).not.toBe(base);
  expect(presetThumbKey(EMPTY_LOADOUT, "KTM", "Factory", "Dunlop")).not.toBe(base);
  expect(presetThumbKey(EMPTY_LOADOUT, "KTM", "Stock", "Pirelli")).not.toBe(base);
});

test("the cache drops its oldest rows over the cap", () => {
  const rows = Array.from({ length: 203 }, (_, time) => ({ key: String(time), time }));
  expect(oldestThumbKeys(rows)).toEqual(["0", "1", "2"]);
});

test("queue work is serial and a timeout does not block the next job", async () => {
  const events: string[] = [];
  await runSerialQueue(["slow", "next"], async (name) => {
    events.push(`start:${name}`);
    if (name === "slow") await new Promise<void>(() => {});
    events.push(`end:${name}`);
  }, 5);
  expect(events).toEqual(["start:slow", "start:next", "end:next"]);
});

test("thumb crop frames the models, not the backdrop", () => {
  const w = 400, h = 300;
  const px = new Uint8ClampedArray(w * h * 4).fill(16);
  for (let y = 120; y < 180; y++) for (let x = 150; x < 230; x++) px.set([200, 120, 40, 255], (y * w + x) * 4);
  const c = thumbCrop(px, w, h);
  expect(c.w / c.h).toBeCloseTo(4 / 3);
  expect(c.x).toBeLessThanOrEqual(150);
  expect(c.x + c.w).toBeGreaterThanOrEqual(230);
  expect(c.y).toBeLessThanOrEqual(120);
  expect(c.y + c.h).toBeGreaterThanOrEqual(180);
  expect(c.w).toBeLessThan(w);
  const empty = thumbCrop(new Uint8ClampedArray(w * h * 4).fill(16), w, h);
  expect(empty).toEqual({ x: 0, y: 0, w: 400, h: 300 });
});
