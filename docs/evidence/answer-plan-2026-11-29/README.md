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

## Why the two classifiers stay

A probe over the 8 real-task prompts and 7 representative questions showed the
axes are orthogonal:

| Prompt shape | CognitiveMode | InteractionMode |
|---|---|---|
| fix and write a file | Execute | Act |
| change a config value | Execute | Act |
| compare two files | DecisionAnalysis | Answer |
| create `checksum.txt` | EvidenceResearch | Act |
| summarize notes | DirectAnswer | Act |
| explain Rust | DirectAnswer | Answer |
| "优化一下" | DirectAnswer | Ask |
| "部署这个服务" | DirectAnswer | Act |

The same cognitive mode maps to Act, Answer and Ask; Act maps to four cognitive
modes. Deriving one from the other would send an action request down the answer
path. The wrapper removed the duplicate call sites; the remaining layers are
different decisions, not dead duplication.

## Limits

- This wrapper centralizes the decisions but does not delete the orthogonal
  `InteractionMode` and `CognitiveMode` gates; the probe above shows that
  deletion would change tool routing.
