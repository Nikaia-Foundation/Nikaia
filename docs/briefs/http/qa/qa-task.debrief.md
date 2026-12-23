1. **Cost:** waiting about 40 minutes for another session's merge in the shared checkout, then the `check.gate` callgrind attribution, which ended without a cause.
2. **Looked up:** the in-flight merge's owner, `7110a720ea`'s `insert` fix for the same prover change, the history of the `check.gate` row in `benches/perf.baseline`, and the profile of `target/bins`.
3. **Checks:** `type_rules::` (12 passed), `cargo fmt` and the commit dry run were useful. Comparing fast-profile `target/bins` binaries was wasted, since their outputs and profile differ. Clippy and `pre-push.nika` were not run for the test commit.
4. **One change:** `qa-input.txt` should give each red step's last green figure and sha, and say which steps arrived with a merge.
5. - `rules-gap`: the input did not say that `check.gate` had never been counted on the changed `gate.frozen`.
   - `knowledge: Core | A merge of red/next can start in the shared checkout while QA runs; wait for MERGE_HEAD to clear and commit nothing meanwhile.`
6. - `Fact: Core | target/bins/<sha>/nikaia is a fast-profile build, so its callgrind counts do not compare with perfgate's release figures.`
   - `Fact: Core | A test that breaks a type rule to reach the run time check must change the list by a method the prover does not follow (insert), since push, pop, clear, resize and truncate are followed and draw NK1207.`
7. - `Fact: CI and caches | check.gate (check --bounds benches/compile/gate.frozen) counted 1076876998 in perfgate against a 1030274712 baseline, per token +2.08 % over the 2 % limit (e4713e1d, 2026-12-23).`
   - `Fact: CI and caches | In that count the whole std ledger load is about 30 M instructions, so std.contracts growth cannot explain a 46 M rise (callgrind of target/release/nikaia, e4713e1d, 2026-12-23).`
