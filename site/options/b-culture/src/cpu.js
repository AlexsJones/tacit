// cpu.js: with no usable WebGL there is no page culture, but the life of a word and the dish
// are drawn on 2D canvases and still play. This runs them, and rests when nothing changes.
function stillLoop(scenes) {
  document.documentElement.classList.add('still');
  let running = false, last = 0;
  const kick = () => { if (!running) { running = true; requestAnimationFrame(tick); } };
  function tick(now) {
    running = false;
    if (document.hidden) { last = 0; return; }
    const dt = Math.min(100, now - (last || now)); last = now;
    if (scenes(dt, now)) kick(); else last = 0;
  }
  addEventListener('scroll', kick, { passive: true });
  document.addEventListener('visibilitychange', kick);
  kick();
  return kick;
}
