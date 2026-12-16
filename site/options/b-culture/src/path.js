// path.js: set paths for the culture to follow. A path is a smooth curve through waypoints that
// wanders a little, the same way every visit. Units are 0..100 across the figure.

function rng(seed) { let a = seed >>> 0; return () => { a |= 0; a = (a + 0x6d2b79f5) | 0; let t = Math.imul(a ^ (a >>> 15), 1 | a); t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t; return ((t ^ (t >>> 14)) >>> 0) / 4294967296; }; }
const clamp01 = (x) => Math.min(1, Math.max(0, x));
const smooth01 = (a, b, x) => { const t = clamp01((x - a) / (b - a)); return t * t * (3 - 2 * t); };

function lay(way, seed, amp = 1, step = 0.5) {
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
  return { pts: out, step, len: L, seed };
}
