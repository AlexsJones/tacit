// node audit-rig.mjs → the anatomy kit's audit on the rig, for every camera the page uses and for
// the gantry at every place the run takes it. Checks: painter's order (every overlapping pair of
// solids ray-cast for true depth against the order they are drawn in), support (every solid
// connected to the bench) and sinking (no solid sunk into another). Exits 1 on any problem.
import { readFileSync } from "node:fs";
import * as A from "./kit/audit.mjs";
import { fit, drawRig, TIP_REST } from "./rig.mjs";
import { parseRecording, useRecording, SPOTS, TOUCH } from "./model.mjs";
import { VIEWS } from "./views.mjs";

const REC = parseRecording(readFileSync(new URL("../samples/recording.txt", import.meta.url), "utf8"));
useRecording(REC);
const ownerOf = (part) => (part.startsWith("gantry.head") ? "gantry.head" : part.startsWith("recorder") ? "recorder" : part);

// gantry poses: home, every spot (probe up and probe down), halfway between consecutive spots
const route = ["home", ...REC.events.map((e) => e.at)].filter((s, i, a) => i === 0 || s !== a[i - 1]);
const poses = [{ name: "home", hx: SPOTS.home[0], hy: SPOTS.home[1], tip: TIP_REST }];
for (let i = 1; i < route.length; i++) {
  const [a, b] = [SPOTS[route[i - 1]], SPOTS[route[i]]];
  poses.push({ name: `${route[i - 1]}>${route[i]}`, hx: (a[0] + b[0]) / 2, hy: (a[1] + b[1]) / 2, tip: TIP_REST });
  poses.push({ name: `${route[i]} down`, hx: b[0], hy: b[1], tip: TOUCH[route[i]] });
}

let problems = 0;
const flags = process.argv.slice(2);
const only = flags.filter((f) => !f.startsWith("-"));
const quick = flags.includes("--quick");
for (const view of VIEWS.filter((v) => !only.length || only.includes(v.key))) {
  const P = fit(view.width, view.height, view);
  for (const pose of quick ? poses.slice(0, 1) : poses) {
    const R = A.recorder(P);
    const audit = {
      shape: (kind, args) => (kind === "slab" ? A.slab(args[0], args[1], args[2], {}, args[3]) : A.cylinder(...args)),
      put(part, svg, shape, off) {
        const sh = A.moved(shape, off);
        const name = R.nameFor(part);
        Object.assign(sh, { name, owner: ownerOf(part), ground: part === "stand.bench" });
        R.solid(sh);
        R.put({ key: R.items.length, name, shapes: [sh], svg });
      },
    };
    drawRig(P, { rec: REC, audit, pose });
    // One pair is excused: the probe's shaft runs up through the gland into the head body. Taken
    // alone, the shaft above the gland is in front of the gland's top face, but that face and that
    // stretch of shaft are both inside the head body, which is drawn after both and hides them.
    const inside = (x, y) => x.name === "gantry.head" && y.name === "gantry.head.plunger#2";
    const skip = (a, b) => inside(a, b) || inside(b, a);
    const overlaps = A.overlapsOf(R.items, P, { states: [0], skip });
    const depth = A.depthOrder(R.items, P, { overlaps, rest: [0] });
    const held = A.supports(R.solids, [], {});
    const bad = depth.problems.length + held.loose.length + held.sunk.length;
    problems += bad;
    if (bad || process.argv.includes("-v")) {
      console.log(`${view.key} @ ${pose.name}: ${R.items.length} solids, ${overlaps.pairs.length} overlaps · depth ${depth.problems.length} · loose ${held.loose.length} · sunk ${held.sunk.length}`);
      for (const p of depth.problems) console.log(`  depth: ${p.back} is drawn after ${p.front} but is behind it (${p.area.toFixed(1)} px², at ${p.at?.map((v) => v.toFixed(0))})`);
      for (const n of held.loose) console.log(`  loose: ${n}`);
      for (const s of held.sunk) console.log(`  sunk: ${s.a} × ${s.b} by ${s.depth.toFixed(2)}`);
    }
  }
  console.log(`${view.key}: ${poses.length} poses checked`);
}
console.log(problems ? `audit failed: ${problems} problems` : "audit passed");
if (problems) process.exitCode = 1;
