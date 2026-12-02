import test from "node:test";
import assert from "node:assert/strict";
import { monday, shift, lanes, clock, minutes } from "../src/lib/calendar.ts";
test("week boundaries and time edits", () => {
  assert.equal(monday("2026-12-03"), "2026-11-30");
  assert.equal(shift("2026-11-30", 7), "2026-12-07");
  assert.equal(minutes(clock(915)), 915);
});
test("overlapping items share columns; an adjacent appointment takes full width", () => {
  const items = [
    [600, 660],
    [620, 680],
    [680, 700],
  ].map(([start, finish], id) => ({ id, start, finish }));
  assert.deepEqual(
    lanes(items).map((x) => [x.lane, x.count]),
    [
      [0, 2],
      [1, 2],
      [0, 1],
    ],
  );
});
