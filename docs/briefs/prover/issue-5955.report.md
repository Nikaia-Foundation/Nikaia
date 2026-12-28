Result: done
Tests: new test `a_number_added_before_a_parameter_is_bounded_as_one_after_it` failed on the unfixed compiler (1 of 3 indexes, 3 of 6 operations proved) and passes now (3 of 3, 6 of 6); 181 programs of `tests/compiler` (all whose `.bounds` lists a derived claim, plus the new one) passed with `--both-settings` and `NIKAIA_FRESH_WALKS=1`; clippy finished without an error
Gate: green
Deviation: fixed the same gap also in an index (`items[1 + at]`) and at a counter's start (`let mut at = 2 + from`), since the cause is the same; re-recorded the `.bounds` of the #5220 test, which had pinned this defect (`1 + from` went from checked to proved); added a paragraph to D11 of ADR-prover-found-facts-v1; `scripts/unproved.nika -- --check` was not run, as the change adds no index, slice or division
Found: `target/fast/nikaia check --bounds F.nika | head -1` panics when the reader closes the pipe: `thread 'main' (5952) panicked at /rustc/4fe83d837d4fb63f0c49e9bf5c74ea07cb8ced25/library/std/src/io/stdio.rs:1162:9: failed printing to stdout: Broken pipe (os error 32)`
Needs: none
Changelog: A sum with the number written first, such as `1 + from`, is now proved free of overflow and inside its list wherever `from + 1` is, so its run time check is removed.
Issue: broke I7, the Found names no cause by file and function (it was `derived_widened`, `derived_step` and the counter's start in `derived_claims`, all in `bounds_derived.nika`, which read only `p + k`)
Owner: none
Comment: #5220, its test `a_parameter_a_loop_starts_at_is_derived_at_or_above_zero.bounds` now records `1 + from` as proved
Friction: `scripts/warnings.nika` on one compiler `.nika` ran a whole `lower-std --findings` for several minutes, and I chained the known defect's commit dry run behind it
Pushed: local 887319a4e8b163f1b109f3d0abcfdbedcf0bde79
Commit: A number added before a parameter is bounded as one added after it (Fixes #5955)
Files: tests/compiler/tests/known/a_number_added_before_a_parameter_is_bounded_as_one_after_it.bounds tests/compiler/tests/known/a_number_added_before_a_parameter_is_bounded_as_one_after_it.nika tests/compiler/tests/known/a_number_added_before_a_parameter_is_bounded_as_one_after_it.stdout crates/nikaia-compiler/src/bounds_derived.nika crates/nikaia-compiler/src/bounds_proven.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/bounds_derived.rs crates/nikaia-compiler/src/lowered/bounds_proven.rs docs/specification/adr/adr-prover-found-facts-v1.md tests/compiler/tests/a_number_added_before_a_parameter_is_bounded_as_one_after_it.bounds tests/compiler/tests/a_number_added_before_a_parameter_is_bounded_as_one_after_it.nika tests/compiler/tests/a_number_added_before_a_parameter_is_bounded_as_one_after_it.stdout tests/compiler/tests/a_parameter_a_loop_starts_at_is_derived_at_or_above_zero.bounds

> A number written before a parameter is now bounded like one written after it, so `for k in 1 + from..<xs.len()` loses the overflow check on its sum. #5955 is finished, in two local commits: the known defect, then the fix with `Fixes #5955`.
> 
> **Cause.** The compiler asks callers for an upper bound on a parameter when it sees `p + k`, but it never recognised `k + p`. The same gap showed up in two other places, and I fixed all three in `bounds_derived.nika`:
> - **Loop start:** `1 + from` kept its overflow check. This is the case in the issue.
> - **Index:** `items[1 + at]` kept its bounds check.
> - **Counter start:** after `let mut at = 2 + from`, both the sum and `items[at]` in the loop stayed checked.
> 
> The change adds a short paragraph to D11 of ADR-prover-found-facts-v1 and raises `WALK_VERSION` to 98.2, since the prover only proves more.
> 
> **Checks**
> - The new test, `a_number_added_before_a_parameter_is_bounded_as_one_after_it`, failed on the unfixed compiler. `nikaia test --known` then moved it into `tests/`. It now reports 3 of 3 indexes and 6 of 6 operations proved.
> - The #5220 test had recorded this defect in its `.bounds` file, so I re-recorded it. The `1 + from` line went from checked to proved, and nothing got weaker.
> - All 181 tests selected (every one whose `.bounds` file lists a derived claim, plus the new one) pass at both settings.
> - Clippy and pre-push are green, including its 1380 expectation tests.
> 
> **Stale local results.** Raising only the second half of the version lets the compiler reuse proofs cached earlier, as ADR-prover-loops-v1 D19 intends. A file already checked on the same machine can therefore still show the old report. The new test failed once for that reason right after the build, and passed when run again. `NIKAIA_FRESH_WALKS=1` avoids it, and CI doesn't read the cached proofs.
> 
> **Also noticed, not fixed.** `target/fast/nikaia check --bounds F.nika | head -1` crashes with a Rust panic, `failed printing to stdout: Broken pipe`, when the reader closes the pipe early.
Supervisor: 2026-12-27: auto-accepted (Result/Deviation as written)
