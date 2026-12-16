// story.js: scene 1, how the language evolves. The picture is the culture itself, guided: food is
// laid along set paths so the walkers grow the strands, and paths are starved so strands lose their
// flow and dry up. One source at the top, a goal people set at the bottom. Five acts, one per step.
// Units are 0..100 across the figure; widths are in css pixels, so the material keeps the scale
// of the opening's veins at every size.

const ST_S = [50, 8], ST_G = [50, 86];
const ACT_T = [0, 6, 16, 25, 33, 50]; // story seconds at which each act starts; the last is the end
const ST_RATE = 100;                    // simulation steps per story second

function storyPaths() {
  const S = ST_S, G = ST_G, w1 = [42, 21], w2 = [53, 36], E = [51, 44], X = [51, 72];
  const P = {}, add = (id, way, seed, grow, o = {}) => { P[id] = Object.assign({ path: lay(way, seed, 1.1, 0.5), grow, feed: [[0, 1]], starve: null }, o); };
  // the template: a small language, waypoints on the way to the goal
  add('tp', [S, [46, 15], w1, [46, 29], w2, E], 3, [0.3, 3.0], { feed: [[0, 1], [17, 1], [20, 1.5]] });
  // forks: changed versions, and forks of forks
  add('f3', [E, [47, 52], [45, 61], [49, 67], X], 7, [6.6, 3.6], { feed: [[0, 1], [17, 1], [20, 1.7]] });
  add('f2', [E, [60, 51], [67, 59], [72, 68]], 8, [7.2, 3.4], { feed: [[0, 1], [17, 1], [19.5, 1.4]], starve: [25.6, 3.4] });
  add('f1', [w2, [41, 43], [33, 51], [28, 61]], 9, [7.8, 3.4], { starve: [17.2, 3.2] });
  add('f4', [w1, [33, 27], [25, 34], [21, 43]], 10, [8.4, 3.2], { starve: [17.6, 3.2] });
  add('f5', [w2, [63, 37], [72, 42], [79, 50]], 11, [9.0, 3.2], { starve: [18.0, 3.2] });
  add('f1a', [[33, 51], [37, 57], [39, 64]], 12, [11.4, 2.4], { starve: [18.4, 3.0] });
  add('f2a', [[67, 59], [64, 65], [62, 71]], 13, [11.8, 2.4], { starve: [17.4, 3.0] });
  add('f3a', [[45, 61], [40, 66], [36, 71]], 14, [12.2, 2.4], { starve: [18.8, 3.0] });
  // thin side veins that join forks to one another, making loops, and wither with them
  add('x1', [[33, 51], [39, 57], [45, 61]], 16, [10.2, 1.8], { feed: [[0, 0.55]], starve: [17.0, 3.0] });
  add('x2', [[64, 65], [57, 67], [49, 67]], 17, [10.8, 1.8], { feed: [[0, 0.55]], starve: [17.2, 3.0] });
  add('x3', [[72, 42], [66, 46], [60, 51]], 18, [11.4, 1.6], { feed: [[0, 0.5]], starve: [17.6, 3.0] });
  add('x4', [[25, 34], [33, 39], [41, 43]], 19, [12.0, 1.8], { feed: [[0, 0.5]], starve: [18.0, 3.0] });
  add('x5', [[46, 29], [52, 31], [53, 36]], 20, [4.0, 1.4], { feed: [[0, 0.5]], starve: [17.8, 3.0] });
  // the one that arrives
  add('f3b', [X, [53, 78], G], 15, [25.4, 3.0], { feed: [[0, 1.7]] });
  const N = [
    { p: S, r: [[0, 8]] },
    { p: w1, r: [[1.8, 0], [3.2, 7], [20, 7], [22, 8]] },
    { p: w2, r: [[2.6, 0], [4.0, 7], [20, 7], [22, 8]] },
    { p: E, r: [[6.4, 0], [8.4, 6]] },
    { p: G, r: [[28.2, 0], [31.5, 13]] },
  ];
  // the delta: what differs from the template, the new way from E down to the goal. It is dyed
  // from the goal back up; then each length is lifted in turn. Where the flow falters the length
  // mattered and its dye comes back; where nothing changes it is left blue.
  const home = [...P.f3.path.pts, ...P.f3b.path.pts].reverse();
  const D = {
    pts: home, grow: [33.6, 3.0],
    lifts: [{ from: 0.0, to: 0.3, t0: 37.6, dur: 3.2, mattered: true },
      { from: 0.36, to: 0.64, t0: 41.4, dur: 3.0, mattered: false },
      { from: 0.7, to: 1.0, t0: 45.0, dur: 3.2, mattered: true }],
  };
  return { P, N, D };
}
const curve = (keys, t) => { if (t <= keys[0][0]) return keys[0][1]; for (let i = 1; i < keys.length; i++) if (t < keys[i][0]) { const [a, va] = keys[i - 1], [b, vb] = keys[i]; return va + (vb - va) * smooth01(a, b, t); } return keys[keys.length - 1][1]; };

