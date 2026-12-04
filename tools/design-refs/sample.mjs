#!/usr/bin/env node
// Pixel sampler for reference screenshots (Phase 2.2.1).
//   sample  <file> <x> <y> [--scale s] [--box b]       prints the hex color
//   measure <file> <x1> <y1> <x2> <y2> [--scale s]     prints the 1x distance
// Paths are relative to the repo root or absolute. See pixels.mjs for the units.
import { isAbsolute, join, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import sharp from "sharp";
import { averageBox, measure, parseArgs, round, toHex } from "./pixels.mjs";

const root = join(dirname(fileURLToPath(import.meta.url)), "../..");
const resolve = (file) => (isAbsolute(file) ? file : join(root, file));

async function readRaw(file) {
  const { data, info } = await sharp(resolve(file))
    .removeAlpha()
    .raw()
    .toBuffer({ resolveWithObject: true });
  return { data, width: info.width, height: info.height, channels: info.channels };
}

async function sampleCommand(argv) {
  const { file, numbers, scale, box } = parseArgs(argv, 2);
  const [x, y] = numbers;
  const color = averageBox(await readRaw(file), x, y, box);
  const at = scale === 1 ? "" : `  (1x: ${round(x / scale)}, ${round(y / scale)})`;
  console.log(`${toHex(color)}${at}`);
}

async function measureCommand(argv) {
  const { file, numbers, scale } = parseArgs(argv, 4);
  const { width, height } = await sharp(resolve(file)).metadata();
  const outside = numbers.some((n, i) => n < 0 || n >= (i % 2 === 0 ? width : height));
  if (outside) throw new Error(`a point is outside the ${width}×${height} image`);
  const { dx, dy, distance } = measure(numbers, scale);
  console.log(`dx ${round(dx)}  dy ${round(dy)}  distance ${round(distance)}  (1x px)`);
}

const [command, ...argv] = process.argv.slice(2);
const commands = { sample: sampleCommand, measure: measureCommand };
if (!commands[command]) {
  console.error("usage: sample.mjs sample|measure <file> <coordinates…> [--scale s] [--box b]");
  process.exit(2);
}
commands[command](argv).catch((error) => {
  console.error(error.message);
  process.exit(1);
});
