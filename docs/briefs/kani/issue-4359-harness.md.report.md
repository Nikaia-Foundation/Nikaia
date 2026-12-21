Result: done
Files: crates/nikaia-compiler/src/emit_function.nika crates/nikaia-compiler/src/lowered/emit_function.rs crates/nikaia-compiler/src/lowered.rs tests/compiler/tests/a_map_lookup_is_verified_by_kani.nika tests/compiler/tests/a_map_lookup_is_verified_by_kani.stdout tests/compiler/tests/a_contract_harness_is_verified_by_kani.nika tests/compiler/tests/a_contract_that_frees_a_block_vec_is_verified_by_kani.nika tests/compiler/tests/kani_mode_leaves_out_what_its_callers_prove_and_builds_a_block_vec.nika tests/compiler/tests/kani_mode_leaves_out_what_its_callers_prove_and_builds_a_block_vec.stdout tests/compiler/tests/kani_mode_writes_requires_and_ensures.nika tests/compiler/tests/kani_mode_writes_requires_and_ensures.stdout crates/nikaia-compiler/src/nikaia.proofs
Commit: Kani mode: a contracted function with no frame gets a plain harness that assumes its requires and asserts its ensures (ADR-proof-kani-v1 D6 amendment 1)
Body: `kani_contract` now also returns, for a contract with no `kani::modifies`, its `requires` (none under NIKAIA_KANI_WEAKEN) and `ensures`; `emit_kani_harness` writes `#[kani::proof]` for it, binds each parameter to its argument (a whole number by copy, a list by reference) in a block of `kani::assume(...)`, calls the function as `let result = &f(..)` and `assert!`s each `ensures` in a second block; no `kani_thread_start()`, no `mem::forget`. Such a function is no longer put into `kani_contracted`, so no harness takes it by `kani::stub_verified`. A function with a frame keeps `proof_for_contract`. The `#[cfg_attr(kani, kani::requires/ensures)]` attributes on the function stay. `a_contract_that_frees_a_block_vec_is_verified_by_kani`'s `counted` is now a plain harness; the thread-start path stays covered by `pairs` (with a frame) in `kani_mode_leaves_out_what_its_callers_prove_and_builds_a_block_vec`. An `ensures` naming a list parameter passed by value would not compile in the new harness (the list moved into the call); no test has one. The 8 GB cap of To build item 1 was already done (dba20ea76); items 2-3 were settled by the supervisor's measurements and D6 amendment 1.
Fixes: #4359
Tests: new `a_map_lookup_is_verified_by_kani` (the issue's probe): `nikaia run tools/kani.nika -- a_map_lookup_is_verified_by_kani` gives `proved: 1 harness` under the 7812500 KiB cap (1m19s for it with two other programs, 2026-12-20); on $NIKAIA_OLD (4ad4a2298) the same run is `refused: __nikaia_kani_stored: no failed check named` after 7m25s under the cap. Kani runs also proved a_contract_harness_is_verified_by_kani (3), a_contract_that_frees_a_block_vec_is_verified_by_kani (1), kani_mode_writes_the_frame (1), a_map_read_unwinds_to_the_run_bound (1). `nikaia test --project tests/compiler` with 19 kani filters: 19 passed. `.stdout` re-recorded: kani_mode_writes_requires_and_ensures (harnesses are now `kani::proof` with `kani::assume`/`assert!` lines, no `stub_verified`; the test prints those lines now) and kani_mode_leaves_out_what_its_callers_prove_and_builds_a_block_vec (`inc` has no frame: plain harness, left out of the stubs). pre-push green (expectations 974 tests), cargo fmt and clippy clean.
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Kani mode: a contracted function that writes nothing through its parameters is checked by a plain `kani::proof` harness that assumes its `requires` and asserts its `ensures`, so a function building a map is proved in about a minute instead of running CBMC out of memory; it is no longer taken by `kani::stub_verified` at its callers (ADR-proof-kani-v1 D6 amendment 1).
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none (target/nikaia-project-tests 1.9G, disk 25G free of 252G, no new cache entry over 100 MB)
Reviewed: 91bf421d974ff4e33cd040c6523c30b75be1e0b872e86d02a21ff176f5a081ab
Pushed: local 59a88986526480ccc1b73930de327029b6746f49
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhejHSW9Jcz2yNowjhH
