Result: done
Files: crates/nikaia-std/src/compiler/prove_terms.nika crates/nikaia-std/src/compiler/prover_walk.nika crates/nikaia-std/src/compiler/lowered/prove_terms.rs crates/nikaia-std/src/compiler/lowered/prover_walk.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/a_guard_on_a_std_predicate_proves_it_after.nika tests/compiler/tests/a_guard_on_a_std_predicate_proves_it_after.stdout
Commit: A guard on a std predicate such as html::is_plain(name) makes it a fact after the guard (ADR-381 D5)
Part: #2242
Changelog: A free function of `std` that answers a `bool` and changes nothing is a named property, as a program's own is (ADR-381 D1, D5): after `return if !html::is_plain(name)`, `assert(html::is_plain(name))` is proved, the precondition of `html::Raw` (ADR-raw-sinks-1 D2).
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
Reviewed: 94a177eeb878548664fde5d083171f8f4f537b2e913b13a426dee6d5c3f39fc0
Pushed: local a13303ebd55c53e9a5f644f8dbd49d2983a9039c
