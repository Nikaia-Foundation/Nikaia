1. **Most time:** waiting for builds. There were two `lower-std` + build cycles, about 10 minutes each with the re-proof. The second was needed only because `nikaia fmt` re-broke a long line I had written by hand after the first lowering. Tracing the cause took about 8 turns.
2. **Looked up:** where the NK1302 note is written (`prover_walk.nika`, around line 7020), how loops rebind changed names (`prover_for` and the `while` arm of `prover_stmt`), the precedent for a "loose whole number" (the unreadable-assignment branch, ADR-361 D9, #2108) and the text of ADR-361 D9. The brief could have named `prover_walk.nika` and D9.
3. **Checks run:** the issue probe plus four variant probes (all useful), the fails-before run on `$NIKAIA_OLD`, the `loop` and `prove` test filters, and pre-push with expectations. Wasted: the second cycle, caused by formatting after lowering. The two parallel-run failures in `--filter loop` cost one re-run to show they were flaky.
4. **Change that would save the most:** builder.md's cycle should say: "`nikaia fmt` the changed `.nika` before the first `lower-std`, not after", so one cycle is enough.
5. **What the issue lacked:**
   - `broke I7`: the suspected cause named no file or function. "Settle by tracing with where.nika" pointed at the NK1302 site, not at the loop rebind where the cause was.
   - `knowledge: Ledger and bounds proofs | a name a loop changes is rebound and leaves scope.ints unless the loop invariant follows it`.
6. Facts:
   - `Fact: Core | Run nikaia fmt on a changed compiler .nika before the cycle's first lower-std: fmt after lowering changes the lowered file and forces a second cycle.`
   - `Fact: Ledger and bounds proofs | A prover change can add entries to crates/nikaia-std/src/runtime/nikaia.proofs as well as the compiler's; commit both.`
7. Work area:
   - `Fact: Ledger and bounds proofs | Loop exits rebind changed names in prover_walk.nika prover_for and prover_stmt's while arm; ProverScope::rebind (prover_scope.nika) drops ints, loose and tainted, so a fact meant to survive must be added back after it (commit 6d129de7, 2026-12-12).`
   - `Fact: Ledger and bounds proofs | NK1302 "not a whole number it reads" means lin_term failed because a name was missing from scope.ints; check which earlier statement rebound it.`
