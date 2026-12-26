Result: done
Files: crates/nikaia-std/src/compiler/prover_walk.nika crates/nikaia-std/src/compiler/lowered/prover_walk.rs crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/nikaia.proofs crates/nikaia-std/src/runtime/nikaia.proofs tests/compiler/tests/a_guard_on_a_whole_number_a_loop_changes_proves_an_index.nika tests/compiler/tests/a_guard_on_a_whole_number_a_loop_changes_proves_an_index.stdout
Commit: A guard on a whole number a loop changes proves an index past the loop
Body: Cause traced: prover_for and the `while` arm of prover_stmt (prover_walk.nika) rebind every name a loop changes, and ProverScope::rebind drops it from `scope.ints`; only names the loop's invariant follows (`state`) were put back, so a `let mut` set to an unreadable value in a loop (`callee = text::parse_i64(a) ?? -1`) was no whole number past it, and `if callee >= 0 && callee < counted.len() { counted[callee] = ... }` drew NK1302 "a part of it is not a whole number it reads". Now a followed whole number (mutable, int, not moved) stays a loose whole number past the loop, as an unreadable assignment already does (ADR-361 D9, #2108), so the guard proves the index (ADR-prover-refusals-v1 D7, NK1302's own help). runtime/nikaia.proofs gains one entry: a goal the prover can now state.
Fixes: #2648
Pushed: local 6d129de72cde5f44ac2afb8d8f4d40d750fefb59
Tests: new a_guard_on_a_whole_number_a_loop_changes_proves_an_index (for and while forms) ok --both-settings, FAILED on $NIKAIA_OLD with NK1302 at counted[callee]; nikaia test --filter loop 125 ok (two failed only in the parallel run and pass alone on new and old); --filter prove 200 ok; pre-push green incl. expectations (823 tests); lower-std fixpoint clean
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A guard on a `let mut` whole number that a loop assigns now proves an index after the loop (#2648)
Issue: complete
Friction: none
Disk freed: none (cache target/nikaia-project-tests 1.3G, / 7.9G free, no new entry over 100 MB)
Reviewed: 8eaaae3881cfc75547c7923e2cc93ba300baba1a624c181bcc7d088d3c38a3f8
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
