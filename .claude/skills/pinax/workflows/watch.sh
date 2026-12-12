#!/usr/bin/env bash
# watch.sh: run a long command (the full check, a test run) detached, and tell
# a hung run from a slow one. run.sh, beside it, takes the feat and review
# workflows' long runs (the full check, a test command) on through it, so no
# foreground call outlasts the Bash tool's 10 minutes however loaded the
# machine is.
#
#   watch.sh start <dir> -- <command> [args…]
#       Starts the command in a session of its own, detached, and returns at
#       once. <dir> (made here, one per run: start refuses one that is already
#       there) gets its output (output), then its exit status (status). The
#       run carries its own limit, a minute past the overall one below, so a
#       run that nobody polls to a verdict still ends: stopped there, a poll
#       calls it timed out.
#   watch.sh poll <dir> [--wait S] [--quiet S] [--limit S]
#       Waits in the foreground, --wait seconds at most (9 minutes), and
#       prints one verdict on its first line:
#         done: exit N   the run ended; the output's last lines follow.
#         running        the output still grows.
#         slow           it does not, but the CPU time of the run's processes
#                        still rises.
#         hung           neither has moved for --quiet seconds (5 minutes),
#                        or the run's processes are gone and left no exit
#                        status: the run is stopped; its processes as they
#                        were and the output's last lines follow.
#         timed out      past the run's overall limit, --limit seconds from
#                        its start (30 minutes): stopped, as hung is.
#       Hung and timed out name the load average, and a later poll repeats
#       them. It exits with the run's status when done, 124 when hung or
#       timed out (as timeout does), 75 while running or slow (poll again),
#       and 2 on a usage error.
#   watch.sh stop <dir>
#       Stops the run in <dir> if it is still going (one no poll saw to a
#       verdict), so a second run never shares the worktree with it.
#
# The CPU time a run moves by: by default the sum over its process tree (its
# session and every descendant by parent pid). LOOP_WATCH_CPU, when start is
# given it (run.sh passes the project's CPU source, config.js's cpu), names a
# command instead, run with bash from the directory start ran in, with the
# run's session id as $1 and its command line as $2, whose last line is a
# number: any change is a move (a compose project's CPU, say; bin/cpu.sh adds
# the processes a nix build hands its work to).
#
# LOOP_WATCH_ON_STOP, when start is given it (run.sh passes the project's
# onStop), names a command run the same way, with the run's directory as $1,
# after a hung or timed-out run is stopped: a project's teardown. Its output
# goes to <dir>/on-stop.log; its failure changes nothing.
#
# LOOP_WATCH_WAIT, LOOP_WATCH_QUIET and LOOP_WATCH_LIMIT override poll's
# defaults: for the workflows' offline tests (workflows/test/), never for a
# build.
set -euo pipefail

WAIT=${LOOP_WATCH_WAIT:-540}
QUIET=${LOOP_WATCH_QUIET:-300}
LIMIT=${LOOP_WATCH_LIMIT:-1800}
# The run's own limit, a minute past the overall one (a poll sees that first
# and stops the run itself), and the grace after it before the run is killed.
OWN_LIMIT=$((LIMIT + 60))
GRACE=60
# The output's last lines a verdict prints.
TAIL=80
# How often poll looks.
TICK=1

usage() {
    echo "usage: watch.sh start <dir> -- <command> [args…] | watch.sh poll <dir> [--wait S] [--quiet S] [--limit S] | watch.sh stop <dir>" >&2
    exit 2
}
die() {
    echo "watch.sh: $*" >&2
    exit 2
}

# Each process of the run, one line each: its pid, its state and its CPU time
# in clock ticks (utime, stime and its reaped children's). The run's processes
# are those in its session (its leader's pid is the session id) and every
# descendant of one of them by parent pid, whatever its session: a sandbox
# (bwrap --new-session, as scripts/dev runs one) starts its command in a
# session of its own, and a cargo there, busy and silent, is still the run's.
# One read of /proc, by one awk.
scan() {
    # A process that ends while cat reads /proc is skipped.
    cat /proc/[0-9]*/stat 2>/dev/null |
        awk -v sid="$sid" '
            { s = $0; sub(/.*\) /, "", s); split(s, f, " "); p = $1; st[p] = f[1]; pp[p] = f[2]; t[p] = f[12] + f[13] + f[14] + f[15]; if (f[4] == sid) mine[p] = 1 }
            END {
                do { more = 0; for (p in pp) if (!(p in mine) && (pp[p] in mine)) { mine[p] = 1; more = 1 } } while (more)
                for (p in mine) print p, st[p], t[p]
            }' | sort -n ||
        true
}

