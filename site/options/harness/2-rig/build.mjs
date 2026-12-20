// node build.mjs → index.html (one self-contained page: fonts inlined, no outside requests).
import { readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import * as k from "./kit/iso-kit.mjs";
import { fit, drawRig } from "./rig.mjs";
import { parseRecording, useRecording } from "./model.mjs";

const HERE = dirname(fileURLToPath(import.meta.url));
const read = (p) => readFileSync(join(HERE, p), "utf8");
const FONTS = join(HERE, "../../fonts/node_modules");
const b64 = (p) => readFileSync(join(FONTS, p)).toString("base64");
const esc = (t) => t.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");

// ---------- the real recording ----------
const REC = parseRecording(read("../samples/recording.txt"));
useRecording(REC);
const LIMITS = { steps: REC.final.stepLimit, tokens: REC.final.tokenLimit };

// ---------- fonts ----------
const font = (family, file, weight, style = "normal") =>
  `@font-face{font-family:"${family}";src:url(data:font/woff2;base64,${b64(file)}) format("woff2");font-weight:${weight};font-style:${style};font-display:swap}`;
const FONT_CSS = [
  font("Geist", "@fontsource-variable/geist/files/geist-latin-wght-normal.woff2", "100 900"),
  font("Source Serif", "@fontsource-variable/source-serif-4/files/source-serif-4-latin-wght-normal.woff2", "200 900"),
  font("Source Serif", "@fontsource-variable/source-serif-4/files/source-serif-4-latin-wght-italic.woff2", "200 900", "italic"),
  font("Plex Mono", "@fontsource/ibm-plex-mono/files/ibm-plex-mono-latin-400-normal.woff2", 400),
  font("Plex Mono", "@fontsource/ibm-plex-mono/files/ibm-plex-mono-latin-500-normal.woff2", 500),
].join("");

// ---------- code setting ----------
const KW = new Set(["goal", "gives", "accept", "within", "agent", "reach", "waypoint", "after", "tool", "changes", "needs", "approval", "test", "for", "with", "given", "expect"]);
const UNITS = new Set(["steps", "minutes", "tokens"]);
const TYPES = new Set(["Text", "Incident"]);
function speech(body) {
  // a question put to the agent: serif, with {names} kept in the code face
  return body.split(/(\{[^}]*\})/).map((p) => (p.startsWith("{") ? `<span class="sp-var">${esc(p)}</span>` : esc(p))).join("");
}
function lineHtml(raw) {
  const indent = raw.match(/^ */)[0].length;
  const text = raw.slice(indent);
  const isWaypoint = /^waypoint\b/.test(text);
  let out = "", m;
  const re = /("(?:[^"\\]|\\.)*")|(\d+)|([A-Za-z_][\w-]*)|(\s+)|([^\sA-Za-z_\d"]+)/g;
  while ((m = re.exec(text))) {
    if (m[1]) {
      const body = m[1].slice(1, -1);
      if (isWaypoint) out += `<span class="speech"><span class="q">"</span>${speech(body)}<span class="q">"</span></span>`;
      else out += `<span class="str">${esc(m[1])}</span>`;
    } else if (m[2]) out += `<span class="num">${m[2]}</span>`;
    else if (m[3]) {
      const w = m[3];
      out += KW.has(w) ? `<span class="kw">${w}</span>` : UNITS.has(w) ? `<span class="unit">${w}</span>` : TYPES.has(w) ? `<span class="ty">${w}</span>` : esc(w);
    } else out += esc(m[0]);
  }
  return `<span class="ln" style="--i:${indent}">${out || " "}</span>`;
}
function codeBlock(file, label) {
  const src = read(join("../samples", file)).replace(/\n$/, "");
  const lines = src.split("\n");
  return `<figure class="code" aria-label="${label}"><figcaption class="code-cap"><span>${file}</span><span>${lines.length} lines</span></figcaption><pre><code>${lines.map(lineHtml).join("")}</code></pre></figure>`;
}

