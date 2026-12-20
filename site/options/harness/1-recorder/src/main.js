// Tacit — the recording. The pen writes as the tape feeds; a cut tape carries on from what was written.
(() => {
  const NS = 'http://www.w3.org/2000/svg';
  const RM = matchMedia('(prefers-reduced-motion: reduce)');
  const reduced = () => RM.matches;
  const el = (tag, attrs = {}, parent) => {
    const e = document.createElementNS(NS, tag);
    for (const k in attrs) e.setAttribute(k, attrs[k]);
    if (parent) parent.appendChild(e);
    return e;
  };
  const pd = (pts) => pts.length ? 'M' + pts.map((p) => p[0].toFixed(1) + ',' + p[1].toFixed(1)).join('L') : '';
  const ease = (f) => f * f * (3 - 2 * f);

  // One run of `diagnose`, as it would be recorded. The replies are scripted (an illustration).
  // y: where the pen sits relative to the ruled goal line (0), from -1 to 1.
  const START_Y = 0.85;
  // The real recording (samples/recording.txt), read at build time. Only y and d are drawing choices:
  // y is where the pen sits relative to the ruled goal line (0); d is how long the pen takes over the event.
  const RECORDING = /*RECORDING*/;
  const Y = [0.70, 0.52, 0.64, -0.30, -0.82, -0.18, 0.30, 0.55, 0.86, 0.36, -0.24, -0.42, 0.12, -0.05, 0];
  const DUR = { read: 380, turn: 900, refused: 300, accepted: 300, reached: 340, goal: 420 };
  const STEPS = RECORDING.map((e, i) => ({ ...e, y: Y[i] ?? 0, d: DUR[e.kind] || 400, bad: e.kind === 'refused', end: i === RECORDING.length - 1 }));
  const N = STEPS.length;

  // ------------------------------------------------------------------------------------------
  // A strip chart: one run, written by a pen; can be killed, replayed with no model, carried on.
  class Strip {
    constructor(fig, opt) {
      this.fig = fig; this.svg = fig.querySelector('.strip-svg'); this.opt = opt;
      this.visible = false; this.reset(); this.build();
      new ResizeObserver(() => this.layout()).observe(this.svg);
      new IntersectionObserver((es) => {
        for (const e of es) { this.visible = e.isIntersecting; if (this.visible) { this.opt.onVisible && this.opt.onVisible(this); kick(); } }
      }, { rootMargin: '40px' }).observe(fig);
    }
    reset() {
      this.phase = 'idle'; this.pos = 0; this.rec = 0; this.g = 0; this.gMax = 0; this.wait = 0;
      this.cuts = []; this.lost = []; this.recording = []; this.killedInReplay = false; this.replayedShown = 0; this.autoKilled = false;
    }
    build() {
      const s = this.svg;
      this.gGoal = el('g', {}, s);
      this.gRef = el('path', { fill: 'none', stroke: 'rgba(19,32,26,.15)', 'stroke-width': 8, 'stroke-linecap': 'round', 'stroke-linejoin': 'round' }, s);
      this.gLost = el('g', { fill: 'none', stroke: 'var(--ink-2)', 'stroke-width': 1.6, 'stroke-dasharray': '1.5 4', 'stroke-linecap': 'round' }, s);
      this.gGhost = el('path', { fill: 'none', stroke: 'rgba(27,67,162,.19)', 'stroke-width': 10, 'stroke-linecap': 'round', 'stroke-linejoin': 'round' }, s);
      this.gCuts = el('g', {}, s);
      this.gLive = el('path', { fill: 'none', stroke: 'var(--pen)', 'stroke-width': 2.1, 'stroke-linecap': 'round', 'stroke-linejoin': 'round' }, s);
      this.gDots = el('g', {}, s);
      this.gHead = el('g', {}, s);
      this.arm = el('line', { stroke: 'var(--ink-2)', 'stroke-width': 1 }, this.gHead);
      this.head = el('circle', { r: 5.5, fill: 'var(--paper)', stroke: 'var(--pen)', 'stroke-width': 2 }, this.gHead);
      this.ghead = el('circle', { r: 7, fill: 'none', stroke: 'var(--pen)', 'stroke-width': 1.4, 'stroke-dasharray': '3 3' }, s);
      this.gEnd = el('g', {}, s);
      this.layout();
    }
    layout() {
      const w = Math.max(280, Math.round(this.svg.getBoundingClientRect().width || 600));
      const phone = w < 560;
      const h = this.opt.height ? this.opt.height(w) : (phone ? 210 : 250);
      this.w = w; this.h = h; this.phone = phone;
      this.padL = phone ? 34 : 52; this.padR = phone ? 14 : 22;
      this.mid = Math.round(h * 0.53); this.amp = h * 0.3;
      this.svg.setAttribute('viewBox', `0 0 ${w} ${h}`); this.svg.setAttribute('height', h);
      // static: the ruled goal line, step numbers, the uncut run
      const g = this.gGoal; g.textContent = '';
      el('line', { x1: 0, x2: w, y1: this.mid, y2: this.mid, stroke: 'var(--ink)', 'stroke-width': 1.4 }, g);
      el('text', { x: 0, y: this.mid - 8 }, g).textContent = 'goal';
      for (let i = 1; i <= N; i++) {
        const x = this.X(i);
        el('line', { x1: x, x2: x, y1: h - 22, y2: h - 16, stroke: 'var(--ink-2)', 'stroke-width': 1 }, g);
        if (!this.phone || i % 2 === 1) { const t = el('text', { x, y: h - 3, 'text-anchor': 'middle' }, g); t.textContent = String(i); }
      }
      this.gRef.setAttribute('d', this.opt.ref ? pd(this.range(0, N)) : '');
      this.render();
    }
    X(i) { return this.padL + (i / N) * (this.w - this.padL - this.padR); }
    Yv(v) { return this.mid + v * this.amp; }
    at(pos) {
      pos = Math.max(0, Math.min(N, pos));
      const i = Math.min(N - 1, Math.floor(pos)), f = pos - i;
      const y0 = i === 0 ? START_Y : STEPS[i - 1].y, y1 = STEPS[i].y;
      const wig = 0.16 * Math.sin(Math.PI * f) * Math.sin(3 * Math.PI * f + i * 1.7);
      return [this.X(i) + (this.X(i + 1) - this.X(i)) * f, this.Yv(y0 + (y1 - y0) * ease(f) + wig)];
    }
    range(a, b) {
      const out = []; if (b <= a) return out;
      const M = 28;
      for (let p = a; p < b; p += 1 / M) out.push(this.at(p));
      out.push(this.at(b)); return out;
    }
    // ---- the run ----
    active() { return ['writing', 'replaying', 'restoring'].includes(this.phase) || this.wait > 0; }
    start() { this.reset(); this.phase = 'writing'; this.opt.onChange && this.opt.onChange(this, 'start'); this.render(); kick(); }
    kill() {
      if (this.phase === 'writing') {
        if (this.pos > this.rec + 0.01) this.lost.push([this.rec, this.pos]);
        this.cuts.push(this.pos); this.pos = this.rec; this.killedInReplay = false;
      } else if (this.phase === 'replaying' || this.phase === 'restoring') {
        this.killedInReplay = true; this.g = 0;
      } else return;
      this.phase = 'killed'; this.opt.onChange && this.opt.onChange(this, 'kill'); this.render();
    }
    resume() {
      if (this.phase !== 'killed') return;
      this.phase = 'replaying'; this.g = 0; this.replayedShown = 0;
      this.opt.onChange && this.opt.onChange(this, 'replay'); this.render(); kick();
    }
    tick(dt) {
      if (this.wait > 0) { this.wait -= dt; if (this.wait <= 0) { this.wait = 0; this.opt.onWait && this.opt.onWait(this); } return; }
      if (this.phase === 'writing') {
        this.pos += dt / STEPS[this.rec].d;
        if (this.opt.autoKillAt != null && !this.autoKilled && this.pos >= this.opt.autoKillAt) {
          this.autoKilled = true; this.pos = this.opt.autoKillAt; this.kill(); return;
        }
        if (this.pos >= this.rec + 1) {
          this.rec++; this.pos = this.rec; this.recording.push(this.rec);
          this.opt.onChange && this.opt.onChange(this, 'record');
          if (this.rec === N) { this.phase = 'done'; this.opt.onChange && this.opt.onChange(this, 'done'); }
        }
      } else if (this.phase === 'replaying') {
        this.g += dt / 95;
        const shown = Math.min(this.rec, Math.floor(this.g + 1e-6));
        if (shown !== this.replayedShown) { this.replayedShown = shown; this.opt.onChange && this.opt.onChange(this, 'replayed'); }
        if (this.g >= this.rec) {
          this.g = this.rec; this.gMax = Math.max(this.gMax, this.rec); this.phase = 'restoring'; this.restoreT = 650;
          this.opt.onChange && this.opt.onChange(this, 'restore');
        }
      } else if (this.phase === 'restoring') {
        this.restoreT -= dt;
        if (this.restoreT <= 0) { this.phase = 'writing'; this.opt.onChange && this.opt.onChange(this, 'carry'); }
      }
    }
    // run the whole thing at once: for reduced motion, a finished still
    finish(killAt) {
      this.reset(); this.opt.quiet = true; this.phase = 'writing'; this.autoKilled = true;
      let guard = 0, killed = false;
      while (this.phase !== 'done' && guard++ < 20000) {
        if (!killed && this.phase === 'writing' && this.pos >= killAt) { this.pos = killAt; this.kill(); killed = true; this.resume(); continue; }
        this.tick(8);
      }
      this.opt.quiet = false; this.render();
    }
    render() {
      const { h } = this;
      // live trace and in-flight step
      this.gLive.setAttribute('d', pd(this.range(0, this.pos)));
      // pieces written but never recorded: the step in flight when the process was killed
      this.gLost.textContent = '';
      for (const [a, b] of this.lost) el('path', { d: pd(this.range(a, b)) }, this.gLost);
      // the replay with no model
      const gEnd = this.phase === 'replaying' ? Math.max(this.g, this.gMax) : this.gMax;
      this.gGhost.setAttribute('d', pd(this.range(0, gEnd)));
      // cuts in the tape
      this.gCuts.textContent = '';
      let lastX = -1e9, row = 0;
      this.cuts.forEach((p) => {
        const x = this.at(p)[0];
        let d = `M${x},0`; for (let y = 0, k = 0; y <= h - 26; y += 7, k++) d += `L${x + (k % 2 ? 3.5 : -3.5)},${y}`;
        el('path', { d, fill: 'none', stroke: 'var(--ink)', 'stroke-width': 1.5 }, this.gCuts);
        row = x - lastX < 64 ? row + 1 : 0; lastX = x;
        const t = el('text', { x: x + 7, y: 12 + row * 14, class: 't-ink' }, this.gCuts); t.textContent = 'kill';
      });
      // recorded answers: a dot for each; refused in red
      this.gDots.textContent = '';
      for (let i = 1; i <= this.rec; i++) {
        const [x, y] = this.at(i), s = STEPS[i - 1];
        if (s.bad) {
          el('path', { d: `M${x - 5},${y - 5}L${x + 5},${y + 5}M${x + 5},${y - 5}L${x - 5},${y + 5}`, stroke: 'var(--red)', 'stroke-width': 2.2 }, this.gDots);
          const below = s.y > 0; const t = el('text', below ? { x: x - 7, y: y + 18, 'text-anchor': 'end', class: 't-red' } : { x: x + 4, y: y - 12, class: 't-red' }, this.gDots); t.textContent = 'refused';
        } else if (!s.end) el('circle', { cx: x, cy: y, r: 3.2, fill: 'var(--pen)' }, this.gDots);
      }
      // the pen
      const writing = ['writing', 'killed', 'restoring', 'replaying'].includes(this.phase) || (this.phase === 'idle' && this.opt.showIdlePen);
      this.gHead.style.display = writing ? '' : 'none';
      if (writing) {
        const [x, y] = this.at(this.pos);
        this.arm.setAttribute('x1', x); this.arm.setAttribute('x2', x); this.arm.setAttribute('y1', 0); this.arm.setAttribute('y2', y - 6);
        this.head.setAttribute('cx', x); this.head.setAttribute('cy', y);
        this.head.setAttribute('stroke', this.phase === 'writing' ? 'var(--pen)' : 'var(--ink-2)');
      }
      // the replay head
      if (this.phase === 'replaying') { const [x, y] = this.at(this.g); this.ghead.setAttribute('cx', x); this.ghead.setAttribute('cy', y); this.ghead.style.display = ''; }
      else this.ghead.style.display = 'none';
      // the finish: the same mark
      this.gEnd.textContent = '';
      const [ex, ey] = this.at(N);
      if (this.opt.ref || this.phase === 'done') {
        el('circle', { cx: ex, cy: ey, r: 7.5, fill: 'none', stroke: this.phase === 'done' ? 'var(--pen)' : 'rgba(19,32,26,.3)', 'stroke-width': 2 }, this.gEnd);
      }
      if (this.phase === 'done') {
        el('circle', { cx: ex, cy: ey, r: 3.2, fill: 'var(--pen)' }, this.gEnd);
        const ly = ey + (this.phone ? 34 : 42);
        el('line', { x1: ex, x2: ex, y1: ey + 9, y2: ly - 11, stroke: 'var(--pen)', 'stroke-width': 1 }, this.gEnd);
        const t = el('text', { x: ex + 6, y: ly, 'text-anchor': 'end', class: 't-pen' }, this.gEnd);
        t.textContent = this.opt.ref ? (this.phone ? 'same mark' : 'reached · same mark') : 'reached';
      }
    }
  }

  // ---- the shared animation loop: runs only while something visible is moving ----
  const strips = [];
  let raf = 0, last = 0;
  function loop(ts) {
    const dt = last ? Math.min(50, ts - last) : 16; last = ts;
    let any = false;
    for (const s of strips) if (s.visible && s.active()) { s.tick(dt); s.render(); any = true; }
    if (any) raf = requestAnimationFrame(loop); else { raf = 0; last = 0; }
  }
  function kick() { if (!raf) { last = 0; raf = requestAnimationFrame(loop); } }

  // ---- the opening strip: plays once, wordless ----
  const heroFig = document.getElementById('hero-fig');
  const again = document.getElementById('hero-again');
  let heroStarted = false;
  const hero = new Strip(heroFig, {
    autoKillAt: 9.5,
    height: (w) => (w < 560 ? 190 : 230),
    onVisible: (s) => { if (!heroStarted && !reduced()) { heroStarted = true; setTimeout(() => s.start(), 500); } },
    onChange: (s, what) => {
      if (s.opt.quiet) return;
      if (what === 'kill') { s.wait = 1100; }
      if (what === 'done') again.hidden = false;
    },
    onWait: (s) => s.resume(),
  });
  strips.push(hero);
  again.addEventListener('click', () => { again.hidden = true; if (reduced()) hero.finish(9.5); else hero.start(); });

  // ---- section 3: the reader kills the run ----
  const demoFig = document.getElementById('demo-fig');
  const btn = document.getElementById('demo-btn');
  const status = document.getElementById('demo-status');
  const list = document.getElementById('demo-list');
  const killSel = document.getElementById('demo-kill');
  const say = (t) => { status.textContent = t; };
  const pad = (i) => String(i).padStart(2, '0');

  function renderList(s) {
    const rows = [];
    for (let i = 1; i <= s.rec; i++) {
      const st = STEPS[i - 1];
      const replayed = (s.phase === 'replaying' && i <= s.replayedShown) || (s.phase !== 'replaying' && i <= s.gMax);
      const k = st.bad ? 'no' : st.end || st.kind === 'reached' ? 'done' : st.kind === 'accepted' ? 'acc' : '';
      const note = st.note ? ` <span class="ok">${escapeHtml(st.note)}</span>` : '';
      rows.push(`<li><span class="i">${pad(i)}</span><span class="rp" title="${replayed ? 'replayed with no model' : ''}">${replayed ? '↺' : ''}</span><span class="x"><span class="ev ${k}">${escapeHtml(st.event)}</span> ${escapeHtml(st.what)}${note}</span></li>`);
    }
    if (s.phase === 'writing' && s.rec < N) rows.push(`<li class="pending"><span class="i">${pad(s.rec + 1)}</span><span></span><span class="x">in flight…</span></li>`);
    if (s.phase === 'killed' && s.lost.length && !s.killedInReplay && s.lost[s.lost.length - 1][0] === s.rec) rows.push(`<li class="lost"><span class="i">${pad(s.rec + 1)}</span><span></span><span class="x">killed in flight: not recorded</span></li>`);
    list.innerHTML = rows.join('');
  }
  const escapeHtml = (t) => t.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/"[^"]{1,16}"/g, (q) => `<span class="nw">${q}</span>`);

  function setBtn(s) {
    const map = { idle: 'Start the run', writing: 'Kill the process', replaying: 'Kill the process', restoring: 'Kill the process', killed: 'Carry on from the recording', done: 'Run again' };
    btn.textContent = map[s.phase];
    btn.classList.toggle('kill', ['writing', 'replaying', 'restoring'].includes(s.phase));
  }
  function finalWords(s) {
    const same = s.recording.length === N && s.recording.every((v, i) => v === i + 1);
    const k = s.cuts.length;
    return same
      ? `Reached. Killed ${k === 1 ? 'once' : k + ' times'}, and the recording has the same ${N} events as the uncut run. The pen ends on the same mark.`
      : `Reached, but the recording differs from the uncut run.`;
  }

  const demo = new Strip(demoFig, {
    ref: true, showIdlePen: true,
    onChange: (s, what) => {
      if (s.opt.quiet) return;
      renderList(s); setBtn(s);
      if (what === 'start') say('Writing. Each event is recorded the moment it happens. Kill the process whenever you like.');
      if (what === 'kill') say(s.killedInReplay
        ? `Killed again, while carrying on. The recording is untouched: ${s.rec} entries.`
        : `Killed during event ${pad(s.rec + 1)} (${STEPS[s.rec].event}). The recording holds ${s.rec} ${s.rec === 1 ? 'event' : 'events'}${STEPS[s.rec].kind === 'turn' ? `; the answer to ${STEPS[s.rec].event} had not arrived` : ''}.`);
      if (what === 'replay') say(`Carrying on: replaying ${s.rec} recorded ${s.rec === 1 ? 'event' : 'events'} with no model…`);
      if (what === 'restore') say('The files are read again, and must be the same…');
      if (what === 'carry') say(STEPS[s.rec].kind === 'turn'
        ? `Asking the model again only for ${STEPS[s.rec].event}, whose answer had not arrived. Carrying on from event ${pad(s.rec + 1)}.`
        : `Carrying on from event ${pad(s.rec + 1)}, where it stopped. The model is not asked again for anything already written down.`);
      if (what === 'done') say(s.cuts.length ? finalWords(s) : `Reached, with no kill. Run it again and kill it partway.`);
    },
  });
  strips.push(demo);
  btn.addEventListener('click', () => {
    const s = demo;
    if (s.phase === 'idle' || s.phase === 'done') s.start();
    else if (s.phase === 'killed') s.resume();
    else s.kill();
    btn.focus();
  });

  // reduced motion: finished, still figures. The reader picks where the kill happened.
  for (let i = 1; i <= N - 1; i++) { const o = document.createElement('option'); o.value = i; o.textContent = String(i); if (i === 10) o.selected = true; killSel.appendChild(o); }
  function still() {
    const k = +killSel.value;
    demo.finish(k - 0.5); renderList(demo); setBtn(demo);
    say(`Finished run, killed during event ${pad(k)} (${STEPS[k - 1].event}). ` + finalWords(demo));
  }
  killSel.addEventListener('change', still);

  // ---- the page's own trace: the tape feeds as you scroll, the pen stays put ----
  const tape = document.getElementById('tape');
  const tsvg = document.getElementById('trace');
  const nib = document.getElementById('nib');
  const endmark = document.getElementById('endmark');
  const splice = document.querySelector('.splice');
  let T = null;
  function buildTrace() {
    const cs = getComputedStyle(document.documentElement);
    const gx = parseFloat(cs.getPropertyValue('--goal-x')), amp = parseFloat(cs.getPropertyValue('--amp'));
    const H = tape.offsetHeight, top = tape.getBoundingClientRect().top + scrollY;
    const y0 = 44;
    const er = endmark.getBoundingClientRect();
    const y1 = er.top + scrollY - top + er.height / 2;
    const sy = splice.getBoundingClientRect().top + scrollY - top + 12;
    const A = (y) => amp * Math.min(1, Math.max(0, (y1 - y) / 700)) * (0.55 + 0.45 * Math.min(1, (y - y0) / 300));
    const X = (y) => gx + A(y) * (0.55 * Math.sin(y / 173 + 0.4) + 0.3 * Math.sin(y / 61 + 1.3) + 0.15 * Math.sin(y / 23 + 2.1));
    T = { gx, y0, y1, H, top, X, sy };
    tsvg.setAttribute('height', H); tsvg.setAttribute('viewBox', `0 0 ${tape.offsetWidth} ${H}`);
    tsvg.textContent = '';
    const defs = el('defs', {}, tsvg);
    const cp = el('clipPath', { id: 'feed' }, defs);
    T.clip = el('rect', { x: 0, y: 0, width: tape.offsetWidth, height: H }, cp);
    // the ruled goal line, drawn before the pen starts
    el('line', { x1: gx, x2: gx, y1: y0 - 26, y2: y1, stroke: 'var(--ink)', 'stroke-width': 1.2 }, tsvg);
    const pts = []; for (let y = y0; y < y1; y += 5) pts.push([X(y), y]); pts.push([gx, y1]);
    const ghost = []; for (let y = y0; y < sy; y += 5) ghost.push([X(y), y]);
    const g = el('g', { 'clip-path': 'url(#feed)' }, tsvg);
    el('path', { d: pd(ghost), fill: 'none', stroke: 'rgba(27,67,162,.16)', 'stroke-width': 8, 'stroke-linecap': 'round' }, g);
    el('path', { d: pd(pts), fill: 'none', stroke: 'var(--pen)', 'stroke-width': 1.7, 'stroke-linejoin': 'round' }, g);
    el('circle', { cx: gx, cy: y1, r: 7, fill: 'var(--paper)', stroke: 'var(--pen)', 'stroke-width': 2 }, g);
    el('circle', { cx: gx, cy: y1, r: 2.8, fill: 'var(--pen)' }, g);
    // the splice across this page's own tape
    const ss = splice.querySelector('.splice-svg'); ss.textContent = '';
    const sw = splice.offsetWidth; let d = 'M0,12';
    for (let x = 0, k = 0; x <= sw; x += 8, k++) d += `L${x},${12 + (k % 2 ? 4 : -4)}`;
    el('path', { d, fill: 'none', stroke: 'var(--ink)', 'stroke-width': 1.3, 'stroke-dasharray': '' }, ss);
    feed();
  }
  function feed() {
    if (!T) return;
    if (reduced()) { T.clip.setAttribute('height', T.H); document.body.classList.add('no-nib'); return; }
    document.body.classList.remove('no-nib');
    // the pen sits a little below the middle of the screen; near the end the feed speeds up
    // just enough that the last scroll brings the pen to the finish mark
    const maxS = Math.max(1, document.documentElement.scrollHeight - innerHeight);
    const raw = scrollY + innerHeight * 0.58 - T.top, rawMax = maxS + innerHeight * 0.58 - T.top;
    const k = rawMax < T.y1 ? (T.y1 - T.y0) / Math.max(1, rawMax - T.y0) : 1;
    const y = Math.max(T.y0, Math.min(T.y1, T.y0 + (raw - T.y0) * k));
    T.clip.setAttribute('height', y);
    nib.style.transform = `translate(${T.X(y).toFixed(1)}px, ${y.toFixed(1)}px)`;
  }
  let fq = 0;
  addEventListener('scroll', () => { if (!fq) fq = requestAnimationFrame(() => { fq = 0; feed(); }); }, { passive: true });
  let rt = 0;
  const rebuild = () => { clearTimeout(rt); rt = setTimeout(buildTrace, 120); };
  new ResizeObserver(rebuild).observe(tape);

  function applyMotion() {
    document.body.classList.toggle('reduce', reduced());
    if (reduced()) {
      hero.finish(9.5); again.hidden = true;
      still();
    } else if (demo.phase === 'done' && demo.cuts.length && !demo.opt.quiet) {
      // leave a finished run as it is
    } else {
      demo.reset(); demo.render(); renderList(demo); setBtn(demo);
      say('Press Start, then kill the process whenever you like.');
    }
    feed();
  }
  RM.addEventListener('change', applyMotion);
  applyMotion();
  if (document.fonts && document.fonts.ready) document.fonts.ready.then(buildTrace); else buildTrace();
  window.__tacit = { hero, demo, STEPS };
})();
