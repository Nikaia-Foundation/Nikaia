1. **Most cost:** attributing the red gate, mainly a wrong guess that `tools/alethe` added an extra build of `packages/logic`; its 2.5-minute build ran before I read `ledgers_dirs`, which lists no `tools/` directory.
2. **Look-ups:** who may raise a baseline (`docs/supervisor.md`), that `target/drive-work.log` holds the gate's full log, and which directories `ledgers.nika` builds.
3. **Checks:** rerunning `workgate.nika` on the saved log was the useful one; the scratch `alethe` build was wasted for attribution, though it showed the stale book. I did not measure per commit or try an optimization, so "none in reach" in my report is a judgment, not a result.
4. **One change:** have the driver put the gate's `over` and `Work:` lines at the end of `suite.log` and name `target/drive-work.log` in `qa-input.txt`.
5. Issue (the QA task): `knowledge: CI and caches | The work gate's full log is target/drive-work.log, and suite.log's tail can cut the over rows of packages/.`
6. `Fact: CI and caches | scripts/ledgers.nika builds no tools/ directory, so read ledgers_dirs before attributing work-gate figures to a build.`
7. `Fact: Ledger and bounds proofs | 2026-12-22, 8661b4c1f, workgate walks now/baseline: logic_search 1113/434, logic_smtlib 1777/638, sv_check 6018/2450, sv_pre 1829/568, sv_sat 8504/5201, sv_strategy 4998/3406.`
   `Fact: Ledger and bounds proofs | Rerun the gate without rebuilding: target/fast/nikaia run scripts/workgate.nika -- --log target/drive-work.log (2026-12-22, 8661b4c1f).`
