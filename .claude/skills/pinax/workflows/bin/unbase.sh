#!/usr/bin/env bash
# unbase.sh <dir>: remove the copy base.sh made.
set -euo pipefail
(($# == 1)) || { echo "usage: unbase.sh <dir>" >&2; exit 2; }
git worktree remove --force "$1"
