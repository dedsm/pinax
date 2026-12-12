#!/usr/bin/env bash
# diff.sh <out> [<base>...<head>]: the change as a patch in <out>; with no range, the uncommitted changes against HEAD,
# untracked files included.
set -uo pipefail
(($# == 1 || $# == 2)) || { echo "usage: diff.sh <out> [<range>]" >&2; exit 2; }
out=$1
mkdir -p "$(dirname "$out")" || exit
if (($# == 2)); then
    git diff "$2" >"$out"
    exit
fi
git diff HEAD >"$out" || exit
git ls-files --others --exclude-standard -z | xargs -0 -r -n1 git diff --no-index -- /dev/null >>"$out"
exit 0
