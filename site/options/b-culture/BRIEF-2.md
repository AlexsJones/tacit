# Culture, round two

Alex chose Culture. This round makes it say **what we invented**, and makes it first-class on a phone. It replaces BRIEF.md where the two differ. `COPY-2.md` replaces COPY.md.

## The one thing a visitor must leave with
*Agents can grow this language while they work. Nobody has to trust a new word, because it only counts while two versions, written separately, agree. And you can compare what grew with where it started.*

Someone who only looks at the pictures and reads the headings should get that.

## Make the organism mean something
Today it is a beautiful picture beside an explanation. Every living thing on the page should be one of these, every time, and nothing should be there only for decoration. Label things where they are. Do not add a legend.

| In the picture | In Tacit |
|---|---|
| The spore everything starts from | The language every worker starts with |
| Two fine strands that set out apart and meet | Two versions of a word, written separately |
| Where they fuse, a bright node | The word is kept |
| Strands that miss and go pale | The word is turned away |
| A thick vein that grows out of several nodes | A word built from other words |
| The glass, which nothing grows through | The kernel |
| Food, placed from outside the glass | The goal, set by people |
| The stained part of a vein | The delta: what this worker added |

## Three scenes carry the page
1. **The life of a word.** The new centrepiece. Five steps, one picture that changes as you scroll. Two strands leave one node, meet or miss, fuse or fade. The true example (`£626.10`) happens inside the picture: the visitor sees 626.1 and 626.10 arrive and fail to fuse, then the third try succeed.
2. **A language we really grew.** Draw the real record in `src/specimen.json`: every try in order, the ones turned away as pale stubs, the four words that remain, and which one is built from which. Choosing a word shows what it says it does and both versions of its code, side by side. Pointer, touch and keyboard. Then the 160 unseen sets of books as a culture you can count: 86 right, 74 with no answer, none wrong.
3. **The swarm.** The dish works in principle but it is muddy: colonies overlap and turn grey. A visitor should be able to count the colonies, see which ones died, see the one that arrived and follow its path home. Let colonies avoid each other, give each clear ground, and let the dead ones go pale and not murky. Labels must never sit on a vein.

## Look
- Keep the light field, the living yellow, the violet and fuchsin stains, the type, and the way the network grows around the text.
- The veins are a bit like sausages: one width, one gloss. Real Physarum has fans at the growing edge, fine threads between thick veins, some transparency, and a slow pulse that runs back and forth. Bring in more of that.
- Calm the white halos. They read as a glow effect.
- Keep veins clear of headings and paragraph edges, and lose the broken horizontal vein between paragraphs.
- Long reference parts (the principles, the evidence) should be calm and quick to scan. `<details>` is fine for the "without it" lines on a phone.

## Phone first, not phone too
Design 390 by 844 as its own composition, then the desktop.
- The organism gets its own bands and its own moments on a phone: full width, between and behind sections, never squeezed into a gutter. Text is at least 17px on clear ground.
- Scenes 1 and 2 work by scrolling with a thumb. If a picture is pinned, it takes under half the screen (`svh` units), and the matching step is always visible with it. Nothing depends on hover. Targets are at least 44px. Touching the culture never blocks scrolling.
- Phones often lack 32-bit float targets in WebGL2. Support half-float, and fall back to a still, finished picture if neither works. Handle a lost context.
- Fewer walkers, pixel ratio capped at 2, at rest when nothing changes or the page is hidden. Say what you cannot measure without a real phone.
- Check 360, 390 and 768 wide, 844 by 390 sideways, and 1440 desktop, with touch turned on. No sideways scroll anywhere. Code can scroll inside its own box.

## Same rules as before
Self-contained file, contrast, keyboard, reduced motion, software rendering only and one browser at a time, only this folder and your scratch folder, no commits, no publishing, no other agents, nothing above Opus. Never "harness". Never claim more than COPY-2.md does.

Work in rounds: build, look at your own pictures, fix the weakest thing. Four rounds at most. Do the three scenes before polishing the rest.
