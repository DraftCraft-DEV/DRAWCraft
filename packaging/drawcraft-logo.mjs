#!/usr/bin/env node
// Draw DRAWCraft's logo: the app icon beside the wordmark "DRAWCraft", DRAW in capitals.
//
// Original artwork for DRAWCraft by WithShalom Studios. Copyright (c) 2026 Design Engineering Ventures
// (transferred from WithShalom Studios on 29 December 2026). The logo is a DRAWCraft™ mark: this file and
// what it draws are under the brand terms in assets/app-icon/LICENSE.txt, not under the code licence. The wordmark is set in Source Sans 3 (the app's
// own interface face, SIL Open Font License 1.1, assets/fonts/OFL-SourceSans3.txt), Bold for DRAW and Regular
// for Craft, and converted to outlines, so the logo needs no font to show. The icon is
// assets/app-icon/vectorcraft.svg (packaging/knight-icon.mjs).
//
//     node packaging/drawcraft-logo.mjs
//
// writes docs/images/drawcraft-logo.svg (ink type, for light backgrounds) and drawcraft-logo-dark.svg (paper
// type, for dark ones). Node only, no packages: the TrueType outlines are read here and drawn as fontTools'
// SVGPathPen draws them, so the output matches the October 2026 drawcraft-logo.py.

import { readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = dirname(dirname(fileURLToPath(import.meta.url)));
const INK = "#0b0b0c";
const PAPER = "#efe9dc";

const ICON = 360; // the icon's side in the logo
const GAP = 48; // icon to wordmark
const CAP = 170; // cap height of the wordmark

// --- A minimal TrueType reader: the tables the wordmark needs -----------------------------------

function readFont(path) {
  const b = readFileSync(path);
  const tables = {};
  const numTables = b.readUInt16BE(4);
  for (let i = 0; i < numTables; i++) {
    const at = 12 + i * 16;
    tables[b.toString("latin1", at, at + 4)] = { offset: b.readUInt32BE(at + 8), length: b.readUInt32BE(at + 12) };
  }
  const need = (tag) => {
    const t = tables[tag];
    if (!t) throw new Error(`${path}: no ${tag} table`);
    return t.offset;
  };
  const head = need("head");
  const unitsPerEm = b.readUInt16BE(head + 18);
  const indexToLocFormat = b.readInt16BE(head + 50);
  const numGlyphs = b.readUInt16BE(need("maxp") + 4);
  const numberOfHMetrics = b.readUInt16BE(need("hhea") + 34);
  const hmtx = need("hmtx");
  const metrics = (g) => {
    const i = Math.min(g, numberOfHMetrics - 1);
    const advance = b.readUInt16BE(hmtx + i * 4);
    const lsb = g < numberOfHMetrics ? b.readInt16BE(hmtx + g * 4 + 2) : b.readInt16BE(hmtx + numberOfHMetrics * 4 + (g - numberOfHMetrics) * 2);
    return { advance, lsb };
  };
  const os2 = tables["OS/2"];
  const capHeight = os2 && b.readUInt16BE(os2.offset) >= 2 ? b.readInt16BE(os2.offset + 88) : 0;
  const loca = need("loca");
  const glyf = need("glyf");
  const glyphRange = (g) =>
    indexToLocFormat === 0
      ? [b.readUInt16BE(loca + g * 2) * 2, b.readUInt16BE(loca + g * 2 + 2) * 2]
      : [b.readUInt32BE(loca + g * 4), b.readUInt32BE(loca + g * 4 + 4)];
  if (tables.kern) throw new Error(`${path}: a legacy kern table; add pair kerning here as drawcraft-logo.py had it`);
  return { b, unitsPerEm, capHeight, numGlyphs, metrics, glyf, glyphRange, cmap: readCmap(b, need("cmap")) };
}

// The best Unicode cmap (as fontTools' getBestCmap: format 12 for (3,10), else format 4 for (3,1) or (0,*)).
function readCmap(b, cmap) {
  const n = b.readUInt16BE(cmap + 2);
  const subtables = [];
  for (let i = 0; i < n; i++) {
    const at = cmap + 4 + i * 8;
    subtables.push({ platform: b.readUInt16BE(at), encoding: b.readUInt16BE(at + 2), offset: cmap + b.readUInt32BE(at + 4) });
  }
  const pick =
    subtables.find((s) => s.platform === 3 && s.encoding === 10) ??
    subtables.find((s) => s.platform === 0 && s.encoding === 4) ??
    subtables.find((s) => s.platform === 3 && s.encoding === 1) ??
    subtables.find((s) => s.platform === 0);
  if (!pick) throw new Error("no Unicode cmap");
  const at = pick.offset;
  const format = b.readUInt16BE(at);
  if (format === 12) {
    const groups = b.readUInt32BE(at + 12);
    return (code) => {
      for (let i = 0; i < groups; i++) {
        const g = at + 16 + i * 12;
        const start = b.readUInt32BE(g);
        const end = b.readUInt32BE(g + 4);
        if (code >= start && code <= end) return b.readUInt32BE(g + 8) + code - start;
      }
      return undefined;
    };
  }
  if (format === 4) {
    const segX2 = b.readUInt16BE(at + 6);
    const ends = at + 14;
    const starts = ends + segX2 + 2;
    const deltas = starts + segX2;
    const ranges = deltas + segX2;
    return (code) => {
      for (let i = 0; i < segX2 / 2; i++) {
        const end = b.readUInt16BE(ends + i * 2);
        if (code > end) continue;
        const start = b.readUInt16BE(starts + i * 2);
        if (code < start) return undefined;
        const delta = b.readInt16BE(deltas + i * 2);
        const rangeOffset = b.readUInt16BE(ranges + i * 2);
        if (rangeOffset === 0) return (code + delta) & 0xffff;
        const g = b.readUInt16BE(ranges + i * 2 + rangeOffset + (code - start) * 2);
        return g === 0 ? 0 : (g + delta) & 0xffff;
      }
      return undefined;
    };
  }
  throw new Error(`cmap format ${format} is not read here`);
}

// A simple glyph's contours ({points: [[x, y, onCurve]...]}) and xMin, or a composite's components.
function readGlyph(font, g) {
  const { b } = font;
  const [s, e] = font.glyphRange(g);
  if (e <= s) return { contours: [], xMin: 0 };
  const at = font.glyf + s;
  const numberOfContours = b.readInt16BE(at);
  const xMin = b.readInt16BE(at + 2);
  if (numberOfContours < 0) return { components: readComponents(b, at + 10), xMin };
  const endPts = [];
  for (let i = 0; i < numberOfContours; i++) endPts.push(b.readUInt16BE(at + 10 + i * 2));
  const nPts = numberOfContours ? endPts[endPts.length - 1] + 1 : 0;
  let p = at + 10 + numberOfContours * 2;
  p += 2 + b.readUInt16BE(p); // instructions
  const flags = [];
  while (flags.length < nPts) {
    const flag = b[p++];
    flags.push(flag);
    if (flag & 8) {
      let repeat = b[p++];
      while (repeat-- > 0) flags.push(flag);
    }
  }
  const read = (short, same) => {
    const vals = [];
    let v = 0;
    for (const flag of flags) {
      if (flag & short) {
        const d = b[p++];
        v += flag & same ? d : -d;
      } else if (!(flag & same)) {
        v += b.readInt16BE(p);
        p += 2;
      }
      vals.push(v);
    }
    return vals;
  };
  const xs = read(2, 16);
  const ys = read(4, 32);
  const contours = [];
  let start = 0;
  for (const end of endPts) {
    const pts = [];
    for (let i = start; i <= end; i++) pts.push([xs[i], ys[i], (flags[i] & 1) === 1]);
    contours.push(pts);
    start = end + 1;
  }
  return { contours, xMin };
}

function readComponents(b, p) {
  const out = [];
  for (;;) {
    const flags = b.readUInt16BE(p);
    const glyph = b.readUInt16BE(p + 2);
    p += 4;
    let dx;
    let dy;
    if (flags & 1) {
      dx = b.readInt16BE(p);
      dy = b.readInt16BE(p + 2);
      p += 4;
    } else {
      dx = b.readInt8(p);
      dy = b.readInt8(p + 1);
      p += 2;
    }
    if (!(flags & 2)) throw new Error("components placed by point numbers are not read here");
    const f2 = (o) => b.readInt16BE(o) / 16384;
    let m = [1, 0, 0, 1];
    if (flags & 8) {
      const s = f2(p);
      m = [s, 0, 0, s];
      p += 2;
    } else if (flags & 0x40) {
      m = [f2(p), 0, 0, f2(p + 2)];
      p += 4;
    } else if (flags & 0x80) {
      m = [f2(p), f2(p + 2), f2(p + 4), f2(p + 6)];
      p += 8;
    }
    out.push({ glyph, m, dx, dy });
    if (!(flags & 0x20)) return out;
  }
}

// --- fontTools' SVGPathPen, behind a TransformPen ------------------------------------------------

// One decimal without trailing zeros, as the old script's ntos (f"{v:.1f}".rstrip("0").rstrip(".")).
// toFixed and Python both round the exact binary value; they differ only on an exact tie (.25, .75).
function ntos(v) {
  const q = v * 4;
  let s;
  if (Number.isInteger(q) && q % 2 !== 0) {
    const t = v * 10;
    const r = Math.round(t);
    s = ((Math.abs(t % 1) === 0.5 && r % 2 !== 0 ? r - 1 : r) / 10).toFixed(1);
  } else {
    s = v.toFixed(1);
  }
  return s.replace(/0+$/, "").replace(/\.$/, "");
}

class SvgPathPen {
  constructor() {
    this.commands = [];
    this.last = null;
    this.lastX = null;
    this.lastY = null;
  }
  moveTo([x, y]) {
    this.commands.push(`M${ntos(x)} ${ntos(y)}`);
    this.last = "M";
    this.lastX = x;
    this.lastY = y;
  }
  lineTo([x, y]) {
    let cmd;
    let pts;
    if (x === this.lastX && y === this.lastY) return;
    if (x === this.lastX) {
      cmd = "V";
      pts = ntos(y);
    } else if (y === this.lastY) {
      cmd = "H";
      pts = ntos(x);
    } else if (this.last === "M") {
      cmd = null;
      pts = ` ${ntos(x)} ${ntos(y)}`;
    } else {
      cmd = "L";
      pts = `${ntos(x)} ${ntos(y)}`;
    }
    if (cmd) this.last = cmd;
    this.commands.push((cmd ?? "") + pts);
    this.lastX = x;
    this.lastY = y;
  }
  qCurveToOne(p1, p2) {
    this.commands.push(`Q${ntos(p1[0])} ${ntos(p1[1])} ${ntos(p2[0])} ${ntos(p2[1])}`);
    this.last = "Q";
    this.lastX = p2[0];
    this.lastY = p2[1];
  }
  // BasePen.qCurveTo: the off-curve points with their implied on-curve midpoints, then the end.
  qCurveTo(...points) {
    if (points[points.length - 1] === null) throw new Error("a contour of off-curve points alone is not drawn here");
    const n = points.length - 1;
    for (let i = 0; i < n - 1; i++) {
      const [x, y] = points[i];
      const [nx, ny] = points[i + 1];
      this.qCurveToOne(points[i], [0.5 * (x + nx), 0.5 * (y + ny)]);
    }
    this.qCurveToOne(points[n - 1], points[n]);
  }
  closePath() {
    this.commands.push("Z");
    this.last = "Z";
    this.lastX = null;
    this.lastY = null;
  }
  get text() {
    return this.commands.join("");
  }
}

// Draw glyph `g` through the affine `t` = [xx, xy, yx, yy, dx, dy] (fontTools' Transform order) onto `pen`,
// as fontTools' glyf Glyph.draw orders a contour's points.
function drawGlyph(font, g, t, pen) {
  const glyph = readGlyph(font, g);
  const tp = ([x, y]) => [t[0] * x + t[2] * y + t[4], t[1] * x + t[3] * y + t[5]];
  if (glyph.components) {
    for (const c of glyph.components) {
      const [a, bb, cc, d] = c.m;
      // The component's transform, then the outer one.
      const inner = [a, bb, cc, d, c.dx, c.dy];
      const combined = [
        inner[0] * t[0] + inner[1] * t[2],
        inner[0] * t[1] + inner[1] * t[3],
        inner[2] * t[0] + inner[3] * t[2],
        inner[2] * t[1] + inner[3] * t[3],
        inner[4] * t[0] + inner[5] * t[2] + t[4],
        inner[4] * t[1] + inner[5] * t[3] + t[5],
      ];
      drawGlyph(font, c.glyph, combined, pen);
    }
    return;
  }
  const offset = font.metrics(g).lsb - glyph.xMin;
  for (const raw of glyph.contours) {
    let contour = raw.map(([x, y]) => [x + offset, y]);
    let on = raw.map(([, , o]) => o);
    if (!on.includes(true)) {
      pen.qCurveTo(...contour.map(tp), null);
      continue;
    }
    // Rotate so the contour ends in an on-curve point, which is the moveTo.
    const first = on.indexOf(true) + 1;
    contour = [...contour.slice(first), ...contour.slice(0, first)];
    on = [...on.slice(first), ...on.slice(0, first)];
    pen.moveTo(tp(contour[contour.length - 1]));
    while (contour.length) {
      const next = on.indexOf(true) + 1;
      if (next === 1) {
        // A final lineTo is implied by closePath.
        if (contour.length > 1) pen.lineTo(tp(contour[0]));
      } else {
        pen.qCurveTo(...contour.slice(0, next).map(tp));
      }
      contour = contour.slice(next);
      on = on.slice(next);
    }
    pen.closePath();
  }
}

// `text` in the font at `path` as one SVG path: [d, advance].
function word(path, text, x, baseline, capHeight) {
  const font = readFont(path);
  const cap = font.capHeight || font.unitsPerEm * 0.66;
  const k = capHeight / cap;
  const pen = new SvgPathPen();
  let cursor = 0.0;
  for (const ch of text) {
    const g = font.cmap(ch.codePointAt(0));
    if (g === undefined) continue;
    drawGlyph(font, g, [k, 0, 0, -k, x + cursor * k, baseline], pen);
    cursor += font.metrics(g).advance;
  }
  return [pen.text, cursor * k];
}

function logo(typeColour) {
  const icon = readFileSync(join(ROOT, "assets/app-icon/vectorcraft.svg"), "utf8");
  // The icon as a nested picture, its clip id made unique to the logo.
  const inner = icon
    .replaceAll('id="t"', 'id="icon-tile"')
    .replaceAll("url(#t)", "url(#icon-tile)")
    .replace('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 512 512">', `<svg x="0" y="0" width="${ICON}" height="${ICON}" viewBox="0 0 512 512">`);
  const baseline = ICON / 2 + CAP / 2;
  const x = ICON + GAP;
  const bold = join(ROOT, "assets/fonts/SourceSans3-Bold.ttf");
  const regular = join(ROOT, "assets/fonts/SourceSans3-Regular.ttf");
  const [dDraw, wDraw] = word(bold, "DRAW", x, baseline, CAP);
  const [dCraft, wCraft] = word(regular, "Craft", x + wDraw + CAP * 0.04, baseline, CAP);
  const width = Math.trunc(x + wDraw + CAP * 0.04 + wCraft + 8);
  return (
    `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${width} ${ICON}" width="${width}" height="${ICON}">` +
    `<title>DRAWCraft</title>${inner.trim()}` +
    `<path d="${dDraw}" fill="${typeColour}"/><path d="${dCraft}" fill="${typeColour}"/></svg>\n`
  );
}

const outDir = process.argv[2] ?? join(ROOT, "docs/images");
for (const [name, colour] of [
  ["drawcraft-logo.svg", INK],
  ["drawcraft-logo-dark.svg", PAPER],
]) {
  writeFileSync(join(outDir, name), logo(colour));
}
process.stdout.write(`logos written to ${outDir}\n`);
