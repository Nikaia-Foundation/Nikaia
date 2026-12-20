Result: done
Files: crates/nikaia-compiler/src/bounds_proven.nika crates/nikaia-compiler/src/bounds_walk.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/bounds_proven.rs crates/nikaia-compiler/src/lowered/bounds_walk.rs crates/nikaia-compiler/src/nikaia.proofs
Commit: bounds_fields stops at the first collecting round that finds what it assumed
Body: A fields round depends on field_bounds alone, so a collecting round whose result equals its input is a fixpoint; bounds_fields now returns there (empty case after round 1, settled case after round 2). A shrinking round that finds its input already returned (Range::holds(x, x) keeps every entry), so it is unchanged. The whole-file pre-walk trace (proofs_trace_of) is the SHA-256 of every kept question key in order, repeats included, so the skipped rounds' repeated questions drop out of it: nikaia.proofs of nikaia-compiler gets new trace lines and the new code's proofs. WALK_VERSION 9.4 -> 9.5 (y: nothing proves less, a kept walk still holds; only the major enters the walk key). Lowered output: only bounds_fields' own text, the version constant and LOWERED_DIGEST changed. Count (temporary eprintln trace, removed before the commit, cold lower-std, fresh NIKAIA_LOWER_CACHE_SALT, 2026-12-20, tree on 25293a4ab): 346 fields_round body walks, 206 skipped in 32 bounds_fields calls, so 552 without the skip (-37 %; the issue's 360/137 was counted at 201dd4990, with a book whose traces were adopted); the earlier salted run on a freshly changed book gave 389 walked, 268 skipped. Rust touched: lowered output only.
Fixes: #4346
Tests: 188 bounds/proven tests (grep of the issue) 188 passed, 3 failed: a_book_that_lost_a_long_certificate_searches_its_walks_again, a_cached_lowering_is_lowered_again_once_the_book_proves_its_check, a_rejected_loop_guess_leaves_no_entry, each failing the same way on $NIKAIA_OLD (NK1383 warning in stdout, red on develop); pre-push expectations 974 passed, 2 failed (a_moving_field_taken_out_of_a_parameter_still_keeps_it, let_moved_read_again), both red on $NIKAIA_OLD too; walk-version and area-tests green; lower-std fixpoint clean.
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: The fields' bounds stop walking once a round finds what it assumed: bounds_fields returns at the first collecting round that is a fixpoint, about a third fewer field-round body walks in a cold lower-std.
Issue: wrong I5: the issue expected the lowered files to stay byte-identical, but the book's whole-file trace hashes every question in order, so nikaia.proofs traces and LOWERED_DIGEST change (no other lowered text changes); the 360-walk figure depends on the book's adoption state, so the run counts walked and skipped in the same run
Friction: the first run was interrupted mid-cold-lower-std and its walk count lost
Reviewed: 1a73ae3d39b9b33d805580dbf0b0b9186c8b4453c08ef335b98ccf25c987f5e9
Pushed: local 005f255e7af5366e88fa4a4cc77568b24bc42001
Disk freed: none; target/nikaia-project-tests 1.6G, / 25G free, no new entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDuAnAW4t6UTRVxPHB4
