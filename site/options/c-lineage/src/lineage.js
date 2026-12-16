// Lineage: one growth rule, a few settings, a family that descends from one ancestor.
// Everything on the page is drawn by this file into 2D canvases, with one shared frame loop.
(() => {
'use strict';
const RM = matchMedia('(prefers-reduced-motion: reduce)').matches;
const D2R = Math.PI / 180;
const COL = {
  green: '#1d4a3c', wash: '79,138,110', sap: '126,166,92', blue: '#24427a', blueRGB: '36,66,122',
  stain: '#b3125f', stainRGB: '179,18,95', ink: '#142b27', faintRGB: '61,87,82', ground: '#e5eeec',
};
const MONO = '"Spline Mono", ui-monospace, monospace';
const SERIF = 'Newsreader, Georgia, serif';

// ---------- randomness ----------
function rng(seed) {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6D2B79F5) | 0;
    let t = Math.imul(a ^ (a >>> 15), 1 | a);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}
const VISIT = (Date.now() ^ (Math.random() * 1e9)) >>> 0;

// ---------- the rule: ten settings ----------
const GENES = [
  { k: 'curl', name: 'stem curl', short: 'curl', min: -15, max: 15, step: 5, fmt: (v) => `${v > 0 ? '+' : ''}${v}°` },
  { k: 'angle', name: 'shoot angle', short: 'angle', min: 20, max: 76, step: 8, fmt: (v) => `${v}°` },
  { k: 'side', name: 'shoot length', short: 'length', min: 40, max: 120, step: 16, fmt: (v) => `${v}%` },
  { k: 'axis', name: 'stem', short: 'stem', min: 8, max: 16, step: 2, fmt: (v) => `${v} nodes` },
  { k: 'order', name: 'branching', short: 'branching', min: 1, max: 3, step: 1, fmt: (v) => `${v} level${v > 1 ? 's' : ''}` },
  { k: 'secund', name: 'one-sided', short: 'one-sided', min: 0, max: 1, step: 1, fmt: (v) => (v ? 'yes' : 'no') },
  { k: 'leaf', name: 'leaflets', short: 'leaflets', min: 0, max: 4, step: 2, fmt: (v) => `${v} a node` },
  { k: 'tip', name: 'tip', short: 'tip', values: ['bud', 'coil', 'pod', 'whorl'], fmt: (v) => v },
  { k: 'beads', name: 'beads', short: 'beads', min: 0, max: 2, step: 1, fmt: (v) => ['none', 'sparse', 'dense'][v] },
  { k: 'sway', name: 'sway', short: 'sway', min: -12, max: 12, step: 4, fmt: (v) => `${v > 0 ? '+' : ''}${v}°` },
];
const GK = Object.fromEntries(GENES.map((g) => [g.k, g]));
const ANCESTOR = { curl: 0, angle: 44, side: 72, axis: 10, order: 1, secund: 0, leaf: 0, tip: 'bud', beads: 0, sway: 0 };
const TOGGLES = new Set(['leaf', 'beads', 'secund']);

function mutate(g, r) {
  const c = { ...g };
  const gene = GENES[Math.floor(r() * GENES.length)];
  if (gene.values) {
    const o = gene.values.filter((v) => v !== c[gene.k]);
    c[gene.k] = o[Math.floor(r() * o.length)];
  } else {
    const d = r() < 0.5 ? -1 : 1;
    let v = c[gene.k] + d * gene.step;
    if (v < gene.min || v > gene.max) v = c[gene.k] - d * gene.step;
    c[gene.k] = v;
  }
  return { genome: c, k: gene.k, from: g[gene.k], to: c[gene.k] };
}
// '+', '−' or '~', then the setting, then the values
function change(k, a, b) {
  const g = GK[k];
  if (TOGGLES.has(k) && !a) return { op: '+', name: g.name, val: k === 'secund' ? '' : g.fmt(b) };
  if (TOGGLES.has(k) && !b) return { op: '−', name: g.name, val: '' };
  return { op: '~', name: g.name, val: `${g.fmt(a)} → ${g.fmt(b)}` };
}
const shortChange = (k, a, b) => { const c = change(k, a, b); return `${c.op}${GK[k].short}`; };

// ---------- growing a form from a genome ----------
function grow(g) {
  const els = [];
  let tmax = 0;
  const L0 = 0.1;
  const angle = g.angle * D2R, curl = g.curl * D2R, sway = g.sway * D2R;
  const push = (e) => { els.push(e); if (e.t1 > tmax) tmax = e.t1; };
  // turn applies from segment `from` on; before that the axis bends by `base` only
  function walk(id, x, y, a, n, len, order, w0, turn, firstTurn, depsFirst, deps, t, from = 1, base = 0) {
    for (let i = 0; i < n; i++) {
      const tr = i === 0 ? firstTurn : i >= from ? turn : base;
      a += tr;
      const nx = x + Math.cos(a) * len, ny = y + Math.sin(a) * len;
      const w = w0 * Math.pow(0.9, i);
      push({ id: `${id}.${i}`, k: 's', deps: i === 0 ? depsFirst : deps, ax: x, ay: y, bx: nx, by: ny, w, t0: t, t1: t + 1, d: [tr, len, w] });
      if (order === 0 && i >= 1 && i < n - 1) {
        const s = g.secund ? 1 : (i % 2 ? 1 : -1);
        const sl = g.side / 100 * (1 - (i / n) * 0.55);
        const bn = Math.max(2, Math.round(7 * sl));
        walk(`${id}.${i}${s > 0 ? 'R' : 'L'}`, nx, ny, a, bn, L0 * 0.78, 1, w * 0.62, -s * 3.5 * D2R + sway, s * angle,
          ['angle', 'secund'], ['side', 'sway'], t + 1, Math.ceil(bn / 2), -s * 3.5 * D2R);
      } else if (order >= 1 && order < g.order && i % 2 === 1 && i < n - 1) {
        const s = (i >> 1) % 2 ? 1 : -1;
        walk(`${id}.${i}${s > 0 ? 'r' : 'l'}`, nx, ny, a, Math.max(2, Math.round(n * 0.55)), len * 0.8, order + 1, w * 0.7,
          -s * 6 * D2R + sway, s * angle * 0.85, ['order', 'angle'], ['order', 'side', 'sway'], t + 1, 1, 0);
      }
      if (g.leaf && order <= 1 && i >= 1) {
        for (let k = 0; k < g.leaf; k++) {
          const sd = k % 2 ? 1 : -1;
          const fa = sd * (0.6 + 0.45 * (k >> 1));
          const ll = len * (order ? 0.42 : 0.55);
          push({ id: `${id}.${i}f${k}`, k: 'f', deps: ['leaf'], ax: nx, ay: ny, bx: nx + Math.cos(a + fa) * ll, by: ny + Math.sin(a + fa) * ll,
            w: 0.5, t0: t + 0.6, t1: t + 1.5, d: [fa, ll] });
        }
      }
      if (g.beads && i % (3 - g.beads) === 0) {
        push({ id: `${id}.${i}b`, k: 'b', deps: ['beads'], x: (x + nx) / 2, y: (y + ny) / 2, r: 0.006 + w * 0.0035, t0: t + 0.4, t1: t + 1.2, d: [w] });
      }
      x = nx; y = ny; t += 1; len *= 0.965;
    }
    const size = order === 0 ? 0.05 : order === 1 ? 0.034 : 0.026;
    push({ id: `${id}.tip`, k: 't', deps: ['tip'], x, y, a, size, form: g.tip, t0: t, t1: t + 1.8, d: [g.tip, size] });
  }
  walk('m', 0, 0, Math.PI / 2, g.axis, L0, 0, 2.6, curl * 1.6, 0, ['curl', 'axis'], ['curl', 'axis'], 0, Math.floor(g.axis * 0.55), 0);
  let x0 = 0, x1 = 0, y1 = 0;
  for (const e of els) {
    const xs = e.k === 's' || e.k === 'f' ? [e.ax, e.bx] : [e.x];
    const ys = e.k === 's' || e.k === 'f' ? [e.ay, e.by] : [e.y];
    for (const v of xs) { x0 = Math.min(x0, v); x1 = Math.max(x1, v); }
    for (const v of ys) y1 = Math.max(y1, v);
  }
  return { els, tmax, map: new Map(els.map((e) => [e.id, e])), box: { x0, x1, y1 } };
}
const same = (a, b) => a.length === b.length && a.every((v, i) => (typeof v === 'number' ? Math.abs(v - b[i]) < 1e-9 : v === b[i]));
// what differs between two grown forms: added or changed parts in B, removed parts of A
function diff(A, B) {
  const st = new Map();
  for (const e of B.els) {
    const o = A.map.get(e.id);
    if (!o) st.set(e.id, 'add'); else if (!same(o.d, e.d)) st.set(e.id, 'chg');
  }
  const del = new Set();
  for (const e of A.els) if (!B.map.has(e.id)) del.add(e.id);
  return { st, del };
}
function netChanges(a, b) {
  const out = [];
  for (const g of GENES) if (a[g.k] !== b[g.k]) out.push({ k: g.k, ...change(g.k, a[g.k], b[g.k]) });
  return out;
}
function anchorFor(k, P, ids) {
  let sx = 0, sy = 0, n = 0;
  for (const id of ids) {
    const e = P.map.get(id);
    if (!e || !e.deps.includes(k)) continue;
    if (e.k === 's' || e.k === 'f') { sx += (e.ax + e.bx) / 2; sy += (e.ay + e.by) / 2; } else { sx += e.x; sy += e.y; }
    n++;
  }
  return n ? { x: sx / n, y: sy / n } : null;
}

// ---------- drawing a form ----------
const clamp01 = (v) => (v < 0 ? 0 : v > 1 ? 1 : v);
function drawTip(ctx, x, y, a, r, form, fill, stroke, lw) {
  ctx.save();
  ctx.translate(x, y); ctx.rotate(a);
  ctx.lineWidth = lw; ctx.strokeStyle = stroke; ctx.fillStyle = fill;
  ctx.beginPath();
  if (form === 'bud') {
    ctx.ellipse(r * 0.95, 0, r, r * 0.52, 0, 0, Math.PI * 2);
    ctx.fill(); ctx.stroke();
  } else if (form === 'pod') {
    ctx.ellipse(r * 1.35, 0, r * 1.4, r * 0.5, 0, 0, Math.PI * 2);
    ctx.fill(); ctx.stroke();
    ctx.fillStyle = stroke;
    ctx.beginPath();
    for (const sx of [0.6, 1.35, 2.1]) { ctx.moveTo(r * sx + r * 0.15, 0); ctx.arc(r * sx, 0, r * 0.15, 0, Math.PI * 2); }
    ctx.fill();
  } else if (form === 'coil') {
    const R = r * 1.15;
    ctx.arc(R * 0.85, 0, R * 0.8, 0, Math.PI * 2);
    ctx.fill();
    ctx.beginPath();
    for (let i = 0; i <= 40; i++) {
      const th = (i / 40) * Math.PI * 3.4;
      const rr = R * Math.exp(-0.2 * th);
      const px = R + Math.cos(Math.PI + th) * rr, py = Math.sin(Math.PI + th) * rr;
      i ? ctx.lineTo(px, py) : ctx.moveTo(px, py);
    }
    ctx.stroke();
  } else {
    // whorl: fine rays with a dot at each end
    for (let k = 0; k < 7; k++) {
      const an = -1.0 + (2.0 * k) / 6;
      ctx.moveTo(0, 0); ctx.lineTo(Math.cos(an) * r * 1.6, Math.sin(an) * r * 1.6);
    }
    ctx.stroke();
    ctx.fillStyle = stroke;
    ctx.beginPath();
    for (let k = 0; k < 7; k++) {
      const an = -1.0 + (2.0 * k) / 6;
      const px = Math.cos(an) * r * 1.6, py = Math.sin(an) * r * 1.6;
      ctx.moveTo(px + r * 0.13, py); ctx.arc(px, py, r * 0.13, 0, Math.PI * 2);
    }
    ctx.fill();
  }
  ctx.restore();
}

// o: x, y, s (px per unit), T (0..1), mode 'n' | 'd' (stain added/changed) | 'a' (stain removed),
//    st, del, q (quality), alpha
function drawPlant(ctx, P, o) {
  const tt = (o.T ?? 1) * P.tmax;
  const S = o.s, OX = o.x, OY = o.y;
  const lw = (w) => Math.max(0.4, (w * S) / 250);
  const prog = (e) => clamp01((tt - e.t0) / (e.t1 - e.t0));
  const mode = o.mode || 'n';
  const stained = (e) => (mode === 'd' ? o.st.has(e.id) : mode === 'a' ? o.del.has(e.id) : false);
  const plain = mode === 'n' ? COL.green : `rgba(${COL.faintRGB},0.62)`;
  const batches = new Map();
  const line = (key, style, w, dash, x1, y1, x2, y2) => {
    const kk = `${key}|${Math.round(w * 4) / 4}`;
    let b = batches.get(kk);
    if (!b) { b = { style, w: Math.round(w * 4) / 4 || 0.25, dash, p: new Path2D() }; batches.set(kk, b); }
    b.p.moveTo(x1, y1); b.p.lineTo(x2, y2);
  };
  const flush = () => {
    for (const b of batches.values()) {
      ctx.strokeStyle = b.style; ctx.lineWidth = b.w; ctx.setLineDash(b.dash ? [b.w * 2.5, b.w * 2.5] : []);
      ctx.stroke(b.p);
    }
    ctx.setLineDash([]);
    batches.clear();
  };
  ctx.lineCap = 'round'; ctx.lineJoin = 'round';
  // ink in water: a wide pale wash under every stem
  if (o.q > 0) {
    for (const e of P.els) {
      if (e.k !== 's') continue;
      const p = prog(e); if (!p) continue;
      const sn = stained(e);
      const style = sn ? `rgba(${COL.stainRGB},0.16)` : mode === 'n' ? `rgba(${COL.wash},0.13)` : `rgba(${COL.wash},0.07)`;
      line(sn ? 'ws' : 'w', style, Math.max(2, lw(e.w) * 5), false,
        OX + e.ax * S, OY + e.ay * S, OX + (e.ax + (e.bx - e.ax) * p) * S, OY + (e.ay + (e.by - e.ay) * p) * S);
    }
    flush();
  }
  for (const e of P.els) {
    if (e.k !== 's' && e.k !== 'f') continue;
    const p = prog(e); if (!p) continue;
    const sn = stained(e);
    const w = e.k === 'f' ? Math.max(0.4, S / 600) : lw(e.w);
    line(sn ? 'ss' : e.k, sn ? COL.stain : e.k === 'f' ? (mode === 'n' ? '#2f6b52' : plain) : plain, sn ? Math.max(w, 1) : w, sn && mode === 'a',
      OX + e.ax * S, OY + e.ay * S, OX + (e.ax + (e.bx - e.ax) * p) * S, OY + (e.ay + (e.by - e.ay) * p) * S);
  }
  flush();
  const dots = new Map();
  for (const e of P.els) {
    if (e.k !== 'b') continue;
    const p = prog(e); if (!p) continue;
    const sn = stained(e);
    const style = sn ? COL.stain : mode === 'n' ? COL.blue : `rgba(${COL.faintRGB},0.6)`;
    let d = dots.get(style); if (!d) { d = new Path2D(); dots.set(style, d); }
    const r = Math.max(0.7, e.r * S * p);
    d.moveTo(OX + e.x * S + r, OY + e.y * S); d.arc(OX + e.x * S, OY + e.y * S, r, 0, Math.PI * 2);
  }
  for (const [style, d] of dots) { ctx.fillStyle = style; ctx.fill(d); }
  for (const e of P.els) {
    if (e.k !== 't') continue;
    const p = prog(e); if (!p) continue;
    const sn = stained(e);
    const r = e.size * S * (0.25 + 0.75 * p);
    const fill = sn ? `rgba(${COL.stainRGB},0.2)` : mode === 'n' ? `rgba(${COL.sap},0.42)` : `rgba(${COL.faintRGB},0.1)`;
    const stroke = sn ? COL.stain : mode === 'n' ? (e.form === 'coil' || e.form === 'whorl' ? COL.blue : COL.green) : `rgba(${COL.faintRGB},0.7)`;
    if (sn && mode === 'a') ctx.setLineDash([2, 2]);
    drawTip(ctx, OX + e.x * S, OY + e.y * S, e.a, r, e.form, fill, stroke, Math.max(0.5, S / 420));
    ctx.setLineDash([]);
  }
}

// ---------- a family tree that reads as a river ----------
function makeLineage(seed, G, nLeaves, nExtinct) {
  const r = rng(seed);
  let uid = 0;
  const root = { id: uid++, gen: 0, genome: ANCESTOR, parent: null, kids: [], mut: null };
  const nodes = [root];
  const child = (p) => {
    const m = mutate(p.genome, r);
    const c = { id: uid++, gen: p.gen + 1, genome: m.genome, parent: p, kids: [], mut: m, mx: (r() - 0.5) };
    p.kids.push(c); nodes.push(c);
    return c;
  };
  const splits = Array(G + 1).fill(0);
  for (let i = 0; i < nLeaves - 1; i++) splits[1 + Math.floor(r() * (G - 2))]++;
  let carry = 0;
  const deaths = Array(G + 1).fill(0);
  for (let i = 0; i < nExtinct; i++) deaths[1 + Math.floor(r() * (G - 2))]++;
  let living = [root], dying = [];
  for (let gen = 1; gen <= G; gen++) {
    // each lineage splits in two at most once a generation; what cannot split now splits later
    const picks = new Array(living.length).fill(0);
    let want = splits[gen] + carry;
    if (gen === G) want = 0;
    const order = living.map((_, i) => i).sort(() => r() - 0.5);
    const n = Math.min(want, living.length);
    for (let s = 0; s < n; s++) picks[order[s]] = 1;
    carry = want - n;
    const next = [];
    living.forEach((L, i) => { for (let k = 0; k <= picks[i]; k++) next.push(child(L)); });
    const nd = [];
    for (const d of dying) if (d.left > 0) { const c = child(d); c.dead = true; c.left = d.left - 1; nd.push(c); }
    for (let s = 0; s < deaths[gen] && gen < G; s++) {
      const L = living[Math.floor(r() * living.length)];
      const c = child(L); c.dead = true; c.left = Math.floor(r() * 2); nd.push(c);
    }
    dying = nd;
    living = next;
  }
  // order: a lineage that dies is placed beside its living sibling, alternating sides
  for (const n of nodes) n.kids.sort((a, b) => (a.dead ? (a.id % 2 ? -1 : 1) : 0) - (b.dead ? (b.id % 2 ? -1 : 1) : 0));
  const terms = [];
  (function dfs(n) { if (!n.kids.length) terms.push(n); else n.kids.forEach(dfs); })(root);
  const wOf = (t) => (t.dead ? 0.42 : 1);
  const total = terms.reduce((s, t) => s + wOf(t), 0);
  let acc = 0;
  for (const t of terms) { t.x = (acc + wOf(t) / 2) / total; acc += wOf(t); }
  (function place(n) {
    if (!n.kids.length) { n.leaves = n.dead ? 0 : 1; return; }
    n.kids.forEach(place);
    n.leaves = n.kids.reduce((s, k) => s + k.leaves, 0);
    const live = n.kids.filter((k) => k.leaves > 0);
    const use = live.length ? live : n.kids;
    n.x = use.reduce((s, k) => s + k.x * Math.max(1, k.leaves), 0) / use.reduce((s, k) => s + Math.max(1, k.leaves), 0);
  })(root);
  // dead chains keep the x of their own end
  for (const n of nodes) if (n.dead && n.kids.length) { let e = n; while (e.kids.length) e = e.kids[0]; n.x = e.x; }
  const leaves = terms.filter((t) => !t.dead && t.gen === G);
  // a hidden goal; the descendant nearest to it arrives
  const goal = { ...ANCESTOR };
  let g2 = ANCESTOR; for (let i = 0; i < G; i++) g2 = mutate(g2, r).genome;
  Object.assign(goal, g2);
  const dist = (g) => GENES.reduce((s, ge) => s + (ge.values ? (g[ge.k] === goal[ge.k] ? 0 : 1) : Math.abs(g[ge.k] - goal[ge.k]) / ge.step), 0);
  let best = leaves[0];
  for (const l of leaves) if (dist(l.genome) < dist(best.genome)) best = l;
  best.arrived = true;
  leaves.forEach((l, i) => { l.num = i + 1; });
  return { root, nodes, leaves, terms, G, arrived: best };
}
const pathOf = (n) => { const p = []; while (n) { p.push(n); n = n.parent; } return p.reverse(); };

// ---------- the frame loop ----------
const figs = [];
let raf = 0, quality = 2, lastT = 0;
const frameLog = [];
window.__frames = frameLog;
const dprFor = () => Math.min(window.devicePixelRatio || 1, quality === 2 ? 2 : quality === 1 ? 1.4 : 1);
function loop(now) {
  raf = 0;
  let busy = false;
  for (const f of figs) if (f.visible && f.frame(now)) busy = true;
  if (lastT) {
    const dt = now - lastT;
    frameLog.push(dt);
    if (frameLog.length > 600) frameLog.shift();
    // detail drops by itself when frames are slow
    const recent = frameLog.slice(-45);
    if (recent.length === 45 && quality > 0) {
      const avg = recent.reduce((s, v) => s + v, 0) / recent.length;
      if (avg > 30) { quality--; frameLog.length = 0; figs.forEach((f) => f.resize()); }
    }
  }
  lastT = busy ? now : 0;
  if (busy) raf = requestAnimationFrame(loop);
}
const kick = () => { if (!raf) raf = requestAnimationFrame(loop); };
const io = new IntersectionObserver((ents) => {
  for (const en of ents) {
    const f = figs.find((x) => x.el === en.target);
    if (!f) continue;
    f.visible = en.isIntersecting;
    if (f.visible) { f.start(); kick(); }
  }
}, { rootMargin: '80px' });
function register(f) { figs.push(f); io.observe(f.el); }

class CanvasFig {
  constructor(el) {
    this.el = el;
    this.cv = el.querySelector('canvas');
    this.ctx = this.cv.getContext('2d');
    this.visible = false; this.t0 = 0; this.dirty = true;
  }
  start() { if (!this.t0) this.t0 = performance.now(); }
  resize() {
    const r = this.el.getBoundingClientRect();
    this.W = Math.max(10, r.width); this.H = Math.max(10, this.heightFor(this.W));
    this.cv.style.height = `${this.H}px`;
    const dpr = dprFor();
    this.dpr = dpr;
    this.cv.width = Math.round(this.W * dpr); this.cv.height = Math.round(this.H * dpr);
    this.layout();
    this.cache = null; this.dirty = true;
    kick();
  }
  heightFor() { return this.el.getBoundingClientRect().height; }
  layout() {}
  begin() {
    const c = this.ctx;
    c.setTransform(this.dpr, 0, 0, this.dpr, 0, 0);
    c.clearRect(0, 0, this.W, this.H);
    return c;
  }
}

// river + specimens
class LineageFig extends CanvasFig {
  constructor(el, cfg) {
    super(el);
    this.cfg = cfg;
    this.L = makeLineage(cfg.seed, cfg.G, cfg.leaves, cfg.extinct);
    for (const n of this.L.nodes) n.plant = null;
    for (const l of this.L.leaves) l.plant = grow(l.genome);
    this.hover = null; this.sel = cfg.select ? this.L.arrived : null;
    this.traceStart = 0;
    this.resize();
    if (cfg.interactive) this.bind();
  }
  heightFor(W) {
    const c = this.cfg;
    const n = this.L.leaves.length;
    this.slot = W / (n + this.L.terms.filter((t) => t.dead).length * 0.42);
    this.s = Math.min(c.maxScale, this.slot * c.scaleK);
    this.specH = this.s * 1.15;
    this.rowH = c.rowH(W);
    this.padTop = c.padTop;
    this.leafY = this.padTop + this.rowH * (this.L.G + 0.9);
    this.seaY = this.leafY + this.specH + 14;
    this.arrS = this.s * (c.arrK || 1.25);
    return this.seaY + this.arrS * 1.1 + 18;
  }
  nx(n) { const m = Math.max(18, this.s * 0.45); return m + n.x * (this.W - 2 * m); }
  ny(n) { return this.genY(n.gen); }
  genY(g) { return this.padTop + this.rowH * (g + (g > 0 ? 0.9 : 0)); }
  layout() {
    // each edge sampled once into points with a slow meander, so channels never look drawn with a ruler
    const W = this.W;
    for (const n of this.L.nodes) {
      if (!n.parent) continue;
      const p = n.parent;
      const x0 = this.nx(p), y0 = this.ny(p), x1 = this.nx(n), y1 = this.ny(n);
      const pts = [];
      const K = 18, amp = n.mx * this.rowH * 0.3;
      for (let i = 0; i <= K; i++) {
        const t = i / K, u = 1 - t;
        const cy0 = y0 + (y1 - y0) * 0.6, cy1 = y1 - (y1 - y0) * 0.6;
        const x = u * u * u * x0 + 3 * u * u * t * x0 + 3 * u * t * t * x1 + t * t * t * x1 + Math.pow(Math.sin(t * Math.PI), 2) * amp;
        const y = u * u * u * y0 + 3 * u * u * t * cy0 + 3 * u * t * t * cy1 + t * t * t * y1;
        pts.push([x, y]);
      }
      n.pts = pts;
      const wOf = (m) => (m.leaves ? 1.2 + Math.sqrt(m.leaves) * Math.min(4.2, W / 260) : 1.6);
      n.w0 = n.dead && !n.parent.dead ? wOf(n) : wOf(n) * 1.06;
      n.w1 = n.dead && !n.kids.length ? 0 : wOf(n);
    }
    // arrived channel runs on into the sea
    const a = this.L.arrived;
    const ax = this.nx(a);
    a.seaPts = [];
    for (let i = 0; i <= 12; i++) { const t = i / 12; a.seaPts.push([ax + Math.sin(t * Math.PI) * 3, this.leafY + (this.seaY - this.leafY) * t]); }
    if (this.btns) this.placeButtons();
  }
  ribbon(c, pts, w0, w1, frac, style) {
    const n = pts.length - 1;
    const m = Math.max(1, Math.round(n * frac));
    const L = [], R = [];
    for (let i = 0; i <= m; i++) {
      const [x, y] = pts[i];
      const [xa, ya] = pts[Math.max(0, i - 1)], [xb, yb] = pts[Math.min(n, i + 1)];
      let dx = xb - xa, dy = yb - ya; const len = Math.hypot(dx, dy) || 1; dx /= len; dy /= len;
      const t = i / n;
      const w = (w0 + (w1 - w0) * t) / 2;
      L.push([x - dy * w, y + dx * w]); R.push([x + dy * w, y - dx * w]);
    }
    c.beginPath();
    L.forEach(([x, y], i) => (i ? c.lineTo(x, y) : c.moveTo(x, y)));
    for (let i = R.length - 1; i >= 0; i--) c.lineTo(R[i][0], R[i][1]);
    c.closePath(); c.fillStyle = style; c.fill();
  }
  polyline(c, pts, frac, from = 0) {
    const n = pts.length - 1;
    const m = Math.round(n * frac);
    c.beginPath();
    for (let i = from; i <= m; i++) i === from ? c.moveTo(pts[i][0], pts[i][1]) : c.lineTo(pts[i][0], pts[i][1]);
  }
  drawStatic(c, T) {
    // T: seconds since start; river for the first 2.4s, then the forms grow
    const G = this.L.G;
    const rt = RM ? 99 : T / 2.2 * G;
    c.globalCompositeOperation = 'multiply';
    for (const n of this.L.nodes) {
      if (!n.pts) continue;
      const f = clamp01(rt - (n.gen - 1));
      if (!f) continue;
      this.ribbon(c, n.pts, n.w0, n.w1, f, n.dead ? `rgba(${COL.blueRGB},0.11)` : `rgba(${COL.blueRGB},0.17)`);
    }
    c.globalCompositeOperation = 'source-over';
    c.lineWidth = 0.7; c.strokeStyle = `rgba(${COL.blueRGB},0.55)`;
    for (const n of this.L.nodes) {
      if (!n.pts) continue;
      const f = clamp01(rt - (n.gen - 1)); if (!f) continue;
      this.polyline(c, n.pts, f); c.stroke();
      if (f === 1) {
        // the change made on this step: a short cross-stroke
        const [x, y] = n.pts[10], [xa, ya] = n.pts[9];
        let dx = x - xa, dy = y - ya; const l = Math.hypot(dx, dy) || 1; dx /= l; dy /= l;
        c.beginPath(); c.moveTo(x - dy * 3, y + dx * 3); c.lineTo(x + dy * 3, y - dx * 3); c.stroke();
      }
      if (n.dead && !n.kids.length && f === 1) {
        const [x, y] = n.pts[n.pts.length - 1];
        c.fillStyle = `rgba(${COL.faintRGB},0.9)`; c.font = `11px ${MONO}`; c.textAlign = 'center';
        c.fillText('†', x, y + 12);
      }
    }
    // source: a spring
    const sx = this.nx(this.L.root), sy = this.ny(this.L.root);
    c.strokeStyle = `rgba(${COL.blueRGB},0.7)`; c.lineWidth = 0.7;
    for (let k = 1; k <= 3; k++) { c.beginPath(); c.ellipse(sx, sy, 3 + k * 4, 1.5 + k * 1.8, 0, 0, Math.PI * 2); c.stroke(); }
    c.fillStyle = COL.blue; c.beginPath(); c.arc(sx, sy, 2.2, 0, Math.PI * 2); c.fill();
    // the sea: fine level lines
    c.strokeStyle = `rgba(${COL.blueRGB},0.28)`; c.lineWidth = 0.6;
    const seaF = clamp01(rt - G);
    if (seaF > 0) {
      for (let k = 0; k < 7; k++) {
        const y = this.seaY + 4 + k * Math.max(5, (this.H - this.seaY - 8) / 7);
        c.beginPath();
        for (let x = 0; x <= this.W * seaF; x += 8) { const yy = y + Math.sin(x * 0.045 + k * 1.7) * 0.9; x ? c.lineTo(x, yy) : c.moveTo(x, yy); }
        c.stroke();
      }
      const a = this.L.arrived;
      this.ribbon(c, a.seaPts, a.w1, a.w1 * 0.6, seaF, `rgba(${COL.blueRGB},0.1)`);
    }
    // the forms
    const gT = RM ? 1 : clamp01((T - 1.9) / 2.4);
    if (gT > 0) {
      for (const l of this.L.leaves) {
        const isA = l === this.L.arrived;
        const y = isA ? this.seaY : this.leafY;
        drawPlant(c, l.plant, { x: this.nx(l), y: y + 2, s: isA ? this.arrS : this.s, T: clamp01(gT * 1.15 - (l.num % 3) * 0.05), q: quality });
      }
    }
    return rt >= G + 1 && gT >= 1;
  }
  frame(now) {
    if (this.cache && !this.cfg.flow && !this.dirty) return false;
    const T = this.t0 ? (now - this.t0) / 1000 : 0;
    const c = this.begin();
    if (this.cache) c.drawImage(this.cache, 0, 0, this.W, this.H);
    else {
      const done = this.drawStatic(c, T);
      if (done) {
        const cc = document.createElement('canvas'); cc.width = this.cv.width; cc.height = this.cv.height;
        const x = cc.getContext('2d'); x.setTransform(this.dpr, 0, 0, this.dpr, 0, 0); this.drawStatic(x, 99);
        this.cache = cc;
      }
    }
    let busy = !this.cache;
    // flowing water: a slow dash along every live channel
    if (this.cache && !RM && quality > 0 && this.cfg.flow) {
      c.save(); c.setLineDash([1.5, 26]); c.lineDashOffset = -now / 45; c.strokeStyle = `rgba(${COL.blueRGB},0.3)`; c.lineWidth = 1.2;
      for (const n of this.L.nodes) if (n.pts && n.leaves) { this.polyline(c, n.pts, 1); c.stroke(); }
      c.restore();
      busy = true;
    }
    if (this.cache) busy = this.drawTrace(c, now) || busy;
    this.drawNumbers(c);
    this.dirty = busy;
    return busy;
  }
  drawNumbers(c) {
    if (!this.cfg.numbers || !this.cache) return;
    c.font = `500 10.5px ${MONO}`; c.textAlign = 'center';
    for (const l of this.L.leaves) {
      const on = l === this.sel;
      c.fillStyle = on ? COL.stain : `rgba(${COL.faintRGB},1)`;
      c.fillText(String(l.num), this.nx(l) + (l.x < 0.5 ? -9 : 9), this.leafY - 5);
    }
  }
  drawTrace(c, now) {
    const tr = (node, color, frac, labels) => {
      const path = pathOf(node);
      c.save();
      c.strokeStyle = color; c.lineWidth = 1.6; c.lineCap = 'round';
      // frac 0..1 from the tip back to the source
      const segs = path.slice(1).reverse();
      const total = segs.length;
      let left = frac * total;
      for (const n of segs) {
        const f = clamp01(left);
        left -= 1;
        if (!f) break;
        const pts = n.pts, k = pts.length - 1;
        c.beginPath();
        const from = Math.round(k * (1 - f));
        for (let i = from; i <= k; i++) i === from ? c.moveTo(pts[i][0], pts[i][1]) : c.lineTo(pts[i][0], pts[i][1]);
        c.stroke();
        if (f === 1) {
          const [x, y] = pts[10];
          c.fillStyle = color; c.beginPath(); c.arc(x, y, 2.3, 0, Math.PI * 2); c.fill();
          if (labels) {
            c.font = `10.5px ${MONO}`;
            const t = shortChange(n.mut.k, n.mut.from, n.mut.to);
            const right = x < this.W - 90;
            c.textAlign = right ? 'left' : 'right';
            c.fillStyle = COL.ground; c.globalAlpha = 0.85;
            const tw = c.measureText(t).width;
            c.fillRect(right ? x + 5 : x - 7 - tw, y - 8, tw + 3, 12);
            c.globalAlpha = 1; c.fillStyle = color;
            c.fillText(t, right ? x + 6 : x - 6, y + 1);
          }
        }
      }
      if (node.arrived && frac >= 1 && node.seaPts) { this.polyline(c, node.seaPts, 1); c.stroke(); }
      c.restore();
    };
    let busy = false;
    if (this.hover && this.hover !== this.sel) tr(this.hover, COL.blue, 1, false);
    const target = this.sel || (this.cfg.traceArrived ? this.L.arrived : null);
    if (target) {
      let f = 1;
      if (!RM && this.traceStart) { f = clamp01((now - this.traceStart) / 700); if (f < 1) busy = true; }
      else if (!RM && !this.traceStart) { this.traceStart = now; busy = true; f = 0; }
      tr(target, COL.stain, f, this.cfg.tickLabels && this.W > 560);
      // labels for the parts of the river
      if (this.cfg.notes && f >= 1) this.drawNotes(c);
    }
    return busy;
  }
  drawNotes(c) {
    c.font = `italic 13px ${SERIF}`; c.fillStyle = `rgba(${COL.faintRGB},1)`; c.textAlign = 'left';
    const sx = this.nx(this.L.root), sy = this.ny(this.L.root);
    c.fillText('source: the ancestor', sx + 18, sy + 4);
    const a = this.L.arrived;
    const ax = this.nx(a);
    const right = ax < this.W * 0.6;
    c.textAlign = right ? 'left' : 'right';
    c.fillStyle = COL.stain;
    c.fillText('arrived, and traced back', ax + (right ? 1 : -1) * (this.arrS * 0.55 + 8), this.seaY + 14);
    const dead = this.L.terms.find((t) => t.dead && t.pts && t.gen > 1);
    if (dead) {
      const [x, y] = dead.pts[dead.pts.length - 1];
      c.fillStyle = `rgba(${COL.faintRGB},1)`; c.textAlign = x < this.W / 2 ? 'left' : 'right';
      c.fillText('ended', x + (x < this.W / 2 ? 9 : -9), y + 12);
    }
  }
  bind() {
    const box = this.el;
    const nearest = (ev) => {
      const r = this.cv.getBoundingClientRect();
      const x = ev.clientX - r.left, y = ev.clientY - r.top;
      if (y < this.padTop + this.rowH * 0.5) return null;
      let best = null, bd = 1e9;
      for (const l of this.L.leaves) { const d = Math.abs(this.nx(l) - x); if (d < bd) { bd = d; best = l; } }
      return bd < this.slot * 0.8 ? best : null;
    };
    box.addEventListener('pointermove', (ev) => { const h = nearest(ev); if (h !== this.hover) { this.hover = h; this.dirty = true; kick(); } });
    box.addEventListener('pointerleave', () => { this.hover = null; this.dirty = true; kick(); });
    if (this.cfg.onSelect) {
      // keyboard and touch: one radio button per descendant
      const g = document.createElement('div');
      g.className = 'tips'; g.setAttribute('role', 'radiogroup'); g.setAttribute('aria-label', 'Choose a descendant to compare with the ancestor');
      this.btns = this.L.leaves.map((l) => {
        const b = document.createElement('button');
        b.type = 'button'; b.setAttribute('role', 'radio');
        const n = netChanges(ANCESTOR, l.genome).length;
        b.setAttribute('aria-label', `Descendant ${l.num}${l.arrived ? ', the one that arrived' : ''}: ${n} change${n === 1 ? '' : 's'} from the ancestor`);
        b.addEventListener('click', () => this.select(l, true));
        b.addEventListener('keydown', (ev) => {
          const i = this.L.leaves.indexOf(l);
          let j = -1;
          if (ev.key === 'ArrowRight' || ev.key === 'ArrowDown') j = (i + 1) % this.L.leaves.length;
          if (ev.key === 'ArrowLeft' || ev.key === 'ArrowUp') j = (i - 1 + this.L.leaves.length) % this.L.leaves.length;
          if (ev.key === 'Home') j = 0;
          if (ev.key === 'End') j = this.L.leaves.length - 1;
          if (j >= 0) { ev.preventDefault(); this.select(this.L.leaves[j], true); this.btns[j].focus(); }
        });
        g.appendChild(b);
        return b;
      });
      box.appendChild(g);
      this.placeButtons();
      this.select(this.sel, false);
    }
  }
  placeButtons() {
    if (!this.btns) return;
    this.L.leaves.forEach((l, i) => {
      const b = this.btns[i];
      const w = Math.max(44, this.slot * 0.92);
      const isA = l === this.L.arrived;
      const top = this.leafY - 18, h = (isA ? this.seaY + this.arrS : this.leafY + this.specH) - top;
      Object.assign(b.style, { left: `${this.nx(l) - w / 2}px`, top: `${top}px`, width: `${w}px`, height: `${h}px` });
    });
  }
  select(l, user) {
    this.sel = l;
    this.traceStart = 0; this.dirty = true;
    if (this.btns) this.btns.forEach((b, i) => { const on = this.L.leaves[i] === l; b.setAttribute('aria-checked', String(on)); b.tabIndex = on ? 0 : -1; });
    if (this.cfg.onSelect) this.cfg.onSelect(l, pathOf(l), user);
    kick();
  }
}

// the delta: the chosen descendant against the ancestor
class DeltaFig extends CanvasFig {
  constructor(el) {
    super(el);
    this.list = el.querySelector('.changes');
    this.head = el.querySelector('.dn-head');
    this.A = grow(ANCESTOR);
    this.stage = null;
    this.resize();
  }
  heightFor(W) {
    this.wide = false;
    this.sA = Math.min(150, W * 0.27);
    this.sB = Math.min(360, W * 0.6);
    return this.sB * 1.3 + 52;
  }
  layout() {
    this.ax = this.W * 0.15; this.ay = 44;
    this.bx = this.W * 0.62; this.by = 44;
  }
  show(leaf, path, animate) {
    this.leaf = leaf;
    this.path = path;
    this.stages = path.map((n) => ({ n, P: n === path[path.length - 1] ? leaf.plant : grow(n.genome) }));
    // the first time, wait for the family to grow before stepping through the generations
    this.pending = !animate && !RM && !this.t0;
    this.showStart = animate && !RM ? performance.now() + 650 : 0;
    this.k = this.showStart || this.pending ? 0 : path.length - 1;
    this.renderList(this.k);
    this.dirty = true;
    kick();
  }
  start() {
    if (!this.t0) this.t0 = performance.now();
    if (this.pending) { this.pending = false; this.showStart = performance.now() + 4600; this.dirty = true; }
  }
  renderList(k) {
    const g = this.path[k].genome;
    const ch = netChanges(ANCESTOR, g);
    const l = this.leaf;
    const final = k === this.path.length - 1;
    this.head.innerHTML = `<span class="dn-n">Descendant ${l.num}</span>${l.arrived ? ' <span class="dn-arr">arrived</span>' : ''}<br><span class="dn-sub">${final ? `generation ${k}, against the ancestor` : `generation ${k} of ${this.path.length - 1}`}</span>`;
    this.list.innerHTML = ch.length
      ? ch.map((c, i) => `<li data-k="${c.k}"><span class="op">${c.op === '−' ? '&minus;' : c.op}</span><span class="nm">${c.name}</span>${c.val ? ` <span class="val">${c.val}</span>` : ''}<b class="mk">${i + 1}</b></li>`).join('')
      : '<li class="none">No net change yet</li>';
    this.changes = ch;
  }
  frame(now) {
    if (!this.stages || (!this.dirty && !this.showStart)) return false;
    let busy = false;
    if (this.showStart) {
      const k = Math.min(this.path.length - 1, Math.max(0, Math.floor((now - this.showStart) / 360)));
      if (k !== this.k) { this.k = k; this.renderList(k); }
      if (now - this.showStart < this.path.length * 360) busy = true;
      else this.showStart = 0;
    }
    this.dirty = busy;
    const c = this.begin();
    const B = this.stages[this.k].P;
    const d = diff(this.A, B);
    // fine ruled ground for the plate
    c.strokeStyle = 'rgba(61,87,82,0.14)'; c.lineWidth = 0.5;
    const step = 24;
    for (let y = 30; y < this.H - 6; y += step) { c.beginPath(); c.moveTo(4, y); c.lineTo(this.W - 4, y); c.stroke(); }
    drawPlant(c, this.A, { x: this.ax, y: this.ay, s: this.sA, mode: 'a', st: d.st, del: d.del, q: quality });
    drawPlant(c, B, { x: this.bx, y: this.by, s: this.sB, mode: 'd', st: d.st, del: d.del, q: quality });
    c.font = `500 10.5px ${MONO}`; c.fillStyle = `rgba(${COL.faintRGB},1)`; c.textAlign = 'center';
    c.fillText('ANCESTOR', this.ax, this.ay - 22);
    c.fillStyle = COL.stain;
    c.fillText(`DESCENDANT ${this.leaf.num}`, this.bx, this.by - 22);
    c.fillStyle = COL.blue; c.beginPath(); c.arc(this.ax, this.ay - 2, 2, 0, 7); c.fill();
    c.fillStyle = COL.stain; c.beginPath(); c.arc(this.bx, this.by - 2, 2, 0, 7); c.fill();
    // numbered marks on the parts that changed, and leader lines to the notes
    const items = [...this.list.querySelectorAll('li[data-k]')];
    const cr = this.cv.getBoundingClientRect();
    const allB = [...d.st.keys()], allA = [...d.del];
    const placed = [];
    this.changes.forEach((ch, i) => {
      let p = anchorFor(ch.k, B, allB), ox = this.bx, oy = this.by, s = this.sB;
      if (!p) { p = anchorFor(ch.k, this.A, allA); ox = this.ax; oy = this.ay; s = this.sA; }
      if (!p) return;
      let px = ox + p.x * s, py = oy + p.y * s;
      // keep the numbered marks apart
      for (let tries = 0; tries < 8 && placed.some((q) => Math.hypot(q[0] - px, q[1] - py) < 16); tries++) { px += 13; py += 9; }
      placed.push([px, py]);
      const li = items[i];
      if (this.wide && li) {
        const r = li.getBoundingClientRect();
        const lx = r.left - cr.left - 8, ly = r.top - cr.top + r.height / 2;
        c.strokeStyle = `rgba(${COL.stainRGB},0.55)`; c.lineWidth = 0.6;
        c.beginPath(); c.moveTo(px, py); c.bezierCurveTo(px + (lx - px) * 0.5, py, lx - 30, ly, lx, ly); c.stroke();
      }
      c.fillStyle = COL.ground; c.strokeStyle = COL.stain; c.lineWidth = 0.8;
      c.beginPath(); c.arc(px, py, 7, 0, 7); c.fill(); c.stroke();
      c.fillStyle = COL.stain; c.font = `600 9.5px ${MONO}`; c.textAlign = 'center';
      c.fillText(String(i + 1), px, py + 3.3);
    });
    return busy;
  }
}

// one step of descent per principle: the part that changed is stained
class SeriesFig {
  constructor(els) {
    const r = rng(VISIT ^ 0x51ed);
    let g = ANCESTOR, P0 = grow(g);
    this.items = els.map((el) => {
      const m = mutate(g, r);
      const P = grow(m.genome);
      const it = { el, cv: el.querySelector('canvas'), P, d: diff(P0, P), m, t0: 0 };
      const lab = el.querySelector('.chg');
      if (lab) { const c = change(m.k, m.from, m.to); lab.textContent = `${c.op}${c.name}`; }
      g = m.genome; P0 = P;
      return it;
    });
    this.items.forEach((it) => {
      const f = { el: it.el, visible: false, start: () => { if (!it.t0) it.t0 = performance.now() + Math.random() * 300; }, resize: () => this.size(it), frame: (now) => this.draw(it, now) };
      this.size(it);
      register(f);
    });
  }
  size(it) {
    const r = it.cv.getBoundingClientRect();
    const dpr = dprFor();
    it.W = r.width || 96; it.H = r.height || 120;
    it.cv.width = Math.round(it.W * dpr); it.cv.height = Math.round(it.H * dpr); it.dpr = dpr; it.done = false;
  }
  draw(it, now) {
    if (it.done) return false;
    const T = RM ? 1 : clamp01((now - it.t0) / 1800);
    const c = it.cv.getContext('2d');
    c.setTransform(it.dpr, 0, 0, it.dpr, 0, 0); c.clearRect(0, 0, it.W, it.H);
    const b = it.P.box;
    const s = Math.min((it.H - 10) / Math.max(0.6, b.y1), (it.W - 8) / Math.max(0.5, b.x1 - b.x0));
    drawPlant(c, it.P, { x: it.W / 2 - ((b.x0 + b.x1) / 2) * s, y: 5, s, T, q: quality, mode: T >= 1 ? 'd' : 'n', st: it.d.st, del: it.d.del });
    if (T >= 1) it.done = true;
    return !it.done;
  }
}

// the river in the margin: drawn as you read
function spine() {
  const svg = document.getElementById('spine');
  if (!svg) return;
  const path = svg.querySelector('path.main'), wash = svg.querySelector('path.wash');
  const r = rng(VISIT ^ 0xa11);
  let len = 0;
  function build() {
    const doc = document.documentElement;
    const top = document.getElementById('swarm').offsetTop - 40;
    const H = doc.scrollHeight;
    const gw = parseFloat(getComputedStyle(document.querySelector('.page')).paddingLeft) || 60;
    svg.setAttribute('width', gw); svg.setAttribute('height', H);
    svg.style.height = `${H}px`;
    const cx = gw * 0.45;
    let d = `M ${cx} ${top}`;
    let y = top;
    const nodes = [];
    while (y < H - 60) {
      const ny = y + 160 + r() * 140;
      const nx = cx + (r() - 0.5) * gw * 0.36;
      d += ` S ${nx} ${ny - 70}, ${nx} ${Math.min(ny, H - 40)}`;
      y = ny;
    }
    path.setAttribute('d', d); wash.setAttribute('d', d);
    len = path.getTotalLength();
    path.style.strokeDasharray = `${len}`;
    wash.style.strokeDasharray = `${len}`;
    // a small mark where each plate begins
    const g = svg.querySelector('g.marks');
    g.innerHTML = '';
    for (const s of document.querySelectorAll('[data-plate]')) {
      const ph = s.querySelector('.plate-head') || s;
      const yy = ph.getBoundingClientRect().top + window.scrollY;
      if (yy < top) continue;
      // nearest point on the path
      let lo = 0, hi = len;
      for (let i = 0; i < 22; i++) { const mid = (lo + hi) / 2; if (path.getPointAtLength(mid).y < yy) lo = mid; else hi = mid; }
      const p = path.getPointAtLength(lo);
      nodes.push(p);
      g.insertAdjacentHTML('beforeend', `<circle cx="${p.x}" cy="${p.y}" r="3.2"/><line x1="${p.x + 5}" y1="${p.y}" x2="${gw}" y2="${p.y}"/>`);
    }
    onScroll();
  }
  function onScroll() {
    const H = document.documentElement.scrollHeight;
    const vis = (window.scrollY + window.innerHeight * 0.75) / H;
    const shown = RM ? len : Math.min(len, len * Math.max(0, vis) * 1.02);
    path.style.strokeDashoffset = `${len - shown}`;
    wash.style.strokeDashoffset = `${len - shown}`;
  }
  build();
  addEventListener('scroll', onScroll, { passive: true });
  let to = 0;
  addEventListener('resize', () => { clearTimeout(to); to = setTimeout(build, 150); });
  return build;
}

// ---------- start ----------
async function main() {
  try { await document.fonts.ready; } catch (e) { /* fonts are optional */ }
  const hero = document.getElementById('hero');
  if (hero) {
    register(new LineageFig(hero, {
      seed: VISIT, G: 8, leaves: 11, extinct: 6, maxScale: 96, scaleK: 1.5, padTop: 26,
      rowH: (W) => (W < 600 ? 30 : 40), flow: true, traceArrived: true, notes: true, interactive: true, arrK: 1.8,
    }));
  }
  const dEl = document.getElementById('delta');
  const delta = dEl ? new DeltaFig(dEl) : null;
  if (delta) register(delta);
  const fam = document.getElementById('family');
  if (fam) {
    register(new LineageFig(fam, {
      seed: VISIT ^ 0x9e37, G: 6, leaves: 8, extinct: 4, maxScale: 128, scaleK: 1.02, padTop: 22,
      rowH: (W) => (W < 600 ? 30 : 44), flow: false, select: true, interactive: true, numbers: true, tickLabels: true, arrK: 1.12,
      onSelect: (leaf, path, user) => delta && delta.show(leaf, path, user),
    }));
  }
  const cells = [...document.querySelectorAll('.law .spec')];
  if (cells.length) new SeriesFig(cells);
  const rebuildSpine = spine();
  let to = 0;
  addEventListener('resize', () => {
    clearTimeout(to);
    to = setTimeout(() => { figs.forEach((f) => f.resize()); }, 120);
  });
  if (rebuildSpine) setTimeout(rebuildSpine, 400);
  kick();
}
main();
})();
