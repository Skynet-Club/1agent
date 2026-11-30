# Lite profile — 2026-12-01

## What changed

- `1agent run --lite` and `1agent tui --lite`.
- Bare `1agent` now opens the lite TUI; explicit `1agent tui` keeps the full
  surface.
- Lite advertises four tools: `read_file`, `write_file`, `edit_file`, `bash`.
- Lite prompt is 297 tokens; tool schema is 567 tokens; total fixed surface is
  864 tokens.
- Lite CLI default budget is 24 steps and 40 tool calls; the full default stays
  6/8.
- `bash` runs one `sh -c` command and returns bounded stdout/stderr plus the
  exit code. In read-only runs it only allows the existing read-only command
  allowlist; write commands, `rg --pre` and `find -exec` are rejected.
- `read_file` accepts `offset` and `limit` for a line range; large files can be
  inspected without loading the whole file.
- `--multi` adds only `spawn_agent`; one-, two- and three-child fanouts are
  verified, and the child now inherits `--lite`/`--multi`. A child spawned with
  `bash` in `allowed_tools` starts on the first attempt; a lite-only bash tool
  is registered before `--allowed-tools` validation.
- `resume --lite` uses the same four-tool checkpoint; a deterministic resume
  test passes.

## Evidence

- Binary: `03bf9d1290f933d78545a8162309fc3f9bcf85f0581bf57646fb76446db874c0`
- 20-task benchmark: lite 20/20 at 5.5s average; full 20/20 at 21.5s average.
- Lite 20-task N=3: 60/60 at 5.6s average (measured on `0db1`, before the
  final child-profile, allowlist-order and default/UI changes).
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
