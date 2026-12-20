# 1 · The recording

**Idea:** the page is one long strip of recorder paper for one run. A pen wanders across it, the ruled goal line never moves, and where the tape is cut the run carries on from what was written.

- `node build.mjs` remakes `index.html` (and `language.html`, the source of `language.png`) from `src/` and `../samples/*.tac`.
- `nice -n 15 node shoot.mjs all` remakes `shots/` and `language.png`. `nice -n 15 node shoot.mjs check` checks widths, reduced motion, keyboard and contrast. Both use software-rendered headless Chrome.
- Section 3: one button that starts the run, kills it, carries it on, then runs it again. The process can also be killed while it is carrying on. With reduced motion you get a finished still, and a "Kill at step" menu sets where the kill happened.

## Next
- Give the page's own trace more meaning. Today it only wanders, gets spliced at section 3 and lands on the goal line in the footer. It could take a red tick where section 2 talks about refusal, and dashed "not yet" paper beside section 6.
- Show the files being put back in the figure, not only name it in the status line.
- Tune the hero timing on a real screen. It plays once, about 7 s.

## Unsure
- The figure now draws from the real recording (`../samples/recording.txt`, read at build time). Only where the pen sits and how long each event takes are drawing choices.
- The top line ("chart 01 · run diagnose(i) · … within 12 steps…") and the section time stamps are decoration, not data.
- After a kill, the pen picks up from the last recorded answer and redoes the step that was in flight. This is more honest than "the exact point", but it is a small extra idea for a newcomer to take in.
- Sprocket holes and grid are fairly busy at 1440. Calming the grid more would help reading, at some cost to the paper.
