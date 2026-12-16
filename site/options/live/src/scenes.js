// scenes.js: the two figures that play once when they come into view, in the same guided culture.
//   FadeScene (section 1): a path that fades, so the next strand starts from nothing; beside it
//   a path that stays, so the next one runs along it.
//   DishScene (section 2): two dishes with the same strands. On the left each grows alone and
//   dries up alone. On the right they share one body, and it thickens towards the food one found.
// Both lay two panels side by side on a wide screen and one above the other on a phone.

class LoopScene extends Guided {
  constructor(fig, canvas, labels) { super(fig, canvas, labels, null); this.started = false; }
  // side by side at every width: the point is the comparison, so both panels are always in view
  get tall() { return false; }
  cellSize() { return phone() ? 2 : 3; }
  get wk() { return Math.max(0.45, Math.min(1, this.M.s / 3.4)); }
  // labels sit under the panels, in the page's flow, never on the culture
  place() {}
  // two panels of 100 by `ph` units, 10 apart
  mapping(W, H) {
    const tall = this.tall, bw = tall ? 100 : 210, bh = tall ? 2 * this.ph + 10 : this.ph;
    const s = Math.min(W / bw, H / bh);
    return { s, sx: s, sy: s, ox: (W - bw * s) / 2, oy: (H - bh * s) / 2, W, H };
  }
  off(i) { return this.tall ? [0, i * (this.ph + 10)] : [i * 110, 0]; }
  size() {
    const t = this.tall + ':' + phone();
    if (this.layout !== undefined && t !== this.layout) { this.story = this.makeStory(); this.buildLabels(); if (this.live) this.gw = -1; }
    this.layout = t;
    super.size();
    this.setStill(this.key + (phone() && this.key === 'fade' ? '-phone' : '-wide'));
    this.vessels();
  }
  vessels() {}
  probeTau() { return this.tau; }
  buildLabels() {
    const L = this.labelList();
    this.L = L;
    this.labels.innerHTML = L.map((l) => `<span class="lab ${l.cls} hide">${l.html}</span>`).join('');
    this.labEls = Array.from(this.labels.children);
    this.place();
  }
  // it plays from the start each time it comes back into view after it has finished
  enter() { if (!this.started || this.t >= this.end) this.start(); }
  start() {
    this.started = true; this.tau = 0; this.t = 0;
    if (this.live) this.reset();
    // a still shows the end, so its labels show the end too
    if (RM || !this.live) { this.t = this.end + 2; if (this.live) this.fastForward(this.end); }
  }
  frame(dt, now) {
    if (!this.started) this.start();
    if (this.live && !RM) {
      this.tau = Math.min(this.end, this.tau + dt);
      let n = Math.round(this.tau * ST_RATE) - this.steps;
      if (n > 8) { n = 8; this.tau = (this.steps + n) / ST_RATE; }
      if (n <= 0) n = 1; // at rest it still flows
      for (let i = 0; i < n; i++) this.simStep();
      if (this.steps > Math.round(this.tau * ST_RATE)) this.steps = Math.round(this.tau * ST_RATE);
      this.show((now || 0) / 1000);
      this.t = this.tau;
    } else if (!this.live) { this.t = Math.min(this.end + 2, this.t + dt); this.tau = this.t; }
    this.labEls.forEach((el, i) => { const l = this.L[i]; el.classList.toggle('hide', !(this.t >= l.t0 && this.t < l.t1)); });
    return this.live ? !RM : this.t < this.end + 2;
  }
}