// ---------- the rigs ----------
// A callout is a balloon at [x, y] in the drawing's viewBox, a leader from its centre to the part,
// and a name beside it (left or right of the balloon). Names hide on phones; the legend lists them.
const callout = (anchor, n, name, [lx, ly], side, alt) => ({ anchor, n, name, lx, ly, side, alt });
const DETAILS = { A: { at: [-203, -22, 32], r: 36, name: "Recording", tag: 1.2 }, B: { at: [198, 0, 22], r: 34, name: "Limits", tag: 0.72 } };
function rigFigure({ id, width, height, azimuth, elevation, label, callouts = [], variant, details = false }) {
  const P = fit(width, height, { azimuth, elevation, pad: 14 });
  const { body, anchors } = drawRig(P, { id, rec: REC });
  const leaders = [], labels = [];
  for (const c of callouts) {
    if (c.anchor === "agent") leaders.push(`<path class="leader" data-leader="agent" data-from="${c.lx},${c.ly}" d=""/><circle class="leader-dot" data-leaderdot="agent" r="2.1"/>`);
    else {
      const [ax, ay] = anchors[c.anchor];
      leaders.push(`<path class="leader" d="M${c.lx} ${c.ly}L${ax.toFixed(1)} ${ay.toFixed(1)}"/><circle class="leader-dot" cx="${ax.toFixed(1)}" cy="${ay.toFixed(1)}" r="2.1"/>`);
    }
    const name = c.alt ? `<span class="on">${c.name}</span><span class="off">${c.alt}</span>` : `<span>${c.name}</span>`;
    labels.push(`<span class="callout" data-k="${c.anchor}" data-side="${c.side}" style="left:${(c.lx / width * 100).toFixed(2)}%;top:${(c.ly / height * 100).toFixed(2)}%"><b>${c.n}</b>${name}</span>`);
  }
  // detail circles: drawn in phantom line on the main view, magnified beside it
  const marks = [], views = [];
  if (details) for (const [letter, d] of Object.entries(DETAILS)) {
    const [cx, cy] = k.iso(d.at, P), R = d.r * P.scale;
    marks.push(`<circle class="detail-ring" cx="${cx.toFixed(1)}" cy="${cy.toFixed(1)}" r="${R.toFixed(1)}"/>`);
    const a = Math.PI * d.tag, lx = cx + Math.cos(a) * R, ly = cy - Math.sin(a) * R;
    labels.push(`<span class="callout detail-tag" style="left:${(lx / width * 100).toFixed(2)}%;top:${(ly / height * 100).toFixed(2)}%"><b>${letter}</b></span>`);
    const artId = `art-${id}-${variant}`, clip = `clip-${id}-${variant}-${letter}`;
    views.push(`<figure class="detail"><svg class="iso-svg" viewBox="${(cx - R).toFixed(1)} ${(cy - R).toFixed(1)} ${(2 * R).toFixed(1)} ${(2 * R).toFixed(1)}" role="img" aria-label="Detail ${letter}: the ${d.name.toLowerCase()}, magnified"><defs><clipPath id="${clip}"><circle cx="${cx.toFixed(1)}" cy="${cy.toFixed(1)}" r="${(R - 0.5).toFixed(1)}"/></clipPath></defs><circle class="detail-ground" cx="${cx.toFixed(1)}" cy="${cy.toFixed(1)}" r="${R.toFixed(1)}"/><g clip-path="url(#${clip})"><use href="#${artId}"/></g><circle class="detail-frame" cx="${cx.toFixed(1)}" cy="${cy.toFixed(1)}" r="${(R - 0.5).toFixed(1)}"/></svg><figcaption><b>${letter}</b>${d.name}</figcaption></figure>`);
  }
  const svg = `<svg class="rig iso-svg" viewBox="0 0 ${width} ${height}" role="img" aria-label="${label}"><g class="rigart" id="art-${id}-${variant}">${body}</g><g class="leaders">${marks.join("")}${leaders.join("")}</g></svg>`;
  return { html: `<div class="rigwrap v-${variant}" data-rig="${id}" data-p='${JSON.stringify(P)}'>${svg}<div class="callouts" aria-hidden="true">${labels.join("")}</div></div>`, details: views.length ? `<div class="details v-${variant}">${views.join("")}</div>` : "" };
}

