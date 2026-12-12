#!/usr/bin/env bash
# hash.sh <path>…: the sha256 of every file under each path, in a stable order.
set -euo pipefail
(($#)) || { echo "usage: hash.sh <path>…" >&2; exit 2; }
find "$@" -type f -print0 | sort -z | xargs -0 -r sha256sum
