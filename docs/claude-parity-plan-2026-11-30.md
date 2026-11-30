# Claude parity development plan — 2026-11-30

Status: superseded by `docs/super-agent-core-plan-2026-12-01.md`. This file is
kept as deferred backlog and is not the roadmap.
Baseline: Claude Code, as defined in `docs/development-standard.md`.
Evidence base: `docs/evidence/claude-baseline-2026-11-30/`.

## 0. Decision

All gaps found in the 2026-11-30 comparison are in scope. P0/P1/P2 is the
execution order, not a scope cut. All CP items are open; some already have a
partial foundation, shown in the "1Agent today" column. None is closed until a
phase exit is recorded here; progress is tracked by evidence, not percentages.

Order:

1. Runtime interaction parity.
2. Security and code intelligence.
3. Extension ecosystem.
4. Multi-agent collaboration.
5. Platform and model coverage.
6. Product surfaces.
7. Evidence closure and independent review.

Every item needs the same proof: Claude baseline on the same fixture, a real
1Agent run on the installed binary, deterministic tests, `scripts/verify.sh`,
journal replay, and a reviewer decision. A passing unit test alone is not
acceptance.

Already aligned and not re-opened here: CLI/TUI, headless run, skills, layered
memory, MCP client (basic), worktrees, session fork, checkpoint resume,
compaction, cost/usage, permissions/approval, audit/replay, acceptance gate.

## 1. Parity items

Priority: **P0** = runtime/product behavior Claude users rely on; **P1** =
platform, ecosystem and evidence; **P2** = separate product surface.

| ID | Capability | Claude baseline | 1Agent today | Priority | Depends |
|---|---|---|---|---|---|
| CP-01 | Image and screenshot input | Paste or attach an image; model sees it | Text attachments only; document OCR only | P0 | CP-16 |
| CP-02 | Plan Mode | Read-only planning, explicit approval, then edits | Master `/plan` + `/approve`; no everyday Plan Mode | P0 | — |
| CP-03 | Rewind | Restore code and conversation to an earlier point | Checkpoint resume and session fork; no rewind | P0 | — |
| CP-04 | Notebook editing | NotebookEdit tool | IPYNB read-only | P1 | — |
| CP-05 | Custom commands, output styles, statusline | User-defined commands and rendering | Fixed command palette; 8 themes; no user commands/styles | P1 | — |
| CP-06 | Lifecycle hooks | PreToolUse/PostToolUse/session hooks | No user hooks; alert webhooks only | P0 | CP-13 |
| CP-07 | Plugin system and marketplace | Installable plugins bundling skills, commands, hooks, MCP | Skills only; no plugin runtime or market | P0 | CP-05, CP-06, CP-09 |
| CP-08 | LSP / IDE diagnostics | Language-server diagnostics in the loop | No LSP client | P0 | — |
| CP-09 | MCP ecosystem | Full client, server management, OAuth, marketplace | stdio/HTTP client; no registry or market | P1 | — |
| CP-10 | Agent SDK | Stable programmatic SDK | `serve` stdio/HTTP subset; no versioned SDK | P1 | CP-09 |
| CP-11 | GitHub App / CI | Native PR review and CI integration | Shell `gh` only | P1 | CP-10 |
| CP-12 | Named subagents, Agent Teams, background agents | Specialized agents, teams, background work | `spawn_agent` depth 2; CLI `master` | P0 | — |
| CP-13 | OS-level shell sandbox | Sandboxed command execution | Authority, approvals, kill switch, browser sandbox; no OS sandbox | P0 | — |
| CP-14 | macOS | CLI, desktop, PTY, sandbox | Linux only; macOS untested | P1 | CP-13 |
| CP-15 | Windows | CLI, desktop, PTY, sandbox | Internal build only; untested | P1 | CP-13 |
| CP-16 | Second real model and vision model | Multiple model families | `deepseek-flash` only validated | P1 | — |
| CP-17 | Desktop app | macOS/Windows desktop app | None | P2 | CP-10 |
| CP-18 | Web app | Hosted web client | Local HTTP API only | P2 | CP-10 |
| CP-19 | IDE extensions | VS Code and JetBrains | None | P2 | CP-08, CP-10 |
| CP-20 | Cloud sessions and Remote Control | Cloud sessions and remote control | Local only | P2 | CP-10, CP-13 |
| CP-21 | s3 evidence closure | Same auth-walled scenario, reproducible evidence | Redacted attestation only; private body not committed | P1 | — |