// Two wide, low strips, one above the other, each from a source on the left to food on the right.
class FadeScene extends LoopScene {
  constructor(fig, canvas, labels) { super(fig, canvas, labels); this.key = 'fade'; this.end = 18.5; this.buildLabels(); this.size(); }
  get ph() { return 44; }
  // each strip has a band above it for its label: two lines on a phone, one on a desktop
  get band() { return phone() ? 20 : 9; }
  // walkers kept near the vein, so fringes stay short and clear of the labels
  // what withers here leaves no husk: it is gone, and the next starts from nothing
  get knobs() { return { tire: 14, dry: 0.992 }; }
  get block() { return this.band + 44 + 4; }
  mapping(W, H) { const bw = 200, bh = 2 * this.block + 2, s = Math.min(W / bw, H / bh); return { s, sx: s, sy: s, ox: (W - bw * s) / 2, oy: (H - bh * s) / 2, W, H }; }
  off(i) { return [0, i * this.block]; }
  get wk() { return Math.max(0.45, Math.min(1, this.M.s / 3.6)); }
  cw(feed) { return 6 + 11 * Math.min(2.3, feed); }
  place() { Guided.prototype.place.call(this); }
  makeStory() {
    const P = {}, N = [], flakes = [], at = (i, p) => [p[0], p[1] + this.band - 4 + i * this.block];
    const S = [10, 27], F = [190, 27];
    // three tries that each find their own way
    const ways = [
      [S, [42, 16], [78, 36], [112, 20], [150, 34], F],
      [S, [36, 38], [70, 40], [104, 30], [140, 15], [170, 19], F],
      [S, [40, 20], [64, 12], [96, 18], [128, 38], [162, 37], F],
    ];
    const tries = [0.3, 6.3, 12.3];
    for (let i = 0; i < 2; i++) { N.push({ p: at(i, S), r: [[0, 6]] }); flakes.push([at(i, F), 13, 0]); }
    // top: each reaches the food, loses its flow and dries; the next sets off from nothing
    tries.forEach((t0, k) => {
      P['a' + k] = { path: lay(ways[k].map((p) => at(0, p)), 21 + k, 1.4, 0.5), grow: [t0, 3.6], feed: [[0, 0.7]], starve: k < 2 ? [t0 + 4.2, 1.2] : null };
      N.push({ p: at(0, F), r: k < 2 ? [[t0 + 3.4, 0], [t0 + 3.9, 7], [t0 + 4.4, 7], [t0 + 5.8, 0]] : [[t0 + 3.4, 0], [t0 + 3.9, 7]] });
    });
    // bottom: a thin vein reaches the food and stays; pulses of flow run along it, each leaving it fuller
    const pulses = [4.6, 8.0, 11.4, 14.8];
    // each pass leaves it plainly thicker
    const feed = [[0, 0.3]]; pulses.forEach((p, i) => { feed.push([p + 1.0, 0.3 + 0.5 * i]); feed.push([p + 1.8, 0.3 + 0.5 * (i + 1)]); });
    P.b = { path: lay(ways[0].map((p) => at(1, p)), 21, 1.4, 0.5), grow: [0.3, 3.6], feed, starve: null };
    N.push({ p: at(1, F), r: [[3.7, 0], [4.2, 7], [9, 8], [16, 10]] });
    return { P, N, D: null, flakes, src: at(0, S), pulses: pulses.map((t0) => ({ path: 'b', t0, dur: 1.5 })) };
  }
  // a pulse: rich food and a glow travelling along the vein
  extraGuide(c, tau, probe) {
    if (probe) return;
    for (const pu of this.story.pulses) {
      const u = (tau - pu.t0) / pu.dur; if (u < 0 || u > 1.15) continue;
      const pts = this.story.P[pu.path].path.pts, n = pts.length - 1, fade = u > 1 ? 1 - (u - 1) / 0.15 : 1;
      // a bead of flow with a short tail behind it
      for (let j = 0; j < 4; j++) {
        const uj = Math.min(1, u) - j * 0.025; if (uj < 0) break;
        const [x, y] = this.px(pts[Math.round(uj * n)]), r = (28 - 4 * j) * this.wk, a = fade * (1 - j * 0.22);
        const gr = c.createRadialGradient(x, y, 0, x, y, r);
        gr.addColorStop(0, `rgba(0,${Math.round(170 * a)},${Math.round(255 * a)},1)`); gr.addColorStop(0.6, `rgba(0,${Math.round(60 * a)},${Math.round(200 * a)},1)`); gr.addColorStop(1, 'rgba(0,0,0,0)');
        c.fillStyle = gr; c.beginPath(); c.arc(x, y, r, 0, 6.283); c.fill();
      }
    }
  }
  get pulse() { return 1; }
  labelList() {
    const L = [];
    const lab = (html, x, y, cls, t0 = -1, t1 = 1e9) => L.push({ html, x, y, cls, t0, t1, w: 180 });
    lab('the path fades: the next starts from nothing', 10, 1, 'abs pale', 0.5);
    lab('the path stays: the next runs along it', 10, 1 + this.block, 'abs ok', 0.5);
    return L;
  }
}

