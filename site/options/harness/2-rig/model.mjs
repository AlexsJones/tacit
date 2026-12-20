// The run both rigs play, taken from samples/recording.txt (a real recording of goal.tac) at build
// time. The page inlines this file (with `export` stripped) and the parsed recording as REC.
// Nothing here is made up: events, ids, steps and tokens all come from the recording. Positions on
// the bench and timings are only the drawing's.

// Where things sit on the bench, in world units (x along the bench, y across it).
export const SPOTS = {
  home: [-150, 2],
  logs: [-118, -34],
  config: [-104, 36],
  deploys: [-8, -40],
  component: [-44, 6],
  deploy: [34, -18],
  owner: [74, 26],
  nest: [150, 0],
};
// How low the probe tip comes to touch each spot.
export const TOUCH = { logs: 8, config: 8, deploys: 8, component: 16, deploy: 16, owner: 16, nest: 20 };
export const MARK_DEG = 15; // the drum turns this far for every recorded event

// ---- parsing (build time) ----
const FILE_OF = { "i.logs": "logs", "i.deploys": "deploys", "i.config": "config" };
export function parseRecording(text) {
  const events = [];
  let final = null;
  for (const raw of text.split("\n")) {
    const m = raw.match(/^(\d\d)\s+(read|turn \d+|refused|accepted|reached|goal)\s+(.*)$/);
    if (!m) continue;
    const [, n, kind0, rest] = m;
    const e = { n, kind: kind0.startsWith("turn") ? "turn" : kind0, text: `${kind0}  ${rest.replace(/\s{2,}/g, "  ").trim()}` };
    if (e.kind === "read") { e.at = FILE_OF[rest.split(/\s+/)[0]]; e.what = rest.split(/\s+/)[0]; }
    if (e.kind === "turn") { e.turn = +kind0.split(" ")[1]; const c = rest.match(/claims (\w+) = "([^"]+)"/); e.field = c[1]; e.value = c[2]; e.at = c[1]; }
    if (e.kind === "refused" || e.kind === "accepted") { const c = rest.match(/^(\w+) = "([^"]+)"/); e.field = c[1]; e.value = c[2]; e.at = c[1]; e.ok = e.kind === "accepted"; if (!e.ok) e.failed = (rest.match(/failed: (.*)$/) || [])[1]; }
    if (e.kind === "reached") e.at = "nest";
    if (e.kind === "goal") {
      e.at = "nest";
      const s = rest.match(/(\d+) of (\d+) steps, ([\d,]+) of ([\d,]+) tokens/);
      final = { steps: +s[1], stepLimit: +s[2], tokens: +s[3].replace(/,/g, ""), tokenLimit: +s[4].replace(/,/g, "") };
    }
    events.push(e);
  }
  // an event that happens where the last one did keeps the probe in place
  let at = "home";
  for (const e of events) { if (!e.at) e.at = at; at = e.at; }
  const results = events.filter((e) => e.kind === "accepted").map((e) => ({ field: e.field, value: e.value }));
  return { events, final, results };
}

// ---- reading the recording (build time and in the page) ----
let REC_ = null;
export function useRecording(rec) { REC_ = rec; }
export const eventsOf = () => REC_.events;

// What the gauges read once the first `done` events have been played. Steps are the model's
// turns; the recording gives tokens only for the whole run, on its last event.
export function readingAt(done) {
  const ev = REC_.events.slice(0, done);
  const steps = ev.filter((e) => e.kind === "turn").length;
  const goal = ev.find((e) => e.kind === "goal");
  return { steps, tokens: goal ? REC_.final.tokens : null, events: done };
}

// Each waypoint pin after `done` events: "idle", "asked", "refused" or "held".
export function pinsAt(done) {
  const out = { component: "idle", deploy: "idle", owner: "idle" };
  for (const e of REC_.events.slice(0, done)) {
    if (e.kind === "refused") out[e.at] = "refused";
    if (e.kind === "accepted") out[e.at] = "held";
  }
  return out;
}
