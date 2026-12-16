// main.js: lays the culture out around the page, runs it, and drives the three scenes.
const $ = (s, r = document) => r.querySelector(s);
const $$ = (s, r = document) => Array.from(r.querySelectorAll(s));
const RM = matchMedia('(prefers-reduced-motion: reduce)').matches;
const canvas = $('#culture');
const phone = () => document.documentElement.clientWidth < 700;

/* ---------- layout: walls where words sit ---------- */
function measure() {
  const vw = document.documentElement.clientWidth, docH = Math.ceil(document.documentElement.scrollHeight), sy = scrollY;
  const walls = [];
  const page = (r) => ({ x: r.left, y: r.top + sy, w: r.width, h: r.height });
  for (const el of $$('[data-wall], .readout')) {
    const r = el.getBoundingClientRect(); if (!r.width || !r.height) continue;
    // a code box is drawn a little outside its element: keep the culture clear of the drawn edge too
    const g = el.classList.contains('slide') ? 22 : 0;
    walls.push({ x: r.left - g, y: r.top + sy - g, w: r.width + 2 * g, h: r.height + 2 * g });
  }
  // the spore's label: an oval, so the network curves round it and never boxes it in
  const sb = $('.spore b').getBoundingClientRect(); walls.push(Object.assign(page(sb), { oval: true }));
  // section 3 has its own culture: keep the page's network out of the whole column its figure is pinned in
  const pin = $('#word-pin').getBoundingClientRect(), stage = $('.word-stage').getBoundingClientRect();
  walls.push({ x: pin.left, y: stage.top + sy, w: phone() ? pin.width : document.documentElement.clientWidth - pin.left + 40, h: stage.height });
  const ino = $('#spore i').getBoundingClientRect();
  const origin = { x: ino.left + ino.width / 2, y: ino.top + sy + ino.height / 2 };
  // section 3 walls off the whole width for several screens, and the culture cannot cross it. Below
  // it, each gap between sections gets a little food, so the culture takes hold again there
  const seeds = [], below = stage.bottom + sy;
  // one seed to a gap, on alternate sides, so the ground stays open
  $$('.band').forEach((b, i) => { const r = b.getBoundingClientRect(); if (r.top + sy < below - 10) return; seeds.push({ x: vw * (i % 2 ? 0.14 : 0.86), y: r.top + sy + r.height * 0.5 }); });
  return { vw, docH, walls, origin, seeds, below };
}
function drawMask(L, W, H, s) {
  const c = document.createElement('canvas'); c.width = W; c.height = H;
  const x = c.getContext('2d');
  x.fillStyle = '#000'; x.fillRect(0, 0, W, H);
  x.fillStyle = 'rgb(255,0,0)';
  const pad = phone() ? 6 : 16;
  // walls have round corners, so veins bend round them instead of tracing a box
  const shape = (r, p) => {
    x.beginPath();
    if (r.oval) x.ellipse((r.x + r.w / 2 + 4) / s, (r.y + r.h / 2) / s, (r.w / 2 + 6 + p * 0.3) / s, (r.h / 2 + 14 + p) / s, 0, 0, Math.PI * 2);
    else {
      // a soft, wandering outline: the culture stops at an uneven shore, not a ruled line
      const X = (r.x - p) / s, Y = (r.y - p) / s, w = (r.w + 2 * p) / s, h = (r.h + 2 * p) / s;
      const ph = (r.x * 0.013 + r.y * 0.007) % 6.28, amp = 14 / s, st = 8 / s, rad = Math.min(w / 2, h / 2, 40 / s);
      // walk the rounded rectangle by length, pushing each point out along its normal by a slow wobble
      const pts = [], edge = (x0, y0, x1, y1, nx, ny) => { const L = Math.hypot(x1 - x0, y1 - y0), k = Math.max(1, Math.round(L / st)); for (let i = 0; i < k; i++) pts.push([x0 + (x1 - x0) * i / k, y0 + (y1 - y0) * i / k, nx, ny]); };
      const arc = (ax, ay, a0) => { for (let i = 0; i < 6; i++) { const t = a0 + (i / 6) * Math.PI / 2, nx = Math.cos(t), ny = Math.sin(t); pts.push([ax + nx * rad, ay + ny * rad, nx, ny]); } };
      edge(X + rad, Y, X + w - rad, Y, 0, -1); arc(X + w - rad, Y + rad, -Math.PI / 2);
      edge(X + w, Y + rad, X + w, Y + h - rad, 1, 0); arc(X + w - rad, Y + h - rad, 0);
      edge(X + w - rad, Y + h, X + rad, Y + h, 0, 1); arc(X + rad, Y + h - rad, Math.PI / 2);
      edge(X, Y + h - rad, X, Y + rad, -1, 0); arc(X + rad, Y + rad, Math.PI);
      pts.forEach(([bx, by, nx, ny], i) => {
        const u = (bx + by) * s, wob = amp * (0.5 + 0.32 * Math.sin(u * 0.021 + ph) + 0.18 * Math.sin(u * 0.067 - ph * 1.7));
        if (i) x.lineTo(bx + nx * wob, by + ny * wob); else x.moveTo(bx + nx * wob, by + ny * wob);
      });
      x.closePath();
    }
    x.fill();
  };
  for (const r of L.walls) shape(r, pad);
  x.globalCompositeOperation = 'lighter';
  x.filter = `blur(${Math.round(30 / s)}px)`; x.fillStyle = 'rgb(0,0,160)';
  for (const r of L.walls) shape(r, 24);
  x.filter = 'none';
  x.fillStyle = 'rgb(0,255,0)'; x.beginPath(); x.arc(L.origin.x / s, L.origin.y / s, Math.max(2, 9 / s), 0, Math.PI * 2); x.fill();
  for (const p of L.seeds) { x.beginPath(); x.arc(p.x / s, p.y / s, Math.max(2, 7 / s), 0, Math.PI * 2); x.fill(); }
  return c;
}

