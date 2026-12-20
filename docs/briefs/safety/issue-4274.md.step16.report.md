Result: done
Files: crates/nikaia-std/src/process.rs crates/nikaia-std/src/runtime/lowered.rs crates/nikaia-std/src/runtime/lowered/process_command.rs crates/nikaia-std/src/runtime/process_command.nika crates/nikaia-std/std.contracts docs/specification/30-nikaia-tooling.md tests/compiler/tests/process_command_join.nika tests/compiler/tests/process_command_join.stdout
Commit: std: a joined command's spawn is one process::Child over every step (ADR-process-command-v1 D3, D4)
Fixes: #4274
Reviewed: 702f1e484431c896cc8745258410667cb701875e9312b815ba075aff777c8a84
Pushed: local d935356c746fcefe0393d872a58ec84d2f0699d5
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
