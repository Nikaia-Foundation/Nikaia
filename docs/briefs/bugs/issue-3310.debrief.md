1. **Most time:** the bounds trace of the logic package took 1m48s. One turn went to my first call: it gave no file, so clap printed its usage line. Apart from that the run was short.
2. **Looked up:** the text of ADR-prover-found-facts-v1 D2 ("a value the compiler cannot bound stays checked"), the `reason_set` row in `bounds_reasons.nika`, and where sv_sat writes `-1` into `reason`. The issue could have quoted the D2 sentence and named those `-1` writes.
3. **Checks:** one `--bounds-trace 486` run that worked, a read of the source around lines 486 and 521, and grep for the row text. Wasted: the first trace call without a FILE.
4. **Change to the brief:** for a filed "N sites, kind X" issue, tell the builder to first look at the site's data for a sentinel value such as `-1`. If the goal needs a bound that the data breaks on purpose, the issue is by design under D2.
5. **What the issue lacked:**
   - `wrong I7`: the suspected missing rule (`reason` bounded by `arena.len()`) could not prove the goal even if it were found, because `reason` holds `-1` and the goal needs `c >= 0`.
   - `broke I5`: the issue gives no expected result from an ADR. D2 actually expects this read to stay checked.
   - `rules-gap`: no rule makes the driver check whether a Found's bound is breakable by sentinel values before filing it.
6. **Traps:**
   - Fact: Ledger and bounds proofs | `nikaia check --bounds --bounds-trace LINE` needs the FILE argument even inside a package directory (`src/sv_sat.nika`), or clap stops at its usage line.
   - Fact: Ledger and bounds proofs | A list that holds `-1` as a "none" value (sv_sat's `reason`, `unit`) can never get a found `>= 0` bound on its values, so an index read through it stays checked by design under ADR-prover-found-facts-v1 D2.
7. **Next builder in this area:**
   - Fact: Ledger and bounds proofs | `cd packages/logic && target/fast/nikaia check --bounds --bounds-trace 486 src/sv_sat.nika` takes 1m48s and prints the goal, its facts and the type's rules (2026-12-07, HEAD e5a823854).
   - Fact: Ledger and bounds proofs | The 105-site group "a name the loop sets to a value that is not a step" is printed by `reason_set` in `crates/nikaia-std/src/compiler/bounds_reasons.nika` (via `lacks_in`, #3284).
