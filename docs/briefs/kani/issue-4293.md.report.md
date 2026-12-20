Result: done
Files: crates/unsafe/task-block/src/lib.rs crates/unsafe/task-block/src/classes.rs crates/nikaia-std/src/block.rs crates/nikaia-compiler/src/emit_function.nika crates/nikaia-compiler/src/lowered/emit_function.rs crates/nikaia-compiler/src/lowered.rs tools/kani.nika tests/compiler/tests/kani_driver_names_a_refusal.stdout tests/compiler/tests/kani_mode_leaves_out_what_its_callers_prove_and_builds_a_block_vec.stdout tests/compiler/tests/kani_mode_writes_the_frame.stdout tests/compiler/tests/a_contract_that_frees_a_block_vec_is_verified_by_kani.nika tests/compiler/tests/a_contract_that_frees_a_block_vec_is_verified_by_kani.stdout
Commit: Kani: a contract harness starts task-block's thread-locals at a thread's start values (ADR-proof-kani-v1 D4 amendment 2, ADR-platform-layer-v1)
Body: task-block gains cfg(kani) kani_thread_start (an assignment, no kani::assume, platform primitive per ADR-platform-layer-v1): CURRENT null, QUICK of null, SPARE empty, TALLY 0, classes HEAP null; nikaia_std::block re-exports it under cfg(kani); emit_kani_harness calls it first in every proof_for_contract harness; tools/kani.nika prints "contracts checked from: runtime state: thread start (ADR-proof-kani-v1 D4)"; new test a_contract_that_frees_a_block_vec_is_verified_by_kani; three Kani expectations blessed with the new line.
Fixes: #4293
Tests: scratch kani-crate at e65a47c77 with the entry, 2026-12-20: #4209 probe with any_vec (proof_for_contract) SUCCESSFUL 0 of 3119 failed, g2 SUCCESSFUL 0 of 2984 failed; kani_mode_off_writes_the_same_rust --both-settings ok; new test --both-settings ok and tools/kani.nika on it "proved: 1 harness"; a_contract_harness_is_verified_by_kani 3 harnesses, a_dropped_block_vec_is_verified_by_kani 1 harness; kani_mode_writes_the_frame, kani_mode_leaves_out_..., kani_driver_names_a_refusal ok after bless; lower-std fixpoint clean; task-block cargo test (both feature sets) 30 passed, clippy clean; pre-push expectations red on let_moved_read_again and a_moving_field_taken_out_of_a_parameter_still_keeps_it, which the HEAD binary target/bins/e65a47c77185 does not refuse either (red before this change, not touched); the new test's fails-before run not made (without the entry its harness does not end, #4209).
Gate: green
Deviation: step 3: the 4 __rust_dealloc failures with any_vec do not reproduce at HEAD e65a47c77 even with only CURRENT+QUICK reset (0 of 3019 failed) or with 59fb2ee4c's refilter change reverted (0 of 3040), so no fix was made for them; amendment 3 (e65a47c77, one object per allocation) likely removed them, untraced.
Found: none
Needs: none
Changelog: Kani contract harnesses start the runtime at a thread's start: a function with a contract whose body frees a block Vec is now verified under proof_for_contract (ADR-proof-kani-v1 D4 amendment 2); kani.nika names the limit "runtime state: thread start".
Issue: wrong I7: step 3's __rust_dealloc failures were not reproduced at HEAD (amendment 3 suspected to have removed them, unchecked); step 4's test needed a body without push, since a function that pushes onto a local list gets no contract in Kani mode.
Owner: none
Comment: none
Friction: cargo-miri not installed on the nightly toolchain, so task-block's Miri run was skipped; pre-push expectations red on two move-refusal tests already red at HEAD.
Disk freed: scratch Kani target deleted; target/nikaia-project-tests 1.7G, / 28G free of 252G, no new cache entry over 100 MB
Reviewed: f1655b6cc3f40241fa099868d4afc5cd9028c55247ff867afbf6bdcebd1bd88f
Pushed: local 6d0efe895b0cafabe5758739fa9233bf2dd5bc9f
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhejHSW9Jcz2yNowjhH
Supervisor: 2026-12-20: auto-accepted (Result/Deviation as written)
