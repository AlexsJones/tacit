// Runtime for both rigs. Inlined after the kit, model.mjs and dyn.mjs (all as plain script).
// Everything the rig shows comes from the run model: `done` answers are on the drum, and the
// gauges, pins, trace and drum angle are drawn from how many of them have been played.

const MOVE = 1.15, DWELL = 0.6, FAST = 0.3, REWIND = 1.1, HOLD = 4.2;
const smoother = (t) => t * t * t * (t * (t * 6 - 15) + 10);
const follow = (v, to, dt, tau) => v + (to - v) * (1 - Math.exp(-dt / tau));
const fmtTokens = (n) => n.toLocaleString("en-GB");
useRecording(REC);
const STEPS = eventsOf();
const N = STEPS.length;
const LIMITS = { steps: REC.final.stepLimit, tokens: REC.final.tokenLimit };
const REACHED = STEPS.findIndex((e) => e.kind === "reached");
const TURN4 = STEPS.findIndex((e) => e.kind === "turn" && e.turn === 4);
const spotOf = (i) => (i < 0 ? SPOTS.home : SPOTS[STEPS[Math.min(i, N - 1)].at]);
const touchOf = (i) => TOUCH[STEPS[Math.min(i, N - 1)].at];
const sharesOf = (r) => ({ steps: r.steps / LIMITS.steps, tokens: (r.tokens || 0) / LIMITS.tokens });

class Rig {
  constructor(root, cfg) {
    this.root = root;
    this.cfg = cfg;
    this.P = cfg.P;
    this.svg = root.querySelector("svg.rig");
    const q = (s) => this.svg.querySelector(`[data-part="${s}"]`);
    this.el = {
      front: q("gantry-front"), back: q("gantry-back"), carriage: q("carriage"), plunger: q("plunger"),
      trace: q("trace"), dots: q("trace-dots"), marks: this.svg.querySelectorAll('[data-part="marks"] path'),
      index: q("drumindex"), lever: q("lever"), knob: q("leverknob"), lamp: q("lamp"), nest: q("nest"),
      needles: Object.fromEntries([...this.svg.querySelectorAll(".needle")].map((n) => [n.dataset.gauge, n])),
      pins: Object.fromEntries([...this.svg.querySelectorAll(".pinlamp")].map((n) => [n.dataset.pin, n])),
      agentLeader: root.querySelector('[data-leader="agent"]'), agentDot: root.querySelector('[data-leaderdot="agent"]'), agentTag: root.querySelector("[data-agent]"),
    };
    this.vw = +root.dataset.w; this.vh = +root.dataset.h;
    this.tagOff = this.el.agentTag ? this.el.agentTag.dataset.agent.split(",").map(Number) : null;
    this.still = matchMedia("(prefers-reduced-motion: reduce)");
    this.visible = false; this.frame = 0; this.last = 0;
    this.listeners = [];
    this.reset(true);
    new IntersectionObserver((es) => {
      this.visible = es[es.length - 1].isIntersecting;
      if (this.visible) { this.started = true; this.kick(); }
    }, { rootMargin: "80px 0px" }).observe(this.svg);
    this.still.addEventListener?.("change", () => { this.calm(); this.kick(); });
    if (this.still.matches) this.calm();
  }

  on(fn) { this.listeners.push(fn); }
  emit(kind) { for (const fn of this.listeners) fn(kind, this); }

  reset(first) {
    this.mode = "run"; this.done = 0; this.cur = 0; this.phase = 0; this.clock = 0;
    this.shown = 0; this.cuts = 0; this.cutAt = null; this.power = true;
    this.head = [...SPOTS.home]; this.tip = TIP_REST; this.rot = -MARK_DEG; this.tilt = 1;
    this.gauge = { steps: 0, tokens: 0 };
    this.path = [];
    this.rewindFrom = null;
    this.arrived = false;
    if (!first) this.emit("reset");
    this.draw();
  }

