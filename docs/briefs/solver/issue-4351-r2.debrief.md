1. **Most turns:** each measure step took a 2-minute solver rod build plus a callgrind run on l030. One dead end also cost turns: sorting the stored literals in `pb_add` changed the search (17567 conflicts) and made the run slower. Wall time on the shared machine swung too much to judge any change.
2. **Looked up:** where the rod's generated Rust sits (`/root/.cache/nikaia/solver/0/target/nikaia/gen/logic/logic.rs`); that every PB constraint is watched, because `pb_watch` defaults to 0; and where the checker replays the book (`sv_check_from` / `SvReplay::step`).
3. **Checks:** callgrind on l030 after each cut, each time confirming the stats matched HEAD, which proves the search was unchanged. The package tests before each commit, and the PB and QF_LIA compares once after commit 1 and once at the end. Wasted: the wall-time runs with `wall.sh`, which noise made useless, and reading the checker's farkas path without making a change.
4. **One change:** have the brief state the criterion as callgrind Ir per conflict on l030 (about 2.17 M at the start), not conflicts/s, and give the command for it.
5. **What the issue lacked:**
   - `broke I5`: the 4500/s target has no reference run and depends on machine load.
   - `knowledge: Core | the l030 shares at HEAD` (learn_conflict, pb_propagate, propagate_clauses, sv_check_from); I had to profile them from scratch.
   - `rules-gap`: no rule asks a speed issue to say which ways of searching must stay identical. Keeping the search identical was the only safe way to compare runs.
6. Facts for the next builder:
   - `Fact: Core | /usr/bin/time is absent, and wall time on the shared machine swings 20-40 %; measure a speed change with callgrind Ir only.`
   - `Fact: Solver PB | reordering a PB constraint's stored literals changes the search (l030: 18673 -> 17567 conflicts, more Ir); keep the order and add a separate permutation (by_coef).`
7. Facts for the next builder in this work area:
   - `Fact: Solver PB | key files: packages/logic/src/sv_pb.nika (pb_propagate, pb_cut/pb_plan, pb_imply, pb_clause), sv_sat.nika (propagate_clauses, learn_conflict), sv_check.nika (sv_check_from replay), sv_row.nika (SvRowSum::total).`
   - `Fact: Solver PB | measure: valgrind --tool=callgrind on the newest target/solver-rod/*/solver_rod run on almost3reg-l030; the stats must stay at 18673 conflicts and 48684105 visits.`
   - `Fact: Solver PB | l030 Ir 40.53 G (be70782ea) -> 32.22 G (0b78f949), 2026-12-20; shares at 0b78f949: pb_propagate 8.1 G, propagate_clauses 6.9 G, sv_check_from 5.87 G, pb_cut 3.9 G, pb_clause 3.4 G (529k farkas reasons), pb_imply 2.2 G.`
   - `Fact: Solver PB | at 0b78f949, 2026-12-20: PB set at 10 s 68/77, colouring 12/19, QF_LIA 578/581, 0 wrong.`
