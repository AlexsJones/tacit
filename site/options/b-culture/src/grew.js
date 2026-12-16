// grew.js: scene 2, the language one worker really grew, drawn from src/specimen.json.
const escH = (s) => String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
const RESULT = { kept: ['kept', 'kept'], 'turned away': ['turned away', 'away'], null: ['no comparison', 'none'] };
function veinPath(pts) { // smooth path through points
  let d = `M${pts[0][0].toFixed(1)} ${pts[0][1].toFixed(1)}`;
  for (let i = 1; i < pts.length; i++) { const [x0, y0] = pts[i - 1], [x1, y1] = pts[i]; const my = (y0 + y1) / 2; d += ` C${x0.toFixed(1)} ${my.toFixed(1)} ${x1.toFixed(1)} ${my.toFixed(1)} ${x1.toFixed(1)} ${y1.toFixed(1)}`; }
  return d;
}
const VEIN = (d, w, pale) => pale
  ? `<path d="${d}" fill="none" stroke="#cfccbc" stroke-width="${w}" stroke-linecap="round" opacity=".9"/>`
  : `<path d="${d}" fill="none" stroke="#8a6206" stroke-opacity=".55" stroke-width="${w + 1.6}" stroke-linecap="round"/><path d="${d}" fill="none" stroke="#e6b81f" stroke-width="${w}" stroke-linecap="round"/><path d="${d}" fill="none" stroke="#fbe9a0" stroke-opacity=".55" stroke-width="${Math.max(0.6, w * 0.3)}" stroke-linecap="round"/>`;
const NODE = (x, y, r, pale) => { r = +r; return pale
  ? `<circle cx="${x}" cy="${y}" r="${r}" fill="#ddd9c9" stroke="#bdb8a4" stroke-width="1"/>`
  : `<circle cx="${x}" cy="${y}" r="${(r + 1.3).toFixed(1)}" fill="#8a6206" fill-opacity=".5"/><circle cx="${x}" cy="${y}" r="${r}" fill="url(#nodeg)"/>`; };
const DEFS = '<defs><radialGradient id="nodeg" cx=".4" cy=".35" r=".7"><stop offset="0" stop-color="#fff7cf"/><stop offset=".55" stop-color="#ecc53a"/><stop offset="1" stop-color="#c08f0c"/></radialGradient></defs>';

