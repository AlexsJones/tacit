// check.mjs: does every label stay readable, at every width and every moment of every scene?
// usage: nice -n 15 node check.mjs [width ...]     (default: 360 390 768 1024 1280 1440)
// Opens index.html in software-rendered headless Chrome (WebGL off: the page culture is not
// what is checked, and it spares the graphics card). For each width it steps scene 1 through
// all five acts and scene 3 through its whole growth, sampling every half second, and checks
// the boxes of all labels (HTML, SVG text and the word buttons drawn over canvases):
//   off-screen   a label leaves the screen
//   margin       a label crosses the page's text margin (16px minimum on phones)
//   label        two labels overlap
//   text         a label overlaps body text or a list bullet
//   strand       a label sits on a strand drawn in the scene's canvas
// Prints one line per distinct problem and exits 1 if there are any.
import puppeteer from 'puppeteer-core';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

const here = dirname(fileURLToPath(import.meta.url));
const url = 'file://' + join(here, 'index.html');
const widths = process.argv.slice(2).map(Number).filter(Boolean);
const SIZES = { 360: [360, 780], 390: [390, 844], 768: [768, 1024], 1024: [1024, 768], 1280: [1280, 800], 1440: [1440, 900] };
const list = widths.length ? widths : [360, 390, 768, 1024, 1280, 1440];

// runs inside the page
const PROBE = () => {
  const vis = (el) => { if (!el.isConnected) return false; for (let e = el; e && e.nodeType === 1; e = e.parentElement) { const cs = getComputedStyle(e); if (cs.display === 'none' || cs.visibility === 'hidden' || +cs.opacity < 0.05) return false; } const r = el.getBoundingClientRect(); return r.width > 0 && r.height > 0; };
  // the tight box of an element's text: the union of its line boxes
  const tight = (el) => {
    const rg = document.createRange(); rg.selectNodeContents(el);
    const rs = Array.from(rg.getClientRects()).filter((r) => r.width > 0.5 && r.height > 0.5);
    rs.push(...Array.from(el.querySelectorAll('.badge')).map((b) => b.getBoundingClientRect()));
    if (!rs.length) return null;
    return rs.reduce((a, r) => ({ left: Math.min(a.left, r.left), top: Math.min(a.top, r.top), right: Math.max(a.right, r.right), bottom: Math.max(a.bottom, r.bottom) }), { left: 1e9, top: 1e9, right: -1e9, bottom: -1e9 });
  };
  const hit = (a, b, pad = 0) => Math.min(a.right, b.right) - Math.max(a.left, b.left) > pad && Math.min(a.bottom, b.bottom) - Math.max(a.top, b.top) > pad;
  const name = (el) => (el.textContent || '').trim().replace(/\s+/g, ' ').slice(0, 40) || el.className;
  window.__probe = (scope, canvasSel) => {
    const W = innerWidth, H = innerHeight, out = [];
    const phone = W < 700;
    const head = document.querySelector('.scene-head h2, .opening h1').getBoundingClientRect();
    const M = phone ? 16 : Math.max(16, Math.round(head.left) - 2);
    const root = document.querySelector(scope);
    const labs = [];
    root.querySelectorAll('.lab, svg text, .lang-btns button').forEach((el) => {
      if (!vis(el) || el.classList.contains('hide')) return;
      const r = el.tagName === 'text' ? el.getBoundingClientRect() : tight(el);
      if (!r || r.bottom < 0 || r.top > H) return; // only what is on screen now
      labs.push({ el, r, n: name(el) });
    });
    // body text and bullets on screen, outside figures
    const texts = [];
    const tw = document.createTreeWalker(document.querySelector('main') || document.body, NodeFilter.SHOW_TEXT);
    for (let t; (t = tw.nextNode());) {
      if (!t.textContent.trim()) continue;
      const p = t.parentElement;
      if (p.closest('.lab, svg, figure, .lang-btns, .dish, .readout, .spore, button, .skip, .word-pin') || !vis(p)) continue;
      const rg = document.createRange(); rg.selectNodeContents(t);
      for (const r of rg.getClientRects()) {
        if (r.bottom < 0 || r.top > H || r.width < 1) continue;
        // text that something opaque covers (the pinned picture on a phone) cannot clash with a label
        const cx = Math.min(W - 1, Math.max(0, r.left + r.width / 2)), cy = Math.min(H - 1, Math.max(0, r.top + r.height / 2));
        const top = document.elementFromPoint(cx, cy);
        if (top && !p.contains(top) && !top.contains(p) && top.closest('.word-pin')) continue;
        texts.push({ r, n: t.textContent.trim().slice(0, 30) });
      }
    }
    document.querySelectorAll('.steps li, .word-steps li, .laws li').forEach((li) => {
      if (!vis(li)) return; const L = li.getBoundingClientRect(), f = tight(li); if (!f) return;
      // the bullet (a ::before mark) sits in the gutter left of the first line, inside or outside the li's box
      const b = getComputedStyle(li, '::before'), hasMark = b.content && b.content !== 'none' && b.content !== 'normal';
      if (hasMark || f.left - L.left > 4) texts.push({ r: { left: Math.min(L.left, f.left - 32), right: f.left, top: f.top, bottom: Math.min(f.bottom, f.top + 30) }, n: 'bullet of ' + name(li).slice(0, 20) });
    });
    let cv = null, ctx = null, k = 1, cr = null;
    if (canvasSel) { cv = document.querySelector(canvasSel); if (cv && vis(cv)) { ctx = cv.getContext('2d'); cr = cv.getBoundingClientRect(); k = cv.width / cr.width; } }
    labs.forEach((a, i) => {
      const r = a.r;
      if (r.left < -0.5 || r.right > W + 0.5) out.push(['off-screen', a.n, `${Math.round(r.left)}..${Math.round(r.right)} of ${W}`]);
      else if (r.left < M - 0.5 || r.right > W - M + 0.5) out.push(['margin', a.n, `${Math.round(r.left)}..${Math.round(r.right)}, margin ${M}`]);
      for (let j = i + 1; j < labs.length; j++) if (hit(r, labs[j].r, 1)) out.push(['label', a.n, 'overlaps ' + labs[j].n]);
      for (const t of texts) if (hit(r, t.r, 1)) { out.push(['text', a.n, 'overlaps "' + t.n + '"']); break; }
      if (ctx && a.el.closest(scope) && hit(r, cr)) {
        const x0 = Math.max(0, Math.floor((r.left - cr.left + 1) * k)), y0 = Math.max(0, Math.floor((r.top - cr.top + 1) * k));
        const x1 = Math.min(cv.width, Math.ceil((r.right - cr.left - 1) * k)), y1 = Math.min(cv.height, Math.ceil((r.bottom - cr.top - 1) * k));
        if (x1 - x0 > 2 && y1 - y0 > 2) {
          const d = ctx.getImageData(x0, y0, x1 - x0, y1 - y0).data; let n = 0;
          for (let p = 3; p < d.length; p += 4) if (d[p] > 150) n++;
          const f = n / (d.length / 4);
          if (f > 0.03) out.push(['strand', a.n, `${Math.round(f * 100)}% of its box is strand`]);
        }
      }
    });
    return out;
  };
};

