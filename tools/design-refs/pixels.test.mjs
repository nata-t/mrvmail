import { test } from "node:test";
import assert from "node:assert/strict";
import { averageBox, measure, parseArgs, toHex } from "./pixels.mjs";

// A 3×2 RGB image: white, black, red / gray, white, blue.
const raw = {
  width: 3,
  height: 2,
  channels: 3,
  data: Uint8Array.from([255, 255, 255, 0, 0, 0, 255, 0, 0, 128, 128, 128, 255, 255, 255, 0, 0, 255]),
};

test("a white pixel prints #ffffff", () => {
  assert.equal(toHex(averageBox(raw, 0, 0, 1)), "#ffffff");
});

test("hex is zero-padded and rounded", () => {
  assert.equal(toHex([0, 10.4, 255]), "#000aff");
});

test("a box averages only the pixels inside the image", () => {
  // Box 3 at (0, 0) covers (0,0) (1,0) (0,1) (1,1): white, black, gray, white.
  assert.deepEqual(averageBox(raw, 0, 0, 3), [159.5, 159.5, 159.5]);
});

test("sampling outside the image throws", () => {
  assert.throws(() => averageBox(raw, 5, 5, 1), /outside the 3×2 image/);
});

test("measure converts file pixels to 1x pixels", () => {
  assert.deepEqual(measure([0, 0, 60, 80], 2), { dx: 30, dy: 40, distance: 50 });
});

test("parseArgs reads options anywhere and checks the count", () => {
  const args = parseArgs(["a.png", "--scale", "2", "10", "20", "--box", "3"], 2);
  assert.deepEqual(args, { file: "a.png", numbers: [10, 20], scale: 2, box: 3 });
  assert.throws(() => parseArgs(["a.png", "10"], 2), /expected <file> and 2 numbers/);
  assert.throws(() => parseArgs(["a.png", "1", "2", "--box", "0"], 2), /--box/);
});
