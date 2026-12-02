# Lite task router — 2026-12-01

The lite surface now selects a small tool pack before the model sees a request:

| Intent | Tools | Budget |
|---|---|---|
| chat / explanation | none | answer mode |
| URL | `fetch_url`, `browser_read` | 12 calls / 8 steps |
| local document (`.pdf`, `.docx`, `.pptx`, `.xlsx`, ...) | `read_document` | 12 calls / 8 steps |
| web search (no URL) | `web_search`, `fetch_url` | 12 calls / 8 steps |
| coding / file action | `read_file`, `write_file`, `edit_file`, `bash` | task budget |
| ambiguous | none; ask one question | ask mode |

Live checks on binary `79f7fdf6…`:

- Web search: `搜索一下 2026 教育部人工智能素养框架的最新解读，总结三条要点`
  → `web_search` (1 rate-limited + 1 ok), `fetch_url` ×2, `completed`; answer cites
  official/aggregated snippets and states what it could not read.
- Document: `读一下 /tmp/moe-framework.docx 并总结四个维度和 12 项指标`
  → one `read_document` call (`unzip+ooxml`, 4,102 chars), `completed`; answer
  lists all four dimensions and twelve indicators.

Not yet routed: images (no vision path), automatic MCP/external-tool selection,
and multi-agent fanout (still explicit `--multi`).
