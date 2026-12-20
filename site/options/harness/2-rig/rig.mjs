// The test rig, drawn as solids with the anatomy kit. One function draws it for any camera,
// so the opening and section 3 show the same machine from two sides.
import * as K from "./kit/iso-kit.mjs";
import { SPOTS, MARK_DEG } from "./model.mjs";
import { TIP_REST, DRUM, GAUGES, GAUGE, LEVER, drumMarks, drumIndex, needle, witness, lever, trace } from "./dyn.mjs";

export const PLATE = { x: -242, y: -92, w: 474, d: 186, r: 10 };
const PLATE_H = 14, FOOT_H = 6;
const RAIL_X = [-168, 170];
const RAILS = [-62, 62];
const BEAM_Z = 54, BEAM_T = 8;
const HEAD_Z = 34;


export function fit(width, height, { azimuth, elevation = 30, pad = 18 }) {
  return K.fitProjection(
    [...K.boxCorners(PLATE, -PLATE_H - FOOT_H, 0), [RAIL_X[0], RAILS[0], BEAM_Z + BEAM_T + 2], [RAIL_X[1], RAILS[1], BEAM_Z + BEAM_T], [RAIL_X[0], RAILS[1], BEAM_Z + BEAM_T], [DRUM.cx, DRUM.cy, 58]],
    width, height, { pad, azimuth, elevation },
  );
}

