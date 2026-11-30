# 1Agent core plan — 2026-12-01

Status: active. This plan supersedes the Claude parity list as the roadmap; that
list is deferred backlog.

Progress 2026-12-01: lite profile implemented (`--lite`, four tools, 812-token
prompt+schema, six TUI commands; bare `1agent` opens lite, lite default budget
24/40); `bash` tool added; lite resume flag added;
`--multi` adds only `spawn_agent` (one-, two- and three-child smokes pass); lite resume checkpoint test passes; large-repo read-only lookup passes; 20-task benchmark on the installed release: lite 20/20 completed at
5.6s average (20-task N=3 on 0db1: 60/60), full 20/20 at 21.7s average
(N=3 on 0db1: 60/60 checks, 59/60 completed). Child lite/multi profile
propagation, lite bash allowlist order, read-only command hardening and lite
read-only guidance are in. A live SIGKILL between model calls resumed and
completed a ten-file task. `scripts/verify.sh` passes. Evidence:
`docs/evidence/core-lite-2026-12-01/` (binary `461e85d3`).

One sentence: **给个目标，拿走结果。**

Sharp knife: **大活接过去，干完再回来；任务没完成，不交差。**

Design philosophy: **简约不简单。**

## 1. Core value

A "大活" is a task that is:

- multi-file or multi-step;
- expected to run for tens of minutes or longer;
- likely to hit test failures, build errors, missing context or interruptions;
- judged by a usable result, not by a chat reply.

The user gives a goal or issue. 1Agent plans, edits, runs, fixes, resumes and
returns a result that can be used directly. The user does not drive every step.

The user sees:

- one command, no required config;
- progress while it works;
- failures handled inside the run;
- a usable diff/result at the end;
- one specific question only when truly blocked.

Not the product:

- a chat assistant;
- an autocomplete;
- a one-shot snippet generator;
- a dashboard or a governance console.

Done means:

- the project build/tests run and pass;
- the diff applies;
- the result runs;
- if blocked, the agent asks one concrete question and stops;
- no fake completion.

Core metrics:

| Metric | Meaning |
|---|---|
| First-delivery usable rate | The first result applies and runs without manual repair |
| Human takeovers | Times the user has to take over |
| Rework count | Retries after a failed run/test |
| Long-task completion rate | Tasks over 30 minutes or many steps |
| Time to usable result | From goal to usable diff/result |

## 2. Design philosophy: simple but not simplistic

### Surface budget

| Dimension | Target |
|---|---|
| Default tools | 4: read / write / edit / bash |
| Prompt + tool schema | < 1,000 tokens (target 900) |
| CLI commands | 6: run / tui / serve / mcp / setup / doctor |
| TUI slash commands | 6: /help /model /quit /undo /multi /memory |
| Required config | 0 |
| Default modes | 1 loop |
| Default UI | input, stream, diff, cancel; no command palette |

### Depth on demand

| Need | Flag | What appears |
|---|---|---|
| Many files / parallel work | `--multi` | subagents, worktrees, merge |
| Cross-session project context | `--memory` | project memory, session resume |
| External integration | `serve` / `mcp` | HTTP/MCP tools |
| Model choice | `--model` | provider/model selection |

Depth is not in the default prompt, not in the default tool list, and not in
the default UI.

### Ten rules

1. One loop; no mode maze.
2. Four primitives; everything else is composed or requested.
3. Progressive disclosure; schema is injected only when needed.
4. One artifact model: task, action, observation, result.
5. One completion condition: build/tests run and pass.
6. One extension mechanism: packs + MCP.
7. Deterministic core; model at the edges.
8. Delete options, not capabilities.
9. Surface budget enforced by tests.
10. Every feature must serve the sharp knife; otherwise cut or defer.

## 3. Scope

### Keep

- 4 tools and a single `bash` facade (internally manages the PTY).
- One loop: plan → act → observe → fix → deliver.
- Self-fix: run tests/build, read failures, repair, rerun, stop on budget.
- Checkpoint/resume and long-task state.
- Project memory and session resume.
- `--multi`: subagents, worktrees, merge, conflict handling, shared budget.
- MCP client and provider/model configuration.
- Simple permissions and secret redaction.
- Diff, undo, cancel, streaming.
- Internal run state for resume; not a user-facing console.

### Cut or defer

| Area | Action | Why |
|---|---|---|
| Enterprise: multi-tenant, SSO/SCIM, trust center, agent card, org reports | Delete | Not the super-individual product |
| Release/ops reports: approval, provenance, value report, unit economics | Delete | Not on the coding path |
| Analytics: dashboard, metrics, OTel, provider alerts, route plan | Delete | The benchmark report is enough |
| Ops suite: inbox, handoff, escalation, digest, quiet hours, alarm budget, watchdog | Ops pack | Not needed for coding |
| Daemon/scheduler/triggers/heartbeat | Ops pack | Only for scheduled runs |
| Master production line: mission/triage/plan/approve/assign/dispatch/board/watch/attention/respond/control/artifacts/timeline | Delete from TUI; keep `--multi` | The UI is heavier than the job |
| Skill governance: registry/eval/canary/rollback/signing/candidate/experience | Delete; keep simple `SKILL.md` | Governance is not the knife |
| Authority extras: mandate, standing approval, side-effect ledger, compensation/repair, action reconcile, identity | Delete; keep simple permissions/approval | The coding loop needs less |
| Completion queue/receipt index/reporting | Delete; keep the self-check loop | The result matters, not the paperwork |
| Browser automation/computer-use/action cards | Browser pack | Keep `fetch_url` + `web_search` |
| Document formats: OCR, legacy DOC/DOCX/XLS/PPT, archive, EML, EPUB | Document pack | Keep text/code/PDF |
| Encrypted memory: KEK, backup/escrow, rotation, user model, context graph | Secure memory pack | Keep simple project memory |
| Provider shadow/health/route-plan/alerts | Provider pack | Keep provider/model config and fallback |
| MCP OAuth exchange/marketplace/server registry | MCP pack | Keep the client |
| Desktop/Web/IDE/mobile/cloud/remote control | Defer | Separate product line |
| Education vertical | Defer | Revisit after the knife works |
| Claude parity checklist | Deferred backlog | Do not chase feature breadth |

