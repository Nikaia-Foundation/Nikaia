1. **What cost the most.** About 15 turns went into the memory-budget test. I wrapped the read in `async(admission:)`, hit NK2110, NK1383 and NK2120 on the way, and the test still passed under 500 MiB. Showing that the budget does not stop the read took scratch builds. After that came the two `lower-std` cycles (11 and 9 minutes), the second one for the stack-overflow fix.
2. **What I looked up.** Whether `lock::Once` exists (ADR-once-field-v1, built by #4198), since `variable_ids` must stay `ref self` and has about 40 callers in the bounds walk. How to set a task's memory budget (the `task::Admission` example test). Where the local SMT-LIB copies live (the flattened names under `target/smtlib/qfbv/mul/vik/`). How to build a scratch project over `packages/logic`, and how to measure a peak without `/usr/bin/time` (a Python getrusage wrapper).
3. **Checks run.** The logic package twice, compiler `bounds` and `prove_`, pre-push twice, clippy twice, and the fails-before runs; all were useful. Wasted: the first `timeout -s KILL` peak runs, which reported nothing. Harmful: one run of the old reader on `ndist.b` reached 13.5 GB and set off the kernel's out-of-memory killer, which may have hit another session's process.
4. **One change to builder.md.** A peak-memory recipe: wrap the binary in getrusage over `RUSAGE_CHILDREN` with a Python-side timeout, and never run a known-quadratic binary above about 8 GB in the shared session.
5. **What the issue lacked.**
   - `broke I5`: "under the test's memory budget" names a budget that does not apply to this read.
   - `rules-gap`: no rule warns that fixing one wall can uncover the next, here a stack overflow in deep circuits.
   - `knowledge: Core | lock::Once[T] (ADR-once-field-v1) lets a ref-self method fill a cache lazily without changing its callers.`
6. **Traps for the next builder.**
   - `Fact: Measuring | A Nikaia program has no peak-memory flag; measure with python3 getrusage(RUSAGE_CHILDREN) around Popen plus wait(timeout), since timeout -s KILL hides the child's peak.`
   - `Fact: Prover | A record field of type lock::Once drops the derived PartialEq/Hash of every lowered type that holds it (TermArena, LgScript, BoundsWalk).`
   - `Fact: Scripts | scripts/solver.nika run refuses a path outside the checkout; the rod binary in target/solver-rod/<key>/solver_rod runs a single file directly.`
7. **For the next builder in this area (new topic, QF_BV memory):**
   - `Fact: QF_BV memory | Reader peaks (scratch program over logic::sv_smtlib_read, 2026-12-21, 89a5141b5): tcas60 166 MiB, tcas45 152 MiB, ndist.b.20000 109 MiB, bvadd_12887 190 MiB.`
   - `Fact: QF_BV memory | Rod at 89a5141b5 (new:cases=1099511627776, 60 s, 2026-12-21): tcas60 timeout at 1628 MiB, tcas45 1713 MiB, bvadd_12887 1176 MiB, ndist.b.20000 stack overflow in SvTseitin::lit (sv_cnf.nika).`
