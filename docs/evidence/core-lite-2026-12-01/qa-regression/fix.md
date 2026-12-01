# Lite Q&A regression — 2026-12-01

Input: `AI 与 SI 的区别是什么`

## What the user saw

- lite treated the question as a coding task (Execute mode).
- It ran `bash` twice to inspect the workspace.
- The model returned `{"status":"ok", ...}`; the TUI printed
  `返回无效结果 · ... unknown variant ok ...`.
- With the session's inherited `max_tool_calls=2`, the run ended
  `needs_evidence · tool-call budget exhausted`.

## Root causes

1. `run` forced `CognitiveMode::Execute` whenever `--lite` was set.
2. Lite answer mode still advertised `bash` and `read_file`.
3. `status: "ok"` was rejected before the lite plain-answer fallback.
4. The lite TUI inherited a tiny full-profile session budget.

## Fixes

- Lite now infers the mode; a comparison/explanation question uses Answer.
- Lite Answer mode advertises **zero tools** and uses a direct-answer prompt.
- Lite accepts plain text and maps `ok/success/done` to `completed`.
- A transient invalid final is rendered as `整理答案格式`, not a user-facing
  failure.
- Lite TUI floors budgets at 24 steps / 40 tool calls.

## Regression coverage

- `runtime::tests::lite_answer_mode_hides_tools_and_accepts_a_plain_answer`
- `cli_e2e::cli_lite_general_question_uses_answer_mode_without_tools`
- `tui_rendering_tests::invalid_final_is_rendered_as_formatting_not_failure`
- `scripts/verify.sh`: pass (1,866 test-ok lines in the transcript).

## Why it escaped the earlier process

The previous TUI smoke only sent `/help` and the canned task
`只回复 TUI-LITE-OK`; the 20-task benchmark is coding-only. Neither exercised a
general-knowledge question in the TUI, so the forced-Execute path, the
tool-budget floor and the invalid-`status` fallback were never crossed.
