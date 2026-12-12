#!/usr/bin/env bash
# The UTC time on the first line, the load average (1, 5 and 15 minutes) on the second.
set -euo pipefail
date -u +%Y-%m-%dT%H:%M:%SZ
cut -d " " -f 1-3 /proc/loadavg
