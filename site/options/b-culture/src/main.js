// main.js: lays the culture out around the page, runs it, and drives the three scenes.
const $ = (s, r = document) => r.querySelector(s);
const $$ = (s, r = document) => Array.from(r.querySelectorAll(s));
const RM = matchMedia('(prefers-reduced-motion: reduce)').matches;
const canvas = $('#culture');
const COLONIES = [
  { name: 'mould yellow', c: [0.86, 0.64, 0.05], css: '#d9a90f' },
  { name: 'methylene blue', c: [0.16, 0.37, 0.70], css: '#2f5fa8' },
  { name: 'malachite green', c: [0.12, 0.50, 0.33], css: '#1f8054' },
  { name: 'crystal violet', c: [0.40, 0.20, 0.64], css: '#6a3fa0' },
];
const phone = () => document.documentElement.clientWidth < 700;

/* ---------- layout: walls where words sit ---------- */
function measure() {
  const vw = document.documentElement.clientWidth, docH = Math.ceil(document.documentElement.scrollHeight), sy = scrollY;
  const walls = [];
  const page = (r) => ({ x: r.left, y: r.top + sy, w: r.width, h: r.height });
  for (const el of $$('[data-wall], .readout, .spore b, .word-pin, .dish-fig figcaption')) { const r = el.getBoundingClientRect(); if (r.width && r.height) walls.push(page(r)); }
  const ino = $('#spore i').getBoundingClientRect();
  const origin = { x: ino.left + ino.width / 2, y: ino.top + sy + ino.height / 2 };
  const d = $('#dish').getBoundingClientRect();
  const dish = { x: d.left + d.width * (140 / 280), y: d.top + sy + d.height * (120 / 240), r: d.width * (100 / 280) };
  return { vw, docH, walls, origin, dish };
}
function drawMask(L, W, H, s) {
  const c = document.createElement('canvas'); c.width = W; c.height = H;
  const x = c.getContext('2d');
  x.fillStyle = '#000'; x.fillRect(0, 0, W, H);
  x.fillStyle = 'rgb(255,0,0)';
  const pad = phone() ? 6 : 16;
  for (const r of L.walls) x.fillRect((r.x - pad) / s, (r.y - pad) / s, (r.w + pad * 2) / s, (r.h + pad * 2) / s);
  x.beginPath(); x.arc(L.dish.x / s, L.dish.y / s, (L.dish.r + 10) / s, 0, Math.PI * 2); x.fill();
  x.globalCompositeOperation = 'lighter';
  x.filter = `blur(${Math.round(30 / s)}px)`; x.fillStyle = 'rgb(0,0,160)';
  for (const r of L.walls) x.fillRect((r.x - 24) / s, (r.y - 24) / s, (r.w + 48) / s, (r.h + 48) / s);
  x.filter = 'none';
  x.fillStyle = 'rgb(0,255,0)'; x.beginPath(); x.arc(L.origin.x / s, L.origin.y / s, Math.max(2, 9 / s), 0, Math.PI * 2); x.fill();
  return c;
}

