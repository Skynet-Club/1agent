# Real tool-use benchmark — 2026-12-02

Three live lite tasks with the installed binary and the local model config:

- document: local DOCX with a unique marker → `read_document`, marker in answer
- shell: read three numbers and sum them → `bash`, answer `15`
- chat: exact short reply → no tools

Result: **3/3 passed**. This complements the mock-provider routing benchmark
(6/6) and the Filmcraft MCP runs. It is a small suite, not a broad tool-use
benchmark yet; web search, images, and arbitrary MCP servers still need
repeatable fixtures.
