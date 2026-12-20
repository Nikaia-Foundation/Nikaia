1. **Time sink:** finding why the bounds proof was lost.
   - A stale `~/.cache/nikaia/walks` and `proofs` kept the old Unknown answer. My first "empty table doesn't fix it" experiment (a 15-minute rebuild) therefore misled me.
   - Next came bisecting the solver with `git archive` copies run through the rod.
   - Last, I confused a cached result with a real one.

2. **Looked up:** `PROOFS_DUMP` is spelled `NIKAIA_DUMP_QUERIES`. The rod can run an archived old `packages/logic` with `NIKAIA=` pointing at the current binary. The walk/proofs caches live in `~/.cache/nikaia`, and `CI=1` turns them off. The brief could have handed me all three.

3. **Checks:**
   - Useful: the `a_shift_a_flip` test with `CI=1`, the 8 `solver_*` tests, and `pre-push`.
   - Wasted: the first emptied-table rebuild, and the first `check --bounds` probes. The cache was serving them.

4. **One change:** add a line to the `qa-task.md` template: "A bounds or solver test red here but not explained: run it with `CI=1` first, and clear `~/.cache/nikaia/{walks,proofs}` after a solver change."

5. **Issue/brief lacked:**
   - `knowledge: Ledger and bounds proofs | A solver or strategy-table change does not raise WALK_VERSION, so a kept walk or proofs entry holding Unknown hides the fix until `~/.cache/nikaia/{walks,proofs}` is removed.`
   - `rules-gap`: the input did not say the first red commit was already on `develop` (the binary `f2f916536d4b`, built before the prover commit, failed the test too).
   - Verdict: `complete`.

6. **Traps:**
   - `Fact: Probes | `nikaia check --bounds` on a file you already ran reads `~/.cache/nikaia/walks`; to see the true state, rename the functions or set `CI=1`.`
   - `Fact: Core | `NIKAIA_NO_CACHE=1` does not disable the walks and proofs read caches; only `CI=1` does.`
   - `Fact: Scripts | `let_moved_read_again` and `a_moving_field_taken_out_of_a_parameter_still_keeps_it` fail in pre-push `expectations` on HEAD's binary at 4752ffb9f.`

7. **Ledger and bounds proofs:**
   - `Fact: Ledger and bounds proofs | To reproduce a goal the walk left open, run `NIKAIA_DUMP_QUERIES=$PWD/dir nikaia check --bounds F` with `CI=1`, then `scripts/solver.nika -- run` on the dumped smt2 (replace `select` terms by a fresh Int) in a `git archive` copy at HEAD or an older commit, with `NIKAIA=` the checkout's binary. Measured 2026-12-20 at 4752ffb9f.`
   - `Fact: Ledger and bounds proofs | On the `l ^ 1` goal (`pairs[l ^ 1]`), a `hermite>…` row leaves the question unknown (cases 1401–5168). The pick, `walk@100>search`, and `search@250>search` prove it in 52–156 work units (2026-12-20, 4752ffb9f).`
   - `Fact: Ledger and bounds proofs | `sv_strategy_table.nika` rows come from the offline search (#4021). A row can lose a walk proof, so run `a_shift_a_flip_and_a_quotient_are_numbers_the_walk_bounds` and the 8 `solver_*` tests after editing it.`
