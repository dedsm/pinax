#!/usr/bin/env bash
# base.sh <dir> <path>…: a detached worktree of HEAD at <dir> (the code before the build), holding each path as it is now.
set -euo pipefail
(($# >= 1)) || { echo "usage: base.sh <dir> <path>…" >&2; exit 2; }
dir=$1
shift
git worktree add --detach -q "$dir" HEAD
for p in "$@"; do if [ -e "$p" ]; then cp -a --parents "$p" "$dir"/; fi; done
