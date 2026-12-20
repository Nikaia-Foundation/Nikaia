Result: partial
Files: tools/process-command.nika tests/compiler/tests/process_command_tool.nika tests/compiler/tests/process_command_tool.stdout
Commit: tools/process-command.nika: --strings moves the calls of a child program written as a plain string literal (ADR-process-command-v1 D6)
Body: string_moved decodes a plain literal's escapes (\\ \" \n \t \r \0), moves the calls of the source it holds and writes it back with the same escapes; a literal with another escape, a line break, an f-string or a raw string is left and counted. Needed for the tests' child programs, which hold most of the calls the plain run left.
Part: #4274
Reviewed: c1e0e8fa0916a9bd9eeb394a8e83c213f40fbf9dfdaa90d0d12680c3237f5bc5
Pushed: local d8310e7d9850cf892ed3300d1b6cac7436d2306c
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
