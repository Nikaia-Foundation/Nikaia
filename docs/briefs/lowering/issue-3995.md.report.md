Result: done
Files: crates/nikaia-compiler/src/check_copies.nika crates/nikaia-compiler/src/emit_function.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_copies.rs crates/nikaia-compiler/src/lowered/check_walked.rs crates/nikaia-compiler/src/lowered/emit_function.rs crates/nikaia-compiler/src/lowered/emit_kinds.rs crates/nikaia-compiler/src/lowered/sharing.rs crates/nikaia-compiler/src/lowered/ty.rs crates/nikaia-compiler/src/nikaia.proofs docs/builder-facts-lookup.md tests/compiler/tests/a_read_only_self_of_a_small_copy_is_taken_by_value.nika tests/compiler/tests/a_read_only_self_of_a_small_copy_is_taken_by_value.stdout tests/compiler/tests/a_small_copys_self_is_lowered_by_value.nika tests/compiler/tests/a_small_copys_self_is_lowered_by_value.stdout
Commit: A small copy's read-only self is taken by value by one rule, the checker's
Body: `lent_by_value` (check_copies.nika) now takes any result that holds no view (`copy_holds_a_view` false: a copy, `String`, `Vec[i64]`); a result that does not copy also needs the type itself to hold no view (a copy of shared views, where the lowered result could take a lifetime from `self`, keeps `&self`, as the twin never covered such types). The emitter's twin (`small_copy_receiver`, the `lent_twin` branch, `emit_copy_layout`, `emit_copy_layout_named`) is removed. lower-std: the 9 twinned methods (19 `__lent(` sites) are now plain by-value methods and no other method changed receiver; fixpoint reached. Both items in one commit, since item 1 alone leaves the twin dead code. Tests merged into a_small_copys_self_is_lowered_by_value.nika (runs and lowers one program: String, Vec[i64], tuple, own-type results by value; larger copy, non-copy type, mut self, trait method, view result, copy of views with Vec result keep `&self`; `twins false`).
Fixes: #3995
Pushed: local ba1738a1d7b138dd61429e9df1bb2ca514cd002b
Tests: a_small_copys_self_is_lowered_by_value passes --both-settings (failed on HEAD's binary a22c29c25: twins true, shown/listed/mapped differ); a_small_copy_of_views_takes_self_by_value passes; issue probe lowers `fn label(self) -> String { format!("{}..{}", self.start, self.end) }`, prints `3 2..5`; grep `__lent(` in lowered/ finds 0; clippy -p nikaia-compiler clean; pre-push green incl. expectations (948 tests); perf/work gates left to the driver (not measured, no Measure line)
Gate: green
Deviation: Done when asks a Found: line per method whose receiver changed; none changed receiver (the 9 twinned methods took `self` already, now without the twin), so they are listed in a Comment: #3995, not as Found: lines the driver would file as issues.
Found: none
Needs: none
Changelog: A small copy's read-only `self` is taken by value whenever its result holds no view (`String`, `Vec`), by one rule in the checker; the `__lent` twin methods are gone from lowered code.
Issue: complete
Owner: none
Comment: #3995 Methods whose lowering changed: the 9 that had a `__lent` twin (check_walked::written, emit_kinds::reference, emit_kinds::params, sharing::as_str, sharing::remedy, ty::missing, ty::as_str x3) keep `self` by value with the body inline; no method changed between `&self` and `self` otherwise.
Friction: none
Disk freed: none (project-tests cache 477M, 49G free, no new entry over 100 MB)
Reviewed: 91b2f702e88914199cd82a2d925507f17697aab66f01087dd9deb237b3a49add
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDuAnAW4t6UTRVxPHB4
Supervisor: 2026-12-19: auto-accepted (Result/Deviation as written)
