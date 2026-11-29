# 10/10 Super-Agent program — 2026-11-29

Status: active. Product line: super-agent for the super-individual.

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

## Exit

Stop only when every gate is green or a gate is explicitly blocked with the
specific blocker and evidence. Do not claim 10/10 without the gates.
