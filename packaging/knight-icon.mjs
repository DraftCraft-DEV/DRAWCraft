#!/usr/bin/env node
// Draw DRAWCraft's app icon: an engraved knight's helm on a full-bleed tile.
//
// Original artwork for DRAWCraft by WithShalom Studios, generated in code so its provenance is this file.
// Copyright (c) 2026 Design Engineering Ventures (transferred from WithShalom Studios on 29 December
// 2026). The icon is a DRAWCraft™ mark: this file and what it draws are under the brand terms in
// assets/app-icon/LICENSE.txt, not under the code licence. It follows the Crafting Apps icon template (assets/app-icon/README.md): a head-and-shoulders
// portrait in three colours (ink, paper, the app's colour), a 512 viewBox and a rounded tile (rx 112).
// The shading is engraving: lines that swell from a highlight into the shadow, never filled tones.
//
//     node packaging/knight-icon.mjs > assets/app-icon/vectorcraft.svg
//
// Node only, no packages; the output is deterministic. (A port of the October 2026 knight-icon.py that
// writes the same SVG byte for byte.)

const INK = "#0b0b0c";
const PAPER = "#efe9dc";
const FIELD = "#2d5c9e"; // DRAWCraft's colour: heraldic azure

const out = [];
const defs = [];
let ids = 0;

function nid(prefix) {
  ids += 1;
  return `${prefix}${ids}`;
}

// Round half to even, as Python's round() does.
function roundHalfEven(x) {
  const r = Math.round(x);
  return Math.abs(x % 1) === 0.5 && r % 2 !== 0 ? r - 1 : r;
}

// One decimal, as Python's f"{v:.1f}" writes it (exact ties go to the even digit), without a ".0".
// Both round the exact binary value, so they differ only on an exact tie, which at one decimal is a value
// ending in .25 or .75 (`v * 4` an odd integer; multiplying by 4 is exact). There Python goes to the even
// digit and toFixed goes up.
function f(v) {
  const quarters = v * 4;
  const s = Number.isInteger(quarters) && quarters % 2 !== 0 ? (roundHalfEven(v * 10) / 10).toFixed(1) : v.toFixed(1);
  return s.endsWith(".0") ? s.slice(0, -2) : s;
}

function clip(d) {
  const i = nid("c");
  defs.push(`<clipPath id="${i}"><path d="${d}"/></clipPath>`);
  return i;
}

function shape(d, stroke = 5.0, fill = PAPER) {
  out.push(`<path d="${d}" fill="${fill}" stroke="${INK}" stroke-width="${f(stroke)}" stroke-linejoin="round"/>`);
}

function ink(d) {
  out.push(`<path d="${d}" fill="${INK}"/>`);
}

function line(d, w = 2.0) {
  out.push(`<path d="${d}" fill="none" stroke="${INK}" stroke-width="${f(w)}" stroke-linecap="round" stroke-linejoin="round"/>`);
}

function poly(pts) {
  return "M" + pts.map(([x, y]) => `${f(x)} ${f(y)}`).join("L");
}

// Draw (d, width) items clipped to `inside`, merging equal widths into one path.
function grouped(inside, items) {
  const byW = new Map();
  for (const [d, w] of items) {
    if (w >= 0.35) {
      const key = roundHalfEven(w * 4) / 4;
      if (!byW.has(key)) byW.set(key, []);
      byW.get(key).push(d);
    }
  }
  if (byW.size === 0) return;
  const c = clip(inside);
  const body = [...byW.entries()]
    .sort((a, b) => a[0] - b[0])
    .map(([w, ds]) => `<path d="${ds.join("")}" fill="none" stroke="${INK}" stroke-width="${f(w)}" stroke-linecap="round"/>`)
    .join("");
  out.push(`<g clip-path="url(#${c})">${body}</g>`);
}

// Concentric lines round a highlight at (cx, cy): absent within r0, swelling to wMax at r1.
function swellRings(inside, cx, cy, r0, r1, gap, wMax, power = 1.4) {
  const items = [];
  let r = r0;
  while (r <= r1 + gap * 3) {
    const t = Math.min(1.0, (r - r0) / (r1 - r0));
    const w = wMax * t ** power;
    items.push([`M${f(cx - r)} ${f(cy)}a${f(r)} ${f(r)} 0 1 0 ${f(2 * r)} 0a${f(r)} ${f(r)} 0 1 0 ${f(-2 * r)} 0`, w]);
    r += gap;
  }
  grouped(inside, items);
}

