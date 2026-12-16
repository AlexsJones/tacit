// The turnable stone: one broken, three-sided block of dark rock carrying one program in three scripts.
import {
  WebGLRenderer, Scene, PerspectiveCamera, Group, Mesh, BufferGeometry, Float32BufferAttribute,
  ShaderMaterial, Vector3, Vector2, Color, LinearMipmapLinearFilter, LinearFilter,
  RepeatWrapping, Points, NormalBlending, SRGBColorSpace, DataTexture, RGBAFormat, ClampToEdgeWrapping,
} from 'three';
import { DECREE, drawGlyph } from './glyphs.js';

const TAU = Math.PI * 2;
const STEP = TAU / 3; // one face
const SCRIPTS = ['Glyphs', 'Tacit', 'English'];
// rock shape
const L = 1.8; // width of a flat face
const RR = 0.11; // rounding of the long edges
const FH = 3.3; // height the inscription is laid out on
const Y0 = -0.6; // foot, under the sand
const M = 0.06; // share of the ring coordinate given to each rounded edge
const APO = L / (2 * Math.sqrt(3)) + RR; // centre to face
// face textures: one face is TW x TH, three side by side in an atlas
const TW = 1024, TH = Math.round((TW * FH) / L / 16) * 16;
const AW = TW * 3;

const reduce = matchMedia('(prefers-reduced-motion: reduce)');
const css = (n) => getComputedStyle(document.documentElement).getPropertyValue(n).trim();

// ---------- layout of the inscription ----------

function bands() {
  // Register heights follow the Tacit line count, so all three scripts align band by band.
  const top = Math.round(TH * 0.165), bottom = Math.round(TH * 0.19), gap = 34;
  const w = DECREE.map((c) => Math.max(c.tacit.length, 2.6) + 1.1);
  const sum = w.reduce((a, b) => a + b, 0);
  const avail = TH - top - bottom - gap * (DECREE.length - 1);
  let y = top;
  return w.map((v) => {
    const h = (v / sum) * avail;
    const b = { y, h };
    y += h + gap;
    return b;
  });
}

function paintGlyphRows(ctx, B) {
  DECREE.forEach((c, i) => {
    const b = B[i];
    const n = c.glyphs.length;
    const perRow = n > 5 ? Math.ceil(n / 2) : n;
    const rows = Math.ceil(n / perRow);
    const s = Math.min(124, (b.h - 30) / rows - 22, 760 / perRow - 26);
    const gapX = s * 0.32;
    for (let r = 0; r < rows; r++) {
      const ids = c.glyphs.slice(r * perRow, r * perRow + perRow);
      const rowW = ids.length * s + (ids.length - 1) * gapX;
      let x = TW / 2 - rowW / 2;
      const y = b.y + b.h / 2 - (rows * s + (rows - 1) * 26) / 2 + r * (s + 26);
      for (const id of ids) {
        drawGlyph(ctx, id, x, y, s, 1.15);
        x += s + gapX;
      }
    }
  });
}

function paintTacit(ctx, B) {
  ctx.font = '500 34px JBMono, monospace';
  ctx.textBaseline = 'middle';
  ctx.textAlign = 'left';
  DECREE.forEach((c, i) => {
    const b = B[i];
    const lh = Math.min(56, b.h / c.tacit.length);
    const y0 = b.y + b.h / 2 - (lh * (c.tacit.length - 1)) / 2;
    c.tacit.forEach((l, j) => ctx.fillText(l, 92, y0 + j * lh));
  });
}

// English is laid out word by word, and each word remembers which glyph it came from.
let englishCache = null;
function englishLayout(B) {
  if (englishCache) return englishCache;
  const ctx = document.createElement('canvas').getContext('2d');
  const regs = [];
  let gi = 0;
  const total = DECREE.reduce((a, c) => a + c.seg.length, 0);
  DECREE.forEach((c, i) => {
    const b = B[i];
    let size = i === 0 ? 58 : 52;
    const weight = i === 0 ? 640 : 540;
    let lines;
    for (;;) {
      ctx.font = `${weight} ${size}px Fraunces, serif`;
      const space = ctx.measureText(' ').width;
      lines = [];
      let line = { words: [], w: 0 };
      c.seg.forEach(([, text], k) => {
        for (const t of text.split(' ')) {
          const w = ctx.measureText(t).width;
          const nw = line.words.length ? line.w + space + w : w;
          if (nw > 820 && line.words.length) {
            lines.push(line);
            line = { words: [], w: 0 };
          }
          line.words.push({ t, w, seg: gi + k, x: line.words.length ? line.w + space : 0 });
          line.w = line.words.length > 1 ? line.w + space + w : w;
        }
      });
      lines.push(line);
      if (lines.length * size * 1.24 < b.h - 6 || size < 30) break;
      size -= 2;
    }
    const lh = size * 1.24;
    const y0 = b.y + b.h / 2 - (lh * (lines.length - 1)) / 2;
    const boxes = [];
    lines.forEach((ln, j) => {
      const x0 = TW / 2 - ln.w / 2;
      for (const wd of ln.words) {
        wd.x += x0;
        wd.y = y0 + j * lh;
        const last = boxes[boxes.length - 1];
        if (last && last.seg === wd.seg && last.line === j) last.x1 = wd.x + wd.w;
        else boxes.push({ seg: wd.seg, line: j, x0: wd.x, x1: wd.x + wd.w, y: wd.y, h: lh });
      }
    });
    regs.push({ font: ctx.font, size, lines, boxes, glyphs: c.glyphs, first: gi });
    gi += c.seg.length;
  });
  englishCache = { regs, total };
  return englishCache;
}

function paintEnglish(ctx, B) {
  const { regs } = englishLayout(B);
  ctx.textBaseline = 'middle';
  ctx.textAlign = 'left';
  for (const r of regs) {
    ctx.font = r.font;
    for (const ln of r.lines) for (const w of ln.words) ctx.fillText(w.t, w.x, w.y);
  }
}

// On the English face each glyph sits where its own words will appear.
function paintEnglishGlyphs(ctx, B) {
  const { regs } = englishLayout(B);
  for (const r of regs) {
    const seen = new Set();
    for (const bx of r.boxes) {
      if (seen.has(bx.seg)) continue;
      seen.add(bx.seg);
      const s = Math.min(r.size * 1.12, (bx.x1 - bx.x0) * 0.95, 76);
      drawGlyph(ctx, r.glyphs[bx.seg - r.first], (bx.x0 + bx.x1) / 2 - s / 2, bx.y - s / 2, s, 1.2);
    }
  }
}

