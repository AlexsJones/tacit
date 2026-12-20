# Option 3: the specification

**Idea:** a harness is a promise written down, so the page is set like a standard: numbered sections, a working margin, one ink on cool paper, and one red kept for what is struck, refused or limited.

- Build: `node build.mjs` (reads `src/` and `../samples/*.tac`, inlines Newsreader and IBM Plex Mono). Checks and screenshots: `nice -n 15 node shoot.mjs` (software rendering; writes `shots/` and `language.png`).
- Fig. 0 (title page) shows the idea without words: a line is struck, its steps are checked off, the pen carries on from the cut, and faint other ways end at the same fixed finish. It plays once.
- Fig. 3 (section 3) sets the real recording in `../samples/recording.txt` (15 events, read at build time): refusals of "checkout" and "d-1001", then ledger-db / d-1002 / team-ledger, reached in 5 of 12 steps. The reader strikes the run (with the button or by clicking the column). Writing stops mid-line. The lines already written are read back and ticked, the torn line is dropped, writing carries on at that line, and each line is compared with an unbroken run (a real string comparison). You can strike again while it is carrying on. If the reader does nothing, the page strikes once during turn 4 (line 10), as in the recording's own example, and says so. On carrying on, the model is asked again only for a turn whose answer had not arrived. Time runs only while the figure is on screen. With reduced motion it shows a finished still, and a button picks another line.
- Limits ("Not tested yet", "Today a tool can change only files", the status line) are margin notes beside the claims they limit, at body size, with a red label. On narrow screens they follow straight after their paragraph, with a red rule.

## Next
- Fig. 3 could show files as well as lines ("the same files"), e.g. a `calc.py` panel put back on restart, using `tools.tac`.
- Real print stylesheet (it is nearly there).

## Unsure
- Sections 1 and 4 now carry margin notes that point at events 05 and 14 of that recording.
- Long recording lines wrap inside the narrow columns (especially on phones), so Fig. 3 is tall.
- The auto-strike on the first pass is a choice: without it a passive reader sees an unbroken run.
- Small caps may be synthesized if the inlined Newsreader subset has no `smcp`; they look acceptable in the screenshots.
- The scar crosses the resumed line's text. It fades to 42% once writing carries on, but it still sits over that one line.
