# Option 2 · The test rig

**Idea:** the harness is a precise apparatus on a bench, and the page is its technical drawing: a probe (the agent) wanders between files and waypoint pins but must land in a nest bolted to the goal fixture, a drum records every event, and a kill switch lets the reader stop it and watch it carry on.

## How it is made
- `node build.mjs` writes `index.html` (fonts inlined, no outside requests, about 343 KB). Sources: `rig.mjs` (the rig, drawn with the anatomy kit copied into `kit/`), `views.mjs` (the cameras and callouts), `figure.mjs` (drawing, callouts, detail circles), `dyn.mjs` (parts that move), `model.mjs` (the run), `live.js` (motion), `page.css`.
- The drawings are made in the page by the same code, not shipped as finished SVG. Only the drawing for the current width is made, and the other one is made when the width changes. So the rig needs JavaScript. Without it, the words, tables and code still read, but the figures are empty.
- Section 3 is driven by `../samples/recording.txt`, parsed at build time: 15 events, the refusals `checkout` and `d-1001`, then ledger-db / d-1002 / team-ledger, 5 of 12 steps, 2,496 of 30,000 tokens. The recording gives tokens only for the whole run, so the tokens gauge moves only on the last event. Bench positions and timing are the drawing's.
- Each event goes on the drum the moment it arrives. A kill freezes everything. On restart the drum rewinds, the probe replays the recorded events fast (no model), and the run carries on. Only an event that had not been recorded is done again, which matches "the model is asked again only for the turn in flight". The opening loops the same thing, killed during turn 4.
- Wide drawings (azimuth 58 and 46) swap at 700px for a phone drawing seen from the goal end (azimuth 14, elevation 40), which is portrait and about twice the size the old phone drawing was. Detail circles A and B are `<use>` copies of the live drawing, so they move with it.
- The agent's callout is a tag that rides with the probe head on the near side of the beam, so its leader is short and never crosses the beam.
- Checks: `node audit-rig.mjs` runs the kit's audit (painter's order by ray casting, support, sinking) for all 4 cameras and 15 gantry poses (home, each stop with the probe up and down, and the halfway points). `nice -n 15 node lines-rig.mjs` runs the kit's line-end check on every drawing at 1440 and 390, in software-rendered Chrome.
- `shoot.mjs`, `language.mjs`: screenshots and the language sheet, made in software-rendered headless Chrome.

## Checked
- 360, 390, 768 and 1440 wide: no sideways scroll and no text past the edge. Changing between the phone and desktop widths makes the other drawing and keeps the console working.
- Keyboard: skip link, then Pause, then Kill the run. Every stop has a focus ring, and Enter kills and restarts the run.
- Reduced motion: the figures are finished and still. In section 3, Kill shows a still of the run killed during turn 4, and Restart shows the finished run.
- Contrast on the film: ink 14.1, ink 2 7.7, ink 3 (small labels) 4.8, signal text 5.8.
- No console errors and no outside requests. At all four widths the killed run ended on the same readings as a run that was never killed (15 events, 5 steps, 2,496 tokens).
- The audit passes: 0 depth-order problems, 0 loose parts and 0 sunk parts across 60 camera-and-pose cases. It found and fixed these: the guard sat in the back rail and the gantry truck drove through it (moved, so it is now clear of where the gantry parks at the goal); the probe shaft poked up into the beam; the parts inside the head, read head, truck, rails and press were in the wrong order; and the placard floated.
- The line check passes: 0 floating ends. Fixed: drum marks, needles, the lever and the ruler ticks now end on real edges. The ruler's long ticks are marked free.

## Unsure / weak
- **Pull the plug vs. honesty.** The direction asks for pulling the plug, but the copy says *loss of power is not tested yet*. So the control is a **kill switch**, which kills the process; that case was tested. The figure note says loss of power is not tested.
- The minutes limit is in the code but not in the recording, so there is no minutes gauge (two gauges: steps, tokens).
- I excused two cases by hand, and each has a comment in the code. (1) The audit pair of the probe shaft and the gland: both are inside the head body, which is drawn after them. (2) The root of the drum index is marked free. The line check puts it about 2 px from the hub when it points away from the viewer; magnified, it meets the hub.
- Other leaders (waypoint 02, goal 01) can cross the moving gantry at some moments of the run, because the gantry passes over everything. The agent's leader no longer does.

## Next
- Make the moving parts of the opening clearer when it is killed (it now shows in the switch, the lamp and callout 06).
- Use a small guarded-tool figure in section 5 (the tool already sits behind its guard in the rig).
- Make a no-JavaScript fallback for the figures if it matters (a small still image, or one inline SVG).
