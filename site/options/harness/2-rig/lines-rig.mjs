// nice -n 15 node lines-rig.mjs [out-dir] → the anatomy kit's line-end check (scripts/line-ends.mjs,
// copied to kit/) on every rig drawing, at desktop and phone widths, in software-rendered Chrome.
// Every texture line must end on a stroke, a dot or an outline. Exits 1 if any end floats.
import { createRequire } from "node:module";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { writeFileSync } from "node:fs";
import { LINE_ENDS } from "./kit/line-ends.mjs";
const require = createRequire("/home/axjns/Code/tacit/site/options/live/package.json");
const puppeteer = require("puppeteer-core");
const HERE = dirname(fileURLToPath(import.meta.url));
const out = process.argv[2];
const args = ["--disable-gpu", "--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--disable-webgl", "--disable-3d-apis", "--no-first-run", "--hide-scrollbars"];
const browser = await puppeteer.launch({ executablePath: "/usr/bin/google-chrome", headless: "new", args });
let failed = 0;
try {
  for (const [w, h] of [[1440, 900], [390, 844]]) {
    const page = await browser.newPage();
    await page.setViewport({ width: w, height: h });
    await page.emulateMediaFeatures([{ name: "prefers-reduced-motion", value: "reduce" }]);
    await page.goto("file://" + join(HERE, "index.html"), { waitUntil: "load" });
    await new Promise((r) => setTimeout(r, 500));
    for (const sel of [".hero .rigwrap", ".fig3 .rigwrap"]) {
      const target = `${sel}:not([style*="none"])`;
      const ok = await page.evaluate((s) => [...document.querySelectorAll(s)].some((e) => e.getClientRects().length), sel);
      if (!ok) continue;
      await page.evaluate((s) => { for (const e of document.querySelectorAll(s)) if (!e.getClientRects().length) e.remove(); }, sel);
      await page.$eval(sel, (e) => e.scrollIntoView());
      const result = await page.evaluate(`(${LINE_ENDS})(${JSON.stringify({ select: sel + " svg.rig", show: Boolean(out) })})`);
      console.log(`${w} ${sel}: line ends: ${result.problems.length} of ${result.ends} ends on ${result.lines} lines float`);
      for (const p of result.problems.slice(0, 40)) console.log(`  ${p.what} ${p.end} ${p.gap == null ? "nothing nearby" : p.gap.toFixed(2) + " px"} at ${p.at.join(",")} len ${p.length} d ${p.d}`);
      failed += result.problems.length;
      if (out && result.problems.length) {
        const el = await page.$(sel);
        await el.screenshot({ path: join(out, `lines-${w}-${sel.includes("hero") ? "hero" : "fig3"}.png`) });
      }
      await page.evaluate(() => (document.querySelector("[data-line-ends]") || { remove() {} }).remove());
    }
    await page.close();
  }
} finally {
  await browser.close();
}
console.log(failed ? `line check failed: ${failed}` : "line check passed");
if (failed) process.exitCode = 1;
