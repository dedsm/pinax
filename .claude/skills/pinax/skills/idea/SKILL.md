---
description: Take an idea for Pinax or its build loop to the simplest design that serves it, agreed with who had it, and then to its stories, before anything is built
argument-hint: '<the idea>'
---

An idea comes from a person, to any session. It leaves as the fewest stories that serve it, landed as specs, and one
question: whether to build them. This skill writes no product code and starts nothing. Read AGENTS.md first: "What
defines Pinax" with who it is for, and the rules.

A plain fault takes none of these steps: it is a story at once. That is something that does not do what it was meant to,
whose mending changes nothing a person is asked about first: how Pinax is used, a check or a feature in use, notable
money, their machines or store, a setting outside this repository's files (GitHub's, a service's) (`/pinax:drive`, "Who
decides what"). A mending that does is an idea.

Done by habit, this went wrong in three ways. Set what you propose against each before a person sees it:

- **More was proposed than was asked for.** What nobody asked for is left out, or is one line under what was left out.
- **Code of our own where a tool was there.** A library, or a feature of a tool in use, was found after the design was
  made, or was turned down for a rare case.
- **A defence against what the way Pinax is used never meets**: many writers, hostile programs, a stop at every instant.

## The steps

Take each only as far as the idea needs: a changed word on a screen passes most of them in a sentence, a new part of
Pinax takes them all. Say in a line which you passed over and why. Find out yourself what can be found out, and ask a
person only what is theirs to say, as `/pinax:drive` says under "How a question is put": one question at a time, with
what you recommend.

1. **What it is for.** Say in a sentence what the idea is for: who meets what today, and what is better after. When the
   idea names a solution, find the need behind it. When it tells of something that goes wrong, find why before you
   design for it: look at each thing that could cause it, what the person wrote themselves among them; what you only
   suppose is called so, and what stands only on their machine or in their store, which you never read, is asked. Then
   tell how it would be used on an ordinary day, from what the person does first to what they have at the end. Then what
   Pinax has already that does part of it, as `origin/main` has it today (`git fetch` first: a checkout may be days
   old): the glossary, the decision records, the epics, the open stories and dropped proposals among them, and the
   command run or the screen looked at. When what is there does it all, say so and end here.
2. **What does it already elsewhere.** Which library, tool or feature of one in use does it, and how others solved the
   same thing. This is looked up now, in its own documentation or source, not remembered: say its version, whether it is
   maintained, and where you read it.
3. **The simplest version first.** The least that serves the ordinary day of step 1, then one or two others, no more. Of
   each: what it gives, what it costs to build and to keep, and what it gives up. Doing nothing, or a sentence in a
   guide, may be the simplest. What is there already (a command, a file, a line on a screen) carries it where it can: a
   new one is a version of its own, and says what the first could not do. Recommend the first, unless the ordinary day
   fails with it, and say then at which step of the day.
4. **A trial, where the answer is not known.** What the choice hangs on and nobody knows (does the tool do it, how long
   does it take, does an agent follow it) is tried or measured now, before any story and before the page is shown, as
   small as answers it, under `tmp/` and over an invented store. What is meant to change what agents do is tried with it
   and without it, on the same requests. Say what was measured and what is an estimate. The trial is thrown away; its
   figures go into the story.
5. **The design, on one page.** What is kept where, what each command reads and writes, each second way to do one thing,
   what becomes of what is there from before (a store, an install, a configuration, an older Pinax on another machine),
   and what was left out. A screen is drawn, before any code, as the web app's guide has it
   (`docs/design/web-app/guide.md`), over an invented store, light and dark, wide and narrow. Show both to the person
   and change them until they agree. No story is written before that: their yes to the page, and to the pictures, is
   what each story's `Agreed` and `Design` lines date.
6. **The stories.** As few stories as can be: one where the files and the outcome are the same, more only as
   `.claude/skills/pinax/README.md` says under "What makes a story one or two". Say their order, and write it as their
   dependencies. Their format is `docs/design/epics/index.md`'s. What was turned down, and why, goes in the `Agreed`
   line, or in a decision record where it holds beyond one story. Pictures that were approved go to
   `docs/design/web-app/`.
7. **Landed as specs.** The way is `/pinax:drive`'s, "Writing a story or a spec change": the `specs` checkout, which
   holds one thing at a time, so what another session has on its way there lands first; then `drive/spec-land`.

## The end

Say which stories landed, in what order they go, what each brings and what it is likely to cost, and ask whether to
build them. Then stop. A yes to the design is no yes to the build. When the person says which, `drive/build <story>…`
writes the day in the `specs` checkout; commit it there and land it as the stories were, since no build starts before it
is on `origin/main`. The session that drives starts them then; where none drives, say that `/pinax:drive` does.
