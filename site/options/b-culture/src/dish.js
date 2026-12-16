// dish.js: scene 3, the swarm. A picture of the vision, not a run of Tacit.
// Four colonies leave one source along set paths, each on its own clear ground and in its own
// stain. Three wither and go pale, keeping a trace of their stain so you can tell which died.
// One reaches the food; then its path is traced back to the source in fuchsin: the delta.
// Coordinates are those of #dish-svg: the dish is centred on (100,100), radius 97.5.

const DISH_S = [100, 20], DISH_G = [100, 180];
const DISH_PLAN = [ // main path, branches (some rejoin), and whether it stops; each colony keeps to its own ground
  { main: [DISH_S, [78, 32], [54, 54], [40, 80], [42, 106]], stop: true,
    br: [[[78, 32], [62, 36], [44, 42], [30, 52]], [[44, 42], [49, 49], [54, 54]], [[54, 54], [36, 62], [24, 76], [18, 92]], [[40, 80], [56, 92], [60, 108]], [[40, 80], [28, 96], [26, 112]]] },
  { main: [DISH_S, [90, 40], [78, 66], [74, 96], [68, 128]], stop: true,
    br: [[[78, 66], [90, 80], [94, 96]], [[74, 96], [86, 112], [88, 132]], [[68, 128], [58, 138], [50, 146]], [[68, 128], [74, 142]]] },
  { main: [DISH_S, [110, 40], [122, 70], [116, 100], [128, 128], [114, 158], DISH_G], stop: false,
    br: [[[110, 40], [124, 48]], [[122, 70], [136, 82], [140, 96]], [[116, 100], [104, 112], [100, 124]], [[128, 128], [138, 144], [136, 156]]] },
  { main: [DISH_S, [122, 30], [146, 50], [162, 78], [164, 110], [154, 136]], stop: true,
    br: [[[146, 50], [160, 52], [172, 62]], [[162, 78], [176, 90], [182, 104]], [[164, 110], [176, 124], [176, 138]], [[154, 136], [164, 150]]] },
];

