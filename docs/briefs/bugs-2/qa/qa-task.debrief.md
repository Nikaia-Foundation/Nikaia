1. **Most turns:** attributing the red. That meant finding the work log, then comparing HEAD with `origin/red/next` and the history of the baseline rows. The run was cheap overall (about $0.50).
2. **Looked up:** the driver's log is `target/drive-work.log`; the lane sits on `origin/red/next`; who may raise a baseline; the order of commits since the CI figures the last raise used (13ecdf6af).
3. **Checks:** `workgate.nika` on a copy of the log gave the figures. The first try, with the log in the scratchpad, was wasted (path refused). I ran no build, test or pre-push, since nothing changed. I did not measure red/next's compiler, so the attribution rests on the diff.
4. **One change:** `qa-input.txt` should carry the gate's `over` rows with their baselines, and say whether the failing files differ from `origin/red/next`.
5. **The issue (QA brief) lacked:**
   - `rules-gap`: the red step's failing rows; `suite.log` kept only the final `Work: red` line and unrelated `WORK` lines.
   - `rules-gap`: what QA should report when the red is inherited from `red/next` and only a baseline raise or a prover change would clear it.
   - `knowledge: CI and caches | The short checks' work log is target/drive-work.log, and scripts/workgate.nika accepts only a log path below the working directory.`
6. **Traps:**
   - `Fact: CI and caches | A work log holds several lines per file, one per proving build, and workgate.nika sums them, so compare sums with benches/work.baseline, never a single line.`
   - `Fact: Core | A lane built on origin/red/next can inherit a red short check, so diff the failing area against origin/red/next before searching the lane's own commits.`
7. **Next builder in this area:**
   - `Fact: CI and caches | Work gate: nikaia run scripts/workgate.nika -- --log target/drive-work.log, against benches/work.baseline, which only the owner's decision (or a red-lane raise the owner allowed) may raise.`
   - `Fact: Ledger and bounds proofs | 2026-12-23, ff6fd94f: walks now/baseline are logic_search 1113/434, logic_smtlib 1777/638, sv_check 6018/2450, sv_pre 1829/568, sv_sat 8504/5201, sv_strategy 4998/3406.`
   - `Fact: Ledger and bounds proofs | 2026-12-23, ff6fd94f: packages/logic/src and benches/work.baseline are identical to origin/red/next 896f602ef4.`
