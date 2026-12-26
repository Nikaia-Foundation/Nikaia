1. **Most cost:** getting the three benchmark files. `target/smtlib` was missing. A raw download from benchmark-submission-2023 returned 404, the GitHub API returned 403, and a partial clone of the 2023 repo found no c_inference family at all. After that, `compare` refused my scratchpad path because it sits outside the checkout. That was about 6 turns before the probe ran.
2. **Looked up:** which upstream repo holds the 20231117-c_inference family. It is benchmark-submission-2024, at the commit `solver_sources` in `scripts/solver.nika` pins. Also that `compare` only takes paths below the repository. And where the pin test of the earlier fix lives: `packages/logic/tests/`, not `tests/compiler/tests/`.
3. **Checks run:** `git log --grep` on the topic (it found the fix, 05a8857f6, at once), the `compare` probe, and the package's c_inference tests filtered with `--filter`. The 2023 clone and the raw `curl` were wasted.
4. **One change:** the driver could check before queueing an issue filed from a `Found:` whether `git log -400 --grep` on its key words finds a commit with `Fixes #M` that closed a duplicate. Here that would have closed #2398 without a run.
5. **Issue:**
   - `rules-gap`: the issue does not say where its benchmark files come from (repo and commit) or how to get them without a full `fetch`. No rule asks for that.
   - `knowledge: Core` | a solver issue filed from a `Found:` is often already fixed under a sister issue (#2401 for #2398), so `git log -400 --grep` on the family name comes before anything else.
6. Traps for the next builder:
   - `Fact: Solver work | QF_LIA 20231117-c_inference lives in SMT-LIB/benchmark-submission-2024 (non-incremental/QF_LIA/20231117-c_inference), not in -2023; a single file comes in seconds with git clone --filter=blob:none --no-checkout, then git show COMMIT:PATH.`
   - `Fact: Solver work | solver.nika compare refuses a directory outside the checkout ("is not below the directory it runs in"), so put fetched files under target/smtlib/qflia/FAMILY.`
7. Figures for the solver work area:
   - `Fact: Solver work | compare --files target/smtlib/qflia/20231117-c_inference on HEAD b78d258c4 (2026-11-22, target/fast/nikaia, 4 cores): 40_40_11_5_unsat 9361 ms, 40_40_78_15_sat 5967 ms, 50_50_45_6_sat 3833 ms; 11_5 is still near the 10 s limit.`
   - `Fact: Solver work | the c_inference entering rule is pinned by packages/logic/tests/a_c_inference_entering_rule_takes_its_case_count ("refuted 8039" on 30_30_18_15_sat, 2026-11-22, b78d258c4); run it with nikaia test --project packages/logic --filter a_c_inference.`