/* ---------- the dish ---------- */
function dishLayout() {
  const N = 200, origin = [100, 18], goal = [100, 182], blobs = [];
  let guard = 0;
  while (blobs.length < 5 && guard++ < 400) {
    const b = { x: 35 + Math.random() * 130, y: 60 + Math.random() * 85, r: 7 + Math.random() * 8 };
    if (Math.hypot(b.x - 100, b.y - 100) + b.r > 84) continue;
    if (blobs.some((o) => Math.hypot(o.x - b.x, o.y - b.y) < o.r + b.r + 22)) continue;
    blobs.push(b);
  }
  const c = document.createElement('canvas'); c.width = N; c.height = N;
  const x = c.getContext('2d');
  x.fillStyle = '#000'; x.fillRect(0, 0, N, N);
  x.fillStyle = 'rgb(255,0,0)';
  for (const b of blobs) { x.beginPath(); x.ellipse(b.x, b.y, b.r * 1.25, b.r * 0.8, b.x * .03, 0, Math.PI * 2); x.fill(); }
  x.globalCompositeOperation = 'lighter';
  x.fillStyle = 'rgb(0,200,0)'; x.beginPath(); x.arc(origin[0], origin[1], 3.5, 0, Math.PI * 2); x.fill();
  x.fillStyle = 'rgb(0,0,255)'; x.beginPath(); x.arc(goal[0], goal[1], 5, 0, Math.PI * 2); x.fill();
  return { N, origin, goal, blobs, mask: c };
}
function colonyParams() {
  const gw = shuffle([0.05, 0.034, 0.022, 0.012]).map((g) => g * (0.85 + Math.random() * 0.3));
  const sa = [0, 1, 2, 3].map(() => 0.35 + Math.random() * 0.5), ra = [0, 1, 2, 3].map(() => 0.25 + Math.random() * 0.4), so = [0, 1, 2, 3].map(() => 5 + Math.random() * 6);
  const lanes = shuffle([38, 78, 122, 162]);
  const wx = lanes, wy = lanes.map(() => 80 + Math.random() * 40);
  const order = shuffle([0, 1, 2, 3]), stamina = [0, 0, 0, 0];
  stamina[order[0]] = Infinity; stamina[order[1]] = 420 + Math.random() * 200; stamina[order[2]] = 600 + Math.random() * 260; stamina[order[3]] = 800 + Math.random() * 500;
  return { gw, sa, ra, so, wx, wy, stamina };
}
function shuffle(a) { for (let i = a.length - 1; i > 0; i--) { const j = (Math.random() * (i + 1)) | 0; [a[i], a[j]] = [a[j], a[i]]; } return a; }
function traceBack(N, val, from, to) {
  const n = N * N, dist = new Float64Array(n).fill(Infinity), prev = new Int32Array(n).fill(-1);
  const heap = [], push = (d, i) => { heap.push([d, i]); let k = heap.length - 1; while (k) { const p = (k - 1) >> 1; if (heap[p][0] <= heap[k][0]) break; [heap[p], heap[k]] = [heap[k], heap[p]]; k = p; } };
  const pop = () => { const top = heap[0], last = heap.pop(); if (heap.length) { heap[0] = last; let k = 0; for (;;) { const l = 2 * k + 1, r = l + 1; let m = k; if (l < heap.length && heap[l][0] < heap[m][0]) m = l; if (r < heap.length && heap[r][0] < heap[m][0]) m = r; if (m === k) break; [heap[m], heap[k]] = [heap[k], heap[m]]; k = m; } } return top; };
  const s = Math.round(from[1]) * N + Math.round(from[0]), t = Math.round(to[1]) * N + Math.round(to[0]);
  dist[s] = 0; push(0, s);
  const nb = [[1, 0, 1], [-1, 0, 1], [0, 1, 1], [0, -1, 1], [1, 1, 1.414], [1, -1, 1.414], [-1, 1, 1.414], [-1, -1, 1.414]];
  while (heap.length) {
    const [d, i] = pop(); if (d > dist[i]) continue; if (i === t) break;
    const x = i % N, y = (i / N) | 0;
    for (const [dx, dy, w] of nb) {
      const X = x + dx, Y = y + dy; if (X < 0 || Y < 0 || X >= N || Y >= N) continue;
      const j = Y * N + X, v = val[j];
      const nd = d + w / (0.004 + v * v);
      if (nd < dist[j]) { dist[j] = nd; prev[j] = i; push(nd, j); }
    }
  }
  const pts = []; for (let i = t; i !== -1; i = prev[i]) pts.push([i % N + 0.5, ((i / N) | 0) + 0.5]);
  return pts.reverse(); // goal -> source
}
function smooth(pts, iters = 3) {
  // thin to every 3rd point, then Chaikin
  let p = pts.filter((_, i) => i % 3 === 0 || i === pts.length - 1);
  for (let k = 0; k < iters; k++) {
    const q = [p[0]];
    for (let i = 0; i < p.length - 1; i++) { const a = p[i], b = p[i + 1]; q.push([a[0] * .75 + b[0] * .25, a[1] * .75 + b[1] * .25], [a[0] * .25 + b[0] * .75, a[1] * .25 + b[1] * .75]); }
    q.push(p[p.length - 1]); p = q;
  }
  return p;
}
function plates() {
  const rows = [['The weak starting program', 7, 26, 27], ['Written carefully by hand', 54, 3, 3], ['After it evolved itself', 60, 0, 0]];
  const box = $('#plates');
  box.innerHTML = rows.map(([name, r, w, x]) => {
    let cells = '';
    for (let i = 0; i < 60; i++) {
      const a = i * 2.39996, rad = 8.6 * Math.sqrt(i + .6), cx = 100 + Math.cos(a) * rad, cy = 100 + Math.sin(a) * rad;
      const k = i < r ? 'r' : i < r + w ? 'w' : 'x';
      const rr = 5.6 + ((i * 7919) % 13) / 13 * 1.4;
      cells += k === 'r' ? `<ellipse cx="${cx.toFixed(1)}" cy="${cy.toFixed(1)}" rx="${rr}" ry="${(rr * .86).toFixed(2)}" transform="rotate(${(i * 47) % 180} ${cx.toFixed(1)} ${cy.toFixed(1)})" fill="#e2b31b" stroke="#8a5f05" stroke-width="1.1"/>`
        : k === 'w' ? `<ellipse cx="${cx.toFixed(1)}" cy="${cy.toFixed(1)}" rx="${rr}" ry="${(rr * .86).toFixed(2)}" transform="rotate(${(i * 47) % 180} ${cx.toFixed(1)} ${cy.toFixed(1)})" fill="#d9679a" stroke="#a3245d" stroke-width="1.1"/>`
        : `<circle cx="${cx.toFixed(1)}" cy="${cy.toFixed(1)}" r="${(rr - .6).toFixed(2)}" fill="none" stroke="#5d5470" stroke-width="1" stroke-dasharray="2 1.6"/>`;
    }
    return `<figure><svg viewBox="0 0 200 200"><circle cx="100" cy="100" r="96" fill="rgba(200,214,220,.22)" stroke="rgba(44,90,154,.45)" stroke-width="1"/><circle cx="100" cy="100" r="98.5" fill="none" stroke="rgba(255,255,255,.8)" stroke-width="1.6"/>${cells}</svg><figcaption class="pl">${name}<br>${r} · ${w} · ${x}</figcaption></figure>`;
  }).join('');
}
function copyButton() {
  const b = $('#copy'); if (!b) return;
  b.addEventListener('click', async () => {
    const text = $('#program-src').textContent;
    try { await navigator.clipboard.writeText(text); b.textContent = 'Copied'; } catch { b.textContent = 'Select and copy'; }
    setTimeout(() => (b.textContent = 'Copy'), 1800);
  });
}
function analyse(N, trailPx, ghostPx, win, origin, goal) {
  const val = new Float32Array(N * N);
  for (let i = 0; i < N * N; i++) val[i] = trailPx[i * 4 + win] / 255;
  const pts = smooth(traceBack(N, val, goal, origin));
  const shared = pts.map(([x, y]) => {
    let m = 0;
    for (let dy = -2; dy <= 2; dy++) for (let dx = -2; dx <= 2; dx++) {
      const X = Math.min(N - 1, Math.max(0, Math.round(x + dx))), Y = Math.min(N - 1, Math.max(0, Math.round(y + dy))), i = (Y * N + X) * 4;
      for (let c = 0; c < 4; c++) if (c !== win) m = Math.max(m, ghostPx[i + c] / 255);
    }
    return m > 0.45;
  });
  const fix = (arr, v, len) => { let i = 0; while (i < arr.length) { if (arr[i] === v) { let j = i; while (j < arr.length && arr[j] === v) j++; if (j - i < len && i > 0 && j < arr.length) for (let k = i; k < j; k++) arr[k] = !v; i = j; } else i++; } };
  fix(shared, false, 10); fix(shared, true, 10);
  const ends = [];
  for (let c = 0; c < 4; c++) {
    if (c === win) continue;
    let best = null, bd = 0;
    for (let y = 0; y < N; y++) for (let x = 0; x < N; x++) {
      if (ghostPx[(y * N + x) * 4 + c] / 255 < 0.35) continue;
      const d = Math.hypot(x - origin[0], y - origin[1]); if (d > bd) { bd = d; best = [x + .5, y + .5]; }
    }
    if (best) ends.push({ c, p: best });
  }
  return { pts, shared, ends, uniq: shared.filter((s) => !s).length / shared.length };
}
const pathOf = (pts, from, to) => pts.slice(from, to).map((p, i) => (i ? 'L' : 'M') + p[0].toFixed(1) + ' ' + p[1].toFixed(1)).join('');

