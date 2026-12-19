# EP<n>: <title, what a person can do once it is done>

<Why: one paragraph. What changes for the person or the agent using pinax.>

## When it is done

<The observable outcome, in a few lines.>

## Acceptance criteria

- **AC1** `test`: <a behaviour a black-box test proves through `pinax`: the command, the store, the output, the exit code>
- **AC2** `check`: <something `scripts/dev check` proves: a conformance check, a lint>

## Reference

<Which part of brain this matches (command, section of brain.py, contract, manual file), and anything brain does that
pinax deliberately does differently, with why. Each story cites, on its `Brain's behaviour (brain.py lines):` line, the
brain.py lines whose behaviour it matches at the published language, never code to translate.>

## Stories

### ST<nn>: <title: the capability a person or an agent gets>

<What the slice delivers through `pinax`, and the plumbing that arrives with it (index.md, "Slicing").>

Brain's behaviour (brain.py lines): <the ranges whose behaviour it matches, e.g. 390–512> (or `— (new)`)

- **Size**: XS | S | M: <why, in a sentence, when it shows a sign of holding too much> (index.md: what it risks and holds, not lines)
- **Risk**: low | medium | high: <why, in a sentence, the risk table's triggers weighed>
- **Status**: open
- **Depends on**: nothing | ST<nn>, …
- **Open decisions**: none
- **Done when**: `scripts/dev test tests/tests/<name>.rs` passes
- **Contexts**: <the declaration's names of the contexts it works in, separated by semicolons> (index.md, D-010)
- **Commands**: `pinax <verb>`, … (optional: the commands it adds or extends)
- **Read**: `<an existing file>` — <why it is worth reading> (optional: a file worth reading, which holds the build
  neither to change it nor to leave it alone)
- **Refactor**: <what it keeps; what it deletes, and the tool in its place> (optional: a story that changes no
  behaviour, index.md)
