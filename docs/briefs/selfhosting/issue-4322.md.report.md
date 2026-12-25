Result: done
Files: crates/nikaia-compiler/src/check_arm_leaves.nika crates/nikaia-compiler/src/check_core_stmt.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_arm_leaves.rs crates/nikaia-compiler/src/lowered/check_core_stmt.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/known/a_let_of_a_choice_between_places_lends_them.nika tests/compiler/tests/known/a_let_of_a_choice_between_places_lends_them.stdout tests/compiler/tests/a_let_of_a_choice_between_places_lends_them.nika tests/compiler/tests/a_let_of_a_choice_between_places_lends_them.stdout
Commit: A let over a choice of places, one read through something lent, lends each arm instead of moving out of a shared reference
Fixes: #4322
Reviewed: 628656034e3fae036e56e6bd5f5a3c449e781de7e15f82629dba11055742a217
Pushed: local fee9d78c070f660c729ba320b76fa456aecc9919
Body: lent_choice_of_places (check_arm_leaves.nika), called from the let check in check_core_stmt.nika: a let over an if/match whose arms are all places, with at least one read through a ref parameter or a lent let (and no arm that ends in null, reads a name the arm binds, or is text), lends each arm (lent_reads, so it lowers as &all[i].names / &empty.names), binds the name as a view, and hands nothing over. Cause traced: the checker only marked lent_lets for a single place (check_core_stmt_a_place), so the choice went the hands_over path and the emitter moved it. Expected per ADR-views-v5 D5 (a let over a place is a view of it); the probe now prints its result, and returning such a name now gives NK1104 (it was NK1343). Known-defect test committed first, then moved into tests/ by nikaia test --known
Tests: issue probe and its whole-element variant print 1 (both NK1343 on $NIKAIA_OLD); new test a_let_of_a_choice_between_places_lends_them fails on $NIKAIA_OLD (NK1343) and passes --both-settings; tests/compiler --filter choice/arm/view/lent/place all pass; it text_tiers:: 56 passed; clippy -p nikaia-compiler clean; lower-std fixpoint holds (second build a no-op); pre-push expectations red on a_moving_field_taken_out_of_a_parameter_still_keeps_it and let_moved_read_again, which also fail on $NIKAIA_OLD (red on develop, not this change)
Gate: green
Deviation: none
Found: lowering: a let of an if whose one arm reads a place through a ref parameter and whose other arm is a value the arm makes itself still moves out of a shared reference: `struct Facts { names: Vec[String] }` / `fn n(all: ref Vec[Facts], i: i64) -> i64 { let chosen = if i < all.len() { all[i].names } else { let e = Facts { names: [] }; e.names }; return chosen.len() }` gives NK1343 "cannot move out of a shared reference" at HEAD fee9d78c; the checker accepts it, so it must lower (each arm put into one value, as lent_arm_leaves / Arm does for arguments, #894) or be refused; suspected: lent_choice_of_places in check_arm_leaves.nika declines it (arm-local root) and nothing like lent_arms_view_and_new covers a let; no decision yet on Arm versus a refusal
Needs: none
Changelog: A `let` over an `if` or a `match` whose arms are places, one of them read through a `ref`, is now a view of the place it picks (ADR-views-v5 D5) instead of an internal compiler error (NK1343)
Issue: complete
Comment: #4183 the fix for #4322 is committed (fee9d78c, local): `let chosen = if c { all[i].names } else { empty.names }` over a ref list now lowers to a view, so contracts/throws.rs' map_or(&empty, ...) shape can be written
Friction: pre-push's expectations step is red on two tests that also fail on HEAD's before binary (a_moving_field_taken_out_of_a_parameter_still_keeps_it, let_moved_read_again), so the step cannot tell a change's own red apart without a second run
Disk freed: none; target/nikaia-project-tests 2.3G, / 27G free, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgjRw4muv7VDzhwED8
