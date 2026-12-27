Result: done
Tests: the 3 new tests pass in both settings (the two `for` tests fail on the unfixed compiler, the `while` one passes there); filters `a_parameter_` (81 passed), `prove_derived` (8 passed) and `a_range_end_reading` (1 passed); `--bounds` reports of all 370 `.bounds` programs compared old against new with fresh walks, only the two new `for` tests differ
Gate: green
Deviation: step 3 needed no code, only its test, because the `while` form was already proved (#1516); `WALK_VERSION` raised from 98.0 to 98.1 because pre-push asks for it when the walk's files change; `nikaia.unproved` lowered because the count fell. Correction to my closing report: six index reads of the compiler's own sources are newly proved, not seven
Found: `for k in 1 + from..<xs.len()` keeps the overflow check of the sum although `from + 1` is proved: `1 + from  checked: a parameter whose callers do not prove a bound (ADR-prover-found-facts-v1 D11): they prove `0 <= from`, and no claim on `from` that would do here is proposed for them`
Found: `for k in from - 1..<xs.len()` keeps its index check though its only caller hands 1, as `1 <= from` is not proposed: `xs[k]  checked: a parameter whose callers do not prove a bound (ADR-prover-found-facts-v1 D11): they prove `0 <= from`, and no claim on `from` that would do here is proposed for them`
Found: the warnings census is far above the real counts in files I did not touch: `crates/nikaia-compiler/src/views.nika NK1261: 6, the census says 54`
Needs: none
Changelog: An index in a `for` loop that starts at a private function's parameter, as in `for k in from..<items.len()`, is now proved without a check when every caller hands a start of at least 0.
Issue: the *To build* list had step 3 as open work, but its probe was already proved on `464c1012b5`; I did not read docs/issues.md in this run, so I name no rule number
Owner: none
Comment: #4012, six index reads of the compiler's own sources are newly proved by #5220 (`bounds_proven`, `bounds_walk`, `fmt`, `ledger`, two in `view_changes`); `nikaia.unproved` for `crates/nikaia-compiler/src` now says index 822, overflow 885, division 3 (2026-12-27, 6394480b)
Friction: a second build cycle of about 8 minutes, because I raised `WALK_VERSION` only after the first one; and a foreground warnings check that was stopped at its 10-minute limit without a result
Pushed: local 6394480bcbe991e23d8c0586f9c104dcd7f73367
Commit: A parameter a loop over an index starts at is derived at or above zero (Fixes #5220)
Files: crates/nikaia-compiler/src/bounds_derived.nika crates/nikaia-compiler/src/bounds_proven.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/bounds_derived.rs crates/nikaia-compiler/src/lowered/bounds_proven.rs crates/nikaia-compiler/src/lowered/bounds_walk.rs crates/nikaia-compiler/src/lowered/fmt.rs crates/nikaia-compiler/src/lowered/ledger.rs crates/nikaia-compiler/src/lowered/view_changes.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia-compiler/src/nikaia.unproved docs/specification/adr/adr-prover-found-facts-v1.md tests/compiler/tests/a_loop_start_one_call_hands_below_zero_keeps_its_check.bounds tests/compiler/tests/a_loop_start_one_call_hands_below_zero_keeps_its_check.nika tests/compiler/tests/a_loop_start_one_call_hands_below_zero_keeps_its_check.stdout tests/compiler/tests/a_parameter_a_loop_starts_at_is_derived_at_or_above_zero.bounds tests/compiler/tests/a_parameter_a_loop_starts_at_is_derived_at_or_above_zero.nika tests/compiler/tests/a_parameter_a_loop_starts_at_is_derived_at_or_above_zero.stdout tests/compiler/tests/a_parameter_a_while_counts_up_from_is_derived_at_or_above_zero.bounds tests/compiler/tests/a_parameter_a_while_counts_up_from_is_derived_at_or_above_zero.nika tests/compiler/tests/a_parameter_a_while_counts_up_from_is_derived_at_or_above_zero.stdout

> "A loop that starts at a parameter keeps its index check" (#5220) is fixed and committed locally with `Fixes #5220`. `nikaia check --bounds` now lists `items[k]` of the probe as proved, with `0 <= from` derived for `find`.
> 
> **What works now**
> - **`for` loops:** a parameter `p` gets the claim `0 <= p` when `p`, or `p` plus a constant not below zero, starts the range a `for` walks and an index reads the loop's binding. This also covers nested loops, loops inside a branch or `match` arm, and methods over `self`'s lists. D11 of the ADR says so.
> - **A caller that hands `-1`:** the index stays checked, and the reason names that call.
> - **`while` counters (step 3):** `let mut at = from` counted up by a `while` was already proved before this change (#1516), so I only added its test.
> - **The compiler itself:** seven index reads in five of its own files are now proved, and I lowered the `nikaia.unproved` baseline to match.
> 
> **How I checked it**
> - The three new tests pass in both settings. The two `for` tests fail on the unfixed compiler; the `while` one passes there.
> - I compared the `--bounds` reports of all 370 `.bounds` programs between the old and new compilers. Only the two new `for` tests differ.
> - Clippy and pre-push are green, including its 1,375 expectation tests.
> 
> **Beyond the issue's text**
> - I raised `WALK_VERSION` from 98.0 to 98.1, the step for a change that only proves more. Walks cached by an older compiler still count as valid, so `check --bounds` on a file checked before can show the old "checked" line. `NIKAIA_FRESH_WALKS=1` forces a fresh answer.
> - I did not check whether the examples' and packages' `nikaia.proofs` need a refresh; that is the driver's step.
> 
> **Still checked, not part of this issue**
> - `for k in from - 1..<xs.len()` with callers that hand at least 1: it would need the claim `1 <= from`, which is not proposed.
> - The sum in `1 + from..<xs.len()` keeps its overflow check, while `from + 1` is proved. The existing claims seem to read only the parameter on the left:
> 
> ```nika
> fn front(xs: ref Vec[i64], from: i64) -> i64 {
>   let mut n = 0
>   for k in 1 + from..<xs.len() {   // `1 + from` checked; `from + 1` proved
>     n = n ^ xs[k]
>   }
>   return n
> }
> ```
> 
> **Also noticed:** the warnings census is far above the real counts in several files I did not touch. For example, it allows 54 `NK1261` in `views.nika`, where there are 6. I left it alone.
Supervisor: 2026-12-27: auto-accepted (Result/Deviation as written)
