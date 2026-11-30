# 10x Super-Agent checkpoint — 2026-11-30

Work started 2026-11-29 23:20 CST on branch `10x/super-agent`.

## Landed

- `1agent context` exposes the personal context graph (goals, commitments,
  threads, tickets) with `--explain` and `--json`; previously test-only after
  the enterprise Surface removal.
- The unused `evolution` prototype is removed; `experience` is the single
  self-evolution path.
- `standing_approval` is explicitly marked as a library primitive, not wired
  into the CLI/runtime.
- Native terminal: `terminal_create/exec/write/output/destroy` use a local PTY
  and `sh -c`; the interactive round trip passes.
- `real-tasks-v1` expanded from 8 to 12 cases: multi-file sum, two-file symbol
  rename, changelog append and three-file plan.
- Workshop integration fully removed: `master_workshop` deleted, all
  `--workshop-prefix`/detached/poll/agents/jobs/events CLI paths deleted, TUI
  Workshop execution stubbed out, and `grep -ri workshop src/` returns zero.

## Evidence

- Expanded suite N=1: 12/12 passed, rubric 33/33, hard gates 0.
- Expanded suite N=3: 36/36 attempts passed, pass^k 10,000 bps, hard gates 0.
- `scripts/verify.sh`: pass (fmt, clippy `-D warnings`, all tests, core-v3
  8/8, claims check).
- Distribution: `1.1-dev` and checkpoint tags were pushed to GitHub through the
  Git Data API; remote commit `48752111`, remote tree matched the local tree.
- Installed release binary: `c2838e58862c9d2fe819e0ec0ee49d5d7e3353095a912bbf34426defbd5727fe`
  (adds the CLI `--mode` flag). The Claude baseline matrix and the N=3 suite
  were captured on `d90a30e9a3e1cbbe32427286e30dc6b312fed96aaf2db8dd7d631402902196c6`;
  `scripts/verify.sh` passes on both.
- Final distribution: remote `1.1-dev` carries tag
  `checkpoint-claude-matrix-final-2026-11-30`; earlier tags
  `checkpoint-standalone-final-2026-11-30` and
  `checkpoint-claude-alignment-2026-11-30` remain.

## Exact-task self-test

The user's exact WeCom/Feishu prompt was run against a local fake `lark-cli`
fixture (no login, no Workshop). Result: `interaction=act`,
`profile=standard`, 12 native tool calls, and a conditional answer that cites
the fixture document and names four missing sections. The public WeCom page is a
JS shell, so the answer correctly marks manual comparison as unverified.
Artifacts: `e2e-lark2/run.json`, `e2e-lark2/journals/`.

## Real-task self-test

The same prompt was then run against the real `lark-cli` (v1.0.98, bot
identity) and the real Feishu document.

Accepted run (`e2e-real4`, final binary `21626ea8...`):

- `profile=standard`, `interaction=act`.
- `read_source` read the Feishu document through `lark-cli docs +fetch`:
  12 chapters, revision 23, with the document comments.
- The answer is `conditional` and gives a concrete P0/P1/P2 review of the real
  document. Its one flip condition is the platform limits (monthly group
  sends, customer-group size, live-code groups, daily adds) that could not be
  checked against the WeCom manual.
- The WeCom manual landing page is a JavaScript shell. `fetch_url` now returns
  its same-host detail links with anchor text; the model did not reliably
  follow them, so the manual remains unverified in this run.

QA rejection: an intermediate run (`e2e-real5`) returned `completed` but
described WeCom manual columns that were not present in the tool output. The
claim was unsupported and the run was rejected. The system-prompt line added
for that run was reverted because it did not change behavior and exceeded the
prompt budget. The real-task journals contain the private document body and
are intentionally not committed.

## Flagship live run

`1agent run` on a temporary `counter.rs` fixed the off-by-one with
`saturating_sub`, wrote the file and reported the old/new SHA-256. The journal
is `flagship/journals/`; the answer structure score is 100 with no
`wall_of_text` flag. The CLI reported `conditional` because the run queued
post-run acceptance; the edit itself is verified in the journal.

## Native master and interactive PTY

`master run` dispatches the profile's `runtime_command` in the work-item
workspace. The CLI integration test `master_run_dispatches_a_local_agent` passes
with `PATH=/usr/bin:/bin`. The installed binary also ran the same plan in the
final rerun below.

The Workshop adapter, `--workshop-prefix`, detached sessions and the
Workshop-only agents/jobs/events commands are removed. 1Agent is standalone:
no Workshop symbols remain in `src/`, and the CLI help contains no Workshop
options.

`terminal_create/write/output/destroy` now use a local PTY; the round-trip test
`native_pty_write_and_output_round_trip` passes, and the release binary exposes
40 tools including `terminal_write` and `terminal_output`.

The installed binary also ran the interactive task end to end. It chose
`profile=standard`, `interaction=act`, and called
`terminal_create -> terminal_write -> terminal_output -> terminal_destroy`;
the output contained `pty-final-ok`. The answer is `conditional` only
because `terminal_write` is a write-class tool and the run did not request an
`acceptance_gate` receipt. Artifacts: `pty-e2e3/run.json`,
`pty-e2e3/journals/`.

A first attempt exposed a real fast-mode bug: an explicit PTY task was
classified `fast`, whose tool surface omitted `terminal_write/output/destroy`.
Terminal/PTY intent now forces the Standard profile; the rerun above passes.

The final standalone binary completed the full native master cycle:
`master run` returned `T1 · Completed`, `master verify` returned `Verified`,
and the artifact `out.txt` = `standalone-final2`, SHA-256
`b7ed6d160ebd971380a924a4e48abe140e4b1af5a464c59bab15f82ef178146c`.

The exact WeCom/Feishu prompt was rerun with the real `lark-cli` and the real
document (`e2e-real6`). `fetch_url` detected the navigation shell, fetched all 8
same-host detail pages and included the manual text (for example, the group-chat
limit 5–2000). The answer cites the manual categories and correctly notes that
the customer-contact pages are not in this admin manual, so the four platform
numbers remain a user check. `read_source` also runs `lark-cli auth status`
first and accepts a ready bot identity.

The final PTY run (`pty-standalone2`) again called
`terminal_create -> terminal_write -> terminal_output -> terminal_destroy` and
read `standalone-pty-ok`, with no Workshop binary on PATH.

PTY edge coverage now includes `resize` (`stty size` = 30x100),
`submit=false` (line is not executed until Enter), `require_idle` (refuses a
busy stream), and parent-exit cleanup (the shell is killed by
`PR_SET_PDEATHSIG`). All four tests pass.

## Limits

- One model (`deepseek-flash` via the local OpenAI-compatible endpoint).
- Linux x86_64 only.
- No external audit; that is now out of the product line, not a gap.
