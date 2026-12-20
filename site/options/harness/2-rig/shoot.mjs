// nice -n 15 node shoot.mjs [out-dir] [--reduced] [--only=sel]
// Software-rendered headless Chrome: screenshots of every section at 1440x900, 768x1000, 390x844 and 360x780,
// console errors, and a few checks. One browser, always closed.
import { createRequire } from "node:module";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { mkdirSync } from "node:fs";
const require = createRequire("/home/axjns/Code/tacit/site/options/live/package.json");
const puppeteer = require("puppeteer-core");

const HERE = dirname(fileURLToPath(import.meta.url));
const out = process.argv[2] && !process.argv[2].startsWith("--") ? process.argv[2] : join(HERE, "shots");
const reduced = process.argv.includes("--reduced");
mkdirSync(out, { recursive: true });
const args = ["--disable-gpu", "--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--disable-webgl", "--disable-3d-apis", "--no-first-run", "--no-default-browser-check", "--hide-scrollbars"];
const browser = await puppeteer.launch({ executablePath: "/usr/bin/google-chrome", headless: "new", args, protocolTimeout: 120000 });
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
try {
  for (const [w, h, tag] of [[1440, 900, "d"], [768, 1000, "t"], [390, 844, "m"], [360, 780, "s"]]) {
    const page = await browser.newPage();
    const errors = [];
    page.on("console", (m) => { if (m.type() === "error") errors.push(m.text()); });
    page.on("pageerror", (e) => errors.push(String(e)));
    page.on("request", (r) => { if (!r.url().startsWith("file:") && !r.url().startsWith("data:")) errors.push("REQUEST " + r.url()); });
    await page.setViewport({ width: w, height: h, deviceScaleFactor: 1 });
    if (reduced) await page.emulateMediaFeatures([{ name: "prefers-reduced-motion", value: "reduce" }]);
    await page.goto("file://" + join(HERE, "index.html"), { waitUntil: "load" });
    await sleep(600);
    const sw = await page.evaluate(() => document.documentElement.scrollWidth);
    if (sw > w) errors.push(`horizontal overflow: ${sw} > ${w}`);
    const sel = ["section.opening", ...Array.from({ length: 7 }, (_, i) => `section:has(#s${i + 1})`), "footer.titleblock"];
    let i = 0;
    for (const s of sel) {
      const el = await page.$(s);
      if (!el) { errors.push("missing " + s); continue; }
      await el.scrollIntoView();
      await sleep(s.includes("s3") ? 2500 : s.includes("opening") ? 3000 : 250);
      await el.screenshot({ path: join(out, `${tag}-${String(i++).padStart(2, "0")}${reduced ? "-rm" : ""}.png`) });
    }
    if (!reduced) {
      // section 3: pull the plug in flight, then restore, then watch it finish
      const fig = await page.$(".fig3");
      await fig.scrollIntoView();
      await page.evaluate(() => window.scrollBy(0, -40));
      await sleep(4200);
      await page.click("[data-act='power']");
      await sleep(500);
      await fig.screenshot({ path: join(out, `${tag}-fig3-off.png`) });
      await page.click("[data-act='power']");
      await sleep(1700);
      await fig.screenshot({ path: join(out, `${tag}-fig3-replay.png`) });
      await sleep(22000);
      await fig.screenshot({ path: join(out, `${tag}-fig3-done.png`) });
      const rows = await page.evaluate(() => [...document.querySelectorAll(".readings tbody tr")].map((r) => r.innerText.replace(/\s+/g, " ")));
      console.log(tag, "readings:", rows.join(" | "), "|", await page.evaluate(() => document.querySelector("[data-same]").textContent));
    }
    console.log(tag, w, "errors:", errors.length ? errors : "none");
    await page.close();
  }
} finally {
  await browser.close();
}
