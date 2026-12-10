import { expect, test } from "bun:test";
import { isChristmas } from "@frost/shared/lib/season";

test("Christmas is on from Dec 1 through Jan 6, local time, every year", () => {
  expect(isChristmas(new Date(2026, 10, 30, 23, 59, 59))).toBe(false);
  expect(isChristmas(new Date(2026, 11, 1, 0, 0, 0))).toBe(true);
  expect(isChristmas(new Date(2026, 11, 31, 23, 59))).toBe(true);
  expect(isChristmas(new Date(2027, 0, 6, 23, 59, 59))).toBe(true);
  expect(isChristmas(new Date(2027, 0, 7, 0, 0, 0))).toBe(false);
  expect(isChristmas(new Date(2030, 6, 15))).toBe(false);
  expect(isChristmas(new Date(2030, 11, 24))).toBe(true);
});
