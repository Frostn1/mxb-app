import { expect, test } from "bun:test";
import {
  AUTO_ROUTES,
  AUTO_SUBPATH,
  MOD_TYPES,
  autoRouteLabel,
  installTarget,
  titleNamesBike,
} from "@frost/shared/api/mods";

const bikelife = MOD_TYPES.find((mt) => mt.id === "bikelife")!;
const tracks = MOD_TYPES.find((mt) => mt.id === "tracks")!;
const bikes = MOD_TYPES.find((mt) => mt.id === "bikes")!;

test("Bikelife installs by the route picked, never into another type's root", () => {
  expect(installTarget(bikelife, AUTO_SUBPATH)).toEqual({ subpath: "auto", destFolder: "" });
  expect(installTarget(bikelife, "mods/bikes")).toEqual({ subpath: "mods/bikes", destFolder: "" });
  expect(installTarget(bikelife, "mods/rider")).toEqual({ subpath: "mods/rider", destFolder: "" });
  // What older builds remembered for it (the empty "Tracks (root)" value), or anything
  // else, means sorted by content.
  for (const stale of ["", "MX", "KTM450/paints", "mods/tracks"]) {
    expect(installTarget(bikelife, stale).subpath).toBe(AUTO_SUBPATH);
  }
});

test("a type with its own folder installs into the picked folder there", () => {
  expect(installTarget(tracks, "")).toEqual({ subpath: "mods/tracks", destFolder: "" });
  expect(installTarget(bikes, "KTM450/paints")).toEqual({
    subpath: "mods/bikes",
    destFolder: "KTM450/paints",
  });
});

test("every Bikelife route has its own label, none of them a track", () => {
  expect(AUTO_ROUTES).toEqual(["auto", "mods/bikes", "mods/rider"]);
  expect(AUTO_ROUTES.map(autoRouteLabel)).toEqual([
    "modType.autoDest",
    "modType.bikes",
    "modType.rider",
  ]);
});

test("a Bikelife title naming a bike reads as a bike", () => {
  expect(titleNamesBike("KTM 450 SX-F SM | STENMARK BOLDDESIGNZ")).toBe(true);
  expect(titleNamesBike("Honda CRF450R supermoto build")).toBe(true);
  expect(titleNamesBike("Streetwear hoodie pack")).toBe(false);
});
