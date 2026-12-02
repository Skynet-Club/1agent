# Tool routing benchmark — 2026-12-01

Deterministic lite routing checks (mock provider, no network):

- chat → no tools
- URL → `fetch_url`, `browser_read`
- local document → `read_document`
- web search → `web_search`, `fetch_url`
- coding → `read_file`, `write_file`, `edit_file`, `bash`
- ambiguous → Ask mode, no tools

Result: **6/6 passed** on binary `967bd1ba…`.
Script: `scripts/benchmark-tool-routing.sh`.

Also added: an invalid tool-argument observation now carries the tool's JSON
schema (`argument_schema_attached=true`) so the model can correct parameters in
the next step instead of switching tools. Test:
`runtime::tests::invalid_argument_observation_gets_the_tool_schema`.