// A guided culture in one figure. Subclasses give it a story (paths, nodes, stain, food flakes)
// in their own units, and say how units map to the figure.
class Guided {
  constructor(fig, canvas, labels, now) {
    this.fig = fig; this.cv = canvas; this.labels = labels; this.now = now;
    this.story = this.makeStory();
    this.act = -1; this.t = 0; this.L = []; this.labEls = []; this.end = 1;
    // with reduced motion a figure shows its still, the same picture the culture ends on, at once
    this.cult = null; if (!RM) try { this.cult = new Culture(canvas); } catch (err) { this.cult = null; }
    this.gc = document.createElement('canvas'); this.g = this.gc.getContext('2d');
    this.tau = 0; this.steps = 0; this.lastGuide = -1;
    this.still = fig.querySelector('.still');
    fig.classList.toggle('static', !this.cult);
    this.size();
  }
  get live() { return !!this.cult && !this.lost; }
  size() {
    const W = this.fig.clientWidth || 300, H = this.fig.clientHeight || 300;
    this.M = this.mapping(W, H);
    this.place();
    if (!this.live) return;
    // the grid has the opening's scale: one cell is 3 css pixels on a phone, 4 on a desktop
    const cs = this.cellSize(), gw = Math.ceil(W / cs), gh = Math.ceil(H / cs);
    const k = Math.min(devicePixelRatio || 1, 2) * (phone() ? 0.85 : 1);
    this.cv.width = Math.round(W * k); this.cv.height = Math.round(H * k); this.k = this.cv.width / W;
    if (gw !== this.gw || gh !== this.gh || cs !== this.cs) {
      this.gw = gw; this.gh = gh; this.cs = cs; this.gc.width = gw; this.gc.height = gh;
      this.reset();
    }
    this.dirty = true;
  }
  cellSize() { return phone() ? 3 : 4; }
  // the width of the food corridor a strand grows in, css px at full size
  cw(feed) { return 26 + 16 * Math.min(1.5, feed); }
  // strand widths are set in css pixels for a full-size figure; smaller figures thin them
  get wk() { return 1; }
  // story units to css pixels: by default stretch by at most a fifth either way
  mapping(W, H) {
    const sx = Math.min(W, H * 1.2) / 100, sy = Math.min(H, W * 1.2) / 100;
    return { s: Math.min(sx, sy), sx, sy, ox: (W - 100 * sx) / 2, oy: (H - 100 * sy) / 2, W, H };
  }
  reset() {
    const [x, y] = this.px(this.story.src);
    this.cult.init(this.gw, this.gh, 128, 64, [x / this.cs, y / this.cs]);
    this.tau = 0; this.steps = 0; this.lastGuide = -1;
  }
  px(p) { const M = this.M; return [M.ox + p[0] * M.sx, M.oy + p[1] * M.sy]; }
  // the guide: food where strands should grow (green), starving where they should die (red),
  // the stain of the delta (blue). Drawn in css pixels, scaled to whatever canvas it lands on.
  drawGuide(c, tau, scale, probe) {
    const { P, N, D } = this.story, line = (pts, a, b) => { const n = pts.length - 1, i0 = Math.floor(a * n), i1 = Math.ceil(b * n); if (i1 <= i0) return; c.beginPath(); for (let i = i0; i <= i1; i++) { const [x, y] = this.px(pts[i]); if (i === i0) c.moveTo(x, y); else c.lineTo(x, y); } c.stroke(); };
    c.save(); c.setTransform(scale, 0, 0, scale, 0, 0);
    c.globalCompositeOperation = 'source-over'; c.fillStyle = probe ? 'rgba(0,0,0,0)' : '#000';
    if (probe) c.clearRect(0, 0, this.M.W, this.M.H); else c.fillRect(0, 0, this.M.W, this.M.H);
    if (!probe) c.globalCompositeOperation = 'lighter';
    c.lineCap = 'round'; c.lineJoin = 'round';
    let grown = 0;
    for (const id in P) {
      const s = P[id], g = clamp01((tau - s.grow[0]) / s.grow[1]); if (g <= 0) continue;
      const dead = s.starveK ? curve(s.starveK, tau) : s.starve ? smooth01(s.starve[0], s.starve[0] + s.starve[1], tau) : 0, feed = curve(s.feed, tau) * (1 - dead);
      grown += g * s.path.len * this.M.s * (0.3 + 0.7 * feed);
      if (probe) { if (dead > 0.6) continue; c.strokeStyle = '#000'; c.lineWidth = (9 + 5 * feed) * this.wk; line(s.path.pts, 0, g); continue; }
      if (feed > 0.01) {
        // a wide corridor of thin food: inside it the walkers braid their own veins, as on the page
        // a taper makes the flow, and so the strand, grow thicker along its length
        const lk = s.later ? smooth01(...(s.laterT || [6.5, 10]), tau) : 0, t0 = s.taper || [1, 1], tp = s.later ? [t0[0] + (s.later[0] - t0[0]) * lk, t0[1] + (s.later[1] - t0[1]) * lk] : t0, K = s.taper ? 10 : 1;
        for (let j = 0; j < K; j++) {
          const u0 = j / K, u1 = Math.min(g, (j + 1) / K); if (u1 <= u0) break;
          const f = feed * (tp[0] + (tp[1] - tp[0]) * (j + 0.5) / K);
          c.strokeStyle = `rgb(0,${Math.round(255 * Math.min(0.16, 0.055 + 0.04 * f))},0)`; c.lineWidth = this.cw(f) * (s.wideK ? curve(s.wideK, tau) : s.wide || 1) * this.wk; line(s.path.pts, u0, u1);
        }
      }
      if (g < 1) { const n = s.path.pts.length - 1, [x, y] = this.px(s.path.pts[Math.round(g * n)]); c.fillStyle = 'rgb(0,200,0)'; c.beginPath(); c.arc(x, y, 5 * this.wk, 0, 6.283); c.fill(); }
      // starve a fork, but not where it leaves the strand it grew from
      if (dead > 0 && !(s.release && tau > s.starve[0] + s.starve[1] + 1.5)) { c.strokeStyle = `rgb(${Math.round(255 * dead)},0,0)`; c.lineWidth = 16 * this.wk; const sp = s.starveSpan || [Math.min(0.5, 7 / s.path.len), 1]; line(s.path.pts, sp[0], Math.min(g, sp[1])); }
    }
    for (const n of N) {
      const r = curve(n.r, tau) * this.wk; if (r <= 0.5) continue; const [x, y] = this.px(n.p);
      // a node is where the culture pools: food richest at the middle
      if (probe) c.fillStyle = '#000'; else { const gr = c.createRadialGradient(x, y, 0, x, y, r); gr.addColorStop(0, 'rgb(0,255,0)'); gr.addColorStop(0.5, 'rgb(0,120,0)'); gr.addColorStop(1, 'rgba(0,20,0,0)'); c.fillStyle = gr; }
      c.beginPath(); c.arc(x, y, probe ? r + 4 : r, 0, 6.283); c.fill();
    }
    if (this.extraGuide) this.extraGuide(c, tau, probe);
    // the delta's stain, and the parts lifted from it
    const sg = D ? clamp01((tau - D.grow[0]) / D.grow[1]) : 0;
    if (sg > 0 && !probe) {
      c.strokeStyle = 'rgb(0,0,255)'; c.lineWidth = 34 * this.wk;
      const cuts = D.lifts.map((l) => ({ l, on: tau >= l.t0 && (!l.mattered || tau < l.t0 + l.dur) }));
      let a = 0; const segs = [];
      for (const { l, on } of cuts.sort((x, y) => x.l.from - y.l.from)) if (on) { segs.push([a, l.from]); a = l.to; }
      segs.push([a, 1]);
      for (const [u, v] of segs) line(D.pts, u, Math.min(v, sg));
      // a lifted part that mattered: the flow falters there while it is gone
      for (const l of D.lifts) if (l.mattered) {
        const f = smooth01(l.t0 + 0.3, l.t0 + 1.4, tau) * (1 - smooth01(l.t0 + l.dur - 0.9, l.t0 + l.dur, tau));
        if (f > 0) { c.strokeStyle = `rgb(${Math.round(150 * f)},0,0)`; c.lineWidth = 16 * this.wk; line(D.pts, l.from, l.to); c.strokeStyle = 'rgb(0,0,255)'; c.lineWidth = 34 * this.wk; }
      }
    }
    c.restore();
    this.grown = grown;
  }
  // where the culture is, for check.mjs: an opaque mark wherever a strand lies
  probe() {
    const pc = this._pc || (this._pc = document.createElement('canvas'));
    pc.width = Math.round(this.M.W); pc.height = Math.round(this.M.H);
    this.drawGuide(pc.getContext('2d'), this.probeTau(), 1, true);
    return pc;
  }
  place() {
    const M = this.M;
    this.labEls.forEach((el, i) => {
      const l = this.L[i], row = /\brow\b/.test(l.cls);
      el.style.left = (row ? M.W / 2 : M.ox + l.x * M.sx).toFixed(1) + 'px'; el.style.top = (M.oy + l.y * M.sy).toFixed(1) + 'px';
      if (row) el.style.maxWidth = Math.max(120, Math.min(M.W - 32, innerWidth - 32)) + 'px';
      else if (l.w) el.style.width = (l.w * M.sx).toFixed(0) + 'px';
    });
  }
  // reduced motion: run the culture to the end of the act out of sight, then show it once
  fastForward(to) {
    const go = () => {
      if (!this.live) return;
      const stop = Math.round(to * ST_RATE);
      for (let i = 0; i < 120 && this.steps < stop; i++) this.simStep();
      if (this.steps < stop) { setTimeout(go, 0); return; }
      this.tau = to; this.show(0);
    };
    clearTimeout(this._ff); this._ff = setTimeout(go, 0);
  }
  simStep() {
    const tau = this.steps / ST_RATE;
    if (Math.abs(tau - this.lastGuide) >= 0.05) {
      // drawn sharp, then softened once: a blur per stroke costs too much on a phone
      this.drawGuide(this.g, tau, 1 / this.cs, false);
      const b = this.gb || (this.gb = document.createElement('canvas')), bx = b.getContext('2d');
      if (b.width !== this.gc.width || b.height !== this.gc.height) { b.width = this.gc.width; b.height = this.gc.height; }
      bx.filter = 'none'; bx.fillStyle = '#000'; bx.fillRect(0, 0, b.width, b.height);
      bx.filter = `blur(${(1.2 / this.cs).toFixed(2)}px)`; bx.drawImage(this.gc, 0, 0); bx.filter = 'none';
      this.cult.guide(b); this.lastGuide = tau;
      if (this.drawField) {
        // the state of each part (worked out, trail), drawn the same way into its own texture
        const fc = this.fcv || (this.fcv = document.createElement('canvas')), fx = fc.getContext('2d');
        if (fc.width !== this.gc.width || fc.height !== this.gc.height) { fc.width = this.gc.width; fc.height = this.gc.height; }
        fx.setTransform(1, 0, 0, 1, 0, 0); fx.globalCompositeOperation = 'source-over'; fx.fillStyle = '#000'; fx.fillRect(0, 0, fc.width, fc.height);
        fx.globalCompositeOperation = 'lighter'; fx.filter = `blur(${(3 / this.cs).toFixed(2)}px)`;
        fx.setTransform(1 / this.cs, 0, 0, 1 / this.cs, 0, 0); fx.lineCap = 'round'; fx.lineJoin = 'round';
        this.drawField(fx, tau); fx.filter = 'none';
        this.cult.field(fc);
      }
    }
    // as many walkers as the grown strands can feed: the opening's density, not a flood
    this.cult.knobs = this.knobs;
    this.cult.step(Math.min(128 * 64, Math.round(300 + (this.grown || 0) * 2.2)));
    this.steps++;
  }
  show(time) {
    // up to two flakes of food, set by people: [point, radius in css px, time it appears]
    const f = (this.story.flakes || []).map(([p, r, t0]) => { const [x, y] = this.px(p); return [[x / this.cs, y / this.cs, r * this.wk / this.cs], smooth01(t0 - 0.5, t0 + 0.5, this.tau)]; });
    while (f.length < 2) f.push([[-99, -99, 1], 0]);
    this.cult.display({ vw: this.M.W, vh: this.M.H, scale: this.cs, k: this.k, time, goal: f[0][0], goalA: f[0][1], goal2: f[1][0], goalA2: f[1][1], pulse: this.pulse ? 1 : 0 });
  }
  // stroke part of a path (a to b, 0..1 along it), in css pixels
  strokePart(c, pts, a = 0, b = 1) { const n = pts.length - 1, i0 = Math.max(0, Math.floor(a * n)), i1 = Math.min(n, Math.ceil(b * n)); if (i1 <= i0) return; c.beginPath(); for (let i = i0; i <= i1; i++) { const [x, y] = this.px(pts[i]); if (i === i0) c.moveTo(x, y); else c.lineTo(x, y); } c.stroke(); }
  // what to show when there is no WebGL: a still made beforehand
  setStill(key) { if (this.still) { const u = (window.__STILLS || {})[key]; if (u) this.still.src = u; else this.still.removeAttribute('src'); } }

}

