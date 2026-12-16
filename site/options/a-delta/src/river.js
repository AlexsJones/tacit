// Delta: one river system, grown while you watch.
//
// The rule is a cellular braided-river model in the spirit of Murray and Paola (1994).
// The page is a grid of land cells with a height. Water enters at one source at the top.
// Row by row, each wet cell sends its water to the five cells below it, in proportion to
// how steeply each one falls away (raised to a power that differs per reach: high in the
// source reach so the stream stays single, low in the braided reach and the delta so it
// splits). The water carries silt: where it is fast it cuts the bed and its banks, where
// it slows it drops what it carries, and the bars it builds turn the next water aside.
// That is all. Channels open, silt up and switch on their own. In the delta, small
// channels lose water to the flats and dry up; their beds stay as scars that slowly heal.
//
// The words are part of the terrain: every .bank is measured and raised, and a cell is only
// "feasible" for water if some path from it reaches the sea without crossing a bank. So the
// river runs beside and between the words and never under them.
(() => {
'use strict';
const canvas = document.getElementById('land');
const ctx = canvas && canvas.getContext('2d', { alpha: false });
if (!ctx) return;
const doc = document.documentElement;
const mqReduce = matchMedia('(prefers-reduced-motion: reduce)');
let reduced = mqReduce.matches;
const seed = (Math.random() * 4294967296) >>> 0;

// ---------- noise ----------
function hash2(x, y) {
  let h = (Math.imul(x, 374761393) + Math.imul(y, 668265263) + Math.imul(seed, 2246822519)) | 0;
  h = Math.imul(h ^ (h >>> 13), 1274126177);
  h ^= h >>> 16;
  return (h >>> 0) / 4294967296;
}
function vnoise(x, y) {
  const xi = Math.floor(x), yi = Math.floor(y), fx = x - xi, fy = y - yi;
  const u = fx * fx * (3 - 2 * fx), v = fy * fy * (3 - 2 * fy);
  const a = hash2(xi, yi), b = hash2(xi + 1, yi), c = hash2(xi, yi + 1), d = hash2(xi + 1, yi + 1);
  return a + (b - a) * u + (c - a) * v + (a - b - c + d) * u * v;
}
function fbm(x, y, oct) {
  let s = 0, a = 0.5, f = 1, n = 0;
  for (let i = 0; i < oct; i++) { s += a * vnoise(x * f + i * 17.3, y * f - i * 9.1); n += a; a *= 0.5; f *= 2.03; }
  return s / n;
}
const GRAIN = new Uint8Array(65536);
for (let i = 0; i < 65536; i++) {
  const x = i & 255, y = i >> 8;
  GRAIN[i] = 128 + ((vnoise(x * 0.7, y * 0.7) - 0.5) * 120 + (hash2(x + 999, y) - 0.5) * 90) | 0;
}
// two periodic detail tiles, sampled per pixel: land patches, thermokarst ponds, silt in the water
function tile(period, oct, off) {
  const t = new Float32Array(65536);
  let mn = 1e9, mx = -1e9;
  for (let y = 0; y < 256; y++) for (let x = 0; x < 256; x++) {
    let s = 0, a = 0.5, n = 0, p = period;
    for (let o = 0; o < oct; o++) {
      const fx = (x / 256) * p, fy = (y / 256) * p;
      const xi = Math.floor(fx), yi = Math.floor(fy), ux = fx - xi, uy = fy - yi;
      const u = ux * ux * (3 - 2 * ux), v = uy * uy * (3 - 2 * uy);
      const w = (q) => ((q % p) + p) % p;
      const A = hash2(w(xi) + off, w(yi) - off), B = hash2(w(xi + 1) + off, w(yi) - off), C = hash2(w(xi) + off, w(yi + 1) - off), D = hash2(w(xi + 1) + off, w(yi + 1) - off);
      s += a * (A + (B - A) * u + (C - A) * v + (A - B - C + D) * u * v); n += a; a *= 0.5; p *= 2;
    }
    s /= n; t[y * 256 + x] = s; if (s < mn) mn = s; if (s > mx) mx = s;
  }
  for (let i = 0; i < 65536; i++) t[i] = (t[i] - mn) / (mx - mn);
  return t;
}
const TA = tile(6, 5, 101), TB = tile(16, 3, 707);
const clamp = (v, a, b) => (v < a ? a : v > b ? b : v);
const smooth = (t) => (t <= 0 ? 0 : t >= 1 ? 1 : t * t * (3 - 2 * t));

// ---------- palette (from satellite pictures of deltas) ----------
const P = {
  peat: [20, 33, 27], tidal: [36, 64, 50], olive: [62, 70, 38], iron: [112, 56, 26], umber: [52, 40, 30],
  violet: [58, 50, 82], riparian: [52, 92, 64], scar: [96, 112, 84], bar: [196, 176, 128], salt: [236, 230, 216],
  shallow: [78, 128, 126], deep: [16, 60, 76], siltW: [158, 108, 62], pond: [12, 34, 46],
  seaDeep: [10, 44, 60], seaShelf: [26, 88, 98], plume: [120, 160, 140], plumeSilt: [170, 140, 92],
};

// ---------- per-reach behaviour ----------
// n: flow exponent (high = single channel, low = braided); slope: regional fall; rough: terrain noise;
// loss: water lost to the flats per row (only in the delta); wid: how much the water is drawn wider.
const REACH = {
  source: { br: 0.0025, n: 2.2, slope: 1.0, rough: 1.0, loss: 0, wid: 0.9, pond: 0.25, cap: 1 },
  program: { br: 0.003, n: 2.0, slope: 0.9, rough: 1.0, loss: 0, wid: 1.0, pond: 0.25, cap: 0.6 },
  ciel: { br: 0.004, n: 1.8, slope: 0.9, rough: 1.0, loss: 0, wid: 1.0, pond: 0.3, cap: 0.5 },
  braid: { br: 0.026, n: 1.6, slope: 0.7, rough: 1.1, loss: 0, wid: 1.0, pond: 0.45, cap: 0.25 },
  survey: { br: 0.004, n: 1.8, slope: 0.9, rough: 1.0, loss: 0, wid: 1.0, pond: 0.3, cap: 0.5 },
  unsurveyed: { br: 0.008, n: 1.7, slope: 0.8, rough: 1.0, loss: 0, wid: 1.0, pond: 0.4, cap: 0.4 },
  delta: { br: 0.04, n: 1.5, slope: 0.6, rough: 1.15, loss: 1, wid: 1.0, pond: 0.8, cap: 0.35 },
  sea: { br: 0.0, n: 1.5, slope: 0.6, rough: 1.15, loss: 1, wid: 1.0, pond: 0.8, cap: 0.35 },
};

// ---------- rule constants ----------
const WEXP = 0.4, WK = 1.3;           // drawn depth = WK * Q^WEXP
const T0 = 0.36, T1 = 0.44;           // water edge
const KC = 0.9, KE = 0.05, KD = 0.08, EMAX = 0.0016, SMIN = 0.0004;
const KB = 0.0007, BANKQ = 0.05;      // bank cutting
const INC = 0.06, AGG = 0.045;         // how far the bed may move from the original land
const RELAX = 0.00015;                // land slowly heals towards what it was
const MEMD = 0.99993;                 // scars fade
let memScale = 1;
const KW = [0.55, 1, 1, 1, 0.55];

// ---------- world ----------
let vw, vh, docH, cs, r, W, H, N, PW, PH, dpr;
let HX, CAP, h, h0, Q, Sd, Dep, Mem, Calm, hard, feas, M1, M2;
let LR, LG, LB, WR, WG, WB, WV, WV0, GK, PK, CW;
let rowN, rowLoss, rowWid, rowKind, slopeCell;
let QN, SN, PX0, PXF;
let seaRow, seaLevel, src, front = 0, revealDone = false;
let cache, cctx, img, thumb, tctx, thumbAt = -1e9;
let dirty, renderCursor = 0, bgCursor = 0;
let growPasses = 0, growRow = 0;
let built = false;
const rains = [], ripples = [];
let trace = null, traceT = -1, traceStarted = false;
let indexEl, swarmEl;
let level = 0, ema = 16.7, slowFor = 0;
const stats = { frames: 0, t0: 0, dts: [] };

function build() {
  vw = doc.clientWidth; vh = innerHeight; docH = Math.max(doc.scrollHeight, vh);
  dpr = Math.min(devicePixelRatio || 1, 2);
  const phone = vw < 760;
  cs = phone ? 6 : 8;
  r = phone ? 1.5 : 1.5;
  W = Math.ceil(vw / cs) + 1; H = Math.ceil(docH / cs) + 2; N = W * H;
  PW = Math.ceil(vw / r); PH = Math.ceil(docH / r);
  const F = () => new Float32Array(N);
  HX = F(); CAP = new Float32Array(H); h = F(); h0 = F(); Q = F(); Sd = F(); Dep = F(); Mem = F(); Calm = F(); M1 = F(); M2 = F();
  LR = F(); LG = F(); LB = F(); WR = F(); WG = F(); WB = F(); WV = F(); WV0 = F(); GK = F(); PK = F(); CW = F();
  hard = new Uint8Array(N); feas = new Uint8Array(N); dirty = new Uint8Array(H).fill(1);
  rowN = new Float32Array(H); rowLoss = new Float32Array(H); rowWid = new Float32Array(H); rowKind = new Uint8Array(H);
  slopeCell = new Float32Array(H);
  QN = new Float32Array(W + 4); SN = new Float32Array(W + 4);
  PX0 = new Int32Array(PW); PXF = new Float32Array(PW);
  for (let px = 0; px < PW; px++) {
    let wx = ((px + 0.5) * r) / cs - 0.5; if (wx < 0) wx = 0;
    let x0 = wx | 0; if (x0 > W - 2) x0 = W - 2;
    PX0[px] = x0; PXF[px] = Math.min(1, wx - x0);
  }

  // reaches, row by row, blended over ~40 rows
  const sy = scrollY;
  const reaches = [...document.querySelectorAll('[data-reach]')].map((el) => {
    const b = el.getBoundingClientRect();
    return { top: (b.top + sy) / cs, kind: el.dataset.reach };
  });
  const kinds = Object.keys(REACH);
  const raw = { n: new Float32Array(H), slope: new Float32Array(H), loss: new Float32Array(H), wid: new Float32Array(H), rough: new Float32Array(H), pond: new Float32Array(H), cap: new Float32Array(H), br: new Float32Array(H) };
  for (let y = 0; y < H; y++) {
    let k = reaches[0].kind;
    for (const rc of reaches) if (y >= rc.top) k = rc.kind;
    const p = REACH[k];
    raw.n[y] = p.n; raw.slope[y] = p.slope; raw.loss[y] = p.loss; raw.wid[y] = p.wid; raw.rough[y] = p.rough; raw.pond[y] = p.pond; raw.cap[y] = p.cap; raw.br[y] = p.br;
    rowKind[y] = kinds.indexOf(k);
  }
  const blur = (a, rad) => {
    const o = new Float32Array(H);
    for (let y = 0; y < H; y++) { let s = 0, c = 0; for (let j = -rad; j <= rad; j++) { const t = y + j; if (t >= 0 && t < H) { s += a[t]; c++; } } o[y] = s / c; }
    return o;
  };
  const R = 40;
  rowN = blur(raw.n, R); rowLoss = blur(raw.loss, R); rowWid = blur(raw.wid, R);
  const rough = blur(raw.rough, R), slope = blur(raw.slope, R), pondR = blur(raw.pond, R);
  CAP = blur(raw.cap, R);
  const BR = blur(raw.br, 20);

  // banks become land: distance from every cell to the nearest word
  const dist = new Float32Array(N).fill(1e9);
  for (const el of document.querySelectorAll('.bank')) {
    const b = el.getBoundingClientRect();
    if (!b.width || !b.height) continue;
    const x0 = Math.max(0, Math.floor(b.left / cs)), x1 = Math.min(W - 1, Math.ceil(b.right / cs));
    const y0 = Math.max(0, Math.floor((b.top + sy) / cs)), y1 = Math.min(H - 1, Math.ceil((b.bottom + sy) / cs));
    for (let y = y0; y <= y1; y++) for (let x = x0; x <= x1; x++) dist[y * W + x] = 0;
  }
  // two-pass chamfer distance (in cells)
  const D1 = 1, D2 = 1.4142;
  for (let y = 0; y < H; y++) for (let x = 0; x < W; x++) {
    const i = y * W + x; let d = dist[i];
    if (x > 0) d = Math.min(d, dist[i - 1] + D1);
    if (y > 0) { d = Math.min(d, dist[i - W] + D1); if (x > 0) d = Math.min(d, dist[i - W - 1] + D2); if (x < W - 1) d = Math.min(d, dist[i - W + 1] + D2); }
    dist[i] = d;
  }
  for (let y = H - 1; y >= 0; y--) for (let x = W - 1; x >= 0; x--) {
    const i = y * W + x; let d = dist[i];
    if (x < W - 1) d = Math.min(d, dist[i + 1] + D1);
    if (y < H - 1) { d = Math.min(d, dist[i + W] + D1); if (x < W - 1) d = Math.min(d, dist[i + W + 1] + D2); if (x > 0) d = Math.min(d, dist[i + W - 1] + D2); }
    dist[i] = d;
  }

  const seaEl = document.getElementById('sea');
  seaRow = seaEl ? Math.floor((seaEl.getBoundingClientRect().top + sy) / cs) : H - 40;
  const padPx = 16, calmPx = 54, repelPx = 120;
  // base fall per row
  let base = 0;
  const unit = 0.0015 * cs; // height per row of regional fall
  for (let y = 0; y < H; y++) {
    base -= unit * slope[y];
    slopeCell[y] = unit * slope[y];
    if (y === seaRow) seaLevel = base + 0.02;
    for (let x = 0; x < W; x++) {
      const i = y * W + x, px = x * cs, py = y * cs;
      // the land is grained along the fall, like a flood plain: long bars and grooves
      const n1 = fbm(px / 300, py / 820, 5), n2 = fbm(px / 64 + 40, py / 230, 3);
      M1[i] = fbm(px / 700 + 11, py / 700, 4);
      M2[i] = fbm(px / 260 - 5, py / 260 + 3, 4);
      const dpx = dist[i] * cs;
      const wob = (n2 - 0.5) * 22;
      const rep = Math.max(0, 1 - (dpx + wob) / repelPx);
      const edge = Math.max(0, 1 - Math.min(px, vw - px) / 90);
      let hh = base + rough[y] * (0.15 * (n1 - 0.5) + 0.07 * (n2 - 0.5));
      let hx = 0.3 * rep * rep + 0.4 * edge * edge;
      if (y > seaRow - 70) {
        // the coast: ragged, with islands where the words are
        const t = clamp((y - seaRow + 70) / 50, 0, 1);
        hh += t * 0.32 * (fbm(px / 210, py / 160 + 9, 5) - 0.5);
        hx += t * 0.25 * Math.max(0, 1 - (dpx + wob * 3) / 170);
      }
      if (y > seaRow) hh -= (y - seaRow) * 0.0016 * cs;
      HX[i] = hx; hh += hx;
      h0[i] = hh; h[i] = hh;
      hard[i] = dpx <= padPx || (!phone && Math.min(px, vw - px) < 64 && y < seaRow - 20) ? 1 : 0;
      Calm[i] = 1 - smooth((dpx + wob * 0.8 - padPx) / calmPx);
      GK[i] = 0.09 * (1 - Calm[i] * 0.6);
      CW[i] = Calm[i] * 0.55;
      PK[i] = pondR[y] * (1 - smooth(Calm[i] * 1.6 + 0.0)) * (y > seaRow - 4 ? 0 : 1);
    }
  }
  if (seaLevel === undefined) seaLevel = -1e9;
  // feasibility: a cell may hold water only if water can get from it to the sea
  for (let x = 1; x < W - 1; x++) feas[(H - 1) * W + x] = hard[(H - 1) * W + x] ? 0 : 1;
  for (let y = H - 2; y >= 0; y--) {
    const row = y * W, nrow = row + W;
    for (let x = 1; x < W - 1; x++) {
      if (hard[row + x]) continue;
      let ok = 0;
      for (let k = -2; k <= 2 && !ok; k++) { const j = x + k; if (j > 0 && j < W - 1 && feas[nrow + j]) ok = 1; }
      feas[row + x] = ok;
    }
  }
  // the source: a spring high on the right, at the top of the page
  const sx0 = Math.round((phone ? vw - 38 : vw * 0.74) / cs);
  let sx = sx0;
  for (let d = 0; d < W; d++) { if (feas[2 * W + sx0 + d]) { sx = sx0 + d; break; } if (feas[2 * W + sx0 - d]) { sx = sx0 - d; break; } }
  src = { x: sx, y: 2, q: 1 };

  // the cache: the whole page, drawn once and then kept up to date where it changes
  cache = document.createElement('canvas'); cache.width = PW; cache.height = PH;
  cctx = cache.getContext('2d');
  img = cctx.createImageData(PW, PH);
  thumb = document.createElement('canvas');
  thumb.width = Math.max(8, Math.round(PW / 8)); thumb.height = Math.max(8, Math.round(PH / 8));
  tctx = thumb.getContext('2d');
  thumbAt = -1e9;
  indexEl = document.querySelector('#index .strip');
  swarmEl = document.getElementById('swarm');
  canvas.width = Math.round(vw * dpr); canvas.height = Math.round(vh * dpr);
  trace = null; traceT = -1; traceStarted = false;
  renderCursor = 0; bgCursor = 0;
  built = true;

  // Courses. A branching rule lays the first channels into the land: from the source a tip walks
  // downhill, steering round the words, and now and then it splits. A tip that runs into another
  // channel joins it; in the delta, where the land is crowded, it simply ends. The water is then
  // routed over this land by the rule below, which is free to leave these courses, cut new ones
  // and silt old ones up. Two other runs of the same rule, with other dice, give the old courses
  // that survive only as scars.
  // the cheapest way to the sea from every cell: feasible, away from the words and the page edges
  const COST = new Float32Array(N).fill(1e9);
  const edgeMin = phone ? 2 : Math.round(76 / cs);
  for (let x = 1; x < W - 1; x++) if (feas[(H - 1) * W + x]) COST[(H - 1) * W + x] = 0;
  for (let y = H - 2; y >= 0; y--) {
    const row = y * W, nrow = row + W;
    for (let x = 1; x < W - 1; x++) {
      const i = row + x;
      if (!feas[i]) continue;
      let m = 1e9;
      for (let k = -2; k <= 2; k++) { const v = COST[nrow + x + k] + Math.abs(k) * 0.3; if (v < m) m = v; }
      const ed = Math.min(x, W - 1 - x) - edgeMin;
      const cl = Math.min(dist[i], ed < 0 ? 0 : ed + 1.5);
      // low ground is cheap: the courses wander along the hollows of the land
      const low = fbm(x * cs / 210 + 3.3, y * cs / 330 - 7.1, 3);
      COST[i] = m + 1 + 2.4 * low + (cl >= 6 ? 0 : (6 - cl) * 0.6) + (ed < 0 ? 14 : 0);
    }
  }
  const grow = (salt, target, depthK) => {
    let a0 = (seed ^ Math.imul(salt + 1, 0x9e3779b1)) >>> 0;
    const rnd = () => { a0 = (a0 + 0x6d2b79f5) | 0; let t = Math.imul(a0 ^ (a0 >>> 15), 1 | a0); t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t; return ((t ^ (t >>> 14)) >>> 0) / 4294967296; };
    const occ = new Int32Array(N).fill(-1);
    const tips = [{ x: src.x, y: src.y, a: 0, w: 1, id: 0, age: 0, bed: target[src.y * W + src.x] }];
    let ids = 1, guard = 0;
    while (tips.length && guard++ < 400) {
      const t = tips.pop();
      for (let y = t.y + 1; y < Math.min(H - 1, seaRow + 14); y++) {
        t.age++;
        // steer down the cheapest way to the sea, smoothly, with a little wander
        t.a = t.a * 0.98 + (rnd() - 0.5) * 0.2;
        const row = y * W;
        let bestA = t.a, bestS = 1e30, lA = 0, lS = 1e30, rA = 0, rS = 1e30;
        for (let c = -9; c <= 9; c++) {
          const a = t.a + c * 0.2;
          if (Math.abs(a) > 1.25) continue;
          const xi = Math.round(t.x + a);
          if (xi < 1 || xi > W - 2) continue;
          const sc = COST[row + xi] + Math.abs(a - t.a) * 1.4;
          if (sc > 1e8) continue;
          if (sc < bestS) { bestS = sc; bestA = a; }
          if (a < t.a - 0.5 && sc < lS) { lS = sc; lA = a; }
          if (a > t.a + 0.5 && sc < rS) { rS = sc; rA = a; }
        }
        if (bestS > 1e29) break;
        // a fork: two ways of nearly equal cost on either side of a bank. In the braided reach and the delta the water parts
        const forked = lS < bestS + 2.2 && rS < bestS + 2.2 && rA - lA > 1;
        if (((forked && BR[y] > 0.012) || rnd() < BR[y]) && t.w > 0.07 && t.age > 10) {
          const share = 0.38 + rnd() * 0.24;
          const other = forked ? (bestA === lA ? rA : lA) : t.a + (rnd() < 0.5 ? -1 : 1) * (0.5 + rnd() * 0.5);
          tips.push({ x: t.x, y: y - 1, a: other, w: t.w * share, id: ids++, age: 0, bed: t.bed });
          t.w *= 1 - share; t.id = ids++; t.age = 0;
        }
        t.a = bestA;
        t.x += t.a;
        const xi = Math.round(t.x), i = y * W + xi;
        // meet another channel: join it, or in the delta, end
        let met = false;
        if (t.age > 6) for (let k = -3; k <= 3; k++) { const o = occ[i + k]; if (o >= 0 && o !== t.id) { met = true; break; } }
        // the bed always falls, so the water can follow it
        const rad = t.w > 0.5 ? 2 : 1, dep = depthK * (0.07 + 0.09 * Math.sqrt(t.w));
        t.bed = Math.min(target[i] - dep, t.bed - slopeCell[y] * 0.6);
        for (let k = -rad - 1; k <= rad + 1; k++) {
          const j = i + k; if (xi + k <= 0 || xi + k >= W - 1 || hard[j]) continue;
          const f = 1 - Math.abs(k) / (rad + 1.5);
          const v = t.bed + dep * (1 - f * f) * 1.4;
          if (v < target[j]) target[j] = v;
          if (Math.abs(k) <= rad) occ[j] = t.id;
        }
        if (met) break;
        if (rnd() < BR[y] && t.w > 0.06 && t.age > 10) {
          const sp = 0.35 + rnd() * 0.45, share = 0.35 + rnd() * 0.3;
          tips.push({ x: t.x, y, a: t.a + sp, w: t.w * share, id: ids++, age: 0, bed: t.bed });
          t.a -= sp * 0.6; t.w *= 1 - share; t.id = ids++; t.age = 0;
        }
      }
    }
  };
  for (let g = 0; g < 2; g++) {
    h.set(h0);
    grow(17 + g * 31, h, 1);
    memScale = 0.7 - g * 0.2;
    sweep(0, H - 1, 0);
  }
  memScale = 1;
  grow(5, h0, 1);
  h.set(h0); Q.fill(0); Sd.fill(0);
  // grow: first a quick routing, then many passes that let the water cut and fill
  for (let i = 0; i < 3; i++) sweep(0, H - 1, 0);
  growPasses = reduced ? 0 : 26; growRow = 0;
  if (reduced) {
    for (let i = 0; i < 30; i++) sweep(0, H - 1, 6);
    for (let i = 0; i < 4; i++) sweep(0, H - 1, 0.5);
    front = H; revealDone = true;
    renderRows(0, H);
    computeTrace(); traceT = 1; traceStarted = true;
  } else {
    front = revealDone ? H : Math.max(8, Math.floor(scrollY / cs));
    if (revealDone) front = H;
    renderRows(Math.max(0, Math.floor(scrollY / cs) - 2), Math.min(H - 1, Math.ceil((scrollY + vh) / cs) + 2));
  }
}

// ---------- the rule ----------
const Dk = new Float32Array(5), Wk = new Float32Array(5), OK = new Uint8Array(5);
const INVD = [1 / Math.sqrt(5), 1 / Math.SQRT2, 1, 1 / Math.SQRT2, 1 / Math.sqrt(5)];
function sweep(y0, y1, er) {
  y0 = Math.max(0, y0 | 0); y1 = Math.min(H - 1, y1 | 0);
  const qn = QN, sn = SN;
  for (let y = y0; y < y1; y++) {
    qn.fill(0); sn.fill(0);
    const row = y * W, nrow = row + W, n = rowN[y], loss = rowLoss[y];
    const seaish = y >= seaRow - 40;
    for (let x = 0; x < W; x++) {
      const i = row + x;
      const q = Q[i];
      let mem = Mem[i] * MEMD;
      Dep[i] *= 0.9985;
      if (q < 1e-5) {
        Mem[i] = mem;
        if (Sd[i] > 0) { h[i] += Sd[i]; Dep[i] += Sd[i]; Sd[i] = 0; }
        if (er > 0) h[i] += (h0[i] - h[i]) * RELAX * er;
        continue;
      }
      const raw = WK * Math.pow(q, WEXP) * memScale;
      Mem[i] = raw > mem ? raw : mem;
      let L = Sd[i];
      if (seaish && h[i] < seaLevel) {
        // the sea: water spreads and slows, and drops its silt, building the delta out
        const out = q * 0.986;
        const dpos = L * 0.3 * Math.min(1, er);
        h[i] += dpos; L -= dpos; Dep[i] += dpos;
        let c = 0;
        for (let k = -1; k <= 1; k++) { const j = x + k; if (j > 0 && j < W - 1 && !hard[nrow + j]) c++; }
        if (c) for (let k = -1; k <= 1; k++) { const j = x + k; if (j > 0 && j < W - 1 && !hard[nrow + j]) { qn[j] += out / c; sn[j] += L / c; } }
        if (er > 0) h[i] += (h0[i] - h[i]) * RELAX * er * 4;
        continue;
      }
      const hi = h[i];
      let sw = 0, any = 0;
      for (let k = 0; k < 5; k++) {
        const j = x + k - 2;
        Wk[k] = 0; OK[k] = 0; Dk[k] = 0;
        if (j <= 0 || j >= W - 1 || !feas[nrow + j]) continue;
        const d = (hi - h[nrow + j]) * INVD[k];
        Dk[k] = d; OK[k] = 1; any = 1;
        if (d > 0) { const w = Math.pow(d, n) * KW[k]; Wk[k] = w; sw += w; }
      }
      if (!any) { Q[i] = 0; continue; }
      if (sw <= 1e-14) {
        // every way is uphill: water ponds and spills over the lowest lip
        for (let k = 0; k < 5; k++) if (OK[k]) { const w = KW[k] / (1e-4 + -Dk[k]); Wk[k] = w * w; sw += w * w; }
      }
      let slope = 0;
      for (let k = 0; k < 5; k++) slope += Wk[k] * Dk[k];
      slope /= sw;
      const out = loss > 0 ? (q < 0.01 ? Math.max(0, q - 0.0006 * loss) : q * (1 - 0.0008 * loss)) : q;
      if (er > 0) {
        if (out > 0) {
          // the river always carries silt; where it slows it must drop it, and builds its own bed up
          if (L < out * 0.004) L = out * 0.004;
          const cap = KC * CAP[y] * Math.pow(out, 0.8) * Math.max(slope, SMIN);
          if (L < cap) { const e = Math.min((cap - L) * KE, EMAX) * er; h[i] -= e; L += e; }
          else { const dd = Math.min(L, (L - cap) * KD * er); h[i] += dd; L -= dd; Dep[i] += dd; }
          if (out > BANKQ) {
            const kb = KB * er * Math.sqrt(out);
            for (let s = -1; s <= 1; s += 2) {
              const j = i + s, xj = x + s;
              if (xj <= 0 || xj >= W - 1 || hard[j]) continue;
              const dh = h[j] - h[i];
              if (dh > 0) { const t = Math.min(dh * 0.4, kb * dh * 40); h[j] -= t; L += t; }
            }
          }
        } else { h[i] += L; Dep[i] += L; L = 0; }
        let v = h[i];
        const lo = h0[i] - INC, hi2 = h0[i] + AGG;
        if (v < lo) v = lo; else if (v > hi2) v = hi2;
        h[i] = v + (h0[i] - v) * RELAX * er;
      }
      if (out > 0) {
        const inv = 1 / sw;
        for (let k = 0; k < 5; k++) if (Wk[k] > 0) { const f = Wk[k] * inv, j = x + k - 2; qn[j] += out * f; sn[j] += L * f; }
      }
    }
    for (let x = 0; x < W; x++) { Q[nrow + x] = qn[x]; Sd[nrow + x] = sn[x]; }
    if (src.y === y + 1) Q[nrow + src.x] += src.q;
    for (const rn of rains) if (rn.y === y + 1 && rn.life > 0) Q[nrow + rn.x] += rn.q * Math.min(1, rn.life / 30);
    dirty[y] = 1;
  }
  dirty[y1] = 1;
}

// ---------- colour ----------
const isSea = (i, y) => y >= seaRow - 40 && h[i] < seaLevel;
function shadeRow(y) {
  if (y < 0 || y >= H) return;
  const row = y * W;
  const near = Math.max(0, 1 - Math.abs(y - seaRow + 10) / 60);
  const wid = rowWid[y];
  const shown = y <= front;
  for (let x = 0; x < W; x++) {
    const i = row + x;
    const qq = Q[i];
    let wv = shown && qq > 1e-5 ? WK * wid * (0.8 + 0.45 * M2[i]) * Math.pow(qq, WEXP) : 0;
    const sea = isSea(i, y);
    const m1 = M1[i], m2 = M2[i], c = Calm[i];
    // land
    let R = P.peat[0] + (P.tidal[0] - P.peat[0]) * m1, G = P.peat[1] + (P.tidal[1] - P.peat[1]) * m1, B = P.peat[2] + (P.tidal[2] - P.peat[2]) * m1;
    const ol = smooth((m2 - 0.45) / 0.25) * 0.75;
    R += (P.olive[0] - R) * ol; G += (P.olive[1] - G) * ol; B += (P.olive[2] - B) * ol;
    const fe = smooth((m2 - 0.66) / 0.14) * smooth((0.5 - m1) / 0.25) * 0.85;
    R += (P.iron[0] - R) * fe; G += (P.iron[1] - G) * fe; B += (P.iron[2] - B) * fe;
    const um = smooth((0.42 - m2) / 0.2) * 0.5;
    R += (P.umber[0] - R) * um; G += (P.umber[1] - G) * um; B += (P.umber[2] - B) * um;
    const vi = near * smooth((m1 - 0.3) / 0.3) * 0.8;
    R += (P.violet[0] - R) * vi; G += (P.violet[1] - G) * vi; B += (P.violet[2] - B) * vi;
    // relief, lit from the north-west, without the regional fall
    const hc = h[i] - HX[i];
    const hl = x > 0 ? h[i - 1] - HX[i - 1] : hc, hr = x < W - 1 ? h[i + 1] - HX[i + 1] : hc;
    const hu = y > 0 ? h[i - W] - HX[i - W] - slopeCell[y] : hc, hd = y < H - 1 ? h[i + W] - HX[i + W] + slopeCell[y] : hc;
    let sh = 1 + clamp(((hl - hr) + (hu - hd)) * 9, -0.4, 0.45);
    // wet margins, scars, bars
    const mem = Mem[i];
    const wet = clamp(mem * 0.9, 0, 1) * 0.42;
    R += (P.riparian[0] - R) * wet; G += (P.riparian[1] - G) * wet; B += (P.riparian[2] - B) * wet;
    const scar = clamp((mem - wv) * 1.6 - 0.2, 0, 1) * (1 - c);
    R += (P.scar[0] - R) * scar * 0.5; G += (P.scar[1] - G) * scar * 0.5; B += (P.scar[2] - B) * scar * 0.5;
    const bar = clamp(Dep[i] * 60 - 0.05, 0, 1) * 0.7 * (shown ? 1 : 0) * (1 - c);
    R += (P.bar[0] - R) * bar; G += (P.bar[1] - G) * bar; B += (P.bar[2] - B) * bar;
    // calm the ground under words: less relief, no bars or scars, a deeper tone
    sh = 1 + (sh - 1) * (1 - c * 0.7);
    R *= sh; G *= sh; B *= sh;
    if (c > 0) { const lim = 255 - c * 190; const mx = Math.max(R, G, B); if (mx > lim) { const s = lim / mx; R *= s; G *= s; B *= s; } }
    LR[i] = R; LG[i] = G; LB[i] = B;
    // water
    if (sea) {
      const dep = clamp((y - seaRow) / 70, 0, 1);
      let r1 = P.seaShelf[0] + (P.seaDeep[0] - P.seaShelf[0]) * dep, g1 = P.seaShelf[1] + (P.seaDeep[1] - P.seaShelf[1]) * dep, b1 = P.seaShelf[2] + (P.seaDeep[2] - P.seaShelf[2]) * dep;
      const pl = shown ? clamp(Math.pow(qq, 0.45) * 2.2, 0, 1) * (0.6 + 0.4 * m2) : 0;
      const ps = pl * clamp(1 - (y - seaRow) / 50, 0, 1);
      r1 += (P.plume[0] - r1) * pl * 0.7; g1 += (P.plume[1] - g1) * pl * 0.7; b1 += (P.plume[2] - b1) * pl * 0.7;
      r1 += (P.plumeSilt[0] - r1) * ps * 0.6; g1 += (P.plumeSilt[1] - g1) * ps * 0.6; b1 += (P.plumeSilt[2] - b1) * ps * 0.6;
      WR[i] = r1; WG[i] = g1; WB[i] = b1;
      WV0[i] = hard[i] ? 0 : Math.max(2, wv);
    } else {
      const t = clamp((wv - 0.35) / 1.1, 0, 1);
      let r1 = P.shallow[0] + (P.deep[0] - P.shallow[0]) * t, g1 = P.shallow[1] + (P.deep[1] - P.shallow[1]) * t, b1 = P.shallow[2] + (P.deep[2] - P.shallow[2]) * t;
      const si = clamp(0.08 + 0.75 * t * (0.3 + m2), 0, 0.8);
      r1 += (P.siltW[0] - r1) * si; g1 += (P.siltW[1] - g1) * si; b1 += (P.siltW[2] - b1) * si;
      WR[i] = r1; WG[i] = g1; WB[i] = b1; WV0[i] = wv;
    }
  }
}

function renderRows(a, b) {
  a = Math.max(0, a); b = Math.min(H - 1, b);
  if (b <= a) return;
  for (let y = a - 2; y <= b + 2; y++) shadeRow(y);
  // drawn depth: a soft 3x3 spread of the cells that carry water, so a thread that steps sideways stays one thread
  for (let y = Math.max(1, a - 1); y <= Math.min(H - 2, b + 1); y++) {
    const row = y * W;
    for (let x = 1; x < W - 1; x++) {
      const i = row + x, c = WV0[i];
      const bl = (4 * c + 2 * (WV0[i - 1] + WV0[i + 1] + WV0[i - W] + WV0[i + W]) + WV0[i - W - 1] + WV0[i - W + 1] + WV0[i + W - 1] + WV0[i + W + 1] + (x > 1 ? WV0[i - 2] : 0) + (x < W - 2 ? WV0[i + 2] : 0)) / 18;
      const v = Math.max(c * 0.9, bl * 1.7);
      WV[i] = feas[i] || c >= 2 ? v : Math.min(v, 0.2);
    }
  }
  const p0 = Math.max(0, Math.floor((a * cs) / r)), p1 = Math.min(PH, Math.ceil((b * cs) / r));
  const d = img.data;
  for (let py = p0; py < p1; py++) {
    let wy = ((py + 0.5) * r) / cs - 0.5; if (wy < 0) wy = 0;
    let y0 = wy | 0; if (y0 > H - 2) y0 = H - 2;
    const fy = wy - y0, r0 = y0 * W, r1 = r0 + W;
    let o = py * PW * 4;
    const gRow = (py & 255) << 8;
    for (let px = 0; px < PW; px++) {
      const x0 = PX0[px], fx = PXF[px];
      const i00 = r0 + x0, i01 = i00 + 1, i10 = r1 + x0, i11 = i10 + 1;
      const w00 = (1 - fx) * (1 - fy), w01 = fx * (1 - fy), w10 = (1 - fx) * fy, w11 = fx * fy;
      let R = LR[i00] * w00 + LR[i01] * w01 + LR[i10] * w10 + LR[i11] * w11;
      let G = LG[i00] * w00 + LG[i01] * w01 + LG[i10] * w10 + LG[i11] * w11;
      let B = LB[i00] * w00 + LB[i01] * w01 + LB[i10] * w10 + LB[i11] * w11;
      const wv = WV[i00] * w00 + WV[i01] * w01 + WV[i10] * w10 + WV[i11] * w11;
      let gk = GK[i00];
      const ta = TA[gRow | (px & 255)];
      const tb = TB[((((py * 0.62 - px * 0.31) | 0) & 255) << 8) | (((px * 0.62 + py * 0.31 + 91) | 0) & 255)];
      // patches of vegetation with soft but definite edges
      const patch = ta < 0.42 ? 0 : ta > 0.56 ? 1 : (ta - 0.42) / 0.14;
      const lum = 0.82 + 0.3 * patch + 0.12 * (tb - 0.5);
      const cw = 1 - CW[i00];
      R *= 1 + (lum - 1) * cw; G *= 1 + (lum * (0.96 + 0.1 * tb) - 1) * cw; B *= 1 + (lum - 1) * cw;
      const pk = PK[i00];
      if (pk > 0.02) {
        const pv = ta * 0.5 + tb * 0.5 - (1 - pk) * 0.3;
        if (pv > 0.6) {
          let al = (pv - 0.6) / 0.025; al = al >= 1 ? 1 : al;
          R += (P.pond[0] + 30 * tb - R) * al; G += (P.pond[1] + 26 * tb - G) * al; B += (P.pond[2] + 18 * tb - B) * al;
          const rim = al * (1 - al) * 3; R += rim * 30; G += rim * 30; B += rim * 22;
        }
      }
      if (wv > T0) {
        let al = (wv - T0) / (T1 - T0); al = al >= 1 ? 1 : al * al * (3 - 2 * al);
        const wr = WR[i00] * w00 + WR[i01] * w01 + WR[i10] * w10 + WR[i11] * w11;
        const wg = WG[i00] * w00 + WG[i01] * w01 + WG[i10] * w10 + WG[i11] * w11;
        const wb = WB[i00] * w00 + WB[i01] * w01 + WB[i10] * w10 + WB[i11] * w11;
        const st = (tb - 0.45) * (y0 >= seaRow - 2 ? 0.15 : 0.6);
        const wr2 = wr + (P.siltW[0] - wr) * st, wg2 = wg + (P.siltW[1] - wg) * st, wb2 = wb + (P.siltW[2] - wb) * st;
        const rim = al * (1 - al) * 3.2;
        R += (wr2 - R) * al + rim * 30; G += (wg2 - G) * al + rim * 27; B += (wb2 - B) * al + rim * 18;
        gk *= 0.5;
      }
      const gn = (GRAIN[gRow | (px & 255)] - 128) * gk;
      d[o] = R + gn; d[o + 1] = G + gn; d[o + 2] = B + gn * 0.9; d[o + 3] = 255;
      o += 4;
    }
  }
  cctx.putImageData(img, 0, 0, 0, p0, PW, p1 - p0);
  for (let y = a; y < b; y++) dirty[y] = 0;
}

// render what has changed: the visible rows first, then the rest of the page in the background
function renderDirty(budgetRows) {
  const v0 = Math.max(0, Math.floor(scrollY / cs) - 2), v1 = Math.min(H - 1, Math.ceil((scrollY + vh) / cs) + 2);
  const span = v1 - v0;
  let done = 0;
  if (renderCursor < v0 || renderCursor >= v1) renderCursor = v0;
  let guard = 0;
  while (done < budgetRows && guard < span) {
    const a = renderCursor;
    const b = Math.min(v1, a + 12);
    let any = 0; for (let y = a; y < b; y++) if (dirty[y]) { any = 1; break; }
    if (any) { renderRows(a, b); done += b - a; }
    guard += b - a;
    renderCursor = b >= v1 ? v0 : b;
  }
  // background
  let bg = Math.max(12, budgetRows - done);
  let g2 = 0;
  while (bg > 0 && g2 < H) {
    const a = bgCursor, b = Math.min(H - 1, a + 16);
    let any = 0; for (let y = a; y < b; y++) if (dirty[y]) { any = 1; break; }
    if (any && (b < v0 || a > v1)) { renderRows(a, b); bg -= b - a; }
    g2 += b - a;
    bgCursor = b >= H - 1 ? 0 : b;
  }
}

// ---------- the trace: from the strongest mouth back up to the source ----------
function computeTrace() {
  let best = -1, bx = 0, by = 0;
  for (let y = Math.max(1, seaRow - 60); y < Math.min(H - 2, seaRow + 50); y++) {
    for (let x = 2; x < W - 2; x++) {
      const i = y * W + x;
      if (isSea(i, y) || Q[i] < 0.02) continue;
      if (!isSea(i + W, y + 1)) continue;
      if (Q[i] > best) { best = Q[i]; bx = x; by = y; }
    }
  }
  if (best < 0) return;
  const xs = [], ys = [];
  let x = bx;
  for (let y = by; y >= src.y; y--) {
    xs.push(x); ys.push(y);
    if (y === src.y) break;
    let bj = x, bq = -1;
    for (let k = -2; k <= 2; k++) {
      const j = x + k;
      if (j <= 0 || j >= W - 1) continue;
      const v = Q[(y - 1) * W + j] * (1 - 0.12 * Math.abs(k));
      if (v > bq) { bq = v; bj = j; }
    }
    x = bj;
  }
  const n = xs.length, pts = new Float32Array(n * 2);
  for (let i = 0; i < n; i++) {
    let s = 0, c = 0;
    for (let j = -4; j <= 4; j++) { const t = i + j; if (t >= 0 && t < n) { s += xs[t]; c++; } }
    pts[i * 2] = (s / c) * cs + cs / 2; pts[i * 2 + 1] = ys[i] * cs + cs / 2;
  }
  trace = pts;
}

// ---------- the chart drawn over the picture ----------
function drawChart(sy, now) {
  const c = ctx;
  c.setTransform(dpr, 0, 0, dpr, 0, 0);
  // neatline: the graduated border of a survey sheet
  const seg = 120;
  for (let y = -((sy % (seg * 2)) + seg * 2); y < vh; y += seg) {
    const k = Math.floor((y + sy) / seg) & 1;
    c.fillStyle = k ? 'rgba(236,230,216,.55)' : 'rgba(12,20,16,.8)';
    c.fillRect(0, y, 4, seg); c.fillRect(vw - 4, y, 4, seg);
  }
  c.fillStyle = 'rgba(236,230,216,.35)';
  c.fillRect(6, 0, 1, vh); c.fillRect(vw - 7, 0, 1, vh);

  // soundings in the channels and the sea
  if (level < 1) {
    c.font = 'italic 400 12px Spectral, Georgia, serif';
    c.textAlign = 'center'; c.textBaseline = 'middle';
    const g = vw < 760 ? 70 : 104;
    const gy0 = Math.floor(sy / g) - 1, gy1 = Math.ceil((sy + vh) / g) + 1;
    for (let gy = gy0; gy <= gy1; gy++) for (let gx = 0; gx * g < vw; gx++) {
      const wx = gx * g + g / 2 + (hash2(gx, gy) - 0.5) * g * 0.8;
      const wy = gy * g + (hash2(gy, gx + 77) - 0.5) * g * 0.8;
      const cx = Math.round(wx / cs), cy = Math.round(wy / cs);
      if (cx < 2 || cx >= W - 2 || cy < 0 || cy >= H) continue;
      const i = cy * W + cx;
      if (Calm[i] > 0.02 || cy > front) continue;
      const sea = isSea(i, cy);
      let dv;
      if (sea) { if (hash2(gx + 3, gy - 8) < 0.45) continue; dv = Math.round(2 + (seaLevel - h[i]) * 7); }
      else { const w = WV[i]; if (w < 1.0) continue; dv = Math.round(1 + (w - 0.8) * 5 + (h0[i] - h[i]) * 12); }
      if (dv < 1) continue;
      const sub = (hash2(gx + 5, gy) * 10) | 0;
      c.fillStyle = sea ? 'rgba(220,236,232,.62)' : 'rgba(236,230,216,.7)';
      c.fillText(String(dv), wx, wy - sy);
      if (sub > 2) { c.font = 'italic 400 9px Spectral, Georgia, serif'; c.fillText(String(sub), wx + 6 + (dv > 9 ? 3 : 0), wy - sy + 4); c.font = 'italic 400 12px Spectral, Georgia, serif'; }
    }
  }

  // the source
  const sxp = src.x * cs + cs / 2, syp = src.y * cs + cs / 2 - sy + 14;
  if (syp > -40 && syp < vh) {
    c.strokeStyle = 'rgba(236,230,216,.8)'; c.lineWidth = 1;
    c.beginPath(); c.arc(sxp, syp, 5, 0, Math.PI * 2); c.stroke();
    c.beginPath(); c.arc(sxp, syp, 1.6, 0, Math.PI * 2); c.fillStyle = 'rgba(236,230,216,.95)'; c.fill();
    c.font = 'italic 400 14px Spectral, Georgia, serif'; c.textAlign = vw < 760 ? 'right' : 'left'; c.textBaseline = 'middle';
    c.fillStyle = 'rgba(236,230,216,.86)';
    c.fillText('source', vw < 760 ? sxp - 10 : sxp + 12, syp);
  }

  // the traced channel
  if (trace && traceT > 0) {
    const n = trace.length / 2, m = Math.max(2, Math.floor(n * Math.min(1, traceT)));
    const lo = sy - 40, hi = sy + vh + 40;
    const path = new Path2D();
    let on = false;
    for (let k = 0; k < m; k++) {
      const x = trace[k * 2], y = trace[k * 2 + 1];
      if (y < lo || y > hi) { on = false; continue; }
      if (!on) { path.moveTo(x, y - sy); on = true; } else path.lineTo(x, y - sy);
    }
    c.lineJoin = 'round'; c.lineCap = 'round';
    c.strokeStyle = 'rgba(8,18,16,.55)'; c.lineWidth = 4.2; c.stroke(path);
    c.strokeStyle = 'rgba(244,238,224,.95)'; c.lineWidth = 1.6; c.stroke(path);
    // survey ticks along the line
    c.strokeStyle = 'rgba(244,238,224,.8)'; c.lineWidth = 1;
    for (let k = 6; k < m - 1; k += 9) {
      const x = trace[k * 2], y = trace[k * 2 + 1];
      if (y < lo || y > hi) continue;
      const dx = trace[k * 2 + 2] - trace[k * 2 - 2], dy = trace[k * 2 + 3] - trace[k * 2 - 1];
      const l = Math.hypot(dx, dy) || 1, nx = -dy / l * 5, ny = dx / l * 5;
      c.beginPath(); c.moveTo(x - nx, y - sy - ny); c.lineTo(x + nx, y - sy + ny); c.stroke();
    }
    // the head of the trace, climbing
    if (traceT < 1) {
      const x = trace[(m - 1) * 2], y = trace[(m - 1) * 2 + 1] - sy;
      if (y > -20 && y < vh + 20) { c.beginPath(); c.arc(x, y, 3.2, 0, Math.PI * 2); c.fillStyle = '#f4eee0'; c.fill(); }
    }
    // delta mark at the mouth
    const mx = trace[0], my = trace[1] - sy;
    if (my > -30 && my < vh + 30) {
      c.font = 'italic 400 22px Spectral, Georgia, serif'; c.textAlign = 'left'; c.textBaseline = 'middle';
      c.fillStyle = 'rgba(8,18,16,.6)'; c.fillText('Δ', mx + 11, my + 15);
      c.fillStyle = '#f4eee0'; c.fillText('Δ', mx + 10, my + 14);
    }
  }

  // the sea, named as charts name water
  const seaY = seaRow * cs - sy + 0.55 * vh * 0.46;
  if (seaY > -20 && seaY < vh + 20) {
    c.font = 'italic 300 15px Spectral, Georgia, serif'; c.textAlign = 'right'; c.textBaseline = 'middle';
    c.fillStyle = 'rgba(220,236,232,.72)';
    const label = 't h e   s e a';
    c.fillText(label, vw - (vw < 760 ? 14 : vw * 0.08), seaY);
  }

  // rain and silt from the pointer
  for (let k = ripples.length - 1; k >= 0; k--) {
    const rp = ripples[k], t = (now - rp.t) / 1100;
    if (t >= 1) { ripples.splice(k, 1); continue; }
    c.strokeStyle = `rgba(236,230,216,${0.55 * (1 - t)})`; c.lineWidth = 1;
    c.beginPath(); c.arc(rp.x, rp.y - sy, 3 + t * 20, 0, Math.PI * 2); c.stroke();
  }

  // the index strip: the whole river from source (left) to sea (right)
  if (indexEl) {
    const b = indexEl.getBoundingClientRect();
    if (b.bottom > 0 && b.top < vh && b.width > 10) {
      if (now - thumbAt > 2500) { tctx.imageSmoothingQuality = 'high'; tctx.drawImage(cache, 0, 0, thumb.width, thumb.height); thumbAt = now; }
      c.save();
      c.beginPath(); c.rect(b.left, b.top, b.width, b.height); c.clip();
      // transpose: page depth runs left to right, page width runs top to bottom
      c.setTransform(0, (dpr * b.height) / thumb.width, (dpr * b.width) / thumb.height, 0, dpr * b.left, dpr * b.top);
      c.imageSmoothingEnabled = true;
      c.drawImage(thumb, 0, 0);
      c.restore();
      c.setTransform(dpr, 0, 0, dpr, 0, 0);
      c.strokeStyle = 'rgba(236,230,216,.5)'; c.lineWidth = 1;
      c.strokeRect(b.left - 3.5, b.top - 3.5, b.width + 7, b.height + 7);
      c.strokeRect(b.left - 0.5, b.top - 0.5, b.width + 1, b.height + 1);
      // graduation along the frame
      for (let k = 0; k <= 20; k++) {
        const x = b.left + (b.width * k) / 20;
        c.beginPath(); c.moveTo(x, b.top - 3.5); c.lineTo(x, b.top - (k % 5 ? 6 : 9)); c.stroke();
      }
      if (trace && traceT > 0) {
        const n = trace.length / 2, m = Math.max(2, Math.floor(n * Math.min(1, traceT)));
        c.beginPath();
        for (let k = 0; k < m; k += 2) {
          const u = b.left + (trace[k * 2 + 1] / docH) * b.width, v = b.top + (trace[k * 2] / vw) * b.height;
          if (k === 0) c.moveTo(u, v); else c.lineTo(u, v);
        }
        c.strokeStyle = 'rgba(8,18,16,.6)'; c.lineWidth = 3.4; c.stroke();
        c.strokeStyle = '#f4eee0'; c.lineWidth = 1.4; c.stroke();
        const u0 = b.left + (trace[1] / docH) * b.width, v0 = b.top + (trace[0] / vw) * b.height;
        c.beginPath(); c.arc(u0, v0, 2.6, 0, Math.PI * 2); c.fillStyle = '#f4eee0'; c.fill();
      }
      const su = b.left + (src.y * cs / docH) * b.width, sv = b.top + ((src.x * cs) / vw) * b.height;
      c.beginPath(); c.arc(su + 2, sv, 3, 0, Math.PI * 2); c.strokeStyle = '#f4eee0'; c.stroke();
    }
  }
}

// ---------- the loop ----------
let raf = 0, last = 0, needDraw = true;
function frame(now) {
  raf = 0;
  if (!built || document.hidden) return;
  const dt = last ? now - last : 16.7; last = now;
  stats.frames++; if (stats.dts.length < 4000) stats.dts.push(dt);
  ema = ema * 0.94 + Math.min(dt, 100) * 0.06;
  // drop detail when frames are slow, return it when they are quick again
  if (ema > 24) { if (++slowFor > 40 && level < 2) { level++; slowFor = 0; } } else if (ema < 15 && level > 0) { if (++slowFor > 240) { level--; slowFor = 0; } } else slowFor = 0;

  const sy = scrollY;
  if (!reduced) {
    const t0 = performance.now();
    // the opening: water finds its way down from the source
    if (!revealDone) {
      const before = front;
      front += Math.max(2.2, dt * 0.026 * (14 / cs));
      for (let y = Math.max(0, before - 2); y <= Math.min(H - 1, front + 2); y++) dirty[y] = 1;
      if (front * cs > sy + vh * 1.25) { front = H; revealDone = true; dirty.fill(1); }
    }
    // growth: whole-page passes, a slice per frame
    if (growPasses > 0) {
      const budget = level ? 4 : 7;
      while (performance.now() - t0 < budget && growPasses > 0) {
        const b = Math.min(H - 1, growRow + 60);
        sweep(growRow, b, 5);
        growRow = b;
        if (growRow >= H - 1) { growRow = 0; growPasses--; }
      }
    }
    // the living reach: what you can see keeps changing
    if (level < 2) {
      const r0 = Math.floor((sy - vh * 0.35) / cs), r1 = Math.ceil((sy + vh * 1.2) / cs);
      sweep(r0, r1, level ? 0.6 : 0.9);
    }
    for (let k = rains.length - 1; k >= 0; k--) if (--rains[k].life <= 0) rains.splice(k, 1);
    // the trace
    if (swarmEl && !traceStarted) {
      const b = swarmEl.getBoundingClientRect();
      if (b.top < vh * 0.55 && growPasses === 0) { traceStarted = true; computeTrace(); traceT = 0.001; }
    }
    if (traceStarted && traceT < 1) traceT = Math.min(1, traceT + dt / 7000);
    if (traceStarted && now % 4000 < dt && traceT >= 1) computeTrace();
  }
  renderDirty(level === 0 ? 40 : level === 1 ? 26 : 16);
  draw(sy, now);
  if (!reduced) schedule();
}
function draw(sy, now) {
  ctx.setTransform(1, 0, 0, 1, 0, 0);
  ctx.imageSmoothingEnabled = true;
  const srcY = sy / r, srcH = vh / r;
  ctx.drawImage(cache, 0, srcY, PW, srcH, 0, 0, canvas.width, canvas.height);
  drawChart(sy, now);
}
function schedule() { if (!raf) raf = requestAnimationFrame(frame); }

// ---------- the pointer: rain and a little silt ----------
let lastRain = 0;
function onPointer(e) {
  if (reduced || !built || level > 1) return;
  const now = performance.now();
  if (now - lastRain < (e.type === 'pointerdown' ? 0 : 70)) return;
  lastRain = now;
  const px = e.clientX, py = e.clientY + scrollY;
  const x = Math.round(px / cs), y = Math.round(py / cs);
  if (x < 2 || x >= W - 2 || y < 3 || y >= H - 2) return;
  const i = y * W + x;
  if (hard[i] || !feas[i]) return;
  // silt
  for (let dy = -2; dy <= 2; dy++) for (let dx = -2; dx <= 2; dx++) {
    const j = i + dy * W + dx; if (hard[j]) continue;
    const f = Math.max(0, 1 - Math.hypot(dx, dy) / 2.6);
    h[j] = Math.min(h0[j] + AGG, h[j] + 0.012 * f); Dep[j] += 0.0025 * f;
  }
  // rain
  if (rains.length > 8) rains.shift();
  rains.push({ x, y, q: e.type === 'pointerdown' ? 0.12 : 0.05, life: 140 });
  ripples.push({ x: px, y: py, t: now });
  for (let k = y - 3; k <= y + 3; k++) if (k >= 0 && k < H) dirty[k] = 1;
  schedule();
}
addEventListener('pointermove', (e) => { if (e.pointerType === 'mouse' || e.pointerType === 'pen') onPointer(e); }, { passive: true });
addEventListener('pointerdown', onPointer, { passive: true });

addEventListener('scroll', () => { needDraw = true; schedule(); }, { passive: true });
let lastW = 0, rt = 0;
function rebuild() { lastW = doc.clientWidth; build(); schedule(); }
addEventListener('resize', () => {
  clearTimeout(rt);
  rt = setTimeout(() => {
    if (doc.clientWidth !== lastW || Math.abs(doc.scrollHeight - docH) > 40) rebuild();
    else { vh = innerHeight; canvas.width = Math.round(vw * dpr); canvas.height = Math.round(vh * dpr); schedule(); }
  }, 220);
});
document.addEventListener('visibilitychange', () => { last = 0; if (!document.hidden) schedule(); });
mqReduce.addEventListener?.('change', (e) => { reduced = e.matches; rebuild(); });
if ('ResizeObserver' in window) {
  let first = true;
  new ResizeObserver(() => { if (first) { first = false; return; } if (Math.abs(doc.scrollHeight - docH) > 40) { clearTimeout(rt); rt = setTimeout(rebuild, 260); } }).observe(document.querySelector('main'));
}

window.__delta = {
  stats() {
    const a = stats.dts.slice(5).sort((x, y) => x - y);
    const mean = a.reduce((s, v) => s + v, 0) / (a.length || 1);
    return { frames: a.length, meanMs: +mean.toFixed(2), fps: +(1000 / mean).toFixed(1), p95Ms: +(a[Math.floor(a.length * 0.95)] || 0).toFixed(1), level, cells: N, grid: [W, H] };
  },
  reset() { stats.dts.length = 0; },
  debug() {
    const out = [];
    for (let y = 0; y < H; y += 25) { let s = 0, f = 0, mx = 0; for (let x = 0; x < W; x++) { s += Q[y * W + x]; f += feas[y * W + x]; mx = Math.max(mx, Q[y * W + x]); } out.push([y, +s.toFixed(3), f, +mx.toFixed(3), rowKind[y]]); }
    return { seaRow, seaLevel, src, out };
  },
  full() { renderRows(0, H); const c = document.createElement('canvas'); c.width = PW; c.height = PH; const x = c.getContext('2d'); x.drawImage(cache, 0, 0); x.fillStyle = 'rgba(255,0,0,.25)'; for (const el of document.querySelectorAll('.bank')) { const b = el.getBoundingClientRect(); x.fillRect(b.left / r, (b.top + scrollY) / r, b.width / r, b.height / r); } return c.toDataURL('image/png'); },
  ready() { return built && growPasses === 0 && revealDone; },
  samples() {
    // background colour behind every bank, for the contrast check
    return [...document.querySelectorAll('.bank')].map((el) => {
      const b = el.getBoundingClientRect();
      const sy = scrollY;
      let maxL = 0;
      const x0 = Math.max(0, Math.floor(b.left / r)), x1 = Math.min(PW - 1, Math.ceil(b.right / r));
      const y0 = Math.max(0, Math.floor((b.top + sy) / r)), y1 = Math.min(PH - 1, Math.ceil((b.bottom + sy) / r));
      const d = img.data;
      const lin = (v) => { v /= 255; return v <= 0.04045 ? v / 12.92 : Math.pow((v + 0.055) / 1.055, 2.4); };
      for (let y = y0; y <= y1; y += 2) for (let x = x0; x <= x1; x += 2) {
        const o = (y * PW + x) * 4;
        const L = 0.2126 * lin(d[o]) + 0.7152 * lin(d[o + 1]) + 0.0722 * lin(d[o + 2]);
        if (L > maxL) maxL = L;
      }
      return { cls: el.className, maxL: +maxL.toFixed(4) };
    });
  },
};

function start() {
  lastW = doc.clientWidth;
  build();
  schedule();
}
const go = () => (document.fonts && document.fonts.ready ? document.fonts.ready.then(start) : start());
if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', go); else go();
})();
