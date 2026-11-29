# Flagship scenario: the solo developer

## User

One person maintains a small Rust project: code, tests, changelog and release
notes. They need an agent that can read the repository, make a change, verify the
artifact and report the exact evidence without a team.

## Job

1. Read the relevant files and the project conventions.
2. Fix or extend the code and write the change.
3. Verify the artifact (file exists, content changed, checksum where needed).
4. Report the conclusion, evidence, assumptions and the condition that would
   change the answer.
5. Keep the change recoverable and bounded.

## Product surface

- `1agent run` / `1agent tui` for the task.
- `read_file`, `search_files`, `write_file`, `edit_file`, `verify_artifact`,
  `acceptance_gate`.
- `1agent context` for the personal project view.
- `1agent audit` / `replay` when the run needs review.
- `1agent accept` when delivery needs a post-run acceptance decision.

## Evidence

`real-tasks-v1` v1.3 exercises this scenario with:

- `bug-fix-last-index`: read, fix, write, verify `counter.rs`.
- `multi-file-total`: read two files, compute, write, cite both.
- `rename-symbol-two-files`: edit two files consistently.
- `append-changelog`: preserve existing content and add a section.
- `three-file-plan`: create three artifacts from one spec.
- `config-retries`, `data-processing-sales`, `long-task-plan`: other solo-dev
  operations.

N=3 result: 36/36 attempts, pass^k 10,000 bps, rubric 33/33, hard gates 0.
See `docs/evidence/10x-2026-11-30/`.

## Why this is the flagship

It uses the four product themes together: deliver a real artifact, stay
continuous with project context, act autonomously through tools, and stay
controllable through evidence and recovery. It does not require enterprise
governance, a team IdP or an agent marketplace.

## Next live check

Run one real repository task with the local model and a human reviewer, record
the run journal, wall-clock time and the reviewer's accept/reject decision.
