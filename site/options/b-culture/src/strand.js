// strand.js: living strands drawn along set paths. Used by the life of a word and by the dish.
// A path is a smooth curve through waypoints that wanders a little, the same way every visit.
// A strand is drawn as a filled ribbon of varying width in the same material as the page's
// veins: a dark translucent rim, a yellow body, a paler translucent core and a small highlight.
// Growing tips fan out; fine threads leave the sides; a slow pulse runs back and forth.

function rng(seed) { let a = seed >>> 0; return () => { a |= 0; a = (a + 0x6d2b79f5) | 0; let t = Math.imul(a ^ (a >>> 15), 1 | a); t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t; return ((t ^ (t >>> 14)) >>> 0) / 4294967296; }; }
const clamp01 = (x) => Math.min(1, Math.max(0, x));
const smooth01 = (a, b, x) => { const t = clamp01((x - a) / (b - a)); return t * t * (3 - 2 * t); };
const easeOutBack = (x) => { const t = clamp01(x) - 1; return 1 + t * t * (2.4 * t + 1.4); };

// a smooth path through waypoints (units 0..100), resampled every `step`, wandering by `amp`
function lay(way, seed, amp = 1, step = 0.3) {
  const dense = [], n = way.length;
  for (let i = 0; i < n - 1; i++) {
    const p0 = way[Math.max(0, i - 1)], p1 = way[i], p2 = way[i + 1], p3 = way[Math.min(n - 1, i + 2)];
    const m = Math.max(6, Math.ceil(Math.hypot(p2[0] - p1[0], p2[1] - p1[1]) / step * 3));
    for (let j = 0; j < m; j++) {
      const t = j / m, t2 = t * t, t3 = t2 * t;
      const f = (a, b, c, d) => 0.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t2 + (3 * b - a - 3 * c + d) * t3);
      dense.push([f(p0[0], p1[0], p2[0], p3[0]), f(p0[1], p1[1], p2[1], p3[1])]);
    }
  }
  dense.push(way[n - 1].slice());
  const pts = [dense[0].slice()]; let acc = 0;
  for (let i = 1; i < dense.length; i++) {
    let [ax, ay] = dense[i - 1]; const [bx, by] = dense[i];
    let d = Math.hypot(bx - ax, by - ay);
    while (acc + d >= step && d > 0) { const r = (step - acc) / d; ax += (bx - ax) * r; ay += (by - ay) * r; pts.push([ax, ay]); d = Math.hypot(bx - ax, by - ay); acc = 0; }
    acc += d;
  }
  if (acc > step * 0.4) pts.push(dense[dense.length - 1].slice()); else pts[pts.length - 1] = dense[dense.length - 1].slice();
  const R = rng(seed), ph = [R() * 6.283, R() * 6.283, R() * 6.283], N = pts.length - 1, L = N * step;
  const out = pts.map((p, i) => {
    const u = i / N, a = pts[Math.max(0, i - 1)], b = pts[Math.min(N, i + 1)];
    let tx = b[0] - a[0], ty = b[1] - a[1]; const tl = Math.hypot(tx, ty) || 1; tx /= tl; ty /= tl;
    const env = Math.pow(Math.sin(Math.PI * u), 0.7), s = u * L;
    const o = amp * env * (0.6 * Math.sin(s * 0.09 + ph[0]) + 0.3 * Math.sin(s * 0.23 + ph[1]) + 0.15 * Math.sin(s * 0.61 + ph[2]));
    return [p[0] - ty * o, p[1] + tx * o];
  });
  // fine threads off the sides: part of the material, not of the story
  const hairs = [], nh = Math.floor(L / 13);
  for (let j = 0; j < nh; j++) hairs.push({ u: 0.12 + 0.76 * R(), side: R() < 0.5 ? -1 : 1, ang: 0.35 + 0.5 * R(), len: 2.2 + 3.2 * R(), bend: (R() - 0.5) * 1.6 });
  return { pts: out, step, len: L, seed, hairs };
}
const mirror = (way) => way.map(([x, y]) => [100 - x, y]);

