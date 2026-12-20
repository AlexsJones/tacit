// shoot.mjs: screenshots of every section, plus checks (overflow, keyboard, reduced motion, contrast),
// and language.png from language.html. Software rendering only; one browser, always closed.
// usage: nice -n 15 node shoot.mjs [quick]
import { createRequire } from 'node:module';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { mkdirSync } from 'node:fs';

const here = dirname(fileURLToPath(import.meta.url));
const require = createRequire(join(here, '..', '..', 'live', 'check.mjs'));
const puppeteer = require('puppeteer-core');
const url = 'file://' + join(here, 'index.html');
const shots = join(here, 'shots');
mkdirSync(shots, { recursive: true });
const quick = process.argv.includes('quick');
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

const args = ['--disable-gpu', '--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--disable-webgl', '--disable-3d-apis', '--no-first-run', '--no-default-browser-check', '--hide-scrollbars'];
const browser = await puppeteer.launch({ protocolTimeout: 120000, executablePath: '/usr/bin/google-chrome', headless: 'new', args });
const problems = [];
try {
  const page = await browser.newPage();
  page.on('pageerror', (e) => problems.push('pageerror: ' + e.message));
  page.on('console', (m) => { if (m.type() === 'error') problems.push('console: ' + m.text()); });

  async function open(w, h, reduce = false) {
    await page.setViewport({ width: w, height: h });
    await page.emulateMediaFeatures([{ name: 'prefers-reduced-motion', value: reduce ? 'reduce' : 'no-preference' }]);
    await page.goto(url, { waitUntil: 'load' });
    await page.evaluate(() => document.fonts.ready);
  }
  async function overflow(tag) {
    const r = await page.evaluate(() => {
      const W = document.documentElement.clientWidth, out = [];
      if (document.documentElement.scrollWidth > W) out.push('page scrollWidth ' + document.documentElement.scrollWidth + ' > ' + W);
      document.querySelectorAll('body *').forEach((el) => {
        const r = el.getBoundingClientRect();
        if (r.width && (r.right > W + 0.5 || r.left < -0.5) && !el.closest('.vh,.skip') && getComputedStyle(el).position !== 'absolute') out.push(el.tagName + '.' + el.className + ' ' + Math.round(r.left) + '..' + Math.round(r.right));
      });
      document.querySelectorAll('pre').forEach((p) => { if (p.scrollWidth > p.clientWidth + 1) out.push('pre scrolls sideways'); });
      return out.slice(0, 8);
    });
    r.forEach((x) => problems.push(`${tag} overflow: ${x}`));
  }
  async function sections(tag) {
    await page.addStyleTag({ content: '.runhead{visibility:hidden}' });
    const ids = ['top', 's1', 's2', 's3', 's4', 's5', 's6', 's7'];
    for (const id of ids) {
      const el = await page.$('#' + id);
      await el.evaluate((e) => e.scrollIntoView());
      await sleep(id === 'top' ? 6500 : 300);
      if (id === 's3') {
        await page.evaluate(() => document.getElementById('fig3').scrollIntoView({ block: 'center' }));
        await page.waitForFunction(() => /Struck/.test(document.getElementById('f3status').textContent), { timeout: 90000 });
        await sleep(400);
        await (await page.$('#fig3')).screenshot({ path: join(shots, `${tag}-fig3-struck.png`) });
        await page.waitForFunction(() => /Carrying on/.test(document.getElementById('f3status').textContent), { timeout: 90000 });
        await (await page.$('#fig3')).screenshot({ path: join(shots, `${tag}-fig3-carry.png`) });
        await page.waitForFunction(() => /^Finished\. Struck/.test(document.getElementById('f3status').textContent), { timeout: 120000 });
        await (await page.$('#fig3')).screenshot({ path: join(shots, `${tag}-fig3-done.png`) });
      }
      await el.screenshot({ path: join(shots, `${tag}-${id}.png`) });
    }
    await (await page.$('footer')).screenshot({ path: join(shots, `${tag}-footer.png`) });
  }

  // ---- widths ----
  for (const [w, h] of quick ? [[1440, 900], [390, 844]] : [[1440, 900], [390, 844], [360, 780]]) {
    await open(w, h);
    await page.screenshot({ path: join(shots, `${w}-first-screen.png`) });
    await overflow(w);
    if (w !== 360) await sections(w);
    else { await page.evaluate(() => document.getElementById('s2').scrollIntoView()); await (await page.$('#s2')).screenshot({ path: join(shots, '360-s2.png') }); await overflow(360); }
  }

  // ---- reduced motion: finished, still figures ----
  for (const [w, h] of [[1440, 900], [390, 844]]) {
    await open(w, h, true);
    await page.addStyleTag({ content: '.runhead{visibility:hidden}' });
    await sleep(300);
    const st = await page.$eval('#f3status', (e) => e.textContent);
    if (!/all 15 lines/.test(st)) problems.push(`reduced ${w}: figure 3 not finished: ${st}`);
    const dash = await page.$eval('#f0p', (e) => e.style.strokeDasharray);
    await (await page.$('.fig0')).screenshot({ path: join(shots, `reduced-${w}-fig0.png`) });
    await page.evaluate(() => document.getElementById('fig3').scrollIntoView({ block: 'center' }));
    await sleep(200);
    await (await page.$('#fig3')).screenshot({ path: join(shots, `reduced-${w}-fig3.png`) });
    console.log(`reduced ${w}: fig0 dash ${dash.slice(0, 20)} | fig3: ${st}`);
  }

  // ---- keyboard ----
  await open(1440, 900);
  const seen = [];
  for (let i = 0; i < 16; i++) {
    await page.keyboard.press('Tab');
    seen.push(await page.evaluate(() => { const a = document.activeElement; const cs = getComputedStyle(a); return `${a.tagName}${a.id ? '#' + a.id : ''}:${(a.textContent || '').trim().slice(0, 18)}${cs.outlineStyle !== 'none' ? '' : ' [NO OUTLINE]'}`; }));
  }
  console.log('tab order:', seen.join(' | '));
  if (seen.some((s) => s.includes('NO OUTLINE') && !s.startsWith('BODY'))) problems.push('focus without outline');
  await page.evaluate(() => document.getElementById('fig3').scrollIntoView({ block: 'center' }));
  await page.waitForFunction(() =>  /Writing line 0[3-5]/.test(document.getElementById('f3status').textContent), { timeout: 90000 });
  await page.focus('#strike');
  await page.keyboard.press('Enter');
  const kst = await page.$eval('#f3status', (e) => e.textContent);
  console.log('keyboard strike:', kst);
  if (!/^Struck at line/.test(kst)) problems.push('keyboard strike failed: ' + kst);
  await page.waitForFunction(() => /^Finished\. (Struck|\d)/.test(document.getElementById('f3status').textContent), { timeout: 120000 });
  console.log('after keyboard strike:', await page.$eval('#f3status', (e) => e.textContent));
  // a second strike while carrying on
  await page.focus('#again'); await page.keyboard.press('Enter');
  await page.waitForFunction(() => /Writing line 08/.test(document.getElementById('f3status').textContent), { timeout: 90000 });
  await page.focus('#strike'); await page.keyboard.press('Enter');
  await page.waitForFunction(() => /Reading back/.test(document.getElementById('f3status').textContent), { timeout: 30000 });
  await sleep(300);
  await page.focus('#strike'); await page.keyboard.press('Enter');
  console.log('strike during carry-on:', await page.$eval('#f3status', (e) => e.textContent));
  await page.waitForFunction(() => /^Finished\. (Struck|\d)/.test(document.getElementById('f3status').textContent), { timeout: 120000 });
  console.log('after two strikes:', await page.$eval('#f3status', (e) => e.textContent));
  await (await page.$('#fig3')).screenshot({ path: join(shots, '1440-fig3-two-strikes.png') });

  // ---- contrast of every piece of text against the paper ----
  const worst = await page.evaluate(() => {
    const lum = (c) => { const m = c.match(/[\d.]+/g).map(Number); const f = (v) => { v /= 255; return v <= 0.03928 ? v / 12.92 : Math.pow((v + 0.055) / 1.055, 2.4); }; return { L: 0.2126 * f(m[0]) + 0.7152 * f(m[1]) + 0.0722 * f(m[2]), a: m[3] ?? 1 }; };
    const bg = lum(getComputedStyle(document.documentElement).backgroundColor).L;
    const out = [];
    const w = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
    while (w.nextNode()) {
      const t = w.currentNode; if (!t.textContent.trim()) continue;
      const el = t.parentElement; if (el.closest('.vh,.skip,[aria-disabled="true"]')) continue;
      let op = 1; for (let e = el; e; e = e.parentElement) op *= +getComputedStyle(e).opacity;
      const c = lum(getComputedStyle(el).color);
      const L = c.L; const ratio = (Math.max(L, bg) + 0.05) / (Math.min(L, bg) + 0.05);
      out.push({ r: +ratio.toFixed(2), op, s: t.textContent.trim().slice(0, 30), c: getComputedStyle(el).color });
    }
    out.sort((a, b) => a.r - b.r);
    return out.slice(0, 5);
  });
  console.log('lowest contrast text:', JSON.stringify(worst));
  if (worst[0].r < 4.5) problems.push('contrast below 4.5: ' + JSON.stringify(worst[0]));

  // ---- language sheet ----
  await page.setViewport({ width: 1600, height: 1000 });
  await page.emulateMediaFeatures([{ name: 'prefers-reduced-motion', value: 'no-preference' }]);
  await page.goto('file://' + join(here, 'language.html'), { waitUntil: 'load' });
  await page.evaluate(() => document.fonts.ready);
  await page.screenshot({ path: join(here, 'language.png'), fullPage: true });
} finally {
  await browser.close();
}
console.log(problems.length ? 'PROBLEMS:\n' + problems.join('\n') : 'no problems found');
