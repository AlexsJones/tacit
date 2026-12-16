// Builds index.html: one self-contained file with fonts, styles, the program and the river inlined.
// Usage: npm install && node build.mjs
import { readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';
import { build } from 'esbuild';

const here = dirname(fileURLToPath(import.meta.url));
const src = (p) => join(here, 'src', p);
const esc = (s) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');

// fonts: Spectral (Production Type) for the words, Azeret Mono for survey notes and code
const face = (fam, file, weight, style = 'normal') => {
  const b64 = readFileSync(join(here, 'node_modules', file)).toString('base64');
  return `@font-face{font-family:'${fam}';src:url(data:font/woff2;base64,${b64}) format('woff2');font-weight:${weight};font-style:${style};font-display:swap}`;
};
const sp = (w, st) => face('Spectral', `@fontsource/spectral/files/spectral-latin-${w}-${st}.woff2`, w, st);
const fonts = [
  sp(300, 'normal'), sp(300, 'italic'), sp(400, 'normal'), sp(400, 'italic'), sp(500, 'normal'), sp(500, 'italic'), sp(600, 'normal'),
  face('Azeret Mono', '@fontsource-variable/azeret-mono/files/azeret-mono-latin-wght-normal.woff2', '100 900'),
].join('\n');

// the program, exactly as it is in the repository
const program = readFileSync(join(here, '..', '..', 'src', 'decree.tacit'), 'utf8').trimEnd();
const highlight = (code) => code.split('\n').map((line) => {
  if (line.trim().startsWith('//')) return `<span class="c">${esc(line)}</span>`;
  return line.split(/("[^"]*")/).map((part, i) => (i % 2
    ? `<span class="s">${esc(part)}</span>`
    : esc(part).replace(/\b(context|agent|reach|within|waypoint|requires|after|Text)\b/g, '<span class="k">$1</span>'))).join('');
}).join('\n');

const js = await build({ entryPoints: [src('river.js')], bundle: true, minify: true, format: 'iife', target: 'es2019', write: false, legalComments: 'none' });
const script = js.outputFiles[0].text.replace(/<\/script/gi, '<\\/script');

let html = readFileSync(src('template.html'), 'utf8')
  .replace('/*FONTS*/', () => fonts)
  .replace('/*CSS*/', () => readFileSync(src('style.css'), 'utf8'))
  .replace('<!--PROGRAM-->', () => highlight(program))
  .replace('//JS', () => script);
if (/<!--[A-Z]+-->|\/\*FONTS\*\/|\/\*CSS\*\/|\/\/JS\n/.test(html)) throw new Error('unfilled placeholder');
if (/https?:\/\/(?!www\.w3\.org)/.test(html.replace(/<meta[^>]*>/g, ''))) console.warn('note: a URL appears in the page');
writeFileSync(join(here, 'index.html'), html);
console.log(`index.html: ${(html.length / 1024).toFixed(0)} KB`);