class DishScene extends LoopScene {
  // walkers kept close to their strands, so a strand alone stays alone and nothing leaves the glass
  get knobs() { return { feed: 2.0, jit: 0.3, tire: 40, dep: 1.0 }; }
  constructor(fig, canvas, labels) { super(fig, canvas, labels); this.key = 'dish'; this.end = 17; this.buildLabels(); this.size(); }
  get ph() { return 100; }
  // thinner corridors than a full figure, so a thickened strand stands out from a plain one
  cw(feed) { return 5 + 9 * Math.min(2.4, feed); }
  makeStory() {
    const P = {}, N = [], flakes = [], rad = (d) => d * Math.PI / 180;
    let src;
    for (let d = 0; d < 2; d++) {
      const [dx, dy] = this.off(d), C = [50 + dx, 50 + dy], pt = (r, a) => [C[0] + r * Math.cos(rad(a)), C[1] + r * Math.sin(rad(a))];
      // the food, off to one side; strand 3 is the one that finds it
      const F = pt(24, 162);
      flakes.push([F, 15, 0]);
      const ends = [];
      for (let i = 0; i < 5; i++) {
        const a = -90 + 72 * i, s0 = pt(39, a), e = i === 3 ? F : pt(19, a + 36);
        ends.push(e);
        if (!src) src = s0;
        N.push({ p: s0, r: [[0, 5]] });
        // the same five strands in both dishes: same paths, same times
        const way = [s0, pt(30, a + 14), pt(21, a + 30), e], grow = [0.3 + 0.5 * i, 3.2], seed = 40 + i;
        if (d === 0) {
          // alone: each finds its own way, and when its flow fails, it dries; the one that found food keeps it to itself, and dries too
          P['L' + i] = { path: lay(way, seed, 1.5, 0.5), grow, feed: i === 3 ? [[0, 1], [4.4, 1.6]] : [[0, 1]], starve: i === 3 ? [12.2, 3] : [6.4 + 0.9 * i, 2.6] };
        } else {
          // one body: the same strands; after food is found the whole body feeds it
          P['R' + i] = { path: lay(way, seed, 1.5, 0.5), grow, feed: [[0, 0.8], [6.5, 0.8], [10, 1]], taper: [1, 1], later: i === 3 ? [1.3, 2.6] : i === 2 || i === 4 ? [0.5, 1.0] : [0.35, 0.45] };
        }
      }
      if (d === 1) {
        // the strands join into one body, a ring through their inner ends; where it meets the food,
        // the flow from every part of the body gathers, so the strands thicken towards it
        const ring = [ends[0], ends[1], ends[2], F, ends[4]];
        for (let i = 0; i < 5; i++) {
          const a = ring[i], b = ring[(i + 1) % 5], m = [(a[0] + b[0]) / 2 + (a[0] + b[0] - 2 * C[0]) * 0.12, (a[1] + b[1]) / 2 + (a[1] + b[1] - 2 * C[1]) * 0.12];
          // which way the flow runs along this part of the ring: towards the food
          const toF = [[0.4, 0.4], [0.45, 1.0], [1.0, 2.6], [2.6, 1.0], [1.0, 0.45]][i];
          P['J' + i] = { path: lay([a, m, b], 60 + i, 1.2, 0.5), grow: [3.6 + 0.3 * i, 1.8], feed: [[0, 0.7], [6.5, 0.7], [10, 1]], taper: [1, 1], later: toF };
        }
      }
      N.push({ p: F, r: d === 0 ? [[4.4, 0], [5.2, 8], [12.2, 8], [14.5, 0]] : [[4.4, 0], [5.2, 8], [9, 13], [12, 19]] });
    }
    return { P, N, D: null, flakes, src };
  }
  vessels() {
    const box = this.fig.querySelector('.vessels'); if (!box) return;
    box.innerHTML = [0, 1].map((d) => { const [dx, dy] = this.off(d), [x, y] = this.px([50 + dx, 50 + dy]), r = 46 * this.M.s; return `<i style="left:${(x - r).toFixed(1)}px;top:${(y - r).toFixed(1)}px;width:${(2 * r).toFixed(1)}px;height:${(2 * r).toFixed(1)}px"></i>`; }).join('');
  }
  labelList() {
    const L = [], [lx, ly] = this.off(0), [rx, ry] = this.off(1);
    const lab = (html, x, y, cls, t0 = -1, t1 = 1e9) => L.push({ html, x, y, cls, t0, t1 });
    lab('alone: each grows and dries up alone', lx + 50, ly + 103, 'cap pale', 0.5);
    lab('one body: it thickens towards the food one found', rx + 50, ry + 103, 'cap ok', 0.5);
    return L;
  }
}

