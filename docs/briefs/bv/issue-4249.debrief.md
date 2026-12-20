1. **What cost the most:** three `lower-std` cycles, about 10–15 minutes each, one per commit. Changing `packages/logic` means its lowered files must be regenerated. After that came the time spent chasing two red move expectations; they turned out to come from the toolchain.
2. **What I looked up that the brief could have handed me:** the rod's answer path (`sv_line_stats` → `sv_new_line`, where models are checked). Also how `sv_cnf` stores a bit atom (`p <= 0`, its literal negated), and `SvSat.holds`. Also that package tests reach only `pub` items, and that `sv_smt_engine`'s default pipeline runs the walk first (`stages=search` turns it off).
3. **Checks:** run per step and needed: `nikaia check`, package tests filtered to my tests, the fails-before runs, pre-push and `derived`. Partly wasted: the first inline test run (it went down the walk path), and the full `expectations` step on every pre-push (the same two unrelated reds three times).
4. **One change that would have saved the most:** a builder.md line saying that a `packages/logic` change needs a `lower-std` cycle per commit plus `cd packages/logic && nikaia build` for the ledgers. Then commits could be planned to need fewer cycles.
5. **What the issue lacked:**
   - `broke I9`: step 1's named test file cannot test step 1 alone, because a `|sv!|p:` name cannot be written in SMT-LIB before step 2.
   - `rules-gap`: the issue names three shared files, but the D6 model check needs a fourth, `sv_rod_line.nika`.
   - `knowledge: Solver | the rod checks models in sv_line_stats/sv_new_line of sv_rod_line.nika, the place for any new model check.`
6. **Traps the next builder will meet:**
   - Fact: Solver | A package test in `packages/logic/tests` reaches only `pub` items; a test of internals is an inline `test` block in the `src` file.
   - Fact: Solver | `sv_smt_engine` runs the strategy's pipeline with the walk; a test of the search alone uses `sv_smt_engine_set(..., "stages=search")`.
   - Fact: Solver | A change to `packages/logic/src` turns pre-push's `derived` red until `cd packages/logic && nikaia build` and its four ledgers are committed with it.
   - Fact: Core | Since 4d56137e6 a fresh build uses rustc 1.100.1, and `let_moved_read_again` plus `a_moving_field_taken_out_of_a_parameter_still_keeps_it` fail with it but pass with `$NIKAIA_OLD` (2026-12-20).
7. **For the next builder in this area:**
   - Fact: Solver bit-vectors | Key files: `sv_bv.nika` (circuits, D7 bound `sv_bv_gate_limit` 1 000 000), `sv_bv_eval.nika` (word check, `sv_bv_verdict`), the hooks in `sv_smtlib.nika`, the check in `sv_rod_line.nika`.
   - Fact: Solver bit-vectors | Measure with `target/fast/nikaia test --project packages/logic --filter a_bv_`; on fadb448f5 (2026-12-20) the a_bv_ tests answer most `sat` scripts by the walk (`refuted 1/walk`), not by the SAT core.
