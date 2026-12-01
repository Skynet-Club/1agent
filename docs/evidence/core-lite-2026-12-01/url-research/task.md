# Lite URL research — 2026-12-01

Prompt: `看一下 http://www.moe.gov.cn/srcsite/A06/jcys_jyzb/202611/t20261126_1459657.html ，然后分析我们下一步如何能吃到政策红利。我们是做开源 coding agent / 超级个体工具的团队。`

Result: `completed`. The run called `fetch_url` once (HTTP 200, 1,739
characters) and answered from the page; one later `browser_read` call was
rejected because it only accepts HTTPS, but did not block the answer.

Fixes that made this work:
- a lite request containing a URL exposes only `fetch_url` / `browser_read`,
  not shell or write tools;
- URL research gets 8 steps / at least 8 tool calls instead of the answer-mode
  2-call cap;
- `fetch_url` accepts public HTTP(S) and still rejects private hosts and
  embedded credentials; `browser_read` stays HTTPS-only.

## After the anti-hallucination guardrails

The same prompt now reports the page as the AI literacy framework, not an
equipment procurement document; it says the URL was fetched, notes that the
indicator table is in an attachment not present in the fetched text, and bases
its advice on the notice's four requirements. It no longer calls the date
future or asks the user to paste the page.

## Hard gate

`finish_with_answer` now reads the run journal. If the objective contains a
URL, the interaction mode is not Act, and no `fetch_url`/`browser_read`
observation returned non-empty content, a `completed` answer is downgraded to
`needs_evidence` with the prefix "未成功读取链接，不能据此下结论。". Test:
`runtime::tests::url_answer_without_a_successful_fetch_is_needs_evidence`.
