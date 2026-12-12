#!/usr/bin/env bash
# compare.sh [--named <path>]… <frozen> <path>…: the files under each path against <frozen>, an earlier output of
# hash.sh (its run's output file), by path and hash and in no order. Prints one line per file that differs, `changed
# <path>`, `gone <path>` (frozen, now missing) or `new <path>` (not frozen), then, last, `same` (exit 0) when none
# does, else `differs <n> touched <m>` (exit 1): n the files that differ, m those changed or gone that lie under no
# --named path (a path itself, or a file under a directory). The workflow reads that last line alone.
set -euo pipefail
usage() { echo "usage: compare.sh [--named <path>]… <frozen> <path>…" >&2; exit 2; }
named=()
while (($#)) && [[ $1 == --named ]]; do
    (($# >= 2)) || usage
    named+=("${2%/}")
    shift 2
done
(($# >= 2)) || usage
frozen=$1
shift
[[ -f $frozen ]] || { echo "compare.sh: no frozen hashes at $frozen" >&2; exit 2; }
here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
now=$("$here/hash.sh" "$@" 2>/dev/null || true)
# Each side as path<TAB>hash, sorted by path; sha256sum's leading backslash (an escaped name) stays on the hash.
keyed() { sed -nE 's/^(\\?[0-9a-f]{64}) [ *](.*)$/\2\t\1/p' | LC_ALL=C sort; }
LC_ALL=C join -t $'\t' -a 1 -a 2 -e '-' -o 0,1.2,2.2 <(keyed <"$frozen") <(printf '%s\n' "$now" | keyed) |
    awk -F '\t' -v named="$(printf '%s\n' "${named[@]+"${named[@]}"}")" '
        BEGIN { k = split(named, ns, "\n") }
        function under(p,   i) { for (i = 1; i <= k; i++) if (ns[i] != "" && (p == ns[i] || index(p, ns[i] "/") == 1)) return 1; return 0 }
        $2 == "-" { print "new " $1; d++; next }
        $3 == "-" { print "gone " $1; d++; if (!under($1)) t++; next }
        $2 != $3 { print "changed " $1; d++; if (!under($1)) t++ }
        END { if (!d) { print "same"; exit 0 } print "differs " d " touched " t + 0; exit 1 }'
