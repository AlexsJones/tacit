// nice -n 15 node language.mjs → language.png: the design language on one sheet, made from the
// page itself (its fonts, CSS and real pieces cloned out of index.html) in headless Chrome.
import { createRequire } from "node:module";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
const require = createRequire("/home/axjns/Code/tacit/site/options/live/package.json");
const puppeteer = require("puppeteer-core");
const HERE = dirname(fileURLToPath(import.meta.url));
const args = ["--disable-gpu", "--use-angle=swiftshader", "--disable-webgl", "--disable-3d-apis", "--no-first-run", "--hide-scrollbars"];
const browser = await puppeteer.launch({ executablePath: "/usr/bin/google-chrome", headless: "new", args });
try {
  const page = await browser.newPage();
  await page.setViewport({ width: 1600, height: 1000, deviceScaleFactor: 1 });
  await page.emulateMediaFeatures([{ name: "prefers-reduced-motion", value: "reduce" }]);
  await page.goto("file://" + join(HERE, "index.html"), { waitUntil: "load" });
  await new Promise((r) => setTimeout(r, 600));
  await page.evaluate(() => {
    const $ = (s) => document.querySelector(s);
    const take = (s) => $(s).cloneNode(true);
    const sheet = document.createElement("div");
    sheet.className = "lang";
    const css = document.createElement("style");
    css.textContent = `
      body{margin:0}.sheet{display:none}
      .lang{padding:48px 56px;width:1600px;box-sizing:border-box;display:grid;grid-template-columns:1fr 1fr 1fr;gap:36px 48px;border:1px solid var(--rule);background:var(--film)}
      .lang h3{grid-column:1/-1;margin:0;display:flex;justify-content:space-between;align-items:baseline;border-bottom:1px solid var(--ink);padding-bottom:12px;font:600 44px/1 var(--sans);letter-spacing:-.03em}
      .lang h3 small{font:500 12px/1 var(--mono);letter-spacing:.12em;text-transform:uppercase;color:var(--ink-3)}
      .lab{font:500 11px/1 var(--mono);letter-spacing:.12em;text-transform:uppercase;color:var(--ink-3);margin:0 0 12px;padding-bottom:8px;border-bottom:1px solid var(--faint-rule)}
      .sw{display:grid;grid-template-columns:repeat(3,1fr);gap:10px}
      .sw div{font:500 11px/1.35 var(--mono);color:var(--ink-2)}
      .sw i{display:block;height:46px;border:1px solid var(--rule);margin-bottom:6px}
      .ty p{margin:0 0 10px}
      .t1{font:600 64px/.9 var(--sans);letter-spacing:-.045em}
      .t2{font:italic 400 24px/1.3 var(--serif)}
      .t3{font:400 18px/1.55 var(--serif)}
      .t4{font:500 12px/1 var(--mono);letter-spacing:.1em;text-transform:uppercase}
      .piece .code{margin:0}.piece .answer{margin:0!important}
      .piece .detail{width:220px}
      .sum{grid-column:1/-1;margin:0;padding-top:16px;border-top:1px solid var(--ink);font:italic 400 26px/1.35 var(--serif)}
      .rigcrop{grid-column:2/4;grid-row:2/4}
      .rigcrop .rigwrap{margin:0}
    `;
    document.head.appendChild(css);
    const col = (label, ...nodes) => { const d = document.createElement("div"); d.className = "piece"; const l = document.createElement("p"); l.className = "lab"; l.textContent = label; d.append(l, ...nodes); return d; };
    const h = document.createElement("h3"); h.innerHTML = "Tacit · the test rig <small>Design language · option 2</small>";
    const sw = document.createElement("div"); sw.className = "sw";
    for (const [n, v] of [["Film", "#e5e9e6"], ["Ink", "#171b1e"], ["Ink 2", "#3f474c"], ["Cast", "#bfc6c3"], ["Bright", "#f3f5f3"], ["Graphite", "#3a4247"], ["Rule", "#8f999b"], ["Grid", "#d3d9d5"], ["Signal: refused, limit", "#c4321c"]]) { const d = document.createElement("div"); d.innerHTML = `<i style="background:${v}"></i>${n}<br>${v}`; sw.append(d); }
    const ty = document.createElement("div"); ty.className = "ty";
    ty.innerHTML = `<p class="t1">Geist</p><p class="t4">Geist · headings, part names</p><p class="t2">Source Serif, for reading and for questions put to the agent</p><p class="t4">IBM Plex Mono · code, labels, part numbers</p>`;
    const hero = take(".hero .rigwrap.v-wide");
    const rigcrop = col("Fig. · isometric solids, callouts with leaders and balloons", hero); rigcrop.classList.add("rigcrop");
    const code = take("section:has(#s2) .code"); code.querySelectorAll(".ln").forEach((l, i) => { if (i < 9 || i > 13) l.remove(); });
    const answer = take("section:has(#s2) .answer");
    const limit = document.querySelectorAll("p.limit")[0].cloneNode(true); const limit2 = document.querySelectorAll("p.limit")[1].cloneNode(true);
    const detail = take(".details.v-wide .detail");
    const sum = document.createElement("p"); sum.className = "sum"; sum.textContent = "A technical sheet on drafting film: the harness drawn as a precise bench rig, labelled like an engineer's drawing, with one red for what is refused or not yet true.";
    sheet.append(h, col("Palette", sw), rigcrop, col("Type", ty), col("Code: questions to the agent read as speech", code), col("Answer line: a dimension", answer), col("Limit notes: as visible as the claims", limit, limit2), col("Detail view", detail), sum);
    document.body.prepend(sheet);
  });
  await new Promise((r) => setTimeout(r, 400));
  const el = await page.$(".lang");
  await el.screenshot({ path: join(HERE, "language.png") });
  console.log("wrote language.png");
} finally { await browser.close(); }
