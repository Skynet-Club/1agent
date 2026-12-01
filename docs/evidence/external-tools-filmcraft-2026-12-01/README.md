# Filmcraft external-tool run — 2026-12-01

Filmcraft is not a built-in tool; 1Agent drives it over MCP.

Config: a stdio server `filmcraft-cli mcp --demo` (headless) or
`filmcraft-cli mcp --bridge 127.0.0.1:9886` (running desktop app).

Task: create a 3-second red clip and export it to `red.mp4`, then verify the
file with ffprobe.

Result: `completed`. The agent used `mcp_filmcraft_command_run` three times to
new a color matte, build a sequence, and export media; it then checked the file
with ffprobe. Output: 1920x1080, 30fps, 3.000s, H.264, red pixel (254,1,0).

Before the fix, the MCP proxy rejected Filmcraft's schema
(`$.params: schema type is required`) because Filmcraft uses untyped `params`,
`$ref` step items and union types such as `["boolean","null"]`. The local schema
subset now accepts untyped/ref/union fields and leaves full validation to the
server. Regression test:
`tools::tests::accepts_untyped_mcp_params_union_types_and_refs`.

Security note: the MCP server itself reads and writes where the user can; the
1Agent read-root does not sandbox a third-party MCP process. For school or
untrusted use, run Filmcraft under a dedicated account/container and restrict
the MCP server's environment.