# The pids in a scan, the live ones only (no zombie) when asked.
pids_of() {
    local pid state ticks
    while read -r pid state ticks; do
        [[ -n $pid ]] || continue
        [[ -n ${2:-} && $state == [ZX] ]] && continue
        echo "$pid"
    done <<<"$1"
}

# The CPU time now: the project's CPU source's last line when it names one,
# else the CPU time in a scan, summed. Any change is a move.
cpu_now() {
    local source=''
    [[ -s $dir/cpu-source ]] && source=$(<"$dir/cpu-source")
    if [[ -n $source ]]; then
        (cd "$(<"$dir/cwd")" && bash -c "$source" _ "$sid" "$(<"$dir/command")" 2>/dev/null | tail -n 1) || true
    else
        ticks_of "$1"
    fi
}
ticks_of() {
    local pid state ticks total=0
    while read -r pid state ticks; do
        [[ -n $pid ]] && total=$((total + ticks))
    done <<<"$1"
    echo "$total"
}

# Each process of the run as it is now: pid, state, what it waits on, its
# command line.
processes() {
    local p state wchan cmd ticks
    while read -r p state ticks; do
        [[ -n $p ]] || continue
        case $state in
            R) state="R (running)" ;;
            S) state="S (sleeping)" ;;
            D) state="D (disk sleep)" ;;
            Z) state="Z (zombie)" ;;
            T) state="T (stopped)" ;;
            t) state="t (tracing stop)" ;;
            I) state="I (idle)" ;;
            *) ;;
        esac
        wchan=$(cat "/proc/$p/wchan" 2>/dev/null || true)
        [[ -n $wchan && $wchan != 0 ]] && state+=" in $wchan"
        cmd=$(tr '\0\n' '  ' <"/proc/$p/cmdline" 2>/dev/null || true)
        printf '  %s %s: %.160s\n' "$p" "$state" "$cmd"
    done <<<"$(scan)"
}

load() {
    local l1 l2 l3 rest
    read -r l1 l2 l3 rest </proc/loadavg
    echo "$l1 $l2 $l3"
}

