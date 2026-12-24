1. **Cost:** reading `prover_walk.nika` (about 17,000 lines) to learn where a scope's path is narrowed. After that, three full build cycles: one for two gaps my probes found (`x /= d`, enum cases), one for `WALK_VERSION`. A fourth was started and killed because an edit had not applied.
2. **Looked up:** how `prover_if` and `prover_match` narrow the path, what `prover_call_fails` answers, assignment evaluation order, and ADR-prover-loops-v1 D19 on raising `x` or `y`.
3. **Checks:** 20-odd probes on the old and new binary, about 30 test filters in both settings, clippy, pre-push, the warnings census. Wasted: `cargo test -p nikaia-compiler --lib prove` (0 tests), a separate `warnings.nika` run (pre-push runs it), and the first pre-push, red on `walk-version`.
4. **One change:** the brief should say that `walk-version` also covers `prove*` and `prover_*`, and whether to raise `x` or `y`. That would have saved a cycle.
5. **Issue lacked:**
   - `rules-gap`: the sibling shapes with the same wrong refusal (`??` fallback, `?.m(...)` arguments, a match arm, an exit in the same statement).
   - `knowledge: Ledger and bounds proofs | The scope's path is narrowed only by statement-level exits, and after a match only where exactly one arm goes on.`
6. **Traps:**
   - `Fact: Core | pre-push's walk-version is red for a change to any prove*, prover_* or bounds_* file until WALK_VERSION in bounds_proven.nika is raised, y where a kept walk still holds.`
   - `Fact: Core | nikaia fmt rewraps long conditions, so a scripted edit made after it must match the formatted text, and a missed match must stop the script.`
   - `Fact: Lowering | In x = e and x op= e the value runs before the target's index is read.`
7. **Same area next:**
   - `Fact: Ledger and bounds proofs | Checks nobody writes: built in prover_walk.nika, asked in unwritten_call and carried in carry_unwritten (prover_state.nika), marked past an exit by prover_past_block (e6237bda, 2026-12-24).`
   - `Fact: Ledger and bounds proofs | prover_call_fails answers true for a callee no ledger describes; prover_a_case exempts only the program's own enum cases, so an imported enum's case probably still counts as failing (read from the code, not probed, e6237bda, 2026-12-24).`
   - `Fact: Ledger and bounds proofs | Test with nikaia test --both-settings --project tests/compiler --filter NAME for each program whose .stderr names NK1207 or NK1302; about 25 programs (2026-12-24, e6237bda).`