class StoryScene extends Guided {
  // a small figure on a phone: thinner corridors, walkers kept a little closer
  get wk() { return Math.max(0.5, Math.min(1, this.M.s / 6.5)); }
  get knobs() { return phone() ? { tire: 10, jit: 0.5 } : null; }
  makeStory() { const st = storyPaths(); st.src = ST_S; st.flakes = [[ST_G, 15, 0]]; return st; }
  probeTau() { return ACT_T[this.act] + this.t; }
  build(k) {
    const L = [], lab = (html, x, y, cls, t0 = -1, t1 = 1e9, o) => L.push(Object.assign({ html, x, y, cls, t0, t1 }, o));
    lab('source:<br>the template', 55, 11, 'r');
    lab('goal, set<br>by people', 56, 86, 'r ok', -1, k === 3 ? 4.5 : k === 4 ? -1 : 1e9);
    // the words beside the picture say what happens; the picture names only what it shows
    if (k === 2) { lab('fed', 56, 58, 'ok', 3.0); lab('withered', 26, 62, 'l pale', 3.8); }
    if (k >= 3) lab('ahead', 56, 86, 'r ok', k === 3 ? 4.5 : -1);
    const cap = '', end = ACT_T[k + 1] - ACT_T[k];
    this.L = L; this.end = end; this.cap = cap;
    this.labels.innerHTML = L.map((l) => `<span class="lab ${l.cls} hide">${l.html}</span>`).join('');
    this.labEls = Array.from(this.labels.children);
    this.place();
  }
  setAct(k, still) {
    if (k === this.act && !still) return;
    if (k === this.act && still && this.t >= this.end) return;
    const back = k < this.act;
    this.act = k; this.build(k); this.t = still ? this.end + 2 : 0; this.dirty = true;
    if (this.now) this.now.textContent = this.cap;
    this.setStill('story' + k);
    if (this.live && back && this.tau > ACT_T[k] + 0.05) this.reset();
    if (this.live && still) this.fastForward(ACT_T[k + 1]);
  }
  replay() { const k = this.act; if (this.live) this.reset(); this.act = -1; this.setAct(k); }
  get busy() { return this.act >= 0; }
  frame(dt, now) {
    if (this.act < 0) return false;
    let moving;
    if (this.live && !RM) {
      // the culture lives in story time; when the reader jumps ahead it grows faster to catch up
      const tgt = ACT_T[this.act + 1], lag = ACT_T[this.act] - this.tau;
      const speed = lag > 0.3 ? 7 : 1;
      this.tau = Math.min(tgt, this.tau + dt * speed);
      let n = Math.round(this.tau * ST_RATE) - this.steps;
      if (n > 14) { n = 14; this.tau = (this.steps + n) / ST_RATE; }
      // at rest it still flows: one quiet step a frame
      if (n <= 0) n = 1;
      for (let i = 0; i < n; i++) this.simStep();
      if (this.steps > Math.round(this.tau * ST_RATE)) this.steps = Math.round(this.tau * ST_RATE); // keep story time
      this.show((now || 0) / 1000);
      this.t = this.tau - ACT_T[this.act];
      moving = true;
    } else {
      if (this.t < this.end + 1.5) this.t += dt;
      moving = this.t < this.end + 1.5;
      if (!moving && !this.dirty) return false;
    }
    this.dirty = false;
    this.labEls.forEach((el, i) => { const l = this.L[i]; el.classList.toggle('hide', !(this.t >= l.t0 && this.t < l.t1)); });
    return moving;
  }}
