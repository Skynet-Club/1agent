# AnswerPlan refactor — 2026-11-29

Branch: `refactor/occam`

## Change

`AnswerPlan::new` computes the run's cognitive mode, interaction mode, fast-chat
adjustment, task profile and voice form once. `runtime.rs` uses that plan instead
of re-deriving the same decisions at separate points. No prompt text, threshold or
budget default changed.

Behavior mapping:

- a resume checkpoint mode wins; resume forces `Act`
- fast chat without an `Act` request forces `Answer`; otherwise the existing
  interaction classifier decides
- `Answer` caps tool calls at 2
- fast chat only survives for non-`Act`; fast chat uses the direct-chat profile
- the voice form still derives from the cognitive mode

## Verification

- `./scripts/verify.sh`: pass (core-v3 8/8, claims check)
- `cargo test --lib answer_plan`: 4/4
- real-tasks-v1 eval, N=1, `deepseek-flash` via `127.0.0.1:8787`:
  8/8 passed, 0 hard-gate failures, rubric 18/18, decision completeness
  10,000 bps
- follow-up N=3 eval: 24/24 attempts passed, pass^k 10,000 bps
  (`../answer-plan-n3-2026-11-29/README.md`)
- release binary sha256:
  `3ec673448b67ee777825e1b8b560989d2a374889ebaebeab7c5dd939b0299613`

## Limits

- This wrapper centralizes the decisions but does not yet delete the duplicate
  classifiers. Removing those is the next slice.
