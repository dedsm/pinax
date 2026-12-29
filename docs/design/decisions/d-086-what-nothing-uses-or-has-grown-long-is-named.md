---
status: accepted, amended on 2026-12-29 (a file whose split is accepted waits for its story)
date: 2026-12-29
---

# D-086: What the declaration allows and nothing uses is refused, a long function too, and a long file is a retro's question

## Context

An evaluation of the code on 2026-12-29 was read against the code. Most of its urgent findings did not hold; four of the lesser ones did.

- The declaration lets a context read modules it does not import. A rough count found about 25 of 314, nine of them the attention context's. A whole context read and not used is refused already; a module of one is not.
- The function that puts the briefing together is 355 lines long. The next longest of the product's is about 150.
- Four files of the browser's tests hold 2,300 to 3,200 lines each. Between 11 and 20 merges changed each of them, and a build that changes one reads much of it.
- The web app's lint has no rule for React's hooks, nor for a promise nobody waits for.

The rules for hooks and promises were tried on the app that day, with a planted fault of each kind. The two long-standing rules of React's own lint (hooks are called in one order; an effect names what it uses) and the promise rule found nothing in the app, and caught each planted fault. The lint's newer rules, written for React's compiler, which the app does not use, made eight reports in three files.

## Decision

1. **A module a context's `reads` names and no file of its crate imports is refused**, by the check that refuses one imported and not named. It is asked only between two contexts that each have a crate, as a whole context read and not used is today: what the web server takes of the web app is its built files, which no import shows, and the web app has no Rust file. The declaration then says what is used, and an import that is new shows in it.
2. **A function of the product's code is at most 150 lines**, by clippy's own lint (`too_many_lines`), the adapters' and the tools' among it. Its threshold is in each generated `clippy.toml`. The adapters and the tools have none of their own, and keep none; rule A5 of the declaration changes so that one is generated at the root too, which clippy reads for a crate without its own. It holds that threshold and no ban, so what an adapter may reach stays as it is. Tests are left out: a walk of a screen is long because its steps are.
3. **A long file is named at a retro, and an agent judges it.** Over 1,000 lines for a file of the product, and over 1,500 for one of the tests, of the loop or of the scripts, the tally warns. The retro answers for each: a proposal to split it, by what it is about, or why it stands whole. One found to stand whole is not asked about again until it has grown by a quarter. One whose split is accepted is answered with that proposal, and waits unasked until its story has landed or the proposal is dropped. No check fails and no build is told: a length says where to look and nothing about whether the file is good.
4. **The web app's lint takes those three rules.** The rules for React's compiler are left out. So the plugin is taken at its version 5.2, which has the two rules of React's own and needs no other package: its version 7 brings about thirty, all for the compiler's rules.

## Rejected

- **A check that fails on a long file**: it would stop a build for a line too many, and be met by a cut in the wrong place. Asked for on 2026-12-29 as generous limits with a warning, judged at the retros.
- **A warning at every build**: the same files would be named each time to a build that is about something else.
- **A tool for the count**: clippy has no lint for a file's length, and ESLint's (`max-lines`) reads the web app alone. The limits are for every language here, and a warning needs only the number of lines.
- **The lint's rules for React's compiler**: turned down on 2026-12-29, with what they reported at hand. The question put was the design that left them out, "so they don't become false alarms", and the answer `yes`.

## Costs

A context that comes to use one more module says so in the declaration, as today, and one that stops takes it out in the same change, which is a change of the map. The lint of the web app reads its types too, so it does more work. On the machine it was built on, in four runs of each taken in turn, the web app's check took 3.9 to 4.4 seconds without the three rules and 3.3 to 4.8 with them: the rest of the check takes as long beside it. Each retro has one more question.

## Reversal

If retros keep answering that the files named stand whole, the limits go up, or the question goes. If the app comes to use React's compiler, its rules come with it.
