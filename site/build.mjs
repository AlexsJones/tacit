// Builds index.html: one self-contained file with three.js, fonts, styles and art inlined.
// Usage: npm install && node build.mjs
import { readFileSync, writeFileSync, existsSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';
import { build } from 'esbuild';
import { DECREE, glyphSVG } from './src/glyphs.js';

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

// 4. transcription
const transcription = DECREE.map((c) => {
  return `<li><pre aria-label="Tacit">${esc(c.tacit.join('\n'))}</pre><p class="en">${esc(c.english)}</p></li>`;
}).join('\n');


// 6. script bundle (three.js is tree-shaken into it)
const js = await build({
  entryPoints: [src('main.js')], bundle: true, minify: true, format: 'iife', target: 'es2020', write: false, legalComments: 'none',
});
const script = js.outputFiles[0].text.replace(/<\/script/gi, '<\\/script');

// 7. assemble
let html = readFileSync(src('template.html'), 'utf8');
html = html
  .replace('/*FONTS*/', () => fonts)
  .replace('/*CSS*/', () => readFileSync(src('style.css'), 'utf8'))
  .replace('<!--TRANSCRIPTION-->', () => transcription)
  .replace('<!--PROGRAM-->', () => highlight(program.trimEnd()))
  .replace(/\{\{g:(\w+)\}\}/g, (_, id) => glyphSVG(id))
  .replace('//JS', () => script);
if (/\{\{g:|<!--[A-Z]+-->|\/\*FONTS\*\/|\/\*CSS\*\//.test(html)) throw new Error('unfilled placeholder');
writeFileSync(join(here, 'index.html'), html);
console.log(`index.html: ${(html.length / 1024).toFixed(0)} KB`);
