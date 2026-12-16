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
const program = readFileSync(join(here, 'sample.tac'), 'utf8').replace(/\s+$/, '');
const highlight = (code) => code.split('\n').map((line) => {
  if (line.trim().startsWith('//')) return `<span class="c">${esc(line)}</span>`;
  return line.split(/("[^"]*")/).map((part, i) => {
    if (i % 2) return `<span class="s">${esc(part)}</span>`;
    return esc(part).replace(/\b(context|agent|reach|within|grafts|coins|waypoint|requires|after|using|tool|Text)\b/g, '<span class="k">$1</span>');
  }).join('');
}).join('\n');

const js = ['sim.js', 'path.js', 'cpu.js', 'story.js', 'scenes.js', 'main.js'].map((f) => readFileSync(src(f), 'utf8')).join('\n;\n');

// stills of the figures, made beforehand (scratch stills.mjs), shown with no WebGL or with reduced motion
const stillsFile = join(here, 'stills.json');
let stills = '{}';
try { stills = readFileSync(stillsFile, 'utf8'); } catch { console.warn('no stills.json: figures have no still'); }

let html = readFileSync(src('template.html'), 'utf8');
html = html
  .replace('/*FONTS*/', () => fonts)
  .replace('/*CSS*/', () => readFileSync(src('style.css'), 'utf8'))
  .replace('<!--PROGRAM-->', () => highlight(program))
  .replace('//JS', () => 'window.__STILLS=' + stills + ';\n(()=>{"use strict";\n' + js.replace(/<\/script/gi, '<\\/script') + '\n})();');
if (/<!--[A-Z]+-->|\/\*FONTS\*\/|\/\*CSS\*\//.test(html)) throw new Error('unfilled placeholder');
if (/(src|href)=["']https?:/i.test(html) || /url\(\s*['"]?https?:/i.test(html)) throw new Error('outside request found');
writeFileSync(join(here, 'index.html'), html);
console.log(`index.html: ${(html.length / 1024).toFixed(0)} KB`);