// Section 4, first figure: from asked to worked out. One way from a source to the goal, in three
// steps. Each step starts as a question to an agent: a loose braid of strands, still searching.
// When a word answers it, the braid gives way to one firm tube: worked out, with no model. Later
// the middle word fails: its tube softens, and the step is asked again until it settles once more.
const SET_T = [4.6, 6.2, 7.8], SET_FAIL = 11.0, SET_AGAIN = 14.6;
class SettleScene extends LoopScene {
  constructor(fig, canvas, labels) { super(fig, canvas, labels); this.key = 'settle'; this.end = 18; this.buildLabels(); this.size(); }
  get ph() { return 46; }
  get band() { return 12; }
  get knobs() { return { tire: 12, jit: 0.55 }; }
  mapping(W, H) { const bw = 200, bh = this.ph + this.band, s = Math.min(W / bw, H / bh); return { s, sx: s, sy: s, ox: (W - bw * s) / 2, oy: (H - bh * s) / 2, W, H }; }
  get wk() { return Math.max(0.45, Math.min(1, this.M.s / 3.2)); }
  place() { Guided.prototype.place.call(this); }
  // when each step is firm, 0..1
  firm(k, t) {
    const T = SET_T[k], on = smooth01(T + 0.3, T + 1.4, t);
    if (k !== 1) return on;
    return on * (1 - smooth01(SET_FAIL, SET_FAIL + 0.6, t)) + smooth01(SET_AGAIN + 0.3, SET_AGAIN + 1.4, t);
  }
  makeStory() {
    const P = {}, y = 23, nodes = [[8, y], [70, y], [132, y], [192, y]];
    for (let k = 0; k < 3; k++) {
      const [a, b] = [nodes[k], nodes[k + 1]], mx = (a[0] + b[0]) / 2, T = SET_T[k], grow = [0.3 + 1.4 * k, 2.2];
      const fail = k === 1;
      // the searching braid: two loose strands either side of the way
      const braidStarve = fail ? [[T, 0], [T + 1.2, 1], [SET_FAIL + 0.6, 1], [SET_FAIL + 1.3, 0], [SET_AGAIN, 0], [SET_AGAIN + 1.2, 1]] : [[T, 0], [T + 1.2, 1]];
      P['u' + k] = { path: lay([a, [a[0] + 14, y - 10], [mx, y - 13], [b[0] - 14, y - 9], b], 70 + k, 2.2, 0.5), grow, feed: [[0, 0.7]], starveK: braidStarve, starveSpan: [0.2, 0.8] };
      P['d' + k] = { path: lay([a, [a[0] + 16, y + 9], [mx + 4, y + 13], [b[0] - 12, y + 10], b], 80 + k, 2.2, 0.5), grow: [grow[0] + 0.3, grow[1]], feed: [[0, 0.7]], starveK: braidStarve, starveSpan: [0.2, 0.8] };
      // the way itself: wide and thin while asked, narrow and rich once worked out
      const wideK = fail ? [[T, 1.1], [T + 1, 0.42], [SET_FAIL, 0.42], [SET_FAIL + 0.8, 1.1], [SET_AGAIN, 1.1], [SET_AGAIN + 1, 0.42]] : [[T, 1.1], [T + 1, 0.42]];
      const feed = fail ? [[T, 0.7], [T + 1, 1.6], [SET_FAIL, 1.6], [SET_FAIL + 0.8, 0.7], [SET_AGAIN, 0.7], [SET_AGAIN + 1, 1.6]] : [[T, 0.7], [T + 1, 1.6]];
      P['c' + k] = { path: lay([a, [mx, y + (k === 1 ? -2 : 2)], b], 90 + k, 1.6, 0.5), grow, feed, wideK,
        // when the word fails, the flow falters for a moment
        starveK: fail ? [[SET_FAIL, 0], [SET_FAIL + 0.4, 0.7], [SET_FAIL + 0.9, 0.7], [SET_FAIL + 1.5, 0]] : null };
    }
    const N = [{ p: nodes[0], r: [[0, 7]] }, { p: nodes[1], r: [[1.4, 0], [2.4, 7]] }, { p: nodes[2], r: [[2.8, 0], [3.8, 7]] }, { p: nodes[3], r: [[4.0, 0], [4.8, 7]] }];
    return { P, N, D: null, flakes: [[nodes[3], 11, 0]], src: nodes[0], nodes };
  }
  drawField(c) {
    const t = this.tau, P = this.story.P;
    for (let k = 0; k < 3; k++) {
      const f = this.firm(k, t); if (f <= 0.01) continue;
      c.strokeStyle = `rgb(${Math.round(255 * f)},0,0)`; c.lineWidth = 26 * this.wk;
      this.strokePart(c, P['c' + k].path.pts, 0, 1);
    }
  }
  labelList() {
    const L = [], y = this.ph + 1.5, nd = [8, 70, 132, 192];
    const lab = (html, k, cls, t0, t1 = 1e9) => L.push({ html, x: (nd[k] + nd[k + 1]) / 2, y, cls: 'abs c ' + cls, t0, t1 });
    for (let k = 0; k < 3; k++) {
      const T = SET_T[k] + 0.9;
      lab('asked', k, 'pale', 0.4, T);
      if (k === 1) { lab('worked out', k, 'ok', T, SET_FAIL); lab('asked again', k, 'pale', SET_FAIL, SET_AGAIN + 0.9); lab('worked out', k, 'ok', SET_AGAIN + 0.9); }
      else lab('worked out', k, 'ok', T);
    }
    return L;
  }
}

