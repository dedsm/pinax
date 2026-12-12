#!/usr/bin/env bash
# The workflows' offline tests' stand-in for scripts/dev: each command answers from a mode in .git/fake/.
set -u
here=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
ctl=$here/.git/fake
mode() { cat "$ctl/$1" 2>/dev/null || echo "$2"; }
case ${1:-} in
    test)
        shift
        case $(mode test red) in
            red)
                echo "   Compiling pinax-spec v0.1.0"
                echo "running 2 tests"
                for p in "$@"; do echo "test ${p##*/}::it ... FAILED"; done
                echo
                echo "failures:"
                echo
                echo "test result: FAILED. 0 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s"
                echo
                echo "error: test failed, to rerun pass '--test a'"
                exit 101
                ;;
            compile)
                echo "error[E0425]: cannot find value 'x' in this scope"
                echo "error: could not compile 'pinax-spec' (test \"a\") due to 1 previous error"
                exit 101
                ;;
            *)
                echo "running 2 tests"
                echo "test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s"
                exit 0
                ;;
        esac
        ;;
    check)
        case $(mode check pass) in
            fail)
                echo "error: clippy found 1 problem"
                exit 1
                ;;
            huge)
                awk 'BEGIN { for (i = 1; i <= 3000; i++) { printf "warning: line %05d ", i; for (j = 0; j < 150; j++) printf "x"; print "" } }'
                echo "test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s"
                exit 0
                ;;
            slow)
                for i in 1 2 3 4; do echo "still compiling, step $i"; sleep 2; done
                exit 0
                ;;
            hang-once)
                if [ ! -e "$ctl/hung" ]; then : >"$ctl/hung"; sleep 60; fi
                echo "test result: ok. 9 passed; 0 failed"
                exit 0
                ;;
            *)
                echo "test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s"
                exit 0
                ;;
        esac
        ;;
    *)
        echo "fake scripts/dev: unknown command ${1:-}" >&2
        exit 2
        ;;
esac
