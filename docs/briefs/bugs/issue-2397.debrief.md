1. **What cost the most:** little did. The issue's probe failed at once because `target/smtlib` is missing from this checkout, so I had to rebuild what had happened from `git log --grep` and `docs/solver-workload.md`.
2. **What I looked up that the brief could have handed me:** the text of ADR-270 D11 and its amendment of 2026-11-22 (the big-number fall-back, #2671). I also looked up where the clock_synchro files are pinned (`tests/solver/sample/...` and `tests/solver/regress/...`) and the commits that fixed and pinned 3clocks and 8clocks (Fixes #2307, Fixes #2400).
3. **Checks run:**
   - The issue's `compare --files` failed because the corpus is missing.
   - `solver.nika -- run` on the two pinned files proved both. That was the useful check.
   - Nothing was wasted. I did not run `solver_sample` or `solver_regress` as whole tests: the runs on the single files show the same answers.
4. **Change that would save the most:** the driver should not file a `Found:` whose files a commit in the same run's history already fixed. Failing that, the brief should list the `git log --grep` hits for the issue's topic words (here `clocksynchro`).
5. **What the issue lacked:**
   - `broke I13`: two of its three files were already fixed when it was filed (Fixes #2307), and #2400's run had recorded that the same day.
   - `wrong I7`: it suspected `sv_num.nika`. The cause is `SvSimplex::feasible` in `sv_simplex.nika`: rows whose entries leave i64 even after gcd reduction. #2400's run had already traced this.
   - `rules-gap`: no rule asks an issue whose probe reads a downloaded corpus to name the command that fetches it, or a pinned copy of the file under `tests/solver/`.
   - `knowledge: Probes | target/smtlib may be absent in the shared checkout; the solver probes also run on the pinned copies under tests/solver/sample and tests/solver/regress.`
6. **Traps for the next builder:**
   - `Fact: Probes | A solver issue's `compare --files target/smtlib/...` can fail with "no such file or directory" in the shared checkout; run `solver.nika -- run` on the pinned copy under tests/solver/ first.`
   - `Fact: Core | A solver overflow Found filed before the latest ADR-270 D11 amendment may now wait for the big-number fall-back (#2671); check D11's amendments before tracing.`
7. **For the next builder in this area:**
   - `Fact: Solver | 2026-11-22, HEAD 5dc2644ec, target/fast/nikaia: clocksynchro_3clocks.main_invar.base proved 39 and clocksynchro_8clocks.main_invar.base proved 79, certificates checked.`
   - `Fact: Solver | clocksynchro_9clocks.main_invar.induct stays unknown (overflow) until the ADR-270 D11 big-number fall-back (#2671, std BigInt, Part I 2.2) is built; I could not re-run it on 2026-11-22 because target/smtlib is absent.`
