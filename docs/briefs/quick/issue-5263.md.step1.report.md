Result: done
Files: crates/nikaia-std/src/block.rs
Commit: The heap walk of a tree is a function of its own
Body: `DeepSize::heap` of `CheckFacts` sums the walks of hundreds of `BTreeMap`s and `BTreeSet`s. Inlined into one another, they send LLVM's loop strength reduction into a search without end: with the change for #5263 beside it, rustc stood in that one unit for over 20 minutes, twice, and was stopped (gdb: `IVUsers::AddUsersIfInteresting`, `ScalarEvolution::getAddExpr`). `#[inline(never)]` on the two walks; the whole build then took 8 minutes. Two attributes in existing Rust, no new code.
Part: #5263
Gate: green
Changelog: none
Reviewed: 308322a3432dab04ee7df6bcb4cd7d67aa3b3bbd28137fc3dc9e290ed1bcd45a
Pushed: local dae08327facef845fce0106c81598fefd8eada2a
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx7GuZeyoBgsidSUJk
