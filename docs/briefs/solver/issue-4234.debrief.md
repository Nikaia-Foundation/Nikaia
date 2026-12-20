1. **Most cost:** working out the remedy. I tested the z3 recession-cone analysis and a Python prototype of projection vs. LLL before choosing exact projection. After that, the pre-commit side runs: a full package test (4 tests failed because their work counts shifted), then `pre-push` failed twice, on stale ledgers and on `tests/compiler` `solver_run`/`solver_sample`, which my package-only test run never covers.
2. **Looked up:** the D1 model-only rule (ADR-solver-reformulation-v1). That `solver.nika run` takes no `--engine new:PARAMS`, so parameters can only be set through `sv_line_stats` in a test. That `packages/logic/nikaia.{contracts,derived,lock,proofs}` must be rebuilt with `nikaia build` and committed. That `pre-push` area-tests run `tests/compiler` `solver_*`.
3. **Checks:** rod `--stats` probe, seeds `compare`, full QF_LIA `compare`, package test, four filtered reruns, `pre-push` ×3, compiler-test bless. Wasted: the first `pre-push`, run before the ledger rebuild and the bless, and `nikaia fmt` on `sv_nl.nika`, which rewrote 170 lines that weren't mine and had to be restored.
4. **One change:** in the solver brief, say: "after a `packages/logic` change: `nikaia build` in the package (commit the ledgers), and bless `tests/compiler` `--filter solver_run --filter solver_sample`; `pre-push` area-tests run them."
5. **Issue gaps:**
   - `rules-gap`: the issue named only lattice branching and a widened box. It did not say the #4016 lineality cut keeps the original columns, which is why branch and bound wanders.
   - `knowledge: Core | a default change in SvParams bumps sv-params-N and shifts the exact work figures in sv_strategy/sv_smt/sv_nl unit tests and tests/compiler solver_run.`
6. Traps for the next builder:
   - `Fact: Core | nikaia fmt on packages/logic/src/sv_nl.nika reformats about 170 lines at HEAD that are not yours; format only the files you changed and check the diff.`
   - `Fact: Core | after a packages/logic/src change, run nikaia build in packages/logic and commit nikaia.contracts/derived/lock/proofs, or pre-push 'derived' turns red.`
7. Facts for the solver area:
   - `Fact: Solver | sage seeds: sv_lineality_project (sv_strategy.nika) projects the lineality space out by unimodular column ops; compare --timeout 10 on seeds has all 21 sage files sat in 8-32 ms vs z3 15-109 ms (2026-12-20, a7d74c78).`
   - `Fact: Solver | QF_LIA at 10 s: ours 575/581, 0 wrong, z3 573 (2026-12-20, a7d74c78, target/research/issue-4234-qflia.txt); measure with nikaia run scripts/solver.nika -- compare --timeout 10 --files target/smtlib/qflia.`
   - `Fact: Solver | to try an SvParams setting, call logic::sv_line_stats(source, "new:key=value", false) from a package test; the rod has no --engine new:PARAMS.`
