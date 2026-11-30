# Lite session handoff — 2026-12-01

## State

- Installed binary: `/home/skynet/.local/bin/1agent`
- SHA-256: `0db1ece047da620651d072140c9e8c83639eaf4bb27433e3e09a066c457a257a`
- Last release-code commit: `7fe1f91`
- Latest evidence commit: `58be428`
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
  their files.
- `resume --lite` matches the four-tool checkpoint; a deterministic resume test
  passes. A crash during an in-flight tool still fails closed.
- Large-repo read-only lookup on the real 1Agent tree found `LITE_TOOL_NAMES`
  and its three uses.
- 20 synthetic coding tasks: lite **20/20**, full **20/20**; lite 5.3s
  average, full 22.3s average. The 13-task N=3 run is **39/39** for both.

## What is not done

- Plan Mode, rewind, notebook editing, custom commands.
- 20 tasks are deterministic fixtures; real long-horizon tasks are still pending.
- Pi / OpenCode / Claude Code baselines were blocked by the local permission
  policy or separate provider setup.
- OS-level sandbox, macOS/Windows, second real model.
- Default profile is still opt-in; the plan's default-lite switch is not made.
- Crash during an in-flight tool cannot resume automatically; the runtime fails
  closed to avoid repeating a side effect.

## Next

1. Add Plan Mode and rewind without weakening the four-tool default.
2. Expand to 20 real tasks, including a multi-hour task.
3. Run Pi/OpenCode/Claude baselines with explicit approval or a safe sandbox.
4. Decide when `--lite` becomes the default for `run`/`tui`.
