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
  // it plays from the start each time it comes back into view after it has finished
  enter() { if (!this.started || this.t >= this.end) this.start(); }
  start() {
    this.started = true; this.tau = 0; this.t = 0;
    if (this.live) this.reset();
    if (RM) { this.t = this.end + 2; if (this.live) this.fastForward(this.end); }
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

class FadeScene extends LoopScene {
  constructor(fig, canvas, labels) { super(fig, canvas, labels); this.key = 'fade'; this.end = 15.6; this.buildLabels(); this.size(); }
  get ph() { return 100; }
  cw(feed) { return 6 + 10 * Math.min(2, feed); }
  makeStory() {
    const P = {}, N = [], flakes = [];
    // three tries that each find their own way: a zigzag, a swing to the right, a swing to the left
    const ways = [
      [[50, 9], [29, 25], [62, 42], [36, 60], [56, 74], [50, 86]],
      [[50, 9], [74, 20], [82, 46], [66, 70], [50, 86]],
      [[50, 9], [24, 19], [17, 46], [34, 66], [50, 86]],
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
          P['a' + k] = { path: lay(ways[k].map((p) => at(0, p)), 21 + k, 1.6, 0.5), grow: [t0, 3.4], feed: [[0, 1]], starve: k < 2 ? [t0 + 4.6, 1.8] : null, release: true };
          N.push({ p: food, r: k < 2 ? [[t0 + 3.2, 0], [t0 + 3.8, 9], [t0 + 4.6, 9], [t0 + 6.2, 0]] : [[t0 + 3.2, 0], [t0 + 3.8, 9]] });
        });
      } else {
        // with one: the first path stays, and each next try runs along it, faster and fuller
        P.b0 = { path: lay(ways[0].map((p) => at(1, p)), 21, 1.6, 0.5), grow: [0.3, 3.4], feed: [[0, 1], [4.6, 0.75], [6.8, 0.75], [8.4, 1.4], [13.3, 1.4], [14.3, 2.0]], starve: null };
        P.b1 = { path: lay(ways[0].map((p) => at(1, p)), 21, 1.6, 0.5), grow: [6.8, 1.4], feed: [[0, 0.5]], starve: null };
        P.b2 = { path: lay(ways[0].map((p) => at(1, p)), 21, 1.6, 0.5), grow: [13.3, 0.7], feed: [[0, 0.5]], starve: null };
        N.push({ p: food, r: [[3.5, 0], [4.1, 9], [8.2, 9], [9, 11], [14, 11], [15, 13]] });
      }
    }
    return { P, N, D: null, flakes, src: at(0, [50, 9]) };
  }
  labelList() {
    const L = [], [lx, ly] = this.off(0), [rx, ry] = this.off(1);
    const lab = (html, x, y, cls, t0 = -1, t1 = 1e9) => L.push({ html, x, y, cls, t0, t1 });
    lab('the path fades: the next starts from nothing', lx + 50, ly + 98, 'cap pale', 4.8);
    lab('the path stays: the next runs along it', rx + 50, ry + 98, 'cap ok', 4.8);
    return L;
  }
}

class DishScene extends LoopScene {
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