const args = ['--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--disable-webgl', '--disable-3d-apis', '--no-first-run', '--no-default-browser-check', '--hide-scrollbars'];
const browser = await puppeteer.launch({ protocolTimeout: 60000, executablePath: '/usr/bin/google-chrome', headless: 'new', args });
const found = new Map();
const note = (w, where, list) => { for (const [kind, n, why] of list) { const key = `${w}|${where}|${kind}|${n}|${why.replace(/\(t=[\d.]+\)/, '').replace(/-?\d+(\.\d+)?/g, '#')}`; if (!found.has(key)) found.set(key, `${String(w).padStart(4)}  ${where.padEnd(18)} ${kind.padEnd(10)} ${n}: ${why}`); } };
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
try {
  for (const w of list) {
    const [vw, vh] = SIZES[w] || [w, 900];
    const page = await browser.newPage();
    page.on('pageerror', (e) => note(w, 'page', [['error', 'script', e.message.slice(0, 120)]]));
    await page.setViewport({ width: vw, height: vh, deviceScaleFactor: 1, isMobile: vw < 900, hasTouch: vw < 900 });
    await page.evaluateOnNewDocument(PROBE);
    await page.goto(url, { waitUntil: 'load' });
    // the checker sets moments directly, so fades must not hide a label it is measuring
    await page.addStyleTag({ content: '*,*::before,*::after{transition:none!important;animation:none!important}' });
    await sleep(500);
    note(w, 'opening', await page.evaluate(() => __probe('body', null)));
    if (await page.evaluate(() => document.documentElement.scrollWidth > innerWidth)) note(w, 'page', [['off-screen', 'page', 'sideways scroll']]);
    // scene 1: bring each step to its reading line, then walk its whole timeline
    for (let k = 0; k < 5; k++) {
      await page.evaluate((k) => { const li = document.querySelectorAll('#word-steps li')[k]; const r = li.getBoundingClientRect(); scrollTo(0, scrollY + r.top + r.height / 2 - innerHeight * 0.55); }, k);
      await sleep(350);
      const res = await page.evaluate((k) => {
        const wd = __scenes.word; if (wd.act !== k) wd.setAct(k);
        const all = []; const end = wd.end + 2;
        for (let t = 0; t <= end; t += 0.5) { wd.t = t; wd.dirty = true; wd.frame(0, 0); all.push(...__probe('.word-stage', '#word-canvas').map((x) => [x[0], x[1], x[2] + ` (t=${t})`])); }
        return all;
      }, k);
      note(w, `word step ${k + 1}`, res);
    }
    // scene 2: the grown language and the two workers, at rest
    for (const sel of ['#grew', '.lang', '#pair-svg']) {
      const ok = await page.evaluate((s) => { const el = document.querySelector(s); if (!el) return false; const r = el.getBoundingClientRect(); scrollTo(0, scrollY + r.top - 60); return true; }, sel);
      if (!ok) continue;
      await sleep(400);
      note(w, 'grew ' + sel, await page.evaluate(() => __probe('#grew', '.lang-cv')));
    }
    // scene 3: the whole growth of the dish
    await page.evaluate(() => { const r = document.querySelector('#dish').getBoundingClientRect(); scrollTo(0, scrollY + r.top - Math.max(20, (innerHeight - r.height) / 2)); });
    await sleep(400);
    const dres = await page.evaluate(() => {
      const d = __scenes.dish; d.start(); const all = [];
      for (let t = 0; t <= d.end + 1; t += 0.5) { d.t = t; d.shown = ''; d.labelsFor(); d.say(); d.draw(0); all.push(...__probe('#swarm', '#dish-canvas').map((x) => [x[0], x[1], x[2] + ` (t=${t})`])); }
      d.finish(); return all;
    });
    note(w, 'dish', dres);
    await page.close();
  }
} finally { await browser.close(); }
// collapse repeats of one problem over time into its first sighting
const keep = [...found.values()];
console.log(keep.length ? keep.join('\n') : 'all labels clear');
console.log(`\n${keep.length} problem(s) at widths ${list.join(', ')}`);
process.exit(keep.length ? 1 : 0);
