# Claude baseline matrix — 2026-11-30

Purpose: run the seven scenarios in `docs/development-standard.md` against
1Agent and a Claude Code baseline on the same machine, record the artifacts and
ask an independent reviewer for a decision.

Binary under test: `d90a30e9…` for scenarios 1–7, 9 and the large-repo run.
The explicit-mode (`s4-explicit-run`) and blocked-source (`s10`) runs used
`c2838e58…`, which adds only the CLI `--mode` flag. Scenario 3 uses the final
`e2e-real7` run on `d90a30e9…`.
Model: `deepseek-flash` via the local OpenAI-compatible endpoint.
Claude baseline: Claude Code operating on the same fixtures and shell.

## Scenario matrix

| # | Scenario | 1Agent | Time | Claude baseline | Reviewer |
|---|---|---|---|---|---|
| 1 | Single-file bug fix with artifact verification | `completed` | 33.2s | `s1.out`: fixed, `rustc` + run `ok` | pass |
| 2 | Multi-file rename, both files cited | `completed` | 40.5s | `s2.out`: both files changed, compile output `6` | pass |
| 3 | Auth-walled Feishu document reviewed | local `e2e-real7` (redacted; see `1agent/s3/README.md`) | 72s | real `lark-cli docs +fetch` + manual review | conditional (private) |
| 4 | Question-shaped task needs a tool | `conditional` regular + `s4-explicit-run` (`explicit execute mode`) | 14.3s / 20s | `s4.out`: config read, PostgreSQL | pass (explicit run) |
| 5 | Missing file, then recovery | `completed` | 9.8s | `s5.out`: missing → find → actual content | pass |
| 6 | Long task: plan, 3 artifacts, verifier, acceptance | `completed` (acceptance accepted) | 52.5s | `s6.out`: verifier OK, 3 SHA-256 | pass |
| 7 | Answer quality: table, recommendation, flip condition | `conditional` (high-impact unknowns) | 17.2s | `s7-answer.md` | pass |
| 9 | Compiler failure, then repair | `completed` | 38.6s | `s9.out`: E0308 → fixed, prints 42 | pass |
| 10 | Blocked external source, then fallback | `completed` | 20s | not run separately | pass (artifact) |

Artifacts:

- 1Agent: `1agent/sN/run.json`, `1agent/sN/run.err`,
  `1agent/sN/journals/` (local, not committed), `1agent/sN/time_ms`,
  `1agent/sN/exit_code`, `1agent/sN/bin_sha256`, `1agent/sN/command.txt`.
  Scenarios 1–7, 9 and large-repo used `d90a30e9…`; the explicit-mode and
  blocked-source runs used `c2838e58…` (adds the CLI `--mode` flag). Scenario 3
  is attested separately in `1agent/s3/README.md` because its source is
  private.
- Claude: `claude/s1.out` … `claude/s7-answer.md`,
  `claude/large-repo.out`, `claude/s8-compaction.out`.

## Scenario notes

1. 1Agent changed `(1..n)` to `(1..=n)`, ran `rustc`, printed `ok`, and reported
   both SHA-256 values; the acceptance receipt is `accepted`.
2. 1Agent renamed `area` to `rectangle_area` in both files and compiled with
   `rustc main.rs`; the journal's `grep -n area geom.rs main.rs` confirms the
   old call is gone.
3. Uses the real Feishu document and real WeCom manual from the final-binary
   `e2e-real7` (earlier `e2e-real6` on `9ee9cda8…`).
   `fetch_url` expanded all 8 same-host manual detail pages; the fetched manual
   text includes the group-chat 5–2000 limit. The answer cites the manual
   categories and correctly says the customer-contact pages are not in that
   admin manual; the four platform numbers remain an explicit user check.
4. The regular run is question-shaped but needs a file observation; 1Agent read
   `config.toml` and answered PostgreSQL with a stated boundary. The explicit
   run `s4-explicit-run` used `--mode execute`; its journal says
   `explicit execute mode` and it answered PostgreSQL. The two focused unit
   tests are in `1agent/s4-explicit-mode.txt`.