  // Reduced motion: a finished, still run.
  calm() {
    if (!this.still.matches) return;
    if (this.cfg.auto || this.mode !== "off") this.finish();
  }
  finish() {
    this.done = N; this.cur = N; this.shown = N; this.mode = "done"; this.arrived = true; this.power = true; this.tilt = 1;
    this.head = [...SPOTS.nest]; this.tip = TIP_REST; this.rot = (N - 1) * MARK_DEG;
    this.gauge = sharesOf(readingAt(N));
    this.path = [];
    this.draw(); this.emit("done");
  }
  // Reduced motion: jump straight to a still of the run killed during turn 4, as in the recording's note.
  stillCut() {
    const k = TURN4;
    this.done = k; this.cur = k; this.shown = k; this.mode = "off"; this.power = false; this.tilt = -1; this.arrived = false;
    this.head = [...spotOf(k)]; this.tip = TIP_REST; this.rot = (k - 1) * MARK_DEG;
    this.setGauges(k, 1); this.path = [];
    this.cuts = 1; this.cutAt = { step: k + 1, recorded: k };
    this.draw(); this.emit("off");
  }

  // ---- controls ----
  cut() {
    if (!this.power || (this.mode === "done" && !this.still.matches)) return;
    if (this.still.matches) { this.stillCut(); return; }
    this.power = false; this.prev = this.mode; this.mode = "off"; this.cuts++;
    this.cutAt = { step: Math.min(this.cur + 1, N), recorded: this.done, during: this.prev };
    this.emit("off"); this.kick();
  }
  restore() {
    if (this.power) return;
    if (this.still.matches) { this.power = true; this.finish(); this.emit("carried"); return; }
    this.power = true; this.mode = "rewind"; this.phase = 0; this.arrived = false;
    this.rewindFrom = { head: [...this.head], tip: this.tip };
    this.emit("rewind"); this.kick();
  }
  again() { this.reset(false); if (this.still.matches) this.finish(); this.kick(); }

  kick() { if (!this.frame && this.visible && !this.paused) { this.last = 0; this.frame = requestAnimationFrame((t) => this.tick(t)); } }

  setGauges(count, dt, tau = 0.25) {
    const r = readingAt(count);
    const to = sharesOf(r);
    for (const key in to) this.gauge[key] = dt >= 1 ? to[key] : follow(this.gauge[key], to[key], dt, tau);
  }

  tick(now) {
    const dt = this.last ? Math.min((now - this.last) / 1000, 1 / 20) : 1 / 60;
    this.last = now; this.frame = 0;
    if (this.still.matches) { this.draw(); return; }
    this.step(dt);
    this.draw();
    const busy = this.cfg.auto || (this.mode !== "off" && !(this.mode === "done" && this.settled()));
    if (this.visible && (busy || this.tilt > -1 + 1e-3 && !this.power || this.tilt < 1 - 1e-3 && this.power)) this.frame = requestAnimationFrame((t) => this.tick(t));
  }
  settled() { return Math.abs(this.rot - (N - 1) * MARK_DEG) < 0.05 && Math.abs(this.tip - TIP_REST) < 0.01 && Math.abs(this.gauge.steps - N / LIMITS.steps) < 1e-3; }

