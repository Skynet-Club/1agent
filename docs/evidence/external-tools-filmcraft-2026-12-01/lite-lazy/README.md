# Lazy external tool path — Filmcraft in lite

Initial lite surface for this external-tool task: `describe_self`, `request_tools`
(2 tools, no 17 MCP schemas up front). The agent requested the command tools plus
a verification tool, then:

- `mcp_filmcraft_command_list` once
- `mcp_filmcraft_command_run` five times (new project, color matte, sequence,
  place clip, export)
- terminal/ffprobe verification

Result: `completed`, 3.008s 1920x1080 H.264 red clip, ffprobe checked.
Binary: `d8d46d40…`.