// Straight lines at `angle`, `gap` apart; each line's width is wOf(x, y) at its middle.
function swellHatch(inside, angle, gap, wOf, box = [-20, -20, 532, 532]) {
  const [x0, y0, x1, y1] = box;
  const cx = (x0 + x1) / 2;
  const cy = (y0 + y1) / 2;
  const r = Math.hypot(x1 - x0, y1 - y0) / 2;
  const a = (angle * Math.PI) / 180;
  const dx = Math.cos(a);
  const dy = Math.sin(a);
  const nx = -dy;
  const ny = dx;
  const items = [];
  let k = -r;
  while (k <= r) {
    const px = cx + nx * k;
    const py = cy + ny * k;
    // Split each line into short pieces so the width can change along it.
    const steps = 10;
    for (let i = 0; i < steps; i++) {
      const s0 = -r + (2 * r * i) / steps;
      const s1 = -r + (2 * r * (i + 1)) / steps;
      const mx = px + (dx * (s0 + s1)) / 2;
      const my = py + (dy * (s0 + s1)) / 2;
      const w = wOf(mx, my);
      if (w >= 0.35) items.push([`M${f(px + dx * s0)} ${f(py + dy * s0)}L${f(px + dx * s1)} ${f(py + dy * s1)}`, w]);
    }
    k += gap;
  }
  grouped(inside, items);
}

// 0 at a, 1 at b, clamped.
function ramp(v, a, b) {
  if (b === a) return 0.0;
  return Math.max(0.0, Math.min(1.0, (v - a) / (b - a)));
}

function rivet(x, y, r = 6.5) {
  out.push(`<circle cx="${f(x)}" cy="${f(y)}" r="${f(r)}" fill="${PAPER}" stroke="${INK}" stroke-width="${f(Math.max(2.0, r * 0.42))}"/>`);
  out.push(`<circle cx="${f(x + r * 0.3)}" cy="${f(y + r * 0.3)}" r="${f(r * 0.42)}" fill="${INK}"/>`);
}

function bezier(p0, c1, c2, p3) {
  return (t) => {
    const u = 1 - t;
    return [
      u ** 3 * p0[0] + 3 * u * u * t * c1[0] + 3 * u * t * t * c2[0] + t ** 3 * p3[0],
      u ** 3 * p0[1] + 3 * u * u * t * c1[1] + 3 * u * t * t * c2[1] + t ** 3 * p3[1],
    ];
  };
}

// An ostrich plume along `spine`: a soft blade of barbs swept towards the tip, curling under.
function plume(spine, width, seed, droop = 1.0) {
  const at = bezier(...spine);
  const n = 60;
  const ts = Array.from({ length: n + 1 }, (_, i) => i / n);
  const pts = ts.map((t) => at(t));

  const normal = (i) => {
    const a = pts[Math.max(0, i - 1)];
    const b = pts[Math.min(n, i + 1)];
    const dx = b[0] - a[0];
    const dy = b[1] - a[1];
    const m = Math.hypot(dx, dy) || 1.0;
    return [-dy / m, dx / m];
  };

  const upper = [];
  const lower = [];
  ts.forEach((t, i) => {
    const [x, y] = pts[i];
    const [nx, ny] = normal(i);
    const w = width * Math.sin(Math.PI * Math.min(1.0, 0.08 + t * 1.02)) ** 0.55;
    // Barb tufts: the edge scallops where the barbs part.
    const scallop = 1 - 0.22 * Math.abs(Math.sin(t * 19 + seed));
    upper.push([x + nx * w * scallop, y + ny * w * scallop]);
    lower.push([x - nx * w * 0.9 * droop * (2 - scallop), y - ny * w * 0.9 * droop * (2 - scallop)]);
  });
  const outline = poly([...upper, ...[...lower].reverse()]) + "Z";
  shape(outline, 3.2);
  const items = [];
  for (let i = 2; i < n - 1; i++) {
    const [x, y] = pts[i];
    const j = Math.min(n, i + 3);
    for (const [edge, side] of [
      [upper, 1],
      [lower, -1],
    ]) {
      const [ex, ey] = edge[j];
      // Curve each barb: out from the spine, bending towards the tip.
      const mx = x + (ex - x) * 0.55;
      const my = y + (ey - y) * 0.55;
      items.push([`M${f(x)} ${f(y)}Q${f(mx)} ${f(my)} ${f(ex)} ${f(ey)}`, side > 0 ? 1.5 : 1.9]);
    }
  }
  grouped(outline, items);
  // The underside of the blade is in shadow: denser, heavier barbs.
  const under = poly([...pts, ...[...lower].reverse()]) + "Z";
  swellHatch(under, -35, 3.4, () => 1.1);
  line(poly(pts), 2.6);
}

// --- The figure, back to front ---------------------------------------------------------------

// Plume: three ostrich feathers from the crest socket, the first rising and curling back, the
// others falling behind the helm and off the tile.
const SOCKET = [352, 132];
plume([SOCKET, [370, 40], [470, 10], [498, 92]], 36, 0.0);
plume([SOCKET, [430, 70], [520, 110], [500, 230]], 34, 1.7);
plume([SOCKET, [420, 140], [480, 230], [452, 330]], 28, 3.1);

