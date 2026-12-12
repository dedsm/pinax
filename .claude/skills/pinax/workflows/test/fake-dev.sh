#!/usr/bin/env bash
# The workflows' offline tests' stand-in for scripts/dev. It takes exactly the arguments scripts/dev takes (`test
# <path>…`, `check`, `check --nix`; anything else is a usage error, exit 2) and answers as cargo would, from the files:
# a test file is red when it asserts answer() is 42 and src/lib.rs does not return 42, and a compile error when it holds
# compile_error!; a path that is no test file says so as scripts/dev does. `check` answers from a mode the scenario sets
# in <git dir>/fake/check: pass, fail, huge, slow, busy, busy-setsid, sleep8, hang-once or hang. FAKE_STYLE=pytest
# prints a failed test's summary as pytest does.
set -u
here=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
common=$(git -C "$here" rev-parse --git-common-dir)
[[ $common == /* ]] || common=$here/$common
ctl=$common/fake
usage() {
    echo "usage: scripts/dev story <story | next> [--epic <id>] | test <path>… | check [--nix] | cargo <args>…" >&2
    exit 2
}
mode() { cat "$ctl/$1" 2>/dev/null || echo "$2"; }
busy() {
    local end=$((SECONDS + $1))
    while ((SECONDS < end)); do :; done
}
(($#)) || usage
case $1 in
    test)
        shift
        (($#)) || usage
        failed=0
        for p in "$@"; do
            path=${p%%::*}
            if [[ $path == tests/tests/*.rs ]]; then
                [[ -f $here/$path ]] || { echo "scripts/dev: no test file $path" >&2; failed=1; continue; }
            elif [[ ! -e $here/$path ]]; then
                echo "scripts/dev: $path is in no crate" >&2
                failed=1
                continue
            fi
            if grep -q 'compile_error!' "$here/$path" 2>/dev/null; then
                echo "error[E0425]: cannot find value 'x' in this scope"
                echo "error: could not compile 'pinax-spec' (test \"$(basename "$path" .rs)\") due to 1 previous error"
                failed=1
                continue
            fi
            echo "running 1 test"
            if grep -q 'assert_eq!(answer(), 42)' "$here/$path" 2>/dev/null && ! grep -q 42 "$here/src/lib.rs"; then
                echo "test it ... FAILED"
                echo
                if [[ ${FAKE_STYLE:-} == pytest ]]; then
                    echo "========================= 1 failed in 0.01s ========================="
                else
                    echo "test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s"
                fi
                failed=1
            else
                echo "test it ... ok"
                echo
                echo "test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s"
            fi
        done
        exit $((failed ? 101 : 0))
        ;;
    check)
        shift
        case ${1-} in --nix) shift ;; esac
        (($# == 0)) || usage
        case $(mode check pass) in
            fail)
                echo "error: clippy found 1 problem"
                exit 1
                ;;
            huge)
                awk 'BEGIN { for (i = 1; i <= 3000; i++) { printf "warning: line %05d ", i; for (j = 0; j < 150; j++) printf "x"; print "" } }'
                ;;
            slow)
                for i in 1 2 3 4; do
                    echo "still compiling, step $i"
                    sleep 2
                done
                ;;
            busy) busy 8 ;;
            # A new session, as bwrap --new-session makes one: silent and busy, its parent asleep.
            busy-setsid)
                # shellcheck disable=SC2016
                setsid -w bash -c 'end=$((SECONDS + 8)); while ((SECONDS < end)); do :; done'
                ;;
            hang-once)
                if [[ ! -e $ctl/hung ]]; then
                    : >"$ctl/hung"
                    sleep 60
                fi
                ;;
            hang) sleep 60 ;;
            sleep8) sleep 8 ;;
            *) ;;
        esac
        echo "test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s"
        exit 0
        ;;
    *) usage ;;
esac