function paintRules(ctx, B) {
  ctx.lineWidth = 7;
  ctx.strokeRect(46, TH * 0.115, TW - 92, TH - TH * 0.115 - 46);
  ctx.lineWidth = 4;
  for (let i = 1; i < B.length; i++) {
    const y = B[i].y - 17;
    ctx.beginPath();
    ctx.moveTo(130, y);
    ctx.lineTo(TW - 130, y);
    ctx.stroke();
  }
}

function canvasOf(paint, B, rules = true) {
  const c = document.createElement('canvas');
  c.width = TW;
  c.height = TH;
  const x = c.getContext('2d', { willReadFrequently: true });
  x.fillStyle = '#000';
  x.fillRect(0, 0, TW, TH);
  x.fillStyle = x.strokeStyle = '#fff';
  if (rules) paintRules(x, B);
  if (paint) paint(x, B);
  return c;
}

// Order of translation (B) and position within a word or line (A), per face.
function orderCanvases(face, B) {
  const o = document.createElement('canvas'), l = document.createElement('canvas');
  o.width = l.width = TW;
  o.height = l.height = TH;
  const ox = o.getContext('2d', { willReadFrequently: true }), lx = l.getContext('2d', { willReadFrequently: true });
  ox.fillStyle = lx.fillStyle = '#000';
  ox.fillRect(0, 0, TW, TH);
  lx.fillRect(0, 0, TW, TH);
  const gray = (v) => `rgb(${Math.round(v * 255)},${Math.round(v * 255)},${Math.round(v * 255)})`;
  const n = B.length;
  B.forEach((b, k) => {
    ox.fillStyle = gray(k / (n - 1));
    ox.fillRect(0, b.y - 17, TW, b.h + 34);
  });
  if (face === 1) {
    const g = lx.createLinearGradient(0, 0, TW, 0);
    g.addColorStop(0, '#000');
    g.addColorStop(1, '#fff');
    lx.fillStyle = g;
    lx.fillRect(0, 0, TW, TH);
  }
  if (face === 2) {
    const { regs, total } = englishLayout(B);
    for (const r of regs)
      for (const bx of r.boxes) {
        const x0 = bx.x0 - 10, x1 = bx.x1 + 10;
        ox.fillStyle = gray(bx.seg / (total - 1));
        ox.fillRect(x0, bx.y - bx.h / 2, x1 - x0, bx.h);
        const g = lx.createLinearGradient(x0, 0, x1, 0);
        g.addColorStop(0, '#000');
        g.addColorStop(1, '#fff');
        lx.fillStyle = g;
        lx.fillRect(x0, bx.y - bx.h / 2, x1 - x0, bx.h);
      }
  }
  return [o, l];
}

function blurData(c, w, h) {
  // cheap blur: shrink to a quarter, then grow to the target size
  const s = document.createElement('canvas');
  s.width = TW / 4;
  s.height = TH / 4;
  const sx = s.getContext('2d');
  sx.imageSmoothingQuality = 'high';
  sx.drawImage(c, 0, 0, s.width, s.height);
  const t = document.createElement('canvas');
  t.width = w;
  t.height = h;
  const tx = t.getContext('2d', { willReadFrequently: true });
  tx.imageSmoothingQuality = 'high';
  tx.drawImage(s, 0, 0, w, h);
  return tx.getImageData(0, 0, w, h).data;
}

function texOf(data, w, h, mip = true) {
  const t = new DataTexture(data, w, h, RGBAFormat);
  t.wrapS = t.wrapT = ClampToEdgeWrapping;
  t.generateMipmaps = mip;
  t.minFilter = mip ? LinearMipmapLinearFilter : LinearFilter;
  t.magFilter = LinearFilter;
  t.needsUpdate = true;
  return t;
}

// R = glyphs, G = the face's own script, B = translation order, A = position within a word
function buildAtlas(B) {
  const glyphRows = canvasOf(paintGlyphRows, B);
  const faces = [
    [glyphRows, glyphRows],
    [glyphRows, canvasOf(paintTacit, B)],
    [canvasOf(paintEnglishGlyphs, B), canvasOf(paintEnglish, B)],
  ];
  const out = new Uint8Array(AW * TH * 4);
  const BW = AW / 2, BH = TH / 2, fw = TW / 2;
  const blur = new Uint8Array(BW * BH * 4);
  faces.forEach(([g, s], k) => {
    const gd = g.getContext('2d').getImageData(0, 0, TW, TH).data;
    const sd = s.getContext('2d').getImageData(0, 0, TW, TH).data;
    const [o, l] = orderCanvases(k, B);
    const od = o.getContext('2d').getImageData(0, 0, TW, TH).data;
    const ld = l.getContext('2d').getImageData(0, 0, TW, TH).data;
    for (let y = 0; y < TH; y++) {
      const dy = (TH - 1 - y) * AW * 4 + k * TW * 4, sy = y * TW * 4;
      for (let x = 0; x < TW; x++) {
        const i = sy + x * 4, q = dy + x * 4;
        out[q] = gd[i];
        out[q + 1] = sd[i];
        out[q + 2] = od[i];
        out[q + 3] = ld[i];
      }
    }
    const gb = blurData(g, fw, BH), sb = blurData(s, fw, BH);
    for (let y = 0; y < BH; y++) {
      const dy = (BH - 1 - y) * BW * 4 + k * fw * 4, sy = y * fw * 4;
      for (let x = 0; x < fw; x++) {
        const i = sy + x * 4, q = dy + x * 4;
        blur[q] = gb[i];
        blur[q + 1] = sb[i];
        blur[q + 3] = 255;
      }
    }
  });
  return { map: texOf(out, AW, TH), blur: texOf(blur, BW, BH) };
}

function noiseTexture(size = 256) {
  // tiling value noise, two octaves in R, a coarse one in G, speckle in B
  const d = new Uint8Array(size * size * 4);
  const grid = (n) => {
    const g = new Float32Array(n * n);
    for (let i = 0; i < g.length; i++) g[i] = rand();
    return (x, y) => {
      const x0 = Math.floor(x), y0 = Math.floor(y), fx = x - x0, fy = y - y0;
      const sx = fx * fx * (3 - 2 * fx), sy = fy * fy * (3 - 2 * fy);
      const at = (a, b) => g[(((b % n) + n) % n) * n + (((a % n) + n) % n)];
      const a = at(x0, y0) + (at(x0 + 1, y0) - at(x0, y0)) * sx;
      const b = at(x0, y0 + 1) + (at(x0 + 1, y0 + 1) - at(x0, y0 + 1)) * sx;
      return a + (b - a) * sy;
    };
  };
  const n1 = grid(16), n2 = grid(64), n3 = grid(8);
  for (let y = 0; y < size; y++)
    for (let x = 0; x < size; x++) {
      const u = x / size, v = y / size;
      const i = (y * size + x) * 4;
      d[i] = 255 * (n1(u * 16, v * 16) * 0.65 + n2(u * 64, v * 64) * 0.35);
      d[i + 1] = 255 * n3(u * 8, v * 8);
      d[i + 2] = rand() < 0.035 ? 255 : rand() * 90;
      d[i + 3] = 255;
    }
  const t = new DataTexture(d, size, size, RGBAFormat);
  t.wrapS = t.wrapT = RepeatWrapping;
  t.generateMipmaps = true;
  t.minFilter = LinearMipmapLinearFilter;
  t.magFilter = LinearFilter;
  t.needsUpdate = true;
  return t;
}

