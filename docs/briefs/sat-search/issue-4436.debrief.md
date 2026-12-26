1. **Most cost.** A bug in my own minimisation pass: the second pass walked `lits` after the first pass had compacted it in place, so dropped literals were lost. A temporary RUP self-check trace found it in three test runs. After that, two package runs of about 10 min each found figures moved outside the SAT tests, then pre-push's `solver_regress` did the same. The 128-file compare took about 45 min of wall time.
2. **Looked up.** Most of it was not in the brief:
   - `sv_check`'s hint rule is strict: each hint must be unit and never already true.
   - The stats line lives in `sv_dimacs.nika`.
   - `compare --sat` runs ours only when `KISSAT`/`CADICAL` point nowhere.
   - The previous per-file record is in `target/satcomp-4434.runs`.
   - A test program imports text with `use std::text`.
   - NK1197: a bit operation next to a comparison needs parentheses.
3. **Checks.**
   - Useful: SAT tests by filter, the whole package (twice), the fails-before run on a `git archive` copy, pre-push, the compare run.
   - Wasted: the search for the lowered `.rs` in the project cache (it was not there), and the `mut` parameter probe (the semantics were fine).
4. **One change:** the brief should say that a change to the search's path moves figures in package tests, in the unit tests in `src/`, and in `tests/compiler/tests/solver_regress`, and that the whole package plus `--filter solver_` must be run before the commit.
5. **What the issue lacked.**
   - `wrong I7`: `analyze` is at line 596, not 530.
   - `broke I5`: "fewer learned literals than before" gives no reference figure, and the two searches differ anyway.
   - `rules-gap`: the driver comment "waits for #4434" contradicts the body's "no longer waits for #4434".
   - `knowledge: Measuring | compare --sat ours-only is KISSAT=/nonexistent CADICAL=/nonexistent, and the previous run's per-file record is target/satcomp-4434.runs`.
6. **Traps for the next builder.**
   - `Fact: Packages | sv_check's RUP replay is strict: each hint must be unit (never already true), so added hints need a topological order and no duplicates.`
   - `Fact: Packages | a change to the SAT search's path moves figures in packages/logic/src unit tests and tests/compiler/tests/solver_regress.stdout, not only in packages/logic/tests.`
   - `Fact: Packages | the 4 a_bv_* tests of packages/logic are red at develop 94d4aaecb (2026-12-21).`
7. **For the next builder in this area.**
   - `Fact: SAT search | the measure command is nikaia run scripts/solver.nika -- compare --sat --timeout 60 --jobs 3 --record F --files target/satcomp (about 45 min), compared per file against the earlier record.`
   - `Fact: SAT search | 2026-12-21, 8183e862 (minimisation): 24/128 solved, PAR-2 100.9 s, highest peak 1914 MiB, against eacf3a6f9's 25 / 100.5 s / 2464 MiB.`
   - `Fact: SAT search | 2026-12-21, 8183e862: minimisation drops 14-39 % of learned literals on the package tests (pigeonhole 7-into-6: 1427 of 9884).`
