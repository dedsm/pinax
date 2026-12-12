#!/usr/bin/env bash
# run.sh: run a workflow's list of commands, detached, and print one small JSON
# result for them. The feat and review workflows (feat.js, review.js, beside
# it) have no shell of their own: each gives an agent one start command and
# one poll command, and the agent returns what the last poll printed,
# verbatim. The procedure (the order, the stamps, the verdicts, the facts the
# workflow decides by) is here, not in a prompt, and no output text ever
# passes through an agent: an agent that needs a run's output reads its file.
#
#   run.sh start <dir> -C <checkout> [--red ERE --not-red ERE] [--cpu COMMAND] [--on-stop COMMAND] -- [--long] [--fact red|last] <command>…
#       Starts the commands in a session of their own, detached, and returns
#       at once. Each <command> is one argument, a shell command line that
#       bash runs from <checkout> (required: whoever types the start may be
#       anywhere), with no input and its output and its errors together. <dir>
#       (absolute, or relative to <checkout>; made here, with every directory
#       above it, one per run)
#       keeps the run's files, the command list among them. The commands run
#       in the order given, every one even after one fails:
#         --long        a long run (the full check, a test run): through
#                       watch.sh, beside this script, started and polled to
#                       its verdict: done, hung or timed out;
#         --fact red    the run's fact is `red` when it ended done, failed
#                       (an exit status other than 0, 124 or 137), its output
#                       has a line --red matches and none --not-red matches;
#                       else `no`;
#         --fact last   the run's fact is the last line of its output that is
#                       not empty, cut to 120 characters, every character
#                       outside [A-Za-z0-9 ._:/=+,@-] shown as `?`;
#       a command with no fact has an empty one. --cpu names the command
#       watch.sh reads a long run's CPU time from (see watch.sh); without it,
#       watch.sh sums the run's process tree. --on-stop names a command run
#       (from the same directory, with the stopped run's directory as $1) after
#       a hung or timed-out long run is stopped, and after `run.sh stop` stops
#       a run: a project's teardown (containers, say).
#       Start prints the list's digest (`digest <16 hex digits>`) on its last
#       line, whatever it did, so whoever typed the command can check it
#       against the digest it expects at once, never only once the run ended.
#       Start is idempotent: when <dir> already holds the same list (the
#       patterns, each mark and fact, each command) and its run still goes,
#       has ended, or has not started yet (a start late on a loaded machine,
#       within START_DEADLINE of the list's making), it starts nothing and says
#       so. When <dir> holds another list, a run that died before its end, or
#       one whose driver never started, that run is stopped and the directory
#       is moved aside, to <dir>.stale-<k>, before the new one is made: two
#       live runs never share a directory, and no earlier result passes for
#       this start's.
#   run.sh poll <dir> [--wait S]
#       Waits in the foreground, --wait seconds at most (9 minutes), and
#       prints one compact JSON object:
#         {"final":<bool>,"count":<n>,"digest":"…","t0":"<time>","moved":<k>,"sig":"…",
#          "runs":[[<n>,"<verdict>",<exit>,<start>,<end>,"<load>","<fact>"],…]}
#       count is the number of commands start was given and digest the first
#       16 hex digits of the sha256 of its list (`red`, the --red ERE,
#       `notred`, the --not-red ERE, `cpu`, the --cpu command, `onstop`, the
#       --on-stop command, `checkout`, the -C checkout, then each mark, plain
#       or long, each fact,
#       none, red or last, and each command, every one followed by a NUL
#       byte). t0 is the UTC time the driver started; each run's start and
#       end are seconds after it, its load the load average after it (or the
#       one watch.sh saw a hung or timed-out run under). moved is the number of
#       earlier directories start moved aside to make this one (a loop fault).
#       sig is the same digest of t0, a newline, moved, a newline and the runs
#       array exactly as printed: a workflow
#       derives digest and sig again from what an agent relays, so the agent
#       can neither drop, reorder nor invent a run, a stamp, a verdict or a
#       fact. The poll holds no command and no output text (the workflow knows
#       its commands, and each run's whole output is <dir>/out/<n>), so it
#       stays under the 2,000 characters a command-output filter (rtk) keeps,
#       even for 25 runs.
#       final is false while a command still runs (runs then holds those that
#       ended), and poll exits 75 (poll again). It is true once the run is
#       over: poll exits 0 when every command ended, 1 when the run was stopped,
#       its driver died before the last one, or it never started within
#       START_DEADLINE (runs holds those that ended), and 2 when <dir> holds no
#       run: count is then 0 and runs empty. Poll changes nothing: on a run
#       that ended it prints the same every time. A usage error prints no JSON
#       and exits 2.
#   run.sh stop <dir>
#       Stops the run in <dir> if it is still going (one no poll saw to the
#       end): its driver and the command it runs, then each of its long runs
#       (watch.sh stop), so a second run never shares the worktree with it.
#   run.sh drive <dir> <born> <mark> <fact> <command>…
#       start's own: the driver it starts, detached; never called otherwise.
#
# A plain command's verdict is done, or timed out when it exits 124 or 137 (its
# timeout stopped it, or had to kill it). A long run's is watch.sh's: done,
# with the command's exit status and its output in <dir>/out/<n>; hung or
# timed out, exit 124, and watch.sh's verdict in <dir>/out/<n> as it printed
# it (the run's processes as they were and the output's last lines). A long
# run watch.sh could not start or poll is done, with watch.sh's exit status
# and what it printed.
#
# LOOP_RUN_WAIT overrides poll's 9 minutes, LOOP_RUN_START_WAIT how long start
# waits for its driver (in tenths of a second), LOOP_RUN_START_DEADLINE how
# long a run may take to start (in seconds), LOOP_RUN_START_DELAY delays the
# driver, LOOP_RUN_PID_DELAY delays it between its check of the directory and
# the pid it writes there, and LOOP_RUN_DIE_ONCE (a file) makes the first
# driver die before it starts: for the workflows' offline tests (workflows/test/), never for a
# build.
set -euo pipefail

