1. **What cost the most:** I ran QF_LIA once before seeing that minimisation slowed the `c_inference` sat files. That meant switching minimisation off in that search, reverting three re-recorded expectations and running the full 581-file comparison a second time. Re-wrapping one test comment by hand three times also wasted turns.
2. **What I looked up:** how `compare` scores. It gives ours no case cap, unlike `run`, which stops at 1024 cases. I also looked up where earlier runs kept their outputs (`target/research/issue-4155-*`, `issue-4234-qflia.txt` as the latest QF_LIA run), the reason codes in `SvSat` (-1 none, `<= sv_pb_reason()` PB, `< -1` XOR), and that `tests/compiler/tests/solver_regress` pins solver case counts outside the package.
3. **Checks run:** the baseline `run` of the 19 files; callgrind at 150 cases and once in full; the package tests; pre-push (it caught solver_regress); `compare` on PB and QF_LIA, twice. The wasted ones: the first QF_LIA run (it could have started on a `c_inference` sample) and the first round of re-recording the SMT tests.
4. **One change that would save the most:** builder.md should say: "A change to the SAT core's search is first run on the 30 `c_inference` files (`compare --timeout 10 --files target/smtlib/qflia/20231117-c_inference`), the family most sensitive to search order, before the whole QF_LIA set."
5. **What the issue lacked:**
   - `knowledge: Core | compare scores ours without the build-time case budget, so a file \`run\` reports as unknown (cases) can be solved in the §3.3 tables.`
   - `broke I5`: the Done-when's "within 10 s" does not say whether it is measured with `run` or with `compare`.
   - `rules-gap`: the latest QF_LIA reference run (#4234, 575/581) is not named; only #4018 is.
6. **Traps the next builder will meet:**
   - `Fact: Core | The shell's \`join\` is shadowed by benches/overlap's join binary, which panics on text keys; use awk.`
   - `Fact: Core | pre-push runs tests/compiler/tests/solver_regress, which pins solver case counts, so a SAT-core change re-records it as well as the logic package tests.`
   - `Fact: Lowering | A replace that splits a comment line can leave a line nikaia fmt does not re-wrap; rewrite the comment block whole.`
7. **For the next builder in this area:**
   - `Fact: Solver PB | 2026-12-20 ab7680ed: compare --timeout 10 gives colouring 19/19, PB 75/77 (open: SUMINEQ Arity3/4 pyramidP0064), QF_LIA 578/581; outputs in target/research/issue-4075-r4-{pb,qflia}.txt.`
   - `Fact: Solver PB | 2026-12-20 b4a6e4de: 3COL almost3reg-l040 takes 40.13 G Ir and 95356 conflicts (was 70.61 G at eb994a815); propagate_clauses is 52 % self, learn_conflict 10.9 %.`
   - `Fact: Solver PB | Learned-clause minimisation (SvSat.minimize) is on only in solve and in the whole-query mode; in the CDCL(T) search it cost c_inference 2 files (b5c71965 run).`
