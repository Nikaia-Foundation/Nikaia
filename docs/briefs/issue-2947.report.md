Result: done
Pushed: local cdc6c01d38fbde128c3bf6192cfff7f413263c64
Gate: green
Tests: tests/compiler --both-settings: a_sum_over_a_chain_of_untyped 1, a_lambda_over_zips 1, zip 4, lines 40, tuple 107, lambda 94, range 21, sum 49, chain 41, number 85 passed; nikaia test --std --filter grammar_ 21 passed; the new test on the unfixed binary (efde4f903) failed with NK1343 (rustc: type annotations needed) at the probe's line; lower-std fixpoint holds; cargo fmt, clippy -D warnings, pre-push green
Deviation: the probe prints 190, not the issue's 200: sum over i in 0..<10 of 2i is 90, plus 10r for r in 0..<2 makes 90 + 100 = 190; the test expects 190
Found: none
Needs: none
Changelog: A sum of a chain over a range of unannotated numbers gets their type: a range between open numbers is a walk of that number, so `(0..<n).map(fn(i) { i * 2 + r }).sum()` hands it to the lambda and the sum, which is written `i32` where nothing asks and `i64` where a literal needs it (ADR-285 D1, D21, D34).
Issue: wrong I5: the expected output 200 is wrong, the program's sum is 190 (90 for r = 0, 100 for r = 1); wrong I7: `facts.summed` was not the cause, the sum's receiver was never an open-number walk because `open_literal_receiver` (check_numbers4.nika) took no range, so `open_sums` got no entry; the sum is i32 by ADR-285 D21, not i64 as the issue says
Friction: commit.nika printed "could not update the shared index" for #2942's commit with no index.lock present, leaving the listed files staged at their old state; its suggested `git restore --staged` line fails as a whole because it names the deleted known/ paths
Files: crates/nikaia-compiler/src/check_numbers4.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_numbers4.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/known/a_sum_over_a_chain_of_untyped_range_numbers_is_i64.nika tests/compiler/tests/known/a_sum_over_a_chain_of_untyped_range_numbers_is_i64.stdout tests/compiler/tests/a_sum_over_a_chain_of_untyped_range_numbers_is_typed.nika tests/compiler/tests/a_sum_over_a_chain_of_untyped_range_numbers_is_typed.stdout
Commit: A sum of a chain over a range of unannotated numbers gets their type
Fixes: #2947
Reviewed: cf24a55729ae20609b2ff4d6eb3e1bd0631cf83d2194eab8cbd7e0b681a681f9
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR9ZyDyjzGL7zNznCUz
