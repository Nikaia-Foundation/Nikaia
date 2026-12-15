1. **What cost the most turns and time:**
   - Four lower/build/lower cycles. Changing `bounds_walk.nika` (only to pass the new callback) made `lower-std` prove std again, which is slow.
   - One cycle was lost to slips (NK1144 `let _ =`, NK1102 pushing a view) that a cheap first `lower-std` would have caught alone.
   - I misread the guard: `rebinds` counts assignments. A debug `eprintln` and another cycle were needed to see that.
   - I also once polled with `until … sleep` against the rules.
2. **What I looked up that the brief could have handed me:**
   - Where loop records are built and where a path ends: `prover_loops.nika` (`loop_block`) and `leaves.nika`.
   - `lin_term_in` in `prove_terms.nika` as the one term reader.
   - That `Seek::Rebound` includes `Stmt::Assign`.
3. **Checks:**
   - Useful:
     - the probe matrix of about 50 small files, old binary against new;
     - the brc copy, cut down into variants (w/x/y), which split the issue into three causes;
     - the filtered `nikaia test` runs and pre-push.
   - Partly wasted: the matrix ran before I cut the brc shape down. Cutting it down first would have shown the shift and untyped-let gaps before I built anything.
4. **One change:** builder.md should say "cut the issue's probe down to its smallest failing variants on the old binary before the first build". One line in the Found named three separate causes.
5. **What the issue lacked:**
   - `wrong I7`: the suspect was `through_loops`; the cause was `leaves_stmt` taking an inner `break` for leaving the outer loop.
   - `broke I5`: there was no self-contained probe, only "in benches/brc/fast.nika", and the expected result was missing.
   - `rules-gap`: no rule asks a Found to say whether one claim hides several shapes. The `>>` step was named, but not as a separate cause.
6. **Traps:**
   - Fact: Lowering | Changing any `bounds_*.nika`, even to pass one new argument, makes `lower-std` prove std again (over 10 minutes), so pass a new callback with a default where you can.
   - Fact: Ledger and bounds proofs | `rebinds()` (`Seek::Rebound`) is also true for a plain assignment, so use a `let`/`for`/`match`-only walk (`loop_binds_again`) for shadowing checks.
   - Fact: Ledger and bounds proofs | `lin_term_in` (prove_terms.nika) reads no `>>`/`<<`, and `loop_whole_let` follows only a declared or cast whole number, so an untyped `let x = m() ?? -1` breaks a loop record's step.
7. **For the next builder in this area:**
   - Fact: Ledger and bounds proofs | Loop records live in `prover_loops.nika` (`loop_block`, `loop_inner_while`) and `leaves.nika` (`in_loop`), wired in `prover_walk.nika` around lines 552 and 1641; brc's `Table::run` still fails on the shift step and the trailing-break invariant (2026-12-01, c99efcc0b).
