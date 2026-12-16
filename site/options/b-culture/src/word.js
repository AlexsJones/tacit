// word.js: scene 1, the life of a word. The same story every time: strands follow set paths
// that wander a little, in the same living material as the page's veins. Five acts, one per step.
// Units are 0..100 on both axes, fitted into the figure; labels are placed in the same units.

const W_SP = [50, 5];
const W_GLASS = [14, 64];
const W_NODES = { NN: [31, 32], PA: [62.5, 50], PD: [69, 32], ME: [50, 75] };
// where each word's name sits: beside its node, on the side with clear ground (shared with scene 2)
const W_NAMES = { norm_name: [27.5, 32, 'l'], parse_date: [72.5, 32, 'r'], parse_amount: [59, 50, 'l'], month_end: [50, 81.5, 'c'] };
const W_ROW = [87, 94.5]; // the two rows under the picture: values, then what happened
const W_ROW2 = [86.5, 93.5]; // the same rows in step 3, where there is no name under the node
function wordPaths() {
  const tryWay = (n) => {
    const d = [21, 28, 35][n];
    const end = [[[36, 75.5], [44, 81]], [[40, 72.5], [46.5, 78.5]], [[44, 71], [50, 76]]][n];
    return [W_SP, [50 - (50 - d) * 0.32, 12], [d, 24], [d - 1, 43], [d + 3, 60], ...end];
  };
  const P = {};
  for (let n = 0; n < 3; n++) { P['A' + n] = lay(tryWay(n), 11 + n * 7, 0.9); P['B' + n] = lay(mirror(tryWay(n)), 41 + n * 5, 0.9); }
  // month_end: three nodes, each fused from a pair, feed one thicker vein. The outer nodes sit
  // in far enough that their names fit beside them on a 360px phone; parse_amount sits right of
  // centre, so its name has clear ground on its left, well away from the outer vein
  const { NN, PA, PD, ME } = W_NODES;
  P.nodes = { NN, PA, PD, ME };
  const nn0 = [W_SP, [42, 10], [35, 19], NN], nn1 = [W_SP, [46, 14], [38.5, 24], NN], vn = [NN, [27.5, 50], [35, 66], ME];
  P.nn = [lay(nn0, 3, 0.7), lay(nn1, 4, 0.7)];
  P.pd = [lay(mirror(nn0), 5, 0.7), lay(mirror(nn1), 6, 0.7)];
  P.pa = [lay([W_SP, [51.5, 18], [57, 36], PA], 7, 0.5), lay([W_SP, [53, 15], [61.5, 34], PA], 8, 0.5)];
  P.pa2 = [lay([W_SP, [51, 19], [56, 37], PA], 17, 0.6), lay([W_SP, [54, 15], [62.5, 35], PA], 18, 0.6)];
  P.vNN = lay(vn, 21, 0.8);
  P.vPD = lay(mirror(vn), 22, 0.8);
  P.vPA = lay([PA, [60, 59], [54.5, 67], ME], 23, 0.5);
  P.vPA2 = lay([PA, [62.5, 59], [55.5, 67], ME], 24, 0.5);
  P.split = [lay([PA, [60.5, 53], [58.5, 55.5]], 31, 0.2), lay([PA, [64.5, 53], [66.5, 55.5]], 32, 0.2)];
  return P;
}

