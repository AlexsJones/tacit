// Builds a rig figure (drawing, callouts, detail views) as HTML strings. Runs in the page, which
// draws each figure only when its width needs it, so the page carries code, not drawings.
import * as K from "./kit/iso-kit.mjs";
import { fit, drawRig } from "./rig.mjs";
import { NAMES } from "./views.mjs";

const DETAILS = { A: { at: [-203, -22, 32], r: 36, name: "Recording", tag: 1.2 }, B: { at: [198, 0, 22], r: 34, name: "Limits", tag: 0.72 } };
const ALT = { power: "Killed" };
const f1 = (v) => v.toFixed(1);
const pct = (v, of) => `${((v / of) * 100).toFixed(2)}%`;

export function figureHtml(view, rec, label) {
  const { width, height } = view;
  const P = fit(width, height, { ...view, pad: 14 });
  const { body, anchors } = drawRig(P, { rec });
  const leaders = [], labels = [];
  for (const [part, n, pos, side] of view.callouts) {
    const name = ALT[part] ? `<span class="on">${NAMES[part]}</span><span class="off">${ALT[part]}</span>` : `<span>${NAMES[part]}</span>`;
    if (part === "agent") {
      // a tag that rides with the gantry; live.js places it every frame
      leaders.push(`<path class="leader" data-leader="agent" d=""/><circle class="leader-dot" data-leaderdot="agent" r="2.1"/>`);
      labels.push(`<span class="callout" data-k="agent" data-side="${side}" data-agent="${view.agentTag.join(",")}"><b>${n}</b>${name}</span>`);
      continue;
    }
    const [ax, ay] = anchors[part];
    leaders.push(`<path class="leader" d="M${pos[0]} ${pos[1]}L${f1(ax)} ${f1(ay)}"/><circle class="leader-dot" cx="${f1(ax)}" cy="${f1(ay)}" r="2.1"/>`);
    labels.push(`<span class="callout" data-k="${part}" data-side="${side}" style="left:${pct(pos[0], width)};top:${pct(pos[1], height)}"><b>${n}</b>${name}</span>`);
  }
  // detail circles: drawn in phantom line on the main view, magnified beside it
  const marks = [], views = [];
  const artId = `art-${view.key}`;
  if (view.details) for (const [letter, d] of Object.entries(DETAILS)) {
    const [cx, cy] = K.iso(d.at, P), R = d.r * P.scale;
    marks.push(`<circle class="detail-ring" cx="${f1(cx)}" cy="${f1(cy)}" r="${f1(R)}"/>`);
    const a = Math.PI * d.tag;
    labels.push(`<span class="callout detail-tag" style="left:${pct(cx + Math.cos(a) * R, width)};top:${pct(cy - Math.sin(a) * R, height)}"><b>${letter}</b></span>`);
    const clip = `clip-${view.key}-${letter}`;
    views.push(`<figure class="detail"><svg class="iso-svg" viewBox="${f1(cx - R)} ${f1(cy - R)} ${f1(2 * R)} ${f1(2 * R)}" role="img" aria-label="Detail ${letter}: the ${d.name.toLowerCase()}, magnified"><defs><clipPath id="${clip}"><circle cx="${f1(cx)}" cy="${f1(cy)}" r="${f1(R - 0.5)}"/></clipPath></defs><circle class="detail-ground" cx="${f1(cx)}" cy="${f1(cy)}" r="${f1(R)}"/><g clip-path="url(#${clip})"><use href="#${artId}"/></g><circle class="detail-frame" cx="${f1(cx)}" cy="${f1(cy)}" r="${f1(R - 0.5)}"/></svg><figcaption><b>${letter}</b>${d.name}</figcaption></figure>`);
  }
  const svg = `<svg class="rig iso-svg" viewBox="0 0 ${width} ${height}" role="img" aria-label="${label}"><g class="rigart" id="${artId}">${body}</g><g class="leaders">${marks.join("")}${leaders.join("")}</g></svg>`;
  return {
    P,
    html: `<div class="rigwrap v-${view.variant}" data-rig="${view.fig}" data-w="${width}" data-h="${height}">${svg}<div class="callouts" aria-hidden="true">${labels.join("")}</div></div>`,
    details: views.length ? `<div class="details v-${view.variant}">${views.join("")}</div>` : "",
  };
}
