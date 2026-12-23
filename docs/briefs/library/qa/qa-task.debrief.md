1. **Cost:** little (about $0.35). Most of it went on working out which commits caused the growth, across 173 unpushed commits and the `red/next` merges.
2. **Look-ups:** the work log's path (`target/drive-work.log`), the gate's per-file figures, that `red/next` carried `queue/solver`'s merge into this lane, and that #4633 already covered the work.
3. **Checks:** `workgate.nika --log target/drive-work.log` and the branch containment and diff checks were useful. Running `workgate.nika` without `--log` was wasted. I didn't run workgate on `origin/develop`, so "green there" is inferred from its sources and was not measured.
4. **One change:** the driver should keep the `over` lines of the work gate in `suite.log`, not only the last 200 lines.
5. **Lacked** (the input is a QA file, not an issue):
   - `rules-gap`: the input didn't show the failing files' walk and ask figures.
   - `rules-gap`: it didn't say the red came from a merged lane, or name #4633.
   - `knowledge: Core | A QA batch can hold other lanes' unpushed merges through red/next, so check git branch -a --contains on the merge before blaming the lane's own commits.`
6. `Fact: Core | The driver's work-gate log is target/drive-work.log, and scripts/workgate.nika needs --log target/drive-work.log to read it.`
7. `Fact: Ledger and bounds proofs | Work gate on e07e9148b (2026-12-23), walks now/baseline: sv_check 6018/2450, sv_sat 8504/5201, sv_strategy 4998/3406, sv_pre 1829/568, logic_smtlib 1777/638, logic_search 1113/434.`
   `Fact: Ledger and bounds proofs | A loop inside a loop is walked again on every outer turn, so splitting the inner loop into its own function cuts walks (a689b9d5da on queue/solver, 2026-12-23, #4633).`
