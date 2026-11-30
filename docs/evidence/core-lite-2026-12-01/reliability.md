# Lite reliability — 2026-12-01

Command: `ONEAGENT_BIN=/home/skynet/.local/bin/1agent AGENTS=lite ./scripts/benchmark-lite.sh /tmp/core-bench-lite-n3-<i>` for i=1..3.

| repeat | tasks | checks passed | completed | avg time | tools | models |
|---|---:|---:|---:|---:|---:|---:|
| 1 | 12 | 12 | 12 | 5792ms | 56 | 59 |
| 2 | 12 | 12 | 12 | 5660ms | 57 | 58 |
| 3 | 12 | 12 | 12 | 5590ms | 52 | 56 |

**Total: 36/36 checks passed, 36/36 completed; average 5680ms.**
