import { expect, test } from "bun:test";
import { isLiveryContext, isSoundContext, MOD_TYPES } from "@frost/shared/api/mods";

const bikes = MOD_TYPES.find((mt) => mt.id === "bikes")!;
const tracks = MOD_TYPES.find((mt) => mt.id === "tracks")!;

// What mxb-mods files a livery under, as the post lists it (opened from Home or search,
// so there is no Browse tab id).
const livery = ["2023 KTM 450 SX-F OEM", "Bikes", "Liveries"];

test("a livery opened outside the Liveries tab is still a livery", () => {
  expect(isLiveryContext(bikes, null, livery)).toBe(true);
  expect(isLiveryContext(bikes, 29, ["Bikes", "Virtual Team Bike Liveries"])).toBe(true);
  expect(isLiveryContext(bikes, null, ["Bikes", "OEM"])).toBe(false);
  expect(isLiveryContext(tracks, null, livery)).toBe(false);
});

test("a sound mod opened outside the Sounds tab is still a sound mod", () => {
  expect(isSoundContext(bikes, null, ["Bikes", "Sounds"])).toBe(true);
  expect(isSoundContext(bikes, null, livery)).toBe(false);
});