// a fixed seed, so the stone breaks the same way on every visit
let seed = 20261216;
function rand() {
  seed = (seed * 1664525 + 1013904223) >>> 0;
  return seed / 4294967296;
}

// ---------- the rock ----------

// periodic noise along the ring (period 3) and up the stone
const WAVES = Array.from({ length: 9 }, (_, i) => ({ k: [1, 2, 3, 4, 5, 7, 9, 12, 17][i], p: rand() * TAU, a: 1 / (1 + i * 0.7), q: rand() * TAU, f: 0.6 + rand() * 2.5 }));
function ring(s, lo = 0, hi = 9) {
  let v = 0, n = 0;
  for (let i = lo; i < hi; i++) {
    const w = WAVES[i];
    v += w.a * Math.sin((TAU * w.k * s) / 3 + w.p);
    n += w.a;
  }
  return v / n;
}
function bump(s, y) {
  let v = 0;
  for (let i = 0; i < 4; i++) {
    const w = WAVES[i];
    v += w.a * Math.sin((TAU * w.k * s) / 3 + w.p) * Math.sin(y * w.f * 0.6 + w.q);
  }
  return v / 2.5;
}
// hashed value noise, periodic in s
function hash(i, j) {
  let h = (i * 374761393 + j * 668265263) ^ 0x5bd1e995;
  h = Math.imul(h ^ (h >>> 13), 1274126177);
  return ((h ^ (h >>> 16)) >>> 0) / 4294967296;
}
function vnoise(s, y, cells) {
  const x = (s / 3) * cells, i0 = Math.floor(x), j0 = Math.floor(y), fx = x - i0, fy = y - j0;
  const ux = fx * fx * (3 - 2 * fx), uy = fy * fy * (3 - 2 * fy);
  const h = (i, j) => hash(((i % cells) + cells) % cells, j);
  const a = h(i0, j0) + (h(i0 + 1, j0) - h(i0, j0)) * ux;
  const b = h(i0, j0 + 1) + (h(i0 + 1, j0 + 1) - h(i0, j0 + 1)) * ux;
  return a + (b - a) * uy;
}

// height of the broken top along the ring
function topAt(s) {
  return FH - 0.11 - 0.075 * ring(s, 0, 5) - 0.03 * ring(s, 5, 9);
}

// one corner (between the English face and the glyph face) is broken off along a rough plane;
// walls and top are both clipped to it, so the fracture is one solid face
const CUT_D = [Math.sin(-Math.PI / 3), Math.cos(-Math.PI / 3)]; // towards that corner
const CUT_E = [CUT_D[1], -CUT_D[0]];
function noise2(x, z) {
  const i0 = Math.floor(x), j0 = Math.floor(z), fx = x - i0, fz = z - j0;
  const ux = fx * fx * (3 - 2 * fx), uz = fz * fz * (3 - 2 * fz);
  const h = (i, j) => hash(i + 1000, j + 2000);
  const a = h(i0, j0) + (h(i0 + 1, j0) - h(i0, j0)) * ux;
  const b = h(i0, j0 + 1) + (h(i0 + 1, j0 + 1) - h(i0, j0 + 1)) * ux;
  return a + (b - a) * uz;
}
function cutAt(x, z) {
  const d = x * CUT_D[0] + z * CUT_D[1], e = x * CUT_E[0] + z * CUT_E[1];
  const u = (d - 0.6) / 0.56; // 0 where the break starts, 1 at the old corner
  const rough = (noise2(x * 7, z * 7) - 0.5) * 0.05 + (noise2(x * 2.5 + 9, z * 2.5) - 0.5) * 0.06;
  return FH - 0.11 - 0.5 * u - 0.08 * e + rough;
}

// a point on the rounded-triangle cross-section; s runs 0..3 around it
function section(s) {
  const i = Math.min(2, Math.floor(s));
  const f = s - i;
  const R = L / Math.sqrt(3);
  const c = i * STEP;
  const vl = [Math.sin(c - Math.PI / 3) * R, Math.cos(c - Math.PI / 3) * R];
  const vr = [Math.sin(c + Math.PI / 3) * R, Math.cos(c + Math.PI / 3) * R];
  let x, z, a;
  if (f < M) {
    // second half of the rounded edge before this face
    a = c - (STEP / 2) * (1 - f / M);
    x = vl[0] + Math.sin(a) * RR;
    z = vl[1] + Math.cos(a) * RR;
  } else if (f > 1 - M) {
    a = c + (STEP / 2) * ((f - (1 - M)) / M);
    x = vr[0] + Math.sin(a) * RR;
    z = vr[1] + Math.cos(a) * RR;
  } else {
    const t = (f - M) / (1 - 2 * M);
    a = c;
    x = vl[0] + (vr[0] - vl[0]) * t + Math.sin(c) * RR;
    z = vl[1] + (vr[1] - vl[1]) * t + Math.cos(c) * RR;
  }
  return { x, z, nx: Math.sin(a), nz: Math.cos(a) };
}

