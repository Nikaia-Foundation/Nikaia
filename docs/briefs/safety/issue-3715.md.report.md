Result: done
Files: crates/nikaia-std/src/compiler/comptime_tree.nika crates/nikaia-std/src/compiler/lowered/comptime_tree.rs crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/nikaia.proofs crates/nikaia/src/comptime_run.rs tests/compiler/tests/comptime_default_beside_refused_stream.stderr tests/compiler/tests/known/a_comptime_is_not_rebuilt_for_an_edit_it_does_not_reach.nika tests/compiler/tests/known/a_comptime_is_not_rebuilt_for_an_edit_it_does_not_reach.stdout tests/compiler/tests/a_comptime_is_not_rebuilt_for_an_edit_it_does_not_reach.nika tests/compiler/tests/a_comptime_is_not_rebuilt_for_an_edit_it_does_not_reach.stdout
Commit: A build-time program holds only what its value reaches (ADR-321 D4)
Body: comptime_tree.nika gains a reach walker (ComptimePiece, comptime_pieces, comptime_reach_kept, comptime_items_kept): every item counted by the names that reach it and the words it reads (types, paths, patterns, grammar patterns, dsl text, over-approximately); an impl is kept with its target type, or always where no item declares that type; reached from the value function and main to a fixpoint. comptime_computed prunes every unit after the D8 shipped-ledger check (a dependency's ledger is still derived and compared whole) and before inference and lowering, so the bundle key is the digest of the reached text only. Rust added (for #557 / #125): two host adapters in comptime_run.rs (unit_pieces, keep_items), glue only. comptime_default_beside_refused_stream.stderr loses "1 other error": the default's program no longer holds the refused @stream grammar it never calls.
Fixes: #3715
Tests: known defect committed first (f552cdb9: `asked rustc: 2` on the unfixed tree), moved by `nikaia test --known`, green --both-settings; --filter comptime 30 (1 re-recorded, above), build_time 9, dependency 25, a_dependency_whose 1 green; clippy -D warnings, cargo fmt, comptime_run:: unit tests, pre-push green; lower-std fixpoint (cargo build after it a no-op)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Build-time values are keyed by what they reach: the program that computes a `comptime` holds only the items its initialiser reaches (ADR-321 D4), so an edit elsewhere in the package reuses the cached run instead of building it again.
Issue: complete
Comment: #3689 the reach pruning of #3715 landed: a compiler-package comptime's sub-program now holds only the items reachable from its initialiser (comptime_tree.nika comptime_reach_kept), after the D8 check; To build (1) can be measured again on it
Friction: none
Disk freed: none; target/nikaia-project-tests 830M, / 9.3G free, no new cache entry over 100 MB
Reviewed: f494bddc0d9673b872ebb58b845498592b7573220971193a66f953f7f36a8994
Pushed: local b04f17b0045f82e3eacf08c27146fd3d23743c6a
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
