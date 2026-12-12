#!/usr/bin/env bash
# The feat runs' reports in this checkout, one path a line; none when there are none.
set -uo pipefail
ls -1 tmp/pinax/feat-*/result.json 2>/dev/null || true
