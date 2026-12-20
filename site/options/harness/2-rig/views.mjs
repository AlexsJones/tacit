// The cameras the page draws the rig from, and where each drawing's callouts sit (viewBox units).
// A callout: [part, number, [x, y] of its balloon, side its name sits on]. The agent's balloon is a
// tag that rides with the gantry: `agentTag` is its offset from the head in world units, chosen so
// its leader stays on the near side of the beam and never crosses it.
export const NAMES = { goal: "Goal", waypoint: "Waypoint", tool: "Tool, behind its guard", recording: "Recording", agent: "Agent", power: "Kill switch", gauges: "Limits" };
export const VIEWS = [
  { key: "hero-wide", fig: "hero", variant: "wide", width: 1000, height: 470, azimuth: 58, elevation: 30, agentTag: [34, -30, 62],
    callouts: [["recording", "04", [60, 26], "left"], ["agent", "05", null, "left"], ["waypoint", "02", [500, 452], "right"], ["tool", "03", [740, 120], "right"], ["goal", "01", [930, 210], "left"], ["gauges", "07", [930, 440], "left"], ["power", "06", [40, 340], "left"]] },
  { key: "fig3-wide", fig: "fig3", variant: "wide", width: 1000, height: 620, azimuth: 46, elevation: 33, details: true,
    callouts: [["recording", "04", [40, 30], "left"], ["power", "06", [30, 340], "left"], ["gauges", "07", [900, 580], "left"]] },
  { key: "hero-narrow", fig: "hero", variant: "narrow", width: 600, height: 740, azimuth: 14, elevation: 40, agentTag: [40, -18, 50],
    callouts: [["recording", "04", [150, 26], "left"], ["agent", "05", null, "left"], ["waypoint", "02", [535, 250], "right"], ["tool", "03", [565, 380], "left"], ["goal", "01", [565, 585], "left"], ["gauges", "07", [300, 718], "left"], ["power", "06", [34, 56], "right"]] },
  { key: "fig3-narrow", fig: "fig3", variant: "narrow", width: 600, height: 740, azimuth: 14, elevation: 40, details: true,
    callouts: [["recording", "04", [150, 26], "left"], ["power", "06", [34, 56], "right"], ["gauges", "07", [300, 718], "left"]] },
];
