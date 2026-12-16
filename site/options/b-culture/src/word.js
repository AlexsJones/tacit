// word.js: scene 1, the life of a word.
// Strands are grown by a steering rule: a tip turns a little towards its next waypoint
// and wanders a little at random, so no two visits grow the same picture.
// Living strand, pale (turned away) strand and fused node are three channels of a
// small field, coloured on the CPU and drawn into a 2D canvas.

function rng(seed) { let a = seed >>> 0; return () => { a |= 0; a = (a + 0x6d2b79f5) | 0; let t = Math.imul(a ^ (a >>> 15), 1 | a); t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t; return ((t ^ (t >>> 14)) >>> 0) / 4294967296; }; }
function growPath(way, seed, wander = 0.55, step = 0.0045) {
  const r = rng(seed); let [x, y] = way[0];
  let h = Math.atan2(way[1][1] - y, way[1][0] - x) + (r() - 0.5) * 0.8;
  const out = [[x, y]];
  for (let k = 1; k < way.length; k++) {
    const [tx, ty] = way[k]; let guard = 0;
    const last = k === way.length - 1;
    while (Math.hypot(tx - x, ty - y) > step * 1.5 && guard++ < 900) {
      let d = Math.atan2(ty - y, tx - x) - h; d = Math.atan2(Math.sin(d), Math.cos(d));
      const near = Math.hypot(tx - x, ty - y);
      h += d * (last && near < 0.06 ? 0.5 : 0.16) + (r() - 0.5) * wander * (last && near < 0.05 ? 0.2 : 1);
      x += Math.cos(h) * step; y += Math.sin(h) * step; out.push([x, y]);
    }
  }
  out.push(way[way.length - 1]);
  return out;
}
const smooth01 = (a, b, x) => { const t = Math.min(1, Math.max(0, (x - a) / (b - a))); return t * t * (3 - 2 * t); };