function rockGeometry() {
  const NF = 84, NC = 14, NR = 110, K = 8;
  const cols = [];
  for (let i = 0; i < 3; i++) {
    for (let j = 0; j < NC / 2; j++) cols.push(i + (M * j) / (NC / 2));
    for (let j = 0; j < NF; j++) cols.push(i + M + ((1 - 2 * M) * j) / NF);
    for (let j = 0; j < NC / 2; j++) cols.push(i + 1 - M + (M * j) / (NC / 2));
  }
  cols.push(3);
  const NCOL = cols.length;
  const pos = [], sv = [], tan = [], idx = [];
  const cornerDist = (s) => Math.min(...[0, 1, 2, 3].map((k) => Math.abs(s - k)));
  const tops = [];
  cols.forEach((s0) => {
    const s = s0 % 3;
    const p = section(s);
    const H = Math.min(topAt(s), cutAt(p.x, p.z));
    let topPt = null;
    for (let r = 0; r <= NR; r++) {
      const y = Y0 + ((H - Y0) * r) / NR;
      let d = 0.028 * bump(s, y) + 0.006 * (vnoise(s, y * 2.5, 30) - 0.5);
      // chips along the rounded edges, deeper near the top
      const cd = cornerDist(s0);
      const edge = Math.max(0, 1 - cd / 0.1);
      d -= edge * 0.075 * Math.pow(Math.max(0, vnoise(s, y * 1.6, 36) - 0.45) * 1.8, 1.5);
      const nearTop = Math.max(0, 1 - (H - y) / 0.3);
      d -= nearTop * nearTop * 0.06 * Math.max(0, vnoise(s + 1.3, 0.5, 40) - 0.4) * 1.7;
      // the top edge is worn round
      const tr = Math.max(0, 1 - (H - y) / 0.06);
      d -= 0.035 * tr * tr;
      const yy = y - 0.012 * tr * tr;
      pos.push(p.x + p.nx * d, yy, p.z + p.nz * d);
      sv.push(s0, yy / FH);
      tan.push(p.nz, 0, -p.nx);
      if (r === NR) topPt = [p.x + p.nx * d, yy, p.z + p.nz * d];
    }
    tops.push({ p: topPt, s: s0, hu: topAt(s) });
  });
  for (let c = 0; c < NCOL - 1; c++)
    for (let r = 0; r < NR; r++) {
      const a = c * (NR + 1) + r, b = (c + 1) * (NR + 1) + r;
      idx.push(a, b, b + 1, a, b + 1, a + 1);
    }
  // the rough top surface, sloping in from the broken rim
  const base = pos.length / 3;
  const hc = tops.reduce((a, t) => a + t.hu, 0) / tops.length + 0.02;
  for (let k = 0; k <= K; k++) {
    const f = k / (K + 1);
    tops.forEach((t) => {
      const e = Math.pow(f, 0.85);
      const x = t.p[0] * (1 - e), z = t.p[2] * (1 - e);
      const rough = ((noise2(x * 5, z * 5) - 0.5) * 0.08 + (noise2(x * 13, z * 13) - 0.5) * 0.03) * Math.sin(f * Math.PI);
      const dip = k === 0 ? -0.012 : 0;
      // the top as if unbroken, then the fracture plane takes the corner off
      const y = k === 0 ? t.p[1] + dip : Math.min(t.hu + (hc - t.hu) * f + rough, cutAt(x, z));
      pos.push(x, y, z);
      sv.push(t.s, 5);
      tan.push(1, 0, 0);
    });
  }
  pos.push(0, hc, 0);
  sv.push(0, 5);
  tan.push(1, 0, 0);
  const centre = pos.length / 3 - 1;
  const capTris = [];
  for (let k = 0; k < K; k++)
    for (let c = 0; c < NCOL - 1; c++) {
      const a = base + k * NCOL + c, b = base + (k + 1) * NCOL + c;
      capTris.push(a, a + 1, b + 1, a, b + 1, b);
    }
  for (let c = 0; c < NCOL - 1; c++) capTris.push(base + K * NCOL + c, base + K * NCOL + c + 1, centre);
  // make sure the top faces up
  const P = (i) => new Vector3(pos[i * 3], pos[i * 3 + 1], pos[i * 3 + 2]);
  const t0 = capTris.slice(-3).map(P);
  const nrm = new Vector3().subVectors(t0[1], t0[0]).cross(new Vector3().subVectors(t0[2], t0[0]));
  if (nrm.y < 0) for (let i = 0; i < capTris.length; i += 3) [capTris[i + 1], capTris[i + 2]] = [capTris[i + 2], capTris[i + 1]];
  idx.push(...capTris);
  // and that the sides face out
  const w0 = [P(idx[0]), P(idx[1]), P(idx[2])];
  const wn = new Vector3().subVectors(w0[1], w0[0]).cross(new Vector3().subVectors(w0[2], w0[0]));
  const out = new Vector3(w0[0].x, 0, w0[0].z);
  if (wn.dot(out) < 0) {
    const sideCount = (NCOL - 1) * NR * 6;
    for (let i = 0; i < sideCount; i += 3) [idx[i + 1], idx[i + 2]] = [idx[i + 2], idx[i + 1]];
  }
  const g = new BufferGeometry();
  g.setAttribute('position', new Float32BufferAttribute(pos, 3));
  g.setAttribute('aSV', new Float32BufferAttribute(sv, 2));
  g.setAttribute('aT', new Float32BufferAttribute(tan, 3));
  g.setIndex(idx);
  g.computeVertexNormals();
  // weld normals across the seam where the ring closes
  const n = g.attributes.normal;
  for (let r = 0; r <= NR; r++) {
    const a = r, b = (NCOL - 1) * (NR + 1) + r;
    const v = new Vector3(n.getX(a) + n.getX(b), n.getY(a) + n.getY(b), n.getZ(a) + n.getZ(b)).normalize();
    n.setXYZ(a, v.x, v.y, v.z);
    n.setXYZ(b, v.x, v.y, v.z);
  }
  return g;
}

// ---------- shaders ----------

// the sand's height, shared by the ground and by the stone (so sand can lap against it)
const GROUND = /* glsl */ `
float gh(vec2 p){
  float r = length(p);
  float plateau = 0.47*(1.0 - smoothstep(0.85, 2.7, r));
  float tail = 0.16*exp(-((p.x-1.5)*(p.x-1.5)*0.45 + (p.y+0.7)*(p.y+0.7)*1.3));
  float n = (texture2D(uNoise, p*0.33 + 0.17).g - 0.5)*0.22;
  float rip = sin(p.x*5.0 + sin(p.y*1.7)*1.6)*0.02*smoothstep(1.2,2.4,r);
  return plateau + tail + n + rip;
}`;

const rockVert = /* glsl */ `
attribute vec2 aSV; attribute vec3 aT;
varying vec2 vSV; varying vec3 vN; varying vec3 vW; varying vec3 vT;
void main(){
  vSV = aSV;
  vN = normalize(mat3(modelMatrix) * normal);
  vT = normalize(mat3(modelMatrix) * aT);
  vec4 w = modelMatrix * vec4(position,1.0); vW = w.xyz;
  gl_Position = projectionMatrix * viewMatrix * w;
}`;

