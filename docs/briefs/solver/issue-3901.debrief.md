1. **Most time:** waiting on the runs, about 17 minutes for `compare` over all of QF_LIA and about 15 for the callgrind runs. The rest was finding things: which `target/solver-rod/<key>` binary was current, and how to get trace output out of the rod. The traced copy needed a 1m43s rod build.
2. **Looked up:** where cvc5 lives (`/tmp/cvc5dl`, not on PATH). That `--record` takes only a path inside the repository. How `compare` calls ours (`new:cases=1099511627776`), so I could run the rod alone under callgrind. That `run` prints none of the rod's stderr, so traces need the rod binary run directly.
3. **Checks:** `compare` (needed), 10 callgrind runs (needed), the traced copy (it settled the repeated-elimination cause), `run --stats` on the seeds files (needed), `pre-push`. Wasted: the first `compare` start (refused `--record` path) and one `pre-push` run with nothing staged.
4. **Change that would save the most:** for a profiling issue in the solver lane, the brief should give the rod command for one file (`target/solver-rod/<newest>/solver_rod new:cases=1099511627776 FILE`) and the `CVC5=` path.
5. **What the issue lacked:**
   - `wrong I7`: the issue says seeds is several times z3's time. On 2026-12-20 seeds was ahead (PAR-2 0.0 s against 0.2 s).
   - `rules-gap`: item 3 orders issues filed, which a builder without GitHub cannot do; it should say the causes go out as `Found:` lines.
   - `knowledge: Measuring | compare --record writes only under the repository, e.g. target/X.runs.`
6. Traps the next builder will meet:
   - `Fact: Measuring | cvc5 is not on PATH; compare needs CVC5=/tmp/cvc5dl/cvc5-Linux-x86_64-static/bin/cvc5 (version 1.2.1), else it leaves cvc5 out.`
   - `Fact: Measuring | a trace eprintln in packages/logic shows only when the built rod (target/solver-rod/<key>/solver_rod in the copy) is run directly; scripts/solver.nika run hides the rod's stderr.`
7. What the next builder in solver performance needs first:
   - `Fact: Solver performance | profile one file with: valgrind --tool=callgrind target/solver-rod/<newest>/solver_rod new:cases=1099511627776 FILE, then callgrind_annotate --inclusive=yes and --tree=caller.`
   - `Fact: Solver performance | 2026-12-20, packages/logic 18ca8b448: SMPT's five slowest files total 317 G, sv_eliminate 78 % inclusive; BART-PT-030-RF-00 runs it 3 times at 20.2 G each, hitting the 4096-round cap over 16445 rows.`
   - `Fact: Solver performance | 2026-12-20, 18ca8b448: seeds' five slowest files total 33.7 G, SvSimplex::pivot 58 %; unsat-cut_lemma_01_002 takes 245578 cases in one theory check, 1547 ms against z3's 91 ms.`
   - `Fact: Solver performance | 2026-12-20 compare over QF_LIA (581 files, z3 5.5.0, cvc5 1.2.1): solved ours 574, z3 573, cvc5 549; PAR-2 SMPT 0.3/0.2/0.2 s, seeds 0.0/0.2/1.1 s.`
