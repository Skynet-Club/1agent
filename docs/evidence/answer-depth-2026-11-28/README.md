# Answer depth and readability — 2026-11-28

Branch `1.1-dev`, based on `f1356c9` (v1.0.0-rc.13). The change targets the
reported "answer feels short / unfinished" behavior. The goal is a complete,
trustworthy and scannable answer, not more words: structure first, length only
when the question needs it.

## What changed

- `src/interaction_mode.rs`: explanation, comparison and decision questions
  are `Answer` even when they contain 分析/修复/运行; explicit change requests
  remain `Act`. Added an explanation-marker gate and a change-request guard.
- `src/domain.rs`: `infer_mode` recognizes 对比/选型/取舍/利弊/优缺点/怎么选/
  哪个好 as `DecisionAnalysis`.
- `src/voice.rs`: new `VoiceForm::Answer` for `DirectAnswer` (previously it
  incorrectly used the execution form).
- `src/provider.rs`: the answer contract is now readability-first. It asks for
  a one-line verdict, then the smallest structure that fits: comparison →
  Markdown table; procedure → numbered steps; options/conditions → bullets;
  diagnosis → symptom/cause/fix; missing information that changes the answer →
  one clarify question with 2-3 options. It also requires **前提**, **风险**,
  **下一步** callouts, 1-2 sentence paragraphs, numeric consistency with
  claims, and no padding. The answer-style prompt is 2,900 tokens under a
  2,950 guard (the old guard was 2,800; the extra ~100 tokens buy structure).
- `src/answer_render.rs` and `src/main.rs`: CLI and TUI show the complete
  conclusion by default, plus compact 前提 / 还没确定 / 改判 sections and the
  top evidence. Claims/evidence/constraints/conflicts stay in `--details`.
  The old 2-sentence/280-character brief fold is no longer used for answers.
- `src/runtime.rs`: `terminal_create`/`terminal_output`/`terminal_destroy` no
  longer mark a model turn as a write. An `acceptance_gate` batched with
  `terminal_destroy` now keeps the accepted receipt instead of downgrading a
  correct delivery to `conditional`.
- `src/provider.rs` (artifacts prompt): `acceptance_gate` now lists its exact
  fields, says "Do not invent fields", and requires it to run alone after the
  write/verify result (not batched with a write-capable tool). The previously
  flaky `bug-fix-last-index` case now passes N=3, pass^3 100%.
- `src/task_profile.rs`: the profile guidance now states the **actual hard
  budget** (`max_steps`, `max_tool_calls`, timeout, context tokens) instead of
  advertising 48/80 steps while the runtime stops at 6. It keeps the profile
  recommendation as a separate number and says to answer from what exists when
  the hard budget is exhausted.
- `src/runtime.rs` (budget safety): when steps are exhausted in Answer /
  Decision / Research / Diagnosis / Escalate mode, the runtime now makes one
  tool-free `answer_at_budget` call using the conversation and observations.
  If the model returns `completed` without an accepted receipt or verified
  artifact, `budget_limited_answer` keeps the content but marks it
  `needs_evidence`, adds the budget unknown and a flip condition. Fast chat
  stays on the cheap path and still escalates to the full agent.
- Tests updated in `src/interaction_mode.rs`, `src/domain.rs`, `src/voice.rs`,
  `src/provider.rs`, `src/answer_render.rs`, `src/main.rs`, `src/runtime.rs`,
  `src/task_profile.rs` and `tests/voice_mode_cli.rs`.

## Before / after (same local endpoint, `deepseek-flash`)

### Q1 — Supabase vs self-hosted Rust + PostgreSQL (decision)

| | before | after (installed binary) | Pi | OpenCode | Claude |
|---|---|---|---|---|---|
| visible chars | 746 | 2,025 | 2,246 | 1,879 | 2,417 |
| structure | one-sentence verdict | table + conditions + next-step question + risk | table | table | table |
| table rows | 0 | 7 | 7 | 7 | 7 |
| five dimensions | 0/5 | 5/5 | 5/5 | 5/5 | 5/5 |

Earlier after-runs were 2,731, 2,283 and 2,247 chars; all used a five-dimension
comparison. The 2,025-char version is shorter because it uses a table and
bullets instead of prose. It ends with a concrete question to the user
(three deployment options) and a **风险** callout.

### Q2 — Rust ownership, borrowing and lifetimes (explanation)

| | before | after (installed binary) |
|---|---|---|
| visible chars | 228 (generic `step budget exhausted`) | 4,665 |
| structure | none | 3 main sections, 10 table rows, 11 bullets, 6 Rust code blocks |
| error codes | none | E0382, E0499, E0502, E0505, E0507, E0515, E0596, E0597, E0716 |
| examples | none | 5 blocks compile; 1 is an intentional E0597 lifetime error example |

The answer explicitly states it was not compiled by the agent, gives the
verification command, and asks for the exact error snippet. The reviewer
compiled every block independently with `rustc --edition 2021`.

### Q3 — `E0502` diagnosis (small question, short structured answer)

- 1,923 chars, 5 bullets, a small comparison and 7 Rust snippets.
- Shape: one-line verdict → why it happens → the three lines in the rustc
  error to read → three common forms, each with a minimal fix → **不要做的事**
  → a request for the exact error snippet.
- The snippets are illustrative fragments, not standalone programs; the answer
  does not claim they were compiled. It does not pad: it gives the general fix
  and asks one concrete question to narrow the answer.