const rockFrag = /* glsl */ `
uniform sampler2D uMap; uniform sampler2D uBlur; uniform sampler2D uNoise;
uniform vec3 uReveal; uniform float uDust; uniform float uM;
uniform vec3 uLight; uniform vec3 uSand; uniform vec3 uAccent; uniform vec3 uGround;
varying vec2 vSV; varying vec3 vN; varying vec3 vW; varying vec3 vT;
${GROUND}
void main(){
  float s = vSV.x, v = vSV.y;
  if (vW.y < gh(vW.xz) - 0.04) discard; // nothing under the sand
  bool cap = v > 4.0;
  vec3 N = normalize(vN);
  vec3 T = normalize(vT - N*dot(vT,N));
  vec3 Bt = cross(N, T);
  // noise coordinates: around the ring on the sides, in world space on the broken top
  vec2 nc = cap ? vW.xz*0.55 + 0.37 : vec2(s, v);
  float nzA = texture2D(uNoise, nc*vec2(0.9, 1.6)).r;
  float nzF = texture2D(uNoise, nc*vec2(4.0, 7.0)).r;
  float nzG = texture2D(uNoise, nc*vec2(1.7, 2.3) + 0.3).g;
  // atlas coordinates, with derivatives taken before any branch
  float face = clamp(floor(s), 0.0, 2.0);
  float span = 3.0*(1.0-2.0*uM);
  float loc = (s - face - uM)/(1.0 - 2.0*uM);
  vec2 uv = vec2((face + clamp(loc,0.0,1.0))/3.0, clamp(v,0.0,1.0));
  vec2 dx = vec2(dFdx(s)/span, dFdx(v)), dy = vec2(dFdy(s)/span, dFdy(v));
  float inText = step(0.0, loc)*step(loc, 1.0)*step(0.0, v)*step(v, 1.0)*(cap ? 0.0 : 1.0);
  vec4 tx = textureGrad(uMap, uv, dx, dy)*inText;
  float rv = face < 0.5 ? uReveal.x : (face < 1.5 ? uReveal.y : uReveal.z);
  bool eng = face > 1.5;
  // the translation front: glyph by glyph on the English face, line by line on the Tacit face
  float thr = eng ? tx.b*0.86 + tx.a*0.09 + nzF*0.05 : tx.b*0.58 + tx.a*0.2 + nzA*0.22;
  float wid = eng ? 0.016 : 0.035;
  float r = rv*1.07;
  float m = smoothstep(thr - wid, thr + wid, r);
  float mask = mix(tx.r, tx.g, m);
  // depth from the blurred cut: walls lean toward or away from the light
  vec2 bo = vec2(1.6/${(AW / 2).toFixed(1)}, 1.6/${(TH / 2).toFixed(1)});
  vec2 b0 = textureGrad(uBlur, uv, dx, dy).rg*inText;
  vec2 br = textureGrad(uBlur, uv + vec2(bo.x,0.0), dx, dy).rg*inText;
  vec2 bu = textureGrad(uBlur, uv + vec2(0.0,bo.y), dx, dy).rg*inText;
  float bm = mix(b0.r, b0.g, m);
  vec2 g = 2.0*vec2(mix(br.r,br.g,m) - bm, mix(bu.r,bu.g,m) - bm);
  // surface: a little grain in the normal everywhere, and the cut walls
  vec2 gn = vec2(texture2D(uNoise, vec2(s*9.0, v*15.0)).r, texture2D(uNoise, vec2(s*9.0+0.5, v*15.0+0.5)).r) - 0.5;
  vec3 Np = normalize(N + 2.8*(g.x*T + g.y*Bt) + 0.07*(gn.x*T + gn.y*Bt));
  // colours
  vec3 rock = vec3(0.03,0.031,0.034)*(0.62+0.8*nzA) + vec3(0.012,0.009,0.007)*nzG;
  rock += vec3(0.11,0.095,0.085)*step(0.94, texture2D(uNoise, vec2(s*5.0, v*9.0)).b)*0.5;
  rock = mix(rock, vec3(0.055,0.053,0.05)*(0.8+0.4*nzF), smoothstep(0.62, 0.9, nzG)*0.55); // worn patches
  float dustAmt = smoothstep(0.3, 0.72, texture2D(uNoise, vec2(s*6.0+0.2, v*11.0)).g);
  vec3 floorCol = mix(vec3(0.085,0.08,0.074)*(0.8+0.4*nzF), uSand*(0.62+0.3*nzF), 0.35 + 0.55*dustAmt);
  float cut = smoothstep(0.3, 0.7, mask);
  vec3 alb = mix(rock, floorCol, cut);
  float polish = 1.0 - cut;
  if (cap) {
    // the broken top: paler, rough, with sand settled in its hollows
    float c1 = texture2D(uNoise, vW.xz*1.1 + vW.y*0.31).r;
    float c2 = texture2D(uNoise, vW.xz*4.3 + vW.y*0.7).r;
    alb = vec3(0.05,0.048,0.045)*(0.6+0.8*c2) + vec3(0.02,0.018,0.016)*c1;
    alb = mix(alb, uSand*(0.55+0.25*c2), smoothstep(0.55, 0.8, c1)*0.5*smoothstep(0.6, 0.95, N.y));
    polish = 0.0;
  }
  // lighting: one low sun, sky above, warm sand below
  vec3 Ld = normalize(uLight);
  vec3 V = normalize(cameraPosition - vW);
  float diff = max(dot(Np, Ld), 0.0);
  vec3 amb = mix(uGround*0.22, vec3(0.2,0.21,0.23), Np.y*0.5+0.5);
  float ao = 1.0 - 0.45*cut*(1.0 - bm);
  vec3 col = alb*(amb + vec3(1.35,1.25,1.1)*diff)*ao;
  vec3 Hh = normalize(Ld + V);
  col += vec3(1.0,0.93,0.8)*pow(max(dot(Np,Hh),0.0), 36.0)*(0.05 + 0.22*polish*nzA);
  col += vec3(0.9,0.75,0.5)*pow(max(dot(Np,Hh),0.0), 12.0)*length(g)*0.35; // cut edges catch the light
  // where glyph turns to word, a faint glow
  float front = 1.0 - smoothstep(0.0, wid*2.2, abs(r - thr));
  col += uAccent*front*smoothstep(0.2,0.6,max(tx.r,tx.g))*0.85*step(0.02, rv)*step(rv, 0.985);
  // sand lapping against the foot, unevenly
  float lap = 1.0 - smoothstep(0.0, 0.07 + 0.16*nzA, vW.y - gh(vW.xz));
  col = mix(col, uGround*(0.82+0.28*nzF)*(0.7+0.45*max(dot(N,Ld),0.0)), lap);
  // the dust of the dig, brushed away at the start
  float dust = 1.0 - smoothstep(uDust-0.05, uDust+0.05, nzA*0.62 + nzF*0.12 + clamp(v,0.0,1.2)*0.26);
  vec3 grit = uGround*(0.55 + 0.7*nzF)*(0.6+0.55*diff)*(1.0 - 0.35*cut);
  col = mix(col, grit, dust*0.96);
  gl_FragColor = vec4(col, 1.0);
  #include <colorspace_fragment>
}`;

