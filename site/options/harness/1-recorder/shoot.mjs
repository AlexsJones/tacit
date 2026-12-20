// shoot.mjs: nice -n 15 node shoot.mjs [all|lang|check]
// Software-rendered headless Chrome (the graphics card is busy). One browser, always closed.
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';
import { mkdirSync } from 'node:fs';
const here = dirname(fileURLToPath(import.meta.url));
const require = createRequire(join(here, '../../live/package.json'));
const puppeteer = require('puppeteer-core');
const mode = process.argv[2] || 'all';
const url = 'file://' + join(here, 'index.html');
const out = join(here, 'shots'); mkdirSync(out, { recursive: true });
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const args = ['--disable-gpu', '--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--disable-webgl', '--disable-3d-apis', '--no-first-run', '--no-default-browser-check', '--hide-scrollbars'];
const browser = await puppeteer.launch({ executablePath: '/usr/bin/google-chrome', headless: 'new', args, protocolTimeout: 90000 });
const errors = [];
try {
  if (mode === 'lang' || mode === 'all') {
    const p = await browser.newPage();
    await p.setViewport({ width: 1600, height: 1000, deviceScaleFactor: 1 });
    await p.goto('file://' + join(here, 'language.html'), { waitUntil: 'load' }); await sleep(400);
    const h = await p.evaluate(() => document.querySelector('.sheet').offsetHeight);
    await p.setViewport({ width: 1600, height: Math.max(1000, h), deviceScaleFactor: 1 });
    await p.screenshot({ path: join(here, 'language.png') });
    console.log('language.png height', h);
    await p.close();
  }
  if (mode === 'all' || mode === 'shots') {
    for (const [vw, vh, tag] of [[1440, 900, 'desk'], [390, 844, 'phone']]) {
      const p = await browser.newPage();
      p.on('pageerror', (e) => errors.push(`${tag}: ${e.message}`));
      p.on('console', (m) => { if (m.type() === 'error') errors.push(`${tag} console: ${m.text()}`); });
      await p.setViewport({ width: vw, height: vh, deviceScaleFactor: 1, isMobile: vw < 900, hasTouch: vw < 900 });
      await p.goto(url, { waitUntil: 'load' }); await sleep(600);
      // opening: mid-run, then after the hero has finished
      await sleep(3200); await p.screenshot({ path: join(out, `${tag}-0-opening-mid.png`) });
      await sleep(9500); await p.screenshot({ path: join(out, `${tag}-0-opening.png`) });
      const ids = ['s1', 's2', 's3', 's4', 's5', 's6', 's7'];
      for (const id of ids) {
        await p.evaluate((id) => { const r = document.getElementById(id).getBoundingClientRect(); scrollTo(0, scrollY + r.top - 10); }, id);
        await sleep(350);
        await p.screenshot({ path: join(out, `${tag}-${id}.png`) });
        if (id === 's3') {
          // the figure: start, kill, carry on, finish
          await p.evaluate(() => { const f = document.getElementById('demo-fig').getBoundingClientRect(); scrollTo(0, scrollY + f.top - 20); });
          await sleep(300);
          await p.click('#demo-btn'); await sleep(3900);
          await p.screenshot({ path: join(out, `${tag}-s3-fig-writing.png`) });
          await p.click('#demo-btn'); await sleep(500);
          await p.screenshot({ path: join(out, `${tag}-s3-fig-killed.png`) });
          await p.click('#demo-btn'); await sleep(350);
          await p.screenshot({ path: join(out, `${tag}-s3-fig-replaying.png`) });
          await sleep(9000);
          await p.screenshot({ path: join(out, `${tag}-s3-fig-done.png`) });
        }
      }
      const foot = await p.evaluate(() => { scrollTo(0, document.body.scrollHeight); return document.documentElement.scrollWidth - innerWidth; });
      await sleep(300); await p.screenshot({ path: join(out, `${tag}-z-end.png`) });
      if (foot > 0) errors.push(`${tag}: sideways overflow ${foot}px`);
      await p.close();
    }
  }
  if (mode === 'check') {
    // widths, reduced motion, keyboard, contrast
    for (const w of [360, 390, 768, 1024, 1440]) {
      const p = await browser.newPage();
      p.on('pageerror', (e) => errors.push(`${w}: ${e.message}`));
      await p.setViewport({ width: w, height: 800, deviceScaleFactor: 1, isMobile: w < 900 });
      await p.goto(url, { waitUntil: 'load' }); await sleep(500);
      const r = await p.evaluate(() => {
        const over = document.documentElement.scrollWidth - innerWidth;
        // anything sticking out past the screen edge
        const wide = [...document.querySelectorAll('main *')].filter((e) => { const b = e.getBoundingClientRect(); return b.width && (b.right > innerWidth + 0.5 || b.left < -0.5) && !e.closest('.splice'); }).slice(0, 5).map((e) => e.className || e.tagName);
        return { over, wide };
      });
      console.log(`width ${w}: sideways ${r.over}px`, r.wide.length ? 'outside: ' + r.wide.join(', ') : '');
      await p.close();
    }
    // reduced motion
    {
      const p = await browser.newPage();
      p.on('pageerror', (e) => errors.push(`rm: ${e.message}`));
      await p.emulateMediaFeatures([{ name: 'prefers-reduced-motion', value: 'reduce' }]);
      for (const [vw, vh, tag] of [[1440, 900, 'desk'], [390, 844, 'phone']]) {
        await p.setViewport({ width: vw, height: vh, deviceScaleFactor: 1, isMobile: vw < 900 });
        await p.goto(url, { waitUntil: 'load' }); await sleep(500);
        await p.screenshot({ path: join(out, `${tag}-rm-opening.png`) });
        await p.evaluate(() => { const f = document.getElementById('demo-fig').getBoundingClientRect(); scrollTo(0, scrollY + f.top - 20); });
        await sleep(300);
        await p.screenshot({ path: join(out, `${tag}-rm-s3.png`) });
        const st = await p.evaluate(() => ({ hero: __tacit.hero.phase, demo: __tacit.demo.phase, status: document.getElementById('demo-status').textContent, nib: getComputedStyle(document.getElementById('nib')).display }));
        console.log('reduced motion', tag, JSON.stringify(st));
      }
      await p.select('#demo-kill', '3'); await sleep(200);
      console.log('reduced, kill at 3:', await p.evaluate(() => document.getElementById('demo-status').textContent));
      await p.close();
    }
    // keyboard: tab through, press the figure's button with Enter/Space
    {
      const p = await browser.newPage();
      await p.setViewport({ width: 1440, height: 900 });
      await p.goto(url, { waitUntil: 'load' }); await sleep(400);
      const seen = [];
      for (let i = 0; i < 6; i++) { await p.keyboard.press('Tab'); seen.push(await p.evaluate(() => { const a = document.activeElement; return a.id || a.className || a.tagName; })); }
      console.log('tab order:', seen.join(' → '));
      await p.focus('#demo-btn');
      await p.keyboard.press('Enter'); await sleep(2500);
      const a = await p.evaluate(() => __tacit.demo.phase);
      await p.keyboard.press('Space'); await sleep(200);
      const b = await p.evaluate(() => __tacit.demo.phase);
      await p.keyboard.press('Enter'); await sleep(9000);
      const c = await p.evaluate(() => [__tacit.demo.phase, document.getElementById('demo-status').textContent, document.activeElement.id]);
      console.log('keyboard:', a, '→', b, '→', c.join(' | '));
      await p.goto('file://' + join(here, 'index.html'), { waitUntil: 'load' });
      await p.keyboard.press('Tab');
      const skip = await p.evaluate(() => { const r = document.activeElement.getBoundingClientRect(); return [document.activeElement.className, r.top]; });
      console.log('skip link visible on focus:', skip);
      await p.close();
    }
    // contrast of every text run against the paper (nothing sits on a box but the buttons)
    {
      const p = await browser.newPage();
      await p.setViewport({ width: 1440, height: 900 });
      await p.goto(url, { waitUntil: 'load' }); await sleep(400);
      const res = await p.evaluate(() => {
        const lum = (c) => { const m = c.match(/[\d.]+/g).map(Number); const f = (v) => { v /= 255; return v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4; }; return [0.2126 * f(m[0]) + 0.7152 * f(m[1]) + 0.0722 * f(m[2]), m[3] ?? 1]; };
        const paper = 'rgb(229, 236, 227)';
        const bgOf = (e) => { for (let x = e; x; x = x.parentElement) { const b = getComputedStyle(x).backgroundColor; if (b && !b.startsWith('rgba(0, 0, 0, 0)') && b !== 'transparent') return b; } return paper; };
        const ratio = (a, b) => { const [l1] = lum(a), [l2] = lum(b); return (Math.max(l1, l2) + 0.05) / (Math.min(l1, l2) + 0.05); };
        const out = {}; let min = 99, where = '';
        const tw = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
        for (let t; (t = tw.nextNode());) {
          if (!t.textContent.trim()) continue; const e = t.parentElement; if (e.closest('script,style')) continue;
          const isSvg = e instanceof SVGElement; const cs = getComputedStyle(e);
          const col = isSvg ? cs.fill : cs.color; if (!col.startsWith('rgb')) continue;
          const r = ratio(col, bgOf(e)); const key = col + ' on ' + bgOf(e);
          out[key] = Math.round(r * 100) / 100; if (r < min) { min = r; where = t.textContent.trim().slice(0, 30); }
        }
        // the grid lines darken the paper a little: the worst case is a major line
        return { pairs: out, min: Math.round(min * 100) / 100, where, gridWorst: Math.round(ratio('rgb(59, 75, 66)', 'rgb(205, 217, 205)') * 100) / 100 };
      });
      console.log('contrast:', JSON.stringify(res, null, 1));
      await p.close();
    }
  }
} finally { await browser.close(); }
if (errors.length) console.log('ERRORS\n' + errors.join('\n')); else console.log('no page errors');
