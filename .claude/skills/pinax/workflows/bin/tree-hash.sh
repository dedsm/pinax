#!/usr/bin/env bash
# tree-hash.sh [<ignored path>…]: the working tree's hash, as one sha256 line: every tracked file and every untracked
# one git does not ignore, by its path and content, each ignored path aside (config.js's ignore: the loop's scratch and
# run directories). It only reads; a failed stage fails the run.
set -euo pipefail
skip=()
for p in "$@"; do skip+=(":(exclude)$p"); done
git ls-files -z --cached --others --exclude-standard -- . "${skip[@]}" | LC_ALL=C sort -zu |
    while IFS= read -r -d '' f; do if [ -f "$f" ]; then printf '%s\0' "$f"; fi; done |
    xargs -0 -r sha256sum | sha256sum