function copyButton() {
  for (const b of $$('button.copy')) b.addEventListener('click', async () => {
    const text = document.getElementById(b.dataset.for).textContent.replace(/\n$/, '');
    try { await navigator.clipboard.writeText(text); b.textContent = 'Copied'; } catch { b.textContent = 'Select and copy'; }
    setTimeout(() => (b.textContent = 'Copy'), 1800);
  });
}
/* ---------- run ---------- */
const fmt = (n) => n.toLocaleString('en-GB').replace(/,/g, ' ');
function boot() {
  copyButton();
  // the figures in sections 1, 2 and 3 are cultures of their own, guided; without WebGL they show stills
  const word = new StoryScene($('#word-fig'), $('#word-canvas'), $('#word-labels'), $('#word-now'));
  const fade = new FadeScene($('#fade-fig .cstage'), $('#fade-fig canvas'), $('#fade-fig .flabels'));
  const dish = new DishScene($('#pool-fig .cstage'), $('#pool-fig canvas'), $('#pool-fig .flabels'));
  const settle = new SettleScene($('#settle-fig .cstage'), $('#settle-fig canvas'), $('#settle-fig .flabels'));
  const trail = new TrailScene($('#trail-fig .cstage'), $('#trail-fig canvas'), $('#trail-fig .flabels'));
  const wordSteps = $$('#word-steps li');
  function wordAct() {
    // on a phone a step starts as soon as its words come out from under the picture, so the two are read together
    const vh = innerHeight, line = phone() ? $('#word-pin').getBoundingClientRect().bottom + 0.3 * vh : vh * 0.6;
    let k = 0; wordSteps.forEach((li, i) => { if (li.getBoundingClientRect().top < line) k = i; });
    wordSteps.forEach((li, i) => li.classList.toggle('on', i === k));
    word.setAct(k, RM);
  }
  const seen = (el) => { const r = el.getBoundingClientRect(); return r.bottom > 0 && r.top < innerHeight; };
  const was = new Map();
  window.__scenes = { word, fade, dish, settle, trail }; // read by check.mjs, which steps through every state
  // only a figure on screen runs; the others rest
  function scenes(dt, now) {
    let busy = false;
    if (seen($('#word-pin'))) { wordAct(); if (word.frame(RM ? 0 : dt / 1000, now)) busy = true; }
    for (const sc of [fade, dish, settle, trail]) {
      const on = seen(sc.fig);
      if (on && !was.get(sc)) sc.enter();
      was.set(sc, on);
      if (on && sc.frame(RM ? 0 : dt / 1000, now)) busy = true;
    }
    return busy && !RM;
  }
  let kick = () => {};
  let rz2; addEventListener('resize', () => { clearTimeout(rz2); rz2 = setTimeout(() => { word.size(); fade.size(); dish.size(); settle.size(); trail.size(); kick(); }, 200); });

  let engine = null;
  try { engine = new Engine(canvas); } catch (err) { console.warn('culture: still picture', err.message); }
  if (!engine) { kick = stillLoop(scenes); return; }
  window.__culture = { engine };

  const Q = [{ agents: 1, steps: 2, res: 1 }, { agents: 1, steps: 1, res: .8 }, { agents: .5, steps: 1, res: .65 }, { agents: .25, steps: 1, res: .5 }];
  let redraw = false, activeNow = 0, qi = phone() ? 1 : 0, L, s, W, H, aw, ah, front, target, lastInput = performance.now(), ptr = [0, 0, 0], last = 0, running = false, ema = 16, slowFor = 0, fastFor = 0, steps = 0, frames = [], lost = false, block = 1;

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
    // a resized canvas is blank: draw it again on the next frame, even if nothing else moves
    redraw = true; kick();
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
      front = Math.min(target, front + (target - front > 0.4 * vh ? pace * 2.2 : pace));
      const [top, bot] = band(sy, vh);
      const area = W * Math.max(0, Math.min(bot, front) - top) / s;
      // below section 3 the culture is finer and the ground more open: it is noticed after the words
      const late = smooth01(L.below - 200, L.below + 600, front), thin = 1 - 0.55 * late;
      const active = Math.round(Math.min(aw * ah * Q[qi].agents, Math.max(1200, area * 0.2)) * thin);
      activeNow = active;
      const base = engine.gl.__f32 ? 0 : Math.max(0, Math.floor(top / s) - 8);
      engine.pageStep({ top: top / s, bot: bot / s, front: front / s, frontier: 0.4 * vh / s, down: 0.035, dep: 1.0 - 0.45 * late, active, ptr, block, base });
      ptr[2] *= 0.92; steps++;
    }
  }
  function render(sy, now) {
    engine.pageDisplay({ vw: innerWidth, vh: innerHeight, scroll: sy, scale: s, k: canvas._k, front: front / s, time: now / 1000, hide: block ? 0 : 1, fine: L.below });
  }
  function adapt(dt) {
    ema = ema * 0.9 + dt * 0.1;
    if (ema > 30) { slowFor += dt; fastFor = 0; } else if (ema < 19) { fastFor += dt; slowFor = 0; } else { slowFor = fastFor = 0; }
    if (slowFor > 900 && qi < Q.length - 1) { qi++; slowFor = 0; resize(); }
    if (fastFor > 5000 && qi > 0) { qi--; fastFor = 0; resize(); }
  }
  let lastSy = -1, lastRo = 0;
  function frame(now) {
    running = false;
    if (document.hidden) return;
    const dt = Math.min(100, now - (last || now)); last = now;
    if (frames.length < 3000) frames.push(dt);
    const sy = scrollY, vh = innerHeight;
    let growing = false, awake = false, changed = false;
    if (!lost) {
      target = Math.max(target, Math.min(L.docH - 10, sy + vh * 1.1));
      growing = target - front > 1; awake = now - lastInput < 9000;
      changed = sy !== lastSy || redraw; redraw = false;
      if (growing || awake) { pageSteps(Q[qi].steps + (target - front > 0.3 * vh && ema < 24 ? 2 : 0), sy, vh); changed = true; }
      if (changed) render(sy, now);
    }
    const sceneBusy = scenes(dt, now);
    lastSy = sy;
    adapt(dt);
    if (growing || awake || sceneBusy || changed) kick(); else last = 0;
  }
  kick = () => {
    if (RM) { if (!running) { running = true; requestAnimationFrame((now) => { running = false; scenes(0, now); if (!lost) render(scrollY, 0); }); } return; }
    if (!running) { running = true; requestAnimationFrame(frame); }
  };
  window.__culture.stats = () => ({ qi, ema, steps, frames: frames.slice(), front, target, W, H, s, f32: engine.gl.__f32 });
  window.__culture.resetFrames = () => { frames = []; };

  canvas.addEventListener('webglcontextlost', (e) => { e.preventDefault(); lost = true; });
  canvas.addEventListener('webglcontextrestored', () => {
    try { engine = new Engine(canvas); window.__culture.engine = engine; lost = false; setup(false); kick(); } catch (err) { console.warn('culture: could not restore', err.message); }
  });

  setup(false);
  const wake = () => { lastInput = performance.now(); kick(); };
  addEventListener('scroll', kick, { passive: true });
  addEventListener('pointermove', (e) => { if (e.pointerType === 'mouse') { ptr = [e.clientX / s, (e.clientY + scrollY) / s, 2.2]; } wake(); }, { passive: true });
  addEventListener('keydown', wake);
  let rz, lastW = innerWidth; addEventListener('resize', () => { clearTimeout(rz); rz = setTimeout(() => { if (innerWidth === lastW && Math.abs(document.documentElement.scrollHeight - L.docH) < 40) { resize(); kick(); return; } lastW = innerWidth; const keep = Math.ceil(document.documentElement.clientWidth / s) === W; setup(keep); kick(); }, 220); });
  document.addEventListener('visibilitychange', () => { if (!document.hidden) { last = 0; kick(); } });
  if (document.fonts) document.fonts.ready.then(() => { setup(true); word.size(); fade.size(); dish.size(); settle.size(); trail.size(); kick(); });

  if (RM) {
    canvas.style.visibility = 'hidden';
    const vh = innerHeight;
    const chunk = () => {
      for (let i = 0; i < 30 && front < L.docH - 12; i++) { target = L.docH - 10; pageSteps(1, Math.max(0, front - 0.8 * vh), vh, 3); }
      if (front < L.docH - 12) { setTimeout(chunk, 0); return; }
      canvas.style.visibility = ''; render(scrollY, 0);
    };
    chunk(); kick();
    return;
  }
  kick();
}
if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', boot); else boot();
