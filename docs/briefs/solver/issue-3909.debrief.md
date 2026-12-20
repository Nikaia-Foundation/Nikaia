1. **Most cost:** after the fix, a plain `check --bounds` still printed `checked`, because it reused the old binary's cached trace. That cost an instrumented rebuild cycle (about 10 min) before `--search-unproved` showed the result. Close behind: four `lower-std`+build cycles (re-proving std each time), one of them lost to an NK1102 (`i64?` compared with `0`).
2. **Looked up:** `--bounds-trace LINE` and what its `loop: offered / held / round` rows mean; that `bounding_loop_proposals` covers only `while`; ADR-prover-found-facts-v1 D16 (a callee's grow-only length relation); `WALK_VERSION` and pre-push's `walk-version` step.
3. **Checks run:** the probe variants (for vs while, with and without the call or the `if`) found the cause quickly. Also the known test before and after, all `.bounds` tests (about 1.5 min, worth it), clippy, pre-push and the fixpoint. Wasted: the first round of probe checks after the fix (cached trace), and the `lower-std --bounds-trace maps.nika:…` run, whose output was too noisy to use.
4. **One change:** the builder facts should say that `check --bounds` adopts kept walks, so a prover change is probed with `--search-unproved`, and that a change to a walk file needs a `WALK_VERSION` raise in the same cycle.
5. **What the issue lacked:**
   - `wrong I7: the cause was not the D5 candidates in prover_loops.nika but bounding_loop_proposals (bounds_walk.nika) skipping for loops`.
   - `rules-gap: the probe dropped the maps.nika if-branch (start = growth), so fixing the probe does not prove the named sites`. A rule could ask that a Found's probe keep the site's control shape.
6. Facts for the next builder:
   - Fact: Probes | `check --bounds` reuses a kept walk trace for a file it walked before, so after a prover change probe with `--search-unproved`, or you see the old result.
   - Fact: Lowering and lower-std | A change to `bounds_walk.nika` or `prover_loops.nika` needs `WALK_VERSION` in `bounds_proven.nika` raised (`y` when it only proves more) before pre-push turns green; raise it in the same cycle.
   - Fact: Core | `nikaia fmt` on `bounds_walk.nika` and `prover_loops.nika` rewrites hundreds of HEAD lines (today's fmt rule for continued conditions), so format only your hunks.
7. For the next builder in Ledger and bounds proofs:
   - Fact: Ledger and bounds proofs | `--bounds-trace LINE` on the loop's line prints `loop: offered …`, `held where reached …` and `loop round N: … not kept`; on a body line it prints each goal's facts and which guesses a turn end dropped.
   - Fact: Ledger and bounds proofs | All 298 `tests/compiler` `.bounds` tests run in about 95 s through one `nikaia test` call with one `--filter` per name (2026-12-16, cc5c8e52).
   - Fact: Ledger and bounds proofs | The joined value after an `if` that sets a name on one side keeps no fact at the turn end (`start <= positions.len()` dropped in test `a_counter_of_a_lists_growth_on_one_branch_stays_below_the_length`, line 21, 2026-12-16, cc5c8e52).
