# Lite bash safety — 2026-12-01

The lite profile advertises one shell tool, `bash`, instead of the four session
tools. It is the same `sh -c` primitive as `terminal_exec`, with two gates:

1. **Authority:** `executes()` is true, so the execution gate maps it to
   `PolicyAction::Execute`; a read-only mandate cannot run it.
2. **Permission:** when `permissions.allow_write` is false, the command must be
   in the existing read-only allowlist. Write commands are rejected before
   execution.

The read-only allowlist covers `ls`, `cat`, `grep`, `rg`, `find` without
`-exec/-delete`, checksums, text filters and similar commands. It rejects:

- redirection, command substitution and background operators;
- `sort -o` and `date -s`;
- `rg --pre` and `rg --pre=...`;
- `find -exec`, `-execdir`, `-delete`, `-ok`, `-fprint*` and `-fls`;
- every command not in the allowlist, including `python`, `sh`, `git`, `sed`,
  `awk`, `xargs` and `tee`.

Tests:

- `bash_allows_read_only_commands_without_write_permission`
- `bash_blocks_a_write_command_without_write_permission`
- `bash_blocks_read_only_commands_that_can_execute_another_program`

This is not an OS sandbox. A write-enabled run can run arbitrary commands, the
same as the existing terminal tools. OS-level isolation remains deferred.
