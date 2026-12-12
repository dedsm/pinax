#!/usr/bin/env bash
# run.sh: run a workflow's list of commands, detached, and print one small JSON
# result for them. The feat and review workflows (feat.js, review.js, beside
# it) have no shell of their own: each gives an agent one start command, one
# poll command and the reads it needs, and the agent returns what they print,
# verbatim. The procedure (the order, the stamps, the verdicts, the output) is
# here, not in a prompt.
#
#   run.sh start <dir> -- [--long] <command> [[--long] <command>]…
#       Starts the commands in a session of their own, detached, and returns
#       at once. Each <command> is one argument, a shell command line that
#       bash runs from the directory start was called in, with no input and
#       its output and its errors together. <dir> (relative to that directory,
#       or absolute; made here, with every directory above it, one per run)
#       keeps the run's files, the command list among them. Start is
#       idempotent: when <dir> already holds the same command list and its run
#       still goes or has ended (a relay that started it and died, or a
#       resumed workflow), it starts nothing and says so; it waits up to 30
#       seconds for a run that is still starting, so a late start is no
#       failure. When <dir> holds another list, or a run that died before its
#       end, that run is stopped and the directory is moved aside, to
#       <dir>.stale-<k>, before the new one is made: two live runs never share
#       a directory, and no earlier result passes for this start's. The
#       commands run in the order given, every one even after one fails:
#         --long <command>   a long run (the full check, a test run): through
#                            watch.sh, beside this script, started and polled
#                            to its verdict: done, hung or timed out;
#         <command>          run as it is, under the timeout the workflow
#                            wrote into it.
#   run.sh poll <dir> [--wait S]
#       Waits in the foreground, --wait seconds at most (9 minutes), and
#       prints one compact JSON object, no output text in it, so it stays far
#       under the 2,000 characters a command-output filter (rtk) would cut:
#         {"final":<bool>,"count":<n>,"digest":"…","sig":"…",
#          "runs":[{"n","command","verdict","exit","bytes","load","start",
#                   "end","output_file"},…]}
#       count is the number of commands start was given, digest the first 16
#       hex digits of the sha256 of its list (each mark, plain or long, and
#       each command, every one followed by a NUL byte), sig the same of the
#       runs array exactly as printed: a workflow derives both again from what
#       a relay gives it, so a relay can neither drop, reorder nor invent a
#       run, a stamp or a status. bytes is the size of the run's whole output.
#       final is false while a command still runs: runs then holds those that
#       ended, and poll exits 75 (poll again). It is true once the run is
#       over: poll exits 0 when every command ended, 1 when the run was
#       stopped or its driver died before the last one (runs holds those that
#       ended), and 2 when <dir> holds no run (none was started there): count
#       is then 0 and runs empty. Poll changes nothing: on a run that ended it
#       prints the same every time. A usage error prints no JSON and exits 2.
#   run.sh tail <dir> <n> [--lines N] [--keep ERE]
#       Prints run <n>'s output, the part a workflow reads: first its lines
#       that match the extended regular expression ERE (at most 6, each once),
#       then its last N lines (20), each line cut to 200 characters, trailing
#       empty lines dropped, and the oldest of the last lines dropped until all
#       of it fits in 1,800 bytes; last, on a line of its own,
#       `-- run <n>: <shown> of <total> bytes`: the bytes of what it printed
#       above (its lines joined by newlines, no newline after the last) and of
#       the whole output, so a workflow can tell a read cut on its way from a
#       whole one. Exits 2 when run <n> left no output file.
#   run.sh stop <dir>
#       Stops the run in <dir> if it is still going (one no poll saw to the
#       end): its driver and the command it runs, then each of its long runs
#       (watch.sh stop), so a second run never shares the worktree with it.
#   run.sh drive <dir> <mark> <command>…
#       start's own: the driver it starts, detached; never called otherwise.
#
# Each run gives its number, its command byte for byte as it was given (no
# marker), its exit status, its verdict, its start, its end and the load, and
# output_file, the file that keeps its whole output: <dir>/out/<n>, <dir> as
# start was given it. run.sh stamps the UTC time and the load average itself,
# before the first command and after each: a run's start is the stamp before
# it, and its end and its load the stamp after it. The verdict of a plain
# command is done, or timed out when it exits 124 or 137 (its timeout stopped
# it, or had to kill it). A long run's is watch.sh's: done, with the command's
# exit status, its output in output_file; hung or timed out, exit 124, the load
# watch.sh saw it under, and watch.sh's verdict in output_file as it printed it
# (the run's processes as they were and the output's last lines). A long run
# watch.sh could not start or poll is done, with watch.sh's exit status and
# what it printed.
#
# LOOP_RUN_WAIT overrides poll's 9 minutes, LOOP_RUN_START_WAIT how long start
# waits for its driver (in tenths of a second) and LOOP_RUN_START_DELAY delays
# the driver: for the workflows' offline tests (workflows/test/), never for a
# build.
set -euo pipefail