// Pauldron (the shoulder nearer us), running off the tile at the bottom right.
const PAULDRON = "M232 524C244 454 312 404 404 396C456 392 498 400 524 412L524 524Z";
shape(PAULDRON, 5.5);
swellRings(PAULDRON, 330, 430, 30, 220, 4.6, 2.3);
for (const d of [
  "M262 524C274 474 328 438 402 432C452 428 494 436 524 446",
  "M302 524C312 492 352 468 410 464C454 461 492 468 524 478",
  "M344 524C352 508 380 496 418 494C458 492 494 498 524 506",
]) {
  line(d, 4.2);
}
for (const [x, y] of [
  [298, 450],
  [356, 424],
  [424, 416],
  [484, 420],
]) {
  rivet(x, y, 6);
}

// Breastplate, bottom left, with its central ridge.
const BREAST = "M-12 524C24 474 104 444 190 440L248 524Z";
shape(BREAST, 5.5);
swellHatch(BREAST, 66, 3.8, (x, y) => 2.2 * ramp(x, 100, 240) ** 1.3 + 0.5 * ramp(y, 470, 524));
line("M146 524C156 492 172 466 190 444", 3.2);

// Gorget: the neck plates, overlapping downwards and turning away to the right.
const GORGET = [
  "M206 350C252 360 318 360 364 344L378 384C326 400 254 402 196 390Z",
  "M192 384C250 398 330 396 382 376L394 418C334 438 250 440 182 426Z",
  "M178 420C244 434 336 432 398 410L408 452C340 476 240 476 166 460Z",
];
for (const d of GORGET) {
  shape(d, 4.5);
  swellHatch(d, 82, 3.4, (x) => 2.4 * ramp(x, 250, 400) ** 1.4);
}
for (const [x, y] of [
  [214, 370],
  [204, 404],
  [194, 440],
]) {
  rivet(x, y, 4.5);
}

// Helmet skull: the dome behind the visor, lit from the upper left.
const SKULL = "M170 212C176 150 228 106 292 104C362 102 410 156 414 228C418 290 398 336 368 356L300 362L206 360Z";
shape(SKULL, 6);
swellRings(SKULL, 262, 168, 46, 230, 4.2, 2.6, 1.6);
// The comb along the crown, and the plume socket on it.
line("M200 174C226 132 262 114 300 112C338 110 366 122 386 146", 3.6);
line("M206 168C232 130 266 120 300 118", 1.6);
const SOCKET_TUBE = "M338 124L364 106L380 130L356 146Z";
shape(SOCKET_TUBE, 3.5);
swellHatch(SOCKET_TUBE, 30, 2.6, () => 1.3);
for (const [x, y] of [
  [338, 298],
  [378, 258],
  [384, 316],
]) {
  rivet(x, y, 5);
}

// Visor: the pointed snout, hinged at the temple.
const VISOR = "M172 204C150 222 116 254 88 296C116 322 156 348 206 366L304 352C312 318 310 262 300 230C262 210 214 200 172 204Z";
shape(VISOR, 6);
// Lit along the upper ridge; the snout's underside and the cheek turn into shadow.
swellRings(VISOR, 196, 214, 40, 170, 4.0, 2.4, 1.5);
swellHatch(VISOR, 18, 3.6, (x, y) => 1.6 * ramp(y, 300, 360) + 1.0 * ramp(x, 200, 300) * ramp(y, 290, 330));
// The ridge down the middle of the snout, and the seam of the lower plate.
line("M176 206C160 240 126 272 90 296", 3.0);
line("M100 302C150 300 220 304 302 296", 2.6);
// Eye slits: two openings either side of a bar.
ink("M128 264C178 252 238 244 296 242L298 254C238 256 182 264 134 278Z");
ink("M152 238C198 228 248 224 294 226L294 234C250 234 202 240 158 248Z");
// Breathing holes: three rows on the snout's lower plate.
for (const [y0, n, x0, dx] of [
  [310, 5, 168, 20],
  [326, 5, 182, 20],
  [342, 4, 206, 20],
]) {
  for (let k = 0; k < n; k++) {
    const x = x0 + k * dx;
    const y = y0 + k * 1.2;
    out.push(`<ellipse cx="${f(x)}" cy="${f(y)}" rx="4.6" ry="3.1" fill="${INK}" transform="rotate(10 ${f(x)} ${f(y)})"/>`);
  }
}
// The hinge.
rivet(300, 248, 10);

// --- Output ----------------------------------------------------------------------------------

const svg =
  '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 512 512">' +
  `<defs><clipPath id="t"><rect width="512" height="512" rx="112"/></clipPath>${defs.join("")}</defs>` +
  `<g clip-path="url(#t)"><rect width="512" height="512" fill="${FIELD}"/>${out.join("")}</g></svg>\n`;
process.stdout.write(svg);
