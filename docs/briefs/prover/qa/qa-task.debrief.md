1. **Most time went to** the sage2 regression. I tried parameter overrides, a failed worktree bisect (old `packages/logic` no longer builds under the current compiler, and the script exited 1 with no output), and a `carried` experiment that changed nothing.
2. **Looked up that the brief could have handed me:**
   - The QA input names no suspect commits.
   - `scripts/solver.nika` cannot take `new:name=value` for `run`, only for `tune`.
   - A rod run takes 1 s when cached and about 45 s after a `packages/logic` edit.
   - A rod run dirties `packages/logic/nikaia.{derived,lock,proofs}`.
3. **Checks:**
   - Useful: the solver_run rerun, the single-file rod runs, and the `lineality`/`cut_family` default edits.
   - Wasted: the worktree bisect, the `first_carried` edit, and the `git log` listings of solver commits.
   - Not run: `pre-push`. It was not needed for a `.stdout`-only change, but I did not check that.
4. **One change:** a QA brief line saying that solver tests (`solver_*`) fail from solver-lane commits that only blessed `packages/logic/tests`. It should add the quick method: put one `.smt2` in `target/qq` and run `solver.nika run`, and edit the `sv_params` defaults to bisect a feature.
5. **Issue:** `complete`, since this was a QA run, not an issue. It lacked a ruled-out path, but no rule asks for one.
6. Facts:
   - Fact: Prover | `scripts/solver.nika run DIR` needs DIR below the repo (try `target/qq`). It rebuilds the rod (about 45 s) after a `packages/logic` edit and dirties `nikaia.derived`, `nikaia.lock` and `nikaia.proofs`; restore them by name.
   - Fact: Core | An old commit's `packages/logic` does not build under the current compiler (a worktree bisect exits 1 silently), so bisect by editing `sv_params` defaults instead.
   - Fact: Prover | The test budget of the solver tests is `lg_budget` (1024 cases), not the rod's. `sv_strategy_run` walks after the search only with what `budget.cases - run.work` leaves, and the walk is sensitive to the search's carried clauses.
7. Fact: Solver tests | Reproduced 2026-12-19 at HEAD b88b9c573: `sat-seeds-unbd-sage2` is unknown (217246). With `lineality: "none"` it is unknown 6700. With `cut_family: "gomory"` alone it is still unknown. With both old defaults it is refuted 9780. Files: `sv_strategy.nika` (`sv_strategy_run`, `sv_strategy_turns`, `sv_strategy_lineality`).
