# Lite profile — 2026-12-01

## What changed

- `1agent run --lite` and `1agent tui --lite`.
- Bare `1agent` now opens the lite TUI; explicit `1agent tui` keeps the full
  surface.
- Lite advertises four tools: `read_file`, `write_file`, `edit_file`, `bash`.
- Lite prompt is 249 tokens; tool schema is 597 tokens; total fixed surface is
  846 tokens.
- Lite CLI default budget is 24 steps and 40 tool calls; the full default stays
  6/8.
- `bash` runs one `sh -c` command and returns bounded stdout/stderr plus the
  exit code. In read-only runs it only allows the existing read-only command
  allowlist; write commands, `rg --pre` and `find -exec` are rejected.
- `--multi` adds only `spawn_agent`; one-, two- and three-child fanouts are
  verified.
- `resume --lite` uses the same four-tool checkpoint; a deterministic resume
  test passes.

## Evidence

- Binary: `6b36c7eabc7f5d51c15cce42511215d73bcd2311c244852fe9f4f50e46cb9ca9`
- 20-task benchmark: lite 20/20 at 5.3s average; full 20/20 at 20.4s average.
- Lite 20-task N=3: 60/60 at 5.6s average (measured on `0db1`, before the
  final default/UI-only changes).
- Large-repo read-only lookup on the real 1Agent tree.
- TUI task and bare-TUI command-surface smoke.
- `scripts/verify.sh` passes.
- Full details: `docs/evidence/core-lite-2026-12-01/`.

## Limits

- The 20 tasks are deterministic fixtures, not real long-horizon work.
- Plan Mode, rewind, notebook editing and custom commands are not implemented.
- A crash during an in-flight tool fails closed; it does not auto-resume.
- Pi, OpenCode and Claude Code baselines were not run in this session.
- macOS, Windows and a second real model remain untested.
