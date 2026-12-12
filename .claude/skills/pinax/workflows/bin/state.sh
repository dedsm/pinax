#!/usr/bin/env bash
# state.sh <checkout> [<ignored path>…]: the checkout's state: HEAD on the first line, then each file that differs from
# HEAD or is untracked (each ignored path aside) with its sha256, or `deleted  <path>` for one that is gone. It works
# from <checkout>, wherever it is called from.
set -euo pipefail
(($# >= 1)) || { echo "usage: state.sh <checkout> [<ignored path>…]" >&2; exit 2; }
cd -- "$1"
shift
skip=()
for p in "$@"; do skip+=(":(exclude)$p"); done
git rev-parse HEAD
{ git diff HEAD --name-only -z -- . "${skip[@]}" && git ls-files -z --others --exclude-standard -- . "${skip[@]}"; } |
    LC_ALL=C sort -zu |
    while IFS= read -r -d '' f; do if [ -f "$f" ]; then sha256sum -- "$f"; else printf 'deleted  %s\n' "$f"; fi; done
