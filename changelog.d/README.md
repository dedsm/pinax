# Notes for the changelog

A story that changes what a release holds (`crates/`, `web/`, `skills/`, `nix/`) writes one here: a file named by the story
and the kind of change, `ST123.fixed.md`, that holds one line in the words of who uses Pinax.

| Kind | For |
|---|---|
| `new` | something Pinax can now do |
| `changed` | something it does differently |
| `fixed` | a fault that is gone |
| `removed` | something it no longer does |
| `internal` | a change nobody who uses Pinax meets, with a line that says what it is: the changelog leaves it out |

One story may write several: a file for each kind, or `ST123.fixed.1.md` and `ST123.fixed.2.md` for two of one kind. The
pull request of the next release gathers them into [`CHANGELOG.md`](../CHANGELOG.md) and deletes the files.