WAIT=${LOOP_RUN_WAIT:-540}
TICK=1
# How long start waits for its driver to write its pid, in tenths of a second.
START_WAIT=${LOOP_RUN_START_WAIT:-300}
# What tail prints: the matched lines at most, the last lines by default, the
# width of a line and the whole print.
KEEP_MAX=6
LINES=20
WIDTH=200
MAX=1800

usage() {
    echo "usage: run.sh start <dir> -- [--long] <command>… | run.sh poll <dir> [--wait S] | run.sh tail <dir> <n> [--lines N] [--keep ERE] | run.sh stop <dir>" >&2
    exit 2
}
die() {
    echo "run.sh: $*" >&2
    exit 2
}

here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
self=$here/$(basename "${BASH_SOURCE[0]}")
watch=$here/watch.sh

# A string as JSON: quotes, backslashes and control characters escaped; other
# bytes as they are.
json() {
    local LC_ALL=C s=$1 c i
    s=${s//\\/\\\\}
    s=${s//\"/\\\"}
    s=${s//$'\n'/\\n}
    s=${s//$'\t'/\\t}
    s=${s//$'\r'/\\r}
    s=${s//$'\b'/\\b}
    s=${s//$'\f'/\\f}
    if [[ $s == *[$'\001'-$'\037']* ]]; then
        for ((i = 1; i < 32; i++)); do
            printf -v c %b "\\$(printf %03o "$i")"
            if [[ $s == *"$c"* ]]; then
                s=${s//"$c"/$(printf '\\u%04x' "$i")}
            fi
        done
    fi
    printf '"%s"' "$s"
}

# The first 16 hex digits of the sha256 of standard input.
digest16() {
    local d
    d=$(sha256sum | cut -c 1-16)
    printf '%s' "$d"
}

# The UTC time and the load average (1, 5 and 15 minutes), now.
stamp() {
    local l1 l2 l3 rest
    now=$(date -u +%Y-%m-%dT%H:%M:%SZ)
    read -r l1 l2 l3 rest </proc/loadavg
    loadavg="$l1 $l2 $l3"
}

# Whether the run's driver still runs: its pid, the session it leads.
alive() {
    local pid line rest state sid
    [[ -s $dir/pid ]] || return 1
    pid=$(<"$dir/pid")
    [[ $pid =~ ^[0-9]+$ && -r /proc/$pid/stat ]] || return 1
    read -r line <"/proc/$pid/stat" 2>/dev/null || return 1
    rest=${line##*) }
    read -r state _ _ sid _ <<<"$rest"
    [[ $sid == "$pid" && $state != [ZX] ]]
}

# The live processes of a session, by one read of /proc.
session_pids() {
    cat /proc/[0-9]*/stat 2>/dev/null |
        awk -v sid="$1" '{ s = $0; sub(/.*\) /, "", s); split(s, f, " "); if (f[4] == sid && f[1] !~ /^[ZX]$/) print $1 }' ||
        true
}

# Stops a session: TERM to its processes, KILL to what is left after 5
# seconds.
stop_session() {
    local -a pids
    local _
    mapfile -t pids < <(session_pids "$1")
    ((${#pids[@]} == 0)) && return 0
    kill -TERM "${pids[@]}" 2>/dev/null || true
    for _ in {1..50}; do
        mapfile -t pids < <(session_pids "$1")
        ((${#pids[@]} == 0)) && return 0
        sleep 0.1
    done
    kill -KILL "${pids[@]}" 2>/dev/null || true
}

# Stops the run in $dir and each long run it started; says what it did.
stop_run() {
    local w
    if [[ ! -e $dir/done ]] && alive; then
        stop_session "$(<"$dir/pid")"
        echo "stopped the run in $dir (session $(<"$dir/pid"))"
    else
        echo "no run going in $dir"
    fi
    for w in "$dir"/watch/*; do
        if [[ -d $w ]]; then
            "$watch" stop "$w" || true
        fi
    done
}

# One command as it is: its exit status, and its verdict from it.
plain() {
    status=0
    bash -c "$command" </dev/null >"$out" 2>&1 || status=$?
    verdict='done'
    if ((status == 124 || status == 137)); then
        verdict='timed out'
    fi
}

# One long command, through watch.sh: started, then polled until its verdict
# is neither running nor slow (poll exits 75 while it is either). Its output
# file is the command's output when it ended, else what watch.sh printed.
long() {
    local w=$dir/watch/$i first='' text=$out.watch
    status=0
    "$watch" start "$w" -- bash -c "$command" >"$text" 2>&1 || status=$?
    if ((status == 0)); then
        while :; do
            status=0
            "$watch" poll "$w" >"$text" 2>&1 || status=$?
            ((status == 75)) || break
        done
    fi
    verdict='done'
    read -r first <"$text" || true
    case $first in
        'hung'*) verdict=hung ;;
        'timed out'*) verdict='timed out' ;;
        *) ;;
    esac
    if [[ $verdict != 'done' && $first =~ load\ average\ ([0-9.]+\ [0-9.]+\ [0-9.]+) ]]; then
        load=${BASH_REMATCH[1]}
    fi
    if [[ $verdict == 'done' && $first == 'done: exit '* && -f $w/output ]]; then
        cp -- "$w/output" "$out"
    else
        cp -- "$text" "$out"
    fi
}

# Runs each command given (a mark, plain or long, then the command), in order,
# stamping before the first and after each, and writes each run's JSON object
# (runs/<n>.json, whole or not at all), then done. Start runs it detached, as
# the leader of a session of its own.
drive() {
    dir=$1
    shift
    # LOOP_RUN_START_DELAY: seconds the driver waits before it starts, a late
    # start on a loaded machine, for the offline tests only.
    sleep "${LOOP_RUN_START_DELAY:-0}"
    echo "$$" >"$dir/pid.tmp"
    mv "$dir/pid.tmp" "$dir/pid"
    local shown i=0 mark command status verdict load out began bytes
    shown=$(<"$dir/shown")
    stamp
    began=$now
    while (($# >= 2)); do
        mark=$1 command=$2
        shift 2
        i=$((i + 1))
        out=$dir/out/$i
        load=
        if [[ $mark == long ]]; then
            long
        else
            plain
        fi
        stamp
        [[ -n $load ]] || load=$loadavg
        bytes=$(wc -c <"$out")
        printf '{"n":%d,"command":%s,"verdict":"%s","exit":%d,"bytes":%d,"load":%s,"start":"%s","end":"%s","output_file":%s}' \
            "$i" "$(json "$command")" "$verdict" "$status" "$bytes" "$(json "$load")" "$began" "$now" "$(json "$shown/out/$i")" >"$dir/runs/$i.tmp"
        mv "$dir/runs/$i.tmp" "$dir/runs/$i.json"
        began=$now
    done
    : >"$dir/done"
}

start() {
    (($# >= 3)) || usage
    dir=$1
    [[ $2 == -- ]] || usage
    shift 2
    local -a given=()
    local mark
    while (($#)); do
        mark=plain
        if [[ $1 == --long ]]; then
            mark=long
            shift
        fi
        (($#)) || usage
        given+=("$mark" "$1")
        shift
    done
    command -v setsid >/dev/null || die "no setsid here (util-linux): the commands cannot be detached"
    local at=$dir k=1 list
    list=$(printf '%s\0' "${given[@]}" | od -An -v -tx1 | tr -d ' \n')
    mkdir -p -- "$(dirname -- "$dir")"
    # A directory already there is an earlier start's. With the same command
    # list, and a run that still goes, has ended, or has not written its pid
    # yet (a start late on a loaded machine), it is this start's: nothing
    # starts again, so a driver that starts late never shares its directory
    # with another. Otherwise (another list, or a driver that died) its run is
    # stopped and it is moved aside, so its result never passes for this
    # start's and its run never shares the new directory.
    if [[ -e $dir ]]; then
        if [[ -d $dir && -s $dir/list && $(<"$dir/list") == "$list" ]]; then
            wait_pid
            if [[ -e $dir/done ]] || alive; then
                echo "already started in $at, with the same $((${#given[@]} / 2)) command(s): poll them with run.sh poll $at"
                return 0
            fi
            if [[ ! -s $dir/pid ]]; then
                echo "already started in $at, with the same $((${#given[@]} / 2)) command(s), and still starting: poll them with run.sh poll $at"
                return 0
            fi
        fi
        if [[ -d $dir ]]; then
            stop_run >&2
            if alive; then
                die "the run in $dir could not be stopped: start this one in a new directory"
            fi
        fi
        while [[ -e $dir.stale-$k ]]; do k=$((k + 1)); done
        mv -- "$dir" "$dir.stale-$k"
        echo "run.sh: moved the earlier $dir aside, to $dir.stale-$k" >&2
    fi
    mkdir -- "$dir" || die "$dir could not be made"
    dir=$(cd "$dir" && pwd)
    mkdir "$dir/runs" "$dir/out" "$dir/watch"
    printf '%s' "${at%/}" >"$dir/shown"
    echo "$((${#given[@]} / 2))" >"$dir/count"
    printf '%s\0' "${given[@]}" | digest16 >"$dir/digest"
    # The list last: a directory with it is a whole start's.
    printf '%s' "$list" >"$dir/list"
    setsid -f bash "$self" drive "$dir" "${given[@]}" </dev/null >"$dir/log" 2>&1
    wait_pid
    if [[ ! -s $dir/pid ]]; then
        echo "started $((${#given[@]} / 2)) command(s), still starting (see $dir/log): poll them with run.sh poll $at"
        return 0
    fi
    echo "started $((${#given[@]} / 2)) command(s) in session $(<"$dir/pid"): poll them with run.sh poll $at"
}

# Waits, START_WAIT tenths of a second at most, for the driver's pid.
wait_pid() {
    local t
    for ((t = 0; t < START_WAIT; t++)); do
        [[ -s $dir/pid ]] && return 0
        sleep 0.1
    done
    return 0
}

# The result: each run that ended, in order, whether the run is over, the
# command list's count and digest, and the runs' sig.
result() {
    local n=1 sep='' runs='' count digest sig
    while [[ -s $dir/runs/$n.json ]]; do
        runs+=$sep$(<"$dir/runs/$n.json")
        sep=','
        n=$((n + 1))
    done
    runs="[$runs]"
    count=$(<"$dir/count")
    digest=$(<"$dir/digest")
    sig=$(printf '%s' "$runs" | digest16)
    printf '{"final":%s,"count":%d,"digest":"%s","sig":"%s","runs":%s}\n' "$1" "$count" "$digest" "$sig" "$runs"
}

poll() {
    (($# >= 1)) || usage
    dir=$1
    shift
    local wait=$WAIT
    while (($#)); do
        (($# >= 2)) && [[ $2 =~ ^[1-9][0-9]*$ ]] || usage
        case $1 in
            --wait) wait=$2 ;;
            *) usage ;;
        esac
        shift 2
    done
    SECONDS=0
    # A start whose driver has not written its pid yet: wait for it, within
    # this poll's time; still none, and the result is not final.
    if [[ -s $dir/list && ! -s $dir/pid ]]; then
        while [[ ! -s $dir/pid ]] && ((SECONDS < wait)); do sleep 1; done
        if [[ ! -s $dir/pid ]]; then
            printf '{"final":false,"count":%d,"digest":"%s","sig":"","runs":[]}\n' "$(<"$dir/count")" "$(<"$dir/digest")"
            echo "run.sh: the commands in $dir have not started yet: poll again" >&2
            exit 75
        fi
    fi
    if [[ ! -s $dir/pid || ! -s $dir/count ]]; then
        printf '{"final":true,"count":0,"digest":"","sig":"","runs":[]}\n'
        echo "run.sh: $dir holds no run: start one with run.sh start $dir -- <command>…" >&2
        exit 2
    fi
    while :; do
        if [[ -e $dir/done ]]; then
            result true
            exit 0
        fi
        if ! alive; then
            if [[ -e $dir/done ]]; then
                result true
                exit 0
            fi
            result true
            echo "run.sh: the run in $dir ended before its last command: it was stopped, or its driver died (see $dir/log)" >&2
            exit 1
        fi
        if ((SECONDS >= wait)); then
            result false
            exit 75
        fi
        sleep "$TICK"
    done
}

# Output made safe to relay: invalid UTF-8 dropped, and every control
# character but a tab and a newline.
clean() {
    { iconv -c -f UTF-8 -t UTF-8 2>/dev/null || cat; } | tr -d '\000-\010\013-\037\177'
}

# A string's length in bytes, in REPLY.
bytes_of() {
    local LC_ALL=C
    REPLY=${#1}
}

# Run <n>'s output as a workflow reads it: the matched lines, then the last
# lines, each cut to WIDTH, the oldest last lines dropped to fit in MAX.
tail_run() {
    (($# >= 2)) || usage
    dir=$1
    local n=$2 lines=$LINES keep='' f line
    local -i k total=0
    [[ $n =~ ^[1-9][0-9]*$ ]] || usage
    shift 2
    while (($#)); do
        (($# >= 2)) || usage
        case $1 in
            --lines)
                [[ $2 =~ ^[1-9][0-9]*$ ]] || usage
                lines=$2
                ;;
            --keep) keep=$2 ;;
            *) usage ;;
        esac
        shift 2
    done
    f=$dir/out/$n
    [[ -f $f ]] || die "run $n in $dir left no output file"
    # Characters, not bytes, for the cut; valid UTF-8 and no control character
    # but a tab, so a relay can give back exactly what was printed.
    local LC_ALL=C.UTF-8
    local -a kept=() last=()
    if [[ -n $keep ]]; then
        mapfile -t kept < <(clean <"$f" | grep -aE -- "$keep" | awk '!seen[$0]++' | head -n "$KEEP_MAX" || true)
    fi
    mapfile -t last < <(tail -n "$lines" -- "$f" | clean)
    while ((${#last[@]})) && [[ -z ${last[-1]} ]]; do unset 'last[-1]'; done
    for k in "${!kept[@]}"; do
        line=${kept[k]}
        kept[k]=${line:0:WIDTH}
        bytes_of "${kept[k]}"
        total+=$((REPLY + 1))
    done
    for k in "${!last[@]}"; do
        line=${last[k]}
        last[k]=${line:0:WIDTH}
        bytes_of "${last[k]}"
        total+=$((REPLY + 1))
    done
    while ((total > MAX && ${#last[@]} > 0)); do
        bytes_of "${last[0]}"
        total=$((total - REPLY - 1))
        last=("${last[@]:1}")
    done
    local -a body=("${kept[@]}" "${last[@]}")
    local text='' size whole
    if ((${#body[@]})); then
        text=$(printf '%s\n' "${body[@]}")
        printf '%s\n' "$text"
    fi
    size=$(printf '%s' "$text" | wc -c)
    whole=$(wc -c <"$f")
    echo "-- run $n: $((size)) of $((whole)) bytes"
}

# Stops a run that is still going, and each long run it started; says what it
# did, and exits 0 when there was nothing to stop.
stop() {
    (($# == 1)) || usage
    dir=$1
    if [[ ! -s $dir/pid ]]; then
        echo "no run in $dir"
        return 0
    fi
    stop_run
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
    tail)
        shift
        tail_run "$@"
        ;;
    stop)
        shift
        stop "$@"
        ;;
    drive)
        shift
        drive "$@"
        ;;
    *) usage ;;
esac
