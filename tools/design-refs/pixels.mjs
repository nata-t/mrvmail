// Pure helpers for the pixel sampler (Phase 2.2.1). No image I/O here, so the
// arithmetic is tested without fixtures.

// ANCHOR: parse_args
// Splits "<file> <n> <n> … [--scale s] [--box b]" into positional values and
// options. Coordinates are the file's own pixels (what an image viewer shows);
// --scale is the capture's density (2 for a retina capture), used to report
// 1x values; --box averages a b×b area to smooth JPEG and AVIF noise.
export function parseArgs(argv, count) {
  const options = { scale: 1, box: 1 };
  const positional = [];
  for (let i = 0; i < argv.length; i++) {
    const flag = argv[i].match(/^--(scale|box)$/);
    if (flag) options[flag[1]] = Number(argv[++i]);
    else positional.push(argv[i]);
  }
  const [file, ...rest] = positional;
  const numbers = rest.map(Number);
  if (!file || numbers.length !== count || numbers.some((n) => !Number.isFinite(n))) {
    throw new Error(`expected <file> and ${count} numbers`);
  }
  if (!(options.scale > 0) || !Number.isInteger(options.box) || options.box < 1) {
    throw new Error("--scale must be > 0 and --box a whole number ≥ 1");
  }
  return { file, numbers, ...options };
}
// ANCHOR_END: parse_args

export function toHex([r, g, b]) {
  return "#" + [r, g, b].map((v) => Math.round(v).toString(16).padStart(2, "0")).join("");
}

// Averages the channels of a box of pixels read from raw RGB(A) data.
// `raw` is { data, width, height, channels } as sharp returns it.
export function averageBox(raw, x, y, box) {
  const half = Math.floor(box / 2);
  const sum = [0, 0, 0];
  let n = 0;
  for (let py = y - half; py < y - half + box; py++) {
    for (let px = x - half; px < x - half + box; px++) {
      if (px < 0 || py < 0 || px >= raw.width || py >= raw.height) continue;
      const at = (py * raw.width + px) * raw.channels;
      for (let c = 0; c < 3; c++) sum[c] += raw.data[at + c];
      n++;
    }
  }
  if (n === 0) throw new Error(`(${x}, ${y}) is outside the ${raw.width}×${raw.height} image`);
  return sum.map((v) => v / n);
}

// Distance between two points, converted from file pixels to 1x pixels.
export function measure([x1, y1, x2, y2], scale) {
  const dx = Math.abs(x2 - x1) / scale;
  const dy = Math.abs(y2 - y1) / scale;
  return { dx, dy, distance: Math.hypot(dx, dy) };
}

export function round(n) {
  return Math.round(n * 100) / 100;
}