// materials: rim, body, core, highlight, fan. The yellow is the page's own vein colour.
const MAT = {
  mould: { rim: [112, 80, 10], body: [228, 180, 30], core: [247, 226, 128], hi: [255, 251, 230], fan: [236, 200, 72] },
};
function stain(rgb) { // a stained colony: same material, another dye
  const mix = (c, t, k) => c.map((v, i) => Math.round(v + (t[i] - v) * k));
  return { rim: mix(rgb, [20, 14, 30], 0.55), body: rgb, core: mix(rgb, [255, 255, 250], 0.5), hi: mix(rgb, [255, 255, 255], 0.8), fan: mix(rgb, [255, 255, 250], 0.3) };
}
const PALE = { rim: [140, 134, 116], body: [204, 198, 180] };
const rgba = (c, a) => `rgba(${c[0]},${c[1]},${c[2]},${a})`;

// a ribbon: one filled outline, so overlapping alpha never beads
function ribbon(c, X, Y, NX, NY, W, k, add, off) {
  const n = X.length; if (n < 2) return;
  c.beginPath();
  for (let i = 0; i < n; i++) { const r = W[i] * k / 2 + add, o = off ? off[i] : 0; c.lineTo(X[i] + NX[i] * (r + o), Y[i] + NY[i] * (r + o)); }
  const e = n - 1, re = W[e] * k / 2 + add, ae = Math.atan2(NY[e], NX[e]), oe = off ? off[e] : 0;
  c.arc(X[e] + NX[e] * oe, Y[e] + NY[e] * oe, re, ae, ae - Math.PI, true);
  for (let i = n - 1; i >= 0; i--) { const r = W[i] * k / 2 + add, o = off ? off[i] : 0; c.lineTo(X[i] - NX[i] * (r - o), Y[i] - NY[i] * (r - o)); }
  const r0 = W[0] * k / 2 + add, a0 = Math.atan2(NY[0], NX[0]), o0 = off ? off[0] : 0;
  c.arc(X[0] + NX[0] * o0, Y[0] + NY[0] * o0, r0, a0 - Math.PI, a0 - 2 * Math.PI, true);
  c.fill();
}

// how far a strand has grown, 0..1 of its path
function grownFrac(st, t) {
  const from = st.from || 0, upto = st.upto == null ? 1 : st.upto;
  if (t < st.t0) return from;
  const g = st.dur > 0 ? smooth01(0, 1, (t - st.t0) / st.dur) : 1;
  return from + (upto - from) * g;
}

