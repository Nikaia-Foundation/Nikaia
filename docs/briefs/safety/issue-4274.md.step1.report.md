Result: partial
Files: crates/nikaia-std/src/runtime/lowered.rs crates/nikaia-std/src/runtime/lowered/process_command.rs crates/nikaia-std/src/runtime/nikaia.proofs crates/nikaia-std/src/runtime/process_command.nika crates/nikaia-std/std.contracts tests/compiler/tests/process_command_links.nika tests/compiler/tests/process_command_links.stdout
Commit: std: process::Command's list links envs and env_removes (ADR-process-command-v1 D2)
Body: `.envs(pairs)` and `.env_removes(names)`, each the same as its link once per entry in the list's order (#4314), written in Nikaia in runtime/process_command.nika; two more lines in process_command_links.
Part: #4274
Reviewed: a211f5e429c04982e57c4b606282e4d7f72bdeef1cd5a9c387dc2eeef462dc3a
Pushed: local f2f916536d4bc5c9be05648bfb77d95886d59c24
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
