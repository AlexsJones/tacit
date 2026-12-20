// Fig. 3: a run written line by line. The reader strikes it; the writing stops mid-line. Then it
// carries on: the lines already written are read back and checked off (no model), the torn line is
// dropped, and writing resumes at that line. At the end each line is compared with an unbroken run.
// The lines are a real recording (samples/recording.txt); the strike and resume are an illustration.
// Time only passes while it is on screen.
(function () {
  const fig = document.getElementById('fig3');
  if (!fig) return;
  const reduce = matchMedia('(prefers-reduced-motion: reduce)').matches;
  // the recording, read from samples/recording.txt at build time: { step, ev, what, note }
  const REC = /*REC*/null;
  const LINES = REC.map((r) => r.ev + r.what + (r.note ? '\n' + r.note : ''));
  const EVL = REC.map((r) => r.ev.length);
  const AUTO = Math.max(0, REC.findIndex((r) => r.ev === 'turn 4'));
  const CH = 18, GAP = 260, READ = 110, EQ = 60;
  const num = (i) => String(i + 1).padStart(2, '0');
  const esc = (s) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;');

  const liveCol = fig.querySelector('#live'), liveOl = fig.querySelector('#liveRec'), refOl = fig.querySelector('#refRec');
  const btnStrike = fig.querySelector('#strike'), btnAgain = fig.querySelector('#again'), status = fig.querySelector('#f3status');
  const row = (ol, i) => {
    const li = document.createElement('li');
    li.innerHTML = `<span class="ck" aria-hidden="true"></span><span class="ln">${esc(REC[i].step)}</span><span class="ev"></span><span class="wh"></span>`;
    if (REC[i].ev === 'refused') li.dataset.kind = 'refused';
    ol.appendChild(li);
    return { li, ck: li.children[0], ln: li.children[1], ev: li.children[2], wh: li.children[3] };
  };
  // set a line's text (possibly only partly written) into its two cells
  function fill(r, i, t, caret) {
    const e = t.slice(0, EVL[i]), w = t.slice(EVL[i]);
    const [a, b] = w.split('\n');
    const c = caret ? '<span class="caret" aria-hidden="true"></span>' : '';
    r.ev.innerHTML = esc(e) + (caret && !w ? c : '');
    const q = (x) => esc(x).replace(/"[^"]*"?/g, (m) => `<span class="q">${m}</span>`); // a quoted value never breaks
    r.wh.innerHTML = q(a) + (b !== undefined ? `<span class="nt">${q(b)}${caret ? c : ''}</span>` : (caret && w ? c : ''));
  }
  const live = LINES.map((_, i) => row(liveOl, i));
  const ref = LINES.map((t, i) => { const r = row(refOl, i); fill(r, i, t, false); return r; });

  // state
  let text = LINES.map(() => '');   // what this run has written on each line
  let n = 0;                        // the line being written
  let phase = 'idle';               // idle | write | struck | replay | done
  let replayAt = 0, strikes = [], auto = true, firstShown = false;

  // ---- a clock that only runs while the figure is on screen ----
  let gen = 0, visible = false, raf = 0, last = 0;
  const timers = new Set();
  function loop(t) {
    const dt = last ? Math.min(t - last, 100) : 16; last = t;
    for (const tm of [...timers]) { tm.left -= dt; if (tm.left <= 0) { timers.delete(tm); tm.res(); } }
    if (visible && timers.size) raf = requestAnimationFrame(loop); else { raf = 0; last = 0; }
  }
  const kick = () => { if (!raf && visible && timers.size) { last = 0; raf = requestAnimationFrame(loop); } };
  const wait = (ms, g) => new Promise((res) => { if (g !== gen) return; timers.add({ left: ms, res: () => { if (g === gen) res(); } }); kick(); });
  const cancel = () => { gen++; timers.clear(); return gen; };

  // ---- drawing ----
  function paintLine(i, caret) {
    fill(live[i], i, text[i], caret);
  }
  function say(s) { status.textContent = s; }
  const ANG = -4 * Math.PI / 180;
  function placeScar(sc) {
    const colR = liveCol.getBoundingClientRect(), liR = live[sc.line].li.getBoundingClientRect();
    const left = -10, w = colR.width + 20;
    const x = sc.fx * colR.width - left, y = liR.top - colR.top + Math.min(liR.height, 33) / 2;
    sc.el.style.width = w + 'px';
    sc.el.style.top = (y - Math.tan(ANG) * x - 1.5) + 'px';
    sc.el.style.transform = `rotate(${ANG}rad)`;
  }
  // where the writing stopped, as a fraction of the column's width
  function stopAt(line) {
    const colR = liveCol.getBoundingClientRect();
    const c = live[line].li.querySelector('.caret');
    const r = (c || live[line].ln).getBoundingClientRect();
    return (r.left - colR.left) / colR.width;
  }
  function addScar(line, fx, animate) {
    const el = document.createElement('div'); el.className = 'scar' + (animate && !reduce ? ' draw' : ''); el.setAttribute('aria-hidden', 'true');
    liveCol.appendChild(el);
    const sc = { line, fx, el }; strikes.push(sc); placeScar(sc);
  }
  addEventListener('resize', () => strikes.forEach(placeScar));

  function reset() {
    cancel();
    text = LINES.map(() => ''); n = 0; phase = 'idle'; replayAt = 0;
    strikes.forEach((s) => s.el.remove()); strikes = [];
    live.forEach((r, i) => { r.li.classList.remove('torn', 'go'); r.ck.textContent = ''; paintLine(i, false); });
    ref.forEach((r) => { r.li.classList.remove('eq'); r.ck.textContent = ''; });
  }
  function buttons() {
    btnStrike.setAttribute('aria-disabled', String(!(phase === 'write' || phase === 'replay')));
  }

  // ---- the run ----
  async function write(g) {
    phase = 'write'; buttons();
    for (; n < LINES.length; n++) {
      const full = LINES[n];
      say(`Writing line ${num(n)}.`);
      while (text[n].length < full.length) {
        text[n] = full.slice(0, text[n].length + 1);
        paintLine(n, true);
        if (auto && n === AUTO && text[n].length === EVL[n] + 18) { strike(true); return; }
        await wait(CH, g);
      }
      paintLine(n, false);
      await wait(GAP, g);
    }
    finish(g);
  }

  function strike(byPage) {
    if (!(phase === 'write' || phase === 'replay')) return;
    auto = false;
    const g = cancel();
    let line, ch, fx;
    if (phase === 'write') {
      line = Math.min(n, LINES.length - 1); ch = text[line].length;
      fx = stopAt(line);
      if (ch > 0 && ch < LINES[line].length) { live[line].li.classList.add('torn'); paintLine(line, false); }
      say(byPage
        ? `Struck by the page at line ${num(line)}, during ${REC[line].ev}, before its answer was written down. Nothing more is written. (Press Start again to strike it yourself.)`
        : `Struck at line ${num(line)}${ch > 0 && ch < LINES[line].length ? ', mid-line' : ''}. Nothing more is written.`);
    } else {
      line = replayAt; ch = 0; fx = stopAt(line);
      say(`Struck again at line ${num(line)}, while it was carrying on. Nothing more is read.`);
    }
    phase = 'struck'; buttons();
    addScar(line, fx, true);
    wait(1500, g).then(() => carryOn(g));
  }

  function carryWords(i) {
    return /^turn /.test(REC[i].ev)
      ? `Carrying on at line ${num(i)}: the model is asked again only for ${REC[i].ev}, whose answer had not arrived.`
      : `Carrying on at line ${num(i)}, where it stopped. No model is asked again: every answer that had arrived is already written down.`;
  }
  async function carryOn(g) {
    phase = 'replay'; buttons();
    const done = text.findIndex((t, i) => t !== LINES[i]);
    const upto = done === -1 ? LINES.length : done;
    live.forEach((r) => { r.ck.textContent = ''; r.li.classList.remove('go'); });
    say(upto ? `Starting again. Reading back lines 01–${num(upto - 1)} from the recording, with no model. The files are read again and must be the same.` : 'Starting again. Nothing was written yet.');
    for (replayAt = 0; replayAt < upto; replayAt++) {
      live[replayAt].ck.textContent = '✓';
      await wait(READ, g);
    }
    if (upto < LINES.length) {
      if (text[upto]) {
        await wait(350, g);
        text[upto] = ''; live[upto].li.classList.remove('torn'); paintLine(upto, false);
      }
      live[upto].ck.textContent = '→'; live[upto].li.classList.add('go');
      strikes.forEach((s) => s.el.classList.add('old'));
      say(carryWords(upto));
      await wait(700, g);
      n = upto;
      write(g);
    } else finish(g);
  }

  async function finish(g) {
    phase = 'done'; buttons();
    say('Finished. Comparing each line with the unbroken run…');
    let same = 0;
    for (let i = 0; i < LINES.length; i++) {
      if (text[i] === LINES[i]) { same++; ref[i].ck.textContent = '='; ref[i].li.classList.add('eq'); }
      await wait(EQ, g);
    }
    const k = strikes.length;
    say(same === LINES.length
      ? `Finished. Struck ${k === 1 ? 'once' : k + ' times'}; all ${same} lines are the same as the unbroken run.`
      : `Finished. ${same} of ${LINES.length} lines are the same as the unbroken run.`);
    if (!k) say(`Finished without a strike; all ${same} lines match. Start again and strike it at any line.`);
  }

  // ---- reduced motion: a finished, still figure; the reader can choose another moment ----
  function still(line, part) {
    reset();
    for (let i = 0; i < LINES.length; i++) text[i] = LINES[i];
    live.forEach((r, i) => { paintLine(i, false); if (i < line) r.ck.textContent = '✓'; });
    live[line].ck.textContent = '→'; live[line].li.classList.add('go');
    ref.forEach((r) => { r.ck.textContent = '='; r.li.classList.add('eq'); });
    phase = 'done'; buttons();
    // where the writing stopped: put a caret there for a moment to measure it
    paintLine(line, false); fill(live[line], line, LINES[line].slice(0, part), true);
    const fx = stopAt(line); paintLine(line, false);
    addScar(line, fx, false);
    strikes.forEach((s) => s.el.classList.add('old'));
    const turn = /^turn /.test(REC[line].ev);
    say(`Struck at line ${num(line)}, mid-line. Lines 01–${num(line - 1)} were read back with no model; ${turn ? `the model was asked again only for ${REC[line].ev}` : 'no model was asked again'}; and all ${LINES.length} lines are the same as the unbroken run.`);
  }

  btnStrike.addEventListener('click', () => strike(false));
  liveCol.addEventListener('click', (e) => { if (!e.target.closest('button')) strike(false); });
  btnAgain.addEventListener('click', () => {
    auto = false;
    if (reduce) {
      const line = 1 + Math.floor(Math.random() * (LINES.length - 2));
      still(line, EVL[line] + Math.max(1, Math.floor((LINES[line].length - EVL[line]) / 2)));
      return;
    }
    reset(); const g = gen; buttons(); say('Starting.');
    wait(500, g).then(() => write(g));
  });

  if (reduce) {
    btnStrike.hidden = true;
    btnAgain.textContent = 'Strike it at another line';
    still(AUTO, EVL[AUTO] + 18);
  } else {
    reset(); buttons();
    say('Writes when it comes into view.');
  }

  new IntersectionObserver(([e]) => {
    visible = e.isIntersecting;
    if (visible && !reduce && !firstShown) {
      firstShown = true; const g = gen;
      say('Starting.');
      wait(600, g).then(() => write(g));
    }
    kick();
  }, { threshold: 0.35 }).observe(fig);
})();
