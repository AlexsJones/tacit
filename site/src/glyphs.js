// An invented glyph script for the page. Not a real writing system.
// Every glyph is drawn on a 12 x 12 grid from a few strokes, and the strokes mean something:
//   a bar across the top  = belongs to people (goals, teams)
//   a gate                = a check: arrival is judged here
//   a ring on a staff     = a waypoint
//   a wave                = the model, finding its own way
//   level lines           = a record
//   dots                  = ones, a bar below = ten
// `d` is an SVG path. `dots` are filled circles [x, y, r]. `fill` paths are solid.

export const GLYPHS = {
  waypoint: { name: 'Waypoint', says: 'a place on the way', d: 'M6 6v5M3.5 11h5M8 3.6a2 2 0 1 1-4 0a2 2 0 1 1 4 0' },
  goal: { name: 'Goal', says: 'set by people, never by the program', d: 'M1.5 1.5h9M9.2 7.4a3.2 3.2 0 1 1-6.4 0a3.2 3.2 0 1 1 6.4 0', dots: [[6, 7.4, 1.1]] },
  check: { name: 'Check', says: 'a gate where arrival is judged', d: 'M3.2 11V3.2M8.8 11V3.2M1.6 3.2h8.8M3.2 5.6h5.6' },
  model: { name: 'Model', says: 'the model, choosing its own way', d: 'M1 7c1.6-3.4 3.4-3.4 5 0s3.4 3.4 5 0' },
  tool: { name: 'Tool', says: 'something the model may use', d: 'M5 11V4.6a2.2 2.2 0 0 1 4.4 0v1M2.6 11h5' },
  value: { name: 'Value', says: 'something known, read when needed', d: 'M2.4 3h7.2v7H2.4zM4.4 6.5h3.2' },
  file: { name: 'File', says: 'a file of data', d: 'M2.6 1.6h4.6l2.4 2.4v7.4h-7zM7.2 1.6V4h2.4M4.4 7h3.4M4.4 9h3.4' },
  record: { name: 'Record', says: 'everything that happened, kept', d: 'M1.6 3.6h8.8M2.8 6.4h6.4M4 9.2h4' },
  answer: { name: 'Answer', says: 'a claim the model makes', d: 'M2.6 5.2v1.6a3.4 3.4 0 0 0 6.8 0V5.2', dots: [[6, 2.6, 1.1]] },
  after: { name: 'After', says: 'opens once the one before is reached', d: 'M1.6 10.4h3V7.2h3V4h3' },
  first: { name: 'First', says: 'the first of a line', d: 'M5 6h6M5 3.6v4.8', dots: [[2.4, 6, 1.2]] },
  error: { name: 'Error', says: 'a fault, a break', d: 'M2 1.8l3 3.2-2.2 2 4.4 2.6-1 1.2 3.8 1.2' },
  shape: { name: 'Shape', says: 'the shape an answer must have', d: 'M3.6 2H1.6v8h2M8.4 2h2v8h-2', dots: [[6, 6, 1.3]] },
  team: { name: 'Team', says: 'people who own something', d: 'M1.5 1.5h9M3.6 4.6v6.4M6 4.6v6.4M8.4 4.6v6.4' },
  count: { name: 'Twelve', says: 'a bar is ten, a dot is one', d: 'M1.6 8.6h8.8', dots: [[4.2, 5, 1.2], [7.8, 5, 1.2]] },
  restsOn: { name: 'Rests on', says: 'what an answer was based on', d: 'M1.6 3.6h8.8M6 3.6v7.4M3.6 11h4.8' },
  refuse: { name: 'Refused', says: 'did not pass its checks', d: 'M3.2 11V3.2M8.8 11V3.2M1.6 3.2h8.8M1.6 10.6L10.4 1.4' },
  breaker: { name: 'Breaker', says: 'an attack on a check', d: 'M3.2 11V3.2M8.8 11V6.2M8.8 4.4V3.2M1.6 3.2h8.8M7.2 5.6l3.2 0.8' },
  door: { name: 'Door', says: 'where uncertainty enters, recorded', d: 'M2.8 11V5.6a3.2 3.2 0 0 1 6.4 0V11M4.6 8h2.8M4.6 10h2.8' },
  kernel: { name: 'Kernel', says: 'fixed: no agent may change it', d: 'M2 2h8v8H2z', fill: 'M6 3.4l2.6 2.6L6 8.6 3.4 6z' },
  evolution: { name: 'Evolution', says: 'a change kept only if it earns its place', d: 'M6.2 6.4a0.6 0.6 0 1 1 1.2-.4a1.9 1.9 0 0 1-3.4 1a3.1 3.1 0 0 1 4.6-3.8a4.3 4.3 0 0 1 .4 6.4' },
  settle: { name: 'Settled', says: 'a question turned into plain code', d: 'M1 7c1.4-3 2.8-3 4.2 0H11' },
  stricter: { name: 'Stricter', says: 'a way made harder, never easier', d: 'M3.2 11V3.2M8.8 11V3.2M1.6 3.2h8.8M3.2 5.6h5.6M3.2 8h5.6' },
  swarm: { name: 'Swarm', says: 'many workers, one goal', d: 'M7.4 3a1.4 1.4 0 1 1-2.8 0a1.4 1.4 0 1 1 2.8 0M4.4 9a1.4 1.4 0 1 1-2.8 0a1.4 1.4 0 1 1 2.8 0M10.4 9a1.4 1.4 0 1 1-2.8 0a1.4 1.4 0 1 1 2.8 0' },
  delta: { name: 'Delta', says: 'what changed between two languages', d: 'M6 1.6l4.8 8.8H1.2z', dots: [[6, 7.6, 1.1]] },
};

