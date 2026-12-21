1. **Most turns:** three fix versions that went wrong before the final one. Making gather unsorted pushed the cost onto the search's `SvBook::farkas` (it rose to 2.34 G), and a merge was worse. Each try needed a solver-rod rebuild plus a callgrind run of about 8 G. A pre-push run where I had staged only one file also cost a red round for nothing.
2. **Looked up:**
   - How to build the solver rod and run it (`solver.nika -- build`, `new:cases=…`).
   - That `SvAssumes` is shared by the search and the replay.
   - Where the lone-fact memo lives.
   - The ADR-270 rule that every step stays checked was already in the brief.
3. **Checks:**
   - Useful: callgrind with `--inclusive=yes --tree=both`; a temporary trace of gather sizes (it showed 846 literals on average); the `packages/logic` `nikaia test` run; QF_LIA `--summary --timeout 10`; pre-push.
   - Wasted: the one-file-staged pre-push, and two rebuilds for designs a first look at who calls `assumed` would have ruled out.
4. **Change that would save the most:** the brief should make the builder profile at HEAD before planning. Measured at HEAD, *Done when* already held: 1.86 G against a 3 G target.
5. **What the issue lacked:**
   - `wrong I5`: the 59 % / 18.3 G figure was stale. #4356's Fourier-Motzkin commit had cut it to 8.35 G, with step at 1.86 G.
   - `wrong I7`: the suspected cost (the walk or repeated checks) was false. It was copying and sorting about 2,000 literals per lemma.
   - `broke I5`: there was no reference callgrind command with its output.
   - `knowledge: Core | SvAssumes::assumed is called from both SvBook::farkas (search) and the replay, so a change to its order shifts cost between them.`
6. `Fact: Core | pre-push checks what is staged, so stage every file of the commit (ledgers too) before running it, or derived and area-tests go red falsely.`
   `Fact: Core | The search's SvBook::farkas needs the memos in sorted order; leaving them unsorted makes its own sort cost more.`
7. `Fact: Solver | Measure: nikaia run scripts/solver.nika -- build, then valgrind --tool=callgrind target/solver-rod/<hash>/solver_rod new:cases=1099511627776 RwMutex-PT-r0010w1000-RF-00, read with callgrind_annotate --inclusive=yes.`
   `Fact: Solver | RwMutex-PT-r0010w1000-RF-00 on 2026-12-20: total 8.35 G and SvReplay::step 1.86 G at ba95fdba1, then 7.56 G and 1.05 G at 2269003a3; SvBook::farkas went from 1.65 G to 1.69 G.`
   `Fact: Solver | Key files: packages/logic/src/sv_proof.nika (SvAssumes: gather, memoize, covers) and sv_check.nika (farkas, big_farkas); QF_LIA check: solver.nika run --summary --timeout 10 target/smtlib/qflia (581 files, 0 wrong, 177 certificates on 2026-12-20).`
