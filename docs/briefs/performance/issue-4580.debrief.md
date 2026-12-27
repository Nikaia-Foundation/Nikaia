1. **Cost:** waiting, not turns. The longest was the 26-minute rerun after pre-push's `walk-version` went red. The first `lower-std` took 6 minutes, and it lowered a `HashSet` version I replaced before building. Undoing foreign `nikaia fmt` hunks by hand took two more edits.
2. **Looked up:** the raise history of the `check.chain` row, the red lane's right to raise rows (`docs/supervisor.md`), the `WALK_VERSION` rule, and which walk versions other queues use.
3. **Checks:** perfgate four times, `lower-std` cycles, 63 bounds tests twice, clippy twice, pre-push twice, and an old/new report comparison on 310 files. Wasted: the first pre-push and the test run before it, both repeated after the version raise. `check.drive` under callgrind was slow and only confirmed no change.
4. **One change:** `builder.md` should say that any edit to a `bounds_*.nika` file raises `WALK_VERSION` in the same edit, before the first cycle.
5. **Issue** (judged by the I-rules quoted in my prompt; I did not open `docs/issues.md`):
   - `wrong I7`: the suspected bounds-walk commits did not cause `check.gate`'s +51 %; perfgate's double count did.
   - `rules-gap`: the issue was not updated once the double-count fix reached `develop`, so its probe was already green.
   - `rules-gap`: it did not say that `check.chain`'s x86 row had been raised by 3.4 % after filing.
   - `knowledge: Prover | A report-only change to bounds_reasons.nika or bounds_report.nika still needs a WALK_VERSION raise.`
6. **Traps:**
   - `Fact: Prover | Pre-push's walk-version is red for any staged walk file, bounds_reasons.nika and bounds_report.nika included, so raise y in bounds_proven.nika first, to a number no origin/queue/* ref uses.`
   - `Fact: Measuring | Before reading a perf row as a regression, run git log on benches/perf.baseline: x86 rows from before 7af09952b (2026-12-21) are doubled, except check.gate's 1361648687.`
7. **For the next builder:**
   - `Fact: Ledger and bounds proofs | The reasons in a --bounds report come from bounds_reasons.nika, and whole-function questions belong in its SiteIndex, built once per function by bounds_report_function.`
   - `Fact: Ledger and bounds proofs | Measure with nikaia run scripts/perfgate.nika -- --only check.gate,check.chain after a release build, about 24 s (2026-12-22, 3a9d7f377).`
   - `Fact: Ledger and bounds proofs | On x86 check.gate counts 1,027,787,933 and check.chain 505,582,026 (2026-12-22, the tree committed as 95c726f1).`
   - `Fact: Ledger and bounds proofs | In check.chain's profile before the fix, blocked_operation was 15 %, bounding_stmts 13 % and ProverScope::renamed 9 % inclusive (2026-12-22, 3a9d7f377); renamed is a candidate not yet examined.`
