#!/usr/bin/env bash
# The change's size against HEAD, untracked files included (tmp/ aside), code and tests (anything under tests/) apart,
# fixtures, docs and Cargo.lock counting in neither, a moved file once: `code files <n> lines <n> tests files <n> lines <n>`.
# It stages the working tree into a throwaway index, so HEAD, the index and the working tree stay as they were.
set -euo pipefail
i="$(git rev-parse --git-path "pinax-measure-$$.index")"
trap 'rm -f "$i"' EXIT
cp "$(git rev-parse --git-path index)" "$i" 2>/dev/null || :
GIT_INDEX_FILE="$i" git add -A
GIT_INDEX_FILE="$i" git diff --cached HEAD -M --numstat -z | tr '\0' '\n' | awk -F '\t' '
    n { if (--n) next; p = $0 }
    !n && p == "" { a = $1; d = $2; if ($3 == "") { n = 2; next } p = $3 }
    { if (p !~ "^docs/" && p !~ "(^|/)fixtures/" && p != "Cargo.lock") { k = p ~ "^tests/" ? "tests" : "code"; f[k]++; l[k] += a + d } p = "" }
    END { print "code files", f["code"] + 0, "lines", l["code"] + 0, "tests files", f["tests"] + 0, "lines", l["tests"] + 0 }'
