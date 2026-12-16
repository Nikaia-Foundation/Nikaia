Result: done
Gate: green
Tests: tests/compiler/tests/a_summed_untyped_integer_list_stays_i64.nika moved from tests/known (prints `3 6`), --both-settings ok; on the HEAD binary (4fea020c6) it failed with NK1343 (rustc: mismatched types, `List<i64>` vs `List<i32>`) via `nikaia test --known`; --filter sum 47 ok, collect 27 ok, integer 17 ok, number 84 ok, with 233 ok, tuple 107 ok, view 415 ok, lambda 93 ok, kept 157 ok, step 58 ok, chain 38 ok, lines 37 ok, match 97 ok, pattern 23 ok; test --std --filter grammar_ 21 ok; lower-std fixpoint holds; cargo fmt, clippy -D warnings, pre-push (expectations 916) green
Deviation: the issue's To build 1 ("a sum does not narrow an open integer below i64") contradicts ADR-285 D21 (where nothing asks, a literal is `i32`, else `i64`), so the fix is the use that asks: `let v: Vec[i64] = xs.iter().collect()` now asks the list's elements for `i64` (ADR-285 D24), as `xs.clone()` already did; an unannotated `[1, 2, 3]` that only a `sum` reads stays `i32`
Found: none
Needs: none
Changelog: A list collected from another list's own items (`xs.iter().collect()`) into an annotated `Vec[i64]` asks that list's literals for `i64`, so a `sum` beside it no longer makes them `i32` and the program compiles
Issue: wrong I7: the `summed` fact only records the type the open number got; the cause is that `xs.iter().collect()` into `Vec[i64]` was no use asking the elements, so D21's `i32` fallback held once the `sum` made the type be written
Friction: `nikaia test --known` (README of tests/known) moved four other passing known tests into tests/ in the shared checkout (#2929, #2932, #2895, #2992); moved back by hand
Comment: #2929 its known test a_failing_map_over_lines_is_caught_by_the_collect passes on develop 4fea020c6 (`nikaia test --known`)
Comment: #2932 its known test lines_chains_pushed_from_two_sites_share_one_list passes on develop 4fea020c6 (`nikaia test --known`)
Comment: #2895 its known test a_sum_after_a_map_over_lines_adds_the_lengths passes on develop 4fea020c6 (`nikaia test --known`)
Comment: #2992 its known test a_pausing_chain_is_ended_by_fold passes on develop 4fea020c6 (`nikaia test --known`)
Body: number_list_name (check_numbers4.nika) reads `xs.iter().collect()` as the list `xs`, so elements_asked adds the annotated list's element type as an ask of `xs`'s open elements. No new Rust: the .rs changes are lower-std output; lowered.rs carries the digest of this commit's lowered set.
Files: crates/nikaia-compiler/src/check_numbers4.nika crates/nikaia-compiler/src/lowered/check_numbers4.rs crates/nikaia-compiler/src/lowered.rs tests/compiler/tests/a_summed_untyped_integer_list_stays_i64.nika tests/compiler/tests/a_summed_untyped_integer_list_stays_i64.stdout tests/compiler/tests/known/a_summed_untyped_integer_list_stays_i64.nika tests/compiler/tests/known/a_summed_untyped_integer_list_stays_i64.stdout
Commit: A list collected from a list's own items into a Vec[i64] asks its literals for i64
Fixes: #2943
Reviewed: 9733b46b51f0c1e4af76a4db58cb516273f92f50efd84f14b9f1f895029063e3
Pushed: local 7fae3d31cc2b3f05a1b97a5e5baf16e97f62465e
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR9ZyDyjzGL7zNznCUz