class WordScene {
  constructor(fig, canvas, labels, now) {
    this.fig = fig; this.cv = canvas; this.labels = labels; this.now = now;
    this.ctx = canvas.getContext('2d');
    this.P = wordPaths();
    this.act = -1; this.t = 0; this.L = []; this.labEls = [];
    this.size();
  }
  size() {
    const W = this.fig.clientWidth || 300, H = this.fig.clientHeight || 300, k = Math.min(devicePixelRatio || 1, 2);
    this.cv.width = Math.round(W * k); this.cv.height = Math.round(H * k); this.k = k;
    // use the whole figure, stretching by at most a fifth either way
    const sx = Math.min(W, H * 1.2) / 100, sy = Math.min(H, W * 1.2) / 100, s = Math.min(sx, sy);
    this.M = { s, sx, sy, ox: (W - 100 * sx) / 2, oy: (H - 100 * sy) / 2, W, H };
    this.place(); this.dirty = true;
  }
  place() {
    const M = this.M;
    // rows under the picture are centred on the figure and may wrap, keeping 16px clear each side
    this.labEls.forEach((el, i) => {
      const l = this.L[i], row = /\brow\b/.test(l.cls);
      el.style.left = (row ? M.W / 2 : M.ox + l.x * M.sx).toFixed(1) + 'px'; el.style.top = (M.oy + l.y * M.sy).toFixed(1) + 'px';
      if (row) el.style.maxWidth = Math.max(120, Math.min(M.W - 32, innerWidth - 32)) + 'px';
      else if (l.w) el.style.width = (l.w * M.sx).toFixed(0) + 'px';
    });
  }
  build(k) {
    const P = this.P, S = [], N = [], L = [];
    const fine = { w0: 0.95, w1: 0.8 };
    const strand = (path, t0, dur, o) => S.push(Object.assign({ path, t0, dur }, fine, o));
    const node = (p, r, t0, o) => N.push(Object.assign({ p, r, t0 }, o));
    const lab = (html, x, y, cls, t0 = -1, t1 = 1e9, o) => L.push(Object.assign({ html, x, y, cls, t0, t1 }, o));
    node(W_SP, 2.3, -99);
    lab('spore: the language', 54, 4.6, 'r w', -1, 1e9, { w: 30 });
    this.glass = null; let cap, end;
    if (k <= 2) {
      const up = 0.55;
      if (k === 0) {
        strand(P.A0, 0.2, 2.6, { upto: up });
        lab('first version: a description and its code', 24, 30, 'r w', 1.6, 1e9, { w: 24 });
        cap = 'parse_amount: a first version'; end = 3.2;
      } else if (k === 1) {
        strand(P.A0, -9, 1, { upto: up }); strand(P.B0, 0.3, 2.6, { upto: up });
        lab('first version', 24, 30, 'r w', -1, 1e9, { w: 24 });
        lab('second version, written blind', 76, 30, 'l w', 1.8, 1e9, { w: 24 });
        lab('glass: the kernel', 50, 68.5, 'glass', 0.5);
        this.glass = 0.1; cap = 'a second version, written blind. Neither sees the other'; end = 3.2;
      } else {
        this.glass = -9;
        lab('glass: the kernel', 50, 68.5, 'glass', -1, 0.8);
        const val = (a, b, ok) => `<b>${a}</b><i>${ok ? '=' : '≠'}</i><b>${b}</b>`;
        // try 1, turn 2
        strand(P.A0, 0, 1.5, { from: up, blunt: true, paleAt: 2.3 }); strand(P.B0, 0, 1.5, { from: up, blunt: true, paleAt: 2.3 });
        lab(val('626.1', '626.10'), 50, W_ROW2[0], 'vals row', 1.5, 3.3);
        lab('turn 2 · turned away', 50, W_ROW2[1], 'out row', 2.3, 3.3);
        // try 2, turn 6
        strand(P.A1, 3.3, 2.4, { blunt: true, paleAt: 6.0 }); strand(P.B1, 3.3, 2.4, { blunt: true, paleAt: 6.0 });
        lab(val('626.1', '626.10'), 50, W_ROW2[0], 'vals row', 5.7, 7.1);
        lab('turn 6 · turned away again', 50, W_ROW2[1], 'out row', 6.0, 7.1);
        // try 3, turn 10: described more exactly
        lab('turn 10 · described more exactly', 50, W_ROW2[1], 'pale row', 7.1, 9.6);
        strand(P.A2, 7.2, 2.4, { w0: 1.05, w1: 0.95 }); strand(P.B2, 7.2, 2.4, { w0: 1.05, w1: 0.95 });
        node([50, 76], 2.6, 9.6, { flash: true });
        lab(val('626.10', '626.10', true), 50, W_ROW2[0], 'vals ok row', 9.6);
        lab('<span class="mo">turns 2, 6: turned away</span><br><span class="mk">turn 10: kept</span>', 50, W_ROW2[1], 'mix row', 9.6);
        cap = 'both run on the same input: £626.10'; end = 11;
      }
    } else {
      const { NN, PA, PD, ME } = P.nodes, pre = k === 4 ? -40 : 0, b4 = k === 4;
      const pair = (two, t0, o) => two.forEach((p) => strand(p, pre + t0, 1.2, Object.assign({ w0: 0.8, w1: 0.7 }, o)));
      pair(P.nn, 0.1); pair(P.pd, 0.4); pair(P.pa, 0.25, b4 ? { paleAt: 0.3 } : {});
      node(NN, 2.0, pre + 1.3); node(PD, 2.0, pre + 1.6); node(PA, 2.0, pre + 1.45, b4 ? { paleAt: 0.3 } : {});
      const name = (w, t0) => { const [x, y, a] = W_NAMES[w]; lab(w, x, y, (a === 'c' ? '' : a + ' ') + 'word', t0); };
      name('norm_name', pre + 1.4); name('parse_date', pre + 1.7); name('parse_amount', pre + 1.5);
      const thick = { w0: 1.9, w1: 2.5, root: 0.2 };
      strand(P.vNN, pre + 1.9, 2.0, thick); strand(P.vPD, pre + 1.9, 2.0, thick);
      strand(P.vPA, pre + 1.9, 2.0, Object.assign({}, thick, b4 ? { paleAt: 1.3 } : {}));
      node(ME, 3.6, pre + 3.9, Object.assign({ flash: true }, b4 ? { paleAt: 1.6 } : {}));
      lab('month_end', W_NAMES.month_end[0], W_NAMES.month_end[1], 'word big', pre + 4.0);
      if (!b4) { lab('built from three words', 50, W_ROW[0] + 1, 'ok row', 4.2); cap = 'month_end grows out of three words'; end = 5.2; }
      else {
        // caught again: the two versions inside parse_amount part
        P.split.forEach((p) => strand(p, 0.3, 0.8, { w0: 0.8, w1: 0.6, blunt: true, goneAt: 3.0 }));
        lab('<b>626.1</b><i>≠</i><b>626.10</b>', 50, W_ROW[0], 'vals row', 0.9, 3.2);
        lab('caught again, inside month_end', 50, W_ROW[1], 'out row', 0.4, 1.6);
        lab('no answer: everything built on it is opened again', 50, W_ROW[1], 'out row', 1.6, 3.2);
        // replaced with a better version, and both recover
        P.pa2.forEach((p) => strand(p, 3.2, 1.8, { w0: 0.85, w1: 0.75 }));
        node(PA, 2.1, 5.0, { flash: true });
        lab('replaced with a better version', 50, W_ROW[1], 'ok row', 3.2, 6.9);
        strand(P.vPA2, 5.3, 1.6, thick);
        node(ME, 3.6, 6.9, { flash: true });
        lab('month_end kept again', 50, W_ROW[1], 'ok row', 6.9);
        cap = 'parse_amount, caught again inside month_end, then replaced'; end = 8.2;
      }
    }
    this.S = S; this.N = N; this.L = L; this.end = end; this.cap = cap;
    this.labels.innerHTML = L.map((l) => `<span class="lab ${l.cls} hide">${l.html}</span>`).join('');
    this.labEls = Array.from(this.labels.children);
    this.place();
  }
  setAct(k, still) {
    if (k === this.act && !still) return;
    if (k === this.act && still && this.t >= this.end) return;
    this.act = k; this.build(k); this.t = still ? this.end + 2 : 0; this.dirty = true;
    if (this.now) this.now.textContent = this.cap;
  }
  replay() { const k = this.act; this.act = -1; this.setAct(k); }
  get busy() { return this.act >= 0 && this.t < this.end + 1.5; }
  draw(time) {
    const c = this.ctx, M = this.M, t = this.t;
    c.setTransform(this.k, 0, 0, this.k, 0, 0);
    c.clearRect(0, 0, M.W, M.H);
    if (this.glass != null) { // the glass: nothing grows through it
      const a = smooth01(this.glass, this.glass + 0.8, t);
      const x = M.ox + 50 * M.sx, y0 = M.oy + W_GLASS[0] * M.sy, y1 = M.oy + W_GLASS[1] * M.sy, w = Math.max(4, M.s * 1.1);
      const gr = c.createLinearGradient(x - w, 0, x + w, 0);
      gr.addColorStop(0, 'rgba(70,110,160,.45)'); gr.addColorStop(0.4, 'rgba(255,255,255,.95)'); gr.addColorStop(0.7, 'rgba(200,220,240,.7)'); gr.addColorStop(1, 'rgba(60,100,150,.4)');
      c.globalAlpha = a; c.fillStyle = gr; c.beginPath();
      if (c.roundRect) c.roundRect(x - w / 2, y0, w, y1 - y0, w / 2); else c.rect(x - w / 2, y0, w, y1 - y0);
      c.fill(); c.globalAlpha = 1;
    }
    const time2 = time || 0;
    for (const st of this.S) drawStrand(c, st, t, time2, M);
    for (const nd of this.N) drawNode(c, nd, t, time2, M);
  }
  frame(dt, now) {
    if (this.act < 0) return false;
    const moving = this.t < this.end + 1.5;
    if (moving) this.t += dt;
    if (!moving && !this.dirty) return false;
    this.draw((now || 0) / 1000); this.dirty = false;
    this.labEls.forEach((el, i) => { const l = this.L[i]; el.classList.toggle('hide', !(this.t >= l.t0 && this.t < l.t1)); });
    return moving;
  }
}
