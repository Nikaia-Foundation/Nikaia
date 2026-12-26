1. **Most turns:** following the empty-seeds lead through the host Rust (`UNITS`, `in_unit`, `in_parallel`, `proofs_rules_here`) instead of reading the host frames of the gdb stacks I already had. Those frames (`report_checked` → `proofs::apart` → `proven_opened`) held the answer from the first sample run. The NK4215 build, and the two rebuilds to add and remove it, also cost time.
2. **Looked up:** that the `--bounds` report runs a second, opened walk apart from the book (#4009, ADR-prover-found-facts-v1 D3 as amended); where the ADR-369 D4 seeds are read and kept (`proofs_rules_here`, `bp_seeds_with`, `bounds_found`); and that `rules_held_clear` charges a type's search to its first body.
3. **Checks run:** a cold baseline with gdb samples (useful, decisive), the instrumented cold run (useful: seeds_total=0 and the two digests), and the restore build (needed). Wasted: reading `UNITS` and `in_parallel` (the units do reach the workers), and parsing gdb frames twice because my first summary script was wrong.
4. **Change:** in builder.md, under a cost search: "with gdb samples, read the host (`nikaia::`) frames first: which walk and which caller (`apart`, `proven_opened`, `found`) holds the time".
5. **What the issue lacked:**
   - `wrong I7`: it charged the 48.9 s to `SvSimplex.new_var`. The cost is `rules_holding`'s search for type SvSimplex in the opened walk, booked to `new_var` as the first body.
   - `broke I7`: none of the three hypotheses named its settling check. Gdb stacks with host frames would have settled all three.
   - `knowledge: Ledger and bounds proofs | `check --bounds` and NK1316 at warn run `proven_opened` inside `proofs::apart`, with no book, so no rule seeds.`
6. Traps the next builder will meet:
   - Fact: Ledger and bounds proofs | A cost one instrumented run charges to a method (`T.m`) is often `rules_holding` for type T, recomputed at the first body of T after each round's `rules_held_clear`.
   - Fact: Core | In a lowered file, `String`/`Vec` are Nikaia's `Text`/`List`: write `std::format!`/`std::vec::Vec` in a temporary eprintln.
7. For the next builder in Ledger and bounds proofs:
   - Fact: Ledger and bounds proofs | Key files: `crates/nikaia/src/bounds.rs` `proven_opened` 889, `bounds_report.rs` 211/316, `bounds_proven.nika` `bounds_found` 803 and `bp_pre_walks` 1182, `proofs_answers.nika` `proofs_rules_here` 1330.
   - Fact: Ledger and bounds proofs | Measure: copy packages/logic, delete its target, `check --bounds src/sv_simplex.nika`, and take gdb `thread apply all bt 60` samples at intervals; logic cold is about 1 T Ir, too much for callgrind.
   - Fact: Ledger and bounds proofs | 2026-12-19, 5004c9db8: wall 161.1 s, 21 of 26 samples under `proven_opened`; SvSimplex opened-walk searches start from 981 candidates (digest cc7015b7…), the closed walk from 37 book seeds (99adda67…).