const groundVert = /* glsl */ `
uniform sampler2D uNoise; varying vec2 vP; varying float vH;
${GROUND}
void main(){
  vec2 p = vec2(position.x, -position.y);
  float y = gh(p);
  vP = p; vH = y;
  gl_Position = projectionMatrix * modelViewMatrix * vec4(p.x, y, p.y, 1.0);
}`;

const groundFrag = /* glsl */ `
uniform sampler2D uNoise; uniform vec3 uSand; uniform vec3 uLight; uniform float uRot; uniform vec2 uRes;
varying vec2 vP; varying float vH;
float stoneD(vec2 p){
  float c = cos(uRot), s = sin(uRot);
  vec2 q = vec2(p.x*c - p.y*s, p.x*s + p.y*c);
  float d = -1e3;
  for (int i = 0; i < 3; i++){
    float a = float(i)*2.0943951;
    d = max(d, dot(q, vec2(sin(a), cos(a))));
  }
  return d - ${APO.toFixed(3)};
}
void main(){
  float r = length(vP);
  vec3 dx = dFdx(vec3(vP.x, vH, vP.y)), dy = dFdy(vec3(vP.x, vH, vP.y));
  vec3 N = normalize(cross(dx, dy)); if (N.y < 0.0) N = -N;
  vec3 Ld = normalize(uLight);
  float diff = max(dot(N, Ld), 0.0);
  float grain = texture2D(uNoise, vP*3.0).r - 0.5;
  vec3 col = uSand*(1.0 + 0.55*(diff - Ld.y) + grain*0.06);
  // contact shadow, and the stone's shadow cast away from the light
  float d0 = stoneD(vP);
  float sh = 1.0 - smoothstep(0.0, 0.35, d0);
  vec2 away = normalize(vec2(-Ld.x, -Ld.z));
  for (int k = 1; k <= 3; k++){
    float t = float(k)*0.45;
    sh = max(sh, (1.0 - smoothstep(0.0, 0.25 + t*0.25, stoneD(vP - away*t)))*(1.0 - t*0.22));
  }
  col *= 1.0 - 0.3*sh;
  float a = 1.0 - smoothstep(1.7, 3.3, r + texture2D(uNoise, vP*0.4).r*0.7);
  vec2 sc = gl_FragCoord.xy / uRes;
  a *= smoothstep(0.0, 0.1, min(min(sc.x, 1.0-sc.x), min(sc.y, 1.0-sc.y)));
  gl_FragColor = vec4(col, a);
  #include <colorspace_fragment>
}`;

const sandVert = /* glsl */ `
uniform float uTime; uniform float uWind; uniform float uScale; attribute float aSeed;
varying float vA; varying float vT;
void main(){
  vec3 p = position;
  float t = uTime*(0.25+aSeed*0.35) + uWind;
  p.x = mod(p.x + t*1.6 + 6.0, 12.0) - 6.0;
  p.y += sin(t*1.3 + aSeed*20.0)*0.08;
  p.z += cos(t*0.9 + aSeed*12.0)*0.12;
  vec4 mv = modelViewMatrix * vec4(p,1.0);
  gl_PointSize = uScale*(0.6+aSeed*1.1) / -mv.z;
  vT = fract(aSeed*7.13);
  vA = (0.35 + aSeed*0.5) * smoothstep(6.0, 4.0, abs(p.x));
  gl_Position = projectionMatrix * mv;
}`;

// grains shaken loose from the stone when it is turned quickly
const fallVert = /* glsl */ `
uniform float uTime; uniform float uShake; uniform float uSpin; uniform float uScale; attribute vec3 aR;
varying float vA; varying float vT;
void main(){
  float ph = fract(uTime*0.55 + aR.x);
  float ang = aR.y*6.2831853;
  vec3 o = vec3(sin(ang), 0.0, cos(ang));
  vec3 tg = vec3(o.z, 0.0, -o.x)*uSpin;
  vec3 p = o*(${(APO + 0.04).toFixed(3)} + 0.12*aR.z) + vec3(0.0, 0.9 + aR.z*2.1, 0.0);
  p += (tg*0.75 + o*0.35)*ph + vec3(0.0, -2.4*ph*ph, 0.0);
  vec4 mv = modelViewMatrix * vec4(p,1.0);
  gl_PointSize = uScale*(0.5+aR.z*0.9) / -mv.z;
  vT = aR.z;
  vA = uShake*(1.0-ph)*smoothstep(0.0, 0.08, ph)*0.85;
  gl_Position = projectionMatrix * mv;
}`;

const sandFrag = /* glsl */ `
uniform vec3 uSand; varying float vA; varying float vT;
void main(){
  vec2 c = gl_PointCoord - 0.5;
  float d = dot(c,c);
  if (d > 0.25) discard;
  gl_FragColor = vec4(uSand*mix(0.45, 1.15, vT), vA*(1.0-d*3.5));
  #include <colorspace_fragment>
}`;

// ---------- static fallback (no WebGL): the three faces, unfolded ----------

export function drawStatic(canvas) {
  const B = bands();
  const fw = 380, fh = Math.round((fw * TH) / TW), gap = 30, pad = 20;
  const W = fw * 3 + gap * 2 + pad * 2, H = fh + pad * 2;
  canvas.width = W;
  canvas.height = H;
  const x = canvas.getContext('2d');
  const sand = css('--sand-fill') || '#d9bd8c';
  const paints = [paintGlyphRows, paintTacit, paintEnglish];
  paints.forEach((p, k) => {
    const ox = pad + k * (fw + gap);
    x.fillStyle = '#1c1e20';
    x.beginPath();
    x.moveTo(ox, pad + fh);
    x.lineTo(ox + 2, pad + 18);
    x.lineTo(ox + fw * 0.3, pad + 6);
    x.lineTo(ox + fw * 0.55, pad + 16);
    x.lineTo(ox + fw * 0.8, pad + 2);
    x.lineTo(ox + fw - 2, pad + (k === 2 ? 52 : 10));
    x.lineTo(ox + fw, pad + fh);
    x.closePath();
    x.fill();
    for (let i = 0; i < 500; i++) {
      x.fillStyle = `rgba(255,240,220,${Math.random() * 0.06})`;
      x.fillRect(ox + Math.random() * fw, pad + 20 + Math.random() * (fh - 20), 2, 2);
    }
    const off = document.createElement('canvas');
    off.width = TW;
    off.height = TH;
    const o = off.getContext('2d');
    o.fillStyle = o.strokeStyle = '#000';
    o.save();
    o.translate(-3, -3);
    paintRules(o, B);
    p(o, B);
    o.restore();
    o.fillStyle = o.strokeStyle = sand;
    paintRules(o, B);
    p(o, B);
    x.drawImage(off, 0, TH * 0.09, TW, TH * 0.91, ox, pad + fh * 0.09, fw, fh * 0.91);
  });
}

