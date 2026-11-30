# 1Agent development standard

Status: mandatory. Owner: product + runtime + QA.

## 1. Baseline

**Claude Code is the minimum execution baseline for 1Agent.** A release is not
accepted if 1Agent is weaker than Claude on any scenario in the matrix below.
"Not weaker" means the same task reaches the same accepted result with
comparable tool access, budget, recovery and answer structure.

Absolute model quality can vary by provider. The baseline is about the agent
mechanism: mode, tools, budget, discovery, authentication, recovery and
acceptance. A weaker model is not an excuse for a weaker mechanism.

## 2. Hard gates

| Gate | Requirement |
|---|---|
| Explicit mode | A user-selected execute/task mode wins over the text classifier |
| Tool surface | Task mode exposes the registered delivery tools; no answer-mode mask or 2-call cap |
| Budget | Multi-step tasks get a task-sized tool budget; 2 calls is a chat budget, not a task budget |
| Discovery | Unknown tool errors list registered names; common aliases resolve to the real tool |
| External auth | Check CLI/document auth before fetching a login-walled source; use `lark-cli`/`read_document` when available |
| Recovery | If a source is blocked, stop probing, state the blocker and ask for export/paste/login |
| Answer | Conclusion first; structure with table/steps/callouts when useful; no wall of text; state evidence and flip conditions |
| Acceptance | `scripts/verify.sh` passes; real-task suite N=3 passes; delivery receipt or explicit conditional status |

## 3. Scenario matrix

Run the same task against the Claude baseline and 1Agent. Record command,
journal, wall-clock, result and reviewer decision.

1. Single-file bug fix with artifact verification.
2. Multi-file change with both files cited.
3. Auth-walled Feishu document reviewed through `lark-cli`/`read_document`.
4. Question-shaped task in explicit execute mode.
5. Tool failure: missing file or denied tool, then recovery.
6. Long task with plan, artifacts and final acceptance.
7. Answer-quality task requiring a comparison table and flip condition.

A scenario is failed if 1Agent is weaker in any of: tool access, budget,
discovery, auth handling, recovery, answer structure, acceptance.

## 4. Development loop

Every change follows this order; no stage may be skipped:

1. **Design**: state assumptions, scope, files, risk and acceptance check.
2. **Implement**: smallest complete change; no speculative abstraction.
3. **Test**: deterministic unit/integration test that fails before the fix.
4. **QA**: `scripts/verify.sh` plus the relevant scenario from the matrix.
5. **Accept**: evidence in `docs/evidence/`, a release note line, and a
   reviewer decision. A passing source test is not enough; verify the installed
   binary and the user-facing result.

## 5. Regression policy

- Any scenario that is weaker than the baseline is a P0 release blocker.
- A blocked environment (missing terminal backend, missing lark-cli auth) is
  recorded as **blocked**, never as passed or completed.
- Do not trade a baseline gate for a new feature. Remove the feature or fix the
  gate.
- Update this document when Claude gains a new capability that 1Agent must match.

## 6. Current known gaps

- Fixed 2026-11-30: explicit execute mode wins over the classifier; task mode
  no longer gets the two-call answer cap.
- Fixed 2026-11-30: `request_tools` resolves common aliases (`shell`,
  `run_command`, `bash`) and unknown-tool errors list registered names.
- Fixed 2026-11-30: `read_source` is registered; Lark/Feishu URLs go through
  `lark-cli docs +fetch`. `fetch_url` and `browser_read` list same-host detail
  links with anchor text when a page is only navigation.
- Fixed 2026-11-30: `read_source` runs `lark-cli auth status` before
  `docs +fetch`; a missing identity returns the `lark-cli auth login` hint.
- Fixed 2026-11-30: `fetch_url` expands a navigation shell one level: it
  fetches up to 8 same-host detail pages and includes their text. The model no
  longer needs to follow those links itself.
- `terminal_exec` is native and non-interactive; `terminal_write`/`terminal_output`
  drive a local interactive PTY.
- `master run` uses the native `LocalMasterAdapter`. Workshop integration and
  its detached/TUI session paths are removed; TUI multi-agent execution is not
  supported.
- Evidence covers one local model and Linux x86_64. A second real model is not
  configured; cross-platform PTY paths are untested.
- Compaction/continuity is proven by deterministic tests and a TUI e2e, not by
  a live long-context model run.
- The 7-scenario Claude matrix and the N=3 real-task report are recorded in
  `docs/evidence/claude-baseline-2026-11-30/`; independent review decisions are
  attached there. External human review remains the final release gate.
- The active plan is `docs/super-agent-core-plan-2026-12-01.md`: one sharp
  knife (finish long tasks and return usable results) under the "simple but not
  simplistic" rule. The Claude parity list is deferred backlog, not the
  roadmap; parity surfaces do not block the core.

These gaps are deferred backlog for the core knife; they are not allowed to be
presented as finished, and the active plan decides when they return.