const RIG_LABEL = "An isometric drawing of a test rig on a bench. A probe on a gantry visits three document blocks and three waypoint pins, and finally lands in a nest on a goal fixture whose two gauges read steps and tokens. A drum on the left turns one notch for every recorded event and carries a mark for each one; a refused answer leaves a red mark. A kill switch sits at the front left.";
const HERO_LABEL = RIG_LABEL + " In this loop the run is killed partway through; the drum rewinds, the probe replays what was recorded, then carries on to the same reading.";
const FIG3_LABEL = RIG_LABEL + " Use the button beside the drawing to kill the run and restart it.";
const NAMES = { goal: "Goal", waypoint: "Waypoint", tool: "Tool, behind its guard", recording: "Recording", agent: "Agent", power: "Kill switch", gauges: "Limits" };

const hero = [
  rigFigure({ id: "hero", variant: "wide", width: 1000, height: 470, azimuth: 58, elevation: 30, label: HERO_LABEL,
    callouts: [
      callout("recording", "04", NAMES.recording, [60, 26], "left"),
      callout("agent", "05", NAMES.agent, [360, 22], "right"),
      callout("waypoint", "02", NAMES.waypoint, [560, 40], "right"),
      callout("tool", "03", NAMES.tool, [740, 120], "right"),
      callout("goal", "01", NAMES.goal, [930, 210], "left"),
      callout("gauges", "07", NAMES.gauges, [930, 440], "left"),
      callout("power", "06", NAMES.power, [40, 340], "left", "Killed"),
    ] }),
  rigFigure({ id: "hero", variant: "narrow", width: 600, height: 500, azimuth: 34, elevation: 32, label: HERO_LABEL,
    callouts: [
      callout("recording", "04", NAMES.recording, [40, 34], "right"),
      callout("agent", "05", NAMES.agent, [290, 28], "right"),
      callout("waypoint", "02", NAMES.waypoint, [380, 110], "right"),
      callout("tool", "03", NAMES.tool, [555, 220], "left"),
      callout("goal", "01", NAMES.goal, [570, 300], "left"),
      callout("gauges", "07", NAMES.gauges, [540, 470], "left"),
      callout("power", "06", NAMES.power, [30, 290], "right", "Killed"),
    ] }),
].map((f) => f.html).join("");
const legendOf = (items) => `<ul class="legend-m">${items.map(([n, k]) => `<li><b>${n}</b>${NAMES[k]}</li>`).join("")}</ul>`;
const legend = legendOf([["01", "goal"], ["02", "waypoint"], ["03", "tool"], ["04", "recording"], ["05", "agent"], ["06", "power"], ["07", "gauges"]]);
const fig3Parts = [
  rigFigure({ id: "fig3", variant: "wide", width: 1000, height: 620, azimuth: 46, elevation: 33, label: FIG3_LABEL, details: true,
    callouts: [
      callout("recording", "04", NAMES.recording, [40, 30], "left"),
      callout("power", "06", NAMES.power, [30, 340], "left", "Killed"),
      callout("gauges", "07", NAMES.gauges, [900, 580], "left"),
    ] }),
  rigFigure({ id: "fig3", variant: "narrow", width: 600, height: 500, azimuth: 34, elevation: 32, label: FIG3_LABEL, details: true,
    callouts: [
      callout("recording", "04", NAMES.recording, [40, 34], "right"),
      callout("power", "06", NAMES.power, [30, 290], "right", "Killed"),
      callout("gauges", "07", NAMES.gauges, [540, 470], "left"),
    ] }),
];
const fig3 = fig3Parts.map((f) => f.html).join("");
const fig3Details = fig3Parts.map((f) => f.details).join("");

// ---------- page ----------
const RUNTIME = [read("kit/iso-kit.mjs"), `const REC = ${JSON.stringify(REC)};`, read("model.mjs"), read("dyn.mjs"), read("live.js")]
  .map((s) => s.replace(/^import .*$/gm, "").replace(/^export /gm, ""))
  .join("\n");

