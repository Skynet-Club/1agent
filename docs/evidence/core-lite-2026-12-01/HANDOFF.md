# Lite session handoff — 2026-12-01

## State

- Installed binary: `/home/skynet/.local/bin/1agent`
- SHA-256: `acdbc0fad30cbadc6bf9a5c5022ef4e432b4a63f5ebdb7fe35431abf313b2a44`
- Last release-code commit: `ea0b369` (child-profile and allowlist-order fix)
- Latest evidence commit: pending
- `scripts/verify.sh`: pass (fmt, strict clippy, all tests, core-v3 8/8,
  claims check)

## What works

- `1agent run --lite` and `1agent tui --lite`.
- Bare `1agent` opens the lite TUI; explicit `1agent tui` keeps the full TUI.
- Four default tools: `read_file`, `write_file`, `edit_file`, `bash`.
- Lite prompt 249 tokens + tool schema 597 tokens = **846 tokens**.
- Lite CLI default budget: 24 steps / 40 tool calls (full default remains 6/8).
- Six TUI commands; no advanced drawer entries; a real TUI task returned
  `TUI-LITE-OK`.
- `bash` in read-only runs only allows the existing read-only command
  allowlist; `rg --pre` and `find -exec` are rejected.
- `--multi` adds only `spawn_agent`; one-, two- and three-child fanout wrote
  their files with zero failed spawns. The child inherits the lite/multi
  profile, so `bash` in `allowed_tools` is accepted on the first attempt.
- `resume --lite` matches the four-tool checkpoint; a deterministic resume test
  passes. A crash during an in-flight tool still fails closed.
- Large-repo read-only lookup on the real 1Agent tree found `LITE_TOOL_NAMES`
  and its three uses.
- 20 synthetic coding tasks: lite **20/20** at 5.2s; full **20/20** checks at
  21.1s (19/20 completed). The 20-task N=3 run on `0db1` is 60/60 lite, 60/60
  checks full (59/60 completed).

## What is not done

- Plan Mode, rewind, notebook editing, custom commands.
- 20 tasks are deterministic fixtures; real long-horizon tasks are still pending.
- Pi / OpenCode / Claude Code baselines were blocked by the local permission
  policy or separate provider setup.
- OS-level sandbox, macOS/Windows, second real model.
- Bare `1agent` opens the lite TUI, but `1agent run` without `--lite` still
  uses the full profile.
- Crash during an in-flight tool cannot resume automatically; the runtime fails
  closed to avoid repeating a side effect.

## Next

1. Add Plan Mode and rewind without weakening the four-tool default.
2. Expand to 20 real tasks, including a multi-hour task.
3. Run Pi/OpenCode/Claude baselines with explicit approval or a safe sandbox.
4. Decide when `--lite` becomes the default for `run`/`tui`.
