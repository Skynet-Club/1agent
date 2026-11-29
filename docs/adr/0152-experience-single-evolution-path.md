# ADR 0152: Experience is the single self-evolution path

- Status: accepted
- Date: 2026-11-29
- Related: ADR-0151, `docs/self-evolution.md`

## Context

`evolution.rs` was an early reflection/lesson prototype: proposals for skill,
routine or strategy changes, a JSON ledger and hash-chained receipts. It had no
production entry point. `new_reflection` and `new_lesson` were compiled only for
tests, and only `tests/s_gate_continuity.rs` used the store. The Surface API was
its last external path; that surface was removed in ADR-0151.

`experience.rs` is the active self-evolution path: candidate kinds Memory,
Skill, RoutePolicy and Strategy; review, held-out verification, approval,
activation, degradation and rollback; scoped, versioned and supersedable; with a
CLI and journal audit.

## Decision

1. Delete `src/evolution.rs` and its public exports.
2. Keep `experience` as the only self-evolution implementation.
3. Do not port the test-only Reflection/Lesson types. If lightweight reflection
   notes are wanted later, add them as an experience kind or a new reviewed
   feature, not as a parallel store.
4. Keep `context_graph` and `standing_approval`; they serve continuity and
   control, and are not part of this redundant prototype.

## Consequences

- No runtime, CLI or TUI behavior change: `evolution` had no production caller.
- The self-evolution capability remains available through `1agent experience`.
- README, features, status and architecture now describe `experience` instead of
  Reflection/Lesson or `EvolutionRegistry`.
- The unused `EvolutionStore`, `Reflection` and `Lesson` public API disappears.
- `tests/s_gate_continuity.rs` keeps goal, memory, delegation and context-graph
  restart coverage; the evolution portion is removed.
