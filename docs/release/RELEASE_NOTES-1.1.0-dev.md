# 1Agent 1.1.0-dev release notes

Status: development line, not GA. Branch: `1.1-dev`.

## Product

1Agent is now explicitly a super-agent for the super-individual: one person
sets the goal and the agent finishes the work. Enterprise governance,
organization audit, Agent Card/market interoperability, the external Surface
API and the read-only Python HTTP SDK are out of the product line.

## Changes

- **Readability-first answers**: the answer contract leads with the conclusion,
  uses tables/steps/callouts when they help, and preserves the final answer
  under budget pressure.
- **AnswerPlan**: mode, interaction, fast-chat, task profile and voice form are
  decided once at run start. An explicit execute mode now wins over the text
  classifier, so question-shaped tasks keep the task tool budget and tools.
- **Tool discovery**: common aliases such as `shell`/`run_command` resolve to
  `terminal_exec`; unknown tools list the registered names.
- **Native terminal**: `terminal_create/exec/write/output/destroy` use a local
  PTY and `sh -c`; interactive login/REPL prompts work without Skynet Workshop.
- **Native master**: `master run` defaults to `LocalMasterAdapter`, which runs
  the configured `runtime_command` in the work-item workspace, enforces its
  timeout and collects expected artifacts. Workshop remains an optional
  explicit backend for detached sessions.
- **Source reading**: `read_source` is registered and routes Lark/Feishu URLs to
  `lark-cli docs +fetch`; navigation-shell pages expose same-host detail links.
- **Context**: `1agent context [--explain ID] [--json]` exposes the personal
  context graph over goals, commitments, threads and tickets.
- **Self-evolution**: `experience` is the single evolution path; the unused
  `evolution` prototype is removed.
- **Enterprise cut**: `team-check`, `org-audit`, `agent-card`, `card-trust`,
  `trust-center` and `surface` commands and their modules are removed.
- **Evaluation**: `real-tasks-v1` grows from 8 to 12 cases (multi-file sum,
  two-file rename, changelog append, three-file plan).

## Verification

- `scripts/verify.sh`: fmt, clippy `-D warnings`, all tests, core-v3 8/8.
- `real-tasks-v1` v1.3, N=3: 36/36 attempts, pass^k 10,000 bps, hard gates 0.
- Evidence: `docs/evidence/10x-2026-11-30/`.

## Limits

- Linux x86_64 only; Windows is internal-only and macOS is unvalidated.
- One local model (`deepseek-flash`) in the evidence run.
- `standing_approval` is a library primitive, not wired into runtime.
- No OS sandbox; same-UID isolation remains a documented residual risk.