const ARROW_L = `<svg viewBox="0 0 16 12" aria-hidden="true"><path class="ext" d="M0.75 0V12"/><path class="head" d="M1 6 15 3.6V8.4Z"/></svg>`;
const ARROW_R = `<svg viewBox="0 0 16 12" aria-hidden="true"><path class="ext" d="M15.25 0V12"/><path class="head" d="M15 6 1 3.6V8.4Z"/></svg>`;
const answer = (t) => `<p class="answer"><span class="answer-text">${t}</span><span class="dim" aria-hidden="true">${ARROW_L}<i></i>${ARROW_R}</span></p>`;
const head = (n, title, id) => `<header class="sec-head"><span class="balloon" aria-hidden="true">${n}</span><h2 id="${id}">${title}</h2></header>`;
const limit = (tag, html) => `<p class="limit"><span class="tag"><svg viewBox="0 0 12 11" aria-hidden="true"><path d="M6 1 11 10H1Z"/></svg>${tag}</span> ${html}</p>`;

const RESULT = REC.results.map((r) => `${r.field} ${r.value}`).join(" · ");
const CSS = read("page.css");

const page = `<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<title>Tacit: goals as code for AI agents</title>
<style>${FONT_CSS}${k.ISO_CSS}${CSS}</style></head>
<body class="iso" data-theme="light">
<div class="sheet">
<a class="skip" href="#s3">Skip to the run you can kill</a>

<section class="opening" aria-labelledby="t">
  <div class="opening-text">
    <p class="sheet-mark" aria-hidden="true"><span>TCT</span><span>Sheet 1</span></p>
    <h1 id="t">Tacit</h1>
    <p class="tagline">Goals as code for AI agents.</p>
    <p class="lead">People write the goal, and what counts as reaching it. An agent finds the way. Tacit holds the agent to the goal, records every step, and carries on after a crash.</p>
    <p class="status-note"><em>A working prototype.</em></p>
  </div>
  <figure class="hero">
    <figcaption class="fig-corner"><span>Fig. 1</span><span class="fc-r">The rig, running · illustration <button type="button" class="pause" data-act="pause" aria-pressed="false">Pause</button></span></figcaption>
    ${hero}
    ${legend}
  </figure>
</section>

<section class="sec" aria-labelledby="s1">
  ${head("1", "Why should a harness be code?", "s1")}
  <div class="sec-body">
    <p class="claim">Because today the goal lives in a prompt, and only the model reads it.</p>
    <p>Most agent harnesses are a loop around a model. The goal is a paragraph of text. Whether it was reached is the model's word. If the process dies, the work dies with it. And nothing can be tested without calling the model.</p>
    <p>Tacit makes each of those a part of the program:</p>
    <table class="bom">
      <thead><tr><th scope="col">Item</th><th scope="col">Part</th><th scope="col">What it is</th></tr></thead>
      <tbody>
        <tr><td class="bom-n">01</td><th scope="row">A goal</th><td>what people want, the checks they accept, and how much it may cost. Agents cannot change it.</td></tr>
        <tr><td class="bom-n">02</td><th scope="row">A waypoint</th><td>a place on the way. The agent chooses how to get there.</td></tr>
        <tr><td class="bom-n">03</td><th scope="row">A tool</th><td>something the agent may do, and what it is allowed to change.</td></tr>
        <tr><td class="bom-n">04</td><th scope="row">A recording</th><td>every answer and every change, written down as the run goes.</td></tr>
      </tbody>
    </table>
    ${answer("The program decides when the work is done. Never the model.")}
  </div>
</section>

<section class="sec" aria-labelledby="s2">
  ${head("2", "A goal is a structure", "s2")}
  <div class="sec-body wide">
    <div class="annotated">
      ${codeBlock("goal.tac", "The goal and the agent, in Tacit")}
      <div class="notes">
        <p class="note n-goal"><span class="note-n">A</span><span><code>diagnosed</code> is the goal, and people wrote it. It says what they get back, the four checks they accept, and the limits of the run.</span></p>
        <p class="note n-agent"><span class="note-n">B</span><span><code>diagnose</code> is the way. Each waypoint is only a question. The agent chooses what to read, and in what order.</span></p>
      </div>
    </div>
    <p class="refuse"><span class="signal-dot" aria-hidden="true"></span>A wrong answer is refused the moment it can be checked. An agent can make its way stricter, never easier.</p>
    ${answer("The finish cannot be moved.")}
  </div>
</section>

<section class="sec s3" aria-labelledby="s3">
  ${head("3", "Stop anywhere, carry on", "s3")}
  <div class="sec-body">
    <p class="claim">A run can be killed at any moment and carried on, with nothing lost.</p>
    <p>The recording is the state. Carrying on means replaying it with no model, putting the files back as they were, and picking up where it stopped. Each answer is written down the moment it arrives.</p>
  </div>
  <figure class="fig3" data-power="on">
    <figcaption class="fig-corner"><span>Fig. 3</span><span>An illustration of how resuming works</span></figcaption>
    <div class="fig3-grid">
    <div class="fig3-draw">${fig3}${legendOf([["04", "recording"], ["06", "power"], ["07", "gauges"]])}</div>
    <div class="console">
      <div class="controls">
        <button type="button" class="plug" data-act="power" data-state="on">Kill the run</button>
        <button type="button" class="plug again" data-act="again" hidden>Run it again</button>
        <p class="state" data-status aria-hidden="true">Running</p>
      </div>
      <table class="readings">
        <caption class="vh">Readings of this run beside a run that was never stopped</caption>
        <thead><tr><th scope="col"></th><th scope="col">Events</th><th scope="col">Steps</th><th scope="col">Tokens</th></tr></thead>
        <tbody>
          <tr class="ref"><th scope="row">Never stopped</th><td>${REC.events.length}</td><td>${REC.final.steps}</td><td>${REC.final.tokens.toLocaleString("en-GB")}</td></tr>
          <tr class="live"><th scope="row">This run</th><td data-cell="events">0</td><td data-cell="steps">0</td><td data-cell="tokens">–</td></tr>
        </tbody>
      </table>
      <p class="event"><span class="event-l">Last event on the drum</span><code data-event>nothing recorded yet</code></p>
      <p class="same" data-same hidden></p>
      ${fig3Details}
      <p class="vh" aria-live="polite" data-say></p>
    </div>
    </div>
    <p class="fig-note">The events, ids, steps and tokens are those of a real recording of <code>goal.tac</code>, made with a stand-in model that gives fixed replies: ${REC.events.length} events, two answers refused (red marks), then ${RESULT}; the goal reached in ${REC.final.steps} of ${LIMITS.steps} steps and ${REC.final.tokens.toLocaleString("en-GB")} of ${LIMITS.tokens.toLocaleString("en-GB")} tokens. The recording gives tokens for the whole run only, so that gauge moves at the end. The bench, the motion and the timing are the drawing's. Kill the run at any moment, as often as you like: the drum keeps every event already written, and on restart the probe replays them with no model. Only a turn whose answer had not arrived is asked again. The switch kills the process; loss of power is not tested yet.</p>
  </figure>
  <div class="sec-body">
    <p class="tested"><span class="tag ok">What we tested.</span> Four programs were stopped at 200 random moments: 140 kills of the whole process, some inside a tool and some while carrying on from an earlier kill, and 60 recordings cut off in the middle of a write. All 200 ended with the same recording and the same files as a run that nobody stopped.</p>
    ${limit("Not tested yet:", "loss of power, tools that reach outside the workspace, and a program that was changed between the stop and the restart.")}
    ${answer("Long work is as reliable as its recording, not its machine.")}
  </div>
</section>

<section class="sec" aria-labelledby="s4">
  ${head("4", "Test every part, without a model", "s4")}
  <div class="sec-body">
    ${codeBlock("test.tac", "A test of the goal, in Tacit")}
    <ol class="gn">
      <li><b>A goal alone.</b> Give it a state of the world and some answers. It says reached or refused, with no model and no agent.</li>
      <li><b>A whole run, scripted.</b> Every reply the model would give is written in the test.</li>
      <li><b>Checks are attacked.</b> <code>tacit audit</code> deletes each check in turn and asks whether any test notices. <code>tacit break</code> looks for wrong answers that get through.</li>
      <li><b>Any run replays exactly,</b> with no model, years later.</li>
    </ol>
    ${answer("If a part can only be tested with a model, it is only tested by luck.")}
  </div>
</section>

<section class="sec" aria-labelledby="s5">
  ${head("5", "Nothing changes the world without saying so", "s5")}
  <div class="sec-body">
    ${codeBlock("tools.tac", "Three tools, in Tacit")}
    <p>Each tool says beforehand what it may change, and runs in a sandbox that holds it to that. A tool that needs approval waits for a person. This is also what makes carrying on safe: the workspace can be put back exactly.</p>
    ${limit("Today a tool can change only files in its workspace.", "Reaching outside is where restarting gets hard, and it is next.")}
  </div>
</section>

<section class="sec" aria-labelledby="s6">
  ${head("6", "Where it is heading", "s6")}
  <div class="sec-body">
    <table class="revs">
      <thead><tr><th scope="col">Rev</th><th scope="col">When</th><th scope="col">What</th></tr></thead>
      <tbody>
        <tr class="built"><td class="rev-n">A</td><th scope="row">Now: one agent, one goal.</th><td>Goals are structures with checks and limits, tested alone. A run survives a kill.</td></tr>
        <tr class="planned"><td class="rev-n">B</td><th scope="row">Next: time and waiting.</th><td>A run that waits for a person or a date, and still carries on after a restart. Time is recorded like any other uncertain thing.</td></tr>
        <tr class="planned"><td class="rev-n">C</td><th scope="row">Then: tools that reach outside.</th><td>Each says what it is about to do before doing it, so a restart never does it twice.</td></tr>
        <tr class="planned"><td class="rev-n">D</td><th scope="row">Later: goals that rest on goals.</th><td>Long work split into goals that people own, each with its own checks and limits.</td></tr>
      </tbody>
    </table>
    <p class="status-line"><em>Tacit is a working prototype. "Now" is built, and tested on small programs. Everything from "Next" on is where it is going, not where it is.</em></p>
  </div>
</section>

<section class="sec" aria-labelledby="s7">
  ${head("7", "What it stands on", "s7")}
  <div class="sec-body">
    <p class="claim">If one of these goes, the rest cannot be trusted.</p>
    <ol class="principles">
      <li class="heavy">The program decides arrival, never the model.</li>
      <li class="heavy">A goal is a structure that people own. The finish cannot be moved.</li>
      <li class="heavy">Everything uncertain is recorded, and the recording is the state.</li>
      <li class="heavy">A run can stop anywhere and carry on.</li>
      <li>Every answer remembers what it rests on.</li>
      <li>Nothing changes the world without saying so beforehand.</li>
      <li>Every part can be tested alone, with no model.</li>
      <li>Checks are attacked from both sides: wrong answers that pass, right ones that are refused.</li>
      <li>Limits are part of the goal, and running out is an outcome.</li>
      <li>No agent can change the kernel.</li>
    </ol>
  </div>
</section>

<footer class="titleblock">
  <div class="tb-cell tb-name"><span class="tb-l" aria-hidden="true">Title</span><span class="tb-big">Tacit</span></div>
  <div class="tb-cell tb-line"><span class="tb-l" aria-hidden="true">Sheet</span><span>Tacit · 2026 · a working prototype</span></div>
  <div class="tb-cell tb-mark" aria-hidden="true"><svg viewBox="0 0 64 40"><circle cx="20" cy="20" r="9"/><circle cx="20" cy="20" r="4"/><path d="M34 11h26M34 29h26M34 11l26 18"/><path d="M4 20h32M20 4v32" class="cl"/></svg></div>
</footer>
</div>
<script type="module">${RUNTIME.replace(/<\/(script)/gi, "<\\/$1")}</script>
</body></html>`;

writeFileSync(join(HERE, "index.html"), page);
console.log("wrote index.html", (page.length / 1024).toFixed(0) + " KB");
