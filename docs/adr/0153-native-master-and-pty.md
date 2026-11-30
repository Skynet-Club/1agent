# ADR 0153: Native master execution and interactive PTY

Status: accepted · 2026-11-30

## Context

`master run` dispatched every work item through `master_workshop`, which
required the Skynet Workshop CLI. The terminal tools were native but
non-interactive: `terminal_create/exec/destroy` ran `sh -c`, and
`terminal_write/output` were not registered. Both made 1Agent depend on an
external execution substrate for tasks Claude Code handles locally, and blocked
login prompts, REPLs and interactive CLIs.

## Decision

- Add `LocalMasterAdapter`, a native `MasterExecutionPort`. `master run` defaults
  to the `local` backend: it invokes the profile's `runtime_command` with the
  work-item task appended, in the work-item workspace, enforces the per-item
  timeout, captures bounded output and collects existing expected artifacts.
- Remove the `master_workshop` adapter, all `--workshop-prefix` plumbing and the
  Workshop-only agents/jobs/events/poll commands. 1Agent is standalone.
- Implement a local Unix PTY for `terminal_create/write/output/destroy`.
  `terminal_exec` remains the non-interactive `sh -c` path.
- Treat terminal/PTY intent as a multi-step signal so the fast tool surface
  cannot hide `terminal_write/output/destroy`.

## Consequences

- `master run` and interactive terminal work entirely locally; no Workshop
  binary or daemon is invoked.
- Detached sessions and the TUI multi-agent execution controls are removed.
  Native master dispatch is synchronous per ready batch; it has no persistent
  remote session or remote host control.
- The PTY is Unix-only; Windows runtime execution remains unverified.

## Alternatives

- Delete the master surface: loses bounded multi-agent execution.
- Implement a full native session supervisor first: larger and unnecessary for
  the default synchronous path.
- Keep Workshop-only: the reported hard dependency remains.