// st: { path, t0, dur, from, upto, w0, w1, mat, paleAt, goneAt, blunt, alpha }
// M: { s, ox, oy } maps units to CSS pixels
function drawStrand(c, st, t, time, M) {
  const P = st.path, frac = grownFrac(st, t);
  if (frac <= 0.002) return;
  const gone = st.goneAt == null ? 0 : smooth01(st.goneAt, st.goneAt + 0.8, t);
  if (gone >= 1) return;
  const pale = st.paleAt == null ? 0 : smooth01(st.paleAt, st.paleAt + 0.9, t);
  const n = Math.max(2, Math.round(frac * (P.pts.length - 1)) + 1), step = P.step, vis = (n - 1) * step;
  const growing = t >= st.t0 && frac < (st.upto == null ? 1 : st.upto) - 1e-4;
  const open = frac < 0.999 || st.blunt;
  const X = new Float32Array(n), Y = new Float32Array(n), NX = new Float32Array(n), NY = new Float32Array(n), W = new Float32Array(n), HO = new Float32Array(n);
  const shuttle = 2.2 * Math.sin(time * 0.45);
  for (let i = 0; i < n; i++) {
    const p = P.pts[i]; X[i] = M.ox + p[0] * (M.sx || M.s); Y[i] = M.oy + p[1] * (M.sy || M.s);
    const s = i * step, u = s / P.len;
    let w = st.w0 + (st.w1 - st.w0) * u;
    w *= 1 + 0.5 * Math.exp(-s / 1.6) * (st.root == null ? 1 : st.root);
    w *= 1 + 0.1 * Math.sin(s * 1.3 + P.seed) + 0.05 * Math.sin(s * 3.7 + P.seed * 1.7);
    w *= 1 + 0.08 * Math.sin(s * 0.55 - shuttle);
    if (open) w *= Math.min(1, 0.32 + (vis - s) / 3.2);
    W[i] = Math.max(w * M.s, st.minPx || 1.4);
  }
  for (let i = 0; i < n; i++) {
    const a = Math.max(0, i - 1), b = Math.min(n - 1, i + 1);
    let tx = X[b] - X[a], ty = Y[b] - Y[a]; const l = Math.hypot(tx, ty) || 1; tx /= l; ty /= l;
    NX[i] = -ty; NY[i] = tx;
    HO[i] = (NX[i] * -0.55 + NY[i] * -0.62) * 0.2 * W[i]; // highlight leans towards the light, upper left
  }
  const m = st.mat || MAT.mould, A = (st.alpha == null ? 1 : st.alpha) * (1 - gone);
  const hairs = () => {
    for (const h of P.hairs) {
      const i = Math.floor(h.u * (P.pts.length - 1)); if (i >= n - 2) continue;
      const grow = clamp01((vis - i * step) / 4); if (grow <= 0) continue;
      const hx = NX[i] * h.side, hy = NY[i] * h.side, tx = NY[i], ty = -NX[i];
      const ca = Math.cos(h.ang), sa = Math.sin(h.ang), L = h.len * M.s * grow;
      const dx = hx * sa + tx * ca, dy = hy * sa + ty * ca;
      const x0 = X[i] + hx * W[i] * 0.3, y0 = Y[i] + hy * W[i] * 0.3;
      c.beginPath(); c.moveTo(x0, y0);
      c.quadraticCurveTo(x0 + dx * L * 0.5 + hx * h.bend * L * 0.3, y0 + dy * L * 0.5 + hy * h.bend * L * 0.3, x0 + dx * L, y0 + dy * L);
      c.stroke();
    }
  };
  if (pale < 1) {
    c.globalAlpha = A * (1 - pale);
    c.lineCap = "round"; c.lineWidth = Math.max(0.8, 0.12 * M.s); c.strokeStyle = rgba(m.body, 0.42); hairs();
    c.fillStyle = rgba(m.rim, 0.3); ribbon(c, X, Y, NX, NY, W, 1, 1.1);
    c.fillStyle = rgba(m.body, 0.82); ribbon(c, X, Y, NX, NY, W, 1, 0);
    c.fillStyle = rgba(m.core, 0.5); ribbon(c, X, Y, NX, NY, W, 0.46, 0);
    c.fillStyle = rgba(m.hi, 0.5); ribbon(c, X, Y, NX, NY, W, 0.14, 0, HO);
    if (growing && n > 4) { // the fan at the growing edge
      const e = n - 1, hx = X[e] - X[e - 4], hy = Y[e] - Y[e - 4], h = Math.atan2(hy, hx);
      const amt = clamp01((t - st.t0) / 0.3);
      const g = c.createRadialGradient(X[e], Y[e], 0, X[e], Y[e], 2.2 * M.s);
      g.addColorStop(0, rgba(m.fan, 0.34 * amt)); g.addColorStop(1, rgba(m.fan, 0));
      c.fillStyle = g; c.beginPath(); c.arc(X[e], Y[e], 2.2 * M.s, 0, 6.2832); c.fill();
      c.strokeStyle = rgba(m.fan, 0.55 * amt); c.lineWidth = Math.max(0.7, 0.13 * M.s);
      const R = rng(P.seed + n);
      for (let a = -4; a <= 4; a++) {
        const ang = h + a * 0.19 + (R() - 0.5) * 0.12, L = (1.0 + 1.1 * R()) * M.s * (1 - Math.abs(a) * 0.08);
        const x0 = X[e] - Math.cos(h) * 0.5 * M.s, y0 = Y[e] - Math.sin(h) * 0.5 * M.s;
        c.beginPath(); c.moveTo(x0, y0); c.lineTo(x0 + Math.cos(ang) * L, y0 + Math.sin(ang) * L); c.stroke();
      }
    }
  }
  if (pale > 0) {
    c.globalAlpha = A * pale;
    const PM = st.paleMat || PALE;
    c.lineCap = 'round'; c.lineWidth = Math.max(0.7, 0.1 * M.s); c.strokeStyle = rgba(PM.rim, 0.22); hairs();
    c.fillStyle = rgba(PM.rim, 0.32); ribbon(c, X, Y, NX, NY, W, 0.82, 0.9);
    c.fillStyle = rgba(PM.body, 0.9); ribbon(c, X, Y, NX, NY, W, 0.82, 0);
  }
  c.globalAlpha = 1;
}

