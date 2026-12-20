# Option 2 · The test rig

**Idea:** the harness is a precise apparatus on a bench, and the page is its technical drawing: a probe (the agent) wanders between files and waypoint pins but must land in a nest bolted to the goal fixture, a drum records every event, and a kill switch lets the reader stop it and watch it carry on.

## How it is made
- `node build.mjs` writes `index.html` (fonts inlined, no outside requests). Sources: `rig.mjs` (the rig, drawn with the anatomy kit copied into `kit/`), `dyn.mjs` (parts that move), `model.mjs` (the run), `live.js` (motion), `page.css`.
- Section 3 is driven by `../samples/recording.txt`, parsed at build time: 15 events, the refusals `checkout` and `d-1001`, then ledger-db / d-1002 / team-ledger, 5 of 12 steps, 2,496 of 30,000 tokens. The recording gives tokens only for the whole run, so the tokens gauge moves only on the last event. Bench positions and timing are the drawing's.
- Each event goes on the drum the moment it arrives. A kill freezes everything. On restart the drum rewinds, the probe replays the recorded events fast (no model), and the run carries on. Only an event that had not been recorded is done again, which matches "the model is asked again only for the turn in flight". The opening loops the same thing, killed during turn 4.
- Wide and narrow drawings (azimuth 58/46 and 34) swap at 700px. Detail circles A and B are `<use>` copies of the live drawing, so they move with it.
- `shoot.mjs`, `language.mjs`: screenshots and the language sheet, made in software-rendered headless Chrome.

## Checked
- 360, 390 and 1440 wide: no sideways scroll and no text past the edge.
- Keyboard: skip link, then Pause, then Kill the run. Every stop has a focus ring, and Enter kills and restarts the run.
- Reduced motion: the figures are finished and still. In section 3, Kill shows a still of the run killed during turn 4, and Restart shows the finished run.
- Contrast on the film: ink 14.1, ink 2 7.7, ink 3 (small labels) 4.8, signal text 5.8.
- No console errors. In both runs (desktop and phone) the killed run ended on the same readings as a run that was never killed.

## Unsure / weak
- **Pull the plug vs. honesty.** The direction asks for pulling the plug, but the copy says *loss of power is not tested yet*. So the control is a **kill switch**, which kills the process; that case was tested. The figure note says loss of power is not tested.
- The minutes limit is in the code but not in the recording, so there is no minutes gauge (two gauges: steps, tokens).
- The page is about 1.1 MB, because there are four full SVG drawings (two of them only for phones). I did not run the kit's audit or line checker on the rig. Some faint lines may end on bare faces at 4×, and painter's order was set by hand.
- On phones the rig is small. The detail circles help, but the drawing could use a closer phone composition.
- Leader lines for the moving agent cross the beam at some moments.

## Next
- Make the moving parts of the opening clearer when it is killed (it now shows in the switch, the lamp and callout 06).
- Use a small guarded-tool figure in section 5 (the tool already sits behind its guard in the rig).
- Bring the size down with one projection per width, or by drawing the narrow rig on demand.
- Run the anatomy audit and the line check, and fix the line ends at 4×.
