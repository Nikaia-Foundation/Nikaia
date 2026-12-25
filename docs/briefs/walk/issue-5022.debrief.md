1. **Most time:** six `lower-std`/build cycles, about 17 minutes for the first on a loaded machine and 4 to 9 for the rest. The issue's one-commit-per-item rule forced four of them. The unproved ratchet, run only at the end, cost two more.
2. **Looked up:** every `fits` call with its function, who calls the pure helpers around it, `Ty::shown` against `spoken`, `binary_op_text`, and `scripts/unproved.nika`.
3. **Checks:** fails-before run, `check_walk*` and `own_place` tests, pre-push with 1093 expectations (twice), clippy (twice), 321 `it` tests, perfgate (three times), ratchet (twice). Wasted: the first full round, since the ratchet then changed the code, and one 10-minute foreground wait that timed out.
4. **One change:** `builder.md` should list `scripts/unproved.nika -- --check --package crates/nikaia-compiler/src` among the checks before a commit that changes a compiler `.nika`.
5. **Issue:**
   - `rules-gap`: a `return` or typed `let` is compared between statements, in no step; the issue does not say where that entry goes.
   - `wrong I4`: its `fits` file list lacks `check_numbers2.nika` and `check_values.nika`.
   - `rules-gap`: a method's argument is compared by `check_core_call_on_may_fit`, not `fits`.
   - `knowledge: Core | Types that differ only in a view print alike with Ty::shown; spoken(a, b) tells them apart in words.`
6. **Traps:**
   - `Fact: Ledger and bounds proofs | A call that takes the state mutably between a length guard and the index loses the proof, so read the element before the call.`
   - `Fact: Tests and the gate | --bless on tests already red on HEAD hides that; run them on $NIKAIA_OLD first.`
7. **Next builder:**
   - `Fact: Check walk | Entries of calc are recorded through check_steps_worked_out in check_steps.nika; a deciding comparison calls check_steps_fits, never Ty::fits.`
   - `Fact: Check walk | catch, ??, select and compound assignments (x += 1) record no join or operator entry (2026-12-24, 0449e4f2).`
   - `Fact: Check walk | perfgate --only check.gate gave 1122492159 fast and 1117250504 release, +1.64 % per token against the baseline (2026-12-24, 0449e4f2's tree).`