class DishStory {
  constructor(e) {
    this.e = e; this.trace = $('#dish-trace'); this.leaders = $('#dish-leaders'); this.labels = $('#dish-labels');
    this.list = $('#colonies'); this.steps = $$('#steps li'); this.state = 'idle';
  }
  start() {
    const L = this.L = dishLayout();
    this.P = colonyParams();
    this.alive = [1, 1, 1, 1]; this.withered = [0, 0, 0, 0]; this.step = 0; this.win = -1; this.winStep = 0; this.T = null;
    this.e.dishInit(L.N, phone() ? 48 : 64, L.origin, L.goal, L.mask);
    this.trace.innerHTML = ''; this.phase = -1;
    this.labelsFor([]);
    this.state = 'grow'; this.setPhase(0); this.say();
  }
  // labels sit outside the glass, joined to what they name by a fine line, so they never sit on a vein
  labelsFor(items) {
    const fixed = [{ p: this.L.origin, text: 'source', a: -Math.PI / 2 }, { p: this.L.goal, text: 'food: the goal, set by people', a: Math.PI / 2 }, { p: [100 + 97 * Math.cos(-0.6), 100 + 97 * Math.sin(-0.6)], text: 'glass: the kernel', a: -0.6, cls: 'glass' }];
    const all = fixed.concat(items.map((it) => Object.assign({ a: Math.atan2(it.p[1] - 100, it.p[0] - 100) }, it)));
    // spread angles apart
    const order = all.map((x, i) => i).sort((i, j) => all[i].a - all[j].a);
    for (let k = 1; k < order.length; k++) { const A = all[order[k - 1]], B = all[order[k]]; if (B.a - A.a < 0.32) B.a = A.a + 0.32; }
    let lines = '', labs = '';
    for (const it of all) {
      const ca = Math.cos(it.a), sa = Math.sin(it.a);
      const rim = [100 + ca * 102, 100 + sa * 102], out = [100 + ca * 112, 100 + sa * 112];
      lines += `<path class="leader" d="M${it.p[0].toFixed(1)} ${it.p[1].toFixed(1)}L${rim[0].toFixed(1)} ${rim[1].toFixed(1)}L${out[0].toFixed(1)} ${out[1].toFixed(1)}"/>`;
      const side = ca > 0.25 ? 'r' : ca < -0.25 ? 'l' : '';
      const nudge = side ? 0 : (sa > 0 ? 6 : -6);
      labs += `<span class="lab ${side} ${it.cls || ''}" style="left:${((out[0] + (side === 'r' ? 2 : side === 'l' ? -2 : 0) + 40) / 280 * 100).toFixed(2)}%;top:${((out[1] + nudge + 20) / 240 * 100).toFixed(2)}%">${it.text}</span>`;
    }
    this.leaders.innerHTML = lines; this.labels.innerHTML = labs;
  }
  setPhase(k) { if (this.phase === k) return; this.phase = k; this.steps.forEach((li, i) => { li.classList.toggle('now', i === k); li.classList.toggle('done', i < k); }); }
  say() {
    const html = COLONIES.map((c, i) => {
      let st = 'growing', cls = '';
      if (this.win === i) { st = this.state === 'done' ? `arrived at step ${this.winStep}, traced home` : `arrived at step ${this.winStep}`; cls = 'won'; }
      else if (this.withered[i]) { st = `withered at step ${this.withered[i]}`; cls = 'dead'; }
      else if (this.state === 'idle') st = 'waiting';
      return `<li class="${cls}"><i style="background:${c.css}"></i>colony ${i + 1} · ${c.name} · ${st}</li>`;
    }).join('');
    if (html !== this._h) { this.list.innerHTML = html; this._h = html; }
  }
  opts() {
    const P = this.P, ramp = this.step > 1300 ? 1 + (this.step - 1300) / 300 : 1;
    return { sa: P.sa, ra: P.ra, so: P.so, gw: P.gw.map((g) => g * ramp), wx: P.wx, wy: P.wy, ww: this.step < 380 ? 0.06 : 0, alive: this.alive, dep: 1.0,
      decay: this.alive.map((a) => (a ? 0.05 : 0.12)), goalFood: this.alive.map((a, i) => (i === this.win ? 1.0 : 0)) };
  }
  advance(n) {
    if (this.state !== 'grow' && this.state !== 'arrived') return false;
    for (let k = 0; k < n; k++) {
      this.step++;
      if (this.state === 'grow') {
        for (let c = 0; c < 4; c++) if (!this.withered[c] && this.step > this.P.stamina[c]) { this.withered[c] = this.step; this.alive[c] = 0; }
        if (this.step > 60) this.setPhase(1);
      }
      this.e.dishStep(this.opts(), this.step % 3 === 0);
      if (this.state === 'grow' && this.step % 6 === 0) {
        const pr = this.e.dishProbe(); let best = -1, bv = 1.2;
        for (let c = 0; c < 4; c++) if (this.alive[c] && pr[c] > bv) { bv = pr[c]; best = c; }
        if (best >= 0) {
          this.win = best; this.winStep = this.step; this.state = 'arrived'; this.setPhase(2);
          for (let c = 0; c < 4; c++) if (c !== best && !this.withered[c]) { this.alive[c] = 0; this.withered[c] = this.step; }
        }
      }
      if (this.state === 'arrived' && this.step - this.winStep > 240) { this.doTrace(); break; }
    }
    this.say();
    return true;
  }
  doTrace() {
    const L = this.L;
    this.T = analyse(L.N, this.e.dishRead('trail', 4), this.e.dishRead('ghost', 4), this.win, L.origin, L.goal);
    this.state = 'trace'; this.tt = 0; this.setPhase(3);
    const items = this.T.ends.map((e) => ({ p: e.p, text: `colony ${e.c + 1}: withered` }));
    const sh = this.T.shared; let bi = -1, bl = 0;
    for (let i = 0; i < sh.length;) { if (!sh[i]) { let j = i; while (j < sh.length && !sh[j]) j++; if (j - i > bl) { bl = j - i; bi = (i + j) >> 1; } i = j; } else i++; }
    if (bi >= 0) items.push({ p: this.T.pts[bi], text: 'stained: the delta', cls: 'out' });
    this.pending = items;
    if (RM) this.finish();
  }
  drawTrace(frac) {
    const T = this.T, n = Math.max(2, Math.round(T.pts.length * frac));
    const col = COLONIES[this.win].css;
    let s = `<path d="${pathOf(T.pts, 0, n)}" fill="none" stroke="#5a3d02" stroke-opacity=".5" stroke-width="3.4" stroke-linecap="round" stroke-linejoin="round"/><path d="${pathOf(T.pts, 0, n)}" fill="none" stroke="${col}" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/>`;
    for (let i = 0; i < n;) { if (!T.shared[i]) { let j = i; while (j < n && !T.shared[j]) j++; s += `<path d="${pathOf(T.pts, Math.max(0, i - 1), j)}" fill="none" stroke="#c0307a" stroke-width="3.6" stroke-linecap="round" stroke-linejoin="round"/>`; i = j; } else i++; }
    this.trace.innerHTML = s;
  }
  traceFrame(dt) {
    if (this.state !== 'trace') return false;
    this.tt = Math.min(1, this.tt + dt / 3);
    this.drawTrace(1 - Math.pow(1 - this.tt, 2));
    if (this.tt >= 1) this.finish();
    return true;
  }
  finish() { this.drawTrace(1); this.labelsFor(this.pending || []); this.state = 'done'; this.say(); }
}

