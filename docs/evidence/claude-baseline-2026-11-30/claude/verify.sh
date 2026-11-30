#!/usr/bin/env bash
set -euo pipefail
[ -f plan.md ]
[ -f data.csv ]
rows=$(awk 'END {print NR+0}' data.csv)
[ "$rows" -eq 3 ]
echo "OK rows=$rows"
