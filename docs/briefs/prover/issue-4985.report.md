Result: done
Tests: new test `an_assert_on_the_result_of_a_function_of_another_file` passes at both settings and fails on the compiler from before the change; 429 related compiler tests (both settings) and 122 Rust proving tests passed, both run before the last rebuilds (formatting and walk version only); `nikaia test --std` for `prove_kept` (3) and `package_plan` (2) passed; the probe prints `0`; callgrind of `check --asserts scripts/gate.nika` 1,465.4 M instructions, before 1,465.7 to 1,465.9 M
Gate: green
Deviation: the found returns were already there before the claims check, so they are handed over rather than walked anew, and a file without checks is walked for its methods only when some file has an open claim; the `NK1300` refusal is pinned in the one new test's `.stdout`, not in a project with its own `.stderr`, because that test runs scratch projects and prints what they say; the draft's Rust part was written in Nikaia in `bounds_run.nika`, where that code now lives, with Rust glue left in `check/host.rs` and `prove.rs` (for #557 / #125); `WALK_VERSION` raised to 97.1 because the gate's `walk-version` asks for it
Found: none
Needs: none
Changelog: An `assert` on the result of a function or method in another file of the package is now proved from what that function is found to return.
Issue: the draft diff's Rust part was out of date, as that code had moved to `bounds_run.nika`, and the order did not say that `WALK_VERSION` must be raised; I did not look up which I-number of docs/issues.md this falls under
Owner: none
Comment: none
Friction: `WALK_VERSION` came up only at the pre-push gate, which cost a second round of lowering, build and full gate
Pushed: local f37d88ad6341a5d043490a56f0dcf79992ac803a
Commit: An `assert` is proved by what a function of another file is found to return
Files: crates/nikaia-compiler/src/bounds_proven.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/bounds_proven.rs crates/nikaia-compiler/src/lowered/package_plan.rs crates/nikaia-compiler/src/lowered/prove_kept.rs crates/nikaia-compiler/src/lowered/prove_run.rs crates/nikaia-compiler/src/lowered/prover_walk.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia-compiler/src/nikaia.unproved crates/nikaia-compiler/src/package_plan.nika crates/nikaia-compiler/src/prove_kept.nika crates/nikaia-compiler/src/prove_run.nika crates/nikaia-compiler/src/prover_walk.nika crates/nikaia/src/bounds_run.nika crates/nikaia/src/check/host.rs crates/nikaia/src/lowered.rs crates/nikaia/src/lowered/bounds_run.rs crates/nikaia/src/lowered/panics.rs crates/nikaia/src/panics.nika crates/nikaia/src/prove.rs tests/compiler/tests/an_assert_on_the_result_of_a_function_of_another_file.nika tests/compiler/tests/an_assert_on_the_result_of_a_function_of_another_file.stdout
Fixes: #4985

> "An `assert` on the result of a function in another file of the package is not proved" (#4985) is finished. It is one local commit, `f37d88ad`, with `Fixes #4985`, and it is not pushed.
> 
> **What works now**
> - An `assert` on the result of another file's function is proved from what the bounds walk finds that function to return. The issue's probe was refused with `NK1300` before; it now checks and prints `0`.
> - The same holds for a method of a type in another file, including when the call sits inside a larger expression, and for a file with `test` blocks under `nikaia test`.
> - A relation that does not hold is still refused with `NK1300`. So is a method that climbs when another type has a method of the same name.
> 
> **How I checked it**
> - **New test:** `an_assert_on_the_result_of_a_function_of_another_file` passes at both settings and fails on the compiler from before the change.
> - **Other tests:** the pre-push gate is green, including 1372 expectation tests and the `bounds_` and `prover_` tests. The 122 Rust tests for proving and the 429 related compiler tests also passed. I ran those two sets before the final rebuilds, which changed only formatting and the walk version.
> - **Cost without an open claim:** `check --asserts scripts/gate.nika` counts 1,465.4 million instructions, against 1,465.7 to 1,465.9 million before. Two runs of the old compiler differ by about as much.
> 
> **Built otherwise than the issue says**
> - The other files' found returns were already there before the claims are checked, so in most cases nothing is walked again. A file without any check of its own is walked for its methods' returns only when some file in the package has an open claim that may need them.
> - The refusal of item 3 is pinned in the new test's `.stdout`, which shows the `NK1300` line, not in a separate project with a `.stderr`.
> - The draft's Rust part no longer fitted, because that code has since moved to `bounds_run.nika`. I wrote that part in Nikaia there.
> 
> **For the supervisor**
> - I raised the prover's `WALK_VERSION` from 97.0 to 97.1, because the pre-push gate asks for it. The change only proves more, so kept walks still hold.
> - **Rust added, for #557 and #125:** glue only. `check/host.rs` calls the new Nikaia function, and `prove.rs` passes on whether a claim stayed open.
