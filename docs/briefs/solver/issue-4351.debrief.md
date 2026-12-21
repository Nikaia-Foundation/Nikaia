1. **Most turns:** each source change meant a rebuild of the solver rod (about 2 min), then a callgrind run on l030 (about 10 min). Wall times on the shared machine swung by 20–40 %, so I could only compare in callgrind counts. Before the compaction, a lot of context also went into reading `pb_cut`, `SvAssumes` and `SvReplay` to find where the cost was.
2. **Looked up:**
   - the run flags of `scripts/solver.nika` (`run` takes the file path directly; `compare` needs `--files`);
   - the QF_LIA set's path (`target/smtlib/qflia`, found in the `.rec` file);
   - that `syntax.nika` must run from the repo root;
   - how to run the rod binary directly for callgrind (`solver_rod new FILE`).
3. **Checks:**
   - Worth it: callgrind at HEAD and after each cut; the whole logic package (121 passed); PB and QF_LIA compares at 10 s.
   - Wasted:
     - wall-clock timings (noise);
     - one compare run without `--files`, which printed only "no .smt2 files";
     - the early run of the new test, before later changes, which had to be repeated.
4. **One change:** the brief's *Measure* line should give the exact callgrind command on the rod binary and both compare commands with their `--files` paths.
5. **What the issue lacked:**
   - `wrong I7`: the suspected cause, counter propagation over learned cuts, was not the main cost. At HEAD the proof check took 31 %, collecting assumed literals (`SvAssumes::assumed`) 16 % and the fallback reason clauses (`pb_clause`/`farkas`) 15 %.
   - `broke I5`: the 4500/s target comes with no reference run showing it is reachable without a change to the search.
   - `knowledge: Core | scripts/solver.nika compare needs --files; the QF_LIA set is target/smtlib/qflia, the PB set target/pbset/snap.`
6. **Traps:**
   - `Fact: Core | solver.nika compare without --files prints only "no .smt2 files"; pass --files target/smtlib/qflia (QF_LIA) or target/pbset/snap (PB).`
   - `Fact: Core | Wall time on the shared machine swings 20–40 %; compare solver changes with callgrind on target/solver-rod/<key>/solver_rod new FILE.`
7. **For the next builder in this area:**
   - `Fact: Solver PB | Key files: packages/logic/src/sv_pb.nika (pb_cut, pb_learn, pb_propagate), sv_proof.nika (SvBook, SvAssumes), sv_check.nika (SvReplay), sv_row.nika (SvRowSum).`
   - `Fact: Solver PB | Measure: nikaia run scripts/solver.nika -- run --stats FILE builds the rod (about 2 min), then valgrind --tool=callgrind target/solver-rod/<key>/solver_rod new target/pbset/snap/3COL/normalized-3col-almost3reg-l030-r029-n1.smt2.`
   - `Fact: Solver PB | almost3reg-l030, 18673 conflicts: 60.9 G Ir at HEAD 6bbb, 41.2 G at d1fd7d44, 2026-12-20.`
   - `Fact: Solver PB | Split at d1fd7d44 (2026-12-20): learn_conflict 38 %, pb_propagate 23 %, pb_cut 22 %, sv_check_from 18 %, propagate_clauses 17 %.`
   - `Fact: Solver PB | Results at 10 s, d1fd7d44 (2026-12-20): PB 67/77, QF_LIA 578/581, colouring files 12/19, no wrong answer.`
   - `Fact: Solver PB | pb=through on l030 took 15.9 s, slower than pb=cuts (rod 2e1ccc1f, 2026-12-20).`
