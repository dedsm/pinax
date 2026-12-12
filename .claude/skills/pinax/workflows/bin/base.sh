#!/usr/bin/env bash
# base.sh <dir> <path>…: a detached worktree of HEAD at <dir> (the code before the build), holding each path as it is
# now. A worktree already registered at <dir> (an earlier start of the same run, which died or was moved aside) is
# removed first, so the copy can always be made again.
set -euo pipefail
(($# >= 1)) || { echo "usage: base.sh <dir> <path>…" >&2; exit 2; }
dir=$1
shift
git worktree prune
if git worktree list --porcelain | grep -qxF "worktree $(realpath -m -- "$dir")"; then
    git worktree remove --force -- "$dir"
fi
git worktree add --detach -q "$dir" HEAD
for p in "$@"; do if [ -e "$p" ]; then cp -a --parents "$p" "$dir"/; fi; done