class DishScene {
  constructor() {
    this.box = $('#dish'); this.cv = $('#dish-canvas'); this.c = this.cv.getContext('2d');
    this.leaders = $('#dish-leaders'); this.labels = $('#dish-labels'); this.list = $('#colonies'); this.steps = $$('#steps li');
    this.state = 'idle'; this.t = 0; this.phase = -1;
    this.build(); this.size(); this.say();
  }
  build() {
    const S = [], N = [], speed = 21, t0 = 0.8;
    const idxNear = (path, p) => { let bi = 0, bd = 1e9; path.pts.forEach((q, i) => { const d = Math.hypot(q[0] - p[0], q[1] - p[1]); if (d < bd) { bd = d; bi = i; } }); return bi / (path.pts.length - 1); };
    this.ends = []; this.arrive = 0;
    DISH_PLAN.forEach((pl, i) => {
      const col = COLONIES[i], mat = stain(col.rgb), paleMat = { rim: stain(col.rgb).rim.map((v) => Math.round(v + (200 - v) * 0.6)), body: col.rgb.map((v) => Math.round(v + (236 - v) * 0.74)) };
      const main = lay(pl.main, 100 + i * 17, 2.2, 0.6);
      const dur = main.len / speed, done = t0 + dur;
      const paleAt = !pl.stop ? null : [6.2, 7.2, 0, 8.4][i];
      const base = { mat, paleMat, minPx: 1.6 };
      S.push(Object.assign({ path: main, t0, dur: pl.stop ? Math.min(dur, paleAt - 0.4 - t0) : dur, w0: 4.2, w1: 2.6, paleAt, blunt: pl.stop }, base));
      pl.br.forEach((b, j) => {
        const bp = lay(b, 200 + i * 31 + j, 1.4, 0.6), f = idxNear(main, b[0]), bt = t0 + dur * f;
        if (pl.stop && bt > paleAt - 0.8) return;
        S.push(Object.assign({ path: bp, t0: bt, dur: pl.stop ? Math.min(bp.len / speed, paleAt - 0.3 - bt) : bp.len / speed, w0: 2.5, w1: 1.2, root: 0.3, paleAt, blunt: true }, base));
      });
      if (!pl.stop) { this.win = i; this.arrive = done; this.winPath = main; N.push({ p: DISH_G, r: 5, t0: done, flash: true, mat }); }
      else this.ends.push({ i, p: pl.main[pl.main.length - 1], at: paleAt });
    });
    N.push({ p: DISH_S, r: 5, t0: -99 });
    // the trace home: from the food back to the source, stained fuchsin
    const back = this.winPath.pts.slice().reverse();
    this.traceAt = this.arrive + 1.3; this.traceDur = 2.6;
    S.push({ path: { pts: back, step: this.winPath.step, len: this.winPath.len, seed: 9, hairs: [] }, t0: this.traceAt, dur: this.traceDur, w0: 2.1, w1: 2.1, root: 0, mat: stain([192, 48, 122]), minPx: 1.8 });
    this.S = S; this.N = N; this.end = this.traceAt + this.traceDur + 0.6;
  }
  size() {
    const w = this.box.clientWidth, h = this.box.clientHeight; if (!w || !h) return;
    const k = Math.min(devicePixelRatio || 1, 2); this.k = k;
    this.cv.width = Math.round(w * k); this.cv.height = Math.round(h * k);
    const sx = w / 280, sy = h / 240;
    this.M = { s: Math.min(sx, sy), sx, sy, ox: 40 * sx, oy: 20 * sy, w, h };
    this.dirty = true; this.shown = ''; if (this.state !== 'idle') this.labelsFor();
  }
  start() { this.state = 'grow'; this.t = 0; this.shown = ''; this.labelsFor(); this.setPhase(0); this.say(); this.dirty = true; }
  finish() { this.state = 'done'; this.t = this.end + 1; this.setPhase(3); this.labelsFor(); this.say(); this.dirty = true; }
  setPhase(k) { if (this.phase === k) return; this.phase = k; this.steps.forEach((li, i) => { li.classList.toggle('now', i === k); li.classList.toggle('done', i < k); }); }
  status(i) {
    const t = this.t;
    if (i === this.win) return t >= this.traceAt + this.traceDur ? 'arrived, traced home' : t >= this.arrive ? 'arrived' : this.state === 'idle' ? 'waiting' : 'growing';
    const e = this.ends.find((x) => x.i === i);
    return t >= e.at ? 'withered' : this.state === 'idle' ? 'waiting' : 'growing';
  }
  say() {
    const html = COLONIES.map((c, i) => { const st = this.status(i), cls = st.startsWith('arrived') ? 'won' : st === 'withered' ? 'dead' : ''; return `<li class="${cls}"><i style="background:${c.css}"></i>colony ${i + 1} · ${c.name} · ${st}</li>`; }).join('');
    if (html !== this._h) { this.list.innerHTML = html; this._h = html; }
  }
  // labels sit outside the glass, joined to what they name by a fine line, so they never sit on a vein
  labelsFor() {
    // on a narrow screen a colony is named by its number at the rim, in its own stain; the list below says the rest
    const t = this.t, narrow = this.M && this.M.w < 560, ga = narrow ? -1.05 : -0.62;
    const items = [{ p: DISH_S, text: 'source', a: -Math.PI / 2 }, { p: [100, 186], text: 'food: the goal, set by people', a: Math.PI / 2 },
      { p: [100 + 97.5 * Math.cos(ga), 100 + 97.5 * Math.sin(ga)], text: 'glass: the kernel', a: ga, cls: 'glass' + (narrow ? ' w2' : '') }];
    const badge = (i, cls) => `<b class="badge ${cls}" style="--c:${COLONIES[i].css}">${i + 1}</b>`;
    for (const e of this.ends) if (t >= e.at) items.push({ p: e.p, text: narrow ? badge(e.i, 'dead') : `colony ${e.i + 1}: withered`, cls: 'pale', badge: narrow });
    if (t >= this.arrive) items.push({ p: [128, 128], text: narrow ? badge(this.win, 'won') : `colony ${this.win + 1}: arrived`, cls: 'won', badge: narrow });
    if (t >= this.traceAt + this.traceDur * 0.6) items.push({ p: [108.5, 37], text: 'stained: the delta', cls: 'out' + (narrow ? ' w2' : ''), a: narrow ? -2.1 : -2.2 });
    const key = narrow + items.map((x) => x.text).join('|'); if (key === this.shown) return; this.shown = key;
    items.forEach((it) => { if (it.a == null) it.a = Math.atan2(it.p[1] - 100, it.p[0] - 100); });
    const order = items.map((x, i) => i).sort((i, j) => items[i].a - items[j].a);
    for (let k = 1; k < order.length; k++) { const A = items[order[k - 1]], B = items[order[k]]; if (B.a - A.a < 0.3) B.a = A.a + 0.3; }
    let lines = '', labs = '';
    for (const it of items) {
      const ca = Math.cos(it.a), sa = Math.sin(it.a), rim = [100 + ca * 101, 100 + sa * 101], ro = Math.abs(ca) > 0.6 ? 106 : 110, out = [100 + ca * ro, 100 + sa * ro];
      lines += `<path class="leader" d="M${it.p[0].toFixed(1)} ${it.p[1].toFixed(1)}L${rim[0].toFixed(1)} ${rim[1].toFixed(1)}L${out[0].toFixed(1)} ${out[1].toFixed(1)}"/><circle class="leader-dot" cx="${it.p[0].toFixed(1)}" cy="${it.p[1].toFixed(1)}" r="1.3"/>`;
      if (it.badge) { out[0] = 100 + ca * 112; out[1] = 100 + sa * 112; }
      const side = it.badge ? '' : ca > 0.25 ? 'r' : ca < -0.25 ? 'l' : '', nudge = side || it.badge ? 0 : (sa > 0 ? 5 : -5);
      labs += `<span class="lab ${side} ${it.cls || ''}" style="left:${((out[0] + (side === 'r' ? 2 : side === 'l' ? -2 : 0) + 40) / 280 * 100).toFixed(2)}%;top:${((out[1] + nudge + 20) / 240 * 100).toFixed(2)}%">${it.text}</span>`;
    }
    this.leaders.innerHTML = lines; this.labels.innerHTML = labs;
    this.keepInside();
  }
  // a label that would cross the page's text margin first wraps onto two lines, then slides inward
  keepInside() {
    const head = $('#h-swarm'), m = phone() ? 16 : Math.max(16, head ? head.getBoundingClientRect().left : 16), W = document.documentElement.clientWidth;
    // when the words stand beside the dish, their column is the right-hand limit
    const box = this.box.getBoundingClientRect(), txt = $('.swarm-text'), tr = txt && txt.getBoundingClientRect();
    const lo = m, hi = tr && tr.left > box.left + box.width * 0.6 && tr.top < box.bottom ? Math.min(W - m, tr.left - 16) : W - m;
    const paths = this.leaders.querySelectorAll('path');
    Array.from(this.labels.children).forEach((el, i) => {
      let r = el.getBoundingClientRect();
      if (r.left >= lo && r.right <= hi) return;
      el.classList.add('w2'); r = el.getBoundingClientRect();
      const dx = r.left < lo ? lo - r.left : r.right > hi ? hi - r.right : 0;
      if (!dx) return;
      el.style.left = `calc(${el.style.left} + ${dx.toFixed(1)}px)`;
      // the leader follows the label, so it never runs under the words
      const p = paths[i], d = p && p.getAttribute('d'), m2 = d && d.match(/L(-?[\d.]+) (-?[\d.]+)$/);
      if (m2) p.setAttribute('d', d.slice(0, m2.index) + `L${(+m2[1] + dx / this.M.sx).toFixed(1)} ${m2[2]}`);
    });
  }
  draw(time) {
    const c = this.c, M = this.M; if (!M) return;
    c.setTransform(this.k, 0, 0, this.k, 0, 0); c.clearRect(0, 0, M.w, M.h);
    // agar under glass: cool, a little deeper towards the rim
    const cx = M.ox + 100 * M.sx, cy = M.oy + 100 * M.sy, r = 97 * M.s;
    const g = c.createRadialGradient(cx, cy - r * 0.2, r * 0.1, cx, cy, r);
    g.addColorStop(0, 'rgba(240,243,236,.55)'); g.addColorStop(0.8, 'rgba(222,230,228,.55)'); g.addColorStop(1, 'rgba(196,208,214,.6)');
    c.fillStyle = g; c.beginPath(); c.arc(cx, cy, r, 0, 6.2832); c.fill();
    // food, an oat flake placed from outside the glass
    const fx = M.ox + DISH_G[0] * M.sx, fy = M.oy + (DISH_G[1] + 2) * M.sy;
    c.fillStyle = 'rgb(234,222,188)'; c.strokeStyle = 'rgb(176,154,108)'; c.lineWidth = 1;
    c.beginPath(); c.ellipse(fx, fy, 9 * M.s, 5.5 * M.s, -0.2, 0, 6.2832); c.fill(); c.stroke();
    for (const st of this.S) drawStrand(c, st, this.t, time, M);
    for (const nd of this.N) drawNode(c, nd, this.t, time, M);
  }
  frame(dt, now) {
    if (this.state === 'idle') return false;
    const moving = this.t < this.end + 1;
    if (moving) this.t += dt;
    if (this.t >= this.end + 1 && this.state !== 'done') this.state = 'done';
    const t = this.t;
    this.setPhase(t < 1.4 ? 0 : t < this.arrive ? 1 : t < this.traceAt ? 2 : 3);
    if (!moving && !this.dirty) return false;
    this.draw((now || 0) / 1000); this.dirty = false;
    this.labelsFor(); this.say();
    return moving;
  }
}