// nd: { p, r, t0, paleAt, goneAt, flash, mat }
function drawNode(c, nd, t, time, M) {
  if (t < nd.t0) return;
  const gone = nd.goneAt == null ? 0 : smooth01(nd.goneAt, nd.goneAt + 0.6, t);
  if (gone >= 1) return;
  const g = nd.t0 < -50 ? 1 : easeOutBack((t - nd.t0) / 0.7);
  const pale = nd.paleAt == null ? 0 : smooth01(nd.paleAt, nd.paleAt + 0.9, t);
  const x = M.ox + nd.p[0] * (M.sx || M.s), y = M.oy + nd.p[1] * (M.sy || M.s);
  const r = Math.max(2.5, nd.r * M.s * g * (1 + 0.035 * Math.sin(time * 1.1 + nd.p[0])));
  const m = nd.mat || MAT.mould;
  if (nd.flash && t - nd.t0 < 1.4 && t >= nd.t0) { // a fusion: one ring spreads and fades
    const u = (t - nd.t0) / 1.4;
    c.globalAlpha = (1 - u) * 0.7 * (1 - gone); c.strokeStyle = rgba(m.body, 1); c.lineWidth = Math.max(1.2, 0.3 * M.s);
    c.beginPath(); c.arc(x, y, r * (1.1 + 2.2 * u), 0, 6.2832); c.stroke();
  }
  if (pale < 1) {
    c.globalAlpha = (1 - pale) * (1 - gone);
    c.fillStyle = rgba(m.rim, 0.38); c.beginPath(); c.arc(x, y, r + 1.4, 0, 6.2832); c.fill();
    const gr = c.createRadialGradient(x - r * 0.25, y - r * 0.3, r * 0.05, x, y, r);
    gr.addColorStop(0, nd.mat ? rgba(m.hi, 1) : '#fff6c9'); gr.addColorStop(0.55, nd.mat ? rgba(m.body, 1) : '#e9c43c'); gr.addColorStop(1, nd.mat ? rgba(m.rim, 1) : '#b98a10');
    c.fillStyle = gr; c.beginPath(); c.arc(x, y, r, 0, 6.2832); c.fill();
  }
  if (pale > 0) {
    c.globalAlpha = pale * (1 - gone);
    c.fillStyle = 'rgb(214,209,193)'; c.strokeStyle = 'rgb(160,154,136)'; c.lineWidth = 1;
    c.beginPath(); c.arc(x, y, r * 0.92, 0, 6.2832); c.fill(); c.stroke();
  }
  c.globalAlpha = 1;
}
