// Recipes for icons the Notion Icons sample lacks (Phase 2.2.7). Each part
// either reuses strokes from a sample icon (`icon`, `pick`) moved by `at`
// (an SVG transform in 24×24 cell space, applied after the part is moved to
// its own cell's origin), or is a short `draw`n stroke in the same weight.
// `alpha` parts become the 30% layer in the duotone style, as in the sample.
// `scale` is the uniform scale inside `at`, used to keep strokes 1px wide.

const vInCircle = (b) => b.w < 10 && b.h < 10 && b.x0 > 4; // the chevron inside *-circle
const largest = (b, all) => b.area === Math.max(...all.map((x) => x.area));
const all = () => true;
// An 8-tooth gear outline around (12, 12), as straight strokes like the sample's
// plus and minus. Teeth reach radius 9.5, valleys 7.2.
function gear() {
  const at = (deg, r) => {
    const a = (deg * Math.PI) / 180;
    return `${(12 + r * Math.cos(a)).toFixed(2)} ${(12 + r * Math.sin(a)).toFixed(2)}`;
  };
  const points = [];
  for (let k = 0; k < 8; k++) {
    const t = k * 45;
    points.push(at(t - 13, 7.2), at(t - 8, 9.5), at(t + 8, 9.5), at(t + 13, 7.2));
  }
  return `M${points.join("L")}Z`;
}

const chevron = (name) => [
  { icon: name, pick: vInCircle, at: `translate(12 12) scale(1.5) translate(-12 -12.4)`, scale: 1.5 },
];

// A rounded square outline, for the Microsoft mark's four tiles.
const tile = (x, y, w = 7) =>
  `M${x + 1} ${y}H${x + w - 1}A1 1 0 0 1 ${x + w} ${y + 1}V${y + w - 1}A1 1 0 0 1 ${x + w - 1} ${y + w}` +
  `H${x + 1}A1 1 0 0 1 ${x} ${y + w - 1}V${y + 1}A1 1 0 0 1 ${x + 1} ${y}Z`;

// ANCHOR: recipes
export const recipes = {
  "chevron-down": chevron("chevron-down-circle"),
  "chevron-up": chevron("chevron-up-circle"),
  "chevron-left": chevron("chevron-left-circle"),
  "chevron-right": chevron("chevron-right-circle"),
  reply: [{ icon: "share", pick: all, at: "translate(24 0) scale(-1 1)", scale: 1 }],
  search: [
    { icon: "power-off", pick: largest, at: "translate(10 10) rotate(135) scale(0.62) translate(-11.7 -13.1)", scale: 0.62 },
    { icon: "minus", pick: all, at: "translate(17.5 17.5) rotate(45) scale(0.7) translate(-12 -12)", scale: 0.7, alpha: true },
  ],
  refresh: [
    { icon: "power-off", pick: largest, at: "translate(12 12) rotate(45) scale(0.82) translate(-11.7 -13.1)", scale: 0.82 },
    { draw: "M14.2 1.4L15.7 4L12.8 4.5" },
  ],
  snooze: [
    { icon: "chevron-down-circle", pick: (b) => !vInCircle(b), at: "", scale: 1 },
    { draw: "M12 6.5V12.5L15.5 14.5", alpha: true },
  ],
  star: [
    { icon: "ranking-star", pick: (b) => b.y0 < 3 && b.w > 5, at: "translate(12 12.4) scale(2.6) translate(-11.75 -4.05)", scale: 2.6, fill: true },
  ],
  label: [
    { icon: "delete-left", pick: largest, at: "translate(0 0.4)", scale: 1, alpha: true },
    { icon: "ellipsis", pick: (b) => b.w > 5 && b.x0 < 1, at: "translate(6 12) scale(0.6) translate(-3 -11.9)", scale: 0.6 },
  ],
  archive: [
    { icon: "browser", pick: largest, at: "translate(12 13) scale(1 0.82) translate(-12.05 -12.25)", scale: 0.9 },
    { icon: "browser", pick: (b) => b.h < 1, at: "translate(0 1.8)", scale: 1, alpha: true },
    { icon: "minus", pick: all, at: "translate(12 13.5) scale(0.35 1) translate(-12 -12)", scale: 1 },
  ],
  mail: [
    { icon: "browser", pick: largest, at: "translate(12 12) scale(1 0.74) translate(-12.05 -12.25)", scale: 0.87 },
    { draw: "M2.5 6.5C6 9.3 8.8 11.6 12 13.4C15.2 11.6 18 9.3 21.5 6.5", alpha: true },
  ],
  trash: [
    { icon: "minus", pick: all, at: "translate(12 5.5) scale(1.4 1) translate(-12 -12)", scale: 1 },
    { draw: "M9.5 5.5V3.5H14.5V5.5" },
    { icon: "browser", pick: largest, at: "translate(12 14.3) scale(0.64 0.74) translate(-12.05 -12.25)", scale: 0.69 },
    { draw: "M10 10.5V17.5M14 10.5V17.5", alpha: true },
  ],
  lock: [
    { draw: "M7.5 11V8.5C7.5 5.9 9.5 4 12 4C14.5 4 16.5 5.9 16.5 8.5V11" },
    { icon: "browser", pick: largest, at: "translate(12 15.5) scale(0.72 0.42) translate(-12.05 -12.25)", scale: 0.55 },
    { draw: "M12 14.5V16.5", alpha: true },
  ],
  eye: [
    { draw: "M1.5 12C4.2 7.3 7.9 5 12 5C16.1 5 19.8 7.3 22.5 12C19.8 16.7 16.1 19 12 19C7.9 19 4.2 16.7 1.5 12Z" },
    { icon: "chevron-down-circle", pick: largest, at: "translate(12 12) scale(0.2) translate(-11.3 -10.9)", scale: 0.2, alpha: true },
  ],
  filter: [
    { icon: "minus", pick: all, at: "translate(12 6.5) scale(1.4 1) translate(-12 -12)", scale: 1 },
    { icon: "minus", pick: all, at: "translate(12 12) scale(0.95 1) translate(-12 -12)", scale: 1 },
    { icon: "minus", pick: all, at: "translate(12 17.5) scale(0.5 1) translate(-12 -12)", scale: 1, alpha: true },
  ],
  settings: [
    { draw: gear() },
    { icon: "chevron-down-circle", pick: largest, at: "translate(12 12) scale(0.24) translate(-11.3 -10.9)", scale: 0.24, alpha: true },
  ],
  // The provider marks, redrawn as one-colour outlines in the sample's weight
  // (decision 0013's accepted difference): the G as an open arc with its bar,
  // and Microsoft's four tiles.
  "provider-google": [
    { draw: "M18.1 6.2A8.5 8.5 0 1 0 20.5 12" },
    { draw: "M20.5 12H12.5", alpha: true },
  ],
  "provider-microsoft": [
    { draw: tile(4, 4) },
    { draw: tile(13, 4), alpha: true },
    { draw: tile(4, 13), alpha: true },
    { draw: tile(13, 13) },
  ],
  attachment: [
    { draw: "M15.8 7.2L8.9 14.1C8.1 14.9 8.1 16.2 8.9 17C9.7 17.8 11 17.8 11.8 17L19 9.8C20.6 8.2 20.6 5.7 19 4.1C17.4 2.5 14.9 2.5 13.3 4.1L5.6 11.8C3.2 14.2 3.2 18 5.6 20.4C8 22.8 11.8 22.8 14.2 20.4L20.5 14.1" },
  ],
};
// ANCHOR_END: recipes
