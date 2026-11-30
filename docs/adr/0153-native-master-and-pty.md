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
- Keep `WorkshopCliAdapter` as an optional backend. A non-`local` value passed
  to `--workshop-prefix` preserves the Workshop session, lease and detached
  paths.
- Implement a local Unix PTY for `terminal_create/write/output/destroy`.
  `terminal_exec` remains the non-interactive `sh -c` path.
- Treat terminal/PTY intent as a multi-step signal so the fast tool surface
  cannot hide `terminal_write/output/destroy`.

## Consequences

- The default `master run` and interactive terminal work without Workshop.
- Detached `--detach`, `master agents/jobs/events`, and TUI master sessions
  remain Workshop-only and require an explicit prefix. They are optional
  integrations, not a dependency of the default path.
- Native master dispatch is synchronous per ready batch; it does not provide
  Workshop's persistent session or remote host control.
- The PTY is Unix-only; Windows runtime execution remains unverified.

## Alternatives

- Delete the master surface: loses bounded multi-agent execution.
- Implement a full native session supervisor first: larger and unnecessary for
  the default synchronous path.
- Keep Workshop-only: the reported hard dependency remains.
