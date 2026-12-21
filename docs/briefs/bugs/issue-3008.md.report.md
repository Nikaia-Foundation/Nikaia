Result: done
Files: crates/nikaia-std/src/compiler/bounds_walk.nika crates/nikaia-std/src/compiler/check_core_stmt.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/bounds_walk.rs crates/nikaia-std/src/compiler/lowered/check_core_stmt.rs crates/nikaia-std/src/compiler/nikaia.proofs crates/nikaia-std/src/runtime/lowered.rs crates/nikaia-std/src/runtime/lowered/abort_lines.rs crates/nikaia-std/src/runtime/nikaia.proofs tests/compiler/tests/a_returned_constant_length_is_a_found_fact.nika tests/compiler/tests/a_returned_constant_length_is_a_found_fact.stdout tests/compiler/tests/a_returned_constant_length_is_a_found_fact.bounds tests/compiler/tests/an_optional_get_past_a_jump_copies_the_number.nika tests/compiler/tests/an_optional_get_past_a_jump_copies_the_number.stdout
Commit: A returned list of constant length is a found fact at the call
Body: bounds_walk: BoundsReturns.fixed holds a length every return proves equal to the same constant (a list literal, `[v; n]` with n a literal, per return or carried from the earlier returns; differing constants drop it), re-proved without the parameter assumptions and stated unguarded at the call as `filled` is; bounding_built states `[v; n]`'s length for a local too. Lowering defect fixed on the way: `o?.get(k) ?? continue` on a map of numbers lowered to `&i64` (NK1343); check_core_stmt_a_get counts Expr::SafeMethod `get`, so the emitter copies with num::value (#456). runtime abort_lines' table[1] is now proved.
Fixes: #3008
Tests: issue probe under --bounds `3 indexes, 3 proved`; a_returned_constant_length_is_a_found_fact 6/6 indexes proved (old binary: 2 of 6); an_optional_get_past_a_jump_copies_the_number fails on $NIKAIA_OLD (NK1343, rustc &i64), passes; both --both-settings; filters returned (30), past_a_jump (17), found_fact (5) ok; lower-std fixpoint; clippy -p nikaia-std, pre-push green
Gate: green
Deviation: the lowering fix shares the commit: commit.nika refuses a lowered/ file without lowered.rs, whose single LOWERED_DIGEST names the whole set including bounds_walk.rs; bootstrapping needed one hand-patched build of lowered/bounds_walk.rs, re-written by lower-std afterwards (fixpoint holds)
Found: none
Needs: none
Changelog: Bounds: a returned list of constant length is known at the call - A function that returns a list literal or `[v; n]` with a constant `n` on every return gives its callers `result.len() == N`, so `four()[3]` is proved without a check; a local `[0; 8]` is 8 long too. `o?.get(k) ?? continue` on a map of numbers compiles.
Issue: met I1-I13; probe and Done when exact
Friction: commit.nika's LOWERED_DIGEST rule forbids splitting a lowering fix from the change that needed it into its own commit, as the defect rule asks
Reviewed: 693704904fd816c5a3d3166e80cc17830246e3418327ad61c0c7e2c77bd2714e
Pushed: local df518898839d4e980f5b8c883841de2b9c2a610f
Disk freed: none; cache 2.4G, / 12G free of 252G, no new entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-12-05: auto-accepted (Result/Deviation as written)