  step(dt) {
    this.tilt = follow(this.tilt, this.power ? 1 : -1, dt, 0.07);
    if (this.mode === "off") {
      if (this.cfg.auto) { this.offClock = (this.offClock || 0) + dt; if (this.offClock > 1.9) { this.offClock = 0; this.restore(); } }
      return;
    }
    this.clock += dt;
    if (this.mode === "run") {
      this.phase += dt;
      const i = this.cur, a = spotOf(i - 1), b = spotOf(i);
      const move = Math.hypot(b[0] - a[0], b[1] - a[1]) > 1 ? MOVE : 0.25;
      const u = smoother(Math.min(1, this.phase / move));
      this.head = [a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u];
      const w = Math.max(0, Math.min(1, (this.phase - move) / DWELL));
      this.tip = TIP_REST - (TIP_REST - touchOf(i)) * Math.sin(Math.PI * w);
      if (w >= 0.5 && this.done === i) { this.done = i + 1; this.emit("record"); if (i >= REACHED) this.arrived = true; }
      if (w >= 1) {
        this.tip = TIP_REST;
        this.cur = i + 1; this.phase = 0;
        if (this.cur >= N) { this.mode = "done"; this.clock = 0; this.emit("done"); }
      }
      this.shown = this.done;
      // the opening's own kill: during turn 4, as in the recording's note
      if (this.cfg.auto && this.cuts === 0 && this.cur === TURN4 && this.phase > 0.5) this.cut();
      this.rot = follow(this.rot, (this.done - 1) * MARK_DEG, dt, 0.22);
      this.setGauges(this.shown, dt);
    } else if (this.mode === "rewind") {
      this.phase += dt;
      const u = smoother(Math.min(1, this.phase / REWIND));
      const f = this.rewindFrom;
      this.head = [f.head[0] + (SPOTS.home[0] - f.head[0]) * u, f.head[1] + (SPOTS.home[1] - f.head[1]) * u];
      this.tip = f.tip + (TIP_REST - f.tip) * u;
      this.shown = 0;
      this.rot = follow(this.rot, -MARK_DEG, dt, 0.16);
      this.setGauges(0, dt, 0.18);
      if (u >= 1) { this.mode = "replay"; this.phase = 0; this.rcur = 0; this.emit("replay"); if (this.done === 0) { this.mode = "run"; this.cur = 0; this.phase = 0; this.emit("carry"); } }
    } else if (this.mode === "replay") {
      this.phase += dt;
      const i = this.rcur, a = spotOf(i - 1), b = spotOf(i);
      const u = smoother(Math.min(1, this.phase / FAST));
      this.head = [a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u];
      this.tip = TIP_REST;
      this.rot = follow(this.rot, (this.shown - 1) * MARK_DEG, dt, 0.06);
      this.setGauges(this.shown, dt, 0.08);
      if (u >= 1) {
        this.shown = i + 1; this.rcur = i + 1; this.phase = 0;
        if (this.rcur >= this.done) { this.mode = "run"; this.cur = this.done; this.phase = 0; this.emit("carry"); }
      }
    } else if (this.mode === "done") {
      this.rot = follow(this.rot, (N - 1) * MARK_DEG, dt, 0.22);
      this.setGauges(N, dt);
      this.tip = TIP_REST;
      if (this.cfg.auto && this.clock > HOLD) { this.reset(false); }
    }
  }

