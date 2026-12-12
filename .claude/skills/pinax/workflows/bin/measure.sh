#!/usr/bin/env bash
# measure.sh [--tests ERE] [--skip ERE] [--ignore <path>]…: the change's size against HEAD, untracked files included,
# a moved file once: `code files <n> lines <n> tests files <n> lines <n>`. A path --tests matches counts as tests, one
# --skip matches in neither (fixtures, docs, lock files: config.js's measureRules), one under an ignored path not at
# all. It stages the working tree into a throwaway index, so HEAD, the index and the working tree stay as they were.
set -euo pipefail
tests='^tests/' skip='^$' ignore=()
while (($#)); do
    (($# >= 2)) || { echo "usage: measure.sh [--tests ERE] [--skip ERE] [--ignore <path>]…" >&2; exit 2; }
    case $1 in
        --tests) tests=$2 ;;
        --skip) skip=$2 ;;
        --ignore) ignore+=(":(exclude)$2") ;;
        *) echo "usage: measure.sh [--tests ERE] [--skip ERE] [--ignore <path>]…" >&2; exit 2 ;;
    esac
    shift 2
done
i="$(git rev-parse --git-path "loop-measure-$$.index")"
trap 'rm -f "$i"' EXIT
cp "$(git rev-parse --git-path index)" "$i" 2>/dev/null || :
# git add takes no exclude of a path git ignores; the diff leaves the ignored paths out.
GIT_INDEX_FILE="$i" git add -A
GIT_INDEX_FILE="$i" git diff --cached HEAD -M --numstat -z -- . "${ignore[@]}" | tr '\0' '\n' | awk -F '\t' -v tests="$tests" -v skip="$skip" '
    n { if (--n) next; p = $0 }
    !n && p == "" { a = $1; d = $2; if ($3 == "") { n = 2; next } p = $3 }
    { if (p !~ skip) { k = p ~ tests ? "tests" : "code"; f[k]++; l[k] += a + d } p = "" }
    END { print "code files", f["code"] + 0, "lines", l["code"] + 0, "tests files", f["tests"] + 0, "lines", l["tests"] + 0 }'
