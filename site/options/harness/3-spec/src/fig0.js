// Fig. 0: a run drawn as a line. It is struck, the steps already taken are checked off, and the
// pen carries on from the exact point of the cut to a finish that never moved. Plays once.
(function () {
  const svg = document.querySelector('.f0');
  if (!svg) return;
  const NS = 'http://www.w3.org/2000/svg';
  const reduce = matchMedia('(prefers-reduced-motion: reduce)').matches;
  const path = svg.querySelector('#f0p');
  const L = path.getTotalLength();
  const N = 11, CUT = 0.545;
  const el = (name, attrs, parent) => { const e = document.createElementNS(NS, name); for (const k in attrs) e.setAttribute(k, attrs[k]); parent.appendChild(e); return e; };
  const at = (s) => {
    const a = path.getPointAtLength(Math.max(0, s - 1)), b = path.getPointAtLength(Math.min(L, s + 1)), p = path.getPointAtLength(s);
    const dx = b.x - a.x, dy = b.y - a.y, d = Math.hypot(dx, dy) || 1;
    return { x: p.x, y: p.y, nx: -dy / d, ny: dx / d };
  };
  const steps = [];
  for (let i = 1; i <= N; i++) {
    const s = (L * i) / (N + 1), p = at(s);
    const tick = el('line', { x1: p.x - p.nx * 6, y1: p.y - p.ny * 6, x2: p.x + p.nx * 6, y2: p.y + p.ny * 6 }, svg.querySelector('#f0ticks'));
    const side = p.ny > 0 ? -1 : 1; // put the check above the line
    const cx = p.x + p.nx * 17 * side, cy = p.y + p.ny * 17 * side;
    const chk = el('path', { d: `M${cx - 4.5} ${cy} l3.2 3.4 l6 -7.2` }, svg.querySelector('#f0checks'));
    steps.push({ s, tick, chk });
  }
  const sc = L * CUT, pc = at(sc);
  const cut = el('line', { x1: pc.x - pc.nx * 20 - 9, y1: pc.y - pc.ny * 20 + 6, x2: pc.x + pc.nx * 20 + 9, y2: pc.y + pc.ny * 20 - 6 }, svg.querySelector('#f0cut'));
  const dot = svg.querySelector('#f0dot');
  const before = steps.filter((t) => t.s < sc).length;

  function draw(v, struck, checked) {
    path.style.strokeDasharray = `${v} ${L + 2}`;
    for (let i = 0; i < steps.length; i++) {
      steps[i].tick.style.opacity = steps[i].s <= v ? 1 : 0;
      steps[i].chk.style.opacity = i < checked ? 1 : 0;
    }
    cut.style.opacity = struck ? 1 : 0;
    dot.style.opacity = v >= L - 0.5 ? 1 : 0;
  }
  if (reduce) { draw(L, true, before); return; }
  draw(0, false, 0);

  const ease = (t) => 1 - Math.pow(1 - t, 2);
  const T1 = 2300, T2 = 700, T3 = before * 130, T4 = 450, T5 = 1900; // pen to cut, hold, read back, hold, pen to finish
  let t0 = 0, raf = 0, paused = 0, pausedAt = 0, started = false, finished = false;
  function frame(now) {
    const t = Math.max(0, now - t0 - paused);
    if (t < T1) draw(sc * ease(t / T1), false, 0);
    else if (t < T1 + T2) draw(sc, true, 0);
    else if (t < T1 + T2 + T3) draw(sc, true, Math.floor((t - T1 - T2) / 130) + 1);
    else if (t < T1 + T2 + T3 + T4) draw(sc, true, before);
    else if (t < T1 + T2 + T3 + T4 + T5) draw(sc + (L - sc) * ease((t - T1 - T2 - T3 - T4) / T5), true, before);
    else { draw(L, true, before); finished = true; raf = 0; return; }
    raf = requestAnimationFrame(frame);
  }
  new IntersectionObserver(([e]) => {
    if (finished) return;
    if (e.isIntersecting) {
      if (!started) { started = true; t0 = performance.now() + 400; }
      else if (pausedAt) { paused += performance.now() - pausedAt; pausedAt = 0; }
      if (!raf) raf = requestAnimationFrame(frame);
    } else if (raf) { cancelAnimationFrame(raf); raf = 0; pausedAt = performance.now(); }
  }, { threshold: 0.3 }).observe(svg);
})();