class Grew {
  constructor(data) {
    this.d = data;
    this.tries = $('#tries'); this.svg = $('#record-svg'); this.panel = $('#panel'); this.panelHome = this.panel.parentNode;
    this.wide = matchMedia('(min-width:960px)');
    this.buildList(); this.buildLang(); this.unseen(); this.pair();
    this.wide.addEventListener('change', () => this.place());
  }
  buildList() {
    let html = '', id = 0;
    this.items = [];
    this.d.runs.forEach((run, ri) => {
      html += `<li class="run" data-run="${ri}">${escH(run.books)} · ${run.turns} turns</li>`;
      run.steps.forEach((s) => {
        const [res, cls] = RESULT[s.result === null ? 'null' : s.result];
        this.items.push({ kind: 'try', run: ri, s, id });
        html += `<li><button type="button" aria-pressed="false" data-i="${id}"><span class="t">turn ${s.turn}</span><span class="w">${escH(s.word)}</span><span class="res ${cls}">${res}</span></button></li>`;
        id++;
      });
    });
    this.tries.innerHTML = html;
    this.tries.addEventListener('click', (e) => { const b = e.target.closest('button'); if (b) this.choose(+b.dataset.i, b); });
    this.draw();
    addEventListener('resize', () => this.draw());
    if (document.fonts) document.fonts.ready.then(() => this.draw());
  }
  draw() {
    const top = this.tries.getBoundingClientRect().top, H = this.tries.offsetHeight;
    this.svg.setAttribute('viewBox', `0 0 112 ${H}`);
    const cy = (el) => { const r = el.getBoundingClientRect(); return r.top - top + r.height / 2; };
    let out = DEFS, idx = 0;
    const R = rng(1234);
    const runs = Array.from(this.tries.querySelectorAll('.run'));
    this.d.runs.forEach((run, ri) => {
      const head = runs[ri], y0 = cy(head) + 8;
      const rows = run.steps.map(() => this.tries.querySelector(`button[data-i="${idx++}"]`));
      const ys = rows.map(cy);
      // the main vein: the worker's language, from the spore down
      const spine = [[22, y0]].concat(ys.map((y) => [22 + (R() - 0.5) * 5, y]));
      out += VEIN(veinPath(spine), 5, false);
      out += `<circle cx="22" cy="${y0}" r="7" fill="url(#nodeg)" stroke="#8a6206" stroke-opacity=".5"/>`;
      const kept = {};
      let builds = '', nodes = '';
      run.steps.forEach((s, k) => {
        const y = ys[k], w = R() * 4 - 2;
        const A = `M22 ${y - 9} C44 ${y - 16 + w} 66 ${y - 8} 84 ${y}`, B = `M22 ${y + 9} C44 ${y + 16 - w} 66 ${y + 8} 84 ${y}`;
        if (s.result === 'kept') {
          out += VEIN(A, 1.5, false) + VEIN(B, 1.5, false);
          nodes += NODE(84, y.toFixed(1), (2.2 + Math.sqrt(s.lines) * 0.55).toFixed(1), false);
        } else if (s.result === 'turned away') {
          out += VEIN(`M22 ${y - 9} C44 ${y - 16 + w} 62 ${y - 10} 80 ${y - 7}`, 1.4, true) + VEIN(`M22 ${y + 9} C44 ${y + 16 - w} 62 ${y + 10} 80 ${y + 7}`, 1.4, true);
        } else {
          out += VEIN(`M22 ${y - 6} C38 ${y - 9} 50 ${y - 4} 60 ${y - 2}`, 1.3, true);
        }
        // a word built from other words: a thick vein grows out of their nodes
        if (s.uses && s.uses.length) {
          for (const u of s.uses) if (kept[u] != null) {
            const y1 = kept[u];
            builds += VEIN(`M84 ${y1} C106 ${y1 + 10} 106 ${y - 10} 84 ${y}`, 3, s.result !== 'kept');
          }
        }
        if (s.result === 'kept') kept[s.word] = y;
      });
      out += builds + nodes;
    });
    this.svg.innerHTML = out;
  }
  // the four words that remain: the same picture, in the same material, as step 4 of the life of a word
  buildLang() {
    const W = this.d.words;
    this.langPos = { norm_name: [21, 29, 'l'], parse_date: [79, 29, 'r'], parse_amount: [46.5, 46, 'l'], month_end: [50, 87.5, 'c'] };
    const me = W.find((w) => w.word === 'month_end');
    if (!me || ['norm_name', 'parse_amount', 'parse_date'].some((u) => !me.uses.includes(u)) || W.some((w) => !this.langPos[w.word])) console.warn('the four words in specimen.json no longer match the picture');
    const box = $('#lang');
    box.innerHTML = '<canvas class="lang-cv" aria-hidden="true"></canvas><span class="lab lang-spore" aria-hidden="true">spore: the language</span><div class="lang-btns" id="lang-btns"></div>';
    this.langP = wordPaths();
    const btns = $('#lang-btns');
    btns.innerHTML = W.map((w, i) => `<button type="button" aria-pressed="false" data-w="${i}" class="${(this.langPos[w.word] || [0, 0, 'c'])[2]}${w.uses.length ? ' big' : ''}"><span>${escH(w.word)}</span></button>`).join('');
    btns.addEventListener('click', (e) => { const b = e.target.closest('button'); if (b) this.chooseWord(+b.dataset.w, b); });
    this.drawLang();
    addEventListener('resize', () => this.drawLang());
  }
  drawLang() {
    const box = $('#lang'), cv = box.querySelector('canvas'), Wd = box.clientWidth, Hd = box.clientHeight; if (!Wd || !Hd) return;
    const k = Math.min(devicePixelRatio || 1, 2); cv.width = Math.round(Wd * k); cv.height = Math.round(Hd * k);
    const sx = Math.min(Wd, Hd * 1.2) / 100, sy = Math.min(Hd, Wd * 1.2) / 100;
    const M = { s: Math.min(sx, sy), sx, sy, ox: (Wd - 100 * sx) / 2, oy: (Hd - 100 * sy) / 2 };
    const c = cv.getContext('2d'); c.setTransform(k, 0, 0, k, 0, 0); c.clearRect(0, 0, Wd, Hd);
    const P = this.langP, { NN, PA, PD, ME } = P.nodes, T = 100;
    const fine = { t0: -1, dur: 0, w0: 0.8, w1: 0.7 }, thick = { t0: -1, dur: 0, w0: 1.9, w1: 2.5, root: 0.2 };
    [...P.nn, ...P.pd, ...P.pa].forEach((path) => drawStrand(c, Object.assign({ path }, fine), T, 0, M));
    [P.vNN, P.vPD, P.vPA].forEach((path) => drawStrand(c, Object.assign({ path }, thick), T, 0, M));
    [[W_SP, 2.3], [NN, 2], [PD, 2], [PA, 2], [ME, 3.6]].forEach(([p, r]) => drawNode(c, { p, r, t0: -99 }, T, 0, M));
    const at = (x, y) => [(M.ox + x * sx).toFixed(1) + 'px', (M.oy + y * sy).toFixed(1) + 'px'];
    const sp = box.querySelector('.lang-spore'); [sp.style.left, sp.style.top] = at(54, 4.6);
    box.querySelectorAll('.lang-btns button').forEach((b) => { const p = this.langPos[this.d.words[+b.dataset.w].word]; if (p) [b.style.left, b.style.top] = at(p[0], p[1]); });
  }
  press(btn) {
    document.querySelectorAll('#tries button[aria-pressed="true"], #lang-btns button[aria-pressed="true"]').forEach((b) => b.setAttribute('aria-pressed', 'false'));
    if (btn) btn.setAttribute('aria-pressed', 'true');
    this.btn = btn;
  }
  place() {
    const btn = this.btn;
    if (this.wide.matches || !btn) { if (this.panel.parentNode !== this.panelHome) this.panelHome.appendChild(this.panel); return; }
    const li = btn.closest('li') || $('.lang');
    li.after(this.panel);
  }
  choose(i, btn) {
    if (this.btn === btn && this.panel.classList.contains('open')) { this.press(null); this.panel.classList.remove('open'); return; }
    const it = this.items[i], s = it.s, run = this.d.runs[it.run];
    const [res] = RESULT[s.result === null ? 'null' : s.result];
    let h = `<h4>${escH(s.word)}</h4><p class="meta">${escH(run.books)} · turn ${s.turn} · ${res} · ${s.lines} lines${s.uses.length ? ' · built from ' + s.uses.map(escH).join(', ') : ''}</p>`;
    h += `<p class="says">${escH(s.says)}</p>`;
    if (s.why) h += `<p class="why">${escH(s.why)}</p>`;
    if (s.result === null) h += `<p class="meta">This try did not get as far as a comparison.</p>`;
    this.show(h, btn);
  }
  chooseWord(i, btn) {
    if (this.btn === btn && this.panel.classList.contains('open')) { this.press(null); this.panel.classList.remove('open'); return; }
    const w = this.d.words[i];
    const n = (c) => c.replace(/\n+$/, '').split('\n').length;
    let h = `<h4>${escH(w.word)}</h4><p class="meta">one of the four words that remain${w.takes.length ? ' · takes ' + w.takes.map(escH).join(', ') : ''}${w.uses.length ? ' · built from ' + w.uses.map(escH).join(', ') : ''}</p>`;
    h += `<p class="says">${escH(w.says)}</p>`;
    h += `<div class="codes"><div class="code"><h5>first version · ${n(w.first)} lines</h5><pre tabindex="0">${escH(w.first)}</pre></div><div class="code"><h5>second version, written from the description alone · ${n(w.second)} lines</h5><pre tabindex="0">${escH(w.second)}</pre></div></div>`;
    this.show(h, btn);
  }
  show(h, btn) {
    this.press(btn); this.panel.innerHTML = h; this.panel.classList.add('open'); this.place();
    if (!this.wide.matches) { const r = this.panel.getBoundingClientRect(); if (r.bottom > innerHeight) this.panel.scrollIntoView({ block: 'nearest', behavior: RM ? 'auto' : 'smooth' }); }
  }
  unseen() {
    const u = this.d.unseen, total = u['sets of books'], right = u.right, none = u['refused, because the two versions differed'], wrong = u.wrong;
    if (right + none + wrong !== total) console.warn('unseen counts do not add up');
    let s = DEFS; const R = rng(99);
    for (let i = 0; i < total; i++) {
      const c = i % 10, r = (i / 10) | 0, x = 24 + c * 29 + (c >= 5 ? 10 : 0), y = 16 + r * 23 + (r >= 8 ? 8 : 0), j = (R() - 0.5) * 3;
      if (i < right) s += VEIN(`M${x - 10} ${y - 6} Q${x - 4} ${y - 7 + j} ${x} ${y}`, 1.2, false) + VEIN(`M${x - 10} ${y + 6} Q${x - 4} ${y + 7 - j} ${x} ${y}`, 1.2, false) + NODE(x, y, 3.6, false);
      else if (i < right + none) s += VEIN(`M${x - 10} ${y - 6} Q${x - 4} ${y - 7 + j} ${x + 1} ${y - 3}`, 1.1, true) + VEIN(`M${x - 10} ${y + 6} Q${x - 4} ${y + 7 - j} ${x + 1} ${y + 3}`, 1.1, true);
      else s += `<circle cx="${x}" cy="${y}" r="4" fill="#d9679a" stroke="#a3245d"/>`;
      if (c === 9) s += `<text x="${x + 14}" y="${y + 3}" font-size="7.5" font-family="Martian, monospace" fill="#5a5168">${(r + 1) * 10}</text>`;
    }
    $('#unseen-svg').innerHTML = s;
  }