// The decree carved on the stone: one program in three scripts.
// `tacit` lines join to the exact file src/decree.tacit, which `tacit check` accepts.
export const DECREE = [
  {
    seg: [['goal', 'Find'], ['error', 'the part that failed'], ['first', 'first,'], ['team', 'and the team that owns it.']],
    tacit: ['// Find the part that failed first,', '// and the team that owns it.'],
  },
  {
    seg: [['value', 'There are two things to read:'], ['record', 'the logs'], ['file', 'and the config.']],
    tacit: ['context Incident {', '  logs: Text = file("logs.txt")', '  config: Text = file("config.txt")', '}'],
  },
  {
    seg: [['goal', 'Reach'], ['team', 'the owner'], ['count', 'in twelve steps or fewer.'], ['model', 'The model finds the way.']],
    tacit: ['agent diagnose(i: Incident) {', '  reach owner within 12 {'],
  },
  {
    seg: [['waypoint', 'First,'], ['answer', 'name the component that failed first.'], ['check', 'It counts only if'], ['first', 'the first'], ['error', 'error names it'], ['check', 'and'], ['file', 'the config knows it.']],
    tacit: [
      '    waypoint fault: Text',
      '      "Which component failed first?"',
      '      requires mentions(first(grep(',
      '        i.logs, "ERROR")), fault),',
      '        mentions(i.config, fault)',
    ],
  },
  {
    seg: [['after', 'Then'], ['waypoint', 'name'], ['team', 'the team that owns it.'], ['check', 'It counts only if'], ['file', 'the config'], ['restsOn', 'says so,'], ['check', 'and'], ['shape', 'the name looks like team-something.']],
    tacit: [
      '    waypoint owner: Text',
      '      "Which team owns {fault}?"',
      '      after fault',
      '      requires mentions(grep(i.config,',
      '        "{fault}.owner"), owner),',
      '        like(owner, "team-*")',
      '  }',
      '}',
    ],
  },
].map((c) => ({ ...c, glyphs: c.seg.map((x) => x[0]), english: c.seg.map((x) => x[1]).join(' ') }));

// Glyphs shown beside each of the twelve principles.
export const PRINCIPLE_GLYPHS = ['door', 'restsOn', 'value', 'refuse', 'breaker', 'goal', 'evolution', 'settle', 'model', 'stricter', 'kernel', 'record'];

// Draw one glyph as inline SVG (used at build time, so it exists without JavaScript).
export function glyphSVG(id, { size = 40, label = false, cls = 'g' } = {}) {
  const g = GLYPHS[id];
  const dots = (g.dots || []).map(([x, y, r]) => `<circle cx="${x}" cy="${y}" r="${r}"/>`).join('');
  const fill = g.fill ? `<path d="${g.fill}" stroke="none"/>` : '';
  const a = label ? `role="img" aria-label="${g.name}: ${g.says}"` : 'aria-hidden="true"';
  return `<svg class="${cls}" viewBox="0 0 12 12" width="${size}" height="${size}" ${a}><path d="${g.d}" fill="none"/>${fill}<g stroke="none">${dots}</g></svg>`;
}

// Draw one glyph onto a 2D canvas context at (x, y) with size s.
export function drawGlyph(ctx, id, x, y, s, lw = 1.15) {
  const g = GLYPHS[id];
  ctx.save();
  ctx.translate(x, y);
  ctx.scale(s / 12, s / 12);
  ctx.lineWidth = lw;
  ctx.lineCap = 'round';
  ctx.lineJoin = 'round';
  ctx.stroke(new Path2D(g.d));
  if (g.fill) ctx.fill(new Path2D(g.fill));
  for (const [cx, cy, r] of g.dots || []) {
    ctx.beginPath();
    ctx.arc(cx, cy, r, 0, Math.PI * 2);
    ctx.fill();
  }
  ctx.restore();
}
