# Tacit: design language

**The idea:** the whole page is one living culture in a dish, and each idea on it is a state of that same material: searching, feeding, settling, trailing, withering.

## What I keep, and why
The culture (Physarum walkers on the GPU, glossy blue veins), the pale agar ground, labels set on the picture instead of a key, and pressing to stir. The opening is the strongest thing on the page, and everything else should look like more of it. I am evolving the page, not replacing it.

## Type
Chosen by Alex on 16 December 2026, from five sets in `../fonts`: "Clear".
- **Instrument Sans** is the human voice: headings, prose, and anything *asked*. A question put to an agent is set in its italic even inside code, because it is speech.
- **JetBrains Mono** is the machine: what is *worked out*. Labels on figures, code, section marks. Its ligatures are off, so code looks exactly as it is typed.
- Sizes: h1 44 to 98, h2 31 to 50, body 17, labels 12.5 to 13.

## Colour: one job each
| colour | job |
|---|---|
| agar `#e4e8da` to `#d9d6e2` | the ground. Never a flat fill: mottled, grained, calmer under words |
| fresh blue `#85c7f0` | living material that is still searching (asked) |
| vein blue `#2f7fcb` | living material that is fed |
| deep blue `#14487f` | settled: a worked-out part, a rule that always holds (`always` lines, the three key lines of §7), labels for what arrived |
| pale light `#eefaff` with a blue haze | a trail. Light, not a hue, so it can fade |
| husk grey `#d1dde8` | what withered |
| eosin `#a3245d` | the stain that shows the delta in §3. Nothing else: it reads as a warning in text |
| violet `#56298a` | emphasis in text only (answers, the closing line of §2, the status line's mark). Never in the culture |
| ink `#1d1630` | words |
No gold, no yellow, no green for "good". The goal is a dark flake of food, not a dot.

## The material and how it behaves
- **Growing:** fine fans at the tip, braids behind.
- **Feeding:** a fed strand thickens and darkens; flow pulses along it.
- **Asked:** a loose braid, wide and pale, with fringes. It is visibly still looking.
- **Worked out:** the braid gives way to one narrow tube: dark wall, clear core, hard gloss, no fringe. If its word fails, it softens and braids out again.
- **Trailing:** a right outcome lays light on every part that was there, from the goal back to the source, with a haze on the ground around it. It fades unless a new run lays it again; other branches bend towards it and take the part.
- **Withering:** flow stops, the strand pales and leaves a dry husk. In §1's "fades" strip it leaves nothing: it is gone.
- **Stained:** eosin, only for the delta.
Every figure is this material (WebGL), with a still made from the same run. With reduced motion, or without WebGL, a figure shows its still at once, with its labels at their end state.

## Text and the culture
Words sit on calm ground, never on a box. On a desktop the culture flows round each block of text; on a phone it passes underneath and hides where the words are. It must reach every section: below §3 it is seeded again, one seed to a gap on alternate sides, because §3 walls off the whole width. There it is finer: fewer walkers, a lighter deposit, and only the dense core of a strand shows as a vein, so it is noticed after the words. Code boxes keep 22px more clearance, for their drawn edge.

## Spacing and pace
Sections alternate left and right on a desktop, and the empty side holds culture or a figure, never nothing. Gaps between sections are 17vh on a desktop (12vh short) and 20svh on a phone: never a blank screen. §3's steps are 42svh apart on a phone. Figures play once when they come into view and rest when they leave it.

## Phone
Phone first. The spore sits just under the opening, so the culture grows on the first screen from it, with its label beside it. Figures bleed to 8px from the edge. Code wraps under its own indent, so nothing scrolls sideways at 360px. Each figure costs nothing when it is off screen.

## Where the figures sit
- §1: fades and stays, side by side in time. Stays thickens plainly with each pass.
- §4 (what Tacit does today): asked, worked out, asked again.
- §6 (where it is heading, under the status line): the trail, beside "Next". Captions: a right outcome leaves a trail, the trail fades, another run follows it, it is laid again.
- §5: two samples, each beside its words. Questions to an agent are set as speech; `always` rules are set firm; a word's Python body is plain.
- §7: the three lines that hold the rest get a short vein mark and ink weight. The footer is left-aligned. There is no readout in the corner.