## 2. Item contracts

Each contract is the minimum acceptance bar. Extra scope is a separate item.

### CP-01 Image and screenshot input

Deliver:

- Multimodal message content in the provider abstraction; image reference,
  media type, byte size and SHA-256 in the journal.
- TUI paste/drag and CLI `--attach-image` (repeatable, bounded size).
- A clear failure when the selected model has no vision capability.
- Raw image bytes stay out of journals; store an artifact path or encrypted
  payload reference only.

Accept:

- Fake vision provider receives the image and returns a known token.
- One real image task passes on a vision-capable model.
- Journal reconstructs the exact model-visible image reference without leaking
  bytes or secrets.
- Model without vision fails closed with an actionable error.

### CP-02 Plan Mode

Deliver:

- A user-selectable plan phase that exposes read-only tools only.
- A persisted plan artifact with a digest and explicit approval.
- One explicit transition to execute mode after approval; rejection stops.
- Journal events for plan, approval and transition.

Accept:

- An edit task produces a plan and zero writes before approval.
- Approval executes the approved plan; rejection leaves the workspace unchanged.
- A plan cannot approve itself; a changed digest invalidates approval.
- TUI and CLI both exercise the path.

### CP-03 Rewind

Deliver:

- Checkpoints that bind conversation state and file snapshots.
- `/rewind` (TUI) and `1agent rewind` (CLI) with preview and confirmation.
- Restore one selected checkpoint; never silently restore everything.
- Audit event for every restore, including files changed and hashes.

Accept:

- Three files edited across three steps; rewinding to step 2 restores exact
  bytes and conversation prefix.
- Rewind from a checkpoint after a crash works.
- Failure during restore leaves no partial workspace; the journal records the
  failure.
- No rewind can cross a side effect that is marked irreversible without an
  explicit warning.

### CP-04 Notebook editing

Deliver:

- `notebook_edit` with insert/replace/delete cell, inside an allowed read root.
- JSON/nbformat validation, atomic write, SHA-256 before and after.
- Read-only and authority gates the same as `edit_file`.

Accept:

- Edit one cell, keep the notebook valid, verify hash and replay.
- Malformed notebook or out-of-root path is rejected.
- No raw outputs or secrets are added to the journal.

### CP-05 Custom commands, output styles, statusline

Deliver:

- User command files under `~/.1a/commands/`, argument substitution, scan.
- Output style selection that changes rendering but not evidence/authority.
- Configurable statusline fields with a safe default.
- Unknown or unsafe commands fail closed.

Accept:

- A custom command appears in the palette and runs with arguments.
- A command cannot widen permissions or bypass approval.
- Output style changes the final rendering, not the answer contract.
- Statusline shows only allowlisted fields.

### CP-06 Lifecycle hooks

Deliver:

- Hook config for pre-tool, post-tool, session-start and stop events.
- Shell or HTTPS hook targets, timeout, bounded output, deny-by-default.
- Hooks run inside the same authority intersection as the tool; a hook cannot
  widen permissions.
- Hook decisions and results are journaled.

Accept:

- A pre-tool hook can deny a call; the tool does not run.
- A post-tool hook observes the result without changing it.
- Timeout, non-zero exit and malformed output follow a documented policy.
- Hook output is redacted; no credential appears in logs.

### CP-07 Plugin system and marketplace

Deliver:

- Signed plugin bundle with a manifest for skills, commands, hooks and MCP
  servers.
- Install, list, enable, disable, remove and rollback; version pinning.
- Local registry first; remote marketplace only after signing and review.
- Plugin install never executes automatically without approval.

Accept:

- Install a signed bundle, run its skill/command, then uninstall.
- Tampered bundle, unknown signature and duplicate version are rejected.
- A plugin cannot silently add authority or bypass the approval gate.
- Every install/remove is audited.

### CP-08 LSP / IDE diagnostics

Deliver:

- LSP client over stdio with diagnostics first; hover/definition later.
- Workspace root, server command allowlist, timeout and crash recovery.
- A model-visible `lsp_diagnostics` tool with bounded output.

Accept:

- A Rust fixture with a known error returns the expected diagnostic.
- A clean file returns an empty result, not an error.
- Server crash or timeout returns an actionable error and does not hang the run.
- Fake LSP tests cover initialize, diagnostics and shutdown.

### CP-09 MCP ecosystem

Deliver:

- Server registry with enable/disable, health, timeout and tool allowlist.
- OAuth refresh and re-exchange behavior kept; no token in logs.
- Plugin-bundled MCP servers.
- Explicit tool listing and permission mapping.

Accept:

- Connect two servers, list and call allowlisted tools.
- A non-allowlisted tool is rejected before execution.
- Expired token refreshes once; failure returns an actionable error.
- Server removal cleans config without leaving orphan processes.

### CP-10 Agent SDK

Deliver:

- Versioned SDK over the local HTTP/SSE service, with auth token and examples.
- Start run, stream events, cancel, resume and fetch receipt.
- Stable error codes and semver policy.
- No private runtime internals exposed.

Accept:

- An external sample starts a task, streams events, cancels and resumes.
- Contract tests cover request/response and error codes.
- SDK version is recorded in the run journal.
- Secret-bearing headers never appear in logs.

### CP-11 GitHub App / CI

Deliver:

- A GitHub Action wrapper and a PR review command.
- Least-privilege token handling; fork PRs read-only.
- CI mode for `1agent run` with deterministic output and exit codes.

Accept:

- A workflow runs on a PR, posts a review and fails on a rejected gate.
- Fork PR cannot write or access secrets.
- Token scopes are documented and tested.

### CP-12 Named subagents, Agent Teams, background agents

Deliver:

- Named agent profiles with tool/capability allowlists.
- Parallel spawn, result merge, cancellation propagation, shared budget cap.
- Worktree isolation option; per-child journal and receipt.
- TUI view of running children; background completion notification.

Accept:

- Three children edit independent files; the parent merges results.
- Cancelling one child does not cancel the others; cancelling the parent
  cancels all.
- Child permissions are intersected with the parent; no widening.
- Budget exhaustion stops the tree and is journaled.

### CP-13 OS-level shell sandbox

Deliver:

- Linux sandbox first (namespaces/seccomp or Landlock/bubblewrap).
- Filesystem and network restrictions with explicit allowlists.
- macOS seatbelt and Windows job/AppContainer in CP-14/CP-15.
- No silent fallback: if the sandbox is unavailable, the run reports it.

Accept:

- A command cannot write outside the workspace or reach the network by default.
- Allowlisted paths and hosts work.
- Escape tests fail closed.
- A missing sandbox backend is a reported blocker, not a silent unsandboxed run.

### CP-14 macOS

Deliver:

- Build, install, PTY, sandbox, TUI and CLI on real macOS hardware.
- CI compile and test; no "supported" claim without real-hardware evidence.

Accept:

- Install, run the matrix subset, PTY round-trip, sandbox deny/allow.
- Journal and receipt match Linux behavior.
- Known platform differences are documented.

### CP-15 Windows

Deliver:

- Build, install, ConPTY, sandbox and TUI on real Windows hardware.
- CI compile and test; no "supported" claim without real-hardware evidence.

Accept:

- Install, run the matrix subset, ConPTY round-trip, sandbox deny/allow.
- Path, newline and shell differences are covered by tests.
- Known platform differences are documented.

### CP-16 Second real model and vision model

Deliver:

- At least one second real provider/model, preferably vision-capable.
- Routing, cost, health and capability metadata.
- Same real-task suite N=3 on the second model.
- A documented model matrix: task completion, replay, cost, latency.

Accept:

- N=3 real-task suite passes with no hard-gate regression.
- The vision model can serve CP-01 live evidence.
- Model-specific failures are classified, not hidden by retries.
- Cost and latency are recorded per model.

### CP-17 Desktop app

Deliver:

- macOS/Windows desktop shell over the SDK/local runtime.
- Install, update, permissions, logs, approval UI and PTY view.
- No second runtime home or duplicate journal.

Accept:

- Install and run a real task; approval and cancellation work.
- Update preserves sessions and journals.
- Visual QA on desktop sizes; no console/runtime errors.
- Security review of IPC and local auth.

### CP-18 Web app

Deliver:

- Web client over the SDK; auth, sessions, streaming, approvals.
- Desktop and mobile layouts.
- Local-first default; hosted mode only with explicit security review.

Accept:

- HTTP response and MIME type correct; no stale bundle.
- Real browser: no console errors; desktop and mobile layouts.
- Core interactions: run, stream, approve, cancel, resume.
- Auth and CSRF review for hosted mode.

### CP-19 IDE extensions

Deliver:

