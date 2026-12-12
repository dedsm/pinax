#!/usr/bin/env bash
# diff.sh <out> [<base>...<head>]: the change as a patch in <out> and its changed paths, one a line, in <out>.files;
# with no range, the uncommitted changes against HEAD, untracked files included (each file, not its directory). It
# makes <out>'s directory, and on success prints one line, `files <n>`, the number of changed paths. A failed git call
# (a range that is not there, a file it cannot read) prints git's error and exits 1: no count, so nobody reads a
# failure as an empty change.
set -uo pipefail
(($# == 1 || $# == 2)) || { echo "usage: diff.sh <out> [<range>]" >&2; exit 2; }
out=$1
files=$out.files
err=$out.err
mkdir -p "$(dirname "$out")" || exit 1
fail() { cat "$err" >&2; exit 1; }
if (($# == 2)); then
    git diff "$2" >"$out" 2>"$err" || fail
    git -c core.quotePath=false diff --name-only "$2" >"$files" 2>>"$err" || fail
else
    git diff HEAD >"$out" 2>"$err" || fail
    git -c core.quotePath=false diff --name-only HEAD >"$files" 2>>"$err" || fail
    git -c core.quotePath=false ls-files --others --exclude-standard >>"$files" 2>>"$err" || fail
    # git diff --no-index exits 1 when the files differ, as each untracked file does from /dev/null.
    git ls-files --others --exclude-standard -z | xargs -0 -r -n1 git diff --no-index -- /dev/null >>"$out" 2>>"$err"
fi
n=$(grep -c . "$files" || true)
# Changed paths with an empty patch: the diff went wrong, whatever git's status.
if ((n > 0)) && [[ ! -s $out ]]; then
    echo "diff.sh: $n changed path(s) but an empty patch at $out" >&2
    exit 1
fi
rm -f "$err"
echo "files $n"
