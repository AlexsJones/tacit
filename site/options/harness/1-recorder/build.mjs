// build.mjs: node build.mjs  →  index.html (the page) and language.html (the design-language sheet)
// Reads src/*, the code samples in ../samples at build time, and inlines the fonts as base64 woff2.
import { readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

const here = dirname(fileURLToPath(import.meta.url));
const src = (f) => readFileSync(join(here, 'src', f), 'utf8');
const FONTS = join(here, '../../fonts/node_modules');
const b64 = (p) => readFileSync(join(FONTS, p)).toString('base64');

const face = (family, file, weight, style) =>
  `@font-face{font-family:'${family}';src:url(data:font/woff2;base64,${b64(file)}) format('woff2');font-weight:${weight};font-style:${style};font-display:swap}`;
const fonts = [
  face('Plex Mono', '@fontsource/ibm-plex-mono/files/ibm-plex-mono-latin-400-normal.woff2', 400, 'normal'),
  face('Plex Mono', '@fontsource/ibm-plex-mono/files/ibm-plex-mono-latin-500-normal.woff2', 500, 'normal'),
  face('Plex Mono', '@fontsource/ibm-plex-mono/files/ibm-plex-mono-latin-600-normal.woff2', 600, 'normal'),
  face('Plex Mono', '@fontsource/ibm-plex-mono/files/ibm-plex-mono-latin-400-italic.woff2', 400, 'italic'),
  face('Plex Mono', '@fontsource/ibm-plex-mono/files/ibm-plex-mono-latin-500-italic.woff2', 500, 'italic'),
  face('Hanken Grotesk', '@fontsource-variable/hanken-grotesk/files/hanken-grotesk-latin-wght-normal.woff2', '100 900', 'normal'),
  face('Newsreader', '@fontsource-variable/newsreader/files/newsreader-latin-wght-italic.woff2', '200 800', 'italic'),
].join('\n');

// ---- code setting -------------------------------------------------------------------------
const esc = (s) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
const LIMIT = new Set(['within', 'changes', 'needs approval', 'refused']);
const TOKEN = /("(?:[^"\\]|\\.)*")|(needs approval)|\b(goal|gives|accept|within|agent|reach|waypoint|after|tool|changes|test|for|with|given|expect|refused)\b/g;

function speech(str) {
  // a question put to an agent: set as speech, with {holes} kept as machine text
  return `<span class="speech">${esc(str).replace(/\{([^}]+)\}/g, '<span class="hole">{$1}</span>')}</span>`;
}
function setLine(text) {
  const isWaypoint = /^\s*waypoint\b/.test(text);
  let out = '', last = 0, m;
  TOKEN.lastIndex = 0;
  while ((m = TOKEN.exec(text))) {
    out += esc(text.slice(last, m.index));
    if (m[1]) out += isWaypoint ? speech(m[1]) : `<span class="str${m[1].length <= 24 ? ' nw' : ''}">${esc(m[1])}</span>`;
    else {
      const w = m[2] || m[3];
      out += `<span class="kw${LIMIT.has(w) ? ' lim' : ''}">${esc(w)}</span>`;
    }
    last = TOKEN.lastIndex;
  }
  return out + esc(text.slice(last));
}
function code(name) {
  const raw = readFileSync(join(here, '../samples', name + '.tac'), 'utf8').replace(/\n+$/, '');
  // --i: the indent in ch. --j: the phone indent, where block indents are halved and
  // alignment indents (like the lines under `accept`) keep their place under the line above.
  let block = 0;
  const lines = raw.split('\n').map((line, i) => {
    const indent = line.match(/^ */)[0].length;
    const body = line.slice(indent);
    let j;
    if (indent % 4 === 0) { block = indent; j = indent / 2; } else j = indent - block / 2;
    return `<span class="l" style="--i:${indent};--j:${j}"><span class="n" aria-hidden="true">${i + 1}</span>${body ? setLine(body) : '&#8203;'}</span>`;
  });
  return `<pre class="code" aria-label="${name}.tac"><code>${lines.join('')}</code></pre>`;
}

// the real recording, one event per line: step, event, what (and a note after a wide gap)
const recording = readFileSync(join(here, '../samples/recording.txt'), 'utf8').split('\n')
  .filter((l) => l.trim() && !l.startsWith('#'))
  .map((l) => {
    const m = l.match(/^(\d+)\s+(turn \d+|\S+)\s+(.*)$/);
    if (!m) throw new Error('recording line not understood: ' + l);
    const [what, ...rest] = m[3].trim().split(/\s{3,}/);
    return { n: +m[1], event: m[2], kind: m[2].split(' ')[0], what: what.trim(), note: rest.join(' ').trim() };
  });
const css = src('style.css');
const js = src('main.js');
const fill = (tpl) => tpl
  .replace('/*FONTS*/', () => fonts)
  .replace('/*CSS*/', () => css)
  .replace('/*JS*/', () => js.replace('/*RECORDING*/', () => JSON.stringify(recording)))
  .replace(/\{\{code:(\w+)\}\}/g, (_, n) => code(n));

writeFileSync(join(here, 'index.html'), fill(src('page.html')));
writeFileSync(join(here, 'language.html'), fill(src('language.html')));
console.log('built index.html and language.html');
