#!/usr/bin/env bash
# diff.sh <out> [<base>...<head>] [-- <ignored path>…]: the change as a patch in <out> and its changed paths, one a
# line, in <out>.files; with no range, the uncommitted changes against HEAD, untracked files included (each file, not
# its directory), each ignored path aside (config.js's ignore: the loop's own files). It makes <out>'s directory, and on
# success prints one line, `files <n>`, the number of changed paths. A failed git call (a range that is not there, a
# file it cannot read) prints git's error and exits 1: no count, so nobody reads a failure as an empty change.
set -uo pipefail
usage() { echo "usage: diff.sh <out> [<range>] [-- <ignored path>…]" >&2; exit 2; }
(($# >= 1)) || usage
out=$1
shift
range=''
if (($#)) && [[ $1 != -- ]]; then
    range=$1
    shift
fi
skip=()
if (($#)); then
    [[ $1 == -- ]] || usage
    shift
    for p in "$@"; do skip+=(":(exclude)$p"); done
fi
files=$out.files
err=$out.err
mkdir -p "$(dirname "$out")" || exit 1
fail() { cat "$err" >&2; exit 1; }
if [[ -n $range ]]; then
    git diff "$range" -- . "${skip[@]}" >"$out" 2>"$err" || fail
    git -c core.quotePath=false diff --name-only "$range" -- . "${skip[@]}" >"$files" 2>>"$err" || fail
else
    git diff HEAD -- . "${skip[@]}" >"$out" 2>"$err" || fail
    git -c core.quotePath=false diff --name-only HEAD -- . "${skip[@]}" >"$files" 2>>"$err" || fail
    git -c core.quotePath=false ls-files --others --exclude-standard -- . "${skip[@]}" >>"$files" 2>>"$err" || fail
    # git diff --no-index exits 1 when the files differ, as each untracked file does from /dev/null.
    git ls-files --others --exclude-standard -z -- . "${skip[@]}" | xargs -0 -r -n1 git diff --no-index -- /dev/null >>"$out" 2>>"$err"
fi
n=$(grep -c . "$files" || true)
# Changed paths with an empty patch: the diff went wrong, whatever git's status.
if ((n > 0)) && [[ ! -s $out ]]; then
    echo "diff.sh: $n changed path(s) but an empty patch at $out" >&2
    exit 1
fi
rm -f "$err"
echo "files $n"
