// main.js: lays the culture out around the page, runs it, and drives the three scenes.
const $ = (s, r = document) => r.querySelector(s);
const $$ = (s, r = document) => Array.from(r.querySelectorAll(s));
const RM = matchMedia('(prefers-reduced-motion: reduce)').matches;
const canvas = $('#culture');
const COLONIES = [
  { name: 'mould yellow', rgb: [222, 172, 22], css: '#d9a90f' },
  { name: 'methylene blue', rgb: [47, 95, 168], css: '#2f5fa8' },
  { name: 'malachite green', rgb: [31, 128, 84], css: '#1f8054' },
  { name: 'crystal violet', rgb: [106, 63, 160], css: '#6a3fa0' },
];
const phone = () => document.documentElement.clientWidth < 700;

/* ---------- layout: walls where words sit ---------- */
function measure() {
  const vw = document.documentElement.clientWidth, docH = Math.ceil(document.documentElement.scrollHeight), sy = scrollY;
  const walls = [];
  const page = (r) => ({ x: r.left, y: r.top + sy, w: r.width, h: r.height });
  for (const el of $$('[data-wall], .readout, .dish-fig figcaption')) { const r = el.getBoundingClientRect(); if (r.width && r.height) walls.push(page(r)); }
  // the spore's label: an oval, so the network curves round it and never boxes it in
  const sb = $('.spore b').getBoundingClientRect(); walls.push(Object.assign(page(sb), { oval: true }));
  // scene 1 has its own organism: keep the page's network out of the whole column the figure is pinned in
  const pin = $('#word-pin').getBoundingClientRect(), stage = $('.word-stage').getBoundingClientRect();
  // on a desktop the column runs on to the window's edge, so no strip of strong vein is left beside the story
  walls.push({ x: pin.left, y: stage.top + sy, w: phone() ? pin.width : document.documentElement.clientWidth - pin.left + 40, h: stage.height });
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
  x.beginPath(); x.arc(L.dish.x / s, L.dish.y / s, (L.dish.r + 10) / s, 0, Math.PI * 2); x.fill();
  x.globalCompositeOperation = 'lighter';
  x.filter = `blur(${Math.round(30 / s)}px)`; x.fillStyle = 'rgb(0,0,160)';
  for (const r of L.walls) shape(r, 24);
  x.filter = 'none';
  x.fillStyle = 'rgb(0,255,0)'; x.beginPath(); x.arc(L.origin.x / s, L.origin.y / s, Math.max(2, 9 / s), 0, Math.PI * 2); x.fill();
  return c;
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
/* ---------- run ---------- */
const fmt = (n) => n.toLocaleString('en-GB').replace(/,/g, ' ');
function boot() {
  plates(); copyButton();
  const data = JSON.parse($('#specimen').textContent);
  new Grew(data);
  // principles: open on a wide screen, folded on a phone
  const lawsOpen = () => $$('.laws details').forEach((d) => { d.open = !phone(); });
  lawsOpen(); addEventListener('resize', lawsOpen);

  // scenes 1 and 3 draw on 2D canvases and need no graphics card
  const word = new WordScene($('#word-fig'), $('#word-canvas'), $('#word-labels'), $('#word-now'));
  const wordSteps = $$('#word-steps li');
  function wordAct() {
    // on a phone a step starts as soon as its words come out from under the picture, so the two are read together
    const vh = innerHeight, line = phone() ? $('#word-pin').getBoundingClientRect().bottom + 0.1 * vh : vh * 0.6;
    let k = 0; wordSteps.forEach((li, i) => { if (li.getBoundingClientRect().top < line) k = i; });
    wordSteps.forEach((li, i) => li.classList.toggle('on', i === k));
    word.setAct(k, RM);
  }
  function wordVisible() { const r = $('#word-pin').getBoundingClientRect(); return r.bottom > 0 && r.top < innerHeight; }
  const dish = new DishScene();
  window.__scenes = { word, dish }; // read by check.mjs, which steps through every state
  function dishVisible() { const r = $('#dish').getBoundingClientRect(); return r.bottom > -40 && r.top < innerHeight + 40; }
  function scenes(dt, now) {
    let busy = false;
    if (wordVisible()) { wordAct(); if (word.frame(RM ? 0 : dt / 1000, now)) busy = true; }
    if (dishVisible()) {
      if (dish.state === 'idle') { dish.start(); if (RM) dish.finish(); }
      if (dish.frame(RM ? 0 : dt / 1000, now)) busy = true;
    }
    return busy && !RM;
  }
  let kick = () => {};
  $('#word-again').addEventListener('click', () => { word.replay(); if (RM) word.setAct(word.act, true); kick(); });
  $('#regrow').addEventListener('click', () => { dish.start(); if (RM) dish.finish(); kick(); });
  let rz2; addEventListener('resize', () => { clearTimeout(rz2); rz2 = setTimeout(() => { word.size(); dish.size(); kick(); }, 200); });

  let engine = null;
  try { engine = new Engine(canvas); } catch (err) { console.warn('culture: still picture', err.message); }
  if (!engine) { kick = stillLoop(scenes); return; }
  window.__culture = { engine };

  const Q = [{ agents: 1, steps: 2, res: 1 }, { agents: 1, steps: 1, res: .8 }, { agents: .5, steps: 1, res: .65 }, { agents: .25, steps: 1, res: .5 }];
  let activeNow = 0, qi = phone() ? 1 : 0, L, s, W, H, aw, ah, front, target, lastInput = performance.now(), ptr = [0, 0, 0], last = 0, running = false, ema = 16, slowFor = 0, fastFor = 0, steps = 0, frames = [], lost = false, block = 1;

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
    engine.pageDisplay({ vw: innerWidth, vh: innerHeight, scroll: sy, scale: s, k: canvas._k, front: front / s, time: now / 1000, hide: block ? 0 : 1 });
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
      changed = sy !== lastSy;
      if (growing || awake) { pageSteps(Q[qi].steps + (target - front > 0.3 * vh && ema < 24 ? 2 : 0), sy, vh); changed = true; }
      if (changed) render(sy, now);
    }
    const sceneBusy = scenes(dt, now);
    lastSy = sy;
    adapt(dt);
    if (now - lastRo > 500) { lastRo = now; $('#ro-walkers').textContent = fmt(activeNow) + ' walkers'; const t = Math.round(steps / 60); $('#ro-time').textContent = 't ' + String(Math.floor(t / 60)).padStart(2, '0') + ':' + String(t % 60).padStart(2, '0'); }
    if (growing || awake || sceneBusy || changed) kick(); else last = 0;
  }
  kick = () => {
    if (RM) { if (!running) { running = true; requestAnimationFrame((now) => { running = false; scenes(0, now); if (!lost) render(scrollY, 0); }); } return; }
    if (!running) { running = true; requestAnimationFrame(frame); }
  };
  window.__culture.stats = () => ({ qi, ema, steps, frames: frames.slice(), front, target, W, H, s, state: dish.state, f32: engine.gl.__f32, act: word.act });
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
  if (document.fonts) document.fonts.ready.then(() => { setup(true); word.size(); dish.size(); kick(); });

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
