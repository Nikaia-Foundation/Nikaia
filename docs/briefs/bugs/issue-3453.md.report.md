Result: done
Files: crates/nikaia-compiler/src/check_core_flow.nika crates/nikaia-compiler/src/check_numbers5.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/bounds_walk.rs crates/nikaia-compiler/src/lowered/check_core_flow.rs crates/nikaia-compiler/src/lowered/check_function.rs crates/nikaia-compiler/src/lowered/check_numbers5.rs crates/nikaia-compiler/src/lowered/lsp.rs crates/nikaia-compiler/src/lowered/render.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia-std/src/bigint.rs crates/nikaia-std/src/runtime/lowered.rs crates/nikaia-std/src/runtime/lowered/hash.rs tests/compiler/tests/a_number_in_a_tuple_or_a_catch_fallback_fits_its_type.nika tests/compiler/tests/a_number_in_a_tuple_or_a_catch_fallback_fits_its_type.stderr tests/compiler/tests/a_number_in_a_tuple_or_a_catch_fallback_that_fits_is_taken.nika tests/compiler/tests/a_number_in_a_tuple_or_a_catch_fallback_that_fits_is_taken.stdout
Commit: A literal in a tuple beside a tuple type, or as a catch fallback, is NK1116 where it does not fit
Body: Probes on HEAD f086d0bd8: `let t: (i64, u8) = (1, 300)`, `return (1, 300)` from `-> (i64, u8)`, `small(5) catch { (2, 256) }` and `one(5) catch { 300 }` of a `u8` all gave NK1343 (rustc literal out of range); expected NK1116 as `let x: u8 = 300` (ADR-285 D24). Cause traced: `constant_fits` (check_numbers5.nika) measured only a folded scalar, and `named_beside` of a tuple type is null; `check_core_flow_try_catch` never called it on the fallback tail. Fix: `tuple_parts_fit` measures each tuple part against its part type, and the catch checks a fallback written in literals alone (`check_core_flow_written_literally`) against what the guarded half answers. Side effect in lowered code: the tuple parts are now a use (D24), so literals in returned tuples carry their type (`0u64`, `let mut own: i64`) in bounds_walk, check_function, lsp, render, bigint, hash; same behaviour.
Fixes: #3453
Tests: new a_number_in_a_tuple_or_a_catch_fallback_fits_its_type (4x NK1343 on $NIKAIA_OLD, 4x NK1116 now) and a_number_in_a_tuple_or_a_catch_fallback_that_fits_is_taken (passes both), --both-settings green; lower-std fixpoint stable; cargo clippy --all-targets -D warnings clean; pre-push green incl. expectations (878 tests)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A number literal in a tuple beside a tuple type, or standing as a `catch` fallback, that does not fit its type is refused as NK1116 instead of reaching rustc (#3453).
Issue: wrong I7: making `number_asked` recurse was not the path; `constant_fits` (check_numbers5.nika) lacked a tuple case and the catch never called it, as the Found guessed second
Friction: `nikaia fmt` on check_core_flow.nika and check_numbers5.nika rewrote about 60 unrelated lines (continuation `if` bodies dedented one tab), so HEAD's files were not in the binary's fmt style; I restored them and re-applied only my hunks unformatted
Disk freed: none (target/nikaia-project-tests 2.0G, / 4.6G free, no new cache entry over 100 MB)
Reviewed: ba417b82caf500113f25358afc40f2b049922ae30196e35d9ab39d5fa35df0a5
Pushed: local d63d6d3c1503bb8eb1460d672bdfabb3769fe9c1
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