WAIT=${LOOP_RUN_WAIT:-540}
TICK=1
# How long start waits for its driver to write its pid, in tenths of a second.
START_WAIT=${LOOP_RUN_START_WAIT:-300}
# How long a run may take to start, from its list's making, before it counts as
# never started.
START_DEADLINE=${LOOP_RUN_START_DEADLINE:-60}

usage() {
    echo "usage: run.sh start <dir> -C <checkout> [--red ERE --not-red ERE] [--cpu COMMAND] [--on-stop COMMAND] -- [--long] [--fact red|last] <command>… | run.sh poll <dir> [--wait S] | run.sh stop <dir>" >&2
    exit 2
}
die() {
    echo "run.sh: $*" >&2
    exit 2
}

here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
self=$here/$(basename "${BASH_SOURCE[0]}")
watch=$here/watch.sh

# The first 16 hex digits of the sha256 of standard input.
digest16() {
    local d
    d=$(sha256sum | cut -c 1-16)
    printf '%s' "$d"
}

# The lock that start and a driver take on a run directory: start while it
# checks, moves aside and makes the directory, a driver while it checks that
# the directory is still its own and writes its pid there, so a driver never
# writes into a directory a later start made. A file beside the directory, by
# its absolute path.
lock_dir() {
    local parent
    parent=$(cd "$(dirname -- "$1")" && pwd)
    exec 9>>"$parent/.$(basename -- "$1").lock"
    flock 9
}
unlock_dir() {
    flock -u 9
    exec 9>&-
}

