#!/usr/bin/env bash
# compare.sh <frozen> <path>…: the files under each path against <frozen>, an earlier output of hash.sh (its run's
# output file), by path and hash and in no order. Prints `same` and exits 0 when they agree; else one line per file
# that differs, `changed <path>`, `gone <path>` (frozen, now missing) or `new <path>` (not frozen), and exits 1.
set -euo pipefail
(($# >= 2)) || { echo "usage: compare.sh <frozen> <path>…" >&2; exit 2; }
frozen=$1
shift
[[ -f $frozen ]] || { echo "compare.sh: no frozen hashes at $frozen" >&2; exit 2; }
here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
now=$("$here/hash.sh" "$@" 2>/dev/null || true)
# Each side as path<TAB>hash, sorted by path; sha256sum's leading backslash (an escaped name) stays on the hash.
keyed() { sed -nE 's/^(\\?[0-9a-f]{64}) [ *](.*)$/\2\t\1/p' | LC_ALL=C sort; }
LC_ALL=C join -t $'\t' -a 1 -a 2 -e '-' -o 0,1.2,2.2 <(keyed <"$frozen") <(printf '%s\n' "$now" | keyed) |
    awk -F '\t' '$2 == "-" { print "new " $1; d = 1; next } $3 == "-" { print "gone " $1; d = 1; next } $2 != $3 { print "changed " $1; d = 1 } END { if (!d) print "same"; exit d }'