/* ---------- run ---------- */
const fmt = (n) => n.toLocaleString('en-GB').replace(/,/g, ' ');
function boot() {
  plates(); copyButton();
  const data = JSON.parse($('#specimen').textContent);
  new Grew(data);
  // principles: open on a wide screen, folded on a phone
  const lawsOpen = () => $$('.laws details').forEach((d) => { d.open = !phone(); });
  lawsOpen(); addEventListener('resize', lawsOpen);

  // scene 1
  const word = new WordScene($('#word-fig'), $('#word-canvas'), $('#word-labels'), $('#word-now'));
  const wordSteps = $$('#word-steps li');
  function wordAct() {
    const vh = innerHeight, line = phone() ? vh * 0.62 : vh * 0.6;
    let k = 0; wordSteps.forEach((li, i) => { if (li.getBoundingClientRect().top < line) k = i; });
    wordSteps.forEach((li, i) => li.classList.toggle('on', i === k));
    word.setAct(k, RM);
  }
  $('#word-again').addEventListener('click', () => { word.replay(); kick(); });
  function wordVisible() { const r = $('#word-pin').getBoundingClientRect(); return r.bottom > 0 && r.top < innerHeight; }

  let engine = null;
  try { engine = new Engine(canvas); } catch (err) { console.warn('culture: still picture', err.message); }
  if (!engine) { cpuFallback(word, wordAct); return; }
  window.__culture = { engine };

  const Q = [{ agents: 1, steps: 2, res: 1 }, { agents: 1, steps: 1, res: .8 }, { agents: .5, steps: 1, res: .65 }, { agents: .25, steps: 1, res: .5 }];
  let activeNow = 0, qi = phone() ? 1 : 0, L, s, W, H, aw, ah, front, target, lastInput = performance.now(), ptr = [0, 0, 0], last = 0, running = false, ema = 16, slowFor = 0, fastFor = 0, steps = 0, frames = [], lost = false, block = 1;
  let story = new DishStory(engine);

  function setup(keep) {
    L = measure();
    const base = phone() ? 3 : 4; block = phone() ? 0 : 1;
    const maxTex = Math.min(engine.gl.getParameter(engine.gl.MAX_TEXTURE_SIZE), 8192);
    s = Math.max(base, Math.ceil(L.docH * 1.08 / maxTex));
    const nW = Math.ceil(L.vw / s), nH = Math.ceil(L.docH * 1.08 / s);
    if (!keep || nW !== W || nH > H) {
      W = nW; H = nH; [aw, ah] = phone() ? [128, 64] : [256, 128];
      engine.pageInit(W, H, aw, ah, [L.origin.x / s, L.origin.y / s]);
      front = L.origin.y + 30; target = front;
    }
    engine.pageMask(drawMask(L, W, H, s));
    resize();
  }
  function resize() {
    const k = Math.min(devicePixelRatio || 1, 2) * Q[qi].res;
    canvas.width = Math.round(innerWidth * k); canvas.height = Math.round(innerHeight * k);
    canvas.style.width = innerWidth + 'px'; canvas.style.height = innerHeight + 'px';
    canvas._k = canvas.width / innerWidth;
  }
  function band(sy, vh) {
    let top, bot;
    if (front > sy - 0.2 * vh) { top = Math.max(0, Math.min(sy - 0.3 * vh, front - 1.4 * vh)); bot = Math.min(L.docH, Math.max(sy + 1.2 * vh, front + 50)); }
    else { top = Math.max(0, front - 1.4 * vh); bot = front + 50; }
    if (bot - top > 2.6 * vh) top = bot - 2.6 * vh;
    return [top, bot];
  }
  function pageSteps(n, sy, vh, pace = 1.8) {
    for (let i = 0; i < n; i++) {
      front = Math.min(target, front + (target - front > vh ? pace * 2.2 : pace));
      const [top, bot] = band(sy, vh);
      const area = W * Math.max(0, Math.min(bot, front) - top) / s;
      const active = Math.round(Math.min(aw * ah * Q[qi].agents, Math.max(1200, area * 0.2)));
      activeNow = active;
      const base = engine.gl.__f32 ? 0 : Math.max(0, Math.floor(top / s) - 8);
      engine.pageStep({ top: top / s, bot: bot / s, front: front / s, frontier: 0.4 * vh / s, down: 0.035, dep: 1.0, active, ptr, block, base });
      ptr[2] *= 0.92; steps++;
    }
  }
  function render(sy, now) {
    const vw = innerWidth, vh = innerHeight, k = canvas._k;
    engine.pageDisplay({ vw, vh, scroll: sy, scale: s, k, front: front / s, time: now / 1000, hide: block ? 0 : 1 });
    const r = $('#dish').getBoundingClientRect();
    if (r.bottom > 0 && r.top < vh && story.state !== 'idle') {
      const dx = r.left + r.width * 40 / 280, dy = r.top + r.height * 20 / 240, dw = r.width * 200 / 280;
      engine.dishDisplay({ off: [Math.round(dx * k), Math.round((vh - dy - dw) * k)], res: [Math.round(dw * k), Math.round(dw * k)], c: COLONIES.map((c) => c.c), alive: story.alive });
    }
  }
  function adapt(dt) {
    ema = ema * 0.9 + dt * 0.1;
    if (ema > 30) { slowFor += dt; fastFor = 0; } else if (ema < 19) { fastFor += dt; slowFor = 0; } else { slowFor = fastFor = 0; }
    if (slowFor > 900 && qi < Q.length - 1) { qi++; slowFor = 0; resize(); }
    if (fastFor > 5000 && qi > 0) { qi--; fastFor = 0; resize(); }
  }
  function dishVisible() { const r = $('#dish').getBoundingClientRect(); return r.bottom > -40 && r.top < innerHeight + 40; }
  let lastSy = -1, lastRo = 0;
  function frame(now) {
    running = false;
    if (document.hidden || lost) return;
    const dt = Math.min(100, now - (last || now)); last = now;
    if (frames.length < 3000) frames.push(dt);
    const sy = scrollY, vh = innerHeight;
    target = Math.max(target, Math.min(L.docH - 10, sy + vh * 1.1));
    const growing = target - front > 1, awake = now - lastInput < 9000;
    let changed = sy !== lastSy;
    if (growing || awake) { pageSteps(Q[qi].steps + (target - front > 0.3 * vh && ema < 24 ? 2 : 0), sy, vh); changed = true; }
    if (dishVisible()) {
      if (story.state === 'idle') story.start();
      if (story.advance(2)) changed = true;
      if (story.traceFrame(dt / 1000)) changed = true;
    }
    let wordBusy = false;
    if (wordVisible()) { wordAct(); wordBusy = word.frame(dt / 1000, now); }
    if (changed) render(sy, now);
    lastSy = sy;
    adapt(dt);
    if (now - lastRo > 500) { lastRo = now; $('#ro-walkers').textContent = fmt(activeNow) + ' walkers'; const t = Math.round(steps / 60); $('#ro-time').textContent = 't ' + String(Math.floor(t / 60)).padStart(2, '0') + ':' + String(t % 60).padStart(2, '0'); }
    const busy = growing || awake || wordBusy || (dishVisible() && story.state !== 'done' && story.state !== 'idle');
    if (busy || changed) kick(); else last = 0;
  }
  function kick() {
    if (RM) { if (!running) { running = true; requestAnimationFrame((now) => { running = false; if (wordVisible()) { wordAct(); word.frame(0, now); } if (!lost) render(scrollY, 0); }); } return; }
    if (!running) { running = true; requestAnimationFrame(frame); }
  }
  window.__culture.stats = () => ({ qi, ema, steps, frames: frames.slice(), front, target, W, H, s, state: story.state, win: story.win, step: story.step, f32: engine.gl.__f32, act: word.act });
  window.__culture.resetFrames = () => { frames = []; };

  canvas.addEventListener('webglcontextlost', (e) => { e.preventDefault(); lost = true; });
  canvas.addEventListener('webglcontextrestored', () => {
    try { engine = new Engine(canvas); window.__culture.engine = engine; story = new DishStory(engine); lost = false; setup(false); kick(); } catch (err) { console.warn('culture: could not restore', err.message); }
  });

  setup(false);
  const wake = () => { lastInput = performance.now(); kick(); };
  addEventListener('scroll', kick, { passive: true });
  addEventListener('pointermove', (e) => { if (e.pointerType === 'mouse') { ptr = [e.clientX / s, (e.clientY + scrollY) / s, 2.2]; } wake(); }, { passive: true });
  addEventListener('keydown', wake);
  let rz, lastW = innerWidth; addEventListener('resize', () => { clearTimeout(rz); rz = setTimeout(() => { if (innerWidth === lastW && Math.abs(document.documentElement.scrollHeight - L.docH) < 40) { resize(); kick(); return; } lastW = innerWidth; const keep = Math.ceil(document.documentElement.clientWidth / s) === W; setup(keep); word.size(); word.dirty = true; kick(); }, 220); });
  document.addEventListener('visibilitychange', () => { if (!document.hidden) { last = 0; kick(); } });
  if (document.fonts) document.fonts.ready.then(() => { setup(true); kick(); });
  $('#regrow').addEventListener('click', () => { story.start(); if (RM) finishDishNow(); kick(); });
  function finishDishNow() { let guard = 0; while (story.state !== 'done' && guard++ < 1500) { story.advance(4); if (story.state === 'trace') story.finish(); } render(scrollY, 0); }

  if (RM) {
    canvas.style.visibility = 'hidden';
    const vh = innerHeight;
    const chunk = () => {
      for (let i = 0; i < 30 && front < L.docH - 12; i++) { target = L.docH - 10; pageSteps(1, Math.max(0, front - 0.8 * vh), vh, 3); }
      if (front < L.docH - 12) { setTimeout(chunk, 0); return; }
      story.start(); finishDishNow();
      canvas.style.visibility = ''; render(scrollY, 0);
    };
    addEventListener('scroll', kick, { passive: true });
    chunk(); kick();
    return;
  }
  kick();
}
if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', boot); else boot();
