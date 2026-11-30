# Reliability — 2026-12-01

Twelve-task suite, three repeats, installed release binary `0db1ece`.

## Lite N=3

| repeat | tasks | checks passed | completed | avg time | tools | models |
|---|---:|---:|---:|---:|---:|---:|
| 1 | 12 | 12 | 12 | 5402ms | 49 | 53 |
| 2 | 12 | 12 | 12 | 5008ms | 54 | 56 |
| 3 | 12 | 12 | 12 | 5305ms | 53 | 56 |

**Total: 36/36 checks passed, 36/36 completed; average 5238ms.**

## Full N=3

| repeat | tasks | checks passed | completed | avg time | tools | models |
|---|---:|---:|---:|---:|---:|---:|
| 1 | 12 | 12 | 12 | 18919ms | 95 | 94 |
| 2 | 12 | 12 | 12 | 18673ms | 97 | 95 |
| 3 | 12 | 12 | 12 | 18143ms | 95 | 90 |

**Total: 36/36 checks passed, 36/36 completed; average 18578ms.**

## 13-task combined N=3

The 12-task N=3 rows above were combined with three runs of the project-feature
task (the 13th benchmark task):

| profile | runs | checks passed | completed | average |
|---|---:|---:|---:|---:|
| lite | 39 | 39 | 39 | 5378ms |
| full | 39 | 39 | 39 | 19772ms |