- VS Code and JetBrains extensions over the SDK/LSP.
- Diff view, apply/reject, diagnostics, approval.
- Marketplace packaging and signing.

Accept:

- Install in a real IDE; run a task; apply a diff; show diagnostics.
- Reject leaves the workspace unchanged.
- Extension cannot widen runtime permissions.

### CP-20 Cloud sessions and Remote Control

Deliver:

- Remote runtime/session sync with explicit pairing and revocation.
- End-to-end encryption or a documented local-only decision.
- Audit of remote commands and kill switch.

Accept:

- Start a local session, control it from a second device, revoke access.
- Revoked device cannot reconnect.
- Remote actions are journaled and attributable.

### CP-21 s3 evidence closure

Deliver:

- A public fixture that reproduces the auth-walled document shape without
  private content.
- The existing redacted attestation, plus a reviewer-reproducible path.
- A clear reviewer decision: PASS on the public fixture, and CONDITIONAL only
  for the private body if it cannot be published.

Accept:

- A reviewer can rerun the public fixture from the repo.
- No private document body, URL or journal is committed.
- The matrix README and s3 README agree on binary, run id and decision.

## 3. Phases

| Phase | Scope | Exit |
|---|---|---|
| 0 | Parity harness and evidence template; Claude fixture capture; capability flags | One command produces the parity report; no feature code |
| 1 | CP-02, CP-03, CP-04, CP-05; CP-01 protocol | Interaction scenarios pass on the installed binary |
| 2 | CP-13, CP-08, CP-06, CP-09 | Sandbox, diagnostics, hooks and MCP pass security review |
| 3 | CP-07, CP-10, CP-11 | Plugin, SDK and CI pass external-consumer tests |
| 4 | CP-12 | Agent teams pass merge/cancel/budget tests |
| 5 | CP-14, CP-15, CP-16; CP-01 live | Real macOS/Windows and second-model evidence |
| 6 | CP-17, CP-18, CP-19, CP-20 | Separate product-surface gates |
| 7 | CP-21 and full matrix rerun | Reviewer closes s3 and the 7-scenario matrix |

CP-01 protocol can start in phase 1; its live image evidence waits for the
vision model in phase 5. CP-06 can start with HTTP hooks before CP-13 is ready,
but shell hooks are not enabled until the sandbox exists.

## 4. Program acceptance

A phase is not done until all of its items have:

1. Claude baseline output on the same fixture.
2. A 1Agent run on the installed binary, with `bin_sha256` and `command.txt`.
3. Deterministic tests that fail before the change.
4. `scripts/verify.sh` pass.
5. A journal that reconstructs every model-visible input and pairs tool calls
   with observations.
6. A reviewer decision: PASS, CONDITIONAL or BLOCKED with a concrete reason.

Program gate:

- All P0 items PASS.
- All P1 items PASS or explicitly BLOCKED with user approval.
- P2 items have separate product gates; they do not block the runtime release.
- The 7-scenario matrix is rerun; N=3 real-task suite has no hard-gate
  regression.
- No P0 security finding; no private data in tracked evidence.
- `docs/development-standard.md`, release notes and the Obsidian plan agree.

## 5. Risks and stop conditions

| Risk | Mitigation |
|---|---|
| Scope explosion from desktop/web/IDE/cloud | Separate product line and gates; runtime parity ships first |
| Vision model unavailable | Fake provider for protocol; live evidence marked BLOCKED, not passed |
| Hooks/plugins become a privilege bypass | Deny by default, authority intersection, sandbox, signing, audit |
| Rewind loses user work | Snapshot before write, preview and confirmation, no silent restore |
| Cross-platform claims without hardware | Real-hardware acceptance; CI compile is not support |
| Claude changes faster than the plan | Version the baseline; re-baseline every release |
| s3 privacy conflict | Public fixture; private body never committed |

Stop and update the plan if a phase finds a security hole, a data-loss path, a
Claude behavior that contradicts the product boundary, or a gate that cannot be
verified with real evidence. Do not silently narrow or widen scope.

## 6. Out of scope

- Multi-tenant and organization governance: 1Agent is a super-agent for the
  super-individual.
- Bot persona, Companion Contract and IM/voice UX: the desktop/web/IDE surfaces
  here are the 1Agent workbench, not the Bot.
- Claude model weights or Anthropic-only behavior.
- Copying Claude's visual design or branding.
- Enterprise SSO/SCIM, compliance certification and third-party audit unless a
  product surface requires it.
