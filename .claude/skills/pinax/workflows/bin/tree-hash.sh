#!/usr/bin/env bash
# The working tree's hash, as one sha256 line: every tracked file and every untracked one git does not ignore, by its
# path and content, tmp/ aside. It only reads; a failed stage fails the run.
set -euo pipefail
git ls-files -z --cached --others --exclude-standard -- . ':(exclude)tmp' | LC_ALL=C sort -zu |
    while IFS= read -r -d '' f; do if [ -f "$f" ]; then printf '%s\0' "$f"; fi; done |
    xargs -0 -r sha256sum | sha256sum
