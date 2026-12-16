import { createStone, drawStatic } from './stone.js';
import { startScene } from './scene.js';
import { paintDeltaStatic } from './delta.js';

const host = document.getElementById('stone');
const canvas = document.getElementById('stone-canvas');
const live = document.getElementById('stone-live');
const buttons = [...document.querySelectorAll('#scripts button')];
const NAMES = ['the glyphs', 'the Tacit source', 'plain English'];

function mark(face) {
  buttons.forEach((b, i) => b.setAttribute('aria-pressed', String(i === face)));
  live.textContent = `Showing ${NAMES[face]}.`;
}

function hasGL() {
  if (new URLSearchParams(location.search).has('nogl')) return false;
  try {
    const c = document.createElement('canvas');
    return !!(c.getContext('webgl2') || c.getContext('webgl'));
  } catch (e) {
    return false;
  }
}

function fallback() {
  document.documentElement.classList.add('no-gl');
  host.removeAttribute('tabindex');
  host.setAttribute('role', 'img');
  host.setAttribute('aria-label', 'The three faces of the stone, unfolded: glyphs, Tacit source and plain English. The same text follows below.');
  drawStatic(canvas);
  const dv = document.querySelector('#delta-view canvas');
  if (dv) {
    paintDeltaStatic(dv);
    addEventListener('resize', () => paintDeltaStatic(dv));
  }
}

function boot() {
  let api = null;
  if (hasGL()) {
    try {
      const scene = startScene({ canvas: document.getElementById('scene') });
      api = createStone({ renderer: scene.renderer, host, onFace: mark });
      scene.attach(host, api);
      window.__scene = scene; // used by the screenshot script
    } catch (e) {
      console.warn(e);
      api = null;
    }
  }
  if (!api) {
    fallback();
    return;
  }
  document.documentElement.classList.add('gl');
  buttons.forEach((b, i) => b.addEventListener('click', () => api.show(i)));
  document.getElementById('turn-l').addEventListener('click', () => api.turn(-1));
  document.getElementById('turn-r').addEventListener('click', () => api.turn(1));
  window.__stone = api; // used by the screenshot script
}

// fonts must be ready before the faces are painted
const fonts = ['500 33px JBMono', '520 50px Fraunces', '640 56px Fraunces'];
Promise.all(fonts.map((f) => document.fonts.load(f)))
  .catch(() => {})
  .then(boot);

// copy the program
const copy = document.getElementById('copy');
if (copy) {
  copy.addEventListener('click', async () => {
    try {
      await navigator.clipboard.writeText(document.getElementById('program-src').textContent);
      copy.textContent = 'Copied';
    } catch (e) {
      copy.textContent = 'Select the text to copy';
    }
    setTimeout(() => (copy.textContent = 'Copy'), 2000);
  });
}
