1. **Most time:** the build cycle and the pre-push `expectations` step, two runs of about 825 tests each. The first run showed three tests that each lost a parameter warning. I could have predicted them by grepping the `.stderr` files for NK1261 on a parameter whose function hands back a view of it.
2. **Looked up:** how `types.nika` gets the program's own ledger (`types_checked` takes `own` but does not pass it to `item_types`). Also how functions are keyed in that ledger: by bare name, even in a module file of a package. The third was that `points_into_at` already exists in `keeps.nika`. The decision comment points at "as `check_arguments.nika` does", but the reusable helper is in `keeps.nika`.
3. **Checks:** old-binary probes of both forms; `--tethers`; a two-file package probe of ledger keys; the cycle and fixpoint; the fails-before run on `$NIKAIA_OLD`; pre-push twice; `cargo fmt --check`; clippy on nikaia-std. Nothing was wasted except the first expectations run, which the grep in (1) would have replaced.
4. **One change:** builder.md could say: before blessing, grep the `.stderr` files for the code your change silences, and re-bless those tests in the same cycle.
5. **What the issue lacked:**
   - `broke I4`: the body's probe is a fragment with `...`; the runnable probe exists only in a comment.
   - `knowledge: Checker and views | keeps.nika's `points_into` (by name) / `points_into_at` (by index) answer whether a function's result points into a parameter, from `borrows` and the `ref(p)` paths of `returns`.`
6. Traps for the next builder:
   - `Fact: Core | nikaia test --bless writes no .stderr for a passing program that has none yet; create a placeholder .stderr first and bless again to record its warnings.`
   - `Fact: Checker and views | own-ledger function keys are bare names (`first`, `Type::method`), even in a module file of a package, and match the key text_tiers builds in types.nika's item_types.`
7. For this work area:
   - `Fact: Checker and views | NK1261 for parameters is decided in types.nika `item_types`, which now gets `own: ref Ledger` and skips functions where `ref_may_change_the_keep` holds (#3338, 2026-12-13, commit 132b5c5f).`
