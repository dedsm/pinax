#!/usr/bin/env bash
# cpu.sh <sid> <command> [<command ERE> <process ERE>]…: a CPU source for watch.sh (config.js's cpu names it). It prints
# one number, the CPU time in clock ticks of the run whose session is <sid> (that session and every descendant by parent
# pid, as watch.sh's own scan sums it), plus, for each pair whose command ERE matches the run's <command>, the CPU time
# of every other process whose `<user>:<name>` (its owner, and its name as /proc gives it) matches the process ERE:
# work a run hands to a process outside its tree, as nix-daemon's builders (users nixbld*) do for a nix build.
set -uo pipefail
(($# >= 2 && $# % 2 == 0)) || { echo "usage: cpu.sh <sid> <command> [<command ERE> <process ERE>]…" >&2; exit 2; }
sid=$1 command=$2
shift 2
pats=()
while (($#)); do
    [[ $command =~ $1 ]] && pats+=("$2")
    shift 2
done
pat=$(IFS='|'; echo "${pats[*]-}")
# Each process's owner by its pid (find prints the owner of each /proc/<pid> directory), then each one's stat line.
awk -v sid="$sid" -v pat="$pat" '
    NR == FNR { user[$2] = $1; next }
    { line = $0; name = line; sub(/^[^(]*\(/, "", name); sub(/\) [^)]*$/, "", name)
      s = line; sub(/.*\) /, "", s); split(s, f, " "); p = $1
      pp[p] = f[2]; t[p] = f[12] + f[13] + f[14] + f[15]; if (f[4] == sid) mine[p] = 1
      if (pat != "" && (user[p] ":" name) ~ pat) other[p] = 1 }
    END {
        do { more = 0; for (p in pp) if (!(p in mine) && (pp[p] in mine)) { mine[p] = 1; more = 1 } } while (more)
        for (p in mine) total += t[p]
        for (p in other) if (!(p in mine)) total += t[p]
        print total + 0
    }' <(find /proc -mindepth 1 -maxdepth 1 -regex '/proc/[0-9]+' -printf '%u %f\n' 2>/dev/null) <(cat /proc/[0-9]*/stat 2>/dev/null)
