# Tacit website, harness round: three options

Tacit is a small programming language for running AI agents as code. People write a **goal**: what they want, the checks they accept, and its limits. An agent finds the way through **waypoints**. Tacit holds the agent to the goal, **records** every step, and can be **killed at any moment and carry on** from the recording. Every part can be **tested without a model**.

The site used to describe a language that swarms of agents evolve (a living blue culture in a dish). Alex, who owns Tacit, has narrowed the project to a code harness, and wants **three new design options** to choose from. Each option has its own direction in its own folder. Do not look at the other two.

## What every option must do
1. **Make one idea visible without words:** a run that is cut off and carries on exactly where it stopped, because everything was written down. Durability is the thing a newcomer should feel. The second idea is a goal that holds: the agent's path may wander, the finish does not move.
2. **One working, honest figure for section 3.** The reader can stop a run themselves (a button, a cut, a pulled plug: whatever suits the design) and watch it carry on from the recording, arriving at the same result. It is a demonstration, not a claim: label it as an illustration of how resuming works.
3. **Be one world from top to bottom,** not a hero picture on top of an ordinary page.
4. **Have its own design language:** colour, type, line, texture, motion, and how headings, code, notes, limits and figures look. At the end it must fit on one sheet (`language.png`, made from your own page in the headless browser): palette, type, three or four pieces, and one sentence that sums it up.
5. **Set code well.** Code is the product. It wraps under its own indent on a phone instead of scrolling sideways. Questions put to an agent (strings in a waypoint) read as speech.

## Avoid
- The usual look of AI websites: purple gradients, glowing particle networks on black, glass cards, rows of rounded cards with icons, cream paper with a terracotta accent, near-black with one acid colour, fake terminal windows with traffic-light dots.
- Anything from the old site: the blue culture, agar, veins, rivers, biology, stone or glyphs.
- Boxes or smudges behind text. If text needs help, calm the ground.
- Stock "security" imagery: locks, shields, chains.

## Words
Use `COPY.md` exactly, all of it, in an order that suits your design. You may shorten headings and add short labels on figures. Never strengthen a claim, and never hide what is not built or not tested. The "Not tested yet" and "Today a tool can change only files" lines must be as easy to see as the claims beside them.

The code samples are the files in `samples/`. Read them at build time and set them exactly. A small keyword highlighter is fine: words like `goal`, `gives`, `accept`, `within`, `agent`, `reach`, `waypoint`, `after`, `tool`, `changes`, `needs approval`, `test`, `for`, `with`, `given`, `expect`.

## Rules
- One self-contained `index.html` in your own folder, with no outside requests. Fonts are inlined as base64 woff2. The local font packages are in `../../fonts/node_modules/@fontsource-variable/` and `../../fonts/node_modules/@fontsource/` (Instrument Sans, JetBrains Mono, Geist, Geist Mono, Figtree, Hanken Grotesk, Bricolage Grotesque, Literata, Newsreader, Source Serif 4, Recursive, Spline Sans Mono, Commit Mono, IBM Plex Mono). Sources and a `build.mjs` sit beside the page; `node build.mjs` remakes it.
- Body text has at least 4.5 to 1 contrast everywhere. It works by keyboard, at 360 and 390px wide, with reduced motion (finished, still figures) and with no WebGL. Prefer SVG, canvas 2D or CSS to WebGL.
- Smooth on an ordinary laptop: figures pause when off screen.
- **A game is running on this computer's graphics card.** Render with software only: headless Chrome at `/usr/bin/google-chrome` with `--disable-gpu --use-angle=swiftshader`, one browser at a time, started with `nice -n 15`, and close every browser you start. `puppeteer-core` is installed in `../../live/node_modules` (see `../../live/check.mjs` for how it is launched).
- Work only in your own folder and your own scratch folder. Do not commit, publish or push. Do not start other agents.

## How far to take it
A first version, for choosing a direction. Make the opening and section 3 excellent, and the rest sound. Take screenshots at 1440x900 and 390x844 of every section, look at them hard, fix what is weak, and stop after two or three rounds. Leave `shots/` with the final screenshots and a short `NOTES.md`: the idea in one sentence, what you would do next, and anything you are unsure of.
