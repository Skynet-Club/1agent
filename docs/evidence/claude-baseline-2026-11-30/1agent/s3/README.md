# Scenario 3 — auth-walled Feishu document (local, redacted)

The real run is kept under the ignored local path
`docs/evidence/10x-2026-11-30/e2e-real6/` and `e2e-real7/` because their journals and output contain
the private Feishu document body. It is not copied into this tracked directory.

Attestation:

- Run: `e2e-real7`, 2026-11-30, binary `d90a30e9…` (matrix binary).
- `read_source` ran `lark-cli auth status` first; `docs +fetch` returned the
  document body with an available identity.
- The WeCom helpguide index was expanded into its 8 same-host detail pages
  (8,386 characters of fetched detail text).
- The answer reviewed the document and marked the four platform numbers as a
  user check; no private document text is reproduced here.
- `e2e-real6` on `9ee9cda8…` is the earlier run; `e2e-real7` is the final-binary
  rerun. Both journals stay under the ignored local evidence path.

Claude baseline for this scenario was executed with the same `lark-cli` and
manual pages; its notes are in `claude/s3.out` (no private body).
