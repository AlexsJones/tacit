// cpu.js: with no usable WebGL, a finished, still picture. The scenes that do not need the
// graphics card (the life of a word, the record) still work; the dish shows its labels only.
function cpuFallback(word, wordAct) {
  document.documentElement.classList.add('still');
  const go = () => { wordAct(); word.frame(0, 0); };
  word.t = 1e6;
  addEventListener('scroll', () => requestAnimationFrame(() => { wordAct(); word.t = 1e6; word.frame(0, 0); }), { passive: true });
  go(); word.t = 1e6; word.frame(0, 0);
}
