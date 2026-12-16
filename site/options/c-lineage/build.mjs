// Builds index.html for option C (Lineage): one self-contained file, fonts, styles and script inlined.
// Usage: node build.mjs   (no dependencies)
import { readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

const here = dirname(fileURLToPath(import.meta.url));
const site = join(here, '..', '..');
const read = (...p) => readFileSync(join(...p), 'utf8');
const esc = (s) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');

// fonts: Newsreader (variable, optical sizes) and Spline Sans Mono, both SIL OFL
const font = (fam, file, style, weight) => {
  const b64 = readFileSync(join(here, 'fonts', file)).toString('base64');
  return `@font-face{font-family:"${fam}";src:url(data:font/woff2;base64,${b64}) format("woff2");font-weight:${weight};font-style:${style};font-display:swap}`;
};
const fonts = [
  font('Newsreader', 'newsreader-latin-opsz-normal.woff2', 'normal', '200 800'),
  font('Newsreader', 'newsreader-latin-opsz-italic.woff2', 'italic', '200 800'),
  font('Spline Mono', 'spline-sans-mono-latin-wght-normal.woff2', 'normal', '300 700'),
].join('\n');

// the program, exactly as in the source file
const program = read(site, 'src', 'decree.tacit').replace(/\n$/, '');
const hl = (line) => {
  if (line.trim().startsWith('//')) return `<span class="c">${esc(line)}</span>`;
  return line.split(/("[^"]*")/).map((part, i) => {
    if (i % 2) return `<span class="s">${esc(part)}</span>`;
    return esc(part)
      .replace(/\b(context|agent|reach|within|waypoint|requires|after)\b/g, '<span class="k">$1</span>')
      .replace(/\b(Text|Incident)\b/g, '<span class="t">$1</span>');
  }).join('');
};
const programHTML = program.split('\n').map((l) => `<span class="l">${hl(l)}\n</span>`).join('');

// the twelve principles, in full, from the site's source (symbols left out)
const tpl = read(site, 'src', 'template.html');
const laws = tpl.match(/<ol class="laws">([\s\S]*?)<\/ol>/)[1];
const items = [...laws.matchAll(/<li>\{\{g:\w+\}\}<div>([\s\S]*?)<\/div><\/li>/g)].map((m) => m[1]);
if (items.length !== 12) throw new Error(`expected 12 principles, found ${items.length}`);
const principles = items.map((body, i) => {
  const n = i + 1;
  return `    <li class="law"><div class="spec" aria-hidden="true"><canvas></canvas><span class="fig">No. ${n}</span><span class="chg"></span></div><div class="lt">${body.replace('<h3>', `<h3><span class="sr">${n}. </span>`)}</div></li>`;
}).join('\n');

// the sea in the footer: fine level lines
let waves = '';
for (let k = 0; k < 9; k++) {
  const y = 8 + k * 13;
  let d = `M 0 ${y}`;
  for (let x = 0; x <= 1200; x += 40) d += ` L ${x} ${(y + Math.sin(x * 0.011 + k * 1.3) * (1.2 + k * 0.25)).toFixed(2)}`;
  waves += `<path d="${d}"/>`;
}

let html = read(here, 'src', 'template.html');
const css = read(here, 'src', 'style.css');
const js = read(here, 'src', 'lineage.js').replace(/<\/script/gi, '<\\/script');
html = html
  .replace('/*FONTS*/', () => fonts)
  .replace('/*CSS*/', () => css)
  .replace('<!--PROGRAM-->', () => programHTML)
  .replace('<!--PRINCIPLES-->', () => principles)
  .replace('<!--WAVES-->', () => waves)
  .replace('/*JS*/', () => js);
writeFileSync(join(here, 'index.html'), html);
console.log(`index.html: ${(html.length / 1024).toFixed(0)} KB`);
