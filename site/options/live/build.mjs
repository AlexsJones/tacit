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

// the programs, exactly as in their source files
const program = readFileSync(join(here, 'sample.tac'), 'utf8').replace(/\s+$/, '');
const share = readFileSync(join(here, 'share.tac'), 'utf8').replace(/\s+$/, '');
const KW = /\b(context|agent|reach|within|grafts|coins|waypoint|requires|after|using|tool|Text|word|always|alone)\b/g;
const tacit = (t) => t.split(/("[^"]*")/).map((part, i) => {
  if (i % 2) return `<span class="s${/\?"$/.test(part) ? ' q' : ''}">${esc(part)}</span>`;
  return esc(part).replace(KW, '<span class="k">$1</span>');
}).join('');
// each line is its own block, indented by its leading spaces, so a long line wraps under itself on a
// phone instead of scrolling sideways. The spaces stay in the text, so copying keeps the layout.
// A rule a word promises (always ..., and the lines that continue it) is set firm. Python inside
// """ ... """ is shown plain: it is the word's body, not Tacit.
const highlight = (code) => {
  let py = false, rule = false;
  return code.split('\n').map((line) => {
    const ind = line.match(/^ */)[0].length;
    let body, cls = '';
    if (py) {
      const k = line.indexOf('"""');
      if (k < 0) { body = esc(line); cls = ' py'; }
      else { py = false; body = `<span class="s">${esc(line.slice(0, k + 3))}</span>${tacit(line.slice(k + 3))}`; }
    } else if (line.trim().startsWith('//')) body = `<span class="c">${esc(line)}</span>`;
    else {
      const k = line.indexOf('"""');
      if (k >= 0) { py = true; body = tacit(line.slice(0, k)) + `<span class="s">"""</span>` + esc(line.slice(k + 3)); }
      else body = tacit(line);
      const t = line.trim();
      rule = /^always\b/.test(t) || (rule && /^"/.test(t));
      if (rule) cls = ' rule';
    }
    if (py) rule = false;
    return `<span class="ln${cls}" style="--i:${ind}">${body}\n</span>`;
  }).join('');
};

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
  .replace('<!--SHARE-->', () => highlight(share))
  .replace('//JS', () => 'window.__STILLS=' + stills + ';\n(()=>{"use strict";\n' + js.replace(/<\/script/gi, '<\\/script') + '\n})();');
if (/<!--[A-Z]+-->|\/\*FONTS\*\/|\/\*CSS\*\//.test(html)) throw new Error('unfilled placeholder');
if (/(src|href)=["']https?:/i.test(html) || /url\(\s*['"]?https?:/i.test(html)) throw new Error('outside request found');
writeFileSync(join(here, 'index.html'), html);
console.log(`index.html: ${(html.length / 1024).toFixed(0)} KB`);