  // ---- drawing ----
  draw() {
    const P = this.P, e = this.el;
    e.front.setAttribute("transform", translateAlong(P, [this.head[0], 0, 0]));
    e.back.setAttribute("transform", translateAlong(P, [this.head[0], 0, 0]));
    e.carriage.setAttribute("transform", translateAlong(P, [0, this.head[1], 0]));
    e.plunger.setAttribute("transform", translateAlong(P, [0, 0, this.tip]));
    const m = drumMarks(P, this.rot, this.done, STEPS, MARK_DEG);
    e.marks[0].setAttribute("d", m.ink); e.marks[1].setAttribute("d", m.red); e.marks[2].setAttribute("d", m.fade);
    e.index.setAttribute("d", drumIndex(P, this.rot));
    for (const key in e.needles) e.needles[key].setAttribute("d", needle(P, GAUGES.find((g) => g.key === key), this.gauge[key]));
    const lv = lever(P, this.tilt);
    e.lever.setAttribute("d", lv.d); e.knob.setAttribute("cx", lv.tip[0].toFixed(1)); e.knob.setAttribute("cy", lv.tip[1].toFixed(1));
    this.root.dataset.power = this.power ? "on" : "off";
    this.root.dataset.mode = this.mode;
    const pins = pinsAt(this.shown);
    for (const key in e.pins) if (e.pins[key].dataset.state !== pins[key]) e.pins[key].dataset.state = pins[key];
    const nest = this.shown > REACHED ? "held" : "idle";
    if (e.nest.dataset.state !== nest) e.nest.dataset.state = nest;
    // trace: home, every spot played so far, then the probe itself
    const pts = [SPOTS.home];
    for (let i = 0; i < this.shown; i++) pts.push(spotOf(i));
    if (this.mode !== "rewind") pts.push(this.head);
    e.trace.setAttribute("d", this.mode === "rewind" ? "" : trace(P, pts));
    const dots = this.mode === "rewind" ? "" : pts.slice(0, this.shown + 1).map(([x, y]) => { const [sx, sy] = iso([x, y, 0.1], P); return `<circle cx="${sx.toFixed(1)}" cy="${sy.toFixed(1)}" r="1.5"/>`; }).join("");
    if (dots !== this.lastDots) { e.dots.innerHTML = dots; this.lastDots = dots; }
    if (e.agentTag) {
      // the agent's tag rides with the head, on the near side of the beam
      const [hx, hy] = this.head, [ox, oy, oz] = this.tagOff;
      const [ax, ay] = iso([hx + 10, hy, 44], P), [tx, ty] = iso([hx + ox, hy + oy, oz], P);
      e.agentLeader.setAttribute("d", `M${tx.toFixed(1)} ${ty.toFixed(1)}L${ax.toFixed(1)} ${ay.toFixed(1)}`);
      e.agentDot.setAttribute("cx", ax.toFixed(1)); e.agentDot.setAttribute("cy", ay.toFixed(1));
      // near the right edge the name goes on the balloon's left, so it stays inside the figure
      const side = tx > this.vw * 0.7 ? "right" : "left";
      if (e.agentTag.dataset.side !== side) e.agentTag.dataset.side = side;
      e.agentTag.style.left = `${((tx / this.vw) * 100).toFixed(2)}%`; e.agentTag.style.top = `${((ty / this.vh) * 100).toFixed(2)}%`;
    }
    if (this.cfg.onDraw) this.cfg.onDraw(this);
  }
}

// ---------- the opening ----------
const heroes = [];
{
  const pause = document.querySelector("[data-act='pause']");
  if (pause) {
    const still = matchMedia("(prefers-reduced-motion: reduce)");
    const show = () => { pause.hidden = still.matches; };
    show(); still.addEventListener?.("change", show);
    pause.addEventListener("click", () => {
      const p = pause.getAttribute("aria-pressed") !== "true";
      pause.setAttribute("aria-pressed", String(p));
      for (const r of heroes) { r.paused = p; if (p && r.frame) { cancelAnimationFrame(r.frame); r.frame = 0; } if (!p) r.kick(); }
    });
  }
}

