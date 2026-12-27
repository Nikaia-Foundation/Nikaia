1. **Most time:** four full cycles. One was for the aliasing hole my first fix opened, one for a clippy `match_like_matches_macro` error in a lowered file, and one for `WALK_VERSION`. A callgrind run on `check libraries.nika` also hung for 30 minutes before I killed it.
2. **Looked up:** where the callee's `mut` flags live (`code_params`, `mut_params`), the binding walks (`rebinds`, `prover_binds_anywhere`), how `Signature.mutable` is held, and the `WALK_VERSION` rule.
3. **Checks:** the probe matrix on old and new binaries, touched test filters, clippy, warnings, pre-push and callgrind on the probe.
   - **Wasted:** the hung callgrind, an unfiltered `test --known` (killed), the first warnings run (timed out), and a `prove` filter cut off by my own timeout.
   - **Not run:** the work gate and the full suite. After the last rebuild I reran only `prover_`, `operand_proof` and `kani_mode`.
4. **One change:** builder.md should say that a change to the walk's files raises `WALK_VERSION` before the first cycle, and that clippy runs right after the first build.
5. **What the issue lacked:**
   - `wrong I7`: it suspected `forget`; the cause was `prover_changes_here`, which knew only the program's own functions.
   - `rules-gap`: no shape where a local name hides a function (`let print = g`), which is where a simple fix becomes unsound.
   - `knowledge: Ledger and bounds proofs | A callee's name in the prover is only text, so a local binding that hides a function must be ruled out before its flags are used.`
6. Traps:
   - `Fact: Core | Run nikaia test --known only with --filter NAME: without it, it runs for minutes and moves every passing known defect.`
   - `Fact: Core | pre-push checks walk-version only on staged files, so stage before running it, or raise WALK_VERSION before the cycle.`
   - `Fact: Lowering | A Nikaia match with one bool arm against else lowers to a match clippy refuses (match_like_matches_macro).`
7. For the same area:
   - `Fact: Ledger and bounds proofs | Whether a call may change a lent name is decided in prover_arg_may_change (prover_calls.nika) and prover_changes_here (prover_walk.nika), in the order code_params, mut_params, lent_params.`
   - `Fact: Ledger and bounds proofs | Measure with callgrind on check of a small program, not a compiler file: the #5591 probe went from 103,990,395 to 104,187,461 Ir (2026-12-26, 6b58a89f8d82 against the tree of 11941c7b before the last small edits).`
   - `Fact: Ledger and bounds proofs | kani_mode_writes_a_harness_for_each_proved_function is red on 6b58a89f8d82 too (2026-12-26), so it is not from #5591.`
