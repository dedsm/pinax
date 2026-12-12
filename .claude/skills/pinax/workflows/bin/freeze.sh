#!/usr/bin/env bash
# freeze.sh <dest>: copies the build loop (feat.js, review.js, retro.js, config.js, run.sh, watch.sh and bin/, the directory
# above this script's) into <dest>, which a feat run then uses from its start to its end, so a build that changes the
# loop's own files never loads them mid-run. Once: a <dest> that holds a copy already is kept as it is (a resumed run).
# Prints `copied <dest>` or `kept <dest>`.
set -euo pipefail
(($# == 1)) || { echo "usage: freeze.sh <dest>" >&2; exit 2; }
dest=${1%/}
src=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
if [[ -s $dest/run.sh && -s $dest/feat.js ]]; then
    echo "kept $dest"
    exit 0
fi
tmp=$dest.tmp.$$
rm -rf -- "$tmp"
mkdir -p -- "$tmp"
cp -R -- "$src/feat.js" "$src/review.js" "$src/retro.js" "$src/config.js" "$src/run.sh" "$src/watch.sh" "$src/bin" "$tmp/"
rm -rf -- "$dest"
mv -- "$tmp" "$dest"
echo "copied $dest"
