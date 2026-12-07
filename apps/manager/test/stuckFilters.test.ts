import { expect, test } from "bun:test";
import { sourceAfterCategory } from "../src/Components/Mods/sources";
import { activeRegion } from "../src/lib/serverRegion";

// Survey (v0.20.11): "cant remove all filters".

test("the All category on the merged source keeps every source", () => {
  expect(sourceAfterCategory("all", 22, 22)).toBe("all");
  // A narrow mxb-mods category still names mxb-mods.
  expect(sourceAfterCategory("all", 120, 22)).toBe("mods");
  expect(sourceAfterCategory("hub", 120, 22)).toBe("hub");
});

test("a region the list no longer offers stops narrowing it", () => {
  expect(activeRegion("europe", ["europe", "na-east"])).toBe("europe");
  // The dropdown is hidden with one region or none, so nothing could clear these.
  expect(activeRegion("europe", ["na-east"])).toBe("all");
  expect(activeRegion("europe", ["na-east", "oceania"])).toBe("all");
  expect(activeRegion("europe", [])).toBe("all");
});