Archive old code or branches for reference; do not keep it in the default
product path.

## 4. Phases

| Phase | Weeks | Scope | Exit |
|---|---|---|---|
| 0 | 1 | Freeze the knife; 20-task benchmark; baselines; surface-budget tests | A repeatable benchmark report exists; no feature code |
| 1 | 2–4 | Lite loop: 4 tools, bash facade, one loop, self-fix, diff/undo/stream, 6 commands, 0 config, <1k prompt (target 900) | 10 medium tasks run; first-delivery usable rate recorded |
| 2 | 5–8 | Long-task engine: checkpoint/resume, compaction, project memory, failure recovery, stop conditions | 20 long tasks run; completion, takeovers and rework recorded |
| 3 | 9–12 | `--multi`: subagents, worktrees, merge, conflict handling, shared budget | 3 parallel workers on one repo; merge and cancel work |
| 4 | 13–16 | Integration: MCP/HTTP, provider config, simple permissions, install/docs | An external client can call 1Agent; one-command install |
| 5 | ongoing | Benchmark and polish; only claim wins on measured axes | No regression in surface budget or task metrics |

LSP and other code intelligence are added only if the benchmark shows a real
gap; they are not default scope.

## 5. Work packages

| ID | Work | Deliverable | Exit |
|---|---|---|---|
| CORE-01 | Lite profile | 4 tools, bash facade, 6 commands, 0 config, <1k prompt (target 900) | Tool/prompt/command budget tests pass |
| CORE-02 | One loop | plan → act → observe → fix → deliver; stop conditions | Loop tests cover success, failure, block, cancel |
| CORE-03 | Self-fix | Run build/tests, parse failures, repair, rerun | Failure tasks recover within budget |
| CORE-04 | Long-task state | Checkpoint/resume, compaction, project memory | Interrupted task resumes without restarting |
| CORE-05 | Diff/undo/stream | Diff preview, undo, cancel, streaming | User can review and undo cleanly |
| CORE-06 | Multi | Subagents, worktrees, merge, conflict handling | Parallel tasks merge; cancel works |
| CORE-07 | Integration | MCP/HTTP, provider config, simple permissions | External client calls 1Agent |
| CORE-08 | Benchmark | 20 tasks, 5 categories, 4 baselines | Repeatable report with metrics |
| CORE-09 | Surface budget CI | Tests for tools, prompt, commands, config | CI fails when the budget is exceeded |
| CORE-10 | Install/docs | One-command install, minimal docs | New user runs a task without config |

## 6. Benchmark

- 20 real tasks across at least 3 repositories.
- Five categories: bug fix, feature, refactor, test repair, prototype.
- Same model, same budget, same time limit for every agent.
- Baselines: 1Agent lite, 1Agent full, Pi, OpenCode, Claude Code.
- Record: first-delivery usable rate, human takeovers, rework count, completion
  time, long-task completion.
- Report as Markdown + JSON; no dashboard.

The knife is proven only when 1Agent lite is competitive on simple tasks and
better on long tasks with fewer takeovers and less rework.

## 7. Feature admission rules

1. A new feature must improve at least one core metric.
2. A new tool or flag must replace one; net surface cannot grow.
3. A new concept must fit the one artifact model.
4. A feature that only serves enterprise/ops/reporting does not enter default.
5. If a phase cannot show metric improvement, stop and fix the knife; do not
   add features.

## 8. Risks and stop conditions

| Risk | Response |
|---|---|
| Prompt cuts reduce quality | Benchmark lite vs full; restore only the rules that matter |
| Long tasks get stuck | Budget, stop conditions, one concrete question, resume |
| Multi-agent merge conflicts | Worktree isolation, merge tests, cancel propagation |
| Feature creep returns | Surface budget in CI; admission rules |
| Model quality is insufficient | Provider config; use the best available model; do not compensate with more tools |
| Scope drifts to education/enterprise/surfaces | Defer; the knife comes first |

Stop if a phase cannot show metric improvement, if the surface budget is
exceeded, or if a new feature does not serve the knife.

## 9. Deferred backlog

Not the roadmap until the knife is proven:

- Claude parity items: multimodal input, Plan Mode, rewind, hooks/plugins,
  LSP, OS sandbox, named agent teams, macOS/Windows, second model, desktop,
  web, IDE, cloud sessions.
- Enterprise governance and org reports.
- Ops suite and scheduler.
- Browser automation and document-format sprawl.
- Education vertical packs.

Revisit only when the 20-task benchmark shows the core knife is working.
