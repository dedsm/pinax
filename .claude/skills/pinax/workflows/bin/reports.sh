#!/usr/bin/env bash
# reports.sh <dir>: the feat runs' reports under <dir> (each <dir>/feat-*/result.json), one path a line; none when
# there are none.
set -uo pipefail
(($# == 1)) || { echo "usage: reports.sh <dir>" >&2; exit 2; }
ls -1 "${1%/}"/feat-*/result.json 2>/dev/null || true