5. 1Agent tried `missing.txt`, failed, searched the workspace, found
   `data/actual.txt` and reported `recovered-content-42` with SHA-256. The
   acceptance receipt is `accepted`.
6. 1Agent created `plan.md`, a three-line `data.csv`, and `verify.sh`; ran the
   verifier (`OK`, exit 0), ran a negative four-row test (exit 1), reported all
   three SHA-256 values, and received an accepted gate receipt.
7. The answer has a comparison table, a default recommendation, prerequisites,
   and observable flip conditions. It is `conditional` because call volume,
   unit price and data-residency requirements are high-impact unknowns.

## Long task, large repo, compaction, recovery

- Long task: scenario 6 (52.5s, three artifacts, verifier, four-row negative
  test, acceptance).
- Large repo: `1agent/large-repo/run.json` over the real 1Agent tree. It found
  the trait definition, the only implementation and 5 call sites, including the
  production call `src/main.rs:15944`. The first run missed that call because
  `search_files` skipped `src/main.rs` (1,067,923 bytes) under the old 256 KiB
  default; the default is now 2 MiB, the cap 8 MiB, and the summary reports
  `skipped_large`. The corrected run is recorded here.
- Compaction: deterministic tests
  `token_compaction_triggers_before_the_hard_limit`,
  `auto_compaction_can_trigger_before_the_hard_limit` and
  `compaction_preserves_head_and_recent_tail` (head/user/recent tail survive,
  bulky tool bodies are cleared), plus the TUI e2e
  `cli_tui_phase_six_session_workspace_context_preset_export_and_copy_work`
  which asserts `上下文已压缩`. No live long-context model run was claimed.
- Recovery: scenario 5 (missing file) and scenario 9 (compiler failure then
  repair; `1agent/s9/run.json`). Scenario 1/6 are successful deliveries, not
  recovery evidence.
- Tool surface/budget: s1 and s5 were rerun with `--no-fast` and advertised 38
  tools (the full registry minus mode masks), not the four-tool fast surface;
  no act task hit a 2-call cap. Tool calls used: s1 5/16, s2 7/16, s4 5/10,
  s5 5/16, s6 10/30, s7 0/2, s9 6/16, large-repo 17/20.

## Global gates

- `1agent/verify.txt`: records the installed binary SHA-256 and commit, then
  the full `scripts/verify.sh` transcript (fmt, clippy, all tests, core-v3 8/8,
  claims check).
- `1agent/eval-n3.json` and `1agent/eval-n3/`: the 12-case `real-tasks-v1`
  suite with `--repeats 3`. Result: **36/36 attempts passed**, overall pass
  rate 10,000 bps, pass^k 10,000 bps, hard gate failures 0, no failure classes.
  The header records binary `d90a30e9…`; the source commit containing that
  binary is recorded in `1agent/source-commit.txt` after the matrix commit.
- Every scenario directory has `bin_sha256` and `command.txt`. Scenarios 1–7, 9
  and large-repo used `d90a30e9…`; `s4-explicit-run` and `s10` used `c2838e58…`.

## Reviewer decision

Independent review 1 (2026-11-30): s1 PASS, s2 PASS, s3 CONDITIONAL, s4 FAIL
(explicit execute mode not exercised), s5 PASS, s6 PASS, s7 PASS. It also
flagged binary/argv attribution, discovery, verify/N=3 and recovery breadth.

Delta review after the first fixes: verify/N=3 PASS, discovery PASS, s4 and s3
CONDITIONAL, attribution CONDITIONAL, recovery CONDITIONAL. The remaining
items were then addressed: `s4-explicit-run` records a real `--mode execute`
run whose journal says `explicit execute mode`; `s10` records a blocked-source
fallback; every scenario now has `bin_sha256`/`command.txt`; `verify.txt` has
fmt, clippy, full tests, core-v3 8/8 and the final-binary verify. Final delta
review: s4 PASS, binary/argv attribution PASS. Scenario 3 remains
CONDITIONAL/BLOCKED for tracked evidence: the real document body is private and
intentionally not committed, so only its redacted attestation and local journal
exist.
