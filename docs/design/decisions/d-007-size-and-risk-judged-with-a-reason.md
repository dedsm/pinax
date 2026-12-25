---
status: accepted, amended by D-062 (the reviewer of the fixes)
date: 2026-12-15
---

# D-007: An epic's size and risk are judged with a reason when it is written, and re-rated from its code

## Context

Pinax already judges an epic's size by what it risks and holds, never by its lines (S16's E49, AC9, as David
decided). Its risk, though, is a script's: the brief raises it from the trigger table in the loop's config over the
paths the epic's Files list and the paths its diff changes, the higher winning, and from a `Risk:` sentence in the
done check. That sentence is matched anywhere, a code span included, and the Format never documented it. No reason
is written for either call, and no one checks the prediction against the code: the first seven builds landed
(E03, E04, E05, E48, E49, E54, E57) ran at medium, and the eighth, E41, at high from its paths, with six reviewers
and $28.85. Proofhouse met the same with domain-wide predictions and adopted David's model on 2026-12-15 (its ADR
0011, M0.01zs, bbb9b0f), and David decided the same day that Pinax adopts it (S16's E59). He accepted this record as
drafted on 2026-12-15, when he told the build to proceed unattended.

## Decision

David's model, in his words: "Judgment makes each call and writes its reason; scripts give it the facts and set
floors it cannot go below."

- **Before the code**: the agent that writes an epic declares its risk, `- **Risk**: <low|medium|high>: <reason>`,
  after its Size, judged by the stories index's guidance with the loop's risk table (`.claude/skills/pinax/loop/
  config.json`, `risk`) as known factors it weighs. Gate, Encryption and Commits (AGENTS.md rule 8) are high. The
  size may carry its reason on its line, `M: <reason>`, and must when the epic shows a sign of holding too much. The
  spec reviewer judges both calls. No builder sizes or rates its own epic: the brief reads both as `origin/main`'s
  story has them.
- **Declared when the work starts**: the brief refuses an epic with no Risk or no reason for it. A change to the specs
  declares the risk before the build, and may declare a whole story's open epics at once. The pass of 2026-12-15
  declares every epic open then.
- **After the code**: the general reviewer re-rates the size and the risk, each with a reason, from the facts a script
  gives (the risk the diff's paths trigger, the lines measured, the contexts reached), lower or higher. The highest
  re-rating counts, never below its floors: what the diff's paths trigger, and a spec's own `Risk: high.` written
  outside a code span. The security reviewer and the reviewer of the fixes follow it.
- **Learning**: each report sets the declared calls beside the re-rated ones. The retro's tally names the calls that
  keep moving, and any change to the guidance it proposes waits for David.

## Amended (ST80)

A risk declared above the floors a script reads holds too. A story that declares high so a security reviewer reads
the change once kept it only until the general reviewer re-rated it lower, which dropped the reviewer the declaration
had called (the declared floor, EP16's AC118). The highest re-rating now counts never below the declared risk, the diff's
triggers or a spec's own `Risk: high.`: the declared risk is a floor for the reviewers, so a re-rating never calls
fewer of them than the declaration did. The forecast keeps comparing them as before: a declared risk that the
re-rating puts lower is still recorded as a miss over, which only the diff's and the spec's floors can stop.

## Rejected

- **The risk from the Files' paths, the higher of it and the diff's winning** (Pinax since 3a389c7): a script decides
  alone, with no reason a reviewer can judge, and it never comes down. The Files' triggers stayed, as facts beside the
  call, until D-010 (E65) took the Files away: before the code the declared call alone is the prediction, the brief
  computes no triggers from a list of paths, and the reviewers paths call are called by the diff's.
- **The size's reason in the epic's prose, or at the end of an Estimate** (Proofhouse's form): a script cannot read
  prose reliably, and Pinax has no Estimate. A field reads the same for the reader, the brief and the reviewer.
- **Refusing an epic whose size gives no reason**: Pinax's Format asks for one only when an epic shows a sign, so a
  missing reason is a gap the brief names, and the spec reviewer judges it.
- **Matching `Risk: high.` anywhere in the done check**: it reads a code span that only quotes the rule. Proofhouse's
  M0.01zs quotes it, which floors its own brief at high.

## Costs

Every open epic needs a Risk line before E59 lands (one change to the specs). Each new epic costs its writer and the
spec reviewer a judgement, and each build adds the general reviewer's re-rating to its answer. The diff floor still
raises an epic that wires a command through `crates/pinax-cli/src/root.rs` to medium, and one that touches
`crates/pinax-git/**` to high. The forecast will show how often that overrides the writer's call.

## Reversal

If, after ten builds of a size, the re-ratings move the declared risk in most of them, and the misses show the writer's
call predicts the diff no better than the Files' paths did, a prediction from paths returns. Since D-010 there are no
Files to return to: such a prediction is computed from what the tree holds (the paths of the contexts an epic declares,
say), never from a list of files written ahead (D-010, Reversal).
