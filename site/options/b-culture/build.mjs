// Builds index.html: one self-contained file, fonts, styles and script inlined. No outside requests.
// Usage: npm install && node build.mjs
import { readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

const here = dirname(fileURLToPath(import.meta.url));
const src = (p) => join(here, 'src', p);
const site = join(here, '..', '..');
const esc = (s) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');

// fonts
const font = (fam, file, weight, style = 'normal', extra = '') => {
  const b64 = readFileSync(join(here, 'node_modules', '@fontsource-variable', file)).toString('base64');
  return `@font-face{font-family:${fam};src:url(data:font/woff2;base64,${b64}) format('woff2');font-weight:${weight};font-style:${style};font-display:swap${extra}}`;
};
const fonts = [
  font('Piazzolla', 'piazzolla/files/piazzolla-latin-standard-normal.woff2', '100 900'),
  font('Piazzolla', 'piazzolla/files/piazzolla-latin-standard-italic.woff2', '100 900', 'italic'),
  font('Martian', 'martian-mono/files/martian-mono-latin-standard-normal.woff2', '100 800', 'normal', ';font-stretch:75% 112.5%'),
].join('\n');

// the program, exactly as in the site source
const program = readFileSync(join(site, 'src', 'decree.tacit'), 'utf8').replace(/\s+$/, '');
const highlight = (code) => code.split('\n').map((line) => {
  if (line.trim().startsWith('//')) return `<span class="c">${esc(line)}</span>`;
  return line.split(/("[^"]*")/).map((part, i) => {
    if (i % 2) return `<span class="s">${esc(part)}</span>`;
    return esc(part).replace(/\b(context|agent|reach|within|waypoint|requires|after|using|else|tool|Text)\b/g, '<span class="k">$1</span>');
  }).join('');
}).join('\n');

// the ten principles, from ../PRINCIPLES.md
const md = readFileSync(join(here, '..', 'PRINCIPLES.md'), 'utf8');
const inline = (t) => esc(t).replace(/\*\*(.+?)\*\*/g, '<b>$1</b>').replace(/`([^`]+)`/g, '<code>$1</code>');
const groups = md.split(/^## /m).slice(1).map((g) => {
  const [title, ...rest] = g.split('\n');
  const items = rest.filter((l) => /^\d+\. /.test(l)).map((l) => {
    const m = l.match(/^(\d+)\. \*\*(.+?)\*\* (.+?) \*(Without it, .+?)\* (.+)$/);
    if (!m) throw new Error('principle did not parse: ' + l);
    return { n: m[1], title: m[2], text: m[3], without: m[4], status: m[5] };
  });
  // BRIEF-3: agreement no longer decides anything, so the principle that rests on it is left out
  return { title: title.trim(), items: items.filter((it) => !/^Agreement counts/.test(it.title)) };
});
{ let k = 0; for (const g of groups) for (const it of g.items) it.n = String(++k); }
const lawCount = groups.reduce((n, g) => n + g.items.length, 0);
if (lawCount !== 9) throw new Error('expected 9 principles, found ' + lawCount);
const statusClass = (t) => /^Holds in the prototype$/.test(t) ? 'holds' : /^Holds/.test(t) ? 'holds part' : /^Measured/.test(t) ? 'meas' : 'new';
const principles = groups.map((g) => `  <div class="law-group"><h3 class="group">${inline(g.title)}</h3>\n  <ol class="laws" start="${g.items[0].n}">\n` + g.items.map((it) =>
  `    <li><details open><summary><span class="no" aria-hidden="true">${it.n.padStart(2, '0')}</span><span class="lt">${inline(it.title)}</span><span class="today ${statusClass(it.status)}">${inline(it.status)}</span></summary><p>${inline(it.text)}</p><p class="without">${inline(it.without)}</p></details></li>`).join('\n') + '\n  </ol></div>').join('\n');

const specimen = readFileSync(src('specimen.json'), 'utf8');
JSON.parse(specimen);

const js = ['sim.js', 'path.js', 'cpu.js', 'story.js', 'main.js'].map((f) => readFileSync(src(f), 'utf8')).join('\n;\n');

let html = readFileSync(src('template.html'), 'utf8');
html = html
  .replace('/*FONTS*/', () => fonts)
  .replace('/*CSS*/', () => readFileSync(src('style.css'), 'utf8'))
  .replace('<!--PROGRAM-->', () => highlight(program))
  .replace('<!--PRINCIPLES-->', () => principles)
  .replace('//JS', () => '(()=>{"use strict";\n' + js.replace(/<\/script/gi, '<\\/script') + '\n})();');
if (/<!--[A-Z]+-->|\/\*FONTS\*\/|\/\*CSS\*\//.test(html)) throw new Error('unfilled placeholder');
if (/(src|href)=["']https?:/i.test(html) || /url\(\s*['"]?https?:/i.test(html)) throw new Error('outside request found');
writeFileSync(join(here, 'index.html'), html);
console.log(`index.html: ${(html.length / 1024).toFixed(0)} KB`);