# The time, in seconds since the epoch, and the load average (1, 5 and 15
# minutes), now.
stamp() {
    local l1 l2 l3 rest
    nows=$(date -u +%s)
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

# Whether the run's list was made more than START_DEADLINE seconds ago.
overdue() {
    local born
    [[ -s $dir/born ]] || return 0
    born=$(<"$dir/born")
    ((EPOCHSECONDS - ${born%%.*} > START_DEADLINE))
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
        on_stop "$dir"
    else
        echo "no run going in $dir"
    fi
    for w in "$dir"/watch/*; do
        if [[ -d $w ]]; then
            "$watch" stop "$w" || true
        fi
    done
}

# The project's command after a run is stopped (--on-stop), with the run's
# directory as $1, from the directory the run started in; its output goes to
# <run dir>/on-stop.log, and its failure changes nothing.
on_stop() {
    local hook=''
    [[ -s $dir/on-stop ]] && hook=$(<"$dir/on-stop")
    [[ -n $hook ]] || return 0
    (cd "$(<"$dir/cwd")" && bash -c "$hook" _ "$1") >>"$dir/on-stop.log" 2>&1 </dev/null || true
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
    LOOP_WATCH_CPU=$(<"$dir/cpu") LOOP_WATCH_ON_STOP=$(<"$dir/on-stop") "$watch" start "$w" -- bash -c "$command" >"$text" 2>&1 || status=$?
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
    if [[ $verdict != 'done' ]]; then
        status=124
        if [[ $first =~ load\ average\ ([0-9.]+\ [0-9.]+\ [0-9.]+) ]]; then
            load=${BASH_REMATCH[1]}
        fi
    fi
    if [[ $verdict == 'done' && $first == 'done: exit '* && -f $w/output ]]; then
        cp -- "$w/output" "$out"
    else
        cp -- "$text" "$out"
    fi
}

# The fact of the run just ended, as its mark asks (see red and last above).
fact_of() {
    fact=
    case $1 in
        red)
            fact=no
            if [[ $verdict == 'done' ]] && ((status != 0 && status != 124 && status != 137)) &&
                grep -aEq -- "$(<"$dir/red")" "$out" && ! grep -aEq -- "$(<"$dir/not-red")" "$out"; then
                fact=red
            fi
            ;;
        last)
            fact=$(grep -a . "$out" | tail -n 1 || true)
            fact=$(printf '%s' "$fact" | LC_ALL=C tr -c 'A-Za-z0-9 ._:/=+,@-' '?' | cut -c 1-120)
            ;;
        *) ;;
    esac
}

# Runs each command given (a mark, plain or long, a fact, then the command),
# in order, stamping before the first and after each, and writes each run's
# JSON array (runs/<n>.json, whole or not at all), then done. Start runs it
# detached, as the leader of a session of its own. A driver whose directory
# was moved aside and made again before it started (born differs) does
# nothing.
drive() {
    dir=$1
    local born=$2
    shift 2
    if [[ -n ${LOOP_RUN_DIE_ONCE:-} && ! -e $LOOP_RUN_DIE_ONCE ]]; then
        : >"$LOOP_RUN_DIE_ONCE"
        exit 1
    fi
    sleep "${LOOP_RUN_START_DELAY:-0}"
    lock_dir "$dir"
    [[ -s $dir/born && $(<"$dir/born") == "$born" ]] || exit 0
    local i=0 mark fact_mark command status verdict load out began t0s nows loadavg fact
    sleep "${LOOP_RUN_PID_DELAY:-0}"
    stamp
    t0s=$nows
    date -u -d "@$t0s" +%Y-%m-%dT%H:%M:%SZ >"$dir/t0" 2>/dev/null || date -u -r "$t0s" +%Y-%m-%dT%H:%M:%SZ >"$dir/t0"
    echo "$$" >"$dir/pid.tmp"
    mv "$dir/pid.tmp" "$dir/pid"
    unlock_dir
    began=0
    while (($# >= 3)); do
        mark=$1 fact_mark=$2 command=$3
        shift 3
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
        fact_of "$fact_mark"
        printf '[%d,"%s",%d,%d,%d,"%s","%s"]' "$i" "$verdict" "$status" "$began" "$((nows - t0s))" "$load" "$fact" >"$dir/runs/$i.tmp"
        mv "$dir/runs/$i.tmp" "$dir/runs/$i.json"
        began=$((nows - t0s))
    done
    : >"$dir/done"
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

start() {
    (($# >= 3)) || usage
    dir=$1
    shift
    local red='' notred='' cpu='' onstop='' checkout=''
    while (($#)) && [[ $1 != -- ]]; do
        (($# >= 2)) || usage
        case $1 in
            --red) red=$2 ;;
            --not-red) notred=$2 ;;
            --cpu) cpu=$2 ;;
            --on-stop) onstop=$2 ;;
            -C) checkout=$2 ;;
            *) usage ;;
        esac
        shift 2
    done
    [[ ${1:-} == -- ]] || usage
    shift
    (($#)) || usage
    local -a given=()
    local mark fact n=0
    while (($#)); do
        mark=plain fact=none
        if [[ $1 == --long ]]; then
            mark=long
            shift
        fi
        if [[ ${1:-} == --fact ]]; then
            (($# >= 2)) || usage
            case $2 in red | last) fact=$2 ;; *) usage ;; esac
            shift 2
        fi
        (($#)) || usage
        given+=("$mark" "$fact" "$1")
        n=$((n + 1))
        shift
    done
    [[ -n $red && -n $notred ]] || [[ -z $red && -z $notred ]] || die "--red and --not-red go together"
    [[ -n $checkout ]] || die "-C <checkout> is required: the commands run from there, wherever start is called from"
    cd -- "$checkout" 2>/dev/null || die "no checkout at $checkout"
    command -v setsid >/dev/null || die "no setsid here (util-linux): the commands cannot be detached"
    command -v flock >/dev/null || die "no flock here (util-linux): a start and a driver could race"
    local at=$dir k=1 list born moved=0 digest
    list=$(printf '%s\0' red "$red" notred "$notred" cpu "$cpu" onstop "$onstop" checkout "$checkout" "${given[@]}" | od -An -v -tx1 | tr -d ' \n')
    digest=$(printf '%s\0' red "$red" notred "$notred" cpu "$cpu" onstop "$onstop" checkout "$checkout" "${given[@]}" | digest16)
    mkdir -p -- "$(dirname -- "$dir")"
    lock_dir "$dir"
    # A directory already there is an earlier start's. With the same list, and
    # a run that still goes, has ended, or has not started yet within the
    # deadline, it is this start's: nothing starts again. Otherwise (another
    # list, a driver that died, one that never started) its run is stopped and
    # it is moved aside.
    if [[ -e $dir ]]; then
        if [[ -d $dir && -s $dir/list && $(<"$dir/list") == "$list" ]]; then
            unlock_dir
            wait_pid
            lock_dir "$dir"
            if [[ -e $dir/done ]] || alive; then
                unlock_dir
                echo "already started in $at, with the same $n command(s): poll them with run.sh poll $at"
                echo "digest $digest"
                return 0
            fi
            if [[ ! -s $dir/pid ]] && ! overdue; then
                unlock_dir
                echo "already started in $at, with the same $n command(s), and still starting: poll them with run.sh poll $at"
                echo "digest $digest"
                return 0
            fi
        fi
        if [[ -d $dir ]]; then
            stop_run >&2
            if alive; then
                unlock_dir
                die "the run in $dir could not be stopped: start this one in a new directory"
            fi
        fi
        while [[ -e $dir.stale-$k ]]; do k=$((k + 1)); done
        mv -- "$dir" "$dir.stale-$k"
        echo "run.sh: moved the earlier $dir aside, to $dir.stale-$k" >&2
        moved=1
    fi
    mkdir -- "$dir" || die "$dir could not be made"
    dir=$(cd "$dir" && pwd)
    mkdir "$dir/runs" "$dir/out" "$dir/watch"
    born=$EPOCHSECONDS.$$
    printf '%s' "$born" >"$dir/born"
    printf '%s' "$red" >"$dir/red"
    printf '%s' "$notred" >"$dir/not-red"
    printf '%s' "$cpu" >"$dir/cpu"
    printf '%s' "$onstop" >"$dir/on-stop"
    pwd >"$dir/cwd"
    echo "$moved" >"$dir/moved"
    echo "$n" >"$dir/count"
    printf '%s' "$digest" >"$dir/digest"
    # The list last: a directory with it is a whole start's.
    printf '%s' "$list" >"$dir/list"
    unlock_dir
    setsid -f bash "$self" drive "$dir" "$born" "${given[@]}" </dev/null >"$dir/log" 2>&1
    wait_pid
    if [[ ! -s $dir/pid ]]; then
        echo "started $n command(s), still starting (see $dir/log): poll them with run.sh poll $at"
    else
        echo "started $n command(s) in session $(<"$dir/pid"): poll them with run.sh poll $at"
    fi
    echo "digest $digest"
}

# The JSON result: final or not, then the runs that ended, in order.
result() {
    local i=1 sep='' runs='' t0='' moved=0
    while [[ -s $dir/runs/$i.json ]]; do
        runs+=$sep$(<"$dir/runs/$i.json")
        sep=','
        i=$((i + 1))
    done
    runs="[$runs]"
    [[ -s $dir/t0 ]] && t0=$(<"$dir/t0")
    [[ -s $dir/moved ]] && moved=$(<"$dir/moved")
    printf '{"final":%s,"count":%d,"digest":"%s","t0":"%s","moved":%d,"sig":"%s","runs":%s}\n' \
        "$1" "$(<"$dir/count")" "$(<"$dir/digest")" "$t0" "$moved" "$(printf '%s\n%s\n%s' "$t0" "$moved" "$runs" | digest16)" "$runs"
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
    # this poll's time. Past the deadline it never started: final, exit 1.
    if [[ -s $dir/list && -s $dir/count && ! -s $dir/pid ]]; then
        while [[ ! -s $dir/pid ]] && ((SECONDS < wait)) && ! overdue; do sleep 1; done
        if [[ ! -s $dir/pid ]]; then
            if overdue; then
                result true
                echo "run.sh: the commands in $dir never started (see $dir/log): start them again" >&2
                exit 1
            fi
            result false
            echo "run.sh: the commands in $dir have not started yet: poll again" >&2
            exit 75
        fi
    fi
    if [[ ! -s $dir/pid || ! -s $dir/count ]]; then
        printf '{"final":true,"count":0,"digest":"","t0":"","moved":0,"sig":"","runs":[]}\n'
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
            echo "run.sh: the run in $dir ended before its last command (stopped, or its driver died; see $dir/log)" >&2
            exit 1
        fi
        if ((SECONDS >= wait)); then
            result false
            exit 75
        fi
        sleep "$TICK"
    done
}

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
