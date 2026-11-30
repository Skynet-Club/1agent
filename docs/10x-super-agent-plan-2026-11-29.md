# 10/10 Super-Agent program — 2026-11-29

Status: active. Product line: super-agent for the super-individual.
The active plan is `docs/super-agent-core-plan-2026-12-01.md`: one sharp knife
(finish long tasks and return usable results) under the "simple but not
simplistic" rule. Claude parity is deferred backlog.

## Definition of 10/10

A 10/10 build must pass all gates below. A gate is evidence, not intention.

| Dimension | Gate |
|---|---|
| Product | One flagship scenario is written and run end to end with a real provider |
| Delivery | `scripts/verify.sh` passes: fmt, clippy `-D warnings`, all tests, core-v3 8/8 |
| Answer quality | Real-task suite is at least 12 cases; N=3 pass rate 100%; structure score has no `wall_of_text` |
| Continuity | `1agent context` exposes the personal context graph; it is not test-only |
| Control | Unwired modules are either wired or explicitly marked non-product |
| Simplicity | No new parallel module; dead prototype code is removed |
| Distribution | GitHub `1.1-dev` matches the local validated tree; release notes list the change |
| Safety | No new write path bypasses authority/approval; residual risks are documented |

## Tracks

1. **Continuity**: add a read-only `1agent context` CLI over `context_graph`
   (goals, tasks, optional memory), with `--explain` and `--json`.
2. **Evidence**: add at least four real tasks that exercise long-horizon work,
   failure recovery, answer structure and continuity; run N=3.
3. **Control**: audit `standing_approval`; wire it or mark it non-product. Do
   not leave a third state.
4. **Distribution**: push the validated tree to GitHub and update release notes.
5. **Quality**: fix any eval regression; keep answer structure readable.

## Gate status (2026-11-30)

| Gate | Status | Evidence |
|---|---|---|
| Product | green | `docs/flagship-solo-developer.md`; live `run` fixed `counter.rs`; answer structure 100 |
| Delivery | green | `scripts/verify.sh`: fmt, clippy `-D warnings`, tests, core-v3 8/8 |
| Answer quality | green | `real-tasks-v1` v1.3, N=3: 36/36, rubric 33/33; no `wall_of_text` |
| Continuity | green | `1agent context` + `context_cli`; goals/commitments/threads/tickets |
| Control | green | `standing_approval` explicitly marked library-only; one-shot approval remains |
| Simplicity | green | `evolution` prototype removed; no parallel evolution store |
| Distribution | green | GitHub `1.1-dev` and checkpoint tags; remote tree matched |
| Safety | green | no new write bypass; residual risks in release notes and threat model |

Caveats, not gate failures: the evidence run uses one local model
(`deepseek-flash`), Linux x86_64 only, and the live fast-delivery run reports
`conditional` because post-run acceptance is queued. External human review and
platform breadth are the next real-world gates.

## Exit

Stop only when every gate is green or a gate is explicitly blocked with the
specific blocker and evidence. Do not claim 10/10 without the gates.