# Stops the run: TERM to its session's processes, KILL to what is left after
# 5 seconds.
stop_run() {
    local -a pids
    local _
    mapfile -t pids < <(pids_of "$(scan)" live)
    ((${#pids[@]} == 0)) && return 0
    kill -TERM "${pids[@]}" 2>/dev/null || true
    for _ in {1..50}; do
        mapfile -t pids < <(pids_of "$(scan)" live)
        ((${#pids[@]} == 0)) && return 0
        sleep 0.1
    done
    kill -KILL "${pids[@]}" 2>/dev/null || true
}

# The project's teardown after a run is stopped (LOOP_WATCH_ON_STOP).
on_stop() {
    local hook=''
    [[ -s $dir/on-stop ]] && hook=$(<"$dir/on-stop")
    [[ -n $hook ]] || return 0
    (cd "$(<"$dir/cwd")" && bash -c "$hook" _ "$dir") >>"$dir/on-stop.log" 2>&1 </dev/null || true
}

last_lines() {
    echo "the output's last lines:"
    tail -n "$TAIL" "$dir/output"
}

# hung or timed out: stops the run, prints the verdict and keeps it for a later
# poll; exits 124.
final() {
    local verdict=$1 procs
    procs=$(processes)
    stop_run
    on_stop
    {
        echo "$verdict; the run is stopped; load average $(load)"
        echo "its processes, as they were:"
        echo "${procs:-  (none)}"
        last_lines
    } >"$dir/verdict.tmp"
    mv "$dir/verdict.tmp" "$dir/verdict"
    cat "$dir/verdict"
    exit 124
}

done_run() {
    local status
    read -r status <"$dir/status"
    echo "done: exit $status"
    last_lines
    exit "$status"
}

# The run has a verdict already: done, one a poll gave (hung or timed out), or
# its own limit stopped it before a poll saw it pass the overall one.
ended() {
    [[ -s $dir/status ]] && done_run
    if [[ -s $dir/verdict ]]; then
        cat "$dir/verdict"
        exit 124
    fi
    [[ -s $dir/expired ]] && final "timed out: past the run's own limit of ${OWN_LIMIT}s, with no poll to see it"
    return 0
}

start() {
    (($# >= 3)) || usage
    dir=$1
    [[ $2 == -- ]] || usage
    shift 2
    command -v setsid >/dev/null || die "no setsid here (util-linux): a run cannot be detached"
    # A new directory, never one already there: a status or a verdict left in
    # it would pass for this run's.
    mkdir -p -- "$(dirname -- "$dir")"
    mkdir -- "$dir" 2>/dev/null || die "$dir could not be made (it must not be there yet): give each run a new directory of its own"
    dir=$(cd "$dir" && pwd)
    echo "$EPOCHSECONDS" >"$dir/started"
    printf '%s' "${LOOP_WATCH_CPU:-}" >"$dir/cpu-source"
    printf '%s' "${LOOP_WATCH_ON_STOP:-}" >"$dir/on-stop"
    printf '%s' "$*" >"$dir/command"
    pwd >"$dir/cwd"
    : >"$dir/output"
    # The leader writes its pid (the session id), runs the command under the
    # run's own limit with no input and its output in the file, then writes its
    # exit status, or, when that limit stopped it, the status as expired.
    # shellcheck disable=SC2016 # expanded by the run's own bash
    setsid -f bash -c 'd=$1 own=$2 grace=$3; shift 3; echo "$$" >"$d/pid.tmp"; mv "$d/pid.tmp" "$d/pid"; timeout -k "$grace" "$own" "$@" >"$d/output" 2>&1 </dev/null; s=$?; f=status; if ((SECONDS >= own)) && ((s == 124 || s == 137)); then f=expired; fi; echo "$s" >"$d/$f.tmp"; mv "$d/$f.tmp" "$d/$f"' \
        watch "$dir" "$OWN_LIMIT" "$GRACE" "$@" </dev/null >/dev/null 2>&1
    local _
    for _ in {1..100}; do
        [[ -s $dir/pid ]] && break
        sleep 0.1
    done
    [[ -s $dir/pid ]] || die "the run did not start"
    echo "started in session $(<"$dir/pid"): poll it with watch.sh poll $dir"
}

poll() {
    (($# >= 1)) || usage
    dir=$1
    shift
    local wait=$WAIT quiet=$QUIET limit=$LIMIT
    while (($#)); do
        (($# >= 2)) && [[ $2 =~ ^[1-9][0-9]*$ ]] || usage
        case $1 in
            --wait) wait=$2 ;;
            --quiet) quiet=$2 ;;
            --limit) limit=$2 ;;
            *) usage ;;
        esac
        shift 2
    done
    [[ -s $dir/pid && -s $dir/started ]] || die "$dir holds no run: start one with watch.sh start $dir -- <command>"
    sid=$(<"$dir/pid")
    local started now procs out_moved sig proc_sig proc_moved since
    started=$(<"$dir/started")
    # Where the CPU time stood at the last look, and when it last moved: kept
    # in the run's directory, so a quiet spell runs on from one poll to the
    # next.
    proc_sig=$(cpu_now "$(scan)")
    proc_moved=$EPOCHSECONDS
    if [[ -s $dir/cpu ]]; then
        read -r sig since <"$dir/cpu"
        [[ $sig == "$proc_sig" ]] && proc_moved=$since
    fi
    echo "$proc_sig $proc_moved" >"$dir/cpu"

    SECONDS=0
    while :; do
        ended
        now=$EPOCHSECONDS
        ((now - started >= limit)) && final "timed out: past the run's overall limit of ${limit}s"
        procs=$(scan)
        if [[ -z $(pids_of "$procs" live) ]]; then
            sleep 0.2
            ended
            final "hung: the run's processes are gone, and it left no exit status"
        fi

        sig=$(cpu_now "$procs")
        if [[ $sig != "$proc_sig" ]]; then
            proc_sig=$sig
            proc_moved=$now
            echo "$proc_sig $proc_moved" >"$dir/cpu"
        fi
        out_moved=$(stat -c %Y "$dir/output")
        since=$((out_moved > proc_moved ? out_moved : proc_moved))
        ((now - since >= quiet)) && final "hung: neither the output nor the CPU time moved for ${quiet}s"

        if ((SECONDS >= wait)); then
            if ((now - out_moved < quiet)); then
                echo "running: the output grew $((now - out_moved))s ago, $((now - started))s into the run"
            else
                echo "slow: no output for $((now - out_moved))s, but the CPU time still rises, $((now - started))s into the run; load average $(load)"
            fi
            exit 75
        fi
        sleep "$TICK"
    done
}

# Stops a run that has no verdict yet; says so, and exits 0, when there is none
# to stop.
stop() {
    (($# == 1)) || usage
    dir=$1
    if [[ ! -s $dir/pid || -s $dir/status || -s $dir/verdict || -s $dir/expired ]]; then
        echo "no run going in $dir"
        return 0
    fi
    sid=$(<"$dir/pid")
    if [[ -z $(pids_of "$(scan)" live) ]]; then
        echo "no run going in $dir"
        return 0
    fi
    stop_run
    echo "stopped the run in $dir (session $sid)"
}

case ${1:-} in
    start)
        shift
        start "$@"
        ;;
    poll)
        shift
        poll "$@"
        ;;
    stop)
        shift
        stop "$@"
        ;;
    *) usage ;;
esac
