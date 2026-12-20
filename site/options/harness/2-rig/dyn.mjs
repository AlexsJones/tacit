// Geometry that changes while the run moves: drum marks, the drum's index line, gauge needles,
// the power lever and the scribed trace. Used by the build for the first frame and inlined in
// the page (imports and `export` stripped) for every frame after.
import { iso, pathOf, lineOnTop, onTop, towardViewer } from "./kit/iso-kit.mjs";

export const TIP_REST = 28;
export const DRUM = { cx: -206, cy: -26, r: 22, z0: 22, z1: 40, top: 51 };
export const GAUGES = [
  { key: "steps", cx: 196, cy: -17 },
  { key: "tokens", cx: 196, cy: 17 },
];
export const GAUGE = { r: 13, z: 24, from: -0.75 * Math.PI, span: 1.5 * Math.PI };
export const LEVER = { x: -217, y: 77, z: 14, len: 9 };

const RAD = Math.PI / 180;

// Marks on the drum: mark i sits at angle rot - i * step (degrees, from +x toward +y).
// Only the side that faces the viewer is drawn; marks fade out toward the limb.
export function drumMarks(P, rot, recorded, steps, step) {
  const [vx, vy] = towardViewer(P);
  const view = Math.atan2(vy, vx);
  const out = { ink: "", red: "", fade: "" };
  for (let i = 0; i < recorded; i++) {
    const a = (rot - i * step) * RAD;
    const facing = Math.cos(a - view);
    if (facing < 0.12) continue;
    const x = DRUM.cx + Math.cos(a) * (DRUM.r + 0.1);
    const y = DRUM.cy + Math.sin(a) * (DRUM.r + 0.1);
    const d = pathOf([iso([x, y, DRUM.z0 + 0.8], P), iso([x, y, DRUM.z1 - 0.8], P)]);
    if (facing < 0.35) out.fade += d;
    else if (steps[i].ok === false) out.red += d;
    else out.ink += d;
  }
  return out;
}

// The index line on the drum's top cap, which turns with the drum.
export function drumIndex(P, rot) {
  const a = rot * RAD;
  return lineOnTop([DRUM.cx + Math.cos(a) * 8.6, DRUM.cy + Math.sin(a) * 8.6], [DRUM.cx + Math.cos(a) * 20.5, DRUM.cy + Math.sin(a) * 20.5], DRUM.top, P);
}

// A gauge needle at a share (0..1) of its scale.
export function needle(P, g, share) {
  const a = GAUGE.from + Math.max(0, Math.min(1, share)) * GAUGE.span;
  const sx = Math.sin(a), sy = -Math.cos(a);
  return lineOnTop([g.cx - sx * 2.4, g.cy - sy * 2.4], [g.cx + sx * (GAUGE.r - 3.2), g.cy + sy * (GAUGE.r - 3.2)], GAUGE.z + 0.25, P);
}

// A small filled wedge just outside the scale: where a run that was never stopped ends.
export function witness(P, g, share) {
  const a = GAUGE.from + share * GAUGE.span;
  const at = (r, da) => [g.cx + Math.sin(a + da) * r, g.cy - Math.cos(a + da) * r];
  return onTop([at(GAUGE.r - 2.3, 0), at(GAUGE.r - 0.5, 0.11), at(GAUGE.r - 0.5, -0.11)], GAUGE.z, P, true);
}

// The power lever: tilt +1 is on (toward +x), -1 is off.
export function lever(P, tilt) {
  const a = tilt * 32 * RAD;
  const tip = [LEVER.x + Math.sin(a) * LEVER.len, LEVER.y, LEVER.z + Math.cos(a) * LEVER.len];
  return { d: pathOf([iso([LEVER.x, LEVER.y, LEVER.z], P), iso(tip, P)]), tip: iso(tip, P) };
}

// The scribed trace on the bench: the way the probe has gone so far.
export function trace(P, points) {
  if (points.length < 2) return "";
  return pathOf(points.map(([x, y]) => iso([x, y, 0.1], P)));
}
