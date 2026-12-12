#!/usr/bin/env bash
# The checkout's state: HEAD on the first line, then each file that differs from HEAD or is untracked (tmp/ aside) with
# its sha256, or `deleted  <path>` for one that is gone.
set -euo pipefail
git rev-parse HEAD
{ git diff HEAD --name-only -z -- . ':(exclude)tmp' && git ls-files -z --others --exclude-standard -- . ':(exclude)tmp'; } |
    LC_ALL=C sort -zu |
    while IFS= read -r -d '' f; do if [ -f "$f" ]; then sha256sum -- "$f"; else printf 'deleted  %s\n' "$f"; fi; done