### Budget safety — Q2 with `--max-steps 2`

| | before | after |
|---|---|---|
| visible chars | 228 (generic `step budget exhausted`) | 4,642 |
| structure | none | sections, error table, 4 code examples, 前提/风险/下一步 |
| status | needs_evidence, no content | conditional, content plus flip conditions |

The journal now tells the model the real limit: `Hard budget: 2 steps, 2 tool
calls, 180s timeout, 1000000 context tokens`. The default 6-step run is 4,132
chars with the same structure. In both cases the user gets a usable answer
instead of a bare budget error.

### Budget ladder — `checksum-file` (N=3)

| max_steps | passed | pass^3 |
|---|---|---|
| 4 | 3/3 | 100% |
| 6 | 3/3 | 100% |
| 8 | 3/3 | 100% |
| 12 | 3/3 | 100% |

Four steps were already enough for this small delivery. Raising the 6-step
default would add cost without improving this case. Recommendation: keep the
6-step / 8-tool-call default, use `--max-steps` for deeper tasks, and measure a
harder multi-file ladder before applying tiered defaults.

## Structure scorecard

`scripts/answer_structure.py` measures structure instead of word count. It
counts headings, table data rows, bullets, numbered steps, code blocks,
callouts (前提/风险/下一步/注意), questions, paragraphs and the longest
paragraph. It flags wall-of-text, long answers with no structure, comparisons
without a table or bullets, and code questions without an example. The score
is a penalty score (100 = no readability flags); the metric columns are the
primary signal.

`python3 scripts/answer_structure.py --self-test` passes. Example:

| question | file | chars | table | bullets | code | callouts | questions | longest | score |
|---|---|---|---|---|---|---|---|---|---|
| Q1 decision | 1agent | 2,025 | 6 | 9 | 0 | 3 | 1 | 132 | 100 ok |
| Q1 decision | Pi | 2,246 | 6 | 4 | 0 | 1 | 0 | 189 | 100 ok |
| Q1 decision | OpenCode | 1,879 | 6 | 9 | 0 | 1 | 0 | 170 | 100 ok |
| Q2 explanation | 1agent | 4,665 | 9 | 11 | 6 | 4 | 0 | 185 | 100 ok |
| Q2 explanation | Pi | 11,061 | 23 | 6 | 22 | 0 | 1 | 233 | 100 ok |
| Q2 explanation | OpenCode | 11,591 | 15 | 12 | 26 | 0 | 0 | 198 | 100 ok |
| Q3 diagnosis | 1agent | 1,923 | 0 | 5 | 7 | 2 | 0 | 145 | 100 ok |

Q1 shows the intended shift: 1agent is shorter than the earlier 2,731-char
version but has the same structure points as Pi and the shortest longest
paragraph. Q2 is longer than Q3 by necessity (the question asks for a full
explanation), but every section is labelled and each example is a code block.

## Gates

- `scripts/verify.sh`: green (fmt, clippy, full tests, core eval 8/8, claims).
- Full test suite: green, including the new terminal-batch and readability
  tests.
- Product eval `evals/real-tasks-v1.json` with the installed binary, N=1:
  **8/8**, rubric 18/18, decision-completeness floor passed.
- Isolated `bug-fix-last-index` N=3 after the exact-field prompt: **3/3**,
  pass-at-least-once 100%, pass^3 100%. This was the earlier 2/3 flake.
- `checksum-file` (the earlier accepted-receipt loss) now passes after the
  terminal-batch gate fix.
- Installed binary `~/.local/bin/1agent` sha256
  `fe9ff40dd626386c9f1a5195b8e5c0a9de66b283a083f6825954f1caf2f6c8a2`
  (version string remains `1.0.0-rc.13`).
- Previous binary saved as `~/.local/bin/1agent-pre-answer-depth-2026-11-28`
  (sha256 `f91a23b9…`).

## Residual risks

- Answer length and output tokens increase for explanatory questions
  (Q1 ~30 s, Q2 ~35 s, Q3 ~30 s on the local endpoint); the full product eval
  is N=1, not N=3.
- The classifier is heuristic. Tests cover "帮我解释这个做法" as `Answer` and
  "帮我修改这个文件" / "修复这个 bug" as `Act`, but new phrasing needs
  regression cases.
- Structure is prompt-enforced, not schema-enforced. The renderer guarantees
  the full conclusion and compact notes are visible, but it cannot force a
  table when a table is the right structure.
- `acceptance_gate` schema adherence and the "gate alone" batching rule are
  still prompt-enforced; the runtime rejects a gate batched with a write, so
  the model sees `conditional` when it ignores the rule. The observed N=3
  flake is fixed, but a runtime repair retry remains a useful guard.
- Budget defaults are still 6 steps / 8 tool calls. The fix makes the prompt
  truthful and adds a final-answer reserve; it does **not** apply tiered
  Fast/Standard/Deep defaults. The checksum ladder shows 4 steps is already
  enough for a small delivery, so raising defaults without a harder multi-file
  ladder would add cost without evidence of benefit.

## Rollback

```bash
cp ~/.local/bin/1agent-pre-answer-depth-2026-11-28 ~/.local/bin/1agent
git checkout -- src/interaction_mode.rs src/domain.rs src/voice.rs \
  src/provider.rs src/answer_render.rs src/main.rs src/runtime.rs \
  tests/voice_mode_cli.rs docs/architecture.md
```
