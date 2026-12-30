# EP<n>: <title, what a person can do once it is done>

<Why: one paragraph. What changes for the person or the agent using pinax.>

## When it is done

<The observable outcome, in a few lines.>

## Acceptance criteria

- **AC<n>** `test`: <a behaviour a black-box test proves through `pinax`: the command, the store, the output, the exit code>
- **AC<n>** `check`: <something `scripts/dev check` proves: a conformance check, a lint>

## Reference

<What defines Pinax's behaviour here: the glossary (its entries this touches), the black-box tests and the decision
records (AGENTS.md, "What defines Pinax"); and what this epic rests on beside them.>

## Stories

### ST<nn>: <title: the capability a person or an agent gets>

<The outcome: what the slice delivers through `pinax`, in a sentence (index.md, "Slicing"); never how to build it.>

- **AC<n>** `test`: <the command, what it prints, writes and refuses, its exit and refusal code; an example where a
  result could be computed two ways>

- **Size**: XS | S | M: <why, in a sentence, when it shows a sign of holding too much> (index.md: what it risks and holds, not lines)
- **Risk**: low | medium | high: <why, in a sentence, the risk table's triggers weighed>
- **Agreed**: <YYYY-MM-DD>, <what was agreed, or its decision record> | follow-up: <what it mends> | proposal: <id>
- **Status**: open
- **Depends on**: nothing | ST<nn>, …
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/<name>.rs` passes
- **Contexts**: <the declaration's names of the contexts it works in, separated by semicolons> (index.md, D-010)
- **Design**: <picture>.png, …, approved <YYYY-MM-DD> | none: <why no eye would notice, or that words change and the look does not> (needed when its Contexts name
  `Web` or `Web app (the browser's side)`: the approved pictures under docs/design/web-app/, index.md)
- **Build**: <YYYY-MM-DD> (the day a person said to build it, written by `drive/build`; none until then)
- **Commands**: `pinax <verb>`, … (optional: the commands it adds or extends)
- **Refactor**: <what it keeps; what it deletes, and the tool in its place> (optional: a story that changes no
  behaviour, index.md)
