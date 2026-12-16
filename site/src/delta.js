// The river delta: a picture of a swarm, seen from high above the desert.
// One source splits into channels that never join again. Channels that dry up in the sand are
// attempts that did not arrive; the ones that reach the sea carry water. One is traced back to the source.
// Geometry is made once in unit coordinates (u across, v down to the sea at v = 1).

function rng(seed) {
  let s = seed >>> 0;
  return () => {
    s = (s + 0x6d2b79f5) >>> 0;
    let t = s;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

// a cubic curve from a to d, leaving a along da and arriving at d along dd, with a gentle meander
function reach(a, da, d, dd, w0, w1, meander, phase, n = 40) {
  const len = Math.hypot(d[0] - a[0], d[1] - a[1]);
  const b = [a[0] + da[0] * len * 0.38, a[1] + da[1] * len * 0.38];
  const c = [d[0] - dd[0] * len * 0.38, d[1] - dd[1] * len * 0.38];
  const pts = [];
  for (let i = 0; i <= n; i++) {
    const t = i / n, s = 1 - t;
    let x = s * s * s * a[0] + 3 * s * s * t * b[0] + 3 * s * t * t * c[0] + t * t * t * d[0];
    let y = s * s * s * a[1] + 3 * s * s * t * b[1] + 3 * s * t * t * c[1] + t * t * t * d[1];
    // tangent, for the meander across it
    const tx = 3 * s * s * (b[0] - a[0]) + 6 * s * t * (c[0] - b[0]) + 3 * t * t * (d[0] - c[0]);
    const ty = 3 * s * s * (b[1] - a[1]) + 6 * s * t * (c[1] - b[1]) + 3 * t * t * (d[1] - c[1]);
    const tl = Math.hypot(tx, ty) || 1;
    const m = meander * Math.sin(Math.PI * t) * Math.sin(t * 7.5 + phase);
    x += (-ty / tl) * m;
    y += (tx / tl) * m;
    pts.push([x, y, w0 + (w1 - w0) * t]);
  }
  return pts;
}

export function deltaTree(seed = 5) {
  const R = rng(seed);
  const chans = [];
  function grow(p, dir, w, lo, hi, depth, parent) {
    const left = 1 - p[1];
    const last = depth >= 4 || hi - lo < 0.07 || left < 0.16;
    const dryNow = depth >= 2 && R() < 0.22 && parent; // this whole channel is an attempt that dries out
    const span = dryNow ? 0.07 + R() * 0.12 : last ? left + 0.03 : Math.min(left, 0.14 + R() * 0.1);
    const end = [lo + (hi - lo) * (0.3 + 0.4 * R()), Math.min(p[1] + span, 1.03)];
    const ed = [(end[0] - p[0]) * 0.35, 1];
    const el = Math.hypot(ed[0], ed[1]);
    const endDir = [ed[0] / el, ed[1] / el];
    const wEnd = dryNow ? w * 0.15 : w * 0.92;
    const pts = reach(p, dir, end, endDir, w, wEnd, 0.012 + 0.02 * w, R() * 6.28);
    const c = { pts, parent, dry: dryNow, arrived: !dryNow && end[1] >= 1, traced: false };
    chans.push(c);
    if (dryNow || c.arrived) return c;
    const n = hi - lo > 0.22 && R() < 0.35 ? 3 : 2;
    const cuts = [lo];
    for (let k = 1; k < n; k++) cuts.push(lo + ((hi - lo) * k) / n + (R() - 0.5) * (hi - lo) * 0.15);
    cuts.push(hi);
    for (let k = 0; k < n; k++) grow(end, endDir, w * (n === 3 ? 0.62 : 0.72), cuts[k], cuts[k + 1], depth + 1, c);
    return c;
  }
  grow([0.5, 0], [0, 1], 1, 0.03, 0.97, 0, null);
  // the traced path: an arrival right of centre, back to the source
  const ends = chans.filter((c) => c.arrived);
  ends.sort((a, b) => Math.abs(a.pts.at(-1)[0] - 0.66) - Math.abs(b.pts.at(-1)[0] - 0.66));
  const forks = [];
  for (let c = ends[0]; c; c = c.parent) {
    c.traced = true;
    if (c.parent) forks.push(c.pts[0]);
  }
  return { chans, forks, arrived: ends.length, dry: chans.filter((c) => c.dry).length };
}

// Strokes the tree into a 2D context. `map(u, v)` gives canvas pixels; `wpx` is the source's width in pixels.
// 'data' (for the shader): R = water, G = dry channel, B = the traced path. Added together on black.
// 'paint': a finished still picture, for pages without WebGL.
export function drawDelta(ctx, tree, map, wpx, mode, upper) {
  ctx.lineCap = 'round';
  ctx.lineJoin = 'round';
  const stroke = (pts, width, style, fade) => {
    ctx.strokeStyle = style;
    for (let i = 1; i < pts.length; i++) {
      const [u0, v0, w0] = pts[i - 1], [u1, v1, w1] = pts[i];
      const a = map(u0, v0), b = map(u1, v1);
      ctx.globalAlpha = fade ? Math.max(0, 1 - i / pts.length) ** 0.7 : 1;
      ctx.lineWidth = Math.max(0.5, width((w0 + w1) / 2));
      ctx.beginPath();
      ctx.moveTo(a[0], a[1]);
      ctx.lineTo(b[0], b[1]);
      ctx.stroke();
    }
    ctx.globalAlpha = 1;
  };
  const wet = tree.chans.filter((c) => !c.dry);
  const dry = tree.chans.filter((c) => c.dry);
  const traced = tree.chans.filter((c) => c.traced);
  if (upper) {
    wet.unshift({ pts: upper });
    traced.unshift({ pts: upper });
  }
  if (mode === 'data') {
    ctx.globalCompositeOperation = 'lighter';
    for (const c of wet) stroke(c.pts, (w) => w * wpx, '#f00');
    for (const c of dry) stroke(c.pts, (w) => w * wpx * 1.4 + 1, '#0f0', true);
    for (const c of traced) stroke(c.pts, (w) => w * wpx * 0.45 + 0.8, '#00f');
    ctx.globalCompositeOperation = 'source-over';
    return;
  }
  for (const c of dry) stroke(c.pts, (w) => w * wpx * 1.4 + 1, 'rgba(250,232,200,.8)', true);
  for (const c of wet) stroke(c.pts, (w) => w * wpx + 6, 'rgba(120,85,50,.35)');
  for (const c of wet) stroke(c.pts, (w) => w * wpx, '#2f6f86');
  for (const c of traced) stroke(c.pts, (w) => w * wpx * 0.45 + 0.8, '#9fe3dc');
}

// a still picture of the delta for pages without WebGL
export function paintDeltaStatic(canvas) {
  const box = canvas.parentElement.getBoundingClientRect();
  const dpr = Math.min(2, devicePixelRatio || 1);
  const w = Math.max(1, Math.round(box.width)), h = Math.max(1, Math.round(box.height));
  canvas.width = w * dpr;
  canvas.height = h * dpr;
  const ctx = canvas.getContext('2d');
  ctx.scale(dpr, dpr);
  const sea = h * SEA;
  ctx.fillStyle = '#dcb27f';
  ctx.fillRect(0, 0, w, sea);
  ctx.fillStyle = '#9fb7bf';
  ctx.fillRect(0, sea, w, h - sea);
  drawDelta(ctx, deltaTree(), (u, v) => [u * w, v * sea], w < 500 ? 9 : 14, 'paint');
}

// share of the delta figure's height above the sea
export const SEA = 0.86;