// ---------- the scene ----------

export function startStone({ host, canvas, onFace, onReady }) {
  let renderer;
  try {
    renderer = new WebGLRenderer({ canvas, antialias: true, alpha: true, powerPreference: 'low-power' });
  } catch (e) {
    return null;
  }
  if (!renderer.getContext() || !renderer.capabilities.isWebGL2) {
    renderer.dispose();
    return null;
  }
  renderer.outputColorSpace = SRGBColorSpace;
  renderer.setClearColor(0x000000, 0);

  const scene = new Scene();
  const camera = new PerspectiveCamera(30, 1, 0.1, 50);
  const stone = new Group();
  scene.add(stone);

  const B = bands();
  const { map, blur } = buildAtlas(B);
  map.anisotropy = Math.min(4, renderer.capabilities.getMaxAnisotropy());
  const noise = noiseTexture();
  const light = new Vector3(-0.85, 0.62, 0.55);
  const sandCol = new Color(css('--sand-fill') || '#d9bd8c');
  const groundCol = new Color(css('--ground') || '#d6b682');
  const accent = new Color(css('--glow') || '#5fd3c4');

  const rockMat = new ShaderMaterial({
    vertexShader: rockVert,
    fragmentShader: rockFrag,
    uniforms: {
      uMap: { value: map }, uBlur: { value: blur }, uNoise: { value: noise },
      uReveal: { value: new Vector3(1, 0, 0) }, uDust: { value: 0 }, uM: { value: M },
      uLight: { value: light }, uSand: { value: sandCol }, uAccent: { value: accent }, uGround: { value: groundCol },
    },
  });
  stone.add(new Mesh(rockGeometry(), rockMat));

  const ground = new Mesh(denseDisc(4.8, 64, 140), new ShaderMaterial({
    vertexShader: groundVert, fragmentShader: groundFrag, transparent: true, depthWrite: true,
    uniforms: { uNoise: { value: noise }, uSand: { value: groundCol }, uLight: { value: light }, uRot: { value: 0 }, uRes: { value: new Vector2(1, 1) } },
  }));
  scene.add(ground);

  // drifting sand
  const small = Math.min(innerWidth, innerHeight) < 600;
  const COUNT = small ? 380 : 900;
  const pp = new Float32Array(COUNT * 3), ps = new Float32Array(COUNT);
  for (let i = 0; i < COUNT; i++) {
    pp[i * 3] = Math.random() * 12 - 6;
    pp[i * 3 + 1] = Math.pow(Math.random(), 2.2) * 3.4;
    pp[i * 3 + 2] = Math.random() * 4 - 1.2;
    ps[i] = Math.random();
  }
  const pg = new BufferGeometry();
  pg.setAttribute('position', new Float32BufferAttribute(pp, 3));
  pg.setAttribute('aSeed', new Float32BufferAttribute(ps, 1));
  const sandMat = new ShaderMaterial({
    vertexShader: sandVert, fragmentShader: sandFrag, transparent: true, depthWrite: false, blending: NormalBlending,
    uniforms: { uTime: { value: 0 }, uWind: { value: 0 }, uScale: { value: 30 }, uSand: { value: sandCol } },
  });
  scene.add(new Points(pg, sandMat));

  // grains that fall when the stone is spun
  const FALL = small ? 160 : 320;
  const fr = new Float32Array(FALL * 3);
  for (let i = 0; i < fr.length; i++) fr[i] = Math.random();
  const fg = new BufferGeometry();
  fg.setAttribute('position', new Float32BufferAttribute(new Float32Array(FALL * 3), 3));
  fg.setAttribute('aR', new Float32BufferAttribute(fr, 3));
  const fallMat = new ShaderMaterial({
    vertexShader: fallVert, fragmentShader: sandFrag, transparent: true, depthWrite: false,
    uniforms: { uTime: { value: 0 }, uShake: { value: 0 }, uSpin: { value: 1 }, uScale: { value: 30 }, uSand: { value: sandCol } },
  });
  const falling = new Points(fg, fallMat);
  falling.frustumCulled = false;
  falling.visible = false;
  stone.add(falling);

  // ----- state -----
  const REST = -0.74;
  let rot = reduce.matches ? REST : 0.55;
  let vel = 0, target = null, dragging = false, touched = false, lastX = 0, lastT = 0;
  let time = 0, wind = 0, shake = 0, dustT = reduce.matches ? 1 : 0, visible = true, running = false, lastFace = -1;
  const t0 = performance.now();

  function faceAt(r) {
    return ((Math.round(-r / STEP) % 3) + 3) % 3;
  }

  function resize() {
    if (!host.clientWidth) return;
    const w = host.clientWidth, h = host.clientHeight;
    const pr = Math.min(devicePixelRatio || 1, w > 900 ? 1.25 : 1.5);
    renderer.setPixelRatio(pr);
    renderer.setSize(w, h, false);
    ground.material.uniforms.uRes.value.set(w * pr, h * pr);
    camera.aspect = w / h;
    // keep the whole stone in frame at any aspect
    const fit = Math.max(1, 0.6 / camera.aspect);
    camera.position.set(0, 2.1, 8.3 * fit);
    camera.lookAt(0, 1.66, 0);
    camera.updateProjectionMatrix();
    sandMat.uniforms.uScale.value = 26 * pr * (h / 700);
    fallMat.uniforms.uScale.value = 44 * pr * (h / 700);
    kick();
  }

  function update(dt) {
    time += dt;
    if (!reduce.matches) dustT = Math.min(1, dustT + dt * 0.55);
    rockMat.uniforms.uDust.value = 0.78 - dustT * 1.05;

    if (!dragging) {
      if (target !== null) {
        const d = target - rot;
        if (reduce.matches) {
          rot = target;
          vel = 0;
        } else {
          vel = vel * 0.82 + d * 0.11 * 60 * dt * 0.9;
          rot += vel * dt * 6.5;
        }
        if (Math.abs(d) < 0.0008 && Math.abs(vel) < 0.002) {
          rot = target;
          target = null;
          vel = 0;
        }
      } else if (Math.abs(vel) > 0.002) {
        rot += vel * dt * 60;
        vel *= Math.pow(0.9, dt * 60);
        if (Math.abs(vel) < 0.01) target = Math.round(rot / STEP) * STEP;
      } else if (!touched && !reduce.matches) {
        // the stone settles out of its turn, then sways a little, inviting a hand
        const t = (performance.now() - t0) / 1000;
        const settle = Math.max(0, 1 - t / 2.4);
        const ease = settle * settle * (3 - 2 * settle);
        rot = REST + 1.29 * ease - (1 - Math.cos(t * 0.6)) * 0.11 * (1 - ease);
      }
    }
    stone.rotation.y = rot;
    ground.material.uniforms.uRot.value = rot;
    const rv = rockMat.uniforms.uReveal.value;
    rv.set(1, smooth(0.55, 0.985, Math.cos(STEP + rot)), smooth(0.55, 0.985, Math.cos(2 * STEP + rot)));
    // a quick turn shakes sand loose
    const spin = Math.abs(vel);
    if (!reduce.matches) shake = Math.max(shake * Math.pow(0.25, dt), Math.min(1, Math.max(0, spin - 0.03) * 9));
    fallMat.uniforms.uShake.value = shake;
    fallMat.uniforms.uTime.value = time;
    if (spin > 0.01) fallMat.uniforms.uSpin.value = Math.sign(vel);
    falling.visible = shake > 0.01;
    wind += dt * (reduce.matches ? 0 : 1) + spin * dt * 4;
    sandMat.uniforms.uTime.value = reduce.matches ? 0 : time;
    sandMat.uniforms.uWind.value = wind * 0.6;
    const f = faceAt(rot);
    if (f !== lastFace) {
      lastFace = f;
      onFace && onFace(f);
    }
  }

  let prev = 0;
  function frame(now) {
    if (!visible) {
      running = false;
      return;
    }
    const idle = !dragging && target === null && Math.abs(vel) < 0.002 && touched && shake < 0.01;
    if (idle && prev && now - prev < 30) {
      requestAnimationFrame(frame);
      return;
    }
    const dt = Math.min(0.05, prev ? (now - prev) / 1000 : 0.016);
    prev = now;
    update(dt);
    renderer.render(scene, camera);
    if (!reduce.matches || dragging || target !== null || Math.abs(vel) > 0.002) requestAnimationFrame(frame);
    else running = false;
  }
  function kick() {
    if (running || !visible) return;
    running = true;
    prev = 0;
    requestAnimationFrame(frame);
  }

  // ----- input -----
  host.addEventListener('pointerdown', (e) => {
    dragging = true;
    touched = true;
    target = null;
    lastX = e.clientX;
    lastT = performance.now();
    vel = 0;
    host.setPointerCapture(e.pointerId);
    host.classList.add('grabbing');
    kick();
  });
  host.addEventListener('pointermove', (e) => {
    if (!dragging) return;
    const now = performance.now();
    const dx = e.clientX - lastX;
    const k = 5.2 / Math.max(320, host.clientWidth);
    rot += dx * k;
    vel = vel * 0.6 + ((dx * k) / Math.max(1, now - lastT)) * 16.7 * 0.4;
    lastX = e.clientX;
    lastT = now;
  });
  const end = () => {
    if (!dragging) return;
    dragging = false;
    host.classList.remove('grabbing');
    if (Math.abs(vel) < 0.01) target = Math.round(rot / STEP) * STEP;
    kick();
  };
  host.addEventListener('pointerup', end);
  host.addEventListener('pointercancel', end);
  host.addEventListener('keydown', (e) => {
    if (e.key === 'ArrowRight' || e.key === 'ArrowLeft') {
      e.preventDefault();
      turn(e.key === 'ArrowRight' ? 1 : -1);
    }
    if (e.key === 'Home') {
      e.preventDefault();
      show(0);
    }
  });

  function turn(dir) {
    touched = true;
    const base = target !== null ? target : Math.round(rot / STEP) * STEP;
    target = base - dir * STEP;
    kick();
  }
  function show(face) {
    touched = true;
    const cur = target !== null ? target : Math.round(rot / STEP) * STEP;
    let d = (face - faceAt(cur) + 3) % 3;
    if (d === 2) d = -1;
    target = cur - d * STEP;
    kick();
  }

  // ----- pause when hidden or off screen -----
  const io = new IntersectionObserver((es) => {
    visible = es[0].isIntersecting && !document.hidden;
    if (visible) kick();
  });
  io.observe(host);
  document.addEventListener('visibilitychange', () => {
    visible = !document.hidden && host.getBoundingClientRect().bottom > 0;
    if (visible) kick();
  });
  const ro = new ResizeObserver(resize);
  ro.observe(host);
  reduce.addEventListener('change', kick);

  resize();
  onReady && onReady();
  return {
    turn, show, scripts: SCRIPTS,
    // for screenshots and tests: set an exact angle in degrees, optionally with spin
    set(deg, spin = 0) { touched = true; target = null; vel = 0; rot = (-deg * Math.PI) / 180; dustT = 1; shake = spin; kick(); },
    // for close-up checks: move the camera; call with no arguments to restore it
    view(p, look) { if (!p) { resize(); return; } camera.position.set(...p); camera.lookAt(...look); kick(); },
  };
}

function smooth(a, b, x) {
  const t = Math.min(1, Math.max(0, (x - a) / (b - a)));
  return t * t * (3 - 2 * t);
}

function denseDisc(radius, rings, segs) {
  const pos = [], idx = [];
  pos.push(0, 0, 0);
  for (let r = 1; r <= rings; r++) {
    const rr = radius * Math.pow(r / rings, 1.35);
    for (let s = 0; s < segs; s++) {
      const a = (s / segs) * TAU;
      pos.push(Math.cos(a) * rr, Math.sin(a) * rr, 0);
    }
  }
  for (let s = 0; s < segs; s++) idx.push(0, 1 + s, 1 + ((s + 1) % segs));
  for (let r = 1; r < rings; r++) {
    const a0 = 1 + (r - 1) * segs, b0 = 1 + r * segs;
    for (let s = 0; s < segs; s++) {
      const s1 = (s + 1) % segs;
      idx.push(a0 + s, b0 + s, b0 + s1, a0 + s, b0 + s1, a0 + s1);
    }
  }
  const g = new BufferGeometry();
  g.setAttribute('position', new Float32BufferAttribute(pos, 3));
  g.setIndex(idx);
  return g;
}
