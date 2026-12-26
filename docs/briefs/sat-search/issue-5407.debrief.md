1. **Most time:** three clean-target `ledgers.nika --check` runs (the first took 6 min 43 s) and the package's tests (6 min 29 s). The fix itself took one edit.
2. **Looked up:** which directories hold ledgers that depend on `logic`, how to build the rod by hand, how the work gate is measured, and that `$NIKAIA_OLD` can replace the pin.
3. **Checks:** new test (fixed and unfixed), k.cnf at four `keep` values, oddball, 219 package tests, warnings, pre-push, ledgers three times, work gate. Wasted: the first test run with the stale pin, and the second ledger run. I had not refreshed `competition` before the first check or `logic-sound` before the second.
4. **One change:** have the driver move the pin whenever it merges `develop` into the lane, or have the brief say "if the pin cannot build the package, use `$NIKAIA_OLD`". The brief should also list the ledgers to refresh after a `packages/logic` change.
5. **Issue lacked:**
   - `knowledge: Ledger and bounds proofs | A new function or field in packages/logic also changes the ledgers of packages/logic/rod, packages/logic/competition and packages/logic-sound.`
   - Otherwise `complete`: cause, probe and expected output were right. `keep=3` passes even unfixed, but the issue only claimed failures for 1 and 2.
6. **Traps:**
   - `Fact: Core | A lane's pinned compiler can predate a merge of develop and then fail on untouched code with NK1343 and rewrite nikaia.proofs; compare target/pin/<lane>/commit with HEAD and use $NIKAIA_OLD if it is behind.`
   - `Fact: Core | nikaia test passes a new test that has no .stdout file, so run it with --bless and read the output before trusting "ok".`
7. **Same area next:**
   - `Fact: Ledger and bounds proofs | After a packages/logic change, run nikaia build in packages/logic/rod, packages/logic/competition and packages/logic-sound before scripts/ledgers.nika -- --check, which took 6 min 43 s (2026-12-25, on c06eda3b83 plus the fix).`
   - `Fact: SAT core | The proof replay beside the search is in sv_stream.nika, SvLog.add in sv_proof.nika, and its only loader that streams inputs is sv_sat_xor_stream with xor_inputs in sv_xor.nika.`
   - `Fact: SAT core | oddball-weighing/296fd43e with xor:budget=1000000000000,elim=0 answers unsat after 2,011,376 conflicts in 109 s, with other jobs running (2026-12-25, sources of 9375cfae).`
