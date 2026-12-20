1. **Cost.** The most time went into checking r2's capped root LP check. It needed several runs at different pivot caps (0, 100000), plus `pb=off` and `pb=clauses`, on the 4 lost SUMINEQ files before it was clear the check recovers nothing and should go. After that came the full measurement: PB set plus QF_LIA, about 40 minutes in the background.
2. **Looked up.**
   - The rod's settings syntax (`new:a=b,c=d`).
   - That the rod prints `proved`, not `unsat`.
   - The exact `compare` commands with the z3 `--runs` records r2 had used.
   - That `nikaia check` takes no `--project`.
   - Where the pick's features live (`sv_encode.nika` `sv_bounded_features`).
3. **Checks.**
   - Useful: lower-std/build cycle (once), the logic package tests, a bless with `--filter`, pre-push twice, the PB set and QF_LIA comparisons, one callgrind on left3reg-l020, one presolve-time probe.
   - Wasted: the root-check pivot sweeps beyond the first (once 0 and 100000 both failed, the middle caps told nothing new), and `nikaia check --project`.
4. **One change.** The r3 brief should have said that r2's state fails 4 logic tests on case counts and that the root check is unmeasured. Starting from "check it builds and passes" hid that the first job was to judge r2's own addition.
5. **What the issue lacked.**
   - `wrong I7`: the lost SUMINEQ files were said to need the level-0 LP check. In fact they need the partial checks during search; `pb=off` solves 2 of them in 0.1 s.
   - `broke I5`: Done-when (19/19 colouring) came with no reference figure for the conflicts per second our core needs. The to-build items (ClauseBound) could not reach it.
   - `knowledge: Core | the solver rod binary is the newest target/solver-rod/*/solver_rod and prints "proved", not "unsat"`.
6. **Traps for the next builder.**
   - `Fact: Core | nikaia check takes a FILE only; a package is checked by nikaia test --project DIR or lower-std.`
   - `Fact: Lowering | removing a trait fn returns the lowered files of its impls to HEAD, so the git status list shrinks; that is no lost change.`
7. **For the next builder in this area.**
   - `Fact: Solver PB | measure: nikaia run scripts/solver.nika -- compare --timeout 10 --runs target/research/s4075/z3-pb.rec --files target/pbset/snap; 66/77, colouring 10/19, SUMINEQ 11/13 (2026-12-19, 9cad8722).`
   - `Fact: Solver PB | QF_LIA at 10 s 571/581, z3 572, with --runs target/research/s4075/z3-qflia.rec (2026-12-19, 9cad8722).`
   - `Fact: Solver PB | callgrind left3reg-l020: 4.63 G Ir; learn_conflict 29%, proof check 21%, presolve 26%, pb_propagate 7% (2026-12-19, 9cad8722); almost3reg-l030 presolve 0.29 s of 10 s.`
   - `Fact: Solver PB | key files: packages/logic/src/sv_pb.nika (cuts, pb_clause_bound), sv_strategy.nika (pick, mixed gate), sv_check.nika (ClauseBound replay).`
