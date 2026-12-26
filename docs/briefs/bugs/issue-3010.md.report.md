Result: done
Files: crates/nikaia-std/src/compiler/prover_walk.nika crates/nikaia-std/src/compiler/lowered/prover_walk.rs crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/nikaia.proofs crates/nikaia-std/src/runtime/nikaia.proofs crates/nikaia-std/std.contracts tests/compiler/tests/a_std_precondition_over_a_mut_list_length_is_proved_by_a_guard.nika tests/compiler/tests/a_std_precondition_over_a_mut_list_length_is_proved_by_a_guard.stdout tests/compiler/tests/a_std_precondition_over_a_list_length_needs_a_guard.nika tests/compiler/tests/a_std_precondition_over_a_list_length_needs_a_guard.stderr tests/compiler/tests/mut_list_length_push_refused.stderr tests/compiler/tests/mut_list_length_push_across_call_refused.stderr
Commit: Prover: follow a mut list parameter's length that the body may change, so a guard proves a std requires over it
Body: Before this, a mut list parameter handed to a std mut parameter lost its length name for the whole body. Now its length is followed the way a let mut list's is (ADR-prover-walk-v1 D1): unknown at entry, known after a guard, forgotten at a call that may change it. A copy (let mut s = h.clone()) is now as long as what it copies (#2890). hash::sha256_block_hardware gets its requires back. mut_list_length_push_refused and mut_list_length_push_across_call_refused refuse at the same sites as before, and their reason now reads "nothing before it shows it".
Fixes: #3010
Tests: tests/compiler --both-settings filter length 43/43, a_std_precondition 2/2; filter precondition 38/38. The guarded test was refused with "an argument is not a whole number the prover reads" on HEAD's prover with the requires added, and the unguarded test draws NK1300. lower-std fixpoint stable. No Rust test.
Gate: green
Deviation: hash::sha256_block_hardware keeps panics = true, not the issue's false: crates/nikaia-std/src/hash.rs:256 still panics in a build without the SHA extensions.
Found: none
Needs: none
Changelog: Prover - a guard proves a std precondition over a mut list argument's length: a mut list parameter's length is now followed through the body like a let mut list's, and hash::sha256_block_hardware declares its requires again.
Issue: wrong I7: the requires over NAME.len() was already read. The cause was a mut list parameter handed to a std mut parameter, which lost its length name for the whole body (prover_walk.nika parameter loop, kept/readers).
Owner: none
Comment: none
Friction: nikaia test --bless did not write the .stderr of a new refusal test; it was written from nikaia check output. Adding a requires that std itself calls needs a bootstrap build (requires out, build, lower-std, requires back), since lower-std refuses std's own call before the fixed prover is lowered.
Disk freed: none; target/nikaia-project-tests 2.4G, / 9.6G free, no new cache entry over 100 MB
Reviewed: 9ceec70ffc349499f479f72059d7f7c3e1fde8558fb3baf8fabed4747383a710
Pushed: local dde7b60fc64aae74c51ad645334b6080d36c311d
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-12-05: auto-accepted (Result/Deviation as written)
