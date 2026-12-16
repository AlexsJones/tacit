// Builds index.html: one self-contained file with three.js, fonts, styles and art inlined.
// Usage: npm install && node build.mjs
import { readFileSync, writeFileSync, existsSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';
import { build } from 'esbuild';
import { GLYPHS, DECREE, glyphSVG } from './src/glyphs.js';

const here = dirname(fileURLToPath(import.meta.url));
const src = (p) => join(here, 'src', p);
const esc = (s) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');

// 1. the program on the stone is checked by the real compiler
const program = DECREE.flatMap((c) => c.tacit).join('\n') + '\n';
writeFileSync(src('decree.tacit'), program);
const tacit = join(here, '..', 'target', 'release', 'tacit');
if (existsSync(tacit)) {
  const out = execFileSync(tacit, ['check', src('decree.tacit')]).toString().trim();
  console.log('tacit check:', out);
} else console.warn('tacit binary not found; program not checked');

// 2. fonts, inlined
const font = (fam, file, weight) => {
  const b64 = readFileSync(join(here, 'node_modules', file)).toString('base64');
  return `@font-face{font-family:${fam};src:url(data:font/woff2;base64,${b64}) format('woff2');font-weight:${weight};font-style:normal;font-display:swap}`;
};
const fonts = [
  font('Fraunces', '@fontsource-variable/fraunces/files/fraunces-latin-wght-normal.woff2', '100 900'),
  font('Inter', '@fontsource-variable/inter/files/inter-latin-wght-normal.woff2', '100 900'),
  font('JBMono', '@fontsource/jetbrains-mono/files/jetbrains-mono-latin-400-normal.woff2', '400'),
  font('JBMono', '@fontsource/jetbrains-mono/files/jetbrains-mono-latin-500-normal.woff2', '500'),
].join('\n');

// 3. syntax colouring for the program
function highlight(code) {
  return code.split('\n').map((line) => {
    if (line.trim().startsWith('//')) return `<span class="c">${esc(line)}</span>`;
    return line.split(/("[^"]*")/).map((part, i) => {
      if (i % 2) return `<span class="s">${esc(part)}</span>`;
      return esc(part).replace(/\b(context|agent|reach|within|waypoint|requires|after|using|else|tool|Text)\b/g, '<span class="k">$1</span>');
    }).join('');
  }).join('\n');
}

// 4. transcription and key
const transcription = DECREE.map((c) => {
  const names = c.glyphs.map((g) => GLYPHS[g].name.toLowerCase()).join(', ');
  return `<li><div class="glyphs" role="img" aria-label="Glyphs: ${esc(names)}">${c.glyphs.map((g) => glyphSVG(g)).join('')}</div>` +
    `<pre aria-label="Tacit">${esc(c.tacit.join('\n'))}</pre><p class="en">${esc(c.english)}</p></li>`;
}).join('\n');

const keyIds = [...new Set([...DECREE.flatMap((c) => c.glyphs), 'tool', 'kernel', 'evolution', 'swarm', 'delta'])];
const key = keyIds.map((id) => `<div>${glyphSVG(id)}<dt>${esc(GLYPHS[id].name)}</dt><dd>${esc(GLYPHS[id].says)}</dd></div>`).join('\n');

