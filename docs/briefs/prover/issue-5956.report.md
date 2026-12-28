Result: done
Tests: the new test `a_parameter_a_number_is_taken_from_for_a_position_is_bounded_below` fails on the old compiler and passes on the new one; 159 related `tests/compiler` programs passed under `--both-settings` with `NIKAIA_FRESH_WALKS=1`; `check --bounds` compared old against new over the 371 programs with a `.bounds` changed only `a_cut_is_as_long_as_its_ends_are_apart`, re-recorded; `unproved.nika --check` current; clippy finished without an error
Gate: green
Deviation: the claim `k <= p` is proposed also for an index `xs[p - k]`, a cut's start, a counter's start and unsigned parameters, not only for the loop start the issue names, because the same claim was missing there; the known defect was committed after the fix was built but before the fix's commit, with its `.bounds` taken from the new compiler's output and read over
Found: a loop that starts at a `let` of a parameter gets no claim: `let start = from` then `for k in start..<xs.len() { seen = seen ^ xs[k] }`, only caller hands 1, gives `xs[k]  checked: a parameter no precondition bounds, of a function whose body reads no parameter in a shape a claim is proposed for (ADR-prover-found-facts-v1 D11): an `assert` at the top of the function makes it one (ADR-269 D5)`
Needs: none
Changelog: An index at a position such as `from - 1`, or in a loop that starts there, loses its run-time check where every caller in the package proves `from` is large enough.
Issue: broke I5, the Found had only the loop line and the report's reason, no whole program to run as a probe
Owner: none
Comment: none
Friction: programs already checked by the old compiler kept their old reports from the walk cache after the `98.y` raise, so the first old-against-new comparison showed no difference and had to be run again, and the known defect failed once on the fixed compiler
Pushed: local d6a97c0faf9004bebf31e6205e2686c4e6e91864
Commit: A position a number is taken from a parameter for is bounded below by its callers (Fixes #5956)
Files: tests/compiler/tests/known/a_parameter_a_number_is_taken_from_for_a_position_is_bounded_below.bounds tests/compiler/tests/known/a_parameter_a_number_is_taken_from_for_a_position_is_bounded_below.nika tests/compiler/tests/known/a_parameter_a_number_is_taken_from_for_a_position_is_bounded_below.stdout crates/nikaia-compiler/src/bounds_derived.nika crates/nikaia-compiler/src/bounds_proven.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/bounds_derived.rs crates/nikaia-compiler/src/lowered/bounds_proven.rs crates/nikaia-compiler/src/nikaia.proofs docs/specification/adr/adr-prover-found-facts-v1.md tests/compiler/tests/a_cut_is_as_long_as_its_ends_are_apart.bounds tests/compiler/tests/a_parameter_a_number_is_taken_from_for_a_position_is_bounded_below.bounds tests/compiler/tests/a_parameter_a_number_is_taken_from_for_a_position_is_bounded_below.nika tests/compiler/tests/a_parameter_a_number_is_taken_from_for_a_position_is_bounded_below.stdout tests/compiler/tests/a_position_one_call_starts_below_zero_keeps_its_check.bounds tests/compiler/tests/a_position_one_call_starts_below_zero_keeps_its_check.nika tests/compiler/tests/a_position_one_call_starts_below_zero_keeps_its_check.stdout

> The check on `xs[k]` is now removed. For `for k in from - 1..<xs.len()` whose only caller hands `1`, `check --bounds` reports `xs[k] proved`, with `derived past: 0 <= from, 1 <= from`. The work is finished in two local commits: the known defect, then `d6a97c0f` with `Fixes #5956`.
> 
> **What works now**
> - The compiler proposed only `0 <= from`. It now also proposes `k <= p` wherever a position is written `p - k`.
> - The issue names only the loop start. An index (`xs[at - 2]`), a cut's start (`xs[from - 1..<n]`) and a counter's start (`let mut at = from - 1`) had the same gap, so I covered them too. Unsigned parameters are covered as well.
> - At most four such claims are asked per function.
> - The fix is in `bounds_derived.nika`, with a paragraph in ADR-prover-found-facts-v1 D11. `WALK_VERSION` is now 98.3, because the walk only proves more.
> 
> **How I checked it**
> - **The new test:** it covers all these shapes. It fails on the old compiler, passes on the new one, and `nikaia test --known` moved it into `tests/`.
> - **The opposite case:** a second test has one caller handing `0`. The check stays, and the reason now names that call: `1 <= from` is not proved by the call on line 17.
> - **Existing bounds reports:** of the 371 programs with a pinned report, only `a_cut_is_as_long_as_its_ends_are_apart` changed, and I re-recorded it. It gains the new claims; its `v[n - 1]` really lies past the end and stays checked.
> - **Wider runs:** 159 related tests pass under both settings with fresh walks. Pre-push, clippy and the count of unproved sites are green.
> 
> **What to know when testing**
> A walk cached by the old compiler is reused after a `98.y` raise, by design. A program checked before the change can therefore still show the old report, and the known defect failed once for that reason. `NIKAIA_FRESH_WALKS=1` avoids it.
> 
> **Also seen, not fixed**
> A loop that starts at a `let` of the parameter gets no claim at all, with or without a number taken away:
> 
> ```nika
> fn named(xs: ref Vec[i64], from: i64) -> i64 {
>   let mut seen = 0
>   let start = from
>   for k in start..<xs.len() {
>     seen = seen ^ xs[k]   // checked, though the only caller hands 1
>   }
>   return seen
> }
> ```
> 
> The claim for a loop's start reads only the parameter's own name in the range, not a `let` of it.
Supervisor: 2026-12-27: auto-accepted (Result/Deviation as written)
