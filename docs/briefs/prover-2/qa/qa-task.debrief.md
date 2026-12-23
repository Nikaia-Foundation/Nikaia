**(1) Most cost**
- Measuring the base tree with `ledgers.nika --check` (about 8 minutes) to show the red gate was not from this batch.

**(2) Looked up**
- How the work gate's log is built (`drive_watch_tests` in `scripts/drive.nika`), and that the driver merges `origin/develop` after QA.

**(3) Checks**
- Useful: the base-tree ledgers run, the per-file comparison, `workgate.nika` against `origin/develop`'s baseline, `git merge-tree`.
- Wasted: nothing significant. Fetching `origin/develop` first would have shown the baseline raise and probably made the base run unnecessary.

**(4) One change**
- The QA template should say: on a red guard with a baseline, first run `git fetch`, then judge the log against `origin/develop`'s baseline file.

**(5) Missing from the task**
- `knowledge: Core | workgate.nika --log target/drive-work.log --baseline <file from git show origin/develop:benches/work.baseline> tells in seconds whether develop already covers a red work gate.`

**(6) Traps**
- `Fact: Core | A lane whose driver skips merges while develop is red can fail the work gate on a base that develop has since re-baselined (e75d1d0c32, 2026-12-23).`

**(7) Work area**
- `Fact: CI and caches | ledgers.nika -- --check --tree <commit> --exe target/bins/<sha>/nikaia with NIKAIA_WORK_LOG set reproduces a commit's work log in 8m13s wall (2026-12-23, 7d94288b01).`
