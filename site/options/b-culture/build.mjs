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

// the twelve principles, from the site source, without their symbols
const tpl = readFileSync(join(site, 'src', 'template.html'), 'utf8');
const block = tpl.split('Twelve load-bearing principles</h2>')[1].split('</ol>')[0];
const laws = [...block.matchAll(/<li>\{\{g:\w+\}\}<div><h3>(.*?)<\/h3><p>(.*?)<\/p><p class="without">(.*?)<\/p><p class="today">(.*?)<\/p><\/div><\/li>/g)];
if (laws.length !== 12) throw new Error('expected 12 principles, found ' + laws.length);
const statusClass = (t) => /^Holds in the prototype$|^Holds, even/.test(t) ? 'holds' : /^Measured/.test(t) ? 'meas' : 'mixed';
const principles = laws.map((m, i) => `    <li><span class="no" aria-hidden="true">${String(i + 1).padStart(2, '0')}</span><h3>${m[1]}</h3><p>${m[2]}</p><p class="without">${m[3]}</p><p class="today ${statusClass(m[4])}">${m[4]}</p></li>`).join('\n');

const js = ['sim.js', 'cpu.js', 'main.js'].map((f) => readFileSync(src(f), 'utf8')).join('\n;\n');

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
