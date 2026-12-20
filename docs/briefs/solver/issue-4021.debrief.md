1. **Most time:** two reruns of the offline search, about 40 minutes of waiting. The first table (scored on cases only) was found by an earlier run of this issue and left uncommitted. It lost two files in `solver_regress` to the step budget, and only pre-push's area-tests showed that, after the package tests had passed.
2. **Looked up:** the earlier run's state (an untracked tool, a step-1 report, logs in the scratchpad), how `solver.nika run --budget` turns into `steps=`, and ADR-raw-sinks-1 D14 for the NK1308 warnings. The brief could have said that a partial run's uncommitted work was in the tree.
3. **Checks:** the whole package test (needed, run twice), the four solver tests (needed), `nikaia check` and `fmt` of the tool, and pre-push (twice, needed). The first package test run was wasted on the 5-row table, since that table changed afterwards. The fmt check on `sv_nl`/`sv_walk` was moot: both were unformatted at HEAD.
4. **One change:** builder.md should say that a change to the strategy, the table or the defaults in `packages/logic` runs `nikaia test --project tests/compiler --filter solver_` before the commit, because the pinned lane's short check (the package's own tests) does not cover them.
5. **What the issue lacked:**
   - rules-gap: *Done when* names only the held-out figure; the regress set's step budget (300000) is a second condition the table must hold.
   - knowledge: Solver | The rod's score in cases does not see proof-log steps; a Fourier-Motzkin stage cheap in cases can overrun `steps=`, and running out of steps ends the whole pipeline.
6. **Traps:**
   - Fact: Solver | A table written into `sv_strategy_table.nika` changes `sv_line(.., "new")` everywhere, so a test of one path pins `table=false` and the `tests/compiler` `solver_*` expectations need re-blessing.
   - Fact: Solver | `target/strategy-search/KEY.tsv` is keyed by the rod's build key, which changes when the table changes; its scores do not depend on the table, so copying the file to the new key saves a full hour-long rerun.
7. **For the next builder here:**
   - Fact: Solver | Key files are `tools/strategy-search.nika`, `scripts/solver.nika search [--write]`, `packages/logic/src/sv_strategy.nika` and `sv_strategy_table.nika`.
   - Fact: Solver | `nikaia run scripts/solver.nika -- search --write` (32 rounds, seed 4021, 1024 cases, 300000 steps) on target/smtlib/qflia, 2026-12-20, b6a6bf20: held out 289 files; hand pick 259 solved, PAR-2 2058.2; best single 255, 1204.3; table (3 rows) 262, 2249.2; a cold run takes about 40 min, a cached one 20 s.
   - Fact: Solver | `solver_regress`, 2026-12-20, b6a6bf20: 9 of 10 solved, PAR-2 799.7; rings at 65536 cases proved.
