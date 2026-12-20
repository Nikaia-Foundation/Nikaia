Result: partial
Files: crates/nikaia-std/src/process.rs crates/nikaia-std/src/runtime/lowered.rs crates/nikaia-std/src/runtime/lowered/process_command.rs crates/nikaia-std/src/runtime/nikaia.proofs crates/nikaia-std/src/runtime/process_command.nika crates/nikaia-std/std.contracts tests/compiler/tests/process_command_join.nika tests/compiler/tests/process_command_join.stdout
Commit: std: process::Command's pipe, and, or, joined without a shell (ADR-process-command-v1 D2, D4)
Part: #4274
Body: `.pipe(next)`, `.and(next)`, `.or(next)` make a whole of two parts (runtime/process_command.nika, a private `Join` and the parts in `steps`). A link after a join is the whole's, as a shell's `( a | b ) 2>/dev/null`: `command_settled` hands its directory (a part's relative one read from it) and environment (the whole's, then the part's own) to the parts; streams and the deadline stay with the whole. What a whole answers is Nikaia: `command_piped_ok` (pipefail, a part ended by SIGPIPE is no failure), `command_piped` (the code of the last part that failed, stderr in the parts' order), `command_runs_next`, `command_followed`. The platform call `process::command_join` (process.rs, ADR-platform-layer-v1, Rust added for #557 / #125) plans the whole first (programs found, environments checked, files and pipes opened), runs a pipe's parts at once on threads and those of and/or one after the other, with the deadline over every part, and asks the Nikaia rules. `spawn` of a joined command throws for now (left for a later run). Test process_command_join.
Reviewed: 85abe73b304c744b6c3a27b71b2438278bbb6ab4c3655130e319a42b8b7693b6
Pushed: local bf193aee81ee1d0138cab55def6ce4ba91b2a215
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
