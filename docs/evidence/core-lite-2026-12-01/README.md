# Core lite profile — 2026-12-01

Status: first implementation slice. Binary under test:
`03bf9d1290f933d78545a8162309fc3f9bcf85f0581bf57646fb76446db874c0`
(installed release build).

Model: `deepseek-flash` through the local `~/.1a/config.json` provider.

## What changed

- `1agent run --lite` and `1agent tui --lite`.
- Lite default tools: `read_file`, `write_file`, `edit_file`, `bash`.
- `read_file` accepts `offset` and `limit` for a line range, so a large file
  can be inspected without loading the whole file.
- New `bash` tool: one call creates the shell context, runs `sh -c`, returns
  bounded stdout/stderr and the exit code, and enforces write permission.
- Lite system prompt: 297 tokens (estimated with the project estimator).
- Lite tool schema: 567 tokens. Total fixed prompt + schema: **864 tokens**.
- Lite TUI command surface: `/help`, `/status`, `/clear`, `/quit`, `/model`,
  `/tools` (6 commands).
- `scripts/benchmark-lite.sh`: creates fresh fixtures and records pass/fail,
  wall time, tool calls and model calls.

The full profile keeps its existing tool set, loop and acceptance path;
`bash` is registered only in lite, and `read_file` gains optional line-range
fields. Lite keeps the normal loop and adds no new acceptance queue; it simply
advertises four tools and a small prompt.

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
| lite | **20/20** | **20/20** | **5.5s** | 97 | 103 |
| full (`--no-fast`) | **20/20** | **20/20** | 21.5s | 174 | 172 |

Per-task results are in `lite/summary.md` and `full/summary.md`; the raw
records and prompts are under `lite/*/result.json` and `full/*/result.json`.
Lite repeated three times: **60/60 checks passed and 60/60 completed** (20 tasks
×3, measured on `0db1`), average 5.6s. Full: **60/60 checks passed and
59/60 completed**, average 21.3s on `0db1`; one csv-filter run returned
needs_evidence while the file was correct. The N=3 run predates the final
child-profile and default changes; see `reliability.md`.

The lite bugfix run read `counter.rs`, changed one line, ran `rustc`, and
returned `ok`. The journal records the lite profile
and the four advertised tools.

Multi smoke: `1agent run --lite --multi` called `spawn_agent`, the child wrote
`child.txt` with `child-ok`, and the parent read it back with `read_file`.
Parent tools: `bash` → `spawn_agent` → `read_file`. Evidence is under
`multi/` (parent and child journals). The child now inherits the lite/multi
profile, so a child spawned with `bash` in `allowed_tools` starts on the first
attempt; all three fanout runs recorded zero failed spawns.

Fanout smoke: two `spawn_agent` calls wrote `a.txt` and `b.txt`; the parent read
both and printed `ab`. A second run spawned three children for `a.txt`,
`b.txt` and `c.txt`; evidence: `multi-fanout/` and `multi-fanout3/`.

TUI smoke: `1agent tui --lite` answered `/help` with exactly six commands
(`/help`, `/status`, `/clear`, `/quit`, `/model`, `/tools`) and the drawer did
not contain `/audit`. A second run sent `只回复 TUI-LITE-OK`; the TUI returned
`TUI-LITE-OK` in 1.4s. Bare `1agent` opened the lite TUI with the same six
commands. Transcripts: `tui/transcript.txt`, `tui/task-transcript.txt` and
`tui/bare-transcript.txt`.

Real repository task: a copy of `skynet-club-skill` (Python, 85 existing tests)
was given one feature request: add `Memory.search` plus `notes search`, tests
and no regression. Three independent runs, three fresh copies, same lite
binary. All three returned `completed`; the full suite passed (95/91/91 tests)
and a hidden acceptance suite written outside the repository passed 4/4 in
every run. First-delivery usable: **3/3**; human edits: **0**; elapsed
**92s / 58s / 83s**; 5–6 files changed. The agent also repaired an unrelated
date fixture in `tests/test_signals.py` so the existing suite could pass.
A second, larger task added `notes export` / `notes import` with version
validation, idempotent merge, replace, file I/O and tests. Again three fresh
copies and three runs: **3/3** completed, full suite 98/94/91 passed, hidden
acceptance 4/4 each, **79s / 70s / 67s**, 4–5 files changed. Evidence:
`real-task/export-import/`.

Across both real tasks: **6/6 first-delivery runs, 0 human edits, 58–92s per
run**. This is real multi-file work, not a fixture, but it is still **not** the
30-minute long-horizon test. That gap remains.

Live resume: a lite run creating `f1.txt`…`f10.txt` was killed with SIGKILL after
12 seconds (seven files written, journal ending at a model request). `1agent
resume --journal <path> --lite` continued the same journal, finished all ten
files and returned completed; the files read `12345678910`. Evidence:
`resume-live/`.

Large-repo smoke: `1agent run --lite --read-only` searched the real 1Agent tree,
found `LITE_TOOL_NAMES` at `src/runtime.rs:75` and its three uses at lines 3329,
3408 and 3451, and returned completed without modifying files. It used 16 tool
calls and 10 model calls (mostly `rg` through `bash`, plus one line-range
`read_file`). Five attempts were denied in read-only mode and the agent
recovered without exhausting the budget. Evidence: `large-repo/`. Read-only `bash`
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
- `cli_e2e::cli_lite_accepts_bash_in_allowed_tools`.
- `tools::tests::read_file_line_range_returns_only_requested_lines`.
- `tools::subagent::tests::lite_multi_parent_passes_the_profile_to_the_child`.

`scripts/verify.sh` passes: fmt, strict clippy, full tests, core-v3 8/8,
claims check. Read-only bash rules are summarized in `security.md`.

## Limits

- Twenty tasks, but they are deterministic fixtures, not a long-horizon
  benchmark. The real 1Agent-repo lookup and fanout runs are separate.
- Pi, OpenCode and Claude Code baselines were not run: Pi with automatic
  approvals was blocked by the local permission policy, and the other agents
  need their own provider/session setup. This is recorded as blocked, not
  passed.
- `--multi` has one-, two- and three-child smoke runs; no larger fan-out
  benchmark yet. Live resume was tested after a kill between model calls; a
  kill during an in-flight tool still fails closed.
- The installed release binary is the measured artifact; debug runs are not
  used for the table.

## Next

1. Add a long task with a real interruption and resume.
2. Benchmark `--multi` with real subagents and worktrees.
3. Run Pi, OpenCode and Claude Code baselines in an approved sandbox.
4. Keep the surface budget below 1,000 tokens and four default tools.
