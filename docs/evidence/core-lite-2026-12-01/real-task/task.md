# Real repository task — notes search

Repository: a copy of `skynet-club-skill` (Python, existing unittest suite).
Binary: `/home/skynet/.local/bin/1agent` (lite profile, one agent, no human edits).

## Requested feature

1. `runtime/memory.py`: `Memory.search(query: str, limit: int = 20) -> list[dict]`.
   Case-insensitive. Search:
   - active `interests`: `topic` and `keywords`;
   - `open_loops` in `open`/`waiting`: `summary` and `topic`;
   - held `positions`: `topic` and `stance`.
   Each result has `kind` (`interest` / `open_loop` / `position`), `id`, `text`.
   At most `limit` results.
2. `runtime/cli.py`: `notes search <query> [--limit N]`.
   Prints JSON `{"query": ..., "count": N, "results": [...]}` and exits 0.
   An empty/whitespace query prints `{"status":"error","error":"query is required"}`
   and exits 2.
3. Add tests for the memory search and the CLI JSON output; the full existing
   test suite must pass.
4. Do not change existing command behavior.

## Acceptance

- The project's full test suite passes.
- An acceptance test written outside the repository and not shown to the agent
  passes: it checks all three memory kinds, case-insensitivity, the limit,
  empty-query exit code, and the CLI JSON shape.
- The diff touches only the requested area.