export { TIP_REST };
// `audit` (build time only) receives every solid as it is drawn, in painter's order, with its
// true shape, so the kit's audit can check the order and the contacts. `pose` places the gantry.
export function drawRig(P, { rec, audit = null, pose = null }) {
  const FINAL = { steps: rec.final.steps, tokens: rec.final.tokens };
  const LIMITS = { steps: rec.final.stepLimit, tokens: rec.final.tokenLimit };
  const [hx, hy] = pose ? [pose.hx, pose.hy] : SPOTS.home;
  const tip0 = pose ? pose.tip : TIP_REST;
  let part = "", off = [0, 0, 0], last = null;
  const k = audit ? { ...K,
    slabOf: (plan, z, h, P_, steps = 8, bevel = 0) => { last = audit.shape("slab", [plan, z, h, steps]); return K.slabOf(plan, z, h, P_, steps, bevel); },
    cylinder: (cx, cy, r, z, h, P_, steps = 32, bevel = 0) => { last = audit.shape("cylinder", [cx, cy, r, z, h]); return K.cylinder(cx, cy, r, z, h, P_, steps, bevel); },
  } : K;
  const at = (p) => k.iso(p, P);
  const S = (paths, o = {}) => { const svg = K.solidSvg(paths, o); if (audit && last) { audit.put(part, svg, last, off); last = null; } return svg; };
  const as = (name, offset = [0, 0, 0]) => { part = name; off = offset; };
  const L = (d, o = {}) => k.lineSvg(d, o);
  const D = (pts, o = {}) => k.dotsSvg(pts, o);
  const depth = ([x, y]) => k.depthOf([x, y, 0], P);
  const byDepth = (pts) => [...pts].sort((a, b) => depth(a) - depth(b));
  const g = (cls, body) => `<g class="${cls}">${body}</g>`;
  const screw = (x, y, z, r = 1.9) => L(k.ring(x, y, r, z, P, 14), { tone: "lo" }) + D([at([x, y, z])], { size: 0.5, tone: "hi" });

  // ---------- bench plate ----------
  function bench() {
    as("stand.bench");
    const o = [`<path class="iso-halo" d="${k.haloOf(PLATE, -PLATE_H - FOOT_H, PLATE_H, P)}"/>`];
    for (const [x, y] of byDepth(k.corners(PLATE, 26))) {
      o.push(S(k.cylinder(x, y, 9, -PLATE_H - FOOT_H, 2, P, 32), { tone: "mid" }));
      o.push(S(k.cylinder(x, y, 7, -PLATE_H - FOOT_H + 2, FOOT_H - 2, P, 32), { tone: "mid" }));
    }
    o.push(S(k.slabOf(PLATE, -PLATE_H, PLATE_H, P, 8, 1.6), { tone: "hi", inner: L(k.sideSeam(PLATE, -5, P, 8), { tone: "faint" }) }));
    o.push(L(k.planOutline(k.insetPlan(PLATE, 6), 0, P), { tone: "faint" }));
    for (const [x, y] of k.corners(PLATE, 13)) o.push(screw(x, y, 0, 2.4));
    // ruler strip along the front edge
    const strip = { x: -150, y: PLATE.y + PLATE.d - 13, w: 312, d: 7, r: 1 };
    o.push(S(k.slabOf(strip, 0, 0.7, P, 3), { tone: "mid", crease: "none" }));
    const t = k.topTicks(strip.x + 4, strip.x + strip.w - 4, 4, 5, strip.y, 0.7, [2.2, 4], P);
    o.push(L(t.minor, { tone: "lo" }), L(t.major, { tone: "mid", free: "end" }));
    o.push(D([at([strip.x + 2, strip.y + 3.5, 0.7]), at([strip.x + strip.w - 2, strip.y + 3.5, 0.7])], { size: 0.5 }));
    // label plate, front right
    const lp = { x: 180, y: 66, w: 42, d: 18, r: 1.5 };
    o.push(S(k.slabOf(lp, 0, 1, P, 4, 0.4), { tone: "mid" }));
    o.push(L(k.planOutline(k.insetPlan(lp, 1.8), 1, P, 4), { tone: "faint" }));
    o.push(L(k.lineOnTop([lp.x + 5, lp.y + 5.5], [lp.x + 30, lp.y + 5.5], 1, P), { tone: "mid", free: true }));
    o.push(L(k.lineOnTop([lp.x + 5, lp.y + 9.5], [lp.x + 36, lp.y + 9.5], 1, P), { tone: "lo", free: true }));
    o.push(L(k.lineOnTop([lp.x + 5, lp.y + 13], [lp.x + 22, lp.y + 13], 1, P), { tone: "lo", free: true }));
    o.push(D([at([lp.x + 3, lp.y + 3, 1]), at([lp.x + lp.w - 3, lp.y + lp.d - 3, 1])], { size: 0.45 }));
    return g("t-cast", o.join(""));
  }

  // ---------- rails and end stops ----------
  function rail(yc) {
    as("rail" + yc);
    const o = [];
    // end stops: the far one (-x) before the rail, the near one after it
    const stop = (x) => {
      o.push(S(k.slabOf({ x, y: yc - 7, w: 6, d: 14, r: 1.2 }, 0, 9, P, 3, 0.5), { tone: "mid" }));
      o.push(D([at([x + 3, yc - 4, 9]), at([x + 3, yc + 4, 9])], { size: 0.45 }));
    };
    stop(RAIL_X[0] - 6);
    o.push(S(k.slabOf({ x: RAIL_X[0], y: yc - 4, w: RAIL_X[1] - RAIL_X[0], d: 8, r: 1 }, 0, 4, P, 3, 0.5), { tone: "mid" }));
    o.push(L(k.lineOnTop([RAIL_X[0], yc], [RAIL_X[1], yc], 4, P), { tone: "faint" }));
    const bolts = [];
    for (let x = RAIL_X[0] + 12; x < RAIL_X[1] - 6; x += 28) bolts.push(at([x, yc - 2.2, 4]), at([x, yc + 2.2, 4]));
    o.push(D(bolts, { size: 0.42, tone: "mid" }));
    stop(RAIL_X[1]);
    return g("t-cast", o.join(""));
  }

  // ---------- gantry (built at x = 0) ----------
  function truck(yc) {
    as("gantry.truck" + yc, [hx, 0, 0]);
    const o = [];
    const plan = { x: -12, y: yc - 8, w: 24, d: 16, r: 2 };
    o.push(S(k.slabOf(plan, 4, 7, P, 4, 0.6), { tone: "mid", inner: L(k.sideSeam(plan, 7, P, 4), { tone: "faint" }) }));
    o.push(D([[-8, yc - 5], [8, yc - 5], [-8, yc + 5], [8, yc + 5]].map(([x, y]) => at([x, y, 11])), { size: 0.45, tone: "hi" }));
    // gusset foot, then the upright standing on it
    o.push(S(k.slabOf({ x: -8, y: yc - 6, w: 16, d: 12, r: 1.5 }, 11, 2.2, P, 3, 0.4), { tone: "mid" }));
    const up = { x: -5, y: yc - 4.5, w: 10, d: 9, r: 1.5 };
    o.push(S(k.slabOf(up, 13.2, BEAM_Z - 13.2, P, 4, 0.5), { tone: "mid", inner: L(k.sideSeam(up, 22, P, 4), { tone: "faint" }) + L(k.sideSeam(up, 44, P, 4), { tone: "faint" }) }));
    return g("t-cast", o.join(""));
  }
  function beam() {
    as("gantry.beam", [hx, 0, 0]);
    const o = [];
    const plan = { x: -7, y: -72, w: 14, d: 144, r: 2 };
    o.push(S(k.slabOf(plan, BEAM_Z, BEAM_T, P, 4, 0.8), { tone: "hi", inner: L(k.sideSeam(plan, BEAM_Z + 3, P, 4), { tone: "faint" }) }));
    const strip = { x: -5.5, y: -60, w: 5, d: 120, r: 0.8 };
    o.push(S(k.slabOf(strip, BEAM_Z + BEAM_T, 0.5, P, 3), { tone: "mid", crease: "none" }));
    const t = k.topTicks(-56, 56, 4, 5, strip.x, BEAM_Z + BEAM_T + 0.5, [1.6, 3], P, "y");
    o.push(L(t.minor, { tone: "lo" }), L(t.major, { tone: "mid", free: "end" }));
    for (const y of [-68, 68]) o.push(D([at([-3.5, y, BEAM_Z + BEAM_T]), at([3.5, y, BEAM_Z + BEAM_T])], { size: 0.5, tone: "hi" }));
    return g("t-bright", o.join(""));
  }
  function head() {
    as("gantry.head", [hx, hy, 0]);
    const o = [];
    const plan = { x: -10, y: -10, w: 20, d: 20, r: 2.5 };
    // bottom gland round the probe (under the body, so first)
    o.push(S(k.cylinder(0, 0, 4.4, HEAD_Z - 2.4, 2.4, P, 28), { tone: "hi", crease: "lo" }));
    // carriage shoes that grip the beam: the far one, the body, the near one
    const shoe = (y) => S(k.slabOf({ x: -8, y, w: 16, d: 2.5, r: 0.8 }, BEAM_Z - 5, 5, P, 2, 0.3), { tone: "hi" });
    o.push(shoe(-12.5));
    o.push(S(k.slabOf(plan, HEAD_Z, BEAM_Z - HEAD_Z, P, 5, 0.6), { tone: "hi", inner: L(k.sideSeam(plan, HEAD_Z + 4, P, 5), { tone: "lo" }) + L(k.sideSeam(plan, BEAM_Z - 3, P, 5), { tone: "lo" }) }));
    o.push(shoe(10));
    // a knurled adjuster on the +x face
    o.push(D([[10.2, -6, HEAD_Z + 8], [10.2, 6, HEAD_Z + 8], [10.2, -6, BEAM_Z - 7], [10.2, 6, BEAM_Z - 7]].map(at), { size: 0.5, tone: "hi" }));
    o.push(D([[-6, 10.2, HEAD_Z + 8], [6, 10.2, HEAD_Z + 8], [-6, 10.2, BEAM_Z - 7], [6, 10.2, BEAM_Z - 7]].map(at), { size: 0.5, tone: "hi" }));
    // vent slots on the +y face, closed outlines
    for (const dz of [0, 3]) {
      const z0 = HEAD_Z + 10 + dz, ring = [[-4, z0], [4, z0], [4, z0 + 1.2], [-4, z0 + 1.2]];
      o.push(L(pathOf3(ring.map(([x, z]) => [x, 10.05, z])), { tone: "lo" }));
    }
    return g("t-ink", o.join(""));
  }
  const pathOf3 = (pts) => k.pathOf(pts.map(at), true);
  function plunger() {
    as("gantry.head.plunger", [hx, hy, tip0]);
    const o = [];
    o.push(S(k.cylinder(0, 0, 2.6, 0, 2.6, P, 22, 0.3), { tone: "hi", lit: true }));
    o.push(S(k.cylinder(0, 0, 1.5, 2.6, 23.2, P, 18), { tone: "hi", crease: "none", lit: true }));
    return o.join("");
  }

  // ---------- recorder drum ----------
  function recorder() {
    as("recorder");
    const o = [];
    const base = { x: -236, y: -64, w: 60, d: 76, r: 4 };
    o.push(S(k.slabOf(base, 0, 10, P, 6, 1), { tone: "mid", inner: L(k.sideSeam(base, 4, P, 6), { tone: "faint" }) }));
    for (const [x, y] of k.corners(base, 5)) o.push(screw(x, y, 10, 1.7));
    o.push(S(k.cylinder(DRUM.cx, DRUM.cy, 17, 10, 4, P, 48, 0.5), { tone: "mid" }));
    return g("t-cast", o.join(""));
  }
  function drum() {
    as("recorder.drum");
    const { cx, cy, r } = DRUM;
    const o = [];
    o.push(S(k.cylinder(cx, cy, r, 14, 34, P, 72, 0), { tone: "hi", crease: "lo", inner: L(k.sideArc(cx, cy, r, DRUM.z0, P, 48) + k.sideArc(cx, cy, r, DRUM.z1, P, 48), { tone: "lo" }) + L(k.sideArc(cx, cy, r, 17, P, 48), { tone: "faint" }) }));
    o.push(S(k.cylinder(cx, cy, r + 1.5, 48, 3, P, 72, 0.6), { tone: "hi", crease: "lo" }));
    o.push(L(k.knurl(cx, cy, r + 1.5, 48, 51, 96, P, 0.3), { tone: "lo" }));
    o.push(L(k.ring(cx, cy, r - 1.2, DRUM.top, P, 72), { tone: "faint" }));
    const ticks = k.radialTicks(cx, cy, r - 1.2, 20, 5, DRUM.top, [1.2, 2.4], P);
    o.push(L(ticks.minor, { tone: "lo" }), L(ticks.major, { tone: "mid" }));
    // the index turns with the drum; it starts under the hub, which is drawn after it and hides the root.
    // (The line check measures the root to the hub outline at about 2 px when it points away from the
    // viewer; magnified, it meets the hub. Marked free at its start for that reason.)
    o.push(`<path class="iso-line drumindex" data-free="start" data-part="drumindex" d="${drumIndex(P, -MARK_DEG)}"/>`);
    o.push(S(k.cylinder(cx, cy, 7.5, DRUM.top, 3, P, 40, 0.4), { tone: "mid" }));
    o.push(S(k.cylinder(cx, cy, 2.6, DRUM.top + 3, 3.2, P, 20), { tone: "mid" }));
    o.push(D([0, 1, 2].map((i) => { const a = i * 2.094 + 0.5; return at([cx + Math.cos(a) * 5.2, cy + Math.sin(a) * 5.2, DRUM.top + 3]); }), { size: 0.45, tone: "hi" }));
    return g("t-bright", o.join(""));
  }
  function readHead() {
    as("recorder.readhead");
    const o = [];
    const px = -180, py = -54;
    o.push(S(k.cylinder(px, py, 4.5, 10, 2.5, P, 24), { tone: "mid" }));
    // post up to the arm, the arm out to the block, a collar on the arm over the post
    o.push(S(k.cylinder(px, py, 2.6, 12.5, 21.5, P, 20), { tone: "mid", crease: "none", inner: L(k.sideArc(px, py, 2.6, 24, P, 14), { tone: "faint" }) }));
    const arm = { x: px - 2, y: py - 2, w: 4, d: 28, r: 1 };
    o.push(S(k.slabOf(arm, 34, 3.5, P, 2, 0.4), { tone: "mid" }));
    o.push(S(k.cylinder(px, py, 3.2, 37.5, 2, P, 20), { tone: "mid" }));
    const blk = { x: px - 3, y: -31, w: 6, d: 10, r: 1 };
    o.push(S(k.slabOf(blk, 26, 12, P, 3, 0.4), { tone: "hi", lit: true }));
    o.push(D([at([blk.x + 3, blk.y + 2.5, 38]), at([blk.x + 3, blk.y + 7.5, 38])], { size: 0.45, tone: "hi" }));
    return g("t-cast", o.join(""));
  }

  // ---------- power switch ----------
  function power() {
    as("power");
    const o = [];
    const box = { x: -234, y: 66, w: 32, d: 22, r: 2 };
    o.push(S(k.slabOf(box, 0, 12, P, 4, 0.8), { tone: "mid", inner: L(k.sideSeam(box, 3, P, 4), { tone: "faint" }) }));
    for (const [x, y] of k.corners(box, 2.6)) o.push(D([at([x, y, 12])], { size: 0.45, tone: "hi" }));
    o.push(L(k.ring(LEVER.x, LEVER.y, 5.4, 12, P, 28), { tone: "faint" }));
    o.push(S(k.cylinder(LEVER.x, LEVER.y, 3.4, 12, 2, P, 24, 0.3), { tone: "mid" }));
    o.push(S(k.cylinder(-207, 72, 2.4, 12, 1.4, P, 20), { tone: "mid" }));
    o.push(`<path class="lamp" data-part="lamp" d="${k.ring(-207, 72, 1.6, 13.4, P, 20)}"/>`);
    return g("t-cast", o.join(""));
  }
  function cable() {
    // from the switch box, along the bench, to the recorder base
    return `<g class="t-cast">${k.wireSvg(at([-226, 66, 3]), at([-226, 12, 3]), { via: [at([-226, 60, 0.4]), at([-226, 18, 0.4])], tone: "mid", size: 1.3 })}</g>`;
  }

  // ---------- sources on the bench (files the agent may read) ----------
  function source(name) {
    as("source." + name);
    const [x, y] = SPOTS[name];
    const o = [];
    const plan = { x: x - 12, y: y - 9, w: 24, d: 18, r: 1.5 };
    o.push(S(k.slabOf(plan, 0, 5, P, 3, 0.5), { tone: "mid" }));
    const sheet = k.insetPlan(plan, 1.4);
    o.push(S(k.slabOf(sheet, 5, 3, P, 3, 0.4), { tone: "hi" }));
    for (let i = 0; i < 3; i++) o.push(L(k.lineOnTop([sheet.x + 3, sheet.y + 4 + i * 4], [sheet.x + sheet.w - 4 - i * 5, sheet.y + 4 + i * 4], 8, P), { tone: "lo", free: true }));
    return g("t-bright", o.join(""));
  }

  // ---------- waypoint pins ----------
  function pin(name) {
    as("pin." + name);
    const [x, y] = SPOTS[name];
    const o = [];
    o.push(S(k.cylinder(x, y, 7, 0, 2.2, P, 32, 0.4), { tone: "mid" }));
    o.push(D([0, 1, 2].map((i) => { const a = i * 2.094 + 0.3; return at([x + Math.cos(a) * 5.4, y + Math.sin(a) * 5.4, 2.2]); }), { size: 0.45, tone: "hi" }));
    o.push(S(k.cylinder(x, y, 3, 2.2, 11.3, P, 22), { tone: "mid", crease: "none", inner: L(k.sideArc(x, y, 3, 8, P, 16), { tone: "faint" }) }));
    o.push(S(k.cylinder(x, y, 4.8, 13.5, 2.5, P, 32, 0.4), { tone: "hi", crease: "lo" }));
    o.push(`<path class="pinlamp" data-pin="${name}" data-state="idle" d="${k.ring(x, y, 2.6, 16, P, 24)}"/>`);
    return g("t-bright", o.join(""));
  }

  // ---------- guarded tool ----------
  // built where it first stood and moved along x, clear of where the gantry parks at the goal
  const TOOL_DX = -36;
  function tool() {
    as("tool", [TOOL_DX, 0, 0]);
    const G = { x: 82, y: -52, w: 42, d: 26, r: 0 };
    const posts = k.corners(G, 0);
    const back = [], front = [], mid = [];
    const post = ([x, y]) => S(k.cylinder(x, y, 1.3, 0, 19, P, 14), { tone: "mid", crease: "none" });
    // rails run between the posts' faces, so each end butts onto a post
    const e = 1.2;
    const railX = (y) => S(k.slabOf({ x: G.x + e, y: y - 0.7, w: G.w - 2 * e, d: 1.4, r: 0.5 }, 17.4, 1.6, P, 2), { tone: "mid", crease: "none" });
    const railY = (x) => S(k.slabOf({ x: x - 0.7, y: G.y + e, w: 1.4, d: G.d - 2 * e, r: 0.5 }, 17.4, 1.6, P, 2), { tone: "mid", crease: "none" });
    const midX = (y) => S(k.slabOf({ x: G.x + e, y: y - 0.5, w: G.w - 2 * e, d: 1, r: 0.4 }, 9, 1.1, P, 2), { tone: "mid", crease: "none" });
    const midY = (x) => S(k.slabOf({ x: x - 0.5, y: G.y + e, w: 1, d: G.d - 2 * e, r: 0.4 }, 9, 1.1, P, 2), { tone: "mid", crease: "none" });
    back.push(post([G.x, G.y]), railX(G.y), midX(G.y), railY(G.x), midY(G.x), post([G.x + G.w, G.y]), post([G.x, G.y + G.d]));
    // the press inside: base, the one workpiece it may change, column, arm and ram
    const base = { x: 90, y: -49, w: 30, d: 16, r: 1.5 };
    mid.push(S(k.slabOf(base, 0, 4, P, 3, 0.5), { tone: "mid" }));
    mid.push(S(k.slabOf({ x: 96, y: -45, w: 12, d: 8, r: 0.8 }, 4, 2.6, P, 2, 0.3), { tone: "hi", lit: true }));
    // ram collar, ram, column, then the arm over both
    mid.push(S(k.cylinder(102, -41, 2.6, 9.5, 1.5, P, 16), { tone: "mid" }));
    mid.push(S(k.cylinder(102, -41, 1.8, 11, 9, P, 16), { tone: "mid", crease: "none" }));
    mid.push(S(k.cylinder(115, -41, 2.6, 4, 16, P, 18), { tone: "mid", crease: "none" }));
    mid.push(S(k.slabOf({ x: 100, y: -44, w: 18.2, d: 6, r: 1 }, 20, 4, P, 2, 0.4), { tone: "mid" }));
    front.push(railX(G.y + G.d), midX(G.y + G.d), railY(G.x + G.w), midY(G.x + G.w), post([G.x + G.w, G.y + G.d]));
    // placard on the front rail: what this tool may change
    const pl = { x: 98, y: G.y + G.d + 0.7, w: 14, d: 0.8, r: 0 };
    front.push(S(k.slabOf(pl, 10.1, 7.3, P, 1), { tone: "mid", crease: "none" }));
    front.push(L(k.segment([pl.x + 2.5, pl.y + 0.85, 14.6], [pl.x + 10, pl.y + 0.85, 14.6], P), { tone: "mid", free: true }));
    front.push(L(k.segment([pl.x + 2.5, pl.y + 0.85, 12.4], [pl.x + 8, pl.y + 0.85, 12.4], P), { tone: "lo", free: true }));
    return `<g class="t-cast" transform="${k.translateAlong(P, [TOOL_DX, 0, 0])}">${back.join("") + mid.join("") + front.join("")}</g>`;
  }

  // ---------- the goal: jig, nest and gauges ----------
  function jig() {
    as("jig");
    const o = [];
    const body = { x: 126, y: -48, w: 96, d: 96, r: 4 };
    o.push(S(k.slabOf(body, 0, 14, P, 6, 1), { tone: "mid", inner: L(k.sideSeam(body, 5, P, 6), { tone: "faint" }) }));
    const top = { x: 130, y: -44, w: 88, d: 88, r: 3 };
    o.push(S(k.slabOf(top, 14, 4, P, 5, 0.8), { tone: "hi", crease: "lo" }));
    for (const [x, y] of k.corners(top, 4.5)) o.push(screw(x, y, 18, 1.6));
    o.push(L(k.lineOnTop([170, top.y], [170, top.y + top.d], 18, P), { tone: "faint" }));
    // the nest the probe must land in
    const [nx, ny] = SPOTS.nest;
    o.push(S(k.cylinder(nx, ny, 12, 18, 2, P, 56, 0.6), { tone: "hi", crease: "lo" }));
    o.push(L(k.ring(nx, ny, 9.8, 20, P, 48), { tone: "faint" }));
    o.push(D([0, 1, 2, 3].map((i) => { const a = i * Math.PI / 2 + Math.PI / 4; return at([nx + Math.cos(a) * 8.2, ny + Math.sin(a) * 8.2, 20]); }), { size: 0.5, tone: "hi" }));
    o.push(`<path class="nestlamp" data-part="nest" data-state="idle" d="${k.ring(nx, ny, 4.2, 20, P, 32)}"/>`);
    o.push(L(k.ring(nx, ny, 5.6, 20, P, 36), { tone: "mid" }));
    for (const dy of [-26, 26]) {
      o.push(S(k.cylinder(nx, ny + dy, 2.4, 18, 4, P, 16, 0.3), { tone: "mid" }));
    }
    // gauges, back to front
    for (const gg of byDepth(GAUGES.map((q) => [q.cx, q.cy, q])).map((p) => p[2])) {
      const { cx, cy } = gg;
      o.push(S(k.slabOf({ x: cx - GAUGE.r - 4, y: cy - 4, w: 4.6, d: 8, r: 1 }, 18, 3.2, P, 2, 0.3), { tone: "mid" }));
      o.push(S(k.cylinder(cx, cy, GAUGE.r, 18, 6, P, 56, 0.6), { tone: "hi", crease: "lo" }));
      o.push(L(k.knurl(cx, cy, GAUGE.r, 21.4, 24, 64, P, 0.3), { tone: "lo" }));
      o.push(L(k.sideArc(cx, cy, GAUGE.r, 21.4, P, 32), { tone: "faint" }));
      o.push(L(k.ring(cx, cy, GAUGE.r - 1.6, GAUGE.z, P, 48), { tone: "lo" }));
      const t = k.radialTicks(cx, cy, GAUGE.r - 1.6, 30, 5, GAUGE.z, [1.2, 2.4], P, GAUGE.from, GAUGE.span);
      o.push(L(t.minor, { tone: "lo" }), L(t.major, { tone: "mid", free: "end" }));
      // the limit: the last stretch of the scale in the signal colour
      const lim = k.radialTicks(cx, cy, GAUGE.r - 1.6, 1, 1, GAUGE.z, [2.6, 2.6], P, GAUGE.from + GAUGE.span, 0);
      o.push(`<path class="iso-line limit" d="${lim.major}"/>`);
      const arc = []; for (let i = 0; i <= 8; i++) { const a = GAUGE.from + GAUGE.span * (0.9 + 0.1 * i / 8); arc.push([cx + Math.sin(a) * (GAUGE.r - 1.6), cy - Math.cos(a) * (GAUGE.r - 1.6)]); }
      o.push(`<path class="iso-line limit" d="${k.onTop(arc, GAUGE.z, P)}"/>`);
      o.push(`<path class="witness" d="${witness(P, gg, FINAL[gg.key] / LIMITS[gg.key])}"/>`);
      o.push(`<path class="iso-line needle" data-free="end" data-gauge="${gg.key}" d="${needle(P, gg, 0)}"/>`);
      o.push(L(k.ring(cx, cy, 1.3, GAUGE.z + 0.3, P, 14), { tone: "hi" }));
    }
    return g("t-bright", o.join(""));
  }

  // ---------- assemble ----------
  const field = () => [
    ...["logs", "config", "deploys"].map((n) => [SPOTS[n], () => source(n)]),
    ...["component", "deploy", "owner"].map((n) => [SPOTS[n], () => pin(n)]),
    [[104 + TOOL_DX, -46], tool],
  ].sort((a, b) => depth(a[0]) - depth(b[0])).map((p) => p[1]());

  const lv = lever(P, 1);
  // drawn strictly in this order (painter's order); every call runs in sequence
  const body = [];
  const seq = (...xs) => { for (const x of xs) body.push(typeof x === "function" ? x() : x); };
  seq(
    bench,
    `<path class="trace" data-part="trace" d=""/>`,
    `<g data-part="trace-dots"></g>`,
    recorder,
    drum,
    `<g data-part="marks"><path class="iso-line mark" d=""/><path class="iso-line mark red" d=""/><path class="iso-line mark faded" d=""/></g>`,
    readHead,
    () => rail(RAILS[0]),
    `<g data-part="gantry-back" transform="${k.translateAlong(P, [hx, 0, 0])}">`, () => truck(RAILS[0]), `</g>`,
    () => field().join(""),
    jig,
    () => rail(RAILS[1]),
    cable,
    power,
    `<circle class="leverknob" cx="${at([LEVER.x, LEVER.y, LEVER.z])[0].toFixed(1)}" cy="${at([LEVER.x, LEVER.y, LEVER.z])[1].toFixed(1)}" r="1.3"/><path class="iso-line lever" data-part="lever" d="${lv.d}"/><circle class="leverknob" data-part="leverknob" cx="${lv.tip[0].toFixed(1)}" cy="${lv.tip[1].toFixed(1)}" r="2.2"/>`,
    `<g data-part="gantry-front" transform="${k.translateAlong(P, [hx, 0, 0])}">`,
    `<g data-part="carriage" transform="${k.translateAlong(P, [0, hy, 0])}">`,
    `<g data-part="plunger" transform="${k.translateAlong(P, [0, 0, tip0])}">`, plunger, `</g>`,
    head,
    `</g>`,
    () => truck(RAILS[1]),
    beam,
    `</g>`,
  );

  const anchors = {
    goal: [SPOTS.nest[0], SPOTS.nest[1] + 10, 20],
    gauges: [196, 17 + 13, 21],
    waypoint: [SPOTS.component[0], SPOTS.component[1], 16],
    tool: [105 + TOOL_DX, -25.5, 14],
    recording: [DRUM.cx, DRUM.cy + DRUM.r, 34],
    power: [LEVER.x, LEVER.y + 11, 6],
    sources: [SPOTS.config[0], SPOTS.config[1] + 7.6, 6],
  };
  return { body: body.join(""), anchors: Object.fromEntries(Object.entries(anchors).map(([n, p]) => [n, at(p)])) };
}