// 5. the swarm figure: one language, eight workers, one arrival, one delta
function placed(id, x, y, s, cls = '') {
  return `<g transform="translate(${x} ${y}) scale(${s / 12})"${cls ? ` class="${cls}"` : ''}>${glyphSVG(id).replace(/^<svg[^>]*>|<\/svg>$/g, '')}</g>`;
}
const BASE = ['waypoint', 'check', 'model'];
const MUT = [['tool'], ['record', 'after'], ['breaker'], ['restsOn'], ['shape', 'tool'], ['settle', 'stricter'], ['after'], ['record']];
const WIN = 5;
function tablet(x, y, w, h, ids, s, muts = []) {
  let out = `<rect x="${x}" y="${y}" width="${w}" height="${h}" rx="3" class="tab"/>`;
  let gx = x + 8;
  for (const id of ids) { out += placed(id, gx, y + (h - s) / 2, s); gx += s + 6; }
  for (const id of muts) { out += placed(id, gx, y + (h - s) / 2, s, 'mut'); gx += s + 6; }
  return out;
}
function evo(vertical) {
  const st = `<style>.evo{stroke-linecap:round;stroke-linejoin:round}.evo .tab{fill:#232528;stroke:rgba(236,223,198,.35);stroke-width:1}.evo g{stroke:#e6cc98;fill:#e6cc98;stroke-width:1.1}.evo g path[fill=none]{fill:none}.evo .mut{stroke:#58d3c3;fill:#58d3c3}.evo .way{fill:none;stroke:rgba(230,204,152,.35);stroke-width:1.4}.evo .won{fill:none;stroke:#58d3c3;stroke-width:2.2}.evo .dim{opacity:.55}</style>`;
  let s = '';
  if (!vertical) {
    const W = 1000, H = 330;
    s += tablet(10, 135, 136, 52, BASE, 34);
    MUT.forEach((m, k) => {
      const y = 8 + k * 40, win = k === WIN;
      s += `<path class="${win ? 'won' : 'way'}" d="M146 161C280 161 290 ${y + 15} 420 ${y + 15}"/>`;
      s += `<g class="${win ? '' : 'dim'}">${tablet(420, y, 168, 30, BASE, 20, m)}</g>`;
    });
    const wy = 8 + WIN * 40 + 15;
    s += `<path class="won" d="M588 ${wy}C640 ${wy} 650 160 700 160"/>`;
    s += placed('goal', 702, 136, 48);
    s += `<path class="way" d="M770 160H800"/>`;
    s += tablet(810, 96, 180, 40, BASE, 26);
    s += placed('delta', 884, 146, 26, 'mut');
    s += tablet(810, 184, 180, 40, BASE, 26, MUT[WIN]);
    return `<svg class="evo" viewBox="0 0 ${W} ${H}" role="img" aria-label="Diagram: one starting language branches into eight workers, each adding different glyphs. One reaches the goal. Its language is compared with the original, and the difference is the delta.">${st}${s}</svg>`;
  }
  const W = 360, H = 560;
  s += tablet(112, 6, 136, 48, BASE, 32);
  MUT.forEach((m, k) => {
    const col = k % 2, row = Math.floor(k / 2), x = col ? 190 : 10, y = 120 + row * 52, win = k === WIN;
    s += `<path class="${win ? 'won' : 'way'}" d="M180 54C180 90 ${x + 80} 90 ${x + 80} ${y}"/>`;
    s += `<g class="${win ? '' : 'dim'}">${tablet(x, y, 160, 32, BASE, 20, m)}</g>`;
  });
  const wx = 190 + 80, wy = 120 + 2 * 52 + 32;
  s += `<path class="won" d="M${wx} ${wy}C${wx} 360 180 340 180 352"/>`;
  s += placed('goal', 156, 354, 48);
  s += tablet(90, 424, 180, 40, BASE, 26);
  s += placed('delta', 167, 470, 26, 'mut');
  s += tablet(90, 504, 180, 40, BASE, 26, MUT[WIN]);
  return `<svg class="evo evo-v" viewBox="0 0 ${W} ${H}" aria-hidden="true">${st}${s}</svg>`;
}
const evoHTML = `<div class="evo-h">${evo(false)}</div><div class="evo-v-wrap">${evo(true)}</div>`;

// 6. script bundle (three.js is tree-shaken into it)
const js = await build({
  entryPoints: [src('main.js')], bundle: true, minify: true, format: 'iife', target: 'es2020', write: false, legalComments: 'none',
});
const script = js.outputFiles[0].text.replace(/<\/script/gi, '<\\/script');

// 7. assemble
let html = readFileSync(src('template.html'), 'utf8');
html = html
  .replace('/*FONTS*/', () => fonts)
  .replace('/*CSS*/', () => readFileSync(src('style.css'), 'utf8') + '\n.evo-v-wrap{display:none}@media(max-width:640px){.evo-h{display:none}.evo-v-wrap{display:block;max-width:420px;margin:0 auto}}')
  .replace('<!--TRANSCRIPTION-->', () => transcription)
  .replace('<!--KEY-->', () => key)
  .replace('<!--EVO-->', () => evoHTML)
  .replace('<!--PROGRAM-->', () => highlight(program.trimEnd()))
  .replace(/\{\{g:(\w+)\}\}/g, (_, id) => glyphSVG(id))
  .replace('//JS', () => script);
if (/\{\{g:|<!--[A-Z]+-->|\/\*FONTS\*\/|\/\*CSS\*\//.test(html)) throw new Error('unfilled placeholder');
writeFileSync(join(here, 'index.html'), html);
console.log(`index.html: ${(html.length / 1024).toFixed(0)} KB`);
