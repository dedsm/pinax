# Notes for the changelog

A story that changes what a release holds (`crates/`, `web/`, `app/`, `skills/`, `nix/`) writes one here: a file named by the story
and the kind of change, `ST123.fixed.md`, that holds one line in the words of who uses Pinax and, under it, how to get or try it.
A change of nothing but which versions of its crates and packages Pinax is built with needs none (D-109).
`pinax sync` tells each `new` and `changed` note once, with that second line (D-091).

| Kind | For |
|---|---|
| `new` | something Pinax can now do |
| `changed` | something it does differently |
| `fixed` | a fault that is gone |
| `removed` | something it no longer does |
| `internal` | a change nobody who uses Pinax meets, with a line that says what it is: the changelog leaves it out |

## How to get or try it

A `new` note has a second line that says it, or it is refused; one of another kind may have it. It is what is typed, pressed or set, in one
line, with the address of the site's page when that is not enough:

```
A review lists the pages that are too long.
Try it: `pinax review`.
```

- `Get it: ` is for what does nothing until the person sets, installs or runs something. `Try it: ` is for what is there already.
- When it differs for who installed with Nix, write both, and each person is told theirs: `Get it with Nix: ` and `Get it without Nix: `
  (or `Try it with Nix: ` and `Try it without Nix: `).
- Put commands, options and settings in backticks. One that Pinax does not have is refused.

## Files

One story may write several: a file for each kind, or `ST123.fixed.1.md` and `ST123.fixed.2.md` for two of one kind. What
mends a pull request of Dependabot's has no story: its note is named by the one D-109 gives for it and the pull request's number,
`<that story>.<kind>.<number>.md`. The
pull request of the next release gathers them into [`CHANGELOG.md`](../CHANGELOG.md) and moves the files, under their names, into a folder
of the release here (`<version>/`), from which a sync still tells them. The `internal` ones are deleted. The notes of a version that was
tagged and never published are moved back here, for the next release (D-077). Never rename a note: by its name a store knows
that it was told. When a command that a note of an earlier release names is removed, correct the note.
