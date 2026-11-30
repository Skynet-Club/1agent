# Lite session handoff — 2026-12-01

## State

- Installed binary: `/home/skynet/.local/bin/1agent`
- SHA-256: `03bf9d1290f933d78545a8162309fc3f9bcf85f0581bf57646fb76446db874c0`
- Last release-code commit: `6c4c2ef` (read_file line ranges, child profile, allowlist order, read-only hardening)
- Latest evidence commit: pending
- `scripts/verify.sh`: pass (fmt, strict clippy, all tests, core-v3 8/8,
  claims check)

## What works

- `1agent run --lite` and `1agent tui --lite`.
- Bare `1agent` opens the lite TUI; explicit `1agent tui` keeps the full TUI.
- Four default tools: `read_file`, `write_file`, `edit_file`, `bash`.
- `read_file` supports `offset`/`limit` line ranges.
- Lite prompt 297 tokens + tool schema 567 tokens = **864 tokens**.
- Lite CLI default budget: 24 steps / 40 tool calls (full default remains 6/8).
- Six TUI commands; no advanced drawer entries; a real TUI task returned
  `TUI-LITE-OK`.
- `bash` in read-only runs only allows the existing read-only command
  allowlist; `rg --pre`, `find -exec`, `sort --compress-program`, `sort -oFILE`,
  `file -C/-z` and `date -s...` are rejected. The lite prompt names the allowed
  read-only commands.
- `--multi` adds only `spawn_agent`; one-, two- and three-child fanout wrote
  their files with zero failed spawns. The child inherits the lite/multi
  profile, so `bash` in `allowed_tools` is accepted on the first attempt.
- `resume --lite` matches the four-tool checkpoint; a deterministic resume test
  passes. A live run killed with SIGKILL between model calls resumed and
  completed ten files. A kill during an in-flight tool still fails closed.
- Large-repo read-only lookup on the real 1Agent tree found `LITE_TOOL_NAMES`
  and its three uses in 16 tool calls and 10 model calls.
- 20 synthetic coding tasks: lite **20/20** at 5.5s; full **20/20** at 21.5s.
  The 20-task N=3 run on `0db1` is 60/60 lite, 60/60 checks full (59/60
  completed).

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