  pair() {
    // two workers, same 160 sets: first worker's answer on the left of each pair, second on the right.
    // A vein joins the pair only where both gave the same answer.
    // Each set of books is one column: the first worker's answer above, the second's below.
    // A vein joins the two only where they gave the same answer. Wrong answers are stained;
    // they all sit in the lower lane, under an answer that is not theirs.
    const T = this.d.two_workers; if (!T) return;
    const order = [['right', 'right'], ['no answer', 'no answer'], ['right', 'no answer'], ['no answer', 'right'], ['right', 'wrong'], ['no answer', 'wrong']];
    const say = { 'right|right': 'both right, joined', 'no answer|no answer': 'neither answered', 'right|no answer': 'only the first answered: right', 'no answer|right': 'only the second answered: right', 'right|wrong': 'first right, second wrong', 'no answer|wrong': 'first no answer, second wrong' };
    const groups = order.map(([a, b]) => { const g = T.both.find((x) => x[0] === a && x[1] === b); return { a, b, n: g ? g[2] : 0 }; }).filter((g) => g.n);
    const sum = (k, v) => T.both.filter((x) => x[k] === v).reduce((n, x) => n + x[2], 0);
    if (groups.reduce((n, g) => n + g.n, 0) !== 160 || T.both.length !== groups.length) console.warn('two_workers does not add up to 160');
    if (sum(0, 'wrong') !== T.first.wrong || sum(1, 'wrong') !== T.second.wrong || sum(1, 'right') !== T.second.right) console.warn('two_workers totals disagree');
    if (T.both.some((x) => x[0] === 'wrong' && x[1] === 'wrong')) console.warn('a wrong answer was confirmed: the picture and the words disagree');
    const PER = 20, LW = 46, VW = 380, cw = (VW - LW - 6) / PER, lane = 22, R = rng(7);
    const F = 'font-family="Martian, ui-monospace, monospace"';
    let s = DEFS, y = 4;
    const mark = (x, yy, what) => what === 'right' ? NODE(x.toFixed(1), yy, 4, false)
      : what === 'wrong' ? `<circle cx="${x.toFixed(1)}" cy="${yy}" r="4.4" fill="#d24a8a" stroke="#8f1d52" stroke-width="1.2"/>`
      : `<circle cx="${x.toFixed(1)}" cy="${yy}" r="2.9" fill="none" stroke="#8a8572" stroke-width="1.1" stroke-dasharray="2.2 1.6"/>`;
    for (const g of groups) {
      const wrong = g.b === 'wrong';
      s += `<text x="0" y="${y + 10}" font-size="10" ${F} font-weight="650" fill="${wrong ? '#8f1d52' : '#433a53'}">${g.n} · ${say[g.a + '|' + g.b]}</text>`;
      y += 20;
      for (let r = 0; r * PER < g.n; r++) {
        const top = y + 6, bot = top + lane;
        if (r === 0) s += `<text x="0" y="${top + 3.5}" font-size="9" ${F} fill="#5a5168">first</text><text x="0" y="${bot + 3.5}" font-size="9" ${F} fill="#5a5168">second</text>`;
        for (let c = 0; c < PER && r * PER + c < g.n; c++) {
          const x = LW + c * cw + cw / 2 + (c >= 10 ? 6 : 0), j = (R() - 0.5) * 2.4;
          if (g.a === g.b && g.a === 'right') s += VEIN(`M${x.toFixed(1)} ${top} Q${(x + j).toFixed(1)} ${top + lane / 2} ${x.toFixed(1)} ${bot}`, 2.2, false);
          s += mark(x, top, g.a) + mark(x, bot, g.b);
        }
        y += lane + 20;
      }
      y += 8;
    }
    const svg = $('#pair-svg'); svg.setAttribute('viewBox', `0 0 ${VW} ${y}`); svg.innerHTML = s;
  }
}
