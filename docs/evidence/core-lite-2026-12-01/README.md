# Core lite profile — 2026-12-01

Status: first implementation slice. Binary under test:
`6b36c7eabc7f5d51c15cce42511215d73bcd2311c244852fe9f4f50e46cb9ca9`
(installed release build).

Model: `deepseek-flash` through the local `~/.1a/config.json` provider.

## What changed

- `1agent run --lite` and `1agent tui --lite`.
- Lite default tools: `read_file`, `write_file`, `edit_file`, `bash`.
- New `bash` tool: one call creates the shell context, runs `sh -c`, returns
  bounded stdout/stderr and the exit code, and enforces write permission.
- Lite system prompt: 249 tokens (estimated with the project estimator).
- Lite tool schema: 597 tokens. Total fixed prompt + schema: **846 tokens**.
- Lite TUI command surface: `/help`, `/status`, `/clear`, `/quit`, `/model`,
  `/tools` (6 commands).
- `scripts/benchmark-lite.sh`: creates fresh fixtures and records pass/fail,
  wall time, tool calls and model calls.

The full profile is unchanged: `bash` is registered only in lite, so full keeps
its existing tool set, loop and acceptance path. Lite keeps the normal loop and
adds no new acceptance queue; it simply advertises four tools and a small
prompt.

## Benchmark

Twenty synthetic tasks: bugfix, feature, refactor, test repair, multi-file
config, prototype, JSON sum, missing import, shell script, two-file repair, a
multi-file unittest suite repair, a Rust cargo test repair, multi-file project
features, task/inventory apps, JSON formatting, CSV filtering, regex extraction,
README sections and sort/unique. Each task is created fresh, run once, and
checked by a shell assertion. Same model, same explicit 12-step /
20-tool-call / 300s budget (the lite CLI default is 24 steps / 40 calls).

| Profile | Checks passed | Completed status | Avg time | Tool calls | Model calls |
|---|---:|---:|---:|---:|---:|
| lite | **20/20** | **20/20** | **5.3s** | 80 | 90 |
| full (`--no-fast`) | **20/20** | **20/20** | 20.4s | 152 | 153 |

Per-task results are in `lite/summary.md` and `full/summary.md`; the raw
records and prompts are under `lite/*/result.json` and `full/*/result.json`.
Lite repeated three times: **60/60 checks passed and 60/60 completed** (20 tasks
×3, measured on `0db1`), average 5.6s. Full: **60/60 checks passed and
59/60 completed**, average 21.3s on `0db1`; one csv-filter run returned needs_evidence while the file was correct.
See `reliability.md`.

The lite bugfix run used `read_file` → `bash` → `edit_file` → `bash`, fixed the
off-by-one, ran `rustc`, and returned `ok`. The journal records the lite profile
and the four advertised tools.

Multi smoke: `1agent run --lite --multi` called `spawn_agent`, the child wrote
`child.txt` with `child-ok`, and the parent read it back with `read_file`.
Parent tools: `bash` → `spawn_agent` → `read_file`. Evidence is under
`multi/` (parent and child journals).

Fanout smoke: two `spawn_agent` calls wrote `a.txt` and `b.txt`; the parent read
both and printed `ab`. A second run spawned three children for `a.txt`,
`b.txt` and `c.txt`; evidence: `multi-fanout/` and `multi-fanout3/`.

TUI smoke: `1agent tui --lite` answered `/help` with exactly six commands
(`/help`, `/status`, `/clear`, `/quit`, `/model`, `/tools`) and the drawer did
not contain `/audit`. A second run sent `只回复 TUI-LITE-OK`; the TUI returned
`TUI-LITE-OK` in 1.4s. Bare `1agent` opened the lite TUI with the same six
commands. Transcripts: `tui/transcript.txt`, `tui/task-transcript.txt` and
`tui/bare-transcript.txt`.

Large-repo smoke: `1agent run --lite --read-only` searched the real 1Agent tree,
found `LITE_TOOL_NAMES` at `src/runtime.rs:75` and its three uses at lines 3329,
3408 and 3451, and returned completed without modifying files. It used 11 tool
calls and 7 model calls (mostly `rg` through `bash`). Evidence: `large-repo/`. Read-only `bash`
allows the existing read-only command allowlist; write commands stay blocked.

## Tests

- `tools::terminal::tests::bash_runs_command_and_returns_output`
- `tools::terminal::tests::bash_returns_failure_output_for_self_fix`
- `tools::terminal::tests::bash_allows_read_only_commands_without_write_permission`
- `tools::terminal::tests::bash_blocks_a_write_command_without_write_permission`
- `tools::terminal::tests::bash_blocks_read_only_commands_that_can_execute_another_program`
- `runtime::tests::lite_advertises_four_tools_and_a_small_prompt`
- `runtime::tests::lite_multi_adds_only_spawn_agent`
- `runtime::tests::lite_resume_keeps_the_four_tool_surface`
- `tui_commands::tests::lite_surface_keeps_only_six_commands`
- `tui::tests::lite_drawer_hides_prompts_and_advanced_commands`
- `tool_search_cli` keeps `terminal_exec` first in the full registry.
- `cli_e2e::cli_lite_run_advertises_four_tools`.

`scripts/verify.sh` passes: fmt, strict clippy, full tests, core-v3 8/8,
claims check. Read-only bash rules are summarized in `security.md`.

## Limits

- Twenty tasks, but they are deterministic fixtures, not a long-horizon
  benchmark. The real 1Agent-repo lookup and fanout runs are separate.
- Pi, OpenCode and Claude Code baselines were not run: Pi with automatic
  approvals was blocked by the local permission policy, and the other agents
  need their own provider/session setup. This is recorded as blocked, not
  passed.
- `--multi` has one-child and two-child smoke runs; no larger fan-out benchmark
  yet. No live interrupted-run resume in this slice; the checkpoint resume is
  covered by a deterministic test.
- The installed release binary is the measured artifact; debug runs are not
  used for the table.

## Next

1. Expand the benchmark to 20 tasks, including a long task with an interruption
   and resume.
2. Benchmark `--multi` with real subagents/worktrees.
3. Build and install the release binary; re-run the six-task benchmark.
4. Keep the surface budget below 1,000 tokens and four default tools.
