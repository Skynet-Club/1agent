# 1·Agent Repository Rules

Read `/home/skynet/AGENTS.md` first.

Project-specific rules:

- The frozen Skynet Terminal `v0.10.21` must not be modified for this project.
- Domain code must remain independent of UI, operating system, database and model-provider SDKs.
- Execution and file writes are enabled by default for local CLI/TUI; `--read-only` disables them. New side effects still require the explicit permission model, Authority/Policy checks and tests.
- Every model-visible input must be reconstructable from the run journal.
- Tool calls and tool results must be paired in the journal.
- Never log credentials or full secret-bearing request headers.
- Prefer deterministic tests and fake providers over live network calls.
- Update `docs/architecture.md`, ADRs and the Obsidian `1·Agent` note when contracts change.
- Use the development flywheel: requirement -> design -> implementation -> test -> verification -> audit -> document -> next requirement.

## Claude Baseline (mandatory)

Claude Code is the minimum execution baseline for 1Agent. Read
`docs/development-standard.md` before changing runtime, tools, modes, budget,
auth, recovery or answer behavior.

- Explicit user mode wins over the text classifier.
- Task mode must expose the registered delivery tools and a task-sized budget;
  no answer-mode mask or two-call chat cap.
- Unknown tool requests must list registered names; common aliases resolve to
  the real tool.
- Check external CLI/document auth before fetching a login-walled source.
- A scenario weaker than Claude is a P0 release blocker. A blocked environment
  is recorded as blocked, never as passed.
- Every change runs design -> implementation -> test -> `scripts/verify.sh` ->
  scenario QA -> evidence/release note -> accept.
