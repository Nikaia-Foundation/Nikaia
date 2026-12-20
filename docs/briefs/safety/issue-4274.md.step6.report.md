Result: partial
Files: tools/process-command.nika tests/compiler/tests/process_command_tool.nika tests/compiler/tests/process_command_tool.stdout
Commit: tools/process-command.nika: a value lent to dir, env or env_remove drops its last .clone()
Part: #4274
Body: `process::run` kept its `env` and its owned values, so calls cloned what they handed it; the links `.dir`, `.env` and `.env_remove` only lend, and the clone drew NK1350 after the move (scripts/commit.nika, java_binding.nika, native_build.nika, pre-push.nika). The tool drops a value's last `.clone()` there, which is sound since a lent value is never moved.
Reviewed: 1563f85e733b68d65e347c8693bccba63e0b01e0a6e3d38ae2e3eb2735a571eb
Pushed: local f5c8b762ee57e935e0a70562cc611d1bf9a147c2
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
