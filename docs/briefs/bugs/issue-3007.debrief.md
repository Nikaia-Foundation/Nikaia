1. **What cost the most:** waiting on builds. There were three build and lower-std cycles at about 7 minutes each. The second was needed because I only learned after the first build that a dependency's error list keeps the dependency's own order (`lib::X` before `io::IoError`). Restoring my hunks after `nikaia fmt` reformatted about 600 lines I had not touched also took several turns.
2. **What I had to look up:**
   - where error sums are named and made (`sum_name`, `write_error_sums` in emit_items.nika and emit_sums.nika);
   - how a dependency's ledger is taken in (`absorb_into` in ledger_ops.nika);
   - that the existing test `dependency_error_beside_io_error_in_a_sum` is the template for a two-package test;
   - that a test program runs through `nikaia test --filter`, not `nikaia run FILE`.
3. **Checks:**
   - Useful: the probe on the old and new binaries, the new test before and after the fix, the sibling dependency-error tests, lower-std to its fixpoint, clippy, and pre-push. Pre-push caught the red raw-sink expectation.
   - Wasted: the first pre-push run, which I cut off at the tail and had to run again. Also the single-package `multi/` probe, because one package cannot `use` its own module.
4. **One change:** builder.md should say that `nikaia fmt` on `crates/nikaia-std/src/compiler/*.nika` rewrites lines you did not touch, so you run it on a copy and apply only your own hunks. Better still, fix the formatter or reformat those files once.
5. **What the issue lacked:**
   - `rules-gap`: the issue did not say that a rustc "more private than the item" warning already recorded in expectations (the raw-sink test) was the same defect.
   - `knowledge: Lowering | a dependency's fails_with is prefixed in absorb_into but was not sorted again, so a sum mixing lib::X and io::IoError came out in a different order from the caller's own sum.`
6. **Traps the next builder will meet:**
   - Fact: Core | `nikaia fmt` on compiler `.nika` files reindents continuation lines (`if a && b {`, `|| match`) that HEAD left alone, so format a copy of HEAD's file the same way and apply only the diff between the two.
   - Fact: Lowering | an error sum is keyed by its member list in order, and the same members in another order become a second sum that no `?` converts to (`From` is only written for a strictly smaller sum).
   - Fact: Core | a test program in tests/compiler/tests runs with `nikaia test --project tests/compiler --filter NAME`, and `nikaia run FILE` refuses it.
7. **This work area:**
   - Fact: Error sums | key files are emit_sums.nika (`write_error_sums`, `dependency_sum_opened`), emit_core_calls.nika (`emit_core_call_unwrapped`) and ledger_ops.nika (`absorb_into`); the test template is tests/compiler/tests/dependency_error_beside_io_error_in_a_sum.nika (2026-12-14, commit 2006c46c).
