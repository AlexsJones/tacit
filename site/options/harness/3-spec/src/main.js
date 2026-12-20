// Running head: names the section being read. No other motion on the page.
(function () {
  const rh = document.getElementById('rh');
  const head = document.getElementById('runhead');
  if (!rh || !head) return;
  const secs = [...document.querySelectorAll('section[data-rh]')];
  const io = new IntersectionObserver((es) => {
    es.forEach((e) => { if (e.isIntersecting) { rh.textContent = e.target.dataset.rh; head.classList.toggle('at-title', !e.target.dataset.rh); } });
  }, { rootMargin: '-12% 0px -80% 0px' });
  secs.forEach((s) => io.observe(s));
})();