// Section 4, second figure: a trail. A branch reaches the right outcome, and a trail is laid on every
// part of it, from the goal back to the source. The trail fades. A second run sets off, finds the
// trail, follows it and takes the part; it too arrives, and the trail is laid again on all it used.
// The upper part, which the second run did not use, goes on fading.
const TR_LAY = 4.6, TR_AGAIN = 12.6;
class TrailScene extends LoopScene {
  constructor(fig, canvas, labels) { super(fig, canvas, labels); this.key = 'trail'; this.end = 20; this.buildLabels(); this.size(); }
  get ph() { return 60; }
  get band() { return 12; }
  get knobs() { return { tire: 14 }; }
  mapping(W, H) { const bw = 200, bh = this.ph + this.band, s = Math.min(W / bw, H / bh); return { s, sx: s, sy: s, ox: (W - bw * s) / 2, oy: (H - bh * s) / 2, W, H }; }
  get wk() { return Math.max(0.45, Math.min(1, this.M.s / 3.2)); }
  cw(feed) { return 10 + 12 * Math.min(2, feed); }
  place() { Guided.prototype.place.call(this); }
  makeStory() {
    const S = [8, 34], G = [192, 32], P = {};
    // the first run: up and over, to the goal
    const up = lay([S, [42, 15], [88, 10], [128, 14], [158, 22], G], 101, 1.4, 0.5);
    P.up = { path: up, grow: [0.3, 4.0], feed: [[0, 1], [6, 1], [12, 0.7]] };
    // a run that ends somewhere wrong: no trail, and it withers
    P.lost = { path: lay([S, [38, 44], [70, 50], [96, 56]], 102, 1.4, 0.5), grow: [0.8, 3.2], feed: [[0, 0.9]], starve: [6.4, 2.6] };
    // the second run: it sets off low, finds the trail, and follows it
    const join = up.pts[Math.round(up.pts.length * 0.7)];
    P.low = { path: lay([S, [36, 46], [70, 47], [100, 40]], 103, 1.4, 0.5), grow: [6.6, 2.6], feed: [[0, 1]] };
    P.take = { path: lay([[100, 40], [118, 30], join], 104, 0.8, 0.5), grow: [9.2, 1.4], feed: [[0, 1]] };
    // the part it takes: from where it joins to the goal
    const tail = up.pts.slice(Math.round(up.pts.length * 0.7));
    P.taken = { path: { pts: tail, len: tail.length * 0.5 }, grow: [10.6, 1.4], feed: [[0, 0], [10.6, 0], [11.4, 1.2]] };
    const N = [{ p: S, r: [[0, 6]] }, { p: G, r: [[4.0, 0], [4.6, 7], [12, 7], [12.6, 9]] }];
    return { P, N, D: null, flakes: [[G, 12, 0]], src: S };
  }
  // how bright the trail is on the first run's parts, and on the second's
  trail(t) {
    const first = t < TR_LAY ? 0 : smooth01(TR_LAY, TR_LAY + 0.6, t) * Math.exp(-Math.max(0, t - TR_LAY - 1.4) / 4.2);
    const second = t < TR_AGAIN ? 0 : smooth01(TR_AGAIN, TR_AGAIN + 0.6, t) * Math.exp(-Math.max(0, t - TR_AGAIN - 1.4) / 6);
    // light runs back from the goal to the source as it is laid
    return { first, second, run1: smooth01(TR_LAY, TR_LAY + 1.3, t), run2: smooth01(TR_AGAIN, TR_AGAIN + 1.3, t) };
  }
  drawField(c) {
    const P = this.story.P, tr = this.trail(this.tau), w = 50 * this.wk;
    const lay1 = (pts, a, run) => {
      if (a <= 0.01) return; const v = Math.round(255 * Math.min(1, a));
      c.filter = `blur(${(9 / this.cs).toFixed(2)}px)`; c.strokeStyle = `rgb(0,${v},0)`; c.lineWidth = w; this.strokePart(c, pts, 1 - run, 1);
      c.filter = `blur(${(2 / this.cs).toFixed(2)}px)`; c.strokeStyle = `rgb(0,0,${v})`; c.lineWidth = 8 * this.wk; this.strokePart(c, pts, 1 - run, 1);
    };
    // the second run's trail sits on top of what is left of the first on the part they share
    lay1(P.up.path.pts, tr.first * (tr.second > 0 ? 1 - 0.6 * smooth01(TR_AGAIN, TR_AGAIN + 0.6, this.tau) : 1), tr.run1);
    if (tr.second > 0) {
      // every part that was there in the second run, from the goal back to the source
      const parts = [P.taken.path.pts, P.take.path.pts, P.low.path.pts];
      const r = tr.run2 * 3;
      parts.forEach((pts, i) => lay1(pts, tr.second, Math.max(0, Math.min(1, r - i))));
    }
  }
  labelList() {
    const L = [], y = this.ph + 1.5;
    const lab = (html, cls, t0, t1 = 1e9) => L.push({ html, x: 100, y, cls: 'abs c ' + cls, t0, t1 });
    lab('a right outcome leaves a trail', 'ok', TR_LAY, 8.6);
    lab('the trail fades', 'pale', 8.6, 10.2);
    lab('another run follows it', 'ok', 10.2, TR_AGAIN);
    lab('it is laid again', 'ok', TR_AGAIN);
    return L;
  }
}
