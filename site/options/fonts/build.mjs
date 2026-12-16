// Font options: the live page, with a switcher that changes its type in place. Local only, never published.
// Usage: npm install && node build.mjs
import { readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';
const here = dirname(fileURLToPath(import.meta.url));
const face = (fam, file, weight, style = 'normal') => `@font-face{font-family:"${fam}";src:url(data:font/woff2;base64,${readFileSync(join(here, file)).toString('base64')}) format('woff2');font-weight:${weight};font-style:${style};font-display:block}`;
const v = (p) => 'node_modules/@fontsource-variable/' + p;
const faces = [
  face('News', v('newsreader/files/newsreader-latin-opsz-normal.woff2'), '200 800'), face('News', v('newsreader/files/newsreader-latin-opsz-italic.woff2'), '200 800', 'italic'), face('GeistM', v('geist-mono/files/geist-mono-latin-wght-normal.woff2'), '100 900'),
  face('Instr', v('instrument-sans/files/instrument-sans-latin-wght-normal.woff2'), '400 700'), face('Instr', v('instrument-sans/files/instrument-sans-latin-wght-italic.woff2'), '400 700', 'italic'), face('Jet', v('jetbrains-mono/files/jetbrains-mono-latin-wght-normal.woff2'), '100 800'),
  face('Brico', v('bricolage-grotesque/files/bricolage-grotesque-latin-opsz-normal.woff2'), '200 800'), face('Source', v('source-serif-4/files/source-serif-4-latin-opsz-normal.woff2'), '200 900'), face('Source', v('source-serif-4/files/source-serif-4-latin-opsz-italic.woff2'), '200 900', 'italic'), face('Spline', v('spline-sans-mono/files/spline-sans-mono-latin-wght-normal.woff2'), '300 700'),
  face('RecS', 'made/rec-sans.woff2', '300 800'), face('RecS', 'made/rec-italic.woff2', '300 800', 'italic'), face('RecM', 'made/rec-mono.woff2', '300 800'),
].join('\n');
const css = readFileSync(join(here, 'fonts.css'), 'utf8');
const names = [['now', 'Now', 'Piazzolla, Martian Mono'], ['journal', 'Journal', 'Newsreader, Geist Mono'], ['clear', 'Clear', 'Instrument Sans, JetBrains Mono'], ['living', 'Living', 'Bricolage Grotesque, Source Serif, Spline Sans Mono'], ['one', 'One family', 'Recursive throughout']];
const bar = `<nav class="pick" aria-label="Fonts">${names.map(([k, n, f], i) => `<button type="button" data-k="${k}" title="${f}"><i>${i}</i>${n}</button>`).join('')}<span id="pick-f"></span></nav>
<script>(()=>{const N=${JSON.stringify(names)},root=document.documentElement,bar=document.querySelector('.pick');
const marks=()=>[...document.querySelectorAll('h1,h2,.tests li,.word-steps li,.slide')];
async function set(k,first){if(!N.some(n=>n[0]===k))k='now';
  // keep the reader on the same line while the text above changes height
  const m=first?null:marks().map(e=>[e,e.getBoundingClientRect().top]).filter(x=>x[1]>-40).sort((a,b)=>a[1]-b[1])[0];
  root.dataset.type=k;for(const b of bar.querySelectorAll('button'))b.setAttribute('aria-pressed',b.dataset.k===k);document.getElementById('pick-f').textContent=N.find(n=>n[0]===k)[2];
  await document.fonts.ready;if(m)scrollBy(0,m[0].getBoundingClientRect().top-m[1]);dispatchEvent(new Event('resize'));history.replaceState(0,'','#'+k)}
bar.addEventListener('click',e=>{const b=e.target.closest('button');if(b)set(b.dataset.k)});
addEventListener('keydown',e=>{if(/^[0-4]$/.test(e.key)&&!e.ctrlKey&&!e.metaKey&&!e.altKey)set(N[+e.key][0])});
addEventListener('hashchange',()=>set(location.hash.slice(1)));set(location.hash.slice(1)||'journal',true)})()</script>`;
let html = readFileSync(join(here, '..', 'live', 'index.html'), 'utf8');
html = html.replace('</head>', () => `<style>${faces}\n${css}</style></head>`).replace('</body>', () => bar + '</body>').replace(/<title>[^<]*/, '<title>Tacit: font options');
writeFileSync(join(here, 'index.html'), html); console.log(`index.html: ${(html.length / 1024).toFixed(0)} KB`);
