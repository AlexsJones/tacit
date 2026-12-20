// build.mjs: remakes index.html (and language.html, the sheet used for language.png)
// from src/ and the samples in ../samples, with the fonts inlined as base64 woff2.
// usage: node build.mjs
import { readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const src = (f) => readFileSync(join(here, 'src', f), 'utf8');
const sample = (f) => readFileSync(join(here, '..', 'samples', f), 'utf8');
const FONTS = join(here, '..', '..', 'fonts', 'node_modules');

// ---------- fonts ----------
const b64 = (p) => readFileSync(join(FONTS, p)).toString('base64');
const face = (family, file, style, weight, extra = '') =>
  `@font-face{font-family:'${family}';src:url(data:font/woff2;base64,${b64(file)}) format('woff2');font-style:${style};font-weight:${weight};font-display:block;${extra}}`;
const fonts = [
  face('News', '@fontsource-variable/newsreader/files/newsreader-latin-opsz-normal.woff2', 'normal', '200 800'),
  face('News', '@fontsource-variable/newsreader/files/newsreader-latin-opsz-italic.woff2', 'italic', '200 800'),
  face('Plex Mono', '@fontsource/ibm-plex-mono/files/ibm-plex-mono-latin-400-normal.woff2', 'normal', '400'),
  face('Plex Mono', '@fontsource/ibm-plex-mono/files/ibm-plex-mono-latin-600-normal.woff2', 'normal', '600'),
].join('\n');

// ---------- code setting ----------
const KW = new Set(['goal', 'gives', 'accept', 'within', 'agent', 'reach', 'waypoint', 'after', 'tool', 'changes', 'needs', 'approval', 'test', 'for', 'with', 'given', 'expect']);
const MARK = new Set(['refused', 'needs', 'approval', 'changes']); // the marker colour: what is refused or limited
const esc = (s) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');

function speech(str) {
  // a question or a description put in words: set as prose, {holes} stay as code
  return esc(str).replace(/\{[A-Za-z_.]+\}/g, (m) => `<span class="ip">${m}</span>`);
}

function setLine(line) {
  const ind = line.match(/^ */)[0].length;
  const body = line.slice(ind);
  const re = /("(?:[^"\\]|\\.)*")|(\s+)|([A-Za-z_][A-Za-z0-9_]*)|(\d+)|(.)/g;
  const words = []; // non-space tokens so far
  let out = '', m, firstString = true;
  while ((m = re.exec(body))) {
    const [t, str, sp, id, num] = m;
    if (str) {
      const prev = words.slice(-2);
      let cls = 'str';
      if (prev[0] === 'waypoint') cls = 'say';
      else if (firstString && ['goal', 'tool', 'test'].includes(words[0]) && !words.includes('=') && !words.includes('{')) cls = 'desc';
      firstString = false;
      out += cls === 'str' ? `<span class="str">${esc(t)}</span>` : `<span class="${cls}">${speech(t)}</span>`;
      words.push(t);
    } else if (sp) {
      out += t;
    } else if (id) {
      const c = [KW.has(t) ? 'kw' : 'id', MARK.has(t) ? 'mk' : ''].filter(Boolean).join(' ');
      out += `<span class="${c}">${esc(t)}</span>`;
      words.push(t);
    } else if (num) {
      out += `<span class="num">${t}</span>`; words.push(t);
    } else {
      out += `<span class="p">${esc(t)}</span>${t === '(' || t === ',' ? '<wbr>' : ''}`; words.push(t);
    }
  }
  return { ind, html: out };
}

function setCode(text, startAt = 1, label = '') {
  const lines = text.replace(/\n$/, '').split('\n');
  const rows = lines.map((l, i) => {
    const n = startAt + i;
    if (!l.trim()) return `<span class="cl blank" data-n="${n}" aria-hidden="true"> </span>`;
    const { ind, html } = setLine(l);
    return `<span class="cl" data-n="${n}" style="--ind:${ind}">${html}</span>`;
  });
  return `<pre class="code"${label ? ` aria-label="${label}"` : ''}><code>${rows.join('')}</code></pre>`;
}

const goal = sample('goal.tac');
const goalLines = goal.replace(/\n$/, '').split('\n');
const blank = goalLines.findIndex((l) => !l.trim());
const goalForm = setCode(goalLines.slice(0, blank).join('\n'), 1);
const goalWay = setCode(goalLines.slice(blank + 1).join('\n'), blank + 2);

// ---------- figure 0 (drawn; animated by fig0.js) ----------
const fig0 = `<svg class="f0" viewBox="0 0 560 360" role="img" aria-label="A wandering line, cut once in red, carries on from the cut to a fixed target. Two faint other ways end at the same target.">
  <g class="f0-ghost">
    <path d="M36 292 C 120 300 160 200 220 230 S 300 120 360 110 S 450 60 498 120"/>
    <path d="M36 292 C 60 330 200 340 260 300 S 380 250 410 200 S 470 210 498 120"/>
  </g>
  <g class="f0-start"><rect x="30" y="286" width="12" height="12"/></g>
  <path id="f0p" class="f0-path" d="M36 292 C 70 240 112 318 150 262 S 210 150 262 196 S 330 300 372 236 S 430 120 452 164 S 480 132 498 120"/>
  <g id="f0ticks" class="f0-ticks"></g>
  <g id="f0checks" class="f0-checks"></g>
  <g id="f0cut" class="f0-cut"></g>
  <g class="f0-finish">
    <circle cx="498" cy="120" r="15"/>
    <line x1="470" y1="120" x2="526" y2="120"/><line x1="498" y1="92" x2="498" y2="148"/>
    <circle id="f0dot" class="f0-dot" cx="498" cy="120" r="4.5"/>
  </g>
</svg>`;

// ---------- page ----------
const css = src('style.css');
// the recording for Fig. 3: one event per line, comments start with #
const rec = sample('recording.txt').split('\n').filter((l) => l.trim() && !l.startsWith('#')).map((l) => {
  const m = l.match(/^(\d+)\s+(turn \d+|\S+)\s+(.*)$/);
  if (!m) throw new Error('recording line not understood: ' + l);
  const parts = m[3].split(/\s{3,}/);
  let what = parts[0], note = parts.slice(1).join('  ');
  if (note.startsWith('(')) { what += '  ' + note; note = ''; } // a file name stays on its line
  return { step: m[1], ev: m[2], what, note };
});
if (rec.length !== 15) console.warn('recording has', rec.length, 'events');
const js = ['fig0.js', 'fig3.js', 'main.js'].map(src).join('\n').replace('/*REC*/null', JSON.stringify(rec));
const fill = (tpl, map) => tpl.replace(/\{\{([A-Z_0-9]+)\}\}/g, (_, k) => {
  if (!(k in map)) throw new Error('missing ' + k);
  return map[k];
});
const map = {
  FONTS: fonts, CSS: css, JS: js, FIG0: fig0,
  GOAL_FORM: goalForm, GOAL_WAY: goalWay,
  TEST: setCode(sample('test.tac'), 1, 'test.tac'),
  TOOLS: setCode(sample('tools.tac'), 1, 'tools.tac'),
};
writeFileSync(join(here, 'index.html'), fill(src('template.html'), map));
writeFileSync(join(here, 'language.html'), fill(src('language.html'), map));
console.log('built index.html', (readFileSync(join(here, 'index.html')).length / 1024).toFixed(0) + ' KB');
