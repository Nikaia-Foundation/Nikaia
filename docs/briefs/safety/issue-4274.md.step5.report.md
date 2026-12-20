Result: partial
Files: crates/nikaia-std/src/runtime/lowered.rs crates/nikaia-std/src/runtime/lowered/process_command.rs crates/nikaia-std/src/runtime/process_command.nika crates/nikaia-std/std.contracts 
Commit: std: process::Command's envs and env_removes keep their list, as process::run's env did (ADR-process-command-v1 D2)
Part: #4274
Body: `.envs(pairs)` and `.env_removes(names)` took a view of their list (lowered `&[(String, String)]`), so a list whose items are views (`fn f() -> Vec[(String, String)] { return [("A", "1")] }`, a `let` of literals) drew NK1102 at the call, though `process::run(..; env: f())` took it; they now keep the list (`extend`, contract `keeps`), the signature of `process::run`'s `env` and `env_remove`. Found moving scripts/solver.nika.
Reviewed: 1156dd9aad85de958fe725a4a105d05ef1fb90cd078bdedef17abe3c7f841498
Pushed: local 1eff1f3b07da6c0771f068da810b01731b1d26c0
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
