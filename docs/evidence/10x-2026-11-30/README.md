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
- Native terminal: `terminal_create/exec/destroy` use local `sh -c` and no
  longer require Skynet Workshop; interactive `terminal_write/output` is removed
  from the native registry. `native_backend_creates_and_executes_without_workshop`
  passes.
- `real-tasks-v1` expanded from 8 to 12 cases: multi-file sum, two-file symbol
  rename, changelog append and three-file plan.

## Evidence

- Expanded suite N=1: 12/12 passed, rubric 33/33, hard gates 0.
- Expanded suite N=3: 36/36 attempts passed, pass^k 10,000 bps, hard gates 0.
- `scripts/verify.sh`: pass (fmt, clippy `-D warnings`, all tests, core-v3
  8/8, claims check).
- Distribution: `1.1-dev` and checkpoint tags were pushed to GitHub through the
  Git Data API; remote commit `48752111`, remote tree matched the local tree.
- Installed release binary: `ccc9dcf1bbe3a9e07be668a6d8099f3612edd7ba0cf222fefd85bf1cae04768f`.

## Exact-task self-test

The user's exact WeCom/Feishu prompt was run against a local fake `lark-cli`
fixture (no login, no Workshop). Result: `interaction=act`,
`profile=standard`, 12 native tool calls, and a conditional answer that cites
the fixture document and names four missing sections. The public WeCom page is a
JS shell, so the answer correctly marks manual comparison as unverified.
Artifacts: `e2e-lark2/run.json`, `e2e-lark2/journals/`.

## Flagship live run

`1agent run` on a temporary `counter.rs` fixed the off-by-one with
`saturating_sub`, wrote the file and reported the old/new SHA-256. The journal
is `flagship/journals/`; the answer structure score is 100 with no
`wall_of_text` flag. The CLI reported `conditional` because the run queued
post-run acceptance; the edit itself is verified in the journal.

## Remaining Workshop dependency

Multi-agent `master` dispatch still uses `master_workshop` and the Skynet
Workshop CLI. Replacing it with a native MasterExecutionPort (or removing the
master surface) is the next dependency-removal slice.

## Limits

- One model (`deepseek-flash` via the local OpenAI-compatible endpoint).
- Linux x86_64 only.
- No external audit; that is now out of the product line, not a gap.
