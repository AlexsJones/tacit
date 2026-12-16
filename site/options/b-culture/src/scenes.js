// scenes.js: the two figures that play once when they come into view, in the same guided culture.
//   FadeScene (section 1): a path that fades, so the next strand starts from nothing; beside it
//   a path that stays, so the next one runs along it.
//   DishScene (section 2): two dishes with the same strands. On the left each grows alone and
//   dries up alone. On the right they share one body, and it thickens towards the food one found.
// Both lay two panels side by side on a wide screen and one above the other on a phone.

class LoopScene extends Guided {
  constructor(fig, canvas, labels) { super(fig, canvas, labels, null); this.started = false; }
  get tall() { return (this.fig.clientWidth || 300) < (this.fig.clientHeight || 300) * 1.25; }
  // two panels of 100 by `ph` units, 10 apart
  mapping(W, H) {
    const tall = W < H * 1.25, bw = tall ? 100 : 210, bh = tall ? 2 * this.ph + 10 : this.ph;
    const s = Math.min(W / bw, H / bh);
    return { s, sx: s, sy: s, ox: (W - bw * s) / 2, oy: (H - bh * s) / 2, W, H };
  }
  off(i) { return this.tall ? [0, i * (this.ph + 10)] : [i * 110, 0]; }
  size() {
    const t = this.tall;
    if (this.layout !== undefined && t !== this.layout) { this.story = this.makeStory(); this.buildLabels(); if (this.live) this.gw = -1; }
    this.layout = t;
    super.size();
    this.setStill(this.key + (t ? '-tall' : '-wide'));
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
  start() { this.started = true; if (this.live) this.reset(); this.tau = 0; this.t = 0; if (this.live && RM) this.fastForward(this.end); }
  frame(dt, now) {
    if (!this.started) this.start();
    if (this.live && !RM) {
      this.tau = Math.min(this.end, this.tau + dt);
      let n = Math.round(this.tau * ST_RATE) - this.steps;
      if (n > 6) { n = 6; this.tau = (this.steps + n) / ST_RATE; }
      if (n <= 0) n = 1; // at rest it still flows
      for (let i = 0; i < n; i++) this.simStep();
      if (this.steps > Math.round(this.tau * ST_RATE)) this.steps = Math.round(this.tau * ST_RATE);
      this.show((now || 0) / 1000);
      this.t = this.tau;
    } else if (!this.live) { this.t = Math.min(this.end + 2, this.t + dt); this.tau = this.t; }
    else this.t = this.tau;
    this.labEls.forEach((el, i) => { const l = this.L[i]; el.classList.toggle('hide', !(this.t >= l.t0 && this.t < l.t1)); });
    return this.live ? !RM : this.t < this.end + 2;
  }
}

class FadeScene extends LoopScene {
  constructor(fig, canvas, labels) { super(fig, canvas, labels); this.key = 'fade'; this.end = 20; this.buildLabels(); this.size(); }
  get ph() { return 100; }
  makeStory() {
    const P = {}, N = [], flakes = [];
    const ways = [
      [[50, 9], [30, 26], [62, 40], [38, 57], [58, 71], [50, 86]],
      [[50, 9], [72, 23], [41, 36], [70, 54], [35, 69], [50, 86]],
      [[50, 9], [27, 22], [47, 47], [25, 62], [61, 75], [50, 86]],
    ];
    const at = (i, p) => { const [dx, dy] = this.off(i); return [p[0] + dx, p[1] + dy]; };
    const tries = [0.3, 6.8, 13.3];
    for (let i = 0; i < 2; i++) {
      const src = at(i, [50, 9]), food = at(i, [50, 86]);
      N.push({ p: src, r: [[0, 7]] });
      flakes.push([food, 15, 0]);
      if (i === 0) {
        // without a language: each try finds its own way, reaches the food, and fades
        tries.forEach((t0, k) => {
          P['a' + k] = { path: lay(ways[k].map((p) => at(0, p)), 21 + k, 1.6, 0.5), grow: [t0, 3.4], feed: [[0, 1]], starve: [t0 + 4.6, 1.8] };
          N.push({ p: food, r: [[t0 + 3.2, 0], [t0 + 3.8, 9], [t0 + 4.6, 9], [t0 + 6.2, 0]] });
        });
      } else {
        // with one: the first path stays, and each next try runs along it, faster and fuller
        P.b0 = { path: lay(ways[0].map((p) => at(1, p)), 21, 1.6, 0.5), grow: [0.3, 3.4], feed: [[0, 1], [4.6, 0.75], [6.8, 0.75], [8.4, 1.4], [13.3, 1.4], [14.3, 2.0]], starve: null };
        P.b1 = { path: lay(ways[0].map((p) => at(1, p)), 22, 1.6, 0.5), grow: [6.8, 1.4], feed: [[0, 0.5]], starve: null };
        P.b2 = { path: lay(ways[0].map((p) => at(1, p)), 23, 1.6, 0.5), grow: [13.3, 0.7], feed: [[0, 0.5]], starve: null };
        N.push({ p: food, r: [[3.5, 0], [4.1, 9], [8.2, 9], [9, 11], [14, 11], [15, 13]] });
      }
    }
    return { P, N, D: null, flakes, src: at(0, [50, 9]) };
  }
  labelList() {
    const L = [], [lx, ly] = this.off(0), [rx, ry] = this.off(1);
    const lab = (html, x, y, cls, t0 = -1, t1 = 1e9) => L.push({ html, x, y, cls, t0, t1, w: 92 });
    lab('the path fades: the next starts from nothing', lx + 50, ly + 98, 'cap pale', 4.8);
    lab('the path stays: the next runs along it', rx + 50, ry + 98, 'cap ok', 4.8);
    return L;
  }
}

class DishScene extends LoopScene {
  constructor(fig, canvas, labels) { super(fig, canvas, labels); this.key = 'dish'; this.end = 16; this.buildLabels(); this.size(); }
  get ph() { return 108; }
  makeStory() {
    const P = {}, N = [], flakes = [], R = 38, rad = (d) => d * Math.PI / 180;
    let src;
    for (let d = 0; d < 2; d++) {
      const [dx, dy] = this.off(d), C = [50 + dx, 50 + dy], pt = (r, a) => [C[0] + r * Math.cos(rad(a)), C[1] + r * Math.sin(rad(a))];
      const F = [C[0] - 13, C[1] + 11];
      flakes.push([F, 12, 0]);
      const mids = [];
      for (let i = 0; i < 5; i++) {
        const a = -90 + 72 * i, s0 = pt(R, a), m = pt(23, a + 20), e = i === 3 ? F : pt(11, a + 44);
        mids.push(m);
        if (!src) src = s0;
        N.push({ p: s0, r: [[0, 6]] });
        const grow = [0.3 + 0.45 * i, 2.2], seed = 40 + i;
        if (d === 0) {
          // alone: each strand finds its own way; the one that finds food keeps it to itself
          P[`L${i}a`] = { path: lay([s0, pt(31, a + 8), m], seed, 1.4, 0.5), grow, feed: [[0, 1]], starve: i === 3 ? [11.5, 3] : [5.2 + 0.9 * i, 2.6] };
          P[`L${i}b`] = { path: lay([m, pt(17, a + 32), e], seed + 9, 1.4, 0.5), grow: [grow[0] + 2.1, 1.8], feed: i === 3 ? [[0, 1], [4.6, 1.5]] : [[0, 1]], starve: i === 3 ? [11.5, 3] : [5.0 + 0.9 * i, 2.6] };
        } else {
          // one body: the same strands, joined; where one finds food, all of it thickens towards it
          P[`R${i}a`] = { path: lay([s0, pt(31, a + 8), m], seed, 1.4, 0.5), grow, feed: [[0, 1], [6, 1], [8, 1.8]] };
          P[`R${i}b`] = { path: lay([m, pt(17, a + 32), e], seed + 9, 1.4, 0.5), grow: [grow[0] + 2.1, 1.8], feed: i === 3 ? [[0, 1], [6, 1], [8, 2]] : [[0, 1]], starve: i === 3 ? null : [6.8, 2.6] };
          if (i !== 3) P[`R${i}t`] = { path: lay([m, [(m[0] + F[0]) / 2 + 3, (m[1] + F[1]) / 2 - 2], F], seed + 17, 1.6, 0.5), grow: [5.6 + 0.35 * i, 2.4], feed: [[0, 1], [8, 1.8]] };
        }
      }
      if (d === 1) for (let i = 0; i < 5; i++) {
        const a = mids[i], b = mids[(i + 1) % 5], c = pt(26, -90 + 72 * i + 56);
        P[`R${i}j`] = { path: lay([a, c, b], 60 + i, 1.2, 0.5), grow: [2.6 + 0.35 * i, 1.8], feed: [[0, 0.9], [7, 0.9], [9, 0.5]] };
      }
      N.push({ p: F, r: d === 0 ? [[4.6, 0], [5.4, 7], [11.5, 7], [14, 0]] : [[4.6, 0], [5.4, 7], [8, 9], [10, 13]] });
    }
    return { P, N, D: null, flakes, src };
  }
  vessels() {
    const box = this.fig.querySelector('.vessels'); if (!box) return;
    box.innerHTML = [0, 1].map((d) => { const [dx, dy] = this.off(d), [x, y] = this.px([50 + dx, 50 + dy]), r = 46 * this.M.s; return `<i style="left:${(x - r).toFixed(1)}px;top:${(y - r).toFixed(1)}px;width:${(2 * r).toFixed(1)}px;height:${(2 * r).toFixed(1)}px"></i>`; }).join('');
  }
  labelList() {
    const L = [], [lx, ly] = this.off(0), [rx, ry] = this.off(1);
    const lab = (html, x, y, cls, t0 = -1, t1 = 1e9) => L.push({ html, x, y, cls, t0, t1, w: 96 });
    lab('alone: each grows alone, and dries up alone', lx + 50, ly + 103, 'cap pale', 0.5);
    lab('one body: where one finds food, all of it thickens towards it', rx + 50, ry + 103, 'cap ok', 0.5);
    return L;
  }
}
