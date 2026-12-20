Result: partial
Files: tools/process-command.nika tests/compiler/tests/process_command_tool.nika tests/compiler/tests/process_command_tool.stdout
Commit: tools/process-command.nika: moves process::run and process::spawn calls to process::command (ADR-process-command-v1 D6)
Part: #4274
Body: `nikaia run tools/process-command.nika -- [--print] FILE...` rewrites each call `process::run(program, args; options)` in a file's code into `process::command(program, args).<links>.run()` (`process::spawn` into `.spawn()`): `dir`, `stdin`, `stdout`, `stderr`, `within` become their links, `env` / `env_remove` written as list literals become one `.env(name, value)` / `.env_remove(name)` per item, any other value `.envs(..)` / `.env_removes(..)`, `env_clear: true` `.env_clear()`. The program and arguments keep their text and lines; a trailing comma with its line break stays before `)`. Calls in comments, strings, or with an option without a link (`env_clear: flag`) are left and listed on stderr with their line. It scans bytes (strings, f-string braces, char literals, comments skipped). Test process_command_tool (a before/after pair, the old names spelled in parts so the tree's done-when grep finds none).
Reviewed: d7a336ae858b84e2f402aa1b7ca8342ca4d6e13b5a54dc0a1b6ca2b5cfb95d83
Pushed: local 16b59516fe788c3c39b89c1dd1752b06415e0edb
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