// ---------- section 3: the reader kills the run ----------
const console3 = (() => {
  const fig = document.querySelector(".fig3");
  const btn = fig.querySelector("[data-act='power']");
  const again = fig.querySelector("[data-act='again']");
  const status = fig.querySelector("[data-status]");
  const say = fig.querySelector("[data-say]");
  const cells = Object.fromEntries([...fig.querySelectorAll("[data-cell]")].map((c) => [c.dataset.cell, c]));
  const same = fig.querySelector("[data-same]");
  const evEl = fig.querySelector("[data-event]");
  const rigs = [];
  // one console drives whichever drawing is on screen (wide or narrow)
  const active = () => rigs.find((r) => r.svg.getClientRects().length) || rigs[0];
  const onDraw = (r) => {
    if (r !== active()) return;
    const now = readingAt(r.shown);
    const text = { steps: String(now.steps), tokens: now.tokens == null ? "–" : fmtTokens(now.tokens), events: String(now.events) };
    for (const key in text) if (cells[key] && cells[key].textContent !== text[key]) cells[key].textContent = text[key];
    const last = r.shown ? STEPS[r.shown - 1] : null;
    const ev = last ? `${last.n} ${last.text}` : "nothing recorded yet";
    if (evEl.textContent !== ev) { evEl.textContent = ev; evEl.dataset.kind = last ? last.kind : ""; }
    let s;
    const verb = r.cuts ? "Carrying on" : "Running";
    const next = STEPS[r.done];
    if (r.mode === "off") s = `Killed · ${r.done} of ${N} events recorded · ` + (next && next.kind === "turn" ? `turn ${next.turn} was in flight; only it will be asked again` : `next: event ${next ? next.n : "–"}`);
    else if (r.mode === "rewind") s = "Restarted · putting the bench back as it was";
    else if (r.mode === "replay") s = `Replaying the recording, no model · ${r.shown} of ${r.done}`;
    else if (r.mode === "done") s = r.cuts ? `Goal reached · killed ${r.cuts === 1 ? "once" : r.cuts + " times"}` : "Goal reached · never killed";
    else s = `${verb} · event ${Math.min(r.cur + 1, N)} of ${N}`;
    if (status.textContent !== s) status.textContent = s;
  };
  const sync = (kind, r = active()) => {
    if (!r || r !== active()) return;
    btn.textContent = r.power ? "Kill the run" : "Restart";
    btn.dataset.state = r.power ? "on" : "off";
    btn.disabled = r.mode === "done" && !r.still.matches;
    again.hidden = r.mode !== "done" || r.still.matches;
    fig.dataset.power = r.power ? "on" : "off";
    if (r.mode === "done") {
      same.hidden = false;
      same.textContent = r.cuts ? "Same reading as the run that was never stopped." : r.still.matches ? "Kill it to see the run stopped during turn 4." : "Run it again, and kill it at any moment.";
      if (kind === "done") say.textContent = r.cuts ? "Goal reached, with the same reading as a run that was never stopped." : "Goal reached.";
    } else same.hidden = true;
    if (kind === "off") say.textContent = `Run killed. ${r.done} events are on the drum.`;
    if (kind === "carry") say.textContent = "Recording replayed with no model. Carrying on.";
    onDraw(r);
  };
  btn.addEventListener("click", () => { const r = active(); r.power ? r.cut() : r.restore(); sync("", r); });
  again.addEventListener("click", () => { const r = active(); r.again(); sync("", r); btn.focus(); });
  addEventListener("resize", () => sync(""));
  return { onDraw, add(r) { rigs.push(r); r.on(sync); sync(""); return r; } };
})();

// ---------- drawing the figures, one per width, only when that width is shown ----------
const narrow = matchMedia("(max-width: 700px)");
const mounted = new Set();
function mountAll() {
  const variant = narrow.matches ? "narrow" : "wide";
  for (const fig of ["hero", "fig3"]) {
    const key = `${fig}-${variant}`;
    if (mounted.has(key)) continue;
    mounted.add(key);
    const out = figureHtml(VIEWS.find((v) => v.key === key), REC, FIG_LABELS[fig]);
    const slot = document.querySelector(`[data-slot="${fig}"]`);
    slot.insertAdjacentHTML("beforeend", out.html);
    if (out.details) document.querySelector(`[data-details="${fig}"]`).insertAdjacentHTML("beforeend", out.details);
    const root = slot.lastElementChild;
    if (fig === "hero") {
      const r = new Rig(root, { P: out.P, auto: true });
      if (document.querySelector("[data-act='pause']")?.getAttribute("aria-pressed") === "true") r.paused = true;
      heroes.push(r);
    } else console3.add(new Rig(root, { P: out.P, auto: false, onDraw: console3.onDraw }));
  }
}
mountAll();
narrow.addEventListener?.("change", mountAll);