class WordScene {
  constructor(fig, canvas, labels, now) {
    this.fig = fig; this.cv = canvas; this.labels = labels; this.now = now;
    this.ctx = canvas.getContext('2d');
    this.act = -1; this.t = 0; this.seed = (Math.random() * 1e9) | 0;
    this.size();
  }
  size() {
    const small = innerWidth < 700;
    const R = this.R = small ? 240 : 320;
    this.cv.width = R; this.cv.height = R;
    this.F = new Float32Array(R * R * 3);
    this.img = this.ctx.createImageData(R, R);
    this.dirty = true;
  }
  // ---- building the acts ----
  pair(n, kind, seed) {
    // try n of parse_amount: A on the left of the glass, B on the right
    const S = [0.5, 0.1], o = 0.05 * (2 - n);
    const ends = kind === 'fuse' ? [[0.5, 0.79], [0.5, 0.79]] : [[0.455, 0.775 + 0.01 * n, 0.4 + 0.02 * n, 0.85], [0.545, 0.775 + 0.01 * n, 0.6 - 0.02 * n, 0.85]];
    const A = growPath([S, [0.4 - o, 0.24], [0.33 - o, 0.47], [0.38 - o * .5, 0.66], ends[0].slice(0, 2)].concat(kind === 'fuse' ? [] : [[ends[0][2], ends[0][3]]]), seed);
    const B = growPath([S, [0.6 + o, 0.24], [0.67 + o, 0.47], [0.62 + o * .5, 0.66], ends[1].slice(0, 2)].concat(kind === 'fuse' ? [] : [[ends[1][2], ends[1][3]]]), seed + 7);
    return [A, B];
  }
  build(k) {
    const s = this.seed + k * 101, S = [], N = [], L = [];
    const strand = (path, t0, dur, o = {}) => S.push(Object.assign({ path, t0, dur, w: 2.2, from: 0, paleAt: null }, o));
    const node = (p, t0, o = {}) => N.push(Object.assign({ p, t0, r: 7, paleAt: null }, o));
    const lab = (text, x, y, cls, t0 = 0, t1 = 1e9) => L.push({ text, x, y, cls, t0, t1 });
    this.glass = k <= 2;
    if (k <= 2) {
      const [A0, B0] = this.pair(0, 'miss', s);
      const cut = (p) => Math.floor(p.length * 0.62);
      lab('spore: the language', 0.56, 0.1, 'r');
      if (k === 0) {
        strand(A0, 0.2, 2.8, { upto: cut(A0) });
        lab('first version: a description and its code', 0.27, 0.5, 'l w', 1.5);
        this.end = 3.2; this.title = 'one worker writes parse_amount';
      } else if (k === 1) {
        strand(A0, -9, 1, { upto: cut(A0) });
        strand(B0, 0.2, 2.8, { upto: cut(B0) });
        lab('first version', 0.27, 0.5, 'l');
        lab('second version, from the description only', 0.73, 0.5, 'r w', 1.5);
        lab('glass: the kernel keeps them apart', 0.5, 0.69, 'glass', 0.4);
        this.end = 3.2; this.title = 'a second author, written blind';
      } else {
        lab('glass: the kernel', 0.5, 0.69, 'glass', 0, 2.4);
        lab('same input: £626.10', 0.5, 0.955, 'val', 0.2);
        // try 1, turn 2
        strand(A0, 0, 1.6, { from: cut(A0), paleAt: 2.6 }); strand(B0, 0, 1.6, { from: cut(B0), paleAt: 2.6 });
        lab('626.1', 0.37, 0.87, 'val l', 1.6, 3.2); lab('626.10', 0.63, 0.87, 'val r', 1.6, 3.2);
        lab('turn 2 · turned away', 0.5, 0.06, 'out', 2.6, 6.2);
        // try 2, turn 6
        const [A1, B1] = this.pair(1, 'miss', s + 31);
        strand(A1, 3.4, 2.2, { paleAt: 6.3 }); strand(B1, 3.4, 2.2, { paleAt: 6.3 });
        lab('626.1', 0.37, 0.89, 'val l', 5.6, 7.0); lab('626.10', 0.63, 0.89, 'val r', 5.6, 7.0);
        lab('turn 6 · turned away again', 0.5, 0.06, 'out', 6.3, 9.6);
        // try 3, turn 10: described more exactly
        const [A2, B2] = this.pair(2, 'fuse', s + 57);
        strand(A2, 7.0, 2.4, { w: 2.5 }); strand(B2, 7.0, 2.4, { w: 2.5 });
        lab('described more exactly', 0.5, 0.31, '', 7.0, 9.6);
        node([0.5, 0.79], 9.4, { r: 9 });
        lab('626.10 = 626.10', 0.62, 0.79, 'val r', 9.4);
        lab('turn 10 · kept', 0.5, 0.06, 'ok', 9.6);
        this.end = 11; this.title = 'three tries of parse_amount';
      }
    } else {
      const SP = [0.5, 0.07], W = [[0.17, 0.42], [0.5, 0.36], [0.83, 0.42]], ME = [0.5, 0.8], names = ['norm_name', 'parse_amount', 'parse_date'];
      lab('spore', 0.55, 0.07, 'r');
      const pre = k === 4 ? -20 : 0;
      W.forEach((w, i) => {
        const a = growPath([SP, [w[0] - 0.07, (SP[1] + w[1]) / 2], w], s + i * 13, 0.5), b = growPath([SP, [w[0] + 0.07, (SP[1] + w[1]) / 2], w], s + i * 13 + 5, 0.5);
        const p = k === 4 && i === 1 ? { paleAt: 1.3 } : {};
        strand(a, pre + i * 0.4, 1.6, p); strand(b, pre + i * 0.4, 1.6, p);
        node(w, pre + 1.6 + i * 0.4, Object.assign({ r: 6.5 }, p));
        lab(names[i], w[0], w[1] + 0.065, '', pre + 1.8 + i * 0.4, k === 4 && i === 1 ? 1.3 : 1e9);
      });
      const thick = (from, t0, o) => strand(growPath([from, [(from[0] + ME[0]) / 2 + (from[0] - 0.5) * 0.15, (from[1] + ME[1]) / 2 + 0.04], ME], s + from[0] * 99, 0.3), t0, 2.0, Object.assign({ w: 4.6 }, o));
      const pa = k === 4 ? { paleAt: 2.2 } : {};
      W.forEach((w) => thick(w, pre + 2.8, pa));
      node(ME, pre + 4.8, Object.assign({ r: 11 }, pa));
      lab('month_end', 0.5, 0.9, '', pre + 4.8, k === 4 ? 2.2 : 1e9);
      if (k === 3) { lab('built from three words', 0.5, 0.955, 'pale', 4.8); this.end = 6; this.title = 'month_end grows out of three words'; }
      if (k === 4) {
        // caught again: the two versions of parse_amount part inside month_end
        const n2 = W[1];
        strand(growPath([[n2[0] - 0.01, n2[1]], [n2[0] - 0.08, n2[1] + 0.12]], s + 3, 0.3), 1.3, 0.6, { paleAt: 3.0, w: 2 });
        strand(growPath([[n2[0] + 0.01, n2[1]], [n2[0] + 0.08, n2[1] + 0.12]], s + 4, 0.3), 1.3, 0.6, { paleAt: 3.0, w: 2 });
        lab('626.1', n2[0] - 0.1, n2[1] + 0.14, 'val l', 1.6, 3.4); lab('626.10', n2[0] + 0.1, n2[1] + 0.14, 'val r', 1.6, 3.4);
        lab('caught again, inside month_end', 0.5, 0.22, 'out', 1.3, 3.6);
        lab('no answer: everything on it opened again', 0.5, 0.955, 'out', 2.4, 5.6);
        const nn = [0.5, 0.52];
        const a = growPath([SP, [0.42, 0.3], nn], s + 71, 0.5), b = growPath([SP, [0.58, 0.3], nn], s + 77, 0.5);
        strand(a, 3.6, 1.8, { w: 2.4 }); strand(b, 3.6, 1.8, { w: 2.4 }); node(nn, 5.4, { r: 7.5 });
        lab('a better parse_amount, kept', 0.6, 0.52, 'ok r', 5.4);
        thick(W[0], 5.9, {}); thick(nn, 5.9, {}); thick(W[2], 5.9, {});
        node(ME, 7.9, { r: 11 });
        lab('month_end', 0.5, 0.9, '', 7.9); lab('kept again', 0.5, 0.955, 'ok', 8.0);
        this.end = 9.5; this.title = 'checked every time it is used';
      }
    }
    this.S = S; this.N = N;
    this.labels.innerHTML = L.map((l) => `<span class="lab ${l.cls} hide" style="left:${(l.x * 100).toFixed(2)}%;top:${(l.y * 100).toFixed(2)}%">${l.text}</span>`).join('');
    this.L = L; this.labEls = Array.from(this.labels.children);
  }
  setAct(k, still) {
    if (k === this.act && !still) return;
    this.act = k; this.t = still ? 1e6 : 0; this.build(k); this.dirty = true;
    if (this.now) this.now.textContent = this.title;
  }
  replay() { this.seed = (Math.random() * 1e9) | 0; const k = this.act; this.act = -1; this.setAct(k); }
  get busy() { return this.act >= 0 && this.t < this.end + 4; }
  // ---- drawing ----
  raster() {
    const R = this.R, F = this.F, t = this.t;
    F.fill(0);
    const dep = (x, y, rad, ch, val) => {
      const cx = x * R, cy = y * R, r = Math.max(0.8, rad), x0 = Math.max(0, Math.floor(cx - r - 1)), x1 = Math.min(R - 1, Math.ceil(cx + r + 1)), y0 = Math.max(0, Math.floor(cy - r - 1)), y1 = Math.min(R - 1, Math.ceil(cy + r + 1));
      for (let j = y0; j <= y1; j++) for (let i = x0; i <= x1; i++) {
        const d = Math.hypot(i + 0.5 - cx, j + 0.5 - cy) / (r + 0.6); if (d >= 1) continue;
        const v = val * (1 - d * d), k = (j * R + i) * 3 + ch; if (v > F[k]) F[k] = v;
      }
    };
    const scale = R / 320;
    for (const s of this.S) {
      const len = s.upto || s.path.length;
      const p = Math.min(1, Math.max(0, (t - s.t0) / s.dur));
      const n = Math.floor(s.from + (len - s.from) * p);
      if (n < 2) continue;
      const pale = s.paleAt == null ? 0 : smooth01(s.paleAt, s.paleAt + 0.9, t);
      const w = s.w * scale;
      for (let i = 0; i < n; i += 1) {
        const tip = Math.min(1, (n - i) / 14 + 0.25);
        const [x, y] = s.path[i];
        if (pale < 1) dep(x, y, w * tip, 0, 1 - pale);
        if (pale > 0) dep(x, y, w * tip * 0.8, 1, pale);
      }
      if (p < 1 && n > 3) { // a fan at the growing edge
        const [x, y] = s.path[n - 1], [px, py] = s.path[n - 4]; const h = Math.atan2(y - py, x - px);
        for (let a = -3; a <= 3; a++) for (let q = 1; q <= 6; q++) { const ang = h + a * 0.3, d = q * 0.0045; dep(x + Math.cos(ang) * d, y + Math.sin(ang) * d, 0.9 * scale, 0, 0.55 * (1 - q / 7)); }
      }
    }
    for (const nd of this.N) {
      if (t < nd.t0) continue;
      const g = smooth01(nd.t0, nd.t0 + 0.7, t), pale = nd.paleAt == null ? 0 : smooth01(nd.paleAt, nd.paleAt + 0.9, t);
      dep(nd.p[0], nd.p[1], nd.r * scale * g, 2, 1 - pale);
      if (pale > 0) dep(nd.p[0], nd.p[1], nd.r * scale * 0.8, 1, pale);
    }
  }
  paint(time) {
    const R = this.R, F = this.F, d = this.img.data;
    const pulse = Math.sin(time * 0.0011);
    for (let j = 0; j < R; j++) for (let i = 0; i < R; i++) {
      const k = (j * R + i) * 3, o = (j * R + i) * 4;
      const lv = F[k], pv = F[k + 1], nv = F[k + 2];
      let r = 0, g = 0, b = 0, a = 0;
      if (pv > 0.02) { const al = 0.5 * smooth01(0.02, 0.45, pv); r = 0.80 * al; g = 0.79 * al; b = 0.71 * al; a = al; }
      if (lv > 0.02) {
        const body = smooth01(0.03, 0.3, lv);
        const core = smooth01(0.35, 0.95, lv);
        const wave = 1 + 0.09 * pulse * Math.sin((i + j) * 0.05 - time * 0.0016);
        const al = body * (0.92 - 0.22 * core);
        const cr = (0.58 + 0.38 * core) * wave, cg = (0.40 + 0.46 * core) * wave, cb = (0.04 + 0.26 * core);
        r = cr * al + r * (1 - al); g = cg * al + g * (1 - al); b = cb * al + b * (1 - al); a = al + a * (1 - al);
      }
      if (nv > 0.02) {
        const ring = smooth01(0.02, 0.25, nv), core = smooth01(0.3, 0.9, nv);
        const cr = 0.62 + 0.38 * core, cg = 0.42 + 0.53 * core, cb = 0.05 + 0.6 * core, al = ring;
        r = cr * al + r * (1 - al); g = cg * al + g * (1 - al); b = cb * al + b * (1 - al); a = al + a * (1 - al);
      }
      if (a > 0) { d[o] = Math.min(255, r / a * 255); d[o + 1] = Math.min(255, g / a * 255); d[o + 2] = Math.min(255, b / a * 255); d[o + 3] = a * 255; } else d[o + 3] = 0;
    }
    const c = this.ctx; c.putImageData(this.img, 0, 0);
    if (this.glass) { // the glass: nothing grows through it
      const x = 0.5 * R, y0 = 0.2 * R, y1 = 0.62 * R, w = Math.max(3, R * 0.014);
      const gr = c.createLinearGradient(x - w, 0, x + w, 0);
      gr.addColorStop(0, 'rgba(120,160,200,.35)'); gr.addColorStop(.45, 'rgba(255,255,255,.85)'); gr.addColorStop(1, 'rgba(90,130,180,.3)');
      c.fillStyle = gr; c.beginPath(); c.roundRect ? c.roundRect(x - w / 2, y0, w, y1 - y0, w / 2) : c.rect(x - w / 2, y0, w, y1 - y0); c.fill();
    }
  }
  frame(dt, time) {
    if (this.act < 0) return false;
    const moving = this.t < this.end + 4;
    if (moving) this.t += dt;
    if (!moving && !this.dirty) return false;
    this.raster(); this.paint(time); this.dirty = false;
    this.labEls.forEach((el, i) => { const l = this.L[i]; el.classList.toggle('hide', !(this.t >= l.t0 && this.t < l.t1)); });
    return true;
  }
}
