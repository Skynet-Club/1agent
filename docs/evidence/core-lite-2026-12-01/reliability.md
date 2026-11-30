# Reliability — 2026-12-01

Twenty-task suite, three repeats, installed release binary `0db1ece` (the N=3 run used explicit 12/20 budgets; later binary changes are child-spawn
and default/UI only, and these single-agent tasks do not spawn children).

## Lite N=3

| repeat | tasks | checks passed | completed | avg time | tools | models |
|---|---:|---:|---:|---:|---:|---:|
| 1 | 20 | 20 | 20 | 5496ms | 82 | 94 |
| 2 | 20 | 20 | 20 | 5797ms | 91 | 98 |
| 3 | 20 | 20 | 20 | 5419ms | 88 | 94 |

**Total: 60/60 checks passed, 60/60 completed; average 5571ms.**

## Full N=3

| repeat | tasks | checks passed | completed | avg time | tools | models |
|---|---:|---:|---:|---:|---:|---:|
| 1 | 20 | 20 | 20 | 19789ms | 157 | 154 |
| 2 | 20 | 20 | 19 | 22818ms | 174 | 173 |
| 3 | 20 | 20 | 20 | 21213ms | 168 | 165 |

**Total: 60/60 checks passed, 59/60 completed; average 21273ms.**

One csv-filter repeat returned needs_evidence while the produced file was correct; checks passed 60/60.

